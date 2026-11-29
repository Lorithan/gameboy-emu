//! #91 C2: the MBC1 mapper, black-box through `Cartridge::read` and
//! `Cartridge::write`, against rules 1-4 of docs/tasks/MBC1.md. Written ahead
//! of implementation. Expected values come from the independent `Model`
//! below or from literal bank numbers, never from production code.

use super::refresh_checksum;
use crate::memory::Cartridge;

const BANK: usize = 0x4000;
const RAM_BANK: usize = 0x2000;

/// Addresses that show which banks answer: both ends of each area.
const ROM_PROBES: [u16; 8] = [
    0x0000, 0x0001, 0x2000, 0x3FFF, 0x4000, 0x4001, 0x6000, 0x7FFF,
];
const RAM_PROBES: [u16; 4] = [0xA000, 0xA001, 0xB000, 0xBFFF];

/// Every accepted MBC1 combination of type, ROM code and RAM code.
pub(super) fn mbc1_combinations() -> Vec<(u8, u8, u8)> {
    let mut combinations = Vec::new();
    for rom in 0x00..=0x06 {
        combinations.push((0x01, rom, 0x00));
        for cartridge_type in [0x02, 0x03] {
            combinations.push((cartridge_type, rom, 0x02));
            if rom <= 0x04 {
                combinations.push((cartridge_type, rom, 0x03));
            }
        }
    }
    combinations
}

/// A byte that differs between banks at every offset (0x9D is odd, so the
/// bank term is a bijection for fewer than 256 banks).
fn pattern(index: usize) -> u8 {
    let bank = (index / BANK) as u8;
    let offset = index % BANK;
    bank.wrapping_mul(0x9D) ^ (offset as u8) ^ ((offset >> 8) as u8).rotate_left(3)
}

/// A whole cartridge of the declared size, patterned outside a valid header.
pub(super) fn image(cartridge_type: u8, rom_code: u8, ram_code: u8) -> Vec<u8> {
    let mut rom: Vec<u8> = (0..0x8000usize << rom_code).map(pattern).collect();
    rom[0x0100..0x0150].fill(0);
    rom[0x0147] = cartridge_type;
    rom[0x0148] = rom_code;
    rom[0x0149] = ram_code;
    refresh_checksum(&mut rom);
    rom
}

pub(super) fn ram_bytes(ram_code: u8) -> usize {
    match ram_code {
        0x00 => 0,
        0x02 => 0x2000,
        0x03 => 0x8000,
        _ => unreachable!(),
    }
}

fn load(cartridge_type: u8, rom_code: u8, ram_code: u8) -> (Cartridge, Model) {
    let rom = image(cartridge_type, rom_code, ram_code);
    let cartridge = Cartridge::from_bytes(&rom).expect("accepted MBC1 cartridge");
    (cartridge, Model::new(rom, ram_bytes(ram_code)))
}

/// Independent model of rules 1-4.
struct Model {
    rom: Vec<u8>,
    ram: Vec<u8>,
    ram_enabled: bool,
    bank1: u8,
    bank2: u8,
    mode: u8,
}

impl Model {
    fn new(rom: Vec<u8>, ram_len: usize) -> Self {
        Self {
            rom,
            ram: vec![0; ram_len], // Decision 3: RAM starts at 0x00.
            ram_enabled: false,
            bank1: 0,
            bank2: 0,
            mode: 0,
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram_enabled = value & 0x0F == 0x0A,
            0x2000..=0x3FFF => self.bank1 = value & 0x1F,
            0x4000..=0x5FFF => self.bank2 = value & 0x03,
            0x6000..=0x7FFF => self.mode = value & 0x01,
            0xA000..=0xBFFF => {
                if let Some(index) = self.ram_index(addr) {
                    self.ram[index] = value;
                }
            }
            _ => unreachable!("not a cartridge address: {addr:#06X}"),
        }
    }

    fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => {
                let bank = if self.mode == 1 {
                    usize::from(self.bank2) << 5
                } else {
                    0
                };
                self.rom_byte(bank, addr)
            }
            0x4000..=0x7FFF => {
                let low = if self.bank1 == 0 { 1 } else { self.bank1 };
                self.rom_byte(usize::from(self.bank2) << 5 | usize::from(low), addr)
            }
            0xA000..=0xBFFF => self.ram_index(addr).map_or(0xFF, |index| self.ram[index]),
            _ => unreachable!("not a cartridge address: {addr:#06X}"),
        }
    }

    fn rom_byte(&self, bank: usize, addr: u16) -> u8 {
        let banks = self.rom.len() / BANK;
        self.rom[(bank % banks) * BANK + (usize::from(addr) & 0x3FFF)]
    }

    fn ram_index(&self, addr: u16) -> Option<usize> {
        if !self.ram_enabled || self.ram.is_empty() {
            return None;
        }
        let bank = if self.ram.len() == 4 * RAM_BANK && self.mode == 1 {
            usize::from(self.bank2)
        } else {
            0
        };
        Some(bank * RAM_BANK + usize::from(addr - 0xA000))
    }
}

/// Cartridge reads take `&self`: they have no side effects (DMA relies on it).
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

/// ROM byte of `bank` at offset `offset`, straight from the image.
fn bank_byte(rom: &[u8], bank: usize, offset: usize) -> u8 {
    rom[bank * BANK + offset]
}

#[test]
fn rom_only_maps_its_32_kib_ignores_writes_and_has_no_ram() {
    let rom = image(0x00, 0x00, 0x00);
    let mut cartridge = Cartridge::from_bytes(&rom).unwrap();
    // Writes that would switch banks or enable RAM on an MBC1.
    for (addr, value) in [
        (0x0000, 0x0A),
        (0x2000, 0x01),
        (0x3FFF, 0x02), // As MBC1 BANK1, 2 would map bank 0 of 2
        (0x4000, 0x03),
        (0x6000, 0x01),
        (0x7FFF, 0xA5),
        (0xA000, 0x5A),
        (0xBFFF, 0x5A),
    ] {
        cartridge.write(addr, value);
    }
    for addr in 0x0000..=0x7FFFu16 {
        assert_eq!(cartridge.read(addr), rom[usize::from(addr)], "{addr:#06X}");
    }
    for addr in 0xA000..=0xBFFFu16 {
        assert_eq!(cartridge.read(addr), 0xFF, "{addr:#06X}");
    }
    assert_eq!(cartridge.rom(), rom.as_slice());
}

#[test]
fn mbc1_starts_in_mode_0_with_bank_1_and_ram_disabled_and_zeroed() {
    for (cartridge_type, rom_code, ram_code) in mbc1_combinations() {
        let context = format!("type {cartridge_type:02X} ROM {rom_code:02X} RAM {ram_code:02X}");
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
fn every_bank_register_value_maps_rom_like_the_model() {
    // Values beyond the register widths check that high bits are dropped;
    // mode values FE/FF check that only bit 0 counts.
    let bank2_values = [0x00, 0x01, 0x02, 0x03, 0x04, 0x07, 0xFC, 0xFF];
    let mode_values = [0x00, 0x01, 0xFE, 0xFF];
    let bank1_addresses = [0x2000, 0x2ABC, 0x3FFF];
    for rom_code in 0x00..=0x06 {
        let (mut cartridge, mut model) = load(0x01, rom_code, 0x00);
        for (m, &mode) in mode_values.iter().enumerate() {
            write_both(&mut cartridge, &mut model, [0x6000, 0x7FFF][m % 2], mode);
            for (b, &bank2) in bank2_values.iter().enumerate() {
                write_both(&mut cartridge, &mut model, [0x4000, 0x5FFF][b % 2], bank2);
                for bank1 in 0..=u8::MAX {
                    let addr = bank1_addresses[usize::from(bank1) % 3];
                    write_both(&mut cartridge, &mut model, addr, bank1);
                    let context = format!(
                        "ROM {rom_code:02X}, mode {mode:02X}, BANK2 {bank2:02X}, BANK1 {bank1:02X}"
                    );
                    assert_matches(&cartridge, &model, &context);
                }
            }
        }
    }
}

/// ROM code, writes, expected bank at 0000-3FFF and at 4000-7FFF.
type BankCase = (u8, &'static [(u16, u8)], usize, usize);

#[test]
fn bank_numbers_follow_the_pan_docs_examples() {
    // These are literal bank numbers, independent of the model.
    let cases: [BankCase; 12] = [
        (0x03, &[(0x2000, 0x00)], 0, 1),                    // 0 acts as 1
        (0x03, &[(0x2000, 0x10)], 0, 0),                    // 256 KiB: 10 masks to bank 0
        (0x03, &[(0x2000, 0x20)], 0, 1),                    // bit 5 dropped, then 0 -> 1
        (0x01, &[(0x2000, 0x04)], 0, 0),                    // 64 KiB: 04 masks to 0, not 1
        (0x01, &[(0x2000, 0x05)], 0, 1),                    // 64 KiB: 05 masks to 1
        (0x04, &[(0x4000, 0x01), (0x2000, 0x05)], 0, 5),    // 512 KiB: BANK2 masked away
        (0x04, &[(0x4000, 0x01), (0x6000, 0x01)], 0, 1),    // ... in mode 1 too
        (0x05, &[(0x4000, 0x01), (0x2000, 0x00)], 0, 0x21), // 1 MiB: 20 is unreachable
        (0x05, &[(0x4000, 0x01), (0x6000, 0x01)], 0x20, 0x21),
        (0x05, &[(0x4000, 0x03), (0x6000, 0x01)], 0x20, 0x21), // 64 banks: bit 6 masked
        (0x06, &[(0x4000, 0x03), (0x2000, 0x1F)], 0, 0x7F),
        (
            0x06,
            &[(0x4000, 0x02), (0x6000, 0x01), (0x2000, 0x03)],
            0x40,
            0x43,
        ),
    ];
    for (rom_code, writes, low, high) in cases {
        let rom = image(0x01, rom_code, 0x00);
        let mut cartridge = Cartridge::from_bytes(&rom).unwrap();
        for &(addr, value) in writes {
            cartridge.write(addr, value);
        }
        let context = format!("ROM {rom_code:02X}, writes {writes:02X?}");
        for offset in [0x0000, 0x1234, 0x3FFF] {
            assert_eq!(
                cartridge.read(offset as u16),
                bank_byte(&rom, low, offset),
                "{context}: 0000-3FFF should be bank {low:#04X}"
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
    let (mut cartridge, _) = load(0x03, 0x01, 0x02);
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
            // A write while disabled is lost; while enabled it lands.
            cartridge.write(0xA000, 0x99);
            cartridge.write(0x0000, 0x0A);
            let stored = if enabled { 0x99 } else { 0x5A };
            assert_eq!(cartridge.read(0xA000), stored, "{context}");
            cartridge.write(0xA000, 0x5A);
        }
    }
}

#[test]
fn a_32_kib_ram_switches_banks_only_in_mode_1() {
    let (mut cartridge, _) = load(0x03, 0x04, 0x03);
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0x6000, 0x01);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        cartridge.write(0xA000, 0x10 + bank);
        cartridge.write(0xBFFF, 0x20 + bank);
    }
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        assert_eq!(cartridge.read(0xA000), 0x10 + bank, "mode 1, bank {bank}");
        assert_eq!(cartridge.read(0xBFFF), 0x20 + bank, "mode 1, bank {bank}");
    }
    cartridge.write(0x6000, 0x00);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        assert_eq!(
            cartridge.read(0xA000),
            0x10,
            "mode 0 sees bank 0, BANK2 {bank}"
        );
        assert_eq!(
            cartridge.read(0xBFFF),
            0x20,
            "mode 0 sees bank 0, BANK2 {bank}"
        );
    }
    // Writes in mode 0 land in bank 0 whatever BANK2 holds.
    cartridge.write(0x4000, 0x03);
    cartridge.write(0xA000, 0x77);
    cartridge.write(0x6000, 0x01);
    cartridge.write(0x4000, 0x00);
    assert_eq!(cartridge.read(0xA000), 0x77);
    cartridge.write(0x4000, 0x03);
    assert_eq!(cartridge.read(0xA000), 0x13);
}

#[test]
fn an_8_kib_ram_ignores_bank2_in_both_modes() {
    // 1 MiB ROM with 8 KiB RAM: BANK2 drives ROM bits 5-6, never RAM.
    let (mut cartridge, _) = load(0x03, 0x05, 0x02);
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0xA123, 0x42);
    for mode in [0x00, 0x01] {
        cartridge.write(0x6000, mode);
        for bank2 in 0..4 {
            cartridge.write(0x4000, bank2);
            assert_eq!(cartridge.read(0xA123), 0x42, "mode {mode}, BANK2 {bank2}");
        }
    }
}

#[test]
fn disabling_ram_keeps_its_contents() {
    let (mut cartridge, _) = load(0x02, 0x00, 0x03);
    cartridge.write(0x0000, 0x0A);
    for addr in 0xA000..=0xBFFFu16 {
        cartridge.write(addr, (addr as u8) ^ 0x3C);
    }
    cartridge.write(0x0000, 0x00);
    for addr in 0xA000..=0xBFFFu16 {
        assert_eq!(cartridge.read(addr), 0xFF, "disabled {addr:#06X}");
        cartridge.write(addr, 0x00);
    }
    cartridge.write(0x1FFF, 0xFA);
    for addr in 0xA000..=0xBFFFu16 {
        assert_eq!(cartridge.read(addr), (addr as u8) ^ 0x3C, "{addr:#06X}");
    }
}

/// Small deterministic generator (xorshift64), so failures reproduce.
pub(super) struct Random(pub(super) u64);

impl Random {
    pub(super) fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub(super) fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn random_access_sequences_match_the_model_and_never_change_the_rom() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for (cartridge_type, rom_code, ram_code) in mbc1_combinations() {
        let (mut cartridge, mut model) = load(cartridge_type, rom_code, ram_code);
        for step in 0..4_000 {
            let context = format!(
                "type {cartridge_type:02X} ROM {rom_code:02X} RAM {ram_code:02X}, step {step}"
            );
            match random.below(10) {
                0..=3 => {
                    let addr = random.below(0x8000) as u16;
                    // Bias RAMG writes towards the enabling nibble.
                    let mut value = random.next() as u8;
                    if addr < 0x2000 && random.below(2) == 0 {
                        value = value & 0xF0 | 0x0A;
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
        }
        // Every RAM byte in every bank agrees at the end.
        write_both(&mut cartridge, &mut model, 0x0000, 0x0A);
        write_both(&mut cartridge, &mut model, 0x6000, 0x01);
        for bank2 in 0..4 {
            write_both(&mut cartridge, &mut model, 0x4000, bank2);
            for addr in 0xA000..=0xBFFFu16 {
                assert_eq!(cartridge.read(addr), model.read(addr), "final {addr:#06X}");
            }
        }
        assert_eq!(cartridge.rom(), model.rom.as_slice(), "ROM unchanged");
    }
}
