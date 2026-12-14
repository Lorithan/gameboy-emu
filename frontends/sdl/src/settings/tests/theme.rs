//! #133 G0: the `theme` key (docs/tasks/GUI.md, "G0 test contract").
//! Written ahead of implementation; wired in with `mod theme;` at the end of
//! `settings/tests.rs`.
//!
//! `theme = "system" | "light" | "dark"`, default "system" (G0 decision 10).
//! An unknown value gives "system" with a notice and keeps the rest, as an
//! out-of-range volume does. `Theme::is_dark` resolves "system" against SDL's
//! system theme, with unknown counting as light.

use sdl3::video::SystemTheme;

use super::{parsed, settings};
use crate::settings::{Settings, Theme};

#[test]
fn the_theme_defaults_to_system() {
    assert_eq!(Settings::default().theme, Theme::System);
    assert_eq!(parsed("volume = 40").theme, Theme::System);
}

#[test]
fn each_theme_is_read() {
    for (text, theme) in [
        ("theme = \"system\"", Theme::System),
        ("theme = \"light\"", Theme::Light),
        ("theme = \"dark\"", Theme::Dark),
    ] {
        assert_eq!(parsed(text).theme, theme, "{text}");
    }
}

#[test]
fn the_theme_round_trips_and_is_written_by_name() {
    for (theme, name) in [
        (Theme::System, "system"),
        (Theme::Light, "light"),
        (Theme::Dark, "dark"),
    ] {
        let settings = Settings {
            theme,
            ..settings(40, false)
        };
        let text = settings.to_text();
        assert!(text.contains(&format!("theme = \"{name}\"")), "{text}");
        assert_eq!(parsed(&text), settings);
    }
}

#[test]
fn an_unknown_theme_gives_system_with_a_notice_and_keeps_the_rest() {
    let (settings, notice) =
        Settings::parse("volume = 40\nmuted = true\nfullscreen = true\ntheme = \"purple\"")
            .unwrap();
    assert_eq!(settings.theme, Theme::System);
    assert_eq!(
        (settings.volume, settings.muted, settings.fullscreen),
        (40, true, true)
    );
    let notice = notice.expect("a notice");
    assert!(
        notice.contains("theme") && notice.contains("purple"),
        "{notice}"
    );
}

#[test]
fn the_theme_leaves_volume_mute_and_fullscreen_alone() {
    let settings = parsed("volume = 40\nmuted = true\nfullscreen = true\ntheme = \"dark\"");
    assert_eq!(
        (
            settings.volume,
            settings.muted,
            settings.fullscreen,
            settings.theme
        ),
        (40, true, true, Theme::Dark)
    );
}

#[test]
fn light_and_dark_ignore_the_system_theme() {
    // `SystemTheme` is not `Copy`: each call gets its own.
    let systems: [fn() -> SystemTheme; 3] = [
        || SystemTheme::Light,
        || SystemTheme::Dark,
        || SystemTheme::Unknown,
    ];
    for system in systems {
        assert!(!Theme::Light.is_dark(system()));
        assert!(Theme::Dark.is_dark(system()));
    }
}

#[test]
fn system_follows_the_system_theme_and_unknown_is_light() {
    assert!(!Theme::System.is_dark(SystemTheme::Light));
    assert!(Theme::System.is_dark(SystemTheme::Dark));
    assert!(!Theme::System.is_dark(SystemTheme::Unknown));
}
