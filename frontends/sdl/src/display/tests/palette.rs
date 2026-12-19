//! #136 G5: the game palette (docs/tasks/GUI.md, "G5 decisions" 2-4).
//! Written ahead of implementation; wired in with `mod palette;` at the end
//! of `display/tests.rs`.
//!
//! `shade_rgba(palette, shade)` gives a shade's colour in a palette, always
//! opaque. Grey keeps 0.1.0's colours; green is the original Game Boy's four
//! greens, lightest first: #9BBC0F, #8BAC0F, #306230, #0F380F.
//! `write_rgba32(frame, palette, out)` writes a frame through a palette.

use gameboy_emu::video::{Frame, Shade};

use super::super::{RGBA_LEN, shade_rgba, write_rgba32};
use super::rendered_system;
use crate::settings::Palette;

const SHADES: [Shade; 4] = [
    Shade::White,
    Shade::LightGray,
    Shade::DarkGray,
    Shade::Black,
];

#[test]
fn the_green_palette_is_the_dmg_greens_lightest_first() {
    assert_eq!(
        SHADES.map(|shade| shade_rgba(Palette::Green, shade)),
        [
            [0x9B, 0xBC, 0x0F, 0xFF],
            [0x8B, 0xAC, 0x0F, 0xFF],
            [0x30, 0x62, 0x30, 0xFF],
            [0x0F, 0x38, 0x0F, 0xFF],
        ]
    );
}

#[test]
fn the_grey_palette_keeps_its_colours() {
    assert_eq!(
        SHADES.map(|shade| shade_rgba(Palette::Grey, shade)),
        [
            [0xFF, 0xFF, 0xFF, 0xFF],
            [0xAA, 0xAA, 0xAA, 0xFF],
            [0x55, 0x55, 0x55, 0xFF],
            [0x00, 0x00, 0x00, 0xFF],
        ]
    );
}

#[test]
fn a_frame_is_written_through_either_palette() {
    let system = rendered_system();
    let frame = system.frame();
    for palette in [Palette::Grey, Palette::Green] {
        let mut out = [0x12; RGBA_LEN];
        write_rgba32(frame, palette, &mut out);
        for y in 0..Frame::HEIGHT {
            for x in 0..Frame::WIDTH {
                let i = (y * Frame::WIDTH + x) * 4;
                assert_eq!(
                    out[i..i + 4],
                    shade_rgba(palette, frame.pixel(x, y)),
                    "{palette:?}, x {x}, y {y}"
                );
            }
        }
    }
}

#[test]
fn writing_through_another_palette_replaces_every_pixel() {
    let system = rendered_system();
    let frame = system.frame();
    let mut grey = [0; RGBA_LEN];
    write_rgba32(frame, Palette::Grey, &mut grey);
    let mut out = grey;
    write_rgba32(frame, Palette::Green, &mut out);
    for (i, (before, after)) in grey
        .as_chunks::<4>()
        .0
        .iter()
        .zip(out.as_chunks::<4>().0)
        .enumerate()
    {
        assert_ne!(before, after, "pixel {i} kept its grey");
    }
}
