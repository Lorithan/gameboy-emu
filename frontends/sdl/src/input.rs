use std::collections::{HashMap, HashSet};

use gameboy_emu::memory::Button;
use gameboy_emu::system::System;
use sdl3::gamepad;
use sdl3::keyboard::Scancode;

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

pub fn default_controls() -> Vec<(Control, Button)> {
    let mut bindings = Vec::with_capacity(DEFAULT_BINDINGS.len() + DEFAULT_PAD_BINDINGS.len() + 4);
    let key_bindings = DEFAULT_BINDINGS.map(|(key, button)| (Control::Key(key), button));
    let pad_bindings = DEFAULT_PAD_BINDINGS.map(|(pad, button)| (Control::Pad(pad), button));
    let stick_bindings = [
        (Control::Stick(StickDirection::Down), Button::Down),
        (Control::Stick(StickDirection::Up), Button::Up),
        (Control::Stick(StickDirection::Right), Button::Right),
        (Control::Stick(StickDirection::Left), Button::Left),
    ];

    bindings.extend_from_slice(&key_bindings);
    bindings.extend_from_slice(&pad_bindings);
    bindings.extend_from_slice(&stick_bindings);

    bindings
}

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
pub enum StickDirection {
    Up,
    Down,
    Left,
    Right,
}

impl StickDirection {
    fn positive(&self) -> bool {
        match self {
            Self::Down | Self::Right => true,
            Self::Up | Self::Left => false,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StickChange {
    pub released: Option<StickDirection>,
    pub pressed: Option<StickDirection>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stick {
    horizontal: Option<StickDirection>,
    vertical: Option<StickDirection>,
}

impl Stick {
    pub fn motion(&mut self, axis: gamepad::Axis, value: i16) -> StickChange {
        let (old_input, new_input) = match axis {
            gamepad::Axis::LeftX => {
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
            gamepad::Axis::LeftY => {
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
            _ => return StickChange::default(),
        };

        if old_input == new_input {
            return StickChange::default();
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
                gamepad::Axis::LeftX => {
                    self.horizontal = new_input;
                }
                gamepad::Axis::LeftY => {
                    self.vertical = new_input;
                }
                _ => {}
            }
        }

        StickChange {
            released,
            pressed: new_input,
        }
    }
}

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Key(Scancode),
    Pad(gamepad::Button),
    Stick(StickDirection),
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
    pub fn new(initial_bindings: impl IntoIterator<Item = (Control, Button)>) -> Self {
        let mut bindings: HashMap<Control, Button> = HashMap::new();
        for (key, button) in initial_bindings {
            if let Some(old) = bindings.insert(key, button) {
                panic!("double binding, buttons {button:?} and {old:?} were bound to the same key")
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
