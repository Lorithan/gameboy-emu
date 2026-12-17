//! #123 G2a: repeats for a held gamepad direction (docs/tasks/GUI.md, "G2a
//! decisions" 10). Written ahead of implementation.
//!
//! A held direction (an arrow key, which is what the D-pad and the stick
//! give the GUI) first repeats `REPEAT_DELAY` after its press, then every
//! `REPEAT_INTERVAL`, measured from when each was due, so the rate does not
//! depend on the frame rate. `due` gives at most one repeat a call: after a
//! stall the next comes one interval later, not in a burst. Releasing the
//! held direction, or `clear`, stops it; pressing another direction takes
//! its place and starts the delay again. Other keys never repeat.

use std::time::{Duration, Instant};

use egui::Key;

use super::{KeyRepeat, REPEAT_DELAY, REPEAT_INTERVAL};

const DIRECTIONS: [Key; 4] = [
    Key::ArrowUp,
    Key::ArrowDown,
    Key::ArrowLeft,
    Key::ArrowRight,
];

fn held(key: Key) -> (KeyRepeat, Instant) {
    let t0 = Instant::now();
    let mut repeat = KeyRepeat::new();
    repeat.press(key, t0);
    (repeat, t0)
}

#[test]
fn the_delay_and_interval_are_half_a_second_and_30_a_second() {
    assert_eq!(REPEAT_DELAY, Duration::from_millis(500));
    let per_second = Duration::from_secs(1).as_secs_f64() / REPEAT_INTERVAL.as_secs_f64();
    assert!((per_second - 30.0).abs() < 0.1, "{per_second} a second");
}

#[test]
fn nothing_repeats_before_anything_is_pressed() {
    let mut repeat = KeyRepeat::new();
    assert_eq!(repeat.due(Instant::now() + Duration::from_secs(10)), None);
}

#[test]
fn a_held_direction_first_repeats_after_the_delay() {
    for key in DIRECTIONS {
        let (mut repeat, t0) = held(key);
        assert_eq!(repeat.due(t0), None, "{key:?} at the press");
        assert_eq!(
            repeat.due(t0 + REPEAT_DELAY - Duration::from_millis(1)),
            None,
            "{key:?} just before the delay"
        );
        assert_eq!(repeat.due(t0 + REPEAT_DELAY), Some(key), "{key:?}");
    }
}

#[test]
fn then_it_repeats_once_an_interval() {
    let (mut repeat, t0) = held(Key::ArrowRight);
    let first = t0 + REPEAT_DELAY;
    assert_eq!(repeat.due(first), Some(Key::ArrowRight));
    for n in 1..=10u32 {
        let due = first + REPEAT_INTERVAL * n;
        assert_eq!(
            repeat.due(due - Duration::from_millis(1)),
            None,
            "before {n}"
        );
        assert_eq!(repeat.due(due), Some(Key::ArrowRight), "repeat {n}");
        assert_eq!(repeat.due(due), None, "a second call at {n}");
    }
}

#[test]
fn the_rate_does_not_depend_on_the_frame_rate() {
    for frame_ms in [1, 7, 10, 16, 25] {
        let (mut repeat, t0) = held(Key::ArrowDown);
        let start = t0 + REPEAT_DELAY;
        let frame = Duration::from_millis(frame_ms);
        let mut count = 0;
        let mut now = start;
        while now < start + Duration::from_secs(1) {
            count += usize::from(repeat.due(now).is_some());
            now += frame;
        }
        assert!(
            (29..=31).contains(&count),
            "{count} at {frame_ms} ms frames"
        );
    }
}

#[test]
fn a_stall_gives_one_repeat_not_a_burst() {
    let (mut repeat, t0) = held(Key::ArrowUp);
    let late = t0 + REPEAT_DELAY + REPEAT_INTERVAL * 10 + Duration::from_millis(5);
    assert_eq!(repeat.due(late), Some(Key::ArrowUp));
    assert_eq!(repeat.due(late), None, "no burst");
    assert_eq!(repeat.due(late + REPEAT_INTERVAL / 2), None, "no burst");
    assert_eq!(repeat.due(late + REPEAT_INTERVAL), Some(Key::ArrowUp));
}

#[test]
fn releasing_the_held_direction_stops_it() {
    for key in DIRECTIONS {
        let (mut repeat, t0) = held(key);
        assert_eq!(repeat.due(t0 + REPEAT_DELAY), Some(key));
        repeat.release(key);
        assert_eq!(repeat.due(t0 + REPEAT_DELAY * 4), None, "{key:?}");
    }
}

#[test]
fn releasing_another_key_does_not_stop_it() {
    let (mut repeat, t0) = held(Key::ArrowLeft);
    for key in [Key::ArrowRight, Key::ArrowUp, Key::Enter] {
        repeat.release(key);
    }
    assert_eq!(repeat.due(t0 + REPEAT_DELAY), Some(Key::ArrowLeft));
}

#[test]
fn clear_stops_it() {
    let (mut repeat, t0) = held(Key::ArrowDown);
    repeat.clear();
    assert_eq!(repeat.due(t0 + REPEAT_DELAY * 4), None);
}

#[test]
fn another_direction_takes_its_place_and_starts_the_delay_again() {
    let (mut repeat, t0) = held(Key::ArrowDown);
    assert_eq!(repeat.due(t0 + REPEAT_DELAY), Some(Key::ArrowDown));
    let t1 = t0 + REPEAT_DELAY + Duration::from_millis(10);
    repeat.press(Key::ArrowRight, t1);
    assert_eq!(repeat.due(t1 + REPEAT_INTERVAL), None, "the delay again");
    assert_eq!(repeat.due(t1 + REPEAT_DELAY), Some(Key::ArrowRight));
    repeat.release(Key::ArrowDown);
    assert_eq!(
        repeat.due(t1 + REPEAT_DELAY + REPEAT_INTERVAL),
        Some(Key::ArrowRight),
        "the old direction's release changes nothing"
    );
}

#[test]
fn pressing_the_held_direction_again_starts_the_delay_again() {
    let (mut repeat, t0) = held(Key::ArrowUp);
    assert_eq!(repeat.due(t0 + REPEAT_DELAY), Some(Key::ArrowUp));
    let t1 = t0 + REPEAT_DELAY + Duration::from_millis(10);
    repeat.press(Key::ArrowUp, t1);
    assert_eq!(repeat.due(t1 + REPEAT_INTERVAL), None);
    assert_eq!(repeat.due(t1 + REPEAT_DELAY), Some(Key::ArrowUp));
}

#[test]
fn other_keys_never_repeat() {
    for key in [
        Key::Enter,
        Key::Escape,
        Key::Space,
        Key::Tab,
        Key::Backspace,
    ] {
        let t0 = Instant::now();
        let mut repeat = KeyRepeat::new();
        repeat.press(key, t0);
        assert_eq!(repeat.due(t0 + REPEAT_DELAY * 4), None, "{key:?}");
    }
}

#[test]
fn next_due_says_when_the_next_repeat_is_due() {
    let (mut repeat, t0) = held(Key::ArrowUp);
    assert_eq!(repeat.next_due(), Some(t0 + REPEAT_DELAY));
    repeat.due(t0 + REPEAT_DELAY);
    assert_eq!(repeat.next_due(), Some(t0 + REPEAT_DELAY + REPEAT_INTERVAL));
    repeat.release(Key::ArrowUp);
    assert_eq!(repeat.next_due(), None);
    assert_eq!(KeyRepeat::new().next_due(), None);
}
