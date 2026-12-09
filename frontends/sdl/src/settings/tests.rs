//! #110 A8: the settings file (docs/tasks/AUDIO.md, "A8 test contract").
//! Written ahead of implementation.
//!
//! `Settings` holds the volume (0 to `MAX_VOLUME`), mute and any keys this
//! version does not know. `Settings::parse` reads TOML text, giving the
//! settings and a notice if it replaced an out-of-range volume with the
//! default (amended 2026-12-08), and fails on any other error; `to_text`
//! writes it. `load` never fails: it gives the defaults and a notice for a
//! bad file, and never writes. `save` writes atomically through
//! `<path>.tmp`, as saves do.

use std::{
    fs, io,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use super::{Settings, load, save};
use crate::audio::{MAX_VOLUME, gain};

struct ScratchDirectory(PathBuf);

impl ScratchDirectory {
    fn create() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "gameboy-emu-settings-tests-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create scratch directory: {error}"),
            }
        }
    }

    fn settings(&self) -> PathBuf {
        self.0.join("settings.toml")
    }

    fn temp(&self) -> PathBuf {
        self.0.join("settings.toml.tmp")
    }

    fn entries(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        // This directory was created exclusively by this test helper.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn settings(volume: u8, muted: bool) -> Settings {
    Settings {
        volume,
        muted,
        ..Settings::default()
    }
}

/// Parses text that must be valid, with nothing replaced.
fn parsed(text: &str) -> Settings {
    let (settings, notice) = Settings::parse(text).unwrap();
    assert_eq!(notice, None, "{text:?}");
    settings
}

/// Whole numbers outside 0 to `MAX_VOLUME`, including ones no `u8` holds:
/// each resets only the volume (amended 2026-12-08).
const OUT_OF_RANGE: [i64; 7] = [-1, 101, 150, 255, 256, i64::MIN, i64::MAX];

/// Text that is not valid settings, one per error class.
const INVALID: [&str; 7] = [
    "volume = 1.5",
    "volume = \"loud\"",
    "muted = 1",
    "muted = \"yes\"",
    "fullscreen = 1",
    "volume = 80\nvolume = 90",
    "volume = = 80",
];

// --- Defaults and parsing ---

#[test]
fn the_defaults_are_full_volume_not_muted_and_windowed() {
    let defaults = Settings::default();
    assert_eq!(defaults.volume, MAX_VOLUME);
    assert!(!defaults.muted);
    assert!(!defaults.fullscreen);
}

#[test]
fn an_empty_file_gives_the_defaults() {
    assert_eq!(parsed(""), Settings::default());
}

#[test]
fn missing_keys_take_their_defaults() {
    assert_eq!(parsed("muted = true"), settings(MAX_VOLUME, true));
    assert_eq!(parsed("volume = 35"), settings(35, false));
}

#[test]
fn comments_and_blank_lines_are_allowed() {
    let text = "# my settings\n\nvolume = 40 # quieter\n\nmuted = false\n";
    assert_eq!(parsed(text), settings(40, false));
}

#[test]
fn every_volume_from_zero_to_the_maximum_is_accepted() {
    for volume in 0..=MAX_VOLUME {
        assert_eq!(parsed(&format!("volume = {volume}")).volume, volume);
    }
}

#[test]
fn an_out_of_range_volume_takes_the_default_with_a_notice_and_keeps_the_rest() {
    for volume in OUT_OF_RANGE {
        let text = format!("volume = {volume}\nmuted = true\nfuture = 7\n");
        let (read, notice) = Settings::parse(&text).unwrap();
        assert_eq!(read.volume, Settings::default().volume, "volume {volume}");
        assert!(read.muted, "volume {volume}: mute was not kept");
        assert!(notice.is_some(), "volume {volume}: no notice");
        let table: toml::Table = read.to_text().parse().unwrap();
        assert_eq!(table["future"].as_integer(), Some(7), "volume {volume}");
    }
}

#[test]
fn every_invalid_text_is_an_error() {
    // A float, a string, a non-boolean mute, a key given twice (TOML
    // forbids it), bad syntax.
    for text in INVALID {
        assert!(Settings::parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn a_syntax_error_names_its_line() {
    let error = Settings::parse("volume = 80\nmuted = = true\n").unwrap_err();
    assert!(error.to_string().contains("line 2"), "{error}");
}

// --- Writing and round trips ---

#[test]
fn settings_round_trip_through_text() {
    for volume in [0, 1, 35, MAX_VOLUME] {
        for muted in [false, true] {
            let original = settings(volume, muted);
            assert_eq!(parsed(&original.to_text()), original);
        }
    }
}

#[test]
fn the_written_text_holds_the_known_keys_as_toml() {
    let table: toml::Table = settings(35, true).to_text().parse().unwrap();
    assert_eq!(table["volume"].as_integer(), Some(35));
    assert_eq!(table["muted"].as_bool(), Some(true));
}

#[test]
fn unknown_keys_and_tables_survive_a_rewrite() {
    let text = "volume = 60\nfuture = \"kept\"\n\n[keyboard]\na = [\"X\", \"K\"]\n";
    let first = parsed(text);
    assert_eq!(first.volume, 60);
    let rewritten = parsed(&first.to_text());
    assert_eq!(rewritten, first);

    let table: toml::Table = first.to_text().parse().unwrap();
    assert_eq!(table["future"].as_str(), Some("kept"));
    let keys = table["keyboard"]["a"].as_array().unwrap();
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0].as_str(), Some("X"));
    assert_eq!(keys[1].as_str(), Some("K"));
}

#[test]
fn the_gain_follows_the_volume_and_mute() {
    for volume in [0, 1, 50, MAX_VOLUME] {
        for muted in [false, true] {
            assert_eq!(settings(volume, muted).gain(), gain(volume, muted));
        }
    }
}

// --- Loading ---

#[test]
fn a_missing_file_gives_the_defaults_silently_and_creates_nothing() {
    let dir = ScratchDirectory::create();
    let (loaded, notice) = load(dir.settings());
    assert_eq!(loaded, Settings::default());
    assert_eq!(notice, None);
    assert!(dir.entries().is_empty(), "{:?}", dir.entries());
}

#[test]
fn a_valid_file_loads_without_a_notice() {
    let dir = ScratchDirectory::create();
    fs::write(dir.settings(), "volume = 25\nmuted = true\n").unwrap();
    assert_eq!(load(dir.settings()), (settings(25, true), None));
}

#[test]
fn an_invalid_file_gives_the_defaults_and_a_notice_and_is_left_untouched() {
    for text in INVALID {
        let dir = ScratchDirectory::create();
        fs::write(dir.settings(), text).unwrap();
        let (loaded, notice) = load(dir.settings());
        assert_eq!(loaded, Settings::default(), "{text:?}");
        assert!(notice.is_some(), "{text:?}: no notice");
        assert_eq!(fs::read_to_string(dir.settings()).unwrap(), text);
        assert_eq!(dir.entries(), ["settings.toml"], "{text:?}");
    }
}

#[test]
fn an_out_of_range_volume_in_a_file_keeps_the_rest_with_a_notice_and_is_left_untouched() {
    let dir = ScratchDirectory::create();
    let text = "volume = 150\nmuted = true\n";
    fs::write(dir.settings(), text).unwrap();
    let (loaded, notice) = load(dir.settings());
    assert_eq!(loaded, settings(Settings::default().volume, true));
    assert!(notice.is_some());
    assert_eq!(fs::read_to_string(dir.settings()).unwrap(), text);
    assert_eq!(dir.entries(), ["settings.toml"]);
}

#[test]
fn a_file_that_is_not_utf8_gives_the_defaults_and_a_notice() {
    let dir = ScratchDirectory::create();
    let bytes = b"volume = 30\nmuted = \xFF\n";
    fs::write(dir.settings(), bytes).unwrap();
    let (loaded, notice) = load(dir.settings());
    assert_eq!(loaded, Settings::default());
    assert!(notice.is_some());
    assert_eq!(fs::read(dir.settings()).unwrap(), bytes);
}

#[test]
fn an_unreadable_file_gives_the_defaults_and_a_notice() {
    // A folder where the file should be: reading fails with an error other
    // than "not found".
    let dir = ScratchDirectory::create();
    fs::create_dir(dir.settings()).unwrap();
    let (loaded, notice) = load(dir.settings());
    assert_eq!(loaded, Settings::default());
    assert!(notice.is_some());
    assert!(dir.settings().is_dir());
}

// --- Saving ---

#[test]
fn saving_then_loading_gives_the_same_settings() {
    let dir = ScratchDirectory::create();
    let mut original = parsed("volume = 70\n[keyboard]\na = [\"X\"]\n");
    original.muted = true;
    save(dir.settings(), &original).unwrap();
    assert_eq!(load(dir.settings()), (original, None));
}

#[test]
fn saving_leaves_only_the_settings_file() {
    let dir = ScratchDirectory::create();
    save(dir.settings(), &settings(10, false)).unwrap();
    save(dir.settings(), &settings(20, true)).unwrap();
    assert_eq!(dir.entries(), ["settings.toml"]);
    assert_eq!(load(dir.settings()).0, settings(20, true));
}

#[test]
fn saving_replaces_an_invalid_file() {
    // Once the user changes a setting, the bad file is rewritten whole.
    let dir = ScratchDirectory::create();
    fs::write(dir.settings(), "volume = = 80").unwrap();
    save(dir.settings(), &settings(45, false)).unwrap();
    assert_eq!(load(dir.settings()), (settings(45, false), None));
}

#[test]
fn a_failed_save_leaves_the_old_file_intact() {
    // A folder in the temporary file's place makes the write fail before
    // the rename, so the old file must survive unchanged.
    let dir = ScratchDirectory::create();
    fs::write(dir.settings(), "volume = 33\n").unwrap();
    fs::create_dir(dir.temp()).unwrap();
    assert!(save(dir.settings(), &settings(90, true)).is_err());
    assert_eq!(fs::read_to_string(dir.settings()).unwrap(), "volume = 33\n");
}

#[test]
fn saving_into_a_missing_folder_fails_and_creates_nothing() {
    let dir = ScratchDirectory::create();
    let path = dir.0.join("missing").join("settings.toml");
    assert!(save(path, &Settings::default()).is_err());
    assert!(dir.entries().is_empty());
}

// --- Fullscreen (A9, persisted by the user's choice) ---

#[test]
fn fullscreen_is_read_and_round_trips() {
    let read = parsed("fullscreen = true");
    assert!(read.fullscreen);
    assert_eq!((read.volume, read.muted), (MAX_VOLUME, false));
    for fullscreen in [false, true] {
        let original = Settings {
            fullscreen,
            ..settings(35, true)
        };
        let table: toml::Table = original.to_text().parse().unwrap();
        assert_eq!(table["fullscreen"].as_bool(), Some(fullscreen));
        assert_eq!(parsed(&original.to_text()), original);
    }
}

#[test]
fn an_out_of_range_volume_keeps_fullscreen() {
    let (read, notice) = Settings::parse("volume = 150\nfullscreen = true").unwrap();
    assert!(read.fullscreen);
    assert!(notice.is_some());
}

// --- #111 A9: the settings hotkeys (amended 2026-12-09) ---
// `step_volume(up)` steps the volume (through `hotkeys::step_volume`),
// unmutes and names the new volume; `toggle_mute()` names the new state.

#[test]
fn a_volume_step_moves_the_volume_and_names_it() {
    let mut s = settings(47, false);
    let notice = s.step_volume(true);
    assert_eq!(s.volume, 50);
    assert!(notice.contains("50%"), "{notice}");
    let notice = s.step_volume(false);
    assert_eq!(s.volume, 45);
    assert!(notice.contains("45%"), "{notice}");
}

#[test]
fn a_volume_step_unmutes() {
    for up in [true, false] {
        let mut s = settings(40, true);
        s.step_volume(up);
        assert!(!s.muted, "up: {up}");
    }
    // Even at a limit, where the volume cannot move.
    let mut s = settings(MAX_VOLUME, true);
    s.step_volume(true);
    assert!(!s.muted);
    assert_eq!(s.volume, MAX_VOLUME);
    let mut s = settings(0, true);
    s.step_volume(false);
    assert!(!s.muted);
    assert_eq!(s.volume, 0);
}

#[test]
fn mute_toggles_and_keeps_the_volume() {
    let mut s = settings(40, false);
    let muted = s.toggle_mute();
    assert!(s.muted);
    assert_eq!(s.volume, 40);
    let unmuted = s.toggle_mute();
    assert!(!s.muted);
    assert_eq!(s.volume, 40);
    assert!(!muted.is_empty() && !unmuted.is_empty());
    assert_ne!(muted, unmuted);
}

#[test]
fn volume_zero_is_not_mute() {
    let mut s = settings(5, false);
    s.step_volume(false);
    assert_eq!(s.volume, 0);
    assert!(!s.muted);
}

#[test]
fn volume_and_mute_leave_fullscreen_alone() {
    let mut s = settings(50, false);
    s.fullscreen = true;
    s.step_volume(true);
    s.step_volume(false);
    s.toggle_mute();
    assert!(s.fullscreen);
}

#[test]
fn the_gain_follows_the_volume_step_and_mute() {
    let mut s = settings(50, false);
    let before = s.gain();
    s.step_volume(true);
    assert!(s.gain() > before);
    s.toggle_mute();
    assert_eq!(s.gain(), 0.0);
    s.toggle_mute();
    assert!(s.gain() > before);
}
