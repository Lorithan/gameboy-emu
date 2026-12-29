//! #134 G2b: saving a changed layout (docs/tasks/GUI.md, "G2b decisions" 8).
//! Written ahead of implementation; wired in with `mod controls;` at the
//! end of `settings/tests.rs`.
//!
//! `Settings::set_bindings(layout)` is how a change from the Controls page
//! reaches the settings: the layout is saved as given. A `[bindings]` table
//! refused at launch is kept and written back unchanged until then; after
//! `set_bindings`, the new layout is written in its place.

use gameboy_emu::memory::Button;

use super::super::Settings;
use super::{layout, names, parsed, with_bindings};
use crate::bindings::Bindings;

fn changed() -> Bindings {
    let mut layout = Bindings::default();
    layout.remove(Button::A, "key:X".parse().unwrap());
    layout.add(Button::B, "key:K".parse().unwrap()).unwrap();
    layout
        .add(Button::Select, "pad:north".parse().unwrap())
        .unwrap();
    layout
}

#[test]
fn a_set_layout_is_kept() {
    let mut settings = Settings::default();
    settings.set_bindings(changed());
    assert_eq!(settings.bindings, changed());
}

#[test]
fn a_set_layout_round_trips_through_text() {
    let mut settings = Settings::default();
    settings.set_bindings(changed());
    let read = parsed(&settings.to_text());
    assert_eq!(read.bindings, changed());
    assert_eq!(
        names(&read, Button::A),
        ["pad:east"],
        "K moved to B, X removed"
    );
}

#[test]
fn a_set_layout_keeps_every_other_setting() {
    let mut settings = parsed("volume = 40\nmuted = true\npalette = \"green\"\nscale = 3\n");
    let before = settings.clone();
    settings.set_bindings(changed());
    settings.bindings = before.bindings.clone();
    assert_eq!(settings, before);
}

#[test]
fn a_refused_table_is_written_back_until_a_layout_is_set() {
    let text = with_bindings("a = [\"key:Escape\"]");
    let (mut settings, notice) = Settings::parse(&text).unwrap();
    assert!(notice.is_some(), "refused at launch");
    assert_eq!(settings.bindings, Bindings::default());
    assert!(
        settings.to_text().contains("key:Escape"),
        "kept as the user wrote it"
    );

    settings.set_bindings(changed());
    let written = settings.to_text();
    assert!(!written.contains("key:Escape"), "{written}");
    let read = parsed(&written);
    assert_eq!(read.bindings, changed());
}

#[test]
fn an_unbound_button_survives_a_save() {
    let mut settings = Settings::default();
    settings.set_bindings(layout(&[(Button::A, &["key:K"])]));
    let read = parsed(&settings.to_text());
    assert_eq!(read.bindings, layout(&[(Button::A, &["key:K"])]));
    assert!(read.bindings.controls(Button::Start).is_empty());
}
