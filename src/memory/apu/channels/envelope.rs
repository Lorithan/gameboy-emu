use super::{Direction, Pace, Volume};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EnvelopeState {
    volume: Volume, // what the channel actually outputs
    timer: u8,
}

impl EnvelopeState {
    fn channel_1_post_boot() -> Self {
        Self {
            volume: Volume::new(0),
            timer: 0x03,
        }
    }

    fn cleared() -> Self {
        Self {
            volume: Volume::new(0),
            timer: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Envelope {
    initial_volume: Volume,
    direction: Direction,
    pace: Pace,
    state: EnvelopeState,
}

impl Envelope {
    pub(super) fn channel_1_post_boot() -> Self {
        Self {
            initial_volume: Volume::new(0xF),
            direction: Direction::Decreasing,
            pace: Pace::new(0x3),
            state: EnvelopeState::channel_1_post_boot(),
        }
    }

    pub(super) fn cleared() -> Self {
        Self {
            initial_volume: Default::default(),
            direction: Direction::Decreasing,
            pace: Default::default(),
            state: EnvelopeState::cleared(),
        }
    }

    pub(super) fn read(&self) -> u8 {
        let up = (self.direction == Direction::Increasing) as u8; // bit set = increase
        self.initial_volume.0 << 4 | up << 3 | self.pace.0
    }

    pub(super) fn write(&mut self, value: u8, playing: bool) {
        if value & 0x0F == 0x08 && self.read() & 0x0F == 0x08 && playing {
            self.state.volume = Volume::new((self.state.volume.0 + 1) % 16);
        }

        self.initial_volume = Volume::new(value >> 4);
        self.direction = if value & 0x08 == 0 {
            Direction::Decreasing
        } else {
            Direction::Increasing
        };
        self.pace = Pace::new(value);
    }

    pub(super) fn dac_enabled(&self) -> bool {
        self.read() & 0xF8 != 0
    }

    pub(super) fn volume(&self) -> u8 {
        self.state.volume.0
    }

    pub(super) fn trigger(&mut self, extra_tick: bool) {
        self.state.volume = self.initial_volume;
        self.state.timer = self.period_for_timer();
        if extra_tick {
            self.state.timer += 1;
        }
    }

    /// Called at 64 Hz by the frame sequencer.
    pub(super) fn tick(&mut self) {
        if self.pace.0 == 0 {
            return;
        }
        self.state.timer -= 1; // never 0 here: trigger and reload both load >= 1
        if self.state.timer == 0 {
            self.state.timer = self.period_for_timer();
            match self.direction {
                Direction::Increasing if self.state.volume.0 < 15 => self.state.volume.0 += 1,
                Direction::Decreasing if self.state.volume.0 > 0 => self.state.volume.0 -= 1,
                _ => {}
            }
        }
    }

    /// A pace of 0 loads the timer with 8 (the envelope itself stays inactive).
    fn period_for_timer(&self) -> u8 {
        if self.pace.0 == 0 { 8 } else { self.pace.0 }
    }
}
