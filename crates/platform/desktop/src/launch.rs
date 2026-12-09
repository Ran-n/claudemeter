/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.943418
+ Revised: 	2026/12/09 17:10:26.943418
*/

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Starts `program` on its own: no inherited input or output, and on Windows outside this
/// console and process group, so closing this copy doesn't close it.
pub fn launch_detached(program: &Path, arguments: &[String]) -> io::Result<()> {
    if !program.is_file() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("{} doesn't exist", program.display())));
    }
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.spawn().map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_program_is_reported() {
        let error = launch_detached(Path::new("no/such/program"), &[]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }
}
