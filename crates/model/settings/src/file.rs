/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.633296
+ Revised: 	2026/12/09 17:10:24.633296
*/

//! The settings file: pretty-printed JSON in the user's config folder.

use std::path::PathBuf;

use crate::{Settings, SettingsError, SettingsStore};

/// Settings kept as pretty-printed JSON, replaced atomically on every save.
pub struct JsonSettingsFile {
    path: PathBuf,
}

impl JsonSettingsFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl SettingsStore for JsonSettingsFile {
    fn load(&self) -> Result<Settings, SettingsError> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tracing::info!(target: "claudemeter::settings", path = %self.path.display(), "no settings yet, using defaults");
                return Ok(Settings::default());
            }
            Err(error) => return Err(SettingsError::Io(error.to_string())),
        };
        serde_json::from_str(&text).map_err(|error| {
            tracing::warn!(target: "claudemeter::settings", %error, "settings file is damaged");
            SettingsError::Damaged(error.to_string())
        })
    }

    fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        let io = |error: std::io::Error| SettingsError::Io(error.to_string());
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder).map_err(io)?;
        }
        let text = serde_json::to_string_pretty(settings).map_err(|error| SettingsError::Io(error.to_string()))?;
        let partial = self.path.with_extension("json.partial");
        std::fs::write(&partial, text).map_err(io)?;
        std::fs::rename(&partial, &self.path).map_err(io)?;
        tracing::debug!(target: "claudemeter::settings", "settings saved");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThemeMode;

    #[test]
    fn no_file_means_the_defaults() {
        let folder = tempfile::tempdir().unwrap();
        let file = JsonSettingsFile::new(folder.path().join("settings.json"));
        assert_eq!(file.load().unwrap(), Settings::default());
    }

    #[test]
    fn saved_settings_load_back() {
        let folder = tempfile::tempdir().unwrap();
        let file = JsonSettingsFile::new(folder.path().join("nested").join("settings.json"));
        let settings = Settings { theme: ThemeMode::Dark, ..Settings::default() };
        file.save(&settings).unwrap();
        assert_eq!(file.load().unwrap(), settings);
        assert!(!folder.path().join("nested").join("settings.json.partial").exists());
    }

    #[test]
    fn a_damaged_file_is_reported_as_damaged() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        std::fs::write(&path, "{not json").unwrap();
        assert!(matches!(JsonSettingsFile::new(path).load(), Err(SettingsError::Damaged(_))));
    }
}
