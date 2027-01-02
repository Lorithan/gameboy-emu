use crate::{cpu::UnexpectedCycleResponse, memory::Interrupt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleAction {
    Idle,
    Read { addr: u16 },
    Write { addr: u16, value: u8 },
}

impl std::fmt::Display for CycleAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CycleAction::Idle => write!(f, "idle"),
            CycleAction::Read { addr } => write!(f, "read at 0x{addr:04X}"),
            CycleAction::Write { addr, value } => write!(f, "write 0x{value:02X} to 0x{addr:04X}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleRequest {
    Execute(CycleAction),
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleOutcome {
    InProgress,
    InstructionComplete,
    InterruptSelected { interrupt: Interrupt },
    InterruptSelectionCancelled,
    InterruptEntryComplete { interrupt: Interrupt },
    InterruptEntryCancelled,
    StopEntered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterruptSample {
    pub enable_after_bus: u8,
    pub flags_before_bus: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleResponse {
    Read {
        value: u8,
        pending_interrupts: u8,
        stop_wake_active: bool,
    },
    WriteDone {
        interrupt_sample: InterruptSample,
    },
    IdleDone,
}

impl CycleResponse {
    pub fn kind(&self) -> CycleKind {
        match self {
            CycleResponse::Read { .. } => CycleKind::Read,
            CycleResponse::WriteDone { .. } => CycleKind::Write,
            CycleResponse::IdleDone => CycleKind::Idle,
        }
    }

    pub fn read_value(&self) -> Result<u8, UnexpectedCycleResponse> {
        match self {
            CycleResponse::Read { value, .. } => Ok(*value),
            _ => Err(UnexpectedCycleResponse {
                expected: CycleKind::Read,
                received: self.kind(),
            }),
        }
    }

    pub fn pending_interrupts(&self) -> Result<u8, UnexpectedCycleResponse> {
        match self {
            CycleResponse::Read {
                pending_interrupts, ..
            } => Ok(*pending_interrupts),
            _ => Err(UnexpectedCycleResponse {
                expected: CycleKind::Read,
                received: self.kind(),
            }),
        }
    }

    pub fn stop_wake_active(&self) -> Result<bool, UnexpectedCycleResponse> {
        match self {
            CycleResponse::Read {
                stop_wake_active, ..
            } => Ok(*stop_wake_active),
            _ => Err(UnexpectedCycleResponse {
                expected: CycleKind::Read,
                received: self.kind(),
            }),
        }
    }

    pub fn interrupt_sample(&self) -> Result<InterruptSample, UnexpectedCycleResponse> {
        match self {
            CycleResponse::WriteDone { interrupt_sample } => Ok(*interrupt_sample),
            _ => Err(UnexpectedCycleResponse {
                expected: CycleKind::Write,
                received: self.kind(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleKind {
    Read,
    Write,
    Idle,
}

impl std::fmt::Display for CycleKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CycleKind::Read => write!(f, "read"),
            CycleKind::Write => write!(f, "write"),
            CycleKind::Idle => write!(f, "idle"),
        }
    }
}
