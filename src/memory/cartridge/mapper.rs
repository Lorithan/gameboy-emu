#[derive(Debug)]
pub(super) enum Mapper {
    RomOnly,
    Mbc1(Mbc1),
    Mbc3(Mbc3),
    Mbc5(Mbc5),
}

impl Mapper {
    pub(super) fn write(&mut self, addr: u16, value: u8) {
        match self {
            Mapper::RomOnly => {}
            Mapper::Mbc1(m) => m.write(addr, value),
            Mapper::Mbc3(m) => m.write(addr, value),
            Mapper::Mbc5(m) => m.write(addr, value),
        }
    }

    pub(super) fn rom_offset(&self, addr: u16, banks: usize) -> usize {
        match self {
            Mapper::RomOnly => addr as usize,
            Mapper::Mbc1(m) => m.rom_offset(addr, banks),
            Mapper::Mbc3(m) => m.rom_offset(addr, banks),
            Mapper::Mbc5(m) => m.rom_offset(addr, banks),
        }
    }

    pub(super) fn read_ram(&self, addr: u16, ram: &[u8]) -> u8 {
        match self {
            Mapper::RomOnly => 0xFF,
            Mapper::Mbc1(m) => m.read_ram(addr, ram),
            Mapper::Mbc3(m) => m.read_ram(addr, ram),
            Mapper::Mbc5(m) => m.read_ram(addr, ram),
        }
    }

    pub(super) fn write_ram(&mut self, addr: u16, value: u8, ram: &mut [u8]) -> bool {
        match self {
            Mapper::RomOnly => false,
            Mapper::Mbc1(m) => m.write_ram(addr, value, ram),
            Mapper::Mbc3(m) => m.write_ram(addr, value, ram),
            Mapper::Mbc5(m) => m.write_ram(addr, value, ram),
        }
    }

    pub(super) fn tick(&mut self) {
        if let Mapper::Mbc3(m) = self {
            m.tick()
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
    Dl,
    Dh,
}

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq)]
struct Rtc {
    m_cycles: u64,
    seconds: u8,
    minutes: u8,
    hours: u8,
    dl: u8,
    dh: u8,

    latch: [u8; 5],
}

impl Rtc {
    const MCYCLES_PER_SECOND: u64 = 1 << 20;
    const DH_HALT_BIT: u8 = 1 << 6;

    fn tick(&mut self) {
        if self.is_halted() {
            return;
        }

        self.m_cycles += 1;

        if self.m_cycles == Self::MCYCLES_PER_SECOND {
            self.m_cycles -= Self::MCYCLES_PER_SECOND;
            self.seconds = (self.seconds + 1) & 0x3F;
            if self.seconds == 60 {
                self.seconds = 0;
                self.minutes = (self.minutes + 1) & 0x3F;
                if self.minutes == 60 {
                    self.minutes = 0;
                    self.hours = (self.hours + 1) & 0x1F;
                    if self.hours == 24 {
                        self.hours = 0;
                        let (new_dl, overflow) = self.dl.overflowing_add(1);
                        self.dl = new_dl;
                        if overflow {
                            if self.dh & 0x01 == 0 {
                                self.dh |= 0x01;
                            } else {
                                self.dh |= 0x80;
                                self.dh &= !0x01;
                            }
                        }
                    }
                }
            }
        }
    }

    fn is_halted(&self) -> bool {
        self.dh & Self::DH_HALT_BIT != 0
    }

    fn latch_armed(&mut self) {
        self.latch[0] = self.seconds;
        self.latch[1] = self.minutes;
        self.latch[2] = self.hours;
        self.latch[3] = self.dl;
        self.latch[4] = self.dh;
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
                    0xB => BankRtcSelect::Rtc(RtcSelect::Dl),
                    0xC => BankRtcSelect::Rtc(RtcSelect::Dh),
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
                        RtcSelect::Seconds => rtc.latch[0],
                        RtcSelect::Minutes => rtc.latch[1],
                        RtcSelect::Hours => rtc.latch[2],
                        RtcSelect::Dl => rtc.latch[3],
                        RtcSelect::Dh => rtc.latch[4],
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
                            rtc.seconds = value & 0x3F;
                            rtc.m_cycles = 0; // Reset the m_cycles counter when seconds are written to
                        }
                        RtcSelect::Minutes => rtc.minutes = value & 0x3F,
                        RtcSelect::Hours => rtc.hours = value & 0x1F,
                        RtcSelect::Dl => rtc.dl = value,
                        RtcSelect::Dh => rtc.dh = value & 0xC1,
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
