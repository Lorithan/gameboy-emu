//! #95 G1: MBC3 banking without the clock (types 11-13), black-box through
//! `Cartridge::read`/`write` and the M5 save API, against MBC3 rules 1-5 of
//! docs/tasks/MAPPERS.md. Written ahead of implementation. Expected values
//! come from the independent `Model` below or from literal bank numbers,
//! never from production code.

use super::mbc1::{Random, image, ram_bytes};
use crate::memory::{Cartridge, RamLengthError};

const BANK: usize = 0x4000;
const RAM_BANK: usize = 0x2000;

const ROM_PROBES: [u16; 8] = [
    0x0000, 0x0001, 0x2000, 0x3FFF, 0x4000, 0x4001, 0x6000, 0x7FFF,
];
const RAM_PROBES: [u16; 4] = [0xA000, 0xA001, 0xB000, 0xBFFF];

/// Every accepted MBC3 combination without a clock: 11 without RAM, 12 and 13
/// with 8 or 32 KiB, each with ROM codes 00-06.
pub(super) fn mbc3_combinations() -> Vec<(u8, u8, u8)> {
    let mut combinations = Vec::new();
    for rom in 0x00..=0x06 {
        combinations.push((0x11, rom, 0x00));
        for cartridge_type in [0x12, 0x13] {
            for ram in [0x02, 0x03] {
                combinations.push((cartridge_type, rom, ram));
            }
        }
    }
    combinations
}

fn mbc3(cartridge_type: u8, rom_code: u8, ram_code: u8) -> Cartridge {
    Cartridge::from_bytes(&image(cartridge_type, rom_code, ram_code))
        .expect("accepted MBC3 cartridge")
}

fn load(cartridge_type: u8, rom_code: u8, ram_code: u8) -> (Cartridge, Model) {
    let rom = image(cartridge_type, rom_code, ram_code);
    let cartridge = Cartridge::from_bytes(&rom).expect("accepted MBC3 cartridge");
    (cartridge, Model::new(rom, ram_bytes(ram_code)))
}

fn describe(cartridge_type: u8, rom_code: u8, ram_code: u8) -> String {
    format!("type {cartridge_type:02X} ROM {rom_code:02X} RAM {ram_code:02X}")
}

/// Independent model of MBC3 rules 1-5 for a cartridge without a clock.
struct Model {
    rom: Vec<u8>,
    ram: Vec<u8>,
    ram_enabled: bool,
    rom_bank: u8,
    select: u8,
    ram_writes: u64,
}

impl Model {
    fn new(rom: Vec<u8>, ram_len: usize) -> Self {
        Self {
            rom,
            ram: vec![0; ram_len],
            ram_enabled: false,
            rom_bank: 0,
            select: 0,
            ram_writes: 0,
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram_enabled = value & 0x0F == 0x0A,
            0x2000..=0x3FFF => self.rom_bank = value & 0x7F,
            0x4000..=0x5FFF => self.select = value,
            0x6000..=0x7FFF => {} // The latch does nothing without a clock.
            0xA000..=0xBFFF => {
                if let Some(index) = self.ram_index(addr) {
                    self.ram[index] = value;
                    self.ram_writes += 1;
                }
            }
            _ => unreachable!("not a cartridge address: {addr:#06X}"),
        }
    }

    fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom_byte(0, addr),
            0x4000..=0x7FFF => {
                // Rule 2: the zero check sees all seven bits, before masking.
                let bank = if self.rom_bank == 0 { 1 } else { self.rom_bank };
                self.rom_byte(usize::from(bank), addr)
            }
            0xA000..=0xBFFF => self.ram_index(addr).map_or(0xFF, |index| self.ram[index]),
            _ => unreachable!("not a cartridge address: {addr:#06X}"),
        }
    }

    fn rom_byte(&self, bank: usize, addr: u16) -> u8 {
        let banks = self.rom.len() / BANK;
        self.rom[(bank % banks) * BANK + (usize::from(addr) & 0x3FFF)]
    }

    /// Rule 3: 00-07 select a RAM bank, masked to the bank count; everything
    /// else (including the clock registers 08-0C) is unmapped here.
    fn ram_index(&self, addr: u16) -> Option<usize> {
        if !self.ram_enabled || self.ram.is_empty() || self.select > 0x07 {
            return None;
        }
        let bank = usize::from(self.select) % (self.ram.len() / RAM_BANK);
        Some(bank * RAM_BANK + usize::from(addr - 0xA000))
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

fn bank_byte(rom: &[u8], bank: usize, offset: usize) -> u8 {
    rom[bank * BANK + offset]
}

/// Save contents that differ between banks at every offset.
fn save_image(len: usize) -> Vec<u8> {
    (0..len)
        .map(|index| {
            let bank = (index / RAM_BANK) as u8;
            bank.wrapping_mul(0x9D) ^ (index as u8) ^ ((index >> 8) as u8).rotate_left(3) ^ 0x5A
        })
        .collect()
}

// --- mapping ----------------------------------------------------------------

#[test]
fn mbc3_starts_with_bank_1_ram_disabled_and_zeroed() {
    for (cartridge_type, rom_code, ram_code) in mbc3_combinations() {
        let context = describe(cartridge_type, rom_code, ram_code);
        let (mut cartridge, mut model) = load(cartridge_type, rom_code, ram_code);
        let rom = model.rom.clone();
        assert_eq!(cartridge.read(0x0000), bank_byte(&rom, 0, 0), "{context}");
        assert_eq!(cartridge.read(0x4000), bank_byte(&rom, 1, 0), "{context}");
        assert_eq!(
            cartridge.read(0x7FFF),
            bank_byte(&rom, 1, 0x3FFF),
            "{context}"
        );
        assert_matches(&cartridge, &model, &context);
        for addr in 0xA000..=0xBFFFu16 {
            assert_eq!(
                cartridge.read(addr),
                0xFF,
                "{context}: disabled {addr:#06X}"
            );
        }
        write_both(&mut cartridge, &mut model, 0x0000, 0x0A);
        let expected = if ram_code == 0x00 { 0xFF } else { 0x00 };
        for addr in 0xA000..=0xBFFFu16 {
            assert_eq!(
                cartridge.read(addr),
                expected,
                "{context}: enabled {addr:#06X}"
            );
        }
    }
}

#[test]
fn every_rom_bank_value_maps_rom_like_the_model() {
    // The select byte and the latch must never move ROM: every bank value is
    // tried under several of them, written at both ends of their ranges.
    let others: [(u16, u8); 6] = [
        (0x4000, 0x00),
        (0x5FFF, 0x03),
        (0x4000, 0x08),
        (0x5FFF, 0xFF),
        (0x6000, 0x00),
        (0x7FFF, 0x01),
    ];
    let bank_addresses = [0x2000, 0x2ABC, 0x3FFF];
    for rom_code in 0x00..=0x06 {
        let (mut cartridge, mut model) = load(0x13, rom_code, 0x03);
        write_both(&mut cartridge, &mut model, 0x0000, 0x0A);
        for &(other_addr, other_value) in &others {
            write_both(&mut cartridge, &mut model, other_addr, other_value);
            for value in 0..=u8::MAX {
                let addr = bank_addresses[usize::from(value) % 3];
                write_both(&mut cartridge, &mut model, addr, value);
                let context = format!(
                    "ROM {rom_code:02X}, after {other_addr:#06X}={other_value:02X}, bank {value:02X}"
                );
                assert_matches(&cartridge, &model, &context);
            }
        }
    }
}

/// ROM code, writes, expected bank at 4000-7FFF (0000-3FFF is always bank 0).
type BankCase = (u8, &'static [(u16, u8)], usize);

#[test]
fn bank_numbers_follow_the_pan_docs_rules() {
    // Literal bank numbers, independent of the model.
    let cases: [BankCase; 14] = [
        (0x06, &[(0x2000, 0x00)], 1),    // 0 acts as 1
        (0x06, &[(0x2000, 0x20)], 0x20), // reachable, unlike MBC1
        (0x06, &[(0x2000, 0x40)], 0x40),
        (0x06, &[(0x2000, 0x60)], 0x60),
        (0x06, &[(0x2000, 0x7F)], 0x7F),
        (0x06, &[(0x2000, 0x80)], 1), // bit 7 dropped, then 0 -> 1
        (0x06, &[(0x2000, 0xFF)], 0x7F),
        (0x05, &[(0x2000, 0x40)], 0), // 1 MiB: 40 is not 0, so it masks to bank 0
        (0x05, &[(0x2000, 0x41)], 1),
        (0x03, &[(0x2000, 0x10)], 0), // 256 KiB: 10 masks to bank 0
        (0x00, &[(0x2000, 0x02)], 0), // 32 KiB: 2 masks to bank 0
        (0x00, &[(0x2000, 0x03)], 1),
        (0x06, &[(0x2000, 0x05), (0x4000, 0x03), (0x6000, 0x01)], 5),
        (0x06, &[(0x3FFF, 0x55), (0x4000, 0x0C), (0x2000, 0x00)], 1),
    ];
    for (rom_code, writes, high) in cases {
        let rom = image(0x13, rom_code, 0x03);
        let mut cartridge = Cartridge::from_bytes(&rom).unwrap();
        for &(addr, value) in writes {
            cartridge.write(addr, value);
        }
        let context = format!("ROM {rom_code:02X}, writes {writes:02X?}");
        for offset in [0x0000, 0x1234, 0x3FFF] {
            assert_eq!(
                cartridge.read(offset as u16),
                bank_byte(&rom, 0, offset),
                "{context}: 0000-3FFF should be bank 0"
            );
            assert_eq!(
                cartridge.read(0x4000 + offset as u16),
                bank_byte(&rom, high, offset),
                "{context}: 4000-7FFF should be bank {high:#04X}"
            );
        }
    }
}

#[test]
fn ram_is_enabled_only_by_a_low_nibble_of_a_anywhere_in_0000_1fff() {
    let (mut cartridge, _) = load(0x13, 0x01, 0x02);
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0xA000, 0x5A);
    for value in 0..=u8::MAX {
        for addr in [0x0000, 0x0ABC, 0x1FFF] {
            cartridge.write(addr, value);
            let enabled = value & 0x0F == 0x0A;
            let context = format!("RAMG {value:02X} at {addr:#06X}");
            assert_eq!(
                cartridge.read(0xA000),
                if enabled { 0x5A } else { 0xFF },
                "{context}"
            );
            cartridge.write(0xA000, 0x99);
            cartridge.write(0x0000, 0x0A);
            let stored = if enabled { 0x99 } else { 0x5A };
            assert_eq!(cartridge.read(0xA000), stored, "{context}");
            cartridge.write(0xA000, 0x5A);
        }
    }
}

#[test]
fn the_select_byte_maps_ram_banks_00_to_07_and_unmaps_everything_else() {
    // 32 KiB: four banks, 04-07 mirror 00-03.
    let mut cartridge = mbc3(0x13, 0x01, 0x03);
    cartridge.write(0x0000, 0x0A);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        cartridge.write(0xA000, 0x10 + bank);
        cartridge.write(0xBFFF, 0x20 + bank);
    }
    let ram = cartridge.ram().to_vec();
    let writes = cartridge.ram_writes();
    assert_eq!(writes, 8);
    for value in 0..=u8::MAX {
        let addr = if value % 2 == 0 { 0x4000 } else { 0x5FFF };
        cartridge.write(addr, value);
        let context = format!("32 KiB, select {value:02X}");
        if value <= 0x07 {
            let bank = value & 0x03;
            assert_eq!(cartridge.read(0xA000), 0x10 + bank, "{context}");
            assert_eq!(cartridge.read(0xBFFF), 0x20 + bank, "{context}");
        } else {
            for probe in RAM_PROBES {
                assert_eq!(cartridge.read(probe), 0xFF, "{context}, {probe:#06X}");
            }
            // Unmapped: the write is lost and is not a RAM write.
            cartridge.write(0xA000, 0x99);
            cartridge.write(0xBFFF, 0x99);
            assert!(cartridge.ram() == ram.as_slice(), "{context}: RAM changed");
            assert_eq!(cartridge.ram_writes(), writes, "{context}: counted");
        }
    }

    // 8 KiB: one bank, whatever 00-07 says.
    let mut cartridge = mbc3(0x12, 0x02, 0x02);
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0x4000, 0x05);
    cartridge.write(0xA123, 0x42);
    for value in 0..=u8::MAX {
        cartridge.write(0x4000, value);
        let expected = if value <= 0x07 { 0x42 } else { 0xFF };
        assert_eq!(
            cartridge.read(0xA123),
            expected,
            "8 KiB, select {value:02X}"
        );
    }
    assert_eq!(cartridge.ram()[0x0123], 0x42);
}

#[test]
fn writes_to_6000_7fff_change_nothing_without_a_clock() {
    let (mut cartridge, mut model) = load(0x13, 0x06, 0x03);
    for (addr, value) in [
        (0x0000, 0x0A),
        (0x2000, 0x25),
        (0x4000, 0x02),
        (0xA000, 0x66),
        (0xBFFF, 0x77),
    ] {
        write_both(&mut cartridge, &mut model, addr, value);
    }
    let writes = cartridge.ram_writes();
    let ram = cartridge.ram().to_vec();
    // Every value, including the 00 -> 01 latch sequence, at both ends.
    for value in (0..=u8::MAX).chain([0x00, 0x01, 0x00, 0x01]) {
        for addr in [0x6000, 0x7FFF] {
            write_both(&mut cartridge, &mut model, addr, value);
            assert_matches(&cartridge, &model, &format!("{addr:#06X}={value:02X}"));
        }
    }
    assert_eq!(cartridge.ram_writes(), writes);
    assert!(cartridge.ram() == ram.as_slice());
}

#[test]
fn disabling_ram_keeps_its_contents() {
    let mut cartridge = mbc3(0x12, 0x00, 0x03);
    cartridge.write(0x0000, 0x0A);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        for addr in (0xA000..=0xBFFFu16).step_by(0x3F) {
            cartridge.write(addr, (addr as u8) ^ bank.wrapping_mul(0x3C));
        }
    }
    cartridge.write(0x0000, 0x00);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        for addr in (0xA000..=0xBFFFu16).step_by(0x3F) {
            assert_eq!(cartridge.read(addr), 0xFF, "disabled {addr:#06X}");
            cartridge.write(addr, 0x00);
        }
    }
    cartridge.write(0x1FFF, 0xFA);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        for addr in (0xA000..=0xBFFFu16).step_by(0x3F) {
            assert_eq!(
                cartridge.read(addr),
                (addr as u8) ^ bank.wrapping_mul(0x3C),
                "bank {bank}, {addr:#06X}"
            );
        }
    }
}

#[test]
fn random_access_sequences_match_the_model_and_never_change_the_rom() {
    let mut random = Random(0x2545_F491_4F6C_DD1D);
    for (cartridge_type, rom_code, ram_code) in mbc3_combinations() {
        let (mut cartridge, mut model) = load(cartridge_type, rom_code, ram_code);
        for step in 0..4_000 {
            let context = format!(
                "{}, step {step}",
                describe(cartridge_type, rom_code, ram_code)
            );
            match random.below(10) {
                0..=3 => {
                    let addr = random.below(0x8000) as u16;
                    let mut value = random.next() as u8;
                    // Bias towards the values that matter: RAMG 0A, small
                    // select bytes, and the clock range 08-0C.
                    if random.below(2) == 0 {
                        value = match addr {
                            0x0000..=0x1FFF => value & 0xF0 | 0x0A,
                            0x4000..=0x5FFF => value & 0x0F,
                            _ => value,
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
        assert_eq!(cartridge.rom(), model.rom.as_slice(), "ROM unchanged");
    }
}

// --- the M5 save API over MBC3 ------------------------------------------------

#[test]
fn only_type_13_has_a_battery_and_ram_follows_the_header() {
    for (cartridge_type, rom_code, ram_code) in mbc3_combinations() {
        let context = describe(cartridge_type, rom_code, ram_code);
        let cartridge = mbc3(cartridge_type, rom_code, ram_code);
        assert_eq!(cartridge.has_battery(), cartridge_type == 0x13, "{context}");
        assert_eq!(cartridge.ram().len(), ram_bytes(ram_code), "{context}");
        assert!(cartridge.ram().iter().all(|&byte| byte == 0), "{context}");
    }
}

#[test]
fn ram_holds_the_banks_in_select_order_and_a_load_shows_in_every_bank() {
    let mut cartridge = mbc3(0x13, 0x05, 0x03);
    cartridge.write(0x0000, 0x0A);
    let expected = save_image(4 * RAM_BANK);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        for offset in 0..RAM_BANK {
            cartridge.write(
                0xA000 + offset as u16,
                expected[usize::from(bank) * RAM_BANK + offset],
            );
        }
    }
    assert!(cartridge.ram() == expected.as_slice(), "32 KiB layout");

    let other: Vec<u8> = expected.iter().map(|&byte| !byte).collect();
    let writes = cartridge.ram_writes();
    assert_eq!(cartridge.load_ram(&other), Ok(()));
    assert_eq!(cartridge.ram_writes(), writes, "a load is not a write");
    assert!(cartridge.ram() == other.as_slice());
    for select in 0..8u8 {
        cartridge.write(0x4000, select);
        let bank = usize::from(select & 0x03);
        for offset in [0x0000, 0x0001, 0x1234, 0x1FFF] {
            assert_eq!(
                cartridge.read(0xA000 + offset as u16),
                other[bank * RAM_BANK + offset],
                "select {select:02X}, {offset:#06X}"
            );
        }
    }

    // A load leaves the registers alone: disabled stays disabled.
    cartridge.write(0x0000, 0x00);
    cartridge.load_ram(&expected).unwrap();
    assert_eq!(cartridge.read(0xA000), 0xFF, "still disabled");
}

#[test]
fn load_ram_requires_the_exact_size_and_changes_nothing_otherwise() {
    for (cartridge_type, rom_code, ram_code) in mbc3_combinations() {
        let context = describe(cartridge_type, rom_code, ram_code);
        let len = ram_bytes(ram_code);
        let mut cartridge = mbc3(cartridge_type, rom_code, ram_code);
        let save = save_image(len);
        assert_eq!(cartridge.load_ram(&save), Ok(()), "{context}");
        let before = cartridge.ram().to_vec();
        let mut wrong: Vec<usize> = [0, 1, len.wrapping_sub(1), len + 1, len * 2, 0x2000, 0x8000]
            .into_iter()
            .filter(|&candidate| candidate != len && candidate <= 0x10000)
            .collect();
        wrong.sort_unstable();
        wrong.dedup();
        for length in wrong {
            assert_eq!(
                cartridge.load_ram(&vec![0xEE; length]),
                Err(RamLengthError {
                    actual: length,
                    expected: len
                }),
                "{context}, {length} bytes"
            );
            assert!(
                cartridge.ram() == before.as_slice(),
                "{context}, {length} bytes"
            );
        }
        assert_eq!(cartridge.ram_writes(), 0, "{context}");
    }
}

#[test]
fn ram_writes_counts_only_writes_that_reach_ram() {
    let mut cartridge = mbc3(0x13, 0x02, 0x03);
    cartridge.write(0xA000, 0x11);
    assert_eq!(cartridge.ram_writes(), 0, "RAM disabled");

    for (addr, value) in [
        (0x0000, 0x0A),
        (0x2000, 0x05),
        (0x4000, 0x01),
        (0x6000, 0x00),
        (0x6000, 0x01),
    ] {
        cartridge.write(addr, value);
    }
    assert_eq!(cartridge.ram_writes(), 0, "register writes");

    cartridge.write(0xA000, 0x22);
    cartridge.write(0xA000, 0x22);
    assert_eq!(cartridge.ram_writes(), 2, "repeated values count");

    for select in [0x08, 0x0C, 0x0D, 0xFF] {
        cartridge.write(0x4000, select);
        cartridge.write(0xA000, 0x33);
    }
    assert_eq!(cartridge.ram_writes(), 2, "unmapped selections");

    cartridge.write(0x4000, 0x01);
    cartridge.read(0xA000);
    assert_eq!(cartridge.ram_writes(), 2, "reads");
    assert_eq!(cartridge.ram()[RAM_BANK], 0x22, "bank 1 kept its value");

    // Type 11 has no RAM at all.
    let mut cartridge = mbc3(0x11, 0x03, 0x00);
    cartridge.write(0x0000, 0x0A);
    for addr in [0xA000, 0xB000, 0xBFFF] {
        cartridge.write(addr, 0x5A);
        assert_eq!(cartridge.read(addr), 0xFF);
    }
    assert_eq!(cartridge.ram_writes(), 0, "no RAM");
    assert_eq!(cartridge.load_ram(&[]), Ok(()));
}
