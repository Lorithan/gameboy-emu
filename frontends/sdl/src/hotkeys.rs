use sdl3::keyboard::{Mod, Scancode};

use crate::audio::MAX_VOLUME;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hotkey {
    VolumeUp,
    VolumeDown,
    ToggleMute,
    ToggleFullscreen,
    TogglePause,
    OpenRom,
}

pub fn hotkey(scancode: Scancode, keymod: Mod, repeat: bool) -> Option<Hotkey> {
    match (scancode, repeat) {
        (Scancode::Equals, _) if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
            Some(Hotkey::VolumeUp)
        }
        (Scancode::KpPlus, _) => Some(Hotkey::VolumeUp),

        (Scancode::Minus, _) if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
            Some(Hotkey::VolumeDown)
        }
        (Scancode::KpMinus, _) => Some(Hotkey::VolumeDown),
        (Scancode::M, false) if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
            Some(Hotkey::ToggleMute)
        }
        (Scancode::F11, false) => Some(Hotkey::ToggleFullscreen),
        (Scancode::P, false) if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
            Some(Hotkey::TogglePause)
        }
        (Scancode::O, false) if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
            Some(Hotkey::OpenRom)
        }
        _ => None,
    }
}

pub fn step_volume(mut volume: u8, up: bool) -> u8 {
    if up {
        volume += 1;
        volume.next_multiple_of(5).min(MAX_VOLUME)
    } else {
        volume = volume.saturating_sub(1);
        volume - (volume % 5)
    }
}

#[cfg(test)]
mod tests;
