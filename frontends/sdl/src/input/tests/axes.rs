//! #141: the right stick and the triggers (docs/tasks/GUI.md, "#141 test
//! contract"). Written ahead of implementation; wired in with `mod axes;` at
//! the end of `input/tests.rs`.
//!
//! `GamepadAxes` turns every axis of one pad into control presses and
//! releases. The left stick is tested in `gamepad.rs`. Here:
//! - the right stick works the same way, with its own controls;
//! - a trigger presses at `STICK_PRESS` and releases below `STICK_RELEASE`.
//!   SDL gives it 0 to 32,767, so a value below zero counts as released;
//! - the sticks and the triggers don't affect each other.

use gameboy_emu::memory::Button;
use sdl3::gamepad::Axis;
use sdl3::keyboard::Scancode;

use super::super::{
    AxisChange, Control, GamepadAxes, Input, STICK_PRESS, STICK_RELEASE, Side, StickDirection,
};
use super::{changes, press, release};
use crate::bindings::Bindings;

const NOTHING: AxisChange = AxisChange {
    released: None,
    pressed: None,
};

fn right(direction: StickDirection) -> Control {
    Control::Stick(Side::Right, direction)
}

fn left(direction: StickDirection) -> Control {
    Control::Stick(Side::Left, direction)
}

fn trigger(side: Side) -> Control {
    Control::Trigger(side)
}

fn pressed(control: Control) -> AxisChange {
    AxisChange {
        released: None,
        pressed: Some(control),
    }
}

fn released(control: Control) -> AxisChange {
    AxisChange {
        released: Some(control),
        pressed: None,
    }
}

const TRIGGERS: [(Axis, Side); 2] = [
    (Axis::TriggerLeft, Side::Left),
    (Axis::TriggerRight, Side::Right),
];

#[test]
fn the_right_stick_presses_and_releases_its_four_directions_at_the_same_thresholds() {
    for (axis, sign, direction) in [
        (Axis::RightX, 1, StickDirection::Right),
        (Axis::RightX, -1, StickDirection::Left),
        // SDL's Y axis grows downwards.
        (Axis::RightY, 1, StickDirection::Down),
        (Axis::RightY, -1, StickDirection::Up),
    ] {
        let mut axes = GamepadAxes::default();
        let what = format!("{axis:?} {direction:?}");
        assert_eq!(
            axes.motion(axis, sign * (STICK_PRESS - 1)),
            NOTHING,
            "{what}"
        );
        assert_eq!(
            axes.motion(axis, sign * STICK_PRESS),
            pressed(right(direction)),
            "{what}"
        );
        assert_eq!(axes.motion(axis, sign * i16::MAX), NOTHING, "{what}");
        assert_eq!(axes.motion(axis, sign * STICK_RELEASE), NOTHING, "{what}");
        assert_eq!(
            axes.motion(axis, sign * (STICK_RELEASE - 1)),
            released(right(direction)),
            "{what}"
        );
        assert_eq!(axes.motion(axis, 0), NOTHING, "{what}");
    }
}

#[test]
fn a_flick_across_the_right_stick_releases_one_side_and_presses_the_other() {
    let mut axes = GamepadAxes::default();
    assert_eq!(
        axes.motion(Axis::RightX, i16::MAX),
        pressed(right(StickDirection::Right))
    );
    assert_eq!(
        axes.motion(Axis::RightX, i16::MIN),
        AxisChange {
            released: Some(right(StickDirection::Right)),
            pressed: Some(right(StickDirection::Left)),
        }
    );
    assert_eq!(
        axes.motion(Axis::RightY, i16::MIN),
        pressed(right(StickDirection::Up))
    );
    assert_eq!(
        axes.motion(Axis::RightY, i16::MAX),
        AxisChange {
            released: Some(right(StickDirection::Up)),
            pressed: Some(right(StickDirection::Down)),
        }
    );
}

#[test]
fn the_sticks_are_independent() {
    let mut axes = GamepadAxes::default();
    assert_eq!(
        axes.motion(Axis::LeftX, i16::MAX),
        pressed(left(StickDirection::Right))
    );
    // The same direction on the right stick is a control of its own.
    assert_eq!(
        axes.motion(Axis::RightX, i16::MAX),
        pressed(right(StickDirection::Right))
    );
    assert_ne!(left(StickDirection::Right), right(StickDirection::Right));
    assert_eq!(
        axes.motion(Axis::RightX, 0),
        released(right(StickDirection::Right)),
        "the left stick still holds Right"
    );
    assert_eq!(
        axes.motion(Axis::RightY, i16::MIN),
        pressed(right(StickDirection::Up))
    );
    assert_eq!(
        axes.motion(Axis::LeftX, 0),
        released(left(StickDirection::Right)),
        "the right stick still holds Up"
    );
    assert_eq!(
        axes.motion(Axis::LeftY, 0),
        NOTHING,
        "the left stick's Y was never pushed"
    );
    assert_eq!(
        axes.motion(Axis::RightY, 0),
        released(right(StickDirection::Up))
    );
}

#[test]
fn a_trigger_presses_at_half_pull_and_releases_below_forty_percent() {
    for (axis, side) in TRIGGERS {
        let mut axes = GamepadAxes::default();
        assert_eq!(axes.motion(axis, 0), NOTHING, "{side:?}");
        assert_eq!(axes.motion(axis, STICK_PRESS - 1), NOTHING, "{side:?}");
        assert_eq!(
            axes.motion(axis, STICK_PRESS),
            pressed(trigger(side)),
            "{side:?}"
        );
        // Held: repeated motion and the band between the thresholds report nothing.
        for value in [i16::MAX, 20_000, STICK_PRESS - 1, STICK_RELEASE] {
            assert_eq!(axes.motion(axis, value), NOTHING, "{side:?} at {value}");
        }
        assert_eq!(
            axes.motion(axis, STICK_RELEASE - 1),
            released(trigger(side)),
            "{side:?}"
        );
        // Released: the band between the thresholds presses nothing new.
        for value in [STICK_RELEASE, STICK_PRESS - 1, 0] {
            assert_eq!(axes.motion(axis, value), NOTHING, "{side:?} at {value}");
        }
    }
}

#[test]
fn the_triggers_are_independent_of_each_other_and_of_the_sticks() {
    let mut axes = GamepadAxes::default();
    assert_eq!(
        axes.motion(Axis::TriggerLeft, i16::MAX),
        pressed(trigger(Side::Left))
    );
    assert_eq!(
        axes.motion(Axis::TriggerRight, i16::MAX),
        pressed(trigger(Side::Right))
    );
    assert_eq!(
        axes.motion(Axis::LeftX, i16::MIN),
        pressed(left(StickDirection::Left))
    );
    assert_eq!(
        axes.motion(Axis::RightY, i16::MAX),
        pressed(right(StickDirection::Down))
    );
    assert_eq!(
        axes.motion(Axis::TriggerLeft, 0),
        released(trigger(Side::Left)),
        "the right trigger and the sticks stay held"
    );
    assert_eq!(axes.motion(Axis::TriggerRight, i16::MAX), NOTHING);
    assert_eq!(
        axes.motion(Axis::LeftX, 0),
        released(left(StickDirection::Left))
    );
    assert_eq!(
        axes.motion(Axis::TriggerRight, 0),
        released(trigger(Side::Right))
    );
    assert_eq!(
        axes.motion(Axis::RightY, 0),
        released(right(StickDirection::Down))
    );
}

#[test]
fn a_trigger_below_zero_presses_nothing_and_releases_a_held_trigger() {
    for (axis, side) in TRIGGERS {
        let mut axes = GamepadAxes::default();
        for value in [-1, -STICK_PRESS, i16::MIN] {
            assert_eq!(axes.motion(axis, value), NOTHING, "{side:?} at {value}");
        }
        assert_eq!(
            axes.motion(axis, i16::MAX),
            pressed(trigger(side)),
            "{side:?}"
        );
        assert_eq!(
            axes.motion(axis, i16::MIN),
            released(trigger(side)),
            "{side:?}"
        );
    }
}

#[test]
fn a_bound_trigger_and_right_stick_direction_press_their_buttons() {
    let a = trigger(Side::Left);
    let up = right(StickDirection::Up);
    let key = Control::Key(Scancode::X);
    let layout = Bindings::new([(Button::A, vec![key, a]), (Button::Up, vec![up])]).unwrap();
    let mut input = Input::new(&layout);
    assert_eq!(changes(input.key_down(up)), [press(Button::Up)]);
    assert_eq!(changes(input.key_up(up)), [release(Button::Up)]);
    // A trigger shares its button with a key, as every control does.
    assert_eq!(changes(input.key_down(a)), [press(Button::A)]);
    assert!(changes(input.key_down(key)).is_empty());
    assert!(changes(input.key_up(a)).is_empty(), "the key holds A");
    assert_eq!(changes(input.key_up(key)), [release(Button::A)]);
    // The other trigger is unbound.
    assert!(changes(input.key_down(trigger(Side::Right))).is_empty());
}
