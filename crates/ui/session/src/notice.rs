/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.861412
+ Revised: 	2026/12/09 17:10:29.861412
*/

/// A problem with the app itself the user needs to see, kept until dismissed or replaced.
/// Usage problems are not notices: the meter shows them in place, beside the last figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// Settings could not be written.
    SettingsNotSaved,
    /// The settings file was damaged at start-up; defaults are in use.
    SettingsDamaged,
}
