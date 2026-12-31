use std::{
    collections::HashMap,
    error::Error,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};

use gameboy_emu::{
    memory::{Button, Cartridge},
    video::{Frame, Shade},
};
use sdl3::{
    EventPump, EventSubsystem, GamepadSubsystem, Sdl,
    audio::{AudioFormat, AudioSpec, AudioStream, AudioStreamOwner},
    dialog::{
        DialogCallback, DialogError, DialogFileFilter, show_open_file_dialog,
        show_open_folder_dialog,
    },
    event::{EventSender, WindowEvent},
    filesystem::get_pref_path,
    gamepad::Gamepad,
    joystick::JoystickId,
    pixels::{Color, PixelFormat},
    render::{Canvas, FRect, Texture},
    video::{FullscreenType, Window, WindowPos},
};

use crate::{
    bindings::{Bindings, BindingsError},
    capture::Capture,
    display::{RGBA_LEN, integer_viewport, shade_rgba},
    gui::{Gui, GuiTextures, MenuChoice, View},
    hotkeys::Hotkey,
    input::{Control, GamepadAxes, Input},
    library::{Library, ScanDone},
    notices::NoticeQueue,
    routing::{Layer, PauseReason, PauseReasons, Route},
    scale::{gui_scale, largest_scale, window_size},
    session::Session,
    settings::Settings,
};

mod audio;
mod bindings;
mod capture;
mod clock_sync;
mod display;
mod gui;
mod hotkeys;
mod icons;
mod idle;
mod input;
mod library;
mod logging;
mod notices;
mod pacing;
mod repeat;
mod routing;
mod saves;
mod scale;
mod session;
mod settings;
mod theme;

pub use logging::setup_logger;
pub use notices::{Notice, NoticeKind, NoticeSource};
pub use sdl3::event::Event as Sdl3Event;

enum Screen {
    Library,
    Running(Box<Session>),
}

impl Screen {
    fn handle_input(
        &mut self,
        event: &sdl3::event::Event,
        input: &mut Input,
        gamepads: &mut HashMap<JoystickId, (Gamepad, GamepadAxes)>,
    ) {
        if let Screen::Running(session) = self {
            session.handle_input(event, input, gamepads);
        }
    }

    fn update(&mut self, audio: Option<(&AudioStream, f32)>) -> Result<(), Box<dyn Error>> {
        match self {
            Screen::Library => Ok(()),
            Screen::Running(session) => session.update(audio),
        }
    }

    fn wake_at(&self) -> Option<Instant> {
        match self {
            Screen::Library => None,
            Screen::Running(session) => session.wake_at(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    Quit,
    Load(PathBuf),
    OpenDialog,
}

enum ControlFlow {
    Quit,
    ChangeScreen(Screen),
    Continue,
}

enum DialogOutcome {
    RomChosen(PathBuf),
    FolderChosen(PathBuf),
    Cancelled,
    Failed(String),
}

struct AudioOutput {
    stream: AudioStreamOwner,
    rate: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Scanning {
    id: u64,
    folder: PathBuf,
    /// A rescan keeps the focused game; anything else focuses the first one.
    rescan: bool,
}

/// Wakes the main loop: a thread's result is waiting in its channel.
struct Wake;

pub struct Application {
    sdl: Sdl,
    canvas: Canvas<Window>,
    event_pump: EventPump,
    gui: Gui,
    gamepad_system: Option<GamepadSubsystem>,
    input: Input,
    rgba: Box<[u8; RGBA_LEN]>,
    screen: Screen,
    dialog_sx: Sender<DialogOutcome>,
    dialog_rx: Receiver<DialogOutcome>,
    scan_sx: Sender<ScanDone>,
    scan_rx: Receiver<ScanDone>,
    audio: Option<AudioOutput>,
    settings: Settings,
    settings_path: Option<PathBuf>,
    gamepads: HashMap<JoystickId, (Gamepad, GamepadAxes)>,
    pauses: PauseReasons,
    notice_queue: NoticeQueue,
    library: Library,
    /// The id the next scan gets; only the newest scan's result is used.
    next_scan_id: u64,
    /// The scan in progress, if any.
    scanning: Option<Scanning>,
    capture: Option<Capture>,
    events: EventSubsystem,
}

impl Application {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let mut notice_queue = NoticeQueue::default();

        // Settings first, as it may contain details that'll help with building the window
        let settings_path = match get_pref_path("", "gameboy-emu") {
            Ok(dir) => Some(dir.join("settings.toml")),
            Err(_) => None,
        };
        let mut settings = match settings_path {
            Some(ref path) => {
                let (settings, message) = settings::load(path);
                if let Some(message) = message {
                    notice_queue.push(Notice::new_error(NoticeSource::Settings, message));
                }
                settings
            }
            None => {
                notice_queue.push(Notice::new_error(
                    NoticeSource::Settings,
                    String::from("no path found for settings"),
                ));
                Settings::default()
            }
        };

        let sdl_context = sdl3::init()?;
        let video_subsystem = sdl_context.video()?;
        log::info!(
            "SDL {}, video driver {}",
            sdl3::version::version(),
            video_subsystem.current_video_driver()
        );

        let gamepad_system = match sdl_context.gamepad() {
            Ok(gamepad) => {
                log::info!("gamepad support started");

                Some(gamepad)
            }
            Err(e) => {
                notice_queue.push(Notice::new_error(
                    NoticeSource::Gamepad,
                    format!("Could not initialize gamepad system: {e}"),
                ));
                None
            }
        };

        let mut window = video_subsystem
            .window("gameboy-emu", 640, 576)
            .position_centered()
            .resizable()
            .build()?;

        // Sized before going fullscreen, so leaving it finds the right size.
        let largest = largest_fitting_scale(&window).unwrap_or(MAX_SCALE);
        if let Err(e) = size_to_scale(&mut window, settings.scale, largest) {
            notice_queue.push(window_size_error(e));
        }

        let ppp = gui_scale(window.size_in_pixels());
        let mut gui = Gui::new(
            ppp,
            settings
                .theme
                .is_dark(sdl3::VideoSubsystem::get_system_theme()),
        );
        gui.set_largest_scale(largest);

        if window.set_fullscreen(settings.fullscreen).is_err() {
            settings.fullscreen = window.fullscreen_state() != FullscreenType::Off;
        }
        // 2x is the smallest scale offered; smaller would only shrink the GUI.
        let (min_w, min_h) = window_size(2, window.pixel_density());
        window.set_minimum_size(min_w, min_h)?;

        let canvas = window.into_canvas();
        log::info!("renderer {}", canvas.renderer_name);

        let audio = match Self::init_audio(&sdl_context) {
            Ok(audio) => Some(audio),
            Err(e) => {
                notice_queue.push(Notice::new_error(NoticeSource::AudioDevice, e));
                None
            }
        };

        let rgba = Box::new([0xFFu8; RGBA_LEN]);

        let event_pump = sdl_context.event_pump()?;
        let input_handler = Input::new(&settings.bindings);

        let (dialog_sx, dialog_rx) = mpsc::channel();
        let (scan_sx, scan_rx) = mpsc::channel();

        let scan_library = settings.library.clone();

        let events = sdl_context.event()?;
        events.register_custom_event::<Wake>()?;

        let mut app = Self {
            sdl: sdl_context,
            canvas,
            event_pump,
            gui,
            gamepad_system,
            input: input_handler,
            rgba,
            screen: Screen::Library,
            dialog_sx,
            dialog_rx,
            scan_sx,
            scan_rx,
            audio,
            settings,
            settings_path,
            notice_queue,
            gamepads: HashMap::new(),
            pauses: PauseReasons::default(),
            library: Library::NoFolder,
            next_scan_id: 0,
            scanning: None,
            capture: None,
            events,
        };

        if let Some(folder) = scan_library {
            app.start_scan(folder, false);
        }

        Ok(app)
    }

    fn init_audio(sdl: &Sdl) -> Result<AudioOutput, String> {
        let audio = match sdl.audio() {
            Ok(audio) => audio,
            Err(e) => return Err(format!("No audio: {e}")),
        };

        let device = audio.default_playback_device();
        let rate = match device.format() {
            Ok((spec, _)) => spec.freq.unwrap_or(48_000),
            Err(e) => {
                log::warn!("Could not query default playback device format ({e}), using 48000 Hz");

                48_000
            }
        };

        log::debug!("device rate: {rate}");

        let spec = AudioSpec {
            freq: Some(rate),
            channels: Some(2),
            format: Some(AudioFormat::f32_sys()),
        };

        let device_name = device
            .name()
            .unwrap_or_else(|_| String::from("unknown device"));
        match device.open_device_stream(Some(&spec)) {
            Ok(stream) => {
                log::info!("audio: {device_name} at {rate} Hz");
                Ok(AudioOutput {
                    stream,
                    rate: rate as u32,
                })
            }
            Err(e) => Err(format!("Failed to open audio stream: {e}")),
        }
    }

    /// Starts scanning `folder` on a thread of its own, replacing any scan in
    /// progress; `finish_scan` takes the result. `rescan` keeps the focused
    /// game when the list arrives.
    fn start_scan(&mut self, folder: PathBuf, rescan: bool) {
        self.notice_queue.remove(NoticeSource::Library);
        let id = self.next_scan_id;
        self.next_scan_id += 1;
        let scanning = Scanning {
            id,
            folder: folder.clone(),
            rescan,
        };

        let events = self.events.event_sender();
        library::spawn_scan(id, folder, self.scan_sx.clone(), move || {
            let _ = events.push_custom_event(Wake);
        });
        self.scanning = Some(scanning)
    }

    /// Uses a finished scan if it is the one in progress, else drops it: logs
    /// it, gives its notices and sets the library.
    fn finish_scan(&mut self, done: ScanDone) {
        // Only the newest scan counts; a superseded one is dropped.
        let Some(scanning) = self.scanning.take_if(|s| s.id == done.id) else {
            return;
        };

        match done.result {
            Ok(scan) => {
                let greyed = scan.games.iter().filter(|g| g.unplayable.is_some()).count();
                log::info!(
                    "library {}: {} games ({greyed} greyed), {} folders skipped, in {:.0?}",
                    done.folder.display(),
                    scan.games.len(),
                    scan.skipped.len(),
                    done.took
                );
                if scan.stopped {
                    self.notice_queue.push(Notice::new_info(
                        NoticeSource::Library,
                        format!(
                            "{} is too large: only the first {} entries were scanned",
                            done.folder.display(),
                            library::MAX_ENTRIES
                        ),
                    ));
                }

                if !scanning.rescan && matches!(self.screen, Screen::Library) {
                    self.gui.focus_first_game();
                }

                self.library = Library::Scanned {
                    folder: done.folder,
                    games: scan.games,
                }
            }
            Err(e) => {
                self.notice_queue.push(Notice::new_error(
                    NoticeSource::Library,
                    format!(
                        "can't open the library folder {}: {e}",
                        done.folder.display()
                    ),
                ));
                self.library = Library::Missing(done.folder)
            }
        }
    }

    pub fn with_rom_path(rom_path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let mut new_app = Self::new()?;
        let screen = new_app.load(rom_path.as_ref());
        new_app.set_screen(screen);

        Ok(new_app)
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error>> {
        let creator = self.canvas.texture_creator();
        let mut texture = creator.create_texture_streaming(PixelFormat::RGBA32, 160, 144)?;
        texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);
        let mut gui_textures: GuiTextures = HashMap::new();

        'running: loop {
            while let Ok(done) = self.scan_rx.try_recv() {
                self.finish_scan(done);
            }

            while let Some(event) = self.event_pump.poll_event() {
                if !self.keep_running(event) {
                    break 'running;
                }
            }

            while let Ok(outcome) = self.dialog_rx.try_recv() {
                match outcome {
                    DialogOutcome::RomChosen(path_buf) => {
                        self.pauses.remove(PauseReason::Dialog);
                        let new_screen = self.load(&path_buf);
                        self.set_screen(new_screen);
                    }
                    DialogOutcome::FolderChosen(folder) => {
                        self.resume_from(PauseReason::Dialog);
                        if folder.to_str().is_some() {
                            self.settings.library = Some(folder.clone());
                            self.save_settings();
                        } else {
                            self.notify(Notice::new_error(
                                NoticeSource::Library,
                                format!(
                                    "{} can't be saved as the library (its name isn't UTF-8); it is used until you quit",
                                    folder.display()
                                ),
                            ));
                        }
                        self.start_scan(folder, false);
                    }
                    DialogOutcome::Cancelled => self.resume_from(PauseReason::Dialog),
                    DialogOutcome::Failed(error) => {
                        self.notify(Notice::new_error(NoticeSource::Dialog, error));
                        match &mut self.screen {
                            Screen::Library => {
                                self.pauses.remove(PauseReason::Dialog);
                                let screen = Screen::Library;
                                self.set_screen(screen);
                            }
                            Screen::Running(_) => self.resume_from(PauseReason::Dialog),
                        }
                    }
                }
            }

            match self.screen.update(
                self.audio
                    .as_ref()
                    .map(|a| (&*a.stream, self.settings.gain())),
            ) {
                Ok(_) => {}
                Err(e) => {
                    let error =
                        Notice::new_error(NoticeSource::Game, format!("emulation stopped: {e}"));
                    self.notify(error);
                    self.set_screen(Screen::Library);
                }
            }

            if let Screen::Running(session) = &mut self.screen {
                for notice in session.take_notices() {
                    self.notify(notice);
                }
            }

            self.notice_queue.update(Instant::now());

            let size = self.canvas.output_size()?;
            let in_game = matches!(self.screen, Screen::Running(_));
            self.gui.set_ppp(gui_scale(size));
            // The display, its scale or the taskbar may have changed. A
            // fullscreen window has no borders, so it keeps the last windowed
            // answer.
            if !self.settings.fullscreen
                && let Some(largest) = largest_fitting_scale(self.canvas.window())
            {
                self.gui.set_largest_scale(largest);
            }
            let notices = self.notice_queue.shown().collect();
            let paused = self.pauses.contains(PauseReason::Player) && in_game;
            let view = match self.screen {
                Screen::Library => View::Library {
                    library: &self.library,
                    scanning: self.scanning.as_ref().map(|s| s.folder.as_path()),
                },
                Screen::Running(_) => View::Game,
            };
            let (mut output, choice) = self.gui.run(size, view, paused, notices, &self.settings);
            self.set_text_input();
            let repaint = output
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .map_or(Duration::MAX, |viewport| viewport.repaint_delay);

            gui::apply_textures(&creator, &mut gui_textures, &mut output.textures_delta)?;
            let primitives = self.gui.tessellate(&mut output);
            self.draw(
                &mut texture,
                &gui_textures,
                &primitives,
                output.pixels_per_point,
            )?;
            gui::free_textures(&mut gui_textures, &mut output.textures_delta);

            match choice {
                Some(MenuChoice::Resume) => self.set_menu(false),
                Some(MenuChoice::ToLibrary) => self.set_screen(Screen::Library),
                Some(MenuChoice::Setting { change, save }) => {
                    match change {
                        settings::SettingChange::Volume(_)
                        | settings::SettingChange::Muted(_)
                        | settings::SettingChange::Palette(_) => self.settings.apply(change),
                        settings::SettingChange::Fullscreen(fullscreen) => {
                            if fullscreen != self.settings.fullscreen
                                && self.set_fullscreen(fullscreen)
                            {
                                self.settings.apply(change);
                            }
                        }
                        settings::SettingChange::Scale(_) => {
                            // While fullscreen the choice is only saved; it
                            // takes effect on leaving fullscreen.
                            self.settings.apply(change);
                            if !self.settings.fullscreen {
                                self.resize_to_scale();
                            }
                        }
                        settings::SettingChange::Theme(theme) => {
                            self.gui
                                .set_theme(theme.is_dark(sdl3::VideoSubsystem::get_system_theme()));
                            self.settings.apply(change);
                        }
                    }
                    if save {
                        self.save_settings();
                    }
                }
                Some(MenuChoice::Quit) => break 'running,
                Some(MenuChoice::ChooseFolder) => {
                    self.open_folder_dialog();
                }
                Some(MenuChoice::Launch(rom)) => {
                    let screen = self.load(&rom);
                    self.set_screen(screen);
                }
                Some(MenuChoice::OpenRom) => {
                    self.open_dialogue();
                }
                Some(MenuChoice::Rescan) => {
                    let folder = match &self.library {
                        Library::Scanned { folder, .. } | Library::Missing(folder) => {
                            Some(folder.clone())
                        }
                        Library::NoFolder => None,
                    };
                    if let Some(folder) = folder {
                        self.start_scan(folder, true);
                    }
                }
                Some(MenuChoice::Capture(button)) => self.start_capture(button),
                Some(MenuChoice::RemoveControl(button, control)) => {
                    let mut bindings = self.settings.bindings.clone();
                    bindings.remove(button, control);
                    self.apply_bindings(bindings);
                }
                Some(MenuChoice::ResetControls) => self.apply_bindings(Bindings::default()),
                None => {}
            }

            match self.screen.wake_at() {
                Some(time) => std::thread::sleep(time.saturating_duration_since(Instant::now())),
                None => {
                    let now = Instant::now();
                    let event =
                        match idle::idle_wait(now, repaint, self.notice_queue.next_change(now)) {
                            Some(ms) => self.event_pump.wait_event_timeout_ms(ms),
                            None => Some(self.event_pump.wait_event()),
                        };
                    if let Some(event) = event
                        && !self.keep_running(event)
                    {
                        break 'running;
                    }
                }
            }
        }

        // Quit or the window closed: no screen is left to show an error on.
        if let Some(message) = self.flush_session() {
            log::error!("{message}");
        }

        Ok(())
    }

    fn handle_event(&mut self, mut event: Sdl3Event) -> ControlFlow {
        event.convert_coords(&self.canvas);
        let layer = if self.capture.is_some() {
            Layer::Capture
        } else if self.gui.menu_open() {
            Layer::Menu
        } else if matches!(self.screen, Screen::Library) {
            Layer::Library
        } else {
            Layer::Game
        };
        let action = match routing::route(&event, layer) {
            Route::App => match event {
                Sdl3Event::Quit { .. } => Some(Action::Quit),
                Sdl3Event::DropFile { filename, .. } => Some(Action::Load(filename.into())),
                Sdl3Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => {
                    self.release_all_buttons();
                    if let Some(capture) = self.capture.as_mut() {
                        capture.drop_pending();
                    }

                    None
                }
                Sdl3Event::GamepadAdded { which, .. } => {
                    if let Some(ref gamepad_system) = self.gamepad_system {
                        let gamepad = match gamepad_system.open(which) {
                            Ok(gamepad) => gamepad,
                            Err(e) => {
                                self.notify(Notice::new_error(
                                    NoticeSource::Gamepad,
                                    format!("could not open gamepad ({which}): {e}"),
                                ));
                                return ControlFlow::Continue;
                            }
                        };

                        self.notify(Notice::new_info(
                            NoticeSource::Gamepad,
                            format!(
                                "Gamepad connected: {}",
                                gamepad.name().unwrap_or(String::from("unknown"))
                            ),
                        ));
                        self.gamepads
                            .insert(which, (gamepad, GamepadAxes::default()));
                    }

                    None
                }
                Sdl3Event::GamepadRemoved { which, .. } => {
                    if self.gamepads.remove(&which).is_some() {
                        self.notify(Notice::new_info(
                            NoticeSource::Gamepad,
                            String::from("Gamepad disconnected"),
                        ));
                        self.screen
                            .handle_input(&event, &mut self.input, &mut self.gamepads)
                    }

                    None
                }
                Sdl3Event::Unknown { type_, .. }
                    if type_ == sdl3::sys::events::SDL_EVENT_SYSTEM_THEME_CHANGED.0 =>
                {
                    self.gui.set_theme(
                        self.settings
                            .theme
                            .is_dark(sdl3::VideoSubsystem::get_system_theme()),
                    );
                    None
                }
                _ => None,
            },
            Route::Hotkey(hotkey) => self.handle_hotkeys(hotkey),
            Route::Menu => {
                self.set_menu(!self.gui.menu_open());
                None
            }
            Route::Back => {
                if !self.gui.back() {
                    self.set_menu(false);
                }
                None
            }
            Route::Gui => {
                if let Sdl3Event::GamepadAxisMotion {
                    which, axis, value, ..
                } = event
                {
                    if let Some((_, stick)) = self.gamepads.get_mut(&which) {
                        let change = stick.motion(axis, value);
                        self.gui.push_stick(change);
                    }
                } else {
                    self.gui.push(&event);
                }
                None
            }
            Route::Screen => {
                self.screen
                    .handle_input(&event, &mut self.input, &mut self.gamepads);
                None
            }
            Route::CancelCapture => {
                self.end_capture();
                None
            }
            Route::Capture => {
                let control = match event {
                    Sdl3Event::KeyDown {
                        scancode: Some(key),
                        ..
                    } => {
                        if let Some(capture) = self.capture.as_mut() {
                            capture.key_down(key);
                        }
                        None
                    }
                    Sdl3Event::KeyUp {
                        scancode: Some(key),
                        ..
                    } => {
                        if self.sdl.keyboard().focused_window_id().is_none() {
                            if let Some(capture) = self.capture.as_mut() {
                                capture.drop_pending();
                            }
                            None
                        } else {
                            self.capture
                                .as_mut()
                                .and_then(|c| c.key_up(key))
                                .map(Control::Key)
                        }
                    }
                    Sdl3Event::GamepadButtonDown { button, .. } => Some(Control::Pad(button)),
                    Sdl3Event::GamepadAxisMotion {
                        which, axis, value, ..
                    } => self
                        .gamepads
                        .get_mut(&which)
                        .and_then(|(_, stick)| stick.motion(axis, value).pressed),
                    _ => None,
                };

                if let Some(control) = control
                    && let Some(ref capture) = self.capture
                {
                    let mut bindings = self.settings.bindings.clone();
                    match bindings.add(capture.button(), control) {
                        Err(BindingsError::Reserved(control)) => {
                            self.notify(Notice::new_info(
                                NoticeSource::Controls,
                                format!("{} is reserved", control.label()),
                            ));
                        }
                        Ok(moved_from) => {
                            if let Some(from) = moved_from {
                                self.notify(Notice::new_info(
                                    NoticeSource::Controls,
                                    format!(
                                        "{} moved from {from:?} to {:?}",
                                        control.label(),
                                        capture.button(),
                                    ),
                                ));
                            }
                            if bindings != self.settings.bindings {
                                self.apply_bindings(bindings);
                            }
                            self.end_capture();
                        }
                        Err(_) => {} // add returns only Reserved
                    }
                }
                None
            }
            Route::Ignore => None,
        };

        if let Some(action) = action {
            match action {
                Action::Quit => ControlFlow::Quit,
                Action::Load(path_buf) => {
                    let screen = self.load(&path_buf);
                    ControlFlow::ChangeScreen(screen)
                }
                Action::OpenDialog => self.open_dialogue(),
            }
        } else {
            ControlFlow::Continue
        }
    }

    fn handle_hotkeys(&mut self, hotkey: Hotkey) -> Option<Action> {
        match hotkey {
            Hotkey::VolumeUp => self.step_volume(true),
            Hotkey::VolumeDown => self.step_volume(false),
            Hotkey::ToggleMute => {
                let message = self.settings.toggle_mute();
                self.notify(Notice::new_info(NoticeSource::Volume, message));
                self.save_settings();
            }
            Hotkey::ToggleFullscreen => self.toggle_fullscreen(),
            Hotkey::TogglePause => {
                if let Screen::Running(_) = &mut self.screen {
                    if self.pauses.contains(PauseReason::Player) {
                        self.resume_from(PauseReason::Player);
                    } else {
                        self.pause_for(PauseReason::Player);
                    }
                }
            }
            Hotkey::OpenRom => return Some(Action::OpenDialog),
        }

        None
    }

    fn open_dialogue(&mut self) -> ControlFlow {
        if !self.pauses.contains(PauseReason::Dialog) {
            let sender = self.dialog_sx.clone();
            if let Err(err) = show_open_file_dialog(
                &[
                    DialogFileFilter {
                        name: "Game Boy ROM",
                        pattern: "gb;gbc",
                    },
                    DialogFileFilter {
                        name: "All files",
                        pattern: "*",
                    },
                ],
                None::<PathBuf>,
                false,
                self.canvas.window(),
                dialog_callback(sender, DialogOutcome::RomChosen, self.events.event_sender()),
            ) {
                let error = format!("{err}");
                self.notify(Notice::new_error(NoticeSource::Dialog, error));
                match self.screen {
                    Screen::Library => {
                        let screen = Screen::Library;
                        ControlFlow::ChangeScreen(screen)
                    }
                    Screen::Running(_) => ControlFlow::Continue,
                }
            } else {
                self.pause_for(PauseReason::Dialog);
                ControlFlow::Continue
            }
        } else {
            ControlFlow::Continue
        }
    }

    fn set_menu(&mut self, open: bool) {
        if open {
            self.release_all_buttons();
            self.pause_for(PauseReason::Menu);
        } else {
            self.end_capture();
            self.resume_from(PauseReason::Menu);
        }
        self.gui.set_menu(open);
    }

    fn pause_for(&mut self, reason: PauseReason) {
        if self.pauses.add(reason)
            && let Screen::Running(session) = &mut self.screen
        {
            session.pause();
        }
    }

    fn resume_from(&mut self, reason: PauseReason) {
        if self.pauses.remove(reason)
            && let Screen::Running(session) = &mut self.screen
        {
            session.unpause();
        }
    }

    fn step_volume(&mut self, up: bool) {
        let message = self.settings.step_volume(up);
        self.notify(Notice::new_info(NoticeSource::Volume, message));
        self.save_settings();
    }

    fn toggle_fullscreen(&mut self) {
        if self.set_fullscreen(!self.settings.fullscreen) {
            self.settings.fullscreen.toggle();
            self.save_settings();
        }
    }

    fn set_fullscreen(&mut self, fullscreen: bool) -> bool {
        if let Err(e) = self.canvas.window_mut().set_fullscreen(fullscreen) {
            self.notify(Notice::new_error(
                NoticeSource::Fullscreen,
                format!("error toggling fullscreen: {e}"),
            ));
            false
        } else {
            if !fullscreen {
                // Let SDL finish restoring the old windowed size first, so it
                // doesn't undo ours.
                self.canvas.window().sync();
                self.resize_to_scale();
            }
            true
        }
    }

    fn set_text_input(&mut self) {
        let window = self.canvas.window();
        let text_input = window.subsystem().text_input();
        let wanted = self.gui.wants_text();
        if wanted != text_input.is_active(window) {
            if wanted {
                text_input.start(window);
            } else {
                text_input.stop(window);
            }
        }
    }

    fn draw(
        &mut self,
        texture: &mut Texture<'_>,
        gui_textures: &GuiTextures<'_>,
        primitives: &[egui::ClippedPrimitive],
        ppp: f32,
    ) -> Result<(), Box<dyn Error>> {
        match &mut self.screen {
            Screen::Library => {
                self.canvas.set_draw_color(Color::RGB(255, 255, 255));
                self.canvas.clear();
            }
            Screen::Running(session) => {
                let clear_color = shade_rgba(self.settings.palette, Shade::Black);

                self.canvas.set_draw_color(Color::RGB(
                    clear_color[0],
                    clear_color[1],
                    clear_color[2],
                ));
                self.canvas.clear();

                if session.take_frame(self.settings.palette, &mut self.rgba) {
                    texture.update(None, &*self.rgba, Frame::WIDTH * 4)?;
                }

                let (w, h) = self.canvas.output_size()?;

                let (x, y, vw, vh) = integer_viewport(w, h);
                self.canvas.copy(
                    texture,
                    None,
                    FRect::new(x as f32, y as f32, vw as f32, vh as f32),
                )?;
            }
        }

        gui::paint(&mut self.canvas, gui_textures, primitives, ppp)?;
        self.canvas.present();

        Ok(())
    }

    /// Builds the screen for `rom_path`. The running game is saved first, so
    /// reopening the same ROM reads the latest save, not the one before it.
    fn load(&mut self, rom_path: &Path) -> Screen {
        let save_error = self.flush_session();

        let screen = match Cartridge::from_filepath(rom_path) {
            Ok(cartridge) => Screen::Running(Box::new(Session::new(
                cartridge,
                rom_path,
                self.audio_rate(),
            ))),
            Err(err) => {
                let error = format!("could not load {}: {err}", rom_path.display());
                self.notify(Notice::new_error(NoticeSource::Game, error));
                Screen::Library
            }
        };

        if let Some(message) = save_error {
            self.notify(Notice::new_error(NoticeSource::Save, message));
        }
        screen
    }

    fn notify(&mut self, notice: Notice) {
        self.notice_queue.push(notice);
    }

    /// Every session end comes through here (Esc, another ROM, an emulation
    /// error), so the outgoing game is saved first. Flushing twice is
    /// harmless: the second finds nothing unsaved.
    fn set_screen(&mut self, mut screen: Screen) {
        if let Some(ref audio) = self.audio {
            let _ = audio.stream.clear();
            let _ = audio.stream.pause();
        }

        if let Some(message) = self.flush_session() {
            self.notify(Notice::new_error(NoticeSource::Save, message));
        }

        match &screen {
            Screen::Library => {
                let _ = self.canvas.window_mut().set_title("gameboy-emu");
            }
            Screen::Running(session) => {
                let _ = self.canvas.window_mut().set_title(session.name());
            }
        }
        self.release_all_buttons();

        // A new screen starts unpaused with the menu closed. An open file dialog
        // still owns its reason: its outcome arrives later.
        let dialog = self.pauses.contains(PauseReason::Dialog);
        self.pauses.clear();
        self.gui.set_menu(false);
        if dialog {
            self.pauses.add(PauseReason::Dialog);
            if self.pauses.is_paused()
                && let Screen::Running(session) = &mut screen
            {
                session.pause();
            }
        }

        if let (Screen::Running(old), Screen::Library) = (&self.screen, &screen) {
            self.gui.focus_game(old.rom_path());
        }

        self.screen = screen;
    }

    fn release_all_buttons(&mut self) {
        let buttons = self.input.release_all();
        if let Screen::Running(ref mut session) = self.screen {
            session.release_buttons(&buttons);
        }
    }

    fn start_capture(&mut self, button: Button) {
        self.capture = Some(Capture::new(button));
        self.gui.set_capture(Some(button));
    }

    fn end_capture(&mut self) {
        self.capture = None;
        self.gui.set_capture(None);
    }

    fn apply_bindings(&mut self, bindings: Bindings) {
        self.settings.set_bindings(bindings);
        self.input = Input::new(&self.settings.bindings);
        self.save_settings();
    }

    fn keep_running(&mut self, event: Sdl3Event) -> bool {
        match self.handle_event(event) {
            ControlFlow::Quit => false,
            ControlFlow::ChangeScreen(screen) => {
                self.set_screen(screen);
                true
            }
            ControlFlow::Continue => true,
        }
    }

    /// Writes the running game's save, if it has unsaved changes. Returns
    /// the message to show when that fails.
    fn flush_session(&mut self) -> Option<String> {
        match &mut self.screen {
            Screen::Running(session) => session
                .flush()
                .err()
                .map(|e| format!("Save not written: {e}")),
            Screen::Library => None,
        }
    }

    fn save_settings(&mut self) {
        if let Some(ref path) = self.settings_path
            && let Err(e) = settings::save(path, &self.settings)
        {
            let notice = Notice::new_error(
                NoticeSource::Settings,
                format!("could not save settings: {e}"),
            );
            self.notify(notice);
        }
    }

    fn audio_rate(&self) -> Option<u32> {
        self.audio.as_ref().map(|a| a.rate)
    }

    /// Shows an error that arose before the app existed, such as having no
    /// log file.
    pub fn report_log_error(&mut self, message: String) {
        self.notify(Notice::new_error(NoticeSource::Log, message));
    }

    /// Sizes the window to the saved scale, or the largest that fits, and
    /// centres it on its display.
    fn resize_to_scale(&mut self) {
        let window = self.canvas.window_mut();
        let largest = largest_fitting_scale(window).unwrap_or(MAX_SCALE);
        let result = size_to_scale(window, self.settings.scale, largest);
        self.gui.set_largest_scale(largest);
        if let Err(e) = result {
            self.notify(window_size_error(e));
        }
    }

    fn open_folder_dialog(&mut self) {
        // One dialog at a time, shared with the file dialog.
        if self.pauses.contains(PauseReason::Dialog) {
            return;
        }
        // Start in the folder being scanned, else the current one; SDL panics
        // on a path that isn't UTF-8.
        let current = match &self.library {
            Library::Scanned { folder, .. } | Library::Missing(folder) => Some(folder.as_path()),
            Library::NoFolder => None,
        };
        let start = self
            .scanning
            .as_ref()
            .map(|s| s.folder.as_path())
            .or(current)
            .and_then(|folder| folder.to_str().map(PathBuf::from));
        show_open_folder_dialog(
            start,
            false,
            self.canvas.window(),
            dialog_callback(
                self.dialog_sx.clone(),
                DialogOutcome::FolderChosen,
                self.events.event_sender(),
            ),
        );
        self.pause_for(PauseReason::Dialog);
    }
}

/// The largest scale SDL's answers allow, if there is no answer to go on.
const MAX_SCALE: u8 = 10;

/// The largest scale that fits on the window's display, or `None` if SDL
/// cannot say where the window is or how much room the display has.
fn largest_fitting_scale(window: &Window) -> Option<u8> {
    let bounds = window.get_display().ok()?.get_usable_bounds().ok()?;
    Some(largest_scale(
        (bounds.width(), bounds.height()),
        window.border_size().unwrap_or_default(),
        window.pixel_density(),
    ))
}

/// Sizes the window to a scale, no larger than `largest`, and centres it.
/// The size comes first, so the centring uses it.
fn size_to_scale(
    window: &mut Window,
    scale: u8,
    largest: u8,
) -> Result<(), sdl3::IntegerOrSdlError> {
    let (w, h) = window_size(scale.min(largest), window.pixel_density());
    window.set_size(w, h)?;
    window.set_position(WindowPos::Centered, WindowPos::Centered);
    Ok(())
}

fn window_size_error(e: sdl3::IntegerOrSdlError) -> Notice {
    Notice::new_error(
        NoticeSource::Settings,
        format!("could not resize the window: {e}"),
    )
}

/// The callback for either dialog: the first path chosen becomes `chosen(path)`.
fn dialog_callback(
    sender: Sender<DialogOutcome>,
    chosen: fn(PathBuf) -> DialogOutcome,
    events: EventSender,
) -> DialogCallback {
    Box::new(move |result, _| {
        let outcome = match result {
            Ok(paths) => match paths.into_iter().next() {
                Some(path) => chosen(path),
                None => DialogOutcome::Cancelled,
            },
            Err(DialogError::Canceled) => DialogOutcome::Cancelled,
            Err(err) => DialogOutcome::Failed(format!("{err}")),
        };
        let _ = sender.send(outcome);
        let _ = events.push_custom_event(Wake);
    })
}
