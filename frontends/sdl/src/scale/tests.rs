//! #137 G6: window scales (docs/tasks/GUI.md, "G6 decisions" 3-6 and 9).
//! Written ahead of implementation; wired in with `#[cfg(test)] mod tests;`
//! at the end of `scale.rs`.
//!
//! A scale n is a drawable area of exactly 160n x 144n pixels. SDL's usable
//! bounds and borders are in window units, which are pixels divided by the
//! pixel density; on Windows the density is 1 at any display scale (the
//! display-scale trial). The borders are SDL's order: top, left, bottom,
//! right. Scales run from 2 to 10.

use super::{current_scale, largest_scale, window_size};

/// The trial's machine: 2560x1440, the taskbar left out of the usable bounds.
const AT_100: ((u32, u32), (u16, u16, u16, u16)) = ((2560, 1392), (31, 8, 8, 8));
const AT_150: ((u32, u32), (u16, u16, u16, u16)) = ((2560, 1368), (45, 11, 11, 11));

#[test]
fn the_trial_machine_fits_nine_at_either_display_scale() {
    for (usable, borders) in [AT_100, AT_150] {
        assert_eq!(largest_scale(usable, borders, 1.0), 9, "{usable:?}");
    }
}

#[test]
fn the_borders_count_against_the_room() {
    let borders = (31, 8, 8, 8);
    // Height: 144 * 9 + 31 + 8 = 1335.
    assert_eq!(largest_scale((4000, 1335), borders, 1.0), 9);
    assert_eq!(largest_scale((4000, 1334), borders, 1.0), 8);
    // Width: 160 * 6 + 8 + 8 = 976.
    assert_eq!(largest_scale((976, 4000), borders, 1.0), 6);
    assert_eq!(largest_scale((975, 4000), borders, 1.0), 5);
    // No borders: the whole room.
    assert_eq!(largest_scale((640, 576), (0, 0, 0, 0), 1.0), 4);
}

#[test]
fn the_largest_is_ten() {
    assert_eq!(largest_scale((7680, 4320), (31, 8, 8, 8), 1.0), 10);
    assert_eq!(largest_scale((u32::MAX, u32::MAX), (0, 0, 0, 0), 1.0), 10);
}

#[test]
fn a_display_too_small_for_two_still_gives_two() {
    for usable in [(480, 400), (320, 288), (100, 100), (0, 0)] {
        assert_eq!(largest_scale(usable, (31, 8, 8, 8), 1.0), 2, "{usable:?}");
    }
}

#[test]
fn the_pixel_density_counts() {
    // 661 units of height hold 4 at density 1 (576 pixels), 9 at density 2
    // (1296 pixels in 648 units).
    let usable = (1280, 700);
    let borders = (31, 8, 8, 8);
    assert_eq!(largest_scale(usable, borders, 1.0), 4);
    assert_eq!(largest_scale(usable, borders, 2.0), 9);
}

#[test]
fn a_scale_asks_for_its_size_in_window_units() {
    for (scale, density, size) in [
        (2, 1.0, (320, 288)),
        (4, 1.0, (640, 576)),
        (9, 1.0, (1440, 1296)),
        (10, 1.0, (1600, 1440)),
        (4, 2.0, (320, 288)),
        (3, 2.0, (240, 216)),
        (3, 1.5, (320, 288)),
    ] {
        assert_eq!(window_size(scale, density), size, "{scale} at {density}");
    }
}

#[test]
fn a_window_at_a_whole_scale_is_at_that_scale() {
    for scale in 2..=10u8 {
        let pixels = (160 * u32::from(scale), 144 * u32::from(scale));
        assert_eq!(current_scale(pixels, false, 4), Some(scale), "{pixels:?}");
    }
}

#[test]
fn a_window_between_scales_is_at_none() {
    for pixels in [
        (641, 576),
        (640, 577),
        (640, 720),
        (800, 576),
        (160, 144),
        (1760, 1584),
        (0, 0),
        (2560, 1440),
    ] {
        assert_eq!(current_scale(pixels, false, 4), None, "{pixels:?}");
    }
}

#[test]
fn while_fullscreen_the_saved_scale_is_current() {
    for saved in [2, 4, 9] {
        assert_eq!(current_scale((2560, 1440), true, saved), Some(saved));
        assert_eq!(current_scale((640, 576), true, saved), Some(saved));
    }
}
