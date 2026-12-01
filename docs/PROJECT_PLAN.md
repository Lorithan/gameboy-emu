# Project plan

Updated 2026-11-29. [Documentation index](README.md).

## Current position

M1 cartridge/memory, M2 functional CPU execution/cleanup and **M3 timers/interrupts are complete for their declared DMG scope**. The [M3 gate review](M3_COMPLETION_REVIEW.md) retains its f0d38ef evidence. M4 now has [video-memory storage #71](DEVICES.md#video-memory-foundation), [eight passive LCD data registers #72](DEVICES.md#passive-lcd-data-registers), [LCDC with an internal dot clock #74](DEVICES.md#lcdc-and-internal-dot-clock), [live LY/STAT readback #75](DEVICES.md#live-ly-and-stat-readback) and [STAT/VBlank interrupts #76](DEVICES.md#stat-and-vblank-interrupts), [VRAM/OAM access restrictions #77](DEVICES.md#vram-and-oam-access-restrictions), [OAM DMA #80](DEVICES.md#oam-dma) and [frame output with the background, window and objects #81-#83](DEVICES.md#frame-output-and-background). PPU timing calibration [#73](tasks/PPU_CALIBRATION.md) is complete (2026-11-21): ten pinned Mooneye PPU ROMs pass, and the D4 gate record lists which decisions they calibrate and which remain provisional M4 limits. Latest fixture-inclusive regression, 2026-11-22 after #84: **611 passed, zero failed** (446 unit, 165 integration), including 43 gated external fixtures (ten PPU, five OAM DMA, dmg-acid2); formatting and strict Clippy pass. The background, window and objects render into a published frame, and dmg-acid2 matches its reference image exactly. See [testing](TESTING.md).

[#80 OAM DMA](tasks/OAM_DMA.md) is complete (2026-11-21): the five ROM-only Mooneye DMA ROMs pass; sources-GS needs MBC5 and is reproduced locally. **Next: [rendering into a framebuffer](tasks/RENDERING.md)** (background, window and sprites; no window or SDL3 yet): decisions agreed 2026-11-21; slices R1-R4 are #81-#84. Rendering is complete (2026-11-22): R1-R3 and the dmg-acid2 fixture (R4). **Next: the [desktop frontend](tasks/FRONTEND.md).** SDL3 and the workspace split are agreed (2026-11-22); the layout, behaviour, two-phase pacing and static linking are agreed too; slices F1-F4 are [#85](https://github.com/Lorithan/gameboy-emu/issues/85)-[#88](https://github.com/Lorithan/gameboy-emu/issues/88), F1 (workspace split) and F2 (SDL3 window and timer pacing) are complete (2026-11-22): dmg-acid2 runs in a window at 59.73 frames per second. F3 keyboard input ([#87](https://github.com/Lorithan/gameboy-emu/issues/87)) is implemented, and F4 ([#88](https://github.com/Lorithan/gameboy-emu/issues/88)) has pinned MaxPirate and GB Snake as the demo ROMs. F3 and F4 are complete (2026-11-23): the user played MaxPirate and GB Snake with no problems. F5, opening a ROM from the window ([#89](https://github.com/Lorithan/gameboy-emu/issues/89)), was added to M4 on 2026-11-23 and is complete (2026-11-26). **M4 is closed ([review](M4_COMPLETION_REVIEW.md)); #78 was moved out of M4 as a deferred, non-blocking limit. Next: M5, MBC1 and applicable persistent RAM.** The [contract](tasks/MBC1.md) was agreed on 2026-11-26; slices C1-C4 are [#90](https://github.com/Lorithan/gameboy-emu/issues/90)-[#93](https://github.com/Lorithan/gameboy-emu/issues/93). C1, header parsing, is complete (2026-11-27). C2, the MBC1 mapper, is complete (2026-11-28): all twelve Mooneye MBC1 ROMs pass. C3, saves ([#92](https://github.com/Lorithan/gameboy-emu/issues/92)), is complete (2026-11-29): a Tobu Tobu Girl save survives quitting and relaunching. C4 ([#93](https://github.com/Lorithan/gameboy-emu/issues/93)) is done: Tobu Tobu Girl smoke tests checked against the game's source. **M5 is closed ([review](M5_COMPLETION_REVIEW.md), 2026-11-29). Next: M6, common mappers (MBC3, MBC5, maybe MBC2), starting with its architecture and contract; then M7, audio and the first release.** The M6 [architecture, test sources and slices G1-G7](tasks/MAPPERS.md) were agreed on 2026-11-29 (all eight decisions as recommended; the clock is kept in step with wall time by the frontend, and the save footer is hand-encoded). Slices G1-G7 are [#95](https://github.com/Lorithan/gameboy-emu/issues/95)-[#101](https://github.com/Lorithan/gameboy-emu/issues/101) in milestone #8. The [G1 test contract](tasks/MAPPERS.md#g1-test-contract-proposed-2026-11-29-95) was proposed on 2026-11-29: its tests were validated against a scratch reference (28 of 28 deliberate breaks caught). The MBC3 mapper is implemented and verified (2026-11-29: 751 passed, identical fixture counts); The user's Pokémon save check passed (a battle, then a save reloaded after relaunch); Adjustris (MBC3+RAM+BATTERY, CC0) is pinned with three smoke tests checked against its source, and **G1 is complete** (754 passed). The G2 (MBC5) test contract is proposed (2026-12-01): 16 tests and nine pinned Mooneye ROMs, validated against a scratch reference (706 passed, 29 of 29 breaks caught). **Next: the user implements G2 ([#96](https://github.com/Lorithan/gameboy-emu/issues/96)).** lcdon_write_timing-GS runs with its own 1,200,000 M-cycle cap. [#78](https://github.com/Lorithan/gameboy-emu/issues/78) tracks the deferred OAM corruption bug and FEA0-FEFF reads.

The 2026-11-20 gate change splits the former #73 gate into four slices:

- [#75 slice A](https://github.com/Lorithan/gameboy-emu/issues/75): live LY/STAT readback, complete.
- [#76 slice B](https://github.com/Lorithan/gameboy-emu/issues/76): STAT/VBlank interrupts, complete.
- [#77 slice C](https://github.com/Lorithan/gameboy-emu/issues/77): VRAM/OAM access restrictions, complete.
- [#73 slice D](https://github.com/Lorithan/gameboy-emu/issues/73): calibration against audited Mooneye PPU ROMs, complete within the [agreed limits](tasks/PPU_CALIBRATION.md#m4-limits-carried-forward-agreed-2026-11-21).

Mooneye's LY-wait timeouts are silent, so every later PPU checkpoint must keep recording per-fixture M-cycle counts. div_write now has about 100,000 M-cycles of margin under the 1,000,000 cap. Rendering and frame publication remain separate. Agree demo/frontend scope ([frontend](tasks/FRONTEND.md)) before SDL3 work. #64 physical STOP and #52 DAA remain separate.

Separate nonblocking follow-ups:

- [#52 external DAA ROM](https://github.com/Lorithan/gameboy-emu/issues/52) is unrun; local DAA tests do not satisfy it.
- [#64 physical STOP assessment](https://github.com/Lorithan/gameboy-emu/issues/64) retains revision/startup/edge/glitch limits. Deterministic STOP integration #44 is complete.
- [#1 core contract](https://github.com/Lorithan/gameboy-emu/issues/1) retains staged device timing/startup decisions. [Architecture](CORE_ARCHITECTURE.md) records implemented boundaries.

## Scope and working agreement

Build an explainable DMG emulator in Rust, initially headless. Planned first release: desktop SDL3 frontend, keyboard input, audio, and ROM-only, MBC1, MBC3 and MBC5 cartridges (MBC2 if M6 includes it), with a web frontend possible later. SDL3/native dependencies wait until M4 and live only in frontend crates of a Cargo workspace (agreed 2026-11-22, [frontend](tasks/FRONTEND.md)); audio follows in M7 (renumbered from M6 on 2026-11-29, when the common mappers became M6). Host resources/pacing remain outside the core. CGB (a candidate after the first release), GBA, link cable, rarer mappers (MMM01, HuC1/HuC3, MBC6/MBC7, camera, TAMA5), save states and speculative multi-system abstractions are outside current release scope. Authentic boot-ROM execution is deferred; current startup explicitly skips boot.

The user writes application code. The assistant leads architecture/planning, issues/docs, review and automated tests/minimal test wiring. Define interfaces, invariants and acceptance evidence before implementation; prefer concrete types/simple ownership. Commit reviewed checkpoints, push and verify remote HEAD; never force-push divergent work without authorization. [AGENTS.md](../AGENTS.md) is the working agreement.

## Milestones

| Milestone | Scope | Gate / position |
| --- | --- | --- |
| M0: Foundation | Architecture, scope, timing, tests, repository | Broad decisions agreed; staged device timing/startup remains under #1 |
| M1: Cartridge/memory | ROM-only loading, headers, initial mapping | Complete within documented limits |
| M2: CPU | Registers, instructions, flags, control flow, stepping | Complete: 500 legal encodings, focused tests and five selected real ROM passes |
| M3: Timers/interrupts | Programmable timer and clock/interrupt integration | Complete within [reviewed scope](M3_COMPLETION_REVIEW.md): local timing/interrupt checks and thirteen audited timer ROM passes |
| M4: Video/controls | PPU, DMA, framebuffer, desktop input | Complete within [reviewed scope](M4_COMPLETION_REVIEW.md): dmg-acid2, PPU/DMA/input checks, MaxPirate demo and a launchable SDL3 frontend |
| M5: Cartridge compatibility | MBC1, applicable persistent RAM | Complete within [reviewed scope](M5_COMPLETION_REVIEW.md): 12 Mooneye MBC1 ROMs, save/load checks and Tobu Tobu Girl with a save surviving a relaunch |
| M6: Common mappers | MBC3 (real-time clock last), MBC5, maybe MBC2 | Banking against independent models and pinned test ROMs, battery saves through the M5 path, selected software |
| M7: Audio/release | DMG channels, playback/pacing, usability, first release | Repeatable audio checks, listening review, regression and honest compatibility report |
| Later (candidate) | Game Boy Color | Not planned yet; after the first release |

Milestones express dependency order, not deadlines. Split work into small issues; demonstrated defects can reopen gates. Raw opcode counts and timeouts do not establish hardware accuracy.

## Documentation and validation

Keep current contracts/limits in guides, active proposals in `docs/tasks`, fixture provenance/results in `docs/testing`. Completed specs and superseded checkpoint narratives live in Git history and closed [issues](https://github.com/Lorithan/gameboy-emu/issues). Update current sections in place instead of prepending progress logs.

Preserve independent result/flag/memory/trace/retry/fault/budget oracles. Before fixtures, record source/revision, artifact hashes, component licenses, prerequisites, reporting, finite limits and expected outcomes. Keep ROM binaries ignored. Report exactly what ran; ignored/empty runs are not passes. See [TESTING.md](TESTING.md).
