/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.296782
+ Revised: 	2026/12/10 09:39:32.500167
*/

//! Logs to the terminal and to a daily file (the last [`KEPT_DAYS`] kept), at the level `LOG_LEVEL`
//! names (`info` by default).

use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::prelude::*;

const DEFAULT_LEVEL: &str = "info";
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
/// Daily files kept; older ones are deleted as new days begin.
pub const KEPT_DAYS: usize = 14;

/// Where the log goes. Keep it alive until exit: dropping it flushes the file.
pub enum LogFile {
    /// Holds the writer's guard: dropping it at exit flushes the file.
    Written(#[expect(dead_code, reason = "kept only to be dropped at exit")] WorkerGuard),
    /// The file couldn't be opened; only the terminal gets the log, and the window says so.
    TerminalOnly,
}

pub fn setup(folder: &Path) -> LogFile {
    let level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| DEFAULT_LEVEL.to_owned());
    let filter = || EnvFilter::new(format!("warn,claudemeter={level}"));
    let terminal = tracing_subscriber::fmt::layer()
        .with_timer(ChronoLocal::new(TIME_FORMAT.to_owned()))
        .with_writer(std::io::stderr)
        .with_filter(filter());
    let appender = std::fs::create_dir_all(folder).map_err(|error| error.to_string()).and_then(|()| {
        RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix("claudemeter")
            .filename_suffix("log")
            .max_log_files(KEPT_DAYS)
            .build(folder)
            .map_err(|error| error.to_string())
    });
    let (file_layer, guard) = match appender {
        Ok(appender) => {
            let (writer, guard) = tracing_appender::non_blocking(appender);
            let layer = tracing_subscriber::fmt::layer()
                .with_timer(ChronoLocal::new(TIME_FORMAT.to_owned()))
                .with_ansi(false)
                .with_writer(writer)
                .with_filter(filter());
            (Some(layer), LogFile::Written(guard))
        }
        Err(error) => {
            eprintln!("claudemeter: logging to the terminal only, the log file could not be opened: {error}");
            (None, LogFile::TerminalOnly)
        }
    };
    tracing_subscriber::registry().with(terminal).with(file_layer).init();
    guard
}
