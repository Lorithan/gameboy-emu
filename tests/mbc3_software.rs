//! #95 G1: headless smoke checks for the pinned MBC3 software
//! (tests/fixtures/mbc3-software.json). Run tests/scripts/run-mbc3-software.ps1,
//! which checks the hashes first.
//!
//! The save checks come from Adjustris's own source at the pinned commit, not
//! from this emulator's output. At boot, `InitSRAM` (src/init.asm) selects RAM
//! bank 0, enables RAM and compares the 4-byte `SaveID` at A000 with
//! `SaveRef` = 12 81 17 01 (src/main.asm). If they differ, it writes:
//! - `SaveRef` to A000-A003;
//! - `$80` to the 152 bytes of `SavedScores` (A004-A09B);
//! - four copies of the 9-byte `Null_Piece_Set` = FE 01 80 00 01 02 02 02 02
//!   (src/room_editor/room_editor.asm) to A09C-A0BF;
//! - the terminator `$FD` to A0C0.
//!
//! That is 4 + 152 + 36 + 1 = 193 writes, each byte once (`mem_Set` and
//! `mem_Copy` in src/engine/memory.asm). If they match, it writes nothing.
//! Either way it then disables RAM. SRAM is written again only by
//! `SaveHiScore` after a finished game, never on the title screen.

use std::{env, fs, path::PathBuf};

use gameboy_emu::{
    memory::{Cartridge, CartridgeKind, RamSize},
    system::{MachineStep, System},
};

/// One LCD frame of M-cycles, as the frontend runs them.
const MCYCLES_PER_FRAME: u32 = 17_556;

const ADJUSTRIS: &str = "adjustris/adjustris.gb";
const RAM_LEN: usize = 0x2000;
const SAVE_REF: [u8; 4] = [0x12, 0x81, 0x17, 0x01];
const NULL_PIECE_SET: [u8; 9] = [0xFE, 0x01, 0x80, 0x00, 0x01, 0x02, 0x02, 0x02, 0x02];
/// Bytes `InitSRAM` writes: A000-A0C0.
const INITIALISED: usize = 0xC1;
const INIT_WRITES: u64 = 4 + 152 + 4 * 9 + 1;

fn root() -> PathBuf {
    env::var_os("MBC3_SOFTWARE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-roms"))
}

fn adjustris() -> Cartridge {
    let path = root().join(ADJUSTRIS);
    let rom = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Cartridge::from_bytes(&rom).unwrap()
}

/// Runs `frames` frames like the frontend, without input.
fn run(system: &mut System, frames: u32) {
    for _ in 0..frames {
        for _ in 0..MCYCLES_PER_FRAME {
            match system.step_machine_cycle() {
                Ok(MachineStep::Cycle(_)) => {}
                Ok(MachineStep::Stopped) => break,
                Err(error) => panic!("core error: {error}"),
            }
        }
        if let Some(fault) = system.cpu_fault() {
            panic!("the game crashed: {fault}");
        }
    }
}

/// What `InitSRAM` leaves in A000-A0C0, from the source.
fn initialised_area() -> Vec<u8> {
    let mut area = Vec::with_capacity(INITIALISED);
    area.extend_from_slice(&SAVE_REF);
    area.extend_from_slice(&[0x80; 152]);
    for _ in 0..4 {
        area.extend_from_slice(&NULL_PIECE_SET);
    }
    area.push(0xFD);
    assert_eq!(area.len(), INITIALISED);
    area
}

fn differences(actual: &[u8], expected: &[u8]) -> Vec<(usize, u8, u8)> {
    actual
        .iter()
        .zip(expected)
        .enumerate()
        .filter(|(_, (a, e))| a != e)
        .map(|(index, (&a, &e))| (index, a, e))
        .take(16)
        .collect()
}

#[test]
#[ignore = "Requires the pinned MBC3 software; run tests/scripts/run-mbc3-software.ps1"]
fn adjustris_initialises_a_fresh_save_exactly_as_its_source_says() {
    let cartridge = adjustris();
    assert_eq!(
        cartridge.header().kind,
        CartridgeKind::Mbc3 {
            ram: RamSize::Kib8,
            battery: true,
            timer: false,
        }
    );
    assert!(cartridge.has_battery());
    assert_eq!(cartridge.header().title.as_deref(), Some("ADJUSTRIS V1.1"));

    let mut system = System::new(cartridge);
    run(&mut system, 600);
    let cartridge = system.cartridge();
    println!(
        "fresh boot: {} RAM writes, {} frames published",
        cartridge.ram_writes(),
        system.frames_completed()
    );

    let mut expected = vec![0; RAM_LEN];
    expected[..INITIALISED].copy_from_slice(&initialised_area());
    assert!(
        cartridge.ram() == expected.as_slice(),
        "RAM differs from InitSRAM's layout (offset, actual, expected): {:02X?}",
        differences(cartridge.ram(), &expected)
    );
    assert_eq!(
        cartridge.ram_writes(),
        INIT_WRITES,
        "4 SaveID + 152 scores + 36 piece sets + 1 terminator"
    );
}

#[test]
#[ignore = "Requires the pinned MBC3 software; run tests/scripts/run-mbc3-software.ps1"]
fn adjustris_keeps_an_existing_save_without_writing_it() {
    // A valid save with a first-place score of 001234 for set 1 and data
    // beyond the initialised area; none of it may change.
    let mut save: Vec<u8> = (0..RAM_LEN).map(|i| (i % 251) as u8 ^ 0x3C).collect();
    save[..INITIALISED].copy_from_slice(&initialised_area());
    save[5..11].copy_from_slice(&[0, 0, 1, 2, 3, 4]);

    let mut cartridge = adjustris();
    cartridge.load_ram(&save).expect("8 KiB save");
    let mut system = System::new(cartridge);
    run(&mut system, 600);
    let cartridge = system.cartridge();
    println!("existing save: {} RAM writes", cartridge.ram_writes());
    assert!(
        cartridge.ram() == save.as_slice(),
        "the save changed (offset, actual, expected): {:02X?}",
        differences(cartridge.ram(), &save)
    );
    assert_eq!(cartridge.ram_writes(), 0);
}

#[test]
#[ignore = "Requires the pinned MBC3 software; run tests/scripts/run-mbc3-software.ps1"]
fn adjustris_reinitialises_a_save_whose_id_differs_and_leaves_the_rest() {
    // Only the last SaveID byte is wrong, so the game must read all four
    // bytes back through the mapper to notice. Bytes after A0C0 are not
    // part of InitSRAM and keep their values.
    let mut save = vec![0x5A; RAM_LEN];
    save[..4].copy_from_slice(&[0x12, 0x81, 0x17, 0x02]);

    let mut cartridge = adjustris();
    cartridge.load_ram(&save).expect("8 KiB save");
    let mut system = System::new(cartridge);
    run(&mut system, 600);
    let cartridge = system.cartridge();
    println!("foreign save: {} RAM writes", cartridge.ram_writes());

    let mut expected = save.clone();
    expected[..INITIALISED].copy_from_slice(&initialised_area());
    assert!(
        cartridge.ram() == expected.as_slice(),
        "(offset, actual, expected): {:02X?}",
        differences(cartridge.ram(), &expected)
    );
    assert_eq!(cartridge.ram_writes(), INIT_WRITES);
}
