# M8: GUI overhaul

**Agreed 2026-12-12; decisions 9 and 10 added 2026-12-13.** The user accepted every recommendation in the proposal ("this all seems reasonable"), including the lean in decision 6 to scan subfolders. The architecture is a proposal, open to the user's changes within whatever behaviour is agreed. As in M5-M7, each slice's decisions come first. Then its test contract is proposed, checked against a throwaway reference in a scratch worktree with deliberate breaks, and agreed before the user implements it.

M8's scope ([plan](../PROJECT_PLAN.md)): "App-owned notices, settings menu, library picker". The issues opened on 2026-12-09 ([#122](https://github.com/Lorithan/gameboy-emu/issues/122)-[#124](https://github.com/Lorithan/gameboy-emu/issues/124)) were proposals. This record replaces them where they differ. Nothing below changes the core, and nothing changes agreed M7 behaviour except where a decision says so (decision 3 changes what Escape does).

## Already agreed before M8

- The user writes the production code and the build configuration, dependencies included. M9 Accuracy waits until M8 is done.
- The remap screen belongs to M8 (moved from A10 by the user, 2026-12-09).
- The `[bindings]` format and its rules ([A10 decisions](AUDIO.md#a10-decisions-agreed-2026-12-09-112)):
  - errors fall back to the default layout with a notice;
  - Escape, F11 and the keypad volume keys are reserved;
  - game buttons take bare keys only, and modifiers belong to hotkeys.
- Hotkeys stayed fixed in A10, with rebinding left to M8 "if wanted" (decision 7 below keeps them fixed).
- `settings.toml` is read and written through `Settings`, keeps unknown keys and is written atomically ([A8 decisions](AUDIO.md#a8-decisions-agreed-2026-12-08-110)).
- `NoticeKind`: Info lasts about 1.5 s and Error 5 s ([A9 amendment](AUDIO.md#a9-amendment-app-hotkeys-and-notice-kinds-agreed-2026-12-09-111)).
- The release build links the C runtime statically and is packaged by `scripts/package-release.ps1` ([A14 decisions](AUDIO.md#a14-decisions-agreed-2026-12-10-116)).

## GUI library trial (2026-12-12)

The trial was a throwaway binary in a scratch worktree at `16f3031`, with its own target directory. Nothing was added to the repository.

**The integrations named in #123 cannot be used.** On 0.x, a caret requirement excludes the next minor version:

| Crate | Requires | Result |
| --- | --- | --- |
| egui-sdl3 0.4.0 (2026-06-27) | sdl3 `^0.18.4` (sdl3-sys 0.6), egui 0.34 | Blocked: sdl3-sys sets `links = "SDL3"`, so Cargo refuses a second copy beside sdl3 0.22.1 (sdl3-sys 0.7.3). Only usable through a fork. |
| egui-sdl3-platform 0.1.1 | sdl3 `^0.15.1`, egui 0.33 | Blocked for the same reason; input handling only. |
| imgui-sdl3 0.6.1 | sdl3 `^0.22` | Compatible version, but it draws through SDL's GPU API, not our `Canvas`. It also needs shaderc (a C++ build) at build time, and Dear ImGui is C++ under the static runtime. Not trialled. |

**What was trialled: egui 0.38.0 drawn through our own `Canvas`.** The binary used:

- `egui = { version = "0.38", features = ["default_fonts"] }`;
- SDL mouse events translated to egui input;
- texture deltas (full and partial) uploaded to static RGBA32 textures;
- each mesh drawn with `Canvas::render_geometry`, clipped to its rectangle, over a 160×144 streaming "game" texture.

**Checked:**

- Debug and release builds succeed under `+crt-static` and `cmake/static-crt.cmake`.
- Both trial executables import no C runtime DLL. This uses `package-release.ps1`'s dumpbin rule, run by hand, since the script itself builds from a tag.
- A screenshot taken after five frames shows a window, a slider, two checkboxes, a button and text over the game texture, with "Pokémon" drawn correctly.

**Not checked:** real mouse or keyboard interaction (no input was sent), text entry, high DPI, fullscreen, the packaging script run from a tag, and `--locked` against a committed lockfile.

**Costs measured:**

- egui brings 65 crates, all pure Rust.
- The lockfile grows by 656 lines.
- The release executable grows from 5.31 MB to 9.81 MB.
- Every licence is permissive (MIT, Apache-2.0, Zlib, BSD-2-Clause, Unicode-3.0; `self_cell` is Apache-2.0 OR GPL-2.0-only, used under Apache). The bundled fonts add OFL-1.1 (Noto Emoji, emoji-icon-font) and the Ubuntu Font Licence (Ubuntu Light) to the notices; Hack is MIT with Bitstream Vera terms.

**Pitfalls the glue must handle**, found in the trial:

- egui 0.38 has **no fonts by default** (`default = []`). Without `default_fonts`, every glyph draws as a box.
- egui's colours and textures are **premultiplied**, and the sdl3 crate's `BlendMode` has no premultiplied variant.
- Clipping is per mesh.
- Texture updates can be partial (`pos` is `Some`).
- `textures_delta.set` maps an id to a list of deltas.
- `ColorImage`'s pixels are reached through a method.
- Three API changes since egui 0.34-era documentation broke the first draft, so the version is pinned with `=`, as sdl3 is.

**Options weighed:**

- **A. Keep drawing our own.** The 8×8 debug font is ASCII-only, and every widget would be ours to build.
- **B. egui with our own glue.** Chosen.
- **C. A fork of egui-sdl3.** The same result as B, plus a fork to maintain.
- **D. imgui-sdl3.** It would move the game display off `Canvas` and adds C++ builds.
- **E. SDL_ttf with our own widgets.** Real fonts, but FreeType and HarfBuzz built under the static runtime, and every widget still ours.
- **iced and Slint** run their own window and event loop instead of SDL's.

## Architecture (proposal, accepted 2026-12-12)

These are proposals, open to the user's changes within the agreed behaviour.

- **Ownership.**
  - **`Application`** owns the `Settings` model, a `NoticeQueue`, the `Library` (its folder and scan results), the `Gui` (egui's context, the glue and its textures) and the current screen.
  - **`Session`** returns to emulation only. Its notice field becomes an outbox that `Application` empties after each update.
  - **Screens:** `Library` (replacing `Picker`) and `Running(Session)`.
  - **The menu** is an overlay that can open on either screen.
- **Pausing.** The dialog's `resume_after_dialog` becomes a set of pause reasons (the player, the file dialog, the menu). The game runs only when the set is empty, so closing the menu cannot unpause a game the player paused.
- **One path for changes.** The egui code only reads `Settings` and `Library` and returns actions: set the volume, toggle mute, set fullscreen, start a remap, choose the folder, rescan, launch a game, resume, back to the library, quit.
  - `Application` applies each action through the same functions the hotkeys use, so the slider and Ctrl+= are one path, and each change is applied and saved once.
  - Tests target `Settings`, the applying of actions, `NoticeQueue`, the library scan and the routing, never egui.
- **Input routing**, in order:
  1. Quit, window, focus, device and dropped-file events always go to `Application`.
  2. While a remap is waiting, the next key, pad button or stick direction goes to it and nowhere else. Escape cancels.
  3. Hotkeys (fixed) always apply.
  4. While a GUI layer is up (the library screen or the menu), events go to egui, and the game sees nothing. Opening the menu releases every held button.
  5. Otherwise events go to the session and `Input`, as now.
- **Drawing order:** clear, the game texture, egui, the notices, present. On the library screen, the idle wait uses egui's requested repaint delay instead of a fixed 50 ms.

## Decisions (agreed 2026-12-12)

1. **GUI library: egui 0.38 with our own glue** on the existing `Canvas`, with `default_fonts`, pinned exactly. egui-sdl3 is not used.
2. **Scope and slices:** a new foundation slice, G0 ([#133](https://github.com/Lorithan/gameboy-emu/issues/133)), and the settings menu split into G2a ([#123](https://github.com/Lorithan/gameboy-emu/issues/123)) and G2b, the remap screen ([#134](https://github.com/Lorithan/gameboy-emu/issues/134)).
   - **Out of M8, as candidates for later:** palettes, scale options, recent games, hotkey rebinding.
   - **Stays in `settings.toml` only:** unknown keys, which are still preserved.
3. **Escape opens the menu**, and closes it again. While running, it no longer returns straight to the picker; "Back to library" is a menu item. Escape stays reserved.
4. **Gamepads drive the GUI:**
   - the D-pad and left stick move focus;
   - South confirms and East goes back;
   - Start+Select together, or Guide, opens the menu.
5. **Notices:**
   - at most three shown at once, at the bottom centre;
   - a notice from the same source replaces the earlier one and restarts its timer, so a held volume key shows one notice;
   - an Info notice never pushes an Error off screen;
   - load errors become Error notices, and the picker's error line goes.
6. **Library:**
   - lists `.gb` and `.gbc` files whose header passes the check;
   - shows Game Boy Color-only and unsupported cartridges greyed out, with the reason;
   - shows the file name, not the header title;
   - sorts case-insensitively;
   - **scans subfolders**;
   - if the folder has gone, shows a notice and the folder chooser.

   The folder is saved in `settings.toml` and chosen with SDL's folder dialog (`show_open_folder_dialog` in sdl3 0.22.1). Ctrl+O and dropping a file stay as fallbacks.
7. **Hotkeys stay fixed** through M8.
8. **Remap conflicts:** binding a control that is already on another button moves it there. A reserved key is refused with a notice.

9. **Theme (agreed 2026-12-13): our own style function, no theme dependency.** modern-egui 0.3.0 was weighed. Its `theme::apply` sets only about 35 colour fields from a palette, five text sizes and three spacing values; corner radii are used only by its helpers. That is about 60 lines of style for a young, single-author dependency that could hold back egui upgrades. The palette is based on the DMG's shades, with a light mode and a dark mode. G0 builds it; its decisions settle the colours and how the mode is chosen (following the system, a setting, or both).
10. **Logging (agreed 2026-12-13): a new slice G4 ([#135](https://github.com/Lorithan/gameboy-emu/issues/135)), before G0.** The release build uses the Windows GUI subsystem (`main.rs`), so every `eprintln!` is lost. That includes "Save not written" on quit, dialog errors while a game runs, the session statistics, and any startup failure or panic.
    - The `log` facade with **fern**, in the frontend only. **The core stays dependency-free** (the M7 rule). Its failures already reach the frontend as errors and its statistics through `System`. Whether the core logs (for example, writes to unimplemented registers) is reconsidered in M9, kept out of the per-M-cycle paths.
    - Proposed for G4's decisions:
      - a log file next to `settings.toml`, with the previous run's log kept as the old log;
      - release logs info and above to the file; debug builds log debug and above to the file and stderr;
      - logged: startup facts, ROM loads, save and settings failures, session statistics and every notice;
      - a panic hook that logs the panic;
      - a message box naming the log when startup fails;
      - time since launch on each line, plus one wall-clock line at startup;
      - an "Open log folder" menu item later.

The details each slice still needs, such as the source keys for decision 5, the header check, the depth limit and any symlink rule for decision 6, the exact pad chord timing for decision 4, and colours and placement, are settled in that slice's decisions before its contract.

## Slices (milestone #9, re-split 2026-12-12; G4 added 2026-12-13)

| Slice | Scope | Evidence |
| --- | --- | --- |
| **G4 logging and the log file** [#135](https://github.com/Lorithan/gameboy-emu/issues/135) | `log` and fern in the frontend; the log file and its rotation; levels by build; the `eprintln!`s replaced; what is logged; the panic hook; the startup-failure message box (decision 10) | Pure tests of the line format, the rotation and the level mapping; manual checklist (a release build writes the file; a forced save failure and a forced panic reach it; a failed start shows the message box) |
| **G0 GUI foundation** [#133](https://github.com/Lorithan/gameboy-emu/issues/133) | The egui glue; the routing order; the pause reasons; the menu overlay with Resume and Quit only, opened by Escape and the pad (decisions 3 and 4); pad focus navigation; the theme with light and dark DMG palettes (decision 9); the new font licences in `THIRD-PARTY-NOTICES.md` | Pure tests of the routing and the pause reasons; the static-runtime import check on a release build; manual checklist (mouse, keyboard, gamepad, fullscreen, high DPI) |
| **G1 notice system** [#122](https://github.com/Lorithan/gameboy-emu/issues/122) | `NoticeQueue` owned by `Application`; the session's outbox; the picker's error line removed (decision 5) | Pure tests of the queue (ordering, expiry, replacement by source, Error priority, the limit of three); manual checklist |
| **G2a settings menu** [#123](https://github.com/Lorithan/gameboy-emu/issues/123) | Volume, mute and fullscreen in the menu, through the same actions as the hotkeys | Pure tests: each action reaches `Settings`, is saved once, and matches its hotkey; manual checklist |
| **G3 library** [#124](https://github.com/Lorithan/gameboy-emu/issues/124) | Folder choice saved in `settings.toml`; the scan; the list as the home screen; launching (decision 6) | Pure tests of the scan with generated files, not ROMs (which files, their order, greyed entries and reasons, subfolders, a missing folder); manual checklist |
| **G2b remap screen** [#134](https://github.com/Lorithan/gameboy-emu/issues/134) | Capture, cancel, moving a bound control, refusing reserved keys, saving, rebuilding `Input` (decision 8) | Pure tests of applying a capture to `Bindings`; manual checklist |

Order: G4 → G0 → G1 → G2a → G3 → G2b (G4 first, agreed 2026-12-13). Each slice runs every check before it is complete: formatting, strict Clippy, the tests in debug and release, the twenty fixture scripts and its manual checklist.
