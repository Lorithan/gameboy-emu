//! #93 C4: headless smoke checks for the pinned MBC1 software
//! (tests/fixtures/mbc1-software.json). Run tests/scripts/run-mbc1-software.ps1,
//! which checks the hashes first.
//!
//! The save checks come from the game's own source at the pinned commit
//! (main.c `initRAM`, ram.c and ram.h), not from this emulator's output: on
//! boot the game enables RAM, selects RAM bank 0 and looks for the signature
//! "TOBUTOBU" at offset 120. Without it, the game zeroes bytes 0-63, writes the
//! signature and sets byte 58 (the dash counter) to 1: 64 + 8 + 1 = 73 writes.
//! With it, the game only reads. It then disables RAM.

use std::{
    collections::{HashSet, hash_map::DefaultHasher},
    env, fs,
    hash::Hasher,
    path::PathBuf,
};

use gameboy_emu::{
    memory::{Button, Cartridge},
    system::{MachineStep, System},
};

/// One LCD frame of M-cycles, as the frontend runs them.
const MCYCLES_PER_FRAME: u32 = 17_556;

const TOBU: &str = "tobutobugirl/tobu.gb";
const RAM_LEN: usize = 0x2000;
const SIGNATURE_AT: usize = 120;
const SIGNATURE: &[u8; 8] = b"TOBUTOBU";
const DASH_COUNTER_AT: usize = 58;

fn root() -> PathBuf {
    env::var_os("MBC1_SOFTWARE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-roms"))
}

fn cartridge(relative: &str) -> Cartridge {
    let path = root().join(relative);
    let rom = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Cartridge::from_bytes(&rom).unwrap()
}

struct Run {
    system: System,
    /// Hashes of every distinct published frame that is not one flat shade.
    pictures: HashSet<u64>,
}

impl Run {
    fn new(cartridge: Cartridge) -> Self {
        Self {
            system: System::new(cartridge),
            pictures: HashSet::new(),
        }
    }

    /// Run `frames` frames like the frontend, recording each new picture.
    fn frames(&mut self, frames: u32) {
        for _ in 0..frames {
            let published = self.system.frames_completed();
            for _ in 0..MCYCLES_PER_FRAME {
                match self.system.step_machine_cycle() {
                    Ok(MachineStep::Cycle(_)) => {}
                    Ok(MachineStep::Stopped) => break,
                    Err(error) => panic!("core error: {error}"),
                }
            }
            if let Some(fault) = self.system.cpu_fault() {
                panic!("the game crashed: {fault}");
            }
            if self.system.frames_completed() != published {
                let pixels = self.system.frame().pixels();
                if pixels.iter().any(|&shade| shade != pixels[0]) {
                    let mut hasher = DefaultHasher::new();
                    for &shade in pixels {
                        hasher.write_u8(shade as u8);
                    }
                    self.pictures.insert(hasher.finish());
                }
            }
        }
    }

    fn hold(&mut self, button: Button, frames: u32) {
        self.system.set_button(button, true);
        self.frames(frames);
        self.system.set_button(button, false);
    }
}

/// What `initRAM` leaves in RAM that started as all zeros.
fn initialised_save() -> Vec<u8> {
    let mut ram = vec![0; RAM_LEN];
    ram[SIGNATURE_AT..SIGNATURE_AT + 8].copy_from_slice(SIGNATURE);
    ram[DASH_COUNTER_AT] = 1;
    ram
}

#[test]
#[ignore = "Requires the pinned MBC1 software; run tests/scripts/run-mbc1-software.ps1"]
fn tobutobugirl_initialises_a_fresh_save_exactly_as_its_source_says() {
    let cartridge = cartridge(TOBU);
    assert!(cartridge.has_battery());
    assert_eq!(cartridge.header().title.as_deref(), Some("TOBU"));

    let mut run = Run::new(cartridge);
    run.frames(600);
    let ram = run.system.cartridge();
    println!(
        "fresh boot: {} RAM writes, {} frames published, {} distinct pictures",
        ram.ram_writes(),
        run.system.frames_completed(),
        run.pictures.len()
    );
    assert!(
        ram.ram() == initialised_save().as_slice(),
        "RAM differs from initRAM's layout; non-zero bytes: {:?}",
        ram.ram()
            .iter()
            .enumerate()
            .filter(|(_, b)| **b != 0)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        ram.ram_writes(),
        73,
        "64 cleared + 8 signature + 1 dash counter"
    );
}

#[test]
#[ignore = "Requires the pinned MBC1 software; run tests/scripts/run-mbc1-software.ps1"]
fn tobutobugirl_keeps_an_existing_save_without_writing_it() {
    // A save with the signature, a level 1 record and the dash counter off.
    let mut save = initialised_save();
    save[0] = 0x2A; // level 1, first record: seconds
    save[1] = 0x63; // level 1, first record: score
    save[DASH_COUNTER_AT] = 0;

    let mut cartridge = cartridge(TOBU);
    cartridge.load_ram(&save).expect("8 KiB save");
    let mut run = Run::new(cartridge);
    run.frames(600);
    let ram = run.system.cartridge();
    assert!(ram.ram() == save.as_slice(), "the existing save changed");
    assert_eq!(ram.ram_writes(), 0, "a valid save is only read");
}

#[test]
#[ignore = "Requires the pinned MBC1 software; run tests/scripts/run-mbc1-software.ps1"]
fn tobutobugirl_boots_through_its_banks_draws_and_reacts_to_start() {
    let mut run = Run::new(cartridge(TOBU));
    run.frames(600);
    let pictures_after_boot = run.pictures.len();
    println!(
        "after 600 frames: {} published, {pictures_after_boot} distinct pictures",
        run.system.frames_completed()
    );
    assert!(
        pictures_after_boot >= 2,
        "the logos and title need banked data"
    );

    // The title screen animates by itself, so "a new picture" proves nothing.
    // Compare against identical runs that never press Start: the runs are
    // deterministic, so any picture only the pressed run shows came from Start.
    let mut idle = Run::new(cartridge(TOBU));
    idle.frames(600);
    let mut idle_again = Run::new(cartridge(TOBU));
    idle_again.frames(600);
    for _ in 0..3 {
        run.hold(Button::Start, 10);
        run.frames(90);
        idle.frames(100);
        idle_again.frames(100);
    }
    assert!(
        idle.pictures == idle_again.pictures
            && idle.system.frame().pixels() == idle_again.system.frame().pixels(),
        "two runs without input differ, so the comparison means nothing"
    );
    let only_pressed = run.pictures.difference(&idle.pictures).count();
    println!(
        "after three Start presses: {} distinct pictures, {only_pressed} never seen without input",
        run.pictures.len()
    );
    assert!(only_pressed > 0, "Start changed nothing on screen");
    assert!(
        run.system.frame().pixels() != idle.system.frame().pixels(),
        "the pressed and unpressed runs end on the same picture"
    );
}
