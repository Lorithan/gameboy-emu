use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use gameboy_emu::memory::{Cartridge, ClockFooter, RamLengthError};

const QUIET: Duration = Duration::from_secs(2);
const MAX_DELAY: Duration = Duration::from_secs(10);
const RETRY: Duration = Duration::from_secs(10);

pub fn save_path(rom: &Path) -> PathBuf {
    rom.with_extension("sav")
}

pub fn temp_path(save: &Path) -> PathBuf {
    save.with_added_extension("tmp")
}

pub fn write_save(save_path: &Path, data: &[u8]) -> std::io::Result<()> {
    let temp_path = temp_path(save_path);

    let result: std::io::Result<()> = (|| {
        let mut file = File::create(&temp_path)?;
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, save_path)?;

        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }

    result
}

#[derive(Debug)]
pub struct Autosave {
    seen: u64,
    saved: u64,
    last_change: Option<Instant>,
    first_change: Option<Instant>,
    retry_at: Option<Instant>,
}

impl Autosave {
    pub fn new(writes: u64) -> Self {
        Self {
            seen: writes,
            saved: writes,
            last_change: None,
            first_change: None,
            retry_at: None,
        }
    }

    pub fn observe(&mut self, writes: u64, now: Instant) {
        if writes != self.seen {
            self.seen = writes;
            self.last_change = Some(now);
            if self.first_change.is_none() {
                self.first_change = Some(now);
            }
        }
    }

    pub fn due(&self, now: Instant) -> bool {
        if self.seen == self.saved {
            return false;
        }

        if let Some(time) = self.retry_at {
            return now >= time;
        }

        let quiet = self.last_change.is_some_and(|t| now >= t + QUIET);
        let capped = self.first_change.is_some_and(|t| now >= t + MAX_DELAY);

        quiet || capped
    }

    pub fn saved(&mut self) {
        self.saved = self.seen;
        self.first_change = None;
        self.retry_at = None;
    }

    pub fn failed(&mut self, now: Instant) {
        self.retry_at = Some(now + RETRY);
    }

    pub fn unsaved(&self) -> bool {
        self.saved != self.seen
    }
}

#[derive(Debug)]
pub enum OpenError {
    WrongSize(RamLengthError),
    Unreadable(std::io::Error),
}

impl From<std::io::Error> for OpenError {
    fn from(value: std::io::Error) -> Self {
        Self::Unreadable(value)
    }
}

impl From<RamLengthError> for OpenError {
    fn from(value: RamLengthError) -> Self {
        Self::WrongSize(value)
    }
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenError::WrongSize(err) => write!(
                f,
                "could not load save file into cartridge due to mismatch size. expected: {} bytes, found: {} bytes",
                err.expected, err.actual
            ),
            OpenError::Unreadable(e) => write!(f, "io error reading save file: {e}"),
        }
    }
}

impl std::error::Error for OpenError {}

#[derive(Debug)]
pub struct SaveFile {
    path: PathBuf,
    autosave: Autosave,
    footer_timestamp: Option<u64>,
    has_clock: bool,
}

impl SaveFile {
    pub fn open(rom_path: &Path, cartridge: &mut Cartridge) -> Result<Option<Self>, OpenError> {
        if !cartridge.has_battery() {
            return Ok(None);
        }

        let ram_len = cartridge.ram_len();
        let has_clock = cartridge.clock().is_some();
        let mut footer_timestamp = None;

        let save_path = save_path(rom_path);

        match fs::read(&save_path) {
            Ok(data) => {
                log::info!(
                    "reading save {} ({} bytes)",
                    save_path.display(),
                    data.len()
                );
                match (has_clock, data.len().checked_sub(ram_len)) {
                    (_, Some(0)) => cartridge.load_ram(&data)?,
                    (true, Some(ClockFooter::LEN | ClockFooter::LEGACY_LEN)) => {
                        cartridge.load_ram(&data[..ram_len])?;
                        let footer = ClockFooter::from_bytes(&data[ram_len..])
                            .expect("size was already checked, this should be infallible");
                        cartridge
                            .load_clock(footer.state)
                            .expect("this branch only runs for a cartridge with a clock");
                        footer_timestamp = Some(footer.timestamp);
                    }
                    (false, _) => {
                        return Err(OpenError::WrongSize(RamLengthError {
                            actual: data.len(),
                            expected: ram_len,
                        }));
                    }
                    (true, _) => {
                        return Err(OpenError::WrongSize(RamLengthError {
                            actual: data.len(),
                            expected: ram_len + ClockFooter::LEN,
                        }));
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                log::info!("no save yet at {}", save_path.display());
            }
            Err(e) => {
                return Err(OpenError::Unreadable(e));
            }
        }

        Ok(Some(Self {
            path: save_path,
            autosave: Autosave::new(cartridge.ram_writes()),
            footer_timestamp,
            has_clock,
        }))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn flush(&mut self, cartridge: &Cartridge, wall: SystemTime) -> std::io::Result<()> {
        self.autosave
            .observe(cartridge.ram_writes(), Instant::now());
        if self.autosave.unsaved() || self.has_clock {
            let save_data = cartridge_to_bytes(cartridge, &wall);
            write_save(&self.path, &save_data)?;
            self.autosave.saved();
        }
        Ok(())
    }

    pub fn tick(
        &mut self,
        cartridge: &Cartridge,
        now: Instant,
        wall: SystemTime,
    ) -> std::io::Result<bool> {
        self.autosave.observe(cartridge.ram_writes(), now);

        if self.autosave.due(now) {
            let save_data = cartridge_to_bytes(cartridge, &wall);
            match write_save(&self.path, &save_data) {
                Ok(_) => {
                    self.autosave.saved();
                    Ok(true)
                }
                Err(err) => {
                    self.autosave.failed(now);
                    Err(err)
                }
            }
        } else {
            Ok(false)
        }
    }

    pub fn footer_timestamp(&self) -> Option<u64> {
        self.footer_timestamp
    }
}

fn cartridge_to_bytes(cartridge: &Cartridge, wall: &SystemTime) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(cartridge.ram_len() + 48);
    bytes.extend_from_slice(cartridge.ram());

    if let Some(state) = cartridge.clock() {
        let timestamp = wall
            .duration_since(UNIX_EPOCH)
            .map_or(0u64, |time| time.as_secs());
        bytes.extend_from_slice(&ClockFooter { state, timestamp }.to_bytes());
    }

    bytes
}

#[cfg(test)]
mod tests;
