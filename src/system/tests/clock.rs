//! #102 G4b: the narrow `System` clock method (decision 2). The frontend loads
//! the clock on the cartridge before building the `System`, reads it back
//! through `System::cartridge`, and advances it by whole seconds through
//! `System::advance_clock`. Written ahead of implementation.

use super::super::System;
use crate::memory::{Cartridge, ClockRegisters, ClockState};

fn cartridge(cartridge_type: u8) -> Cartridge {
    let mut rom = vec![0; 0x8000];
    rom[0x0147] = cartridge_type;
    // Header checksum: -(sum of 0134-014C) - 25, modulo 256.
    rom[0x014D] = 0xE7u8.wrapping_sub(cartridge_type);
    Cartridge::from_bytes(&rom).unwrap()
}

fn regs([seconds, minutes, hours, days_low, days_high]: [u8; 5]) -> ClockRegisters {
    ClockRegisters {
        seconds,
        minutes,
        hours,
        days_low,
        days_high,
    }
}

#[test]
fn a_clock_loaded_before_the_system_is_built_is_kept() {
    let mut cartridge = cartridge(0x0F);
    let loaded = ClockState {
        live: regs([1, 2, 3, 4, 0x01]),
        latched: regs([5, 6, 7, 8, 0x00]),
    };
    cartridge.load_clock(loaded).unwrap();
    let system = System::new(cartridge);
    assert_eq!(system.cartridge().clock(), Some(loaded));
}

#[test]
fn advance_clock_moves_only_the_live_clock() {
    let mut system = System::new(cartridge(0x0F));
    for _ in 0..100 {
        system.step_machine_cycle().unwrap();
    }
    let cpu = system.cpu_snapshot();
    let ticks = system.elapsed_ticks();
    let frames = system.frames_completed();

    system.advance_clock(86_400 + 3_661);
    let clock = system.cartridge().clock().unwrap();
    assert_eq!(clock.live, regs([1, 1, 1, 1, 0]));
    assert_eq!(clock.latched, regs([0; 5]));
    assert_eq!(system.cpu_snapshot(), cpu, "the CPU did not run");
    assert_eq!(system.elapsed_ticks(), ticks, "no emulated time passed");
    assert_eq!(system.frames_completed(), frames);
    assert_eq!(system.cartridge().ram_writes(), 0);
}

#[test]
fn advance_clock_without_a_clock_does_nothing() {
    let mut system = System::new(cartridge(0x00));
    let cpu = system.cpu_snapshot();
    system.advance_clock(u64::MAX);
    assert_eq!(system.cartridge().clock(), None);
    assert_eq!(system.cpu_snapshot(), cpu);
    assert_eq!(system.elapsed_ticks(), 0);
}
