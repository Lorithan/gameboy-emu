//! #136 G5: the `palette` key (docs/tasks/GUI.md, "G5 decisions" 2 and 5).
//! Written ahead of implementation; wired in with `mod palette;` at the end
//! of `settings/tests.rs`.
//!
//! `palette = "grey" | "green"`, default "grey"; "gray" is read as grey and
//! written back as "grey". An unknown value gives grey with a notice naming
//! it and keeps the rest, as the theme key does. `Settings::apply` takes a
//! `SettingChange::Palette`.

use super::{parsed, settings};
use crate::settings::{Palette, SettingChange, Settings, Theme};

#[test]
fn the_palette_defaults_to_grey() {
    assert_eq!(Palette::default(), Palette::Grey);
    assert_eq!(Settings::default().palette, Palette::Grey);
    assert_eq!(parsed("volume = 40").palette, Palette::Grey);
}

#[test]
fn each_palette_is_read() {
    for (text, palette) in [
        ("palette = \"grey\"", Palette::Grey),
        ("palette = \"green\"", Palette::Green),
        ("palette = \"gray\"", Palette::Grey),
    ] {
        assert_eq!(parsed(text).palette, palette, "{text}");
    }
}

#[test]
fn the_palette_round_trips_and_is_written_by_name() {
    for (palette, name) in [(Palette::Grey, "grey"), (Palette::Green, "green")] {
        let settings = Settings {
            palette,
            ..settings(40, false)
        };
        let text = settings.to_text();
        assert!(text.contains(&format!("palette = \"{name}\"")), "{text}");
        assert_eq!(parsed(&text), settings);
    }
}

#[test]
fn gray_is_written_back_as_grey() {
    let text = parsed("palette = \"gray\"").to_text();
    assert!(text.contains("palette = \"grey\""), "{text}");
    assert!(!text.contains("gray"), "{text}");
}

#[test]
fn an_unknown_palette_gives_grey_with_a_notice_and_keeps_the_rest() {
    let (settings, notice) = Settings::parse(
        "volume = 40\nmuted = true\nfullscreen = true\ntheme = \"dark\"\npalette = \"blue\"",
    )
    .unwrap();
    assert_eq!(settings.palette, Palette::Grey);
    assert_eq!(
        (
            settings.volume,
            settings.muted,
            settings.fullscreen,
            settings.theme
        ),
        (40, true, true, Theme::Dark)
    );
    let notice = notice.expect("a notice");
    assert!(
        notice.contains("palette") && notice.contains("blue"),
        "{notice}"
    );
}

#[test]
fn an_unknown_palette_and_theme_are_both_named() {
    let (settings, notice) = Settings::parse("theme = \"purple\"\npalette = \"blue\"").unwrap();
    assert_eq!(
        (settings.theme, settings.palette),
        (Theme::System, Palette::Grey)
    );
    let notice = notice.expect("a notice");
    for word in ["theme", "purple", "palette", "blue"] {
        assert!(notice.contains(word), "{word}: {notice}");
    }
}

#[test]
fn a_palette_change_sets_only_the_palette() {
    let mut settings = Settings {
        theme: Theme::Dark,
        fullscreen: true,
        ..self::settings(40, true)
    };
    let before = settings.clone();
    settings.apply(SettingChange::Palette(Palette::Green));
    assert_eq!(
        settings,
        Settings {
            palette: Palette::Green,
            ..before
        }
    );
}
