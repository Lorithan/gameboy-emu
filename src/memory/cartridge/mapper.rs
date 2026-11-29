#[derive(Debug)]
pub(super) enum Mapper {
    RomOnly,
    Mbc1(Mbc1),
}

impl Mapper {
    pub(super) fn write(&mut self, addr: u16, value: u8) {
        match self {
            Mapper::RomOnly => {}
            Mapper::Mbc1(mbc1) => match addr {
                0x0000..0x2000 => mbc1.ram_enabled = (value & 0x0F) == 0x0A,
                0x2000..0x4000 => mbc1.bank1 = value & 0x1F,
                0x4000..0x6000 => mbc1.bank2 = value & 0x3,
                0x6000..0x8000 => mbc1.mode = value & 1 != 0,
                _ => {}
            },
        }
    }

    pub(super) fn rom_offset(&self, addr: u16, banks: usize) -> usize {
        let bank = match (self, addr) {
            (Mapper::RomOnly, _) => return addr as usize,
            (Mapper::Mbc1(m), 0x000..0x4000) => {
                if m.mode {
                    (m.bank2 as usize) << 5
                } else {
                    0
                }
            }
            (Mapper::Mbc1(m), 0x4000..0x8000) => {
                let bank1 = if m.bank1 == 0 { 1 } else { m.bank1 as usize };
                ((m.bank2 as usize) << 5) | bank1
            }
            _ => 0,
        };

        let bank = bank & (banks - 1);

        bank * 0x4000 + (addr as usize & 0x3FFF)
    }

    pub(super) fn ram_offset(&self, addr: u16, ram_len: usize) -> Option<usize> {
        if ram_len == 0 {
            return None;
        }
        match self {
            Mapper::RomOnly => None,
            Mapper::Mbc1(m) => {
                if !m.ram_enabled {
                    return None;
                }

                let bank = if ram_len == 0x8000 && m.mode {
                    m.bank2 as usize
                } else {
                    0
                };
                Some(bank * 0x2000 + (addr as usize - 0xA000))
            }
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
