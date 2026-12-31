//! #139: how long the loop may wait for an event (docs/tasks/GUI.md, "#139
//! decisions" 1 and "#139 test contract"). Written ahead of implementation;
//! wired in with `#[cfg(test)] mod tests;` at the end of `idle.rs`.
//!
//! `idle_wait(now, repaint, due)` gives the wait in whole milliseconds, as
//! `wait_event_timeout` takes it, or `None` for no limit (`wait_event`).
//! - `repaint` is egui's `repaint_delay`; `Duration::MAX` asks for nothing.
//! - `due` is the application's own due times: the next notice change, for
//!   one.
//! - The earliest of them sets the wait; one already passed gives 0.
//! - A fraction of a millisecond is rounded up, so the loop never spins.
//! - A wait longer than `u32::MAX` ms is capped there.

use std::time::{Duration, Instant};

use super::idle_wait;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

const NOTHING: [Instant; 0] = [];

#[test]
fn with_nothing_due_and_nothing_to_repaint_the_wait_has_no_limit() {
    let now = Instant::now();
    assert_eq!(idle_wait(now, Duration::MAX, NOTHING), None);
}

#[test]
fn egui_s_repaint_delay_limits_the_wait() {
    let now = Instant::now();
    assert_eq!(idle_wait(now, ms(250), NOTHING), Some(250));
    assert_eq!(idle_wait(now, Duration::from_secs(2), NOTHING), Some(2000));
}

#[test]
fn a_due_time_limits_the_wait() {
    let now = Instant::now();
    assert_eq!(idle_wait(now, Duration::MAX, [now + ms(1500)]), Some(1500));
    assert_eq!(
        idle_wait(now, Duration::MAX, vec![now + ms(5000)]),
        Some(5000)
    );
}

#[test]
fn the_earliest_of_the_repaint_and_every_due_time_wins() {
    let now = Instant::now();
    let due = [now + ms(1500), now + ms(100), now + ms(900)];
    assert_eq!(idle_wait(now, Duration::MAX, due), Some(100), "a due time");
    assert_eq!(idle_wait(now, ms(250), due), Some(100), "a due time first");
    assert_eq!(idle_wait(now, ms(50), due), Some(50), "the repaint first");
    assert_eq!(
        idle_wait(now, ms(100), [now + ms(100)]),
        Some(100),
        "both at once"
    );
}

#[test]
fn a_due_time_already_passed_or_a_zero_repaint_gives_no_wait() {
    let now = Instant::now();
    let later = now + ms(10);
    assert_eq!(idle_wait(later, Duration::MAX, [now]), Some(0), "passed");
    assert_eq!(idle_wait(now, Duration::MAX, [now]), Some(0), "due now");
    assert_eq!(
        idle_wait(later, ms(250), [later + ms(500), now]),
        Some(0),
        "one of several passed"
    );
    assert_eq!(
        idle_wait(now, Duration::ZERO, NOTHING),
        Some(0),
        "repaint now"
    );
}

#[test]
fn a_fraction_of_a_millisecond_is_rounded_up() {
    let now = Instant::now();
    let us = Duration::from_micros;
    assert_eq!(idle_wait(now, us(300), NOTHING), Some(1), "0.3 ms");
    assert_eq!(idle_wait(now, us(16_200), NOTHING), Some(17), "16.2 ms");
    assert_eq!(
        idle_wait(now, us(16_000), NOTHING),
        Some(16),
        "16 ms exactly"
    );
    assert_eq!(
        idle_wait(now, Duration::from_nanos(1), NOTHING),
        Some(1),
        "1 ns"
    );
    assert_eq!(
        idle_wait(now, Duration::MAX, [now + us(300)]),
        Some(1),
        "a due time 0.3 ms ahead"
    );
    assert_eq!(
        idle_wait(now, Duration::MAX, [now + us(16_200)]),
        Some(17),
        "a due time 16.2 ms ahead"
    );
}

#[test]
fn a_wait_longer_than_u32_max_milliseconds_is_capped_there() {
    let now = Instant::now();
    // u32::MAX ms is about 49.7 days.
    let long = Duration::from_secs(60 * 24 * 60 * 60);
    assert_eq!(idle_wait(now, long, NOTHING), Some(u32::MAX), "a repaint");
    assert_eq!(
        idle_wait(now, Duration::MAX, [now + long]),
        Some(u32::MAX),
        "a due time"
    );
    let just = Duration::from_millis(u64::from(u32::MAX));
    assert_eq!(idle_wait(now, just, NOTHING), Some(u32::MAX), "exactly");
    assert_eq!(
        idle_wait(now, just - ms(1), NOTHING),
        Some(u32::MAX - 1),
        "just under"
    );
}
