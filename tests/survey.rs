//! A13 compatibility survey (docs/tasks/AUDIO.md, "A13 decisions"). A one-off,
//! rerunnable survey of the licensed suites' DMG-applicable ROMs; it records
//! results and never gates on them. tests/scripts/run-survey.ps1 checks both
//! archives' SHA-256, extracts them, converts the reference PNGs to shade
//! files and runs the ignored test here, which writes one CSV row per ROM.
//!
//! The ROMs the gate scripts already pin (Gekkio's Mooneye ROMs, the Gambatte
//! sound screen ROMs, SameSuite's two DMG ROMs and dmg-acid2) are run too and
//! marked as gated. Every gated ROM must pass: one that does not means a
//! reader here disagrees with its gate, which fails the survey as a harness
//! error. Any other ROM's result is only recorded.

// Only `run` and its outcome are used here.
#[allow(dead_code)]
#[path = "support/rom_runner.rs"]
mod runner;
#[path = "support/screen_roms.rs"]
mod screen_roms;

use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use gameboy_emu::{
    cpu::{CpuError, CycleAction, OpcodeEncoding},
    memory::{Button, Cartridge},
    system::{MachineStep, System, SystemError},
    video::{Frame, Shade},
};
use runner::{Limits, Outcome, PASS_SIGNATURE};
use screen_roms::{Breakpoint, expected_digits, glyphs, read_digits};

const FRAME: u64 = 17_556;
/// About 9.5 s of emulated time. The longest known run is Mooneye's MBC2
/// bits_ramg, about 6.24 million M-cycles (tests/fixtures/mooneye-mbc2.json).
const CAP: u64 = 10_000_000;
/// Gambatte's runner shows a ROM 15 frames (plus the one in progress).
const GAMBATTE_MCYCLES: u64 = 16 * FRAME;
/// GBMicrotest: two frames for most, about 380 ms for is_if_set_during_ime0.
const MICROTEST_MCYCLES: u64 = 24 * FRAME;
/// Every job stops after this much wall time, whatever its cap.
const WALL_TIME: Duration = Duration::from_secs(60);

/// Pinned Mooneye ROMs whose gate is a calibration probe that accepts a
/// reported failure (docs/tasks/PPU_CALIBRATION.md): not counted as gated.
const GATE_PROBES: [&str; 2] = [
    "acceptance/ppu/hblank_ly_scx_timing-GS.gb",
    "acceptance/ppu/intr_2_mode0_timing_sprites.gb",
];

/// Mooneye model tags that include the emulated DMG (revisions A-C).
const DMG_TAGS: [&str; 5] = ["G", "GS", "dmg", "dmgABC", "dmgABCmgb"];
/// Mooneye model tags for other models.
const OTHER_TAGS: [&str; 10] = [
    "A", "C", "S", "dmg0", "mgb", "sgb", "sgb2", "cgb", "cgb0", "cgbABCDE",
];

#[derive(Debug, Clone)]
enum Check {
    /// Gekkio's Mooneye: the FF01 packet and the registers (rom_runner).
    MooneyeSerial,
    /// The first `LD B,B`, with B-L holding the Fibonacci signature.
    Registers,
    /// The wilbertpol fork's end: the CPU stops on the undefined opcode ED,
    /// with B-L holding the Fibonacci signature.
    RegistersAtEd,
    /// Gambatte's hex digits at the top left after 16 frames.
    GambatteDigits(String),
    /// Gambatte's screen after 16 frames against a reference.
    GambatteScreen(PathBuf),
    /// GBMicrotest: the last value written to FF82 is 01.
    Microtest,
    /// The screen at the first `LD B,B` against a reference.
    ScreenAtBreakpoint(PathBuf),
    /// The screen after a number of frames against a reference; with
    /// `buttons`, every button is pressed once first (tellinglys).
    ScreenAfter {
        frames: u64,
        reference: PathBuf,
        buttons: bool,
    },
    /// Applicable, but the harness has no way to read a result.
    NotRead(&'static str),
}

impl Check {
    fn label(&self) -> &'static str {
        match self {
            Check::MooneyeSerial => "mooneye-serial",
            Check::Registers => "registers-at-ld-b-b",
            Check::RegistersAtEd => "registers-at-ed",
            Check::GambatteDigits(_) => "gambatte-digits",
            Check::GambatteScreen(_) => "gambatte-screen",
            Check::Microtest => "ff82",
            Check::ScreenAtBreakpoint(_) => "screen-at-ld-b-b",
            Check::ScreenAfter { .. } => "screen-after-frames",
            Check::NotRead(_) => "not-read",
        }
    }
}

struct Job {
    suite: &'static str,
    /// The path within the suite, with `/` separators.
    name: String,
    rom: PathBuf,
    check: Check,
    gated: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Verdict {
    Pass,
    Fail(String),
    Timeout(String),
    Refused(String),
    NotRead(String),
}

impl Verdict {
    fn label(&self) -> &'static str {
        match self {
            Verdict::Pass => "pass",
            Verdict::Fail(_) => "fail",
            Verdict::Timeout(_) => "timeout",
            Verdict::Refused(_) => "refused",
            Verdict::NotRead(_) => "not-read",
        }
    }

    fn detail(&self) -> &str {
        match self {
            Verdict::Pass => "",
            Verdict::Fail(d) | Verdict::Timeout(d) | Verdict::Refused(d) | Verdict::NotRead(d) => d,
        }
    }
}

// --- Finding the ROMs ---

fn root(variable: &str, default: &str) -> PathBuf {
    env::var_os(variable)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(default))
}

/// Every file under `dir` with one of `extensions`, as paths relative to
/// `dir` with `/` separators, sorted.
fn files(dir: &Path, extensions: &[&str]) -> Vec<String> {
    fn walk(dir: &Path, base: &Path, extensions: &[&str], out: &mut Vec<String>) {
        let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for entry in entries {
            let path = entry.expect("directory entry").path();
            if path.is_dir() {
                walk(&path, base, extensions, out);
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(&e))
            {
                let relative = path.strip_prefix(base).expect("under base");
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, extensions, &mut out);
    out.sort();
    out
}

fn stem(name: &str) -> &str {
    let file = name.rsplit('/').next().unwrap();
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

/// Whether a Mooneye ROM's model tag (after its last `-`) includes the DMG.
/// A name with no known tag is for every model.
fn mooneye_applies(stem: &str) -> bool {
    match stem.rsplit_once('-') {
        Some((_, tag)) if DMG_TAGS.contains(&tag) => true,
        Some((_, tag)) if OTHER_TAGS.contains(&tag) => false,
        _ => true,
    }
}

/// The reference's shade file, written by the script next to the PNG.
fn shades(png: &Path) -> PathBuf {
    let mut path = png.as_os_str().to_owned();
    path.push(".shades");
    PathBuf::from(path)
}

/// Whether a gate script pins this Gekkio ROM: its path, or a tail of it,
/// appears in a tests/fixtures/mooneye-*.json manifest.
fn pinned_by_gate(manifests: &str, name: &str) -> bool {
    let without_ext = name.strip_suffix(".gb").unwrap_or(name);
    let parts: Vec<&str> = without_ext.split('/').collect();
    (0..parts.len()).any(|skip| {
        let tail = parts[skip..].join("/");
        manifests.contains(&format!("\"{tail}\""))
            || manifests.contains(&format!("\"{tail}.gb\""))
            || manifests.contains(&format!("/{tail}.gb\""))
    })
}

fn gekkio_jobs(mooneye: &Path) -> Vec<Job> {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut manifests = String::new();
    for entry in fs::read_dir(&fixtures).expect("tests/fixtures") {
        let path = entry.expect("fixture").path();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        if file.starts_with("mooneye-") && file.ends_with(".json") {
            manifests.push_str(&fs::read_to_string(&path).expect("manifest"));
        }
    }
    files(mooneye, &["gb"])
        .into_iter()
        .filter(|name| name.starts_with("acceptance/") || name.starts_with("emulator-only/"))
        .filter(|name| mooneye_applies(stem(name)))
        .map(|name| Job {
            suite: "mooneye",
            rom: mooneye.join(&name),
            gated: pinned_by_gate(&manifests, &name) && !GATE_PROBES.contains(&name.as_str()),
            check: Check::MooneyeSerial,
            name,
        })
        .collect()
}

fn wilbertpol_jobs(collection: &Path, gekkio: &HashSet<String>) -> Vec<Job> {
    let dir = collection.join("mooneye-test-suite-wilbertpol");
    files(&dir, &["gb"])
        .into_iter()
        .filter(|name| name.starts_with("acceptance/") || name.starts_with("emulator-only/"))
        .filter(|name| mooneye_applies(stem(name)) && !gekkio.contains(stem(name)))
        .map(|name| Job {
            suite: "mooneye-wilbertpol",
            rom: dir.join(&name),
            check: Check::RegistersAtEd,
            gated: false,
            name,
        })
        .collect()
}

fn gambatte_jobs(collection: &Path) -> Vec<Job> {
    let dir = collection.join("gambatte");
    let mut jobs = Vec::new();
    for name in files(&dir, &["gb", "gbc"]) {
        let rom = dir.join(&name);
        let stem = stem(&name).to_string();
        let sound = name.starts_with("sound/");
        let png = rom.with_file_name(format!("{stem}_dmg08.png"));
        let check = if let Some(digits) = expected_digits(&stem) {
            Check::GambatteDigits(digits)
        } else if sound {
            // Audio ROMs are gated by apu_roms and not re-read here.
            continue;
        } else if png.exists() {
            Check::GambatteScreen(png)
        } else if stem.contains("dmg08") {
            Check::NotRead("no DMG result the harness reads in the name")
        } else {
            continue;
        };
        jobs.push(Job {
            suite: "gambatte",
            rom,
            check,
            gated: sound,
            name,
        });
    }
    jobs
}

fn microtest_jobs(collection: &Path) -> Vec<Job> {
    let dir = collection.join("gbmicrotest");
    files(&dir, &["gb"])
        .into_iter()
        .map(|name| Job {
            suite: "gbmicrotest",
            rom: dir.join(&name),
            check: Check::Microtest,
            gated: false,
            name,
        })
        .collect()
}

fn mealybug_jobs(collection: &Path) -> Vec<Job> {
    let dir = collection.join("mealybug-tearoom-tests");
    files(&dir, &["gb"])
        .into_iter()
        .filter_map(|name| {
            let rom = dir.join(&name);
            let png = rom.with_file_name(format!("{}_dmg_blob.png", stem(&name)));
            png.exists().then_some(Job {
                suite: "mealybug",
                check: Check::ScreenAtBreakpoint(png),
                rom,
                gated: false,
                name,
            })
        })
        .collect()
}

fn age_jobs(collection: &Path) -> Vec<Job> {
    let dir = collection.join("age-test-roms");
    files(&dir, &["gb"])
        .into_iter()
        .filter_map(|name| {
            let rom = dir.join(&name);
            let png = rom.with_file_name(format!("{}-dmgC.png", stem(&name)));
            let check = if png.exists() {
                Check::ScreenAtBreakpoint(png)
            } else if stem(&name).contains("dmgC") {
                Check::Registers
            } else {
                return None;
            };
            Some(Job {
                suite: "age",
                rom,
                check,
                gated: false,
                name,
            })
        })
        .collect()
}

/// The single-ROM screenshot suites, each with its DMG reference and the
/// run length its how-to gives.
fn screenshot_jobs(collection: &Path) -> Vec<Job> {
    let after = |frames, reference: &str, buttons| Check::ScreenAfter {
        frames,
        reference: collection.join(reference),
        buttons,
    };
    let list: Vec<(&'static str, &str, Check)> = vec![
        (
            "bully",
            "bully/bully.gb",
            after(30, "bully/bully.png", false),
        ),
        (
            "strikethrough",
            "strikethrough/strikethrough.gb",
            after(30, "strikethrough/strikethrough-dmg.png", false),
        ),
        (
            "little-things-gb",
            "little-things-gb/firstwhite.gb",
            after(30, "little-things-gb/firstwhite-dmg-cgb.png", false),
        ),
        (
            "little-things-gb",
            "little-things-gb/tellinglys.gb",
            after(300, "little-things-gb/tellinglys-dmg.png", true),
        ),
        (
            "scribbltests",
            "scribbltests/lycscx/lycscx.gb",
            after(10, "scribbltests/lycscx/lycscx-cgb-dmg.png", false),
        ),
        (
            "scribbltests",
            "scribbltests/lycscy/lycscy.gb",
            after(10, "scribbltests/lycscy/lycscy-cgb-dmg.png", false),
        ),
        (
            "scribbltests",
            "scribbltests/palettely/palettely.gb",
            after(10, "scribbltests/palettely/palettely-dmg.png", false),
        ),
        (
            "scribbltests",
            "scribbltests/scxly/scxly.gb",
            after(10, "scribbltests/scxly/scxly-dmg.png", false),
        ),
        (
            "scribbltests",
            "scribbltests/statcount/statcount-auto.gb",
            after(
                270,
                "scribbltests/statcount/statcount_auto-cgb-dmg.png",
                false,
            ),
        ),
        (
            "scribbltests",
            "scribbltests/statcount/statcount.gb",
            Check::NotRead("no reference screenshot"),
        ),
        (
            "scribbltests",
            "scribbltests/winpos/winpos.gb",
            Check::NotRead("no reference screenshot"),
        ),
        (
            "scribbltests",
            "scribbltests/fairylake/fairylake.gb",
            Check::NotRead("no reference screenshot"),
        ),
    ];
    list.into_iter()
        .map(|(suite, name, check)| Job {
            suite,
            rom: collection.join(name),
            check,
            gated: false,
            name: name.split_once('/').unwrap().1.to_string(),
        })
        .collect()
}

/// Pinned ROMs from the collection that validate the readers.
fn validation_jobs(collection: &Path) -> Vec<Job> {
    let mut jobs = vec![Job {
        suite: "dmg-acid2",
        name: "dmg-acid2.gb".into(),
        rom: collection.join("dmg-acid2/dmg-acid2.gb"),
        check: Check::ScreenAtBreakpoint(collection.join("dmg-acid2/dmg-acid2-dmg.png")),
        gated: true,
    }];
    for name in ["div_write_trigger", "div_write_trigger_10"] {
        jobs.push(Job {
            suite: "same-suite",
            name: format!("apu/{name}.gb"),
            rom: collection.join(format!("same-suite/apu/{name}.gb")),
            check: Check::Registers,
            gated: true,
        });
    }
    jobs
}

// --- Running a ROM ---

fn signature(system: &System) -> [u8; 6] {
    let snapshot = system.cpu_snapshot();
    let [b, c] = snapshot.bc.to_be_bytes();
    let [d, e] = snapshot.de.to_be_bytes();
    let [h, l] = snapshot.hl.to_be_bytes();
    [b, c, d, e, h, l]
}

fn registers_verdict(system: &System) -> Verdict {
    let found = signature(system);
    if found == PASS_SIGNATURE {
        Verdict::Pass
    } else {
        Verdict::Fail(format!("registers {found:02X?}"))
    }
}

/// Steps one M-cycle; an error or a stop ends the run with a verdict.
fn step(system: &mut System) -> Result<gameboy_emu::system::CycleTrace, Verdict> {
    match system.step_machine_cycle() {
        Ok(MachineStep::Cycle(trace)) => Ok(trace),
        Ok(MachineStep::Stopped) => Err(Verdict::Fail("CPU stopped".into())),
        Err(error) => Err(Verdict::Fail(fault(&error))),
    }
}

fn fault(error: &SystemError) -> String {
    match error {
        SystemError::CpuRequestError(CpuError::UnsupportedOpcode(fault))
        | SystemError::CpuCompletionError(CpuError::UnsupportedOpcode(fault), _) => {
            format!("CPU fault {:02X?} at {:04X}", fault.opcode, fault.addr)
        }
        other => format!("{other}"),
    }
}

fn run_for(system: &mut System, mcycles: u64, started: Instant) -> Result<(), Verdict> {
    for n in 0..mcycles {
        if n % 65_536 == 0 && started.elapsed() > WALL_TIME {
            return Err(Verdict::Timeout("wall time".into()));
        }
        step(system)?;
    }
    Ok(())
}

/// Runs to the first `LD B,B`.
fn run_to_breakpoint(system: &mut System, started: Instant) -> Result<(), Verdict> {
    let mut watch = Breakpoint::new();
    for n in 0..CAP {
        if n % 65_536 == 0 && started.elapsed() > WALL_TIME {
            return Err(Verdict::Timeout("wall time".into()));
        }
        if watch.hit(&step(system)?) {
            return Ok(());
        }
    }
    Err(Verdict::Timeout(format!("no LD B,B in {CAP} M-cycles")))
}

fn read_reference(png: &Path) -> Result<Vec<Shade>, Verdict> {
    let path = shades(png);
    let text = fs::read_to_string(&path).map_err(|_| {
        Verdict::NotRead(format!(
            "reference {} has colours other than the four DMG shades",
            png.file_name().unwrap().to_string_lossy()
        ))
    })?;
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() != Frame::HEIGHT || lines.iter().any(|line| line.len() != Frame::WIDTH) {
        panic!("{}: not a 160x144 shade file", path.display());
    }
    Ok(lines
        .iter()
        .flat_map(|line| {
            line.bytes().map(|digit| match digit {
                b'0' => Shade::White,
                b'1' => Shade::LightGray,
                b'2' => Shade::DarkGray,
                b'3' => Shade::Black,
                other => panic!("{}: shade digit {other}", path.display()),
            })
        })
        .collect())
}

fn compare_screen(system: &System, png: &Path) -> Verdict {
    let reference = match read_reference(png) {
        Ok(reference) => reference,
        Err(verdict) => return verdict,
    };
    let frame = system.frame();
    let differing = (0..Frame::HEIGHT)
        .flat_map(|y| (0..Frame::WIDTH).map(move |x| (x, y)))
        .filter(|&(x, y)| frame.pixel(x, y) != reference[y * Frame::WIDTH + x])
        .count();
    if differing == 0 {
        Verdict::Pass
    } else {
        Verdict::Fail(format!("{differing} pixels differ"))
    }
}

/// tellinglys: each button pressed for 6 frames and released for 6, in turn.
fn press_every_button(system: &mut System, started: Instant) -> Result<(), Verdict> {
    for button in [
        Button::A,
        Button::B,
        Button::Select,
        Button::Start,
        Button::Right,
        Button::Left,
        Button::Up,
        Button::Down,
    ] {
        system.set_button(button, true);
        run_for(system, 6 * FRAME, started)?;
        system.set_button(button, false);
        run_for(system, 6 * FRAME, started)?;
    }
    Ok(())
}

/// Gambatte's runner forces DMG mode, and a DMG ignores the CGB flag. The
/// emulator refuses a Colour-only flag (C0), so clear it in memory and fix
/// the header checksum, which nothing else in these ROMs reads.
fn clear_colour_only(rom: &mut [u8]) {
    if rom[0x0143] & 0xC0 == 0xC0 {
        rom[0x0143] = 0x80;
        rom[0x014D] = rom[0x0134..0x014D]
            .iter()
            .fold(0u8, |sum, byte| sum.wrapping_sub(*byte).wrapping_sub(1));
    }
}

fn run_job(job: &Job) -> Verdict {
    if let Check::NotRead(reason) = &job.check {
        return Verdict::NotRead((*reason).into());
    }
    let mut rom = fs::read(&job.rom).unwrap_or_else(|e| panic!("{}: {e}", job.rom.display()));
    if job.suite == "gambatte" {
        clear_colour_only(&mut rom);
    }
    let cartridge = match Cartridge::from_bytes(&rom) {
        Ok(cartridge) => cartridge,
        Err(error) => return Verdict::Refused(format!("{error}")),
    };
    let mut system = System::new(cartridge);
    let started = Instant::now();
    let outcome = match &job.check {
        Check::MooneyeSerial => {
            let limits = Limits {
                mcycles: CAP,
                wall_time: WALL_TIME,
            };
            let report = runner::run(&mut system, job.name.clone(), limits);
            return match report.outcome {
                Outcome::Passed => Verdict::Pass,
                Outcome::ReportedFailure => Verdict::Fail("reported failure".into()),
                Outcome::MalformedReport => {
                    Verdict::Fail(format!("malformed report {:02X?}", report.packet))
                }
                Outcome::TimedOut(_) => {
                    Verdict::Timeout(format!("no report in {} M-cycles", report.mcycles))
                }
                Outcome::UnexpectedStop => Verdict::Fail("CPU stopped".into()),
                Outcome::ExecutionError(error) => Verdict::Fail(fault(&error)),
            };
        }
        Check::Registers => {
            run_to_breakpoint(&mut system, started).map(|()| registers_verdict(&system))
        }
        Check::RegistersAtEd => {
            let mut result = Err(Verdict::Timeout(format!("no ED in {CAP} M-cycles")));
            for n in 0..CAP {
                if n % 65_536 == 0 && started.elapsed() > WALL_TIME {
                    result = Err(Verdict::Timeout("wall time".into()));
                    break;
                }
                match system.step_machine_cycle() {
                    Ok(MachineStep::Cycle(_)) => {}
                    Ok(MachineStep::Stopped) => {
                        result = Err(Verdict::Fail("CPU stopped".into()));
                        break;
                    }
                    Err(
                        SystemError::CpuRequestError(CpuError::UnsupportedOpcode(fault))
                        | SystemError::CpuCompletionError(CpuError::UnsupportedOpcode(fault), _),
                    ) if fault.opcode == OpcodeEncoding::Base(0xED) => {
                        result = Ok(registers_verdict(&system));
                        break;
                    }
                    Err(error) => {
                        result = Err(Verdict::Fail(fault(&error)));
                        break;
                    }
                }
            }
            result
        }
        Check::GambatteDigits(expected) => {
            run_for(&mut system, GAMBATTE_MCYCLES, started).map(|()| {
                let frame = system.frame();
                let digits = read_digits(|x, y| frame.pixel(x, y), &glyphs(&rom));
                if digits.starts_with(expected.as_str()) && !expected.is_empty() {
                    Verdict::Pass
                } else {
                    Verdict::Fail(format!("showed {digits:?}, expected {expected:?}"))
                }
            })
        }
        Check::GambatteScreen(png) => {
            run_for(&mut system, GAMBATTE_MCYCLES, started).map(|()| compare_screen(&system, png))
        }
        Check::Microtest => {
            let mut last = None;
            let mut result = Ok(());
            for n in 0..MICROTEST_MCYCLES {
                if n % 65_536 == 0 && started.elapsed() > WALL_TIME {
                    result = Err(Verdict::Timeout("wall time".into()));
                    break;
                }
                match step(&mut system) {
                    Ok(trace) => {
                        if let CycleAction::Write {
                            addr: 0xFF82,
                            value,
                        } = trace.record.action
                        {
                            last = Some(value);
                        }
                    }
                    Err(verdict) => {
                        result = Err(verdict);
                        break;
                    }
                }
            }
            result.map(|()| match last {
                Some(0x01) => Verdict::Pass,
                Some(0xFF) => Verdict::Fail("FF82 = FF".into()),
                // A result is 01 or FF. Two DMA benches copy their routine
                // over FF82 and never report.
                Some(value) => Verdict::NotRead(format!("FF82 = {value:02X}, not a result")),
                // Benches and manual ROMs never report: none has a direct
                // store to FF82 (LDH (82),A or LD (FF82),A).
                None if !rom.windows(2).any(|w| w == [0xE0, 0x82])
                    && !rom.windows(3).any(|w| w == [0xEA, 0x82, 0xFF]) =>
                {
                    Verdict::NotRead("never writes FF82, and has no store to it".into())
                }
                None => Verdict::Timeout("FF82 never written".into()),
            })
        }
        Check::ScreenAtBreakpoint(png) => {
            run_to_breakpoint(&mut system, started).map(|()| compare_screen(&system, png))
        }
        Check::ScreenAfter {
            frames,
            reference,
            buttons,
        } => {
            let pressed = if *buttons {
                press_every_button(&mut system, started)
            } else {
                Ok(())
            };
            pressed
                .and_then(|()| run_for(&mut system, frames * FRAME, started))
                .map(|()| compare_screen(&system, reference))
        }
        Check::NotRead(_) => unreachable!(),
    };
    outcome.unwrap_or_else(|verdict| verdict)
}

// --- The survey ---

fn csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

#[test]
#[ignore = "survey: run by tests/scripts/run-survey.ps1"]
fn survey() {
    let collection = root("SURVEY_COLLECTION_ROOT", "target/test-roms/survey/c-sp");
    let mooneye = root("SURVEY_MOONEYE_ROOT", "target/test-roms/survey/mooneye");
    let out = root("SURVEY_OUT", "target/survey/results.csv");

    let gekkio = gekkio_jobs(&mooneye);
    let gekkio_stems: HashSet<String> = gekkio
        .iter()
        .map(|job| stem(&job.name).to_string())
        .collect();
    let mut jobs = gekkio;
    jobs.extend(wilbertpol_jobs(&collection, &gekkio_stems));
    jobs.extend(gambatte_jobs(&collection));
    jobs.extend(microtest_jobs(&collection));
    jobs.extend(mealybug_jobs(&collection));
    jobs.extend(age_jobs(&collection));
    jobs.extend(screenshot_jobs(&collection));
    jobs.extend(validation_jobs(&collection));
    for job in &jobs {
        assert!(job.rom.is_file(), "missing ROM {}", job.rom.display());
    }

    let next = AtomicUsize::new(0);
    let verdicts: Mutex<Vec<Option<Verdict>>> = Mutex::new(vec![None; jobs.len()]);
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    let started = Instant::now();
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = jobs.get(index) else { break };
                    let verdict = run_job(job);
                    verdicts.lock().unwrap()[index] = Some(verdict);
                }
            });
        }
    });
    let verdicts: Vec<Verdict> = verdicts
        .into_inner()
        .unwrap()
        .into_iter()
        .map(|verdict| verdict.expect("every job ran"))
        .collect();

    let mut csv = String::from("suite,rom,check,gated,result,detail\n");
    for (job, verdict) in jobs.iter().zip(&verdicts) {
        csv.push_str(&format!(
            "{},{},{},{},{},{}\n",
            job.suite,
            csv_field(&job.name),
            job.check.label(),
            if job.gated { "yes" } else { "no" },
            verdict.label(),
            csv_field(verdict.detail()),
        ));
    }
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).expect("output folder");
    }
    fs::write(&out, csv).expect("write results");

    let mut suites: Vec<&str> = jobs.iter().map(|job| job.suite).collect();
    suites.dedup();
    let mut seen = HashSet::new();
    suites.retain(|suite| seen.insert(*suite));
    println!(
        "{} ROMs in {:.1} s; results in {}",
        jobs.len(),
        started.elapsed().as_secs_f64(),
        out.display()
    );
    println!("suite                 gated  pass  fail  timeout  refused  not-read");
    for suite in &suites {
        let count = |gated: bool, label: &str| {
            jobs.iter()
                .zip(&verdicts)
                .filter(|(job, verdict)| {
                    job.suite == *suite && job.gated == gated && verdict.label() == label
                })
                .count()
        };
        let gated = jobs
            .iter()
            .filter(|job| job.suite == *suite && job.gated)
            .count();
        println!(
            "{suite:<20} {gated:>6} {:>5} {:>5} {:>8} {:>8} {:>9}",
            count(false, "pass"),
            count(false, "fail"),
            count(false, "timeout"),
            count(false, "refused"),
            count(false, "not-read"),
        );
    }

    let disagreements: Vec<String> = jobs
        .iter()
        .zip(&verdicts)
        .filter(|(job, verdict)| job.gated && **verdict != Verdict::Pass)
        .map(|(job, verdict)| format!("{}/{}: {verdict:?}", job.suite, job.name))
        .collect();
    assert!(
        disagreements.is_empty(),
        "gated ROMs the survey does not pass (a reader disagrees with its gate):\n{}",
        disagreements.join("\n")
    );
}
