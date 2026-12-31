//! #113 A11: gamepads (docs/tasks/AUDIO.md, "A11 test contract"). Written
//! ahead of implementation.
//!
//! `DEFAULT_PAD_BINDINGS` is the pad's fixed layout, by position. `Control`
//! names every input source, and `Bindings::default()` joins the keyboard,
//! pad and stick tables (amended for #112 A10, which replaced
//! `default_controls()`; the layout itself is tested with `Bindings`). A `Stick` turns one stick's axis motion into
//! direction presses and releases: a direction presses at `STICK_PRESS`
//! (half tilt) and releases below `STICK_RELEASE` (40%).
//!
//! Amended for #141: `GamepadAxes` replaces `Stick` and reports every axis
//! as an `AxisChange` of controls. These tests cover the left stick; the
//! right stick and the triggers are in `axes.rs`.

use gameboy_emu::memory::Button;
use sdl3::gamepad::{Axis, Button as PadButton};
use sdl3::keyboard::Scancode;

use super::super::{
    AxisChange, Control, DEFAULT_PAD_BINDINGS, GamepadAxes, Input, STICK_PRESS, STICK_RELEASE,
    Side, StickDirection,
};
use super::{ALL, changes, press, release};
use crate::bindings::Bindings;

fn moved(stick: &mut GamepadAxes, axis: Axis, value: i16) -> AxisChange {
    stick.motion(axis, value)
}

/// The left stick pushed one way.
fn left(direction: StickDirection) -> Control {
    Control::Stick(Side::Left, direction)
}

fn pressed(direction: StickDirection) -> AxisChange {
    AxisChange {
        released: None,
        pressed: Some(left(direction)),
    }
}

fn released(direction: StickDirection) -> AxisChange {
    AxisChange {
        released: Some(left(direction)),
        pressed: None,
    }
}

const NOTHING: AxisChange = AxisChange {
    released: None,
    pressed: None,
};

// --- The default layout ---

#[test]
fn the_default_pad_table_maps_the_dpad_east_south_start_and_back() {
    let expected = [
        (PadButton::DPadUp, Button::Up),
        (PadButton::DPadDown, Button::Down),
        (PadButton::DPadLeft, Button::Left),
        (PadButton::DPadRight, Button::Right),
        (PadButton::East, Button::A),
        (PadButton::South, Button::B),
        (PadButton::Start, Button::Start),
        (PadButton::Back, Button::Select),
    ];
    assert_eq!(DEFAULT_PAD_BINDINGS.len(), expected.len(), "binding count");
    for binding in expected {
        assert!(DEFAULT_PAD_BINDINGS.contains(&binding), "{binding:?}");
    }
}

#[test]
fn every_game_boy_button_is_reachable_from_a_pad_alone() {
    let defaults = Bindings::default();
    for button in ALL {
        assert!(
            defaults
                .controls(button)
                .iter()
                .any(|control| matches!(control, Control::Pad(_))),
            "{button:?}"
        );
    }
}

#[test]
fn the_dpad_and_the_stick_hold_a_direction_together() {
    let mut input = Input::new(&Bindings::default());
    let dpad = Control::Pad(PadButton::DPadLeft);
    let stick = left(StickDirection::Left);
    assert_eq!(changes(input.key_down(dpad)), [press(Button::Left)]);
    assert!(changes(input.key_down(stick)).is_empty());
    assert!(
        changes(input.key_up(dpad)).is_empty(),
        "the stick holds Left"
    );
    assert_eq!(changes(input.key_up(stick)), [release(Button::Left)]);
    // The keyboard and a pad share a button the same way.
    let key = Control::Key(Scancode::X);
    let east = Control::Pad(PadButton::East);
    assert_eq!(changes(input.key_down(key)), [press(Button::A)]);
    assert!(changes(input.key_down(east)).is_empty());
    assert!(changes(input.key_up(key)).is_empty(), "the pad holds A");
    assert_eq!(changes(input.key_up(east)), [release(Button::A)]);
}

// --- The stick ---

#[test]
fn the_thresholds_are_half_and_forty_percent_of_full_tilt() {
    assert_eq!(STICK_PRESS, 16_384);
    assert_eq!(STICK_RELEASE, 13_107);
}

#[test]
fn a_direction_presses_at_half_tilt() {
    for (value, direction) in [
        (STICK_PRESS, StickDirection::Right),
        (-STICK_PRESS, StickDirection::Left),
    ] {
        let mut stick = GamepadAxes::default();
        assert_eq!(
            moved(&mut stick, Axis::LeftX, value - value.signum()),
            NOTHING
        );
        assert_eq!(moved(&mut stick, Axis::LeftX, value), pressed(direction));
    }
}

#[test]
fn a_held_direction_releases_below_forty_percent() {
    for (sign, direction) in [(1, StickDirection::Right), (-1, StickDirection::Left)] {
        let mut stick = GamepadAxes::default();
        assert_eq!(
            moved(&mut stick, Axis::LeftX, sign * i16::MAX),
            pressed(direction)
        );
        // Between the thresholds a held direction stays held.
        assert_eq!(
            moved(&mut stick, Axis::LeftX, sign * (STICK_PRESS - 1)),
            NOTHING
        );
        assert_eq!(
            moved(&mut stick, Axis::LeftX, sign * STICK_RELEASE),
            NOTHING
        );
        assert_eq!(
            moved(&mut stick, Axis::LeftX, sign * (STICK_RELEASE - 1)),
            released(direction)
        );
        assert_eq!(moved(&mut stick, Axis::LeftX, 0), NOTHING);
    }
}

#[test]
fn between_the_thresholds_nothing_new_is_pressed() {
    let mut stick = GamepadAxes::default();
    for value in [
        STICK_RELEASE,
        STICK_PRESS - 1,
        -STICK_RELEASE,
        1 - STICK_PRESS,
    ] {
        assert_eq!(moved(&mut stick, Axis::LeftX, value), NOTHING, "{value}");
        assert_eq!(moved(&mut stick, Axis::LeftY, value), NOTHING, "{value}");
    }
}

#[test]
fn the_y_axis_is_up_when_negative() {
    // SDL's Y axis grows downwards.
    let mut stick = GamepadAxes::default();
    assert_eq!(
        moved(&mut stick, Axis::LeftY, -STICK_PRESS),
        pressed(StickDirection::Up)
    );
    assert_eq!(
        moved(&mut stick, Axis::LeftY, 0),
        released(StickDirection::Up)
    );
    assert_eq!(
        moved(&mut stick, Axis::LeftY, STICK_PRESS),
        pressed(StickDirection::Down)
    );
}

#[test]
fn a_flick_across_releases_one_side_and_presses_the_other() {
    let mut stick = GamepadAxes::default();
    assert_eq!(
        moved(&mut stick, Axis::LeftX, i16::MAX),
        pressed(StickDirection::Right)
    );
    assert_eq!(
        moved(&mut stick, Axis::LeftX, i16::MIN),
        AxisChange {
            released: Some(left(StickDirection::Right)),
            pressed: Some(left(StickDirection::Left)),
        }
    );
    // A flick that stops short of half tilt only releases.
    assert_eq!(
        moved(&mut stick, Axis::LeftX, STICK_PRESS - 1),
        released(StickDirection::Left)
    );
}

#[test]
fn the_full_range_is_safe() {
    let mut stick = GamepadAxes::default();
    assert_eq!(
        moved(&mut stick, Axis::LeftX, i16::MIN),
        pressed(StickDirection::Left)
    );
    assert_eq!(moved(&mut stick, Axis::LeftX, i16::MIN), NOTHING);
    assert_eq!(
        moved(&mut stick, Axis::LeftY, i16::MIN),
        pressed(StickDirection::Up)
    );
    assert_eq!(
        moved(&mut stick, Axis::LeftY, i16::MAX),
        AxisChange {
            released: Some(left(StickDirection::Up)),
            pressed: Some(left(StickDirection::Down)),
        }
    );
}

#[test]
fn the_axes_are_independent_so_diagonals_work() {
    let mut stick = GamepadAxes::default();
    assert_eq!(
        moved(&mut stick, Axis::LeftX, i16::MAX),
        pressed(StickDirection::Right)
    );
    assert_eq!(
        moved(&mut stick, Axis::LeftY, i16::MIN),
        pressed(StickDirection::Up)
    );
    assert_eq!(
        moved(&mut stick, Axis::LeftX, 0),
        released(StickDirection::Right),
        "Up stays held"
    );
    assert_eq!(
        moved(&mut stick, Axis::LeftY, 0),
        released(StickDirection::Up)
    );
}

#[test]
fn repeated_motion_reports_nothing_new() {
    let mut stick = GamepadAxes::default();
    assert_eq!(
        moved(&mut stick, Axis::LeftX, 20_000),
        pressed(StickDirection::Right)
    );
    for value in [25_000, i16::MAX, 18_000, 14_000] {
        assert_eq!(moved(&mut stick, Axis::LeftX, value), NOTHING, "{value}");
    }
}

#[test]
fn the_other_axes_leave_the_left_stick_alone() {
    // The right stick and the triggers report controls of their own (see
    // `axes.rs`), never one of the left stick's.
    let mut stick = GamepadAxes::default();
    assert_eq!(
        moved(&mut stick, Axis::LeftX, i16::MAX),
        pressed(StickDirection::Right)
    );
    for axis in [
        Axis::RightX,
        Axis::RightY,
        Axis::TriggerLeft,
        Axis::TriggerRight,
    ] {
        for value in [i16::MIN, i16::MAX, 0] {
            let change = moved(&mut stick, axis, value);
            for control in change.released.into_iter().chain(change.pressed) {
                assert!(
                    !matches!(control, Control::Stick(Side::Left, _)),
                    "{axis:?} at {value} reported {control}"
                );
            }
        }
    }
    assert_eq!(
        moved(&mut stick, Axis::LeftX, 0),
        released(StickDirection::Right),
        "Right was still held"
    );
}
