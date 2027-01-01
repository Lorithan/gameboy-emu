//! #98 G4: the pinned MBC3 real-time clock ROMs (tests/fixtures/mbc3-rtc.json).
//! Run tests/scripts/run-mbc3-rtc.ps1, which checks the hashes first.
//!
//! - Mealybug `mbc3_rtc` reports like the Mooneye ROMs: six result bytes
//!   over serial (G3) with the Fibonacci registers, so it uses the shared
//!   runner. Its nine tests time the clock to within 128 M-cycles.
//! - rtc3test v004 reports on screen. Its menu (A runs the selected suite,
//!   Down moves the cursor) and its results are drawn in the 9C00 tile map;
//!   a result's tiles have 0x40 added for a pass and 0x80 for a failure
//!   (src/main.asm, src/charmap.asm at tag v004). This test drives the joypad
//!   and keeps a shadow copy of 9C00-9FFF from the CPU's own writes, so it
//!   needs no access to VRAM. Its timing tests use 1 and 1.5 ms tolerances.

#[allow(dead_code)]
#[path = "support/rom_runner.rs"]
mod runner;

use std::{env, fs, path::PathBuf, time::Duration};

use gameboy_emu::{
    cpu::CycleAction,
    memory::{Button, Cartridge, CartridgeKind, RamSize},
    system::{MachineStep, System},
};
use runner::{Limits, Outcome};

/// One LCD frame of M-cycles.
const MCYCLES_PER_FRAME: u64 = 17_556;
/// One clock second: 2^20 M-cycles.
const SECOND: u64 = 1 << 20;

fn root() -> PathBuf {
    env::var_os("MBC3_RTC_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-roms"))
}

fn cartridge(relative: &str) -> Cartridge {
    let path = root().join(relative);
    let rom = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Cartridge::from_bytes(&rom).unwrap()
}

// --- Mealybug ------------------------------------------------------------------

#[test]
#[ignore = "Requires the pinned RTC ROMs; run tests/scripts/run-mbc3-rtc.ps1"]
fn mealybug_mbc3_rtc() {
    let path = root().join("mealybug/mbc/mbc3_rtc.gb");
    assert_eq!(
        cartridge("mealybug/mbc/mbc3_rtc.gb").header().kind,
        CartridgeKind::Mbc3 {
            ram: RamSize::Kib32,
            battery: true,
            timer: true,
        }
    );
    // About 13 emulated seconds of delays, plus the report.
    let limits = Limits {
        mcycles: 40 * SECOND,
        wall_time: Duration::from_secs(60),
    };
    let report = runner::run_file(&path, limits).expect("fixture loads");
    println!(
        "Mealybug mbc3_rtc: {:?}, {} M-cycles, packet {:?}, CPU {:?}",
        report.outcome, report.mcycles, report.packet, report.snapshot
    );
    assert!(matches!(report.outcome, Outcome::Passed), "{report:#?}");
}

// --- rtc3test --------------------------------------------------------------------

const MAP: u16 = 0x9C00;

/// The rtc3test character map (src/charmap.asm), without colour.
fn character(tile: u8) -> char {
    match tile {
        0x00..=0x09 => (b'0' + tile) as char,
        0x0A..=0x23 => (b'A' + tile - 0x0A) as char,
        0x24..=0x3D => (b'a' + tile - 0x24) as char,
        0x3E => '.',
        0x3F => ' ',
        0xC0 => '>',
        0xC1 => '*',
        0xC2 => ':',
        0xC3 => '/',
        0xC4 => '-',
        _ => '_', // a blank or unknown tile
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Colour {
    Plain,
    Green,
    Red,
}

/// Splits a map byte into its character and colour. Colours are only added to
/// tiles 00-3F (src/main.asm PrintResult); C0-C4 are the uncoloured symbols.
fn decode(tile: u8) -> (char, Colour) {
    match tile {
        0xC0..=0xC4 => (character(tile), Colour::Plain),
        0x40..=0x7F => (character(tile - 0x40), Colour::Green),
        0x80..=0xBF => (character(tile - 0x80), Colour::Red),
        _ => (character(tile), Colour::Plain),
    }
}

struct Rtc3test {
    system: System,
    /// 9C00-9FFF as the CPU has written it. Nothing else writes there.
    map: [u8; 0x400],
    mcycles: u64,
}

impl Rtc3test {
    fn new() -> Self {
        Self {
            system: System::new(cartridge("rtc3test/v004/rtc3test.gb")),
            map: [0; 0x400],
            mcycles: 0,
        }
    }

    fn step(&mut self) {
        match self.system.step_machine_cycle() {
            Ok(MachineStep::Cycle(trace)) => {
                if let CycleAction::Write { addr, value } = trace.record.action
                    && (MAP..MAP + 0x400).contains(&addr)
                {
                    self.map[usize::from(addr - MAP)] = value;
                }
            }
            Ok(MachineStep::Stopped) => panic!("rtc3test stopped the CPU"),
            Err(error) => panic!("core error: {error}"),
        }
        if let Some(fault) = self.system.cpu_fault() {
            panic!("rtc3test crashed: {fault}");
        }
        self.mcycles += 1;
    }

    fn frames(&mut self, frames: u64) {
        for _ in 0..frames * MCYCLES_PER_FRAME {
            self.step();
        }
    }

    /// Holds a button for 5 frames, then releases it for 5. The ROM reads
    /// the joypad once per frame and waits for a release before a press.
    fn press(&mut self, button: Button) {
        self.system.set_button(button, true);
        self.frames(5);
        self.system.set_button(button, false);
        self.frames(5);
    }

    fn row(&self, row: usize) -> &[u8] {
        &self.map[row * 32..row * 32 + 20]
    }

    fn text(&self, row: usize) -> String {
        self.row(row).iter().map(|&tile| decode(tile).0).collect()
    }

    /// Runs until `text` appears at `row`, `column`, within `limit` M-cycles.
    fn run_until(&mut self, row: usize, column: usize, text: &str, limit: u64) {
        let start = self.mcycles;
        while !self.text(row)[column..].starts_with(text) {
            assert!(
                self.mcycles - start < limit,
                "no {text:?} at row {row} after {limit} M-cycles; screen:\n{}",
                self.screen()
            );
            for _ in 0..MCYCLES_PER_FRAME {
                self.step();
            }
        }
    }

    fn screen(&self) -> String {
        (0..18)
            .map(|row| {
                let colours: String = self
                    .row(row)
                    .iter()
                    .map(|&tile| match decode(tile).1 {
                        Colour::Plain => ' ',
                        Colour::Green => 'g',
                        Colour::Red => 'R',
                    })
                    .collect();
                format!("{:2} |{}|  {}", row, self.text(row), colours)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Runs the suite under the cursor and returns its results screen.
    fn run_suite(&mut self, title: &str) -> String {
        self.press(Button::A);
        self.run_until(17, 6, "* Return", 120 * SECOND);
        let screen = self.screen();
        println!(
            "rtc3test {title} after {} M-cycles:\n{screen}",
            self.mcycles
        );
        assert!(
            self.text(0).contains(title),
            "expected the {title:?} suite:\n{screen}"
        );
        screen
    }

    /// Rows 2-16 hold the results; each test's result is one coloured run.
    fn results(&self) -> (usize, usize) {
        let mut green_rows = 0;
        let mut red_tiles = 0;
        for row in 2..17 {
            let colours: Vec<Colour> = self.row(row).iter().map(|&t| decode(t).1).collect();
            red_tiles += colours.iter().filter(|&&c| c == Colour::Red).count();
            if colours.contains(&Colour::Green) {
                green_rows += 1;
            }
        }
        (green_rows, red_tiles)
    }
}

#[test]
#[ignore = "Requires the pinned RTC ROMs; run tests/scripts/run-mbc3-rtc.ps1"]
fn rtc3test_runs_all_three_suites_with_every_test_passing() {
    let mut rom = Rtc3test::new();
    assert_eq!(
        rom.system.cartridge().header().kind,
        CartridgeKind::Mbc3 {
            ram: RamSize::None,
            battery: true,
            timer: true,
        }
    );
    rom.run_until(0, 2, "MBC3 RTC test ROM", 120 * MCYCLES_PER_FRAME);

    // The cursor stays on the last suite run, so each later suite is one
    // Down press away (src/main.asm keeps B across RunTests).
    let suites = [
        ("Basic tests", 8),
        ("Range tests", 7),
        ("Sub-second writes", 8),
    ];
    let mut failures = Vec::new();
    for (index, (title, tests)) in suites.into_iter().enumerate() {
        if index > 0 {
            rom.press(Button::Down);
        }
        let screen = rom.run_suite(title);
        let (passed, red) = rom.results();
        if passed != tests || red != 0 || screen.contains("N/A") {
            failures.push(format!(
                "{title}: {passed} of {tests} passed, {red} red tiles\n{screen}"
            ));
        }
        rom.press(Button::A); // "* Return"
        rom.run_until(0, 2, "MBC3 RTC test ROM", 120 * MCYCLES_PER_FRAME);
    }
    println!("rtc3test: {} M-cycles in all", rom.mcycles);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
