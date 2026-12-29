//! #124 G3: the library scan (docs/tasks/GUI.md, "G3 decisions" 3-9).
//! Written ahead of implementation.
//!
//! `scan(folder)` walks a folder and its subfolders and gives the games it
//! found, sorted, with the subfolders it could not read and whether it
//! stopped at the entry limit. A folder that is missing, is not a folder or
//! cannot be read is an error. Every file here is generated in a temporary
//! folder by `rom`: a header with a correct checksum, sized to match it.
//! No ROM is read.
//!
//! - A game is a `.gb` or `.gbc` file (any case) whose first 0x150 bytes
//!   hold a header with a correct checksum. A file too short for a header or
//!   with a bad checksum is not listed, and neither is any other extension.
//! - A listed game is playable, or greyed with a reason: Game Boy Color only,
//!   an unsupported cartridge type (with its code), an invalid header (size
//!   codes, or a combination the core refuses), a file length that is not
//!   the header's ROM size, or a file that could not be read.
//! - `name` is the file name without its extension; `folder` is the
//!   subfolder relative to the scanned folder, `None` at the top.
//! - Subfolders are scanned up to `MAX_DEPTH` (8) levels below the folder.
//!   Linked folders (junctions here) are not entered, but the scanned folder
//!   may be one. A subfolder that cannot be read is skipped and named.
//! - The scan stops after `MAX_ENTRIES` (10,000) entries, files and folders
//!   alike, counted across every folder, and says so.
//! - Order: by name, case-insensitively; ties by folder (the top first),
//!   then extension, then the exact path (a tie NTFS cannot hold, so not
//!   tested). Greyed games sort with the rest.

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

use super::{Game, MAX_DEPTH, MAX_ENTRIES, Scan, Unplayable, scan};

struct ScratchDirectory(PathBuf);

impl ScratchDirectory {
    fn create() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "gameboy-emu-library-tests-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create scratch directory: {error}"),
            }
        }
    }

    /// Writes `bytes` at `relative`, creating its folders.
    fn file(&self, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    fn game(&self, relative: &str) -> PathBuf {
        self.file(relative, &rom(Rom::default()))
    }

    fn scan(&self) -> Scan {
        scan(&self.0).expect("the folder scans")
    }
}

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A header's fields; the rest of the file is zeros. The default is a
/// 32 KiB ROM-only game.
#[derive(Clone, Copy, Default)]
struct Rom {
    cgb: u8,
    kind: u8,
    rom_code: u8,
    ram_code: u8,
    /// The file's length; `None` is the header's ROM size.
    len: Option<usize>,
    /// Added to the correct checksum.
    checksum_error: u8,
}

fn rom(rom: Rom) -> Vec<u8> {
    // Codes past 8 are not sizes; the file is 32 KiB then.
    let rom_len = if rom.rom_code <= 8 {
        (32 * 1024) << rom.rom_code
    } else {
        32 * 1024
    };
    let mut bytes = vec![0u8; rom.len.unwrap_or(rom_len).max(0x150)];
    bytes[0x134..0x13B].copy_from_slice(b"LIBTEST");
    bytes[0x143] = rom.cgb;
    bytes[0x147] = rom.kind;
    bytes[0x148] = rom.rom_code;
    bytes[0x149] = rom.ram_code;
    let mut checksum = 0u8;
    for byte in &bytes[0x134..=0x14C] {
        checksum = checksum.wrapping_sub(*byte).wrapping_sub(1);
    }
    bytes[0x14D] = checksum.wrapping_add(rom.checksum_error);
    if let Some(len) = rom.len {
        bytes.truncate(len);
    }
    bytes
}

fn names(scan: &Scan) -> Vec<&str> {
    scan.games.iter().map(|game| game.name.as_str()).collect()
}

fn only(scan: &Scan) -> &Game {
    assert_eq!(scan.games.len(), 1, "{:?}", scan.games);
    &scan.games[0]
}

/// The one game a file with this header gives, or `None` if it is not listed.
fn listed_as(header: Rom) -> Option<Option<Unplayable>> {
    let dir = ScratchDirectory::create();
    dir.file("game.gb", &rom(header));
    let scan = dir.scan();
    assert!(scan.games.len() <= 1);
    scan.games.first().map(|game| game.unplayable)
}

#[test]
fn an_empty_folder_has_no_games() {
    let dir = ScratchDirectory::create();
    assert_eq!(dir.scan(), Scan::default());
}

#[test]
fn gb_and_gbc_files_are_listed_in_any_case() {
    let dir = ScratchDirectory::create();
    for name in ["a.gb", "b.gbc", "c.GB", "d.GBC", "e.Gb", "f.gBc"] {
        dir.game(name);
    }
    assert_eq!(names(&dir.scan()), ["a", "b", "c", "d", "e", "f"]);
}

#[test]
fn other_files_are_not_listed_even_with_a_header() {
    let dir = ScratchDirectory::create();
    for name in [
        "a.sav", "b.txt", "c.gba", "d.zip", "e", "gb", ".gb.bak", "f.gb.zip", "g.sgb", "h.cgb",
    ] {
        dir.game(name);
    }
    assert_eq!(dir.scan(), Scan::default());
}

#[test]
fn a_file_too_short_for_a_header_is_not_listed() {
    let dir = ScratchDirectory::create();
    dir.file("empty.gb", &[]);
    dir.file("short.gb", &rom(Rom::default())[..0x14F]);
    dir.file("tiny.gbc", &[0x00; 16]);
    assert_eq!(dir.scan(), Scan::default());
}

#[test]
fn a_bad_header_checksum_is_not_listed() {
    for error in [1, 0x80, 0xFF] {
        assert_eq!(
            listed_as(Rom {
                checksum_error: error,
                ..Rom::default()
            }),
            None,
            "{error}"
        );
    }
}

#[test]
fn a_supported_cartridge_is_playable() {
    for (kind, rom_code, ram_code) in [
        (0x00, 0x00, 0x00), // ROM only
        (0x01, 0x01, 0x00), // MBC1
        (0x03, 0x02, 0x02), // MBC1+RAM+BATTERY
        (0x06, 0x01, 0x00), // MBC2+BATTERY
        (0x10, 0x05, 0x03), // MBC3+TIMER+RAM+BATTERY
        (0x1B, 0x06, 0x04), // MBC5+RAM+BATTERY
    ] {
        let header = Rom {
            kind,
            rom_code,
            ram_code,
            ..Rom::default()
        };
        assert_eq!(listed_as(header), Some(None), "type {kind:#04X}");
    }
}

#[test]
fn a_color_compatible_game_is_playable() {
    let header = Rom {
        cgb: 0x80,
        ..Rom::default()
    };
    assert_eq!(listed_as(header), Some(None));
}

#[test]
fn a_color_only_game_is_greyed() {
    for cgb in [0xC0, 0x84] {
        let header = Rom {
            cgb,
            ..Rom::default()
        };
        assert_eq!(
            listed_as(header),
            Some(Some(Unplayable::ColorOnly)),
            "{cgb:#04X}"
        );
    }
}

#[test]
fn an_unsupported_cartridge_type_is_greyed_with_its_code() {
    for kind in [0x04, 0x20, 0x22, 0xFC, 0xFF] {
        let header = Rom {
            kind,
            ..Rom::default()
        };
        assert_eq!(
            listed_as(header),
            Some(Some(Unplayable::UnsupportedType(kind))),
            "{kind:#04X}"
        );
    }
}

#[test]
fn an_invalid_header_is_greyed() {
    for (kind, rom_code, ram_code, what) in [
        (0x00, 0x09, 0x00, "an unknown ROM size code"),
        (0x00, 0x00, 0x01, "an unknown RAM size code"),
        (0x00, 0x01, 0x00, "ROM only with 64 KiB"),
        (0x01, 0x07, 0x00, "MBC1 with 4 MiB"),
        (0x02, 0x00, 0x00, "MBC1+RAM without RAM"),
    ] {
        let header = Rom {
            kind,
            rom_code,
            ram_code,
            ..Rom::default()
        };
        assert_eq!(
            listed_as(header),
            Some(Some(Unplayable::InvalidHeader)),
            "{what}"
        );
    }
}

#[test]
fn a_file_whose_length_is_not_the_headers_rom_size_is_greyed() {
    for len in [0x150, 32 * 1024 - 1, 32 * 1024 + 1, 64 * 1024] {
        let header = Rom {
            len: Some(len),
            ..Rom::default()
        };
        assert_eq!(
            listed_as(header),
            Some(Some(Unplayable::SizeMismatch)),
            "{len}"
        );
    }
}

#[cfg(windows)]
#[test]
fn a_file_that_cannot_be_read_is_greyed() {
    use std::os::windows::fs::OpenOptionsExt;

    let dir = ScratchDirectory::create();
    let path = dir.game("locked.gb");
    // No sharing: the scan cannot open the file while this handle is open.
    let _lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    let scan = dir.scan();
    assert_eq!(only(&scan).unplayable, Some(Unplayable::Unreadable));
    assert_eq!(only(&scan).name, "locked");
}

#[test]
fn the_reasons_read_as_agreed() {
    for (reason, text) in [
        (Unplayable::ColorOnly, "Game Boy Color only"),
        (
            Unplayable::UnsupportedType(0x22),
            "Unsupported cartridge (type 0x22)",
        ),
        (
            Unplayable::UnsupportedType(0xFC),
            "Unsupported cartridge (type 0xFC)",
        ),
        (
            Unplayable::UnsupportedType(0x04),
            "Unsupported cartridge (type 0x04)",
        ),
        (Unplayable::InvalidHeader, "Invalid cartridge header"),
        (
            Unplayable::SizeMismatch,
            "File size doesn't match its header",
        ),
        (Unplayable::Unreadable, "Could not be read"),
    ] {
        assert_eq!(reason.to_string(), text);
    }
}

#[test]
fn a_game_has_its_path_its_name_without_the_extension_and_no_folder_at_the_top() {
    let dir = ScratchDirectory::create();
    let path = dir.game("Super Game.v1.2.gbc");
    let scan = dir.scan();
    let game = only(&scan);
    assert_eq!(game.path, path);
    assert_eq!(game.name, "Super Game.v1.2");
    assert_eq!(game.folder, None);
    assert_eq!(game.unplayable, None);
}

#[test]
fn a_game_in_a_subfolder_has_the_folder_relative_to_the_library() {
    let dir = ScratchDirectory::create();
    let path = dir.game("Homebrew/Puzzle/Adjustris.gb");
    let scan = dir.scan();
    let game = only(&scan);
    assert_eq!(game.path, path);
    assert_eq!(game.name, "Adjustris");
    assert_eq!(
        game.folder.as_deref(),
        Some(Path::new("Homebrew").join("Puzzle").as_path())
    );
}

#[test]
fn a_folder_named_like_a_rom_is_entered_not_listed() {
    let dir = ScratchDirectory::create();
    dir.game("Pack.gb/inner.gb");
    let scan = dir.scan();
    assert_eq!(only(&scan).name, "inner");
    assert_eq!(only(&scan).folder.as_deref(), Some(Path::new("Pack.gb")));
}

#[test]
fn subfolders_are_scanned_to_eight_levels_and_no_deeper() {
    assert_eq!(MAX_DEPTH, 8);
    let dir = ScratchDirectory::create();
    let mut relative = String::new();
    for level in 0..=MAX_DEPTH + 1 {
        dir.game(&format!("{relative}level{level}.gb"));
        relative.push_str(&format!("{level}/"));
    }
    let scan = dir.scan();
    let expected: Vec<String> = (0..=MAX_DEPTH)
        .map(|level| format!("level{level}"))
        .collect();
    assert_eq!(names(&scan), expected);
    assert!(scan.skipped.is_empty(), "too deep is not skipped");
    assert!(!scan.stopped);
}

/// Makes a junction at `link` to `target`; junctions need no privileges.
#[cfg(windows)]
fn junction(link: &Path, target: &Path) {
    let status = Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(link)
        .arg(target)
        .output()
        .expect("cmd runs");
    assert!(status.status.success(), "mklink /J: {status:?}");
}

#[cfg(windows)]
#[test]
fn a_linked_folder_is_not_entered() {
    let dir = ScratchDirectory::create();
    let outside = ScratchDirectory::create();
    outside.game("outside.gb");
    dir.game("inside.gb");
    junction(&dir.0.join("link"), &outside.0);
    // A link back to the library itself would loop if followed.
    junction(&dir.0.join("loop"), &dir.0);
    let scan = dir.scan();
    assert_eq!(names(&scan), ["inside"]);
    assert!(scan.skipped.is_empty());
    assert!(!scan.stopped);
}

#[cfg(windows)]
#[test]
fn the_library_folder_may_itself_be_a_link() {
    let dir = ScratchDirectory::create();
    let real = ScratchDirectory::create();
    real.game("Sub/game.gb");
    let link = dir.0.join("library");
    junction(&link, &real.0);
    let scan = scan(&link).expect("the link scans");
    assert_eq!(names(&scan), ["game"]);
    assert_eq!(only(&scan).folder.as_deref(), Some(Path::new("Sub")));
    assert!(only(&scan).path.starts_with(&link), "paths keep the link");
}

/// Denies everyone the listing of `folder` until dropped.
#[cfg(windows)]
struct Denied(PathBuf);

#[cfg(windows)]
impl Denied {
    fn new(folder: &Path) -> Self {
        let output = Command::new("icacls")
            .arg(folder)
            .arg("/deny")
            .arg("*S-1-1-0:(RD)")
            .output()
            .expect("icacls runs");
        assert!(output.status.success(), "icacls /deny: {output:?}");
        Self(folder.to_path_buf())
    }
}

#[cfg(windows)]
impl Drop for Denied {
    fn drop(&mut self) {
        let _ = Command::new("icacls")
            .arg(&self.0)
            .arg("/remove:d")
            .arg("*S-1-1-0")
            .output();
    }
}

#[cfg(windows)]
#[test]
fn a_subfolder_that_cannot_be_read_is_skipped_and_named() {
    let dir = ScratchDirectory::create();
    dir.game("a.gb");
    dir.game("Locked/hidden.gb");
    dir.game("Open/b.gb");
    let locked = dir.0.join("Locked");
    let _denied = Denied::new(&locked);
    let scan = dir.scan();
    assert_eq!(names(&scan), ["a", "b"]);
    assert_eq!(scan.skipped, [locked]);
    assert!(!scan.stopped);
}

#[cfg(windows)]
#[test]
fn a_library_folder_that_cannot_be_read_is_an_error() {
    let dir = ScratchDirectory::create();
    dir.game("a.gb");
    let _denied = Denied::new(&dir.0);
    let error = scan(&dir.0).expect_err("unreadable");
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn a_missing_folder_is_an_error_and_creates_nothing() {
    let dir = ScratchDirectory::create();
    let missing = dir.0.join("gone");
    let error = scan(&missing).expect_err("missing");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert!(!missing.exists());
}

#[test]
fn a_file_given_as_the_folder_is_an_error() {
    let dir = ScratchDirectory::create();
    let file = dir.game("game.gb");
    assert!(scan(&file).is_err());
}

#[test]
fn the_scan_stops_after_ten_thousand_entries() {
    assert_eq!(MAX_ENTRIES, 10_000);
    let dir = ScratchDirectory::create();
    // 9,997 other files, a game, a folder and the game in it: exactly the limit.
    for i in 0..MAX_ENTRIES - 3 {
        dir.file(&format!("{i}.txt"), &[]);
    }
    dir.game("top.gb");
    dir.game("Sub/inner.gb");
    let scan = dir.scan();
    assert!(!scan.stopped, "10,000 entries are scanned whole");
    assert_eq!(names(&scan), ["inner", "top"]);

    dir.file("one more.txt", &[]);
    let scan = dir.scan();
    assert!(scan.stopped, "the 10,001st entry stops it");
    assert!(scan.games.len() <= 2);
}

#[test]
fn games_are_sorted_by_name_ignoring_case() {
    let dir = ScratchDirectory::create();
    for name in [
        "zelda.gb",
        "Banjo.gb",
        "apple.gbc",
        "Cat.gb",
        "bandit.gb",
        "ábc.gb",
    ] {
        dir.game(name);
    }
    assert_eq!(
        names(&dir.scan()),
        ["apple", "bandit", "Banjo", "Cat", "zelda", "ábc"]
    );
}

#[test]
fn numbers_sort_as_text() {
    let dir = ScratchDirectory::create();
    for name in ["Game 2.gb", "Game 10.gb", "Game 1.gb"] {
        dir.game(name);
    }
    assert_eq!(names(&dir.scan()), ["Game 1", "Game 10", "Game 2"]);
}

#[test]
fn the_name_sorts_before_the_folder() {
    let dir = ScratchDirectory::create();
    dir.game("A/zebra.gb");
    dir.game("Z/apple.gb");
    dir.game("middle.gb");
    assert_eq!(names(&dir.scan()), ["apple", "middle", "zebra"]);
}

#[test]
fn ties_go_by_folder_with_the_top_first_then_extension_then_path() {
    let dir = ScratchDirectory::create();
    let paths = [
        dir.game("b/Tetris.gb"),
        dir.game("Tetris.gbc"),
        dir.game("A/tetris.gb"),
        dir.game("Tetris.gb"),
        dir.game("a2/TETRIS.gb"),
    ];
    let scan = dir.scan();
    let order: Vec<&PathBuf> = scan.games.iter().map(|game| &game.path).collect();
    assert_eq!(
        order,
        [&paths[3], &paths[1], &paths[2], &paths[4], &paths[0]]
    );
}

#[test]
fn greyed_games_sort_with_the_rest() {
    let dir = ScratchDirectory::create();
    dir.game("a.gb");
    dir.file(
        "b.gb",
        &rom(Rom {
            cgb: 0xC0,
            ..Rom::default()
        }),
    );
    dir.game("c.gb");
    let scan = dir.scan();
    assert_eq!(names(&scan), ["a", "b", "c"]);
    assert_eq!(scan.games[1].unplayable, Some(Unplayable::ColorOnly));
}

mod background;
