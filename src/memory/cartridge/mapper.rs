use crate::memory::cartridge::{
    NoClockError,
    clock::{ClockRegisters, ClockState},
};

#[derive(Debug)]
pub(super) enum Mapper {
    RomOnly,
    Mbc1(Mbc1),
    Mbc2(Mbc2),
    Mbc3(Mbc3),
    Mbc5(Mbc5),
}

impl Mapper {
    pub(super) fn write(&mut self, addr: u16, value: u8) {
        match self {
            Mapper::RomOnly => {}
            Mapper::Mbc1(m) => m.write(addr, value),
            Mapper::Mbc2(m) => m.write(addr, value),
            Mapper::Mbc3(m) => m.write(addr, value),
            Mapper::Mbc5(m) => m.write(addr, value),
        }
    }

    pub(super) fn rom_offset(&self, addr: u16, banks: usize) -> usize {
        match self {
            Mapper::RomOnly => addr as usize,
            Mapper::Mbc1(m) => m.rom_offset(addr, banks),
            Mapper::Mbc2(m) => m.rom_offset(addr, banks),
            Mapper::Mbc3(m) => m.rom_offset(addr, banks),
            Mapper::Mbc5(m) => m.rom_offset(addr, banks),
        }
    }

    pub(super) fn read_ram(&self, addr: u16, ram: &[u8]) -> u8 {
        match self {
            Mapper::RomOnly => 0xFF,
            Mapper::Mbc1(m) => m.read_ram(addr, ram),
            Mapper::Mbc2(m) => m.read_ram(addr, ram),
            Mapper::Mbc3(m) => m.read_ram(addr, ram),
            Mapper::Mbc5(m) => m.read_ram(addr, ram),
        }
    }

    pub(super) fn write_ram(&mut self, addr: u16, value: u8, ram: &mut [u8]) -> bool {
        match self {
            Mapper::RomOnly => false,
            Mapper::Mbc1(m) => m.write_ram(addr, value, ram),
            Mapper::Mbc2(m) => m.write_ram(addr, value, ram),
            Mapper::Mbc3(m) => m.write_ram(addr, value, ram),
            Mapper::Mbc5(m) => m.write_ram(addr, value, ram),
        }
    }

    pub(super) fn tick(&mut self) {
        if let Mapper::Mbc3(m) = self {
            m.tick()
        }
    }

    pub(super) fn clock_state(&self) -> Option<ClockState> {
        match self {
            Mapper::Mbc3(m) => m.rtc.as_ref().map(|rtc| rtc.state()),
            _ => None,
        }
    }

    pub(super) fn load_clock(&mut self, clock: ClockState) -> Result<(), NoClockError> {
        match self {
            Mapper::Mbc3(m) => {
                if let Some(rtc) = &mut m.rtc {
                    rtc.load_state(clock);
                    Ok(())
                } else {
                    Err(NoClockError)
                }
            }
            _ => Err(NoClockError),
        }
    }

    pub(super) fn advance_clock(&mut self, seconds: u64) {
        if let Mapper::Mbc3(m) = self {
            m.advance_clock(seconds);
        }
    }
}

trait MapperImpl {
    fn write(&mut self, addr: u16, value: u8);
    fn rom_offset(&self, addr: u16, banks: usize) -> usize;
    fn read_ram(&self, addr: u16, ram: &[u8]) -> u8;
    fn write_ram(&mut self, addr: u16, value: u8, ram: &mut [u8]) -> bool;

    fn tick(&mut self) {}
}

#[derive(Debug, Clone, Default)]
pub(super) struct Mbc1 {
    ram_enabled: bool,
    bank1: u8,
    bank2: u8,
    mode: bool,
}

impl Mbc1 {
    fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if !self.ram_enabled || ram_len == 0 {
            return None;
        }

        let bank = if ram_len == 0x8000 && self.mode {
            self.bank2 as usize
        } else {
            0
        };
        Some(bank * 0x2000 + (addr as usize - 0xA000))
    }
}

impl MapperImpl for Mbc1 {
    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..0x2000 => self.ram_enabled = (value & 0x0F) == 0x0A,
            0x2000..0x4000 => self.bank1 = value & 0x1F,
            0x4000..0x6000 => self.bank2 = value & 0x3,
            0x6000..0x8000 => self.mode = value & 1 != 0,
            _ => {}
        }
    }

    fn rom_offset(&self, addr: u16, banks: usize) -> usize {
        let bank = match addr {
            0x0000..0x4000 => {
                if self.mode {
                    (self.bank2 as usize) << 5
                } else {
                    0
                }
            }
            0x4000..0x8000 => {
                let bank1 = if self.bank1 == 0 {
                    1
                } else {
                    self.bank1 as usize
                };
                ((self.bank2 as usize) << 5) | bank1
            }
            _ => 0,
        };

        let bank = bank & (banks - 1);

        offset_from_bank(bank, addr)
    }

    fn read_ram(&self, addr: u16, ram: &[u8]) -> u8 {
        if let Some(offset) = self.ram_offset(addr, ram.len()) {
            ram[offset]
        } else {
            0xFF
        }
    }

    fn write_ram(&mut self, addr: u16, value: u8, ram: &mut [u8]) -> bool {
        if let Some(offset) = self.ram_offset(addr, ram.len()) {
            ram[offset] = value;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct Mbc2 {
    ram_enabled: bool,
    rom_bank: u8,
}

impl MapperImpl for Mbc2 {
    fn write(&mut self, addr: u16, value: u8) {
        if !matches!(addr, 0x0000..0x4000) {
            return;
        }

        if (addr & 0x100) == 0 {
            self.ram_enabled = (value & 0x0F) == 0x0A
        } else {
            self.rom_bank = value & 0x0F;
        }
    }

    fn rom_offset(&self, addr: u16, banks: usize) -> usize {
        let bank = match addr {
            0x0000..0x4000 => 0,
            0x4000..0x8000 => {
                if self.rom_bank == 0 {
                    1
                } else {
                    self.rom_bank as usize
                }
            }
            _ => 0,
        };

        let bank = bank & (banks - 1);

        offset_from_bank(bank, addr)
    }

    fn read_ram(&self, addr: u16, ram: &[u8]) -> u8 {
        if !self.ram_enabled {
            return 0xFF;
        }

        let addr = (addr & 0x1FF) as usize;

        ram[addr] | 0xF0
    }

    fn write_ram(&mut self, addr: u16, value: u8, ram: &mut [u8]) -> bool {
        if !self.ram_enabled {
            return false;
        }

        let addr = (addr & 0x1FF) as usize;

        ram[addr] = value & 0x0F;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BankRtcSelect {
    Bank(usize),
    Rtc(RtcSelect),
    Unmapped,
}

impl Default for BankRtcSelect {
    fn default() -> Self {
        Self::Bank(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RtcSelect {
    Seconds,
    Minutes,
    Hours,
    DayLow,
    DayHigh,
}

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq)]
struct Rtc {
    m_cycles: u64,
    live: ClockRegisters,
    latched: ClockRegisters,
}

impl Rtc {
    const MCYCLES_PER_SECOND: u64 = 1 << 20;
    const DH_HALT_BIT: u8 = 0x40;
    const DH_DAY_BIT_8: u8 = 0x01;
    const DH_CARRY_BIT: u8 = 0x80;
    const DAYS_WRAP: u128 = 512;
    const SECONDS_PER_DAY: u128 = 86_400;

    fn tick(&mut self) {
        if self.is_halted() {
            return;
        }

        self.m_cycles += 1;

        if self.m_cycles == Self::MCYCLES_PER_SECOND {
            self.m_cycles -= Self::MCYCLES_PER_SECOND;
            self.tick_seconds();
        }
    }

    fn tick_seconds(&mut self) {
        if self.is_halted() {
            return;
        }

        self.live.seconds = (self.live.seconds + 1) & 0x3F;
        if self.live.seconds == 60 {
            self.live.seconds = 0;
            self.live.minutes = (self.live.minutes + 1) & 0x3F;
            if self.live.minutes == 60 {
                self.live.minutes = 0;
                self.live.hours = (self.live.hours + 1) & 0x1F;
                if self.live.hours == 24 {
                    self.live.hours = 0;
                    let (new_dl, overflow) = self.live.days_low.overflowing_add(1);
                    self.live.days_low = new_dl;
                    if overflow {
                        if self.live.days_high & Self::DH_DAY_BIT_8 == 0 {
                            self.live.days_high |= Self::DH_DAY_BIT_8;
                        } else {
                            self.live.days_high |= Self::DH_CARRY_BIT;
                            self.live.days_high &= !Self::DH_DAY_BIT_8;
                        }
                    }
                }
            }
        }
    }

    fn is_halted(&self) -> bool {
        self.live.days_high & Self::DH_HALT_BIT != 0
    }

    fn latch_armed(&mut self) {
        self.latched = self.live;
    }

    fn state(&self) -> ClockState {
        ClockState {
            live: self.live,
            latched: self.latched,
        }
    }

    fn load_state(&mut self, state: ClockState) {
        self.live.seconds = state.live.seconds & 0x3F;
        self.live.minutes = state.live.minutes & 0x3F;
        self.live.hours = state.live.hours & 0x1F;
        self.live.days_low = state.live.days_low;
        self.live.days_high = state.live.days_high & 0xC1;

        self.latched.seconds = state.latched.seconds & 0x3F;
        self.latched.minutes = state.latched.minutes & 0x3F;
        self.latched.hours = state.latched.hours & 0x1F;
        self.latched.days_low = state.latched.days_low;
        self.latched.days_high = state.latched.days_high & 0xC1;
    }

    /// Advances the live registers by `seconds` whole seconds, as if the clock
    /// had ticked that many times. Leaves the phase and the latched copy alone.
    fn advance_seconds(&mut self, seconds: u64) {
        if self.is_halted() {
            return;
        }

        // Out-of-range values count up to their mask without carrying, so they
        // can't be computed arithmetically. Tick them back into range first
        // (at most 29,044 ticks, from 60:60:24).
        let mut remaining = seconds;
        while remaining > 0 && !self.live_in_range() {
            self.tick_seconds();
            remaining -= 1;
        }
        if remaining == 0 {
            return;
        }

        let live = &mut self.live;
        let days =
            u128::from(live.days_low) | (u128::from(live.days_high & Self::DH_DAY_BIT_8) << 8);
        let time_of_day = u128::from(live.hours) * 3_600
            + u128::from(live.minutes) * 60
            + u128::from(live.seconds);

        // u128: days * 86,400 + u64::MAX does not fit in a u64.
        let total = days * Self::SECONDS_PER_DAY + time_of_day + u128::from(remaining);
        let total_days = total / Self::SECONDS_PER_DAY;
        let time_of_day = total % Self::SECONDS_PER_DAY;

        if total_days >= Self::DAYS_WRAP {
            live.days_high |= Self::DH_CARRY_BIT;
        }
        let days = total_days % Self::DAYS_WRAP;
        live.days_low = days as u8;
        live.days_high = (live.days_high & !Self::DH_DAY_BIT_8) | (days >> 8) as u8;

        live.hours = (time_of_day / 3_600) as u8;
        live.minutes = (time_of_day / 60 % 60) as u8;
        live.seconds = (time_of_day % 60) as u8;
    }

    fn live_in_range(&self) -> bool {
        self.live.seconds < 60 && self.live.minutes < 60 && self.live.hours < 24
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Mbc3 {
    ram_and_rtc_enabled: bool,
    rom_bank: u8,
    select: BankRtcSelect,
    rtc: Option<Rtc>,
    latched: bool,
}

impl Mbc3 {
    pub(super) fn new(with_rtc: bool) -> Self {
        Self {
            ram_and_rtc_enabled: false,
            rom_bank: 1,
            select: BankRtcSelect::Bank(0),
            rtc: with_rtc.then(Rtc::default),
            latched: false,
        }
    }

    fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if !self.ram_and_rtc_enabled || ram_len == 0 {
            return None;
        }

        let bank = match self.select {
            BankRtcSelect::Bank(bank) => bank,
            BankRtcSelect::Rtc(_) => return None,
            BankRtcSelect::Unmapped => return None,
        };

        let bank = bank % (ram_len / 0x2000); // Constrain the bank count to how much ram there is.

        Some(bank * 0x2000 + (addr as usize - 0xA000))
    }

    fn advance_clock(&mut self, seconds: u64) {
        if let Some(rtc) = &mut self.rtc {
            rtc.advance_seconds(seconds);
        }
    }
}

impl MapperImpl for Mbc3 {
    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..0x2000 => self.ram_and_rtc_enabled = (value & 0x0F) == 0x0A,
            0x2000..0x4000 => self.rom_bank = value & 0x7F,
            0x4000..0x6000 => {
                let select = match value {
                    0..8 => BankRtcSelect::Bank(value as usize),
                    0x8 => BankRtcSelect::Rtc(RtcSelect::Seconds),
                    0x9 => BankRtcSelect::Rtc(RtcSelect::Minutes),
                    0xA => BankRtcSelect::Rtc(RtcSelect::Hours),
                    0xB => BankRtcSelect::Rtc(RtcSelect::DayLow),
                    0xC => BankRtcSelect::Rtc(RtcSelect::DayHigh),
                    _ => BankRtcSelect::Unmapped,
                };
                self.select = select;
            }
            0x6000..0x8000 => {
                if value == 1 && self.latched {
                    self.latched = false;
                    if let Some(rtc) = &mut self.rtc {
                        rtc.latch_armed();
                    }
                } else {
                    self.latched = value == 0;
                }
            }
            _ => {}
        }
    }

    fn rom_offset(&self, addr: u16, banks: usize) -> usize {
        let bank = match addr {
            0x0000..0x4000 => 0,
            0x4000..0x8000 => {
                if self.rom_bank == 0 {
                    1
                } else {
                    self.rom_bank as usize
                }
            }
            _ => 0,
        };

        let bank = bank & (banks - 1);

        offset_from_bank(bank, addr)
    }

    fn read_ram(&self, addr: u16, ram: &[u8]) -> u8 {
        if !self.ram_and_rtc_enabled {
            return 0xFF;
        }

        match self.select {
            BankRtcSelect::Bank(_) => {
                if let Some(offset) = self.ram_offset(addr, ram.len()) {
                    ram[offset]
                } else {
                    0xFF
                }
            }
            BankRtcSelect::Rtc(rtc_select) => {
                if let Some(rtc) = &self.rtc {
                    match rtc_select {
                        RtcSelect::Seconds => rtc.latched.seconds,
                        RtcSelect::Minutes => rtc.latched.minutes,
                        RtcSelect::Hours => rtc.latched.hours,
                        RtcSelect::DayLow => rtc.latched.days_low,
                        RtcSelect::DayHigh => rtc.latched.days_high,
                    }
                } else {
                    0xFF
                }
            }
            BankRtcSelect::Unmapped => 0xFF,
        }
    }

    fn write_ram(&mut self, addr: u16, value: u8, ram: &mut [u8]) -> bool {
        if !self.ram_and_rtc_enabled {
            return false;
        }

        match self.select {
            BankRtcSelect::Bank(_) => {
                if let Some(offset) = self.ram_offset(addr, ram.len()) {
                    ram[offset] = value;
                    true
                } else {
                    false
                }
            }
            BankRtcSelect::Rtc(rtc_select) => {
                if let Some(rtc) = &mut self.rtc {
                    match rtc_select {
                        RtcSelect::Seconds => {
                            rtc.live.seconds = value & 0x3F;
                            rtc.m_cycles = 0; // Reset the m_cycles counter when seconds are written to
                        }
                        RtcSelect::Minutes => rtc.live.minutes = value & 0x3F,
                        RtcSelect::Hours => rtc.live.hours = value & 0x1F,
                        RtcSelect::DayLow => rtc.live.days_low = value,
                        RtcSelect::DayHigh => rtc.live.days_high = value & 0xC1,
                    }
                    true
                } else {
                    false
                }
            }
            BankRtcSelect::Unmapped => false,
        }
    }

    fn tick(&mut self) {
        if let Some(rtc) = &mut self.rtc {
            rtc.tick();
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Mbc5 {
    ram_enabled: bool,
    rom_bank_high: u8,
    rom_bank_low: u8,
    ram_bank: u8,
}

impl Default for Mbc5 {
    fn default() -> Self {
        Self {
            ram_enabled: false,
            rom_bank_low: 1, // MBC5 powers up with bank 1 at 4000-7FFF
            rom_bank_high: 0,
            ram_bank: 0,
        }
    }
}

impl Mbc5 {
    fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if !self.ram_enabled || ram_len == 0 {
            return None;
        }

        let bank = self.ram_bank as usize % (ram_len / 0x2000); // Constrain the bank count to how much ram there is.

        Some(bank * 0x2000 + (addr as usize - 0xA000))
    }

    fn rom_bank(&self) -> usize {
        usize::from(self.rom_bank_high) << 8 | usize::from(self.rom_bank_low)
    }
}

impl MapperImpl for Mbc5 {
    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..0x2000 => self.ram_enabled = value == 0x0A,
            0x2000..0x3000 => self.rom_bank_low = value,
            0x3000..0x4000 => self.rom_bank_high = value & 0x01,
            0x4000..0x6000 => self.ram_bank = value & 0x0F,
            _ => {}
        }
    }

    fn rom_offset(&self, addr: u16, banks: usize) -> usize {
        let bank = match addr {
            0x0000..0x4000 => 0,
            0x4000..0x8000 => self.rom_bank(),
            _ => 0,
        };

        let bank = bank & (banks - 1);

        offset_from_bank(bank, addr)
    }

    fn read_ram(&self, addr: u16, ram: &[u8]) -> u8 {
        if let Some(offset) = self.ram_offset(addr, ram.len()) {
            ram[offset]
        } else {
            0xFF
        }
    }

    fn write_ram(&mut self, addr: u16, value: u8, ram: &mut [u8]) -> bool {
        if let Some(offset) = self.ram_offset(addr, ram.len()) {
            ram[offset] = value;
            true
        } else {
            false
        }
    }
}

fn offset_from_bank(bank: usize, addr: u16) -> usize {
    bank * 0x4000 + (addr as usize & 0x3FFF)
}
