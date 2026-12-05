mod clock;
mod error;
mod header;
mod mapper;

pub use clock::{ClockFooter, ClockRegisters, ClockState};
pub use error::*;
pub use header::*;

use std::{fs::File, io::Read, path::Path};

use crate::memory::cartridge::mapper::{Mapper, Mbc3};

const CARTRIDGE_SIZE: usize = 32 * 1024;

#[derive(Debug)]
pub struct Cartridge {
    header: Header,
    bytes: Box<[u8]>,
    ram: Box<[u8]>,
    mapper: Mapper,
    ram_writes: u64,
}

impl Cartridge {
    pub fn from_bytes(data: &[u8]) -> Result<Cartridge, CartridgeError> {
        let header = Header::parse(data)?;

        if data.len() != header.rom_size.bytes() {
            return Err(CartridgeError::LengthError {
                expected: header.rom_size.bytes(),
                actual: data.len(),
            });
        }

        let (mapper, ram): (Mapper, Box<[u8]>) = match header.kind {
            CartridgeKind::RomOnly => (Mapper::RomOnly, Box::new([])),
            CartridgeKind::Mbc1 { ram, .. } => {
                let ram = vec![0; ram.bytes()];
                (Mapper::Mbc1(Default::default()), ram.into())
            }
            CartridgeKind::Mbc2 { .. } => {
                let ram = [0; 512];
                (Mapper::Mbc2(Default::default()), ram.into())
            }
            CartridgeKind::Mbc3 { ram, timer, .. } => {
                let ram = vec![0; ram.bytes()];
                (Mapper::Mbc3(Mbc3::new(timer)), ram.into())
            }
            CartridgeKind::Mbc5 { ram, .. } => {
                let ram = vec![0; ram.bytes()];
                (Mapper::Mbc5(Default::default()), ram.into())
            }
        };

        let bytes = data.into();

        Ok(Cartridge {
            bytes,
            header,
            mapper,
            ram,
            ram_writes: 0,
        })
    }

    pub fn from_filepath(path: impl AsRef<Path>) -> Result<Cartridge, CartridgeError> {
        let path = path.as_ref();
        let mut f = File::open(path).map_err(|err| CartridgeError::from_file_read(err, path))?;
        let mut data = Vec::with_capacity(CARTRIDGE_SIZE);
        f.read_to_end(&mut data)
            .map_err(|err| CartridgeError::from_file_read(err, path))?;

        Self::from_bytes(&data)
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x000..0x8000 => self.bytes[self.mapper.rom_offset(addr, self.header.rom_size.banks())],
            0xA000..0xC000 => self.mapper.read_ram(addr, &self.ram),
            _ => 0xFF,
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..0x8000 => self.mapper.write(addr, value),
            0xA000..0xC000 => {
                let written = self.mapper.write_ram(addr, value, &mut self.ram);
                if written {
                    self.ram_writes += 1;
                }
            }
            _ => {}
        }
    }

    pub fn rom(&self) -> &[u8] {
        &self.bytes
    }

    pub fn has_battery(&self) -> bool {
        match self.header.kind {
            CartridgeKind::RomOnly => false,
            CartridgeKind::Mbc1 { battery, .. } => battery,
            CartridgeKind::Mbc2 { battery } => battery,
            CartridgeKind::Mbc3 { battery, .. } => battery,
            CartridgeKind::Mbc5 { battery, .. } => battery,
        }
    }

    pub fn ram(&self) -> &[u8] {
        &self.ram
    }

    pub fn load_ram(&mut self, ram: &[u8]) -> Result<(), RamLengthError> {
        let expected_size = match self.header.kind {
            CartridgeKind::RomOnly => 0,
            CartridgeKind::Mbc1 { ram, .. } => ram.bytes(),
            CartridgeKind::Mbc2 { .. } => 512,
            CartridgeKind::Mbc3 { ram, .. } => ram.bytes(),
            CartridgeKind::Mbc5 { ram, .. } => ram.bytes(),
        };

        if ram.len() != expected_size {
            return Err(RamLengthError {
                expected: expected_size,
                actual: ram.len(),
            });
        }

        self.ram = if let CartridgeKind::Mbc2 { .. } = self.header.kind {
            ram.iter().map(|byte| byte & 0x0F).collect()
        } else {
            ram.into()
        };
        Ok(())
    }

    pub fn ram_writes(&self) -> u64 {
        self.ram_writes
    }

    pub fn ram_len(&self) -> usize {
        match self.header.kind {
            CartridgeKind::RomOnly => 0,
            CartridgeKind::Mbc1 { ram, .. } => ram.bytes(),
            CartridgeKind::Mbc2 { .. } => 512,
            CartridgeKind::Mbc3 { ram, .. } => ram.bytes(),
            CartridgeKind::Mbc5 { ram, .. } => ram.bytes(),
        }
    }

    pub(crate) fn advance_mcycle(&mut self) {
        self.mapper.tick();
    }

    pub fn clock(&self) -> Option<ClockState> {
        self.mapper.clock_state()
    }

    pub fn load_clock(&mut self, clock: ClockState) -> Result<(), NoClockError> {
        self.mapper.load_clock(clock)
    }

    pub fn advance_clock(&mut self, seconds: u64) {
        self.mapper.advance_clock(seconds);
    }
}

#[cfg(test)]
mod tests;
