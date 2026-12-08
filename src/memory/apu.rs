mod channels;
mod mixer;
mod registers;

use registers::{ApuAddress, ApuRegister, GlobalControlRegisters, WaveIndex};

use crate::{
    audio::StereoFrame,
    memory::apu::{
        channels::{NoiseChannel, PulseChannel, PulseWithSweepChannel, WaveChannel},
        mixer::{FrameBuffer, mix},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrameStep(u8); // 0..=7

impl FrameStep {
    fn clocks_length(self) -> bool {
        self.0.is_multiple_of(2)
    }
    fn clocks_sweep(self) -> bool {
        matches!(self.0, 2 | 6)
    }
    fn clocks_envelope(self) -> bool {
        self.0 == 7
    }
    fn next(self) -> Self {
        FrameStep((self.0 + 1) & 7)
    }
}

pub(super) struct DivApuPhase {
    pub(super) bit_next_cycle: bool,
    pub(super) event_next_cycle: bool,
}

pub(super) struct Apu {
    global_registers: GlobalControlRegisters,
    channel_1: PulseWithSweepChannel,
    channel_2: PulseChannel,
    channel_3: WaveChannel,
    channel_4: NoiseChannel,
    next_step: FrameStep,
    skip_next_event: bool,
    frame_buffer: FrameBuffer,
}

impl Apu {
    pub(super) fn dmg_post_boot() -> Self {
        Apu {
            global_registers: GlobalControlRegisters::dmg_post_boot(),
            channel_1: PulseWithSweepChannel::dmg_post_boot(),
            channel_2: PulseChannel::dmg_post_boot(),
            channel_3: WaveChannel::dmg_post_boot(),
            channel_4: NoiseChannel::dmg_post_boot(),
            next_step: FrameStep(1),
            skip_next_event: false,
            frame_buffer: FrameBuffer::new(),
        }
    }

    pub(super) fn read(&self, addr: u16) -> u8 {
        let Some(address) = ApuAddress::from_addr(addr) else {
            return 0xFF;
        };

        match address {
            ApuAddress::Register(apu_register) => {
                let byte = match apu_register {
                    ApuRegister::Nr10 => self.channel_1.read_nr10(),
                    ApuRegister::Nr11 => self.channel_1.read_nrx1(),
                    ApuRegister::Nr12 => self.channel_1.read_nrx2(),
                    ApuRegister::Nr13 => 0, // Write-only
                    ApuRegister::Nr14 => self.channel_1.read_nrx4(),
                    ApuRegister::Nr21 => self.channel_2.read_nrx1(),
                    ApuRegister::Nr22 => self.channel_2.read_nrx2(),
                    ApuRegister::Nr23 => 0, // Write only
                    ApuRegister::Nr24 => self.channel_2.read_nrx4(),
                    ApuRegister::Nr30 => self.channel_3.read_nrx0(),
                    ApuRegister::Nr31 => 0, // Write only
                    ApuRegister::Nr32 => self.channel_3.read_nrx2(),
                    ApuRegister::Nr33 => 0, // Write only
                    ApuRegister::Nr34 => self.channel_3.read_nrx4(),
                    ApuRegister::Nr41 => 0, // Write only
                    ApuRegister::Nr42 => self.channel_4.read_nrx2(),
                    ApuRegister::Nr43 => self.channel_4.read_nrx3(),
                    ApuRegister::Nr44 => self.channel_4.read_nrx4(),
                    ApuRegister::Nr50 => self.global_registers.read_nr50(),
                    ApuRegister::Nr51 => self.global_registers.read_nr51(),
                    ApuRegister::Nr52 => {
                        let ch1 = if self.channel_1.is_enabled() { 1 } else { 0 };
                        let ch2 = if self.channel_2.is_enabled() { 1 } else { 0 };
                        let ch3 = if self.channel_3.is_enabled() { 1 } else { 0 };
                        let ch4 = if self.channel_4.is_enabled() { 1 } else { 0 };
                        let power = if self.global_registers.power { 1 } else { 0 };

                        power << 7 | ch4 << 3 | ch3 << 2 | ch2 << 1 | ch1
                    }
                };

                byte | apu_register.unused_bits()
            }
            ApuAddress::WaveRam(wave_index) => self.channel_3.read_wave_ram(wave_index),
        }
    }

    pub(super) fn write(&mut self, addr: u16, value: u8, div_apu_phase: DivApuPhase) {
        let Some(address) = ApuAddress::from_addr(addr) else {
            return;
        };
        match address {
            ApuAddress::WaveRam(i) => self.channel_3.write_wave_ram(i, value),
            ApuAddress::Register(reg) => {
                if !self.global_registers.power {
                    match reg {
                        ApuRegister::Nr11 => self.channel_1.write_nrx1_powered_off(value),
                        ApuRegister::Nr21 => self.channel_2.write_nrx1_powered_off(value),
                        ApuRegister::Nr31 => self.channel_3.write_nrx1(value),
                        ApuRegister::Nr41 => self.channel_4.write_nrx1(value),
                        ApuRegister::Nr52 if value & 0x80 != 0 => {
                            self.power_on(div_apu_phase.bit_next_cycle)
                        }
                        _ => {}
                    }
                    return;
                }

                match reg {
                    ApuRegister::Nr10 => self.channel_1.write_nr10(value),
                    ApuRegister::Nr11 => self.channel_1.write_nrx1(value),
                    ApuRegister::Nr12 => self.channel_1.write_nrx2(value),
                    ApuRegister::Nr13 => self.channel_1.write_nrx3(value),
                    ApuRegister::Nr14 => self.channel_1.write_nrx4(
                        value,
                        self.next_event_clocks_length(),
                        self.next_event_clocks_envelope(div_apu_phase.event_next_cycle),
                    ),
                    ApuRegister::Nr21 => self.channel_2.write_nrx1(value),
                    ApuRegister::Nr22 => self.channel_2.write_nrx2(value),
                    ApuRegister::Nr23 => self.channel_2.write_nrx3(value),
                    ApuRegister::Nr24 => self.channel_2.write_nrx4(
                        value,
                        self.next_event_clocks_length(),
                        self.next_event_clocks_envelope(div_apu_phase.event_next_cycle),
                    ),
                    ApuRegister::Nr30 => self.channel_3.write_nrx0(value),
                    ApuRegister::Nr31 => self.channel_3.write_nrx1(value),
                    ApuRegister::Nr32 => self.channel_3.write_nrx2(value),
                    ApuRegister::Nr33 => self.channel_3.write_nrx3(value),
                    ApuRegister::Nr34 => self
                        .channel_3
                        .write_nrx4(value, self.next_event_clocks_length()),
                    ApuRegister::Nr41 => self.channel_4.write_nrx1(value),
                    ApuRegister::Nr42 => self.channel_4.write_nrx2(value),
                    ApuRegister::Nr43 => self.channel_4.write_nrx3(value),
                    ApuRegister::Nr44 => self.channel_4.write_nrx4(
                        value,
                        self.next_event_clocks_length(),
                        self.next_event_clocks_envelope(div_apu_phase.event_next_cycle),
                    ),
                    ApuRegister::Nr50 => self.global_registers.write_nr50(value),
                    ApuRegister::Nr51 => self.global_registers.write_nr51(value),
                    ApuRegister::Nr52 => {
                        if value & 0x80 == 0 {
                            self.power_off()
                        }
                    }
                }
            }
        }
    }

    pub(super) fn advance_mcycle(&mut self) {
        self.channel_1.advance_mcycle();
        self.channel_2.advance_mcycle();
        self.channel_3.advance_mcycle();
        self.channel_4.advance_mcycle();
        self.mix();
    }

    pub(super) fn div_apu_tick(&mut self) {
        if self.skip_next_event {
            self.skip_next_event = false;
            return;
        }

        if !self.global_registers.power {
            return;
        } // the sequencer is stopped while off
        let step = self.next_step;
        if step.clocks_length() {
            self.channel_1.tick_length();
            self.channel_2.tick_length();
            self.channel_3.tick_length();
            self.channel_4.tick_length();
        }
        if step.clocks_sweep() {
            self.channel_1.tick_sweep();
        }
        if step.clocks_envelope() {
            self.channel_1.tick_envelope();
            self.channel_2.tick_envelope();
            self.channel_4.tick_envelope();
        }
        self.next_step = step.next();
    }

    fn power_on(&mut self, div_apu_bit_next_cycle: bool) {
        self.global_registers.power = true;
        self.next_step = FrameStep(0);
        self.skip_next_event = div_apu_bit_next_cycle;
    }

    fn power_off(&mut self) {
        self.global_registers.power_off();
        self.channel_1.power_off();
        self.channel_2.power_off();
        self.channel_3.power_off();
        self.channel_4.power_off();
    }

    fn next_event_clocks_length(&self) -> bool {
        !self.skip_next_event && self.next_step.clocks_length()
    }

    fn mix(&mut self) {
        let outputs = [
            self.channel_1.output(),
            self.channel_2.output(),
            self.channel_3.output(),
            self.channel_4.output(),
        ];

        let frame = mix(
            outputs,
            self.global_registers.sound_panning,
            self.global_registers.master_volume,
        );
        self.frame_buffer.push(frame);
    }

    pub fn drain_frames(&mut self, out: &mut Vec<StereoFrame>) {
        self.frame_buffer.drain_into(out);
    }

    pub fn frames_available(&self) -> usize {
        self.frame_buffer.len()
    }

    pub fn frames_dropped(&self) -> u64 {
        self.frame_buffer.dropped()
    }

    fn next_event_clocks_envelope(&self, event_next_cycle: bool) -> bool {
        if event_next_cycle {
            self.next_step.next().clocks_envelope()
        } else {
            self.next_step.clocks_envelope()
        }
    }
}
