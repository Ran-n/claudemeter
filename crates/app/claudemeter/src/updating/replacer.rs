/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:07.483029
+ Revised: 	2026/12/10 09:39:39.164524
*/

//! The two ways the update puts a verified file in place: the real swap of the running program,
//! and (in tests and the UI driver) a plain copy onto a scratch program.

use std::io;
use std::path::{Path, PathBuf};

use update::{InstallError, Replacement, Replacer, Staged, replace_program_file};

/// Starts the administrator's copy: `desktop::run_elevated` in production.
pub type Elevate = fn(&Path, &[String]) -> io::Result<u32>;
/// Schedules the old program's removal: `desktop::schedule_removal` in production.
pub type Schedule = fn(&Path) -> io::Result<()>;

fn failed(error: io::Error) -> InstallError {
    InstallError::Replace(error.to_string())
}

/// The real swap. `program` is this process's own executable, read at start-up so the path is
/// still right after the swap has renamed the file.
pub struct SelfReplace {
    pub program: PathBuf,
    pub run: Elevate,
    pub schedule: Schedule,
}

impl Replacer for SelfReplace {
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let ports =
            Replacement { probe: desktop::probe_beside(&self.program), run: &self.run, schedule: &self.schedule };
        replace_program_file(&self.program, file, ports)
    }
}

/// Tests (debug builds only): a plain copy onto a scratch program, never the test binary itself.
pub struct MoveOnto {
    pub target: PathBuf,
}

impl Replacer for MoveOnto {
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        std::fs::copy(file.path(), &self.target).map(drop).map_err(failed)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    /// A verified file for the test: its path and the hash the statement signed.
    struct Staging {
        path: PathBuf,
        blake3: String,
    }

    impl Staged for Staging {
        fn path(&self) -> &Path {
            &self.path
        }

        fn blake3(&self) -> &str {
            &self.blake3
        }

        fn signature(&self) -> &str {
            "not checked here"
        }
    }

    static SCHEDULED: AtomicUsize = AtomicUsize::new(0);

    /// Never reached: the scratch folder is writable, so the direct route is taken.
    fn elevate_fake(_: &Path, _: &[String]) -> io::Result<u32> {
        Ok(0)
    }

    fn schedule_fake(_: &Path) -> io::Result<()> {
        SCHEDULED.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    /// A scratch folder with an old program and a download holding `bytes`.
    fn scratch(bytes: &[u8], blake3: &str) -> (tempfile::TempDir, PathBuf, Staging) {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("claudemeter.exe");
        let download = folder.path().join("claudemeter-update-4");
        std::fs::write(&program, b"old version").unwrap();
        std::fs::write(&download, bytes).unwrap();
        (folder, program, Staging { path: download, blake3: blake3.to_owned() })
    }

    fn self_replace(program: &Path) -> SelfReplace {
        SelfReplace { program: program.to_path_buf(), run: elevate_fake, schedule: schedule_fake }
    }

    #[test]
    fn a_writable_program_takes_the_verified_copy_and_schedules_the_old_one() {
        let hash = update::signature::hashes::digest(b"new version").blake3_hex();
        let (_folder, program, staged) = scratch(b"new version", &hash);
        let scheduled_before = SCHEDULED.load(Ordering::SeqCst);
        self_replace(&program).replace(&staged).unwrap();
        assert_eq!(std::fs::read(&program).unwrap(), b"new version");
        assert_eq!(SCHEDULED.load(Ordering::SeqCst), scheduled_before + 1);
    }

    #[test]
    fn a_copy_that_is_not_the_verified_bytes_never_replaces_the_program() {
        let hash = update::signature::hashes::digest(b"new version").blake3_hex();
        let (folder, program, staged) = scratch(b"tampered", &hash);
        assert!(self_replace(&program).replace(&staged).is_err());
        assert_eq!(std::fs::read(&program).unwrap(), b"old version");
        assert!(!folder.path().join("claudemeter.exe.old").exists());
    }

    #[test]
    fn the_scratch_copy_replaces_only_its_target() {
        let hash = update::signature::hashes::digest(b"new version").blake3_hex();
        let (folder, program, staged) = scratch(b"new version", &hash);
        let target = folder.path().join("target.exe");
        MoveOnto { target: target.clone() }.replace(&staged).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new version");
        assert_eq!(std::fs::read(&program).unwrap(), b"old version");
    }
}
