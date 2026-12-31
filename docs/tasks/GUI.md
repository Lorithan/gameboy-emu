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
   - **Out of M8, as candidates for later:** palettes, scale options, recent games, hotkey rebinding. *(Palettes came back as G5 on 2026-12-15 and the window scale as G6 on 2026-12-16, both at the user's request.)*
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

## Slices (milestone #9, re-split 2026-12-12; G4 added 2026-12-13, G5 2026-12-15, G6 2026-12-16)

| Slice | Scope | Evidence |
| --- | --- | --- |
| **G4 logging and the log file** [#135](https://github.com/Lorithan/gameboy-emu/issues/135) | `log` and fern in the frontend; the log file and its rotation; levels by build; the `eprintln!`s replaced; what is logged; the panic hook; the startup-failure message box (decision 10) | Pure tests of the line format, the rotation and the level mapping; manual checklist (a release build writes the file; a forced save failure and a forced panic reach it; a failed start shows the message box) |
| **G0 GUI foundation** [#133](https://github.com/Lorithan/gameboy-emu/issues/133) | The egui glue; the routing order; the pause reasons; the menu overlay with Resume and Quit only, opened by Escape and the pad (decisions 3 and 4); pad focus navigation; the theme with light and dark DMG palettes (decision 9); the new font licences in `THIRD-PARTY-NOTICES.md` | Pure tests of the routing and the pause reasons; the static-runtime import check on a release build; manual checklist (mouse, keyboard, gamepad, fullscreen, high DPI) |
| **G1 notice system** [#122](https://github.com/Lorithan/gameboy-emu/issues/122) | `NoticeQueue` owned by `Application`; the session's outbox; the picker's error line removed (decision 5); PAUSED drawn in egui (G1 decision 9) | Pure tests of the queue (ordering, expiry, replacement by source, Error priority, the limit of three); manual checklist |
| **G2a settings menu** [#123](https://github.com/Lorithan/gameboy-emu/issues/123) | Volume, mute and fullscreen in the menu, through the same actions as the hotkeys | Pure tests: each action reaches `Settings`, is saved once, and matches its hotkey; manual checklist |
| **G3 library** [#124](https://github.com/Lorithan/gameboy-emu/issues/124) | Folder choice saved in `settings.toml`; the scan; the list as the home screen; launching (decision 6) | Pure tests of the scan with generated files, not ROMs (which files, their order, greyed entries and reasons, subfolders, a missing folder); manual checklist |
| **G2b remap screen** [#134](https://github.com/Lorithan/gameboy-emu/issues/134) | Capture, cancel, moving a bound control, refusing reserved keys, saving, rebuilding `Input` (decision 8) | Pure tests of applying a capture to `Bindings`; manual checklist |
| **G5 green game palette** [#136](https://github.com/Lorithan/gameboy-emu/issues/136) (added 2026-12-15) | A `palette` key choosing grey or the DMG greens for the game image (proposed) | Pure tests of both palettes, the frame written through each, and the key; manual check of both palettes |
| **G6 window scale** [#137](https://github.com/Lorithan/gameboy-emu/issues/137) (added 2026-12-16) | A `scale` key and a settings-page row sizing the window to whole multiples of 160×144 that fit the display (proposed) | Pure tests of the multiples that fit and of the key; manual check at 100% and 150% display scale, in and out of fullscreen |
| **G3b background scan** [#138](https://github.com/Lorithan/gameboy-emu/issues/138) (added 2026-12-28) | The library scan on a background thread with a "Scanning…" state, after G3's checklist measured a 16 s cold scan with a black window (G3 decision 8) | Pure tests of the state changes and stale results; manual check of a slow scan |
| **Idle CPU** [#139](https://github.com/Lorithan/gameboy-emu/issues/139) (added 2026-12-28, not yet ordered) | Find why the library, the menus and play idle well above G2's figures; lay out only the visible rows of a long list | Idle CPU before and after, for the same states |
| **Control icons** [#140](https://github.com/Lorithan/gameboy-emu/issues/140) (added 2026-12-28, after G2b, not yet ordered) | Icons painted with egui shapes beside the Controls page's text: the Game Boy buttons, and the pad buttons and stick directions (by position, or the connected pad's own labels: to decide) | The page still fits 2×; every icon distinct and checked by eye in all three themes; tests of the label choice if it follows the pad |

Order: G4 → G0 → G1 → G2a → G3 → G2b (G4 first, agreed 2026-12-13). G5 was added after G0 on 2026-12-15 and G6 after G2a on 2026-12-16; their places in the order are the user's choice. G3b goes after G3 and before G2b (the user, 2026-12-28). Each slice runs every check before it is complete: formatting, strict Clippy, the tests in debug and release, the twenty fixture scripts and its manual checklist.

## G4 decisions (agreed 2026-12-13, [#135](https://github.com/Lorithan/gameboy-emu/issues/135))

The user accepted every proposal. Already agreed in decision 10: `log` and fern in the frontend only, the core dependency-free, G4 before G0.

Found before proposing:
- fern 0.7.1's `log_file` opens in append mode and flushes after every record, so a crash loses nothing already written. `apply()` installs the logger globally, once per process. Dates need its optional `chrono` feature.
- sdl3 0.22.1 has `show_simple_message_box`, but no safe local-time function.
- In release (`windows_subsystem = "windows"`) six `eprintln!`s are lost: the audio device query and rate, two dialog errors while a game runs, "Save not written" at quit (all in `lib.rs`), and the session statistics (`session.rs`).
- On the picker, `Screen::report` discards Info notices. The session sets its notice directly for audio lost and restored, bypassing `show_notice`.

1. **Set up first.** `main` installs the logger and the panic hook before `Application::new`, so failures while starting SDL or reading settings are logged. The folder comes from `get_pref_path`, which already runs before `sdl3::init`.
2. **Files and rotation:**
   - `gameboy-emu.log` and `gameboy-emu.old.log` live next to `settings.toml`.
   - At startup the current log is renamed to the old one, replacing it, so two runs are kept.
   - If the rename fails, the run appends to the current log and logs a warning saying so.
   - If the log cannot be opened, the game runs without one and shows an Error notice at startup.
   - **No size cap. Instead:** nothing is logged per frame, per input event or per audio sample.
   - With two copies running, the second renames the first's open log, and the first keeps writing to the old log. Accepted.
3. **Line format:** the seconds since the logger started (to the millisecond, right-aligned), the level padded to five, the target, two spaces, the message:
   ```
   [    0.000] INFO  gameboy_sdl  gameboy-emu 0.1.0 (release) started 2026-12-13T14:02:11Z
   [   12.345] WARN  gameboy_sdl::session  audio device lost
   ```
   Continuation lines of a multi-line message are indented to the column where the message starts.
4. **The wall-clock line:** the first line gives the UTC time through **humantime** (2.4.0, no dependencies, MIT OR Apache-2.0). Rejected alternatives: raw Unix seconds, hard to read; local time through unsafe `sdl3::sys` calls; fern's `chrono` feature, a larger dependency for one line.
5. **Levels:**
   - release: info and above, to the file only;
   - debug builds (`debug_assertions`, so `checked` too): debug and above, to the file and stderr;
   - other crates (egui and others): warn and above in every build;
   - no setting changes the level at runtime for now.
6. **Notices are logged by kind, at one point every notice passes through:** Info as `info`, Error as `error`. G1's queue inherits that point. The two bypasses above must go through it.
7. **Also logged:**
   - **Startup (info):**
     - the version, build and UTC time;
     - the log path;
     - the OS and architecture;
     - SDL's version, video driver and renderer;
     - the audio device and rate, or why there is no audio;
     - whether gamepad support started;
     - the settings path and what reading it gave (read, missing, or invalid and why).
   - **ROM loads:** at info, the path, header title, cartridge type, ROM and RAM sizes, the save path and whether a save was read, and whether there is a clock. A failure is logged at error with its path.
   - **The end of a game (info):** frames, seconds and frames per second. Underruns, the queue range and dropped audio frames stay debug-only (A6).
   - **Gamepads (info):** connected (name and id) and disconnected.
   - **The file dialog:** failures at warn, the chosen path at debug.
   - **The six `eprintln!`s:**
     - the device query failure at warn;
     - the device rate moves into the startup lines;
     - the dialog errors at warn;
     - "Save not written" at quit at **error**;
     - the statistics as above.
   - **"exited normally" (info)** as the last line of a clean exit.
8. **Panics:**
   - The hook logs the message and location at error.
   - Debug builds then run the standard hook too (stderr and its backtrace).
   - Release builds show a message box, "gameboy-emu stopped unexpectedly", naming the log.
   - Whether to log a backtrace in release is settled by the manual check (without debug info it may be little more than addresses).
   - Unsaved cartridge RAM since the last periodic save is lost on a panic. That is outside G4.
9. **A failed start:** `main` catches errors from `new`, `with_rom_path` and `run`, logs them at error, shows a message box with the error and the log's path, and exits with code 1.
10. **Documents:** the README gains a section on the log file (where it is; attach it to bug reports). `THIRD-PARTY-NOTICES.md` gains `log`, `fern` and `humantime`.
11. **Evidence:**
    - **Pure tests:** the line format, the rotation in a temporary folder (including the fall-back to appending) and the notice-to-level mapping.
    - **Checked by hand, because the global logger can be installed only once per process:**
      - level filtering by build;
      - the startup lines;
      - the old log kept across launches;
      - a read-only `.sav` giving the error line;
      - a forced panic and a forced startup failure, through throwaway patches in a scratch worktree, never test-only code in `main`;
      - "exited normally".

## G4 test contract (agreed 2026-12-13, [#135](https://github.com/Lorithan/gameboy-emu/issues/135))

**Dependencies (the user adds them)** in `frontends/sdl/Cargo.toml`: `log = "0.4"`, `fern = "0.7"`, `humantime = "2"`. The reference resolved log 0.4.35, fern 0.7.1 and humantime 2.4.0; the lockfile grows by 24 lines. fern needs no features.

**Names (proposed):**
- A new frontend module `logging`:
  - `format_line(elapsed: Duration, level: log::Level, target: &str, message: &str) -> String`, one record without the final line break (fern adds it). fern's `format` closure can call it with the logger's start `Instant`'s elapsed time.
  - `open_log(dir: &Path) -> io::Result<(File, Option<W>)>`, where `W: Display`: the rotation, then the current log opened for appending, and a warning if the rename failed. The returned `File` goes to fern's `chain`.
- In `lib.rs`: `Notice::level(&self) -> log::Level`, which the one notice funnel (decision 6) uses.

**Behaviour pinned:**
- **The line:**
  - `[`, the seconds to three decimals right-aligned to nine characters, `] `, the level's upper-case name padded to five, a space, the target, two spaces, the message.
  - Past 99,999.999 s the field widens rather than cuts.
  - Continuation lines start with as many spaces as the column where the message starts.
  - Lines are split as `str::lines` splits them: `\r\n` counts as one break, and a trailing break adds no line.
  - A one-line message gives no line break.
- **The files:**
  - `gameboy-emu.log` and `gameboy-emu.old.log` in the given folder.
  - The first run creates only the log, empty.
  - Writes through the returned `File` land in the log.
  - Each later run renames the log to the old log, replacing it, and starts an empty log, so exactly two runs are kept.
  - An old log without a current log is left alone, with no warning.
  - If the rename fails (a non-empty folder where the old log goes), the run appends to the existing log, keeps what it held, and returns a warning with a non-empty message.
  - A missing folder is an error and creates nothing.
- **Notices:** Info gives `Level::Info`, Error gives `Level::Error`.

**Left open:** the warning's wording and type; the startup line's exact text; where the logger setup, the panic hook and the message box live; and the names, if the user prefers others (the tests then follow).

**Not tested automatically, and why:**
- The global logger can be installed only once per process, and fern's filters cannot be inspected. So the levels by build, the startup lines, the panic hook, the message boxes and the exit code are checked by hand.
- No API is shaped for tests.

**Tests (uncommitted in the working tree until the user's implementation): `frontends/sdl/src/logging/tests.rs`, 16:**
- **The line:** `a_line_has_the_time_level_target_and_message`, `the_time_is_seconds_to_the_millisecond_right_aligned_to_nine`, `every_level_is_padded_to_five`, `a_one_line_message_gives_one_line`, `continuation_lines_are_indented_to_the_message`, `windows_line_breaks_in_a_message_are_line_breaks`, `a_trailing_line_break_adds_no_line`
- **The files:** `the_first_run_creates_only_the_log`, `records_go_to_the_log`, `a_second_run_keeps_the_first_runs_log_as_the_old_log`, `only_the_last_two_runs_are_kept`, `an_old_log_without_a_current_log_is_left_alone`, `a_failed_rotation_appends_to_the_log_with_a_warning`, `a_missing_folder_is_an_error_and_creates_nothing`
- **Notices:** `an_info_notice_is_logged_at_info`, `an_error_notice_is_logged_at_error`

**Manual checklist after the implementation** (a release build unless stated):
1. The first launch creates `gameboy-emu.log` beside `settings.toml`. It starts with the version, build and UTC time, then the log path, OS, SDL version, video driver, renderer, audio device and rate, gamepad support and the settings result.
2. Loading a ROM logs its path, title, cartridge type, sizes, save path and whether a save was read. Quitting logs the game's statistics and ends with "exited normally".
3. A second launch moves the first run's log to `gameboy-emu.old.log`.
4. A read-only `.sav` gives an error line when the game saves, and at quit "Save not written" is in the log.
5. Notices are logged: a volume step at info, a broken `settings.toml` at error. That includes the two that bypass `show_notice` today (pull out the audio device), and Info notices on the picker.
6. A release build logs no debug lines and nothing from egui below warn. A debug build logs debug lines to both the file and stderr.
7. A forced panic (a throwaway patch in a scratch worktree) logs its message and location, and shows the message box in release.
8. A forced startup failure (likewise) logs the error, shows the message box with the log's path, and exits with code 1.
9. Holding a volume key and playing for a minute adds no per-frame lines.

**Against the current frontend:** the tests do not compile in, because the module does not exist yet. The file is not referenced, so the build is unaffected.

**Validation** (a throwaway reference in a scratch worktree on `3065bad`, with its own build folder, 2026-12-13):
- **The reference passes all 16 tests:** **1,090 passed with 104 ignored** in debug and release (1,074 + 16). fmt and strict Clippy are clean in both. Cargo warns that fern and humantime are unused, because the reference installs no logger.
- **20 of 20 deliberate breaks fail at least one test:**
  - **The line:** the level padded to four; the time eight wide, to two decimals, or in milliseconds; one space before the message; a lower-case level; no continuation indent; a fixed four-space indent; splitting on `\n` only; a trailing line break.
  - **The files:** no rotation; copying instead of renaming; a silent failed rotation; truncating instead of appending; creating a missing folder; never replacing the old log; deleting the old log every run; treating "not found" as a warning.
  - **Notices:** Error at warn; Info at debug.

## G4 result (2026-12-13, [#135](https://github.com/Lorithan/gameboy-emu/issues/135))

The user implemented G4, with review rounds for the unlogged error paths, the startup and ROM-load lines, and the levels.

**Checked:**
- fmt and strict Clippy clean in debug and release; **1,090 passed, 0 failed, 104 ignored** in debug and release, identical to the reference; all twenty fixture scripts pass.
- **Manual checklist** (release unless stated):
  1. ✅ The first lines give the version, build and UTC time, the log path, `windows x86_64`, the settings result, `SDL 3.4.20, video driver windows`, gamepad support, `renderer direct3d11` and the audio device with its rate.
  2. ✅ Adjustris from the command line logs its path, title, `Mbc3 { ram: Kib8, battery: true, timer: false }`, ROM and RAM sizes, and `no save yet at …` or `reading save … (8192 bytes)`; quitting logs the statistics, then `exited normally`.
  3. ✅ Two launches keep the first run in `gameboy-emu.old.log`.
  4. ✅ A blank read-only `.sav` gives `adjustris.sav not written: Access is denied` when the game saves, and `Save not written` at quit, both at error.
  5. Partly: a broken `settings.toml` logs at error (✅). The volume step, unplugging the audio device and an Info notice on the picker need a player; the code sends all three through the logging funnel. Left to the user.
  6. ✅ Release logs no DEBUG lines; debug logs `device rate` at debug to the file and stderr. The egui half waits for G0.
  7. ✅ A forced panic (scratch patch) logs `panicked at frontends\sdl\src\main.rs:38:5: forced G4 panic` at error, shows "gameboy-emu stopped unexpectedly" naming the log, and exits with 101.
  8. ✅ A forced startup failure (scratch patch) logs `could not run: …` at error, shows the error and the log's path, and exits with 1.
  9. Left to the user (holding a volume key). By review, nothing logs per frame, per input event or per sample.

**Outcomes and departures:**
- **No backtrace in release** (decision 8): the hook logs the message and location only; a release build has no debug info.
- **The chosen dialog path is not logged at debug** (decision 7): every ROM load logs its path at info, which covers it.
- **The device rate** is logged at debug and again in the info line naming the audio device.
- **`AudioStats` is always compiled** and its statistics logged at debug, so they reach the log in debug and `checked` builds (a small departure from A6's cfg gate).
- **The binary's own lines** (`could not run`, `exited normally`) show the target `gameboy_emu`, the binary crate's name, which is the same as the core's; `level_for("gameboy_emu", …)` covers both.
- **Levels:** file dialog failures at warn; a save that cannot be opened when a game loads at error.

**Found, not caused by G4:** a debug build given a ROM on the command line overflows the main thread's 1 MB stack. `Application` holds the 92,160-byte frame buffer inline (92,696 bytes in all), and a debug build keeps a separate copy at each move from `new` through `with_rom_path` to `run_application`. The pre-G4 code fails the same way; release is unaffected. Boxing the buffer fixed it in a scratch trial (adjustris ran at 59.6 frames per second in debug). The user boxed it in `dde89e0` (2026-12-13): both builds now start a ROM from the command line.

## G0 decisions (agreed 2026-12-13, [#133](https://github.com/Lorithan/gameboy-emu/issues/133))

The user accepted every proposal except the Start+Back chord, which is dropped: Guide is the pad's only way into the menu. Already agreed: decisions 1, 3, 4 and 9 above, and the architecture's routing order and pause reasons.

Found before proposing:
- egui 0.38 depends on `log` unconditionally, so its warnings reach the log file through G4's rule for other crates (warn and above).
- egui moves keyboard focus with the arrow keys and Tab (`Memory::begin_pass`), and a focused button reports `clicked()` on Enter or Space. A pad only needs translating into those keys.
- While a game runs, Escape goes straight to the picker (`Action::ToPicker`). With a menu of only Resume and Quit, G0 would leave no way back to the picker.
- Guide is bindable (`pad:guide`), and Windows often gives the Guide button to Game Bar.
- The frontend has no `unsafe`.
- sdl3 0.22.1 wraps neither the system-theme-changed event nor a display-scale-changed window event: the first arrives as `Event::Unknown`, and the scale can be read from the window (`display_scale`) when it is needed.

1. **Dependency:** `egui = { version = "=0.38.0", features = ["default_fonts"] }`, nothing else.
2. **Modules (proposal):**
   - `gui`: the `Gui` struct (egui's `Context`, its textures, the glue). SDL events in, egui's output drawn on the `Canvas`.
   - `menu`: the menu's egui code; it reads state and returns actions.
   - `theme`: the palettes and the style.
   - `routing`: a pure function that decides where an event goes, and the pause-reason set.
   - Tests cover routing, the pause reasons, the pad translation, the palette and the settings; never egui's drawing.
3. **Premultiplied alpha without `unsafe`:** egui's premultiplied colours are converted to straight alpha when textures are uploaded and vertices written, and drawn with `BlendMode::Blend`. The result is the same up to rounding at very low alpha. egui's textures filter linearly; the game texture stays nearest. One `unsafe` call to SDL's premultiplied blend mode is the fallback if the manual check shows dark fringes on text.
4. **High DPI:** egui's pixels per point is the window's display scale, followed when it changes. egui's screen is the output size divided by it; mouse positions, already converted by `convert_coords`, are divided by it too. No UI zoom setting in M8.
5. **No text entry in M8:** SDL's text input is never started. egui's clipboard, IME and cursor-icon output are ignored (the pointer stays an arrow).
6. **Pause reasons** replace `resume_after_dialog`: `Application` owns a set of Player (Ctrl+P), Dialog and Menu. The session pauses when the set becomes non-empty and resumes when it empties. "PAUSED" shows only for Player. Loading a ROM clears the set.
7. **Routing, as one function, in the agreed order:**
   1. Quit, window, focus, device and dropped-file events go to `Application`.
   2. A pending remap capture (G2b) takes the next input; nothing sets one in G0.
   3. Hotkeys always apply, even with the menu open. Ctrl+P there toggles Player (the game stays paused for Menu); a ROM loaded while the menu is open closes it.
   4. While a GUI layer is up, events go to egui and the game sees nothing. Opening the menu releases every held button.
   5. Otherwise events go to the screen (the game, or the picker), as now.
8. **The menu:**
   - Escape toggles it: a centred panel over the game, dimmed by a translucent darkest shade. The first item has focus when it opens. Clicking outside does nothing.
   - While a game runs: **Resume, Back to picker, Quit.** "Back to picker" is added to the slice so that Escape's old job is not lost; G3 renames it "Back to library".
   - On the picker: Escape opens it too, with Quit only; G2a adds the settings.
   - The picker stays hand-drawn until G3, and the notices until G1 (drawn above egui).
9. **The pad in the GUI:**
   - The D-pad and the left stick (the existing `Stick` thresholds) send arrow keys to egui; no auto-repeat in G0 (G2a decides it for sliders).
   - South sends Enter. East and Start close the menu, as Resume does.
   - **Guide toggles the menu and becomes reserved** like Escape, so `pad:guide` in `[bindings]` is refused (changes A10's reserved list).
   - **No Start+Back chord** (the user, 2026-12-13): the game would see the first button, and Guide already opens the menu. If Guide does not reach SDL on the user's pad, this is revisited.
10. **Theme:** the DMG shades `#0F380F`, `#306230`, `#8BAC0F` and `#9BBC0F`.
    - Light: panels lightest with darkest text; widgets light; hover and press dark with lightest text; a 2 px darkest focus outline.
    - Dark mirrors it. Lightest text on the dark shade is about 3.3:1, so that pairing is for hover and press only, with large text.
    - Sizes above egui's defaults for reading from a sofa (body text about 18 pt, buttons at least 40 pt tall), tuned by hand.
    - `theme = "system" | "light" | "dark"` in `settings.toml`, default `"system"`, which follows SDL's system theme (unknown counts as light). An unknown value gives "system" with a notice and keeps the other settings (the volume rule). G2a adds the menu control.
11. **When egui runs:** on every drawn frame, even when nothing is shown (G1's notices need it). While a GUI layer is up and no game frames run, the idle wait uses egui's repaint delay, capped at 50 ms. Game pacing is unchanged.
12. **Documents (the assistant):** `THIRD-PARTY-NOTICES.md` gains the egui crates and the bundled fonts with their full licence texts (OFL-1.1 for Noto Emoji and emoji-icon-font, the Ubuntu Font Licence for Ubuntu Light, MIT with the Bitstream Vera terms for Hack). The README's controls gain the menu and Guide. *Corrected 2026-12-16 (G0 result):* Noto Emoji and the full emoji-icon-font sit behind egui's `monochrome_emoji_fonts` feature, which is not enabled, so they are not bundled; emoji-icon-font is MIT, not OFL. The bundled fonts are Hack, Ubuntu Light and egui-icons (a five-glyph subset of emoji-icon-font, MIT).
13. **Evidence:** pure tests of the routing, the pause reasons, the pad translation, the palette's contrast, `pad:guide` refused and the `theme` key; the static-runtime import check on a release build; a manual checklist (mouse, keyboard, gamepad including whether Guide reaches SDL, fullscreen, high DPI, both themes, text edges).

## G0 test contract (agreed 2026-12-13, [#133](https://github.com/Lorithan/gameboy-emu/issues/133))

**Dependency (the user adds it)** in `frontends/sdl/Cargo.toml`: `egui = { version = "=0.38.0", features = ["default_fonts"] }`. The reference's lockfile grew by 651 lines.

**Names (agreed; the tests use them):**
- **`routing`** (new module):
  - `enum Route { App, Hotkey(Hotkey), Menu, Back, Gui, Screen, Ignore }`. `Menu` toggles the menu; `Back` is the pad's East or Start while a GUI layer is up (in G0, it closes the menu); `Screen` is the game or the picker, as `Screen::handle_input` gets events today.
  - `route(event: &Event, gui_up: bool) -> Route`.
  - `enum PauseReason { Player, Dialog, Menu }` and `PauseReasons` (`Default`, `Clone`, `PartialEq`, `Debug`; `Copy` dropped 2026-12-15, since the application never copies it) with `add(reason) -> bool` (true if the game just paused), `remove(reason) -> bool` (true if the game just resumed), `contains(reason) -> bool`, `is_paused() -> bool` and `clear()`.
- **`gui`** (new module): `pad_key(gamepad::Button) -> Option<egui::Key>` and `stick_key(StickDirection) -> egui::Key`, the pad's translation into egui's focus keys.
- **`theme`** (new module): `DMG: [Color32; 4]`, darkest first, and `visuals(dark: bool) -> egui::Visuals`.
- **`settings`**: `enum Theme { System, Light, Dark }` (`Copy`, `PartialEq`, `Debug`, `Default` = `System`), written lower-case, as the `Settings::theme` field; `Theme::is_dark(self, system: sdl3::video::SystemTheme) -> bool`.
- **`bindings`**: `pad:guide` joins the reserved controls.

**Tests: 38 new, 3 amended.** The new files are in the repository but not yet referenced, so today's build is unaffected: `routing/tests.rs`, `gui/tests.rs`, `theme/tests.rs` (wired in by each module's `#[cfg(test)] mod tests;`) and `settings/tests/theme.rs` (wired in with `mod theme;` at the end of `settings/tests.rs`, which the assistant adds with the amendments).
- **Routing (10):**
  - `Quit`, window events, dropped files and pads added or removed go to `App` whether or not a GUI layer is up.
  - All seven hotkeys apply in both states.
  - Escape and Guide toggle the menu in both states; a held (repeated) Escape does nothing.
  - While a GUI layer is up, East and Start go `Back`; without one they reach the game.
  - While a GUI layer is up, keys (down and up, including Escape's release), mouse motion, clicks, the wheel, pad buttons and the stick go to egui; without one they go to the screen.
  - P, O and M without Ctrl are ordinary input.
- **Pause reasons (8):** nothing paused at first; the first reason pauses and later ones do not; closing the menu keeps a player pause; a dialog ending behind the menu keeps the game paused; removing the last reason resumes; a reason is held once however often it is added; removing an absent reason changes nothing; clearing forgets every reason.
- **The pad in the GUI (4):** the D-pad and the stick give the arrow keys; South gives Enter; East, West, North, Start, Back, Guide, the shoulders and the stick clicks give nothing.
- **The theme (9):**
  - `DMG` is `#0F380F`, `#306230`, `#8BAC0F`, `#9BBC0F`.
  - `dark_mode` matches the mode; the modes' panels differ, and the light panel is the lighter.
  - Panel and window fills, text, and each widget state's fills and text colour are DMG shades.
  - WCAG 2 contrast: text on panels and windows, and resting buttons, at least 4.5:1; hovered and pressed buttons at least 3:1. A text override counts as the widget's text colour.
  - A hovered button's fill differs from a resting one's.
- **The `theme` key (7):** the default is "system", also when the key is missing; each value is read; each round-trips and is written by name; an unknown value gives "system" with a notice naming it and keeps volume, mute and fullscreen; a theme leaves the other settings alone; Light and Dark ignore the system theme; System follows it, and unknown is light.
- **Amended:**
  - `bindings`: `the_reserved_keys_are_refused_by_name` adds `pad:guide`; `the_default_layout_binds_no_reserved_key` also checks Guide.
  - `settings`: `BAD_BINDINGS` gains `select = ["pad:guide"]`, whose notice must name `pad:guide`.

**Manual checklist after the implementation** (a release build unless stated):
1. The release build imports no C runtime DLL (`package-release.ps1`'s dumpbin rule, run by hand).
2. Escape over a running game opens the menu: the game dims and stops, sound included, and the first item has focus. Escape again or Resume continues the game.
3. Keyboard: the arrows and Tab move focus; Enter and Space activate. Back to picker saves and returns to the picker; Quit exits and the log ends with "exited normally".
4. Mouse: hovering highlights and a click activates; a click outside the panel does nothing.
5. Gamepad: the D-pad and stick move focus, South activates, East and Start resume. Guide toggles the menu, **if it reaches SDL on the user's pad** (if Game Bar takes it, decision 9 is revisited).
6. Pause reasons: Ctrl+P, then Escape twice, leaves the game paused with "PAUSED" shown. Ctrl+O from the menu then Cancel leaves the menu open and the game paused. Choosing a ROM from that dialog closes the menu and starts the game.
7. Holding Right in a game, then opening the menu, releasing and closing it: the game does not see Right held.
8. On the picker, Escape opens the menu with Quit only, and Escape closes it.
9. `theme = "light"`, `"dark"` and `"system"` in `settings.toml`: both modes are readable, and "system" follows Windows' app mode at launch. An unknown value shows a notice.
10. Fullscreen (F11) with the menu open and closed: the panel is centred and clicks land where they should.
11. Windows display scale at 150%: text is larger in proportion, and clicks land where they should.
12. Text edges show no dark fringes (decision 3).
13. With the menu open over a paused game, CPU use stays low; after closing it, the game plays with no more underruns than a launch gives.
14. The log has no egui warnings, and G4's lines are unchanged.

**Validation** (a throwaway reference in a scratch worktree on `d15d890`, with its own build folder, 2026-12-13):
- **The reference passes all 38 new tests and the 3 amended ones:** **1,128 passed with 104 ignored** in debug and release (1,090 + 38). fmt and strict Clippy are clean in both (the reference allows dead code, since it wires nothing into `Application`).
- **41 of 41 deliberate breaks fail at least one test:**
  - **Routing (14):** window events, dropped files or pad removal sent to the screen; hotkeys only without the GUI; Escape or Guide only opening; a held Escape toggling again; East and Start going back without the GUI; only East going back; clicks, key releases or the stick kept from the GUI; the GUI getting input when down; the screen getting input when up.
  - **Pause reasons (6):** every add reporting a pause; any removal reporting a resume; an absent removal resuming; closing the menu clearing the player's reason; clearing keeping it; `contains` reading the wrong reason.
  - **The pad (4):** South sending Space; East confirming; the D-pad's up and down swapped; the stick's left going right.
  - **The theme (8):** a different lightest shade; dark mode reporting light; dark resting buttons on the dark shade (3.3:1); light hovered text in the darkest; a white window; hover looking like rest; text overridden to the darkest; both modes light.
  - **The `theme` key (7):** defaulting to light; an unknown value giving dark; an unknown value without a notice; written capitalised; "light" read as dark; an unknown system theme counted as dark; System ignoring the system.
  - **Bindings (2):** Guide not reserved; the default layout binding Guide.

## G0 result (2026-12-16, [#133](https://github.com/Lorithan/gameboy-emu/issues/133))

The user implemented G0 with walkthroughs of the egui glue (frame, textures, painting), the input translation and routing, the pause reasons, the menu and the finishing parts. Review rounds fixed: the `hotkey` signature (kept by value), `PauseReasons::remove` reporting a resume for an absent reason, Escape and Guide falling into the GUI arm, `pad_key` mapping Guide and East, the `theme` key (lowercase names; an unknown value no longer failing the whole file), two `visuals` slips (a light hovered fill at 1.6:1 and a 6 pt text stroke), the dialog's pause reason recorded only over a running unpaused game (two dialogs on the picker, and a game resumed behind an open dialog), the clip rectangle rounding inward, and the dead `Session::is_paused`.

**Checked:**
- fmt and strict Clippy clean in debug and release; **1,128 passed, 0 failed, 104 ignored** in debug and release, identical to the reference; all twenty fixture scripts pass.
- **Manual checklist** (release; items 1-4, 6, 8-10 and 12-14 driven by the assistant with injected keys, mouse clicks and screenshots; 5, 7, 11 and the second half of 13 by the user):
  1. ✅ The executable imports no C runtime or SDL DLL.
  2. ✅ Escape dims the game in the darkest shade, stops it and focuses Resume; Escape or Resume continues.
  3. ✅ Down, Tab and Shift+Tab each move one item; Enter activates. Back to picker returns to the picker; Quit exits with code 0 and the log ends with `exited normally`.
  4. ✅ Hover lightens a button with a dark outline; a click activates; a click outside the box leaves the menu open.
  5. ✅ (user) The D-pad and stick move focus, South chooses, East and Start resume, and **Guide reaches SDL on the user's 8BitDo** and toggles the menu.
  6. ✅ Ctrl+P, then Escape twice, stays paused with PAUSED. Ctrl+O from the menu then Cancel leaves the menu open and the game paused; choosing a ROM closes the menu and starts it.
  7. ✅ (user) A held direction is released when the menu opens.
  8. ✅ The picker's menu has Quit only, and Escape closes it.
  9. ✅ `theme = "light"` gives the light box; "system" gave dark under Windows' dark mode. The unknown-value notice is covered by the unit tests. The user's `settings.toml` was restored and checked by hash.
  10. ✅ Fullscreen (2560×1440) with the menu open: the panel is centred and a click lands on Resume.
  11. ✅ (user) At 150% display scale, text grows in proportion and clicks land.
  12. ✅ No dark fringes on text in either theme, at 4× zoom.
  13. ✅ CPU 0.4% with the menu open (0.8% playing); (user) no extra underruns after closing it.
  14. ✅ No warnings or errors in the log; G4's lines unchanged.

**Outcomes and departures:**
- **WASD moves focus too** (the user's choice, 2026-12-15), as well as the arrows; the game sees nothing while the menu is up.
- **`PauseReasons` is not `Copy`** (contract amended 2026-12-15): the application never copies it, and `HashSet` holds the reasons. `is_paused` is used by `set_screen`, which pauses a new session when a file dialog still holds its reason.
- **Focus comes back to the first item** whenever nothing in the menu has focus (added 2026-12-16 at the user's request): a click outside the box clears egui's focus, which would leave the arrows and the pad doing nothing.
- **Focus shows as an inverted button** (the `active` colours), not decision 10's "2 px darkest focus outline": easier to see from a distance. Text and button sizes are set in `Style` (20 pt body and button text, 16×8 pt button padding).
- **The system theme is read at launch only**; following a change while running is deferred to G2a, which adds the theme control.
- **The fonts:** see the correction to decision 12. `THIRD-PARTY-NOTICES.md` lists egui's 48 runtime crates, the three fonts, and the Unicode-3.0 and Ubuntu Font Licence texts.
- **The menu is an `egui::Modal`** with a `DMG[0]` backdrop at 160/255; its `should_close` is never read, so a click outside does nothing.

**Found, not caused by G0:** SDL delivers gamepad events while the window is unfocused, so a pad used for another program drives the emulator (seen when the user played another game during a check). This has been true since A11. A possible follow-up: ignore pad input, or pause, while the window is unfocused.

**Corrected 2026-12-31 (M8 review):** not so. The user checked that the pad does nothing while another window is in front, which is SDL's default (`SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS` = 0). The check script had most likely brought the emulator to the front during the G0 run.

**Next:** the user chose G1 notices ([#122](https://github.com/Lorithan/gameboy-emu/issues/122)) on 2026-12-16; G5 ([#136](https://github.com/Lorithan/gameboy-emu/issues/136), added 2026-12-15 at the user's request) waits.

## G1 decisions (agreed 2026-12-16, [#122](https://github.com/Lorithan/gameboy-emu/issues/122))

The user accepted every proposal, chose 5 s Errors over Errors that stay until the next input, and moved the PAUSED label into G1. Already agreed in decision 5: at most three at the bottom centre, replacement by source, an Info never pushes an Error off, load errors as notices and the picker's error line gone.

Found before proposing:
- Notices come from 9 places: startup (the log file, `settings.toml`, the audio device, the gamepad system), gamepads connecting and failing, the volume and mute hotkeys, fullscreen, saving settings, the save file (opening, writing during play, "Save not written"), audio lost and restored, and loading or running a game.
- Up to four Errors can arrive together at startup.
- A file dialog that fails while a game runs is only logged.
- "Could not load" and "emulation stopped" stay on the picker's error line until replaced.
- Startup notices are made before the first frame is drawn.
- No slice owned the hand-drawn PAUSED label.

1. **Every notice names its source:** a `NoticeSource` in `Notice`.

   | Source | Notices |
   | --- | --- |
   | Volume | volume steps and mute |
   | AudioDevice | audio lost, restored, and failing at startup |
   | Gamepad | connected, disconnected, could not open, no gamepad system |
   | Settings | a broken `settings.toml`, settings not saved |
   | Save | the save could not be opened, or not written during play or on quit |
   | Game | could not load, emulation stopped |
   | Dialog | the file dialog failed |
   | Fullscreen | fullscreen could not be toggled |
   | Log | no log file |

   G2b's refused key and G3's missing folder add sources later.
2. **The queue:**
   - At most three are shown, the newest at the bottom.
   - When three are shown, a new notice from another source removes the oldest Info.
   - When none of the three is an Info, a new Info is not shown (it is still logged), and **a new Error waits** for a place: an Error never removes another Error.
   - Waiting Errors are shown in the order they arrived. An Info never waits.
3. **Same source, same place:** a notice from a source already shown or waiting takes that one's place with its own text and kind, and restarts its timer. That holds when the kind changes ("audio device restored" replaces "audio device lost").
4. **Timing:** Info lasts 1.5 s and Error 5 s (unchanged). A timer starts when the notice is first shown, not when it is made, and runs on the wall clock, also while the game is paused or the menu is open. The queue is given `now: Instant` and never reads the clock.
5. **One funnel:** `Application::notify` logs each notice by kind (G4 decision 6) and queues it; `Screen::report` goes. Info notices are no longer discarded on the picker. The volume and mute hotkeys still do nothing on the picker.
   - *Amended 2026-12-16 (the user):* `NoticeQueue::push` logs each notice by kind, so no notice can reach the screen unlogged; a dropped Info is logged too. `Application` creates the queue first in `new` and pushes the startup notices there, so the `audio_notice`, `settings_notice` and `gamepad_notice` fields go. The session's own logging of its notices (`show_notice`, the save error in `Session::new`) and the dialog failure's `warn!` go with it, or each would be logged twice; a failed dialog is therefore logged at error, not G4's warn.
6. **The session's outbox:** `Session` collects its notices, and `Application` takes them after `Session::new` and after each update. `Session::notice()` and the hand-drawn notice label go.
7. **The picker's error line goes:** `Screen::Picker` and `PickerLayout` lose their error. A file dialog that fails shows an Error notice on both screens.
8. **Drawing:** an `egui::Area` at the bottom centre, on a layer above the menu and its backdrop, that takes no clicks. Text wraps at about 60% of the window's width; multi-line text is kept. **An Error differs from an Info by more than colour** (for example a heavier border or inverted fill); the user tunes the look.
9. **PAUSED in egui:** centred on the game, taking no clicks, in the theme's colours, shown only for the player's pause. The menu stays readable over it. G3 can then remove the hand-drawn text with the picker.

## G1 test contract (agreed 2026-12-16, [#122](https://github.com/Lorithan/gameboy-emu/issues/122))

**Names (agreed; the tests use them):**
- **`lib.rs`** keeps `Notice` and `NoticeKind` where they are, so every module still reads their fields:
  - `enum NoticeSource { Volume, AudioDevice, Gamepad, Settings, Save, Game, Dialog, Fullscreen, Log }` (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`), held in a new `Notice::source` field;
  - `Notice::new_info(source, message)` and `Notice::new_error(source, message)`; `duration` and `level` unchanged.
- **`notices`** (new module): `NoticeQueue` (`Default`) with:
  - `push(notice)`, which takes no time;
  - `update(now: Instant)`, which removes the notices whose time is up, moves waiting Errors into free places and starts the timers of notices shown for the first time;
  - `shown() -> impl Iterator<Item = &Notice>`, top to bottom.
- **`Session::take_notices(&mut self) -> Vec<Notice>`**: the notices since the last call, oldest first. `Session::notice()` goes.
- **`PickerLayout::new(width, height)`**: the error argument and the `error` row go.

**Pinned by the tests beyond the decisions** (confirmed by the user, 2026-12-16):
- The queue is read only after an update; whether a pushed notice shows before the next update is left open.
- "The oldest Info" is the top-most: places decide, not timers, so a replaced Volume notice stays the oldest.
- While an Error waits, a new Info is dropped even if an Info is shown (an Info can be shown while an Error waits only by replacing a shown Error from its own source), and a new Error waits behind it.
- An Error from a waiting source takes that one's place in the wait; an Info from a waiting source drops the waiting Error and is then treated as new.
- A notice expires at exactly its duration (shown at 1.499 s, gone at 1.5 s), as `Session::notice` does today.

**Tests: 23 new, 2 amended, 5 removed.** The new files are in the repository but not yet referenced: `notices/tests.rs` (wired in by the module's `#[cfg(test)] mod tests;`) and `session/tests/notices.rs` (wired in with `mod notices;` in `session/tests.rs`, which the assistant adds with the amendments; the clock tests' scratch-folder helpers become `pub(super)` for it).
- **Showing and order (2):** an empty queue shows nothing; notices are shown oldest at the top, each with its source and kind.
- **Timing (4):** an Info is shown at 1.499 s and gone at 1.5 s; an Error at 4.999 s and 5 s; a timer starts at the first update that shows the notice, not at the push; each notice keeps its own timer and the rest keep their order as others expire.
- **The limit of three (8):**
  - a fourth Info removes the oldest Info;
  - a full queue makes room for an Info or an Error by removing the top-most Info;
  - the top-most Info goes even if it was replaced more recently;
  - an Info never removes an Error and never waits;
  - an Error never removes an Error but waits for a place;
  - a waiting Error takes the bottom place when one frees up, and its 5 s start then;
  - waiting Errors are shown in the order they arrived;
  - while an Error waits, a new Info is dropped and a new Error queues behind it.
- **Replacing by source (7):**
  - a notice from a shown source takes its place, removing nothing;
  - a replacement restarts the timer;
  - holding a volume key (30 steps) shows one notice, the latest;
  - a replacement takes the new kind and its duration, both ways;
  - a replacement in a full queue removes nothing;
  - an Error from a waiting source takes its place in the wait;
  - an Info from a waiting source drops the waiting Error.
- **The session's outbox (2):** a save of the wrong size is handed over once, as a Save Error, and nothing more after an update; a session with nothing to report hands over nothing.
- **Amended:**
  - `logging`: the two notice-level tests give a source.
  - `layout`: without the error row, the label-centring and row-centring tests check the button and the hint (each now also inside the window's height), and "the rows stack" becomes `the_hint_sits_one_gap_below_the_button`.
- **Removed** with the error row: `an_error_never_moves_the_button_or_the_hint`, `a_long_error_fits_above_the_button_in_every_window`, `a_cut_error_keeps_its_first_lines_and_ends_with_dots`, `an_error_that_fits_is_not_cut` and `a_cut_error_is_still_centred_on_its_text` (`Label::limited_to` has no other caller).

**Manual checklist after the implementation** (release):
1. Holding Ctrl+= in a game shows one notice at the bottom centre, counting up; it goes about 1.5 s after the key is released. The log has one line per step.
2. Start with a broken `settings.toml` and a game whose save is the wrong size (a copy, on the command line): both Errors are shown, stacked, for about 5 s from the first frame; each is logged once at error.
3. An Error differs from an Info by more than colour, in both themes.
4. With the menu open, Ctrl+= shows its notice above the menu and backdrop; the menu still works with keys, mouse and pad, and clicking the notice does nothing.
5. On the picker, opening a file that is not a ROM shows an Error notice and no error line; connecting a pad shows its Info notice (no longer discarded).
6. (user) Unplugging the audio device shows "audio device lost"; plugging it back replaces it in place with "audio device restored".
7. Ctrl+P shows PAUSED centred in the theme's colours; the menu opened over it is readable and usable; Ctrl+P again removes it. Opening the menu alone shows no PAUSED.
8. Fullscreen and (user) 150% display scale: notices stay at the bottom centre, and a long message (a load error with a long path) wraps at about 60% of the width.
9. The log has no egui warnings, and nothing is logged twice.

**Validation** (a throwaway reference in a scratch worktree on `b7320e9`, with its own build folder, 2026-12-16):
- **The reference passes all 23 new tests and the amended ones:** **1,146 passed with 104 ignored** in debug and release (1,128 − 5 + 23). fmt and strict Clippy are clean in both (the reference allows dead code, since it wires the queue into nothing).
- **29 of 29 deliberate breaks fail at least one test:**
  - **Limits and timing (7):** a limit of four or two; Info lasting 2 s; Error lasting 4 s; the kinds' durations swapped; expiring one tick late; timers starting at the queue's first update rather than the notice's.
  - **Replacing (4):** keeping the old timer; moving to the bottom; keeping the old kind; no replacement at all.
  - **Making room (9):** removing the newest Info; removing the oldest notice of any kind; an Info waiting; an Info removing an Error; an Error removing the oldest Error; waiting Errors shown last first, an update late, or one per update; new notices at the top.
  - **Waiting (5):** an Error from a waiting source queued again or sent to the back; an Info keeping its source's waiting Error; an Info removing an Info while an Error waits; a new Error jumping the wait.
  - **The outbox (4):** `take_notices` keeping them; the save error not handed over, from the Game source, or an Info.

## G1 result (2026-12-16, [#122](https://github.com/Lorithan/gameboy-emu/issues/122))

The user implemented G1 with hints on the queue's `push` (a ladder: same source, room, something waiting, make room) and a walkthrough of the egui drawing. Review rounds fixed: `shown` reading the clock (stamping moved to `update(now)`); `push`'s first version (replacements moved to the bottom, an Info could not replace an Error, no limit and no wait); an Info from a waiting Error's source returning instead of dropping the Error; "emulation stopped" logged twice; PAUSED's `RichText` never added to the `Ui`; the notices' wrap width passed in pixels rather than points; the old hand-drawn PAUSED and notice code left commented out.

**Checked:**
- fmt and strict Clippy clean in debug and release; **1,147 passed, 0 failed, 104 ignored** in debug and release (the reference's 1,146 plus one theme test for the red Errors); all twenty fixture scripts pass.
- **Manual checklist** (release; items 1-5, 7, 8 and 9 driven by the assistant with injected keys, a click and screenshots; 6, the pad in 4 and 5, and 150% in 8 by the user):
  1. ✅ Six Ctrl+= steps show one notice at the bottom centre; it is there 0.8 s after the last and gone at 2.0 s. One log line per step.
  2. ✅ A broken `settings.toml` and a save of the wrong size: both Errors stacked in arrival order, there at 1.5 s and 4.0 s, gone at 6.5 s; each logged once at error.
  3. ✅ Errors carry an "Error:" prefix and a red fill that differs from the Info fill in lightness, in both themes (screenshots).
  4. ✅ With the menu open, a volume notice draws over the backdrop; clicking it does nothing and the menu stays open; Down moves focus. (user) The mouse and pad work on the menu.
  5. ✅ On the picker, a file that is not a ROM gives an Error notice and no error line. (user) Connecting a pad shows its Info.
  6. ✅ (user) Unplugging the audio device shows "audio device lost"; plugging it back replaces it with "audio device restored".
  7. ✅ Ctrl+P shows PAUSED centred in the theme's colours; the menu opened over it is readable; Ctrl+P again removes it; the menu alone shows no PAUSED.
  8. ✅ Fullscreen (2560×1440): a long load error wraps at 1,536 px (60%) at the bottom centre. (user) The same at 150% display scale.
  9. ✅ Six launches: no egui lines, nothing logged twice, each ends with `exited normally`. The user's `settings.toml` was restored and compared.

**Outcomes and departures:**
- **`Notice` and the queue live in `notices.rs`**, with private fields and accessors; `Notice`, `NoticeKind` and `NoticeSource` are re-exported `pub` from the crate root (the frontend is a binary in practice, and `pub(crate)` made Clippy flag `NoticeKind` as used only by tests).
- **The queue is one `Vec<(Notice, Option<Instant>)>`**: the first three are shown, the rest are waiting Errors; the time is stamped by the first `update` that shows the notice.
- **Errors are red** (2026-12-16, the user's request; decision 8 left the look to the user). `theme::error_colors(dark)` gives a deep red fill with the lightest DMG text in light mode and a light red fill with the darkest DMG text in dark mode, so an Error stands apart from an Info in lightness as well as hue (4.70:1 and 5.38:1; the text is 4.70:1 and 5.38:1 on its fill). The user tried the reverse (dark red in dark mode) and returned to this after seeing it fail the lightness test at 1.28:1. A new test pins both floors.
- **Info boxes are as wide as the wrap width** (`vertical_centered` gives each frame the full width), and **PAUSED uses `.heading()`**, smaller than the 20 pt body text. Both are looks the user may tune later.
- **`Application::report_error` became `report_log_error`**, since it only ever carries the log file's failure.

**Known limits, accepted:**
- Replacement by source can hide a notice for good (it is still logged): changing games when the old game's save fails and the new game's save cannot be read shows only the second `Save` Error; a pad that fails to open has its Error replaced by another pad's "connected" Info.
- A comment in `Session::update` (session.rs, at the audio-restored notice) still names the removed `show_notice`.

**Next:** G2a, the settings menu ([#123](https://github.com/Lorithan/gameboy-emu/issues/123)), in the agreed order, unless the user takes G5 ([#136](https://github.com/Lorithan/gameboy-emu/issues/136)) first.

## G2a decisions (agreed 2026-12-16, [#123](https://github.com/Lorithan/gameboy-emu/issues/123))

The user accepted every proposal, and on decision 8 chose the hotkeys acting on the picker ("we should have been doing it from the start"). The user also asked for a window-scale option, added as G6 ([#137](https://github.com/Lorithan/gameboy-emu/issues/137)).

Found before proposing:
- The volume and mute hotkeys do nothing on the picker (A9's rule).
- `Settings` has `step_volume` and `toggle_mute`, which return the notice text, and the `fullscreen` and `theme` fields; `Application::toggle_fullscreen` saves and notifies on failure.
- An egui horizontal slider with focus takes Left and Right, and Up and Down still move focus, so the pad's D-pad (sent as arrow keys) adjusts it with no extra code.
- The theme is read only at launch. SDL 3.4 sends `SDL_EVENT_SYSTEM_THEME_CHANGED`; sdl3 0.22.1 has no variant for it, so it arrives as `Event::Unknown { type_: 264 }`.

1. **Scope:** volume, mute, fullscreen and theme. Remapping stays in G2b, the palette row comes with G5, the window scale with G6; "Open log folder" stays a later candidate.
2. **Where:** a **Settings** item in the menu: Resume, Settings, Back to picker, Quit in a game; Settings, Quit on the picker. It shows the settings page in the same box, with **Back** at the bottom. Escape and East go back one level, to the main menu with Settings focused; Guide closes the whole menu. Opening the page focuses its first control.
3. **Controls** ([amended](#g2a-amendment-fine-volume-a-number-box-and-pad-repeat-agreed-2026-12-17-123): steps of 1 and a number box): volume is a horizontal slider, 0-100 in steps of 5, shown as a percentage (Left and Right step by 5; the mouse drags it); Mute and Fullscreen are checkboxes; Theme is three buttons in a row (System, Light, Dark) with the current one highlighted, not a dropdown.
4. **One path:** the GUI returns a change value (volume, muted, fullscreen, theme), and `Application` applies it through the same code as the hotkeys. Moving the volume unmutes, as the hotkeys do.
5. **Saving:** each change is applied at once and saved once: on a click for checkboxes and theme buttons, on each keyboard or pad step, and when a mouse drag ends (the sound follows the drag live).
6. **Notices:** changes made in the menu give no Info notice, since the page shows the value; errors still do (fullscreen failing, settings not saved). Hotkeys keep their notices. A hotkey pressed while the page is open shows in its controls, since the page reads `Settings` every frame.
7. **Theme:** applied at once. With System, a Windows light or dark change while running is followed, through the SDL event above.
8. **The picker:** the settings page works there, and **the volume and mute hotkeys act on the picker too** (reversing A9's rule), with their notices and a save.
9. **Evidence:** pure tests of the `Settings` side (setting the volume clamps and rounds to steps of 5 and unmutes; mute and theme are set; a change and its hotkey leave `Settings` alike), of the page's back navigation if it is a small state type, and of the picker hotkeys; the look and the pad on a manual checklist.

**Out of G2a:** remapping (G2b), the palette (G5), the window scale (G6), hotkey rebinding (M8 decision 7).

**Next:** the G2a test contract.

## G2a test contract (agreed 2026-12-16, [#123](https://github.com/Lorithan/gameboy-emu/issues/123))

**Names the tests use:**
- `settings::SettingChange`, with `Volume(u8)`, `Muted(bool)`, `Fullscreen(bool)` and `Theme(Theme)`, `Copy` and `PartialEq`.
- `Settings::apply(&mut self, SettingChange)`: the one path for a change (decision 4). `Application` calls it after the window call for fullscreen, and after `Gui` takes the new theme.
- `MenuChoice::Setting { change: SettingChange, save: bool }`: `save` is false only while the volume slider is dragged (decision 5).
- `Gui::run` gains a last argument, `settings: &Settings`, which the page reads every frame (decision 6).
- `Gui::back(&mut self) -> bool`: goes back one page and says whether it did. On the main page it does nothing and says false, so `Application` closes the menu. `Route::Back` now calls it first.

**Pinned:**
- **The volume** is clamped to `MAX_VOLUME`, then rounded to the **nearest** step of 5 (2 gives 0, 3 gives 5, 98 gives 100), and unmutes. Each change touches only its own setting.
- **The main page:** Resume, Settings, Back to picker, Quit in a game; Settings, Quit on the picker. Opening and leaving the settings page give the application nothing.
- **The settings page,** top to bottom: the volume slider (focused on opening), Mute, Fullscreen, the System, Light and Dark buttons in one row, and Back. A key step on the slider, a checkbox and a theme button each give a change with `save: true`.
- **Going back** focuses Settings; reopening the menu starts on the main page with the first item focused.
- **Routing:** Escape gives `Route::Back` while the GUI is up (East and Start already do), and `Route::Menu` otherwise. `Event::Unknown` whose type is `SDL_EVENT_SYSTEM_THEME_CHANGED` gives `Route::App` in both states; any other unknown event is ignored.

**Tests** (20 new, 1 amended):
- `frontends/sdl/src/settings/tests/changes.rs` (7, committed, unwired: `mod changes;` goes in `settings/tests.rs`): the volume sets and unmutes, is clamped, rounds to the nearest 5; mute keeps the volume; each change touches only its own setting; a menu volume change and a mute change match the hotkeys' results.
- `frontends/sdl/src/gui/tests/menu.rs` (11, committed, unwired: `mod menu;` goes in `gui/tests.rs`). These drive egui itself, one key and one frame at a time: the main page on opening; Settings second in a game and first on the picker; the other items unchanged; going back focuses Settings; the Back item; reopening starts on the main page; the slider focused and a step saved; each checkbox gives the opposite value; each theme button gives its theme. The helper clears each frame's `textures_delta`, since there is no painter.
- `routing/tests.rs`, applied at wiring: `escape_toggles_the_menu_in_both_states` becomes `escape_opens_the_menu_and_goes_back_while_it_is_up`; new `the_system_theme_event_goes_to_the_application_in_both_states` and `other_unknown_events_are_ignored`.

**Not unit-tested** (in `Application`, which needs SDL): the hotkeys acting on the picker, the fullscreen window call, applying the theme, following the system theme, saving once per change, and no Info notices from the menu. These are on the checklist.

**Manual checklist after the implementation** (release; the user's `settings.toml` backed up and restored):
1. Escape in a game shows Resume, Settings, Back to picker, Quit; on the picker, Settings and Quit. Settings opens the page with the slider focused, showing the current volume.
2. Left and Right (keys, D-pad, stick) step the volume by 5; the sound follows; `settings.toml` changes with each step; no notice.
3. Dragging the slider with the mouse moves the volume live, and `settings.toml` is written once, when the button is released. (Corrected 2026-12-18: this said the sound changes live, which cannot be heard, since the menu pauses emulation.)
4. Mute and Fullscreen work with the mouse, keys and pad; fullscreen switches at once and the page stays usable.
5. The theme buttons switch the theme at once, the current one highlighted, and it is saved. With System, switching Windows between light and dark while running follows it.
6. Escape or East on the page goes back to the main menu with Settings focused; again closes the menu; Guide closes it from the page.
7. On the picker, Ctrl+= / Ctrl+- and Ctrl+M show their notices and are saved. With the page open, a hotkey's change shows in the controls.
8. A read-only `settings.toml`: a change on the page gives one "could not save settings" Error.
9. The log has no egui warnings, and nothing is logged twice.

**Validation** (a throwaway reference in a scratch worktree on `4a60069`, with its own build folder, 2026-12-16):
- **The reference passes all 20 new tests and the amended one:** **1,167 passed with 104 ignored** in debug and release (1,147 + 20). fmt and strict Clippy are clean in both. The new tests passed 10 runs in debug and 5 in release.
- **27 of 27 deliberate breaks fail at least one test:**
  - **`apply` (9):** no clamp; no rounding; rounding down; a volume keeping mute; mute zeroing the volume; mute inverted; fullscreen ignored; theme ignored; a theme change touching fullscreen (first survived, because the test started windowed; it now starts in fullscreen).
  - **Routing (3):** Escape still toggling while the GUI is up; the theme event ignored; every unknown event sent to the application.
  - **The pages (7):** no Settings item in a game; Settings after Back to picker; `back` saying false; going back focusing nothing; reopening keeping the page; the page opening unfocused; Opening the page reported as a choice.
  - **The controls (8):** the Back item doing nothing; a slider step not saved; a slider step of 1; mute giving its old value; Mute and Fullscreen swapped; the theme buttons reordered; a theme button not saved; the slider reporting a change every frame.

**Agreed by the user on 2026-12-16,** then amended the same day (below).

## G2a amendment: fine volume, a number box and pad repeat (agreed 2026-12-17, [#123](https://github.com/Lorithan/gameboy-emu/issues/123))

The user asked for a slider in steps of 1, a number box for typing a volume, and, since a pad has no key repeat, repeats for a held D-pad or stick direction in G2a.

**Decisions** (the user's choices on 2026-12-16):
- **3, amended:** the slider steps by 1, for keys, D-pad, stick and mouse alike. A number box beside it shows the volume as a percentage and takes a typed volume. The hotkeys keep stepping to multiples of 5 (a volume of 37 steps to 40 or 35).
- **5, amended:** a typed volume is saved once, on Enter or on leaving the box. Escape (or East) while typing cancels the edit and stays on the page.
- **10, new: pad repeat.** A held D-pad or stick direction repeats in the GUI after 500 ms, then 30 times a second, like Windows' keyboard defaults. Releasing it, pressing another direction (which starts its own delay), or closing the menu stops it. Face buttons never repeat. Keyboard keys keep SDL's own repeat, which already reaches egui.
- **11, new: text input.** While the GUI is up, SDL's text events reach egui. SDL text input is on only while a text field has focus. Backspace, Delete, Home and End reach egui.

**Found while building the reference** (hints, not requirements):
- egui's `Context::egui_wants_keyboard_input` is true whenever any widget has focus; `text_edit_focused` says whether a text field has it.
- On Escape, egui clears the focus, and a `DragValue` whose edit loses focus with Escape pressed discards the typed text. So `back` can cancel an edit by giving egui an Escape key.
- A `Slider`'s own value box is awkward: in the frame the box gains or loses focus, the slider returns the box's `Response`, so `request_focus` on it focuses the box. A separate `DragValue` beside a `show_value(false)` slider avoids this. `update_while_editing(false)` keeps typed text from changing the volume until it is committed.
- egui's directional focus takes Up from Mute into the box (it is nearer than the slider), and a focused `DragValue` takes Up and Down to nudge its value, so a pad could be stuck there. The box has to refuse focus that arrives other than from the slider (Tab) or a click.
- The event loop waits up to 50 ms, too long for 30 repeats a second: ask egui for a repaint when the next repeat is due.
- `ui.data_mut` holds egui's memory lock, so calling `response.has_focus()` inside it deadlocks.

**Names the new tests use:**
- `repeat::KeyRepeat` (a new frontend module, `crate::repeat`): `new()`, `press(key: egui::Key, now: Instant)`, `release(key)`, `clear()`, `due(now) -> Option<egui::Key>` (at most one repeat a call) and `next_due() -> Option<Instant>`; the constants `REPEAT_DELAY` and `REPEAT_INTERVAL`. `Gui` keeps one, feeds it the pad's and stick's presses and releases, sends each due repeat to egui as a key press with `repeat: true`, and clears it when the menu closes.
- `Event::TextInput` gives `Route::Gui` while the GUI is up, and is ignored otherwise.
- The number box needs no new names; the tests reach it with Tab from the slider.

**Pinned, replacing the volume rules above:**
- **The volume** is clamped to `MAX_VOLUME` and otherwise kept exactly; it unmutes.
- **The slider** steps by 1 (50 gives 51 or 49; 99 gives 100). Up from Mute returns to the slider.
- **The box:** Tab from the slider focuses it with its text selected. A typed volume gives one change with `save: true` on Enter or on leaving the box, and nothing while typing; above 100 gives 100. `Gui::back` while typing cancels the edit and returns true; the volume and the page are unchanged. Text that is not a number, or no text, gives nothing. Backspace, Delete, Home and End edit the text.
- **Repeat:** the first repeat comes `REPEAT_DELAY` (500 ms) after the press, then one every `REPEAT_INTERVAL` (1/30 s), each measured from when the last was due, so the rate does not depend on the frame rate. After a stall the next comes one interval later, not in a burst. Releasing the held direction or `clear` stops it; releasing another key does not. Pressing a direction, even the held one, starts the delay again. Only the four arrow keys repeat.

**Tests** (now 41 new and 1 amended):
- `settings/tests/changes.rs` (7): the rounding test becomes `a_volume_change_keeps_any_volume_up_to_the_maximum`.
- `gui/tests/menu.rs` (18): the slider-step cases move to steps of 1, and 7 are new: `up_from_mute_returns_to_the_slider`, `a_typed_volume_is_saved_once_on_enter`, `a_typed_volume_above_the_maximum_gives_the_maximum`, `leaving_the_box_saves_the_typed_volume`, `escape_while_typing_cancels_the_edit_and_stays_on_the_page`, `text_that_is_not_a_number_saves_nothing`, `backspace_delete_home_and_end_edit_the_typed_volume`.
- `repeat/tests.rs` (13, committed, unwired: `repeat.rs` ends with `#[cfg(test)] mod tests;`): the delay and rate, nothing before a press, the first repeat, one per interval, the rate at frame times of 1-25 ms, a stall, releasing, releasing another key, `clear`, another direction, the same direction again, other keys, and `next_due`.
- `routing/tests.rs`, applied at wiring: also `text_goes_to_the_gui_only_while_it_is_up`.

**Not unit-tested** (on the checklist): `Gui`'s use of `KeyRepeat`, which reads the clock; turning SDL text input on and off; the repaint timing; a mouse click into the box.

**Checklist changes:**
- Item 2 becomes: Left and Right (keys, D-pad, stick) step the volume by 1; holding any of them repeats after half a second, about 30 a second, and stops on release; the sound follows and each step is saved, with no notice. Holding Down on the pad also moves through the menu items.
- 10. The number box: clicking it or Tab from the slider selects its text; typing a volume and pressing Enter, or clicking away, sets and saves it once; above 100 gives 100; Escape or East while typing restores the old value and stays on the page; Up from Mute and Down from the slider never enter it; dragging the box saves once, on release.
- 11. Holding a D-pad direction while closing the menu with Guide: reopening it, nothing repeats. Typing letters in a game after using the box does nothing unexpected.

**Validation** (the same scratch worktree, 2026-12-16):
- **The reference passes all 41 new tests and the amended one: 1,188 passed with 104 ignored** in debug and release (1,167 + 21). fmt and strict Clippy are clean in both. The menu, repeat, routing and settings tests passed 10 runs in debug and 5 in release.
- **51 of 51 deliberate breaks fail at least one test:** the 20 earlier breaks that still apply, and 31 new:
  - **The volume (5):** no clamp; rounding to 5; a volume keeping mute; a volume change not saved; a slider step of 5.
  - **The box (11):** the slider reporting every frame; Up from Mute entering the box; the box unreachable; saving while typing; the box not clamped; Escape leaving mid-edit; Escape not cancelling; text dropped by `Gui`; no Backspace, Delete, Home or End (4).
  - **Routing (2):** text not routed; text routed with the GUI down.
  - **Repeat (12):** a 400 ms delay; 20 a second; the rate following the frames; bursts after a stall; repeating one frame early; any release stopping it; releases ignored; `clear` ignored; the same press not restarting; a new direction keeping the old timing; every key repeating; `next_due` unknown.
  - **Retired** with the rounding: "no rounding", "rounds down" and "a slider step of 1".

**Agreed by the user on 2026-12-17.** Next: the user implements G2a. At review the assistant wires `mod changes;`, `mod menu;`, the routing test changes; `repeat.rs` carries its own `mod tests;`.

## G2a result (2026-12-18, [#123](https://github.com/Lorithan/gameboy-emu/issues/123))

The user implemented G2a with the amendment, asking for help along the way: `Gui::menu` became `Option<Page>`; the assistant wrote the settings page's layout and focus guard at the user's request, fixed its looks (a fixed width, the slider lined up with the box, a visible rail in the dark theme, readable focused labels), added a 3 px focus ring and restructured `theme::visuals` into two tables (its output unchanged apart from the ring). Review rounds fixed: `KeyRepeat` assigning to a copy, firing one frame late, drifting with the frame rate, bursting after a stall and repeating any key; the stick not feeding the repeat; closing the menu not clearing it; the repaint request made after the pass, where egui drops it; going back focusing Resume rather than Settings; SDL text input never started; a failed fullscreen switch still recorded and saved, and the hotkey keeping its own copy of the window call.

**Checked:**
- fmt and strict Clippy clean in debug and release; **1,189 passed, 0 failed, 104 ignored** in debug and release (the reference's 1,188 plus the focus-ring theme test); the menu, repeat, routing and settings tests passed 5 further debug runs; all twenty fixture scripts pass.
- **Manual checklist** (release; the assistant drove keys and the mouse with screenshots and a watcher counting saves; the pad, the hold repeat and the Windows theme by the user). The user's `settings.toml` was backed up and restored byte for byte.
  1. ✅ The main page in a game and on the picker; Settings opens on the slider at the current volume.
  2. ✅ Left and Right step by 1, one save each, no notice. (user) Holding a key, the D-pad or the stick repeats after half a second, fast, and stops on release; holding Down on the pad moves through the items.
  3. ✅ A drag from 100 to 34 is saved once, on release. The checklist also asked to hear the sound change during the drag, which cannot be done: the menu pauses emulation, so nothing plays while the slider is visible (the item is corrected above).
  4. ✅ Mute and Fullscreen with Space and with clicks, one save each; fullscreen switches at once and the page stays usable. (user) With South.
  5. ✅ Each theme button, by click and by keys, switches at once, is highlighted and saved. (user) With System, switching Windows between light and dark is followed.
  6. ✅ Escape on the page and the Back button return to the main page with Settings focused; Escape again closes the menu. (user) East the same; Guide closes the menu from the page.
  7. ✅ On the picker Ctrl+-, Ctrl+= and Ctrl+M show their notices and are saved; with the page open Ctrl+- moves the slider and the box to 95%.
  8. ✅ A read-only `settings.toml`: each of two changes gives one "could not save settings: Access is denied" Error.
  9. ✅ No egui lines and nothing logged twice; the only notices come from the hotkeys.
  10. ✅ Tab selects the box's text; typed digits save nothing until Enter, then once; 150 gives 100; Escape while typing keeps the old value and the page; Up from Mute and Down from the slider never enter the box; a click in, typing and clicking away saves once; dragging the box saves once; letters are ignored. (user) East while typing restores the old value and stays on the page.
  11. ✅ Letters typed in a game after using the box only drive the game. (user) A D-pad direction held while closing with Guide does not repeat on reopening.

**Outcomes and departures:**
- **The page uses a separate `DragValue`** beside a `Slider` with `show_value(false)`: the slider's own value box shares its focus, so focus could not be given to the slider alone.
- **A focus guard keeps egui's arrow navigation out of the box** (a focused box keeps Up and Down); it may be entered only from the slider or by a click, remembered across frames in egui's temporary data.
- **`Gui` asks for focus with `Option<Focus>`** (`First` or `Settings`) for one frame, in place of the `focus_first` flag.
- **`KeyRepeat` stores when the next repeat is due**; after a stall it counts from now.
- **Focused widgets show a 3 px ring** (`FOCUS_RING_WIDTH`), at least 3:1 against the window in both themes; a focused checkbox keeps its resting fill and a focused slider handle is hollow.
- **The menu box is 280 points wide on both pages.**

**Known limits, accepted:**
- A click that lands on no widget clears egui's focus and the guard returns it to the slider (the first item on the main page).
- The volume cannot be heard while it is changed in the menu, since the menu pauses the game.

**Next:** G3, the library ([#124](https://github.com/Lorithan/gameboy-emu/issues/124)), in the agreed order, unless the user takes G6 ([#137](https://github.com/Lorithan/gameboy-emu/issues/137)) or G5 ([#136](https://github.com/Lorithan/gameboy-emu/issues/136)) first.

## G5 decisions (agreed 2026-12-18, [#136](https://github.com/Lorithan/gameboy-emu/issues/136))

A player asked for the original Game Boy's green screen. Today the game image is always grey: `display::shade_rgba` maps the four shades to white, #AAAAAA, #555555 and black, and the GUI's theme already uses the four DMG greens.

1. **Scope:** a choice between two palettes for the game image, grey and green, in `settings.toml` and on the settings page. Only the game image and the bars around it change. The GUI, the picker and the PAUSED label keep the theme.
2. **The key:** `palette = "grey" | "green"`, default `"grey"`, so the game looks as it does in 0.1.0 until the player chooses. `"gray"` is also accepted when read and is written back as `"grey"`. An unknown value gives `"grey"` with a notice naming it (`palette: "blue" is not "grey" or "green"; using "grey"`) and keeps the other settings, as the theme key does.
3. **The greens:** the GUI's four, lightest first: #9BBC0F, #8BAC0F, #306230, #0F380F. The grey palette keeps its current values.
4. **One definition of the greens:** `display` owns both palettes' colours. `theme` builds its `DMG` table from the green ones, so the GUI and the game can't drift apart. The theme's colours stay exactly as they are; the existing theme tests pin them.
5. **Who owns what:**
   - `settings`: an `enum Palette { Grey, Green }`, as `Theme` is (`Copy`, `PartialEq`, `Debug`, `Default` = `Grey`, written lower-case), the `Settings::palette` field, and a `SettingChange::Palette` applied through `Settings::apply`.
   - `display`: the colour of a shade in a palette, and writing a frame through a palette.
   - `Session`: writes the frame with the palette it is given.
   - `Application`: hands `settings.palette` to the session and uses the palette for the bars.
6. **Changing it while paused:** the menu pauses the game, so no new frame arrives to show the change. The session therefore rewrites the image when the palette differs from the one it last wrote, as well as when a new frame completes. The change shows at once, behind the menu.
7. **The bars:** the clear colour around the game image is the palette's darkest shade: black for grey (as now) and #0F380F for green.
8. **The settings page:** a "Palette" label and two buttons in a row, Grey and Green, below Theme and above Back. They look and behave like the theme buttons: the current one highlighted, a change applied at once and saved once, no notice.
9. **No hotkey.** The palette is changed rarely, and M8 decision 7 keeps the hotkeys fixed.
10. **Game Boy Color, if it comes:** the palette applies only to original Game Boy games; colour games bring their own colours. Colourising original games as the Color does would be a later palette option. It needs the core to report each pixel's layer, which `Frame` does not today.

**Out of G5:** more palettes (Pocket, custom colours), a palette per game, colourising by layer (background, window, sprites), and a hotkey.

**Evidence (proposed):** pure tests of:
- each shade's colour in both palettes;
- a frame with all four shades written through each palette;
- the theme still giving its current colours from the shared greens;
- the key: the default, also when missing; each value; `"gray"`; the round trip; an unknown value;
- `apply` with a palette change;
- the page: each palette button gives its palette and is saved, and the buttons' place in the focus order.

A manual check covers both palettes in a game, switching behind the open menu, the bars in a wide window, the setting surviving a restart, and the unknown-value notice.

**Agreed by the user on 2026-12-18,** with decision 10 added at their question about Game Boy Color. Next: the assistant writes the G5 test contract.

## G5 test contract (agreed 2026-12-18, [#136](https://github.com/Lorithan/gameboy-emu/issues/136))

**Names the tests pin:**
- `settings::Palette { Grey, Green }`: `Copy`, `PartialEq`, `Debug`, `Default` = `Grey`, written lower-case, `"gray"` read as `Grey`. Also the `Settings::palette` field and `SettingChange::Palette(Palette)`.
- `display::shade_rgba(palette: Palette, shade: Shade) -> [u8; 4]` and `display::write_rgba32(frame: &Frame, palette: Palette, out: &mut [u8; RGBA_LEN])`. Both gain a palette argument.
- `theme::DMG` keeps its name and order, darkest first.
- `Session::take_frame(&mut self, palette: Palette, out: &mut [u8; RGBA_LEN]) -> bool`.

**Hints:**
- serde can accept a second spelling for a variant, and the theme key's parsing is the model for the notice.
- A `const` table can be built from another `const` table through a `const fn`.
- The session already remembers which frame it last wrote; the palette it last wrote can sit beside that.
- The bars' colour is a shade like any other.

**Behaviour pinned:**
- Grey keeps 0.1.0's colours. Green is #9BBC0F, #8BAC0F, #306230 and #0F380F from White to Black. Both are opaque.
- Writing a frame through a palette gives each pixel its shade's colour in that palette, and replaces every pixel of the buffer.
- The theme's `DMG` equals the game's greens, darkest first.
- The key:
  - the default is grey, also when the key is missing;
  - `"grey"`, `"green"` and `"gray"` are read;
  - it round-trips and is written by name, and `"gray"` is written back as `"grey"`;
  - an unknown value gives grey with a notice naming the key and the value, and keeps volume, mute, fullscreen and theme;
  - an unknown palette and an unknown theme are both named.
- `apply` with a palette change sets the palette and nothing else.
- `take_frame` writes the first frame in the palette given. It doesn't write the same frame in the same palette again, and leaves the buffer untouched. While paused, a new palette rewrites the same frame, and so does a change back.
- The page: below the theme buttons, Grey then Green in a row, then Back. Each palette button gives its palette and is saved, also when it is the current one. Up from Grey reaches the theme row's first button.

**Tests** (17 new, 3 amended; committed unwired):
- `display/tests/palette.rs` (4): green lightest first, grey unchanged, a frame through each palette, a second palette replacing every pixel.
- `theme/tests/greens.rs` (1): the theme's greens are the game's.
- `settings/tests/palette.rs` (7): the default, each value, the round trip, `"gray"` written back, an unknown value, an unknown palette and theme together, `apply`.
- `session/tests/palette.rs` (3): the first frame in each palette, no rewrite of the same frame and palette, a new palette rewriting while paused.
- `gui/tests/menu/palette.rs` (2): each palette button, and the row's place between the theme row and Back.

**Applied at wiring:**
- The `mod` lines in `display/tests.rs`, `theme/tests.rs`, `settings/tests.rs`, `session/tests.rs` and `gui/tests/menu.rs`.
- Three amended tests:
  - `display/tests.rs`: its three tests that call `shade_rgba` or `write_rgba32` pass `Palette::Grey`;
  - `menu.rs`: `the_back_item_returns_to_the_main_page` reaches Back with five Downs instead of four.

**Not unit-tested** (on the checklist): the bars' colour, `Application` applying a change, how the page looks, and the picker and the PAUSED label being unchanged.

**Manual checklist after the implementation** (release; the user's `settings.toml` backed up and restored):
1. With no `palette` key, a game is grey as in 0.1.0, with black bars.
2. On the settings page, Green turns the game green behind the open menu at once, and the bars #0F380F. Grey turns it back. Each is saved, with no notice.
3. After a restart the palette is kept; `palette = "gray"` in the file gives grey and is written back as `"grey"` on the next save.
4. `palette = "blue"` gives grey and a notice naming it; the other settings are kept.
5. The picker, the menu and PAUSED look the same in either palette, in both themes.
6. The page's Palette row works with the mouse, the keys and the pad, and the page keeps its width.
7. The log has no egui warnings and nothing twice.

**Validation** (a throwaway reference in a scratch worktree on `fb760e5`, with its own build folder, 2026-12-18):
- **The reference passes all 17 new tests and the 3 amended ones: 1,206 passed with 104 ignored** in debug and release (1,189 + 17). fmt and strict Clippy are clean in both. The new and menu tests passed 5 more runs in debug and 1 in release.
- **30 of 30 deliberate breaks fail at least one test:**
  - **The key and `apply` (12):** the default green, in the enum or in `Settings::default`; a missing key giving green; no `"gray"`; grey written as `"gray"`; an unknown value giving green; no notice; a notice without the value; the palette notice replacing the theme's; `apply` ignoring the palette; `apply` touching the theme; the palette never written.
  - **The colours (7):** two greens swapped; a green one off; a grey changed; green not opaque; the palettes swapped; `write_rgba32` ignoring the palette; one pixel left grey.
  - **The theme (2):** its own greens, one off; the greens taken lightest first.
  - **The session (4):** a palette change not rewriting; writing every call; the palette not remembered; the session always writing grey.
  - **The page (5):** no palette row; the buttons swapped; a button not saved; the current palette giving nothing; a palette button giving a theme change.

**Agreed by the user on 2026-12-18.** Next: the user implements G5. At review the assistant applies the wiring and the three amended tests.

## G5 amendment: notices stand apart from a green game (agreed 2026-12-18, [#136](https://github.com/Lorithan/gameboy-emu/issues/136))

At review, the user found that the menu and the notices blend into a game drawn in green. Screenshots showed the menu box is still clear, because the backdrop dims the game and the box has a shadow. Notices have neither. A light-theme Info notice is filled with #9BBC0F, the game's lightest shade, so only its thin outline marks it. A dark-theme notice sinks the same way into a dark scene. The user chose a thicker outline and a shadow.

- **11, new: notices stand apart.** Every notice has a 3-point outline and the theme's popup shadow, as the menu box has. An Info notice keeps the window's fill and text. Its outline is the DMG shade at the other end: the darkest in the light theme, the lightest in the dark theme. An Error keeps its colours, with its outline at the new width. Each outline is at least 3:1 against its fill, so the fill or the outline contrasts with whatever the game shows. The menu box is unchanged.

**Names:** `theme::info_colors(dark: bool) -> (Color32, Color32, Color32)` (fill, text, outline), as `theme::error_colors` gives for an Error, and `gui::notice_style` taking its colours from the two.

**Tests** (5 new, committed unwired):
- `theme/tests/notices.rs` (3), wired with `mod notices;` at the end of `theme/tests.rs`: the Info fill and text are the window's; the Info outline is the other end's shade; every outline is at least 3:1 against its fill.
- `gui/tests/notice_frame.rs` (2), wired with `mod notice_frame;` at the end of `gui/tests.rs`: each frame's fill, outline and text come from the theme; each has an outline at least 2.5 points wide and the popup shadow.

**Checklist addition:** 8. In green, an Info and an Error notice over light and dark parts of a game stand apart, in both themes.

**Validation** (the same scratch worktree, 2026-12-18):
- **1,211 passed with 104 ignored** in debug and release (1,206 + 5). fmt and strict Clippy are clean in both.
- **9 of 9 deliberate breaks fail at least one test:**
  - an Info outline equal to its fill;
  - the dark Info outline left as the old window border;
  - a changed Info fill;
  - a changed Info text colour;
  - the old 2-point width;
  - no shadow;
  - the outline drawn in the fill colour;
  - Info taking the Error colours;
  - an Error outline equal to its fill.

**Agreed by the user on 2026-12-18,** when they chose this fix. Next: the user implements it alongside G5.

## G5 result (2026-12-18, [#136](https://github.com/Lorithan/gameboy-emu/issues/136))

The user implemented G5 and the amendment, with hints on building `DMG` in a `const` (a `const fn` taking one colour, since `array::map` isn't `const`) and on redrawing after a palette change. Review rounds fixed:
- a saved palette that could not be read back: `toml::Value::to_string` keeps a string's quotes, so every saved file reloaded with a notice and green was never read;
- "pallete" in the notice;
- no redraw on a palette change while paused;
- black bars in green;
- the greens defined twice;
- the Palette buttons sized for three;
- the dark Info outline left as the old window border, and the outline at the old width.

The user first used a different argument order and then switched to the contract's.

**Checked:**
- fmt and strict Clippy clean in debug and release; **1,211 passed, 0 failed, 104 ignored** in debug and release (the reference's count); all twenty fixture scripts pass.
- **Manual checklist** (release; the assistant drove keys and the mouse, took screenshots, sampled pixels and counted saves with a watcher; the user checked the pad). The user's `settings.toml` was backed up and restored byte for byte.
  1. ✅ With no key, the game is grey and the bars are #000000; nothing is written.
  2. ✅ Green behind the open menu recolours the game at once, and the bars become #0F380F; Grey turns it back. Each is saved once, with no notice.
  3. ✅ Green survives a restart. `"gray"` is read as grey and written back as `"grey"`.
  4. ✅ `"blue"` gives grey and an Error notice naming it, logged once.
  5. ✅ The picker, the menu and PAUSED are unchanged in green, in both themes.
  6. ✅ The Palette row works with the keys and the mouse, one save each; Back works. (user) With the pad.
  7. ✅ No egui lines or warnings.
  8. ✅ In green, Info and Error notices stand apart in both themes: a 3-point outline at the other end's shade and the popup shadow.

**Outcomes and departures:**
- **`display` holds `GREYS` and `GREENS`** as `[[u8; 4]; 4]`, lightest first. `theme` builds `DMG` from `GREENS` through a `const fn`.
- **`NOTICE_OUTLINE_WIDTH` (3.0) is private to `gui`,** its only user; the contract pinned only a width of at least 2.5.
- **`Session` remembers `last_palette`** beside `last_frame`.

**Known limits, accepted:**
- `notice_style` builds the same `Stroke` in both arms of its `match`.
- The menu box is unchanged in green: the backdrop and its shadow keep it apart.

**Next:** G3, the library ([#124](https://github.com/Lorithan/gameboy-emu/issues/124)), in the agreed order, unless the user takes G6 ([#137](https://github.com/Lorithan/gameboy-emu/issues/137)) first.

## G6 decisions (agreed 2026-12-18, [#137](https://github.com/Lorithan/gameboy-emu/issues/137))

The window always opens at 640×576, four times the Game Boy's 160×144. A window resized by hand letterboxes the game, because the image is drawn at the largest whole scale that fits (F2). G6 lets the player pick a whole multiple, so the window is sharp with no bars, in one step. It reverses M8 decision 2's exclusion of scale options for the window size only.

1. **Scope:** a `scale` key in `settings.toml` and a "Window size" row on the settings page. It sets the windowed size at launch and at once when chosen, on the picker and in a game. Fullscreen, the game's drawing and the GUI's size are unchanged.
2. **The key:** `scale = 2` to `10`, a whole number, default `4`, so the window opens as it does today. Anything else gives 4 with a notice naming it, and keeps the other settings. 1× is not offered: 160×144 is too small for the menu.
3. **What a scale means:** the window's drawable area, not counting the title bar and borders, is exactly 160·n × 144·n **pixels**. Pixels rather than points keep the image sharp at any display scale. The size is requested through SDL, allowing for the window's pixel density. Before the test contract, a short trial at 100% and 150% display scale confirms what `set_size` takes on Windows; if it differs from this, the decision is updated.
4. **What fits:** a scale fits when the drawable area plus the window's borders fits inside the usable bounds (the taskbar left out) of the display the window is on. The largest that fits is a pure function of those bounds, the borders, the pixel density and the 10× ceiling.
5. **A saved scale that no longer fits** (a smaller display, a higher display scale): the window opens at the largest scale that fits, without a notice. The setting is kept, so the window is restored on a display where it fits. Below 2× there is nothing to choose; the window opens at 2× anyway, and SDL keeps it on screen as best it can.
6. **The row:** "Window size", then one button per scale from 2× to the largest that fits, labelled "2×", "3×" and so on, wrapping onto a second line if needed. They work like the theme and palette buttons: the scale in use is highlighted, and a change is applied at once and saved once, with no notice. The row sits between Palette and Back.
7. **Applying a scale:** the window takes the new size and is centred again on its display, so growing it doesn't push it off screen. While fullscreen, choosing a scale saves it, and it takes effect on leaving fullscreen.
8. **Leaving fullscreen** returns the window to the size of the current scale, not to whatever size it had before.
9. **Resizing by hand** stays allowed and doesn't change the setting. While the window isn't at a whole scale, no button is highlighted. The next launch or choice returns it to a whole scale. There is no "custom" entry.
10. **Moving to another display or changing the display scale** doesn't resize the window. The row's choices follow the display the window is on now.
11. **No hotkey,** as M8 decision 7 keeps the hotkeys fixed.

**Out of G6:** 1×; non-integer sizes; remembering the window's position; snapping to a whole scale while resizing by hand; a scale for fullscreen (it always fills the display, drawn at the largest whole scale).

**Evidence (proposed):** pure tests of:
- the largest scale that fits, given usable bounds, borders, pixel density and the ceiling, including bounds below 2×;
- the scales offered;
- the window size requested for a scale and a pixel density;
- the key: the default, also when missing; each of 2 to 10; out of range, not a whole number, not a number; the round trip;
- `apply` with a scale change;
- the page row: each button gives its scale and is saved, the row's place, and the highlighted scale.

A manual check at 100% and 150% display scale covers:
- the window's drawable size in pixels;
- no bars;
- centring;
- leaving fullscreen;
- a hand resize;
- a saved scale too large for the display.

**Agreed by the user on 2026-12-18,** as proposed. Next: the display-scale trial (decision 3), then the test contract.

### G6 display-scale trial (2026-12-19)

**The setup:**
- A throwaway SDL example in a scratch worktree at `5267dbb`, with nothing added to the repository.
- It builds the window exactly as the emulator does: 640×576, centred, resizable, without the high-pixel-density flag.
- It reports the window's size, size in pixels, pixel density and display scale, the borders, and the display's usable bounds, bounds and content scale. It reports them after building the window, after `set_size(320, 288)` and after `set_size(1120, 1008)`.
- The machine is Windows 11 with a 2560×1440 display.

| | 100% | 150% |
|---|---|---|
| Size against size in pixels, at all three sizes | equal | equal |
| Pixel density | 1 | 1 |
| Display scale and content scale | 1.0 | 1.5 |
| Borders (top, left, bottom, right) | 31, 8, 8, 8 | 45, 11, 11, 11 |
| Usable bounds | 2560×1392 | 2560×1368 |
| Display bounds | 2560×1440 | 2560×1440 |
| Largest scale that fits | 9× (1353 ÷ 144) | 9× (1312 ÷ 144) |

**Findings:**
- On Windows, SDL's window sizes, borders and display bounds are all in physical pixels at either display scale.
- `set_size(w, h)` gives a drawable area of exactly w×h pixels, so 160n×144n gives a sharp n× image at 150% too. The display scale only shows up in `display_scale()`, which already sizes the GUI (F5).
- The density stays 1 because the window is not created high-density.

**Decision 3 stands.** The requested size is the pixel size divided by the pixel density. On Windows the density is 1; the division covers platforms where it isn't. The pure tests use density 1 for the measured case and 2 for the general one.


## G6 test contract (agreed 2026-12-19, [#137](https://github.com/Lorithan/gameboy-emu/issues/137))

**Names the tests pin:**
- A new module, `scale` (`frontends/sdl/src/scale.rs`), with three pure functions:
  - `largest_scale(usable: (u32, u32), borders: (u16, u16, u16, u16), density: f32) -> u8`: the usable bounds' width and height, the borders in SDL's order (top, left, bottom, right), and the pixel density. It gives the largest scale whose drawable area fits, from 2 to 10.
  - `window_size(scale: u8, density: f32) -> (u32, u32)`: the size to ask SDL for, rounded to the nearest whole unit.
  - `current_scale(pixels: (u32, u32), fullscreen: bool, saved: u8) -> Option<u8>`: the scale to highlight, given the drawable size in pixels.
- `Settings::scale: u8` and `SettingChange::Scale(u8)`.
- `Gui::set_largest_scale(&mut self, largest: u8)`. The application calls it whenever the largest scale may change; the row offers 2× up to that.

**One rule this contract adds, for agreement:** while fullscreen, the saved scale is highlighted. Decision 9 says nothing is highlighted when the window isn't at a whole scale, which would include fullscreen. But decision 7 lets the player pick a scale while fullscreen, and without a highlight they couldn't see which one they picked.

**Hints:**
- The theme key's parsing is the model for the notice; `toml::Value` can say whether it holds an integer.
- Work in pixels: the room inside the borders, times the density, divided by 160 and by 144, then round down.
- `Gui::run` is already given the drawable size in pixels.
- egui can lay out buttons that wrap onto further lines.
- SDL gives the usable bounds through the window's display, and the borders through the window; the borders are only known once the window is shown.

**Behaviour pinned:**
- The largest scale:
  - the trial's machine fits 9× at 100% and at 150%;
  - each border counts, to the pixel, in width and in height;
  - the result is never above 10 or below 2;
  - the density counts.
- The size asked for is 160n × 144n divided by the density, at densities 1, 2 and 1.5.
- `current_scale`:
  - a window exactly at 2× to 10× is at that scale;
  - any other size is at none: one pixel off, wrong proportions, 1×, 11×, a display's size;
  - while fullscreen, it is the saved scale.
- The key:
  - the default is 4, also when the key is missing;
  - 2 to 10 are each read;
  - the value is written as a number and round-trips;
  - 1, 11, 0, −3, 300, 4.5, `"big"`, `"7"` and `true` each give 4 with a notice naming the key and the value, and keep volume, mute, fullscreen, theme and palette;
  - an invalid scale and an invalid palette are both named.
- `apply` with a scale change sets the scale and nothing else.
- The page:
  - below the palette row, one button per scale from 2× to the largest, then Back;
  - Tab steps through them in order, also when they wrap, which is covered at 9× and 10×;
  - each button gives its scale and is saved, also when it is the saved one or the window's current one;
  - Down from either palette button lands in the row;
  - Up from any scale button reaches the palette row;
  - Down from any scale button reaches Back.

  Which button Down from a wide palette button lands on depends on the buttons' widths, so that isn't pinned.

**Tests** (18 new, 3 amended; committed unwired):
- `scale/tests.rs` (9), wired with `#[cfg(test)] mod tests;` at the end of `scale.rs`:
  - the trial's machine;
  - the borders;
  - the ceiling;
  - too small for 2×;
  - the density;
  - the size asked for;
  - a window at a whole scale;
  - a window between scales;
  - fullscreen.
- `settings/tests/scale.rs` (6):
  - the default;
  - each value;
  - the round trip;
  - an invalid value;
  - an invalid scale and palette together;
  - `apply`.
- `gui/tests/menu/scale.rs` (3):
  - each button;
  - the buttons stopping at the largest, then Back;
  - the row's place.

**Applied at wiring:**
- The `mod scale;` lines at the end of `settings/tests.rs` and `gui/tests/menu.rs`.
- Three amendments:
  - the `Menu` test helper sets the largest scale to 4 before opening the menu;
  - `menu.rs`'s `the_back_item_returns_to_the_main_page` reaches Back with six Downs instead of five;
  - `palette.rs`'s `the_palette_row_sits_between_the_theme_row_and_back` does the same.

**Not unit-tested** (on the checklist):
- `Application` resizing and centring the window;
- the size at launch;
- leaving fullscreen;
- a saved scale too large for the display;
- moving to another display;
- the highlight as drawn;
- how the row looks.

**Manual checklist after the implementation** (release build; the user's `settings.toml` backed up first and restored after; the drawable size measured from the window's client area):
1. **No `scale` key, at 100%:** the window opens with a 640×576 drawable area, as before. The row shows 2× to 9× and 4× is highlighted.
2. **Choosing 2×, 9× and then 4×:** each gives a drawable area of exactly 160n×144n pixels with no bars, and re-centres the window. Each is saved once, with no notice, and the highlight follows.
3. **Restart and invalid values:**
   - after a restart, the scale is kept;
   - `scale = 11` gives 4 and a notice naming it, and the other settings are kept;
   - `scale = "big"` does the same.
4. **`scale = 10` saved:** the window opens at 9× with no notice, the file keeps 10, and 9× is highlighted.
5. **Fullscreen:**
   - choosing 6× while fullscreen saves it and highlights it, and the window stays fullscreen;
   - leaving fullscreen gives 6×;
   - after a hand resize, going fullscreen and back returns to the chosen scale.
6. **A hand resize:** nothing is highlighted and the setting is unchanged. The next launch returns to the saved scale.
7. **Controls:** the keys, the mouse and the pad reach every button, and Down from the scale row reaches Back. The row wraps and the page keeps its width.
8. **At 150% display scale:** repeat items 1, 2 and 4. The row is 2× to 9×, the drawable areas are exact in pixels, and the image is sharp.
9. **The log** has no egui warnings and nothing logged twice.

**Validation** (a throwaway reference in a scratch worktree on `b2e8fef`, with its own build folder, 2026-12-19):
- **The reference passes all 18 new tests and the 3 amended ones: 1,229 passed with 104 ignored** in debug and release (1,211 + 18). fmt and strict Clippy are clean in both.
- The scale and menu tests passed 5 more runs in debug.
- **48 of 48 deliberate breaks fail at least one test:**
  - **The largest scale (11):** the side borders ignored; the top and bottom ignored; only the top counted; the density ignored; the density divided; rounding instead of rounding down; the width alone; the height alone; a ceiling of 11; no ceiling; no floor of 2.
  - **The size asked for (4):** the density ignored; the density multiplied; width and height swapped; one unit off.
  - **The current scale (7):** the height ignored; a width that isn't a multiple of 160 accepted; 1× allowed; 11× allowed; fullscreen ignored; fullscreen giving none; fullscreen giving 4.
  - **The key and `apply` (13):** the default 5, in `Settings::default` or for a missing key; an invalid value giving 5; the range from 1; the range to 11; no notice; a notice without the value; a string read as a number; a fraction rounded down; the scale notice replacing the others; `apply` ignoring the scale; `apply` touching the palette; the scale never written.
  - **The page (13):** no row; one button short; one extra; always up to 10; starting at 1×; a button not saved; the saved scale giving nothing; the window's current scale giving nothing; a button giving the next scale; a button giving a palette; the largest never set; the row above the palette row; the row below Back.
- **What a first draft got wrong:** it pinned that Down from Grey lands on 2×. Run alone it landed on 3× every time, because egui chooses the narrow button nearest the wide one's middle. The contract now pins only that Down from a palette button lands in the row.

**Agreed by the user on 2026-12-19,** with the fullscreen highlight rule. Next: the user implements G6. At review the assistant connects the tests and applies the three amendments.

## G6 amendment: the GUI follows the image, and the row becomes a stepper (agreed 2026-12-19, [#137](https://github.com/Lorithan/gameboy-emu/issues/137))

**What was found:** during implementation, the user noticed the menu doesn't grow with the window. Measuring the settings page at today's GUI size showed a bigger problem. The page is 519 points tall with one line of scale buttons, 566 with two (2× to 9×) and 613 with three (2× to 10×), shadow included. A 4× window is 576 pixels tall, so the page only just fits at 4×. At 3× (432) and 2× (288) it overflows. Decision 1 kept the GUI's size fixed, and decision 2 assumed the menu fits at 2×; neither was measured. The user chose to scale the GUI with the image, and a stepper for the row.

**Changed decisions:**
- **1, amended: the GUI follows the game image.** The GUI scale is the image's whole scale ÷ 4. Windows' display scale is left out (see below). The image's whole scale is the largest whole multiple of 160×144 that fits the drawable area: the scale it is drawn at, at least 1. It is worked out every frame from the drawable size, so it holds for:
  - **a window at a chosen scale:** n× gives n ÷ 4;
  - **fullscreen:** the display's size, for example 10× on a 2560×1440 display, so 2.5;
  - **a window resized by hand:** the whole scale the image lands on.

  At 4× nothing changes at 100% display scale. The menu, the notices and PAUSED all follow it. The picker's own drawing is unchanged.
- **2, amended: the window's minimum size is 2×.** The minimum is set to the 2× size (320×288 pixels), since 2× is the smallest scale offered. A smaller window would only shrink the GUI further.
- **6, replaced: the row is a stepper.** "Window size", then one line: a "−" button, the scale, and a "+" button.
  - **The value shown:** the scale in use, as `current_scale` gives it ("4×"). When the window isn't at a whole scale, it shows "Custom".
  - **Stepping:** "−" gives the scale below and "+" the scale above, each applied at once and saved once, with no notice. The step starts from the scale in use, or from the saved scale (capped at the largest) when it shows Custom.
  - **The limits:** at 2×, "−" gives nothing, and at the largest, "+" gives nothing. The buttons stay focusable, so the focus doesn't jump.
  - **Navigation:** Left and Right move between "−" and "+", and South or Enter presses. Pressing doesn't move the focus, so repeated presses keep stepping.
  - **Its place:** the row stays between Palette and Back.

**Names the tests pin:**
- `scale::gui_scale(pixels: (u32, u32)) -> f32`.
- `Gui::run` and the `Menu` test helper are unchanged, apart from the helper gaining a drawable size it passes to `run`, so a test can set a window between scales.

**Tests (proposed):**
- **`scale/tests.rs`, `gui_scale`:**
  - 4× gives 1;
  - 2× gives half, and 9× gives 2.25;
  - a 2560×1440 drawable gives 2.5;
  - a hand-resized 700×600 gives 1;
  - a drawable below 1× still gives a quarter.
- **`gui/tests/menu/fit.rs`:** at the GUI scale for 2×, the whole settings page lies inside the window, for every largest scale from 2 to 10, in a game and on the picker. The same check is run for the main page.
- **`gui/tests/menu/scale.rs` replaced:**
  - "−" and "+" give the scale below and above the one in use, saved;
  - at 2× "−" gives nothing, and at the largest "+" gives nothing;
  - a window between scales steps from the saved scale, capped at the largest;
  - while fullscreen, it steps from the saved scale;
  - the row sits between Palette and Back: Down from a palette button lands on "−" or "+", Up from either reaches the palette row, and Down from either reaches Back.

**Checklist changes:**
- Items 2 and 8 also check that the menu keeps the same share of the window at each scale, and stays sharp.
- Item 5 also checks the menu at fullscreen size.
- A new item: the window can't be made smaller than 2× by hand.

**Agreed by the user on 2026-12-19, with one change found before implementing.** As proposed, the GUI scale was the display scale × the image's scale ÷ 4. But Windows' display scale doesn't change the window, whose size is in pixels (the display-scale trial). At 150% it would still multiply the GUI: the settings page would be about 778 pixels tall in a 576-pixel 4× window. That overflows at every size, and it already did before G6. The user chose to leave the display scale out. The GUI is then always the same share of the window, at any display scale, and bigger text comes from choosing a bigger window. `Gui::new` and the per-frame `set_ppp` take `gui_scale` of the drawable size.

At the user's request, the assistant implements the amendment as well as the earlier wiring.

## G6 result (2026-12-19, [#137](https://github.com/Lorithan/gameboy-emu/issues/137))

**Who wrote what:**
- **The user:** the three functions in `scale.rs` (`largest_scale`, `window_size`, `current_scale`) and the `scale` key in `settings.rs`.
- **The assistant, at the user's request:** the rest. That is `gui_scale`, the GUI's stepper row, and in `lib.rs`:
  - sizing the window at startup, before going fullscreen;
  - resizing and re-centring when a scale is chosen and when leaving fullscreen, which waits for SDL to finish the switch first;
  - refreshing the largest scale every frame unless fullscreen;
  - the GUI scale at startup and every frame;
  - the 2× minimum size.

**Review rounds fixed:**
- The range check tested the volume instead of the scale.
- `scale` read as an integer, which would have rejected the whole file over a value like `4.5`.
- The range was `1..=10`, and the non-integer notice didn't name the value.
- In `lib.rs`: `?` on the display lookup would have stopped startup, the largest scale was computed but never used, and the window wasn't re-centred.

**The amendment:** the user found the menu didn't grow with the window. Measuring showed the settings page overflowed 2× and 3× windows. The GUI now follows the image, and the row became a stepper (see "G6 amendment").

**Tests:** 26 new, all wired in:
- `scale/tests.rs` (12);
- `settings/tests/scale.rs` (6);
- `gui/tests/menu/scale.rs` (6, the stepper);
- `gui/tests/menu/fit.rs` (2).

Three existing tests were amended: the `Menu` helper sets the largest scale and has a drawable size, and two tests reach Back with six Downs. 12 of 12 deliberate breaks of the amendment fail at least one test.

**Checks:**
- **1,237 passed with 104 ignored** in debug and release; fmt and strict Clippy clean in both.
- All 20 fixture scripts pass.

**Manual checklist** (release build; scripted keys, with the drawable size read from the window's client area; the user's `settings.toml` restored byte for byte after each run). Every item passes at 100% and at 150% display scale, with identical numbers:
1. With no key, the window opens with a 640×576 drawable area, showing "4×".
2. Stepping down to 2× and up to 9× gives exactly 160n×144n each time, re-centred and saved once. "−" at 2× and "+" at 9× do nothing and save nothing. The page fits at 2× and keeps its share of the window at 9×.
3. A restart keeps the scale. `scale = 11` and `"big"` give 4× and a notice naming the value.
4. A saved `scale = 10` opens at 9× with no notice. The row shows 9× and the file keeps 10.
5. In fullscreen, "+" saves 6×, shows it, and stays fullscreen. The menu there is 2.5 times its old size. Leaving fullscreen gives 960×864, also after a hand resize.
6. A hand resize shows "Custom" and keeps the setting. Windows can't size the window below 320×288. A relaunch returns to the saved scale.
7. The user checked the stepper with the mouse and the pad.
8. At 150%, the same numbers, and the page is identical to the 100% run, so it no longer depends on the display scale.
9. No egui warnings in the log.

**Noted, not changed:** SDL centres the drawable area, not the whole window, so the window sits half the title-bar difference above centre (11.5 pixels at 100%, 17 at 150%). The title bar stays on screen at 9×.

## G3 decisions (agreed 2026-12-26, [#124](https://github.com/Lorithan/gameboy-emu/issues/124))

Already agreed in M8 decision 6: `.gb` and `.gbc` files whose header passes the check; Game Boy Color-only and unsupported cartridges greyed out with the reason; the file name, not the header title; a case-insensitive sort; subfolders scanned; a missing folder giving a notice and the folder chooser; the folder saved in `settings.toml` and chosen with SDL's folder dialog; Ctrl+O and dropping a file kept as fallbacks. G0 decision 8: "Back to picker" becomes "Back to library".

Found before proposing:
- **The core already has the check, and no core change is needed.** `memory::Header::parse` is public and reads only the first 0x150 bytes. It refuses, in order: a file shorter than the header, a bad header checksum, unknown ROM or RAM size codes, a Game Boy Color-only flag (any 0x143 value with bit 7 set other than 0x80), then an unsupported cartridge type or an invalid type and size combination. The one check outside it, the file's length against the header's ROM size, is in `Cartridge::from_bytes`, which reads the whole file; the file's length from its metadata answers the same question.
- The core does not check the Nintendo logo, and ROMs without it load (the boot ROM is skipped).
- sdl3 0.22.1's `show_open_folder_dialog(default_location, allow_many, window, callback)` works like the file dialog but returns nothing: every failure arrives in the callback.
- On Windows, std reports junctions as well as symbolic links as links, and `DirEntry::file_type` does not follow them. A walk that enters only `is_dir()` entries never enters a linked folder, so it cannot loop.
- Since the G6 amendment the GUI's screen is 640×576 points at every whole scale, so the library has one size to lay out for.
- The picker is still hand-drawn (`layout.rs`, `PickerLayout`): an "Open ROM" button, with Enter or O opening the file dialog. Routing treats only the menu as a GUI layer (`route(&event, gui.menu_open())`); the architecture names the library screen as one too.

1. **Scope:** a `library` key, a library screen in egui that replaces the picker as the home screen, the scan, launching from the list, choosing the folder, rescanning and a missing folder.
   **Out of G3:** recent games and favourites (M8 decision 2), search or type-ahead (no text entry), header titles, box art, archives (`.zip`), scanning in the background, and watching the folder for changes.
2. **The key:** `library = "F:\\Games\\Game Boy"`, a string. A missing key means no folder. A value that is not a string gives no folder, with a notice naming it, and keeps the other settings (the `volume` rule). The path is saved as the dialog gives it. A folder whose path cannot be written as UTF-8 is used for the rest of the run, with an Error notice saying it won't be remembered.
3. **What counts as a game:** the extension is `.gb` or `.gbc` in any case, and the first 0x150 bytes give a header with a correct checksum. A file that is too short or fails the checksum is not a Game Boy ROM, or is damaged, and is not listed. Every other matching file is listed. There is no logo check, since the core doesn't need the logo.
4. **Greyed entries and their reasons,** in the player's words:
   - a Game Boy Color-only flag: "Game Boy Color only";
   - an unsupported cartridge type: "Unsupported cartridge (type 0x22)";
   - an unknown ROM or RAM size code, or a type and size combination the core refuses: "Invalid cartridge header";
   - a file length that is not the header's ROM size: "File size doesn't match its header";
   - a file that could not be read (access denied, an I/O error): "Could not be read".

   The reasons match what loading would refuse, so a playable entry loads. If a load fails anyway (the file changed after the scan), the usual Error notice is shown and the library stays. A greyed entry shows its reason in its row, takes no focus and does nothing when clicked.
5. **Subfolders:**
   - scanned up to **8 levels** below the chosen folder; deeper folders are left out;
   - linked folders (symbolic links and junctions) are **not entered**, but the chosen folder may itself be one; linked files are read through;
   - a subfolder that cannot be read is skipped, and each scan logs one warning with how many were skipped and the first;
   - the scan stops after **10,000 entries** (files and folders), keeps what it found and shows an Info notice saying the folder is too large. That bounds a scan of a whole drive chosen by mistake.
6. **The row:** the file name without its extension; below it, in dimmer text, the subfolder it is in relative to the library folder, when it is not at the top. Two files with the same name in the same folder (`Tetris.gb` and `Tetris.gbc`) look alike apart from a greyed reason, an accepted limit.
   - *Amended 2026-12-28 (the user), after the manual checklist:* the implementation put the folder and the reason on the name's line, so a long name cut off the reason ("Game Boy Co…"), and the dim text was nearly invisible on the focused row. Each row becomes a **two-line card**: the name on the first line; on the second, in dimmer text, the reason first when the game is greyed, then the subfolder. Each line is cut off with "…" on its own. The dim colour is chosen for the card's state (focused, hovered, greyed) so it stays readable on the focus fill. An `egui::Button` can't do this (`truncate` keeps one row), so the card is a small custom widget: a clickable, focusable rectangle painted in the state's colours, with Enter and Space launching as before. The screen's tests drive keys and read the choice, so they don't change.
7. **Order:** by the name shown, case-insensitively (Unicode lower case); ties by the subfolder, likewise, then by the extension, then by the exact path, so the order is total and repeatable. Greyed entries sort with the rest, not at the end. Numbers sort as text ("Game 10" before "Game 2"): games have titles, not numbers (the user, 2026-12-26).
8. **When the folder is scanned,** as rarely as possible (the user, 2026-12-26): at launch when a folder is set (also with a ROM on the command line, so "Back to library" has a list); when a folder is chosen; and with a Rescan button. Returning from a game keeps the list as it was; a game removed since the scan gives the usual load Error notice. The scan runs on the main thread, and is logged at info with the folder, the counts (games, greyed, folders skipped) and the time taken. If the manual check finds a noticeable pause, a background scan becomes a follow-up.
9. **A missing folder:** if the folder is not found, is not a folder, or cannot be read when a scan starts, an Error notice (a new `Library` source) names the folder and why. The list is emptied, and the screen says the folder wasn't found and focuses "Choose folder…". The setting is kept, so plugging a drive back in and pressing Rescan, or relaunching, brings the list back. The OS dialog is not opened by itself: decision 6's "the folder chooser" is read as the focused button.
10. **The screen,** in egui, replacing `PickerLayout` and `layout.rs`:
    - **At the top:** the folder (shortened from the left with "…" if it doesn't fit), then "Choose folder…", "Rescan" and "Open ROM…" buttons. "Open ROM…" is in every state, the no-folder one included: it opens the file dialog and launches one ROM without setting up a library (the user, 2026-12-26).
    - **Below:** a scrolling list of the rows, each as wide as the list.
    - **With no folder set:** "Choose a folder with your Game Boy games", with "Choose folder…" focused and "Open ROM…" beside it.
    - **With no games found:** "No games found in" and the folder, with the same buttons.
    - **Focus:** on first showing, the first playable game, or "Choose folder…" when there is none. Returning from a game focuses that game and scrolls to it, when it came from the list; a rescan keeps the focused game if it is still there.
    - **Input:** the arrows, WASD, the D-pad and the stick move focus (with the existing pad repeat); Enter, Space and South launch; a click launches; the wheel scrolls. Escape and Guide open the menu (Settings, Quit). East does nothing here.
    - Dropping a file and Ctrl+O still open a file from anywhere; Enter and O no longer open the file dialog by themselves.
11. **Routing:** the library screen is a GUI layer, so its events go to egui (`route`'s `gui_up` is true on the library or with the menu open). Hotkeys still apply.
    - *Amended 2026-12-28 (the user):* one flag can't tell the library from the menu. With `gui_up` true, Escape would go back instead of opening the menu, and East and Start would go back with nothing to go back to. `route` takes a `Layer { Game, Library, Menu }` instead, which `Application` works out from the screen and whether the menu is open. On the library, Escape and Guide open the menu, East and Start are ignored, and other input goes to egui. In a game and in the menu, routing is unchanged.
12. **Choosing the folder:** SDL's folder dialog, starting in the current folder if there is one, under the Dialog pause reason like the file dialog, and never two dialogs at once. A chosen folder is saved once and scanned; Cancel changes nothing; a failure is an Error notice from the Dialog source. Only the library screen offers it, not the settings page.
13. **The menu:** "Back to picker" becomes "Back to library", and the screen's name in the code follows (`Screen::Library`).
    - *Amended 2026-12-28 (the user):* a tester took the library menu's "Quit" for "close this menu", since only Escape closed it and nothing on screen said so. The library menu becomes **Back, Settings, Quit**. "Back" is first and focused when the menu opens, as Resume is in a game. It closes the menu with the same `MenuChoice::Resume` the game menu sends, so `Application` needs nothing new. The game menu is unchanged.
    - **Tests amended:** `on_the_library_settings_is_the_first_item` becomes `…_second_item`; a new test checks that Back is first and gives `Resume`; the library's Quit is two Downs away (`the_items_around_settings_are_unchanged`, and `the_menu_takes_the_keys_and_the_game_keeps_its_focus` in `gui/tests/library.rs`); `enter_settings` presses Down on both menus; reopening the menu focuses the first item on both. 1 test added, 4 amended, and the `enter_settings` helper. Until "Back" exists, 7 GUI tests fail: the 2 library-menu tests, and the 5 that enter the settings page through the library menu, where Down lands on Quit.
14. **Evidence (proposed):**
    - **Pure tests of the scan** in a temporary folder, with files generated by a test helper (a header with a correct checksum, sized to match), never ROMs: which files are listed and which are not; each greyed reason; subfolders and the depth limit; the entry limit; a linked folder not entered (a junction, if the test can make one without privileges); an unreadable file; the order, including ties; a missing folder, a file given as the folder.
    - **The key:** missing, read, written, not a string.
    - **The screen through egui,** with the menu tests' helper: a click and Enter launch a game, a greyed row doesn't; the three empty states and their focus; the buttons' choices; the focus on return.
    - **Routing:** the library as a GUI layer, hotkeys still applying.
    - `layout.rs`'s tests go with the module.
    - **Manual checklist:** the folder dialog; the user's own library; a missing folder (a USB drive pulled out) and Rescan after plugging it back; a generated library of a few thousand files for the scan time, scrolling and CPU; the pad; 2× and fullscreen; the log lines.

**Agreed by the user on 2026-12-26,** with plain-text order (7), the limits as proposed ("maybe even more than enough", 5), no rescan on returning from a game (8), the focused button for a missing folder (9), and an "Open ROM…" button in every state (10).

**Raised, not in G3:** where save files live. They stay next to the ROM (`saves::save_path`, M5) unless the user decides otherwise: the scan ignores `.sav` files, so they don't touch the list. A central saves folder would need a key for same-named ROMs in different subfolders, would lose saves when the library moves, and would need the existing saves moved. Reasons to revisit, as a later slice: a read-only library folder, and `Tetris.gb` and `Tetris.gbc` in one folder sharing `Tetris.sav` (a collision today).

## G3 test contract (proposed 2026-12-26, implemented 2026-12-28, [#124](https://github.com/Lorithan/gameboy-emu/issues/124))

**No new dependencies.** The scan uses the core's public `memory::Header::parse` and `std::fs`; no core change.

**Names (proposed; the tests use them):**
- **`library`** (new module):
  - `pub const MAX_DEPTH: usize = 8;` and `pub const MAX_ENTRIES: usize = 10_000;`
  - `enum Unplayable { ColorOnly, UnsupportedType(u8), InvalidHeader, SizeMismatch, Unreadable }` (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`), whose `Display` is the reason shown in the row.
  - `struct Game { path: PathBuf, name: String, folder: Option<PathBuf>, unplayable: Option<Unplayable> }` (`Debug`, `Clone`, `PartialEq`, `Eq`), fields public. `path` is the full path, `name` the file name without its extension, `folder` the subfolder relative to the library (`None` at the top).
  - `struct Scan { games: Vec<Game>, skipped: Vec<PathBuf>, stopped: bool }` (`Debug`, `Clone`, `PartialEq`, `Eq`, `Default`), fields public: the games in order, the subfolders that could not be read, and whether the entry limit stopped the scan.
  - `fn scan(folder: &Path) -> io::Result<Scan>`: an error when the folder itself is missing, not a folder or unreadable.
  - `enum Library { NoFolder, Missing(PathBuf), Scanned { folder: PathBuf, games: Vec<Game> } }` (`Debug`, `Clone`, `PartialEq`, `Eq`): what `Application` holds and the screen shows. No games found is `Scanned` with an empty list.
- **`settings`:** `Settings::library: Option<PathBuf>`. Since serde cannot write a path that isn't UTF-8 (`to_text`'s `expect` would panic), the key is written by hand, like `[bindings]`.
- **`gui`:**
  - `enum View<'a> { Game, Library(&'a Library) }`, replacing `Gui::run`'s `in_game: bool`: `run(size, view, paused, notices, settings)`.
  - `MenuChoice` gains `Launch(PathBuf)`, `ChooseFolder`, `Rescan` and `OpenRom`; `ToPicker` becomes `ToLibrary`. `MenuChoice` and the private `PageAction` lose `Copy` (a `PathBuf`).
  - `Gui::focus_game(&mut self, path: &Path)`: the library focuses that game when next shown, if it is listed and playable; `Application` calls it when a game launched from the list ends.
- **`NoticeSource::Library`** for the missing-folder Error and the too-large Info (no test).
- **`routing`** (amended 2026-12-28): `enum Layer { Game, Library, Menu }` (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`), replacing `route`'s `gui_up: bool`: `route(event, layer)`.

**Behaviour pinned beyond the decisions:**
- **Depth:** a game in a folder 8 levels below the library is listed; 9 levels is not, and a folder too deep is not "skipped".
- **The entry limit** counts every directory entry the scan reads, files and folders, across all folders. Exactly 10,000 entries scan whole; the 10,001st stops the scan, with `stopped` set.
- **A file too short for a header is not listed,** never "Could not be read": read up to 0x150 bytes, not exactly 0x150.
- **A folder named like a ROM** (`Pack.gb\`) is entered, not listed.
- **Linked folders** (junctions, which need no privileges to make) are not entered, including one pointing back at the library; the library folder may be one, and the paths keep the link.
- **The reasons' text:** "Game Boy Color only", "Unsupported cartridge (type 0x22)" (two upper-case hex digits), "Invalid cartridge header", "File size doesn't match its header", "Could not be read".
- **The order's last tie,** the exact path, cannot be tested on NTFS (case-insensitive names cannot differ only in case in one folder).
- **The screen:**
  - the top row's order, "Choose folder…", "Rescan" (only with a folder), "Open ROM…", reached from the first game with Up;
  - **the focused game is remembered by its path:** it survives a rescan that inserts games before it, and closing the menu gives it back the focus at once. Two findings from the reference: egui's automatic ids follow position, so rows need ids from their paths; and egui keeps the focus on a closed menu's button for a frame, so closing the menu must ask for the game's focus rather than wait for "nothing focused".

**Tests: 50 new, 4 amended, 14 removed.** The new files are in the repository but not yet referenced, so today's build is unaffected:
- **`library/tests.rs` (29)**, wired in by the module's `#[cfg(test)] mod tests;`. Every file is generated by a test helper (a header with a correct checksum, sized to match), in a temporary folder; no ROM is read. Six are Windows-only (`#[cfg(windows)]`): the locked file (opened with no sharing), the junctions (`mklink /J`) and the unreadable folders (`icacls` denying Everyone the listing, removed afterwards).
  - **What is listed (6):** an empty folder; `.gb` and `.gbc` in any case; other extensions (`.sav`, `.gba`, `.sgb`, `.zip`, none…) not, even with a header; a file too short; a bad checksum; a folder named like a ROM.
  - **Playable and greyed (8):** six supported cartridges playable; a colour-compatible game playable; colour-only (0xC0, 0x84); unsupported types with their codes (0x04, 0x20, 0x22, 0xFC, 0xFF); invalid headers (unknown size codes, combinations the core refuses); lengths that aren't the header's; a file that can't be read; the reasons' text.
  - **Names and folders (2).**
  - **Subfolders and limits (8):** eight levels and no deeper; a linked folder not entered; a linked library; an unreadable subfolder skipped and named; an unreadable, missing, or file-as-folder library an error (3); the entry limit.
  - **Order (5):** case-insensitive, with non-ASCII after `z`; numbers as text; the name before the folder; ties by folder (the top first), then extension; greyed games in place.
- **`settings/tests/library.rs` (7)**, wired in with `mod library;` at the end of `settings/tests.rs`: no folder by default; read as a path (quoted, escaped, non-ASCII, relative); round-trips as a string (including a UNC path); no folder writes no key; a value that is not a string (number, boolean, array, table) gives no folder with a notice naming it and keeps the rest; survives a save and a load; a path that isn't UTF-8 is left out and the rest saved (Windows-only).
- **`gui/tests/library.rs` (14)**, wired in with `mod library;` in `gui/tests.rs`, driving egui as the menu tests do: "Choose folder…" focused with no folder, a missing folder, no games, or only greyed games; the top row's buttons in each state; the first game focused and launched; greyed games never focused; Up reaching the buttons; Down reaching the 60th game; `focus_game` (after drawing, before the first frame, and on a greyed or missing game); a rescan keeping the game or falling back to the first playable; the menu taking the keys and the game keeping its focus; every state, with a long folder and long names, fitting a 2× window.
- **Amended (`gui/tests/menu.rs`, `menu/fit.rs`):** the `Menu` helper draws the menu over a library of two games when not in a game (so every menu test also checks that the menu, not the list, takes the keys) and passes a `View`; `ToPicker` becomes `ToLibrary`; `on_the_picker_settings_is_the_first_item` becomes `on_the_library_…`; `fit.rs` passes the view.
- **Removed:** `layout/tests.rs` (14) with `layout.rs`, which only the picker used.
- **Routing (`routing/tests.rs`, amended 2026-12-28): 1 new, 11 amended.** Every test takes a `Layer` in place of the flag: the ones that held "in both states" now hold on all three layers, and those for a GUI layer hold on the library and the menu. Escape opens the menu on the library; O alone goes to egui there. New: on the library, East and Start do nothing.

After the implementation: **1,274 passed** (1,237 + 50 + 1 − 14).

**Not tested automatically, and why:**
- **The wiring in `Application`:** when it scans, the folder dialog, the notices, the log lines, `focus_game` on return, and the `Layer` it passes to `route`. The checklist covers them.
- **Clicks**, the wheel, the pad and the rows' look (the folder line, the reason, the greyed style).
- **Scrolling to the focused row.** egui moves the focus to a row outside the view without scrolling, so a missing `scroll_to_me` survives the tests (below).
- **Linked files** read through: making a file symlink needs Developer Mode or administrator rights.

**Manual checklist after the implementation** (release):
1. **First launch** (no `library` key): the library screen with "Choose folder…" focused and "Open ROM…" beside it. "Open ROM…" launches one ROM without setting a folder.
2. **Choosing a folder** through SDL's dialog: saved once, scanned and listed; Cancel changes nothing. The log has one scan line with the counts and time.
3. **The user's own library:** names without extensions, subfolders in the dimmer line, greyed games with their reasons, the order. A click and Enter launch a game. Clicking a greyed row does nothing.
4. **Back to library** (renamed in the menu) returns with the game just played focused and scrolled into view, without a rescan.
5. **A missing folder** (a USB drive pulled out, or the folder renamed): an Error notice at launch, "Choose folder…" focused, the setting kept; Rescan after plugging it back restores the list.
6. **A generated library of 3,000 games** in nested folders: the scan time in the log, scrolling with the keys, the pad (with repeat) and the wheel, and CPU while idle. A folder past 10,000 entries shows the too-large notice.
7. **Input:** the arrows, WASD, the D-pad and the stick move; South and Enter launch; East does nothing; Escape and Guide open the menu (Settings, Quit) over the list. Ctrl+O and dropping a file still work; Enter and O alone no longer open the file dialog.
8. **2× and fullscreen:** the screen fits, and a long folder is shortened from the left on one line.
9. **The log:** no egui warnings; G4's lines unchanged.

**Validation** (a throwaway reference in a scratch worktree on `6a038e6`, with its own build folder, 2026-12-26):
- **The reference passes all 50 new tests and the amended ones:** **1,287 passed with 104 ignored** in debug and release (1,237 + 50; the reference keeps `layout.rs`). fmt and strict Clippy are clean in both (the reference allows dead code, since it doesn't wire the scan into `Application`).
- **53 of 55 deliberate breaks fail at least one test:**
  - **The scan (37 of 37):** extensions case-sensitive, `.sgb` accepted, `.gbc` refused; a bad checksum listed; a short file "unreadable", or read with `read_exact`; colour-only invalid or playable; the type code lost or "invalid"; invalid headers not listed; the length unchecked or only a minimum; an unreadable file not listed; the reason in lower-case hex, in decimal, or reworded; the name with its extension; the folder absolute or empty at the top; seven levels, or no limit; links followed; an unreadable subfolder not named, or failing the scan; a missing folder an empty library; the limit one early or one late, folders not counted, counted per folder, or not reported; the order case-sensitive, unsorted, folder first, the top last in a tie, extensions reversed, greyed games last.
  - **The key (6 of 6):** never read; any value read as a path; no notice; a notice without the value; never written; a non-UTF-8 path written lossily.
  - **The screen (10 of 12):** greyed rows focusable; the first game focused even if greyed; Rescan with no folder; Open ROM before Rescan; `focus_game` ignored, or honoured for a greyed game; ids by position; closing the menu not refocusing; a folder that widens the screen instead of shortening; "Back to library" giving Resume.
  - **Survived (2):** the library asking for focus while the menu is open (the menu already holds it whenever the tests look; a review item), and no scrolling to the focused row (checklist item 4 and 6).
- **The routing amendment** (2026-12-28, the same worktree with a reference `Layer`): the 22 routing tests pass, fmt and strict Clippy are clean, and **8 of 8 deliberate breaks** fail at least one test: Escape going back on the library; East and Start going back, reaching the game, or Start opening the menu on the library; the library or the menu not a GUI layer; East and Start ignored in the menu or in a game.

**Manual checklist, first run** (2026-12-28, release at `1b2b55a`; the assistant drove keys, the wheel and clicks, opened and cancelled the OS dialogs, and took screenshots of the window only; the libraries were generated header-only files; the user's `settings.toml` and saves were checked unchanged afterwards):
- **Passed:** 1; 2 (one dialog at a time, Cancel saves nothing, a typed path saved, scanned and logged); 3 apart from B (a click on a greyed row does nothing; a click and Enter launch); 4 (the game focused and scrolled to, no rescan); 5 apart from D; 6's wheel and too-large notice; 7's keyboard (arrows and WASD move, Enter launches, Escape opens the menu, Ctrl+O opens the file dialog, O and Enter alone open nothing); 8 at 2× and fullscreen; 9 (no warnings in 15 logs).
- **Failed, to fix in G3:**
  - **A.** Arrow and pad moves don't scroll the list: egui 0.38 applies them at the end of a frame and counts the new widget as focused the frame before, so `gained_focus` never fires (`memory/mod.rs` 585-587, 651-656). `request_focus`, clicks and Tab do scroll.
  - **B, C.** The reason cut off after a long name; the dim text unreadable on the focused row (decision 6 amended above).
  - **D.** The missing-folder Error notice stays after a successful Rescan.
  - **G.** After choosing a folder, the focus stays on "Choose folder…" rather than the first game.
- **Moved to follow-ups:** E, a 16 s cold scan of 3,000 new files (87 ms warm) with a black window → G3b [#138](https://github.com/Lorithan/gameboy-emu/issues/138); F, idle CPU about 20% of a core with 3,000 rows against 4–8% with 4, and a baseline above G2's figures → [#139](https://github.com/Lorithan/gameboy-emu/issues/139).
- **For the user:** the pad (D-pad, stick, South, East, Guide, held repeat), dropping a file, a held key, and launching one of their own games.

## G3 result (2026-12-28, [#124](https://github.com/Lorithan/gameboy-emu/issues/124))

**Who wrote what:** the user wrote the implementation: `library.rs`, the `library` key, the screen in `gui.rs`, `Layer` in `routing.rs`, the folder dialog and the scans in `lib.rs`, and `NoticeQueue::remove`. At the user's request the assistant gave code for the GUI parts: the `View` change, the dim text, shortening the folder from the left, the arrow-scroll check, `focus_first_game` and the card widget. The assistant wrote and wired the tests.

**Commits:** `1b2b55a` (the library), `05b79b5` (the arrow scroll, the stale notice, Back), `47441fd` (focus after choosing a folder), `762a16c` (the cards).

**Review rounds fixed:**
- **The scan:**
  - the extension check matched `.gb` as a path ending, then with a dot;
  - files were read whole instead of the first 0x150 bytes;
  - `skipped` was misused, and the games were not sorted;
  - `folder` was absolute, and the depth limit was one off;
  - the entry limit was ignored, then didn't stop the parent folders;
  - the type code wasn't padded to two digits;
  - `is_rom` and `check` were written but not called.
- **Routing:** a second Escape arm broke two tests.
- **`Application`:** Rescan didn't handle a missing folder or give a notice, so `scan_library` was written for all three scans; the `layout` module was left behind after the picker went.
- **The cards:** the old row layout was left in, built for every game each frame and thrown away.

**Amendments during the slice (all agreed by the user):**
- routing takes a `Layer` (decision 11);
- the rows became two-line cards (decision 6);
- the library menu gained Back (decision 13).

**Tests:** 61 new, 19 amended, 14 removed with `layout.rs`:
- **New:**
  - `library/tests.rs` (29);
  - `settings/tests/library.rs` (7);
  - `gui/tests/library.rs` (18: 14 from the contract, 4 for `focus_first_game`);
  - routing (1);
  - `notices/tests.rs` (5, removing by source);
  - the menu (1, Back).
- **Amended:** menu 4 for the contract and 4 more for Back; routing 11.
- **Breaks checked:**
  - **The contract:** 53 of 55, before the implementation (see "Validation").
  - **Routing:** 8 of 8.
  - **`focus_first_game`:** each of its two lines removed in turn fails at least two tests. The no-playable-games test first survived without `refocus`: it began with a game focused, which left nothing focused once the game was gone. It now begins on "Open ROM…".

**Checks** (at `762a16c`): **1,284 passed with 104 ignored** in debug and release (1,237 + 61 − 14); fmt and strict Clippy clean in both; all 20 fixture scripts pass.

**Manual checklist, second run** (2026-12-28, release at `762a16c`; driven and checked as in the first run; the user's `settings.toml` restored byte for byte, and their saves unchanged apart from a launch of Gold by the user):
1. ✅ "Choose folder…" focused, "Open ROM…" beside it, nothing saved.
2. ✅ One dialog at a time; Cancel saves nothing; a chosen folder is saved, scanned and logged, and its first game is focused (G).
3. ✅ Cards: names without extensions, Crystal's "Game Boy Color only" in full (B), greyed cards faded, long names cut with "…". A click on a greyed card does nothing; a click and Enter launch. (The user) a game of their own launched from the list.
4. ✅ Back to library: the game focused and in view; one scan in the log.
5. ✅ Missing folder: Error notice, "Choose folder…" focused, the setting kept; Rescan restores the list and clears the notice (D).
6. ✅ 3,000 games: 89 ms warm; the arrows scroll the view to the focus (A); the wheel scrolls; the too-large notice shows. Idle CPU about 17–20% of a core (#139). (The user) the pad with repeat.
7. ✅ Arrows and WASD move, Enter launches, Escape opens Back, Settings, Quit with Back focused, and Back closes it; Ctrl+O opens the file dialog; O and Enter alone open nothing. (The user) the pad (D-pad, stick, South, East does nothing, Guide), a held key, dropping a file.
8. ✅ 2× and fullscreen fit; the long folder is shortened from the left; the dim line is readable on the focused card (C).
9. ✅ No warnings in 10 logs; every run exited normally.

**Lessons for the checklists:**
- **Screenshots:** capture the emulator window only. A full-screen capture in the first run picked up the user's desktop twice; both files were deleted, and checks of "no dialog" now count the process's dialog windows instead.
- **Fresh files:** generated test files are slow to scan the first time (Windows Defender or a cold cache), so time a scan on a second run as well.
- **Hidden mismatches:** a few things can hide from the tests while the screenshots catch them. Here that was the focus moving without the view following, a reason cut off, and text unreadable in one state.

**Follow-ups:** G3b background scan [#138](https://github.com/Lorithan/gameboy-emu/issues/138) (next); idle CPU [#139](https://github.com/Lorithan/gameboy-emu/issues/139) (unordered).

## G3b decisions (agreed 2026-12-28, [#138](https://github.com/Lorithan/gameboy-emu/issues/138))

**Why:** G3's checklist measured a 16 s first scan of 3,000 freshly written files (87 ms once they had been opened), with the window black throughout, because the scan at launch runs before the first frame (G3 decision 8). A cold USB drive or a slow network folder could do the same with a real library.

**No new dependencies.** `std::thread` and `std::sync::mpsc`, as the file dialog already uses.

1. **The scan runs on its own thread.**
   - `library::scan` is unchanged: it is a plain function with no shared state.
   - A scan starts by spawning a thread that runs it and sends the result back on a channel of its own, separate from the dialog channel. The main loop drains it every frame, beside `dialog_rx`.
   - On the library screen the loop already wakes at least every 50 ms, so a result is picked up within 50 ms; in a game, every frame.
   - The thread is the only new concurrency. It reads files and sends one message. It touches no `Application` state, no `NoticeQueue` and no SDL.
2. **What the thread sends:** the scan's id, the folder, the `io::Result<Scan>` and the time taken. The main thread does the rest, as `scan_library` does now:
   - the log line with the counts and the time;
   - the too-large Info or the missing-folder Error;
   - setting `Library`.

   The skipped-folders warning stays inside `library::scan`. The `log` crate is safe to call from any thread.
3. **Every scan has an id, and only the newest scan's result is used.** `Application` keeps the folder and id of the scan in progress, if any.
   - A result whose id isn't the current one is dropped unread. It was superseded by a newer scan.
   - A superseded thread is not stopped. It runs to its end, at most 10,000 entries (G3 decision 5), and its message is dropped.
4. **During a scan:**
   - **"Choose folder…"** stays available. A newly chosen folder starts a new scan that supersedes the old one, so a wrong or slow folder can be replaced without waiting.
   - **"Rescan"** is hidden. The scan in progress gives the newer list anyway, and hiding it stops threads piling up.
   - **"Open ROM…", the menu, the hotkeys and the game** all keep working. A ROM given on the command line starts at once, no longer after the scan.
5. **The screen while scanning:**
   - The top row shows the folder being scanned, with "Scanning…" in dimmer text below the buttons.
   - **Rescan of the same folder:** the current list stays shown and usable until the new one arrives. A fast scan then changes nothing visible, with no flash of an empty screen.
   - **A different folder, or the first scan:** no list, just "Scanning…".
   - A **spinner** is optional. egui's `Spinner` repaints every frame while shown, but only during a scan.
6. **The focus when the list arrives:**
   - **A new folder, or the scan at launch:** `focus_first_game`, as G decided, unless a game is running. In that case nothing changes, and "Back to library" focuses the game as now.
   - **A rescan:** the focused game is kept (G3 decision 10).
   - **While scanning:** "Choose folder…" has the focus when there is no list.
   - **The menu open when the list arrives:** the menu keeps the keys, and closing it focuses as above.
7. **The notices:**
   - The last scan's Library notice is still removed when a scan starts (G3), so Rescan clears a stale Error at once.
   - A superseded scan gives no notice.
8. **Quitting during a scan:** the window closes at once. The thread is not joined, because joining could wait as long as the slow scan itself. The process ends with it, which is safe for a thread that only reads files. The session's save is flushed as now, before quitting.
9. **The data (proposed):**
   - `Library` stays the result of the last scan used: `NoFolder`, `Missing` or `Scanned`. No `Scanning` variant, because a rescan keeps showing the old list.
   - The scan in progress is separate: `Option<(id, folder)>` in `Application`.
   - `View::Library` gains it, `View::Library { library, scanning: Option<&Path> }`, so the screen can draw §5.
   - Starting a scan is one function in `library`, such as `spawn_scan(id, folder, sender)`, and the result is a small struct. The names are the user's choice within that shape.
10. **Evidence (proposed):**
    - **A real thread on a temporary folder:** `spawn_scan` sends one result with its id, folder and games; a missing folder sends the error.
    - **The screen through egui**, as in G3:
      - "Scanning…" with no list, and with the old list kept;
      - Rescan hidden while scanning, and "Choose folder…" and "Open ROM…" there;
      - the focus on arrival after a new folder, and after a rescan;
      - every state fitting a 2× window.
    - **The stale-result rule** if it lives in a small type of its own; otherwise review, plus the manual check.
    - **Manual checklist:**
      - a freshly generated library, scanned cold: the window draws at once and the menu, Quit and Open ROM work during the scan;
      - Choose folder during a slow scan, and the new folder's list wins;
      - Rescan hidden, then back;
      - a ROM on the command line starting at once;
      - the log line and notices unchanged;
      - quitting mid-scan closes at once.

**Agreed by the user on 2026-12-28**, with:
- "Choose folder…" replacing a running scan (4): a scan is usually too quick to notice, and when it isn't, "Scanning…" says what is happening;
- the list kept during a rescan (5);
- the spinner (5), kept because it is one line (`ui.spinner()`).

**Settled while writing the contract:**
- **To 6 and 9:** `Application` remembers whether the scan in progress is a rescan, so that when the list arrives it can keep the focus (a rescan) or call `focus_first_game` (a new folder, or the scan at launch). The shape is the user's choice, for example a `bool` beside the id and folder.
- **To 4:** pressing "Rescan" hides it, and the focus goes to the focused game. egui drops the focus of a widget that is no longer drawn, and the library's "nothing focused" rule then focuses the remembered game.
- **To 12 of G3:** while a scan runs, the folder dialog starts in the folder being scanned.

## G3b test contract (agreed 2026-12-28, [#138](https://github.com/Lorithan/gameboy-emu/issues/138))

**No new dependencies.**

**Names (proposed; the tests use them, and a rename is a find-and-replace in the tests):**
- **`library`:**
  - `struct ScanDone { id: u64, folder: PathBuf, result: io::Result<Scan>, took: Duration }` (`Debug`), fields visible to the crate like `Scan`'s.
  - `fn spawn_scan(id: u64, folder: PathBuf, sender: mpsc::Sender<ScanDone>)`: returns at once. The thread runs `scan(&folder)`, sends one `ScanDone` and ends, dropping the sender.
- **`gui`:** `View::Library { library: &'a Library, scanning: Option<&'a Path> }`, replacing `View::Library(&'a Library)`.

**Behaviour pinned beyond the decisions:**
- **The screen while scanning:**
  - The folder shown is the one being scanned.
  - The last result's heading is not shown ("Choose a folder with your Game Boy games", "Folder not found:", "No games found in").
  - "Scanning…" (with "…", U+2026) is a text of its own below the buttons.
  - The list is shown only when `library` is `Scanned` with the same folder. Otherwise there is no list, and "Choose folder…" has the focus.
- **"Open ROM…" needs an id of its own,** such as `ui.push_id("open rom", …)`. egui's automatic ids follow position, so when "Rescan" disappears, "Open ROM…" takes its id and with it the focus. Pressing Enter again would then open the file dialog. Found by the reference.

**Tests: 14 new, 3 amended.** The new files are in the repository but not yet referenced, so today's build is unaffected:
- **`library/tests/background.rs` (4),** wired in with `mod background;` at the end of `library/tests.rs`. Each runs a real thread on a temporary folder written by G3's helpers:
  - the result carries its id, its folder, the same scan as `scan` gives, and a time no longer than the test waited;
  - exactly one message, then the channel closes;
  - a missing folder sends `NotFound`;
  - two scans started together each send their own id, folder and games.
- **`gui/tests/library/scanning.rs` (10),** wired in with `mod scanning;` at the end of `gui/tests/library.rs`. These drive egui as G3's tests do, and read the text drawn in the frame:
  - with no list (the scan at launch, a rescan of a missing folder, a new folder after a missing one, after a list, after no games), the scanned folder and "Scanning…" are shown, and not the old folder, the old games or a heading. "Choose folder…" has the focus;
  - choosing a new folder hides the list and keeps "Choose folder…" focused;
  - "Rescan" is hidden, and Right from "Choose folder…" reaches "Open ROM…", with no list and with the list;
  - a rescan keeps the list usable and the focused game focused;
  - pressing "Rescan" gives the focus to the focused game;
  - when a rescan's list arrives, the focused game keeps the focus and "Scanning…" goes;
  - when a new folder's list arrives, after `focus_first_game`, its first playable game has the focus;
  - the menu keeps the keys when the list arrives, and closing it focuses the first game;
  - no "Scanning…" without a scan, in every G3 state;
  - every scanning state, with a long folder, fits a 2× window.
- **Amended:**
  - **`gui/tests/library.rs`:**
    - `Home` gains `scanning: Option<PathBuf>`, `None` unless a test sets it, and passes it in `View::Library { library, scanning }`;
    - the two tests that build `Home` themselves, and the 2× fit test that calls `run`, follow;
    - the module doc changes.
  - **`gui/tests/menu.rs`:** the `view` helper passes `scanning: None`.

After the implementation: **1,298 passed** (1,284 + 14).

**Not tested automatically, and why:**
- **The wiring in `Application`:**
  - the ids, and dropping a superseded result;
  - the notices, and the log line from the result;
  - `focus_first_game` on arrival for a new folder or the scan at launch, and not for a rescan or while a game runs;
  - the folder dialog's starting folder;
  - a ROM on the command line starting at once;
  - quitting without joining.

  Review and the checklist cover them.
- **That the scan doesn't block:** a `spawn_scan` that scans inline and then sends passes every test. The checklist's cold scan covers it.
- **The spinner,** and the dim colour of "Scanning…".

**Manual checklist after the implementation** (release):
1. **A cold scan:** a freshly generated library of 3,000 games, at launch.
   - The window draws at once, showing the folder, "Scanning…" and the spinner.
   - The menu opens, and Quit closes the window at once.
   - On a second launch, "Open ROM…" works during the scan.
   - When the list arrives, its first game is focused.
   - The log line has the counts and the time.
2. **Choose folder during a slow scan:** the new folder's list arrives and the slow one never shows. No notice comes from the superseded scan, and there is one log line per scan that finished.
3. **Rescan:** hidden while scanning, and back afterwards. During a rescan the list stays usable and the focus stays on its game. Pressing Rescan leaves the focus on the game.
4. **A ROM on the command line** with a cold library: the game starts at once. "Back to library" shows the list, or "Scanning…" if it hasn't arrived.
5. **The notices,** as in G3: a missing folder's Error, Rescan clearing it, and the too-large Info.
6. **CPU:** with the spinner gone after a scan, idle CPU is back to G3's figures (#139).
7. **The log:** no warnings, and every run exits normally.

**Validation** (a throwaway reference in a scratch worktree on `b18d7e5`, with its own build folder, 2026-12-28):
- **The reference passes all 14 new tests and the amended ones:** **1,298 passed with 104 ignored** in debug and release. fmt and strict Clippy are clean in both. The reference allows dead code, since it doesn't wire the scan into `Application`.
- **16 of 18 deliberate breaks fail at least one test:**
  - **The screen (10 of 11):**
    - Rescan shown while scanning;
    - a new folder's scan keeping the old list;
    - a rescan hiding the list;
    - "Scanning…" never shown, always shown, or written with three dots;
    - the heading kept;
    - the old folder shown while scanning another;
    - "Open ROM…" with a positional id;
    - "Choose folder…" not focused while scanning.
  - **The thread (6 of 7):**
    - the id not sent, or the folder not sent;
    - the sender kept alive, or two messages;
    - an error not sent;
    - the time made up.
  - **Survived (2):**
    - **the library asking for focus while the menu is open:** the modal holds the focus anyway, as in G3. This is a review item;
    - **a scan run inline before sending:** checklist item 1.

## G3b result (2026-12-28, [#138](https://github.com/Lorithan/gameboy-emu/issues/138))

**Who wrote what:** the user wrote the implementation:
- `spawn_scan` and `ScanDone` in `library.rs`;
- `start_scan`, `finish_scan` and the scan's fields in `Application`;
- the scanning states in `library_page`.

At the user's request the assistant gave code for `spawn_scan`'s shape, the new fields, `library_page`'s changes and the folder dialog's starting folder. The assistant wrote and wired the tests.

**Commits:** `ab4a9e1` (the contract and the unwired tests), `d099cf5` (the scan in the background, with the tests wired), `6f30ce0` (the folder dialog's starting folder, the doc comments).

**Review round fixed:**
- the screen ignored `scanning`;
- the results were drained once, before the main loop, so no list would ever have arrived;
- `finish_scan` never cleared the scan in progress, so "Scanning…" would have stayed;
- `focus_first_game` was called when a folder was chosen rather than when its list arrived, which would have brought back G3's finding G;
- the folder dialog started in the old folder during a scan.

**Tests:** 14 new (`library/tests/background.rs` 4, `gui/tests/library/scanning.rs` 10), 3 amended, and the `Home` and menu `view` helpers. The contract's 16 of 18 breaks were checked against the reference before the implementation.

**Checks** (at `6f30ce0`):
- **1,298 passed with 104 ignored** in debug and release (1,284 + 14);
- fmt and strict Clippy clean in both;
- all 20 fixture scripts pass.

**Manual checklist** (2026-12-28, release at `6f30ce0`; the assistant drove keys and the OS dialogs and captured the window's client area only; the user's `settings.toml` was restored byte for byte, and their saves are unchanged):
- **A slow scan:** freshly generated libraries no longer scanned slowly here (89 ms), so the slow libraries were read through `\\localhost\C$\…`, which took 22–23 s for 3,000 games and 45 s for 6,000.
1. ✅ **A slow scan at launch:**
   - after 1 s the window shows the folder, "Scanning…", "Choose folder…" focused and no Rescan. The spinner was drawn but nearly invisible; the first run missed this (see "Spinner fix" below);
   - the menu opens over it;
   - Quit closes the window 30 ms after the key, and the close button in 74 ms;
   - "Open ROM…" opens the file dialog during the scan;
   - the list arrives after 23 s with its first game focused and Rescan back.
2. ✅ **Choose folder during a slow scan:**
   - the dialog opens at the scanned folder, which was not yet the library;
   - the chosen folder's list arrives at once;
   - 40 s later it is unchanged, with one scan line in the log (the superseded scan is dropped unlogged).
3. ✅ **A slow rescan (45 s):**
   - the list stays shown and usable, Rescan is hidden and "Scanning…" shows;
   - pressing Rescan leaves the focus on the last focused game, and Down moves it;
   - when the list arrives, the focused game keeps the focus with new games around it, and Rescan returns.
4. ✅ **A ROM on the command line:** it loads 0.3 s after launch, during a 23 s scan. "Back to library" shows "Scanning…", and the arriving list focuses its first game.
5. ✅ **Notices:**
   - a missing folder gives its Error notice, and Rescan restores the list and clears it;
   - the too-large Info shows (captured at 0.8 s: an Info lasts 1.5 s).
6. ✅ **CPU after a scan:** with the spinner gone, 12.5–14.7% of a core on 3,000 games and 6.9% on the user's four, at or below G3's 17–20% and 4–8% (#139).
   - During a network scan the process used about 150% of a core: that is the scan thread and the network path, which have no main-thread equivalent to compare with.
7. ✅ **The log:** 11 logs, no warnings, the one Error the missing folder's, and every run exited normally.

**Lessons for the checklists:**
- **Slow scans:** to get one, use a fresh folder read through `\\localhost`; freshly written files are no longer reliably slow.
- **Window captures:** take the client area. The window rectangle includes Windows 11's invisible border, which caught a strip of whatever was behind the window; those images were deleted.
- **Dialog captures:** take only the address bar. A capture of the whole file dialog showed the user's Quick access folders and drives; it was deleted.
- **Info notices:** capture them within 1.5 s.

**Spinner fix** (2026-12-28, after the user saw only "Scanning…"):
- **Cause:** with no colour of its own, egui draws the spinner in `strong_text_color()`, the active widget's text colour. Our theme makes that the dark text that goes on the bright focus fill (`theme.rs`), so in the dark theme the spinner was dark green on dark green. The first checklist run reported "the spinner" from captures where it was a faint arc or a dot.
- **Fix (the user):** the spinner takes the label's dim colour, `egui::Spinner::new().color(dim)`.
- **Checks:** 1,298 passed with 104 ignored in debug and release; fmt and strict Clippy clean.
- **Checked by eye and by frames** (release, slow scans through `\\localhost`):
  - the dark and light themes each show the spinner as a clear arc in the label's colour;
  - six captures 120 ms apart all differ, so it turns;
  - it shows above the kept list during a rescan;
  - it is gone when the list arrives;
  - the window closes normally mid-rescan;
  - no warnings in the 3 logs; the user's settings and saves unchanged.
- **A script race, not an app fault:** the first try of the rescan capture read the previous run's log before the new process replaced it. The keys then reached the screen while it was still scanning, and Enter opened the file dialog, so the window couldn't close and was killed. The capture showed the whole file dialog and was deleted. The script now waits 0.5 s after starting the process before reading the log.

**Lesson:** a new visual element needs a close look in every theme, cropped and enlarged, not just confirmation that it exists. The contract left the spinner to the checklist, and the checklist must then actually check it.

## G2b decisions (agreed 2026-12-28, [#134](https://github.com/Lorithan/gameboy-emu/issues/134))

Already agreed:
- **M8 decision 8:** binding a control that is already on another button moves it there; a reserved key is refused with a notice.
- **M8 decision 7:** hotkeys stay fixed.
- **G0 decision 7.2:** a pending capture takes the next input, before hotkeys.
- **G0 decision 9:** Guide is reserved like Escape.

Found before proposing:
- **`Bindings` is already the model.** It is a map from each Game Boy button to a list of controls (keys, pad buttons, stick directions). `Bindings::new` refuses a control given twice and the reserved controls (Escape, F11, keypad +, keypad −, Guide). `settings.rs` reads and writes `[bindings]`, and a refused table is kept and written back unchanged (`invalid_bindings`).
- **`Input` is built once,** from `settings.bindings` in `Application::new`. Nothing rebuilds it yet.
- **The settings page is full:** volume, mute, fullscreen, theme, palette and window size, then Back. At 2× it has no room for eight more rows.
- **The GUI's own navigation doesn't use the bindings.** The arrows, the D-pad, the stick, Enter and South are fixed in `pad_key` and `stick_key`, and Escape and Guide are reserved. So no layout, not even an empty one, can lock the player out of the menus.
- **`Control`'s `Display`** is the `settings.toml` form (`key:K`, `pad:east`, `stick:up`), which is fine in a file but not on screen.

1. **Scope:**
   - a Controls page, reached from the settings page;
   - per Game Boy button, adding a control by pressing it, and clearing the button's controls;
   - resetting every button to the default layout;
   - each change saved at once and the game's input rebuilt.

   **Out of G2b:** hotkey rebinding (M8 decision 7); per-pad layouts (`pad:east` means the same on every pad); the pad's own labels (A, Cross…); analog dead-zone settings; mouse buttons.
2. **Where it lives:** a "Controls…" button on the settings page, between Window size and Back. It opens a page of its own in the same modal, like Settings from the main menu, with Back returning to the settings page. It is reachable in a game and on the library.
3. **The page:** a title, "Controls", then one row per Game Boy button, in the order Up, Down, Left, Right, A, B, Start, Select:
   - the button's name;
   - its controls in screen form, separated by commas, cut off with "…" if they don't fit;
   - an **"Add"** button and a **"Clear"** button.

   Below the rows, **"Reset to defaults"** and **"Back"**. Everything is reachable with the arrows and the pad, and the page fits a 2× window. The exact layout (a grid, or two-line rows like the library's cards if one line is too tight) is settled by the 2× fit in the contract.
4. **Screen names for controls:**
   - keys by SDL's key name ("K", "Up", "Left Shift", "Return");
   - pad buttons as "Pad" and the position name ("Pad South", "Pad D-pad up");
   - stick directions as "Stick up".

   `settings.toml` keeps its own form unchanged.
5. **Capturing:**
   - **"Add"** starts a capture for that button. The row shows "Press a key or button…" in place of its controls, with "Escape to cancel" in dimmer text.
   - The **next key press, pad button press or stick push** past the existing threshold is the new control. Key releases and key repeats are ignored, so the Enter or South that pressed "Add" is not captured.
   - **Every pad button can be captured,** including East and Start, which go back in the menus. Only Guide is reserved.
   - **Escape and Guide cancel** the capture and nothing changes. A click anywhere also cancels.
   - **During a capture,** hotkeys don't apply and egui gets nothing: the capture takes the input first (G0 decision 7.2). Ctrl+M, for example, captures Left Ctrl. Quitting, the window's events and dropped files still work.
   - **No timeout:** the capture waits until something is pressed or it is cancelled.
6. **What a captured control does to the layout:**
   - **New:** it is added at the end of the button's list.
   - **Already on this button:** nothing changes.
   - **On another button:** it moves here, removed from the other button (M8 decision 8). An Info notice says so, such as "K moved from A to B".
   - **Reserved** (Escape and Guide cancel instead; F11, keypad + and keypad − are reserved): refused with an Info notice, such as "F11 is reserved", and the capture keeps waiting.
   - **No limit** on controls per button. The row cuts off what doesn't fit.
7. **Clear and Reset:**
   - **"Clear"** removes every control from that button. A button can be left unbound: the game then can't press it, as with an unbound button in `settings.toml` today. Clearing is allowed because the menus never depend on the bindings (see above).
   - **"Reset to defaults"** restores the default layout for all eight buttons. **Proposed: no confirmation.** It is one deliberate press on the last row but one, and the defaults are what a new player has. The alternative is a second press to confirm.
8. **Saving and rebuilding:**
   - Every change (a capture, Clear, Reset) is saved to `settings.toml` at once, as the other settings are.
   - The game's `Input` is rebuilt from the new layout. The menu is open, so every button is already released (G0 decision 7.4), and a rebuild drops nothing held.
   - If `[bindings]` was refused at launch (`invalid_bindings`), the first change replaces it in the file with the layout on screen, which is the defaults plus the change. The refusal notice at launch already said the defaults were in use.
9. **The data (proposed; the names are the user's choice):**
   - **`Bindings`** gains three operations, which `Application` calls and the tests check:
     - adding a control to a button, returning the button it moved from, if any, or the reserved refusal;
     - clearing a button;
     - resetting, which is `Bindings::default()`.
   - **`Application`** owns the capture in progress, `Option<Button>`. It passes it to `Gui::run` so the row can show it, and to routing.
   - **Routing** gains a capture layer (`Layer::Capture`): key presses, pad button presses and stick pushes go to the capture; Escape, Guide and clicks cancel it; App events go to `Application`; everything else is ignored.
   - **`MenuChoice`** gains starting a capture for a button, clearing a button and resetting.
10. **Evidence (proposed):**
    - **Pure tests of `Bindings`:** adding new, adding twice, moving from another button, refusing each reserved control, clearing, clearing an unbound button, resetting, and a changed layout surviving a save and a load.
    - **Routing:** on the capture layer, presses go to the capture; releases, repeats, hotkeys and mouse motion don't; Escape, Guide and a click cancel; App events still go to `Application`.
    - **The screen through egui:**
      - "Controls…" on the settings page opens the page, and Back returns;
      - "Add" gives the start choice for its row, and "Clear" and "Reset to defaults" give theirs;
      - the capturing row shows the prompt;
      - the page, with a capture in progress and with long lists, fits a 2× window.
    - **Not automatic:** the wiring in `Application` (saving, rebuilding `Input`, the notices). The checklist covers it.
    - **Manual checklist:**
      - capturing a key, a pad button, East and Start, a stick direction, and Left Ctrl;
      - cancelling with Escape, Guide and a click;
      - a move and its notice, and a reserved key's notice;
      - Clear, then the game not seeing that button;
      - Reset;
      - the file after each change, and a relaunch keeping the layout;
      - the new layout working in a game at once;
      - the page in both themes and at 2×.

**Agreed by the user on 2026-12-28,** with these changes:
- **Removing one control** (the user: "I would prefer a way to remove a single control, if possible, even if it's not exactly a controller friendly menu"). It replaces "Clear" in decisions 3, 7, 9 and 10:
  - each control in a row is a small button of its own, a chip, showing its screen name and "×" (U+00D7, which the font has), such as "K ×";
  - pressing a chip (a click, Enter or South) removes that control from the button;
  - "Clear" goes, since removing each chip does the same;
  - the row is the button's name, its chips, then "Add";
  - a row whose chips don't fit wraps onto further lines rather than cutting off (replacing "cut off with '…'" in decision 3 and "the row cuts off what doesn't fit" in decision 6), so every chip stays reachable. The page scrolls if the rows are taller than the window, and the 2× fit test checks it;
  - in `Bindings` and `MenuChoice`, "clear a button" becomes "remove this control from this button";
  - removing the last control leaves the button unbound, as decision 7 allows.
- **No timeout** (5): the user was fine either way, and without one there is no timer to test and nothing is cancelled while the player reaches for a pad.
- **No confirmation for "Reset to defaults"** (7), the order Up, Down, Left, Right, A, B, Start, Select, the position names for pad buttons, and Info for both notices, as proposed.

## G2b test contract (agreed 2026-12-28, [#134](https://github.com/Lorithan/gameboy-emu/issues/134))

**No new dependencies.**

**Agreed with one change to the layout** (the user, 2026-12-28): each row is the button's name (not selectable), **"+ Add", then the chips**. The agreed change had the chips, then "+ Add". With "+ Add" second, every row's "+ Add" is in one column at the same place, so Down steps through them as it does through the settings page, and Right reaches the chips. With it last, its place would move with the number of chips, and egui's Down would land on chips in the next row. The "+" marks it as the action, apart from the chips' "×". The tests find "+ Add" by focus, not by its text. The reference was validated with "Add"; "+ Add" is about 15 pt wider, and the longest default row (Right) used about 347 of the 380 pt its chips had, so the fit tests are expected to pass. If they don't, narrow the name column.

Icons for the Game Boy buttons and the pad controls were raised and left to a follow-up, [#140](https://github.com/Lorithan/gameboy-emu/issues/140): G2b uses text names only.

**Names (proposed; the tests use them, and a rename is a find-and-replace in the tests):**
- **`bindings`:**
  - `Bindings::add(&mut self, button, control) -> Result<Option<Button>, BindingsError>`: `Ok(None)` for a new control or one already on the button, `Ok(Some(from))` for a move, and `Err(BindingsError::Reserved(control))` for a reserved one.
  - `Bindings::remove(&mut self, button, control)`.
  - Reset is `Bindings::default()`, which needs no name.
- **`input`:** `Control::label(&self) -> String`, the screen name. `Display` stays the file form.
- **`settings`:** `Settings::set_bindings(&mut self, bindings: Bindings)`. It is needed because `invalid_bindings` is private: assigning `settings.bindings` alone would keep writing the refused table back (decision 8).
- **`routing`:** `Layer::Capture`; `Route::Capture` and `Route::CancelCapture`.
- **`gui`:**
  - `MenuChoice::Capture(Button)`, `MenuChoice::RemoveControl(Button, Control)`, `MenuChoice::ResetControls`, where `Button` is the Game Boy button;
  - `Gui::set_capture(Option<Button>)`, which `Application` calls when a capture starts and ends;
  - the texts "Controls…", "Controls", "+ Add", "Press a key or button…", "Escape to cancel", "Reset to defaults", and a chip as `format!("{} \u{d7}", control.label())`. The "…" is U+2026.

**Behaviour pinned beyond the decisions:**
- **Screen names:**
  - keys are SDL's name unchanged ("Left Shift", "Return", "Backspace", "1");
  - a pad button is "Pad " and the position name from the file with its first letter capitalised and "dpad" written "D-pad" ("Pad Left shoulder", "Pad D-pad up", "Pad Misc1");
  - all 26 pad labels differ.
- **Routing during a capture:**
  - the theme-change event and the other App events go to `Application` first;
  - key repeats are ignored, so a held Escape cancels once;
  - every stick motion goes to the capture. `Application` decides, through its stick tracker, whether it is a push past the threshold;
  - left, right and middle clicks all cancel.
- **The page:**
  - opening it focuses Up's "+ Add"; Down steps through the eight "+ Add"s, then "Reset to defaults", then Back;
  - Back and `Gui::back` return to the settings page with "Controls…" focused;
  - after a chip is removed, its row's "+ Add" has the focus;
  - when a capture ends, with or without a change, the row's "+ Add" keeps the focus. That includes a move that takes a chip out of an earlier row;
  - an unbound button's row has no chips, and its "+ Add" works.
- **The fit:**
  - **The default layout fits a 2× window without scrolling,** with every chip shown, even while a row is capturing.
  - **A crowded layout** (3 keys, 2 pad buttons and a stick direction on each direction) wraps and scrolls. Down still reaches every row, Tab reaches every chip, and no chip's label is broken across lines.

**Found by the reference** (hints for the implementation; the tests pin the behaviour, not these choices):
- **A chip must not have a scope of its own.** `ui.push_id(…, |ui| ui.add(chip))` makes each chip the first widget of a new child `Ui`, so egui never wraps it, and the page grows wider than the window. Plain `ui.add` wraps.
- **The chips need a wrapping area of a set width.** A `horizontal_wrapped` inside the row's `horizontal` gets no width limit. What worked: `ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::left_to_right(Align::Min).with_main_wrap(true), …)`, where `height` is `interact_size.y`.
- **Compact chips and rows:** at the theme's 20 pt, the default chips wrap and the default page no longer fits. The reference used chip text at 16 pt, `button_padding` (8, 4) for the chips and `item_spacing.y` 4 between rows.
- **Width:** `set_width(520.0)` with `inner_margin(16.0)`, so the frame and its shadow (about 20 pt left, 31 pt right) stay inside 640.
- **The scroll area:**
  - `ScrollArea::vertical().max_height(content_rect().height() - 200.0)`;
  - `.animated(false)`, and the focused "+ Add" calls `scroll_to_me(Some(Align::Center))`. egui's arrow focus only reaches widgets it can see. With the default animation, or with `None` (just into view), the next row is still hidden when the next key comes, and Down skips to "Reset to defaults".
- **Focus after a removal:** `surrender_focus()` on the pressed chip, and remember its row so that row's "+ Add" asks for the focus when nothing has it. Otherwise the next chip takes the removed one's place, and with it the focus.
- **Not needed:** `push_id` per row, `TextWrapMode::Extend` on chips, and `scroll_to_me` on chips. Each was in an earlier reference, and the tests pass without it.

**Tests: 48 new, 3 amended.** The new files are in the repository but not yet referenced, so today's build is unaffected:
- **`bindings/tests/changes.rs` (11),** wired in with `mod changes;` at the end of `bindings/tests.rs`:
  - a new control goes at the end;
  - a control can be added to an unbound button;
  - adding one already there changes nothing;
  - a move removes the control from the other button and names it;
  - keys, pad buttons and stick directions all move;
  - moving a button's only control leaves it unbound;
  - each reserved control is refused and changes nothing;
  - removing keeps the order of the rest;
  - removing the last control leaves the button unbound;
  - removing a control that isn't there changes nothing;
  - a removed control can be added again.
- **`input/tests/labels.rs` (5),** wired in with `mod labels;` at the end of `input/tests.rs`: keys, pad buttons, every pad label distinct, stick directions, and the file form unchanged.
- **`settings/tests/controls.rs` (5),** wired in with `mod controls;` at the end of `settings/tests.rs`:
  - a set layout is kept, round-trips through the text, and keeps every other setting;
  - a refused table is written back until a layout is set;
  - an unbound button survives a save.
- **`routing/tests/capture.rs` (11),** wired in with `mod capture;` at the end of `routing/tests.rs`:
  - key presses, hotkeys and reserved keys included, go to the capture;
  - repeats and releases are ignored;
  - Escape cancels once;
  - every pad button but Guide goes to the capture, and Guide cancels;
  - pad releases are ignored;
  - stick motion goes to the capture;
  - a click cancels;
  - mouse motion, button releases, the wheel and text are ignored;
  - App events still go to `Application`.
- **`gui/tests/menu/controls.rs` (16),** wired in with `mod controls;` at the end of `gui/tests/menu.rs`. These drive egui and read the text drawn:
  - opening, Down through the rows, "Reset to defaults", and Back from both the item and `Gui::back`;
  - every row, its name and its chips in order;
  - Right to a chip and Enter removing it, then the focus on the row's "+ Add";
  - the prompt in place of the capturing row's chips, and no prompt without a capture;
  - the focus kept when a capture ends (nothing added, a new control, a move);
  - an unbound row;
  - the crowded page: Down to every row, Tab to every chip of a wrapped row and of the last row, labels on one line;
  - the 2× fit for the defaults, a crowded layout, and a capture on it.
- **Amended when wired,** since "Controls…" now comes before Back on the settings page:
  - **`gui/tests/menu.rs`:** `the_back_item_returns_to_the_main_page` presses Down 7 times, not 6, and the module doc names the rows before Back;
  - **`gui/tests/menu/palette.rs`:** `the_palette_row_sits_between_the_theme_row_and_back` presses Down 7 times to reach Back;
  - **`gui/tests/menu/scale.rs`:** `the_row_sits_between_the_palette_row_and_back` presses Down twice from the row.

After the implementation: **1,346 passed** (1,298 + 48).

**Not tested automatically, and why:**
- **The wiring in `Application`,** which review and the checklist cover:
  - starting and ending a capture, and calling `set_capture`;
  - the stick threshold for a captured push;
  - the "moved" and "reserved" notices, and a reserved key leaving the capture waiting;
  - saving through `set_bindings`, and rebuilding `Input`;
  - resetting.
- **That the routing's layer is chosen:** `Application` picks `Layer::Capture` while a capture is pending.
- **The look of the chips** in both themes.

**Manual checklist after the implementation** (release):
1. **The page:** "Controls…" from the settings page in a game and on the library. In both themes and at 2×, the page fits, the chips read clearly, and the prompt's second line is dim.
2. **Capturing** onto a button: a letter key, Left Ctrl (pressed as Ctrl+M), a pad button, East and Start, and a stick direction. Each appears as a chip at the end of the row.
3. **Cancelling** with Escape, Guide and a click: nothing changes, and the row's "+ Add" keeps the focus.
4. **A move:** K onto B gives the notice "K moved from A to B". **A reserved key:** F11 gives its notice, and the capture keeps waiting.
5. **Removing:** by Enter, South and a click. Removing every control from a button leaves the game unable to press it.
6. **Reset to defaults.**
7. **The file:** after each change `settings.toml` holds the new layout, and a relaunch keeps it. A refused `[bindings]` table is replaced on the first change.
8. **In a game:** the new layout works as soon as the menu closes.
9. **The log:** no warnings, and every run exits normally.

**Validation** (a throwaway reference in a scratch worktree on `0bbe26f`, with its own build folder, 2026-12-28):
- **The reference passes all 48 new tests and the 3 amended ones:** **1,346 passed with 104 ignored** in debug and release. fmt and strict Clippy are clean in both. The reference allows dead code, since it doesn't wire the capture into `Application`.
- **All 26 deliberate breaks fail at least one test:**
  - **`Bindings` (5):** a move that leaves the control on the old button, a move that names no button, a reserved control accepted, an emptied button kept, a control added at the front.
  - **Labels (3):** "Dpad", a lower-case position, "stick up".
  - **Settings (1):** `set_bindings` keeping the refused table.
  - **Routing (4):** repeats captured, Guide captured, a click not cancelling, no capture layer (hotkeys act).
  - **The page (13):**
    - Back focusing the first setting;
    - the page opening on Down's row;
    - "Reset to defaults" after Back;
    - no `scroll_to_me` on "+ Add", or not centred, or the scroll animated;
    - rows spaced 8;
    - the removed chip's place keeping the focus;
    - no prompt, or the chips still shown while capturing;
    - chips at 20 pt;
    - a scope per chip;
    - the page 600 wide.
- **Earlier survivors, resolved:** an earlier reference had `push_id` per row, `TextWrapMode::Extend` and `scroll_to_me` on chips, and remembered the row on "Add". Breaking each changed no result, because none was needed, so they were taken out of the reference rather than tested.

## G2b amendment: rows as bands, moved through row by row (agreed 2026-12-29, [#134](https://github.com/Lorithan/gameboy-emu/issues/134))

**Found by the user** with the Controls page in place (step 5):
- The chips run together, so it is hard to see where one button's row ends and the next begins.
- Up and Down move by position, from one row's chips into another's. The page only scrolls when the focus lands on a "+ Add", so a chip in another row can be focused off-screen.

The second was missed by the contract. Its tests reached chips only with Right and Tab from "+ Add", and `scroll_to_me` on chips was taken out of the reference because no test failed without it.

**Options considered:** separator lines (a weaker grouping, about 9 pt a row) and one line per row scrolling sideways (tidy, but it hides controls exactly when a button has many, and needs a nested scroll area per row). The user chose tinted bands and row-by-row movement.

**Decisions:**
1. **Bands:** each row is drawn on a filled band of its own, holding its name, "+ Add" and its chips, with a small gap between bands. Rows still wrap; nothing is hidden.
2. **Up and Down move by row:** from a row's "+ Add" or any of its chips, to the previous or next row's "+ Add".
   - Up from the first row stays where it is.
   - Down from the last row reaches "Reset to defaults", and Up from there reaches the last row's "+ Add".
3. **Left and Right move along the row:** "+ Add", then the chips in order, across wrapped lines, stopping at either end.
4. **Unchanged:** Tab and Shift+Tab (egui's order), the mouse, and the pad. The D-pad reaches egui as arrow keys, so it moves the same way as the arrows.

**Found by the reference** (hints; the tests pin the behaviour):
- **Taking over the arrows:** egui notes an arrow press when a frame starts and moves the focus by position when it ends. Within the frame, the page can read the press (`input.key_pressed(Key::ArrowDown)` with no modifiers), cancel egui's move with `memory.move_focus(FocusDirection::None)`, and `memory.request_focus(target)`. It works from the first frame of focus, unlike `set_focus_lock_filter`, which only takes effect after a widget has had the focus for a frame.
- **Knowing where the focus is:** collect each row's ids while drawing it ("+ Add" first, then its chips). After the rows, find the focused id among them, and from its row and position work out the target.
- **"Reset to defaults" is drawn after the rows,** so Down from the last row sets a flag that its button reads. Up from it needs the last row's "+ Add" id, kept from the rows.
- **Height:** bands with an inner margin of (6, 2) pt no longer fit the default page in a 2× window. Giving the rows' buttons padding (12, 4) instead of the theme's (16, 8) makes "+ Add" 31 pt tall rather than 39, so the defaults fit unscrolled again, with 4 pt between bands. Set it once on the scroll area's `ui`.
- **The band colour:** the reference used the text colour at 8% (`text_color().gamma_multiply(0.08)`), which is light on dark and dark on light in every theme. It hasn't been checked by eye; the checklist does.
- **`scroll_to_me` on chips** (centred) belongs back in. No test needs it, since every Up and Down now lands on a "+ Add" that scrolls itself. It keeps a chip in view when Left, Right or Tab walk along a row taller than the view.

**Tests: 9 new** in `gui/tests/menu/controls/rows.rs`, wired in with `mod rows;` at the end of `gui/tests/menu/controls.rs`:
- Down from every chip of a crowded layout reaches the next row's "+ Add", and from the last row's chips reaches "Reset to defaults";
- Up from every chip reaches the previous row's "+ Add", and from every "+ Add" too, with the defaults and crowded;
- Up from the first row stays, on "+ Add" or a chip;
- Up from "Reset to defaults" reaches Select's "+ Add";
- Right walks a wrapped row in order and stops at its end, and Left walks back to "+ Add" and stops there;
- each row's name sits on a filled band that holds its chips and no other row's name.

The 16 existing page tests are unchanged and pass with the amendment. After the implementation: **1,355 passed** (1,346 + 9).

**Checklist additions:**
- the bands are clearly visible and distinct in the dark and light themes at 2×, checked cropped and enlarged, with the focus highlight still clear on them. (Corrected 2026-12-30: the GUI has two themes; green is only the game image's palette.)
- the D-pad and the arrows move row by row on a crowded page, which scrolls with the focus.

**Validation** (a throwaway reference in a scratch worktree on `c4d2e8a`, 2026-12-29):
- 1,355 passed with 104 ignored in debug and release; fmt and strict Clippy clean, allowing dead code until step 6.
- **11 of 12 deliberate breaks fail at least one test:** no band fill; no row moves; egui's move not cancelled; Up from the first row going to its "+ Add"; Down from the last row staying; Left and Right by position; Right running on to the next row; Down landing on the next row's first chip; Up from Reset by position; taller bands; the theme's padding on "+ Add".
- **Survived (1):** no `scroll_to_me` on chips, as explained above.

### Follow-up: the bands' width, colour and alignment (2026-12-30)

**Found by the user, and a friend, with the bands in place:**
- the band colour blended with the window;
- the bands were as wide as their rows' content, so their widths varied;
- in a row, the name sat high, "+ Add" in the middle and the chips low;
- the bottom of the last band was shaded, as if cut off.

**Measured in a scratch copy of the user's code:**
- **The colour:** at 8%, the band was about 10 steps lighter than the window in the dark theme. The user chose a stronger tint (0.15 to 0.2) by eye.
- **The width:** a `Frame` shrinks to its content. `ui.set_min_width(ui.available_width())` at the start of each band (done by the user) makes every band the page's width.
- **The alignment:** the name's box was `interact_size.y` tall (23 pt), "+ Add" 31 pt, the chips 26 pt, and the chip area's layout aligned its chips to the top of the space the row gave it. Each sat at a different height.
- **The shading:** it was egui's scroll fade, not clipping. egui draws it whenever a scroll area's content is taller than the area. Every frame, `scroll_to_me(Some(Align::Center))` on Up's "+ Add" asked egui to scroll a page with nowhere to go, and egui then treated the page as scrollable and faded its last band. Two default rows (Down and Right) also wrapped, by about 17 pt.

**Decided (the user asked for the fix):**
1. Every band is the page's width.
2. A row's name, "+ Add", the chips' text and the capture prompt share one centre line.
3. With the default layout no row wraps, and the page doesn't scroll.
4. On a page that does scroll, the focused row is scrolled into view, just into view rather than centred.

**Found by the reference** (hints):
- **One height for the row:** `ui.text_style_height(&TextStyle::Button) + 2.0 * ui.spacing().button_padding.y`, the height of "+ Add". Use it for the name's `add_sized` box and the chip area's height.
- **The chip line centred:** the chip area's layout is `left_to_right(Align::Center)`. A chip's text follows its layout's cross alignment, and `Button` has no setting of its own.
- **The prompt on the line:** the first line of the prompt goes in `allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::left_to_right(Align::Center), …)`.
- **No wrapping with the defaults:** the chips' padding (6, 4) rather than (8, 4), and 4 pt between chips (`item_spacing.x`) rather than 8. This wins about 30 pt, and Down's row then ends 11 pt short of the band's edge.
- **`scroll_to_me(None)`** on "+ Add" and on the chips, rather than centred. Centring was needed while Down moved by position, which only reaches widgets egui can see. The page now chooses the target by id, so "just into view" is enough, and it doesn't fade a page that fits.
- **Not needed:** `horizontal_top` and a `min_size` on the chips. Once every part is centred on the row's height, both change nothing.
- **Keep `.animated(false)`:** the focused-row test fails with the scroll animated. That may be only the test's clock, but there's nothing to gain from the animation here.

**Tests: 6 new** in `gui/tests/menu/controls/bands.rs`, wired in with `mod bands;` at the end of `gui/tests/menu/controls.rs`:
- every drawn band has the same width, with the defaults and crowded;
- with the defaults, each row's name, "+ Add" and every chip share one centre line (so no default row wraps);
- a wrapped row's first line shares its name's centre line;
- the capture prompt shares its row's centre line;
- the default page draws no scroll fade over any band;
- on the crowded page, the focused row's "+ Add" is inside the scroll area, after moving down to the last row and back up.

After the implementation: **1,361 passed** (1,355 + 6).

**Validation** (the user's code with a reference fix, in a scratch worktree on `b742add`, 2026-12-30):
- 1,361 passed with 104 ignored in debug and release; fmt and strict Clippy clean, allowing dead code until step 6.
- **All 10 deliberate breaks fail at least one test:**
  - the user's code before the fix, which fails 3 tests;
  - "+ Add" centred again;
  - no `scroll_to_me` on "+ Add";
  - the scroll animated;
  - bands at their content's width;
  - the name's box at `interact_size.y`;
  - the chip line aligned to the top;
  - the chips' old padding;
  - the chips' old spacing;
  - the prompt at the top of its row.
- The fade test was first written to look for clipped bands. It passed against the user's code, because nothing was clipped, so it was rewritten to look for the fade, which is what the screenshot showed.

## G2b amendment: a captured key is committed on release (agreed 2026-12-31, [#134](https://github.com/Lorithan/gameboy-emu/issues/134))

**Found by the keyboard checklist** (2026-12-30): Ctrl+M captures Left Ctrl, as decision 5 says, but the game is then muted too, and `muted = true` is saved. The capture ends on the Ctrl press, so the M that follows is no longer captured. It goes to the normal routing as the Ctrl+M hotkey. Any chord does the same: Ctrl+P pauses and Ctrl+O opens the file dialog.

**Options considered:**
- accepting it and rewording decision 5;
- swallowing every key until all keys are released, after the capture has ended. That needs SDL's held-key state and a second state after the capture.

The user chose commit-on-release.

**Decisions** (amending decision 5):
1. **A key is committed when it is released,** not when it is pressed:
   - The first key pressed during a capture becomes the **pending key**. The prompt stays as it is, and the capture keeps taking the input.
   - When the pending key is released, it is applied as a captured control is today: added, moved with its notice, or refused as reserved.
2. **While a key is pending,** every other key press and release is taken by the capture and ignored. Hotkeys don't apply, so Ctrl+M captures Left Ctrl and nothing else happens. The other keys can be released in any order.
3. **A key release with nothing pending is ignored.** That covers the Enter that pressed "+ Add", whose release arrives during the capture.
4. **A reserved key** (F11, keypad +, keypad −) is refused on its release with the same notice. Nothing is pending afterwards, and the capture keeps waiting.
5. **Escape, Guide and a click still cancel on the press,** pending key or not. A key still held then is released after the capture, as an ordinary key release.
6. **Pad buttons and stick pushes are still committed on the press.** No hotkey is on the pad, and the capture handles only Guide specially. A pad press while a key is pending commits the pad control and ends the capture; the key is released after it.
7. **Losing the window's focus drops the pending key,** since its release may never arrive. The capture keeps waiting.
8. **Unchanged:** repeats are ignored; no timeout; the prompt and its text.

**Interface** (agreed 2026-12-31; the names are the user's to change):
- A small type for the keyboard side of a capture, for example `Capture` in a new `frontends/sdl/src/capture.rs`. `Application` keeps one in place of `capture: Option<Button>`:
  - `Capture::new(button)` and `button()`: `Application` needs the button for `bindings.add` and `gui.set_capture`.
  - `key_down(scancode)`: holds the key if nothing is pending.
  - `key_up(scancode) -> Option<Scancode>`: the key to commit, when the pending key is released; nothing is pending afterwards.
  - `drop_pending()`: on `WindowEvent::FocusLost`.
- No accessor for the pending key: nothing outside the type needs it, and the tests observe it through `key_up`.
- **Why a type:** the pending rules (decisions 2, 3, 4 and 7) are the part that can go wrong, and as a type they are pure. `Application`'s `Route::Capture` arm stays small: a key press goes to `key_down`, a key release to `key_up`, and what `key_up` returns goes into the existing `bindings.add` path.
- **Routing:** `capture()` sends key releases to `Route::Capture`, Escape's included. `Application` ignores those that `key_up` doesn't return.

**Tests: 9 new and 1 split** (written 2026-12-31):
- **`routing/tests/capture.rs`, amended:**
  - `key_repeats_and_releases_are_ignored` becomes `key_repeats_are_ignored`, with only the three held keys.
  - New: `key_releases_go_to_the_capture`, for K, Return, Left Ctrl, M and Escape released.
  - The module comment changes to match.
- **`capture/tests.rs`, new**, wired in with `#[cfg(test)] mod tests;` at the end of `capture.rs`:
  - a key is committed when it is released, not before;
  - a release of another key commits nothing;
  - a release with nothing pending commits nothing (the Enter that pressed "+ Add");
  - a chord commits its first key: Left Ctrl, then M; releasing M commits nothing, releasing Left Ctrl commits it;
  - the same chord released in the other order commits Left Ctrl;
  - after a commit nothing is pending, and a second key can be captured, as after a refused F11;
  - dropping the pending key: its release commits nothing, and the next key is captured;
  - the button is kept;
  - dropping with nothing pending changes nothing.

After the implementation: **1,371 passed** (1,361 + 10). Until then, `key_releases_go_to_the_capture` fails, and the `Capture` tests aren't compiled.

**Validation** (a throwaway reference in a scratch worktree on `aee5623`, 2026-12-31):
- 1,371 passed with 104 ignored in debug; the reference allowed dead code, since it doesn't wire `Capture` into `Application`.
- **All 6 deliberate breaks fail at least one `Capture` test:** any release committing the pending key; a later key replacing the pending one; the commit leaving the key pending; `drop_pending` doing nothing; a release with nothing pending committing; the button not kept.
- Key releases still ignored by the routing (the code before the amendment) fails `key_releases_go_to_the_capture`.

**Checklist additions:**
- Ctrl+M captures Left Ctrl; the game is not muted, and `muted` is unchanged in the file. Ctrl+P and Ctrl+O capture Left Ctrl too, without pausing or opening the file dialog.
- The chip appears when the key is released.
- F11 is refused on release, without going fullscreen, and the capture keeps waiting.
- Holding a key, switching to another window and back: the capture is still waiting, and nothing was added.
- Pad buttons and stick pushes are still committed on the press (the user, with a pad).

### Follow-up: a key held while the window loses focus (agreed 2026-12-31)

**Found by the checklist** (release, `4f5c430`): with G held during a capture, minimizing the window and restoring it added G to the button. Decision 7 says the pending key is dropped.

**Why:** when the window loses the keyboard focus, SDL first sends a release for every held key, then `SDL_EVENT_WINDOW_FOCUS_LOST` (`SDL_SetKeyboardFocus` calls `SDL_ResetKeyboard` before it sends the window event, in SDL 3.4.20's `src/events/SDL_keyboard.c`). So `key_up` commits the held key before `drop_pending` runs on `FocusLost`.

It matters most for **Alt+Tab** during a capture: Alt becomes the pending key, and the release SDL sends on the way out binds Left Alt. Committing on the press did the same, so it isn't a regression, but the amendment says it shouldn't happen.

**Options considered:**
- telling SDL's releases apart by their keyboard id (`SDL_GLOBAL_KEYBOARD_ID`, 0): on Windows, real keys can carry id 0 too unless raw input is on;
- accepting it and amending decision 7.

The user chose the keyboard focus check.

**Decided:**
1. **A key release that arrives while no window has the keyboard focus drops the pending key** and commits nothing. SDL has already cleared the focus when `Application` handles the releases it sent, so they are recognised by that.
2. **`drop_pending` on `FocusLost` stays,** as a backstop.
3. **Unchanged:** `Capture` and its tests, and the routing. The check belongs to `Application`, which owns the SDL context.

**Hints:**
- `Sdl::keyboard().focused_window_id()` (`SDL_GetKeyboardFocus`) is `None` when no window has the keyboard focus. `Application` already keeps the `Sdl` as `_sdl`; rename the field once it is used, or keep the `KeyboardUtil`.
- In the `Route::Capture` arm, a `KeyUp` with no focus calls `drop_pending()` instead of `key_up`.
- **The limit:** if the focus is lost and regained before `Application` handles the release, the focus is back and the key is committed. That needs both changes within one batch of events, so it's left alone.

**Tests:** none automated. The keyboard focus is SDL's state, and a fake for it would shape `Application` around a test. The checklist covers it:
- holding an unbound key (G) during a capture, minimizing and restoring the window: the capture is still waiting, and nothing was added;
- Alt+Tab during a capture, then back: nothing was added, and the capture is still waiting;
- a normal capture after that still commits on release.

### Follow-up: the focused row's whole band in view (2026-12-31)

**Found by the keyboard checklist** (2026-12-30): on a crowded page, with Select's "+ Add" focused, Select's second line of chips stayed under the scroll fade. `scroll_to_me(None)` on the focused widget scrolls only as far as that widget, and "+ Add" is on the band's first line.

**Decided** (the user asked for the fix): when any of a row's widgets has the focus, its whole band is scrolled just into view, wrapped lines included.

**How:** `Frame::show` returns the band's response. After a row is drawn, if the focused id is one of the row's ids, `ui.scroll_to_rect(band.response.rect, None)`. egui keeps the last scroll request of a frame, so the band's request takes over from the widgets' `scroll_to_me`.

**Tests: 1 new** in `gui/tests/menu/controls/bands.rs`: on the crowded page, moving down through every row and back up, the focused row's whole band is inside the scroll area. It fails without the fix, going down to a wrapped row. After the fix: **1,372 passed**.

**Checked by eye** (release, 4×, dark): Down to Select shows its band whole above "Reset to defaults", and Up to Right doesn't move a page that already shows it.

## G2b result (2026-12-31, [#134](https://github.com/Lorithan/gameboy-emu/issues/134))

**Who wrote what:** the user wrote the implementation:
- `Bindings::add` and `remove`, `Control::label`, `Settings::set_bindings`;
- the capture routing layer, the Controls page, and its bands and row-by-row arrows;
- the wiring into `Application`;
- `Capture` and commit-on-release, and the keyboard focus check.

At the user's request the assistant gave code for the page's layout, the arrow handling, the band colour, the alignment fix and the band scroll. The assistant wrote and wired the tests.

**Commits:**
- decisions and contract: `0bbe26f`, `43ee310`, `d0ec0f2`;
- steps 1–5: `77f4c62`, `4c5cd9f`, `72debec`, `c4d2e8a`;
- the bands amendment: `05db7ad`, `b742add`, `82f2df2`, `bac4321`;
- step 6, the wiring: `8953822`;
- commit-on-release: `aee5623`, `5d29d78`, `186aa85`, `4f5c430`, with its focus follow-up `99b91e7`, `262bce9`;
- the whole band in view: `88c8f37`, `8875e01`.

**Review rounds fixed:**
- `add` with the wrong signature, then a move that left the control on its old button;
- labels from the file form ("a", "Dpad");
- an unreachable match arm;
- the theme arm below the capture arm in the routing;
- notices in the file form ("key:K") rather than the label;
- the capture ended on Back rather than when the menu closes;
- unchanged layouts applied and saved;
- `Capture::key_down` replacing the pending key, which would have broken chords.

**Tests: 74 new and 4 amended.**
- **The contract:** 48 new and 3 amended (`bindings/tests/changes.rs`, `input/tests/labels.rs`, `settings/tests/controls.rs`, `routing/tests/capture.rs`, `gui/tests/menu/controls.rs`).
- **The bands amendment:** `controls/rows.rs` 9, `controls/bands.rs` 6.
- **Commit-on-release:** `capture/tests.rs` 9, and the routing release test split in two.
- **The whole band:** 1 in `controls/bands.rs`.

Each set was checked against a scratch reference with deliberate breaks before the implementation.

**Checks** (at `8875e01`):
- **1,372 passed with 104 ignored** in debug and release (1,298 + 74);
- fmt and strict Clippy clean in both, with no dead-code allowance;
- all 20 fixture scripts pass.

**Manual checklist.** The assistant drove the keyboard and mouse in release builds (2026-12-30 at `8953822`; the amendment's lines 2026-12-31 at `4f5c430` and `262bce9`). Only the window's client area was captured. The user's `settings.toml` was restored byte for byte after each run. Pokemon Red was played from a scratch copy, so the user's saves are unchanged. The user did the pad checks.
1. ✅ **The page**, from the library and from a game. It fits at 2× and 4×. Checked cropped and enlarged in both themes at 2×: the bands are visible, the focus is clear on them, and the prompt's second line is dim.
2. ✅ **Capturing:**
   - Q, and Left Ctrl as Ctrl+M, Ctrl+P and Ctrl+O, with no mute, pause or file dialog. Ctrl+P was also checked in a game, which kept running.
   - A pad button (West), East, Start and a stick push (the user).
   - Each chip appears at the end of its row, a key's on its release.
3. ✅ **Cancelling** with Escape, a click (the chip clicked was not removed) and Guide (the user). Nothing changes, and "+ Add" keeps the focus.
4. ✅ **Notices:**
   - "K moved from A to B", "Q moved from Up to Start" and "Left Ctrl moved from Up to Down";
   - "F11 is reserved", on F11's release, with no fullscreen; the capture keeps waiting.
5. ✅ **Removing** by Enter, a click and South (the user); the focus returns to the row's "+ Add". Emptying A saves `a = []`, and the game then ignores X.
6. ✅ **Reset to defaults**, saved and applied in the game at once.
7. ✅ **The file:**
   - saved after every change and kept after a relaunch;
   - a refused table (Escape on A) gives its notice, stays in the file, and is replaced by the defaults plus the change on the first change.
8. ✅ **In a game:** a layout changed in Pokemon Red works as soon as the menu closes, and unbound keys do nothing.
9. ✅ **The log:** no warnings in 12 runs; every run exited normally. The only ERROR was the refused table's notice, set up on purpose.
10. ✅ **Crowded page:**
    - the arrows move row by row, along wrapped rows, and to and from Reset;
    - after the follow-up, the focused row's whole band scrolls into view.
11. ✅ **Window focus:**
    - an unbound key held while the window was minimized, or during Alt+Tab, isn't captured, and the capture keeps waiting;
    - the next key is captured normally.

**Findings, all resolved in G2b:**
- **A. Ctrl+M captured Left Ctrl and then muted:** fixed by committing a key on its release (amendment of 2026-12-31).
- **B. SDL releases every held key before the window's focus-lost event,** so a key held while switching windows was committed: fixed by the keyboard focus check (follow-up of 2026-12-31).
- **C. The crowded page's last band was half hidden** when focused: fixed by scrolling the whole band into view (follow-up of 2026-12-31).
- **D. Not reproduced:** once, Q as Start did nothing on Pokemon Red's title. Three repeats with the same layout and keys worked. It was most likely the driver's keys going to another window; the driver now checks the window is in front before every step.

**Left for later:** icons for the buttons and pad controls ([#140](https://github.com/Lorithan/gameboy-emu/issues/140)).

## #140 decisions: icons on the Controls page (agreed 2026-12-31, [#140](https://github.com/Lorithan/gameboy-emu/issues/140))

Follow-up to G2b. The issue was raised on 2026-12-28 with a proposed approach; these decisions settle it. Two of its assumptions changed with G2b: the GUI has two themes (dark and light), not three, and the default rows have little room to spare.

1. **Pad icons show the button's position,** not the connected pad's labels.
   - Bindings are stored by position (`pad:south` is the same button on every pad), so no pad needs to be connected and there is no fallback case.
   - Pad labels would mislead: an Xbox pad's bottom button says "A", but it is the Game Boy's B by default.
   - SDL's labels (`SDL_GetGamepadButtonLabelForType`) are left out; they could be added later as a hint.
2. **The icon replaces the words "Pad" and "Stick" in the chips:**
   - pad buttons show the icon and the position: "South ×", "D-pad down ×", "Left shoulder ×";
   - stick directions show the icon and the direction: "Down ×";
   - keys stay text only. In Down's row, the Down arrow key's chip and the stick's both read "Down ×"; the icon tells them apart;
   - notices keep the full `label()` ("Pad South moved from A to B"), since they have no icon.
3. **Game Boy button icons sit before each row's name,** in a name column widened from 56 pt by 20 pt.
4. **Painted with egui shapes, in code;** no SVGs, no icon set, no new dependency.
   - **Why:** the shapes are simple; they follow the button's text colour, focus included, in both themes; they are tessellated at the window's scale, so they stay sharp at every size; SVGs would need `egui_extras`' `svg` feature (`resvg`, `usvg`, `tiny-skia`) and textures. A free set (such as Kenney's CC0 input prompts) has its own console-specific style, scales as textures, and would be a third-party asset needing its source and license recorded.
   - **How:** a chip is `Button::new((icon, text))`, where the icon is an `Atom::paint(size, |ui, args| …)` that paints into `args.rect` in `args.fallback_text_color` (egui 0.38).
   - **Generic shapes,** not copies of any console's or controller's artwork, one size (16 pt square, the chip text's size).
5. **Which controls get their own icon:**
   - **Game Boy buttons, all eight:** a D-pad cross with the pressed arm filled for the directions; circles with the letter for A and B; slanted pills for Start and Select.
   - **Pad, own icons:** the four face buttons (a diamond of four dots, the pressed one filled); the four D-pad directions (a cross, that arm filled); both shoulders; both stick clicks; Start; Back.
   - **Stick directions, own icons:** a circle with an arrow, one per direction.
   - **One shared generic pad icon:** Misc 1–6, the four paddles and the touchpad; their text tells them apart. Guide is reserved and never shown.

**Measured** (a throwaway change in a scratch worktree on `602cadd`: 16 pt placeholder icons in every pad and stick chip with "Pad" and "Stick" dropped, and in a 76 pt name column):

| Row (defaults) | Room after the last chip, now | With icons |
|---|---|---|
| Up | 75.7 pt | 81.6 pt |
| Down | 16.9 pt | 22.1 pt |
| Left | 58.1 pt | 61.8 pt |
| Right | 29.7 pt | 33.4 pt |
| A | 210.2 pt | 200.6 pt |
| B | 200.8 pt | 191.3 pt |
| Start | 204.4 pt | 194.8 pt |
| Select | 76.9 pt | 65.1 pt |

- Every default row stays on one line; the tightest, Down, gains 5.2 pt. The crowded layout wraps as before.
- Three existing tests fail with the change, all by looking for a chip's old text ("Pad D-pad up ×"): `the_page_shows_every_row_with_its_chips_in_order`, `each_row_sits_on_a_band_of_its_own` and `a_rows_name_add_and_chips_share_one_centre_line`. They are amended in the test contract. Chip text is no longer unique within a row ("Up ×" twice in Up's), so the amended tests find chips by order.

**Evidence of completion** (the test contract details it):
- pure tests that each Game Boy button, the common pad buttons and the stick directions map to distinct icons, and the rare pad buttons to the shared one;
- each chip's and row name's icon is drawn to the left of its text, on the same centre line;
- G2b's fit, wrapping and centre-line tests keep passing, amended for the new chip text;
- every icon checked by eye, cropped and enlarged, in both themes at 2×.

## #140 test contract (agreed 2026-12-31, [#140](https://github.com/Lorithan/gameboy-emu/issues/140))

**Interface** (agreed 2026-12-31; the names are the user's to change; the tests need only what is listed):
- **`Control::short_label(&self) -> String`** in `input.rs`, the chip's text:
  - keys: the same as `label()` ("K", "Left Ctrl");
  - pad buttons: the position name with its first letter capitalised, "dpad" written "D-pad" ("South", "D-pad down", "Left shoulder", "Start", "Misc1", "Touchpad");
  - stick directions: the direction ("Up", "Down").
  - `label()` is unchanged; notices keep using it.
- **A new `icons.rs`** in the frontend, with:
  - `Icon`: `Copy`, `PartialEq`, `Eq` and `Debug`. Its variants are the user's choice; the tests only compare icons;
  - `Icon::for_button(button) -> Icon`: the eight Game Boy buttons;
  - `Icon::for_control(control) -> Option<Icon>`: `None` for keys;
  - `Icon::paint(self, painter: &egui::Painter, rect: egui::Rect, color: egui::Color32)`: draws inside `rect`, in `color`;
  - `ICON_SIZE`: 16 pt, the square an icon is drawn in.
- **On the page:**
  - a pad or stick chip is `Button::new((icon, text))`, its icon an `Atom::paint` of `ICON_SIZE` that calls `paint` with `args.rect` and `args.fallback_text_color`;
  - a row's name has its icon before it, in an 80 pt name column. (76 pt, as first proposed, is too narrow: "Select", its icon and the 8 pt gap come to 78.3 pt, which pushed Select's "+ Add" out of line. Found by test 15 against the reference.)

**Tests: 15 new, 3 amended.**

`icons/tests.rs` (new, 7), wired with `#[cfg(test)] mod tests;` at the end of `icons.rs`:
1. the eight Game Boy buttons have eight different icons;
2. keys have no icon (letters, arrows, modifiers, Return, Escape);
3. the fourteen common pad buttons have fourteen different icons: the four face buttons, the four D-pad directions, both shoulders, both stick clicks, Start and Back;
4. the rare pad buttons (Misc 1–6, the four paddles, the touchpad) share one icon, different from every common one;
5. the four stick directions have four different icons, none the same as a pad button's;
6. every icon (each Game Boy button's and each control's) draws something, all of it inside its rect;
7. every icon draws only in the colour it is given (or transparent), so it follows the theme and the focus.

Tests 6 and 7 paint into a bare `egui::Context`'s painter and read the shapes back.

`input/tests/short_labels.rs` (3 new), wired with `mod short_labels;` at the end of `input/tests.rs` (`labels.rs` is already wired, and `short_label` doesn't exist yet):
8. a key's short label is its label;
9. a pad button's short label is its position: South, East, "D-pad up", "Left shoulder", Start, Back, Misc1, Touchpad;
10. a stick direction's short label is its direction.

`gui/tests/menu/controls/icons.rs` (new, 5), wired with `mod icons;` at the end of `gui/tests/menu/controls.rs`. An icon is read back as the non-text shapes no larger than `ICON_SIZE`; chip frames and bands are larger:
11. every pad and stick chip shows its short label, with an icon to the left of the text, inside the chip, on the text's centre line (defaults);
12. key chips draw no icon;
13. every row's name has an icon to its left, on the name's centre line;
14. an icon takes its chip's text colour, focused and unfocused, in the dark and light themes;
15. every row's name and its icon fit before its "+ Add", every row's "+ Add" starts at the same place, and no default row wraps. (G2b's tests of the scroll fade and the 2× fit run with the icons in place too.)

Amended (finding chips by their new text, and by order, since "Up ×" now appears twice in Up's row):
- `controls.rs`: `chip()` uses `short_label`; `the_page_shows_every_row_with_its_chips_in_order` looks for each chip after the previous one;
- `controls/bands.rs`: `chip()` uses `short_label`; `a_rows_name_add_and_chips_share_one_centre_line` is otherwise unchanged;
- `controls/rows.rs`: `each_row_sits_on_a_band_of_its_own` finds chips the same way.

After the implementation: **1,387 passed** (1,372 + 15).

**Written** (2026-12-31): the three new files are committed unwired. The amendments and the two `mod` lines change wired files, which would not compile before `short_label` exists, so they are applied when the tests are wired.

**Validation** (a throwaway reference in a scratch worktree on `77a683b`, 2026-12-31):
- **1,387 passed with 104 ignored** in debug and release; strict Clippy clean.
- **All 17 deliberate breaks fail at least one test:**
  - **the mapping:** A and B sharing an icon; keys given an icon; two common pad buttons sharing; a rare pad button with its own icon; a stick direction sharing the D-pad's icon;
  - **painting:** an icon drawn outside its rect; part of an icon in a fixed colour; an icon that draws nothing;
  - **labels:** `short_label` keeping the first letter's lower case;
  - **chips:** no icons; the icon after the text; icons in the resting text colour rather than the button's; the long label kept; icons larger than `ICON_SIZE`;
  - **names:** no icons; the icon after the name; a name column too narrow.
- **Found by the tests:** the 76 pt name column was too narrow (see the interface above).
- **Found at wiring** (2026-12-31): the user's icons draw letters ("A", "L") as text, which the reference didn't. The page tests then took the A icon's letter for the row's name. Text shorter than `ICON_SIZE` now counts as part of an icon, which also brings icon letters under the colour test. Rechecked against the user's code: names without icons, and a letter in a fixed colour, both fail.

**Manual checklist** (release):
1. Every icon, cropped and enlarged, in both themes at 2×: the eight Game Boy buttons, every common pad button, the stick directions and the shared icon (set `pad:misc1` and `pad:touchpad` in `settings.toml`). Each is recognisable, and the common ones are told apart at a glance.
2. A focused chip's icon is as clear as its text.
3. The default page fits at 2× unscrolled; a crowded page wraps and scrolls as before.
4. Notices still use the full name ("Pad South moved from A to B").

## #140 result (2026-12-31, [#140](https://github.com/Lorithan/gameboy-emu/issues/140))

**Who wrote what:** the user wrote the implementation: `Control::short_label`, `icons.rs`, the name column and the chips' icons. At the user's request the assistant gave code for `icons.rs` and for the Select outline. The assistant wrote and wired the tests.

**Commits:**
- decisions and contract: `e3fe649`, `77a683b`, `83c37ef`;
- the implementation and wiring: `07bbb42`;
- the Select outline: `9adf7cf`.

**Tests: 15 new and 3 amended,** as the contract lists (`icons/tests.rs` 7, `input/tests/short_labels.rs` 3, `gui/tests/menu/controls/icons.rs` 5). One test helper was corrected at wiring (see "Found at wiring" above).

**Checks** (at `9adf7cf`):
- **1,387 passed with 104 ignored** in debug and release (1,372 + 15);
- fmt and strict Clippy clean in both;
- all 20 fixture scripts pass (at `07bbb42`; `9adf7cf` changes only the Select icon).

**Manual checklist.** The assistant drove the keyboard and mouse in release builds on 2026-12-31. Only the window's client area was captured. A test `settings.toml` bound every icon at once: all fourteen common pad buttons, the four stick directions, and Misc1 and Touchpad for the shared icon. The user's file was restored byte for byte after each run.
1. ✅ **Every icon**, cropped and enlarged, at 2× and 4× in both themes.
   - At 4× (16 px) every icon is recognisable, and the pairs are told apart at a glance: D-pad and face directions, stick directions, the shoulders, stick clicks, and play and back.
   - At 2× (8 px) the kinds still differ and the D-pad's pressed arm shows. The finer detail fades: the face buttons' dot, the A, B, L and R letters, and the thin outlines (faintest in the dark theme). The text beside every icon carries the meaning, so this is accepted as it is.
2. ✅ **A focused chip's icon** takes the focused text colour with its label, clear in both themes.
3. ✅ **The default page fits at 2×** unscrolled. A crowded page wraps its chips under the names, and the focused row's band scrolls fully into view.
4. ✅ **Notices** keep the full label: "K moved from A to Up" was seen. A pad's notice wasn't driven, since only keys can be sent; both notices are built from `label()` (`lib.rs`).

**Findings:**
- **A. The Select icon read as a chain link:** its outline was two lines and two full circles, whose inner halves showed. Fixed in `9adf7cf` by one closed path around the pill; rechecked at 2× and 4× in both themes.
- **B. Binding Guide is refused** ("pad:guide is reserved"), as agreed in G2b; the test file was corrected.
- **C. Triggers can't be bound,** and the right stick isn't read at all: SDL reports triggers as axes, and only the left stick's axes are handled. This is new work, not part of #140: [#141](https://github.com/Lorithan/gameboy-emu/issues/141) (see the next section).

## Right stick and triggers: decisions (proposed 2026-12-31, partly agreed 2026-12-31, [#141](https://github.com/Lorithan/gameboy-emu/issues/141))

**The problem.** SDL reports both sticks and both triggers as `GamepadAxisMotion`. `Stick::motion` handles only `LeftX` and `LeftY` and ignores every other axis. So the right stick and the triggers can't be bound, captured or used in a game. This was found in the #140 checks.

**Agreed (the user, 2026-12-31):**
1. **One struct for a gamepad's axes.** It holds both sticks and both triggers, and replaces `Stick` in `Application`'s `gamepads` map. Every axis event goes through it, and it reports which controls were released and pressed.
2. **Icons show the stick's side as well as its direction.**
3. **The settings file:**
   - `left_stick:up` … `right_stick:right`, and `trigger:left`, `trigger:right`. The user preferred a kind for each stick (`lstick:` or `left_stick:`) to `stick:left up`. The assistant chose `left_stick:` because it reads without a key for anyone editing the file.
   - The existing `stick:up` form is still read, as the left stick, because the user's current file uses it. Each save writes the new form.
4. **Short labels**, for chips: "L up", "R right" and so on. They carry the side because at 2× an icon's letters can't be read (#140 result).
5. **Order:** #141 comes before #139, while the user is working on the controls.

**Proposed:**
6. **Controls.** `Control::Stick` carries a side and a direction. A new `Control::Trigger(Side)` covers the triggers. Both are digital: pressed past a threshold and released below a lower one. The triggers reuse the stick's values (press at 16,384, release at 13,107). A trigger runs only from 0 up, so it has no direction to resolve.
7. **The other labels:**
   - **Full labels**, for notices: "Left stick up", "Right stick left", "Left trigger", "Right trigger".
   - A trigger's short label is "Left trigger" or "Right trigger", like "Left shoulder".
   - The stick clicks keep "Left stick" and "Right stick".
8. **Icons:**
   - `Icon::Stick(Side, Direction)`: the ring with its head pushed to one side, plus the side, for example an L or R on the side away from the head.
   - `Icon::Trigger(Side)`: a shape distinct from the shoulder bumper, for example taller and curved, with L or R.
   - The #140 rules still hold: each common control has its own icon, and each icon is drawn only in the colour it is given.
9. **Menus.** The left stick still moves through the menus, as before. The right stick and the triggers do nothing there, so a resting or drifting right stick can't move the focus.
10. **Edge cases:**
   - Some pads report a trigger as a button rather than an axis. SDL's gamepad mapping makes them axes, so nothing extra is needed.
   - When a pad is unplugged, its held triggers are released, as its buttons and stick directions are today (`Session`'s `GamepadRemoved` arm matches `Control::Pad` and `Control::Stick`; `Control::Trigger` joins them).

**Still proposed:** 6–10, to be confirmed with the test contract. The issue stays in M8.

## #141 test contract (agreed 2026-12-31, [#141](https://github.com/Lorithan/gameboy-emu/issues/141))

The user agreed decisions 6–10 as proposed on 2026-12-31, so every decision above is now agreed.

**Interface** (proposed; the user implements it):
- **`input::Side { Left, Right }`.** `Control` uses it, and `icons.rs` reuses it in place of its own `Side`.
- **`Control::Stick(Side, StickDirection)`** and **`Control::Trigger(Side)`**.
- **`Control::is_gamepad(&self) -> bool`:** false for a key, true for every other control. It was first named `from_gamepad`; strict Clippy refuses a `from_` method that takes `self` (`wrong_self_convention`).
  - `Session`'s `GamepadRemoved` arm calls it in place of its `matches!` list.
  - An exhaustive match makes the compiler flag the next new variant. Today's list would quietly miss it, as it would miss `Trigger`.
- **`GamepadAxes` (`Default`) replaces `Stick`.** `motion(&mut self, axis: gamepad::Axis, value: i16) -> AxisChange`.
- **`AxisChange { released: Option<Control>, pressed: Option<Control> }` replaces `StickChange`.** A single axis event releases at most one control and presses at most one: a flick across one stick axis does both.
- **Thresholds:** `STICK_PRESS` and `STICK_RELEASE` keep their names and values, and apply to the triggers too. SDL gives a trigger 0 to 32,767. A value below zero counts as released.
- **`gui::axis_key(control: Control) -> Option<egui::Key>` replaces `stick_key`.** The left stick's directions give the arrow keys; every other control gives `None`. `Gui::push_stick` takes an `AxisChange` (renaming it is the user's choice).
- **Icons:** `Icon::Stick(Side, Direction)` and `Icon::Trigger(Side)`.
- **The default layout** still binds only the left stick; `DEFAULT_STICK_BINDINGS` is unchanged.

**New tests: 22**: 20 in four new files committed unwired, and 2 in wired files.

`input/tests/axes.rs` (7): `GamepadAxes` beyond the left stick.
1. the right stick presses and releases its four directions at the same thresholds, with up negative on Y;
2. a flick across the right stick releases one side and presses the other;
3. the sticks are independent: a direction held on one stick stays held while the other stick moves, and the same direction on each is a different control;
4. a trigger presses at `STICK_PRESS`, holds between the thresholds, releases below `STICK_RELEASE`, and repeated motion reports nothing new;
5. the triggers are independent of each other and of the sticks;
6. a value below zero presses nothing and releases a held trigger;
7. a bound trigger and a bound right-stick direction press their buttons through `Input`, and share a button with a key as other controls do.

`bindings/tests/axis_names.rs` (7):
1. all eight stick directions have a name both ways (`left_stick:up` … `right_stick:right`);
2. both triggers have a name both ways (`trigger:left`, `trigger:right`);
3. `stick:up` … `stick:right` read as the left stick and are written in the new form;
4. axis names are read case-insensitively (`Left_Stick:Up`, `TRIGGER:Right`, `Stick:Up`);
5. unknown axis names are errors: `left_stick:`, `right_stick:north`, `trigger:`, `trigger:up`, `trigger:middle`, `lstick:up`, `stick:left up`, `right stick:up`, `pad:left trigger`;
6. the default layout binds the left stick's four directions and no right-stick direction or trigger;
7. only keys are not gamepad controls: `is_gamepad` is false for every key tried, and true for every pad button, stick direction and trigger.

`input/tests/axis_labels.rs` (4):
1. a stick direction's label names its side: "Left stick up", "Right stick right";
2. a trigger's label is "Left trigger" or "Right trigger";
3. a stick direction's short label is its side's letter and the direction: "L up", "R right";
4. a trigger's short label is its label.

`icons/tests/axes.rs` (2):
1. the eight stick directions have icons of their own, unlike each other and unlike every pad button's;
2. the two triggers have icons of their own, unlike each other, the shoulders, and every other pad and stick icon.

The existing paint tests (inside the rect, only the given colour) cover the new icons, because `every_icon()` is amended to list them.

**New tests in wired files** (applied at wiring, with the amendments):
- `gui/tests.rs`: `the_right_stick_and_the_triggers_send_nothing`. `axis_key` is `None` for the right stick's four directions, both triggers, a key and a pad button.
- `gui/tests/menu/controls/icons.rs`: `right_stick_and_trigger_chips_show_their_short_labels_with_an_icon`. A layout binding the right stick and both triggers shows "R up ×", "Left trigger ×" and so on, each with an icon to its left on the text's centre line.

That is 7 + 7 + 4 + 2 = 20 in the new files and 2 in wired files: **1,409 expected** (1,387 + 22). The replaced `other_axes_change_nothing` keeps the count unchanged.

**Amended** (types and expectations; no test is dropped):
- **`input/tests/gamepad.rs`:**
  - `Stick` becomes `GamepadAxes`, and the helpers build `AxisChange`s of the left stick, so the test bodies stay as they are.
  - `other_axes_change_nothing` becomes `the_other_axes_leave_the_left_stick_alone`. The right stick and the triggers now report changes of their own, but never a left-stick control.
- **`bindings/tests.rs`:** `STICK_NAMES` lists `left_stick:` names, with `Control::Stick(Side::Left, …)`. The case test keeps `Stick:Up`, read as the left stick. `mod axis_names;` is added.
- **`input/tests/labels.rs`:** "Stick up" becomes "Left stick up".
- **`input/tests/short_labels.rs`:** "Up" becomes "L up".
- **`input/tests.rs`:** `mod axes;` and `mod axis_labels;` are added.
- **`settings/tests.rs`:** `bindings_round_trip_through_text` adds `right_stick:up` and `trigger:left`.
- **`icons/tests.rs`:** the stick directions become eight controls, the triggers join `every_icon()`, `the_stick_directions_have_four_icons_of_their_own` covers the left stick under its new type, and `mod axes;` is added.
- **`gui/tests.rs`:** `the_stick_moves_focus` uses `axis_key(Control::Stick(Side::Left, …))`.
- **`gui/tests/menu/controls.rs`:** the crowded layout's stick controls take `Side::Left`.

The default page's 2× fit test covers the new "L up" chips.

**Manual checklist** (release; the pad items need the user's controller):
1. On the Controls page, the right stick's four directions and both triggers are captured. Their chips read "R up" … and "Left trigger", each with its icon. The file saves `right_stick:` and `trigger:` names, which survive a relaunch.
2. In a game, a trigger bound to A and the right stick bound to the directions work. The left stick still works.
3. In the menus, the left stick moves the focus. A pushed right stick and pulled triggers do nothing.
4. A file with `stick:up` loads with no notice. After a change it is saved with `left_stick:up`.
5. Unplugging the pad while a trigger is held releases its button.
6. Every new icon, cropped and enlarged at 2× and 4× in both themes. The eight stick icons and two triggers are recognisable and distinct.
7. A notice uses the full label: "Left trigger moved from A to B".
8. The default page fits at 2× with the "L up" chips.

**Written** (2026-12-31): the four new files are committed unwired. The amendments and the `mod` lines change wired files, which won't compile until the interface exists, so they are applied as a patch when the tests are wired.

**Validation** (a throwaway reference in a scratch worktree on `5550e89`, 2026-12-31):
- **1,409 passed with 104 ignored** in debug and release; strict Clippy clean in both.
- **All 20 deliberate breaks fail at least one test:**
  - **the axes:** the right stick ignored; reported as the left stick; sharing the left stick's state; its Y not inverted; a trigger with no hysteresis; a trigger reading a value below zero as pulled; the two triggers sharing state;
  - **names:** the left stick written in the old form; the old form not read; `rstick:` accepted;
  - **labels:** a stick's label without its side; a short label without the letter; a trigger's short label "LT";
  - **`is_gamepad`:** false for a trigger;
  - **icons:** a stick's icon ignoring its side; a trigger with the shoulder's icon; a trigger icon in a fixed colour, or drawn outside its rect;
  - **the GUI:** the right stick moving the menus; chips showing the full label.

**Found by the tests: "L down" doesn't fit the default page.** The default Down row is S, Down, D-pad down and L down. At the page's 520 pt width, "L down" wraps to a second line. It needs about 5 pt more: its chip ends near 577 pt against about 572 available. The other rows fit; Right is the closest, ending at 564. Up to now "Down" fitted. The reference passed with the page at 540 pt. **Decided by the user (2026-12-31): (a), the page widens to 540 pt.** The options were (agreed decision 4, "L up", stands):
- (a) **widen the Controls page from 520 to 540 pt.** The window is 640 pt wide at every scale, so 50 pt of margin is left on each side;
- (b) narrow the chips' horizontal padding, now 12 pt, which saves 2 pt per chip for each point taken off;
- (c) leave "D-pad" off the D-pad chips, since their icon shows a D-pad. This saves about 40 pt, but the chips then read "Up" beside "L up".

The fit test stays as it is: every default row stays on one line. The width is part of the implementation (`ui.set_width` in the Controls page, `gui.rs`).

**Implemented and wired** (`e44c0fb`, 2026-12-31). The user's review round fixed two bugs:
- the right stick's state was never stored;
- `trigger:` names weren't parsed.

After the fixes: **1,409 passed with 104 ignored** in debug and release; fmt and strict Clippy clean in both; all 20 fixture scripts pass.

**Manual checklist, the assistant's items** (release, 2026-12-31; client area only). The user's `settings.toml` was backed up first and restored byte for byte. It had already been saved in the new form by the user's own run.
- ✅ **4. The old form:** a file with four `stick:` names loads with no notice. After K was captured onto Up, it was saved with `left_stick:` names.
- ✅ **6. Icons**, cropped and enlarged at 2× and 4× in both themes:
  - At 4× the eight stick icons are distinct: the head shows the direction and a small L or R sits opposite it. The triggers are tall outlined keys, clearly unlike the shoulder bars and the stick clicks.
  - At 2× the stick letters can't be read, as expected, and the "L"/"R" in the chip text carries the side.
  - Cosmetic, left to the user: the narrow trigger outline with its letter inside reads a little like a "0" or "8" at 2×.
- ✅ **7. Notices** use the full label. "K moved from A to Up" was seen. An axis control's notice needs a pad to drive; its label ("Left trigger") is covered by `axis_labels.rs`, and the notice code uses `label()`.
- ✅ **8. The default page fits at 2×** at 540 pt, with "L up" … "L right" on one line.
- **Left for the user's controller:** 1 (capture and save), 2 (in a game), 3 (menus ignore the right stick and the triggers), 5 (unplugging while holding a trigger).

## #141 result (2026-12-31, [#141](https://github.com/Lorithan/gameboy-emu/issues/141))

**Who wrote what:** the user wrote the implementation:
- `Side`, `Control::Stick(Side, …)` and `Control::Trigger`, and their names and labels;
- `Control::is_gamepad`;
- `GamepadAxes` and `AxisChange`, which replace `Stick` and `StickChange`;
- `axis_key` and `push_stick`;
- the stick and trigger icons;
- the 540 pt page.

At the user's request the assistant gave code for the trigger state, `axis_key`, `push_stick` and the two icons. The assistant wrote and wired the tests.

**Commits:**
- decisions: `36fc7c5`, `a086e5e`;
- contract: `b47da13`, `5550e89`;
- tests: `fd162fa`;
- page width: `8bd1cdf`;
- implementation and wiring: `e44c0fb`;
- checklist record: `5ee345f`.

**Review round fixed:**
- the right stick's state was never stored, so it pressed again on every motion and never released;
- `trigger:` names weren't parsed.

**Tests: 22 new and 10 files amended,** as the contract lists. **1,409 passed with 104 ignored** in debug and release; fmt and strict Clippy clean in both; all 20 fixture scripts pass.

**Manual checklist:**
- **The assistant's items** (4, 6, 7, 8): see the entries above.
- **The user's pad checks** (1, 2, 3, 5), all passed (2026-12-31):
  - the right stick's four directions and both triggers capture, save and survive a relaunch;
  - in a game they work alongside the left stick;
  - the right stick and the triggers don't move the menus' focus;
  - unplugging while holding a trigger releases its button.

**Findings, both resolved in #141:**
- **A. "L down" didn't fit the default page** at 520 pt. Fixed by widening the page to 540 pt (the user's choice).
- **B. `from_gamepad` broke Clippy's `wrong_self_convention`.** Renamed to `is_gamepad`.

**Left as it is:** at 2× the trigger icon reads a little like a "0" or "8". It's cosmetic, and the chip text names the trigger.

## #139 idle CPU: measurement plan (proposed 2026-12-31, [#139](https://github.com/Lorithan/gameboy-emu/issues/139))

**The problem** (from the issue, measured in the #124 and G3b checklists):
- The library idles at 12–20% of one core with 3,000 games, and at 4–8% with a few.
- A game's menu idles at 5–11% and play at 15–24%, at scale 2 and 7. G2 recorded 0.4% and 0.8%.

The issue says to measure before changing anything.

**What the code suggests** (`Application::run`, read 2026-12-31). These are candidates, not findings:
1. **Every pass of the loop redraws:** egui layout, tessellation, texture upload, paint and present, whether or not anything changed.
   - With no game running, the loop waits for an event for at most 50 ms (or less, if egui asks to repaint sooner), so the library and menus redraw about 20 times a second while nothing happens.
2. **The library lays out every row on every frame.** `ScrollArea::show` builds all 3,000 cards, not just the dozen in view.
3. **Each pass asks SDL for the display's usable bounds** (`largest_fitting_scale`). Its cost on Windows is unknown.
4. **While playing, the loop wakes on the audio pacer's schedule.** Each wake does a full egui pass and a present. `wake_after` returns zero whenever the audio queue is below its target, so the loop may spin rather than sleep. That would fit play's 15–24%.

**Step 1: a baseline** (release build at `0d97027`, no code changes):
- **Method:** process CPU time over 10 s, three runs per state, with the mouse parked inside the window and no input.
- **States:**
  - the library with 3 games and with 3,000 games, at scale 2 and 7;
  - the library with the menu open;
  - a game playing (Pokemon Red, from a scratch copy);
  - a game with its menu open (paused);
  - a game paused with Ctrl+P.
- **Settings:** the user's `settings.toml` is backed up first and restored byte for byte.

**Step 2: where the time goes.** A throwaway instrumented build in a scratch worktree, never committed.
- For each state, it logs every 5 s:
  - passes of the loop per second;
  - time in each phase: the screen update, `gui.run`, tessellation, texture upload, the draw and present, `largest_fitting_scale`, and the wait or sleep;
  - for play, how often `wake_at` is already in the past, which would mean the loop spins.
- The figures decide which candidates are real and in what order to fix them.

**Step 3: decisions.** Proposed after the figures, with the evidence. Likely directions, to be confirmed by the measurements:
- redraw only when something changed, or something becomes due (a notice expiring, a key repeat, the spinner, a finished scan or dialog);
- lay out only the visible rows of a long list, keeping arrow and pad navigation;
- check the display only when it may have changed;
- in a game, draw once per new frame rather than once per wake.

**Evidence of completion** (from the issue): CPU figures before and after, for the same states.

### #139 measurements (2026-12-31)

**Baseline** (release build at `7b967e4`; process CPU over 10 s, three runs each; Pokemon Red from a scratch copy; the user's settings restored byte for byte afterwards):

| State | Scale 2 | Scale 7 |
| --- | --- | --- |
| Library, 3 games | 5.3, 4.5, 5.6% | 6.9, 5.2, 3.8% |
| Library, 3 games, menu open | 6.1, 5.0, 5.0% | 4.8, 7.2, 7.2% |
| Library, 3,000 games | 18.6, 20.0, 16.4% | 19.5, 19.4, 20.5% |
| Library, 3,000 games, menu open | 15.0, 16.4, 18.1% | 20.5, 18.9, 16.4% |
| Game playing | 24.5, 22.2, 17.8% | 22.0, 21.9, 19.8% |
| Game, menu open | 7.7, 7.2, 6.7% | 3.1, 4.2, 4.2% |
| Game, paused (Ctrl+P) | 4.7, 5.6, 6.1% | 6.7, 5.8, 6.4% |

The scale makes no clear difference.

**Where the time goes.** A throwaway instrumented build (scratch worktree, not committed) timed each phase of the loop, shown below as a share of one core at scale 2. A per-thread breakdown came from the process's thread times.
- **Idle screens** (small library, menus, paused game):
  - the loop runs **20 passes a second**, the 50 ms cap, and each pass lays out, draws and presents;
  - the main thread is busy only about 2–3% (layout 0.3–0.8%, tessellation 0.1–0.3%, draw and present 1.1–2.2%);
  - one other thread, at priority 12 and most likely the graphics driver's, adds 1–4%. Its work follows the presents.
- **3,000 games:** `gui.run`, the egui layout, takes **16–17%** on its own, with passes still at 17 a second. It's the layout of all 3,000 cards: off-screen cards are already left unpainted, but each still does its id, its enabled scope and its allocation.
- **Playing:** about 41 passes a second.
  - The emulation update takes **9–15%**, and the main thread 17.7% in all. Draw and present take 2.5%, and the GUI 0.3%.
  - Wakes already overdue happen 6–8 times a second. The loop doesn't spin: candidate 4 is rejected.
  - In the per-thread run, emulation is most of the main thread's time.
- **The display query** (`largest_fitting_scale`) costs about 0.07%. Candidate 3 is rejected.

**Play is emulation, not idling.**
- F3 measured 20% playing in 2026-11, before audio. It reckoned emulation at about 3% (the core ran about 30 times real time).
- The emulation update now takes 9–15%, so the APU and the audio path, added in M7, are the likely difference.
- G0's 0.8% doesn't fit F3's 20% or today's figures. It was probably a mismeasurement, for example of a game paused by the menu.

## #139 decisions (agreed 2026-12-31, [#139](https://github.com/Lorithan/gameboy-emu/issues/139))

1. **Redraw only when something changed or became due.** When no game is running, or the game is paused, the loop stops waking every 50 ms. It waits for the earliest of:
   - an SDL event: input, window or display;
   - the repaint egui asks for (`repaint_delay`, which is `Duration::MAX` when nothing animates; hover fades and the spinner ask for more);
   - the next due time the application knows: a notice's expiry or fade, or a key repeat;
   - a background result: a finished scan or a closed dialog.

   Background threads can't end an SDL wait. Two options:
   - (a) **the threads push an SDL user event when they send their result,** so the wait ends at once;
   - (b) **keep a short timeout (50 ms) only while a scan or a dialog is outstanding.**

   **Agreed (the user, 2026-12-31): (a).** It's exact and adds nothing to idle time; (b) would have kept 20 passes a second during scans.

   *Expected:* the idle screens near 0%. Most of the driver thread's work goes too, since it follows the presents.
2. **Lay out only the cards in view.**
   - Cards are one or two lines high, so egui's `show_rows`, which needs one row height, doesn't fit as it is.
   - Proposed: `ScrollArea::show_viewport`. Each card's height comes from its line count, with no layout, which gives every card's offset. Only the cards overlapping the viewport are laid out, and the rest is space.
   - egui can only move the focus to a widget drawn that frame. So **the library handles Up and Down itself** while a card has the focus: it moves to the next playable card, scrolls it into view, and focuses it when it is drawn. G3's `focus_game` already does the last part.
   - The buttons above the list keep egui's own navigation.
   - **Agreed (the user, 2026-12-31): each card keeps its own height.** The alternative was every card two lines with `show_rows`: simpler, but it would have changed G3 decision 6's look.

   *Expected:* the 3,000-game library costs about what a short one does.
3. **Play is split off** into [#142](https://github.com/Lorithan/gameboy-emu/issues/142) (M9, created 2026-12-31 at the user's request): a headless speed test, then a sampling profile, then decisions. The figures above show the emulation update, not the GUI, is play's cost; #139 is about idle CPU.
4. **The display query stays as it is**: 0.07% isn't worth changing.

**Evidence of completion:** the baseline table repeated after the changes, for the same states, with the idle states near 0% and the 3,000-game library near the 3-game one. Plus tests for decisions 1 and 2, in a contract once these are agreed.

## #139 test contract (agreed 2026-12-31, [#139](https://github.com/Lorithan/gameboy-emu/issues/139))

**Interface** (proposed; the user implements it):
- **`idle::idle_wait(now: Instant, repaint: Duration, due: impl IntoIterator<Item = Instant>) -> Option<u32>`.** A new module. It gives how long the loop may wait for an event, in whole milliseconds, which is what `wait_event_timeout` takes. `None` means no limit: the loop calls `wait_event`.
  - `repaint` is egui's `repaint_delay`; `Duration::MAX` means egui asks for nothing.
  - `due` is the application's own due times.
  - The earliest of `repaint` and every due time sets the wait. A time already passed gives `Some(0)`.
  - A fraction of a millisecond is rounded up, so the loop never spins on a sub-millisecond remainder.
  - A wait longer than `u32::MAX` ms is capped at that.
- **`NoticeQueue::next_change(&self, now: Instant) -> Option<Instant>`.** When what the notices show next changes:
  - **a notice with a place but not yet shown** (pushed after this pass's `update`) is due at once: `now`;
  - **a shown notice** is due at its expiry, its shown time plus its duration;
  - **a notice waiting for a place** adds nothing: it gets its place at another notice's expiry.

  `None` when the queue is empty.
- **The loop.** When `wake_at` is `None` (no game, or a paused one), the loop waits for `idle_wait(now, repaint, [next_change, …])` in place of the 50 ms cap. While a game plays, `wake_at` decides, as now.
- **Waking from a thread.** The scan and dialog threads push an SDL user event right after sending their result. `sdl3`'s `EventSubsystem::event_sender()` gives an `EventSender` that can move to another thread, together with `register_custom_event` and `push_custom_event`. Any such event only ends the wait; the loop then reads the channels as now.
- **The library list.** `ScrollArea::show_viewport` with each card's height from its line count, laying out only the cards that overlap the viewport.
  - Up and Down are handled by the library while a game has the focus. It moves from `library_game` to the next or previous playable game, scrolls it wholly into view, and gives it the focus when it is drawn.
  - It works from `library_game`, not egui's focus, because egui drops the focus of a widget that isn't laid out (after the wheel scrolls it away, for instance).
  - Up from the first playable game still reaches the buttons.

**New tests: 19**, in three new files committed unwired.

`idle/tests.rs` (7), wired by `#[cfg(test)] mod tests;` in `idle.rs`:
1. with nothing due and nothing to repaint, the wait has no limit;
2. egui's repaint delay limits the wait (250 ms gives 250);
3. a due time limits the wait (1.5 s ahead gives 1500);
4. the earliest of the repaint and every due time wins, whichever it is;
5. a due time already passed, or a zero repaint, gives no wait (`Some(0)`);
6. a fraction of a millisecond is rounded up: 0.3 ms gives 1, 16.2 ms gives 17, and 16 ms exactly gives 16;
7. a wait longer than `u32::MAX` ms is capped there.

`notices/tests/next_change.rs` (6), wired by `mod next_change;` in `notices/tests.rs`:
1. an empty queue has no next change;
2. a notice pushed since the last update is due at once;
3. a shown info changes at its expiry, 1.5 s after it was shown, and an error at 5 s;
4. with several shown, the earliest expiry wins;
5. a fourth error waiting for a place adds nothing: the next change is the first shown error's expiry;
6. after that expiry's update, the waiting error is shown, and its own expiry is next.

`gui/tests/library/viewport.rs` (6), wired by `mod viewport;` in `gui/tests/library.rs`. Each test uses a long, mixed list: one-line and two-line cards, with every seventh game greyed. The tests read the pass's widgets from `ctx.viewport(|v| v.prev_pass.widgets)`, and the drawn shapes with their clip rects.
1. **the layout doesn't grow with the list:** the widgets laid out for 3,000 games are no more than for 300 (with 2 to spare), at the top and scrolled to the middle;
2. **Down reaches every playable game and Up comes back:**
   - on 300 games, Down moves to each playable game in turn to the last, and Up back to the first;
   - after every step the focused card is wholly inside the list's clip rect, with its name drawn;
   - Return at the ends launches the last game, then the first;
3. **`focus_game` on a far game** (the 250th) scrolls it wholly into view, and Return launches it;
4. **a rescan keeps a far focused game in view** and launches it;
5. **the wheel scrolls the list:** after the wheel moves down over the list, the first card's name is no longer drawn and later cards' names are;
6. **after the wheel scrolls the focused game away, Down moves from that game,** to the next playable one, and scrolls it wholly into view.

The existing library tests, among them `down_reaches_every_game_in_a_long_list` (60 games), keep running unchanged.

**Expected after the implementation: 1,428 passed** (1,409 + 19).

**Manual checklist** (release; the assistant, except where noted):
1. **CPU:** the #139 baseline table repeated with the same method and states. The idle states should be near 0%, and 3,000 games near 3.
2. **A scan wakes the screen:** a folder scanned cold shows its spinner, and its list appears as the scan ends, with no input.
3. **Dialogs:** "Open ROM…" cancelled returns at once; a ROM chosen starts at once.
4. **Notices:** an info disappears after 1.5 s with no input, an error after 5 s, and a waiting error takes its place on time.
5. **Smoothness:** hover fades and the spinner animate. Holding Down scrolls the 3,000-game list smoothly with key repeat. The menus and the Controls page respond at once.
6. **Window events:** a resize, minimise and restore, fullscreen and back all redraw correctly.
7. **(the user) The pad** wakes the menus and the library at once, including the stick and the triggers (#141).
8. **No regression in play:** play's CPU stays at its baseline (#142 owns it), with no extra audio underruns. A paused game and its menu keep the game image.

### #139 tests written (2026-12-31)

The 19 tests are in three new files, not yet wired in:
- `frontends/sdl/src/idle/tests.rs` (7). `idle.rs` wires them with `#[cfg(test)] mod tests;` when it is written, and `lib.rs` declares `mod idle;`.
- `frontends/sdl/src/notices/tests/next_change.rs` (6), wired by `mod next_change;` at the end of `notices/tests.rs`.
- `frontends/sdl/src/gui/tests/library/viewport.rs` (6), wired by `mod viewport;` at the end of `gui/tests/library.rs`.

**Checked against a throwaway implementation** in a scratch worktree, not committed:
- all 1,428 tests passed, 3 times in a row for the library tests;
- 22 deliberate breaks were each caught. They were: repaint ignored, `Duration::MAX` as a time, truncating, the latest winning, the first due time only, wrapping past `u32::MAX`, passed times ignored, waiting notices counted, unshown notices ignored, the latest expiry, the shown time for the expiry, a fixed 1.5 s, every card laid out, shifting card ids, the old card overwriting the new target, forgetting a focused card scrolled out of view, no scroll on a rescan, on `focus_game` or ever, Up left to egui, and greyed games not skipped.

On the current list, the 3 tests below fail and the other 3 viewport tests pass:
- the layout test: 9,017 widgets for 3,000 games against 917 for 300;
- Up through the long list: the focused game ends out of view;
- Down after the wheel: the next game ends out of view.

**Found while checking (hints for the implementation, not decisions):**
- **Card ids must not depend on the first card laid out.** `push_id(&game.path)` alone isn't enough: the cards' widgets still take ids from the order they're added in. With the first card in view changing, the focused card's id changes too and egui drops its focus. `ScrollArea::show_rows` avoids this with `Ui::skip_ahead_auto_ids`.
- **egui moves the focus itself** at the end of a pass for an arrow key pressed in it. When the library handles Up or Down, it needs to cancel that move. Otherwise egui's choice replaces the library's.
- **A card scrolled out of view is still the focused game.** For one frame, egui still reports it as focused; after that, nothing has the focus.
- The tests wait up to a second for a scroll into view, so an animated scroll passes. Without the animation (`.animated(false)`, as on the Controls page), each step needs no waiting and the long-list test runs in about 2 s.

### #139 checklist: the assistant's items (2026-12-31, release at 211b71c)

**1. CPU.** Process CPU over 10 s, three times, measured in the same states and the same way as the baseline. Each cell reads "before → after".

| State | Scale 2 | Scale 7 |
| --- | --- | --- |
| library-3 | 5.3, 4.5, 5.6 → 0.3, 0.3, 0.5 | 6.9, 5.2, 3.8 → 0.5, 0.6, 0.0 |
| library-3-menu | 6.1, 5.0, 5.0 → 0.6, 0.5, 0.3 | 4.8, 7.2, 7.2 → 0.5, 0.2, 0.9 |
| library-3000 | 18.6, 20.0, 16.4 → 0.8, 0.9, 0.3 | 19.5, 19.4, 20.5 → 0.5, 0.3, 0.0 |
| library-3000-menu | 15.0, 16.4, 18.1 → 0.0, 0.2, 0.9 | 20.5, 18.9, 16.4 → 0.0, 0.3, 0.3 |
| game-playing | 24.5, 22.2, 17.8 → 23.4, 15.5, 15.0 | 22.0, 21.9, 19.8 → 15.3, 19.1, 22.8 |
| game-menu | 7.7, 7.2, 6.7 → 0.5, 0.5, 0.9 | 3.1, 4.2, 4.2 → 0.3, 0.0, 0.3 |
| game-paused | 4.7, 5.6, 6.1 → 0.3, 0.6, 0.3 | 6.7, 5.8, 6.4 → 0.3, 0.5, 0.5 |

Every idle state is now under 1%, and 3,000 games cost the same as 3. Play is unchanged, as expected: #142 owns it. The screenshots show each state drawn as before. A first run of these measurements used a stale release exe; it was discarded, the exe rebuilt, and the table above measured again.

**2 and 3. Background results wake the loop.**
- Black-box screenshots can't isolate the SDL event:
  - the scans finish in about 0.1 s, before the window's first frame;
  - while a scan runs, the spinner asks egui to repaint every frame;
  - a dialog that closes refocuses the window, and that also wakes the loop.
- So a scratch build logged each SDL user event the loop received. A launch scan, a rescan, a cancelled "Open ROM…" and a chosen ROM each woke it once. The result was handled in the same millisecond: the library line, or "loading …".
- On the real exe:
  - a ROM chosen in the dialog was playing 1.5 s later, with no input;
  - the dialog was gone after Esc.

**4. Notices.** With no input:
- an info ("Muted") was shown at 0.65 s and gone at 1.6 s;
- an error (a missing ROM at launch) was shown at 1.5 s and 4 s and gone at 6.5 s.

A waiting error taking a place on time wasn't checked by hand. `notices/tests/next_change.rs` covers it.

**5. Smoothness.**
- The hover fade animates: frames 10 ms apart change for about 100 ms, then settle.
- 31 key-downs in a row, as Windows sends while a key is held, moved the focus down the 3,000-game list with the focused card wholly in view.
  - A key held with `keybd_event` sends no repeats, because Windows doesn't auto-repeat injected keys, so a plain hold moved the focus only one game. That's the harness, not a fault.
- The menu opens and closes at once. Up from the second game reaches the first, then the buttons.

**6. Window events.** Each redrew correctly:
- fullscreen at 2560×1440 and back;
- minimise and restore;
- a resize to 884×761.

**8. Play.** Play is unchanged:
- 59.80 to 59.82 frames per second before and after;
- play's CPU as in the table;
- a paused game keeps its image.

The audio underrun count is only logged at debug level, so it wasn't compared.

**7. The pad** (the user): passed. The pad wakes the library and the menus at once, the stick and triggers included.

### #139 result (2026-12-31)

**Complete.** Commits:
- 211b71c: the implementation by the user, plus the test wiring;
- 69f6f5e: the tests;
- 56ec3fa: the checklist record.

**What changed:**
- **The loop waits for something to happen.** When no game runs, or the game is paused, it waits for whichever comes first:
  - an SDL event;
  - egui's repaint delay;
  - the next notice change (`NoticeQueue::next_change`).

  `idle::idle_wait` turns these into a timeout, or no limit. The old 50 ms cap is gone.
- **Threads wake the loop.** The scan and dialog threads push a `Wake` SDL user event after sending their result.
- **The library lays out only the cards in view.** It uses `ScrollArea::show_viewport`, with each card's height from its line count (`card_lines`). The library moves Up and Down between games itself, from `LibraryFocus`, so the focused game stays in view and survives the wheel and rescans.

**Evidence:**
- 1,428 tests pass in debug and release, 19 of them new. They were checked against a throwaway implementation with 22 deliberate breaks.
- fmt and strict Clippy are clean, and the 20 fixture scripts pass.
- The CPU table above: every idle state under 1% of one core, down from 5-20%; 3,000 games the same as 3; play unchanged at 59.8 frames per second.
- The checklist passes, with item 7 checked by the user.

**Left out on purpose:**
- Play's CPU is [#142](https://github.com/Lorithan/gameboy-emu/issues/142), in M9.
- The display query stays, as decision 4 agreed.
