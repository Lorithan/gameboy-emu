use std::{
    collections::HashMap,
    path::{Component, MAIN_SEPARATOR, Path, PathBuf},
    time::Instant,
};

use egui::{
    Color32, Sense, StrokeKind, TextStyle, Visuals, text::LayoutJob, text::TextWrapping, vec2,
};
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
    bindings::Bindings,
    icons::{ICON_SIZE, Icon},
    input::{AxisChange, Control, Side, StickDirection},
    library::{Game, Library},
    repeat::KeyRepeat,
    scale::current_scale,
    settings::{ALL_PALETTES, ALL_THEMES, SettingChange, Settings},
    theme::{error_colors, info_colors, visuals},
};

use gameboy_emu::memory::Button as GbButton;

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

pub fn axis_key(control: Control) -> Option<egui::Key> {
    match control {
        Control::Stick(Side::Left, direction) => Some(match direction {
            StickDirection::Up => egui::Key::ArrowUp,
            StickDirection::Down => egui::Key::ArrowDown,
            StickDirection::Left => egui::Key::ArrowLeft,
            StickDirection::Right => egui::Key::ArrowRight,
        }),
        _ => None,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuChoice {
    Resume,
    ToLibrary,
    Setting { change: SettingChange, save: bool },
    Quit,
    ChooseFolder,
    Rescan,
    OpenRom,
    Launch(PathBuf),
    Capture(GbButton),
    RemoveControl(GbButton, Control),
    ResetControls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Setting,
    Controls,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PageAction {
    Choice(MenuChoice),
    Open(Page),
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    First,
    Settings,
    Controls,
}

#[derive(Debug, Clone, Copy)]
pub enum View<'a> {
    Game,
    Library {
        library: &'a Library,
        scanning: Option<&'a Path>,
    },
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
    /// The library's focused game, kept while the menu or a game hides it.
    library_focus: LibraryFocus,
    /// Focus the library's game on the next frame, whatever has focus.
    refocus: bool,
    capture: Option<GbButton>,
    controls_row: Option<GbButton>,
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
            library_focus: LibraryFocus::default(),
            refocus: false,
            capture: None,
            controls_row: None,
        }
    }

    pub fn run(
        &mut self,
        (w, h): (u32, u32),
        view: View<'_>,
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
        let in_game = matches!(view, View::Game);
        let refocus = std::mem::take(&mut self.refocus);
        let mut library_choice = None;
        let library_focus = &mut self.library_focus;
        let output = self.ctx.run_ui(raw, |ui| {
            if let View::Library { library, scanning } = view {
                library_choice = library_page(
                    ui,
                    library,
                    scanning,
                    library_focus,
                    refocus,
                    show_menu.is_some(),
                );
            }
            page_action = match show_menu {
                Some(Page::Main) => menu(ui, in_game, focus),
                Some(Page::Setting) => settings_menu(ui, focus, settings, scales),
                Some(Page::Controls) => controls_page(
                    ui,
                    focus,
                    &settings.bindings,
                    self.capture,
                    &mut self.controls_row,
                ),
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
                self.controls_row = None;
            }
            Some(PageAction::Choice(menu_choice)) => choice = Some(menu_choice),
            Some(PageAction::Back) => {
                self.back();
            }
            None => {}
        }

        if choice.is_none() {
            choice = library_choice;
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
            if self.menu.is_some() {
                self.refocus = true;
            }
            self.menu = None;
            self.repeat.clear();
        }
    }

    pub fn set_capture(&mut self, capture: Option<GbButton>) {
        self.capture = capture;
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

        match self.menu {
            Some(Page::Setting) => {
                self.menu = Some(Page::Main);
                self.focus = Some(Focus::Settings);
                true
            }
            Some(Page::Controls) => {
                self.menu = Some(Page::Setting);
                self.focus = Some(Focus::Controls);
                true
            }
            _ => false,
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

    pub fn push_stick(&mut self, change: AxisChange) {
        if let Some(key) = change.released.and_then(axis_key) {
            self.repeat.release(key);
            self.key(key, false, false, egui::Modifiers::NONE);
        }
        if let Some(key) = change.pressed.and_then(axis_key) {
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

    pub fn focus_game(&mut self, path: &Path) {
        self.library_focus.game = Some(path.to_path_buf());
        self.refocus = true;
    }

    /// A new folder's list: focus its first playable game, or "Choose folder…"
    /// when it has none.
    pub fn focus_first_game(&mut self) {
        self.library_focus.game = None;
        self.refocus = true;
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
                    items.push(("Back to library", PageAction::Choice(MenuChoice::ToLibrary)));
                } else {
                    items.push(("Back", PageAction::Choice(MenuChoice::Resume)));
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
                        Some(Focus::Settings | Focus::Controls) => {
                            item == PageAction::Open(Page::Setting)
                        }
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

/// The library's focused game, and what the list keeps between frames to
/// keep it in view.
#[derive(Debug, Default)]
struct LibraryFocus {
    /// The focused game, kept while the menu or a game hides it.
    game: Option<PathBuf>,
    /// Its card's id while the list has the focus, even scrolled out of view.
    card: Option<egui::Id>,
    /// Focus `game` as soon as its card is drawn.
    pending: bool,
    /// Where `game`'s card was last frame, to notice a rescan moving it.
    top: Option<f32>,
}

fn library_page(
    ui: &mut egui::Ui,
    library: &Library,
    scanning: Option<&Path>,
    focus: &mut LibraryFocus,
    refocus: bool,
    menu_open: bool,
) -> Option<MenuChoice> {
    let mut choice = None;
    let nothing_focused = ui.ctx().memory(|memory| memory.focused().is_none());

    // The three empty states share the layout; only the text differs.
    let (heading, folder, games): (&str, Option<&Path>, &[Game]) = match library {
        Library::NoFolder => ("Choose a folder with your Game Boy games", None, &[]),
        Library::Missing(folder) => ("Folder not found:", Some(folder), &[]),
        Library::Scanned { folder, games } if games.is_empty() => {
            ("No games found in", Some(folder.as_path()), &[])
        }
        Library::Scanned { folder, games } => ("", Some(folder.as_path()), games),
    };

    // While scanning: the scanned folder and no heading. The list stays only
    // when it's that folder's (a rescan); any other scan shows none.
    let (heading, folder, games) = match scanning {
        Some(scanned) if folder == Some(scanned) => ("", folder, games),
        Some(scanned) => ("", Some(scanned), &[][..]),
        None => (heading, folder, games),
    };

    // Each card's height and top, in points from the top of the list, so the
    // list can lay out only the cards in view.
    let row_height = ui.text_style_height(&TextStyle::Button);
    let padding = ui.spacing().button_padding.y;
    let gap = ui.spacing().item_spacing.y;
    let heights: Vec<f32> = games
        .iter()
        .map(|game| card_lines(game) * row_height + 2.0 * padding)
        .collect();
    let tops: Vec<f32> = heights
        .iter()
        .scan(0.0, |y, height| {
            let top = *y;
            *y += height + gap;
            Some(top)
        })
        .collect();
    let total = tops.last().zip(heights.last()).map_or(0.0, |(t, h)| t + h);

    let mut scroll = refocus;
    focus.pending |= refocus && !menu_open;

    // Up and Down move between games here, not in egui: egui only knows the
    // cards laid out, and loses the focus of one scrolled out of view.
    let focused = ui.ctx().memory(|memory| memory.focused());
    let list_focused =
        !menu_open && focus.card.is_some() && (focused.is_none() || focused == focus.card);
    let current = focus
        .game
        .as_deref()
        .and_then(|path| games.iter().position(|g| g.path == path));
    if list_focused && let Some(i) = current {
        let is_playable = |g: &Game| g.unplayable.is_none();
        let (down, up) = ui.input(|input| {
            (
                input.key_pressed(egui::Key::ArrowDown),
                input.key_pressed(egui::Key::ArrowUp),
            )
        });
        let next = if down {
            games[i + 1..]
                .iter()
                .position(is_playable)
                .map(|n| i + 1 + n)
        } else if up {
            games[..i].iter().rposition(is_playable)
        } else {
            None
        };
        // Up from the first game is left to egui, which takes it to the buttons.
        if down || next.is_some() {
            ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        }
        if let Some(next) = next {
            focus.game = Some(games[next].path.clone());
            focus.pending = true;
            scroll = true;
        }
    }

    // The focused game if it's still listed and playable, else the first playable one.
    let target_index = focus
        .game
        .as_deref()
        .and_then(|path| {
            games
                .iter()
                .position(|g| g.path == path && g.unplayable.is_none())
        })
        .or_else(|| games.iter().position(|g| g.unplayable.is_none()));
    let target = target_index.map(|i| games[i].path.clone());

    // A rescan that moves the focused game scrolls to it.
    let target_top = target_index.map(|i| tops[i]);
    if focus.top.is_some() && target_top != focus.top {
        scroll = true;
    }
    focus.top = target_top;

    // Move the focus only when asked to, or when nothing has it, and never under the menu.
    let want_focus = !menu_open && (refocus || nothing_focused || focus.pending);
    let mut focused_card = None;

    egui::Frame::new()
        .fill(ui.visuals().panel_fill)
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size()); // fill the window
            if !heading.is_empty() {
                ui.label(heading);
            }
            if let Some(folder) = folder {
                let text = shorten_left(ui, folder, ui.available_width());
                ui.add(egui::Label::new(text).truncate());
            }
            ui.horizontal(|ui| {
                let choose = ui.button("Choose folder\u{2026}");
                if want_focus && target.is_none() {
                    choose.request_focus(); // no playable game: focus the button instead
                }
                if choose.clicked() {
                    choice = Some(MenuChoice::ChooseFolder);
                }
                if folder.is_some() && scanning.is_none() && ui.button("Rescan").clicked() {
                    choice = Some(MenuChoice::Rescan);
                }
                // An id of its own: positional ids would hand Rescan's focus
                // to this button when Rescan is hidden.
                if ui
                    .push_id("open rom", |ui| ui.button("Open ROM\u{2026}"))
                    .inner
                    .clicked()
                {
                    choice = Some(MenuChoice::OpenRom);
                }
            });

            if scanning.is_some() {
                ui.horizontal(|ui| {
                    let dim = ui
                        .visuals()
                        .text_color()
                        .gamma_multiply(ui.visuals().weak_text_alpha);
                    ui.add(egui::Spinner::new().color(dim));
                    ui.label(egui::RichText::new("Scanning\u{2026}").color(dim));
                });
            }

            egui::ScrollArea::vertical()
                .animated(false)
                .show_viewport(ui, |ui, viewport| {
                    ui.set_height(total);
                    // The list's top in the window, wherever it's scrolled to.
                    let origin = ui.max_rect().top();
                    let x_range = ui.max_rect().x_range();
                    if scroll && let Some(i) = target_index {
                        let top = origin + tops[i];
                        let rect = egui::Rect::from_x_y_ranges(x_range, top..=top + heights[i]);
                        ui.scroll_to_rect(rect, None);
                    }

                    // Only the cards in view, from the one at its top edge.
                    let first = tops
                        .partition_point(|&top| top <= viewport.min.y)
                        .saturating_sub(1);
                    let last = tops.partition_point(|&top| top < viewport.max.y);
                    if first >= last {
                        return;
                    }
                    let rect =
                        egui::Rect::from_x_y_ranges(x_range, origin + tops[first]..=origin + total);
                    let builder = egui::UiBuilder::new()
                        .max_rect(rect)
                        .layout(egui::Layout::top_down_justified(egui::Align::Min));
                    ui.scope_builder(builder, |ui| {
                        // Give the cards the ids they'd have with every card laid
                        // out, so the focused card keeps its id as the list scrolls.
                        ui.skip_ahead_auto_ids(first);
                        for game in &games[first..last] {
                            let response = ui
                                .push_id(&game.path, |ui| {
                                    ui.add_enabled_ui(game.unplayable.is_none(), |ui| {
                                        game_card(ui, game)
                                    })
                                    .inner
                                })
                                .inner;
                            if want_focus && target.as_deref() == Some(game.path.as_path()) {
                                response.request_focus();
                                focus.pending = false;
                            }
                            if response.has_focus() {
                                // Until the new game is drawn, the old one keeps egui's focus.
                                if !focus.pending {
                                    focus.game = Some(game.path.clone());
                                }
                                focused_card = Some(response.id);
                            }
                            if response.clicked() {
                                choice = Some(MenuChoice::Launch(game.path.clone()));
                            }
                        }
                    });
                });
        });

    // The list keeps the focus while its card has it, and while that card is
    // scrolled out of view and nothing else has it.
    let now_focused = ui.ctx().memory(|memory| memory.focused());
    focus.card = match focused_card {
        Some(card) => Some(card),
        None if now_focused.is_none() || now_focused == focus.card => focus.card,
        None => None,
    };
    choice
}

fn settings_menu(
    ui: &mut egui::Ui,
    focus: Option<Focus>,
    settings: &Settings,
    scales: Scales,
) -> Option<PageAction> {
    let mut choice = None;

    let focus_first = matches!(focus, Some(Focus::First));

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
                let controls = ui.button("Controls\u{2026}");
                if focus == Some(Focus::Controls) {
                    controls.request_focus();
                }
                if controls.clicked() {
                    choice = Some(PageAction::Open(Page::Controls));
                }
                if ui.button("Back").clicked() {
                    choice = Some(PageAction::Back);
                }
            });
        });
    choice
}

const CONTROL_ROWS: [(GbButton, &str); 8] = [
    (GbButton::Up, "Up"),
    (GbButton::Down, "Down"),
    (GbButton::Left, "Left"),
    (GbButton::Right, "Right"),
    (GbButton::A, "A"),
    (GbButton::B, "B"),
    (GbButton::Start, "Start"),
    (GbButton::Select, "Select"),
];

fn controls_page(
    ui: &mut egui::Ui,
    focus: Option<Focus>,
    bindings: &Bindings,
    capture: Option<GbButton>,
    controls_row: &mut Option<GbButton>,
) -> Option<PageAction> {
    let mut choice = None;
    egui::Modal::new(egui::Id::unique("menu"))
        .backdrop_color(BACKDROP)
        .frame(egui::Frame::popup(ui.style()).inner_margin(16.0))
        .show(ui.ctx(), |ui| {
            // 520 wide plus the margin and the shadow fits a 2× window.
            ui.set_width(540.0);

            // Which row's "+ Add" asks for the focus: Up's when the page
            // opens, and the remembered row's when nothing has the focus
            // (after a chip was removed).
            let nothing_focused = ui.ctx().memory(|memory| memory.focused().is_none());
            let wanted_row = if focus.is_some() {
                Some(GbButton::Up)
            } else if nothing_focused {
                Some(controls_row.unwrap_or(GbButton::Up))
            } else {
                None
            };

            ui.label("Controls");

            // Room for the title above and the two buttons below.
            let max_height = ui.ctx().content_rect().height() - 200.0;
            // Down from the last row: "Reset to defaults" takes the focus.
            let mut to_reset = false;
            // Up from "Reset to defaults" goes to this, the last row's "+ Add".
            let mut last_add = None;
            egui::ScrollArea::vertical()
                .max_height(max_height)
                // egui's arrows only reach widgets it can see; an animated
                // scroll is still moving when the next key arrives.
                .animated(false)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    // Shorter buttons than the theme's, so the bands still fit a 2× window.
                    ui.spacing_mut().button_padding = vec2(12.0, 4.0);
                    // The text colour, faint: light on the dark theme, dark on the light one.
                    let band_color = ui.visuals().text_color().gamma_multiply(0.15);
                    // Each row's focusable ids, "+ Add" first, then its chips.
                    let mut rows: Vec<Vec<egui::Id>> = Vec::new();
                    for (button, name) in CONTROL_ROWS {
                        let mut ids = Vec::new();
                        let band = egui::Frame::new()
                            .fill(band_color)
                            .corner_radius(6.0)
                            .inner_margin(vec2(6.0, 2.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    // The height of "+ Add": the name's box and the chip line use it too.
                                    let height = ui.text_style_height(&egui::TextStyle::Button)
                                        + 2.0 * ui.spacing().button_padding.y;
                                    let name_line =
                                        egui::Layout::left_to_right(egui::Align::Center);
                                    ui.allocate_ui_with_layout(
                                        vec2(80.0, height),
                                        name_line,
                                        |ui| {
                                            ui.set_min_width(80.0);
                                            let (rect, _) = ui.allocate_exact_size(
                                                vec2(ICON_SIZE, ICON_SIZE),
                                                egui::Sense::hover(),
                                            );
                                            Icon::for_button(button).paint(
                                                ui.painter(),
                                                rect,
                                                ui.visuals().text_color(),
                                            );
                                            ui.label(name);
                                        },
                                    );

                                    let add = ui.button("+ Add");
                                    ids.push(add.id);
                                    if wanted_row == Some(button) {
                                        add.request_focus();
                                    }
                                    if add.clicked() {
                                        choice =
                                            Some(PageAction::Choice(MenuChoice::Capture(button)));
                                    }

                                    if capture == Some(button) {
                                        ui.vertical(|ui| {
                                            // On the row's centre line, like the chips.
                                            let line =
                                                egui::Layout::left_to_right(egui::Align::Center);
                                            ui.allocate_ui_with_layout(
                                                vec2(ui.available_width(), height),
                                                line,
                                                |ui| ui.label("Press a key or button\u{2026}"),
                                            );
                                            let dim = ui
                                                .visuals()
                                                .text_color()
                                                .gamma_multiply(ui.visuals().weak_text_alpha);
                                            ui.label(
                                                egui::RichText::new("Escape to cancel").color(dim),
                                            );
                                        });
                                    } else {
                                        // A wrapping area as wide as the rest of the
                                        // row. A plain horizontal_wrapped here gets no
                                        // width limit and grows the modal instead.
                                        let wrapping =
                                            egui::Layout::left_to_right(egui::Align::Center)
                                                .with_main_wrap(true);
                                        let size = vec2(ui.available_width(), height);
                                        ui.allocate_ui_with_layout(size, wrapping, |ui| {
                                            ui.spacing_mut().button_padding = vec2(6.0, 4.0);
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            for &control in bindings.controls(button) {
                                                // No push_id here: a scope per chip
                                                // stops egui from wrapping them.
                                                let text = egui::RichText::new(format!(
                                                    "{} \u{d7}",
                                                    control.short_label()
                                                ))
                                                .size(16.0);
                                                let chip = match Icon::for_control(control) {
                                                    Some(icon) => {
                                                        let atom = egui::Atom::paint(
                                                            vec2(ICON_SIZE, ICON_SIZE),
                                                            move |ui, args| {
                                                                icon.paint(
                                                                    ui.painter(),
                                                                    args.rect,
                                                                    args.fallback_text_color,
                                                                );
                                                            },
                                                        );
                                                        ui.add(egui::Button::new((atom, text)))
                                                    }
                                                    None => ui.add(egui::Button::new(text)),
                                                };
                                                ids.push(chip.id);
                                                if chip.clicked() {
                                                    // The next chip takes this one's
                                                    // place; don't let it take the
                                                    // focus too. The row's "+ Add"
                                                    // asks for it next frame.
                                                    chip.surrender_focus();
                                                    *controls_row = Some(button);
                                                    choice = Some(PageAction::Choice(
                                                        MenuChoice::RemoveControl(button, control),
                                                    ));
                                                }
                                            }
                                        });
                                    }
                                })
                            });
                        // Bring the whole band into view, wrapped lines included, when any of
                        // its widgets has the focus.
                        let focused = ui.ctx().memory(|memory| memory.focused());
                        if focused.is_some_and(|id| ids.contains(&id)) {
                            ui.scroll_to_rect(band.response.rect, None);
                        }
                        rows.push(ids);
                    }

                    // Up and Down go from row to row, to the next row's "+ Add"; Left and
                    // Right go along the row. egui would move by position, into another
                    // row's chips: cancel its move and choose the target here.
                    let arrow = ui.input(|input| {
                        if !input.modifiers.is_none() {
                            return None;
                        }
                        [
                            egui::Key::ArrowUp,
                            egui::Key::ArrowDown,
                            egui::Key::ArrowLeft,
                            egui::Key::ArrowRight,
                        ]
                        .into_iter()
                        .find(|&key| input.key_pressed(key))
                    });
                    last_add = rows.last().map(|ids| ids[0]);

                    // Which row, and which place in it, has the focus.
                    let focused = ui.ctx().memory(|memory| memory.focused());
                    let at = focused.and_then(|id| {
                        rows.iter().enumerate().find_map(|(row, ids)| {
                            ids.iter().position(|&other| other == id).map(|i| (row, i))
                        })
                    });

                    if let (Some(key), Some((row, i))) = (arrow, at) {
                        // egui moves the focus at the end of the frame; this cancels that.
                        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
                        let target = match key {
                            // The previous row's "+ Add"; nothing above the first row.
                            egui::Key::ArrowUp => row.checked_sub(1).map(|row| rows[row][0]),
                            // The next row's "+ Add"; below the last row, "Reset to defaults".
                            egui::Key::ArrowDown => match rows.get(row + 1) {
                                Some(ids) => Some(ids[0]),
                                None => {
                                    to_reset = true;
                                    None
                                }
                            },
                            // Along the row, stopping at either end.
                            egui::Key::ArrowLeft => i.checked_sub(1).map(|i| rows[row][i]),
                            _ => rows[row].get(i + 1).copied(),
                        };

                        if let Some(target) = target {
                            ui.memory_mut(|memory| memory.request_focus(target));
                        }
                    }
                });

            ui.add_space(8.0);
            ui.vertical_centered_justified(|ui| {
                let reset = ui.button("Reset to defaults");
                if to_reset {
                    reset.request_focus();
                }
                // Up from here goes back to the last row's "+ Add", not into a chip.
                let up = ui.input(|input| {
                    input.modifiers.is_none() && input.key_pressed(egui::Key::ArrowUp)
                });
                if reset.has_focus()
                    && up
                    && let Some(last_add) = last_add
                {
                    ui.memory_mut(|memory| {
                        memory.move_focus(egui::FocusDirection::None);
                        memory.request_focus(last_add);
                    });
                }
                if reset.clicked() {
                    choice = Some(PageAction::Choice(MenuChoice::ResetControls));
                }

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

/// One game as a card: the name, then, dimmer, why it's greyed and its subfolder.
fn game_card(ui: &mut egui::Ui, game: &Game) -> egui::Response {
    let padding = ui.spacing().button_padding;
    let font_id = TextStyle::Button.resolve(ui.style());
    let row_height = ui.text_style_height(&TextStyle::Button);

    // The second line: the reason first, then the folder.
    let details: Vec<String> = game
        .unplayable
        .map(|r| r.to_string())
        .into_iter()
        .chain(game.folder.as_ref().map(|f| f.display().to_string()))
        .collect();
    let lines = card_lines(game);

    // 1. Reserve the space and react to the mouse and keyboard.
    let size = vec2(ui.available_width(), lines * row_height + 2.0 * padding.y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    // 2. Paint only if it's on screen (most of 3,000 rows aren't).
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response); // inactive, hovered or active (focused)
        let frame = rect.expand(visuals.expansion);
        ui.painter().rect(
            frame,
            visuals.corner_radius,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            StrokeKind::Inside,
        );

        let text = visuals.text_color();
        let dim = text.gamma_multiply(ui.visuals().weak_text_alpha);
        let width = rect.width() - 2.0 * padding.x;
        let line = |s: String, color| {
            let mut job = LayoutJob::simple_singleline(s, font_id.clone(), color);
            job.wrap = TextWrapping::truncate_at_width(width); // cut with "…"
            ui.painter().layout_job(job)
        };

        let top_left = rect.min + padding;
        ui.painter()
            .galley(top_left, line(game.name.clone(), text), text);
        if !details.is_empty() {
            let second = top_left + vec2(0.0, row_height);
            ui.painter()
                .galley(second, line(details.join("  ·  "), dim), dim);
        }
    }
    response
}

/// A card's lines: the name, and a second for why it's greyed or its subfolder.
fn card_lines(game: &Game) -> f32 {
    if game.unplayable.is_none() && game.folder.is_none() {
        1.0
    } else {
        2.0
    }
}

/// `folder` as text that fits `max` points, dropping folders from the front
/// behind "…" (`…\Game Boy\Homebrew`).
fn shorten_left(ui: &egui::Ui, folder: &Path, max: f32) -> String {
    let font_id = TextStyle::Body.resolve(ui.style());
    let width = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font_id.clone(), Color32::PLACEHOLDER)
            .size()
            .x
    };

    let full = folder.display().to_string();
    if width(&full) <= max {
        return full;
    }

    // Only the folder names: on Windows, `F:` and the root `\` are separate
    // components and would come out as stray separators.
    let names: Vec<String> = folder
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();

    for start in 1..names.len() {
        let text = format!(
            "\u{2026}{MAIN_SEPARATOR}{}",
            names[start..].join(std::path::MAIN_SEPARATOR_STR)
        );
        if width(&text) <= max {
            return text;
        }
    }
    // Even the last folder alone is too wide: keep its end.
    let last = names.last().cloned().unwrap_or(full);
    let mut text = last.as_str();
    while width(&format!("\u{2026}{text}")) > max && !text.is_empty() {
        let mut chars = text.chars();
        chars.next();
        text = chars.as_str();
    }
    format!("\u{2026}{text}")
}

#[cfg(test)]
mod tests;
