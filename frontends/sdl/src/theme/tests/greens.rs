//! #136 G5: the GUI and the game share one set of greens (docs/tasks/GUI.md,
//! "G5 decisions" 4). Written ahead of implementation; wired in with
//! `mod greens;` at the end of `theme/tests.rs`.
//!
//! `DMG` holds the greens darkest first; the game's green palette gives them
//! lightest first, from White to Black.

use egui::Color32;
use gameboy_emu::video::Shade;

use super::super::DMG;
use crate::{display::shade_rgba, settings::Palette};

#[test]
fn the_theme_uses_the_game_palettes_greens() {
    for (index, shade) in [
        Shade::Black,
        Shade::DarkGray,
        Shade::LightGray,
        Shade::White,
    ]
    .into_iter()
    .enumerate()
    {
        let [r, g, b, _] = shade_rgba(Palette::Green, shade);
        assert_eq!(DMG[index], Color32::from_rgb(r, g, b), "{shade:?}");
    }
}
