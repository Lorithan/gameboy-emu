//! #101 G7: headless smoke checks for the pinned MBC3 clock software, totp-gb
//! (tests/fixtures/mbc3-clock-software.json). Run
//! tests/scripts/run-mbc3-clock-software.ps1, which checks the hashes first.
//!
//! totp-gb is a TOTP authenticator. Its current time is a base UNIX time kept
//! in SRAM plus the MBC3 clock's elapsed seconds (src/main.c
//! `current_unix_time`; src/rtc.c `rtc_elapsed_seconds` latches the clock and
//! reads S, M, H, DL and DH bit 0). The author's test build, totp-gb-test.gb,
//! re-seeds SRAM at every boot (src/storage.c, `TEST_SEED_ON_BOOT`): magic
//! AA 55, one account named "Test" with the secret JBSWY3DPEHPK3PXP, and the
//! base time 1,778,088,090, a multiple of 30. It then shows a splash for 240
//! frames and draws the account's code at tile row 4, columns 2-8, as
//! "DDD DDD" (src/ui.c `ui_print_code`, zero-padded).
//!
//! So the code on screen depends only on what the game reads from our clock.
//! Expected codes come from the author's table (tests/expected_codes.lua, the
//! first six hours) or from the RFC 6238 TOTP below, which is checked against
//! that table and the RFC's own vector. The digits are read from the frame:
//! every observation must agree on one glyph per character, across all ten
//! digits, so a wrong code anywhere shows up as a conflict.

use std::{collections::HashMap, env, fs, path::PathBuf};

use gameboy_emu::{
    memory::{Cartridge, CartridgeKind, ClockRegisters, ClockState, RamSize},
    system::{MachineStep, System},
    video::Frame,
};

/// One LCD frame of M-cycles, as the frontend runs them.
const MCYCLES_PER_FRAME: u32 = 17_556;
/// 2^20 M-cycles per second.
const FRAMES_PER_SECOND: f64 = (1 << 20) as f64 / MCYCLES_PER_FRAME as f64;

const TEST_BUILD: &str = "totp-gb/totp-gb-test.gb";
const RELEASE_BUILD: &str = "totp-gb/totp-gb.gb";
const EXPECTED_CODES: &str = "totp-gb/expected_codes.lua";

/// The seed in src/storage.c.
const BASE_EPOCH: u64 = 1_778_088_090;
const SECRET: &str = "JBSWY3DPEHPK3PXP";
const NAME: &str = "Test";

/// Enough frames for SGB detection (4), the splash (240) and the first draw.
const BOOT_FRAMES: u32 = 330;

fn root() -> PathBuf {
    env::var_os("MBC3_CLOCK_SOFTWARE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-roms"))
}

fn cartridge(file: &str) -> Cartridge {
    let path = root().join(file);
    let rom = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Cartridge::from_bytes(&rom).unwrap()
}

/// Runs `frames` frames like the frontend, without input.
fn run(system: &mut System, frames: u32) {
    for _ in 0..frames {
        for _ in 0..MCYCLES_PER_FRAME {
            match system.step_machine_cycle() {
                Ok(MachineStep::Cycle(_)) => {}
                Ok(MachineStep::Stopped) => panic!("the game stopped the CPU"),
                Err(error) => panic!("core error: {error}"),
            }
        }
        if let Some(fault) = system.cpu_fault() {
            panic!("the game crashed: {fault}");
        }
    }
}

fn seconds(frames: u32) -> f64 {
    f64::from(frames) / FRAMES_PER_SECOND
}

/// Clock registers for `elapsed` seconds since day 0.
fn registers(elapsed: u64, halted: bool) -> ClockRegisters {
    let days = elapsed / 86_400;
    assert!(days < 512, "the day counter holds 0-511");
    ClockRegisters {
        seconds: (elapsed % 60) as u8,
        minutes: (elapsed / 60 % 60) as u8,
        hours: (elapsed / 3_600 % 24) as u8,
        days_low: days as u8,
        days_high: (days >> 8) as u8 | if halted { 0x40 } else { 0 },
    }
}

/// The test build with its clock at `elapsed` seconds.
fn test_build_at(elapsed: u64, halted: bool) -> System {
    let mut cartridge = cartridge(TEST_BUILD);
    let live = registers(elapsed, halted);
    cartridge
        .load_clock(ClockState {
            live,
            latched: live,
        })
        .unwrap();
    System::new(cartridge)
}

// --- RFC 6238 TOTP (SHA-1, 30 s, six digits), independent of the emulator ---

fn sha1(message: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let mut data = message.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&(message.len() as u64 * 8).to_be_bytes());
    for block in data.chunks(64) {
        let mut w = [0u32; 80];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes(word.try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, &word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        for (state, value) in h.iter_mut().zip([a, b, c, d, e]) {
            *state = state.wrapping_add(value);
        }
    }
    let mut digest = [0; 20];
    for (bytes, word) in digest.chunks_mut(4).zip(h) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    digest
}

fn hmac_sha1(key: &[u8], message: &[u8]) -> [u8; 20] {
    assert!(key.len() <= 64);
    let mut inner = vec![0x36; 64];
    let mut outer = vec![0x5C; 64];
    for (i, &byte) in key.iter().enumerate() {
        inner[i] ^= byte;
        outer[i] ^= byte;
    }
    inner.extend_from_slice(message);
    outer.extend_from_slice(&sha1(&inner));
    sha1(&outer)
}

fn base32(text: &str) -> Vec<u8> {
    let mut bits = 0u32;
    let mut count = 0;
    let mut bytes = Vec::new();
    for c in text.bytes() {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'2'..=b'7' => c - b'2' + 26,
            _ => panic!("not base32: {c}"),
        };
        bits = bits << 5 | u32::from(value);
        count += 5;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
        }
    }
    bytes
}

/// The code for a moving factor (RFC 4226), to `digits` digits.
fn hotp(key: &[u8], counter: u64, digits: u32) -> u32 {
    let mac = hmac_sha1(key, &counter.to_be_bytes());
    let offset = usize::from(mac[19] & 0x0F);
    let value = u32::from_be_bytes(mac[offset..offset + 4].try_into().unwrap()) & 0x7FFF_FFFF;
    value % 10u32.pow(digits)
}

/// The six-digit code the seeded account shows at `unix` seconds.
fn totp(unix: u64) -> u32 {
    hotp(&base32(SECRET), unix / 30, 6)
}

/// The author's table: 720 codes, one per 30 s window from the base time.
fn author_table() -> Vec<u32> {
    let path = root().join(EXPECTED_CODES);
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut codes = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix('[') else {
            continue;
        };
        let (index, code) = rest.split_once("] = ").expect("[N] = CODE,");
        assert_eq!(index.parse::<usize>().unwrap(), codes.len(), "in order");
        codes.push(code.trim_end_matches(',').parse().unwrap());
    }
    assert_eq!(codes.len(), 720, "six hours of windows");
    codes
}

#[test]
fn the_test_totp_matches_rfc_6238() {
    // RFC 6238 appendix B: SHA-1, key "12345678901234567890", eight digits.
    let key = b"12345678901234567890";
    for (time, code) in [
        (59u64, 94_287_082),
        (1_111_111_109, 7_081_804),
        (1_111_111_111, 14_050_471),
        (1_234_567_890, 89_005_924),
        (2_000_000_000, 69_279_037),
        (20_000_000_000, 65_353_130),
    ] {
        assert_eq!(hotp(key, time / 30, 8), code, "T = {time}");
    }
    // FIPS 180 "abc".
    assert_eq!(
        sha1(b"abc"),
        [
            0xA9, 0x99, 0x3E, 0x36, 0x47, 0x06, 0x81, 0x6A, 0xBA, 0x3E, 0x25, 0x71, 0x78, 0x50,
            0xC2, 0x6C, 0x9C, 0xD0, 0xD8, 0x9D
        ]
    );
    assert_eq!(base32(SECRET), b"Hello!\xDE\xAD\xBE\xEF");
    // The value in src/storage.c's comment.
    assert_eq!(totp(BASE_EPOCH), 283_711);
}

// --- reading the code from the frame ------------------------------------------

/// The seven 8x8 tiles at row 4, columns 2-8, as shade numbers.
fn code_tiles(frame: &Frame) -> Vec<[u8; 64]> {
    (0..7)
        .map(|column| {
            let mut tile = [0; 64];
            for (i, shade) in tile.iter_mut().enumerate() {
                *shade = frame.pixel(16 + column * 8 + i % 8, 32 + i / 8) as u8;
            }
            tile
        })
        .collect()
}

/// One glyph per character, learned and checked across every observation.
#[derive(Default)]
struct Glyphs {
    by_tile: HashMap<[u8; 64], char>,
    by_char: HashMap<char, [u8; 64]>,
    uses: HashMap<char, usize>,
    observations: Vec<String>,
}

impl Glyphs {
    /// Checks that the frame shows `code`, consistently with every earlier
    /// observation.
    fn expect(&mut self, frame: &Frame, code: u32, context: &str) {
        let text = format!("{:03} {:03}", code / 1000, code % 1000);
        self.observations.push(format!("{context}: {text}"));
        let tiles = code_tiles(frame);
        assert!(
            tiles
                .iter()
                .any(|tile| tile.iter().any(|&s| s != tiles[3][0])),
            "{context}: no code drawn at row 4"
        );
        for (tile, c) in tiles.iter().zip(text.chars()) {
            match (self.by_tile.get(tile), self.by_char.get(&c)) {
                (Some(&seen), _) if seen != c => panic!(
                    "{context}: expected {text}, but a glyph earlier read as '{seen}' is \
                     where '{c}' should be. Observations: {:#?}",
                    self.observations
                ),
                (None, Some(_)) => panic!(
                    "{context}: expected {text}, but '{c}' is drawn differently from \
                     before. Observations: {:#?}",
                    self.observations
                ),
                _ => {
                    self.by_tile.insert(*tile, c);
                    self.by_char.insert(c, *tile);
                }
            }
            *self.uses.entry(c).or_default() += 1;
        }
    }

    /// Every digit seen at least twice, so no single code taught its glyph.
    fn assert_complete(&self) {
        for c in "0123456789 ".chars() {
            assert!(
                self.uses.get(&c).copied().unwrap_or(0) >= 2,
                "'{c}' seen {:?} times; observations: {:#?}",
                self.uses.get(&c),
                self.observations
            );
        }
        assert_eq!(self.by_tile.len(), 11, "eleven distinct glyphs");
    }
}

// --- the smoke tests -------------------------------------------------------------

#[test]
#[ignore = "Requires the pinned MBC3 clock software; run tests/scripts/run-mbc3-clock-software.ps1"]
fn the_rfc_totp_matches_the_authors_table() {
    for (window, &code) in author_table().iter().enumerate() {
        assert_eq!(
            totp(BASE_EPOCH + window as u64 * 30),
            code,
            "window {window}"
        );
    }
}

#[test]
#[ignore = "Requires the pinned MBC3 clock software; run tests/scripts/run-mbc3-clock-software.ps1"]
fn the_test_build_seeds_its_save_exactly_as_its_source_says() {
    let cartridge = cartridge(TEST_BUILD);
    assert_eq!(
        cartridge.header().kind,
        CartridgeKind::Mbc3 {
            ram: RamSize::Kib8,
            battery: true,
            timer: true,
        }
    );
    assert_eq!(cartridge.header().title, None, "the title field is blank");
    assert_eq!(&cartridge.rom()[0x1569..0x1579], SECRET.as_bytes());

    let mut system = System::new(cartridge);
    run(&mut system, BOOT_FRAMES);
    let ram = system.cartridge().ram();
    // storage_init on a blank save: format (magic, count, epoch: 7 writes),
    // then the test seed (magic, count, epoch, 16 name and 32 secret bytes).
    let mut expected = vec![0u8; 0x2000];
    expected[..3].copy_from_slice(&[0xAA, 0x55, 0x01]);
    expected[3..7].copy_from_slice(&(BASE_EPOCH as u32).to_be_bytes());
    expected[8..8 + NAME.len()].copy_from_slice(NAME.as_bytes());
    expected[24..24 + SECRET.len()].copy_from_slice(SECRET.as_bytes());
    assert!(ram == expected.as_slice(), "SRAM: {:02X?}", &ram[..0x40]);
    assert_eq!(system.cartridge().ram_writes(), 7 + 2 + 1 + 4 + 16 + 32);
    // It only reads the clock: latching and register selects are not writes.
    let clock = system.cartridge().clock().unwrap();
    assert_eq!(clock.live.days_high & 0x40, 0, "never halted");
}

#[test]
#[ignore = "Requires the pinned MBC3 clock software; run tests/scripts/run-mbc3-clock-software.ps1"]
fn codes_follow_the_clock_through_every_register_and_while_running() {
    let table = author_table();
    let mut glyphs = Glyphs::default();
    let boot = seconds(BOOT_FRAMES);
    assert!(boot < 7.0, "the boot fits inside a window: {boot:.2} s");

    // Clocks loaded before the game starts, each a little into a window so
    // the boot stays inside it. Within six hours the author's table decides;
    // beyond it, the RFC TOTP (checked against the table above).
    let cases: [(&str, u64); 12] = [
        ("fresh", 0),
        ("seconds only", 4 * 30 + 2),
        ("minutes", 47 * 60 + 2),
        ("hours", 5 * 3_600 + 59 * 60 + 2),
        ("one day", 86_400 + 2),
        ("days low", 200 * 86_400 + 13 * 3_600 + 2),
        ("day 255, last window", 255 * 86_400 + 86_400 - 28),
        ("day 256: DH bit 0", 256 * 86_400 + 2),
        ("day 300", 300 * 86_400 + 7 * 3_600 + 31 * 60 + 2),
        ("day 511", 511 * 86_400 + 23 * 3_600 + 2),
        ("an odd minute", 3 * 86_400 + 11 * 3_600 + 37 * 60 + 32),
        ("another", 100 * 86_400 + 19 * 3_600 + 3 * 60 + 2),
    ];
    for (name, elapsed) in cases {
        let mut system = test_build_at(elapsed, false);
        run(&mut system, BOOT_FRAMES);
        let window = (elapsed as f64 + boot) as u64 / 30;
        assert_eq!(window, elapsed / 30, "{name}: the case stays in its window");
        let code = match table.get(window as usize) {
            Some(&code) => code,
            None => totp(BASE_EPOCH + window * 30),
        };
        let context = format!("{name} (elapsed {elapsed} s, window {window})");
        glyphs.expect(system.frame(), code, &context);
        println!("{context}: {code:06}");
    }

    // Running on from a fresh clock: at 20 s still window 0, at 45 s window 1.
    // A clock at twice or half the speed is in another window at one of them
    // (with time for the game's 45-frame redraw).
    let mut system = test_build_at(0, false);
    run(&mut system, (20.0 * FRAMES_PER_SECOND) as u32);
    glyphs.expect(system.frame(), table[0], "fresh, 20 s on");
    run(&mut system, (25.0 * FRAMES_PER_SECOND) as u32);
    glyphs.expect(system.frame(), table[1], "fresh, 45 s on");

    // Ticking across midnight into day 256 while the game runs: DL wraps and
    // DH bit 0 sets (the loaded day-256 case never ticks across it).
    let start = 256 * 86_400 - 3;
    let mut system = test_build_at(start, false);
    run(&mut system, BOOT_FRAMES);
    let window = (start as f64 + boot) as u64 / 30;
    assert_eq!(window, 256 * 86_400 / 30, "the first window of day 256");
    glyphs.expect(
        system.frame(),
        totp(BASE_EPOCH + window * 30),
        "ticked into day 256",
    );
    let clock = system.cartridge().clock().unwrap().live;
    assert_eq!((clock.days_low, clock.days_high), (0, 0x01), "day 256");

    glyphs.assert_complete();
}

#[test]
#[ignore = "Requires the pinned MBC3 clock software; run tests/scripts/run-mbc3-clock-software.ps1"]
fn a_halted_clock_freezes_the_code() {
    // DH bit 6 stops the clock; the game never writes it outside time-set.
    let table = author_table();
    let mut glyphs = Glyphs::default();
    let mut system = test_build_at(20, true);
    run(&mut system, BOOT_FRAMES);
    glyphs.expect(system.frame(), table[0], "halted at 20 s");
    run(&mut system, (15.0 * FRAMES_PER_SECOND) as u32);
    glyphs.expect(system.frame(), table[0], "halted, fifteen seconds on");
    let clock = system.cartridge().clock().unwrap();
    assert_eq!(
        clock.live,
        registers(20, true),
        "the registers did not move"
    );
}

#[test]
#[ignore = "Requires the pinned MBC3 clock software; run tests/scripts/run-mbc3-clock-software.ps1"]
fn advancing_the_clock_while_running_moves_the_code() {
    // System::advance_clock, as the frontend's wall-clock sync calls it.
    let table = author_table();
    let mut glyphs = Glyphs::default();
    let mut system = test_build_at(0, false);
    run(&mut system, BOOT_FRAMES);
    glyphs.expect(system.frame(), table[0], "boot");
    let mut elapsed = seconds(BOOT_FRAMES);
    // The game takes about 45 frames to hash a new window's code.
    const REDRAW: u32 = 120;

    // Each step aims at 15 s into a window, so the check stays inside it.
    for (name, target) in [
        ("an hour", 3_600 + 15u64),
        ("the table's last window", 719 * 30 + 15),
        ("past the table", 720 * 30 + 15),
        ("a year", 365 * 86_400 + 15),
        ("past day 511: the carry", 515 * 86_400 + 15),
    ] {
        let step = (target as f64 - elapsed - seconds(REDRAW)).round() as u64;
        system.advance_clock(step);
        run(&mut system, REDRAW);
        elapsed += step as f64 + seconds(REDRAW);
        assert_eq!(
            elapsed as u64 / 30,
            target / 30,
            "{name}: inside the window"
        );
        let clock = system.cartridge().clock().unwrap().live;
        let carry = clock.days_high & 0x80 != 0;
        // Past day 511 the counter wraps and only the carry remembers it: the
        // game ignores DH bit 7, so its time goes back by 512 days.
        let shown = elapsed as u64 - if carry { 512 * 86_400 } else { 0 };
        let window = shown / 30;
        let code = match table.get(window as usize) {
            Some(&code) => code,
            None => totp(BASE_EPOCH + window * 30),
        };
        let context = format!("after {name} (shown elapsed {shown} s, carry {carry})");
        glyphs.expect(system.frame(), code, &context);
        println!("{context}: {code:06}");
    }
    assert!(
        system.cartridge().clock().unwrap().live.days_high & 0x80 != 0,
        "the last step overflowed the day counter"
    );
}

#[test]
#[ignore = "Requires the pinned MBC3 clock software; run tests/scripts/run-mbc3-clock-software.ps1"]
fn the_release_build_formats_a_blank_save_and_waits_for_the_time() {
    // storage_init on a blank save writes magic AA 55, count 0 and base time 0
    // (src/storage.c), then main.c shows the welcome screen and waits for a
    // button before the time-set screen. Nothing else is written.
    let cartridge = cartridge(RELEASE_BUILD);
    assert_eq!(cartridge.header().kind, {
        CartridgeKind::Mbc3 {
            ram: RamSize::Kib8,
            battery: true,
            timer: true,
        }
    });
    assert_ne!(
        &cartridge.rom()[0x1569..0x1579],
        SECRET.as_bytes(),
        "no test seed"
    );
    let mut system = System::new(cartridge);
    run(&mut system, BOOT_FRAMES);
    let ram = system.cartridge().ram();
    let mut expected = vec![0u8; 0x2000];
    expected[..2].copy_from_slice(&[0xAA, 0x55]);
    assert!(ram == expected.as_slice(), "SRAM: {:02X?}", &ram[..0x10]);
    assert_eq!(system.cartridge().ram_writes(), 7);
    let waiting = system.frame().clone();
    run(&mut system, 120);
    assert_eq!(system.frame(), &waiting, "still on the welcome screen");
    assert_eq!(system.cartridge().ram_writes(), 7);
}
