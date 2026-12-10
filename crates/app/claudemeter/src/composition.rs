/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.031823
+ Revised: 	2026/12/10 10:04:24.552960
*/

//! The only place that knows every concrete type: the settings file, Claude Code's sign-in file,
//! the HTTPS client and the usage service, or the stand-in under the test driver.

use std::sync::Arc;
use std::time::Duration;

use network::{HttpOptions, UreqHttp};
use session::{Clock, Notice, Services};
use settings::{JsonSettingsFile, Settings, SettingsError, SettingsStore};
use sign_in::CredentialsFile;
use usage::{API_BASE, AnthropicUsage, CLAUDE_CODE_FALLBACK_VERSION, UsageSource, claude_code_user_agent};

use crate::paths::AppPaths;

/// The date and time in a damaged settings file's kept name.
const DAMAGED_STAMP: &str = "%Y%m%d-%H%M%S";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
pub const USER_AGENT: &str = concat!("claudemeter/", env!("CARGO_PKG_VERSION"));

/// Everything built at start-up.
pub struct Wiring {
    pub services: Services,
    pub settings: Settings,
    /// A problem met while loading settings, to show once the window is open.
    pub notice: Option<Notice>,
}

pub fn wire(paths: &AppPaths) -> Result<Wiring, String> {
    let settings_file = Arc::new(JsonSettingsFile::new(paths.settings.clone()));
    let (settings, notice) = load_settings(settings_file.as_ref(), paths);
    // A file that couldn't be read may still hold the user's settings: never save defaults over it.
    let store: Arc<dyn SettingsStore> =
        if notice == Some(Notice::SettingsUnreadable) { Arc::new(LeftAlone) } else { settings_file };
    let services = Services { logon: crate::logon::sync(), settings: store, usage: usage_source()?, clock: clock() };
    Ok(Wiring { services, settings, notice })
}

/// The real service with Claude Code's sign-in; under the test driver the stand-in.
fn usage_source() -> Result<Arc<dyn UsageSource>, String> {
    #[cfg(debug_assertions)]
    if crate::driver::is_active() {
        return Ok(Arc::new(crate::stand_in::StandInUsage));
    }
    let sign_in = CredentialsFile::for_user().ok_or("no home folder was found for this user")?;
    tracing::info!(target: "claudemeter", "reading Claude Code's sign-in");
    let version = sign_in::installed_claude_code_version().unwrap_or_else(|| CLAUDE_CODE_FALLBACK_VERSION.to_owned());
    tracing::info!(target: "claudemeter", %version, "asking for usage as Claude Code");
    let http = UreqHttp::new(&HttpOptions {
        user_agent: claude_code_user_agent(&version),
        connect_timeout: CONNECT_TIMEOUT,
        total_timeout: Some(REQUEST_TIMEOUT),
        https_only: true,
    });
    Ok(Arc::new(AnthropicUsage::new(API_BASE, Arc::new(sign_in), Arc::new(http))))
}

/// The real time; under the test driver the stand-in's fixed moment.
fn clock() -> Clock {
    #[cfg(debug_assertions)]
    if crate::driver::is_active() {
        return Clock::Fixed(crate::stand_in::now());
    }
    Clock::System
}

/// The saved settings; on a damaged file the defaults, with the file kept aside so nothing is lost.
fn load_settings(file: &dyn SettingsStore, paths: &AppPaths) -> (Settings, Option<Notice>) {
    match file.load() {
        Ok(settings) => (settings, None),
        Err(error) => {
            tracing::error!(target: "claudemeter", %error, "settings not loaded, using defaults");
            let SettingsError::Damaged(_) = error else {
                return (Settings::default(), Some(Notice::SettingsUnreadable));
            };
            // Dated, so a later damaged file never replaces an earlier one the user may want back.
            let stamp = chrono::Local::now().format(DAMAGED_STAMP);
            let aside = paths.settings.with_extension(format!("json.damaged-{stamp}"));
            if let Err(error) = std::fs::rename(&paths.settings, &aside) {
                // Still in place: saving would overwrite it, so it is left alone like an unreadable one.
                tracing::error!(target: "claudemeter", %error, "damaged settings file could not be kept aside");
                return (Settings::default(), Some(Notice::SettingsUnreadable));
            }
            (Settings::default(), Some(Notice::SettingsDamaged))
        }
    }
}

/// Stands in for a settings file that couldn't be read at start-up: saves nothing, so the file
/// stays as the user left it. The notice already told them their changes won't be kept.
struct LeftAlone;

impl SettingsStore for LeftAlone {
    fn load(&self) -> Result<Settings, SettingsError> {
        Ok(Settings::default())
    }

    fn save(&self, _: &Settings) -> Result<(), SettingsError> {
        tracing::warn!(target: "claudemeter", "settings not saved: the file couldn't be read at start-up");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> (tempfile::TempDir, AppPaths) {
        let folder = tempfile::tempdir().unwrap();
        let paths = AppPaths::under(folder.path().join("data"), folder.path().join("config"));
        (folder, paths)
    }

    #[test]
    fn wires_a_fresh_install_with_defaults() {
        let (_folder, paths) = paths();
        let wiring = wire(&paths).unwrap();
        assert_eq!(wiring.settings, Settings::default());
        assert!(wiring.notice.is_none());
    }

    #[test]
    fn a_damaged_settings_file_is_kept_aside_and_reported() {
        let (_folder, paths) = paths();
        std::fs::create_dir_all(paths.settings.parent().unwrap()).unwrap();
        std::fs::write(&paths.settings, "{ broken").unwrap();
        let wiring = wire(&paths).unwrap();
        assert_eq!(wiring.notice, Some(Notice::SettingsDamaged));
        let folder = paths.settings.parent().unwrap();
        let kept: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("settings.json.damaged-"))
            .collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(std::fs::read_to_string(kept[0].path()).unwrap(), "{ broken");
    }

    #[cfg(windows)]
    #[test]
    fn an_unreadable_settings_file_is_reported_and_never_saved_over() {
        use std::os::windows::fs::OpenOptionsExt;
        let (_folder, paths) = paths();
        std::fs::create_dir_all(paths.settings.parent().unwrap()).unwrap();
        std::fs::write(&paths.settings, r#"{"theme":"dark"}"#).unwrap();
        // Another program holding the file with no sharing: reading it fails, as when it is locked.
        let lock = std::fs::OpenOptions::new().read(true).share_mode(0).open(&paths.settings).unwrap();
        let wiring = wire(&paths).unwrap();
        assert_eq!(wiring.notice, Some(Notice::SettingsUnreadable));
        drop(lock);
        wiring.services.settings.save(&Settings::default()).unwrap();
        assert_eq!(std::fs::read_to_string(&paths.settings).unwrap(), r#"{"theme":"dark"}"#);
    }

    #[cfg(windows)]
    #[test]
    fn a_damaged_file_that_cannot_be_moved_aside_is_never_saved_over() {
        use std::os::windows::fs::OpenOptionsExt;
        /// `FILE_SHARE_READ`: others may read it, but not rename or delete it.
        const SHARE_READ: u32 = 1;
        let (_folder, paths) = paths();
        std::fs::create_dir_all(paths.settings.parent().unwrap()).unwrap();
        std::fs::write(&paths.settings, "{ broken").unwrap();
        let lock = std::fs::OpenOptions::new().read(true).share_mode(SHARE_READ).open(&paths.settings).unwrap();
        let wiring = wire(&paths).unwrap();
        assert_eq!(wiring.notice, Some(Notice::SettingsUnreadable));
        drop(lock);
        wiring.services.settings.save(&Settings::default()).unwrap();
        assert_eq!(std::fs::read_to_string(&paths.settings).unwrap(), "{ broken");
    }
}
