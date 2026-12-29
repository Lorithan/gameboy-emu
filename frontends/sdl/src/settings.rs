use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

use gameboy_emu::memory::Button;
use serde::{Deserialize, Serialize};

use crate::{
    audio::{MAX_VOLUME, gain},
    bindings::Bindings,
    hotkeys::step_volume,
    input::Control,
    saves::write_save,
};

/// The names of the Game Boy's buttons in the `[bindings]` table, in the
/// order they are written.
const BUTTON_NAMES: [(Button, &str); 8] = [
    (Button::A, "a"),
    (Button::B, "b"),
    (Button::Start, "start"),
    (Button::Select, "select"),
    (Button::Up, "up"),
    (Button::Down, "down"),
    (Button::Left, "left"),
    (Button::Right, "right"),
];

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

pub const ALL_THEMES: [(Theme, &str); 3] = [
    (Theme::System, "System"),
    (Theme::Light, "Light"),
    (Theme::Dark, "Dark"),
];

pub const ALL_PALETTES: [(Palette, &str); 2] = [(Palette::Grey, "Grey"), (Palette::Green, "Green")];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Palette {
    #[default]
    #[serde(alias = "gray")]
    Grey,
    Green,
}

impl Theme {
    pub fn is_dark(self, system: sdl3::video::SystemTheme) -> bool {
        match self {
            Theme::Light => false,
            Theme::Dark => true,
            Theme::System => matches!(system, sdl3::video::SystemTheme::Dark),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct RawSettings {
    volume: i64,
    muted: bool,
    fullscreen: bool,
    scale: Option<toml::Value>,
    theme: Option<toml::Value>,
    palette: Option<toml::Value>,

    library: Option<toml::Value>,

    bindings: Option<toml::Value>,

    #[serde(flatten)]
    unknown_keys: toml::Table,
}

impl Default for RawSettings {
    fn default() -> Self {
        Self {
            volume: i64::from(MAX_VOLUME),
            muted: false,
            fullscreen: false,
            scale: None,
            bindings: Default::default(),
            library: None,
            theme: Default::default(),
            palette: Default::default(),
            unknown_keys: Default::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub volume: u8,
    pub muted: bool,
    pub fullscreen: bool,
    pub theme: Theme,
    pub palette: Palette,
    pub scale: u8,

    /// Written by hand in `to_text`; left out if not UTF-8
    #[serde(skip)]
    pub library: Option<PathBuf>,

    /// Written by hand in `to_text`, with the invalid table if there is one.
    #[serde(skip)]
    pub bindings: Bindings,
    /// A `[bindings]` table that was refused, kept to be written back as it was.
    #[serde(skip)]
    invalid_bindings: Option<toml::Value>,

    #[serde(flatten)]
    unknown_keys: toml::Table,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: MAX_VOLUME, // FULL VOLUME BABY
            muted: false,
            fullscreen: false,
            bindings: Default::default(),
            theme: Theme::System,
            palette: Palette::Grey,
            scale: 4,
            library: None,
            invalid_bindings: None,
            unknown_keys: Default::default(),
        }
    }
}

impl Settings {
    fn parse(text: &str) -> Result<(Settings, Option<String>), ParseError> {
        let mut notices = Vec::new();
        let mut settings: RawSettings = toml::from_str(text)?;

        if settings.volume > i64::from(MAX_VOLUME) || settings.volume < 0 {
            let volume = settings.volume;
            settings.volume = i64::from(Settings::default().volume);

            notices.push(format!(
                "volume cannot exceed bounds 0-{MAX_VOLUME}, found: {volume}",
            ));
        }

        let scale = match settings.scale {
            None => Settings::default().scale,
            Some(value) => match value.as_integer() {
                Some(n @ 2..=10) => n as u8,
                _ => {
                    notices.push(format!(
                        "scale: {value} is not a whole number from 2 to 10; using 4"
                    ));
                    Settings::default().scale
                }
            },
        };

        let mut invalid_bindings = None;
        let bindings = match settings.bindings {
            None => Bindings::default(),
            Some(value) => match read_bindings(&value) {
                Ok(bindings) => bindings,
                Err(e) => {
                    notices.push(format!("bindings: {e}; using the default layout"));
                    invalid_bindings = Some(value);
                    Bindings::default()
                }
            },
        };

        let theme = match settings.theme {
            Some(theme) => match Theme::deserialize(theme.clone()) {
                Ok(theme) => theme,
                Err(_) => {
                    notices.push(format!(
                        "theme: {} is not \"system\", \"light\" or \"dark\"; using \"system\"",
                        theme
                    ));
                    Theme::System
                }
            },
            None => Theme::System,
        };

        let palette = match settings.palette {
            Some(palette) => match Palette::deserialize(palette.clone()) {
                Ok(palette) => palette,
                Err(_) => {
                    notices.push(format!(
                        "palette: {} is not \"grey\" or \"green\"; using \"grey\"",
                        palette
                    ));
                    Palette::Grey
                }
            },
            None => Palette::Grey,
        };

        let library = match settings.library {
            None => None,
            Some(toml::Value::String(folder)) => Some(PathBuf::from(folder)),
            Some(value) => {
                notices.push(format!(
                    "library: {value} is not a folder path; using no folder"
                ));
                None
            }
        };

        let setting = Settings {
            volume: settings.volume as u8,
            muted: settings.muted,
            fullscreen: settings.fullscreen,
            bindings,
            theme,
            palette,
            scale,
            library,
            invalid_bindings,
            unknown_keys: settings.unknown_keys,
        };

        let notice = if notices.is_empty() {
            None
        } else {
            Some(notices.join("\n"))
        };

        Ok((setting, notice))
    }

    fn to_text(&self) -> String {
        let mut table = toml::Table::try_from(self).expect("settings are a table");
        let bindings = match &self.invalid_bindings {
            Some(invalid) => invalid.clone(),
            None => write_bindings(&self.bindings),
        };
        table.insert(String::from("bindings"), bindings);
        if let Some(folder) = self.library.as_deref().and_then(Path::to_str) {
            table.insert(
                String::from("library"),
                toml::Value::String(folder.to_owned()),
            );
        }
        toml::to_string(&table).expect("a table always serializes")
    }

    pub fn gain(&self) -> f32 {
        gain(self.volume, self.muted)
    }

    pub fn step_volume(&mut self, up: bool) -> String {
        self.muted = false;

        self.volume = step_volume(self.volume, up);

        format!("Volume {}%", self.volume)
    }

    pub fn toggle_mute(&mut self) -> String {
        self.muted.toggle();

        match self.muted {
            true => String::from("Muted"),
            false => String::from("Sound on"),
        }
    }

    pub fn apply(&mut self, change: SettingChange) {
        match change {
            SettingChange::Volume(volume) => {
                self.muted = false;
                self.volume = volume.min(MAX_VOLUME);
            }
            SettingChange::Muted(muted) => self.muted = muted,
            SettingChange::Fullscreen(fullscreen) => self.fullscreen = fullscreen,
            SettingChange::Theme(theme) => self.theme = theme,
            SettingChange::Palette(palette) => self.palette = palette,
            SettingChange::Scale(scale) => self.scale = scale,
        }
    }

    pub fn set_bindings(&mut self, bindings: Bindings) {
        self.bindings = bindings;
        self.invalid_bindings = None;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingChange {
    Volume(u8),
    Muted(bool),
    Fullscreen(bool),
    Theme(Theme),
    Palette(Palette),
    Scale(u8),
}

pub fn load(file_path: impl AsRef<Path>) -> (Settings, Option<String>) {
    let path = file_path.as_ref();
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            log::info!("no settings at {}; using the defaults", path.display());
            return (Settings::default(), None);
        }
        Err(e) => return (Settings::default(), Some(format!("{e}"))),
    };

    let mut text = String::new();
    if let Err(e) = file.read_to_string(&mut text) {
        return (Settings::default(), Some(format!("{e}")));
    }

    match Settings::parse(&text) {
        Ok(settings) => {
            log::info!("settings read from {}", path.display());
            settings
        }
        Err(e) => (Settings::default(), Some(format!("{e}"))),
    }
}

pub fn save(path: impl AsRef<Path>, settings: &Settings) -> std::io::Result<()> {
    write_save(path.as_ref(), settings.to_text().as_bytes())
}

/// Reads a `[bindings]` table. A button left out keeps its default controls,
/// except any the table binds elsewhere.
fn read_bindings(value: &toml::Value) -> Result<Bindings, String> {
    let table: HashMap<String, Vec<String>> =
        value.clone().try_into().map_err(|e| e.to_string())?;

    let mut given = Vec::new();
    for (name, names) in table {
        let button = BUTTON_NAMES
            .iter()
            .find(|(_, n)| *n == name)
            .map(|(button, _)| *button)
            .ok_or_else(|| format!("unknown button \"{name}\""))?;
        let controls = names
            .iter()
            .map(|name| name.parse::<Control>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        given.push((button, controls));
    }

    let used: HashSet<Control> = given
        .iter()
        .flat_map(|(_, controls)| controls.iter().copied())
        .collect();
    let defaults = Bindings::default();
    for (button, _) in BUTTON_NAMES {
        if !given.iter().any(|(b, _)| *b == button) {
            let kept = defaults
                .controls(button)
                .iter()
                .copied()
                .filter(|control| !used.contains(control))
                .collect();
            given.push((button, kept));
        }
    }

    Bindings::new(given).map_err(|e| e.to_string())
}

/// The `[bindings]` table for a layout: all eight buttons, each with its
/// controls by name.
fn write_bindings(bindings: &Bindings) -> toml::Value {
    let table: toml::Table = BUTTON_NAMES
        .iter()
        .map(|&(button, name)| {
            let controls = bindings
                .controls(button)
                .iter()
                .map(|control| toml::Value::String(control.to_string()))
                .collect();
            (name.to_string(), toml::Value::Array(controls))
        })
        .collect();
    toml::Value::Table(table)
}

#[cfg(test)]
mod tests;
