//! A3e (#121): the noise channel (CH4), observed as native-rate frames.
//!
//! Each test routes CH4 alone to both sides with NR50 = 0, so a frame's level
//! is `15 - 2d` for digital output `d`, and 0 with the DAC off. DIV is written
//! and the APU power-cycled in the same M-cycle, as in `apu_envelope`, so
//! DIV-APU event `k` falls on M-cycle `2048 * k` and the envelope's step-7
//! events on 16,384, 32,768, ...
//!
//! Pinned from Pan Docs (Audio Details: the noise channel; Audio Registers:
//! NR43 and NR44), with SameBoy `Core/apu.c` (MIT) where Pan Docs words it
//! two ways:
//! - A trigger sets the LFSR to 0.
//! - A step writes `1` if bits 0 and 1 are equal (else `0`) to bit 15, copies
//!   it to bit 7 in 7-bit mode, and shifts the LFSR right.
//! - CH4 outputs its envelope volume while bit 0 (after the step) is 1, and 0
//!   otherwise.
//! - The LFSR steps every `4 × divider × 2^shift` M-cycles, with divider 0
//!   counting as 0.5. Shifts 14 and 15 never step it.
//! - The envelope is A3c's, clocked for CH4 as for CH1 and CH2.
//!
//! **Left open:** when the first step comes after a trigger. Each rate test
//! accepts any first step between 1 and `period + 32` M-cycles after the
//! trigger, then requires every frame to match from that phase. The envelope
//! tests avoid the phase altogether with Pan Docs' lock-up: switching to
//! 7-bit mode while the low seven bits are all 1 holds bit 0 at 1, so CH4
//! plays its volume on every frame.
//!
//! No DMG ROM checks CH4's sound.

use super::fixture;
use crate::memory::Bus;

const DIV: u16 = 0xFF04;
const NR41: u16 = 0xFF20;
const NR42: u16 = 0xFF21;
const NR43: u16 = 0xFF22;
const NR44: u16 = 0xFF23;
const NR50: u16 = 0xFF24;
const NR51: u16 = 0xFF25;
const NR52: u16 = 0xFF26;
const EVENT: u64 = 2048;
/// Step-7 events after an aligned power-on: events 8, 16, 24, ...
const ENVELOPE: u64 = 8 * EVENT;
/// How late after a trigger the first step may come, beyond one period.
const PHASE_SLACK: u64 = 32;

/// Pan Docs: the LFSR is clocked at 262,144 / (divider × 2^shift) Hz, that
/// is every 4 × divider × 2^shift M-cycles, with divider 0 counting as 0.5.
fn period(nr43: u8) -> u64 {
    let divider = u64::from(nr43 & 7);
    let shift = nr43 >> 4;
    let base = if divider == 0 { 2 } else { 4 * divider };
    base << shift
}

/// One step, as Pan Docs writes it: XNOR of bits 0 and 1 into bit 15, copied
/// to bit 7 in 7-bit mode, then a right shift.
fn lfsr_step(lfsr: u16, seven_bit: bool) -> u16 {
    let bit = !(lfsr ^ (lfsr >> 1)) & 1;
    let mut x = (lfsr & 0x7FFF) | bit << 15;
    if seven_bit {
        x = (x & !0x80) | bit << 7;
    }
    x >> 1
}

/// Bit 0 after each number of steps from a trigger: `bits[0]` is before the
/// first. `seven_bit(n)` is the width for step `n` (from 1).
fn lfsr_bits(steps: u64, seven_bit: impl Fn(u64) -> bool) -> Vec<u8> {
    let mut lfsr = 0u16;
    let mut bits = vec![0];
    for n in 1..=steps {
        lfsr = lfsr_step(lfsr, seven_bit(n));
        bits.push((lfsr & 1) as u8);
    }
    bits
}

/// The frame `k` M-cycles after the trigger, with steps every `period` from
/// M-cycle `first`.
fn stepped(bits: &[u8], first: u64, period: u64, k: u64) -> u8 {
    if k < first {
        bits[0]
    } else {
        bits[((k - first) / period + 1) as usize]
    }
}

/// The first step's M-cycle (after the trigger) for which every frame matches
/// `want(first, k)`. `got[i]` is the frame `i + 1` M-cycles after the
/// trigger.
fn find_first_step(
    got: &[Option<u8>],
    max_first: u64,
    want: impl Fn(u64, u64) -> Option<u8>,
    context: &str,
) -> u64 {
    let mut best = (0, 0, None, None); // (matched frames, first, got, want)
    for first in 1..=max_first {
        let mismatch = got
            .iter()
            .enumerate()
            .find(|&(i, &g)| g != want(first, i as u64 + 1));
        match mismatch {
            None => return first,
            Some((i, &g)) if i >= best.0 => best = (i, first, g, want(first, i as u64 + 1)),
            Some(_) => {}
        }
    }
    let (matched, first, g, w) = best;
    panic!(
        "{context}: no first step in 1..={max_first} matches every frame. \
         Best: first step at {first}, frame {} after the trigger plays {g:?}, \
         expected {w:?}",
        matched + 1
    );
}

struct Noise {
    bus: Bus,
    /// M-cycles since the DIV write.
    cycles: u64,
    /// The M-cycle after which the last trigger was written.
    triggered: u64,
}

impl Noise {
    /// DIV written and the APU power-cycled in the same M-cycle, with only
    /// CH4 routed and NR50 = 0.
    fn aligned() -> Self {
        let (mut bus, _) = fixture();
        bus.write(NR52, 0x00);
        bus.write(DIV, 0x00);
        bus.write(NR52, 0x80);
        bus.write(NR50, 0x00);
        bus.write(NR51, 0x88);
        let mut noise = Noise {
            bus,
            cycles: 0,
            triggered: 0,
        };
        noise.skip_frames();
        noise
    }

    fn run_to(&mut self, cycle: u64) {
        assert!(cycle >= self.cycles, "time runs forward");
        while self.cycles < cycle {
            self.bus.advance_mcycle();
            self.cycles += 1;
        }
    }

    /// NR42, NR43, then a trigger with length off.
    fn trigger(&mut self, nr42: u8, nr43: u8) {
        self.trigger_with(nr42, nr43, 0x80);
    }

    fn trigger_with(&mut self, nr42: u8, nr43: u8, nr44: u8) {
        self.skip_frames();
        self.bus.write(NR42, nr42);
        self.bus.write(NR43, nr43);
        self.bus.write(NR44, nr44);
        self.triggered = self.cycles;
    }

    /// The digital output of each frame since the last call; `None` for a
    /// frame at level 0 (the DAC off).
    fn frames(&mut self) -> Vec<Option<u8>> {
        let mut out = Vec::new();
        self.bus.drain_audio_frames(&mut out);
        out.iter()
            .map(|f| {
                assert_eq!(f.left, f.right, "one channel, both sides");
                let level = (f.left * 480.0).round() as i32;
                if level == 0 {
                    return None;
                }
                assert!(
                    level % 2 != 0 && (-15..=15).contains(&level),
                    "level {level}"
                );
                Some(((15 - level) / 2) as u8)
            })
            .collect()
    }

    fn skip_frames(&mut self) {
        let mut out = Vec::new();
        self.bus.drain_audio_frames(&mut out);
    }

    /// The frames of the next `n` M-cycles, in chunks inside the buffer.
    fn record(&mut self, n: u64) -> Vec<Option<u8>> {
        let to = self.cycles + n;
        let mut got = Vec::new();
        while self.cycles < to {
            self.run_to(to.min(self.cycles + 50_000));
            got.extend(self.frames());
        }
        assert_eq!(got.len() as u64, n, "one frame per M-cycle");
        got
    }

    /// Runs to `to` and checks every frame against `want(cycle)`.
    fn expect(&mut self, to: u64, want: impl Fn(u64) -> Option<u8>, context: &str) {
        let from = self.cycles + 1;
        let got = self.record(to - self.cycles);
        for (i, &d) in got.iter().enumerate() {
            let cycle = from + i as u64;
            assert_eq!(
                d,
                want(cycle),
                "{context}: frame of M-cycle {cycle}, {} after the trigger",
                cycle - self.triggered
            );
        }
    }

    /// Triggers at a 16-M-cycle period in 15-bit mode and switches to 7-bit
    /// 282 M-cycles later. For any first step from 1 to 48 M-cycles, that
    /// lands between steps 15 and 23, while the low seven bits are all 1, so
    /// the LFSR locks with bit 0 at 1 (Pan Docs). CH4 then plays its volume
    /// on every frame.
    fn trigger_locked(&mut self, nr42: u8) {
        self.trigger(nr42, 0x04);
        self.run_to(self.triggered + 282);
        self.bus.write(NR43, 0x0C);
        self.skip_frames();
    }
}

/// Records `n` frames after a trigger at 15-bit or 7-bit width, and returns
/// them with the first step's M-cycle that matches them.
fn play(nr42: u8, nr43: u8, steps: u64) -> (Vec<Option<u8>>, u64) {
    let p = period(nr43);
    let volume = nr42 >> 4;
    let bits = lfsr_bits(steps + 2, |_| nr43 & 0x08 != 0);
    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger(nr42, nr43);
    let got = noise.record(steps * p);
    let first = find_first_step(
        &got,
        p + PHASE_SLACK,
        |first, k| Some(stepped(&bits, first, p, k) * volume),
        &format!("NR42 {nr42:#04X}, NR43 {nr43:#04X}"),
    );
    (got, first)
}

#[test]
fn the_lfsr_steps_at_the_nr43_rate() {
    for (nr43, steps) in [
        (0x00, 300), // divider 0 counts as 0.5: every 2 M-cycles
        (0x01, 300),
        (0x02, 300),
        (0x03, 300),
        (0x07, 200),
        (0x30, 200),
        (0x21, 200),
        (0x5C, 60), // 7-bit, so bit 0 changes sooner
        (0x7A, 30),
    ] {
        play(0xF0, nr43, steps);
    }
}

#[test]
fn the_output_is_the_volume_while_bit_0_is_set() {
    for nr42 in [0x10, 0x60, 0xA0] {
        let (got, _) = play(nr42, 0x00, 300);
        let volume = nr42 >> 4;
        assert!(got.contains(&Some(volume)) && got.contains(&Some(0)));
    }
}

#[test]
fn seven_bit_mode_repeats_every_127_steps() {
    let (got, first) = play(0xF0, 0x08, 600);
    let p = period(0x08);
    let from = (first + 10 * p) as usize;
    for i in from..got.len() - (127 * p) as usize {
        assert_eq!(got[i], got[i + (127 * p) as usize], "frame {}", i + 1);
    }
    assert!(
        (from..from + (63 * p) as usize).any(|i| got[i] != got[i + (63 * p) as usize]),
        "not a shorter cycle"
    );
}

#[test]
fn fifteen_bit_mode_repeats_every_32767_steps() {
    // 32,767 steps every 2 M-cycles, then 1,500 more.
    let (got, first) = play(0xF0, 0x00, 32_767 + 1_500);
    let span = (32_767 * period(0x00)) as usize;
    let from = (first + 40) as usize;
    for i in from..got.len() - span {
        assert_eq!(got[i], got[i + span], "frame {}", i + 1);
    }
    let short = (127 * period(0x00)) as usize;
    assert!(
        (from..from + 400).any(|i| got[i] != got[i + short]),
        "15-bit mode is not the 127-step cycle"
    );
}

#[test]
fn shifts_14_and_15_never_step_the_lfsr() {
    // From a trigger the LFSR is 0, so bit 0 stays 0.
    for nr43 in [0xE0, 0xF0, 0xE8, 0xF7] {
        let mut noise = Noise::aligned();
        noise.run_to(3);
        noise.trigger(0xF0, nr43);
        let got = noise.record(70_000);
        assert!(
            got.iter().all(|&d| d == Some(0)),
            "NR43 {nr43:#04X}: silent"
        );
    }

    // Mid-play, just after step n, where steps n + 1 and n + 2 would each
    // change bit 0: whether step n + 1, already counting down, still comes is
    // left open, but after it nothing changes for over two shift-14 periods.
    let nr43 = 0x00;
    let p = period(nr43);
    let (_, first) = play(0xF0, nr43, 300);
    let bits = lfsr_bits(400, |_| false);
    let n = (40..300)
        .find(|&n| bits[n + 1] != bits[n] && bits[n + 2] != bits[n + 1])
        .unwrap() as u64;
    let step_n = first + (n - 1) * p; // the M-cycle step n lands on
    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger(0xF0, nr43);
    noise.run_to(noise.triggered + step_n);
    noise.bus.write(NR43, 0xE0);
    noise.run_to(noise.triggered + step_n + p + 1);
    noise.skip_frames();
    let got = noise.record(70_000);
    assert!(
        got.iter().all(|&d| d == got[0]),
        "shift 14 written after step {n}: no change after it"
    );
}

#[test]
fn a_retrigger_resets_the_lfsr() {
    let nr43 = 0x01;
    let p = period(nr43);
    let bits = lfsr_bits(400, |_| false);
    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger(0xF0, nr43);
    noise.run_to(noise.triggered + 150 * p + p / 2);
    noise.trigger(0xF0, nr43);
    let got = noise.record(300 * p);
    find_first_step(
        &got,
        p + PHASE_SLACK,
        |first, k| Some(stepped(&bits, first, p, k) * 15),
        "after the retrigger",
    );
}

#[test]
fn a_width_change_applies_from_the_next_step() {
    // The first run finds the phase; the second, identical up to the write,
    // switches to 7-bit between steps 40 and 41 and back between 100 and 101.
    let nr43 = 0x02;
    let p = period(nr43);
    let (_, first) = play(0xF0, nr43, 300);
    let at = |n: u64| first + (n - 1) * p; // the M-cycle step n lands on
    let (to_seven, to_fifteen) = (at(40) + p / 2, at(100) + p / 2);
    let bits = lfsr_bits(300, |n| (41..=100).contains(&n));

    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger(0xF0, nr43);
    let base = noise.triggered;
    let want = |c: u64| Some(stepped(&bits, first, p, c - base) * 15);
    noise.expect(base + to_seven, want, "15-bit");
    noise.bus.write(NR43, nr43 | 0x08);
    noise.expect(base + to_fifteen, want, "7-bit from step 41");
    noise.bus.write(NR43, nr43);
    noise.expect(base + 280 * p, want, "15-bit again from step 101");
}

#[test]
fn switching_to_7_bit_with_the_low_bits_set_locks_the_lfsr() {
    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger_locked(0xF0);
    let locked = noise.cycles;
    noise.expect(locked + 20_000, |_| Some(15), "locked: bit 0 stays 1");

    // A retrigger resets the LFSR: bit 0 is 0 until the 7th step at least.
    noise.trigger(0xF0, 0x0C);
    let got = noise.record(6 * period(0x0C));
    assert!(
        got.iter().all(|&d| d == Some(0)),
        "released by the retrigger"
    );
}

#[test]
fn ch4_off_outputs_digital_0_and_its_dac_off_nothing() {
    let mut noise = Noise::aligned();
    noise.bus.write(NR41, 0x3F); // length 1
    noise.run_to(3);
    noise.skip_frames();
    noise.bus.write(NR42, 0xF0);
    noise.bus.write(NR43, 0x04);
    noise.bus.write(NR44, 0xC0); // length on; the event on 2,048 expires it
    noise.triggered = noise.cycles;
    noise.run_to(noise.triggered + 282);
    noise.bus.write(NR43, 0x0C); // locked, playing 15
    noise.skip_frames();
    noise.expect(
        EVENT + 100,
        |c| Some(if c <= EVENT { 15 } else { 0 }),
        "length 1",
    );
    assert_eq!(noise.bus.read(NR52) & 0x08, 0, "CH4 off");

    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger_locked(0xF0);
    let t = noise.cycles + 100;
    noise.expect(t, |_| Some(15), "locked");
    noise.bus.write(NR42, 0x00);
    noise.expect(t + 100, |_| None, "DAC off");
    assert_eq!(noise.bus.read(NR52) & 0x08, 0, "CH4 off");
}

// The envelope: A3c's rules, through CH4 locked at bit 0 = 1.

/// How many of `events` come before M-cycle `cycle`.
fn passed(events: &[u64], cycle: u64) -> u8 {
    events.iter().filter(|&&e| e < cycle).count() as u8
}

/// The step-7 events from `first`, `count` of them, every `pace`.
fn every(first: u64, pace: u64, count: u64) -> Vec<u64> {
    (0..count).map(|i| first + i * pace * ENVELOPE).collect()
}

#[test]
fn ch4_envelope_steps_on_step_7_events() {
    for (nr42, pace) in [(0x09, 1), (0x0B, 3)] {
        let mut noise = Noise::aligned();
        noise.run_to(3);
        noise.trigger_locked(nr42);
        let steps = every(pace * ENVELOPE, pace, 3);
        noise.expect(
            3 * pace * ENVELOPE + 100,
            |c| Some(passed(&steps, c)),
            &format!("NR42 {nr42:#04X}"),
        );
    }

    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger_locked(0x31); // volume 3, decrease, pace 1
    let steps = every(ENVELOPE, 1, 5);
    noise.expect(
        5 * ENVELOPE + 100,
        |c| Some(3 - passed(&steps, c).min(3)),
        "3 down",
    );
}

#[test]
fn ch4_a_trigger_before_a_step_7_event_waits_one_more() {
    let mut noise = Noise::aligned();
    noise.run_to(7 * EVENT + 3);
    noise.trigger_locked(0x09);
    let steps = every(2 * ENVELOPE, 1, 2);
    noise.expect(
        3 * ENVELOPE + 100,
        |c| Some(passed(&steps, c)),
        "triggered before event 8",
    );
}

#[test]
fn ch4_a_trigger_in_the_m_cycle_before_an_event_looks_past_it() {
    for (t, first) in [(7 * EVENT - 2, ENVELOPE), (7 * EVENT - 1, 2 * ENVELOPE)] {
        let mut noise = Noise::aligned();
        noise.run_to(t);
        noise.trigger_locked(0x09);
        let steps = every(first, 1, 2);
        noise.expect(
            first + ENVELOPE + 100,
            |c| Some(passed(&steps, c)),
            &format!("triggered after M-cycle {t}"),
        );
    }
}

#[test]
fn ch4_an_event_in_the_m_cycle_after_a_trigger_does_not_count() {
    let mut noise = Noise::aligned();
    noise.run_to(ENVELOPE - 1);
    noise.trigger_locked(0x09);
    let steps = every(2 * ENVELOPE, 1, 2);
    noise.expect(
        3 * ENVELOPE + 100,
        |c| Some(passed(&steps, c)),
        "triggered after M-cycle 16,383",
    );
}

#[test]
fn ch4_writing_08_after_pace_zero_increase_adds_one() {
    let mut noise = Noise::aligned();
    noise.run_to(3);
    noise.trigger_locked(0x58);
    let t = noise.cycles + 500;
    noise.expect(t, |_| Some(5), "before");
    noise.bus.write(NR42, 0x08);
    noise.expect(t + 500, |_| Some(6), "after the write");
}
