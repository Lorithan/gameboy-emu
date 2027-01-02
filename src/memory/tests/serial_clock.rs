//! #132: the serial port's own clock (docs/tasks/ACCURACY.md). It switches
//! each time bit 7 of the timer's counter falls, every 64 M-cycles, and a bit
//! shifts when it goes from high to low. Writing SC sets it low, so a transfer's
//! first bit takes 65 to 128 M-cycles. Written ahead of implementation.
//!
//! As in serial.rs, a `bus.write` is a CPU access, and the counter restarts at
//! zero with a DIV write. Times are in M-cycles.

use super::{Bus, Cartridge};

const SB: u16 = 0xFF01;
const SC: u16 = 0xFF02;
const DIV: u16 = 0xFF04;
const IF: u16 = 0xFF0F;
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

/// Starts a transfer of 00 with the counter at zero.
fn start_aligned(bus: &mut Bus) {
    bus.write(DIV, 0);
    bus.write(IF, 0);
    bus.write(SB, 0);
    bus.write(SC, 0x81);
}

/// Checks a running transfer to its end: the next bit of `left` comes after
/// `first`, and the others every 128 M-cycles. SB starts from 00 and already
/// holds the earlier bits.
fn expect_bits(bus: &mut Bus, first: u32, left: u32, context: &str) {
    let had = bus.read(SB);
    for bit in 0..left {
        advance(bus, if bit == 0 { first - 1 } else { BIT - 1 });
        let before = ((u32::from(had) + 1) << bit) - 1;
        assert_eq!(
            u32::from(bus.read(SB)),
            before & 0xFF,
            "{context}: bit {bit} early"
        );
        assert_eq!(bus.read(IF), 0xE0, "{context}: bit {bit}");
        assert_eq!(bus.read(SC), 0xFF, "{context}: bit {bit}");
        bus.advance_mcycle();
        let after = ((u32::from(had) + 1) << (bit + 1)) - 1;
        assert_eq!(
            u32::from(bus.read(SB)),
            after & 0xFF,
            "{context}: bit {bit} late"
        );
    }
    assert_eq!(
        (bus.read(IF), bus.read(SC)),
        (0xE8, 0x7F),
        "{context}: done"
    );
}

#[test]
fn the_first_bit_takes_65_to_128_mcycles_wherever_sc_is_written() {
    for position in 0..256 {
        let mut bus = new_bus();
        bus.write(DIV, 0);
        bus.write(IF, 0);
        advance(&mut bus, position);
        bus.write(SC, 0x81);
        let first = BIT - position % 64;
        expect_bits(&mut bus, first, 8, &format!("SC written at {position}"));
    }
}

#[test]
fn rewriting_sc_during_a_transfer_restarts_the_clock_and_shifts_nothing() {
    // Decision 4: even while the clock is high (from 64 to 127 and from 192
    // to 255), no bit of the old transfer shifts.
    for position in 0..256 {
        let mut bus = new_bus();
        start_aligned(&mut bus);
        advance(&mut bus, position);
        let sb = [0, 1][(position / BIT) as usize];
        assert_eq!(bus.read(SB), sb, "{position}");
        bus.write(SC, 0x81);
        assert_eq!(bus.read(SB), sb, "{position}: nothing shifts");
        let first = BIT - position % 64;
        expect_bits(&mut bus, first, 8, &format!("SC rewritten at {position}"));
    }
}

#[test]
fn stopping_a_transfer_while_the_clock_is_high_shifts_nothing() {
    for sc in [0x00, 0x01, 0x80] {
        for position in [64, 100, 127] {
            let mut bus = new_bus();
            start_aligned(&mut bus);
            advance(&mut bus, position);
            bus.write(SC, sc);
            advance(&mut bus, 4 * BIT);
            assert_eq!(bus.read(SB), 0, "SC {sc:02X} at {position}");
        }
    }
}

/// Resets the counter `position` M-cycles into an aligned transfer, and checks
/// every bit from there.
fn reset_during_a_transfer(name: &str, reset: fn(&mut Bus)) {
    for position in 0..256 {
        let mut bus = new_bus();
        start_aligned(&mut bus);
        advance(&mut bus, position);
        // Bit 7 is set in the second half of every 64 M-cycles, and the reset
        // makes it fall.
        let switches = position / 64 + u32::from(position % 64 >= 32);
        reset(&mut bus);
        let bits = switches / 2;
        let context = format!("{name} at {position}");
        assert_eq!(u32::from(bus.read(SB)), (1 << bits) - 1, "{context}: SB");
        // From low, two more switches shift the next bit; from high, one.
        let next = if switches % 2 == 0 { BIT } else { 64 };
        expect_bits(&mut bus, next, 8 - bits, &context);
    }
}

#[test]
fn a_div_write_switches_the_clock_only_if_bit_7_was_set() {
    reset_during_a_transfer("DIV", |bus| bus.write(DIV, 0xFF));
}

#[test]
fn entering_stop_switches_the_clock_only_if_bit_7_was_set() {
    reset_during_a_transfer("STOP", Bus::on_stop_entered);
}
