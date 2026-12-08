//! A3d (#120): the wave channel (CH3), observed as native-rate frames.
//!
//! Each test routes CH3 alone to both sides with NR50 = 0, so a frame's level
//! is `15 - 2d` for digital output `d`, and 0 with the DAC off. DIV is written
//! and the APU power-cycled in the same M-cycle, as in `apu_envelope`, so
//! length events fall on M-cycle `2048 * k` and the sample buffer starts at 0.
//!
//! The timing model, from SameBoy `Core/apu.c` (MIT) and Pan Docs:
//! - CH3's period divider runs at 2,097,152 Hz: two ticks per M-cycle.
//! - A trigger written after M-cycle `t` makes the first read on tick
//!   `2048 - period + 3` after it, and each later read `2048 - period` ticks
//!   after the one before. The frame of M-cycle `t + k` has seen `2k` ticks.
//! - The first read is sample 1, the low nibble of FF30 (Pan Docs; SameSuite
//!   `channel_3_first_sample`). Samples play upper nibble first and wrap
//!   after 32.
//! - Until its first read after a trigger, CH3 plays the upper nibble of the
//!   byte it read last. A trigger neither clears nor refills that byte; an
//!   APU power-cycle clears it.
//! - NR32 shifts the digital sample right by 4 (mute), 0, 1 or 2, from the
//!   next frame. A period change takes effect after the next read.
//!
//! No DMG ROM checks any of this before A4. The `+ 3` is SameBoy's; A4's FF30
//! ROMs measure CH3's read timing and may recalibrate it.

use super::fixture;
use crate::memory::Bus;

const DIV: u16 = 0xFF04;
const NR30: u16 = 0xFF1A;
const NR31: u16 = 0xFF1B;
const NR32: u16 = 0xFF1C;
const NR33: u16 = 0xFF1D;
const NR34: u16 = 0xFF1E;
const NR50: u16 = 0xFF24;
const NR51: u16 = 0xFF25;
const NR52: u16 = 0xFF26;
const WAVE_RAM: u16 = 0xFF30;
const EVENT: u64 = 2048;

/// NR32 for each shift: 4 (mute), 0, 1, 2.
const LEVELS: [(u8, u8); 4] = [(0x00, 4), (0x20, 0), (0x40, 1), (0x60, 2)];

/// The test wave: 32 samples, each different from its neighbours, and the
/// second half different from the first.
fn sample(i: u64) -> u8 {
    ((i * 7 + 3 + i / 16) % 16) as u8
}

fn wave_byte(b: u64) -> u8 {
    sample(2 * b) << 4 | sample(2 * b + 1)
}

/// What the frames after a trigger should play: CH3's reads come at ticks
/// `first`, `first + interval`, ...; before the first, the upper nibble of
/// `buffer`.
#[derive(Clone, Copy)]
struct Reads {
    first: u64,
    interval: u64,
    buffer: u8,
    shift: u8,
}

impl Reads {
    fn after_trigger(period: u16, buffer: u8) -> Self {
        let interval = 2048 - u64::from(period);
        Reads {
            first: interval + 3,
            interval,
            buffer,
            shift: 0,
        }
    }

    /// The digital output of the frame `k` M-cycles after the trigger.
    fn frame(&self, k: u64) -> u8 {
        let ticks = 2 * k;
        let nibble = if ticks < self.first {
            self.buffer >> 4
        } else {
            let reads = (ticks - self.first) / self.interval + 1;
            sample(reads % 32)
        };
        nibble >> self.shift
    }

    /// The wave RAM byte in the buffer after the frame `k` M-cycles after the
    /// trigger.
    fn buffer_after(&self, k: u64) -> u8 {
        let ticks = 2 * k;
        if ticks < self.first {
            self.buffer
        } else {
            let reads = (ticks - self.first) / self.interval + 1;
            wave_byte((reads % 32) / 2)
        }
    }
}

struct Wave {
    bus: Bus,
    /// M-cycles since the DIV write.
    cycles: u64,
    /// The M-cycle after which the last trigger was written.
    triggered: u64,
}

impl Wave {
    /// DIV written and the APU power-cycled in the same M-cycle, the test
    /// wave loaded, CH3's DAC on at full level, and only CH3 routed.
    fn new() -> Self {
        let (mut bus, _) = fixture();
        bus.write(NR52, 0x00);
        bus.write(DIV, 0x00);
        bus.write(NR52, 0x80);
        for b in 0..16 {
            bus.write(WAVE_RAM + b, wave_byte(u64::from(b)));
        }
        let mut wave = Wave {
            bus,
            cycles: 0,
            triggered: 0,
        };
        wave.setup();
        wave
    }

    /// The registers a power-off clears.
    fn setup(&mut self) {
        self.bus.write(NR50, 0x00);
        self.bus.write(NR51, 0x44);
        self.bus.write(NR30, 0x80);
        self.bus.write(NR32, 0x20);
        self.skip_frames();
    }

    fn run_to(&mut self, cycle: u64) {
        assert!(cycle >= self.cycles, "time runs forward");
        while self.cycles < cycle {
            self.bus.advance_mcycle();
            self.cycles += 1;
        }
    }

    /// Writes `period` and triggers with length off.
    fn trigger(&mut self, period: u16) {
        self.trigger_with(period, 0x80);
    }

    fn trigger_with(&mut self, period: u16, nr34: u8) {
        self.skip_frames();
        self.bus.write(NR33, period as u8);
        self.bus.write(NR34, nr34 | (period >> 8) as u8);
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

    /// Runs to `to` and checks every frame against `want(k)`, `k` M-cycles
    /// after the last trigger.
    fn expect(&mut self, to: u64, want: impl Fn(u64) -> Option<u8>, context: &str) {
        while self.cycles < to {
            let from = self.cycles + 1;
            self.run_to(to.min(self.cycles + 50_000));
            let got = self.frames();
            assert_eq!(
                got.len() as u64,
                self.cycles + 1 - from,
                "{context}: one frame per M-cycle"
            );
            for (i, &d) in got.iter().enumerate() {
                let cycle = from + i as u64;
                let k = cycle - self.triggered;
                assert_eq!(
                    d,
                    want(k),
                    "{context}: frame of M-cycle {cycle}, {k} after the trigger"
                );
            }
        }
    }

    fn nr52(&self) -> u8 {
        self.bus.read(NR52)
    }
}

#[test]
fn playback_follows_the_read_timing_at_every_kind_of_period() {
    // Odd and even periods, the fastest, and the slowest.
    for period in [0x7FF, 0x7FE, 0x7FD, 0x7F0, 0x6AB, 0x400, 0x000u16] {
        let mut wave = Wave::new();
        wave.run_to(3);
        wave.trigger(period);
        let reads = Reads::after_trigger(period, 0);
        // A whole loop of the wave and two reads into the next.
        let k_end = (reads.first + 33 * reads.interval) / 2 + 1;
        wave.expect(
            3 + k_end,
            |k| Some(reads.frame(k)),
            &format!("period {period:#05X}"),
        );
    }
}

#[test]
fn the_first_read_is_sample_1_and_the_fastest_period_shows_every_other_sample() {
    let s = |i| Some(sample(i));

    // 0x7FF: reads on ticks 4, 5, 6, ...; each frame shows the later of its
    // M-cycle's two reads.
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(0x7FF);
    wave.run_to(3 + 8);
    assert_eq!(
        wave.frames(),
        [Some(0), s(1), s(3), s(5), s(7), s(9), s(11), s(13)],
        "period 0x7FF"
    );

    // 0x7FE: reads on ticks 5, 7, 9, ...; one per M-cycle from the third.
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(0x7FE);
    wave.run_to(3 + 8);
    assert_eq!(
        wave.frames(),
        [Some(0), Some(0), s(1), s(2), s(3), s(4), s(5), s(6)],
        "period 0x7FE"
    );
}

#[test]
fn the_output_level_shifts_the_sample() {
    for (nr32, shift) in LEVELS {
        let mut wave = Wave::new();
        wave.bus.write(NR32, nr32);
        wave.run_to(3);
        wave.trigger(0x7F0);
        let reads = Reads {
            shift,
            ..Reads::after_trigger(0x7F0, 0)
        };
        wave.expect(
            3 + 300,
            |k| Some(reads.frame(k)),
            &format!("NR32 {nr32:#04X}"),
        );
    }
}

#[test]
fn an_output_level_change_shows_from_the_next_frame() {
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(0x7F0);
    let full = Reads::after_trigger(0x7F0, 0);
    let mut written = 3;
    let mut shift = 0;
    for (nr32, next) in [(0x60, 2), (0x00, 4), (0x40, 1), (0x20, 0)] {
        // Between reads, which come every 8 M-cycles.
        written += 37;
        let reads = Reads { shift, ..full };
        wave.expect(written, |k| Some(reads.frame(k)), &format!("shift {shift}"));
        wave.bus.write(NR32, nr32);
        shift = next;
    }
    let reads = Reads { shift, ..full };
    wave.expect(written + 40, |k| Some(reads.frame(k)), "shift 0 again");
}

#[test]
fn a_retrigger_restarts_at_sample_1_playing_the_upper_nibble_of_the_last_byte_read() {
    let period = 0x7F0; // reads on ticks 19, 35, 51, ...: M-cycles 10, 18, 26, ...
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(period);
    let first = Reads::after_trigger(period, 0);
    // The last read was sample 3, the low nibble of FF31; the countdown is
    // not at 0 (that would be the M-cycle before a read, which A4 owns).
    wave.expect(3 + 30, |k| Some(first.frame(k)), "first trigger");
    let buffer = first.buffer_after(30);
    assert_eq!(buffer, wave_byte(1));
    assert_ne!(
        buffer >> 4,
        sample(3),
        "the test tells the byte from the sample"
    );

    wave.trigger(period);
    let again = Reads::after_trigger(period, buffer);
    wave.expect(
        wave.triggered + 300,
        |k| Some(again.frame(k)),
        "retrigger: FF31's upper nibble, then sample 1 on time",
    );
}

#[test]
fn an_apu_power_cycle_clears_the_buffer() {
    let period = 0x7F0;
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(period);
    wave.run_to(3 + 30); // the buffer holds FF31, upper nibble non-zero
    assert_ne!(wave_byte(1) >> 4, 0);
    assert_ne!(wave_byte(0) >> 4, 0, "a refill from FF30 would show");

    wave.bus.write(NR52, 0x00);
    wave.bus.write(NR52, 0x80);
    wave.setup();
    wave.run_to(wave.cycles + 5);
    wave.trigger(period);
    let reads = Reads::after_trigger(period, 0);
    wave.expect(
        wave.triggered + 100,
        |k| Some(reads.frame(k)),
        "after the power-cycle",
    );
}

#[test]
fn a_period_change_takes_effect_after_the_next_read() {
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(0x700); // first read on tick 259, M-cycle 130 after
    let reads = Reads {
        first: 259,
        interval: 16,
        buffer: 0,
        shift: 0,
    };
    wave.expect(3 + 60, |k| Some(reads.frame(k)), "0x700 before the write");
    wave.bus.write(NR33, 0xF0); // now 0x7F0: 16 ticks apart
    wave.expect(3 + 400, |k| Some(reads.frame(k)), "0x700 then 0x7F0");

    // The same through NR34 without a trigger.
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(0x0F0); // first read on tick 1,811
    let reads = Reads {
        first: 1811,
        interval: 16,
        buffer: 0,
        shift: 0,
    };
    wave.expect(3 + 60, |k| Some(reads.frame(k)), "0x0F0 before the write");
    wave.bus.write(NR34, 0x07);
    wave.expect(3 + 1200, |k| Some(reads.frame(k)), "0x0F0 then 0x7F0");
}

#[test]
fn the_dac_off_silences_and_stops_ch3_and_the_buffer_survives_it() {
    let period = 0x7F0;
    let mut wave = Wave::new();
    wave.run_to(3);
    wave.trigger(period);
    let reads = Reads::after_trigger(period, 0);
    wave.expect(3 + 30, |k| Some(reads.frame(k)), "playing");
    assert_eq!(wave.nr52() & 0x04, 0x04, "CH3 on");
    let buffer = reads.buffer_after(30);

    wave.bus.write(NR30, 0x00);
    assert_eq!(wave.nr52() & 0x04, 0, "the DAC off turns CH3 off");
    wave.expect(3 + 40, |_| None, "DAC off: level 0");

    wave.bus.write(NR30, 0x80);
    assert_eq!(wave.nr52() & 0x04, 0, "the DAC on does not turn CH3 on");
    wave.expect(3 + 50, |_| Some(0), "DAC on, CH3 off: digital 0");

    wave.trigger(period);
    assert_eq!(wave.nr52() & 0x04, 0x04);
    let again = Reads::after_trigger(period, buffer);
    wave.expect(
        wave.triggered + 100,
        |k| Some(again.frame(k)),
        "retriggered: the buffer from before the DAC went off",
    );
}

#[test]
fn length_expiry_outputs_digital_0() {
    let period = 0x7F0;
    let mut wave = Wave::new();
    wave.bus.write(NR31, 0xFF); // length 1
    wave.run_to(3);
    wave.trigger_with(period, 0xC0); // length on; the next event clocks length
    let reads = Reads::after_trigger(period, 0);
    let expiry = EVENT - wave.triggered; // the event ends M-cycle 2048's frame
    assert_ne!(
        reads.frame(expiry + 1),
        0,
        "the test tells the sample from 0"
    );
    wave.expect(
        EVENT + 50,
        |k| Some(if k <= expiry { reads.frame(k) } else { 0 }),
        "length 1",
    );
    assert_eq!(wave.nr52() & 0x04, 0);
}
