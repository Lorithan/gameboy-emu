//! #124 G3: the library screen (docs/tasks/GUI.md, "G3 decisions" 4 and 9-13).
//! Written ahead of implementation; wired in with `mod library;` in
//! `gui/tests.rs`.
//!
//! These drive egui itself, as the menu tests do: each step presses one key
//! and runs one frame. `Gui::run` is given `View::Library { library, scanning }` and
//! returns the screen's choices as `MenuChoice`s: `Launch(path)`,
//! `ChooseFolder`, `Rescan` and `OpenRom`.
//!
//! - At the top, left to right: "Choose folder…", "Rescan" (only with a
//!   folder) and "Open ROM…"; below them, one row per game.
//! - With no folder, a missing folder or no games found, "Choose folder…"
//!   has focus. With games, the first playable game has focus.
//! - A greyed game takes no focus, so the arrows pass over it.
//! - `Gui::focus_game(path)` gives the focus to that game when it is listed
//!   and playable, otherwise to the first playable game.
//! - The focused game keeps its focus when the list is replaced (a rescan)
//!   and while the menu is open over the screen.
//! - `Gui::focus_first_game` (a new folder, 2026-12-28) forgets the focused
//!   game and focuses the first playable one, or "Choose folder…" when there
//!   is none, whatever has the focus.

use std::path::PathBuf;

use sdl3::{
    event::Event,
    keyboard::{Mod, Scancode},
};

use super::super::{Gui, MenuChoice, View};
use crate::{
    library::{Game, Library, Unplayable},
    scale::gui_scale,
    settings::Settings,
};

use Scancode::{Down, Left, Return, Right, Up};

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

fn path(name: &str) -> PathBuf {
    PathBuf::from(format!(r"F:\Games\{name}.gb"))
}

fn game(name: &str) -> Game {
    Game {
        path: path(name),
        name: name.to_owned(),
        folder: None,
        unplayable: None,
    }
}

fn greyed(name: &str) -> Game {
    Game {
        unplayable: Some(Unplayable::ColorOnly),
        ..game(name)
    }
}

fn scanned(games: Vec<Game>) -> Library {
    Library::Scanned {
        folder: PathBuf::from(r"F:\Games"),
        games,
    }
}

fn launch(name: &str) -> Option<MenuChoice> {
    Some(MenuChoice::Launch(path(name)))
}

struct Home {
    gui: Gui,
    library: Library,
    /// The folder being scanned, if any (#138, `library/scanning.rs`).
    scanning: Option<PathBuf>,
    settings: Settings,
    size: (u32, u32),
}

impl Home {
    /// The library screen, drawn once.
    fn show(library: Library) -> Self {
        let mut home = Self {
            gui: Gui::new(1.0, true),
            library,
            settings: Settings::default(),
            scanning: None,
            size: SIZE,
        };
        home.gui.set_largest_scale(4);
        home.frame();
        home
    }

    fn frame(&mut self) -> Option<MenuChoice> {
        let (mut output, choice) = self.gui.run(
            self.size,
            View::Library {
                library: &self.library,
                scanning: self.scanning.as_deref(),
            },
            false,
            Vec::new(),
            &self.settings,
        );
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
}

/// Every state in which "Choose folder…" has the focus.
fn without_games() -> [(Library, &'static str); 4] {
    [
        (Library::NoFolder, "no folder"),
        (Library::Missing(PathBuf::from(r"F:\Gone")), "missing"),
        (scanned(Vec::new()), "no games"),
        (scanned(vec![greyed("a"), greyed("b")]), "only greyed games"),
    ]
}

#[test]
fn without_a_playable_game_choose_folder_has_the_focus() {
    for (library, state) in without_games() {
        let mut home = Home::show(library);
        assert_eq!(
            home.keys(&[Return]),
            Some(MenuChoice::ChooseFolder),
            "{state}"
        );
    }
}

#[test]
fn with_no_folder_open_rom_is_beside_choose_folder_and_there_is_no_rescan() {
    let mut home = Home::show(Library::NoFolder);
    assert_eq!(home.keys(&[Right, Return]), Some(MenuChoice::OpenRom));
    let mut home = Home::show(Library::NoFolder);
    assert_eq!(
        home.keys(&[Right, Right, Return]),
        Some(MenuChoice::OpenRom)
    );
}

#[test]
fn with_a_folder_rescan_then_open_rom_follow_choose_folder() {
    for (library, state) in without_games().into_iter().skip(1) {
        let mut home = Home::show(library.clone());
        assert_eq!(
            home.keys(&[Right, Return]),
            Some(MenuChoice::Rescan),
            "{state}"
        );
        let mut home = Home::show(library);
        assert_eq!(
            home.keys(&[Right, Right, Return]),
            Some(MenuChoice::OpenRom),
            "{state}"
        );
    }
}

#[test]
fn the_first_game_has_the_focus_and_enter_launches_it() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
    assert_eq!(home.keys(&[Return]), launch("Alpha"));
}

#[test]
fn a_greyed_game_never_has_the_focus() {
    let mut home = Home::show(scanned(vec![greyed("Alpha"), game("Beta")]));
    assert_eq!(home.keys(&[Return]), launch("Beta"), "first playable");

    let mut home = Home::show(scanned(vec![game("Alpha"), greyed("Beta"), game("Gamma")]));
    assert_eq!(home.keys(&[Down, Return]), launch("Gamma"), "passed over");
    let mut home = Home::show(scanned(vec![game("Alpha"), greyed("Beta"), game("Gamma")]));
    assert_eq!(home.keys(&[Down, Up, Return]), launch("Alpha"), "and back");
}

#[test]
fn up_from_the_first_game_reaches_the_buttons() {
    for (keys, choice) in [
        (&[Up, Left, Left, Return][..], MenuChoice::ChooseFolder),
        (&[Up, Left, Left, Right, Return], MenuChoice::Rescan),
        (&[Up, Right, Right, Return], MenuChoice::OpenRom),
    ] {
        let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
        assert_eq!(home.keys(keys), Some(choice.clone()), "{keys:?}");
    }
}

#[test]
fn down_reaches_every_game_in_a_long_list() {
    let names: Vec<String> = (0..60).map(|i| format!("Game {i:02}")).collect();
    let mut home = Home::show(scanned(names.iter().map(|n| game(n)).collect()));
    for _ in 0..59 {
        assert_eq!(home.press(Down), None);
    }
    assert_eq!(home.keys(&[Return]), launch("Game 59"));
}

#[test]
fn focus_game_gives_that_game_the_focus() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta"), game("Gamma")]));
    home.gui.focus_game(&path("Gamma"));
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Gamma"));
    assert_eq!(
        home.keys(&[Up, Return]),
        launch("Beta"),
        "and moves from it"
    );
}

#[test]
fn focus_game_before_the_screen_is_first_drawn_holds() {
    let mut gui = Gui::new(1.0, true);
    gui.focus_game(&path("Beta"));
    let mut home = Home {
        gui,
        library: scanned(vec![game("Alpha"), game("Beta")]),
        settings: Settings::default(),
        scanning: None,
        size: SIZE,
    };
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Beta"));
}

#[test]
fn focus_game_on_a_greyed_or_missing_game_gives_the_first_playable() {
    for name in ["Beta", "Zeta"] {
        let mut home = Home::show(scanned(vec![
            greyed("Alpha"),
            greyed("Beta"),
            game("Gamma"),
        ]));
        home.gui.focus_game(&path(name));
        home.frame();
        assert_eq!(home.keys(&[Return]), launch("Gamma"), "{name}");
    }
}

#[test]
fn a_rescan_keeps_the_focused_game() {
    let mut home = Home::show(scanned(vec![game("Beta"), game("Gamma")]));
    assert_eq!(home.press(Down), None);
    home.library = scanned(vec![game("Alpha"), game("Beta"), game("Gamma")]);
    // Two frames for the new list, as a rescan never meets a key at once.
    home.frame();
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Gamma"));
}

#[test]
fn a_new_folder_focuses_its_first_playable_game_not_choose_folder() {
    // The folder dialog is opened from "Choose folder…", which keeps the focus.
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
    assert_eq!(home.press(Up), None);
    assert_eq!(home.press(Left), None);
    assert_eq!(home.press(Left), None);
    home.library = scanned(vec![greyed("Delta"), game("Echo"), game("Foxtrot")]);
    home.gui.focus_first_game();
    home.frame();
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Echo"));
}

#[test]
fn choosing_the_same_folder_again_starts_from_its_first_game() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta"), game("Gamma")]));
    assert_eq!(home.press(Down), None);
    assert_eq!(home.press(Down), None);
    home.gui.focus_first_game();
    home.frame();
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Alpha"));
}

#[test]
fn a_new_folder_without_a_playable_game_focuses_choose_folder() {
    for (library, state) in without_games().into_iter().skip(1) {
        // "Open ROM…" keeps the focus unless something moves it.
        let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
        for key in [Up, Right, Right] {
            assert_eq!(home.press(key), None);
        }
        home.library = library;
        home.gui.focus_first_game();
        home.frame();
        home.frame();
        assert_eq!(
            home.keys(&[Return]),
            Some(MenuChoice::ChooseFolder),
            "{state}"
        );
    }
}

#[test]
fn focus_first_game_after_focus_game_wins() {
    let mut gui = Gui::new(1.0, true);
    gui.focus_game(&path("Beta"));
    gui.focus_first_game();
    let mut home = Home {
        gui,
        library: scanned(vec![game("Alpha"), game("Beta")]),
        settings: Settings::default(),
        scanning: None,
        size: SIZE,
    };
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Alpha"));
}

#[test]
fn a_rescan_that_loses_the_focused_game_focuses_the_first_playable() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
    assert_eq!(home.press(Down), None);
    home.library = scanned(vec![game("Alpha"), greyed("Beta"), game("Gamma")]);
    home.frame();
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Alpha"));
}

#[test]
fn the_menu_takes_the_keys_and_the_game_keeps_its_focus() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
    assert_eq!(home.press(Down), None);
    home.gui.set_menu(true);
    home.frame();
    // Back, Settings, Quit: two Downs then Enter quits rather than launching.
    assert_eq!(home.keys(&[Down, Down, Return]), Some(MenuChoice::Quit));
    home.gui.set_menu(false);
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Beta"));
}

#[test]
fn the_screen_fits_a_two_times_window() {
    let long = PathBuf::from(format!(r"F:\{}", "Very Long Folder Name\\".repeat(12)));
    let libraries = [
        Library::NoFolder,
        Library::Missing(long.clone()),
        Library::Scanned {
            folder: long.clone(),
            games: Vec::new(),
        },
        Library::Scanned {
            folder: long,
            games: vec![
                game("Alpha"),
                Game {
                    folder: Some(PathBuf::from(r"Homebrew\Puzzle")),
                    ..game("A game with a rather long name indeed")
                },
                Game {
                    unplayable: Some(Unplayable::UnsupportedType(0x22)),
                    ..game("Beta")
                },
            ],
        },
    ];
    let size = (320, 288);
    let ppp = gui_scale(size);
    let window = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(size.0 as f32, size.1 as f32) / ppp,
    );
    for library in libraries {
        let mut home = Home::show(library.clone());
        home.size = size;
        home.gui.set_ppp(ppp);
        for _ in 0..3 {
            home.frame();
        }
        let (mut output, _) = home.gui.run(
            size,
            View::Library {
                library: &home.library,
                scanning: None,
            },
            false,
            Vec::new(),
            &home.settings,
        );
        output.textures_delta.clear();
        let mut area = egui::Rect::NOTHING;
        for clipped in &output.shapes {
            area = area.union(clipped.shape.visual_bounding_rect());
        }
        assert!(area.is_positive(), "nothing drawn: {library:?}");
        assert!(
            window.expand(0.5).contains_rect(area),
            "{library:?}: {area:?} outside {window:?}"
        );
    }
}

mod scanning;

mod viewport;
