use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::mpsc::Sender,
    thread,
    time::{Duration, Instant},
};

use gameboy_emu::memory::{CartridgeError, Header};

const MAX_DEPTH: usize = 8;
pub const MAX_ENTRIES: usize = 10_000;

fn is_rom(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("gb") || e.eq_ignore_ascii_case("gbc"))
}

/// `None`: not a Game Boy ROM (too short, or a bad checksum), so not listed.
fn check(path: &Path) -> Option<Option<Unplayable>> {
    let unreadable = Some(Some(Unplayable::Unreadable));
    let Ok(mut file) = File::open(path) else {
        return unreadable;
    };
    let mut header = Vec::with_capacity(0x150);
    let read = (&mut file).take(0x150).read_to_end(&mut header);
    let (Ok(_), Ok(metadata)) = (read, file.metadata()) else {
        return unreadable;
    };

    match Header::parse(&header) {
        Ok(h) if h.rom_size.bytes() as u64 == metadata.len() => Some(None),
        Ok(_) => Some(Some(Unplayable::SizeMismatch)),
        Err(CartridgeError::IncompleteHeader { .. } | CartridgeError::ChecksumFailure { .. }) => {
            None
        }
        Err(CartridgeError::GBCUnsupported) => Some(Some(Unplayable::ColorOnly)),
        Err(CartridgeError::UnsupportedCartridgeType { code }) => {
            Some(Some(Unplayable::UnsupportedType(code)))
        }
        Err(_) => Some(Some(Unplayable::InvalidHeader)),
    }
}

struct Walk<'a> {
    root: &'a Path,
    entries: usize,
    games: Vec<Game>,
    skipped: Vec<PathBuf>,
}

impl Walk<'_> {
    fn folder(&mut self, path: &Path, depth: usize) -> io::Result<bool> {
        for entry in fs::read_dir(path)? {
            self.entries += 1;
            if self.entries > MAX_ENTRIES {
                return Ok(true);
            }

            let entry = entry?;
            let path = entry.path();
            let file_type = entry.file_type()?; // Faster than path.is_dir() (avoids extra syscall)

            if file_type.is_dir() && depth <= MAX_DEPTH {
                match self.folder(&path, depth + 1) {
                    Ok(true) => return Ok(true),
                    Ok(false) => {}
                    Err(_) => self.skipped.push(path),
                }
            } else if file_type.is_file() && is_rom(&path) {
                let Some(unplayable) = check(&path) else {
                    continue;
                };

                let name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy())
                    .unwrap_or_default()
                    .to_string();
                let folder = path
                    .parent()
                    .and_then(|p| p.strip_prefix(self.root).ok())
                    .filter(|f| !f.as_os_str().is_empty())
                    .map(Path::to_path_buf);

                let game = Game {
                    path,
                    name,
                    unplayable,
                    folder,
                };

                self.games.push(game);
            }
        }

        Ok(false)
    }
}

pub(super) fn scan(path: &Path) -> io::Result<Scan> {
    let mut walk = Walk {
        root: path,
        entries: 0,
        games: Vec::new(),
        skipped: Vec::new(),
    };

    let stopped = walk.folder(path, 1)?;

    walk.games.sort_by_cached_key(|g| {
        (
            g.name.to_lowercase(),
            g.folder
                .as_ref()
                .map(|f| f.to_string_lossy().to_lowercase()),
            g.path.extension().map(|e| e.to_ascii_lowercase()),
            g.path.clone(),
        )
    });

    if let Some(first) = walk.skipped.first() {
        log::warn!(
            "Skipped {} unreadable folders, the first {}",
            walk.skipped.len(),
            first.display()
        );
    }

    Ok(Scan {
        games: walk.games,
        skipped: walk.skipped,
        stopped,
    })
}

/// Scans `folder` on a thread of its own, which sends one `ScanDone` and ends.
pub(super) fn spawn_scan(
    id: u64,
    folder: PathBuf,
    sender: Sender<ScanDone>,
    wake: impl FnOnce() + Send + 'static,
) {
    thread::spawn(move || {
        let start = Instant::now();
        let result = scan(&folder);
        let took = start.elapsed();

        // An error only means nobody is listening any more (the app is closing)
        let _ = sender.send(ScanDone {
            id,
            folder,
            result,
            took,
        });

        wake();
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unplayable {
    ColorOnly,
    UnsupportedType(u8),
    InvalidHeader,
    SizeMismatch,
    Unreadable,
}

impl std::fmt::Display for Unplayable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unplayable::ColorOnly => write!(f, "Game Boy Color only"),
            Unplayable::UnsupportedType(t) => write!(f, "Unsupported cartridge (type 0x{t:02X})"),
            Unplayable::InvalidHeader => write!(f, "Invalid cartridge header"),
            Unplayable::SizeMismatch => write!(f, "File size doesn't match its header"),
            Unplayable::Unreadable => write!(f, "Could not be read"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Game {
    pub(super) path: PathBuf,
    pub(super) name: String,
    pub(super) folder: Option<PathBuf>,
    pub(super) unplayable: Option<Unplayable>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Scan {
    pub(super) games: Vec<Game>,
    pub(super) skipped: Vec<PathBuf>,
    pub(super) stopped: bool,
}

/// A scan that finished on its own thread.
#[derive(Debug)]
pub(super) struct ScanDone {
    pub(super) id: u64,
    pub(super) folder: PathBuf,
    pub(super) result: io::Result<Scan>,
    pub(super) took: Duration,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) enum Library {
    #[default]
    NoFolder,
    Missing(PathBuf),
    Scanned {
        folder: PathBuf,
        games: Vec<Game>,
    },
}

#[cfg(test)]
mod tests;
