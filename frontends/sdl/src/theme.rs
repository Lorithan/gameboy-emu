use egui::{Color32, Stroke, style::WidgetVisuals};

use crate::display::GREENS;

const fn color([r, g, b, _]: [u8; 4]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const DMG: [Color32; 4] = [
    color(GREENS[3]),
    color(GREENS[2]),
    color(GREENS[1]),
    color(GREENS[0]),
];

const DEEP_RED: Color32 = Color32::from_rgb(0x7A, 0x1F, 0x1F);
const LIGHT_RED: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x70);

/// An Error notice's fill, text and border. Red alone fails red-green colour
/// blindness, so the fill is also far from the Info box in lightness: a deep
/// red under the light mode's light boxes, a light red under the dark mode's
/// dark ones. The text is a DMG shade.
pub fn error_colors(dark: bool) -> (Color32, Color32, Color32) {
    if dark {
        (LIGHT_RED, DMG[0], DEEP_RED)
    } else {
        (DEEP_RED, DMG[3], LIGHT_RED)
    }
}

pub fn info_colors(dark: bool) -> (Color32, Color32, Color32) {
    if dark {
        (DMG[0], DMG[3], DMG[3])
    } else {
        (DMG[3], DMG[0], DMG[0])
    }
}

/// One widget state's colours: its fill, its text (and marks, such as a
/// checkbox's tick or a slider's handle outline) and its outline.
struct State {
    fill: Color32,
    text: Color32,
    outline: Color32,
}

/// Which DMG shade each part of the GUI takes in one theme. Line widths are
/// the same in both themes and are set in `visuals`.
struct Scheme {
    /// Behind everything: the picker and the space around the game.
    panel: Color32,
    /// The menu box and other windows, and their border.
    window: Color32,
    window_border: Color32,
    /// Plain text and the fill and outline of non-interactive frames.
    text: Color32,
    plain_fill: Color32,
    plain_outline: Color32,
    /// Buttons, checkboxes, sliders and boxes at rest, under the pointer, and
    /// pressed or focused (egui's "active").
    resting: State,
    hovered: State,
    focused: State,
    /// A selected button's fill and text, a slider's rail, selected text.
    selection_fill: Color32,
    selection_text: Color32,
}

const DARK: Scheme = Scheme {
    panel: DMG[0],
    window: DMG[0],
    window_border: DMG[2],
    text: DMG[3],
    plain_fill: DMG[0],
    plain_outline: DMG[1],
    resting: State {
        fill: DMG[0],
        text: DMG[2],
        outline: DMG[2],
    },
    hovered: State {
        fill: DMG[1],
        text: DMG[3],
        outline: DMG[3],
    },
    focused: State {
        fill: DMG[2],
        text: DMG[0],
        outline: DMG[3],
    },
    selection_fill: DMG[1],
    selection_text: DMG[3],
};

const LIGHT: Scheme = Scheme {
    panel: DMG[2],
    window: DMG[3],
    window_border: DMG[0],
    text: DMG[0],
    plain_fill: DMG[2],
    plain_outline: DMG[1],
    resting: State {
        fill: DMG[2],
        text: DMG[0],
        outline: DMG[1],
    },
    hovered: State {
        fill: DMG[3],
        text: DMG[0],
        outline: DMG[0],
    },
    focused: State {
        fill: DMG[0],
        text: DMG[3],
        outline: DMG[0],
    },
    selection_fill: DMG[1],
    selection_text: DMG[3],
};

/// A focused widget's outline is thick, and in the shade furthest from the
/// window, so focus shows on every widget, including a selected button, whose
/// fill and text are the selection's.
const FOCUS_RING_WIDTH: f32 = 3.0;

pub fn visuals(dark: bool) -> egui::Visuals {
    let (mut v, scheme) = if dark {
        (egui::Visuals::dark(), &DARK)
    } else {
        (egui::Visuals::light(), &LIGHT)
    };

    v.panel_fill = scheme.panel;
    v.window_fill = scheme.window;
    v.window_stroke = Stroke::new(2.0, scheme.window_border);

    let plain = &mut v.widgets.noninteractive;
    plain.bg_fill = scheme.plain_fill;
    plain.weak_bg_fill = scheme.plain_fill;
    plain.fg_stroke = Stroke::new(1.0, scheme.text);
    plain.bg_stroke = Stroke::new(1.0, scheme.plain_outline);

    set_state(&mut v.widgets.inactive, &scheme.resting, 1.0, 1.0);
    set_state(&mut v.widgets.hovered, &scheme.hovered, 1.5, 1.5);
    set_state(
        &mut v.widgets.active,
        &scheme.focused,
        1.5,
        FOCUS_RING_WIDTH,
    );

    v.selection.bg_fill = scheme.selection_fill;
    v.selection.stroke = Stroke::new(1.5, scheme.selection_text);

    v
}

fn set_state(widget: &mut WidgetVisuals, state: &State, text_width: f32, outline_width: f32) {
    widget.bg_fill = state.fill;
    widget.weak_bg_fill = state.fill;
    widget.fg_stroke = Stroke::new(text_width, state.text);
    widget.bg_stroke = Stroke::new(outline_width, state.outline);
}

#[cfg(test)]
mod tests;
