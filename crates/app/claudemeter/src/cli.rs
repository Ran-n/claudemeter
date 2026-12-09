/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.995588
+ Revised: 	2026/12/09 17:10:23.995588
*/

//! Command-line arguments.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Gui(StartMode),
    Version,
    Help,
}

pub fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Command, String> {
    let command = match arguments.next().as_deref() {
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

/// `claudemeter X.Y.Z`, exactly: the installer test compares it with the installed-app record.
pub fn version_line() -> String {
    format!("claudemeter {}", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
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
    fn version_line_carries_the_manifest_version() {
        assert_eq!(version_line(), format!("claudemeter {}", env!("CARGO_PKG_VERSION")));
        assert!(HELP.contains("Breren") && HELP.contains("PBL) v2.0"));
    }
}
