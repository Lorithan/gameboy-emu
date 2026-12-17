//! #99 G5: the session keeps a clock cartridge in step with wall time
//! (docs/tasks/MAPPERS.md, decision 2 and the "G5 test contract"). Written
//! ahead of implementation.
//!
//! These use the real host clock, so they check ranges rather than exact
//! values: a catch-up of a day must land within a few seconds of a day. The
//! sync itself is tested to 100 ns in `clock_sync`.

use std::{
    fs, io,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use gameboy_emu::memory::{Cartridge, ClockFooter, ClockRegisters, ClockState};

use super::super::Session;

pub(super) struct ScratchDirectory(PathBuf);

impl ScratchDirectory {
    pub(super) fn create() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "gameboy-emu-session-tests-{}-{}",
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

    pub(super) fn rom(&self) -> PathBuf {
        self.0.join("game.gb")
    }

    pub(super) fn save(&self) -> PathBuf {
        self.0.join("game.sav")
    }
}

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        // This directory was created exclusively by this test helper.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A 32 KiB cartridge of the given type and RAM code. The ROM is all zeros,
/// so the CPU runs NOPs and never touches the clock.
fn cartridge(cartridge_type: u8, ram_code: u8) -> Cartridge {
    let mut rom = vec![0; 0x8000];
    rom[0x0147] = cartridge_type;
    rom[0x0149] = ram_code;
    let sum: i32 = rom[0x0134..=0x014C]
        .iter()
        .map(|&byte| i32::from(byte))
        .sum();
    rom[0x014D] = (-sum - 25).rem_euclid(256) as u8;
    Cartridge::from_bytes(&rom).expect("valid synthetic cartridge")
}

/// MBC3+TIMER+RAM+BATTERY with 8 KiB of RAM.
pub(super) fn clock_cartridge() -> Cartridge {
    cartridge(0x10, 0x02)
}

pub(super) const RAM_LEN: usize = 0x2000;

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the host clock is after 1970")
        .as_secs()
}

fn regs([seconds, minutes, hours, days_low, days_high]: [u8; 5]) -> ClockRegisters {
    ClockRegisters {
        seconds,
        minutes,
        hours,
        days_low,
        days_high,
    }
}

/// Live 00:00:00 on day 0, latched something else, both running.
fn loaded() -> ClockState {
    ClockState {
        live: regs([0, 0, 0, 0, 0]),
        latched: regs([1, 2, 3, 4, 0]),
    }
}

fn write_save(dir: &ScratchDirectory, state: ClockState, timestamp: u64) {
    let footer = ClockFooter { state, timestamp }.to_bytes();
    fs::write(dir.save(), [vec![0x77; RAM_LEN], footer.to_vec()].concat()).unwrap();
}

fn clock(session: &Session) -> ClockState {
    session
        .system
        .cartridge()
        .clock()
        .expect("a clock cartridge")
}

/// The live clock as whole seconds since day 0 (in range, no carry).
fn live_seconds(state: ClockState) -> u64 {
    let live = state.live;
    assert_eq!(live.days_high & 0xC0, 0, "running, no carry: {live:?}");
    let days = u64::from(live.days_low) | (u64::from(live.days_high & 1) << 8);
    days * 86_400
        + u64::from(live.hours) * 3_600
        + u64::from(live.minutes) * 60
        + u64::from(live.seconds)
}

/// How far a day-old catch-up may land from exact: the footer time is whole
/// seconds, the session may take a moment, and a frame of emulation counts.
const SLACK: u64 = 5;

#[test]
fn the_first_update_catches_up_from_the_footer_time() {
    let dir = ScratchDirectory::create();
    let saved = unix_now() - 86_400;
    write_save(&dir, loaded(), saved);
    let mut session = Session::new(clock_cartridge(), &dir.rom(), None);
    session.update(None).unwrap();

    let state = clock(&session);
    let caught_up = live_seconds(state);
    assert!(
        (86_400 - 1..=86_400 + SLACK).contains(&caught_up),
        "a day behind: advanced {caught_up} s"
    );
    assert_eq!(state.latched, loaded().latched, "the latched copy stays");
    assert!(
        session.system.cartridge().ram().iter().all(|&b| b == 0x77),
        "RAM loaded"
    );
}

#[test]
fn a_paused_session_still_catches_up() {
    let dir = ScratchDirectory::create();
    write_save(&dir, loaded(), unix_now() - 3_600);
    let mut session = Session::new(clock_cartridge(), &dir.rom(), None);
    session.pause();
    session.update(None).unwrap();
    let caught_up = live_seconds(clock(&session));
    assert!(
        (3_600 - 1..=3_600 + SLACK).contains(&caught_up),
        "an hour behind: advanced {caught_up} s"
    );
}

#[test]
fn flush_catches_up_before_writing() {
    // Quitting while paused, without an update in between, saves the
    // current time and a clock that matches it.
    let dir = ScratchDirectory::create();
    write_save(&dir, loaded(), unix_now() - 86_400);
    let mut session = Session::new(clock_cartridge(), &dir.rom(), None);
    session.pause();
    let before = unix_now();
    session.flush().unwrap();
    let after = unix_now();

    let written = fs::read(dir.save()).unwrap();
    assert_eq!(written.len(), RAM_LEN + 48);
    let footer = ClockFooter::from_bytes(&written[RAM_LEN..]).unwrap();
    assert!(
        (before..=after).contains(&footer.timestamp),
        "stamped now: {} not in {before}..={after}",
        footer.timestamp
    );
    assert_eq!(footer.state, clock(&session), "the clock as it is now");
    let caught_up = live_seconds(footer.state);
    assert!(
        (86_400 - 1..=86_400 + SLACK).contains(&caught_up),
        "saved a day on: {caught_up} s"
    );
}

#[test]
fn a_footer_from_the_future_gives_no_catch_up_and_no_panic() {
    for timestamp in [unix_now() + 86_400, 1 << 40, u64::MAX] {
        let dir = ScratchDirectory::create();
        write_save(&dir, loaded(), timestamp);
        let mut session = Session::new(clock_cartridge(), &dir.rom(), None);
        session.update(None).unwrap();
        session.pause();
        session.update(None).unwrap();
        assert_eq!(clock(&session), loaded(), "timestamp {timestamp}");
        session.flush().unwrap();
    }
}

#[test]
fn without_a_footer_the_sync_starts_at_opening() {
    // RAM alone, no save at all, and a save of the wrong size (kept, and the
    // clock still runs from a fresh start).
    let fresh = ClockState {
        live: regs([0; 5]),
        latched: regs([0; 5]),
    };
    for contents in [
        Some(vec![0x77; RAM_LEN]),
        None,
        Some(vec![0x77; RAM_LEN + 1]),
    ] {
        let dir = ScratchDirectory::create();
        if let Some(contents) = &contents {
            fs::write(dir.save(), contents).unwrap();
        }
        let mut session = Session::new(clock_cartridge(), &dir.rom(), None);
        session.update(None).unwrap();
        session.pause();
        session.update(None).unwrap();
        assert_eq!(
            clock(&session),
            fresh,
            "{:?} bytes",
            contents.as_ref().map(Vec::len)
        );
    }
}
