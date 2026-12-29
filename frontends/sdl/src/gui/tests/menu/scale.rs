//! #137 G6: the window size row on the settings page (docs/tasks/GUI.md,
//! "G6 amendment: the GUI follows the image, and the row becomes a
//! stepper"). Wired in with `mod scale;` at the end of `gui/tests/menu.rs`.
//!
//! Below the palette buttons, "Window size" is one line: "-", the scale in
//! use, "+". "-" gives the scale below and "+" the scale above, saved at
//! once. The step starts from the scale in use (`current_scale`: the
//! window's whole scale, or the saved one while fullscreen), or from the
//! saved scale capped at the largest when the window is between scales. At
//! 2x "-" gives nothing, and at the largest "+" gives nothing. Pressing
//! keeps the focus, so presses repeat. Back follows. Tab from Green reaches
//! "-", then "+".

use super::{Down, Left, Menu, Return, Right, Tab, Up, saved};
use crate::gui::MenuChoice;
use crate::settings::{Palette, SettingChange};

const MINUS: usize = 1;
const PLUS: usize = 2;

/// The settings page, focused on Green, the last palette button.
fn on_green(largest: u8, size: (u32, u32), fullscreen: bool, saved: u8) -> Menu {
    let mut menu = Menu::open(true);
    menu.size = size;
    menu.settings.fullscreen = fullscreen;
    menu.settings.scale = saved;
    menu.gui.set_largest_scale(largest);
    menu.enter_settings();
    assert_eq!(menu.keys(&[Down, Down, Down, Down, Right]), None);
    menu
}

/// Presses "-" or "+" on a page set up as `on_green` sets it up.
fn press(
    button: usize,
    largest: u8,
    size: (u32, u32),
    fullscreen: bool,
    saved: u8,
) -> Option<MenuChoice> {
    let mut menu = on_green(largest, size, fullscreen, saved);
    let mut keys = vec![Tab; button];
    keys.push(Return);
    menu.keys(&keys)
}

#[test]
fn the_stepper_steps_from_the_window_scale() {
    for (size, scale) in [((640, 576), 4), ((960, 864), 6), ((480, 432), 3)] {
        // The saved scale differs, so a step from it would show.
        assert_eq!(
            press(MINUS, 9, size, false, 8),
            saved(SettingChange::Scale(scale - 1)),
            "- at {scale}x"
        );
        assert_eq!(
            press(PLUS, 9, size, false, 8),
            saved(SettingChange::Scale(scale + 1)),
            "+ at {scale}x"
        );
    }
}

#[test]
fn the_stepper_stops_at_two_and_at_the_largest() {
    assert_eq!(press(MINUS, 9, (320, 288), false, 4), None, "- at 2x");
    assert_eq!(press(PLUS, 9, (1440, 1296), false, 4), None, "+ at 9x of 9");
    assert_eq!(press(PLUS, 4, (640, 576), false, 9), None, "+ at 4x of 4");
    assert_eq!(
        press(MINUS, 9, (1440, 1296), false, 4),
        saved(SettingChange::Scale(8)),
        "- at 9x of 9"
    );
    assert_eq!(
        press(PLUS, 9, (320, 288), false, 4),
        saved(SettingChange::Scale(3)),
        "+ at 2x"
    );
}

#[test]
fn between_scales_the_stepper_steps_from_the_saved_scale_capped_at_the_largest() {
    let between = (700, 600);
    assert_eq!(
        press(MINUS, 9, between, false, 6),
        saved(SettingChange::Scale(5))
    );
    assert_eq!(
        press(PLUS, 9, between, false, 6),
        saved(SettingChange::Scale(7))
    );
    assert_eq!(
        press(MINUS, 9, between, false, 10),
        saved(SettingChange::Scale(8)),
        "10 saved, 9 the largest"
    );
    assert_eq!(
        press(PLUS, 9, between, false, 10),
        None,
        "10 saved, 9 the largest"
    );
}

#[test]
fn while_fullscreen_the_stepper_steps_from_the_saved_scale() {
    let display = (2560, 1440);
    assert_eq!(
        press(MINUS, 9, display, true, 7),
        saved(SettingChange::Scale(6))
    );
    assert_eq!(
        press(PLUS, 9, display, true, 7),
        saved(SettingChange::Scale(8))
    );
    assert_eq!(press(MINUS, 9, display, true, 2), None, "- at 2x");
    assert_eq!(press(PLUS, 9, display, true, 9), None, "+ at the largest");
}

#[test]
fn pressing_keeps_the_focus_so_presses_repeat() {
    let mut menu = on_green(9, (640, 576), false, 4);
    assert_eq!(
        menu.keys(&[Tab, Tab, Return]),
        saved(SettingChange::Scale(5))
    );
    assert_eq!(menu.keys(&[Return]), saved(SettingChange::Scale(5)));
    assert_eq!(
        menu.keys(&[Left, Return]),
        saved(SettingChange::Scale(3)),
        "Left moves to -"
    );
}

/// Which of "-" and "+" Down from a wide palette button lands on depends on
/// the widths, so only the row is pinned.
#[test]
fn the_row_sits_between_the_palette_row_and_back() {
    let step = [
        saved(SettingChange::Scale(3)),
        saved(SettingChange::Scale(5)),
    ];
    for palette_rights in [0, 1] {
        let mut menu = Menu::open(true);
        menu.gui.set_largest_scale(9);
        menu.enter_settings();
        let mut keys = vec![Down, Down, Down, Down];
        keys.extend(std::iter::repeat_n(Right, palette_rights));
        keys.extend([Down, Return]);
        let choice = menu.keys(&keys);
        assert!(
            step.contains(&choice),
            "down from the palette row: {choice:?}"
        );
    }

    for button in [MINUS, PLUS] {
        let mut menu = on_green(9, (640, 576), false, 4);
        let mut keys = vec![Tab; button];
        keys.extend([Up, Return]);
        let choice = menu.keys(&keys);
        assert!(
            matches!(
                choice,
                Some(MenuChoice::Setting {
                    change: SettingChange::Palette(Palette::Grey | Palette::Green),
                    save: true
                })
            ),
            "up from {button}: {choice:?}"
        );

        let mut menu = on_green(9, (640, 576), false, 4);
        let mut keys = vec![Tab; button];
        keys.extend([Down, Down, Return]);
        assert_eq!(menu.keys(&keys), None, "down from {button}");
        assert!(!menu.gui.back(), "Back went to the main page: {button}");
    }
}
