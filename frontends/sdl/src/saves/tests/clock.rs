//! #99 G5: save files for clock cartridges (docs/tasks/MAPPERS.md, decisions
//! 3 and 6 and the "G5 test contract"). Written ahead of implementation.
//!
//! A clock cartridge's `.sav` is its RAM, then the 48-byte footer that BGB
//! and VBA-M write: the live and latched clock registers and the UNIX time of
//! the save. Reading accepts RAM + 48, RAM + 44 (a 32-bit timestamp) or RAM
//! alone (a fresh clock); any other length is `WrongSize` and the file is
//! kept. Writing always produces 48 bytes, and `flush` always writes for a
//! clock cartridge. The wall time is passed in, so timestamps are exact.

use std::{
    fs,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use gameboy_emu::memory::{Cartridge, ClockFooter, ClockRegisters, ClockState, RamLengthError};

use super::{ScratchDirectory, cartridge, ms, open, save_bytes};
use crate::saves::{OpenError, QUIET, SaveFile};

/// 2025-01-01T00:00:00Z.
const TIME: u64 = 1_735_689_600;

fn wall(seconds: u64, nanos: u32) -> SystemTime {
    UNIX_EPOCH + Duration::new(seconds, nanos)
}

/// The clock cartridges, with their RAM size: MBC3+TIMER+RAM+BATTERY with 32
/// and 8 KiB, and MBC3+TIMER+BATTERY with none.
const CLOCKS: [(u8, u8, usize); 3] = [(0x10, 0x03, 0x8000), (0x10, 0x02, 0x2000), (0x0F, 0x00, 0)];

fn regs([seconds, minutes, hours, days_low, days_high]: [u8; 5]) -> ClockRegisters {
    ClockRegisters {
        seconds,
        minutes,
        hours,
        days_low,
        days_high,
    }
}

fn state(live: [u8; 5], latched: [u8; 5]) -> ClockState {
    ClockState {
        live: regs(live),
        latched: regs(latched),
    }
}

fn fresh() -> ClockState {
    state([0; 5], [0; 5])
}

/// An in-range example with both day bits and the carry set.
fn example() -> ClockState {
    state([12, 34, 5, 0x67, 0x81], [11, 33, 4, 0x66, 0x01])
}

fn footer_bytes(state: ClockState, timestamp: u64) -> [u8; 48] {
    ClockFooter { state, timestamp }.to_bytes()
}

fn file(ram: &[u8], footer: &[u8]) -> Vec<u8> {
    [ram, footer].concat()
}

/// Writes clock registers through the bus, as a game would: RAMG on, select
/// the register, write it. These count as RAM writes.
fn write_clock(cartridge: &mut Cartridge, select: u8, value: u8) {
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0x4000, select);
    cartridge.write(0xA000, value);
}

fn flush(save: &mut SaveFile, cartridge: &Cartridge, wall: SystemTime) {
    save.flush(cartridge, wall).expect("flush writes");
}

// --- writing ---------------------------------------------------------------

#[test]
fn a_clock_save_is_the_ram_then_a_48_byte_footer() {
    for (cartridge_type, ram_code, ram_len) in CLOCKS {
        let dir = ScratchDirectory::create();
        let mut clock = cartridge(cartridge_type, ram_code);
        let mut save = open(&dir, &mut clock);
        assert_eq!(save.footer_timestamp(), None, "no file, no footer");

        clock.load_clock(example()).unwrap();
        if ram_len > 0 {
            clock.write(0x0000, 0x0A);
            clock.write(0x4000, 0x00);
            clock.write(0xA000, 0x5A);
        }
        flush(&mut save, &clock, wall(TIME, 999_999_999));

        let written = fs::read(dir.save()).unwrap();
        assert_eq!(written.len(), ram_len + 48, "type {cartridge_type:02X}");
        assert!(written[..ram_len] == *clock.ram(), "RAM first");
        assert_eq!(
            written[ram_len..],
            footer_bytes(example(), TIME),
            "type {cartridge_type:02X}: the footer, timestamp truncated"
        );
        assert!(!dir.temp().exists());
    }
}

#[test]
fn flush_always_writes_for_a_clock_cartridge() {
    for (cartridge_type, ram_code, ram_len) in CLOCKS {
        let dir = ScratchDirectory::create();
        let mut clock = cartridge(cartridge_type, ram_code);
        let mut save = open(&dir, &mut clock);

        // No writes at all: written anyway, so the footer's time is current.
        flush(&mut save, &clock, wall(TIME, 0));
        assert_eq!(
            fs::read(dir.save()).unwrap(),
            file(&vec![0; ram_len], &footer_bytes(fresh(), TIME)),
            "type {cartridge_type:02X}"
        );

        // And again, over whatever is there.
        fs::write(dir.save(), b"marker").unwrap();
        flush(&mut save, &clock, wall(TIME + 60, 0));
        assert_eq!(
            fs::read(dir.save()).unwrap(),
            file(&vec![0; ram_len], &footer_bytes(fresh(), TIME + 60)),
            "type {cartridge_type:02X}: rewritten"
        );
    }
}

#[test]
fn the_timestamp_is_whole_unix_seconds_and_never_negative() {
    let dir = ScratchDirectory::create();
    let mut clock = cartridge(0x0F, 0x00);
    let mut save = open(&dir, &mut clock);
    for (now, expected) in [
        (wall(0, 0), 0),
        (wall(1, 999_999_999), 1),
        (wall(u64::from(u32::MAX), 0), u64::from(u32::MAX)),
        (wall(1 << 32, 0), 1 << 32),
        (wall(TIME, 500_000_000), TIME),
    ] {
        flush(&mut save, &clock, now);
        assert_eq!(
            fs::read(dir.save()).unwrap(),
            footer_bytes(fresh(), expected),
            "{now:?}"
        );
    }
    // Before 1970 (when the host can say so): zero, not an error.
    if let Some(before) = UNIX_EPOCH.checked_sub(Duration::from_secs(1)) {
        flush(&mut save, &clock, before);
        assert_eq!(fs::read(dir.save()).unwrap(), footer_bytes(fresh(), 0));
    }
}

#[test]
fn an_autosave_writes_the_footer_but_the_clock_alone_never_triggers_one() {
    let dir = ScratchDirectory::create();
    let mut clock = cartridge(0x10, 0x02);
    let mut save = open(&dir, &mut clock);
    let t = Instant::now();

    // Advancing the clock and running it are not writes.
    clock.advance_clock(3_600);
    assert!(!save.tick(&clock, t, wall(TIME, 0)).unwrap());
    assert!(
        !save
            .tick(&clock, t + ms(3_600_000), wall(TIME + 3_600, 0))
            .unwrap()
    );
    assert!(!dir.save().exists());

    // A clock register write is, and the autosave carries the footer.
    write_clock(&mut clock, 0x0A, 7); // hours
    assert!(
        !save
            .tick(&clock, t + ms(3_600_000), wall(TIME + 3_600, 0))
            .unwrap()
    );
    assert!(
        save.tick(
            &clock,
            t + ms(3_600_000) + QUIET,
            wall(TIME + 3_602, 250_000_000)
        )
        .unwrap()
    );
    let expected = clock.clock().unwrap();
    assert_eq!(expected.live.hours, 7);
    assert_eq!(
        fs::read(dir.save()).unwrap(),
        file(clock.ram(), &footer_bytes(expected, TIME + 3_602))
    );
}

// --- reading ---------------------------------------------------------------

#[test]
fn a_48_byte_footer_is_loaded() {
    for (cartridge_type, ram_code, ram_len) in CLOCKS {
        let dir = ScratchDirectory::create();
        let ram = save_bytes(ram_len);
        let data = file(&ram, &footer_bytes(example(), 0x0102_0304_0506_0708));
        fs::write(dir.save(), &data).unwrap();

        let mut clock = cartridge(cartridge_type, ram_code);
        let save = open(&dir, &mut clock);
        assert!(clock.ram() == ram.as_slice(), "type {cartridge_type:02X}");
        assert_eq!(clock.clock(), Some(example()));
        assert_eq!(save.footer_timestamp(), Some(0x0102_0304_0506_0708));
        assert_eq!(fs::read(dir.save()).unwrap(), data, "file unchanged");
    }
}

#[test]
fn a_44_byte_footer_is_loaded_with_an_unsigned_32_bit_timestamp() {
    for (cartridge_type, ram_code, ram_len) in CLOCKS {
        for timestamp in [TIME, 0xFFFF_FFFF] {
            let dir = ScratchDirectory::create();
            let ram = save_bytes(ram_len);
            let data = file(&ram, &footer_bytes(example(), timestamp)[..44]);
            fs::write(dir.save(), &data).unwrap();

            let mut clock = cartridge(cartridge_type, ram_code);
            let save = open(&dir, &mut clock);
            assert!(clock.ram() == ram.as_slice(), "type {cartridge_type:02X}");
            assert_eq!(clock.clock(), Some(example()));
            assert_eq!(save.footer_timestamp(), Some(timestamp));
            assert_eq!(fs::read(dir.save()).unwrap(), data, "file unchanged");
        }
    }
}

#[test]
fn a_save_without_a_footer_loads_the_ram_and_a_fresh_clock() {
    for (cartridge_type, ram_code, ram_len) in CLOCKS {
        let dir = ScratchDirectory::create();
        let ram = save_bytes(ram_len);
        fs::write(dir.save(), &ram).unwrap(); // empty for 0F
        let mut clock = cartridge(cartridge_type, ram_code);
        let mut save = open(&dir, &mut clock);
        assert!(clock.ram() == ram.as_slice(), "type {cartridge_type:02X}");
        assert_eq!(clock.clock(), Some(fresh()));
        assert_eq!(save.footer_timestamp(), None);

        // The next save gains a footer.
        flush(&mut save, &clock, wall(TIME, 0));
        assert_eq!(
            fs::read(dir.save()).unwrap(),
            file(&ram, &footer_bytes(fresh(), TIME))
        );
    }
}

#[test]
fn a_footer_is_masked_by_load_clock() {
    // VBA-M keeps the whole 9-bit day count in its days field, and a foreign
    // file can hold anything; the clock keeps only the valid bits.
    let dir = ScratchDirectory::create();
    let mut footer = [0u8; 48];
    for (index, field) in [
        0x0000_00FFu32, // S
        0x0000_00FF,    // M
        0x0000_00FF,    // H
        0x0000_01C8,    // DL: VBA-M's day 456
        0x0000_00FF,    // DH
        0x0000_00FF,
        0x0000_00FF,
        0x0000_00FF,
        0x0000_00FF,
        0x0000_00FF,
    ]
    .iter()
    .enumerate()
    {
        footer[index * 4..index * 4 + 4].copy_from_slice(&field.to_le_bytes());
    }
    footer[40..].copy_from_slice(&TIME.to_le_bytes());
    fs::write(dir.save(), footer).unwrap();

    let mut clock = cartridge(0x0F, 0x00);
    let save = open(&dir, &mut clock);
    assert_eq!(
        clock.clock(),
        Some(state(
            [0x3F, 0x3F, 0x1F, 0xC8, 0xC1],
            [0x3F, 0x3F, 0x1F, 0xFF, 0xC1]
        ))
    );
    assert_eq!(save.footer_timestamp(), Some(TIME));
}

#[test]
fn other_lengths_are_refused_and_the_file_kept() {
    for (cartridge_type, ram_code, ram_len) in CLOCKS {
        let mut lengths = vec![
            ram_len + 1,
            ram_len + 4,
            ram_len + 40,
            ram_len + 43,
            ram_len + 45,
            ram_len + 47,
            ram_len + 49,
            ram_len + 88,
            ram_len + 96,
        ];
        if ram_len > 0 {
            lengths.extend([0, ram_len - 1, ram_len - 48, 2 * ram_len + 48]);
        }
        for len in lengths {
            let dir = ScratchDirectory::create();
            let data = save_bytes(len);
            fs::write(dir.save(), &data).unwrap();
            let mut clock = cartridge(cartridge_type, ram_code);
            match SaveFile::open(&dir.rom(), &mut clock) {
                Err(OpenError::WrongSize(error)) => assert_eq!(
                    error,
                    RamLengthError {
                        actual: len,
                        expected: ram_len + 48
                    },
                    "type {cartridge_type:02X}, {len} bytes"
                ),
                other => panic!(
                    "type {cartridge_type:02X}, {len} bytes: expected WrongSize, got {other:?}"
                ),
            }
            assert!(
                clock.ram().iter().all(|&b| b == 0),
                "type {cartridge_type:02X}, {len} bytes: RAM not loaded"
            );
            assert_eq!(
                clock.clock(),
                Some(fresh()),
                "type {cartridge_type:02X}, {len} bytes: clock not loaded"
            );
            assert_eq!(fs::read(dir.save()).unwrap(), data, "{len} bytes: kept");
        }
    }
}

#[test]
fn a_save_round_trips_through_reopening() {
    let dir = ScratchDirectory::create();
    let mut clock = cartridge(0x10, 0x03);
    let mut save = open(&dir, &mut clock);

    clock.write(0x0000, 0x0A);
    clock.write(0x4000, 0x02);
    clock.write(0xA123, 0x99); // RAM bank 2
    write_clock(&mut clock, 0x08, 30); // seconds
    write_clock(&mut clock, 0x0C, 0x01); // day bit 8
    clock.write(0x6000, 0x00);
    clock.write(0x6000, 0x01); // latch
    clock.advance_clock(86_400 + 61);
    let before = clock.clock().unwrap();
    assert_eq!(before.live, regs([31, 1, 0, 1, 0x01]));
    assert_eq!(before.latched, regs([30, 0, 0, 0, 0x01]));
    flush(&mut save, &clock, wall(TIME + 7, 0));

    let mut reopened = cartridge(0x10, 0x03);
    let save = open(&dir, &mut reopened);
    assert!(reopened.ram() == clock.ram());
    assert_eq!(reopened.ram()[0x4123], 0x99);
    assert_eq!(reopened.clock(), Some(before));
    assert_eq!(save.footer_timestamp(), Some(TIME + 7));
}

#[test]
fn cartridges_without_a_clock_have_no_footer() {
    // MBC1 and MBC3 with RAM and a battery but no timer.
    for (cartridge_type, ram_code, ram_len) in [(0x03, 0x02, 0x2000), (0x13, 0x03, 0x8000)] {
        let dir = ScratchDirectory::create();
        fs::write(dir.save(), save_bytes(ram_len)).unwrap();
        let mut battery = cartridge(cartridge_type, ram_code);
        let mut save = open(&dir, &mut battery);
        assert_eq!(battery.clock(), None);
        assert_eq!(save.footer_timestamp(), None, "type {cartridge_type:02X}");

        // A footer is not accepted either.
        let other = ScratchDirectory::create();
        let with_footer = file(&save_bytes(ram_len), &footer_bytes(example(), TIME));
        fs::write(other.save(), &with_footer).unwrap();
        let mut refused = cartridge(cartridge_type, ram_code);
        assert!(matches!(
            SaveFile::open(&other.rom(), &mut refused),
            Err(OpenError::WrongSize(RamLengthError { expected, .. })) if expected == ram_len
        ));

        // Flushing writes RAM alone, and only after a write.
        flush(&mut save, &battery, wall(TIME, 0));
        assert_eq!(fs::read(dir.save()).unwrap(), save_bytes(ram_len), "kept");
        battery.write(0x0000, 0x0A);
        battery.write(0xA000, 0x42);
        flush(&mut save, &battery, wall(TIME, 0));
        assert_eq!(fs::read(dir.save()).unwrap(), battery.ram());
    }
}
