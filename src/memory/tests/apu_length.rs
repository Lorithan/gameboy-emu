//! A2 (#104): DIV-APU events and the length timers, observed through NR52.
//!
//! Timing convention: a test writes DIV, which zeroes the timer counter, and
//! counts `advance_mcycle` calls from there. DIV bit 4 (counter bit 12) then
//! rises after 1,024 M-cycles and falls after 2,048, so DIV-APU event `k`
//! happens on the M-cycle `2048 * k` after the DIV write. Every write below
//! happens between M-cycles, like a CPU access after the M-cycle's advance.

use super::fixture;
use crate::memory::Bus;

const DIV: u16 = 0xFF04;
const NR52: u16 = 0xFF26;
const EVENT: u64 = 2048;

/// Per channel: NR52 bit, NRx1, DAC register, a DAC-on value, NRx4, maximum length.
const CHANNELS: [(u8, u16, u16, u8, u16, u16); 4] = [
    (0x01, 0xFF11, 0xFF12, 0xF0, 0xFF14, 64),
    (0x02, 0xFF16, 0xFF17, 0xF0, 0xFF19, 64),
    (0x04, 0xFF1B, 0xFF1A, 0x80, 0xFF1E, 256),
    (0x08, 0xFF20, 0xFF21, 0xF0, 0xFF23, 64),
];

const TRIGGER: u8 = 0x80;
const LENGTH_ENABLE: u8 = 0x40;

struct Clock {
    bus: Bus,
    /// M-cycles since the last DIV write.
    cycles: u64,
}

impl Clock {
    /// The APU powered on in the M-cycle of a DIV write: no event is skipped,
    /// and event 1 is the first one after power-on.
    fn aligned() -> Self {
        let (mut bus, _) = fixture();
        bus.write(NR52, 0x00);
        bus.write(DIV, 0x00);
        bus.write(NR52, 0x80);
        Clock { bus, cycles: 0 }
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

    fn reset_div(&mut self) {
        self.bus.write(DIV, 0x00);
        self.cycles = 0;
    }

    fn status(&self) -> u8 {
        self.bus.read(NR52)
    }

    fn is_on(&self, channel: usize) -> bool {
        self.status() & CHANNELS[channel].0 != 0
    }

    /// Turns the channel's DAC on and loads a length of `length` (1..=max).
    fn prepare(&mut self, channel: usize, length: u16) {
        let (_, nrx1, dac, dac_on, _, _) = CHANNELS[channel];
        self.write(dac, dac_on);
        self.write(nrx1, length_value(channel, length));
    }

    fn nrx4(&mut self, channel: usize, value: u8) {
        self.write(CHANNELS[channel].4, value);
    }

    /// The channel is on before `cycle` and off from it.
    fn expect_expiry_at(&mut self, channel: usize, cycle: u64, context: &str) {
        self.run_to(cycle - 1);
        assert!(
            self.is_on(channel),
            "CH{} on just before M-cycle {cycle}: {context}",
            channel + 1
        );
        self.run_to(cycle);
        assert!(
            !self.is_on(channel),
            "CH{} off at M-cycle {cycle}: {context}",
            channel + 1
        );
    }
}

/// The NRx1 value that loads `length`. CH1, CH2 and CH4 get their duty or
/// unused bits set too, to show that only the length bits count.
fn length_value(channel: usize, length: u16) -> u8 {
    let max = CHANNELS[channel].5;
    assert!((1..=max).contains(&length));
    if channel == 2 {
        (max - length) as u8
    } else {
        0xC0 | (max - length) as u8
    }
}

fn channels() -> impl Iterator<Item = usize> {
    0..CHANNELS.len()
}

#[test]
fn power_on_is_followed_by_length_steps_on_odd_events() {
    for channel in channels() {
        let mut clock = Clock::aligned();
        clock.prepare(channel, 3);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        assert_eq!(clock.status(), 0xF0 | CHANNELS[channel].0);
        // Events 1, 3 and 5 clock length; 2 and 4 do not.
        clock.expect_expiry_at(channel, 5 * EVENT, "length 3 from power-on");
        assert_eq!(clock.status(), 0xF0, "only that channel turned off");
    }
}

#[test]
fn every_length_expires_after_that_many_length_steps() {
    for channel in channels() {
        let max = CHANNELS[channel].5;
        for length in [1, 2, 37, max - 1, max] {
            let mut clock = Clock::aligned();
            clock.prepare(channel, length);
            clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
            let last = 2 * u64::from(length) - 1;
            clock.expect_expiry_at(channel, last * EVENT, &format!("length {length}"));
        }
    }
}

#[test]
fn a_disabled_length_never_expires_and_enabling_it_resumes_the_count() {
    for channel in channels() {
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER);
        clock.run_to(10 * EVENT);
        assert!(clock.is_on(channel), "CH{} disabled length", channel + 1);
        // After event 10 the next event clocks length, so enabling it is not
        // an extra clock.
        clock.nrx4(channel, LENGTH_ENABLE);
        assert!(clock.is_on(channel));
        clock.expect_expiry_at(channel, 11 * EVENT, "enabled after event 10");
    }
}

#[test]
fn an_nrx1_write_reloads_the_length_while_the_channel_plays() {
    for channel in channels() {
        let mut clock = Clock::aligned();
        clock.prepare(channel, 10);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(3 * EVENT);
        clock.write(CHANNELS[channel].1, length_value(channel, 1));
        clock.expect_expiry_at(channel, 5 * EVENT, "length 1 written after event 3");
    }
}

#[test]
fn a_trigger_reloads_a_zero_length_to_the_maximum() {
    for channel in channels() {
        let max = u64::from(CHANNELS[channel].5);
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(EVENT);
        assert!(!clock.is_on(channel), "expired at event 1");
        // After event 2 the next event clocks length: a full reload.
        clock.run_to(2 * EVENT);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        assert!(clock.is_on(channel));
        let last = 2 + 2 * max - 1;
        clock.expect_expiry_at(channel, last * EVENT, "reloaded after event 2");
    }
}

#[test]
fn a_trigger_keeps_a_nonzero_length() {
    for channel in channels() {
        let mut clock = Clock::aligned();
        clock.prepare(channel, 4);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(4 * EVENT);
        // Two clocks so far (events 1 and 3); retriggering keeps the other two.
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.expect_expiry_at(channel, 7 * EVENT, "retriggered with length 2 left");
    }
}

#[test]
fn enabling_length_before_an_event_that_does_not_clock_it_clocks_it_once() {
    for channel in channels() {
        // After event 1 the next event (2) does not clock length.
        let mut clock = Clock::aligned();
        clock.prepare(channel, 2);
        clock.nrx4(channel, TRIGGER);
        clock.run_to(EVENT);
        clock.nrx4(channel, LENGTH_ENABLE);
        assert!(clock.is_on(channel), "CH{} extra clock to 1", channel + 1);
        clock.expect_expiry_at(channel, 3 * EVENT, "extra clock after event 1");

        // After event 2 the next event (3) clocks length: no extra clock.
        let mut clock = Clock::aligned();
        clock.prepare(channel, 2);
        clock.nrx4(channel, TRIGGER);
        clock.run_to(2 * EVENT);
        clock.nrx4(channel, LENGTH_ENABLE);
        clock.expect_expiry_at(channel, 5 * EVENT, "no extra clock after event 2");
    }
}

#[test]
fn an_extra_clock_to_zero_turns_the_channel_off_at_once() {
    for channel in channels() {
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER);
        clock.run_to(EVENT);
        assert!(clock.is_on(channel));
        clock.nrx4(channel, LENGTH_ENABLE);
        assert_eq!(clock.status(), 0xF0, "CH{} off by the write", channel + 1);
    }
}

#[test]
fn only_turning_length_on_gives_an_extra_clock() {
    for channel in channels() {
        let mut clock = Clock::aligned();
        clock.prepare(channel, 2);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(EVENT);
        // Length 1 left. Writing the enable bit again, with or without the
        // other bits, is not a 0-to-1 change.
        for value in [LENGTH_ENABLE, LENGTH_ENABLE | 0x07, 0x7F] {
            clock.nrx4(channel, value);
            assert!(clock.is_on(channel), "CH{} NRx4 = {value:02X}", channel + 1);
        }
        clock.expect_expiry_at(channel, 3 * EVENT, "no extra clock");
    }
}

#[test]
fn a_trigger_that_enables_length_before_a_non_length_event_loads_one_less() {
    for channel in channels() {
        let max = u64::from(CHANNELS[channel].5);

        // Zero length: reloaded to the maximum, then clocked once.
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(EVENT);
        assert!(!clock.is_on(channel));
        clock.write(CHANNELS[channel].4, 0x00);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        let last = 1 + 2 * (max - 1);
        clock.expect_expiry_at(channel, last * EVENT, "maximum minus one");

        // Length 1, clocked to zero by the same write: reloaded and clocked.
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER);
        clock.run_to(EVENT);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        assert!(clock.is_on(channel), "CH{} stays on", channel + 1);
        clock.expect_expiry_at(channel, last * EVENT, "clocked to zero, reloaded");

        // Already enabled: the reload is still one less, since the enable bit
        // is set by this write and the next event will not clock length.
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(EVENT);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.expect_expiry_at(channel, last * EVENT, "already enabled");
    }
}

#[test]
fn length_counts_while_the_channel_is_off() {
    for channel in channels() {
        let (_, _, dac, dac_on, _, max) = CHANNELS[channel];
        let mut clock = Clock::aligned();
        clock.prepare(channel, 2);
        clock.write(dac, if channel == 2 { 0x00 } else { 0x07 });
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        assert!(!clock.is_on(channel), "DAC off");
        // Events 1 and 3 take the length to zero.
        clock.run_to(4 * EVENT);
        clock.write(dac, dac_on);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        // A zero length reloads to the maximum; a length of 2 would end at 7.
        clock.run_to(7 * EVENT);
        assert!(clock.is_on(channel), "CH{} reloaded", channel + 1);
        let last = 4 + 2 * u64::from(max) - 1;
        clock.expect_expiry_at(channel, last * EVENT, "reloaded from zero");
    }
}

#[test]
fn a_div_write_while_bit_4_is_set_is_an_event() {
    for channel in channels() {
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        // Bit 4 is clear for M-cycles 0-1,023: no event.
        clock.run_to(1023);
        clock.reset_div();
        assert!(clock.is_on(channel), "CH{} bit 4 clear", channel + 1);
        // Set from M-cycle 1,024: event 1.
        clock.run_to(1024);
        clock.reset_div();
        assert!(!clock.is_on(channel), "CH{} bit 4 set", channel + 1);
    }
}

#[test]
fn a_div_write_restarts_the_event_schedule() {
    let channel = 1;
    let mut clock = Clock::aligned();
    clock.prepare(channel, 2);
    clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
    clock.run_to(1500);
    clock.reset_div(); // Event 1: length 1 left.
    // Event 2 comes 2,048 M-cycles later and does not clock length; event 3 does.
    clock.expect_expiry_at(channel, 2 * EVENT, "events counted from the DIV write");
}

#[test]
fn stop_resets_div_and_is_an_event_while_bit_4_is_set() {
    for (at, expired) in [(1023, false), (1024, true), (2047, true)] {
        let mut clock = Clock::aligned();
        clock.prepare(1, 1);
        clock.nrx4(1, TRIGGER | LENGTH_ENABLE);
        clock.run_to(at);
        clock.bus.on_stop_entered();
        clock.cycles = 0;
        assert_eq!(clock.is_on(1), !expired, "STOP at M-cycle {at}");
        if !expired {
            clock.expect_expiry_at(1, EVENT, "first event after STOP");
        }
    }
}

#[test]
fn power_on_in_the_m_cycle_before_bit_4_rises_skips_the_first_event() {
    // Gambatte's ch2_late_reset_nr52 ROMs: power on 1,022 or 1,023 M-cycles
    // after a DIV write, then a length of 3 with the trigger.
    for (power_on, last) in [(1022, 5 * EVENT), (1023, 4 * EVENT), (1500, 4 * EVENT)] {
        for channel in channels() {
            let (mut bus, _) = fixture();
            bus.write(NR52, 0x00);
            bus.write(DIV, 0x00);
            let mut clock = Clock { bus, cycles: 0 };
            clock.run_to(power_on);
            clock.write(NR52, 0x80);
            clock.prepare(channel, 3);
            clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
            clock.expect_expiry_at(channel, last, &format!("powered on at {power_on}"));
        }
    }
}

#[test]
fn power_on_after_bit_4_falls_does_not_skip() {
    let channel = 1;
    let (mut bus, _) = fixture();
    bus.write(NR52, 0x00);
    bus.write(DIV, 0x00);
    let mut clock = Clock { bus, cycles: 0 };
    clock.run_to(2048 + 10);
    clock.write(NR52, 0x80);
    clock.prepare(channel, 1);
    clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
    clock.expect_expiry_at(channel, 2 * EVENT, "the first event after power-on");
}

#[test]
fn power_on_restarts_the_sequence() {
    let channel = 1;
    let mut clock = Clock::aligned();
    clock.run_to(EVENT); // The next event would not clock length.
    clock.write(NR52, 0x00);
    clock.write(NR52, 0x80);
    // Restarted: the next event clocks length, so enabling it is no extra clock.
    clock.prepare(channel, 1);
    clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
    assert!(clock.is_on(channel));
    clock.expect_expiry_at(channel, 2 * EVENT, "first event after power-on");
}

#[test]
fn events_do_nothing_while_off() {
    let channel = 1;
    let mut clock = Clock::aligned();
    clock.write(NR52, 0x00);
    clock.run_to(5 * EVENT + 10);
    assert_eq!(clock.status(), 0x70);
    clock.write(NR52, 0x80);
    assert_eq!(clock.status(), 0xF0);
    clock.prepare(channel, 1);
    clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
    clock.expect_expiry_at(channel, 6 * EVENT, "first event after power-on");
}

#[test]
fn length_written_while_off_is_kept_through_power_on() {
    for channel in channels() {
        let (_, nrx1, _, _, _, _) = CHANNELS[channel];
        let (mut bus, _) = fixture();
        bus.write(NR52, 0x00);
        bus.write(nrx1, length_value(channel, 2));
        bus.write(DIV, 0x00);
        bus.write(NR52, 0x80);
        let mut clock = Clock { bus, cycles: 0 };
        let (_, _, dac, dac_on, nrx4, _) = CHANNELS[channel];
        clock.write(dac, dac_on);
        clock.write(nrx4, TRIGGER | LENGTH_ENABLE);
        clock.expect_expiry_at(channel, 3 * EVENT, "length 2 written while off");
    }
}

#[test]
fn post_boot_events_start_at_step_one_on_the_post_boot_div_phase() {
    // The post-boot timer counter is ABC8: bit 12 next falls 1,294 M-cycles in.
    // A3c: Gambatte's four ch2_init_env_counter_timing ROMs, which do not
    // power-cycle the APU, put that first event on step 1 (A2 had assumed 0).
    // Step 1 does not clock length, so enabling length before it gives the
    // extra clock (2 to 1), and event 2 (step 2) ends the count. On step 0
    // there would be no extra clock, and the count would end on event 3.
    let (mut bus, _) = fixture();
    bus.write(0xFF17, 0xF0);
    bus.write(0xFF16, 0x3E);
    bus.write(0xFF19, TRIGGER);
    bus.write(0xFF19, LENGTH_ENABLE);
    let mut clock = Clock { bus, cycles: 0 };
    clock.expect_expiry_at(1, 1294 + EVENT, "event 2 after boot ends the count");
}

#[test]
fn a_trigger_with_length_disabled_reloads_the_full_maximum() {
    for channel in channels() {
        let max = u64::from(CHANNELS[channel].5);
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(EVENT);
        assert!(!clock.is_on(channel));
        // After event 1 the next event does not clock length, but length is
        // disabled: the zero count reloads to the full maximum.
        clock.nrx4(channel, TRIGGER);
        clock.run_to(2 * EVENT);
        // Enabling it now, before a length event, adds no extra clock.
        clock.nrx4(channel, LENGTH_ENABLE);
        let last = 2 + 2 * max - 1;
        clock.expect_expiry_at(channel, last * EVENT, "full reload while disabled");
    }
}

#[test]
fn a_trigger_with_the_dac_off_still_reloads_a_zero_length() {
    for channel in channels() {
        let (_, _, dac, dac_on, _, max) = CHANNELS[channel];
        let max = u64::from(max);
        let mut clock = Clock::aligned();
        clock.prepare(channel, 1);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        clock.run_to(2 * EVENT);
        assert!(!clock.is_on(channel), "expired at event 1");
        clock.write(dac, if channel == 2 { 0x00 } else { 0x07 });
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        assert!(!clock.is_on(channel), "DAC off");
        // Events 3, 5, 7 and 9 count the reloaded length down by four.
        clock.run_to(10 * EVENT);
        clock.write(dac, dac_on);
        clock.nrx4(channel, TRIGGER | LENGTH_ENABLE);
        let last = 10 + 2 * (max - 4) - 1;
        clock.expect_expiry_at(channel, last * EVENT, "reloaded with the DAC off");
    }
}

#[test]
fn powering_on_while_on_does_not_restart_the_sequence() {
    let channel = 1;
    let mut clock = Clock::aligned();
    clock.prepare(channel, 2);
    clock.nrx4(channel, TRIGGER);
    clock.run_to(EVENT); // The next event does not clock length.
    clock.write(NR52, 0xFF);
    // Still after event 1: enabling length is an extra clock.
    clock.nrx4(channel, LENGTH_ENABLE);
    clock.expect_expiry_at(channel, 3 * EVENT, "sequence kept");
}

#[test]
fn apu_writes_in_the_last_m_cycle_before_the_div_counter_wraps_are_accepted() {
    // 16,383 M-cycles after a DIV write the counter is 0xFFFC: the look one
    // M-cycle ahead must wrap to 0 rather than overflow. The power-on result
    // at this phase (2,047 mod 2,048) is not pinned; only the writes are.
    let mut clock = Clock::aligned();
    clock.run_to(16_383);
    clock.write(NR52, 0x00);
    clock.write(NR52, 0x80);
    clock.prepare(0, 8);
    assert_eq!(clock.status() & 0x80, 0x80, "the APU powered on");
}
