/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.825723
+ Revised: 	2026/12/10 08:01:55.473146
*/

//! The tray icon: a click opens the window, its menu opens, runs the app's main background action,
//! and quits. Where the desktop has no tray, starting it fails and the caller must not hide.

mod icon;
#[cfg(any(windows, target_os = "macos"))]
#[path = "native.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "notifier.rs"]
mod platform;

use std::sync::Arc;

use thiserror::Error;

pub use icon::TrayPicture;
pub use platform::Tray;

/// The menu's words, in the language in use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayLabels {
    pub tooltip: String,
    pub open: String,
    pub action: String,
    pub quit: String,
}

/// Where the icon sits on the screen, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    Open,
    Action,
    Quit,
}

/// Called on whatever thread the system uses; hand the event on and return.
pub type OnEvent = Arc<dyn Fn(TrayEvent) + Send + Sync>;

#[derive(Debug, Error)]
#[error("the tray icon can't be shown: {0}")]
pub struct TrayError(pub String);

impl TrayError {
    pub(crate) fn of(error: impl std::fmt::Display) -> Self {
        Self(error.to_string())
    }
}
