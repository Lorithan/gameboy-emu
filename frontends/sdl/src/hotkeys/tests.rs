//! #111 A9: the app hotkeys (docs/tasks/AUDIO.md, "A9 test contract",
//! amended 2026-12-09). Written ahead of implementation.
//!
//! `hotkey(scancode, keymod, repeat)` names the app-level action a key press
//! is, if any. `step_volume(volume, up)` moves to the next multiple of 5 in
//! that direction, within 0 to `MAX_VOLUME`. What the settings hotkeys do to
//! `Settings` is tested in `settings::tests`.

use sdl3::keyboard::{Mod, Scancode};

use super::{Hotkey, hotkey, step_volume};
use crate::audio::MAX_VOLUME;

const CTRL: [Mod; 3] = [
    Mod::LCTRLMOD,
    Mod::RCTRLMOD,
    Mod::LCTRLMOD.union(Mod::LSHIFTMOD),
];

// --- Which key is which hotkey ---

#[test]
fn ctrl_equals_and_keypad_plus_raise_the_volume_and_repeat() {
    for keymod in CTRL {
        for repeat in [false, true] {
            assert_eq!(
                hotkey(Scancode::Equals, keymod, repeat),
                Some(Hotkey::VolumeUp),
                "{keymod:?}"
            );
        }
    }
    for keymod in [Mod::NOMOD, Mod::LCTRLMOD] {
        for repeat in [false, true] {
            assert_eq!(
                hotkey(Scancode::KpPlus, keymod, repeat),
                Some(Hotkey::VolumeUp)
            );
        }
    }
}

#[test]
fn ctrl_minus_and_keypad_minus_lower_the_volume_and_repeat() {
    for keymod in CTRL {
        for repeat in [false, true] {
            assert_eq!(
                hotkey(Scancode::Minus, keymod, repeat),
                Some(Hotkey::VolumeDown),
                "{keymod:?}"
            );
        }
    }
    for keymod in [Mod::NOMOD, Mod::LCTRLMOD] {
        for repeat in [false, true] {
            assert_eq!(
                hotkey(Scancode::KpMinus, keymod, repeat),
                Some(Hotkey::VolumeDown)
            );
        }
    }
}

#[test]
fn ctrl_m_toggles_mute_once_per_press() {
    for keymod in [Mod::LCTRLMOD, Mod::RCTRLMOD] {
        assert_eq!(hotkey(Scancode::M, keymod, false), Some(Hotkey::ToggleMute));
        assert_eq!(hotkey(Scancode::M, keymod, true), None, "a held key");
    }
}

#[test]
fn f11_toggles_fullscreen_once_per_press() {
    assert_eq!(
        hotkey(Scancode::F11, Mod::NOMOD, false),
        Some(Hotkey::ToggleFullscreen)
    );
    assert_eq!(hotkey(Scancode::F11, Mod::NOMOD, true), None, "a held key");
}

#[test]
fn ctrl_p_pauses_and_ctrl_o_opens_a_rom_once_per_press() {
    for keymod in CTRL {
        assert_eq!(
            hotkey(Scancode::P, keymod, false),
            Some(Hotkey::TogglePause),
            "{keymod:?}"
        );
        assert_eq!(
            hotkey(Scancode::O, keymod, false),
            Some(Hotkey::OpenRom),
            "{keymod:?}"
        );
        assert_eq!(hotkey(Scancode::P, keymod, true), None, "a held key");
        assert_eq!(hotkey(Scancode::O, keymod, true), None, "a held key");
    }
}

#[test]
fn the_plain_keys_are_left_to_the_game() {
    // Without Ctrl these are ordinary keys A10 may bind to buttons (plain O
    // stays the picker's own key).
    for scancode in [
        Scancode::Equals,
        Scancode::Minus,
        Scancode::M,
        Scancode::P,
        Scancode::O,
    ] {
        for keymod in [Mod::NOMOD, Mod::LSHIFTMOD, Mod::LALTMOD] {
            assert_eq!(hotkey(scancode, keymod, false), None, "{scancode:?}");
        }
    }
}

#[test]
fn other_keys_are_not_these_hotkeys() {
    // Game keys stay game keys with or without Ctrl.
    for scancode in [
        Scancode::X,
        Scancode::Return,
        Scancode::Up,
        Scancode::F10,
        Scancode::F12,
    ] {
        for keymod in [Mod::NOMOD, Mod::LCTRLMOD] {
            assert_eq!(hotkey(scancode, keymod, false), None, "{scancode:?}");
        }
    }
}

// --- Volume steps ---

#[test]
fn a_step_goes_to_the_next_multiple_of_five() {
    for (volume, up, down) in [
        (0, 5, 0),
        (3, 5, 0),
        (5, 10, 0),
        (47, 50, 45),
        (50, 55, 45),
        (98, 100, 95),
        (100, 100, 95),
    ] {
        assert_eq!(step_volume(volume, true), up, "{volume} up");
        assert_eq!(step_volume(volume, false), down, "{volume} down");
    }
}

#[test]
fn every_step_lands_on_a_multiple_of_five_within_range() {
    for volume in 0..=MAX_VOLUME {
        let up = step_volume(volume, true);
        let down = step_volume(volume, false);
        assert!(
            up.is_multiple_of(5) && down.is_multiple_of(5),
            "{volume}: {up}, {down}"
        );
        assert!(up <= MAX_VOLUME, "{volume}: {up}");
        assert!(up > volume || volume == MAX_VOLUME, "{volume} up: {up}");
        assert!(down < volume || volume == 0, "{volume} down: {down}");
        assert!(up - volume <= 5 && volume - down <= 5, "{volume}");
    }
}

#[test]
fn twenty_steps_cross_the_whole_range() {
    let mut volume = 0;
    for _ in 0..20 {
        volume = step_volume(volume, true);
    }
    assert_eq!(volume, MAX_VOLUME);
    for _ in 0..20 {
        volume = step_volume(volume, false);
    }
    assert_eq!(volume, 0);
}
