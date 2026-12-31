//! Small icons for the Controls page, painted with egui shapes so they take
//! the button's text colour in either theme and stay sharp at every scale.

use std::f32::consts::FRAC_PI_2;

use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};
use gameboy_emu::memory::Button;
use sdl3::gamepad::Button as PadButton;

use crate::input::{Control, Side, StickDirection};

/// The side of the square an icon is drawn in, in points.
pub const ICON_SIZE: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// A D-pad with one arm pressed: the Game Boy's and a pad's.
    DPad(Direction),
    /// The Game Boy's A or B: a round button with its letter.
    GameBoyA,
    GameBoyB,
    /// The Game Boy's Start and Select: slanted pills.
    GameBoyStart,
    GameBoySelect,
    /// A pad's four face buttons as a diamond, one pressed.
    Face(Direction),
    Shoulder(Side),
    StickClick(Side),
    PadStart,
    PadBack,
    /// A stick pushed one way.
    Stick(Side, Direction),
    Trigger(Side),
    /// Every other pad button: misc, paddles, touchpad.
    OtherPadButton,
}

impl Icon {
    pub fn for_button(button: Button) -> Icon {
        match button {
            Button::Up => Icon::DPad(Direction::Up),
            Button::Down => Icon::DPad(Direction::Down),
            Button::Left => Icon::DPad(Direction::Left),
            Button::Right => Icon::DPad(Direction::Right),
            Button::A => Icon::GameBoyA,
            Button::B => Icon::GameBoyB,
            Button::Start => Icon::GameBoyStart,
            Button::Select => Icon::GameBoySelect,
        }
    }

    /// `None` for keys: their chips are text only.
    pub fn for_control(control: Control) -> Option<Icon> {
        let icon = match control {
            Control::Key(_) => return None,
            Control::Stick(side, direction) => Icon::Stick(
                side,
                match direction {
                    StickDirection::Up => Direction::Up,
                    StickDirection::Down => Direction::Down,
                    StickDirection::Left => Direction::Left,
                    StickDirection::Right => Direction::Right,
                },
            ),
            Control::Trigger(side) => Icon::Trigger(side),
            Control::Pad(button) => match button {
                PadButton::North => Icon::Face(Direction::Up),
                PadButton::South => Icon::Face(Direction::Down),
                PadButton::West => Icon::Face(Direction::Left),
                PadButton::East => Icon::Face(Direction::Right),
                PadButton::DPadUp => Icon::DPad(Direction::Up),
                PadButton::DPadDown => Icon::DPad(Direction::Down),
                PadButton::DPadLeft => Icon::DPad(Direction::Left),
                PadButton::DPadRight => Icon::DPad(Direction::Right),
                PadButton::LeftShoulder => Icon::Shoulder(Side::Left),
                PadButton::RightShoulder => Icon::Shoulder(Side::Right),
                PadButton::LeftStick => Icon::StickClick(Side::Left),
                PadButton::RightStick => Icon::StickClick(Side::Right),
                PadButton::Start => Icon::PadStart,
                PadButton::Back => Icon::PadBack,
                _ => Icon::OtherPadButton,
            },
        };
        Some(icon)
    }

    /// Draws the icon inside `rect`, in `color` only.
    pub fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        // Drawn on a 16 × 16 grid, scaled to the rect.
        let unit = rect.width() / ICON_SIZE;
        let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
        let line = Stroke::new(1.25 * unit, color);
        let letter = |text: &str, centre: Pos2, size: f32| {
            painter.text(
                centre,
                Align2::CENTER_CENTER,
                text,
                FontId::proportional(size * unit),
                color,
            );
        };

        match self {
            Icon::DPad(pressed) => {
                // A plus sign's outline, its arms 5 wide.
                let outline = [
                    (5.5, 1.0),
                    (10.5, 1.0),
                    (10.5, 5.5),
                    (15.0, 5.5),
                    (15.0, 10.5),
                    (10.5, 10.5),
                    (10.5, 15.0),
                    (5.5, 15.0),
                    (5.5, 10.5),
                    (1.0, 10.5),
                    (1.0, 5.5),
                    (5.5, 5.5),
                ];
                let points = outline.iter().map(|&(x, y)| at(x, y)).collect();
                painter.add(Shape::closed_line(points, line));
                let arm = match pressed {
                    Direction::Up => (at(5.5, 1.0), at(10.5, 5.5)),
                    Direction::Down => (at(5.5, 10.5), at(10.5, 15.0)),
                    Direction::Left => (at(1.0, 5.5), at(5.5, 10.5)),
                    Direction::Right => (at(10.5, 5.5), at(15.0, 10.5)),
                };
                painter.rect_filled(Rect::from_two_pos(arm.0, arm.1), 0.0, color);
            }
            Icon::GameBoyA | Icon::GameBoyB => {
                painter.circle_stroke(at(8.0, 8.0), 6.75 * unit, line);
                let text = if self == Icon::GameBoyA { "A" } else { "B" };
                letter(text, at(8.0, 8.25), 9.0);
            }
            Icon::GameBoyStart | Icon::GameBoySelect => {
                // A pill slanted up to the right, as on the Game Boy.
                let pill = [at(3.0, 11.0), at(13.0, 5.0)];
                if self == Icon::GameBoyStart {
                    painter.line_segment(pill, Stroke::new(4.0 * unit, color));
                    painter.circle_filled(pill[0], 2.0 * unit, color);
                    painter.circle_filled(pill[1], 2.0 * unit, color);
                } else {
                    // Select: the same pill, drawn as an outline.
                    let (low, high) = (pill[0], pill[1]);
                    let along = (high - low).angle();
                    let radius = 2.35 * unit;
                    let half_circle = |centre: Pos2, start: f32| {
                        (0..=8).map(move |i| {
                            centre
                                + Vec2::angled(start + std::f32::consts::PI * i as f32 / 8.0)
                                    * radius
                        })
                    };
                    // Round the far end, then back round the near one.
                    let points = half_circle(high, along - FRAC_PI_2)
                        .chain(half_circle(low, along + FRAC_PI_2))
                        .collect();
                    painter.add(Shape::closed_line(points, line));
                }
            }
            Icon::Face(pressed) => {
                for (direction, x, y) in [
                    (Direction::Up, 8.0, 3.0),
                    (Direction::Down, 8.0, 13.0),
                    (Direction::Left, 3.0, 8.0),
                    (Direction::Right, 13.0, 8.0),
                ] {
                    if direction == pressed {
                        painter.circle_filled(at(x, y), 2.75 * unit, color);
                    } else {
                        painter.circle_stroke(at(x, y), 2.25 * unit, line);
                    }
                }
            }
            Icon::Shoulder(side) => {
                // A bumper: a bar rounded on top, with L or R under it.
                let bar = Rect::from_two_pos(at(1.5, 1.5), at(14.5, 6.0));
                painter.rect_filled(bar, 2.0 * unit, color);
                let text = if side == Side::Left { "L" } else { "R" };
                letter(text, at(8.0, 11.0), 8.0);
            }
            Icon::StickClick(side) => {
                // A stick pressed in: its ring, with L or R.
                painter.circle_stroke(at(8.0, 8.0), 6.75 * unit, line);
                let text = if side == Side::Left { "L" } else { "R" };
                letter(text, at(8.0, 8.25), 8.0);
            }
            Icon::PadStart => {
                // Play: a triangle pointing right.
                let points = vec![at(5.0, 3.0), at(13.0, 8.0), at(5.0, 13.0)];
                painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
            }
            Icon::PadBack => {
                // Back: a triangle pointing left, outlined.
                let points = vec![at(11.0, 3.0), at(3.0, 8.0), at(11.0, 13.0)];
                painter.add(Shape::closed_line(points, line));
            }
            Icon::Stick(side, direction) => {
                // The stick's ring, its head pushed one way and its side opposite.
                painter.circle_stroke(at(8.0, 8.0), 6.75 * unit, line);
                let (dx, dy) = match direction {
                    Direction::Up => (0.0, -1.0),
                    Direction::Down => (0.0, 1.0),
                    Direction::Left => (-1.0, 0.0),
                    Direction::Right => (1.0, 0.0),
                };
                painter.circle_filled(at(8.0 + 3.0 * dx, 8.0 + 3.0 * dy), 3.25 * unit, color);
                let text = if side == Side::Left { "L" } else { "R" };
                letter(text, at(8.0 - 3.5 * dx, 8.25 - 3.5 * dy), 6.0);
            }
            Icon::Trigger(side) => {
                // A trigger: a tall rounded key, outlined, with L or R inside.
                let key = Rect::from_two_pos(at(3.5, 1.0), at(12.5, 15.0));
                painter.rect_stroke(key, 4.0 * unit, line, StrokeKind::Inside);
                let text = if side == Side::Left { "L" } else { "R" };
                letter(text, at(8.0, 8.75), 8.0);
            }
            Icon::OtherPadButton => {
                // A rounded square with three dots: "another button".
                let square = Rect::from_two_pos(at(1.5, 3.5), at(14.5, 12.5));
                painter.rect_stroke(square, 2.0 * unit, line, StrokeKind::Inside);
                for x in [5.0, 8.0, 11.0] {
                    painter.circle_filled(at(x, 8.0), 1.1 * unit, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
