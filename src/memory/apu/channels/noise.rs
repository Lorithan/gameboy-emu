use crate::memory::apu::channels::{ChannelCore, envelope::Envelope};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ClockShift(u8); // 0..=15
impl ClockShift {
    fn new(bits: u8) -> Self {
        ClockShift(bits & 0x0F)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ClockDivider(u8); // 0..=7
impl ClockDivider {
    fn new(bits: u8) -> Self {
        ClockDivider(bits & 0x07)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LfsrWidth {
    Bits15, // NR43 bit 3 clear
    Bits7,  // NR43 bit 3 set
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NoiseControl {
    shift: ClockShift,
    width: LfsrWidth,
    divider: ClockDivider,
}

impl NoiseControl {
    fn cleared() -> Self {
        Self {
            shift: ClockShift(0),
            width: LfsrWidth::Bits15,
            divider: ClockDivider(0),
        }
    }

    fn read(&self) -> u8 {
        let short = (self.width == LfsrWidth::Bits7) as u8;
        self.shift.0 << 4 | short << 3 | self.divider.0
    }

    fn write(&mut self, value: u8) {
        self.shift = ClockShift::new(value >> 4);
        self.width = if value & 0x08 != 0 {
            LfsrWidth::Bits7
        } else {
            LfsrWidth::Bits15
        };
        self.divider = ClockDivider::new(value);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoiseChannel {
    core: ChannelCore,
    envelope: Envelope,
    noise_control: NoiseControl,
    lfsr: u16,
    counter: u32,
}

impl NoiseChannel {
    pub fn dmg_post_boot() -> Self {
        Self {
            core: ChannelCore::channel_2_and_4_post_boot(),
            envelope: Envelope::cleared(),
            noise_control: NoiseControl::cleared(),
            lfsr: 0,
            counter: 0,
        }
    }

    pub fn power_off(&mut self) {
        self.core.power_off();
        self.envelope = Envelope::cleared();
        self.noise_control = NoiseControl::cleared();
    }

    pub fn output(&self) -> Option<u8> {
        let output = if self.is_enabled() {
            (self.lfsr as u8 & 0x01) * self.envelope.volume()
        } else {
            0
        };

        self.dac_enabled().then_some(output)
    }

    pub fn write_nrx1(&mut self, value: u8) {
        self.core.length.load(value);
    }

    pub fn read_nrx2(&self) -> u8 {
        self.envelope.read()
    }

    pub fn write_nrx2(&mut self, value: u8) {
        self.envelope.write(value, self.is_enabled());
        if !self.envelope.dac_enabled() {
            self.core.enabled = false;
        }
    }

    pub fn read_nrx3(&self) -> u8 {
        self.noise_control.read()
    }

    pub fn write_nrx3(&mut self, value: u8) {
        self.noise_control.write(value);
    }

    pub fn read_nrx4(&self) -> u8 {
        if self.core.length.enabled { 1 << 6 } else { 0 }
    }

    pub fn write_nrx4(
        &mut self,
        value: u8,
        next_event_clocks_length: bool,
        next_event_clocks_envelope: bool,
    ) {
        let trigger = self.core.write_nrx4(value, next_event_clocks_length);

        if trigger {
            self.trigger(next_event_clocks_envelope);
        }
    }

    fn trigger(&mut self, next_event_clocks_envelope: bool) {
        self.core.enabled = self.envelope.dac_enabled();
        self.envelope.trigger(next_event_clocks_envelope);
        self.reset_counter();
        self.lfsr = 0;
    }

    pub fn is_enabled(&self) -> bool {
        self.core.enabled
    }

    pub fn tick_length(&mut self) {
        self.core.tick_length();
    }

    fn dac_enabled(&self) -> bool {
        self.envelope.dac_enabled()
    }

    fn lfsr_step(&mut self) {
        let new = if self.lfsr & 1 == (self.lfsr >> 1) & 1 {
            1
        } else {
            0
        };

        self.lfsr |= new << 15;
        if self.noise_control.width == LfsrWidth::Bits7 {
            self.lfsr = if new == 0 {
                self.lfsr & !(1 << 7)
            } else {
                self.lfsr | (new << 7)
            };
        }

        self.lfsr >>= 1;
    }

    fn reset_counter(&mut self) {
        let counter = if self.noise_control.divider.0 == 0 {
            2 * 2u32.pow(self.noise_control.shift.0 as u32)
        } else {
            4 * self.noise_control.divider.0 as u32 * 2u32.pow(self.noise_control.shift.0 as u32)
        };
        self.counter = counter;
    }

    fn tick_counter(&mut self) {
        if !self.is_enabled()
            || self.noise_control.shift.0 == 15
            || self.noise_control.shift.0 == 14
        {
            return;
        }

        self.counter -= 1;
        if self.counter == 0 {
            self.lfsr_step();
            self.reset_counter();
        }
    }

    pub fn tick_envelope(&mut self) {
        if !self.core.hide_event() && self.is_enabled() {
            self.envelope.tick();
        }
    }

    pub fn advance_mcycle(&mut self) {
        self.core.advance_mcycle();
        self.tick_counter();
    }
}
