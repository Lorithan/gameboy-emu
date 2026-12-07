#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
enum ApuRegister {
    Nr10, Nr11, Nr12, Nr13, Nr14,
          Nr21, Nr22, Nr23, Nr24,
    Nr30, Nr31, Nr32, Nr33, Nr34,
          Nr41, Nr42, Nr43, Nr44,
    Nr50, Nr51, Nr52,
}

impl ApuRegister {
    fn from_addr(addr: u16) -> Option<Self> {
        match addr {
            0xFF10 => Some(ApuRegister::Nr10),
            0xFF11 => Some(ApuRegister::Nr11),
            0xFF12 => Some(ApuRegister::Nr12),
            0xFF13 => Some(ApuRegister::Nr13),
            0xFF14 => Some(ApuRegister::Nr14),
            0xFF16 => Some(ApuRegister::Nr21),
            0xFF17 => Some(ApuRegister::Nr22),
            0xFF18 => Some(ApuRegister::Nr23),
            0xFF19 => Some(ApuRegister::Nr24),
            0xFF1A => Some(ApuRegister::Nr30),
            0xFF1B => Some(ApuRegister::Nr31),
            0xFF1C => Some(ApuRegister::Nr32),
            0xFF1D => Some(ApuRegister::Nr33),
            0xFF1E => Some(ApuRegister::Nr34),
            0xFF20 => Some(ApuRegister::Nr41),
            0xFF21 => Some(ApuRegister::Nr42),
            0xFF22 => Some(ApuRegister::Nr43),
            0xFF23 => Some(ApuRegister::Nr44),
            0xFF24 => Some(ApuRegister::Nr50),
            0xFF25 => Some(ApuRegister::Nr51),
            0xFF26 => Some(ApuRegister::Nr52),
            _ => None,
        }
    }

    /// Bits that always read back as 1.
    const fn unused_bits(self) -> u8 {
        match self {
            Self::Nr10 => 0x80,
            Self::Nr11 | Self::Nr21 => 0x3F, // length bits write-only
            Self::Nr13 | Self::Nr23 | Self::Nr33 => 0xFF, // period low write-only
            Self::Nr14 | Self::Nr24 | Self::Nr34 | Self::Nr44 => 0xBF, // only length-enable readable
            Self::Nr30 => 0x7F,
            Self::Nr31 | Self::Nr41 => 0xFF,
            Self::Nr32 => 0x9F,
            Self::Nr52 => 0x70,
            _ => 0x00,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WaveIndex(u8); // 0..=15
impl WaveIndex {
    fn new(bits: u8) -> Self {
        WaveIndex(bits & 0x0F)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ApuAddress {
    Register(ApuRegister),
    WaveRam(WaveIndex),
}

impl ApuAddress {
    fn from_addr(addr: u16) -> Option<Self> {
        match addr {
            0xFF30..=0xFF3F => Some(Self::WaveRam(WaveIndex::new((addr - 0xFF30) as u8))),
            _ => ApuRegister::from_addr(addr).map(Self::Register),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GlobalControlRegisters {
    /// 0xFF26, Audio master control. Historically known as NR52
    power: bool,
    /// 0xFF25 — AUDTERM: Sound panning. Historically known as NR51
    /// Each channel can be panned hard left, center, hard right, or ignored entirely.
    sound_panning: u8,
    /// 0xFF24 — AUDVOL: Master volume & VIN panning. Historically known as NR50
    master_volume: u8,
}

impl GlobalControlRegisters {
    fn dmg_post_boot() -> Self {
        Self {
            power: true,
            sound_panning: 0xF3,
            master_volume: 0x77,
        }
    }

    fn power_off(&mut self) {
        self.power = false;
        self.sound_panning = 0;
        self.master_volume = 0;
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Volume(u8); // 4 bits

impl Volume {
    fn new(value: u8) -> Self {
        Self(value & 0x0F)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Pace(u8); // 3 bits

impl Pace {
    fn new(value: u8) -> Self {
        Self(value & 0x07)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Period(u16); // 11 bits, assembled from NRx3 (low 8) and NRx4 (high 3)

impl Period {
    fn new(value: u16) -> Self {
        Self(value & 0x7FF)
    }

    fn write_low(&mut self, value: u8) {
        *self = Self::new((self.0 & 0x700) | value as u16)
    }

    fn write_high(&mut self, value: u8) {
        *self = Self::new((self.0 & 0xFF) | (value as u16) << 8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Envelope {
    initial_volume: Volume,
    direction: Direction,
    pace: Pace,
}

impl Envelope {
    fn channel_1_post_boot() -> Self {
        Self {
            initial_volume: Volume::new(0xF),
            direction: Direction::Decreasing,
            pace: Pace::new(0x3),
        }
    }

    fn cleared() -> Self {
        Self {
            initial_volume: Default::default(),
            direction: Direction::Decreasing,
            pace: Default::default(),
        }
    }

    fn read(&self) -> u8 {
        let up = (self.direction == Direction::Increasing) as u8; // bit set = increase
        self.initial_volume.0 << 4 | up << 3 | self.pace.0
    }

    fn write(&mut self, value: u8) {
        self.initial_volume = Volume::new(value >> 4);
        self.direction = if value & 0x08 == 0 {
            Direction::Decreasing
        } else {
            Direction::Increasing
        };
        self.pace = Pace::new(value);
    }

    fn dac_enabled(&self) -> bool {
        self.read() & 0xF8 != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Duty {
    Eighth = 0,
    Quarter = 1,
    Half = 2,
    ThreeQuarters = 3,
}

impl From<u8> for Duty {
    fn from(bits: u8) -> Self {
        match bits & 0b11 {
            0 => Self::Eighth,
            1 => Self::Quarter,
            2 => Self::Half,
            _ => Self::ThreeQuarters,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LengthOutcome {
    Running,
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LengthCounter {
    remaining: u16,
    enabled: bool, // NRx4 bit 6
    max: u16,      // 64, or 256 for the wave channel
}

impl LengthCounter {
    /// NRx1 write. The mask works because max is a power of two.
    fn load(&mut self, bits: u8) {
        self.remaining = self.max - (bits as u16 & (self.max - 1));
    }

    /// On a length-clocking frame step.
    fn tick(&mut self) -> LengthOutcome {
        if self.enabled && self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                return LengthOutcome::Expired;
            }
        }
        LengthOutcome::Running
    }

    /// NRx4 write (length-enable bit plus trigger bit).
    fn write_control(
        &mut self,
        enable: bool,
        trigger: bool,
        next_event_clocks_length: bool,
    ) -> LengthOutcome {
        let was_enabled = self.enabled;
        self.enabled = enable;
        let mut outcome = LengthOutcome::Running;

        // Quirk 1: enabling length when the next step will not clock it gives an extra clock now.
        if !next_event_clocks_length && !was_enabled && enable && self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 && !trigger {
                outcome = LengthOutcome::Expired;
            }
        }

        // Trigger reloads an empty counter.
        if trigger && self.remaining == 0 {
            self.remaining = self.max;
            // Quirk 2: same situation, reload is one short.
            if !next_event_clocks_length && enable {
                self.remaining -= 1;
            }
        }
        outcome
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChannelCore {
    enabled: bool,
    length: LengthCounter, // max 64, or 256 for the wave channel
}

impl ChannelCore {
    fn channel_1_post_boot() -> Self {
        Self {
            enabled: true,
            length: LengthCounter {
                remaining: 0,
                enabled: false,
                max: 64,
            },
        }
    }

    fn channel_2_and_4_post_boot() -> Self {
        Self {
            enabled: false,
            length: LengthCounter {
                remaining: 0,
                enabled: false,
                max: 64,
            },
        }
    }

    fn channel_3_post_boot() -> Self {
        Self {
            enabled: false,
            length: LengthCounter {
                remaining: 0,
                enabled: false,
                max: 256,
            },
        }
    }

    fn power_off(&mut self) {
        self.enabled = false;
        self.length.enabled = false;
    }

    /// Handles NRx4 bits 7 and 6. Returns true if the trigger bit was set.
    fn write_nrx4(&mut self, value: u8, dac_on: bool, next_event_clocks_length: bool) -> bool {
        let trigger = value & 0x80 != 0;
        let outcome =
            self.length
                .write_control(value & 0x40 != 0, trigger, next_event_clocks_length);
        if outcome == LengthOutcome::Expired {
            self.enabled = false;
        }
        if trigger && dac_on {
            self.enabled = true;
        }
        trigger
    }

    fn tick_length(&mut self) {
        if self.length.tick() == LengthOutcome::Expired {
            self.enabled = false;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pulse {
    duty: Duty,
    envelope: Envelope,
    period: Period,
}

impl Pulse {
    fn channel_1_post_boot() -> Self {
        Self {
            duty: Duty::Half,
            envelope: Envelope::channel_1_post_boot(),
            period: Period::new(0),
        }
    }

    fn channel_2_post_boot() -> Self {
        Self {
            duty: Duty::Eighth,
            envelope: Envelope::cleared(),
            period: Period::new(0),
        }
    }

    fn power_off(&mut self) {
        self.duty = Duty::from(0);
        self.envelope = Envelope::cleared();
        self.period = Period::new(0);
    }
}

struct PulseChannel {
    pulse: Pulse,
    core: ChannelCore,
}

impl PulseChannel {
    fn dmg_post_boot() -> Self {
        Self {
            pulse: Pulse::channel_2_post_boot(),
            core: ChannelCore::channel_2_and_4_post_boot(),
        }
    }

    fn power_off(&mut self) {
        self.core.power_off();
        self.pulse.power_off();
    }

    fn read_nrx1(&self) -> u8 {
        (self.pulse.duty as u8) << 6
    }

    fn write_nrx1(&mut self, value: u8) {
        self.pulse.duty = Duty::from(value >> 6);
        self.core.length.load(value);
    }

    fn write_nrx1_powered_off(&mut self, value: u8) {
        self.core.length.load(value);
    }

    fn read_nrx2(&self) -> u8 {
        self.pulse.envelope.read()
    }

    fn write_nrx2(&mut self, value: u8) {
        self.pulse.envelope.write(value);
        if !self.pulse.envelope.dac_enabled() {
            self.core.enabled = false;
        }
    }

    fn write_nrx3(&mut self, value: u8) {
        self.pulse.period.write_low(value);
    }

    fn read_nrx4(&self) -> u8 {
        if self.core.length.enabled { 1 << 6 } else { 0 }
    }

    fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        self.pulse.period.write_high(value);
        let trigger = self.core.write_nrx4(
            value,
            self.pulse.envelope.dac_enabled(),
            next_event_clocks_length,
        );

        if trigger {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        self.core.enabled = self.pulse.envelope.dac_enabled();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Increasing,
    Decreasing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SweepStep(u8); // 0..=7, a right-shift amount

impl SweepStep {
    fn new(bits: u8) -> Self {
        Self(bits & 0x07)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sweep {
    pace: Pace,
    direction: Direction,
    step: SweepStep,
}

impl Sweep {
    fn cleared() -> Self {
        Self {
            pace: Pace::new(0),
            direction: Direction::Increasing,
            step: SweepStep::new(0),
        }
    }

    fn read(&self) -> u8 {
        let down = (self.direction == Direction::Decreasing) as u8; // bit set = subtract
        self.pace.0 << 4 | down << 3 | self.step.0
    }

    fn write(&mut self, value: u8) {
        self.pace = Pace::new(value >> 4);
        self.direction = if value & 0x08 != 0 {
            Direction::Decreasing
        } else {
            Direction::Increasing
        };
        self.step = SweepStep::new(value);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
enum SweepOutcome {
    Unchanged,
    NewPeriod(Period),
    Overflow, // caller disables the channel
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SweepState {
    shadow: Period,
    timer: u8,
    enabled: bool,
    negate_used: bool,
}

impl SweepState {
    fn dmg_post_boot() -> Self {
        Self {
            shadow: Period::new(0),
            timer: 8,
            enabled: false,
            negate_used: false,
        }
    }

    fn timer_period(reg: &Sweep) -> u8 {
        if reg.pace.0 == 0 { 8 } else { reg.pace.0 }
    }

    /// New period from the shadow period, or None if it exceeds 2047.
    fn calculate(&mut self, reg: &Sweep) -> Option<Period> {
        let delta = self.shadow.0 >> reg.step.0;
        let new = match reg.direction {
            Direction::Increasing => self.shadow.0 + delta,
            Direction::Decreasing => {
                self.negate_used = true;
                self.shadow.0 - delta // delta <= shadow, so no underflow
            }
        };
        (new <= 0x7FF).then_some(Period(new))
    }

    fn trigger(&mut self, reg: &Sweep, period: Period) -> SweepOutcome {
        self.shadow = period;
        self.timer = Self::timer_period(reg);
        self.negate_used = false;
        self.enabled = reg.pace.0 != 0 || reg.step.0 != 0;
        // With a nonzero step, trigger runs one calculation just for the overflow check.
        if reg.step.0 != 0 && self.calculate(reg).is_none() {
            return SweepOutcome::Overflow;
        }
        SweepOutcome::Unchanged
    }

    /// Called at 128 Hz by the frame sequencer.
    fn tick(&mut self, reg: &Sweep) -> SweepOutcome {
        self.timer -= 1; // timer_period is always >= 1
        if self.timer != 0 {
            return SweepOutcome::Unchanged;
        }
        self.timer = Self::timer_period(reg);
        if !self.enabled || reg.pace.0 == 0 {
            return SweepOutcome::Unchanged;
        }
        match self.calculate(reg) {
            None => SweepOutcome::Overflow,
            Some(new) if reg.step.0 != 0 => {
                self.shadow = new;
                // A second calculation checks overflow again without writing back.
                if self.calculate(reg).is_none() {
                    SweepOutcome::Overflow
                } else {
                    SweepOutcome::NewPeriod(new)
                }
            }
            Some(_) => SweepOutcome::Unchanged,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PulseWithSweepChannel {
    core: ChannelCore,
    sweep: Sweep,
    sweep_state: SweepState,
    pulse: Pulse,
    pending_disable: bool,
}

impl PulseWithSweepChannel {
    fn dmg_post_boot() -> Self {
        Self {
            core: ChannelCore::channel_1_post_boot(),
            sweep: Sweep::cleared(),
            sweep_state: SweepState::dmg_post_boot(),
            pulse: Pulse::channel_1_post_boot(),
            pending_disable: false,
        }
    }

    fn power_off(&mut self) {
        self.core.power_off();
        self.pulse.power_off();
        self.sweep = Sweep::cleared();
        self.sweep_state = SweepState::dmg_post_boot();
        self.pending_disable = false;
    }

    fn write_nr10(&mut self, value: u8) {
        let was_decreasing = self.sweep.direction == Direction::Decreasing;
        self.sweep.write(value);

        // Quirk: switching from subtract to add after a subtract calculation ran disables the channel.
        if was_decreasing
            && self.sweep.direction == Direction::Increasing
            && self.sweep_state.negate_used
        {
            self.core.enabled = false;
        }
    }

    fn read_nrx1(&self) -> u8 {
        (self.pulse.duty as u8) << 6
    }

    fn write_nrx1(&mut self, value: u8) {
        self.pulse.duty = Duty::from(value >> 6);
        self.core.length.load(value);
    }

    fn write_nrx1_powered_off(&mut self, value: u8) {
        self.core.length.load(value);
    }

    fn read_nrx2(&self) -> u8 {
        self.pulse.envelope.read()
    }

    fn write_nrx2(&mut self, value: u8) {
        self.pulse.envelope.write(value);
        if !self.pulse.envelope.dac_enabled() {
            self.core.enabled = false;
        }
    }

    fn write_nrx3(&mut self, value: u8) {
        self.pulse.period.write_low(value);
    }

    fn read_nrx4(&self) -> u8 {
        if self.core.length.enabled { 1 << 6 } else { 0 }
    }

    fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        self.pulse.period.write_high(value);
        let trigger = self.core.write_nrx4(
            value,
            self.pulse.envelope.dac_enabled(),
            next_event_clocks_length,
        );

        if trigger {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        self.core.enabled = self.pulse.envelope.dac_enabled();
        self.pending_disable = false;
        if self.sweep_state.trigger(&self.sweep, self.pulse.period) == SweepOutcome::Overflow {
            self.core.enabled = false;
        }
    }

    fn tick_sweep(&mut self) {
        match self.sweep_state.tick(&self.sweep) {
            SweepOutcome::NewPeriod(p) => self.pulse.period = p,
            SweepOutcome::Overflow => self.pending_disable = true,
            SweepOutcome::Unchanged => {}
        }
    }

    fn advance_mcycle(&mut self) {
        if self.pending_disable {
            self.pending_disable = false;
            self.core.enabled = false;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WaveRam([u8; 16]);

impl WaveRam {
    fn read(&self, i: WaveIndex) -> u8 {
        self.0[i.0 as usize]
    }

    fn write(&mut self, i: WaveIndex, value: u8) {
        self.0[i.0 as usize] = value;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WaveVolume {
    Mute = 0,
    Full = 1,
    Half = 2,
    Quarter = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WaveChannel {
    core: ChannelCore,
    wave_ram: WaveRam,
    dac: bool,
    volume: WaveVolume,
    period: Period,
}

impl WaveChannel {
    fn dmg_post_boot() -> Self {
        Self {
            core: ChannelCore::channel_3_post_boot(),
            wave_ram: WaveRam([0; 16]),
            dac: false,
            volume: WaveVolume::Mute,
            period: Period::new(0),
        }
    }

    fn power_off(&mut self) {
        self.core.power_off();
        self.dac = false;
        self.volume = WaveVolume::Mute;
        self.period = Period::new(0);
    }

    fn read_nrx0(&self) -> u8 {
        if self.dac { 1 << 7 } else { 0 }
    }

    fn write_nrx0(&mut self, value: u8) {
        self.dac = value & (1 << 7) != 0;

        if !self.dac {
            self.core.enabled = false;
        }
    }

    fn write_nrx1(&mut self, value: u8) {
        self.core.length.load(value);
    }

    fn read_nrx2(&self) -> u8 {
        (self.volume as u8) << 5
    }

    fn write_nrx2(&mut self, value: u8) {
        self.volume = match (value >> 5) & 0b11 {
            0 => WaveVolume::Mute,
            1 => WaveVolume::Full,
            2 => WaveVolume::Half,
            _ => WaveVolume::Quarter,
        }
    }

    fn write_nrx3(&mut self, value: u8) {
        self.period.write_low(value);
    }

    fn read_nrx4(&self) -> u8 {
        if self.core.length.enabled { 1 << 6 } else { 0 }
    }

    fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        self.period.write_high(value);
        let trigger = self
            .core
            .write_nrx4(value, self.dac, next_event_clocks_length);

        if trigger {
            self.trigger();
        }
    }

    fn read_wave_ram(&self, i: WaveIndex) -> u8 {
        self.wave_ram.read(i)
    }

    fn write_wave_ram(&mut self, i: WaveIndex, value: u8) {
        self.wave_ram.write(i, value);
    }

    fn trigger(&mut self) {
        self.core.enabled = self.dac;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ClockShift(u8); // 0..=15
impl ClockShift {
    fn new(bits: u8) -> Self {
        ClockShift(bits & 0x0F)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ClockDivider(u8); // 0..=7
impl ClockDivider {
    fn new(bits: u8) -> Self {
        ClockDivider(bits & 0x07)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LfsrWidth {
    Bits15, // NR43 bit 3 clear
    Bits7,  // NR43 bit 3 set
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NoiseControl {
    shift: ClockShift,
    width: LfsrWidth,
    divider: ClockDivider,
}

impl NoiseControl {
    fn cleared() -> Self {
        Self {
            shift: ClockShift(0),
            width: LfsrWidth::Bits15,
            divider: ClockDivider(0),
        }
    }

    fn read(&self) -> u8 {
        let short = (self.width == LfsrWidth::Bits7) as u8;
        self.shift.0 << 4 | short << 3 | self.divider.0
    }

    fn write(&mut self, value: u8) {
        self.shift = ClockShift::new(value >> 4);
        self.width = if value & 0x08 != 0 {
            LfsrWidth::Bits7
        } else {
            LfsrWidth::Bits15
        };
        self.divider = ClockDivider::new(value);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NoiseChannel {
    core: ChannelCore,
    envelope: Envelope,
    noise_control: NoiseControl,
}

impl NoiseChannel {
    fn dmg_post_boot() -> Self {
        Self {
            core: ChannelCore::channel_2_and_4_post_boot(),
            envelope: Envelope::cleared(),
            noise_control: NoiseControl::cleared(),
        }
    }

    fn power_off(&mut self) {
        self.core.power_off();
        self.envelope = Envelope::cleared();
        self.noise_control = NoiseControl::cleared();
    }

    fn write_nrx1(&mut self, value: u8) {
        self.core.length.load(value);
    }

    fn read_nrx2(&self) -> u8 {
        self.envelope.read()
    }

    fn write_nrx2(&mut self, value: u8) {
        self.envelope.write(value);
        if !self.envelope.dac_enabled() {
            self.core.enabled = false;
        }
    }

    fn read_nrx3(&self) -> u8 {
        self.noise_control.read()
    }

    fn write_nrx3(&mut self, value: u8) {
        self.noise_control.write(value);
    }

    fn read_nrx4(&self) -> u8 {
        if self.core.length.enabled { 1 << 6 } else { 0 }
    }

    fn write_nrx4(&mut self, value: u8, next_event_clocks_length: bool) {
        let trigger =
            self.core
                .write_nrx4(value, self.envelope.dac_enabled(), next_event_clocks_length);

        if trigger {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        self.core.enabled = self.envelope.dac_enabled();
    }
}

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

pub(super) struct Apu {
    global_registers: GlobalControlRegisters,
    channel_1: PulseWithSweepChannel,
    channel_2: PulseChannel,
    channel_3: WaveChannel,
    channel_4: NoiseChannel,
    next_step: FrameStep,
    skip_next_event: bool,
}

impl Apu {
    pub(super) fn dmg_post_boot() -> Self {
        Apu {
            global_registers: GlobalControlRegisters::dmg_post_boot(),
            channel_1: PulseWithSweepChannel::dmg_post_boot(),
            channel_2: PulseChannel::dmg_post_boot(),
            channel_3: WaveChannel::dmg_post_boot(),
            channel_4: NoiseChannel::dmg_post_boot(),
            next_step: FrameStep(0),
            skip_next_event: false,
        }
    }

    pub(super) fn read(&self, addr: u16) -> u8 {
        let Some(address) = ApuAddress::from_addr(addr) else {
            return 0xFF;
        };

        match address {
            ApuAddress::Register(apu_register) => {
                let byte = match apu_register {
                    ApuRegister::Nr10 => self.channel_1.sweep.read(),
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
                    ApuRegister::Nr50 => self.global_registers.master_volume,
                    ApuRegister::Nr51 => self.global_registers.sound_panning,
                    ApuRegister::Nr52 => {
                        let ch1 = if self.channel_1.core.enabled { 1 } else { 0 };
                        let ch2 = if self.channel_2.core.enabled { 1 } else { 0 };
                        let ch3 = if self.channel_3.core.enabled { 1 } else { 0 };
                        let ch4 = if self.channel_4.core.enabled { 1 } else { 0 };
                        let power = if self.global_registers.power {
                            1 << 7
                        } else {
                            0
                        };

                        power | ch4 << 3 | ch3 << 2 | ch2 << 1 | ch1
                    }
                };

                byte | apu_register.unused_bits()
            }
            ApuAddress::WaveRam(wave_index) => self.channel_3.read_wave_ram(wave_index),
        }
    }

    pub(super) fn write(&mut self, addr: u16, value: u8, div_apu_bit_next_cycle: bool) {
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
                            self.power_on(div_apu_bit_next_cycle)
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
                    ApuRegister::Nr14 => self
                        .channel_1
                        .write_nrx4(value, self.next_event_clocks_length()),
                    ApuRegister::Nr21 => self.channel_2.write_nrx1(value),
                    ApuRegister::Nr22 => self.channel_2.write_nrx2(value),
                    ApuRegister::Nr23 => self.channel_2.write_nrx3(value),
                    ApuRegister::Nr24 => self
                        .channel_2
                        .write_nrx4(value, self.next_event_clocks_length()),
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
                    ApuRegister::Nr44 => self
                        .channel_4
                        .write_nrx4(value, self.next_event_clocks_length()),
                    ApuRegister::Nr50 => self.global_registers.master_volume = value,
                    ApuRegister::Nr51 => self.global_registers.sound_panning = value,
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
            self.channel_1.core.tick_length();
            self.channel_2.core.tick_length();
            self.channel_3.core.tick_length();
            self.channel_4.core.tick_length();
        }
        if step.clocks_sweep() {
            self.channel_1.tick_sweep();
        }
        if step.clocks_envelope() { /* tick envelopes on channels 1, 2, 4 */ }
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
}
