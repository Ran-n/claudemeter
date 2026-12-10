/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.996973
+ Revised: 	2026/12/10 09:39:34.594552
*/

//! What the app needs from Windows: the logon entry, the installed-app record, replacing the
//! running program, window stacking and cloaking, the console, and the installer's running mark.
//! Knows nothing of releases or signatures.

mod autostart;
mod console;
mod elevate;
mod error_box;
mod launch;
mod leftovers;
mod probe;
#[cfg(all(windows, feature = "test-window"))]
pub mod real_input;
mod record;
mod replace;
mod running_mark;
mod swap;
#[cfg(feature = "test-window")]
pub mod test_window;
mod window;

pub use autostart::{LogonEntry, LogonWish};
pub use console::attach_parent_console;
pub use elevate::{ERROR_CANCELLED, join_arguments, quote_argument, run_elevated};
pub use error_box::show_error_box;
pub use launch::launch_detached;
pub use leftovers::remove_leftovers;
pub use probe::probe_beside;
pub use record::{Hive, RecordFields, UninstallEntry};
pub use replace::{replace_program, schedule_removal};
pub use running_mark::{RUNNING_MUTEX, RunningMark};
pub use swap::{ASIDE, STAGED, StdOps, SwapOps, sibling, swap_in};
pub use window::{Stacking, set_stacking, show_hidden};
