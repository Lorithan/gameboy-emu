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
    input::{StickChange, StickDirection},
    theme::{error_colors, visuals},
};

pub type GuiTextures<'a> = HashMap<egui::TextureId, Texture<'a>>;

const BACKDROP: egui::Color32 = egui::Color32::from_rgba_unmultiplied_const(0x0F, 0x38, 0x0F, 160);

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
    Quit,
}

pub struct Gui {
    ctx: egui::Context,
    pending: Vec<egui::Event>,
    ppp: f32,
    start: Instant,
    menu: bool,
    focus_first: bool,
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
            menu: false,
            focus_first: false,
        }
    }

    pub fn run(
        &mut self,
        (w, h): (u32, u32),
        in_game: bool,
        paused: bool,
        shown: Vec<&Notice>,
    ) -> (egui::FullOutput, Option<MenuChoice>) {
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
        let focus_first = std::mem::take(&mut self.focus_first);
        let mut choice = None;
        let output = self.ctx.run_ui(raw, |ui| {
            if show_menu {
                choice = menu(ui, in_game, focus_first);
            }
            if paused {
                paused_label(ui);
            }
            notices(ui, shown.clone(), w as f32 / self.ppp);
        });
        (output, choice)
    }

    pub fn tessellate(&self, output: &mut egui::FullOutput) -> Vec<egui::ClippedPrimitive> {
        let shapes = std::mem::take(&mut output.shapes);
        self.ctx.tessellate(shapes, output.pixels_per_point)
    }

    pub fn menu_open(&self) -> bool {
        self.menu
    }

    pub fn set_menu(&mut self, open: bool) {
        if open && !self.menu {
            self.focus_first = true;
        }
        self.menu = open;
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

        match *event {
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
                if let Some(button) = egui_button(mouse_btn) {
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
                let flip = if direction == MouseWheelDirection::Flipped {
                    -1.0
                } else {
                    1.0
                };
                self.pending.push(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(x, y) * flip,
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
                if let Some(key) = egui_key(scancode) {
                    self.key(key, true, repeat, egui_modifiers(keymod));
                }
            }
            Sdl3Event::KeyUp {
                scancode: Some(scancode),
                keymod,
                ..
            } => {
                if let Some(key) = egui_key(scancode) {
                    self.key(key, false, false, egui_modifiers(keymod));
                }
            }
            Sdl3Event::GamepadButtonDown { button, .. } => {
                if let Some(key) = pad_key(button) {
                    self.key(key, true, false, egui::Modifiers::NONE);
                }
            }
            Sdl3Event::GamepadButtonUp { button, .. } => {
                if let Some(key) = pad_key(button) {
                    self.key(key, false, false, egui::Modifiers::NONE);
                }
            }
            _ => {}
        }
    }

    pub fn push_stick(&mut self, change: StickChange) {
        if let Some(direction) = change.released {
            self.key(stick_key(direction), false, false, egui::Modifiers::NONE);
        }
        if let Some(direction) = change.pressed {
            self.key(stick_key(direction), true, false, egui::Modifiers::NONE);
        }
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

fn menu(ui: &mut egui::Ui, in_game: bool, focus_first: bool) -> Option<MenuChoice> {
    let mut choice = None;
    egui::Modal::new(egui::Id::unique("menu"))
        .backdrop_color(BACKDROP)
        .frame(egui::Frame::popup(ui.style()).inner_margin(24.0))
        .show(ui.ctx(), |ui| {
            ui.set_width(220.0);
            ui.vertical_centered_justified(|ui| {
                let mut items = Vec::new();
                if in_game {
                    items.push(("Resume", MenuChoice::Resume));
                    items.push(("Back to picker", MenuChoice::ToPicker));
                }
                items.push(("Quit", MenuChoice::Quit));

                // A click outside the box clears egui's focus; give it back to
                // the first item so the arrows and the pad keep working.
                let nothing_focused = ui.ctx().memory(|memory| memory.focused().is_none());

                for (i, (label, item)) in items.into_iter().enumerate() {
                    let response = ui.button(label);
                    if i == 0 && (focus_first || nothing_focused) {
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
        NoticeKind::Info => (
            visuals.window_fill,
            visuals.text_color(),
            visuals.window_stroke,
        ),
        NoticeKind::Error => {
            let (fill, text, border) = error_colors(visuals.dark_mode);
            (
                fill,
                text,
                egui::Stroke::new(visuals.window_stroke.width, border),
            )
        }
    };
    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(border)
        .corner_radius(4)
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
