//! #122 G1: the notice queue (docs/tasks/GUI.md, "G1 decisions" and "G1 test
//! contract"). Written ahead of implementation.
//!
//! At most three notices are shown, oldest at the top. A notice from a source
//! already shown or waiting takes that one's place and restarts its timer.
//! When three are shown, a new notice removes the top-most Info; an Info that
//! finds none is dropped, and an Error waits instead of removing an Error.
//! Timers start at the first update that shows a notice: Info 1.5 s, Error 5 s.
//!
//! The queue never reads the clock, so every test drives it with its own
//! `Instant`s, and reads it only after an update.
//!
//! #124 G3 adds removing by source: a scan clears the last scan's Library
//! notice, shown or waiting, before it reports its own.

use std::time::{Duration, Instant};

use super::NoticeQueue;
use crate::{Notice, NoticeKind, NoticeSource};

use NoticeKind::{Error, Info};
use NoticeSource::{
    AudioDevice, Dialog, Fullscreen, Game, Gamepad, Library, Log, Save, Settings, Volume,
};

fn info(source: NoticeSource, message: &str) -> Notice {
    Notice::new_info(source, String::from(message))
}

fn error(source: NoticeSource, message: &str) -> Notice {
    Notice::new_error(source, String::from(message))
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// The shown notices' messages, top to bottom.
fn messages(queue: &NoticeQueue) -> Vec<&str> {
    queue
        .shown()
        .map(|notice| notice.message.as_str())
        .collect()
}

/// Three Errors shown from `t`, from sources no other test notice uses.
fn three_errors(t: Instant) -> NoticeQueue {
    let mut queue = NoticeQueue::default();
    queue.push(error(Game, "game"));
    queue.push(error(Save, "save"));
    queue.push(error(Log, "log"));
    queue.update(t);
    assert_eq!(messages(&queue), ["game", "save", "log"]);
    queue
}

// ---- Showing and order ----

#[test]
fn an_empty_queue_shows_nothing() {
    let mut queue = NoticeQueue::default();
    assert_eq!(queue.shown().count(), 0, "before any update");
    queue.update(Instant::now());
    assert_eq!(queue.shown().count(), 0);
}

#[test]
fn notices_are_shown_oldest_at_the_top() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Gamepad, "Gamepad connected"));
    queue.update(t);
    queue.push(error(Settings, "settings.toml: bad"));
    queue.push(info(Volume, "Volume 55%"));
    queue.update(t + ms(10));
    assert_eq!(
        messages(&queue),
        ["Gamepad connected", "settings.toml: bad", "Volume 55%"]
    );
    let shown: Vec<_> = queue.shown().map(|n| (n.source, n.kind)).collect();
    assert_eq!(
        shown,
        [(Gamepad, Info), (Settings, Error), (Volume, Info)],
        "each keeps its source and kind"
    );
}

// ---- Timing ----

#[test]
fn an_info_lasts_one_and_a_half_seconds() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Volume, "Volume 55%"));
    queue.update(t);
    queue.update(t + ms(1_499));
    assert_eq!(messages(&queue), ["Volume 55%"], "at 1.499 s");
    queue.update(t + ms(1_500));
    assert!(messages(&queue).is_empty(), "gone at 1.5 s");
}

#[test]
fn an_error_lasts_five_seconds() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(error(Save, "game.sav not written"));
    queue.update(t);
    queue.update(t + ms(4_999));
    assert_eq!(messages(&queue), ["game.sav not written"], "at 4.999 s");
    queue.update(t + ms(5_000));
    assert!(messages(&queue).is_empty(), "gone at 5 s");
}

#[test]
fn a_timer_starts_at_the_first_update_not_at_the_push() {
    // A startup notice is pushed long before the first frame is drawn.
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.update(t);
    queue.push(error(Log, "no log file"));
    queue.update(t + ms(30_000));
    queue.update(t + ms(34_999));
    assert_eq!(
        messages(&queue),
        ["no log file"],
        "4.999 s after first shown"
    );
    queue.update(t + ms(35_000));
    assert!(messages(&queue).is_empty(), "5 s after first shown");
}

#[test]
fn each_notice_keeps_its_own_timer_and_the_rest_keep_their_order() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Gamepad, "pad"));
    queue.update(t);
    queue.push(error(Settings, "settings"));
    queue.update(t + ms(500));
    queue.push(info(Volume, "volume"));
    queue.update(t + ms(1_000));

    queue.update(t + ms(1_500));
    assert_eq!(
        messages(&queue),
        ["settings", "volume"],
        "the pad's expired"
    );
    queue.update(t + ms(2_500));
    assert_eq!(messages(&queue), ["settings"], "the volume's expired");
    queue.update(t + ms(5_499));
    assert_eq!(messages(&queue), ["settings"]);
    queue.update(t + ms(5_500));
    assert!(messages(&queue).is_empty());
}

// ---- The limit of three ----

#[test]
fn a_fourth_info_removes_the_oldest_info() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Gamepad, "one"));
    queue.push(info(Volume, "two"));
    queue.push(info(AudioDevice, "three"));
    queue.push(info(Fullscreen, "four"));
    queue.update(t);
    assert_eq!(messages(&queue), ["two", "three", "four"]);
}

#[test]
fn a_full_queue_makes_room_by_removing_the_top_most_info() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(error(Game, "error one"));
    queue.push(info(Gamepad, "info one"));
    queue.push(error(Save, "error two"));
    queue.update(t);

    queue.push(info(Volume, "info two"));
    queue.update(t + ms(10));
    assert_eq!(
        messages(&queue),
        ["error one", "error two", "info two"],
        "an Info makes room for an Info"
    );

    queue.push(error(Settings, "error three"));
    queue.update(t + ms(20));
    assert_eq!(
        messages(&queue),
        ["error one", "error two", "error three"],
        "an Info makes room for an Error"
    );
}

#[test]
fn the_top_most_info_goes_even_if_it_was_replaced_more_recently() {
    // Places, not timers, decide which Info is the oldest.
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Volume, "Volume 50%"));
    queue.push(info(Gamepad, "Gamepad connected"));
    queue.push(error(Save, "save"));
    queue.update(t);
    queue.push(info(Volume, "Volume 55%"));
    queue.update(t + ms(100));
    queue.push(info(AudioDevice, "audio device restored"));
    queue.update(t + ms(200));
    assert_eq!(
        messages(&queue),
        ["Gamepad connected", "save", "audio device restored"]
    );
}

#[test]
fn an_info_never_removes_an_error_and_never_waits() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(info(Volume, "Volume 55%"));
    queue.update(t + ms(10));
    assert_eq!(messages(&queue), ["game", "save", "log"], "not shown");
    queue.update(t + ms(5_000));
    assert!(
        messages(&queue).is_empty(),
        "nothing waited: {:?}",
        messages(&queue)
    );
}

#[test]
fn an_error_never_removes_an_error_but_waits_for_a_place() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Settings, "settings"));
    queue.update(t + ms(10));
    assert_eq!(messages(&queue), ["game", "save", "log"], "waiting");
    queue.update(t + ms(4_999));
    assert_eq!(messages(&queue), ["game", "save", "log"], "still waiting");
    queue.update(t + ms(5_000));
    assert_eq!(messages(&queue), ["settings"], "shown once a place is free");
}

#[test]
fn a_waiting_error_takes_the_first_free_place_and_its_timer_starts_then() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(error(Game, "game"));
    queue.update(t);
    queue.push(error(Save, "save"));
    queue.update(t + ms(1_000));
    queue.push(error(Log, "log"));
    queue.update(t + ms(2_000));
    queue.push(error(Settings, "settings"));
    queue.update(t + ms(3_000));
    assert_eq!(messages(&queue), ["game", "save", "log"]);

    queue.update(t + ms(5_000));
    assert_eq!(
        messages(&queue),
        ["save", "log", "settings"],
        "into the bottom place"
    );
    queue.update(t + ms(9_999));
    assert_eq!(messages(&queue), ["settings"], "5 s from shown, not pushed");
    queue.update(t + ms(10_000));
    assert!(messages(&queue).is_empty());
}

#[test]
fn waiting_errors_are_shown_in_the_order_they_arrived() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Settings, "first"));
    queue.push(error(Gamepad, "second"));
    queue.push(error(Dialog, "third"));
    queue.push(error(AudioDevice, "fourth"));
    queue.update(t + ms(10));
    queue.update(t + ms(5_000));
    assert_eq!(messages(&queue), ["first", "second", "third"]);
    queue.update(t + ms(10_000));
    assert_eq!(messages(&queue), ["fourth"]);
}

#[test]
fn while_an_error_waits_a_new_info_is_dropped_and_a_new_error_queues_behind() {
    // An Info can be shown while an Error waits only by replacing a shown
    // Error from its own source.
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(error(Game, "game"));
    queue.push(error(AudioDevice, "audio device lost"));
    queue.push(error(Log, "log"));
    queue.update(t);
    queue.push(error(Settings, "settings"));
    queue.push(info(AudioDevice, "audio device restored"));
    queue.update(t + ms(10));
    assert_eq!(messages(&queue), ["game", "audio device restored", "log"]);

    queue.push(info(Volume, "Volume 55%"));
    queue.push(error(Save, "save"));
    queue.update(t + ms(20));
    assert_eq!(
        messages(&queue),
        ["game", "audio device restored", "log"],
        "the waiting Error comes first, even before a shown Info goes"
    );

    queue.update(t + ms(1_510));
    assert_eq!(
        messages(&queue),
        ["game", "log", "settings"],
        "the Info expired"
    );
    queue.update(t + ms(5_000));
    assert_eq!(
        messages(&queue),
        ["settings", "save"],
        "the Volume Info never waited"
    );
}

// ---- Replacing by source ----

#[test]
fn a_notice_from_a_shown_source_takes_its_place() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Volume, "Volume 50%"));
    queue.push(info(Gamepad, "Gamepad connected"));
    queue.push(error(Save, "save"));
    queue.update(t);
    queue.push(info(Volume, "Volume 55%"));
    queue.update(t + ms(10));
    assert_eq!(
        messages(&queue),
        ["Volume 55%", "Gamepad connected", "save"],
        "nothing removed, the place kept"
    );
}

#[test]
fn a_replacement_restarts_the_timer() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Volume, "Volume 50%"));
    queue.update(t);
    queue.push(info(Volume, "Volume 55%"));
    queue.update(t + ms(1_000));
    queue.update(t + ms(2_499));
    assert_eq!(
        messages(&queue),
        ["Volume 55%"],
        "1.499 s after the replacement"
    );
    queue.update(t + ms(2_500));
    assert!(messages(&queue).is_empty());
}

#[test]
fn holding_a_volume_key_shows_one_notice() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Gamepad, "Gamepad connected"));
    queue.update(t);
    for step in 0..30u64 {
        queue.push(info(Volume, &format!("Volume {}%", 100 - step * 5 / 2)));
        queue.update(t + ms(33 * step));
    }
    assert_eq!(messages(&queue), ["Gamepad connected", "Volume 28%"]);
}

#[test]
fn a_replacement_takes_the_new_kind_and_its_duration() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(error(AudioDevice, "audio device lost"));
    queue.update(t);
    queue.push(info(AudioDevice, "audio device restored"));
    queue.update(t + ms(1_000));
    let shown: Vec<_> = queue
        .shown()
        .map(|n| (n.message.as_str(), n.kind))
        .collect();
    assert_eq!(shown, [("audio device restored", Info)]);
    queue.update(t + ms(2_500));
    assert!(messages(&queue).is_empty(), "an Info's 1.5 s, not 5 s");

    queue.push(info(Volume, "Volume 55%"));
    queue.update(t + ms(3_000));
    queue.push(error(Volume, "could not save settings"));
    queue.update(t + ms(3_100));
    queue.update(t + ms(8_099));
    assert_eq!(
        messages(&queue),
        ["could not save settings"],
        "an Error's 5 s"
    );
    queue.update(t + ms(8_100));
    assert!(messages(&queue).is_empty());
}

#[test]
fn a_replacement_in_a_full_queue_removes_nothing() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Save, "save again"));
    queue.update(t + ms(10));
    assert_eq!(messages(&queue), ["game", "save again", "log"]);
    queue.update(t + ms(5_000));
    assert_eq!(messages(&queue), ["save again"], "only its timer restarted");
}

#[test]
fn an_error_from_a_waiting_source_takes_its_place_in_the_wait() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Settings, "settings one"));
    queue.push(error(Gamepad, "gamepad"));
    queue.push(error(Settings, "settings two"));
    queue.update(t + ms(10));
    queue.update(t + ms(5_000));
    assert_eq!(messages(&queue), ["settings two", "gamepad"]);
}

#[test]
fn an_info_from_a_waiting_source_drops_the_waiting_error() {
    // "Restored" makes a waiting "lost" stale; with no place free, the Info
    // is dropped as any new Info would be.
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(AudioDevice, "audio device lost"));
    queue.push(info(AudioDevice, "audio device restored"));
    queue.update(t + ms(10));
    assert_eq!(messages(&queue), ["game", "save", "log"]);
    queue.update(t + ms(5_000));
    assert!(messages(&queue).is_empty(), "{:?}", messages(&queue));
}

// ---- Removing by source (#124 G3) ----

#[test]
fn removing_a_source_takes_its_notice_away_and_keeps_the_rest_in_order() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Gamepad, "Gamepad connected"));
    queue.push(error(Library, "can't open the library folder"));
    queue.push(info(Volume, "Volume 55%"));
    queue.update(t);
    queue.remove(Library);
    queue.update(t + ms(10));
    assert_eq!(messages(&queue), ["Gamepad connected", "Volume 55%"]);
}

#[test]
fn removing_a_source_with_no_notice_changes_nothing() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.remove(Library);
    queue.update(t + ms(10));
    assert_eq!(messages(&queue), ["game", "save", "log"]);
    queue.update(t + ms(4_999));
    assert_eq!(
        messages(&queue),
        ["game", "save", "log"],
        "timers untouched"
    );
    queue.update(t + ms(5_000));
    assert!(messages(&queue).is_empty());
}

#[test]
fn a_waiting_error_takes_a_removed_place_and_its_timer_starts_then() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Settings, "settings"));
    queue.update(t + ms(10));
    queue.remove(Save);
    queue.update(t + ms(1_000));
    assert_eq!(messages(&queue), ["game", "log", "settings"]);
    queue.update(t + ms(5_000));
    assert_eq!(messages(&queue), ["settings"], "the others expired");
    queue.update(t + ms(5_999));
    assert_eq!(messages(&queue), ["settings"], "5 s from shown, not pushed");
    queue.update(t + ms(6_000));
    assert!(messages(&queue).is_empty());
}

#[test]
fn removing_a_source_takes_its_waiting_notice_away_too() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Library, "can't open the library folder"));
    queue.update(t + ms(10));
    queue.remove(Library);
    queue.update(t + ms(5_000));
    assert!(messages(&queue).is_empty(), "{:?}", messages(&queue));
}

#[test]
fn a_notice_pushed_after_a_removal_is_shown_with_a_fresh_timer() {
    // A rescan that still can't find the folder: remove, then the new Error.
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(error(Library, "can't open the library folder (first)"));
    queue.update(t);
    queue.remove(Library);
    queue.push(error(Library, "can't open the library folder (rescan)"));
    queue.update(t + ms(4_000));
    queue.update(t + ms(8_999));
    assert_eq!(messages(&queue), ["can't open the library folder (rescan)"]);
    queue.update(t + ms(9_000));
    assert!(messages(&queue).is_empty());
}

mod next_change;
