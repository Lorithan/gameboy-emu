//! #133 G0: the pad in the GUI (docs/tasks/GUI.md, "G0 test contract").
//! Written ahead of implementation.
//!
//! The D-pad and the left stick move egui's focus with the arrow keys, and
//! South confirms with Enter (decision 9). East, Start and Guide are routed
//! before egui (see `routing`), so they and every other button send nothing.

use egui::Key;
use sdl3::gamepad::Button as PadButton;

use super::{pad_key, stick_key};
use crate::input::StickDirection;

#[test]
fn the_dpad_moves_focus() {
    for (button, key) in [
        (PadButton::DPadUp, Key::ArrowUp),
        (PadButton::DPadDown, Key::ArrowDown),
        (PadButton::DPadLeft, Key::ArrowLeft),
        (PadButton::DPadRight, Key::ArrowRight),
    ] {
        assert_eq!(pad_key(button), Some(key), "{button:?}");
    }
}

#[test]
fn south_confirms() {
    assert_eq!(pad_key(PadButton::South), Some(Key::Enter));
}

#[test]
fn every_other_button_sends_nothing() {
    for button in [
        PadButton::East,
        PadButton::West,
        PadButton::North,
        PadButton::Start,
        PadButton::Back,
        PadButton::Guide,
        PadButton::LeftShoulder,
        PadButton::RightShoulder,
        PadButton::LeftStick,
        PadButton::RightStick,
    ] {
        assert_eq!(pad_key(button), None, "{button:?}");
    }
}

#[test]
fn the_stick_moves_focus() {
    for (direction, key) in [
        (StickDirection::Up, Key::ArrowUp),
        (StickDirection::Down, Key::ArrowDown),
        (StickDirection::Left, Key::ArrowLeft),
        (StickDirection::Right, Key::ArrowRight),
    ] {
        assert_eq!(stick_key(direction), key, "{direction:?}");
    }
}

mod library;

mod menu;

mod notice_frame;
