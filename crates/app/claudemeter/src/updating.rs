/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.520616
+ Revised: 	2026/12/10 08:43:30.280944
*/

//! The updater's concrete pieces: HTTPS straight out, the program swap (directly, or through the
//! administrator's copy of this program), the Windows installed-app record, and the start-up chores.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use network::{HttpClient, HttpOptions, UreqHttp};
use semver::Version;
use update::signature::trusted_keys;
use update::{
    HelperPorts, InstallError, ReplaceJob, Replacer, Route, SourceUrls, VerifiedFile, elevated_outcome,
    helper_arguments, parse_version_line, route, run_helper,
};
use updates_ui::{HttpFactory, Purpose, UpdateServices};

use crate::cli::StartMode;
use crate::paths::AppPaths;

mod record;

use record::WindowsRecord;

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

fn failed(error: io::Error) -> InstallError {
    InstallError::Replace(error.to_string())
}

/// The real swap. Directly when this user may write beside the program; otherwise through the
/// administrator's copy of this program, which does the same swap elevated.
struct SelfReplace;

impl Replacer for SelfReplace {
    fn replace(&self, file: &VerifiedFile) -> Result<(), InstallError> {
        // Read before the swap: after it, the path names the new file.
        let program = std::env::current_exe().map_err(failed)?;
        match route(desktop::probe_beside(&program)).map_err(failed)? {
            Route::Direct => desktop::replace_running_program(file.path()).map_err(failed),
            Route::Elevated => {
                tracing::info!(target: LOG, "the program's folder needs administrator rights; asking for them");
                let arguments = helper_arguments(&program, file.path(), file.blake3());
                elevated_outcome(desktop::run_elevated(&program, &arguments))
            }
        }
    }
}

/// Tests (debug builds only): a plain copy onto a scratch program, never the test binary itself.
struct MoveOnto {
    target: PathBuf,
}

impl Replacer for MoveOnto {
    fn replace(&self, file: &VerifiedFile) -> Result<(), InstallError> {
        std::fs::copy(file.path(), &self.target).map(drop).map_err(failed)
    }
}

/// The administrator's run, `--replace-installed`: replaces the program and brings the all-users
/// record to the new version. It runs before any window, log or lock; its exit code is the report.
/// Bad arguments exit 1 (not the usage error's 2), so a script can tell them apart.
pub fn replace_installed(job: Result<ReplaceJob, String>) -> u8 {
    let job = match job {
        Ok(job) => job,
        Err(message) => {
            eprintln!("claudemeter: {message}");
            return EXIT_BAD_ARGUMENTS;
        }
    };
    let record = WindowsRecord::all_users();
    let ports = HelperPorts { ops: &desktop::StdOps, record: &record, version_of: &new_program_version };
    let code = run_helper(&job, &ports).code();
    u8::try_from(code).unwrap_or(EXIT_BAD_ARGUMENTS)
}

/// The exit code for a helper call whose arguments were refused.
const EXIT_BAD_ARGUMENTS: u8 = 1;

/// The version the new program reports from its `--version` line.
fn new_program_version(program: &Path) -> Result<Version, String> {
    let output = std::process::Command::new(program).arg("--version").output().map_err(|error| error.to_string())?;
    String::from_utf8(output.stdout)
        .ok()
        .and_then(|text| parse_version_line(&text))
        .ok_or_else(|| "the new program didn't report its version".to_owned())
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
            tracing::info!(target: LOG, deleted, "old update downloads deleted");
        }
        let Some(program_folder) = program.parent() else { return };
        desktop::remove_leftovers(&program);
        let record = WindowsRecord::per_user();
        match update::sync_registration(&record, program_folder, &|| Ok(version.clone())) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refused_arguments_exit_one() {
        assert_eq!(replace_installed(Err("needs a checksum".to_owned())), 1);
    }
}
