/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.520616
+ Revised: 	2026/12/09 17:10:24.520616
*/

//! The updater's concrete pieces: HTTPS straight out, the real program swap, the Windows
//! installed-app record, and the start-up chores.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use network::{HttpClient, HttpOptions, UreqHttp};
use update::signature::trusted_keys;
use update::{InstallRecord, RecordValues, Replacer, SourceUrls, UNINSTALL_KEY};
use updates_ui::{HttpFactory, Purpose, UpdateServices};

use crate::cli::StartMode;
use crate::paths::AppPaths;

const LOG: &str = "claudemeter::update";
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
            tracing::warn!(target: LOG, %error, "the program's own path is unknown; updates can't restart it");
            PathBuf::new()
        })
    });
    let replacer: Arc<dyn Replacer> = match scratch {
        Some(target) => Arc::new(MoveOnto { target }),
        None => Arc::new(SelfReplace),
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

struct SelfReplace;

impl Replacer for SelfReplace {
    fn replace(&self, new_program: &Path) -> Result<(), String> {
        desktop::replace_running_program(new_program).map_err(|error| error.to_string())
    }
}

/// Tests (debug builds only): a plain move onto a scratch program, never the test binary itself.
struct MoveOnto {
    target: PathBuf,
}

impl Replacer for MoveOnto {
    fn replace(&self, new_program: &Path) -> Result<(), String> {
        std::fs::copy(new_program, &self.target).map(drop).map_err(|error| error.to_string())
    }
}

/// Inno Setup's per-user uninstall entry.
struct WindowsRecord(desktop::UninstallEntry);

impl InstallRecord for WindowsRecord {
    fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
        self.0.install_location().map_err(|error| error.to_string())
    }

    fn version(&self) -> Result<Option<String>, String> {
        self.0.display_version().map_err(|error| error.to_string())
    }

    fn write(&self, values: &RecordValues) -> Result<(), String> {
        let fields = desktop::RecordFields {
            display_name: &values.display_name,
            version: &values.display_version,
            major: values.major,
            minor: values.minor,
        };
        self.0.write(&fields).map_err(|error| error.to_string())
    }
}

/// Clears old downloads and corrects the installed-app record, off the UI thread.
pub fn start_up_chores(services: &UpdateServices) {
    let folder = services.download_folder.clone();
    let program = services.program.clone();
    let version = services.current.clone();
    let spawned = std::thread::Builder::new().name("claudemeter-update-chores".to_owned()).spawn(move || {
        let deleted = update::clean_leftovers(&folder, std::time::SystemTime::now());
        if deleted > 0 {
            tracing::info!(target: LOG, deleted, "old update downloads deleted");
        }
        let Some(program_folder) = program.parent() else { return };
        let record = WindowsRecord(desktop::UninstallEntry::new(UNINSTALL_KEY));
        match update::sync_registration(&record, program_folder, &version) {
            Ok(outcome) => tracing::debug!(target: LOG, ?outcome, "installed-app record checked"),
            Err(error) => tracing::warn!(target: LOG, %error, "installed-app record not updated"),
        }
    });
    if let Err(error) = spawned {
        tracing::warn!(target: LOG, %error, "could not start the update chores");
    }
}

/// Starts the installed update once this copy has closed; hidden again when it was hidden.
pub fn relaunch(program: &Path, start: StartMode) {
    match desktop::launch_detached(program, &start.arguments()) {
        Ok(()) => tracing::info!(target: LOG, "started the updated program"),
        Err(error) => tracing::error!(target: LOG, %error, "the updated program couldn't be started"),
    }
}
