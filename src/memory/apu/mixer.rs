use std::collections::VecDeque;

use crate::{
    audio::StereoFrame,
    memory::apu::registers::{Channel, MasterVolume, Panning, Side},
};

pub(super) fn mix(outputs: [Option<u8>; 4], panning: Panning, volume: MasterVolume) -> StereoFrame {
    let mut left = 0i32;
    let mut right = 0i32;
    for (channel, output) in Channel::ALL.into_iter().zip(outputs) {
        let level = output.map_or(0, |d| 15 - 2 * i32::from(d));
        if panning.is_routed(Side::Left, channel) {
            left += level;
        }
        if panning.is_routed(Side::Right, channel) {
            right += level;
        }
    }
    left *= i32::from(volume.left_multiplier());
    right *= i32::from(volume.right_multiplier());

    StereoFrame {
        left: left as f32 / 480.0,
        right: right as f32 / 480.0,
    }
}

#[derive(Debug, Clone)]
pub(super) struct FrameBuffer {
    frames: VecDeque<StereoFrame>,
    dropped: u64,
}

impl FrameBuffer {
    const MAX_FRAMES: usize = 70_224;

    pub(super) fn new() -> Self {
        Self {
            frames: VecDeque::with_capacity(Self::MAX_FRAMES),
            dropped: 0,
        }
    }

    pub(super) fn push(&mut self, frame: StereoFrame) {
        if self.frames.len() == Self::MAX_FRAMES {
            self.frames.pop_front();
            self.dropped = self.dropped.wrapping_add(1); // If the dropped frames exceeds u64::MAX, you've let this emulator play for far too long
        }

        self.frames.push_back(frame);
    }

    pub(super) fn drain_into(&mut self, out: &mut Vec<StereoFrame>) {
        out.extend(self.frames.drain(..));
    }

    pub(super) fn len(&self) -> usize {
        self.frames.len()
    }

    pub(super) fn dropped(&self) -> u64 {
        self.dropped
    }
}
