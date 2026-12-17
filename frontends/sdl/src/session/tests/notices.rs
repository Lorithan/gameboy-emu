//! #122 G1: the session collects its notices for the application to take
//! (docs/tasks/GUI.md, "G1 decisions", decision 6). Written ahead of
//! implementation.

use std::fs;

use super::super::Session;
use super::clock::{RAM_LEN, ScratchDirectory, clock_cartridge};
use crate::{NoticeKind, NoticeSource};

#[test]
fn a_save_that_cannot_be_read_is_handed_over_once_as_a_save_error() {
    let dir = ScratchDirectory::create();
    fs::write(dir.save(), vec![0x77; RAM_LEN + 1]).unwrap(); // the wrong size
    let mut session = Session::new(clock_cartridge(), &dir.rom(), None);

    let notices = session.take_notices();
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(
        (notices[0].source(), notices[0].kind()),
        (NoticeSource::Save, NoticeKind::Error)
    );
    assert!(!notices[0].message().is_empty());
    assert!(session.take_notices().is_empty(), "taken once");

    session.update(None).unwrap();
    assert!(session.take_notices().is_empty(), "nothing new to report");
}

#[test]
fn a_session_with_nothing_to_report_hands_over_nothing() {
    let dir = ScratchDirectory::create();
    let mut session = Session::new(clock_cartridge(), &dir.rom(), None);
    assert!(
        session.take_notices().is_empty(),
        "no save yet is not an error"
    );
    session.update(None).unwrap();
    assert!(session.take_notices().is_empty());
}
