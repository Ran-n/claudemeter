/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.995588
+ Revised: 	2026/12/10 09:39:31.863641
*/

//! Command-line arguments.

use std::path::PathBuf;

use update::REPLACE_FLAG;

pub const HELP: &str = "\
claudemeter — shows how much of your Claude plan you've used.
Made by Breren · https://breren.com · PayBack License (PBL) v2.0

Usage:
  claudemeter             open the app
  claudemeter --minimized start hidden in the tray
  claudemeter --version   show the version
  claudemeter --help      show this help

It reads Claude Code's own sign-in (read-only) and asks the same usage service
as Claude Code's /usage. Sign in to Claude Code on this computer first.
Set LOG_LEVEL (error, warn, info, debug) to change how much is logged.";

/// Starts the app hidden in the tray; what the logon entry passes.
pub const MINIMIZED: &str = "--minimized";

/// How the app starts: with its window, or hidden in the tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartMode {
    Window,
    Tray,
}

impl StartMode {
    /// The arguments that start a copy this way.
    pub fn arguments(self) -> Vec<String> {
        match self {
            StartMode::Window => Vec::new(),
            StartMode::Tray => vec![MINIMIZED.to_owned()],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Gui(StartMode),
    Version,
    Help,
    /// The administrator's replacement, with its download, or why the arguments were refused.
    ReplaceInstalled(Result<PathBuf, String>),
}

pub fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Command, String> {
    let first = arguments.next();
    if first.as_deref() == Some(REPLACE_FLAG) {
        // Its own exit codes: a bad call exits 1, not the usage error's 2 (see main).
        let rest: Vec<String> = arguments.collect();
        return Ok(Command::ReplaceInstalled(parse_replace(&rest)));
    }
    let command = match first.as_deref() {
        None => Command::Gui(StartMode::Window),
        Some(MINIMIZED) => Command::Gui(StartMode::Tray),
        Some("--version" | "-V") => Command::Version,
        Some("--help" | "-h" | "help") => Command::Help,
        Some(other) => return Err(format!("unknown argument: {other}")),
    };
    match arguments.next() {
        Some(extra) => Err(format!("unexpected argument: {extra}")),
        None => Ok(command),
    }
}

/// `<download>`: the one argument after `--replace-installed`. The program is the running one and
/// the checksum comes from the download's signature, so neither is an argument.
fn parse_replace(arguments: &[String]) -> Result<PathBuf, String> {
    match arguments {
        [download] => Ok(PathBuf::from(download)),
        [] => Err(format!("{REPLACE_FLAG} needs the download")),
        _ => Err(format!("{REPLACE_FLAG} takes one argument: the download")),
    }
}

/// `claudemeter X.Y.Z`, exactly: the installer test compares it with the installed-app record.
pub fn version_line() -> String {
    format!("claudemeter {}", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn parse_words(words: &[&str]) -> Result<Command, String> {
        parse(words.iter().map(|word| word.to_string()))
    }

    #[test]
    fn parses_every_command() {
        assert_eq!(parse_words(&[]), Ok(Command::Gui(StartMode::Window)));
        assert_eq!(parse_words(&["--minimized"]), Ok(Command::Gui(StartMode::Tray)));
        assert_eq!(parse_words(&["--version"]), Ok(Command::Version));
        assert_eq!(parse_words(&["-V"]), Ok(Command::Version));
        assert_eq!(parse_words(&["--help"]), Ok(Command::Help));
    }

    #[test]
    fn refuses_unknown_and_extra_arguments() {
        assert!(parse_words(&["sell"]).is_err());
        assert!(parse_words(&["--minimized", "now"]).is_err());
    }

    #[test]
    fn a_tray_start_passes_minimized_again() {
        assert_eq!(StartMode::Tray.arguments(), ["--minimized"]);
        assert!(StartMode::Window.arguments().is_empty());
    }

    #[test]
    fn parses_the_replace_helper_argument() {
        let download = r"C:\Users\x\AppData\Local\claudemeter\updates\claudemeter-update-1";
        let arguments = update::helper_arguments(Path::new(download));
        assert_eq!(parse(arguments.into_iter()), Ok(Command::ReplaceInstalled(Ok(PathBuf::from(download)))));
    }

    #[test]
    fn the_old_program_and_checksum_arguments_are_no_longer_accepted() {
        let hash = "ab".repeat(32);
        for words in [
            vec![REPLACE_FLAG],
            vec![REPLACE_FLAG, r"C:\Program Files\x\claudemeter.exe", "d", hash.as_str()],
            vec![REPLACE_FLAG, "p.exe", "d"],
            vec![REPLACE_FLAG, "d", "extra"],
        ] {
            let parsed = parse_words(&words);
            assert!(matches!(parsed, Ok(Command::ReplaceInstalled(Err(_)))), "{words:?} gave {parsed:?}");
        }
    }

    #[test]
    fn version_line_carries_the_manifest_version() {
        assert_eq!(version_line(), format!("claudemeter {}", env!("CARGO_PKG_VERSION")));
        assert!(HELP.contains("Breren") && HELP.contains("PBL) v2.0"));
    }
}
