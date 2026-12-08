//! #107 A5: the audio queue pacer (decision 3; docs/tasks/AUDIO.md, "A5
//! test contract"). Written ahead of implementation. Time is simulated, so
//! the tests never sleep.
//!
//! `QueuePacer::new(rate)` answers two questions from the number of output
//! frames queued for the device (`queued`):
//! - `frames_to_run(queued)`: how many whole video frames to run now. Zero
//!   while the queue holds at least the target, `TARGET_FRAMES` video
//!   frames' worth of audio; otherwise the fewest that bring it up to the
//!   target, counting each video frame as 17,556 / 1,048,576 s of audio.
//!   An empty queue (after a stall or a resume) runs exactly the target's
//!   worth: never a catch-up burst.
//! - `wake_after(queued)`: how long to sleep. Zero exactly when frames are
//!   due; otherwise the time, at the output rate, until the queue holds one
//!   video frame less than the target, so that one whole frame is due on
//!   waking. It may be early by up to a microsecond, never late. Waking at
//!   the first moment the queue dips below the target instead would wake
//!   several times per video frame against a device that pulls in blocks.
//!
//! So the queue holds between two and three video frames of audio.

use std::time::Duration;

use super::super::{MCYCLES_PER_FRAME, QueuePacer, TARGET_FRAMES};

const NATIVE: u128 = 1_048_576;
const NANOS: u128 = 1_000_000_000;
const RATES: [u32; 2] = [44_100, 48_000];

/// The queue's excess over the target, in units of 1 / (rate · 1,048,576) s.
fn surplus(queued: usize, rate: u32) -> i128 {
    queued as i128 * NATIVE as i128
        - i128::from(TARGET_FRAMES) * i128::from(MCYCLES_PER_FRAME) * i128::from(rate)
}

fn model_frames_to_run(queued: usize, rate: u32) -> u32 {
    let s = surplus(queued, rate);
    let per_frame = i128::from(MCYCLES_PER_FRAME) * i128::from(rate);
    if s >= 0 {
        0
    } else {
        ((-s + per_frame - 1) / per_frame) as u32
    }
}

/// The time until the queue holds one video frame less than the target,
/// rounded down to whole nanoseconds, for a queue at or above the target.
fn time_until_a_frame_is_due(queued: usize, rate: u32) -> Duration {
    let s = surplus(queued, rate) + i128::from(MCYCLES_PER_FRAME) * i128::from(rate);
    Duration::from_nanos_u128(s as u128 * NANOS / (u128::from(rate) * NATIVE))
}

/// The target in output frames, rounded up: the smallest queue that runs
/// nothing.
fn target_frames_out(rate: u32) -> usize {
    (u128::from(TARGET_FRAMES) * u128::from(MCYCLES_PER_FRAME) * u128::from(rate)).div_ceil(NATIVE)
        as usize
}

#[test]
fn the_target_is_three_video_frames() {
    // About 50 ms. The queue dips to two frames before each top-up, which
    // still covers a device pulling 1,024 frames at a time.
    assert_eq!(TARGET_FRAMES, 3);
}

#[test]
fn an_empty_queue_runs_exactly_the_target_s_worth() {
    // After a stall, a resume or a cleared stream: no catch-up burst.
    for rate in RATES {
        let pacer = QueuePacer::new(rate);
        assert_eq!(pacer.frames_to_run(0), TARGET_FRAMES, "{rate} Hz");
        assert_eq!(pacer.wake_after(0), Duration::ZERO, "{rate} Hz");
    }
}

#[test]
fn frames_to_run_brings_the_queue_up_to_the_target() {
    for rate in RATES {
        let pacer = QueuePacer::new(rate);
        for queued in 0..=3 * target_frames_out(rate) {
            let n = pacer.frames_to_run(queued);
            assert_eq!(
                n,
                model_frames_to_run(queued, rate),
                "{rate} Hz, {queued} queued"
            );
            assert!(n <= TARGET_FRAMES, "{rate} Hz, {queued} queued");
        }
    }
}

#[test]
fn a_queue_at_or_above_the_target_runs_nothing() {
    for rate in RATES {
        let pacer = QueuePacer::new(rate);
        let target = target_frames_out(rate);
        assert_eq!(
            pacer.frames_to_run(target - 1),
            1,
            "{rate} Hz, one frame below the target"
        );
        for queued in [target, target + 1, 10 * target, usize::MAX / 2] {
            assert_eq!(pacer.frames_to_run(queued), 0, "{rate} Hz, {queued} queued");
        }
    }
}

#[test]
fn the_wake_time_is_zero_exactly_when_frames_are_due() {
    for rate in RATES {
        let pacer = QueuePacer::new(rate);
        for queued in 0..=3 * target_frames_out(rate) {
            let due = pacer.frames_to_run(queued) > 0;
            let wake = pacer.wake_after(queued);
            assert_eq!(
                wake == Duration::ZERO,
                due,
                "{rate} Hz, {queued} queued: {wake:?}"
            );
        }
    }
}

#[test]
fn the_wake_time_is_when_one_whole_frame_falls_due() {
    for rate in RATES {
        let pacer = QueuePacer::new(rate);
        let target = target_frames_out(rate);
        for queued in (target..=target + 3 * 804).chain([10 * target, 48_000 * 60]) {
            let latest = time_until_a_frame_is_due(queued, rate);
            let earliest = latest.saturating_sub(Duration::from_micros(1));
            let wake = pacer.wake_after(queued);
            assert!(
                earliest <= wake && wake <= latest,
                "{rate} Hz, {queued} queued: {wake:?} not in {earliest:?}..={latest:?}"
            );
        }
    }
}

#[test]
fn waking_on_time_with_a_steady_drain_runs_one_frame() {
    // Whatever the queue held, the drain while asleep leaves it one frame
    // short of the target (give or take a microsecond), so exactly one frame
    // runs.
    for rate in RATES {
        let pacer = QueuePacer::new(rate);
        let target = target_frames_out(rate);
        for queued in target..=target + 2 * 804 {
            let drained = pacer.wake_after(queued).as_nanos() * u128::from(rate) / NANOS;
            let left = queued - drained as usize;
            assert_eq!(
                pacer.frames_to_run(left),
                1,
                "{rate} Hz, {queued} queued, {left} left on waking"
            );
        }
    }
}

/// A device that drains the queue steadily (`blocks` is None) or pulls
/// `(frames, period_ns)` at a time, against a loop that asks the pacer, runs frames, pushes
/// their output and sleeps. The output count of n native M-cycles is
/// floor(n · rate / 1,048,576), as the resampler gives.
struct Run {
    frames: u64,
    wakes: u64,
    max_queued: usize,
}

fn simulate(rate: u32, blocks: Option<(u128, u128)>, seconds: u128) -> Run {
    let pacer = QueuePacer::new(rate);
    let consumed = |t: u128| -> u128 {
        match blocks {
            None => t * u128::from(rate) / NANOS,
            Some((pull, period_ns)) => t / period_ns * pull,
        }
    };
    let (mut t, mut mcycles, mut pushed) = (0u128, 0u128, 0u128);
    let mut run = Run {
        frames: 0,
        wakes: 0,
        max_queued: 0,
    };
    while t < seconds * NANOS {
        assert!(consumed(t) <= pushed, "{rate} Hz: underrun before {t} ns");
        let queued = (pushed - consumed(t)) as usize;
        let n = pacer.frames_to_run(queued);
        run.frames += u64::from(n);
        mcycles += u128::from(n) * u128::from(MCYCLES_PER_FRAME);
        pushed = mcycles * u128::from(rate) / NATIVE;
        let queued = (pushed - consumed(t)) as usize;
        run.max_queued = run.max_queued.max(queued);
        let wake = pacer.wake_after(queued);
        assert!(
            n > 0 || wake > Duration::ZERO,
            "{rate} Hz: a pass that does nothing at {t} ns"
        );
        t += wake.as_nanos();
        run.wakes += 1;
    }
    run
}

/// Video frames due in `seconds` of emulated time.
fn frames_in(seconds: u128) -> u64 {
    (seconds * 4_194_304 / 70_224) as u64
}

#[test]
fn an_hour_of_steady_playback_never_runs_dry_and_keeps_emulated_time() {
    for rate in RATES {
        let run = simulate(rate, None, 3_600);
        let expected = frames_in(3_600);
        assert!(
            run.frames.abs_diff(expected) <= u64::from(TARGET_FRAMES) + 1,
            "{rate} Hz: {} frames, {expected} expected",
            run.frames
        );
        assert!(
            run.max_queued <= target_frames_out(rate) + 805,
            "{rate} Hz: up to {} queued",
            run.max_queued
        );
        assert!(
            run.wakes <= run.frames + 1,
            "{rate} Hz: {} wakes for {} frames",
            run.wakes,
            run.frames
        );
    }
}

#[test]
fn a_device_pulling_in_blocks_never_runs_dry() {
    // 10 ms blocks (WASAPI's usual period) and 1,024-frame blocks.
    for (rate, pull, period) in [
        (48_000, 480, 10_000_000),
        (44_100, 441, 10_000_000),
        (48_000, 1_024, 21_333_333),
    ] {
        let run = simulate(rate, Some((pull, period)), 600);
        let expected = frames_in(600);
        assert!(
            run.frames.abs_diff(expected) <= u64::from(TARGET_FRAMES) + 2,
            "{rate} Hz / {pull}: {} frames, {expected} expected",
            run.frames
        );
        assert!(
            run.max_queued <= target_frames_out(rate) + 805 + pull as usize,
            "{rate} Hz / {pull}: up to {} queued",
            run.max_queued
        );
        // About one wake per video frame: no polling while a block is due.
        assert!(
            run.wakes <= run.frames + run.frames / 10,
            "{rate} Hz / {pull}: {} wakes for {} frames",
            run.wakes,
            run.frames
        );
    }
}
