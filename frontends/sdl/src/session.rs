use std::{
    collections::HashMap,
    error::Error,
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

use gameboy_emu::{
    audio::StereoFrame,
    memory::{Button, Cartridge},
    system::{MachineStep, System},
};
use sdl3::{audio::AudioStream, event::Event as Sdl3Event, gamepad::Gamepad, joystick::JoystickId};

use crate::{
    Notice, NoticeSource,
    audio::{AudioPipeline, AudioStats, DeviceWatch, interleave},
    clock_sync::ClockSync,
    display::{RGBA_LEN, write_rgba32},
    input::{Control, GamepadAxes, Input},
    pacing::{MCYCLES_PER_FRAME, QueuePacer, TimedPacer},
    saves::SaveFile,
    settings::Palette,
};

#[cfg(test)]
mod tests;

#[derive(Debug)]
struct Stopwatch {
    total: Duration,                // time from finished running stretches
    running_since: Option<Instant>, // Some while running
}

impl Stopwatch {
    fn start(&mut self, now: Instant) {
        if self.running_since.is_none() {
            self.running_since = Some(now);
        }
    }

    fn stop(&mut self, now: Instant) {
        if let Some(since) = self.running_since {
            self.total += now - since;
            self.running_since = None;
        }
    }

    fn elapsed(&self, now: Instant) -> Duration {
        match self.running_since {
            Some(since) => self.total + (now - since),
            None => self.total,
        }
    }
}

struct AudioSession {
    pipeline: AudioPipeline,
    pacer: QueuePacer,
    watch: DeviceWatch,
    stats: AudioStats,
    device_running: bool,
    native_buffer: Vec<StereoFrame>,
    output_buffer: Vec<StereoFrame>,
    interleaved_buffer: Vec<f32>,
    is_playing: bool,
    next_wake: Instant,
}

impl AudioSession {
    fn new(rate: u32) -> Self {
        Self {
            pipeline: AudioPipeline::new(rate),
            pacer: QueuePacer::new(rate),
            watch: DeviceWatch::new(Instant::now()),
            stats: AudioStats::new(),
            device_running: false,
            native_buffer: Vec::new(),
            output_buffer: Vec::new(),
            interleaved_buffer: Vec::new(),
            is_playing: true,
            next_wake: Instant::now(),
        }
    }

    fn produce_audio(&mut self, system: &mut System, stream: &AudioStream, gain: f32, frames: u32) {
        self.native_buffer.clear();
        self.output_buffer.clear();
        self.interleaved_buffer.clear();

        system.drain_audio_frames(&mut self.native_buffer);

        if !self.is_playing {
            return;
        }

        if self.native_buffer.len() < (frames * MCYCLES_PER_FRAME) as usize {
            self.native_buffer
                .resize((frames * MCYCLES_PER_FRAME) as usize, StereoFrame::zero());
        }

        self.pipeline
            .process(&self.native_buffer, gain, &mut self.output_buffer);
        interleave(&self.output_buffer, &mut self.interleaved_buffer);

        let _ = stream.put_data_f32(&self.interleaved_buffer);

        let queued = stream.queued_bytes().unwrap_or(0) as usize / 8;
        self.stats.pushed();
        self.watch.pushed(queued);

        if !self.device_running {
            let _ = stream.resume();
            self.device_running = true;
        }

        self.next_wake = Instant::now() + self.pacer.wake_after(queued);
    }
}

pub struct Session {
    name: String,
    system: System,
    timed_pacer: TimedPacer,
    last_frame: u64,
    last_palette: Palette,
    paused: bool,
    stopwatch: Stopwatch,
    frame_count: u64,
    save_file: Option<SaveFile>,
    clock_sync: Option<ClockSync>,
    audio: Option<AudioSession>,
    notices: Vec<Notice>,
    rom_path: PathBuf,
    faulted: bool,
}

impl Session {
    pub fn new(mut cartridge: Cartridge, rom_path: &Path, rate: Option<u32>) -> Self {
        let mut notices = Vec::new();
        let header = cartridge.header();
        log::info!(
            "loading {}: {}, {:?}, ROM {:?}, RAM {} bytes",
            rom_path.display(),
            header.title.as_deref().unwrap_or("(no title)"),
            header.kind,
            header.rom_size,
            cartridge.ram_len(),
        );

        // On an error there is no SaveFile, so the file is never overwritten.
        let save_file = match SaveFile::open(rom_path, &mut cartridge) {
            Ok(save_file) => save_file,
            Err(e) => {
                notices.push(Notice::new_error(NoticeSource::Save, format!("{e}")));

                None
            }
        };

        let clock_sync = cartridge.clock().map(|_| {
            let footer = save_file.as_ref().and_then(SaveFile::footer_timestamp);
            ClockSync::open(footer, SystemTime::now(), 0)
        });

        let stem = rom_path
            .file_stem()
            .unwrap_or(rom_path.as_os_str())
            .to_string_lossy()
            .into_owned();

        let name = window_title(cartridge.header().title.as_deref(), &stem);

        let system = System::new(cartridge);
        let last_frame = u64::MAX;

        let timed_pacer = TimedPacer::new(Instant::now());

        let audio = rate.map(AudioSession::new);

        let stopwatch = Stopwatch {
            total: Duration::ZERO,
            running_since: Some(Instant::now()),
        };

        Session {
            name,
            system,
            timed_pacer,
            last_frame,
            last_palette: Palette::Grey,
            paused: false,
            stopwatch,
            save_file,
            frame_count: 0,
            notices,
            clock_sync,
            audio,
            rom_path: rom_path.to_path_buf(),
            faulted: false,
        }
    }

    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn pause(&mut self) {
        self.paused = true;
        self.stopwatch.stop(Instant::now());
    }

    pub fn unpause(&mut self) {
        if self.paused {
            self.paused = false;
            self.stopwatch.start(Instant::now());
            self.timed_pacer = TimedPacer::new(Instant::now());
        }
    }

    pub fn rom_path(&self) -> &Path {
        &self.rom_path
    }

    pub fn handle_input(
        &mut self,
        event: &Sdl3Event,
        input: &mut Input,
        gamepads: &mut HashMap<JoystickId, (Gamepad, GamepadAxes)>,
    ) {
        match event {
            Sdl3Event::KeyDown {
                scancode: Some(key),
                ..
            } => {
                input.key_down(Control::Key(*key)).apply(&mut self.system);
            }
            Sdl3Event::KeyUp {
                scancode: Some(key),
                ..
            } => {
                input.key_up(Control::Key(*key)).apply(&mut self.system);
            }
            Sdl3Event::GamepadButtonDown { button, .. } => {
                input
                    .key_down(Control::Pad(*button))
                    .apply(&mut self.system);
            }
            Sdl3Event::GamepadButtonUp { button, .. } => {
                input.key_up(Control::Pad(*button)).apply(&mut self.system);
            }
            Sdl3Event::GamepadAxisMotion {
                axis, value, which, ..
            } => {
                let (_, stick) = match gamepads.get_mut(which) {
                    Some(stick) => stick,
                    None => return,
                };
                let stick_event = stick.motion(*axis, *value);

                if let Some(control) = stick_event.released {
                    input.key_up(control).apply(&mut self.system);
                }
                if let Some(control) = stick_event.pressed {
                    input.key_down(control).apply(&mut self.system);
                }
            }
            Sdl3Event::GamepadRemoved { .. } => {
                input
                    .release_matching(|control| control.is_gamepad())
                    .iter()
                    .for_each(|event| event.apply(&mut self.system));
            }
            _ => {}
        }
    }

    pub fn update(&mut self, audio: Option<(&AudioStream, f32)>) -> Result<(), Box<dyn Error>> {
        self.sync_clock();

        if let (Some((stream, _)), Some(audio)) = (audio, self.audio.as_mut()) {
            if self.paused && audio.device_running {
                if audio.is_playing {
                    let _ = stream.clear();
                    let _ = stream.pause();
                    audio.stats.cleared();
                    audio.device_running = false;
                }
            } else if !self.paused && !audio.device_running {
                audio.watch.restart(Instant::now());
            }
        };

        if !self.paused {
            let frames = match (audio, self.audio.as_mut()) {
                (Some((stream, _)), Some(audio)) => {
                    let mut queued = stream.queued_bytes().unwrap_or(0) as usize / 8;
                    let playing = audio.watch.observe(Instant::now(), queued);
                    if playing && !audio.is_playing {
                        let _ = stream.clear();
                        audio.watch.restart(Instant::now());
                        audio.stats.cleared();
                        queued = 0;
                        self.notices.push(Notice::new_info(
                            NoticeSource::AudioDevice,
                            String::from("audio device restored"),
                        ));
                    } else if !playing && audio.is_playing {
                        self.timed_pacer = TimedPacer::new(Instant::now());
                        self.notices.push(Notice::new_error(
                            NoticeSource::AudioDevice,
                            String::from("audio device lost"),
                        ));
                    }
                    audio.is_playing = playing;
                    if playing {
                        audio.stats.observe(queued);
                        audio.pacer.frames_to_run(queued)
                    } else {
                        self.timed_pacer.frames_due(Instant::now())
                    }
                }
                _ => self.timed_pacer.frames_due(Instant::now()),
            };

            'frames: for _ in 0..frames {
                for _ in 0..MCYCLES_PER_FRAME {
                    match self.system.step_machine_cycle() {
                        Ok(MachineStep::Cycle(_)) => {} // continue
                        Ok(MachineStep::Stopped) => {
                            break 'frames;
                        }
                        Err(e) => return Err(Box::new(e)),
                    }
                }
                self.frame_count += 1;
            }

            if !self.faulted
                && let Some(fault) = self.system.cpu_fault()
            {
                self.faulted = true;
                self.notices.push(Notice::new_error(
                    NoticeSource::Game,
                    format!(
                        "The game has crashed (illegal {} at 0x{:04X})",
                        fault.opcode, fault.addr,
                    ),
                ));
            }

            if let (Some((stream, gain)), Some(audio)) = (audio, self.audio.as_mut()) {
                audio.produce_audio(&mut self.system, stream, gain, frames);
            }
        }

        // After the frames, so this update's writes are seen at once; also
        // while paused, so a pending save still completes.
        if let Some(save) = self.save_file.as_mut()
            && let Err(e) = save.tick(self.system.cartridge(), Instant::now(), SystemTime::now())
        {
            let file = save
                .path()
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let message = format!("{file} not written: {e}");
            self.notices
                .push(Notice::new_error(NoticeSource::Save, message));
        }

        Ok(())
    }

    pub fn take_frame(&mut self, palette: Palette, out: &mut [u8; RGBA_LEN]) -> bool {
        if self.last_frame != self.system.frames_completed() || palette != self.last_palette {
            self.last_palette = palette;
            self.last_frame = self.system.frames_completed();
            write_rgba32(self.system.frame(), palette, out);
            true
        } else {
            false
        }
    }

    pub fn release_buttons(&mut self, buttons: &[Button]) {
        for &button in buttons {
            self.system.set_button(button, false);
        }
    }

    pub fn wake_at(&self) -> Option<Instant> {
        if !self.paused {
            match self.audio {
                Some(ref audio) if audio.is_playing => Some(audio.next_wake),
                _ => Some(self.timed_pacer.next_due()),
            }
        } else {
            None
        }
    }

    pub fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.notices)
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.sync_clock();
        match self.save_file.as_mut() {
            Some(saves) => saves.flush(self.system.cartridge(), SystemTime::now()),
            None => Ok(()),
        }
    }

    fn sync_clock(&mut self) {
        if let Some(clock_sync) = self.clock_sync.as_mut() {
            let secs = clock_sync.catch_up(SystemTime::now(), self.system.elapsed_ticks());
            self.system.advance_clock(secs);
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let elapsed = self.stopwatch.elapsed(Instant::now());
        let secs = elapsed.as_secs_f64();
        log::info!(
            "frames {} in {secs:.2} s ({:.2}/s)",
            self.frame_count,
            self.frame_count as f64 / secs
        );

        if let Some(ref audio) = self.audio {
            log::debug!(
                "underruns: {}, queue range: {:?}, audio frames dropped: {}",
                audio.stats.underruns(),
                audio.stats.queue_range(),
                self.system.audio_frames_dropped()
            )
        }
    }
}

pub fn window_title(cartridge_title: Option<&str>, stem: &str) -> String {
    let name = cartridge_title.unwrap_or(stem);

    format!("{name} - gameboy-emu")
}
