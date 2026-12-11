# M7 completion review

**Accepted 2026-12-10** by the user, who approved publishing the release. M7's declared gate is "repeatable audio checks, listening review, regression and honest compatibility report" ([plan](PROJECT_PLAN.md), [contract](tasks/AUDIO.md)). A1-A13 and A2b, A3a-A3e ([#103](https://github.com/Lorithan/gameboy-emu/issues/103)-[#115](https://github.com/Lorithan/gameboy-emu/issues/115), [#117](https://github.com/Lorithan/gameboy-emu/issues/117)-[#121](https://github.com/Lorithan/gameboy-emu/issues/121)) are closed. A14 ([#116](https://github.com/Lorithan/gameboy-emu/issues/116)) closes with this review, and M7 is closed.

**The first release is out:** [gameboy-emu 0.1.0](https://github.com/Lorithan/gameboy-emu/releases/tag/v0.1.0), published 2026-12-10 (`2026-12-11T01:54:45Z`). It is a Windows x64 zip, `gameboy-emu-0.1.0-windows-x64.zip`, SHA-256 `E0301A0CCB70CB4BC6CE35041161EC7FFB81C91DE1F0EC88D4786B93C8F1BDF4`, built from tag `v0.1.0` (`837a96a`).

## Gate evidence

The audio and usability slices (A1-A11) were each test-first: the tests were checked against a throwaway reference in a scratch worktree, with deliberate breaks, before the user implemented them.

| Gate | Evidence |
| --- | --- |
| **The APU** (A1-A4) | Registers and power, DIV-APU and length, the CH1 sweep, mixing, the pulse, envelope, wave and noise channels, and DMG wave-RAM access while CH3 plays. **Both SameSuite APU ROMs and all 139 Gambatte DMG sound tests with an exact result pass** (the three marked inexact, `xout`, aren't run). Every slice's breaks were caught, or the survivors explained ([A4 result](tasks/AUDIO.md#a4-result-2026-12-07-106)). |
| **Repeatable audio checks** (A5-A7) | The five layers in [Repeatable audio checks](tasks/AUDIO.md#repeatable-audio-checks-the-gates-first-item): exact-sample unit tests against independent models; the pinned ROMs; the pipeline's rate, filter and silence tests; hash-pinned 60 s renders of three games, each audible and unclipped; and session counters (underruns, queue range, frames per second). |
| **The listening review** (A7) | All five items pass, with the user's Pokémon and three homebrew games. In 11 minutes of play: 59.72 frames per second, **0 underruns** and no core frames dropped ([A7 result](tasks/AUDIO.md#a7-result-2026-12-08-109)). |
| **Usability** (A8-A11) | `settings.toml` (A8); volume, mute, fullscreen and the app hotkeys (A9); keyboard and gamepad bindings in the settings file (A10); gamepads, hot-plugged, by button position (A11). Each with its manual checklist passed by the user. |
| **The README** (A12) | Player-facing, checked against the code, and followed on clean machines at A14. MIT [LICENSE](../LICENSE). |
| **An honest compatibility report** (A13) | [COMPATIBILITY.md](COMPATIBILITY.md), shipped in the zip: the user's Pokémon checks, the pinned homebrew, the gates, and a survey of **2,366 further ROMs** from ten licensed suites. **1,094 pass, 909 fail, 327 refused, 36 not read**, every result listed in [SURVEY.md](testing/SURVEY.md). The failures are eight issues in [M9 - Accuracy](https://github.com/Lorithan/gameboy-emu/milestone/10) ([#125](https://github.com/Lorithan/gameboy-emu/issues/125)-[#132](https://github.com/Lorithan/gameboy-emu/issues/132)). |
| **Packaging and release** (A14) | The C runtime is linked statically (with a CMake toolchain file for SDL's build), and the executable is `gameboy-emu.exe`. [scripts/package-release.ps1](../scripts/package-release.ps1) builds the tag `--release --locked` in a fresh worktree; the executable imports only Windows system DLLs. [THIRD-PARTY-NOTICES.md](../THIRD-PARTY-NOTICES.md) comes from an [audit of what SDL compiles in](tasks/AUDIO.md#a14-third-party-audit-2026-12-10-116). [CHANGELOG.md](../CHANGELOG.md) has the 0.1.0 entry. **The user's clean-machine check passed** on friends' and family's PCs with no Rust or Visual Studio. |

## Regression at the release (2026-12-10, `837a96a`)

- **Tests.** `cargo test --workspace --all-features --no-fail-fast` passes **1,074, zero failed, 104 ignored**, in debug and release. At M6's close it was 805 passed without fixtures.
- **Lint.** `cargo fmt --all --check` and strict Clippy (`--workspace --all-targets --all-features -- -D warnings`) pass in debug and release.
- **Fixture scripts.** **All twenty pass.** M7 added three: SameSuite APU, Gambatte sound and the audio renders.
- **The survey** gives exactly A13's results, and all 124 gated ROMs pass in it.

## Remaining limits and separate work

- **Accuracy:** the survey's 909 failures, grouped in M9 (#125-#132). Mode-3 timing (#125), STAT timing (#126) and OAM DMA (#128) are the largest.
- **Audio:**
  - Out by decision 6: "zombie mode", the CGB PCM registers, VIN, the analog fade when a DAC turns off, and the boot chime's tail.
  - The resampler is a box average, so some aliasing gets through. The listening review found nothing audible.
  - Emulated speed follows the audio device's crystal, so a game's real-time clock can gain a few seconds a day of continuous play.
  - With no audio device at startup, the game plays silently on the timer until restarted.
  - The startup stall can empty the queue once, a small pop at the start of the first game.
- **Usability, moved to [M8 - GUI overhaul](https://github.com/Lorithan/gameboy-emu/milestone/9):** an app-owned notice queue (#122), a settings menu with a remap screen (#123) and a library picker (#124). Controls are changed in `settings.toml` until then.
- **Release:** Windows x64 only, unsigned (SmartScreen warns once). Other systems should build from source but are untested.
- **Carried from M6 and earlier:** the boot ROM is skipped; the scanline renderer; [#78](https://github.com/Lorithan/gameboy-emu/issues/78) (OAM corruption, FEA0-FEFF); [#64](https://github.com/Lorithan/gameboy-emu/issues/64) (STOP); the clock limits; the mapper exclusions; RAM starting as zeros; no save states.
- **Known in the code:** `Settings` still derives `Deserialize`, which is unused (A10 result).

## Next

M7 is closed and 0.1.0 is released. The post-release milestones are **M9 - Accuracy** and **M8 - GUI overhaul**. Their order, and Game Boy Color after them, are the user's to choose.
