use std::{
    error::Error,
    io,
    path::Path,
    time::{Duration, Instant, SystemTime},
};

use gameboy_emu::{
    memory::{Button, Cartridge},
    system::{MachineStep, System},
};
use sdl3::{
    event::Event as Sdl3Event,
    keyboard::{Mod, Scancode},
};

use crate::{
    clock_sync::ClockSync,
    display::{RGBA_LEN, write_rgba32},
    input::Input,
    pacing::{MCYCLES_PER_FRAME, Pacer},
    saves::SaveFile,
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

/// How long a save notice stays on screen.
const NOTICE_TIME: Duration = Duration::from_secs(5);

pub struct Session {
    name: String,
    system: System,
    pacer: Pacer,
    last_frame: u64,
    paused: bool,
    stopwatch: Stopwatch,
    frame_count: u64,
    save_file: Option<SaveFile>,
    notice: Option<(String, Instant)>,
    clock_sync: Option<ClockSync>,
}

impl Session {
    pub fn new(mut cartridge: Cartridge, rom_path: &Path) -> Self {
        // On an error there is no SaveFile, so the file is never overwritten.
        let (save_file, notice) = match SaveFile::open(rom_path, &mut cartridge) {
            Ok(save_file) => (save_file, None),
            Err(e) => (None, Some((format!("{e}"), Instant::now()))),
        };

        let clock_sync = if cartridge.clock().is_some() {
            save_file
                .as_ref()
                .map(|save| ClockSync::open(save.footer_timestamp(), SystemTime::now(), 0))
                .or(Some(ClockSync::new(SystemTime::now(), 0)))
        } else {
            None
        };

        let stem = rom_path
            .file_stem()
            .unwrap_or(rom_path.as_os_str())
            .to_string_lossy()
            .into_owned();

        let name = window_title(cartridge.header().title.as_deref(), &stem);

        let system = System::new(cartridge);
        let pacer = Pacer::new(Instant::now());
        let last_frame = u64::MAX;

        let stopwatch = Stopwatch {
            total: Duration::ZERO,
            running_since: Some(Instant::now()),
        };

        Session {
            name,
            system,
            pacer,
            last_frame,
            paused: false,
            stopwatch,
            save_file,
            frame_count: 0,
            notice,
            clock_sync,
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
            self.pacer = Pacer::new(Instant::now());
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn handle_input(&mut self, event: &Sdl3Event, input: &mut Input<Scancode>) {
        match event {
            Sdl3Event::KeyDown {
                scancode: Some(Scancode::P),
                keymod,
                repeat: false,
                ..
            } if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
                if self.paused {
                    self.unpause();
                } else {
                    self.pause();
                }
            }
            Sdl3Event::KeyDown {
                scancode: Some(key),
                ..
            } => {
                input.key_down(*key).apply(&mut self.system);
            }
            Sdl3Event::KeyUp {
                scancode: Some(key),
                ..
            } => {
                input.key_up(*key).apply(&mut self.system);
            }
            _ => {}
        }
    }

    pub fn update(&mut self) -> Result<(), Box<dyn Error>> {
        self.sync_clock();

        if !self.paused {
            let frames = self.pacer.frames_due(Instant::now());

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
            self.show_notice(message);
        }

        Ok(())
    }

    pub fn take_frame(&mut self, out: &mut [u8; RGBA_LEN]) -> bool {
        if self.last_frame != self.system.frames_completed() {
            self.last_frame = self.system.frames_completed();
            write_rgba32(self.system.frame(), out);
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
            Some(self.pacer.next_due())
        } else {
            None
        }
    }

    pub fn show_notice(&mut self, message: String) {
        self.notice = Some((message, Instant::now()));
    }

    /// The current notice, for `NOTICE_TIME` after it was set.
    pub fn notice(&self) -> Option<&str> {
        self.notice
            .as_ref()
            .filter(|(_, since)| since.elapsed() < NOTICE_TIME)
            .map(|(message, _)| message.as_str())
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
        eprintln!(
            "frames {} in {secs:.2} s ({:.2}/s)",
            self.frame_count,
            self.frame_count as f64 / secs
        );
    }
}

pub fn window_title(cartridge_title: Option<&str>, stem: &str) -> String {
    let name = cartridge_title.unwrap_or(stem);

    format!("{name} - gameboy-emu")
}
