/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.743531
+ Revised: 	2026/12/10 08:19:51.743531
*/

//! Choosing how the program is replaced: directly, or through the administrator's copy of this
//! program (`--replace-installed`), and reading that copy's exit code.

use std::io;
use std::path::Path;

use crate::install::InstallError;

/// The helper's argument: `claudemeter --replace-installed <program> <download> <blake3>`.
pub const REPLACE_FLAG: &str = "--replace-installed";
/// The helper exits 0 when it is done.
pub const EXIT_DONE: u32 = 0;
/// The helper exits 1 when it could not replace the program.
pub const EXIT_FAILED: u32 = 1;
/// The helper exits 2 when the program was replaced but the all-users record wasn't updated.
pub const EXIT_SWAPPED: u32 = 2;

/// How the program gets replaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// This user may write beside the program.
    Direct,
    /// Only an administrator may: the helper runs elevated.
    Elevated,
}

/// Chooses the route from the write probe. Only "access denied" means an administrator is needed;
/// any other failure is returned as it is, so it is reported rather than hidden behind a prompt.
pub fn route(probe: io::Result<()>) -> io::Result<Route> {
    match probe {
        Ok(()) => Ok(Route::Direct),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Ok(Route::Elevated),
        Err(error) => Err(error),
    }
}

/// The helper's arguments after the program name, in the order [`crate::install::helper`] reads them.
pub fn helper_arguments(program: &Path, download: &Path, blake3: &str) -> Vec<String> {
    vec![
        REPLACE_FLAG.to_owned(),
        program.to_string_lossy().into_owned(),
        download.to_string_lossy().into_owned(),
        blake3.to_owned(),
    ]
}

/// Reads the elevated run's result: the exit code, or the error that stopped it from starting.
/// Exit 2 still counts as installed (the new program is in place), so it is logged and let through.
pub fn elevated_outcome(result: io::Result<u32>) -> Result<(), InstallError> {
    match result {
        Ok(EXIT_DONE) => Ok(()),
        Ok(EXIT_SWAPPED) => {
            tracing::warn!(target: "claudemeter::update", "the program was replaced, but the all-users record wasn't updated");
            Ok(())
        }
        Ok(EXIT_FAILED) => Err(InstallError::Replace("the administrator step couldn't replace the program".to_owned())),
        Ok(code) => Err(InstallError::Replace(format!("the administrator step ended with code {code}"))),
        Err(error) if error.raw_os_error() == Some(desktop::ERROR_CANCELLED) => Err(InstallError::NoPermission),
        Err(error) => Err(InstallError::Replace(format!("the administrator step couldn't run: {error}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_writable_folder_is_replaced_directly() {
        assert_eq!(route(Ok(())).unwrap(), Route::Direct);
    }

    #[test]
    fn access_denied_needs_the_administrator() {
        let denied = io::Error::from(io::ErrorKind::PermissionDenied);
        assert_eq!(route(Err(denied)).unwrap(), Route::Elevated);
    }

    #[test]
    fn any_other_failure_is_reported_as_it_is() {
        for kind in [io::ErrorKind::StorageFull, io::ErrorKind::NotFound] {
            let error = route(Err(io::Error::from(kind))).unwrap_err();
            assert_eq!(error.kind(), kind);
        }
    }

    #[test]
    fn exit_codes_map_to_outcomes() {
        assert_eq!(elevated_outcome(Ok(0)), Ok(()));
        assert_eq!(elevated_outcome(Ok(2)), Ok(()));
        assert!(matches!(elevated_outcome(Ok(1)), Err(InstallError::Replace(_))));
        assert!(matches!(elevated_outcome(Ok(7)), Err(InstallError::Replace(text)) if text.contains('7')));
    }

    #[test]
    fn a_declined_prompt_is_no_permission() {
        let declined = io::Error::from_raw_os_error(desktop::ERROR_CANCELLED);
        assert_eq!(elevated_outcome(Err(declined)), Err(InstallError::NoPermission));
    }

    #[test]
    fn a_run_that_never_started_is_a_replace_failure() {
        let missing = io::Error::from(io::ErrorKind::NotFound);
        assert!(matches!(elevated_outcome(Err(missing)), Err(InstallError::Replace(_))));
    }

    #[test]
    fn the_helper_arguments_start_with_the_flag() {
        let args = helper_arguments(Path::new(r"C:\app\claudemeter.exe"), Path::new(r"C:\dl\x"), "abc");
        assert_eq!(args, [REPLACE_FLAG, r"C:\app\claudemeter.exe", r"C:\dl\x", "abc"]);
    }
}
