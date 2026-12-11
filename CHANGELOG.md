# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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

[0.1.0]: https://github.com/Lorithan/gameboy-emu/releases/tag/v0.1.0
