/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.821863
+ Revised: 	2026/12/10 08:19:51.821863
*/

//! The administrator's half of an update: `claudemeter --replace-installed <program> <download>
//! <blake3>`. It runs before any window, log or single-instance lock, and reports only by exit code
//! (the app that started it logs the code). It copies the download beside the program, checks the
//! copy's BLAKE3 against the hash the app verified, swaps it in, and brings the all-users record to
//! the new version.

use std::io;
use std::path::{Path, PathBuf};

use desktop::{SwapOps, swap_in};
use semver::Version;

use crate::install::elevation::{EXIT_DONE, EXIT_FAILED, EXIT_SWAPPED};
use crate::registration::{InstallRecord, sync_registration};
use crate::signature::hashes::digest_file;

/// What the helper was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplaceJob {
    pub program: PathBuf,
    pub download: PathBuf,
    /// The BLAKE3 hash of the verified download, lowercase hex.
    pub blake3: String,
}

/// The helper's outcome; its exit code is [`HelperExit::code`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperExit {
    Done,
    Failed,
    /// Swapped, but the installed-app record could not be brought to the new version.
    Swapped,
}

impl HelperExit {
    pub fn code(self) -> u32 {
        match self {
            HelperExit::Done => EXIT_DONE,
            HelperExit::Failed => EXIT_FAILED,
            HelperExit::Swapped => EXIT_SWAPPED,
        }
    }
}

/// What the helper works through: the file operations, the all-users record, and the new program's
/// version (read from its `--version`, and only when the record needs it).
pub struct HelperPorts<'a> {
    pub ops: &'a dyn SwapOps,
    pub record: &'a dyn InstallRecord,
    pub version_of: &'a dyn Fn(&Path) -> Result<Version, String>,
}

/// Runs the job: verified swap, then the record. A failed swap changes nothing.
pub fn run_helper(job: &ReplaceJob, ports: &HelperPorts) -> HelperExit {
    let verify = |copy: &Path| check_copy(copy, &job.blake3);
    if swap_in(&job.program, &job.download, ports.ops, &verify).is_err() {
        return HelperExit::Failed;
    }
    record_new_version(job, ports)
}

/// Brings an all-users record for this folder to the new version; other folders are left alone.
fn record_new_version(job: &ReplaceJob, ports: &HelperPorts) -> HelperExit {
    let folder = job.program.parent().unwrap_or_else(|| Path::new(""));
    let version = || (ports.version_of)(&job.program);
    match sync_registration(ports.record, folder, &version) {
        Ok(_) => HelperExit::Done,
        Err(_) => HelperExit::Swapped,
    }
}

/// The copy beside the program must hash to what the app verified; otherwise it is refused.
fn check_copy(copy: &Path, expected: &str) -> io::Result<()> {
    let digests = digest_file(copy)?;
    if digests.blake3_hex().eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, "the copy doesn't match the verified download"))
    }
}

/// Reads the version from a program's `--version` line: `claudemeter X.Y.Z`.
pub fn parse_version_line(text: &str) -> Option<Version> {
    text.trim().strip_prefix("claudemeter ").and_then(|version| Version::parse(version.trim()).ok())
}

#[cfg(test)]
mod tests;
