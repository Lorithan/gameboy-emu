//! #128: Gambatte's OAM DMA ROMs (docs/tasks/ACCURACY.md). The ROMs are not
//! in the repository: tests/scripts/run-gambatte-oamdma.ps1 checks their
//! SHA-256 against tests/fixtures/gambatte-oamdma.json and then runs the
//! ignored test here. A missing ROM fails; it is never a skipped pass.

// The breakpoint watcher there is not used here.
#[allow(dead_code)]
#[path = "support/screen_roms.rs"]
mod screen_roms;

use std::{fs, path::PathBuf};

use gameboy_emu::{
    memory::Cartridge,
    system::{MachineStep, System},
};
use screen_roms::{clear_colour_only, expected_digits, glyphs, read_digits};

const MANIFEST: &str = include_str!("fixtures/gambatte-oamdma.json");
/// Gambatte's runner shows a ROM 15 frames, plus the one in progress.
const MCYCLES: u64 = 16 * 17_556;

/// The `file` of every entry, one entry to a line.
fn files(section: &str) -> Vec<&str> {
    section
        .lines()
        .filter_map(|line| line.split_once("\"file\": \"")?.1.split('"').next())
        .collect()
}

/// What the ROM shows, or how it stopped, if it isn't the expected result.
fn failure(file: &str) -> Option<String> {
    let root = std::env::var_os("GAMBATTE_OAMDMA_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-roms"));
    let mut rom = fs::read(root.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"));
    clear_colour_only(&mut rom);
    let stem = file.rsplit('/').next().unwrap().split('.').next().unwrap();
    let want = expected_digits(stem).expect("a screen test with a DMG result");
    let mut system = System::new(Cartridge::from_bytes(&rom).expect("valid cartridge"));
    for _ in 0..MCYCLES {
        match system.step_machine_cycle() {
            Ok(MachineStep::Cycle(_)) => {}
            other => return Some(format!("{other:?}")),
        }
    }
    let frame = system.frame();
    let shown = read_digits(|x, y| frame.pixel(x, y), &glyphs(&rom));
    (!shown.starts_with(&want)).then(|| format!("shows {shown:?}, expects {want:?}"))
}

#[test]
#[ignore = "Requires the pinned Gambatte ROMs; run tests/scripts/run-gambatte-oamdma.ps1"]
fn gambatte_oamdma() {
    let (passing, known) = MANIFEST
        .split_once("\"known_failures\"")
        .expect("both lists");
    let (passing, known) = (files(passing), files(known));
    assert_eq!((passing.len(), known.len()), (376, 17), "manifest entries");

    for file in &known {
        match failure(file) {
            Some(detail) => println!("known failure {file}: {detail}"),
            None => println!("NOW PASSES {file}: move it to the manifest's fixtures"),
        }
    }
    let failures: Vec<String> = passing
        .iter()
        .filter_map(|file| Some(format!("{file}: {}", failure(file)?)))
        .collect();
    println!(
        "{} of {} pass",
        passing.len() - failures.len(),
        passing.len()
    );
    assert!(failures.is_empty(), "failed: {failures:#?}");
}
