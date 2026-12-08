use std::time::{Duration, Instant};

use gameboy_emu::audio::{HighPass, Resampler, StereoFrame};

pub const MAX_VOLUME: u8 = 100;
const STALL_TIME: Duration = Duration::from_millis(250);

pub(crate) fn gain(volume: u8, muted: bool) -> f32 {
    if muted {
        return 0.0;
    }

    let volume = volume.min(MAX_VOLUME);

    (volume as f32 / MAX_VOLUME as f32).powf(2.0)
}

pub(crate) fn interleave(frames: &[StereoFrame], out: &mut Vec<f32>) {
    out.extend(frames.iter().flat_map(|frame| [frame.left, frame.right]))
}

pub(crate) struct AudioPipeline {
    resampler: Resampler,
    filter: HighPass,
}

impl AudioPipeline {
    /// Prevents the volume from clipping
    const HEADROOM: f32 = 0.5;

    pub fn new(rate: u32) -> Self {
        Self {
            resampler: Resampler::new(rate),
            filter: HighPass::new(rate),
        }
    }

    pub fn process(&mut self, native: &[StereoFrame], gain: f32, out: &mut Vec<StereoFrame>) {
        let out_start = out.len();
        self.resampler.resample(native, out);
        self.filter.filter(&mut out[out_start..]);
        out[out_start..]
            .iter_mut()
            .for_each(|frame| *frame = *frame * gain * Self::HEADROOM);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AudioStats {
    underruns: usize,
    min: Option<usize>,
    max: Option<usize>,
    pushed: bool,
}

impl AudioStats {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn pushed(&mut self) {
        self.pushed = true;
    }

    pub fn cleared(&mut self) {
        self.pushed = false;
    }

    pub fn observe(&mut self, queue_length: usize) {
        if !self.pushed {
            return;
        }

        if queue_length == 0 {
            self.underruns += 1;
        }

        self.min = self.min.map(|x| x.min(queue_length)).or(Some(queue_length));
        self.max = self.max.map(|x| x.max(queue_length)).or(Some(queue_length));
    }

    #[cfg(any(debug_assertions, test))]
    pub fn underruns(&self) -> usize {
        self.underruns
    }

    #[cfg(any(debug_assertions, test))]
    pub fn queue_range(&self) -> Option<(usize, usize)> {
        match (self.min, self.max) {
            (Some(min), Some(max)) => Some((min, max)),
            _ => None,
        }
    }
}

pub(crate) struct DeviceWatch {
    last_drain: Instant,
    last_level: usize,
    lost: bool,
}

impl DeviceWatch {
    pub fn new(now: Instant) -> Self {
        Self {
            last_drain: now,
            last_level: 0,
            lost: false,
        }
    }

    pub fn pushed(&mut self, queued: usize) {
        self.last_level = queued;
    }

    pub fn observe(&mut self, now: Instant, queued: usize) -> bool {
        let drained = queued < self.last_level;

        self.last_level = queued;
        if drained || queued == 0 {
            self.last_drain = now;
            if drained {
                self.lost = false;
            }
        }

        if now.saturating_duration_since(self.last_drain) >= STALL_TIME && !self.lost {
            self.lost = true;
        }

        !self.lost
    }

    pub fn restart(&mut self, now: Instant) {
        self.last_drain = now;
        self.last_level = 0;
    }
}

#[cfg(test)]
mod tests;
