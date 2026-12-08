//! #107 A5: the resampler and the high-pass filter (docs/tasks/AUDIO.md,
//! "A5 test contract"). Written ahead of implementation.
//!
//! Both are public pure types in the core crate, built with the output rate
//! and fed `StereoFrame`s; they never see the APU.
//!
//! - `Resampler` takes native frames at 1,048,576 Hz. Its output k is the
//!   per-side mean of native inputs ceil(k·N/r) to ceil((k+1)·N/r) − 1
//!   (N = 1,048,576, r = the output rate), emitted as soon as the last of
//!   them arrives. So after n inputs in total it has produced exactly
//!   floor(n·r/N) outputs, however the input was split into calls.
//! - `HighPass` is Pan Docs' DMG capacitor, one per side, starting
//!   discharged: out = in − cap; cap = in − out·k, with
//!   k = 0.999958^(4,194,304 / r).

use gameboy_emu::audio::{HighPass, Resampler, StereoFrame};

const NATIVE: u64 = 1_048_576;

fn frame(left: f32, right: f32) -> StereoFrame {
    StereoFrame { left, right }
}

/// A small deterministic generator, so inputs are varied but repeatable.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A mixer level: an integer in −480..=480 divided by 480, as the APU
    /// produces.
    fn level(&mut self) -> f32 {
        (self.next() % 961) as f32 / 480.0 - 1.0
    }

    fn frames(&mut self, n: usize) -> Vec<StereoFrame> {
        (0..n).map(|_| frame(self.level(), self.level())).collect()
    }
}

fn expected_outputs(inputs: u64, rate: u64) -> u64 {
    inputs * rate / NATIVE
}

/// The first input of output k's period: ceil(k·N/r).
fn period_start(k: u64, rate: u64) -> usize {
    (k * NATIVE).div_ceil(rate) as usize
}

fn resample_all(rate: u32, input: &[StereoFrame]) -> Vec<StereoFrame> {
    let mut resampler = Resampler::new(rate);
    let mut out = Vec::new();
    resampler.resample(input, &mut out);
    out
}

fn assert_close(actual: f32, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (f64::from(actual) - expected).abs() <= tolerance,
        "{what}: got {actual}, expected {expected} (± {tolerance})"
    );
}

// ---------------------------------------------------------------- Resampler

#[test]
fn each_output_rate_gets_exactly_that_many_frames_per_1_048_576_inputs() {
    let second = vec![StereoFrame::default(); NATIVE as usize];
    for rate in [8_000u32, 22_050, 32_000, 44_100, 48_000, 96_000] {
        let mut resampler = Resampler::new(rate);
        let mut out = Vec::new();
        for seconds in 1..=2 {
            resampler.resample(&second, &mut out);
            assert_eq!(
                out.len(),
                (rate * seconds) as usize,
                "{rate} Hz after {seconds} s"
            );
        }
    }
}

#[test]
fn the_output_count_never_drifts_over_simulated_time() {
    // Ragged calls, empty ones included, for 60 s at each rate. After every
    // call the count is exactly floor(inputs · r / N): nothing lost, nothing
    // counted twice.
    let mut rng = Rng(0x5EED_0001);
    let block = rng.frames(40_000);
    for rate in [44_100u32, 48_000] {
        let mut resampler = Resampler::new(rate);
        let mut out = Vec::new();
        let mut produced = 0u64;
        let mut inputs = 0u64;
        while inputs < 60 * NATIVE {
            let len = match rng.next() % 4 {
                0 => 17_556,
                1 => 0,
                _ => (rng.next() % 40_001) as usize,
            };
            resampler.resample(&block[..len], &mut out);
            inputs += len as u64;
            produced += out.len() as u64;
            out.clear();
            assert_eq!(
                produced,
                expected_outputs(inputs, u64::from(rate)),
                "{rate} Hz after {inputs} inputs"
            );
        }
    }
}

#[test]
fn an_output_appears_as_soon_as_the_last_input_of_its_period_arrives() {
    let mut rng = Rng(0x5EED_0002);
    for rate in [44_100u32, 48_000, 32_768] {
        let mut resampler = Resampler::new(rate);
        let mut out = Vec::new();
        for n in 1..=50_000u64 {
            resampler.resample(&rng.frames(1), &mut out);
            assert_eq!(
                out.len() as u64,
                expected_outputs(n, u64::from(rate)),
                "{rate} Hz after input {n}"
            );
        }
    }
}

#[test]
fn each_output_is_the_mean_of_the_inputs_in_its_period() {
    // Left and right are independent, so a swapped or shared side fails.
    let mut rng = Rng(0x5EED_0003);
    let input = rng.frames(300_000);
    for rate in [44_100u32, 48_000, 32_768, 8_000] {
        let out = resample_all(rate, &input);
        assert_eq!(
            out.len() as u64,
            expected_outputs(input.len() as u64, u64::from(rate))
        );
        for (k, actual) in out.iter().enumerate() {
            let (start, end) = (
                period_start(k as u64, u64::from(rate)),
                period_start(k as u64 + 1, u64::from(rate)),
            );
            let period = &input[start..end];
            let n = period.len() as f64;
            let left = period.iter().map(|f| f64::from(f.left)).sum::<f64>() / n;
            let right = period.iter().map(|f| f64::from(f.right)).sum::<f64>() / n;
            assert_close(
                actual.left,
                left,
                1e-5,
                &format!("{rate} Hz output {k} left"),
            );
            assert_close(
                actual.right,
                right,
                1e-5,
                &format!("{rate} Hz output {k} right"),
            );
        }
    }
}

#[test]
fn a_constant_input_comes_out_at_the_same_level() {
    for rate in [44_100u32, 48_000] {
        for step in (-480..=480).step_by(7).chain([480]) {
            let level = step as f32 / 480.0;
            let out = resample_all(rate, &vec![frame(level, -level); 30_000]);
            for (k, f) in out.iter().enumerate() {
                assert_close(
                    f.left,
                    f64::from(level),
                    1e-6,
                    &format!("{rate} Hz output {k} left at {step}"),
                );
                assert_close(
                    f.right,
                    -f64::from(level),
                    1e-6,
                    &format!("{rate} Hz output {k} right at {step}"),
                );
            }
        }
    }
}

#[test]
fn resampler_silence_in_gives_exact_silence_out() {
    for rate in [44_100u32, 48_000] {
        let out = resample_all(rate, &vec![StereoFrame::default(); 2 * NATIVE as usize]);
        assert_eq!(out.len(), 2 * rate as usize);
        assert!(
            out.iter().all(|f| *f == StereoFrame::default()),
            "{rate} Hz"
        );
    }
}

#[test]
fn resampling_in_pieces_matches_resampling_at_once() {
    // Exactly equal: the partial period carries across calls unchanged.
    let mut rng = Rng(0x5EED_0004);
    let input = rng.frames(200_000);
    for rate in [44_100u32, 48_000] {
        let whole = resample_all(rate, &input);
        let mut resampler = Resampler::new(rate);
        let mut pieces = Vec::new();
        let mut at = 0;
        while at < input.len() {
            let len = match rng.next() % 5 {
                0 => 0,
                1 => 1,
                2 => 21,
                _ => (rng.next() % 5_000) as usize,
            }
            .min(input.len() - at);
            resampler.resample(&input[at..at + len], &mut pieces);
            at += len;
        }
        assert_eq!(pieces, whole, "{rate} Hz");
    }
}

#[test]
fn resample_appends_to_what_the_caller_holds() {
    let held = frame(0.5, -0.5);
    let mut resampler = Resampler::new(48_000);
    let mut out = vec![held; 3];
    resampler.resample(&vec![frame(0.25, 0.25); 1_000], &mut out);
    assert_eq!(out.len(), 3 + 45, "1,000 inputs give 45 outputs at 48 kHz");
    assert_eq!(&out[..3], &[held; 3]);
}

// ----------------------------------------------------------------- HighPass

fn charge_factor(rate: u32) -> f64 {
    0.999958_f64.powf(4_194_304.0 / f64::from(rate))
}

/// Pan Docs' recurrence in f64: the independent model.
fn model_high_pass(rate: u32, input: &[StereoFrame]) -> Vec<(f64, f64)> {
    let k = charge_factor(rate);
    let (mut cap_l, mut cap_r) = (0.0f64, 0.0f64);
    input
        .iter()
        .map(|f| {
            let (l, r) = (f64::from(f.left), f64::from(f.right));
            let (out_l, out_r) = (l - cap_l, r - cap_r);
            cap_l = l - out_l * k;
            cap_r = r - out_r * k;
            (out_l, out_r)
        })
        .collect()
}

fn filter_all(rate: u32, input: &[StereoFrame]) -> Vec<StereoFrame> {
    let mut frames = input.to_vec();
    HighPass::new(rate).filter(&mut frames);
    frames
}

#[test]
fn the_charge_factor_is_pan_docs_dmg_value_at_the_output_rate() {
    // 0.999958 per 4,194,304 Hz tick: about 0.99634 at 48 kHz. A constant
    // input c gives c, c·k, c·k², ...: the ratio of the first two outputs.
    assert!((charge_factor(48_000) - 0.996337).abs() < 1e-6);
    for rate in [22_050u32, 32_000, 44_100, 48_000, 96_000] {
        let out = filter_all(rate, &[frame(1.0, 1.0); 2]);
        assert_eq!(
            out[0],
            frame(1.0, 1.0),
            "{rate} Hz: the capacitor starts discharged"
        );
        assert_close(
            out[1].left,
            charge_factor(rate),
            1e-6,
            &format!("{rate} Hz"),
        );
        assert_close(
            out[1].right,
            charge_factor(rate),
            1e-6,
            &format!("{rate} Hz"),
        );
    }
}

#[test]
fn a_constant_input_decays_by_the_charge_factor_each_frame() {
    for rate in [44_100u32, 48_000] {
        let k = charge_factor(rate);
        for level in [1.0f32, 0.25, -0.5] {
            let out = filter_all(rate, &vec![frame(level, -level); 3_000]);
            for (n, f) in out.iter().enumerate() {
                let expected = f64::from(level) * k.powi(n as i32);
                assert_close(
                    f.left,
                    expected,
                    1e-5,
                    &format!("{rate} Hz frame {n} left at {level}"),
                );
                assert_close(
                    f.right,
                    -expected,
                    1e-5,
                    &format!("{rate} Hz frame {n} right at {level}"),
                );
            }
        }
    }
}

#[test]
fn a_constant_input_settles_to_zero_within_a_second() {
    // After one second the model's output is below 1e-70. An f32 capacitor
    // stalls a little short (about 7.5e-6 from 1.0 at 44.1 kHz, where each
    // step's change falls below half an f32 step), so "zero" here is below
    // one 16-bit sample step, 2^-15: inaudible.
    const ONE_16_BIT_STEP: f32 = 1.0 / 32_768.0;
    for rate in [44_100u32, 48_000] {
        for level in [1.0f32, 0.25, -1.0, 1.0 / 480.0] {
            let out = filter_all(rate, &vec![frame(level, level); rate as usize]);
            let last = out[out.len() - 1];
            assert!(
                last.left.abs() < ONE_16_BIT_STEP && last.right.abs() < ONE_16_BIT_STEP,
                "{rate} Hz at {level}: {last:?}"
            );
        }
    }
}

#[test]
fn the_filter_follows_pan_docs_recurrence_on_any_input() {
    // Random levels, held for random lengths like a channel's steps.
    let mut rng = Rng(0x5EED_0005);
    let mut input = Vec::new();
    while input.len() < 200_000 {
        let f = frame(rng.level(), rng.level());
        let len = 1 + (rng.next() % 300) as usize;
        input.extend(std::iter::repeat_n(f, len));
    }
    for rate in [44_100u32, 48_000] {
        let out = filter_all(rate, &input);
        for (n, (actual, (l, r))) in out.iter().zip(model_high_pass(rate, &input)).enumerate() {
            assert_close(actual.left, l, 1e-4, &format!("{rate} Hz frame {n} left"));
            assert_close(actual.right, r, 1e-4, &format!("{rate} Hz frame {n} right"));
        }
    }
}

#[test]
fn a_wave_on_a_constant_offset_loses_the_offset_and_keeps_its_swing() {
    // A 1,000 Hz square wave from 0 to 0.5, like one channel's pulse: after
    // a second its mean is about 0 and its peak-to-peak about 0.5.
    let rate = 48_000u32;
    let input: Vec<_> = (0..rate as usize)
        .map(|n| {
            if n % 48 < 24 {
                frame(0.5, 0.0)
            } else {
                frame(0.0, 0.5)
            }
        })
        .collect();
    let out = filter_all(rate, &input);
    let tail = &out[out.len() - 4_800..];
    for (side, values) in [
        (
            "left",
            tail.iter().map(|f| f64::from(f.left)).collect::<Vec<_>>(),
        ),
        (
            "right",
            tail.iter().map(|f| f64::from(f.right)).collect::<Vec<_>>(),
        ),
    ] {
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let max = values.iter().copied().fold(f64::MIN, f64::max);
        let min = values.iter().copied().fold(f64::MAX, f64::min);
        assert!(mean.abs() < 1e-3, "{side} mean {mean}");
        assert!(
            (0.45..=0.55).contains(&(max - min)),
            "{side} swing {}",
            max - min
        );
        assert!(max > 0.2 && min < -0.2, "{side} centred on 0: {min}..{max}");
    }
}

#[test]
fn high_pass_silence_in_gives_exact_silence_out() {
    let out = filter_all(48_000, &vec![StereoFrame::default(); 100_000]);
    assert!(out.iter().all(|f| *f == StereoFrame::default()));
}

#[test]
fn each_side_has_its_own_capacitor() {
    for (input, quiet_left) in [(frame(0.75, 0.0), false), (frame(0.0, 0.75), true)] {
        let out = filter_all(48_000, &vec![input; 1_000]);
        for (n, f) in out.iter().enumerate() {
            let (quiet, loud) = if quiet_left {
                (f.left, f.right)
            } else {
                (f.right, f.left)
            };
            assert_eq!(quiet, 0.0, "frame {n}: the silent side stays exactly 0");
            assert!(loud > 0.0, "frame {n}");
        }
    }
}

#[test]
fn filtering_in_pieces_matches_filtering_at_once() {
    let mut rng = Rng(0x5EED_0006);
    let input = rng.frames(50_000);
    let whole = filter_all(48_000, &input);
    let mut filter = HighPass::new(48_000);
    let mut pieces = input.clone();
    let mut at = 0;
    while at < pieces.len() {
        let len = ((rng.next() % 3_000) as usize).min(pieces.len() - at);
        filter.filter(&mut pieces[at..at + len]);
        at += len;
    }
    assert_eq!(pieces, whole);
}
