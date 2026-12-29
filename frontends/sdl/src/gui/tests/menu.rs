//! #123 G2a: the menu's pages (docs/tasks/GUI.md, "G2a decisions" 2-5).
//! Written ahead of implementation.
//!
//! These drive egui itself: each step presses one key and runs one frame.
//! The menu opens on its main page: Resume, Settings, Back to library, Quit
//! in a game, Back, Settings and Quit on the library (renamed by #124 G3;
//! Back added 2026-12-28). Back closes the menu as Resume does.
//! Amended for G3: off a game the menu is drawn over a library with games,
//! so every test here also checks that the menu, not the list, takes the
//! keys. Choosing Settings shows the
//! settings page, focused on its first control: the volume slider, then
//! Mute, Fullscreen, the System, Light and Dark buttons in a row, and Back
//! (amended for #134 G2b: the palette and window size rows, then Controls…,
//! come before Back).
//! `Gui::back` goes back one page and says whether it did; on the main page
//! it does nothing and says false, so the application closes the menu.
//! Going back focuses Settings, and reopening the menu starts on the main
//! page. A change on the settings page is returned as
//! `MenuChoice::Setting`; a key step, a checkbox and a theme button are each
//! saved at once (`save: true`). Opening and leaving the page give the
//! application nothing.
//!
//! The slider moves in steps of 1 (decision 3, amended). Up from Mute goes
//! back to the slider, not into the number box beside it. Tab from the
//! slider opens the box with its text selected; a typed volume is saved
//! once, on Enter or on leaving the box, clamped to the maximum, and nothing
//! is reported while typing. Escape while typing (`Gui::back`) cancels the
//! edit and stays on the page. Text that is not a number saves nothing.

use sdl3::{
    event::Event,
    keyboard::{Mod, Scancode},
};

use std::path::PathBuf;

use super::super::{Gui, MenuChoice, View};
use crate::library::{Game, Library};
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
    /// The drawable size in pixels given to `Gui::run`.
    size: (u32, u32),
    /// Shown under the menu when not in a game.
    library: Library,
}

/// A game, or the library under the menu.
fn view(in_game: bool, library: &Library) -> View<'_> {
    if in_game {
        View::Game
    } else {
        View::Library {
            library,
            scanning: None,
        }
    }
}

/// A library of two playable games.
fn two_games() -> Library {
    let game = |name: &str| Game {
        path: PathBuf::from(format!(r"F:\Games\{name}.gb")),
        name: name.to_owned(),
        folder: None,
        unplayable: None,
    };
    Library::Scanned {
        folder: PathBuf::from(r"F:\Games"),
        games: vec![game("Alpha"), game("Beta")],
    }
}

impl Menu {
    /// The menu, opened and drawn once.
    fn open(in_game: bool) -> Self {
        let mut menu = Self {
            gui: Gui::new(1.0, true),
            in_game,
            settings: Settings::default(),
            size: SIZE,
            library: two_games(),
        };
        menu.gui.set_largest_scale(4);
        menu.gui.set_menu(true);
        menu.frame();
        menu
    }

    fn frame(&mut self) -> Option<MenuChoice> {
        let view = view(self.in_game, &self.library);
        let (mut output, choice) = self
            .gui
            .run(self.size, view, false, Vec::new(), &self.settings);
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

    /// Types text, as SDL sends it, in one frame.
    fn text(&mut self, text: &str) -> Option<MenuChoice> {
        self.gui.push(&Event::TextInput {
            timestamp: 0,
            window_id: 1,
            text: text.to_owned(),
        });
        self.frame()
    }

    /// From the main page in a game or on the library, onto the settings page.
    fn enter_settings(&mut self) {
        let keys = [Scancode::Down, Scancode::Return];
        assert_eq!(self.keys(&keys), None, "opening the page chooses nothing");
    }
}

use Scancode::{Backspace, Delete, Down, End, Home, Left, Return, Right, Tab, Up};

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
fn on_the_library_back_is_the_first_item_and_closes_the_menu() {
    let mut menu = Menu::open(false);
    assert_eq!(menu.keys(&[Return]), Some(MenuChoice::Resume));
}

#[test]
fn on_the_library_settings_is_the_second_item() {
    let mut menu = Menu::open(false);
    assert_eq!(menu.keys(&[Down, Return]), None);
    assert!(menu.gui.back(), "on the settings page");
    assert!(!menu.gui.back(), "then on the main page");
}

#[test]
fn the_items_around_settings_are_unchanged() {
    let mut menu = Menu::open(true);
    assert_eq!(menu.keys(&[Return]), Some(MenuChoice::Resume));
    let mut menu = Menu::open(true);
    assert_eq!(
        menu.keys(&[Down, Down, Return]),
        Some(MenuChoice::ToLibrary)
    );
    let mut menu = Menu::open(true);
    assert_eq!(
        menu.keys(&[Down, Down, Down, Return]),
        Some(MenuChoice::Quit)
    );
    let mut menu = Menu::open(false);
    assert_eq!(menu.keys(&[Down, Down, Return]), Some(MenuChoice::Quit));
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
        assert_eq!(
            menu.keys(&[Down, Down, Down, Down, Down, Down, Down, Return]),
            None
        );
        assert!(!menu.gui.back(), "on the main page, in game: {in_game}");
        assert_eq!(menu.keys(&[Return]), None, "Settings has focus");
        assert!(menu.gui.back(), "in game: {in_game}");
    }
}

#[test]
fn reopening_the_menu_starts_on_the_main_page() {
    for in_game in [false, true] {
        let mut menu = Menu::open(in_game);
        menu.enter_settings();
        menu.gui.set_menu(false);
        menu.frame();
        menu.gui.set_menu(true);
        menu.frame();
        assert!(!menu.gui.back(), "in game: {in_game}");
        assert_eq!(
            menu.keys(&[Return]),
            Some(MenuChoice::Resume),
            "Resume or Back has focus, in game: {in_game}"
        );
    }
}

#[test]
fn the_page_opens_on_the_volume_slider_and_a_step_is_saved() {
    for (volume, scancode, set) in [
        (50, Right, 51),
        (50, Left, 49),
        (0, Right, 1),
        (99, Right, 100),
    ] {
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

#[test]
fn up_from_mute_returns_to_the_slider() {
    let mut menu = Menu::open(true);
    menu.settings.volume = 50;
    menu.enter_settings();
    assert_eq!(
        menu.keys(&[Down, Up, Right]),
        saved(SettingChange::Volume(51))
    );
}

/// On the settings page with the given volume, typing into the number box.
fn typing(volume: u8) -> Menu {
    let mut menu = Menu::open(true);
    menu.settings.volume = volume;
    menu.enter_settings();
    assert_eq!(menu.press(Tab), None, "Tab chooses nothing");
    menu
}

#[test]
fn a_typed_volume_is_saved_once_on_enter() {
    for (text, set) in [("37", 37), ("0", 0), ("100", 100), ("5", 5)] {
        let mut menu = typing(50);
        assert_eq!(menu.text(text), None, "nothing while typing {text}");
        assert_eq!(
            menu.press(Return),
            saved(SettingChange::Volume(set)),
            "{text}"
        );
        menu.settings.volume = set;
        for _ in 0..3 {
            assert_eq!(menu.frame(), None, "saved once: {text}");
        }
    }
}

#[test]
fn a_typed_volume_above_the_maximum_gives_the_maximum() {
    for text in ["101", "250", "999"] {
        let mut menu = typing(50);
        menu.text(text);
        assert_eq!(
            menu.press(Return),
            saved(SettingChange::Volume(100)),
            "{text}"
        );
    }
}

#[test]
fn leaving_the_box_saves_the_typed_volume() {
    let mut menu = typing(50);
    menu.text("37");
    assert_eq!(menu.press(Tab), saved(SettingChange::Volume(37)));
}

#[test]
fn escape_while_typing_cancels_the_edit_and_stays_on_the_page() {
    let mut menu = typing(50);
    menu.text("37");
    assert!(menu.gui.back(), "Escape is taken by the edit");
    for _ in 0..3 {
        assert_eq!(menu.frame(), None, "nothing saved");
    }
    assert_eq!(
        menu.keys(&[Right]),
        saved(SettingChange::Volume(51)),
        "the slider has focus and the volume is unchanged"
    );
    assert!(menu.gui.back(), "still on the settings page");
    assert!(!menu.gui.back(), "then on the main page");
}

#[test]
fn text_that_is_not_a_number_saves_nothing() {
    for text in ["x", "-", "."] {
        let mut menu = typing(50);
        menu.text(text);
        assert_eq!(menu.press(Return), None, "{text:?}");
    }
    let mut menu = typing(50);
    assert_eq!(menu.keys(&[Backspace, Return]), None, "empty");
}

#[test]
fn backspace_delete_home_and_end_edit_the_typed_volume() {
    for (keys, set) in [
        (&[Backspace][..], 3),
        (&[Home, Delete], 7),
        (&[Home, End, Backspace], 3),
    ] {
        let mut menu = typing(50);
        menu.text("37");
        assert_eq!(menu.keys(keys), None, "{keys:?}");
        assert_eq!(
            menu.press(Return),
            saved(SettingChange::Volume(set)),
            "{keys:?}"
        );
    }
}

mod palette;

mod scale;

mod fit;

mod controls;
