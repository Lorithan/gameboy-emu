//! #128 OAM DMA bus conflicts and FEA0-FEFF reads, black-box through Bus,
//! against the decisions in docs/tasks/ACCURACY.md. Written ahead of
//! implementation.
//!
//! As in `oam_dma`, a write to FF46 is the CPU access of M0, and the CPU
//! access of Mk comes after k calls to `advance_mcycle`. The models below are
//! independent of production routing. What a second access in the same
//! M-cycle would see is never checked: a CPU makes one access per M-cycle.

use super::{Bus, Cartridge};

const OAM: u16 = 0xFE00;
const OAM_LEN: u16 = 0xA0;

/// A page from every source region, with both ends of each, and the E0-FF
/// pages that read WRAM.
const SOURCES: [u8; 12] = [
    0x00, 0x3F, 0x40, 0x7F, 0x80, 0x9F, 0xA0, 0xBF, 0xC0, 0xDF, 0xE0, 0xFF,
];

/// Addresses of every CPU region below FE00. Their low bytes are above 9F,
/// so no transfer ever copies them.
const TARGETS: [u16; 14] = [
    0x00F0, 0x3FF0, 0x40F0, 0x7FF0, 0x80F0, 0x9FF0, 0xA0F0, 0xBFF0, 0xC0F0, 0xDEF0, 0xDFF0, 0xE1F0,
    0xFCF0, 0xFDF0,
];

fn pattern(addr: u16, step: u8, seed: u8) -> u8 {
    (addr as u8).wrapping_mul(step) ^ (addr >> 8) as u8 ^ seed
}

/// A 64 KiB MBC1 cartridge with 8 KiB of RAM. Bank 1 is mapped at 4000, so
/// offsets below 8000 equal addresses.
fn rom() -> Vec<u8> {
    let mut rom: Vec<u8> = (0..0x1_0000u32)
        .map(|offset| pattern(offset as u16, 13, 0x5A))
        .collect();
    rom[0x0134..0x0150].fill(0);
    rom[0x0147] = 0x03; // MBC1 with RAM and battery.
    rom[0x0148] = 0x01; // 64 KiB.
    rom[0x0149] = 0x02; // 8 KiB of RAM.
    rom[0x014D] = rom[0x0134..0x014D]
        .iter()
        .fold(0u8, |sum, byte| sum.wrapping_sub(*byte).wrapping_sub(1));
    rom
}

/// What `addr` holds after `bus()`, for addresses below FE00.
fn stored(rom: &[u8], addr: u16) -> u8 {
    match addr {
        0x0000..=0x7FFF => rom[usize::from(addr)],
        0x8000..=0x9FFF => pattern(addr, 7, 0x3C),
        0xA000..=0xBFFF => pattern(addr, 5, 0x99),
        0xC000..=0xDFFF => pattern(addr, 11, 0xC3),
        0xE000..=0xFDFF => pattern(addr - 0x2000, 11, 0xC3),
        _ => unreachable!("{addr:04X} is not plain memory"),
    }
}

/// Byte `index` of a transfer from `page`.
fn source_byte(rom: &[u8], page: u8, index: u32) -> u8 {
    let page = if page >= 0xE0 { page - 0x20 } else { page };
    stored(rom, (u16::from(page) << 8) + index as u16)
}

/// Decision 1: VRAM is one bus, everything else below FE00 the other.
fn same_bus(page: u8, addr: u16) -> bool {
    let vram_source = (0x80..0xA0).contains(&page);
    let vram_access = (0x8000..0xA000).contains(&addr);
    addr < 0xFE00 && vram_source == vram_access
}

/// The OAM index a transfer written at M0 copies at Mk, if it is active.
fn copied_at(k: u32) -> Option<u32> {
    (2..=161).contains(&k).then(|| k - 2)
}

/// Patterned memory, cartridge RAM enabled, OAM filled with 5A, LCD off.
fn bus(rom: &[u8]) -> Bus {
    let mut bus = Bus::new(Cartridge::from_bytes(rom).unwrap());
    bus.write(0xFF40, 0x11);
    bus.write(0x0000, 0x0A);
    for addr in 0x8000..=0xDFFF {
        bus.write(addr, stored(rom, addr));
    }
    for addr in OAM..OAM + OAM_LEN {
        bus.write(addr, 0x5A);
    }
    bus
}

fn oam(bus: &Bus) -> Vec<u8> {
    (OAM..OAM + OAM_LEN).map(|addr| bus.read(addr)).collect()
}

/// A varied value that is never the one that enables cartridge RAM.
fn written(k: u32, target: usize) -> u8 {
    let value = (k * 29 + target as u32 * 71) as u8 ^ 0x6B;
    if value & 0x0F == 0x0A {
        value ^ 1
    } else {
        value
    }
}

#[test]
fn reads_on_the_dma_bus_return_the_byte_being_copied() {
    // Decisions 1 and 2, for every source region against every CPU region at
    // every M-cycle, with the edges at M1/M2 and M161/M162.
    let rom = rom();
    for page in SOURCES {
        let mut bus = bus(&rom);
        bus.write(0xFF46, page);
        for k in 1..=166 {
            bus.advance_mcycle();
            for addr in TARGETS {
                let expected = match copied_at(k) {
                    Some(index) if same_bus(page, addr) => source_byte(&rom, page, index),
                    _ => stored(&rom, addr),
                };
                assert_eq!(
                    bus.read(addr),
                    expected,
                    "source {page:02X}, M{k}, read {addr:04X}"
                );
            }
        }
    }
}

#[test]
fn the_two_buses_cover_every_address_below_fe00_and_nothing_above() {
    // Decision 1's edges, exhaustively: each address is on exactly one bus;
    // OAM and FEA0-FEFF read FF; FF00 and up read as without a transfer.
    let rom = rom();
    for page in [0x12, 0x85, 0xA3, 0xC7] {
        let mut bus = bus(&rom);
        let mut reference = self::bus(&rom);
        bus.write(0xFF46, page);
        for _ in 0..52 {
            bus.advance_mcycle();
            reference.advance_mcycle();
        }
        for addr in 0..=u16::MAX {
            let expected = match addr {
                0x0000..=0xFDFF if same_bus(page, addr) => source_byte(&rom, page, 50),
                0x0000..=0xFDFF => stored(&rom, addr),
                0xFE00..=0xFEFF => 0xFF,
                0xFF46 => page,
                0xFF00..=0xFFFF => reference.read(addr),
            };
            assert_eq!(bus.read(addr), expected, "source {page:02X}, {addr:04X}");
        }
    }
}

#[test]
fn writes_on_the_dma_bus_change_the_oam_byte_and_not_their_target() {
    // Decision 3: one write per M-cycle, to RAM of every kind. Before M2,
    // after M161 and on the other bus they land as usual.
    let rom = rom();
    for page in SOURCES {
        for (number, addr) in TARGETS.into_iter().enumerate() {
            if addr < 0x8000 {
                continue; // Mapper registers: the next test.
            }
            let mut bus = bus(&rom);
            let mut held = stored(&rom, addr);
            let mut expected: Vec<u8> = (0..160).map(|i| source_byte(&rom, page, i)).collect();
            bus.write(0xFF46, page);
            for k in 1..=166 {
                bus.advance_mcycle();
                let label = format!("source {page:02X}, M{k}, {addr:04X}");
                let value = written(k, number);
                match copied_at(k) {
                    Some(index) if same_bus(page, addr) => {
                        bus.write(addr, value);
                        let byte = &mut expected[index as usize];
                        *byte = if page >= 0xC0 { *byte & value } else { value };
                    }
                    _ => {
                        assert_eq!(bus.read(addr), held, "before the write: {label}");
                        bus.write(addr, value);
                        held = value;
                        assert_eq!(bus.read(addr), held, "after the write: {label}");
                    }
                }
            }
            assert_eq!(
                oam(&bus),
                expected,
                "source {page:02X}, writes to {addr:04X}"
            );
            // The write at M166 landed, and no neighbour changed.
            for other in TARGETS {
                let echoes =
                    |a: u16, b: u16| a >= 0xC000 && b >= 0xC000 && a % 0x2000 == b % 0x2000;
                let want = if other == addr || echoes(other, addr) {
                    held
                } else {
                    stored(&rom, other)
                };
                assert_eq!(
                    bus.read(other),
                    want,
                    "source {page:02X}, {other:04X} after writes to {addr:04X}"
                );
            }
        }
    }
}

#[test]
fn mapper_registers_are_reached_only_from_the_other_bus() {
    // Decision 3: a bank switch or RAM disable during a transfer from ROM,
    // cartridge RAM or WRAM is lost; during one from VRAM it works.
    let rom = rom();
    for page in SOURCES {
        for k in [2u32, 3, 80, 160, 161] {
            let mut bus = bus(&rom);
            bus.write(0xFF46, page);
            for _ in 0..k {
                bus.advance_mcycle();
            }
            bus.write(0x2000, 0x02);
            if k < 161 {
                bus.advance_mcycle();
                bus.write(0x0000, 0x00);
            }
            for _ in 0..170 {
                bus.advance_mcycle();
            }
            let label = format!("source {page:02X}, M{k}");
            let lost = same_bus(page, 0x2000);
            let bank = if lost { 1 } else { 2 };
            assert_eq!(
                bus.read(0x4567),
                rom[bank * 0x4000 + 0x567],
                "bank, {label}"
            );
            let ram = if lost || k == 161 {
                stored(&rom, 0xA123)
            } else {
                0xFF
            };
            assert_eq!(bus.read(0xA123), ram, "RAM enable, {label}");
            let mut expected: Vec<u8> = (0..160).map(|i| source_byte(&rom, page, i)).collect();
            if lost {
                let index = k as usize - 2;
                let mask = if page >= 0xC0 { expected[index] } else { 0xFF };
                expected[index] = 0x02 & mask;
                if k < 161 {
                    expected[index + 1] = 0;
                }
            }
            assert_eq!(oam(&bus), expected, "OAM, {label}");
        }
    }
}

#[test]
fn hram_io_and_everything_off_the_dma_bus_work_as_without_a_transfer() {
    // Decision 1, and OAM_DMA.md rule 8: with the LCD on and off, a Bus that
    // runs a transfer matches one that doesn't wherever there is no conflict.
    let rom = rom();
    for lcdc in [0x11u8, 0x91] {
        for page in [0x21u8, 0x93, 0xA4, 0xD6] {
            let mut bus = bus(&rom);
            let mut reference = self::bus(&rom);
            bus.write(0xFF40, lcdc);
            reference.write(0xFF40, lcdc);
            bus.write(0xFF46, page);
            for k in 1..=170u32 {
                bus.advance_mcycle();
                reference.advance_mcycle();
                let value = k as u8 ^ 0x55;
                let free = if same_bus(page, 0x8000) {
                    0xC100 + k as u16
                } else {
                    0x8100 + k as u16
                };
                for addr in [0xFF80 + (k % 0x7F) as u16, free, 0xFF42, 0xFF06, 0xFFFF] {
                    bus.write(addr, value);
                    reference.write(addr, value);
                }
                let below = (0..0xFE00u16).step_by(0x95);
                for addr in below.chain(0xFF00..=0xFFFF) {
                    if addr == 0xFF46 || (copied_at(k).is_some() && same_bus(page, addr)) {
                        continue;
                    }
                    assert_eq!(
                        bus.read(addr),
                        reference.read(addr),
                        "LCDC {lcdc:02X}, source {page:02X}, M{k}, {addr:04X}"
                    );
                }
                assert_eq!(bus.pending_interrupts(), reference.pending_interrupts());
            }
            assert_eq!(bus.timer, reference.timer);
            assert_eq!(bus.ppu_timing_probe(), reference.ppu_timing_probe());
        }
    }
}

#[test]
fn a_restart_moves_the_running_transfer_to_the_new_page_at_once() {
    // Decision 4. The write at Ms leaves the old transfer running through
    // M(s+1), but from the new page, which can also change which bus it
    // holds. The new transfer then starts at byte 0 at M(s+2).
    let rom = rom();
    for (old, new) in [(0xC0u8, 0x80u8), (0x80, 0xC0), (0x80, 0x00), (0xC0, 0x12)] {
        for s in [1u32, 2, 3, 80, 159, 160, 161] {
            let mut bus = bus(&rom);
            bus.write(0xFF46, old);
            for k in 1..=s {
                bus.advance_mcycle();
                if k == s {
                    bus.write(0xFF46, new);
                }
            }
            for k in s + 1..=s + 166 {
                bus.advance_mcycle();
                let index = if k == s + 1 {
                    // A restart at M1 replaces a transfer that never ran.
                    copied_at(k).filter(|_| s >= 2)
                } else {
                    copied_at(k - s)
                };
                for addr in TARGETS {
                    let expected = match index {
                        Some(index) if same_bus(new, addr) => source_byte(&rom, new, index),
                        _ => stored(&rom, addr),
                    };
                    assert_eq!(
                        bus.read(addr),
                        expected,
                        "{old:02X} to {new:02X} at M{s}, M{k}, read {addr:04X}"
                    );
                }
            }
            let expected: Vec<u8> = (0..160).map(|i| source_byte(&rom, new, i)).collect();
            assert_eq!(oam(&bus), expected, "{old:02X} to {new:02X} at M{s}");
        }
    }
}

#[test]
fn fea0_to_feff_read_ff_exactly_while_a_transfer_is_active() {
    // Decision 5, with the LCD off so only the transfer blocks OAM. Writes
    // do nothing at any time. The PPU's locks are covered in `ppu::access`.
    let rom = rom();
    for page in [0x00u8, 0x80, 0xC0] {
        let mut bus = bus(&rom);
        let mut expected_oam: Vec<u8> = vec![0x5A; usize::from(OAM_LEN)];
        bus.write(0xFF46, page);
        for k in 0..=166 {
            if k > 0 {
                bus.advance_mcycle();
            }
            if let Some(index) = copied_at(k) {
                expected_oam[index as usize] = source_byte(&rom, page, index);
            }
            let expected = if copied_at(k).is_some() { 0xFF } else { 0x00 };
            for addr in 0xFEA0..=0xFEFFu16 {
                assert_eq!(bus.read(addr), expected, "{page:02X}, M{k}, {addr:04X}");
                bus.write(addr, 0xA7);
                assert_eq!(bus.read(addr), expected, "{page:02X}, M{k}, {addr:04X}");
            }
        }
        assert_eq!(oam(&bus), expected_oam, "source {page:02X}");
    }
}
