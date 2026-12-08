#![cfg_attr(not(test), expect(dead_code, reason = "wired up in A6 (#108)"))]
use gameboy_emu::audio::{HighPass, Resampler, StereoFrame};

const MAX_VOLUME: u8 = 100;

fn gain(volume: u8, muted: bool) -> f32 {
    if muted {
        return 0.0;
    }

    let volume = volume.min(MAX_VOLUME);

    (volume as f32 / MAX_VOLUME as f32).powf(2.0)
}

pub(crate) struct AudioPipeline {
    resampler: Resampler,
    filter: HighPass,
}

impl AudioPipeline {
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
            .for_each(|frame| *frame = *frame * gain);
    }
}

#[cfg(test)]
mod tests;
