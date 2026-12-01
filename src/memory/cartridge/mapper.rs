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

    pub(super) fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if ram_len == 0 {
            return None;
        }
        match self {
            Mapper::RomOnly => None,
            Mapper::Mbc1(m) => m.ram_offset(addr, ram_len),
            Mapper::Mbc3(m) => m.ram_offset(addr, ram_len),
            Mapper::Mbc5(m) => m.ram_offset(addr, ram_len),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct Mbc1 {
    ram_enabled: bool,
    bank1: u8,
    bank2: u8,
    mode: bool,
}

impl Mbc1 {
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

    fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if !self.ram_enabled {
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

#[derive(Debug, Clone)]
enum BankRtcSelect {
    Bank(usize),
    Unmapped,
}

impl Default for BankRtcSelect {
    fn default() -> Self {
        Self::Bank(0)
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct Mbc3 {
    ram_and_rtc_enabled: bool,
    rom_bank: u8,
    select: BankRtcSelect,
}

impl Mbc3 {
    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..0x2000 => self.ram_and_rtc_enabled = (value & 0x0F) == 0x0A,
            0x2000..0x4000 => self.rom_bank = value & 0x7F,
            0x4000..0x6000 => {
                let select = match value {
                    0..8 => BankRtcSelect::Bank(value as usize),
                    _ => BankRtcSelect::Unmapped,
                };
                self.select = select;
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

    fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if !self.ram_and_rtc_enabled {
            return None;
        }

        let bank = match self.select {
            BankRtcSelect::Bank(bank) => bank,
            BankRtcSelect::Unmapped => return None,
        };

        let bank = bank % (ram_len / 0x2000); // Constrain the bank count to how much ram there is.

        Some(bank * 0x2000 + (addr as usize - 0xA000))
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

    fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if !self.ram_enabled {
            return None;
        }

        let bank = self.ram_bank as usize % (ram_len / 0x2000); // Constrain the bank count to how much ram there is.

        Some(bank * 0x2000 + (addr as usize - 0xA000))
    }

    fn rom_bank(&self) -> usize {
        usize::from(self.rom_bank_high) << 8 | usize::from(self.rom_bank_low)
    }
}

fn offset_from_bank(bank: usize, addr: u16) -> usize {
    bank * 0x4000 + (addr as usize & 0x3FFF)
}
