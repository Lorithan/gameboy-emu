//! #136 G5: the notice frame (docs/tasks/GUI.md, "G5 amendment", decision
//! 11). Written ahead of implementation; wired in with `mod notice_frame;`
//! at the end of `gui/tests.rs`.
//!
//! `notice_style(kind, visuals)` gives a notice's frame and text colour. The
//! frame takes its fill and outline from `theme::info_colors` or
//! `theme::error_colors`, an outline at least 2.5 points wide, and the
//! theme's popup shadow, as the menu box has. How it looks over a game is
//! checked by hand.

use super::super::notice_style;
use crate::{
    NoticeKind,
    theme::{error_colors, info_colors, visuals},
};

#[test]
fn a_notice_frame_takes_its_colours_from_the_theme() {
    for dark in [false, true] {
        let visuals = visuals(dark);
        for (kind, (fill, text, outline)) in [
            (NoticeKind::Info, info_colors(dark)),
            (NoticeKind::Error, error_colors(dark)),
        ] {
            let (frame, text_colour) = notice_style(kind, &visuals);
            assert_eq!(frame.fill, fill, "dark {dark}, {kind:?}");
            assert_eq!(frame.stroke.color, outline, "dark {dark}, {kind:?}");
            assert_eq!(text_colour, text, "dark {dark}, {kind:?}");
        }
    }
}

#[test]
fn a_notice_has_a_thick_outline_and_the_popup_shadow() {
    for dark in [false, true] {
        let visuals = visuals(dark);
        for kind in [NoticeKind::Info, NoticeKind::Error] {
            let (frame, _) = notice_style(kind, &visuals);
            assert!(
                frame.stroke.width >= 2.5,
                "dark {dark}, {kind:?}: {}",
                frame.stroke.width
            );
            assert_eq!(frame.shadow, visuals.popup_shadow, "dark {dark}, {kind:?}");
            assert_ne!(frame.shadow, egui::Shadow::NONE, "dark {dark}: no shadow");
        }
    }
}
