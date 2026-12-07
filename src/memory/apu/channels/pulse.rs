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

impl Duty {
    const EIGHT_BITS: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 1];
    const QUARTER_BITS: [u8; 8] = [1, 0, 0, 0, 0, 0, 0, 1];
    const HALF_BITS: [u8; 8] = [1, 0, 0, 0, 0, 1, 1, 1];
    const THREE_QUARTER_BITS: [u8; 8] = [0, 1, 1, 1, 1, 1, 1, 0];

    fn get_latched_bit(&self, step: usize) -> u8 {
        match self {
            Duty::Eighth => Self::EIGHT_BITS[step],
            Duty::Quarter => Self::QUARTER_BITS[step],
            Duty::Half => Self::HALF_BITS[step],
            Duty::ThreeQuarters => Self::THREE_QUARTER_BITS[step],
        }
    }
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
    counter: u16,
    duty_step: usize,
    duty_latched: u8,
}

impl Pulse {
    fn channel_1_post_boot() -> Self {
        Self {
            duty: Duty::Half,
            envelope: Envelope::channel_1_post_boot(),
            period: Period::new(0x7C1),
            counter: 7,
            duty_step: 2,
            duty_latched: 0,
        }
    }

    fn channel_2_post_boot() -> Self {
        Self {
            duty: Duty::Eighth,
            envelope: Envelope::cleared(),
            period: Period::new(0),
            counter: 2048,
            duty_step: 0,
            duty_latched: 0,
        }
    }

    fn power_off(&mut self) {
        self.duty = Duty::from(0);
        self.envelope = Envelope::cleared();
        self.period = Period::new(0);
        self.duty_step = 0;
        self.duty_latched = 0;
    }

    fn output(&self) -> u8 {
        self.duty_latched * self.envelope.volume()
    }

    fn reset_counter(&mut self) {
        self.counter = 2048 - self.period.0;
    }

    fn duty_step(&mut self) {
        self.duty_step = (self.duty_step + 1) % 8;
        self.duty_latched = self.duty.get_latched_bit(self.duty_step);
    }

    fn advance_mcycle(&mut self) {
        self.counter -= 1;
        if self.counter == 0 {
            self.reset_counter();
            self.duty_step();
        }
    }

    fn trigger(&mut self, enabled: bool) {
        let additional_cycles = if enabled { 1 } else { 2 };
        self.reset_counter();
        self.counter += additional_cycles;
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
        let output = if self.is_enabled() {
            self.pulse.output()
        } else {
            0
        };

        self.dac_enabled().then_some(output)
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
        let trigger = self.core.write_nrx4(value, next_event_clocks_length);

        if trigger {
            self.trigger();
        }

        trigger
    }

    pub fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        self.apply_nrx4(value, next_event_clocks_length);
    }

    fn trigger(&mut self) {
        self.pulse.trigger(self.core.enabled);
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

    pub fn advance_mcycle(&mut self) {
        if self.is_enabled() {
            self.pulse.advance_mcycle();
        }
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

/// A sweep clock in the M-cycle right after a CH1 trigger write is not counted
/// against the sweep timer the trigger loaded (Gambatte's
/// `ch1_init_reset_sweep_counter_timing_4`). The trigger sets `Triggered`, the
/// next `advance_mcycle` moves it to `Ignoring` for that M-cycle's DIV-APU
/// event, and the one after returns it to `Idle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SweepClockGate {
    Idle,
    Ignoring,
    Triggered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PulseWithSweepChannel {
    sweep: Sweep,
    pulse: PulseChannel,
    pending_disable: bool,
    sweep_clock_gate: SweepClockGate,
}

impl PulseWithSweepChannel {
    pub fn dmg_post_boot() -> Self {
        Self {
            pulse: PulseChannel::channel_1_post_boot(),
            pending_disable: false,
            sweep: Sweep::dmg_post_boot(),
            sweep_clock_gate: SweepClockGate::Idle,
        }
    }

    pub fn power_off(&mut self) {
        self.pulse.power_off();
        self.sweep.power_off();
        self.pending_disable = false;
        self.sweep_clock_gate = SweepClockGate::Idle;
    }

    pub fn output(&self) -> Option<u8> {
        self.pulse.output()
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
        self.sweep_clock_gate = SweepClockGate::Triggered;
        if self.sweep.trigger(self.pulse.period()) == SweepOutcome::Overflow {
            self.pulse.disable();
        }
    }

    pub fn tick_sweep(&mut self) {
        if self.sweep_clock_gate > SweepClockGate::Idle {
            return;
        }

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

        self.sweep_clock_gate = match self.sweep_clock_gate {
            SweepClockGate::Idle => SweepClockGate::Idle,
            SweepClockGate::Ignoring => SweepClockGate::Idle,
            SweepClockGate::Triggered => SweepClockGate::Ignoring,
        };

        self.pulse.advance_mcycle();
    }

    pub fn is_enabled(&self) -> bool {
        self.pulse.is_enabled()
    }

    pub fn tick_length(&mut self) {
        self.pulse.tick_length();
    }
}
