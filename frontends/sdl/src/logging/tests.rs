//! #135 G4: logging and the log file (docs/tasks/GUI.md, "G4 test contract").
//! Written ahead of implementation.
//!
//! `format_line` builds one log record: the seconds since the logger started,
//! right-aligned to the millisecond in brackets, the level padded to five, the
//! target, two spaces and the message. Continuation lines of a multi-line
//! message are indented to the column where the message starts. fern adds the
//! final line break, so the record has none.
//!
//! `open_log` keeps the previous run's `gameboy-emu.log` as
//! `gameboy-emu.old.log`, replacing any older one, and opens a fresh
//! `gameboy-emu.log` for appending. If the previous log cannot be renamed, it
//! appends to it and returns a warning. A missing folder is an error and
//! creates nothing.
//!
//! A notice is logged at its kind's level: Info at info, Error at error.

use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use log::Level;

use super::{format_line, open_log};
use crate::{Notice, NoticeSource};

const LOG: &str = "gameboy-emu.log";
const OLD_LOG: &str = "gameboy-emu.old.log";

struct ScratchDirectory(PathBuf);

impl ScratchDirectory {
    fn create() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "gameboy-emu-logging-tests-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create scratch directory: {error}"),
            }
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).expect("the file can be read")
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.path(name), text).expect("the file can be written");
    }

    fn entries(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.0)
            .expect("the scratch directory can be listed")
            .map(|entry| {
                entry
                    .expect("an entry can be read")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    /// One run: opens the log as a launch would, then writes `text` to it.
    fn run(&self, text: &str) {
        let (mut file, warning) = open_log(&self.0).expect("the log opens");
        assert!(warning.is_none(), "an ordinary launch gives no warning");
        file.write_all(text.as_bytes())
            .expect("the log can be written");
    }
}

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn line(millis: u64, level: Level, target: &str, message: &str) -> String {
    format_line(Duration::from_millis(millis), level, target, message)
}

// ---- The line format ----

#[test]
fn a_line_has_the_time_level_target_and_message() {
    assert_eq!(
        line(
            12_345,
            Level::Warn,
            "gameboy_sdl::session",
            "audio device lost"
        ),
        "[   12.345] WARN  gameboy_sdl::session  audio device lost"
    );
    assert_eq!(
        line(
            0,
            Level::Info,
            "gameboy_sdl",
            "gameboy-emu 0.1.0 (release) started"
        ),
        "[    0.000] INFO  gameboy_sdl  gameboy-emu 0.1.0 (release) started"
    );
}

#[test]
fn the_time_is_seconds_to_the_millisecond_right_aligned_to_nine() {
    let time = |millis| line(millis, Level::Info, "t", "m")[..11].to_string();
    assert_eq!(time(0), "[    0.000]");
    assert_eq!(time(7), "[    0.007]");
    assert_eq!(time(1_500), "[    1.500]");
    assert_eq!(time(60_000), "[   60.000]");
    assert_eq!(time(99_999_999), "[99999.999]");
    // Past nine characters (about 28 hours) the field widens rather than cuts.
    assert_eq!(
        line(123_456_789, Level::Info, "t", "m"),
        "[123456.789] INFO  t  m"
    );
}

#[test]
fn every_level_is_padded_to_five() {
    for (level, name) in [
        (Level::Error, "ERROR "),
        (Level::Warn, "WARN  "),
        (Level::Info, "INFO  "),
        (Level::Debug, "DEBUG "),
        (Level::Trace, "TRACE "),
    ] {
        let text = line(1, level, "t", "m");
        assert_eq!(&text[12..18], name, "{level}");
        assert_eq!(text.len(), "[    0.001] INFO  t  m".len(), "{level}");
    }
}

#[test]
fn a_one_line_message_gives_one_line() {
    let text = line(
        1,
        Level::Error,
        "gameboy_sdl",
        "Save not written: access denied",
    );
    assert!(!text.contains('\n') && !text.contains('\r'), "{text:?}");
    assert!(
        text.ends_with("  Save not written: access denied"),
        "{text:?}"
    );
}

#[test]
fn continuation_lines_are_indented_to_the_message() {
    assert_eq!(
        line(
            2_000,
            Level::Error,
            "gameboy_sdl",
            "error parsing 'settings.toml'\nbindings: unknown button \"x\""
        ),
        format!(
            "[    2.000] ERROR gameboy_sdl  error parsing 'settings.toml'\n{}bindings: unknown button \"x\"",
            " ".repeat(31)
        )
    );
    // The indent follows the target's length.
    let text = line(5, Level::Info, "gameboy_sdl::session", "one\ntwo\nthree");
    let column = "[    0.005] INFO  gameboy_sdl::session  ".len();
    let lines: Vec<&str> = text.split('\n').collect();
    assert_eq!(lines.len(), 3, "{text:?}");
    for (continuation, expected) in lines[1..].iter().zip(["two", "three"]) {
        assert_eq!(*continuation, format!("{}{expected}", " ".repeat(column)));
    }
}

#[test]
fn windows_line_breaks_in_a_message_are_line_breaks() {
    let text = line(1, Level::Warn, "t", "first\r\nsecond");
    assert!(!text.contains('\r'), "{text:?}");
    assert_eq!(text, line(1, Level::Warn, "t", "first\nsecond"));
}

#[test]
fn a_trailing_line_break_adds_no_line() {
    assert_eq!(
        line(1, Level::Info, "t", "message\n"),
        line(1, Level::Info, "t", "message")
    );
    assert_eq!(
        line(1, Level::Info, "t", "message\r\n"),
        line(1, Level::Info, "t", "message")
    );
}

// ---- The log file and its rotation ----

#[test]
fn the_first_run_creates_only_the_log() {
    let dir = ScratchDirectory::create();
    let (_file, warning) = open_log(&dir.0).expect("the log opens");

    assert!(warning.is_none());
    assert_eq!(dir.entries(), [LOG]);
    assert_eq!(dir.read(LOG), "");
}

#[test]
fn records_go_to_the_log() {
    let dir = ScratchDirectory::create();
    dir.run("first record\nsecond record\n");

    assert_eq!(dir.read(LOG), "first record\nsecond record\n");
}

#[test]
fn a_second_run_keeps_the_first_runs_log_as_the_old_log() {
    let dir = ScratchDirectory::create();
    dir.run("run 1\n");
    dir.run("run 2\n");

    assert_eq!(dir.entries(), [LOG, OLD_LOG]);
    assert_eq!(dir.read(OLD_LOG), "run 1\n");
    assert_eq!(dir.read(LOG), "run 2\n");
}

#[test]
fn only_the_last_two_runs_are_kept() {
    let dir = ScratchDirectory::create();
    for run in 1..=4 {
        dir.run(&format!("run {run}\n"));
    }

    assert_eq!(dir.entries(), [LOG, OLD_LOG]);
    assert_eq!(dir.read(OLD_LOG), "run 3\n");
    assert_eq!(dir.read(LOG), "run 4\n");
}

#[test]
fn an_old_log_without_a_current_log_is_left_alone() {
    let dir = ScratchDirectory::create();
    dir.write(OLD_LOG, "older run\n");
    let (_file, warning) = open_log(&dir.0).expect("the log opens");

    assert!(warning.is_none());
    assert_eq!(dir.entries(), [LOG, OLD_LOG]);
    assert_eq!(dir.read(OLD_LOG), "older run\n");
    assert_eq!(dir.read(LOG), "");
}

#[test]
fn a_failed_rotation_appends_to_the_log_with_a_warning() {
    let dir = ScratchDirectory::create();
    dir.write(LOG, "run 1\n");
    // A folder where the old log goes, with a file in it, so the rename fails.
    fs::create_dir(dir.path(OLD_LOG)).expect("the blocking folder is created");
    fs::write(dir.path(OLD_LOG).join("keep"), "x").expect("the folder is not empty");

    let (mut file, warning) = open_log(&dir.0).expect("the log still opens");
    let warning = warning.expect("a failed rotation gives a warning");
    assert!(!warning.to_string().is_empty());

    file.write_all(b"run 2\n").expect("the log can be written");
    assert_eq!(dir.read(LOG), "run 1\nrun 2\n");
    assert_eq!(dir.read(&format!("{OLD_LOG}/keep")), "x");
}

#[test]
fn a_missing_folder_is_an_error_and_creates_nothing() {
    let dir = ScratchDirectory::create();
    let missing = dir.path("missing");

    assert!(open_log(&missing).is_err());
    assert!(!missing.exists());
    assert!(dir.entries().is_empty());
}

// ---- Notices ----

#[test]
fn an_info_notice_is_logged_at_info() {
    assert_eq!(
        Notice::new_info(NoticeSource::Volume, String::from("Volume 55%")).level(),
        Level::Info
    );
}

#[test]
fn an_error_notice_is_logged_at_error() {
    assert_eq!(
        Notice::new_error(NoticeSource::AudioDevice, String::from("audio device lost")).level(),
        Level::Error
    );
}
