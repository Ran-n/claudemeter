/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.703449
+ Revised: 	2026/12/09 17:10:26.703449
*/

//! Where usage comes from (Strategy), so the session and the tests can use a fake.

use thiserror::Error;

use crate::{Account, UsageReport};

/// Why usage couldn't be read; each says what the user can do.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UsageError {
    #[error("Claude Code isn't signed in on this computer; sign in to it first")]
    SignedOut,
    #[error("Claude Code's sign-in has expired; open Claude Code to renew it")]
    SignInExpired,
    #[error("the usage service asked to slow down; claudemeter will try again later")]
    RateLimited,
    #[error("the usage service couldn't be reached: {0}")]
    Unreachable(String),
    #[error("the usage service answered in a way claudemeter doesn't understand: {0}")]
    Unreadable(String),
}

/// Reads usage and the account; blocks, so it runs off the UI thread.
pub trait UsageSource: Send + Sync {
    fn usage(&self) -> Result<UsageReport, UsageError>;
    fn account(&self) -> Result<Account, UsageError>;
}
