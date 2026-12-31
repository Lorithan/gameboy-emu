//! #140: a chip's text beside its icon (docs/tasks/GUI.md, "#140 test
//! contract"). Written ahead of implementation; wired in with
//! `mod short_labels;` at the end of `input/tests.rs`.
//!
//! `Control::short_label()` drops the "Pad " and "Stick " of `label()`, which
//! notices keep using:
//! - a key's is its label: "K", "Left Ctrl";
//! - a pad button's is its position: "South", "D-pad up", "Left shoulder";
//! - a stick direction's is the direction: "Up".
//!
//! Amended for #141: a stick direction's short label starts with its side's
//! letter, "L up" (`axis_labels.rs` covers the right stick and the triggers).

use sdl3::{gamepad::Button as PadButton, keyboard::Scancode};

use crate::input::{Control, Side, StickDirection};

#[test]
fn a_keys_short_label_is_its_label() {
    for key in [
        Scancode::K,
        Scancode::Up,
        Scancode::LCtrl,
        Scancode::RShift,
        Scancode::Return,
        Scancode::_1,
    ] {
        let control = Control::Key(key);
        assert_eq!(control.short_label(), control.label(), "{key:?}");
    }
}

#[test]
fn a_pad_buttons_short_label_is_its_position() {
    for (button, label) in [
        (PadButton::South, "South"),
        (PadButton::East, "East"),
        (PadButton::DPadUp, "D-pad up"),
        (PadButton::DPadRight, "D-pad right"),
        (PadButton::LeftShoulder, "Left shoulder"),
        (PadButton::RightStick, "Right stick"),
        (PadButton::Start, "Start"),
        (PadButton::Back, "Back"),
        (PadButton::LeftPaddle1, "Left paddle1"),
        (PadButton::Misc1, "Misc1"),
        (PadButton::Touchpad, "Touchpad"),
    ] {
        assert_eq!(Control::Pad(button).short_label(), label, "{button:?}");
    }
}

#[test]
fn a_left_stick_directions_short_label_is_l_and_the_direction() {
    for (direction, label) in [
        (StickDirection::Up, "L up"),
        (StickDirection::Down, "L down"),
        (StickDirection::Left, "L left"),
        (StickDirection::Right, "L right"),
    ] {
        assert_eq!(
            Control::Stick(Side::Left, direction).short_label(),
            label,
            "{direction:?}"
        );
    }
}
