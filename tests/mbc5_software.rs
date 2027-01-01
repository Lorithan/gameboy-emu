//! #96 G2: headless smoke checks for the pinned MBC5 software
//! (tests/fixtures/mbc5-software.json). Run tests/scripts/run-mbc5-software.ps1,
//! which checks the hashes first.
//!
//! The save checks come from Renegade Rush's own source at the pinned tag, not
//! from this emulator's output. At boot, `EntryPoint` (src/mainmenu.asm) calls
//! `loadGameSave` with C = 0 (src/saving.asm). It writes 0A to RAMG and 00 to
//! RAMB, then compares the 12-byte `SaveVerifyString` "RNGDRUSHSAVE" with
//! A000-A00B. If they differ, `initialiseSaveRAM` copies the string to
//! A000-A00B and the 11-byte `SramInitialState` to A00C-A016:
//! - money 00 00;
//! - audio flags 03;
//! - best distance 00 00 00;
//! - selected car 00;
//! - car 0 unlocked (01), then `DS NUM_PLAYER_CARS, 0` with NUM_PLAYER_CARS = 3
//!   (src/include/spriteallocation.inc). That is one byte more than the
//!   three-byte `CarLockStateArraySRAM`, so A016 is written too.
//!
//! That is 12 + 11 = 23 writes, each byte once (`memcpyFast` in
//! src/header.asm). If the string matches, it only reads. Either way it writes
//! 00 to RAMG. SRAM is written again only by `saveGame`, from the settings
//! menu, the garage and the end of a run, never on the title screen.
//!
//! The title screen plays music: every frame `updateAudio` (src/audio.asm)
//! switches ROMB0 to the sound-effect bank and then to the music bank, and
//! calls code there. The ROM is 64 KiB, so this exercises banks 1-3 only.

use std::{
    collections::{HashSet, hash_map::DefaultHasher},
    env, fs,
    hash::Hasher,
    path::PathBuf,
};

use gameboy_emu::{
    memory::{Cartridge, CartridgeKind, RamSize},
    system::{MachineStep, System},
};

/// One LCD frame of M-cycles, as the frontend runs them.
const MCYCLES_PER_FRAME: u32 = 17_556;

const RENEGADE_RUSH: &str = "renegade-rush/RenegadeRush.gb";
const RAM_LEN: usize = 0x2000;
const VERIFY_STRING: &[u8; 12] = b"RNGDRUSHSAVE";
const INITIAL_STATE: [u8; 11] = [
    0x00, 0x00, // money
    0x03, // audio flags
    0x00, 0x00, 0x00, // best distance
    0x00, // selected car
    0x01, 0x00, 0x00, 0x00, // car 0 unlocked, then NUM_PLAYER_CARS zeros
];
/// Bytes `initialiseSaveRAM` writes: A000-A016.
const INITIALISED: usize = 23;
const INIT_WRITES: u64 = 23;

fn root() -> PathBuf {
    env::var_os("MBC5_SOFTWARE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-roms"))
}

fn renegade_rush() -> Cartridge {
    let path = root().join(RENEGADE_RUSH);
    let rom = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Cartridge::from_bytes(&rom).unwrap()
}

/// Runs `frames` frames like the frontend, without input, and returns the
/// number of distinct published pictures that are not one flat shade.
fn run(system: &mut System, frames: u32) -> usize {
    let mut pictures = HashSet::new();
    for _ in 0..frames {
        let published = system.frames_completed();
        for _ in 0..MCYCLES_PER_FRAME {
            match system.step_machine_cycle() {
                Ok(MachineStep::Cycle(_)) => {}
                Ok(MachineStep::Stopped) => panic!("the game stopped the CPU"),
                Err(error) => panic!("core error: {error}"),
            }
        }
        if let Some(fault) = system.cpu_fault() {
            panic!("the game crashed: {fault}");
        }
        if system.frames_completed() != published {
            let pixels = system.frame().pixels();
            if pixels.iter().any(|&shade| shade != pixels[0]) {
                let mut hasher = DefaultHasher::new();
                for &shade in pixels {
                    hasher.write_u8(shade as u8);
                }
                pictures.insert(hasher.finish());
            }
        }
    }
    pictures.len()
}

/// What `initialiseSaveRAM` leaves in A000-A016, from the source.
fn initialised_area() -> Vec<u8> {
    let mut area = VERIFY_STRING.to_vec();
    area.extend_from_slice(&INITIAL_STATE);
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
#[ignore = "Requires the pinned MBC5 software; run tests/scripts/run-mbc5-software.ps1"]
fn renegade_rush_initialises_a_fresh_save_exactly_as_its_source_says() {
    let cartridge = renegade_rush();
    assert_eq!(
        cartridge.header().kind,
        CartridgeKind::Mbc5 {
            ram: RamSize::Kib8,
            battery: true,
        }
    );
    assert!(cartridge.has_battery());
    assert_eq!(cartridge.header().title.as_deref(), Some("RENEGADERUSH"));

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
        "RAM differs from initialiseSaveRAM's layout (offset, actual, expected): {:02X?}",
        differences(cartridge.ram(), &expected)
    );
    assert_eq!(
        cartridge.ram_writes(),
        INIT_WRITES,
        "12 verify-string bytes + 11 initial-state bytes"
    );
}

#[test]
#[ignore = "Requires the pinned MBC5 software; run tests/scripts/run-mbc5-software.ps1"]
fn renegade_rush_keeps_an_existing_save_without_writing_it() {
    // A valid save with money, a best distance, a second car unlocked and
    // data beyond the initialised area; none of it may change.
    let mut save: Vec<u8> = (0..RAM_LEN).map(|i| (i % 251) as u8 ^ 0x3C).collect();
    save[..INITIALISED].copy_from_slice(&initialised_area());
    save[12..14].copy_from_slice(&[0x34, 0x12]);
    save[15..18].copy_from_slice(&[0x07, 0x05, 0x00]);
    save[20] = 0x01;

    let mut cartridge = renegade_rush();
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
#[ignore = "Requires the pinned MBC5 software; run tests/scripts/run-mbc5-software.ps1"]
fn renegade_rush_reinitialises_a_save_whose_string_differs_and_leaves_the_rest() {
    // Only the last verify-string byte is wrong, so the game must read all
    // twelve back through the mapper to notice. Bytes after A016 are not part
    // of initialiseSaveRAM and keep their values.
    let mut save = vec![0x5A; RAM_LEN];
    save[..12].copy_from_slice(b"RNGDRUSHSAVF");

    let mut cartridge = renegade_rush();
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

#[test]
#[ignore = "Requires the pinned MBC5 software; run tests/scripts/run-mbc5-software.ps1"]
fn renegade_rush_keeps_running_banked_title_code() {
    // The title loop calls updateAudio every frame, which runs code in the
    // sound-effect and music banks. If ROMB0 is not honoured, those calls land
    // in the wrong bank. The flashing "Press Start" text needs the loop to keep
    // running, so at least two distinct pictures must appear.
    let mut system = System::new(renegade_rush());
    let pictures = run(&mut system, 600);
    println!(
        "title screen: {} frames published, {pictures} distinct pictures",
        system.frames_completed()
    );
    assert!(pictures >= 2, "only {pictures} distinct pictures");
    assert_eq!(
        system.cartridge().ram_writes(),
        INIT_WRITES,
        "no further saves"
    );
}
