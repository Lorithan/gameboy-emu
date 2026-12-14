use std::{
    collections::HashMap,
    error::Error,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};

use gameboy_emu::{memory::Cartridge, video::Frame};
use log::Level;
use sdl3::{
    EventPump, GamepadSubsystem, Sdl,
    audio::{AudioFormat, AudioSpec, AudioStream, AudioStreamOwner},
    dialog::{DialogError, DialogFileFilter, show_open_file_dialog},
    event::WindowEvent,
    filesystem::get_pref_path,
    gamepad::Gamepad,
    joystick::JoystickId,
    keyboard::Scancode,
    mouse::MouseButton,
    pixels::{Color, PixelFormat},
    render::{Canvas, FRect, Texture},
    video::{FullscreenType, Window},
};

use crate::{
    display::{RGBA_LEN, integer_viewport},
    hotkeys::Hotkey,
    input::{Input, Stick},
    layout::{Label, PickerLayout, text_scale},
    session::Session,
    settings::Settings,
};

mod audio;
mod bindings;
mod clock_sync;
mod display;
mod hotkeys;
mod input;
mod layout;
mod logging;
mod pacing;
mod saves;
mod session;
mod settings;

pub use logging::setup_logger;
pub use sdl3::event::Event as Sdl3Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NoticeKind {
    Info,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Notice {
    message: String,
    kind: NoticeKind,
}

impl Notice {
    pub fn new_info(message: String) -> Self {
        Self {
            message,
            kind: NoticeKind::Info,
        }
    }

    pub fn new_error(message: String) -> Self {
        Self {
            message,
            kind: NoticeKind::Error,
        }
    }

    pub fn duration(&self) -> Duration {
        match self.kind {
            NoticeKind::Info => Duration::from_secs_f32(1.5),
            NoticeKind::Error => Duration::from_secs(5),
        }
    }

    pub fn level(&self) -> Level {
        match self.kind {
            NoticeKind::Info => Level::Info,
            NoticeKind::Error => Level::Error,
        }
    }
}

enum Screen {
    Picker { error: Option<String> },
    Running(Box<Session>),
}

impl Screen {
    /// Shows `message` on this screen: after any error the picker already
    /// has (that one explains why the game stopped), or as a session notice.
    fn report(&mut self, notice: Notice) {
        match self {
            Screen::Picker { error } => {
                log::log!(notice.level(), "{}", notice.message);

                if notice.kind != NoticeKind::Error {
                    return;
                }

                let message = notice.message;
                *error = Some(match error.take() {
                    Some(earlier) => format!("{earlier}. {message}"),
                    None => message,
                });
            }
            Screen::Running(session) => session.show_notice(notice),
        }
    }

    fn handle_input(
        &mut self,
        event: &sdl3::event::Event,
        input: &mut Input,
        gamepads: &mut HashMap<JoystickId, (Gamepad, Stick)>,
        size: (u32, u32),
    ) -> Option<Action> {
        match self {
            Screen::Picker { error } => match event {
                Sdl3Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    x,
                    y,
                    ..
                } => {
                    let layout = PickerLayout::new(size.0, size.1, error.as_deref());
                    layout
                        .button
                        .area
                        .contains(*x, *y)
                        .then_some(Action::OpenDialog)
                }
                Sdl3Event::KeyDown {
                    scancode: Some(Scancode::Return | Scancode::O),
                    ..
                } => Some(Action::OpenDialog),
                _ => None,
            },
            Screen::Running(session) => match event {
                Sdl3Event::KeyDown {
                    scancode: Some(Scancode::Escape),
                    ..
                } => Some(Action::ToPicker),
                event => {
                    session.handle_input(event, input, gamepads);
                    None
                }
            },
        }
    }

    fn update(&mut self, audio: Option<(&AudioStream, f32)>) -> Result<(), Box<dyn Error>> {
        match self {
            Screen::Picker { .. } => Ok(()),
            Screen::Running(session) => session.update(audio),
        }
    }

    fn wake_at(&self) -> Option<Instant> {
        match self {
            Screen::Picker { .. } => None,
            Screen::Running(session) => session.wake_at(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    Quit,
    Load(PathBuf),
    ToPicker,
    OpenDialog,
}

enum ControlFlow {
    Quit,
    ChangeScreen(Screen),
    Continue,
}

enum DialogOutcome {
    Chosen(PathBuf),
    Cancelled,
    Failed(String),
}

struct AudioOutput {
    stream: AudioStreamOwner,
    rate: u32,
}

pub struct Application {
    _sdl: Sdl,
    canvas: Canvas<Window>,
    event_pump: EventPump,
    gamepad_system: Option<GamepadSubsystem>,
    input: Input,
    rgba: Box<[u8; RGBA_LEN]>,
    screen: Screen,
    dialog_sx: Sender<DialogOutcome>,
    dialog_rx: Receiver<DialogOutcome>,
    dialog_open: bool,
    resume_after_dialog: bool,
    audio: Option<AudioOutput>,
    audio_notice: Option<String>,
    settings: Settings,
    settings_path: Option<PathBuf>,
    settings_notice: Option<String>,
    gamepads: HashMap<JoystickId, (Gamepad, Stick)>,
    gamepad_notice: Option<Notice>,
}

impl Application {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        // Settings first, as it may contain details that'll help with building the window
        let settings_path = match get_pref_path("", "gameboy-emu") {
            Ok(dir) => Some(dir.join("settings.toml")),
            Err(_) => None,
        };
        let (mut settings, settings_notice) = match settings_path {
            Some(ref path) => settings::load(path),
            None => (
                Settings::default(),
                Some(String::from("no path found for settings")),
            ),
        };

        let sdl_context = sdl3::init()?;
        let video_subsystem = sdl_context.video()?;
        log::info!(
            "SDL {}, video driver {}",
            sdl3::version::version(),
            video_subsystem.current_video_driver()
        );

        let (gamepad_system, gamepad_notice) = match sdl_context.gamepad() {
            Ok(gamepad) => {
                log::info!("gamepad support started");

                (Some(gamepad), None)
            }
            Err(e) => (
                None,
                Some(Notice::new_error(format!(
                    "Could not initialize gamepad system: {e}"
                ))),
            ),
        };

        let mut window = video_subsystem
            .window("gameboy-emu", 640, 576)
            .position_centered()
            .resizable()
            .build()?;

        if window.set_fullscreen(settings.fullscreen).is_err() {
            settings.fullscreen = window.fullscreen_state() != FullscreenType::Off;
        }
        window.set_minimum_size(160, 144)?;

        let canvas = window.into_canvas();
        log::info!("renderer {}", canvas.renderer_name);

        let (audio, audio_notice) = match Self::init_audio(&sdl_context) {
            Ok(audio) => (Some(audio), None),
            Err(e) => (None, Some(e)),
        };

        let rgba = Box::new([0xFFu8; RGBA_LEN]);

        let event_pump = sdl_context.event_pump()?;
        let input_handler = Input::new(&settings.bindings);

        let (dialog_sx, dialog_rx) = mpsc::channel();

        Ok(Self {
            _sdl: sdl_context,
            canvas,
            event_pump,
            gamepad_system,
            gamepad_notice,
            input: input_handler,
            rgba,
            screen: Screen::Picker { error: None },
            dialog_sx,
            dialog_rx,
            dialog_open: false,
            resume_after_dialog: false,
            audio,
            audio_notice,
            settings,
            settings_path,
            settings_notice,
            gamepads: HashMap::new(),
        })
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

    pub fn with_rom_path(rom_path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let mut new_app = Self::new()?;
        let screen = new_app.load(rom_path.as_ref());
        new_app.set_screen(screen);

        Ok(new_app)
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error>> {
        if let Some(notice) = self.audio_notice.take() {
            self.screen.report(Notice::new_error(notice));
        }

        if let Some(notice) = self.settings_notice.take() {
            self.screen.report(Notice::new_error(notice));
        }

        if let Some(notice) = self.gamepad_notice.take() {
            self.screen.report(notice);
        }

        let creator = self.canvas.texture_creator();
        let mut texture = creator.create_texture_streaming(PixelFormat::RGBA32, 160, 144)?;
        texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);

        'running: loop {
            while let Some(event) = self.event_pump.poll_event() {
                if !self.keep_running(event) {
                    break 'running;
                }
            }

            while let Ok(outcome) = self.dialog_rx.try_recv() {
                match outcome {
                    DialogOutcome::Chosen(path_buf) => {
                        let new_screen = self.load(&path_buf);
                        self.set_screen(new_screen);
                    }
                    DialogOutcome::Cancelled => {
                        if let Screen::Running(session) = &mut self.screen
                            && self.resume_after_dialog
                        {
                            session.unpause();
                        }
                    }
                    DialogOutcome::Failed(error) => match &mut self.screen {
                        Screen::Picker { .. } => {
                            log::warn!("{error}");
                            let screen = Screen::Picker { error: Some(error) };
                            self.set_screen(screen);
                        }
                        Screen::Running(session) => {
                            log::warn!("{error}");
                            if self.resume_after_dialog {
                                session.unpause();
                            }
                        }
                    },
                }

                self.dialog_open = false;
                self.resume_after_dialog = false;
            }

            match self.screen.update(
                self.audio
                    .as_ref()
                    .map(|a| (&*a.stream, self.settings.gain())),
            ) {
                Ok(_) => {}
                Err(e) => {
                    log::error!("emulation stopped: {e}");
                    let error = Some(format!("{e}"));
                    self.set_screen(Screen::Picker { error });
                }
            }

            self.draw(&mut texture)?;

            match self.screen.wake_at() {
                Some(time) => std::thread::sleep(time.saturating_duration_since(Instant::now())),
                None => {
                    if let Some(event) = self
                        .event_pump
                        .wait_event_timeout(Duration::from_millis(50))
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
        let action = match event {
            Sdl3Event::Quit { .. } => Some(Action::Quit),
            Sdl3Event::DropFile { filename, .. } => Some(Action::Load(filename.into())),
            Sdl3Event::Window {
                win_event: WindowEvent::FocusLost,
                ..
            } => {
                self.release_all_buttons();
                None
            }
            Sdl3Event::KeyDown {
                scancode: Some(scancode),
                keymod,
                repeat,
                ..
            } if let Some(hotkey) = hotkeys::hotkey(scancode, keymod, repeat) => {
                self.handle_hotkeys(hotkey)
            }
            Sdl3Event::GamepadAdded { which, .. } => {
                if let Some(ref gamepad_system) = self.gamepad_system {
                    let gamepad = match gamepad_system.open(which) {
                        Ok(gamepad) => gamepad,
                        Err(e) => {
                            self.screen.report(Notice::new_error(format!(
                                "could not open gamepad ({which}): {e}"
                            )));
                            return ControlFlow::Continue;
                        }
                    };

                    self.screen.report(Notice::new_info(format!(
                        "Gamepad connected: {}",
                        gamepad.name().unwrap_or(String::from("unknown"))
                    )));
                    self.gamepads.insert(which, (gamepad, Stick::default()));
                }

                None
            }
            Sdl3Event::GamepadRemoved { which, .. } => {
                if self.gamepads.remove(&which).is_some() {
                    self.screen
                        .report(Notice::new_info(String::from("Gamepad disconnected")));
                    self.screen.handle_input(
                        &event,
                        &mut self.input,
                        &mut self.gamepads,
                        self.canvas.output_size().unwrap_or((0, 0)),
                    )
                } else {
                    None
                }
            }
            other => self.screen.handle_input(
                &other,
                &mut self.input,
                &mut self.gamepads,
                self.canvas.output_size().unwrap_or((0, 0)),
            ),
        };

        if let Some(action) = action {
            match action {
                Action::Quit => ControlFlow::Quit,
                Action::Load(path_buf) => {
                    let screen = self.load(&path_buf);
                    ControlFlow::ChangeScreen(screen)
                }
                Action::ToPicker => ControlFlow::ChangeScreen(Screen::Picker { error: None }),
                Action::OpenDialog => {
                    // open dialog.
                    if !self.dialog_open {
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
                            Box::new(move |result, _| match result {
                                Ok(paths) => match paths.into_iter().next() {
                                    Some(path) => {
                                        let _ = sender.send(DialogOutcome::Chosen(path));
                                    }
                                    None => {
                                        let _ = sender.send(DialogOutcome::Cancelled);
                                    }
                                },
                                Err(DialogError::Canceled) => {
                                    let _ = sender.send(DialogOutcome::Cancelled);
                                }
                                Err(err) => {
                                    let error = format!("{err}");
                                    let _ = sender.send(DialogOutcome::Failed(error));
                                }
                            }),
                        ) {
                            let error = format!("{err}");
                            log::warn!("{error}");
                            match self.screen {
                                Screen::Picker { .. } => {
                                    let screen = Screen::Picker { error: Some(error) };
                                    ControlFlow::ChangeScreen(screen)
                                }
                                Screen::Running(_) => ControlFlow::Continue,
                            }
                        } else {
                            self.dialog_open = true;
                            if let Screen::Running(session) = &mut self.screen
                                && !session.is_paused()
                            {
                                session.pause();
                                self.resume_after_dialog = true;
                            }
                            ControlFlow::Continue
                        }
                    } else {
                        ControlFlow::Continue
                    }
                }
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
                if let Screen::Picker { .. } = self.screen {
                    return None;
                }

                let message = self.settings.toggle_mute();
                self.screen.report(Notice::new_info(message));
                self.save_settings();
            }
            Hotkey::ToggleFullscreen => self.toggle_fullscreen(),
            Hotkey::TogglePause => {
                if let Screen::Running(session) = &mut self.screen {
                    if session.is_paused() {
                        session.unpause();
                    } else {
                        session.pause();
                    }
                }
            }
            Hotkey::OpenRom => return Some(Action::OpenDialog),
        }

        None
    }

    fn step_volume(&mut self, up: bool) {
        if let Screen::Picker { .. } = self.screen {
            return;
        }
        let message = self.settings.step_volume(up);
        self.screen.report(Notice::new_info(message));
        self.save_settings();
    }

    fn toggle_fullscreen(&mut self) {
        if let Err(e) = self
            .canvas
            .window_mut()
            .set_fullscreen(!self.settings.fullscreen)
        {
            self.screen
                .report(Notice::new_error(format!("error toggling fullscreen: {e}")));
            return;
        }
        self.settings.fullscreen.toggle();
        self.save_settings();
    }

    fn draw(&mut self, texture: &mut Texture<'_>) -> Result<(), Box<dyn Error>> {
        match &mut self.screen {
            Screen::Picker { error } => {
                self.canvas.set_draw_color(Color::RGB(255, 255, 255));
                self.canvas.clear();

                let (w, h) = self.canvas.output_size()?;
                let layout = PickerLayout::new(w, h, error.as_deref());
                layout.draw(&mut self.canvas)?;
            }
            Screen::Running(session) => {
                self.canvas.set_draw_color(Color::RGB(0, 0, 0));
                self.canvas.clear();

                if session.take_frame(&mut self.rgba) {
                    texture.update(None, &*self.rgba, Frame::WIDTH * 4)?;
                }

                let (w, h) = self.canvas.output_size()?;

                let (x, y, vw, vh) = integer_viewport(w, h);
                self.canvas.copy(
                    texture,
                    None,
                    FRect::new(x as f32, y as f32, vw as f32, vh as f32),
                )?;

                if session.is_paused() {
                    const PAUSED: &str = "PAUSED";
                    let scale = text_scale(w, h);
                    let paused_box = Label::new(PAUSED, scale, 20, Color::WHITE)
                        .with_background(Color::BLACK)
                        .centered_on((w as f32 / 2.0, h as f32 / 2.0));

                    paused_box.draw(&mut self.canvas)?;
                }

                if let Some(notice) = session.notice() {
                    let scale = text_scale(w, h);
                    let notice_box = Label::new(notice, scale, 30, Color::WHITE)
                        .with_background(Color::BLACK)
                        .centered_on((w as f32 / 2.0, h as f32 * 0.85));

                    notice_box.draw(&mut self.canvas)?;
                }
            }
        }

        self.canvas.present();

        Ok(())
    }

    /// Builds the screen for `rom_path`. The running game is saved first, so
    /// reopening the same ROM reads the latest save, not the one before it.
    fn load(&mut self, rom_path: &Path) -> Screen {
        let save_error = self.flush_session();

        let mut screen = match Cartridge::from_filepath(rom_path) {
            Ok(cartridge) => Screen::Running(Box::new(Session::new(
                cartridge,
                rom_path,
                self.audio_rate(),
            ))),
            Err(err) => {
                log::error!("could not load {}: {err}", rom_path.display());
                Screen::Picker {
                    error: Some(format!("{err}")),
                }
            }
        };

        if let Some(message) = save_error {
            screen.report(Notice::new_error(message));
        }
        screen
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
            screen.report(Notice::new_error(message));
        }

        match &screen {
            Screen::Picker { .. } => {
                let _ = self.canvas.window_mut().set_title("gameboy-emu");
            }
            Screen::Running(session) => {
                let _ = self.canvas.window_mut().set_title(session.name());
            }
        }
        self.release_all_buttons();
        self.screen = screen;
    }

    fn release_all_buttons(&mut self) {
        let buttons = self.input.release_all();
        if let Screen::Running(ref mut session) = self.screen {
            session.release_buttons(&buttons);
        }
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
            Screen::Picker { .. } => None,
        }
    }

    fn save_settings(&mut self) {
        if let Some(ref path) = self.settings_path
            && let Err(e) = settings::save(path, &self.settings)
        {
            let notice = Notice::new_error(format!("could not save settings: {e}"));
            self.screen.report(notice);
        }
    }

    fn audio_rate(&self) -> Option<u32> {
        self.audio.as_ref().map(|a| a.rate)
    }

    /// Shows an error that arose before the app existed, such as having no
    /// log file.
    pub fn report_error(&mut self, message: String) {
        self.screen.report(Notice::new_error(message));
    }
}
