/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:46:38.241417
+ Revised: 	2026/12/09 17:54:25.166764
*/

//! Which Claude Code version runs here, from the `*Version` fields of Claude Code's own
//! `.claude.json`. Read-only, like the credentials file.

use std::path::PathBuf;

use serde_json::Value;

use crate::CONFIG_DIR_VARIABLE;

/// `.claude.json` holds history and grows; past this it isn't read.
const SIZE_LIMIT: u64 = 32 * 1024 * 1024;

/// The newest Claude Code version this user has run; `None` when the file or the fields are missing.
pub fn installed_claude_code_version() -> Option<String> {
    let path = state_file()?;
    let size = std::fs::metadata(&path).ok()?.len();
    if size > SIZE_LIMIT {
        tracing::warn!(target: "claudemeter::sign_in", size, "Claude Code's state file is too large to read");
        return None;
    }
    let bytes = std::fs::read(&path)
        .inspect_err(
            |error| tracing::warn!(target: "claudemeter::sign_in", %error, "Claude Code's state file unreadable"),
        )
        .ok()?;
    newest_version(&bytes)
}

/// `$CLAUDE_CONFIG_DIR/.claude.json`, else `~/.claude.json`.
fn state_file() -> Option<PathBuf> {
    match std::env::var_os(CONFIG_DIR_VARIABLE) {
        Some(folder) => Some(PathBuf::from(folder).join(".claude.json")),
        None => Some(directories::BaseDirs::new()?.home_dir().join(".claude.json")),
    }
}

/// The highest `major.minor.patch` among the top-level fields whose name ends in `Version`.
pub fn newest_version(bytes: &[u8]) -> Option<String> {
    let root: Value = serde_json::from_slice(bytes).ok()?;
    root.as_object()?
        .iter()
        .filter(|(name, _)| name.ends_with("Version"))
        .filter_map(|(_, value)| value.as_str())
        .filter_map(|text| Some((numbers(text)?, text)))
        .max_by_key(|(numbers, _)| *numbers)
        .map(|(_, text)| text.to_owned())
}

fn numbers(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.split('.').map(str::parse::<u32>);
    let version = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    parts.next().is_none().then_some(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_version_field_wins() {
        let file =
            br#"{"lastOnboardingVersion":"2.1.126","lastSeenVersion":"2.1.337","migrationVersion":11,"name":"9.9.9"}"#;
        assert_eq!(newest_version(file).as_deref(), Some("2.1.337"));
    }

    #[test]
    fn no_version_is_none() {
        assert_eq!(newest_version(br#"{"lastOnboardingVersion":"soon"}"#), None);
        assert_eq!(newest_version(b"not json"), None);
        assert_eq!(newest_version(br#"["2.1.1"]"#), None);
    }

    #[test]
    fn numbers_compare_as_numbers() {
        let file = br#"{"aVersion":"2.1.99","bVersion":"2.1.100"}"#;
        assert_eq!(newest_version(file).as_deref(), Some("2.1.100"));
    }
}
