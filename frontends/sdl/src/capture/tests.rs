//! #134 G2b: the keyboard side of a capture (docs/tasks/GUI.md, "G2b
//! amendment: a captured key is committed on release"). Written ahead of
//! implementation; wired in with `#[cfg(test)] mod tests;` at the end of
//! `capture.rs`.
//!
//! A `Capture` waits for a key for one Game Boy button:
//! - the first key pressed becomes the pending key, and `key_up` of that key
//!   returns it to be committed; nothing is pending afterwards;
//! - while a key is pending, other presses and releases change nothing;
//! - a release with nothing pending commits nothing (the Enter that pressed
//!   "+ Add");
//! - `drop_pending` forgets the pending key, for when the window loses the
//!   focus and its release may never arrive.

use gameboy_emu::memory::Button;
use sdl3::keyboard::Scancode;

use super::Capture;

/// Presses and releases `key`, returning what the release commits.
fn tap(capture: &mut Capture, key: Scancode) -> Option<Scancode> {
    capture.key_down(key);
    capture.key_up(key)
}

#[test]
fn the_button_is_kept() {
    for button in [Button::Up, Button::A, Button::Select] {
        assert_eq!(Capture::new(button).button(), button);
    }
}

#[test]
fn a_key_is_committed_when_it_is_released() {
    let mut capture = Capture::new(Button::A);
    capture.key_down(Scancode::K);
    assert_eq!(capture.key_up(Scancode::K), Some(Scancode::K));
}

#[test]
fn a_release_of_another_key_commits_nothing() {
    let mut capture = Capture::new(Button::A);
    capture.key_down(Scancode::K);
    assert_eq!(capture.key_up(Scancode::J), None, "J was never pressed");
    assert_eq!(
        capture.key_up(Scancode::K),
        Some(Scancode::K),
        "K is still pending"
    );
}

#[test]
fn a_release_with_nothing_pending_commits_nothing() {
    // The Enter that pressed "+ Add" is released during the capture.
    let mut capture = Capture::new(Button::Start);
    assert_eq!(capture.key_up(Scancode::Return), None);
    assert_eq!(
        tap(&mut capture, Scancode::Q),
        Some(Scancode::Q),
        "the capture still takes the next key"
    );
}

#[test]
fn a_chord_commits_its_first_key() {
    // Ctrl+M: M is pressed and released while Left Ctrl is held.
    let mut capture = Capture::new(Button::Down);
    capture.key_down(Scancode::LCtrl);
    capture.key_down(Scancode::M);
    assert_eq!(capture.key_up(Scancode::M), None, "M is not pending");
    assert_eq!(capture.key_up(Scancode::LCtrl), Some(Scancode::LCtrl));
}

#[test]
fn a_chord_released_in_the_other_order_commits_its_first_key() {
    let mut capture = Capture::new(Button::Down);
    capture.key_down(Scancode::LCtrl);
    capture.key_down(Scancode::M);
    assert_eq!(capture.key_up(Scancode::LCtrl), Some(Scancode::LCtrl));
    assert_eq!(
        capture.key_up(Scancode::M),
        None,
        "M's release comes after the commit"
    );
}

#[test]
fn after_a_commit_nothing_is_pending() {
    // A refused key (F11) leaves the capture waiting for the next one.
    let mut capture = Capture::new(Button::B);
    assert_eq!(tap(&mut capture, Scancode::F11), Some(Scancode::F11));
    assert_eq!(
        capture.key_up(Scancode::F11),
        None,
        "a second release of F11"
    );
    assert_eq!(tap(&mut capture, Scancode::Z), Some(Scancode::Z));
}

#[test]
fn a_dropped_key_is_not_committed_and_the_next_key_is_captured() {
    // The window loses the focus while K is held.
    let mut capture = Capture::new(Button::A);
    capture.key_down(Scancode::K);
    capture.drop_pending();
    assert_eq!(capture.key_up(Scancode::K), None);
    assert_eq!(tap(&mut capture, Scancode::X), Some(Scancode::X));
}

#[test]
fn dropping_with_nothing_pending_changes_nothing() {
    let mut capture = Capture::new(Button::A);
    capture.drop_pending();
    assert_eq!(capture.button(), Button::A);
    assert_eq!(tap(&mut capture, Scancode::X), Some(Scancode::X));
}
