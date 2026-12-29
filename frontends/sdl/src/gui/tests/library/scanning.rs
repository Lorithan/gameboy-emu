//! #138 G3b: the library screen during a scan (docs/tasks/GUI.md, "G3b
//! decisions" 4-6). Written ahead of implementation; wired in with
//! `mod scanning;` at the end of `gui/tests/library.rs`, whose `Home` passes
//! `View::Library { library, scanning }`.
//!
//! - While a scan runs, the top row shows the folder being scanned and
//!   "Scanning…" shows below the buttons. "Rescan" is hidden; "Choose
//!   folder…" and "Open ROM…" stay. The last result's heading ("Choose a
//!   folder…", "Folder not found:", "No games found in") is not shown.
//! - A scan of the folder already listed keeps the list shown and usable,
//!   with the focused game keeping the focus. Any other scan shows no list,
//!   and "Choose folder…" has the focus.
//! - Pressing "Rescan" hides it, and the focus goes to the focused game.
//! - When the list arrives, a rescan keeps the focused game; a new folder
//!   (`focus_first_game`, called by `Application`) focuses its first
//!   playable game. The menu keeps the keys until it closes.

use std::path::{Path, PathBuf};

use super::{Home, SIZE, game, greyed, launch, scanned};
use crate::{
    gui::{Gui, MenuChoice, View},
    library::{Game, Library},
    scale::gui_scale,
    settings::Settings,
};

use sdl3::keyboard::Scancode::{Down, Left, Return, Right, Up};

const SCANNING: &str = "Scanning\u{2026}";
/// The folder of `scanned`'s games.
const GAMES: &str = r"F:\Games";
const OTHER: &str = r"F:\Other";

/// The library screen, drawn once while `folder` is being scanned.
fn scanning(library: Library, folder: &str) -> Home {
    let mut home = Home {
        gui: Gui::new(1.0, true),
        library,
        scanning: Some(PathBuf::from(folder)),
        settings: Settings::default(),
        size: SIZE,
    };
    home.gui.set_largest_scale(4);
    home.frame();
    home
}

/// Draws one frame and gives every piece of text in it.
fn texts(home: &mut Home) -> Vec<String> {
    let (mut output, _) = home.gui.run(
        home.size,
        View::Library {
            library: &home.library,
            scanning: home.scanning.as_deref(),
        },
        false,
        Vec::new(),
        &home.settings,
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

const HEADINGS: [&str; 3] = [
    "Choose a folder with your Game Boy games",
    "Folder not found:",
    "No games found in",
];

/// The states with no list while scanning: (library, scanned folder, what).
fn without_a_list() -> [(Library, &'static str, &'static str); 5] {
    [
        (Library::NoFolder, GAMES, "the scan at launch"),
        (
            Library::Missing(PathBuf::from(GAMES)),
            GAMES,
            "a rescan of a missing folder",
        ),
        (
            Library::Missing(PathBuf::from(GAMES)),
            OTHER,
            "a new folder after a missing one",
        ),
        (
            scanned(vec![game("Alpha"), game("Beta")]),
            OTHER,
            "a new folder after a list",
        ),
        (scanned(Vec::new()), OTHER, "a new folder after no games"),
    ]
}

#[test]
fn with_no_list_the_scanned_folder_and_scanning_show_and_choose_folder_has_the_focus() {
    for (library, folder, what) in without_a_list() {
        let mut home = scanning(library, folder);
        let texts = texts(&mut home);
        assert!(shows(&texts, SCANNING), "{what}: {texts:?}");
        assert!(shows(&texts, folder), "{what}: {texts:?}");
        if folder != GAMES {
            assert!(!shows(&texts, GAMES), "{what}: the old folder {texts:?}");
        }
        for hidden in ["Alpha", "Beta"].into_iter().chain(HEADINGS) {
            assert!(!shows(&texts, hidden), "{what}: {hidden} in {texts:?}");
        }
        assert_eq!(
            home.keys(&[Return]),
            Some(MenuChoice::ChooseFolder),
            "{what}"
        );
    }
}

#[test]
fn choosing_a_new_folder_hides_the_list_and_keeps_choose_folder_focused() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
    assert_eq!(
        home.keys(&[Up, Left, Left, Return]),
        Some(MenuChoice::ChooseFolder)
    );
    home.scanning = Some(PathBuf::from(OTHER));
    home.frame();
    home.frame();
    assert!(!shows(&texts(&mut home), "Alpha"));
    assert_eq!(home.keys(&[Return]), Some(MenuChoice::ChooseFolder));
}

#[test]
fn while_scanning_rescan_is_hidden() {
    for (library, folder, what) in without_a_list() {
        let mut home = scanning(library.clone(), folder);
        assert!(!shows(&texts(&mut home), "Rescan"), "{what}");
        assert_eq!(
            home.keys(&[Right, Return]),
            Some(MenuChoice::OpenRom),
            "{what}"
        );
        let mut home = scanning(library, folder);
        assert_eq!(
            home.keys(&[Right, Left, Return]),
            Some(MenuChoice::ChooseFolder),
            "{what}"
        );
    }

    let list = || scanned(vec![game("Alpha"), game("Beta")]);
    let mut home = scanning(list(), GAMES);
    assert!(!shows(&texts(&mut home), "Rescan"), "with the list");
    assert_eq!(
        home.keys(&[Up, Left, Left, Right, Return]),
        Some(MenuChoice::OpenRom),
        "with the list"
    );
    let mut home = scanning(list(), GAMES);
    assert_eq!(
        home.keys(&[Up, Left, Left, Return]),
        Some(MenuChoice::ChooseFolder),
        "with the list"
    );
}

#[test]
fn a_rescan_keeps_the_list_and_the_focused_game_while_it_scans() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta"), game("Gamma")]));
    assert_eq!(home.press(Down), None);
    home.scanning = Some(PathBuf::from(GAMES));
    home.frame();
    home.frame();
    let texts = texts(&mut home);
    for shown in [SCANNING, GAMES, "Alpha", "Beta", "Gamma"] {
        assert!(shows(&texts, shown), "{shown} in {texts:?}");
    }
    assert_eq!(home.keys(&[Return]), launch("Beta"));
    assert_eq!(home.keys(&[Down, Return]), launch("Gamma"), "still usable");
}

#[test]
fn pressing_rescan_gives_the_focus_to_the_focused_game() {
    let mut home = Home::show(scanned(vec![game("Alpha"), game("Beta")]));
    assert_eq!(
        home.keys(&[Up, Left, Left, Right, Return]),
        Some(MenuChoice::Rescan)
    );
    home.scanning = Some(PathBuf::from(GAMES));
    home.frame();
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Alpha"));
}

#[test]
fn when_a_rescans_list_arrives_the_focused_game_keeps_the_focus() {
    let mut home = Home::show(scanned(vec![game("Beta"), game("Gamma")]));
    assert_eq!(home.press(Down), None);
    home.scanning = Some(PathBuf::from(GAMES));
    home.frame();
    home.library = scanned(vec![game("Alpha"), game("Beta"), game("Gamma")]);
    home.scanning = None;
    home.frame();
    home.frame();
    assert!(!shows(&texts(&mut home), SCANNING));
    assert_eq!(home.keys(&[Return]), launch("Gamma"));
}

#[test]
fn when_a_new_folders_list_arrives_its_first_playable_game_has_the_focus() {
    for (library, folder, what) in without_a_list() {
        let mut home = scanning(library, folder);
        home.library = Library::Scanned {
            folder: PathBuf::from(folder),
            games: vec![greyed("Delta"), game("Echo"), game("Foxtrot")],
        };
        home.scanning = None;
        home.gui.focus_first_game();
        home.frame();
        home.frame();
        let texts = texts(&mut home);
        assert!(!shows(&texts, SCANNING), "{what}");
        assert!(shows(&texts, "Echo"), "{what}");
        assert_eq!(home.keys(&[Return]), launch("Echo"), "{what}");
    }
}

#[test]
fn the_menu_keeps_the_keys_when_the_list_arrives() {
    let mut home = scanning(Library::NoFolder, GAMES);
    home.gui.set_menu(true);
    home.frame();
    home.library = scanned(vec![game("Alpha"), game("Beta")]);
    home.scanning = None;
    home.gui.focus_first_game();
    home.frame();
    home.frame();
    // Back, Settings, Quit: the menu has the keys, not the list.
    assert_eq!(home.keys(&[Down, Down, Return]), Some(MenuChoice::Quit));
    home.gui.set_menu(false);
    home.frame();
    assert_eq!(home.keys(&[Return]), launch("Alpha"));
}

#[test]
fn scanning_shows_only_while_a_scan_runs() {
    let libraries = [
        Library::NoFolder,
        Library::Missing(PathBuf::from(GAMES)),
        scanned(Vec::new()),
        scanned(vec![game("Alpha"), greyed("Beta")]),
    ];
    for library in libraries {
        let mut home = Home::show(library.clone());
        let texts = texts(&mut home);
        assert!(!shows(&texts, SCANNING), "{library:?}: {texts:?}");
    }
}

#[test]
fn every_scanning_state_fits_a_two_times_window() {
    let long = PathBuf::from(format!(r"F:\{}", "Very Long Folder Name\\".repeat(12)));
    let list = Library::Scanned {
        folder: long.clone(),
        games: vec![
            game("Alpha"),
            Game {
                folder: Some(PathBuf::from(r"Homebrew\Puzzle")),
                ..game("A game with a rather long name indeed")
            },
            greyed("Beta"),
        ],
    };
    let states = [
        (Library::NoFolder, long.as_path()),
        (Library::Missing(long.clone()), long.as_path()),
        (list.clone(), long.as_path()),
        (list, Path::new(OTHER)),
    ];
    let size = (320, 288);
    let ppp = gui_scale(size);
    let window = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(size.0 as f32, size.1 as f32) / ppp,
    );
    for (library, folder) in states {
        let mut home = scanning(library.clone(), &folder.to_string_lossy());
        home.size = size;
        home.gui.set_ppp(ppp);
        for _ in 0..3 {
            home.frame();
        }
        let (mut output, _) = home.gui.run(
            size,
            View::Library {
                library: &home.library,
                scanning: Some(folder),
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
            "{library:?} scanning {folder:?}: {area:?} outside {window:?}"
        );
    }
}
