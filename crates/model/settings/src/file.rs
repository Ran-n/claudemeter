/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.633296
+ Revised: 	2026/12/10 10:04:24.784177
*/

//! The settings file: pretty-printed JSON in the user's config folder.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{CURRENT_VERSION, NEWER_DATA, NewerData, SchemaVersion, Settings, SettingsError, SettingsStore};

/// Settings kept as pretty-printed JSON, replaced atomically on every save.
pub struct JsonSettingsFile {
    path: PathBuf,
    /// Raised when a loaded file was written by a newer version.
    newer: &'static NewerData,
    /// Held while a save writes: two saves at once would share the `.partial` file, and the one
    /// renamed last could be the older one.
    writing: std::sync::Mutex<()>,
}

impl JsonSettingsFile {
    pub fn new(path: PathBuf) -> Self {
        Self::with_newer_flag(path, &NEWER_DATA)
    }

    /// Like [`JsonSettingsFile::new`], with the flag to raise given (tests keep their own).
    pub fn with_newer_flag(path: PathBuf, newer: &'static NewerData) -> Self {
        Self { path, newer, writing: std::sync::Mutex::new(()) }
    }

    /// Raises the newer-data flag when the file's version is newer than this build knows.
    fn note_version(&self, settings: &Settings) {
        if settings.version.is_newer() {
            self.newer.raise();
            tracing::info!(target: "claudemeter::settings", version = settings.version.0, current = CURRENT_VERSION,
                "settings file was written by a newer version");
        }
    }

    /// The file's name alone for logs: the folder above it holds the user's name.
    fn file_name(&self) -> std::borrow::Cow<'_, str> {
        self.path.file_name().map_or(std::borrow::Cow::Borrowed("?"), |name| name.to_string_lossy())
    }

    /// Writes the new text to `partial`, flushes it to disk, then renames it over the settings file.
    fn write_partial(&self, partial: &Path, text: &str) -> std::io::Result<()> {
        let mut file = std::fs::File::create(partial)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(partial, &self.path)
    }
}

/// Deletes a `.partial` left by a failed save. Its absence is the normal case; any other failure
/// is logged, since a stale partial file is harmless but should not be silent.
fn discard_partial(partial: &Path) {
    match std::fs::remove_file(partial) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            tracing::warn!(target: "claudemeter::settings", %error, "could not delete a partial settings file")
        }
    }
}

impl SettingsStore for JsonSettingsFile {
    fn load(&self) -> Result<Settings, SettingsError> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tracing::info!(target: "claudemeter::settings", file = %self.file_name(), "no settings yet, using defaults");
                return Ok(Settings::default());
            }
            Err(error) => return Err(SettingsError::Io(error.to_string())),
        };
        let settings: Settings = serde_json::from_str(&text).map_err(|error| {
            tracing::warn!(target: "claudemeter::settings", %error, "settings file is damaged");
            SettingsError::Damaged(error.to_string())
        })?;
        self.note_version(&settings);
        Ok(settings)
    }

    fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        let io = |error: std::io::Error| SettingsError::Io(error.to_string());
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder).map_err(io)?;
        }
        // Always the format this build writes, even when a newer file was loaded (its unknown fields are not kept).
        let stored = Settings { version: SchemaVersion::default(), ..settings.clone() };
        let text = serde_json::to_string_pretty(&stored).map_err(|error| SettingsError::Io(error.to_string()))?;
        let partial = self.path.with_extension("json.partial");
        // A save that panicked can't have left the lock's data wrong: there is none.
        let _writing = self.writing.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Err(error) = self.write_partial(&partial, &text) {
            discard_partial(&partial);
            return Err(io(error));
        }
        tracing::debug!(target: "claudemeter::settings", "settings saved");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThemeMode;

    #[test]
    fn saves_at_the_same_time_never_fail_or_mix() {
        let folder = tempfile::tempdir().unwrap();
        let file = std::sync::Arc::new(JsonSettingsFile::new(folder.path().join("settings.json")));
        let savers: Vec<_> = [ThemeMode::Dark, ThemeMode::Light]
            .into_iter()
            .map(|theme| {
                let file = file.clone();
                std::thread::spawn(move || {
                    let settings = Settings { theme, ..Settings::default() };
                    (0..50).try_for_each(|_| file.save(&settings))
                })
            })
            .collect();
        for saver in savers {
            saver.join().unwrap().unwrap();
        }
        let theme = file.load().unwrap().theme;
        assert!(theme == ThemeMode::Dark || theme == ThemeMode::Light);
        assert!(!folder.path().join("settings.json.partial").exists());
    }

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
    fn a_failed_save_leaves_no_partial_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        // A non-empty folder where the file should go makes the final rename fail.
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("blocker"), "x").unwrap();
        let result = JsonSettingsFile::new(path).save(&Settings::default());
        assert!(matches!(result, Err(SettingsError::Io(_))));
        assert!(!folder.path().join("settings.json.partial").exists());
    }

    #[test]
    fn a_damaged_file_is_reported_as_damaged() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        std::fs::write(&path, "{not json").unwrap();
        assert!(matches!(JsonSettingsFile::new(path).load(), Err(SettingsError::Damaged(_))));
    }

    /// Writes `json` to a fresh folder and loads it with its own flag; returns the flag's state.
    fn load_with_flag(json: &str) -> (Settings, bool) {
        // A flag per call (leaked: a test's few bytes), so parallel tests never share one.
        let flag: &'static NewerData = Box::leak(Box::new(NewerData::new()));
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        std::fs::write(&path, json).unwrap();
        let settings = JsonSettingsFile::with_newer_flag(path, flag).load().unwrap();
        (settings, flag.is_raised())
    }

    #[test]
    fn a_newer_file_raises_the_flag_and_loads_leniently() {
        let (settings, raised) = load_with_flag(r#"{"version":2,"theme":"dark","future_field":{"x":1}}"#);
        assert!(raised);
        assert_eq!(settings.theme, crate::ThemeMode::Dark);
    }

    #[test]
    fn the_current_file_does_not_raise_the_flag() {
        assert!(!load_with_flag(r#"{"version":1,"theme":"dark"}"#).1);
        assert!(!load_with_flag("{}").1);
    }

    #[test]
    fn a_saved_file_is_written_in_the_current_format() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        std::fs::write(&path, r#"{"version":5}"#).unwrap();
        let file = JsonSettingsFile::new(path.clone());
        let settings = file.load().unwrap();
        file.save(&settings).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"version\": 1"), "{text}");
    }
}
