/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.795047
+ Revised: 	2026/12/10 08:01:54.881025
*/

//! Starting the app at logon, per user and without administrator rights: the Run key on Windows,
//! an autostart entry on Linux, a LaunchAgent on macOS.

use std::io;
use std::path::PathBuf;

/// Whether the logon entry should exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogonWish {
    Present,
    Absent,
}

/// One logon entry: what it is called and what it starts.
#[derive(Debug, Clone)]
pub struct LogonEntry {
    /// The entry's name: a registry value, or a file's stem.
    pub name: String,
    /// The executable the entry starts.
    pub program: PathBuf,
    /// Arguments passed to the executable, such as `--minimized`.
    pub arguments: Vec<String>,
}

impl LogonEntry {
    /// Brings the entry in line with `wish`: written when missing or stale (the app moved),
    /// removed when not wanted. Says whether anything changed.
    pub fn sync(&self, wish: LogonWish) -> io::Result<bool> {
        let current = self.read()?;
        match (wish, current) {
            (LogonWish::Present, Some(text)) if text == self.text() => Ok(false),
            (LogonWish::Present, _) => self.write().map(|()| true),
            (LogonWish::Absent, None) => Ok(false),
            (LogonWish::Absent, Some(_)) => self.remove().map(|()| true),
        }
    }
}

#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
mod files;

#[cfg(any(test, not(windows)))]
mod formats;

/// An argument as a Windows command line reads it: plain when it has no space, tab or quote and is
/// not empty; otherwise wrapped in quotes, with each inner quote escaped by a backslash.
#[cfg(any(test, windows))]
fn quote_argument(argument: &str) -> String {
    if !argument.is_empty() && !argument.contains([' ', '\t', '"']) {
        return argument.to_owned();
    }
    format!("\"{}\"", argument.replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_are_quoted_only_when_they_need_it() {
        assert_eq!(quote_argument("--minimized"), "--minimized");
        assert_eq!(quote_argument("my file.txt"), "\"my file.txt\"");
        assert_eq!(quote_argument(""), "\"\"");
        assert_eq!(quote_argument("say \"hi\""), "\"say \\\"hi\\\"\"");
    }

    /// Under a name of its own, never the app's real entry.
    #[cfg(windows)]
    #[test]
    fn the_entry_is_written_refreshed_and_removed() {
        let name = format!("claudemeter-test-{}", std::process::id());
        let entry = |program: &str| LogonEntry {
            name: name.clone(),
            program: program.into(),
            arguments: vec!["--minimized".to_owned()],
        };
        let (old, new) = (entry(r"C:\old place\app.exe"), entry(r"C:\new\app.exe"));
        assert!(old.sync(LogonWish::Present).unwrap());
        assert_eq!(old.read().unwrap().as_deref(), Some(r#""C:\old place\app.exe" --minimized"#));
        assert!(!old.sync(LogonWish::Present).unwrap(), "nothing to change");
        assert!(new.sync(LogonWish::Present).unwrap(), "the app moved");
        assert!(new.sync(LogonWish::Absent).unwrap());
        assert_eq!(new.read().unwrap(), None);
        assert!(!new.sync(LogonWish::Absent).unwrap(), "already gone");
    }
}
