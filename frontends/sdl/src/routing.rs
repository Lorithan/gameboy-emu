use std::collections::HashSet;

use sdl3::gamepad::Button;
use sdl3::keyboard::Scancode;

use crate::hotkeys::Hotkey;
use crate::{Sdl3Event, hotkeys};

/// What the input is going to: a game, the library, or the menu over either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Game,
    Library,
    Menu,
    Capture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    App,
    Hotkey(Hotkey),
    Menu,
    Back,
    Gui,
    Screen,
    Ignore,
    Capture,
    CancelCapture,
}

pub fn route(event: &Sdl3Event, layer: Layer) -> Route {
    let gui_up = layer != Layer::Game;
    match event {
        Sdl3Event::Quit { .. }
        | Sdl3Event::DropFile { .. }
        | Sdl3Event::Window { .. }
        | Sdl3Event::GamepadAdded { .. }
        | Sdl3Event::GamepadRemoved { .. } => Route::App,
        Sdl3Event::Unknown { type_, .. }
            if *type_ == sdl3::sys::events::SDL_EVENT_SYSTEM_THEME_CHANGED.0 =>
        {
            Route::App
        }
        _ if layer == Layer::Capture => capture(event),
        Sdl3Event::KeyDown {
            scancode: Some(scancode),
            keymod,
            repeat,
            ..
        } if let Some(hotkey) = hotkeys::hotkey(*scancode, *keymod, *repeat) => {
            Route::Hotkey(hotkey)
        }
        Sdl3Event::KeyDown {
            scancode: Some(Scancode::Escape),
            repeat: true,
            ..
        } => Route::Ignore,
        Sdl3Event::KeyDown {
            scancode: Some(Scancode::Escape),
            ..
        } if layer == Layer::Menu => Route::Back,
        Sdl3Event::GamepadButtonDown {
            button: Button::Guide,
            ..
        }
        | Sdl3Event::KeyDown {
            scancode: Some(Scancode::Escape),
            ..
        } => Route::Menu,
        Sdl3Event::GamepadButtonDown {
            button: Button::Start | Button::East,
            ..
        } if layer == Layer::Menu => Route::Back,
        Sdl3Event::GamepadButtonDown {
            button: Button::Start | Button::East,
            ..
        } if layer == Layer::Library => Route::Ignore,
        Sdl3Event::GamepadButtonDown { .. }
        | Sdl3Event::GamepadButtonUp { .. }
        | Sdl3Event::GamepadAxisMotion { .. }
        | Sdl3Event::KeyDown { .. }
        | Sdl3Event::KeyUp { .. }
        | Sdl3Event::MouseButtonDown { .. }
        | Sdl3Event::MouseMotion { .. }
        | Sdl3Event::MouseWheel { .. }
        | Sdl3Event::MouseButtonUp { .. }
            if gui_up =>
        {
            Route::Gui
        }
        Sdl3Event::GamepadButtonDown { .. }
        | Sdl3Event::GamepadButtonUp { .. }
        | Sdl3Event::GamepadAxisMotion { .. }
        | Sdl3Event::KeyDown { .. }
        | Sdl3Event::KeyUp { .. }
        | Sdl3Event::MouseButtonDown { .. }
        | Sdl3Event::MouseMotion { .. }
        | Sdl3Event::MouseWheel { .. }
        | Sdl3Event::MouseButtonUp { .. } => Route::Screen,
        Sdl3Event::TextInput { .. } if gui_up => Route::Gui,
        _ => Route::Ignore,
    }
}

fn capture(event: &Sdl3Event) -> Route {
    match event {
        Sdl3Event::KeyDown { repeat: true, .. } => Route::Ignore,
        Sdl3Event::GamepadButtonDown {
            button: Button::Guide,
            ..
        }
        | Sdl3Event::MouseButtonDown { .. }
        | Sdl3Event::KeyDown {
            scancode: Some(Scancode::Escape),
            ..
        } => Route::CancelCapture,
        Sdl3Event::GamepadButtonDown { .. }
        | Sdl3Event::GamepadAxisMotion { .. }
        | Sdl3Event::KeyUp {
            scancode: Some(_), ..
        }
        | Sdl3Event::KeyDown {
            scancode: Some(_), ..
        } => Route::Capture,
        _ => Route::Ignore,
    }
}

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
pub enum PauseReason {
    Player,
    Dialog,
    Menu,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PauseReasons {
    reasons: HashSet<PauseReason>,
}

impl PauseReasons {
    /// true if the game just paused
    pub fn add(&mut self, reason: PauseReason) -> bool {
        let just_paused = self.reasons.is_empty();
        self.reasons.insert(reason);

        just_paused
    }

    /// True if the game just resumed
    pub fn remove(&mut self, reason: PauseReason) -> bool {
        let removed = self.reasons.remove(&reason);
        self.reasons.is_empty() && removed
    }

    pub fn contains(&self, reason: PauseReason) -> bool {
        self.reasons.contains(&reason)
    }

    pub fn is_paused(&self) -> bool {
        !self.reasons.is_empty()
    }

    pub fn clear(&mut self) {
        self.reasons.clear();
    }
}

#[cfg(test)]
mod tests;
