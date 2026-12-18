use std::time::{Duration, Instant};

const REPEAT_DELAY: Duration = Duration::from_millis(500);
const REPEAT_INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / 30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct KeyRepeat {
    held: Option<(egui::Key, Instant)>,
}

impl KeyRepeat {
    pub(super) fn new() -> Self {
        Self { held: None }
    }

    pub(super) fn press(&mut self, key: egui::Key, now: Instant) {
        if matches!(
            key,
            egui::Key::ArrowDown
                | egui::Key::ArrowLeft
                | egui::Key::ArrowRight
                | egui::Key::ArrowUp
        ) {
            self.held = Some((key, now + REPEAT_DELAY));
        }
    }

    pub(super) fn release(&mut self, key: egui::Key) {
        if self.held.is_some_and(|(held, _)| held == key) {
            self.clear();
        }
    }

    pub(super) fn clear(&mut self) {
        self.held = None;
    }

    pub(super) fn due(&mut self, now: Instant) -> Option<egui::Key> {
        let (key, at) = self.held.as_mut()?;
        if now < *at {
            return None;
        }

        *at += REPEAT_INTERVAL;
        if *at <= now {
            *at = now + REPEAT_INTERVAL;
        }
        Some(*key)
    }

    pub(super) fn next_due(&self) -> Option<Instant> {
        self.held.map(|(_, at)| at)
    }
}

#[cfg(test)]
mod tests;
