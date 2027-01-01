//! #131: a game that locks up the CPU stays on screen, with one notice
//! (docs/tasks/ACCURACY.md, "#131 decisions", decision 5). Written ahead of
//! implementation.

use gameboy_emu::memory::Cartridge;

use super::super::Session;
use super::clock::ScratchDirectory;
use crate::{NoticeKind, NoticeSource};

/// Runs `program` from 0100.
fn cartridge(program: &[u8]) -> Cartridge {
    let mut rom = vec![0; 0x8000];
    rom[0x100..0x100 + program.len()].copy_from_slice(program);
    rom[0x14D] = 0xE7;
    Cartridge::from_bytes(&rom).expect("valid synthetic cartridge")
}

/// One update that runs at least a frame: a new pacer's first frame is due
/// at once.
fn run_a_frame(session: &mut Session) {
    session.pause();
    session.unpause();
    let before = session.system.elapsed_ticks();
    session.update(None).expect("a crash is not an error");
    assert!(session.system.elapsed_ticks() >= before + 70_224);
}

#[test]
fn a_crash_is_reported_once_and_the_session_runs_on() {
    let dir = ScratchDirectory::create();
    let mut session = Session::new(cartridge(&[0x00, 0x00, 0xD3]), &dir.rom(), None);
    assert!(session.take_notices().is_empty());

    run_a_frame(&mut session);
    let notices = session.take_notices();
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(
        (notices[0].source(), notices[0].kind()),
        (NoticeSource::Game, NoticeKind::Error)
    );
    let message = notices[0].message();
    assert!(message.contains("D3"), "the opcode: {message}");
    assert!(message.contains("0102"), "its address: {message}");

    let frames = session.system.frames_completed();
    for _ in 0..3 {
        run_a_frame(&mut session);
        assert!(session.take_notices().is_empty(), "reported once");
    }
    assert!(session.system.frames_completed() >= frames + 3);
}

#[test]
fn halt_and_stop_are_not_reported_as_crashes() {
    for program in [&[0x76][..], &[0x10, 0x00][..]] {
        let dir = ScratchDirectory::create();
        let mut session = Session::new(cartridge(program), &dir.rom(), None);
        for _ in 0..3 {
            session.pause();
            session.unpause();
            session.update(None).unwrap();
        }
        assert!(session.take_notices().is_empty(), "{program:02X?}");
    }
}
