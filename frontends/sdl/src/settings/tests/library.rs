//! #124 G3: the `library` key (docs/tasks/GUI.md, "G3 decisions" 2).
//! Written ahead of implementation; wired in with `mod library;` at the end
//! of `settings/tests.rs`.
//!
//! `library = "<folder>"`, a string, read into `Settings::library` as a
//! path. A missing key is no folder, and no folder writes no key. A value
//! that is not a string gives no folder, with a notice naming the key and
//! the value, and keeps the rest. A folder whose path is not valid UTF-8 is
//! left out of the file, and the rest is still written.

use std::path::PathBuf;

use super::{ScratchDirectory, parsed, settings};
use crate::settings::{Palette, Settings, Theme, load, save};

#[test]
fn there_is_no_library_folder_by_default() {
    assert_eq!(Settings::default().library, None);
    assert_eq!(parsed("volume = 40").library, None);
    assert_eq!(parsed("").library, None);
}

#[test]
fn the_library_folder_is_read_as_a_path() {
    for (text, folder) in [
        (r"library = 'F:\Games\Game Boy'", r"F:\Games\Game Boy"),
        (r#"library = "C:\\ROMs""#, r"C:\ROMs"),
        ("library = \"D:/Spiele/Über\"", "D:/Spiele/Über"),
        ("library = 'roms'", "roms"),
    ] {
        assert_eq!(parsed(text).library, Some(PathBuf::from(folder)), "{text}");
    }
}

#[test]
fn the_library_folder_round_trips_as_a_string() {
    for folder in [r"F:\Games\Game Boy", "D:/Spiele/Über", r"\\server\share\gb"] {
        let settings = Settings {
            library: Some(PathBuf::from(folder)),
            ..settings(40, false)
        };
        let text = settings.to_text();
        let value: toml::Table = text.parse().unwrap();
        assert_eq!(
            value.get("library"),
            Some(&toml::Value::String(folder.to_owned())),
            "{text}"
        );
        assert_eq!(parsed(&text), settings);
    }
}

#[test]
fn no_library_folder_writes_no_key() {
    let text = settings(40, false).to_text();
    assert!(!text.contains("library"), "{text}");
}

#[test]
fn a_library_that_is_not_a_string_gives_no_folder_with_a_notice_naming_it_and_keeps_the_rest() {
    for (value, named) in [
        ("42", "42"),
        ("true", "true"),
        ("['F:\\\\Games']", "Games"),
        ("{ path = 'F:\\\\Games' }", "Games"),
    ] {
        let text = format!(
            "volume = 40\nmuted = true\nfullscreen = true\ntheme = \"dark\"\npalette = \"green\"\nscale = 6\nlibrary = {value}"
        );
        let (settings, notice) = Settings::parse(&text).unwrap();
        assert_eq!(settings.library, None, "{value}");
        assert_eq!(
            (
                settings.volume,
                settings.muted,
                settings.fullscreen,
                settings.theme,
                settings.palette,
                settings.scale
            ),
            (40, true, true, Theme::Dark, Palette::Green, 6),
            "{value}"
        );
        let notice = notice.unwrap_or_else(|| panic!("a notice for {value}"));
        assert!(
            notice.contains("library") && notice.contains(named),
            "{value}: {notice}"
        );
    }
}

#[test]
fn the_library_folder_survives_a_save_and_a_load() {
    let dir = ScratchDirectory::create();
    let settings = Settings {
        library: Some(PathBuf::from(r"F:\Games\Game Boy")),
        ..settings(40, true)
    };
    save(dir.settings(), &settings).unwrap();
    assert_eq!(load(dir.settings()), (settings, None));
}

#[cfg(windows)]
#[test]
fn a_folder_that_is_not_utf8_is_left_out_and_the_rest_is_saved() {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};

    // A lone surrogate: a valid Windows file name with no UTF-8 form.
    let mut wide: Vec<u16> = r"F:\Games\".encode_utf16().collect();
    wide.push(0xD800);
    let folder = PathBuf::from(OsString::from_wide(&wide));
    assert_eq!(folder.to_str(), None);

    let settings = Settings {
        library: Some(folder),
        ..settings(40, true)
    };
    let text = settings.to_text();
    assert!(!text.contains("library"), "{text}");

    let dir = ScratchDirectory::create();
    save(dir.settings(), &settings).unwrap();
    let (loaded, notice) = load(dir.settings());
    assert_eq!(notice, None);
    assert_eq!(loaded.library, None);
    assert_eq!((loaded.volume, loaded.muted), (40, true));
}
