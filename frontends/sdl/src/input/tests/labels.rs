//! #134 G2b: controls' names on screen (docs/tasks/GUI.md, "G2b decisions"
//! 4). Written ahead of implementation; wired in with `mod labels;` at the
//! end of `input/tests.rs`.
//!
//! `Control::label()` is the name the Controls page shows; `settings.toml`
//! keeps `Display`'s form (`key:K`, `pad:east`, `stick:up`):
//! - a key is SDL's key name, as it is: "K", "Up", "Left Shift";
//! - a pad button is "Pad " and its position name with a capital first
//!   letter, "dpad" written "D-pad": "Pad South", "Pad D-pad up";
//! - a stick direction is "Stick " and the direction: "Stick up".
//!
//! Amended for #141: a stick direction names its side, "Left stick up",
//! and is written `left_stick:up` (`axis_labels.rs` covers the right stick
//! and the triggers).

use std::collections::HashSet;

use sdl3::{gamepad::Button as PadButton, keyboard::Scancode};

use crate::input::{Control, Side, StickDirection};

const PAD_BUTTONS: [PadButton; 26] = [
    PadButton::South,
    PadButton::East,
    PadButton::West,
    PadButton::North,
    PadButton::Back,
    PadButton::Guide,
    PadButton::Start,
    PadButton::LeftStick,
    PadButton::RightStick,
    PadButton::LeftShoulder,
    PadButton::RightShoulder,
    PadButton::DPadUp,
    PadButton::DPadDown,
    PadButton::DPadLeft,
    PadButton::DPadRight,
    PadButton::Misc1,
    PadButton::Misc2,
    PadButton::Misc3,
    PadButton::Misc4,
    PadButton::Misc5,
    PadButton::Misc6,
    PadButton::RightPaddle1,
    PadButton::LeftPaddle1,
    PadButton::RightPaddle2,
    PadButton::LeftPaddle2,
    PadButton::Touchpad,
];

#[test]
fn a_key_is_sdls_key_name() {
    for (key, label) in [
        (Scancode::K, "K"),
        (Scancode::Up, "Up"),
        (Scancode::LShift, "Left Shift"),
        (Scancode::RShift, "Right Shift"),
        (Scancode::Return, "Return"),
        (Scancode::Backspace, "Backspace"),
        (Scancode::LCtrl, "Left Ctrl"),
        (Scancode::_1, "1"),
    ] {
        assert_eq!(Control::Key(key).label(), label, "{key:?}");
    }
}

#[test]
fn a_pad_button_is_pad_and_its_position() {
    for (button, label) in [
        (PadButton::South, "Pad South"),
        (PadButton::East, "Pad East"),
        (PadButton::Start, "Pad Start"),
        (PadButton::Back, "Pad Back"),
        (PadButton::LeftShoulder, "Pad Left shoulder"),
        (PadButton::RightStick, "Pad Right stick"),
        (PadButton::DPadUp, "Pad D-pad up"),
        (PadButton::DPadRight, "Pad D-pad right"),
        (PadButton::LeftPaddle1, "Pad Left paddle1"),
        (PadButton::Misc1, "Pad Misc1"),
        (PadButton::Touchpad, "Pad Touchpad"),
    ] {
        assert_eq!(Control::Pad(button).label(), label, "{button:?}");
    }
}

#[test]
fn every_pad_button_has_its_own_label() {
    let labels: HashSet<String> = PAD_BUTTONS
        .iter()
        .map(|&button| Control::Pad(button).label())
        .collect();
    assert_eq!(labels.len(), PAD_BUTTONS.len());
    for label in &labels {
        assert!(label.starts_with("Pad "), "{label}");
    }
}

#[test]
fn a_left_stick_direction_is_left_stick_and_the_direction() {
    for (direction, label) in [
        (StickDirection::Up, "Left stick up"),
        (StickDirection::Down, "Left stick down"),
        (StickDirection::Left, "Left stick left"),
        (StickDirection::Right, "Left stick right"),
    ] {
        assert_eq!(
            Control::Stick(Side::Left, direction).label(),
            label,
            "{direction:?}"
        );
    }
}

#[test]
fn the_file_keeps_its_own_names() {
    assert_eq!(Control::Key(Scancode::K).to_string(), "key:K");
    assert_eq!(Control::Pad(PadButton::DPadUp).to_string(), "pad:dpad up");
    assert_eq!(
        Control::Stick(Side::Left, StickDirection::Up).to_string(),
        "left_stick:up"
    );
}
