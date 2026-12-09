/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:47:12.040032
+ Revised: 	2026/12/09 17:54:25.102656
*/

//! Limit resets the plan grants (`cedar_ember` in the usage answer): each wipes the usage of some
//! limits once, on request, until it ends. claudemeter only shows them; it never uses one.

use chrono::{DateTime, Utc};

/// One grant of resets, as the service names and counts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResetGrant {
    /// The service's English description ("One full limit reset (November 2026)").
    pub label: String,
    pub left: u32,
    pub total: u32,
    /// When unused resets of this grant lapse.
    pub ends_at: Option<DateTime<Utc>>,
    /// Whether one could be used right now.
    pub usable_now: bool,
}

impl ResetGrant {
    pub fn is_used_up(&self) -> bool {
        self.left == 0
    }
}

/// Every reset still usable across the grants.
pub fn resets_left(grants: &[ResetGrant]) -> u32 {
    grants.iter().map(|grant| grant.left).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant(left: u32) -> ResetGrant {
        ResetGrant { label: "Reset".to_owned(), left, total: 1, ends_at: None, usable_now: left > 0 }
    }

    #[test]
    fn resets_left_add_up_and_used_grants_say_so() {
        let grants = [grant(0), grant(1), grant(1)];
        assert_eq!(resets_left(&grants), 2);
        assert!(grants[0].is_used_up());
        assert!(!grants[1].is_used_up());
    }
}
