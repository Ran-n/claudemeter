/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.996973
+ Revised: 	2026/12/10 08:01:54.945300
*/

//! What the app needs from Windows: the logon entry, the installed-app record, replacing the
//! running program, window stacking and cloaking, the console, and the installer's running mark.
//! Knows nothing of releases or signatures.

mod autostart;
mod console;
mod launch;
#[cfg(all(windows, feature = "test-window"))]
pub mod real_input;
mod record;
mod replace;
mod running_mark;
#[cfg(feature = "test-window")]
pub mod test_window;
mod window;

pub use autostart::{LogonEntry, LogonWish};
pub use console::attach_parent_console;
pub use launch::launch_detached;
pub use record::{RecordFields, UninstallEntry};
pub use replace::replace_running_program;
pub use running_mark::{RUNNING_MUTEX, RunningMark};
pub use window::{Stacking, set_stacking, show_hidden};
