use super::super::{InstructionStep, System};
use super::divider_oracle::clocked_byte;
use crate::step_support::expect_cycle;
use crate::{
    cpu::{CycleAction, CycleOutcome},
    memory::{Cartridge, Interrupt},
};

fn machine(bytes: &[u8]) -> System {
    let mut rom = vec![0; 32768];
    rom[0x14D] = 0xE7;
    rom[0x100..0x100 + bytes.len()].copy_from_slice(bytes);
    System::new(Cartridge::from_bytes(&rom).unwrap())
}

fn ready(pc: u16, sp: u16) -> System {
    let mut s = machine(&[
        0x31,
        sp as u8,
        (sp / 256) as u8,
        0xFB,
        0,
        0xC3,
        pc as u8,
        (pc / 256) as u8,
    ]);
    for _ in 0..4 {
        s.step_instruction(100).unwrap();
    }
    assert_eq!(s.cpu_snapshot().pc, pc);
    assert_eq!(s.cpu.test_interrupt_status(), (false, true));
    s
}

// Original synthetic programs, not copied ROM code. With DIV reset, TAC=05
// overflows FF on cycle four and reloads/requests Timer IF on cycle five.
fn timer_boundary_machine(program: &[u8], ime: bool, enable: u8) -> System {
    let mut s = ready(0xC000, 0xFFFE);
    if !ime {
        s.memory.write(0xC000, 0xF3); // DI before timer setup.
        s.step_instruction(1).unwrap();
    }
    let start = s.cpu_snapshot().pc;
    for (offset, &byte) in program.iter().enumerate() {
        s.memory.write(start + offset as u16, byte);
    }
    s.memory.write(0xFF0F, 0);
    s.memory.write(0xFFFF, enable);
    s.memory.write(0xFF04, 0);
    s.memory.write(0xFF05, 0xFF);
    s.memory.write(0xFF06, 0x42);
    s.memory.write(0xFF07, 5);
    for _ in 0..4 {
        let _ = expect_cycle(s.step_machine_cycle().unwrap());
        assert_eq!(s.memory.read(0xFF0F), 0xE0);
    }
    assert_eq!(s.memory.read(0xFF05), 0);
    s
}

#[test]
fn timer_reload_during_fetch_starts_entry_without_executing_dec_bc() {
    // #70 proposed coarse contract: a request raised while the next fetch
    // cycle advances can replace that fetch. Gekkio's GB CTR rev199, LDH and
    // DEC detailed timings, associate interrupt checks with fetch_cycle;
    // pinned rapid_toggle independently expects no extra DEC before service.
    // Entry is still five M-cycles in our existing trace abstraction (the
    // discarded hardware opcode read is represented by the first idle).
    assert_timer_boundary_entry(false);
}

#[test]
fn timer_reload_during_already_requested_entry_preserves_trace_and_pause_budgets() {
    assert_timer_boundary_entry(true);
}

fn assert_timer_boundary_entry(already_requested: bool) {
    for pause in 0..=5 {
        let mut s = timer_boundary_machine(&[0, 0, 0, 0, 0x0B], true, 4);
        if already_requested {
            s.memory.request_interrupt(Interrupt::Timer);
        }
        let before = s.cpu_snapshot();
        let ticks = s.elapsed_ticks();
        let result = s.step_instruction(pause).unwrap();
        assert_eq!(s.elapsed_ticks(), ticks + pause * 4);
        assert_eq!(s.cpu_snapshot().bc, before.bc, "pause {pause}: extra DEC");
        if pause < 5 {
            assert!(
                matches!(result, InstructionStep::BudgetExhausted { mcycles, ticks }
                if mcycles == pause && ticks == pause * 4)
            );
        } else {
            assert!(matches!(
                result,
                InstructionStep::InterruptEntered {
                    vector: 0x50,
                    mcycles: 5,
                    ticks: 20
                }
            ));
        }
        let paused = s.cpu_snapshot();
        let flags = s.memory.read(0xFF0F);
        s.step_instruction(0).unwrap();
        assert_eq!(s.cpu_snapshot(), paused);
        assert_eq!(s.memory.read(0xFF0F), flags);
        assert_eq!(s.elapsed_ticks(), ticks + pause * 4);
        for phase in pause..5 {
            let trace = expect_cycle(s.step_machine_cycle().unwrap());
            let action = match phase {
                2 => CycleAction::Write {
                    addr: 0xFFFD,
                    value: (before.pc >> 8) as u8,
                },
                3 => CycleAction::Write {
                    addr: 0xFFFC,
                    value: before.pc as u8,
                },
                _ => CycleAction::Idle,
            };
            assert_eq!(trace.record.action, action, "entry phase {phase}");
            assert_eq!(trace.record.read_value, None);
            assert_eq!(
                (trace.record.tick_before, trace.record.tick_after),
                (ticks + phase * 4, ticks + (phase + 1) * 4)
            );
            assert_eq!(
                trace.outcome,
                match phase {
                    3 => CycleOutcome::InterruptSelected {
                        interrupt: Interrupt::Timer
                    },
                    4 => CycleOutcome::InterruptEntryComplete {
                        interrupt: Interrupt::Timer,
                    },
                    _ => CycleOutcome::InProgress,
                }
            );
            // #129: IF may drop the bit at selection or at completion.
            if phase != 3 {
                assert_eq!(s.memory.read(0xFF0F), if phase < 3 { 0xE4 } else { 0xE0 });
            }
        }
        let mut expected = before;
        expected.pc = 0x50;
        expected.sp = 0xFFFC;
        assert_eq!(s.cpu_snapshot(), expected);
        assert_eq!(s.elapsed_ticks(), ticks + 20);
        // DIV continues through entry: reload at 20, next falling edge at 32.
        assert_eq!(s.memory.read(0xFF05), 0x43);
        assert_eq!(s.memory.read(0xFFFC), before.pc as u8);
        assert_eq!(s.memory.read(0xFFFD), (before.pc >> 8) as u8);
        assert_eq!(s.cpu.test_interrupt_status(), (false, false));
    }
}

#[test]
fn timer_reload_during_fetch_respects_ime_and_ie_masks() {
    for (ime, enable) in [(false, 4), (true, 0), (false, 0)] {
        let mut s = timer_boundary_machine(&[0, 0, 0, 0, 0x0B], ime, enable);
        let mut expected = s.cpu_snapshot();
        let ticks = s.elapsed_ticks();
        let fetch = expect_cycle(s.step_machine_cycle().unwrap());
        assert_eq!(fetch.record.action, CycleAction::Read { addr: expected.pc });
        assert_eq!(fetch.record.read_value, Some(0x0B));
        assert_eq!(fetch.outcome, CycleOutcome::InProgress);
        assert_eq!(s.memory.read(0xFF05), 0x42);
        assert_eq!(s.memory.read(0xFF0F), 0xE4);
        let finish = expect_cycle(s.step_machine_cycle().unwrap());
        assert_eq!(finish.record.action, CycleAction::Idle);
        assert_eq!(finish.outcome, CycleOutcome::InstructionComplete);
        expected.pc += 1;
        expected.bc -= 1;
        assert_eq!(s.cpu_snapshot(), expected);
        assert_eq!(s.elapsed_ticks(), ticks + 8);
        assert_eq!(s.memory.read(0xFF0F), 0xE4);
        assert_eq!(s.cpu.test_interrupt_status(), (false, ime));
    }
}

#[test]
fn timer_reload_during_operand_cb_or_internal_cycle_finishes_current_instruction() {
    for (program, action, value, bc, af) in [
        (
            &[0, 0, 0, 0x06, 0xA5][..],
            CycleAction::Read { addr: 0xC004 },
            Some(0xA5),
            0xA513,
            0x01B0,
        ),
        (
            &[0, 0, 0, 0xCB, 0x00][..],
            CycleAction::Read { addr: 0xC004 },
            Some(0),
            0x0013,
            0x0180,
        ),
        (
            &[0, 0, 0, 0x0B][..],
            CycleAction::Idle,
            None,
            0x0012,
            0x01B0,
        ),
    ] {
        let mut s = timer_boundary_machine(program, true, 4);
        let mut expected = s.cpu_snapshot();
        let ticks = s.elapsed_ticks();
        let trace = expect_cycle(s.step_machine_cycle().unwrap());
        assert_eq!(trace.record.action, action);
        assert_eq!(trace.record.read_value, value);
        assert_eq!(trace.outcome, CycleOutcome::InstructionComplete);
        assert_eq!((s.memory.read(0xFF05), s.memory.read(0xFF0F)), (0x42, 0xE4));
        expected.pc = if value.is_some() { 0xC005 } else { 0xC004 };
        expected.bc = bc;
        expected.af = af;
        assert_eq!(s.cpu_snapshot(), expected);
        assert_eq!(s.elapsed_ticks(), ticks + 4);
        assert!(matches!(
            s.step_instruction(5).unwrap(),
            InstructionStep::InterruptEntered {
                vector: 0x50,
                mcycles: 5,
                ticks: 20
            }
        ));
        expected.pc = 0x50;
        expected.sp = 0xFFFC;
        assert_eq!(s.cpu_snapshot(), expected);
        assert_eq!(s.memory.read(0xFFFC), if value.is_some() { 5 } else { 4 });
        assert_eq!(s.memory.read(0xFFFD), 0xC0);
        assert_eq!(s.memory.read(0xFF0F), 0xE0);
        assert_eq!(s.elapsed_ticks(), ticks + 24);
    }
}

// Independent model of externally observable writes, including IF read masks.
fn write_expected(memory: &mut [u8], addr: u16, value: u8) {
    match addr {
        0xC000..=0xDFFF => {
            memory[usize::from(addr)] = value;
            if addr <= 0xDDFF {
                memory[usize::from(addr + 0x2000)] = value;
            }
        }
        0xE000..=0xFDFF => {
            memory[usize::from(addr)] = value;
            memory[usize::from(addr - 0x2000)] = value;
        }
        0xFF0F => memory[usize::from(addr)] = value % 32 + 224,
        // #103 A1: NR10, with the APU on (post-boot), stores the value and
        // reads bit 7 as 1.
        0xFF10 => memory[usize::from(addr)] = value | 0x80,
        0x8000..=0x9FFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF => {
            memory[usize::from(addr)] = value;
        }
        _ => {}
    }
}

fn selected_source(mask: u8) -> Option<Interrupt> {
    [
        (1, Interrupt::VBlank),
        (2, Interrupt::LCDStat),
        (4, Interrupt::Timer),
        (8, Interrupt::Serial),
        (16, Interrupt::Joypad),
    ]
    .into_iter()
    .find(|(bit, _)| mask & bit != 0)
    .map(|(_, source)| source)
}

fn expected_entry(original: &[u8], pc: u16, sp: u16, phase: u64) -> (Vec<u8>, Option<Interrupt>) {
    let mut after_high = original.to_vec();
    write_expected(&mut after_high, sp.wrapping_sub(1), (pc / 256) as u8);
    let eligible = after_high[0xFFFF] & after_high[0xFF0F] & 31;
    let selected = selected_source(eligible);
    if phase < 3 {
        return (original.to_vec(), selected);
    }
    if phase >= 4 {
        write_expected(&mut after_high, sp.wrapping_sub(2), pc as u8);
        if eligible != 0 {
            let bit = (0..5).find(|i| eligible & (1 << i) != 0).unwrap();
            after_high[0xFF0F] &= !(1 << bit);
        }
    }
    (after_high, selected)
}

#[test]
fn interrupt_entry_exact_traces_budgets_and_full_memory_effects() {
    for mask in [1, 2, 4, 8, 16] {
        for sp in [
            0u16, 1, 0x8001, 0xC002, 0xE002, 0xFF10, 0xFF11, 0xFF81, 0xFFFE, 0xFFFF,
        ] {
            for budget in [0, 1, 2, 3, 4, 5, 100] {
                let pc = 0xA53C;
                let mut s = ready(pc, sp);
                s.memory.write(0xFF0F, 31);
                s.memory.write(0xFFFF, mask);
                let original: Vec<_> = (0u16..=65535).map(|a| s.memory.read(a)).collect();
                let (_, selected) = expected_entry(&original, pc, sp, 5);
                let vector = selected.map_or(0, |i| i.vector_address());
                let before = s.cpu_snapshot();
                let start = s.elapsed_ticks();
                let result = s.step_instruction(budget).unwrap();
                let completed = budget.min(5);
                if budget < 5 {
                    assert!(
                        matches!(result, InstructionStep::BudgetExhausted { mcycles, ticks } if mcycles == budget && ticks == budget * 4)
                    );
                } else {
                    assert!(match result {
                        InstructionStep::InterruptEntered {
                            vector: v,
                            mcycles: 5,
                            ticks: 20,
                        } => selected.is_some() && v == vector,
                        InstructionStep::InterruptEntryCancelled {
                            mcycles: 5,
                            ticks: 20,
                        } => selected.is_none(),
                        _ => false,
                    });
                }
                for phase in completed..=5 {
                    let (expected_memory, _) = expected_entry(&original, pc, sp, phase);
                    // #129: between selection and completion, IF may or may
                    // not have dropped the selected bit yet.
                    let read = |s: &System, addr| {
                        let value = s.memory.read(addr);
                        match selected {
                            Some(interrupt) if phase == 4 && addr == 0xFF0F => {
                                value & !(1 << ((interrupt.vector_address() - 0x40) / 8))
                            }
                            _ => value,
                        }
                    };
                    for addr in 0u16..=65535 {
                        assert_eq!(
                            read(&s, addr),
                            clocked_byte(
                                expected_memory[usize::from(addr)],
                                addr,
                                s.elapsed_ticks()
                            ),
                            "SP {sp:04X} budget {budget} phase {phase} address {addr:04X}"
                        );
                    }
                    let mut expected = before;
                    if phase >= 3 {
                        expected.sp = sp.wrapping_sub(if phase == 3 { 1 } else { 2 });
                    }
                    if phase == 5 {
                        expected.pc = vector;
                    }
                    assert_eq!(s.cpu_snapshot(), expected);
                    assert_eq!(s.elapsed_ticks(), start + phase * 4);
                    assert_eq!(s.cpu.test_interrupt_status(), (false, phase == 0));
                    s.step_instruction(0).unwrap();
                    assert_eq!(s.cpu_snapshot(), expected);
                    assert_eq!(s.elapsed_ticks(), start + phase * 4);
                    assert_eq!(read(&s, 0xFF0F), expected_memory[0xFF0F]);
                    if phase == 5 {
                        break;
                    }
                    let trace = s.step_machine_cycle().map(expect_cycle).unwrap();
                    let action = match phase {
                        2 => CycleAction::Write {
                            addr: sp.wrapping_sub(1),
                            value: (pc / 256) as u8,
                        },
                        3 => CycleAction::Write {
                            addr: sp.wrapping_sub(2),
                            value: pc as u8,
                        },
                        _ => CycleAction::Idle,
                    };
                    assert_eq!(trace.record.action, action);
                    assert_eq!(trace.record.read_value, None);
                    assert_eq!(
                        (trace.record.tick_before, trace.record.tick_after),
                        (start + phase * 4, start + (phase + 1) * 4)
                    );
                    assert_eq!(
                        trace.outcome,
                        if phase == 4 {
                            if let Some(interrupt) = selected {
                                CycleOutcome::InterruptEntryComplete { interrupt }
                            } else {
                                CycleOutcome::InterruptEntryCancelled
                            }
                        } else if phase == 3 {
                            match selected {
                                Some(interrupt) => CycleOutcome::InterruptSelected { interrupt },
                                None => CycleOutcome::InterruptSelectionCancelled,
                            }
                        } else {
                            CycleOutcome::InProgress
                        }
                    );
                }
                let trace = s.step_machine_cycle().map(expect_cycle).unwrap();
                assert_eq!(trace.record.action, CycleAction::Read { addr: vector });
                assert_eq!(trace.outcome, CycleOutcome::InstructionComplete);
                assert_eq!(s.cpu_snapshot().pc, vector + 1);
            }
        }
    }
}

#[test]
fn interrupt_entry_resume_counts_and_acknowledgment_happen_once() {
    for pause in 1..5 {
        let mut s = ready(0x1234, 0xFFFE);
        s.memory.write(0xFF0F, 4);
        s.memory.write(0xFFFF, 31);
        s.step_instruction(pause).unwrap();
        if pause < 4 {
            assert_eq!(s.memory.read(0xFF0F), 0xE4);
        }
        s.memory.request_interrupt(Interrupt::Timer);
        s.memory.request_interrupt(Interrupt::VBlank);
        let vector = if pause < 4 { 0x40 } else { 0x50 };
        assert!(
            matches!(s.step_instruction(100).unwrap(), InstructionStep::InterruptEntered { vector: v, mcycles, ticks } if v == vector && mcycles == 5 - pause && ticks == (5 - pause) * 4)
        );
        // #129: completing the entry also clears the Timer's second request.
        assert_eq!(s.memory.read(0xFF0F), if pause < 4 { 0xE4 } else { 0xE1 });
        assert_eq!(s.cpu.test_interrupt_status(), (false, false));
    }
}

#[test]
fn system_interrupt_priority_uses_only_enabled_requested_low_bits() {
    for flags in 0u8..32 {
        for enable in 0u8..32 {
            let mut s = ready(0x1234, 0xFFFE);
            s.memory.write(0xFF0F, flags);
            s.memory.write(0xFFFF, enable | 0xE0);
            let pending = flags & enable;
            if pending == 0 {
                assert!(matches!(
                    s.step_instruction(1).unwrap(),
                    InstructionStep::Complete {
                        mcycles: 1,
                        ticks: 4
                    }
                ));
                assert_eq!(s.cpu_snapshot().pc, 0x1235);
                assert_eq!(s.memory.read(0xFF0F), flags + 224);
            } else {
                let bit = (0..5).find(|i| pending & (1 << i) != 0).unwrap();
                assert!(
                    matches!(s.step_instruction(100).unwrap(), InstructionStep::InterruptEntered { vector, mcycles: 5, ticks: 20 } if vector == 0x40 + bit * 8)
                );
                assert_eq!(s.memory.read(0xFF0F), (flags - (1 << bit)) + 224);
            }
            assert_eq!(s.memory.read(0xFFFF), enable | 0xE0);
        }
    }
}

#[test]
fn pending_interrupts_wait_for_ei_follower_and_instruction_completion() {
    for follower in [
        &[0x3E, 0x42][..],
        &[0xCB, 0x00][..],
        &[0xCB, 0x46][..],
        &[0xCB, 0x06][..],
        &[0xFB][..],
    ] {
        let mut bytes = vec![0x21, 0, 0xC0, 0xFB];
        bytes.extend_from_slice(follower);
        let mut s = machine(&bytes);
        s.step_instruction(3).unwrap();
        s.memory.write(0xFF0F, 4);
        s.memory.write(0xFFFF, 4);
        s.step_instruction(1).unwrap(); // EI
        let cycles = match follower {
            [0xCB, 0x46] => 3,
            [0xCB, 0x06] => 4,
            [0xFB] => 1,
            _ => 2,
        };
        for phase in 0..cycles {
            let trace = s.step_machine_cycle().map(expect_cycle).unwrap();
            assert_eq!(
                trace.outcome,
                if phase + 1 == cycles {
                    CycleOutcome::InstructionComplete
                } else {
                    CycleOutcome::InProgress
                }
            );
            assert_eq!(s.memory.read(0xFF0F), 0xE4);
        }
        let return_pc = s.cpu_snapshot().pc;
        assert!(matches!(
            s.step_instruction(5).unwrap(),
            InstructionStep::InterruptEntered { vector: 0x50, .. }
        ));
        assert_eq!(s.memory.read(0xFFFC), return_pc as u8);
        assert_eq!(s.memory.read(0xFFFD), (return_pc / 256) as u8);
    }
    let mut s = machine(&[0xFB, 0xF3, 0]);
    s.memory.write(0xFF0F, 31);
    s.memory.write(0xFFFF, 31);
    for _ in 0..3 {
        assert!(matches!(
            s.step_instruction(1).unwrap(),
            InstructionStep::Complete { .. }
        ));
    }
    assert_eq!(s.memory.read(0xFF0F), 0xFF);
}

#[test]
fn interrupts_do_not_end_a_lock_up_and_zero_budget_changes_nothing() {
    let mut s = machine(&[0xD3]);
    assert!(matches!(
        s.step_instruction(1).unwrap(),
        InstructionStep::BudgetExhausted {
            mcycles: 1,
            ticks: 4
        }
    ));
    s.memory.write(0xFF0F, 31);
    s.memory.write(0xFFFF, 31);
    let before = s.cpu_snapshot();
    for n in 1..=2 {
        s.step_instruction(0).unwrap();
        s.step_machine_cycle().map(expect_cycle).unwrap();
        assert!(s.cpu_fault().is_some());
        assert_eq!(s.cpu_snapshot(), before);
        assert_eq!(s.elapsed_ticks(), 4 + n * 4);
        assert_eq!(s.memory.read(0xFF0F), 0xFF);
    }
}

#[test]
fn requests_arriving_mid_instruction_wait_even_when_ime_is_already_enabled() {
    for follower in [&[0x3E, 0x42][..], &[0xCB, 0x46][..], &[0xCB, 0x06][..]] {
        let mut bytes = vec![0x21, 0, 0xC0, 0xFB, 0];
        bytes.extend_from_slice(follower);
        let cycles = if follower == [0xCB, 0x06] {
            4
        } else if follower == [0xCB, 0x46] {
            3
        } else {
            2
        };
        for pause in 1..cycles {
            let mut s = machine(&bytes);
            for _ in 0..3 {
                s.step_instruction(100).unwrap();
            }
            assert_eq!(s.cpu.test_interrupt_status(), (false, true));
            s.step_instruction(pause).unwrap();
            s.memory.write(0xFF0F, 4);
            s.memory.write(0xFFFF, 4);
            assert!(
                matches!(s.step_instruction(100).unwrap(), InstructionStep::Complete { mcycles, .. } if mcycles == cycles - pause)
            );
            assert_eq!(s.memory.read(0xFF0F), 0xE4);
            assert!(matches!(
                s.step_instruction(100).unwrap(),
                InstructionStep::InterruptEntered {
                    vector: 0x50,
                    mcycles: 5,
                    ticks: 20
                }
            ));
        }
    }
}

#[test]
fn ie_push_hardware_cases_preserve_five_cycles_and_distinct_cancellation() {
    for (pc, sp, flags, enable, vector, final_if, final_ie) in [
        (0x0200u16, 0u16, 4, 4, 0u16, 4, 2),
        (0x0235, 1, 8, 8, 0x58, 0, 0x35),
        (0x0200, 0, 3, 3, 0x48, 1, 2),
    ] {
        for pause in 0..=5 {
            let mut s = ready(pc, sp);
            s.memory.write(0xFF0F, flags);
            s.memory.write(0xFFFF, enable);
            let start = s.elapsed_ticks();
            let first = s.step_instruction(pause).unwrap();
            if pause < 4 {
                assert_eq!(s.memory.read(0xFF0F), flags + 224);
            }
            let result = if pause < 5 {
                assert!(
                    matches!(first, InstructionStep::BudgetExhausted { mcycles, ticks } if mcycles == pause && ticks == pause * 4)
                );
                s.step_instruction(100).unwrap()
            } else {
                first
            };
            let count = if pause < 5 { 5 - pause } else { 5 };
            if vector == 0 {
                assert!(
                    matches!(result, InstructionStep::InterruptEntryCancelled { mcycles, ticks } if mcycles == count && ticks == count * 4)
                );
            } else {
                assert!(
                    matches!(result, InstructionStep::InterruptEntered { vector: v, mcycles, ticks } if v == vector && mcycles == count && ticks == count * 4)
                );
            }
            assert_eq!(s.elapsed_ticks() - start, 20);
            assert_eq!(s.cpu_snapshot().pc, vector);
            assert_eq!(s.cpu_snapshot().sp, sp.wrapping_sub(2));
            assert_eq!(s.memory.read(0xFF0F), final_if + 224);
            assert_eq!(s.memory.read(0xFFFF), final_ie);
            assert_eq!(s.memory.read(0xFFFE), if sp == 0 { pc as u8 } else { 0 });
            assert_eq!(s.cpu.test_interrupt_status(), (false, false));
            // Mooneye round 2: cancellation does not re-enable IME.
            s.memory.write(0xFF0F, 16);
            s.memory.write(0xFFFF, 16);
            assert!(matches!(
                s.step_instruction(1).unwrap(),
                InstructionStep::Complete {
                    mcycles: 1,
                    ticks: 4
                }
            ));
            assert_eq!(s.memory.read(0xFF0F), 0xF0);
            assert_eq!(s.cpu_snapshot().pc, vector + 1);
        }
    }
}

#[test]
fn ie_latch_boundary_and_if_selection_boundary_are_independent() {
    for pause in 1..5 {
        let mut s = ready(0x1234, 0xFFFE);
        s.memory.write(0xFF0F, 4);
        s.memory.write(0xFFFF, 4);
        s.step_instruction(pause).unwrap();
        s.memory.write(0xFFFF, 0);
        let result = s.step_instruction(100).unwrap();
        if pause < 3 {
            assert!(matches!(
                result,
                InstructionStep::InterruptEntryCancelled { .. }
            ));
            assert_eq!(s.cpu_snapshot().pc, 0);
            assert_eq!(s.memory.read(0xFF0F), 0xE4);
        } else {
            assert!(matches!(
                result,
                InstructionStep::InterruptEntered { vector: 0x50, .. }
            ));
            assert_eq!(s.memory.read(0xFF0F), 0xE0);
        }
        // IF is sampled later than IE: clear it before selection to cancel.
        let mut s = ready(0x1234, 0xFFFE);
        s.memory.write(0xFF0F, 4);
        s.memory.write(0xFFFF, 4);
        s.step_instruction(pause).unwrap();
        s.memory.write(0xFF0F, 0);
        let result = s.step_instruction(100).unwrap();
        assert_eq!(
            matches!(result, InstructionStep::InterruptEntryCancelled { .. }),
            pause < 4
        );
    }
}
