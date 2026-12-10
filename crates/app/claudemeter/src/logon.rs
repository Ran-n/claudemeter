/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.336942
+ Revised: 	2026/12/10 08:01:52.896802
*/

//! The start-at-logon entry: this program, hidden in the tray.

use std::sync::Arc;

use desktop::{LogonEntry, LogonWish};
use session::{LogonChoice, LogonSync};

use crate::cli::MINIMIZED;

const NAME: &str = "claudemeter";

/// Nothing under the test driver, and nothing for a copy kept in a folder of its own: neither may
/// touch the user's real entry.
pub fn sync() -> LogonSync {
    let is_apart = crate::driver::is_active() || std::env::var_os(crate::paths::HOME_VARIABLE).is_some();
    Arc::new(move |choice: LogonChoice| {
        if is_apart {
            return Ok(());
        }
        let program = std::env::current_exe()?;
        let entry = LogonEntry { name: NAME.to_owned(), program, arguments: vec![MINIMIZED.to_owned()] };
        let wish = match choice {
            LogonChoice::On => LogonWish::Present,
            LogonChoice::Off => LogonWish::Absent,
        };
        if entry.sync(wish)? {
            tracing::info!(target: "claudemeter::logon", ?choice, "start at logon changed");
        }
        Ok(())
    })
}
