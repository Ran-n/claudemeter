/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:07.265143
+ Revised: 	2026/12/10 12:43:17.533862
*/

//! The administrator's run, `claudemeter --replace-installed <download>`, handled in `main` before
//! any window or log. Everything it trusts comes from its own environment and the built-in release
//! keys: the program is this executable, the folder is the download's own (refused if it is a
//! link), and the download is accepted only through its signature. Its exit code is the report
//! (see the install module).

use std::path::PathBuf;

use update::signature::built_in_keys;
use update::{Build, HelperPorts, Scene, Trust, current_version, run_helper};

use super::record::WindowsRecord;

/// The exit code for a call the helper refused before it started. Not the usage error's 2, so a
/// script can tell the two apart.
const EXIT_BAD_ARGUMENTS: u8 = 1;

/// Runs the helper for the download named on the command line and returns its exit code.
pub fn replace_installed(download: Result<PathBuf, String>) -> u8 {
    match run(download) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("claudemeter: {message}");
            EXIT_BAD_ARGUMENTS
        }
    }
}

fn run(download: Result<PathBuf, String>) -> Result<u8, String> {
    let download = download?;
    let Build::Release(target) = update::build() else {
        return Err("this copy wasn't built as a release, so it doesn't replace itself".to_owned());
    };
    let program = std::env::current_exe().map_err(|error| format!("the program's own path is unknown: {error}"))?;
    // The folder the download sits in, not this account's own: approving the prompt with another
    // administrator's password runs the helper as that account, whose folders aren't the user's.
    // The signature with the built-in keys is what makes the file trusted; the folder rules only
    // keep the helper to plain files that aren't links.
    let folder = download.parent().map(PathBuf::from).ok_or("the download has no folder")?;
    let keys = built_in_keys();
    let current = current_version();
    let record = WindowsRecord::all_users();
    let scene = Scene { program: &program, folder: &folder };
    let trust = Trust { keys: &keys, current: &current, target };
    let ports = HelperPorts { ops: &desktop::StdOps, record: &record };
    let code = run_helper(&download, &scene, &trust, &ports).code();
    Ok(u8::try_from(code).unwrap_or(EXIT_BAD_ARGUMENTS))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refused_arguments_exit_one() {
        assert_eq!(replace_installed(Err("needs a download".to_owned())), 1);
    }
}
