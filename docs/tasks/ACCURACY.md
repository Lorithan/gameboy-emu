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

## #128 decisions (agreed 2027-01-01)

**The user agreed all seven as proposed,** including the #78 split in decision 5.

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
5. **FEA0-FEFF reads 00 when OAM is accessible, and FF when a transfer or the PPU blocks OAM.** Today it always reads FF. This is needed by 26 of the ROMs. **It changes an earlier decision:** [#78](https://github.com/Lorithan/gameboy-emu/issues/78) had this read and the OAM corruption bug landing together. The read moves here, and the corruption bug stays in #78.
6. **DMA during HALT moves to #129.** Two ROMs show the transfer pausing while the CPU is halted; today it runs on (OAM_DMA.md rule 8). Pausing it in the experiment came within two bytes of the right answer without passing. The rest depends on exactly when HALT starts and ends, which #129 settles.
7. **Ownership.** `Bus` keeps the DMA state and decides conflicts, since it alone sees both the CPU's address and the source. The check costs nothing unless a transfer is active. `Ppu` needs no knowledge of DMA; it only has to let `Bus` ask whether OAM is blocked. DMA's own source read keeps its separate path.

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

## #128 test contract (agreed 2027-01-01)

Everything is tested through `Bus` and `System` as they are, so the implementation needs no particular names or new public interface.

**Timing, as in [OAM_DMA.md](OAM_DMA.md).** The FF46 write is M0. The transfer is active for the CPU accesses of M2 to M161, and the access at Mk conflicts with byte k-2.

**New tests: 11**, in two files committed unwired.

`src/memory/tests/oam_dma_conflicts.rs` (7), on a 64 KiB MBC1 cartridge with RAM:

- reads: twelve source pages against fourteen CPU addresses at every M-cycle;
- the bus edges, over the whole address space;
- writes: each source against each RAM region at every M-cycle, checking OAM, the target and its neighbours;
- mapper registers: bank switches and RAM disables are lost, except during a transfer from VRAM;
- everything off the bus matches a `Bus` with no transfer, with the LCD on and off (this replaces the M4 test);
- a restart: the last byte of the old transfer comes from the new page, and holds the new page's bus;
- FEA0-FEFF: FF exactly from M2 to M161 with the LCD off, and writes ignored.

`src/system/tests/oam_dma_conflicts.rs` (4):

- ROM code executes the 160 copied bytes during a WRAM transfer;
- ROM code is undisturbed during a VRAM transfer;
- POP takes two consecutive copied bytes;
- PUSH lands in OAM and leaves the stack alone.

**Changes to existing tests:**

- Applied now, since they also pass on today's core:
  - the local `oam_dma_timing` program moves from ROM to HRAM, like the original, because its loop could no longer run from ROM;
  - the LDH test over every offset skips FF46, because writing it starts a transfer under its own code.
- Applied at wiring:
  - `no_bus_conflicts_and_no_other_state_changes_while_active` is removed;
  - four tests expect FEA0-FEFF to read 00 when OAM is accessible. One of them, in `ppu::access`, follows the OAM read lock at every M-cycle of a frame.

**New gate:** `tests/scripts/run-gambatte-oamdma.ps1`, with `tests/fixtures/gambatte-oamdma.json` and `tests/oam_dma_roms.rs`. 376 ROMs must pass. The 17 known failures also run, and the output says when one starts to pass.

**Not pinned:** what a CPU read of VRAM returns when it conflicts while the PPU also blocks VRAM. Gambatte gives the DMA byte and SameBoy gives FF, and no ROM here settles it. Either is accepted.

**Checked against a throwaway implementation:**

- On today's core, 9 of the 11 new tests and 3 of the amended ones fail. The other two new tests check what must not change.
- With the throwaway version, the core suite passes (862, and 102 ignored), the gate passes 376 of 376, and the survey shows 260 fixed and none broken.
- All 25 deliberate breaks fail at least two tests. They cover the bus map, the byte's index, the WRAM AND, writes that leak through, both ends of the transfer, restarts and the FEA0 rule.
- Not run against it: the twenty existing fixture scripts. The survey covers their Mooneye, Gambatte, SameSuite and dmg-acid2 ROMs; the scripts themselves run at review.

**Expected after wiring:** 1,438 tests pass (1,428 today, 11 new, 1 removed) and 105 are ignored.

## #128 result (2027-01-01)

**Done.** Implemented by the user and reviewed. The user played Pokémon on 2027-01-01 with sprites correct, the last check.

| Check | Result |
| --- | --- |
| Workspace tests, debug and release | 1,438 passed, none failed, 105 ignored, as predicted |
| fmt, strict Clippy | Clean |
| Fixture scripts | All 21 pass, including Mooneye's OAM DMA ROMs and the pinned homebrew |
| New gate | 376 of 376; none of the 17 known failures passes yet |
| Survey | 260 fixed, none worse; every ROM's result matches the throwaway version's |

| Survey | Pass | Fail | Refused | Not read |
| --- | ---: | ---: | ---: | ---: |
| Baseline | 1,241 | 1,086 | 1 | 38 |
| After #128 | 1,501 | 826 | 1 | 38 |

The deliberate breaks were run against the throwaway version, not repeated on this code.

## #131 decisions (agreed 2027-01-01)

**The user agreed all five as proposed,** including staying in the game (decision 5).

**What is wrong.** Eleven opcodes are undefined: `D3 DB DD E3 E4 EB EC ED F4 FC FD`. On hardware they lock the CPU until power-off, while the rest of the machine runs on. Here they return a `CpuError`, and the frontend drops the game and goes back to the library.

**Sources.** [Pan Docs](https://gbdev.io/pandocs/CPU_Instruction_Set.html) lists the eleven and says they hard-lock the CPU. Gambatte (`Memory::freeze`) and SameBoy (`ill`) both model it as a HALT that nothing can wake. Gambatte's ten `undef_ops` ROMs agree: with VBlank enabled, neither an interrupt nor the next instruction may run. There is no ROM for `DD`.

1. **Lock up, permanently.** After fetching an undefined opcode the CPU idles for ever. No interrupt, pending request or button wakes it. The fetch itself stays as it is, so PC ends up after the opcode.
2. **Everything else keeps running:** PPU, timer, APU, serial and any OAM DMA transfer. Machine cycles continue, and frames and sound are still produced.
3. **It is no longer an error.** `step_machine_cycle` returns ordinary idle cycles, and `step_instruction` uses up its budget, as in HALT. `CpuError::UnsupportedOpcode` is removed.
4. **`System` can report the lock-up:** the opcode and its address (today's `CpuFault`), or nothing. The frontend needs it for decision 5.
5. **The frontend shows one notice and stays in the game,** for example "The game has crashed (undefined instruction D3 at 0160)". The last picture stays, sound goes on as the APU was left, and the player leaves through the menu. The alternative is to keep today's return to the library, which is less like hardware but makes the crash harder to miss.

### Expected result

The ten `undef_ops` ROMs pass and no other survey result changes. This is a prediction; the throwaway version at the contract stage will check it.

### Done when

- **Local tests** cover all eleven opcodes: no wake from any interrupt with IME on or off, PC and registers fixed, the other devices running exactly as during HALT, and the reported opcode and address. Existing tests that expect the error are updated.
- **A new gate** pins the ten ROMs by SHA-256.
- **The survey's wilbertpol reader** uses decision 4 to find the `ED` that ends each ROM. Its 42 results stay the same.
- **The frontend's notice** appears once, checked by hand with one of the ten ROMs.
- **Existing gates,** the full suite in debug and release, fmt and strict Clippy pass.
- **Docs:** CPU.md, OPCODE_COVERAGE.md and COMPATIBILITY.md match.

## #131 test contract (agreed 2027-01-01)

**Interface.** The tests need two names:

- `System::cpu_fault(&self) -> Option<CpuFault>`, public: decision 4, which the frontend also uses.
- `CPU::fault(&self) -> Option<CpuFault>`, which it can call. `pub(crate)` is enough.

`CpuError::UnsupportedOpcode` is gone. State names and the rest are free.

**What a lock-up looks like.** The fetch is an ordinary read cycle with the outcome `InProgress`, and PC moves past the opcode as now. Every later cycle is `Idle` and `InProgress`. `step_instruction` returns `BudgetExhausted`.

**New tests: 7**, committed unwired.

`src/system/tests/lock_up.rs` (5):

- all eleven opcodes: the fetch, 1,000 idle cycles with the registers fixed, and the fault reported from the fetch on;
- HALT, STOP and ordinary code report no fault;
- nothing wakes it: each interrupt with IME on, off and pending, then all of them, and buttons. IF is not acknowledged;
- an interrupt taken before the fetch still runs its handler, and the lock-up follows;
- every other device matches a twin that loops in HRAM, at every M-cycle for two frames: LCD, timer, sound, serial and an OAM DMA transfer.

`frontends/sdl/src/session/tests/crash.rs` (2):

- one error notice from the `Game` source that contains the opcode (`D3`) and the address (`0102`); later updates add none, and frames go on;
- HALT and STOP give no notice. The notice's wording is free.

**Changes to existing tests, in the wiring patch:**

- Nineteen tests that expected the error, or named it, now expect the lock-up (13 rewritten, 6 edited in place). Two are removed, because they only described the error's own details.
- **Six game harnesses and the audio renders now fail on a lock-up.** They used to notice a crash only because it was an error; without this, a crashed game would idle and could still pass.
- The Mooneye runner ends at a lock-up and reports the opcode. The survey's wilbertpol reader uses it to find the closing `ED`.

**New gate:** `tests/scripts/run-gambatte-undef-ops.ps1`, with `tests/fixtures/gambatte-undef-ops.json` and `tests/undefined_opcode_roms.rs`. All ten ROMs must pass. None covers `DD`; only the local tests do.

**Checked against a throwaway implementation:**

- The workspace passes 1,443 tests in debug, with fmt and strict Clippy clean.
- The gate passes 10 of 10, and 0 of 10 on today's core.
- The survey shows those 10 fixed and no result worse, including all 42 wilbertpol ROMs.
- All 18 deliberate breaks fail at least one test. They cover waking, the reported opcode and address, PC, EI, IF, the clock, the devices and the notice.
- The seven scripts whose harness changed pass. The other scripts, and the workspace in release, run at review.

**Expected after wiring:** 1,443 tests pass (1,438 today, 7 new, 2 removed) and 106 are ignored.

## #131 result (2027-01-01)

**Done.** Implemented by the user and reviewed. The user saw the notice on 2027-01-01 with one of the ten ROMs, the last check.

| Check | Result |
| --- | --- |
| Workspace tests, debug and release | 1,443 passed, none failed, 106 ignored, as predicted |
| fmt, strict Clippy | Clean |
| Fixture scripts | All 22 pass |
| New gate | 10 of 10 |
| Survey | 10 fixed, none worse; every ROM's result matches the throwaway version's |

| Survey | Pass | Fail | Refused | Not read |
| --- | ---: | ---: | ---: | ---: |
| After #128 | 1,501 | 826 | 1 | 38 |
| After #131 | 1,511 | 816 | 1 | 38 |

The deliberate breaks were run against the throwaway version, not repeated on this code.

## #129 experiments (2027-01-01)

A scratch version made the sampling point adjustable: after how many of an M-cycle's four clocks the CPU sees each interrupt source, separately for running code and HALT. Every setting ran against the whole survey, compared with the result after #131.

| Change | Fixed | Broken |
| --- | ---: | ---: |
| A halted CPU sees timer requests one M-cycle later | 50 | 0 |
| The same for STAT requests from mode 0 | 16 | 0 |
| The same for every other STAT request, with mode 0 | 17 | 13, of them 6 gated |
| The same for VBlank | 0 | 6, of them 3 gated |
| Running code sees timer requests one M-cycle later | 2 | 9, of them 1 gated |
| **Timer and mode 0 together** | **66** | **0** |
| ... and DMA pauses in HALT, except in its first and its waking M-cycle | 68 | 0 |
| ... and acknowledging also clears a request arriving in the next M-cycle | 73 | 1, not gated |

- **The cause is narrower than it looked.** The earlier experiment delayed every wake, which broke 17. Only some sources wake HALT later.
- **A likely reason,** from SameBoy: a halted DMG CPU looks at IF halfway through the M-cycle, not at its end. A request in the second half is then seen one M-cycle later. Sampling after two clocks gives the same 66, so the timer and mode 0 behave as second-half requests, and VBlank, LYC and mode 2 as first-half ones. Which half each belongs to is inferred from the ROMs, not read from hardware documentation.
- **DMA:** without its two extra M-cycles the pause copies two bytes too few; each of them supplies one.
- **The one ROM that breaks,** `late_m0irq_retrigger_scx1_1`, needs mode 0 to start one clock later when SCX is 1. It passes when mode 3 gets longer with SCX, which is #125.

## #129 decisions (agreed 2027-01-01)

**The user agreed all five as proposed,** including taking decision 4 now although one ROM gets worse until #125.

1. **While halted, the CPU sees some requests one M-cycle later:** those from the timer, the serial port, and STAT when mode 0 caused it. VBlank, the other STAT sources and the joypad wake it as now. Serial follows the timer by analogy, as it runs off the same counter; no ROM shows a difference either way.
2. **Running code is unchanged.** It sees every request in the M-cycle it arrives, as now.
3. **OAM DMA pauses while the CPU is halted,** except in HALT's first M-cycle and in the one that wakes it. OAM stays blocked and the transfer resumes where it was. This replaces OAM_DMA.md rule 8 for HALT. A CPU locked up by an undefined opcode doesn't pause it (#131, decision 2).
4. **Acknowledging an interrupt also clears the same request if it arrives in the next M-cycle,** the last one of the interrupt's entry. This fixes 5 ROMs and breaks one until #125. The alternative is to leave it to #125 and have nothing get worse now.
5. **Ownership.** `Bus` knows when in the M-cycle each request arrived, so it tells the CPU side which are visible to a halted CPU. `Ppu` has to say when mode 0 caused a STAT request. `System` passes on whether the CPU is halted. Names are open.

### Expected result

With all five, 73 ROMs are fixed: 67 of #129's 82, 3 of #128's leftovers, 2 of #126 and 1 of #132. One gets worse. These 15 of #129's stay, and move:

| ROMs | Cause | Goes to |
| ---: | --- | --- |
| 4 | Mode 3's length with SCX: they pass when it is added | #125 |
| 7 | `late_m0irq_*` (6) and AGE's `halt-m0-interrupt`: mode 0's exact clock is suspected | #125 |
| 2 | `*ifandie*_m2int_*`: mode 2's interrupt is suspected to come too late | #126 |
| 1 | `m1int_ly_3`: STAT from VBlank wakes HALT one M-cycle early | #126 |
| 1 | `halt_op_dupe_delay`: not understood; it times HBlank after switching the LCD on | #126 |

Two of #128's leftovers also stay: `late_halt_stat_2` (#125) and `busyint0002`, whose cause is still unknown and moves to #126.

### Done when

- **Local tests** cover each source against HALT and running code, with IME on and off; the DMA pause from the first to the waking M-cycle; and the acknowledge window. Existing tests that pin the old timing are updated. Deliberate breaks are caught.
- **A new gate** pins the fixed ROMs, and three known failures in the OAM DMA gate move to its passing list.
- **The survey** shows exactly the changes above.
- **Existing gates,** the full suite in debug and release, fmt and strict Clippy pass.
- **Games:** the pinned homebrew passes, and the user plays Pokémon for a few minutes. Most games wait in HALT every frame, so this reaches further than #128 or #131 did.
- **Docs:** CPU.md, DEVICES.md and OAM_DMA.md match.

## #129 test contract (agreed 2027-01-01)

**Interface.** `CycleOutcome::InterruptEntryComplete` carries `interrupt: Interrupt` instead of `vector: u16` (amended 2027-01-02, the user's design). `System` needs the interrupt to acknowledge it there, and the CPU already holds it. The tests need no other new names. One thing must stay: `Bus::advance_mcycle()` takes no arguments, as about 60 existing tests call it.

**Timing, for a request in M-cycle r:**

| CPU | VBlank, STAT from LYC, mode 1 or mode 2, joypad | Timer, serial, STAT from mode 0 |
| --- | --- | --- |
| Running | Seen in r | Seen in r |
| Halted | Wakes in r | Wakes in r + 1 |

- Waking means the next opcode's fetch with IME off, or the first of entry's five M-cycles with IME on.
- IF shows the request in r in every case.
- A request that arrives in HALT's own fetch counts as running code's.

**OAM DMA.** With HALT fetched in Mh and the CPU waking in Mw, M(h+2) to M(w-1) copy nothing. The transfer ends that much later, and OAM stays blocked until then.

**Acknowledging.** The same request is cleared if it arrives up to and including the M-cycle that completes the entry, and kept from the next one. Other requests are always kept. When IF drops the bit is free, at selection or at completion, as no program can look in between.

**New tests: 14**, committed unwired.

`src/system/tests/halt_timing.rs` (7):

- eight request setups (VBlank; STAT from LYC and modes 0, 1 and 2; the timer at two speeds; serial), each after 1 to 4 NOPs, with IME on and compared with a NOP wait;
- the same with IME off;
- a timer request in every M-cycle around HALT's fetch;
- VBlank and the timer in the same M-cycle: VBlank wakes the CPU at once;
- mode 0 and mode 2 in turn, since they share STAT's bit;
- a second request around the end of an entry, for the timer and for VBlank;
- a different request in the same places is kept.

`src/system/tests/halt_dma.rs` (7):

- the pause for HALT in eight places and waking after 1 to 300 M-cycles, with the byte copied at each edge and the exact end;
- a HALT at the transfer's end or after it, one that never wakes, and one that doesn't sleep;
- waking by the timer (late) and by VBlank (at once);
- two HALTs in one transfer.

The joypad keeps its existing test. A locked-up CPU not pausing the transfer is covered by #131's.

**Changes to existing tests, in the wiring patch:**

- `a_transfer_continues_while_the_cpu_is_halted` is removed, as decision 3 replaces it.
- The two HALT tests that compared the timer with NOPs now use VBlank, as Mooneye's own ROMs do.
- The PPU interrupt test expects VBlank at once, and mode 0 one M-cycle later like the timer.
- Seven interrupt entry and STOP tests accept IF dropping the bit at selection or at completion. One of them also expects the timer's second request to be cleared.
- The PPU's interrupt test no longer names every field of `PpuEffects`, so one can be added.
- The OAM DMA gate goes from 376 passing and 17 known failures to 379 and 14. `busyint0002` now names #126.

**New gate:** `tests/scripts/run-halt-timing.ps1`, with `tests/fixtures/halt-timing.json` and `tests/halt_timing_roms.rs`. It pins 200 ROMs, and all must pass: every Gambatte `halt`, `irq_precedence` and `tima` ROM that passes with #129, three other Gambatte ROMs, two from GBMicrotest and one from wilbertpol's Mooneye fork. 70 of them fail today; the other 130 guard what already works.

**Checked against a throwaway implementation:**

- The workspace passes 1,456 tests in debug, with fmt and strict Clippy clean.
- The new gate passes 200 of 200 and the OAM DMA gate 379 of 379.
- The survey shows 73 fixed and 1 worse, the same ROMs as in the experiment.
- All 18 deliberate breaks fail at least one local test. One got through at first and led to the mode 0 and mode 2 test.
- On today's core, 11 of the 14 new tests fail, and so do 2 of the changed ones. The other 3 new ones hold before and after.
- The other scripts, the games and the workspace in release run at review.

**Expected after wiring:** 1,456 tests pass (1,443 today, 14 new, 1 removed) and 107 are ignored.

## #129 result (2027-01-02)

**Done.** Implemented by the user and reviewed. The user played Pokémon on 2027-01-02 and it runs fine, the last check.

| Check | Result |
| --- | --- |
| Workspace tests, debug and release | 1,456 passed, none failed, 107 ignored, as predicted |
| fmt, strict Clippy | Clean |
| Fixture scripts | All 23 pass, after one explained hash update (below) |
| New gate | 200 of 200 |
| OAM DMA gate | 379 of 379; none of the 14 known failures passes yet |
| Survey | 73 fixed, 1 worse; every ROM's result matches the throwaway version's |

| Survey | Pass | Fail | Refused | Not read |
| --- | ---: | ---: | ---: | ---: |
| After #131 | 1,511 | 816 | 1 | 38 |
| After #129 | 1,583 | 744 | 1 | 38 |

The one that got worse is `late_m0irq_retrigger_scx1_1`, as agreed; #125 should fix it. The ROMs still failing are noted on #125 and #126. The deliberate breaks were run against the throwaway version, not repeated on this code.

**Tobu Tobu Girl's sound changed, so its render hashes were updated.** Before and after #129, over the same 60 seconds:

- The game makes the same 8,901 writes to the sound and timer registers, with the same values in the same order.
- 6,913 of them land one M-cycle (about 1 µs) later, 1,655 at the same time and 333 up to 31 M-cycles earlier. The later ones fit the Timer waking the game from HALT one M-cycle later. The earlier ones weren't traced one by one.
- All 3,600 frames of the picture are identical.

The other two renders are unchanged.

## #132 experiments (2027-01-02)

#129 fixed one of #132's four ROMs. The other three check, to the M-cycle, when a transfer's interrupt arrives, and we were wrong both ways: twice too early, once too late.

**Cause.** We shift a bit when bit 8 of the timer's counter falls. Hardware gives the serial port a clock of its own:

- It switches between low and high each time **bit 7** falls, every 64 M-cycles, and a bit shifts when it goes from high to low. That is still 128 M-cycles per bit.
- **Writing SC sets it low**, so the first bit takes 65 to 128 M-cycles. Ours takes 1 to 128, and can be up to 64 M-cycles early.
- A DIV write only switches it if bit 7 was set.

SameBoy (`85eabb9`) has this as a separate clock state. Gambatte's arithmetic (`d819bad`) gives the same times.

| Change | Fixed | Broken |
| --- | ---: | ---: |
| A separate clock, reset by SC writes | 3 | 0 |
| The same, and resetting a high clock also shifts a bit, as SameBoy does | 3 | 0 |

Every ROM in the survey gives the same result with either version. In SameBoy, writing SC while the clock is high shifts one last bit of the old transfer. Gambatte doesn't do that, and no ROM tests it.

## #132 decisions (agreed 2027-01-02)

**The user agreed all five as proposed.**

1. **The serial port has its own clock,** which switches when bit 7 of the timer's counter falls. A bit shifts when it goes from high to low. This replaces G3's rule in MAPPERS.md, which used bit 8.
2. **Every SC write sets the clock low,** whatever value is written. It still restarts the bit count, as now.
3. **DIV writes and STOP** switch the clock if bit 7 was set, and don't reset it.
4. **Writing SC while the clock is high shifts nothing.** The emulators disagree and no ROM tests it, so this keeps the simpler rule and records the question.
5. **Ownership.** `Timer` says when bit 7 falls, through `Bus` as now. `Serial` owns the clock's state. Names are open.

### Expected result

Three ROMs fixed, none worse, and all of Gambatte's serial ROMs with a DMG result pass. Nothing is left over, so #132 can close.

### Done when

- **Local tests** cover the first bit's time for every position of the counter at the SC write, DIV writes on each side of bit 7, STOP, and a restart during a transfer. The three tests that pin bit 8 are updated. Deliberate breaks are caught.
- **A new gate** pins Gambatte's 36 serial ROMs with a DMG result.
- **The survey** shows exactly the change above.
- **Existing gates,** the full suite in debug and release, fmt and strict Clippy pass.
- **Docs:** DEVICES.md describes the clock, and MAPPERS.md says it is superseded.
- **No play check is proposed.** No link partner is modelled, so games can only see when the interrupt arrives. The pinned homebrew runs in the gates.

## #132 test contract (agreed 2027-01-02)

**Interface.** The tests go through `Bus` and need no new names, so they also compile on today's core.

**Timing, in M-cycles:**

- The clock starts low at every SC write. It switches each time bit 7 of the timer's counter falls: every 64, counted from the counter's zero.
- With SC written `p` after the counter was zero, the first bit shifts `128 - p % 64` later, and the other seven every 128. IF bit 3 is set and SC bit 7 clears with the eighth.
- After boot, a transfer started at once completes after 974, not 910.
- A DIV write or STOP switches the clock if bit 7 was set, which can shift a bit at once. The next switch comes 64 later.

**New tests: 5**, in `src/memory/tests/serial_clock.rs`, committed unwired:

- the first bit, and every later one, for SC written at each of 256 positions;
- SC rewritten at each of 256 positions during a transfer: nothing shifts, and eight full bits follow;
- a transfer stopped while the clock is high: nothing shifts;
- a DIV write at each of 256 positions during a transfer, with every later bit;
- the same for STOP.

**Changes to existing tests, in the wiring patch:** three tests in `serial.rs` that pinned bit 8 now expect the new clock. One of them is the model that 20 random runs are compared with. Two of the three are renamed.

**New gate:** `tests/scripts/run-gambatte-serial.ps1`, with `tests/fixtures/gambatte-serial.json` and `tests/serial_roms.rs`. All 36 ROMs must pass. 33 pass today.

**Checked against a throwaway implementation:**

- The workspace passes 1,461 tests in debug, with fmt and strict Clippy clean.
- The gate passes 36 of 36.
- The survey shows 3 fixed and none worse, including the 124 gated ROMs it repeats.
- All 12 deliberate breaks fail at least one local test.
- On today's core, 4 of the 5 new tests and all 3 changed ones fail. The fifth holds before and after.
- The other scripts, and the workspace in release, run at review.

**Expected after wiring:** 1,461 tests pass (1,456 today, 5 new) and 108 are ignored.

## #132 result (2027-01-02)

**Done.** Implemented by the user and reviewed. No play check was needed, as agreed.

| Check | Result |
| --- | --- |
| Workspace tests, debug and release | 1,461 passed, none failed, 108 ignored, as predicted |
| fmt, strict Clippy | Clean |
| Fixture scripts | All 24 pass |
| New gate | 36 of 36 |
| Survey | 3 fixed, none worse; every ROM's result matches the throwaway version's |

| Survey | Pass | Fail | Refused | Not read |
| --- | ---: | ---: | ---: | ---: |
| After #129 | 1,583 | 744 | 1 | 38 |
| After #132 | 1,586 | 741 | 1 | 38 |

The deliberate breaks were run against the throwaway version, not repeated on this code. Whether writing SC while the clock is high shifts one more bit stays open (decision 4).

## #126 and #130 experiments (2027-01-02)

**One cause covers almost all of it.** Our line changes everything at dot 0. On hardware the changes around a new line are spread over several dots, and most come slightly earlier. That decides which M-cycle the CPU sees each one in.

A throwaway version of the PPU used [SameBoy's](https://github.com/LIJI32/SameBoy) DMG schedule (`85eabb9`), then was corrected where the ROMs disagreed with it. Against the survey after #132:

| Issue | Failing now | Fixed |
| --- | ---: | ---: |
| #126 | 246 | 216 |
| #130 | 17 | 10 |
| #125 | 307 | 14 |
| #129's leftovers | - | 8 |
| ROMs with no issue yet | - | 10 |
| **Total** | | **258** |

Six get worse. The OAM and VRAM locks were not touched: #130's ROMs time their reads from the mode 2 interrupt, so they follow from it.

**Each rule is needed.** The last column is what is lost when only that rule is removed.

| Rule | Lost without it |
| --- | --- |
| Mode 2 is a short pulse, not a source that stays high | 121 fixes |
| STAT reads mode 0 at the very end of line 153 | 8 fixes |
| Requests in an M-cycle's last two dots reach HALT late | 1 fix; 7 more break, 5 of them gated Mooneye ROMs |
| Mode 0 starts at dot 250, its interrupt source at 251 | 2 fixes net |
| Line 144's mode 2 pulse lasts until VBlank | 2 fixes; 3 more break |
| An acknowledge also clears a request just after it | 3 fixes; 2 more break |
| STAT writes request an interrupt while the LCD is off | 2 fixes |
| The STAT write quirk uses the sources from one dot earlier | 1 fix; 1 more breaks (compared with SameBoy's special case instead) |
| Line 153's LYC compare starts at dot 453 | 1 fix |
| VBlank is requested at dot 454 | 1 fix |

**Tried and rejected:** delaying a write to IF by a dot, and holding a STAT write's `FF` for a dot, as SameBoy does. Each broke ROMs and fixed none.

**Fine scroll.** Adding `SCX % 8` to mode 3, with mode 0 from dot 249, fixes 310 instead of 258 and breaks 12. It is only a sketch. #125 must build mode 3's length properly, with sprites and the window, so it is left there.

## #126 and #130 decisions (agreed 2027-01-02)

**The user agreed all nine as proposed,** including the six ROMs that get worse until #125.

Dots are ours: 0 is where a line starts today. The CPU only looks at dots 0, 4, 8 and so on.

1. **Do #126 and #130 as one slice,** with no change to the locks' dots. The issues don't split usefully, because the ROMs depend on several rules at once. The implementation can still go in three steps: the line's schedule (decisions 2-5), HALT and acknowledge (6), then STAT writes (7).

2. **LY** changes before the line starts:

    | Line | LY shows the next line from |
    | --- | --- |
    | 0-142 | Dot 452, as now |
    | 143-151 | Dot 451 |
    | 152 | 153 from dot 451, then 0 from dot 455, so LY reads 153 for one M-cycle |
    | 153 | Always 0 |

3. **LYC compare** has a gap while LY changes. STAT bit 2 reads 0 in the gap, but the LYC interrupt source keeps its last value.

    | Going into line | Gap | Compares with the new line from |
    | --- | --- | --- |
    | 1-143 | Dot 452 | Dot 453 |
    | 144-153 | Dots 449-452 | Dot 453 |
    | 0 | Line 153, dots 1-4 | Line 153, dot 5 |

4. **STAT's interrupt sources** are separate from the mode that STAT shows:

    | Source | High |
    | --- | --- |
    | Mode 2, going into lines 1-143 | Dots 452-453 |
    | Mode 2, going into line 0 | Dot 453 |
    | Mode 2, going into line 144 | Dots 451-453 |
    | Mode 0 | Dot 251 until the next line's first source |
    | Mode 1 | Line 143 dot 454, until line 153 dot 452 |

    The first line after the LCD is switched on has no source until its mode 0.

5. **Modes.** Mode 0 starts at dot 250. The CPU still first sees it at 252, so mode 3 looks the same length. VBlank's interrupt is requested at line 143 dot 454. STAT reads mode 0 from line 153 dot 452.

6. **HALT and acknowledge:**
    - A STAT request in an M-cycle's last two dots is late for HALT, whatever caused it. This replaces #129's rule that only mode 0's is, so `by_hblank` goes away.
    - Acknowledging an interrupt also clears a new request for it in the next M-cycle's first two dots.

7. **STAT writes.** The quirk, where a write acts as if every source were selected, uses the sources as they were one dot before the write. It also works while the LCD is off, where only the LYC source can be high.

8. **Ownership.** `PpuTiming` answers what LY, the compare, the mode and the sources are at a dot. `LcdStatus` combines the sources into the line and finds its edges. `InterruptController` owns lateness and the acknowledge. Names are open.

9. **What is left moves, and both issues close.** See below.

### Expected result

258 ROMs fixed and 6 worse. Both issues' remaining ROMs move:

| ROMs | Why they still fail | Goes to |
| ---: | --- | --- |
| 28 of #126 | Mode 3's length: fine scroll (27) and the window (1) | #125 |
| 7 of #130 | Mode 3's length: fine scroll and sprites | #125 |
| 1 of #126 | `stat_write_glitch_l154_d` expects no VBlank request after a whole frame, and never clears one | Recorded; looks impossible to pass |
| 1 of #126 | `tellinglys` waits for button presses, which the survey doesn't send | Recorded |

Two that #129 moved here stay unexplained: `halt_op_dupe_delay` and `oamdma_src0000_busyint0002`. They were not investigated.

The six that get worse all need mode 0's exact dot. The fine scroll sketch fixes three of them: `late_m0irq_retrigger_2` and two `m0statwirq` ROMs. The other three are `halt` ROMs that also set SCX. Four of the six are in #129's gate, which pins 200 ROMs, so they become known failures there until #125.

### Done when

- **Local tests** cover every dot of the tables above, each pair of sources that hands over without an edge, lateness for every dot of the M-cycle, the acknowledge, and STAT writes with the LCD on and off. Deliberate breaks are caught.
- **A new gate** pins the STAT, LY, LYC, VBlank and lock ROMs that pass.
- **The survey** shows exactly the change above.
- **Existing gates,** the full suite in debug and release, fmt and strict Clippy pass. Any homebrew frame or audio hash that changes is explained before it is updated.
- **Docs** describe the new schedule.
- **A play check:** Pokémon, and another game with a status bar or a wavy effect, since those rely on the STAT interrupt.

## #126 and #130 test contract (proposed 2027-01-02, not yet agreed)

**Interface.** The tests need no new names. They use `Bus`, `System`, and what `Ppu` and `PpuTiming` already have: `tick`, the STAT and LYC writes, `vblank` and `lcd_stat` in `PpuEffects`, and `PpuTiming`'s four fields. `by_hblank` can go.

**Timing.** As in decisions 2-7. The tests pin every dot in those tables, with these details:

- **`PpuTiming`'s own mode** changes to HBlank at dot 250, and at line 153 dot 452. It still becomes VBlank and OamScan at dot 0. Only the interrupt sources move away from it.
- **Handing over.** When one source rises before, or as, another falls, nothing is requested. When there is a dot between them, there is a new request:

    | Selected | Result |
    | --- | --- |
    | Modes 0 and 2 | Mode 2 requests only for line 0, after VBlank |
    | Modes 0 and 1 | Mode 1 never requests |
    | Modes 1 and 2 | Line 144's mode 2 requests. Mode 1 and line 0's mode 2 don't |
    | Mode 2 and LYC | LYC 1-144 don't request. The others do, because mode 2 isn't near them |
    | Mode 0 and LYC | LYC requests, except LYC 144, which mode 0 overlaps |
    | Mode 1 and LYC 143 | Both request |

- **STAT writes** add one request if, one dot before the write, some source was high and the line was low, and the line is still low now. Then the line follows the new selects, and can rise from those too.
- **While the LCD is off,** only the LYC source counts, at its last value. LYC writes are stored but not compared.
- **A write to IF** doesn't hold off later requests. Only an acknowledge does.

**New tests: 12,** committed unwired:

- `src/memory/ppu/tests/line_edges.rs` (8): each source's dot; every handover above; what the CPU reads at 21 places for every LYC; LYC writes during the gap; STAT writes at line starts; STAT writes with the LCD off; the first line after the LCD is switched on; and 24 half-frame runs of random writes compared with a model.
- `src/system/tests/stat_timing.rs` (4): 14 requests, each seen awake and from HALT, and each against an acknowledge of the same and of another interrupt, and a write to IF.

**Changes to existing tests, in the wiring patch:** 15 tests that pin the old dots now expect the new ones, and so does the position model they share. Three are renamed. The HALT gate lists its four failing ROMs as known failures.

**New gate:** `tests/scripts/run-stat-timing.ps1`, with `tests/fixtures/stat-timing.json`. All 705 ROMs must pass. 457 pass today.

**Checked against a throwaway implementation:**

- The workspace passes 1,473 tests in debug, with fmt and strict Clippy clean.
- The new gate passes 705 of 705, and the HALT gate 196 of 196 with its 4 known failures.
- The survey shows 258 fixed and 6 worse, ROM for ROM as in the experiment.
- 37 of 38 deliberate breaks fail at least one local test. The other, a mode 2 pulse that ends at dot 452 instead of 453, can't be seen from outside: LYC rises on the dot where the pulse would end.
- Every other gate script passes except one. Tobu Tobu Girl's audio hash changes from 10 seconds in. The review will explain that before the hash is updated, as it did for #129.
- On today's core, all 12 new tests and 10 of the 15 changed ones fail. The other five hold before and after.
- The workspace in release runs at review.

**Expected after wiring:** 1,473 tests pass (1,461 today, 12 new) and 109 are ignored (one more, for the new gate).
