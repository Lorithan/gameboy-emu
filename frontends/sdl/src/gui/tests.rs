//! #133 G0: the pad in the GUI (docs/tasks/GUI.md, "G0 test contract").
//! Written ahead of implementation.
//!
//! The D-pad and the left stick move egui's focus with the arrow keys, and
//! South confirms with Enter (decision 9). East, Start and Guide are routed
//! before egui (see `routing`), so they and every other button send nothing.
//!
//! Amended for #141: `axis_key` replaces `stick_key`. Only the left stick
//! moves the focus; the right stick and the triggers send nothing.

use egui::Key;
use sdl3::gamepad::Button as PadButton;

use sdl3::keyboard::Scancode;

use super::{axis_key, pad_key};
use crate::input::{Control, Side, StickDirection};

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
        assert_eq!(
            axis_key(Control::Stick(Side::Left, direction)),
            Some(key),
            "{direction:?}"
        );
    }
}

#[test]
fn the_right_stick_and_the_triggers_send_nothing() {
    let mut controls: Vec<Control> = [
        StickDirection::Up,
        StickDirection::Down,
        StickDirection::Left,
        StickDirection::Right,
    ]
    .into_iter()
    .map(|direction| Control::Stick(Side::Right, direction))
    .collect();
    controls.extend([
        Control::Trigger(Side::Left),
        Control::Trigger(Side::Right),
        // Keys and pad buttons reach egui by their own routes.
        Control::Key(Scancode::Up),
        Control::Pad(PadButton::DPadUp),
    ]);
    for control in controls {
        assert_eq!(axis_key(control), None, "{control}");
    }
}

mod library;

mod menu;

mod notice_frame;
