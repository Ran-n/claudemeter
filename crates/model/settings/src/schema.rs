/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:11:40.752108
+ Revised: 	2026/12/10 08:43:32.948020
*/

//! The settings file's format version: which format this build reads and writes.

use serde::{Deserialize, Serialize};

/// The format this build reads and writes. A file without a `version` is this version.
pub const CURRENT_VERSION: u32 = 1;

/// The `version` of a settings file. Its default is [`CURRENT_VERSION`], so a missing field reads
/// as the current format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SchemaVersion(pub u32);

impl Default for SchemaVersion {
    fn default() -> Self {
        Self(CURRENT_VERSION)
    }
}

impl SchemaVersion {
    /// Written by a newer version of the app, so it may hold fields this build doesn't know.
    pub fn is_newer(self) -> bool {
        self.0 > CURRENT_VERSION
    }
}

#[cfg(test)]
mod tests {
    use crate::Settings;

    fn version_of(json: &str) -> u32 {
        serde_json::from_str::<Settings>(json).unwrap().version.0
    }

    #[test]
    fn a_missing_version_is_the_current_one() {
        assert_eq!(version_of("{}"), 1);
        assert!(!serde_json::from_str::<Settings>("{}").unwrap().version.is_newer());
    }

    #[test]
    fn the_current_version_is_not_newer() {
        assert!(!serde_json::from_str::<Settings>(r#"{"version":1}"#).unwrap().version.is_newer());
    }

    #[test]
    fn a_later_version_is_newer() {
        assert_eq!(version_of(r#"{"version":2}"#), 2);
        assert!(serde_json::from_str::<Settings>(r#"{"version":7,"theme":"dark"}"#).unwrap().version.is_newer());
    }

    #[test]
    fn a_version_this_build_cannot_read_counts_as_current() {
        assert_eq!(version_of(r#"{"version":"two"}"#), 1);
        assert_eq!(version_of(r#"{"version":-3}"#), 1);
    }
}
