# gameboy-emu

An emulator for the original Game Boy (DMG), written in Rust. It runs on
the desktop through SDL3, with sound, gamepads and battery saves.

- [Opening a game](#opening-a-game)
- [The library](#the-library)
- [Controls](#controls)
- [Saves and the clock](#saves-and-the-clock)
- [Settings](#settings)
- [Supported cartridges](#supported-cartridges)
- [Limits](#limits)
- [Building from source](#building-from-source)

## Opening a game

Unzip the release anywhere and run `gameboy-emu.exe`; nothing needs
installing. The window starts on the [library](#the-library). To open a
game, do one of these:

- choose it in the library;
- choose **Open ROM…**, or press **Ctrl+O**, and pick a `.gb` or `.gbc`
  file;
- drag the file onto the window;
- pass its path on the command line: `gameboy-emu.exe path\to\game.gb`.

**Esc** opens the [menu](#the-menu), where **Back to library** stops the
game and returns to the library; the game's save is written first.
**Ctrl+O** opens another game at any time.

No game files are included. Use games you own, or free homebrew.

The release isn't signed, so the first time you run it Windows may say it
"protected your PC". Choose **More info**, then **Run anyway**.

## The library

The library lists the games in one folder of your choice. Choose
**Choose folder…** and pick the folder where you keep your games; it is
remembered for next time.

- Every `.gb` and `.gbc` file in the folder and its subfolders (up to
  eight levels down) is listed by name, with its subfolder below it.
  A folder with more than 10,000 files and folders is only partly read,
  with a notice.
- Games that can't be played, such as colour-only games or unsupported
  cartridges, are greyed out with the reason, and can't be chosen.
- Move with the arrow keys, W A S D, the D-pad or the left stick, and
  press **Enter**, the bottom face button or click to play. When you go
  back to the library, the game you were playing is selected.
- **Rescan** reads the folder again, for games you've added or removed.
  The folder is read in the background, so the list stays usable while
  "Scanning…" shows.
- **Open ROM…** opens a game from anywhere else.

## Controls

### Keyboard

| Game Boy | Keys |
| --- | --- |
| D-pad | W A S D, or the arrow keys |
| A | K or X |
| B | J or Z |
| Start | Enter |
| Select | Right Shift or Backspace |

These can be changed in the menu; see [Changing the controls](#changing-the-controls).

### Gamepads

Any gamepad SDL3 recognises works, and can be plugged in or out while a
game runs. Every connected pad controls the game.

| Game Boy | Gamepad |
| --- | --- |
| D-pad | The D-pad, or the left stick |
| A | The right face button |
| B | The bottom face button |
| Start | Start (Menu) |
| Select | Back (View, Select, Share) |

Face buttons go by **position**, as on a Game Boy, where A is on the right
and B below it. So on an Xbox pad, A is the **B** button and B is the
**A** button; on a Nintendo pad the labels match.

The right stick and the triggers aren't bound by default, but can be.

### Window and sound

These always work and cannot be changed.

| Action | Keys |
| --- | --- |
| Open or close the menu | Esc, or the gamepad's Guide (Home) button |
| Open a game | Ctrl+O |
| Pause or resume | Ctrl+P |
| Volume up or down (steps of 5%) | Ctrl+= and Ctrl+-, or Keypad + and Keypad - |
| Mute or unmute | Ctrl+M |
| Fullscreen | F11 |

### The menu

**Esc** opens the menu over the game, and pauses it; Esc again closes it.
On a gamepad, the Guide button (Xbox, Home or PS button) does the same, if
Windows passes it on: the Xbox Game Bar can take it. In a game the menu
has **Resume**, **Settings**, **Back to library** and **Quit**; in the
library it has **Back**, **Settings** and **Quit**.

| To | Keyboard | Mouse | Gamepad |
| --- | --- | --- | --- |
| Move between items | The arrow keys, W A S D, or Tab and Shift+Tab | | The D-pad or the left stick |
| Choose the item | Enter or Space | Click it | The bottom face button |
| Close the menu | Esc | | The right face button, Start, or Guide |

The game stays paused while the menu is open. If you paused it yourself
with Ctrl+P first, it stays paused after the menu closes.

### Settings

**Settings** in the menu has:

- **Volume:** a slider, and a box to type a number into, from 0 to 100.
  Left and Right change it by 1.
- **Mute** and **Fullscreen**.
- **Theme:** the menu's colours, **System**, **Light** or **Dark**.
  System follows Windows' light or dark app mode.
- **Palette:** the game's colours, **Grey** or the original Game Boy's
  **Green**.
- **Window size:** the game's size, from 2× to the largest that fits your
  screen, with **−** and **+**. It shows **Custom** after you resize the
  window by hand.
- **Controls…**: see [Changing the controls](#changing-the-controls).

Every change takes effect at once and is saved.

## Saves and the clock

A game with a battery keeps its save in a `.sav` file next to the ROM, with
the same name: `Tetris.gb` saves to `Tetris.sav`. The file is written a
couple of seconds after the game saves (at most ten seconds later), and
again when you close the game or the window.

Games with a clock (MBC3 with a timer, such as Pokémon Gold and Silver)
keep time while the emulator is closed. The clock's state is stored at the
end of the `.sav` file in the 48-byte format that BGB and VBA-M also
write.

If a save can't be read (the wrong size, for example), the game starts
without it and shows a notice, and the file is left untouched.

## Settings

Everything in the [Settings](#settings) page is kept in `settings.toml`,
with the library's folder, in your per-user settings folder:

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\gameboy-emu\` |
| Linux | `~/.local/share/gameboy-emu/` |
| macOS | `~/Library/Application Support/gameboy-emu/` |

The file is created the first time you change a setting. A file the
emulator can't read gives the defaults and a notice, and is left alone
until you change a setting.

The file can also be edited with the emulator closed. A value it can't
use gives the default for that setting and a notice naming it.

```toml
volume = 50          # 0 to 100
muted = false
fullscreen = false
scale = 4            # the window size: a whole number from 2 to 10
theme = "system"     # the menu's colours: "system", "light" or "dark"
palette = "grey"     # the game's colours: "grey" or "green"
library = 'C:\Games\Game Boy'   # the library's folder

[bindings]
a = ["key:K", "key:X", "pad:east"]
b = ["key:J", "key:Z", "pad:south"]
start = ["key:Return", "pad:start"]
select = ["key:Right Shift", "key:Backspace", "pad:back"]
up = ["key:W", "key:Up", "pad:dpad up", "left_stick:up"]
down = ["key:S", "key:Down", "pad:dpad down", "left_stick:down"]
left = ["key:A", "key:Left", "pad:dpad left", "left_stick:left"]
right = ["key:D", "key:Right", "pad:dpad right", "left_stick:right"]
```

### Changing the controls

Choose **Controls…** in [Settings](#settings). Each Game Boy button has a
row with its controls.

- **+ Add**, then press a key or a gamepad control, adds it to that row.
  A key is added when you let go of it. Esc, a click or Guide cancels.
- A control already on another button moves to this one, with a notice.
- Choosing a control removes it.
- **Reset to defaults** brings back the controls above.

Every change applies at once and is saved. Esc, F11, Keypad +, Keypad -
and the Guide button are kept for the window and the menu, and can't be
bound.

#### In the settings file

The controls are the `[bindings]` table. Edit it with the emulator
closed; changes apply the next time it starts.

- Each Game Boy button (`a`, `b`, `start`, `select`, `up`, `down`, `left`,
  `right`) lists the controls that press it.
- A button left out keeps its default controls. An empty list, `[]`,
  leaves it unbound.
- **Keys** are `key:` and SDL's name for the key: letters and digits as
  they are (`key:Q`, `key:7`), and names such as `key:Space`, `key:Tab`,
  `key:Left Ctrl`, `key:Right Alt`, `key:Keypad 8`, `key:F5`, `key:;`.
  The full list is SDL's [scancode names][sdl-keys].
- **Gamepad buttons** are `pad:` and a position: `south`, `east`, `west`,
  `north`, `back`, `guide`, `start`, `left stick`, `right stick`,
  `left shoulder`, `right shoulder`, `dpad up`, `dpad down`, `dpad left`,
  `dpad right`, `misc1` to `misc6`, `left paddle1`, `left paddle2`,
  `right paddle1`, `right paddle2`, `touchpad`.
- **The sticks** are `left_stick:` and `right_stick:` with `up`, `down`,
  `left` or `right`. The older `stick:up` and so on mean the left stick.
- **The triggers** are `trigger:left` and `trigger:right`.
- Names are not case-sensitive.
- A control may press only one button. Esc, F11, Keypad +, Keypad - and
  `pad:guide` are kept for the window and the menu, and can't be bound. Modifier keys such as Ctrl
  can be bound on their own; Ctrl+M and the other shortcuts still work.

If the table has a mistake, the emulator uses the default controls and
shows a notice naming it. Your table is kept as you wrote it, for you to
fix.

[sdl-keys]: https://wiki.libsdl.org/SDL3/SDL_Scancode

## The log file

The emulator writes what it does to `gameboy-emu.log`, in the same folder
as `settings.toml`: when it started, the sound device, each game it
loads, every notice it shows, and any error. The previous run's log is
kept as `gameboy-emu.old.log`; older ones are deleted.

If something goes wrong, such as a save that wasn't written or the
emulator closing unexpectedly, the log says what happened. Please attach
it to bug reports. If the emulator can't start or stops unexpectedly, a
message box says so and names the log.

## Supported cartridges

| Cartridge | Header types |
| --- | --- |
| No mapper (32 KiB) | `00` |
| MBC1, with RAM and battery | `01`-`03` |
| MBC2, with battery | `05`, `06` |
| MBC3, with RAM, battery and clock | `0F`-`13` |
| MBC5, with RAM and battery | `19`-`1B` |

Game Boy Color games that also run on the original Game Boy play in
original Game Boy mode. Colour-only games are refused with a notice. MBC5
cartridges with rumble (`1C`-`1E`), and every other type, are refused.

What has been tested, and how, is in the
[compatibility report](docs/COMPATIBILITY.md).

## Limits

- Original Game Boy only: no colour, Super Game Boy borders or link cable.
- No save states or fast-forward.
- The boot logo is skipped; games start as the boot ROM leaves the
  console.
- Gamepads still reach the emulator while its window isn't in front.
- Known accuracy problems are listed in the
  [compatibility report](docs/COMPATIBILITY.md) and the
  [issue tracker](https://github.com/Lorithan/gameboy-emu/issues).

## Building from source

The release is built and tested on Windows x64. Other systems should build
from source but are untested.

You need:
- Rust (tested with 1.100.0);
- CMake and a C compiler (on Windows, Visual Studio's C++ tools), because
  SDL3 is built from source and linked into the executable.

```sh
cargo build --release -p gameboy-sdl
```

The executable is `target/release/gameboy-emu` (`.exe` on Windows). The
first build takes a few minutes while SDL3 compiles. Developer
documentation, including how the tests are run, starts at
[docs/README.md](https://github.com/Lorithan/gameboy-emu/blob/v0.2.0/docs/README.md).

## Licence

MIT; see [LICENSE](LICENSE). The executable includes SDL3 and other
third-party code; their notices are in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
