#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LengthOutcome {
    Running,
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LengthCounter {
    pub remaining: u16,
    pub enabled: bool, // NRx4 bit 6
    pub max: u16,      // 64, or 256 for the wave channel
}

impl LengthCounter {
    /// NRx1 write. The mask works because max is a power of two.
    pub(super) fn load(&mut self, bits: u8) {
        self.remaining = self.max - (bits as u16 & (self.max - 1));
    }

    /// On a length-clocking frame step.
    pub(super) fn tick(&mut self) -> LengthOutcome {
        if self.enabled && self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                return LengthOutcome::Expired;
            }
        }
        LengthOutcome::Running
    }

    /// NRx4 write (length-enable bit plus trigger bit).
    pub(super) fn write_control(
        &mut self,
        enable: bool,
        trigger: bool,
        next_event_clocks_length: bool,
    ) -> LengthOutcome {
        let was_enabled = self.enabled;
        self.enabled = enable;
        let mut outcome = LengthOutcome::Running;

        // Quirk 1: enabling length when the next step will not clock it gives an extra clock now.
        if !next_event_clocks_length && !was_enabled && enable && self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 && !trigger {
                outcome = LengthOutcome::Expired;
            }
        }

        // Trigger reloads an empty counter.
        if trigger && self.remaining == 0 {
            self.remaining = self.max;
            // Quirk 2: same situation, reload is one short.
            if !next_event_clocks_length && enable {
                self.remaining -= 1;
            }
        }
        outcome
    }
}
