#[path = "support/steps.rs"]
mod step_support;
use gameboy_emu::system::{CycleTrace, MachineStep};
use step_support::expect_cycle;

use response_support::expect_execute;
#[path = "support/responses.rs"]
mod response_support;
use gameboy_emu::cpu::{CycleRequest, CycleResponse, InterruptSample};
use gameboy_emu::{
    cpu::{CPU, CpuError, CycleAction, CycleOutcome, OpcodeEncoding, Registers},
    memory::Cartridge,
    system::{CycleRecord, InstructionStep, System},
};
use response_support::response;

#[test]
fn public_cpu_outcomes_preserve_retry_and_next_instruction_boundaries() {
    let mut cpu = CPU::from_registers(Registers::dmg_post_boot(0));
    assert_eq!(
        cpu.complete_cycle(response(
            cpu.request_cycle().map(expect_execute),
            Some(0x3E)
        ))
        .unwrap(),
        CycleOutcome::InProgress
    );
    let pending = cpu.snapshot();
    for _ in 0..2 {
        assert_eq!(
            cpu.request_cycle().map(expect_execute).unwrap(),
            CycleAction::Read { addr: 0x101 }
        );
        assert!(matches!(
            cpu.complete_cycle(response(cpu.request_cycle().map(expect_execute), None)),
            Err(CpuError::UnexpectedCycleResponse(_)) if cpu.request_cycle().map(expect_execute).unwrap() == (CycleAction::Read { addr: 0x101 })
        ));
        assert_eq!(cpu.snapshot(), pending);
    }
    assert_eq!(
        cpu.complete_cycle(response(
            cpu.request_cycle().map(expect_execute),
            Some(0x42)
        ))
        .unwrap(),
        CycleOutcome::InstructionComplete
    );
    assert_eq!(cpu.snapshot().af, 0x4280);
    assert_eq!(
        cpu.request_cycle().map(expect_execute).unwrap(),
        CycleAction::Read { addr: 0x102 }
    );
    assert_eq!(
        cpu.complete_cycle(response(cpu.request_cycle().map(expect_execute), Some(0)))
            .unwrap(),
        CycleOutcome::InstructionComplete
    );
    assert_eq!(
        cpu.complete_cycle(response(
            cpu.request_cycle().map(expect_execute),
            Some(0xD3),
        ))
        .unwrap(),
        CycleOutcome::InProgress
    );
    let locked = cpu.snapshot();
    assert_eq!(
        cpu.request_cycle().map(expect_execute).unwrap(),
        CycleAction::Idle
    );
    assert_eq!(
        cpu.complete_cycle(response(cpu.request_cycle().map(expect_execute), None))
            .unwrap(),
        CycleOutcome::InProgress
    );
    assert_eq!(cpu.snapshot(), locked);
}

#[test]
fn traces_preserve_full_cycle_diagnostics_up_to_and_through_a_lock_up() {
    let mut rom = vec![0; 32768];
    rom[0x14D] = 0xE7;
    rom[0x100..0x104].copy_from_slice(&[0x3E, 0x42, 0, 0xD3]);
    let mut s = System::new(Cartridge::from_bytes(&rom).unwrap());
    for (index, byte, outcome) in [
        (0, 0x3E, CycleOutcome::InProgress),
        (1, 0x42, CycleOutcome::InstructionComplete),
        (2, 0, CycleOutcome::InstructionComplete),
        (3, 0xD3, CycleOutcome::InProgress),
    ] {
        let trace = s.step_machine_cycle().map(expect_cycle).unwrap();
        assert_eq!(trace.outcome, outcome);
        assert_eq!(
            trace.record,
            CycleRecord {
                tick_before: index * 4,
                tick_after: index * 4 + 4,
                action: CycleAction::Read {
                    addr: 0x100 + index as u16
                },
                read_value: Some(byte),
            }
        );
    }
    let fault = s.cpu_fault().expect("locked up");
    assert_eq!(fault.opcode, OpcodeEncoding::Base(0xD3));
    assert_eq!(fault.addr, 0x103);
    let snapshot = s.cpu_snapshot();
    assert!(matches!(
        s.step_instruction(0).unwrap(),
        InstructionStep::BudgetExhausted {
            mcycles: 0,
            ticks: 0
        }
    ));
    assert!(matches!(
        s.step_instruction(100).unwrap(),
        InstructionStep::BudgetExhausted {
            mcycles: 100,
            ticks: 400
        }
    ));
    assert_eq!(s.elapsed_ticks(), 416);
    assert_eq!(s.cpu_snapshot(), snapshot);
}
