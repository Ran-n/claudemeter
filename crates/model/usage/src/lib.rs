/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.407419
+ Revised: 	2026/12/10 16:32:38.087764
*/

//! Claude plan usage, without any window: what the usage service says, read tolerantly.
//!
//! The service is the one Claude Code's `/usage` asks; Anthropic doesn't document it, so every
//! field may be missing or renamed and unknown limits are shown by their own name instead of
//! breaking the parse. The sign-in comes from the `sign_in` platform crate; HTTP from `network`.
//! The window, timers and tray live in the `ui/` and `app/` crates.

mod account;
mod client;
mod limit;
mod money;
mod parse;
mod report;
mod resets;
mod schedule;
mod source;

pub use account::{Account, LinkedOrg, Plan};
pub use client::{
    ACCOUNT_PATH, API_BASE, AnthropicUsage, BETA_HEADER, CLAUDE_CODE_FALLBACK_VERSION, PROFILE_PATH, USAGE_PATH,
    claude_code_user_agent, prepaid_path,
};
pub use limit::{Limit, LimitKind, Severity, nearest_limit};
pub use money::{Credits, Money};
pub use parse::{parse_linked_org, parse_prepaid_balance, parse_profile, parse_usage};
pub use report::{UsageReport, UsageShare};
pub use resets::{ResetGrant, resets_left};
pub use schedule::{MAX_BACKOFF, REFRESH_MINUTES_RANGE, next_refresh_in};
pub use source::{UsageError, UsageSource};
