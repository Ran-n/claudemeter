/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.296782
+ Revised: 	2026/12/09 17:10:24.296782
*/

//! Logs to the terminal and to a daily file, at the level `LOG_LEVEL` names (`info` by default).

use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::prelude::*;

const DEFAULT_LEVEL: &str = "info";
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

/// Keep the returned guard alive until exit: dropping it flushes the file.
pub fn setup(folder: &Path) -> Option<WorkerGuard> {
    let level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| DEFAULT_LEVEL.to_owned());
    let filter = || EnvFilter::new(format!("warn,claudemeter={level}"));
    let terminal = tracing_subscriber::fmt::layer()
        .with_timer(ChronoLocal::new(TIME_FORMAT.to_owned()))
        .with_writer(std::io::stderr)
        .with_filter(filter());
    let (file_layer, guard) = match std::fs::create_dir_all(folder) {
        Ok(()) => {
            let (writer, guard) =
                tracing_appender::non_blocking(tracing_appender::rolling::daily(folder, "claudemeter.log"));
            let layer = tracing_subscriber::fmt::layer()
                .with_timer(ChronoLocal::new(TIME_FORMAT.to_owned()))
                .with_ansi(false)
                .with_writer(writer)
                .with_filter(filter());
            (Some(layer), Some(guard))
        }
        Err(error) => {
            eprintln!("claudemeter: logging to the terminal only, the log folder could not be made: {error}");
            (None, None)
        }
    };
    tracing_subscriber::registry().with(terminal).with(file_layer).init();
    guard
}
