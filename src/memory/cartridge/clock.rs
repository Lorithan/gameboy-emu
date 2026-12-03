#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ClockRegisters {
    pub seconds: u8,
    pub minutes: u8,
    pub hours: u8,
    pub days_low: u8,
    pub days_high: u8,
}

impl ClockRegisters {
    fn from_bytes(bytes: &[u8]) -> Self {
        // While each register gets written to file as 4 bytes, they're still only a byte in size
        // and we can just read the low byte and discard the rest as 00 padding.
        let seconds = bytes[0];
        let minutes = bytes[4];
        let hours = bytes[8];
        let days_low = bytes[12];
        let days_high = bytes[16];

        Self {
            seconds,
            minutes,
            hours,
            days_low,
            days_high,
        }
    }

    fn to_bytes(self) -> [u8; 20] {
        let mut bytes = [0; 20];

        bytes[0..4].copy_from_slice(&u32::from(self.seconds).to_le_bytes());
        bytes[4..8].copy_from_slice(&u32::from(self.minutes).to_le_bytes());
        bytes[8..12].copy_from_slice(&u32::from(self.hours).to_le_bytes());
        bytes[12..16].copy_from_slice(&u32::from(self.days_low).to_le_bytes());
        bytes[16..20].copy_from_slice(&u32::from(self.days_high).to_le_bytes());

        bytes
    }
}

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq)]
pub struct ClockState {
    pub live: ClockRegisters,
    pub latched: ClockRegisters,
}

impl ClockState {
    fn to_bytes(self) -> [u8; 40] {
        let mut bytes = [0; 40];

        let live = self.live.to_bytes();
        let latched = self.latched.to_bytes();

        bytes[..20].copy_from_slice(&live);
        bytes[20..].copy_from_slice(&latched);

        bytes
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockFooter {
    pub state: ClockState,
    pub timestamp: u64,
}

impl ClockFooter {
    pub const LEN: usize = 48;
    pub const LEGACY_LEN: usize = 44;

    pub fn to_bytes(&self) -> [u8; Self::LEN] {
        let mut bytes = [0; Self::LEN];

        let state = self.state.to_bytes();

        bytes[..40].copy_from_slice(&state);
        bytes[40..].copy_from_slice(&self.timestamp.to_le_bytes());

        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != Self::LEN && bytes.len() != Self::LEGACY_LEN {
            return None;
        }

        let state = ClockState {
            live: ClockRegisters::from_bytes(&bytes[..20]),
            latched: ClockRegisters::from_bytes(&bytes[20..40]),
        };

        let timestamp = if bytes.len() == Self::LEN {
            u64::from_le_bytes(bytes[40..48].try_into().unwrap())
        } else {
            u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as u64
        };

        Some(ClockFooter { state, timestamp })
    }
}
