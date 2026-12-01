#[path = "support/steps.rs"]
mod step_support;
use gameboy_emu::system::{CycleTrace, MachineStep};
use step_support::expect_cycle;

#[path = "support/outcomes.rs"]
mod outcome_support;
use gameboy_emu::cpu::CycleOutcome as InstructionCycleOutcome;
use outcome_support::instruction_complete;

use gameboy_emu::memory::{
    Bus, Cartridge, CartridgeError, CartridgeKind, CgbSupport, Header, RamSize, RomSize,
};
use gameboy_emu::{cpu::CpuSnapshot, system::System};

#[test]
fn the_header_is_public_and_a_copy_does_not_change_the_cartridge() {
    let mut rom = vec![0; 32_768];
    rom[0x014D] = 0xE7;
    let cartridge = Cartridge::from_bytes(&rom).expect("valid synthetic ROM");

    // Integration tests exercise the library as an external consumer.
    let header: &Header = cartridge.header();
    assert_eq!(header.kind, CartridgeKind::RomOnly);
    assert_eq!(header.rom_size, RomSize::from_code(0).unwrap());
    assert_eq!(header.rom_size.bytes(), 32_768);
    assert_eq!(header.cgb, CgbSupport::DmgOnly);
    assert_eq!(header.title, None);
    assert_eq!(RamSize::from_code(0).unwrap(), RamSize::None);

    let mut copy = header.clone();
    copy.title = Some("CHANGED".into());
    copy.kind = CartridgeKind::Mbc1 {
        ram: RamSize::Kib8,
        battery: true,
    };
    assert_eq!(cartridge.header().title, None);
    assert_eq!(cartridge.header().kind, CartridgeKind::RomOnly);
    assert_eq!(cartridge.rom(), rom.as_slice());

    // Errors are public and nameable too.
    let error: CartridgeError = Cartridge::from_bytes(&rom[..100]).unwrap_err();
    assert!(matches!(error, CartridgeError::IncompleteHeader { .. }));
}

/// #95 G1: the MBC3 kind is public and nameable, with its three fields.
#[test]
fn an_mbc3_header_is_public() {
    let mut rom = vec![0; 32_768];
    rom[0x0147] = 0x13;
    rom[0x0149] = 0x03;
    let sum: i32 = rom[0x0134..=0x014C].iter().map(|&b| i32::from(b)).sum();
    rom[0x014D] = (-sum - 25).rem_euclid(256) as u8;
    let cartridge = Cartridge::from_bytes(&rom).expect("MBC3+RAM+BATTERY");
    assert_eq!(
        cartridge.header().kind,
        CartridgeKind::Mbc3 {
            ram: RamSize::Kib32,
            battery: true,
            timer: false,
        }
    );
    assert!(cartridge.has_battery());
    assert_eq!(cartridge.ram().len(), 32 * 1024);
}

#[test]
fn an_mbc5_header_and_the_large_sizes_are_public() {
    let mut rom = vec![0; 32_768];
    rom[0x0147] = 0x1B;
    rom[0x0149] = 0x04;
    let sum: i32 = rom[0x0134..=0x014C].iter().map(|&b| i32::from(b)).sum();
    rom[0x014D] = (-sum - 25).rem_euclid(256) as u8;
    let cartridge = Cartridge::from_bytes(&rom).expect("MBC5+RAM+BATTERY");
    assert_eq!(
        cartridge.header().kind,
        CartridgeKind::Mbc5 {
            ram: RamSize::Kib128,
            battery: true,
        }
    );
    assert!(cartridge.has_battery());
    assert_eq!(cartridge.ram().len(), 128 * 1024);
    assert_eq!(RamSize::from_code(0x05).unwrap(), RamSize::Kib64);
    assert_eq!(RomSize::from_code(0x07).unwrap(), RomSize::Mib4);
    assert_eq!(RomSize::from_code(0x08).unwrap(), RomSize::Mib8);
}

#[test]
fn public_bus_api_routes_rom_and_work_ram() {
    let mut rom = vec![0; 32_768];
    rom[0x014D] = 0xE7;
    rom[0x7FFF] = 0x35;
    let cartridge = Cartridge::from_bytes(&rom).expect("valid synthetic ROM");
    let mut bus = Bus::new(cartridge);

    assert_eq!(bus.read(0x014D), 0xE7);
    assert_eq!(bus.read(0x7FFF), 0x35);
    bus.write(0x7FFF, 0x76);
    assert_eq!(bus.read(0x7FFF), 0x35);
    bus.write(0xC123, 0xA5);
    assert_eq!(bus.read(0xE123), 0xA5);
    bus.write(0xE123, 0x5A);
    assert_eq!(bus.read(0xC123), 0x5A);
    assert_eq!(bus.read(0x8000), 0);
}

#[test]
fn public_system_snapshot_reports_both_dmg_startup_profiles() {
    for (title_byte, checksum, af) in [(0xE7, 0, 0x0180), (0, 0xE7, 0x01B0)] {
        let mut rom = vec![0; 32_768];
        rom[0x0134] = title_byte;
        rom[0x014D] = checksum;
        let system = System::new(Cartridge::from_bytes(&rom).expect("valid synthetic ROM"));
        let expected = CpuSnapshot {
            af,
            bc: 0x0013,
            de: 0x00D8,
            hl: 0x014D,
            pc: 0x0100,
            sp: 0xFFFE,
        };
        assert_eq!(system.cpu_snapshot(), expected);
        assert_eq!(system.cpu_snapshot(), expected);
    }
}

#[test]
fn changing_public_cpu_snapshot_cannot_change_system_state() {
    let mut rom = vec![0; 32_768];
    rom[0x014D] = 0xE7;
    let system = System::new(Cartridge::from_bytes(&rom).expect("valid synthetic ROM"));
    let original = system.cpu_snapshot();
    let mut changed = original;
    changed.af = 0xFFFF;
    changed.bc = 0xFFFF;
    changed.de = 0xFFFF;
    changed.hl = 0xFFFF;
    changed.pc = 0xFFFF;
    changed.sp = 0xFFFF;
    assert_ne!(changed, original);
    assert_eq!(system.cpu_snapshot(), original);
}

fn program_system(program: &[u8]) -> System {
    let mut rom = vec![0; 32_768];
    rom[0x014D] = 0xE7;
    rom[0x0100..0x0100 + program.len()].copy_from_slice(program);
    System::new(Cartridge::from_bytes(&rom).expect("valid synthetic program"))
}

#[test]
fn public_machine_steps_advance_one_cycle_at_a_time() {
    let mut system = program_system(&[0x00, 0x3E, 0x42, 0x00]);
    let initial = system.cpu_snapshot();
    for (pc, ticks, a, read_value, complete) in [
        (0x0101, 4, 0x01, 0x00, true),
        (0x0102, 8, 0x01, 0x3E, false),
        (0x0103, 12, 0x42, 0x42, true),
        (0x0104, 16, 0x42, 0x00, true),
    ] {
        let trace = system
            .step_machine_cycle()
            .map(expect_cycle)
            .expect("supported cycle");
        assert_eq!(trace.record.tick_before, ticks - 4);
        assert_eq!(trace.record.tick_after, ticks);
        assert_eq!(trace.record.read_value, Some(read_value));
        assert_eq!(instruction_complete(trace.outcome), complete);
        assert!(
            matches!(trace.record.action, gameboy_emu::cpu::CycleAction::Read { addr } if addr == pc - 1)
        );
        assert_eq!(system.elapsed_ticks(), ticks);
        let mut expected = initial;
        expected.pc = pc;
        expected.af = a << 8 | (initial.af & 0xFF);
        assert_eq!(system.cpu_snapshot(), expected);
    }
}

#[test]
fn unsupported_fetch_consumes_time_but_subsequent_faults_do_not() {
    use gameboy_emu::cpu::CpuError;
    use gameboy_emu::system::SystemError;

    let mut system = program_system(&[0x00, 0xD3]);
    system.step_machine_cycle().map(expect_cycle).expect("NOP");
    assert!(matches!(
        system.step_machine_cycle().map(expect_cycle),
        Err(SystemError::CpuCompletionError(
            CpuError::UnsupportedOpcode(_),
            _
        ))
    ));
    assert_eq!(system.elapsed_ticks(), 8);
    assert_eq!(system.cpu_snapshot().pc, 0x0102);
    let faulted = system.cpu_snapshot();
    for _ in 0..3 {
        assert!(matches!(
            system.step_machine_cycle().map(expect_cycle),
            Err(SystemError::CpuRequestError(CpuError::UnsupportedOpcode(_)))
        ));
        assert_eq!(system.elapsed_ticks(), 8);
        assert_eq!(system.cpu_snapshot(), faulted);
    }
}

/// #92 C3: a frontend loads a save before building the System, then reads
/// the RAM, the write count and the header back through `System::cartridge`.
#[test]
fn a_frontend_can_load_a_save_and_read_ram_back_through_the_system() {
    use gameboy_emu::memory::RamLengthError;

    let mut rom = vec![0; 32_768];
    rom[0x0134..0x013C].copy_from_slice(b"SAVETEST");
    rom[0x0147] = 0x03; // MBC1+RAM+BATTERY
    rom[0x0149] = 0x02; // 8 KiB RAM
    let sum: i32 = rom[0x0134..=0x014C].iter().map(|&b| i32::from(b)).sum();
    rom[0x014D] = (-sum - 25).rem_euclid(256) as u8;
    rom[0x0100..0x0103].copy_from_slice(&[0xC3, 0x50, 0x01]); // JP 0150
    rom[0x0150..0x015F].copy_from_slice(&[
        0x3E, 0x0A, 0xEA, 0x00, 0x00, // LD A,0A; LD (0000),A: RAM on
        0x3E, 0x5A, 0xEA, 0x00, 0xA0, // LD A,5A; LD (A000),A
        0x3E, 0xA5, 0xEA, 0xFF, 0xBF, // LD A,A5; LD (BFFF),A
    ]);
    rom[0x015F..0x0161].copy_from_slice(&[0x18, 0xFE]); // JR -2

    let mut cartridge = Cartridge::from_bytes(&rom).expect("valid MBC1 program");
    assert!(cartridge.has_battery());
    let error: RamLengthError = cartridge.load_ram(&[0; 3]).unwrap_err();
    assert_eq!(
        error,
        RamLengthError {
            actual: 3,
            expected: 0x2000
        }
    );
    let save: Vec<u8> = (0..0x2000).map(|i| (i % 251) as u8).collect();
    cartridge.load_ram(&save).expect("exact-size save");

    let mut system = System::new(cartridge);
    assert!(system.cartridge().ram() == save.as_slice());
    assert_eq!(system.cartridge().ram_writes(), 0);
    for _ in 0..7 {
        system.step_instruction(16).expect("synthetic program runs");
    }

    let cartridge = system.cartridge();
    let mut expected = save.clone();
    expected[0x0000] = 0x5A;
    expected[0x1FFF] = 0xA5;
    assert!(cartridge.ram() == expected.as_slice());
    assert_eq!(cartridge.ram_writes(), 2);
    assert_eq!(cartridge.header().title.as_deref(), Some("SAVETEST"));
}
