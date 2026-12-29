//! #134 G2b: changing a layout from the Controls page (docs/tasks/GUI.md,
//! "G2b decisions" 6-7 and the agreed changes). Written ahead of
//! implementation; wired in with `mod changes;` at the end of
//! `bindings/tests.rs`.
//!
//! `add(button, control)` puts a captured control on a button:
//! - a new control goes at the end of the button's list, and `Ok(None)`;
//! - a control already on that button changes nothing, and `Ok(None)`;
//! - a control on another button moves: it leaves that button and goes at
//!   the end of this one, and `Ok(Some(the other button))`;
//! - a reserved control is refused with `BindingsError::Reserved` and
//!   changes nothing.
//!
//! `remove(button, control)` takes one control off a button, keeping the
//! order of the rest. A control not on that button changes nothing.
//!
//! A button left with no controls is unbound, and the layout equals one
//! built without that button, as with `Bindings::new`.

use gameboy_emu::memory::Button;

use super::super::{Bindings, BindingsError};
use super::{bindings, control, controls};

const RESERVED: [&str; 5] = [
    "key:escape",
    "key:f11",
    "key:keypad +",
    "key:keypad -",
    "pad:guide",
];

fn names(bindings: &Bindings, button: Button) -> Vec<String> {
    bindings
        .controls(button)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_new_control_goes_at_the_end_of_the_buttons_list() {
    let mut layout = bindings(&[(Button::A, &["key:K", "pad:east"])]);
    assert_eq!(layout.add(Button::A, control("key:L")), Ok(None));
    assert_eq!(names(&layout, Button::A), ["key:K", "pad:east", "key:L"]);
}

#[test]
fn a_control_can_be_added_to_an_unbound_button() {
    let mut layout = bindings(&[(Button::A, &["key:K"])]);
    assert_eq!(layout.add(Button::Select, control("pad:back")), Ok(None));
    assert_eq!(names(&layout, Button::Select), ["pad:back"]);
    assert_eq!(names(&layout, Button::A), ["key:K"]);
}

#[test]
fn adding_a_control_already_on_the_button_changes_nothing() {
    let before = bindings(&[(Button::A, &["key:K", "pad:east", "key:X"])]);
    let mut layout = before.clone();
    assert_eq!(layout.add(Button::A, control("key:K")), Ok(None));
    assert_eq!(layout, before);
}

#[test]
fn a_control_on_another_button_moves_and_names_that_button() {
    let mut layout = bindings(&[(Button::A, &["key:K", "key:X"]), (Button::B, &["key:J"])]);
    assert_eq!(layout.add(Button::B, control("key:K")), Ok(Some(Button::A)));
    assert_eq!(names(&layout, Button::A), ["key:X"]);
    assert_eq!(names(&layout, Button::B), ["key:J", "key:K"]);
}

#[test]
fn every_kind_of_control_moves() {
    for name in ["key:K", "pad:east", "stick:up"] {
        let mut layout = bindings(&[(Button::A, &[name])]);
        assert_eq!(layout.add(Button::B, control(name)), Ok(Some(Button::A)));
        assert_eq!(layout, bindings(&[(Button::B, &[name])]), "{name}");
    }
}

#[test]
fn moving_a_buttons_only_control_leaves_it_unbound() {
    let mut layout = bindings(&[(Button::A, &["key:K"]), (Button::B, &["key:J"])]);
    assert_eq!(layout.add(Button::B, control("key:K")), Ok(Some(Button::A)));
    assert!(layout.controls(Button::A).is_empty());
    assert_eq!(layout, bindings(&[(Button::B, &["key:J", "key:K"])]));
}

#[test]
fn a_reserved_control_is_refused_and_changes_nothing() {
    let before = Bindings::default();
    for name in RESERVED {
        let mut layout = before.clone();
        assert_eq!(
            layout.add(Button::A, control(name)),
            Err(BindingsError::Reserved(control(name))),
            "{name}"
        );
        assert_eq!(layout, before, "{name}");
    }
}

#[test]
fn removing_a_control_keeps_the_order_of_the_rest() {
    let mut layout = bindings(&[(Button::Up, &["key:W", "key:Up", "pad:dpad up", "stick:up"])]);
    layout.remove(Button::Up, control("key:Up"));
    assert_eq!(
        layout.controls(Button::Up),
        controls(&["key:W", "pad:dpad up", "stick:up"])
    );
}

#[test]
fn removing_a_buttons_last_control_leaves_it_unbound() {
    let mut layout = bindings(&[(Button::A, &["key:K"]), (Button::B, &["key:J"])]);
    layout.remove(Button::A, control("key:K"));
    assert!(layout.controls(Button::A).is_empty());
    assert_eq!(layout, bindings(&[(Button::B, &["key:J"])]));
}

#[test]
fn removing_a_control_that_is_not_on_the_button_changes_nothing() {
    let before = bindings(&[(Button::A, &["key:K"]), (Button::B, &["key:J"])]);
    for (button, name) in [
        (Button::B, "key:K"),
        (Button::A, "key:L"),
        (Button::Select, "key:K"),
    ] {
        let mut layout = before.clone();
        layout.remove(button, control(name));
        assert_eq!(layout, before, "{button:?} {name}");
    }
}

#[test]
fn a_removed_control_can_be_added_again() {
    let mut layout = Bindings::default();
    layout.remove(Button::A, control("key:K"));
    assert_eq!(layout.add(Button::A, control("key:K")), Ok(None));
    assert_eq!(names(&layout, Button::A).last().unwrap(), "key:K");
    assert!(names(&layout, Button::A).contains(&String::from("key:X")));
}
