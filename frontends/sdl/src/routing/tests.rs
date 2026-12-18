//! #133 G0: routing and the pause reasons (docs/tasks/GUI.md, "G0 test
//! contract"). Written ahead of implementation.
//!
//! `route(event, gui_up)` says where one SDL event goes, in the agreed order
//! (G0 decision 7): `Application` events first, then hotkeys, then the menu
//! toggles (Escape, Guide), then egui while a GUI layer is up, otherwise the
//! screen (the game or the picker). `PauseReasons` is the set of reasons the
//! game is paused (decision 6); `add` and `remove` say whether the game
//! paused or resumed as a result.

use sdl3::{
    event::{Event, WindowEvent},
    gamepad::{Axis, Button as PadButton},
    joystick::JoystickId,
    keyboard::{Mod, Scancode},
    mouse::{MouseButton, MouseState, MouseWheelDirection},
};

use super::{PauseReason, PauseReasons, Route, route};
use crate::hotkeys::Hotkey;

const BOTH: [bool; 2] = [false, true];

fn key_down(scancode: Scancode, keymod: Mod, repeat: bool) -> Event {
    Event::KeyDown {
        timestamp: 0,
        window_id: 1,
        keycode: None,
        scancode: Some(scancode),
        keymod,
        repeat,
        which: 0,
        raw: 0,
    }
}

fn key_up(scancode: Scancode) -> Event {
    Event::KeyUp {
        timestamp: 0,
        window_id: 1,
        keycode: None,
        scancode: Some(scancode),
        keymod: Mod::NOMOD,
        repeat: false,
        which: 0,
        raw: 0,
    }
}

fn press(scancode: Scancode) -> Event {
    key_down(scancode, Mod::NOMOD, false)
}

fn ctrl(scancode: Scancode) -> Event {
    key_down(scancode, Mod::LCTRLMOD, false)
}

fn pad_down(button: PadButton) -> Event {
    Event::GamepadButtonDown {
        timestamp: 0,
        which: JoystickId::from(1),
        button,
    }
}

fn pad_up(button: PadButton) -> Event {
    Event::GamepadButtonUp {
        timestamp: 0,
        which: JoystickId::from(1),
        button,
    }
}

fn window(win_event: WindowEvent) -> Event {
    Event::Window {
        timestamp: 0,
        window_id: 1,
        win_event,
    }
}

/// Keyboard, mouse and pad input that is neither a hotkey nor a menu toggle.
fn plain_input() -> Vec<(&'static str, Event)> {
    vec![
        ("key down X", press(Scancode::X)),
        ("key up X", key_up(Scancode::X)),
        ("key down Return", press(Scancode::Return)),
        ("key down Up", press(Scancode::Up)),
        ("key up Escape", key_up(Scancode::Escape)),
        (
            "mouse motion",
            Event::MouseMotion {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mousestate: MouseState::from_sdl_state(0),
                x: 10.0,
                y: 20.0,
                xrel: 1.0,
                yrel: 1.0,
            },
        ),
        (
            "mouse button down",
            Event::MouseButtonDown {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn: MouseButton::Left,
                clicks: 1,
                x: 10.0,
                y: 20.0,
            },
        ),
        (
            "mouse button up",
            Event::MouseButtonUp {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn: MouseButton::Left,
                clicks: 1,
                x: 10.0,
                y: 20.0,
            },
        ),
        (
            "mouse wheel",
            Event::MouseWheel {
                timestamp: 0,
                window_id: 1,
                which: 0,
                x: 0.0,
                y: 1.0,
                direction: MouseWheelDirection::Normal,
                mouse_x: 10.0,
                mouse_y: 20.0,
                integer_x: 0,
                integer_y: 1,
            },
        ),
        ("pad South down", pad_down(PadButton::South)),
        ("pad South up", pad_up(PadButton::South)),
        ("pad D-pad down", pad_down(PadButton::DPadDown)),
        ("pad East up", pad_up(PadButton::East)),
        (
            "pad stick",
            Event::GamepadAxisMotion {
                timestamp: 0,
                which: JoystickId::from(1),
                axis: Axis::LeftX,
                value: 30_000,
            },
        ),
    ]
}

// --- Routing ---

#[test]
fn application_events_go_to_the_application_in_both_states() {
    let events = [
        Event::Quit { timestamp: 0 },
        window(WindowEvent::FocusLost),
        window(WindowEvent::Resized(800, 600)),
        window(WindowEvent::PixelSizeChanged(1600, 1200)),
        Event::DropFile {
            timestamp: 0,
            window_id: 1,
            filename: String::from("game.gb"),
        },
        Event::GamepadAdded {
            timestamp: 0,
            which: JoystickId::from(1),
        },
        Event::GamepadRemoved {
            timestamp: 0,
            which: JoystickId::from(1),
        },
    ];
    for gui_up in BOTH {
        for event in &events {
            assert_eq!(
                route(event, gui_up),
                Route::App,
                "{event:?}, gui up: {gui_up}"
            );
        }
    }
}

#[test]
fn hotkeys_apply_in_both_states() {
    let hotkeys = [
        (ctrl(Scancode::P), Hotkey::TogglePause),
        (ctrl(Scancode::O), Hotkey::OpenRom),
        (ctrl(Scancode::M), Hotkey::ToggleMute),
        (ctrl(Scancode::Equals), Hotkey::VolumeUp),
        (ctrl(Scancode::Minus), Hotkey::VolumeDown),
        (press(Scancode::KpPlus), Hotkey::VolumeUp),
        (press(Scancode::F11), Hotkey::ToggleFullscreen),
    ];
    for gui_up in BOTH {
        for (event, hotkey) in &hotkeys {
            assert_eq!(
                route(event, gui_up),
                Route::Hotkey(*hotkey),
                "{event:?}, gui up: {gui_up}"
            );
        }
    }
}

/// Amended for #123 G2a (decision 2): while the menu is up, Escape goes
/// back one page, as East and Start do; on the main page that closes it.
#[test]
fn escape_opens_the_menu_and_goes_back_while_it_is_up() {
    assert_eq!(route(&press(Scancode::Escape), false), Route::Menu);
    assert_eq!(route(&press(Scancode::Escape), true), Route::Back);
}

#[test]
fn a_held_escape_toggles_the_menu_only_once() {
    for gui_up in BOTH {
        let repeat = key_down(Scancode::Escape, Mod::NOMOD, true);
        assert_eq!(route(&repeat, gui_up), Route::Ignore, "gui up: {gui_up}");
    }
}

#[test]
fn guide_toggles_the_menu_in_both_states() {
    for gui_up in BOTH {
        assert_eq!(
            route(&pad_down(PadButton::Guide), gui_up),
            Route::Menu,
            "gui up: {gui_up}"
        );
    }
}

#[test]
fn while_the_gui_is_up_east_and_start_go_back() {
    for button in [PadButton::East, PadButton::Start] {
        assert_eq!(route(&pad_down(button), true), Route::Back, "{button:?}");
    }
}

#[test]
fn while_the_gui_is_up_keys_mouse_and_pads_go_to_it() {
    for (name, event) in plain_input() {
        assert_eq!(route(&event, true), Route::Gui, "{name}");
    }
}

#[test]
fn without_the_gui_keys_mouse_and_pads_go_to_the_screen() {
    for (name, event) in plain_input() {
        assert_eq!(route(&event, false), Route::Screen, "{name}");
    }
}

#[test]
fn without_the_gui_east_and_start_reach_the_game() {
    for button in [PadButton::East, PadButton::Start] {
        assert_eq!(route(&pad_down(button), false), Route::Screen, "{button:?}");
    }
}

#[test]
fn a_hotkey_letter_without_ctrl_is_ordinary_input() {
    for scancode in [Scancode::P, Scancode::O, Scancode::M] {
        assert_eq!(route(&press(scancode), true), Route::Gui, "{scancode:?}");
        assert_eq!(
            route(&press(scancode), false),
            Route::Screen,
            "{scancode:?}"
        );
    }
}

// --- Pause reasons ---

const REASONS: [PauseReason; 3] = [PauseReason::Player, PauseReason::Dialog, PauseReason::Menu];

#[test]
fn nothing_is_paused_at_first() {
    let reasons = PauseReasons::default();
    assert!(!reasons.is_paused());
    for reason in REASONS {
        assert!(!reasons.contains(reason), "{reason:?}");
    }
}

#[test]
fn the_first_reason_pauses_and_later_ones_do_not() {
    for first in REASONS {
        let mut reasons = PauseReasons::default();
        assert!(reasons.add(first), "{first:?}");
        assert!(reasons.is_paused());
        assert!(reasons.contains(first));
        for other in REASONS.into_iter().filter(|&r| r != first) {
            assert!(!reasons.add(other), "{first:?} then {other:?}");
            assert!(reasons.contains(other));
        }
    }
}

#[test]
fn closing_the_menu_keeps_a_player_pause() {
    let mut reasons = PauseReasons::default();
    reasons.add(PauseReason::Player);
    reasons.add(PauseReason::Menu);
    assert!(!reasons.remove(PauseReason::Menu));
    assert!(reasons.is_paused());
    assert!(reasons.contains(PauseReason::Player));
    assert!(!reasons.contains(PauseReason::Menu));
}

#[test]
fn a_dialog_ending_behind_the_menu_keeps_the_game_paused() {
    let mut reasons = PauseReasons::default();
    reasons.add(PauseReason::Menu);
    reasons.add(PauseReason::Dialog);
    assert!(!reasons.remove(PauseReason::Dialog));
    assert!(reasons.is_paused());
}

#[test]
fn removing_the_last_reason_resumes() {
    for reason in REASONS {
        let mut reasons = PauseReasons::default();
        reasons.add(reason);
        assert!(reasons.remove(reason), "{reason:?}");
        assert!(!reasons.is_paused());
    }
}

#[test]
fn a_reason_is_held_once_however_often_it_is_added() {
    let mut reasons = PauseReasons::default();
    assert!(reasons.add(PauseReason::Player));
    assert!(!reasons.add(PauseReason::Player));
    assert!(reasons.remove(PauseReason::Player));
    assert!(!reasons.is_paused());
}

#[test]
fn removing_an_absent_reason_changes_nothing() {
    let mut empty = PauseReasons::default();
    assert!(!empty.remove(PauseReason::Dialog));
    assert_eq!(empty, PauseReasons::default());

    let mut player = PauseReasons::default();
    player.add(PauseReason::Player);
    let before = player.clone();
    assert!(!player.remove(PauseReason::Dialog));
    assert_eq!(player, before);
    assert!(player.is_paused());
}

#[test]
fn clearing_forgets_every_reason() {
    let mut reasons = PauseReasons::default();
    for reason in REASONS {
        reasons.add(reason);
    }
    reasons.clear();
    assert!(!reasons.is_paused());
    for reason in REASONS {
        assert!(!reasons.contains(reason), "{reason:?}");
    }
    assert!(
        reasons.add(PauseReason::Menu),
        "a cleared set pauses again on the next reason"
    );
}

fn unknown(type_: u32) -> Event {
    Event::Unknown {
        timestamp: 0,
        type_,
    }
}

/// #123 G2a (decision 7): SDL's system theme event, which sdl3 0.22.1 has no
/// variant for, reaches the application so "system" can follow it.
#[test]
fn the_system_theme_event_goes_to_the_application_in_both_states() {
    let event = unknown(sdl3::sys::events::SDL_EVENT_SYSTEM_THEME_CHANGED.0);
    for gui_up in BOTH {
        assert_eq!(route(&event, gui_up), Route::App, "gui up: {gui_up}");
    }
}

#[test]
fn other_unknown_events_are_ignored() {
    let theme = sdl3::sys::events::SDL_EVENT_SYSTEM_THEME_CHANGED.0;
    for type_ in [theme - 1, theme + 1, 0x8000] {
        for gui_up in BOTH {
            assert_eq!(route(&unknown(type_), gui_up), Route::Ignore, "{type_:#x}");
        }
    }
}

/// #123 G2a (decision 11): typed text reaches egui for the volume box while
/// the GUI is up; with it down there is nothing to type into.
#[test]
fn text_goes_to_the_gui_only_while_it_is_up() {
    let event = Event::TextInput {
        timestamp: 0,
        window_id: 1,
        text: "37".to_owned(),
    };
    assert_eq!(route(&event, true), Route::Gui);
    assert_eq!(route(&event, false), Route::Ignore);
}
