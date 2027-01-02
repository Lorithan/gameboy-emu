//! #109 A7: headless renders of the pinned games' native audio stream, with
//! scripted input, through the frontend's own `AudioPipeline` at full volume.
//! Each render must be audible, must never go beyond full scale, and must match
//! its pinned hashes. The hashes are change detectors, not correctness claims:
//! they say "the sound changed", and a change must be explained before they
//! are updated. Run tests/scripts/run-audio-renders.ps1, which checks the ROM
//! hashes first.
//!
//! Set AUDIO_RENDER_WAV=1 to also write each render, as the device would get
//! it, to target/audio-renders/<id>.wav (48 kHz, 16-bit stereo).

use std::{env, fs, path::PathBuf};

use gameboy_emu::{
    audio::{NATIVE_RATE, StereoFrame},
    memory::{Button, Cartridge},
    system::{MachineStep, System},
};

use crate::{
    audio::{AudioPipeline, MAX_VOLUME, gain},
    pacing::MCYCLES_PER_FRAME,
};

/// The workspace root, where `target/` lives.
fn workspace() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The output rate the pipeline is checked at (the usual device rate).
const OUTPUT_RATE: u32 = 48_000;

/// Each render is this many video frames, about 60.3 s of game time.
const RENDER_FRAMES: u32 = 3_600;

/// The pinned hashes cover segments of this many video frames (about 10 s),
/// so a change also says roughly when in the render it starts.
const SEGMENT_FRAMES: u32 = 600;
const SEGMENTS: usize = (RENDER_FRAMES / SEGMENT_FRAMES) as usize;

/// A render is audible when the pipeline output's RMS over the whole render
/// is at least this (about -40 dBFS).
const AUDIBLE_RMS: f64 = 0.01;

fn root() -> PathBuf {
    env::var_os("AUDIO_RENDER_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace().join("target/test-roms"))
}

/// FNV-1a, 64-bit: small, and stable across Rust versions and platforms,
/// unlike `DefaultHasher`.
#[derive(Clone, Copy)]
struct Fnv(u64);

impl Fnv {
    const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn frame(&mut self, frame: StereoFrame) {
        self.write(&frame.left.to_bits().to_le_bytes());
        self.write(&frame.right.to_bits().to_le_bytes());
    }
}

/// A button held from a video frame for some frames.
struct Press {
    at: u32,
    button: Button,
    frames: u32,
}

const fn press(at: u32, button: Button, frames: u32) -> Press {
    Press { at, button, frames }
}

struct Render {
    /// One hash of the native stream per segment.
    segment_hashes: [u64; SEGMENTS],
    native_frames: u64,
    native_peak: f32,
    /// The pipeline's output: peak and RMS over the whole render, and RMS
    /// per segment for the log.
    output_peak: f32,
    output_rms: f64,
    segment_rms: [f64; SEGMENTS],
    output: Vec<StereoFrame>,
    stopped_frames: u32,
    /// Output samples beyond full scale.
    clipped: usize,
}

/// Runs the game for `RENDER_FRAMES` video frames like the frontend, with
/// `script`'s presses, draining the native stream after every frame. A frame
/// that STOP ends early is padded with silence, as the frontend does.
fn render(relative: &str, script: &[Press]) -> Render {
    let path = root().join(relative);
    let rom = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());

    let mut pipeline = AudioPipeline::new(OUTPUT_RATE);
    let mut native = Vec::new();
    let mut output = Vec::new();

    let mut segment_hashes = [0; SEGMENTS];
    let mut segment_rms = [0.0; SEGMENTS];
    let mut hash = Fnv::new();
    let mut segment_square_sum = 0.0;
    let mut segment_samples = 0usize;
    let mut square_sum = 0.0;
    let mut native_frames = 0u64;
    let mut native_peak = 0.0f32;
    let mut output_peak = 0.0f32;
    let mut stopped_frames = 0;
    let mut clipped = 0usize;

    for frame in 0..RENDER_FRAMES {
        for press in script {
            if press.at == frame {
                system.set_button(press.button, true);
            }
            if press.at + press.frames == frame {
                system.set_button(press.button, false);
            }
        }

        let mut ran = 0;
        for _ in 0..MCYCLES_PER_FRAME {
            match system.step_machine_cycle() {
                Ok(MachineStep::Cycle(_)) => ran += 1,
                Ok(MachineStep::Stopped) => {
                    stopped_frames += 1;
                    break;
                }
                Err(error) => panic!("{relative}: core error at frame {frame}: {error}"),
            }
        }
        if let Some(fault) = system.cpu_fault() {
            panic!("{relative}: the game crashed by frame {frame}: {fault}");
        }

        native.clear();
        system.drain_audio_frames(&mut native);
        assert_eq!(
            native.len(),
            ran,
            "{relative}: one native frame per M-cycle at frame {frame}"
        );
        native.resize(MCYCLES_PER_FRAME as usize, StereoFrame::zero());
        native_frames += native.len() as u64;
        for &frame in &native {
            hash.frame(frame);
            native_peak = native_peak.max(frame.left.abs()).max(frame.right.abs());
        }

        let start = output.len();
        pipeline.process(&native, gain(MAX_VOLUME, false), &mut output);
        for frame in &output[start..] {
            output_peak = output_peak.max(frame.left.abs()).max(frame.right.abs());
            clipped += [frame.left, frame.right]
                .iter()
                .filter(|s| s.abs() > 1.0)
                .count();
            let square = f64::from(frame.left).powi(2) + f64::from(frame.right).powi(2);
            segment_square_sum += square;
            square_sum += square;
            segment_samples += 2;
        }

        if (frame + 1) % SEGMENT_FRAMES == 0 {
            let segment = (frame / SEGMENT_FRAMES) as usize;
            segment_hashes[segment] = hash.0;
            segment_rms[segment] = (segment_square_sum / segment_samples as f64).sqrt();
            hash = Fnv::new();
            segment_square_sum = 0.0;
            segment_samples = 0;
        }
    }

    Render {
        segment_hashes,
        native_frames,
        native_peak,
        output_peak,
        output_rms: (square_sum / (output.len() * 2) as f64).sqrt(),
        segment_rms,
        output,
        stopped_frames,
        clipped,
    }
}

/// Writes 48 kHz 16-bit stereo PCM.
fn write_wav(id: &str, frames: &[StereoFrame]) {
    let dir = workspace().join("target/audio-renders");
    fs::create_dir_all(&dir).unwrap();
    let data_len = (frames.len() * 4) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&2u16.to_le_bytes()); // channels
    bytes.extend_from_slice(&OUTPUT_RATE.to_le_bytes());
    bytes.extend_from_slice(&(OUTPUT_RATE * 4).to_le_bytes()); // bytes per second
    bytes.extend_from_slice(&4u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for frame in frames {
        for sample in [frame.left, frame.right] {
            let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    let path = dir.join(format!("{id}.wav"));
    fs::write(&path, bytes).unwrap();
    println!("{id}: wrote {}", path.display());
}

/// Renders, logs, and checks one game against its pinned hashes.
fn check(id: &str, relative: &str, script: &[Press], pinned: [u64; SEGMENTS]) {
    let render = render(relative, script);
    let seconds = render.native_frames as f64 / f64::from(NATIVE_RATE);
    println!(
        "{id}: {} native frames ({seconds:.2} s), {} stopped frames, native peak {:.4}, \
         output peak {:.4} ({} samples beyond full scale), output RMS {:.4}",
        render.native_frames,
        render.stopped_frames,
        render.native_peak,
        render.output_peak,
        render.clipped,
        render.output_rms
    );
    let segment_rms: Vec<String> = render
        .segment_rms
        .iter()
        .map(|rms| format!("{rms:.4}"))
        .collect();
    println!("{id}: RMS per 10 s segment: {}", segment_rms.join(", "));
    let hashes: Vec<String> = render
        .segment_hashes
        .iter()
        .map(|hash| format!("0x{hash:016x}"))
        .collect();
    println!("{id}: segment hashes: [{}]", hashes.join(", "));

    if env::var_os("AUDIO_RENDER_WAV").is_some() {
        write_wav(id, &render.output);
    }

    assert_eq!(
        render.native_frames,
        u64::from(RENDER_FRAMES) * u64::from(MCYCLES_PER_FRAME),
        "{id}: one native frame per M-cycle, padded through STOP"
    );
    assert!(
        render.output_rms >= AUDIBLE_RMS,
        "{id}: output RMS {:.5} is below {AUDIBLE_RMS}: the render is silent",
        render.output_rms
    );
    assert!(
        render.output_peak <= 1.0,
        "{id}: output peak {:.4} is beyond full scale: it would clip",
        render.output_peak
    );
    if let Some(segment) = (0..SEGMENTS).find(|&s| render.segment_hashes[s] != pinned[s]) {
        let from = segment as u32 * SEGMENT_FRAMES;
        panic!(
            "{id}: the native stream changed, first in frames {from}-{} (about {}-{} s). \
             A deliberate change must be explained before these hashes are updated.",
            from + SEGMENT_FRAMES - 1,
            from / 60,
            (from + SEGMENT_FRAMES) / 60
        );
    }
}

/// `button` pressed for `hold` frames every `step` frames from `from` until
/// before `until`.
fn every(from: u32, until: u32, step: u32, button: Button, hold: u32) -> Vec<Press> {
    (from..until)
        .step_by(step as usize)
        .map(|at| press(at, button, hold))
        .collect()
}

#[test]
#[ignore = "Requires the pinned games; run tests/scripts/run-audio-renders.ps1"]
fn maxpirate_render_is_audible_unclipped_and_unchanged() {
    // One Start begins the game and its music; a second would pause it.
    let mut script = vec![press(400, Button::Start, 10)];
    script.extend(every(500, RENDER_FRAMES, 240, Button::Right, 180));
    script.extend(every(520, RENDER_FRAMES, 50, Button::A, 8));
    check(
        "maxpirate",
        "maxpirate/maxpirate.gb",
        &script,
        [
            0xb43c_b552_99ee_be11,
            0x80b7_824c_1eea_ef63,
            0xdb83_6edb_6102_27e7,
            0x11f7_5a50_0dea_1bab,
            0xdcec_2468_91c5_ac32,
            0xdad8_6991_d462_a4ed,
        ],
    );
}

#[test]
#[ignore = "Requires the pinned games; run tests/scripts/run-audio-renders.ps1"]
fn tobutobugirl_render_is_audible_unclipped_and_unchanged() {
    let mut script = vec![
        press(600, Button::Start, 10),
        press(700, Button::Start, 10),
        press(800, Button::Start, 10),
    ];
    script.extend(every(900, RENDER_FRAMES, 200, Button::Left, 60));
    script.extend(every(1000, RENDER_FRAMES, 200, Button::Right, 60));
    script.extend(every(920, RENDER_FRAMES, 45, Button::A, 8));
    check(
        "tobutobugirl",
        "tobutobugirl/tobu.gb",
        &script,
        // Changed by #129: the Timer wakes HALT one M-cycle later, so most
        // sound writes move by that much. Their values and order are the same.
        [
            0x4157_0173_8087_dec1,
            0xcf9b_be31_fde9_c13f,
            0x931c_494c_24c6_07be,
            0xfc5e_7837_d853_b2fa,
            0xec30_00d2_3d7f_c423,
            0xc174_293f_0630_9b38,
        ],
    );
}

#[test]
#[ignore = "Requires the pinned games; run tests/scripts/run-audio-renders.ps1"]
fn renegade_rush_render_is_audible_unclipped_and_unchanged() {
    let mut script = vec![press(600, Button::Start, 10), press(700, Button::Start, 10)];
    script.extend(every(800, RENDER_FRAMES, 120, Button::Up, 40));
    script.extend(every(860, RENDER_FRAMES, 120, Button::Down, 40));
    script.extend(every(820, RENDER_FRAMES, 45, Button::A, 8));
    check(
        "renegade-rush",
        "renegade-rush/RenegadeRush.gb",
        &script,
        [
            0xc66c_c13e_38e3_775d,
            0x6a1a_9607_c021_ac8d,
            0xf1f4_93cb_0e49_ec8d,
            0x9b54_9696_cd64_8281,
            0xc8ba_5d8a_429c_45fd,
            0xb961_25bc_efe9_6e15,
        ],
    );
}
