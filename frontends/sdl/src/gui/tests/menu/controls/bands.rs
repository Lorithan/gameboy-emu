//! #134 G2b amendment: the bands' width and alignment (docs/tasks/GUI.md,
//! "G2b amendment", the follow-up of 2026-12-30). Written ahead of
//! implementation; wired in with `mod bands;` at the end of
//! `gui/tests/menu/controls.rs`.
//!
//! - Every band is as wide as the page, whatever its row holds.
//! - A row's name, its "+ Add", its chips' text and the capture prompt sit
//!   on one centre line.
//! - With the default layout no row wraps and the page doesn't scroll: egui
//!   draws no scroll fade over the last band.
//! - On a page that scrolls, the row with the focus is scrolled into view:
//!   its whole band, wrapped lines included (the follow-up of 2026-12-31).

use gameboy_emu::memory::Button;

use super::super::{Down, Up};
use super::{Menu, ORDER, crowded, downs, on_controls_with, view};
use crate::bindings::Bindings;

const NAMES: [&str; 8] = ["Up", "Down", "Left", "Right", "A", "B", "Start", "Select"];

struct Drawn {
    /// Each piece of text, its rect, and the clip rect it was drawn in.
    texts: Vec<(String, egui::Rect, egui::Rect)>,
    /// Each filled rect, and the clip rect it was drawn in.
    fills: Vec<(egui::Rect, egui::Rect)>,
    /// Each mesh's bounds: egui draws a scrolling area's fade as one.
    meshes: Vec<egui::Rect>,
}

fn draw(layout: Bindings, capture: Option<Button>) -> Drawn {
    let mut menu = on_controls_with(layout);
    menu.gui.set_capture(capture);
    menu.frame();
    draw_menu(&mut menu)
}

/// One more frame of the menu as it stands, taken apart.
fn draw_menu(menu: &mut Menu) -> Drawn {
    let (mut output, _) = menu.gui.run(
        menu.size,
        view(menu.in_game, &menu.library),
        false,
        Vec::new(),
        &menu.settings,
    );
    output.textures_delta.clear();
    let mut drawn = Drawn {
        texts: Vec::new(),
        fills: Vec::new(),
        meshes: Vec::new(),
    };
    for clipped in &output.shapes {
        collect(&clipped.shape, clipped.clip_rect, &mut drawn);
    }
    drawn
}

fn collect(shape: &egui::Shape, clip: egui::Rect, drawn: &mut Drawn) {
    match shape {
        egui::Shape::Text(text) => {
            let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
            drawn
                .texts
                .push((text.galley.text().to_owned(), rect, clip));
        }
        egui::Shape::Rect(rect) if rect.fill.a() > 0 => drawn.fills.push((rect.rect, clip)),
        egui::Shape::Mesh(mesh) => drawn.meshes.push(mesh.calc_bounds()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, clip, drawn)),
        _ => {}
    }
}

impl Drawn {
    fn text(&self, text: &str) -> egui::Rect {
        self.texts
            .iter()
            .find(|(shown, _, _)| shown == text)
            .map(|&(_, rect, _)| rect)
            .unwrap_or_else(|| panic!("{text} not drawn"))
    }

    /// The smallest filled rect around the row's name, and its clip rect.
    fn band(&self, name: &str) -> (egui::Rect, egui::Rect) {
        let label = self.text(name);
        self.fills
            .iter()
            .filter(|(fill, _)| fill.contains_rect(label))
            .min_by(|a, b| a.0.area().total_cmp(&b.0.area()))
            .copied()
            .unwrap_or_else(|| panic!("no band under {name}"))
    }

    /// The text drawn inside the band, other than the row's name.
    fn in_band(&self, band: egui::Rect, name: &str) -> Vec<(String, egui::Rect)> {
        self.texts
            .iter()
            .filter(|(text, rect, _)| text != name && band.contains_rect(*rect))
            .map(|(text, rect, _)| (text.clone(), *rect))
            .collect()
    }
}

fn chip(control: &crate::input::Control) -> String {
    format!("{} \u{d7}", control.short_label())
}

#[test]
fn every_band_is_as_wide_as_the_page() {
    for layout in [Bindings::default(), crowded()] {
        let drawn = draw(layout, None);
        // A crowded page scrolls, and egui doesn't draw the rows below it.
        let widths: Vec<f32> = NAMES
            .iter()
            .filter(|&&name| drawn.texts.iter().any(|(text, _, _)| text == name))
            .map(|name| drawn.band(name).0.width())
            .collect();
        assert!(widths.len() >= 4, "{} bands drawn", widths.len());
        for width in &widths {
            assert!((width - widths[0]).abs() < 0.5, "widths {widths:?}");
        }
    }
}

#[test]
fn a_rows_name_add_and_chips_share_one_centre_line() {
    let layout = Bindings::default();
    let drawn = draw(layout.clone(), None);
    for (button, name) in ORDER.into_iter().zip(NAMES) {
        let centre = drawn.text(name).center().y;
        let (band, _) = drawn.band(name);
        let inside = drawn.in_band(band, name);
        let add = inside
            .iter()
            .find(|(text, _)| text == "+ Add")
            .unwrap_or_else(|| panic!("no + Add in {name}'s band"));
        assert!(
            (add.1.center().y - centre).abs() < 0.5,
            "{name}: + Add at {}, name at {centre}",
            add.1.center().y
        );
        for control in layout.controls(button) {
            let chip = drawn.text(&chip(control));
            assert!(
                (chip.center().y - centre).abs() < 0.5,
                "{name}: {control} at {}, name at {centre} (a wrapped row?)",
                chip.center().y
            );
        }
    }
}

#[test]
fn a_wrapped_rows_first_line_shares_the_names_centre_line() {
    let layout = crowded();
    let drawn = draw(layout.clone(), None);
    let centre = drawn.text("Up").center().y;
    let first = layout.controls(Button::Up)[0];
    let chip = drawn.text(&chip(&first));
    assert!(
        (chip.center().y - centre).abs() < 0.5,
        "{first} at {}, Up at {centre}",
        chip.center().y
    );
}

#[test]
fn the_capture_prompt_shares_its_rows_centre_line() {
    for button in [Button::Up, Button::A, Button::Select] {
        let drawn = draw(Bindings::default(), Some(button));
        let name = NAMES[ORDER.iter().position(|&b| b == button).unwrap()];
        let centre = drawn.text(name).center().y;
        let prompt = drawn.text("Press a key or button\u{2026}");
        assert!(
            (prompt.center().y - centre).abs() < 0.5,
            "{name}: prompt at {}, name at {centre}",
            prompt.center().y
        );
    }
}

/// egui draws a fade over the edge of an area that can scroll further.
#[test]
fn the_default_page_does_not_scroll() {
    let drawn = draw(Bindings::default(), None);
    for name in NAMES {
        let (band, _) = drawn.band(name);
        for mesh in &drawn.meshes {
            assert!(
                !mesh.intersects(band.shrink(0.5)),
                "a fade {mesh:?} over {name}'s band {band:?}: the page scrolls"
            );
        }
    }
}

#[test]
fn the_focused_row_is_scrolled_into_view() {
    for row in [7, 3, 0] {
        let mut menu = on_controls_with(crowded());
        // Down to the last row first, so the way back up scrolls too.
        menu.keys(&downs(7, &[]));
        let ups = vec![Up; 7 - row];
        if !ups.is_empty() {
            menu.keys(&ups);
        }
        menu.frame();
        let drawn = draw_menu(&mut menu);
        let name = NAMES[row];
        let (band, clip) = drawn.band(name);
        let add = drawn
            .in_band(band, name)
            .into_iter()
            .find(|(text, _)| text == "+ Add")
            .unwrap_or_else(|| panic!("no + Add in {name}'s band"))
            .1;
        assert!(
            clip.expand(0.5).contains_rect(add),
            "{name}'s + Add {add:?} outside the scroll area {clip:?}"
        );
    }
}

/// The band of the row with the focus, and the scroll area's clip rect.
fn focused_band(menu: &mut Menu, name: &str) -> (egui::Rect, egui::Rect) {
    menu.frame();
    draw_menu(menu).band(name)
}

#[test]
fn the_focused_rows_whole_band_is_scrolled_into_view() {
    // Down through every row, then back up: each band is shown whole, its
    // wrapped lines too, not only the line with "+ Add".
    let mut menu = on_controls_with(crowded());
    for name in &NAMES[1..] {
        menu.keys(&[Down]);
        let (band, clip) = focused_band(&mut menu, name);
        assert!(
            clip.expand(0.5).contains_rect(band),
            "down to {name}: its band {band:?} not inside the scroll area {clip:?}"
        );
    }
    for name in NAMES[..NAMES.len() - 1].iter().rev() {
        menu.keys(&[Up]);
        let (band, clip) = focused_band(&mut menu, name);
        assert!(
            clip.expand(0.5).contains_rect(band),
            "up to {name}: its band {band:?} not inside the scroll area {clip:?}"
        );
    }
}
