//! #129: when a halted CPU sees an interrupt request (docs/tasks/ACCURACY.md).
//! Requests come from the devices themselves, and every wait is compared with
//! the same program running NOPs, which sees each request in its own M-cycle.
//! Steps count M-cycles from 1. The Joypad's wake is in joypad.rs.

use super::{super::System, halt::nop_rom};
use crate::{
    cpu::{CycleAction, CycleOutcome},
    memory::{Cartridge, Interrupt},
    step_support::expect_cycle,
};

/// The step that raises the first VBlank, from the post-boot seed.
const FIRST_VBLANK: u64 = (452 + 144 * 456) / 4;
const EI: u8 = 0xFB;
const DI: u8 = 0xF3;
const HALT: u8 = 0x76;
const NOP: u8 = 0;

struct Source {
    name: &'static str,
    /// Its bit in IF and IE.
    mask: u8,
    vector: u16,
    setup: &'static [(u16, u8)],
    /// Whether a halted CPU sees it one M-cycle after a running one.
    late: bool,
}

const fn source(
    name: &'static str,
    mask: u8,
    vector: u16,
    setup: &'static [(u16, u8)],
    late: bool,
) -> Source {
    Source {
        name,
        mask,
        vector,
        setup,
        late,
    }
}

const SOURCES: [Source; 8] = [
    source("VBlank", 1, 0x40, &[], false),
    source("STAT LYC", 2, 0x48, &[(0xFF45, 2), (0xFF41, 0x40)], false),
    source("STAT mode 2", 2, 0x48, &[(0xFF41, 0x20)], false),
    source("STAT mode 1", 2, 0x48, &[(0xFF41, 0x10)], false),
    source("STAT mode 0", 2, 0x48, &[(0xFF41, 0x08)], true),
    source("Timer, 4 M-cycles", 4, 0x50, &TIMER, true),
    source(
        "Timer, 16 M-cycles",
        4,
        0x50,
        &[(0xFF05, 0xFE), (0xFF07, 6)],
        true,
    ),
    source("Serial", 8, 0x58, &[(0xFF02, 0x81)], true),
];
const TIMER: [(u16, u8); 2] = [(0xFF05, 0xFA), (0xFF07, 5)];

/// NOPs after `program`.
fn machine(program: &[u8], enable: u8, setup: &[(u16, u8)]) -> System {
    let mut rom = nop_rom();
    rom[0x100..0x100 + program.len()].copy_from_slice(program);
    let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
    for &(addr, value) in setup {
        system.memory.write(addr, value);
    }
    system.memory.write(0xFF0F, 0);
    system.memory.write(0xFFFF, enable);
    system
}

/// `first`, then `nops` NOPs, then `last`, which is fetched in step
/// `nops + 2` from address `0x101 + nops`.
fn program(first: u8, nops: usize, last: u8) -> Vec<u8> {
    let mut program = vec![NOP; nops + 2];
    program[0] = first;
    program[nops + 1] = last;
    program
}

fn flags(system: &System) -> u8 {
    system.memory.read(0xFF0F) & 0x1F
}

/// The step whose device advance sets a bit of `mask` in IF.
fn run_to_request(system: &mut System, mask: u8) -> (u64, CycleAction) {
    for step in 1..=FIRST_VBLANK + 4 {
        let trace = expect_cycle(system.step_machine_cycle().unwrap());
        if flags(system) & mask != 0 {
            return (step, trace.record.action);
        }
    }
    panic!("no request");
}

/// The step that raises the request, and the one that completes its entry.
fn entry(system: &mut System, source: &Source) -> (u64, u64) {
    let (request, _) = run_to_request(system, source.mask);
    for step in request + 1..request + 10 {
        let trace = expect_cycle(system.step_machine_cycle().unwrap());
        if let CycleOutcome::InterruptEntryComplete { interrupt } = trace.outcome {
            assert_eq!(interrupt.vector_address(), source.vector, "{}", source.name);
            return (request, step);
        }
    }
    panic!("{}: no entry", source.name);
}

#[test]
fn with_ime_halt_enters_the_late_sources_one_mcycle_after_a_nop_wait() {
    for source in &SOURCES {
        for nops in 1..=4 {
            let name = source.name;
            let mut running = machine(&program(EI, nops, NOP), source.mask, source.setup);
            let (request, complete) = entry(&mut running, source);
            assert_eq!(complete, request + 4, "{name}: running code");

            let mut halted = machine(&program(EI, nops, HALT), source.mask, source.setup);
            assert!(request > nops as u64 + 2, "{name}: requested before HALT");
            assert_eq!(
                entry(&mut halted, source),
                (request, complete + u64::from(source.late)),
                "{name}, {nops} NOPs before HALT"
            );
            // The interrupt returns to the instruction after HALT.
            let sp = halted.cpu_snapshot().sp;
            assert_eq!(halted.memory.read(sp), 2 + nops as u8, "{name}");
        }
    }
}

#[test]
fn without_ime_halt_resumes_from_the_late_sources_one_mcycle_later() {
    for source in &SOURCES {
        for nops in 1..=4 {
            let name = source.name;
            let after_halt = 0x102 + nops as u16;
            let mut system = machine(&program(DI, nops, HALT), source.mask, source.setup);
            let (_, mut action) = run_to_request(&mut system, source.mask);
            if source.late {
                assert_eq!(action, CycleAction::Idle, "{name}: still asleep");
                assert_eq!(system.cpu_snapshot().pc, after_halt);
                action = expect_cycle(system.step_machine_cycle().unwrap())
                    .record
                    .action;
            }
            assert_eq!(
                action,
                CycleAction::Read { addr: after_halt },
                "{name}, {nops} NOPs before HALT"
            );
            assert_eq!(system.cpu_snapshot().pc, after_halt + 1, "{name}");
            assert_ne!(flags(&system) & source.mask, 0, "{name}: stays pending");
        }
    }
}

/// Resets DIV and arms the Timer so that it requests in the fifth step.
fn timer_in_five(system: &mut System) {
    for (addr, value) in [(0xFF07, 0), (0xFF04, 0), (0xFF05, 0xFF), (0xFF07, 5)] {
        system.memory.write(addr, value);
    }
}

#[test]
fn the_extra_mcycle_starts_only_once_the_cpu_is_asleep() {
    // The Timer requests in step 5, and HALT is fetched in every step around
    // it. With IME off, `INC B` follows.
    const REQUEST: u64 = 5;
    for fetched in 2..=7 {
        let mut code = program(DI, fetched as usize - 2, HALT);
        code.push(0x04);
        let after_halt = 0x0FF + fetched as u16 + 1;
        let mut system = machine(&code, 4, &[]);
        timer_in_five(&mut system);
        let fetch = (1..=20).find(|_| {
            let trace = expect_cycle(system.step_machine_cycle().unwrap());
            trace.record.action == CycleAction::Read { addr: after_halt }
        });
        // Requested by then, HALT doesn't sleep: the next step fetches.
        let expected = (REQUEST + 1).max(fetched + 1);
        assert_eq!(fetch, Some(expected), "HALT fetched in step {fetched}");

        // With IME on, a request up to HALT's own fetch is running code's.
        let code = program(EI, fetched as usize - 2, HALT);
        let mut system = machine(&code, 4, &[]);
        timer_in_five(&mut system);
        let complete = (1..=20).find(|_| {
            let trace = expect_cycle(system.step_machine_cycle().unwrap());
            matches!(
                trace.outcome,
                CycleOutcome::InterruptEntryComplete {
                    interrupt: Interrupt::Timer,
                }
            )
        });
        let late = u64::from(fetched < REQUEST);
        assert_eq!(
            complete,
            Some(REQUEST + 4 + late),
            "HALT fetched in step {fetched}"
        );
    }
}

#[test]
fn an_early_request_wakes_the_cpu_at_once_beside_a_late_one() {
    // VBlank and the Timer arrive in the same M-cycle.
    for (enable, late) in [(5, 0), (1, 0), (4, 1)] {
        for first in [DI, EI] {
            let mut system = machine(&program(first, 1, HALT), enable, &[]);
            for _ in 1..=FIRST_VBLANK - 5 {
                let _ = expect_cycle(system.step_machine_cycle().unwrap());
            }
            timer_in_five(&mut system);
            for _ in 0..4 {
                let _ = expect_cycle(system.step_machine_cycle().unwrap());
                assert_eq!(flags(&system), 0);
            }
            // Steps from the one that raises both, as 0.
            for step in 0..=4 + late {
                let trace = expect_cycle(system.step_machine_cycle().unwrap());
                let context = format!("IE {enable:02X}, first {first:02X}, step {step}");
                if step == 0 {
                    assert_eq!(flags(&system), 5, "{context}");
                }
                if first == DI {
                    if step <= late {
                        let action = if step == late {
                            CycleAction::Read { addr: 0x103 }
                        } else {
                            CycleAction::Idle
                        };
                        assert_eq!(trace.record.action, action, "{context}");
                    }
                } else if step == 4 + late {
                    let interrupt = if enable == 4 {
                        Interrupt::Timer
                    } else {
                        Interrupt::VBlank
                    };
                    assert_eq!(
                        trace.outcome,
                        CycleOutcome::InterruptEntryComplete { interrupt },
                        "{context}"
                    );
                    assert_eq!(flags(&system), if enable == 4 { 1 } else { 4 }, "{context}");
                }
            }
        }
    }
}

/// Requests `first` from outside so that its entry completes in step
/// `entered`, arms the Timer or waits for VBlank to request in `second`, and
/// returns IF when the entry has completed and the second request is in.
fn flags_after(first: u8, by_timer: bool, second: u64, entered: u64) -> u8 {
    let mut system = machine(&program(EI, 1, NOP), first, &[]);
    let arm = FIRST_VBLANK - 20;
    for _ in 1..=arm {
        let _ = expect_cycle(system.step_machine_cycle().unwrap());
    }
    for step in arm + 1..=entered.max(second) {
        if by_timer && step == second - 4 {
            timer_in_five(&mut system);
        }
        if step == entered - 4 {
            system.memory.write(0xFF0F, first);
        }
        let trace = expect_cycle(system.step_machine_cycle().unwrap());
        assert_eq!(
            matches!(trace.outcome, CycleOutcome::InterruptEntryComplete { .. }),
            step == entered,
            "step {step}"
        );
    }
    flags(&system)
}

#[test]
fn acknowledging_also_clears_the_same_request_in_the_last_mcycle_of_entry() {
    for offset in -4..=3i64 {
        // Cleared up to the M-cycle that completes the entry; then kept.
        let kept = offset > 0;
        let entered = FIRST_VBLANK - 8;
        let second = entered.checked_add_signed(offset).unwrap();
        assert_eq!(
            flags_after(4, true, second, entered),
            if kept { 4 } else { 0 },
            "Timer, {offset} M-cycles after its entry completes"
        );
        let entered = FIRST_VBLANK.checked_add_signed(-offset).unwrap();
        assert_eq!(
            flags_after(1, false, FIRST_VBLANK, entered),
            if kept { 1 } else { 0 },
            "VBlank, {offset} M-cycles after its entry completes"
        );
    }
}

#[test]
fn acknowledging_keeps_every_other_request() {
    for offset in -3..=1i64 {
        let entered = FIRST_VBLANK - 8;
        let second = entered.checked_add_signed(offset).unwrap();
        // Joypad's entry, so that the Timer, enabled or not, is never chosen.
        assert_eq!(flags_after(16, true, second, entered), 4, "{offset}");
    }
}

#[test]
fn stat_requests_are_late_only_when_their_own_cause_is() {
    // One HALT woken by HBlank, the next by mode 2, and again the other way
    // round: STAT shares one bit, so what delayed the first must not stay.
    for causes in [[0x08, 0x20], [0x20, 0x08]] {
        // DI; then HALT; NOP; NOP, twice.
        let code = [DI, HALT, NOP, NOP, HALT, NOP, NOP];
        let mut system = machine(&code, 2, &[(0xFF41, causes[0])]);
        for (cause, after_halt) in causes.into_iter().zip([0x102, 0x105]) {
            system.memory.write(0xFF41, cause);
            system.memory.write(0xFF0F, 0);
            let (_, mut action) = run_to_request(&mut system, 2);
            if cause == 0x08 {
                assert_eq!(action, CycleAction::Idle, "{causes:02X?}: HBlank");
                action = expect_cycle(system.step_machine_cycle().unwrap())
                    .record
                    .action;
            }
            assert_eq!(
                action,
                CycleAction::Read { addr: after_halt },
                "{causes:02X?}: woken by {cause:02X}"
            );
        }
    }
}
