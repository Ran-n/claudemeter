/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.360282
+ Revised: 	2026/12/09 17:10:26.360282
*/

//! The usage service as Claude Code's `/usage` asks it, with Claude Code's own sign-in.

use std::sync::Arc;

use network::{HttpClient, HttpError};
use sign_in::{ReadSignIn, SignIn, SignInError};

use crate::{Account, UsageError, UsageReport, UsageSource, parse_profile, parse_usage};

pub const API_BASE: &str = "https://api.anthropic.com";
pub const USAGE_PATH: &str = "/api/oauth/usage";
pub const PROFILE_PATH: &str = "/api/oauth/profile";
/// The header value Claude Code sends to these endpoints.
pub const BETA_HEADER: &str = "oauth-2025-04-20";
/// Answers are a few kilobytes; anything past this is refused.
const ANSWER_LIMIT: u64 = 1024 * 1024;

/// [`UsageSource`] over HTTPS (Adapter over the HTTP client and the sign-in file).
pub struct AnthropicUsage {
    base: String,
    sign_in: Arc<dyn ReadSignIn>,
    http: Arc<dyn HttpClient>,
}

impl AnthropicUsage {
    /// `base` is [`API_BASE`] except in tests, which point it at a local server.
    pub fn new(base: impl Into<String>, sign_in: Arc<dyn ReadSignIn>, http: Arc<dyn HttpClient>) -> Self {
        Self { base: base.into(), sign_in, http }
    }

    /// GETs `path` with the sign-in. A refused sign-in reads the file once more (Claude Code may
    /// have renewed it meanwhile) and tries again; a second refusal means it has expired.
    fn get(&self, path: &str) -> Result<Vec<u8>, UsageError> {
        match self.get_once(path, &self.current_sign_in()?) {
            Err(HttpError::Status(401 | 403)) => {
                tracing::info!(target: "claudemeter::usage", "sign-in refused; reading it again");
                self.get_once(path, &self.current_sign_in()?).map_err(refusal_means_expired)
            }
            answer => answer.map_err(refusal_means_expired),
        }
    }

    fn get_once(&self, path: &str, sign_in: &SignIn) -> Result<Vec<u8>, HttpError> {
        let authorization = format!("Bearer {}", sign_in.token.reveal());
        let headers = [
            ("Authorization", authorization.as_str()),
            ("anthropic-beta", BETA_HEADER),
            ("Accept", "application/json"),
        ];
        self.http.get(&format!("{}{path}", self.base), &headers, ANSWER_LIMIT)
    }

    /// The sign-in from the file; an expired one isn't sent at all.
    fn current_sign_in(&self) -> Result<SignIn, UsageError> {
        let sign_in = self.sign_in.read().map_err(|error| {
            tracing::warn!(target: "claudemeter::usage", %error, "no usable sign-in");
            match error {
                SignInError::Missing(_) | SignInError::NoToken => UsageError::SignedOut,
                SignInError::Unreadable(detail) => UsageError::Unreadable(detail),
            }
        })?;
        if sign_in.has_expired(chrono::Utc::now()) {
            return Err(UsageError::SignInExpired);
        }
        Ok(sign_in)
    }
}

fn refusal_means_expired(error: HttpError) -> UsageError {
    match error {
        HttpError::Status(401 | 403) => UsageError::SignInExpired,
        HttpError::Status(429) => UsageError::RateLimited,
        other => UsageError::Unreachable(other.to_string()),
    }
}

impl UsageSource for AnthropicUsage {
    fn usage(&self) -> Result<UsageReport, UsageError> {
        parse_usage(&self.get(USAGE_PATH)?)
    }

    fn account(&self) -> Result<Account, UsageError> {
        parse_profile(&self.get(PROFILE_PATH)?)
    }
}

#[cfg(test)]
mod tests;
