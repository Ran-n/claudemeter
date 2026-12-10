/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:39:38.643149
+ Revised: 	2026/12/10 12:43:17.477552
*/

//! One running copy: the first one listens, a later one asks it to show its window and ends.
//! The lock itself is `platform/single-instance`.

use std::process::ExitCode;

use single_instance::{Instance, Listener, Start};
use tray::TrayEvent;
use ui::Text;

use crate::app_tray::TrayEvents;
use crate::cli::StartMode;
use crate::paths::AppPaths;
use crate::start_error::tell_user;

/// Makes this the one running copy, or hands over to the one that is.
pub fn take_instance(paths: &AppPaths, events: &TrayEvents, start: StartMode) -> Result<Option<Listener>, ExitCode> {
    let sink = events.sink();
    match Instance::acquire(&paths.lock) {
        Ok(Start::First(instance)) => {
            match instance.listen(move || sink(TrayEvent::Open)) {
                Ok(listener) => Ok(Some(listener)),
                Err(unheard) => {
                    // The lock stays held, so a later launch says a copy runs instead of starting a second.
                    tracing::error!(target: "claudemeter", error = %unheard.error, "a later launch can't ask this copy to show");
                    Ok(Some(unheard.lock))
                }
            }
        }
        Ok(Start::Another) if start == StartMode::Tray => Err(ExitCode::SUCCESS),
        Ok(Start::Another) => Err(show_running_copy(paths)),
        // A lock that can't be used must not keep the app from starting.
        Err(error) => {
            log_unlocked(&error);
            Ok(None)
        }
    }
}

fn log_unlocked(error: &std::io::Error) {
    tracing::error!(target: "claudemeter", %error, "a second copy of the app won't be noticed");
}

fn show_running_copy(paths: &AppPaths) -> ExitCode {
    match single_instance::ask_to_show(&paths.lock) {
        Ok(()) => {
            tracing::info!(target: "claudemeter", "already running: its window was asked for");
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(target: "claudemeter", %error, "already running, but it didn't answer");
            tell_user(Text::NotAnswering);
            ExitCode::FAILURE
        }
    }
}
