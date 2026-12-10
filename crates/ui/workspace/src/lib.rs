/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.267398
+ Revised: 	2026/12/10 12:19:37.831334
*/

//! The window shell: places the tabs and connects them (a mediator, no feature logic).

mod header;
mod notice_bar;
mod on_top;
mod shell;

pub use shell::{Workspace, note_placement, save_placement};
