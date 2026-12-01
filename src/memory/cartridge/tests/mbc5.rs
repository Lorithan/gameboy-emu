//! #96 G2: the MBC5 mapper (types 19-1B), black-box through
//! `Cartridge::read`/`write` and the M5 save API, against MBC5 rules 1-4 and
//! decision 4 of docs/tasks/MAPPERS.md. Written ahead of implementation.
//! Expected values come from the independent `Model` below or from literal
//! bank numbers, never from production code.

use super::mbc1::Random;
use super::refresh_checksum;
use crate::memory::{Cartridge, RamLengthError};

const BANK: usize = 0x4000;
const RAM_BANK: usize = 0x2000;

const ROM_PROBES: [u16; 8] = [
    0x0000, 0x0001, 0x2000, 0x3FFF, 0x4000, 0x4001, 0x6000, 0x7FFF,
];
const RAM_PROBES: [u16; 4] = [0xA000, 0xA001, 0xB000, 0xBFFF];

/// The RAM codes MBC5 accepts, smallest first: 8, 32, 64 and 128 KiB.
const RAM_CODES: [u8; 4] = [0x02, 0x03, 0x05, 0x04];

fn ram_bytes(ram_code: u8) -> usize {
    match ram_code {
        0x00 => 0,
        0x02 => 0x2000,
        0x03 => 0x8000,
        0x04 => 0x2_0000,
        0x05 => 0x1_0000,
        _ => unreachable!(),
    }
}

/// Every accepted MBC5 combination: 19 without RAM, 1A and 1B with each RAM
/// size, all with ROM codes 00-08 (81 in all).
pub(super) fn mbc5_combinations() -> Vec<(u8, u8, u8)> {
    let mut combinations = Vec::new();
    for rom in 0x00..=0x08 {
        combinations.push((0x19, rom, 0x00));
        for cartridge_type in [0x1A, 0x1B] {
            for ram in RAM_CODES {
                combinations.push((cartridge_type, rom, ram));
            }
        }
    }
    combinations
}

/// A byte that differs between neighbouring banks, including banks 256
/// apart, so a lost bank bit 8 shows at most offsets.
fn pattern(index: usize) -> u8 {
    let bank = index / BANK;
    let offset = index % BANK;
    (bank as u8).wrapping_mul(0x9D)
        ^ ((bank >> 8) as u8).wrapping_mul(0x5B)
        ^ (offset as u8)
        ^ ((offset >> 8) as u8).rotate_left(3)
}

/// The patterned ROM for a ROM code, with no header yet. Each bank's first two
/// bytes hold its 9-bit number, little-endian, as in the Mooneye MBC5 ROMs, so
/// 4000-4001 name the bank exactly (bank 0 reads 00 00).
fn base_rom(rom_code: u8) -> Vec<u8> {
    let mut rom: Vec<u8> = (0..0x8000usize << rom_code).map(pattern).collect();
    for bank in 0..rom.len() / BANK {
        rom[bank * BANK] = bank as u8;
        rom[bank * BANK + 1] = (bank >> 8) as u8;
    }
    rom
}

fn with_header(mut rom: Vec<u8>, cartridge_type: u8, ram_code: u8) -> Vec<u8> {
    let rom_code = (rom.len() / 0x8000).trailing_zeros() as u8;
    rom[0x0100..0x0150].fill(0);
    rom[0x0147] = cartridge_type;
    rom[0x0148] = rom_code;
    rom[0x0149] = ram_code;
    refresh_checksum(&mut rom);
    rom
}

fn image(cartridge_type: u8, rom_code: u8, ram_code: u8) -> Vec<u8> {
    with_header(base_rom(rom_code), cartridge_type, ram_code)
}

fn mbc5(cartridge_type: u8, rom_code: u8, ram_code: u8) -> Cartridge {
    Cartridge::from_bytes(&image(cartridge_type, rom_code, ram_code))
        .expect("accepted MBC5 cartridge")
}

fn load_image(rom: Vec<u8>) -> (Cartridge, Model) {
    let cartridge = Cartridge::from_bytes(&rom).expect("accepted MBC5 cartridge");
    let ram_len = ram_bytes(rom[0x0149]);
    (cartridge, Model::new(rom, ram_len))
}

fn describe(cartridge_type: u8, rom_code: u8, ram_code: u8) -> String {
    format!("type {cartridge_type:02X} ROM {rom_code:02X} RAM {ram_code:02X}")
}

/// Calls `test` with every accepted combination, building each ROM size once.
fn for_each_combination(mut test: impl FnMut(u8, u8, u8, Vec<u8>)) {
    for rom_code in 0x00..=0x08 {
        let base = base_rom(rom_code);
        for (cartridge_type, rom, ram_code) in mbc5_combinations() {
            if rom == rom_code {
                let image = with_header(base.clone(), cartridge_type, ram_code);
                test(cartridge_type, rom_code, ram_code, image);
            }
        }
    }
}

/// Independent model of MBC5 rules 1-4 with decision 4 (gb-ctr's RAMG).
struct Model {
    rom: Vec<u8>,
    ram: Vec<u8>,
    ram_enabled: bool,
    romb0: u8,
    romb1: u8,
    ramb: u8,
    ram_writes: u64,
}

impl Model {
    fn new(rom: Vec<u8>, ram_len: usize) -> Self {
        Self {
            rom,
            ram: vec![0; ram_len],
            ram_enabled: false,
            romb0: 1,
            romb1: 0,
            ramb: 0,
            ram_writes: 0,
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            // Decision 4: only exactly 0A enables.
            0x0000..=0x1FFF => self.ram_enabled = value == 0x0A,
            0x2000..=0x2FFF => self.romb0 = value,
            0x3000..=0x3FFF => self.romb1 = value & 0x01,
            0x4000..=0x5FFF => self.ramb = value & 0x0F,
            0x6000..=0x7FFF => {}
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
            // Rule 2: nine bits, and bank 0 is selectable (no 0-to-1 rule).
            0x4000..=0x7FFF => {
                let bank = usize::from(self.romb1) << 8 | usize::from(self.romb0);
                self.rom_byte(bank, addr)
            }
            0xA000..=0xBFFF => self.ram_index(addr).map_or(0xFF, |index| self.ram[index]),
            _ => unreachable!("not a cartridge address: {addr:#06X}"),
        }
    }

    fn rom_byte(&self, bank: usize, addr: u16) -> u8 {
        let banks = self.rom.len() / BANK;
        self.rom[(bank % banks) * BANK + (usize::from(addr) & 0x3FFF)]
    }

    /// Rule 3: four bits, masked to the bank count.
    fn ram_index(&self, addr: u16) -> Option<usize> {
        if !self.ram_enabled || self.ram.is_empty() {
            return None;
        }
        let bank = usize::from(self.ramb) % (self.ram.len() / RAM_BANK);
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

/// The bank number at 4000-4001, as the Mooneye MBC5 ROMs read it.
fn high_bank(cartridge: &Cartridge) -> usize {
    usize::from(cartridge.read(0x4000)) | usize::from(cartridge.read(0x4001)) << 8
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
fn the_test_image_names_every_bank_at_its_first_two_bytes() {
    // Guards the helper the other tests rely on.
    let rom = image(0x19, 0x08, 0x00);
    assert_eq!(rom.len(), 8 * 1024 * 1024);
    for bank in [0, 1, 0xFF, 0x100, 0x101, 0x1FF] {
        assert_eq!(rom[bank * BANK], bank as u8, "bank {bank:#X}");
        assert_eq!(rom[bank * BANK + 1], (bank >> 8) as u8, "bank {bank:#X}");
        assert_ne!(
            rom[bank * BANK + 0x1234],
            rom[(bank ^ 0x100) * BANK + 0x1234],
            "bank {bank:#X} differs from its partner 256 away"
        );
    }
}

#[test]
fn mbc5_starts_with_bank_1_ram_disabled_and_zeroed() {
    for_each_combination(|cartridge_type, rom_code, ram_code, rom| {
        let context = describe(cartridge_type, rom_code, ram_code);
        let (mut cartridge, mut model) = load_image(rom);
        assert_eq!(cartridge.read(0x0000), 0x00, "{context}: bank 0");
        assert_eq!(cartridge.read(0x0001), 0x00, "{context}: bank 0");
        assert_eq!(high_bank(&cartridge), 1, "{context}: ROMB starts at 1");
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
        // RAMB starts at 0: the first bank answers.
        if ram_code != 0x00 {
            cartridge.write(0xA000, 0x77);
            assert_eq!(cartridge.ram()[0], 0x77, "{context}: RAMB starts at 0");
        }
    });
}

#[test]
fn every_rom_bank_number_maps_rom_like_the_model() {
    // Every ROMB0 byte with ROMB1 values whose bit 0 is clear or set, written
    // across both ranges, under RAMB, RAMG and 6000-7FFF writes that must
    // never move ROM.
    let others: [(u16, u8); 5] = [
        (0x4000, 0x00),
        (0x5FFF, 0x0F),
        (0x4000, 0xFF),
        (0x6000, 0x01),
        (0x7FFF, 0xFF),
    ];
    let low_addresses = [0x2000, 0x2ABC, 0x2FFF];
    let high_addresses = [0x3000, 0x3ABC, 0x3FFF];
    for rom_code in 0x00..=0x08 {
        let (mut cartridge, mut model) = load_image(image(0x1B, rom_code, 0x04));
        write_both(&mut cartridge, &mut model, 0x0000, 0x0A);
        for (step, &(other_addr, other_value)) in others.iter().enumerate() {
            write_both(&mut cartridge, &mut model, other_addr, other_value);
            for high in [0x00, 0x01, 0xFE, 0xFF] {
                let addr = high_addresses[(step + usize::from(high)) % 3];
                write_both(&mut cartridge, &mut model, addr, high);
                for value in 0..=u8::MAX {
                    let addr = low_addresses[usize::from(value) % 3];
                    write_both(&mut cartridge, &mut model, addr, value);
                    let context = format!(
                        "ROM {rom_code:02X}, after {other_addr:#06X}={other_value:02X}, ROMB1 {high:02X}, ROMB0 {value:02X}"
                    );
                    assert_matches(&cartridge, &model, &context);
                }
            }
        }
    }
}

/// ROM code, writes, expected bank at 4000-7FFF (0000-3FFF is always bank 0).
type BankCase = (u8, &'static [(u16, u8)], usize);

#[test]
fn bank_numbers_follow_gb_ctr() {
    // Literal bank numbers, independent of the model.
    let cases: [BankCase; 20] = [
        (0x08, &[(0x2000, 0x00)], 0), // bank 0 is selectable
        (0x08, &[(0x2000, 0x20)], 0x20),
        (0x08, &[(0x2000, 0x80)], 0x80),
        (0x08, &[(0x2000, 0xFF)], 0xFF),
        (0x08, &[(0x2000, 0x00), (0x3000, 0x01)], 0x100),
        (0x08, &[(0x3000, 0x01), (0x2000, 0xFF)], 0x1FF),
        (0x08, &[(0x3000, 0xFF)], 0x101), // ROMB0 still 1; only bit 0 of ROMB1
        (0x08, &[(0x3000, 0x01), (0x3000, 0xFE)], 1), // bit 0 cleared again
        (0x08, &[(0x2FFF, 0x22), (0x3FFF, 0x01)], 0x122), // ends of both ranges
        (0x08, &[(0x2000, 0x33), (0x3000, 0x00)], 0x33), // 3000 is not ROMB0
        (0x08, &[(0x3000, 0x01), (0x2FFF, 0x44)], 0x144), // 2FFF is not ROMB1
        (
            0x08,
            &[
                (0x2000, 0x10),
                (0x4000, 0x0F),
                (0x6000, 0x01),
                (0x5FFF, 0xFF),
            ],
            0x10,
        ),
        (0x07, &[(0x3000, 0x01), (0x2000, 0x05)], 5), // 4 MiB: bit 8 masked off
        (0x07, &[(0x2000, 0xFF)], 0xFF),
        (0x06, &[(0x2000, 0x80)], 0), // 2 MiB: 80 masks to 0, which stays 0
        (0x06, &[(0x2000, 0x81)], 1),
        (0x05, &[(0x2000, 0x20)], 0x20), // reachable, unlike MBC1
        (0x05, &[(0x2000, 0x40)], 0),
        (0x00, &[(0x2000, 0x02)], 0), // 32 KiB: 2 masks to bank 0
        (0x00, &[(0x2000, 0x03)], 1),
    ];
    let mut images: Vec<Option<Vec<u8>>> = vec![None; 9];
    for (rom_code, writes, high) in cases {
        let rom = images[usize::from(rom_code)]
            .get_or_insert_with(|| image(0x1B, rom_code, 0x03))
            .clone();
        let mut cartridge = Cartridge::from_bytes(&rom).unwrap();
        for &(addr, value) in writes {
            cartridge.write(addr, value);
        }
        let context = format!("ROM {rom_code:02X}, writes {writes:02X?}");
        assert_eq!(high_bank(&cartridge), high, "{context}: 4000-4001");
        for offset in [0x0000, 0x1234, 0x3FFF] {
            assert_eq!(
                cartridge.read(offset as u16),
                rom[offset],
                "{context}: 0000-3FFF should be bank 0"
            );
            assert_eq!(
                cartridge.read(0x4000 + offset as u16),
                rom[high * BANK + offset],
                "{context}: 4000-7FFF should be bank {high:#05X}"
            );
        }
    }
}

#[test]
fn ram_is_enabled_only_by_exactly_0a_anywhere_in_0000_1fff() {
    // Decision 4 (gb-ctr): 1A, 8A and the rest of the low-nibble-A values
    // disable RAM, unlike MBC1 and MBC3.
    let mut cartridge = mbc5(0x1B, 0x01, 0x02);
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0xA000, 0x5A);
    for value in 0..=u8::MAX {
        for addr in [0x0000, 0x0ABC, 0x1FFF] {
            cartridge.write(addr, value);
            let enabled = value == 0x0A;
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
fn ramb_selects_a_bank_from_its_low_four_bits_masked_to_the_bank_count() {
    for ram_code in RAM_CODES {
        let banks = ram_bytes(ram_code) / RAM_BANK;
        let mut cartridge = mbc5(0x1A, 0x02, ram_code);
        cartridge.write(0x0000, 0x0A);
        for bank in 0..banks as u8 {
            cartridge.write(0x4000, bank);
            cartridge.write(0xA000, 0x10 + bank);
            cartridge.write(0xBFFF, 0x80 + bank);
        }
        let ram = cartridge.ram().to_vec();
        for bank in 0..banks {
            assert_eq!(ram[bank * RAM_BANK], 0x10 + bank as u8, "bank order");
            assert_eq!(ram[bank * RAM_BANK + 0x1FFF], 0x80 + bank as u8);
        }
        for value in 0..=u8::MAX {
            let addr = if value % 2 == 0 { 0x4000 } else { 0x5FFF };
            cartridge.write(addr, value);
            let bank = usize::from(value & 0x0F) % banks;
            let context = format!("RAM {ram_code:02X} ({banks} banks), RAMB {value:02X}");
            assert_eq!(cartridge.read(0xA000), 0x10 + bank as u8, "{context}");
            assert_eq!(cartridge.read(0xBFFF), 0x80 + bank as u8, "{context}");
        }
        assert!(cartridge.ram() == ram.as_slice(), "reads changed RAM");
    }
}

#[test]
fn writes_to_6000_7fff_change_nothing() {
    let (mut cartridge, mut model) = load_image(image(0x1B, 0x08, 0x04));
    for (addr, value) in [
        (0x0000, 0x0A),
        (0x2000, 0x25),
        (0x3000, 0x01),
        (0x4000, 0x0B),
        (0xA000, 0x66),
        (0xBFFF, 0x77),
    ] {
        write_both(&mut cartridge, &mut model, addr, value);
    }
    let writes = cartridge.ram_writes();
    let ram = cartridge.ram().to_vec();
    for value in 0..=u8::MAX {
        for addr in [0x6000, 0x6ABC, 0x7FFF] {
            write_both(&mut cartridge, &mut model, addr, value);
            assert_matches(&cartridge, &model, &format!("{addr:#06X}={value:02X}"));
        }
    }
    assert_eq!(high_bank(&cartridge), 0x125);
    assert_eq!(cartridge.ram_writes(), writes);
    assert!(cartridge.ram() == ram.as_slice());
}

#[test]
fn disabling_ram_keeps_its_contents() {
    let mut cartridge = mbc5(0x1A, 0x00, 0x04);
    cartridge.write(0x0000, 0x0A);
    for bank in 0..16u8 {
        cartridge.write(0x4000, bank);
        for addr in (0xA000..=0xBFFFu16).step_by(0x3F) {
            cartridge.write(addr, (addr as u8) ^ bank.wrapping_mul(0x3C));
        }
    }
    cartridge.write(0x0000, 0x00);
    for bank in 0..16u8 {
        cartridge.write(0x4000, bank);
        for addr in (0xA000..=0xBFFFu16).step_by(0x3F) {
            assert_eq!(cartridge.read(addr), 0xFF, "disabled {addr:#06X}");
            cartridge.write(addr, 0x00);
        }
    }
    cartridge.write(0x1FFF, 0x0A);
    for bank in 0..16u8 {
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
    let mut random = Random(0x6A09_E667_F3BC_C908);
    for_each_combination(|cartridge_type, rom_code, ram_code, rom| {
        let (mut cartridge, mut model) = load_image(rom);
        for step in 0..4_000 {
            let context = format!(
                "{}, step {step}",
                describe(cartridge_type, rom_code, ram_code)
            );
            match random.below(10) {
                0..=3 => {
                    let addr = random.below(0x8000) as u16;
                    let mut value = random.next() as u8;
                    // Bias towards the values that matter: RAMG 0A, ROMB1
                    // bit 0 and small RAMB values.
                    if random.below(2) == 0 {
                        value = match addr {
                            0x0000..=0x1FFF => 0x0A,
                            0x3000..=0x3FFF => value & 0x01,
                            0x4000..=0x5FFF => value & 0x1F,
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
        assert!(cartridge.rom() == model.rom.as_slice(), "ROM unchanged");
    });
}

// --- the M5 save API over MBC5 ------------------------------------------------

#[test]
fn only_type_1b_has_a_battery_and_ram_follows_the_header() {
    for_each_combination(|cartridge_type, rom_code, ram_code, rom| {
        let context = describe(cartridge_type, rom_code, ram_code);
        let cartridge = Cartridge::from_bytes(&rom).unwrap();
        assert_eq!(cartridge.has_battery(), cartridge_type == 0x1B, "{context}");
        assert_eq!(cartridge.ram().len(), ram_bytes(ram_code), "{context}");
        assert!(cartridge.ram().iter().all(|&byte| byte == 0), "{context}");
    });
}

#[test]
fn ram_holds_the_banks_in_ramb_order_and_a_load_shows_in_every_bank() {
    let mut cartridge = mbc5(0x1B, 0x05, 0x04);
    cartridge.write(0x0000, 0x0A);
    let expected = save_image(16 * RAM_BANK);
    for bank in 0..16u8 {
        cartridge.write(0x4000, bank);
        for offset in 0..RAM_BANK {
            cartridge.write(
                0xA000 + offset as u16,
                expected[usize::from(bank) * RAM_BANK + offset],
            );
        }
    }
    assert!(cartridge.ram() == expected.as_slice(), "128 KiB layout");
    assert_eq!(cartridge.ram_writes(), 16 * RAM_BANK as u64);

    let other: Vec<u8> = expected.iter().map(|&byte| !byte).collect();
    let writes = cartridge.ram_writes();
    assert_eq!(cartridge.load_ram(&other), Ok(()));
    assert_eq!(cartridge.ram_writes(), writes, "a load is not a write");
    assert!(cartridge.ram() == other.as_slice());
    for ramb in 0..=0x1Fu8 {
        cartridge.write(0x4000, ramb);
        let bank = usize::from(ramb & 0x0F);
        for offset in [0x0000, 0x0001, 0x1234, 0x1FFF] {
            assert_eq!(
                cartridge.read(0xA000 + offset as u16),
                other[bank * RAM_BANK + offset],
                "RAMB {ramb:02X}, {offset:#06X}"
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
    for_each_combination(|cartridge_type, rom_code, ram_code, rom| {
        if ![0x00, 0x08].contains(&rom_code) {
            return; // The ROM size doesn't matter here; keep the run short.
        }
        let context = describe(cartridge_type, rom_code, ram_code);
        let len = ram_bytes(ram_code);
        let mut cartridge = Cartridge::from_bytes(&rom).unwrap();
        let save = save_image(len);
        assert_eq!(cartridge.load_ram(&save), Ok(()), "{context}");
        assert!(cartridge.ram() == save.as_slice(), "{context}: loaded");
        let before = cartridge.ram().to_vec();
        let mut wrong: Vec<usize> = [
            0,
            1,
            len.wrapping_sub(1),
            len + 1,
            len * 2,
            0x2000,
            0x8000,
            0x1_0000,
            0x2_0000,
        ]
        .into_iter()
        .filter(|&candidate| candidate != len && candidate <= 0x4_0000)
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
    });
}

#[test]
fn ram_writes_counts_only_writes_that_reach_ram() {
    let mut cartridge = mbc5(0x1B, 0x02, 0x05);
    cartridge.write(0xA000, 0x11);
    assert_eq!(cartridge.ram_writes(), 0, "RAM disabled");
    cartridge.write(0x0000, 0x8A);
    cartridge.write(0xA000, 0x11);
    assert_eq!(cartridge.ram_writes(), 0, "8A does not enable");

    for (addr, value) in [
        (0x0000, 0x0A),
        (0x2000, 0x05),
        (0x3000, 0x01),
        (0x4000, 0x07),
        (0x6000, 0x01),
    ] {
        cartridge.write(addr, value);
    }
    assert_eq!(cartridge.ram_writes(), 0, "register writes");

    cartridge.write(0xA000, 0x22);
    cartridge.write(0xA000, 0x22);
    assert_eq!(cartridge.ram_writes(), 2, "repeated values count");

    // 64 KiB: RAMB 0F is bank 7, still mapped.
    cartridge.write(0x4000, 0x0F);
    cartridge.write(0xB000, 0x33);
    assert_eq!(cartridge.ram_writes(), 3, "a masked bank is still RAM");
    cartridge.read(0xA000);
    assert_eq!(cartridge.ram_writes(), 3, "reads");
    assert_eq!(cartridge.ram()[7 * RAM_BANK], 0x22, "bank 7 written twice");
    assert_eq!(cartridge.ram()[7 * RAM_BANK + 0x1000], 0x33);
    assert_eq!(cartridge.ram().iter().filter(|&&b| b != 0).count(), 2);

    // Type 19 has no RAM at all.
    let mut cartridge = mbc5(0x19, 0x03, 0x00);
    cartridge.write(0x0000, 0x0A);
    for addr in [0xA000, 0xB000, 0xBFFF] {
        cartridge.write(addr, 0x5A);
        assert_eq!(cartridge.read(addr), 0xFF);
    }
    assert_eq!(cartridge.ram_writes(), 0, "no RAM");
    assert_eq!(cartridge.load_ram(&[]), Ok(()));
}
