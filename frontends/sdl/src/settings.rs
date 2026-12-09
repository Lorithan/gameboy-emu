use std::{fs::File, io::Read, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    audio::{MAX_VOLUME, gain},
    saves::write_save,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParseError {
    TomlError(toml::de::Error),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::TomlError(e) => {
                let error_string = e.to_string();
                write!(
                    f,
                    "error parsing 'settings.toml': {}",
                    error_string.lines().next().unwrap_or_default()
                )
            }
        }
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ParseError::TomlError(error) => Some(error),
        }
    }
}

impl From<toml::de::Error> for ParseError {
    fn from(value: toml::de::Error) -> Self {
        ParseError::TomlError(value)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct RawSettings {
    volume: i64,
    muted: bool,

    #[serde(flatten)]
    unknown_keys: toml::Table,
}

impl Default for RawSettings {
    fn default() -> Self {
        Self {
            volume: i64::from(MAX_VOLUME),
            muted: false,
            unknown_keys: Default::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub volume: u8,
    pub muted: bool,

    #[serde(flatten)]
    unknown_keys: toml::Table,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: MAX_VOLUME, // FULL VOLUME BABY
            muted: false,
            unknown_keys: Default::default(),
        }
    }
}

impl From<RawSettings> for Settings {
    fn from(value: RawSettings) -> Self {
        Self {
            volume: value.volume as u8,
            muted: value.muted,
            unknown_keys: value.unknown_keys,
        }
    }
}

impl Settings {
    fn parse(text: &str) -> Result<(Settings, Option<String>), ParseError> {
        let mut settings: RawSettings = toml::from_str(text)?;

        if settings.volume > i64::from(MAX_VOLUME) || settings.volume < 0 {
            let volume = settings.volume;
            settings.volume = i64::from(Settings::default().volume);
            return Ok((
                Settings::from(settings),
                Some(format!(
                    "volume cannot exceed bounds 0-{MAX_VOLUME}, found: {volume}",
                )),
            ));
        }

        Ok((Settings::from(settings), None))
    }

    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "called by A9's volume hotkeys (#111)")
    )]
    fn to_text(&self) -> String {
        toml::to_string(self).unwrap()
    }

    pub fn gain(&self) -> f32 {
        gain(self.volume, self.muted)
    }
}

pub fn load(file_path: impl AsRef<Path>) -> (Settings, Option<String>) {
    let mut file = match File::open(file_path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Settings::default(), None),
        Err(e) => return (Settings::default(), Some(format!("{e}"))),
    };

    let mut text = String::new();
    if let Err(e) = file.read_to_string(&mut text) {
        return (Settings::default(), Some(format!("{e}")));
    }

    match Settings::parse(&text) {
        Ok(settings) => settings,
        Err(e) => (Settings::default(), Some(format!("{e}"))),
    }
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "called by A9's volume hotkeys (#111)")
)]
pub fn save(path: impl AsRef<Path>, settings: &Settings) -> std::io::Result<()> {
    write_save(path.as_ref(), settings.to_text().as_bytes())
}

#[cfg(test)]
mod tests;
