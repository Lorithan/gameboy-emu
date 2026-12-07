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

/// A trigger takes effect slightly after other register writes. Written in the
/// M-cycle just before a DIV-APU event, it acts as if written after that event:
/// the event does not count against the sweep or envelope timers the trigger
/// loaded (Gambatte's `ch1_init_reset_sweep_counter_timing_4`; SameBoy for the
/// envelope). It does not apply to the length counter, which sees the event
/// itself.
///
/// A trigger sets `Written`. The next `advance_mcycle` moves it to `Landing`,
/// during which that M-cycle's DIV-APU event is hidden, and the one after
/// returns it to `Settled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TriggerDelay {
    Settled,
    Landing,
    Written,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChannelCore {
    enabled: bool,
    length: LengthCounter, // max 64, or 256 for the wave channel
    trigger_delay: TriggerDelay,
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
            trigger_delay: TriggerDelay::Settled,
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
            trigger_delay: TriggerDelay::Settled,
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
            trigger_delay: TriggerDelay::Settled,
        }
    }

    fn power_off(&mut self) {
        self.enabled = false;
        self.length.enabled = false;
        self.trigger_delay = TriggerDelay::Settled;
    }

    /// Handles NRx4 bits 7 and 6. Returns true if the trigger bit was set.
    fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) -> bool {
        let trigger = value & 0x80 != 0;
        let outcome =
            self.length
                .write_control(value & 0x40 != 0, trigger, next_event_clocks_length);
        if outcome == LengthOutcome::Expired {
            self.enabled = false;
        }

        if trigger {
            self.trigger_delay = TriggerDelay::Written;
        }

        trigger
    }

    fn tick_length(&mut self) {
        if self.length.tick() == LengthOutcome::Expired {
            self.enabled = false;
        }
    }

    fn advance_mcycle(&mut self) {
        self.trigger_delay = match self.trigger_delay {
            TriggerDelay::Settled => TriggerDelay::Settled,
            TriggerDelay::Landing => TriggerDelay::Settled,
            TriggerDelay::Written => TriggerDelay::Landing,
        };
    }

    fn hide_event(&self) -> bool {
        self.trigger_delay != TriggerDelay::Settled
    }
}
