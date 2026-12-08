//! #107 A5: volume and mute gain, and the pipeline the session runs once
//! per video frame (docs/tasks/AUDIO.md, "A5 test contract"). Written ahead
//! of implementation.
//!
//! `gain(volume, muted)` gives the factor for a volume step from 0 to
//! `MAX_VOLUME`. `AudioPipeline` resamples native frames, then high-pass
//! filters them, then multiplies both sides by the gain, in that order
//! (decision 4).

use gameboy_emu::audio::{HighPass, Resampler, StereoFrame};

use super::{AudioPipeline, MAX_VOLUME, gain};

const NATIVE: usize = 1_048_576;
const MCYCLES_PER_FRAME: usize = 17_556;

fn frame(left: f32, right: f32) -> StereoFrame {
    StereoFrame { left, right }
}

/// Varied, repeatable mixer levels (integers in −480..=480 over 480).
fn levels(seed: u64, n: usize) -> Vec<StereoFrame> {
    let mut x = seed;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % 961) as f32 / 480.0 - 1.0
    };
    (0..n).map(|_| frame(next(), next())).collect()
}

#[test]
fn there_is_at_least_one_volume_step_above_zero() {
    const { assert!(MAX_VOLUME >= 1) };
}

#[test]
fn volume_zero_gives_a_gain_of_exactly_zero() {
    assert_eq!(gain(0, false), 0.0);
    assert_eq!(gain(0, true), 0.0);
}

#[test]
fn mute_gives_a_gain_of_exactly_zero_at_every_volume() {
    for volume in 0..=MAX_VOLUME {
        assert_eq!(gain(volume, true), 0.0, "volume {volume}");
    }
}

#[test]
fn the_gain_rises_with_every_volume_step() {
    for volume in 1..=MAX_VOLUME {
        assert!(
            gain(volume, false) > gain(volume - 1, false),
            "step {} to {volume}",
            volume - 1
        );
    }
}

#[test]
fn full_volume_is_a_gain_of_exactly_one() {
    // The loudest setting passes the filtered signal unchanged: no boost.
    assert_eq!(gain(MAX_VOLUME, false), 1.0);
}

#[test]
fn the_pipeline_resamples_then_filters_then_applies_the_gain_and_headroom() {
    // Compared exactly with the stages run by hand, over calls of a video
    // frame's native frames, so a stage out of order or skipped fails. The
    // headroom halves the output (A7, 2026-12-08): the filter can swing a
    // full-scale input to ±2. Halving is exact, so its order does not matter.
    let input = levels(0xA5_0001, 120 * MCYCLES_PER_FRAME);
    for rate in [44_100u32, 48_000] {
        for volume in [1, MAX_VOLUME / 2, MAX_VOLUME] {
            let g = gain(volume, false);
            let mut pipeline = AudioPipeline::new(rate);
            let mut actual = Vec::new();
            for video_frame in input.chunks(MCYCLES_PER_FRAME) {
                pipeline.process(video_frame, g, &mut actual);
            }

            let mut expected = Vec::new();
            Resampler::new(rate).resample(&input, &mut expected);
            HighPass::new(rate).filter(&mut expected);
            for f in &mut expected {
                *f = frame(f.left * g * 0.5, f.right * g * 0.5);
            }
            assert_eq!(actual, expected, "{rate} Hz, volume {volume}");
        }
    }
}

#[test]
fn full_volume_never_goes_beyond_full_scale() {
    // The worst case for the filter: a long full-scale level on one side
    // (all four DACs on and silent give +1), then a jump to the other. The
    // filter's output nears ±2 there, so without the headroom it would clip.
    for rate in [44_100u32, 48_000] {
        let mut pipeline = AudioPipeline::new(rate);
        let mut out = Vec::new();
        for level in [1.0, -1.0, 1.0] {
            let input = vec![frame(level, -level); 2 * NATIVE];
            pipeline.process(&input, gain(MAX_VOLUME, false), &mut out);
        }
        let peak = out
            .iter()
            .map(|f| f.left.abs().max(f.right.abs()))
            .fold(0.0f32, f32::max);
        assert!(peak <= 1.0, "{rate} Hz: peak {peak}");
        assert!(
            peak > 0.99,
            "{rate} Hz: peak {peak}; the worst case was not reached"
        );
    }
}

#[test]
fn the_pipeline_gives_the_output_rate_exactly() {
    // 803 or 804 outputs per video frame at 48 kHz, and exactly 48,000 per
    // 1,048,576 native frames in total.
    let silent = vec![StereoFrame::default(); MCYCLES_PER_FRAME];
    let mut pipeline = AudioPipeline::new(48_000);
    let mut out = Vec::new();
    let mut total = 0usize;
    for n in 1..=600usize {
        pipeline.process(&silent, 1.0, &mut out);
        assert!(
            matches!(out.len(), 803 | 804),
            "video frame {n}: {}",
            out.len()
        );
        total += out.len();
        out.clear();
        assert_eq!(
            total,
            n * MCYCLES_PER_FRAME * 48_000 / NATIVE,
            "after {n} video frames"
        );
    }
}

#[test]
fn the_pipeline_turns_silence_into_exact_silence() {
    let silent = vec![StereoFrame::default(); MCYCLES_PER_FRAME];
    let mut pipeline = AudioPipeline::new(48_000);
    let mut out = Vec::new();
    for _ in 0..120 {
        pipeline.process(&silent, gain(MAX_VOLUME, false), &mut out);
    }
    assert!(!out.is_empty());
    assert!(out.iter().all(|f| *f == StereoFrame::default()));
}

#[test]
fn volume_zero_and_mute_give_exact_silence_from_loud_input() {
    let input = levels(0xA5_0002, 60 * MCYCLES_PER_FRAME);
    for g in [gain(0, false), gain(MAX_VOLUME, true)] {
        let mut pipeline = AudioPipeline::new(48_000);
        let mut out = Vec::new();
        for video_frame in input.chunks(MCYCLES_PER_FRAME) {
            pipeline.process(video_frame, g, &mut out);
        }
        assert!(!out.is_empty());
        assert!(
            out.iter().all(|f| f.left == 0.0 && f.right == 0.0),
            "gain {g}"
        );
    }
}

#[test]
fn the_pipeline_appends_to_what_the_caller_holds() {
    let held = frame(0.5, -0.5);
    let mut pipeline = AudioPipeline::new(48_000);
    let mut out = vec![held; 3];
    pipeline.process(&levels(0xA5_0003, 1_000), 1.0, &mut out);
    assert_eq!(out.len(), 3 + 45, "1,000 native frames give 45 at 48 kHz");
    assert_eq!(&out[..3], &[held; 3], "frames already held are untouched");
}

mod output;
mod renders;
