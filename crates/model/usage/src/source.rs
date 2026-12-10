/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.703449
+ Revised: 	2026/12/10 12:43:17.951533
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
    /// A sign-in the service knows but won't let read usage (403): one made without that
    /// permission, such as a token for running Claude Code elsewhere.
    #[error("Claude Code's sign-in isn't allowed to read usage; sign in again in Claude Code")]
    SignInRefused,
    #[error("the usage service asked to slow down; claudemeter will try again later")]
    RateLimited,
    #[error("the usage service couldn't be reached: {0}")]
    Unreachable(network::HttpError),
    #[error("the usage service answered in a way claudemeter doesn't understand: {0}")]
    Unreadable(String),
    /// The sign-in file exists but can't be read or parsed (not the service's fault).
    #[error("Claude Code's sign-in file couldn't be read: {0}")]
    SignInUnreadable(String),
}

/// Reads usage and the account; blocks, so it runs off the UI thread.
pub trait UsageSource: Send + Sync {
    fn usage(&self) -> Result<UsageReport, UsageError>;
    fn account(&self) -> Result<Account, UsageError>;
}
