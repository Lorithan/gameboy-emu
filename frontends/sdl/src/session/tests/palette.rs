//! #136 G5: the session writes its frame through the palette it is given
//! (docs/tasks/GUI.md, "G5 decisions" 6). Written ahead of implementation;
//! wired in with `mod palette;` in `session/tests.rs`.
//!
//! `take_frame(palette, out)` writes the current frame when a new one has
//! completed or when the palette differs from the one it last wrote, and
//! says whether it wrote. The menu pauses the game, so a palette changed
//! there must show without a new frame. A new session's first call always
//! writes; its frame is blank, every pixel the lightest shade.

use super::super::Session;
use super::clock::{ScratchDirectory, clock_cartridge};
use crate::{display::RGBA_LEN, settings::Palette};

const GREY_WHITE: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
const GREEN_WHITE: [u8; 4] = [0x9B, 0xBC, 0x0F, 0xFF];

fn every_pixel_is(out: &[u8; RGBA_LEN], colour: [u8; 4]) -> bool {
    out.as_chunks::<4>().0.iter().all(|&pixel| pixel == colour)
}

fn session(dir: &ScratchDirectory) -> Session {
    Session::new(clock_cartridge(), &dir.rom(), None)
}

#[test]
fn the_first_frame_is_written_in_the_palette_given() {
    for (palette, colour) in [(Palette::Grey, GREY_WHITE), (Palette::Green, GREEN_WHITE)] {
        let dir = ScratchDirectory::create();
        let mut session = session(&dir);
        let mut out = [0x12; RGBA_LEN];
        assert!(session.take_frame(palette, &mut out), "{palette:?}");
        assert!(every_pixel_is(&out, colour), "{palette:?}");
    }
}

#[test]
fn the_same_frame_in_the_same_palette_is_not_written_again() {
    let dir = ScratchDirectory::create();
    let mut session = session(&dir);
    let mut out = [0x12; RGBA_LEN];
    assert!(session.take_frame(Palette::Green, &mut out));
    out = [0x34; RGBA_LEN];
    assert!(!session.take_frame(Palette::Green, &mut out));
    assert!(every_pixel_is(&out, [0x34; 4]), "the buffer was touched");
}

#[test]
fn a_new_palette_rewrites_the_same_frame() {
    let dir = ScratchDirectory::create();
    let mut session = session(&dir);
    session.pause();
    let mut out = [0x12; RGBA_LEN];
    assert!(session.take_frame(Palette::Grey, &mut out));
    session.update(None).unwrap();

    assert!(session.take_frame(Palette::Green, &mut out), "to green");
    assert!(every_pixel_is(&out, GREEN_WHITE));
    assert!(!session.take_frame(Palette::Green, &mut out), "green again");

    assert!(session.take_frame(Palette::Grey, &mut out), "back to grey");
    assert!(every_pixel_is(&out, GREY_WHITE));
}
