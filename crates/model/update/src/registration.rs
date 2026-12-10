/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.711861
+ Revised: 	2026/12/10 08:43:30.987424
*/

//! Keeping the system's installed-app record at the running version after an in-app update,
//! which swaps only the program. A portable copy elsewhere never touches the record.

use std::path::{Path, PathBuf};

use semver::Version;

use crate::target::APP_DISPLAY;

/// The installer's application id; it never changes, so a newer installer upgrades in place.
pub const APP_ID: &str = "{EFEE1958-81B0-4EFF-A902-A4AD91C02B5E}";
/// Where Inno Setup records a per-user install, under `HKEY_CURRENT_USER`.
pub const UNINSTALL_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{EFEE1958-81B0-4EFF-A902-A4AD91C02B5E}_is1";

/// The values written to the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordValues {
    pub display_name: String,
    pub display_version: String,
    pub major: u32,
    pub minor: u32,
}

impl RecordValues {
    pub fn for_version(version: &Version) -> Self {
        Self {
            display_name: APP_DISPLAY.to_owned(),
            display_version: version.to_string(),
            major: u32::try_from(version.major).unwrap_or(u32::MAX),
            minor: u32::try_from(version.minor).unwrap_or(u32::MAX),
        }
    }
}

/// The system's record of an installed copy.
pub trait InstallRecord {
    /// The folder the installer put the program in, when it is installed.
    fn installed_folder(&self) -> Result<Option<PathBuf>, String>;
    fn version(&self) -> Result<Option<String>, String>;
    /// Writes every value, `DisplayVersion` last, so a partial failure is retried next start.
    fn write(&self, values: &RecordValues) -> Result<(), String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registration {
    Updated,
    AlreadyRight,
    PortableElsewhere,
    NotRegistered,
}

/// Brings the record to the version `version` gives, when the running program is the installed one.
/// The version is read only then, so a copy that isn't the installed one never runs its `--version`.
pub fn sync_registration(
    record: &dyn InstallRecord,
    program_folder: &Path,
    version: &dyn Fn() -> Result<Version, String>,
) -> Result<Registration, String> {
    let Some(installed) = record.installed_folder()? else { return Ok(Registration::NotRegistered) };
    if !same_folder(&installed, program_folder) {
        return Ok(Registration::PortableElsewhere);
    }
    let version = version()?;
    if record.version()?.as_deref() == Some(version.to_string().as_str()) {
        return Ok(Registration::AlreadyRight);
    }
    record.write(&RecordValues::for_version(&version))?;
    tracing::info!(target: "claudemeter::update", %version, "installed-app record updated");
    Ok(Registration::Updated)
}

/// Equal ignoring case and trailing separators (Windows paths).
fn same_folder(a: &Path, b: &Path) -> bool {
    let normal = |path: &Path| path.to_string_lossy().trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase();
    normal(a) == normal(b)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[derive(Default)]
    struct Fake {
        folder: Option<PathBuf>,
        version: RefCell<Option<String>>,
        writes: RefCell<Vec<RecordValues>>,
    }

    impl InstallRecord for Fake {
        fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
            Ok(self.folder.clone())
        }
        fn version(&self) -> Result<Option<String>, String> {
            Ok(self.version.borrow().clone())
        }
        fn write(&self, values: &RecordValues) -> Result<(), String> {
            *self.version.borrow_mut() = Some(values.display_version.clone());
            self.writes.borrow_mut().push(values.clone());
            Ok(())
        }
    }

    fn installed(version: &str) -> Fake {
        Fake {
            folder: Some(PathBuf::from(r"C:\Users\x\AppData\Local\Programs\claudemeter\")),
            version: RefCell::new(Some(version.to_owned())),
            ..Fake::default()
        }
    }

    const RUNNING: &str = r"c:\users\x\appdata\local\programs\CLAUDEMETER";

    #[test]
    fn updates_a_stale_record() {
        let record = installed("0.1.0");
        assert_eq!(
            sync_registration(&record, Path::new(RUNNING), &|| Ok(Version::new(0, 2, 0))),
            Ok(Registration::Updated)
        );
        assert_eq!(
            record.writes.borrow()[0],
            RecordValues {
                display_name: "claudemeter".to_owned(),
                display_version: "0.2.0".to_owned(),
                major: 0,
                minor: 2
            }
        );
    }

    #[test]
    fn leaves_a_right_record() {
        let record = installed("0.2.0");
        assert_eq!(
            sync_registration(&record, Path::new(RUNNING), &|| Ok(Version::new(0, 2, 0))),
            Ok(Registration::AlreadyRight)
        );
        assert!(record.writes.borrow().is_empty());
    }

    #[test]
    fn a_portable_copy_elsewhere_never_writes() {
        let record = installed("0.1.0");
        let result = sync_registration(&record, Path::new(r"D:\tools"), &|| Ok(Version::new(0, 2, 0)));
        assert_eq!(result, Ok(Registration::PortableElsewhere));
        assert!(record.writes.borrow().is_empty());
    }

    #[test]
    fn nothing_registered() {
        assert_eq!(
            sync_registration(&Fake::default(), Path::new(RUNNING), &|| Ok(Version::new(0, 2, 0))),
            Ok(Registration::NotRegistered)
        );
    }

    /// The installer script must use the same id, or updates would write to a key nobody reads.
    #[test]
    fn the_key_matches_the_installers_app_id() {
        let script = include_str!("../../../../packaging/windows/claudemeter.iss");
        let id = APP_ID.trim_start_matches('{').trim_end_matches('}');
        assert!(script.contains(&format!("AppId={{{{{id}}}")), "the .iss AppId must be {APP_ID}");
        assert!(UNINSTALL_KEY.ends_with(&format!("{APP_ID}_is1")));
    }
}
