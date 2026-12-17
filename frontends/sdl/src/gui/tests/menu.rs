//! #123 G2a: the menu's pages (docs/tasks/GUI.md, "G2a decisions" 2-5).
//! Written ahead of implementation.
//!
//! These drive egui itself: each step presses one key and runs one frame.
//! The menu opens on its main page: Resume, Settings, Back to picker, Quit in
//! a game, Settings and Quit on the picker. Choosing Settings shows the
//! settings page, focused on its first control: the volume slider, then
//! Mute, Fullscreen, the System, Light and Dark buttons in a row, and Back.
//! `Gui::back` goes back one page and says whether it did; on the main page
//! it does nothing and says false, so the application closes the menu.
//! Going back focuses Settings, and reopening the menu starts on the main
//! page. A change on the settings page is returned as
//! `MenuChoice::Setting`; a key step, a checkbox and a theme button are each
//! saved at once (`save: true`). Opening and leaving the page give the
//! application nothing.

use sdl3::{
    event::Event,
    keyboard::{Mod, Scancode},
};

use super::super::{Gui, MenuChoice};
use crate::settings::{SettingChange, Settings, Theme};

const SIZE: (u32, u32) = (640, 576);

fn key(scancode: Scancode, down: bool) -> Event {
    let (timestamp, window_id, keycode, keymod, repeat, which, raw) =
        (0, 1, None, Mod::NOMOD, false, 0, 0);
    let scancode = Some(scancode);
    if down {
        Event::KeyDown {
            timestamp,
            window_id,
            keycode,
            scancode,
            keymod,
            repeat,
            which,
            raw,
        }
    } else {
        Event::KeyUp {
            timestamp,
            window_id,
            keycode,
            scancode,
            keymod,
            repeat,
            which,
            raw,
        }
    }
}

struct Menu {
    gui: Gui,
    in_game: bool,
    settings: Settings,
}

impl Menu {
    /// The menu, opened and drawn once.
    fn open(in_game: bool) -> Self {
        let mut menu = Self {
            gui: Gui::new(1.0, true),
            in_game,
            settings: Settings::default(),
        };
        menu.gui.set_menu(true);
        menu.frame();
        menu
    }

    fn frame(&mut self) -> Option<MenuChoice> {
        let (mut output, choice) =
            self.gui
                .run(SIZE, self.in_game, false, Vec::new(), &self.settings);
        // No painter here: egui asserts that texture changes are handled.
        output.textures_delta.clear();
        choice
    }

    /// Presses and releases one key, a frame each; gives the first choice.
    fn press(&mut self, scancode: Scancode) -> Option<MenuChoice> {
        self.gui.push(&key(scancode, true));
        let first = self.frame();
        self.gui.push(&key(scancode, false));
        first.or(self.frame())
    }

    /// Presses each key in turn; every one but the last must choose nothing.
    fn keys(&mut self, scancodes: &[Scancode]) -> Option<MenuChoice> {
        let (last, before) = scancodes.split_last().unwrap();
        for &scancode in before {
            assert_eq!(self.press(scancode), None, "{scancode:?}");
        }
        self.press(*last)
    }

    /// From the main page in a game or on the picker, onto the settings page.
    fn enter_settings(&mut self) {
        let keys: &[Scancode] = if self.in_game {
            &[Scancode::Down, Scancode::Return]
        } else {
            &[Scancode::Return]
        };
        assert_eq!(self.keys(keys), None, "opening the page chooses nothing");
    }
}

use Scancode::{Down, Left, Return, Right};

fn saved(change: SettingChange) -> Option<MenuChoice> {
    Some(MenuChoice::Setting { change, save: true })
}

#[test]
fn the_menu_opens_on_its_main_page() {
    for in_game in [false, true] {
        let mut menu = Menu::open(in_game);
        assert!(!menu.gui.back(), "in game: {in_game}");
    }
}

#[test]
fn in_a_game_settings_is_the_second_item() {
    let mut menu = Menu::open(true);
    assert_eq!(menu.keys(&[Down, Return]), None);
    assert!(menu.gui.back(), "on the settings page");
    assert!(!menu.gui.back(), "then on the main page");
}

#[test]
fn on_the_picker_settings_is_the_first_item() {
    let mut menu = Menu::open(false);
    assert_eq!(menu.keys(&[Return]), None);
    assert!(menu.gui.back(), "on the settings page");
}

#[test]
fn the_items_around_settings_are_unchanged() {
    let mut menu = Menu::open(true);
    assert_eq!(menu.keys(&[Return]), Some(MenuChoice::Resume));
    let mut menu = Menu::open(true);
    assert_eq!(menu.keys(&[Down, Down, Return]), Some(MenuChoice::ToPicker));
    let mut menu = Menu::open(true);
    assert_eq!(
        menu.keys(&[Down, Down, Down, Return]),
        Some(MenuChoice::Quit)
    );
    let mut menu = Menu::open(false);
    assert_eq!(menu.keys(&[Down, Return]), Some(MenuChoice::Quit));
}

#[test]
fn going_back_focuses_settings() {
    for in_game in [false, true] {
        let mut menu = Menu::open(in_game);
        menu.enter_settings();
        assert!(menu.gui.back());
        menu.frame();
        assert_eq!(menu.keys(&[Return]), None, "in game: {in_game}");
        assert!(menu.gui.back(), "Settings chosen again, in game: {in_game}");
    }
}

#[test]
fn the_back_item_returns_to_the_main_page() {
    for in_game in [false, true] {
        let mut menu = Menu::open(in_game);
        menu.enter_settings();
        assert_eq!(menu.keys(&[Down, Down, Down, Down, Return]), None);
        assert!(!menu.gui.back(), "on the main page, in game: {in_game}");
        assert_eq!(menu.keys(&[Return]), None, "Settings has focus");
        assert!(menu.gui.back(), "in game: {in_game}");
    }
}

#[test]
fn reopening_the_menu_starts_on_the_main_page() {
    let mut menu = Menu::open(true);
    menu.enter_settings();
    menu.gui.set_menu(false);
    menu.frame();
    menu.gui.set_menu(true);
    menu.frame();
    assert!(!menu.gui.back());
    assert_eq!(
        menu.keys(&[Return]),
        Some(MenuChoice::Resume),
        "Resume has focus"
    );
}

#[test]
fn the_page_opens_on_the_volume_slider_and_a_step_is_saved() {
    for (volume, scancode, set) in [(50, Right, 55), (50, Left, 45), (0, Right, 5)] {
        let mut menu = Menu::open(true);
        menu.settings.volume = volume;
        menu.enter_settings();
        assert_eq!(
            menu.keys(&[scancode]),
            saved(SettingChange::Volume(set)),
            "{volume} {scancode:?}"
        );
    }
}

#[test]
fn the_mute_checkbox_gives_the_opposite_and_is_saved() {
    for muted in [false, true] {
        let mut menu = Menu::open(true);
        menu.settings.muted = muted;
        menu.enter_settings();
        assert_eq!(
            menu.keys(&[Down, Return]),
            saved(SettingChange::Muted(!muted))
        );
    }
}

#[test]
fn the_fullscreen_checkbox_gives_the_opposite_and_is_saved() {
    for fullscreen in [false, true] {
        let mut menu = Menu::open(false);
        menu.settings.fullscreen = fullscreen;
        menu.enter_settings();
        assert_eq!(
            menu.keys(&[Down, Down, Return]),
            saved(SettingChange::Fullscreen(!fullscreen))
        );
    }
}

#[test]
fn each_theme_button_gives_its_theme_and_is_saved() {
    for (rights, theme) in [(0, Theme::System), (1, Theme::Light), (2, Theme::Dark)] {
        let mut menu = Menu::open(true);
        menu.settings.theme = Theme::Light;
        menu.enter_settings();
        let mut keys = vec![Down, Down, Down];
        keys.extend(std::iter::repeat_n(Right, rights));
        keys.push(Return);
        assert_eq!(
            menu.keys(&keys),
            saved(SettingChange::Theme(theme)),
            "{theme:?}"
        );
    }
}
