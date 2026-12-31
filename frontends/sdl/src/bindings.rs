use std::collections::{HashMap, HashSet};

use crate::input::{Control, DEFAULT_BINDINGS, DEFAULT_PAD_BINDINGS, DEFAULT_STICK_BINDINGS};
use gameboy_emu::memory::Button;
use sdl3::keyboard::Scancode;

const RESERVED_KEYS: [Control; 5] = [
    Control::Key(Scancode::Escape),
    Control::Key(Scancode::F11),
    Control::Key(Scancode::KpPlus),
    Control::Key(Scancode::KpMinus),
    Control::Pad(sdl3::gamepad::Button::Guide),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingsError {
    ButtonTwice(Button),
    ControlTwice(Control),
    Reserved(Control),
}

impl std::fmt::Display for BindingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BindingsError::ButtonTwice(button) => write!(f, "{button:?} is given more than once"),
            BindingsError::ControlTwice(control) => write!(f, "{control} is bound more than once"),
            BindingsError::Reserved(control) => write!(f, "{control} is reserved"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bindings {
    bindings: HashMap<Button, Vec<Control>>,
}

impl Bindings {
    pub fn new(
        inputs: impl IntoIterator<Item = (Button, Vec<Control>)>,
    ) -> Result<Self, BindingsError> {
        let mut seen = HashSet::new();
        let mut given = HashSet::new();
        let mut bindings = HashMap::new();
        for (button, controls) in inputs {
            if !given.insert(button) {
                return Err(BindingsError::ButtonTwice(button));
            }
            for &control in &controls {
                if RESERVED_KEYS.contains(&control) {
                    return Err(BindingsError::Reserved(control));
                }
                if !seen.insert(control) {
                    return Err(BindingsError::ControlTwice(control));
                }
            }
            // An unbound button isn't stored, so layouts compare equal
            // however their unbound buttons were given.
            if !controls.is_empty() {
                bindings.insert(button, controls);
            }
        }

        Ok(Self { bindings })
    }

    pub fn controls(&self, button: Button) -> &[Control] {
        self.bindings
            .get(&button)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn add(
        &mut self,
        button: Button,
        control: Control,
    ) -> Result<Option<Button>, BindingsError> {
        if RESERVED_KEYS.contains(&control) {
            return Err(BindingsError::Reserved(control));
        }

        let mut previous = None;

        for (btn, ctrls) in self.bindings.iter() {
            if ctrls.contains(&control) {
                if *btn == button {
                    return Ok(None);
                }

                previous = Some(*btn);
            }
        }

        if let Some(button) = previous {
            self.remove(button, control);
        }

        let entry = self.bindings.entry(button).or_default();
        entry.push(control);

        Ok(previous)
    }

    pub fn remove(&mut self, button: Button, control: Control) {
        let Some(controls) = self.bindings.get_mut(&button) else {
            return;
        };

        controls.retain(|c| *c != control);

        if controls.is_empty() {
            self.bindings.remove(&button);
        }
    }
}

impl Default for Bindings {
    fn default() -> Self {
        let default_bindings = default_bindings();

        Self::new(default_bindings).expect("Default bindings using known correct configuration")
    }
}

fn default_bindings() -> HashMap<Button, Vec<Control>> {
    let mut bindings = HashMap::new();

    for (scancode, button) in DEFAULT_BINDINGS {
        let controls = bindings.entry(button).or_insert(Vec::new());
        controls.push(Control::Key(scancode));
    }
    for (pad_button, button) in DEFAULT_PAD_BINDINGS {
        let controls = bindings.entry(button).or_insert(Vec::new());
        controls.push(Control::Pad(pad_button));
    }
    for (stick, button) in DEFAULT_STICK_BINDINGS {
        let controls = bindings.entry(button).or_insert(Vec::new());
        controls.push(Control::Stick(crate::input::Side::Left, stick));
    }

    bindings
}

#[cfg(test)]
mod tests;
