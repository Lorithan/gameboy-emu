use crate::memory::CartridgeError;

pub const KIB: usize = 1024;
pub const MIB: usize = KIB * KIB;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CgbSupport {
    DmgOnly,
    CgbCompatible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RamSize {
    None,
    Kib8,
    Kib32,
    Kib64,
    Kib128,
}

impl RamSize {
    pub fn from_code(value: u8) -> Result<Self, CartridgeError> {
        match value {
            0x00 => Ok(RamSize::None),
            0x02 => Ok(RamSize::Kib8),
            0x03 => Ok(RamSize::Kib32),
            0x04 => Ok(RamSize::Kib128),
            0x05 => Ok(RamSize::Kib64),
            _ => Err(CartridgeError::UnsupportedRamSize { code: value }),
        }
    }

    pub fn bytes(&self) -> usize {
        match self {
            RamSize::None => 0,
            RamSize::Kib8 => 8 * KIB,
            RamSize::Kib32 => 32 * KIB,
            RamSize::Kib64 => 64 * KIB,
            RamSize::Kib128 => 128 * KIB,
        }
    }

    fn code(&self) -> u8 {
        match self {
            RamSize::None => 0,
            RamSize::Kib8 => 2,
            RamSize::Kib32 => 3,
            RamSize::Kib64 => 5,
            RamSize::Kib128 => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RomSize {
    Kib32,
    Kib64,
    Kib128,
    Kib256,
    Kib512,
    Mib1,
    Mib2,
    Mib4,
    Mib8,
}

impl RomSize {
    pub fn from_code(value: u8) -> Result<Self, CartridgeError> {
        match value {
            0x00 => Ok(RomSize::Kib32),
            0x01 => Ok(RomSize::Kib64),
            0x02 => Ok(RomSize::Kib128),
            0x03 => Ok(RomSize::Kib256),
            0x04 => Ok(RomSize::Kib512),
            0x05 => Ok(RomSize::Mib1),
            0x06 => Ok(RomSize::Mib2),
            0x07 => Ok(RomSize::Mib4),
            0x08 => Ok(RomSize::Mib8),
            _ => Err(CartridgeError::UnsupportedRomSize { code: value }),
        }
    }

    pub fn banks(&self) -> usize {
        match self {
            RomSize::Kib32 => 2,
            RomSize::Kib64 => 4,
            RomSize::Kib128 => 8,
            RomSize::Kib256 => 16,
            RomSize::Kib512 => 32,
            RomSize::Mib1 => 64,
            RomSize::Mib2 => 128,
            RomSize::Mib4 => 256,
            RomSize::Mib8 => 512,
        }
    }

    pub fn bytes(&self) -> usize {
        match self {
            RomSize::Kib32 => 32 * KIB,
            RomSize::Kib64 => 64 * KIB,
            RomSize::Kib128 => 128 * KIB,
            RomSize::Kib256 => 256 * KIB,
            RomSize::Kib512 => 512 * KIB,
            RomSize::Mib1 => MIB,
            RomSize::Mib2 => 2 * MIB,
            RomSize::Mib4 => 4 * MIB,
            RomSize::Mib8 => 8 * MIB,
        }
    }

    fn code(&self) -> u8 {
        match self {
            RomSize::Kib32 => 0,
            RomSize::Kib64 => 1,
            RomSize::Kib128 => 2,
            RomSize::Kib256 => 3,
            RomSize::Kib512 => 4,
            RomSize::Mib1 => 5,
            RomSize::Mib2 => 6,
            RomSize::Mib4 => 7,
            RomSize::Mib8 => 8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartridgeKind {
    RomOnly,
    Mbc1 {
        ram: RamSize,
        battery: bool,
    },
    Mbc2 {
        battery: bool,
    },
    Mbc3 {
        ram: RamSize,
        battery: bool,
        timer: bool,
    },
    Mbc5 {
        ram: RamSize,
        battery: bool,
    },
}

impl CartridgeKind {
    fn new(type_code: u8, rom: RomSize, ram: RamSize) -> Result<Self, CartridgeError> {
        let invalid_header = Err(CartridgeError::InvalidHeaderCombination {
            cartridge_type: type_code,
            rom_size: rom.code(),
            ram_size: ram.code(),
        });

        // Roms greater than 2 MiB only valid on MBC5
        if matches!(type_code, 0x00..=0x03 | 0x0F..=0x13) && rom > RomSize::Mib2 {
            return invalid_header;
        }

        match (type_code, ram) {
            (0x00, RamSize::None) if rom == RomSize::Kib32 => Ok(CartridgeKind::RomOnly),
            (0x01, RamSize::None) => Ok(CartridgeKind::Mbc1 {
                ram,
                battery: false,
            }),
            (0x02, RamSize::Kib8) => Ok(CartridgeKind::Mbc1 {
                ram,
                battery: false,
            }),
            (0x03, RamSize::Kib8) => Ok(CartridgeKind::Mbc1 { ram, battery: true }),
            (0x02, RamSize::Kib32) if rom <= RomSize::Kib512 => Ok(CartridgeKind::Mbc1 {
                ram,
                battery: false,
            }),
            (0x03, RamSize::Kib32) if rom <= RomSize::Kib512 => {
                Ok(CartridgeKind::Mbc1 { ram, battery: true })
            }
            (0x00..=0x03, _) => invalid_header,
            (0x05, RamSize::None) if rom < RomSize::Kib512 => {
                Ok(CartridgeKind::Mbc2 { battery: false })
            }
            (0x06, RamSize::None) if rom < RomSize::Kib512 => {
                Ok(CartridgeKind::Mbc2 { battery: true })
            }
            (0x05 | 0x06, _) => invalid_header,
            (0x0F, RamSize::None) => Ok(CartridgeKind::Mbc3 {
                ram,
                battery: true,
                timer: true,
            }),
            (0x10, RamSize::Kib8 | RamSize::Kib32) => Ok(CartridgeKind::Mbc3 {
                ram,
                battery: true,
                timer: true,
            }),
            (0x11, RamSize::None) => Ok(CartridgeKind::Mbc3 {
                ram,
                battery: false,
                timer: false,
            }),
            (0x12, RamSize::Kib8 | RamSize::Kib32) => Ok(CartridgeKind::Mbc3 {
                ram,
                battery: false,
                timer: false,
            }),
            (0x13, RamSize::Kib8 | RamSize::Kib32) => Ok(CartridgeKind::Mbc3 {
                ram,
                battery: true,
                timer: false,
            }),
            (0x0F..=0x13, _) => invalid_header,
            (0x19, RamSize::None) => Ok(CartridgeKind::Mbc5 {
                ram,
                battery: false,
            }),
            (0x1A | 0x1B, RamSize::None) => invalid_header,
            (0x1A, _) => Ok(CartridgeKind::Mbc5 {
                ram,
                battery: false,
            }),
            (0x1B, _) => Ok(CartridgeKind::Mbc5 { ram, battery: true }),
            (0x19..=0x1B, _) => invalid_header,
            (code, _) => Err(CartridgeError::UnsupportedCartridgeType { code }),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Header {
    pub title: Option<String>,
    pub cgb: CgbSupport,
    pub kind: CartridgeKind,
    pub rom_size: RomSize,
}

impl Header {
    const TITLE_START_BYTE: usize = 0x0134;
    const CGB_FLAG_BYTE: usize = 0x0143;
    const CARTRIDGE_TYPE_BYTE: usize = 0x0147;
    const ROM_SIZE_BYTE: usize = 0x0148;
    const RAM_SIZE_BYTE: usize = 0x0149;

    pub fn parse(data: &[u8]) -> Result<Self, CartridgeError> {
        if data.len() < 0x0150 {
            return Err(CartridgeError::IncompleteHeader {
                minimum: 0x0150,
                actual: data.len(),
            });
        }

        let mut checksum = 0u8;
        for byte in data[0x0134..=0x014C].iter() {
            checksum = checksum.wrapping_sub(*byte).wrapping_sub(1);
        }

        if data[0x014D] != checksum {
            return Err(CartridgeError::ChecksumFailure {
                expected: checksum,
                actual: data[0x014D],
            });
        }

        let rom_size = RomSize::from_code(data[Self::ROM_SIZE_BYTE])?;
        let ram = RamSize::from_code(data[Self::RAM_SIZE_BYTE])?;
        let cgb = match data[Self::CGB_FLAG_BYTE] {
            byte if byte & (1 << 7) == 0 => CgbSupport::DmgOnly,
            0x80 => CgbSupport::CgbCompatible,
            _ => Err(CartridgeError::GBCUnsupported)?,
        };

        let title_end = if cgb == CgbSupport::DmgOnly {
            0x0143
        } else {
            0x0142
        };
        let title = parse_title(&data[Self::TITLE_START_BYTE..=title_end]);

        let kind_byte = data[Self::CARTRIDGE_TYPE_BYTE];

        let kind = CartridgeKind::new(kind_byte, rom_size, ram)?;

        Ok(Header {
            title,
            cgb,
            kind,
            rom_size,
        })
    }
}

/// `field` is 0134-0143 (16 bytes), or 0134-0142 when 0143 is a CGB flag.
fn parse_title(field: &[u8]) -> Option<String> {
    // The title ends at the first 00; whatever follows is padding.
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    let text = &field[..end];

    // Any unprintable byte before the padding means this isn't a title.
    if !text.iter().all(|b| (0x20..=0x7E).contains(b)) {
        return None;
    }

    let title: String = text.iter().map(|&b| char::from(b)).collect();
    let title = title.trim_end_matches(' ');
    (!title.is_empty()).then(|| title.to_owned())
}
