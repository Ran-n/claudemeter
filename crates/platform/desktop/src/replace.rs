/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.079997
+ Revised: 	2026/12/09 17:10:27.079997
*/

use std::io;
use std::path::Path;

/// Puts `new_program` in place of the running executable. On Windows the running file can't be
/// overwritten, so it is moved aside and deleted after exit (the `self-replace` crate does this).
/// On Unix the new file is made executable (755) first.
pub fn replace_running_program(new_program: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new_program, std::fs::Permissions::from_mode(0o755))?;
    }
    self_replace::self_replace(new_program)
}
