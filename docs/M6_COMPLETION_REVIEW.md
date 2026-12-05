# M6 completion review

**Accepted 2026-12-05** by the user. M6's declared gate is "banking against independent models and pinned test ROMs, battery saves through the M5 path, selected software" ([plan](PROJECT_PLAN.md), [contract](tasks/MAPPERS.md)). G1-G6 ([#95](https://github.com/Lorithan/gameboy-emu/issues/95)-[#100](https://github.com/Lorithan/gameboy-emu/issues/100), [#102](https://github.com/Lorithan/gameboy-emu/issues/102)) are closed. G7 ([#101](https://github.com/Lorithan/gameboy-emu/issues/101)) closes with this review, and M6 is closed.

The user's goal for M6 was to play Pokémon. The user checked one game on each mapper the series uses: Red or Blue on MBC3, Yellow on MBC5, and Gold on MBC3 with the clock. Each saved and reloaded after a relaunch, and Gold's clock kept time across a pause and a relaunch.

## Gate evidence

Every slice's tests were written first and checked against a throwaway reference in a scratch worktree, with deliberate breaks. The user then implemented against them.

| Gate | Evidence |
| --- | --- |
| **MBC3 banking** (G1, #95) | Types `11`-`13`. An independent model covers every ROMB value for every ROM size, the RAM banks, the select byte and random access. All 28 deliberate breaks fail a test. No Mooneye MBC3 suite exists ([result](tasks/MAPPERS.md#g1-mapper-result-2026-11-29)). |
| **MBC5 banking** (G2, #96) | Types `19`-`1B`, ROMs up to 8 MiB and RAM up to 128 KiB. An independent model covers the 9-bit ROM bank, bank 0, the 4-bit RAMB and gb-ctr's exact-`0A` RAMG (decision 4); all 29 breaks fail a test. **Eight Mooneye MBC5 ROMs** pass, and so does `sources-GS`, the OAM DMA ROM M4 had to leave out ([result](tasks/MAPPERS.md#g2-mapper-result-2026-12-01)). |
| **Serial, for the clock's ROMs** (G3, #97) | SB and SC, internal-clock transfers aligned to the timer counter. All 22 breaks fail a test, and Mooneye **`boot_sclk_align`** passes. Mooneye's own reporting now goes through serial, which is why every Mooneye count grew by exactly 1,523 M-cycles ([result](tasks/MAPPERS.md#g3-result-2026-12-01)). |
| **The real-time clock** (G4, #98; G4b, #102) | Types `0F` and `10`. The clock ticks with emulated time (2^20 M-cycles per second); latching, halting, out-of-range values and the day carry are covered. All 32 G4 breaks fail a test. **Mealybug `mbc3_rtc`** and all 23 results of **rtc3test** pass. G4b adds the public clock API, advancing by any number of seconds in bounded time, and the 48-byte save footer that other emulators use; all 34 breaks fail a test ([G4](tasks/MAPPERS.md#g4-result-2026-12-02), [G4b](tasks/MAPPERS.md#g4b-result-2026-12-03)). |
| **Battery saves through the M5 path** (G1, G2, G5, G6) | MBC3, MBC5 and MBC2 saves use the C3 path unchanged, and a frontend test for each mapper shows it. Clock cartridges append the footer: 48 bytes written, 48, 44 or none read, any other length refused and kept. A wall-clock sync keeps the clock in step while paused and across relaunches. 34 of 35 G5 breaks fail a test; the one missed was checked at review ([result](tasks/MAPPERS.md#g5-result-2026-12-05)). |
| **MBC2** (G6, #100) | Types `05` and `06`, with 512 four-bit cells. An independent model covers address bit 8 choosing the register, the 0-to-1 rule before the ROM mask, the 0x200 echo and nibble loads. All 30 breaks fail a test, and **all seven Mooneye MBC2 ROMs** pass ([result](tasks/MAPPERS.md#g6-result-2026-12-05)). |
| **Selected software** (G1, G2, G7) | Each is hash-pinned with its licence and README, with headless smoke tests whose expectations come from the game's own source. **Adjustris** (MBC3+RAM+BATTERY, CC0): three tests. **Renegade Rush** (MBC5+RAM+BATTERY, MIT): four tests. **totp-gb** (MBC3+TIMER+RAM+BATTERY, MIT): seven tests. The codes it shows, read from the frame, match the author's table or an RFC 6238 TOTP for clocks across every register, a running clock, halting, `advance_clock` and the day carry; all 8 core clock breaks fail a test ([G7](tasks/MAPPERS.md#g7-software-2026-12-05-101)). |
| **Play-throughs** (manual) | The user's own Pokémon Red or Blue (G1) and Yellow (G2) saved and reloaded after a relaunch; Gold's clock kept time across a pause and a relaunch (G5). These were short checks, not full play-throughs, and nothing from the user's copies is in the repository. totp-gb's codes matched a phone authenticator and an RFC 6238 script, before and after a relaunch (2026-12-05), once its clock was set to UTC rather than local time. |

## Regression at the proposal (2026-12-05)

- **Tests.** `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **898, zero failed, zero ignored**. Without fixtures, 805 pass and 93 are ignored. At M5's close, it was 735 with fixtures.
- **Lint.** `cargo fmt --all --check` and workspace-wide strict Clippy pass with no warnings.
- **Fixture scripts.** All seventeen pass. M6 added seven of them: Mooneye serial, MBC5 and MBC2; the MBC3, MBC5 and MBC3 clock software; and the clock's test ROMs (Mealybug and rtc3test).
- **Unchanged behaviour against `52e6299`,** the commit before M6:
  - All 54 Mooneye ROMs that existed then still pass, and every count is exactly 1,523 M-cycles higher. That is G3's serial reporting, and nothing else moved them. A single-threaded run of the runner was used for the comparison, because the scripts' parallel output can cut lines.
  - dmg-acid2's breakpoint, M-cycles and frames, the demo ROMs' output and Tobu Tobu Girl's smoke tests are identical.

## Remaining limits and separate work

- **Mappers left out:** MBC1M multicarts (M5 decision 1), MBC30 (decision 5, so Japanese Pokémon Crystal won't run), rumble MBC5 (`1C`-`1E`, decision 7), and everything else. RAM code `01` (2 KiB) is rejected (M5 decision 2).
- **The clock:**
  - It runs on emulated time, so it stops during STOP, while real hardware's crystal keeps running. The frontend's sync covers lost time outside tests.
  - A relaunch can gain or lose up to about a second, because the footer holds whole seconds and the sub-second phase isn't saved.
  - Between sessions, the catch-up depends on the host clock. A clock moved backwards gives no catch-up.
- **Software coverage:**
  - All three pinned games are small (32-64 KiB), so ROM banking at large sizes rests on the independent models, the Mooneye ROMs and the Pokémon checks.
  - Multiple RAM banks (MBC3, MBC5) rest on the models alone.
  - No MBC2 software exists (decision 1).
- **Speed of the full regression:** the debug `--include-ignored` run now spends over a minute on the totp-gb tests. The scripts run them in release, in about 10 s.
- **Carried from M5 and earlier:**
  - RAM starts as zeros;
  - saves live next to the ROM, and there are no save states;
  - the scanline renderer and the unmodelled DMG quirks;
  - [#78](https://github.com/Lorithan/gameboy-emu/issues/78), the OAM corruption bug and FEA0-FEFF reads;
  - no APU, which is M7;
  - skipping the boot ROM;
  - the M3 limits.

## Next

M6 is closed. **M7, audio and the first release**, is next. Game Boy Color remains a candidate after the release.
