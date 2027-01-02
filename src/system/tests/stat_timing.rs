//! #126: when the CPU sees each STAT and VBlank request, awake and halted, and
//! which of them an acknowledge clears (docs/tasks/ACCURACY.md).
//! Steps count M-cycles from 1, from the post-boot seed.

use super::{super::System, halt::nop_rom};
use crate::{
    cpu::{CycleAction, CycleOutcome},
    memory::Cartridge,
    step_support::expect_cycle,
};

const HALT: u8 = 0x76;
const EI: u8 = 0xFB;

struct Request {
    name: &'static str,
    /// Its bit in IF.
    mask: u8,
    stat: u8,
    lyc: u8,
    /// Where the request is made.
    line: u64,
    dot: u64,
}

const fn request(
    name: &'static str,
    mask: u8,
    (stat, lyc): (u8, u8),
    (line, dot): (u64, u64),
) -> Request {
    Request {
        name,
        mask,
        stat,
        lyc,
        line,
        dot,
    }
}

const REQUESTS: [Request; 14] = [
    request("mode 2 into line 0", 2, (0x20, 0xFF), (153, 453)),
    request("mode 2 into line 1", 2, (0x20, 0xFF), (0, 452)),
    request("mode 2 into line 143", 2, (0x20, 0xFF), (142, 452)),
    request("mode 2 into line 144", 2, (0x20, 0xFF), (143, 451)),
    request("mode 0, line 0", 2, (0x08, 0xFF), (0, 251)),
    request("mode 0, line 143", 2, (0x08, 0xFF), (143, 251)),
    request("mode 1", 2, (0x10, 0xFF), (143, 454)),
    request("LYC 0", 2, (0x40, 0), (153, 5)),
    request("LYC 1", 2, (0x40, 1), (0, 453)),
    request("LYC 143", 2, (0x40, 143), (142, 453)),
    request("LYC 144", 2, (0x40, 144), (143, 453)),
    request("LYC 145", 2, (0x40, 145), (144, 453)),
    request("LYC 153", 2, (0x40, 153), (152, 453)),
    request("VBlank", 1, (0, 0xFF), (143, 454)),
];

impl Request {
    /// The step whose dots include the request, a frame on if it would leave
    /// no room before it.
    fn step(&self) -> u64 {
        let seed = 153 * 456 + 4;
        let dots = (self.line * 456 + self.dot + 154 * 456 - seed) % (154 * 456);
        let step = dots.div_ceil(4);
        if step < 20 { step + 154 * 114 } else { step }
    }

    /// In the last two dots of its M-cycle.
    fn late(&self) -> bool {
        matches!(self.dot % 4, 3 | 0)
    }
}

/// NOPs throughout, except `code` at the addresses fetched in these steps.
fn machine(enable: u8, code: &[(u64, u8)]) -> System {
    let mut rom = nop_rom();
    for &(step, opcode) in code {
        rom[0xFF + step as usize] = opcode;
    }
    let mut system = System::new(Cartridge::from_bytes(&rom).unwrap());
    system.memory.write(0xFFFF, enable);
    system
}

fn step(system: &mut System, steps: u64) {
    for _ in 0..steps {
        let _ = expect_cycle(system.step_machine_cycle().unwrap());
    }
}

/// Selects `request`'s cause and clears IF.
fn arm(system: &mut System, request: &Request) {
    system.memory.write(0xFF45, request.lyc);
    system.memory.write(0xFF41, request.stat);
    system.memory.write(0xFF0F, 0);
}

fn flags(system: &System) -> u8 {
    system.memory.read(0xFF0F) & 0x1F
}

#[test]
fn halt_sees_a_request_in_the_last_two_dots_one_mcycle_later() {
    for request in &REQUESTS {
        let name = request.name;
        let at = request.step();
        let mut system = machine(request.mask, &[(at - 4, HALT)]);
        step(&mut system, at - 6);
        arm(&mut system, request);
        step(&mut system, 5);
        assert_eq!(flags(&system) & request.mask, 0, "{name}: too early");
        let after_halt = CycleAction::Read {
            addr: (0xFF + at - 3) as u16,
        };
        let trace = expect_cycle(system.step_machine_cycle().unwrap());
        // IF itself shows the request in its own M-cycle either way.
        assert_eq!(flags(&system) & request.mask, request.mask, "{name}");
        if request.late() {
            assert_eq!(trace.record.action, CycleAction::Idle, "{name}: late");
            let trace = expect_cycle(system.step_machine_cycle().unwrap());
            assert_eq!(trace.record.action, after_halt, "{name}: late");
        } else {
            assert_eq!(trace.record.action, after_halt, "{name}: early");
        }
    }
}

/// IF when both the entry of `acknowledged`, completed `offset` M-cycles
/// before `request` is made, and the request are over.
fn flags_after_entry(request: &Request, acknowledged: u8, offset: u64) -> u8 {
    let at = request.step();
    let entered = at - offset;
    let mut system = machine(acknowledged, &[(entered - 7, EI)]);
    step(&mut system, entered - 7);
    arm(&mut system, request);
    step(&mut system, 2);
    system.memory.write(0xFF0F, acknowledged);
    for number in entered - 4..=at {
        let trace = expect_cycle(system.step_machine_cycle().unwrap());
        assert_eq!(
            matches!(trace.outcome, CycleOutcome::InterruptEntryComplete { .. }),
            number == entered,
            "{}: step {number}",
            request.name
        );
    }
    flags(&system) & request.mask
}

#[test]
fn an_acknowledge_also_clears_the_same_request_in_the_next_two_dots() {
    for request in &REQUESTS {
        let name = request.name;
        let kept = |offset| flags_after_entry(request, request.mask, offset) != 0;
        assert!(!kept(0), "{name}: in the M-cycle that completes the entry");
        assert_eq!(kept(1), request.late(), "{name}: in the next M-cycle");
        assert!(kept(2), "{name}: in the one after");
    }
}

#[test]
fn an_acknowledge_keeps_other_requests_in_the_next_two_dots() {
    for request in &REQUESTS {
        for offset in 0..=2 {
            let flags = flags_after_entry(request, 16, offset);
            assert_eq!(flags, request.mask, "{}, {offset}", request.name);
        }
    }
}

#[test]
fn a_write_to_if_keeps_a_request_in_the_next_dot() {
    for request in &REQUESTS {
        let mut system = machine(0, &[]);
        step(&mut system, request.step() - 3);
        arm(&mut system, request);
        step(&mut system, 2);
        system.memory.write(0xFF0F, 0);
        step(&mut system, 1);
        assert_eq!(
            flags(&system) & 3 & request.mask,
            request.mask,
            "{}",
            request.name
        );
    }
}
