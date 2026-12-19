use std::{collections::HashMap, time::Instant};

use egui::Visuals;
use sdl3::{
    gamepad::Button,
    keyboard::{Mod, Scancode},
    mouse::{MouseButton, MouseWheelDirection},
    pixels::{FColor, PixelFormat},
    rect::Rect,
    render::{BlendMode, Canvas, FPoint, Texture, TextureCreator, Vertex},
    video::{Window, WindowContext},
};

use crate::{
    Notice, NoticeKind, Sdl3Event,
    audio::MAX_VOLUME,
    input::{StickChange, StickDirection},
    repeat::KeyRepeat,
    scale::current_scale,
    settings::{ALL_PALETTES, ALL_THEMES, SettingChange, Settings},
    theme::{error_colors, info_colors, visuals},
};

pub type GuiTextures<'a> = HashMap<egui::TextureId, Texture<'a>>;

const BACKDROP: egui::Color32 = egui::Color32::from_rgba_unmultiplied_const(0x0F, 0x38, 0x0F, 160);
/// The menu box's width, the same on every page so it does not jump.
const MENU_WIDTH: f32 = 280.0;
const NOTICE_OUTLINE_WIDTH: f32 = 3.0;
/// The smallest window scale offered.
const MIN_SCALE: u8 = 2;

pub fn pad_key(button: Button) -> Option<egui::Key> {
    match button {
        Button::DPadDown => Some(egui::Key::ArrowDown),
        Button::DPadUp => Some(egui::Key::ArrowUp),
        Button::DPadRight => Some(egui::Key::ArrowRight),
        Button::DPadLeft => Some(egui::Key::ArrowLeft),
        Button::South => Some(egui::Key::Enter),
        _ => None,
    }
}

pub fn stick_key(direction: StickDirection) -> egui::Key {
    match direction {
        StickDirection::Up => egui::Key::ArrowUp,
        StickDirection::Down => egui::Key::ArrowDown,
        StickDirection::Left => egui::Key::ArrowLeft,
        StickDirection::Right => egui::Key::ArrowRight,
    }
}

fn egui_key(scancode: Scancode) -> Option<egui::Key> {
    match scancode {
        Scancode::Up | Scancode::W => Some(egui::Key::ArrowUp),
        Scancode::Down | Scancode::S => Some(egui::Key::ArrowDown),
        Scancode::Left | Scancode::A => Some(egui::Key::ArrowLeft),
        Scancode::Right | Scancode::D => Some(egui::Key::ArrowRight),
        Scancode::Return | Scancode::KpEnter => Some(egui::Key::Enter),
        Scancode::Space => Some(egui::Key::Space),
        Scancode::Tab => Some(egui::Key::Tab),
        Scancode::Backspace => Some(egui::Key::Backspace),
        Scancode::Delete => Some(egui::Key::Delete),
        Scancode::Home => Some(egui::Key::Home),
        Scancode::End => Some(egui::Key::End),
        _ => None,
    }
}

fn egui_modifiers(keymod: Mod) -> egui::Modifiers {
    let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
    egui::Modifiers {
        alt: keymod.intersects(Mod::LALTMOD | Mod::RALTMOD),
        ctrl,
        shift: keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD),
        mac_cmd: false,
        command: ctrl,
    }
}

fn egui_button(button: MouseButton) -> Option<egui::PointerButton> {
    match button {
        MouseButton::Left => Some(egui::PointerButton::Primary),
        MouseButton::Right => Some(egui::PointerButton::Secondary),
        MouseButton::Middle => Some(egui::PointerButton::Middle),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuChoice {
    Resume,
    ToPicker,
    Setting { change: SettingChange, save: bool },
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Setting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageAction {
    Choice(MenuChoice),
    Open(Page),
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    First,
    Settings,
}

pub struct Gui {
    ctx: egui::Context,
    pending: Vec<egui::Event>,
    ppp: f32,
    start: Instant,
    menu: Option<Page>,
    focus: Option<Focus>,
    repeat: KeyRepeat,
    /// The largest window scale that fits on the display, the last one the
    /// row offers.
    largest_scale: u8,
}

impl Gui {
    pub fn new(ppp: f32, dark: bool) -> Self {
        let ctx = egui::Context::default();
        ctx.set_visuals(visuals(dark));
        set_sizes(&ctx);

        Self {
            ctx,
            pending: Vec::new(),
            ppp,
            start: Instant::now(),
            menu: None,
            focus: None,
            repeat: KeyRepeat::new(),
            largest_scale: Settings::default().scale,
        }
    }

    pub fn run(
        &mut self,
        (w, h): (u32, u32),
        in_game: bool,
        paused: bool,
        shown: Vec<&Notice>,
        settings: &Settings,
    ) -> (egui::FullOutput, Option<MenuChoice>) {
        if let Some(key) = self.repeat.due(Instant::now()) {
            self.pending.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: true,
                modifiers: egui::Modifiers::NONE,
            });
        }
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(w as f32, h as f32) / self.ppp,
            )),
            time: Some(self.start.elapsed().as_secs_f64()),
            events: std::mem::take(&mut self.pending),
            ..Default::default()
        };
        raw.viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(self.ppp);

        let show_menu = self.menu;
        let scales = Scales {
            largest: self.largest_scale,
            current: current_scale((w, h), settings.fullscreen, settings.scale),
        };
        let focus = std::mem::take(&mut self.focus);
        let mut choice = None;
        let mut page_action = None;
        let output = self.ctx.run_ui(raw, |ui| {
            page_action = match show_menu {
                Some(Page::Main) => menu(ui, in_game, focus),
                Some(Page::Setting) => settings_menu(ui, focus.is_some(), settings, scales),
                None => None,
            };
            if paused {
                paused_label(ui);
            }
            notices(ui, shown.clone(), w as f32 / self.ppp);

            if let Some(due) = self.repeat.next_due() {
                self.ctx
                    .request_repaint_after(due.saturating_duration_since(Instant::now()));
            }
        });

        match page_action {
            Some(PageAction::Open(page)) => {
                self.menu = Some(page);
                self.focus = Some(Focus::First);
            }
            Some(PageAction::Choice(menu_choice)) => choice = Some(menu_choice),
            Some(PageAction::Back) => {
                self.back();
            }
            None => {}
        }

        (output, choice)
    }

    pub fn tessellate(&self, output: &mut egui::FullOutput) -> Vec<egui::ClippedPrimitive> {
        let shapes = std::mem::take(&mut output.shapes);
        self.ctx.tessellate(shapes, output.pixels_per_point)
    }

    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }

    pub fn set_menu(&mut self, open: bool) {
        if open && self.menu.is_none() {
            self.focus = Some(Focus::First);
            self.menu = Some(Page::Main);
        } else if !open {
            self.menu = None;
            self.repeat.clear();
        }
    }

    pub fn back(&mut self) -> bool {
        if self.ctx.text_edit_focused() {
            self.pending.push(egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
            return true;
        }

        if self.menu == Some(Page::Setting) {
            self.menu = Some(Page::Main);
            self.focus = Some(Focus::Settings);
            true
        } else {
            false
        }
    }

    pub fn set_theme(&mut self, dark: bool) {
        self.ctx.set_visuals(visuals(dark));
    }

    pub fn wants_text(&self) -> bool {
        self.ctx.text_edit_focused()
    }

    fn key(&mut self, key: egui::Key, pressed: bool, repeat: bool, modifiers: egui::Modifiers) {
        self.pending.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat,
            modifiers,
        });
    }

    pub fn push(&mut self, event: &Sdl3Event) {
        let ppp = self.ppp;

        match event {
            Sdl3Event::MouseMotion { x, y, .. } => {
                self.pending
                    .push(egui::Event::PointerMoved(egui::pos2(x / ppp, y / ppp)));
            }
            Sdl3Event::MouseButtonDown {
                mouse_btn, x, y, ..
            }
            | Sdl3Event::MouseButtonUp {
                mouse_btn, x, y, ..
            } => {
                if let Some(button) = egui_button(*mouse_btn) {
                    self.pending.push(egui::Event::PointerButton {
                        pos: egui::pos2(x / ppp, y / ppp),
                        button,
                        pressed: matches!(event, Sdl3Event::MouseButtonDown { .. }),
                        modifiers: egui::Modifiers::NONE,
                    })
                }
            }
            Sdl3Event::MouseWheel {
                x, y, direction, ..
            } => {
                let flip = if *direction == MouseWheelDirection::Flipped {
                    -1.0
                } else {
                    1.0
                };
                self.pending.push(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(*x, *y) * flip,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            Sdl3Event::KeyDown {
                scancode: Some(scancode),
                keymod,
                repeat,
                ..
            } => {
                if let Some(key) = egui_key(*scancode) {
                    self.key(key, true, *repeat, egui_modifiers(*keymod));
                }
            }
            Sdl3Event::KeyUp {
                scancode: Some(scancode),
                keymod,
                ..
            } => {
                if let Some(key) = egui_key(*scancode) {
                    self.key(key, false, false, egui_modifiers(*keymod));
                }
            }
            Sdl3Event::GamepadButtonDown { button, .. } => {
                if let Some(key) = pad_key(*button) {
                    self.repeat.press(key, Instant::now());
                    self.key(key, true, false, egui::Modifiers::NONE);
                }
            }
            Sdl3Event::GamepadButtonUp { button, .. } => {
                if let Some(key) = pad_key(*button) {
                    self.repeat.release(key);

                    self.key(key, false, false, egui::Modifiers::NONE);
                }
            }
            Sdl3Event::TextInput { text, .. } => {
                self.pending.push(egui::Event::Text(text.clone()));
            }
            _ => {}
        }
    }

    pub fn push_stick(&mut self, change: StickChange) {
        if let Some(direction) = change.released {
            let key = stick_key(direction);
            self.repeat.release(key);
            self.key(key, false, false, egui::Modifiers::NONE);
        }
        if let Some(direction) = change.pressed {
            let key = stick_key(direction);
            self.repeat.press(key, Instant::now());
            self.key(key, true, false, egui::Modifiers::NONE);
        }
    }

    pub fn set_largest_scale(&mut self, largest: u8) {
        self.largest_scale = largest;
    }

    pub(crate) fn set_ppp(&mut self, ppp: f32) {
        self.ppp = ppp
    }
}

pub fn apply_textures<'a>(
    creator: &'a TextureCreator<WindowContext>,
    textures: &mut GuiTextures<'a>,
    delta: &mut egui::TexturesDelta,
) -> Result<(), Box<dyn std::error::Error>> {
    for (id, image_deltas) in delta.set.drain() {
        for image_delta in image_deltas {
            let egui::ImageData::Color(image) = &image_delta.image;
            let [w, h] = image.resolution();
            let bytes: Vec<u8> = image
                .pixels()
                .iter()
                .flat_map(|p| p.to_srgba_unmultiplied())
                .collect();

            match image_delta.pos {
                None => {
                    let mut texture =
                        creator.create_texture_static(PixelFormat::RGBA32, w as u32, h as u32)?;
                    texture.set_blend_mode(BlendMode::Blend);
                    texture.set_scale_mode(match image_delta.options.magnification {
                        egui::TextureFilter::Nearest => sdl3::render::ScaleMode::Nearest,
                        egui::TextureFilter::Linear => sdl3::render::ScaleMode::Linear,
                    });
                    texture.update(None, &bytes, w * 4)?;
                    textures.insert(id, texture);
                }
                Some([x, y]) => {
                    if let Some(texture) = textures.get_mut(&id) {
                        let rect = Rect::new(x as i32, y as i32, w as u32, h as u32);
                        texture.update(rect, &bytes, w * 4)?;
                    }
                }
            }
        }
    }

    Ok(())
}

pub fn free_textures(textures: &mut GuiTextures<'_>, delta: &mut egui::TexturesDelta) {
    for id in delta.free.drain() {
        textures.remove(&id);
    }
}

pub fn paint(
    canvas: &mut Canvas<Window>,
    textures: &GuiTextures<'_>,
    primitives: &[egui::ClippedPrimitive],
    ppp: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut vertices = Vec::new();
    for egui::ClippedPrimitive {
        clip_rect,
        primitive,
    } in primitives
    {
        let egui::epaint::Primitive::Mesh(mesh) = primitive else {
            continue;
        };
        let Some(texture) = textures.get(&mesh.texture_id) else {
            continue;
        };

        let min_x = (clip_rect.min.x * ppp).floor() as i32;
        let min_y = (clip_rect.min.y * ppp).floor() as i32;
        let max_x = (clip_rect.max.x * ppp).ceil() as i32;
        let max_y = (clip_rect.max.y * ppp).ceil() as i32;
        if max_x <= min_x || max_y <= min_y {
            continue;
        }
        canvas.set_clip_rect(Rect::new(
            min_x,
            min_y,
            (max_x - min_x) as u32,
            (max_y - min_y) as u32,
        ));

        vertices.clear();
        vertices.extend(mesh.vertices.iter().map(|v| {
            let [r, g, b, a] = v.color.to_srgba_unmultiplied();
            Vertex {
                position: FPoint::new(v.pos.x * ppp, v.pos.y * ppp),
                color: FColor::RGBA(
                    f32::from(r) / 255.0,
                    f32::from(g) / 255.0,
                    f32::from(b) / 255.0,
                    f32::from(a) / 255.0,
                ),
                tex_coord: FPoint::new(v.uv.x, v.uv.y),
            }
        }));
        canvas.render_geometry(&vertices, Some(texture), &mesh.indices[..])?;
    }
    canvas.set_clip_rect(None);
    Ok(())
}

fn menu(ui: &mut egui::Ui, in_game: bool, focus: Option<Focus>) -> Option<PageAction> {
    let mut choice = None;
    egui::Modal::new(egui::Id::unique("menu"))
        .backdrop_color(BACKDROP)
        .frame(egui::Frame::popup(ui.style()).inner_margin(24.0))
        .show(ui.ctx(), |ui| {
            ui.set_width(MENU_WIDTH);
            ui.vertical_centered_justified(|ui| {
                let mut items = Vec::new();
                if in_game {
                    items.push(("Resume", PageAction::Choice(MenuChoice::Resume)));
                    items.push(("Settings", PageAction::Open(Page::Setting)));
                    items.push(("Back to picker", PageAction::Choice(MenuChoice::ToPicker)));
                } else {
                    items.push(("Settings", PageAction::Open(Page::Setting)));
                }
                items.push(("Quit", PageAction::Choice(MenuChoice::Quit)));

                // A click outside the box clears egui's focus; give it back to
                // the first item so the arrows and the pad keep working.
                let nothing_focused = ui.ctx().memory(|memory| memory.focused().is_none());

                for (i, (label, item)) in items.into_iter().enumerate() {
                    let response = ui.button(label);
                    let wanted = match focus {
                        Some(Focus::First) => i == 0,
                        Some(Focus::Settings) => item == PageAction::Open(Page::Setting),
                        None => nothing_focused && i == 0,
                    };
                    if wanted {
                        response.request_focus();
                    }
                    if response.clicked() {
                        choice = Some(item)
                    }
                }
            });
        });

    choice
}

/// The window scales the settings page offers, and the one to highlight.
#[derive(Debug, Clone, Copy)]
struct Scales {
    largest: u8,
    current: Option<u8>,
}

fn settings_menu(
    ui: &mut egui::Ui,
    focus_first: bool,
    settings: &Settings,
    scales: Scales,
) -> Option<PageAction> {
    let mut choice = None;

    let mut volume = settings.volume;
    let mut muted = settings.muted;
    let mut fullscreen = settings.fullscreen;
    egui::Modal::new(egui::Id::unique("menu"))
        .backdrop_color(BACKDROP)
        .frame(egui::Frame::popup(ui.style()).inner_margin(24.0))
        .show(ui.ctx(), |ui| {
            ui.set_width(MENU_WIDTH);
            // A click outside the box clears egui's focus; give it back to
            // the slider so the arrows and the pad keep working.
            let nothing_focused = ui.ctx().memory(|memory| memory.focused().is_none());

            ui.label("Volume");
            let (slider, number) = ui
                .horizontal(|ui| {
                    // The box is sized for the widest volume, "100%", so the
                    // menu keeps its width whatever the volume. The slider is
                    // as tall as the box, so their middles line up, and takes
                    // the width the box leaves.
                    let widest = egui::WidgetText::from("100%").into_galley(
                        ui,
                        Some(egui::TextWrapMode::Extend),
                        f32::INFINITY,
                        ui.style().drag_value_text_style.clone(),
                    );
                    let padding = ui.spacing().button_padding;
                    let box_size = widest.size() + 2.0 * padding;
                    let slider_width =
                        ui.available_width() - box_size.x - ui.spacing().item_spacing.x;

                    let slider = ui
                        .scope(|ui| {
                            ui.spacing_mut().slider_width = slider_width;
                            // The rail is painted in the inactive fill, which
                            // is the window's own colour in the dark theme.
                            let rail = ui.visuals().selection.bg_fill;
                            let window = ui.visuals().window_fill;
                            let widgets = &mut ui.visuals_mut().widgets;
                            widgets.inactive.bg_fill = rail;
                            // The handle is outlined with the foreground
                            // stroke, not the focus ring: when focused, give
                            // it the ring around a hollow middle.
                            widgets.active.fg_stroke = widgets.active.bg_stroke;
                            widgets.active.bg_fill = window;
                            ui.add_sized(
                                [slider_width, box_size.y],
                                egui::Slider::new(&mut volume, 0..=MAX_VOLUME)
                                    .step_by(1.0)
                                    .show_value(false),
                            )
                        })
                        .inner;
                    let number = ui.add_sized(
                        box_size,
                        egui::DragValue::new(&mut volume)
                            .range(0..=MAX_VOLUME)
                            .update_while_editing(false)
                            .clip_text(true)
                            .suffix("%"),
                    );
                    (slider, number)
                })
                .inner;

            // The number box may only be entered from the slider (Tab) or by
            // a click. egui's arrow navigation also lands in it (Up from Mute),
            // and a focused box keeps Up and Down for itself, so a pad would
            // be stuck there: focus that arrives any other way goes to the
            // slider. The arrival shows a frame after the key, so whether the
            // box may be entered is remembered from the last frame.
            let allowed_id = egui::Id::unique("volume box allowed");
            let allowed = ui
                .data(|data| data.get_temp::<bool>(allowed_id))
                .unwrap_or(false);
            let entered_properly = number.clicked() || (number.has_focus() && allowed);
            if focus_first || nothing_focused || (number.has_focus() && !entered_properly) {
                slider.request_focus();
            }
            // Read the focus before `data_mut`: it holds egui's memory lock.
            let allowed = slider.has_focus() || entered_properly;
            ui.data_mut(|data| data.insert_temp(allowed_id, allowed));

            for response in [&slider, &number] {
                // A drag is heard live but saved once, when it ends.
                if response.changed() {
                    choice = setting(SettingChange::Volume(volume), !response.dragged());
                } else if response.drag_stopped() {
                    choice = setting(SettingChange::Volume(volume), true);
                }
            }

            ui.add_space(8.0);
            ui.scope(|ui| {
                // A focused widget takes the theme's active colours, meant for
                // a filled button: on a checkbox the filled box reads as
                // ticked, and the label's text matches the window behind it.
                // So a focused checkbox keeps its resting look, and only the
                // focus ring shows that it has focus.
                let widgets = &mut ui.visuals_mut().widgets;
                let ring = widgets.active.bg_stroke;
                widgets.active = widgets.inactive;
                widgets.active.bg_stroke = ring;

                if ui.checkbox(&mut muted, "Mute").changed() {
                    choice = setting(SettingChange::Muted(muted), true);
                }
                if ui.checkbox(&mut fullscreen, "Fullscreen").changed() {
                    choice = setting(SettingChange::Fullscreen(fullscreen), true);
                }
            });

            ui.add_space(8.0);
            ui.label("Theme");
            ui.horizontal(|ui| {
                // Three equal buttons across the full width.
                let spacing = ui.spacing().item_spacing.x;
                let width = (ui.available_width() - 2.0 * spacing) / 3.0;
                for (theme, label) in ALL_THEMES {
                    let button = egui::Button::selectable(settings.theme == theme, label)
                        .min_size(egui::vec2(width, 0.0));
                    if ui.add(button).clicked() {
                        choice = setting(SettingChange::Theme(theme), true);
                    }
                }
            });

            ui.add_space(8.0);
            ui.label("Palette");
            ui.horizontal(|ui| {
                let spacing = ui.spacing().item_spacing.x;
                let width = (ui.available_width() - spacing) / 2.0;
                for (palette, label) in ALL_PALETTES {
                    let button = egui::Button::selectable(settings.palette == palette, label)
                        .min_size(egui::vec2(width, 0.0));
                    if ui.add(button).clicked() {
                        choice = setting(SettingChange::Palette(palette), true);
                    }
                }
            });

            ui.add_space(8.0);
            ui.label("Window size");
            ui.horizontal(|ui| {
                // "-" and "+" take a quarter of the width each, the scale
                // the half between them.
                let spacing = ui.spacing().item_spacing.x;
                let button_width = (ui.available_width() - 2.0 * spacing) / 4.0;
                let step_button =
                    |label| egui::Button::new(label).min_size(egui::vec2(button_width, 0.0));

                let minus = ui.add(step_button("\u{2212}"));
                let value = match scales.current {
                    Some(scale) => scale_label(scale),
                    None => String::from("Custom"),
                };
                ui.add_sized(
                    [
                        ui.available_width() - button_width - spacing,
                        minus.rect.height(),
                    ],
                    egui::Label::new(value),
                );
                let plus = ui.add(step_button("+"));

                // Between scales, step from the saved one, as far as it fits.
                let from = scales.current.unwrap_or(settings.scale.min(scales.largest));
                if minus.clicked() && from > MIN_SCALE {
                    choice = setting(SettingChange::Scale(from - 1), true);
                }
                if plus.clicked() && from < scales.largest {
                    choice = setting(SettingChange::Scale(from + 1), true);
                }
            });

            ui.add_space(8.0);
            ui.vertical_centered_justified(|ui| {
                if ui.button("Back").clicked() {
                    choice = Some(PageAction::Back);
                }
            });
        });
    choice
}

fn scale_label(scale: u8) -> String {
    format!("{scale}\u{d7}")
}

fn setting(change: SettingChange, save: bool) -> Option<PageAction> {
    Some(PageAction::Choice(MenuChoice::Setting { change, save }))
}

fn paused_label(ui: &mut egui::Ui) {
    egui::Area::new(egui::Id::unique("paused"))
        .order(egui::Order::Middle)
        .interactable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ui, |ui| {
            egui::Frame::popup(ui.style())
                .show(ui, |ui| ui.label(egui::RichText::new("PAUSED").heading()))
        });
}

fn notices(ui: &mut egui::Ui, shown: Vec<&Notice>, max_width: f32) {
    egui::Area::new(egui::Id::unique("notices"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -20.0))
        .show(ui.ctx(), |ui| {
            ui.set_max_width(0.6 * max_width);
            ui.vertical_centered(|ui| {
                for notice in shown {
                    let message = match notice.kind() {
                        NoticeKind::Info => notice.message().to_string(),
                        NoticeKind::Error => format!("Error: {}", notice.message()),
                    };
                    let (frame, text_color) = notice_style(notice.kind(), ui.visuals());
                    frame.show(ui, |ui| {
                        ui.label(egui::RichText::new(message).color(text_color))
                    });
                }
            })
        });
}

fn notice_style(kind: NoticeKind, visuals: &Visuals) -> (egui::Frame, egui::Color32) {
    let (fill, text, border) = match kind {
        NoticeKind::Info => {
            let (fill, text, border) = info_colors(visuals.dark_mode);
            (fill, text, egui::Stroke::new(NOTICE_OUTLINE_WIDTH, border))
        }
        NoticeKind::Error => {
            let (fill, text, border) = error_colors(visuals.dark_mode);
            (fill, text, egui::Stroke::new(NOTICE_OUTLINE_WIDTH, border))
        }
    };
    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(border)
        .corner_radius(4)
        .shadow(visuals.popup_shadow)
        .inner_margin(egui::Margin::symmetric(12, 6));

    (frame, text)
}

fn set_sizes(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = egui::vec2(16.0, 8.0);
        style.spacing.item_spacing.y = 8.0;
        for (text_style, font) in style.text_styles.iter_mut() {
            if matches!(text_style, egui::TextStyle::Button | egui::TextStyle::Body) {
                font.size = 20.0;
            }
        }
    });
}

#[cfg(test)]
mod tests;
