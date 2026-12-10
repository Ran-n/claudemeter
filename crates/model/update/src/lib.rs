/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.668015
+ Revised: 	2026/12/10 08:43:30.912724
*/

//! The in-app updater, without any window: every rule here is testable on its own.
//!
//! A release build asks GitHub and GitLab for the latest release at the same time, offers the
//! newest version that has a build for its target, checks the release's signed statement and
//! checksum before downloading one byte of the program, verifies the download as it streams,
//! then replaces the running program. The UI adds only timers, threads and the banner.

mod check;
mod debug;
mod download;
mod install;
mod registration;
mod release;
mod schedule;
pub mod signature;
mod source;
mod target;

pub use check::{CHECK_DEADLINE, Offer, Status, check, decide, is_offered};
pub use download::{DownloadError, DownloadJob, Limits, Progress, VerifiedFile, Watch, download};
pub use install::{
    DOWNLOAD_PREFIX, EXIT_DONE, EXIT_FAILED, EXIT_SWAPPED, HelperExit, HelperPorts, InstallError, LEFTOVER_AGE,
    Launcher, REPLACE_FLAG, ReplaceJob, Replacer, Route, clean_leftovers, download_folder, elevated_outcome,
    helper_arguments, install, parse_version_line, route, run_helper,
};
pub use registration::{APP_ID, InstallRecord, RecordValues, Registration, UNINSTALL_KEY, sync_registration};
pub use release::{Asset, Release, ReleaseError, parse_github, parse_gitlab, parse_tag};
pub use schedule::{CHECK_INTERVAL, FIRST_CHECK_DELAY, RETRY_INTERVAL, next_check_at};
pub use source::{
    ForgeSource, GITHUB_LATEST, GITLAB_LATEST, RELEASE_JSON_LIMIT, ReleaseSource, SMALL_FILE_LIMIT, SourceUrls,
    forge_sources,
};
pub use target::{
    APP, APP_DISPLAY, Build, Form, Target, asset_name, build, build_from, checksum_name, current_version,
    signature_name,
};

/// The debug-only overrides tests use; release builds ignore them all.
pub mod overrides {
    pub use crate::debug::{DIR_VAR, KEY_VAR, REPLACE_VAR, SOURCES_VAR, TARGET_VAR, value};
}
