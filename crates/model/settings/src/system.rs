/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.968575
+ Revised: 	2026/12/09 17:10:24.968575
*/

//! How the app sits in the system: the tray and starting at logon.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SystemPreferences {
    /// Closing the window keeps the app running in the tray.
    pub close_to_tray: bool,
    /// Start at logon, hidden in the tray.
    pub start_at_logon: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_are_off_by_default_and_in_older_files() {
        let parsed: SystemPreferences = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed, SystemPreferences { close_to_tray: false, start_at_logon: false });
    }
}
