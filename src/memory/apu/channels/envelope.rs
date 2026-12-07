use super::{Direction, Pace, Volume};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Envelope {
    initial_volume: Volume,
    direction: Direction,
    pace: Pace,
}

impl Envelope {
    pub(super) fn channel_1_post_boot() -> Self {
        Self {
            initial_volume: Volume::new(0xF),
            direction: Direction::Decreasing,
            pace: Pace::new(0x3),
        }
    }

    pub(super) fn cleared() -> Self {
        Self {
            initial_volume: Default::default(),
            direction: Direction::Decreasing,
            pace: Default::default(),
        }
    }

    pub(super) fn read(&self) -> u8 {
        let up = (self.direction == Direction::Increasing) as u8; // bit set = increase
        self.initial_volume.0 << 4 | up << 3 | self.pace.0
    }

    pub(super) fn write(&mut self, value: u8) {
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
        self.initial_volume.0
    }
}
