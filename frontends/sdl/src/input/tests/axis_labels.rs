//! #141: the labels of the right stick and the triggers (docs/tasks/GUI.md,
//! "#141 decisions" 4 and 7). Written ahead of implementation; wired in with
//! `mod axis_labels;` at the end of `input/tests.rs`.
//!
//! - `label()`, used in notices, names the side in full: "Left stick up",
//!   "Right trigger".
//! - `short_label()`, used on chips, gives a stick direction its side's
//!   letter, because an icon's letter can't be read at 2×: "L up", "R right".
//!   A trigger's short label is its label, like "Left shoulder".

use crate::input::{Control, Side, StickDirection};

const DIRECTIONS: [(StickDirection, &str); 4] = [
    (StickDirection::Up, "up"),
    (StickDirection::Down, "down"),
    (StickDirection::Left, "left"),
    (StickDirection::Right, "right"),
];

const SIDES: [(Side, &str, &str); 2] = [(Side::Left, "Left", "L"), (Side::Right, "Right", "R")];

#[test]
fn a_stick_directions_label_names_its_side() {
    for (side, word, _) in SIDES {
        for (direction, name) in DIRECTIONS {
            assert_eq!(
                Control::Stick(side, direction).label(),
                format!("{word} stick {name}"),
                "{side:?} {direction:?}"
            );
        }
    }
}

#[test]
fn a_triggers_label_names_its_side() {
    assert_eq!(Control::Trigger(Side::Left).label(), "Left trigger");
    assert_eq!(Control::Trigger(Side::Right).label(), "Right trigger");
}

#[test]
fn a_stick_directions_short_label_is_its_sides_letter_and_the_direction() {
    for (side, _, letter) in SIDES {
        for (direction, name) in DIRECTIONS {
            assert_eq!(
                Control::Stick(side, direction).short_label(),
                format!("{letter} {name}"),
                "{side:?} {direction:?}"
            );
        }
    }
}

#[test]
fn a_triggers_short_label_is_its_label() {
    for side in [Side::Left, Side::Right] {
        let trigger = Control::Trigger(side);
        assert_eq!(trigger.short_label(), trigger.label(), "{side:?}");
    }
}
