//! A3a (#105): mixing and the native-rate frame buffer.
//!
//! These tests use channels that are not playing, whose digital output is 0
//! (A3b-A3e add the waveforms; CH1 still plays after boot, so tests that run
//! long power-cycle the APU first). A channel whose DAC is on contributes +15
//! (decision 2: an enabled DAC gives 15 - 2d) and one whose DAC is off
//! contributes 0. Each side sums
//! the channels NR51 sends to it, times NR50's volume + 1, divided by 480.
//!
//! Registers are written through the Bus, and time advances one M-cycle per
//! `advance_mcycle`, as the CPU's own M-cycles would. Frames are read only
//! through the agreed `System` methods.

use super::super::{MachineStep, System};
use crate::memory::Cartridge;

const NR12: u16 = 0xFF12;
const NR22: u16 = 0xFF17;
const NR30: u16 = 0xFF1A;
const NR42: u16 = 0xFF21;
const NR50: u16 = 0xFF24;
const NR51: u16 = 0xFF25;
const NR52: u16 = 0xFF26;

/// Frames kept when nobody drains: four video frames.
const CAPACITY: usize = 4 * 17_556;

/// Per channel: the DAC register and a value that turns the DAC on. Writing 0
/// turns it off.
const DACS: [(u16, u8); 4] = [(NR12, 0xF0), (NR22, 0x08), (NR30, 0x80), (NR42, 0x10)];

fn machine(bytes: &[u8]) -> System {
    let mut rom = vec![0; 32768];
    rom[0x14D] = 0xE7;
    rom[0x100..0x100 + bytes.len()].copy_from_slice(bytes);
    System::new(Cartridge::from_bytes(&rom).unwrap())
}

/// Post-boot, with every frame produced so far drained.
fn system() -> System {
    let mut s = machine(&[]);
    drain(&mut s);
    s
}

fn advance(s: &mut System, mcycles: usize) {
    for _ in 0..mcycles {
        s.memory.advance_mcycle();
    }
}

fn drain(s: &mut System) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    s.drain_audio_frames(&mut out);
    out.iter().map(|f| (f.left, f.right)).collect()
}

/// The frame the next M-cycle produces.
fn next_frame(s: &mut System) -> (f32, f32) {
    drain(s);
    advance(s, 1);
    let frames = drain(s);
    assert_eq!(frames.len(), 1, "one frame per M-cycle");
    frames[0]
}

fn level(sum: u32) -> f32 {
    sum as f32 / 480.0
}

/// Every DAC set as `on` says, nothing else changed.
fn set_dacs(s: &mut System, on: [bool; 4]) {
    for (&(reg, value), on) in DACS.iter().zip(on) {
        s.memory.write(reg, if on { value } else { 0 });
    }
}

/// The expected side: 15 for each DAC that is on and routed, times volume + 1.
fn side(dacs: [bool; 4], routes: u8, volume: u8) -> f32 {
    let routed = (0..4)
        .filter(|&ch| dacs[ch] && routes & (1 << ch) != 0)
        .count() as u32;
    level(15 * routed * (u32::from(volume) + 1))
}

#[test]
fn every_m_cycle_produces_one_frame() {
    let mut s = system();
    assert_eq!(s.audio_frames_available(), 0, "drained");
    advance(&mut s, 1000);
    assert_eq!(s.audio_frames_available(), 1000);
    assert_eq!(drain(&mut s).len(), 1000);
    assert_eq!(s.audio_frames_available(), 0);
    assert!(drain(&mut s).is_empty(), "nothing twice");
    assert_eq!(s.audio_frames_dropped(), 0);
}

#[test]
fn cpu_m_cycles_produce_frames_and_stop_produces_none() {
    // NOP, then STOP with only the timer interrupt enabled and none pending.
    let mut s = machine(&[0, 0x10, 0, 0, 0]);
    s.memory.write(0xFF0F, 0);
    s.memory.write(0xFFFF, 4);
    drain(&mut s);
    s.step_machine_cycle().unwrap();
    s.step_machine_cycle().unwrap();
    assert_eq!(s.audio_frames_available(), 2, "NOP and STOP's M-cycles");
    for _ in 0..100 {
        assert!(matches!(
            s.step_machine_cycle().unwrap(),
            MachineStep::Stopped
        ));
    }
    assert_eq!(s.audio_frames_available(), 2, "no frames while stopped");
}

#[test]
fn drain_appends_to_what_the_caller_holds() {
    let mut s = system();
    advance(&mut s, 3);
    let mut out = Vec::new();
    s.drain_audio_frames(&mut out);
    advance(&mut s, 2);
    s.drain_audio_frames(&mut out);
    assert_eq!(out.len(), 5);
}

#[test]
fn the_post_boot_mix_is_ch1_s_dac_on_both_sides_at_volume_8() {
    // Post-boot (decision 9): NR12 F3 (DAC on), NR22 00, NR30 7F and NR42 00
    // (off), NR51 F3, NR50 77. CH1 alone: 15 x 8 = 120 per side.
    let mut s = machine(&[]);
    advance(&mut s, 10);
    let frames = drain(&mut s);
    assert!(frames.iter().all(|&f| f == (level(120), level(120))));
}

#[test]
fn each_dac_on_contributes_fifteen_and_off_contributes_nothing() {
    for ch in 0..4 {
        let mut s = system();
        s.memory.write(NR50, 0x00);
        s.memory.write(NR51, 0xFF);
        let mut dacs = [false; 4];
        set_dacs(&mut s, dacs);
        assert_eq!(next_frame(&mut s), (0.0, 0.0), "all DACs off");
        dacs[ch] = true;
        set_dacs(&mut s, dacs);
        assert_eq!(
            next_frame(&mut s),
            (level(15), level(15)),
            "CH{} DAC on alone, volume 1",
            ch + 1
        );
    }
}

#[test]
fn a_dac_counts_whether_or_not_its_channel_is_on() {
    // CH2's DAC on, the channel never triggered: still +15 (decision 2).
    let mut s = system();
    s.memory.write(NR50, 0x77);
    s.memory.write(NR51, 0x22);
    set_dacs(&mut s, [false, true, false, false]);
    assert_eq!(s.memory.read(NR52) & 0x02, 0, "CH2 is off");
    assert_eq!(next_frame(&mut s), (level(120), level(120)));
}

#[test]
fn nr51_routes_each_channel_to_each_side() {
    let all = [true; 4];
    for routes in 0..=255u8 {
        let mut s = system();
        set_dacs(&mut s, all);
        s.memory.write(NR50, 0x77);
        s.memory.write(NR51, routes);
        let want = (side(all, routes >> 4, 7), side(all, routes & 0x0F, 7));
        assert_eq!(next_frame(&mut s), want, "NR51 {routes:02X}");
    }
}

#[test]
fn routing_and_dacs_combine() {
    for dac_bits in 0..16u8 {
        let dacs = [0, 1, 2, 3].map(|ch| dac_bits & (1 << ch) != 0);
        for routes in [0x00, 0xF0, 0x0F, 0x5A, 0xA5, 0xFF] {
            let mut s = system();
            set_dacs(&mut s, dacs);
            s.memory.write(NR50, 0x77);
            s.memory.write(NR51, routes);
            let want = (side(dacs, routes >> 4, 7), side(dacs, routes & 0x0F, 7));
            assert_eq!(
                next_frame(&mut s),
                want,
                "DACs {dac_bits:04b}, NR51 {routes:02X}"
            );
        }
    }
}

#[test]
fn nr50_scales_each_side_by_its_volume_plus_one_and_vin_is_ignored() {
    let all = [true; 4];
    for nr50 in 0..=255u8 {
        let mut s = system();
        set_dacs(&mut s, all);
        s.memory.write(NR51, 0xFF);
        s.memory.write(NR50, nr50);
        let want = (side(all, 0x0F, (nr50 >> 4) & 7), side(all, 0x0F, nr50 & 7));
        assert_eq!(next_frame(&mut s), want, "NR50 {nr50:02X}");
    }
}

#[test]
fn full_scale_is_exactly_one() {
    let mut s = system();
    set_dacs(&mut s, [true; 4]);
    s.memory.write(NR51, 0xFF);
    s.memory.write(NR50, 0x77);
    assert_eq!(next_frame(&mut s), (1.0, 1.0), "4 x 15 x 8 = 480");
}

#[test]
fn a_write_shows_in_the_frame_of_the_next_m_cycle() {
    let mut s = system();
    set_dacs(&mut s, [true, false, false, false]);
    s.memory.write(NR51, 0x11);
    s.memory.write(NR50, 0x00);
    advance(&mut s, 5);
    s.memory.write(NR50, 0x77);
    advance(&mut s, 5);
    let frames = drain(&mut s);
    assert_eq!(frames.len(), 10);
    assert!(frames[..5].iter().all(|&f| f == (level(15), level(15))));
    assert!(frames[5..].iter().all(|&f| f == (level(120), level(120))));
}

#[test]
fn powered_off_the_apu_outputs_silence_and_keeps_producing_frames() {
    let mut s = system();
    set_dacs(&mut s, [true; 4]);
    s.memory.write(NR52, 0x00);
    advance(&mut s, 100);
    let frames = drain(&mut s);
    assert_eq!(frames.len(), 100);
    assert!(frames.iter().all(|&f| f == (0.0, 0.0)));

    // Power-on leaves every DAC off: still silence until a DAC is turned on.
    s.memory.write(NR52, 0x80);
    assert_eq!(next_frame(&mut s), (0.0, 0.0));
    s.memory.write(NR51, 0x10);
    s.memory.write(NR50, 0x70);
    set_dacs(&mut s, [true, false, false, false]);
    assert_eq!(next_frame(&mut s), (level(120), 0.0));
}

#[test]
fn an_undrained_buffer_keeps_the_newest_frames_and_counts_the_rest() {
    let mut s = system();
    // A3b: after boot CH1 is still playing a duty wave. Power-cycling stops
    // it, so its DAC alone gives the steady digital 0 this test counts on.
    s.memory.write(NR52, 0x00);
    s.memory.write(NR52, 0x80);
    set_dacs(&mut s, [true, false, false, false]);
    s.memory.write(NR51, 0x11);
    s.memory.write(NR50, 0x00);
    let extra = 1000;
    advance(&mut s, CAPACITY + extra - 10);
    s.memory.write(NR50, 0x77);
    advance(&mut s, 10);
    assert_eq!(s.audio_frames_available(), CAPACITY);
    assert_eq!(s.audio_frames_dropped(), extra as u64);
    let frames = drain(&mut s);
    assert_eq!(frames.len(), CAPACITY);
    // The newest ten frames come last, after the change.
    assert!(
        frames[..CAPACITY - 10]
            .iter()
            .all(|&f| f == (level(15), level(15)))
    );
    assert!(
        frames[CAPACITY - 10..]
            .iter()
            .all(|&f| f == (level(120), level(120)))
    );
}

#[test]
fn the_dropped_count_accumulates_across_drains() {
    let mut s = system();
    advance(&mut s, CAPACITY + 7);
    assert_eq!(s.audio_frames_dropped(), 7);
    drain(&mut s);
    assert_eq!(s.audio_frames_dropped(), 7, "draining does not reset it");
    advance(&mut s, CAPACITY + 5);
    assert_eq!(s.audio_frames_dropped(), 12);
    advance(&mut s, 10);
    assert_eq!(s.audio_frames_dropped(), 22);
    assert_eq!(s.audio_frames_available(), CAPACITY);
}

#[test]
fn frames_from_a_fresh_system_start_at_boot() {
    let mut s = machine(&[]);
    assert_eq!(s.audio_frames_available(), 0, "no M-cycle has run");
    assert_eq!(s.audio_frames_dropped(), 0);
    advance(&mut s, 1);
    assert_eq!(s.audio_frames_available(), 1);
}
