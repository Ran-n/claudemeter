/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:55:19.446646
+ Revised: 	2026/12/10 08:00:08.458852
*/

//! The logon entry off Windows: an XDG autostart file on Linux, a LaunchAgent on macOS, both in
//! the user's own folders.

use std::path::Path;

use super::formats::{desktop_entry, launch_agent};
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
