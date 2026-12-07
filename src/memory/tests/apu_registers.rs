//! #103 A1: APU registers and power, black-box through Bus, against the A1
//! contract in docs/tasks/AUDIO.md. Written ahead of implementation.
//!
//! Expected values are literal, from Pan Docs at bff7a25: Audio Registers
//! gives each field's access type (read/write, write-only, read-only, or
//! unused), and Power Up Sequence gives the DMG post-boot reads. Unused and
//! write-only bits read 1. Nothing is derived from production code.
//!
//! Tests that trigger channels keep length disabled (NRx4 bit 6 clear) and
//! CH1's sweep at 0, so the length, sweep and envelope rules of later slices
//! cannot change what these tests observe. Wave RAM is only touched while CH3
//! is off, so A4's access rules cannot either.

use super::fixture;
use crate::memory::Bus;

const NR52: u16 = 0xFF26;

/// FF10-FF25: (address, bits that always read 1, DMG post-boot read).
const REGISTERS: [(u16, u8, u8); 20] = [
    (0xFF10, 0x80, 0x80),
    (0xFF11, 0x3F, 0xBF),
    (0xFF12, 0x00, 0xF3),
    (0xFF13, 0xFF, 0xFF),
    (0xFF14, 0xBF, 0xBF),
    (0xFF16, 0x3F, 0x3F),
    (0xFF17, 0x00, 0x00),
    (0xFF18, 0xFF, 0xFF),
    (0xFF19, 0xBF, 0xBF),
    (0xFF1A, 0x7F, 0x7F),
    (0xFF1B, 0xFF, 0xFF),
    (0xFF1C, 0x9F, 0x9F),
    (0xFF1D, 0xFF, 0xFF),
    (0xFF1E, 0xBF, 0xBF),
    (0xFF20, 0xFF, 0xFF),
    (0xFF21, 0x00, 0x00),
    (0xFF22, 0x00, 0x00),
    (0xFF23, 0xBF, 0xBF),
    (0xFF24, 0x00, 0x77),
    (0xFF25, 0x00, 0xF3),
];

/// Inside the audio block but not registers: always FF, writes ignored.
const UNMAPPED: [u16; 11] = [
    0xFF15, 0xFF1F, 0xFF27, 0xFF28, 0xFF29, 0xFF2A, 0xFF2B, 0xFF2C, 0xFF2D, 0xFF2E, 0xFF2F,
];

const WAVE: std::ops::RangeInclusive<u16> = 0xFF30..=0xFF3F;

/// Per channel: NR52 status bit, DAC register, trigger register.
const CHANNELS: [(u8, u16, u16); 4] = [
    (0x01, 0xFF12, 0xFF14),
    (0x02, 0xFF17, 0xFF19),
    (0x04, 0xFF1A, 0xFF1E),
    (0x08, 0xFF21, 0xFF23),
];

/// Trigger with length disabled and period bits 0.
const TRIGGER: u8 = 0x80;

fn dac_is_on(channel: usize, value: u8) -> bool {
    if channel == 2 {
        value & 0x80 != 0
    } else {
        value & 0xF8 != 0
    }
}

fn dac_on(channel: usize) -> u8 {
    if channel == 2 { 0x80 } else { 0xF0 }
}

/// A DAC-off value with as many other bits set as the rule allows.
fn dac_off(channel: usize) -> u8 {
    if channel == 2 { 0x7F } else { 0x07 }
}

/// Off, then on: every register cleared and every channel off.
fn power_cycle(bus: &mut Bus) {
    bus.write(NR52, 0x00);
    bus.write(NR52, 0x80);
}

fn register_reads(bus: &Bus) -> Vec<u8> {
    REGISTERS.iter().map(|&(a, _, _)| bus.read(a)).collect()
}

fn cleared_reads() -> Vec<u8> {
    REGISTERS.iter().map(|&(_, mask, _)| mask).collect()
}

fn wave_reads(bus: &Bus) -> Vec<u8> {
    WAVE.map(|a| bus.read(a)).collect()
}

fn memory(bus: &Bus) -> Vec<u8> {
    (0u16..=u16::MAX).map(|a| bus.read(a)).collect()
}

fn in_apu(addr: u16) -> bool {
    (0xFF10..=0xFF3F).contains(&addr)
}

#[test]
fn post_boot_reads_match_the_dmg_table() {
    let (bus, _) = fixture();
    for _ in 0..2 {
        for &(addr, _, boot) in &REGISTERS {
            assert_eq!(bus.read(addr), boot, "post-boot {addr:04X}");
        }
        assert_eq!(bus.read(NR52), 0xF1, "post-boot NR52: on, CH1 on");
        assert_eq!(wave_reads(&bus), vec![0; 16], "wave RAM starts as zeros");
        for addr in UNMAPPED {
            assert_eq!(bus.read(addr), 0xFF, "unmapped {addr:04X}");
        }
    }
}

#[test]
fn every_register_reads_back_every_value_with_its_fixed_bits_set() {
    let (mut bus, _) = fixture();
    power_cycle(&mut bus);
    for (index, &(addr, mask, _)) in REGISTERS.iter().enumerate() {
        let others = register_reads(&bus);
        for value in 0u8..=255 {
            bus.write(addr, value);
            assert_eq!(bus.read(addr), value | mask, "{addr:04X} after {value:02X}");
            let now = register_reads(&bus);
            for (other, &(other_addr, _, _)) in REGISTERS.iter().enumerate() {
                if other != index {
                    assert_eq!(
                        now[other], others[other],
                        "{other_addr:04X} changed by {addr:04X} = {value:02X}"
                    );
                }
            }
            assert_eq!(
                bus.read(NR52) & 0xF0,
                0xF0,
                "power by {addr:04X} = {value:02X}"
            );
        }
    }
}

#[test]
fn nr52_bits_4_to_6_read_1_and_writes_to_bits_0_to_3_are_ignored() {
    let (mut bus, _) = fixture();
    for value in [0x80, 0x8E, 0xF0, 0xFF] {
        bus.write(NR52, value);
        assert_eq!(bus.read(NR52), 0xF1, "on with CH1 on, after {value:02X}");
    }
    power_cycle(&mut bus);
    for value in [0x80, 0x8F, 0xFF] {
        bus.write(NR52, value);
        assert_eq!(
            bus.read(NR52),
            0xF0,
            "on with every channel off, after {value:02X}"
        );
    }
    for value in [0x00, 0x0F, 0x7F] {
        bus.write(NR52, value);
        assert_eq!(bus.read(NR52), 0x70, "off, after {value:02X}");
    }
}

#[test]
fn powering_off_clears_every_register_and_channel_and_powering_on_keeps_them_cleared() {
    for off in [0x00, 0x0F, 0x7F] {
        let (mut bus, _) = fixture();
        for &(addr, _, _) in &REGISTERS {
            bus.write(addr, 0xFF);
        }
        for (channel, &(_, dac, trigger)) in CHANNELS.iter().enumerate() {
            bus.write(dac, dac_on(channel));
            bus.write(trigger, TRIGGER);
        }
        assert_eq!(bus.read(NR52), 0xFF, "on with all four channels on");

        bus.write(NR52, off);
        assert_eq!(register_reads(&bus), cleared_reads(), "off by {off:02X}");
        assert_eq!(bus.read(NR52), 0x70, "off by {off:02X}");

        bus.write(NR52, 0x80);
        assert_eq!(
            register_reads(&bus),
            cleared_reads(),
            "on again after {off:02X}"
        );
        assert_eq!(bus.read(NR52), 0xF0, "no channel comes back on with power");
    }
}

#[test]
fn every_register_write_is_ignored_while_off() {
    let (mut bus, _) = fixture();
    bus.write(NR52, 0x00);
    for &(addr, mask, _) in &REGISTERS {
        for value in 0u8..=255 {
            bus.write(addr, value);
            // Includes NR11 and NR21: on DMG their length bits are written
            // while off, but the duty bits are not, so they still read 3F.
            assert_eq!(bus.read(addr), mask, "{addr:04X} = {value:02X} while off");
        }
        assert_eq!(
            register_reads(&bus),
            cleared_reads(),
            "after writing {addr:04X}"
        );
        assert_eq!(bus.read(NR52), 0x70, "after writing {addr:04X}");
    }
    // DAC-on values and triggers written while off never took effect.
    bus.write(NR52, 0x80);
    assert_eq!(register_reads(&bus), cleared_reads());
    assert_eq!(bus.read(NR52), 0xF0);
}

#[test]
fn powering_on_while_on_changes_nothing() {
    let (mut bus, _) = fixture();
    for (addr, value) in [
        (0xFF11, 0x80),
        (0xFF16, 0xC0),
        (0xFF1C, 0x40),
        (0xFF24, 0x35),
    ] {
        bus.write(addr, value);
    }
    bus.write(0xFF25, 0x5A);
    let registers = register_reads(&bus);
    for value in [0x80, 0x81, 0xF0, 0xFF] {
        bus.write(NR52, value);
        assert_eq!(register_reads(&bus), registers, "NR52 = {value:02X}");
        assert_eq!(bus.read(NR52), 0xF1, "NR52 = {value:02X}");
    }
}

#[test]
fn wave_ram_round_trips_every_value_and_ignores_power() {
    let (mut bus, _) = fixture();
    assert_eq!(bus.read(NR52) & 0x04, 0, "CH3 is off for this test");
    for addr in WAVE {
        for value in 0u8..=255 {
            bus.write(addr, value);
            assert_eq!(bus.read(addr), value, "{addr:04X} = {value:02X}");
        }
    }
    let first: Vec<u8> = (0..16u8).map(|i| i.wrapping_mul(0x1D) ^ 0xA5).collect();
    for (addr, &value) in WAVE.zip(&first) {
        bus.write(addr, value);
    }
    bus.write(NR52, 0x00);
    assert_eq!(wave_reads(&bus), first, "power off keeps wave RAM");

    let second: Vec<u8> = first.iter().map(|v| !v).collect();
    for (addr, &value) in WAVE.zip(&second) {
        bus.write(addr, value);
    }
    assert_eq!(wave_reads(&bus), second, "wave RAM is writable while off");
    bus.write(NR52, 0x80);
    assert_eq!(wave_reads(&bus), second, "power on keeps wave RAM");
    assert_eq!(bus.read(0xFF1A), 0x7F, "wave writes do not reach NR30");
}

#[test]
fn a_trigger_turns_a_channel_on_only_when_its_dac_is_on() {
    let (mut bus, _) = fixture();
    for (channel, &(bit, dac, trigger)) in CHANNELS.iter().enumerate() {
        for value in 0u8..=255 {
            power_cycle(&mut bus);
            bus.write(dac, value);
            assert_eq!(
                bus.read(NR52),
                0xF0,
                "CH{} DAC = {value:02X} alone",
                channel + 1
            );
            bus.write(trigger, TRIGGER);
            let expected = if dac_is_on(channel, value) { bit } else { 0 };
            assert_eq!(
                bus.read(NR52),
                0xF0 | expected,
                "CH{} triggered with DAC register {value:02X}",
                channel + 1
            );
        }
    }
}

#[test]
fn only_bit_7_of_nrx4_triggers() {
    let (mut bus, _) = fixture();
    for (channel, &(_, dac, trigger)) in CHANNELS.iter().enumerate() {
        power_cycle(&mut bus);
        bus.write(dac, dac_on(channel));
        for value in [0x00, 0x07, 0x40, 0x7F] {
            bus.write(trigger, value);
            assert_eq!(bus.read(NR52), 0xF0, "CH{} NRx4 = {value:02X}", channel + 1);
        }
    }
}

#[test]
fn turning_a_dac_off_turns_only_its_channel_off_until_the_next_trigger() {
    let (mut bus, _) = fixture();
    for (channel, &(bit, dac, trigger)) in CHANNELS.iter().enumerate() {
        power_cycle(&mut bus);
        for (other, &(_, other_dac, other_trigger)) in CHANNELS.iter().enumerate() {
            bus.write(other_dac, dac_on(other));
            bus.write(other_trigger, TRIGGER);
        }
        assert_eq!(bus.read(NR52), 0xFF, "all on");

        // Another DAC-on value keeps the channel on.
        bus.write(dac, if channel == 2 { 0xFF } else { 0x08 });
        assert_eq!(bus.read(NR52), 0xFF, "CH{} DAC still on", channel + 1);

        bus.write(dac, dac_off(channel));
        assert_eq!(bus.read(NR52), !bit, "CH{} DAC off", channel + 1);
        bus.write(dac, dac_on(channel));
        assert_eq!(
            bus.read(NR52),
            !bit,
            "CH{} DAC on is not a trigger",
            channel + 1
        );
        bus.write(trigger, TRIGGER);
        assert_eq!(bus.read(NR52), 0xFF, "CH{} retriggered", channel + 1);
    }
}

#[test]
fn post_boot_channel_1_follows_its_dac() {
    let (mut bus, _) = fixture();
    assert_eq!(bus.read(NR52), 0xF1);
    bus.write(0xFF12, 0x00);
    assert_eq!(bus.read(NR52), 0xF0, "NR12 = 00 turns the DAC and CH1 off");
    bus.write(0xFF12, 0xF3);
    assert_eq!(bus.read(NR52), 0xF0, "DAC on again, CH1 still off");
    bus.write(0xFF14, TRIGGER);
    assert_eq!(bus.read(NR52), 0xF1, "retriggered");
}

#[test]
fn time_changes_no_register_while_length_and_sweep_are_off() {
    let (mut bus, _) = fixture();
    power_cycle(&mut bus);
    bus.write(0xFF24, 0x77);
    bus.write(0xFF25, 0xFF);
    for (channel, &(_, dac, trigger)) in CHANNELS.iter().enumerate() {
        bus.write(dac, dac_on(channel));
        bus.write(trigger, TRIGGER);
    }
    let registers = register_reads(&bus);
    assert_eq!(bus.read(NR52), 0xFF);
    // 40,000 M-cycles cover about 20 DIV-APU events, every step of the
    // 8-step sequence more than twice.
    for step in 1..=40_000u32 {
        bus.advance_mcycle();
        if step % 1_000 == 0 {
            assert_eq!(register_reads(&bus), registers, "after {step} M-cycles");
            assert_eq!(bus.read(NR52), 0xFF, "after {step} M-cycles");
        }
    }
}

#[test]
fn unmapped_audio_addresses_read_ff_and_writes_change_nothing() {
    let (mut bus, _) = fixture();
    for power in [0x80, 0x00] {
        bus.write(NR52, power);
        for addr in UNMAPPED {
            for value in [0x00, 0x5A, 0xFF] {
                let before = memory(&bus);
                let timer = bus.timer;
                bus.write(addr, value);
                assert_eq!(
                    bus.read(addr),
                    0xFF,
                    "{addr:04X} = {value:02X}, NR52 {power:02X}"
                );
                assert_eq!(
                    memory(&bus),
                    before,
                    "{addr:04X} = {value:02X}, NR52 {power:02X}"
                );
                assert_eq!(bus.timer, timer);
            }
        }
    }
}

#[test]
fn audio_writes_change_no_address_outside_ff10_to_ff3f() {
    let (mut bus, _) = fixture();
    bus.write(0xC123, 0x87);
    bus.write(0xFF80, 0x64);
    let mapped: Vec<u16> = (0xFF10..=0xFF3F)
        .filter(|a| !UNMAPPED.contains(a))
        .collect();
    assert_eq!(
        mapped.len(),
        37,
        "20 registers, NR52 and 16 bytes of wave RAM"
    );
    for addr in mapped {
        for value in [0x00, 0xFF] {
            let before = memory(&bus);
            let timer = bus.timer;
            bus.write(addr, value);
            let after = memory(&bus);
            for probe in 0u16..=u16::MAX {
                if !in_apu(probe) {
                    assert_eq!(
                        after[usize::from(probe)],
                        before[usize::from(probe)],
                        "{probe:04X} changed by {addr:04X} = {value:02X}"
                    );
                }
            }
            assert_eq!(
                bus.timer, timer,
                "timer changed by {addr:04X} = {value:02X}"
            );
        }
    }
}

#[test]
fn register_writes_never_change_wave_ram() {
    let (mut bus, _) = fixture();
    let pattern: Vec<u8> = (0..16u8).map(|i| i.wrapping_mul(0x3B) ^ 0x5C).collect();
    for (addr, &value) in WAVE.zip(&pattern) {
        bus.write(addr, value);
    }
    // CH3's DAC stays off (NR30 is skipped), so CH3 never plays and wave RAM
    // stays freely readable.
    for &(addr, _, _) in REGISTERS.iter().filter(|&&(a, _, _)| a != 0xFF1A) {
        for value in [0x00, 0x5A, 0xFF] {
            bus.write(addr, value);
            assert_eq!(bus.read(NR52) & 0x04, 0, "CH3 off");
            assert_eq!(wave_reads(&bus), pattern, "{addr:04X} = {value:02X}");
        }
    }
    for value in [0x00, 0x80] {
        bus.write(NR52, value);
        assert_eq!(wave_reads(&bus), pattern, "NR52 = {value:02X}");
    }
}
