//! #112 A10: bindings (docs/tasks/AUDIO.md, "A10 test contract"). Written
//! ahead of implementation.
//!
//! A `Control` has a name both ways (`Display` and `FromStr`): `key:` and
//! SDL's scancode name, `pad:` and a position name of our own, `stick:` and
//! a direction; case-insensitive when read. `Bindings` maps each Game Boy
//! button to an ordered list of controls. `Bindings::new` checks that no
//! control is bound twice, no button is given twice and no reserved key is
//! bound; a button it is not given is unbound. `Bindings::default()` is
//! A11's layout. `Input::new` takes a `&Bindings` (tested with `Input`).
//!
//! Amended for #141: a stick direction names its side (`left_stick:up`);
//! the right stick and the triggers are in `axis_names.rs`.

use gameboy_emu::memory::Button;
use sdl3::{gamepad::Button as PadButton, keyboard::Scancode};

use super::Bindings;
use crate::input::{Control, DEFAULT_BINDINGS, DEFAULT_PAD_BINDINGS, Side, StickDirection};

const ALL: [Button; 8] = [
    Button::A,
    Button::B,
    Button::Start,
    Button::Select,
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
];

/// Every pad button, by position, with the name the file uses.
const PAD_NAMES: [(PadButton, &str); 26] = [
    (PadButton::South, "pad:south"),
    (PadButton::East, "pad:east"),
    (PadButton::West, "pad:west"),
    (PadButton::North, "pad:north"),
    (PadButton::Back, "pad:back"),
    (PadButton::Guide, "pad:guide"),
    (PadButton::Start, "pad:start"),
    (PadButton::LeftStick, "pad:left stick"),
    (PadButton::RightStick, "pad:right stick"),
    (PadButton::LeftShoulder, "pad:left shoulder"),
    (PadButton::RightShoulder, "pad:right shoulder"),
    (PadButton::DPadUp, "pad:dpad up"),
    (PadButton::DPadDown, "pad:dpad down"),
    (PadButton::DPadLeft, "pad:dpad left"),
    (PadButton::DPadRight, "pad:dpad right"),
    (PadButton::Misc1, "pad:misc1"),
    (PadButton::Misc2, "pad:misc2"),
    (PadButton::Misc3, "pad:misc3"),
    (PadButton::Misc4, "pad:misc4"),
    (PadButton::Misc5, "pad:misc5"),
    (PadButton::Misc6, "pad:misc6"),
    (PadButton::RightPaddle1, "pad:right paddle1"),
    (PadButton::LeftPaddle1, "pad:left paddle1"),
    (PadButton::RightPaddle2, "pad:right paddle2"),
    (PadButton::LeftPaddle2, "pad:left paddle2"),
    (PadButton::Touchpad, "pad:touchpad"),
];

const STICK_NAMES: [(StickDirection, &str); 4] = [
    (StickDirection::Up, "left_stick:up"),
    (StickDirection::Down, "left_stick:down"),
    (StickDirection::Left, "left_stick:left"),
    (StickDirection::Right, "left_stick:right"),
];

fn control(name: &str) -> Control {
    name.parse()
        .unwrap_or_else(|error| panic!("{name:?} did not parse: {error:?}"))
}

fn controls(names: &[&str]) -> Vec<Control> {
    names.iter().map(|name| control(name)).collect()
}

/// `Bindings::new` from button and control names.
fn bindings(entries: &[(Button, &[&str])]) -> Bindings {
    Bindings::new(
        entries
            .iter()
            .map(|&(button, names)| (button, controls(names))),
    )
    .unwrap_or_else(|error| panic!("{entries:?} was refused: {error}"))
}

/// The message `Bindings::new` refuses these entries with.
fn refusal(entries: &[(Button, &[&str])]) -> String {
    Bindings::new(
        entries
            .iter()
            .map(|&(button, names)| (button, controls(names))),
    )
    .expect_err("accepted")
    .to_string()
}

// --- Names ---

#[test]
fn key_names_are_sdls_scancode_names() {
    for (key, name) in [
        (Scancode::W, "key:W"),
        (Scancode::Return, "key:Return"),
        (Scancode::RShift, "key:Right Shift"),
        (Scancode::Backspace, "key:Backspace"),
        (Scancode::Up, "key:Up"),
        (Scancode::LCtrl, "key:Left Ctrl"),
        (Scancode::Space, "key:Space"),
    ] {
        assert_eq!(Control::Key(key).to_string(), name);
        assert_eq!(control(name), Control::Key(key), "{name}");
    }
}

#[test]
fn every_pad_button_has_a_position_name_both_ways() {
    for (pad, name) in PAD_NAMES {
        assert_eq!(Control::Pad(pad).to_string(), name, "{pad:?}");
        assert_eq!(control(name), Control::Pad(pad), "{name}");
    }
}

#[test]
fn every_stick_direction_has_a_name_both_ways() {
    for (direction, name) in STICK_NAMES {
        let stick = Control::Stick(Side::Left, direction);
        assert_eq!(stick.to_string(), name);
        assert_eq!(control(name), stick, "{name}");
    }
}

#[test]
fn every_key_sdl_names_reads_back_as_a_key_of_that_name() {
    // A few scancodes share a name with another (SDL names Return2
    // "Return"), so a name reads back as the key SDL gives for it.
    let mut named = 0;
    for id in 0..512 {
        let Some(key) = Scancode::from_i32(id) else {
            continue;
        };
        if key.name().is_empty() {
            continue;
        }
        named += 1;
        let name = Control::Key(key).to_string();
        assert_eq!(control(&name).to_string(), name);
    }
    assert!(named > 200, "only {named} named keys");
}

#[test]
fn names_are_read_case_insensitively() {
    for (name, expected) in [
        ("KEY:return", Control::Key(Scancode::Return)),
        ("key:RIGHT SHIFT", Control::Key(Scancode::RShift)),
        ("key:x", Control::Key(Scancode::X)),
        ("Pad:East", Control::Pad(PadButton::East)),
        ("PAD:DPAD UP", Control::Pad(PadButton::DPadUp)),
        ("Stick:Up", Control::Stick(Side::Left, StickDirection::Up)),
    ] {
        assert_eq!(control(name), expected, "{name}");
    }
}

#[test]
fn unknown_names_are_errors() {
    // No prefix, an empty name, an unknown source, unknown names, and SDL's
    // own Xbox-style gamepad strings, which these names deliberately avoid.
    for name in [
        "",
        "W",
        "key:",
        "pad:",
        "stick:",
        "key:Nope",
        "keys:W",
        "joy:up",
        "pad:a",
        "pad:b",
        "pad:x",
        "pad:y",
        "pad:dpup",
        "pad:leftshoulder",
        "stick:north",
    ] {
        assert!(name.parse::<Control>().is_err(), "{name:?} parsed");
    }
}

// --- The default layout ---

#[test]
fn the_default_layout_is_a11s_keyboard_pad_and_stick() {
    let defaults = Bindings::default();
    let mut total = 0;
    for button in ALL {
        let bound = defaults.controls(button);
        total += bound.len();
        let mut expected: Vec<Control> = DEFAULT_BINDINGS
            .iter()
            .filter(|&&(_, b)| b == button)
            .map(|&(key, _)| Control::Key(key))
            .chain(
                DEFAULT_PAD_BINDINGS
                    .iter()
                    .filter(|&&(_, b)| b == button)
                    .map(|&(pad, _)| Control::Pad(pad)),
            )
            .collect();
        expected.extend(
            STICK_NAMES
                .iter()
                .map(|&(d, _)| d)
                .filter(|d| {
                    matches!(
                        (d, button),
                        (StickDirection::Up, Button::Up)
                            | (StickDirection::Down, Button::Down)
                            | (StickDirection::Left, Button::Left)
                            | (StickDirection::Right, Button::Right)
                    )
                })
                .map(|direction| Control::Stick(Side::Left, direction)),
        );
        assert_eq!(bound.len(), expected.len(), "{button:?}: {bound:?}");
        for control in expected {
            assert!(bound.contains(&control), "{button:?} lacks {control}");
        }
    }
    assert_eq!(total, 27, "15 keys, 8 pad buttons, 4 stick directions");
}

#[test]
fn the_default_layout_binds_no_reserved_key() {
    let defaults = Bindings::default();
    for button in ALL {
        for key in [
            Scancode::Escape,
            Scancode::F11,
            Scancode::KpPlus,
            Scancode::KpMinus,
        ] {
            assert!(!defaults.controls(button).contains(&Control::Key(key)));
        }
        // #133 G0: Guide toggles the menu.
        assert!(
            !defaults
                .controls(button)
                .contains(&Control::Pad(PadButton::Guide))
        );
    }
}

// --- `Bindings::new` ---

#[test]
fn new_keeps_each_buttons_controls_in_the_order_given() {
    let layout = bindings(&[
        (Button::A, &["pad:east", "key:X", "stick:up"]),
        (Button::B, &["key:Z"]),
    ]);
    assert_eq!(
        layout.controls(Button::A),
        controls(&["pad:east", "key:X", "stick:up"])
    );
    assert_eq!(layout.controls(Button::B), controls(&["key:Z"]));
}

#[test]
fn a_button_left_out_or_given_no_controls_is_unbound() {
    let layout = bindings(&[(Button::A, &["key:X"]), (Button::Select, &[])]);
    for button in ALL {
        if button != Button::A {
            assert!(layout.controls(button).is_empty(), "{button:?}");
        }
    }
    assert!(bindings(&[]).controls(Button::Start).is_empty());
}

#[test]
fn a_control_under_two_buttons_is_refused_by_name() {
    let message = refusal(&[(Button::A, &["key:K"]), (Button::B, &["key:J", "key:K"])]);
    assert!(message.contains("key:K"), "{message}");
}

#[test]
fn a_control_twice_under_one_button_is_refused_by_name() {
    let message = refusal(&[(Button::A, &["pad:east", "pad:east"])]);
    assert!(message.contains("pad:east"), "{message}");
}

#[test]
fn a_button_given_twice_is_refused() {
    let _ = refusal(&[(Button::A, &["key:K"]), (Button::A, &["key:X"])]);
}

#[test]
fn the_reserved_keys_are_refused_by_name() {
    for name in [
        "key:Escape",
        "key:F11",
        "key:Keypad +",
        "key:Keypad -",
        "pad:guide",
    ] {
        let message = refusal(&[(Button::Start, &[name])]);
        assert!(message.contains(name), "{name}: {message}");
    }
}

#[test]
fn modifier_keys_on_their_own_may_be_buttons() {
    let layout = bindings(&[
        (Button::A, &["key:Left Ctrl", "key:Right Ctrl"]),
        (Button::B, &["key:Left Alt", "key:Right Alt"]),
        (Button::Select, &["key:Left Shift", "key:Right Shift"]),
        (Button::Start, &["key:Left GUI"]),
    ]);
    assert_eq!(layout.controls(Button::A).len(), 2);
}

mod changes;

mod axis_names;
