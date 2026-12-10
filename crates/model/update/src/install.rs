/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.614743
+ Revised: 	2026/12/10 09:39:32.976334
*/

//! Putting a verified download in place of the running program, restarting it, and clearing
//! what earlier downloads left behind. Replacing and launching are ports, so tests never
//! replace the test binary itself.

use std::fs::DirEntry;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use thiserror::Error;

use crate::debug;
use crate::download::VerifiedFile;

mod elevation;
mod helper;
mod reason;
mod replacing;

pub use elevation::{
    EXIT_DONE, EXIT_FAILED, EXIT_SWAPPED, REPLACE_FLAG, Route, elevated_outcome, helper_arguments, route,
    run_elevated_replace,
};
pub use helper::{HelperExit, HelperPorts, Scene, Trust, run_helper};
pub use reason::HelperReason;
pub use replacing::{Replacement, copy_has_hash, replace_program_file};

/// A verified download, as the replacement needs it: where it is, its BLAKE3 hash, and the
/// `.minisig` text the administrator's copy checks.
pub trait Staged {
    fn path(&self) -> &Path;
    fn blake3(&self) -> &str;
    fn signature(&self) -> &str;
}

impl Staged for VerifiedFile {
    fn path(&self) -> &Path {
        VerifiedFile::path(self)
    }

    fn blake3(&self) -> &str {
        VerifiedFile::blake3(self)
    }

    fn signature(&self) -> &str {
        VerifiedFile::signature(self)
    }
}

/// Every temporary download file starts with this.
pub const DOWNLOAD_PREFIX: &str = "claudemeter-update-";
/// Older leftovers are deleted at start: the 30-minute download limit plus 10.
pub const LEFTOVER_AGE: Duration = Duration::from_secs(40 * 60);

/// Puts a verified download in place of the running program.
pub trait Replacer: Send + Sync {
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError>;
}

/// Starts a program detached from this one.
pub trait Launcher: Send + Sync {
    fn launch(&self, program: &Path, arguments: &[String]) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InstallError {
    #[error("the update was cancelled")]
    Cancelled,
    #[error("{0}")]
    Replace(String),
    /// The folder needs an administrator and the user said no to the prompt.
    #[error("administrator permission wasn't given")]
    NoPermission,
    /// The administrator's copy stopped with exit code 1; its note gives the code and the detail.
    #[error("the administrator step couldn't replace the program: {detail}")]
    Administrator { reason: Option<HelperReason>, detail: String },
}

/// Steps 5–6: one last cancel check, then the swap. The download is deleted either way.
pub fn install(file: VerifiedFile, replacer: &dyn Replacer, cancel: &AtomicBool) -> Result<(), InstallError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(InstallError::Cancelled);
    }
    let result = replacer.replace(&file);
    match &result {
        Ok(()) => tracing::info!(target: "claudemeter::update", "update installed"),
        Err(error) => tracing::error!(target: "claudemeter::update", %error, "could not replace the program"),
    }
    drop(file);
    result
}

/// `<cache>/updates`, or in a debug build the `CLAUDEMETER_UPDATE_DIR` override.
pub fn download_folder(cache: &Path) -> PathBuf {
    debug::value(debug::DIR_VAR).map(PathBuf::from).unwrap_or_else(|| cache.join("updates"))
}

/// Deletes downloads older than [`LEFTOVER_AGE`]; younger ones may be another window's live
/// download, and other files are never touched. Returns how many were deleted.
pub fn clean_leftovers(folder: &Path, now: SystemTime) -> usize {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        // A missing folder is the normal first run; any other failure is logged.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return 0,
        Err(error) => {
            tracing::warn!(target: "claudemeter::update", %error, "could not read the download folder; old downloads stay");
            return 0;
        }
    };
    entries.map(|entry| clean_entry(entry, now)).filter(|deleted| *deleted).count()
}

/// Deletes one entry of the download folder if it is an old download; true when it was deleted.
/// Logs by file name only: the folder path holds the user's name.
fn clean_entry(entry: io::Result<DirEntry>, now: SystemTime) -> bool {
    let entry = match entry {
        Ok(entry) => entry,
        Err(error) => {
            tracing::warn!(target: "claudemeter::update", %error, "could not read an entry of the download folder");
            return false;
        }
    };
    let name = entry.file_name().to_string_lossy().into_owned();
    match is_old_download(&entry, now) {
        Ok(false) => false,
        Ok(true) => match std::fs::remove_file(entry.path()) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(target: "claudemeter::update", file = %name, %error, "could not delete an old download");
                false
            }
        },
        Err(error) => {
            tracing::warn!(target: "claudemeter::update", file = %name, %error, "could not read an old download's age; it stays");
            false
        }
    }
}

/// Whether the entry is a plain file named as a download and older than [`LEFTOVER_AGE`].
/// A file whose age can't be read is an error, not "not old": it is logged, not silently kept.
fn is_old_download(entry: &DirEntry, now: SystemTime) -> io::Result<bool> {
    if !entry.file_name().to_string_lossy().starts_with(DOWNLOAD_PREFIX) {
        return Ok(false);
    }
    let meta = entry.metadata()?;
    if !meta.is_file() {
        return Ok(false);
    }
    let modified = meta.modified()?;
    Ok(now.duration_since(modified).is_ok_and(|age| age > LEFTOVER_AGE))
}

#[cfg(test)]
mod tests {
    use std::fs::{File, FileTimes};

    use super::*;

    fn touch(folder: &Path, name: &str, age: Duration) -> PathBuf {
        let path = folder.join(name);
        let file = File::create(&path).unwrap();
        file.set_times(FileTimes::new().set_modified(SystemTime::now() - age)).unwrap();
        path
    }

    #[test]
    fn deletes_only_old_downloads() {
        let folder = tempfile::tempdir().unwrap();
        let old = touch(folder.path(), "claudemeter-update-old", Duration::from_secs(41 * 60));
        let young = touch(folder.path(), "claudemeter-update-young", Duration::from_secs(5 * 60));
        let other = touch(folder.path(), "notes.txt", Duration::from_secs(99 * 60));
        std::fs::create_dir(folder.path().join("claudemeter-update-folder")).unwrap();
        assert_eq!(clean_leftovers(folder.path(), SystemTime::now()), 1);
        assert!(!old.exists());
        assert!(young.exists() && other.exists() && folder.path().join("claudemeter-update-folder").exists());
    }

    #[test]
    fn a_missing_folder_is_nothing_to_clean() {
        assert_eq!(clean_leftovers(Path::new("does/not/exist"), SystemTime::now()), 0);
    }
}
