/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.830514
+ Revised: 	2026/12/09 17:10:28.830514
*/

//! Scratch folders under the shared profile (`%PUBLIC%\claudemeter-tests`), never under the user's
//! own: any path the app shows would otherwise name the user, and captures become committed images.

use std::path::{Path, PathBuf};

pub struct Scratch {
    path: PathBuf,
}

impl Scratch {
    /// A fresh folder `<shared>/claudemeter-tests/<name>-<pid>`; fails if its path names the user.
    pub fn new(name: &str) -> Result<Scratch, String> {
        let shared = std::env::var("PUBLIC").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
        let path = shared.join("claudemeter-tests").join(format!("{name}-{}", std::process::id()));
        if let Some(word) = names_the_user(&path) {
            return Err(format!("the scratch folder's path names the user ({} characters)", word.len()));
        }
        if path.exists() {
            std::fs::remove_dir_all(&path).map_err(|error| error.to_string())?;
        }
        std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        Ok(Scratch { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.path) {
            eprintln!("scratch folder {} not removed: {error}", self.path.display());
        }
    }
}

fn names_the_user(path: &Path) -> Option<String> {
    let account = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default().to_lowercase();
    let profile = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    let folder = profile.rsplit(['\\', '/']).next().unwrap_or_default().to_lowercase();
    path.components()
        .map(|part| part.as_os_str().to_string_lossy().to_lowercase())
        .find(|part| (!account.is_empty() && *part == account) || (!folder.is_empty() && *part == folder))
}
