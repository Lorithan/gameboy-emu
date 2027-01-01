//! #129: OAM DMA pauses while the CPU is halted (docs/tasks/ACCURACY.md),
//! except in HALT's first M-cycle and in the one that wakes it. This replaces
//! OAM_DMA.md rule 8. Written ahead of implementation.
//!
//! M-cycles are numbered as in OAM_DMA.md: FF46 is written in M0, M2 to M161
//! copy, and OAM is readable again from M162. HALT is fetched in `Mh` and the
//! CPU wakes in `Mw`, so M(h+2) to M(w-1) copy nothing. Code runs from ROM and
//! the source is VRAM, which don't conflict; a read of VRAM during the
//! transfer returns the byte being copied (#128).

use super::{super::System, halt::nop_rom};
use crate::{
    cpu::{CycleAction, CycleOutcome},
    memory::Cartridge,
    step_support::expect_cycle,
};

const OAM: u16 = 0xFE00;
const SOURCE: u16 = 0x8000;
const FIRST_VBLANK: u64 = (452 + 144 * 456) / 4;
const DI: u8 = 0xF3;
const EI: u8 = 0xFB;
const HALT: u8 = 0x76;

/// The source's byte `index`: never 00, nor FF as blocked OAM reads.
fn byte(index: u64) -> u8 {
    index as u8 + 1
}

/// NOPs with HALT at each of `halts`, as offsets from 0101. The LCD
/// is off, `first` (DI or EI) has run, and a transfer has just been started,
/// so that step `h` from here is `Mh` and fetches offset `h - 1`.
fn machine(first: u8, halts: &[u64], enable: u8) -> System {
    let mut rom = nop_rom();
    rom[0x100] = first;
    for &halt in halts {
        rom[0x101 + halt as usize] = HALT;
    }
    let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
    system.memory.write(0xFF40, 0x11);
    fill(&mut system, enable);
    step(&mut system);
    system.memory.write(0xFF46, (SOURCE >> 8) as u8);
    system
}

/// Fills the source, clears IF and sets IE.
fn fill(system: &mut System, enable: u8) {
    for index in 0..0xA0 {
        system.memory.write(SOURCE + index, byte(index.into()));
    }
    system.memory.write(0xFF0F, 0);
    system.memory.write(0xFFFF, enable);
}

fn step(system: &mut System) -> (CycleAction, CycleOutcome) {
    let trace = expect_cycle(system.step_machine_cycle().unwrap());
    (trace.record.action, trace.outcome)
}

/// Whether OAM is as it should be in `m`, before the transfer's end: readable
/// in M1, and blocked from M2.
fn blocked(system: &System, m: u64) -> bool {
    (system.memory.read(OAM) == 0xFF) == (m > 1)
}

/// Steps from `from` until OAM is readable, and checks the copy.
fn run_to_end(system: &mut System, from: u64) -> u64 {
    for m in from..from + 400 {
        step(system);
        if m > 1 && !blocked(system, m) {
            for index in 0..0xA0 {
                assert_eq!(system.memory.read(OAM + index), byte(index.into()));
            }
            return m;
        }
    }
    panic!("the transfer never ended");
}

#[test]
fn a_transfer_pauses_between_halts_first_mcycle_and_the_waking_one() {
    for first in [DI, EI] {
        for h in [1, 2, 3, 10, 80, 157, 158, 159] {
            for w in [h + 1, h + 2, h + 3, h + 10, h + 300] {
                let context = format!("first {first:02X}, HALT in M{h}, woken in M{w}");
                let mut system = machine(first, &[h - 1], 4);
                for m in 1..w {
                    step(&mut system);
                    assert!(blocked(&system, m), "{context}: OAM in M{m}");
                    if m == h + 1 {
                        // M2 to M(h+1) have copied h bytes.
                        assert_eq!(system.memory.read(SOURCE), byte(h - 1), "{context}");
                    }
                }
                system.memory.write(0xFF0F, 4);
                let (action, _) = step(&mut system);
                let entered = if first == EI {
                    CycleAction::Idle
                } else {
                    CycleAction::Read {
                        addr: 0x101 + h as u16,
                    }
                };
                assert_eq!(action, entered, "{context}: awake");
                let paused = w - (h + 2).min(w);
                assert_eq!(
                    system.memory.read(SOURCE),
                    byte(w - 2 - paused),
                    "{context}: the waking M-cycle copies the next byte"
                );
                assert_eq!(
                    run_to_end(&mut system, w + 1),
                    162 + paused,
                    "{context}: the end"
                );
            }
        }
    }
}

#[test]
fn a_halt_that_outlasts_the_transfer_changes_nothing_once_it_is_copied() {
    for h in [161, 162, 170] {
        let mut system = machine(DI, &[h - 1], 0);
        assert_eq!(run_to_end(&mut system, 1), 162, "HALT in M{h}");
    }
}

#[test]
fn a_transfer_stays_paused_for_as_long_as_the_cpu_sleeps() {
    // IE = 0, so HALT never ends and neither does the transfer.
    let mut system = machine(DI, &[9], 0);
    for m in 1..20_000 {
        step(&mut system);
        assert!(blocked(&system, m), "M{m}");
    }
    assert_eq!(system.cpu_snapshot().pc, 0x10B, "still halted");
    assert_eq!(system.memory.read(0xFF46), 0x80);
}

#[test]
fn a_late_request_keeps_the_transfer_paused_one_mcycle_longer() {
    // The Timer requests in M(w-1) and wakes the CPU in Mw: see
    // halt_timing.rs. Armed after M(w-6), it requests in the fifth M-cycle.
    for first in [DI, EI] {
        for w in [20, 21, 50] {
            let h = 10;
            let mut system = machine(first, &[h - 1], 4);
            for m in 1..w {
                if m == w - 5 {
                    for (addr, value) in [(0xFF07, 0), (0xFF04, 0), (0xFF05, 0xFF), (0xFF07, 5)] {
                        system.memory.write(addr, value);
                    }
                }
                step(&mut system);
                let requested = system.memory.read(0xFF0F) & 4 != 0;
                assert_eq!(requested, m == w - 1, "M{m}");
                assert!(blocked(&system, m), "M{m}");
            }
            assert_eq!(run_to_end(&mut system, w), 162 + w - h - 2, "woken in M{w}");
        }
    }
}

#[test]
fn an_early_request_ends_the_pause_in_its_own_mcycle() {
    // VBlank, with the LCD on: the transfer starts in line 143's HBlank, when
    // VRAM is open, and ends within VBlank, when OAM is.
    for first in [DI, EI] {
        let (h, w) = (3, 12);
        let m0 = FIRST_VBLANK - w;
        let mut rom = nop_rom();
        rom[0x0FF + m0 as usize] = first;
        rom[0x0FF + (m0 + h) as usize] = HALT;
        let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
        fill(&mut system, 1);
        for _ in 1..=m0 {
            step(&mut system);
        }
        system.memory.write(0xFF46, (SOURCE >> 8) as u8);
        for m in 1..w {
            step(&mut system);
            assert_eq!(system.memory.read(0xFF0F), 0xE0, "M{m}");
            assert!(blocked(&system, m), "M{m}");
        }
        assert_eq!(run_to_end(&mut system, w), 162 + w - h - 2);
        assert_eq!(system.memory.read(0xFF0F) & 1, u8::from(first == DI));
    }
}

#[test]
fn each_halt_pauses_the_transfer_again_after_its_own_first_mcycle() {
    // HALT in M5, woken in M15 by a NOP's fetch; HALT again in M17, woken in
    // M30. Each pause leaves out its first and its waking M-cycle.
    let mut system = machine(DI, &[4, 6], 4);
    for m in 1..30 {
        if m == 15 {
            system.memory.write(0xFF0F, 4);
        }
        step(&mut system);
        if m == 15 {
            system.memory.write(0xFF0F, 0);
        }
        assert!(blocked(&system, m), "M{m}");
        assert_eq!(
            system.cpu_snapshot().pc,
            0x101
                + match m {
                    1..5 => m as u16,
                    5..15 => 5,
                    15 => 6,
                    _ => 7,
                },
            "M{m}"
        );
    }
    system.memory.write(0xFF0F, 4);
    assert_eq!(run_to_end(&mut system, 30), 162 + (15 - 7) + (30 - 18));
}

#[test]
fn a_halt_that_does_not_sleep_does_not_pause_the_transfer() {
    // The request is already there, and with IME off HALT runs on.
    let mut system = machine(DI, &[9], 4);
    system.memory.write(0xFF0F, 4);
    assert_eq!(run_to_end(&mut system, 1), 162);
    assert!(system.cpu_snapshot().pc > 0x10B + 100);
}
