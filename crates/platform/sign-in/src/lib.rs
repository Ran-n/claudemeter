/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.539053
+ Revised: 	2026/12/09 17:54:24.214899
*/

//! Claude Code's sign-in, as it stores it: `<config>/.credentials.json`, where `<config>` is
//! `$CLAUDE_CONFIG_DIR` or `~/.claude`. claudemeter only ever reads this file: it never writes
//! it and never renews the token itself, because renewing could sign Claude Code out (a renewal
//! token may only be usable once). When the token has expired, Claude Code renews it on its
//! next use and claudemeter picks the new one up on its next read.
//!
//! Does not own the HTTP requests (the `usage` model crate) or the path override for tests,
//! which the composition root passes in.

use std::fmt;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde_json::Value;
use thiserror::Error;

mod version;

pub use version::{installed_claude_code_version, newest_version};

/// The file name inside Claude Code's config folder.
pub const CREDENTIALS_FILE: &str = ".credentials.json";
/// Names Claude Code's config folder instead of `~/.claude`.
pub const CONFIG_DIR_VARIABLE: &str = "CLAUDE_CONFIG_DIR";
/// Larger files are refused: a credentials file is a few hundred bytes.
const SIZE_LIMIT: u64 = 64 * 1024;

/// A bearer token; prints as `[hidden]` so it can't reach a log by accident.
#[derive(Clone, PartialEq, Eq)]
pub struct AccessToken(String);

impl AccessToken {
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into())
    }

    /// The token itself, only for the `Authorization` header.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[hidden]")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignIn {
    pub token: AccessToken,
    /// When the token stops working; `None` when the file doesn't say.
    pub expires_at: Option<DateTime<Utc>>,
}

impl SignIn {
    pub fn has_expired(&self, now: DateTime<Utc>) -> bool {
        self.expires_at.is_some_and(|at| at <= now)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SignInError {
    #[error("Claude Code's credentials file wasn't found at {0}")]
    Missing(PathBuf),
    #[error("Claude Code's credentials file couldn't be read: {0}")]
    Unreadable(String),
    #[error("Claude Code's credentials file holds no Claude sign-in")]
    NoToken,
}

/// Reads the current sign-in; blocks on the disk (Strategy, so tests use a fake).
pub trait ReadSignIn: Send + Sync {
    fn read(&self) -> Result<SignIn, SignInError>;
}

/// The credentials file at a fixed path, read again on every call so a renewal is seen.
#[derive(Debug, Clone)]
pub struct CredentialsFile {
    path: PathBuf,
}

impl CredentialsFile {
    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    /// Where Claude Code keeps it for this user; `None` without a home folder.
    pub fn for_user() -> Option<Self> {
        let folder = match std::env::var_os(CONFIG_DIR_VARIABLE) {
            Some(folder) => PathBuf::from(folder),
            None => directories::BaseDirs::new()?.home_dir().join(".claude"),
        };
        Some(Self::at(folder.join(CREDENTIALS_FILE)))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl ReadSignIn for CredentialsFile {
    fn read(&self) -> Result<SignIn, SignInError> {
        let metadata = std::fs::metadata(&self.path).map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => SignInError::Missing(self.path.clone()),
            _ => SignInError::Unreadable(error.to_string()),
        })?;
        if metadata.len() > SIZE_LIMIT {
            return Err(SignInError::Unreadable("the file is far larger than a credentials file".to_owned()));
        }
        let bytes = std::fs::read(&self.path).map_err(|error| SignInError::Unreadable(error.to_string()))?;
        parse(&bytes)
    }
}

/// The `claudeAiOauth` entry of the file.
pub fn parse(bytes: &[u8]) -> Result<SignIn, SignInError> {
    // The parser's message could quote the file, token included, so only its position is kept.
    let root: Value = serde_json::from_slice(bytes).map_err(|error| {
        SignInError::Unreadable(format!("not JSON (line {}, column {})", error.line(), error.column()))
    })?;
    let entry = &root["claudeAiOauth"];
    let token = entry["accessToken"].as_str().filter(|token| !token.trim().is_empty()).ok_or(SignInError::NoToken)?;
    let expires_at = entry["expiresAt"].as_i64().and_then(DateTime::from_timestamp_millis);
    Ok(SignIn { token: AccessToken::new(token), expires_at })
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    const FILE: &[u8] = br#"{"claudeAiOauth":{"accessToken":"sk-test","refreshToken":"r","expiresAt":1796834381595}}"#;

    #[test]
    fn reads_the_token_and_its_expiry() {
        let sign_in = parse(FILE).unwrap();
        assert_eq!(sign_in.token.reveal(), "sk-test");
        assert_eq!(sign_in.expires_at, DateTime::from_timestamp_millis(1_796_834_381_595));
    }

    #[test]
    fn the_token_never_prints() {
        let shown = format!("{:?}", parse(FILE).unwrap());
        assert!(!shown.contains("sk-test") && shown.contains("[hidden]"), "{shown}");
    }

    #[test]
    fn a_broken_file_never_quotes_its_contents() {
        let error = parse(br#"{"claudeAiOauth":{"accessToken":"sk-secret""#).unwrap_err();
        assert!(matches!(&error, SignInError::Unreadable(text) if !text.contains("sk-secret")), "{error:?}");
    }

    #[test]
    fn a_file_without_a_claude_sign_in_says_so() {
        assert_eq!(parse(br#"{"other":{}}"#), Err(SignInError::NoToken));
        assert_eq!(parse(br#"{"claudeAiOauth":{"accessToken":"  "}}"#), Err(SignInError::NoToken));
    }

    #[test]
    fn expiry_is_judged_against_the_given_time() {
        let at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let sign_in = SignIn { token: AccessToken::new("t"), expires_at: Some(at) };
        assert!(sign_in.has_expired(at));
        assert!(!sign_in.has_expired(at - chrono::Duration::seconds(1)));
        assert!(!SignIn { expires_at: None, ..sign_in }.has_expired(at));
    }

    #[test]
    fn the_file_is_read_from_disk_each_time() {
        let folder = tempfile::tempdir().unwrap();
        let file = CredentialsFile::at(folder.path().join(CREDENTIALS_FILE));
        assert_eq!(file.read(), Err(SignInError::Missing(file.path().to_path_buf())));
        std::fs::write(file.path(), FILE).unwrap();
        assert_eq!(file.read().unwrap().token.reveal(), "sk-test");
        std::fs::write(file.path(), br#"{"claudeAiOauth":{"accessToken":"renewed"}}"#).unwrap();
        assert_eq!(file.read().unwrap().token.reveal(), "renewed");
    }

    #[test]
    fn an_oversized_file_is_refused_unread() {
        let folder = tempfile::tempdir().unwrap();
        let file = CredentialsFile::at(folder.path().join(CREDENTIALS_FILE));
        std::fs::write(file.path(), vec![b' '; (SIZE_LIMIT + 1) as usize]).unwrap();
        assert!(matches!(file.read(), Err(SignInError::Unreadable(_))));
    }
}
