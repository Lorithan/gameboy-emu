//! #108 A6: the pure parts of audio output (docs/tasks/AUDIO.md, "A6 test
//! contract"). Written ahead of implementation. Time is simulated with
//! `Instant` arithmetic, so the tests never sleep.
//!
//! - `interleave` appends each frame as its left then right sample.
//! - `AudioStats` counts underruns and the queue's range for the
//!   session-end report. An observation counts only once something has been
//!   pushed since the start or the last clear; an observation of an empty
//!   queue then is an underrun.
//! - `DeviceWatch` decides whether the device is still playing. The queue
//!   drains when an observation is below the last level seen (after a push or
//!   the previous observation). With something queued and no drain for
//!   `STALL_TIME`, the device is lost; any later drain means it is playing
//!   again. A push is never a drain, and an empty queue never stalls.

use std::time::{Duration, Instant};

use gameboy_emu::audio::StereoFrame;

use super::super::{AudioStats, DeviceWatch, STALL_TIME, interleave};

const MS: Duration = Duration::from_millis(1);

fn frame(left: f32, right: f32) -> StereoFrame {
    StereoFrame { left, right }
}

// --------------------------------------------------------------- interleave

#[test]
fn interleave_puts_left_then_right_for_each_frame() {
    let mut out = Vec::new();
    interleave(
        &[frame(0.1, -0.1), frame(0.2, -0.2), frame(0.3, -0.3)],
        &mut out,
    );
    assert_eq!(out, [0.1, -0.1, 0.2, -0.2, 0.3, -0.3]);
}

#[test]
fn interleave_appends_to_what_the_caller_holds() {
    let mut out = vec![9.0, 8.0];
    interleave(&[frame(0.5, 0.25)], &mut out);
    interleave(&[], &mut out);
    assert_eq!(out, [9.0, 8.0, 0.5, 0.25]);
}

// -------------------------------------------------------------- AudioStats

#[test]
fn fresh_stats_report_nothing() {
    let stats = AudioStats::new();
    assert_eq!(stats.underruns(), 0);
    assert_eq!(stats.queue_range(), None);
}

#[test]
fn the_empty_queue_before_the_first_push_is_not_an_underrun() {
    let mut stats = AudioStats::new();
    stats.observe(0);
    stats.observe(0);
    assert_eq!(stats.underruns(), 0);
    assert_eq!(stats.queue_range(), None, "nothing counts before a push");
}

#[test]
fn the_range_covers_every_observation_after_a_push() {
    let mut stats = AudioStats::new();
    stats.pushed();
    for queued in [2_411, 1_607, 3_000, 1_700] {
        stats.observe(queued);
        stats.pushed();
    }
    assert_eq!(stats.queue_range(), Some((1_607, 3_000)));
    assert_eq!(stats.underruns(), 0);
}

#[test]
fn each_empty_observation_after_a_push_is_an_underrun() {
    let mut stats = AudioStats::new();
    stats.pushed();
    stats.observe(0);
    stats.observe(0);
    stats.pushed();
    stats.observe(1_600);
    stats.observe(0);
    assert_eq!(stats.underruns(), 3);
    assert_eq!(stats.queue_range(), Some((0, 1_600)));
}

#[test]
fn after_a_clear_nothing_counts_until_the_next_push() {
    // Pause and resume clear the stream: the empty queue that follows is
    // expected, not an underrun.
    let mut stats = AudioStats::new();
    stats.pushed();
    stats.observe(2_000);
    stats.cleared();
    stats.observe(0);
    assert_eq!(stats.underruns(), 0);
    assert_eq!(
        stats.queue_range(),
        Some((2_000, 2_000)),
        "the range is kept"
    );
    stats.pushed();
    stats.observe(0);
    assert_eq!(stats.underruns(), 1);
}

// ------------------------------------------------------------- DeviceWatch

#[test]
fn the_stall_time_is_a_fraction_of_a_second() {
    assert!(
        STALL_TIME >= 100 * MS && STALL_TIME <= 1_000 * MS,
        "{STALL_TIME:?}"
    );
}

#[test]
fn a_device_that_keeps_draining_keeps_playing() {
    // Ten minutes of the loop: observe, push a frame's worth, sleep ~16.7 ms
    // while the device drains 803 or 804 frames.
    let start = Instant::now();
    let mut watch = DeviceWatch::new(start);
    let mut queued = 0usize;
    for pass in 0..36_000u32 {
        let now = start + Duration::from_micros(u64::from(pass) * 16_742);
        assert!(watch.observe(now, queued), "pass {pass}");
        queued += if pass == 0 { 2_411 } else { 804 };
        watch.pushed(queued);
        queued -= 803 + (pass % 2) as usize;
    }
}

#[test]
fn a_queue_that_stops_draining_is_lost_after_the_stall_time() {
    let start = Instant::now();
    let mut watch = DeviceWatch::new(start);
    watch.pushed(2_411);
    assert!(watch.observe(start + 10 * MS, 2_000), "a drain");
    // From the drain at 10 ms the queue holds still.
    assert!(
        watch.observe(start + 10 * MS + STALL_TIME - MS, 2_000),
        "1 ms short"
    );
    assert!(
        !watch.observe(start + 10 * MS + STALL_TIME, 2_000),
        "the stall time"
    );
    assert!(
        !watch.observe(start + 10 * MS + 2 * STALL_TIME, 2_000),
        "still lost"
    );
}

#[test]
fn pushes_are_not_drains() {
    // A loop that keeps pushing into a queue nobody plays: the level only
    // ever rises, so the device is lost after the stall time.
    let start = Instant::now();
    let mut watch = DeviceWatch::new(start);
    let mut queued = 0;
    let mut lost_at = None;
    for pass in 0..60u32 {
        let now = start + Duration::from_millis(u64::from(pass) * 10);
        if !watch.observe(now, queued) {
            lost_at = Some(now - start);
            break;
        }
        queued += 804;
        watch.pushed(queued);
    }
    let lost_at = lost_at.expect("never lost");
    assert!(
        STALL_TIME <= lost_at && lost_at < STALL_TIME + 10 * MS,
        "lost at {lost_at:?}: the first pass at or after the stall time"
    );
}

#[test]
fn an_empty_queue_never_stalls() {
    // Nothing queued means nothing to drain: an underrun, not a lost device.
    let start = Instant::now();
    let mut watch = DeviceWatch::new(start);
    for ms in (0..5_000).step_by(17) {
        assert!(watch.observe(start + ms * MS, 0), "{ms} ms");
    }
    watch.pushed(800);
    assert!(watch.observe(start + 5_000 * MS, 0), "drained to empty");
    assert!(watch.observe(start + 10_000 * MS, 0), "and stays empty");
}

#[test]
fn a_lost_device_plays_again_at_the_first_drain() {
    let start = Instant::now();
    let mut watch = DeviceWatch::new(start);
    watch.pushed(2_411);
    assert!(!watch.observe(start + STALL_TIME, 2_411), "lost");
    assert!(!watch.observe(start + 5 * STALL_TIME, 2_411), "still lost");
    let back = start + 5 * STALL_TIME + MS;
    assert!(watch.observe(back, 2_410), "one frame drained");
    // The stall clock restarts from that drain.
    assert!(watch.observe(back + STALL_TIME - MS, 2_410));
    assert!(!watch.observe(back + STALL_TIME, 2_410));
}

#[test]
fn restart_forgets_the_level_and_restarts_the_stall_clock() {
    // After a clear (pause, resume, reconnect) the queue is empty, which is
    // not a drain, and the time before the clear does not count.
    let start = Instant::now();
    let mut watch = DeviceWatch::new(start);
    watch.pushed(2_411);
    let resumed = start + 10 * STALL_TIME;
    watch.restart(resumed);
    assert!(watch.observe(resumed, 0), "the cleared queue");
    watch.pushed(2_411);
    assert!(
        watch.observe(resumed + STALL_TIME - MS, 2_411),
        "1 ms short of a stall"
    );
    assert!(!watch.observe(resumed + STALL_TIME, 2_411));
}

#[test]
fn a_clear_while_lost_is_not_a_recovery() {
    // Emptying the queue says nothing about the device: only a drain of
    // audio pushed after the clear does.
    let start = Instant::now();
    let mut watch = DeviceWatch::new(start);
    watch.pushed(2_411);
    assert!(!watch.observe(start + STALL_TIME, 2_411), "lost");
    let cleared = start + 2 * STALL_TIME;
    watch.restart(cleared);
    assert!(
        !watch.observe(cleared, 0),
        "the cleared queue is not a drain"
    );
    watch.pushed(2_411);
    assert!(!watch.observe(cleared + 10 * MS, 2_411), "nothing played");
    assert!(watch.observe(cleared + 20 * MS, 2_000), "a real drain");
}
