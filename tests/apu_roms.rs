//! M7 audio test ROMs (docs/tasks/AUDIO.md). The ROMs are not in the
//! repository: tests/scripts/run-samesuite-apu.ps1 and run-gambatte-sound.ps1
//! check their SHA-256 against the manifests in tests/fixtures and then run the
//! ignored tests here. A missing ROM fails; it is never a skipped pass. Run
//! directly, the tests read the default cache paths without checking hashes.

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use gameboy_emu::{
    cpu::CycleOutcome,
    memory::Cartridge,
    system::{MachineStep, System},
    video::{Frame, Shade},
};

const PASS: [u8; 6] = [3, 5, 8, 13, 21, 34];
const FAIL: [u8; 6] = [0x42; 6];

/// How a ROM ended, under SameSuite's convention: `LD B,B` with B, C, D, E,
/// H and L holding the Fibonacci signature (pass) or 42 each (fail).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Breakpoint {
    Passed { mcycles: u64 },
    Failed { mcycles: u64 },
    CycleCap,
    WallTime,
    Stopped,
}

/// Runs until the CPU executes `LD B,B` (40) with either signature in place.
/// This core reads an opcode in the first M-cycle of its instruction, and
/// LD B,B takes one M-cycle: so it is a read of 40 that completes an
/// instruction in the M-cycle right after another instruction completed.
/// An operand of 40 (as in LD A,40) completes an instruction too, but never
/// right after another one.
fn run_to_breakpoint(system: &mut System, cap: u64, wall: Duration) -> Breakpoint {
    let started = Instant::now();
    let mut after_instruction = true;
    for mcycles in 1..=cap {
        if mcycles % 65_536 == 0 && started.elapsed() > wall {
            return Breakpoint::WallTime;
        }
        let trace = match system.step_machine_cycle() {
            Ok(MachineStep::Cycle(trace)) => trace,
            _ => return Breakpoint::Stopped,
        };
        let completes = matches!(trace.outcome, CycleOutcome::InstructionComplete);
        let fetched_ld_b_b =
            after_instruction && completes && trace.record.read_value == Some(0x40);
        after_instruction = matches!(
            trace.outcome,
            CycleOutcome::InstructionComplete | CycleOutcome::InterruptEntryComplete { .. }
        );
        if !fetched_ld_b_b {
            continue;
        }
        let snapshot = system.cpu_snapshot();
        let [b, c] = snapshot.bc.to_be_bytes();
        let [d, e] = snapshot.de.to_be_bytes();
        let [h, l] = snapshot.hl.to_be_bytes();
        let signature = [b, c, d, e, h, l];
        if signature == PASS {
            return Breakpoint::Passed { mcycles };
        }
        if signature == FAIL {
            return Breakpoint::Failed { mcycles };
        }
    }
    Breakpoint::CycleCap
}

/// The digits a Gambatte test expects on DMG, from its file name: the hex
/// digits after `dmg08_out`, or after `dmg08_cgb04c_out` when both models
/// expect the same. `None` for audio tests and tests with no DMG result.
fn expected_digits(name: &str) -> Option<String> {
    let start = ["dmg08_out", "dmg08_cgb04c_out"]
        .iter()
        .find_map(|marker| name.find(marker).map(|at| at + marker.len()))?;
    if name[start..].starts_with("audio") {
        return None;
    }
    let digits: String = name[start..]
        .chars()
        .take_while(char::is_ascii_hexdigit)
        .collect();
    if digits.is_empty() {
        return None;
    }
    Some(digits.to_ascii_uppercase())
}

/// Whether a Gambatte audio test expects sound on DMG, from its file name:
/// `audio1` (sound: the last frame's samples are not all identical) or
/// `audio0` (silence: they are) after `dmg08_out` or `dmg08_cgb04c_out`.
fn expected_audio(name: &str) -> Option<bool> {
    let start = ["dmg08_out", "dmg08_cgb04c_out"]
        .iter()
        .find_map(|marker| name.find(marker).map(|at| at + marker.len()))?;
    match name[start..].get(..6)? {
        "audio0" => Some(false),
        "audio1" => Some(true),
        _ => None,
    }
}

/// Gambatte's audio rule: a frame of samples is silent when every sample
/// equals the first.
fn all_identical<T: PartialEq>(samples: &[T]) -> bool {
    samples.iter().all(|sample| *sample == samples[0])
}

/// The sixteen 8x8 digit glyphs (0-F) each Gambatte sound ROM copies to VRAM
/// from 7A00, as 2bpp tiles whose two planes are equal. They are read from
/// the ROM under test, so no glyph data is held here. An all-zero glyph (some
/// ROMs carry only 0-7) never matches.
fn glyphs(rom: &[u8]) -> [[u8; 8]; 16] {
    let mut glyphs = [[0; 8]; 16];
    for (digit, glyph) in glyphs.iter_mut().enumerate() {
        for (row, bits) in glyph.iter_mut().enumerate() {
            *bits = rom[0x7A00 + digit * 16 + row * 2];
        }
    }
    glyphs
}

/// Reads hex digits from the top-left of the frame, one per 8x8 cell, until a
/// cell matches no glyph. A set bit must be black and a clear bit white, as in
/// Gambatte's own runner; any grey pixel makes a cell match nothing.
fn read_digits(pixel: impl Fn(usize, usize) -> Shade, glyphs: &[[u8; 8]; 16]) -> String {
    let mut digits = String::new();
    for cell in 0..Frame::WIDTH / 8 {
        let found = glyphs.iter().position(|glyph| {
            glyph.iter().any(|&row| row != 0)
                && (0..8).all(|y| {
                    (0..8).all(|x| {
                        let want = if glyph[y] & (0x80 >> x) != 0 {
                            Shade::Black
                        } else {
                            Shade::White
                        };
                        pixel(cell * 8 + x, y) == want
                    })
                })
        });
        match found {
            Some(digit) => digits.push_str(&format!("{digit:X}")),
            None => break,
        }
    }
    digits
}

/// Gambatte's runner shows a ROM 15 frames (plus the one in progress) from
/// the post-boot state; 16 frames of M-cycles is that span.
const GAMBATTE_MCYCLES: u64 = 16 * 17_556;

/// What a Gambatte ROM showed at the end of its run.
#[derive(Debug)]
struct GambatteRun {
    /// The digits at the top left of the screen.
    digits: String,
    /// Whether the native-rate frames of the last video frame (17,556) differ.
    /// Gambatte compares the samples its last `runFor` call produced, which
    /// ends at a video frame's end; this compares the run's last 17,556
    /// M-cycles.
    sound: bool,
}

fn run_gambatte(path: &Path) -> GambatteRun {
    let rom = std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut system = System::new(Cartridge::from_bytes(&rom).expect("valid cartridge"));
    for _ in 0..GAMBATTE_MCYCLES {
        match system.step_machine_cycle() {
            Ok(MachineStep::Cycle(_)) => {}
            other => panic!("{}: {other:?}", path.display()),
        }
    }
    let mut samples = Vec::new();
    system.drain_audio_frames(&mut samples);
    let last = samples
        .len()
        .checked_sub(17_556)
        .expect("the buffer keeps at least a video frame of samples");
    let frame = system.frame();
    GambatteRun {
        digits: read_digits(|x, y| frame.pixel(x, y), &glyphs(&rom)),
        sound: !all_identical(&samples[last..]),
    }
}

/// The script sets the variable after checking every hash; without it the
/// default cache path is used, as the other runners do.
fn rom_root(variable: &str, default: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(default))
}

/// A2's 32 Gambatte screen ROMs (gambatte/sound in c-sp v7.0); see
/// tests/fixtures/gambatte-sound.json.
const GAMBATTE_A2: [&str; 32] = [
    "ch1_div_write_reset_length_counter_timing_nr52_1_dmg08_cgb04c_outF1",
    "ch1_div_write_reset_length_counter_timing_nr52_2_dmg08_cgb04c_outF0",
    "ch1_late_div_write_nr52_1a_dmg08_cgb04c_outF1",
    "ch1_late_div_write_nr52_1b_dmg08_cgb04c_outF0",
    "ch1_late_div_write_nr52_2a_dmg08_cgb04c_outF1",
    "ch1_late_div_write_nr52_2b_dmg08_cgb04c_outF0",
    "ch2_div_write_reset_length_counter_timing_nr52_1_dmg08_cgb04c_outF2",
    "ch2_div_write_reset_length_counter_timing_nr52_2_dmg08_cgb04c_outF0",
    "ch2_init_reset_length_counter_timing_nr52_1_dmg08_out2_cgb04c_out0",
    "ch2_init_reset_length_counter_timing_nr52_2_dmg08_cgb04c_out0",
    "ch2_init_reset_length_counter_timing_nr52_3_dmg08_cgb04c_out2",
    "ch2_init_reset_length_counter_timing_nr52_4_dmg08_out2_cgb04c_out0",
    "ch2_late_div_write_nr52_1a_dmg08_cgb04c_outF2",
    "ch2_late_div_write_nr52_1b_dmg08_cgb04c_outF0",
    "ch2_late_div_write_nr52_2a_dmg08_cgb04c_outF2",
    "ch2_late_div_write_nr52_2b_dmg08_cgb04c_outF0",
    "ch2_late_reset_nr52_1a_dmg08_cgb04c_out2",
    "ch2_late_reset_nr52_1b_dmg08_cgb04c_out0",
    "ch2_late_reset_nr52_2a_dmg08_cgb04c_out2",
    "ch2_late_reset_nr52_2b_dmg08_cgb04c_out0",
    "ch3_div_write_reset_length_counter_timing_nr52_1_dmg08_cgb04c_outF4",
    "ch3_div_write_reset_length_counter_timing_nr52_2_dmg08_cgb04c_outF0",
    "ch3_late_div_write_nr52_1a_dmg08_cgb04c_outF4",
    "ch3_late_div_write_nr52_1b_dmg08_cgb04c_outF0",
    "ch3_late_div_write_nr52_2a_dmg08_cgb04c_outF4",
    "ch3_late_div_write_nr52_2b_dmg08_cgb04c_outF0",
    "ch4_div_write_reset_length_counter_timing_nr52_1_dmg08_cgb04c_outF8",
    "ch4_div_write_reset_length_counter_timing_nr52_2_dmg08_cgb04c_outF0",
    "ch4_late_div_write_nr52_1a_dmg08_cgb04c_outF8",
    "ch4_late_div_write_nr52_1b_dmg08_cgb04c_outF0",
    "ch4_late_div_write_nr52_2a_dmg08_cgb04c_outF8",
    "ch4_late_div_write_nr52_2b_dmg08_cgb04c_outF0",
];

/// A2b's 4 Gambatte screen ROMs on the CH1 sweep (#117).
const GAMBATTE_A2B: [&str; 4] = [
    "ch1_init_reset_sweep_counter_timing_nr52_1_dmg08_cgb04c_out1",
    "ch1_init_reset_sweep_counter_timing_nr52_2_dmg08_out0_cgb04c_out1",
    "ch1_init_reset_sweep_counter_timing_nr52_3_dmg08_out0_cgb04c_out1",
    "ch1_init_reset_sweep_counter_timing_nr52_4_dmg08_cgb04c_out0",
];

/// A3b's 69 Gambatte audio ROMs (#118): duty patterns, positions and trigger
/// phase, and the sweep and length timing heard instead of read.
const GAMBATTE_A3B: [&str; 69] = [
    "ch1_duty0_pattern_pos0_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pattern_pos1_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pattern_pos2_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pattern_pos3_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pattern_pos4_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pattern_pos5_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pattern_pos6_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pattern_pos7_dmg08_cgb04c_outaudio1",
    "ch1_duty0_pattern_pos8_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pos6_to_pos7_timing_1_dmg08_cgb04c_outaudio0",
    "ch1_duty0_pos6_to_pos7_timing_2_dmg08_cgb04c_outaudio1",
    "ch1_duty0_to_duty3_pos3_0_dmg08_cgb04c_outaudio1",
    "ch1_duty0_to_duty3_pos3_2_dmg08_cgb04c_outaudio0",
    "ch1_duty0_to_duty3_pos3_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos0_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos1_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos2_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos3_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos4_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos5_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos6_dmg08_cgb04c_outaudio0",
    "ch1_duty1_pattern_pos7_dmg08_cgb04c_outaudio1",
    "ch1_duty1_pattern_pos8_dmg08_cgb04c_outaudio1",
    "ch1_duty2_pattern_pos0_dmg08_cgb04c_outaudio0",
    "ch1_duty2_pattern_pos1_dmg08_cgb04c_outaudio0",
    "ch1_duty2_pattern_pos2_dmg08_cgb04c_outaudio0",
    "ch1_duty2_pattern_pos3_dmg08_cgb04c_outaudio0",
    "ch1_duty2_pattern_pos4_dmg08_cgb04c_outaudio0",
    "ch1_duty2_pattern_pos5_dmg08_cgb04c_outaudio1",
    "ch1_duty2_pattern_pos6_dmg08_cgb04c_outaudio1",
    "ch1_duty2_pattern_pos7_dmg08_cgb04c_outaudio1",
    "ch1_duty2_pattern_pos8_dmg08_cgb04c_outaudio1",
    "ch1_duty3_pattern_pos0_dmg08_cgb04c_outaudio0",
    "ch1_duty3_pattern_pos1_dmg08_cgb04c_outaudio1",
    "ch1_duty3_pattern_pos2_dmg08_cgb04c_outaudio1",
    "ch1_duty3_pattern_pos3_dmg08_cgb04c_outaudio1",
    "ch1_duty3_pattern_pos4_dmg08_cgb04c_outaudio1",
    "ch1_duty3_pattern_pos5_dmg08_cgb04c_outaudio1",
    "ch1_duty3_pattern_pos6_dmg08_cgb04c_outaudio1",
    "ch1_duty3_pattern_pos7_dmg08_cgb04c_outaudio0",
    "ch1_duty3_pattern_pos8_dmg08_cgb04c_outaudio0",
    "ch1_init_pos_1_dmg08_outaudio0_cgb04c_outaudio1",
    "ch1_init_pos_2_dmg08_cgb04c_outaudio1",
    "ch1_init_pos_3_dmg08_cgb04c_outaudio1",
    "ch1_init_pos_4_dmg08_outaudio1_cgb04c_outaudio0",
    "ch1_init_pos_5_dmg08_outaudio1_cgb04c_outaudio0",
    "ch1_init_pos_6_dmg08_cgb04c_outaudio0",
    "ch1_init_pos_7_dmg08_cgb04c_outaudio0",
    "ch1_init_pos_8_dmg08_outaudio0_cgb04c_outaudio1",
    "ch1_init_reset_sweep_counter_timing_10_dmg08_outaudio0_cgb04c_outaudio1",
    "ch1_init_reset_sweep_counter_timing_11_dmg08_outaudio0_cgb_xoutaudio1lowpitch",
    "ch1_init_reset_sweep_counter_timing_12_dmg08_cgb04c_outaudio0",
    "ch1_init_reset_sweep_counter_timing_1_dmg08_cgb04c_outaudio1",
    "ch1_init_reset_sweep_counter_timing_3_dmg08_outaudio0_cgb04c_outaudio1",
    "ch1_init_reset_sweep_counter_timing_4_dmg08_outaudio1_cgb04c_outaudio0",
    "ch1_init_reset_sweep_counter_timing_6_dmg08_cgb04c_outaudio0",
    "ch1_init_reset_sweep_counter_timing_7_dmg08_cgb04c_outaudio1",
    "ch1_init_reset_sweep_counter_timing_8_dmg08_outaudio1_cgb_xoutaudio1lowpitch",
    "ch1_init_reset_sweep_counter_timing_9_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_pos_1_dmg08_cgb04c_outaudio0",
    "ch2_init_pos_2_dmg08_cgb04c_outaudio0",
    "ch2_init_reset_length_counter_timing_1_dmg08_cgb04c_outaudio1",
    "ch2_init_reset_length_counter_timing_2_dmg08_outaudio0_cgb04c_outaudio1",
    "ch2_init_reset_length_counter_timing_3_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_reset_length_counter_timing_4_dmg08_cgb04c_outaudio0",
    "ch2_init_reset_length_counter_timing_5_dmg08_cgb04c_outaudio1",
    "ch2_init_reset_length_counter_timing_6_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_reset_length_counter_timing_7_dmg08_outaudio0_cgb04c_outaudio1",
    "ch2_init_reset_length_counter_timing_8_dmg08_cgb04c_outaudio0",
];

/// A3c's 20 Gambatte audio ROMs (#119): envelope timing.
const GAMBATTE_A3C: [&str; 20] = [
    "ch2_init_env_counter_timing_1_dmg08_cgb04c_outaudio0",
    "ch2_init_env_counter_timing_2_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_env_counter_timing_3_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_env_counter_timing_4_dmg08_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_10_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_reset_env_counter_timing_11_dmg08_outaudio0_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_12_dmg08_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_13_dmg08_cgb04c_outaudio0",
    "ch2_init_reset_env_counter_timing_14_dmg08_outaudio0_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_15_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_reset_env_counter_timing_16_dmg08_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_1_dmg08_cgb04c_outaudio0",
    "ch2_init_reset_env_counter_timing_2_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_reset_env_counter_timing_3_dmg08_cgb04c_outaudio0",
    "ch2_init_reset_env_counter_timing_4_dmg08_outaudio0_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_5_dmg08_outaudio0_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_6_dmg08_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_7_dmg08_outaudio1_cgb04c_outaudio0",
    "ch2_init_reset_env_counter_timing_8_dmg08_cgb04c_outaudio1",
    "ch2_init_reset_env_counter_timing_9_dmg08_cgb04c_outaudio0",
];

#[test]
#[ignore = "Requires the pinned Gambatte ROMs; run tests/scripts/run-gambatte-sound.ps1"]
fn gambatte_sound_a2() {
    run_gambatte_list(&GAMBATTE_A2);
}

#[test]
#[ignore = "Requires the pinned Gambatte ROMs; run tests/scripts/run-gambatte-sound.ps1"]
fn gambatte_sound_a2b() {
    run_gambatte_list(&GAMBATTE_A2B);
}

/// A4's 14 Gambatte screen ROMs: CH3 triggered at period 0x7FD, 0x7FE or
/// 0x7FF, then FF30 read or written a set number of M-cycles later.
const GAMBATTE_A4: [&str; 14] = [
    "ch3_reset_nr4init_freq7fd_read_ff30_1_dmg08_cgb04c_out10",
    "ch3_reset_nr4init_freq7fd_read_ff30_2_dmg08_outFF_cgb04c_out10",
    "ch3_reset_nr4init_freq7fd_read_ff30_3_dmg08_outFF_cgb04c_out32",
    "ch3_reset_nr4init_freq7fd_read_ff30_4_dmg08_cgb04c_out32",
    "ch3_reset_nr4init_freq7fd_write_ff30_1_dmg08_cgb04c_out32",
    "ch3_reset_nr4init_freq7fd_write_ff30_2_dmg08_out32_cgb04c_out00",
    "ch3_reset_nr4init_freq7fd_write_ff30_3_dmg08_cgb04c_out00",
    "ch3_reset_nr4init_freq7fd_write_ff30_4_dmg08_out32_cgb04c_out00",
    "ch3_reset_nr4init_freq7fe_read_ff30_1_dmg08_outFF_cgb04c_out10",
    "ch3_reset_nr4init_freq7fe_read_ff30_2_dmg08_outFF_cgb04c_out32",
    "ch3_reset_nr4init_freq7fe_read_ff30_3_dmg08_outFF_cgb04c_out32",
    "ch3_reset_nr4init_freq7fe_read_ff30_4_dmg08_outFF_cgb04c_out54",
    "ch3_reset_nr4init_freq7ff_read_ff30_1_dmg08_cgb04c_out32",
    "ch3_reset_nr4init_freq7ff_read_ff30_2_dmg08_cgb04c_out54",
];

#[test]
#[ignore = "Requires the pinned Gambatte ROMs; run tests/scripts/run-gambatte-sound.ps1"]
fn gambatte_sound_a4() {
    run_gambatte_list(&GAMBATTE_A4);
}

#[test]
#[ignore = "Requires the pinned Gambatte ROMs; gates A3b (#118)"]
fn gambatte_audio_a3b() {
    run_gambatte_audio_list(&GAMBATTE_A3B);
}

#[test]
#[ignore = "Requires the pinned Gambatte ROMs; gates A3c (#119)"]
fn gambatte_audio_a3c() {
    run_gambatte_audio_list(&GAMBATTE_A3C);
}

fn run_gambatte_audio_list(list: &[&str]) {
    let root = rom_root("GAMBATTE_SOUND_ROOT", "target/test-roms/gambatte/sound");
    let mut failures = Vec::new();
    for &name in list {
        let want = expected_audio(name).expect("an audio test with a DMG result");
        let got = run_gambatte(&root.join(format!("{name}.gbc"))).sound;
        let pass = got == want;
        println!(
            "{} {name}: {}, expects {}",
            if pass { "pass" } else { "FAIL" },
            if got { "sound" } else { "silence" },
            if want { "sound" } else { "silence" }
        );
        if !pass {
            failures.push(name);
        }
    }
    println!("{} of {} pass", list.len() - failures.len(), list.len());
    assert!(failures.is_empty(), "failed: {failures:#?}");
}

fn run_gambatte_list(list: &[&str]) {
    let root = rom_root("GAMBATTE_SOUND_ROOT", "target/test-roms/gambatte/sound");
    let mut failures = Vec::new();
    for &name in list {
        let want = expected_digits(name).expect("a screen test with a DMG result");
        let got = run_gambatte(&root.join(format!("{name}.gbc"))).digits;
        // Like Gambatte's runner, only the expected number of cells is compared.
        let pass = got.starts_with(&want);
        println!(
            "{} {name}: shows {got:?}, expects {want:?}",
            if pass { "pass" } else { "FAIL" }
        );
        if !pass {
            failures.push(name);
        }
    }
    println!("{} of {} pass", list.len() - failures.len(), list.len());
    assert!(failures.is_empty(), "failed: {failures:#?}");
}

fn run_samesuite(name: &str) {
    let path = rom_root("SAMESUITE_APU_ROOT", "target/test-roms/same-suite/apu")
        .join(format!("{name}.gb"));
    let cartridge = Cartridge::from_filepath(&path)
        .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
    let result = run_to_breakpoint(
        &mut System::new(cartridge),
        2_000_000,
        Duration::from_secs(30),
    );
    println!("SameSuite {name}: {result:?}");
    assert!(
        matches!(result, Breakpoint::Passed { .. }),
        "{name}: {result:?}"
    );
}

#[test]
#[ignore = "Requires the pinned SameSuite ROM; run tests/scripts/run-samesuite-apu.ps1"]
fn samesuite_div_write_trigger() {
    run_samesuite("div_write_trigger");
}

#[test]
#[ignore = "Requires the pinned SameSuite ROM; run tests/scripts/run-samesuite-apu.ps1"]
fn samesuite_div_write_trigger_10() {
    run_samesuite("div_write_trigger_10");
}

// The runner's own checks, on original synthetic programs only.

fn program_rom(program: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0; 32768];
    bytes[0x14D] = 0xE7;
    bytes[0x100..0x103].copy_from_slice(&[0xC3, 0x50, 0x01]);
    bytes[0x150..0x150 + program.len()].copy_from_slice(program);
    bytes
}

fn program_system(program: &[u8]) -> System {
    System::new(Cartridge::from_bytes(&program_rom(program)).unwrap())
}

/// LD BC/DE/HL with the signature, then `prefix`, then LD B,B and JR to itself.
fn signature_program(signature: [u8; 6], prefix: &[u8]) -> Vec<u8> {
    let [b, c, d, e, h, l] = signature;
    let mut program = vec![0x01, c, b, 0x11, e, d, 0x21, l, h];
    program.extend_from_slice(prefix);
    program.extend_from_slice(&[0x40, 0x18, 0xFE]);
    program
}

#[test]
fn breakpoint_runner_reads_the_signature_at_ld_b_b() {
    let wall = Duration::from_secs(5);
    let passed = run_to_breakpoint(
        &mut program_system(&signature_program(PASS, &[])),
        1000,
        wall,
    );
    // JP (4 M-cycles) and three word loads (3 each), then LD B,B itself.
    assert_eq!(passed, Breakpoint::Passed { mcycles: 14 });
    let failed = run_to_breakpoint(
        &mut program_system(&signature_program(FAIL, &[])),
        1000,
        wall,
    );
    assert_eq!(failed, Breakpoint::Failed { mcycles: 14 });
}

#[test]
fn breakpoint_runner_ignores_other_signatures_and_incidental_40_bytes() {
    let wall = Duration::from_secs(5);
    let mut other = PASS;
    other[5] = 35;
    let result = run_to_breakpoint(
        &mut program_system(&signature_program(other, &[])),
        1000,
        wall,
    );
    assert_eq!(result, Breakpoint::CycleCap);

    // LD A,40 reads a 40 operand in the M-cycle that completes it, with the
    // signature already in place; only LD B,B itself counts.
    let result = run_to_breakpoint(
        &mut program_system(&signature_program(PASS, &[0x3E, 0x40])),
        1000,
        wall,
    );
    assert_eq!(result, Breakpoint::Passed { mcycles: 16 });
}

#[test]
fn breakpoint_runner_stops_at_its_cycle_cap() {
    let wall = Duration::from_secs(5);
    let result = run_to_breakpoint(&mut program_system(&signature_program(PASS, &[])), 12, wall);
    assert_eq!(result, Breakpoint::CycleCap);
}

#[test]
fn expected_digits_come_from_the_dmg_part_of_the_name() {
    for (name, want) in [
        ("ch1_late_div_write_nr52_1a_dmg08_cgb04c_outF1", Some("F1")),
        (
            "ch2_init_reset_length_counter_timing_nr52_1_dmg08_out2_cgb04c_out0",
            Some("2"),
        ),
        (
            "ch3_reset_nr4init_freq7fd_read_ff30_2_dmg08_outFF_cgb04c_out10",
            Some("FF"),
        ),
        ("ch1_duty0_pattern_pos0_dmg08_cgb04c_outaudio0", None),
        ("ch3_something_cgb04c_out10", None),
    ] {
        assert_eq!(expected_digits(name).as_deref(), want, "{name}");
    }
    for name in GAMBATTE_A2.iter().chain(&GAMBATTE_A2B).chain(&GAMBATTE_A4) {
        assert!(expected_digits(name).is_some(), "{name}");
    }
    for name in GAMBATTE_A3B.iter().chain(&GAMBATTE_A3C) {
        assert!(expected_audio(name).is_some(), "{name}");
        assert!(expected_digits(name).is_none(), "{name}");
    }
}

#[test]
fn expected_audio_comes_from_the_dmg_part_of_the_name() {
    for (name, want) in [
        ("ch1_duty0_pattern_pos0_dmg08_cgb04c_outaudio0", Some(false)),
        (
            "ch2_init_reset_length_counter_timing_1_dmg08_cgb04c_outaudio1",
            Some(true),
        ),
        (
            "ch1_init_pos_1_dmg08_outaudio0_cgb04c_outaudio1",
            Some(false),
        ),
        (
            "ch1_init_pos_2_dmg08_outaudio1_cgb04c_outaudio0",
            Some(true),
        ),
        ("ch1_late_div_write_nr52_1a_dmg08_cgb04c_outF1", None),
        ("ch3_something_cgb04c_outaudio1", None),
    ] {
        assert_eq!(expected_audio(name), want, "{name}");
    }
}

#[test]
fn a_frame_is_silent_only_when_every_sample_equals_the_first() {
    assert!(all_identical(&[0.25f32; 17_556]));
    let mut samples = vec![0.25f32; 17_556];
    samples[17_555] = 0.0;
    assert!(!all_identical(&samples), "the last sample differs");
    samples[17_555] = 0.25;
    samples[0] = 0.5;
    assert!(!all_identical(&samples), "the first sample differs");
    assert!(all_identical::<(f32, f32)>(&[]));
}

/// Synthetic glyphs: digit d is a single row holding the bits of d + 1, which
/// is not real font data. Digit 9 is left blank, as some ROMs leave 8-F.
fn synthetic_glyphs() -> [[u8; 8]; 16] {
    let mut glyphs = [[0; 8]; 16];
    for (digit, glyph) in glyphs.iter_mut().enumerate() {
        if digit != 9 {
            glyph[3] = digit as u8 + 1;
        }
    }
    glyphs
}

fn shade_at(cells: &[Option<usize>], glyphs: &[[u8; 8]; 16], x: usize, y: usize) -> Shade {
    match cells.get(x / 8).copied().flatten() {
        Some(digit) if glyphs[digit][y] & (0x80 >> (x % 8)) != 0 => Shade::Black,
        _ => Shade::White,
    }
}

#[test]
fn digits_are_read_cell_by_cell_until_one_matches_no_glyph() {
    let glyphs = synthetic_glyphs();
    let cells = [Some(0xF), Some(1), Some(0), None, Some(2)];
    let digits = read_digits(|x, y| shade_at(&cells, &glyphs, x, y), &glyphs);
    // The blank cell matches no glyph (digit 9 is blank), so reading stops.
    assert_eq!(digits, "F10");

    // One grey pixel spoils a cell.
    let digits = read_digits(
        |x, y| {
            if (x, y) == (9, 3) {
                Shade::DarkGray
            } else {
                shade_at(&cells, &glyphs, x, y)
            }
        },
        &glyphs,
    );
    assert_eq!(digits, "F");

    // A black pixel where the glyph is clear spoils it too.
    let digits = read_digits(
        |x, y| {
            if (x, y) == (0, 0) {
                Shade::Black
            } else {
                shade_at(&cells, &glyphs, x, y)
            }
        },
        &glyphs,
    );
    assert_eq!(digits, "");
}

#[test]
fn glyphs_are_read_from_the_rom_at_7a00() {
    let mut rom = vec![0; 32768];
    for digit in 0..16 {
        for row in 0..8 {
            let value = (digit * 8 + row) as u8;
            rom[0x7A00 + digit * 16 + row * 2] = value;
            rom[0x7A00 + digit * 16 + row * 2 + 1] = !value;
        }
    }
    let glyphs = glyphs(&rom);
    assert_eq!(glyphs[0], [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(glyphs[15][7], 127);
}

#[test]
fn the_gambatte_list_matches_its_manifest() {
    let manifest = include_str!("fixtures/gambatte-sound.json");
    assert_eq!(
        manifest.matches("\"file\": ").count(),
        GAMBATTE_A2.len()
            + GAMBATTE_A2B.len()
            + GAMBATTE_A3B.len()
            + GAMBATTE_A3C.len()
            + GAMBATTE_A4.len()
    );
    for name in GAMBATTE_A2
        .iter()
        .chain(&GAMBATTE_A2B)
        .chain(&GAMBATTE_A3B)
        .chain(&GAMBATTE_A3C)
        .chain(&GAMBATTE_A4)
    {
        let entry = format!("\"file\": \"gambatte/sound/{name}.gbc\"");
        assert!(manifest.contains(&entry), "{name} is not in the manifest");
    }
}
