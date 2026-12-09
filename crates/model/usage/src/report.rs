/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.622657
+ Revised: 	2026/12/09 17:54:24.059801
*/

//! Everything one usage answer holds.

use crate::{Credits, Limit, ResetGrant};

/// One surface's share of the weekly use (Claude Code, chats, …).
#[derive(Debug, Clone, PartialEq)]
pub struct UsageShare {
    /// The service's code for the surface (`claude_code`, `other`, …); empty when it sent none.
    pub key: String,
    /// The service's English name for it.
    pub name: String,
    /// Percent of the weekly limit this surface used.
    pub percent_of_limit: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsageReport {
    /// In the service's order: session first, then weekly, then per model.
    pub limits: Vec<Limit>,
    pub credits: Option<Credits>,
    pub shares: Vec<UsageShare>,
    /// Limit resets the plan grants; empty when it grants none.
    pub resets: Vec<ResetGrant>,
}

impl UsageReport {
    /// The highest share of any limit, for the tray's summary.
    pub fn highest_percent(&self) -> Option<f64> {
        self.limits.iter().map(Limit::clamped_percent).reduce(f64::max)
    }
}
