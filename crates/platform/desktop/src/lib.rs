/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.996973
+ Revised: 	2026/12/09 17:10:26.996973
*/

//! What the updater needs from the operating system. Knows nothing of releases or signatures.

mod autostart;
mod console;
mod launch;
mod record;
mod replace;
#[cfg(feature = "test-window")]
pub mod test_window;
mod window;

pub use autostart::{LogonEntry, LogonWish};
pub use console::attach_parent_console;
pub use launch::launch_detached;
pub use record::{RecordFields, UninstallEntry};
pub use replace::replace_running_program;
pub use window::{Stacking, set_stacking, show_hidden};
