//! #98 G4: the MBC3 real-time clock (types 0F and 10), black-box through
//! `Cartridge::read`/`write`, `Cartridge::advance_mcycle` and the save API,
//! against MBC3 rules 3 and 5-11 of docs/tasks/MAPPERS.md. Written ahead of
//! implementation. Expected values are literal or come from the independent
//! `Model` below, never from production code.
//!
//! Registers by select byte: 08 S, 09 M, 0A H, 0B DL, 0C DH (bit 0 day bit 8,
//! bit 6 halt, bit 7 day carry). Reads return the latched copy; writes change
//! the live counter. One second is 2^20 calls to `advance_mcycle`.

use super::mbc1::{Random, image};
use crate::memory::{Cartridge, CartridgeKind, RamLengthError, RamSize};

const SECOND: u64 = 1 << 20;
const HALT: u8 = 0x40;
const CARRY: u8 = 0x80;
/// Bits each register keeps, in select order 08-0C.
const MASKS: [u8; 5] = [0x3F, 0x3F, 0x1F, 0xFF, 0xC1];

const S: u8 = 0;
const M: u8 = 1;
const H: u8 = 2;
const DL: u8 = 3;
const DH: u8 = 4;

/// A 64 KiB clock cartridge: 0F (no RAM) or 10 with `ram_code`.
fn clock(cartridge_type: u8, ram_code: u8) -> Cartridge {
    let mut cartridge = Cartridge::from_bytes(&image(cartridge_type, 0x01, ram_code))
        .expect("accepted MBC3 clock cartridge");
    cartridge.write(0x0000, 0x0A);
    cartridge
}

fn select(cartridge: &mut Cartridge, register: u8) {
    cartridge.write(0x4000, 0x08 + register);
}

fn write(cartridge: &mut Cartridge, register: u8, value: u8) {
    select(cartridge, register);
    cartridge.write(0xA000, value);
}

fn read(cartridge: &mut Cartridge, register: u8) -> u8 {
    select(cartridge, register);
    cartridge.read(0xA000)
}

fn latch(cartridge: &mut Cartridge) {
    cartridge.write(0x6000, 0x00);
    cartridge.write(0x6000, 0x01);
}

/// Latches, then reads all five registers.
fn time(cartridge: &mut Cartridge) -> [u8; 5] {
    latch(cartridge);
    [S, M, H, DL, DH].map(|register| read(cartridge, register))
}

fn advance(cartridge: &mut Cartridge, mcycles: u64) {
    for _ in 0..mcycles {
        cartridge.advance_mcycle();
    }
}

/// Sets the live registers to `[S, M, H, DL, DH]` with the sub-second phase
/// at zero: halted while writing, seconds written last, DH written again to
/// apply its own halt bit.
fn set_time(cartridge: &mut Cartridge, values: [u8; 5]) {
    write(cartridge, DH, values[4] | HALT);
    write(cartridge, H, values[2]);
    write(cartridge, M, values[1]);
    write(cartridge, DL, values[3]);
    write(cartridge, S, values[0]);
    write(cartridge, DH, values[4]);
}

// --- header and mapping -------------------------------------------------------------

#[test]
fn types_0f_and_10_are_mbc3_with_a_timer_and_a_battery() {
    for (cartridge_type, ram_code, ram) in [
        (0x0F, 0x00, RamSize::None),
        (0x10, 0x02, RamSize::Kib8),
        (0x10, 0x03, RamSize::Kib32),
    ] {
        for rom_code in 0x00..=0x06 {
            let cartridge =
                Cartridge::from_bytes(&image(cartridge_type, rom_code, ram_code)).unwrap();
            let context = format!("type {cartridge_type:02X} ROM {rom_code:02X}");
            assert_eq!(
                cartridge.header().kind,
                CartridgeKind::Mbc3 {
                    ram,
                    battery: true,
                    timer: true,
                },
                "{context}"
            );
            assert!(cartridge.has_battery(), "{context}");
            assert_eq!(cartridge.ram().len(), ram.bytes(), "{context}");
        }
    }
}

#[test]
fn a_fresh_clock_reads_zero_and_the_registers_need_ramg() {
    for (cartridge_type, ram_code) in [(0x0F, 0x00), (0x10, 0x03)] {
        let mut cartridge = clock(cartridge_type, ram_code);
        assert_eq!(time(&mut cartridge), [0; 5], "type {cartridge_type:02X}");
        // RAMG gates the clock registers as it gates RAM.
        for disable in [0x00, 0x0B, 0xFF] {
            cartridge.write(0x1FFF, disable);
            for register in [S, M, H, DL, DH] {
                select(&mut cartridge, register);
                for addr in [0xA000, 0xB123, 0xBFFF] {
                    assert_eq!(cartridge.read(addr), 0xFF, "RAMG {disable:02X}");
                    cartridge.write(addr, 0x2A);
                }
            }
        }
        cartridge.write(0x0000, 0x1A);
        assert_eq!(time(&mut cartridge), [0; 5], "disabled writes were ignored");
        assert_eq!(cartridge.ram_writes(), 0);
    }
}

#[test]
fn a_selected_register_answers_at_every_address_in_a000_bfff() {
    let mut cartridge = clock(0x0F, 0x00);
    set_time(&mut cartridge, [0x11, 0x22, 0x13, 0x44, HALT | 0x01]);
    latch(&mut cartridge);
    for (register, expected) in [(S, 0x11), (M, 0x22), (H, 0x13), (DL, 0x44), (DH, 0x41)] {
        select(&mut cartridge, register);
        for addr in (0xA000..=0xBFFFu16).step_by(0x1FF) {
            assert_eq!(cartridge.read(addr), expected, "{register} at {addr:#06X}");
        }
        assert_eq!(cartridge.read(0xBFFF), expected);
    }
    // A write anywhere in A000-BFFF reaches the selected register.
    select(&mut cartridge, M);
    cartridge.write(0xB7C3, 0x05);
    latch(&mut cartridge);
    assert_eq!(read(&mut cartridge, M), 0x05);
}

#[test]
fn type_10_keeps_its_ram_banks_beside_the_clock() {
    let mut cartridge = clock(0x10, 0x03);
    for bank in 0..4u8 {
        cartridge.write(0x4000, bank);
        cartridge.write(0xA000, 0x60 + bank);
    }
    set_time(&mut cartridge, [0x01, 0x02, 0x03, 0x04, HALT]);
    for bank in 0..8u8 {
        cartridge.write(0x4000, bank);
        assert_eq!(cartridge.read(0xA000), 0x60 + (bank & 3), "bank {bank}");
    }
    assert_eq!(
        [0, 0x2000, 0x4000, 0x6000].map(|offset| cartridge.ram()[offset]),
        [0x60, 0x61, 0x62, 0x63],
        "clock writes never reach RAM"
    );
    assert!(cartridge.ram().iter().filter(|&&b| b != 0).count() == 4);
    // Selects 0D and up stay unmapped.
    for value in 0x0D..=0xFF {
        cartridge.write(0x4000, value);
        assert_eq!(cartridge.read(0xA000), 0xFF, "select {value:02X}");
    }
}

// --- reads, writes and the latch ------------------------------------------------

#[test]
fn reads_return_the_latched_copy_and_writes_change_the_live_counter() {
    // Mealybug "written value is not readable until latched".
    let mut cartridge = clock(0x0F, 0x00);
    write(&mut cartridge, DH, HALT);
    write(&mut cartridge, M, 0x10);
    assert_eq!(read(&mut cartridge, M), 0x00, "not latched yet");
    latch(&mut cartridge);
    write(&mut cartridge, M, 0x20);
    assert_eq!(read(&mut cartridge, M), 0x10, "the latched copy");
    latch(&mut cartridge);
    assert_eq!(read(&mut cartridge, M), 0x20);
    // The latched copy doesn't move with the clock.
    write(&mut cartridge, DH, 0x00);
    write(&mut cartridge, S, 0x05);
    latch(&mut cartridge);
    advance(&mut cartridge, 3 * SECOND);
    assert_eq!(read(&mut cartridge, S), 0x05);
    latch(&mut cartridge);
    assert_eq!(read(&mut cartridge, S), 0x08);
}

#[test]
fn each_register_keeps_only_its_valid_bits() {
    // rtc3test "valid bits"; Mealybug register sizes (FF reads back C1, 1F,
    // 3F, 3F).
    let mut cartridge = clock(0x0F, 0x00);
    for register in [S, M, H, DL, DH] {
        for value in 0..=u8::MAX {
            write(&mut cartridge, DH, HALT);
            write(&mut cartridge, register, value);
            latch(&mut cartridge);
            let expected = if register == DH {
                value & MASKS[4]
            } else {
                value & MASKS[usize::from(register)]
            };
            assert_eq!(
                read(&mut cartridge, register),
                expected,
                "register {register}, value {value:02X}"
            );
        }
    }
}

#[test]
fn the_latch_copies_only_on_00_then_01() {
    // (writes to 6000-7FFF, whether the live seconds are visible afterwards)
    let cases: [(&[(u16, u8)], bool); 11] = [
        (&[(0x6000, 0x00), (0x6000, 0x01)], true),
        (&[(0x7FFF, 0x00), (0x6ABC, 0x01)], true),
        (&[(0x6000, 0x01)], false),
        (&[(0x6000, 0x00)], false),
        (&[(0x6000, 0x00), (0x6000, 0x00), (0x6000, 0x01)], true),
        (&[(0x6000, 0x00), (0x6000, 0x02), (0x6000, 0x01)], false),
        (&[(0x6000, 0x00), (0x6000, 0x81)], false),
        (&[(0x6000, 0x00), (0x6000, 0xFF)], false),
        (&[(0x6000, 0x10), (0x6000, 0x01)], false),
        (&[(0x6000, 0x00), (0x4000, 0x09), (0x6000, 0x01)], true),
        (&[(0x6000, 0x00), (0x0000, 0x00), (0x6000, 0x01)], true),
    ];
    for (writes, latches) in cases {
        let mut cartridge = clock(0x0F, 0x00);
        write(&mut cartridge, DH, HALT);
        write(&mut cartridge, S, 0x2A);
        for &(addr, value) in writes {
            cartridge.write(addr, value);
        }
        cartridge.write(0x0000, 0x0A);
        let seen = read(&mut cartridge, S);
        assert_eq!(
            seen,
            if latches { 0x2A } else { 0x00 },
            "writes {writes:02X?}"
        );
    }

    // A latch disarms: a second 01 without a 00 copies nothing new.
    let mut cartridge = clock(0x0F, 0x00);
    write(&mut cartridge, DH, HALT);
    write(&mut cartridge, S, 0x01);
    latch(&mut cartridge);
    write(&mut cartridge, S, 0x02);
    cartridge.write(0x6000, 0x01);
    assert_eq!(read(&mut cartridge, S), 0x01);
}

// --- time ------------------------------------------------------------------------

#[test]
fn one_second_is_exactly_2_pow_20_m_cycles_after_a_seconds_write() {
    let mut cartridge = clock(0x10, 0x02);
    write(&mut cartridge, S, 0x00);
    advance(&mut cartridge, SECOND - 1);
    assert_eq!(time(&mut cartridge)[0], 0x00, "one M-cycle short");
    advance(&mut cartridge, 1);
    assert_eq!(time(&mut cartridge)[0], 0x01);
    advance(&mut cartridge, SECOND - 1);
    assert_eq!(time(&mut cartridge)[0], 0x01);
    advance(&mut cartridge, 1);
    assert_eq!(time(&mut cartridge)[0], 0x02);
}

#[test]
fn a_seconds_write_restarts_the_second_and_other_writes_do_not() {
    // rtc3test RTCS/500 and RTCS/900 against RTCM, RTCH, RTCDL and RTCDH.
    let mut cartridge = clock(0x0F, 0x00);
    write(&mut cartridge, S, 0x00);
    advance(&mut cartridge, SECOND / 2);
    write(&mut cartridge, S, 0x10);
    advance(&mut cartridge, SECOND - 1);
    assert_eq!(
        time(&mut cartridge)[0],
        0x10,
        "a full second after the write"
    );
    advance(&mut cartridge, 1);
    assert_eq!(time(&mut cartridge)[0], 0x11);

    for register in [M, H, DL, DH] {
        let mut cartridge = clock(0x0F, 0x00);
        write(&mut cartridge, S, 0x00);
        advance(&mut cartridge, SECOND / 4);
        write(&mut cartridge, register, 0x00);
        advance(&mut cartridge, SECOND - SECOND / 4 - 1);
        assert_eq!(time(&mut cartridge)[0], 0x00, "register {register}");
        advance(&mut cartridge, 1);
        assert_eq!(
            time(&mut cartridge)[0],
            0x01,
            "register {register}: phase kept"
        );
    }

    // Latching doesn't touch the phase either.
    let mut cartridge = clock(0x0F, 0x00);
    write(&mut cartridge, S, 0x00);
    for _ in 0..8 {
        advance(&mut cartridge, SECOND / 8 - 1);
        latch(&mut cartridge);
        advance(&mut cartridge, 1);
    }
    assert_eq!(time(&mut cartridge)[0], 0x01);
}

#[test]
fn halting_freezes_the_counter_and_the_sub_second_phase() {
    // Mealybug "disabling timer does not reset counter"; rtc3test RTC off/400.
    let mut cartridge = clock(0x0F, 0x00);
    write(&mut cartridge, S, 0x00);
    advance(&mut cartridge, SECOND / 2);
    write(&mut cartridge, DH, HALT);
    advance(&mut cartridge, 3 * SECOND);
    assert_eq!(time(&mut cartridge), [0, 0, 0, 0, HALT], "halted");
    write(&mut cartridge, DH, 0x00);
    advance(&mut cartridge, SECOND / 2 - 1);
    assert_eq!(time(&mut cartridge)[0], 0x00);
    advance(&mut cartridge, 1);
    assert_eq!(time(&mut cartridge)[0], 0x01, "resumed where it stopped");

    // Halted from a fresh start: nothing moves at all.
    let mut cartridge = clock(0x10, 0x02);
    set_time(&mut cartridge, [59, 59, 23, 255, HALT | 0x01]);
    advance(&mut cartridge, 2 * SECOND);
    assert_eq!(time(&mut cartridge), [59, 59, 23, 255, HALT | 0x01]);
}

/// Live registers before one tick, and after it.
type Tick = ([u8; 5], [u8; 5]);

#[test]
fn one_tick_follows_the_rollover_rules() {
    let cases: [Tick; 22] = [
        ([0, 0, 0, 0, 0], [1, 0, 0, 0, 0]),
        ([58, 0, 0, 0, 0], [59, 0, 0, 0, 0]),
        ([59, 0, 0, 0, 0], [0, 1, 0, 0, 0]),
        ([59, 59, 0, 0, 0], [0, 0, 1, 0, 0]),
        ([59, 59, 23, 0, 0], [0, 0, 0, 1, 0]),
        ([59, 59, 23, 255, 0], [0, 0, 0, 0, 0x01]), // day 256
        ([59, 59, 23, 255, 0x01], [0, 0, 0, 0, CARRY]), // day 511 -> 0, carry
        ([59, 59, 23, 255, CARRY | 0x01], [0, 0, 0, 0, CARRY]), // carry stays
        ([5, 0, 0, 7, CARRY], [6, 0, 0, 7, CARRY]), // carry is sticky
        ([59, 59, 23, 7, CARRY], [0, 0, 0, 8, CARRY]),
        // Out-of-range values (rtc3test range tests, Mealybug).
        ([60, 63, 28, 0, 0], [61, 63, 28, 0, 0]), // 28:63:60 -> 28:63:61
        ([63, 0, 0, 0, 0], [0, 0, 0, 0, 0]),      // seconds wrap, no carry
        ([62, 4, 0, 0, 0], [63, 4, 0, 0, 0]),
        ([59, 63, 0, 0, 0], [0, 0, 0, 0, 0]), // minutes wrap, no carry
        ([59, 60, 0, 0, 0], [0, 61, 0, 0, 0]),
        ([59, 62, 3, 0, 0], [0, 63, 3, 0, 0]),
        ([59, 59, 31, 9, 0], [0, 0, 0, 9, 0]), // hours wrap, no carry
        ([59, 59, 24, 9, 0], [0, 0, 25, 9, 0]),
        ([59, 59, 30, 9, 0], [0, 0, 31, 9, 0]),
        ([59, 59, 23, 9, 0], [0, 0, 0, 10, 0]),
        ([59, 59, 22, 0xFE, 0x01], [0, 0, 23, 0xFE, 0x01]),
        ([0, 0x3F, 0x1F, 0xFF, 0x01], [1, 0x3F, 0x1F, 0xFF, 0x01]),
    ];
    for (before, after) in cases {
        let mut cartridge = clock(0x0F, 0x00);
        set_time(&mut cartridge, before);
        advance(&mut cartridge, SECOND);
        assert_eq!(time(&mut cartridge), after, "from {before:?}");
    }
}

#[test]
fn a_clock_ticks_on_from_a_fresh_cartridge() {
    // Decision 6: a fresh clock is zero and running.
    let mut cartridge = clock(0x10, 0x03);
    advance(&mut cartridge, 61 * SECOND);
    assert_eq!(time(&mut cartridge), [1, 1, 0, 0, 0]);
}

#[test]
fn without_a_timer_nothing_ticks_and_08_0c_stay_unmapped() {
    for cartridge_type in [0x11, 0x12, 0x13] {
        let ram_code = if cartridge_type == 0x11 { 0x00 } else { 0x03 };
        let mut cartridge = Cartridge::from_bytes(&image(cartridge_type, 0x01, ram_code)).unwrap();
        cartridge.write(0x0000, 0x0A);
        advance(&mut cartridge, 2 * SECOND);
        for register in [S, M, H, DL, DH] {
            write(&mut cartridge, register, 0x01);
            latch(&mut cartridge);
            assert_eq!(read(&mut cartridge, register), 0xFF);
        }
        assert_eq!(cartridge.ram_writes(), 0, "type {cartridge_type:02X}");
    }
}

// --- the save API -----------------------------------------------------------------

#[test]
fn clock_register_writes_count_as_ram_writes_and_nothing_else_does() {
    // Decision 6.
    let mut cartridge = clock(0x10, 0x02);
    write(&mut cartridge, S, 0x01);
    write(&mut cartridge, S, 0x01);
    write(&mut cartridge, DH, HALT);
    assert_eq!(
        cartridge.ram_writes(),
        3,
        "every register write, repeats too"
    );
    latch(&mut cartridge);
    read(&mut cartridge, S);
    advance(&mut cartridge, 2 * SECOND);
    write(&mut cartridge, DH, 0x00);
    advance(&mut cartridge, 2 * SECOND);
    assert_eq!(
        cartridge.ram_writes(),
        4,
        "latches, reads and ticks don't count"
    );
    cartridge.write(0x0000, 0x00);
    write(&mut cartridge, S, 0x05);
    assert_eq!(cartridge.ram_writes(), 4, "disabled");
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0x4000, 0x00);
    cartridge.write(0xA000, 0x77);
    assert_eq!(cartridge.ram_writes(), 5, "RAM still counts");
    assert_eq!(cartridge.ram()[0], 0x77);
}

#[test]
fn the_ram_save_is_unchanged_by_the_clock() {
    // G4 keeps the M5 save API: ram() and load_ram() cover RAM only. The clock
    // state and the save footer arrive with #102 (G4b) and #99 (G5).
    let mut cartridge = clock(0x0F, 0x00);
    assert!(cartridge.ram().is_empty());
    assert_eq!(cartridge.load_ram(&[]), Ok(()));
    for length in [44, 48, 0x2000] {
        assert_eq!(
            cartridge.load_ram(&vec![0; length]),
            Err(RamLengthError {
                actual: length,
                expected: 0
            })
        );
    }
    let mut cartridge = clock(0x10, 0x03);
    let save: Vec<u8> = (0..0x8000).map(|i| (i % 253) as u8).collect();
    assert_eq!(cartridge.load_ram(&save), Ok(()));
    assert_eq!(
        cartridge.load_ram(&vec![0; 0x8000 + 48]),
        Err(RamLengthError {
            actual: 0x8000 + 48,
            expected: 0x8000
        })
    );
    assert!(cartridge.ram() == save.as_slice());
    assert_eq!(
        time(&mut cartridge),
        [0; 5],
        "a load leaves the clock alone"
    );
}

// --- everything at once --------------------------------------------------------------

/// Independent model of MBC3 rules 3 and 5-11 for a timer cartridge.
struct Model {
    ram: Vec<u8>,
    enabled: bool,
    select: u8,
    live: [u8; 5],
    latched: [u8; 5],
    phase: u64,
    last_latch_write: Option<u8>,
    ram_writes: u64,
}

impl Model {
    fn new(ram_len: usize) -> Self {
        Self {
            ram: vec![0; ram_len],
            enabled: false,
            select: 0,
            live: [0; 5],
            latched: [0; 5],
            phase: 0,
            last_latch_write: None,
            ram_writes: 0,
        }
    }

    fn halted(&self) -> bool {
        self.live[4] & HALT != 0
    }

    fn tick(&mut self) {
        let [s, m, h, dl, dh] = &mut self.live;
        let wrap = |value: &mut u8, last: u8, mask: u8| -> bool {
            if *value == last {
                *value = 0;
                true
            } else {
                *value = value.wrapping_add(1) & mask;
                false
            }
        };
        if !wrap(s, 59, 0x3F) || !wrap(m, 59, 0x3F) || !wrap(h, 23, 0x1F) {
            return;
        }
        let day = u16::from(*dh & 1) << 8 | u16::from(*dl);
        let (day, carry) = if day == 511 { (0, CARRY) } else { (day + 1, 0) };
        *dl = day as u8;
        *dh = (*dh & !1) | (day >> 8) as u8 | carry;
    }

    fn mcycle(&mut self) {
        if self.halted() {
            return;
        }
        self.phase += 1;
        if self.phase == SECOND {
            self.phase = 0;
            self.tick();
        }
    }

    fn ram_index(&self, addr: u16) -> Option<usize> {
        if !self.enabled || self.ram.is_empty() || self.select > 0x07 {
            return None;
        }
        let bank = usize::from(self.select) % (self.ram.len() / 0x2000);
        Some(bank * 0x2000 + usize::from(addr - 0xA000))
    }

    fn register(&self) -> Option<usize> {
        (self.enabled && (0x08..=0x0C).contains(&self.select))
            .then(|| usize::from(self.select - 0x08))
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..=0x1FFF => self.enabled = value & 0x0F == 0x0A,
            0x2000..=0x3FFF => {}
            0x4000..=0x5FFF => self.select = value,
            0x6000..=0x7FFF => {
                if self.last_latch_write == Some(0x00) && value == 0x01 {
                    self.latched = self.live;
                }
                self.last_latch_write = Some(value);
            }
            0xA000..=0xBFFF => {
                if let Some(register) = self.register() {
                    self.live[register] = value & MASKS[register];
                    if register == 0 {
                        self.phase = 0;
                    }
                    self.ram_writes += 1;
                } else if let Some(index) = self.ram_index(addr) {
                    self.ram[index] = value;
                    self.ram_writes += 1;
                }
            }
            _ => unreachable!(),
        }
    }

    fn read(&self, addr: u16) -> u8 {
        if let Some(register) = self.register() {
            self.latched[register]
        } else {
            self.ram_index(addr).map_or(0xFF, |index| self.ram[index])
        }
    }
}

#[test]
fn random_sequences_match_the_model() {
    let mut random = Random(0xB504_F333_F9DE_6484);
    for (cartridge_type, ram_code, ram_len) in
        [(0x0F, 0x00, 0), (0x10, 0x02, 0x2000), (0x10, 0x03, 0x8000)]
    {
        for run in 0..3 {
            let mut cartridge =
                Cartridge::from_bytes(&image(cartridge_type, 0x01, ram_code)).unwrap();
            let mut model = Model::new(ram_len);
            for step in 0..600 {
                let context =
                    format!("type {cartridge_type:02X} RAM {ram_code:02X}, run {run}, step {step}");
                match random.below(20) {
                    0 => {
                        let value = if random.below(4) == 0 {
                            random.next() as u8
                        } else {
                            0x0A
                        };
                        cartridge.write(0x0000, value);
                        model.write(0x0000, value);
                    }
                    1..=3 => {
                        let value = match random.below(4) {
                            0 => random.next() as u8,
                            1 => random.below(4) as u8,
                            _ => 0x08 + random.below(5) as u8,
                        };
                        cartridge.write(0x4000, value);
                        model.write(0x4000, value);
                    }
                    4..=6 => {
                        let value = match random.below(4) {
                            0 => random.next() as u8,
                            1 => 0x01,
                            _ => 0x00,
                        };
                        cartridge.write(0x6000, value);
                        model.write(0x6000, value);
                    }
                    7..=9 => {
                        let addr = 0xA000 + random.below(0x2000) as u16;
                        let value = match random.below(4) {
                            // Halt sometimes, and values near rollovers.
                            0 => [0x00, HALT, 0x01, CARRY | 0x01][random.below(4) as usize],
                            1 => [59, 23, 63, 31, 255][random.below(5) as usize],
                            _ => random.next() as u8,
                        };
                        cartridge.write(addr, value);
                        model.write(addr, value);
                    }
                    10..=13 => {
                        let addr = 0xA000 + random.below(0x2000) as u16;
                        assert_eq!(
                            cartridge.read(addr),
                            model.read(addr),
                            "{context}, {addr:#06X}"
                        );
                    }
                    14..=17 => {
                        let mcycles = random.below(5_000);
                        for _ in 0..mcycles {
                            cartridge.advance_mcycle();
                            model.mcycle();
                        }
                    }
                    _ => {
                        // Run to just before, at or just after the next tick.
                        let remaining = SECOND - model.phase;
                        let mcycles = (remaining + random.below(3)).saturating_sub(1);
                        for _ in 0..mcycles {
                            cartridge.advance_mcycle();
                            model.mcycle();
                        }
                    }
                }
                assert_eq!(cartridge.ram_writes(), model.ram_writes, "{context}: count");
            }
            // Latch and compare the whole clock at the end.
            for (addr, value) in [(0x0000, 0x0A), (0x6000, 0x00), (0x6000, 0x01)] {
                cartridge.write(addr, value);
                model.write(addr, value);
            }
            for register in 0x08..=0x0C {
                cartridge.write(0x4000, register);
                model.write(0x4000, register);
                assert_eq!(
                    cartridge.read(0xA000),
                    model.read(0xA000),
                    "final {register:02X}"
                );
            }
            assert!(cartridge.ram() == model.ram.as_slice(), "final RAM");
        }
    }
}
