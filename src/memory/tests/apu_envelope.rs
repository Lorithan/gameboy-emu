//! A3c (#119): the volume envelope of CH1 and CH2, observed as native-rate
//! frames.
//!
//! Same timing convention as `apu_length` and `apu_sweep`: DIV is written, the
//! APU powered on in the same M-cycle, and `advance_mcycle` calls counted from
//! there. DIV-APU event `k` happens on M-cycle `2048 * k` and is step `k - 1`
//! (mod 8), so the envelope's step-7 events are M-cycles 16,384, 32,768, ...
//!
//! Each test plays one channel at period 0x7FF with duty 3, routed alone to
//! both sides with NR50 = 0. From power-off the duty step is 0, and the first
//! step comes 3 M-cycles after the trigger (A3b), so the frame of M-cycle `c`
//! is at duty step `c - t - 2` for a trigger written after M-cycle `t`. Duty 3
//! is low on steps 7 and 0 and high on the rest. Each frame therefore pins the
//! volume exactly: its digital output is the volume on a high step and 0 on a
//! low one. A volume change made by an event on M-cycle `e` shows from frame
//! `e + 1`.
//!
//! Pinned by Gambatte's 20 `ch2_init_env_counter_timing` and
//! `ch2_init_reset_env_counter_timing` ROMs: steps on step-7 events, the extra
//! period for a trigger before a step-7 event, the look-past rule for a
//! trigger in the M-cycle before an event, that a pace-0 write stops the
//! envelope, and the post-boot step. From Pan Docs: the clamping at 0 and 15,
//! and the one consistent "zombie" write. From SameBoy, and the same as A3b's
//! sweep gate: an event in the M-cycle after a trigger does not count.

use super::fixture;
use crate::memory::Bus;

const DIV: u16 = 0xFF04;
const NR50: u16 = 0xFF24;
const NR51: u16 = 0xFF25;
const NR52: u16 = 0xFF26;
const EVENT: u64 = 2048;
/// Step-7 events after an aligned power-on: events 8, 16, 24, ...
const ENVELOPE: u64 = 8 * EVENT;

const DUTY_3: [bool; 8] = [false, true, true, true, true, true, true, false];

#[derive(Clone, Copy)]
struct Pulse {
    /// NRx1 to NRx4.
    regs: [u16; 4],
    /// NR51 bits for both sides.
    routes: u8,
    name: &'static str,
}

const CH1: Pulse = Pulse {
    regs: [0xFF11, 0xFF12, 0xFF13, 0xFF14],
    routes: 0x11,
    name: "CH1",
};
const CH2: Pulse = Pulse {
    regs: [0xFF16, 0xFF17, 0xFF18, 0xFF19],
    routes: 0x22,
    name: "CH2",
};

struct Env {
    bus: Bus,
    ch: Pulse,
    /// M-cycles since the DIV write (or since boot, for `post_boot`).
    cycles: u64,
    /// The M-cycle after which the first trigger was written.
    triggered: u64,
}

impl Env {
    /// DIV written and the APU power-cycled in the same M-cycle, with only
    /// `ch` routed and NR50 = 0.
    fn aligned(ch: Pulse) -> Self {
        let (mut bus, _) = fixture();
        bus.write(NR52, 0x00);
        bus.write(DIV, 0x00);
        bus.write(NR52, 0x80);
        Self::routed(bus, ch)
    }

    /// Post-boot: no DIV write and no power-cycle.
    fn post_boot(ch: Pulse) -> Self {
        let (bus, _) = fixture();
        Self::routed(bus, ch)
    }

    fn routed(mut bus: Bus, ch: Pulse) -> Self {
        bus.write(NR50, 0x00);
        bus.write(NR51, ch.routes);
        let mut out = Vec::new();
        bus.drain_audio_frames(&mut out);
        Env {
            bus,
            ch,
            cycles: 0,
            triggered: 0,
        }
    }

    fn run_to(&mut self, cycle: u64) {
        assert!(cycle >= self.cycles, "time runs forward");
        while self.cycles < cycle {
            self.bus.advance_mcycle();
            self.cycles += 1;
        }
    }

    fn nrx2(&mut self, value: u8) {
        self.bus.write(self.ch.regs[1], value);
    }

    /// Duty 3, NRx2, period 0x7FF, trigger with length off.
    fn trigger(&mut self, nrx2: u8) {
        self.skip_frames();
        self.bus.write(self.ch.regs[0], 0xC0);
        self.nrx2(nrx2);
        self.bus.write(self.ch.regs[2], 0xFF);
        self.bus.write(self.ch.regs[3], 0x87);
        self.triggered = self.cycles;
    }

    /// The digital output of each frame since the last call.
    fn digital(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        self.bus.drain_audio_frames(&mut out);
        out.iter()
            .map(|f| {
                assert_eq!(f.left, f.right, "one channel, both sides");
                let level = (f.left * 480.0).round() as i32;
                assert!(
                    level % 2 != 0 && (-15..=15).contains(&level),
                    "level {level}"
                );
                ((15 - level) / 2) as u8
            })
            .collect()
    }

    /// Discards the frames produced so far.
    fn skip_frames(&mut self) {
        let mut out = Vec::new();
        self.bus.drain_audio_frames(&mut out);
    }

    /// Runs to `to` and checks every frame against `volume(cycle)`, the
    /// volume the frame of that M-cycle should play at.
    fn expect(&mut self, to: u64, volume: impl Fn(u64) -> u8, context: &str) {
        // In chunks, well inside the buffer's 70,224 frames.
        while self.cycles < to {
            let from = self.cycles + 1;
            self.run_to(to.min(self.cycles + 50_000));
            let got = self.digital();
            assert_eq!(
                got.len() as u64,
                self.cycles + 1 - from,
                "{context}: one frame per M-cycle"
            );
            self.check(from, &got, &volume, context);
        }
    }

    fn check(&self, from: u64, got: &[u8], volume: &impl Fn(u64) -> u8, context: &str) {
        for (i, &d) in got.iter().enumerate() {
            let cycle = from + i as u64;
            let high =
                cycle >= self.triggered + 3 && DUTY_3[((cycle - self.triggered - 2) % 8) as usize];
            let want = if high { volume(cycle) } else { 0 };
            assert_eq!(
                d,
                want,
                "{} {context}: frame of M-cycle {cycle} (volume {})",
                self.ch.name,
                volume(cycle)
            );
        }
    }
}

/// How many of `events` come before M-cycle `cycle`.
fn passed(events: &[u64], cycle: u64) -> u8 {
    events.iter().filter(|&&e| e < cycle).count() as u8
}

/// The step-7 events from `first`, `count` of them, every `pace`.
fn every(first: u64, pace: u64, count: u64) -> Vec<u64> {
    (0..count).map(|i| first + i * pace * ENVELOPE).collect()
}

#[test]
fn the_envelope_steps_on_step_7_events() {
    for ch in [CH1, CH2] {
        let mut env = Env::aligned(ch);
        env.run_to(3);
        env.trigger(0x09); // volume 0, increase, pace 1
        let steps = every(ENVELOPE, 1, 3);
        env.expect(3 * ENVELOPE + 100, |c| passed(&steps, c), "pace 1");
    }
}

#[test]
fn the_pace_counts_step_7_events() {
    for pace in 1..=7u8 {
        let mut env = Env::aligned(CH2);
        env.run_to(3);
        env.trigger(0x08 | pace);
        let steps = every(u64::from(pace) * ENVELOPE, u64::from(pace), 2);
        env.expect(
            2 * u64::from(pace) * ENVELOPE + 100,
            |c| passed(&steps, c),
            &format!("pace {pace}"),
        );
    }
}

#[test]
fn decreasing_steps_down_and_stops_at_zero() {
    let mut env = Env::aligned(CH2);
    env.run_to(3);
    env.trigger(0x31); // volume 3, decrease, pace 1
    let steps = every(ENVELOPE, 1, 5);
    env.expect(
        5 * ENVELOPE + 100,
        |c| 3 - passed(&steps, c).min(3),
        "3 down",
    );
}

#[test]
fn increasing_stops_at_fifteen() {
    let mut env = Env::aligned(CH2);
    env.run_to(3);
    env.trigger(0xD9); // volume 13, increase, pace 1
    let steps = every(ENVELOPE, 1, 4);
    env.expect(
        4 * ENVELOPE + 100,
        |c| (13 + passed(&steps, c)).min(15),
        "13 up",
    );
}

#[test]
fn pace_zero_never_steps() {
    for nrx2 in [0x58, 0x50] {
        let mut env = Env::aligned(CH2);
        env.run_to(3);
        env.trigger(nrx2);
        env.expect(3 * ENVELOPE + 100, |_| 5, &format!("NRx2 {nrx2:02X}"));
    }
}

#[test]
fn a_trigger_before_a_step_7_event_waits_one_more() {
    // After event 7 (step 6) the next event is step 7: pace 1 waits for the
    // step-7 event after it.
    let t = 7 * EVENT + 3;
    let mut env = Env::aligned(CH2);
    env.run_to(t);
    env.skip_frames();
    env.trigger(0x09);
    let steps = every(2 * ENVELOPE, 1, 2);
    env.expect(
        3 * ENVELOPE + 100,
        |c| passed(&steps, c),
        "triggered before event 8",
    );
}

#[test]
fn a_trigger_in_the_m_cycle_before_an_event_looks_past_it() {
    // Event 7 (step 6) is on M-cycle 14,336. Written after M-cycle 14,335, the
    // trigger acts as if after event 7, so the next event is step 7 and pace 1
    // waits one more. One M-cycle earlier it does not.
    for (t, first) in [(7 * EVENT - 2, ENVELOPE), (7 * EVENT - 1, 2 * ENVELOPE)] {
        let mut env = Env::aligned(CH2);
        env.run_to(t);
        env.trigger(0x09);
        let steps = every(first, 1, 2);
        env.expect(
            first + ENVELOPE + 100,
            |c| passed(&steps, c),
            &format!("triggered after M-cycle {t}"),
        );
    }
}

#[test]
fn an_event_in_the_m_cycle_after_a_trigger_does_not_count() {
    // Written after M-cycle 16,383, the trigger acts as if after the step-7
    // event on 16,384: that event does not step the envelope, and the next
    // step-7 event (32,768) does. As with A3b's sweep gate.
    let t = ENVELOPE - 1;
    let mut env = Env::aligned(CH2);
    env.run_to(t);
    env.skip_frames();
    env.trigger(0x09);
    let steps = every(2 * ENVELOPE, 1, 2);
    env.expect(
        3 * ENVELOPE + 100,
        |c| passed(&steps, c),
        "triggered after M-cycle 16,383",
    );
}

#[test]
fn writing_pace_zero_stops_the_envelope() {
    // Gambatte's ROMs: NRx2 0x09, then 0x08. Written in the M-cycle before the
    // step-7 event it stops that step; written after the event, the step has
    // already happened. Either way nothing steps after it.
    for (write_at, volume) in [(2 * ENVELOPE - 1, 1), (2 * ENVELOPE, 2)] {
        let mut env = Env::aligned(CH2);
        env.run_to(3);
        env.trigger(0x09);
        let steps = every(ENVELOPE, 1, 2);
        env.expect(write_at, |c| passed(&steps, c), "before the write");
        env.nrx2(0x08);
        env.expect(
            4 * ENVELOPE + 100,
            |_| volume,
            &format!("pace 0 written after M-cycle {write_at}"),
        );
    }
}

#[test]
fn writing_08_after_pace_zero_increase_adds_one() {
    // Pan Docs (Obscure Behavior): the one consistent "zombie" write. With
    // NRx2 at $x8 (increase, pace 0), writing $08 to a playing channel adds 1
    // to the volume, wrapping 15 to 0.
    for (initial, after) in [(0x58, [6, 7]), (0xE8, [15, 0])] {
        let mut env = Env::aligned(CH2);
        env.run_to(3);
        env.trigger(initial);
        let v0 = initial >> 4;
        env.expect(1000, |_| v0, "before");
        env.nrx2(0x08);
        env.expect(2000, |_| after[0], "after one write");
        env.nrx2(0x08);
        env.expect(3000, |_| after[1], "after two writes");
    }
}

#[test]
fn other_nrx2_writes_while_playing_keep_the_volume() {
    // A new initial volume with the same direction and pace changes nothing
    // until the next trigger; the envelope keeps stepping.
    let mut env = Env::aligned(CH2);
    env.run_to(3);
    env.trigger(0x09);
    env.run_to(ENVELOPE + 500);
    env.nrx2(0xF9);
    env.skip_frames();
    let steps = every(ENVELOPE, 1, 3);
    env.expect(3 * ENVELOPE + 100, |c| passed(&steps, c), "NRx2 09 then F9");
}

#[test]
fn a_retrigger_reloads_the_volume_and_the_timer() {
    // Two steps in, a retrigger at volume 0 restarts from 0 and pace 2 counts
    // from the retrigger. The retrigger also delays the duty steps by one
    // M-cycle (A3b), so the frames are checked by their highest level.
    let mut env = Env::aligned(CH2);
    env.run_to(3);
    env.trigger(0x02 | 0x08); // volume 0, increase, pace 2
    env.run_to(4 * ENVELOPE + 200);
    assert_eq!(
        env.digital().into_iter().max(),
        Some(2),
        "two steps by event 32"
    );
    env.bus.write(CH2.regs[3], 0x87);
    env.run_to(5 * ENVELOPE + 200);
    assert_eq!(env.digital().into_iter().max(), Some(0), "restarted at 0");
    env.run_to(6 * ENVELOPE - 10);
    assert_eq!(env.digital().into_iter().max(), Some(0), "pace 2: not yet");
    env.run_to(6 * ENVELOPE + 200);
    assert_eq!(
        env.digital().into_iter().max(),
        Some(1),
        "second step-7 event"
    );
}

#[test]
fn after_boot_the_first_event_is_step_1() {
    // Gambatte's ch2_init_env_counter_timing ROMs run from the post-boot
    // state. Post-boot, the first event falls 1,294 M-cycles in and is step 1,
    // so the first step-7 event is the seventh: 1,294 + 6 * 2,048 = 13,582.
    let first = 1294 + 6 * EVENT;
    let mut env = Env::post_boot(CH2);
    env.trigger(0x09);
    let steps = every(first, 1, 2);
    env.expect(first + ENVELOPE + 100, |c| passed(&steps, c), "post-boot");
}
