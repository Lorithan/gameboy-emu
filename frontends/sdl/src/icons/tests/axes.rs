//! #141: icons for the right stick and the triggers (docs/tasks/GUI.md,
//! "#141 decisions" 2 and 8). Written ahead of implementation; wired in with
//! `mod axes;` at the end of `icons/tests.rs`.
//!
//! - A stick direction's icon shows its side as well as its direction, so
//!   the eight are all different, and unlike every pad button's.
//! - Each trigger has an icon of its own, unlike a shoulder's and every
//!   other pad and stick icon.
//!
//! `every_icon()` lists these too, so the painting tests cover them.

use sdl3::gamepad::Button as PadButton;

use super::super::Icon;
use super::{COMMON_PAD_BUTTONS, RARE_PAD_BUTTONS, STICK_DIRECTIONS, all_different, pad, stick};
use crate::input::{Control, Side};

const SIDES: [Side; 2] = [Side::Left, Side::Right];

fn trigger(side: Side) -> Icon {
    Icon::for_control(Control::Trigger(side))
        .unwrap_or_else(|| panic!("the {side:?} trigger has no icon"))
}

fn every_pad_icon() -> Vec<(PadButton, Icon)> {
    COMMON_PAD_BUTTONS
        .iter()
        .chain(&RARE_PAD_BUTTONS)
        .map(|&button| (button, pad(button)))
        .collect()
}

#[test]
fn the_eight_stick_directions_have_icons_of_their_own() {
    let icons: Vec<(String, Icon)> = SIDES
        .iter()
        .flat_map(|&side| {
            STICK_DIRECTIONS
                .iter()
                .map(move |&direction| (format!("{side:?} {direction:?}"), stick(side, direction)))
        })
        .collect();
    assert_eq!(icons.len(), 8);
    all_different(&icons);
    for (name, icon) in &icons {
        for (button, pad_icon) in every_pad_icon() {
            assert_ne!(*icon, pad_icon, "stick {name} and {button:?} share an icon");
        }
    }
}

#[test]
fn the_two_triggers_have_icons_unlike_any_other() {
    let icons: Vec<(Side, Icon)> = SIDES.iter().map(|&side| (side, trigger(side))).collect();
    all_different(&icons);
    for (side, icon) in icons {
        for (button, pad_icon) in every_pad_icon() {
            assert_ne!(
                icon, pad_icon,
                "the {side:?} trigger and {button:?} share an icon"
            );
        }
        for stick_side in SIDES {
            for direction in STICK_DIRECTIONS {
                assert_ne!(
                    icon,
                    stick(stick_side, direction),
                    "the {side:?} trigger and the {stick_side:?} stick's {direction:?} share an icon"
                );
            }
        }
    }
}
