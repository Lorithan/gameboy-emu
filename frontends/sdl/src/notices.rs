use std::time::{Duration, Instant};

use log::Level;

const LIMIT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Info,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeSource {
    Volume,
    AudioDevice,
    Gamepad,
    Settings,
    Save,
    Game,
    Dialog,
    Fullscreen,
    Library,
    Log,
    Controls,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    message: String,
    kind: NoticeKind,
    source: NoticeSource,
}

impl Notice {
    pub fn new_info(source: NoticeSource, message: String) -> Self {
        Self {
            message,
            kind: NoticeKind::Info,
            source,
        }
    }

    pub fn new_error(source: NoticeSource, message: String) -> Self {
        Self {
            message,
            kind: NoticeKind::Error,
            source,
        }
    }

    pub fn duration(&self) -> Duration {
        match self.kind {
            NoticeKind::Info => Duration::from_secs_f32(1.5),
            NoticeKind::Error => Duration::from_secs(5),
        }
    }

    pub fn level(&self) -> Level {
        match self.kind {
            NoticeKind::Info => Level::Info,
            NoticeKind::Error => Level::Error,
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn kind(&self) -> NoticeKind {
        self.kind
    }

    pub fn source(&self) -> NoticeSource {
        self.source
    }
}

#[derive(Debug, Default, Clone)]
pub(super) struct NoticeQueue {
    queue: Vec<(Notice, Option<Instant>)>,
}

impl NoticeQueue {
    pub fn push(&mut self, notice: Notice) {
        log::log!(notice.level(), "{}", notice.message());

        if let Some(idx) = self
            .queue
            .iter()
            .position(|(n, _)| n.source() == notice.source())
        {
            if idx < LIMIT || notice.kind() == NoticeKind::Error {
                self.queue[idx] = (notice, None);
            } else if notice.kind() == NoticeKind::Info {
                self.queue.remove(idx);
            }
            return;
        }

        if self.queue.len() < LIMIT {
            self.queue.push((notice, None));
            return;
        }

        if self.queue.len() > LIMIT {
            if notice.kind() == NoticeKind::Error {
                self.queue.push((notice, None));
            }

            return;
        }

        if let Some(idx) = self
            .queue
            .iter()
            .position(|(n, _)| n.kind == NoticeKind::Info)
        {
            self.queue.remove(idx);
            self.queue.push((notice, None));
        } else if notice.kind() == NoticeKind::Error {
            self.queue.push((notice, None));
        }
    }

    pub fn update(&mut self, now: Instant) {
        self.queue.retain(|(n, shown)| {
            if let Some(shown) = shown {
                now.saturating_duration_since(*shown) < n.duration()
            } else {
                true
            }
        });

        self.queue.iter_mut().take(LIMIT).for_each(|(_, shown)| {
            if shown.is_none() {
                *shown = Some(now)
            }
        });
    }

    pub fn shown(&self) -> impl Iterator<Item = &Notice> {
        self.queue.iter().take(LIMIT).map(|(n, _)| n)
    }

    pub fn remove(&mut self, source: NoticeSource) {
        self.queue.retain(|(n, _)| n.source() != source);
    }

    /// When what the notices show next changes: at once for a notice with a
    /// place but no timer yet (pushed since the last update), otherwise at the
    /// earliest expiry. A notice waiting for a place adds nothing: it gets one
    /// at another's expiry.
    pub fn next_change(&self, now: Instant) -> Option<Instant> {
        self.queue
            .iter()
            .take(LIMIT)
            .map(|(notice, shown)| shown.map_or(now, |shown| shown + notice.duration()))
            .min()
    }
}

#[cfg(test)]
mod tests;
