//! #87 F3: keyboard bindings, held keys and last-press-wins D-pad
//! (docs/tasks/FRONTEND.md). Written ahead of implementation. The rules are
//! tested with one-character names for controls (see `key`); the default
//! table with SDL scancodes. Amended for #113 A11: `Input` holds `Control`s.
//! Amended for #112 A10: `Input::new` takes a `&Bindings`, which now refuses
//! a control bound twice.

use gameboy_emu::memory::Button;
use sdl3::{gamepad::Button as PadButton, keyboard::Scancode};

use super::{Control, DEFAULT_BINDINGS, Input, InputEvent};
use crate::bindings::Bindings;

const ALL: [Button; 8] = [
    Button::Right,
    Button::Left,
    Button::Up,
    Button::Down,
    Button::A,
    Button::B,
    Button::Start,
    Button::Select,
];

/// Two controls for every direction and for A, one for the others.
const BINDINGS: [(char, Button); 12] = [
    ('w', Button::Up),
    ('^', Button::Up),
    ('s', Button::Down),
    ('v', Button::Down),
    ('a', Button::Left),
    ('<', Button::Left),
    ('d', Button::Right),
    ('>', Button::Right),
    ('k', Button::A),
    ('x', Button::A),
    ('j', Button::B),
    ('\n', Button::Start),
];

/// The control a test character names: letters and Return are keyboard
/// keys; the arrows `^ v < >` and `x` are pad buttons (the D-pad and East).
fn key(name: char) -> Control {
    match name {
        '^' => Control::Pad(PadButton::DPadUp),
        'v' => Control::Pad(PadButton::DPadDown),
        '<' => Control::Pad(PadButton::DPadLeft),
        '>' => Control::Pad(PadButton::DPadRight),
        'x' => Control::Pad(PadButton::East),
        'w' => Control::Key(Scancode::W),
        's' => Control::Key(Scancode::S),
        'a' => Control::Key(Scancode::A),
        'd' => Control::Key(Scancode::D),
        'k' => Control::Key(Scancode::K),
        'j' => Control::Key(Scancode::J),
        'q' => Control::Key(Scancode::Q),
        'r' => Control::Key(Scancode::R),
        '\n' => Control::Key(Scancode::Return),
        other => panic!("no control named {other:?}"),
    }
}

/// The bindings from `(name, button)` pairs, grouped by button.
fn layout(pairs: &[(char, Button)]) -> Bindings {
    let entries = ALL.map(|button| {
        let bound = pairs
            .iter()
            .filter(|&&(_, b)| b == button)
            .map(|&(name, _)| key(name))
            .collect();
        (button, bound)
    });
    Bindings::new(entries).unwrap()
}

fn input() -> Input {
    Input::new(&layout(&BINDINGS))
}

/// The changes in one event in the order the loop applies them: the release,
/// then the press.
fn changes(event: InputEvent) -> Vec<(Button, bool)> {
    event
        .released
        .map(release)
        .into_iter()
        .chain(event.pressed.map(press))
        .collect()
}

fn down(input: &mut Input, name: char) -> Vec<(Button, bool)> {
    changes(input.key_down(key(name)))
}

fn up(input: &mut Input, name: char) -> Vec<(Button, bool)> {
    changes(input.key_up(key(name)))
}

fn press(button: Button) -> (Button, bool) {
    (button, true)
}

fn release(button: Button) -> (Button, bool) {
    (button, false)
}

#[test]
fn the_default_table_maps_wasd_arrows_and_the_action_keys() {
    let expected = [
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
    assert_eq!(DEFAULT_BINDINGS.len(), expected.len(), "binding count");
    for (key, button) in expected {
        assert!(
            DEFAULT_BINDINGS.contains(&(key, button)),
            "{key:?} -> {button:?} missing"
        );
    }
    // Every button is reachable, and Esc stays free for quitting.
    for button in ALL {
        assert!(
            DEFAULT_BINDINGS.iter().any(|&(_, b)| b == button),
            "{button:?}"
        );
    }
    assert!(
        DEFAULT_BINDINGS
            .iter()
            .all(|&(key, _)| key != Scancode::Escape)
    );
}

#[test]
fn input_follows_the_bindings() {
    // A layout of its own: Q and the pad's D-pad up are A, W is Up.
    let mut input = Input::new(&layout(&[
        ('q', Button::A),
        ('^', Button::A),
        ('w', Button::Up),
    ]));
    assert_eq!(down(&mut input, 'q'), [press(Button::A)]);
    assert!(down(&mut input, '^').is_empty(), "A is already held");
    assert!(up(&mut input, 'q').is_empty(), "the D-pad still holds A");
    assert_eq!(up(&mut input, '^'), [release(Button::A)]);
    assert_eq!(down(&mut input, 'w'), [press(Button::Up)]);
    // Controls the layout leaves out do nothing, even default ones.
    assert!(down(&mut input, 'k').is_empty(), "K is not bound here");
    assert!(
        down(&mut input, '\n').is_empty(),
        "Return is not bound here"
    );
}

#[test]
fn a_key_press_and_release_report_one_change_each() {
    let mut input = input();
    assert_eq!(down(&mut input, 'k'), [press(Button::A)]);
    assert_eq!(up(&mut input, 'k'), [release(Button::A)]);
    assert_eq!(down(&mut input, '\n'), [press(Button::Start)]);
    assert_eq!(up(&mut input, '\n'), [release(Button::Start)]);
}

#[test]
fn unbound_keys_and_repeats_change_nothing() {
    let mut input = input();
    assert!(down(&mut input, 'q').is_empty(), "unbound down");
    assert!(up(&mut input, 'q').is_empty(), "unbound up");
    assert!(
        up(&mut input, 'k').is_empty(),
        "release of a key never pressed"
    );
    assert_eq!(down(&mut input, 'k'), [press(Button::A)]);
    // SDL key repeat arrives as more key-downs of a held key.
    for _ in 0..5 {
        assert!(down(&mut input, 'k').is_empty(), "repeat");
    }
    assert_eq!(up(&mut input, 'k'), [release(Button::A)]);
    assert!(up(&mut input, 'k').is_empty(), "second release");
}

#[test]
fn a_button_stays_held_while_any_of_its_keys_is_held() {
    let mut input = input();
    assert_eq!(down(&mut input, 'k'), [press(Button::A)]);
    assert!(down(&mut input, 'x').is_empty(), "second key for A");
    assert!(up(&mut input, 'k').is_empty(), "x still holds A");
    assert_eq!(up(&mut input, 'x'), [release(Button::A)]);
    // The same through the D-pad, with the keys released in press order.
    assert_eq!(down(&mut input, 'w'), [press(Button::Up)]);
    assert!(down(&mut input, '^').is_empty());
    assert!(up(&mut input, 'w').is_empty());
    assert_eq!(up(&mut input, '^'), [release(Button::Up)]);
}

#[test]
fn the_last_pressed_direction_wins_on_each_axis() {
    let mut input = input();
    assert_eq!(down(&mut input, 'a'), [press(Button::Left)]);
    // Right while Left is held: Left is released, then Right pressed.
    assert_eq!(
        down(&mut input, 'd'),
        [release(Button::Left), press(Button::Right)]
    );
    // Releasing the winner hands the axis back to the still-held key.
    assert_eq!(
        up(&mut input, 'd'),
        [release(Button::Right), press(Button::Left)]
    );
    assert_eq!(up(&mut input, 'a'), [release(Button::Left)]);

    // Releasing the losing direction changes nothing.
    assert_eq!(down(&mut input, 's'), [press(Button::Down)]);
    assert_eq!(
        down(&mut input, 'w'),
        [release(Button::Down), press(Button::Up)]
    );
    assert!(up(&mut input, 's').is_empty(), "Down was not active");
    assert_eq!(up(&mut input, 'w'), [release(Button::Up)]);
}

#[test]
fn the_two_axes_and_the_action_buttons_are_independent() {
    let mut input = input();
    assert_eq!(down(&mut input, 'a'), [press(Button::Left)]);
    assert_eq!(down(&mut input, 'w'), [press(Button::Up)], "diagonal");
    assert_eq!(down(&mut input, 'k'), [press(Button::A)]);
    assert_eq!(
        down(&mut input, 'j'),
        [press(Button::B)],
        "A and B together"
    );
    assert_eq!(
        down(&mut input, '>'),
        [release(Button::Left), press(Button::Right)],
        "only the horizontal axis changes"
    );
    assert_eq!(up(&mut input, 'k'), [release(Button::A)]);
}

#[test]
fn recency_follows_the_button_not_the_key() {
    // A second key for an already-held direction does not make it newer.
    let mut input = input();
    assert_eq!(down(&mut input, 'a'), [press(Button::Left)]);
    assert_eq!(
        down(&mut input, 'd'),
        [release(Button::Left), press(Button::Right)]
    );
    assert!(down(&mut input, '<').is_empty(), "Left was already held");
    assert!(up(&mut input, 'a').is_empty(), "'<' still holds Left");
    assert_eq!(
        up(&mut input, 'd'),
        [release(Button::Right), press(Button::Left)]
    );
}

#[test]
fn release_all_releases_every_active_button_and_forgets_held_keys() {
    // For focus loss, when SDL may never deliver the key-ups.
    let mut input = input();
    assert!(input.release_all().is_empty(), "nothing held");
    down(&mut input, 'a');
    down(&mut input, 'd');
    down(&mut input, 'w');
    down(&mut input, 'x');
    let mut released = input.release_all();
    released.sort_by_key(|&button| ALL.iter().position(|&b| b == button));
    assert_eq!(released, [Button::Right, Button::Up, Button::A]);
    for key in ['a', 'd', 'w', 'x'] {
        assert!(up(&mut input, key).is_empty(), "{key:?} was forgotten");
    }
    assert_eq!(down(&mut input, 'a'), [press(Button::Left)], "fresh start");
}

/// Independent model of the rules for the random sequences below.
struct Model {
    held: Vec<char>,
    /// Press order of each button's physical (any key) hold.
    stamp: [u64; 8],
    clock: u64,
}

impl Model {
    fn index(button: Button) -> usize {
        ALL.iter().position(|&b| b == button).unwrap()
    }

    fn physical(&self, button: Button) -> bool {
        BINDINGS
            .iter()
            .any(|&(key, b)| b == button && self.held.contains(&key))
    }

    fn opposite(button: Button) -> Option<Button> {
        match button {
            Button::Left => Some(Button::Right),
            Button::Right => Some(Button::Left),
            Button::Up => Some(Button::Down),
            Button::Down => Some(Button::Up),
            _ => None,
        }
    }

    fn effective(&self, button: Button) -> bool {
        self.physical(button)
            && Self::opposite(button).is_none_or(|other| {
                !self.physical(other)
                    || self.stamp[Self::index(other)] < self.stamp[Self::index(button)]
            })
    }

    fn state(&self) -> [bool; 8] {
        ALL.map(|b| self.effective(b))
    }

    fn down(&mut self, key: char) {
        if self.held.contains(&key) {
            return;
        }
        let Some(&(_, button)) = BINDINGS.iter().find(|&&(k, _)| k == key) else {
            return;
        };
        if !self.physical(button) {
            self.clock += 1;
            self.stamp[Self::index(button)] = self.clock;
        }
        self.held.push(key);
    }

    fn up(&mut self, key: char) {
        self.held.retain(|&k| k != key);
    }
}

#[test]
fn random_key_sequences_report_exactly_the_effective_changes() {
    let keys: Vec<char> = BINDINGS
        .iter()
        .map(|&(key, _)| key)
        .chain(['q', 'r'])
        .collect();
    for seed in 1..=20u32 {
        let mut state = seed.wrapping_mul(0x9E37_79B9) | 1;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        let mut input = input();
        let mut model = Model {
            held: Vec::new(),
            stamp: [0; 8],
            clock: 0,
        };
        let mut reported = [false; 8];
        for step in 0..2_000 {
            let key = keys[next() as usize % keys.len()];
            let is_down = next() % 2 == 0;
            let changes = if is_down {
                model.down(key);
                down(&mut input, key)
            } else {
                model.up(key);
                up(&mut input, key)
            };
            let context = format!("seed {seed}, step {step}, {key:?} down {is_down}");
            // Releases come before presses, each button at most once, and
            // each change really changes the reported state.
            let first_press = changes
                .iter()
                .position(|&(_, p)| p)
                .unwrap_or(changes.len());
            assert!(
                changes[first_press..].iter().all(|&(_, p)| p),
                "{context}: release after a press in {changes:?}"
            );
            for (i, &(button, pressed)) in changes.iter().enumerate() {
                assert!(
                    changes[..i].iter().all(|&(b, _)| b != button),
                    "{context}: {button:?} twice in {changes:?}"
                );
                let slot = &mut reported[Model::index(button)];
                assert_ne!(*slot, pressed, "{context}: no-op change {changes:?}");
                *slot = pressed;
            }
            assert_eq!(reported, model.state(), "{context}");
            if step % 500 == 499 {
                for button in input.release_all() {
                    reported[Model::index(button)] = false;
                }
                model.held.clear();
                assert_eq!(reported, [false; 8], "{context}: after release_all");
            }
        }
    }
}

// --- #113 A11: releasing one source's controls (docs/tasks/AUDIO.md, "A11 test
// contract"). `release_matching` releases every held key the predicate
// matches, as if each got its key-up, and gives the events in order. ---

fn all_changes(events: Vec<InputEvent>) -> Vec<(Button, bool)> {
    events.into_iter().flat_map(changes).collect()
}

#[test]
fn release_matching_releases_only_the_matching_keys() {
    // '^' and 'x' are pad buttons, the others keyboard keys.
    let mut input = input();
    down(&mut input, 'k'); // A from the keyboard
    down(&mut input, 'x'); // A from the pad too
    down(&mut input, '^'); // Up from the pad only
    down(&mut input, 'j'); // B from the keyboard only
    let mut released =
        all_changes(input.release_matching(|control| matches!(control, Control::Pad(_))));
    released.sort_by_key(|&(button, _)| Model::index(button));
    assert_eq!(released, [release(Button::Up)], "A and B stay held");
    // The keyboard's keys are still held and still release normally.
    assert_eq!(up(&mut input, 'k'), [release(Button::A)]);
    assert_eq!(up(&mut input, 'j'), [release(Button::B)]);
}

#[test]
fn release_matching_hands_a_direction_back_to_the_other_source() {
    let mut input = input();
    assert_eq!(down(&mut input, 'd'), [press(Button::Right)]);
    // The pad's Left is newer, so it wins the axis.
    assert_eq!(
        down(&mut input, '<'),
        [release(Button::Right), press(Button::Left)]
    );
    assert_eq!(
        all_changes(input.release_matching(|&control| control == key('<'))),
        [release(Button::Left), press(Button::Right)]
    );
    assert_eq!(up(&mut input, 'd'), [release(Button::Right)]);
}

#[test]
fn release_matching_forgets_the_keys_it_released() {
    let mut input = input();
    assert!(
        all_changes(input.release_matching(|_| true)).is_empty(),
        "nothing held"
    );
    down(&mut input, '^');
    down(&mut input, 'x');
    let mut released =
        all_changes(input.release_matching(|control| matches!(control, Control::Pad(_))));
    released.sort_by_key(|&(button, _)| Model::index(button));
    assert_eq!(released, [release(Button::Up), release(Button::A)]);
    assert!(up(&mut input, '^').is_empty(), "'^' was forgotten");
    assert!(up(&mut input, 'x').is_empty(), "'x' was forgotten");
    assert!(
        all_changes(input.release_matching(|_| true)).is_empty(),
        "nothing left to release"
    );
    assert_eq!(down(&mut input, '^'), [press(Button::Up)], "fresh start");
}

mod gamepad;

mod labels;

mod short_labels;

mod axes;

mod axis_labels;
