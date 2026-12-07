//! A3b (#118): the pulse channels' duty waveform, observed as native-rate
//! frames through the agreed `System` methods.
//!
//! Most tests power-cycle the APU first, which returns both duty steps to 0,
//! then set NR50 to 0 (each side times 1) and route only the channel under
//! test to both sides. A channel whose DAC is on and whose digital output is
//! `d` then reads (15 - 2d) / 480 on each side: a low duty step reads
//! +15/480, a high one at volume 15 reads -15/480.
//!
//! Time convention, as in `audio`: a register write followed by
//! `advance_mcycle` shows first in the frame that M-cycle produces, called
//! frame 1 here. That matches the CPU, whose write lands after the Bus has
//! advanced for that M-cycle.
//!
//! Pinned by Gambatte's DMG audio ROMs: a trigger of a channel that is off
//! takes its first duty step on frame (2048 - period) + 2; the output bit is
//! latched at each step, so a duty change waits for the next step; powering
//! the APU off resets the duty step; and CH1's phase after boot. From SameBoy
//! (one M-cycle shorter than the first case) and Pan Docs, not pinned by a
//! ROM: a retrigger of a running channel keeps the duty step and takes the
//! next step on frame (2048 - period) + 1.

use super::super::System;
use crate::memory::Cartridge;

const NR10: u16 = 0xFF10;
const NR50: u16 = 0xFF24;
const NR51: u16 = 0xFF25;
const NR52: u16 = 0xFF26;

/// The duty patterns, indexed by NRx1 bits 6-7 and the duty step.
const DUTIES: [[bool; 8]; 4] = {
    const O: bool = false;
    const I: bool = true;
    [
        [O, O, O, O, O, O, O, I],
        [I, O, O, O, O, O, O, I],
        [I, O, O, O, O, I, I, I],
        [O, I, I, I, I, I, I, O],
    ]
};

#[derive(Clone, Copy)]
struct Pulse {
    /// NRx1 to NRx4.
    regs: [u16; 4],
    /// The NR51 bits that send this channel to both sides.
    routes: u8,
}

const CH1: Pulse = Pulse {
    regs: [0xFF11, 0xFF12, 0xFF13, 0xFF14],
    routes: 0x11,
};
const CH2: Pulse = Pulse {
    regs: [0xFF16, 0xFF17, 0xFF18, 0xFF19],
    routes: 0x22,
};

type Frame = (f32, f32);

const LOW: Frame = (15.0 / 480.0, 15.0 / 480.0);

/// A high duty step at `volume`.
fn high(volume: u8) -> Frame {
    let v = (15 - 2 * i32::from(volume)) as f32 / 480.0;
    (v, v)
}

fn bit(on: bool) -> Frame {
    if on { high(15) } else { LOW }
}

/// Post-boot, with every frame produced so far drained.
fn post_boot() -> System {
    let mut rom = vec![0; 32768];
    rom[0x14D] = 0xE7;
    let mut s = System::new(Cartridge::from_bytes(&rom).unwrap());
    drain(&mut s);
    s
}

/// Post-boot, the APU power-cycled, NR50 = 0 and only `ch` routed.
fn powered(ch: Pulse) -> System {
    let mut s = post_boot();
    s.memory.write(NR52, 0x00);
    s.memory.write(NR52, 0x80);
    s.memory.write(NR50, 0x00);
    s.memory.write(NR51, ch.routes);
    s
}

fn advance(s: &mut System, mcycles: u32) {
    for _ in 0..mcycles {
        s.memory.advance_mcycle();
    }
}

fn drain(s: &mut System) -> Vec<Frame> {
    let mut out = Vec::new();
    s.drain_audio_frames(&mut out);
    out.iter().map(|f| (f.left, f.right)).collect()
}

/// The frames of the next `mcycles` M-cycles.
fn frames(s: &mut System, mcycles: u32) -> Vec<Frame> {
    drain(s);
    advance(s, mcycles);
    let out = drain(s);
    assert_eq!(out.len(), mcycles as usize, "one frame per M-cycle");
    out
}

fn set_duty(s: &mut System, ch: Pulse, duty: u8) {
    s.memory.write(ch.regs[0], duty << 6);
}

/// Duty, DAC on at `volume` (envelope pace 0), period, trigger (length off).
fn trigger(s: &mut System, ch: Pulse, duty: u8, volume: u8, period: u16) {
    set_duty(s, ch, duty);
    s.memory.write(ch.regs[1], volume << 4 | 0x08);
    s.memory.write(ch.regs[2], period as u8);
    s.memory.write(ch.regs[3], 0x80 | (period >> 8) as u8);
}

/// `count` steps of `duty` at volume 15, `length` frames each, from duty step
/// `from`.
fn steps(duty: u8, from: usize, count: usize, length: u32) -> Vec<Frame> {
    (0..count)
        .flat_map(|k| {
            let on = DUTIES[duty as usize][(from + k) % 8];
            std::iter::repeat_n(bit(on), length as usize)
        })
        .collect()
}

fn assert_frames(got: &[Frame], want: &[Frame], context: &str) {
    assert_eq!(got.len(), want.len(), "{context}: frame count");
    if let Some(i) = (0..got.len()).find(|&i| got[i] != want[i]) {
        panic!(
            "{context}: frame {} is {:?}, expected {:?}",
            i + 1,
            got[i],
            want[i]
        );
    }
}

#[test]
fn a_trigger_takes_the_first_duty_step_period_plus_two_m_cycles_later() {
    // Duty 3's step 1 is high and step 0 low, so the first step shows.
    for period in [0x7FF, 0x7F0, 0x700] {
        let mut s = powered(CH1);
        trigger(&mut s, CH1, 3, 15, period);
        let first = u32::from(2048 - period) + 2;
        let got = frames(&mut s, first);
        let mut want = vec![LOW; first as usize - 1];
        want.push(high(15));
        assert_frames(&got, &want, &format!("period {period:03X}"));
    }
}

#[test]
fn each_duty_plays_its_eight_step_pattern() {
    // Period 0x7F8: a step every 8 M-cycles. From power-off the steps run
    // 1, 2, ... 7, 0, 1.
    for duty in 0..4 {
        let mut s = powered(CH1);
        trigger(&mut s, CH1, duty, 15, 0x7F8);
        advance(&mut s, 9);
        let got = frames(&mut s, 9 * 8);
        assert_frames(&got, &steps(duty, 1, 9, 8), &format!("duty {duty}"));
    }
}

#[test]
fn ch2_plays_the_same_waveform() {
    for duty in 0..4 {
        let mut s = powered(CH2);
        trigger(&mut s, CH2, duty, 15, 0x7F8);
        advance(&mut s, 9);
        let got = frames(&mut s, 9 * 8);
        assert_frames(&got, &steps(duty, 1, 9, 8), &format!("duty {duty}"));
    }
}

#[test]
fn a_duty_change_waits_for_the_next_step() {
    // Duty 2 is high on step 5; duty 0 is low on steps 5 and 6.
    let mut s = powered(CH1);
    trigger(&mut s, CH1, 2, 15, 0x7F8);
    // Step 5 starts on frame 10 + 4 * 8 = 42; write 3 frames into it.
    advance(&mut s, 44);
    set_duty(&mut s, CH1, 0);
    let got = frames(&mut s, 5 + 8);
    let mut want = vec![high(15); 5];
    want.extend(steps(0, 6, 1, 8));
    assert_frames(&got, &want, "duty 2 to 0 during step 5");
}

#[test]
fn a_period_write_applies_from_the_next_step() {
    // Period 0x7F0 (16 per step), then 0x7F8 (8) written 5 frames into step 1:
    // step 1 still lasts 16 frames.
    let mut s = powered(CH1);
    trigger(&mut s, CH1, 3, 15, 0x7F0);
    advance(&mut s, 18 + 4);
    s.memory.write(CH1.regs[2], 0xF8);
    let got = frames(&mut s, 11 + 8 * 7);
    let mut want = vec![high(15); 11];
    want.extend(steps(3, 2, 7, 8));
    assert_frames(&got, &want, "period 7F0 to 7F8 during step 1");
}

#[test]
fn the_volume_at_the_trigger_scales_the_high_steps() {
    for volume in [15, 7, 1, 0] {
        let mut s = powered(CH1);
        trigger(&mut s, CH1, 3, volume, 0x7F8);
        advance(&mut s, 9);
        let got = frames(&mut s, 8 * 8);
        let want: Vec<Frame> = (1..=8)
            .flat_map(|step| {
                let on = DUTIES[3][step % 8];
                std::iter::repeat_n(if on { high(volume) } else { LOW }, 8)
            })
            .collect();
        assert_frames(&got, &want, &format!("volume {volume}"));
    }
}

#[test]
fn a_retrigger_keeps_the_duty_step_and_restarts_the_step_timer() {
    // Duty 3, period 0x7F8. Step 6 (high) starts on frame 10 + 5 * 8 = 50.
    // A retrigger 3 frames in keeps step 6 and its output, and takes the next
    // step, 7 (low), on frame (2048 - 0x7F8) + 1 = 9. Had the duty step reset,
    // step 1 would be high.
    let mut s = powered(CH1);
    trigger(&mut s, CH1, 3, 15, 0x7F8);
    advance(&mut s, 52);
    s.memory.write(CH1.regs[3], 0x87);
    let got = frames(&mut s, 8 + 8 * 3);
    let mut want = vec![high(15); 8];
    want.extend(steps(3, 7, 3, 8));
    assert_frames(&got, &want, "retrigger during step 6");
}

#[test]
fn retriggering_faster_than_the_period_holds_the_duty_step() {
    // Duty 3, period 0x7F0. Step 1 (high) starts on frame 18; retriggering
    // every 8 M-cycles, sooner than any step can come, keeps it.
    let mut s = powered(CH1);
    trigger(&mut s, CH1, 3, 15, 0x7F0);
    advance(&mut s, 18);
    for round in 0..40 {
        s.memory.write(CH1.regs[3], 0x87);
        let got = frames(&mut s, 8);
        assert_frames(&got, &[high(15); 8], &format!("round {round}"));
    }
}

#[test]
fn powering_the_apu_off_returns_the_duty_step_to_zero() {
    // Duty 3: run to step 6 (high), power-cycle, trigger again. The first
    // step is then step 1 (high); had step 6 survived it would be 7 (low).
    let mut s = powered(CH1);
    trigger(&mut s, CH1, 3, 15, 0x7F8);
    advance(&mut s, 52);
    assert_eq!(frames(&mut s, 1), [high(15)], "step 6 before power-off");
    s.memory.write(NR52, 0x00);
    s.memory.write(NR52, 0x80);
    s.memory.write(NR50, 0x00);
    s.memory.write(NR51, CH1.routes);
    trigger(&mut s, CH1, 3, 15, 0x7F8);
    let got = frames(&mut s, 9 + 8 * 2);
    let mut want = vec![LOW; 9];
    want.extend(steps(3, 1, 2, 8));
    assert_frames(&got, &want, "after power-off");
}

#[test]
fn a_channel_that_is_off_outputs_zero_while_its_dac_is_on() {
    // Shift 1 at period 0x7FF overflows at the trigger, so CH1 stays off. Its
    // DAC is on, so it reads a steady digital 0, not a duty wave.
    let mut s = powered(CH1);
    s.memory.write(NR10, 0x01);
    trigger(&mut s, CH1, 3, 15, 0x7FF);
    assert_eq!(s.memory.read(NR52) & 0x01, 0, "CH1 off");
    let got = frames(&mut s, 64);
    assert_frames(&got, &[LOW; 64], "CH1 off, DAC on");
}

#[test]
fn after_boot_ch1_is_part_way_through_a_slow_duty_wave() {
    // After boot, CH1 is still running from the boot sound: period 0x7C1
    // (63 M-cycles a step), duty 2, on duty step 2, with its next step 7
    // M-cycles away. Its steps fall on M-cycles 7 (3), 70 (4), 133 (5),
    // ..., 385 (1). Gambatte's ch1_init_pos ROMs read the latched bit by
    // retriggering at period 0x0C1, too slow to step again; this does too.
    for (mcycles, on) in [(132, false), (133, true), (384, true), (385, false)] {
        let mut s = post_boot();
        advance(&mut s, mcycles);
        s.memory.write(NR50, 0x00);
        s.memory.write(NR51, CH1.routes);
        s.memory.write(CH1.regs[1], 0xF0);
        s.memory.write(CH1.regs[3], 0x80);
        let got = frames(&mut s, 64);
        assert_frames(
            &got,
            &[bit(on); 64],
            &format!("retriggered after {mcycles} M-cycles"),
        );
    }
}
