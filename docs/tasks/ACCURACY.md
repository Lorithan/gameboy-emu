# M9: Accuracy

Started 2027-01-01. M9's issues are [#125](https://github.com/Lorithan/gameboy-emu/issues/125)-[#132](https://github.com/Lorithan/gameboy-emu/issues/132), the [compatibility survey](../testing/SURVEY.md)'s failures by area, and [#142](https://github.com/Lorithan/gameboy-emu/issues/142), play's CPU. As in M5-M8, each slice's decisions come first, then a test contract checked against a throwaway reference, then the user's implementation.

## Order (agreed 2027-01-01)

| Step | Issue | Why here |
| ---: | --- | --- |
| 1 | #128 OAM DMA | The largest gain that needs nothing else settled first |
| 2 | #131 undefined opcodes | Small and separate |
| 3 | #129 HALT, interrupts and timer, then #132 serial | Interrupt timing before any PPU constant is tuned against it |
| 4 | #126 STAT/LYC, with #130 VRAM/OAM locks | Sets the line's timing; most of the lock failures follow from it |
| 5 | #127 power-on state | Startup values depend on the line timing |
| 6 | #125 mode 3: its length, then mid-line drawing | The largest change; replaces the line renderer |
| 7 | #142 play's CPU | After #125 has changed the PPU's cost; earlier if the profile blames the APU |

Harness work (assistant), each before the slice that needs it: the hidden ROMs (done, below); the wilbertpol reader, which needs the CPU to fault on `ED`, before #131; #142's speed test, before #125, so there is a baseline.

## Survey baseline (2027-01-01)

The core is unchanged since 0.1.0. Two harness changes move the counts:

- **The 326 refused Gambatte ROMs now run.** Their header says Colour-only, which the emulator refuses and a DMG ignores. The harness clears the flag in memory and corrects the header checksum. 147 pass and 179 fail.
- **Two GBMicrotest DMA ROMs are not failures.** `dma_basic` and `400-dma` copy their routine over FF82 and never report, so the harness had read code as a result. They are now "not read".

| | Pass | Fail | Refused | Not read |
| --- | ---: | ---: | ---: | ---: |
| 2026-12-10 | 1,094 | 909 | 327 | 36 |
| 2027-01-01 | 1,241 | 1,086 | 1 | 38 |

All 124 gated ROMs still pass. The new failures: 112 `window` (#125), 45 `tima` (#129) and 22 `oamdma` (#128). SURVEY.md and COMPATIBILITY.md keep the 2026-12-10 results until M9's closing survey.

## How the issues depend on each other (experiments, 2027-01-01)

Rough one- or two-line changes in scratch worktrees, each run against the whole survey. They are evidence about causes, not designs.

| Change | Fixed | Broken |
| --- | ---: | --- |
| STAT's mode-2 interrupt 4 dots earlier | 54 | 12, of them 4 gated |
| HALT wakes one M-cycle later | 67 | 17, of them 7 gated |
| Both | 120 | 16, of them 3 gated |
| Mode 3 longer by SCX mod 8 | 68 | 28, none gated |
| DMA bus conflicts | 233 | 0 |

- **#129 sits under the PPU issues.** The later wake fixes all 45 hidden timer ROMs and 21 of #129's 37, but breaks ROMs that mostly wake on VBlank or LYC. Where in the M-cycle a request arrives probably matters; not yet proven.
- **#130 mostly follows #126.** The earlier STAT interrupt fixes 10 of its 17 with the locks untouched.

## #128 decisions (proposed 2027-01-01, not agreed)

**What is wrong.** While a transfer runs, the DMA unit drives the address bus, so a CPU access to the same bus cannot reach its target. We let it through ([OAM_DMA.md](OAM_DMA.md) rule 7, a simplification agreed for M4). 277 ROMs fail: 255 of the survey's 257, and 22 hidden.

**Sources.**
- Gambatte's `oamdma` ROMs, whose names carry results for a DMG (`dmg08`).
- [Gambatte's memory.cpp](https://github.com/pokemon-speedrunning/gambatte-core/blob/master/libgambatte/src/memory.cpp).
- [SameBoy's memory.c](https://github.com/LIJI32/SameBoy/blob/master/Core/memory.c).
- [Pan Docs](https://gbdev.io/pandocs/OAM_DMA_Transfer.html), which says only that the CPU can use HRAM alone.

Gambatte and SameBoy agree on which accesses conflict and what a read returns. They differ on writes with a ROM, SRAM or VRAM source. The ROMs agree with Gambatte's rule there, so decision 3 follows it.

1. **Two buses.** VRAM (8000-9FFF) is one. Everything else below FE00 is the other: ROM, cartridge RAM, WRAM and its echo. A CPU access conflicts when a transfer is active and its source is on the same bus. HRAM, I/O and IE never conflict. CPU access to FE00-FE9F stays as it is: reads FF, writes ignored.
2. **A conflicting read returns the byte DMA copies in that M-cycle.** This covers every CPU read, including opcode fetches and stack pops.
3. **A conflicting write never reaches its target,** mapper registers included. It changes the OAM byte being copied instead: the CPU's value replaces it, or is ANDed with it when the source is WRAM (pages C0-FF).
4. **A restart switches the source page at once.** When FF46 is written during a transfer, the old transfer still runs through M1, as now, but from the new page. One ROM (`srcchange0000_busyinc`) shows it; this is the least-evidenced decision.
5. **FEA0-FEFF reads 00 when OAM is accessible, and FF when a transfer or the PPU blocks OAM.** Today it always reads FF. This is needed by 26 of the ROMs. **It changes an agreed decision:** [#78](https://github.com/Lorithan/gameboy-emu/issues/78) says this read and the OAM corruption bug should land together. Proposed: the read moves here, and the corruption bug stays in #78.
6. **DMA during HALT moves to #129.** Two ROMs show the transfer pausing while the CPU is halted; today it runs on (OAM_DMA.md rule 8). Pausing it in the experiment came within two bytes of the right answer without passing. The rest depends on exactly when HALT starts and ends, which #129 settles.
7. **Ownership (proposal).** `Bus` keeps the DMA state and decides conflicts, since it alone sees both the CPU's address and the source. The check costs nothing unless a transfer is active. `Ppu` needs no knowledge of DMA; it only has to let `Bus` ask whether OAM is blocked. DMA's own source read keeps its separate path.

### Expected result

Decisions 1-5 together, in the experiment: **260 of the 277 pass, and nothing in the survey breaks.** By decision: 233 from 1-3, 1 from 4 and 26 from 5. The other 17:

| ROMs | Cause | Goes to |
| ---: | --- | --- |
| 8 | `late_sp*`: sprites lengthening mode 3 | #125 |
| 2 | `oamdma_late_halt_stat_*`: one passes with a later HALT wake, the other expects a longer mode 3 | #129, #125 |
| 2 | `oamdmasrc80_halt_*`: DMA during HALT (decision 6) | #129 |
| 1 | `busyint0002`: an interrupt during a transfer, off by one byte. The cause is not established; interrupt timing is suspected. | #129 |
| 4 | `srcFE00_*`: need WRAM to hold FF at DE00 at power-on, while five passing ROMs need 00 at DF00 | Out of scope: RAM starts as zeros |

### Done when

- **Local tests** cover each decision at every M-cycle of a transfer, for each source region against each CPU region, for reads, writes, fetches and stack accesses. The M4 test that pins "no bus conflicts" is replaced, and those that pin FEA0-FEFF as always FF are updated. Deliberate breaks are caught.
- **A new gate** pins the Gambatte `oamdma` ROMs by SHA-256: 376 of the 393 must pass, and the 17 above are listed with their reasons.
- **The survey** shows exactly those 260 changes and no result worse.
- **Existing gates** pass, including Mooneye's OAM DMA ROMs; so do the full test suite in debug and release, fmt and strict Clippy.
- **Games:** the pinned homebrew passes, and the user plays Pokémon for a few minutes with sprites correct. Games start DMA from HRAM, so nothing should look different.
- **Docs:** DEVICES.md, OAM_DMA.md and #78 match the new behaviour.
