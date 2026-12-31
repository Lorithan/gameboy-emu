//! #134 G2b: the Controls page (docs/tasks/GUI.md, "G2b decisions" and
//! the agreed changes). Written ahead of implementation; wired in with
//! `mod controls;` at the end of `gui/tests/menu.rs`.
//!
//! - "Controls…" on the settings page, after Window size and before Back,
//!   opens the page; its Back, and `Gui::back`, return to the settings page
//!   with "Controls…" focused.
//! - The page shows "Controls", then one row per Game Boy button in the
//!   order Up, Down, Left, Right, A, B, Start, Select: the button's name
//!   (not selectable), a "+ Add" button, then a chip per control,
//!   `short_label()` and " ×" (#140), in the layout's order. Below the rows, "Reset to
//!   defaults" and "Back".
//! - Opening the page focuses Up's "+ Add"; Down steps through the rows'
//!   "+ Add" buttons, then "Reset to defaults" and Back. Right from "+ Add"
//!   reaches the row's chips, and Tab reaches every chip, wrapped or not.
//! - "+ Add" gives `MenuChoice::Capture(button)`; a chip gives
//!   `MenuChoice::RemoveControl(button, control)`; "Reset to defaults"
//!   gives `MenuChoice::ResetControls`. The page changes nothing itself.
//! - After a chip is removed, its row's "+ Add" has the focus.
//! - `Gui::set_capture(Some(button))` shows "Press a key or button…" and
//!   "Escape to cancel" in that row in place of its chips; the row's "+ Add"
//!   keeps the focus when the capture ends.
//! - The page fits a 2× window: rows that don't fit wrap, and the page
//!   scrolls rather than spilling out of the window. The default layout fits
//!   without scrolling; on a crowded page, Down and Tab still reach every
//!   row and chip, and a chip's label is never broken across lines.

use gameboy_emu::memory::Button;
use sdl3::{gamepad::Button as PadButton, keyboard::Scancode};

use super::{Down, Menu, Return, Right, Tab, view};
use crate::bindings::Bindings;
use crate::gui::MenuChoice;
use crate::input::{Control, Side, StickDirection};
use crate::scale::gui_scale;

const ORDER: [Button; 8] = [
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
    Button::A,
    Button::B,
    Button::Start,
    Button::Select,
];

const PROMPT: &str = "Press a key or button\u{2026}";
const CANCEL: &str = "Escape to cancel";

fn key(scancode: Scancode) -> Control {
    Control::Key(scancode)
}

fn chip(control: Control) -> String {
    format!("{} \u{d7}", control.short_label())
}

/// The Controls page, reached through the menu as a player would.
fn on_controls(in_game: bool) -> Menu {
    let mut menu = Menu::open(in_game);
    menu.enter_settings();
    let mut keys = vec![Down; 6];
    keys.push(Return);
    assert_eq!(menu.keys(&keys), None, "opening the page chooses nothing");
    menu
}

/// The same, with a layout of the test's own.
fn on_controls_with(bindings: Bindings) -> Menu {
    let mut menu = Menu::open(true);
    menu.settings.bindings = bindings;
    menu.frame();
    menu.enter_settings();
    let mut keys = vec![Down; 6];
    keys.push(Return);
    assert_eq!(menu.keys(&keys), None);
    menu
}

fn downs(count: usize, then: &[Scancode]) -> Vec<Scancode> {
    let mut keys = vec![Down; count];
    keys.extend_from_slice(then);
    keys
}

/// Draws one frame and gives every piece of text in it, in drawing order.
fn texts(menu: &mut Menu) -> Vec<String> {
    let (mut output, _) = menu.gui.run(
        menu.size,
        view(menu.in_game, &menu.library),
        false,
        Vec::new(),
        &menu.settings,
    );
    output.textures_delta.clear();
    let mut texts = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut texts);
    }
    texts
}

fn collect(shape: &egui::Shape, texts: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, texts)),
        _ => {}
    }
}

fn shows(texts: &[String], text: &str) -> bool {
    texts.iter().any(|shown| shown == text)
}

/// Every button bound to several controls, with long labels: 3 keys, 2 pad
/// buttons and, for the directions, the stick.
fn crowded() -> Bindings {
    let keys = [
        Scancode::A,
        Scancode::B,
        Scancode::C,
        Scancode::D,
        Scancode::E,
        Scancode::F,
        Scancode::G,
        Scancode::H,
        Scancode::I,
        Scancode::J,
        Scancode::K,
        Scancode::L,
        Scancode::M,
        Scancode::N,
        Scancode::O,
        Scancode::P,
        Scancode::Q,
        Scancode::R,
        Scancode::S,
        Scancode::T,
        Scancode::U,
        Scancode::V,
        Scancode::W,
        Scancode::X,
    ];
    let pads = [
        PadButton::RightShoulder,
        PadButton::LeftShoulder,
        PadButton::RightStick,
        PadButton::LeftStick,
        PadButton::RightPaddle1,
        PadButton::LeftPaddle1,
        PadButton::RightPaddle2,
        PadButton::LeftPaddle2,
        PadButton::DPadUp,
        PadButton::DPadDown,
        PadButton::DPadLeft,
        PadButton::DPadRight,
        PadButton::South,
        PadButton::East,
        PadButton::Start,
        PadButton::Back,
    ];
    let sticks = [
        StickDirection::Up,
        StickDirection::Down,
        StickDirection::Left,
        StickDirection::Right,
    ];
    Bindings::new(ORDER.iter().enumerate().map(|(i, &button)| {
        let mut controls: Vec<Control> = keys[3 * i..3 * i + 3].iter().map(|&k| key(k)).collect();
        controls.extend(pads[2 * i..2 * i + 2].iter().map(|&p| Control::Pad(p)));
        if i < 4 {
            controls.push(Control::Stick(Side::Left, sticks[i]));
        }
        (button, controls)
    }))
    .unwrap()
}

#[test]
fn controls_opens_the_page_with_ups_add_focused() {
    for in_game in [false, true] {
        let mut menu = on_controls(in_game);
        assert_eq!(
            menu.keys(&[Return]),
            Some(MenuChoice::Capture(Button::Up)),
            "in game: {in_game}"
        );
    }
}

#[test]
fn down_steps_through_the_rows_add_buttons_in_order() {
    for (i, button) in ORDER.into_iter().enumerate() {
        let mut menu = on_controls(true);
        assert_eq!(
            menu.keys(&downs(i, &[Return])),
            Some(MenuChoice::Capture(button)),
            "{button:?}"
        );
    }
}

/// A crowded page is taller than the window, so it scrolls: a row below
/// the fold must still be reached (egui only moves the focus to widgets it
/// can see, so the focused one is scrolled into view).
#[test]
fn down_reaches_every_row_of_a_crowded_page() {
    for (i, button) in ORDER.into_iter().enumerate() {
        let mut menu = on_controls_with(crowded());
        assert_eq!(
            menu.keys(&downs(i, &[Return])),
            Some(MenuChoice::Capture(button)),
            "{button:?}"
        );
    }
    let mut menu = on_controls_with(crowded());
    assert_eq!(
        menu.keys(&downs(8, &[Return])),
        Some(MenuChoice::ResetControls)
    );
}

#[test]
fn reset_to_defaults_follows_the_rows() {
    let mut menu = on_controls(true);
    assert_eq!(
        menu.keys(&downs(8, &[Return])),
        Some(MenuChoice::ResetControls)
    );
}

#[test]
fn back_returns_to_the_settings_page_with_controls_focused() {
    let mut menu = on_controls(true);
    assert_eq!(menu.keys(&downs(9, &[Return])), None, "Back");
    assert_eq!(menu.keys(&[Return]), None, "Controls… opens the page again");
    assert_eq!(menu.keys(&[Return]), Some(MenuChoice::Capture(Button::Up)));
}

#[test]
fn going_back_returns_to_the_settings_page_with_controls_focused() {
    let mut menu = on_controls(false);
    assert!(menu.gui.back(), "back to the settings page");
    menu.frame();
    assert_eq!(menu.keys(&[Return]), None, "Controls… opens the page again");
    assert_eq!(menu.keys(&[Return]), Some(MenuChoice::Capture(Button::Up)));
    assert!(menu.gui.back(), "settings page");
    menu.frame();
    assert!(menu.gui.back(), "main page");
    assert!(!menu.gui.back(), "nothing further back");
}

#[test]
fn the_page_shows_every_row_with_its_chips_in_order() {
    let mut menu = on_controls(true);
    let texts = texts(&mut menu);
    for shown in [
        "Controls",
        "Up",
        "Down",
        "Left",
        "Right",
        "A",
        "B",
        "Start",
        "Select",
        "Reset to defaults",
        "Back",
    ] {
        assert!(shows(&texts, shown), "{shown} in {texts:?}");
    }
    let defaults = Bindings::default();
    for button in ORDER {
        let chips: Vec<String> = defaults.controls(button).iter().map(|&c| chip(c)).collect();
        // Each chip after the one before: a row can show the same text
        // twice ("Up ×" for the Up key and the stick).
        let mut from = 0;
        for chip in &chips {
            let at = texts[from..]
                .iter()
                .position(|t| t == chip)
                .unwrap_or_else(|| panic!("{button:?}: {chip} after {from} in {texts:?}"));
            from += at + 1;
        }
    }
    assert!(shows(&texts, "D-pad up \u{d7}"));
    assert!(shows(&texts, "Right Shift \u{d7}"));
}

#[test]
fn right_from_add_reaches_the_rows_chips_and_enter_removes_one() {
    let up = Bindings::default().controls(Button::Up).to_vec();
    for (rights, control) in up.iter().enumerate().map(|(i, &c)| (i + 1, c)) {
        let mut menu = on_controls(true);
        let mut keys = vec![Right; rights];
        keys.push(Return);
        assert_eq!(
            menu.keys(&keys),
            Some(MenuChoice::RemoveControl(Button::Up, control)),
            "{control}"
        );
    }
    let mut menu = on_controls(true);
    assert_eq!(
        menu.keys(&downs(4, &[Right, Return])),
        Some(MenuChoice::RemoveControl(Button::A, key(Scancode::K)))
    );
}

#[test]
fn after_a_chip_is_removed_its_rows_add_has_the_focus() {
    for rights in [1, 2] {
        let mut menu = on_controls(true);
        let mut keys = downs(4, &vec![Right; rights]);
        keys.push(Return);
        let Some(MenuChoice::RemoveControl(button, control)) = menu.keys(&keys) else {
            panic!("a chip was not pressed");
        };
        menu.settings.bindings.remove(button, control);
        menu.frame();
        menu.frame();
        assert!(!shows(&texts(&mut menu), &chip(control)), "{control}");
        assert_eq!(
            menu.keys(&[Return]),
            Some(MenuChoice::Capture(Button::A)),
            "{control}"
        );
    }
}

#[test]
fn while_capturing_the_row_shows_the_prompt_in_place_of_its_chips() {
    let mut menu = on_controls(true);
    assert_eq!(
        menu.keys(&downs(4, &[Return])),
        Some(MenuChoice::Capture(Button::A))
    );
    menu.gui.set_capture(Some(Button::A));
    menu.frame();
    let texts = texts(&mut menu);
    assert!(shows(&texts, PROMPT), "{texts:?}");
    assert!(shows(&texts, CANCEL), "{texts:?}");
    for hidden in Bindings::default().controls(Button::A) {
        assert!(!shows(&texts, &chip(*hidden)), "{hidden} in {texts:?}");
    }
    for kept in [key(Scancode::J), key(Scancode::W)] {
        assert!(shows(&texts, &chip(kept)), "{kept} in {texts:?}");
    }
}

#[test]
fn without_a_capture_there_is_no_prompt() {
    let mut menu = on_controls(true);
    let texts = texts(&mut menu);
    assert!(!shows(&texts, PROMPT));
    assert!(!shows(&texts, CANCEL));
}

/// Ended with nothing added, with a new control, and with K moved from A,
/// the row above, which takes a chip out of the rows before B's.
#[test]
fn when_a_capture_ends_the_rows_add_keeps_the_focus() {
    for added in [None, Some(Scancode::L), Some(Scancode::K)] {
        let mut menu = on_controls(true);
        assert_eq!(
            menu.keys(&downs(5, &[Return])),
            Some(MenuChoice::Capture(Button::B))
        );
        menu.gui.set_capture(Some(Button::B));
        menu.frame();
        if let Some(scancode) = added {
            menu.settings
                .bindings
                .add(Button::B, key(scancode))
                .unwrap();
        }
        menu.gui.set_capture(None);
        menu.frame();
        menu.frame();
        let texts = texts(&mut menu);
        assert!(!shows(&texts, PROMPT), "added: {added:?}");
        if let Some(scancode) = added {
            assert!(shows(&texts, &chip(key(scancode))), "{scancode:?}");
        }
        assert_eq!(
            menu.keys(&[Return]),
            Some(MenuChoice::Capture(Button::B)),
            "added: {added:?}"
        );
    }
}

#[test]
fn an_unbound_button_shows_no_chips_and_its_add_still_works() {
    let mut layout = Bindings::default();
    for control in Bindings::default().controls(Button::Select) {
        layout.remove(Button::Select, *control);
    }
    let mut menu = on_controls_with(layout);
    let texts = texts(&mut menu);
    for control in Bindings::default().controls(Button::Select) {
        assert!(!shows(&texts, &chip(*control)), "{control}");
    }
    assert_eq!(
        menu.keys(&downs(7, &[Return])),
        Some(MenuChoice::Capture(Button::Select))
    );
}

/// Up's row wraps; Select's is below the fold until the focus reaches it.
#[test]
fn tab_reaches_every_chip_of_a_crowded_row() {
    let layout = crowded();
    for (row, button) in [(0, Button::Up), (7, Button::Select)] {
        for (i, &control) in layout.controls(button).iter().enumerate() {
            let mut menu = on_controls_with(layout.clone());
            let mut keys = downs(row, &[]);
            keys.extend(vec![Tab; i + 1]);
            keys.push(Return);
            assert_eq!(
                menu.keys(&keys),
                Some(MenuChoice::RemoveControl(button, control)),
                "{control}"
            );
        }
    }
}

/// A chip that doesn't fit at the end of a line moves to the next one
/// whole: its label is never broken across lines.
#[test]
fn a_chips_label_stays_on_one_line() {
    let mut menu = on_controls_with(crowded());
    let (mut output, _) = menu.gui.run(
        menu.size,
        view(menu.in_game, &menu.library),
        false,
        Vec::new(),
        &menu.settings,
    );
    output.textures_delta.clear();
    let mut galleys = Vec::new();
    for clipped in &output.shapes {
        collect_galleys(&clipped.shape, &mut galleys);
    }
    let chips: Vec<_> = galleys
        .iter()
        .filter(|galley| galley.text().ends_with(" \u{d7}"))
        .collect();
    assert!(chips.len() > 20, "{} chips drawn", chips.len());
    for galley in chips {
        assert_eq!(galley.rows.len(), 1, "{:?}", galley.text());
    }
}

fn collect_galleys(shape: &egui::Shape, galleys: &mut Vec<std::sync::Arc<egui::Galley>>) {
    match shape {
        egui::Shape::Text(text) => galleys.push(text.galley.clone()),
        egui::Shape::Vec(shapes) => shapes
            .iter()
            .for_each(|shape| collect_galleys(shape, galleys)),
        _ => {}
    }
}

#[test]
fn the_page_fits_a_two_times_window() {
    let size = (320, 288);
    let ppp = gui_scale(size);
    let window = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(size.0 as f32, size.1 as f32) / ppp,
    );
    for (layout, capture, what) in [
        (Bindings::default(), None, "the defaults"),
        (crowded(), None, "a crowded layout"),
        (
            crowded(),
            Some(Button::Select),
            "capturing on a crowded layout",
        ),
    ] {
        let mut menu = on_controls_with(layout);
        menu.size = size;
        menu.gui.set_ppp(ppp);
        menu.gui.set_capture(capture);
        for _ in 0..3 {
            menu.frame();
        }
        let (mut output, _) = menu.gui.run(
            size,
            view(menu.in_game, &menu.library),
            false,
            Vec::new(),
            &menu.settings,
        );
        output.textures_delta.clear();
        let mut area = egui::Rect::NOTHING;
        for clipped in &output.shapes {
            area = area.union(clipped.shape.visual_bounding_rect());
        }
        assert!(area.is_positive(), "nothing drawn: {what}");
        assert!(
            window.expand(0.5).contains_rect(area),
            "{what}: {area:?} outside {window:?}"
        );
    }
}

mod rows;

mod bands;

mod icons;
