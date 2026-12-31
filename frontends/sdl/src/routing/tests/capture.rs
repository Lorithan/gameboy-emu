//! #134 G2b: routing during a capture (docs/tasks/GUI.md, "G2b decisions" 5
//! and 9). Written ahead of implementation; wired in with `mod capture;` at
//! the end of `routing/tests.rs`.
//!
//! While the Controls page waits for a control (`Layer::Capture`), the
//! capture takes the input before hotkeys and egui (G0 decision 7.2):
//! - every key press that is not a repeat, every pad button press but
//!   Guide, and stick motion go to the capture (`Route::Capture`), hotkeys
//!   and reserved keys included: `Application` refuses a reserved one;
//! - every key release goes to the capture too, Escape's included: a key is
//!   committed when it is released ("G2b amendment: a captured key is
//!   committed on release");
//! - Escape, Guide and a mouse click cancel it (`Route::CancelCapture`);
//! - `Application`'s own events still go to it;
//! - everything else (key repeats, pad releases, mouse motion, the wheel,
//!   text) is ignored.

use sdl3::{
    event::{Event, WindowEvent},
    gamepad::{Axis, Button as PadButton},
    joystick::JoystickId,
    keyboard::{Mod, Scancode},
    mouse::{MouseButton, MouseState, MouseWheelDirection},
};

use super::super::{Layer, Route, route};
use super::{ctrl, key_down, key_up, pad_down, pad_up, press, unknown, window};

fn capture(event: &Event) -> Route {
    route(event, Layer::Capture)
}

fn stick(axis: Axis, value: i16) -> Event {
    Event::GamepadAxisMotion {
        timestamp: 0,
        which: JoystickId::from(1),
        axis,
        value,
    }
}

fn click(mouse_btn: MouseButton) -> Event {
    Event::MouseButtonDown {
        timestamp: 0,
        window_id: 1,
        which: 0,
        mouse_btn,
        clicks: 1,
        x: 10.0,
        y: 20.0,
    }
}

#[test]
fn a_key_press_goes_to_the_capture() {
    for scancode in [
        Scancode::K,
        Scancode::Return,
        Scancode::Space,
        Scancode::Up,
        Scancode::LCtrl,
        Scancode::RShift,
        Scancode::Backspace,
        Scancode::O,
        Scancode::P,
    ] {
        assert_eq!(capture(&press(scancode)), Route::Capture, "{scancode:?}");
    }
}

#[test]
fn hotkeys_and_reserved_keys_go_to_the_capture_not_to_their_actions() {
    for (what, event) in [
        ("Ctrl+M", ctrl(Scancode::M)),
        ("Ctrl+P", ctrl(Scancode::P)),
        ("Ctrl+O", ctrl(Scancode::O)),
        ("Ctrl+=", ctrl(Scancode::Equals)),
        ("F11", press(Scancode::F11)),
        ("keypad +", press(Scancode::KpPlus)),
        ("keypad -", press(Scancode::KpMinus)),
    ] {
        assert_eq!(capture(&event), Route::Capture, "{what}");
    }
}

#[test]
fn key_repeats_are_ignored() {
    for (what, event) in [
        ("held K", key_down(Scancode::K, Mod::NOMOD, true)),
        ("held Return", key_down(Scancode::Return, Mod::NOMOD, true)),
        ("held Ctrl+M", key_down(Scancode::M, Mod::LCTRLMOD, true)),
    ] {
        assert_eq!(capture(&event), Route::Ignore, "{what}");
    }
}

#[test]
fn key_releases_go_to_the_capture() {
    for scancode in [
        Scancode::K,
        Scancode::Return,
        Scancode::LCtrl,
        Scancode::M,
        Scancode::Escape,
    ] {
        assert_eq!(capture(&key_up(scancode)), Route::Capture, "{scancode:?}");
    }
}

#[test]
fn escape_cancels_once() {
    assert_eq!(capture(&press(Scancode::Escape)), Route::CancelCapture);
    assert_eq!(
        capture(&key_down(Scancode::Escape, Mod::NOMOD, true)),
        Route::Ignore,
        "a held Escape"
    );
}

#[test]
fn every_pad_button_but_guide_goes_to_the_capture() {
    for button in [
        PadButton::South,
        PadButton::East,
        PadButton::West,
        PadButton::North,
        PadButton::Start,
        PadButton::Back,
        PadButton::DPadUp,
        PadButton::DPadLeft,
        PadButton::LeftShoulder,
        PadButton::RightStick,
        PadButton::Misc1,
    ] {
        assert_eq!(capture(&pad_down(button)), Route::Capture, "{button:?}");
    }
}

#[test]
fn guide_cancels() {
    assert_eq!(capture(&pad_down(PadButton::Guide)), Route::CancelCapture);
}

#[test]
fn pad_button_releases_are_ignored() {
    for button in [PadButton::South, PadButton::East, PadButton::Guide] {
        assert_eq!(capture(&pad_up(button)), Route::Ignore, "{button:?}");
    }
}

#[test]
fn stick_motion_goes_to_the_capture() {
    for (axis, value) in [
        (Axis::LeftX, 30_000),
        (Axis::LeftX, -30_000),
        (Axis::LeftY, 30_000),
        (Axis::LeftX, 0),
    ] {
        assert_eq!(
            capture(&stick(axis, value)),
            Route::Capture,
            "{axis:?} {value}"
        );
    }
}

#[test]
fn a_mouse_click_cancels() {
    for button in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
        assert_eq!(capture(&click(button)), Route::CancelCapture, "{button:?}");
    }
}

#[test]
fn mouse_motion_releases_and_the_wheel_are_ignored() {
    let events = [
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
        Event::MouseButtonUp {
            timestamp: 0,
            window_id: 1,
            which: 0,
            mouse_btn: MouseButton::Left,
            clicks: 1,
            x: 10.0,
            y: 20.0,
        },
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
        Event::TextInput {
            timestamp: 0,
            window_id: 1,
            text: "k".to_owned(),
        },
    ];
    for event in &events {
        assert_eq!(capture(event), Route::Ignore, "{event:?}");
    }
}

#[test]
fn application_events_still_go_to_the_application() {
    let events = [
        Event::Quit { timestamp: 0 },
        window(WindowEvent::FocusLost),
        window(WindowEvent::Resized(800, 600)),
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
        unknown(sdl3::sys::events::SDL_EVENT_SYSTEM_THEME_CHANGED.0),
    ];
    for event in &events {
        assert_eq!(capture(event), Route::App, "{event:?}");
    }
}
