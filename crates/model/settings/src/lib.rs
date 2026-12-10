/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.683296
+ Revised: 	2026/12/10 08:43:30.450368
*/

//! Everything the user can choose, remembered between runs.
//!
//! Every field has a default and unknown or missing fields fall back to it, so a
//! settings file written by another version still loads. The JSON file itself is
//! written by the app crate's adapter; this crate only defines [`SettingsStore`].

mod file;
mod lenient;
mod meter;
mod newer;
mod preferences;
mod schema;
mod system;
mod updates;
mod view_state;

pub use file::JsonSettingsFile;
pub use meter::{DEFAULT_REFRESH_MINUTES, MeterPreferences};
pub use newer::{NEWER_DATA, NewerData};
pub use preferences::{Language, Settings, SettingsError, SettingsStore, ThemeMode};
pub use schema::{CURRENT_VERSION, SchemaVersion};
pub use system::SystemPreferences;
pub use updates::{SKIPPED_VERSION_MAX_LEN, UpdatePreferences};
pub use view_state::{Page, SettingsTab, WINDOW_LAYOUT, WindowPlacement};
