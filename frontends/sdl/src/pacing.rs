#![cfg_attr(not(test), expect(dead_code, reason = "wired up in A6 (#108)"))]
use std::time::{Duration, Instant};

use gameboy_emu::audio::NATIVE_RATE;

pub const MCYCLES_PER_FRAME: u32 = 17_556;
pub const MAX_CATCH_UP: u32 = 3;
pub const TARGET_FRAMES: u32 = 3;

pub struct Pacer {
    start: Instant,
    next: u64,
}

impl Pacer {
    pub fn new(start: Instant) -> Self {
        Self { start, next: 0 }
    }

    pub fn frames_due(&mut self, now: Instant) -> u32 {
        let mut count = 0;

        for frame in self.next..=self.next + MAX_CATCH_UP as u64 {
            if now < self.start + Self::deadline(frame) {
                break;
            }
            count += 1;
        }

        if count > MAX_CATCH_UP as u64 {
            self.start = now;
            self.next = 1;
            MAX_CATCH_UP
        } else {
            self.next += count;
            count as u32
        }
    }

    pub fn next_due(&self) -> Instant {
        self.start + Self::deadline(self.next)
    }

    fn deadline(n: u64) -> Duration {
        let nanos = n as u128 * 70_224 * 1_000_000_000 / 4_194_304;
        Duration::from_nanos_u128(nanos)
    }
}

pub struct QueuePacer {
    rate: u32,
}

impl QueuePacer {
    pub fn new(rate: u32) -> Self {
        Self { rate }
    }

    pub fn frames_to_run(&self, queued: usize) -> u32 {
        // We convert everything to i128 to prevent overflow
        let shortfall = self.shortfall(queued);

        if shortfall <= 0 {
            return 0;
        }

        // u128 as div_ceil and we already know it's positive.
        let shortfall = shortfall as u128;

        shortfall.div_ceil(u128::from(MCYCLES_PER_FRAME) * u128::from(self.rate)) as u32
    }

    pub fn wake_after(&self, queued: usize) -> Duration {
        let excess = -self.shortfall(queued);
        if excess < 0 {
            return Duration::ZERO;
        }

        let one_frame = u128::from(MCYCLES_PER_FRAME) * u128::from(self.rate);
        // with that multiplication to get to nanoseconds, I wanted to be in u128 to prevent overflow
        let nanos = ((excess as u128 + one_frame) * 1_000_000_000)
            / (u128::from(self.rate) * u128::from(NATIVE_RATE));
        Duration::from_nanos_u128(nanos)
    }

    fn shortfall(&self, queued: usize) -> i128 {
        i128::from(TARGET_FRAMES) * i128::from(MCYCLES_PER_FRAME) * i128::from(self.rate)
            - queued as i128 * i128::from(NATIVE_RATE)
    }
}

#[cfg(test)]
mod tests;
