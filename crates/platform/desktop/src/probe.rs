/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.357114
+ Revised: 	2026/12/10 08:43:33.289147
*/

//! Whether this user may write beside the program. Only "access denied" means the folder needs an
//! administrator; any other failure is returned as it is.

use std::fs::OpenOptions;
use std::io;
use std::path::Path;

use crate::swap::{PROBE, sibling};

/// Creates and then removes a file beside `program`. An `Err` is the refusal (`PermissionDenied`
/// for access denied) or another failure, unchanged.
pub fn probe_beside(program: &Path) -> io::Result<()> {
    let probe = sibling(program, PROBE);
    // A leftover from an earlier crash would make the create below fail; clear it first.
    match std::fs::remove_file(&probe) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            tracing::debug!(target: "claudemeter::update", %error, "an old write test file couldn't be removed")
        }
    }
    OpenOptions::new().write(true).create_new(true).open(&probe)?;
    std::fs::remove_file(&probe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_writable_folder_passes_and_leaves_nothing_behind() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("claudemeter.exe");
        probe_beside(&program).unwrap();
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_missing_folder_is_reported_as_it_is() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("no-such-folder").join("claudemeter.exe");
        assert_eq!(probe_beside(&program).unwrap_err().kind(), io::ErrorKind::NotFound);
    }
}
