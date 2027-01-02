//! #126: what happens around the start of a line, dot by dot
//! (docs/tasks/ACCURACY.md). The tables here are written out by hand; the
//! last test compares every combination of writes with `model::StatLine`.

use super::{
    advance, fresh_bus,
    model::{DOTS_PER_FRAME, DOTS_PER_LINE, Pos, SEED_DOT, StatLine},
};
use crate::memory::{Bus, ppu::Ppu};

/// Bus advanced from the seed to physical (line, dot).
fn bus_at(line: u32, dot: u32) -> Bus {
    let dots = (line * DOTS_PER_LINE + dot + DOTS_PER_FRAME - SEED_DOT) % DOTS_PER_FRAME;
    assert_eq!(dots % 4, 0, "reachable at an M-cycle boundary");
    let mut bus = fresh_bus();
    advance(&mut bus, dots / 4);
    bus
}

/// Whether STAT was requested since the last call.
fn stat_requested(bus: &mut Bus) -> bool {
    let requested = bus.read(0xFF0F) & 0x02 != 0;
    bus.write(0xFF0F, 0);
    requested
}

/// Every (line, dot) that requests STAT in one frame from line 0, dot 0.
fn stat_requests(selects: u8, lyc: u8) -> Vec<(u32, u32)> {
    let mut ppu = Ppu::dmg_post_boot();
    for _ in 0..4 {
        ppu.tick();
    }
    let _ = ppu.write_lyc(lyc);
    let _ = ppu.write_stat(selects);
    for _ in 8..DOTS_PER_LINE {
        ppu.tick();
    }
    (1..=DOTS_PER_FRAME)
        .filter(|_| ppu.tick().lcd_stat)
        .map(|dot| (dot / DOTS_PER_LINE % 154, dot % DOTS_PER_LINE))
        .collect()
}

/// `dot` in each of `lines`.
fn each(lines: std::ops::RangeInclusive<u32>, dot: u32) -> Vec<(u32, u32)> {
    lines.map(|line| (line, dot)).collect()
}

#[test]
fn each_source_requests_at_its_own_dot() {
    let mut mode_2 = each(0..=142, 452);
    mode_2.extend([(143, 451), (153, 453)]);
    assert_eq!(stat_requests(0x20, 0xFF), mode_2, "mode 2");
    assert_eq!(stat_requests(0x08, 0xFF), each(0..=143, 251), "mode 0");
    assert_eq!(stat_requests(0x10, 0xFF), [(143, 454)], "mode 1");
    for lyc in 1..=153u8 {
        let before = u32::from(lyc) - 1;
        assert_eq!(stat_requests(0x40, lyc), [(before, 453)], "LYC {lyc}");
    }
    assert_eq!(stat_requests(0x40, 0), [(153, 5)], "LYC 0");
    for lyc in [154, 0xFF] {
        assert_eq!(stat_requests(0x40, lyc), [], "LYC {lyc}");
    }
}

#[test]
fn a_source_that_rises_before_the_last_one_falls_requests_nothing() {
    // Mode 0 lasts until mode 2, except that line 0 follows VBlank.
    let mut expected = each(0..=143, 251);
    expected.push((153, 453));
    assert_eq!(stat_requests(0x28, 0xFF), expected, "modes 0 and 2");
    // Mode 0 lasts until VBlank.
    assert_eq!(stat_requests(0x18, 0xFF), each(0..=143, 251), "0 and 1");
    // Mode 2 lasts until VBlank, and VBlank until line 0's mode 2.
    let mut expected = each(0..=142, 452);
    expected.push((143, 451));
    assert_eq!(stat_requests(0x30, 0xFF), expected, "modes 1 and 2");

    // Mode 0 falls just before LYC rises. LYC 50 then hides line 50's own.
    let mut expected = each(0..=49, 251);
    expected.push((49, 453));
    expected.extend(each(51..=143, 251));
    assert_eq!(stat_requests(0x48, 50), expected, "mode 0 and LYC 50");
    // Mode 2 is still high when LYC rises; LYC 50 lasts into line 51's.
    let mut expected = each(0..=49, 452);
    expected.extend(each(51..=142, 452));
    expected.extend([(143, 451), (153, 453)]);
    assert_eq!(stat_requests(0x60, 50), expected, "mode 2 and LYC 50");

    // LYC 143 falls just before VBlank, unless mode 2 fills the gap.
    assert_eq!(stat_requests(0x50, 143), [(142, 453), (143, 454)]);
    assert_eq!(stat_requests(0x50, 144), [(143, 453)]);
    let mut expected = each(0..=142, 452);
    assert_eq!(stat_requests(0x70, 143), expected, "1, 2 and LYC 143");
    expected.push((143, 451));
    assert_eq!(stat_requests(0x70, 144), expected, "1, 2 and LYC 144");
}

#[test]
fn the_cpu_reads_ly_and_stat_around_each_kind_of_line_start() {
    // (line, dot, LY, STAT mode, the LYC whose flag is set).
    let cases: [(u32, u32, u8, u8, Option<u8>); 21] = [
        (0, 448, 0, 0, Some(0)),
        (0, 452, 1, 0, None),
        (1, 0, 1, 2, Some(1)),
        (142, 448, 142, 0, Some(142)),
        (142, 452, 143, 0, None),
        (143, 0, 143, 2, Some(143)),
        (143, 448, 143, 0, Some(143)),
        (143, 452, 144, 0, None),
        (144, 0, 144, 1, Some(144)),
        (144, 448, 144, 1, Some(144)),
        (144, 452, 145, 1, None),
        (145, 0, 145, 1, Some(145)),
        (152, 448, 152, 1, Some(152)),
        (152, 452, 153, 1, None),
        (153, 0, 0, 1, Some(153)),
        (153, 4, 0, 1, None),
        (153, 8, 0, 1, Some(0)),
        (153, 448, 0, 1, Some(0)),
        (153, 452, 0, 0, Some(0)),
        (0, 0, 0, 2, Some(0)),
        (0, 4, 0, 2, Some(0)),
    ];
    for (line, dot, ly, mode, equal) in cases {
        let at = format!("line {line}, dot {dot}");
        let mut bus = bus_at(line, dot);
        assert_eq!(bus.read(0xFF44), ly, "{at}: LY");
        for lyc in 0..=154 {
            bus.write(0xFF45, lyc);
            let flag = u8::from(equal == Some(lyc)) << 2;
            assert_eq!(bus.read(0xFF41), 0x80 | flag | mode, "{at}: LYC {lyc}");
        }
    }
}

#[test]
fn a_lyc_write_while_ly_changes_is_compared_once_it_has() {
    for (line, dot) in [(9, 452), (143, 452), (152, 452), (153, 4)] {
        for selects in [0, 0x40] {
            let at = format!("line {line}, dot {dot}, STAT {selects:02X}");
            let mut bus = bus_at(line, dot - 4);
            bus.write(0xFF45, 0xFF);
            bus.write(0xFF41, selects);
            advance(&mut bus, 1);
            let _ = stat_requested(&mut bus);
            bus.write(0xFF45, ((line + 1) % 154) as u8);
            assert!(!stat_requested(&mut bus), "{at}: at the write");
            assert_eq!(bus.read(0xFF41) & 4, 0, "{at}: at the write");
            advance(&mut bus, 1);
            assert_eq!(stat_requested(&mut bus), selects != 0, "{at}");
            assert_eq!(bus.read(0xFF41) & 4, 4, "{at}");
        }
    }
}

#[test]
fn a_stat_write_at_a_line_start_acts_on_the_dot_before_it() {
    // (line, dot, LYC, selected before, written, request).
    let cases = [
        // Mode 0 was still high, so a line it held high has no edge, though
        // mode 2's pulse has replaced it.
        (10, 452, 0xFF, 0x08, 0x00, false),
        (10, 452, 0xFF, 0x08, 0x08, false),
        (10, 452, 0xFF, 0x00, 0x00, true),
        (10, 452, 0xFF, 0x00, 0x20, true),
        (10, 452, 10, 0x08, 0x00, false),
        (10, 452, 10, 0x40, 0x00, false),
        // Nothing is left of the pulse, or of mode 0, one M-cycle later.
        (11, 0, 0xFF, 0x00, 0x20, false),
        (11, 0, 11, 0x00, 0x00, true),
        // Mode 0 begins: its source is up for the dot before 252.
        (10, 248, 0xFF, 0x00, 0x08, false),
        (10, 252, 0xFF, 0x00, 0x00, true),
        // Line 144: mode 2's pulse, then VBlank.
        (143, 452, 0xFF, 0x00, 0x00, true),
        (144, 0, 0xFF, 0x00, 0x00, true),
        (144, 0, 0xFF, 0x10, 0x00, false),
        // VBlank's source is still there when STAT already reads mode 0.
        (153, 452, 0xFF, 0x00, 0x00, true),
        (153, 452, 0xFF, 0x10, 0x20, false),
        (0, 0, 0xFF, 0x00, 0x20, false),
    ];
    for (line, dot, lyc, before, written, expected) in cases {
        let mut bus = bus_at(line, dot - dot.min(8));
        if dot == 0 {
            bus = bus_at((line + 153) % 154, 448);
        }
        bus.write(0xFF45, lyc);
        bus.write(0xFF41, before);
        advance(&mut bus, 2);
        let _ = stat_requested(&mut bus);
        bus.write(0xFF41, written);
        assert_eq!(
            stat_requested(&mut bus),
            expected,
            "line {line}, dot {dot}, LYC {lyc:02X}: {before:02X} to {written:02X}"
        );
    }
}

#[test]
fn stat_writes_while_the_lcd_is_off_see_only_the_lyc_source() {
    for held in [false, true] {
        for before in (0..16u8).map(|bits| bits << 3) {
            let mut bus = bus_at(10, 300); // In mode 0.
            bus.write(0xFF45, if held { 10 } else { 0xFF });
            bus.write(0xFF41, before);
            bus.write(0xFF40, 0x11);
            let _ = stat_requested(&mut bus);
            advance(&mut bus, 1_000);
            bus.write(0xFF45, 0); // Not compared.
            // Held high by mode 0 or LYC when the LCD went off, and until a
            // write looks at it again.
            let high = before & 0x08 != 0 || (held && before & 0x40 != 0);
            let at = format!("held {held}, {before:02X}");
            bus.write(0xFF41, 0);
            assert_eq!(stat_requested(&mut bus), held && !high, "{at}: 00");
            bus.write(0xFF41, 0x38);
            assert_eq!(stat_requested(&mut bus), held, "{at}: modes");
            bus.write(0xFF41, 0x40);
            assert_eq!(stat_requested(&mut bus), held, "{at}: LYC");
            bus.write(0xFF41, 0);
            assert!(!stat_requested(&mut bus), "{at}: from a high line");
        }
    }
}

#[test]
fn the_first_line_after_enable_has_no_source_before_its_mode_0() {
    let mut ppu = Ppu::dmg_post_boot();
    let _ = ppu.write_lyc(0xFF);
    for _ in 0..4 {
        ppu.tick();
    }
    ppu.write_lcdc(0x11);
    let _ = ppu.write_stat(0x38);
    ppu.write_lcdc(0x91);
    let first = (1..=DOTS_PER_LINE).find(|_| ppu.tick().lcd_stat);
    assert_eq!(first, Some(251));
}

#[test]
fn any_writes_at_any_mcycle_match_the_model() {
    let mut random = 0x1234_5678u32;
    let mut next = move || {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random
    };
    let mut requests = [0u32; 3];
    for run in 0..24 {
        let mut ppu = Ppu::dmg_post_boot();
        for _ in 0..4 {
            ppu.tick();
        }
        let _ = ppu.write_lyc(0);
        let _ = ppu.write_stat(0);
        let pos = Pos {
            line: 153,
            dot: 8,
            first: false,
        };
        let mut line = StatLine::settled(pos, 0, 0);
        for _ in 0..DOTS_PER_FRAME / 2 {
            for _ in 0..4 {
                let expected = line.tick();
                let effects = ppu.tick();
                assert_eq!((effects.vblank, effects.lcd_stat), expected, "{line:?}");
                requests[0] += u32::from(expected.1);
            }
            assert_eq!(ppu.read_ly(), line.pos.ly(), "{line:?}");
            assert_eq!(ppu.read_stat(), line.stat(), "run {run}, {line:?}");
            let roll = next();
            if roll % 3 == 0 {
                // Mostly a LYC that is about to matter.
                let near = (line.pos.line + (roll >> 8) % 3) % 154;
                let expected = line.write_lyc(near as u8);
                assert_eq!(ppu.write_lyc(near as u8).lcd_stat, expected, "{line:?}");
                requests[1] += u32::from(expected);
            }
            if roll % 5 < 2 {
                let value = (roll >> 16) as u8;
                let before = line;
                let expected = line.write_stat(value);
                assert_eq!(
                    ppu.write_stat(value).lcd_stat,
                    expected,
                    "{value:02X} written at {before:?}"
                );
                requests[2] += u32::from(expected);
            }
        }
    }
    assert!(requests.iter().all(|&n| n > 1_000), "{requests:?}");
}
