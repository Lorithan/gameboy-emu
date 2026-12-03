//! #102 G4b: the public clock API on `Cartridge` (MBC3 rule 12, decisions 2
//! and 6). Written ahead of implementation. Expected values are literal, come
//! from big-integer arithmetic done outside Rust (recorded beside each case),
//! or come from the independent one-tick model below, never from production
//! code.
//!
//! Registers in select order: S, M, H, DL, DH (bit 0 day bit 8, bit 6 halt,
//! bit 7 day carry).

use std::{sync::mpsc, thread, time::Duration};

use super::mbc1::{Random, image};
use crate::memory::{Cartridge, ClockRegisters, ClockState, NoClockError};

const SECOND: u64 = 1 << 20;
const HALT: u8 = 0x40;
const CARRY: u8 = 0x80;
/// Seconds in 512 days, the day counter's full cycle.
const CYCLE: u64 = 512 * 86_400;

fn regs([seconds, minutes, hours, days_low, days_high]: [u8; 5]) -> ClockRegisters {
    ClockRegisters {
        seconds,
        minutes,
        hours,
        days_low,
        days_high,
    }
}

fn array(registers: ClockRegisters) -> [u8; 5] {
    [
        registers.seconds,
        registers.minutes,
        registers.hours,
        registers.days_low,
        registers.days_high,
    ]
}

fn state(live: [u8; 5], latched: [u8; 5]) -> ClockState {
    ClockState {
        live: regs(live),
        latched: regs(latched),
    }
}

/// A 64 KiB clock cartridge with RAMG enabled: 0F, or 10 with `ram_code`.
fn clock_cartridge(cartridge_type: u8, ram_code: u8) -> Cartridge {
    let mut cartridge = Cartridge::from_bytes(&image(cartridge_type, 0x01, ram_code))
        .expect("accepted MBC3 clock cartridge");
    cartridge.write(0x0000, 0x0A);
    cartridge
}

fn live(cartridge: &Cartridge) -> [u8; 5] {
    array(cartridge.clock().expect("a clock").live)
}

fn latched(cartridge: &Cartridge) -> [u8; 5] {
    array(cartridge.clock().expect("a clock").latched)
}

/// Reads the five registers through A000 (the latched copy), without latching.
fn read_registers(cartridge: &mut Cartridge) -> [u8; 5] {
    [0x08, 0x09, 0x0A, 0x0B, 0x0C].map(|select| {
        cartridge.write(0x4000, select);
        cartridge.read(0xA000)
    })
}

fn mcycles(cartridge: &mut Cartridge, count: u64) {
    for _ in 0..count {
        cartridge.advance_mcycle();
    }
}

/// Runs `f` on its own thread and fails if it takes longer than `limit`, so an
/// advance done one tick at a time fails instead of hanging the test run.
fn promptly(limit: Duration, what: &str, f: impl FnOnce() + Send + 'static) {
    let (done, finished) = mpsc::channel();
    thread::spawn(move || {
        f();
        done.send(()).unwrap();
    });
    match finished.recv_timeout(limit) {
        Ok(()) => {}
        Err(mpsc::RecvTimeoutError::Timeout) => panic!("{what} took longer than {limit:?}"),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("{what} panicked; its message is printed above")
        }
    }
}

/// One tick under MBC3 rule 10, written independently of production code.
fn tick([s, m, h, dl, dh]: [u8; 5]) -> [u8; 5] {
    let step = |value: u8, last: u8, mask: u8| -> (u8, bool) {
        if value == last {
            (0, true)
        } else {
            (value.wrapping_add(1) & mask, false)
        }
    };
    let (s, carry) = step(s, 59, 0x3F);
    if !carry {
        return [s, m, h, dl, dh];
    }
    let (m, carry) = step(m, 59, 0x3F);
    if !carry {
        return [s, m, h, dl, dh];
    }
    let (h, carry) = step(h, 23, 0x1F);
    if !carry {
        return [s, m, h, dl, dh];
    }
    let day = u16::from(dh & 1) << 8 | u16::from(dl);
    let (day, flag) = if day == 511 { (0, CARRY) } else { (day + 1, 0) };
    [s, m, h, day as u8, (dh & !1) | (day >> 8) as u8 | flag]
}

/// `n` ticks of the model, or none while halted (rule 12).
fn ticks(mut registers: [u8; 5], n: u64) -> [u8; 5] {
    if registers[4] & HALT != 0 {
        return registers;
    }
    for _ in 0..n {
        registers = tick(registers);
    }
    registers
}

// --- reading and loading ----------------------------------------------------------

#[test]
fn only_the_clock_types_report_a_clock_and_a_fresh_one_is_zero() {
    for (cartridge_type, ram_code) in [
        (0x00, 0x00),
        (0x01, 0x00),
        (0x03, 0x03),
        (0x11, 0x00),
        (0x12, 0x02),
        (0x13, 0x03),
        (0x19, 0x00),
        (0x1B, 0x03),
    ] {
        let rom_code = if cartridge_type == 0x00 { 0x00 } else { 0x01 };
        let cartridge = Cartridge::from_bytes(&image(cartridge_type, rom_code, ram_code)).unwrap();
        assert_eq!(cartridge.clock(), None, "type {cartridge_type:02X}");
    }
    for (cartridge_type, ram_code) in [(0x0F, 0x00), (0x10, 0x02), (0x10, 0x03)] {
        let cartridge = Cartridge::from_bytes(&image(cartridge_type, 0x01, ram_code)).unwrap();
        assert_eq!(
            cartridge.clock(),
            Some(state([0; 5], [0; 5])),
            "type {cartridge_type:02X}"
        );
    }
}

#[test]
fn clock_reports_the_live_and_latched_copies_without_side_effects() {
    let mut cartridge = clock_cartridge(0x10, 0x03);
    // Halt, set 1:02:03 on day 260 (DL 04, DH bit 0), latch, then change the
    // live seconds and day.
    let writes = [(0x0C, HALT), (0x0A, 1), (0x09, 2), (0x08, 3), (0x0B, 4)];
    for (select, value) in writes {
        cartridge.write(0x4000, select);
        cartridge.write(0xA000, value);
    }
    cartridge.write(0x4000, 0x0C);
    cartridge.write(0xA000, HALT | 0x01);
    cartridge.write(0x6000, 0x00);
    cartridge.write(0x6000, 0x01);
    cartridge.write(0x4000, 0x08);
    cartridge.write(0xA000, 40);
    cartridge.write(0x4000, 0x0B);
    cartridge.write(0xA000, 9);
    let writes_before = cartridge.ram_writes();

    let expected = state([40, 2, 1, 9, HALT | 0x01], [3, 2, 1, 4, HALT | 0x01]);
    assert_eq!(cartridge.clock(), Some(expected));
    assert_eq!(cartridge.clock(), Some(expected), "a second call");
    assert_eq!(cartridge.ram_writes(), writes_before);
    assert_eq!(read_registers(&mut cartridge), [3, 2, 1, 4, HALT | 0x01]);
}

#[test]
fn load_clock_sets_both_copies() {
    let mut cartridge = clock_cartridge(0x0F, 0x00);
    let loaded = state([12, 34, 5, 0x7B, 0x81], [1, 2, 3, 0x04, 0x40]);
    assert_eq!(cartridge.load_clock(loaded), Ok(()));
    assert_eq!(cartridge.clock(), Some(loaded));
    // The game sees the latched copy without latching, then the live copy
    // once it latches.
    assert_eq!(read_registers(&mut cartridge), [1, 2, 3, 0x04, 0x40]);
    cartridge.write(0x6000, 0x00);
    cartridge.write(0x6000, 0x01);
    assert_eq!(read_registers(&mut cartridge), [12, 34, 5, 0x7B, 0x81]);
}

#[test]
fn load_clock_keeps_only_the_valid_bits() {
    // Footers from other emulators hold whole u32 fields; only these bits
    // reach the registers (rule 6 widths, DH mask C1).
    let mut cartridge = clock_cartridge(0x0F, 0x00);
    cartridge.load_clock(state([0xFF; 5], [0xFF; 5])).unwrap();
    let valid = [0x3F, 0x3F, 0x1F, 0xFF, 0xC1];
    assert_eq!(cartridge.clock(), Some(state(valid, valid)));

    cartridge
        .load_clock(state(
            [0xC0, 0xC0, 0xE0, 0x00, 0x3E],
            [0x7C, 0x40, 0x3A, 0x00, 0x02],
        ))
        .unwrap();
    assert_eq!(
        cartridge.clock(),
        Some(state([0, 0, 0, 0, 0], [0x3C, 0x00, 0x1A, 0x00, 0x00]))
    );
}

#[test]
fn load_clock_leaves_the_phase_the_latch_arming_and_the_write_count() {
    // The sub-second phase carries on across a load.
    let mut cartridge = clock_cartridge(0x0F, 0x00);
    mcycles(&mut cartridge, SECOND / 2);
    let writes_before = cartridge.ram_writes();
    cartridge
        .load_clock(state([10, 20, 3, 0, 0], [0; 5]))
        .unwrap();
    assert_eq!(
        cartridge.ram_writes(),
        writes_before,
        "a load is not a write"
    );
    mcycles(&mut cartridge, SECOND / 2 - 1);
    assert_eq!(live(&cartridge), [10, 20, 3, 0, 0], "one M-cycle early");
    mcycles(&mut cartridge, 1);
    assert_eq!(live(&cartridge), [11, 20, 3, 0, 0], "the phase was kept");

    // A latch armed before the load still fires after it.
    let mut cartridge = clock_cartridge(0x0F, 0x00);
    cartridge.write(0x6000, 0x00);
    cartridge
        .load_clock(state([7, 8, 9, 10, 0], [0; 5]))
        .unwrap();
    cartridge.write(0x6000, 0x01);
    assert_eq!(latched(&cartridge), [7, 8, 9, 10, 0], "arming was kept");

    // A loaded halt bit halts the clock.
    let mut cartridge = clock_cartridge(0x0F, 0x00);
    cartridge
        .load_clock(state([5, 6, 7, 8, HALT], [0; 5]))
        .unwrap();
    mcycles(&mut cartridge, 2 * SECOND);
    assert_eq!(live(&cartridge), [5, 6, 7, 8, HALT]);
}

#[test]
fn load_clock_without_a_clock_is_refused_and_changes_nothing() {
    for (cartridge_type, rom_code, ram_code) in [
        (0x00, 0x00, 0x00),
        (0x03, 0x01, 0x03),
        (0x11, 0x01, 0x00),
        (0x13, 0x01, 0x03),
        (0x1B, 0x01, 0x03),
    ] {
        let mut cartridge =
            Cartridge::from_bytes(&image(cartridge_type, rom_code, ram_code)).unwrap();
        cartridge.write(0x0000, 0x0A);
        if !cartridge.ram().is_empty() {
            cartridge.write(0xA000, 0x5A);
        }
        let ram = cartridge.ram().to_vec();
        let writes = cartridge.ram_writes();
        let reads = [0x0Cu8, 0x00].map(|select| {
            cartridge.write(0x4000, select);
            cartridge.read(0xA000)
        });

        assert_eq!(
            cartridge.load_clock(state([1; 5], [2; 5])),
            Err(NoClockError),
            "type {cartridge_type:02X}"
        );
        assert_eq!(cartridge.clock(), None);
        assert!(cartridge.ram() == ram.as_slice());
        assert_eq!(cartridge.ram_writes(), writes);
        let after = [0x0Cu8, 0x00].map(|select| {
            cartridge.write(0x4000, select);
            cartridge.read(0xA000)
        });
        assert_eq!(after, reads, "type {cartridge_type:02X}");
    }
}

#[test]
fn no_clock_error_is_a_std_error() {
    fn error<E: std::error::Error + Clone + Copy + Eq>(_: E) {}
    error(NoClockError);
    assert!(!NoClockError.to_string().is_empty());
}

// --- advancing (rule 12) --------------------------------------------------------------

/// (live before, seconds, live after)
type Advance = ([u8; 5], u64, [u8; 5]);

#[test]
fn advancing_by_whole_seconds_matches_literal_cases() {
    let max = u64::MAX;
    let cases: [Advance; 24] = [
        ([0, 0, 0, 0, 0], 0, [0, 0, 0, 0, 0]),
        ([0, 0, 0, 0, 0], 1, [1, 0, 0, 0, 0]),
        ([0, 0, 0, 0, 0], 59, [59, 0, 0, 0, 0]),
        ([0, 0, 0, 0, 0], 60, [0, 1, 0, 0, 0]),
        ([0, 0, 0, 0, 0], 3_600, [0, 0, 1, 0, 0]),
        ([0, 0, 0, 0, 0], 86_399, [59, 59, 23, 0, 0]),
        ([0, 0, 0, 0, 0], 86_400, [0, 0, 0, 1, 0]),
        ([0, 0, 0, 0, 0], 256 * 86_400, [0, 0, 0, 0, 0x01]),
        ([0, 0, 0, 0, 0], CYCLE - 1, [59, 59, 23, 0xFF, 0x01]),
        ([0, 0, 0, 0, 0], CYCLE, [0, 0, 0, 0, CARRY]),
        // Day 263 03:10:05 to day 511 23:59:59, then one more second.
        ([5, 10, 3, 7, 0x01], 21_502_194, [59, 59, 23, 0xFF, 0x01]),
        ([5, 10, 3, 7, 0x01], 21_502_195, [0, 0, 0, 0, CARRY]),
        // The carry is sticky and set only once however many cycles pass.
        ([0, 0, 0, 0, CARRY], 3 * CYCLE + 5, [5, 0, 0, 0, CARRY]),
        ([59, 59, 23, 0xFF, CARRY | 0x01], 1, [0, 0, 0, 0, CARRY]),
        // Out-of-range values first count back into range without carrying
        // (64 + 4 x 3,600 ticks for 28:63:60; 8 x 3,600 for 24:00:00).
        ([60, 63, 28, 9, 0], 14_464, [0, 0, 0, 9, 0]),
        ([60, 63, 28, 9, 0], 14_463, [59, 59, 31, 9, 0]),
        ([0, 0, 24, 3, 0], 28_800, [0, 0, 0, 3, 0]),
        // ...and stop wherever the seconds run out.
        ([0, 5, 25, 228, 0x01], 124, [4, 7, 25, 228, 0x01]),
        // Halted: nothing moves, whatever n is.
        ([5, 5, 5, 5, HALT], 1_000_000, [5, 5, 5, 5, HALT]),
        (
            [60, 63, 31, 0xFF, HALT | CARRY | 0x01],
            max,
            [60, 63, 31, 0xFF, HALT | CARRY | 0x01],
        ),
        // u64::MAX and 2^63 seconds, worked out with Perl's bigint:
        // (start seconds + n) div and mod 86,400, days mod 512, carry set.
        ([0, 0, 0, 0, 0], max, [15, 0, 7, 0x89, CARRY]),
        ([60, 63, 28, 9, 0], max, [11, 59, 2, 0x92, CARRY]),
        ([0, 0, 24, 3, 0], max, [15, 0, 23, 0x8B, CARRY]),
        (
            [30, 15, 12, 100, 0],
            1 << 63,
            [38, 45, 3, 0xA9, CARRY | 0x01],
        ),
    ];
    // Under a time limit, since four cases advance by 2^63 seconds or more.
    promptly(Duration::from_secs(20), "the literal cases", move || {
        for (before, seconds, after) in cases {
            let mut cartridge = clock_cartridge(0x0F, 0x00);
            cartridge.load_clock(state(before, [0; 5])).unwrap();
            cartridge.advance_clock(seconds);
            assert_eq!(live(&cartridge), after, "{before:?} + {seconds}");
        }
    });
}

#[test]
fn advancing_matches_the_tick_model_from_random_states() {
    let mut random = Random(0x243F_6A88_85A3_08D3);
    for case in 0..400 {
        // Any register value, often out of range, sometimes carried or
        // halted, sometimes right before a rollover.
        let mut before = [
            random.below(64) as u8,
            random.below(64) as u8,
            random.below(32) as u8,
            random.next() as u8,
            (random.below(2) as u8)
                | if random.below(4) == 0 { CARRY } else { 0 }
                | if random.below(8) == 0 { HALT } else { 0 },
        ];
        if random.below(4) == 0 {
            before[..3].copy_from_slice(&[59, 59, 23]);
        }
        let seconds = match random.below(4) {
            0 => random.below(70_000),
            1 => random.below(90_000) + 86_400 * random.below(3),
            _ => random.below(400),
        };
        let mut cartridge = clock_cartridge(0x10, 0x02);
        cartridge.load_clock(state(before, [0; 5])).unwrap();
        cartridge.advance_clock(seconds);
        assert_eq!(
            live(&cartridge),
            ticks(before, seconds),
            "case {case}: {before:?} + {seconds}"
        );
    }
}

#[test]
fn advancing_in_pieces_equals_advancing_at_once() {
    let mut random = Random(0x1319_8A2E_0370_7344);
    for case in 0..50 {
        let before = [
            random.below(64) as u8,
            random.below(64) as u8,
            random.below(32) as u8,
            random.next() as u8,
            random.below(2) as u8,
        ];
        let pieces: Vec<u64> = (0..1 + random.below(6))
            .map(|_| random.below(200_000))
            .collect();
        let mut whole = clock_cartridge(0x0F, 0x00);
        whole.load_clock(state(before, [0; 5])).unwrap();
        whole.advance_clock(pieces.iter().sum());
        let mut split = clock_cartridge(0x0F, 0x00);
        split.load_clock(state(before, [0; 5])).unwrap();
        for &piece in &pieces {
            split.advance_clock(piece);
        }
        assert_eq!(
            live(&split),
            live(&whole),
            "case {case}: {before:?} {pieces:?}"
        );
    }
}

#[test]
fn advancing_leaves_the_latched_copy_the_phase_and_the_write_count() {
    let mut cartridge = clock_cartridge(0x0F, 0x00);
    cartridge
        .load_clock(state([0, 0, 0, 0, 0], [9, 8, 7, 6, 0x01]))
        .unwrap();
    mcycles(&mut cartridge, SECOND / 4);
    let writes = cartridge.ram_writes();

    cartridge.advance_clock(100);
    assert_eq!(live(&cartridge), [40, 1, 0, 0, 0]);
    assert_eq!(latched(&cartridge), [9, 8, 7, 6, 0x01], "latched untouched");
    assert_eq!(read_registers(&mut cartridge), [9, 8, 7, 6, 0x01]);
    assert_eq!(cartridge.ram_writes(), writes, "advancing is not a write");

    // The quarter second already counted still counts.
    mcycles(&mut cartridge, SECOND - SECOND / 4 - 1);
    assert_eq!(live(&cartridge), [40, 1, 0, 0, 0], "one M-cycle early");
    mcycles(&mut cartridge, 1);
    assert_eq!(live(&cartridge), [41, 1, 0, 0, 0], "the phase was kept");
}

#[test]
fn advancing_without_a_clock_does_nothing() {
    for (cartridge_type, rom_code, ram_code) in
        [(0x00, 0x00, 0x00), (0x13, 0x01, 0x03), (0x1B, 0x01, 0x03)]
    {
        let mut cartridge =
            Cartridge::from_bytes(&image(cartridge_type, rom_code, ram_code)).unwrap();
        let ram = cartridge.ram().to_vec();
        cartridge.advance_clock(u64::MAX);
        cartridge.advance_clock(1);
        assert_eq!(cartridge.clock(), None);
        assert!(cartridge.ram() == ram.as_slice());
        assert_eq!(cartridge.ram_writes(), 0);
    }
}

#[test]
fn large_advances_finish_promptly() {
    // A host clock set years ahead must not freeze the frontend. Out-of-range
    // starts need up to 29,044 single ticks before the arithmetic applies;
    // everything else must take bounded time. The limit is generous for a
    // debug build.
    promptly(Duration::from_secs(20), "40 large advances", || {
        let starts = [
            [0, 0, 0, 0, 0],
            [60, 60, 24, 0, 0],
            [63, 63, 31, 0xFF, 0x01],
            [59, 59, 23, 0xFF, CARRY | 0x01],
        ];
        for start in starts {
            for seconds in [u64::MAX, u64::MAX - 1, 1 << 63, 1 << 40, 10 * 365 * 86_400] {
                let mut cartridge = clock_cartridge(0x0F, 0x00);
                cartridge.load_clock(state(start, [0; 5])).unwrap();
                cartridge.advance_clock(seconds);
                cartridge.advance_clock(seconds);
            }
        }
    });
}
