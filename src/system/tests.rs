use crate::outcome_support::instruction_complete;
use crate::response_support::expect_execute;
use crate::step_support::expect_cycle;

mod audio;
mod audio_pulse;
mod cb_integration;
mod clock;
mod di_ei;
mod divider;
mod divider_oracle;
mod halt;
mod joypad;
mod lcd_registers;
mod oam_dma;
mod oam_dma_conflicts;
mod ppu_access;
mod ppu_interrupts;
mod ppu_memory;
mod ppu_timing;
mod rendering;
mod reti;
mod stop;
mod timer_registers;

use divider_oracle::clocked_byte;

use super::System;
use crate::{cpu::CpuSnapshot, memory::Cartridge};

#[test]
fn restarts_write_only_the_return_word_across_bus_boundaries_and_pauses() {
    for (byte, vector) in [
        (0xC7, 0u16),
        (0xCF, 8),
        (0xD7, 0x10),
        (0xDF, 0x18),
        (0xE7, 0x20),
        (0xEF, 0x28),
        (0xF7, 0x30),
        (0xFF, 0x38),
    ] {
        for sp in [0u16, 1, 0x8000, 0xC002, 0xE002, 0xFF80, 0xFFFE, 0xFFFF] {
            for budget in 0u64..=4 {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                rom[0x0100..0x0105].copy_from_slice(&[
                    0x31,
                    sp as u8,
                    (sp / 256) as u8,
                    byte,
                    0xD3,
                ]);
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                system.step_instruction(100).unwrap();
                let mut expected = system.cpu_snapshot();
                let mut memory: Vec<_> = (0u16..=65535)
                    .map(|addr| system.memory.read(addr))
                    .collect();
                system.step_instruction(budget).unwrap();
                for (phase, addr, value) in
                    [(3u64, sp.wrapping_sub(1), 1u8), (4, sp.wrapping_sub(2), 4)]
                {
                    if budget < phase {
                        continue;
                    }
                    if matches!(addr, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                    {
                        memory[usize::from(addr)] = value;
                        if (0xC000..=0xDDFF).contains(&addr) {
                            memory[usize::from(addr + 0x2000)] = value;
                        }
                        if (0xE000..=0xFDFF).contains(&addr) {
                            memory[usize::from(addr - 0x2000)] = value;
                        }
                    }
                }
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(memory[usize::from(addr)], addr, system.elapsed_ticks())
                    );
                }
                expected.pc = match budget {
                    0 => 0x0103,
                    1..=3 => 0x0104,
                    _ => vector,
                };
                expected.sp = match budget {
                    0..=2 => sp,
                    3 => sp.wrapping_sub(1),
                    _ => sp.wrapping_sub(2),
                };
                assert_eq!(system.cpu_snapshot(), expected);
                assert_eq!(system.elapsed_ticks(), 12 + budget * 4);
                if budget < 4 {
                    system.step_instruction(100).unwrap();
                }
                expected.pc = vector;
                expected.sp = sp.wrapping_sub(2);
                assert_eq!(system.cpu_snapshot(), expected);
                assert_eq!(system.elapsed_ticks(), 28);
            }
        }
    }
}

#[test]
fn conditional_returns_preserve_all_memory_and_obey_stack_bus_boundaries() {
    for byte in [0xC0, 0xC8, 0xD0, 0xD8] {
        for equal in [false, true] {
            let taken = match byte {
                0xC0 | 0xD8 => !equal,
                _ => equal,
            };
            let cycles = if taken { 5u64 } else { 2 };
            for sp in [
                0u16, 0x7FFF, 0x8000, 0xC000, 0xE000, 0xFF7F, 0xFF80, 0xFFFE, 0xFFFF,
            ] {
                for budget in 0u64..=5 {
                    let mut rom = vec![0; 32768];
                    rom[0x014D] = 0xE7;
                    rom[0x0100..0x0109].copy_from_slice(&[
                        0x31,
                        sp as u8,
                        (sp / 256) as u8,
                        0x3E,
                        u8::from(equal),
                        0xFE,
                        1,
                        byte,
                        0xD3,
                    ]);
                    let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                    for _ in 0..3 {
                        system.step_instruction(100).unwrap();
                    }
                    system.memory.write(sp, 0x34);
                    system.memory.write(sp.wrapping_add(1), 0x12);
                    let target = u16::from(system.memory.read(sp))
                        | (u16::from(system.memory.read(sp.wrapping_add(1))) << 8);
                    let memory_before: Vec<_> = (0u16..=65535)
                        .map(|addr| system.memory.read(addr))
                        .collect();
                    let mut expected = system.cpu_snapshot();
                    system.step_instruction(budget).unwrap();
                    for addr in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(addr),
                            clocked_byte(
                                memory_before[usize::from(addr)],
                                addr,
                                system.elapsed_ticks()
                            )
                        );
                    }
                    if budget < cycles {
                        system.step_instruction(100).unwrap();
                    }
                    expected.pc = if taken { target } else { 0x0108 };
                    if taken {
                        expected.sp = sp.wrapping_add(2);
                    }
                    assert_eq!(system.cpu_snapshot(), expected);
                    assert_eq!(system.elapsed_ticks(), 28 + cycles * 4);
                    for addr in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(addr),
                            clocked_byte(
                                memory_before[usize::from(addr)],
                                addr,
                                system.elapsed_ticks()
                            )
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn call_writes_only_return_bytes_at_the_correct_pause_and_ret_preserves_memory() {
    for byte in [0xCD, 0xC4, 0xCC, 0xD4, 0xDC] {
        for equal in [false, true] {
            let taken = match byte {
                0xCD => true,
                0xC4 | 0xDC => !equal,
                _ => equal,
            };
            let cycles = if taken { 6u64 } else { 3 };
            for sp in [0u16, 1, 0x8000, 0xC002, 0xE002, 0xFF80, 0xFFFE, 0xFFFF] {
                for budget in 0u64..=6 {
                    let mut rom = vec![0; 32768];
                    rom[0x014D] = 0xE7;
                    rom[0x0100..0x010B].copy_from_slice(&[
                        0x31,
                        sp as u8,
                        (sp / 256) as u8,
                        0x3E,
                        u8::from(equal),
                        0xFE,
                        1,
                        byte,
                        0,
                        2,
                        0xD3,
                    ]);
                    rom[0x0200] = 0xC9;
                    let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                    for _ in 0..3 {
                        system.step_instruction(100).unwrap();
                    }
                    let initial = system.cpu_snapshot();
                    let mut expected_memory: Vec<_> = (0u16..=65535)
                        .map(|addr| system.memory.read(addr))
                        .collect();
                    system.step_instruction(budget).unwrap();
                    for (phase, addr, value) in [
                        (5u64, sp.wrapping_sub(1), 1u8),
                        (6, sp.wrapping_sub(2), 0x0A),
                    ] {
                        if !taken || budget < phase {
                            continue;
                        }
                        if matches!(addr, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                        {
                            expected_memory[usize::from(addr)] = value;
                            if (0xC000..=0xDDFF).contains(&addr) {
                                expected_memory[usize::from(addr + 0x2000)] = value;
                            }
                            if (0xE000..=0xFDFF).contains(&addr) {
                                expected_memory[usize::from(addr - 0x2000)] = value;
                            }
                        }
                    }
                    for addr in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(addr),
                            clocked_byte(
                                expected_memory[usize::from(addr)],
                                addr,
                                system.elapsed_ticks()
                            ),
                            "CALL {byte:02X}, equal {equal}, SP {sp:04X}, budget {budget}, memory {addr:04X}"
                        );
                    }
                    if budget < cycles {
                        system.step_instruction(100).unwrap();
                    }
                    let mut expected = initial;
                    expected.pc = if taken { 0x0200 } else { 0x010A };
                    if taken {
                        expected.sp = sp.wrapping_sub(2);
                    }
                    assert_eq!(system.cpu_snapshot(), expected);
                    assert_eq!(system.elapsed_ticks(), 28 + cycles * 4);
                    if taken {
                        let low_addr = sp.wrapping_sub(2);
                        let word = u16::from(system.memory.read(low_addr))
                            | (u16::from(system.memory.read(low_addr.wrapping_add(1))) << 8);
                        let memory_before: Vec<_> = (0u16..=65535)
                            .map(|addr| system.memory.read(addr))
                            .collect();
                        assert!(matches!(
                            system.step_instruction(100).unwrap(),
                            super::InstructionStep::Complete {
                                mcycles: 4,
                                ticks: 16
                            }
                        ));
                        expected.pc = word;
                        expected.sp = sp;
                        assert_eq!(system.cpu_snapshot(), expected);
                        for addr in 0u16..=65535 {
                            assert_eq!(
                                system.memory.read(addr),
                                clocked_byte(
                                    memory_before[usize::from(addr)],
                                    addr,
                                    system.elapsed_ticks()
                                )
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn ret_without_a_prior_call_reads_ordinary_bus_data_and_never_writes() {
    for sp in [
        0u16, 0x7FFF, 0x8000, 0xC000, 0xE000, 0xFF7F, 0xFF80, 0xFFFE, 0xFFFF,
    ] {
        let mut rom = vec![0; 32768];
        rom[0x014D] = 0xE7;
        rom[0x0100..0x0105].copy_from_slice(&[0x31, sp as u8, (sp / 256) as u8, 0xC9, 0xD3]);
        let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
        system.step_instruction(100).unwrap();
        system.memory.write(sp, 0x34);
        system.memory.write(sp.wrapping_add(1), 0x12);
        let word = u16::from(system.memory.read(sp))
            | (u16::from(system.memory.read(sp.wrapping_add(1))) << 8);
        let memory_before: Vec<_> = (0u16..=65535)
            .map(|addr| system.memory.read(addr))
            .collect();
        let mut expected = system.cpu_snapshot();
        assert!(matches!(
            system.step_instruction(100).unwrap(),
            super::InstructionStep::Complete {
                mcycles: 4,
                ticks: 16
            }
        ));
        expected.sp = sp.wrapping_add(2);
        expected.pc = word;
        assert_eq!(system.cpu_snapshot(), expected);
        assert_eq!(system.elapsed_ticks(), 28);
        for addr in 0u16..=65535 {
            assert_eq!(
                system.memory.read(addr),
                clocked_byte(
                    memory_before[usize::from(addr)],
                    addr,
                    system.elapsed_ticks()
                )
            );
        }
    }
}

#[test]
fn stack_cycles_obey_bus_mapping_and_preserve_other_memory_at_every_pause() {
    for (pair, push, pop) in [
        (0, 0xC5, 0xC1),
        (1, 0xD5, 0xD1),
        (2, 0xE5, 0xE1),
        (3, 0xF5, 0xF1),
    ] {
        for sp in [0u16, 1, 0x8000, 0xC002, 0xE002, 0xFF80, 0xFFFE, 0xFFFF] {
            for budget in 0u64..=4 {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                rom[0x0100..0x0106].copy_from_slice(&[
                    0x31,
                    sp as u8,
                    (sp / 256) as u8,
                    push,
                    pop,
                    0xD3,
                ]);
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                system.step_instruction(3).unwrap();
                let initial = system.cpu_snapshot();
                let value = match pair {
                    0 => initial.bc,
                    1 => initial.de,
                    2 => initial.hl,
                    _ => initial.af,
                };
                let before: Vec<_> = (0u16..=65535)
                    .map(|addr| system.memory.read(addr))
                    .collect();
                system.step_instruction(budget).unwrap();
                let mut expected_memory = before.clone();
                let writes = [
                    (sp.wrapping_sub(1), (value / 256) as u8),
                    (sp.wrapping_sub(2), value as u8),
                ];
                for (index, (addr, byte)) in writes.into_iter().enumerate() {
                    if budget < 3 + index as u64 {
                        continue;
                    }
                    if matches!(addr, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                    {
                        expected_memory[usize::from(addr)] = byte;
                        if (0xC000..=0xDDFF).contains(&addr) {
                            expected_memory[usize::from(addr + 0x2000)] = byte;
                        }
                        if (0xE000..=0xFDFF).contains(&addr) {
                            expected_memory[usize::from(addr - 0x2000)] = byte;
                        }
                    }
                }
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(
                            expected_memory[usize::from(addr)],
                            addr,
                            system.elapsed_ticks()
                        ),
                        "pair {pair}, SP {sp:04X}, budget {budget}, addr {addr:04X}"
                    );
                }
                if budget < 4 {
                    system.step_instruction(100).unwrap();
                }
                let stack = sp.wrapping_sub(2);
                let word = u16::from(system.memory.read(stack))
                    | (u16::from(system.memory.read(stack.wrapping_add(1))) << 8);
                let memory_before_pop: Vec<_> = (0u16..=65535)
                    .map(|addr| system.memory.read(addr))
                    .collect();
                assert!(matches!(
                    system.step_instruction(100).unwrap(),
                    super::InstructionStep::Complete {
                        mcycles: 3,
                        ticks: 12
                    }
                ));
                let mut expected = initial;
                expected.pc = 0x0105;
                match pair {
                    0 => expected.bc = word,
                    1 => expected.de = word,
                    2 => expected.hl = word,
                    _ => expected.af = word & 0xFFF0,
                }
                assert_eq!(system.cpu_snapshot(), expected);
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(
                            memory_before_pop[usize::from(addr)],
                            addr,
                            system.elapsed_ticks()
                        )
                    );
                }
            }
        }
    }
}

fn hl_access_machine(address: u16, tail: &[u8]) -> System {
    let mut rom = vec![0; 32_768];
    rom[0x014D] = 0xE7;
    rom[0x0100..0x0105].copy_from_slice(&[0x21, address as u8, (address >> 8) as u8, 0x3E, 0x42]);
    rom[0x0105..0x0105 + tail.len()].copy_from_slice(tail);
    let mut system = System::new(Cartridge::from_bytes(&rom).expect("synthetic ROM"));
    system.step_instruction(3).expect("set HL");
    system.step_instruction(2).expect("set A");
    system
}

#[test]
fn high_ram_store_budgets_delay_writes_until_the_write_cycle() {
    use super::InstructionStep;
    for address in [0xFF80u16, 0xFFFE] {
        for prefix in 0u64..=3 {
            let mut system = hl_access_machine(address, &[0x36, 0x5A, 0x7E, 0xD3]);
            system.memory.write(address, 0x27);
            let outcome = system.step_instruction(prefix).unwrap();
            if prefix == 3 {
                assert!(matches!(
                    outcome,
                    InstructionStep::Complete {
                        mcycles: 3,
                        ticks: 12
                    }
                ));
            } else {
                assert!(
                    matches!(outcome, InstructionStep::BudgetExhausted { mcycles, ticks } if mcycles == prefix && ticks == prefix * 4)
                );
            }
            assert_eq!(
                system.memory.read(address),
                if prefix == 3 { 0x5A } else { 0x27 }
            );
            let snapshot = system.cpu_snapshot();
            let tick = system.elapsed_ticks();
            assert!(matches!(
                system.step_instruction(0).unwrap(),
                InstructionStep::BudgetExhausted {
                    mcycles: 0,
                    ticks: 0
                }
            ));
            assert_eq!(system.cpu_snapshot(), snapshot);
            assert_eq!(system.elapsed_ticks(), tick);
            if prefix < 3 {
                assert!(
                    matches!(system.step_instruction(100).unwrap(), InstructionStep::Complete { mcycles, ticks } if mcycles == 3 - prefix && ticks == (3 - prefix) * 4)
                );
            }
            assert_eq!(system.memory.read(address), 0x5A);
            assert_eq!(system.memory.read(0xC000 + (address - 0xFF80)), 0);
            assert_eq!(system.elapsed_ticks(), 32);
        }
    }
}

#[test]
fn memory_accumulator_reads_follow_bus_mapping_without_writes() {
    for (opcode, add) in [(0x86, true), (0x96, false), (0xBE, false)] {
        for address in [
            0u16, 0x7FFF, 0x8000, 0xBFFF, 0xC000, 0xDDFF, 0xDE00, 0xDFFF, 0xE000, 0xFDFF, 0xFE00,
            0xFF80, 0xFFFF,
        ] {
            let mut system = hl_access_machine(address, &[opcode, 0xD3]);
            system.memory.write(address, 0x0F);
            let operand = system.memory.read(address);
            let memory_before: Vec<_> = (0u16..=u16::MAX)
                .map(|addr| system.memory.read(addr))
                .collect();
            let mut expected = system.cpu_snapshot();
            let sign = if add { 1i16 } else { -1 };
            let full = 0x42i16 + sign * i16::from(operand);
            let low = 2i16 + sign * i16::from(operand % 16);
            let value = full.rem_euclid(256) as u16;
            let flags = if value == 0 { 0x80 } else { 0 }
                | if add { 0 } else { 0x40 }
                | if !(0..16).contains(&low) { 0x20 } else { 0 }
                | if !(0..256).contains(&full) { 0x10 } else { 0 };
            expected.af = if opcode == 0xBE {
                0x4200 | flags
            } else {
                value << 8 | flags
            };
            expected.pc += 1;
            assert!(matches!(
                system.step_instruction(100),
                Ok(super::InstructionStep::Complete {
                    mcycles: 2,
                    ticks: 8
                })
            ));
            assert_eq!(system.cpu_snapshot(), expected);
            for (addr, before) in memory_before.into_iter().enumerate() {
                assert_eq!(
                    system.memory.read(addr as u16),
                    before,
                    "opcode {opcode:02X}, memory at {addr:04X}"
                );
            }
        }
    }
}

#[test]
fn memory_modification_budgets_delay_writes_and_never_apply_arithmetic_twice() {
    use super::InstructionStep;
    for (opcode, old, value, flags) in [(0x34, 0x0F, 0x10, 0x30u16), (0x35, 0x10, 0x0F, 0x70)] {
        for prefix in 0u64..=3 {
            let mut system = hl_access_machine(0xC123, &[opcode, 0xD3]);
            system.memory.write(0xC123, old);
            let mut expected = system.cpu_snapshot();
            match system
                .step_instruction(prefix)
                .expect("partial instruction")
            {
                InstructionStep::Complete { mcycles, ticks } => {
                    assert_eq!((prefix, mcycles, ticks), (3, 3, 12))
                }
                InstructionStep::InterruptEntered { .. }
                | InstructionStep::InterruptEntryCancelled { .. } => {
                    panic!("unexpected interrupt entry")
                }
                InstructionStep::Stopped { .. } => panic!("memory modification must not stop"),
                InstructionStep::BudgetExhausted { mcycles, ticks } => {
                    assert!(prefix < 3);
                    assert_eq!((mcycles, ticks), (prefix, prefix * 4));
                }
            }
            if prefix > 0 {
                expected.pc += 1;
            }
            if prefix >= 2 {
                expected.af = (expected.af & 0xFF00) | flags;
            }
            assert_eq!(system.cpu_snapshot(), expected);
            assert_eq!(
                system.memory.read(0xC123),
                if prefix == 3 { value } else { old }
            );
            let tick = system.elapsed_ticks();
            for _ in 0..2 {
                system
                    .cpu
                    .request_cycle()
                    .map(expect_execute)
                    .expect("inspect pending cycle");
                assert!(matches!(
                    system.step_instruction(0),
                    Ok(InstructionStep::BudgetExhausted {
                        mcycles: 0,
                        ticks: 0
                    })
                ));
                assert_eq!(system.cpu_snapshot(), expected);
                assert_eq!(system.elapsed_ticks(), tick);
                assert_eq!(
                    system.memory.read(0xC123),
                    if prefix == 3 { value } else { old }
                );
            }
            if prefix < 3 {
                if prefix == 0 {
                    expected.pc += 1;
                }
                expected.af = (expected.af & 0xFF00) | flags;
                assert!(
                    matches!(system.step_instruction(100), Ok(InstructionStep::Complete { mcycles, ticks }) if mcycles == 3 - prefix && ticks == (3 - prefix) * 4)
                );
            }
            assert_eq!(system.cpu_snapshot(), expected);
            assert_eq!(system.memory.read(0xC123), value);
            assert_eq!(system.elapsed_ticks(), 32);
        }
    }
}

#[test]
fn memory_modifications_obey_bus_boundaries_even_when_writes_are_ignored() {
    for (opcode, increment) in [(0x34, true), (0x35, false)] {
        for address in [
            0u16, 0x7FFF, 0x8000, 0xBFFF, 0xC000, 0xDDFF, 0xDE00, 0xDFFF, 0xE000, 0xFDFF, 0xFE00,
            0xFF80, 0xFFFF,
        ] {
            let mut system = hl_access_machine(address, &[opcode, 0xD3]);
            system.memory.write(address, 0x0F);
            let old = system.memory.read(address);
            let delta = if increment { 1i16 } else { -1 };
            let value = (i16::from(old) + delta).rem_euclid(256) as u8;
            let half = !(0..16).contains(&(i16::from(old % 16) + delta));
            let flags = 0x10u16
                | if value == 0 { 0x80 } else { 0 }
                | if increment { 0 } else { 0x40 }
                | if half { 0x20 } else { 0 };
            let mut expected = system.cpu_snapshot();
            expected.pc += 1;
            expected.af = (expected.af & 0xFF00) | flags;
            assert!(matches!(
                system.step_instruction(100),
                Ok(super::InstructionStep::Complete {
                    mcycles: 3,
                    ticks: 12
                })
            ));
            assert_eq!(system.cpu_snapshot(), expected);
            assert_eq!(
                system.memory.read(address),
                if matches!(address, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                {
                    value
                } else {
                    old
                }
            );
            match address {
                0xC000..=0xDDFF => assert_eq!(system.memory.read(address + 0x2000), value),
                0xE000..=0xFDFF => assert_eq!(system.memory.read(address - 0x2000), value),
                _ => {}
            }
        }
    }
}

#[test]
fn hl_access_budgets_pause_before_side_effects_and_resume_without_extra_fetches() {
    use super::InstructionStep;
    for (opcode, cycles, bytes) in [(0x77, 2u64, 1u16), (0x36, 3, 2), (0x7E, 2, 1)] {
        let tail: &[u8] = if opcode == 0x36 {
            &[0x36, 0x42, 0xD3]
        } else {
            &[opcode, 0xD3]
        };
        for prefix in 0..=cycles {
            let mut system = hl_access_machine(0xC123, tail);
            if opcode == 0x7E {
                system.memory.write(0xC123, 0x5A);
            }
            let mut expected = system.cpu_snapshot();
            let result = system.step_instruction(prefix).expect("bounded access");
            match result {
                InstructionStep::Complete { mcycles, ticks } => {
                    assert_eq!(prefix, cycles);
                    assert_eq!((mcycles, ticks), (cycles, cycles * 4));
                }
                InstructionStep::InterruptEntered { .. }
                | InstructionStep::InterruptEntryCancelled { .. } => {
                    panic!("unexpected interrupt entry")
                }
                InstructionStep::Stopped { .. } => panic!("memory access must not stop"),
                InstructionStep::BudgetExhausted { mcycles, ticks } => {
                    assert!(prefix < cycles);
                    assert_eq!((mcycles, ticks), (prefix, prefix * 4));
                }
            }
            let paused = system.cpu_snapshot();
            let paused_ticks = system.elapsed_ticks();
            let paused_memory = system.memory.read(0xC123);
            assert_eq!(paused_ticks, 20 + prefix * 4);
            if prefix < cycles && opcode != 0x7E {
                assert_eq!(paused_memory, 0, "write must wait for its own cycle");
            }
            for _ in 0..2 {
                system
                    .cpu
                    .request_cycle()
                    .map(expect_execute)
                    .expect("inspect pending action");
                assert!(matches!(
                    system.step_instruction(0),
                    Ok(InstructionStep::BudgetExhausted {
                        mcycles: 0,
                        ticks: 0
                    })
                ));
                assert_eq!(system.cpu_snapshot(), paused);
                assert_eq!(system.elapsed_ticks(), paused_ticks);
                assert_eq!(system.memory.read(0xC123), paused_memory);
            }
            if prefix < cycles {
                assert!(
                    matches!(system.step_instruction(100), Ok(InstructionStep::Complete { mcycles, ticks }) if mcycles == cycles - prefix && ticks == (cycles - prefix) * 4)
                );
            }
            expected.pc += bytes;
            if opcode == 0x7E {
                expected.af = 0x5A00 | (expected.af & 0xFF);
            }
            assert_eq!(system.cpu_snapshot(), expected);
            assert_eq!(system.elapsed_ticks(), 20 + cycles * 4);
            assert_eq!(
                system.memory.read(0xC123),
                if opcode == 0x7E { 0x5A } else { 0x42 }
            );
            assert!(
                matches!(system.cpu.request_cycle().map(expect_execute), Ok(crate::cpu::CycleAction::Read { addr }) if addr == expected.pc)
            );
        }
    }
}

#[test]
fn cpu_memory_accesses_respect_wram_echo_rom_and_unimplemented_boundaries() {
    for opcode in [0x77, 0x36] {
        for address in [
            0x0000u16, 0x7FFF, 0x8000, 0xBFFF, 0xC000, 0xDDFF, 0xDE00, 0xDFFF, 0xE000, 0xFDFF,
            0xFE00, 0xFF80, 0xFFFF,
        ] {
            let tail: &[u8] = if opcode == 0x36 {
                &[0x36, 0x42, 0x7E, 0xD3]
            } else {
                &[0x77, 0x7E, 0xD3]
            };
            let mut system = hl_access_machine(address, tail);
            let original = system.memory.read(address);
            system.step_instruction(3).expect("store");
            let expected = match address {
                0x0000..=0x7FFF => original,
                0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF => 0x42,
                _ => 0xFF,
            };
            assert_eq!(system.memory.read(address), expected);
            match address {
                0xC000..=0xDDFF => assert_eq!(system.memory.read(address + 0x2000), 0x42),
                0xE000..=0xFDFF => assert_eq!(system.memory.read(address - 0x2000), 0x42),
                _ => {}
            }
            let mut expected_snapshot = system.cpu_snapshot();
            expected_snapshot.pc += 1;
            expected_snapshot.af = u16::from(expected) << 8 | (expected_snapshot.af & 0xFF);
            system.step_instruction(2).expect("read back through CPU");
            assert_eq!(system.cpu_snapshot(), expected_snapshot);
        }
    }
}

fn assert_post_boot_registers(system: &System, expected_af: u16) {
    assert_eq!(
        system.cpu_snapshot(),
        CpuSnapshot {
            af: expected_af,
            bc: 0x0013,
            de: 0x00D8,
            hl: 0x014D,
            pc: 0x0100,
            sp: 0xFFFE,
        }
    );
}

fn construct_system(title_byte: u8, checksum: u8) -> (System, Vec<u8>) {
    let mut rom = vec![0; 32_768];
    rom[0x0134] = title_byte;
    rom[0x014D] = checksum;
    rom[0] = 0x35;
    rom[0x7FFF] = 0x76;
    let cartridge = Cartridge::from_bytes(&rom).expect("valid synthetic cartridge");
    (System::new(cartridge), rom)
}

#[test]
fn system_uses_zero_checksum_boot_flags() {
    // -(0xE7 + 25) modulo 256 is zero.
    let (system, _) = construct_system(0xE7, 0);
    assert_post_boot_registers(&system, 0x0180);
}

#[test]
fn system_uses_nonzero_checksum_boot_flags() {
    // Independent known checksums for two synthetic headers.
    for (title_byte, checksum) in [(0, 0xE7), (0xE8, 0xFF)] {
        let (system, _) = construct_system(title_byte, checksum);
        assert_post_boot_registers(&system, 0x01B0);
    }
}

#[test]
fn system_moves_the_validated_cartridge_into_its_bus_unchanged() {
    let (system, rom) = construct_system(0, 0xE7);
    for address in 0u16..=0x7FFF {
        assert_eq!(
            system.memory.read(address),
            clocked_byte(rom[usize::from(address)], address, system.elapsed_ticks())
        );
    }
}

#[test]
fn systems_have_independent_zero_initialized_work_ram() {
    let (mut first, _) = construct_system(0, 0xE7);
    let (second, _) = construct_system(0xE7, 0);
    for address in 0xC000u16..=0xFDFF {
        assert_eq!(first.memory.read(address), 0);
        assert_eq!(second.memory.read(address), 0);
    }
    first.memory.write(0xC123, 0xA5);
    assert_eq!(first.memory.read(0xE123), 0xA5);
    assert_eq!(second.memory.read(0xC123), 0);
    assert_eq!(second.memory.read(0xE123), 0);
    assert_post_boot_registers(&first, 0x01B0);
    assert_post_boot_registers(&second, 0x0180);
}

fn program_system(program: &[u8]) -> System {
    let mut rom = vec![0; 32_768];
    rom[0x014D] = 0xE7;
    rom[0x0100..0x0100 + program.len()].copy_from_slice(program);
    System::new(Cartridge::from_bytes(&rom).expect("valid synthetic program"))
}

#[test]
fn clock_starts_at_zero_and_inspection_does_not_advance_time() {
    let system = program_system(&[0]);
    let original = system.cpu_snapshot();
    for _ in 0..3 {
        assert_eq!(system.elapsed_ticks(), 0);
        assert_eq!(system.cpu_snapshot(), original);
    }
}

#[test]
fn immediate_values_are_data_and_preserve_flags() {
    for immediate in [0, 0x3E, 0x80, 0xFF] {
        let mut system = program_system(&[0x3E, immediate]);
        let initial = system.cpu_snapshot();
        assert!(!instruction_complete(
            system
                .step_machine_cycle()
                .map(expect_cycle)
                .expect("LD opcode cycle")
                .outcome
        ));
        assert_eq!(system.cpu_snapshot().af, initial.af);
        assert_eq!(system.elapsed_ticks(), 4);
        assert!(instruction_complete(
            system
                .step_machine_cycle()
                .map(expect_cycle)
                .expect("LD operand cycle")
                .outcome
        ));
        let mut expected = initial;
        expected.pc = 0x0102;
        expected.af = u16::from(immediate) << 8 | (initial.af & 0xFF);
        assert_eq!(system.cpu_snapshot(), expected);
        assert_eq!(system.elapsed_ticks(), 8);
    }
}

#[test]
fn system_clocks_and_execution_states_are_independent() {
    let mut first = program_system(&[0, 0]);
    let second = program_system(&[0x3E, 0x42]);
    let untouched = second.cpu_snapshot();
    first
        .step_machine_cycle()
        .map(expect_cycle)
        .expect("first system NOP");
    first
        .step_machine_cycle()
        .map(expect_cycle)
        .expect("second NOP");
    assert_eq!(first.elapsed_ticks(), 8);
    assert_eq!(second.elapsed_ticks(), 0);
    assert_eq!(second.cpu_snapshot(), untouched);
}

#[test]
fn each_trace_records_its_own_bus_action_and_read_byte() {
    use crate::cpu::CycleAction;

    let mut system = program_system(&[0x00, 0x3E, 0x42, 0x00]);
    for (address, value, complete) in [
        (0x0100, 0x00, true),
        (0x0101, 0x3E, false),
        (0x0102, 0x42, true),
        (0x0103, 0x00, true),
    ] {
        let trace = system
            .step_machine_cycle()
            .map(expect_cycle)
            .expect("supported cycle");
        match trace.record.action {
            CycleAction::Read { addr } => assert_eq!(addr, address),
            _ => panic!("expected a read cycle at {address:#06X}"),
        }
        assert_eq!(trace.record.read_value, Some(value));
        assert_eq!(instruction_complete(trace.outcome), complete);
    }
}

#[test]
fn each_trace_counts_one_machine_cycle_not_the_whole_instruction() {
    let mut system = program_system(&[0x00, 0x3E, 0x42, 0x00]);
    for expected_elapsed in [4, 8, 12, 16] {
        let trace = system
            .step_machine_cycle()
            .map(expect_cycle)
            .expect("supported cycle");
        assert_eq!(trace.record.tick_before, expected_elapsed - 4);
        assert_eq!(trace.record.tick_after, expected_elapsed);
        assert_eq!(system.elapsed_ticks(), expected_elapsed);
    }
}

#[test]
fn failing_read_retains_its_byte_and_tick_span_in_the_error_trace() {
    use super::SystemError;
    use crate::cpu::{CpuError, CycleAction};

    let mut system = program_system(&[0xD3]);
    match system
        .step_machine_cycle()
        .map(expect_cycle)
        .expect_err("unsupported opcode")
    {
        SystemError::CpuCompletionError(CpuError::UnsupportedOpcode(_), trace) => {
            assert_eq!(trace.tick_before, 0);
            assert_eq!(trace.tick_after, 4);
            assert!(matches!(trace.action, CycleAction::Read { addr: 0x0100 }));
            assert_eq!(trace.read_value, Some(0xD3));
        }
        other => panic!("wrong execution error: {other:?}"),
    }
    assert_eq!(system.elapsed_ticks(), 4);
}

#[test]
fn logic_preserves_the_entire_bus_through_every_budget_pause() {
    for (base, immediate) in [(0xA0u8, 0xE6u8), (0xA8, 0xEE), (0xB0, 0xF6)] {
        for source in 0..9 {
            for budget in 0..=2 {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                rom[0x0100] = if source == 8 {
                    immediate
                } else {
                    base + source
                };
                rom[0x0101] = 0x69;
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                for addr in 0xC000..=0xDFFF {
                    system.memory.write(addr, (addr % 251) as u8);
                }
                for addr in 0xFF80..=0xFFFE {
                    system.memory.write(addr, (addr % 127) as u8);
                }
                let memory: Vec<_> = (0u16..=65535)
                    .map(|addr| system.memory.read(addr))
                    .collect();
                system.step_instruction(budget).unwrap();
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(memory[usize::from(addr)], addr, system.elapsed_ticks()),
                        "opcode {:02X} budget {budget} addr {addr:04X}",
                        rom[0x0100]
                    );
                }
                let cycles = if source == 6 || source == 8 { 2 } else { 1 };
                if budget < cycles {
                    system.step_instruction(100).unwrap();
                    for addr in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(addr),
                            clocked_byte(memory[usize::from(addr)], addr, system.elapsed_ticks())
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn complement_carry_preserve_all_memory_and_mapped_aliases() {
    for opcode in [0x2F, 0x37, 0x3F] {
        let mut rom = vec![0; 32768];
        rom[0x014D] = 0xE7;
        rom[0x0100] = opcode;
        let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
        for addr in 0xC000..=0xDFFF {
            system.memory.write(addr, (addr % 251) as u8);
        }
        for addr in 0xFF80..=0xFFFE {
            system.memory.write(addr, (addr % 127) as u8);
        }
        let before: Vec<_> = (0u16..=65535)
            .map(|addr| system.memory.read(addr))
            .collect();
        for budget in [0, 1] {
            system.step_instruction(budget).unwrap();
            for addr in 0u16..=65535 {
                assert_eq!(
                    system.memory.read(addr),
                    clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                );
            }
        }
    }
}

#[test]
fn accumulator_rotates_leave_all_memory_unchanged() {
    for opcode in [0x07, 0x0F, 0x17, 0x1F] {
        let mut rom = vec![0; 32768];
        rom[0x014D] = 0xE7;
        rom[0x0100] = opcode;
        let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
        for addr in 0xC000..=0xDFFF {
            system.memory.write(addr, (addr % 251) as u8);
        }
        for addr in 0xFF80..=0xFFFE {
            system.memory.write(addr, (addr % 127) as u8);
        }
        let before: Vec<_> = (0u16..=65535)
            .map(|addr| system.memory.read(addr))
            .collect();
        for budget in [0, 1] {
            system.step_instruction(budget).unwrap();
            for addr in 0u16..=65535 {
                assert_eq!(
                    system.memory.read(addr),
                    clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                );
            }
        }
    }
}

#[test]
fn decimal_adjust_preserves_every_memory_location_in_both_modes() {
    for (a, operation, operand) in [
        (0x09, 0xC6, 1),
        (0x99, 0xC6, 1),
        (0x10, 0xD6, 1),
        (0, 0xD6, 1),
    ] {
        let mut rom = vec![0; 32768];
        rom[0x014D] = 0xE7;
        rom[0x0100..0x0106].copy_from_slice(&[0x3E, a, operation, operand, 0x27, 0xD3]);
        let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
        system.step_instruction(100).unwrap();
        system.step_instruction(100).unwrap();
        for addr in 0xC000..=0xDFFF {
            system.memory.write(addr, (addr % 251) as u8);
        }
        for addr in 0xFF80..=0xFFFE {
            system.memory.write(addr, (addr % 127) as u8);
        }
        let before: Vec<_> = (0u16..=65535)
            .map(|addr| system.memory.read(addr))
            .collect();
        for budget in [0, 1] {
            system.step_instruction(budget).unwrap();
            for addr in 0u16..=65535 {
                assert_eq!(
                    system.memory.read(addr),
                    clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                );
            }
        }
    }
}

#[test]
fn word_inc_dec_preserve_all_memory_through_budget_pauses() {
    for opcode in [0x03, 0x0B, 0x13, 0x1B, 0x23, 0x2B, 0x33, 0x3B] {
        for budget in 0..=2 {
            let mut rom = vec![0; 32768];
            rom[0x014D] = 0xE7;
            rom[0x0100] = opcode;
            let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
            for addr in 0xC000..=0xDFFF {
                system.memory.write(addr, (addr % 251) as u8);
            }
            for addr in 0xFF80..=0xFFFE {
                system.memory.write(addr, (addr % 127) as u8);
            }
            let before: Vec<_> = (0u16..=65535)
                .map(|addr| system.memory.read(addr))
                .collect();
            system.step_instruction(budget).unwrap();
            for addr in 0u16..=65535 {
                assert_eq!(
                    system.memory.read(addr),
                    clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                );
            }
            if budget < 2 {
                system.step_instruction(100).unwrap();
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                    );
                }
            }
        }
    }
}

#[test]
fn word_add_preserves_all_memory_across_every_pause() {
    for opcode in [0x09, 0x19, 0x29, 0x39] {
        for budget in 0..=2 {
            let mut rom = vec![0; 32768];
            rom[0x014D] = 0xE7;
            rom[0x0100] = opcode;
            let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
            for addr in 0xC000..=0xDFFF {
                system.memory.write(addr, (addr % 251) as u8);
            }
            for addr in 0xFF80..=0xFFFE {
                system.memory.write(addr, (addr % 127) as u8);
            }
            let before: Vec<_> = (0u16..=65535)
                .map(|addr| system.memory.read(addr))
                .collect();
            system.step_instruction(budget).unwrap();
            for addr in 0u16..=65535 {
                assert_eq!(
                    system.memory.read(addr),
                    clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                );
            }
            if budget < 2 {
                system.step_instruction(100).unwrap();
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                    );
                }
            }
        }
    }
}

#[test]
fn signed_sp_operations_preserve_all_memory_at_every_pause() {
    for (opcode, cycles) in [(0xF8, 3u64), (0xE8, 4)] {
        for raw in [0u8, 1, 0x7F, 0x80, 0xFF] {
            for budget in 0..=cycles {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                rom[0x0100..0x0103].copy_from_slice(&[opcode, raw, 0xD3]);
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                for addr in 0xC000..=0xDFFF {
                    system.memory.write(addr, (addr % 251) as u8);
                }
                for addr in 0xFF80..=0xFFFE {
                    system.memory.write(addr, (addr % 127) as u8);
                }
                let before: Vec<_> = (0u16..=65535)
                    .map(|addr| system.memory.read(addr))
                    .collect();
                system.step_instruction(budget).unwrap();
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                    );
                }
                if budget < cycles {
                    system.step_instruction(100).unwrap();
                    for addr in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(addr),
                            clocked_byte(before[usize::from(addr)], addr, system.elapsed_ticks())
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn indirect_pair_transfers_only_change_permitted_store_bytes_and_echo_aliases() {
    for (pair, opcode, store) in [
        (0x01, 0x02, true),
        (0x01, 0x0A, false),
        (0x11, 0x12, true),
        (0x11, 0x1A, false),
    ] {
        for addr in [
            0u16, 0x7FFF, 0x8000, 0xBFFF, 0xC000, 0xDDFF, 0xDE00, 0xDFFF, 0xE000, 0xFDFF, 0xFE00,
            0xFF7F, 0xFF80, 0xFFFE, 0xFFFF,
        ] {
            for budget in 0..=2 {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                rom[0x0100..0x0107].copy_from_slice(&[
                    pair,
                    addr as u8,
                    (addr / 256) as u8,
                    0x3E,
                    0x5A,
                    opcode,
                    0,
                ]);
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                system.step_instruction(100).unwrap();
                system.step_instruction(100).unwrap();
                for address in 0xC000..=0xDFFF {
                    system.memory.write(address, (address % 251) as u8);
                }
                for address in 0xFF80..=0xFFFE {
                    system.memory.write(address, (address % 127) as u8);
                }
                let mut expected: Vec<_> = (0u16..=65535)
                    .map(|address| system.memory.read(address))
                    .collect();
                system.step_instruction(budget).unwrap();
                for phase in [budget, 2] {
                    if store
                        && phase == 2
                        && matches!(addr, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                    {
                        expected[usize::from(addr)] = 0x5A;
                        if (0xC000..=0xDDFF).contains(&addr) {
                            expected[usize::from(addr + 0x2000)] = 0x5A;
                        }
                        if (0xE000..=0xFDFF).contains(&addr) {
                            expected[usize::from(addr - 0x2000)] = 0x5A;
                        }
                    }
                    for address in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(address),
                            clocked_byte(
                                expected[usize::from(address)],
                                address,
                                system.elapsed_ticks()
                            )
                        );
                    }
                    if phase < 2 {
                        system.step_instruction(100).unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn hl_auto_update_preserves_memory_except_permitted_store_and_echo_bytes() {
    for (opcode, store) in [(0x22, true), (0x2A, false), (0x32, true), (0x3A, false)] {
        for addr in [
            0u16, 0x7FFF, 0x8000, 0xBFFF, 0xC000, 0xDDFF, 0xDE00, 0xDFFF, 0xE000, 0xFDFF, 0xFE00,
            0xFF7F, 0xFF80, 0xFFFE, 0xFFFF,
        ] {
            for budget in 0..=2 {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                rom[0x0100..0x0107].copy_from_slice(&[
                    0x21,
                    addr as u8,
                    (addr / 256) as u8,
                    0x3E,
                    0x5A,
                    opcode,
                    0,
                ]);
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                system.step_instruction(100).unwrap();
                system.step_instruction(100).unwrap();
                for address in 0xC000..=0xDFFF {
                    system.memory.write(address, (address % 251) as u8);
                }
                for address in 0xFF80..=0xFFFE {
                    system.memory.write(address, (address % 127) as u8);
                }
                let mut expected: Vec<_> = (0u16..=65535)
                    .map(|address| system.memory.read(address))
                    .collect();
                system.step_instruction(budget).unwrap();
                for phase in [budget, 2] {
                    if store
                        && phase == 2
                        && matches!(addr, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                    {
                        expected[usize::from(addr)] = 0x5A;
                        if (0xC000..=0xDDFF).contains(&addr) {
                            expected[usize::from(addr + 0x2000)] = 0x5A;
                        }
                        if (0xE000..=0xFDFF).contains(&addr) {
                            expected[usize::from(addr - 0x2000)] = 0x5A;
                        }
                    }
                    for address in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(address),
                            clocked_byte(
                                expected[usize::from(address)],
                                address,
                                system.elapsed_ticks()
                            )
                        );
                    }
                    if phase < 2 {
                        system.step_instruction(100).unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn absolute_a_transfers_only_change_permitted_store_bytes_and_aliases() {
    for (opcode, store) in [(0xEA, true), (0xFA, false)] {
        for addr in [
            0u16, 0x0103, 0x7FFF, 0x8000, 0xBFFF, 0xC000, 0xDDFF, 0xDE00, 0xDFFF, 0xE000, 0xFDFF,
            0xFE00, 0xFF7F, 0xFF80, 0xFFFE, 0xFFFF,
        ] {
            for budget in 0..=4 {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                rom[0x0100..0x0106].copy_from_slice(&[
                    0x3E,
                    0x5A,
                    opcode,
                    addr as u8,
                    (addr / 256) as u8,
                    0,
                ]);
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                system.step_instruction(100).unwrap();
                for address in 0xC000..=0xDFFF {
                    system.memory.write(address, (address % 251) as u8);
                }
                for address in 0xFF80..=0xFFFE {
                    system.memory.write(address, (address % 127) as u8);
                }
                let mut expected: Vec<_> = (0u16..=65535)
                    .map(|address| system.memory.read(address))
                    .collect();
                system.step_instruction(budget).unwrap();
                for phase in [budget, 4] {
                    if store
                        && phase == 4
                        && matches!(addr, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                    {
                        expected[usize::from(addr)] = 0x5A;
                        if (0xC000..=0xDDFF).contains(&addr) {
                            expected[usize::from(addr + 0x2000)] = 0x5A;
                        }
                        if (0xE000..=0xFDFF).contains(&addr) {
                            expected[usize::from(addr - 0x2000)] = 0x5A;
                        }
                    }
                    for address in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(address),
                            clocked_byte(
                                expected[usize::from(address)],
                                address,
                                system.elapsed_ticks()
                            )
                        );
                    }
                    if phase < 4 {
                        system.step_instruction(100).unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn ldh_stores_follow_joyp_lcd_ie_and_hram_mapping_at_final_completion() {
    for (opcode, store, immediate) in [
        (0xE2, true, false),
        (0xF2, false, false),
        (0xE0, true, true),
        (0xF0, false, true),
    ] {
        for offset in [
            0u8, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B, 0x7F, 0x80, 0xFE, 0xFF,
        ] {
            let cycles = if immediate { 3 } else { 2 };
            for budget in 0..=cycles {
                let mut rom = vec![0; 32768];
                rom[0x014D] = 0xE7;
                let mut bytes = vec![0x0E, offset, 0x3E, 0x5A, opcode];
                if immediate {
                    bytes.push(offset);
                }
                bytes.push(0);
                rom[0x0100..0x0100 + bytes.len()].copy_from_slice(&bytes);
                let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
                system.step_instruction(100).unwrap();
                system.step_instruction(100).unwrap();
                for addr in 0xC000..=0xDFFF {
                    system.memory.write(addr, (addr % 251) as u8);
                }
                for addr in 0xFF80..=0xFFFE {
                    system.memory.write(addr, (addr % 127) as u8);
                }
                let mut expected: Vec<_> = (0u16..=65535)
                    .map(|addr| system.memory.read(addr))
                    .collect();
                system.step_instruction(budget).unwrap();
                for phase in [budget, cycles] {
                    if store && phase == cycles && offset == 0 {
                        expected[0xFF00] = 0xDF;
                    }
                    if store
                        && phase == cycles
                        // FF46 reads back the stored byte since #80; the
                        // transfer it schedules has not started at M0.
                        && matches!(offset, 0x42..=0x43 | 0x45..=0x4B | 0x80..=0xFF)
                    {
                        expected[usize::from(0xFF00u16 + u16::from(offset))] = 0x5A;
                    }
                    if store && phase == cycles && offset == 0x45 {
                        // Since #76, the LYC store compares at once: LY 0 vs
                        // LYC 5A clears the startup STAT flag (85 -> 81).
                        expected[0xFF41] &= !0x04;
                    }
                    for addr in 0u16..=65535 {
                        assert_eq!(
                            system.memory.read(addr),
                            clocked_byte(expected[usize::from(addr)], addr, system.elapsed_ticks())
                        );
                    }
                    if phase < cycles {
                        system.step_instruction(100).unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn load_sp_from_hl_preserves_all_memory_at_every_pause() {
    for hl in [0u16, 0xC100, 0xFFFE, 0xFFFF] {
        for budget in 0..=2 {
            let mut rom = vec![0; 32768];
            rom[0x014D] = 0xE7;
            rom[0x0100..0x0105].copy_from_slice(&[0x21, hl as u8, (hl / 256) as u8, 0xF9, 0]);
            let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
            system.step_instruction(100).unwrap();
            for addr in 0xC000..=0xDFFF {
                system.memory.write(addr, (addr % 251) as u8);
            }
            for addr in 0xFF80..=0xFFFE {
                system.memory.write(addr, (addr % 127) as u8);
            }
            let expected: Vec<_> = (0u16..=65535)
                .map(|addr| system.memory.read(addr))
                .collect();
            system.step_instruction(budget).unwrap();
            for addr in 0u16..=65535 {
                assert_eq!(
                    system.memory.read(addr),
                    clocked_byte(expected[usize::from(addr)], addr, system.elapsed_ticks())
                );
            }
            if budget < 2 {
                system.step_instruction(100).unwrap();
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(expected[usize::from(addr)], addr, system.elapsed_ticks())
                    );
                }
            }
        }
    }
}

#[test]
fn store_sp_absolute_changes_only_each_completed_mapped_byte_and_aliases() {
    for target in [
        0u16, 0x7FFF, 0x8000, 0xBFFF, 0xC000, 0xDDFF, 0xDE00, 0xDFFF, 0xE000, 0xFDFF, 0xFF7F,
        0xFF80, 0xFFFE, 0xFFFF,
    ] {
        for budget in 0..=5u64 {
            let mut rom = vec![0; 32768];
            rom[0x014D] = 0xE7;
            rom[0x0100..0x0107].copy_from_slice(&[
                0x31,
                0xA5,
                0x5A,
                0x08,
                target as u8,
                (target / 256) as u8,
                0,
            ]);
            let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
            system.step_instruction(100).unwrap();
            for addr in 0xC000..=0xDFFF {
                system.memory.write(addr, (addr % 251) as u8);
            }
            for addr in 0xFF80..=0xFFFE {
                system.memory.write(addr, (addr % 127) as u8);
            }
            let original: Vec<_> = (0u16..=65535)
                .map(|addr| system.memory.read(addr))
                .collect();
            system.step_instruction(budget).unwrap();
            for phase in [budget, 5] {
                let mut expected = original.clone();
                for (completion, addr, value) in
                    [(4, target, 0xA5), (5, target.wrapping_add(1), 0x5A)]
                {
                    if phase < completion {
                        continue;
                    }
                    if matches!(addr, 0x8000..=0x9FFF | 0xC000..=0xFDFF | 0xFE00..=0xFE9F | 0xFF80..=0xFFFF)
                    {
                        expected[usize::from(addr)] = value;
                        if (0xC000..=0xDDFF).contains(&addr) {
                            expected[usize::from(addr + 0x2000)] = value;
                        }
                        if (0xE000..=0xFDFF).contains(&addr) {
                            expected[usize::from(addr - 0x2000)] = value;
                        }
                    }
                }
                for addr in 0u16..=65535 {
                    assert_eq!(
                        system.memory.read(addr),
                        clocked_byte(expected[usize::from(addr)], addr, system.elapsed_ticks())
                    );
                }
                if phase < 5 {
                    system.step_instruction(100).unwrap();
                }
            }
        }
    }
}

mod interrupt_entry;
mod interrupt_registers;
