//! #123 G2a: changes from the settings page (docs/tasks/GUI.md, "G2a
//! decisions" 4 and 9). Written ahead of implementation.
//!
//! `Settings::apply(SettingChange)` is the one path for a change: the
//! settings page returns a `SettingChange`, and `Application` applies it
//! (after the window call, for fullscreen). A volume is clamped to
//! `MAX_VOLUME`, rounded to the nearest step of 5, and unmutes, as a volume
//! hotkey does. Every change touches only its own setting.

use super::super::{SettingChange, Settings, Theme};
use super::settings;
use crate::audio::MAX_VOLUME;

#[test]
fn a_volume_change_sets_the_volume_and_unmutes() {
    for muted in [false, true] {
        let mut s = settings(50, muted);
        s.apply(SettingChange::Volume(35));
        assert_eq!((s.volume, s.muted), (35, false), "muted before: {muted}");
    }
}

#[test]
fn a_volume_above_the_maximum_is_clamped() {
    for volume in [MAX_VOLUME + 1, 101, 200, u8::MAX] {
        let mut s = settings(50, false);
        s.apply(SettingChange::Volume(volume));
        assert_eq!(s.volume, MAX_VOLUME, "{volume}");
    }
}

#[test]
fn a_volume_change_rounds_to_the_nearest_step_of_five() {
    for (asked, set) in [
        (0, 0),
        (2, 0),
        (3, 5),
        (52, 50),
        (53, 55),
        (55, 55),
        (97, 95),
        (98, 100),
        (100, 100),
    ] {
        let mut s = settings(50, false);
        s.apply(SettingChange::Volume(asked));
        assert_eq!(s.volume, set, "asked for {asked}");
    }
}

#[test]
fn a_mute_change_sets_mute_and_keeps_the_volume() {
    for muted in [false, true] {
        let mut s = settings(40, !muted);
        s.apply(SettingChange::Muted(muted));
        assert_eq!((s.volume, s.muted), (40, muted));
    }
}

#[test]
fn each_change_touches_only_its_own_setting() {
    let before = Settings {
        volume: 40,
        muted: true,
        fullscreen: true,
        theme: Theme::Light,
        ..Settings::default()
    };
    let cases: [(SettingChange, Settings); 6] = [
        (
            SettingChange::Volume(60),
            Settings {
                volume: 60,
                muted: false,
                ..before.clone()
            },
        ),
        (
            SettingChange::Muted(false),
            Settings {
                muted: false,
                ..before.clone()
            },
        ),
        (
            SettingChange::Fullscreen(false),
            Settings {
                fullscreen: false,
                ..before.clone()
            },
        ),
        (
            SettingChange::Theme(Theme::Dark),
            Settings {
                theme: Theme::Dark,
                ..before.clone()
            },
        ),
        (
            SettingChange::Theme(Theme::System),
            Settings {
                theme: Theme::System,
                ..before.clone()
            },
        ),
        (SettingChange::Theme(Theme::Light), before.clone()),
    ];
    for (change, after) in cases {
        let mut s = before.clone();
        s.apply(change);
        assert_eq!(s, after, "{change:?}");
    }
}

#[test]
fn a_volume_change_from_the_menu_matches_the_hotkey() {
    for (volume, muted, up) in [
        (50, false, true),
        (50, true, true),
        (50, false, false),
        (37, false, true),
        (37, true, false),
        (0, false, false),
        (MAX_VOLUME, false, true),
    ] {
        let mut by_hotkey = settings(volume, muted);
        by_hotkey.step_volume(up);
        let mut by_menu = settings(volume, muted);
        by_menu.apply(SettingChange::Volume(by_hotkey.volume));
        assert_eq!(by_menu, by_hotkey, "from {volume}, muted {muted}, up {up}");
    }
}

#[test]
fn a_mute_change_from_the_menu_matches_the_hotkey() {
    for muted in [false, true] {
        let mut by_hotkey = settings(40, muted);
        by_hotkey.toggle_mute();
        let mut by_menu = settings(40, muted);
        by_menu.apply(SettingChange::Muted(!muted));
        assert_eq!(by_menu, by_hotkey, "muted before: {muted}");
    }
}
