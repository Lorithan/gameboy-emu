//! #136 G5: notices stand apart from a game drawn in the same greens
//! (docs/tasks/GUI.md, "G5 amendment", decision 11). Written ahead of
//! implementation; wired in with `mod notices;` at the end of
//! `theme/tests.rs`.
//!
//! `info_colors(dark)` gives an Info notice's fill, text and outline, as
//! `error_colors` does for an Error: the window's fill and text, with an
//! outline in the DMG shade at the other end. Every notice's outline is at
//! least 3:1 against its fill, so one of the two contrasts with whatever the
//! game shows behind it. `gui/tests/notice_frame.rs` checks the frame.

use super::super::{DMG, error_colors, info_colors, visuals};
use super::{BOTH, assert_readable};

#[test]
fn info_notices_keep_the_windows_fill_and_text() {
    for dark in BOTH {
        let (fill, text, _) = info_colors(dark);
        let window = visuals(dark);
        assert_eq!(fill, window.window_fill, "dark {dark}");
        assert_eq!(text, window.text_color(), "dark {dark}");
    }
}

#[test]
fn an_info_outline_is_the_shade_at_the_other_end() {
    assert_eq!(info_colors(false).2, DMG[0], "light: the darkest");
    assert_eq!(info_colors(true).2, DMG[3], "dark: the lightest");
}

#[test]
fn every_notice_outline_stands_out_from_its_fill() {
    for dark in BOTH {
        let (fill, _, outline) = info_colors(dark);
        assert_readable(outline, fill, 3.0, &format!("dark {dark}: info outline"));
        let (fill, _, outline) = error_colors(dark);
        assert_readable(outline, fill, 3.0, &format!("dark {dark}: error outline"));
    }
}
