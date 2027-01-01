//! Shared by the ROM runners that read results from the CPU or the screen:
//! the `LD B,B` breakpoint, and Gambatte's on-screen hex digits.

use gameboy_emu::{
    cpu::CycleOutcome,
    system::CycleTrace,
    video::{Frame, Shade},
};

/// Spots the CPU executing `LD B,B` (40), the breakpoint many suites end on.
/// This core reads an opcode in the first M-cycle of its instruction, and
/// LD B,B takes one M-cycle: so it is a read of 40 that completes an
/// instruction in the M-cycle right after another instruction completed.
/// An operand of 40 (as in LD A,40) completes an instruction too, but never
/// right after another one.
pub struct Breakpoint {
    after_instruction: bool,
}

impl Breakpoint {
    pub fn new() -> Self {
        Self {
            after_instruction: true,
        }
    }

    /// Whether this M-cycle executed `LD B,B`. Feed it every cycle in order.
    pub fn hit(&mut self, trace: &CycleTrace) -> bool {
        let completes = matches!(trace.outcome, CycleOutcome::InstructionComplete);
        let ld_b_b = self.after_instruction && completes && trace.record.read_value == Some(0x40);
        self.after_instruction = matches!(
            trace.outcome,
            CycleOutcome::InstructionComplete | CycleOutcome::InterruptEntryComplete { .. }
        );
        ld_b_b
    }
}

/// The digits a Gambatte test expects on DMG, from its file name: the hex
/// digits after `dmg08_out`, or after `dmg08_cgb04c_out` when both models
/// expect the same. `None` for audio tests and tests with no DMG result.
pub fn expected_digits(name: &str) -> Option<String> {
    let start = ["dmg08_out", "dmg08_cgb04c_out"]
        .iter()
        .find_map(|marker| name.find(marker).map(|at| at + marker.len()))?;
    if name[start..].starts_with("audio") {
        return None;
    }
    let digits: String = name[start..]
        .chars()
        .take_while(char::is_ascii_hexdigit)
        .collect();
    if digits.is_empty() {
        return None;
    }
    Some(digits.to_ascii_uppercase())
}

/// The sixteen 8x8 digit glyphs (0-F) each Gambatte ROM copies to VRAM from
/// 7A00, as 2bpp tiles whose two planes are equal. They are read from the ROM
/// under test, so no glyph data is held here. An all-zero glyph (some ROMs
/// carry only 0-7) never matches.
pub fn glyphs(rom: &[u8]) -> [[u8; 8]; 16] {
    let mut glyphs = [[0; 8]; 16];
    for (digit, glyph) in glyphs.iter_mut().enumerate() {
        for (row, bits) in glyph.iter_mut().enumerate() {
            *bits = rom[0x7A00 + digit * 16 + row * 2];
        }
    }
    glyphs
}

/// Reads hex digits from the top-left of the frame, one per 8x8 cell, until a
/// cell matches no glyph. A set bit must be black and a clear bit white, as in
/// Gambatte's own runner; any grey pixel makes a cell match nothing.
pub fn read_digits(pixel: impl Fn(usize, usize) -> Shade, glyphs: &[[u8; 8]; 16]) -> String {
    let mut digits = String::new();
    for cell in 0..Frame::WIDTH / 8 {
        let found = glyphs.iter().position(|glyph| {
            glyph.iter().any(|&row| row != 0)
                && (0..8).all(|y| {
                    (0..8).all(|x| {
                        let want = if glyph[y] & (0x80 >> x) != 0 {
                            Shade::Black
                        } else {
                            Shade::White
                        };
                        pixel(cell * 8 + x, y) == want
                    })
                })
        });
        match found {
            Some(digit) => digits.push_str(&format!("{digit:X}")),
            None => break,
        }
    }
    digits
}

/// Gambatte's runner forces DMG mode, and a DMG ignores the CGB flag. The
/// emulator refuses a Colour-only flag (C0), so clear it in memory and fix
/// the header checksum, which nothing else in these ROMs reads.
#[allow(dead_code)] // The sound gate shares this module and needs no change.
pub fn clear_colour_only(rom: &mut [u8]) {
    if rom[0x0143] & 0xC0 == 0xC0 {
        rom[0x0143] = 0x80;
        rom[0x014D] = rom[0x0134..0x014D]
            .iter()
            .fold(0u8, |sum, byte| sum.wrapping_sub(*byte).wrapping_sub(1));
    }
}
