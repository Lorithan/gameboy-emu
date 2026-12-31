//! #139: when the notices change next, so the loop can sleep until then
//! (docs/tasks/GUI.md, "#139 decisions" 1 and "#139 test contract"). Written
//! ahead of implementation; wired in with `mod next_change;` at the end of
//! `notices/tests.rs`.
//!
//! `NoticeQueue::next_change(now)`:
//! - a notice with a place but not yet shown (pushed, or replaced, since the
//!   last update) is due at once: `now`;
//! - a shown notice is due at its expiry, its shown time plus its duration;
//! - a notice waiting for a place adds nothing: it gets its place at another
//!   notice's expiry.
//!
//! `None` when the queue is empty.

use std::time::Instant;

use super::{error, info, messages, ms, three_errors};
use crate::{NoticeSource, notices::NoticeQueue};

use NoticeSource::{Dialog, Gamepad, Settings, Volume};

#[test]
fn an_empty_queue_has_no_next_change() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    assert_eq!(queue.next_change(t), None, "never updated");
    queue.update(t);
    assert_eq!(queue.next_change(t + ms(10)), None, "updated");
}

#[test]
fn a_notice_pushed_since_the_last_update_is_due_at_once() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Volume, "Volume 50%"));
    assert_eq!(queue.next_change(t), Some(t), "a new notice");

    queue.update(t);
    let later = t + ms(100);
    queue.push(info(Volume, "Volume 55%"));
    assert_eq!(queue.next_change(later), Some(later), "a replacement");

    queue.update(later);
    queue.push(error(Settings, "settings.toml: bad"));
    let after = later + ms(50);
    assert_eq!(queue.next_change(after), Some(after), "another beside it");
}

#[test]
fn a_shown_notice_changes_at_its_expiry() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(info(Gamepad, "Gamepad connected"));
    queue.update(t);
    assert_eq!(queue.next_change(t), Some(t + ms(1500)), "an info");
    assert_eq!(
        queue.next_change(t + ms(1000)),
        Some(t + ms(1500)),
        "asked later"
    );

    let mut queue = NoticeQueue::default();
    queue.push(error(Settings, "settings.toml: bad"));
    queue.update(t);
    assert_eq!(
        queue.next_change(t + ms(10)),
        Some(t + ms(5000)),
        "an error"
    );
}

#[test]
fn with_several_shown_the_earliest_expiry_wins() {
    let t = Instant::now();
    let mut queue = NoticeQueue::default();
    queue.push(error(Settings, "settings.toml: bad"));
    queue.update(t);
    queue.push(info(Gamepad, "Gamepad connected"));
    queue.update(t + ms(1000));
    // The error ends at 5 s, the info at 2.5 s.
    assert_eq!(queue.next_change(t + ms(1100)), Some(t + ms(2500)));

    queue.update(t + ms(2500));
    assert_eq!(messages(&queue), ["settings.toml: bad"]);
    assert_eq!(
        queue.next_change(t + ms(2500)),
        Some(t + ms(5000)),
        "then the error"
    );
}

#[test]
fn an_error_waiting_for_a_place_adds_nothing() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Dialog, "dialog"));
    let later = t + ms(100);
    assert_eq!(queue.next_change(later), Some(t + ms(5000)), "just pushed");
    queue.update(later);
    assert_eq!(messages(&queue), ["game", "save", "log"]);
    assert_eq!(queue.next_change(later), Some(t + ms(5000)), "updated");
}

#[test]
fn after_an_expiry_the_waiting_error_is_shown_and_its_expiry_is_next() {
    let t = Instant::now();
    let mut queue = three_errors(t);
    queue.push(error(Dialog, "dialog"));
    queue.update(t + ms(100));

    let expiry = t + ms(5000);
    queue.update(expiry);
    assert_eq!(messages(&queue), ["dialog"]);
    assert_eq!(queue.next_change(expiry), Some(expiry + ms(5000)));
}
