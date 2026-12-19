//! #133 G0: the theme (docs/tasks/GUI.md, "G0 test contract"). Written ahead
//! of implementation.
//!
//! `DMG` holds the four shades, darkest first. `visuals(dark)` gives egui's
//! colours for the light or dark mode (decision 10). Every fill and text
//! colour the tests read is one of the four shades, and every text colour
//! meets a WCAG 2 contrast floor against the fills it is drawn on: 4.5:1 for
//! panel text and resting buttons, 3:1 (large text) for hovered and pressed
//! buttons. Sizes and strokes are tuned by hand.

use egui::{Color32, Visuals, style::WidgetVisuals};

use super::{DMG, error_colors, visuals};

const BOTH: [bool; 2] = [false, true];

fn channel(c: u8) -> f64 {
    let c = f64::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(color: Color32) -> f64 {
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

fn contrast(a: Color32, b: Color32) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The colour a widget's text is drawn in: the override if one is set.
fn text_of(v: &Visuals, w: &WidgetVisuals) -> Color32 {
    v.override_text_color.unwrap_or(w.fg_stroke.color)
}

fn assert_readable(text: Color32, fill: Color32, floor: f64, what: &str) {
    let ratio = contrast(text, fill);
    assert!(
        ratio >= floor,
        "{what}: {text:?} on {fill:?} is {ratio:.2}:1, below {floor}:1"
    );
}

#[test]
fn the_palette_is_the_four_dmg_shades_darkest_first() {
    assert_eq!(
        DMG,
        [
            Color32::from_rgb(0x0F, 0x38, 0x0F),
            Color32::from_rgb(0x30, 0x62, 0x30),
            Color32::from_rgb(0x8B, 0xAC, 0x0F),
            Color32::from_rgb(0x9B, 0xBC, 0x0F),
        ]
    );
}

#[test]
fn each_mode_says_which_it_is() {
    assert!(!visuals(false).dark_mode);
    assert!(visuals(true).dark_mode);
}

#[test]
fn the_modes_have_different_panels() {
    assert_ne!(visuals(false).panel_fill, visuals(true).panel_fill);
}

#[test]
fn light_panels_are_light_and_dark_panels_are_dark() {
    let light = luminance(visuals(false).panel_fill);
    let dark = luminance(visuals(true).panel_fill);
    assert!(light > dark, "light {light:.3}, dark {dark:.3}");
}

#[test]
fn fills_and_text_use_only_dmg_shades() {
    for dark in BOTH {
        let v = visuals(dark);
        let mut used = vec![
            ("panel", v.panel_fill),
            ("window", v.window_fill),
            ("text", v.text_color()),
        ];
        for (name, w) in [
            ("noninteractive", &v.widgets.noninteractive),
            ("inactive", &v.widgets.inactive),
            ("hovered", &v.widgets.hovered),
            ("active", &v.widgets.active),
        ] {
            used.push((name, w.bg_fill));
            used.push((name, w.weak_bg_fill));
            used.push((name, text_of(&v, w)));
        }
        for (name, color) in used {
            assert!(DMG.contains(&color), "dark {dark}, {name}: {color:?}");
        }
    }
}

#[test]
fn text_on_panels_and_windows_is_readable() {
    for dark in BOTH {
        let v = visuals(dark);
        assert_readable(
            v.text_color(),
            v.panel_fill,
            4.5,
            &format!("dark {dark}, panel"),
        );
        assert_readable(
            v.text_color(),
            v.window_fill,
            4.5,
            &format!("dark {dark}, window"),
        );
    }
}

#[test]
fn resting_buttons_are_readable() {
    for dark in BOTH {
        let v = visuals(dark);
        let w = &v.widgets.inactive;
        for fill in [w.bg_fill, w.weak_bg_fill] {
            assert_readable(text_of(&v, w), fill, 4.5, &format!("dark {dark}, inactive"));
        }
    }
}

#[test]
fn hovered_and_pressed_buttons_meet_the_large_text_floor() {
    for dark in BOTH {
        let v = visuals(dark);
        for (name, w) in [
            ("hovered", &v.widgets.hovered),
            ("active", &v.widgets.active),
        ] {
            for fill in [w.bg_fill, w.weak_bg_fill] {
                assert_readable(text_of(&v, w), fill, 3.0, &format!("dark {dark}, {name}"));
            }
        }
    }
}

#[test]
fn a_hovered_button_looks_different_from_a_resting_one() {
    for dark in BOTH {
        let v = visuals(dark);
        assert_ne!(
            v.widgets.inactive.weak_bg_fill, v.widgets.hovered.weak_bg_fill,
            "dark {dark}"
        );
    }
}

/// A focused widget is outlined in a thick ring that stands out from the
/// window (the 3:1 floor for non-text contrast) in both modes. The ring is
/// drawn on a widget's edge, against the window, so it shows on every widget,
/// including a selected button, whose fill is the selection's.
#[test]
fn the_focus_ring_is_thick_and_stands_out_from_the_window() {
    for dark in BOTH {
        let v = visuals(dark);
        let ring = v.widgets.active.bg_stroke;
        assert!(ring.width >= 2.5, "dark {dark}: {} wide", ring.width);
        assert_readable(
            ring.color,
            v.window_fill,
            3.0,
            &format!("dark {dark}, ring"),
        );
    }
}

/// Error notices are red, but red alone fails red-green colour blindness, so
/// in each mode the fill must also stand apart from an Info box's fill in
/// lightness (the 3:1 floor for non-text contrast), and its text must be
/// readable.
#[test]
fn error_notices_are_readable_and_stand_apart_from_info_notices() {
    for dark in BOTH {
        let (fill, text, _) = error_colors(dark);
        assert_readable(text, fill, 4.5, &format!("dark {dark}: error notice"));
        let info = visuals(dark).window_fill;
        assert_readable(
            fill,
            info,
            3.0,
            &format!("dark {dark}: error fill vs info fill"),
        );
    }
}

mod greens;

mod notices;
