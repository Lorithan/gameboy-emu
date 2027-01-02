# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **Accuracy:** while OAM DMA is running, the CPU no longer sees normal
  memory on the bus the transfer is using, as on hardware. FEA0-FEFF
  reads 00 when sprite memory is accessible.
- **Crashes:** a game that runs an undefined instruction now locks up, as
  on hardware, with a notice. Before, it closed and returned to the
  library.
- **HALT:** a game waiting in HALT now wakes at the same moment as on
  hardware for the timer, serial and HBlank, one machine cycle later than
  before. OAM DMA pauses while it waits.
- **Serial port:** a transfer's first bit, and so its interrupt, now come
  at the same moment as on hardware. Before, they could be up to half a
  bit early or late.

## [0.2.0] - 2026-12-31

The menus, a game library and controls you can change in the window.
Emulation is unchanged from 0.1.0.

### Added

- **Library:** pick a folder, and its games and subfolders are listed by
  name, read in the background. Games that can't be played are greyed out
  with the reason. Rescan reads the folder again.
- **Settings:** a settings page in the menu for volume (to 1%), mute,
  fullscreen, the menu's theme (system, light or dark), the game's
  palette (grey or the original green) and the window size (2× to the
  largest that fits).
- **Controls:** a page to add, move and remove keyboard and gamepad
  controls for each Game Boy button, with a picture of each control.
  The right stick and the triggers can now be bound.
- **Menu:** Esc or the gamepad's Guide button opens a menu over the game,
  usable with the keyboard, the mouse or a gamepad.
- **Log file:** `gameboy-emu.log` next to `settings.toml` records each run,
  and a message box names it if the emulator stops unexpectedly.

### Changed

- The game picker is replaced by the library.
- Notices show at the bottom of the window, up to three at a time, with
  errors in red.
- In the settings file, the sticks are `left_stick:` and `right_stick:`;
  the old `stick:` names still work and mean the left stick.
- The window, the library and the menus use under 1% of one CPU core
  while nothing changes on screen.

### Known limits

- The hotkeys (Ctrl+O, Ctrl+P, volume, mute, F11) can't be changed.
- Original Game Boy only: no colour, Super Game Boy borders or link cable.
- No save states or fast-forward.
- The executable isn't signed, so Windows SmartScreen may warn the first
  time it runs.

## [0.1.0] - 2026-12-10

The first release: an original Game Boy (DMG) emulator for Windows x64.

### Added

- **Emulation:** the CPU, the picture (PPU with background, window and
  sprites), timers, interrupts, the joypad, OAM DMA and the four sound
  channels.
- **Cartridges:** no mapper, MBC1, MBC2, MBC3 with the real-time clock,
  and MBC5 without rumble. Game Boy Color games that also run on the
  original Game Boy play in that mode; others are refused with a notice.
- **Saves:** battery saves in a `.sav` file next to the ROM, written
  shortly after the game saves and on close. The MBC3 clock keeps time
  while the emulator is closed, stored in the 48-byte format BGB and VBA-M
  use.
- **Window:** a game picker with Open ROM, drag and drop, and a path on
  the command line; pause; fullscreen; notices for problems such as an
  unreadable save.
- **Sound:** volume in steps of 5% and mute.
- **Controls:** keyboard and gamepads, with pads plugged in or out while
  a game runs; controls can be changed in `settings.toml`.
- **Settings:** volume, mute, fullscreen and the controls are remembered
  between runs.
- **Documentation:** the README, the
  [compatibility report](docs/COMPATIBILITY.md) and the third-party
  notices.

### Known limits

- Original Game Boy only: no colour, Super Game Boy borders or link cable.
- No save states, fast-forward or settings screen.
- The executable isn't signed, so Windows SmartScreen may warn the first
  time it runs.
- Other systems should build from source but are untested.
- Known accuracy problems are in the compatibility report.

[0.2.0]: https://github.com/Lorithan/gameboy-emu/releases/tag/v0.2.0
[0.1.0]: https://github.com/Lorithan/gameboy-emu/releases/tag/v0.1.0
