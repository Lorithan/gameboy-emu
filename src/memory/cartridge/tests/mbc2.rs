//! #100 G6: the MBC2 mapper (types 05 and 06), black-box through
//! `Cartridge::read`/`write` and the M5 save API, against MBC2 rules 1-3 of
//! docs/tasks/MAPPERS.md and the G6 decision on loading. Written ahead of
//! implementation. Expected values come from the independent `Model` below or
//! from literal bank numbers, never from production code.

use super::mbc1::Random;
use super::refresh_checksum;
use crate::memory::{Cartridge, RamLengthError};

const BANK: usize = 0x4000;
const RAM_LEN: usize = 0x200;

const ROM_PROBES: [u16; 8] = [
    0x0000, 0x0001, 0x2000, 0x3FFF, 0x4000, 0x4001, 0x6000, 0x7FFF,
];
const RAM_PROBES: [u16; 6] = [0xA000, 0xA001, 0xA1FF, 0xA200, 0xB000, 0xBFFF];

/// Every accepted MBC2 combination: 05 and 06, ROM codes 00-03, RAM code 00.
fn mbc2_combinations() -> Vec<(u8, u8)> {
    let mut combinations = Vec::new();
    for rom_code in 0x00..=0x03 {
        for cartridge_type in [0x05, 0x06] {
            combinations.push((cartridge_type, rom_code));
        }
    }
    combinations
}

/// A byte that differs between neighbouring banks at most offsets.
fn pattern(index: usize) -> u8 {
    let bank = index / BANK;
    let offset = index % BANK;
    (bank as u8).wrapping_mul(0x9D) ^ (offset as u8) ^ ((offset >> 8) as u8).rotate_left(3)
}

/// The patterned ROM with the header. Each bank's first byte is its number,
/// so 4000 names the bank exactly (and 0000 reads 00).
fn image(cartridge_type: u8, rom_code: u8) -> Vec<u8> {
    let mut rom: Vec<u8> = (0..0x8000usize << rom_code).map(pattern).collect();
    for bank in 0..rom.len() / BANK {
        rom[bank * BANK] = bank as u8;
    }
    rom[0x0100..0x0150].fill(0);
    rom[0x0147] = cartridge_type;
    rom[0x0148] = rom_code;
    rom[0x0149] = 0x00;
    refresh_checksum(&mut rom);
    rom
}

fn mbc2(cartridge_type: u8, rom_code: u8) -> Cartridge {
    Cartridge::from_bytes(&image(cartridge_type, rom_code)).expect("accepted MBC2 cartridge")
}

fn load(cartridge_type: u8, rom_code: u8) -> (Cartridge, Model) {
    let rom = image(cartridge_type, rom_code);
    let cartridge = Cartridge::from_bytes(&rom).expect("accepted MBC2 cartridge");
    (cartridge, Model::new(rom))
}

/// Independent model of MBC2 rules 1-3.
struct Model {
    rom: Vec<u8>,
    ram: [u8; RAM_LEN],
    ram_enabled: bool,
    romb: u8,
    ram_writes: u64,
}

impl Model {
    fn new(rom: Vec<u8>) -> Self {
        Self {
            rom,
            ram: [0; RAM_LEN],
            ram_enabled: false,
            romb: 1,
            ram_writes: 0,
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            // Rule 1: address bit 8 chooses the register.
            0x0000..=0x3FFF if addr & 0x0100 == 0 => self.ram_enabled = value & 0x0F == 0x0A,
            0x0000..=0x3FFF => {
                self.romb = value & 0x0F;
                if self.romb == 0 {
                    self.romb = 1;
                }
            }
            0x4000..=0x7FFF => {}
            // Rule 3: nine address bits, four data bits.
            0xA000..=0xBFFF => {
                if self.ram_enabled {
                    self.ram[usize::from(addr) & 0x1FF] = value & 0x0F;
                    self.ram_writes += 1;
                }
            }
            _ => unreachable!("not a cartridge address: {addr:#06X}"),
        }
    }

    fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom_byte(0, addr),
            // Rule 2: the 0-to-1 rule applies before masking to the ROM.
            0x4000..=0x7FFF => self.rom_byte(usize::from(self.romb), addr),
            0xA000..=0xBFFF if self.ram_enabled => 0xF0 | self.ram[usize::from(addr) & 0x1FF],
            0xA000..=0xBFFF => 0xFF,
            _ => unreachable!("not a cartridge address: {addr:#06X}"),
        }
    }

    fn rom_byte(&self, bank: usize, addr: u16) -> u8 {
        let banks = self.rom.len() / BANK;
        self.rom[(bank % banks) * BANK + (usize::from(addr) & 0x3FFF)]
    }
}

fn assert_matches(cartridge: &Cartridge, model: &Model, context: &str) {
    for addr in ROM_PROBES.into_iter().chain(RAM_PROBES) {
        assert_eq!(
            cartridge.read(addr),
            model.read(addr),
            "{context}, read {addr:#06X}"
        );
    }
}

fn write_both(cartridge: &mut Cartridge, model: &mut Model, addr: u16, value: u8) {
    cartridge.write(addr, value);
    model.write(addr, value);
}

/// Save contents with every upper nibble set differently.
fn foreign_save() -> Vec<u8> {
    (0..RAM_LEN)
        .map(|index| (index as u8).wrapping_mul(0x3B) ^ ((index >> 8) as u8 * 0x71))
        .collect()
}

fn low_nibbles(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(|&byte| byte & 0x0F).collect()
}

// --- the header -------------------------------------------------------------

#[test]
fn mbc2_takes_rom_codes_00_to_03_and_no_ram_code() {
    // Literal cases beside the table test in tests.rs.
    for (cartridge_type, rom_code) in mbc2_combinations() {
        let cartridge = mbc2(cartridge_type, rom_code);
        assert_eq!(
            cartridge.header().kind,
            crate::memory::CartridgeKind::Mbc2 {
                battery: cartridge_type == 0x06
            },
            "type {cartridge_type:02X} ROM {rom_code:02X}"
        );
    }
    let combination = |cartridge_type: u8, rom_code: u8, ram_code: u8| {
        let mut rom = vec![0; 0x150];
        rom[0x0147] = cartridge_type;
        rom[0x0148] = rom_code;
        rom[0x0149] = ram_code;
        refresh_checksum(&mut rom);
        let error = crate::memory::Header::parse(&rom).unwrap_err();
        assert!(
            matches!(
                error,
                crate::memory::CartridgeError::InvalidHeaderCombination {
                    cartridge_type: t,
                    rom_size: r,
                    ram_size: m
                } if (t, r, m) == (cartridge_type, rom_code, ram_code)
            ),
            "type {cartridge_type:02X} ROM {rom_code:02X} RAM {ram_code:02X}: {error:?}"
        );
    };
    for rom_code in 0x04..=0x08 {
        combination(0x05, rom_code, 0x00);
        combination(0x06, rom_code, 0x00);
    }
    for ram_code in [0x02, 0x03, 0x04, 0x05] {
        combination(0x05, 0x00, ram_code);
        combination(0x06, 0x03, ram_code);
    }
}

// --- mapping ----------------------------------------------------------------

#[test]
fn mbc2_starts_with_bank_1_ram_disabled_and_zeroed() {
    for (cartridge_type, rom_code) in mbc2_combinations() {
        let context = format!("type {cartridge_type:02X} ROM {rom_code:02X}");
        let (mut cartridge, mut model) = load(cartridge_type, rom_code);
        assert_eq!(cartridge.read(0x0000), 0x00, "{context}: bank 0");
        assert_eq!(cartridge.read(0x4000), 0x01, "{context}: ROMB starts at 1");
        assert_matches(&cartridge, &model, &context);
        for addr in 0xA000..=0xBFFFu16 {
            assert_eq!(
                cartridge.read(addr),
                0xFF,
                "{context}: disabled {addr:#06X}"
            );
        }
        write_both(&mut cartridge, &mut model, 0x0000, 0x0A);
        for addr in 0xA000..=0xBFFFu16 {
            assert_eq!(
                cartridge.read(addr),
                0xF0,
                "{context}: enabled, zeroed {addr:#06X}"
            );
        }
    }
}

#[test]
fn address_bit_8_chooses_the_register_anywhere_in_0000_3fff() {
    // Mooneye bits_ramg and bits_romb try every address; so does this.
    let mut cartridge = mbc2(0x06, 0x03);
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0xA123, 0x07);
    for addr in 0x0000..=0x3FFFu16 {
        let ramg = addr & 0x0100 == 0;
        let context = format!("{addr:#06X} ({})", if ramg { "RAMG" } else { "ROMB" });
        // Known state: RAM disabled, bank 1.
        cartridge.write(0x0000, 0x00);
        cartridge.write(0x0100, 0x01);

        cartridge.write(addr, 0x0A);
        let (enabled, bank) = if ramg { (true, 1) } else { (false, 0x0A) };
        assert_eq!(
            cartridge.read(0xA123),
            if enabled { 0xF7 } else { 0xFF },
            "{context}: after 0A"
        );
        assert_eq!(cartridge.read(0x4000), bank, "{context}: after 0A");

        cartridge.write(addr, 0x05);
        let bank = if ramg { 1 } else { 5 };
        assert_eq!(cartridge.read(0xA123), 0xFF, "{context}: after 05");
        assert_eq!(cartridge.read(0x4000), bank, "{context}: after 05");
    }
}

#[test]
fn ram_is_enabled_by_any_value_with_a_low_nibble_of_a() {
    // Unlike MBC5 (decision 4): the upper nibble is ignored (Mooneye
    // bits_ramg round 2).
    let mut cartridge = mbc2(0x06, 0x00);
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0xA000, 0x05);
    for value in 0..=u8::MAX {
        for addr in [0x0000, 0x00FF, 0x1E00, 0x3EFF] {
            cartridge.write(addr, value);
            let enabled = value & 0x0F == 0x0A;
            let context = format!("RAMG {value:02X} at {addr:#06X}");
            assert_eq!(
                cartridge.read(0xA000),
                if enabled { 0xF5 } else { 0xFF },
                "{context}"
            );
            cartridge.write(0xA000, 0x0C);
            cartridge.write(0x0000, 0x0A);
            let stored = if enabled { 0xFC } else { 0xF5 };
            assert_eq!(cartridge.read(0xA000), stored, "{context}");
            cartridge.write(0xA000, 0x05);
        }
    }
}

/// ROM code, ROMB value, expected bank at 4000-7FFF.
type BankCase = (u8, u8, u8);

#[test]
fn bank_numbers_follow_the_mooneye_expectations() {
    // Literal bank numbers, independent of the model. ROMB keeps four bits;
    // 0 becomes 1, but a bank masked to 0 by the ROM size is bank 0
    // (Mooneye rom_1Mb expects 1 1 2 3 4 5 6 7 0 1 ...).
    let cases: [BankCase; 22] = [
        (0x03, 0x00, 1),
        (0x03, 0x10, 1),
        (0x03, 0xF0, 1),
        (0x03, 0x01, 1),
        (0x03, 0x05, 5),
        (0x03, 0x25, 5),
        (0x03, 0x0F, 15),
        (0x03, 0xFF, 15),
        (0x03, 0x08, 8),
        (0x02, 0x00, 1),
        (0x02, 0x07, 7),
        (0x02, 0x08, 0),
        (0x02, 0xF8, 0),
        (0x02, 0x09, 1),
        (0x02, 0x0F, 7),
        (0x01, 0x03, 3),
        (0x01, 0x04, 0),
        (0x01, 0x06, 2),
        (0x00, 0x00, 1),
        (0x00, 0x01, 1),
        (0x00, 0x02, 0),
        (0x00, 0x03, 1),
    ];
    for (rom_code, value, bank) in cases {
        let rom = image(0x05, rom_code);
        let mut cartridge = Cartridge::from_bytes(&rom).unwrap();
        cartridge.write(0x2100, value);
        let context = format!("ROM {rom_code:02X}, ROMB {value:02X}");
        assert_eq!(cartridge.read(0x4000), bank, "{context}");
        for offset in [0x0000, 0x1234, 0x3FFF] {
            assert_eq!(
                cartridge.read(offset as u16),
                rom[offset],
                "{context}: 0000-3FFF should be bank 0"
            );
            assert_eq!(
                cartridge.read(0x4000 + offset as u16),
                rom[usize::from(bank) * BANK + offset],
                "{context}: 4000-7FFF should be bank {bank}"
            );
        }
    }
}

#[test]
fn every_romb_value_maps_rom_like_the_model() {
    // Every value at A8 = 1 addresses across 0000-3FFF, between RAMG writes
    // that must never move ROM.
    let romb_addresses = [0x0100, 0x21FF, 0x3F00, 0x3FFF];
    let ramg_addresses = [0x0000, 0x20FF, 0x3E00];
    for rom_code in 0x00..=0x03 {
        let (mut cartridge, mut model) = load(0x06, rom_code);
        for value in 0..=u8::MAX {
            let addr = romb_addresses[usize::from(value) % 4];
            write_both(&mut cartridge, &mut model, addr, value);
            let context = format!("ROM {rom_code:02X}, ROMB {value:02X} at {addr:#06X}");
            assert_matches(&cartridge, &model, &context);
            let ramg = ramg_addresses[usize::from(value) % 3];
            write_both(&mut cartridge, &mut model, ramg, value ^ 0x5A);
            assert_matches(&cartridge, &model, &format!("{context}, RAMG"));
        }
    }
}

#[test]
fn writes_to_4000_7fff_change_nothing() {
    // Mooneye bits_unused.
    let (mut cartridge, mut model) = load(0x06, 0x03);
    for (addr, value) in [
        (0x0000, 0x0A),
        (0x0100, 0x0B),
        (0xA000, 0x06),
        (0xA1FF, 0x09),
    ] {
        write_both(&mut cartridge, &mut model, addr, value);
    }
    let writes = cartridge.ram_writes();
    let ram = cartridge.ram().to_vec();
    for value in 0..=u8::MAX {
        for addr in [0x4000, 0x4100, 0x5ABC, 0x6000, 0x7EFF, 0x7FFF] {
            write_both(&mut cartridge, &mut model, addr, value);
            assert_matches(&cartridge, &model, &format!("{addr:#06X}={value:02X}"));
        }
    }
    assert_eq!(cartridge.read(0x4000), 0x0B);
    assert_eq!(cartridge.read(0xA000), 0xF6, "still enabled");
    assert_eq!(cartridge.ram_writes(), writes);
    assert!(cartridge.ram() == ram.as_slice());
}

#[test]
fn ram_cells_hold_four_bits_and_read_with_the_upper_nibble_set() {
    let mut cartridge = mbc2(0x06, 0x01);
    cartridge.write(0x0000, 0x0A);
    for value in 0..=u8::MAX {
        cartridge.write(0xA000, value);
        assert_eq!(cartridge.read(0xA000), 0xF0 | (value & 0x0F), "{value:02X}");
        assert_eq!(cartridge.ram()[0], value & 0x0F, "{value:02X}: stored");
    }
}

#[test]
fn ram_repeats_every_0x200_bytes_across_a000_bfff() {
    let mut cartridge = mbc2(0x06, 0x02);
    cartridge.write(0x0000, 0x0A);
    for cell in 0..RAM_LEN {
        cartridge.write(0xA000 + cell as u16, (cell as u8) ^ (cell >> 4) as u8);
    }
    let cells = cartridge.ram().to_vec();
    assert_eq!(cells.len(), RAM_LEN);
    for (cell, &stored) in cells.iter().enumerate() {
        assert_eq!(
            stored,
            ((cell as u8) ^ (cell >> 4) as u8) & 0x0F,
            "cell {cell:#05X}"
        );
    }
    for addr in 0xA000..=0xBFFFu16 {
        assert_eq!(
            cartridge.read(addr),
            0xF0 | cells[usize::from(addr) & 0x1FF],
            "{addr:#06X}"
        );
    }
    // A write through an echo reaches the same cell.
    cartridge.write(0xB3FF, 0x0E);
    assert_eq!(cartridge.ram()[0x1FF], 0x0E);
    assert_eq!(cartridge.read(0xA1FF), 0xFE);
    assert_eq!(cartridge.read(0xBFFF), 0xFE);
}

#[test]
fn disabled_ram_reads_ff_ignores_writes_and_keeps_its_contents() {
    // Mooneye ram rounds 1-2.
    let mut cartridge = mbc2(0x06, 0x00);
    cartridge.write(0x0000, 0x0A);
    for cell in 0..RAM_LEN as u16 {
        cartridge.write(0xA000 + cell, cell as u8 ^ 0x3C);
    }
    let cells = cartridge.ram().to_vec();
    cartridge.write(0x0000, 0x00);
    for addr in (0xA000..=0xBFFFu16).step_by(7) {
        assert_eq!(cartridge.read(addr), 0xFF, "disabled {addr:#06X}");
        cartridge.write(addr, 0x00);
    }
    assert!(cartridge.ram() == cells.as_slice(), "writes while disabled");
    cartridge.write(0x3EFF, 0xFA);
    for (cell, &stored) in cells.iter().enumerate() {
        assert_eq!(cartridge.read(0xA000 + cell as u16), 0xF0 | stored);
    }
}

#[test]
fn random_access_sequences_match_the_model_and_never_change_the_rom() {
    let mut random = Random(0xBB67_AE85_84CA_A73B);
    for (cartridge_type, rom_code) in mbc2_combinations() {
        let (mut cartridge, mut model) = load(cartridge_type, rom_code);
        for step in 0..4_000 {
            let context = format!("type {cartridge_type:02X} ROM {rom_code:02X}, step {step}");
            match random.below(10) {
                0..=3 => {
                    let addr = random.below(0x8000) as u16;
                    let mut value = random.next() as u8;
                    // Bias towards RAMG values with a low nibble of A and small
                    // ROMB values.
                    if random.below(2) == 0 && addr < 0x4000 {
                        value = if addr & 0x0100 == 0 {
                            value & 0xF0 | 0x0A
                        } else {
                            value & 0x1F
                        };
                    }
                    write_both(&mut cartridge, &mut model, addr, value);
                }
                4..=5 => {
                    let addr = 0xA000 + random.below(0x2000) as u16;
                    write_both(&mut cartridge, &mut model, addr, random.next() as u8);
                }
                _ => {
                    let addr = if random.below(2) == 0 {
                        random.below(0x8000) as u16
                    } else {
                        0xA000 + random.below(0x2000) as u16
                    };
                    assert_eq!(
                        cartridge.read(addr),
                        model.read(addr),
                        "{context}, {addr:#06X}"
                    );
                }
            }
            assert_eq!(cartridge.ram_writes(), model.ram_writes, "{context}, count");
        }
        assert!(cartridge.ram() == model.ram.as_slice(), "final RAM");
        assert!(cartridge.rom() == model.rom.as_slice(), "ROM unchanged");
    }
}

// --- the M5 save API over MBC2 ------------------------------------------------

#[test]
fn only_type_06_has_a_battery_and_both_have_512_cells() {
    for (cartridge_type, rom_code) in mbc2_combinations() {
        let context = format!("type {cartridge_type:02X} ROM {rom_code:02X}");
        let cartridge = mbc2(cartridge_type, rom_code);
        assert_eq!(cartridge.has_battery(), cartridge_type == 0x06, "{context}");
        assert_eq!(cartridge.ram().len(), RAM_LEN, "{context}");
        assert_eq!(cartridge.ram_len(), RAM_LEN, "{context}");
        assert!(cartridge.ram().iter().all(|&byte| byte == 0), "{context}");
        assert_eq!(cartridge.clock(), None, "{context}: no clock");
    }
}

#[test]
fn load_ram_takes_512_bytes_and_keeps_only_the_low_nibbles() {
    // G6 decision: a save from another emulator may set the upper nibbles.
    let mut cartridge = mbc2(0x06, 0x03);
    let save = foreign_save();
    assert!(save.iter().any(|&byte| byte & 0xF0 != 0), "a foreign save");
    assert_eq!(cartridge.load_ram(&save), Ok(()));
    let cells = low_nibbles(&save);
    assert!(cartridge.ram() == cells.as_slice(), "upper nibbles dropped");
    assert_eq!(cartridge.ram_writes(), 0, "a load is not a write");

    // A load leaves the registers alone: disabled stays disabled.
    assert_eq!(cartridge.read(0xA000), 0xFF, "still disabled");
    cartridge.write(0x0000, 0x0A);
    for addr in (0xA000..=0xBFFFu16).step_by(3) {
        assert_eq!(
            cartridge.read(addr),
            0xF0 | cells[usize::from(addr) & 0x1FF],
            "{addr:#06X}"
        );
    }

    // A save of our own loads unchanged.
    let own: Vec<u8> = (0..RAM_LEN).map(|i| (i % 13) as u8).collect();
    cartridge.load_ram(&own).unwrap();
    assert!(cartridge.ram() == own.as_slice());

    for length in [0, 1, 0xFF, 0x100, 0x1FF, 0x201, 0x400, 0x2000, 0x8000] {
        assert_eq!(
            cartridge.load_ram(&vec![0xEE; length]),
            Err(RamLengthError {
                actual: length,
                expected: RAM_LEN
            }),
            "{length} bytes"
        );
        assert!(cartridge.ram() == own.as_slice(), "{length} bytes");
    }
    assert_eq!(cartridge.ram_writes(), 0);
}

#[test]
fn ram_writes_counts_only_writes_that_reach_ram() {
    let mut cartridge = mbc2(0x06, 0x02);
    cartridge.write(0xA000, 0x01);
    assert_eq!(cartridge.ram_writes(), 0, "RAM disabled");
    cartridge.write(0x0100, 0x0A);
    cartridge.write(0xA000, 0x01);
    assert_eq!(cartridge.ram_writes(), 0, "0A at an A8 = 1 address is ROMB");

    for (addr, value) in [
        (0x0000, 0x0A),
        (0x2100, 0x03),
        (0x4000, 0x0A),
        (0x7FFF, 0x01),
    ] {
        cartridge.write(addr, value);
    }
    assert_eq!(cartridge.ram_writes(), 0, "register and ROM writes");

    cartridge.write(0xA000, 0x02);
    cartridge.write(0xA000, 0x02);
    assert_eq!(cartridge.ram_writes(), 2, "repeated values count");
    cartridge.write(0xBE00, 0x03);
    assert_eq!(cartridge.ram_writes(), 3, "an echo is still RAM");
    cartridge.write(0xA001, 0xF0);
    assert_eq!(cartridge.ram_writes(), 4, "a value that stores 0 counts");
    cartridge.read(0xA000);
    assert_eq!(cartridge.ram_writes(), 4, "reads");
    assert_eq!(cartridge.ram()[0], 0x03);
    assert_eq!(cartridge.ram()[1], 0x00);
}
