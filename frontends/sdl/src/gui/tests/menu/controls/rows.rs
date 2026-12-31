//! #134 G2b amendment: rows as bands, moved through row by row
//! (docs/tasks/GUI.md, "G2b amendment"). Written ahead of implementation;
//! wired in with `mod rows;` at the end of `gui/tests/menu/controls.rs`.
//!
//! - Each row is drawn on a filled band of its own, holding its name and
//!   its chips and no other row's.
//! - Up and Down go from row to row: from a row's "+ Add" or any of its
//!   chips to the previous or next row's "+ Add". Up from the first row
//!   stays where it is; Down from the last row reaches "Reset to defaults",
//!   and Up from there reaches the last row's "+ Add".
//! - Left and Right go along the row, "+ Add" then its chips in order,
//!   across wrapped lines, and stop at either end.
//!
//! The pad's D-pad reaches egui as these arrow keys, so it moves the same.

use gameboy_emu::memory::Button;
use sdl3::keyboard::Scancode;

use super::super::{Left, Up};
use super::{Down, MenuChoice, ORDER, Return, Right, crowded, downs, on_controls_with, view};
use crate::bindings::Bindings;

fn right(count: usize, then: &[Scancode]) -> Vec<Scancode> {
    let mut keys = vec![Right; count];
    keys.extend_from_slice(then);
    keys
}

/// From row `row`'s "+ Add", the keys after.
fn from_row(row: usize, then: &[Scancode]) -> Vec<Scancode> {
    downs(row, then)
}

#[test]
fn down_from_any_chip_goes_to_the_next_rows_add() {
    let layout = crowded();
    for (row, button) in ORDER.into_iter().enumerate().take(7) {
        for i in 0..layout.controls(button).len() {
            let mut menu = on_controls_with(layout.clone());
            let keys = from_row(row, &right(i + 1, &[Down, Return]));
            assert_eq!(
                menu.keys(&keys),
                Some(MenuChoice::Capture(ORDER[row + 1])),
                "{button:?}'s chip {i}"
            );
        }
    }
}

#[test]
fn down_from_the_last_rows_chips_reaches_reset_to_defaults() {
    let layout = crowded();
    for i in 0..layout.controls(Button::Select).len() {
        let mut menu = on_controls_with(layout.clone());
        let keys = from_row(7, &right(i + 1, &[Down, Return]));
        assert_eq!(
            menu.keys(&keys),
            Some(MenuChoice::ResetControls),
            "chip {i}"
        );
    }
}

#[test]
fn up_from_any_chip_goes_to_the_previous_rows_add() {
    let layout = crowded();
    for (row, button) in ORDER.into_iter().enumerate().skip(1) {
        for i in 0..layout.controls(button).len() {
            let mut menu = on_controls_with(layout.clone());
            let keys = from_row(row, &right(i + 1, &[Up, Return]));
            assert_eq!(
                menu.keys(&keys),
                Some(MenuChoice::Capture(ORDER[row - 1])),
                "{button:?}'s chip {i}"
            );
        }
    }
}

#[test]
fn up_from_an_add_goes_to_the_previous_rows_add() {
    for layout in [Bindings::default(), crowded()] {
        for row in 1..ORDER.len() {
            let mut menu = on_controls_with(layout.clone());
            assert_eq!(
                menu.keys(&from_row(row, &[Up, Return])),
                Some(MenuChoice::Capture(ORDER[row - 1])),
                "{:?}",
                ORDER[row]
            );
        }
    }
}

#[test]
fn up_from_the_first_row_stays_where_it_is() {
    let layout = crowded();
    let mut menu = on_controls_with(layout.clone());
    assert_eq!(
        menu.keys(&[Up, Return]),
        Some(MenuChoice::Capture(Button::Up))
    );
    for (i, &control) in layout.controls(Button::Up).iter().enumerate() {
        let mut menu = on_controls_with(layout.clone());
        assert_eq!(
            menu.keys(&right(i + 1, &[Up, Return])),
            Some(MenuChoice::RemoveControl(Button::Up, control)),
            "{control}"
        );
    }
}

#[test]
fn up_from_reset_to_defaults_reaches_the_last_rows_add() {
    for layout in [Bindings::default(), crowded()] {
        let mut menu = on_controls_with(layout);
        assert_eq!(
            menu.keys(&downs(8, &[Up, Return])),
            Some(MenuChoice::Capture(Button::Select))
        );
    }
}

/// Up's row wraps onto a second line in the crowded layout.
#[test]
fn right_walks_the_row_in_order_and_stops_at_its_end() {
    let layout = crowded();
    let up = layout.controls(Button::Up);
    for (i, &control) in up.iter().enumerate() {
        let mut menu = on_controls_with(layout.clone());
        assert_eq!(
            menu.keys(&right(i + 1, &[Return])),
            Some(MenuChoice::RemoveControl(Button::Up, control)),
            "{control}"
        );
    }
    let mut menu = on_controls_with(layout.clone());
    assert_eq!(
        menu.keys(&right(up.len() + 2, &[Return])),
        Some(MenuChoice::RemoveControl(Button::Up, *up.last().unwrap()))
    );
}

#[test]
fn left_walks_back_to_add_and_stops_there() {
    let layout = crowded();
    let up = layout.controls(Button::Up);
    for i in 0..up.len() {
        let mut menu = on_controls_with(layout.clone());
        let mut keys = right(i + 1, &[]);
        keys.extend(vec![Left; i + 1]);
        keys.push(Return);
        assert_eq!(
            menu.keys(&keys),
            Some(MenuChoice::Capture(Button::Up)),
            "back from chip {i}"
        );
    }
    let mut menu = on_controls_with(layout);
    assert_eq!(
        menu.keys(&[Left, Return]),
        Some(MenuChoice::Capture(Button::Up))
    );
}

/// The smallest filled rect around each row's name holds that row's chips
/// and no other row's name.
#[test]
fn each_row_sits_on_a_band_of_its_own() {
    let layout = Bindings::default();
    let mut menu = on_controls_with(layout.clone());
    let (mut output, _) = menu.gui.run(
        menu.size,
        view(menu.in_game, &menu.library),
        false,
        Vec::new(),
        &menu.settings,
    );
    output.textures_delta.clear();
    let mut texts = Vec::new();
    let mut fills = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut texts, &mut fills);
    }
    let names = ["Up", "Down", "Left", "Right", "A", "B", "Start", "Select"];
    let find = |text: &str| {
        texts
            .iter()
            .find(|(shown, _)| shown == text)
            .map(|&(_, rect)| rect)
            .unwrap_or_else(|| panic!("{text} not drawn"))
    };
    for (button, name) in ORDER.into_iter().zip(names) {
        let label = find(name);
        let band = fills
            .iter()
            .filter(|fill| fill.contains_rect(label))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .unwrap_or_else(|| panic!("no band under {name}"));
        for control in layout.controls(button) {
            let chip = find(&format!("{} \u{d7}", control.short_label()));
            assert!(band.contains_rect(chip), "{name}'s band misses {control}");
        }
        for other in names.into_iter().filter(|&other| other != name) {
            assert!(
                !band.contains_rect(find(other)),
                "{name}'s band holds {other}"
            );
        }
    }
}

fn collect(
    shape: &egui::Shape,
    texts: &mut Vec<(String, egui::Rect)>,
    fills: &mut Vec<egui::Rect>,
) {
    match shape {
        egui::Shape::Text(text) => {
            let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
            texts.push((text.galley.text().to_owned(), rect));
        }
        egui::Shape::Rect(rect) if rect.fill.a() > 0 => fills.push(rect.rect),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, texts, fills)),
        _ => {}
    }
}
