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

    /// The byte that holds sample `position` (0..=31). Each byte holds two
    /// samples, upper nibble first.
    fn byte_containing(&self, position: u8) -> u8 {
        self.0[(position as usize & 0x1F) / 2]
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
    position: u8,
    counter: u16,
    buffer: u8,
    wave_access_window: bool,
}

impl WaveChannel {
    pub fn dmg_post_boot() -> Self {
        Self {
            core: ChannelCore::channel_3_post_boot(),
            wave_ram: WaveRam([0; 16]),
            dac: false,
            volume: WaveVolume::Mute,
            period: Period::new(0),
            position: 0,
            counter: 0,
            buffer: 0,
            wave_access_window: false,
        }
    }

    pub fn power_off(&mut self) {
        self.core.power_off();
        self.dac = false;
        self.volume = WaveVolume::Mute;
        self.period = Period::new(0);
        self.buffer = 0;
        self.wave_access_window = false;
    }

    pub fn output(&self) -> Option<u8> {
        let output = if self.is_enabled() {
            let sample = if self.position & 1 == 0 {
                self.buffer >> 4
            } else {
                self.buffer & 0x0F
            };
            let volume_shift = match self.volume {
                WaveVolume::Mute => 4,
                WaveVolume::Full => 0,
                WaveVolume::Half => 1,
                WaveVolume::Quarter => 2,
            };

            sample >> volume_shift
        } else {
            0
        };
        self.dac.then_some(output)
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
        if !self.is_enabled() {
            return self.wave_ram.read(i);
        }
        if self.wave_access_window {
            self.wave_ram.read(WaveIndex::new(self.position / 2)) // byte being played
        } else {
            0xFF
        }
    }

    pub fn write_wave_ram(&mut self, i: WaveIndex, value: u8) {
        if !self.is_enabled() {
            self.wave_ram.write(i, value);
        } else if self.wave_access_window {
            self.wave_ram
                .write(WaveIndex::new(self.position / 2), value);
        }
    }

    fn trigger(&mut self) {
        // Retrigger corruption
        if self.is_enabled() && self.counter == 1 {
            let byte_index = self.position.div_ceil(2) as usize % 16;
            if byte_index < 4 {
                let byte = self.wave_ram.0[byte_index];
                self.wave_ram.0[0] = byte;
            } else {
                let idx = byte_index & !3;
                for i in 0..4 {
                    let byte = self.wave_ram.0[idx + i];
                    self.wave_ram.0[i] = byte;
                }
            }
        }

        self.core.enabled = self.dac;
        self.counter = 2048 - self.period.0 + 3;
        self.position = 0;
    }

    pub fn is_enabled(&self) -> bool {
        self.core.enabled
    }

    pub fn tick_length(&mut self) {
        self.core.tick_length();
    }

    fn load_buffer(&mut self) {
        self.buffer = self.wave_ram.byte_containing(self.position);
    }

    fn reset_counter(&mut self) {
        self.counter = 2048 - self.period.0;
    }

    fn tick_counter(&mut self) {
        if !self.is_enabled() {
            return;
        }

        self.counter -= 1;
        if self.counter == 0 {
            self.position = (self.position + 1) % 32;
            self.wave_access_window = true;
            self.load_buffer();
            self.reset_counter();
        }
    }

    pub fn advance_mcycle(&mut self) {
        self.core.advance_mcycle();
        self.wave_access_window = false;
        self.tick_counter();
        self.wave_access_window = false;
        self.tick_counter();
    }
}
