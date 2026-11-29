//! #92 C3 (core): the save API on `Cartridge` (docs/tasks/MBC1.md, "C3 core
//! test contract"). Written ahead of implementation. Expected values come
//! from literal layouts and an independent count of RAM writes, never from
//! production code.

use super::mbc1::{Random, image, mbc1_combinations, ram_bytes};
use crate::memory::{Cartridge, RamLengthError};

const RAM_BANK: usize = 0x2000;

fn mbc1(cartridge_type: u8, rom_code: u8, ram_code: u8) -> Cartridge {
    Cartridge::from_bytes(&image(cartridge_type, rom_code, ram_code))
        .expect("accepted MBC1 cartridge")
}

fn rom_only() -> Cartridge {
    let mut rom = vec![0; 0x8000];
    rom[0x014D] = 0xE7;
    Cartridge::from_bytes(&rom).expect("valid ROM-only cartridge")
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

/// Selects RAM bank `bank` the way a game does: mode 1, then BANK2.
fn select_ram_bank(cartridge: &mut Cartridge, bank: u8) {
    cartridge.write(0x6000, 0x01);
    cartridge.write(0x4000, bank);
}

/// Lengths a save file could plausibly have, other than `len`.
fn wrong_lengths(len: usize) -> Vec<usize> {
    let mut lengths: Vec<usize> = [
        Some(0),
        Some(1),
        len.checked_sub(1),
        Some(len + 1),
        Some(len * 2),
        Some(0x0800),
        Some(0x2000),
        Some(0x8000),
        Some(0x10000),
    ]
    .into_iter()
    .flatten()
    .filter(|&candidate| candidate != len)
    .collect();
    lengths.sort_unstable();
    lengths.dedup();
    lengths
}

#[test]
fn only_type_03_has_a_battery() {
    assert!(!rom_only().has_battery(), "ROM-only");
    for (cartridge_type, rom_code, ram_code) in mbc1_combinations() {
        assert_eq!(
            mbc1(cartridge_type, rom_code, ram_code).has_battery(),
            cartridge_type == 0x03,
            "type {cartridge_type:02X}, ROM {rom_code:02X}, RAM {ram_code:02X}"
        );
    }
}

#[test]
fn ram_has_the_header_size_and_starts_zeroed() {
    assert!(rom_only().ram().is_empty(), "ROM-only");
    for (cartridge_type, rom_code, ram_code) in mbc1_combinations() {
        let cartridge = mbc1(cartridge_type, rom_code, ram_code);
        let context = format!("type {cartridge_type:02X}, ROM {rom_code:02X}, RAM {ram_code:02X}");
        assert_eq!(cartridge.ram().len(), ram_bytes(ram_code), "{context}");
        assert!(cartridge.ram().iter().all(|&byte| byte == 0), "{context}");
    }
}

#[test]
fn ram_holds_the_banks_in_order() {
    // 32 KiB: bank n's A000-BFFF is ram()[n * 2000h..][..2000h].
    let mut cartridge = mbc1(0x03, 0x01, 0x03);
    cartridge.write(0x0000, 0x0A);
    let expected = save_image(4 * RAM_BANK);
    for bank in 0..4u8 {
        select_ram_bank(&mut cartridge, bank);
        for offset in 0..RAM_BANK {
            let value = expected[usize::from(bank) * RAM_BANK + offset];
            cartridge.write(0xA000 + offset as u16, value);
        }
    }
    assert!(cartridge.ram() == expected.as_slice(), "32 KiB layout");
    assert_eq!(cartridge.ram()[0x0000], expected[0x0000], "bank 0, A000");
    assert_eq!(cartridge.ram()[0x2000], expected[0x2000], "bank 1, A000");
    assert_eq!(cartridge.ram()[0x5FFF], expected[0x5FFF], "bank 2, BFFF");
    assert_eq!(cartridge.ram()[0x7FFF], expected[0x7FFF], "bank 3, BFFF");

    // 8 KiB: one bank, whatever BANK2 holds.
    let mut cartridge = mbc1(0x03, 0x01, 0x02);
    cartridge.write(0x0000, 0x0A);
    select_ram_bank(&mut cartridge, 0x03);
    let expected = save_image(RAM_BANK);
    for (offset, &value) in expected.iter().enumerate() {
        cartridge.write(0xA000 + offset as u16, value);
    }
    assert!(cartridge.ram() == expected.as_slice(), "8 KiB layout");
}

#[test]
fn load_ram_replaces_every_byte_and_reads_see_it() {
    for (cartridge_type, rom_code, ram_code) in mbc1_combinations() {
        let len = ram_bytes(ram_code);
        if len == 0 {
            continue;
        }
        let context = format!("type {cartridge_type:02X}, ROM {rom_code:02X}, RAM {ram_code:02X}");
        let mut cartridge = mbc1(cartridge_type, rom_code, ram_code);
        let save = save_image(len);
        assert_eq!(cartridge.load_ram(&save), Ok(()), "{context}");
        assert!(cartridge.ram() == save.as_slice(), "{context}");

        // Loading changes no register: RAM is still disabled.
        assert_eq!(cartridge.read(0xA000), 0xFF, "{context}, still disabled");

        cartridge.write(0x0000, 0x0A);
        for bank in 0..len / RAM_BANK {
            select_ram_bank(&mut cartridge, bank as u8);
            for offset in 0..RAM_BANK {
                assert_eq!(
                    cartridge.read(0xA000 + offset as u16),
                    save[bank * RAM_BANK + offset],
                    "{context}, bank {bank}, {offset:#06X}"
                );
            }
        }

        // A second load replaces the first entirely.
        let other: Vec<u8> = save.iter().map(|&byte| !byte).collect();
        assert_eq!(cartridge.load_ram(&other), Ok(()), "{context}");
        assert!(cartridge.ram() == other.as_slice(), "{context}, reloaded");
    }
}

#[test]
fn load_ram_accepts_only_an_empty_save_without_ram() {
    let mut cartridges = vec![("ROM-only".to_string(), rom_only())];
    for rom_code in 0x00..=0x06 {
        cartridges.push((
            format!("MBC1, ROM {rom_code:02X}"),
            mbc1(0x01, rom_code, 0x00),
        ));
    }
    for (context, mut cartridge) in cartridges {
        assert_eq!(cartridge.load_ram(&[]), Ok(()), "{context}");
        for wrong in wrong_lengths(0) {
            assert_eq!(
                cartridge.load_ram(&vec![0xEE; wrong]),
                Err(RamLengthError {
                    actual: wrong,
                    expected: 0
                }),
                "{context}, {wrong} bytes"
            );
        }
        assert!(cartridge.ram().is_empty(), "{context}");
        assert_eq!(cartridge.ram_writes(), 0, "{context}");
    }
}

#[test]
fn load_ram_rejects_any_other_length_and_changes_nothing() {
    for (cartridge_type, rom_code, ram_code) in mbc1_combinations() {
        let len = ram_bytes(ram_code);
        if len == 0 {
            continue;
        }
        let context = format!("type {cartridge_type:02X}, ROM {rom_code:02X}, RAM {ram_code:02X}");
        let mut cartridge = mbc1(cartridge_type, rom_code, ram_code);
        let save = save_image(len);
        cartridge.load_ram(&save).unwrap();
        cartridge.write(0x0000, 0x0A);
        cartridge.write(0xA123, 0x77);
        let before = cartridge.ram().to_vec();
        let writes = cartridge.ram_writes();
        let visible = cartridge.read(0xA123);

        for wrong in wrong_lengths(len) {
            assert_eq!(
                cartridge.load_ram(&vec![0xEE; wrong]),
                Err(RamLengthError {
                    actual: wrong,
                    expected: len
                }),
                "{context}, {wrong} bytes"
            );
            assert!(
                cartridge.ram() == before.as_slice(),
                "{context}, {wrong} bytes"
            );
            assert_eq!(cartridge.ram_writes(), writes, "{context}, {wrong} bytes");
            assert_eq!(cartridge.read(0xA123), visible, "{context}, {wrong} bytes");
        }
    }
}

#[test]
fn load_ram_leaves_the_write_count_and_registers_alone() {
    let mut cartridge = mbc1(0x03, 0x01, 0x03);
    cartridge.write(0x0000, 0x0A);
    select_ram_bank(&mut cartridge, 0x02);
    for value in [1, 2, 3] {
        cartridge.write(0xA000, value);
    }
    assert_eq!(cartridge.ram_writes(), 3);

    let save = save_image(0x8000);
    cartridge.load_ram(&save).unwrap();
    assert_eq!(cartridge.ram_writes(), 3, "a load is not a write");
    assert_eq!(
        cartridge.read(0xA000),
        save[2 * RAM_BANK],
        "still enabled, bank 2"
    );

    cartridge.write(0x0000, 0x00);
    cartridge.load_ram(&save).unwrap();
    assert_eq!(cartridge.read(0xA000), 0xFF, "still disabled");
    assert_eq!(cartridge.ram_writes(), 3);
}

#[test]
fn ram_writes_counts_each_write_that_reaches_ram() {
    let mut cartridge = mbc1(0x03, 0x01, 0x03);
    assert_eq!(cartridge.ram_writes(), 0, "at start");

    cartridge.write(0xA000, 0x11);
    assert_eq!(cartridge.ram_writes(), 0, "RAM disabled");

    for (addr, value) in [
        (0x0000, 0x0A),
        (0x2000, 0x05),
        (0x4000, 0x01),
        (0x6000, 0x01),
    ] {
        cartridge.write(addr, value);
    }
    assert_eq!(cartridge.ram_writes(), 0, "register writes");

    cartridge.write(0xA000, 0x22);
    assert_eq!(cartridge.ram_writes(), 1);
    cartridge.write(0xA000, 0x22);
    assert_eq!(
        cartridge.ram_writes(),
        2,
        "the same value again still counts"
    );
    cartridge.write(0xBFFF, 0x00);
    assert_eq!(cartridge.ram_writes(), 3, "writing 00 over 00 counts");

    for addr in [0x0000, 0x4000, 0xA000, 0xBFFF] {
        cartridge.read(addr);
    }
    assert_eq!(cartridge.ram_writes(), 3, "reads");

    cartridge.write(0x1FFF, 0x0B);
    cartridge.write(0xA000, 0x33);
    assert_eq!(cartridge.ram_writes(), 3, "disabled again");
    assert_eq!(cartridge.ram()[RAM_BANK], 0x22, "bank 1 kept its value");
}

#[test]
fn cartridges_without_ram_never_count_writes() {
    let mut cartridges = vec![("ROM-only".to_string(), rom_only())];
    for rom_code in 0x00..=0x06 {
        cartridges.push((
            format!("MBC1, ROM {rom_code:02X}"),
            mbc1(0x01, rom_code, 0x00),
        ));
    }
    for (context, mut cartridge) in cartridges {
        cartridge.write(0x0000, 0x0A);
        for addr in (0xA000..=0xBFFF).step_by(0x101).chain([0xBFFF]) {
            cartridge.write(addr, 0x5A);
        }
        assert_eq!(cartridge.ram_writes(), 0, "{context}");
    }
}

#[test]
fn random_sequences_count_exactly_the_writes_that_reach_ram() {
    let mut random = Random(0xD1B5_4A32_D192_ED03);
    for (cartridge_type, rom_code, ram_code) in mbc1_combinations() {
        let context = format!("type {cartridge_type:02X}, ROM {rom_code:02X}, RAM {ram_code:02X}");
        let mut cartridge = mbc1(cartridge_type, rom_code, ram_code);
        let has_ram = ram_bytes(ram_code) > 0;
        let mut enabled = false;
        let mut expected = 0u64;
        for step in 0..3000 {
            match random.below(10) {
                0..=2 => {
                    let addr = random.below(0x8000) as u16;
                    let value = if random.below(2) == 0 {
                        0x0A | (random.below(16) as u8) << 4
                    } else {
                        random.next() as u8
                    };
                    cartridge.write(addr, value);
                    if addr < 0x2000 {
                        enabled = value & 0x0F == 0x0A;
                    }
                }
                3..=7 => {
                    let addr = 0xA000 + random.below(0x2000) as u16;
                    cartridge.write(addr, random.next() as u8);
                    if has_ram && enabled {
                        expected += 1;
                    }
                }
                _ => {
                    let addr = random.below(0x10000) as u16;
                    if addr < 0x8000 || (0xA000..0xC000).contains(&addr) {
                        cartridge.read(addr);
                    }
                }
            }
            assert_eq!(cartridge.ram_writes(), expected, "{context}, step {step}");
        }
    }
}

#[test]
fn ram_length_error_is_a_standard_error_with_both_lengths() {
    use std::error::Error;
    let error = RamLengthError {
        actual: 12_345,
        expected: 32_768,
    };
    let copy = error;
    assert_eq!(copy, error);
    assert_ne!(
        error,
        RamLengthError {
            actual: 32_768,
            expected: 12_345
        }
    );
    let standard: &dyn Error = &error;
    assert!(standard.source().is_none());
    let message = standard.to_string();
    assert!(message.contains("12345"), "missing actual: {message}");
    assert!(message.contains("32768"), "missing expected: {message}");
    assert!(!format!("{error:?}").is_empty());
}
