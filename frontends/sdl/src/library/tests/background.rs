//! #138 G3b: the scan in the background (docs/tasks/GUI.md, "G3b test
//! contract"). Written ahead of implementation; wired in with
//! `mod background;` at the end of `library/tests.rs`.
//!
//! `spawn_scan(id, folder, sender, wake)` returns at once and runs `scan(folder)`
//! on a thread of its own. The thread sends one `ScanDone` with the scan's
//! id, the folder, the scan's result and the time it took, calls `wake`
//! (#139: the app's `wake` pushes an SDL event that ends the main loop's wait),
//! then ends, dropping the sender. It touches nothing else.

use std::{
    io,
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

use super::super::{ScanDone, spawn_scan};
use super::{ScratchDirectory, names};

/// Long enough for a slow machine; the scans here take milliseconds.
const WAIT: Duration = Duration::from_secs(30);

fn receive(receiver: &Receiver<ScanDone>) -> ScanDone {
    receiver
        .recv_timeout(WAIT)
        .expect("the scan sends its result")
}

#[test]
fn a_background_scan_sends_its_id_its_folder_and_the_scan() {
    let dir = ScratchDirectory::create();
    dir.game("Alpha.gb");
    dir.game(r"Sub\Beta.gbc");
    let (sender, receiver) = mpsc::channel();
    let started = Instant::now();
    spawn_scan(7, dir.0.clone(), sender, || ());
    let done = receive(&receiver);
    let waited = started.elapsed();

    assert_eq!(done.id, 7);
    assert_eq!(done.folder, dir.0);
    assert!(done.took <= waited, "{:?} > {waited:?}", done.took);
    let scan = done.result.expect("the folder scans");
    assert_eq!(names(&scan), ["Alpha", "Beta"]);
    assert_eq!(scan, dir.scan(), "the same as scanning here");
}

#[test]
fn a_background_scan_sends_once_then_the_channel_closes() {
    let dir = ScratchDirectory::create();
    dir.game("Alpha.gb");
    let (sender, receiver) = mpsc::channel();
    spawn_scan(1, dir.0.clone(), sender, || ());
    receive(&receiver);
    assert!(matches!(
        receiver.recv_timeout(WAIT),
        Err(RecvTimeoutError::Disconnected)
    ));
}

#[test]
fn a_background_scan_of_a_missing_folder_sends_the_error() {
    let dir = ScratchDirectory::create();
    let missing = dir.0.join("Gone");
    let (sender, receiver) = mpsc::channel();
    spawn_scan(3, missing.clone(), sender, || ());
    let done = receive(&receiver);

    assert_eq!(done.id, 3);
    assert_eq!(done.folder, missing);
    let error = done.result.expect_err("a missing folder is an error");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert!(matches!(
        receiver.recv_timeout(WAIT),
        Err(RecvTimeoutError::Disconnected)
    ));
}

#[test]
fn scans_started_together_each_send_their_own_result() {
    let first = ScratchDirectory::create();
    first.game("Alpha.gb");
    let second = ScratchDirectory::create();
    second.game("Beta.gb");
    second.game("Gamma.gb");
    let (sender, receiver) = mpsc::channel();
    spawn_scan(1, first.0.clone(), sender.clone(), || ());
    spawn_scan(2, second.0.clone(), sender, || ());

    let mut done = [receive(&receiver), receive(&receiver)];
    done.sort_by_key(|done| done.id);
    let [one, two] = done;
    assert_eq!((one.id, &one.folder), (1, &first.0));
    assert_eq!(names(&one.result.unwrap()), ["Alpha"]);
    assert_eq!((two.id, &two.folder), (2, &second.0));
    assert_eq!(names(&two.result.unwrap()), ["Beta", "Gamma"]);
    assert!(matches!(
        receiver.recv_timeout(WAIT),
        Err(RecvTimeoutError::Disconnected)
    ));
}
