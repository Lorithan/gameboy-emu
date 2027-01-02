//! #129: ROMs that time interrupts from HALT (docs/tasks/ACCURACY.md). The
//! ROMs are not in the repository: tests/scripts/run-halt-timing.ps1 checks
//! their SHA-256 against tests/fixtures/halt-timing.json and then runs the
//! ignored test here. A missing ROM fails; it is never a skipped pass.
//! #126's STAT timing ROMs run the same way, from run-stat-timing.ps1 and
//! tests/fixtures/stat-timing.json.

// The breakpoint watcher there is not used here.
#[allow(dead_code)]
#[path = "support/screen_roms.rs"]
mod screen_roms;

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

use gameboy_emu::{
    cpu::{CycleAction, OpcodeEncoding},
    memory::Cartridge,
    system::{MachineStep, System},
};
use screen_roms::{clear_colour_only, expected_digits, glyphs, read_digits};

const HALT: &str = include_str!("fixtures/halt-timing.json");
const STAT: &str = include_str!("fixtures/stat-timing.json");
/// Gambatte's runner shows a ROM 15 frames, plus the one in progress.
/// GBMicrotest's report well within that.
const MCYCLES: u64 = 16 * 17_556;
/// Mooneye's report once their result is on screen.
const MOONEYE_MCYCLES: u64 = 120 * 17_556;
/// Mooneye's sign of success in B, C, D, E, H and L.
const FIBONACCI: [u16; 3] = [0x0305, 0x080D, 0x1522];

/// The `file` of every entry, one entry to a line.
fn files(manifest: &'static str) -> Vec<&'static str> {
    manifest
        .lines()
        .filter_map(|line| line.split_once("\"file\": \"")?.1.split('"').next())
        .collect()
}

/// What the ROM reports, or how it stopped, if it isn't the expected result.
fn failure(file: &str) -> Option<String> {
    let root = std::env::var_os("HALT_TIMING_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-roms"));
    let mut rom = fs::read(root.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"));
    let (suite, name) = file.split_once('/').expect("a suite's folder");
    if suite == "gambatte" {
        clear_colour_only(&mut rom);
    }
    let mut system = System::new(Cartridge::from_bytes(&rom).expect("valid cartridge"));
    let mut reported = None;
    let mcycles = if suite == "mooneye-wilbertpol" {
        MOONEYE_MCYCLES
    } else {
        MCYCLES
    };
    for _ in 0..mcycles {
        match system.step_machine_cycle() {
            Ok(MachineStep::Cycle(trace)) => {
                if let CycleAction::Write {
                    addr: 0xFF82,
                    value,
                } = trace.record.action
                {
                    reported = Some(value);
                }
            }
            other => return Some(format!("{other:?}")),
        }
    }
    match suite {
        "gambatte" => {
            let stem = name.rsplit('/').next().unwrap().split('.').next().unwrap();
            let want = expected_digits(stem).expect("a screen test with a DMG result");
            let frame = system.frame();
            let shown = read_digits(|x, y| frame.pixel(x, y), &glyphs(&rom));
            (!shown.starts_with(&want)).then(|| format!("shows {shown:?}, expects {want:?}"))
        }
        "gbmicrotest" => {
            (reported != Some(1)).then(|| format!("last wrote {reported:02X?} to FF82"))
        }
        "mooneye-wilbertpol" => {
            let fault = system.cpu_fault().map(|fault| fault.opcode);
            let cpu = system.cpu_snapshot();
            let registers = [cpu.bc, cpu.de, cpu.hl];
            (fault != Some(OpcodeEncoding::Base(0xED)) || registers != FIBONACCI)
                .then(|| format!("ended with {registers:04X?}, fault {fault:?}"))
        }
        _ => panic!("{file}: no way to read its result"),
    }
}

/// Runs every ROM, across the CPU's cores.
fn run(files: &[&'static str]) {
    let next = AtomicUsize::new(0);
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    let work = || -> Vec<String> {
        std::iter::from_fn(|| files.get(next.fetch_add(1, Ordering::Relaxed)))
            .filter_map(|file| Some(format!("{file}: {}", failure(file)?)))
            .collect()
    };
    let mut failures: Vec<String> = thread::scope(|scope| {
        let handles: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("no ROM panics"))
            .collect()
    });
    failures.sort();
    println!("{} of {} pass", files.len() - failures.len(), files.len());
    assert!(failures.is_empty(), "failed: {failures:#?}");
}

#[test]
#[ignore = "Requires the pinned ROMs; run tests/scripts/run-halt-timing.ps1"]
fn halt_timing() {
    let files = files(HALT);
    assert_eq!(files.len(), 200, "manifest entries");
    run(&files);
}

#[test]
#[ignore = "Requires the pinned ROMs; run tests/scripts/run-stat-timing.ps1"]
fn stat_timing() {
    let files = files(STAT);
    assert_eq!(files.len(), 705, "manifest entries");
    run(&files);
}
