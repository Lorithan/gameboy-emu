//! #140: icons on the Controls page (docs/tasks/GUI.md, "#140 decisions"
//! and "#140 test contract"). Written ahead of implementation; wired in with
//! `mod icons;` at the end of `gui/tests/menu/controls.rs`.
//!
//! - A pad button's or stick direction's chip shows `short_label()` and
//!   " ×", with its icon to the left of the text, inside the chip, on the
//!   text's centre line. A key's chip shows its label and no icon.
//! - Each row's name has its Game Boy button's icon to its left, on the
//!   name's centre line, and both fit a column before the row's "+ Add":
//!   every row's "+ Add" starts at the same place.
//! - An icon is drawn in its chip's text colour, focused or not, in both
//!   themes.
//!
//! Amended for #141: the right stick's and the triggers' chips show their
//! short labels ("R up", "Left trigger") with an icon too.
//!
//! An icon is read back as the drawn shapes no larger than `ICON_SIZE`, its
//! letters included (text shorter than `ICON_SIZE`): chip frames, bands, and
//! chip and name text are larger.

use egui::{Color32, Rect, Shape, epaint::ColorMode};
use gameboy_emu::memory::Button;

use super::super::Right;
use super::{Menu, ORDER, on_controls_with, view};
use crate::bindings::Bindings;
use crate::icons::ICON_SIZE;
use crate::input::Control;

const NAMES: [&str; 8] = ["Up", "Down", "Left", "Right", "A", "B", "Start", "Select"];

struct Text {
    text: String,
    rect: Rect,
    color: Color32,
}

struct Drawn {
    texts: Vec<Text>,
    /// Shapes other than text, no larger than an icon: the icons.
    small: Vec<(Rect, Vec<Color32>)>,
    /// Visible rects larger than an icon: bands, chip frames, buttons.
    boxes: Vec<Rect>,
    /// Filled rects, for finding each row's band.
    fills: Vec<Rect>,
}

/// One more frame of the menu as it stands, taken apart.
fn draw(menu: &mut Menu) -> Drawn {
    menu.frame();
    let (mut output, _) = menu.gui.run(
        menu.size,
        view(menu.in_game, &menu.library),
        false,
        Vec::new(),
        &menu.settings,
    );
    output.textures_delta.clear();
    let mut drawn = Drawn {
        texts: Vec::new(),
        small: Vec::new(),
        boxes: Vec::new(),
        fills: Vec::new(),
    };
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut drawn);
    }
    drawn
}

fn collect(shape: &Shape, drawn: &mut Drawn) {
    match shape {
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, drawn)),
        Shape::Text(text) => {
            let rect = Rect::from_min_size(text.pos, text.galley.size());
            if rect.height() < ICON_SIZE {
                // A letter inside an icon ("A", "L"): chip and name text is
                // taller.
                drawn.small.push((rect, vec![text_color(text)]));
            } else {
                drawn.texts.push(Text {
                    text: text.galley.text().to_owned(),
                    rect,
                    color: text_color(text),
                });
            }
        }
        shape => {
            let colors = colors(shape);
            if colors.is_empty() {
                return;
            }
            let bounds = shape.visual_bounding_rect();
            if bounds.width() <= ICON_SIZE + 2.0 && bounds.height() <= ICON_SIZE + 2.0 {
                drawn.small.push((bounds, colors));
            } else if let Shape::Rect(rect) = shape {
                drawn.boxes.push(rect.rect);
                if rect.fill.a() > 0 {
                    drawn.fills.push(rect.rect);
                }
            }
        }
    }
}

/// The colour a widget's text is drawn in.
fn text_color(text: &egui::epaint::TextShape) -> Color32 {
    let fallback = text.override_text_color.unwrap_or(text.fallback_color);
    text.galley
        .rows
        .iter()
        .flat_map(|row| row.visuals.mesh.vertices.iter())
        .map(|vertex| vertex.color)
        .find(|&color| color != Color32::PLACEHOLDER)
        .unwrap_or(fallback)
}

fn solid(color: &ColorMode) -> Option<Color32> {
    match color {
        ColorMode::Solid(color) => Some(*color),
        ColorMode::UV(_) => None,
    }
}

/// Every colour a shape is drawn in, transparent ones left out.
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
        _ => {}
    }
    out.retain(|color| color.a() > 0);
    out
}

impl Drawn {
    fn text(&self, text: &str) -> &Text {
        self.texts
            .iter()
            .find(|shown| shown.text == text)
            .unwrap_or_else(|| panic!("{text} not drawn"))
    }

    /// The smallest filled rect around the row's name.
    fn band(&self, name: &str) -> Rect {
        let label = self.text(name).rect;
        self.fills
            .iter()
            .filter(|fill| fill.contains_rect(label))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .copied()
            .unwrap_or_else(|| panic!("no band under {name}"))
    }

    /// Each control of a row with its chip's text, in the layout's order.
    fn chips(&self, layout: &Bindings, button: Button, name: &str) -> Vec<(Control, &Text)> {
        let band = self.band(name);
        let mut inside: Vec<&Text> = self
            .texts
            .iter()
            .filter(|shown| shown.text != name && shown.text != "+ Add")
            .filter(|shown| band.contains_rect(shown.rect))
            .collect();
        inside.sort_by(|a, b| {
            let line = |t: &Text| (t.rect.center().y / 4.0).round() as i32;
            line(a)
                .cmp(&line(b))
                .then(a.rect.left().total_cmp(&b.rect.left()))
        });
        let controls = layout.controls(button);
        assert_eq!(
            inside.len(),
            controls.len(),
            "{name}: {:?}",
            inside.iter().map(|t| &t.text).collect::<Vec<_>>()
        );
        controls.iter().copied().zip(inside).collect()
    }

    /// The icon just to the left of a piece of text, on its line: the
    /// bounds of the small shapes there, and their colours.
    fn icon_left_of(&self, text: Rect) -> Option<(Rect, Vec<Color32>)> {
        let half = ICON_SIZE / 2.0 + 1.5;
        let mut found: Option<(Rect, Vec<Color32>)> = None;
        for (bounds, colors) in &self.small {
            let beside = bounds.right() <= text.left() + 0.5
                && bounds.left() >= text.left() - ICON_SIZE - 12.0
                && bounds.top() >= text.center().y - half
                && bounds.bottom() <= text.center().y + half;
            if beside {
                let (rect, all) = found.get_or_insert((*bounds, Vec::new()));
                *rect = rect.union(*bounds);
                all.extend(colors);
            }
        }
        found
    }

    /// The smallest box larger than an icon around a piece of text.
    fn frame_around(&self, text: Rect) -> Rect {
        self.boxes
            .iter()
            .filter(|frame| frame.contains_rect(text))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .copied()
            .expect("no frame around the text")
    }
}

fn has_icon(control: Control) -> bool {
    !matches!(control, Control::Key(_))
}

fn assert_on_line(icon: Rect, text: Rect, what: &str) {
    assert!(
        icon.width() <= ICON_SIZE + 1.0 && icon.height() <= ICON_SIZE + 1.0,
        "{what}: icon {icon:?} larger than {ICON_SIZE}"
    );
    assert!(
        (icon.center().y - text.center().y).abs() <= 1.0,
        "{what}: icon centred at {}, text at {}",
        icon.center().y,
        text.center().y
    );
}

#[test]
fn a_pad_or_stick_chip_shows_its_short_label_with_an_icon_to_the_left() {
    let layout = Bindings::default();
    let drawn = draw(&mut on_controls_with(layout.clone()));
    let mut seen = 0;
    for (button, name) in ORDER.into_iter().zip(NAMES) {
        for (control, text) in drawn.chips(&layout, button, name) {
            if !has_icon(control) {
                continue;
            }
            seen += 1;
            assert_eq!(text.text, format!("{} \u{d7}", control.short_label()));
            let (icon, _) = drawn
                .icon_left_of(text.rect)
                .unwrap_or_else(|| panic!("{control}: no icon"));
            assert_on_line(icon, text.rect, &control.to_string());
            let frame = drawn.frame_around(text.rect);
            assert!(
                frame.expand(0.5).contains_rect(icon),
                "{control}: icon {icon:?} outside its chip {frame:?}"
            );
        }
    }
    assert_eq!(seen, 12, "pad and stick chips in the default layout");
}

#[test]
fn right_stick_and_trigger_chips_show_their_short_labels_with_an_icon() {
    let named = |names: &[&str]| -> Vec<Control> {
        names.iter().map(|name| name.parse().unwrap()).collect()
    };
    let layout = Bindings::new([
        (
            Button::Up,
            named(&["key:W", "right_stick:up", "left_stick:up"]),
        ),
        (Button::Down, named(&["right_stick:down"])),
        (Button::Left, named(&["right_stick:left"])),
        (Button::Right, named(&["right_stick:right"])),
        (Button::A, named(&["trigger:left"])),
        (Button::B, named(&["trigger:right"])),
    ])
    .unwrap();
    let drawn = draw(&mut on_controls_with(layout.clone()));
    let mut shown = Vec::new();
    for (button, name) in ORDER.into_iter().zip(NAMES) {
        for (control, text) in drawn.chips(&layout, button, name) {
            if !has_icon(control) {
                continue;
            }
            shown.push(text.text.clone());
            assert_eq!(text.text, format!("{} \u{d7}", control.short_label()));
            let (icon, _) = drawn
                .icon_left_of(text.rect)
                .unwrap_or_else(|| panic!("{control}: no icon"));
            assert_on_line(icon, text.rect, &control.to_string());
            let frame = drawn.frame_around(text.rect);
            assert!(
                frame.expand(0.5).contains_rect(icon),
                "{control}: icon {icon:?} outside its chip {frame:?}"
            );
        }
    }
    assert_eq!(
        shown,
        [
            "R up \u{d7}",
            "L up \u{d7}",
            "R down \u{d7}",
            "R left \u{d7}",
            "R right \u{d7}",
            "Left trigger \u{d7}",
            "Right trigger \u{d7}",
        ]
    );
}

#[test]
fn a_key_chip_has_no_icon() {
    let layout = Bindings::default();
    let drawn = draw(&mut on_controls_with(layout.clone()));
    for (button, name) in ORDER.into_iter().zip(NAMES) {
        for (control, text) in drawn.chips(&layout, button, name) {
            if has_icon(control) {
                continue;
            }
            assert_eq!(text.text, format!("{} \u{d7}", control.label()));
            assert!(
                drawn.icon_left_of(text.rect).is_none(),
                "{control}: an icon beside a key"
            );
        }
    }
}

#[test]
fn every_rows_name_has_an_icon_to_its_left() {
    let drawn = draw(&mut on_controls_with(Bindings::default()));
    for name in NAMES {
        let text = drawn.text(name).rect;
        let (icon, _) = drawn
            .icon_left_of(text)
            .unwrap_or_else(|| panic!("{name}: no icon"));
        assert_on_line(icon, text, name);
        assert!(
            drawn.band(name).contains_rect(icon),
            "{name}: icon outside its band"
        );
    }
}

#[test]
fn an_icon_takes_its_chips_text_colour_focused_or_not_in_both_themes() {
    let layout = Bindings::default();
    for dark in [true, false] {
        let mut menu = on_controls_with(layout.clone());
        menu.gui.set_theme(dark);
        let drawn = draw(&mut menu);
        let mut resting = None;
        for (button, name) in ORDER.into_iter().zip(NAMES) {
            for (control, text) in drawn.chips(&layout, button, name) {
                if !has_icon(control) {
                    continue;
                }
                let (_, colors) = drawn.icon_left_of(text.rect).unwrap();
                for color in colors {
                    assert_eq!(color, text.color, "dark {dark}: {control}");
                }
                resting = Some(text.color);
            }
        }

        // Up's row is W, Up, D-pad up, Stick up: three Rights focus D-pad up.
        menu.keys(&[Right, Right, Right]);
        let drawn = draw(&mut menu);
        let (control, text) = drawn.chips(&layout, Button::Up, "Up")[2];
        assert_eq!(control.short_label(), "D-pad up");
        assert_ne!(
            Some(text.color),
            resting,
            "dark {dark}: the focused chip's text colour should differ"
        );
        let (_, colors) = drawn.icon_left_of(text.rect).unwrap();
        for color in colors {
            assert_eq!(color, text.color, "dark {dark}: focused {control}");
        }
    }
}

#[test]
fn the_names_and_their_icons_fit_a_column_before_add_and_no_default_row_wraps() {
    let layout = Bindings::default();
    let drawn = draw(&mut on_controls_with(layout.clone()));
    let mut add_lefts = Vec::new();
    for (button, name) in ORDER.into_iter().zip(NAMES) {
        let text = drawn.text(name).rect;
        let band = drawn.band(name);
        let add = drawn
            .texts
            .iter()
            .filter(|shown| shown.text == "+ Add" && band.contains_rect(shown.rect))
            .map(|shown| drawn.frame_around(shown.rect))
            .next()
            .unwrap_or_else(|| panic!("{name}: no + Add"));
        let (icon, _) = drawn.icon_left_of(text).unwrap();
        assert!(
            text.right() <= add.left() && icon.right() <= add.left(),
            "{name}: name {text:?} or icon {icon:?} reaches + Add {add:?}"
        );
        add_lefts.push(add.left());
        for (control, chip) in drawn.chips(&layout, button, name) {
            assert!(
                (chip.rect.center().y - text.center().y).abs() < 0.5,
                "{name}: {control} wrapped"
            );
        }
    }
    // A column: every row's "+ Add" starts at the same place.
    for left in &add_lefts {
        assert!(
            (left - add_lefts[0]).abs() < 0.5,
            "+ Add starts at {add_lefts:?}"
        );
    }
}
