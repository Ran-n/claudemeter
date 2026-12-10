/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.848063
+ Revised: 	2026/12/10 08:43:32.236216
*/

//! The in-app updater inside the window. The rules live in the `update` crate; this adds the
//! timers, the worker threads, the banner and the Settings section.

mod banner;
mod checking;
mod downloading;
mod model;
mod newer;
mod section;
mod services;
mod words;
mod worker;

pub use banner::render as banner;
pub use checking::{AutoCheck, CheckOrigin};
pub use model::{Phase, Problem, QuitPlan, Updater};
pub use section::render as section;
pub use services::{HttpFactory, Purpose, UpdateServices};
pub use words::build_label;
