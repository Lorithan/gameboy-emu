# Compatibility report

What has been checked on this emulator, and what is known not to work.
Measured on 2026-12-10 for version 0.1.0, Windows x64. Each result is as
measured: nothing is rounded up, and failures are listed with the rest.

## Games

**Commercial games**, checked by hand (titles only; no copies are held):

| Game | Result |
| --- | --- |
| Pokémon Red and Blue | Run and save |
| Pokémon Yellow | Runs and saves |
| Pokémon Gold | Runs and saves; its clock keeps time across a pause and a relaunch |

**Free homebrew**, run automatically on every change. Each one is pinned
by its SHA-256 and checked against its own source code:

| Game | Cartridge | Licence |
| --- | --- | --- |
| Max Pirate | No mapper | MIT |
| GB Snake | No mapper | WTFPL |
| Tobu Tobu Girl | MBC1 with battery | MIT (code), CC BY 4.0 (assets) |
| Adjustris | MBC3 with battery | CC0 |
| Renegade Rush | MBC5 with battery | MIT |
| totp-gb | MBC3 with battery and clock | MIT |

## Test ROMs that every change must pass

These suites gate every change. All of them pass.

| Suite | ROMs | Covers |
| --- | ---: | --- |
| Mooneye Test Suite | 71 | CPU instructions and timing, interrupts, HALT, the timer, OAM DMA, PPU timing, serial, MBC1, MBC2, MBC5 |
| Gambatte sound tests | 139 | Every DMG sound test with an exact expected result (3 more are marked inexact, `xout`) |
| Gambatte OAM DMA tests | 379 | What the CPU reads and writes while OAM DMA is running (14 more are known failures) |
| HALT timing tests | 200 | When interrupts wake the CPU from HALT (197 from Gambatte, 2 from GBMicrotest, 1 from wilbertpol's Mooneye fork) |
| Gambatte serial tests | 36 | When a serial transfer's bits and interrupt arrive |
| Gambatte undefined-opcode tests | 10 | The CPU locking up on instructions that don't exist |
| SameSuite | 2 | The APU tests that apply to the DMG |
| dmg-acid2 | 1 | Rendering, matched pixel for pixel |
| Mealybug Tearoom `mbc3_rtc`, rtc3test | 2 | The MBC3 real-time clock (all 23 rtc3test checks) |

## Survey of other test suites

For the first release, 2,366 more test ROMs from ten licensed suites were
run once, and every result recorded. These are ROMs no gate runs yet, for
the original Game Boy only. The [full results](https://github.com/Lorithan/gameboy-emu/blob/v0.1.0/docs/testing/SURVEY.md) list
every ROM.

| Suite | ROMs | Pass | Fail | Refused | Not read |
| --- | ---: | ---: | ---: | ---: | ---: |
| Mooneye Test Suite | 23 | 19 | 4 | 0 | 0 |
| Mooneye Test Suite (wilbertpol) | 42 | 9 | 33 | 0 | 0 |
| Gambatte | 1,738 | 742 | 666 | 326 | 4 |
| GBMicrotest | 513 | 315 | 168 | 1 | 29 |
| Mealybug Tearoom Tests | 24 | 1 | 23 | 0 | 0 |
| AGE test ROMs | 14 | 2 | 12 | 0 | 0 |
| Scribbltests | 8 | 5 | 0 | 0 | 3 |
| little-things-gb | 2 | 1 | 1 | 0 | 0 |
| BullyGB | 1 | 0 | 1 | 0 | 0 |
| Strikethrough | 1 | 0 | 1 | 0 | 0 |
| **Total** | **2,366** | **1,094** | **909** | **327** | **36** |

- **Refused:** 326 Gambatte tests have a header marking them as Game Boy
  Color only, yet also record a result for the original Game Boy. The
  emulator refuses Colour-only games, so they never ran. One GBMicrotest
  ROM has a header that's invalid for its cartridge type.
- **Not read:** these ROMs have no result the survey can read: 29
  GBMicrotest benches that never report, 4 Gambatte tests with no
  readable expectation, and 3 Scribbltests with no reference image.

**Where the failures are.** Every failure has an issue, for work after
this release:

| Area | Failures | Issue |
| --- | ---: | --- |
| Changes in the middle of a line (scrolling, palettes, window, sprites) | 307 | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| OAM DMA timing | 257 | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| LCD status and interrupt timing | 248 | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| HALT, interrupt and timer edge cases | 37 | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| LCD state at power-on and when switched on | 27 | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| Video memory access during drawing | 17 | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| Undefined CPU instructions | 10 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| Serial timing | 4 | [#132](https://github.com/Lorithan/gameboy-emu/issues/132) |
| MBC1 multicart wiring (not supported) | 1 | — |
| BullyGB, which a real Game Boy (DMG-CPU C) also fails | 1 | — |

Most of these are timing details that few games depend on. The largest
group comes from the way the screen is drawn: a whole line at a time, so
a game that changes the scroll, palette or window part-way through a line
shows the change from the next line instead.

## Known limits

- **Original Game Boy only.** No Game Boy Color mode, Super Game Boy
  borders or link cable. Colour-only games are refused.
- **The screen is drawn a line at a time,** with a fixed drawing time per
  line ([#125](https://github.com/Lorithan/gameboy-emu/issues/125)). Some
  edge cases of the window are not modelled: WX 0 and 166, the colour-0
  pixel when the window is off, and its line counter while the background
  is off. The first frame after the LCD is switched on is shown, where
  hardware shows it blank.
- **The boot ROM is skipped.** Games start from the state the boot ROM
  leaves (the DMG-CPU A/B/C state), and the logo is not shown.
- **The OAM corruption bug** is not modelled
  ([#78](https://github.com/Lorithan/gameboy-emu/issues/78)).
- **STOP** is modelled simply: it resets the divider and wakes on a
  selected button press
  ([#64](https://github.com/Lorithan/gameboy-emu/issues/64)).
- **Cartridges left out:** MBC1 multicarts (MBC1M), MBC30 (so the
  Japanese Pokémon Crystal won't run), MBC5 with rumble, and every other
  type. A RAM size of 2 KiB is refused.
- **Cartridge RAM starts as zeros;** real RAM starts with arbitrary
  contents.
- **The real-time clock:**
  - it stops during STOP, where the hardware's crystal keeps running;
  - a relaunch can gain or lose up to about a second;
  - time passing while the emulator is closed comes from the computer's
    clock, so moving that clock backwards gives no catch-up.
- **No save states or fast-forward.**

## How this was measured

- **The gates** are the scripts in `tests/scripts`, each with a manifest
  in `tests/fixtures` that records the source, licence and SHA-256 of
  every ROM.
- **The survey** is `tests/scripts/run-survey.ps1`, documented in
  [AUDIO.md](https://github.com/Lorithan/gameboy-emu/blob/v0.1.0/docs/tasks/AUDIO.md#a13-harness-2026-12-10-115). It runs the gated
  ROMs too, and all 124 pass, which checks that it reads results the way
  the gates do.
- **Not redistributed:** no test ROM or game is held in the repository or
  shipped with the emulator.
