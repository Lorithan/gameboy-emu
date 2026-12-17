#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{error::Error, path::Path, process::ExitCode};

use gameboy_sdl::{Application, setup_logger};
use sdl3::{
    messagebox::{MessageBoxFlag, show_simple_message_box},
    video::Window,
};

fn main() -> ExitCode {
    let (log_path, log_notice) = setup_logger();

    match run_application(log_notice) {
        Ok(()) => {
            log::info!("exited normally");
            ExitCode::SUCCESS
        }
        Err(e) => {
            log::error!("could not run: {e}");
            show_failure(&e.to_string(), log_path.as_deref());
            ExitCode::FAILURE
        }
    }
}

/// Builds and runs the app. It is dropped before this returns, so the
/// session's statistics are logged before "exited normally".
fn run_application(log_notice: Option<String>) -> Result<(), Box<dyn Error>> {
    let mut app = match std::env::args_os().nth(1) {
        Some(path) => Application::with_rom_path(path),
        None => Application::new(),
    }?;

    if let Some(message) = log_notice {
        app.report_log_error(message);
    }

    app.run()
}

fn show_failure(error: &str, log_path: Option<&Path>) {
    let text = match log_path {
        Some(path) => format!(
            "gameboy-emu could not run: {error}\n\nDetails are in {}",
            path.display()
        ),
        None => format!("gameboy-emu could not run: {error}"),
    };
    let _ = show_simple_message_box(MessageBoxFlag::ERROR, "gameboy-emu", &text, None::<&Window>);
}
