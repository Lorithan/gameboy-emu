# M6: common mappers

**Agreed 2026-11-29:** the user accepted all eight recommended decisions below, with decision 2 revised to keep the clock in step with wall time during a session as well, and with the save footer hand-encoded (no serde). The architecture is a proposal, open to the user's changes within the agreed behaviour. Each slice's test contract is agreed separately before its implementation. M6's gate ([plan](../PROJECT_PLAN.md)): "banking against independent models and pinned test ROMs, battery saves through the M5 path, selected software". Nothing below changes M5's agreed MBC1 behaviour.

The user's goal sets the order: Pokémon Red and Blue need MBC3 (type `13`), Yellow needs MBC5 (`1B`), and Gold and Silver need MBC3 with the real-time clock (`10`). All are CGB-compatible (`0143 = 80`), which is already accepted and run as DMG.

## Sources

- **Behaviour:**
  - Pan Docs [MBC2](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/MBC2.md), [MBC3](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/MBC3.md) and [MBC5](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/MBC5.md), pinned at gbdev/pandocs `bff7a25`.
  - Gekkio's gb-ctr chapters [MBC2](https://github.com/Gekkio/gb-ctr/blob/8a7a0128e6cf3ca59cdfdf802d08cf9c53c01d21/chapter/cartridges/mbc2.typ) and [MBC5](https://github.com/Gekkio/gb-ctr/blob/8a7a0128e6cf3ca59cdfdf802d08cf9c53c01d21/chapter/cartridges/mbc5.typ), pinned at `8a7a012`. The Mooneye sources cite these. The MBC3 chapter is only a stub, so the MBC3 and RTC rules come from Pan Docs and from the two RTC test ROMs' documented expectations.
- **One conflict:** Pan Docs and gb-ctr disagree on the MBC5 RAM gate (decision 4).

## Test sources (recorded before any fixture is added)

No ROM binary is committed. Each ROM is cached under the ignored `target/test-roms/` and checked by hash before it runs, as in M5.

### Mooneye MBC2 and MBC5: already in the pinned archive

The archive is `mts-20260714-0944-31510e1.zip`, sha256 `18aa2946…f7d3f2`, from source revision `31510e12eea6286d36eea060a6adde755e1067aa`, under the MIT licence. Its provenance and licence are in [mooneye-reg-f.json](../../tests/fixtures/mooneye-reg-f.json). No new download is needed. On 2026-11-29 all 32 cached `.gb`/`.sym` files below were compared with their archive entries and are identical. Each source says its result was verified on a flash cartridge with a genuine MBC2A or MBC5 chip.

| ROM | Header (type/ROM/RAM) | Source blob | ROM sha256 | Symbols sha256 |
| --- | --- | --- | --- | --- |
| mbc2/bits_ramg | 06 / 00 / 00 | `0bd3fb2f` | `6b112253bf92c83da4fedc7dc29ee6457ea88ee9ed15de71fddc9714440129c9` | `de2b2dc88948fd9c94347d90f773b04797c7b3ceb8a307c1c839e35cb7e10d4c` |
| mbc2/bits_romb | 06 / 01 / 00 | `4b26be38` | `7d7684f05ce489be7485dfe0b2e789f8c85b317e981637afb2813047002b8e7c` | `2d207f57e07df3f0613113fd94c83008dce0f397ef2cdd0167a97eaa4511efa3` |
| mbc2/bits_unused | 06 / 03 / 00 | `7d06603f` | `14813cb3305e52ecfd84887797ed606b6b804db68196397bb6a7cd0d824d57b3` | `e722aa1cd5989b82fcaf0254e66aa61b56b81b1c56fa1a327551481513254c07` |
| mbc2/ram | 06 / 00 / 00 | `535d13ed` | `dc039f0796c35bc749d564610aee7cace339560555298256e4824e915a38c141` | `d64c7580325f7b645014a5eca4c10fc2b6e6ae0b2dbefca656d8486a9faf1fef` |
| mbc2/rom_512kb | 05 / 01 / 00 | `91363dec` | `4748aeda444bee6520e1bd2268870b53c080a61adc4039c8f32eb101a03df635` | `2e7b229728b5b5494fa2f36c2d66a8c776855c3ae49580b2caab4f40278e6475` |
| mbc2/rom_1Mb | 05 / 02 / 00 | `cd5f9c68` | `d1f772ae92234265bc54a023924ac98d4efcb1b59b3c8c2f388afbaca19969d7` | `ec6116d441c4f23fe734b55bfc4319192d729394bdbba13d615ec14936ede880` |
| mbc2/rom_2Mb | 05 / 03 / 00 | `6cdb4e57` | `0463c1a364b717d10680e58b2e95854dadcacbdfabe9f7d39f17eb826ef42e69` | `49430796b0f6dfaa1de60c6030efb7b756020c4d5bd8281165472668a3f1fa20` |
| mbc5/rom_512kb | 19 / 01 / 00 | `560a49a3` | `6aad3b6b80f5b7308e79ef1acda4a045febe1eddf5021cecc3873d63c3e734ff` | `4d726cfef5932c6649b136d9f62c2f89654d49077c102b0f79bc382f4dee4bd2` |
| mbc5/rom_1Mb | 19 / 02 / 00 | `232b9dfe` | `5170771b8183f7e5e10c2f40d7b3e18d170657b5906305caf111776e2277b425` | `ab951b2e53f2499624b82b174f76ab57409fa4ddd94b6d9700b5f9ba3bea0203` |
| mbc5/rom_2Mb | 19 / 03 / 00 | `21fff04c` | `e93c53a71292b0066cba749a46fde2119b8733580b403189d3987e922588f0ca` | `bd87cba4e6d04b2a39a0854e3ee62c98d026c08fc2c73b4dd72d1cca1bb12aed` |
| mbc5/rom_4Mb | 19 / 04 / 00 | `81b4ab75` | `188410388f84a5569c2a9f9d6c6e9e269f40d831ea4b718c0ae251d518ecf8c3` | `65c3a1fe84b581108e54801b525802ca474723f5ff317888361ae57b11c7352a` |
| mbc5/rom_8Mb | 19 / 05 / 00 | `d08181a0` | `81e32dc0cfe3940f3be759b1206ac5c46ca42acc64b7848e7de586ec1aa1973e` | `3fa320d08dd97f118c467ee944eb1c7dd022a08d40ac668ef106f54fc9886ac4` |
| mbc5/rom_16Mb | 19 / 06 / 00 | `ad3a2a70` | `315ac9d9d7a3adda80f5fa8dee5826912bd99961e9539bd39ca8b440464ae794` | `7adec22332f48ff72ff2a5397c7bd0a3a3933b7ad1bca3135f601e42c84222b4` |
| mbc5/rom_32Mb | 19 / 07 / 00 | `ceeeeef0` | `665b18d5e876f527e2c05579f7166641539fe895522711906c468f75bd00ec90` | `dbe99ad6cf84de117f96972f50f7de6a04d6b66a9861864d74f61fe1ca0cf68f` |
| mbc5/rom_64Mb | 19 / 08 / 00 | `a98b780e` | `e02ff0175932f76e01421a11b202a3840eb4dad70d735819b7dca45aedefe3c5` | `72596ea15a31b3aee995b29b5d73c05ff4a6bb680c18fa56f85ab3d40a6eaf3b` |
| acceptance/oam_dma/sources-GS | 1B / 00 / 02 | `01519282` | `35a38c640047c38b63da0b929f9d744914ee53555e7ccc6853bcc0e82185f11e` | `3604f44de57b56e914d908cb9ec52f91921bb2424ae1246adf5aa5b4056e79ad` |

Notes:
- The full 40-character blob SHAs are recorded when the manifests are written.
- `sources-GS` is the OAM DMA ROM that M4 [excluded](../../tests/fixtures/mooneye-oam-dma.json) because it needs MBC5. It joins the OAM DMA fixtures in G2.
- The MBC5 suite has **no RAM tests**: all eight ROMs are type `19` without RAM. MBC5 RAM is covered by the local model, `sources-GS` and software.
- `rom_32Mb` and `rom_64Mb` are 4 and 8 MiB, which needs ROM size codes `07` and `08`.

### MBC3 real-time clock

| | Mealybug `mbc3_rtc` | rtc3test v004 |
| --- | --- | --- |
| Source | [mattcurrie/mealybug-tearoom-tests](https://github.com/mattcurrie/mealybug-tearoom-tests) `70e88fb90b59d19dfbb9c3ac36c64105202bb1f4`, `src/mbc/mbc3_rtc.asm` blob `7650508bad2f0a4622c97d889ee86aca5a0f9cb4` (mgblib submodule `1d9045a4`) | [aaaaaa123456789/rtc3test](https://github.com/aaaaaa123456789/rtc3test), tag `v004` = `80ae792bf1b3c3387929b912e6df001af3511e24` |
| Licence | MIT | Unlicense (public domain) |
| Binary | Not released upstream. Built by c-sp in [game-boy-test-roms](https://github.com/c-sp/game-boy-test-roms) v7.0 (MIT), `game-boy-test-roms-v7.0.zip` sha256 `b9a9d7a1075aa35a3d07c07c34974048672d8520dca9e07a50178f5860c3832c`, entry `mealybug-tearoom-tests/mbc/mbc3_rtc.gb` | The upstream release asset `rtc3test.gb` (the release records no digest) |
| ROM sha256 | `6cde433ad6464a553b7bdba77f0f101b447d8c5cfa614302692174415ce77915` | `a271013fb37ea1d927b854798401320b220d57abb3ca77f3d318ceb8a9def30d` (`.sym` `8e203cc964b458e82863c31ac4ace6877113033d47fb0b9cbdec034ed1d31f74`) |
| Header | `10` MBC3+TIMER+RAM+BATTERY, 32 KiB ROM, 32 KiB RAM, CGB flag `80` | `0F` MBC3+TIMER+BATTERY, 32 KiB ROM, **no RAM**, CGB flag `80` |
| Reports | Automatically: `Quit` sets B/C/D/E/H/L to 3/5/8/13/21/34 on a pass (`42` on a fail) and executes `LD B,B`, the convention the existing runner reads. **Before that it sends six bytes over serial and polls SC bit 7**, and this Bus reads FF02 as `FF`, so without a serial model it never finishes (decision 8). | On screen. A menu (A runs, Up/Down select) of three suites: basic, range and sub-second writes. Results go to the 9C00 tilemap; adding `0x40` to a tile marks green (pass) and `0x80` red (fail). Headless: drive the joypad, then decode the tilemap with the ROM's `charmap.asm`. |
| Expects | Nine tests: seconds tick, minute writes not resetting the sub-second counter, rollovers, latching, halting, a seconds write, **"a written value is not readable until latched"**, out-of-range increments, register widths. Expected bytes are in the ROM (`CorrectResults`). One second is `1048576` M-cycles in its source. No hardware-verification claim. | Documented in [tests.md](https://github.com/aaaaaa123456789/rtc3test/blob/80ae792bf1b3c3387929b912e6df001af3511e24/tests.md), with tolerances of 1 ms (tick) and 1.5 ms (sub-second writes), measured with DIV and TIMA. Written for flash carts; the expectations come from hardware. |
| Build | Not reproduced (RGBDS) | Not reproduced (RGBDS) |

Both time the clock against the CPU's own timer to within about a millisecond. They can only pass, and only run headless, if the clock advances with emulated cycles (decision 2).

### Considered and excluded

- **MBC3 Tester** (HyperHacker, disassembled by EricKirschenmann; in c-sp v7.0 as `mbc3-tester/mbc3-tester.gb`, sha256 `0d8e975612715b58997b51d54ae832508e0cd9139fe8bc765552d9c0e21f5583`):
  - The ROM is 4 MiB (ROM code `07`, type `11`), and the reference image ticks all 256 banks. That is MBC30 behaviour (an 8-bit bank register), outside MBC3's 2 MiB.
  - The reference is a screenshot from emulators, not hardware.
  - The upstream repository has no licence.
  - Excluded unless MBC30 is brought in (decision 5).
- **No Mooneye MBC3 suite exists.** MBC3 *banking* therefore has no external pass/fail ROM. Its evidence is the independent local model, software and the user's own Pokémon Red or Blue.

## Rules

Common to all three mappers, as for MBC1:
- Writes to 0000-7FFF go to the mapper, and ROM is never written.
- ROM bank numbers are masked to the cartridge's bank count, and RAM bank numbers to its RAM bank count. The address lines above the chip's size are not connected.
- Disabled RAM, missing RAM and unmapped selections read `0xFF` and ignore writes (project policy for open bus, as in M5).
- Register writes take effect immediately. Only the RTC has time.

### MBC2 (types `05`, `06`)

1. **Registers** are written anywhere in 0000-3FFF, and **address bit 8** chooses which:
   - **A8 = 0: RAMG.** Low nibble `0xA` enables RAM; any other value disables it.
   - **A8 = 1: ROMB.** Four bits. Writing 0 stores 1.
   - Both start disabled and at 1 respectively.
   - Writes to 4000-7FFF do nothing (`bits_unused`).
2. **ROM:** 0000-3FFF is always bank 0; 4000-7FFF is bank ROMB. ROM is at most 256 KiB (codes `00`-`03`).
3. **RAM** is built in: 512 four-bit cells, addressed by bits 0-8, so A000-BFFF repeats every 0x200 bytes.
   - A write stores the low nibble.
   - A read returns `0xF0 | nibble`. gb-ctr says the upper bits are undriven ("usually 1"), and Mooneye `ram` round 6 compares against `0xF0 | nibble`.
   - `ram()` is 512 bytes holding values `00`-`0F` (bank layout trivial).
   - The header's RAM code must be `00`.

### MBC3 (types `0F`-`13`)

1. **RAMG** (0000-1FFF): low nibble `0xA` enables both RAM and the RTC registers; anything else disables both. Pan Docs says "mostly the same as for MBC1". No ROM checks this.
2. **ROMB** (2000-3FFF): seven bits; higher bits are discarded. If the seven-bit value is 0 it acts as 1, which makes banks `20`, `40` and `60` reachable, unlike MBC1. The check comes before masking to the ROM size, as in MBC1 rule 2. 0000-3FFF is always bank 0. ROM is at most 2 MiB (codes `00`-`06`).
3. **RAMB/RTC select** (4000-5FFF), as a full byte:
   - `00`-`07`: the RAM bank, masked to the RAM bank count. Pan Docs lists `00`-`07`; with at most 32 KiB, `04`-`07` mirror `00`-`03`.
   - `08`-`0C`: an RTC register, on cartridges with a timer. Without a timer these are unmapped.
   - Anything else: unmapped (project policy; hardware behaviour unknown).
4. **RAM** is 8 or 32 KiB (codes `02`, `03`); bank n is at `n × 0x2000`, as in MBC1.
5. **Latch** (6000-7FFF): writing `01` latches when the previous write to this range was `00`. The latched copy changes only at a latch. A `01` with no `00` before it does nothing.

**The clock (types `0F`, `10`).** The registers, as the game sees them:

| Select | Register | Bits kept on write | Range a game normally writes |
| --- | --- | --- | --- |
| `08` | S, seconds | 0-5 | 0-59 |
| `09` | M, minutes | 0-5 | 0-59 |
| `0A` | H, hours | 0-4 | 0-23 |
| `0B` | DL, day bits 0-7 | 0-7 | 0-255 |
| `0C` | DH: bit 0 day bit 8, bit 6 halt, bit 7 day carry | 0, 6, 7 | |

6. **Reads return the latched copy**, with unused bits 0 (rtc3test "valid bits"; Mealybug register widths: writes of `FF` read back `C1`, `1F`, `3F`, `3F`).
7. **Writes change the live counter, not the latched copy** (Mealybug "not readable until latched": write `10`, latch, write `20`, read `10`; latch again, read `20`).
8. **Timebase.** While not halted, the clock counts emulated time. One second is **1,048,576 M-cycles** (2^20, the 32.768 kHz crystal against the 4.194304 MHz system clock; Mealybug's `ONE_SECOND`). Halting freezes the sub-second phase, and clearing halt resumes it (rtc3test "RTC off/400").
9. **Writing S resets the sub-second phase**, so the next tick comes a full second later (rtc3test RTCS/500 and RTCS/900). Writing M, H, DL or DH does not (RTCM/50, RTCH/200, RTCDL/800, RTCDH/300).
10. **One tick**, from the 6-bit, 6-bit, 5-bit and 9-bit counters:
    - S: 59 becomes 0 and carries; any other value becomes `(S + 1) & 0x3F`, with no carry (so 63 becomes 0 without carrying).
    - On a carry, M does the same with 59 and 63.
    - On a carry, H: 23 becomes 0 and carries; any other value becomes `(H + 1) & 0x1F`, with no carry.
    - On a carry, the day: 511 becomes 0 and **sets** DH bit 7; any other value adds 1. Bit 7 stays set until the game clears it.

    These rules reproduce every rtc3test range case (28:63:60 ticks to 28:63:61; 60-62 minutes increment; 24-30 hours increment) and Mealybug's out-of-bounds case.
11. **Initial state** (no save): all live and latched registers 0, running, sub-second phase 0, latch not armed (decision 6). rtc3test sets halt itself before it needs to.
12. **Advancing:** advancing the clock by *n* whole seconds (decision 2) is the same as *n* ticks under rule 10. It does nothing while halted, and it leaves the latched copy and the sub-second phase alone.

### MBC5 (types `19`-`1B`)

1. **RAMG** (0000-1FFF): see decision 4. The recommendation is gb-ctr: only exactly `0A` enables.
2. **ROMB0** (2000-2FFF): bits 0-7 of the bank. **ROMB1** (3000-3FFF): bit 0 is bank bit 8, and other bits are ignored. They start at 1 and 0. **Bank 0 is selectable** at 4000-7FFF, with no 0-to-1 rule. 0000-3FFF is always bank 0. ROM is at most 8 MiB (codes `00`-`08`).
3. **RAMB** (4000-5FFF): four bits, masked to the RAM bank count. 6000-7FFF does nothing.
4. **RAM** is 8, 32, 64 or 128 KiB (codes `02`, `03`, `05`, `04`).

## Accepted cartridges

| 0147 type | Kind | RAM codes | ROM codes | Battery |
| --- | --- | --- | --- | --- |
| `00`, `01`-`03` | as in M5 | as in M5 | as in M5 | `03` |
| `05` / `06` | MBC2 / +BATTERY | `00` only (512×4 built in) | `00`-`03` | `06` |
| `0F` | MBC3+TIMER+BATTERY | `00` only | `00`-`06` | yes |
| `10` | MBC3+TIMER+RAM+BATTERY | `02`, `03` | `00`-`06` | yes |
| `11` / `12` / `13` | MBC3 / +RAM / +RAM+BATTERY | `00` / `02`,`03` / `02`,`03` | `00`-`06` | `13` |
| `19` / `1A` / `1B` | MBC5 / +RAM / +RAM+BATTERY | `00` / `02`-`05` / `02`-`05` | `00`-`08` | `1B` |

Notes:
- **Rejected** with their type code: rumble MBC5 (`1C`-`1E`, decision 7), MBC30 (MBC3 with ROM `07` or RAM `05`, decision 5), and everything else as before.
- **Error changes:**
  - `RomSize` gains `07` (4 MiB) and `08` (8 MiB), and `RamSize` gains `04` (128 KiB) and `05` (64 KiB). Their derived order must still follow size, so 64 KiB is declared before 128 KiB.
  - ROM codes `07` and `08` with ROM-only, MBC1, MBC2 or MBC3, and RAM codes `04` and `05` outside MBC5, become `InvalidHeaderCombination` instead of `UnsupportedRomSize` or `UnsupportedRamSize`. A few C1 tests change accordingly. `01` (2 KiB) stays rejected (M5 decision 2).

## Proposed architecture

These are proposals, open to the user's changes within the agreed behaviour.

- **Header.** `CartridgeKind` gains one variant per mapper, so invalid combinations stay unrepresentable:
  - `Mbc2 { battery }`, since its RAM is implied;
  - `Mbc3 { ram: RamSize, battery, timer }`;
  - `Mbc5 { ram: RamSize, battery }`.

  `CartridgeKind::new` keeps reading like the table above. `has_battery` and the RAM size used by `load_ram` follow from the kind; MBC2's is 512. M5 review note: `self.ram.len()` is already the right size.
- **Mapper enum.** It becomes `RomOnly | Mbc1 | Mbc2 | Mbc3 | Mbc5`, each holding its registers. It stays an enum, not a trait object (M5 reasoning: closed set, `Debug`, every case in one `match`).
- **External RAM is no longer just an offset.** MBC2 needs nibble reads, and MBC3 maps clock registers into A000-BFFF. Proposal: the mapper says *what* the address selects, as a small private enum (for example RAM at an offset, MBC2 RAM at an offset, an RTC register, or nothing), and `Cartridge::read`/`write` act on it. The cartridge still owns the bytes; the mapper still owns the registers. `read` stays `&self` and pure, so OAM DMA from A000-BFFF needs no special case, including from an RTC register.
- **The clock is its own type,** owned by the MBC3 variant when the cartridge has a timer. It holds the live and latched registers, the sub-second phase and the latch state, and has no knowledge of the bus. It can be tested alone: tick, write, latch, advance.
- **Driving the clock.** `Bus::advance_mcycle` calls the cartridge once per M-cycle, as it does the timer, the PPU and DMA. For every other cartridge this is a no-op, so **no existing fixture's M-cycle count can change**; the C2 comparison is repeated at G1, G2 and G4. Open point for G4: what emulated time does during STOP. The real crystal keeps running, and our STOP model is limited (#64).
- **The core still does no IO and reads no host clock.** Wall-clock sync is a number of whole seconds that the frontend passes in (decision 2), through a narrow `System` method rather than general mutable access to the cartridge.
- **Save API.**
  - `has_battery`, `ram`, `load_ram`/`RamLengthError` and `ram_writes` keep their M5 meaning for every new mapper, so **MBC2, MBC3 and MBC5 saves without a clock need no frontend change.** G1 and G2 check this with a test, not just by assumption.
  - The clock adds a small API in G4, names proposed there: whether there is a clock; read its live and latched registers; load them; advance by *n* seconds (on the cartridge before the `System` exists, and through a narrow `System` method afterwards); and a pure encoder and decoder for the save footer (decision 3), taking the timestamp as a number.
  - The codec lives in the core so that a future web frontend reuses it. It is hand-written with `to_le_bytes`/`from_le_bytes`, with no serde or other dependency (agreed 2026-11-29): the layout is defined by other emulators, and a serde format crate would tie it to that crate's settings.
  - Writes to RTC registers count in `ram_writes`, because they change saved state (decision 6).

## Decisions (agreed 2026-11-29: all recommendations, decision 2 as revised)

1. **Is MBC2 in?** Recommended: **in, as a late, independent slice (G6)** that can be dropped without touching the others.
   - For: seven Mooneye ROMs, verified on a real MBC2A, are already pinned, and the mapper is small. Its 512-byte, four-bit RAM also tests the claim that saves work unchanged for any RAM shape.
   - Against: nothing in the user's goal needs it, and **no MBC2 homebrew exists in Homebrew Hub**. A scan of all 1,260 ROM files at gbdev/database `da546b3` found no type `05` or `06`. Its software check would be waived and recorded as a limit.
2. **How is the clock driven?** Agreed: **by emulated time in the core, kept in step with wall time by the frontend.**
   - The core counts M-cycles (2^20 per second). It is deterministic, has no host clock, and can pass both RTC ROMs headless.
   - Emulated time falls behind wall time whenever emulation stops: the pacer drops a stall longer than three frames, `unpause` starts a fresh pacer, and dragging the window on Windows or sleeping the machine stops the loop. A real cartridge's crystal keeps running even with the console off.
   - **Sync rule (frontend):** the session keeps an anchor, a wall-clock time and an M-cycle count. On each update, the drift is wall seconds elapsed minus emulated seconds elapsed (M-cycles ÷ 2^20). When it reaches one second, the session advances the clock by the whole seconds and moves the anchor by the same amount, so the fraction carries over.
   - **At open,** the anchor is the save's timestamp, so the time since the last save is simply drift. Catch-up between sessions and resync after a pause are one mechanism. A save with no footer, or no save, anchors at the open time. *Refined 2026-12-03 (G5 contract): the anchor is the earlier of the save's timestamp and the open time, so a footer from the future cannot block later catch-ups.*
   - Emulated time never runs ahead, since the pacer never runs ahead of wall time, so the clock is never moved back. A host clock that went backwards gives no advance.
   - **Core cost:** one narrow `System` method to advance the clock by whole seconds. The drift arithmetic is a pure frontend type, tested to the nanosecond like `Autosave`.
   - **Visible effect:** after a pause or stall, the game's clock jumps forward by the lost time, as on hardware. Headless tests never use the sync.
   - The rejected alternative, reading wall time in the core, makes tests non-deterministic. It fails both ROMs' 1 ms tolerances under frame-paced execution, and it puts a host dependency into the core.
3. **How does clock state go into the save?** Recommended: **append the common 48-byte footer** that BGB and VBA-M write (and other emulators read):
   - five live registers (S, M, H, DL, DH), each as a little-endian `u32`;
   - the five latched registers the same way;
   - the UNIX time of the save as a little-endian `u64`.

   Details:
   - Only timer cartridges (`0F`, `10`) have it. Their `.sav` is RAM + 48 bytes (32,816 for Gold; 48 for rtc3test).
   - **Reading** accepts RAM + 48, RAM + 44 (the older 32-bit timestamp) and RAM alone, which starts a fresh clock and keeps the RAM. Any other length is `WrongSize`, as now, and is never overwritten.
   - **Writing** always produces 48 bytes, through the same temporary file and rename.
   - The alternative, a separate `.rtc` file, breaks moving saves between emulators and makes two writes, which cannot both be atomic.
4. **MBC5 RAM gate.**
   - gb-ctr says RAMG is a full 8-bit register and only `0A` enables (even `8A` disables).
   - Pan Docs says real MBCs enable on any low nibble `A`, but recommends that software write `0A`.
   - No pinned ROM checks it.

   Recommended: **gb-ctr**, from the same hardware research as the Mooneye suites. The conflict is recorded, and the tests pin the choice. Commercial software writes `0A` and `00`, so either rule runs them.
5. **MBC30.** Recommended: **out.** Only Japanese Pokémon Crystal used it, so it is a rarer mapper. The MBC3 Tester stays excluded, since its reference needs MBC30 and came from emulators.
6. **Clock policies.**
   - Recommended: **a fresh clock starts at zero and running.**
   - **RTC register writes count in `ram_writes`.**
   - **At session end, a timer cartridge's save is always written** (`flush` ignores the count for it), so the footer's state and timestamp are current.

   Between saves no clock-only autosave is needed. After a crash, the sync from the last save's timestamp covers the gap, because the clock ran in step with wall time.
7. **Rumble MBC5 (`1C`-`1E`).** Recommended: **reject in M6.**
   - The motor is RAMB bit 3, so only bits 0-2 select RAM.
   - Such cartridges are mostly CGB titles.
   - No pinned ROM or open homebrew uses rumble; the only one found is under CC BY-NC-ND.
   - Easy to add later.
8. **A minimal serial port, needed only for Mealybug's `Quit`.** Recommended: **yes, as its own small slice (G3), before the clock.**
   - SB reads and writes.
   - SC keeps bits 7 and 0, and other bits read 1.
   - Writing SC with bits 7 and 0 set starts an internal-clock transfer. With no link partner, it completes after 8 × 128 M-cycles: SB becomes `FF`, bit 7 clears, and IF bit 3 is set.
   - An external-clock transfer never completes.
   - Sub-bit phase against DIV is not modelled, and that is recorded as an approximation.
   - Without this, the RTC evidence is rtc3test alone, which needs joypad scripting and tilemap decoding. With it, Mealybug is a plain pass/fail fixture.
   - Every existing fixture must keep its M-cycle count. The Mooneye bodies write no SB or SC, and the runner stops at `LD B,B`.

   **Revised 2026-12-01 (G3 contract), on new evidence:**
   - **Timing:** the user chose to align the serial clock to the timer's internal counter, as on hardware, instead of counting from the SC write. The pinned Mooneye archive has `acceptance/serial/boot_sclk_align-dmgABCmgb`, verified on DMG ABC, which only passes with that alignment. The "not modelled" line above no longer applies.
   - **Fixture counts:** the last bullet was wrong. The runner stops at the sixth FF01 write, not at `LD B,B`. Mooneye's shared `quit` probes SC (`is_serial_broken`) and, once serial works, sends its six result bytes through `serial_send_byte`, which waits for each transfer with a short timeout. Every Mooneye count therefore grows by the same 1,523 M-cycles, after the test body has decided its result. The criterion becomes: every Mooneye count grows by exactly that amount with an unchanged outcome, and every other fixture output stays identical.

## Slices (milestone #8, opened 2026-11-29)

Each slice gets its test contract, agreed and checked against a throwaway reference in a scratch worktree with deliberate breaks, before the user implements it. A type is accepted in the same slice that maps it, so the parser never accepts a cartridge the core cannot run.

| Slice | Scope | Evidence |
| --- | --- | --- |
| **G1 MBC3 banking** [#95](https://github.com/Lorithan/gameboy-emu/issues/95) | Header for `11`-`13`; the MBC3 mapper (rules 1-5 without the clock); the external-RAM target refactor; battery for `13` | Independent model: every ROMB value for every ROM size `00`-`06`, every RAMB/select byte, RAMG, RAM for 8 and 32 KiB, random access on every accepted combination; Bus and DMA delegation; the M5 save API over the new kinds (`load_ram` sizes, `ram_writes`, battery); unchanged M-cycle counts. Software: Adjustris (save only, 32 KiB ROM). **Manual: the user's own Pokémon Red or Blue**, where a save survives a relaunch; nothing from it is committed. |
| **G2 MBC5** [#96](https://github.com/Lorithan/gameboy-emu/issues/96) | Header for `19`-`1B`; ROM codes `07`/`08`, RAM codes `04`/`05`; the mapper | Independent model as in G1 (9-bit ROMB on every size up to 8 MiB, bank 0 selectable, RAMB 4 bits, RAMG per decision 4); updated C1 error tests; **eight Mooneye MBC5 ROMs** and **`sources-GS`** through hash-checked scripts. Software: Big2Small or 5 mazes. Manual: the user's own Pokémon Yellow. |
| **G3 serial (minimal)** [#97](https://github.com/Lorithan/gameboy-emu/issues/97) | SB/SC, internal-clock completion and the interrupt (decision 8) | Local tests for every SC bit, completion timing, SB `FF` and IF bit 3, and no completion on an external clock; every fixture's M-cycle count unchanged. |
| **G4 RTC core** [#98](https://github.com/Lorithan/gameboy-emu/issues/98) (narrowed 2026-12-01) | Header for `0F`/`10`; the clock (rules 6-11); ticking from `Bus::advance_mcycle` | Independent model of rules 6-11: tick tables, invalid values, carry stickiness, halt and sub-second behaviour, latch arming; **Mealybug `mbc3_rtc`**, and **rtc3test**'s three suites run headless with a joypad script and a tilemap check (no red tiles; every expected line passes). |
| **G4b clock API and footer** [#102](https://github.com/Lorithan/gameboy-emu/issues/102) (split from G4, 2026-12-01) | The public clock API (read and load the clock state, advance by n seconds in bounded time: rule 12), the narrow `System` advance method, the hand-written footer codec (decisions 2, 3, 6). The switch to stop counting emulated cycles was deferred to fast-forward (2026-12-02) | Advancing n seconds equals n ticks, including for `u64::MAX` under a time limit; codec round trips and literal bytes for 44 and 48; no fixture output changes. |
| **G5 RTC saves and sync (frontend)** [#99](https://github.com/Lorithan/gameboy-emu/issues/99) | `.sav` with the footer: read 0/44/48, write 48, an always-write `flush` for timer cartridges; the wall-clock sync anchored at the save's timestamp, or at the opening if that is earlier (decision 2; refined 2026-12-03), running while paused | `saves` tests in the C3 style (sizes, wrong sizes never overwritten); a pure sync type tested to the nanosecond (whole-second steps, carried fractions, pauses, a host clock moved backwards); manual: the user's Pokémon Gold or Silver, or totp-gb or Breksta's Cat, with the clock moving on across a relaunch. |
| **G6 MBC2** [#100](https://github.com/Lorithan/gameboy-emu/issues/100) (decision 1) | Header for `05`/`06`; the mapper; four-bit RAM | Independent model (A8 selection over all of 0000-3FFF, nibble RAM, echoes); the 512-byte save through the unchanged frontend path; **seven Mooneye MBC2 ROMs**. No software exists (limit). |
| **G7 software and review** [#101](https://github.com/Lorithan/gameboy-emu/issues/101) | Pin the chosen homebrew with licences; headless smoke tests checked against each game's source, as in C4; play-throughs; M6 completion review | Hash-pinned manifests; smoke tests; the user's play-throughs; the review. |

## G1 test contract (proposed 2026-11-29, [#95](https://github.com/Lorithan/gameboy-emu/issues/95))

**Names.** G1 adds no public method. Everything goes through the existing `Cartridge` API (`from_bytes`, `header`, `read`, `write`, `rom`, `ram`, `load_ram`, `ram_writes`, `has_battery`) and the Bus.
- `CartridgeKind` gains `Mbc3 { ram: RamSize, battery: bool, timer: bool }`, public and with the derives of the other variants. `timer` is always `false` in G1; G4 accepts `0F`/`10` with `true`.
- The private mapper internals are the user's choice, including the external-RAM target enum from "Proposed architecture". G1 doesn't strictly need it (an offset or nothing still suffices without the clock), so it may wait until G4.

**Behaviour pinned** (MBC3 rules 1-5, "Accepted cartridges"):
- **Types `11`, `12` and `13` are accepted** with ROM codes `00`-`06`.
  - `11` needs RAM code `00`.
  - `12` and `13` need `02` or `03`.
  - There is no MBC1-style rule against a large ROM with a large RAM.
  - Any other RAM code for these types is `InvalidHeaderCombination`.
  - `0F` and `10` remain `UnsupportedCartridgeType`, and ROM `07` and RAM `05` remain unsupported size codes (MBC30, decision 5).
- **Battery:** only type `13`. **RAM:** the header size, zero-filled. `load_ram` takes exactly that size.
- **RAMG:** 0000-1FFF, low nibble `A`.
- **ROMB:** 2000-3FFF, seven bits. Zero acts as 1, checked before masking to the ROM size. 0000-3FFF is always bank 0.
- **Select byte:** 4000-5FFF, the full byte.
  - `00`-`07` choose RAM bank `value mod bank count`.
  - Every other value, including `08`-`0C`, is unmapped: reads `FF`, writes ignored and not counted.
- **6000-7FFF** has no effect without a clock.
- **Initial state:** bank 1 at 4000-7FFF, RAM disabled, select `00`.

**Tests,** written ahead of implementation:
- `src/memory/cartridge/tests/mbc3.rs` (12), against an independent model of the rules above:
  - the initial state on all 35 accepted combinations;
  - every ROMB byte on every ROM size, under six select and latch values;
  - 14 literal bank numbers: `20`/`40`/`60` reachable, `80` → 1, `40` on 1 MiB → 0, and others;
  - every RAMG byte at three addresses;
  - every select byte on 32 KiB, 8 KiB and no RAM;
  - every value written to 6000 and 7FFF, including `00`→`01`;
  - disabled RAM kept;
  - 4,000 random accesses on each of the 35 combinations, checking reads, the write count, the final RAM and an unchanged ROM;
  - the battery and RAM size;
  - the bank order of `ram()` and loads seen through every select value;
  - exact-size `load_ram` with wrong sizes changing nothing;
  - `ram_writes` with disabled, register, unmapped and no-RAM cases.
- `src/memory/cartridge/tests.rs`:
  - the C1 combination test now covers types `11`-`13` (67 accepted);
  - the unsupported-type test skips the accepted types;
  - +1 test pins MBC30 and the clock types as rejected for now.
- `src/memory/tests/cartridge_bus.rs` (+1): MBC3 through the Bus against an identically driven cartridge; OAM DMA from ROM bank `40`, from RAM bank 2 and from an unmapped select (`FF`); DMA reads not counted.
- `frontends/sdl/src/saves/tests.rs` (+1): MBC3 saves through the **unchanged** C3 path: no save file for `11`/`12` (file untouched); a 32 KiB type `13` save loaded, a change in bank 2 flushed; a wrong size refused and kept.
- `tests/core_api.rs` (+1): `CartridgeKind::Mbc3` is public and nameable.

**Validation:**
- Against a throwaway reference in a scratch worktree, the whole workspace passes: **690 passed, 0 failed, 61 ignored** (735 + 16 new; the ignored are the ROM fixtures). Strict Clippy passes on all targets.
- **All 28 deliberate breaks fail at least one test, and none fails only by not compiling.** The breaks covered:
  - RAMG as a full byte, any non-zero value, or 0000-0FFF only;
  - ROMB as 5 or 8 bits, or 2000-2FFF only;
  - the zero check after masking, or no 0-to-1 rule;
  - MBC1's unreachable `20`/`40`/`60`;
  - 0000-3FFF following the bank;
  - the clock range mapping RAM, nothing ever unmapped, only `00`-`03` mapped, the select stored as 3 bits, or 4000-4FFF only;
  - RAM banks unmasked or ignored, or a 4 KiB offset;
  - the latch writing the select or toggling RAM;
  - a battery on `12`;
  - `11` with RAM, or `12` without;
  - MBC1's large-ROM rule;
  - `timer: true`;
  - RAM always 32 KiB, or a load size of 32 KiB;
  - MBC3 mapped as MBC1.

**Also required at review:**
- Every existing fixture keeps its M-cycle count. The baseline at `c69ea99`, which is docs-only since `52e6299`, ran all ten scripts on 2026-11-29: all pass, 60 count lines recorded.
- Software: Adjustris (CC0, MBC3+RAM+BATTERY, saves only) is pinned by hash with its licence, with a smoke test checked against its source, after implementation.
- Manual: the user's own Pokémon Red or Blue, with a save surviving a relaunch. Nothing from it is committed. I will say before any check that opens the window.

## G1 mapper result (2026-11-29)

- **Agreed** by the user implementing against the contract as written.
- **Implemented by the user:**
  - first a pure split of `cartridge.rs` into `error.rs`, `header.rs` and `mapper.rs` (`9a692ab`, verified on its own: 735 passed, strict Clippy, all ten scripts with identical counts);
  - then `CartridgeKind::Mbc3`, header arms for `11`-`13`, and `Mbc3` in `mapper.rs`. It holds RAMG, a seven-bit ROMB and the select byte decoded on write into a private `BankRtcSelect` (`Bank(n)` or `Unmapped`; G4 adds the clock registers). RAM banks are masked by `ram_len`.
- **Review and the tests caught:**
  - a full-byte RAMG;
  - a ROMB mask of `0x8F`;
  - `Unmapped` falling through to RAM bank 0;
  - RAM-bank masking that handled only 32 KiB. It would have indexed past an 8 KiB RAM.
- **Regression:**
  - `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **751, zero failed, zero ignored**.
  - fmt and workspace-wide strict Clippy pass.
  - All ten fixture scripts pass, with all 60 count lines identical to the `c69ea99` baseline.
- **Clean-up by the user** (same day; 751 passed, fmt and strict Clippy clean):
  - the battery is now set per header arm instead of `(type_code & 0x0F) == 3`, which would have been wrong for `0F`, `10` and `1B`;
  - the redundant `bank - 4` branch is removed.
- **Note for G4:** `Mapper::ram_offset` returning `None` when `ram_len == 0` will hide the clock on type `0F`.
- **Manual (2026-11-29):** the user played their own copy of Pokémon (MBC3+RAM+BATTERY) in the window, got through a battle, saved, quit and relaunched; the save loaded. This was a short check, not a play-through. Nothing from the user's copy is in the repository.
- **Software (2026-11-29): Adjustris v1.1**, pinned in [mbc3-software.json](../../tests/fixtures/mbc3-software.json):
  - **The ROM** is the upstream release asset. Its git blob equals the `adjustris.gb` committed at the `v1.1` tag (`b1ac0b2`), and its LICENSE (CC0) and README match their blobs there. The Homebrew Hub copy is a different build and isn't used.
  - **Three smoke tests** in `tests/mbc3_software.rs`, run by `tests/scripts/run-mbc3-software.ps1` after it checks the hashes. Expectations come from the source (`InitSRAM`, `SaveRef`, `Null_Piece_Set`, `mem_Set`/`mem_Copy`), not from this emulator:
    1. a fresh boot leaves exactly `InitSRAM`'s layout in A000-A0C0, after exactly 193 writes;
    2. a valid save is unchanged after 600 frames, with zero writes;
    3. a save whose last ID byte differs is reinitialised with 193 writes, and the bytes past A0C0 are kept.
  - **All three passed on the first run.** In a scratch worktree, never mapping MBC3 RAM failed tests 1 and 3, and RAM reads returning `FF` (writes still landing) failed test 2.
  - **Limit:** the ROM is 32 KiB, so this exercises MBC3 saves, not ROM banking. ROM banking rests on the local model and the user's Pokémon check.
- **Regression:** 754 passed with `--include-ignored`, zero failed (690 passed and 64 ignored without fixtures). fmt and strict Clippy pass; run-mbc3-software.ps1 passes. No production code changed after the fixture-count comparison above.
- **G1 is complete.**

## G2 test contract (proposed 2026-12-01, [#96](https://github.com/Lorithan/gameboy-emu/issues/96))

**Names.** G2 adds no method. Everything goes through the existing `Cartridge` API and the Bus. The tests name four new variants and one new kind, all public with the existing derives:
- `RomSize::Mib4` and `RomSize::Mib8` (codes `07` and `08`; 256 and 512 banks);
- `RamSize::Kib64` and `RamSize::Kib128` (codes `05` and `04`). **They must be declared in size order** (`Kib32`, `Kib64`, `Kib128`), because the derived `Ord` is used as "smaller" (`rom <= RomSize::Kib512` in the MBC1 arm) and a test checks it;
- `CartridgeKind::Mbc5 { ram: RamSize, battery: bool }`.

The mapper's private shape is the user's choice. A hint, not a requirement: G1's `ram_offset` already masks by `ram_len`, and MBC5 needs nothing beyond an offset or nothing either, so the external-RAM target enum can still wait for G4.

**Behaviour pinned** (MBC5 rules 1-4, decision 4, "Accepted cartridges"):
- **Types `19`, `1A` and `1B` are accepted** with ROM codes `00`-`08`.
  - `19` needs RAM code `00`.
  - `1A` and `1B` need `02`, `03`, `04` or `05`.
  - Any other RAM code for these types is `InvalidHeaderCombination`.
  - There is no MBC1-style rule against a large ROM with a large RAM.
- **The large sizes belong to MBC5 only.** ROM codes `07`/`08` and RAM codes `04`/`05` now decode, so on ROM-only, MBC1 or MBC3 they are `InvalidHeaderCombination` rather than an unknown size code. On MBC3 that is MBC30, which stays out (decision 5). Codes `09` and up (ROM) and `01`, `06` and up (RAM) stay unknown sizes. Rumble types `1C`-`1E` stay `UnsupportedCartridgeType`, whatever their sizes (decision 7).
- **Battery:** only type `1B`. **RAM:** the header size, zero-filled. `load_ram` takes exactly that size.
- **RAMG** (0000-1FFF): **only exactly `0A` enables**; `1A`, `8A` and every other value disable (decision 4).
- **ROMB0** (2000-2FFF): all eight bits are the bank's bits 0-7. **ROMB1** (3000-3FFF): bit 0 is bank bit 8; bits 1-7 are ignored.
- **4000-7FFF** shows bank `ROMB1:ROMB0`, masked to the ROM's bank count. **There is no 0-to-1 rule**: bank 0 is selectable, and a value that masks to 0 stays 0. **0000-3FFF** is always bank 0.
- **RAMB** (4000-5FFF): the low four bits, masked to the RAM's bank count (1, 4, 8 or 16).
- **6000-7FFF** does nothing.
- **Initial state:** ROMB0 `01`, ROMB1 `00` (bank 1 at 4000-7FFF), RAM disabled, RAMB `00`.

**Tests,** written ahead of implementation:
- `src/memory/cartridge/tests/mbc5.rs` (13), against an independent model of the rules above. Its ROM image writes each bank's 9-bit number into the bank's first two bytes, as the Mooneye ROMs do, and its pattern differs between banks 256 apart. The shared G1 pattern repeats every 256 banks and would hide a lost bit 8.
  - a guard that the image names every bank, including `100` and `1FF`;
  - the initial state on all 81 accepted combinations (nine ROM sizes; `19`, and `1A`/`1B` with four RAM sizes);
  - every ROMB0 byte with ROMB1 `00`, `01`, `FE` and `FF`, on every ROM size, under RAMB and 6000-7FFF writes, with both registers written at the ends and middle of their ranges;
  - 20 literal bank numbers: bank 0 selectable, `100`, `1FF`, `101` from ROMB1 `FF`, 3000 not being ROMB0 and 2FFF not being ROMB1, bit 8 masked off on 4 MiB, `80` → 0 on 2 MiB, `20` reachable unlike MBC1, and others;
  - every RAMG byte at three addresses (only `0A` enables);
  - every RAMB byte at both ends of its range, on each of the four RAM sizes;
  - every value written to 6000, 6ABC and 7FFF;
  - disabled RAM kept, across 16 banks;
  - 4,000 random accesses on each of the 81 combinations, checking reads, the write count, the final RAM and an unchanged ROM;
  - the battery and RAM size on every combination;
  - the bank order of `ram()` for 128 KiB, and a load seen through 32 RAMB values;
  - exact-size `load_ram`, with wrong sizes up to 256 KiB changing nothing;
  - `ram_writes` with disabled RAM, `8A`, register writes, a masked RAMB and no RAM.
- `src/memory/cartridge/tests.rs`:
  - the C1 size-code tests take ROM `00`-`08` and RAM `00` and `02`-`05`, and check the declared order;
  - the combination test covers types `19`-`1B` and all nine ROM and five RAM codes: **148 accepted** (67 + 81);
  - the exact-size test covers 4 and 8 MiB;
  - the G1 test that pinned ROM `07` and RAM `05` as unknown sizes is **replaced** by one that pins them, and `08` and `04`, as `InvalidHeaderCombination` on ROM-only, MBC1 and MBC3, with the rumble and clock types still unsupported.
- `src/memory/tests/cartridge_bus.rs` (+1): MBC5 through the Bus against an identically driven cartridge (8 MiB, 128 KiB); OAM DMA from ROM bank `1FF`, from bank 0 at 4000-7FFF, from RAM bank 15, and from disabled RAM (`FF`); DMA reads not counted.
- `frontends/sdl/src/saves/tests.rs` (+1): MBC5 saves through the **unchanged** C3 path: no save file for `19`/`1A` (file untouched); a 128 KiB type `1B` save loaded, a change in bank 15 flushed; a 64 KiB save refused and kept.
- `tests/core_api.rs` (+1): `CartridgeKind::Mbc5` and the four new size variants are public.
- **Mooneye** (ignored until run by their scripts):
  - the eight MBC5 ROMs in `tests/cpu_rom_runner.rs`, pinned in the new [mooneye-mbc5.json](../../tests/fixtures/mooneye-mbc5.json) and run by `tests/scripts/run-mooneye-mbc5.ps1`;
  - `sources-GS`, added to [mooneye-oam-dma.json](../../tests/fixtures/mooneye-oam-dma.json) and run by the existing `run-mooneye-oam-dma.ps1`.

  All nine binaries were re-hashed on 2026-12-01 and match the table above. **Limit:** the Mooneye MBC5 harness (`common/harness/mbc5_rom.s`) steps through banks `000`-`0FF` only, so no external ROM ever selects a bank with bit 8 set. Every ROM takes 232,356 M-cycles whatever its size, which agrees. Bit 8 rests on the local model, the Bus test and software.

**Validation:**
- Against a throwaway reference in a scratch worktree, the whole workspace passes: **706 passed, 0 failed, 73 ignored** (690 + 16 new; 64 + 9 new ignored ROM fixtures). The nine new ROM tests pass against it: each MBC5 ROM in 232,356 M-cycles and `sources-GS` in 636,277, all under the default 1,000,000 cap.
- Strict Clippy passes on all targets with the tests in place.
- **All 29 deliberate breaks fail at least one test, and none fails only by not compiling.** The breaks covered:
  - RAMG by low nibble (the MBC1/MBC3 rule), by any non-zero value, or over 0000-0FFF only;
  - ROMB0 over all of 2000-3FFF, as 7 bits, or with a 2000 write also setting bit 8;
  - ROMB1 ignored;
  - a 0-to-1 rule before or after masking;
  - 0000-3FFF following the bank;
  - ROMB0 starting at 0;
  - RAMB as 3 bits, ignored, clamped instead of masked, over 4000-4FFF only, also written by 6000-7FFF, or with a 4 KiB offset;
  - a battery on `1A`; `19` with RAM; `1A` without;
  - RAM codes `04`/`05` swapped, or `Kib128` declared before `Kib64`;
  - MBC30 sizes accepted on MBC3; ROM code `08` unknown; rumble `1C` accepted; MBC1's large-ROM rule applied to MBC5;
  - MBC5 mapped as MBC3; RAM always 32 KiB; a load size of 8 KiB.
- **What the Mooneye ROMs see.** Of the 11 breaks also run against the nine ROMs, they caught 6: ROMB0 over 2000-3FFF, both 0-to-1 rules, 7-bit ROMB0, 0000-3FFF following the bank, and MBC5 mapped as MBC3. They missed:
  - RAMG by low nibble (`sources-GS` writes `0A`);
  - ROMB1 ignored, and a 2000 write setting bit 8 (bit 8 is never set, as above);
  - RAMB ignored (`sources-GS` uses one bank).

  The local tests catch all four.
- **One break is equivalent, not counted:** keeping all eight ROMB1 bits. They become bank bits 8-15, and masking to at most 512 banks drops bits 9-15, so no test can tell the two apart. The rule "bits 1-7 are ignored" is therefore a description, not a separately testable claim.

**Also required at review:**
- Every existing fixture keeps its M-cycle count: all eleven scripts are rerun and compared with the 60 lines from G1, plus the Adjustris lines.
- Software, after implementation: one MBC5 homebrew pinned by hash with its licence and a smoke test checked against its source, as for Adjustris. First choice **5 mazes** (256 KiB ROM and four RAM banks) if its repository confirms the licence; otherwise Big2Small or Renegade Rush.
- Manual: the user's own Pokémon Yellow (`1B`, 1 MiB, 32 KiB RAM), with a save surviving a relaunch. Nothing from it is committed. I will say before any check that opens the window.

## G2 mapper result (2026-12-01)

- **Agreed** by the user implementing against the contract as written.
- **Implemented by the user:**
  - `RomSize::Mib4`/`Mib8`, `RamSize::Kib64`/`Kib128` in size order, and `CartridgeKind::Mbc5`;
  - header arms for `19`-`1B`, with ROM guards keeping 4 and 8 MiB off ROM-only, MBC1 and MBC3, and a shared `invalid_header` result;
  - `Mbc5` in `mapper.rs`: an exact-`0A` RAMG, a 9-bit ROM bank held in one `u16` (each register write keeps the other register's bits), a 4-bit RAMB masked by `ram_len`, and a hand-written `Default` starting at bank 1.
- **Review and the tests caught:**
  - a derived `Default` that would start at bank 0;
  - a private `Mbc5` inside the `pub(super)` enum;
  - each ROM bank write replacing the whole `u16`, which lost bit 8 on a ROMB0 write and bits 0-7 on a ROMB1 write;
  - RAM codes `04` and `05` swapped;
  - MBC1 still accepting ROM codes `07` and `08`.
- **Regression:**
  - `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **779, zero failed, zero ignored**.
  - fmt and workspace-wide strict Clippy pass.
  - All twelve fixture scripts pass. The 60 G1 count lines are identical, and the Adjustris write counts are unchanged (193, 0, 193).
  - New: every Mooneye MBC5 ROM passes in 232,356 M-cycles and `sources-GS` in 636,277, matching the scratch reference.
- **Clean-up by the user** (`f5105bd`; 779 passed, fmt and strict Clippy clean, all 73 fixture output lines identical):
  - the ROM size limit is checked once, before the `match`, for ROM-only, MBC1 and MBC3 only. A first version applied it to every non-MBC5 type, which turned `1C` with an 8 MiB ROM into `InvalidHeaderCombination`; the rumble test caught it;
  - `(0x1A | 0x1B, RamSize::None)` is rejected explicitly, so the MBC5 RAM arms need no guard;
  - `Mbc5` holds ROMB0 and ROMB1 as separate `u8` fields combined by `rom_bank()`, and the three mappers share `offset_from_bank`.
- **Software (2026-12-01): Renegade Rush v1.0** (MIT, MBC5+RAM+BATTERY, 64 KiB, 8 KiB RAM, DMG-only), pinned in [mbc5-software.json](../../tests/fixtures/mbc5-software.json):
  - **The ROM** is the upstream release asset. The repository doesn't commit the binary, so it is tied to the source by the release only: tag `v1.0` (`84f5bf1`) is the last commit before the upload. The Homebrew Hub copy is the same file. LICENSE and README match their blobs at the tag. 5 mazes was not used: it is a GB Studio project with no hand-written save code to check against, and its repository (MIT) and Hub record (CC BY-SA) disagree on the licence.
  - **Four smoke tests** in `tests/mbc5_software.rs`, run by `tests/scripts/run-mbc5-software.ps1` after it checks the hashes. Expectations come from the source (`loadGameSave`, `initialiseSaveRAM`, `SaveVerifyString`, `SramInitialState`, `NUM_PLAYER_CARS`, `memcpyFast`, `updateAudio`), not from this emulator:
    1. a fresh boot leaves exactly the 12-byte string and the 11-byte initial state in A000-A016, after exactly 23 writes (the initial state is one byte longer than the save's car array, so A016 is written too);
    2. a valid save is unchanged after 600 frames, with zero writes;
    3. a save whose last string byte differs is reinitialised with 23 writes, and the bytes past A016 are kept;
    4. the title loop, which switches ROMB0 to the sound and music banks every frame, keeps running for 600 frames (two distinct pictures from the flashing prompt) and writes nothing more.
  - **All four passed on the first run.** In a scratch worktree, ignoring ROMB0 writes or pinning the bank at 1 failed all four (the game reached a `STOP` in the wrong bank); never mapping RAM failed tests 1, 3 and 4. A RAMB break is unobservable with one 8 KiB bank.
  - **Limit:** 64 KiB, so only banks 1-3 and one RAM bank. Bank bit 8 and multiple RAM banks rest on the local model.
- **Regression:** 783 passed with `--include-ignored`, zero failed (706 passed and 77 ignored without fixtures). fmt and strict Clippy pass; run-mbc5-software.ps1 passes. No production code changed after the fixture-count comparison above.
- **Manual (2026-12-01):** the user played their own copy of Pokémon Yellow (MBC5+RAM+BATTERY) in the window, saved, quit and relaunched; the save loaded. This was a short check, not a play-through. Nothing from the user's copy is in the repository.
- **G2 is complete.**

## G3 test contract (proposed 2026-12-01, [#97](https://github.com/Lorithan/gameboy-emu/issues/97))

**Sources.** Pan Docs [Serial Data Transfer](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/Serial_Data_Transfer_(Link_Cable).md) and the DMG power-up table in [Power Up Sequence](https://github.com/gbdev/pandocs/blob/bff7a2514dea5aecedf15dffea280d4f0d162a3d/src/Power_Up_Sequence.md), pinned at `bff7a25`, and Mooneye `boot_sclk_align-dmgABCmgb` (source blob `96864bcd`), verified on DMG ABC and MGB.

**Names.** G3 adds no public API. The tests reach the port through `Bus::read`/`write` at FF01/FF02, `Bus::advance_mcycle` and `Bus::on_stop_entered`, and read IF at FF0F. The internals are the user's. A proposal, not a requirement (agreed in conversation): a `Serial` type in `src/memory/serial.rs`, owned by the Bus like the timer; the Bus tells it about each serial clock edge and requests `Interrupt::Serial` when it reports a completed transfer. The timer owns the counter, so it needs to expose bit 8, or report its falling edge, including across DIV writes and STOP.

**Behaviour pinned:**
- **SB (FF01)** reads and writes any byte. After boot it is `00`.
- **SC (FF02)** keeps bits 7 and 0; bits 1-6 read 1 (bit 1 is CGB-only and reads 1 on DMG). After boot it reads `7E`.
- **The serial clock** (superseded by [#132](ACCURACY.md#132-decisions-agreed-2027-01-02), 2027-01-02: the port has its own clock, switched by bit 7 and reset by SC writes) is the falling edge of bit 8 of the timer's 16-bit internal counter (DIV is its upper byte): every 512 T-cycles, 128 M-cycles, 8192 Hz. It is not counted from the SC write, so the first bit can come early (post-boot, 14 M-cycles after the first write).
- **A counter reset is an edge** when bit 8 was set: a DIV write, and entering STOP. This is the same rule the timer already applies to TIMA's selected bit.
- **A transfer runs** while SC bits 7 and 0 are both set. At each edge, SB shifts left and a 1 comes in (nothing is connected). After the eighth edge SB is `FF`, SC bit 7 clears (bit 0 stays, so SC reads `7F`), and IF bit 3 is set in that same M-cycle.
- **External clock** (bit 7 set, bit 0 clear): nothing ever arrives, so it never completes and SB never changes.
- **Project policy** (Pan Docs is silent; no pinned ROM checks it):
  - every SC write restarts the bit count, so rewriting `81` mid-transfer needs eight more edges;
  - clearing bit 7 mid-transfer stops it with no interrupt and keeps the partly shifted SB;
  - an SB write mid-transfer replaces what is left to shift.
- **Not modelled:** a link partner, the CGB fast clock, and anything SC bit 1 does on CGB.

**Tests,** written ahead of implementation:
- `src/memory/tests/serial.rs` (15): post-boot values; every SB and SC byte read back; a full transfer M-cycle by M-cycle (partial SB at every bit, no early completion, the interrupt in the completing cycle, nothing afterwards); literal partial values for `55`; completion 910 M-cycles after a post-boot write and 64 + 7 × 128 after a mid-bit start; a second transfer and IF clearing; external clock; bit 7 clear; the three policies; switching clocks mid-transfer; DIV writes with bit 8 set and clear; STOP entry; and 20 random sequences of 3,000 steps against an independent model.
- `src/memory/tests.rs`: FF01/FF02 leave the unmapped-address test, and the address map expects `00` and `7E`.
- `tests/ldh_transfers.rs`: the LDH test now expects FF01 to store its value and FF02 to read `value | 7E`.
- **Mooneye:** `boot_sclk_align-dmgABCmgb` in `tests/cpu_rom_runner.rs`, pinned in the new [mooneye-serial.json](../../tests/fixtures/mooneye-serial.json) and run by `tests/scripts/run-mooneye-serial.ps1`. It matches its archive entry.

**Validation:**
- Against a throwaway reference in a scratch worktree, the whole workspace passes: **721 passed, 0 failed, 78 ignored** (706 + 15; 77 + 1 ignored ROM fixture). Strict Clippy is clean. `boot_sclk_align` passes in 185,110 M-cycles.
- **Fixtures:** all thirteen existing scripts pass against the reference. **Every one of the 65 Mooneye count lines grows by exactly 1,523 M-cycles** with the same outcome (63 passes, and the two PPU probes that already reported failure), for the reason in decision 8's revision. Every other output line (dmg-acid2, the demo ROMs, the MBC1, MBC3 and MBC5 software) is identical. All counts stay under their caps; the closest is `lcdon_write_timing-GS`, 978,763 of 1,200,000.
- **All 22 deliberate breaks fail at least one test, and none fails only by not compiling.** They covered: the rising edge; counter bit 7 or bit 9; counting from the SC write (the rejected option); SC without its 1 bits, or with bit 1 reading 0; completion clearing bit 0; no interrupt, or one per bit; zeros or right shifts; the external clock running; bit 7 ignored; an SC write keeping the bit count; no edge from a DIV write or from STOP; SB not readable; SB writes ignored mid-transfer; post-boot SC `80` or SB `FF`; and completion after seven or nine bits.
- **Mooneye `boot_sclk_align` alone caught 8 of them:** the edge, both counter bits, counting from the write, no interrupt, one per bit, and seven or nine bits. The register, policy, shift-direction and reset-edge breaks are caught only by the local tests.

**Also required at review:** the same fixture comparison against the user's implementation, expecting the same +1,523 on every Mooneye line and nothing else.

## G3 result (2026-12-01)

- **Agreed** by the user implementing against the contract as written.
- **Implemented by the user:**
  - `Serial` in `src/memory/serial.rs`: SB, the two real SC bits (read with `| 0x7E`) and a bit count reset by every SC write. `clock_edge` shifts in a 1 and reports completion on the eighth bit.
  - `Timer::serial_clock_bit` exposes counter bit 8.
  - The Bus wraps every counter change (each timer tick, the DIV write, STOP entry) in a generic `with_serial_clock`. It takes the change as a closure over `&mut Timer` and returns its result. It compares bit 8 before and after, and requests `Interrupt::Serial` when `clock_edge` reports completion.
- **Review and the tests caught:**
  - a rising-edge check, which put every bit half a bit late (the six failures matched the `rising_edge` break exactly);
  - DIV writes and STOP not being edges.
- **Regression:**
  - `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **799, zero failed, zero ignored**.
  - fmt and workspace-wide strict Clippy pass.
  - All fourteen fixture scripts pass. `boot_sclk_align` passes in 185,110 M-cycles, as against the reference. All 65 Mooneye count lines are exactly 1,523 M-cycles above G2's, with unchanged outcomes (63 passes, two PPU probes still reporting failure), and the 18 other output lines (dmg-acid2, demos, MBC1/MBC3/MBC5 software) are identical.
- **Note:** counts recorded in older manifests and docs (for example 232,356 for the MBC5 ROMs) were measured before G3; each Mooneye count is now 1,523 higher.
- **G3 is complete.**

## G4 test contract (proposed 2026-12-01, [#98](https://github.com/Lorithan/gameboy-emu/issues/98))

**Scope.** Narrowed on 2026-12-01: G4 is the clock's behaviour. The public clock API, rule 12 (advance by n seconds), the `System` advance method and the save footer moved to G4b ([#102](https://github.com/Lorithan/gameboy-emu/issues/102)), so they can be reviewed against a working clock.

**Names.**
- `CartridgeKind::Mbc3 { ram, battery: true, timer: true }` for types `0F` and `10`.
- **`Cartridge::advance_mcycle(&mut self)`, `pub(crate)`.** It advances the cartridge by one M-cycle; it does nothing on a cartridge without a clock. `Bus::advance_mcycle` calls it exactly once per M-cycle, and the tests call it directly so a second costs 2^20 cheap calls rather than 2^20 Bus cycles.
- The clock's internals are the user's (proposed: its own type, owned by the MBC3 variant when the cartridge has a timer, with no knowledge of the bus).
- A hint, from the G1 note: `Mapper::ram_offset` returns `None` when `ram_len == 0`, which hides the clock on type `0F`. The register path has to be decided before that check.

**Behaviour pinned** (MBC3 rules 3 and 5-11, decisions 6 and 8):
- **Header:** `0F` takes RAM code `00` only; `10` takes `02` or `03`; both take ROM codes `00`-`06` and have a battery. Other RAM codes, and ROM `07`/`08`, are `InvalidHeaderCombination` (MBC30 stays out).
- **Mapping:** with a timer, select bytes `08`-`0C` map S, M, H, DL and DH at every address in A000-BFFF. `0D` and up stay unmapped. RAMG gates the registers exactly as it gates RAM: disabled, they read `FF` and ignore writes. Without a timer (`11`-`13`), `08`-`0C` stay unmapped and nothing ticks (G1 unchanged). On `10`, selects `00`-`07` are still RAM banks.
- **Reads** return the latched copy; **writes** change the live registers, keeping only the valid bits (S, M `3F`; H `1F`; DL `FF`; DH `C1`).
- **Latch:** a `01` written to 6000-7FFF copies the live registers when the previous write to 6000-7FFF was exactly `00`. Any other value disarms it, including a second `01`. Writes outside 6000-7FFF don't affect the arming. **Project policy** (no source covers it): the latch works whether or not RAMG is enabled, and only the full bytes `00` and `01` count.
- **Time:** each `advance_mcycle` adds one M-cycle to the sub-second phase while the clock is running (DH bit 6 clear). At 2^20 the phase returns to 0 and the live registers tick once by rule 10. A seconds write sets the phase to 0, so the tick comes exactly 2^20 M-cycles later. Writes to M, H, DL and DH, latching and reads don't touch the phase. Halting freezes it, and clearing halt resumes it.
- **Ticks** follow rule 10: 59 seconds and 59 minutes carry; other values add 1 in 6 bits (63 wraps to 0 without a carry); 23 hours carries; other hours add 1 in 5 bits; day 511 wraps to 0 and sets DH bit 7, which stays set until written.
- **Initial state:** all registers and the latched copy 0, running, phase 0, latch disarmed (decision 6).
- **Saves:** `has_battery` is true for both types. `ram()` and `load_ram` cover RAM only, unchanged; the clock is not in them until G4b. Clock register writes count in `ram_writes`; latches, reads and ticks don't (decision 6).
- **Frontend, until G5:** a clock cartridge's `.sav` is its RAM alone. A save from another emulator with the 48-byte footer is refused (`WrongSize`) and kept, never overwritten.
- **Limit:** during STOP, `System` doesn't advance the Bus, so the clock stops too. On hardware the clock crystal keeps running. G5's wall-clock sync covers lost time outside tests.

**Tests,** written ahead of implementation:
- `src/memory/cartridge/tests/rtc.rs` (16): header kinds and batteries; a fresh clock and the RAMG gate; every address in A000-BFFF; `10`'s RAM banks beside the clock; latched reads and live writes (Mealybug's case); every value written to every register; 11 latch sequences and disarming; exactly 2^20 M-cycles per second; seconds writes against the other registers and latching; halting; 22 literal ticks (all of rtc3test's and Mealybug's rollover and out-of-range cases); a fresh clock running for 61 seconds; timerless types; `ram_writes`; the unchanged RAM save API; and 9 random runs against an independent model, including runs to just before, at and just after each tick.
- `src/memory/cartridge/tests.rs`: `0F` and `10` join the accepted types (169 accepted combinations); ROM `07`/`08` on them are combinations; the G2 test no longer expects the clock types to be unknown.
- `src/memory/tests/cartridge_bus.rs` (+1): 2^20 `Bus::advance_mcycle` calls make one second, and OAM DMA from a clock register reads its latched value without counting.
- `frontends/sdl/src/saves/tests.rs` (+1): footer saves refused and kept for `0F` and `10`; a RAM-only save still loads and flushes.
- `tests/mbc3_rtc.rs` (2, ignored): Mealybug `mbc3_rtc` through the shared runner, and rtc3test's three suites driven by joypad presses with the 9C00 map shadowed from the CPU's own writes. All 23 results must be green, with no red tile and no N/A. Pinned in the new [mbc3-rtc.json](../../tests/fixtures/mbc3-rtc.json) with both licence files, run by `tests/scripts/run-mbc3-rtc.ps1`.

**Validation:**
- Against a throwaway reference in a scratch worktree, the whole workspace passes: **739 passed, 0 failed, 80 ignored** (721 + 18; 78 + 2 ignored ROM fixtures). Strict Clippy is clean.
- **Mealybug** passes in 20,345,895 M-cycles. **rtc3test** shows all 23 results green, with exact timings (`1000.0ms`, `50.0ms`, `600.0ms`, and so on, because the clock and the CPU timer share emulated time), in 46,207,392 M-cycles.
- **Fixtures:** all fifteen scripts pass against the reference; every Mooneye count and every other output line is identical to G3.
- **All 32 deliberate breaks fail at least one test, and none fails only by not compiling.** They covered:
  - the phase: a seconds write keeping it, every write resetting it, halt resetting it, halt ignored;
  - the second: 2^20 + 1, 2^20 - 1, or 2^22 (T-cycles) M-cycles;
  - live reads, writes also reaching the latched copy;
  - the latch on any `01`, on any non-zero value, staying armed, or on bit 0 only;
  - no masks, a DH mask of `C7`;
  - 63 seconds or minutes carrying, 60 seconds wrapping, 24 hours wrapping, a carry that isn't sticky, day 511 without a carry, day bit 8 ignored;
  - clock writes not counted, the registers without RAMG, a clock on every MBC3, select `0D` as DH;
  - the Bus never ticking, or ticking twice;
  - `0F` rejected, `10` without a battery, MBC30 sizes on the clock types, `0F` with RAM.
- **What the two ROMs see.** Of the 22 breaks also run against them, they caught 18 (Mealybug 14, rtc3test 15). They missed four, which only the local tests catch: a second one M-cycle long or short (inside both tolerances), a carry that's cleared by ordinary ticks (rtc3test's stickiness test sets it again at day 511), and the registers answering without RAMG.

**Also required at review:** the same fixture comparison against the user's implementation, with no changes from G3.

## G4 result (2026-12-02)

- **Agreed** by the user implementing against the contract as written.
- **Implemented by the user:**
  - Header arms for `0F` (no RAM) and `10` (8 or 32 KiB), both with a battery and a timer; the 2 MiB limit now covers `0F`-`13`.
  - `Mbc3` gains `rtc: Option<Rtc>`, set once by `Mbc3::new(timer)`. Select bytes `08`-`0C` decode on every MBC3 to a clock register; without a clock they behave as unmapped.
  - A000-BFFF moved into the mappers: `Mapper::read_ram(addr, &ram)` and `write_ram(addr, value, &mut ram) -> bool`, where the `bool` drives `ram_writes`. Each mapper's private `ram_offset` returns `None` with no RAM, so the clock still answers on `0F`. A private `MapperImpl` trait documents the per-mapper interface.
  - `Rtc` holds the live registers, the latched copy and the sub-second count. The latch arming flag sits on `Mbc3`, and its next state is `value == 0`. `Cartridge::advance_mcycle` ticks the mapper, and `Bus::advance_mcycle` calls it once per M-cycle.
- **Review and the tests caught:**
  - the refactor dropping the no-RAM guard, so MBC1, MBC3 and MBC5 panicked on A000-BFFF access without RAM (11 earlier tests);
  - clock registers answering without RAMG, unmasked writes, and a seconds write keeping the phase;
  - a sub-second count that never wrapped, so only one second ever ticked;
  - out-of-range values rolling over (`>= 60`), and the hours left at 24 after a day;
  - a reversed latch (`00` snapshotting and `01` restoring the live registers), reads returning live values while disarmed, `02` not disarming, and a second `00` disarming.
- **Regression:**
  - `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **819, zero failed, zero ignored**; without fixtures, 739 pass and 80 are ignored, matching the reference.
  - fmt and workspace-wide strict Clippy pass.
  - All fifteen fixture scripts pass. **Mealybug `mbc3_rtc`** passes in 20,345,895 M-cycles and **rtc3test** shows all 23 results green in 46,207,392 M-cycles, both identical to the reference, including every rtc3test suite's M-cycle count. Every earlier fixture output (Mooneye outcomes and counts, dmg-acid2, demos, MBC1/MBC3/MBC5 software) is identical to G3.
- **G4 is complete.** Next: G4b ([#102](https://github.com/Lorithan/gameboy-emu/issues/102)).

## G4b test contract (proposed 2026-12-02, [#102](https://github.com/Lorithan/gameboy-emu/issues/102))

**Agreed with the user on 2026-12-02**, before the tests were written:
- **Advancing takes bounded time for any `u64`**, rather than ticking once per second. G5 passes the wall-clock seconds since the last save, and a host clock set years ahead must not freeze the frontend.
- **The switch to stop counting emulated M-cycles is deferred** to whenever fast-forward is built, since its policy depends on that design.
- **The public state uses named-field structs.**

**Names** (exported from `gameboy_emu::memory`):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockRegisters { pub seconds: u8, pub minutes: u8, pub hours: u8, pub days_low: u8, pub days_high: u8 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockState { pub live: ClockRegisters, pub latched: ClockRegisters }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoClockError;                       // also Display and std::error::Error
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockFooter { pub state: ClockState, pub timestamp: u64 }

Cartridge::clock(&self) -> Option<ClockState>
Cartridge::load_clock(&mut self, state: ClockState) -> Result<(), NoClockError>
Cartridge::advance_clock(&mut self, seconds: u64)
System::advance_clock(&mut self, seconds: u64)
ClockFooter::LEN == 48, ClockFooter::LEGACY_LEN == 44
ClockFooter::to_bytes(&self) -> [u8; 48]
ClockFooter::from_bytes(bytes: &[u8]) -> Option<ClockFooter>
```

Where these live inside the crate, and how `Rtc` provides them, is the user's choice.

**Behaviour pinned:**
- **`clock`** is `None` for every cartridge without a timer, and for `0F`/`10` returns the live registers and the latched copy. A fresh clock is all zeros. Calling it has no side effects: no latch, no write count, and A000 reads are unchanged.
- **`load_clock`** replaces both copies, keeping only the valid bits of each register (S, M `3F`; H `1F`; DL `FF`; DH `C1`), because a footer can hold any value. It leaves the sub-second phase, the latch arming and `ram_writes` alone, and a loaded halt bit halts the clock. Without a clock it returns `Err(NoClockError)` and changes nothing.
- **`advance_clock(n)`** is rule 12: exactly `n` ticks of rule 10 on the live registers, or nothing while halted. It leaves the latched copy, the phase and `ram_writes` alone, and does nothing without a clock. Splitting `n` into pieces gives the same result as advancing all at once.
- **Bounded time.** An implementation may tick one second at a time only while S, M or H is out of range; that needs at most 29,044 ticks (from 60:60:24). Out-of-range values count back to 0 without carrying. If `n` runs out first, the registers stay where the ticks left them. Once in range, the result follows from whole-second arithmetic: days carry into the 9-bit counter, and the carry is set once 512 days pass and stays set. **`n` can be `u64::MAX`, so the sum overflows a `u64`.** Use `u128`, or reduce `n` first.
- **`System::advance_clock`** passes the seconds to the cartridge. It runs no CPU cycles, adds no emulated time and completes no frames. A clock loaded on the cartridge before `System::new` is kept, which is how G5 will restore a save.
- **The footer** uses the layout BGB and VBA-M write and mGBA reads: five live registers (S, M, H, DL, DH), then five latched ones, each a little-endian `u32`, then the save's UNIX time as a little-endian `u64`. Sources: mGBA `134f589` `struct GBMBCRTCSaveBuffer` (it reads files 4 bytes short); VBA-M `f513a53` `struct mapperMBC3`, saved with a `-4` tolerance.
  - `to_bytes` writes each register as the low byte of its `u32`, with zero upper bytes.
  - `from_bytes` accepts exactly 48 bytes, or 44 bytes with an unsigned 32-bit timestamp. Any other length is `None`.
  - Decoding takes the low byte of each field and does not mask it (`load_clock` masks). VBA-M keeps the full 9-bit day count in its days field, so upper bytes can be set.
- **Unchanged:** `ram()`, `load_ram`, ticking and every fixture output. The frontend still saves RAM only until G5.

**Tests,** written ahead of implementation:
- `src/memory/cartridge/tests/clock_api.rs` (13):
  - which cartridges report a clock;
  - `clock` without side effects;
  - `load_clock`: both copies, masking, what it leaves alone, and the refusal without a clock;
  - `NoClockError` as an error type;
  - 24 literal advances. These include the 511-to-0 boundary, the sticky carry, out-of-range starts that run out partway, halting, and four advances of 2^63 seconds or more, worked out with Perl's `bigint`.
  - 400 random states, often out of range, checked against an independent tick-by-tick model;
  - advancing in pieces against all at once;
  - what advancing leaves alone, and advancing without a clock;
  - 40 large advances under a 20-second limit. The literal cases also run under a time limit, so a tick-by-tick implementation fails rather than hanging the test run.
- `src/memory/cartridge/tests/footer.rs` (7): both lengths; a hand-written 48-byte encoding; decoding 48 and 44 bytes (unsigned); 13 refused lengths; low bytes taken without masking; 500 random round trips, which also check the zero upper bytes.
- `src/system/tests/clock.rs` (3): a clock loaded before `System::new`; `advance_clock` touching nothing else; and doing nothing without a clock.

**Validation:**
- A throwaway reference in a scratch worktree passes the whole workspace: **762 passed, 0 failed, 80 ignored** (739 + 23). Strict Clippy is clean. The new tests run in 0.7 s in a debug build.
- **All 34 deliberate breaks fail at least one test, and none fails only by not compiling.** They covered:
  - **encoding:** non-zero upper bytes, big-endian fields, a big-endian or 32-bit timestamp;
  - **decoding:** any length from 44 to 48, no 44-byte support, masking while decoding, reading the high byte, live and latched swapped, a sign-extended 44-byte timestamp;
  - **`load_clock`:** unmasked, latched copy kept, the live copy loaded as latched, the phase reset, the latch disarmed, a write counted, `Ok` without a clock;
  - **`clock`:** `Some` without a clock, the copies swapped;
  - **`advance_clock`:** halting ignored, no counting back into range, arithmetic on out-of-range values once `n` runs out, 24 hours treated as in range, a `u64` sum, the carry cleared, the carry never set, the carry at 256 days, days modulo 256, a tick-by-tick loop (caught by the time limit at 20 s), the latched copy moved, the phase reset, a write counted;
  - **`System::advance_clock`:** doing nothing, or also running CPU cycles.
- **Not run against the reference:** the fixture scripts, since the reference doesn't touch ticking or RAM. They are required at review of the user's implementation, with every output identical to G4.

## G4b result (2026-12-03)

- **Agreed** by the user implementing against the contract as written.
- **Implemented by the user:**
  - A new `cartridge/clock.rs` holds the public data types `ClockRegisters`, `ClockState` and `ClockFooter`, with private byte helpers. `NoClockError` sits in `error.rs`. All four are exported from `gameboy_emu::memory`.
  - `Rtc` now holds `live` and `latched` as `ClockRegisters` alongside the private sub-second count, so the public state can't reach the phase.
  - The carry chain moved out of `Rtc::tick` into `tick_seconds`. `Rtc::advance_seconds` ticks out-of-range values back into range one second at a time, stops if the seconds run out, and otherwise adds the rest in `u128` and splits it back into days (modulo 512, with a sticky carry), hours, minutes and seconds.
  - `Cartridge::clock`, `load_clock` and `advance_clock` reach the clock through `Mapper` match arms. `System::advance_clock` passes through `Bus` without running cycles.
- **Agreed during review:** the user asked for the advancing arithmetic itself (the normalising loop was theirs); the assistant supplied `advance_seconds` as written above.
- **Review and the tests caught:**
  - registers packed as consecutive bytes instead of 4-byte fields, both when encoding and when decoding;
  - a 44-byte footer reading its timestamp out of bounds;
  - `load_clock` filling the latched copy from the live one, and not masking the day-high register;
  - a normalising loop that never counted down the remaining seconds;
  - a one-tick-per-second advance, caught by the time limit;
  - `clock` and `advance_clock` left `pub(crate)`, so the library build flagged them as dead code under strict Clippy.
- **Regression:**
  - `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **842, zero failed, zero ignored**; without fixtures, 762 pass and 80 are ignored, matching the reference.
  - fmt and workspace-wide strict Clippy pass.
  - All fifteen fixture scripts pass with every outcome and M-cycle count identical to G4, including Mealybug `mbc3_rtc` at 20,345,895 M-cycles and rtc3test at 46,207,392.
  - Before G4b, the user's refactor of `Rtc` onto `ClockRegisters` was checked separately: 819 passed and every fixture output was identical to G4.
- **G4b is complete.** Next: G5 ([#99](https://github.com/Lorithan/gameboy-emu/issues/99)), frontend saves and clock sync.

## G5 test contract (proposed 2026-12-03, [#99](https://github.com/Lorithan/gameboy-emu/issues/99))

**Agreed with the user on 2026-12-03**, before the tests were written:
- **The sync runs while paused.** `Session::update` syncs every time, paused or not, and `Session::flush` syncs just before saving, so quitting while paused saves the right time.
- **The anchor at open is the earlier of the footer's time and the opening time.** This refines decision 2: a footer from the future (another machine, a clock moved back, junk such as `u64::MAX`) would otherwise block every catch-up for the rest of the session. A timestamp too large for a `SystemTime` counts as the future, so it cannot panic.
- **`SaveFile` takes the wall time as an argument**, as `Autosave` already takes an `Instant`, so timestamps are tested exactly.

**Names** (frontend crate, `frontends/sdl`):

```rust
// clock_sync.rs (new; the module line and its test wiring are in place)
pub struct ClockSync { /* the user's choice */ }
ClockSync::new(anchor: SystemTime, ticks: u64) -> ClockSync
ClockSync::open(footer_timestamp: Option<u64>, now: SystemTime, ticks: u64) -> ClockSync
ClockSync::catch_up(&mut self, now: SystemTime, ticks: u64) -> u64   // whole seconds to advance

// saves.rs (changed)
SaveFile::footer_timestamp(&self) -> Option<u64>
SaveFile::flush(&mut self, cartridge: &Cartridge, wall: SystemTime) -> io::Result<()>
SaveFile::tick(&mut self, cartridge: &Cartridge, now: Instant, wall: SystemTime) -> io::Result<bool>
```

`ticks` are `System::elapsed_ticks()`, 2^22 per second. `Session`'s public methods keep their signatures; how it holds the sync is the user's choice.

**Behaviour pinned:**
- **`catch_up`:** drift is the wall time since the anchor minus the emulated time since it (ticks ÷ 2^22 s). When the drift is one second or more, it returns the whole seconds and moves the anchor's wall time on by them, so the fraction carries; otherwise it returns 0 and changes nothing. Equivalently, the total returned so far is the largest whole number of seconds by which wall time has ever led emulated time.
  - Exact, not floating point: an anchor in 2025 with 100 ns steps is beyond an `f64` of seconds, and one tick is 238.4185791015625 ns. Wall times in the tests are multiples of 100 ns, the finest step a Windows `SystemTime` holds.
  - **No overflow** for 2^36 s of wall time (more than a `u64` of nanoseconds), 2^58 ticks, or a tick count near `u64::MAX`.
  - A host clock before the anchor, or emulation slightly ahead (the pacer runs a whole frame as soon as it is due), gives 0 and keeps the anchor.
- **`open`** anchors at the earlier of the footer's time and `now`, and at `now` without a footer. The tick count it is given is not emulated time.
- **Reading a clock cartridge's save** (`0F`, `10`):
  - **RAM + 48:** the RAM is loaded, and the footer through `load_clock`, so its values are masked. `footer_timestamp` is its time.
  - **RAM + 44:** the same, with an unsigned 32-bit timestamp.
  - **RAM alone** (an empty file for `0F`) or no file: the RAM as before, a fresh clock, and no footer time.
  - **Any other length:** `WrongSize` with `expected` = RAM + 48 and `actual` = the file's length. Neither the RAM nor the clock is loaded, and the file is kept.
- **Writing:** the RAM, then the footer of the cartridge's clock and `wall`'s whole UNIX seconds, truncated, and 0 before 1970. Always 48 bytes, through the same temporary file and rename.
  - **`flush` always writes for a clock cartridge**, even with no writes (decision 6).
  - **An autosave** (`tick`) writes the footer too, but only when RAM or clock registers were written. Advancing or running the clock never triggers one.
- **Cartridges without a clock** are unchanged: RAM alone, a footer refused as `WrongSize`, no footer time, and `flush` only after a write.
- **The session** anchors with `ClockSync::open` when it opens a clock cartridge, syncs at every `update` (paused or not) and in `flush` before saving, and passes each catch-up to `System::advance_clock`.
- **Unchanged:** the core, every fixture, and the autosave timing.

**Precision limit (recorded, not a bug):** a relaunch can gain or lose up to about a second. The footer holds whole seconds, and the clock's sub-second phase is not saved. Other emulators have the same limit.

**Tests** (28 new, one retired; written ahead of implementation, so the frontend's tests won't compile until the names exist):
- `frontends/sdl/src/clock_sync/tests.rs` (12): keeping pace, the one-second boundary, emulated time to the tick, fractions carried, a year at once, a pause, a stall, emulation slightly ahead, a clock moved backwards, opening (day-old, same-second and future footers, `1 << 40` and `u64::MAX`, the opening tick count), overflow, and 200 random histories against the largest-lead model.
- `frontends/sdl/src/saves/tests/clock.rs` (11): the layout, always flushing, timestamps (truncation, 2^32, before 1970), autosaves, 48- and 44-byte footers, RAM alone, masking through `load_clock`, 9 to 13 refused lengths per cartridge, a round trip through reopening, and cartridges without a clock.
- `frontends/sdl/src/session/tests/clock.rs` (5), with the real host clock and ranges rather than exact values: the first update catches up a day-old save, a paused session catches up, `flush` catches up before writing and stamps the current time, future footers give no catch-up and no panic, and no footer (or a refused save) starts from the opening.
- `saves/tests.rs`: every `flush` and `tick` call gains a wall time, and the G4 test that refused footers until G5 is retired.

**Validation:**
- A throwaway reference in a scratch worktree passes the whole workspace: **789 passed, 0 failed, 80 ignored** (762 + 28 − 1). Strict Clippy is clean, the frontend's 100 tests take 0.3 s, and three repeated runs gave the same result.
- **34 of 35 deliberate breaks fail at least one test, and none fails only by not compiling.** They covered:
  - **`catch_up`:** absolute times as `f64`, rounding, dropping the fraction, ignoring ticks, counting M-cycles, `u64` nanoseconds, `u64` tick products, absolute tick counts, re-anchoring on a clock moved back, "more than" a second;
  - **`open`:** no minimum with now, the footer ignored, panicking on a huge timestamp, the opening tick count dropped (first missed; the test now opens three seconds in);
  - **saves:** flushing only after writes, flushing everyone, a rounded timestamp, a panic before 1970, any length, no 44-byte footer, no RAM-only save, `expected` = RAM, RAM loaded before the length check, no footer time, RAM-only autosaves, the clock not loaded, the footer first, a footer for every cartridge, 44-byte writes, a footer accepted without a clock;
  - **session:** no sync in `update`, none while paused, none in `flush`, the footer ignored, `flush` stamped at 1970.
- **Missed, and checked at review instead:** a clock cartridge whose save was refused getting no sync at all. Its clock still runs with emulation, and seeing the missing catch-up would need a test that waits in real time.
- **Manual check (the user):** the user's Pokémon Gold or Silver, or totp-gb or Breksta's Cat. The clock should move on across a pause, and across quitting and relaunching after a wait. I'll announce before anything opens the window.

## G5 result (2026-12-05)

- **Agreed** by the user implementing against the contract as written.
- **Implemented by the user:**
  - **`clock_sync.rs`:** `ClockSync` holds the anchor's wall time and tick count. `catch_up` compares wall nanoseconds × 2^22 with ticks × 10^9 in `u128`. A host clock before the anchor gives 0. `open` turns the footer time into a `SystemTime` with `checked_add`, so an overflow counts as the future, and keeps it only if it is earlier than `now`.
  - **`saves.rs`:** `open` matches on whether there is a clock and on the file's length minus the RAM's. RAM alone loads for every cartridge, and RAM + 48 or + 44 loads the RAM and the footer for a clock cartridge. Any other length is `WrongSize`, with RAM + 48 expected for a clock cartridge. One helper writes the RAM and, for a clock cartridge, the footer, for both `flush` and `tick`. `flush` writes whenever the cartridge has a clock.
  - **`session.rs`:** `Session` holds an `Option<ClockSync>`, present exactly when the cartridge has a clock, whether or not its save opened. `sync_clock` runs at the top of `update`, paused or not, and in `flush` before saving. It passes `SystemTime::now()` and `elapsed_ticks()` to `catch_up`, and the seconds to `System::advance_clock`.
  - **Core:** a new accessor, `Cartridge::ram_len`. No behaviour changed.
- **Agreed during review:**
  - The session reads `SystemTime::now()` at each use rather than storing one wall time at open. A stored time would stamp every footer with the opening time and never let `catch_up` see time pass.
  - The assistant helped with the `u128` and `Duration` types in `catch_up`.
- **Review and the tests caught:**
  - `flush` writing only after RAM writes, so a clock cartridge was never saved on quit;
  - a RAM-only save of a clock cartridge refused as `WrongSize`;
  - a wall time stored once at open;
  - a sync tied to the save file, so a clock cartridge whose save was refused had none (the break the tests missed), and every battery cartridge got one;
  - `ClockSync::new` removed on the assistant's mistaken advice. It is part of the contract, and the tests use it.
- **Tidied after the manual check:** `load_clock`'s `Result` is now `expect`ed rather than discarded, since that branch only runs with a clock. The session builds the sync with one `open`, taking the footer time from the save if there is one. `open` ends with `ClockSync::new`. No behaviour changed: 789 passed, 80 ignored, and fmt and strict Clippy are clean.
- **Regression:**
  - `cargo test --workspace -- --include-ignored` passes **869, zero failed, zero ignored**. Without fixtures, 789 pass and 80 are ignored, matching the reference.
  - fmt and workspace-wide strict Clippy pass.
  - All fifteen fixture scripts pass. Every outcome and M-cycle count matches G4b; parallel output cut off three lines in one of the two logs.
- **Manual check (the user, 2026-12-05):** Pokémon Gold's clock kept time across a pause and across quitting and relaunching.
- **G5 is complete.** Next: G6 MBC2 ([#100](https://github.com/Lorithan/gameboy-emu/issues/100)).

## G6 test contract (proposed 2026-12-05, [#100](https://github.com/Lorithan/gameboy-emu/issues/100))

**Agreed with the user on 2026-12-05**, before the tests were written:
- **`load_ram` keeps only the low nibbles on an MBC2 cartridge.** A save from another emulator may set the upper four bits of each byte, and `ram()` must always hold `00`-`0F`, as rule 3 says. The bytes are masked as they are loaded; a save of our own loads unchanged.

**Names:** `CartridgeKind::Mbc2 { battery: bool }`, as proposed in the architecture. How the mapper holds its registers is the user's choice.

**Behaviour pinned** (rules 1-3, checked against the Mooneye sources at the pinned revision):
- **Header:** types `05` and `06` with ROM codes `00`-`03` and RAM code `00`. Any other ROM or RAM code is `InvalidHeaderCombination`. Only `06` has a battery.
- **Registers,** anywhere in 0000-3FFF, chosen by address bit 8:
  - **A8 = 0, RAMG:** any value whose low nibble is `A` enables RAM, and anything else disables it. Unlike MBC5 (decision 4), the upper nibble is ignored: Mooneye `bits_ramg` tries every value.
  - **A8 = 1, ROMB:** four bits; the upper bits are ignored. 0 becomes 1 *before* the bank is masked to the ROM size, so on a 128 KiB ROM, 8 selects bank 0 (Mooneye `rom_1Mb` expects `1 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7`).
  - **4000-7FFF:** writes change nothing (Mooneye `bits_unused`).
  - Both start disabled and at bank 1.
- **ROM:** 0000-3FFF is always bank 0.
- **RAM:** 512 cells, addressed by A0-A8, so A000-BFFF repeats every 0x200 bytes. A write stores the low nibble; an enabled read returns `0xF0 | cell`; a disabled read returns `0xFF` and a disabled write is lost.
- **Save API:** `has_battery` for `06` only; `ram()` and `ram_len()` are 512 for both types, zeroed at start; `load_ram` takes exactly 512 bytes and masks them (agreed above), is not a write, and leaves the registers alone; `ram_writes` counts every write that reaches a cell, through an echo too. `clock()` is `None`.
- **Frontend:** unchanged. A `06` save is 512 bytes, with no footer, through the C3 path; a `05` has no save file.
- **Unchanged:** every other mapper and every fixture output.

**Tests** (22 new; the header table tests change):
- `src/memory/cartridge/tests/mbc2.rs` (14), against an independent model and literal bank numbers: the header's literal cases; the start state; every address in 0000-3FFF choosing RAMG or ROMB by A8; RAMG for every value at four addresses; 22 literal bank numbers including the masked-to-0 cases; every ROMB value against the model; 4000-7FFF writes; four-bit cells; the 0x200 echo; disabled RAM; 4,000 random steps on each of the eight combinations; battery, sizes and no clock; `load_ram` masking and nine refused lengths; `ram_writes`.
- `src/memory/cartridge/tests.rs`: `05` and `06` join the accepted types, the independent table gains the MBC2 rows, and the accepted count grows by 8.
- `frontends/sdl/src/saves/tests.rs` (1): a foreign 512-byte save loads as nibbles, is played and flushed as 512 bytes; `05` has no save file; an 8 KiB save is refused and kept.
- **Seven pinned Mooneye MBC2 ROMs** in `tests/cpu_rom_runner.rs`, with [mooneye-mbc2.json](../../tests/fixtures/mooneye-mbc2.json) and [run-mooneye-mbc2.ps1](../../tests/scripts/run-mooneye-mbc2.ps1). They come from the already-pinned archive, and all fourteen `.gb`/`.sym` hashes were re-checked on 2026-12-05. The three `bits_*` ROMs try every register address, so they get their own M-cycle caps about 20% above their measured passes:

  | ROM | Measured pass (M-cycles) | Cap |
  | --- | --- | --- |
  | `bits_ramg` | 6,238,024 | 7,500,000 |
  | `bits_romb` | 3,271,055 | 4,000,000 |
  | `bits_unused` | 3,060,389 | 3,700,000 |
  | `ram` | 497,218 | 1,000,000 (default) |
  | `rom_512kb`, `rom_1Mb`, `rom_2Mb` | 181,201 each | 1,000,000 (default) |

  In a debug build, the slowest (`bits_ramg`) takes 2.9 s of the 10 s host limit.

**Validation:**
- A throwaway reference in a scratch worktree passes the whole workspace: **891 passed, 0 failed** with `--include-ignored` (869 + 15 local + 7 Mooneye); without fixtures, **804 passed and 87 ignored**. fmt and strict Clippy are clean. All seven Mooneye ROMs pass through the new script.
- **30 of 30 deliberate breaks fail at least one local test, and none fails only by not compiling.** The Mooneye ROMs alone catch 19. They covered:
  - **header:** ROM code 04 accepted, the RAM code ignored, the battery on the wrong type, type 06 left unsupported;
  - **registers:** A8 inverted, A13 choosing as on MBC1, RAMG exactly `0A` (the MBC5 rule), RAMG never disabling, ROMB with eight or five bits, no 0-to-1 rule, the 0-to-1 rule after the ROM mask, ROMB written from 4000-7FFF, ROMB starting at 0, RAM starting enabled, bank 0 switched by ROMB;
  - **RAM:** reads without the `F0`, the nibble in the wrong half, writes keeping eight bits, 256 cells, no echo (8 KiB), disabled writes counted, disabled writes stored, disabled reads returning the cell;
  - **save API:** a load keeping the upper nibbles, a load masking every mapper's RAM, a load expecting 8 KiB, `ram_len` 0, no battery, 8 KiB of RAM at start.
  - Eleven of them only the local tests catch, among them the header and battery cases, writes keeping eight bits, disabled writes counted, and every save-API break.

**Limit (recorded in decision 1):** no MBC2 homebrew exists, so G6 has no software check.

## G6 result (2026-12-05)

- **Agreed** by the user implementing against the contract as written.
- **Implemented by the user:**
  - **Header:** `CartridgeKind::Mbc2 { battery }`, with one arm each for `05` and `06` (RAM code `00`, ROM below 512 KiB) and a fallback that makes any other combination `InvalidHeaderCombination`.
  - **Mapper:** `Mbc2` holds `ram_enabled` and a four-bit `rom_bank`. Writes to 0000-3FFF go to RAMG when address bit 8 is clear and to ROMB when it is set. The 0-to-1 rule comes before the mask to the ROM's bank count. RAM uses the low nine address bits, stores the low nibble and reads `0xF0 | cell`; disabled RAM reads `FF`, and a disabled write is lost and not counted.
  - **Cartridge:** 512 bytes of RAM at start, in `load_ram`'s expected size and in `ram_len`; `load_ram` masks loaded bytes to their low nibbles on MBC2 only, after the length check.
- **Review and the tests caught:**
  - the register chosen by bit 7 of the *value*, then by bit 7 of the address with RAMG and ROMB swapped, before address bit 8;
  - RAM reads and writes ignoring `ram_enabled`, and every write counted;
  - ROMB keeping all eight bits;
  - ROM code `04` accepted, and a bad RAM code reported as an unsupported type instead of a bad combination;
  - `load_ram` storing the upper nibbles.
- **Left as the user wrote it (style, not behaviour):** the 512-byte size is written out three times in `cartridge.rs` rather than named once.
- **Regression:**
  - `cargo test --workspace -- --include-ignored` passes **891, zero failed, zero ignored**. Without fixtures, 804 pass and 87 are ignored. Both match the reference.
  - fmt and workspace-wide strict Clippy pass.
  - All sixteen fixture scripts pass. The new run-mooneye-mbc2.ps1 passes all seven ROMs with the reference's counts, from 181,201 (`rom_*`) to 6,238,024 M-cycles (`bits_ramg`). Every other outcome and M-cycle count is identical to G5. Parallel output cut two counts off in one run; re-running those two scripts gave the G5 values.
- **No software check:** no MBC2 homebrew exists (decision 1).
- **G6 is complete, and with it every M6 implementation slice.** Next: G7 ([#101](https://github.com/Lorithan/gameboy-emu/issues/101)), software and the M6 review.

## G7 software (2026-12-05, [#101](https://github.com/Lorithan/gameboy-emu/issues/101))

The issue asks for at least one MBC3 and one MBC5 game with RAM and a battery, and one MBC3 game with the clock:
- **MBC3+RAM+BATTERY:** Adjustris v1.1, pinned in G1, three smoke tests.
- **MBC5+RAM+BATTERY:** Renegade Rush v1.0, pinned in G2, four smoke tests.
- **MBC3+TIMER+RAM+BATTERY:** **totp-gb**, pinned here.

**totp-gb** (MIT), pinned in [mbc3-clock-software.json](../../tests/fixtures/mbc3-clock-software.json) at repository commit `d088fc1`:
- **What it is:** a TOTP authenticator. Its time is a base UNIX time in SRAM plus the MBC3 clock's elapsed seconds, latched and read from S, M, H, DL and DH bit 0. So the code it shows depends on nothing but what it reads from our clock, and any authenticator can confirm it.
- **The ROMs** are the author's committed builds, and the Homebrew Hub's copy is the same blob. **totp-gb-test.gb** re-seeds SRAM at every boot with a known account and base time; it was committed with the last source change, which only adds that seed. **totp-gb.gb** is the release build. LICENSE, README and the author's table of 720 expected codes (`tests/expected_codes.lua`) match their blobs at the pinned commit. The Hub entry predates this: when the candidates were listed, the repository had no release, so the Hub copy would have been pinned.
- **Seven tests** in `tests/mbc3_clock_software.rs`, run by `tests/scripts/run-mbc3-clock-software.ps1` after it checks all five hashes:
  - **The reference:** an in-test RFC 6238 TOTP (SHA-1, HMAC, base32), checked against the RFC's vectors, FIPS 180's "abc", the source's comment (283711 at the base time) and all 720 codes in the author's table. It is the only test here that runs without fixtures.
  - **The seed:** after a fresh boot, SRAM holds exactly storage.c's layout (magic, count, the base time big-endian, "Test", the secret), after exactly 62 writes, and the clock was only read.
  - **The clock through every register:** 12 clocks loaded before boot (fresh; seconds; minutes; 5:59; one day; day 200; the last window of day 255; day 256, DH bit 0; days 300 and 511; two odd times), then a fresh clock running on to 20 s and 45 s, and a clock ticking from day 255 into day 256. The code is read from the frame (tile row 4, columns 2-8) and must equal the table's code, or the TOTP's past six hours. Every observation must agree on one glyph per character, every digit must appear at least twice, and there must be exactly eleven glyphs, so a wrong code anywhere is a conflict.
  - **Halting:** with DH bit 6 set, the code and the registers stay put for 15 seconds.
  - **`System::advance_clock`** while the game runs: an hour, to the table's last window, just past it, a year, and past day 511, where the counter wraps and sets the carry. The game ignores DH bit 7, so its time goes back 512 days, and the code follows.
  - **The release build:** a blank save gets exactly `AA 55` and a zero count and time (7 writes), then the welcome screen waits for a button with nothing more written.
- **Timing found on the way:** the game takes about 45 frames to hash a new window's code. The checks allow 120 frames, and the running checks are placed so that a clock at twice or half the speed lands in another window.
- **Breaks:** in a scratch worktree, **all 8 core clock breaks fail at least one test**: DH bit 0 or DL not read, hours read as minutes, a latch that never copies, a clock that never ticks, one at double speed, halting ignored, and a day counter that wraps at 256. Double speed and the wrap at 256 first survived. The redraw delay hid the first, and no case ticked across day 256 for the second. The running and day-256 checks above were added for them.
- **Time:** about 10 s in release; 73 s in a debug `--include-ignored` run.
- **Manual (passed 2026-12-05):** the user ran the release build in the window, set the time, added an account and compared its codes with a phone authenticator and an RFC 6238 script: they matched, and still matched after quitting, waiting and relaunching. The first attempt matched nothing because the clock was set to local time; totp-gb wants **UTC** (its README says so). A mismatch by a whole time-zone offset points there before the emulator.

**Regression (2026-12-05):**
- `cargo test --workspace --all-features --no-fail-fast -- --include-ignored` passes **898, zero failed, zero ignored**. Without fixtures, 805 pass and 93 are ignored.
- fmt and workspace-wide strict Clippy pass.
- All seventeen fixture scripts pass. The 54 Mooneye ROMs that existed at `52e6299` all still pass, each exactly 1,523 M-cycles above its count there; that is G3's serial reporting, and nothing else moved them. dmg-acid2, the demo ROMs and Tobu Tobu Girl give output identical to `52e6299`. A single-threaded run of the Mooneye runner was used for the comparison, because the scripts' parallel output can cut lines.

## Homebrew candidates

Headers were read from gbdev/database (Homebrew Hub) at `da546b35b9f732177a417701d527d3d9ce1df39d`. Licences come from each game's repository, unless noted. Each is re-verified at pin time against the repository's LICENSE blob, as in C4.

| Mapper | Game | Header (type/ROM/RAM/CGB) | Licence | Why |
| --- | --- | --- | --- | --- |
| MBC3+RAM+BATTERY | [Adjustris](https://github.com/tbsp/Adjustris) v1.1 | 13 / 32 KiB / 8 KiB / 00 | CC0-1.0 | Saves on MBC3; no ROM banking |
| MBC3+TIMER+RAM+BATTERY | [totp-gb](https://github.com/dmang-dev/totp-gb) | 10 / 32 KiB / 8 KiB / 00 | MIT | Uses the clock for real: its codes should match a phone authenticator across a relaunch. No upstream release; the Hub copy would be pinned. |
| MBC3+TIMER+RAM+BATTERY | [Breksta's Cat](https://github.com/NotImplementedLife/brekstascat) 1.3 | 10 / 128 KiB / 8 KiB / 00 | GPL-3.0 | Clock-type MBC3 with ROM banking |
| MBC5+RAM+BATTERY | [Big2Small](https://github.com/mdsteele/big2small) v1.0.0 | 1B / 64 KiB / 8 KiB / 80 | GPL-3.0 | Puzzle game with saves |
| MBC5+RAM+BATTERY | [5 mazes](https://github.com/godai78/5-Mazes) | 1B / 256 KiB / 32 KiB / 00 | CC BY-SA 4.0 (Hub record; check the repository) | Four RAM banks on MBC5 |
| MBC5+RAM+BATTERY | [Renegade Rush](https://github.com/QuinnPainter/Renegade-Rush) v1.0 | 1B / 64 KiB / 8 KiB / 00 | MIT (repository) | DMG-only MBC5; **pinned in G2** |

Notes:
- **Not candidates:**
  - uCity is CGB-only, with 128 KiB RAM.
  - Tuff is listed as MIT on the Hub, but its repository has no licence file.
  - ClockBoy and SAND have no recorded licence.
  - Scorching Light is CC BY-NC-ND and uses rumble.
- **Pokémon** checks use the user's own copies. They are manual only, nothing from them enters the repository, and they are reported as such.

## Existing limits carried in

- M5's limits stand: MBC1M, RAM code `01`, zero-filled RAM, saves next to the ROM, and the M4/M3 carry-overs.
- M-cycle counts must stay identical to `52e6299` for every existing fixture.
