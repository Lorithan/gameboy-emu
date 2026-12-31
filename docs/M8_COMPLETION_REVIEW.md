# M8 completion review

**Accepted 2026-12-31** by the user, with version 0.2.0. **M8 is closed.** M8's scope is "logging, egui foundation, app-owned notices, settings menu, library, remap screen, green game palette" ([plan](PROJECT_PLAN.md), [record](tasks/GUI.md)). All twelve issues in [M8 - GUI overhaul](https://github.com/Lorithan/gameboy-emu/milestone/9) are closed. The milestone closed when 0.2.0 was published.

**0.2.0 is out:** [gameboy-emu 0.2.0](https://github.com/Lorithan/gameboy-emu/releases/tag/v0.2.0), published 2026-12-31 (`2026-12-31T17:26:55Z`). It is a Windows x64 zip, `gameboy-emu-0.2.0-windows-x64.zip`, SHA-256 `8874B10E01D63FB08ECCB4C1484AA1E28F783579F0B9513E1CBB2D28E6642FBD`, built from tag `v0.2.0` (`9b952f7`). The user's clean-machine check passed, and the published asset was downloaded again and its hash matched. The user asked on 2026-12-31 for a release with M8's completion, since M8 changes how the emulator is used: see [The release](#the-release).

## How M8 was run

The decisions were agreed on 2026-12-12 and decisions 9 and 10 on 2026-12-13. Each slice then went through the same steps:
1. its own decisions;
2. a test contract;
3. the tests, checked against a throwaway implementation in a scratch worktree with deliberate breaks;
4. the user's implementation, review rounds and a manual checklist.

The user wrote the production code. At the user's request, the assistant gave code for parts of most slices; each slice's result says which.

## Gate evidence

| Slice | What it delivered | Evidence |
| --- | --- | --- |
| **G4** logging ([#135](https://github.com/Lorithan/gameboy-emu/issues/135)) | `gameboy-emu.log` beside `settings.toml`, with the previous run kept as `.old.log`; the panic hook and its message box; levels by build | 1,090 tests; 9-item checklist ([G4 result](tasks/GUI.md#g4-result-2026-12-13-135)). It also found a debug-build stack overflow from before G4, fixed in `dde89e0`. |
| **G0** egui foundation ([#133](https://github.com/Lorithan/gameboy-emu/issues/133)) | egui 0.38 drawn through SDL's `Canvas`; input routing; pause reasons; the menu; the light and dark themes | 1,128 tests; 14-item checklist with the user's pad and 150% display-scale items ([G0 result](tasks/GUI.md#g0-result-2026-12-16-133)). The executable still imports no C runtime or SDL DLL. |
| **G1** notices ([#122](https://github.com/Lorithan/gameboy-emu/issues/122)) | An app-owned queue: three at a time, replacement by source, Errors waiting for a place, Errors in red | 1,147 tests; 9-item checklist ([G1 result](tasks/GUI.md#g1-result-2026-12-16-122)) |
| **G2a** settings menu ([#123](https://github.com/Lorithan/gameboy-emu/issues/123)) | Volume by 1 with a number box, mute, fullscreen, theme; key repeat for the pad and keys | 1,189 tests; 11-item checklist ([G2a result](tasks/GUI.md#g2a-result-2026-12-18-123)) |
| **G5** green palette ([#136](https://github.com/Lorithan/gameboy-emu/issues/136)) | Grey or the DMG's greens for the game, bars included; notices kept apart from a green game | 1,211 tests; 8-item checklist with sampled pixels ([G5 result](tasks/GUI.md#g5-result-2026-12-18-136)) |
| **G6** window scale ([#137](https://github.com/Lorithan/gameboy-emu/issues/137)) | 2× to the largest scale that fits, as a stepper; the GUI scales with the image | 1,237 tests; 9-item checklist at 100% and 150% display scale ([G6 result](tasks/GUI.md#g6-result-2026-12-19-137)) |
| **G3** library ([#124](https://github.com/Lorithan/gameboy-emu/issues/124)) | A chosen folder scanned for `.gb` and `.gbc`, games as two-line cards, greyed games with the reason, Rescan, Open ROM… | 1,284 tests; 9-item checklist run twice ([G3 result](tasks/GUI.md#g3-result-2026-12-28-124)) |
| **G3b** background scan ([#138](https://github.com/Lorithan/gameboy-emu/issues/138)) | The scan on its own thread, with "Scanning…" and a spinner; a rescan keeps the list usable | 1,298 tests; 7-item checklist with 23 s and 45 s scans; the spinner fixed after the user found it invisible ([G3b result](tasks/GUI.md#g3b-result-2026-12-28-138)) |
| **G2b** remap screen ([#134](https://github.com/Lorithan/gameboy-emu/issues/134)) | The Controls page: add by capture, move with a notice, remove, reset; a key committed on release; rows as bands | 1,372 tests; 11-item checklist; four findings, three fixed and one not reproduced ([G2b result](tasks/GUI.md#g2b-result-2026-12-31-134)) |
| **#140** control icons ([#140](https://github.com/Lorithan/gameboy-emu/issues/140)) | An icon for every Game Boy button and pad control, painted in the text's colour | 1,387 tests; every icon checked cropped at 2× and 4× in both themes ([#140 result](tasks/GUI.md#140-result-2026-12-31-140)) |
| **#141** right stick and triggers ([#141](https://github.com/Lorithan/gameboy-emu/issues/141)) | Both sticks and both triggers bindable, captured and used in games; `left_stick:`, `right_stick:`, `trigger:`; old `stick:` names still read | 1,409 tests; checklist with the user's pad items ([#141 result](tasks/GUI.md#141-result-2026-12-31-141)) |
| **#139** idle CPU ([#139](https://github.com/Lorithan/gameboy-emu/issues/139)) | The loop sleeps until something is due or an SDL event arrives; the library lays out only the cards in view | 1,428 tests; idle CPU under 1% of one core, down from 5-20%, and 3,000 games the same as 3 ([#139 result](tasks/GUI.md#139-result-2026-12-31)) |

## Regression at the review (2026-12-31)

- **Tests.** At `211b71c`, the last code change, `cargo test --workspace` passes **1,428, zero failed, 104 ignored**, in debug and release. At M7's close it was 1,074. Everything committed since then is documentation.
- **Lint.** `cargo fmt --all --check` and strict Clippy (`--workspace --all-targets -- -D warnings`) pass.
- **Fixture scripts.** All twenty pass.
- **The core is unchanged since 0.1.0.** `git diff v0.1.0 -- src` is empty, so [COMPATIBILITY.md](COMPATIBILITY.md) and A13's survey still hold. Every gate ROM runs in the fixture scripts above.
- **Play.** 59.8 frames per second before and after #139, at scales 2 and 7.
- **Dependencies.** Since 0.1.0, G4 added `log`, `fern` and `humantime` (`21e13da`), and G0 added egui with its crates and fonts (`d7cea84`). [THIRD-PARTY-NOTICES.md](../THIRD-PARTY-NOTICES.md) lists them all, updated in `d7cea84`, and `Cargo.lock` hasn't changed since.

**At 0.2.0** (the version bump, 2026-12-31): the same again, with `--all-features --no-fail-fast`. 1,428 passed, zero failed, 104 ignored in debug and release; fmt and strict Clippy pass; all twenty fixture scripts pass. The notices were checked against `cargo tree` for the Windows target: every crate in the executable is listed at its exact version, and the build-time-only crates are named as such.

## Remaining limits and separate work

- **Withdrawn:** G0's note that gamepads reach the emulator while its window isn't in front. The user checked on 2026-12-31, and the pad does nothing while another window is in front, as SDL's default (`SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS` = 0) says. At G0 the check script had most likely brought the emulator to the front.
- **Play's CPU**, 15-23% of one core, is [#142](https://github.com/Lorithan/gameboy-emu/issues/142) in M9.
- **Hotkeys are fixed** (decision 7).
- **Accepted looks and behaviour:**
  - At 2×, the icons' finer detail fades; the trigger icon reads a little like "0".
  - The volume can't be heard while it changes in the menu, because the menu pauses the game.
  - Replacement by source can hide a notice; it's still logged.
  - SDL centres the drawable area, so the window sits a few pixels above centre.
- **Known in the code:**
  - `notice_style` builds the same `Stroke` in both arms of its `match`.
  - A comment in `Session::update` still names the removed `show_notice`.
  - `Settings` still derives `Deserialize`, unused, as noted at M7.
- **Carried from M7 and earlier:** see the [M7 review](M7_COMPLETION_REVIEW.md#remaining-limits-and-separate-work). This covers the accuracy issues in M9 (#125-#132), the audio limits, Windows x64 only and unsigned, the skipped boot ROM, #78, #64 and no save states.

## The release

**Proposed: 0.2.0.** Under Semantic Versioning before 1.0, new features with a changed settings format take a minor version. The settings change is that sticks are now written `left_stick:`, though the old names still load.

**Ready in this commit:**
- the [README](../README.md) updated for the library, the menu, the Settings and Controls pages and the new settings keys;
- the [CHANGELOG](../CHANGELOG.md) entry, as "Unreleased" until the tag.

**Steps, all done 2026-12-31:**
1. **The user** accepts this review and the version, and bumps `version` to `0.2.0` in `Cargo.toml` and `frontends/sdl/Cargo.toml`, with `Cargo.lock` to match. That is build configuration, so it's the user's to do, or the assistant's on request.
2. **The assistant** renames the CHANGELOG entry to `[0.2.0]` with the date, and changes THIRD-PARTY-NOTICES.md's opening to name 0.2.0 rather than "0.1.0 and the crates added since". It runs the regression once more. It then tags `v0.2.0` locally and runs `scripts/package-release.ps1 -Tag v0.2.0`. The script builds the tag `--release --locked` in a fresh worktree, checks the imports and writes the zip and its SHA-256.
3. **The user** checks the zip on a clean machine, as for 0.1.0. That means a first run with no `settings.toml`, choosing a library folder, playing a game, and changing a control.
4. **On the user's approval**, the assistant pushes the tag, publishes the GitHub release with the zip and release notes, and closes M8.

## Next

After M8 and 0.2.0: M9 - Accuracy (#125-#132, and #142 for play's CPU). Game Boy Color, if wanted, comes after that.
