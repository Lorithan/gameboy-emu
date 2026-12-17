use egui::Color32;

const DMG: [Color32; 4] = [
    Color32::from_rgb(0x0F, 0x38, 0x0F),
    Color32::from_rgb(0x30, 0x62, 0x30),
    Color32::from_rgb(0x8B, 0xAC, 0x0F),
    Color32::from_rgb(0x9B, 0xBC, 0x0F),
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

pub fn visuals(dark: bool) -> egui::Visuals {
    if dark {
        let mut v = egui::Visuals::dark();
        v.panel_fill = DMG[0];
        v.window_fill = DMG[0];
        v.window_stroke = egui::Stroke::new(2.0, DMG[2]);
        v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, DMG[3]);
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, DMG[1]);
        v.widgets.noninteractive.bg_fill = DMG[0];
        v.widgets.noninteractive.weak_bg_fill = DMG[0];
        v.widgets.inactive.bg_fill = DMG[0];
        v.widgets.inactive.weak_bg_fill = DMG[0];
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, DMG[2]);
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, DMG[2]);
        v.widgets.hovered.bg_fill = DMG[1];
        v.widgets.hovered.weak_bg_fill = DMG[1];
        v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, DMG[3]);
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.5, DMG[3]);
        v.widgets.active.bg_fill = DMG[2];
        v.widgets.active.weak_bg_fill = DMG[2];
        v.widgets.active.fg_stroke = egui::Stroke::new(1.5, DMG[0]);
        v.widgets.active.bg_stroke = egui::Stroke::new(1.5, DMG[0]);
        v.selection.bg_fill = DMG[1];
        v.selection.stroke = egui::Stroke::new(1.5, DMG[3]);

        v
    } else {
        let mut v = egui::Visuals::light();
        v.panel_fill = DMG[2];
        v.window_fill = DMG[3];
        v.window_stroke = egui::Stroke::new(2.0, DMG[0]);
        v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, DMG[0]);
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, DMG[1]);
        v.widgets.noninteractive.bg_fill = DMG[2];
        v.widgets.noninteractive.weak_bg_fill = DMG[2];
        v.widgets.inactive.bg_fill = DMG[2];
        v.widgets.inactive.weak_bg_fill = DMG[2];
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, DMG[0]);
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, DMG[1]);
        v.widgets.hovered.bg_fill = DMG[3];
        v.widgets.hovered.weak_bg_fill = DMG[3];
        v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, DMG[0]);
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.5, DMG[0]);
        v.widgets.active.bg_fill = DMG[0];
        v.widgets.active.weak_bg_fill = DMG[0];
        v.widgets.active.fg_stroke = egui::Stroke::new(1.5, DMG[3]);
        v.widgets.active.bg_stroke = egui::Stroke::new(1.5, DMG[3]);
        v.selection.bg_fill = DMG[1];
        v.selection.stroke = egui::Stroke::new(1.5, DMG[3]);

        v
    }
}

#[cfg(test)]
mod tests;
