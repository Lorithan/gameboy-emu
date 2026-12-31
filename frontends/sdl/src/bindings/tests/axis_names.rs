//! #141: the names of the right stick and the triggers (docs/tasks/GUI.md,
//! "#141 test contract"). Written ahead of implementation; wired in with
//! `mod axis_names;` at the end of `bindings/tests.rs`.
//!
//! - A stick direction is written `left_stick:` or `right_stick:` and the
//!   direction; a trigger is `trigger:left` or `trigger:right`.
//! - The older `stick:up` form is still read, as the left stick, and written
//!   in the new form.
//! - Names are read case-insensitively, as every control's is.
//! - The default layout binds the left stick only.
//! - `Control::is_gamepad` is false for keys and true for every other
//!   control, so unplugging a pad releases all of its controls.

use gameboy_emu::memory::Button;
use sdl3::keyboard::Scancode;

use super::{ALL, PAD_NAMES, control};
use crate::bindings::Bindings;
use crate::input::{Control, Side, StickDirection};

const DIRECTIONS: [(StickDirection, &str); 4] = [
    (StickDirection::Up, "up"),
    (StickDirection::Down, "down"),
    (StickDirection::Left, "left"),
    (StickDirection::Right, "right"),
];

const SIDES: [(Side, &str); 2] = [(Side::Left, "left"), (Side::Right, "right")];

#[test]
fn all_eight_stick_directions_have_a_name_both_ways() {
    for (side, side_name) in SIDES {
        for (direction, direction_name) in DIRECTIONS {
            let name = format!("{side_name}_stick:{direction_name}");
            let stick = Control::Stick(side, direction);
            assert_eq!(stick.to_string(), name);
            assert_eq!(control(&name), stick, "{name}");
        }
    }
}

#[test]
fn both_triggers_have_a_name_both_ways() {
    for (side, name) in [(Side::Left, "trigger:left"), (Side::Right, "trigger:right")] {
        assert_eq!(Control::Trigger(side).to_string(), name);
        assert_eq!(control(name), Control::Trigger(side), "{name}");
    }
}

#[test]
fn the_old_stick_form_reads_as_the_left_stick_and_is_written_in_the_new_form() {
    for (direction, direction_name) in DIRECTIONS {
        let read = control(&format!("stick:{direction_name}"));
        assert_eq!(read, Control::Stick(Side::Left, direction));
        assert_eq!(read.to_string(), format!("left_stick:{direction_name}"));
    }
}

#[test]
fn axis_names_are_read_case_insensitively() {
    for (name, expected) in [
        (
            "Left_Stick:Up",
            Control::Stick(Side::Left, StickDirection::Up),
        ),
        (
            "RIGHT_STICK:DOWN",
            Control::Stick(Side::Right, StickDirection::Down),
        ),
        (
            "Stick:Left",
            Control::Stick(Side::Left, StickDirection::Left),
        ),
        ("TRIGGER:Right", Control::Trigger(Side::Right)),
        ("Trigger:left", Control::Trigger(Side::Left)),
    ] {
        assert_eq!(control(name), expected, "{name}");
    }
}

#[test]
fn unknown_axis_names_are_errors() {
    // Empty names, names from the other kind, spellings decided against,
    // and a trigger written as a pad button.
    for name in [
        "left_stick:",
        "right_stick:",
        "right_stick:north",
        "left_stick:left up",
        "trigger:",
        "trigger:up",
        "trigger:middle",
        "trigger:left up",
        "left_trigger:",
        "lstick:up",
        "rstick:up",
        "stick:left up",
        "right stick:up",
        "pad:left trigger",
    ] {
        assert!(name.parse::<Control>().is_err(), "{name:?} parsed");
    }
}

#[test]
fn the_default_layout_binds_the_left_stick_and_no_right_stick_or_trigger() {
    let defaults = Bindings::default();
    let bound: Vec<Control> = ALL
        .iter()
        .flat_map(|&button| defaults.controls(button).to_vec())
        .collect();
    for (direction, button) in [
        (StickDirection::Up, Button::Up),
        (StickDirection::Down, Button::Down),
        (StickDirection::Left, Button::Left),
        (StickDirection::Right, Button::Right),
    ] {
        assert!(
            defaults
                .controls(button)
                .contains(&Control::Stick(Side::Left, direction)),
            "{button:?} lacks the left stick's {direction:?}"
        );
    }
    for control in &bound {
        assert!(
            !matches!(
                control,
                Control::Stick(Side::Right, _) | Control::Trigger(_)
            ),
            "{control} is bound by default"
        );
    }
}

#[test]
fn only_keys_are_not_gamepad_controls() {
    for key in [
        Scancode::K,
        Scancode::Return,
        Scancode::LCtrl,
        Scancode::F11,
    ] {
        assert!(!Control::Key(key).is_gamepad(), "{key:?}");
    }
    let pad_buttons = PAD_NAMES.iter().map(|&(button, _)| Control::Pad(button));
    let sticks = SIDES.iter().flat_map(|&(side, _)| {
        DIRECTIONS
            .iter()
            .map(move |&(direction, _)| Control::Stick(side, direction))
    });
    let triggers = SIDES.iter().map(|&(side, _)| Control::Trigger(side));
    let mut seen = 0;
    for control in pad_buttons.chain(sticks).chain(triggers) {
        assert!(control.is_gamepad(), "{control}");
        seen += 1;
    }
    assert_eq!(seen, 26 + 8 + 2);
}
