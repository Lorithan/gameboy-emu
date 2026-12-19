//! #137 G6: the `scale` key (docs/tasks/GUI.md, "G6 decisions" 2 and 5).
//! Written ahead of implementation; wired in with `mod scale;` at the end of
//! `settings/tests.rs`.
//!
//! `scale = 2` to `10`, a whole number, default 4. Anything else gives 4
//! with a notice naming the key and the value, and keeps the rest.
//! `Settings::apply` takes a `SettingChange::Scale`. A saved scale too large
//! for the display is kept as it is: fitting it is the window's job.

use super::{parsed, settings};
use crate::settings::{Palette, SettingChange, Settings, Theme};

#[test]
fn the_scale_defaults_to_four() {
    assert_eq!(Settings::default().scale, 4);
    assert_eq!(parsed("volume = 40").scale, 4);
    assert_eq!(parsed("").scale, 4);
}

#[test]
fn every_scale_from_two_to_ten_is_read() {
    for scale in 2..=10u8 {
        let text = format!("scale = {scale}");
        assert_eq!(parsed(&text).scale, scale, "{text}");
    }
}

#[test]
fn the_scale_round_trips_as_a_number() {
    for scale in [2, 4, 7, 10] {
        let settings = Settings {
            scale,
            ..settings(40, false)
        };
        let text = settings.to_text();
        assert!(text.contains(&format!("scale = {scale}\n")), "{text}");
        assert_eq!(parsed(&text), settings);
    }
}

#[test]
fn an_invalid_scale_gives_four_with_a_notice_naming_it_and_keeps_the_rest() {
    for (value, named) in [
        ("1", "1"),
        ("11", "11"),
        ("0", "0"),
        ("-3", "-3"),
        ("300", "300"),
        ("4.5", "4.5"),
        ("\"big\"", "big"),
        ("\"7\"", "7"),
        ("true", "true"),
    ] {
        let text = format!(
            "volume = 40\nmuted = true\nfullscreen = true\ntheme = \"dark\"\npalette = \"green\"\nscale = {value}"
        );
        let (settings, notice) = Settings::parse(&text).unwrap();
        assert_eq!(settings.scale, 4, "{value}");
        assert_eq!(
            (
                settings.volume,
                settings.muted,
                settings.fullscreen,
                settings.theme,
                settings.palette
            ),
            (40, true, true, Theme::Dark, Palette::Green),
            "{value}"
        );
        let notice = notice.unwrap_or_else(|| panic!("a notice for {value}"));
        assert!(
            notice.contains("scale") && notice.contains(named),
            "{value}: {notice}"
        );
    }
}

#[test]
fn an_invalid_scale_and_palette_are_both_named() {
    let (settings, notice) = Settings::parse("palette = \"blue\"\nscale = 12").unwrap();
    assert_eq!((settings.palette, settings.scale), (Palette::Grey, 4));
    let notice = notice.expect("a notice");
    for word in ["palette", "blue", "scale", "12"] {
        assert!(notice.contains(word), "{word}: {notice}");
    }
}

#[test]
fn a_scale_change_sets_only_the_scale() {
    let mut settings = Settings {
        theme: Theme::Dark,
        palette: Palette::Green,
        fullscreen: true,
        ..self::settings(40, true)
    };
    let before = settings.clone();
    settings.apply(SettingChange::Scale(9));
    assert_eq!(settings, Settings { scale: 9, ..before });
}
