/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.007006
+ Revised: 	2026/12/10 08:01:53.274989
*/

use serde::{Deserialize, Serialize};

/// The longest skipped version used; a longer one is not a version, so [`UpdatePreferences::skipped`]
/// hides it. The stored text is left as it is.
pub const SKIPPED_VERSION_MAX_LEN: usize = 64;

/// How the in-app updater behaves, remembered between runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatePreferences {
    pub check_automatically: bool,
    /// Seconds since the Unix epoch of the last **successful** check.
    pub last_check: Option<i64>,
    /// A version the user chose to skip; it and older ones aren't offered.
    pub skipped_version: Option<String>,
}

impl Default for UpdatePreferences {
    fn default() -> Self {
        Self { check_automatically: true, last_check: None, skipped_version: None }
    }
}

impl UpdatePreferences {
    /// The skipped version, if it is short enough to be one; the update crate parses it.
    pub fn skipped(&self) -> Option<&str> {
        self.skipped_version.as_deref().filter(|text| !text.is_empty() && text.len() <= SKIPPED_VERSION_MAX_LEN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_automatically_by_default() {
        let preferences = UpdatePreferences::default();
        assert!(preferences.check_automatically);
        assert_eq!(preferences.last_check, None);
    }

    #[test]
    fn an_overlong_skipped_version_is_ignored() {
        let preferences =
            UpdatePreferences { skipped_version: Some("1".repeat(SKIPPED_VERSION_MAX_LEN + 1)), ..Default::default() };
        assert_eq!(preferences.skipped(), None);
        let preferences = UpdatePreferences { skipped_version: Some("1.2.3".to_owned()), ..Default::default() };
        assert_eq!(preferences.skipped(), Some("1.2.3"));
    }
}
