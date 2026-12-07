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
    fn new(bits: u8) -> Self {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct GlobalControlRegisters {
    /// 0xFF26, Audio master control. Historically known as NR52
    pub power: bool,
    /// 0xFF25 — AUDTERM: Sound panning. Historically known as NR51
    /// Each channel can be panned hard left, center, hard right, or ignored entirely.
    pub sound_panning: u8,
    /// 0xFF24 — AUDVOL: Master volume & VIN panning. Historically known as NR50
    pub master_volume: u8,
}

impl GlobalControlRegisters {
    pub(super) fn dmg_post_boot() -> Self {
        Self {
            power: true,
            sound_panning: 0xF3,
            master_volume: 0x77,
        }
    }

    pub(super) fn power_off(&mut self) {
        self.power = false;
        self.sound_panning = 0;
        self.master_volume = 0;
    }
}
