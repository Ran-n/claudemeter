/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.861412
+ Revised: 	2026/12/10 09:39:35.389450
*/

/// A problem with the app itself the user needs to see, kept until dismissed or replaced.
/// Usage problems are not notices: the meter shows them in place, beside the last figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// Settings could not be written.
    SettingsNotSaved,
    /// The settings file was damaged at start-up; defaults are in use.
    SettingsDamaged,
    /// The settings file couldn't be read at start-up (locked, no permission); defaults are in
    /// use and it is left as it is, never saved over.
    SettingsUnreadable,
    /// The log file couldn't be opened; the app runs on without one.
    LogsUnavailable,
}
