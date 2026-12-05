use std::time::{Duration, SystemTime, UNIX_EPOCH};
const TICKS_PER_SECOND: u128 = 1 << 22;
const NANOS_PER_SECOND: u128 = 1_000_000_000;

pub struct ClockSync {
    anchor: SystemTime,
    ticks: u64,
}

impl ClockSync {
    pub fn new(anchor: SystemTime, ticks: u64) -> Self {
        Self { anchor, ticks }
    }

    pub fn open(footer_timestamp: Option<u64>, now: SystemTime, ticks: u64) -> Self {
        let anchor = if let Some(timestamp) = footer_timestamp {
            let timestamp_time = UNIX_EPOCH.checked_add(Duration::from_secs(timestamp));
            if let Some(time) = timestamp_time
                && time < now
            {
                time
            } else {
                now
            }
        } else {
            now
        };

        Self::new(anchor, ticks)
    }

    pub fn catch_up(&mut self, now: SystemTime, ticks: u64) -> u64 {
        match now.duration_since(self.anchor) {
            Ok(elapsed) => {
                let wall = elapsed.as_nanos() * TICKS_PER_SECOND;
                let emulated = u128::from(ticks.saturating_sub(self.ticks)) * NANOS_PER_SECOND;

                if wall >= emulated {
                    let due = ((wall - emulated) / (NANOS_PER_SECOND * TICKS_PER_SECOND)) as u64;
                    self.anchor += Duration::from_secs(due);
                    due
                } else {
                    0
                }
            }
            Err(_) => 0,
        }
    }
}

#[cfg(test)]
mod tests;
