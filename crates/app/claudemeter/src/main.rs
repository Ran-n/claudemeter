/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.384016
+ Revised: 	2026/12/10 09:39:32.620640
*/

//! claudemeter: the composition root. Builds every concrete piece and hands it to the GUI.

// Release builds on Windows open no console window beside the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app_tray;
mod app_window;
mod cli;
mod composition;
mod driver;
mod gui;
mod instance;
mod logging;
mod logon;
mod paths;
mod start_error;
// Only the test driver uses it, and it exists only in debug builds: no fixtures in a release.
#[cfg(debug_assertions)]
mod stand_in;
mod updating;
mod window_geometry;

use std::process::ExitCode;

use cli::Command;

fn main() -> ExitCode {
    desktop::attach_parent_console();
    let command = match cli::parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}\n\n{}", cli::HELP);
            return ExitCode::from(2);
        }
    };
    match command {
        // Before any window, log or lock: the administrator's copy only swaps and records, then exits.
        Command::ReplaceInstalled(job) => ExitCode::from(updating::replace_installed(job)),
        Command::Help => {
            println!("{}", cli::HELP);
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("{}", cli::version_line());
            ExitCode::SUCCESS
        }
        Command::Gui(start) => run_with_logging(|paths, log_file| gui::run(paths, start, log_file)),
    }
}

/// Sets logging up first, so every later step is recorded, then runs the command.
fn run_with_logging(run: impl FnOnce(&paths::AppPaths, &logging::LogFile) -> ExitCode) -> ExitCode {
    let paths = match paths::AppPaths::for_user() {
        Ok(paths) => paths,
        // No folders means no log either: the user is told, in their language.
        Err(message) => {
            eprintln!("claudemeter: {message}");
            start_error::tell_user(ui::Text::NoHomeFolder);
            return ExitCode::FAILURE;
        }
    };
    let log_file = logging::setup(&paths.logs);
    tracing::info!(target: "claudemeter", version = env!("CARGO_PKG_VERSION"), "starting");
    let code = run(&paths, &log_file);
    tracing::info!(target: "claudemeter", "stopped");
    code
}
