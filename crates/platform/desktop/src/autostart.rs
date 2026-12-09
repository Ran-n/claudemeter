/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.795047
+ Revised: 	2026/12/09 17:10:26.795047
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
    pub program: PathBuf,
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
mod windows {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};

    use super::*;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    fn not_found_as_none<T>(result: io::Result<T>) -> io::Result<Option<T>> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    impl LogonEntry {
        /// The command line, every part quoted: a path may hold spaces.
        pub(super) fn text(&self) -> String {
            let program = format!("\"{}\"", self.program.display());
            self.arguments.iter().fold(program, |line, argument| format!("{line} {argument}"))
        }

        pub(super) fn read(&self) -> io::Result<Option<String>> {
            let key = not_found_as_none(RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_KEY, KEY_READ))?;
            key.map_or(Ok(None), |key| not_found_as_none(key.get_value(&self.name)))
        }

        pub(super) fn write(&self) -> io::Result<()> {
            let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey_with_flags(RUN_KEY, KEY_WRITE)?;
            key.set_value(&self.name, &self.text())
        }

        pub(super) fn remove(&self) -> io::Result<()> {
            let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_KEY, KEY_WRITE)?;
            not_found_as_none(key.delete_value(&self.name)).map(drop)
        }
    }
}

#[cfg(not(windows))]
mod files {
    use std::path::Path;

    use super::*;

    fn home() -> io::Result<PathBuf> {
        std::env::var_os("HOME").map(PathBuf::from).ok_or_else(|| io::Error::other("no home folder"))
    }

    impl LogonEntry {
        fn path(&self) -> io::Result<PathBuf> {
            if cfg!(target_os = "macos") {
                return Ok(home()?.join("Library/LaunchAgents").join(format!("com.breren.{}.plist", self.name)));
            }
            let config = std::env::var_os("XDG_CONFIG_HOME").filter(|folder| Path::new(folder).is_absolute());
            let config = config.map_or_else(|| home().map(|home| home.join(".config")), |folder| Ok(folder.into()))?;
            Ok(config.join("autostart").join(format!("{}.desktop", self.name)))
        }

        pub(super) fn text(&self) -> String {
            let program = self.program.display().to_string();
            let arguments = self.arguments.iter().map(String::as_str);
            let words: Vec<&str> = std::iter::once(program.as_str()).chain(arguments).collect();
            if cfg!(target_os = "macos") { launch_agent(&self.name, &words) } else { desktop_entry(&self.name, &words) }
        }

        pub(super) fn read(&self) -> io::Result<Option<String>> {
            match std::fs::read_to_string(self.path()?) {
                Ok(text) => Ok(Some(text)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error),
            }
        }

        pub(super) fn write(&self) -> io::Result<()> {
            let path = self.path()?;
            if let Some(folder) = path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(path, self.text())
        }

        pub(super) fn remove(&self) -> io::Result<()> {
            match std::fs::remove_file(self.path()?) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            }
        }
    }
}

/// A freedesktop autostart entry; each word quoted as its `Exec` key asks.
#[cfg(any(test, not(windows)))]
fn desktop_entry(name: &str, words: &[&str]) -> String {
    let quoted: Vec<String> = words
        .iter()
        .map(|word| {
            let escaped: String = word
                .chars()
                .flat_map(|c| match c {
                    // Escaped once for the quoted word and once more for the key's own value.
                    '\\' => "\\\\\\\\".chars().collect::<Vec<_>>(),
                    '"' | '`' | '$' => vec!['\\', '\\', c],
                    '%' => vec!['%', '%'],
                    other => vec![other],
                })
                .collect();
            format!("\"{escaped}\"")
        })
        .collect();
    format!("[Desktop Entry]\nType=Application\nName={name}\nExec={}\nTerminal=false\n", quoted.join(" "))
}

#[cfg(any(test, not(windows)))]
fn launch_agent(name: &str, words: &[&str]) -> String {
    let words: String = words
        .iter()
        .map(|word| word.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
        .map(|word| format!("\t\t<string>{word}</string>\n"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\t<key>Label</key>\n\t<string>com.breren.{name}</string>\n\
         \t<key>ProgramArguments</key>\n\t<array>\n{words}\t</array>\n\t<key>RunAtLoad</key>\n\t<true/>\n</dict>\n</plist>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entries_quote_awkward_paths() {
        let text = desktop_entry("app", &["/opt/My $App/100%", "--minimized"]);
        assert!(text.contains("Exec=\"/opt/My \\\\$App/100%%\" \"--minimized\"\n"), "{text}");
    }

    #[test]
    fn launch_agents_escape_markup() {
        let text = launch_agent("app", &["/Apps/A&B", "--minimized"]);
        assert!(text.contains("<string>/Apps/A&amp;B</string>") && text.contains("com.breren.app"), "{text}");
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
