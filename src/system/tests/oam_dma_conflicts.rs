//! #128 OAM DMA bus conflicts at CPU level (docs/tasks/ACCURACY.md): opcode
//! fetches and stack accesses conflict like any other. Written ahead of
//! implementation. The LCD is off throughout.

use super::super::System;
use crate::{memory::Cartridge, step_support::expect_cycle};

const OAM: u16 = 0xFE00;

fn machine(program: &[u8]) -> System {
    let mut rom = vec![0; 32_768];
    rom[0x14D] = 0xE7;
    rom[0x150..0x150 + program.len()].copy_from_slice(program);
    rom[0x100..0x104].copy_from_slice(&[0x00, 0xC3, 0x50, 0x01]); // NOP; JP 0150
    System::new(Cartridge::from_bytes(&rom).unwrap())
}

fn step(system: &mut System, mcycles: u32) {
    for _ in 0..mcycles {
        let _ = expect_cycle(system.step_machine_cycle().unwrap());
    }
}

/// Steps whole M-cycles until FF46 reads `page`: that M-cycle is M0.
fn run_to_m0(system: &mut System, page: u8) {
    for _ in 0..1_000 {
        step(system, 1);
        if system.memory.read(0xFF46) == page {
            return;
        }
    }
    panic!("FF46 never written");
}

/// LCD off, then a transfer from the page in `page`, then NOPs.
fn transfer_from_rom(page: u8) -> System {
    machine(&[
        0xAF, // XOR A
        0xE0, 0x40, // LDH (40),A: LCD off
        0x47, // LD B,A
        0x3E, page, // LD A,page
        0xE0, 0x46, // LDH (46),A
    ])
}

#[test]
fn code_on_the_dma_bus_executes_the_bytes_being_copied() {
    // Decision 2 for fetches: M1 still fetches from ROM; M2 to M161 fetch
    // the 160 copied bytes, all INC B; M162 fetches from ROM again. PC
    // advances as usual.
    let mut system = transfer_from_rom(0xC0);
    for addr in 0xC000..0xC0A0 {
        system.memory.write(addr, 0x04); // INC B
    }
    run_to_m0(&mut system, 0xC0);
    let pc = system.cpu_snapshot().pc;
    for k in 1..=170u16 {
        step(&mut system, 1);
        let snapshot = system.cpu_snapshot();
        assert_eq!(snapshot.pc, pc + k, "M{k}");
        let executed = k.saturating_sub(1).min(160);
        assert_eq!(snapshot.bc >> 8, executed, "INC B executed by M{k}");
    }
}

#[test]
fn code_off_the_dma_bus_is_not_disturbed() {
    // Decision 1: ROM code runs normally during a transfer from VRAM.
    let mut system = transfer_from_rom(0x80);
    for addr in 0x8000..0x80A0 {
        system.memory.write(addr, 0x04); // INC B, never executed
    }
    run_to_m0(&mut system, 0x80);
    let pc = system.cpu_snapshot().pc;
    step(&mut system, 170);
    let snapshot = system.cpu_snapshot();
    assert_eq!((snapshot.pc, snapshot.bc >> 8), (pc + 170, 0));
}

/// Runs `code` from HRAM straight after starting a transfer from `page`,
/// with SP in WRAM, and returns the machine after the transfer. `code` starts
/// at M1. WRAM C000-C09F holds 80 to FF and then 80 to 9F.
fn run_in_hram(page: u8, code: &[u8]) -> System {
    let mut system = machine(&[
        0x31, 0x00, 0xD1, // LD SP,D100
        0x01, 0x6D, 0xB6, // LD BC,B66D
        0xAF, // XOR A
        0xE0, 0x40, // LDH (40),A: LCD off
        0x3E, page, // LD A,page
        0xC3, 0x80, 0xFF, // JP FF80
    ]);
    let mut hram = vec![0xE0, 0x46]; // LDH (46),A
    hram.extend_from_slice(code);
    // Stay in HRAM: past its end, fetches from ROM would conflict.
    hram.extend_from_slice(&[0x18, 0xFE]); // JR -2
    for (offset, &byte) in hram.iter().enumerate() {
        system.memory.write(0xFF80 + offset as u16, byte);
    }
    for index in 0..0xA0u16 {
        system.memory.write(0xC000 + index, 0x80 | index as u8);
        system.memory.write(0x8000 + index, 0x80 | index as u8);
    }
    for addr in 0xD0F0..0xD110 {
        system.memory.write(addr, 0x11);
    }
    run_to_m0(&mut system, page);
    step(&mut system, 170);
    system
}

#[test]
fn a_pop_from_the_dma_bus_takes_two_consecutive_copied_bytes() {
    // NOP M1, POP DE: fetch M2, low M3 (byte 1), high M4 (byte 2).
    let system = run_in_hram(0xC0, &[0x00, 0xD1]);
    assert_eq!(system.cpu_snapshot().de, 0x8281);
    assert_eq!(system.cpu_snapshot().sp, 0xD102, "SP moves as usual");
    // From VRAM the stack in WRAM is untouched.
    let system = run_in_hram(0x80, &[0x00, 0xD1]);
    assert_eq!(system.cpu_snapshot().de, 0x1111);
}

#[test]
fn a_push_to_the_dma_bus_lands_in_oam_and_not_on_the_stack() {
    // NOP M1, PUSH BC: fetch M2, idle M3, B at M4 (byte 2), C at M5 (byte 3).
    // The source is WRAM, so OAM gets the AND: 82 & B6 and 83 & 6D.
    let system = run_in_hram(0xC0, &[0x00, 0xC5]);
    assert_eq!(system.cpu_snapshot().sp, 0xD0FE, "SP moves as usual");
    assert_eq!(system.memory.read(0xD0FF), 0x11);
    assert_eq!(system.memory.read(0xD0FE), 0x11);
    let expected = [0x80, 0x81, 0x82 & 0xB6, 0x83 & 0x6D, 0x84];
    for (index, want) in (0u16..).zip(expected) {
        assert_eq!(system.memory.read(OAM + index), want, "OAM {index}");
    }
    // From VRAM the push lands on the stack and OAM holds the copy.
    let system = run_in_hram(0x80, &[0x00, 0xC5]);
    assert_eq!(system.memory.read(0xD0FF), 0xB6);
    assert_eq!(system.memory.read(0xD0FE), 0x6D);
    assert_eq!(system.memory.read(OAM + 2), 0x82);
}
