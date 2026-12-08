//! A4 (#106): DMG wave RAM access while CH3 plays.
//!
//! The rules (SameBoy `Core/apu.c`, MIT; Pan Docs Obscure Behavior), with
//! A3d's read timing: reads come on ticks `2048 - period + 3`,
//! `+ (2048 - period)`, ... after a trigger, two ticks per M-cycle.
//! - While CH3 is on, a CPU access to FF30-FF3F reaches the byte CH3 is
//!   reading, whatever the address, but only in an M-cycle whose last tick
//!   was a read. Otherwise reads give FF and writes are ignored.
//! - While CH3 is off, wave RAM is ordinary memory.
//! - Retriggering CH3 while it plays, in the M-cycle just before a read,
//!   rewrites the start of wave RAM (Pan Docs): FF30 gets the byte about to
//!   be read if that is one of the first four; otherwise FF30-FF33 get the
//!   aligned four bytes holding it.
//!
//! Gambatte's 14 FF30 ROMs (`gambatte_sound_a4`) check the access rule at
//! periods 0x7FD-0x7FF. No ROM checks the retrigger corruption, and SameBoy
//! records DMG units that corrupt differently; these tests pin Pan Docs'
//! description.

use super::fixture;
use crate::memory::Bus;

const NR30: u16 = 0xFF1A;
const NR31: u16 = 0xFF1B;
const NR32: u16 = 0xFF1C;
const NR33: u16 = 0xFF1D;
const NR34: u16 = 0xFF1E;
const NR52: u16 = 0xFF26;
const WAVE_RAM: u16 = 0xFF30;

/// Sixteen different bytes.
fn initial_wave() -> [u8; 16] {
    std::array::from_fn(|b| (b as u8) << 4 | (15 - b as u8))
}

/// When CH3 reads after a trigger at `period`.
#[derive(Clone, Copy)]
struct Reads {
    first: u64,
    interval: u64,
}

impl Reads {
    fn after_trigger(period: u16) -> Self {
        let interval = 2048 - u64::from(period);
        Reads {
            first: interval + 3,
            interval,
        }
    }

    /// The sample position read on the last tick of the M-cycle `k` after
    /// the trigger, if that tick is a read.
    fn read_on_last_tick(&self, k: u64) -> Option<u64> {
        let tick = 2 * k;
        (tick >= self.first && (tick - self.first).is_multiple_of(self.interval))
            .then(|| ((tick - self.first) / self.interval + 1) % 32)
    }

    /// The position read last, as of the end of M-cycle `k`.
    fn position(&self, k: u64) -> u64 {
        let tick = 2 * k;
        if tick < self.first {
            0
        } else {
            ((tick - self.first) / self.interval + 1) % 32
        }
    }
}

struct Ch3 {
    bus: Bus,
    triggered: u64,
    cycles: u64,
}

impl Ch3 {
    /// APU power-cycled, the test wave loaded, CH3's DAC on, NR32 at full.
    fn new() -> Self {
        let (mut bus, _) = fixture();
        bus.write(NR52, 0x00);
        bus.write(NR52, 0x80);
        for (b, byte) in initial_wave().into_iter().enumerate() {
            bus.write(WAVE_RAM + b as u16, byte);
        }
        bus.write(NR30, 0x80);
        bus.write(NR32, 0x20);
        Ch3 {
            bus,
            triggered: 0,
            cycles: 0,
        }
    }

    fn trigger(&mut self, period: u16) {
        self.bus.write(NR33, period as u8);
        self.bus.write(NR34, 0x80 | (period >> 8) as u8);
        self.triggered = self.cycles;
    }

    /// Runs to `k` M-cycles after the last trigger.
    fn run_to(&mut self, k: u64) {
        while self.cycles < self.triggered + k {
            self.bus.advance_mcycle();
            self.cycles += 1;
        }
    }

    /// Turns CH3 off with its DAC and reads all of wave RAM.
    fn stop_and_dump(&mut self) -> [u8; 16] {
        self.bus.write(NR30, 0x00);
        assert_eq!(self.bus.read(NR52) & 0x04, 0, "CH3 off");
        std::array::from_fn(|b| self.bus.read(WAVE_RAM + b as u16))
    }
}

#[test]
fn reads_while_ch3_plays_see_the_byte_being_read_or_ff() {
    let wave = initial_wave();
    for period in [0x7FF, 0x7FE, 0x7FD, 0x7F0, 0x7EF] {
        let reads = Reads::after_trigger(period);
        let mut ch3 = Ch3::new();
        ch3.trigger(period);
        let mut hits = 0;
        for k in 1..=300 {
            ch3.run_to(k);
            let addr = WAVE_RAM + (k % 16) as u16; // the address does not matter
            let want = match reads.read_on_last_tick(k) {
                Some(position) => {
                    hits += 1;
                    wave[(position / 2) as usize]
                }
                None => 0xFF,
            };
            assert_eq!(
                ch3.bus.read(addr),
                want,
                "period {period:#05X}: read of {addr:04X} {k} M-cycles after the trigger"
            );
        }
        // With an even period every read falls on an odd tick, the first of
        // an M-cycle, so no access ever lands (the 0x7FE ROMs all show FF).
        assert_eq!(
            hits > 0,
            period % 2 == 1,
            "period {period:#05X}: reads land"
        );
    }
}

#[test]
fn writes_while_ch3_plays_reach_only_the_byte_being_read() {
    for period in [0x7FD, 0x7FF] {
        let reads = Reads::after_trigger(period);
        let mut want = initial_wave();
        let mut ch3 = Ch3::new();
        ch3.trigger(period);
        for k in 1..=60u64 {
            ch3.run_to(k);
            let value = 0x80 | k as u8;
            ch3.bus.write(WAVE_RAM + 15, value);
            if let Some(position) = reads.read_on_last_tick(k) {
                want[(position / 2) as usize] = value;
            }
        }
        assert_eq!(ch3.stop_and_dump(), want, "period {period:#05X}");
    }
}

#[test]
fn wave_ram_is_ordinary_memory_while_ch3_is_off() {
    // Before any trigger, with the DAC on.
    let mut ch3 = Ch3::new();
    ch3.run_to(5);
    ch3.bus.write(WAVE_RAM + 3, 0x5A);
    assert_eq!(ch3.bus.read(WAVE_RAM + 3), 0x5A);

    // After a trigger, with the DAC turned off.
    let mut ch3 = Ch3::new();
    ch3.trigger(0x7FF);
    ch3.run_to(10);
    ch3.bus.write(NR30, 0x00);
    for b in 0..16 {
        ch3.bus.write(WAVE_RAM + b, 0xC0 | b as u8);
    }
    for b in 0..16 {
        assert_eq!(ch3.bus.read(WAVE_RAM + b), 0xC0 | b as u8, "FF3{b:X}");
    }

    // After length expiry, with the DAC still on.
    let mut ch3 = Ch3::new();
    ch3.bus.write(NR31, 0xFF); // length 1
    ch3.bus.write(NR33, 0xFF);
    ch3.bus.write(NR34, 0xC7); // trigger with length on
    ch3.triggered = ch3.cycles;
    ch3.run_to(5_000); // well past the next length event
    assert_eq!(ch3.bus.read(NR52) & 0x04, 0, "expired");
    assert_eq!(ch3.bus.read(NR30) & 0x80, 0x80, "DAC still on");
    ch3.bus.write(WAVE_RAM + 9, 0x3C);
    assert_eq!(ch3.bus.read(WAVE_RAM + 9), 0x3C);
}

#[test]
fn retriggering_just_before_a_read_rewrites_the_start_of_wave_ram() {
    // At 0x7F0 the reads fall on odd ticks 19, 35, 51, ...: the first tick of
    // M-cycles 10, 18, 26, ... So a retrigger written after M-cycle 9 + 8n
    // lands just before read n + 1, of position n + 1.
    let period = 0x7F0;
    let reads = Reads::after_trigger(period);
    let wave = initial_wave();
    for n in [3u64, 5, 7, 12, 19, 30, 31] {
        let k = 9 + 8 * n;
        assert_eq!(reads.position(k), n, "read n + 1 is next");
        let next_byte = (n.div_ceil(2) % 16) as usize;
        let mut want = wave;
        if next_byte < 4 {
            want[0] = wave[next_byte];
        } else {
            let block = next_byte & !3;
            want[..4].copy_from_slice(&wave[block..block + 4]);
        }

        let mut ch3 = Ch3::new();
        ch3.trigger(period);
        ch3.run_to(k);
        ch3.trigger(period);
        assert_eq!(
            ch3.stop_and_dump(),
            want,
            "retriggered just before reading byte {next_byte}"
        );
    }
}

#[test]
fn retriggering_at_other_times_leaves_wave_ram_alone() {
    let period = 0x7F0;
    for k in [9 + 8 * 7 - 1, 9 + 8 * 7 + 1, 9 + 8 * 19 - 1, 9 + 8 * 19 + 1] {
        let mut ch3 = Ch3::new();
        ch3.trigger(period);
        ch3.run_to(k);
        ch3.trigger(period);
        assert_eq!(
            ch3.stop_and_dump(),
            initial_wave(),
            "retriggered {k} M-cycles in"
        );
    }

    // Stopped by its DAC just before a read, then triggered again: CH3 was
    // not playing, so nothing is rewritten.
    let k = 9 + 8 * 19;
    let mut ch3 = Ch3::new();
    ch3.trigger(period);
    ch3.run_to(k);
    ch3.bus.write(NR30, 0x00);
    ch3.bus.write(NR30, 0x80);
    ch3.trigger(period);
    assert_eq!(ch3.stop_and_dump(), initial_wave(), "triggered from off");
}
