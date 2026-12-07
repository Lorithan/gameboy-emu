use crate::memory::apu::{
    WaveIndex,
    channels::{ChannelCore, Period},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WaveRam([u8; 16]);

impl WaveRam {
    fn read(&self, i: WaveIndex) -> u8 {
        self.0[i.0 as usize]
    }

    fn write(&mut self, i: WaveIndex, value: u8) {
        self.0[i.0 as usize] = value;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WaveVolume {
    Mute = 0,
    Full = 1,
    Half = 2,
    Quarter = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaveChannel {
    core: ChannelCore,
    wave_ram: WaveRam,
    dac: bool,
    volume: WaveVolume,
    period: Period,
}

impl WaveChannel {
    pub fn dmg_post_boot() -> Self {
        Self {
            core: ChannelCore::channel_3_post_boot(),
            wave_ram: WaveRam([0; 16]),
            dac: false,
            volume: WaveVolume::Mute,
            period: Period::new(0),
        }
    }

    pub fn power_off(&mut self) {
        self.core.power_off();
        self.dac = false;
        self.volume = WaveVolume::Mute;
        self.period = Period::new(0);
    }

    pub fn output(&self) -> Option<u8> {
        // Calculate actual output later
        self.dac.then_some(0)
    }

    pub fn read_nrx0(&self) -> u8 {
        if self.dac { 1 << 7 } else { 0 }
    }

    pub fn write_nrx0(&mut self, value: u8) {
        self.dac = value & (1 << 7) != 0;

        if !self.dac {
            self.core.enabled = false;
        }
    }

    pub fn write_nrx1(&mut self, value: u8) {
        self.core.length.load(value);
    }

    pub fn read_nrx2(&self) -> u8 {
        (self.volume as u8) << 5
    }

    pub fn write_nrx2(&mut self, value: u8) {
        self.volume = match (value >> 5) & 0b11 {
            0 => WaveVolume::Mute,
            1 => WaveVolume::Full,
            2 => WaveVolume::Half,
            _ => WaveVolume::Quarter,
        }
    }

    pub fn write_nrx3(&mut self, value: u8) {
        self.period.write_low(value);
    }

    pub fn read_nrx4(&self) -> u8 {
        if self.core.length.enabled { 1 << 6 } else { 0 }
    }

    pub fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        self.period.write_high(value);
        let trigger = self.core.write_nrx4(value, next_event_clocks_length);

        if trigger {
            self.trigger();
        }
    }

    pub fn read_wave_ram(&self, i: WaveIndex) -> u8 {
        self.wave_ram.read(i)
    }

    pub fn write_wave_ram(&mut self, i: WaveIndex, value: u8) {
        self.wave_ram.write(i, value);
    }

    fn trigger(&mut self) {
        self.core.enabled = self.dac;
    }

    pub fn is_enabled(&self) -> bool {
        self.core.enabled
    }

    pub fn tick_length(&mut self) {
        self.core.tick_length();
    }

    pub fn advance_mcycle(&mut self) {
        self.core.advance_mcycle();
    }
}
