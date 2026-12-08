#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub(super) enum ApuRegister {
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
    pub(super) const fn unused_bits(self) -> u8 {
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
pub(super) struct WaveIndex(pub u8); // 0..=15
impl WaveIndex {
    pub fn new(bits: u8) -> Self {
        WaveIndex(bits & 0x0F)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ApuAddress {
    Register(ApuRegister),
    WaveRam(WaveIndex),
}

impl ApuAddress {
    pub(super) fn from_addr(addr: u16) -> Option<Self> {
        match addr {
            0xFF30..=0xFF3F => Some(Self::WaveRam(WaveIndex::new((addr - 0xFF30) as u8))),
            _ => ApuRegister::from_addr(addr).map(Self::Register),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Volume(u8); // 4 bits

impl Volume {
    fn new(value: u8) -> Self {
        Self(value & 0x07)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct MasterVolume {
    left_vin: bool,
    /// A value of 0 is treated as a volume of 1 (very quiet), and a value of 7 is treated as a volume of 8 (no volume reduction).
    left_volume: Volume,
    right_vin: bool,
    /// A value of 0 is treated as a volume of 1 (very quiet), and a value of 7 is treated as a volume of 8 (no volume reduction).
    right_volume: Volume,
}

impl MasterVolume {
    fn dmg_post_boot() -> Self {
        Self {
            left_vin: false,
            left_volume: Volume::new(7),
            right_vin: false,
            right_volume: Volume::new(7),
        }
    }

    fn read(&self) -> u8 {
        let left_vin = if self.left_vin { 1 } else { 0 };
        let right_vin = if self.right_vin { 1 } else { 0 };

        left_vin << 7 | self.left_volume.0 << 4 | right_vin << 3 | self.right_volume.0
    }

    fn write(&mut self, value: u8) {
        self.left_vin = value & 0x80 != 0;
        self.right_vin = value & 0x08 != 0;

        self.left_volume = Volume::new(value >> 4);
        self.right_volume = Volume::new(value);
    }

    pub fn left_multiplier(&self) -> u8 {
        self.left_volume.0 + 1
    }

    pub fn right_multiplier(&self) -> u8 {
        self.right_volume.0 + 1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Channel1,
    Channel2,
    Channel3,
    Channel4,
}

impl Channel {
    pub const ALL: [Channel; 4] = [
        Channel::Channel1,
        Channel::Channel2,
        Channel::Channel3,
        Channel::Channel4,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Panning(u8);

impl Panning {
    pub fn is_routed(&self, side: Side, channel: Channel) -> bool {
        let bit = match (side, channel) {
            (Side::Left, channel) => channel as u8 + 4,
            (Side::Right, channel) => channel as u8,
        };

        self.0 & (1 << bit) != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct GlobalControlRegisters {
    /// 0xFF26, Audio master control. Historically known as NR52
    pub power: bool,
    /// 0xFF25 — AUDTERM: Sound panning. Historically known as NR51
    /// Each channel can be panned hard left, center, hard right, or ignored entirely.
    pub sound_panning: Panning,
    /// 0xFF24 — AUDVOL: Master volume & VIN panning. Historically known as NR50
    pub master_volume: MasterVolume,
}

impl GlobalControlRegisters {
    pub(super) fn dmg_post_boot() -> Self {
        Self {
            power: true,
            sound_panning: Panning(0xF3),
            master_volume: MasterVolume::dmg_post_boot(),
        }
    }

    pub(super) fn power_off(&mut self) {
        self.power = false;
        self.sound_panning.0 = 0;
        self.master_volume.write(0);
    }

    pub(super) fn read_nr50(&self) -> u8 {
        self.master_volume.read()
    }

    pub(super) fn write_nr50(&mut self, value: u8) {
        self.master_volume.write(value);
    }

    pub(super) fn read_nr51(&self) -> u8 {
        self.sound_panning.0
    }

    pub(super) fn write_nr51(&mut self, value: u8) {
        self.sound_panning.0 = value;
    }
}
