# M5 completion review

**Closed 2026-11-29.** Proposed at [fbf2ae9](https://github.com/Lorithan/gameboy-emu/commit/fbf2ae9) and accepted by the user the same day. M5 meets its declared gate: "Bank/mode/boundary tests, save/load checks, selected supported software" ([plan](PROJECT_PLAN.md)). C1-C3 ([#90](https://github.com/Lorithan/gameboy-emu/issues/90)-[#92](https://github.com/Lorithan/gameboy-emu/issues/92)) are closed. C4 ([#93](https://github.com/Lorithan/gameboy-emu/issues/93)) closed with this review.

## Gate evidence

| Gate | Evidence |
| --- | --- |
| Header parsing (C1, #90) | `Header::parse` checks the type, the ROM and RAM codes, their combination, the CGB flag, the title and the checksum. There are 32 local tests. Against a throwaway reference, 23 of 24 deliberate breaks fail at least one test, and the survivor is the unspecified CGB case ([result](tasks/MBC1.md#c1-result-complete-2026-11-27)). |
| Bank, mode and boundary tests (C2, #91) | The MBC1 mapper is owned by the cartridge, with Bus and OAM DMA delegation. Nine mapper tests run against an independent model: every register value, both modes, every ROM size, 31 combinations with random access. Three Bus/DMA tests cover the delegation. Of 30 deliberate breaks, 29 fail at least one test, and the survivor is equivalent. All **twelve Mooneye MBC1 ROMs** pass through a hash-checked script ([result](tasks/MBC1.md#c2-result-complete-2026-11-28)). |
| Save and load checks (C3, #92) | **Core:** `has_battery`, `ram`, `load_ram` with an exact size and `RamLengthError`, and `ram_writes`. There are 13 tests, and all 18 deliberate breaks fail at least one. **Frontend:** a `.sav` next to the ROM, written through a temporary file and a rename; a wrong-size or unreadable save is never loaded or overwritten; saves happen 2 s after the last write (at most 10 s after the first unsaved one) and at every session end, with a failed write retried after 10 s; notices appear in the window; the header title shows in the window title. There are 23 tests; 27 of 28 deliberate breaks fail at least one, and the survivor is equivalent ([result](tasks/MBC1.md#c3-result-complete-2026-11-29)). |
| Selected supported software (C4, #93) | **Tobu Tobu Girl** is MBC1+RAM+BATTERY with a 256 KiB ROM and 8 KiB RAM, under MIT and CC BY 4.0. It's pinned by hash with its licence and README ([manifest](../tests/fixtures/mbc1-software.json)). Three headless smoke tests check it against the game's own source, which is independent of this emulator: a fresh boot leaves exactly `initRAM`'s save layout after exactly 73 writes; an existing save is kept with zero writes; and pressing Start shows pictures that identical runs without input never show. Removing the presses makes that last test fail. **The user played it, cleared a level, and the save survived quitting and relaunching.** |

**Regression at the proposal (2026-11-29):**
- **Tests.** `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **735, zero failed, zero ignored** (664 core, 71 frontend).
- **Lint.** `cargo fmt --all --check` and workspace-wide strict Clippy pass with no warnings.
- **Fixture scripts.** All ten pass: Mooneye reg-f, CPU subset, timer, PPU, CPU interrupts, OAM DMA and MBC1, dmg-acid2, the demo ROMs, and the new run-mbc1-software.ps1.
- **Unchanged behaviour.** At C2, every earlier Mooneye M-cycle count, the demo ROM frame counts and dmg-acid2's breakpoint were compared line by line with `32ab940`, and all were identical. C3 and C4 changed no timing code (the cartridge write count and the frontend), and the scripts still pass. The counts were not re-compared after C2.

## Remaining limits and separate work

- **Mappers.** Only ROM-only and MBC1 cartridges (types `00`-`03`) are accepted; everything else is rejected with its type code.
  - MBC1M multicarts are out of scope (decision 1), and Mooneye's `multicart_rom_8Mb` is not run.
  - RAM size code `01` (2 KiB) is rejected (decision 2).
- **The user's goal is Pokémon.** Red, Blue and Yellow need **MBC3**, and Gold and Silver add its real-time clock. MBC3 battery saves would reuse the C3 save path unchanged, because it works on `Cartridge` rather than on a particular mapper.
- **RAM starts as zeros** (decision 3). Real SRAM starts with arbitrary contents.
- **Saves:**
  - They live next to the ROM (decision 4). In a read-only folder each save fails, with a notice and a retry.
  - One case wasn't shown by hand: Esc, or reopening the same ROM, with progress unsaved for less than 2 s. It relies on saving before loading, and on a second save writing nothing, which tests cover.
  - There are no save states. Real-time clock data would need an extended save format with MBC3.
- **Software.** One MBC1 game is pinned. Porklike, PostBot, JP and Domination remain candidates if more coverage is wanted.
- **Carried over from M4:**
  - the scanline renderer and the unmodelled DMG quirks;
  - [#78](https://github.com/Lorithan/gameboy-emu/issues/78), the OAM corruption bug and FEA0-FEFF reads;
  - no APU, which is now M7;
  - skipping the boot ROM;
  - the M3 limits.

## Next

M5 is closed. Agreed 2026-11-29: **M6, common mappers** (MBC3, MBC5, maybe MBC2) comes next, then **M7, audio and the first release**. Game Boy Color is a candidate after the release.
