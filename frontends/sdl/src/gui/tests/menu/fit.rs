//! #137 G6 amendment: the menu fits the smallest window (docs/tasks/GUI.md,
//! "G6 amendment: the GUI follows the image").
//!
//! The GUI scale is the image's whole scale over 4, so a 2x window (320x288
//! pixels) has a GUI scale of 0.5 and the same 640x576 points as a 4x
//! window at the old size. Both menu pages, shadow included, must lie
//! inside the window, whatever the largest scale the row offers.

use super::{Menu, view};
use crate::scale::gui_scale;

const TWO_TIMES: (u32, u32) = (320, 288);

/// The area every shape but the full-window backdrop covers, in points.
fn drawn(menu: &mut Menu) -> (egui::Rect, egui::Rect) {
    let ppp = gui_scale(menu.size);
    let window = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(menu.size.0 as f32, menu.size.1 as f32) / ppp,
    );
    // A few frames, so the modal has settled in the middle.
    for _ in 0..3 {
        menu.frame();
    }
    let view = view(menu.in_game, &menu.library);
    let (mut output, _) = menu
        .gui
        .run(menu.size, view, false, Vec::new(), &menu.settings);
    output.textures_delta.clear();
    let mut area = egui::Rect::NOTHING;
    for clipped in &output.shapes {
        let rect = clipped.shape.visual_bounding_rect();
        if rect.contains_rect(window) {
            continue;
        }
        area = area.union(rect);
    }
    (area, window)
}

fn at_two_times(in_game: bool, largest: u8) -> Menu {
    let mut menu = Menu::open(in_game);
    menu.size = TWO_TIMES;
    menu.gui.set_ppp(gui_scale(TWO_TIMES));
    menu.gui.set_largest_scale(largest);
    menu.frame();
    menu
}

#[test]
fn the_settings_page_fits_a_two_times_window() {
    for in_game in [false, true] {
        for largest in 2..=10 {
            let mut menu = at_two_times(in_game, largest);
            menu.enter_settings();
            let (area, window) = drawn(&mut menu);
            assert!(area.is_positive(), "nothing drawn");
            assert!(
                window.contains_rect(area),
                "in game: {in_game}, largest {largest}: {area:?} outside {window:?}"
            );
        }
    }
}

#[test]
fn the_main_page_fits_a_two_times_window() {
    for in_game in [false, true] {
        let mut menu = at_two_times(in_game, 10);
        let (area, window) = drawn(&mut menu);
        assert!(area.is_positive(), "nothing drawn");
        assert!(
            window.contains_rect(area),
            "in game: {in_game}: {area:?} outside {window:?}"
        );
    }
}
