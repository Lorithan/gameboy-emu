use std::{
    io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub enum CartridgeError {
    IncompleteHeader {
        minimum: usize,
        actual: usize,
    },
    ChecksumFailure {
        expected: u8,
        actual: u8,
    },
    LengthError {
        expected: usize,
        actual: usize,
    },
    GBCUnsupported,
    FileIO {
        err: io::Error,
        path: PathBuf,
    },
    InvalidHeaderCombination {
        cartridge_type: u8,
        rom_size: u8,
        ram_size: u8,
    },
    UnsupportedCartridgeType {
        code: u8,
    },
    UnsupportedRomSize {
        code: u8,
    },
    UnsupportedRamSize {
        code: u8,
    },
}

impl CartridgeError {
    pub(super) fn from_file_read(value: io::Error, path: &Path) -> Self {
        CartridgeError::FileIO {
            err: value,
            path: path.to_path_buf(),
        }
    }
}

impl std::fmt::Display for CartridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CartridgeError::IncompleteHeader { minimum, actual } => write!(
                f,
                "expected header minimum: {minimum} bytes, actual size: {actual} bytes"
            ),
            CartridgeError::ChecksumFailure { expected, actual } => write!(
                f,
                "checksum failure, expected: {expected}, actual: {actual}"
            ),
            CartridgeError::LengthError { expected, actual } => write!(
                f,
                "expected length: {expected} bytes, actual length: {actual} bytes"
            ),
            CartridgeError::GBCUnsupported => write!(f, "gameboy color currently unsupported"),
            CartridgeError::InvalidHeaderCombination {
                cartridge_type: kind,
                rom_size,
                ram_size,
            } => {
                write!(
                    f,
                    "invalid cartridge. kind: 0x{kind:02X}, rom: 0x{rom_size:02X}, ram: 0x{ram_size:02X}"
                )
            }
            CartridgeError::UnsupportedCartridgeType { code: value } => {
                write!(f, "unsupported cartridge type: {value:02X}")
            }
            CartridgeError::UnsupportedRamSize { code: value } => {
                write!(f, "unsupported ram size byte: {value:02X}")
            }
            CartridgeError::UnsupportedRomSize { code: value } => {
                write!(f, "unsupported rom size byte: {value:02X}")
            }
            CartridgeError::FileIO { path, .. } => {
                write!(f, "could not read cartridge at {}", path.to_string_lossy())
            }
        }
    }
}

impl std::error::Error for CartridgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        if let CartridgeError::FileIO { err, .. } = self {
            Some(err)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RamLengthError {
    pub actual: usize,
    pub expected: usize,
}

impl std::fmt::Display for RamLengthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "could not load ram due to mismatch size. expected: {} bytes, received: {} bytes",
            self.expected, self.actual
        )
    }
}

impl std::error::Error for RamLengthError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoClockError;

impl std::fmt::Display for NoClockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "cartridge does not have a clock")
    }
}

impl std::error::Error for NoClockError {}
