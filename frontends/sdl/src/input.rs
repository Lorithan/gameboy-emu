use core::fmt;
use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use gameboy_emu::memory::Button;
use gameboy_emu::system::System;
use sdl3::gamepad;
use sdl3::keyboard::Scancode;

use crate::bindings::Bindings;

const STICK_PRESS: i16 = 16_384;
const STICK_RELEASE: i16 = 13_107;

const ALL_BUTTONS: [Button; 8] = [
    Button::Right,
    Button::Left,
    Button::Up,
    Button::Down,
    Button::A,
    Button::B,
    Button::Start,
    Button::Select,
];

pub const DEFAULT_BINDINGS: [(Scancode, Button); 15] = [
    (Scancode::W, Button::Up),
    (Scancode::A, Button::Left),
    (Scancode::S, Button::Down),
    (Scancode::D, Button::Right),
    (Scancode::Up, Button::Up),
    (Scancode::Left, Button::Left),
    (Scancode::Down, Button::Down),
    (Scancode::Right, Button::Right),
    (Scancode::J, Button::B),
    (Scancode::K, Button::A),
    (Scancode::Z, Button::B),
    (Scancode::X, Button::A),
    (Scancode::Return, Button::Start),
    (Scancode::RShift, Button::Select),
    (Scancode::Backspace, Button::Select),
];

pub const DEFAULT_PAD_BINDINGS: [(gamepad::Button, Button); 8] = [
    (gamepad::Button::DPadDown, Button::Down),
    (gamepad::Button::DPadUp, Button::Up),
    (gamepad::Button::DPadLeft, Button::Left),
    (gamepad::Button::DPadRight, Button::Right),
    (gamepad::Button::Back, Button::Select),
    (gamepad::Button::Start, Button::Start),
    (gamepad::Button::South, Button::B),
    (gamepad::Button::East, Button::A),
];

pub const DEFAULT_STICK_BINDINGS: [(StickDirection, Button); 4] = [
    (StickDirection::Down, Button::Down),
    (StickDirection::Left, Button::Left),
    (StickDirection::Right, Button::Right),
    (StickDirection::Up, Button::Up),
];

/// The position names for pad buttons, as written in settings.toml.
const PAD_NAMES: [(gamepad::Button, &str); 26] = [
    (gamepad::Button::South, "south"),
    (gamepad::Button::East, "east"),
    (gamepad::Button::West, "west"),
    (gamepad::Button::North, "north"),
    (gamepad::Button::Back, "back"),
    (gamepad::Button::Guide, "guide"),
    (gamepad::Button::Start, "start"),
    (gamepad::Button::LeftStick, "left stick"),
    (gamepad::Button::RightStick, "right stick"),
    (gamepad::Button::LeftShoulder, "left shoulder"),
    (gamepad::Button::RightShoulder, "right shoulder"),
    (gamepad::Button::DPadUp, "dpad up"),
    (gamepad::Button::DPadDown, "dpad down"),
    (gamepad::Button::DPadLeft, "dpad left"),
    (gamepad::Button::DPadRight, "dpad right"),
    (gamepad::Button::Misc1, "misc1"),
    (gamepad::Button::Misc2, "misc2"),
    (gamepad::Button::Misc3, "misc3"),
    (gamepad::Button::Misc4, "misc4"),
    (gamepad::Button::Misc5, "misc5"),
    (gamepad::Button::Misc6, "misc6"),
    (gamepad::Button::RightPaddle1, "right paddle1"),
    (gamepad::Button::LeftPaddle1, "left paddle1"),
    (gamepad::Button::RightPaddle2, "right paddle2"),
    (gamepad::Button::LeftPaddle2, "left paddle2"),
    (gamepad::Button::Touchpad, "touchpad"),
];

const STICK_NAMES: [(StickDirection, &str); 4] = [
    (StickDirection::Up, "up"),
    (StickDirection::Down, "down"),
    (StickDirection::Left, "left"),
    (StickDirection::Right, "right"),
];

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
pub enum StickDirection {
    Up,
    Down,
    Left,
    Right,
}

impl std::fmt::Display for StickDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "stick {}", find_name(&STICK_NAMES, self))
    }
}

impl StickDirection {
    fn positive(&self) -> bool {
        match self {
            Self::Down | Self::Right => true,
            Self::Up | Self::Left => false,
        }
    }
}

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl std::fmt::Display for Side {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Side::Left => write!(f, "left"),
            Side::Right => write!(f, "right"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AxisChange {
    pub released: Option<Control>,
    pub pressed: Option<Control>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Stick {
    horizontal: Option<StickDirection>,
    vertical: Option<StickDirection>,
}

impl Stick {
    pub fn motion(&mut self, side: Side, axis: gamepad::Axis, value: i16) -> AxisChange {
        let (old_input, new_input) = match axis {
            gamepad::Axis::LeftX | gamepad::Axis::RightX => {
                let old = self.horizontal;
                let new = if value >= STICK_PRESS {
                    Some(StickDirection::Right)
                } else if value <= -STICK_PRESS {
                    Some(StickDirection::Left)
                } else {
                    None
                };
                (old, new)
            }
            gamepad::Axis::LeftY | gamepad::Axis::RightY => {
                let old = self.vertical;
                let new = if value >= STICK_PRESS {
                    Some(StickDirection::Down)
                } else if value <= -STICK_PRESS {
                    Some(StickDirection::Up)
                } else {
                    None
                };
                (old, new)
            }
            _ => return AxisChange::default(),
        };

        if old_input == new_input {
            return AxisChange::default();
        }

        let released = match old_input {
            Some(direction) => {
                if (direction.positive() && value < STICK_RELEASE)
                    || (!direction.positive() && value > -STICK_RELEASE)
                {
                    old_input
                } else {
                    None
                }
            }
            None => None,
        };

        // Calculate whether to store the new input
        if released.is_some() || old_input.is_none() {
            match axis {
                gamepad::Axis::LeftX | gamepad::Axis::RightX => {
                    self.horizontal = new_input;
                }
                gamepad::Axis::LeftY | gamepad::Axis::RightY => {
                    self.vertical = new_input;
                }
                _ => {}
            }
        }

        AxisChange {
            released: released.map(|dir| Control::Stick(side, dir)),
            pressed: new_input.map(|dir| Control::Stick(side, dir)),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GamepadAxes {
    left: Stick,
    right: Stick,
    left_trigger: bool,
    right_trigger: bool,
}

impl GamepadAxes {
    pub fn motion(&mut self, axis: gamepad::Axis, value: i16) -> AxisChange {
        match axis {
            gamepad::Axis::LeftX | gamepad::Axis::LeftY => {
                self.left.motion(Side::Left, axis, value)
            }
            gamepad::Axis::RightX | gamepad::Axis::RightY => {
                self.right.motion(Side::Right, axis, value)
            }
            gamepad::Axis::TriggerLeft => self.trigger(Side::Left, value),
            gamepad::Axis::TriggerRight => self.trigger(Side::Right, value),
        }
    }

    fn trigger(&mut self, side: Side, value: i16) -> AxisChange {
        let held = match side {
            Side::Left => &mut self.left_trigger,
            Side::Right => &mut self.right_trigger,
        };
        let control = Some(Control::Trigger(side));
        if !*held && value >= STICK_PRESS {
            *held = true;
            AxisChange {
                released: None,
                pressed: control,
            }
        } else if *held && value < STICK_RELEASE {
            *held = false;
            AxisChange {
                released: control,
                pressed: None,
            }
        } else {
            AxisChange::default()
        }
    }
}

/// A control name that isn't a key, pad button or stick direction,
/// holding the name as it was written.
#[derive(Debug, Clone)]
pub struct ControlParseError(String);

impl std::fmt::Display for ControlParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unknown control: \"{}\"", self.0)
    }
}

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Key(Scancode),
    Pad(gamepad::Button),
    Stick(Side, StickDirection),
    Trigger(Side),
}

impl FromStr for Control {
    type Err = ControlParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let unknown = || ControlParseError(s.to_string()); // original text, not lowercased
        let lower = s.to_lowercase();
        let (kind, name) = lower.split_once(':').ok_or_else(unknown)?;

        let control = match kind {
            "key" => Scancode::from_name(name).map(Control::Key),
            "pad" => find_by_name(&PAD_NAMES, name).map(Control::Pad),
            "stick" => find_by_name(&STICK_NAMES, name).map(|dir| Control::Stick(Side::Left, dir)),
            "left_stick" => {
                find_by_name(&STICK_NAMES, name).map(|dir| Control::Stick(Side::Left, dir))
            }
            "right_stick" => {
                find_by_name(&STICK_NAMES, name).map(|dir| Control::Stick(Side::Right, dir))
            }
            "trigger" => match name {
                "left" => Some(Control::Trigger(Side::Left)),
                "right" => Some(Control::Trigger(Side::Right)),
                _ => None,
            },
            _ => None,
        };
        control.ok_or_else(unknown)
    }
}

impl fmt::Display for Control {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Control::Key(key) => write!(f, "key:{key}"),
            Control::Pad(pad) => write!(f, "pad:{}", find_name(&PAD_NAMES, pad)),
            Control::Stick(side, direction) => {
                write!(f, "{side}_stick:{}", find_name(&STICK_NAMES, direction))
            }
            Control::Trigger(side) => write!(f, "trigger:{side}"),
        }
    }
}

impl Control {
    pub fn label(&self) -> String {
        match self {
            Control::Key(scancode) => scancode.name().to_string(),
            Control::Pad(button) => {
                let pad_name = find_name(&PAD_NAMES, button).replace("dpad", "D-pad");
                let pad_name = capitalise(&pad_name);

                format!("Pad {pad_name}")
            }
            Control::Stick(side, stick_direction) => {
                format!("{} {stick_direction}", capitalise(&side.to_string()))
            }
            Control::Trigger(side) => format!("{} trigger", capitalise(&side.to_string())),
        }
    }

    pub fn short_label(&self) -> String {
        match self {
            Control::Key(scancode) => scancode.name().to_string(),
            Control::Pad(button) => {
                let pad_name = find_name(&PAD_NAMES, button).replace("dpad", "D-pad");
                capitalise(&pad_name)
            }
            Control::Stick(side, stick_direction) => match side {
                Side::Left => format!("L {}", find_name(&STICK_NAMES, stick_direction)),
                Side::Right => format!("R {}", find_name(&STICK_NAMES, stick_direction)),
            },
            Control::Trigger(_) => self.label(),
        }
    }

    pub fn is_gamepad(&self) -> bool {
        !matches!(self, Control::Key(_))
    }
}

fn capitalise(name: &str) -> String {
    let mut chars = name.chars();

    match chars.next() {
        None => String::default(),
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
    }
}

fn find_by_name<T: Copy>(table: &[(T, &str)], name: &str) -> Option<T> {
    table
        .iter()
        .find(|(_, n)| *n == name)
        .map(|(value, _)| *value)
}

fn find_name<T: PartialEq>(table: &[(T, &'static str)], value: &T) -> &'static str {
    table
        .iter()
        .find(|(v, _)| v == value)
        .map(|(_, name)| *name)
        .expect("every value has a name")
}

#[derive(Debug, Clone)]
pub struct Input {
    bindings: HashMap<Control, Button>,
    held_keys: HashSet<Control>,
    last_horizontal: Option<Button>, // Left or Right: whichever was pressed most recently
    last_vertical: Option<Button>,   // Up or Down
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InputEvent {
    pressed: Option<Button>,
    released: Option<Button>,
}

impl InputEvent {
    pub fn apply(self, system: &mut System) {
        if let Some(button) = self.released {
            system.set_button(button, false);
        }
        if let Some(button) = self.pressed {
            system.set_button(button, true);
        }
    }
}

impl Input {
    pub fn new(initial_bindings: &Bindings) -> Self {
        let mut bindings: HashMap<Control, Button> = HashMap::new();
        for button in ALL_BUTTONS {
            for control in initial_bindings.controls(button) {
                bindings.insert(*control, button);
            }
        }
        let held_keys = HashSet::with_capacity(bindings.len());

        Self {
            bindings,
            held_keys,
            last_horizontal: None,
            last_vertical: None,
        }
    }

    pub fn key_down(&mut self, key: Control) -> InputEvent {
        match self.bindings.get(&key) {
            Some(&button) => {
                let before = self.effective();
                let already_held = self.physical() & bit(button) != 0;

                if !self.held_keys.insert(key) {
                    return InputEvent::default();
                }

                if !already_held {
                    match button {
                        Button::Left | Button::Right => self.last_horizontal = Some(button),
                        Button::Up | Button::Down => self.last_vertical = Some(button),
                        _ => {}
                    }
                }

                Self::event(before, self.effective())
            }
            None => InputEvent::default(),
        }
    }

    pub fn key_up(&mut self, key: Control) -> InputEvent {
        let before = self.effective();
        if !self.held_keys.remove(&key) {
            return InputEvent::default();
        }

        Self::event(before, self.effective())
    }

    pub fn release_all(&mut self) -> Vec<Button> {
        let buttons = self.effective();
        self.held_keys.clear();
        buttons_from_mask(buttons)
    }

    pub fn release_matching(&mut self, matching: impl Fn(&Control) -> bool) -> Vec<InputEvent> {
        let mut events = Vec::new();

        let released = self.bindings.keys().filter(|control| matching(control));

        for release in released {
            let before = self.effective();
            if !self.held_keys.remove(release) {
                continue;
            }
            let event = Self::event(before, self.effective());
            events.push(event);
        }

        events
    }

    fn physical(&self) -> u8 {
        self.held_keys
            .iter()
            .filter_map(|key| self.bindings.get(key))
            .fold(0, |acc, button| acc | bit(*button))
    }

    fn effective(&self) -> u8 {
        let mut bits = self.physical();

        for (a, b, last) in [
            (Button::Left, Button::Right, self.last_horizontal),
            (Button::Up, Button::Down, self.last_vertical),
        ] {
            let both_held = bits & bit(a) != 0 && bits & bit(b) != 0;
            if both_held
                && let Some(last) = last
                && let Some(loser) = dpad_opposite(last)
            {
                bits &= !bit(loser);
            }
        }

        bits
    }

    fn event(before: u8, after: u8) -> InputEvent {
        let changed = before ^ after;
        let released = button_of(changed & before);
        let pressed = button_of(changed & after);

        InputEvent { pressed, released }
    }
}

impl IntoIterator for Input {
    type Item = (Control, Button);

    type IntoIter = std::collections::hash_map::IntoIter<Control, Button>;

    fn into_iter(self) -> Self::IntoIter {
        self.bindings.into_iter()
    }
}

fn bit(button: Button) -> u8 {
    1 << ALL_BUTTONS.iter().position(|&b| b == button).unwrap()
}

fn button_of(mask: u8) -> Option<Button> {
    (mask != 0).then(|| ALL_BUTTONS[mask.trailing_zeros() as usize])
}

fn buttons_from_mask(mask: u8) -> Vec<Button> {
    ALL_BUTTONS
        .into_iter()
        .filter(|&b| mask & bit(b) != 0)
        .collect()
}

fn dpad_opposite(button: Button) -> Option<Button> {
    match button {
        Button::Right => Some(Button::Left),
        Button::Left => Some(Button::Right),
        Button::Up => Some(Button::Down),
        Button::Down => Some(Button::Up),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
