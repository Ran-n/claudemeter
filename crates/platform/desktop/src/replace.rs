/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.079997
+ Revised: 	2026/12/10 08:43:31.330620
*/

//! Replacing the running program. The swap order is in [`crate::swap`]: the copy first, then the
//! old program aside, so a failure never leaves the app without a program.

use std::io;
use std::path::Path;

use crate::swap::{StdOps, file_name, swap_in};

/// Puts `new_program` in place of the running executable. On Windows the running file can't be
/// overwritten, so it is moved aside and deleted after exit. On Unix the new file is made
/// executable (755) first.
pub fn replace_running_program(new_program: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new_program, std::fs::Permissions::from_mode(0o755))?;
    }
    // Read before the swap: after it, the path names the new file.
    let program = std::env::current_exe()?;
    let aside = swap_in(&program, new_program, &StdOps, &accept)?;
    if let Err(error) = self_replace::self_delete_at(&aside) {
        tracing::warn!(target: "claudemeter::update", file = %file_name(&aside), %error,
            "the old program couldn't be scheduled for deletion; it is removed at the next start");
    }
    Ok(())
}

fn accept(_: &Path) -> io::Result<()> {
    Ok(())
}
