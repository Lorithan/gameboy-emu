# Compatibility survey results

Every ROM the [A13](../tasks/AUDIO.md#a13-harness-2026-12-10-115) survey ran, with the result as measured on 2026-12-10 (harness `a7aa8ad`; the emulator unchanged since `c27ea03`), release build, Windows x64. The summary for players is in [the compatibility report](../COMPATIBILITY.md).

- **Since then:** the harness changed on 2027-01-01, so a rerun gives different totals: [M9 baseline](../tasks/ACCURACY.md#survey-baseline-2027-01-01).
- **Rerun:** `tests/scripts/run-survey.ps1` writes `target/survey/results.csv`; [tests/fixtures/survey.json](../../tests/fixtures/survey.json) records the archives, sources and licences.
- **Gated ROMs:** the 124 ROMs the gate scripts already pin were run too, and all 124 pass. They are not listed here; their manifests are in `tests/fixtures`.
- **Results:** *pass*; *fail* (the ROM reported a failure or showed a wrong result); *refused* (the emulator would not load it); *not read* (the harness has no result to read).
- **Refused ROMs:** the emulator refuses a header marked Colour-only (CGB flag C0), even when the test also records a DMG result; a DMG ignores that byte. One GBMicrotest ROM has an invalid header for its type.
- **Area:** each failure's issue in [M9 - Accuracy](https://github.com/Lorithan/gameboy-emu/milestone/10). Nothing was investigated or fixed in M7.

## Summary

| Suite | Licence | ROMs | Pass | Fail | Refused | Not read |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [mooneye](#mooneye) | MIT | 23 | 19 | 4 | 0 | 0 |
| [mooneye-wilbertpol](#mooneye-wilbertpol) | GPL-3.0 | 42 | 9 | 33 | 0 | 0 |
| [gambatte](#gambatte) | GPL-2.0 | 1738 | 742 | 666 | 326 | 4 |
| [gbmicrotest](#gbmicrotest) | MIT | 513 | 315 | 168 | 1 | 29 |
| [mealybug](#mealybug) | MIT | 24 | 1 | 23 | 0 | 0 |
| [age](#age) | MIT | 14 | 2 | 12 | 0 | 0 |
| [scribbltests](#scribbltests) | MIT | 8 | 5 | 0 | 0 | 3 |
| [little-things-gb](#little-things-gb) | zlib | 2 | 1 | 1 | 0 | 0 |
| [bully](#bully) | MIT | 1 | 0 | 1 | 0 | 0 |
| [strikethrough](#strikethrough) | MIT | 1 | 0 | 1 | 0 | 0 |
| **Total** | | **2366** | **1094** | **909** | **327** | **36** |

## Failures by area

| Area | Failures | Issue |
| --- | ---: | --- |
| PPU mode-3 length and mid-line changes | 307 | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| PPU STAT, LYC and LCD interrupt timing | 248 | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| PPU state at power-on and LCD enable | 27 | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| OAM DMA timing and bus conflicts | 257 | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| HALT, interrupt and timer edge cases | 37 | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| VRAM and OAM access during modes | 17 | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| Undefined opcodes | 10 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| Serial timing | 4 | [#132](https://github.com/Lorithan/gameboy-emu/issues/132) |
| Mappers out of scope | 1 | M5 decision 1 (MBC1M multicarts) |
| Behaviour real DMG hardware also fails | 1 | none: BullyGB's notes say a DMG-CPU C fails it too |

## mooneye

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `acceptance/add_sp_e_timing.gb` | pass |  |  |
| `acceptance/bits/mem_oam.gb` | pass |  |  |
| `acceptance/bits/unused_hwio-GS.gb` | pass |  |  |
| `acceptance/boot_div-dmgABCmgb.gb` | pass |  |  |
| `acceptance/boot_hwio-dmgABCmgb.gb` | fail | reported failure | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `acceptance/boot_regs-dmgABC.gb` | pass |  |  |
| `acceptance/call_cc_timing.gb` | pass |  |  |
| `acceptance/call_cc_timing2.gb` | pass |  |  |
| `acceptance/call_timing.gb` | pass |  |  |
| `acceptance/call_timing2.gb` | pass |  |  |
| `acceptance/instr/daa.gb` | pass |  |  |
| `acceptance/jp_cc_timing.gb` | pass |  |  |
| `acceptance/jp_timing.gb` | pass |  |  |
| `acceptance/ld_hl_sp_e_timing.gb` | pass |  |  |
| `acceptance/pop_timing.gb` | pass |  |  |
| `acceptance/ppu/hblank_ly_scx_timing-GS.gb` | fail | reported failure | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/ppu/intr_2_mode0_timing_sprites.gb` | fail | reported failure | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/push_timing.gb` | pass |  |  |
| `acceptance/ret_cc_timing.gb` | pass |  |  |
| `acceptance/ret_timing.gb` | pass |  |  |
| `acceptance/reti_timing.gb` | pass |  |  |
| `acceptance/rst_timing.gb` | pass |  |  |
| `emulator-only/mbc1/multicart_rom_8Mb.gb` | fail | reported failure | Mappers out of scope |

## mooneye-wilbertpol

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `acceptance/boot_hwio-G.gb` | pass |  |  |
| `acceptance/boot_regs-dmg.gb` | pass |  |  |
| `acceptance/gpu/hblank_ly_scx_timing_nops.gb` | fail | registers [04, 95, 42, 08, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/hblank_ly_scx_timing_variant_nops.gb` | fail | registers [0A, 45, 42, 08, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_0_timing.gb` | fail | registers [48, BE, 02, 3C, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/intr_1_timing.gb` | pass |  |  |
| `acceptance/gpu/intr_2_mode0_scx1_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_scx2_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_scx3_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_scx4_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_scx5_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_scx6_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_scx7_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_scx8_timing_nops.gb` | fail | registers [48, BE, 01, 3C, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_timing_sprites_nops.gb` | fail | registers [10, B6, 42, F0, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_timing_sprites_scx1_nops.gb` | fail | registers [10, BA, 42, F0, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_timing_sprites_scx2_nops.gb` | fail | registers [10, BA, 42, F0, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_timing_sprites_scx3_nops.gb` | fail | registers [10, BA, 42, F0, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_mode0_timing_sprites_scx4_nops.gb` | fail | registers [10, BA, 42, F0, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/intr_2_timing.gb` | fail | registers [48, BE, 02, FD, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/lcdon_mode_timing.gb` | pass |  |  |
| `acceptance/gpu/ly00_01_mode0_2.gb` | pass |  |  |
| `acceptance/gpu/ly00_mode0_2-GS.gb` | fail | registers [48, BE, 02, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly00_mode1_0-GS.gb` | fail | registers [48, BE, 02, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly00_mode2_3.gb` | fail | registers [48, BE, 01, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly00_mode3_0.gb` | fail | registers [48, BE, 01, FF, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/ly143_144_145.gb` | fail | registers [48, BE, 01, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly143_144_152_153.gb` | fail | registers [48, BE, 01, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly143_144_mode0_1.gb` | fail | registers [48, BE, 01, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly143_144_mode3_0.gb` | fail | registers [48, BE, 01, FF, FF, 40] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `acceptance/gpu/ly_lyc-GS.gb` | pass |  |  |
| `acceptance/gpu/ly_lyc_0-GS.gb` | fail | registers [48, BE, 05, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly_lyc_0_write-GS.gb` | fail | registers [48, BE, 01, FC, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly_lyc_144-GS.gb` | fail | registers [48, BE, 02, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly_lyc_153-GS.gb` | fail | registers [48, BE, 05, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/ly_lyc_153_write-GS.gb` | pass |  |  |
| `acceptance/gpu/ly_lyc_write-GS.gb` | pass |  |  |
| `acceptance/gpu/ly_new_frame-GS.gb` | fail | registers [48, BE, 02, FF, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/stat_write_if-GS.gb` | fail | registers [0A, 13, 42, F0, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/gpu/vblank_if_timing.gb` | fail | registers [48, BE, 01, 7C, FF, 40] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `acceptance/timer/timer_if.gb` | fail | registers [48, BE, 01, FC, FF, 40] | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `emulator-only/mbc1_rom_4banks.gb` | pass |  |  |

## gambatte

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `bgtiledata/bgtiledata_spx08_1.gbc` | fail | 18312 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx08_2.gbc` | fail | 16248 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx08_3.gbc` | fail | 16008 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx08_4.gbc` | fail | 13944 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx09_1.gbc` | fail | 18432 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx09_2.gbc` | fail | 16256 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx09_3.gbc` | fail | 16128 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx09_4.gbc` | fail | 13952 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0A_1.gbc` | fail | 18432 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0A_2.gbc` | fail | 16256 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0A_3.gbc` | fail | 16128 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0A_4.gbc` | fail | 13952 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0B_1.gbc` | fail | 18424 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0B_2.gbc` | fail | 16136 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0B_3.gbc` | fail | 16120 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtiledata/bgtiledata_spx0B_4.gbc` | fail | 13832 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx08_1.gbc` | fail | 17400 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx08_2.gbc` | fail | 17160 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx08_3.gbc` | fail | 15096 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx08_4.gbc` | fail | 14856 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx09_1.gbc` | fail | 17400 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx09_2.gbc` | fail | 17160 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx09_3.gbc` | fail | 15096 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx09_4.gbc` | fail | 14856 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0A_1.gbc` | fail | 17400 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0A_2.gbc` | fail | 17160 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0A_3.gbc` | fail | 15096 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0A_4.gbc` | fail | 14856 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0B_1.gbc` | fail | 17288 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0B_2.gbc` | fail | 17272 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0B_3.gbc` | fail | 14984 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `bgtilemap/bgtilemap_spx0B_4.gbc` | fail | 14968 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `display_startstate/irq_dmg08_cgb04c_outE1.gbc` | refused | gameboy color currently unsupported |  |
| `display_startstate/ly_dmg08_out00_cgb04c_out90.gbc` | refused | gameboy color currently unsupported |  |
| `display_startstate/stat_1_dmg08_out85.gb` | pass |  |  |
| `display_startstate/stat_2_dmg08_out84.gb` | fail | showed "85000000000000000000", expected "84" | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `div/start_inc_1_dmg08_outAB.gb` | pass |  |  |
| `div/start_inc_2_dmg08_outAC.gb` | pass |  |  |
| `dmgpalette_during_m3/dmgpalette_during_m3_1.gb` | fail | 23040 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/dmgpalette_during_m3_2.gb` | fail | 22611 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/dmgpalette_during_m3_3.gb` | fail | 22035 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/dmgpalette_during_m3_4.gb` | fail | 21312 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/dmgpalette_during_m3_5.gb` | fail | 20160 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/dmgpalette_during_m3_scx1_1.gb` | fail | 23040 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/dmgpalette_during_m3_scx1_4.gb` | fail | 21312 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/dmgpalette_during_m3_scx2_1.gb` | fail | 22897 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/lycint_dmgpalette_during_m3_1.gb` | fail | 22451 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/lycint_dmgpalette_during_m3_2.gb` | fail | 21879 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/lycint_dmgpalette_during_m3_3.gb` | fail | 21164 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/lycint_dmgpalette_during_m3_4.gb` | fail | 20020 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/scx3/dmgpalette_during_m3_1.gb` | fail | 22754 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/scx3/dmgpalette_during_m3_2.gb` | fail | 22180 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/scx3/dmgpalette_during_m3_3.gb` | fail | 21604 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/scx3/dmgpalette_during_m3_4.gb` | fail | 21026 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `dmgpalette_during_m3/scx3/dmgpalette_during_m3_5.gb` | fail | 20160 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `enable_display/disable_display_regs_1_dmg08_cgb04c_out66e46666009266666666.gbc` | pass |  |  |
| `enable_display/disable_display_regs_2_dmg08_cgb04c_out66e06666006666666666.gbc` | pass |  |  |
| `enable_display/disable_display_regs_3_dmg08_cgb04c_out91e06666006666666666.gbc` | pass |  |  |
| `enable_display/enable_display_ly0_m0irq_trigger_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/enable_display_ly0_m2irq_dmg08_out0_cgb04c_out0.gbc` | pass |  |  |
| `enable_display/enable_display_ly0_oambusy_read_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `enable_display/enable_display_ly0_oambusy_read_2_dmg08_cgb04c_out7.gbc` | pass |  |  |
| `enable_display/enable_display_ly0_sprites_m0stat_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `enable_display/enable_display_ly0_sprites_m0stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `enable_display/enable_display_ly0_wemaster_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/enable_display_ly0_wemaster_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `enable_display/frame0_ly_count_1_dmg08_cgb04c_out99.gbc` | pass |  |  |
| `enable_display/frame0_ly_count_2_dmg08_cgb04c_out9A.gbc` | fail | showed "90000000000000000000", expected "9A" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame0_m0irq_count_scx2_1_dmg08_cgb04c_out90.gbc` | fail | showed "00000000000000000000", expected "90" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame0_m0irq_count_scx2_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame0_m0irq_count_scx3_1_dmg08_cgb04c_out90.gbc` | fail | showed "00000000000000000000", expected "90" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame0_m0irq_count_scx3_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame0_m1stat_1_dmg08_cgb04c_out80.gbc` | pass |  |  |
| `enable_display/frame0_m1stat_2_dmg08_cgb04c_out81.gbc` | pass |  |  |
| `enable_display/frame0_m2irq_count_1_dmg08_cgb04c_out98.gbc` | fail | showed "01000000000000000000", expected "98" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame0_m2irq_count_2_dmg08_cgb04c_out91.gbc` | fail | showed "02000000000000000000", expected "91" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame0_m2stat_count_1_dmg08_cgb04c_out91.gbc` | pass |  |  |
| `enable_display/frame0_m2stat_count_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame0_m3stat_count_1_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame0_m3stat_count_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame1_ly_count_1_dmg08_cgb04c_out99.gbc` | fail | showed "98000000000000000000", expected "99" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame1_ly_count_2_dmg08_cgb04c_out9A.gbc` | fail | showed "00000000000000000000", expected "9A" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame1_m0irq_count_scx2_1_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame1_m0irq_count_scx2_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame1_m0irq_count_scx3_1_dmg08_cgb04c_out90.gbc` | fail | showed "00000000000000000000", expected "90" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame1_m0irq_count_scx3_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame1_m1stat_1_dmg08_cgb04c_out80.gbc` | pass |  |  |
| `enable_display/frame1_m1stat_2_dmg08_cgb04c_out81.gbc` | pass |  |  |
| `enable_display/frame1_m2irq_count_1_dmg08_cgb04c_out98.gbc` | pass |  |  |
| `enable_display/frame1_m2irq_count_2_dmg08_cgb04c_out91.gbc` | fail | showed "01000000000000000000", expected "91" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame1_m2stat_count_1_dmg08_cgb04c_out91.gbc` | fail | showed "00000000000000000000", expected "91" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame1_m2stat_count_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame1_m3stat_count_1_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame1_m3stat_count_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame2_m0irq_count_scx2_1_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame2_m0irq_count_scx2_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/frame2_m0irq_count_scx3_1_dmg08_cgb04c_out90.gbc` | fail | showed "00000000000000000000", expected "90" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/frame2_m0irq_count_scx3_2_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `enable_display/lcdcenable_lyc0irq_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `enable_display/lcdcenable_lyc0irq_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `enable_display/ly0_late_oamw_1_dmg08_cgb04c_outAA.gbc` | pass |  |  |
| `enable_display/ly0_late_oamw_2_dmg08_cgb04c_out55.gbc` | pass |  |  |
| `enable_display/ly0_late_scx7_m3stat_scx0_1_dmg08_cgb04c_out87.gbc` | fail | showed "84000000000000000000", expected "87" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/ly0_late_scx7_m3stat_scx0_2_dmg08_out87_cgb04c_out84.gbc` | fail | showed "84000000000000000000", expected "87" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/ly0_late_scx7_m3stat_scx0_3_dmg08_cgb04c_out84.gbc` | pass |  |  |
| `enable_display/ly0_late_scx7_m3stat_scx1_1_dmg08_cgb04c_out87.gbc` | fail | showed "84000000000000000000", expected "87" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/ly0_late_scx7_m3stat_scx1_2_dmg08_cgb04c_out84.gbc` | pass |  |  |
| `enable_display/ly0_late_scx7_m3stat_scx3_1_dmg08_cgb04c_out87.gbc` | fail | showed "84000000000000000000", expected "87" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/ly0_late_scx7_m3stat_scx3_2_dmg08_cgb04c_out84.gbc` | pass |  |  |
| `enable_display/ly0_late_vramr_1_dmg08_cgb04c_out55.gbc` | pass |  |  |
| `enable_display/ly0_late_vramr_2_dmg08_outFF_cgb04c_out55.gbc` | pass |  |  |
| `enable_display/ly0_late_vramr_3_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `enable_display/ly0_late_vramw_1_dmg08_cgb04c_outAA.gbc` | pass |  |  |
| `enable_display/ly0_late_vramw_2_dmg08_out55_cgb04c_outAA.gbc` | pass |  |  |
| `enable_display/ly0_late_vramw_3_dmg08_cgb04c_out55.gbc` | pass |  |  |
| `enable_display/ly0_m0irq_scx0_1_dmg08_cgb04c_outE0.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/ly0_m0irq_scx0_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `enable_display/ly0_m0irq_scx1_1_dmg08_cgb04c_outE0.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `enable_display/ly0_m0irq_scx1_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `enable_display/ly_dmg08_cgb04c_out00.gbc` | pass |  |  |
| `enable_display/nextstat_1_dmg08_cgb04c_out84.gbc` | pass |  |  |
| `enable_display/nextstat_2_dmg08_cgb04c_out87.gbc` | pass |  |  |
| `enable_display/stat_dmg08_cgb04c_out84.gbc` | pass |  |  |
| `halt/ifandie_ei_halt_m2int_m0stat_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/ifandie_ei_halt_m2int_m0stat_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/ifandie_ei_halt_sra_dmg08_cgb04c_out0A.gbc` | pass |  |  |
| `halt/ime_noie_nolcdirq_readstat_dmg08_cgb_blank.gb` | not read | no DMG result the harness reads in the name |  |
| `halt/late_m0int_halt_m0stat_scx2_1a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx2_1b_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0int_halt_m0stat_scx2_2a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx2_2b_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0int_halt_m0stat_scx2_3a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx2_3b_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0int_halt_m0stat_scx2_4a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx2_4b_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0int_halt_m0stat_scx3_1a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx3_1b_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx3_1c_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0int_halt_m0stat_scx3_2a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx3_2b_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0int_halt_m0stat_scx3_3a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx3_3b_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx3_3c_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0int_halt_m0stat_scx3_4a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx3_4b_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0int_halt_m0stat_scx3_4c_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_dec_scx2_1_dmg08_cgb04c_out7.gbc` | pass |  |  |
| `halt/late_m0irq_halt_dec_scx2_2_dmg08_cgb04c_out6.gbc` | pass |  |  |
| `halt/late_m0irq_halt_dec_scx3_1_dmg08_cgb04c_out7.gbc` | fail | showed "60000000000000000000", expected "7" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_dec_scx3_2_dmg08_cgb04c_out6.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx2_1a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx2_1b_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_m0stat_scx2_2a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx2_2b_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_m0stat_scx2_3a_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_m0stat_scx2_3b_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx2_4a_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_m0stat_scx2_4b_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx3_1a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx3_1b_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx3_1c_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_m0stat_scx3_2a_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx3_2b_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx3_3a_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_m0stat_scx3_3b_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/late_m0irq_halt_m0stat_scx3_4a_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/late_m0irq_halt_m0stat_scx3_4b_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/lycirq_m2stat_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/lycirq_m2stat_2_dmg08_out2_cgb04c_out3.gbc` | pass |  |  |
| `halt/lycirq_m2stat_3_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `halt/m0int_m0stat_scx2_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0int_m0stat_scx2_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m0int_m0stat_scx3_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0int_m0stat_scx3_2_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/m0int_m0stat_scx3_3_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m0int_m0stat_scx4_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0int_m0stat_scx4_2_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/m0int_m0stat_scx4_3_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m0int_m0stat_scx5_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0int_m0stat_scx5_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m0irq_m0stat_scx2_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0irq_m0stat_scx2_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m0irq_m0stat_scx3_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0irq_m0stat_scx3_2_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/m0irq_m0stat_scx3_3_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m0irq_m0stat_scx4_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0irq_m0stat_scx4_2_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `halt/m0irq_m0stat_scx4_3_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m0irq_m0stat_scx5_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/m0irq_m0stat_scx5_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/m1int_ly_1_dmg08_cgb04c_out90.gbc` | pass |  |  |
| `halt/m1int_ly_2_dmg08_out90_cgb04c_out91.gbc` | pass |  |  |
| `halt/m1int_ly_3_dmg08_cgb04c_out91.gbc` | fail | showed "90000000000000000000", expected "91" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/noime_ifandie_halt_lda_3c_dmg08_cgb04c_out3F.gbc` | pass |  |  |
| `halt/noime_ifandie_halt_sra_dmg08_cgb04c_outF1.gbc` | pass |  |  |
| `halt/noime_ifandie_m2int_m0stat_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/noime_ifandie_m2int_m0stat_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/noime_m2irq_m0stat_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `halt/noime_m2irq_m0stat_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `halt/noime_noie_nolcdirq_readstat_dmg08_cgb_blank.gb` | not read | no DMG result the harness reads in the name |  |
| `irq_precedence/if_and_ie_0_if_1_dmg08_cgb04c_outE4.gbc` | pass |  |  |
| `irq_precedence/if_and_ie_0_if_2_dmg08_cgb04c_outE1.gbc` | pass |  |  |
| `irq_precedence/if_and_ie_0_vector_1_dmg08_cgb04c_out00.gbc` | pass |  |  |
| `irq_precedence/if_and_ie_0_vector_2_dmg08_cgb04c_out50.gbc` | pass |  |  |
| `irq_precedence/if_and_ie_0_vector_3_dmg08_cgb04c_out00.gbc` | pass |  |  |
| `irq_precedence/if_and_ie_0_vector_4_dmg08_cgb04c_out50.gbc` | pass |  |  |
| `irq_precedence/late_if_via_sp_if_1_dmg08_cgb04c_outFD.gbc` | pass |  |  |
| `irq_precedence/late_if_via_sp_if_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_retrigger_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_retrigger_2_dmg08_cgb04c_outE0.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `irq_precedence/late_m0irq_retrigger_scx1_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_retrigger_scx1_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_vs_tima_scx2_1_dmg08_cgb04c_out4.gbc` | fail | showed "20000000000000000000", expected "4" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `irq_precedence/late_m0irq_vs_tima_scx2_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_vs_tima_scx2_halt_1_dmg08_cgb04c_out4.gbc` | fail | showed "20000000000000000000", expected "4" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `irq_precedence/late_m0irq_vs_tima_scx2_halt_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_vs_tima_scx3_1_dmg08_cgb04c_out4.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_vs_tima_scx3_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `irq_precedence/late_m0irq_vs_tima_scx3_halt_1_dmg08_cgb04c_out4.gbc` | fail | showed "20000000000000000000", expected "4" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `irq_precedence/late_m0irq_vs_tima_scx3_halt_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/lcdirqprecedence_lycirq_ly44_lcdstat58_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdirq_precedence/lcdirqprecedence_lycirq_ly44_lcdstat68_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/lcdirqprecedence_lycirq_ly90_lcdstat68_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `lcdirq_precedence/lcdirqprecedence_lycirq_ly91_lcdstat68_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/lcdirqprecedence_m0irq_ly00_lcdstat48_lyc00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/lcdirqprecedence_m0irq_ly00_lcdstat48_lyc99_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/lcdirqprecedence_m0irq_ly00_lcdstat58_lyc00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/lcdirqprecedence_m0irq_ly00_lcdstat58_lyc99_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/lycirq_ly00_lcdstat50_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/lycirq_ly44_lcdstat48_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdirq_precedence/lycirq_ly44_lcdstat50_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/lycirq_ly8f_lcdstat50_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/lycirq_ly91_lcdstat50_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/lycirq_ly99_lcdstat50_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/m0irq_ly00_lcdstat18_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m0irq_ly44_lcdstat18_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m0irq_ly44_lcdstat28_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m0irq_ly44_lcdstat48_lyc43_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m0irq_ly44_lcdstat48_lyc44_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/m0irq_ly44_lcdstat48_lyc45_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m0irq_ly8f_lcdstat18_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m1irq_lcdstat18_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `lcdirq_precedence/m1irq_lcdstat30_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `lcdirq_precedence/m1irq_lcdstat50_lyc8f_dmg08_cgb04c_out3.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdirq_precedence/m1irq_lcdstat50_lyc90_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `lcdirq_precedence/m1irq_lcdstat50_lyc91_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `lcdirq_precedence/m2irq_ly00_lcdstat28_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m2irq_ly00_lcdstat30_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/m2irq_ly44_lcdstat30_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lcdirq_precedence/m2irq_ly8f_lcdstat28_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lcdirq_precedence/m2irq_ly8f_lcdstat30_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `ly0/lycint152_ly0stat_1_dmg08_cgb04c_outC1.gbc` | pass |  |  |
| `ly0/lycint152_ly0stat_2_dmg08_cgb04c_outC0.gbc` | fail | showed "C1000000000000000000", expected "C0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_ly0stat_3_dmg08_cgb04c_outC2.gbc` | pass |  |  |
| `ly0/lycint152_ly153_1_dmg08_cgb04c_out98.gbc` | pass |  |  |
| `ly0/lycint152_ly153_2_dmg08_cgb04c_out99.gbc` | fail | showed "98000000000000000000", expected "99" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_ly153_3_dmg08_cgb04c_out00.gbc` | fail | showed "99000000000000000000", expected "00" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_ly1_m2irq_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `ly0/lycint152_ly1_m2irq_2_dmg08_cgb04c_outE2.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_lyc0flag_1_dmg08_cgb04c_outC1.gbc` | fail | showed "C5000000000000000000", expected "C1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_lyc0flag_2_dmg08_cgb04c_outC5.gbc` | pass |  |  |
| `ly0/lycint152_lyc0flag_3_dmg08_cgb04c_outC4.gbc` | pass |  |  |
| `ly0/lycint152_lyc0flag_4_dmg08_cgb04c_outC0.gbc` | pass |  |  |
| `ly0/lycint152_lyc0irq_1_dmg08_cgb04c_outE0.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_lyc0irq_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `ly0/lycint152_lyc0irq_ifw_1_dmg08_cgb04c_outE2.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_lyc0irq_ifw_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `ly0/lycint152_lyc0irq_late_retrigger_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `ly0/lycint152_lyc0irq_late_retrigger_2_dmg08_cgb04c_outE0.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_lyc153flag_1_dmg08_cgb04c_outC1.gbc` | pass |  |  |
| `ly0/lycint152_lyc153flag_2_dmg08_cgb04c_outC5.gbc` | pass |  |  |
| `ly0/lycint152_lyc153flag_3_dmg08_cgb04c_outC1.gbc` | pass |  |  |
| `ly0/lycint152_lyc153irq_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `ly0/lycint152_lyc153irq_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `ly0/lycint152_lyc153irq_ifw_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `ly0/lycint152_lyc153irq_ifw_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `ly0/lycint152_lyc153irq_late_retrigger_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `ly0/lycint152_lyc153irq_late_retrigger_2_dmg08_cgb04c_outE0.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `ly0/lycint152_m0irq_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `ly0/lycint152_m0irq_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `ly0/lycint152_m2irq_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `ly0/lycint152_m2irq_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `ly0/lycint152_m2stat_1_dmg08_cgb04c_outC2.gbc` | pass |  |  |
| `ly0/lycint152_m2stat_2_dmg08_cgb04c_outC3.gbc` | pass |  |  |
| `lyc0int_m0irq/lyc0int_m0irq_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lyc0int_m0irq/lyc0int_m0irq_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lyc153int_m2irq/lyc153int_m2irq_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lyc153int_m2irq/lyc153int_m2irq_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lyc153int_m2irq/lyc153int_m2irq_ifw_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lyc153int_m2irq/lyc153int_m2irq_ifw_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lyc153int_m2irq/lyc153int_m2irq_late_retrigger_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lyc153int_m2irq/lyc153int_m2irq_late_retrigger_2_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/early_ff45_response_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lycEnable/early_ff45_response_2_dmg08_cgb04c_out7.gbc` | pass |  |  |
| `lycEnable/ff40_disable_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lycEnable/ff40_disable_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lycEnable/ff41_disable_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lycEnable/ff41_disable_2_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `lycEnable/ff41_disable_3_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff41_reenable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lycEnable/ff41_reenable_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lycEnable/ff41_reenable_3_dmg08_cgb04c_out1.gbc` | fail | showed "30000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_disable_1_dmg08_cgb04c_out1.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_disable_2_dmg08_out1_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_disable_3_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_enable_weirdpoint_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_enable_weirdpoint_2_dmg08_out3_cgb04c_out1.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_enable_weirdpoint_3_dmg08_out1_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_enable_weirdpoint_4_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_reenable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `lycEnable/ff45_reenable_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/ff45_reenable_3_dmg08_cgb04c_out1.gbc` | fail | showed "30000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/late_ff41_enable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lycEnable/late_ff41_enable_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `lycEnable/late_ff41_enable_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/late_ff41_enable_after_m2int_disable_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/late_ff41_enable_after_m2int_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/late_ff45_enable_1_dmg08_cgb04c_out3.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/late_ff45_enable_2_dmg08_out3_cgb04c_out1.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/late_ff45_enable_3_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `lycEnable/late_ff45_enable_after_m2int_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lcdoff_lycirqen_1_dmg08_cgb04c_outE2.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lcdoff_lycirqen_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lcdoff_lycirqen_3_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lcdoff_lycirqen_4_dmg08_outE2_cgb04c_outE0.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc0_ff41_disable_1_dmg08_outE2_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc0_ff41_disable_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_ff45_disable_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc0_ff45_disable_2_dmg08_outE0_cgb04c_outE2.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc0_ff45_disable_3_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_ff45_enable_weirdpoint_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_ff45_enable_weirdpoint_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_ff45_enable_weirdpoint_3_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_ff45_enable_weirdpoint_4_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_late_ff45_enable_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_late_ff45_enable_2_dmg08_outE2_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc0_late_ff45_enable_3_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc0_m1disable_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc0_m1disable_2_dmg08_outE2_cgb04c_outE0.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc0_m1disable_3_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_enable_m1disable_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc153_late_enable_m1disable_2_dmg08_outE2_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_enable_m1disable_3_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_ff41_enable_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc153_late_ff41_enable_2_dmg08_outE2_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_ff45_enable_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc153_late_ff45_enable_2_dmg08_outE2_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_ff45_enable_3_dmg08_outE0_cgb04c_outE2.gbc` | fail | showed "E2000000000000000000", expected "E0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc153_late_ff45_enable_4_dmg08_outE2_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_ff45_enable_5_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_m1disable_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lyc153_late_m1disable_2_dmg08_outE2_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc153_late_m1disable_3_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lyc_ff41_enable_1_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff41_enable_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff41_enable_3_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff41_enable_4_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff41_enable_5_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff41_trigger_delay_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff41_trigger_delay_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lycEnable/lyc_ff45_disable2_1_dmg08_cgb04c_out1.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff45_disable2_2_dmg08_out1_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff45_disable2_3_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff45_trigger_delay_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff45_trigger_delay_2_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycEnable/lyc_ff45_trigger_delay_3_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lycEnable/lycwirq_trigger_ly00_stat50_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycEnable/lycwirq_trigger_ly00_stat50_2_dmg08_outE0_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lycwirq_trigger_ly00_stat50_3_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `lycEnable/lycwirq_trigger_ly94_stat50_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `lycint_ly/lycint_ly_1_dmg08_cgb04c_out5.gbc` | fail | showed "40000000000000000000", expected "5" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_ly/lycint_ly_2_dmg08_cgb04c_out6.gbc` | fail | showed "40000000000000000000", expected "6" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_lycflag/lycint_lycflag_1_dmg08_cgb04c_out0.gbc` | fail | showed "40000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_lycflag/lycint_lycflag_2_dmg08_cgb04c_out6.gbc` | fail | showed "40000000000000000000", expected "6" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_lycflag/lycint_lycflag_3_dmg08_cgb04c_out4.gbc` | fail | showed "50000000000000000000", expected "4" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_lycflag/lycint_lycflag_4_dmg08_cgb04c_out0.gbc` | fail | showed "50000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_lycirq/lycint_lycirq_1_dmg08_cgb04c_out1.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_lycirq/lycint_lycirq_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycint_m0stat/lycint_m0stat_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `lycint_m0stat/lycint_m0stat_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycm2int/lyc0m2int_m2irq_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycm2int/lyc0m2int_m2irq_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `lycm2int/lyc0m2int_stat_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `lycm2int/lycm2int_m0stat_1_dmg08_cgb04c_out0.gbc` | fail | showed "10000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycm2int/lycm2int_m0stat_2_dmg08_cgb04c_out2.gbc` | fail | showed "10000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycm2int/lycm2int_m2irq_1_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `lycm2int/lycm2int_m2irq_2_dmg08_cgb04c_out3.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycm2int/m2irq_before_lycint_1_dmg08_cgb04c_out1.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lycm2int/m2irq_before_lycint_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lywrite/lywrite77_ly44_m3_ly_dmg08_cgb04c_out44.gbc` | pass |  |  |
| `lywrite/lywrite77_ly44_m3_stat_dmg08_cgb04c_outC7.gbc` | pass |  |  |
| `lywrite/lywrite77_ly97_ly_dmg08_cgb04c_out97.gbc` | pass |  |  |
| `lywrite/lywrite77_ly97_stat_dmg08_cgb04c_outC5.gbc` | pass |  |  |
| `m0enable/disable_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/disable_2_dmg08_out0_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/disable_3_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/disable_scx1_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/disable_scx1_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/disable_scx2_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/disable_scx2_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/disable_scx3_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/disable_scx3_2_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/disable_scx3_3_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/disable_scx4_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/disable_scx4_2_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/disable_scx4_3_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/disable_scx5_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/disable_scx5_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/disable_scx7_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/disable_scx7_2_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/disable_scx7_3_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_after_lyc_during_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/enable_after_lyc_during_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/enable_after_lyc_prior_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_after_lyc_prior_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/enable_after_m2_during_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_after_m2_during_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_after_m2_prior_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_after_m2_prior_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_before_lycint_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/enable_before_lycint_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_twice_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/enable_wxA6_2x_spxA7_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_wxA6_2x_spxA7_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_wxA6_2x_spxA7_3_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/enable_wxA6_2x_spxA7_4_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/late_enable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/late_enable_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/late_enable_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/lycdisable_ff41_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_scx1_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_scx1_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_scx2_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_scx2_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_scx3_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff41_scx3_2_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/lycdisable_ff41_scx3_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_3_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_4_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx1_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx1_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx1_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx2_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx2_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx2_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx3_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx3_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/lycdisable_ff45_scx3_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0enable/m0_enable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/m0_enable_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/m0_enable_3_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/m0_enable_4_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/m0_enable_5_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/m0_trigger_delay_1_dmg08_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/m0_trigger_delay_2_dmg08_cgb04c_out2.gbc` | fail | showed "30000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0enable/reenable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/reenable_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0enable/reenable_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0int_m0irq/m0int_m0irq_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0int_m0irq/m0int_m0irq_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0int_m0stat/m0int_m0stat_scx2_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0int_m0stat/m0int_m0stat_scx2_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m0int_m0stat/m0int_m0stat_scx3_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m0int_m0stat/m0int_m0stat_scx3_2_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m0int_m3stat/m0int_m3stat_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m0int_m3stat/m0int_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m1/ly143_late_m0enable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/ly143_late_m0enable_2_dmg08_out3_cgb04c_out1.gbc` | pass |  |  |
| `m1/ly143_late_m2enable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/ly143_late_m2enable_2_dmg08_out3_cgb04c_out1.gbc` | pass |  |  |
| `m1/lyc143_late_m0enable_lycdisable_1_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/lyc143_late_m0enable_lycdisable_2_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/lyc143_late_m0enable_lycdisable_3_dmg08_out3_cgb04c_out1.gbc` | pass |  |  |
| `m1/lyc143_late_m2enable_lycdisable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/lyc143_late_m2enable_lycdisable_2_dmg08_cgb04c_out1.gbc` | fail | showed "30000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lyc143_late_m2enable_lycdisable_3_dmg08_out3_cgb04c_out1.gbc` | pass |  |  |
| `m1/lyc147++_ly148_push_m1irq_late_enable_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/lyc147_ly148_push_m1irq_late_enable_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m1/lyc148_ly148_m1irq_late_enable_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m1/lyc148_ly148_push_m1irq_late_enable_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m1/lycint143_m1irq_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint143_m1irq_2_dmg08_cgb04c_out3.gbc` | fail | showed "20000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint143_m1irq_ifw_1_dmg08_cgb04c_out3.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint143_m1irq_ifw_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m1/lycint143_m1irq_late_retrigger_1_dmg08_cgb04c_out3.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint143_m1irq_late_retrigger_2_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/lycint_m1intirq_1_dmg08_cgb04c_out3.gbc` | fail | showed "", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_m1intirq_2_dmg08_cgb04c_out1.gbc` | fail | showed "", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_m1stat_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_m1stat_2_dmg08_cgb04c_out1.gbc` | fail | showed "20000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_vblankintirq_1_dmg08_cgb04c_out1.gbc` | fail | showed "", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_vblankintirq_2_dmg08_cgb04c_out0.gbc` | fail | showed "", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_vblankirq_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_vblankirq_2_dmg08_cgb04c_out1.gbc` | fail | showed "20000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/lycint_vblankirq_late_retrigger_1_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/lycint_vblankirq_late_retrigger_2_dmg08_cgb04c_out0.gbc` | fail | showed "10000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/m1irq_disable_1_dmg08_out3_cgb04c_out1.gbc` | pass |  |  |
| `m1/m1irq_disable_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_enable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_enable_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_enable_3_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_enable_4_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_enable_after_lyc144_1_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/m1irq_enable_after_lyc144_2_dmg08_out1_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_enable_after_lyc144_3_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_late_enable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m1/m1irq_late_enable_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m1/m1irq_late_enable_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/m1irq_m0disable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m0disable_2_dmg08_out3_cgb04c_out1.gbc` | pass |  |  |
| `m1/m1irq_m0disable_3_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/m1irq_m0enable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m0enable_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m0enable_3_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m2disable_lycdisable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m2disable_lycdisable_2_dmg08_out3_cgb04c_out1.gbc` | pass |  |  |
| `m1/m1irq_m2disable_lycdisable_3_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/m1irq_m2enable_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m2enable_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m2enable_3_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m2enable_lyc_1_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m1/m1irq_m2enable_lyc_2_dmg08_out1_cgb04c_out3.gbc` | pass |  |  |
| `m1/m1irq_m2enable_lyc_3_dmg08_cgb04c_out3.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/m2m1irq_ifw_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m1/m2m1irq_ifw_2_dmg08_cgb04c_out1.gbc` | fail | showed "30000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m1/m2m1irq_ifw_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m1/vblankint_lcd147++int_m1irq_enable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/disable_1_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m2enable/disable_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/disable_by_m1enable_ly0_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/disable_by_m1enable_ly0_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/disable_ly0_1_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m2enable/disable_ly0_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/enable_after_lycint_1_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `m2enable/enable_after_lycint_2_dmg08_cgb04c_out3.gbc` | fail | showed "10000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/enable_after_lycint_disable_1_dmg08_cgb04c_out1.gbc` | fail | showed "00000000000000000000", expected "1" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/enable_after_lycint_disable_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/late_enable_2_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_after_lycint_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_after_lycint_2_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_after_lycint_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_after_lycint_4_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_after_lycint_disable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/late_enable_after_lycint_disable_2_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_after_lycint_disable_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_ly0_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/late_enable_ly0_2_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_m0disable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/late_enable_m0disable_2_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_m0disable_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_enable_m1disable_ly0_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/late_enable_m1disable_ly0_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m2enable/late_enable_m1disable_ly0_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/late_m1disable_ly0_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/late_m1disable_ly0_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m2enable/late_m1disable_ly0_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2enable/lyc0_late_m2enable_lycdisable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/lyc0_late_m2enable_lycdisable_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m2enable/lyc0_late_m2enable_lycdisable_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/lyc1_late_m2enable_lycdisable_1_dmg08_out0_cgb04c_out2.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/lyc1_late_m2enable_lycdisable_2_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/lyc1_m2irq_late_lyc255_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/lyc1_m2irq_late_lyc255_2_dmg08_out2_cgb04c_out0.gbc` | pass |  |  |
| `m2enable/lyc1_m2irq_late_lyc255_3_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/lyc1_m2irq_late_lycdisable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/lyc1_m2irq_late_lycdisable_2_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2enable/m2_late_m0disable_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2enable/m2_late_m0disable_2_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx2_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx2_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx2_di_1_dmg08_cgb04c_out0.gbc` | fail | showed "80000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx2_di_1_dmg08_cgb04c_out8.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx2_ei_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx2_ei_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx2_ie_1_dmg08_cgb04c_out0.gbc` | fail | showed "80000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx2_ie_2_dmg08_cgb04c_out8.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx2_reti_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx2_reti_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx3_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx3_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx3_di_1_dmg08_cgb04c_out0.gbc` | fail | showed "80000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx3_di_2_dmg08_cgb04c_out8.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx3_ei_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx3_ei_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx3_ie_1_dmg08_cgb04c_out0.gbc` | fail | showed "80000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx3_ie_2_dmg08_cgb04c_out8.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx3_ifw_1_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx3_ifw_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx3_ifw_3_dmg08_cgb04c_out8.gbc` | fail | showed "00000000000000000000", expected "8" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx3_ifw_4_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx3_reti_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx3_reti_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx4_ifw_1_dmg08_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx4_ifw_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m0irq/m2int_m0irq_scx4_ifw_3_dmg08_cgb04c_out8.gbc` | fail | showed "00000000000000000000", expected "8" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx4_ifw_4_dmg08_cgb04c_out0.gbc` | fail | showed "80000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx5_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0irq/m2int_m0irq_scx5_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m0stat/m2int_m0stat_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m0stat/m2int_m0stat_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m2irq/m2int_m2irq_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m2irq/m2int_m2irq_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m2irq/m2int_m2irq_ifw_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m2irq/m2int_m2irq_ifw_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m2irq/m2int_m2irq_late_retrigger_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `m2int_m2irq/m2int_m2irq_late_retrigger_2_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m2stat/m2int_m2stat_1_dmg08_cgb04c_out2.gbc` | fail | showed "30000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m2stat/m2int_m2stat_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `m2int_m3stat/m2int_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m3stat/m2int_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m3stat/scx/late_scx4_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m3stat/scx/late_scx4_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m3stat/scx/m2int_scx2_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m3stat/scx/m2int_scx2_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m3stat/scx/m2int_scx3_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m3stat/scx/m2int_scx3_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `m2int_m3stat/scx/m2int_scx5_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m2int_m3stat/scx/m2int_scx5_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lcdoff_statirqen_if_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycflag_statwirq_1_dmg08_out2.gb` | pass |  |  |
| `miscmstatirq/lycflag_statwirq_2_dmg08_out2.gb` | pass |  |  |
| `miscmstatirq/lycflag_statwirq_3_dmg08_out2.gb` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycflag_statwirq_4_dmg08_out0.gb` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_00_00_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_00_40_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_00_bf_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_00_ff_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_40_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_40_40_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_40_bf_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_40_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_bf_00_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_bf_40_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_bf_bf_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_bf_ff_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycstatwirq_trigger_ff_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ff_40_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ff_bf_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ff_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ly00_10_50_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ly00_10_50_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ly94_00_50_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ly94_10_40_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_ly94_10_50_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_3_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_4_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_5_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_6_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_7_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_8_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_early_ly44_lyc44_08_40_9_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_late_ly44_lyc44_08_40_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_late_ly44_lyc44_08_40_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_late_ly44_lyc44_08_40_3_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_late_ly44_lyc44_08_40_4_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_00_40_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_00_48_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_08_40_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_08_48_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_08_ff_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_b7_40_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_b7_f7_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_bf_40_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycstatwirq_trigger_m0_ly44_lyc44_bf_ff_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_1_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_2_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_3_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_4_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_5_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_6_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_7_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_8_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_early_ly44_9_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_3_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_4_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_lyc45_1_dmg08_cgb04c_outE2.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_lyc45_2_dmg08_cgb04c_outE2.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_lyc45_3_dmg08_cgb04c_outE2.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_lyc45_4_dmg08_cgb04c_outE2.gbc` | fail | showed "E0000000000000000000", expected "E2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/lycwirq_trigger_m0_late_ly44_lyc45_5_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_1_dmg08_out2.gb` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_2_dmg08_out0.gb` | pass |  |  |
| `miscmstatirq/m0statwirq_3_dmg08_out0.gb` | pass |  |  |
| `miscmstatirq/m0statwirq_4_dmg08_out2.gb` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_scx2_1_dmg08_out0.gb` | pass |  |  |
| `miscmstatirq/m0statwirq_scx2_2_dmg08_out2.gb` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_scx3_1_dmg08_out0.gb` | pass |  |  |
| `miscmstatirq/m0statwirq_scx3_2_dmg08_out2.gb` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_scx5_1_dmg08_out0.gb` | pass |  |  |
| `miscmstatirq/m0statwirq_scx5_2_dmg08_out2.gb` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_00_00_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_00_08_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_00_f7_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_00_ff_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_08_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_08_08_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_08_f7_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_08_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_f7_00_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_f7_08_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_f7_f7_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_f7_ff_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m0statwirq_trigger_ff_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_ff_08_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_ff_f7_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_ff_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_ly44_lyc44_00_08_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_ly44_lyc44_40_08_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/m0statwirq_trigger_ly44_lyc44_40_48_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_1_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_3_dmg08_out2.gb` | pass |  |  |
| `miscmstatirq/m1statwirq_4_dmg08_out0.gb` | fail | showed "20000000000000000000", expected "0" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_00_00_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_00_10_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_00_ef_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_00_ff_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_10_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_10_10_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_10_ef_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_10_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ef_00_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_ef_10_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_ef_ef_dmg08_out2_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_ef_ff_dmg08_out2_cgb04c_out2.gbc` | fail | showed "00000000000000000000", expected "2" | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `miscmstatirq/m1statwirq_trigger_ff_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ff_10_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ff_ef_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ff_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ly94_lyc94_00_10_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ly94_lyc94_00_50_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ly94_lyc94_40_10_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ly94_lyc94_40_50_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ly94_lyc94_40_50_2_dmg08_outE0_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ly94_lyc94_40_50_3_dmg08_cgb04c_outE2.gbc` | pass |  |  |
| `miscmstatirq/m1statwirq_trigger_ly94_lyc94_40_50_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `miscmstatirq/m2disable_dmg08_cgb_dmg08_out0.gb` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_00_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_00_20_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_00_df_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_00_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_20_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_20_20_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_20_df_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_20_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_df_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_df_20_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_df_df_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_df_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_ff_00_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_ff_20_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_ff_df_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `miscmstatirq/m2statwirq_trigger_ff_ff_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/10spritesprline_postread_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/10spritesprline_postread_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/midread_1_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oam_access/midread_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oam_access/midread_3_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oam_access/midwrite_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/midwrite_2_dmg08_out1_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/midwrite_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/postread_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/postread_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/postread_scx2_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/postread_scx2_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/postread_scx3_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/postread_scx3_2_dmg08_xout1_cgb04c_out0.gbc` | not read | no DMG result the harness reads in the name |  |
| `oam_access/postread_scx3_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/postread_scx5_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/postread_scx5_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oam_access/postwrite_1_dmg08_cgb04c_out0.gbc` | fail | showed "10000000000000000000", expected "0" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/postwrite_2_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `oam_access/postwrite_2_scx3_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `oam_access/preread_1_dmg08_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "0" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/preread_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oam_access/prewrite_1_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `oam_access/prewrite_2_dmg08_out1_cgb04c_out0.gbc` | fail | showed "00000000000000000000", expected "1" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam_access/prewrite_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oamdma/late_sp00x_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oamdma/late_sp00x_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/late_sp00y_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/late_sp00y_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/late_sp01x_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oamdma/late_sp01x_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/late_sp01y_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/late_sp01y_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/late_sp02x_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oamdma/late_sp02x_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/late_sp02y_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/late_sp02y_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/late_sp39x_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `oamdma/late_sp39x_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/late_sp39y_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/late_sp39y_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_busydelay_1_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_late_halt_stat_1_dmg08_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "0" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_late_halt_stat_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busycallAFFF_dmg08_cgb04c_outFF8F.gbc` | fail | showed "03040000000000000000", expected "FF8F" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busyint0002_dmg08_cgb04c_outFF941234.gbc` | fail | showed "76871234000000000000", expected "FF941234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypop7FFF_dmg08_cgb04c_out657665AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypop9FFF_2_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypop9FFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypopBFFF_2_dmg08_out65766576_cgb04c_out657665AA.gbc` | fail | showed "6576FFAA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypopBFFF_dmg08_out65766576_cgb04c_out657665AA.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypopDFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypopEFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypopFDFF_dmg08_out657665FF_cgb04c_out657655FF.gbc` | fail | showed "657600FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_src0000_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_src0000_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_src0000_busypopFFFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypush0001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "6576AA34000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypush8001_dmg08_cgb04c_out65AA1255.gbc` | fail | showed "65761255000000000000", expected "65AA1255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushA001_2_dmg08_cgb04c_out5576AAFF.gbc` | fail | showed "6576AAFF000000000000", expected "5576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushA001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "6576AA55000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushC001_2_dmg08_out55AAFF34_cgb04c_out65AAFF55.gbc` | fail | showed "6576FF55000000000000", expected "55AAFF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushC001_dmg08_out55AA1234_cgb04c_out65AA1255.gbc` | fail | showed "6576AA55000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushE001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "65761255000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushF001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "6576AA34000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushFE01_dmg08_out65AA1298_cgb04c_out6576AA98.gbc` | fail | showed "65761298000000000000", expected "65AA1298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_src0000_busyread0000_1_dmg08_cgb04c_out4.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyread0000_2_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyread0000_3_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyread0000_4_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyread8000_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyreadA000_1_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyreadA000_2_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyreadC000_1_dmg08_out5_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyreadC000_2_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyreadFE00_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyreadFE00_2_dmg08_cgb04c_out2.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyreadFF4B_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_busyrst0002_dmg08_cgb04c_outFF8DFA9E.gbc` | fail | showed "7687FA9E000000000000", expected "FF8DFA9E" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src0000_rombankchange_1_dmg08_cgb04c_out4.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_rombankchange_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_srambankchange_1_dmg08_cgb04c_out4.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src0000_srambankchange_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src7F00_busypop7FFF_dmg08_cgb04c_out657665AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypop9FFF_2_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypop9FFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypopBFFF_2_dmg08_out65766576_cgb04c_out657665AA.gbc` | fail | showed "6576FF00000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypopBFFF_dmg08_out65766576_cgb04c_out657665AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypopDFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypopEFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypopFDFF_dmg08_out657665FF_cgb04c_out657655FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_src7F00_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_src7F00_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_src7F00_busypopFFFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypush0001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "6576AA34000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypush8001_dmg08_cgb04c_out65AA1255.gbc` | fail | showed "65761255000000000000", expected "65AA1255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushA001_2_dmg08_cgb04c_out5576AAFF.gbc` | fail | showed "6576AAFF000000000000", expected "5576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushA001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "6576AA55000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushC001_2_dmg08_out55AAFF34_cgb04c_out65AAFF55.gbc` | fail | showed "6576FF34000000000000", expected "55AAFF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushC001_dmg08_out55AA1234_cgb04c_out65AA1255.gbc` | fail | showed "6576AA34000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushE001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "6576AA34000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushF001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "65761255000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushFE01_dmg08_out65AA1298_cgb04c_out6576AA98.gbc` | fail | showed "6576AA98000000000000", expected "65AA1298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src7F00_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypop7FFF_dmg08_out65765576_cgb04c_out65005576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypop9FFF_2_dmg08_out657665FF_cgb04c_out007665FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypop9FFF_dmg08_out657665AA_cgb04c_out007665AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypopBFFF_2_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopBFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopDFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopEFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopFDFF_dmg08_cgb04c_out657655FF.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypopFFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypush0001_dmg08_cgb04c_out6576AA34.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypush8001_dmg08_out55761234_cgb04c_out00761234.gbc` | fail | showed "65761255000000000000", expected "55761234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypushA001_2_dmg08_out65AA12FF_cgb04c_out650012FF.gbc` | fail | showed "6576AAFF000000000000", expected "65AA12FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypushA001_dmg08_out65AA1255_cgb04c_out65001255.gbc` | fail | showed "6576AA55000000000000", expected "65AA1255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypushC001_2_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypushC001_dmg08_cgb04c_out6576AA55.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypushE001_dmg08_cgb04c_out6576AA55.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypushF001_dmg08_cgb04c_out6576AA55.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypushFE01_dmg08_cgb04c_out6576AA98.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_src8000_busyread0000_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_busyread8000_1_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_busyread8000_2_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_busyreadA000_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_busyreadC000_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_busywrite8000_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_srcchange0000_busyinc_dmg08_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "0" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src8000_srcchange0000_busyread0000_1_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_srcchange0000_busyread0000_2_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src8000_srcchangeC000_busyread8000_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_src9F00_busypop7FFF_dmg08_out65765576_cgb04c_out65005576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypop9FFF_2_dmg08_out657665FF_cgb04c_out007665FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypop9FFF_dmg08_out657665AA_cgb04c_out007665AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypopBFFF_2_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopBFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopDFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopEFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopFDFF_dmg08_cgb04c_out657655FF.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypopFFFF_dmg08_cgb04c_out657655AA.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypush0001_dmg08_cgb04c_out6576AA34.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypush8001_dmg08_out55761234_cgb04c_out00761234.gbc` | fail | showed "65761255000000000000", expected "55761234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypushA001_2_dmg08_out65AA12FF_cgb04c_out650012FF.gbc` | fail | showed "6576AAFF000000000000", expected "65AA12FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypushA001_dmg08_out65AA1255_cgb04c_out65001255.gbc` | fail | showed "6576AA55000000000000", expected "65AA1255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypushC001_2_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypushC001_dmg08_cgb04c_out6576AA55.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypushE001_dmg08_cgb04c_out6576AA55.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypushF001_dmg08_cgb04c_out6576AA55.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypushFE01_dmg08_cgb04c_out6576AA98.gbc` | pass |  |  |
| `oamdma/oamdma_src9F00_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_src9F00_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcA000_busypop7FFF_dmg08_cgb04c_out657665AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypop9FFF_2_dmg08_cgb04c_outFFFF55FF.gbc` | pass |  |  |
| `oamdma/oamdma_srcA000_busypop9FFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypopBFFF_2_dmg08_outFFFFFFFF_cgb04c_outFFFFFFAA.gbc` | fail | showed "FFFFFFAA000000000000", expected "FFFFFFFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypopBFFF_dmg08_out65766576_cgb04c_out657665AA.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypopDFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypopEFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypopFDFF_dmg08_out657665FF_cgb04c_out657655FF.gbc` | fail | showed "657600FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcA000_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcA000_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcA000_busypopFFFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypush0001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "65FFAA34000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypush8001_dmg08_cgb04c_out65AA1255.gbc` | fail | showed "65761255000000000000", expected "65AA1255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushA001_2_dmg08_cgb04c_out55FFAAFF.gbc` | fail | showed "FFFFAAFF000000000000", expected "55FFAAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushA001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "6576AA55000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushC001_2_dmg08_out55AAFF34_cgb04c_outFFAAFF55.gbc` | fail | showed "FFFFFF55000000000000", expected "55AAFF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushC001_dmg08_out55AA1234_cgb04c_out65AA1255.gbc` | fail | showed "6576AA55000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushE001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "65761255000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushF001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "6576AA34000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushFE01_dmg08_out65AA1298_cgb04c_out6576AA98.gbc` | fail | showed "65761298000000000000", expected "65AA1298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcA000_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcA000_busyread0000_1_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcA000_busyread0000_2_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcA000_busyreadC000_1_dmg08_out5_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcA000_busyreadC000_2_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcA000_busywrite4000_dmg08_cgb04c_out2.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcA000_srambankchange_1_dmg08_cgb04c_out4.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcA000_srambankchange_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcBF00_busypop7FFF_dmg08_cgb04c_out657665AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypop9FFF_2_dmg08_cgb04c_outFFFF55FF.gbc` | pass |  |  |
| `oamdma/oamdma_srcBF00_busypop9FFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypopBFFF_2_dmg08_outFFFFFFFF_cgb04c_outFFFFFFAA.gbc` | fail | showed "FFFFFF00000000000000", expected "FFFFFFFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypopBFFF_dmg08_out65766576_cgb04c_out657665AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypopDFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypopEFFF_dmg08_out65766576_cgb04c_out657655AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypopFDFF_dmg08_out657665FF_cgb04c_out657655FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcBF00_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcBF00_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcBF00_busypopFFFF_dmg08_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypush0001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "65FFAA34000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypush8001_dmg08_cgb04c_out65AA1255.gbc` | fail | showed "65761255000000000000", expected "65AA1255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushA001_2_dmg08_cgb04c_out55FFAAFF.gbc` | fail | showed "FFFFAAFF000000000000", expected "55FFAAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushA001_dmg08_cgb04c_out5576AA34.gbc` | fail | showed "6576AA55000000000000", expected "5576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushC001_2_dmg08_out55AAFF34_cgb04c_outFFAAFF55.gbc` | fail | showed "FFFFFF34000000000000", expected "55AAFF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushC001_dmg08_out55AA1234_cgb04c_out65AA1255.gbc` | fail | showed "6576AA34000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushE001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "6576AA34000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushF001_dmg08_out55AA1234_cgb04c_out6576AA55.gbc` | fail | showed "65761255000000000000", expected "55AA1234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushFE01_dmg08_out65AA1298_cgb04c_out6576AA98.gbc` | fail | showed "6576AA98000000000000", expected "65AA1298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcBF00_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcC000_busypop7FFF_dmg08_out657665AA_cgb04c_out657655AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypop9FFF_2_dmg08_out65765576_cgb04c_out657655FF.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypop9FFF_dmg08_out65765576_cgb04c_out657655AA.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypopBFFF_2_dmg08_out65766576_cgb04c_out6576FF76.gbc` | fail | showed "6576FFAA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypopBFFF_dmg08_out65766576_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypopDFFF_dmg08_cgb04c_out65766576.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypopEFFF_dmg08_cgb04c_out65766576.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypopFDFF_dmg08_cgb04c_out657665FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcC000_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcC000_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcC000_busypopFFFF_dmg08_out65765576_cgb04c_out657655AA.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypush0001_dmg08_out4576AA34_cgb04c_out6576AA34.gbc` | fail | showed "6576AA34000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypush8001_dmg08_out65221255_cgb04c_out65761255.gbc` | fail | showed "65761255000000000000", expected "65221255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushA001_2_dmg08_out4576AAFF_cgb04c_out6576AAFF.gbc` | fail | showed "6576AAFF000000000000", expected "4576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushA001_dmg08_out4576AA34_cgb04c_out6576AA55.gbc` | fail | showed "6576AA55000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushC001_2_dmg08_out4522FF34_cgb04c_out6576FF34.gbc` | fail | showed "6576FF55000000000000", expected "4522FF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushC001_dmg08_out45221234_cgb04c_out6576AA34.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushE001_dmg08_out45221234_cgb04c_out65761234.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushF001_dmg08_out45221234_cgb04c_out65761234.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushFE01_dmg08_out65221298_cgb04c_out65761298.gbc` | fail | showed "6576AA98000000000000", expected "65221298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcC000_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcC000_busyreadA000_1_dmg08_out5_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcC000_busyreadA000_2_dmg08_cgb04c_out1.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcC000_srambankchange_1_dmg08_out4_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcC000_srambankchange_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcDF00_busypop7FFF_dmg08_out657665AA_cgb04c_out657655AA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypop9FFF_2_dmg08_out65765576_cgb04c_out657655FF.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypop9FFF_dmg08_out65765576_cgb04c_out657655AA.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypopBFFF_2_dmg08_out65766576_cgb04c_out6576FF76.gbc` | fail | showed "6576FFAA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypopBFFF_dmg08_out65766576_cgb04c_out65765576.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypopDFFF_dmg08_cgb04c_out65766576.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypopEFFF_dmg08_cgb04c_out65766576.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypopFDFF_dmg08_cgb04c_out657665FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypopFE9F_dmg08_cgb04c_out6576FFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcDF00_busypopFEFF_dmg08_cgb04c_out6576FFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcDF00_busypopFF7F_dmg08_cgb04c_out6576FFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcDF00_busypopFFFF_dmg08_out65765576_cgb04c_out657655AA.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypush0001_dmg08_out4576AA34_cgb04c_out6576AA34.gbc` | fail | showed "6576AA34000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypush8001_dmg08_out65221255_cgb04c_out65761255.gbc` | fail | showed "65761255000000000000", expected "65221255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushA001_2_dmg08_out4576AAFF_cgb04c_out6576AAFF.gbc` | fail | showed "6576AAFF000000000000", expected "4576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushA001_dmg08_out4576AA34_cgb04c_out6576AA55.gbc` | fail | showed "6576AA55000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushC001_2_dmg08_out4522FF34_cgb04c_out6576FF34.gbc` | fail | showed "6576FF55000000000000", expected "4522FF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushC001_dmg08_out45221234_cgb04c_out6576AA34.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushE001_dmg08_out45221234_cgb04c_out65761234.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushF001_dmg08_out45221234_cgb04c_out65761234.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushFE01_dmg08_out65221298_cgb04c_out65761298.gbc` | fail | showed "6576AA98000000000000", expected "65221298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushFEA1_dmg08_out65768700_cgb04c_out65768734.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushFF01_dmg08_out657600DF_cgb04c_out657612DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcDF00_busypushFF81_dmg08_cgb04c_out6576FF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcDF00_readFE00_dmg08_cgb04c_out2.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcE000_busypop7FFF_dmg08_out657665AA_cgb04c_outFFFFFFAA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypop9FFF_2_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypop9FFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypopBFFF_2_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "6576FFAA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypopBFFF_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypopDFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypopEFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypopFDFF_dmg08_out657665FF_cgb04c_outFFFF55FF.gbc` | fail | showed "657600FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypopFE9F_dmg08_out6576FFFF_cgb04c_outFFFFFFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcE000_busypopFEFF_dmg08_out6576FFEF_cgb04c_outFFFFFFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcE000_busypopFF7F_dmg08_out6576FFAA_cgb04c_outFFFFFFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcE000_busypopFFFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypush0001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA34000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypush8001_dmg08_out65221255_cgb04c_outFFAA1255.gbc` | fail | showed "65761255000000000000", expected "65221255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushA001_2_dmg08_out4576AAFF_cgb04c_out55FFAAFF.gbc` | fail | showed "6576AAFF000000000000", expected "4576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushA001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA55000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushC001_2_dmg08_out4522FF34_cgb04c_outFFAAFF55.gbc` | fail | showed "6576FF55000000000000", expected "4522FF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushC001_dmg08_out45221234_cgb04c_outFFAA1255.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushE001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "65761255000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushF001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushFE01_dmg08_out65221298_cgb04c_outFFFFAAFF.gbc` | fail | showed "65761298000000000000", expected "65221298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushFEA1_dmg08_out65768700_cgb04c_outFFFFFF34.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushFF01_dmg08_out657600DF_cgb04c_outFFFF12DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcE000_busypushFF81_dmg08_out6576FF55_cgb04c_outFFFFFF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcE000_readFE00_dmg08_out2_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcEF00_busypop7FFF_dmg08_out657665AA_cgb04c_outFFFFFFAA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypop9FFF_2_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypop9FFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypopBFFF_2_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "6576FFAA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypopBFFF_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "657655AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypopDFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypopEFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypopFDFF_dmg08_out657665FF_cgb04c_outFFFF55FF.gbc` | fail | showed "657600FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypopFE9F_dmg08_out6576FFFF_cgb04c_outFFFFFFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcEF00_busypopFEFF_dmg08_out6576FFEF_cgb04c_outFFFFFFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcEF00_busypopFF7F_dmg08_out6576FFAA_cgb04c_outFFFFFFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcEF00_busypopFFFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypush0001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA34000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypush8001_dmg08_out65221255_cgb04c_outFFAA1255.gbc` | fail | showed "65761255000000000000", expected "65221255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushA001_2_dmg08_out4576AAFF_cgb04c_out55FFAAFF.gbc` | fail | showed "6576AAFF000000000000", expected "4576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushA001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA55000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushC001_2_dmg08_out4522FF34_cgb04c_outFFAAFF55.gbc` | fail | showed "6576FF55000000000000", expected "4522FF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushC001_dmg08_out45221234_cgb04c_outFFAA1255.gbc` | fail | showed "6576AA55000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushE001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "65761255000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushF001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushFE01_dmg08_out65221298_cgb04c_outFFFFAAFF.gbc` | fail | showed "65761298000000000000", expected "65221298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushFEA1_dmg08_out65768700_cgb04c_outFFFFFF34.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushFF01_dmg08_out657600DF_cgb04c_outFFFF12DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcEF00_busypushFF81_dmg08_out6576FF55_cgb04c_outFFFFFF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcF000_busypop7FFF_dmg08_out657665AA_cgb04c_outFFFFFFAA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypop9FFF_2_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypop9FFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypopBFFF_2_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "6576FF00000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypopBFFF_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypopDFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypopEFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypopFDFF_dmg08_out657665FF_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypopFE9F_dmg08_out6576FFFF_cgb04c_outFFFFFFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcF000_busypopFEFF_dmg08_out6576FFEF_cgb04c_outFFFFFFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcF000_busypopFF7F_dmg08_out6576FFAA_cgb04c_outFFFFFFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcF000_busypopFFFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypush0001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA34000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypush8001_dmg08_out65221255_cgb04c_outFFAA1255.gbc` | fail | showed "65761255000000000000", expected "65221255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushA001_2_dmg08_out4576AAFF_cgb04c_out55FFAAFF.gbc` | fail | showed "6576AAFF000000000000", expected "4576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushA001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA55000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushC001_2_dmg08_out4522FF34_cgb04c_outFFAAFF55.gbc` | fail | showed "6576FF34000000000000", expected "4522FF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushC001_dmg08_out45221234_cgb04c_outFFAA1255.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushE001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushF001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "65761255000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushFE01_dmg08_out65221298_cgb04c_outFFFFAAFF.gbc` | fail | showed "6576AA98000000000000", expected "65221298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushFEA1_dmg08_out65768700_cgb04c_outFFFFFF34.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushFF01_dmg08_out657600DF_cgb04c_outFFFF12DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busypushFF81_dmg08_out6576FF55_cgb04c_outFFFFFF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcF000_busyread0000_1_dmg08_out9_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "9" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busyread0000_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oamdma/oamdma_srcF000_busyread8000_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oamdma/oamdma_srcF000_busyreadA000_dmg08_out6_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "6" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcF000_busyreadC000_dmg08_out6_cgb_xoutblank.gbc` | fail | showed "30000000000000000000", expected "6" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFD00_readFE00_dmg08_out2_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcFE00_busypop7FFF_dmg08_out657665AA_cgb04c_outFFFFFFAA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypop9FFF_2_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypop9FFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypopBFFF_2_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "6576FF00000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypopBFFF_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypopDFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypopEFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypopFDFF_dmg08_out657665FF_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypopFE9F_dmg08_out6576FFFF_cgb04c_outFFFFFFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcFE00_busypopFEFF_dmg08_out6576FFEF_cgb04c_outFFFFFFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcFE00_busypopFF7F_dmg08_out6576FFAA_cgb04c_outFFFFFFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcFE00_busypopFFFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypush0001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA34000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypush8001_dmg08_out65221255_cgb04c_outFFAA1255.gbc` | fail | showed "65761255000000000000", expected "65221255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushA001_2_dmg08_out4576AAFF_cgb04c_out55FFAAFF.gbc` | fail | showed "6576AAFF000000000000", expected "4576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushA001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA55000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushC001_2_dmg08_out4522FF34_cgb04c_outFFAAFF55.gbc` | fail | showed "6576FF34000000000000", expected "4522FF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushC001_dmg08_out45221234_cgb04c_outFFAA1255.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushE001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushF001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "65761255000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushFE01_dmg08_out65221298_cgb04c_outFFFFAAFF.gbc` | fail | showed "6576AA98000000000000", expected "65221298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushFEA1_dmg08_out65768700_cgb04c_outFFFFFF34.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushFF01_dmg08_out657600DF_cgb04c_outFFFF12DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busypushFF81_dmg08_out6576FF55_cgb04c_outFFFFFF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcFE00_busyread0000_dmg08_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "0" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busyread8000_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oamdma/oamdma_srcFE00_busyreadA000_dmg08_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "0" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_busyreadC000_dmg08_out0_cgb_xoutblank.gbc` | fail | showed "30000000000000000000", expected "0" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFE00_readFE00_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcFF00_busypop7FFF_dmg08_out657665AA_cgb04c_outFFFFFFAA.gbc` | fail | showed "657655AA000000000000", expected "657665AA" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypop9FFF_2_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypop9FFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypopBFFF_2_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "6576FF00000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypopBFFF_dmg08_out65766576_cgb04c_outFFFFFFAA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypopDFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "65765500000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypopEFFF_dmg08_out65766576_cgb04c_outFFFF55AA.gbc` | fail | showed "657600AA000000000000", expected "65766576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypopFDFF_dmg08_out657665FF_cgb04c_outFFFF55FF.gbc` | fail | showed "657655FF000000000000", expected "657665FF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypopFE9F_dmg08_out6576FFFF_cgb04c_outFFFFFFFF.gbc` | pass |  |  |
| `oamdma/oamdma_srcFF00_busypopFEFF_dmg08_out6576FFEF_cgb04c_outFFFFFFEF.gbc` | pass |  |  |
| `oamdma/oamdma_srcFF00_busypopFF7F_dmg08_out6576FFAA_cgb04c_outFFFFFFAA.gbc` | pass |  |  |
| `oamdma/oamdma_srcFF00_busypopFFFF_dmg08_out65765576_cgb04c_outFFFF55FF.gbc` | fail | showed "657655AA000000000000", expected "65765576" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypush0001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA34000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypush8001_dmg08_out65221255_cgb04c_outFFAA1255.gbc` | fail | showed "65761255000000000000", expected "65221255" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushA001_2_dmg08_out4576AAFF_cgb04c_out55FFAAFF.gbc` | fail | showed "6576AAFF000000000000", expected "4576AAFF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushA001_dmg08_out4576AA34_cgb04c_out55FFAA34.gbc` | fail | showed "6576AA55000000000000", expected "4576AA34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushC001_2_dmg08_out4522FF34_cgb04c_outFFAAFF55.gbc` | fail | showed "6576FF34000000000000", expected "4522FF34" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushC001_dmg08_out45221234_cgb04c_outFFAA1255.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushE001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "6576AA34000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushF001_dmg08_out45221234_cgb04c_outFFFFAA55.gbc` | fail | showed "65761255000000000000", expected "45221234" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushFE01_dmg08_out65221298_cgb04c_outFFFFAAFF.gbc` | fail | showed "6576AA98000000000000", expected "65221298" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushFEA1_dmg08_out65768700_cgb04c_outFFFFFF34.gbc` | fail | showed "657687FF000000000000", expected "65768700" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushFF01_dmg08_out657600DF_cgb04c_outFFFF12DF.gbc` | fail | showed "6576FFDF000000000000", expected "657600DF" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busypushFF81_dmg08_out6576FF55_cgb04c_outFFFFFF55.gbc` | pass |  |  |
| `oamdma/oamdma_srcFF00_busyread0000_dmg08_out1_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "1" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busyread8000_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oamdma/oamdma_srcFF00_busyreadA000_dmg08_out1_cgb04c_out0.gbc` | fail | showed "30000000000000000000", expected "1" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busyreadC000_dmg08_out1_cgb_xoutblank.gbc` | fail | showed "30000000000000000000", expected "1" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdma_srcFF00_busyreadFF4B_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `oamdma/oamdma_srcFF00_readFE00_dmg08_out1_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `oamdma/oamdma_srcFF00_readFE45_dmg08_out1_cgb04c_out0.gbc` | pass |  |  |
| `oamdma/oamdmasrc80_halt_lycirq_read8000_dmg08_cgb04c_out81.gbc` | fail | showed "A0000000000000000000", expected "81" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `oamdma/oamdmasrc80_halt_m2irq_read8000_dmg08_cgb04c_out81.gbc` | fail | showed "A0000000000000000000", expected "81" | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `scx_during_m3/scx1_scx0_during_m3_1.gbc` | pass |  |  |
| `scx_during_m3/scx2_scx0_during_m3_1.gbc` | fail | 14104 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx2_scx1_during_m3_1.gbc` | pass |  |  |
| `scx_during_m3/scx_0060c0/scx_during_m3_1.gbc` | fail | 13824 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0060c0/scx_during_m3_2.gbc` | fail | 14960 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0060c0/scx_during_m3_3.gbc` | fail | 13824 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0060c0/scx_during_m3_4.gbc` | fail | 14960 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0060c0/scx_during_m3_5.gbc` | fail | 13824 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0060c0/scx_during_m3_6.gbc` | fail | 14960 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0063c0/scx_during_m3_1.gbc` | fail | 17568 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0063c0/scx_during_m3_2.gbc` | fail | 18249 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0063c0/scx_during_m3_3.gbc` | fail | 13824 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0063c0/scx_during_m3_4.gbc` | fail | 14960 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0063c0/scx_during_m3_5.gbc` | fail | 13824 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0063c0/scx_during_m3_6.gbc` | fail | 14960 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0360c0/scx_during_m3_1.gbc` | fail | 16992 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0360c0/scx_during_m3_2.gbc` | fail | 17712 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0360c0/scx_during_m3_3.gbc` | fail | 18459 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0360c0/scx_during_m3_4.gbc` | fail | 22312 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0360c0/scx_during_m3_5.gbc` | fail | 21168 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0360c0/scx_during_m3_6.gbc` | fail | 21160 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0363c0/scx_during_m3_1.gbc` | fail | 13824 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0363c0/scx_during_m3_2.gbc` | fail | 14963 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0363c0/scx_during_m3_3.gbc` | fail | 14256 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0363c0/scx_during_m3_4.gbc` | fail | 15392 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0363c0/scx_during_m3_5.gbc` | fail | 14256 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0363c0/scx_during_m3_6.gbc` | fail | 15392 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0367c0/scx_during_m3_1.gbc` | fail | 18720 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0367c0/scx_during_m3_2.gbc` | fail | 19292 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0367c0/scx_during_m3_3.gbc` | fail | 19261 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0367c0/scx_during_m3_4.gbc` | fail | 15392 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0367c0/scx_during_m3_5.gbc` | fail | 14256 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0367c0/scx_during_m3_6.gbc` | fail | 15392 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0761c0/scx_during_m3_1.gbc` | fail | 20448 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0761c0/scx_during_m3_2.gbc` | fail | 20736 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0761c0/scx_during_m3_3.gbc` | fail | 21024 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0761c0/scx_during_m3_4.gbc` | fail | 21315 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0761c0/scx_during_m3_5.gbc` | fail | 21744 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_0761c0/scx_during_m3_6.gbc` | fail | 21736 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_during_m3_spx0.gbc` | fail | 15040 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_during_m3_spx1.gbc` | fail | 15040 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_during_m3_spx2.gbc` | fail | 15040 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_m3_extend_1_dmg08_cgb04c_out3.gbc` | fail | showed "03232323232301010101", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scx_during_m3/scx_m3_extend_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `scy/scx3/scy_during_m3_1.gbc` | fail | 22611 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scx3/scy_during_m3_2.gbc` | fail | 21595 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scx3/scy_during_m3_3.gbc` | fail | 20744 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scx3/scy_during_m3_4.gbc` | fail | 19720 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scx3/scy_during_m3_5.gbc` | fail | 18440 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scx3/scy_during_m3_6.gbc` | fail | 17416 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_1.gbc` | fail | 23040 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_2.gbc` | fail | 22024 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_3.gbc` | fail | 20744 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_4.gbc` | fail | 19720 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_5.gbc` | fail | 18440 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_6.gbc` | fail | 17416 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx08_1.gbc` | fail | 18568 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx08_2.gbc` | fail | 17288 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx08_3.gbc` | fail | 16264 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx09_1.gbc` | fail | 18568 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx09_2.gbc` | fail | 17400 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx09_3.gbc` | fail | 16264 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx0A_1.gbc` | fail | 18568 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx0A_2.gbc` | fail | 17400 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx0A_3.gbc` | fail | 16264 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx0B_1.gbc` | fail | 18568 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx0B_2.gbc` | fail | 17288 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `scy/scy_during_m3_spx0B_3.gbc` | fail | 16264 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `serial/div_write_start_wait_read_if_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/div_write_start_wait_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/nopx1_div_write_start_wait_read_if_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/nopx1_div_write_start_wait_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/nopx1_start83_wait_read_if_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `serial/nopx1_start83_wait_read_if_2_dmg08_outE0_cgb04c_outE8.gbc` | refused | gameboy color currently unsupported |  |
| `serial/nopx1_start_wait_read_if_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/nopx1_start_wait_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/nopx2_start83_wait_read_if_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `serial/nopx2_start83_wait_read_if_2_dmg08_outE0_cgb04c_outE8.gbc` | refused | gameboy color currently unsupported |  |
| `serial/nopx2_start_wait_read_if_1_dmg08_cgb04c_outE0.gbc` | fail | showed "E8000000000000000000", expected "E0" | [#132](https://github.com/Lorithan/gameboy-emu/issues/132) |
| `serial/nopx2_start_wait_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_late_div_write_wait_read_if_1a_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_late_div_write_wait_read_if_1b_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_late_div_write_wait_read_if_2a_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_late_div_write_wait_read_if_2b_dmg08_cgb04c_outE8.gbc` | fail | showed "E0000000000000000000", expected "E8" | [#132](https://github.com/Lorithan/gameboy-emu/issues/132) |
| `serial/start_late_div_write_wait_read_if_3a_dmg08_cgb04c_outE0.gbc` | fail | showed "E8000000000000000000", expected "E0" | [#132](https://github.com/Lorithan/gameboy-emu/issues/132) |
| `serial/start_late_div_write_wait_read_if_3b_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_late_div_write_wait_read_if_4_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_wait_clear_if_read_if_1_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_wait_clear_if_read_if_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_wait_read_if_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_wait_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_wait_read_sb_1_dmg08_cgb04c_out7F.gbc` | pass |  |  |
| `serial/start_wait_read_sb_2_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `serial/start_wait_read_sc_1_dmg08_outFF_cgb04c_outFD.gbc` | pass |  |  |
| `serial/start_wait_read_sc_2_dmg08_out7F_cgb04c_out7D.gbc` | pass |  |  |
| `serial/start_wait_restart_read_if_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_wait_restart_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_wait_sc80_read_if_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_wait_sc80_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_wait_stop_read_if_1_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_wait_stop_read_if_2_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_wait_trigger_int8_read_if_1_dmg08_cgb04c_outE8.gbc` | pass |  |  |
| `serial/start_wait_trigger_int8_read_if_2_dmg08_outE8_cgb04c_outE0.gbc` | pass |  |  |
| `serial/start_wait_trigger_int8_read_if_3_dmg08_cgb04c_outE0.gbc` | fail | showed "E8000000000000000000", expected "E0" | [#132](https://github.com/Lorithan/gameboy-emu/issues/132) |
| `speedchange/key1_set_dmg08_outFF_cgb04c_out7F.gbc` | pass |  |  |
| `speedchange/key1_set_unset_dmg08_outFF_cgb04c_out7E.gbc` | pass |  |  |
| `sprites/10spritesPrLine_10xposA6_m0irq_1_dmg08_cgb04c_out0.gbc` | fail | showed "20000000000000000000", expected "0" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/10spritesPrLine_10xposA6_m0irq_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `sprites/10spritesPrLine_10xposA7_m0irq_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/10spritesPrLine_10xposA7_m0irq_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `sprites/10spritesPrLine_10xposA7_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/10spritesPrLine_10xposA7_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/10spritesPrLine_1xpos0_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/10spritesPrLine_1xpos0_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/10spritesPrLine_1xposA8_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/10spritesPrLine_1xposA8_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/10spritesPrLine_m2stat_1_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `sprites/10spritesPrLine_m2stat_2_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `sprites/10spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/10spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/10spritesprline_m0stat_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/10spritesprline_m0stat_2_dmg08_cgb04c_out2.gbc` | pass |  |  |
| `sprites/1spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/1spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/1spritesPrLine_offset7_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/1spritesPrLine_offset7_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/1spritesPrLine_scx1_offset7_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/1spritesPrLine_scx1_offset7_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/1spritesPrLine_xpos01_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/1spritesPrLine_xpos01_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/1spritesPrLine_xpos01_scx4_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/1spritesPrLine_xpos01_scx4_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/1spritesPrLine_xpos07_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/1spritesPrLine_xpos07_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/1spritesPrLine_xpos09_scx4_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/1spritesPrLine_xpos09_scx4_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/2spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/2spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/3spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/3spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/4spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/4spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/5spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/5spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/6spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/6spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/7spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/7spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/8spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/8spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/9spritesPrLine_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/9spritesPrLine_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_disable_1_dmg08_out0.gb` | pass |  |  |
| `sprites/late_disable_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange2_sp00_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange2_sp00_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange2_sp01_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange2_sp01_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange2_sp02_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange2_sp02_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange2_sp39_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange2_sp39_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange_2_dmg08_out0_cgb04c_out3.gbc` | pass |  |  |
| `sprites/late_sizechange_3_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange_sp00_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange_sp00_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange_sp00_3_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange_sp00_4_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange_sp01_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange_sp01_2_dmg08_out0_cgb04c_out3.gbc` | pass |  |  |
| `sprites/late_sizechange_sp01_3_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange_sp02_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange_sp02_2_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/late_sizechange_sp39_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/late_sizechange_sp39_2_dmg08_out0_cgb04c_out3.gbc` | pass |  |  |
| `sprites/late_sizechange_sp39_3_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/mix_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/mix_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `sprites/sprite_late_disable_spx18_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_disable_spx18_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_disable_spx19_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_disable_spx19_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_disable_spx1A_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_disable_spx1A_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_disable_spx1B_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_disable_spx1B_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_enable_spx18_1_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_enable_spx18_2_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_enable_spx19_1_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_enable_spx19_2_dmg08_xout0.gb` | not read | no DMG result the harness reads in the name |  |
| `sprites/sprite_late_enable_spx1A_1_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_enable_spx1A_2_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_enable_spx1B_1_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_enable_spx1B_2_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_late_disable_spx18_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_late_disable_spx18_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_late_disable_spx19_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_late_disable_spx19_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_late_disable_spx1A_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_late_disable_spx1A_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprites/sprite_late_late_disable_spx1B_1_dmg08_out0.gb` | pass |  |  |
| `sprites/sprite_late_late_disable_spx1B_2_dmg08_out3.gb` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `tima/tc00_1stopstart_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_ff_tma_3_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_offset1_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_offset1_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_offset1_ff_tma_3_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_offset2_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_offset2_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_1stopstart_offset2_ff_tma_3_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_div_write_start_1_dmg08_cgb04c_outF0.gbc` | pass |  |  |
| `tima/tc00_div_write_start_2_dmg08_cgb04c_outF1.gbc` | pass |  |  |
| `tima/tc00_fe_ff_1_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_fe_ff_2_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_ff_tma_3_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_irq_ifw_1_dmg08_cgb04c_outE4.gbc` | pass |  |  |
| `tima/tc00_irq_ifw_2_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `tima/tc00_irq_late_retrigger_1_dmg08_cgb04c_outE4.gbc` | pass |  |  |
| `tima/tc00_irq_late_retrigger_2_dmg08_outE4_cgb04c_outE0.gbc` | pass |  |  |
| `tima/tc00_irq_late_retrigger_3_dmg08_cgb04c_outE0.gbc` | fail | showed "E4000000000000000000", expected "E0" | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `tima/tc00_late_div_write_1a_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_div_write_1b_dmg08_cgb04c_out00.gbc` | pass |  |  |
| `tima/tc00_late_div_write_2a_dmg08_cgb04c_outFE.gbc` | pass |  |  |
| `tima/tc00_late_div_write_2b_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_div_write_3a_dmg08_cgb04c_outFE.gbc` | pass |  |  |
| `tima/tc00_late_div_write_3b_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_div_write_4a_dmg08_cgb04c_outFE.gbc` | pass |  |  |
| `tima/tc00_late_div_write_4b_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_div_write_if_1a_dmg08_cgb04c_outE0.gbc` | pass |  |  |
| `tima/tc00_late_div_write_if_1b_dmg08_cgb04c_outE4.gbc` | pass |  |  |
| `tima/tc00_late_div_write_if_2_dmg08_cgb04c_outE4.gbc` | pass |  |  |
| `tima/tc00_late_stop_inc_1_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_late_stop_inc_2_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_late_stop_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_late_stop_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_late_stop_of_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_late_stop_of_2_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_late_tc01_1_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_tc01_2_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_tc01_3_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_tc01_4_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_tc01_5_dmg08_cgb04c_out00.gbc` | pass |  |  |
| `tima/tc00_late_tc01_6_dmg08_cgb04c_outFE.gbc` | pass |  |  |
| `tima/tc00_late_tc01_7_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_late_tc01_8_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc00_nop_div_write_start_1_dmg08_cgb04c_outF0.gbc` | pass |  |  |
| `tima/tc00_nop_div_write_start_2_dmg08_cgb04c_outF1.gbc` | pass |  |  |
| `tima/tc00_start_3_dmg08_outF0.gbc` | pass |  |  |
| `tima/tc00_start_4_dmg08_outF1.gbc` | pass |  |  |
| `tima/tc00_tc01_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_tc01_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_tc01_ff_tma_3_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_tc01_late_tc00_of_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc00_tc01_late_tc00_of_2_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_ff_tma_3_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset1_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset1_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset1_ff_tma_3_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset1_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset1_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset2_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset2_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset2_ff_tma_3_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset2_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset2_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset3_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset3_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset3_ff_tma_3_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset3_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_1stopstart_offset3_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_div_write_start_1_dmg08_cgb04c_outF1.gbc` | pass |  |  |
| `tima/tc01_div_write_start_2_dmg08_cgb04c_outF2.gbc` | pass |  |  |
| `tima/tc01_fe_ff_1_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_fe_ff_2_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_ff_tma_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_ff_tma_2_dmg08_cgb04c_out00.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_ff_tma_3_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_div_write_1a_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc01_late_div_write_1b_dmg08_cgb04c_out00.gbc` | pass |  |  |
| `tima/tc01_late_div_write_2a_dmg08_cgb04c_outFE.gbc` | pass |  |  |
| `tima/tc01_late_div_write_2b_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc01_late_div_write_3a_dmg08_cgb04c_outFE.gbc` | pass |  |  |
| `tima/tc01_late_div_write_3b_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc01_late_div_write_4a_dmg08_cgb04c_outFE.gbc` | pass |  |  |
| `tima/tc01_late_div_write_4b_dmg08_cgb04c_outFF.gbc` | pass |  |  |
| `tima/tc01_late_stop_inc_1_dmg08_cgb04c_outFD.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_stop_inc_2_dmg08_cgb04c_outFE.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_stop_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_stop_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_stop_of_1_dmg08_cgb04c_outFF.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_stop_of_2_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tima_inc_1_dmg08_cgb04c_out11.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tima_inc_2_dmg08_cgb04c_out10.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tima_irq_1_dmg08_cgb04c_outE0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tima_irq_2_dmg08_cgb04c_outE4.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tima_tma_1_dmg08_cgb04c_out11.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tima_tma_2_dmg08_cgb04c_outF1.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tima_tma_3_dmg08_cgb04c_out11.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tma_1_dmg08_cgb04c_out11.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_late_tma_2_dmg08_cgb04c_outF1.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_nop_div_write_start_1_dmg08_cgb04c_outF1.gbc` | pass |  |  |
| `tima/tc01_nop_div_write_start_2_dmg08_cgb04c_outF2.gbc` | pass |  |  |
| `tima/tc01_tma_next_1_dmg08_cgb04c_outF0.gbc` | refused | gameboy color currently unsupported |  |
| `tima/tc01_tma_next_2_dmg08_cgb04c_outF1.gbc` | refused | gameboy color currently unsupported |  |
| `undef_ops/undef_op_d3_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(D3) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_db_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(DB) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_e3_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(E3) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_e4_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(E4) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_eb_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(EB) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_ec_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(EC) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_ed_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(ED) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_f4_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(F4) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_fc_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(FC) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `undef_ops/undef_op_fd_dmg08_cgb04c_out01.gbc` | fail | CPU fault Base(FD) at 0160 | [#131](https://github.com/Lorithan/gameboy-emu/issues/131) |
| `vram_m3/10spritesprline_postread_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `vram_m3/10spritesprline_postread_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vram_m3/postread_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `vram_m3/postread_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vram_m3/postread_scx2_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `vram_m3/postread_scx2_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vram_m3/postread_scx3_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `vram_m3/postread_scx3_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vram_m3/postread_scx5_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `vram_m3/postread_scx5_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vram_m3/preread_1_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vram_m3/preread_2_dmg08_out3_cgb04c_out0.gbc` | pass |  |  |
| `vram_m3/preread_3_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `vram_m3/vramw_m3start_1_dmg08_cgb04c_out1.gbc` | fail | showed "00000000000000000000", expected "1" | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `vram_m3/vramw_m3start_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_1_dmg08_cgb04c_out7.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_2_dmg08_cgb04c_out7.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_4_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_5_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_6_dmg08_cgb04c_out1.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_scx3_1_dmg08_cgb04c_out7.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_scx3_2_dmg08_cgb04c_out7.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_scx3_3_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_scx3_4_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_scx3_5_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `vramw_m3end/vramw_m3end_scx3_6_dmg08_cgb04c_out3.gbc` | pass |  |  |
| `window/arg/late_enable_afterVblank_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_enable_afterVblank_4_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_enable_afterVblank_5_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_scx_late_wy_FFto4_ly4_wx00_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_scx_late_wy_FFto4_ly4_wx00_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_scx_late_wy_FFto4_ly4_wx00_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_scx_late_wy_FFto4_ly4_wx20_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_scx_late_wy_FFto4_ly4_wx20_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_scx_late_wy_FFto4_ly4_wx20_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wx_late_wy_FFto2_ly2_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wx_late_wy_FFto2_ly2_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_10to0_ly1_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_10to0_ly1_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_10to0_ly1_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_10to1_ly1_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_10to1_ly1_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_10to1_ly1_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_1toFF_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_1toFF_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_1toFF_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_2toFF_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_2toFF_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_2toFF_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto0_ly0_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto0_ly0_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto0_ly0_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto0_ly2_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto0_ly2_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto0_ly2_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto1_ly2_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto1_ly2_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto1_ly2_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx2_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx2_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx2_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx3_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx3_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx3_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx5_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx5_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_scx5_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_wx00_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_wx00_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_wx00_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_wx0f_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_wx0f_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/arg/late_wy_FFto2_ly2_wx0f_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_0_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `window/late_disable_1_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx0f_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx0f_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx10_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx10_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx11_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx11_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx12_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx12_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_early_scx03_wx12_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx0f_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx0f_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx0f_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx10_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx10_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx10_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx11_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx11_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx11_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx12_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_late_scx03_wx12_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx2_0_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx2_1_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx2_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx3_0_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx3_1_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx3_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx5_0_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx5_1_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_scx5_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_spx10_wx0f_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_spx10_wx0f_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_wx0f_0_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_wx0f_1_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_disable_wx0f_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_enable_afterVblank_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_enable_afterVblank_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_enable_afterVblank_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx2_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx2_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx2_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx3_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx3_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx3_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx5_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx5_2_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_scx5_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_wx0f_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_reenable_wx0f_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_scx_late_disable_0_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_scx_late_disable_1_dmg08_out3_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_scx_late_disable_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_ff_07_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_ff_07_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_ff_0f_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_ff_0f_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_scx2_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_scx2_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_scx3_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_scx3_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_scx3_3_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_scx5_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_scx5_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_wx03_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_wx03_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_wx0f_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wx_wx0f_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wy_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/late_wy_2_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx00_m3stat_1_dmg08_cgb04c_out3.gbc` | fail | showed "00000000000000000000", expected "3" | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `window/m2int_wx00_m3stat_2_dmg08_cgb04c_out0.gbc` | pass |  |  |
| `window/m2int_wx03_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx03_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx03_scx2_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx03_scx2_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx03_scx3_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx03_scx3_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx03_scx5_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx03_scx5_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_scx2_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_scx2_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_scx3_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_scx3_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_scx5_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx07_scx5_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx17_wxA5_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wx17_wxA5_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA5_m0irq_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA5_m0irq_2_dmg08_cgb04c_out2.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA5_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA5_m3stat_2_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_firstline_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_firstline_m3stat_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_firstline_m3stat_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_m0irq2_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_m0irq2_2_dmg08_cgb04c_out2.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_m0irq_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_m0irq_2_dmg08_cgb04c_out2.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_m3stat_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_m3stat_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_oambusyread_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_oambusyread_2_dmg08_out5_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_oambusyread_3_dmg08_out5_cgb_xout1.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_oambusyread_4_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx2_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx2_m3stat_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx2_m3stat_3_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx2_m3stat_4_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx3_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx3_m3stat_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx3_m3stat_3_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx3_m3stat_4_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx5_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx5_m3stat_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_scx5_m3stat_3_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_spxA7_m0irq_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_spxA7_m0irq_2_dmg08_cgb04c_out2.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_spxA7_m3stat_1_dmg08_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_spxA7_m3stat_2_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_spxA7_m3stat_4_dmg08_out0_cgb04c_out3.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_spxA7_m3stat_5_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_vrambusyread_1_dmg08_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_vrambusyread_2_dmg08_out5_cgb04c_out0.gbc` | refused | gameboy color currently unsupported |  |
| `window/m2int_wxA6_vrambusyread_3_dmg08_cgb04c_out5.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/weon_wx18_weoff_weon_wx80.gbc` | fail | 8380 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `window/on_screen/wx17_weoff_wxA5_weon.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wx17_wxA5.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA5_weoff_at_xposA5.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_3.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_late_we_reenable_1.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_late_we_reenable_2.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_late_we_reenable_3.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_late_we_reenable_4.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_scx7.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_weoff_at_xposA6.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_wy00.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_wy01.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_wy01_weoff_ly02.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_wy01_weoff_ly02_weon_ly60.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_wy01_wxA5_ly02.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_wy01_wxA7_ly02.gbc` | refused | gameboy color currently unsupported |  |
| `window/on_screen/wxA6_wy8F.gbc` | refused | gameboy color currently unsupported |  |

## gbmicrotest

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `000-oam_lock.gb` | not read | never writes FF82, and has no store to it |  |
| `000-write_to_x8000.gb` | not read | never writes FF82, and has no store to it |  |
| `001-vram_unlocked.gb` | not read | never writes FF82, and has no store to it |  |
| `002-vram_locked.gb` | not read | never writes FF82, and has no store to it |  |
| `004-tima_boot_phase.gb` | not read | never writes FF82, and has no store to it |  |
| `004-tima_cycle_timer.gb` | not read | never writes FF82, and has no store to it |  |
| `007-lcd_on_stat.gb` | not read | never writes FF82, and has no store to it |  |
| `400-dma.gb` | fail | FF82 = 00 | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `500-scx-timing.gb` | not read | never writes FF82, and has no store to it |  |
| `800-ppu-latch-scx.gb` | not read | never writes FF82, and has no store to it |  |
| `801-ppu-latch-scy.gb` | not read | never writes FF82, and has no store to it |  |
| `802-ppu-latch-tileselect.gb` | not read | never writes FF82, and has no store to it |  |
| `803-ppu-latch-bgdisplay.gb` | not read | never writes FF82, and has no store to it |  |
| `audio_testbench.gb` | not read | never writes FF82, and has no store to it |  |
| `cpu_bus_1.gb` | not read | never writes FF82, and has no store to it |  |
| `div_inc_timing_a.gb` | pass |  |  |
| `div_inc_timing_b.gb` | pass |  |  |
| `dma_0x1000.gb` | pass |  |  |
| `dma_0x9000.gb` | pass |  |  |
| `dma_0xA000.gb` | pass |  |  |
| `dma_0xC000.gb` | pass |  |  |
| `dma_0xE000.gb` | pass |  |  |
| `dma_basic.gb` | fail | FF82 = 18 | [#128](https://github.com/Lorithan/gameboy-emu/issues/128) |
| `dma_timing_a.gb` | pass |  |  |
| `flood_vram.gb` | not read | never writes FF82, and has no store to it |  |
| `halt_bug.gb` | pass |  |  |
| `halt_op_dupe.gb` | pass |  |  |
| `halt_op_dupe_delay.gb` | fail | FF82 = FF | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `hblank_int_di_timing_a.gb` | pass |  |  |
| `hblank_int_di_timing_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `hblank_int_if_a.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `hblank_int_if_b.gb` | pass |  |  |
| `hblank_int_l0.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `hblank_int_l1.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `hblank_int_l2.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `hblank_int_scx0.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx0_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx0_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx0_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx0_if_d.gb` | pass |  |  |
| `hblank_int_scx1.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx1_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx1_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx1_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx1_if_d.gb` | pass |  |  |
| `hblank_int_scx1_nops_a.gb` | pass |  |  |
| `hblank_int_scx1_nops_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx2.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx2_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx2_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx2_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx2_if_d.gb` | pass |  |  |
| `hblank_int_scx2_nops_a.gb` | pass |  |  |
| `hblank_int_scx2_nops_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx3.gb` | pass |  |  |
| `hblank_int_scx3_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx3_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx3_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx3_if_d.gb` | pass |  |  |
| `hblank_int_scx3_nops_a.gb` | pass |  |  |
| `hblank_int_scx3_nops_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx4.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx4_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx4_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx4_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx4_if_d.gb` | pass |  |  |
| `hblank_int_scx4_nops_a.gb` | pass |  |  |
| `hblank_int_scx4_nops_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx5.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx5_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx5_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx5_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx5_if_d.gb` | pass |  |  |
| `hblank_int_scx5_nops_a.gb` | pass |  |  |
| `hblank_int_scx5_nops_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx6.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx6_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx6_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx6_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx6_if_d.gb` | pass |  |  |
| `hblank_int_scx6_nops_a.gb` | pass |  |  |
| `hblank_int_scx6_nops_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx7.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx7_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx7_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx7_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_int_scx7_if_d.gb` | pass |  |  |
| `hblank_int_scx7_nops_a.gb` | pass |  |  |
| `hblank_int_scx7_nops_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_scx2_if_a.gb` | pass |  |  |
| `hblank_scx3_if_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_scx3_if_b.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_scx3_if_c.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_scx3_if_d.gb` | pass |  |  |
| `hblank_scx3_int_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `hblank_scx3_int_b.gb` | pass |  |  |
| `int_hblank_halt_bug_a.gb` | pass |  |  |
| `int_hblank_halt_bug_b.gb` | pass |  |  |
| `int_hblank_halt_scx0.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_halt_scx1.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_halt_scx2.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_halt_scx3.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_halt_scx4.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_halt_scx5.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_halt_scx6.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_halt_scx7.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx0.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx1.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx2.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx3.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx4.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx5.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx6.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_incs_scx7.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx0.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx1.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx2.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx3.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx4.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx5.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx6.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_hblank_nops_scx7.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `int_lyc_halt.gb` | pass |  |  |
| `int_lyc_incs.gb` | pass |  |  |
| `int_lyc_nops.gb` | pass |  |  |
| `int_oam_halt.gb` | pass |  |  |
| `int_oam_incs.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `int_oam_nops.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `int_timer_halt.gb` | fail | FF82 = FF | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `int_timer_halt_div_a.gb` | pass |  |  |
| `int_timer_halt_div_b.gb` | fail | FF82 = FF | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `int_timer_incs.gb` | pass |  |  |
| `int_timer_nops.gb` | pass |  |  |
| `int_timer_nops_div_a.gb` | pass |  |  |
| `int_timer_nops_div_b.gb` | pass |  |  |
| `int_vblank1_halt.gb` | pass |  |  |
| `int_vblank1_incs.gb` | pass |  |  |
| `int_vblank1_nops.gb` | pass |  |  |
| `int_vblank2_halt.gb` | pass |  |  |
| `int_vblank2_incs.gb` | pass |  |  |
| `int_vblank2_nops.gb` | pass |  |  |
| `is_if_set_during_ime0.gb` | pass |  |  |
| `lcdon_halt_to_vblank_int_a.gb` | pass |  |  |
| `lcdon_halt_to_vblank_int_b.gb` | pass |  |  |
| `lcdon_nops_to_vblank_int_a.gb` | pass |  |  |
| `lcdon_nops_to_vblank_int_b.gb` | pass |  |  |
| `lcdon_to_if_oam_a.gb` | pass |  |  |
| `lcdon_to_if_oam_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdon_to_ly1_a.gb` | pass |  |  |
| `lcdon_to_ly1_b.gb` | pass |  |  |
| `lcdon_to_ly2_a.gb` | pass |  |  |
| `lcdon_to_ly2_b.gb` | pass |  |  |
| `lcdon_to_ly3_a.gb` | pass |  |  |
| `lcdon_to_ly3_b.gb` | pass |  |  |
| `lcdon_to_lyc1_int.gb` | pass |  |  |
| `lcdon_to_lyc2_int.gb` | pass |  |  |
| `lcdon_to_lyc3_int.gb` | pass |  |  |
| `lcdon_to_oam_int_l0.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdon_to_oam_int_l1.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdon_to_oam_int_l2.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdon_to_oam_unlock_a.gb` | pass |  |  |
| `lcdon_to_oam_unlock_b.gb` | pass |  |  |
| `lcdon_to_oam_unlock_c.gb` | pass |  |  |
| `lcdon_to_oam_unlock_d.gb` | pass |  |  |
| `lcdon_to_stat0_a.gb` | pass |  |  |
| `lcdon_to_stat0_b.gb` | pass |  |  |
| `lcdon_to_stat0_c.gb` | pass |  |  |
| `lcdon_to_stat0_d.gb` | pass |  |  |
| `lcdon_to_stat1_a.gb` | pass |  |  |
| `lcdon_to_stat1_b.gb` | pass |  |  |
| `lcdon_to_stat1_c.gb` | pass |  |  |
| `lcdon_to_stat1_d.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lcdon_to_stat1_e.gb` | pass |  |  |
| `lcdon_to_stat2_a.gb` | pass |  |  |
| `lcdon_to_stat2_b.gb` | pass |  |  |
| `lcdon_to_stat2_c.gb` | pass |  |  |
| `lcdon_to_stat2_d.gb` | pass |  |  |
| `lcdon_to_stat3_a.gb` | pass |  |  |
| `lcdon_to_stat3_b.gb` | pass |  |  |
| `lcdon_to_stat3_c.gb` | pass |  |  |
| `lcdon_to_stat3_d.gb` | pass |  |  |
| `lcdon_write_timing.gb` | not read | never writes FF82, and has no store to it |  |
| `line_144_oam_int_a.gb` | pass |  |  |
| `line_144_oam_int_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_144_oam_int_c.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_144_oam_int_d.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_153_ly_a.gb` | pass |  |  |
| `line_153_ly_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_153_ly_c.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_153_ly_d.gb` | pass |  |  |
| `line_153_ly_e.gb` | pass |  |  |
| `line_153_ly_f.gb` | pass |  |  |
| `line_153_lyc0_int_inc_sled.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_153_lyc0_stat_timing_a.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_b.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_c.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_153_lyc0_stat_timing_d.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_e.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_f.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_153_lyc0_stat_timing_g.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_h.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_i.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_j.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_k.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_l.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_m.gb` | pass |  |  |
| `line_153_lyc0_stat_timing_n.gb` | pass |  |  |
| `line_153_lyc153_stat_timing_a.gb` | pass |  |  |
| `line_153_lyc153_stat_timing_b.gb` | pass |  |  |
| `line_153_lyc153_stat_timing_c.gb` | pass |  |  |
| `line_153_lyc153_stat_timing_d.gb` | pass |  |  |
| `line_153_lyc153_stat_timing_e.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_153_lyc153_stat_timing_f.gb` | pass |  |  |
| `line_153_lyc_a.gb` | pass |  |  |
| `line_153_lyc_b.gb` | pass |  |  |
| `line_153_lyc_c.gb` | pass |  |  |
| `line_153_lyc_int_a.gb` | pass |  |  |
| `line_153_lyc_int_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `line_65_ly.gb` | pass |  |  |
| `ly_while_lcd_off.gb` | not read | never writes FF82, and has no store to it |  |
| `lyc1_int_halt_a.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lyc1_int_halt_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lyc1_int_if_edge_a.gb` | pass |  |  |
| `lyc1_int_if_edge_b.gb` | pass |  |  |
| `lyc1_int_if_edge_c.gb` | pass |  |  |
| `lyc1_int_if_edge_d.gb` | pass |  |  |
| `lyc1_int_nops_a.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lyc1_int_nops_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lyc1_write_timing_a.gb` | pass |  |  |
| `lyc1_write_timing_b.gb` | pass |  |  |
| `lyc1_write_timing_c.gb` | pass |  |  |
| `lyc1_write_timing_d.gb` | pass |  |  |
| `lyc2_int_halt_a.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lyc2_int_halt_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `lyc_int_halt_a.gb` | pass |  |  |
| `lyc_int_halt_b.gb` | pass |  |  |
| `mbc1_ram_banks.gb` | pass |  |  |
| `mbc1_rom_banks.gb` | refused | invalid cartridge. kind: 0x03, rom: 0x00, ram: 0x04 |  |
| `minimal.gb` | not read | never writes FF82, and has no store to it |  |
| `mode2_stat_int_to_oam_unlock.gb` | not read | never writes FF82, and has no store to it |  |
| `oam_int_halt_a.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_int_halt_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_int_if_edge_a.gb` | pass |  |  |
| `oam_int_if_edge_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_int_if_edge_c.gb` | pass |  |  |
| `oam_int_if_edge_d.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_int_if_level_c.gb` | pass |  |  |
| `oam_int_if_level_d.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_int_inc_sled.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_int_nops_a.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_int_nops_b.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `oam_read_l0_a.gb` | pass |  |  |
| `oam_read_l0_b.gb` | pass |  |  |
| `oam_read_l0_c.gb` | pass |  |  |
| `oam_read_l0_d.gb` | pass |  |  |
| `oam_read_l1_a.gb` | pass |  |  |
| `oam_read_l1_b.gb` | pass |  |  |
| `oam_read_l1_c.gb` | pass |  |  |
| `oam_read_l1_d.gb` | pass |  |  |
| `oam_read_l1_e.gb` | pass |  |  |
| `oam_read_l1_f.gb` | pass |  |  |
| `oam_sprite_trashing.gb` | not read | never writes FF82, and has no store to it |  |
| `oam_write_l0_a.gb` | pass |  |  |
| `oam_write_l0_b.gb` | pass |  |  |
| `oam_write_l0_c.gb` | pass |  |  |
| `oam_write_l0_d.gb` | pass |  |  |
| `oam_write_l0_e.gb` | pass |  |  |
| `oam_write_l1_a.gb` | pass |  |  |
| `oam_write_l1_b.gb` | pass |  |  |
| `oam_write_l1_c.gb` | pass |  |  |
| `oam_write_l1_d.gb` | pass |  |  |
| `oam_write_l1_e.gb` | pass |  |  |
| `oam_write_l1_f.gb` | pass |  |  |
| `poweron.gb` | not read | never writes FF82, and has no store to it |  |
| `poweron_bgp_000.gb` | pass |  |  |
| `poweron_div_000.gb` | pass |  |  |
| `poweron_div_004.gb` | pass |  |  |
| `poweron_div_005.gb` | pass |  |  |
| `poweron_dma_000.gb` | pass |  |  |
| `poweron_if_000.gb` | pass |  |  |
| `poweron_joy_000.gb` | pass |  |  |
| `poweron_lcdc_000.gb` | pass |  |  |
| `poweron_ly_000.gb` | pass |  |  |
| `poweron_ly_119.gb` | pass |  |  |
| `poweron_ly_120.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_ly_233.gb` | pass |  |  |
| `poweron_ly_234.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_lyc_000.gb` | pass |  |  |
| `poweron_oam_000.gb` | pass |  |  |
| `poweron_oam_005.gb` | pass |  |  |
| `poweron_oam_006.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_oam_069.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_oam_070.gb` | pass |  |  |
| `poweron_oam_119.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_oam_120.gb` | pass |  |  |
| `poweron_oam_121.gb` | pass |  |  |
| `poweron_oam_183.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_oam_184.gb` | pass |  |  |
| `poweron_oam_233.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_oam_234.gb` | pass |  |  |
| `poweron_oam_235.gb` | pass |  |  |
| `poweron_obp0_000.gb` | pass |  |  |
| `poweron_obp1_000.gb` | pass |  |  |
| `poweron_sb_000.gb` | pass |  |  |
| `poweron_sc_000.gb` | pass |  |  |
| `poweron_scx_000.gb` | pass |  |  |
| `poweron_scy_000.gb` | pass |  |  |
| `poweron_stat_000.gb` | pass |  |  |
| `poweron_stat_005.gb` | pass |  |  |
| `poweron_stat_006.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_007.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_026.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_027.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_069.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_070.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_119.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_120.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_121.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_140.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_141.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_183.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_184.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_234.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_stat_235.gb` | pass |  |  |
| `poweron_tac_000.gb` | pass |  |  |
| `poweron_tima_000.gb` | pass |  |  |
| `poweron_tma_000.gb` | pass |  |  |
| `poweron_vram_000.gb` | pass |  |  |
| `poweron_vram_025.gb` | pass |  |  |
| `poweron_vram_026.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_vram_069.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_vram_070.gb` | pass |  |  |
| `poweron_vram_139.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_vram_140.gb` | pass |  |  |
| `poweron_vram_183.gb` | fail | FF82 = FF | [#127](https://github.com/Lorithan/gameboy-emu/issues/127) |
| `poweron_vram_184.gb` | pass |  |  |
| `poweron_wx_000.gb` | pass |  |  |
| `poweron_wy_000.gb` | pass |  |  |
| `ppu_scx_vs_bgp.gb` | not read | never writes FF82, and has no store to it |  |
| `ppu_sprite0_scx0_a.gb` | pass |  |  |
| `ppu_sprite0_scx0_b.gb` | pass |  |  |
| `ppu_sprite0_scx1_a.gb` | pass |  |  |
| `ppu_sprite0_scx1_b.gb` | pass |  |  |
| `ppu_sprite0_scx2_a.gb` | pass |  |  |
| `ppu_sprite0_scx2_b.gb` | pass |  |  |
| `ppu_sprite0_scx3_a.gb` | pass |  |  |
| `ppu_sprite0_scx3_b.gb` | pass |  |  |
| `ppu_sprite0_scx4_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu_sprite0_scx4_b.gb` | pass |  |  |
| `ppu_sprite0_scx5_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu_sprite0_scx5_b.gb` | pass |  |  |
| `ppu_sprite0_scx6_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu_sprite0_scx6_b.gb` | pass |  |  |
| `ppu_sprite0_scx7_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu_sprite0_scx7_b.gb` | pass |  |  |
| `ppu_sprite_testbench.gb` | not read | never writes FF82, and has no store to it |  |
| `ppu_spritex_vs_scx.gb` | not read | never writes FF82, and has no store to it |  |
| `ppu_win_vs_wx.gb` | not read | never writes FF82, and has no store to it |  |
| `ppu_wx_early.gb` | not read | never writes FF82, and has no store to it |  |
| `sprite4_0_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_0_b.gb` | pass |  |  |
| `sprite4_1_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_1_b.gb` | pass |  |  |
| `sprite4_2_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_2_b.gb` | pass |  |  |
| `sprite4_3_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_3_b.gb` | pass |  |  |
| `sprite4_4_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_4_b.gb` | pass |  |  |
| `sprite4_5_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_5_b.gb` | pass |  |  |
| `sprite4_6_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_6_b.gb` | pass |  |  |
| `sprite4_7_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite4_7_b.gb` | pass |  |  |
| `sprite_0_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite_0_b.gb` | pass |  |  |
| `sprite_1_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `sprite_1_b.gb` | pass |  |  |
| `stat_write_glitch_l0_a.gb` | pass |  |  |
| `stat_write_glitch_l0_b.gb` | pass |  |  |
| `stat_write_glitch_l0_c.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `stat_write_glitch_l143_a.gb` | pass |  |  |
| `stat_write_glitch_l143_b.gb` | pass |  |  |
| `stat_write_glitch_l143_c.gb` | pass |  |  |
| `stat_write_glitch_l143_d.gb` | pass |  |  |
| `stat_write_glitch_l154_a.gb` | pass |  |  |
| `stat_write_glitch_l154_b.gb` | pass |  |  |
| `stat_write_glitch_l154_c.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `stat_write_glitch_l154_d.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `stat_write_glitch_l1_a.gb` | pass |  |  |
| `stat_write_glitch_l1_b.gb` | pass |  |  |
| `stat_write_glitch_l1_c.gb` | pass |  |  |
| `stat_write_glitch_l1_d.gb` | fail | FF82 = FF | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `temp.gb` | not read | never writes FF82, and has no store to it |  |
| `timer_div_phase_c.gb` | pass |  |  |
| `timer_div_phase_d.gb` | pass |  |  |
| `timer_tima_inc_256k_a.gb` | pass |  |  |
| `timer_tima_inc_256k_b.gb` | pass |  |  |
| `timer_tima_inc_256k_c.gb` | pass |  |  |
| `timer_tima_inc_256k_d.gb` | pass |  |  |
| `timer_tima_inc_256k_e.gb` | pass |  |  |
| `timer_tima_inc_256k_f.gb` | pass |  |  |
| `timer_tima_inc_256k_g.gb` | pass |  |  |
| `timer_tima_inc_256k_h.gb` | pass |  |  |
| `timer_tima_inc_256k_i.gb` | pass |  |  |
| `timer_tima_inc_256k_j.gb` | pass |  |  |
| `timer_tima_inc_256k_k.gb` | pass |  |  |
| `timer_tima_inc_64k_a.gb` | pass |  |  |
| `timer_tima_inc_64k_b.gb` | pass |  |  |
| `timer_tima_inc_64k_c.gb` | pass |  |  |
| `timer_tima_inc_64k_d.gb` | pass |  |  |
| `timer_tima_phase_a.gb` | pass |  |  |
| `timer_tima_phase_b.gb` | pass |  |  |
| `timer_tima_phase_c.gb` | pass |  |  |
| `timer_tima_phase_d.gb` | pass |  |  |
| `timer_tima_phase_e.gb` | pass |  |  |
| `timer_tima_phase_f.gb` | pass |  |  |
| `timer_tima_phase_g.gb` | pass |  |  |
| `timer_tima_phase_h.gb` | pass |  |  |
| `timer_tima_phase_i.gb` | pass |  |  |
| `timer_tima_phase_j.gb` | pass |  |  |
| `timer_tima_reload_256k_a.gb` | pass |  |  |
| `timer_tima_reload_256k_b.gb` | pass |  |  |
| `timer_tima_reload_256k_c.gb` | pass |  |  |
| `timer_tima_reload_256k_d.gb` | pass |  |  |
| `timer_tima_reload_256k_e.gb` | pass |  |  |
| `timer_tima_reload_256k_f.gb` | pass |  |  |
| `timer_tima_reload_256k_g.gb` | pass |  |  |
| `timer_tima_reload_256k_h.gb` | pass |  |  |
| `timer_tima_reload_256k_i.gb` | pass |  |  |
| `timer_tima_reload_256k_j.gb` | pass |  |  |
| `timer_tima_reload_256k_k.gb` | pass |  |  |
| `timer_tima_write_a.gb` | pass |  |  |
| `timer_tima_write_b.gb` | pass |  |  |
| `timer_tima_write_c.gb` | pass |  |  |
| `timer_tima_write_d.gb` | pass |  |  |
| `timer_tima_write_e.gb` | pass |  |  |
| `timer_tima_write_f.gb` | pass |  |  |
| `timer_tma_write_a.gb` | pass |  |  |
| `timer_tma_write_b.gb` | pass |  |  |
| `toggle_lcdc.gb` | not read | never writes FF82, and has no store to it |  |
| `vblank2_int_halt_a.gb` | pass |  |  |
| `vblank2_int_halt_b.gb` | pass |  |  |
| `vblank2_int_if_a.gb` | pass |  |  |
| `vblank2_int_if_b.gb` | pass |  |  |
| `vblank2_int_if_c.gb` | pass |  |  |
| `vblank2_int_if_d.gb` | pass |  |  |
| `vblank2_int_inc_sled.gb` | pass |  |  |
| `vblank2_int_nops_a.gb` | pass |  |  |
| `vblank2_int_nops_b.gb` | pass |  |  |
| `vblank_int_halt_a.gb` | pass |  |  |
| `vblank_int_halt_b.gb` | pass |  |  |
| `vblank_int_if_a.gb` | pass |  |  |
| `vblank_int_if_b.gb` | pass |  |  |
| `vblank_int_if_c.gb` | pass |  |  |
| `vblank_int_if_d.gb` | pass |  |  |
| `vblank_int_inc_sled.gb` | pass |  |  |
| `vblank_int_nops_a.gb` | pass |  |  |
| `vblank_int_nops_b.gb` | pass |  |  |
| `vram_read_l0_a.gb` | pass |  |  |
| `vram_read_l0_b.gb` | pass |  |  |
| `vram_read_l0_c.gb` | pass |  |  |
| `vram_read_l0_d.gb` | pass |  |  |
| `vram_read_l1_a.gb` | pass |  |  |
| `vram_read_l1_b.gb` | pass |  |  |
| `vram_read_l1_c.gb` | pass |  |  |
| `vram_read_l1_d.gb` | pass |  |  |
| `vram_write_l0_a.gb` | pass |  |  |
| `vram_write_l0_b.gb` | pass |  |  |
| `vram_write_l0_c.gb` | pass |  |  |
| `vram_write_l0_d.gb` | pass |  |  |
| `vram_write_l1_a.gb` | pass |  |  |
| `vram_write_l1_b.gb` | pass |  |  |
| `vram_write_l1_c.gb` | pass |  |  |
| `vram_write_l1_d.gb` | pass |  |  |
| `wave_write_to_0xC003.gb` | not read | never writes FF82, and has no store to it |  |
| `win0_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win0_b.gb` | pass |  |  |
| `win0_scx3_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win0_scx3_b.gb` | pass |  |  |
| `win10_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win10_b.gb` | pass |  |  |
| `win10_scx3_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win10_scx3_b.gb` | pass |  |  |
| `win11_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win11_b.gb` | pass |  |  |
| `win12_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win12_b.gb` | pass |  |  |
| `win13_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win13_b.gb` | pass |  |  |
| `win14_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win14_b.gb` | pass |  |  |
| `win15_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win15_b.gb` | pass |  |  |
| `win1_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win1_b.gb` | pass |  |  |
| `win2_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win2_b.gb` | pass |  |  |
| `win3_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win3_b.gb` | pass |  |  |
| `win4_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win4_b.gb` | pass |  |  |
| `win5_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win5_b.gb` | pass |  |  |
| `win6_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win6_b.gb` | pass |  |  |
| `win7_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win7_b.gb` | pass |  |  |
| `win8_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win8_b.gb` | pass |  |  |
| `win9_a.gb` | fail | FF82 = FF | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `win9_b.gb` | pass |  |  |

## mealybug

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `ppu/m2_win_en_toggle.gb` | pass |  |  |
| `ppu/m3_bgp_change.gb` | fail | 6192 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_bgp_change_sprites.gb` | fail | 5262 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_bg_en_change.gb` | fail | 2189 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_bg_map_change.gb` | fail | 1234 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_obj_en_change.gb` | fail | 146 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_obj_en_change_variant.gb` | fail | 1334 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_obj_size_change.gb` | fail | 310 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_obj_size_change_scx.gb` | fail | 190 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_tile_sel_change.gb` | fail | 1422 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_tile_sel_win_change.gb` | fail | 1738 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_win_en_change_multiple.gb` | fail | 8982 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_win_en_change_multiple_wx.gb` | fail | 6020 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_lcdc_win_map_change.gb` | fail | 1156 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_obp0_change.gb` | fail | 432 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_scx_high_5_bits.gb` | fail | 6426 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_scx_low_3_bits.gb` | fail | 540 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_scy_change.gb` | fail | 9873 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_window_timing.gb` | fail | 1215 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_window_timing_wx_0.gb` | fail | 954 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_wx_4_change.gb` | fail | 229 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_wx_4_change_sprites.gb` | fail | 10 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_wx_5_change.gb` | fail | 638 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `ppu/m3_wx_6_change.gb` | fail | 13799 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |

## age

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `halt/ei-halt-dmgC-cgbBCE.gb` | pass |  |  |
| `halt/halt-m0-interrupt-dmgC-cgbBCE.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#129](https://github.com/Lorithan/gameboy-emu/issues/129) |
| `halt/halt-prefetch-dmgC-cgbBCE.gb` | pass |  |  |
| `ly/ly-dmgC-cgbBC.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `m3-bg-bgp/m3-bg-bgp.gb` | fail | 674 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `m3-bg-lcdc/m3-bg-lcdc.gb` | fail | 5120 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `m3-bg-scx/m3-bg-scx.gb` | fail | 112 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `oam/oam-read-dmgC-cgbBC.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `oam/oam-write-dmgC.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |
| `stat-interrupt/stat-int-dmgC-cgbBCE.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |
| `stat-mode-sprites/stat-mode-sprites-dmgC-cgbBCE.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `stat-mode-window/stat-mode-window-dmgC.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `stat-mode/stat-mode-dmgC-cgbBC.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
| `vram/vram-read-dmgC.gb` | fail | registers [00, 6B, 14, 06, 98, 10] | [#130](https://github.com/Lorithan/gameboy-emu/issues/130) |

## scribbltests

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `fairylake/fairylake.gb` | not read | no reference screenshot |  |
| `lycscx/lycscx.gb` | pass |  |  |
| `lycscy/lycscy.gb` | pass |  |  |
| `palettely/palettely.gb` | pass |  |  |
| `scxly/scxly.gb` | pass |  |  |
| `statcount/statcount-auto.gb` | pass |  |  |
| `statcount/statcount.gb` | not read | no reference screenshot |  |
| `winpos/winpos.gb` | not read | no reference screenshot |  |

## little-things-gb

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `firstwhite.gb` | pass |  |  |
| `tellinglys.gb` | fail | 11280 pixels differ | [#126](https://github.com/Lorithan/gameboy-emu/issues/126) |

## bully

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `bully.gb` | fail | 290 pixels differ | Behaviour real DMG hardware also fails |

## strikethrough

| ROM | Result | Detail | Area |
| --- | --- | --- | --- |
| `strikethrough.gb` | fail | 53 pixels differ | [#125](https://github.com/Lorithan/gameboy-emu/issues/125) |
