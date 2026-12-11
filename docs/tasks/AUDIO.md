# M7: audio and the first release

**Agreed 2026-12-05.** The user accepted every recommendation, with three changes. Decision 3 keeps audio pacing as agreed on 2026-11-22. Decision 10 adds gamepad support, key remapping, volume and the MIT licence. Decision 8 excludes Blargg's unlicensed ROMs, so decision 7 now gates on the licensed Gambatte tests. The architecture is a proposal, open to the user's changes within whatever behaviour is agreed. As in M5 and M6, each slice's test contract is proposed, checked against a throwaway reference in a scratch worktree with deliberate breaks, and agreed before the user implements it.

M7's gate ([plan](../PROJECT_PLAN.md)): "Repeatable audio checks, listening review, regression and honest compatibility report". Its scope: "DMG channels, playback/pacing, usability, first release". Nothing below changes agreed M1-M6 behaviour. Any change to an existing fixture's output must be predicted and explained, as G3's +1,523 M-cycles were.

## Sources

- **Behaviour:** Pan Docs at gbdev/pandocs `bff7a25` (the M6 pin): [Audio](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/Audio.md), [Audio Registers](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/Audio_Registers.md), [Audio Details](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/Audio_details.md) (DIV-APU, mixer, DACs, channels and "Obscure Behavior"), and the post-boot register table in [Power Up Sequence](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/Power_Up_Sequence.md).
- **Test sources as documentation:** the comments in SameSuite's two DIV tests and in the Gambatte test sources (`test/hwtests/sound/*.asm` at `d819bad`).
- **Pinned in each slice's contract when it is written:** the gbdev wiki's "Gameboy sound hardware" page (Blargg's write-up of the obscure behaviour), by revision id, for the rules A2 and A4 need.

## Test sources (recorded before any fixture is added)

No ROM binary is committed. Every ROM below is already inside the cached c-sp collection `game-boy-test-roms-v7.0.zip`, sha256 `b9a9d7a1…3832c` (M6 recorded it for Mealybug). Each is cached under the ignored `target/test-roms/` and checked by hash before it runs.

### Blargg `dmg_sound`: excluded (decision 8), kept as a record

These ROMs are not run and not pinned. The record below stays because it was measured, and because it documents a trap any future runner of these ROMs must avoid. The assistant's scratch copies were deleted on 2026-12-05. The c-sp archive that M6 caches still contains them, unextracted.


- **Source:** [retrio/gb-test-roms](https://github.com/retrio/gb-test-roms) `c240dd7d700e5c0b00a7bbba52b53e4ee67b5f15`, a mirror of Blargg's own page. On 2026-12-05 all twelve c-sp copies were checked against that commit's git blobs and are byte-identical.
- **Licence: none stated.** The repository has no licence file, GitHub detects none, and neither the readme nor the sources carry licence text. Decision 8.
- **Header:** `03` MBC1+RAM+BATTERY, 32 KiB ROM, 8 KiB RAM, CGB flag `00`. The core already runs this.
- **Reports:** through cartridge RAM, per the suite's readme. `A001`-`A003` hold the signature `DE B0 61`, `A000` holds `80` while the test runs and then the result (`00` passes), and `A004` onwards holds the text it printed, zero-terminated.
  - **Measured trap (2026-12-05, current core):** the signature appears at about 53,500 M-cycles while `A000` still holds `00` from the zeroed RAM. A runner that checks only "signature present and not `80`" reports a pass for every ROM. The runner must see `80` first, then a final value.
- **Expects:** on DMG every test passes. c-sp's [how-to](https://github.com/c-sp/game-boy-test-roms/blob/v7.0/src/howto/blargg.md) records `dmg_sound` passing on a DMG-CPU-08 (CPU C). The combined `dmg_sound.gb` loops forever, so only the singles are used.

| ROM | sha256 | Before any APU (measured 2026-12-05, 60 s cap) |
| --- | --- | --- |
| 01-registers | `c6b9fa4b9d9d26919b33ebe78a6ef19ad2df854186cf741ca2746179cc9fc3f1` | Fails #2 at 500,602 M-cycles |
| 02-len ctr | `745544125a5065729cab22494a79f65c3836e4426f89e4cc43d330afe711b413` | Never finishes |
| 03-trigger | `bb11e7266a7143bafb8aa2a73ca70957c6011f36cd4e0b6aaf0678378294e75c` | Never finishes |
| 04-sweep | `58bc14541d91bb020c7761b423825b3432cfde7ee2fa4d1116126e4cb9573c7e` | Never finishes |
| 05-sweep details | `f582ca3a0b2544b9510797d7d4dd56a17f53e000511b0ae88a6353200dcd9167` | Never finishes |
| 06-overflow on trigger | `1a511e95e84ed6fe6077cabf451a98b4e01fdef59cadae3efbc178113eb064b1` | Fails at 518,160 |
| 07-len sweep period sync | `56bf5b0c18b996929c9b052ba5a02b450cb619bb6c24cc1d34ea20951c977bf7` | Never finishes |
| 08-len ctr during power | `31cb41f7be106a708ec0bc94f2a9d0b506d247cd591e9d0a2a6a960dc3bf6595` | Never finishes |
| 09-wave read while on | `378b86f6a25daa16855260d7ef0c24e48146ba05df434a0b5413983a1447e875` | Fails at 658,607 |
| 10-wave trigger while on | `fa63c8ed7473411e54285d318e33bf23ff6d637ed2caa7555ddeaf80578e3279` | Fails at 4,117,142 |
| 11-regs after power | `d27dab46e8b881028723f1975328572d38e25d295289b974cd698916a0be5dab` | Never finishes |
| 12-wave write while on | `2efbecd2c6d40928d44f45da4f634626bcd2790165b3949aedfe377c73913774` | Fails at 4,117,134 |

"Never finishes" means the ROM is still at `80` after 60 emulated seconds, polling a channel that never switches off. A cap is a failure, never a pass.

### SameSuite: the two APU tests that run on a DMG

- **Source:** [LIJI32/SameSuite](https://github.com/LIJI32/SameSuite) `f71b4b3c3773b771f94955f5081dd2b36aabe54d`, the commit c-sp v7.0 builds from (its `src/assemble.sh`). Sources `apu/div_write_trigger.asm` blob `21f54007…` and `apu/div_write_trigger_10.asm` blob `7d86abe4…`.
- **Licence:** MIT at that commit (LICENSE blob `8229791d`, "Copyright (c) 2018 Lior Halphon"). Later upstream commits relicensed it as X11, which is equally permissive.
- **Header:** `00` ROM only, 32 KiB, CGB flag `80` (accepted and run as DMG).
- **Reports:** the Mooneye convention without serial. It executes `LD B,B` with B/C/D/E/H/L = 3/5/8/13/21/34 on a pass, `42` each on a fail. The existing runner stops on Mooneye's serial packet, so these need an `LD B,B` stop.
- **Expects:** the suite's README: "Pre-CGB devices – pass `div_write_trigger` and `div_write_trigger_10` (Tested: DMG-B, blob). Other tests fail because they rely on the CGB-only PCM registers."
- **Checks:** writing DIV while bit 4 is set clocks the DIV-APU counter (`div_write_trigger`), and powering the APU on while DIV bit 4 is set skips the first DIV-APU event (`_10`). Each reads channel 1's NR52 bit after 0-15 events, for 8 lengths.

| ROM | sha256 | Before any APU (measured 2026-12-05) |
| --- | --- | --- |
| div_write_trigger | `437ed80ab7fdbcd6713b3b0633096ac4ba0181b2e1c099944cbfbb5f7dab8e84` | Fails (`42`) at 1,072,659 M-cycles |
| div_write_trigger_10 | `4294c71882a375d8395c9aa7c1c20127bd285ffa3961521703a1ac69a80a373c` | Fails (`42`) at 1,091,227 |

### Gambatte sound tests (DMG subset)

- **Source:** [pokemon-speedrunning/gambatte-core](https://github.com/pokemon-speedrunning/gambatte-core) `d819bad196942db6bc31fd4196b911584c415594`, assembled by c-sp v7.0 (`gambatte/sound/`). Gambatte's original repository is no longer public.
- **Licence:** GPL-2.0 (COPYING blob `d511905c`). Used only as unmodified local fixtures, like every other ROM here.
- **Expected results are in the file names.** `dmg08` is the DMG expectation, `cgb04c` the CGB one. Of 164 sound ROMs, 142 name `dmg08`, and 139 of those give a DMG result:
  - **89 audio tests** (`outaudio0` or `outaudio1`). Gambatte's runner (`test/testrunner.cpp`) runs 15 frames from the post-boot state. `audio0` passes when every sample of the last frame is identical (silence, whatever its DC level), and `audio1` when they are not.
  - **50 screen tests** (`out` plus hex digits). The runner compares the top-left of the frame with fixed 8×8 digit patterns from the same file.
  - The other three are marked `x` (no DMG result) and are excluded, as are the 22 CGB-only (`C0`) ROMs.
- **Per-file hashes** go into the manifest when the slice that runs them is written (A3).
- **Start state.** The sources checked (for example `ch2_init_reset_length_counter_timing_4` and `ch1_late_div_write_nr52_1a`) first switch the APU off and on through NR52, and many also write DIV. Their dependence on our skipped boot is therefore mostly the post-boot DIV phase, which the Mooneye timer ROMs already calibrate.
- **By slice** (from the file names, 2026-12-05):
  - **A2's behaviour, 74 ROMs:** 24 on DIV writes and NR52, and 50 on the timing of the length, envelope and sweep counters. 36 of them report on screen and gate A2. The other 38 judge the sample stream, which exists only from A3, so they gate A3.
  - **A3, 51 ROMs:** duty and waveform position, all judged on the sample stream.
  - **A4, 14 ROMs:** CH3 wave RAM reads and writes at FF30 while it plays, all on screen.

### Considered and excluded

- **Blargg `dmg_sound` and `cgb_sound`, and every other Blargg suite**: no licence (decision 8). `cgb_sound` is CGB-only besides.
- **SameSuite's other APU tests**: on a DMG they fail by design, because they read the CGB-only PCM12/PCM34 registers.
- **Mooneye**: no APU tests.

## Proposed architecture

These are proposals, open to the user's changes within the agreed behaviour.

- **Ownership.** `Bus` owns an `Apu`, as it owns `Ppu`, `Timer` and `Serial`: a `memory/apu.rs` module with private channel submodules. It owns FF10-FF26 and wave RAM FF30-FF3F. FF15, FF1F and FF27-FF2F stay unmapped (read `FF`, writes ignored). The APU never borrows the Bus.
- **Clocking (decision 1).** The APU advances once per M-cycle from `Bus::advance_mcycle`, after the timer's four ticks, like the cartridge clock. The DIV-APU counter does not keep its own count. It steps on each falling edge of DIV bit 4 (bit 12 of the timer's 16-bit counter), from counting, a DIV write or STOP's reset. That is the mechanism that already clocks serial from bit 8 (`with_serial_clock`), widened to report a second bit. So a DIV write produces the extra event SameSuite and Gambatte's `late_div_write` tests measure, with no special case.
- **Registers.**
  - Reads return the stored bits OR a fixed mask (unused and write-only bits read 1). A1's local tests check every one against Pan Docs' register tables.
  - **Power** (NR52 bit 7): off clears every register except NR52's bit 7 and ignores writes to them, except (on DMG) the length bits of NR11/NR21/NR31/NR41 (`08-len ctr during power`). Wave RAM is never cleared.
  - The low four bits of NR52 report whether each channel is on, not its DAC.
- **Channels** follow Pan Docs: two pulse channels (CH1 with sweep), the wave channel with 32 four-bit samples, and the noise channel with a 15- or 7-bit LFSR. Each has a length timer; CH1, CH2 and CH4 have an envelope. Trigger, DAC-off and length expiry follow the rules Blargg 02-08 check.
- **DACs and mixing (decision 2).**
  - An enabled DAC turns digital `d` (0-15) into `15 − 2d`: Pan Docs' analog −1 to +1 times 15, with its negative slope kept. A disabled DAC gives 0. A channel that is off but has its DAC on outputs digital 0, so +15.
  - Each side sums the channels NR51 sends to it and multiplies by NR50's volume plus 1 (1-8). Each sample is therefore an exact integer in −480..=480 per side.
  - VIN (NR50 bits 7 and 3) is ignored; no supported cartridge drives it.
  - No filtering happens in the core.
- **Sample output (decision 2).** The core produces one stereo sample per M-cycle (1,048,576 Hz; 17,556 per frame) into a bounded buffer that the frontend drains through a narrow `System` method. Overflow drops samples and counts them, so a headless run that never drains uses bounded memory. The core still has no dependency, does no IO and knows no host sample rate.
- **The frontend (decisions 3 and 4)** owns everything host-side, in pure types tested like `Pacer` and `ClockSync`:
  - converting to 48 kHz at a fixed ratio;
  - a DC-blocking high-pass filter (the console's own HPF);
  - volume and mute;
  - the queue pacer, which decides how many frames to run and when to wake (decision 3);
  - a thin SDL3 layer: an `AudioStream` the main loop pushes to, with no callback thread.
- **Determinism.** The core's samples are integers and depend only on emulated state, so a hash of N seconds of a pinned game's samples is a stable change detector across machines. Frontend floating point is never hashed.

## Decisions (agreed 2026-12-05)

1. **How finely is the APU clocked?** Recommended: **once per M-cycle.** CH3 steps twice per M-cycle (it runs at 2 MHz) and CH4's dividers are whole M-cycles. DIV-APU events come from DIV bit 4's falling edges, never from a separate counter.
   - For: it matches the core's advance-before-access convention, and counts, periods and DIV-APU events are exact at M-cycle resolution.
   - Against: position within an M-cycle is lost. Only DMG wave-RAM access while CH3 plays (Gambatte's 14 FF30 tests) depends on it (decision 5).
   - Rejected alternatives: an APU-owned 512 Hz counter cannot see DIV writes, which both SameSuite ROMs check and Gambatte's `late_div_write` tests appear (from their names) to measure. Ticking per T-cycle costs four calls per M-cycle and only helps decision 5.
2. **What crosses the core/frontend boundary?** Recommended: **raw stereo integers, one per M-cycle, in a bounded buffer the frontend drains.**
   - For: exact assertions in core tests, no floating point and no host rate in the core. Gambatte's "identical samples" test for silence works directly; it would not after a high-pass filter.
   - Cost: about 4 MB/s of samples, trivial beside rendering.
   - Alternatives:
     - The core resamples to a host rate (a blip_buf-style synthesiser). Cheaper output, but puts DSP and a host parameter into the core, and tests become approximate.
     - A list of level changes with timestamps. Compact, but every consumer must rebuild the stream.
   - The buffer's API names, capacity and overflow counter are the user's within this contract (proposed in A3).
   - **Amended 2026-12-07:** the user's interface replaces the raw integers with `StereoFrame` (`f32`, the same integers divided by 480), drops the oldest frames on overflow, and names the methods. See "A3 split and the audio interface".
3. **How do audio and video stay in step?** **Agreed 2026-11-22** ([frontend](FRONTEND.md), Pacing) **and reaffirmed 2026-12-05: the audio queue is the master clock.**
   - **With an audio device:**
     - The core runs whole frames (17,556 M-cycles) while the SDL queue holds less than its target of about two to three frames of audio.
     - Each frame's samples are converted and pushed.
     - The window presents whenever `frames_completed()` changes.
     - The loop sleeps until the queue is due to fall below the target, worked out from the queued amount at 48 kHz.
   - **Without one,** or if the device is lost mid-session, the existing timer `Pacer` paces the core, unchanged.
   - **Pause** stops pushing and clears the stream. Resuming refills to the target.
   - **After a stall** (dragging the window, or the machine sleeping), the queue has run dry. The core runs at most the target's worth of frames, so there is no catch-up burst, as with the timer's cap. The M6 clock sync covers the lost wall time, as it does now.
   - **Recorded limit:** emulated speed follows the audio device's crystal, which can differ from wall time by tens to hundreds of parts per million. The M6 clock sync never moves the clock back, so if the device runs fast a game's real-time clock can gain a few seconds per day of continuous play (about 9 s at 100 ppm). A relaunch doesn't undo the gain.
   - **History:** the first draft of this proposal recommended keeping the timer as master, with rate control, without saying that this reversed an agreed decision. On review there was no strong reason to change, so the agreed design stands.
4. **How is the rate converted?** Recommended: **our own pure converter in the frontend, at a fixed ratio:**
   - average the M-cycle samples falling in each 48 kHz output period, keeping a fractional position so no sample is lost or counted twice over hours;
   - then apply the high-pass filter;
   - then apply the volume and mute gain, and convert to `f32`;
   - push the result to an SDL3 `AudioStream`, which converts it to the device's own format.

   Since audio drives pacing, no rate control is needed.
   - **Amended 2026-12-07 (the user's choice):** the converter and the high-pass filter become public pure types in the core crate (`Resampler`, `HighPass`), constructed with the output rate, outside `Apu` and `System`, so other frontends share them. The order is unchanged: resample, then filter, then gain. See "A3 split and the audio interface".
   - For: no new dependency, and it is testable to the sample.
   - Against: a box average lets some aliasing through from square waves' upper harmonics. The listening review judges it. A windowed-sinc stage could be added later without changing the boundary.
   - Rejected alternatives:
     - SDL's own resampler with `SDL_SetAudioStreamFrequencyRatio`: `sdl3` 0.22.1 has no safe wrapper (checked), and its filter is not designed for a 21.8:1 decimation.
     - A resampling crate: a dependency for what a box average and a ratio do.
5. **DMG wave-RAM access while CH3 plays** (Gambatte's 14 FF30 tests): reads return `FF` unless they land on the cycle CH3 reads, retriggering corrupts the first bytes, and writes are similarly restricted. Recommended: **a separate, late, droppable slice (A4)**, like MBC2 in M6.
   - For: it needs CH3's phase within the M-cycle against the CPU's access, which decision 1 does not model. It can be judged after everything else passes.
   - Against: how much software depends on it hasn't been checked here. Sound drivers are generally advised to turn CH3 off before writing wave RAM, but nothing here confirms that for the user's games. The listening review would show audible cases.
   - If dropped, those 14 failures go into the compatibility report.
6. **Other obscure behaviour.**
   - Recommended **in**: everything the two SameSuite ROMs and the A2 and A3 Gambatte ROMs check, and Pan Docs' "Obscure Behavior". That covers length counters clocked on an NRx4 write in the first half of a length period, length and DAC-off rules at trigger, the sweep's negate-then-positive disable, overflow on trigger, DMG length writes while powered off, and DIV-APU skipping when powered on with bit 4 set.
   - Recommended **out**, recorded as limits:
     - "zombie mode" (NRx2 writes while a channel plays; it differs by revision and is documented only for CGB-E);
     - the PCM12/PCM34 registers (CGB);
     - VIN;
     - the analog fade when a DAC turns off;
     - the boot chime's tail.
7. **Which ROMs gate M7?** **Agreed 2026-12-05 (revised after decision 8):**
   - **Both SameSuite ROMs must pass** (A2).
   - **The Gambatte DMG sound tests gate the first slice that can run them:** A2 gets 32 of the 36 screen tests on its behaviour and A2b the other 4 (split 2026-12-06); A3 gets its own 51 plus A2's 38 audio tests, 89 in all; A4 gets 14 if A4 is kept.
   - A slice is complete when its ROMs pass, or when each failure has a diagnosed cause that the user accepts as a recorded limit. That is how M4's PPU calibration handled ROMs it could not pass.
   - No later slice may lower the count, and the final results, every failure included, go into the compatibility report.
   - The first draft made Gambatte only a score, on the grounds that it measured our start state more than audio. Reading the sources showed that they reset the APU and mostly DIV themselves, so that reason was overstated.
8. **Blargg has no licence.** **Agreed 2026-12-05 (the user's choice): exclude every Blargg ROM.** None is run, pinned or extracted.
   - Their rules are still covered: registers, read masks and power by A1's local tests against Pan Docs, and length, trigger and sweep by A2's model and its Gambatte ROMs.
   - The DMG-only power-off length writes and the sweep's negate quirk may have no external check. Some Gambatte `_nr52` length tests may touch the first. A2's contract will say which ROM, if any, covers each, and anything uncovered is recorded as resting on Pan Docs and local models.
   - The first draft recommended using them locally, since nothing would be redistributed.
9. **The post-boot APU state.** Recommended: **the Pan Docs DMG values**:

   | NR10 | NR11 | NR12 | NR13 | NR14 | NR21 | NR22 | NR23 | NR24 | NR30 | NR31 |
   | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
   | `80` | `BF` | `F3` | `FF` | `BF` | `3F` | `00` | `FF` | `BF` | `7F` | `FF` |

   | NR32 | NR33 | NR34 | NR41 | NR42 | NR43 | NR44 | NR50 | NR51 | NR52 |
   | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
   | `9F` | `FF` | `BF` | `FF` | `00` | `00` | `BF` | `77` | `F3` | `F1` |

   - CH1 is on with its envelope already at volume 0, so the game starts silent. The DIV-APU step starts at 0.
   - Approximation, recorded: the real boot ROM may hand over with the chime still decaying, and its DIV-APU phase is not documented.
   - Wave RAM starts as zeros, like other RAM (M5 decision 3).
10. **What is the first release?**
    - **Agreed 2026-12-05 (the user):** gamepad support (requested by the user's friends), key remapping, and a volume setting.
    - **Still recommended, to confirm:**
      - mute (Ctrl+M);
      - audio paused with the game;
      - a notice, and silent play, when no audio device opens;
      - a fullscreen toggle (F11);
      - a README with the keys, save locations and supported cartridges.
    - **Not chosen:** fast-forward. It would need the M6 note on emulated time revisited.
    - **Out:** save states, CGB, link cable.
    - **Settings that persist** (bindings, volume, mute) need a file. Proposed:
      - a hand-written `key = value` text file in SDL's per-user preferences folder (`%APPDATA%` on Windows), with no serde, as with the save footer. **Changed 2026-12-08 (the user):** a TOML file through `serde` and `toml`, which is easier to maintain; see the A8 decisions;
      - an unreadable or invalid file gives the defaults and a notice, and is not overwritten until the user changes a setting, as with saves.

      Details go into A8's contract.
    - **Remapping and gamepads, proposed:**
      - an in-window screen that asks for each Game Boy button in turn, for the keyboard and for a gamepad, so friends need not edit a file;
      - gamepads follow SDL3's standard mapping and connect and disconnect while running;
      - by default the D-pad and left stick drive the D-pad, the east face button is A and the south one B (the Game Boy's positions, not the labels), Start is Start and Back is Select.

      Details go into A10's and A11's contracts. **Order amended 2026-12-09:** A11 first, with a fixed layout; A10 then remaps both.
    - **Packaging (A14):**
      - a Windows x64 zip of the statically linked release build, with README, LICENSE, third-party notices (SDL3 is zlib; the Rust crates' licences come from `cargo metadata`), the compatibility report and a changelog;
      - tagged `v0.1.0`, published as a GitHub Release with the zip's SHA-256;
      - other platforms build from source, untested and said so.
    - **Licence: MIT (the user's choice, 2026-12-05).** It goes into the repository as `LICENSE`, and the release zip carries it. Both crates' `Cargo.toml` should also say `license = "MIT"`; manifests are the user's to edit (working agreement). The copyright line's name and year are confirmed at A14.
    - **Compatibility report (A13):**
      - `docs/COMPATIBILITY.md`, shipped in the zip;
      - every ROM result we hold, failures included;
      - a one-off survey of suites never run here (the DMG-applicable Mooneye acceptance ROMs not yet pinned, and other licensed suites chosen in A13's contract; Blargg's CPU suites are excluded by decision 8), run and recorded without fixing anything; failures become issues;
      - the pinned software, and the user's own commercial checks (titles only, nothing from the copies);
      - the known limits carried from every review.

## A3 split and the audio interface (agreed 2026-12-07)

**The split (the user agreed):** A3 becomes five slices, each with its own test contract.
- **A3a ([#105](https://github.com/Lorithan/gameboy-emu/issues/105)):** sample output, mixing and the frame buffer.
- **A3b ([#118](https://github.com/Lorithan/gameboy-emu/issues/118)):** the pulse waveform.
- **A3c ([#119](https://github.com/Lorithan/gameboy-emu/issues/119)):** the envelope.
- **A3d ([#120](https://github.com/Lorithan/gameboy-emu/issues/120)):** CH3.
- **A3e ([#121](https://github.com/Lorithan/gameboy-emu/issues/121)):** CH4.

All 89 of Gambatte's DMG audio ROMs test CH1 and CH2. A3b gets 69: the 51 duty and `init_pos` ROMs, and the 18 sweep and length audio ROMs, whose timing A2 and A2b already pass but which need the channel audible. A3c gets the 20 envelope-timing ROMs. CH3 and CH4 have no DMG ROM outside A4.

**Gambatte's audio rule** (`testrunner.cpp`): after the ROM has run 15 frames from the post-boot state, the samples of the last video frame are compared. `audio0` passes if they are all identical, and `audio1` passes if they are not. The runner applies it to native-rate frames, where a constant level is exactly constant.

**The interface (the user's design, agreed; it amends decisions 2 and 4):**
- **`StereoFrame { left: f32, right: f32 }`,** public and `Copy`.
  - It holds the mixer's integer sum (−480..=480 per side, as decision 2) divided by 480, so it stays within ±1.0.
  - Each value is an integer divided by 480, computed the same way every time, so tests compare for equality.
- **Native rate:** the `Apu` produces one `StereoFrame` per M-cycle (1,048,576 Hz) into a capped buffer. Its mixer is internal.
- **Overflow (the user's choice): drop the oldest frames.** The buffer always holds the most recent audio, so a headless runner that never drains still finds the last video frame's samples. A counter records every dropped frame. The proposed cap is 4 video frames (70,224 frames); its size is part of A3a's contract.
- **`System` methods:**
  - `drain_audio_frames(&mut self, out: &mut Vec<StereoFrame>)`
  - `audio_frames_available(&self) -> usize`
  - `audio_frames_dropped(&self) -> u64`
- **`Resampler` and `HighPass`** (the user's choice of the two homes offered): public pure types in the core crate, outside `Apu` and `System`.
  - Each is constructed with the output rate, and neither depends on the APU. Frontends share them instead of each reimplementing them.
  - `Resampler` uses an integer accumulator, so the output count never drifts, and averages the native frames falling in each output period (a box filter). A band-limited synthesiser could replace it later without changing the mixer.
  - `HighPass` has one capacitor per side and runs after the resampler, at the device rate. Its charge factor is Pan Docs' DMG value, 0.999958 per 4,194,304 Hz tick, raised to the power 4,194,304 ÷ rate: about 0.99634 at 48 kHz. Source: Pan Docs Audio_details.md at `cd38703`.
  - **Recorded simplification:** Pan Docs disconnects the filter, outputting 0 and holding the capacitor, while all four DACs are off. `HighPass` sees only frames, not DAC state. With all DACs off the mixer outputs 0 anyway, so the filtered output decays from the capacitor's charge to 0 instead of jumping there.
  - Both are built and tested in A5, which keeps the frontend's gain and queue pacer.
- **Frontend, once per video frame:** drain the native frames, run them through the resampler and then the filter, apply gain, and push to SDL. Headless tests and ROM runners skip both stages and see the exact native stream.

## Slices (milestone #7, opened 2026-12-05)

| Slice | Scope | Evidence |
| --- | --- | --- |
| **A1 registers and power** [#103](https://github.com/Lorithan/gameboy-emu/issues/103) | `Apu` owned by Bus; FF10-FF26 and FF30-FF3F mapped with read masks; power off/on; DMG length writes while off; post-boot values (decision 9). Triggering only sets the NR52 status bit when the DAC is on | Local tests: every register's mask, power clearing, writes ignored while off, wave RAM untouched by power. Three existing tests that treat FF10/FF3F as unmapped are migrated. Every existing fixture's M-cycle count and output identical, or each change explained |
| **A2 DIV-APU and length timers** [#104](https://github.com/Lorithan/gameboy-emu/issues/104) | DIV bit 4 falling edges (counting, DIV write, STOP); the 8-step sequence and the power-on skip; length timers with their trigger and extra-clock rules (decisions 1 and 6). Scope narrowed on 2026-12-06: the sweep went to A2b, the envelope to A3 | Local tests through NR52, including DIV writes and power-on at the phases the ROMs probe. **Both SameSuite ROMs and 32 of Gambatte's screen ROMs on DIV writes, NR52 and length timing** (runner with digit decoding built here) |
| **A2b CH1 sweep** [#117](https://github.com/Lorithan/gameboy-emu/issues/117) | Added 2026-12-06. The sweep timer, shadow period, overflow on trigger and on each step with its measured delay, write-back, and the negate-then-clear disable (decision 6) | Local tests through NR52, including the sweep steps after a skipped power-on. **Gambatte's 4 `ch1_init_reset_sweep_counter_timing` screen ROMs** |
| **A3a sample output, mixing and the frame buffer** [#105](https://github.com/Lorithan/gameboy-emu/issues/105) | Split from A3 on 2026-12-07. DACs, NR51 panning, NR50 volume, one `StereoFrame` per M-cycle into a capped drop-oldest buffer, and the three `System` methods. Channels output digital 0 until their slices | Exact native-rate frame tests: DAC levels, every panning combination, each volume, the cap, dropping and the counter. The runner learns Gambatte's audio rule |
| **A3b pulse waveform** [#118](https://github.com/Lorithan/gameboy-emu/issues/118) | The period timer, duty patterns, duty changes mid-play, and the duty position and phase at trigger, for CH1 and CH2 | Exact native-rate frame tests. **Gambatte's 51 duty and `init_pos` audio ROMs and the 18 sweep and length audio ROMs** |
| **A3c envelope** [#119](https://github.com/Lorithan/gameboy-emu/issues/119) | The volume envelope on step 7 (moved from A2 on 2026-12-06), for CH1, CH2 and CH4 | Exact native-rate frame tests. **Gambatte's 20 envelope-timing audio ROMs** |
| **A3d wave channel** [#120](https://github.com/Lorithan/gameboy-emu/issues/120) | CH3 playback from wave RAM at two steps per M-cycle, nibble order, the volume shift, the DAC and trigger | Exact native-rate frame tests against an independent model; no DMG ROM |
| **A3e noise channel** [#121](https://github.com/Lorithan/gameboy-emu/issues/121) | The LFSR in 15- and 7-bit modes, the NR43 divider and shift, trigger | Exact native-rate frame tests against an independent LFSR model; no DMG ROM |
| **A4 DMG wave-RAM access while CH3 plays** [#106](https://github.com/Lorithan/gameboy-emu/issues/106) (decision 5) | The DMG read, write and retrigger-corruption rules | **Gambatte's 14 FF30 ROMs**; the earlier Gambatte passes stay passing. Droppable |
| **A5 resampler, filter and frontend pipeline (pure)** [#107](https://github.com/Lorithan/gameboy-emu/issues/107) | `Resampler` and `HighPass` as public pure types in the core crate (decision 4 as amended 2026-12-07); the volume and mute gain and the queue pacer in the frontend (decisions 3 and 4) | Tests in the `Pacer` style:<br>- exactly 48,000 outputs per 1,048,576 inputs over simulated hours;<br>- the queue pacer runs frames up to the target and never more than the target's worth after a stall, and its wake time is right;<br>- constant input settles to 0 after the HPF;<br>- silence in gives silence out;<br>- volume 0 and mute give exact zeros, and the gain rises with the volume |
| **A6 SDL3 audio and the pacing switch** [#108](https://github.com/Lorithan/gameboy-emu/issues/108) | Open the default device; audio-paced loop; timer fallback with no device or a lost device; pause and resume clearing the stream; no device → notice and silent play | Manual: a 10-minute run with underruns, queue range and frames per second printed at session end, like frames per second today; the same with audio disabled, on the timer. No automated test of SDL itself |
| **A7 repeatable audio checks and listening review** [#109](https://github.com/Lorithan/gameboy-emu/issues/109) | Headless renders of the pinned games' sample streams (MaxPirate, Tobu Tobu Girl, Renegade Rush) with scripted input; the listening checklist | Each render is non-silent, below clipping and hash-pinned as a change detector (not a correctness claim); optional WAVs under `target/` for listening. **The user's listening review** (below) |
| **A8 settings file** [#110](https://github.com/Lorithan/gameboy-emu/issues/110) | Where settings live, the format, reading and writing (decision 10) | Pure tests: round trips, defaults, unknown keys, invalid files never overwritten until a change, atomic writes as with saves |
| **A9 volume, mute and fullscreen** [#111](https://github.com/Lorithan/gameboy-emu/issues/111) | Volume steps and mute with on-screen notices, persisted; F11 | Tests for the pure logic; a manual checklist |
| **A10 key remapping** [#112](https://github.com/Lorithan/gameboy-emu/issues/112) | Bindings for the keyboard and gamepads read from `settings.toml` (after A11, swapped 2026-12-09); conflicts handled; defaults restorable. **Amended 2026-12-09 (the user):** no in-window remap screen; it moves to M8's settings menu ([#123](https://github.com/Lorithan/gameboy-emu/issues/123)), after M8 chooses a GUI library | Pure tests of the binding table and its file format; manual checklist |
| **A11 gamepad** [#113](https://github.com/Lorithan/gameboy-emu/issues/113) | Before A10 (swapped 2026-12-09). SDL3 gamepads, connecting and disconnecting while running, a fixed default layout; made remappable by A10 | Pure tests of the mapping; manual: the user's (or friends') controllers |
| **A12 README** [#114](https://github.com/Lorithan/gameboy-emu/issues/114) | Keys, gamepads, settings, saves, supported cartridges, limits | Review; followed on a clean machine at A14 |
| **A13 compatibility survey and report** [#115](https://github.com/Lorithan/gameboy-emu/issues/115) | One-off runs of unpinned suites; `docs/COMPATIBILITY.md` | Every result recorded as measured, failures included; nothing fixed in M7 |
| **A14 packaging, release and the M7 review** [#116](https://github.com/Lorithan/gameboy-emu/issues/116) | MIT `LICENSE`, notices, changelog, release zip, tag `v0.1.0`, GitHub Release; the M7 completion review | A clean release build from the tag; the zip's hash; the zip run on a clean folder; full regression; the review |

Order: A1 → A2 → A2b → A3a → A3b → A3c → A3d → A3e, then A4 (kept, the user's choice 2026-12-07), A5 → A6 → A7. A5 and A6 need only A3a's interface, but the user chose (2026-12-07) to finish A3d, A3e and A4 first. A8 → A9, A10 → A11 can run beside the audio work, and so can A13. A12 and A14 close M7. **Amended 2026-12-09 (the user):** A11 (gamepad, fixed default layout) comes before A10 (remapping), so the binding table, its stored format and the remap screen are designed once, for the keyboard and gamepads together; `Input<K>` is already generic over its key type.

## Listening review (agreed with the A7 contract, 2026-12-08)

The user listens; the assistant announces every run that plays sound before it starts. Each item records pass, fail or a note.

1. **Pinned homebrew**, about two minutes each: MaxPirate (hUGEDriver music), Tobu Tobu Girl, Renegade Rush. Music at the right speed and pitch, no crackles, no missing channels, sound effects heard.
2. **The user's own Pokémon** (Red or Blue, Gold): the intro and title music, a few cries (CH1 sweep and CH4 noise), the wave-channel bass. Optional: the same few seconds in another emulator (SameBoy or BGB) for comparison by ear.
3. **Ten minutes of continuous play:** a sound effect still lands on its on-screen event at the end (audio paces the core, so drift would point to a bug), and no underruns after the first second in the session-end counters (A6's startup stall).
4. **Transitions:** pause and resume, opening another ROM (mute is checked in A9), Esc to the picker, dragging the window. None leaves a burst of stale sound, and pops stay as brief as hardware's own.
5. **Level:** comfortable at the system volume the user normally uses (A7's headroom makes the output 6 dB quieter than at A6), with no clipping on loud passages.

## Repeatable audio checks (the gate's first item)

1. Local unit tests against independent models, with exact integer samples (A1-A4).
2. The pinned ROMs, all licensed: SameSuite, and the 139 Gambatte DMG sound tests gating the slice that owns each (A2-A4).
3. Frontend pipeline tests: rate exactness, rate control, filter and silence (A5).
4. Hash-pinned headless renders of the pinned games (A7). These are change detectors.
5. Session-end counters from the frontend (A6): underruns, queue range, frames per second.

## Existing limits carried in

From the M6 review: no APU (this milestone); skipping the boot ROM; the scanline renderer and unmodelled DMG quirks; [#78](https://github.com/Lorithan/gameboy-emu/issues/78); the M3 limits; the clock limits; the mapper exclusions; and RAM starting as zeros.

## A1 test contract (proposed 2026-12-05, [#103](https://github.com/Lorithan/gameboy-emu/issues/103))

**Names:** none beyond what exists. The tests use only `Bus::read`, `Bus::write` and `Bus::advance_mcycle`. How the `Apu` holds its registers, and the module layout under `memory/apu.rs`, are the user's choice within the proposed architecture.

**Behaviour pinned** (Pan Docs `bff7a25`: Audio Registers for each field's access type; Power Up Sequence for the post-boot reads; decisions 6 and 9):
- **Mapping:** FF10-FF14, FF16-FF1E, FF20-FF26 and wave RAM FF30-FF3F belong to the APU. FF15, FF1F and FF27-FF2F read `FF` and ignore writes, whether the APU is on or off. No APU write changes any address outside FF10-FF3F, or the timer.
- **Reads:** stored bits OR the bits that always read 1 (unused and write-only bits). The post-boot table's own values confirm the rule: NR13 reads `FF`, NR30 `7F`, NR32 `9F`.

  | | FF10 | FF11 | FF12 | FF13 | FF14 | FF16 | FF17 | FF18 | FF19 | FF1A | FF1B | FF1C | FF1D | FF1E | FF20 | FF21 | FF22 | FF23 | FF24 | FF25 | FF26 |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | Always 1 | `80` | `3F` | `00` | `FF` | `BF` | `3F` | `00` | `FF` | `BF` | `7F` | `FF` | `9F` | `FF` | `BF` | `FF` | `00` | `00` | `BF` | `00` | `00` | `70` |
  | Post-boot | `80` | `BF` | `F3` | `FF` | `BF` | `3F` | `00` | `FF` | `BF` | `7F` | `FF` | `9F` | `FF` | `BF` | `FF` | `00` | `00` | `BF` | `77` | `F3` | `F1` |

- **NR52:** bit 7 is power. Bits 0-3 report CH1-CH4 and ignore writes.
- **Wave RAM:** starts as zeros (decision 9). It is readable and writable whether the APU is on or off, and power never changes it. A1 tests touch it only while CH3 is off; A4 owns access while CH3 plays.
- **Power off** (an NR52 write with bit 7 clear, while on): every register FF10-FF25 is cleared, so each reads its always-1 bits, and every channel turns off (NR52 reads `70`).
- **While off:** every write to FF10-FF25 is ignored as far as reads show: NR11's and NR21's duty bits are not written. On DMG the length bits of NR11/NR21/NR31/NR41 *are* written while off, but A1 cannot observe them; A2's tests pin that half.
- **Power on** (bit 7 set, while off): registers stay cleared and every channel stays off (NR52 `F0`). An NR52 write with bit 7 set while already on changes nothing.
- **Channels:**
  - A DAC is on when NRx2 & `F8` ≠ 0 (CH1, CH2, CH4), or NR30 bit 7 is set (CH3).
  - Writing NRx4 with bit 7 set turns the channel on if its DAC is on. Otherwise it does nothing. Other bits never trigger.
  - Turning a DAC off turns its channel off at once. Turning it back on does not; only a trigger does.
  - Post-boot, CH1 is on.
- **Time:** with length disabled and NR10 = 0, advancing the Bus changes no register and no channel bit. This stays true through A2 and A3.

**Tests** (15 new, `src/memory/tests/apu_registers.rs`; expected values literal, never from production code):
- post-boot reads, twice, with wave RAM zeros and the unmapped addresses;
- every register × every value reads back with its always-1 bits, and changes no other register;
- NR52's always-1 bits and read-only channel bits, on and off;
- power off by `00`, `0F` and `7F` from all registers written and all four channels on, then power on;
- every register × every value ignored while off, then power on with nothing landed;
- NR52 bit 7 set while on changes nothing;
- wave RAM: every value at every address; a pattern survives power off, is rewritten while off and survives power on;
- register writes (with CH3's DAC kept off) never change wave RAM;
- triggers against every DAC value for each channel (all 256 NRx2 or NR30 values);
- NRx4 without bit 7 never triggers;
- turning each DAC off turns only its channel off; DAC on again is not a trigger; another DAC-on value keeps the channel on;
- post-boot CH1 follows its DAC;
- 40,000 M-cycles with all four channels on change nothing;
- unmapped addresses and APU writes, each against a full 64 KiB snapshot and the timer.

Every test that triggers keeps length disabled and NR10 at 0, so A2's length, sweep and envelope rules cannot change what they observe.

**Migrated** (they assumed FF10-FF3F was unmapped):
- `memory::tests`: the interrupt-register alias test now uses FF27 instead of FF10. The unimplemented-address test skips the 37 APU addresses but still checks FF15, FF1F and FF27-FF2F. The full-address routing test expects the post-boot APU reads.
- `memory::tests::lcd_registers`: the gap test uses FF2F instead of FF3F.
- `system::tests::interrupt_entry`: the expected-memory model learns NR10 (a push into FF10 stores the byte and reads bit 7 as 1).
- `system::tests::reti`: SP = FF0F now pops its high byte from NR10 (`12` reads `92`), so the target is `92F4`.
- `tests/ldh_transfers.rs`: LDH to FF10-FF3F expects the APU's read rules, including NR52 powering off and on.

Against the current core, 12 of the 15 new tests fail. The time, unmapped and isolation tests pass vacuously, because every address reads `FF`.

**Validation:**
- A throwaway reference in a scratch worktree passes the whole workspace: **913 passed, 0 failed** with `--include-ignored` (898 + 15). Without fixtures it passes 820 and ignores 93. fmt and strict Clippy are clean.
- **Every fixture output is identical to `main`:** all seventeen scripts pass, and every M-cycle count, frame result and smoke-test line matches a single-threaded run of `aab8127` once paths and timings are removed. That includes the games that write sound registers (MaxPirate, GB Snake, Tobu Tobu Girl, Adjustris, Renegade Rush, totp-gb). The user's implementation should reproduce this; any difference must be explained.
- **33 of 34 deliberate breaks fail at least one test, and none fails only by not compiling.** They covered:
  - **read masks:** NR10, NR11 length bits, NR14 length enable, NR30, NR32, NR41, NR52 bits 4-6;
  - **NR52:** writable channel bits, no power off, a write with bit 7 clear powering on while off, NR52 writes not routed;
  - **power:** registers or channels kept at power off, writes accepted while off, NR11 and NR21 written whole while off, triggers accepted while off, power on while on clearing registers, wave RAM cleared by power or unwritable while off;
  - **channels:** a trigger ignoring the DAC, the CH1 DAC from bits 4-7 only, NRx2 or NR30 DAC off keeping the channel on, CH3 triggering whatever NR30 holds, DAC on re-enabling CH1, CH3 and CH4 bits swapped, time clearing the channel bits;
  - **post-boot:** CH1 off, NR50 `00`, wave RAM `FF`;
  - **mapping:** FF27-FF2F aliasing wave RAM, NR21 writes landing in NR11, APU writes leaking into HRAM.
- **The survivor is equivalent:** mapping FF15 as a register whose bits all read 1 and affect nothing cannot be told apart from leaving it unmapped.

**What A1 proves:** the CPU-visible register file, power and DAC/trigger rules, as Pan Docs states them. It is not hardware evidence: no external ROM gates A1 (decision 8). Gambatte's NR52 tests in A2 are the first external check of these rules.

## A1 result (2026-12-06, [#103](https://github.com/Lorithan/gameboy-emu/issues/103))

The user's implementation is in `src/memory/apu.rs`, with `Bus` routing FF10-FF3F to it.

- **Layout:**
  - **Channels:** a `Square` type used for CH2 and, wrapped with a `Sweep`, for CH1; a wave channel that owns wave RAM; a noise channel.
  - **Shared parts:** `Envelope` (with the DAC query) and the 11-bit `Period`.
  - **Triggers:** each channel has its own `trigger()`, called from its NRx4 write; for A1 it only sets the on flag from the DAC.
  - **Read masks:** one table on the register enum.
  - **NR52:** its read is built from the power flag and each channel's own on flag; nothing stores it.
  - **Power-off:** each channel clears its own registers and keeps wave RAM.
- **Checks on the implementation:**
  - fmt and strict Clippy are clean.
  - The workspace passes **913, 0 failed** with `--include-ignored`, and 820 passed with 93 ignored without fixtures. These are the same counts as the reference.
  - All seventeen fixture scripts pass. After normalizing paths and timings, their single-threaded output is **identical to `main`'s baseline**, line for line (465 lines). That includes every M-cycle count, frame result and smoke-test line.
- **Bugs the tests caught during implementation:**
  - inverted length-enable;
  - CH1's post-boot envelope direction;
  - NR52 missing the channel bits;
  - DAC-off not clearing the channel;
  - DAC-off clearing the channel's other registers.
- **Not yet modelled, owned by later slices:**
  - **A2:** length counters (the NR31/NR41 writes and NRx1's length bits are dropped).
  - **A4:** wave RAM access while CH3 plays.
  - **A2-A3:** everything time-driven (the DIV-APU first, then the channels). `Apu` has no M-cycle hook yet.

## A2 test contract (proposed 2026-12-06, [#104](https://github.com/Lorithan/gameboy-emu/issues/104))

**Scope change (agreed with the user on 2026-12-06; the sweep is [#117](https://github.com/Lorithan/gameboy-emu/issues/117)):**
- **A2 becomes "DIV-APU and length timers".**
- **The CH1 sweep moves to a new slice, A2b,** together with Gambatte's four `ch1_init_reset_sweep_counter_timing_nr52` ROMs.
  - The A2 reference showed that hardware applies a sweep overflow after a delay: one M-cycle after the DIV-APU event with shift 0.
  - SameBoy models that delay as the shift plus one or two M-cycles, and no pinned DMG test covers shifts other than 0.
  - It is a separate piece of work, and nothing in A2's ROMs depends on it.
- **The envelope moves to A3.**
  - It changes only volume, which nothing shows before A3's sample stream, and no DMG screen test covers it.
  - Its DIV-APU step (the eighth) is part of A2's event sequence, but it has no test until A3.
- **The ROM gate becomes:** A2 has both SameSuite ROMs and 32 Gambatte screen ROMs; A2b has the other 4.

**Names:** none beyond what exists.
- The tests use `Bus::read`, `Bus::write`, `Bus::advance_mcycle` and `Bus::on_stop_entered`, and observe only NR52's channel bits.
- How the timer reports DIV bit 4 and how the `Apu` keeps its sequence and counters are the user's choice.

**Behaviour pinned.** Sources: Pan Docs (Audio Details, Obscure Behavior) and the pinned ROMs. Where Pan Docs is silent, SameBoy `Core/apu.c`, MIT, was used to resolve the details, and the ROMs confirm them.
- **DIV-APU events:**
  - An event is a falling edge of DIV bit 4 (bit 12 of the timer's counter). It can come from counting, from a DIV write while the bit is set, or from STOP's reset while the bit is set.
  - Events while the APU is off do nothing.
  - With DIV written at M-cycle 0, event *k* falls on M-cycle 2,048·*k*.
- **The sequence:**
  - Counting from power-on, odd-numbered events clock length (events 1, 3, 5, ...).
  - The sweep (A2b) and the envelope (A3) take the events SameBoy gives them; they are not tested here.
  - Post-boot, the sequence starts at the beginning on the post-boot DIV phase, so its first event falls 1,294 M-cycles in (decision 9).
- **Power-on skip.** Power-on is NR52 bit 7 changing from 0 to 1.
  - If DIV bit 4 is set at that moment, the first event is ignored, and the sequence starts as if one length event had already passed. So the second event clocks length, and the extra-clock condition below already holds at power-on.
  - **Measured timing:** "set at that moment" means set after the *next* M-cycle's timer ticks. Power-on 1,022 M-cycles after a DIV write does not skip, and power-on at 1,023 does (Gambatte `ch2_late_reset_nr52_1x` and `_2x`).
  - In this core a CPU access lands after its own M-cycle's ticks, so the APU samples DIV one M-cycle later than a DIV read would.
  - Power-on in the last M-cycle of bit 4's period (2,047), where the bit has already fallen by that next M-cycle, is not evidenced by any ROM and is not tested.
- **Length:**
  - An NRx1 write loads 64 − *n* (CH3: 256 − *n*) at any time, including while the channel plays.
  - When length is enabled (NRx4 bit 6), a length event decrements a non-zero count. Reaching zero turns the channel off.
  - The count runs even while the channel is off, for example with its DAC off.
- **Trigger:**
  - A zero count reloads to the maximum. That happens even when the DAC is off and the channel stays off. With length disabled, the reload is always the full maximum.
  - If length is then enabled and the next event will not clock length, the reload is one less (63 or 255). That holds whether or not this write is what enabled length.
  - A non-zero count is kept.
- **The extra clock:**
  - An NRx4 write that changes length-enable from 0 to 1, when the next event will not clock length and the count is not zero, decrements the count once.
  - If the count reaches zero without a trigger, the channel turns off at once. With a trigger, the reload rule above applies (one less than the maximum).
  - Writing the enable bit while it is already set never adds a clock.
- **Power (DMG):**
  - Length writes to NRx1 while the APU is off load the count, and that count is kept through power-on.
  - An NR52 write with bit 7 set while the APU is already on does not restart the sequence.
  - **Open point, not tested:** whether a count loaded *before* power-off survives it. Pan Docs says it does on DMG, and SameBoy's power-off clears it. Neither Gambatte nor SameSuite can tell the two apart: the reference passes every ROM either way. Blargg's `08-len ctr during power` would, but it is excluded (decision 8). The user chooses, and the choice is recorded with A2's result.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/memory/tests/apu_length.rs`, 23 Bus tests** (each loops over the four channels where it applies):
  - **The sequence:**
    - `power_on_is_followed_by_length_steps_on_odd_events`
    - `every_length_expires_after_that_many_length_steps` (lengths 1, 2, 37, max − 1, max)
    - `post_boot_events_start_at_step_zero_on_the_post_boot_div_phase`
  - **Length enable, NRx1 reloads and counting while off:**
    - `a_disabled_length_never_expires_and_enabling_it_resumes_the_count`
    - `an_nrx1_write_reloads_the_length_while_the_channel_plays`
    - `length_counts_while_the_channel_is_off`
  - **Trigger:**
    - `a_trigger_reloads_a_zero_length_to_the_maximum`
    - `a_trigger_keeps_a_nonzero_length`
    - `a_trigger_that_enables_length_before_a_non_length_event_loads_one_less`
    - `a_trigger_with_length_disabled_reloads_the_full_maximum`
    - `a_trigger_with_the_dac_off_still_reloads_a_zero_length`
  - **The extra clock:**
    - `enabling_length_before_an_event_that_does_not_clock_it_clocks_it_once`
    - `an_extra_clock_to_zero_turns_the_channel_off_at_once`
    - `only_turning_length_on_gives_an_extra_clock`
  - **Event sources:**
    - `a_div_write_while_bit_4_is_set_is_an_event`
    - `a_div_write_restarts_the_event_schedule`
    - `stop_resets_div_and_is_an_event_while_bit_4_is_set`
  - **Power:**
    - `power_on_in_the_m_cycle_before_bit_4_rises_skips_the_first_event` (1,022, 1,023 and 1,500)
    - `power_on_after_bit_4_falls_does_not_skip`
    - `power_on_restarts_the_sequence`
    - `powering_on_while_on_does_not_restart_the_sequence`
    - `events_do_nothing_while_off`
    - `length_written_while_off_is_kept_through_power_on`
- **`tests/apu_roms.rs`:**
  - **3 ignored ROM tests:**
    - `gambatte_sound_a2` runs all 32 and lists each result.
    - `samesuite_div_write_trigger`
    - `samesuite_div_write_trigger_10`
  - **7 runner self-tests on synthetic programs:**
    - the `LD B,B` signature detector, which must reject a `40` operand read and stop at its cycle cap;
    - reading expected results from file names;
    - digit reading cell by cell (black and white only);
    - glyphs read from 7A00;
    - the ROM list matching its manifest.
  - **Digit glyphs:** the runner reads each ROM's own glyphs from 7A00, so no GPL glyph data is held in the repository.
- **Manifests and scripts:**
  - `tests/fixtures/gambatte-sound.json` and `samesuite-apu.json` pin every ROM's SHA-256, plus each licence file's SHA-256 and git blob: SameSuite `LICENSE` blob `8229791d`, and gambatte-core `COPYING` blob `d511905c`.
  - `tests/scripts/run-gambatte-sound.ps1` and `run-samesuite-apu.ps1` check those hashes, then run the ignored tests.
  - The ROMs and licences are extracted under the ignored `target/test-roms/gambatte` and `target/test-roms/same-suite`.

**Against the current core (A1):**
- All 23 local tests fail.
- Both SameSuite ROMs report failure (`42`).
- Gambatte passes 17 of 32, all of them the "channel still on" half of a pair. Each one's partner, which needs the channel to turn off, fails.

**Validation** (a throwaway reference in a scratch worktree, 2026-12-06):
- **The reference passes everything:**
  - both SameSuite ROMs (`LD B,B` at 1,070,738 and 1,089,306 M-cycles) and all 32 Gambatte ROMs;
  - the workspace: 850 passed with 96 ignored without fixtures, and 946 passed with `--include-ignored`;
  - fmt and strict Clippy.
- **Fixture outputs:** all nineteen fixture scripts pass. The seventeen existing ones are identical to `main`'s baseline, line for line, once paths and timings are removed. That covers every Mooneye count and every game's smoke-test line.
- **Writing the reference settled three rules**, each checked against the ROMs:
  - the power-on skip and its starting step (SameBoy's model; without it, `div_write_trigger_10` fails);
  - the one-M-cycle-ahead sampling of DIV at power-on (without it, `ch2_late_reset_nr52_2b` fails);
  - length steps on odd events from power-on (the other phase passes only 19-21 of the 36 Gambatte ROMs).
- **31 of 34 deliberate breaks fail at least one test.** Every break applied, and none failed only by not compiling. They covered:
  - **the sequence:** length on even events, on every event or never; events on rising edges or from bit 13; post-boot step 1;
  - **expiry and counting:** expiry leaving the channel on, counting while disabled or only while the channel is on, CH3's length as 6 bits, CH1/CH2/CH4 one short, NRx1 ignored while playing, CH3's reload as 64;
  - **triggers:** no reload of zero, always the maximum, never one less, one less with length disabled, no reload with the DAC off;
  - **the extra clock:** missing, inverted, on every enabled write, reaching zero without turning the channel off;
  - **event sources:** no DIV-write event, no STOP event;
  - **power:** power-on keeping the old step or restarting it while already on; the skip sampling DIV in the same M-cycle, starting at step 0, or advancing on the next event; length writes ignored while off, or NRx1 written whole while off.
- **The three survivors:**
  - **Events processed while off:** equivalent. Power-off clears every enable bit, and power-on restarts the sequence.
  - **Power-on never skips but still starts one step in:** equivalent for length, whose steps fall the same way. It would differ for the sweep's steps, so A2b must test it.
  - **Power-off clearing the lengths:** the open point above, deliberately untested.
- **The first break run was discarded.** It reported test failures as compile errors, and a stopped run kept writing into the same file. The numbers above come from a clean rerun.
- **The run found three gaps before the final run,** and each now has a test:
  - a trigger with length disabled reloading one less;
  - a trigger with the DAC off not reloading;
  - an NR52 write with bit 7 set while on restarting the sequence.

## A2 result (2026-12-07, [#104](https://github.com/Lorithan/gameboy-emu/issues/104))

The user's implementation is in `src/memory/apu.rs`, with the DIV-APU edge detected in `Bus` and DIV's look-ahead in `Timer`.

- **Layout:**
  - **Timer:** `apu_clock_bit()` reports DIV bit 4 (counter bit 12). `apu_skip_bit()` reports the same bit one M-cycle ahead, with a wrapping add.
  - **Bus:** `with_serial_clock`, which already wraps counting, DIV writes and STOP, compares the bit before and after and calls `Apu::div_apu_tick` on a falling edge. APU writes carry the look-ahead bit for NR52's power-on.
  - **APU:**
    - `FrameStep` is the 8-step sequence. Length runs on even steps from power-on, the sweep on 2 and 6, and the envelope on 7. Sweep and envelope are stubs until A2b and A3.
    - `skip_next_event` is set at power-on from the look-ahead bit.
    - `next_event_clocks_length()` combines the step with a pending skip. All four NRx4 writes use it.
  - **Channels:** a shared `ChannelCore` (on flag and `LengthCounter`). `LengthCounter::write_control` applies the extra clock and the trigger reload.
- **The user's choice on the open point:** **power-off keeps the length counts** (Pan Docs' DMG behaviour). Power-off clears only the enable bits. No pinned ROM tells the two models apart, so this rests on Pan Docs.
- **Checks on the implementation:**
  - fmt and strict Clippy are clean.
  - The workspace passes **851 with 96 ignored** without fixtures, and **947, 0 failed** with `--include-ignored`. That is the reference's count plus one new test.
  - **Both SameSuite ROMs pass,** at the reference's M-cycle counts (1,070,738 and 1,089,306), and so do **all 32 Gambatte ROMs**.
  - All nineteen fixture scripts pass. The seventeen existing ones are identical to `main`'s baseline once paths and host timings are removed.
- **Bugs the tests caught during implementation:**
  - NRx1's length masked to 5 bits;
  - length writes dropped while off;
  - power-on not restarting the sequence;
  - the skip looked ahead only in the M-cycle before bit 4 rose;
  - NRx4 writes ignored a pending skip.
- **Test added during implementation:** `apu_writes_in_the_last_m_cycle_before_the_div_counter_wraps_are_accepted`. A review found that the look-ahead could overflow `u16` at counter 0xFFFC, which panics in debug builds. The test writes APU registers at that phase. It fails with "attempt to add with overflow" against an unwrapped add in a scratch copy, and passes on the user's code. The power-on result at that phase (2,047 mod 2,048) stays unpinned.
- **Not yet modelled, owned by later slices:** the sweep (A2b, [#117](https://github.com/Lorithan/gameboy-emu/issues/117), which must also tell a skip from starting one step in) and the envelope (A3).

## A2b test contract (proposed 2026-12-07, [#117](https://github.com/Lorithan/gameboy-emu/issues/117))

**Names:** none beyond what exists.
- The tests use `Bus::read`, `Bus::write` and `Bus::advance_mcycle`, and observe only NR52 bit 0.
- How the sweep keeps its timer, shadow period and negate flag is the user's choice.
- **Proposed, not agreed: a per-M-cycle APU hook.** The one-M-cycle overflow delay below needs the APU to act on an M-cycle with no DIV-APU event. The reference calls `Apu::advance_mcycle()` at the start of `Bus::advance_mcycle`, before the timer ticks, and it applies an overflow left pending by the previous M-cycle's event. A3 needs the same hook to run the channels, so A2b adds it early. Where it goes and what it is called are the user's choice.

**Behaviour pinned.** Sources: Pan Docs (Audio Details: Pulse channel with sweep; Obscure Behavior) and Gambatte's four `ch1_init_reset_sweep_counter_timing_nr52` ROMs. SameBoy `Core/apu.c` (MIT) was read for the timing.
- **When the sweep is clocked:** on DIV-APU steps 2 and 6. After an aligned power-on these are events 3, 7, 11, ...; after a skipped power-on they are one event later. A DIV write that makes an event on step 2 or 6 clocks the sweep too.
- **Trigger:**
  - The period is copied into the shadow period, and the sweep timer is loaded with the pace, or with 8 if the pace is 0.
  - The sweep is enabled if the pace or the shift is non-zero.
  - The negate flag (below) is cleared.
  - If the shift is non-zero, the calculation and overflow check run at once. An overflow turns CH1 off.
- **The calculation:** the shadow period, plus or minus (negate, NR10 bit 3) the shadow shifted right by the shift. A result above 0x7FF is an overflow; exactly 0x7FF is not. Negate can never overflow.
- **A sweep clock:**
  - The timer counts down. At zero it reloads from NR10's pace, or with 8 if the pace is 0, so a pace written meanwhile waits for that reload.
  - At the reload, if the sweep is enabled and the pace is non-zero, the calculation runs. An overflow turns CH1 off.
  - Without an overflow and with a non-zero shift, the result is written to the shadow and to the period, and the calculation runs again on it, again only to check for overflow. With shift 0, nothing is written back.
- **The overflow delay:**
  - With shift 0, an overflow at a sweep clock turns CH1 off one M-cycle after the event: NR52 still shows it on after the event's M-cycle and off after the next (Gambatte `_nr52_1` and `_2`).
  - With a non-zero shift, hardware calculates for longer. SameBoy models it as the shift plus one or two M-cycles, and no pinned DMG test measures it. The tests only require CH1 on just before the event and off within 8 M-cycles. That slack also covers the trigger's overflow check.
- **Negate, then add:** after at least one calculation in negate mode since the trigger (the trigger's own check counts), an NR10 write that clears negate turns CH1 off at once. Clearing it before any such calculation does not.
- **Open point, not tested:** whether a sweep disabled at the trigger (pace and shift both 0) starts sweeping when NR10 is written later. Pan Docs' enabled flag says no. SameBoy has no such flag and would sweep. No pinned ROM tells them apart.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/memory/tests/apu_sweep.rs`, 17 Bus tests:**
  - **Timing:**
    - `an_overflow_at_a_sweep_clock_turns_ch1_off_one_m_cycle_after_the_event`
    - `sweep_clocks_fall_on_events_3_and_7_of_every_8`
    - `the_pace_counts_sweep_clocks` (paces 1-7)
    - `a_pace_written_mid_count_waits_for_the_reload`
    - `a_trigger_with_pace_zero_waits_eight_sweep_clocks`
    - `a_reload_with_pace_zero_calculates_nothing_and_waits_eight_sweep_clocks`
    - `power_on_with_a_skip_moves_the_sweep_clocks_one_event_later` (power-on at 1,022, 1,023 and 1,500, as in A2)
    - `a_div_write_on_a_sweep_step_clocks_the_sweep`
  - **The calculation:**
    - `pace_zero_never_sweeps`
    - `each_calculation_writes_the_new_period_back_and_checks_the_next_one`
    - `shift_zero_checks_overflow_but_never_writes_back`
    - `the_sweep_works_from_the_period_at_the_trigger`
    - `a_trigger_with_a_nonzero_shift_checks_overflow_at_once` (including exactly 0x7FF)
    - `negate_never_overflows`
  - **Negate, then add:**
    - `clearing_negate_after_a_negate_calculation_turns_ch1_off_at_once`
    - `clearing_negate_before_any_negate_calculation_keeps_ch1_on`
    - `a_trigger_forgets_earlier_negate_calculations`
- **`tests/apu_roms.rs`:** `gambatte_sound_a2b` runs the four ROMs with A2's runner (16 × 17,556 M-cycles, digits read from the screen). The A2 list and the new one share `run_gambatte_list`. The runner self-tests now cover both lists, and so does the manifest check.
- **`tests/fixtures/gambatte-sound.json`:** the four ROMs are added with their SHA-256 (36 entries). Same source, licence and runner limits as A2; the latest LCD-on of all 36, M-cycle 19,290, already included them. `run-gambatte-sound.ps1` runs both lists.

**What the ROMs check:** each one sets pace 2, add, shift 0 and period 0x700 (which overflows at the first calculation), triggers CH1 and reads NR52 after a timed wait. `_1` and `_2` differ by one `nop`, and on DMG they fall either side of the overflow: on, then off. `_3` and `_4` read 844 M-cycles later and expect off on DMG.

**Against the current core (A2):**
- 13 of the 17 local tests fail (855 passed, 13 failed, 97 ignored in the workspace). The 4 that pass only require CH1 to stay on.
- Gambatte A2b passes 1 of 4: `_1`, which expects CH1 on.

**Validation** (a throwaway reference in a scratch worktree on `5f3cd16`, 2026-12-07):
- **The reference passes everything:**
  - all 4 A2b Gambatte ROMs, and still all 32 of A2's and both SameSuite ROMs;
  - the workspace: 868 passed with 97 ignored without fixtures, and 965 with `--include-ignored`;
  - fmt and strict Clippy.
- **Fixture outputs:** all nineteen fixture scripts pass. Against A2's output, the only change is the four new ROMs; every Mooneye count and smoke-test line is identical.
- **The ROMs settled the delay:** with the overflow applied at the event, `_1` fails (off one M-cycle early). With the one-M-cycle delay, all four pass.
- **26 of 28 deliberate breaks fail at least one test.** Every break applied and compiled. They covered:
  - **timing:** no sweep clocks, clocks on steps 0 and 4 or on every length step, the overflow applied at the event or two M-cycles after it, or never applied, power-on starting one step in instead of skipping;
  - **the timer:** 1 instead of 8 for pace 0 at the trigger or at a reload, an NR10 write reloading it, a reload one too long, a trigger loading one short, pace 0 still calculating at a reload;
  - **the calculation:** no write-back, no second check, the live period instead of the shadow, a trigger keeping the old shadow, shift 0 writing back, a shift one too far, negate adding, 0x7FF counted as an overflow;
  - **the trigger check:** missing, or run with shift 0;
  - **negate, then add:** missing, firing without a negate calculation, or surviving a retrigger.
- **The two survivors:**
  - **The sweep always enabled at the trigger:** the open point above, deliberately untested.
  - **A trigger keeping an overflow left pending by the same M-cycle's event:** a retrigger in the one M-cycle between an event and its overflow. Nothing pins what hardware does, so it is untested.
- **The first run found one gap,** which now has a test: pace 0 at a reload after the trigger (loading 1 instead of 8, or still calculating). Both are caught by `a_reload_with_pace_zero_calculates_nothing_and_waits_eight_sweep_clocks`.

## A2b result (2026-12-07, [#117](https://github.com/Lorithan/gameboy-emu/issues/117))

The user's implementation is in `src/memory/apu.rs`, with the per-M-cycle hook called from `Bus::advance_mcycle`.

- **Layout:**
  - **`SweepState`** (next to the NR10 register type `Sweep`): the shadow period, the timer, the enabled flag and the negate-used flag.
    - `trigger` and `tick` return a `#[must_use]` `SweepOutcome` (`Unchanged`, `NewPeriod`, `Overflow`). The channel acts on it.
    - `calculate` returns `None` on an overflow.
  - **CH1:**
    - `write_nr10` applies the negate-then-add rule.
    - `tick_sweep` is called on steps 2 and 6. It writes a new period back, or marks the overflow pending.
    - `advance_mcycle` turns CH1 off for a pending overflow.
    - Trigger and power-off clear the pending overflow, and power-off resets `SweepState`.
  - **Hook (the proposal, now agreed in code):** `Apu::advance_mcycle()` runs first in `Bus::advance_mcycle`, before the timer ticks. So an overflow at M-cycle *N*'s event shows from M-cycle *N* + 1.
- **Checks on the implementation:**
  - fmt and strict Clippy are clean.
  - The workspace passes **868 with 97 ignored** without fixtures, and **965, 0 failed** with `--include-ignored`. Those are the reference's counts.
  - All 4 A2b Gambatte ROMs, all 32 A2 ROMs and both SameSuite ROMs pass.
  - All nineteen fixture scripts pass, with output identical to the reference's once host timings are removed. The reference's output differed from A2's only by the four new ROMs, so every Mooneye count and smoke-test line is unchanged.
- **Bugs the tests caught during implementation:**
  - the sweep timer starting at 0 after boot, which underflowed at the first sweep step (a debug-build panic in 71 tests);
  - the trigger's overflow result being dropped;
  - the per-M-cycle hook placed after the timer ticks, which left no delay.
- **The open point stays open:** a sweep disabled at the trigger stays disabled (Pan Docs' enabled flag), untested.
- **Clearing a pending overflow at the trigger** is the user's choice for the unevidenced same-M-cycle retrigger case.

## A3a test contract (proposed 2026-12-07, [#105](https://github.com/Lorithan/gameboy-emu/issues/105))

**Names (agreed in "A3 split and the audio interface"):**
- `StereoFrame { left: f32, right: f32 }`, public, with `Clone`, `Copy` and `PartialEq`. Which module it lives in is the user's choice; the tests never name it.
- On `System`:
  - `drain_audio_frames(&mut self, out: &mut Vec<StereoFrame>)`
  - `audio_frames_available(&self) -> usize`
  - `audio_frames_dropped(&self) -> u64`
- The tests in `src/system/tests` write registers and advance M-cycles through `System`'s `Bus` directly, as the other `System` tests do. They read frames only through the three methods.
- Until those methods exist, the new tests do not compile. That is expected, because the contract adds the API.

**Behaviour pinned:**
- **One frame per M-cycle**, produced by `Bus::advance_mcycle`, including the CPU's own M-cycles. STOP produces none, because it does not advance the Bus. Hardware's clock stops too, and A6's pacing must allow for it.
- **The level of each channel** until A3b-A3e: +15 if its DAC is on, whether or not the channel is on (decision 2: 15 − 2·0), and 0 if its DAC is off.
  - The DAC is on when NRx2 & F8 ≠ 0 for CH1, CH2 and CH4, and when NR30 bit 7 is set for CH3.
- **Mixing:**
  - The left side sums the channels with NR51 bits 4-7 set (CH1-CH4), and the right side sums bits 0-3.
  - Each side is multiplied by its NR50 volume plus 1: bits 4-6 for the left, bits 0-2 for the right. The VIN bits 7 and 3 are ignored.
  - Each side is then exactly `sum as f32 / 480.0`, so four DACs at full volume give exactly 1.0. Tests compare values for equality, which pins that formula. Multiplying by `1.0 / 480.0` can round differently.
- **Timing of a write:** a register write between M-cycles shows in the frame of the next M-cycle.
- **Power:** while the APU is off every frame is (0.0, 0.0), and frames keep coming. Power-on leaves every DAC off.
- **Post-boot:** CH1's DAC is on and routed to both sides at volume 8, so the post-boot frame is (0.25, 0.25).
- **The buffer:**
  - It holds at most **70,224 frames** (four video frames).
  - On overflow it drops the oldest frames and counts each one. The count is cumulative and draining never resets it.
  - Draining appends every frame in order and empties the buffer, and `audio_frames_available` reports what a drain would return.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/system/tests/audio.rs`, 15 tests:**
  - **Frames:**
    - `every_m_cycle_produces_one_frame`
    - `cpu_m_cycles_produce_frames_and_stop_produces_none`
    - `drain_appends_to_what_the_caller_holds`
    - `frames_from_a_fresh_system_start_at_boot`
  - **Levels and mixing:**
    - `the_post_boot_mix_is_ch1_s_dac_on_both_sides_at_volume_8`
    - `each_dac_on_contributes_fifteen_and_off_contributes_nothing`
    - `a_dac_counts_whether_or_not_its_channel_is_on`
    - `nr51_routes_each_channel_to_each_side` (all 256 values)
    - `routing_and_dacs_combine` (16 DAC sets × 6 routings)
    - `nr50_scales_each_side_by_its_volume_plus_one_and_vin_is_ignored` (all 256 values)
    - `full_scale_is_exactly_one`
    - `a_write_shows_in_the_frame_of_the_next_m_cycle`
    - `powered_off_the_apu_outputs_silence_and_keeps_producing_frames`
  - **The buffer:**
    - `an_undrained_buffer_keeps_the_newest_frames_and_counts_the_rest`
    - `the_dropped_count_accumulates_across_drains`
- **`tests/apu_roms.rs`: the runner learns Gambatte's audio rule.**
  - **Expected result:** `expected_audio` reads `audio0` or `audio1` from the name's DMG part.
  - **The judgement:** `run_gambatte` now returns the screen's digits and whether the last 17,556 native-rate frames are all identical. Gambatte compares the samples of its last `runFor` call, which ends at a video frame's end, so the two windows can differ in phase. That matters only if a ROM's output changes partway through its last frame.
  - **Self-tests:** two new ones, for the name parsing and the identical-samples rule.
  - **ROM lists:** `GAMBATTE_A3B` (69) and `GAMBATTE_A3C` (20) are run by the ignored `gambatte_audio_a3b` and `gambatte_audio_a3c`. They are not in `run-gambatte-sound.ps1`'s filter yet; A3b and A3c add them as their gates.
- **`tests/fixtures/gambatte-sound.json`:** the 89 DMG audio ROMs are pinned from the same c-sp v7.0 zip, with the same licence (125 entries), and the manifest records the audio rule. The script verifies all 125 hashes.

**Against the current core (A2b):** the new tests do not compile. The three `System` methods do not exist.

**Validation** (a throwaway reference in a scratch worktree on `59c6522`, 2026-12-07):
- **The reference passes everything:**
  - all 15 local tests and the 9 runner self-tests;
  - the workspace: 885 passed with 99 ignored without fixtures, and 982 with `--include-ignored` (skipping the two audio lists);
  - fmt and strict Clippy.
- **Fixture outputs:** all nineteen scripts pass. The only change from A2b's output is the Gambatte script's hash line (36 → 125 ROMs), so every Mooneye count and smoke-test line is unchanged.
- **The audio baselines** (as expected, with no waveforms): 41 of A3b's 69 and 9 of A3c's 20 pass. Those are exactly the `audio0` ROMs, and every `audio1` ROM fails.
- **20 of 20 deliberate breaks fail at least one test.** They covered:
  - mono output;
  - NR51's nibbles swapped, or a wrong routing bit;
  - NR50 without the +1, with its sides swapped, or reading a VIN bit;
  - a DAC that is off contributing 15, CH3's DAC ignored, CH2's DAC ignoring the direction bit, or CH1 counting only while on;
  - a level of 16, or normalizing by 512;
  - dropping the newest frames, not counting drops, a capacity of three video frames, or draining resetting the count;
  - draining that clears the caller's vector or keeps the frames;
  - no frames while off, or two frames per M-cycle.

## A3a result (2026-12-07, [#105](https://github.com/Lorithan/gameboy-emu/issues/105))

The user's implementation:
- **`src/audio.rs`** holds the public `StereoFrame`.
- **`src/memory/apu/mixer.rs`** holds the mixer and the buffer:
  - `mix` takes each channel's output, `Panning` and `MasterVolume`. It sums signed `15 − 2d` per routed channel, scales each side by its volume plus 1, and divides by 480.
  - `FrameBuffer` holds at most 70,224 frames, in a `VecDeque` allocated once. It drops the oldest frame when full and counts it.
- **Each channel** reports `output() -> Option<u8>`: `None` with its DAC off, `Some(0)` with it on until A3b-A3e give it a level.
- **`registers.rs`** wraps NR51 in `Panning` and NR50 in `MasterVolume`, keeping the VIN bits for exact read-back.
- **`Apu::advance_mcycle`** applies CH1's pending overflow, then mixes one frame and pushes it.
- **`System` and `Bus`** pass the three methods through, as `frame()` does.

This came after a separate refactor, `9dfc177`, which split the APU into `registers` and `channels` modules (pulse, sweep, wave, noise, envelope, length) with no change in behaviour. That was checked by identical counts and fixture output.

**Checks on the implementation:**
- fmt and strict Clippy are clean.
- The workspace passes **885 with 99 ignored** without fixtures, and **982, 0 failed** with `--include-ignored`, skipping the two audio lists. These are the reference's counts.
- All nineteen fixture scripts pass, with output identical to the reference's.
- The audio baselines are as expected: 41 of A3b's 69 and 9 of A3c's 20, exactly the `audio0` ROMs.

**Order within an M-cycle, recorded for A3b:**
- The frame is mixed after the pending overflow is applied, so sound and NR52 agree.
- It is mixed before the M-cycle's timer ticks, so a DIV-APU event shows in the next M-cycle's frame.
- A3b's contract measures whether the ROMs need anything else.

## A3b test contract (proposed 2026-12-07, [#118](https://github.com/Lorithan/gameboy-emu/issues/118))

**Names:** none beyond what exists.
- The tests write registers through `System`'s `Bus` and read frames through the three agreed `System` methods, as A3a's do. The sweep test uses the A2b `Bus` helpers.
- How the channels keep their step timer, duty step and latched bit is the user's choice.

**What the ROMs measure:**
- All 69 drive CH1 or CH2 and judge only whether the samples of the last video frame are all identical (`audio0`) or not (`audio1`).
- The duty and `init_pos` ROMs set a period, wait, then retrigger every 144 M-cycles at period 0x0C0 or 0x0C1, too slow ever to step again. Between retriggers they toggle NRx2 between 0x80 and 0xC0. So each ROM reads the one bit latched at the channel's last duty step before that: silence if it was low, a square wave from the toggling volume if it was high.
- The sweep and length audio ROMs time a channel's end against a register write, as the A2 and A2b screen ROMs do.

**Behaviour pinned.** Sources: Gambatte's 69 A3b audio ROMs, Pan Docs (Audio Details: pulse channels and Obscure Behavior; FF13), and SameBoy `Core/apu.c` (MIT) for what no ROM measures. **ROM** marks a rule that one or more of the ROMs fail without.
- **The step timer (ROM):** a duty step every 2048 − period M-cycles. At each step the duty step advances by one (mod 8), and the output bit is latched from the current NRx1 duty and the new step.
- **The duty patterns (ROM),** for steps 0-7:
  - duty 0: `0000 0001`
  - duty 1: `1000 0001`
  - duty 2: `1000 0111`
  - duty 3: `0111 1110`
- **A trigger of a channel that is off (ROM):** the first step comes (2048 − period) + 2 M-cycles after the write, so it shows in frame (2048 − period) + 2. Every duty ROM fails with +1 or +3.
- **A retrigger of a running channel:** the duty step and its latched bit are kept (Pan Docs: the duty step resets only at APU power-off). The step timer restarts, with the next step (2048 − period) + 1 M-cycles after the write. The +1 is from SameBoy (one M-cycle shorter than the off case). No ROM tells +0, +1 and +2 apart, because their retriggers never reach a step.
- **The latched bit (ROM):** an NRx1 duty change shows from the next step, not at once. Reading the duty live fails two `duty0_to_duty3` ROMs.
- **A period write** takes effect when the step timer next reloads, so the current step keeps its length (Pan Docs, FF13).
- **APU power-off (ROM)** returns both duty steps to 0 and their latched bits to low. 17 ROMs fail without this.
- **The output:** with its DAC on, a channel's digital output is its volume while the channel is on and the latched bit is high, and 0 otherwise. Until A3c's envelope, the volume is NRx2's initial volume, loaded at each trigger. A channel that is off (here, a sweep overflow at the trigger) reads a steady 0.
- **CH1 after boot (ROM):** the boot sound leaves CH1 running with period 0x7C1 (63 M-cycles a step), duty 2, on duty step 2 with its bit low, and its next step 7 M-cycles after hand-off.
  - All eight `ch1_init_pos` ROMs pass with this. A duty step of 1 or 3 fails some, and so does any other timer phase.
  - The post-boot period must be 0x7C1, not 0: the ROMs rewrite only NR14's high bits, so NR13's 0xC1 survives.
  - CH1's post-boot volume is not pinned here. The tests retrigger before they read a high bit. A3c may pin it.
- **The CH1 sweep (ROM, `ch1_init_reset_sweep_counter_timing_4`):** a sweep clock in the M-cycle right after a trigger write does not count against the newly loaded sweep timer. A trigger one M-cycle earlier does see it. An NR10 write in the same place still takes effect before the clock, as A2b pinned.
- **Order within an M-cycle:**
  1. CH1's pending overflow is applied.
  2. The step timers count, and any step latches its bit.
  3. The frame is mixed.
  4. The timer ticks, and any DIV-APU event follows.

  This order passes every ROM. Mixing before the step timers fails the local tests by one frame.

**Left open (no ROM or test pins them; the user's choice):**
- **Silence until the first step after a trigger from off.** SameBoy does this, and Pan Docs says the first step after power-on plays as 0. After power-off the latched bit is low anyway, so it only matters for a channel that stopped on a high bit and is triggered again.
- **Whether the step timer runs while the channel is off but its DAC is on.** SameBoy says it does on DMG.
- **NRx2 writes while a channel plays** ("zombie mode") belong to A3c. The ROMs' toggling only makes a high bit audible, so A3b does not depend on it.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/system/tests/audio_pulse.rs`, 11 tests,** comparing exact frames:
  - `a_trigger_takes_the_first_duty_step_period_plus_two_m_cycles_later` (periods 0x7FF, 0x7F0, 0x700)
  - `each_duty_plays_its_eight_step_pattern`
  - `ch2_plays_the_same_waveform`
  - `a_duty_change_waits_for_the_next_step`
  - `a_period_write_applies_from_the_next_step`
  - `the_volume_at_the_trigger_scales_the_high_steps` (volumes 15, 7, 1 and 0)
  - `a_retrigger_keeps_the_duty_step_and_restarts_the_step_timer`
  - `retriggering_faster_than_the_period_holds_the_duty_step`
  - `powering_the_apu_off_returns_the_duty_step_to_zero`
  - `a_channel_that_is_off_outputs_zero_while_its_dac_is_on`
  - `after_boot_ch1_is_part_way_through_a_slow_duty_wave` (retriggered after 132, 133, 384 and 385 M-cycles)
- **`src/memory/tests/apu_sweep.rs`, 1 test:** `a_sweep_clock_in_the_m_cycle_after_a_trigger_is_not_counted`.
- **`src/system/tests/audio.rs`:** `an_undrained_buffer_keeps_the_newest_frames_and_counts_the_rest` now power-cycles the APU first, because CH1 still plays after boot and that test runs long enough to reach a high bit. The module comment says so.
- **`tests/scripts/run-gambatte-sound.ps1`** now also runs `gambatte_audio_a3b`, so all 69 ROMs gate A3b.

**Against the current core (A3a):** 11 of the 12 new tests fail. `a_channel_that_is_off_outputs_zero_while_its_dac_is_on` already passes, because every channel outputs 0 today. The ROM baseline is 41 of 69.

**Validation** (a throwaway reference in a scratch worktree on `7d70f61`, 2026-12-07):
- **The reference passes all 69 A3b ROMs,** with all 32 A2 and all 4 A2b ROMs still passing.
- **It also passes all 12 new tests and every earlier one:** 897 passed with 99 ignored without fixtures, and 995, 0 failed, with `--include-ignored` (skipping only `gambatte_audio_a3c`).
- **How the constants were found:**
  - The +2 for a trigger from off was the only value that passes, out of 0-4.
  - The post-boot phase was solved from `ch1_init_pos_1` and `_2`, where one nop moves the result. It then passed all eight `init_pos` ROMs.
  - The sweep rule was the one remaining failure. Logging the events showed the trigger landing in the M-cycle before a sweep clock.
- **19 of 21 deliberate breaks fail at least one test.** They covered:
  - **trigger timing:** a trigger from off at +1 or +3, and a retrigger at +0 or +2;
  - **steps:** a step every 2049 − period, the duty read live instead of latched, two duty rows swapped, mixing before the step timers, CH2 never stepping;
  - **the duty step:** reset by a retrigger, or kept across power-off;
  - **periods and output:** a period write reloading the timer at once, the volume ignored, a channel that is off still playing;
  - **after boot:** duty step 1 or 3, and the next step 6 or 8 M-cycles away;
  - **the sweep:** the clock after a trigger counted.
- **The two survivors** are the open points above: no silence before the first step, and a step timer that stops while the channel is off. Neither is pinned, deliberately.

## A3b result (2026-12-07, [#118](https://github.com/Lorithan/gameboy-emu/issues/118))

The user's implementation is in `src/memory/apu/channels/pulse.rs`, with CH2's tick added to `Apu::advance_mcycle`.

- **Layout:**
  - **`Pulse`** holds the step counter (counting down from 2048 − period), the duty step and the latched bit. `Duty` gives each pattern's bit for a step. A trigger reloads the counter with +1 if the channel was on and +2 if it was off. Power-off clears the duty step and the latched bit.
  - **`PulseChannel`** steps the counter only while the channel is on, which settles the open point: the step timer stops while a channel is off. Its output is `None` with the DAC off, 0 with the channel off, and the latched bit times the volume otherwise.
  - **CH1 after boot** starts with period 0x7C1, duty step 2, its bit low and 7 M-cycles to the next step.
  - **`SweepClockGate`** (`Idle`, `Triggered`, `Ignoring`) implements the sweep rule. The trigger sets `Triggered`, `advance_mcycle` moves it on, and `tick_sweep` drops a clock while it is `Ignoring`.
- **A cleanup along the way:** `ChannelCore::write_nrx4` no longer turns the channel on, and loses its `dac_on` parameter. Each channel's `trigger()` already set the final state, so behaviour is unchanged, and `trigger()` can now see whether the channel was already on.
- **Checks on the implementation:**
  - fmt and strict Clippy are clean.
  - The workspace passes **897 with 99 ignored** without fixtures, and **995, 0 failed** with `--include-ignored` (skipping only `gambatte_audio_a3c`). These are the reference's counts.
  - All 69 A3b ROMs, all 32 A2 and all 4 A2b ROMs pass. A3c's baseline is unchanged at 9 of 20.
  - All nineteen fixture scripts pass. With host timings removed, the output is identical to A3a's except that the Gambatte script now also runs `gambatte_audio_a3b`.
- **Bugs the tests caught during implementation:**
  - CH1's post-boot bit high, which failed eight A3a tests;
  - a channel that is off still playing its latched bit;
  - CH2 never stepping;
  - a channel with its DAC off reporting digital 0 instead of no output;
  - the counter running while the APU was off.
- **Left for A3c:** the volume is still read live from NRx2's initial volume, not loaded at the trigger. A3b does not depend on it, and A3c's envelope needs a current volume anyway.
- **Still open:** silence until the first step after a trigger from off is not implemented, and nothing pins it.

## A3c test contract (proposed 2026-12-07, [#119](https://github.com/Lorithan/gameboy-emu/issues/119))

**Names:** none beyond what exists.
- The new tests are Bus tests in `src/memory/tests/apu_envelope.rs`. As in `apu_length` and `apu_sweep`, they write DIV and power-cycle the APU to fix the DIV-APU phase, and they read frames through the Bus's audio drain.
- How the envelope keeps its volume and timer is the user's choice. **Proposed:** one envelope type shared by CH1, CH2 and CH4. CH4's envelope cannot be heard until A3e gives it a waveform, so A3e tests it.

**What the ROMs measure:**
- All 20 play CH2 at volume 0 with the envelope rising, pace 1 (NR22 = 0x09), and later write NR22 = 0x08.
- Sound means the first envelope step (0 → 1) came before that write, and silence means it did not. So they pin when the first step comes after a trigger, and that the pace-0 write stops the envelope.
- Each ROM pair moves the trigger or the write by one M-cycle across a DIV-APU event. The four `ch2_init_env_counter_timing` ROMs do not power-cycle the APU, so they also pin the post-boot DIV-APU phase.

**Behaviour pinned.** Sources: Gambatte's 20 A3c ROMs, Pan Docs (Audio Details: the envelope; Obscure Behavior), and SameBoy `Core/apu.c` (MIT) for what no ROM measures. **ROM** marks a rule that one or more of the ROMs fail without.
- **When the envelope is clocked (ROM):** on DIV-APU step 7, for a channel that is on.
- **A trigger:**
  - The volume is loaded from NRx2's initial volume.
  - The timer is loaded with the pace.
  - **(ROM, Pan Docs)** If the next event is step 7, the timer is loaded with the pace plus 1.
- **At a step-7 event:**
  - With NRx2's pace (as it is now) non-zero, the timer counts down.
  - At 0 it reloads from the pace, and the volume moves one step in NRx2's direction. It stops at 15 going up and at 0 going down (Pan Docs).
  - The new volume shows from the next M-cycle's frame. Stepping on step 6, or one M-cycle late, fails the tests.
- **A pace-0 write stops the envelope (ROM):** writing NRx2 with pace 0 while a channel plays stops any further steps. A write in the M-cycle before a step-7 event stops that event's step. A write after it is too late for that one.
- **A trigger in the M-cycle just before a DIV-APU event acts as if written just after that event,** for the envelope (and A3b's sweep):
  - **(ROM, `reset_11` and `_12`)** the "next event is step 7" check looks at the event after it. Three ROMs fail without this rule.
  - That event does not count against the new envelope timer. This is the same as A3b's sweep gate, and it is what SameBoy does. No ROM triggers there.
  - **It does not apply to A2's length extra clock.** Applying it there fails `ch2_init_reset_length_counter_timing_2`.
- **The post-boot DIV-APU step is 1, not 0 (ROM).** A2 assumed Pan Docs' "starts at the beginning", which no ROM checked, because every A2 ROM power-cycles the APU. The four ROMs that do not power-cycle fail with step 0 or 2. The first event after boot still falls 1,294 M-cycles in.
  - A2's `post_boot_events_start_at_step_zero_on_the_post_boot_div_phase` becomes `..._step_one_...`. It now enables length just before event 1, so the extra-clock rule tells the step's parity.
- **NRx2 writes while a channel plays ("zombie mode"):**
  - **Pinned (Pan Docs: the one behaviour consistent on all units):** if NRx2 holds increase with pace 0 (low nibble 8) and the new value does too, the volume goes up by 1, wrapping 15 to 0.
  - **Pinned:** a write of a new initial volume with the same direction and non-zero pace changes nothing until the next trigger (the ROMs' 0x09 → 0x08 write also leaves the volume alone).
  - **Left open:** every other case (changing direction, or pace from 0 to non-zero). Pan Docs calls them inconsistent across DMG units.

**Left open (not pinned):**
- **CH1's post-boot volume and envelope phase.** The reference uses volume 0. A wrong value would only add a short tail of the boot sound at start-up. No ROM measures it.
- **A pace changed between two non-zero values mid-count.** The reference applies it at the next reload.
- **CH4's envelope** is tested in A3e.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/memory/tests/apu_envelope.rs`, 13 tests.** Each frame is checked exactly against the A3b waveform at period 0x7FF and duty 3, whose steps are known every M-cycle:
  - `the_envelope_steps_on_step_7_events` (CH1 and CH2)
  - `the_pace_counts_step_7_events` (paces 1-7)
  - `decreasing_steps_down_and_stops_at_zero`
  - `increasing_stops_at_fifteen`
  - `pace_zero_never_steps`
  - `a_trigger_before_a_step_7_event_waits_one_more`
  - `a_trigger_in_the_m_cycle_before_an_event_looks_past_it`
  - `an_event_in_the_m_cycle_after_a_trigger_does_not_count`
  - `writing_pace_zero_stops_the_envelope`
  - `writing_08_after_pace_zero_increase_adds_one`
  - `other_nrx2_writes_while_playing_keep_the_volume`
  - `a_retrigger_reloads_the_volume_and_the_timer`
  - `after_boot_the_first_event_is_step_1`
- **`src/memory/tests/apu_length.rs`:** the post-boot test is rewritten as above.
- **`tests/scripts/run-gambatte-sound.ps1`** now also runs `gambatte_audio_a3c`.

**Against the current core (A3b):** 12 of the 13 envelope tests fail (`pace_zero_never_steps` passes, since nothing steps yet), and so does the rewritten post-boot length test. The ROM baseline is 9 of 20.

**Validation** (a throwaway reference in a scratch worktree on `0548119`, 2026-12-07):
- **The reference passes all 20 A3c ROMs,** with all 69 A3b, 32 A2 and 4 A2b ROMs still passing.
- **It passes the 13 new tests and every earlier one:** 910 passed with 99 ignored without fixtures, and 1,009, 0 failed, with `--include-ignored` (nothing skipped now).
- **How the rules were found:**
  - Logging each ROM's trigger, write and DIV-APU events showed that the step-7 event decides 16 of the 20 ROMs.
  - The remaining four were the post-boot ROMs, one event earlier in our numbering, and `reset_11` and `_12`, whose trigger falls in the M-cycle before a step-6 event.
  - A delay after the step-7 event made no difference to the count, and the exact-frame tests pin it at none.
- **18 of 18 deliberate breaks fail at least one test.** They covered:
  - **when:** stepping on step 6, one M-cycle late, a post-boot step of 0, 2 or 7;
  - **the trigger:** no +1 before a step-7 event, +2, no look-past, no gate for the next M-cycle's event, a retrigger keeping the volume;
  - **the step:** wrapping instead of clamping, the direction ignored, a reload one too long, the pace read only at the trigger, CH1 never stepping;
  - **NRx2 writes:** the volume read live from NRx2, a write setting the volume, no zombie +1.

## A3c result (2026-12-07, [#119](https://github.com/Lorithan/gameboy-emu/issues/119))

The user's implementation:
- **`Envelope`** (`channels/envelope.rs`) now keeps the current volume and timer. CH4 will use it in A3e.
  - `trigger(extra_tick)` loads the volume and the pace, or 8 for pace 0, plus 1 when the next event the trigger sees is step 7.
  - `tick` steps on the live pace and direction and clamps at 0 and 15.
  - `write(value, playing)` applies the zombie +1 only while the channel plays.
- **`TriggerDelay`** (`Settled`, `Landing`, `Written`) moved from CH1's sweep into `ChannelCore`, which sets it on every trigger. `Apu::advance_mcycle` steps all four channels' delays. The sweep and both pulse envelopes skip an event while it hides one.
- **`DivApuPhase`** carries the timer's `apu_bit_next_cycle` and the new `apu_event_next_cycle` ("the DIV-APU bit falls in the next M-cycle") into `Apu::write`. `next_event_clocks_envelope` uses the step after the next one when an event falls in the next M-cycle.
- **The envelope is clocked only while its channel is on,** so `tick` never sees a timer of 0.
- **Start-up** (the `Apu` constructor) begins the DIV-APU sequence at step 1. An NR52 power-on still starts at step 0.
- **CH1's start-up envelope volume is 0,** the proposed value, now agreed.

**Checks on the implementation:**
- fmt and strict Clippy are clean.
- The workspace passes **910 with 99 ignored** without fixtures, and **1,009, 0 failed** with `--include-ignored`. These are the reference's counts.
- All 20 A3c ROMs pass, and so do all 69 A3b, 32 A2 and 4 A2b ROMs and both SameSuite ROMs.
- All nineteen fixture scripts pass. With host timings removed, the output is identical to A3b's except that the Gambatte script now also runs `gambatte_audio_a3c`.

**Bugs the tests caught during implementation:**
- the step-1 start went into the NR52 power-on as well as the constructor, which failed 46 tests and 22 ROMs (my wording, "post-boot", was ambiguous);
- the look-past check without the ordinary step-7 case;
- the trigger's +1 gated on whether the channel was already on.

**Found in review:** the envelope ticking a channel that is off, which could underflow its timer in a debug build. It is now gated on the channel being on.

## A3d test contract (proposed 2026-12-07, [#120](https://github.com/Lorithan/gameboy-emu/issues/120))

**Order (the user's choice, 2026-12-07):** the whole APU before the frontend work. A3d, A3e and A4 come next, and A4 is kept, not dropped. A5 and A6 follow.

**Names:** none beyond what exists.
- The new tests are Bus tests in `src/memory/tests/apu_wave.rs`, set up like `apu_envelope`: DIV written and the APU power-cycled in the same M-cycle, CH3 routed alone to both sides with NR50 = 0, and the frames read through the Bus's audio drain.
- How `WaveChannel` keeps its position, countdown and sample buffer is the user's choice.

**Sources.** No DMG ROM tests CH3's sound. The rules come from Pan Docs (Audio Registers: NR30-NR34 and wave RAM; Audio Details: the wave channel; Obscure Behavior) and SameBoy `Core/apu.c` (MIT). Pan Docs cites SameSuite's CGB-only `channel_3_first_sample`, `channel_3_delay` and `channel_3_freq_change_delay` for three of them. Gambatte's FF30 ROMs (A4) also depend on the trigger timing below; see "Checked against A4's ROMs".

**Behaviour pinned:**
- **The period divider runs at 2,097,152 Hz,** two ticks per M-cycle. A read comes every `2048 − period` ticks, so at period 0x7FF CH3 reads twice per M-cycle and the frame shows the later read.
- **A trigger written after M-cycle `t`:**
  - turns CH3 on if its DAC is on;
  - resets the position, so the first read is sample 1: the low nibble of FF30 (Pan Docs). Sample 0 is not played until the wave loops;
  - makes the first read on tick `2048 − period + 3` after the trigger (SameBoy). The frame of M-cycle `t + k` has seen `2k` ticks;
  - neither clears nor refills the sample buffer. Until the first read, CH3 plays **the upper nibble of the byte it read last**, even when the last sample played was that byte's low nibble (Pan Docs Obscure Behavior; SameBoy keeps a byte);
  - applies to a retrigger while playing in the same way. The case where the retrigger falls on the M-cycle before a read is A4's (DMG wave RAM corruption), and no test triggers there.
- **Samples play upper nibble first,** from FF30 to FF3F, and wrap after 32.
- **NR32** shifts the digital sample right by 4 (mute), 0, 1 or 2. A change shows from the next frame.
- **A period change** (NR33, or NR34 without a trigger) takes effect after the next read (Pan Docs; SameSuite `channel_3_freq_change_delay`). The read already counting down keeps its time.
- **An APU power-cycle clears the buffer** (Pan Docs), so the first trigger after it plays digital 0 until the first read.
- **The DAC (NR30 bit 7):** off turns CH3 off and the frame contributes nothing, as A3a. On again leaves CH3 off (digital 0) until a trigger. The buffer survives.
- **CH3 off** (length expiry) with its DAC on plays digital 0, as A3a, not the buffer.

**Left open (not pinned):**
- Whether the period divider runs while CH3 is off. A trigger reloads it, so nothing audible depends on it before A4.
- Everything that happens on the M-cycle CH3 reads, with the CPU: FF30-FF3F reads and writes while CH3 plays, and the DMG retrigger corruption. Those are A4.
- SameBoy's DMG quirks on turning the DAC off in the M-cycle of a read.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/memory/tests/apu_wave.rs`, 9 tests.** Each checks every frame against a small model of the read times, written in the test:
  - `playback_follows_the_read_timing_at_every_kind_of_period` (0x7FF, 0x7FE, 0x7FD, 0x7F0, 0x6AB, 0x400 and 0x000, a whole loop and two reads into the next)
  - `the_first_read_is_sample_1_and_the_fastest_period_shows_every_other_sample` (the first eight frames at 0x7FF and 0x7FE, written out)
  - `the_output_level_shifts_the_sample`
  - `an_output_level_change_shows_from_the_next_frame`
  - `a_retrigger_restarts_at_sample_1_playing_the_upper_nibble_of_the_last_byte_read`
  - `an_apu_power_cycle_clears_the_buffer`
  - `a_period_change_takes_effect_after_the_next_read` (through NR33 and through NR34)
  - `the_dac_off_silences_and_stops_ch3_and_the_buffer_survives_it`
  - `length_expiry_outputs_digital_0`

**Against the current core (A3c):** all 9 fail; CH3 outputs digital 0 whenever its DAC is on.

**Checked against A4's ROMs.** Gambatte's 14 DMG FF30 ROMs trigger CH3 at period 0x7FD, 0x7FE or 0x7FF and then read or write FF30 a set number of M-cycles later. What they see depends on when CH3 reads, so they test this trigger timing indirectly. A throwaway experiment added SameBoy's DMG access rule to the reference: while CH3 plays, an FF30-FF3F access reaches the byte CH3 is reading only if CH3 read on the M-cycle's last tick; otherwise reads give FF and writes are ignored. With the `+ 3` delay, **all 14 pass**. With `+ 2`, 3 pass, and with `+ 4`, 5. So the trigger delay rests on ROMs after all. It also suggests A4 needs no position within the M-cycle beyond these two ticks, contrary to what decision 5 expected. A4's contract will confirm that. The ROMs were run from the c-sp v7.0 extraction in scratch. They are not pinned yet; A4 pins them.

**Validation** (a throwaway reference in a scratch worktree on `8091c2b`, 2026-12-07):
- **The reference passes the 9 new tests and every earlier one:** 919 passed with 99 ignored without fixtures (910 + 9).
- **All nineteen fixture scripts pass,** with output identical to A3c's once host timings and paths are removed.
- **19 of 19 deliberate breaks fail at least one test.** They covered:
  - **timing:** a trigger delay of 0, 2 or 4 ticks, one tick per M-cycle, a retrigger that keeps the countdown, a period change taking effect at once;
  - **order:** sample 0 read first, the nibbles swapped, wrapping after 16 samples, a retrigger keeping the position;
  - **the buffer:** refilled from FF30 or cleared at a trigger, holding the last sample instead of the last byte, surviving a power-cycle;
  - **level and DAC:** mute playing at full level, the 25 % level shifting by 3, NR32 read only at a trigger, the DAC off giving digital 0, CH3 off playing the buffer.

## A3d result (2026-12-07, [#120](https://github.com/Lorithan/gameboy-emu/issues/120))

The user's implementation (`channels/wave.rs`):
- **`WaveChannel`** keeps a position, a countdown and the buffered byte (`buffer`). `advance_mcycle` ticks the countdown twice, and only while CH3 is on.
- **A trigger** loads the countdown with `2048 − period + 3` and resets the position to 0. Each read advances the position first and then loads its byte, so one parity rule in `output` picks the nibble both before and after the first read.
- **`power_off`** clears the buffer; a trigger leaves it alone.

**Checks on the implementation:**
- fmt and strict Clippy are clean.
- The workspace passes **919 with 99 ignored** in both debug and release builds, the reference's count.
- All nineteen fixture scripts pass, with output identical to the reference's (so to A3c's) once host timings and paths are removed. All 69 A3b, 20 A3c, 32 A2 and 4 A2b ROMs and both SameSuite ROMs pass.

**Bugs the tests caught during implementation (first draft, all fixed):**
- the countdown ticked while CH3 was off, so it underflowed from 0 at start-up (every debug test that advanced the Bus panicked) and kept refilling the buffer while off;
- the trigger delay subtracted 3 instead of adding it, which also underflowed for periods 0x7FE and 0x7FF;
- the position advanced after the read, so `output` played the wrong nibble, and a trigger's position of 1 played the buffer's low nibble;
- `power_off` kept the buffer.

**Noted for A4:** the access rule needs to know whether CH3 read on the M-cycle's last tick; `tick_counter` is where that would be recorded.

## A3e test contract (proposed 2026-12-07, [#121](https://github.com/Lorithan/gameboy-emu/issues/121))

**Names:** none beyond what exists.
- The new tests are Bus tests in `src/memory/tests/apu_noise.rs`, set up like `apu_envelope` and `apu_wave`: DIV written and the APU power-cycled in the same M-cycle, CH4 routed alone to both sides with NR50 = 0.
- How `NoiseChannel` keeps its LFSR and its clock is the user's choice. CH4 joins the shared `Envelope`, the trigger delay and `next_event_clocks_envelope`, as CH1 and CH2 do (the user's plan from A3c).

**Sources.** No DMG ROM tests CH4's sound. The rules come from Pan Docs (Audio Details: the noise channel; Audio Registers: NR43 and NR44) and SameBoy `Core/apu.c` (MIT).

**Behaviour pinned:**
- **A trigger sets the LFSR to 0,** loads the envelope (A3c's rules, including the extra period before a step-7 event and the look-past in the M-cycle before an event), and turns CH4 on if its DAC is on.
- **A step** writes `1` if bits 0 and 1 are equal (else `0`) to bit 15, copies it to bit 7 in 7-bit mode, and shifts the LFSR right (Pan Docs).
- **The output** is the envelope volume while bit 0, after the step, is 1, and digital 0 otherwise. Pan Docs' register page says "the bit shifted out" instead. Over a plain stream the two differ only by one step's phase, but a width change mid-play tells them apart. SameBoy and Pan Docs' Audio Details use bit 0 after the step, and so do the tests.
- **The rate:** a step every `4 × divider × 2^shift` M-cycles, with divider 0 counting as 0.5 (Pan Docs' 262,144 / (divider × 2^shift) Hz). Shifts 14 and 15 never step the LFSR.
- **The width** (NR43 bit 3) applies from the next step, also mid-play.
- **Lock-up (Pan Docs):** switching to 7-bit mode while the low seven bits are all 1 holds them at 1, so CH4 plays its volume constantly until a retrigger.
- **The envelope** is clocked on step-7 events while CH4 is on, as for CH1 and CH2, and the event in the M-cycle after a trigger does not count.
- **CH4 off** (length expiry) with its DAC on plays digital 0; the DAC off contributes nothing (A3a).

**Left open (not pinned):**
- **When the first step comes after a trigger.** SameBoy derives it from a free-running counter, its alignment within the M-cycle, and a DMG start delay, with several unverified notes. Each rate test accepts any first step from 1 to `period + 32` M-cycles after the trigger, then requires every frame to match from that phase. The simplest choice, a countdown loaded with the period at the trigger, passes.
- **A rate change (divider or shift) mid-play,** apart from shift 14 or 15, after which at most the step already counting down may come. SameBoy's NR43 write glitches vary between units.
- Whether CH4's clock runs while it is off.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/memory/tests/apu_noise.rs`, 14 tests.** The rate tests compare every frame with a model of Pan Docs' LFSR written in the test. The envelope tests lock the LFSR first, using a switch 282 M-cycles after a trigger at a 16-M-cycle period, which lands in the lock-up window for any first step up to 48 M-cycles. CH4 then plays its volume on every frame, so they check the volume exactly, as A3c's tests do:
  - `the_lfsr_steps_at_the_nr43_rate` (nine NR43 values, both widths)
  - `the_output_is_the_volume_while_bit_0_is_set`
  - `seven_bit_mode_repeats_every_127_steps`
  - `fifteen_bit_mode_repeats_every_32767_steps`
  - `shifts_14_and_15_never_step_the_lfsr` (from a trigger, and written mid-play)
  - `a_retrigger_resets_the_lfsr`
  - `a_width_change_applies_from_the_next_step`
  - `switching_to_7_bit_with_the_low_bits_set_locks_the_lfsr`
  - `ch4_off_outputs_digital_0_and_its_dac_off_nothing`
  - `ch4_envelope_steps_on_step_7_events`
  - `ch4_a_trigger_before_a_step_7_event_waits_one_more`
  - `ch4_a_trigger_in_the_m_cycle_before_an_event_looks_past_it`
  - `ch4_an_event_in_the_m_cycle_after_a_trigger_does_not_count`
  - `ch4_writing_08_after_pace_zero_increase_adds_one`

**Against the current core (A3d):** all 14 fail; CH4 outputs digital 0 whenever its DAC is on.

**Validation** (a throwaway reference in a scratch worktree on `90f2748`, 2026-12-07):
- **The reference** uses a countdown loaded with the period at each trigger and step, so its first step comes one period after the trigger. It passes the 14 new tests and every earlier one: **933 passed with 99 ignored** without fixtures, in both debug and release builds (919 + 14).
- **All nineteen fixture scripts pass,** with output identical to A3d's once host timings and paths are removed.
- **17 of 17 deliberate breaks fail at least one test.** They covered:
  - **the LFSR:** XOR feedback instead of XNOR, 7-bit mode not copying to bit 7, or only setting it, 15-bit mode also writing bit 7, no reset at a trigger, the width read only at a trigger;
  - **the rate:** divider 0 counting as 1, a period one M-cycle long, shifts 14 and 15 still clocking, the first step 40 M-cycles beyond a period;
  - **the output:** inverted, the bit shifted out instead of bit 0, the volume ignored, CH4 off still playing;
  - **the envelope:** never clocked, no extra period before a step-7 event, no gate for the event after a trigger.

## A3e result (2026-12-07, [#121](https://github.com/Lorithan/gameboy-emu/issues/121))

The user's implementation (`channels/noise.rs`, with the wiring in `apu.rs`):
- **`NoiseChannel`** keeps a 15-bit LFSR and a `u32` countdown. A trigger resets the LFSR to 0 and loads the countdown with the period, so the first step comes one period after the trigger, like the reference.
- **`tick_counter`** runs only while CH4 is on and the shift is below 14, and reloads from the live NR43 at each step.
- **CH4's envelope** is the shared `Envelope`: the trigger takes `next_event_clocks_envelope`, and `div_apu_tick` ticks it on step-7 events through `tick_envelope`, which skips a hidden event and a channel that is off.

**Checks on the implementation:**
- fmt and strict Clippy are clean.
- The workspace passes **933 with 99 ignored** in both debug and release builds, the reference's count.
- All nineteen fixture scripts pass, with output identical to the reference's once host timings and paths are removed. All 69 A3b, 20 A3c, 32 A2 and 4 A2b ROMs and both SameSuite ROMs pass.

**Bugs the tests caught during implementation (all fixed):**
- the trigger did not reset the LFSR;
- 7-bit mode ORed the new bit into bit 7, so it could not write a 0 there (a second attempt kept only bit 7);
- the countdown was a `u16`, which overflowed for periods from 65,536 M-cycles (a debug panic), and shifts 14 and 15 still clocked;
- CH4's envelope was never clocked, and then clocked without the trigger-delay gate or the channel-on check.

**Every channel now plays.** A3 is complete. Next is A4, DMG wave RAM access while CH3 plays.

## A4 test contract (proposed 2026-12-07, [#106](https://github.com/Lorithan/gameboy-emu/issues/106))

**Decision 5 revisited.** Decision 5 expected this slice to need CH3's position within an M-cycle, which the M-cycle clocking (decision 1) does not model. The A3d experiment showed it does not: A3d's two ticks per M-cycle are enough for all 14 ROMs. A4 stays a separate slice, but it is small, and it is kept (the user's choice, 2026-12-07).

**Names:** none beyond what exists.
- The new tests are Bus tests in `src/memory/tests/apu_wave_access.rs`, and the ROM runner gains `GAMBATTE_A4` and `gambatte_sound_a4` in `tests/apu_roms.rs`.
- How `WaveChannel` remembers that it read on the M-cycle's last tick, and how it detects "just before a read", are the user's choice.

**Fixtures.** The 14 DMG FF30 ROMs join `tests/fixtures/gambatte-sound.json` (139 entries now), from the same c-sp v7.0 zip, GPL-2.0, used only as unmodified local fixtures. `run-gambatte-sound.ps1` verifies their hashes with the rest and runs them under the existing `gambatte_sound_` filter.

**Behaviour pinned.** Sources: SameBoy `Core/apu.c` (MIT) and Pan Docs (Obscure Behavior). **ROM** marks a rule the 14 ROMs check.
- **Access while CH3 plays (ROM).** While CH3 is on, a CPU read or write of FF30-FF3F reaches the byte CH3 is reading (position ÷ 2), whatever the address, but only in an M-cycle whose last tick was a read. Otherwise reads give FF and writes are ignored.
  - So with an even period no access ever lands. Every read falls on an odd tick, the first of an M-cycle. The four 0x7FE ROMs all expect FF.
- **While CH3 is off,** with its DAC off or after length expiry with it on, wave RAM is ordinary memory.
- **Retriggering CH3 while it plays, in the M-cycle just before a read** (the next tick reads), rewrites the start of wave RAM, as Pan Docs describes it:
  - if the byte about to be read is one of FF30-FF33, FF30 gets that byte;
  - otherwise FF30-FF33 get the four aligned bytes holding it (FF34-FF37, FF38-FF3B or FF3C-FF3F).
  - A trigger at any other moment, or one that starts CH3 from off, rewrites nothing.

**Proposed, for the user to confirm: the retrigger corruption.** No ROM checks it, and it varies between units. SameBoy records DMG-B units that corrupt the first source byte (a bitwise majority of three bytes) before copying, and MGB units that behave non-deterministically. Pan Docs gives the plain copy above, and names Duck Tales as a game that triggers it. The recommendation is to model Pan Docs' version: it is documented, deterministic and small. The alternative is to leave it out as a recorded limit, which drops one test.

**Left open (not pinned):**
- SameBoy also loads FF30 into CH3's buffer on such a retrigger. That is audible only as one buffered nibble.
- SameBoy's DMG quirks on turning the DAC off in the M-cycle of a read, and the reads a DMG keeps making after length expiry while the DAC is on.

**Tests (uncommitted in the working tree until the user's implementation):**
- **`src/memory/tests/apu_wave_access.rs`, 5 tests:**
  - `reads_while_ch3_plays_see_the_byte_being_read_or_ff` (300 M-cycles at each of 0x7FF, 0x7FE, 0x7FD, 0x7F0 and 0x7EF, a read every M-cycle at a changing address)
  - `writes_while_ch3_plays_reach_only_the_byte_being_read`
  - `wave_ram_is_ordinary_memory_while_ch3_is_off`
  - `retriggering_just_before_a_read_rewrites_the_start_of_wave_ram` (seven positions, covering both cases and the wrap from position 31 to byte 0)
  - `retriggering_at_other_times_leaves_wave_ram_alone` (one M-cycle either side, and a trigger from off)
- **`tests/apu_roms.rs`:** `GAMBATTE_A4`, the ignored `gambatte_sound_a4`, and both name checks extended to the 14 names (the manifest count is now 139).

**Against the current core (A3e):** 3 of the 5 local tests fail (the two that pass are the off and "other times" ones), and 4 of the 14 ROMs pass.

**Validation** (a throwaway reference in a scratch worktree on `a7b23e6`, 2026-12-07):
- **The reference passes all 14 ROMs and the 5 new tests,** and every earlier test: **938 passed with 100 ignored** without fixtures, in both debug and release builds (933 + 5; one more ignored ROM test).
- **All nineteen fixture scripts pass.** The output is identical to A3e's apart from the Gambatte script, which now verifies 139 ROMs and adds the 14 A4 passes.
- **11 of 11 deliberate breaks fail at least one local test.** The ROMs catch the access breaks too:

  | Break | ROMs passing |
  | --- | --- |
  | no gate on reads | 5 of 14 |
  | reads always FF | 10 |
  | reads from the addressed byte | 11 |
  | the gate true if either tick read | 8 |
  | no gate on writes | 13 |
  | writes to the addressed byte | 13 |
  | writes ignoring the gate | 12 |
  | no corruption; always a four-byte copy; corruption one M-cycle late; corruption when triggered from off | 14 (local tests only) |

## A4 result (2026-12-07, [#106](https://github.com/Lorithan/gameboy-emu/issues/106))

**Decision:** the user implemented Pan Docs' retrigger corruption, the recommended option. It is now agreed and pinned.

The user's implementation (`channels/wave.rs`):
- **`wave_access_window`** is cleared before each of CH3's two ticks and set when a tick loads the buffer, so after `advance_mcycle` it says whether the M-cycle's last tick read. While CH3 is on, `read_wave_ram` and `write_wave_ram` go to `position / 2` inside the window, and give FF or do nothing outside it.
- **`trigger`** first checks for CH3 on and one tick from a read (`counter == 1`), and if so rewrites wave RAM directly: byte 0 from the byte about to be read (`(position + 1) / 2`, wrapped to 16), or bytes 0-3 from its aligned block.

**Checks on the implementation:**
- fmt and strict Clippy are clean.
- The workspace passes **938 with 100 ignored** in both debug and release builds, the reference's count.
- All nineteen fixture scripts pass, with output identical to the reference's once host timings and paths are removed. All 14 A4 ROMs pass, and so do all 69 A3b, 20 A3c, 32 A2 and 4 A2b ROMs and both SameSuite ROMs: **139 of 139 Gambatte DMG sound ROMs.**

**Bugs the tests caught during implementation (all fixed):**
- the corruption first read and wrote through the CPU's gated accessors, which inside CH3's window reach only the byte being read;
- the four-byte copy started at the byte about to be read instead of its aligned block;
- position 31 was not wrapped to byte 0, which indexed past wave RAM. My tests did not reach position 31 at first; the corruption test now covers it.

**The APU is complete:** all four channels, the frame sequencer, mixing, and every Gambatte DMG sound ROM and SameSuite APU ROM we hold. Next, the frontend audio pipeline: A5 and A6.

## A5 test contract (proposed 2026-12-07, [#107](https://github.com/Lorithan/gameboy-emu/issues/107))

Nothing here touches the APU, `System` or any fixture. The core gains two pure types and the frontend gains the gain and the queue pacer; A6 wires them to SDL.

**Names (proposed; the user may rename them before implementing, and the tests follow):**
- **Core, public in `gameboy_emu::audio`** beside `StereoFrame` (where they are defined is the user's choice):
  - `Resampler::new(output_rate: u32)` and `resample(&mut self, input: &[StereoFrame], out: &mut Vec<StereoFrame>)`, which appends.
  - `HighPass::new(output_rate: u32)` and `filter(&mut self, frames: &mut [StereoFrame])`, in place.
- **Frontend, module `audio`** (new): `MAX_VOLUME: u8`, `gain(volume: u8, muted: bool) -> f32`, and `AudioPipeline::new(output_rate: u32)` with `process(&mut self, native: &[StereoFrame], gain: f32, out: &mut Vec<StereoFrame>)`, which appends. The pipeline is what the session will call once per video frame; it is proposed here so that A6 only wires it.
- **Frontend, module `pacing`,** beside `Pacer`: `TARGET_FRAMES: u32`, and `QueuePacer::new(output_rate: u32)` with `frames_to_run(&self, queued: usize) -> u32` and `wake_after(&self, queued: usize) -> Duration`. `queued` is the number of output frames (stereo `f32` pairs) the device still has to play; A6 gets it from SDL's queued bytes divided by 8.
- **Wiring:** the core tests are an integration test on the public API, so they need nothing in `src`. The frontend's new `audio.rs` needs `#[cfg(test)] mod tests;`, as the other modules have. The frontend items have no caller until A6, so strict Clippy will flag them as dead code; how to quiet that until A6 is the user's choice.

**Behaviour pinned.** N = 1,048,576 Hz (native) and r = the output rate.
- **`Resampler`:**
  - **Periods:** output k is the per-side mean of native frames ceil(k·N/r) to ceil((k+1)·N/r) − 1 (an integer accumulator that starts at 0 and adds r per input), emitted as soon as the last of them arrives. So after n inputs in total it has produced exactly floor(n·r/N) outputs, however the input was split: 48,000 per 1,048,576 inputs at 48 kHz, 803 or 804 per video frame.
  - **Splitting** the input into calls of any size, empty ones included, gives exactly the same frames.
  - **Precision:** each output is within 1e-5 of the exact mean, and a constant level comes out within 1e-6 of itself. Silence gives exactly 0.0.
- **`HighPass`** is Pan Docs' DMG capacitor, one per side, starting discharged: out = in − cap, then cap = in − out·k, with k = 0.999958^(4,194,304 / r) (0.996337 at 48 kHz).
  - So the first frame passes unchanged, and a constant input c gives c·kⁿ (within 1e-5).
  - Any input stays within 1e-4 of the recurrence computed in `f64`.
  - A constant input settles below one 16-bit step (2⁻¹⁵) within a second.
  - A side that is always 0 outputs exactly 0. Splitting the input gives exactly the same frames.
- **Gain:** `gain(0, _)` and `gain(_, true)` are exactly 0.0; every volume step raises it; `gain(MAX_VOLUME, false)` is exactly 1.0, so the loudest setting never boosts.
- **`AudioPipeline::process`:** resample, then filter, then multiply both sides by the gain (decision 4's order), exactly as the three stages run by hand. It only appends to `out`, and leaves frames already there alone.
- **`QueuePacer`** (decision 3), with `TARGET_FRAMES` = 3 video frames, about 50 ms:
  - **`frames_to_run`:** zero while the queue holds at least the target. Otherwise it returns the fewest whole video frames that bring the queue up to the target, counting a video frame as 17,556 / N s of audio. So an empty queue, after a stall, a resume or a cleared stream, runs exactly 3 frames. That is never a catch-up burst.
  - **`wake_after`:** zero exactly when frames are due. Otherwise it is the time, at r, until the queue holds **one video frame less than the target**, so that one whole frame is due on waking. It may be up to 1 µs early, never late.
  - So the queue holds between two and three video frames of audio, and the loop wakes about once per video frame.

**Proposed refinement of decision 3, for the user to confirm: when to wake.** Decision 3 says the loop "sleeps until the queue is due to fall below the target". Taken literally, against a device that pulls 10 ms blocks, the simulation wakes about six times per video frame. The loop also presents a frame on every pass, so that is about 350 presents a second. Waking when a whole frame is due gives one wake per frame and lets the queue dip to two frames before each top-up. That is why the target must be 3, not 2: at 2, a 1,024-frame device pull empties the queue (the "target of 2" break below).

**Proposed deviation from #107's evidence: the resampler's "simulated hours".** The pacer simulation runs a full hour. The resampler's drift test checks the exact count after every call for 60 s per rate, not hours, because an hour takes 47 s in a debug build. The longer run adds no evidence:
- An integer accumulator cannot drift.
- A float period drifts within seconds: the `f32` break below fails within the 60 s.
- An `f64` period of N/r would not drift visibly in an hour either.

**Left open:**
- The gain curve between 0 and 1 (perceived loudness is roughly logarithmic, so a squared or cubed curve sounds more even than a straight line), and `MAX_VOLUME` (at least 1; A9 settles the steps).
- `f32` or `f64` state inside both types. An `f32` capacitor stalls about 7.5e-6 short of zero from a full-scale step, because each step's change falls below half an `f32` step near 1.0. It is inaudible, and the settle test allows it.
- Output beyond ±1.0: the filter can overshoot (a step from −1 to +1 gives up to 2), and nothing clamps. Full scale needs all four channels at full volume, and the listening review judges it.
- Rates of 0 or above N, and volumes above `MAX_VOLUME`.
- What the pipeline does on pause, resume or a new ROM (A6).

**Tests (uncommitted in the working tree until the user's implementation), 35:**
- **`tests/audio_filters.rs`, 16 (core):**
  - **Resampler:**
    - `each_output_rate_gets_exactly_that_many_frames_per_1_048_576_inputs` (8 to 96 kHz)
    - `the_output_count_never_drifts_over_simulated_time`
    - `an_output_appears_as_soon_as_the_last_input_of_its_period_arrives`
    - `each_output_is_the_mean_of_the_inputs_in_its_period`
    - `a_constant_input_comes_out_at_the_same_level`
    - `resampler_silence_in_gives_exact_silence_out`
    - `resampling_in_pieces_matches_resampling_at_once`
    - `resample_appends_to_what_the_caller_holds`
  - **HighPass:**
    - `the_charge_factor_is_pan_docs_dmg_value_at_the_output_rate`
    - `a_constant_input_decays_by_the_charge_factor_each_frame`
    - `a_constant_input_settles_to_zero_within_a_second`
    - `the_filter_follows_pan_docs_recurrence_on_any_input`
    - `a_wave_on_a_constant_offset_loses_the_offset_and_keeps_its_swing`
    - `high_pass_silence_in_gives_exact_silence_out`
    - `each_side_has_its_own_capacitor`
    - `filtering_in_pieces_matches_filtering_at_once`
- **`frontends/sdl/src/audio/tests.rs`, 10:**
  - `there_is_at_least_one_volume_step_above_zero`
  - `volume_zero_gives_a_gain_of_exactly_zero`
  - `mute_gives_a_gain_of_exactly_zero_at_every_volume`
  - `the_gain_rises_with_every_volume_step`
  - `full_volume_is_a_gain_of_exactly_one`
  - `the_pipeline_resamples_then_filters_then_applies_the_gain`
  - `the_pipeline_gives_the_output_rate_exactly`
  - `the_pipeline_turns_silence_into_exact_silence`
  - `volume_zero_and_mute_give_exact_silence_from_loud_input`
  - `the_pipeline_appends_to_what_the_caller_holds`
- **`frontends/sdl/src/pacing/tests/queue.rs`, 9:**
  - `the_target_is_three_video_frames`
  - `an_empty_queue_runs_exactly_the_target_s_worth`
  - `frames_to_run_brings_the_queue_up_to_the_target`
  - `a_queue_at_or_above_the_target_runs_nothing`
  - `the_wake_time_is_zero_exactly_when_frames_are_due`
  - `the_wake_time_is_when_one_whole_frame_falls_due`
  - `waking_on_time_with_a_steady_drain_runs_one_frame`
  - `an_hour_of_steady_playback_never_runs_dry_and_keeps_emulated_time`: a simulated device drains continuously at r against a loop that asks the pacer, runs frames, pushes floor(M-cycles·r/N) outputs and sleeps. It checks that the queue never runs dry, that frames run match emulated time within 4, that the queue never exceeds the target plus one frame, and that there is at most one wake per frame.
  - `a_device_pulling_in_blocks_never_runs_dry`: the same for 10 minutes against 480-frame and 441-frame pulls every 10 ms and 1,024-frame pulls every 21.3 ms, with at most 1.1 wakes per frame.

**Against the current core (A4):** none of the new tests compile, because the types do not exist yet.

**Validation** (a throwaway reference in a scratch worktree on `f6cb016`, 2026-12-07):
- **The reference passes all 35 new tests** and every earlier one: **973 passed with 100 ignored** without fixtures, in both debug and release builds (938 + 35). fmt and strict Clippy are clean. No core behaviour changed, so no fixture output can change; A5's review reruns the scripts anyway.
- **The tests found two things in the reference, both now in the contract:**
  - the `f32` capacitor's residue, so the settle test allows below one 16-bit step;
  - the many wakes against block pulls, which led to the wake proposal above.
- **39 of 39 deliberate breaks fail at least one test:**
  - **Resampler (11):** an `f32` fractional period; emitting only when the accumulator passes N; centred periods; dividing by the nominal period instead of the count; resetting the accumulator instead of subtracting; sides swapped; keeping only the last input; dropping the partial period at each call; clearing `out`; mono; emitting one input late.
  - **HighPass (9):** the factor not raised to the rate; the MGB factor; the exponent inverted; the exponent taken per M-cycle; no factor; one capacitor for both sides; the capacitor starting charged; the capacitor updated before the output; state reset per call.
  - **Gain and pipeline (9):** mute ignored; volume 0 not silent; full volume boosting; a flat step; filtering before resampling; the gain before the filter; no filter; filtering frames already held; clearing `out`.
  - **Queue pacer (10):** a target of 2; rounding down; running at the target; always refilling the whole target; waking as soon as the queue dips below the target; waking a frame late; the wake rounded up; the wake assuming 48 kHz; sleeping while frames are due; a video frame taken as 1/60 s.

## A5 result (2026-12-08, [#107](https://github.com/Lorithan/gameboy-emu/issues/107))

**Decisions:**
- **The wake rule:** the user implemented the proposed refinement of decision 3. The loop wakes when a whole video frame is due, the target is exactly 3 video frames, and the queue holds two to three frames of audio. It is now agreed and pinned.
- **Volume (the user's choice):** `MAX_VOLUME` is 100. A9's hotkeys will step it by 5, and the settings will allow finer values. A8 and A9 start from this.

The user's implementation:
- **`src/audio.rs`** (core): `NATIVE_RATE` (1,048,576) is public. `StereoFrame` gains `new`, `zero`, and `Add`, `AddAssign`, `Div<usize>` and `Mul<f32>`.
  - **`Resampler`** keeps a `u32` accumulator, the running sum and its count in the struct, so a period can span calls. It divides by the real count.
  - **`HighPass`** stores `k` and both capacitors as `f64`, computed once in `new`. So the `f32` residue the contract allowed for does not arise.
- **`frontends/sdl/src/audio.rs`:**
  - `gain` is the squared fraction of the volume, with the volume clamped to `MAX_VOLUME`. A settings file asking for more than 100 can therefore never boost.
  - `AudioPipeline::process` resamples, then filters and applies the gain only to the frames it appended.
- **`frontends/sdl/src/pacing.rs`:** `QueuePacer` holds only the rate. Both methods measure from one integer shortfall in `i128`. The frame count rounds up (`u128::div_ceil`) and the wake time rounds down.
- **Until A6,** the new frontend items have no caller outside the tests. Both modules carry `#![cfg_attr(not(test), expect(dead_code, reason = "wired up in A6 (#108)"))]`, which fails strict Clippy as soon as A6 uses them, so it cannot be left behind.

**Checks on the implementation:**
- fmt and strict Clippy are clean.
- The workspace passes **973 with 100 ignored** in both debug and release builds, the reference's count (938 + 35).
- All nineteen fixture scripts pass, including all 139 Gambatte DMG sound ROMs and both SameSuite ROMs. Their pass/fail results were compared, not their full output; A5 adds types and changes no emulator path.

**Bugs the tests caught during implementation (all fixed):**
- the resampler's running sum was not cleared after each output;
- its accumulator was reset at the end of every call, and its sum and count were local variables, so a period spanning two calls lost its first part. Only `resampling_in_pieces_matches_resampling_at_once` caught that last part, because the output count depends on the accumulator alone;
- the filter discharged both capacitors at the end of every call. In the frontend that would have restarted it 60 times a second and added a 60 Hz buzz.

Next: A6, SDL3 audio and the pacing switch ([#108](https://github.com/Lorithan/gameboy-emu/issues/108)).

## A6 decisions (agreed 2026-12-08, [#108](https://github.com/Lorithan/gameboy-emu/issues/108))

1. **Ownership.** `Application` opens the default playback device once at startup and keeps the `AudioStreamOwner` for the life of the app, or `None` with a notice. `Session` owns the per-game parts, built with the stream's rate: the `AudioPipeline`, the `QueuePacer`, the scratch buffers, the statistics and the device watch. `update` and `wake_at` are given the stream (`Option<&AudioStream>`).
2. **The output rate is the device's own,** read from `AudioDevice::format()` before the stream is opened, falling back to 48,000. SDL then has nothing to resample.
3. **STOP:** a video frame that STOP ends early is made up to 17,556 native frames with silence. Otherwise the queue never fills, `frames_to_run` keeps returning 3 and `wake_after` zero, and the loop spins a core until a button wakes the game. STOP returns `Stopped` without advancing the APU.
4. **A lost device:**
   - SDL3 moves a stream opened on the default device to whichever device becomes the default, so unplugging should usually just work.
   - If the queue still stops draining for `STALL_TIME` (250 ms), the session paces on the timer `Pacer` and shows a notice. It stops pushing and does not clear the stream.
   - When the queue drains again, it clears the stream, refills the target and returns to audio pacing, with a notice.
   - **Recorded limit:** no device at startup means silent play on the timer until a restart. Reopening on SDL's device-added event would also mean rebuilding the session's pipeline for a new rate.
5. **Pause:** clear the stream and pause the device. **Resume:** run the refill frames first, then resume the device. While the device is lost, pausing does not clear the stream (nothing plays from it).
6. **Statistics** (underruns, the queue's range, frames per second, the device's rate and buffer size) print at session end in builds with debug assertions only. A debug build runs the core at about 77 frames per second headless (MaxPirate and Snake, 1,210 frames in 15.75 s), too close to 59.73 for trustworthy counters. So the 10-minute check uses the user's `checked` Cargo profile: `release` with `debug-assertions = true`, which keeps the console. A logging system is left for later; reconsider it at A14.
7. **Volume:** `gain(MAX_VOLUME, false)`, the maximum, until A9.

## A6 test contract (proposed 2026-12-08, [#108](https://github.com/Lorithan/gameboy-emu/issues/108))

Only the pure parts are tested automatically. The session wiring and SDL are checked by hand, as #108 says.

**Names (proposed), in the frontend's `audio` module:**
- `interleave(frames: &[StereoFrame], out: &mut Vec<f32>)` appends each frame's left then right sample, the layout `put_data_f32` takes.
- `AudioStats` with `new()`, `observe(queued: usize)`, `pushed()`, `cleared()`, `underruns() -> u64` and `queue_range() -> Option<(usize, usize)>`.
- `DeviceWatch` with `new(now: Instant)`, `observe(now: Instant, queued: usize) -> bool` (true while the device plays), `pushed(queued: usize)` and `restart(now: Instant)`; and `STALL_TIME: Duration`.

**Behaviour pinned:**
- **`AudioStats`:**
  - An observation counts only once something has been pushed since the start or the last `cleared()`. So the empty queue at start-up and after a pause is never an underrun.
  - A counted observation of 0 is one underrun.
  - The range covers every counted observation, and a clear keeps it.
- **`DeviceWatch`:**
  - **Draining:** the queue drains when an observation is below the last level seen, after a push or the previous observation. Any drain, even one frame, counts.
  - **Stalled:** with something queued and no drain for `STALL_TIME` (between 100 ms and 1 s; 250 ms proposed), `observe` returns false. A push is never a drain, and an empty queue never stalls; that is an underrun, not a lost device.
  - **Back:** the first drain after that returns true again, and the stall clock restarts from it.
  - **`restart`** (after any clear) forgets the level and restarts the stall clock. So an emptied queue is not a drain, and a clear while lost is not a recovery.

**Left open:** how `Session` holds the two pacers (an enum is natural); the notices' wording; the statistics line's format; when exactly the stream is paused or cleared on leaving a session. The checklist below judges those.

**Tests (uncommitted in the working tree until the user's implementation): `frontends/sdl/src/audio/tests/output.rs`, 15:**
- `interleave_puts_left_then_right_for_each_frame`, `interleave_appends_to_what_the_caller_holds`
- `fresh_stats_report_nothing`, `the_empty_queue_before_the_first_push_is_not_an_underrun`, `the_range_covers_every_observation_after_a_push`, `each_empty_observation_after_a_push_is_an_underrun`, `after_a_clear_nothing_counts_until_the_next_push`
- `the_stall_time_is_a_fraction_of_a_second`, `a_device_that_keeps_draining_keeps_playing` (ten simulated minutes), `a_queue_that_stops_draining_is_lost_after_the_stall_time`, `pushes_are_not_drains`, `an_empty_queue_never_stalls`, `a_lost_device_plays_again_at_the_first_drain`, `restart_forgets_the_level_and_restarts_the_stall_clock`, `a_clear_while_lost_is_not_a_recovery`

**Manual checklist (the user runs; the assistant announces each run first):** each item with the `checked` profile unless it says otherwise.
1. **Ten minutes of MaxPirate's music:** no audible gaps. At session end, 0 underruns, a queue range within about 1,600 to 3,300 frames at 48 kHz, and 59.7 frames per second (the device's crystal decides the last digits).
   - **Amended 2026-12-08 (agreed with the user):** 0 underruns *after the first second*, and the queue never above the target (about 2,411 frames at 48 kHz). The statistics observe the queue just before each push, and the pacer wakes once the queue is below the target, so 3,300 (the level just after a push) is never seen. See the A6 result for the startup stall.
2. **No audio device** (`SDL_AUDIO_DRIVER` set to a driver that does not exist, which makes opening fail): a notice, silent play on the timer at 59.73 frames per second.
3. **Pause and resume** several times: no stale sound on resume, and no underrun counted for them.
4. **Esc to the picker, and opening another ROM:** the picker is silent, and the new game starts cleanly.
5. **Changing the default output device** in Windows' sound settings, or unplugging headphones, while playing: record what happens. Either SDL moves the stream with no notice, or the lost and back notices appear and play continues on the timer in between.
6. **Dragging the window** for a few seconds: Windows blocks the loop, so the queue runs dry and one underrun is expected. It is recorded, not a failure. Afterwards there is no catch-up burst.
7. **A STOP check:** reviewed in the code, since no pinned game uses STOP.
8. **The release build:** a short listen, to check it sounds like the `checked` one.

**Against the current frontend (A5):** the new tests do not compile, because the three items do not exist yet.

**Validation** (a throwaway reference in a scratch worktree on `270cd35`, 2026-12-08):
- **The reference passes all 15 tests** and every earlier one: **988 passed with 100 ignored** in debug and release (973 + 15). fmt and strict Clippy are clean.
- **17 of 17 deliberate breaks fail at least one test:**
  - **Interleave:** right before left; clearing `out`.
  - **Statistics:** counting before a push; no underruns; a clear that does not reset the priming; a clear that resets the range; a push that never primes; a range that ignores empty observations.
  - **Device watch:** never lost; lost only strictly after the stall time; pushes counted as drains; an empty queue stalling; no recovery; a restart keeping the stall clock; a restart keeping the level; a drain needing a whole video frame; the stall clock restarting on every observation.
  - "A restart keeping the level" survived the first run. It would make a clear while lost look like a recovery, so `a_clear_while_lost_is_not_a_recovery` was added for it.

## A6 result (2026-12-08, [#108](https://github.com/Lorithan/gameboy-emu/issues/108))

The user's implementation:
- **`frontends/sdl/src/lib.rs`:** `Application` keeps an `AudioOutput { stream: AudioStreamOwner, rate: u32 }`, or `None`.
  - `init_audio` reads the device's rate (48,000 if the query fails), opens the stream paused, and returns a `Result<AudioOutput, String>`. Its error is held as `audio_notice` and shown on the first screen by `run` ("No audio: …" on the screen, in a picker or a session).
  - `set_screen` clears and pauses the stream, so the picker is silent and the next session starts from a paused device.
- **`frontends/sdl/src/session.rs`:** `Session` holds `audio: Option<AudioSession>`, which bundles the pipeline, the `QueuePacer`, the `DeviceWatch`, the `AudioStats`, the three reused buffers, `device_running`, `is_playing` and `next_wake`. The timer pacer (renamed `TimedPacer`) is always kept as the fallback.
  - **Each update** reads the queue in frames (bytes ÷ 8), asks the watch, and paces on the queue while the device plays, otherwise on the timer. Loss resets the timer and shows a notice; recovery clears the stream, restarts the watch and the statistics, and shows a notice.
  - **`produce_audio`** drains the core, pads a STOP-shortened run with silence to `frames × 17,556`, resamples, filters, applies `gain(MAX_VOLUME, false)`, interleaves, pushes, and resumes the device after its first push. While the device is lost it drains and discards.
  - **Pause** clears and pauses the device only while it plays; while lost it changes nothing, so the watch still sees the stuck queue drain when the device returns. Unpausing restarts the watch, and the next update refills before resuming.
  - Device errors never end the game (they are ignored, and the watch notices a dead device).
  - **Statistics** (underruns, the queue range, the core's dropped frames) print at session end under debug assertions, with the device's rate at startup. The device's buffer size is not printed.
- **`Cargo.toml`** (root): the `checked` profile, `release` with `debug-assertions = true`.
- `AudioStats::underruns` returns `usize`, not the contract's `u64`; nothing depends on the difference.
- The existing session clock tests pass `None` for the rate and the stream, so they stay on the timer path they were written for.

**Bugs found in review (all fixed before the checks):**
- the queue was read in bytes, not frames, so the pacer saw 8 times as much audio and ran about one video frame per 100 ms (about 10 frames per second);
- the loss and recovery branches were swapped, and a lost device was still pushed to;
- `is_playing` started false, so every game opened with an "audio device restored" notice;
- pausing while lost cleared the stuck queue and paused the device, and unpausing then reset the watch's level, so a device that came back was never detected.

**Checks:**
- fmt and strict Clippy are clean; the workspace passes **988 with 100 ignored** in debug and release, the reference's count.
  - **Correction (2026-12-08):** that run was before the user's last fix (pausing while lost), which also made `AudioStats::underruns` and `queue_range` debug-only. The tests were not rerun before `9d26f68` was committed, so at that commit the frontend's tests do not compile in release (11 errors; debug passes 988). The user changed both to `#[cfg(any(debug_assertions, test))]`, and the follow-up commit passes 988 with 100 ignored in debug and release, strict Clippy clean in both. From now on, the checks are rerun after every change, however small, before a commit.
- All nineteen fixture scripts pass (pass/fail compared; A6 changes only the frontend).
- **The manual checklist,** run by the user on Windows 11 at a 48,000 Hz device rate:
  1. **MaxPirate for 9.5 minutes:** 59.71 frames per second (33,985 frames in 569.2 s), a queue range of 0 to 2,410, no core frames dropped, and **1 underrun**. A throwaway instrumented build showed where: the main loop stalls for about 110 ms around 0.1-0.2 s after the window opens (with a few 33 ms gaps until 0.5 s), while Windows and SDL finish setting up the window, and the 50 ms queue runs dry once. Nothing after that in a minute's run. The user heard it as a small pop at the start of the first game only. **Passes** under the amended criterion.
  2. **No device:** the "No audio" notice showed; 59.62 frames per second on the timer over 64 s (the startup stall's 7 frames are dropped by the catch-up limit, not made up). **Passes.**
  3. **Pause and resume:** the music stops and resumes with no stale sound or burst. **Passes.**
  4. **Esc and another game:** the picker is silent, and the next game starts cleanly, with no pop (its window is already set up). **Passes.**
  5. **Changing the default device:** SDL moved the stream with no audible gap, and no lost notice appeared. **Passes.**
  6. **Dragging the window:** silent while dragging, recovering as soon as it is released. **Passes.**
  7. **STOP,** reviewed in code: a stopped game pads its frames with silence, so the queue fills at the normal rate and the loop does not spin. **Passes.**
  8. **The release build** sounds the same. **Passes.**

**Recorded limit:** the startup stall can empty the queue once, as a small pop at the start of the first game. The cure is audio off the main loop, larger than this slice; it is not scheduled.

Next: A7, repeatable audio checks and the listening review ([#109](https://github.com/Lorithan/gameboy-emu/issues/109)).

## A7 decision: headroom (agreed 2026-12-08, [#109](https://github.com/Lorithan/gameboy-emu/issues/109))

The first renders found that **the frontend clipped at full volume.** Through the A5 pipeline at a gain of 1.0, MaxPirate peaked at 1.095 (7 samples beyond full scale in a minute) and Renegade Rush at 1.178 (128 samples).

- **Why:** the core's mix runs from −1 to +1, and four DACs that are on and silent give a steady +1. The high-pass filter removes that offset, as the DMG's output capacitor does, so a swing away from a long steady level overshoots. Its capacitor is a running average of the input and so stays within ±1, which bounds the output at **±2**.
- **The user chose to halve the output** (over keeping 1.0 or a partial 0.75): `AudioPipeline` applies a fixed `HEADROOM` of 0.5 together with the gain. It costs 6 dB and guarantees no clipping for any game. `gain` is unchanged, so A9's volume steps and mute build on the same curve.
- **This amends A5's contract:** the pipeline's output is now the filtered signal × gain × 0.5.

## A7 test contract (agreed 2026-12-08, [#109](https://github.com/Lorithan/gameboy-emu/issues/109))

A7 adds no emulator code; its tests are the assistant's. The user's part is the headroom (implemented, above) and the listening review.

**Behaviour pinned, in the frontend's unit tests (always run):**
- `the_pipeline_resamples_then_filters_then_applies_the_gain_and_headroom` (renamed from A5's `…applies_the_gain`): the output equals the stages run by hand, × gain × 0.5, exactly. Halving is exact in floating point, so where the factor is applied does not matter.
- **New: `full_volume_never_goes_beyond_full_scale`:** the filter's worst case (2 s of +1, then 2 s of −1, then +1 again, opposite on the right) at full volume peaks at no more than 1.0, and above 0.99, so the worst case is reached. Without the headroom it peaks at 2.

**Renders, `frontends/sdl/src/audio/tests/renders.rs`, 3 ignored tests run by `tests/scripts/run-audio-renders.ps1`.** The script first checks each game and its licence file against the existing manifests (`demo-roms.json`, `mbc1-software.json`, `mbc5-software.json`).
- **Each render** runs a game for 3,600 video frames (60.27 s) like the frontend, draining the native stream after every frame and padding a STOP-shortened frame with silence. It passes the stream through the frontend's own `AudioPipeline` at 48 kHz and full volume.
- **The scripts** (each button held for the frames given):
  - `maxpirate_render_is_audible_unclipped_and_unchanged`: Start at frame 400 (a second Start pauses the game and silences it), then Right held for 180 of every 240 frames, and A every 50.
  - `tobutobugirl_render_is_audible_unclipped_and_unchanged`: Start at 600, 700 and 800, then Left and Right in turn, and A every 45.
  - `renegade_rush_render_is_audible_unclipped_and_unchanged`: Start at 600 and 700, then Up and Down in turn, and A every 45.
- **Acceptance, for each render:**
  1. exactly one native frame per M-cycle, every video frame;
  2. **audible:** the output's RMS over the whole render is at least 0.01 (about −40 dBFS);
  3. **unclipped:** no output sample beyond ±1.0;
  4. **unchanged:** six pinned hashes of the native stream, one per 600 video frames (about 10 s), all match. A failure names the first segment that changed.
- **The hashes** are FNV-1a over each frame's left and right `f32` bits. FNV-1a is stable across Rust versions, unlike `DefaultHasher`. They pin the core's exact stream, which is integer arithmetic divided by 480; they don't pin the pipeline's floating-point output, which libm could change across platforms. **They are change detectors, not correctness claims:** an emulator change that alters them must be predicted or explained before they are updated, like any fixture output.
- **WAVs:** with `AUDIO_RENDER_WAV=1`, each render is also written, as the device would get it, to `target/audio-renders/<id>.wav` (48 kHz, 16-bit stereo), for listening.

**Measured (2026-12-08, current `main` plus the headroom):**

| Game | Output RMS | Output peak | Native peak | RMS per 10 s |
|---|---|---|---|---|
| MaxPirate | 0.089 | 0.548 | 0.750 | 0.050, 0.094, 0.098, 0.098, 0.087, 0.097 |
| Tobu Tobu Girl | 0.085 | 0.474 | 1.000 | 0.048, 0.068, 0.093, 0.097, 0.095, 0.095 |
| Renegade Rush | 0.089 | 0.589 | 1.000 | 0.070, 0.084, 0.090, 0.098, 0.099, 0.092 |

None of the three stops the CPU in its minute, so **STOP padding is not exercised here.** It was reviewed in A6's code.

**Validation:**
- Release: the three renders take 19 s; debug gives the same hashes in 244 s.
- With the headroom: the workspace passes 989 with 103 ignored in debug and release (988 + the new pipeline test; + the 3 renders ignored); the script passes all three renders.
- **12 of 13 deliberate breaks fail at least one test** (a scratch copy with its own build folder):
  - **Core, caught by the renders:**
    - a silent mix (all three silent);
    - double the mix level (MaxPirate and Renegade Rush clip; Tobu's hashes change);
    - CH3 muted, CH4 muted, or the wave volume shift ignored (all three change);
    - left and right swapped (MaxPirate and Tobu; Renegade Rush's mix is mono);
    - a wrong duty pattern (MaxPirate and Tobu);
    - NR50's master volume ignored (MaxPirate only; the others play at full master volume);
    - two native frames per M-cycle (all three, at the frame count).
  - **Frontend:** a headroom of 1.0 (both unit tests and two clipping renders), 0.25 (both unit tests), or headroom on the left side only (both unit tests and Renegade Rush's clipping).
  - **The survivor: the 7-bit LFSR's tap moved.** None of the three games uses the 7-bit noise mode in its minute. A3e's unit tests cover that mode against an independent model; the renders only cover what the games play.

**Listening review:** the draft above is finalised with three changes:
- item 3's counters: "no underruns after the first second" (A6's startup stall);
- item 4: mute moves to A9, which builds it;
- item 5 is now judged with the headroom, so the output is 6 dB quieter than at A6. Turn the system volume up to compensate.

## A7 result (2026-12-08, [#109](https://github.com/Lorithan/gameboy-emu/issues/109))

- **The tests** (`7566dc0`): the two pipeline tests and the three renders, as agreed. 989 passed with 103 ignored in debug and release; strict Clippy clean in both; all twenty fixture scripts pass, including `run-audio-renders.ps1`.
- **The user's change:** `AudioPipeline::HEADROOM = 0.5`, applied with the gain in `process`.
- **The listening review,** by the user with the release build (item 3 with the `checked` profile), after the headroom: **all five items pass, with no problems heard.**
  1. Pinned homebrew: MaxPirate, Tobu Tobu Girl and Renegade Rush. **Passes.**
  2. The user's Pokémon. **Passes.**
  3. **11 minutes of play:** 59.72 frames per second (39,617 frames in 663.4 s), **0 underruns** (this time not even the startup one), a queue range of 959 to 2,410 frames at 48 kHz, and no core frames dropped. Sound effects still landed on their events at the end. **Passes.** The low point, 959 frames (20 ms of sound), means the loop sometimes woke about 13 ms later than planned, with room to spare.
  4. Transitions: pause and resume, another ROM, Esc to the picker, dragging the window. **Passes.**
  5. Level, with the 6 dB headroom. **Passes.**

**The audio path is complete:** the APU, the pipeline, the device and the pacing are all in place, with M7's repeatable checks (gate item 1) and the listening review done. The remaining M7 slices are usability (A8-A11), the README, the compatibility report and the release.

Next: A8, the settings file ([#110](https://github.com/Lorithan/gameboy-emu/issues/110)).

## A8 decisions (agreed 2026-12-08, [#110](https://github.com/Lorithan/gameboy-emu/issues/110))

The user chose serde over the hand-written format of decision 10, and TOML on the assistant's recommendation, and took every other recommendation.

1. **Location:** `settings.toml` in SDL's `get_pref_path("", "gameboy-emu")` (`%APPDATA%\gameboy-emu\` on Windows; SDL creates the folder). An empty organisation keeps the path short and anonymous. If SDL gives no folder, the app runs on the defaults with a notice and never writes. No portable mode for now.
2. **Format: TOML, through `serde` (with `derive`) and `toml`,** dependencies of the frontend crate only (the core stays dependency-free). Both are MIT or Apache-2.0; A14 lists them in the release notices. JSON was rejected because it allows no comments and one stray comma breaks the file.
   - Top-level keys: `volume` (an integer, 0 to 100) and `muted` (a boolean).
   - A10 and A11 add tables later, storing keys by SDL's scancode names as strings: neither `Scancode` nor the core's `Button` is serde-aware, and the core should not depend on serde for this.
3. **A bad file:**
   - **Any error** (TOML syntax, a wrong type, an out-of-range value found by a validation step after parsing) gives **the defaults for the whole file and a notice**. Per-key fallbacks would need a custom deserialiser for every field. The notice carries `toml`'s line and column.
     - **Amended 2026-12-08 (the user):** a whole-number `volume` outside 0 to 100 (including `-1` and `256`, which no `u8` holds) resets **only the volume** to its default, with a notice, and keeps the rest; the file is still left untouched until a change. `volume` is read as an `i64` (TOML's integer) into a private raw struct, then converted. `parse` returns the settings and an optional notice. Wrong types and syntax still discard the whole file.
   - **Missing keys** take their defaults (`#[serde(default)]`), so older files load after new settings are added.
   - **Unknown keys are kept** (flattened into a `toml::Table`) and written back, so a newer version's settings survive a run of an older one.
   - **No file:** the defaults, silently; the file is created at the first change. **An unreadable file** (any error but "not found") or **non-UTF-8 content:** the defaults and a notice.
   - **Never overwritten until the user changes a setting.** It is then rewritten whole; comments written by hand are lost (`toml_edit` would keep them; not worth it).
   - Notices reach the screen, like `init_audio`'s.
4. **Writing:** at once on every change, atomically, as saves do: a temporary file, `sync_all`, then a rename. The user may generalise `write_save` into a shared helper.
5. **Structure:** a pure `Settings` type (`volume`, `muted`, the unknown keys) with pure parsing and text conversion, and a thin file layer to load from and save to a path, tested against temporary folders without SDL. `Application` owns the settings and their path; sessions take the gain from them.
6. **A8 wires up reading:** `volume` and `muted` are applied to the gain at startup, replacing the fixed `gain(MAX_VOLUME, false)`, so editing the file and relaunching is a manual check. The writer is built and tested in A8 and first called by A9's hotkeys. **Defaults:** volume 100 and `muted = false`.
7. **Not in A8:** bindings (A10), gamepads (A11), fullscreen (A9, not persisted). Window size and position are not persisted in the first release. **Amended 2026-12-08 (the user, at A9):** fullscreen is persisted after all, as a `fullscreen` key.

## A8 test contract (agreed 2026-12-08, [#110](https://github.com/Lorithan/gameboy-emu/issues/110))

**Dependencies (the user adds them):** in `frontends/sdl/Cargo.toml`, `serde = { version = "1", features = ["derive"] }` and `toml = "1"`. The reference resolved serde 1.0.230 and toml 1.2.3 (TOML 1.1).

**Names (proposed), in a new frontend module `settings`:**
- `Settings` with public `volume: u8` and `muted: bool`, and the unknown keys in a `toml::Table`. It derives `Debug`, `Clone`, `PartialEq`, `Serialize` and `Deserialize`, and implements `Default`.
- `Settings::parse(text: &str) -> Result<Settings, E>`, where `E: Display`; `Settings::to_text(&self) -> String`; `Settings::gain(&self) -> f32`.
- `load(path: &Path) -> (Settings, Option<String>)`: the settings and a notice, if any.
- `save(path: &Path, settings: &Settings) -> io::Result<()>`, writing through `<path>.tmp`.

**Behaviour pinned:**
- **Defaults:** volume `MAX_VOLUME` (100) and not muted; an empty text and any missing key take them.
- **Parsing:** comments and blank lines are allowed. Every volume from 0 to 100 is accepted. Anything else is an error: above 100, negative, above 255, a float, a string, a non-boolean `muted`, a key given twice (TOML forbids it), or bad syntax. A syntax error's message names its line ("line 2").
- **Writing:** text round-trips exactly; the written text is TOML holding `volume` and `muted`; unknown keys and tables survive parsing and rewriting.
- `gain()` equals `gain(volume, muted)`.
- **`load`** never writes:
  - a missing file gives the defaults, no notice, and creates nothing;
  - a valid file loads without a notice;
  - every invalid text, non-UTF-8 content, and an unreadable path (a folder) give the defaults and a notice, and leave the file byte-for-byte untouched.
- **`save`:**
  - saving and loading give back the same settings, unknown keys included;
  - only `settings.toml` remains afterwards;
  - it replaces an invalid file;
  - if the write fails before the rename (a folder in the temporary file's place), the old file survives unchanged;
  - saving into a missing folder fails and creates nothing (SDL creates the real folder).

**Left open:**
- **The notices' wording.** `toml`'s messages span several lines with a source excerpt, so the on-screen notice should probably be condensed to one line. The tests only pin that the syntax error's message names its line.
- **The error type.**
- **Where the atomic write lives:** a helper shared with saves, or the settings module's own.
- **How `Application` finds the path and hands the gain to sessions.** That wiring is checked by hand: edit the file and relaunch.

**Tests (uncommitted in the working tree until the user's implementation): `frontends/sdl/src/settings/tests.rs`, 22:**
- **Defaults and parsing:** `the_defaults_are_full_volume_and_not_muted`, `an_empty_file_gives_the_defaults`, `missing_keys_take_their_defaults`, `comments_and_blank_lines_are_allowed`, `every_volume_from_zero_to_the_maximum_is_accepted`, `a_volume_above_the_maximum_is_an_error`, `every_invalid_text_is_an_error`, `a_syntax_error_names_its_line`
- **Writing:** `settings_round_trip_through_text`, `the_written_text_holds_the_known_keys_as_toml`, `unknown_keys_and_tables_survive_a_rewrite`, `the_gain_follows_the_volume_and_mute`
- **Loading:** `a_missing_file_gives_the_defaults_silently_and_creates_nothing`, `a_valid_file_loads_without_a_notice`, `an_invalid_file_gives_the_defaults_and_a_notice_and_is_left_untouched`, `a_file_that_is_not_utf8_gives_the_defaults_and_a_notice`, `an_unreadable_file_gives_the_defaults_and_a_notice`
- **Saving:** `saving_then_loading_gives_the_same_settings`, `saving_leaves_only_the_settings_file`, `saving_replaces_an_invalid_file`, `a_failed_save_leaves_the_old_file_intact`, `saving_into_a_missing_folder_fails_and_creates_nothing`

**Manual check after the implementation:**
1. With no file, the game plays at full volume and no file is created.
2. A file with `volume = 50` is quieter after a relaunch, and `muted = true` is silent.
3. A broken file shows a notice, plays at full volume, and is left unchanged.

**Against the current frontend:** the tests do not compile, because the module does not exist yet.

**Validation** (a throwaway reference in a scratch worktree on `dda3b53`, with its own build folder, 2026-12-08):
- **The reference passes all 22 tests:** **1,011 passed with 103 ignored** in debug and release (989 + 22). fmt and strict Clippy are clean in both.
- **17 of 17 deliberate breaks fail at least one test:**
  - **Defaults:** a default volume of 50; no `#[serde(default)]`.
  - **Range:** no range check; a range check off by one.
  - **Unknown keys:** not flattened; flattened but not written.
  - **Loading:** a missing file giving a notice; a missing file created; an invalid file overwritten on load; non-UTF-8 content or an unreadable file with no notice.
  - **Saving:** writing in place; never renaming; creating missing folders.
  - **Gain and errors:** a gain that ignores mute; parse errors giving the defaults; errors without a location.

## A8 result (2026-12-08, [#110](https://github.com/Lorithan/gameboy-emu/issues/110))

The user's implementation:
- **Dependencies:** `serde` (with `derive`) and `toml` in `frontends/sdl/Cargo.toml`.
- **`frontends/sdl/src/settings.rs`:**
  - `Settings` has `#[serde(default)]` on the struct, so missing keys take `Default` (`MAX_VOLUME`, not muted), and flattens unknown keys into a private `toml::Table`.
  - `parse` returns a private `ParseError`, with one variant wrapping `toml::de::Error` (shown as the first line of its message, which carries the line and column) and one for the range check.
  - `load` and `save` take `impl AsRef<Path>`, so the tests pass paths without `&`. `save` reuses `saves::write_save`.
- **`frontends/sdl/src/lib.rs`:** `Application` keeps `settings`, an `Option<PathBuf>` (`None` when SDL gives no folder, with a notice), and the load notice, shown on the first screen. Each update passes the gain with the stream, as one `Option<(&AudioStream, f32)>`, so a volume change will apply within a video frame, and the clock tests' `update(None)` calls are unchanged.
- **Until A9:** `save` and `to_text` carry `cfg_attr(not(test), expect(dead_code, …))`, and `settings_path`, which no build reads yet, a plain `expect(dead_code, …)`.
- **Left as is (the user's choice):** read errors and the range error do not name the file or say the defaults are in use.

**Bugs found in review (all fixed):**
- `#[serde(default)]` on the fields gave a missing volume `u8`'s default, 0 (silence), not 100;
- a missing file showed a notice;
- the `toml` error's location was replaced by fixed text;
- `load` was given the preferences folder, not `settings.toml` inside it (no test can see that wiring);
- a failed `get_pref_path` ended startup, and then gave an empty path, which Windows reports as "not found", so no notice.

**Checks:**
- fmt and strict Clippy are clean in debug and release; the workspace passes **1,011 with 103 ignored** in both, the reference's count.
- All twenty fixture scripts pass.
- **The manual check** (the user, 2026-12-08): no file plays at full volume and creates nothing; `volume = 50` is quieter; `muted = true` is silent; `volume = = 50` shows a notice naming line 1, plays at full volume, and is left unchanged. **All four pass.**

Next: A9, volume, mute and fullscreen ([#111](https://github.com/Lorithan/gameboy-emu/issues/111)).

### A8 amendment: an out-of-range volume (agreed 2026-12-08)

After A8 closed, the user decided an out-of-range volume should not discard the whole file (decision 3, amended above).
- **Names:** `Settings::parse` now returns `Result<(Settings, Option<String>), E>`: the settings, and a notice when a value was replaced.
- **Tests (in the working tree until the user's change):** 23, up from 22.
  - `a_volume_above_the_maximum_is_an_error` is replaced by `an_out_of_range_volume_takes_the_default_with_a_notice_and_keeps_the_rest`. For -1, 101, 150, 255, 256, `i64::MIN` and `i64::MAX`, beside `muted = true` and an unknown key, the volume takes the default, mute and the unknown key are kept, and there is a notice.
  - New: `an_out_of_range_volume_in_a_file_keeps_the_rest_with_a_notice_and_is_left_untouched`.
  - The three integer cases leave the invalid list, and every valid parse must give no notice.
- **Validation** (a scratch reference on `ba295db` with a private `RawSettings` holding an `i64` volume): 23 of 23 pass; **1,012 passed with 103 ignored** in debug and release; strict Clippy clean. **7 of 7 breaks caught:**
  - the whole file rejected, which is the committed code's behaviour;
  - the volume read as a `u8`;
  - clamping instead of the default;
  - no notice;
  - mute, or the unknown keys, dropped when the volume is replaced;
  - a notice for a valid volume.
- **Against the committed code:** the tests do not compile, because `parse` returns no notice yet.
- **Result (2026-12-08):**
  - **The user's implementation:** a private `RawSettings` (volume as `i64`) is read by serde. `parse` resets an out-of-range volume to the default with a notice, then converts through a `From<RawSettings>` whose `as u8` relies on that check. The user judged the unchecked `From` acceptable, since `RawSettings` is private and `parse` is its only caller.
  - **Bug found in review (fixed):** the first version noticed the bad value but converted with `u8::try_from`, which keeps 101 to 255.
  - **Checks:** 23 of 23 pass; **1,012 passed with 103 ignored** in debug and release; fmt and strict Clippy clean; all twenty fixture scripts pass.

## A9 decisions (agreed 2026-12-08, [#111](https://github.com/Lorithan/gameboy-emu/issues/111))

The user took every recommendation, and chose to persist fullscreen (amending A8 decision 7). Decision 10's mute on Ctrl+M and fullscreen on F11 are confirmed.

1. **Keys:**
   - volume up: **Ctrl+=** (with or without Shift, so Ctrl++ works too) and **keypad +**;
   - volume down: **Ctrl+-** and **keypad −**;
   - both repeat when held;
   - mute: **Ctrl+M**; fullscreen: **F11**; neither repeats.
   - Ctrl keeps the app's keys apart from the plain keys A10 lets players bind, like Ctrl+P and Ctrl+O. **App hotkeys are handled first and never reach the Game Boy's input.**
2. **Steps:** a volume key moves to the next multiple of 5 in its direction, clamped to 0-100 (47 goes up to 50 and down to 45).
3. **Volume and mute:** a volume key unmutes. Volume 0 and mute stay separate, so unmuting restores the volume.
4. **Where:** the volume and mute keys work in a running game, paused or not. F11 works everywhere, picker included.
5. **Notices:** a short message ("Volume 55%", "Muted", "Sound on") that replaces the current notice and shows for about 1.5 s, against 5 s for errors. A failed save keeps the change for this run and says it was not saved. With no preferences folder, nothing is saved and nothing is repeated on each key, since startup already said so.
6. **Saving:** at once, on every change (A8 decision 4). **Risk:** a held volume key repeats about 30 times a second, each with `sync_all`. It is checked by hand with the underrun counter; if it stutters, save on release or after a short delay.
7. **Fullscreen:** borderless desktop fullscreen (SDL3's default), not a display-mode change. Esc keeps its meaning (to the picker), and F11 is the only way out. **Persisted** as `fullscreen` (default false), applied at startup and saved on each F11. The cursor stays visible.
8. **Testing:** pure tests for the keys, the steps, mute and fullscreen with their notices, and the `fullscreen` setting; A8's tests cover saving. A manual checklist covers the rest, including the held key and that a hotkey never presses a Game Boy button.

## A9 test contract (proposed 2026-12-08, [#111](https://github.com/Lorithan/gameboy-emu/issues/111))

> **Amended 2026-12-09:** `Hotkey` covers every app-level action, `Settings::apply` is replaced by two methods, and notices get a kind. See "A9 amendment: app hotkeys and notice kinds" below, which takes precedence over this section where they differ.

**Names (proposed):**
- **A new frontend module `hotkeys`:**
  - `Hotkey`, an enum with `VolumeUp`, `VolumeDown`, `ToggleMute` and `ToggleFullscreen`, deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`;
  - `hotkey(scancode: Scancode, keymod: Mod, repeat: bool) -> Option<Hotkey>`;
  - `step_volume(volume: u8, up: bool) -> u8`.
- **In `settings`:** a public `fullscreen: bool` on `Settings`, and `Settings::apply(&mut self, hotkey: Hotkey) -> Option<String>`, which changes the settings and gives the notice to show.

**Behaviour pinned:**
- **Keys:**
  - volume up is Ctrl+= (left or right Ctrl, with or without Shift) or keypad + (with or without Ctrl), repeating;
  - volume down is the same with - and keypad −;
  - Ctrl+M mutes, F11 toggles fullscreen, and neither repeats;
  - =, - and M without Ctrl (plain, with Shift, or with Alt) are not hotkeys;
  - nor are P, O, X, Return, Up, F10 or F12, with or without Ctrl.
- **Steps:**
  - examples: 0→5/0, 3→5/0, 5→10/0, 47→50/45, 50→55/45, 98→100/95, 100→100/95;
  - for every volume from 0 to 100, both directions land on a multiple of 5 within range, move unless at a limit, and move by at most 5;
  - 20 steps cross the whole range both ways.
- **`apply`:**
  - a volume key steps the volume, unmutes (even at a limit), and gives a notice containing the new value and `%`;
  - mute toggles, keeps the volume, and gives two different, non-empty notices;
  - volume 0 is not mute;
  - fullscreen toggles with no notice and changes nothing else, and the volume and mute keys leave fullscreen alone;
  - the gain follows.
- **Settings:**
  - `fullscreen` defaults to false, is read, written and round-trips;
  - `fullscreen = 1` is invalid;
  - an out-of-range volume keeps it.

**Left open:**
- the notices' exact wording beyond the number;
- the short notice duration and how it is passed;
- how `Application` routes hotkeys before the game input (the manual check confirms that no hotkey presses a button);
- applying fullscreen to the window at startup and on F11;
- where the save failure notice comes from.

**Tests (uncommitted in the working tree until the user's implementation), 18 new:**
- **`frontends/sdl/src/hotkeys/tests.rs`, 16:**
  - keys: `ctrl_equals_and_keypad_plus_raise_the_volume_and_repeat`, `ctrl_minus_and_keypad_minus_lower_the_volume_and_repeat`, `ctrl_m_toggles_mute_once_per_press`, `f11_toggles_fullscreen_once_per_press`, `the_plain_keys_are_left_to_the_game`, `other_keys_are_not_these_hotkeys`;
  - steps: `a_step_goes_to_the_next_multiple_of_five`, `every_step_lands_on_a_multiple_of_five_within_range`, `twenty_steps_cross_the_whole_range`;
  - `apply`: `a_volume_key_steps_the_volume_and_names_it`, `a_volume_key_unmutes`, `mute_toggles_and_keeps_the_volume`, `volume_zero_is_not_mute`, `fullscreen_toggles_without_a_notice_and_touches_nothing_else`, `volume_and_mute_keys_leave_fullscreen_alone`, `the_gain_follows_the_hotkeys`.
- **`frontends/sdl/src/settings/tests.rs`, 2 new:** `fullscreen_is_read_and_round_trips` and `an_out_of_range_volume_keeps_fullscreen`. Also, `fullscreen = 1` joins the invalid texts, and the defaults test (renamed `the_defaults_are_full_volume_not_muted_and_windowed`) checks fullscreen.

**Manual checklist (the user runs; the assistant announces each run):**
1. Ctrl+= and Ctrl+- step by 5 with a notice, held keys repeat, and the limits hold. The keypad keys work too.
2. Ctrl+M mutes and unmutes, and a volume key unmutes.
3. The volume, mute and fullscreen survive a relaunch, and the file shows them.
4. **Holding a volume key for a few seconds** with the `checked` profile: no audible stutter, and no underruns beyond the startup one.
5. F11 in the picker and in a game, back and forth, and across Esc to the picker and another game. Fullscreen at startup when saved.
6. No hotkey presses a Game Boy button: with = or M bound to a button (or by watching a game that reacts to every key), Ctrl+= and Ctrl+M do nothing in the game.
7. With the settings file read-only, a change applies for the run and a notice says it was not saved.

**Against the current frontend:** the tests do not compile, because the `hotkeys` module, `fullscreen` and `apply` do not exist yet.

**Validation** (a throwaway reference in a scratch worktree on `3dad239`, with its own build folder, 2026-12-08):
- **The reference passes all 41 settings and hotkey tests:** **1,030 passed with 103 ignored** in debug and release (1,012 + 18). fmt and strict Clippy are clean.
- **21 of 21 deliberate breaks fail at least one test:**
  - **Keys:** plain = raising the volume; the keypad needing Ctrl; right Ctrl ignored; Ctrl+Shift rejected; volume keys not repeating; mute or F11 repeating; F11 needing Ctrl; mute on any modifier.
  - **Steps:** plain +5 steps; no upper clamp; down always −5.
  - **`apply`:** volume keys keeping mute; mute zeroing the volume; a notice without the number; the same mute and unmute notice; fullscreen never toggling, or giving a notice; volume keys clearing fullscreen.
  - **Settings:** fullscreen not read, or not written.

## A9 amendment: app hotkeys and notice kinds (agreed 2026-12-09, [#111](https://github.com/Lorithan/gameboy-emu/issues/111))

Raised by the user in review: a hotkey is any app-level control action, not only one that changes the settings, so pausing and opening a ROM belong with the others, and `Settings` should not need a catch-all for actions that are not about it. The user also proposed an app-owned notice queue; for A9 the agreed step is smaller, and the queue goes to the new M8 milestone.

**Decisions (amending A9 decisions 1, 4 and 5):**
1. **`Hotkey` names every app-level action:** `VolumeUp`, `VolumeDown`, `ToggleMute`, `ToggleFullscreen`, `TogglePause` (Ctrl+P) and `OpenRom` (Ctrl+O). Neither of the new two repeats. Plain P and O are not hotkeys; plain O stays the picker's own key, in `lib.rs`.
2. **`Settings::apply` is dropped.** `Application` is the one place that dispatches a `Hotkey`:
   - `Settings::step_volume(&mut self, up: bool) -> String` steps the volume through `hotkeys::step_volume`, unmutes, and gives the notice ("Volume 55%");
   - `Settings::toggle_mute(&mut self) -> String` gives "Muted" or "Sound on";
   - fullscreen stays a field flip in `Application`, made only once the window's `set_fullscreen` succeeds;
   - pause and open-ROM change no settings.
3. **Where:** pause works in a running game, as before, and moves out of `Session::handle_input` into the hotkey path, so `Session` keeps only `pause`, `unpause` and `is_paused`. Ctrl+O works everywhere, as before. Volume and mute stay in a running game; F11 stays everywhere.
4. **Notices carry a kind:** for example `Info` (about 1.5 s) and `Error` (5 s), the kind giving the duration. There is still one current notice, and a new one replaces it, so a held volume key never builds a backlog. It stays in `Session`, since every short notice comes from a running game. Failures (saving, fullscreen) are shown through `Screen::report`.
5. **Deferred to M8, GUI overhaul** ([milestone](https://github.com/Lorithan/gameboy-emu/milestone/9), after the first release): an `Application`-owned notice queue with kinds for duration, position and colour ([#122](https://github.com/Lorithan/gameboy-emu/issues/122)); a settings menu ([#123](https://github.com/Lorithan/gameboy-emu/issues/123)); a library picker ([#124](https://github.com/Lorithan/gameboy-emu/issues/124)). Whether app hotkeys are rebindable is an open question for the A10 decisions.

**Test changes (still 18 new tests):**
- **`hotkeys/tests.rs`, 10:** the six key tests and three step tests stay. P and O leave `other_keys_are_not_these_hotkeys` and join `the_plain_keys_are_left_to_the_game` (without Ctrl). New: `ctrl_p_pauses_and_ctrl_o_opens_a_rom_once_per_press` (left or right Ctrl, with or without Shift; neither repeats). The seven `apply` tests leave this file.
- **`settings/tests.rs`, 8:** the two fullscreen tests, plus six for the methods: `a_volume_step_moves_the_volume_and_names_it`, `a_volume_step_unmutes` (at both limits too), `mute_toggles_and_keeps_the_volume`, `volume_zero_is_not_mute`, `volume_and_mute_leave_fullscreen_alone` and `the_gain_follows_the_volume_step_and_mute`. The fullscreen-toggle test is dropped, since there is no settings method for it.
- **Left open, checked by hand:** the notice kinds' names and how a session is given one; the pause and open-ROM wiring.
- **Manual checklist addition:** 8. Ctrl+P pauses and resumes a game and does nothing in the picker; Ctrl+O opens the dialog from both; neither is felt by the game.

**Validation** (a throwaway reference in a scratch worktree on `44d9439`, with its own build folder, 2026-12-09):
- **The reference passes all 41 settings and hotkey tests:** **1,030 passed with 103 ignored** in debug and release. fmt and strict Clippy are clean.
- **28 of 28 deliberate breaks fail at least one test:**
  - **Keys:** the keypad needing Ctrl, or keypad − missing; plain = raising the volume; volume keys not repeating; nothing filtered on repeat; right Ctrl ignored; Ctrl+Shift rejected; M or P without Ctrl; Ctrl+O missing; pause and open-ROM swapped; F11 needing Ctrl; F12 as fullscreen; Ctrl+X as a hotkey.
  - **Steps:** plain +5; no upper clamp; down staying on a multiple of 5; down always −5; steps of 10.
  - **Methods:** a step keeping mute, or unmuting only when the volume moved; a notice without `%`, or naming the old volume; mute only muting; one notice for mute and unmute; mute zeroing the volume; a step clearing fullscreen; volume 0 counted as muted.

## A9 result (2026-12-09, [#111](https://github.com/Lorithan/gameboy-emu/issues/111))

**A9 is complete.**

- **The user's implementation:**
  - **`hotkeys`:** `Hotkey` with all six actions; `hotkey()` matching on the scancode and repeat, with Ctrl guards; `step_volume` built on `next_multiple_of`.
  - **`Settings`:** `fullscreen`, `step_volume` and `toggle_mute`.
  - **`Application::handle_hotkeys`:** dispatches every action. Volume and mute are ignored in the picker. Fullscreen flips the setting only once `set_fullscreen` succeeds. Pause moved out of `Session::handle_input`.
  - **Startup:** settings are loaded before the window is built. If startup fullscreen fails, the setting takes the window's real state in memory, and the file keeps the player's choice.
  - **Notices:** `Notice { message, kind }` with `NoticeKind::Info` (1.5 s) and `Error` (5 s). `Screen::report` takes a `Notice`, and the picker shows only errors. "audio device restored" is info, "lost" is an error.
- **Found in review (all fixed by the user):**
  - the first version had no tests wired, no keypad keys, no unmute and no notices;
  - volume and mute worked in the picker;
  - a failed fullscreen toggle still flipped and saved the setting;
  - the pause toggle was inverted;
  - errors went to `settings_notice`, which is read only at startup;
  - a failed startup fullscreen was ignored;
  - `NoticeKind` was public.
  - The review also prompted the amendment above.
- **Checks:**
  - 41 of 41 settings and hotkey tests pass;
  - **1,030 passed with 103 ignored** in debug and release;
  - fmt and strict Clippy (debug and release) clean;
  - all twenty fixture scripts pass, the audio render hashes unchanged.
- **Manual checklist, all 8 items passed** (the user, 2026-12-09).
  - **Item 4,** holding a volume key with the `checked` profile: "frames 1165 in 19.60 s (59.44/s); underruns: 0, queue range: Some((571, 2410)), audio frames dropped: 0". Saving on every repeat causes no underruns. The queue's low point, 571 frames, is below the 959 of A7's long listening run but far from empty, so saving stays immediate (decision 6).
  - **Item 6:** the hotkeys never reach the game. Ctrl+Z and Ctrl+X do press buttons, as intended: only hotkey combinations are withheld (A9 decision 1).
  - **Considered and declined:** dropping every Ctrl-modified game key. It would swallow game input while Ctrl is held, and it would break Ctrl bound as a button. It is revisited in the A10 decisions, alongside rebindable hotkeys.

## A11 decisions (agreed 2026-12-09, [#113](https://github.com/Lorithan/gameboy-emu/issues/113))

A11 comes before A10 (the user's choice, 2026-12-09). The user took every recommendation. Decision 5's shared-button edge has no clean answer, only compromises, and the user accepted it as it stands.

1. **API:** SDL3's gamepad subsystem, with the standard mapping and SDL's built-in controller database. Devices SDL cannot map as gamepads are ignored. If the subsystem fails to start, an error notice is shown and the keyboard carries on, as with audio.
2. **Default layout** (decision 10's proposal, by position, not label):
   - east face button → A, south → B (the Game Boy's arrangement, A to the right of B);
   - Start → Start, Back → Select;
   - D-pad and left stick → D-pad;
   - nothing else is bound (shoulders, triggers, right stick, Guide).
3. **Left stick:** each axis on its own, so diagonals work. A direction presses at 50% of full tilt and releases below 40%, so a stick resting near the threshold cannot flicker. It is a pure function with exact tests.
4. **The input model:** `Input`'s key type becomes one enum for every source, keyboard keys, pad buttons and stick directions. The keyboard and every pad feed the one `Input`. The D-pad and the stick are separate entries, so releasing one keeps the button held while the other holds it.
5. **More than one pad:** every connected pad drives the one Game Boy, and pads are not told apart. **Known edge, accepted:** if two pads hold the same button and one releases it, the button is released.
6. **Connecting and disconnecting:**
   - a pad is opened when SDL reports it, including those already connected at startup, and closed when removed;
   - removing a pad releases the pad inputs that were held;
   - "Gamepad connected: <name>" and "Gamepad disconnected" are info notices, so they show in a game only;
   - no automatic pause on disconnect; Ctrl+P is there.
7. **Not in A11:**
   - hotkeys from a pad (with A10's question of rebindable hotkeys);
   - using the picker from a pad (M8's library picker, [#124](https://github.com/Lorithan/gameboy-emu/issues/124));
   - rumble, gyro, touchpad and on-screen button labels.
8. **Testing:** pure tests of the default layout, the stick thresholds, the keyboard and a pad sharing a button, the D-pad and the stick sharing a direction, and a disconnect releasing only pad inputs. A manual checklist covers the user's 8BitDo Ultimate (XInput; there is no Bluetooth on the user's PC, so its Switch Pro mode is not tested), plugging in and unplugging mid-game, and window focus.

## A11 test contract (agreed 2026-12-09, [#113](https://github.com/Lorithan/gameboy-emu/issues/113))

**Names (proposed), all in `input`:**
- `DEFAULT_PAD_BINDINGS: [(sdl3::gamepad::Button, Button); 8]`. `DEFAULT_BINDINGS` stays the keyboard's table, unchanged.
- `StickDirection` (`Up`, `Down`, `Left`, `Right`).
- `Control`, an enum with `Key(Scancode)`, `Pad(gamepad::Button)` and `Stick(StickDirection)`, deriving `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash`.
- **`Input` is no longer generic** (the user, 2026-12-09: a type parameter with one use only clutters the API, and no second key type is foreseen; A10's remap screen captures `Control`s too). `Input::new` takes `(Control, Button)` pairs, and `Session::handle_input` takes `&mut Input`.
- `default_controls() -> Vec<(Control, Button)>`: the keyboard table, then the pad table, then the four stick directions.
- `STICK_PRESS: i16 = 16_384` and `STICK_RELEASE: i16 = 13_107`.
- `Stick` (`Default`), with `motion(&mut self, axis: gamepad::Axis, value: i16) -> StickChange`. `StickChange { pub released: Option<StickDirection>, pub pressed: Option<StickDirection> }` derives `Debug`, `Default`, `Clone`, `Copy`, `PartialEq` and `Eq`. The release comes first when both are set.
- `Input::release_matching(&mut self, matches: impl Fn(&Control) -> bool) -> Vec<InputEvent>`, for a disconnect.

**Behaviour pinned:**
- **Layout:**
  - the pad table is exactly: the D-pad to the directions, East → A, South → B, Start → Start, Back → Select;
  - `default_controls()` is the 15 keys, 8 pad buttons and 4 stick directions, nothing bound twice;
  - every Game Boy button is reachable from a pad alone.
- **Sharing:** the D-pad and the stick hold a direction together, and so do a key and a pad button for A. Releasing one keeps the button held.
- **Stick:**
  - the thresholds are exactly 16,384 and 13,107 (50% and 40% of 32,767);
  - a direction presses at `±STICK_PRESS` but not one short of it;
  - a held direction stays held down to `STICK_RELEASE` and releases one below it;
  - between the thresholds, nothing new is pressed;
  - Y is Up when negative, as SDL reports it;
  - a flick across releases one side and presses the other in one change, and a flick short of half tilt only releases;
  - `i16::MIN` and `i16::MAX` are handled;
  - the axes are independent, so diagonals work;
  - repeated motion reports nothing new;
  - the right stick and the triggers change nothing and leave the left stick's state alone.
- **`release_matching`:**
  - it releases only the matching keys; a button another key still holds stays held;
  - a direction is handed back to the other source's held opposite (release Left, press Right);
  - the released keys are forgotten, so their later key-ups do nothing and a new press starts fresh.

**Left open:**
- where each pad's `Stick` lives (one per pad, by `JoystickId`, is recommended, so two pads' sticks cannot fight) and resetting it on disconnect;
- opening and closing pads, and their notices;
- the event routing in `Application` and `Session`;
- how `Session::handle_input` turns SDL events into `Control`s.

**Tests (uncommitted in the working tree until the user's implementation), 17 new:**
- **`frontends/sdl/src/input/tests.rs`, 3:** `release_matching_releases_only_the_matching_keys`, `release_matching_hands_a_direction_back_to_the_other_source` and `release_matching_forgets_the_keys_it_released`, plus `mod gamepad;`. With `Input` concrete, the 10 F3 tests keep their one-character names, now turned into `Control`s by a `key` helper: letters and Return are keyboard keys, and `^ v < >` and `x` are pad buttons (the D-pad and East). Their checks are unchanged.
- **`frontends/sdl/src/input/tests/gamepad.rs`, 14:**
  - layout: `the_default_pad_table_maps_the_dpad_east_south_start_and_back`, `the_default_controls_join_the_keyboard_pad_and_stick`, `every_game_boy_button_is_reachable_from_a_pad_alone`, `the_dpad_and_the_stick_hold_a_direction_together`;
  - stick: `the_thresholds_are_half_and_forty_percent_of_full_tilt`, `a_direction_presses_at_half_tilt`, `a_held_direction_releases_below_forty_percent`, `between_the_thresholds_nothing_new_is_pressed`, `the_y_axis_is_up_when_negative`, `a_flick_across_releases_one_side_and_presses_the_other`, `the_full_range_is_safe`, `the_axes_are_independent_so_diagonals_work`, `repeated_motion_reports_nothing_new`, `other_axes_change_nothing`.

**Manual checklist (the user runs; the assistant announces each run), with the 8BitDo Ultimate in XInput mode:**
1. The pad plays a game: the D-pad and left stick move, East is A, South is B, Start and Back work. Diagonals work on the stick.
2. The stick near half tilt does not flicker, and letting go releases.
3. The keyboard and the pad together: holding A on both, then releasing either, keeps A held until both are up.
4. Plugging the pad in mid-game shows "Gamepad connected: <name>" and it works at once. A pad connected before launch works without replugging.
5. Unplugging mid-game while holding a direction releases it (the character stops) and shows "Gamepad disconnected". The keyboard keeps working. Plugging it back in works again.
6. Losing window focus while holding a pad button releases it.
7. The picker is unaffected by the pad, and Esc, the hotkeys and the keyboard still work as before.

**Against the current frontend:** the tests do not compile, because none of the names exist yet.

**Validation** (a throwaway reference in a scratch worktree on `afea531`, with its own build folder, 2026-12-09):
- **The reference passes all 27 input tests:** **1,047 passed with 103 ignored** in debug and release (1,030 + 17). fmt and strict Clippy are clean. Rerun on 2026-12-09 with `Input` made concrete (the user's amendment): the same counts, and the same 19 of 19 breaks caught.
- **19 of 19 deliberate breaks fail at least one test:**
  - **Layout:** East and South swapped; Guide in place of Back; D-pad Up and Down swapped; no stick, or no pad, in the defaults.
  - **Stick:** a press threshold of 16,000; no hysteresis; pressing only above half tilt; releasing at 40% rather than below it; Y not inverted; the right stick driving too; one state for both axes; full tilt left ignored; a flick across only releasing; repeated motion pressing again; a release reported on every motion.
  - **`release_matching`:** ignoring the predicate; keeping the keys; releasing silently.

## A11 result (2026-12-09, [#113](https://github.com/Lorithan/gameboy-emu/issues/113))

**A11 is complete.** The contract above was agreed as proposed, with the user's amendment that `Input` is concrete.

- **The user's implementation:**
  - **`input`:**
    - `Control` (`Key`, `Pad`, `Stick`) is the key of one concrete `Input`;
    - `DEFAULT_PAD_BINDINGS`, and `default_controls()` returning the joined `Vec`;
    - `Stick` keeps the held direction of each axis, not the raw value;
    - `Input::release_matching`.
  - **`Application`:**
    - an `Option<GamepadSubsystem>`, where a failure becomes an error notice and the keyboard carries on;
    - opened pads in a map from `JoystickId` to the `Gamepad` and its own `Stick`;
    - "Gamepad connected: <name>" and "Gamepad disconnected" info notices;
    - a removal drops the pad and its stick, then releases every pad and stick input (decision 5).
  - **`Session::handle_input`:** feeds pad buttons and stick changes to `Input`, the release before the press.
- **Found in review (all fixed by the user):**
  - `Input` had grown `len`, `contains`, `iter` and `IntoIterator` to satisfy tests that expected `default_controls()` to return a `Vec`;
  - the stick compared the threshold against the last raw value, so a held direction that drifted into the 40-50% band never released, and it never stored its state;
  - the press thresholds were exclusive;
  - no pad was ever opened, so SDL sent no gamepad events;
  - there were no connect or disconnect notices;
  - one `Stick` was shared by every pad;
  - a gamepad subsystem failure aborted startup;
  - the connect notice named the id, not the pad.
- **Checks:**
  - all 27 input tests pass;
  - **1,047 passed with 103 ignored** in debug and release;
  - fmt and strict Clippy (debug and release) clean;
  - all twenty fixture scripts pass.
- **Manual checklist, all 7 items passed** (the user, 2026-12-09, 8BitDo Ultimate in XInput mode).
- **Known and accepted:**
  - removing one pad releases every pad's held inputs (decision 5);
  - after focus loss or a screen change, a stick still tilted presses again only after returning past 40%, like having to press a key again;
  - with several startup errors, the picker shows only the last; M8's notice queue ([#122](https://github.com/Lorithan/gameboy-emu/issues/122)) covers it.

## A10 decisions (agreed 2026-12-09, [#112](https://github.com/Lorithan/gameboy-emu/issues/112))

The user moved the remap screen to M8's settings menu ([#123](https://github.com/Lorithan/gameboy-emu/issues/123)): A10 makes the bindings configurable in `settings.toml` only. The user took every recommendation, with decisions 5, 8 and 10 as revised in discussion.

1. **Format:** a `[bindings]` table keyed by Game Boy button (`a`, `b`, `start`, `select`, `up`, `down`, `left`, `right`), each a list of control names:
   ```toml
   [bindings]
   a  = ["key:X", "key:K", "pad:east"]
   up = ["key:W", "key:Up", "pad:dpad up", "stick:up"]
   ```
   The prefix names the source (`key:`, `pad:`, `stick:`), so one list mixes keys, pad buttons and stick directions. Any control may be bound to any button.
2. **Names:**
   - **keys:** SDL's scancode names (`Scancode::name` and `from_name`), such as `Return` and `Right Shift`; case-insensitive, as SDL is;
   - **pad buttons and the stick:** a fixed table of our own, by position (`south`, `east`, `west`, `north`, `dpad up`, `left shoulder` and so on; `up`, `down`, `left`, `right` for the stick). SDL's gamepad strings are not used: they follow the Xbox labels, where "b" is East, which this layout binds to the Game Boy's A.
3. **Missing entries:** no table gives the default layout; a button left out keeps its default controls; an empty list leaves that button deliberately unbound.
4. **Errors** (an unknown name, a control under two buttons, a reserved key, a value of the wrong type) give **the default layout for every button and a notice** naming the first problem. The rest of the file is kept. The table is read as a raw value and converted afterwards, as `volume` is.
5. **Writing (revised):** the bindings are always written as the current layout, the defaults included, so the file shows the layout to edit. An invalid table is kept as it was read and written back unchanged until the user fixes it, so a typo is never silently replaced.
6. **Reserved keys** never reach the game and cannot be bound: Escape (back to the picker), F11, Keypad + and Keypad − (hotkeys with any modifier). Binding one is an error under decision 4.
7. **Hotkeys are not rebindable in A10.** They stay fixed and documented; rebinding them, if wanted, belongs to M8's settings menu.
8. **Bare keys only (revised, the user):** a game button is bound to a key on its own, never to a combination; modifiers are used only by hotkeys. A modifier key on its own may be a button (Left Ctrl → B). Key presses reach the game whatever modifiers are held, unless the combination is a hotkey (A9 decision 1, unchanged).
9. **Applied at startup only:** edit the file and relaunch; no live reload.
10. **Structure (revised, the user's question):**
    - **`Bindings` is the single source:** each Game Boy button to an ordered list of `Control`s, with the conflict and reserved-key checks. `Bindings::default()` is A11's layout and replaces `default_controls()`.
    - **Serde on `Bindings`, not on `Input`:** `Input` holds runtime state. The core's `Button` stays free of serde: a raw map of names converted with `TryFrom` is one way.
    - `Control` gets its names both ways (`Display` and `FromStr`).
    - `Settings` holds the `Bindings`, and the stashed invalid table of decision 5. `Input::new` builds its lookup from a `Bindings`, an index derived once rather than a second copy.
11. **Testing:** pure tests of the names, the defaults, the fallbacks, each error, and the file round trip (an invalid table preserved through a save, the defaults written when there was no table). A manual checklist: edit, relaunch and play; a typo shows a notice and the defaults; a volume change leaves the bindings alone.

## A10 test contract (agreed 2026-12-10, [#112](https://github.com/Lorithan/gameboy-emu/issues/112))

**Names the tests use** (placement is the user's to change; the tests follow it):
- **`input::Control`** implements `Display` and `FromStr` (its error implements `Debug`):
  - `key:` and SDL's scancode name (`key:Return`, `key:Right Shift`);
  - `pad:` and a position name: `south`, `east`, `west`, `north`, `back`, `guide`, `start`, `left stick`, `right stick`, `left shoulder`, `right shoulder`, `dpad up`, `dpad down`, `dpad left`, `dpad right`, `misc1` to `misc6`, `right paddle1`, `left paddle1`, `right paddle2`, `left paddle2`, `touchpad`;
  - `stick:` and `up`, `down`, `left`, `right`;
  - written in exactly these spellings; read case-insensitively. A missing prefix, an empty name or an unknown name is an error.
- **A new `bindings` module** with `Bindings` (`Debug`, `Clone`, `PartialEq`, `Default`):
  - `Bindings::new(impl IntoIterator<Item = (Button, Vec<Control>)>) -> Result<Bindings, E>`, where `E` implements `Display` and `Debug`. It refuses a control bound twice (under two buttons or twice under one), a button given twice, and a reserved key (Escape, F11, Keypad +, Keypad −), and its message names the control as written by `Display`. A button not given is unbound.
  - `controls(&self, Button) -> &[Control]`, in the order given.
  - `Bindings::default()` is A11's layout; `default_controls()` is gone. `DEFAULT_BINDINGS` and `DEFAULT_PAD_BINDINGS` stay.
- **`Input::new(&Bindings)`** replaces `Input::new(pairs)`; the double-binding panic moves into `Bindings::new` as an error.
- **`Settings`** gains `pub bindings: Bindings`. `Settings::parse` and `to_text` keep their signatures.
  - The file's button names are `a`, `b`, `start`, `select`, `up`, `down`, `left`, `right`, exactly; any other key in `[bindings]` is an error.
  - **A button left out keeps its defaults, less any control the table binds elsewhere.** This refines decision 3: without it, `a = ["key:Z"]` would clash with B's default Z, and moving one key would mean writing out two buttons.
  - Any problem gives the default layout and **one** notice containing "bindings" and, for a bad name, a conflict or a reserved key, that name as written. With a bad volume as well, the one notice names both.
  - `to_text` always writes a `[bindings]` table with all eight buttons, an unbound one as `[]`; after a bad table, the table as it was read.
- **Wiring:** `mod bindings;` in `lib.rs`, `#[cfg(test)] mod tests;` in `bindings.rs`, and `Application` building `Input` from `settings.bindings`.

**Tests** (29 new; 2 replaced):
- `bindings/tests.rs` (15):
  - names: `key_names_are_sdls_scancode_names`, `every_pad_button_has_a_position_name_both_ways`, `every_stick_direction_has_a_name_both_ways`, `every_key_sdl_names_reads_back_as_a_key_of_that_name`, `names_are_read_case_insensitively`, `unknown_names_are_errors` (including SDL's Xbox-style `pad:a` and `pad:b`);
  - the defaults: `the_default_layout_is_a11s_keyboard_pad_and_stick`, `the_default_layout_binds_no_reserved_key`;
  - `Bindings::new`: `new_keeps_each_buttons_controls_in_the_order_given`, `a_button_left_out_or_given_no_controls_is_unbound`, `a_control_under_two_buttons_is_refused_by_name`, `a_control_twice_under_one_button_is_refused_by_name`, `a_button_given_twice_is_refused`, `the_reserved_keys_are_refused_by_name`, `modifier_keys_on_their_own_may_be_buttons`.
- `input/tests.rs` (1 new): `input_follows_the_bindings`. The input tests build their layouts through `Bindings::new`; `a_key_bound_twice_is_rejected` is replaced by the refusal tests above.
- `input/tests/gamepad.rs`: `the_default_controls_join_the_keyboard_pad_and_stick` is replaced by the default-layout test above; the other two layout tests use `Bindings::default()`.
- `settings/tests.rs` (13): `no_bindings_table_gives_the_default_layout_silently`, `a_full_table_is_read_in_its_order`, `a_button_left_out_keeps_its_defaults`, `a_button_left_out_gives_up_defaults_bound_elsewhere`, `an_empty_list_leaves_a_button_unbound`, `names_in_the_file_are_read_case_insensitively`, `every_bad_table_gives_the_default_layout_and_a_notice_naming_it_and_keeps_the_rest` (12 bad tables), `bindings_that_are_not_a_table_give_the_default_layout_and_a_notice`, `a_bad_table_is_written_back_as_it_was_read`, `the_layout_is_written_even_when_the_file_had_none`, `bindings_round_trip_through_text`, `a_bad_volume_and_bad_bindings_give_one_notice_naming_both`, `a_file_with_bad_bindings_loads_with_a_notice_and_is_left_untouched`.

**Manual checklist (the user runs; the assistant announces each run):**
1. With no `[bindings]` table, the game plays as before on the keyboard and the pad.
2. Changing the volume once writes the default `[bindings]` table into `settings.toml`.
3. Edited bindings (a key moved to another button, a pad button, an unbound button) apply after a relaunch.
4. A typo (`key:Nope`) shows the notice in the picker, the default layout works, and after a volume change the typo is still in the file.
5. Binding Escape shows the notice; Escape still returns to the picker.
6. Left Ctrl bound to B presses B, and Ctrl+M still mutes.

**Against the current frontend:** the tests do not compile, because `bindings`, `Bindings`, `Input::new(&Bindings)`, `Settings::bindings` and the `Control` names do not exist yet.

**Validation** (a throwaway reference in a scratch worktree on `09a8e10`, with its own build folder, 2026-12-09):
- **The reference passes everything:** **1,074 passed with 103 ignored** in debug and release (1,047 − 2 + 29). fmt and strict Clippy are clean.
- **Found while validating:**
  - **SDL names some scancodes alike** (Return2 is also "Return"), so a name reads back as the key SDL gives for it, not always the key it came from; the round-trip test checks the name.
  - SDL names the semicolon key ";", not "Semicolon".
- **23 of 23 deliberate breaks fail at least one test:**
  - **Names:** East named "b"; keys named by `Debug`; a case-sensitive prefix; case-sensitive pad names; the stick's up named "north".
  - **`Bindings`:** no reserved check; F11 not reserved; a control bound twice allowed; a button given twice allowed; controls reordered; the defaults without the stick.
  - **The file:** a left-out button keeping defaults bound elsewhere; a left-out button unbound; an empty list meaning the defaults; an unknown button skipped; button names read case-insensitively; a non-string entry skipped; the bad table not written back; the default layout not written; only the last notice kept; bad bindings discarding the rest of the file; a notice without the bad name.
  - **`Input`:** built from the default layout whatever it is given.

## A10 result (2026-12-10, [#112](https://github.com/Lorithan/gameboy-emu/issues/112))

**A10 is complete.** The contract above was agreed as proposed. Decision 10 changed in one detail: `Bindings` has no serde. `settings` reads and writes the `[bindings]` table by hand through name tables, because a refused table must be kept as it was read and every button written in a fixed order.

- **The implementation** (the user wrote the first version; after review the user asked for the remaining fixes as code, which the user applied):
  - **`input`:**
    - `Control` implements `FromStr` (case-insensitive, its error naming the text as written) and `Display`, both driven by `PAD_NAMES` (26 position names) and `STICK_NAMES`;
    - `DEFAULT_STICK_BINDINGS` joins the key and pad tables, and `default_controls()` is removed;
    - `Input::new(&Bindings)`.
  - **`bindings`:**
    - `Bindings::new` refuses a reserved key, a control bound twice and a button given twice;
    - only non-empty lists are stored, so an unbound button compares the same however it was given;
    - `Default` is built from the three default tables.
  - **`settings`:**
    - `RawSettings.bindings` is an `Option<toml::Value>`;
    - `read_bindings` maps `BUTTON_NAMES`, parses each control, and gives a left-out button its defaults minus controls bound elsewhere, then validates through `Bindings::new`;
    - a refused table becomes the default layout, a notice starting "bindings:", and `invalid_bindings`, which `to_text` writes back unchanged; otherwise `write_bindings` writes all eight buttons;
    - notices are collected, so a bad volume and bad bindings give one notice naming both.
- **Found in review (all fixed):**
  - the notice was returned only when there were none;
  - a control repeated in one list and a button given twice were not refused;
  - pad names came from SDL's Xbox-style labels;
  - button names were capitalised;
  - a left-out button was unbound rather than keeping its defaults;
  - error text showed the name lowercased;
  - a missing table gave a notice;
  - `to_text` wrote the bindings in `HashMap` order, left out unbound buttons and discarded a refused table;
  - an empty list and a left-out button compared unequal, breaking the round trip.
- **Checks:**
  - **1,074 passed with 103 ignored** in debug and release;
  - fmt and strict Clippy (debug and release) clean;
  - all twenty fixture scripts pass.
- **Manual checklist, all 6 items passed** (the user, 2026-12-10).
- **Known and accepted:**
  - `Settings` still derives `Deserialize` with `#[serde(default)]`, though only `RawSettings` is deserialized;
  - SDL shares some scancode names (Return2 reads back as Return);
  - bindings apply at startup only; M8's settings menu ([#123](https://github.com/Lorithan/gameboy-emu/issues/123)) adds remapping in the window.

## A12 result (2026-12-10, [#114](https://github.com/Lorithan/gameboy-emu/issues/114))

**A12 is complete by review.** The user reviewed the draft and agreed it with two changes: the build section gives the build command rather than `cargo run`, and the MIT `LICENSE` is added now rather than at A14.

- **Decisions (the user, 2026-12-10, as recommended):**
  - a player-facing `README.md` at the repository root; `docs/README.md` stays the developer index, linked from it;
  - the link to `docs/COMPATIBILITY.md` stays, and A13 creates the file; every link is checked when the README is followed on a clean machine at A14;
  - the executable is described as `gameboy-sdl.exe`, the package's name; a rename (a `[[bin]]` name, the user's to make) would update the README;
  - game names are kept as examples (Tetris for a save's name, Pokémon Gold and Silver for the clock).
- **`LICENSE`:** GitHub's MIT text (`gh api licenses/mit`), "Copyright (c) 2026 Hunter Marshall", the name from the repository's git author. `license = "MIT"` in both crates' `Cargo.toml` is still the user's to add (decision 10).
- **Checked against the code:**
  - the default keys and pad layout (the `[bindings]` example is the table the build wrote in A10's manual check 2, put in Game Boy order);
  - the hotkeys and the reserved keys;
  - the picker's "Open ROM" button, Enter and O, drag and drop, and the command-line path;
  - the `.sav` next to the ROM, written 2 s after the game's last write and at most 10 s after the first; flushed on Esc, on opening another game and on quit;
  - a save that can't be read leaves the game without one and is kept;
  - the accepted cartridge types and that colour-only games are refused.
- **Not checked:**
  - the Linux and macOS settings folders are SDL's documented paths, and the README says only Windows is tested;
  - saves are not tried with files from BGB or VBA-M, so the README says only that the footer is the format they write.
- **Known and accepted:**
  - the bindings table is written in alphabetical order, not the README's; `toml`'s `preserve_order` feature would keep the written order;
  - Ctrl+M does nothing on the picker.

## A13 decisions (agreed 2026-12-10, [#115](https://github.com/Lorithan/gameboy-emu/issues/115))

**The user agreed all eight as proposed.** Each suite's licence was checked on GitHub on 2026-12-10. Every ROM comes from the already pinned c-sp v7.0 collection (`game-boy-test-roms-v7.0.zip`) or the pinned Mooneye archive (`mts-20260714-0944-31510e1`).

1. **The suites surveyed** (the DMG-applicable ROMs not already run by a gate script):

   | Suite | Licence | ROMs |
   | --- | --- | --- |
   | Mooneye acceptance | MIT | 20: 14 instruction-timing ROMs, `instr/daa`, `bits/mem_oam`, `bits/unused_hwio-GS`, `boot_div-dmgABCmgb`, `boot_hwio-dmgABCmgb`, `boot_regs-dmgABC` |
   | Gambatte | GPL-2.0 | the `dmg08` ROMs outside `sound/` (about 1,600) |
   | GBMicrotest | MIT | all 513 |
   | Mooneye, wilbertpol fork | GPL-3.0 | the applicable ROMs not in Gekkio's suite (about 40, mostly PPU) |
   | Mealybug Tearoom | MIT | the 24 PPU ROMs with DMG reference images |
   | AGE | MIT | the applicable ROMs (about 13) |
   | Bully, scribbltests, strikethrough | MIT | 10 |
   | little-things-gb | zlib (per folder) | `firstwhite`, `tellinglys` |

   **Excluded:** Blargg (decision 8); MBC3 Tester and TurtleTests (no licence, the same rule); cgb-acid2 and cgb-acid-hell (Colour only).
2. **Which ROMs apply.** The emulator is a DMG (revisions A-C) with the boot ROM skipped. A ROM runs if it is untagged or tagged for a group that includes that model (`G`, `GS`, `dmgABC`, `dmgABCmgb`, `dmgC`, `dmg08`, a `dmg_blob` reference). Others (DMG0, MGB, SGB, CGB, AGB) are counted as not applicable and not run.
3. **Reading results:**
   - Mooneye's register signature (`LD B,B` with B, C, D, E, H, L = 3, 5, 8, 13, 21, 34): Mooneye, wilbertpol, AGE, Bully;
   - Gambatte's on-screen digits, as the A2 runner reads them;
   - GBMicrotest's result byte at FF82 (01 pass, FF fail);
   - the screen against the suite's DMG reference PNG: Mealybug, scribbltests, strikethrough, little-things-gb.

   Each ROM has a cycle cap; no result by the cap is a timeout, counted as a failure.
4. **The harness is committed but does not gate:** one ignored test file and `tests/scripts/run-survey.ps1`, which writes a results file. A ROM failing does not fail the script; only a harness error does (a hash mismatch, a missing file). It is outside the twenty gate scripts and can be rerun for later releases.
5. **Validation before any result is recorded:** the harness reads every already pinned ROM it can as the gates do, and in a scratch copy each reader's deliberate break flips its results.
6. **Where results go:** `docs/COMPATIBILITY.md` (shipped in the zip) with a pass/total table per suite, the pinned gates and software, the user's commercial checks (titles only) and the known limits from every review; the per-ROM results in `docs/testing/SURVEY.md`.
7. **Failures become issues grouped by area**, not one per ROM, in a new post-release milestone, M9 Accuracy. Nothing is fixed in M7.
8. **The user's commercial checks** are listed by title only: Pokémon Red/Blue, Yellow and Gold so far; the user adds any others before the report is written.

## A13 harness (2026-12-10, [#115](https://github.com/Lorithan/gameboy-emu/issues/115))

The survey is test code, so its contract is the harness and its validation; no production code changes.

- **Files:**
  - `tests/survey.rs`: one ignored test, `survey`, which runs every applicable ROM on all cores and writes `target/survey/results.csv` (suite, ROM, check, gated, result, detail). It fails only on a harness error: a missing ROM, or a gated ROM that does not pass.
  - `tests/support/screen_roms.rs`: the `LD B,B` breakpoint and Gambatte's digit reader, moved out of `tests/apu_roms.rs` unchanged; both gate scripts that use them still pass.
  - `tests/scripts/run-survey.ps1`: verifies both archives' SHA-256, extracts them afresh under `target/test-roms/survey`, converts every 160x144 reference PNG that uses only the four DMG greys to a shade file, and runs the test. Not one of the gate scripts.
  - `tests/fixtures/survey.json`: the archives, each suite's source and licence, the exclusions and the reference rule.
- **Readers, with three corrections to decision 3 from the suites' own how-to files:**
  - Gekkio's Mooneye: the gates' runner (the FF01 packet and the registers);
  - the wilbertpol fork ends on the undefined opcode ED, not `LD B,B`: the registers are read when the CPU faults on ED;
  - AGE: the registers at the first `LD B,B`, or the screen there for the three ROMs with a `-dmgC.png` reference;
  - Gambatte: the digits after 16 frames as in A2, or the screen against `<rom>_dmg08.png`;
  - GBMicrotest: the last value written to FF82. A ROM that never writes it and has no direct store to FF82 (29 benches and manual ROMs) is recorded as not read;
  - Mealybug: the screen at the first `LD B,B` against `_dmg_blob.png`;
  - Bully is screenshot-based, not a register test; it, strikethrough and firstwhite are read after 30 frames, scribbltests after 10 (statcount-auto 270), each against its DMG reference;
  - tellinglys needs every button pressed: each is held 6 frames and released 6, then the screen is read after 300 frames.
- **Gated ROMs, run to validate the readers:** Gekkio's 71 pinned Mooneye ROMs, the 50 Gambatte sound screen ROMs, SameSuite's two DMG ROMs and dmg-acid2 (124). hblank_ly_scx_timing-GS and intr_2_mode0_timing_sprites are pinned only as calibration probes that accept a reported failure (docs/tasks/PPU_CALIBRATION.md), so they are survey results, not gated.
- **Limits:** a 10,000,000 M-cycle cap (Mooneye's MBC2 bits_ramg needs about 6.24 million) and 60 s of wall time per ROM. A full run takes under 30 s in release.
- **Validation (2026-12-10):**
  - all 124 gated ROMs pass;
  - 7 of 8 deliberate breaks change results, in a scratch worktree with its own build folder:
    - the LCD's two greys swapped: 4 screenshot passes fail, dmg-acid2 among them (a gated failure);
    - the timer counting twice as fast: 89 microtest, 43 Gambatte and 20 Mooneye results change, 36 of them gated;
    - the breakpoint taken on any read of 40: 4 register and 2 screenshot results fail, 3 gated;
    - the wilbertpol reader waiting for DD instead of ED: all 9 of its passes fail;
    - the screenshot suites read after 1 frame: 4 passes fail;
    - Gambatte read after 2 frames: 504 passes fail, 38 gated;
    - **the survivor:** reading the first FF82 write instead of the last changes nothing, so no ROM writes FF82 twice with different values; equivalent.
- **Excluded from the survey:** `manual-only` and `madness` ROMs, `utils`, and Mealybug's `mbc3_rtc` (gated by its own script).
- **The emulator refuses 326 Gambatte ROMs** whose header marks them Colour-only (CGB flag C0) but which also record a DMG result: a DMG ignores that byte, and Gambatte's runner forces DMG mode. They are recorded as refused.

## A13 result (2026-12-10, [#115](https://github.com/Lorithan/gameboy-emu/issues/115))

**A13 is complete.** The survey ran on 2026-12-10 (harness `a7aa8ad`, the emulator unchanged since `c27ea03`, release build) and every result is recorded as measured.

- **[docs/COMPATIBILITY.md](../COMPATIBILITY.md)**, shipped in the zip:
  - the user's commercial checks (decision 8): Pokémon Red/Blue, Yellow and Gold run and save, and Gold's clock keeps time;
  - the six pinned homebrew games;
  - the gates;
  - the survey summary;
  - the failures by area;
  - the known limits from the M3-M6 reviews and A1-A12.
- **[docs/testing/SURVEY.md](../testing/SURVEY.md)**: all 2,366 survey ROMs, generated from `target/survey/results.csv`, each failure with its area's issue.
- **The survey:**
  - 1,094 pass, 909 fail, 327 refused and 36 not read;
  - all 124 gated ROMs pass.
- **Failures as issues** (decision 7), grouped by area in the new milestone [M9 - Accuracy](https://github.com/Lorithan/gameboy-emu/milestone/10). Each lists its ROMs with the reading.

  | Area | Failures | Issue |
  | --- | ---: | --- |
  | mode-3 length and mid-line changes | 307 | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
  | STAT, LYC and LCD interrupt timing | 248 | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
  | state at power-on and LCD enable | 27 | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
  | OAM DMA | 257 | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
  | HALT, interrupt and timer edge cases | 37 | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
  | VRAM and OAM access | 17 | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
  | undefined opcodes | 10 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
  | serial | 4 | [#132](https://github.com/Lorithan/gameboy-emu/issues/132) |

  The other two failures get no issue: Mooneye's MBC1 multicart ROM (out of scope, M5 decision 1), and BullyGB, which its notes say a DMG-CPU C also fails. Grouping is by suite folder and name, so some issues may share a cause (#125 and #126 most likely).
- **Nothing was fixed in M7.**
- **The issues went out early.** They were created by a script meant as a dry run, before this report was written: its flag was read after the arguments were reset. Creating them was the next agreed step and their content was then checked, so nothing unintended was published.
- **Also found:**
  - Mooneye's `instr/daa`, the ROM [#52](https://github.com/Lorithan/gameboy-emu/issues/52) asks for, passes; noted on the issue, which stays open because it asks for a pinned gate;
  - 326 Gambatte ROMs record a DMG result but carry the Colour-only flag, which the emulator refuses (recorded, not an issue).

## A14 decisions (agreed 2026-12-10, [#116](https://github.com/Lorithan/gameboy-emu/issues/116))

**The user agreed all eleven as proposed.** They refine decision 10's packaging.

1. **The C runtime is linked statically.** The release imported `VCRUNTIME140.dll` and the `api-ms-win-crt` sets, which a clean Windows install need not have.
   - `+crt-static` alone fails to link: sdl3-sys builds SDL through CMake, whose policy CMP0091 picks the runtime from `CMAKE_MSVC_RUNTIME_LIBRARY` (the DLL runtime by default) rather than from the `/MT` flag the `cmake` crate passes.
   - **The fix:** `.cargo/config.toml` sets `+crt-static` for `x86_64-pc-windows-msvc` and `CMAKE_TOOLCHAIN_FILE_x86_64_pc_windows_msvc` to a toolchain file, `cmake/static-crt.cmake`, that sets `CMAKE_MSVC_RUNTIME_LIBRARY` to `MultiThreaded` in every profile (Rust's static runtime is the release one in debug builds too).
   - **The cmake crate does not notice the variable changing,** so an existing SDL build has to be removed once (`cargo clean -p sdl3-sys`, both profiles).
   - **Checked in a scratch worktree (2026-12-10):** debug and release link with no warnings (`LNK4098` is gone too); the release imports only Windows system DLLs; 1,074 tests pass with 104 ignored.
   - The build configuration is the user's to add.
2. **The executable is `gameboy-emu.exe`:** a `[[bin]]` named `gameboy-emu` in the frontend's `Cargo.toml` (the user's); the README follows.
3. **The zip:**
   - `gameboy-emu-0.1.0-windows-x64.zip`, with one folder holding the executable, `README.md`, `LICENSE`, `CHANGELOG.md`, `THIRD-PARTY-NOTICES.md` and `docs/COMPATIBILITY.md`;
   - links from those files to documents not in the zip point to GitHub at the tag.
4. **`THIRD-PARTY-NOTICES.md`, with full licence texts:**
   - the Rust crates linked into the executable, from `cargo metadata`, and Rust's standard library;
   - SDL 3.4.20 (zlib) and every component SDL bundles into the Windows build with its own notice, from an audit of SDL's source that is recorded with the result.
5. **`CHANGELOG.md`** in Keep a Changelog style, one 0.1.0 entry.
6. **`scripts/package-release.ps1`** (assistant-owned tooling): builds `--release --locked` in a clean worktree at the tag, checks the executable imports no C runtime DLL, assembles the zip and prints its SHA-256.
7. **The order:**
   1. the full regression (fmt, strict Clippy, tests in debug and release, the twenty gate scripts and the survey);
   2. commit, and tag `v0.1.0` locally;
   3. package from the tag;
   4. the clean-machine check;
   5. push the tag and publish.

   A failed check moves the local tag; nothing public is undone.
8. **The clean-machine check is done by the user on other PCs** (friends and family) with no Rust or Visual Studio: unzip to a fresh folder and follow the README (open a game, keyboard and gamepad, save and relaunch, settings).
9. **The GitHub Release is created as a draft:**
   - its notes: the changelog entry, the zip's SHA-256, the unsigned build (SmartScreen may warn), and that other platforms build from source, untested;
   - it is published only on the user's go-ahead.
10. **No code signing;** the README says how to get past SmartScreen.
11. **The M7 completion review,** `docs/M7_COMPLETION_REVIEW.md`, in M6's form, then M7 is closed.

## A14 third-party audit (2026-12-10, [#116](https://github.com/Lorithan/gameboy-emu/issues/116))

How [THIRD-PARTY-NOTICES.md](../../THIRD-PARTY-NOTICES.md) was made (decision 4), for the Windows x64 release.

- **Rust crates:** the normal (non-build) dependencies of `gameboy-sdl` from `cargo tree -e normal` against `Cargo.lock`:
  - sdl3 (MIT), sdl3-sys (zlib), winnow (MIT);
  - bitflags, libc, serde, serde_core, serde_spanned, toml, toml_datetime, toml_parser and toml_writer (MIT or Apache-2.0, used under MIT).
  - Not linked, so not given notices: the proc-macro crates serde_derive, proc-macro2, quote, syn and unicode-ident.
- **Rust's standard library:** std, core, alloc, hashbrown, rustc-demangle, cfg-if and windows-link (MIT or Apache-2.0), and compiler-builtins (MIT and Apache-2.0 with the LLVM exception).
- **SDL 3.4.20:**
  - **What was read:** the sources in the `SDL3-static` and `SDL_uclibc` projects that sdl3-sys's CMake build generated: 288 C files. `SDL3_test` is built but not linked; sdl3-sys has no test-library feature enabled.
  - **The search:** every file under `src` and `include` whose first 40 lines name a copyright holder other than Sam Lantinga, kept if it is compiled or included for Windows.
  - **Kept:**
    - zlib, each with its own copyright: Valve's controller files, the lg4ff, SInput, Steam Deck and Zuiki drivers, the HIDAPI haptics, `SDL_rotate.c` (SDL_gfx), `SDL_qsort.c` (Gareth McCaughan) and `SDL_vulkan.h` (Mark Callow);
    - libm, Sun's 1993 notice; `s_isinf.c` and `s_isinff.c` are public domain;
    - HIDAPI, including the Windows backend `windows/hid.c` that `SDL_hidapi_windows.h` includes: a choice of GPL v3, BSD or original; BSD is used;
    - yuv2rgb, BSD-3-Clause;
    - stb_image v2.30 through `SDL_stb.c`, MIT or public domain; MIT is used;
    - the graphics headers: Khronos OpenGL and GLES (MIT), `khrplatform.h` (MIT-style), Khronos EGL and Vulkan (Apache-2.0), the Mesa part of `SDL_opengl.h` (MIT) and Microsoft's `d3d12.h` (MIT), which `SDL_d3d12.h` includes from SDL's own copy.
  - **Left out:** `imKStoUCS.c` is in the build, but its whole body is behind `SDL_VIDEO_DRIVER_X11 || SDL_VIDEO_DRIVER_WAYLAND`. HIDAPI's libusb backend and `SDL_test_md5.c` (RSA) are not compiled. Platform folders for other systems are not built.

## A14 result (2026-12-10, [#116](https://github.com/Lorithan/gameboy-emu/issues/116))

**A14 is complete, and 0.1.0 is released:** [gameboy-emu 0.1.0](https://github.com/Lorithan/gameboy-emu/releases/tag/v0.1.0), published on the user's go-ahead.

- **The user's build changes** (`34778b5`, decisions 1 and 2): `.cargo/config.toml` with `+crt-static` and the CMake toolchain variable, `cmake/static-crt.cmake`, and the `gameboy-emu` binary. The config first went in the root `Cargo.toml`, where Cargo ignores `[target]` and `[env]`; it was moved.
- **The documents** (`837a96a`): [THIRD-PARTY-NOTICES.md](../../THIRD-PARTY-NOTICES.md) from the [audit](#a14-third-party-audit-2026-12-10-116), [CHANGELOG.md](../../CHANGELOG.md), the README's licence section, and GitHub links at the tag for documents outside the zip.
- **The packaging script,** [scripts/package-release.ps1](../../scripts/package-release.ps1): built the tag in a fresh worktree (a full build, SDL included) and found only Windows system DLLs imported. The zip is `gameboy-emu-0.1.0-windows-x64.zip`, 1,667,591 bytes, SHA-256 `E0301A0CCB70CB4BC6CE35041161EC7FFB81C91DE1F0EC88D4786B93C8F1BDF4`; GitHub's digest of the uploaded asset matches.
- **The regression at `837a96a`:** fmt and strict Clippy clean in debug and release; 1,074 passed, 0 failed, 104 ignored in debug and release; all twenty fixture scripts pass; the survey gives exactly A13's results.
- **The clean-machine check** (decision 8): passed on the user's friends' and family's PCs.
- **The release** (decision 9): tag `v0.1.0` pushed and verified, the draft created with the changelog, the SHA-256, the SmartScreen note and the untested-platforms note, and published on 2026-12-10.

The [M7 completion review](../M7_COMPLETION_REVIEW.md) closes M7.
