//! #97 G3: a minimal serial port (FF01 SB, FF02 SC) with nothing connected,
//! black-box through Bus, against the G3 contract in docs/tasks/MAPPERS.md.
//! Written ahead of implementation.
//!
//! Each test treats a `bus.write` as a CPU access and then calls
//! `advance_mcycle` once per M-cycle, as System does. The serial clock is the
//! falling edge of bit 8 of the timer's 16-bit internal counter (every 512
//! T-cycles, 128 M-cycles). A DIV write resets that counter to zero, so tests
//! that need an exact phase write DIV first: the first edge then falls in
//! the 128th call. Expected values are literal or come from the independent
//! `Model` below, never from production code.

use super::{Bus, Cartridge};

const SB: u16 = 0xFF01;
const SC: u16 = 0xFF02;
const DIV: u16 = 0xFF04;
const IF: u16 = 0xFF0F;
const SERIAL_FLAG: u8 = 0x08;
/// M-cycles per serial bit on the DMG internal clock (8192 Hz).
const BIT: u32 = 128;

fn new_bus() -> Bus {
    let mut rom = vec![0; 0x8000];
    rom[0x014D] = 0xE7;
    Bus::new(Cartridge::from_bytes(&rom).unwrap())
}

fn advance(bus: &mut Bus, mcycles: u32) {
    for _ in 0..mcycles {
        bus.advance_mcycle();
    }
}

fn serial_requested(bus: &Bus) -> bool {
    bus.read(IF) & SERIAL_FLAG != 0
}

/// SB after `shifts` bits of an unconnected transfer that started with `sb`:
/// the outgoing bits move left and a 1 comes in on the right each time.
fn shifted(sb: u8, shifts: u32) -> u8 {
    let mut value = sb;
    for _ in 0..shifts {
        value = value << 1 | 1;
    }
    value
}

/// Starts an internal-clock transfer of `sb` with the counter at zero.
fn start_aligned(bus: &mut Bus, sb: u8) {
    bus.write(DIV, 0);
    bus.write(SB, sb);
    bus.write(SC, 0x81);
}

// --- registers ----------------------------------------------------------------

#[test]
fn after_boot_sb_is_00_sc_reads_7e_and_no_serial_interrupt_is_pending() {
    let bus = new_bus();
    assert_eq!(bus.read(SB), 0x00);
    assert_eq!(bus.read(SC), 0x7E);
    assert!(!serial_requested(&bus));
}

#[test]
fn sb_holds_any_byte_and_sc_keeps_bits_7_and_0_with_the_rest_reading_1() {
    let mut bus = new_bus();
    for value in 0..=u8::MAX {
        bus.write(SB, value);
        assert_eq!(bus.read(SB), value, "SB {value:02X}");
    }
    for value in 0..=u8::MAX {
        bus.write(SC, value);
        assert_eq!(bus.read(SC), value | 0x7E, "SC written {value:02X}");
        assert_eq!(bus.read(SB), 0xFF, "an SC write leaves SB alone");
    }
    // Reads change nothing.
    let mut bus = new_bus();
    bus.write(SB, 0x5A);
    bus.write(SC, 0x80);
    for _ in 0..100 {
        assert_eq!((bus.read(SB), bus.read(SC)), (0x5A, 0xFE));
    }
}

// --- an internal-clock transfer ------------------------------------------------

#[test]
fn an_internal_clock_transfer_shifts_in_ones_and_completes_after_eight_bits() {
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x55);
    assert_eq!(bus.read(SC), 0xFF, "in progress");
    for call in 1..=8 * BIT {
        bus.advance_mcycle();
        let shifts = call / BIT;
        if call < 8 * BIT {
            assert_eq!(bus.read(SB), shifted(0x55, shifts), "M-cycle {call}");
            assert_eq!(bus.read(SC), 0xFF, "M-cycle {call}: still in progress");
            assert!(!serial_requested(&bus), "M-cycle {call}: no interrupt yet");
        }
    }
    assert_eq!(bus.read(SB), 0xFF, "nothing connected: FF received");
    assert_eq!(bus.read(SC), 0x7F, "bit 7 cleared, internal clock kept");
    assert!(serial_requested(&bus), "IF bit 3 at the same M-cycle");
    assert_eq!(
        bus.read(IF),
        0xE1 | SERIAL_FLAG,
        "only the serial flag added"
    );

    // Done: nothing more happens.
    advance(&mut bus, 20 * BIT);
    assert_eq!((bus.read(SB), bus.read(SC)), (0xFF, 0x7F));
}

#[test]
fn the_literal_partial_values_of_sb() {
    // Independent of `shifted`: 55 = 0101_0101.
    let expected = [0x55, 0xAB, 0x57, 0xAF, 0x5F, 0xBF, 0x7F, 0xFF, 0xFF];
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x55);
    for (bits, &value) in expected.iter().enumerate() {
        assert_eq!(bus.read(SB), value, "after {bits} bits");
        advance(&mut bus, BIT);
    }
}

#[test]
fn the_bits_follow_the_counter_not_the_sc_write() {
    // Post-boot the counter is ABC8, with bit 8 set; it falls at AC00, 56
    // T-cycles (14 M-cycles) later. So a transfer started at once completes
    // after 14 + 7 * 128 = 910 M-cycles, not 1024 (Mooneye boot_sclk_align).
    let mut bus = new_bus();
    bus.write(SC, 0x81);
    advance(&mut bus, 13);
    assert_eq!(bus.read(SB), 0x00, "no bit before the edge");
    bus.advance_mcycle();
    assert_eq!(bus.read(SB), 0x01, "first bit at M-cycle 14");
    advance(&mut bus, 7 * BIT - 1);
    assert!(!serial_requested(&bus), "M-cycle 909");
    bus.advance_mcycle();
    assert!(serial_requested(&bus), "M-cycle 910");
    assert_eq!(bus.read(SC), 0x7F);

    // Started half-way through a bit, the first bit comes 64 M-cycles later.
    let mut bus = new_bus();
    bus.write(DIV, 0);
    advance(&mut bus, 64);
    bus.write(SC, 0x81);
    advance(&mut bus, 63);
    assert_eq!(bus.read(SB), 0x00);
    bus.advance_mcycle();
    assert_eq!(bus.read(SB), 0x01, "edge at counter 0200");
    advance(&mut bus, 7 * BIT);
    assert!(
        serial_requested(&bus),
        "64 + 7 * 128 M-cycles after the write"
    );
}

#[test]
fn a_second_transfer_raises_the_interrupt_again() {
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x00);
    advance(&mut bus, 8 * BIT);
    assert!(serial_requested(&bus));
    bus.write(IF, 0x00);
    assert!(
        !serial_requested(&bus),
        "IF bit 3 is cleared like any other"
    );
    bus.write(SB, 0x0F);
    bus.write(SC, 0x81);
    advance(&mut bus, 8 * BIT - 1);
    assert!(!serial_requested(&bus));
    assert_eq!(bus.read(SB), 0xFF);
    bus.advance_mcycle();
    assert!(serial_requested(&bus), "second completion");
}

// --- no completion -------------------------------------------------------------

#[test]
fn an_external_clock_transfer_never_completes_with_nothing_connected() {
    for sc in [0x80, 0xFE] {
        let mut bus = new_bus();
        bus.write(SB, 0x3C);
        bus.write(SC, sc);
        advance(&mut bus, 100 * BIT);
        assert_eq!(bus.read(SB), 0x3C, "SC {sc:02X}: no bits");
        assert_eq!(bus.read(SC), 0xFE, "SC {sc:02X}: still waiting");
        assert!(!serial_requested(&bus), "SC {sc:02X}");
    }
}

#[test]
fn without_bit_7_nothing_is_transferred() {
    for sc in [0x00, 0x01, 0x7F] {
        let mut bus = new_bus();
        bus.write(SB, 0xA5);
        bus.write(SC, sc);
        advance(&mut bus, 20 * BIT);
        assert_eq!(bus.read(SB), 0xA5, "SC {sc:02X}");
        assert_eq!(bus.read(SC), (sc & 0x81) | 0x7E, "SC {sc:02X}");
        assert!(!serial_requested(&bus), "SC {sc:02X}");
    }
}

// --- writes during a transfer (project policy) ----------------------------------

#[test]
fn writing_sc_during_a_transfer_starts_the_bit_count_again() {
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x00);
    advance(&mut bus, 3 * BIT);
    assert_eq!(bus.read(SB), 0x07);
    bus.write(SC, 0x81);
    advance(&mut bus, 5 * BIT);
    assert!(
        !serial_requested(&bus),
        "eight edges from the start, but only five since the rewrite"
    );
    assert_eq!(bus.read(SC), 0xFF);
    advance(&mut bus, 3 * BIT);
    assert!(serial_requested(&bus), "eight edges after the rewrite");
    assert_eq!(bus.read(SB), 0xFF);
}

#[test]
fn clearing_bit_7_during_a_transfer_stops_it_and_keeps_the_partial_sb() {
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x00);
    advance(&mut bus, 3 * BIT);
    bus.write(SC, 0x01);
    advance(&mut bus, 20 * BIT);
    assert_eq!(bus.read(SB), 0x07, "three bits, then nothing");
    assert_eq!(bus.read(SC), 0x7F);
    assert!(!serial_requested(&bus), "a stopped transfer raises nothing");
}

#[test]
fn switching_to_the_external_clock_during_a_transfer_stalls_it() {
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x00);
    advance(&mut bus, 3 * BIT);
    bus.write(SC, 0x80);
    advance(&mut bus, 20 * BIT);
    assert_eq!(bus.read(SB), 0x07);
    assert_eq!(bus.read(SC), 0xFE);
    assert!(!serial_requested(&bus));
    // Back to the internal clock: a full eight bits from here.
    bus.write(SC, 0x81);
    advance(&mut bus, 8 * BIT - 1);
    assert!(!serial_requested(&bus));
    bus.advance_mcycle();
    assert!(serial_requested(&bus));
}

#[test]
fn writing_sb_during_a_transfer_replaces_what_is_left_to_shift() {
    let mut bus = new_bus();
    start_aligned(&mut bus, 0xFF);
    advance(&mut bus, 3 * BIT);
    bus.write(SB, 0x00);
    advance(&mut bus, 4 * BIT);
    assert_eq!(bus.read(SB), 0x0F, "four ones shifted into 00");
    advance(&mut bus, BIT);
    assert_eq!(bus.read(SB), 0x1F, "the eighth bit completes the transfer");
    assert!(serial_requested(&bus));
    assert_eq!(bus.read(SC), 0x7F);
}

// --- edges from counter resets ---------------------------------------------------

#[test]
fn a_div_write_is_a_serial_clock_edge_only_when_bit_8_was_set() {
    // Counter 0100-01FF has bit 8 set; resetting it to 0 is a falling edge,
    // as it is for TIMA's selected bit.
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x00);
    advance(&mut bus, 64); // counter 0100
    bus.write(DIV, 0);
    assert_eq!(bus.read(SB), 0x01, "edge from the reset");
    advance(&mut bus, BIT - 1);
    assert_eq!(bus.read(SB), 0x01);
    bus.advance_mcycle();
    assert_eq!(bus.read(SB), 0x03, "next edge a full bit after the reset");

    // Bit 8 clear (counter 00FC): no edge.
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x00);
    advance(&mut bus, 63);
    bus.write(DIV, 0);
    assert_eq!(bus.read(SB), 0x00);
    advance(&mut bus, BIT);
    assert_eq!(bus.read(SB), 0x01);
}

#[test]
fn entering_stop_resets_the_counter_with_the_same_edge_rule() {
    let mut bus = new_bus();
    start_aligned(&mut bus, 0x00);
    advance(&mut bus, 100); // counter 0190, bit 8 set
    bus.on_stop_entered();
    assert_eq!(bus.read(SB), 0x01, "edge from the reset");
    assert_eq!(bus.read(DIV), 0x00);
    advance(&mut bus, BIT);
    assert_eq!(bus.read(SB), 0x03);
}

// --- everything at once ------------------------------------------------------------

/// Independent model of the G3 rules.
struct Model {
    counter: u16,
    sb: u8,
    sc: u8,
    bits: u8,
    requested: bool,
}

impl Model {
    fn new() -> Self {
        Self {
            counter: 0xABC8,
            sb: 0,
            sc: 0,
            bits: 0,
            requested: false,
        }
    }

    fn edge_if_bit_8_fell(&mut self, before: u16) {
        if before & 0x100 == 0 || self.counter & 0x100 != 0 {
            return;
        }
        if self.sc & 0x81 != 0x81 {
            return;
        }
        self.sb = self.sb << 1 | 1;
        self.bits += 1;
        if self.bits == 8 {
            self.bits = 0;
            self.sc &= 0x01;
            self.requested = true;
        }
    }

    fn mcycle(&mut self) {
        for _ in 0..4 {
            let before = self.counter;
            self.counter = self.counter.wrapping_add(1);
            self.edge_if_bit_8_fell(before);
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            SB => self.sb = value,
            SC => {
                self.sc = value & 0x81;
                self.bits = 0;
            }
            DIV => {
                let before = self.counter;
                self.counter = 0;
                self.edge_if_bit_8_fell(before);
            }
            IF => self.requested = value & SERIAL_FLAG != 0,
            _ => unreachable!(),
        }
    }
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[test]
fn random_sequences_match_the_model() {
    let mut random = Random(0x853C_49E6_748F_EA9B);
    for run in 0..20 {
        let mut bus = new_bus();
        let mut model = Model::new();
        for step in 0..3_000 {
            match random.below(16) {
                0 => {
                    let value = random.below(256) as u8;
                    bus.write(SB, value);
                    model.write(SB, value);
                }
                1..=2 => {
                    // Mostly 81 and 80; sometimes anything.
                    let value = match random.below(4) {
                        0 => 0x80,
                        1 => random.below(256) as u8,
                        _ => 0x81,
                    };
                    bus.write(SC, value);
                    model.write(SC, value);
                }
                3 => {
                    bus.write(DIV, 0);
                    model.write(DIV, 0);
                }
                4 => {
                    let value = if random.below(2) == 0 { 0x00 } else { 0x08 };
                    bus.write(IF, value);
                    model.write(IF, value);
                }
                _ => {
                    for _ in 0..random.below(300) {
                        bus.advance_mcycle();
                        model.mcycle();
                    }
                }
            }
            let context = format!("run {run}, step {step}");
            assert_eq!(bus.read(SB), model.sb, "{context}: SB");
            assert_eq!(bus.read(SC), model.sc | 0x7E, "{context}: SC");
            assert_eq!(serial_requested(&bus), model.requested, "{context}: IF");
            assert_eq!(bus.read(DIV), (model.counter >> 8) as u8, "{context}: DIV");
        }
    }
}
