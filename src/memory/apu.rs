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
    Eighth,
    Quarter,
    Half,
    ThreeQuarters,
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
struct Square {
    enabled: bool,
    duty: Duty,
    envelope: Envelope,
    period: Period,
    length_enable: bool,
}

impl Square {
    fn channel_1_post_boot() -> Self {
        Self {
            enabled: true,
            duty: Duty::Half,
            envelope: Envelope::channel_1_post_boot(),
            period: Period::new(0),
            length_enable: false,
        }
    }

    fn channel_2_post_boot() -> Self {
        Self {
            enabled: false,
            duty: Duty::Eighth,
            envelope: Envelope::cleared(),
            period: Period::new(0),
            length_enable: false,
        }
    }

    fn power_off(&mut self) {
        self.enabled = false;
        self.duty = Duty::from(0);
        self.envelope = Envelope::cleared();
        self.period = Period::new(0);
        self.length_enable = false;
    }

    fn read_nrx1(&self) -> u8 {
        (self.duty as u8) << 6
    }

    fn write_nrx1(&mut self, value: u8) {
        self.duty = Duty::from(value >> 6);
    }

    fn read_nrx2(&self) -> u8 {
        self.envelope.read()
    }

    fn write_nrx2(&mut self, value: u8) {
        self.envelope.write(value);
        if !self.envelope.dac_enabled() {
            self.enabled = false;
        }
    }

    fn write_nrx3(&mut self, value: u8) {
        self.period.write_low(value);
    }

    fn read_nrx4(&self) -> u8 {
        if self.length_enable { 1 << 6 } else { 0 }
    }

    fn write_nrx4(&mut self, value: u8) {
        self.length_enable = value & (1 << 6) != 0;

        self.period.write_high(value);

        if value & (1 << 7) != 0 && self.envelope.dac_enabled() {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        self.enabled = self.envelope.dac_enabled();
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
struct PulseWithSweep {
    sweep: Sweep,
    pulse: Square,
}

impl PulseWithSweep {
    fn dmg_post_boot() -> Self {
        Self {
            sweep: Sweep::cleared(),
            pulse: Square::channel_1_post_boot(),
        }
    }

    fn power_off(&mut self) {
        self.pulse.power_off();
        self.sweep = Sweep::cleared();
    }

    fn write_nrx4(&mut self, value: u8) {
        self.pulse.write_nrx4(value);
        if value & (1 << 7) != 0 {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        /* TODO: Add sweep trigger */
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
    Mute,
    Full,
    Half,
    Quarter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WaveChannel {
    enabled: bool,
    wave_ram: WaveRam,
    dac: bool,
    volume: WaveVolume,
    period: Period,
    length_enabled: bool,
}

impl WaveChannel {
    fn dmg_post_boot() -> Self {
        Self {
            enabled: false,
            wave_ram: WaveRam([0; 16]),
            dac: false,
            volume: WaveVolume::Mute,
            period: Period::new(0),
            length_enabled: false,
        }
    }

    fn power_off(&mut self) {
        self.enabled = false;
        self.dac = false;
        self.volume = WaveVolume::Mute;
        self.period = Period::new(0);
        self.length_enabled = false;
    }

    fn write_volume(&mut self, value: u8) {
        self.volume = match (value >> 5) & 0b11 {
            0 => WaveVolume::Mute,
            1 => WaveVolume::Full,
            2 => WaveVolume::Half,
            _ => WaveVolume::Quarter,
        }
    }

    fn read_nrx0(&self) -> u8 {
        if self.dac { 1 << 7 } else { 0 }
    }

    fn write_nrx0(&mut self, value: u8) {
        self.dac = value & (1 << 7) != 0;

        if !self.dac {
            self.enabled = false;
        }
    }

    fn read_nrx2(&self) -> u8 {
        (self.volume as u8) << 5
    }

    fn write_nrx3(&mut self, value: u8) {
        self.period.write_low(value);
    }

    fn read_nrx4(&self) -> u8 {
        if self.length_enabled { 1 << 6 } else { 0 }
    }

    fn write_nrx4(&mut self, value: u8) {
        self.length_enabled = value & (1 << 6) != 0;

        self.period.write_high(value);

        if value & (1 << 7) != 0 {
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
        self.enabled = self.dac;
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

struct NoiseChannel {
    enabled: bool,
    envelope: Envelope,
    noise_control: NoiseControl,
    length_enabled: bool,
}

impl NoiseChannel {
    fn dmg_post_boot() -> Self {
        Self {
            enabled: false,
            envelope: Envelope::cleared(),
            noise_control: NoiseControl::cleared(),
            length_enabled: false,
        }
    }

    fn power_off(&mut self) {
        self.enabled = false;
        self.envelope = Envelope::cleared();
        self.noise_control = NoiseControl::cleared();
        self.length_enabled = false;
    }

    fn read_nrx2(&self) -> u8 {
        self.envelope.read()
    }

    fn write_nrx2(&mut self, value: u8) {
        self.envelope.write(value);
        if !self.envelope.dac_enabled() {
            self.enabled = false;
        }
    }

    fn read_nrx3(&self) -> u8 {
        self.noise_control.read()
    }

    fn write_nrx3(&mut self, value: u8) {
        self.noise_control.write(value);
    }

    fn read_nrx4(&self) -> u8 {
        if self.length_enabled { 1 << 6 } else { 0 }
    }

    fn write_nrx4(&mut self, value: u8) {
        self.length_enabled = value & (1 << 6) != 0;
        if value & (1 << 7) != 0 {
            self.trigger();
        }
    }

    fn trigger(&mut self) {
        self.enabled = self.envelope.dac_enabled();
    }
}

pub(super) struct Apu {
    global_registers: GlobalControlRegisters,
    channel_1: PulseWithSweep,
    channel_2: Square,
    channel_3: WaveChannel,
    channel_4: NoiseChannel,
}

impl Apu {
    pub(super) fn dmg_post_boot() -> Self {
        Apu {
            global_registers: GlobalControlRegisters::dmg_post_boot(),
            channel_1: PulseWithSweep::dmg_post_boot(),
            channel_2: Square::channel_2_post_boot(),
            channel_3: WaveChannel::dmg_post_boot(),
            channel_4: NoiseChannel::dmg_post_boot(),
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
                    ApuRegister::Nr11 => self.channel_1.pulse.read_nrx1(),
                    ApuRegister::Nr12 => self.channel_1.pulse.read_nrx2(),
                    ApuRegister::Nr13 => 0, // Write-only
                    ApuRegister::Nr14 => self.channel_1.pulse.read_nrx4(),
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
                        let ch1 = if self.channel_1.pulse.enabled { 1 } else { 0 };
                        let ch2 = if self.channel_2.enabled { 1 } else { 0 };
                        let ch3 = if self.channel_3.enabled { 1 } else { 0 };
                        let ch4 = if self.channel_4.enabled { 1 } else { 0 };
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

    pub(super) fn write(&mut self, addr: u16, value: u8) {
        let Some(address) = ApuAddress::from_addr(addr) else {
            return;
        };
        match address {
            ApuAddress::WaveRam(i) => self.channel_3.write_wave_ram(i, value),
            ApuAddress::Register(reg) => {
                if !self.global_registers.power && reg != ApuRegister::Nr52 {
                    return;
                }

                match reg {
                    ApuRegister::Nr10 => self.channel_1.sweep.write(value),
                    ApuRegister::Nr11 => self.channel_1.pulse.write_nrx1(value),
                    ApuRegister::Nr12 => self.channel_1.pulse.write_nrx2(value),
                    ApuRegister::Nr13 => self.channel_1.pulse.write_nrx3(value),
                    ApuRegister::Nr14 => self.channel_1.write_nrx4(value),
                    ApuRegister::Nr21 => self.channel_2.write_nrx1(value),
                    ApuRegister::Nr22 => self.channel_2.write_nrx2(value),
                    ApuRegister::Nr23 => self.channel_2.write_nrx3(value),
                    ApuRegister::Nr24 => self.channel_2.write_nrx4(value),
                    ApuRegister::Nr30 => self.channel_3.write_nrx0(value),
                    ApuRegister::Nr31 => { /* Timer to be developed later */ }
                    ApuRegister::Nr32 => self.channel_3.write_volume(value),
                    ApuRegister::Nr33 => self.channel_3.write_nrx3(value),
                    ApuRegister::Nr34 => self.channel_3.write_nrx4(value),
                    ApuRegister::Nr41 => { /* Timer to be developed later */ }
                    ApuRegister::Nr42 => self.channel_4.write_nrx2(value),
                    ApuRegister::Nr43 => self.channel_4.write_nrx3(value),
                    ApuRegister::Nr44 => self.channel_4.write_nrx4(value),
                    ApuRegister::Nr50 => self.global_registers.master_volume = value,
                    ApuRegister::Nr51 => self.global_registers.sound_panning = value,
                    ApuRegister::Nr52 => {
                        if value & 0x80 != 0 && !self.global_registers.power {
                            self.power_on()
                        }
                        if value & 0x80 == 0 && self.global_registers.power {
                            self.power_off()
                        }
                    }
                }
            }
        }
    }

    fn power_on(&mut self) {
        self.global_registers.power = true;
    }

    fn power_off(&mut self) {
        self.global_registers.power_off();
        self.channel_1.power_off();
        self.channel_2.power_off();
        self.channel_3.power_off();
        self.channel_4.power_off();
    }
}
