//! #140: the Controls page's icons (docs/tasks/GUI.md, "#140 decisions" and
//! "#140 test contract"). Written ahead of implementation; wired in with
//! `#[cfg(test)] mod tests;` at the end of `icons.rs`.
//!
//! - Each Game Boy button has an icon of its own.
//! - Keys have no icon. Pad buttons and stick directions have one, chosen by
//!   position: the fourteen common pad buttons each have their own; the rare
//!   ones (Misc 1–6, the paddles, the touchpad) share one; the four stick
//!   directions have their own, unlike any pad button's.
//! - `Icon::paint` draws inside the rect it is given, in the colour it is
//!   given (or transparent), so an icon follows the theme and the focus.
//!
//! Amended for #141: a stick direction's icon shows its side, and the
//! triggers have icons (`axes.rs`); `every_icon()` lists them all.
//!
//! The tests compare icons only; which variants `Icon` has is up to the
//! implementation.

use egui::{Color32, Pos2, Rect, Shape, epaint::ColorMode};
use gameboy_emu::memory::Button;
use sdl3::{gamepad::Button as PadButton, keyboard::Scancode};

use super::{ICON_SIZE, Icon};
use crate::input::{Control, Side, StickDirection};

const GAME_BOY_BUTTONS: [Button; 8] = [
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
    Button::A,
    Button::B,
    Button::Start,
    Button::Select,
];

const COMMON_PAD_BUTTONS: [PadButton; 14] = [
    PadButton::South,
    PadButton::East,
    PadButton::West,
    PadButton::North,
    PadButton::DPadUp,
    PadButton::DPadDown,
    PadButton::DPadLeft,
    PadButton::DPadRight,
    PadButton::LeftShoulder,
    PadButton::RightShoulder,
    PadButton::LeftStick,
    PadButton::RightStick,
    PadButton::Start,
    PadButton::Back,
];

const RARE_PAD_BUTTONS: [PadButton; 11] = [
    PadButton::Misc1,
    PadButton::Misc2,
    PadButton::Misc3,
    PadButton::Misc4,
    PadButton::Misc5,
    PadButton::Misc6,
    PadButton::RightPaddle1,
    PadButton::LeftPaddle1,
    PadButton::RightPaddle2,
    PadButton::LeftPaddle2,
    PadButton::Touchpad,
];

const STICK_DIRECTIONS: [StickDirection; 4] = [
    StickDirection::Up,
    StickDirection::Down,
    StickDirection::Left,
    StickDirection::Right,
];

fn pad(button: PadButton) -> Icon {
    Icon::for_control(Control::Pad(button)).unwrap_or_else(|| panic!("{button:?} has no icon"))
}

fn stick(side: Side, direction: StickDirection) -> Icon {
    Icon::for_control(Control::Stick(side, direction))
        .unwrap_or_else(|| panic!("the {side:?} stick's {direction:?} has no icon"))
}

/// Fails, naming both, if any two of `icons` are the same.
fn all_different<T: std::fmt::Debug>(icons: &[(T, Icon)]) {
    for (i, (a, icon_a)) in icons.iter().enumerate() {
        for (b, icon_b) in &icons[i + 1..] {
            assert_ne!(icon_a, icon_b, "{a:?} and {b:?} share an icon");
        }
    }
}

/// Every icon the page can show: each Game Boy button's, then each pad
/// button's and stick direction's that has one.
fn every_icon() -> Vec<(String, Icon)> {
    let mut icons: Vec<(String, Icon)> = GAME_BOY_BUTTONS
        .iter()
        .map(|&button| (format!("{button:?}"), Icon::for_button(button)))
        .collect();
    let controls = COMMON_PAD_BUTTONS
        .iter()
        .chain(&RARE_PAD_BUTTONS)
        .map(|&button| Control::Pad(button))
        .chain([Side::Left, Side::Right].into_iter().flat_map(|side| {
            STICK_DIRECTIONS
                .iter()
                .map(move |&d| Control::Stick(side, d))
        }))
        .chain([Control::Trigger(Side::Left), Control::Trigger(Side::Right)]);
    for control in controls {
        if let Some(icon) = Icon::for_control(control) {
            icons.push((control.to_string(), icon));
        }
    }
    icons
}

/// What `icon.paint` draws into `rect` in `color`, read back from a bare
/// egui context.
fn painted(icon: Icon, rect: Rect, color: Color32) -> Vec<Shape> {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        icon.paint(ui.painter(), rect, color);
    });
    // No painter here: egui asserts that texture changes are handled.
    output.textures_delta.clear();
    output
        .shapes
        .into_iter()
        .map(|clipped| clipped.shape)
        .collect()
}

fn leaves(shape: &Shape, out: &mut Vec<Shape>) {
    match shape {
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| leaves(shape, out)),
        Shape::Noop => {}
        shape => out.push(shape.clone()),
    }
}

fn solid(color: &ColorMode) -> Option<Color32> {
    match color {
        ColorMode::Solid(color) => Some(*color),
        ColorMode::UV(_) => None,
    }
}

/// Every colour a shape is drawn in, transparent ones left out. A stroke
/// counts only if it has a width.
fn colors(shape: &Shape) -> Vec<Color32> {
    let mut out = Vec::new();
    match shape {
        Shape::Circle(circle) => {
            out.push(circle.fill);
            if circle.stroke.width > 0.0 {
                out.push(circle.stroke.color);
            }
        }
        Shape::Ellipse(ellipse) => {
            out.push(ellipse.fill);
            if ellipse.stroke.width > 0.0 {
                out.push(ellipse.stroke.color);
            }
        }
        Shape::LineSegment { stroke, .. } => {
            if stroke.width > 0.0 {
                out.push(stroke.color);
            }
        }
        Shape::Path(path) => {
            out.push(path.fill);
            if path.stroke.width > 0.0 {
                out.extend(solid(&path.stroke.color));
            }
        }
        Shape::Rect(rect) => {
            out.push(rect.fill);
            if rect.stroke.width > 0.0 {
                out.push(rect.stroke.color);
            }
        }
        Shape::QuadraticBezier(curve) => {
            out.push(curve.fill);
            if curve.stroke.width > 0.0 {
                out.extend(solid(&curve.stroke.color));
            }
        }
        Shape::CubicBezier(curve) => {
            out.push(curve.fill);
            if curve.stroke.width > 0.0 {
                out.extend(solid(&curve.stroke.color));
            }
        }
        Shape::Mesh(mesh) => out.extend(mesh.vertices.iter().map(|vertex| vertex.color)),
        Shape::Text(text) => {
            let fallback = text.override_text_color.unwrap_or(text.fallback_color);
            for row in &text.galley.rows {
                for vertex in &row.visuals.mesh.vertices {
                    out.push(if vertex.color == Color32::PLACEHOLDER {
                        fallback
                    } else {
                        vertex.color
                    });
                }
            }
        }
        _ => {}
    }
    out.retain(|color| color.a() > 0);
    out
}

fn rect_at(x: f32, y: f32) -> Rect {
    Rect::from_min_size(Pos2::new(x, y), egui::Vec2::splat(ICON_SIZE))
}

#[test]
fn the_game_boy_buttons_have_eight_different_icons() {
    let icons: Vec<(Button, Icon)> = GAME_BOY_BUTTONS
        .iter()
        .map(|&button| (button, Icon::for_button(button)))
        .collect();
    all_different(&icons);
}

#[test]
fn keys_have_no_icon() {
    for key in [
        Scancode::K,
        Scancode::X,
        Scancode::Up,
        Scancode::Down,
        Scancode::Left,
        Scancode::Right,
        Scancode::LCtrl,
        Scancode::RShift,
        Scancode::Return,
        Scancode::Backspace,
        Scancode::Escape,
        Scancode::_1,
    ] {
        assert_eq!(Icon::for_control(Control::Key(key)), None, "{key:?}");
    }
}

#[test]
fn the_common_pad_buttons_have_fourteen_different_icons() {
    let icons: Vec<(PadButton, Icon)> = COMMON_PAD_BUTTONS
        .iter()
        .map(|&button| (button, pad(button)))
        .collect();
    all_different(&icons);
}

#[test]
fn the_rare_pad_buttons_share_one_icon_unlike_any_common_one() {
    let shared = pad(RARE_PAD_BUTTONS[0]);
    for button in RARE_PAD_BUTTONS {
        assert_eq!(pad(button), shared, "{button:?}");
    }
    for button in COMMON_PAD_BUTTONS {
        assert_ne!(pad(button), shared, "{button:?} has the shared icon");
    }
}

#[test]
fn the_stick_directions_have_four_icons_of_their_own() {
    let icons: Vec<(StickDirection, Icon)> = STICK_DIRECTIONS
        .iter()
        .map(|&direction| (direction, stick(Side::Left, direction)))
        .collect();
    all_different(&icons);
    for direction in STICK_DIRECTIONS {
        for button in COMMON_PAD_BUTTONS.iter().chain(&RARE_PAD_BUTTONS) {
            assert_ne!(
                stick(Side::Left, direction),
                pad(*button),
                "Stick {direction:?} and {button:?} share an icon"
            );
        }
    }
}

#[test]
fn every_icon_draws_something_inside_its_rect() {
    // Away from the origin, so a shape drawn at a fixed place shows up.
    let rect = rect_at(40.0, 25.0);
    for (name, icon) in every_icon() {
        let mut shapes = Vec::new();
        for shape in painted(icon, rect, Color32::WHITE) {
            leaves(&shape, &mut shapes);
        }
        let visible: Vec<&Shape> = shapes.iter().filter(|s| !colors(s).is_empty()).collect();
        assert!(!visible.is_empty(), "{name}: nothing drawn");
        for shape in visible {
            let bounds = shape.visual_bounding_rect();
            assert!(
                rect.expand(1.0).contains_rect(bounds),
                "{name}: {bounds:?} outside {rect:?}"
            );
        }
    }
}

#[test]
fn every_icon_draws_only_in_the_colour_it_is_given() {
    let rect = rect_at(10.0, 10.0);
    for color in [
        Color32::from_rgb(0x12, 0x34, 0x56),
        Color32::from_rgb(0xC0, 0xA0, 0x30),
    ] {
        for (name, icon) in every_icon() {
            let mut shapes = Vec::new();
            for shape in painted(icon, rect, color) {
                leaves(&shape, &mut shapes);
            }
            for shape in &shapes {
                for drawn in colors(shape) {
                    assert_eq!(drawn, color, "{name}: a part drawn in {drawn:?}");
                }
            }
        }
    }
}

mod axes;
