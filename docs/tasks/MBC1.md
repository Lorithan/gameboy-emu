# M5: MBC1 and persistent RAM

**Agreed 2026-11-26:** the user accepted the five recommended decisions below. The `Header` type is proposed for C1 and open to the user's changes. M5's gate ([plan](../PROJECT_PLAN.md)): "bank/mode/boundary tests, save/load checks, selected supported software". This document proposes the architecture, the rules, the slices and the evidence. Items marked **Decision** need the user's choice; each has a recommendation.

## Sources

- **Behaviour:** Pan Docs [MBC1](https://raw.githubusercontent.com/gbdev/pandocs/master/src/MBC1.md) and [cartridge header](https://raw.githubusercontent.com/gbdev/pandocs/master/src/The_Cartridge_Header.md), read 2026-11-26 from gbdev/pandocs master (the pages carry no revision; pin a commit when the contract is agreed).
- **Test ROMs:** Mooneye `emulator-only/mbc1`, 13 ROMs, already inside the pinned archive `mts-20260714-0944-31510e1.zip` ([manifest](../../tests/fixtures/mooneye-reg-f.json)), so no new download is needed:

| ROM | Size | Observes |
| --- | --- | --- |
| bits_bank1 | 64 KiB | the 5-bit ROM bank register: which bits are kept, the 0-to-1 rule |
| bits_bank2 | 32 KiB | the 2-bit register |
| bits_mode | 32 KiB | the mode bit |
| bits_ramg | 64 KiB | the RAM-enable rule (low nibble 0xA) |
| ram_64kb | 64 KiB | 8 KiB RAM (64 kilobits) |
| ram_256kb | 64 KiB | 32 KiB RAM in four banks, mode 1 |
| rom_512kb, rom_1Mb, rom_2Mb, rom_4Mb | 64-512 KiB | every bank reachable, masking to the ROM size |
| rom_8Mb, rom_16Mb | 1-2 MiB | the large-ROM wiring: the 2-bit register as ROM bits 5-6, including 0000-3FFF in mode 1 |
| multicart_rom_8Mb | 1 MiB | MBC1M multicart wiring (see decision 1) |

Sizes in the names are in bits (512 kb = 64 KiB). Each ROM reports through the same Fibonacci-register convention the existing runner reads.

## Rules (from Pan Docs)

1. **Registers.** All four start at 0. Writes to 0000-7FFF go to the MBC; ROM is never written.
   - **0000-1FFF, RAM enable:** a value whose low four bits are `0xA` enables RAM; any other value disables it.
   - **2000-3FFF, BANK1:** five bits; higher bits are discarded.
   - **4000-5FFF, BANK2:** two bits.
   - **6000-7FFF, MODE:** one bit.
2. **The 0-to-1 rule.** If BANK1 is 0 it acts as 1. The check uses the full five bits, before masking to the ROM size: on a 256 KiB cartridge, BANK1 = `0x10` selects bank 0 at 4000-7FFF. BANK2 is not part of the check, so banks `0x20`, `0x40` and `0x60` are never reachable at 4000-7FFF.
3. **ROM mapping.** Bank numbers are masked to the cartridge's bank count.
   - 4000-7FFF: bank `(BANK2 << 5) | BANK1'`, where `BANK1'` is BANK1 after rule 2.
   - 0000-3FFF: bank 0 in mode 0; bank `BANK2 << 5` in mode 1.
   - BANK2 only matters when the ROM has more than 32 banks (1 MiB or more); masking removes it otherwise.
4. **RAM mapping.** A000-BFFF.
   - Disabled, or no RAM: reads return `0xFF` and writes are ignored (hardware returns open bus; `0xFF` is project policy).
   - 8 KiB: one bank.
   - 32 KiB: bank BANK2 in mode 1, bank 0 in mode 0. The byte is at `bank × 0x2000 + (addr - 0xA000)`.
5. **Large ROM or large RAM, never both.** 32 KiB RAM exists only with ROM up to 512 KiB; ROM of 1 MiB or more has at most 8 KiB RAM. So BANK2 drives either RAM banking or ROM bits 5-6, never both.
6. **No timing.** Register writes and bank switches take effect immediately. The cartridge has no clock.

## Accepted cartridges

| Header byte | Accepted | Rejected |
| --- | --- | --- |
| 0147 type | `00` ROM only, `01` MBC1, `02` MBC1+RAM, `03` MBC1+RAM+BATTERY | everything else, including `08`/`09` (no licensed cartridge; behaviour unknown) |
| 0148 ROM size | `00`-`06` (32 KiB-2 MiB, MBC1's limit); `00` only for ROM-only | `07` and above, `52`-`54` |
| 0149 RAM size | `00`; `02` (8 KiB) and `03` (32 KiB) for types `02`/`03` | `01` (see decision 2), `04`, `05`; RAM with types `00`/`01`; no RAM with `02`/`03`; 32 KiB with ROM over 512 KiB |

- The file length must equal the declared ROM size exactly. No padding or trimming.
- The header checksum is still required; CGB-only (`0143 = C0`) is still rejected; the logo and global checksum are still not checked.
- Each rejection keeps a specific `CartridgeError` naming the field and value, as now.

## Proposed architecture

- **The `Cartridge` owns the mapper.** It holds the ROM (`Box<[u8]>`, sized by the header), the RAM (`Box<[u8]>`, possibly empty), the parsed header, and a `Mapper` enum: `RomOnly` or `Mbc1(Mbc1)`, where `Mbc1` holds the four registers.
  - An **enum, not a trait object**: the set is closed and small, it stays `Debug` and `Clone`, and every case is visible in one `match`. MBC2/3/5 would be new variants.
  - Keep bank arithmetic in small functions of the registers (for example "which ROM bank is at 4000-7FFF"), so tests can check them without a Bus.
- **Bus delegates, nothing more:**
  - reads of 0000-7FFF and A000-BFFF go to the cartridge;
  - writes to 0000-7FFF and A000-BFFF go to the cartridge.
  - The OAM DMA source path reads ROM and A000-BFFF through the cartridge too (today it returns `FF` for A000-BFFF). Cartridge reads are pure, so DMA needs no special case.
- **The core does no save-file IO.** The cartridge exposes:
  - `has_battery()`;
  - `ram() -> &[u8]`, for the frontend to write out;
  - `load_ram(&[u8]) -> Result<(), CartridgeError>`, which requires the exact RAM size;
  - a counter that changes whenever RAM is written, so the frontend can tell whether there is anything new to save.
  This keeps the core portable to a web frontend later, where saves would go to browser storage.
- **Header (C1, proposed).** Parsed once into `Header { title: Option<String>, cgb: CgbSupport, kind: CartridgeKind, rom_size: RomSize }`, with `CartridgeKind` = `RomOnly | Mbc1 { ram: RamSize, battery: bool }` and `RamSize` = `None | Kib8 | Kib32`, so invalid combinations cannot be represented. `RomSize::from_code` and `RamSize::from_code` decode one byte each. `Header` replaces `CartridgeMetadata`; `metadata()` becomes `header() -> &Header`; `rom()` stays. Licensee codes, the SGB flag, the mask ROM version and the global checksum are left out until something uses them.
- **Header title.** The title is printable ASCII from 0134 up to the first `00`, stopping before 0143 when that byte is a CGB flag (`80`/`C0`). The frontend uses it in the window title when present, otherwise the file name.
- **Initial RAM content:** `0x00`, matching the WRAM/HRAM policy (decision 3).

## C1 test contract (agreed 2026-11-27, [#90](https://github.com/Lorithan/gameboy-emu/issues/90))

**Names.** `gameboy_emu::memory` exports `Cartridge`, `CartridgeError`, `Header`, `CartridgeKind`, `RomSize`, `RamSize` and `CgbSupport`.
- `Header::parse(&[u8]) -> Result<Header, CartridgeError>` checks the header only, from a slice of at least 0x150 bytes: the type, the ROM and RAM codes, their combination, the CGB flag and the checksum.
- `Cartridge::from_bytes` parses the header, then requires the length to equal `rom_size.bytes()` (`LengthError { expected, actual }`). `Cartridge::header() -> &Header`; `rom()` returns every byte. `metadata()` and `CartridgeMetadata` are removed.
- `RomSize::from_code` accepts 00-06, with `banks()` and `bytes()`. `RamSize::from_code` accepts 00, 02 and 03, with `bytes()`. All of these, `CgbSupport` and `CartridgeKind` derive `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`; `Header` the same except `Copy`. `RomSize` and `RamSize` also derive `PartialOrd` and `Ord`, ordered by size (pinned by a test, since derived order follows declaration order).
- **Errors:** `UnsupportedCartridgeType { code }`, `UnsupportedRomSize { code }`, `UnsupportedRamSize { code }` and `InvalidHeaderCombination { cartridge_type, rom_size, ram_size }`, all `u8`, replace `VerificationFailure`. Messages show the codes as two hex digits.
- **CGB flag:** `80` is `CgbCompatible`, `C0` is rejected, and bytes without bit 7 are `DmgOnly`. Other values with bit 7 set are left unspecified.

**Tests,** written ahead of implementation: 30 in `src/memory/cartridge/tests.rs` (12 new, the rest migrated to `rom()` and `header()`) and the public-API test in `tests/core_api.rs`. Against a throwaway reference in a scratch worktree all pass, the whole core suite passes (577), and 23 of 24 deliberate breaks fail at least one test. The survivor treats every flag from 80 to BF as CGB-compatible, which is the unspecified case above.

**Until C2,** an accepted MBC1 cartridge still maps only its first 32 KiB, as ROM-only does.

## C1 result (complete 2026-11-27)

- **Implemented by the user** in `src/memory/cartridge.rs`, as agreed: `Header::parse` checks the length, the codes (through a private `CartridgeKind::new` that reads like the table above), the CGB flag, the title and the checksum; `Cartridge::from_bytes` adds the exact-length check and keeps the ROM as `Box<[u8]>`; the types are exported from `memory`. `VerificationFailure` is removed.
- **Tests:** 32 in `src/memory/cartridge/tests.rs` (13 new; `size_ordering_agrees_with_byte_counts` was added when the size types gained `Ord`, and fails when two variants are swapped) and the public-API test. During review they caught the RAM code `00`/`01` mix-up, 1028-byte kilobytes, the ROM sizes `07`/`08`, MBC1 decoded as ROM-only, title bytes from the manufacturer code, control characters and an all-space title accepted, the file length checked in `parse` (with RAM added), and two out-of-bounds panics on short input.
- **Regression:** `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **672, zero failed, zero ignored** (624 core, 48 frontend). fmt and workspace-wide strict Clippy pass; all eight checksum-gated fixture scripts pass.
- **Kept as is, by choice:** `from_bytes(&[u8])` copies the ROM once at load (at most 2 MiB); the checksum is checked after the fields, so a corrupted code byte is reported as that code. Neither is covered by the contract.

## C2 test contract (agreed 2026-11-27, [#91](https://github.com/Lorithan/gameboy-emu/issues/91))

**Names.** The tests call two `Cartridge` methods; their visibility is the user's choice (`pub(crate)` keeps the public API at `Bus`):
- `read(&self, addr: u16) -> u8` and `write(&mut self, addr: u16, value: u8)`, for 0000-7FFF and A000-BFFF. Other addresses are never passed. `read` takes `&self`: reads have no side effects, so DMA can use it.
- RAM is allocated when the cartridge is built, sized by the header, filled with `0x00` (decision 3). `rom()` still returns the whole image.
- **ROM-only:** reads as before; every write is ignored; A000-BFFF reads `FF`.
- **Bus:** reads and writes of 0000-7FFF and A000-BFFF go to the cartridge, and the OAM DMA source path reads 0000-7FFF and A000-BFFF through `read`.
- The C3 API (`has_battery`, `ram`, `load_ram`, the change counter) is not part of C2.

**Tests,** written ahead of implementation:
- `src/memory/cartridge/tests/mbc1.rs` (9): an independent model of rules 1-4; every BANK1 value against eight BANK2 and four MODE values (including high bits that must be dropped) for every ROM size; twelve literal bank numbers from the Pan Docs examples; every RAMG value at three addresses; RAM banking by mode and size; contents kept while disabled; initial state; ROM-only; and 4,000 random accesses on each of the 31 accepted MBC1 combinations, checking the ROM never changes.
- `src/memory/tests/cartridge_bus.rs` (3): every 0000-7FFF and A000-BFFF address through the Bus against an identically driven second `Cartridge`; ROM-only A000-BFFF unmapped; OAM DMA from disabled RAM, enabled RAM and a switched ROM bank.
- **Mooneye:** twelve `mooneye_mbc1_*` tests in `tests/cpu_rom_runner.rs`, the [manifest](../../tests/fixtures/mooneye-mbc1.json) and `tests/scripts/run-mooneye-mbc1.ps1`, which checks all 24 hashes first. The ROMs come from the already pinned archive; multicart_rom_8Mb is excluded (decision 1). Six get larger M-cycle caps (see the manifest): bits_ramg runs 6.1 million M-cycles.
- **Validation:** against a throwaway reference in a scratch worktree, all new tests and all twelve Mooneye ROMs pass, and so does the rest of the workspace (the only failures were four fixtures whose ROMs are not in the worktree). Of 30 deliberate breaks, 29 fail at least one test; the survivor is equivalent to the reference. One break first survived (a ROM-only cartridge banked like an MBC1), and the ROM-only test was strengthened to catch it.
- **Also required:** every existing ROM-only fixture keeps its M-cycle count.

## C2 result (complete 2026-11-28)

- **Implemented by the user** in `src/memory/cartridge.rs` and `src/memory.rs`, as agreed: `Cartridge` owns the ROM, the RAM (an empty `Box<[u8]>` when there is none, zero-filled otherwise) and a private `Mapper` enum (`RomOnly | Mbc1(Mbc1)`, `Mbc1` holding the four registers). The mapper only computes offsets (`rom_offset`, `ram_offset`) and register writes; `Cartridge::read` and `write` touch the bytes. The Bus and the OAM DMA source path delegate 0000-7FFF and A000-BFFF.
- **Review** caught, before the tests ran, a RAM-enable check of `value & 0xA > 0` (bits 1 or 3, not the low nibble) and a ROM-only arm that used the address as a bank number.
- **Regression:** `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **696, zero failed, zero ignored** (648 core, 48 frontend). fmt and workspace-wide strict Clippy pass; all nine checksum-gated fixture scripts pass, `run-mooneye-mbc1.ps1` with all twelve ROMs at the same M-cycle counts as the scratch reference (232,348 to 6,113,608).
- **Unchanged behaviour:** every existing Mooneye fixture's M-cycle count, the demo ROM frame and picture counts and dmg-acid2's breakpoint (324,819 M-cycles, 12 frames) are identical to `32ab940`, compared line by line from the same release-build commands.
- **Limit:** multicart_rom_8Mb is not run (decision 1).

## C3 core test contract (agreed 2026-11-28, [#92](https://github.com/Lorithan/gameboy-emu/issues/92))

**Names.** All `pub`, since the frontend uses them:
- `Cartridge::has_battery(&self) -> bool`: true exactly for type `03`.
- `Cartridge::ram(&self) -> &[u8]`: the whole RAM, bank 0 first (bank *n*'s A000-BFFF is `ram()[n * 0x2000..][..0x2000]`), the usual `.sav` layout. Empty without RAM.
- `Cartridge::load_ram(&mut self, data: &[u8]) -> Result<(), RamLengthError>`:
  - The length must equal `ram().len()`; a cartridge without RAM accepts only an empty slice.
  - On success, every byte is replaced.
  - On error, nothing changes.
  - It never changes the mapper registers or `ram_writes()`, so a load is not a write.
  - It works with or without a battery. Loading only battery saves is the frontend's choice.
- `Cartridge::ram_writes(&self) -> u64`: 0 at start, plus one (wrapping) for every write that reaches RAM, including one that stores the byte already there. Writes while RAM is disabled, writes on a cartridge without RAM, register writes and reads do not count, and neither do OAM DMA reads.
- `RamLengthError { pub actual: usize, pub expected: usize }`: its own type, not a `CartridgeError` variant, because `load_ram` fails only this way and the frontend handles it differently from a bad ROM. It derives `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`, and implements `Display` (showing both lengths) and `std::error::Error` with no source. It is exported from `memory`.
- `Bus::cartridge(&self) -> &Cartridge` (visibility the user's choice; the tests are in the crate) and `System::cartridge(&self) -> &Cartridge` (`pub`).
  - Access is read-only. The frontend calls `load_ram` before building the `System`, and after that RAM changes only through emulated writes.

**Tests,** written ahead of implementation:
- `src/memory/cartridge/tests/saves.rs` (11), each over every accepted MBC1 combination unless noted:
  - only type `03` has a battery;
  - RAM has the header size and starts zeroed;
  - the bank layout of `ram()`, for 32 KiB and for 8 KiB with BANK2 set;
  - `load_ram`:
    - replaces every byte, and reads see it in every bank;
    - leaves RAM disabled;
    - a second load replaces the first;
    - with no RAM, only an empty save is accepted;
    - every other length (0, 1, ±1, double, 2, 8, 32 and 64 KiB) gives the exact error and changes nothing;
    - leaves the count and the registers alone;
  - `ram_writes`:
    - literal cases: disabled, registers, repeated values, reads, re-disabled;
    - no count without RAM;
    - 3,000 random accesses per combination against an independent count;
  - the error's traits and message.
- `src/memory/tests/cartridge_bus.rs` (+1): `Bus::cartridge` and the count through the Bus, with CPU and DMA reads not counted.
- `tests/core_api.rs` (+1): a public-API run in which a save is loaded, a program enables RAM and writes A000 and BFFF, and `System::cartridge` shows the RAM, a count of 2, the battery and the title.
- **Validation:** against a throwaway reference in a scratch worktree, all new tests pass, as do the rest of the workspace and strict Clippy. All 18 deliberate breaks fail at least one test, and none fails only because it doesn't compile. The breaks covered:
  - counting disabled writes, register writes or only changed bytes;
  - setting the count instead of adding;
  - a load that counts or resets the count;
  - partial or short loads accepted;
  - an empty load accepted;
  - swapped error fields;
  - a battery from RAM alone, or on ROM-only;
  - a load that enables RAM or resets the mapper;
  - `ram()` returning bank 0 only;
  - a message without the actual length;
  - reversed banks on load;
  - swapped RAM banks.
- **Not tested:** the count wrapping past `u64::MAX`, which would take 2^64 writes.

## C3 core result (complete 2026-11-28)

- **Implemented by the user** in `src/memory/cartridge.rs`, `src/memory.rs` and `src/system.rs`, as agreed:
  - `has_battery`, `ram`, `load_ram` and `ram_writes` on `Cartridge`;
  - `RamLengthError`, exported from `memory`;
  - the count is bumped only inside the branch where a write reaches RAM;
  - `Bus::cartridge` and `System::cartridge`, both `pub`.
- **Regression:** `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **709, zero failed, zero ignored** (661 core, 48 frontend). fmt and workspace-wide strict Clippy pass; all nine checksum-gated fixture scripts pass.
- **Review notes (optional, not covered by the contract):**
  - The count uses `+= 1`. The contract says wrapping, and `wrapping_add(1)` says so in the code, although 2^64 writes can never happen.
  - `load_ram` works out the expected size from the header. `self.ram.len()` is already that size, and `copy_from_slice` would reuse the buffer instead of allocating a new one.
- **Next:** the frontend half (`.sav` loading and writing, the save timing, and the title in the window).

## C3 frontend test contract (agreed 2026-11-28, [#92](https://github.com/Lorithan/gameboy-emu/issues/92))

**A new `saves` module** (`frontends/sdl/src/saves.rs`), with no SDL in it:
- **`save_path(rom: &Path) -> PathBuf`** gives the same folder and stem as the ROM, with the extension `.sav` (`my.game.gb` → `my.game.sav`, `noextension` → `noextension.sav`).
- **`temp_path(save: &Path) -> PathBuf`** appends `.tmp` (`tobu.sav` → `tobu.sav.tmp`).
- **`write_save(path: &Path, data: &[u8]) -> io::Result<()>`:**
  - writes the temporary file, calls `sync_all`, then renames it over `path`;
  - a stale temporary file is overwritten;
  - on any error, it removes the temporary file and leaves `path` as it was.
- **Constants:** `QUIET` (2 s), `MAX_DELAY` (10 s) and `RETRY` (10 s), all `Duration`.
- **`Autosave`**, a pure timer driven by `ram_writes()` values and `Instant`s:
  - `new(writes)`: nothing is unsaved.
  - `observe(writes, now)`: a different count is a change at `now`. The same count is not a change.
  - `due(now) -> bool`: true when there are unsaved changes and either:
    - `now` is at least `QUIET` after the last change, or
    - `now` is at least `MAX_DELAY` after the first change since the last save. This cap is for games that write RAM constantly.

    After a failure, it is instead true exactly when `now` is at least `RETRY` after the failure. Changes during that wait don't bring the retry forward.
  - `saved()`: everything observed is now saved. It clears the cap and any retry wait.
  - `failed(now)`: starts the retry wait.
- **`OpenError`:** `WrongSize(RamLengthError)` or `Unreadable(io::Error)`. It derives `Debug`, and its `Display` shows both lengths or the I/O error.
- **`SaveFile`** derives `Debug`:
  - `open(rom: &Path, cartridge: &mut Cartridge) -> Result<Option<SaveFile>, OpenError>`:
    - no battery gives `Ok(None)`, and the file is never read or written;
    - a missing `.sav` gives fresh RAM, and the file isn't created until there is something to save;
    - the right size is loaded into RAM;
    - a wrong size or an unreadable file gives `Err`. Nothing is loaded, and since there is no `SaveFile`, nothing can overwrite that file this session.
  - `path(&self) -> &Path`.
  - `tick(&mut self, cartridge: &Cartridge, now: Instant) -> io::Result<bool>`:
    - observes the count;
    - writes when the timer is due;
    - returns `Ok(true)` when it wrote;
    - on an error, starts the retry wait and returns the error.
  - `flush(&mut self, cartridge: &Cartridge) -> io::Result<()>`: the end-of-session write. It writes only when there are writes not yet saved, whether or not the timer is due.
- **`session::window_title(title: Option<&str>, file_stem: &str) -> String`** gives `"TITLE - gameboy-emu"`, falling back to the file stem.

**Session wiring** (manual check, no unit tests):
- `Session` takes the ROM path, opens the save before building the `System`, and calls `tick` once per `update`.
- It calls `flush` at every session end: Esc, opening another ROM, an emulation error, Quit and closing the window. The end-of-session save is an explicit call, not `Drop`, so its error can be shown.
- **Errors:**
  - while running, an open error or a failed autosave shows as a notice in the window for a few seconds;
  - a failed final save shows on the picker;
  - on Quit, it goes to stderr.
- The window title uses `window_title`.

**Tests,** written ahead of implementation: `frontends/sdl/src/saves/tests.rs` (22) and `session/tests.rs` (+1). They cover:
- **Paths:** dots in folders and stems, no extension, upper case.
- **Timer:** every boundary to the nanosecond: the quiet rule and its restart, the cap with writes every half second, `saved()` resetting the cap, and the retry wait.
- **Writing:** a replace, a stale temporary file, a failure with a directory in the save's place.
- **Opening:**
  - no battery, for four cartridge kinds, with an existing file left untouched;
  - missing;
  - right size, for 8 and 32 KiB;
  - five wrong sizes: not loaded, file untouched;
  - unreadable;
  - the error messages.
- **Running:**
  - `tick` timing;
  - no rewrite without new RAM writes, checked by changing the file behind the `SaveFile`'s back;
  - `flush` catching writes that `tick` hasn't seen;
  - a failed autosave retried ten seconds later;
  - a failed `flush`.

**Validation:**
- Against a throwaway reference in a scratch worktree, all 23 pass, as do the other 48 frontend tests and strict Clippy on the tests.
- Of 28 deliberate breaks, 27 fail at least one test, and none fails only because it doesn't compile.
- One break, a retry wait not cleared by a later save, first survived, and the retry test was strengthened to catch it.
- The survivor starts the timer from 0 instead of the count at `open`. That's equivalent in practice, because a freshly loaded cartridge has written nothing.

**Manual evidence:** with a battery game, a save survives quitting and relaunching; Esc and opening another ROM save too. I'll say before any check that opens the window.

**Assistant's window checks (2026-11-29),** with Tobu Tobu Girl, pinned early from C4 in [mbc1-software.json](../../tests/fixtures/mbc1-software.json). The ROM is MBC1+RAM+BATTERY, 256 KiB ROM and 8 KiB RAM. Each run used the release build, sent no keys, and closed the window normally:
- **With no save:** the title showed `TOBU - gameboy-emu`. The game writes its save area at boot, and `tobu.sav` (8,192 bytes) existed after 4 s, with no `.tmp` left over.
- **Relaunched with that save:** the file was unchanged byte for byte.
- **With a 100-byte `tobu.sav`:** the notice read "... expected: 8192 bytes, found: 100 bytes", and the file was still the same 100 bytes after the session.
- **Still the user's to check, since it needs play:**
  - progress saved by the game survives quitting and relaunching;
  - Esc and reopening the same ROM keep it.

## C3 result (complete 2026-11-29)

- **Implemented by the user:**
  - in the core, as in "C3 core result";
  - in `frontends/sdl/src/saves.rs`, as contracted: paths, `write_save` through a temporary file, `Autosave`, `OpenError` and `SaveFile`;
  - in `session.rs`: `SaveFile` opened before the `System`, `tick` after the frames and also while paused, `flush`, notices for 5 s, and `window_title`.
- **Wiring in `lib.rs`, done by the assistant at the user's request:**
  - `flush_session()` and `Screen::report`. A picker appends a save error to an error it already has; a session shows it as a notice.
  - `set_screen` flushes the outgoing game, and on Quit an error goes to stderr.
  - **An ordering bug fixed:** `load` built the new session, which reads the `.sav`, before the old one was saved. So reopening the same ROM could load the older save, and then overwrite the newer one with it. `load` now saves first. Saving twice in a row is safe, because the second save finds nothing unsaved.
- **Review caught:**
  - in `Autosave`: no change check in `observe`, an unreachable quiet rule, `>` for `>=`, and a retry wait that started at `now` and was never cleared;
  - `File::open` for the temporary file;
  - an `is_file()` check that treated an unreadable save as missing, so it would later have been overwritten;
  - cleanup only after a failed create, which had nothing to clean up;
  - a doubled " - gameboy-emu" in the window title.
- **Regression:** `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **732, zero failed, zero ignored** (661 core, 71 frontend). fmt and workspace-wide strict Clippy pass.
- **Manual:**
  - the assistant's window checks above;
  - the user cleared a level in Tobu Tobu Girl, and the save survived quitting and relaunching;
  - `tobu.sav` was rewritten at 8,192 bytes, with no temporary file left, holding new data at 0000-0001 and 003A.
- **Limit:** Esc, or reopening the same ROM, with *unsaved* progress (within 2 s of a write) was not shown by hand. It relies on the save in `load` and on a second save writing nothing, which the `flush` tests cover.

## C4 result (2026-11-29, [#93](https://github.com/Lorithan/gameboy-emu/issues/93))

- **Pinned:** Tobu Tobu Girl, in [mbc1-software.json](../../tests/fixtures/mbc1-software.json). The ROM is Homebrew Hub's copy at a pinned revision, and it matches that revision's git blob. Its LICENSE and README match their blobs at the game repository's commit.
- **Smoke tests** in `tests/mbc1_software.rs` (3, ignored), run by `tests/scripts/run-mbc1-software.ps1` after it checks the three hashes. The expected save contents come from the game's source (`main.c` `initRAM`, `ram.c`, `ram.h`), not from this emulator:
  1. **A fresh boot:** RAM equals the signature `TOBUTOBU` at offset 120 plus a dash counter of 1 at 58, and nothing else, after exactly 73 writes.
  2. **An existing save** (signature, a level 1 record, dash counter 0) is unchanged after 600 frames, with zero writes.
  3. **Start:** after 600 frames at least two distinct pictures have been drawn, which needs banked data. Pressing Start three times shows pictures that two identical runs without input never show, and those two runs match each other. A first version that only counted new pictures passed even without input, because the title screen animates, so it was replaced. With the presses removed, the test fails.
- **Play-through:** the user cleared a level, and the save survived quitting and relaunching (C3 result).
- **Regression:** 735 passed, zero failed, zero ignored (664 core, 71 frontend). fmt and strict Clippy pass; all ten fixture scripts pass.
- **Review:** [M5 completion review](../M5_COMPLETION_REVIEW.md), proposed.

## Saves (frontend)

- **Where:** next to the ROM, same stem, `.sav`: raw RAM bytes, the format other emulators use, so saves move between them (decision 4).
- **Loading:** when a battery cartridge loads, read its `.sav` if one exists.
  - Wrong size: do not load it, show a warning, and **never overwrite that file** for the rest of the session. Losing a player's save is the worst failure here.
  - Missing: start with fresh RAM.
- **Writing:** write to `name.sav.tmp`, then rename over `name.sav`, so a crash mid-write cannot leave a half-written save.
- **When:** at the end of every session (another ROM, Esc, closing the window), and while running when RAM has changed and nothing has been written for a few seconds (decision 5).
- **Errors** (read-only folder, disk full) show in the window and are retried at the next save point; the game keeps running.

## Decisions (agreed 2026-11-26: all recommendations)

1. **MBC1M multicarts.** Recommended: **out of M5.** Detection is a heuristic (a Nintendo logo in bank `0x10`), few real cartridges use it, and it needs a second wiring mode. multicart_rom_8Mb is then expected to fail and is recorded as a limit. Alternative: add it as a final slice.
2. **RAM size code `01`.** Pan Docs: no cartridge ever had 2 KiB RAM, but some public-domain ROMs use `01` by mistake. Recommended: **reject** for now, with its own error; revisit if a ROM we care about needs it.
3. **Initial RAM content.** Recommended: **`0x00`**, as for WRAM. Real SRAM powers up with arbitrary data and games that care format it; `0xFF` is the other common choice.
4. **Save location.** Recommended: **next to the ROM**. Simple and conventional; it fails in read-only folders, which the error path covers. Alternative: a per-user data folder, which needs a naming scheme to keep ROMs with the same name apart.
5. **When to save.** Recommended: **session end plus a few seconds after the last RAM change**. Session end alone loses progress if the program crashes or the machine loses power.

## Slices (proposed issues)

| Slice | Scope | Evidence |
| --- | --- | --- |
| C1 header [#90](https://github.com/Lorithan/gameboy-emu/issues/90) | Parse and validate types `00`-`03`, ROM and RAM sizes and their combinations; ROM of any accepted size; `title()` | Header tests: every accepted combination, every rejection with its error, exact-length files, titles (11/15/16 characters, padding, CGB flag) |
| C2 MBC1 [#91](https://github.com/Lorithan/gameboy-emu/issues/91) | The mapper: registers, rules 1-6; Bus and DMA delegation | Local tests against an independent model of rules 2-4 (every register value, both modes, every ROM size); Bus tests for A000-BFFF and DMA from cartridge RAM; 12 Mooneye MBC1 ROMs through a new hash-checked script |
| C3 saves [#92](https://github.com/Lorithan/gameboy-emu/issues/92) | Core RAM API; frontend `.sav` loading and atomic writing, the mismatch rule, save timing; header title in the window | Core API tests; frontend tests for pure path and timing functions; manual: a battery game's save survives quitting and relaunching |
| C4 software [#93](https://github.com/Lorithan/gameboy-emu/issues/93) | Pin MBC1 homebrew, at least one with RAM and battery (Tobu Tobu Girl is MBC1+RAM+BATTERY; Porklike, PostBot, JP and Domination are candidates); smoke tests; play-through; M5 review | Hash-pinned manifests with licences; headless smoke tests; the user's play-through |

Existing ROM-only fixtures must keep identical M-cycle counts throughout.
