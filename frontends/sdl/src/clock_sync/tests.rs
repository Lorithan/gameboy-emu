//! #99 G5: the wall-clock sync (docs/tasks/MAPPERS.md, decision 2 and the
//! "G5 test contract"). Written ahead of implementation.
//!
//! The sync holds an anchor: a wall-clock time and an emulated tick count.
//! Drift is the wall time since the anchor minus the emulated time since it
//! (ticks / 2^22 s). Whenever the drift is one second or more, `catch_up`
//! returns the whole seconds and moves the anchor's wall time on by them, so
//! the fraction carries. Equivalently: the total returned so far is the
//! largest whole number of seconds by which wall time has ever led emulated
//! time. Time is simulated, so the tests never sleep. Wall times are whole
//! multiples of 100 ns, the finest step a Windows `SystemTime` holds.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::ClockSync;

const TICKS_PER_SECOND: u64 = 1 << 22;
/// The finest step a `SystemTime` holds on Windows.
const STEP: Duration = Duration::from_nanos(100);

fn s(n: u64) -> Duration {
    Duration::from_secs(n)
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn ns(n: u64) -> Duration {
    Duration::from_nanos(n)
}

/// 2025-01-01T00:00:00.1234567Z. Realistic, and too large for an f64 of
/// seconds to keep a 100 ns step.
fn anchor() -> SystemTime {
    UNIX_EPOCH + Duration::new(1_735_689_600, 123_456_700)
}

fn anchored() -> ClockSync {
    ClockSync::new(anchor(), 0)
}

#[test]
fn nothing_is_due_while_emulation_keeps_pace() {
    let mut sync = anchored();
    for k in 0..=10 {
        assert_eq!(
            sync.catch_up(anchor() + s(k), k * TICKS_PER_SECOND),
            0,
            "{k} s"
        );
    }

    // The anchor's tick count need not be zero.
    let start = 5_000_000;
    let mut sync = ClockSync::new(anchor(), start);
    assert_eq!(sync.catch_up(anchor(), start), 0);
    assert_eq!(
        sync.catch_up(anchor() + s(3), start + 3 * TICKS_PER_SECOND),
        0
    );
    assert_eq!(
        sync.catch_up(anchor() + s(4) - STEP, start + 3 * TICKS_PER_SECOND),
        0,
        "start ticks are not emulated time"
    );
    assert_eq!(
        sync.catch_up(anchor() + s(4), start + 3 * TICKS_PER_SECOND),
        1
    );
}

#[test]
fn a_second_is_due_when_wall_time_leads_by_a_whole_second() {
    let mut sync = anchored();
    assert_eq!(sync.catch_up(anchor(), 0), 0);
    assert_eq!(
        sync.catch_up(anchor() + s(1) - STEP, 0),
        0,
        "one step short"
    );
    assert_eq!(sync.catch_up(anchor() + s(1), 0), 1, "exactly one second");
    assert_eq!(sync.catch_up(anchor() + s(1), 0), 0, "already advanced");
    assert_eq!(sync.catch_up(anchor() + s(2) - STEP, 0), 0);
    assert_eq!(sync.catch_up(anchor() + s(2), 0), 1);
}

#[test]
fn emulated_time_counts_to_the_tick() {
    // One tick is 238.4185791015625 ns, three are 715.2557373046875 ns.
    for (ticks, short, enough) in [(1, 200, 300), (3, 700, 800)] {
        let mut sync = anchored();
        assert_eq!(
            sync.catch_up(anchor() + s(1) + ns(short), ticks),
            0,
            "{ticks} ticks, +{short} ns"
        );
        assert_eq!(
            sync.catch_up(anchor() + s(1) + ns(enough), ticks),
            1,
            "{ticks} ticks, +{enough} ns"
        );
    }

    // The same after ten seconds of emulation.
    let mut sync = anchored();
    let ticks = 10 * TICKS_PER_SECOND + 1;
    assert_eq!(sync.catch_up(anchor() + s(11) + ns(200), ticks), 0);
    assert_eq!(sync.catch_up(anchor() + s(11) + ns(300), ticks), 1);
}

#[test]
fn only_whole_seconds_are_returned_and_the_fraction_carries() {
    let mut sync = anchored();
    assert_eq!(sync.catch_up(anchor() + ms(1_750), 0), 1, "1.75 s");
    assert_eq!(sync.catch_up(anchor() + ms(2_500), 0), 1, "2.5 s: 1.5 due");
    assert_eq!(sync.catch_up(anchor() + ms(2_900), 0), 0, "2.9 s: 0.9 due");
    assert_eq!(sync.catch_up(anchor() + ms(3_000), 0), 1, "3 s in all");
    assert_eq!(sync.catch_up(anchor() + ms(3_000), 0), 0);
    assert_eq!(sync.catch_up(anchor() + ms(3_999), 0), 0);
}

#[test]
fn a_long_gap_is_returned_at_once() {
    let mut sync = anchored();
    let year = 365 * 86_400;
    assert_eq!(sync.catch_up(anchor() + s(year) + ms(500), 0), year);
    assert_eq!(sync.catch_up(anchor() + s(year) + ms(999), 0), 0);
    assert_eq!(sync.catch_up(anchor() + s(year + 1), 0), 1, "fraction kept");
}

#[test]
fn a_pause_is_caught_up_and_pacing_resumes() {
    let mut sync = anchored();
    // Ten seconds at pace.
    assert_eq!(sync.catch_up(anchor() + s(10), 10 * TICKS_PER_SECOND), 0);
    // An hour and a quarter second paused: emulated time stands still.
    let paused = 10 * TICKS_PER_SECOND;
    assert_eq!(sync.catch_up(anchor() + ms(3_610_250), paused), 3_600);
    // Ten more seconds at pace keep the 0.25 s.
    let resumed = 20 * TICKS_PER_SECOND;
    assert_eq!(sync.catch_up(anchor() + ms(3_620_250), resumed), 0);
    assert_eq!(sync.catch_up(anchor() + ms(3_620_999), resumed), 0);
    assert_eq!(sync.catch_up(anchor() + s(3_621), resumed), 1);
}

#[test]
fn a_stall_is_caught_up() {
    // The pacer dropped three of five seconds.
    let mut sync = anchored();
    assert_eq!(sync.catch_up(anchor() + s(5), 2 * TICKS_PER_SECOND), 3);
    assert_eq!(sync.catch_up(anchor() + s(6), 3 * TICKS_PER_SECOND), 0);
}

#[test]
fn emulation_slightly_ahead_gives_nothing_and_is_not_an_error() {
    // The pacer runs a whole frame as soon as it is due, so emulated time can
    // lead wall time by up to a frame (70,224 ticks).
    let mut sync = anchored();
    let frame = 70_224;
    assert_eq!(sync.catch_up(anchor(), frame), 0);
    assert_eq!(sync.catch_up(anchor() + s(1), TICKS_PER_SECOND + frame), 0);
    // Then a one-second stall: 1.016742... s of emulation in 2.017 s.
    assert_eq!(
        sync.catch_up(anchor() + s(2) + ms(17), TICKS_PER_SECOND + frame),
        1
    );
}

#[test]
fn a_host_clock_moved_backwards_gives_nothing_and_keeps_the_anchor() {
    let mut sync = anchored();
    assert_eq!(sync.catch_up(anchor() - s(60), 0), 0, "before the anchor");
    assert_eq!(sync.catch_up(anchor() - s(1), TICKS_PER_SECOND), 0);
    // The anchor did not move: two wall seconds against one emulated.
    assert_eq!(sync.catch_up(anchor() + s(2), TICKS_PER_SECOND), 1);

    // Back again after an advance: nothing until the lead returns.
    let mut sync = anchored();
    assert_eq!(sync.catch_up(anchor() + s(5), 0), 5);
    assert_eq!(sync.catch_up(anchor() + s(3), 0), 0);
    assert_eq!(sync.catch_up(anchor() + s(6) - STEP, 0), 0);
    assert_eq!(sync.catch_up(anchor() + s(6), 0), 1);
}

/// `open` anchors at the save's footer time or at the opening time, whichever
/// is earlier (agreed 2026-12-03). A footer from the future, or one too large
/// for a `SystemTime`, must not block the catch-ups that follow.
#[test]
fn opening_anchors_at_the_footer_time_or_now_whichever_is_earlier() {
    let now = anchor(); // 0.1234567 s into second UNIX
    const UNIX: u64 = 1_735_689_600;
    let second = |n: u64| UNIX_EPOCH + s(n);

    // A day-old save: the day is due at once, and the next second when the
    // wall clock reaches it.
    let mut sync = ClockSync::open(Some(UNIX - 86_400), now, 0);
    assert_eq!(sync.catch_up(now, 0), 86_400);
    assert_eq!(sync.catch_up(second(UNIX + 1) - STEP, 0), 0);
    assert_eq!(sync.catch_up(second(UNIX + 1), 0), 1);

    // Saved in this very second: anchored at its start.
    let mut sync = ClockSync::open(Some(UNIX), now, 0);
    assert_eq!(sync.catch_up(now, 0), 0);
    assert_eq!(sync.catch_up(second(UNIX + 1), 0), 1);

    // The opening tick count is not emulated time.
    let start = 3 * TICKS_PER_SECOND;
    let mut sync = ClockSync::open(Some(UNIX - 10), now, start);
    assert_eq!(sync.catch_up(now, start), 10);
    assert_eq!(sync.catch_up(now + s(1), start + TICKS_PER_SECOND), 0);

    // No footer, a footer from the future, or one too large for any
    // SystemTime: anchored at the opening.
    for footer in [None, Some(UNIX + 86_400), Some(1 << 40), Some(u64::MAX)] {
        let mut sync = ClockSync::open(footer, now, 0);
        assert_eq!(sync.catch_up(now, 0), 0, "{footer:?}");
        assert_eq!(sync.catch_up(now + s(5) - STEP, 0), 4, "{footer:?}");
        assert_eq!(sync.catch_up(now + s(5), 0), 1, "{footer:?}");
    }
}

#[test]
fn large_times_and_tick_counts_do_not_overflow() {
    // 2^36 s (about 2,178 years) of wall time is 2^58 ticks, and more than a
    // u64 of nanoseconds.
    let wall = 1u64 << 36;
    let ticks = wall * TICKS_PER_SECOND;
    let mut sync = anchored();
    assert_eq!(sync.catch_up(anchor() + s(wall), ticks - 1), 0, "one tick");
    assert_eq!(
        sync.catch_up(anchor() + s(wall), ticks - TICKS_PER_SECOND),
        1
    );
    assert_eq!(sync.catch_up(anchor() + s(wall), 0), wall - 1);

    // A tick count near the top of a u64.
    let start = u64::MAX - 10 * TICKS_PER_SECOND;
    let mut sync = ClockSync::new(anchor(), start);
    assert_eq!(sync.catch_up(anchor() + s(10), u64::MAX), 0);
    assert_eq!(sync.catch_up(anchor() + s(11), u64::MAX), 1);
}

/// xorshift64*, as in the core's tests.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn random_histories_match_the_largest_lead_model() {
    // Model: total returned = max over calls of floor(wall lead in seconds),
    // computed exactly in units of 1 / (10^9 * 2^22) s.
    const UNIT: i128 = 1_000_000_000 * (1 << 22);
    let mut random = Random(0x6A09_E667_F3BC_C908);
    for case in 0..200 {
        let start_ticks = random.below(1 << 40);
        let mut sync = ClockSync::new(anchor(), start_ticks);
        let mut wall_ns: i128 = 0; // relative to the anchor
        let mut ticks: u64 = 0; // relative to start_ticks
        let mut total: u64 = 0;
        let mut model: i128 = 0;
        for step in 0..200 {
            match random.below(10) {
                // At pace, give or take a frame.
                0..=5 => {
                    let d = random.below(500_000) * 100;
                    wall_ns += i128::from(d);
                    let lead = random.below(70_224);
                    ticks += d * TICKS_PER_SECOND / 1_000_000_000 + lead;
                    ticks -= random.below(lead + 1);
                }
                // Paused or stalled.
                6..=7 => wall_ns += i128::from(random.below(50_000_000) * 100),
                // A pause of up to a day.
                8 => wall_ns += i128::from(random.below(864_000_000_000) * 100),
                // The host clock moved back up to a minute.
                _ => wall_ns -= i128::from(random.below(600_000_000) * 100),
            }
            let now = if wall_ns >= 0 {
                anchor() + ns(wall_ns as u64)
            } else {
                anchor() - ns((-wall_ns) as u64)
            };
            total += sync.catch_up(now, start_ticks + ticks);

            let lead = wall_ns * (1 << 22) - i128::from(ticks) * 1_000_000_000;
            if lead >= 0 {
                model = model.max(lead / UNIT);
            }
            assert_eq!(
                i128::from(total),
                model,
                "case {case}, step {step}: wall {wall_ns} ns, {ticks} ticks"
            );
        }
    }
}
