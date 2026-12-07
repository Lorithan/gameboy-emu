use crate::memory::apu::channels::{Direction, Pace, Period};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SweepStep(u8); // 0..=7, a right-shift amount

impl SweepStep {
    fn new(bits: u8) -> Self {
        Self(bits & 0x07)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SweepRegister {
    pace: Pace,
    direction: Direction,
    step: SweepStep,
}

impl SweepRegister {
    pub(super) fn cleared() -> Self {
        Self {
            pace: Pace::new(0),
            direction: Direction::Increasing,
            step: SweepStep::new(0),
        }
    }

    fn read(&self) -> u8 {
        let down = (self.direction == Direction::Decreasing) as u8; // bit set = subtract
        self.pace.0 << 4 | down << 3 | self.step.0
    }

    fn write(&mut self, value: u8) {
        self.pace = Pace::new(value >> 4);
        self.direction = if value & 0x08 != 0 {
            Direction::Decreasing
        } else {
            Direction::Increasing
        };
        self.step = SweepStep::new(value);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub(super) enum SweepOutcome {
    Unchanged,
    NewPeriod(Period),
    Overflow, // caller disables the channel
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SweepState {
    shadow: Period,
    timer: u8,
    enabled: bool,
    negate_used: bool,
}

impl SweepState {
    fn dmg_post_boot() -> Self {
        Self {
            shadow: Period::new(0),
            timer: 8,
            enabled: false,
            negate_used: false,
        }
    }

    fn timer_period(reg: &SweepRegister) -> u8 {
        if reg.pace.0 == 0 { 8 } else { reg.pace.0 }
    }

    /// New period from the shadow period, or None if it exceeds 2047.
    fn calculate(&mut self, reg: &SweepRegister) -> Option<Period> {
        let delta = self.shadow.0 >> reg.step.0;
        let new = match reg.direction {
            Direction::Increasing => self.shadow.0 + delta,
            Direction::Decreasing => {
                self.negate_used = true;
                self.shadow.0 - delta // delta <= shadow, so no underflow
            }
        };
        (new <= 0x7FF).then_some(Period(new))
    }

    fn trigger(&mut self, reg: &SweepRegister, period: Period) -> SweepOutcome {
        self.shadow = period;
        self.timer = Self::timer_period(reg);
        self.negate_used = false;
        self.enabled = reg.pace.0 != 0 || reg.step.0 != 0;
        // With a nonzero step, trigger runs one calculation just for the overflow check.
        if reg.step.0 != 0 && self.calculate(reg).is_none() {
            return SweepOutcome::Overflow;
        }
        SweepOutcome::Unchanged
    }

    /// Called at 128 Hz by the frame sequencer.
    fn tick(&mut self, reg: &SweepRegister) -> SweepOutcome {
        self.timer -= 1; // timer_period is always >= 1
        if self.timer != 0 {
            return SweepOutcome::Unchanged;
        }
        self.timer = Self::timer_period(reg);
        if !self.enabled || reg.pace.0 == 0 {
            return SweepOutcome::Unchanged;
        }
        match self.calculate(reg) {
            None => SweepOutcome::Overflow,
            Some(new) if reg.step.0 != 0 => {
                self.shadow = new;
                // A second calculation checks overflow again without writing back.
                if self.calculate(reg).is_none() {
                    SweepOutcome::Overflow
                } else {
                    SweepOutcome::NewPeriod(new)
                }
            }
            Some(_) => SweepOutcome::Unchanged,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Sweep {
    register: SweepRegister,
    state: SweepState,
}

impl Sweep {
    pub(super) fn dmg_post_boot() -> Self {
        Self {
            register: SweepRegister::cleared(),
            state: SweepState::dmg_post_boot(),
        }
    }

    pub(super) fn power_off(&mut self) {
        self.register = SweepRegister::cleared();
        self.state = SweepState::dmg_post_boot();
    }

    pub(super) fn read(&self) -> u8 {
        self.register.read()
    }

    pub(super) fn write(&mut self, value: u8) {
        self.register.write(value);
    }

    pub(super) fn direction(&self) -> Direction {
        self.register.direction
    }

    pub(super) fn negate_used(&self) -> bool {
        self.state.negate_used
    }

    pub(super) fn trigger(&mut self, period: Period) -> SweepOutcome {
        self.state.trigger(&self.register, period)
    }

    pub(super) fn tick(&mut self) -> SweepOutcome {
        self.state.tick(&self.register)
    }
}
