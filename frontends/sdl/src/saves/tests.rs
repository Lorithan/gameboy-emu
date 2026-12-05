//! #92 C3 (frontend): save paths, autosave timing and the save file rules
//! (docs/tasks/MBC1.md, "C3 frontend test contract"). Written ahead of
//! implementation. Time is simulated with `Instant` arithmetic, so the tests
//! never sleep; files live in a scratch folder per test.

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use gameboy_emu::memory::{Cartridge, RamLengthError};

mod clock;

use super::{
    Autosave, MAX_DELAY, OpenError, QUIET, RETRY, SaveFile, save_path, temp_path, write_save,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

const NS: Duration = Duration::from_nanos(1);

/// Any wall time: only clock cartridges put it in the file (#99 G5).
fn wall() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_735_689_600)
}

struct ScratchDirectory(PathBuf);

impl ScratchDirectory {
    fn create() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "gameboy-emu-save-tests-{}-{}",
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

    fn rom(&self) -> PathBuf {
        self.0.join("game.gb")
    }

    fn save(&self) -> PathBuf {
        self.0.join("game.sav")
    }

    fn temp(&self) -> PathBuf {
        self.0.join("game.sav.tmp")
    }
}

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        // This directory was created exclusively by this test helper.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A 32 KiB cartridge (MBC1, MBC2, MBC3 or MBC5) of the given type and RAM code.
fn cartridge(cartridge_type: u8, ram_code: u8) -> Cartridge {
    let mut rom = vec![0; 0x8000];
    rom[0x0147] = cartridge_type;
    rom[0x0149] = ram_code;
    let sum: i32 = rom[0x0134..=0x014C]
        .iter()
        .map(|&byte| i32::from(byte))
        .sum();
    rom[0x014D] = (-sum - 25).rem_euclid(256) as u8;
    Cartridge::from_bytes(&rom).expect("valid synthetic cartridge")
}

/// MBC1+RAM+BATTERY with 8 KiB RAM.
fn battery() -> Cartridge {
    cartridge(0x03, 0x02)
}

fn save_bytes(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8 ^ 0x3C).collect()
}

/// Enables RAM and writes `value` at A000, as a game would.
fn write_ram(cartridge: &mut Cartridge, value: u8) {
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0xA000, value);
}

fn open(dir: &ScratchDirectory, cartridge: &mut Cartridge) -> SaveFile {
    SaveFile::open(&dir.rom(), cartridge)
        .expect("save opens")
        .expect("battery cartridge has a save file")
}

// --- paths -----------------------------------------------------------------

#[test]
fn the_save_sits_next_to_the_rom_with_the_same_stem() {
    let folder = Path::new("games").join("dmg.v2");
    for (rom, save) in [
        (folder.join("tobu.gb"), folder.join("tobu.sav")),
        (folder.join("Tobu.GBC"), folder.join("Tobu.sav")),
        (folder.join("my.game.gb"), folder.join("my.game.sav")),
        (folder.join("noextension"), folder.join("noextension.sav")),
        (PathBuf::from("tobu.gb"), PathBuf::from("tobu.sav")),
    ] {
        assert_eq!(save_path(&rom), save, "{}", rom.display());
    }
}

#[test]
fn the_temporary_file_adds_tmp_to_the_save_name() {
    let folder = Path::new("games");
    assert_eq!(
        temp_path(&folder.join("tobu.sav")),
        folder.join("tobu.sav.tmp")
    );
    assert_eq!(
        temp_path(&folder.join("my.game.sav")),
        folder.join("my.game.sav.tmp")
    );
}

// --- autosave timing -------------------------------------------------------

#[test]
fn the_timing_constants_are_as_agreed() {
    assert_eq!(QUIET, ms(2_000));
    assert_eq!(MAX_DELAY, ms(10_000));
    assert_eq!(RETRY, ms(10_000));
}

#[test]
fn nothing_is_due_until_the_count_changes() {
    let t = Instant::now();
    let mut autosave = Autosave::new(7);
    assert!(!autosave.due(t + ms(3_600_000)), "fresh");
    autosave.observe(7, t);
    assert!(!autosave.due(t + ms(3_600_000)), "same count as at load");
}

#[test]
fn a_save_is_due_once_writes_have_been_quiet_for_two_seconds() {
    let t = Instant::now();
    let mut autosave = Autosave::new(0);
    autosave.observe(1, t);
    assert!(!autosave.due(t));
    assert!(!autosave.due(t + QUIET - NS));
    assert!(autosave.due(t + QUIET));
    assert!(autosave.due(t + ms(3_600_000)), "stays due until saved");
}

#[test]
fn each_change_restarts_the_quiet_period() {
    let t = Instant::now();
    let mut autosave = Autosave::new(0);
    autosave.observe(1, t);
    autosave.observe(2, t + ms(1_500));
    assert!(!autosave.due(t + ms(2_000)), "1.5 s after the first");
    assert!(!autosave.due(t + ms(3_500) - NS));
    assert!(autosave.due(t + ms(3_500)));

    // Observing the same count again is not a change.
    autosave.observe(2, t + ms(3_400));
    assert!(autosave.due(t + ms(3_500)));
}

#[test]
fn constant_writes_still_save_ten_seconds_after_the_first_unsaved_change() {
    let t = Instant::now();
    let mut autosave = Autosave::new(0);
    // A game that writes RAM every half second.
    for step in 0..=19u64 {
        let now = t + ms(500 * step);
        autosave.observe(step + 1, now);
        assert!(!autosave.due(now), "step {step}");
    }
    autosave.observe(21, t + MAX_DELAY - NS);
    assert!(!autosave.due(t + MAX_DELAY - NS));
    autosave.observe(22, t + MAX_DELAY);
    assert!(autosave.due(t + MAX_DELAY), "cap reached");
}

#[test]
fn saving_clears_the_due_state_and_restarts_the_cap() {
    let t = Instant::now();
    let mut autosave = Autosave::new(0);
    autosave.observe(1, t);
    assert!(autosave.due(t + QUIET));
    autosave.saved();
    assert!(!autosave.due(t + ms(3_600_000)), "saved");
    autosave.observe(1, t + ms(4_000));
    assert!(!autosave.due(t + ms(3_600_000)), "nothing new");

    // The cap counts from the first change after the save.
    for step in 0..=10u64 {
        autosave.observe(2 + step, t + ms(5_000 + 1_000 * step));
    }
    assert!(!autosave.due(t + ms(15_000) - NS));
    assert!(autosave.due(t + ms(15_000)));
}

#[test]
fn after_a_failure_the_next_try_waits_ten_seconds() {
    let t = Instant::now();
    let mut autosave = Autosave::new(0);
    autosave.observe(1, t);
    assert!(autosave.due(t + QUIET));
    autosave.failed(t + QUIET);
    assert!(!autosave.due(t + QUIET), "just failed");

    // A change during the wait does not bring the retry forward.
    autosave.observe(2, t + ms(3_000));
    assert!(!autosave.due(t + ms(6_000)));
    assert!(!autosave.due(t + QUIET + RETRY - NS));
    assert!(autosave.due(t + QUIET + RETRY));

    // A later success clears the wait.
    autosave.saved();
    autosave.observe(3, t + ms(20_000));
    assert!(
        !autosave.due(t + ms(20_000)),
        "the quiet rule applies again"
    );
    assert!(!autosave.due(t + ms(20_000) + QUIET - NS));
    assert!(autosave.due(t + ms(20_000) + QUIET));
}

// --- writing ---------------------------------------------------------------

#[test]
fn write_save_creates_or_replaces_the_file_and_leaves_no_temporary() {
    let dir = ScratchDirectory::create();
    write_save(&dir.save(), &[1, 2, 3]).unwrap();
    assert_eq!(fs::read(dir.save()).unwrap(), [1, 2, 3]);
    assert!(!dir.temp().exists());

    // A temporary left by a crash is overwritten, and the save replaced.
    fs::write(dir.temp(), b"stale").unwrap();
    let data = save_bytes(0x2000);
    write_save(&dir.save(), &data).unwrap();
    assert_eq!(fs::read(dir.save()).unwrap(), data);
    assert!(!dir.temp().exists());
}

#[test]
fn a_failed_write_reports_an_error_and_removes_its_temporary() {
    let dir = ScratchDirectory::create();
    // A directory where the save should be: the rename cannot replace it.
    fs::create_dir(dir.save()).unwrap();
    assert!(write_save(&dir.save(), &[1, 2, 3]).is_err());
    assert!(dir.save().is_dir(), "left alone");
    assert!(!dir.temp().exists());
}

// --- opening ---------------------------------------------------------------

#[test]
fn cartridges_without_a_battery_have_no_save_file() {
    for (cartridge_type, ram_code) in [(0x00, 0x00), (0x01, 0x00), (0x02, 0x02), (0x02, 0x03)] {
        let dir = ScratchDirectory::create();
        let existing = save_bytes(0x2000);
        fs::write(dir.save(), &existing).unwrap();
        let mut cartridge = cartridge(cartridge_type, ram_code);
        let opened = SaveFile::open(&dir.rom(), &mut cartridge);
        assert!(
            matches!(opened, Ok(None)),
            "type {cartridge_type:02X}, RAM {ram_code:02X}: {opened:?}"
        );
        assert!(cartridge.ram().iter().all(|&b| b == 0), "not loaded");
        assert_eq!(fs::read(dir.save()).unwrap(), existing, "not touched");
    }
}

#[test]
fn a_missing_save_starts_with_fresh_ram_and_creates_nothing_until_written() {
    let dir = ScratchDirectory::create();
    let mut cartridge = battery();
    let mut save = open(&dir, &mut cartridge);
    assert_eq!(save.path(), dir.save());
    assert!(cartridge.ram().iter().all(|&b| b == 0));
    assert!(!dir.save().exists(), "opening creates no file");

    save.flush(&cartridge, wall()).unwrap();
    assert!(!dir.save().exists(), "nothing written, nothing saved");

    write_ram(&mut cartridge, 0x5A);
    save.flush(&cartridge, wall()).unwrap();
    assert_eq!(fs::read(dir.save()).unwrap(), cartridge.ram());
    assert!(!dir.temp().exists());
}

#[test]
fn a_save_of_the_right_size_is_loaded() {
    for (ram_code, len) in [(0x02, 0x2000), (0x03, 0x8000)] {
        let dir = ScratchDirectory::create();
        let data = save_bytes(len);
        fs::write(dir.save(), &data).unwrap();
        let mut cartridge = cartridge(0x03, ram_code);
        let _save = open(&dir, &mut cartridge);
        assert!(cartridge.ram() == data.as_slice(), "RAM {ram_code:02X}");
        assert_eq!(fs::read(dir.save()).unwrap(), data, "file unchanged");
    }
}

#[test]
fn a_save_of_the_wrong_size_is_neither_loaded_nor_kept_open() {
    for len in [0, 1, 0x1FFF, 0x2001, 0x8000] {
        let dir = ScratchDirectory::create();
        let data = save_bytes(len);
        fs::write(dir.save(), &data).unwrap();
        let mut cartridge = battery();
        match SaveFile::open(&dir.rom(), &mut cartridge) {
            Err(OpenError::WrongSize(error)) => assert_eq!(
                error,
                RamLengthError {
                    actual: len,
                    expected: 0x2000
                },
                "{len} bytes"
            ),
            other => panic!("{len} bytes: expected WrongSize, got {other:?}"),
        }
        assert!(
            cartridge.ram().iter().all(|&b| b == 0),
            "{len} bytes: not loaded"
        );
        assert_eq!(
            fs::read(dir.save()).unwrap(),
            data,
            "{len} bytes: untouched"
        );
    }
}

#[test]
fn an_unreadable_save_is_neither_loaded_nor_kept_open() {
    let dir = ScratchDirectory::create();
    fs::create_dir(dir.save()).unwrap(); // Exists, but cannot be read as a file.
    let mut cartridge = battery();
    let opened = SaveFile::open(&dir.rom(), &mut cartridge);
    assert!(
        matches!(opened, Err(OpenError::Unreadable(_))),
        "{opened:?}"
    );
    assert!(dir.save().is_dir(), "left alone");
}

/// #95 G1: MBC3 battery saves use the C3 path unchanged (docs/tasks/MAPPERS.md,
/// "Save API"); MBC3 without a battery has no save file.
#[test]
fn mbc3_saves_use_the_same_path_unchanged() {
    for (cartridge_type, ram_code) in [(0x11, 0x00), (0x12, 0x02), (0x12, 0x03)] {
        let dir = ScratchDirectory::create();
        let existing = save_bytes(0x8000);
        fs::write(dir.save(), &existing).unwrap();
        let mut cartridge = cartridge(cartridge_type, ram_code);
        let opened = SaveFile::open(&dir.rom(), &mut cartridge);
        assert!(
            matches!(opened, Ok(None)),
            "type {cartridge_type:02X}: {opened:?}"
        );
        assert_eq!(fs::read(dir.save()).unwrap(), existing, "not touched");
    }

    // MBC3+RAM+BATTERY with four RAM banks: load, play, flush.
    let dir = ScratchDirectory::create();
    let data = save_bytes(0x8000);
    fs::write(dir.save(), &data).unwrap();
    let mut mbc3 = cartridge(0x13, 0x03);
    let mut save = open(&dir, &mut mbc3);
    assert!(mbc3.ram() == data.as_slice(), "loaded");
    mbc3.write(0x0000, 0x0A);
    mbc3.write(0x4000, 0x03);
    assert_eq!(mbc3.read(0xA000), data[0x6000], "bank 3 visible");
    mbc3.write(0x4000, 0x02);
    mbc3.write(0xA000, !data[0x4000]);
    save.flush(&mbc3, wall()).unwrap();
    let written = fs::read(dir.save()).unwrap();
    assert_eq!(written, mbc3.ram());
    assert_eq!(written[0x4000], !data[0x4000], "bank 2, A000");
    assert!(!dir.temp().exists());

    // A save of the wrong size is refused and kept.
    let dir = ScratchDirectory::create();
    fs::write(dir.save(), save_bytes(0x2000)).unwrap();
    let mut mbc3 = cartridge(0x13, 0x03);
    match SaveFile::open(&dir.rom(), &mut mbc3) {
        Err(OpenError::WrongSize(error)) => assert_eq!(
            error,
            RamLengthError {
                actual: 0x2000,
                expected: 0x8000
            }
        ),
        other => panic!("expected WrongSize, got {other:?}"),
    }
    assert_eq!(fs::read(dir.save()).unwrap(), save_bytes(0x2000));
}

/// #96 G2: MBC5 battery saves use the C3 path unchanged, up to 128 KiB
/// (docs/tasks/MAPPERS.md, "Save API"); MBC5 without a battery has no save
/// file.
#[test]
fn mbc5_saves_use_the_same_path_unchanged() {
    for (cartridge_type, ram_code) in [(0x19, 0x00), (0x1A, 0x02), (0x1A, 0x04)] {
        let dir = ScratchDirectory::create();
        let existing = save_bytes(0x2_0000);
        fs::write(dir.save(), &existing).unwrap();
        let mut cartridge = cartridge(cartridge_type, ram_code);
        let opened = SaveFile::open(&dir.rom(), &mut cartridge);
        assert!(
            matches!(opened, Ok(None)),
            "type {cartridge_type:02X}: {opened:?}"
        );
        assert_eq!(fs::read(dir.save()).unwrap(), existing, "not touched");
    }

    // MBC5+RAM+BATTERY with sixteen RAM banks: load, play, flush.
    let dir = ScratchDirectory::create();
    let data = save_bytes(0x2_0000);
    fs::write(dir.save(), &data).unwrap();
    let mut mbc5 = cartridge(0x1B, 0x04);
    let mut save = open(&dir, &mut mbc5);
    assert!(mbc5.ram() == data.as_slice(), "loaded");
    mbc5.write(0x0000, 0x0A);
    mbc5.write(0x4000, 0x0F);
    assert_eq!(mbc5.read(0xA000), data[0x1_E000], "bank 15 visible");
    mbc5.write(0xBFFF, !data[0x1_FFFF]);
    save.flush(&mbc5, wall()).unwrap();
    let written = fs::read(dir.save()).unwrap();
    assert_eq!(written, mbc5.ram());
    assert_eq!(written.len(), 0x2_0000);
    assert_eq!(written[0x1_FFFF], !data[0x1_FFFF], "bank 15, BFFF");
    assert!(!dir.temp().exists());

    // A 64 KiB save is the wrong size for 128 KiB: refused and kept.
    let dir = ScratchDirectory::create();
    fs::write(dir.save(), save_bytes(0x1_0000)).unwrap();
    let mut mbc5 = cartridge(0x1B, 0x04);
    match SaveFile::open(&dir.rom(), &mut mbc5) {
        Err(OpenError::WrongSize(error)) => assert_eq!(
            error,
            RamLengthError {
                actual: 0x1_0000,
                expected: 0x2_0000
            }
        ),
        other => panic!("expected WrongSize, got {other:?}"),
    }
    assert_eq!(fs::read(dir.save()).unwrap(), save_bytes(0x1_0000));
}

/// #100 G6: MBC2+BATTERY saves its 512 four-bit cells through the C3 path
/// unchanged (docs/tasks/MAPPERS.md, "G6 test contract"); MBC2 without a
/// battery has no save file.
#[test]
fn mbc2_saves_use_the_same_path_unchanged() {
    let dir = ScratchDirectory::create();
    fs::write(dir.save(), save_bytes(0x200)).unwrap();
    let mut no_battery = cartridge(0x05, 0x00);
    let opened = SaveFile::open(&dir.rom(), &mut no_battery);
    assert!(matches!(opened, Ok(None)), "type 05: {opened:?}");
    assert_eq!(fs::read(dir.save()).unwrap(), save_bytes(0x200));

    // A save from another emulator, upper nibbles set: load, play, flush.
    let dir = ScratchDirectory::create();
    let data = save_bytes(0x200);
    assert!(data.iter().any(|&byte| byte & 0xF0 != 0));
    fs::write(dir.save(), &data).unwrap();
    let mut mbc2 = cartridge(0x06, 0x00);
    let mut save = open(&dir, &mut mbc2);
    let cells: Vec<u8> = data.iter().map(|&byte| byte & 0x0F).collect();
    assert!(mbc2.ram() == cells.as_slice(), "loaded as nibbles");
    mbc2.write(0x0000, 0x0A);
    assert_eq!(mbc2.read(0xA1FF), 0xF0 | cells[0x1FF]);
    mbc2.write(0xBFFF, !cells[0x1FF]); // the last cell, through its last echo
    save.flush(&mbc2, wall()).unwrap();
    let written = fs::read(dir.save()).unwrap();
    assert_eq!(written, mbc2.ram());
    assert_eq!(written.len(), 0x200, "no footer");
    assert_eq!(written[0x1FF], !cells[0x1FF] & 0x0F);
    assert!(written[..0x1FF] == cells[..0x1FF]);
    assert!(!dir.temp().exists());

    // An 8 KiB save is the wrong size: refused and kept.
    let dir = ScratchDirectory::create();
    fs::write(dir.save(), save_bytes(0x2000)).unwrap();
    let mut mbc2 = cartridge(0x06, 0x00);
    match SaveFile::open(&dir.rom(), &mut mbc2) {
        Err(OpenError::WrongSize(error)) => assert_eq!(
            error,
            RamLengthError {
                actual: 0x2000,
                expected: 0x200
            }
        ),
        other => panic!("expected WrongSize, got {other:?}"),
    }
    assert_eq!(fs::read(dir.save()).unwrap(), save_bytes(0x2000));
}

#[test]
fn open_errors_describe_the_problem() {
    let wrong = OpenError::WrongSize(RamLengthError {
        actual: 100,
        expected: 8192,
    });
    let message = wrong.to_string();
    assert!(
        message.contains("100") && message.contains("8192"),
        "{message}"
    );

    let unreadable = OpenError::Unreadable(io::Error::other("synthetic failure"));
    let message = unreadable.to_string();
    assert!(message.contains("synthetic failure"), "{message}");
}

// --- saving while running --------------------------------------------------

#[test]
fn tick_writes_only_when_the_autosave_is_due() {
    let dir = ScratchDirectory::create();
    let mut cartridge = battery();
    let mut save = open(&dir, &mut cartridge);
    let t = Instant::now();

    assert!(
        !save.tick(&cartridge, t, wall()).unwrap(),
        "nothing written yet"
    );
    write_ram(&mut cartridge, 0x11);
    assert!(
        !save.tick(&cartridge, t + ms(100), wall()).unwrap(),
        "change noticed"
    );
    assert!(
        !save
            .tick(&cartridge, t + ms(100) + QUIET - NS, wall())
            .unwrap()
    );
    assert!(!dir.save().exists());

    assert!(
        save.tick(&cartridge, t + ms(100) + QUIET, wall()).unwrap(),
        "due"
    );
    assert_eq!(fs::read(dir.save()).unwrap(), cartridge.ram());
    assert!(!dir.temp().exists());
    assert!(
        !save.tick(&cartridge, t + ms(3_600_000), wall()).unwrap(),
        "saved"
    );

    // The next change is saved too, over the first file.
    write_ram(&mut cartridge, 0x22);
    assert!(!save.tick(&cartridge, t + ms(10_000), wall()).unwrap());
    assert!(
        save.tick(&cartridge, t + ms(10_000) + QUIET, wall())
            .unwrap()
    );
    assert_eq!(fs::read(dir.save()).unwrap(), cartridge.ram());
}

#[test]
fn nothing_is_rewritten_without_new_ram_writes() {
    let dir = ScratchDirectory::create();
    fs::write(dir.save(), save_bytes(0x2000)).unwrap();
    let mut cartridge = battery();
    let mut save = open(&dir, &mut cartridge);

    // Changed on disk behind our back: a write would undo this.
    fs::write(dir.save(), b"marker").unwrap();
    let t = Instant::now();
    assert!(!save.tick(&cartridge, t, wall()).unwrap());
    assert!(!save.tick(&cartridge, t + ms(3_600_000), wall()).unwrap());
    save.flush(&cartridge, wall()).unwrap();
    assert_eq!(fs::read(dir.save()).unwrap(), b"marker");

    // RAM reads and register writes are not RAM writes.
    cartridge.write(0x0000, 0x0A);
    cartridge.write(0x4000, 0x01);
    cartridge.read(0xA000);
    save.flush(&cartridge, wall()).unwrap();
    assert_eq!(fs::read(dir.save()).unwrap(), b"marker");
}

#[test]
fn flush_writes_what_tick_has_not_saved_yet() {
    let dir = ScratchDirectory::create();
    let mut cartridge = battery();
    let mut save = open(&dir, &mut cartridge);
    let t = Instant::now();

    write_ram(&mut cartridge, 0x33);
    save.tick(&cartridge, t, wall()).unwrap(); // noticed, not yet due
    write_ram(&mut cartridge, 0x44); // not even noticed
    save.flush(&cartridge, wall()).unwrap();
    assert_eq!(fs::read(dir.save()).unwrap(), cartridge.ram());
    assert_eq!(fs::read(dir.save()).unwrap()[0], 0x44);

    // Once flushed, nothing more is due.
    fs::write(dir.save(), b"marker").unwrap();
    assert!(!save.tick(&cartridge, t + ms(3_600_000), wall()).unwrap());
    save.flush(&cartridge, wall()).unwrap();
    assert_eq!(fs::read(dir.save()).unwrap(), b"marker");
}

#[test]
fn a_failed_autosave_is_reported_and_retried_ten_seconds_later() {
    let dir = ScratchDirectory::create();
    let mut cartridge = battery();
    let mut save = open(&dir, &mut cartridge);
    let t = Instant::now();

    fs::create_dir(dir.save()).unwrap(); // The save cannot be written.
    write_ram(&mut cartridge, 0x55);
    save.tick(&cartridge, t, wall()).unwrap();
    assert!(
        save.tick(&cartridge, t + QUIET, wall()).is_err(),
        "reported"
    );
    assert!(!dir.temp().exists());

    fs::remove_dir(dir.save()).unwrap(); // The problem goes away.
    assert!(
        !save
            .tick(&cartridge, t + QUIET + ms(5_000), wall())
            .unwrap(),
        "waiting"
    );
    assert!(!dir.save().exists());
    assert!(
        save.tick(&cartridge, t + QUIET + RETRY, wall()).unwrap(),
        "retried"
    );
    assert_eq!(fs::read(dir.save()).unwrap(), cartridge.ram());
}

#[test]
fn a_failed_flush_is_reported_and_leaves_no_temporary() {
    let dir = ScratchDirectory::create();
    let mut cartridge = battery();
    let mut save = open(&dir, &mut cartridge);
    fs::create_dir(dir.save()).unwrap();
    write_ram(&mut cartridge, 0x66);
    assert!(save.flush(&cartridge, wall()).is_err());
    assert!(dir.save().is_dir());
    assert!(!dir.temp().exists());
}
