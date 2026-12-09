/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.433634
+ Revised: 	2026/12/09 17:10:24.433634
*/

//! Where the app keeps its files: under Breren's folder in the user's data and config folders.

use std::path::PathBuf;

use directories::ProjectDirs;

/// Names a folder to use instead of the user's own data and config folders.
pub const HOME_VARIABLE: &str = "CLAUDEMETER_HOME";

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub settings: PathBuf,
    pub logs: PathBuf,
    /// Throwaway files: update downloads.
    pub cache: PathBuf,
    /// Held by the one running copy.
    pub lock: PathBuf,
}

impl AppPaths {
    /// The user's folders, or `$CLAUDEMETER_HOME/data` and `/config` when that is set (tests, demos, portable use).
    pub fn for_user() -> Result<Self, String> {
        if let Some(home) = std::env::var_os(HOME_VARIABLE) {
            let home = PathBuf::from(home);
            return Ok(Self::under(home.join("data"), home.join("config")).with_cache(home.join("cache")));
        }
        let dirs = ProjectDirs::from("com", "Breren", "claudemeter").ok_or("no home folder was found for this user")?;
        Ok(Self::under(dirs.data_dir().to_path_buf(), dirs.config_dir().to_path_buf())
            .with_cache(dirs.cache_dir().to_path_buf()))
    }

    pub fn under(data: PathBuf, config: PathBuf) -> Self {
        Self {
            settings: config.join("settings.json"),
            logs: data.join("logs"),
            cache: data.join("cache"),
            lock: data.join("claudemeter.lock"),
        }
    }

    pub fn with_cache(mut self, cache: PathBuf) -> Self {
        self.cache = cache;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_sit_under_the_data_and_config_folders() {
        let paths = AppPaths::under(PathBuf::from("data"), PathBuf::from("config"));
        assert_eq!(paths.settings, PathBuf::from("config").join("settings.json"));
        assert_eq!(paths.logs, PathBuf::from("data").join("logs"));
        assert_eq!(paths.lock, PathBuf::from("data").join("claudemeter.lock"));
    }
}
