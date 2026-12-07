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
}

impl NoiseChannel {
    pub fn dmg_post_boot() -> Self {
        Self {
            core: ChannelCore::channel_2_and_4_post_boot(),
            envelope: Envelope::cleared(),
            noise_control: NoiseControl::cleared(),
        }
    }

    pub fn power_off(&mut self) {
        self.core.power_off();
        self.envelope = Envelope::cleared();
        self.noise_control = NoiseControl::cleared();
    }

    pub fn output(&self) -> Option<u8> {
        // Calculate actual output later
        self.dac_enabled().then_some(0)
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

    pub fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        let trigger = self.core.write_nrx4(value, next_event_clocks_length);

        if trigger {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        self.core.enabled = self.envelope.dac_enabled();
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

    pub fn advance_mcycle(&mut self) {
        self.core.advance_mcycle();
    }
}
