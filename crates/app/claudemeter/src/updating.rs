/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.520616
+ Revised: 	2026/12/10 13:48:33.961847
*/

//! The updater's concrete pieces: HTTPS straight out, the program swap (in replacer.rs), the
//! administrator's run (in helper.rs), the Windows installed-app record, and the start-up chores.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use network::{HttpClient, HttpOptions, UreqHttp};
use update::signature::trusted_keys;
use update::{Replacer, SourceUrls};
use updates_ui::{HttpFactory, Purpose, UpdateServices};

use crate::cli::StartMode;
use crate::paths::AppPaths;

mod helper;
mod record;
mod replacer;

pub use helper::replace_installed;

use record::WindowsRecord;
use replacer::{MoveOnto, SelfReplace};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// A backstop only: the download enforces its own 30-minute and stall limits.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(31 * 60);

/// Whether the updater checks on its own; never under the test driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomaticChecks {
    Allowed,
    Never,
}

/// Which URLs a client accepts: plain HTTP only for the debug override's local test server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Schemes {
    HttpsOnly,
    PlainAllowed,
}

pub fn services(paths: &AppPaths, checks: AutomaticChecks) -> UpdateServices {
    let scratch = update::overrides::value(update::overrides::REPLACE_VAR).map(PathBuf::from);
    let program = scratch.clone().unwrap_or_else(|| {
        std::env::current_exe().unwrap_or_else(|error| {
            tracing::warn!(target: "claudemeter::update", %error, "the program's own path is unknown; updates can't restart it");
            PathBuf::new()
        })
    });
    let replacer: Arc<dyn Replacer> = match scratch {
        Some(target) => Arc::new(MoveOnto { target }),
        None => Arc::new(SelfReplace {
            program: program.clone(),
            run: desktop::run_elevated,
            schedule: desktop::schedule_removal,
        }),
    };
    let sources = SourceUrls::current();
    UpdateServices {
        http_for: http_factory(if sources.overridden { Schemes::PlainAllowed } else { Schemes::HttpsOnly }),
        sources,
        keys: trusted_keys(),
        build: update::build(),
        current: update::current_version(),
        download_folder: update::download_folder(&paths.cache),
        replacer,
        program,
        automatic_checks: checks == AutomaticChecks::Allowed,
    }
}

/// A client per purpose, each with its own time limit.
fn http_factory(schemes: Schemes) -> HttpFactory {
    Arc::new(move |purpose: Purpose| {
        let options = HttpOptions {
            user_agent: crate::composition::USER_AGENT.to_owned(),
            connect_timeout: CONNECT_TIMEOUT,
            total_timeout: Some(match purpose {
                Purpose::Check => CHECK_TIMEOUT,
                Purpose::Download => DOWNLOAD_TIMEOUT,
            }),
            https_only: schemes == Schemes::HttpsOnly,
        };
        let http: Arc<dyn HttpClient> = Arc::new(UreqHttp::new(&options));
        Ok(http)
    })
}

/// Clears old downloads and leftover copies beside the program, and corrects the installed-app
/// record, off the UI thread.
pub fn start_up_chores(services: &UpdateServices) {
    let folder = services.download_folder.clone();
    let program = services.program.clone();
    let version = services.current.clone();
    let spawned = std::thread::Builder::new().name("claudemeter-update-chores".to_owned()).spawn(move || {
        let deleted = update::clean_leftovers(&folder, std::time::SystemTime::now());
        if deleted > 0 {
            tracing::info!(target: "claudemeter::update", deleted, "old update downloads deleted");
        }
        let Some(program_folder) = program.parent() else { return };
        desktop::remove_leftovers(&program);
        let record = WindowsRecord::per_user();
        match update::sync_registration(&record, program_folder, &|| Ok(version.clone())) {
            Ok(outcome) => tracing::debug!(target: "claudemeter::update", ?outcome, "installed-app record checked"),
            Err(error) => tracing::warn!(target: "claudemeter::update", %error, "installed-app record not updated"),
        }
    });
    if let Err(error) = spawned {
        tracing::warn!(target: "claudemeter::update", %error, "could not start the update chores");
    }
}

/// Starts the installed update once this copy has closed; hidden again when it was hidden.
/// Whether it started; a failure is logged here, and is the caller's to tell the user.
pub fn relaunch(program: &Path, start: StartMode) -> bool {
    match desktop::launch_detached(program, &start.arguments()) {
        Ok(()) => {
            tracing::info!(target: "claudemeter::update", "started the updated program");
            true
        }
        Err(error) => {
            tracing::error!(target: "claudemeter::update", %error, "the updated program couldn't be started");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relaunch_of_a_missing_program_is_reported_not_panicked() {
        assert!(!relaunch(Path::new("does/not/exist.exe"), StartMode::Window));
    }
}
