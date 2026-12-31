use std::time::{Duration, Instant};

/// How long the loop may wait for an event, in whole milliseconds for
/// `wait_event_timeout`, or `None` to wait with no limit (`wait_event`).
///
/// `repaint` is egui's `repaint_delay` (`Duration::MAX`: nothing wanted);
/// `due` is anything else the application must wake for.
pub fn idle_wait(
    now: Instant,
    repaint: Duration,
    due: impl IntoIterator<Item = Instant>,
) -> Option<u32> {
    let repaint = (repaint != Duration::MAX).then_some(repaint);
    let wait = due
        .into_iter()
        .map(|at| at.saturating_duration_since(now))
        .chain(repaint)
        .min()?;

    // Round up: a 0.3 ms wait as 0 would spin until the deadline.
    let ms = wait.as_nanos().div_ceil(1_000_000);
    Some(u32::try_from(ms).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests;
