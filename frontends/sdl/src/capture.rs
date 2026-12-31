use gameboy_emu::memory::Button;
use sdl3::keyboard::Scancode;

pub(super) struct Capture {
    button: Button,
    pending: Option<Scancode>,
}

impl Capture {
    pub(super) fn new(button: Button) -> Self {
        Self {
            button,
            pending: None,
        }
    }

    pub(super) fn button(&self) -> Button {
        self.button
    }

    pub(super) fn key_down(&mut self, key: Scancode) {
        if self.pending.is_none() {
            self.pending = Some(key);
        }
    }

    pub(super) fn key_up(&mut self, key: Scancode) -> Option<Scancode> {
        if Some(key) == self.pending {
            std::mem::take(&mut self.pending)
        } else {
            None
        }
    }

    pub(super) fn drop_pending(&mut self) {
        self.pending = None;
    }
}

#[cfg(test)]
mod tests;
