/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.682721
+ Revised: 	2026/12/09 17:10:28.682721
*/

//! The rendered UI test harness: the real app in its test-driver mode, on the stand-in usage, in
//! a scratch folder outside the user's profile, its window hidden, captured with `PrintWindow`
//! and clicked with posted messages.

pub mod app;
mod fresh;
pub mod home;
pub mod image;
pub mod layout;
pub mod pixels;
pub mod readme;
pub mod scratch;
pub mod snapshot;

pub use app::TestApp;
pub use home::Home;
pub use image::Image;
pub use scratch::Scratch;
