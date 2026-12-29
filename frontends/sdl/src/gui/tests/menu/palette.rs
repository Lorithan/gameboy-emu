//! #136 G5: the palette row on the settings page (docs/tasks/GUI.md, "G5
//! decisions" 8). Written ahead of implementation; wired in with
//! `mod palette;` at the end of `gui/tests/menu.rs`.
//!
//! Below the theme buttons, Grey and Green sit in a row, then Back. A
//! palette button gives its palette, saved at once, also when it is the
//! current one, as the theme buttons do.

use super::{Down, Menu, Return, Right, Up, saved};
use crate::settings::{Palette, SettingChange, Theme};

#[test]
fn each_palette_button_gives_its_palette_and_is_saved() {
    for (rights, palette) in [(0, Palette::Grey), (1, Palette::Green)] {
        let mut menu = Menu::open(true);
        menu.settings.palette = Palette::Green;
        menu.enter_settings();
        let mut keys = vec![Down, Down, Down, Down];
        keys.extend(std::iter::repeat_n(Right, rights));
        keys.push(Return);
        assert_eq!(
            menu.keys(&keys),
            saved(SettingChange::Palette(palette)),
            "{palette:?}"
        );
    }
}

#[test]
fn the_palette_row_sits_between_the_theme_row_and_back() {
    let mut menu = Menu::open(true);
    menu.enter_settings();
    assert_eq!(
        menu.keys(&[Down, Down, Down, Down, Up, Return]),
        saved(SettingChange::Theme(Theme::System)),
        "up from Grey"
    );

    let mut menu = Menu::open(true);
    menu.enter_settings();
    assert_eq!(
        menu.keys(&[Down, Down, Down, Down, Down, Down, Down, Return]),
        None
    );
    assert!(!menu.gui.back(), "Back went to the main page");
}
