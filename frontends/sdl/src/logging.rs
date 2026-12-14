use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

use log::{Level, LevelFilter};
use sdl3::{
    filesystem::get_pref_path,
    messagebox::{MessageBoxFlag, show_simple_message_box},
    video::Window,
};

const LOG_FILE: &str = "gameboy-emu.log";
const OLD_LOG_FILE: &str = "gameboy-emu.old.log";

pub fn format_line(elapsed: Duration, level: Level, target: &str, message: &str) -> String {
    let prefix = format!("[{:>9.3}] {level:<5} {target}  ", elapsed.as_secs_f64());
    let indent = " ".repeat(prefix.len());

    let mut line = prefix;
    for (i, part) in message.lines().enumerate() {
        if i > 0 {
            line.push('\n');
            line.push_str(&indent);
        }
        line.push_str(part);
    }
    line
}

/// Keeps the previous run's log as the old log, replacing any older one, and
/// opens the log for appending. If the previous log can't be renamed, it is
/// appended to, and the returned warning says why.
pub fn open_log(dir: &Path) -> io::Result<(File, Option<String>)> {
    let file_path = dir.join(LOG_FILE);

    let warning = match fs::rename(&file_path, dir.join(OLD_LOG_FILE)) {
        Ok(()) => None,
        // No previous log: nothing to keep.
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => Some(e.to_string()),
    };

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file_path)?;

    Ok((file, warning))
}

/// Starts logging: the log file beside settings.toml when it can be opened,
/// stderr in debug builds, and the panic hook. Returns the log's path, and a
/// notice to show when there is no log file.
pub fn setup_logger() -> (Option<PathBuf>, Option<String>) {
    let start = Instant::now();

    let opened = match get_pref_path("", "gameboy-emu") {
        Ok(dir) => open_log(&dir)
            .map(|(file, warning)| (dir.join(LOG_FILE), file, warning))
            .map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };

    let own = if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };

    let mut dispatch = fern::Dispatch::new()
        .format(move |out, message, record| {
            out.finish(format_args!(
                "{}",
                format_line(
                    start.elapsed(),
                    record.level(),
                    record.target(),
                    &message.to_string()
                )
            ))
        })
        .level(LevelFilter::Warn)
        .level_for("gameboy_sdl", own)
        .level_for("gameboy_emu", own);

    if cfg!(debug_assertions) {
        dispatch = dispatch.chain(io::stderr());
    }

    let (path, warning, notice) = match opened {
        Ok((path, file, warning)) => {
            dispatch = dispatch.chain(file);
            (Some(path), warning, None)
        }
        Err(e) => (None, None, Some(format!("No log file: {e}"))),
    };

    // Fails only if a logger is already installed; main calls this once.
    let _ = dispatch.apply();

    let build = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    log::info!(
        "gameboy-emu {} ({build}) started {}",
        env!("CARGO_PKG_VERSION"),
        humantime::format_rfc3339_seconds(SystemTime::now())
    );
    match &path {
        Some(path) => log::info!("log file: {}", path.display()),
        None => log::warn!("{}", notice.as_deref().unwrap_or_default()),
    }
    log::info!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    if let Some(warning) = warning {
        log::warn!("previous log not kept: {warning}");
    }

    install_panic_hook(path.clone());

    (path, notice)
}

fn install_panic_hook(log_path: Option<PathBuf>) {
    let default_hook = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |info| {
        let message = info.payload_as_str().unwrap_or("(no message)");
        let location = info
            .location()
            .map(ToString::to_string)
            .unwrap_or_else(|| String::from("an unknown place"));
        log::error!("panicked at {location}: {message}");

        if cfg!(debug_assertions) {
            default_hook(info);
        } else {
            let text = match &log_path {
                Some(path) => format!(
                    "gameboy-emu stopped unexpectedly: {message}\n\nDetails are in {}",
                    path.display()
                ),
                None => format!("gameboy-emu stopped unexpectedly: {message}"),
            };
            let _ = show_simple_message_box(
                MessageBoxFlag::ERROR,
                "gameboy-emu",
                &text,
                None::<&Window>,
            );
        }
    }));
}

#[cfg(test)]
mod tests;
