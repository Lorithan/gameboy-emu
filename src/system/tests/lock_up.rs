//! #131: an undefined opcode locks up the CPU for good while the rest of the
//! machine runs on (docs/tasks/ACCURACY.md). Written ahead of implementation.

use super::super::{MachineStep, System};
use crate::{
    audio::StereoFrame,
    cpu::{CycleAction, CycleOutcome, OpcodeEncoding},
    memory::{Button, Cartridge},
    step_support::expect_cycle,
};

const UNDEFINED: [u8; 11] = [
    0xD3, 0xDB, 0xDD, 0xE3, 0xE4, 0xEB, 0xEC, 0xED, 0xF4, 0xFC, 0xFD,
];
const MCYCLES_PER_FRAME: u32 = 17_556;

/// Runs `program` from 0150. Every interrupt vector holds INC B, so a handler
/// that runs shows in the registers.
fn machine(program: &[u8]) -> System {
    let mut rom = vec![0; 32_768];
    rom[0x14D] = 0xE7;
    for vector in (0x40..=0x60).step_by(8) {
        rom[vector] = 0x04;
    }
    rom[0x150..0x150 + program.len()].copy_from_slice(program);
    rom[0x100..0x104].copy_from_slice(&[0x00, 0xC3, 0x50, 0x01]); // NOP; JP 0150
    System::new(Cartridge::from_bytes(&rom).unwrap())
}

/// Steps until the CPU locks up, and returns the M-cycles taken.
fn run_to_lock_up(system: &mut System) -> u32 {
    for mcycles in 1..=1_000 {
        expect_cycle(system.step_machine_cycle().expect("not an error"));
        if system.cpu_fault().is_some() {
            return mcycles;
        }
    }
    panic!("the CPU never locked up");
}

#[test]
fn every_undefined_opcode_locks_up_and_is_reported() {
    for opcode in UNDEFINED {
        let mut system = machine(&[opcode]);
        for _ in 0..5 {
            assert!(system.cpu_fault().is_none(), "{opcode:02X}: reported early");
            expect_cycle(system.step_machine_cycle().unwrap()); // NOP; JP
        }
        assert!(system.cpu_fault().is_none(), "{opcode:02X}: reported early");

        // The fetch is an ordinary cycle that doesn't finish an instruction.
        let fetch = expect_cycle(system.step_machine_cycle().expect("not an error"));
        assert_eq!(fetch.record.action, CycleAction::Read { addr: 0x150 });
        assert_eq!(fetch.record.read_value, Some(opcode));
        assert_eq!(fetch.outcome, CycleOutcome::InProgress);

        let locked = system.cpu_snapshot();
        assert_eq!(locked.pc, 0x151);
        for _ in 0..1_000 {
            let fault = system
                .cpu_fault()
                .expect("reported for as long as it lasts");
            assert_eq!(fault.opcode, OpcodeEncoding::Base(opcode));
            assert_eq!(fault.addr, 0x150);
            let before = system.elapsed_ticks();
            let trace = expect_cycle(system.step_machine_cycle().expect("not an error"));
            assert_eq!(trace.record.action, CycleAction::Idle, "{opcode:02X}");
            assert_eq!(trace.outcome, CycleOutcome::InProgress, "{opcode:02X}");
            assert_eq!(system.elapsed_ticks(), before + 4);
            assert_eq!(system.cpu_snapshot(), locked, "{opcode:02X}");
        }
    }
}

#[test]
fn defined_opcodes_report_no_fault() {
    let mut system = machine(&[0xFB, 0x76]); // EI; HALT
    for _ in 0..MCYCLES_PER_FRAME {
        expect_cycle(system.step_machine_cycle().unwrap());
        assert!(system.cpu_fault().is_none());
    }
    let mut system = machine(&[0xF3, 0x10, 0x00]); // DI; STOP
    while !matches!(system.step_machine_cycle().unwrap(), MachineStep::Stopped) {
        assert!(system.cpu_fault().is_none());
    }
    assert!(system.cpu_fault().is_none());
}

#[test]
fn nothing_wakes_a_locked_cpu() {
    // IME off; on (EI matures on the NOP); and EI still pending at the fetch.
    for (ime, program) in [
        ("off", &[0xF3, 0x00, 0xD3][..]),
        ("on", &[0xFB, 0x00, 0xD3][..]),
        ("pending", &[0x00, 0xFB, 0xD3][..]),
    ] {
        let mut system = machine(program);
        run_to_lock_up(&mut system);
        let locked = system.cpu_snapshot();
        for interrupt in 0..5u8 {
            system.memory.write(0xFFFF, 1 << interrupt);
            system.memory.write(0xFF0F, 1 << interrupt);
            for _ in 0..100 {
                expect_cycle(system.step_machine_cycle().unwrap());
                assert_eq!(
                    system.cpu_snapshot(),
                    locked,
                    "IME {ime}, IF bit {interrupt}"
                );
            }
            assert_ne!(
                system.memory.read(0xFF0F) & (1 << interrupt),
                0,
                "IME {ime}: bit {interrupt} was acknowledged"
            );
        }
        // All of them at once, and buttons, which end STOP.
        system.memory.write(0xFFFF, 0x1F);
        system.memory.write(0xFF0F, 0x1F);
        system.memory.write(0xFF00, 0x00);
        for pressed in [true, false, true] {
            for button in [Button::A, Button::Start, Button::Down] {
                system.set_button(button, pressed);
                for _ in 0..100 {
                    expect_cycle(system.step_machine_cycle().unwrap());
                    assert_eq!(system.cpu_snapshot(), locked, "IME {ime}, {button:?}");
                }
            }
        }
        assert!(system.cpu_fault().is_some(), "IME {ime}");
    }
}

#[test]
fn an_interrupt_taken_before_the_fetch_still_runs_its_handler() {
    // EI; NOP; undefined, with VBlank already pending: the handler runs
    // before the opcode is fetched, and the lock-up comes after it returns.
    let mut rom = vec![0; 32_768];
    rom[0x14D] = 0xE7;
    rom[0x40..0x42].copy_from_slice(&[0x04, 0xC9]); // INC B; RET
    rom[0x100..0x103].copy_from_slice(&[0xFB, 0x00, 0xD3]);
    let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
    system.memory.write(0xFFFF, 0x01);
    system.memory.write(0xFF0F, 0x01);
    let b = system.cpu_snapshot().bc >> 8;
    run_to_lock_up(&mut system);
    assert_eq!(system.cpu_snapshot().bc >> 8, b + 1);
    assert_eq!(system.cpu_fault().unwrap().addr, 0x102);
}

/// Everything running at once, then `end` executed from HRAM: the LCD with
/// its interrupts, the timer, a sound channel, a serial transfer and, last,
/// an OAM DMA transfer.
fn busy_machine(end: [u8; 2]) -> System {
    let mut system = machine(&[0xC3, 0x80, 0xFF]); // JP FF80
    for offset in 0..0xA0u16 {
        system.memory.write(0xC000 + offset, offset as u8 ^ 0x5A);
    }
    for (addr, value) in [
        (0xFF06, 0xF0), // TMA
        (0xFF07, 0x05), // TAC: on, every 4 M-cycles
        (0xFF41, 0x78), // STAT: every source
        (0xFF45, 0x20), // LYC
        (0xFF11, 0x80), // NR11
        (0xFF12, 0xF3), // NR12: with an envelope
        (0xFF13, 0x00),
        (0xFF14, 0x87), // NR14: trigger
        (0xFF01, 0xA5), // SB
        (0xFF02, 0x81), // SC: transfer
        (0xFF80, end[0]),
        (0xFF81, end[1]),
    ] {
        system.memory.write(addr, value);
    }
    for _ in 0..8 {
        expect_cycle(system.step_machine_cycle().unwrap()); // to JP FF80
    }
    system.memory.write(0xFF46, 0xC0);
    system
}

#[test]
fn every_other_device_runs_on_exactly_as_it_would_have() {
    // The twin loops in HRAM (JR -2), which touches no device. Both are
    // compared at every M-cycle for two frames.
    let mut locked = busy_machine([0xD3, 0xFE]);
    let mut twin = busy_machine([0x18, 0xFE]);
    let mut locked_audio: Vec<StereoFrame> = Vec::new();
    let mut twin_audio: Vec<StereoFrame> = Vec::new();
    let mut requests = 0;
    for mcycle in 0..2 * MCYCLES_PER_FRAME {
        expect_cycle(locked.step_machine_cycle().unwrap());
        expect_cycle(twin.step_machine_cycle().unwrap());
        for addr in (0xFF00..=0xFF7F).chain([0xFE00, 0xFE9F, 0xFEA0, 0xC000]) {
            assert_eq!(
                locked.memory.read(addr),
                twin.memory.read(addr),
                "{addr:04X} at M-cycle {mcycle}"
            );
        }
        // Requests keep arriving; cleared, so that each new one is seen.
        requests |= locked.memory.read(0xFF0F) & 0x1F;
        locked.memory.write(0xFF0F, 0);
        twin.memory.write(0xFF0F, 0);
    }
    assert!(locked.cpu_fault().is_some());
    assert_eq!(requests, 0x0F, "VBlank, STAT, timer and serial all ran");

    assert!(locked.frames_completed() >= 2);
    assert_eq!(locked.frames_completed(), twin.frames_completed());
    assert_eq!(locked.frame().pixels(), twin.frame().pixels());
    locked.drain_audio_frames(&mut locked_audio);
    twin.drain_audio_frames(&mut twin_audio);
    assert!(locked_audio == twin_audio, "the sound differs");
    assert!(locked_audio.iter().any(|sample| *sample != locked_audio[0]));

    // The transfer finished: read OAM with the LCD off.
    locked.memory.write(0xFF40, 0);
    for offset in 0..0xA0u16 {
        assert_eq!(locked.memory.read(0xFE00 + offset), offset as u8 ^ 0x5A);
    }
}
