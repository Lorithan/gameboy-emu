//! #137 G6: the window size row on the settings page (docs/tasks/GUI.md,
//! "G6 decisions" 6). Written ahead of implementation; wired in with
//! `mod scale;` at the end of `gui/tests/menu.rs`.
//!
//! Below the palette buttons, "Window size" offers one button per scale from
//! 2x to the largest that fits, which the application gives the GUI with
//! `Gui::set_largest_scale`; the buttons wrap onto more lines when needed.
//! Back follows. A scale button gives its scale, saved at once, also when it
//! is the current one, as the theme and palette buttons do. Tab steps
//! through the buttons in order, whatever line they are on.

use super::{Down, Menu, Return, Right, Tab, Up, saved};
use crate::gui::MenuChoice;
use crate::settings::{Palette, SettingChange};

/// The settings page, focused on Green, the last palette button.
fn on_green(largest: u8) -> Menu {
    let mut menu = Menu::open(true);
    menu.gui.set_largest_scale(largest);
    menu.enter_settings();
    assert_eq!(menu.keys(&[Down, Down, Down, Down, Right]), None);
    menu
}

#[test]
fn each_scale_button_gives_its_scale_and_is_saved() {
    for largest in [4, 9] {
        for scale in 2..=largest {
            let mut menu = on_green(largest);
            menu.settings.scale = scale;
            let mut keys = vec![Tab; usize::from(scale - 1)];
            keys.push(Return);
            assert_eq!(
                menu.keys(&keys),
                saved(SettingChange::Scale(scale)),
                "{scale} of {largest}"
            );
        }
    }
}

#[test]
fn the_buttons_stop_at_the_largest_then_back_follows() {
    for largest in [2, 3, 10] {
        let mut menu = on_green(largest);
        let mut keys = vec![Tab; usize::from(largest)];
        keys.push(Return);
        assert_eq!(menu.keys(&keys), None, "{largest}");
        assert!(!menu.gui.back(), "Back went to the main page: {largest}");
    }
}

/// Which button Down from a wide palette button lands on depends on the
/// buttons' widths, so only the row is pinned here, not the button.
#[test]
fn the_row_sits_between_the_palette_row_and_back() {
    for palette_rights in [0, 1] {
        let mut menu = Menu::open(true);
        menu.gui.set_largest_scale(4);
        menu.enter_settings();
        let mut keys = vec![Down, Down, Down, Down];
        keys.extend(std::iter::repeat_n(Right, palette_rights));
        keys.extend([Down, Return]);
        let choice = menu.keys(&keys);
        assert!(
            matches!(
                choice,
                Some(MenuChoice::Setting {
                    change: SettingChange::Scale(2..=4),
                    save: true
                })
            ),
            "down from the palette row: {choice:?}"
        );
    }

    for scale in 2..=4u8 {
        let mut menu = on_green(4);
        let mut keys = vec![Tab; usize::from(scale - 1)];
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
            "up from {scale}x: {choice:?}"
        );

        let mut menu = on_green(4);
        let mut keys = vec![Tab; usize::from(scale - 1)];
        keys.extend([Down, Return]);
        assert_eq!(menu.keys(&keys), None, "down from {scale}x");
        assert!(!menu.gui.back(), "Back went to the main page: {scale}x");
    }
}
