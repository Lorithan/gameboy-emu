use crate::memory::apu::channels::{
    Direction, Period,
    envelope::Envelope,
    sweep::{Sweep, SweepOutcome},
};

use super::ChannelCore;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Duty {
    Eighth = 0,
    Quarter = 1,
    Half = 2,
    ThreeQuarters = 3,
}

impl From<u8> for Duty {
    fn from(bits: u8) -> Self {
        match bits & 0b11 {
            0 => Self::Eighth,
            1 => Self::Quarter,
            2 => Self::Half,
            _ => Self::ThreeQuarters,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pulse {
    duty: Duty,
    envelope: Envelope,
    period: Period,
}

impl Pulse {
    fn channel_1_post_boot() -> Self {
        Self {
            duty: Duty::Half,
            envelope: Envelope::channel_1_post_boot(),
            period: Period::new(0),
        }
    }

    fn channel_2_post_boot() -> Self {
        Self {
            duty: Duty::Eighth,
            envelope: Envelope::cleared(),
            period: Period::new(0),
        }
    }

    fn power_off(&mut self) {
        self.duty = Duty::from(0);
        self.envelope = Envelope::cleared();
        self.period = Period::new(0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PulseChannel {
    pulse: Pulse,
    core: super::ChannelCore,
}

impl PulseChannel {
    pub fn dmg_post_boot() -> Self {
        Self {
            pulse: Pulse::channel_2_post_boot(),
            core: ChannelCore::channel_2_and_4_post_boot(),
        }
    }

    pub fn channel_1_post_boot() -> Self {
        Self {
            pulse: Pulse::channel_1_post_boot(),
            core: ChannelCore::channel_1_post_boot(),
        }
    }

    pub fn power_off(&mut self) {
        self.core.power_off();
        self.pulse.power_off();
    }

    pub fn output(&self) -> Option<u8> {
        // Calculate actual output later
        self.dac_enabled().then_some(0)
    }

    pub fn read_nrx1(&self) -> u8 {
        (self.pulse.duty as u8) << 6
    }

    pub fn write_nrx1(&mut self, value: u8) {
        self.pulse.duty = Duty::from(value >> 6);
        self.core.length.load(value);
    }

    pub fn write_nrx1_powered_off(&mut self, value: u8) {
        self.core.length.load(value);
    }

    pub fn read_nrx2(&self) -> u8 {
        self.pulse.envelope.read()
    }

    pub fn write_nrx2(&mut self, value: u8) {
        self.pulse.envelope.write(value);
        if !self.pulse.envelope.dac_enabled() {
            self.core.enabled = false;
        }
    }

    pub fn write_nrx3(&mut self, value: u8) {
        self.pulse.period.write_low(value);
    }

    pub fn read_nrx4(&self) -> u8 {
        if self.core.length.enabled { 1 << 6 } else { 0 }
    }

    fn apply_nrx4(&mut self, value: u8, next_event_clocks_length: bool) -> bool {
        self.pulse.period.write_high(value);
        let trigger = self.core.write_nrx4(
            value,
            self.pulse.envelope.dac_enabled(),
            next_event_clocks_length,
        );

        if trigger {
            self.trigger();
        }

        trigger
    }

    pub fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        self.apply_nrx4(value, next_event_clocks_length);
    }

    fn trigger(&mut self) {
        self.core.enabled = self.pulse.envelope.dac_enabled();
    }

    pub fn is_enabled(&self) -> bool {
        self.core.enabled
    }

    fn dac_enabled(&self) -> bool {
        self.pulse.envelope.dac_enabled()
    }

    pub fn tick_length(&mut self) {
        self.core.tick_length();
    }

    fn disable(&mut self) {
        self.core.enabled = false;
    }

    fn period(&self) -> Period {
        self.pulse.period
    }

    fn set_period(&mut self, period: Period) {
        self.pulse.period = period;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PulseWithSweepChannel {
    sweep: Sweep,
    pulse: PulseChannel,
    pending_disable: bool,
}

impl PulseWithSweepChannel {
    pub fn dmg_post_boot() -> Self {
        Self {
            pulse: PulseChannel::channel_1_post_boot(),
            pending_disable: false,
            sweep: Sweep::dmg_post_boot(),
        }
    }

    pub fn power_off(&mut self) {
        self.pulse.power_off();
        self.sweep.power_off();
        self.pending_disable = false;
    }

    pub fn output(&self) -> Option<u8> {
        // Calculate actual output later
        self.dac_enabled().then_some(0)
    }

    pub fn read_nr10(&self) -> u8 {
        self.sweep.read()
    }

    pub fn write_nr10(&mut self, value: u8) {
        let was_decreasing = self.sweep.direction() == Direction::Decreasing;
        self.sweep.write(value);

        // Quirk: switching from subtract to add after a subtract calculation ran disables the channel.
        if was_decreasing
            && self.sweep.direction() == Direction::Increasing
            && self.sweep.negate_used()
        {
            self.pulse.disable();
        }
    }

    pub fn read_nrx1(&self) -> u8 {
        self.pulse.read_nrx1()
    }

    pub fn write_nrx1(&mut self, value: u8) {
        self.pulse.write_nrx1(value);
    }

    pub fn write_nrx1_powered_off(&mut self, value: u8) {
        self.pulse.write_nrx1_powered_off(value);
    }

    pub fn read_nrx2(&self) -> u8 {
        self.pulse.read_nrx2()
    }

    pub fn write_nrx2(&mut self, value: u8) {
        self.pulse.write_nrx2(value);
    }

    pub fn write_nrx3(&mut self, value: u8) {
        self.pulse.write_nrx3(value);
    }

    pub fn read_nrx4(&self) -> u8 {
        self.pulse.read_nrx4()
    }

    pub fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        if self.pulse.apply_nrx4(value, next_event_clocks_length) {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        self.pending_disable = false;
        if self.sweep.trigger(self.pulse.period()) == SweepOutcome::Overflow {
            self.pulse.disable();
        }
    }

    pub fn tick_sweep(&mut self) {
        match self.sweep.tick() {
            SweepOutcome::NewPeriod(p) => self.pulse.set_period(p),
            SweepOutcome::Overflow => self.pending_disable = true,
            SweepOutcome::Unchanged => {}
        }
    }

    pub fn advance_mcycle(&mut self) {
        if self.pending_disable {
            self.pending_disable = false;
            self.pulse.disable();
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.pulse.is_enabled()
    }

    pub fn tick_length(&mut self) {
        self.pulse.tick_length();
    }

    fn dac_enabled(&self) -> bool {
        self.pulse.dac_enabled()
    }
}
