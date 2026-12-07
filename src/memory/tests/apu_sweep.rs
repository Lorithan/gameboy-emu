//! A2b (#117): the CH1 frequency sweep, observed through NR52 bit 0.
//!
//! Same timing convention as `apu_length`: DIV is written, the APU powered on
//! and `advance_mcycle` calls counted from there, so DIV-APU event `k` happens
//! on M-cycle `2048 * k`. After that power-on, event 1 is step 0, and the
//! sweep is clocked on steps 2 and 6: events 3, 7, 11 and so on. A channel
//! triggered right after power-on sees its `n`th sweep clock on event
//! `4n - 1`.
//!
//! Exact timing is pinned only where Gambatte's
//! `ch1_init_reset_sweep_counter_timing` ROMs pin it: with shift 0, an
//! overflow at a sweep clock turns CH1 off one M-cycle after the event. With
//! a non-zero shift, hardware takes longer to calculate, and no pinned ROM
//! measures it; those tests only require the channel to be on just before the
//! event and off within `SLACK` M-cycles of it.

use super::fixture;
use crate::memory::Bus;

const DIV: u16 = 0xFF04;
const NR10: u16 = 0xFF10;
const NR12: u16 = 0xFF12;
const NR13: u16 = 0xFF13;
const NR14: u16 = 0xFF14;
const NR52: u16 = 0xFF26;
const EVENT: u64 = 2048;
const SLACK: u64 = 8;

/// NR10 values: pace in bits 4-6, negate in bit 3, shift in bits 0-2.
const fn nr10(pace: u8, negate: bool, shift: u8) -> u8 {
    pace << 4 | (negate as u8) << 3 | shift
}

/// The M-cycle of the `n`th sweep clock (from 1) after an aligned power-on.
const fn sweep_clock(n: u64) -> u64 {
    (4 * n - 1) * EVENT
}

struct Ch1 {
    bus: Bus,
    /// M-cycles since the DIV write.
    cycles: u64,
}

impl Ch1 {
    /// DIV written with the APU off, then powered on `power_on` M-cycles later.
    fn powered_on_at(power_on: u64) -> Self {
        let (mut bus, _) = fixture();
        bus.write(NR52, 0x00);
        bus.write(DIV, 0x00);
        let mut ch1 = Ch1 { bus, cycles: 0 };
        ch1.run_to(power_on);
        ch1.bus.write(NR52, 0x80);
        ch1
    }

    /// Powered on in the M-cycle of the DIV write: no event skipped.
    fn aligned() -> Self {
        Self::powered_on_at(0)
    }

    fn run_to(&mut self, cycle: u64) {
        assert!(cycle >= self.cycles, "time runs forward");
        while self.cycles < cycle {
            self.bus.advance_mcycle();
            self.cycles += 1;
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.bus.write(addr, value);
    }

    fn is_on(&self) -> bool {
        self.bus.read(NR52) & 0x01 != 0
    }

    /// Writes the period without triggering.
    fn set_period(&mut self, period: u16) {
        self.write(NR13, period as u8);
        self.write(NR14, (period >> 8) as u8 & 0x07);
    }

    /// DAC on, NR10, the period, then the trigger (length disabled).
    fn trigger(&mut self, sweep: u8, period: u16) {
        self.write(NR12, 0xF0);
        self.write(NR10, sweep);
        self.write(NR13, period as u8);
        self.write(NR14, 0x80 | ((period >> 8) as u8 & 0x07));
    }

    /// On at the end of M-cycle `cycle - 1`, off at the end of `cycle`.
    fn expect_off_at(&mut self, cycle: u64, context: &str) {
        self.run_to(cycle - 1);
        assert!(
            self.is_on(),
            "CH1 on just before M-cycle {cycle}: {context}"
        );
        self.run_to(cycle);
        assert!(!self.is_on(), "CH1 off at M-cycle {cycle}: {context}");
    }

    /// On just before the event at `event`, off within `SLACK` M-cycles of it.
    fn expect_off_soon_after(&mut self, event: u64, context: &str) {
        self.run_to(event - 1);
        assert!(
            self.is_on(),
            "CH1 on before the event at {event}: {context}"
        );
        self.run_to(event + SLACK);
        assert!(
            !self.is_on(),
            "CH1 off within {SLACK} M-cycles of the event at {event}: {context}"
        );
    }

    fn expect_on_through(&mut self, cycle: u64, context: &str) {
        while self.cycles < cycle {
            self.bus.advance_mcycle();
            self.cycles += 1;
            assert!(self.is_on(), "CH1 on at M-cycle {}: {context}", self.cycles);
        }
    }
}

#[test]
fn an_overflow_at_a_sweep_clock_turns_ch1_off_one_m_cycle_after_the_event() {
    // Gambatte's ROMs: pace 2, add, shift 0, period 0x700. 0x700 + 0x700
    // overflows at the first calculation.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, false, 0), 0x700);
    assert!(ch1.is_on(), "shift 0: no calculation at the trigger");
    ch1.expect_off_at(sweep_clock(1) + 1, "first sweep clock, event 3");
}

#[test]
fn sweep_clocks_fall_on_events_3_and_7_of_every_8() {
    let mut ch1 = Ch1::aligned();
    for (after, clock) in [
        (3 * EVENT + 5, 7 * EVENT),
        (7 * EVENT + 5, 11 * EVENT),
        (11 * EVENT + 5, 15 * EVENT),
    ] {
        ch1.run_to(after);
        ch1.trigger(nr10(1, false, 0), 0x700);
        ch1.expect_off_at(clock + 1, &format!("triggered at {after}"));
    }
}

#[test]
fn the_pace_counts_sweep_clocks() {
    for pace in 1..=7 {
        let mut ch1 = Ch1::aligned();
        ch1.trigger(nr10(pace, false, 0), 0x700);
        ch1.expect_off_at(
            sweep_clock(u64::from(pace)) + 1,
            &format!("pace {pace}: the calculation on sweep clock {pace}"),
        );
    }
}

#[test]
fn pace_zero_never_sweeps() {
    // 0x700 would overflow at the first calculation; 0x100 with shift 2 passes
    // the trigger check (0x140) and would grow until it overflowed.
    for (sweep, period) in [(nr10(0, false, 0), 0x700), (nr10(0, false, 2), 0x100)] {
        let mut ch1 = Ch1::aligned();
        ch1.trigger(sweep, period);
        ch1.expect_on_through(
            sweep_clock(20) + SLACK,
            &format!("NR10 {sweep:02X}, period {period:03X}"),
        );
    }
}

#[test]
fn a_pace_written_mid_count_waits_for_the_reload() {
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(7, false, 0), 0x700);
    ch1.run_to(sweep_clock(1) + 5);
    ch1.write(NR10, nr10(1, false, 0));
    // The timer loaded 7 at the trigger keeps counting; pace 1 only applies
    // when it reloads after the calculation on sweep clock 7.
    ch1.expect_off_at(sweep_clock(7) + 1, "pace 7 then 1");
}

#[test]
fn a_trigger_with_pace_zero_waits_eight_sweep_clocks() {
    // Shift 1 enables the sweep at the trigger (0x500 + 0x280 = 0x780 passes).
    // Pace 0 loads the timer with 8, and the pace written afterwards waits for
    // the reload. The first calculation writes back 0x780, whose next
    // calculation (0xB40) overflows.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(0, false, 1), 0x500);
    ch1.write(NR10, nr10(1, false, 1));
    ch1.expect_off_soon_after(sweep_clock(8), "pace 0 at the trigger");
}

#[test]
fn a_reload_with_pace_zero_calculates_nothing_and_waits_eight_sweep_clocks() {
    // The write-back sequence below (0x100, shift 1) overflows at its fifth
    // calculation. Pace 0 at the reload on sweep clock 2 skips that
    // calculation and loads 8, so the second to fifth calculations fall on
    // sweep clocks 10-13.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, false, 1), 0x100);
    ch1.run_to(sweep_clock(1) + 5);
    ch1.write(NR10, nr10(0, false, 1));
    ch1.run_to(sweep_clock(2) + 5);
    ch1.write(NR10, nr10(1, false, 1));
    ch1.expect_off_soon_after(sweep_clock(13), "pace 0 at the second reload");
}

#[test]
fn each_calculation_writes_the_new_period_back_and_checks_the_next_one() {
    // Shift 1 from 0x100: 0x180, 0x240, 0x360, 0x510, 0x798 are written back
    // on sweep clocks 1-5, and the check after the fifth (0x798 + 0x3CC)
    // overflows.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, false, 1), 0x100);
    ch1.expect_off_soon_after(sweep_clock(5), "the check after write-back 5");
}

#[test]
fn shift_zero_checks_overflow_but_never_writes_back() {
    // 0x400 + 0x400 overflows at the first calculation.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, false, 0), 0x400);
    ch1.expect_off_at(sweep_clock(1) + 1, "period 0x400");

    // 0x3FF + 0x3FF = 0x7FE does not, and is never written back: written back,
    // the next calculation would overflow.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, false, 0), 0x3FF);
    ch1.expect_on_through(sweep_clock(6) + SLACK, "period 0x3FF");
}

#[test]
fn the_sweep_works_from_the_period_at_the_trigger() {
    // As above, off on sweep clock 5. A period written afterwards without a
    // trigger does not reach the sweep: from 0x7FF it would overflow at once.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, false, 1), 0x100);
    ch1.set_period(0x7FF);
    ch1.run_to(sweep_clock(2) + 5);
    ch1.set_period(0x7FF);
    ch1.expect_off_soon_after(sweep_clock(5), "the period from the trigger");
}

#[test]
fn a_trigger_with_a_nonzero_shift_checks_overflow_at_once() {
    for pace in [0, 3] {
        // 0x700 + 0x380 overflows.
        let mut ch1 = Ch1::aligned();
        ch1.trigger(nr10(pace, false, 1), 0x700);
        ch1.run_to(SLACK);
        assert!(!ch1.is_on(), "pace {pace}: off after the trigger's check");
    }

    // 0x555 + 0x2AA = 0x7FF exactly: not an overflow.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(0, false, 1), 0x555);
    ch1.expect_on_through(sweep_clock(2), "0x7FF is in range");

    // Shift 0 calculates nothing at the trigger.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(0, false, 0), 0x7FF);
    ch1.expect_on_through(sweep_clock(2), "shift 0, pace 0");

    // Negate cannot overflow: 0x7FF - 0x3FF.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(0, true, 1), 0x7FF);
    ch1.expect_on_through(sweep_clock(2), "negate");
}

#[test]
fn negate_never_overflows() {
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, true, 1), 0x7FF);
    ch1.expect_on_through(sweep_clock(12) + SLACK, "0x7FF shrinking by halves");
}

#[test]
fn clearing_negate_after_a_negate_calculation_turns_ch1_off_at_once() {
    // The trigger's own check (shift 1) is a negate calculation.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, true, 1), 0x400);
    ch1.write(NR10, nr10(1, true, 2));
    assert!(ch1.is_on(), "negate kept: still on");
    ch1.write(NR10, nr10(1, false, 2));
    assert!(
        !ch1.is_on(),
        "negate cleared after the trigger's calculation"
    );

    // With shift 0 the first negate calculation is on sweep clock 1
    // (0x200 - 0x200 = 0, not written back).
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, true, 0), 0x200);
    ch1.run_to(sweep_clock(1) + 5);
    assert!(ch1.is_on());
    ch1.write(NR10, nr10(1, false, 0));
    assert!(!ch1.is_on(), "negate cleared after sweep clock 1");
}

#[test]
fn clearing_negate_before_any_negate_calculation_keeps_ch1_on() {
    // Shift 0: no calculation at the trigger. Cleared before sweep clock 1,
    // the first calculation adds: 0x200 + 0x200 = 0x400, no overflow.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, true, 0), 0x200);
    ch1.run_to(100);
    ch1.write(NR10, nr10(1, false, 0));
    ch1.expect_on_through(sweep_clock(3) + SLACK, "negate cleared early");
}

#[test]
fn a_trigger_forgets_earlier_negate_calculations() {
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, true, 1), 0x400);
    // Retrigger with shift 0 (still negate): no calculation this time.
    ch1.run_to(100);
    ch1.trigger(nr10(0, true, 0), 0x400);
    ch1.write(NR10, nr10(0, false, 0));
    ch1.expect_on_through(sweep_clock(2), "negate cleared after a retrigger");
}

#[test]
fn power_on_with_a_skip_moves_the_sweep_clocks_one_event_later() {
    // As in A2: powered on 1,022 M-cycles after the DIV write, event 1 (2,048)
    // is step 0 and the first sweep clock is event 3. At 1,023 and 1,500 the
    // event at 2,048 is skipped, step 0 is event 2, and the sweep waits for
    // event 4. Starting at step 1 without a skip would put it on event 2.
    for (power_on, event) in [(1022, 3), (1023, 4), (1500, 4)] {
        let mut ch1 = Ch1::powered_on_at(power_on);
        ch1.trigger(nr10(1, false, 0), 0x700);
        ch1.expect_off_at(event * EVENT + 1, &format!("powered on at {power_on}"));
    }
}

#[test]
fn a_div_write_on_a_sweep_step_clocks_the_sweep() {
    // Bit 4 is set 1,024-2,047 M-cycles after an event. A DIV write then is
    // event 3, step 2. The overflow shows one M-cycle later, as for counting.
    let mut ch1 = Ch1::aligned();
    ch1.trigger(nr10(1, false, 0), 0x700);
    ch1.run_to(2 * EVENT + 1500);
    assert!(ch1.is_on());
    ch1.write(DIV, 0x00);
    ch1.bus.advance_mcycle();
    assert!(!ch1.is_on(), "the DIV write was sweep clock 1");
}

#[test]
fn a_sweep_clock_in_the_m_cycle_after_a_trigger_is_not_counted() {
    // A3b, from ch1_init_reset_sweep_counter_timing_4: a trigger written just
    // before the M-cycle of a sweep clock reloads the sweep timer, and that
    // clock does not count against it. One M-cycle earlier, it does.
    for (trigger_at, off_at) in [
        (sweep_clock(1) - 2, sweep_clock(1) + 1),
        (sweep_clock(1) - 1, sweep_clock(2) + 1),
    ] {
        let mut ch1 = Ch1::aligned();
        ch1.run_to(trigger_at);
        ch1.trigger(nr10(1, false, 0), 0x700);
        ch1.expect_off_at(off_at, &format!("triggered after M-cycle {trigger_at}"));
    }
}
