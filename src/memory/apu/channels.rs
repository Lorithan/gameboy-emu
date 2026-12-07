mod envelope;
mod length;
mod noise;
mod pulse;
mod sweep;
mod wave;

use length::{LengthCounter, LengthOutcome};

pub(super) use noise::NoiseChannel;
pub(super) use pulse::{PulseChannel, PulseWithSweepChannel};
pub(super) use wave::WaveChannel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Increasing,
    Decreasing,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Volume(u8); // 4 bits

impl Volume {
    fn new(value: u8) -> Self {
        Self(value & 0x0F)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Pace(u8); // 3 bits

impl Pace {
    fn new(value: u8) -> Self {
        Self(value & 0x07)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Period(u16); // 11 bits, assembled from NRx3 (low 8) and NRx4 (high 3)

impl Period {
    fn new(value: u16) -> Self {
        Self(value & 0x7FF)
    }

    fn write_low(&mut self, value: u8) {
        *self = Self::new((self.0 & 0x700) | value as u16)
    }

    fn write_high(&mut self, value: u8) {
        *self = Self::new((self.0 & 0xFF) | (value as u16) << 8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChannelCore {
    enabled: bool,
    length: LengthCounter, // max 64, or 256 for the wave channel
}

impl ChannelCore {
    fn channel_1_post_boot() -> Self {
        Self {
            enabled: true,
            length: LengthCounter {
                remaining: 0,
                enabled: false,
                max: 64,
            },
        }
    }

    fn channel_2_and_4_post_boot() -> Self {
        Self {
            enabled: false,
            length: LengthCounter {
                remaining: 0,
                enabled: false,
                max: 64,
            },
        }
    }

    fn channel_3_post_boot() -> Self {
        Self {
            enabled: false,
            length: LengthCounter {
                remaining: 0,
                enabled: false,
                max: 256,
            },
        }
    }

    fn power_off(&mut self) {
        self.enabled = false;
        self.length.enabled = false;
    }

    /// Handles NRx4 bits 7 and 6. Returns true if the trigger bit was set.
    fn write_nrx4(&mut self, value: u8, dac_on: bool, next_event_clocks_length: bool) -> bool {
        let trigger = value & 0x80 != 0;
        let outcome =
            self.length
                .write_control(value & 0x40 != 0, trigger, next_event_clocks_length);
        if outcome == LengthOutcome::Expired {
            self.enabled = false;
        }
        if trigger && dac_on {
            self.enabled = true;
        }
        trigger
    }

    fn tick_length(&mut self) {
        if self.length.tick() == LengthOutcome::Expired {
            self.enabled = false;
        }
    }
}
