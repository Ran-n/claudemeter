/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.412307
+ Revised: 	2026/12/09 22:47:56.445852
*/

//! The usage tabs. Reads the session's latest figures and draws them; the refresh button
//! calls the session. The words for limits, plans and problems are in [`words`], kept apart
//! from drawing so they are tested without a window.

mod bar;
mod extras;
mod gauge;
mod sections;
mod tabs;
mod view;
pub mod words;

pub use bar::{BarLevel, bar_level};
pub use view::MeterView;
