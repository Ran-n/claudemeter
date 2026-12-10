/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.972863
+ Revised: 	2026/12/10 08:19:51.972863
*/

//! The installed-app record in the Windows registry, as the updater reads and writes it.

use std::path::PathBuf;

use update::{InstallRecord, RecordValues, UNINSTALL_KEY};

/// Inno Setup's uninstall entry: the per-user one, or the all-users one the administrator's helper reads.
pub struct WindowsRecord(desktop::UninstallEntry);

impl WindowsRecord {
    pub fn per_user() -> Self {
        Self(desktop::UninstallEntry::new(UNINSTALL_KEY))
    }

    pub fn all_users() -> Self {
        Self(desktop::UninstallEntry::all_users(UNINSTALL_KEY))
    }
}

impl InstallRecord for WindowsRecord {
    fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
        self.0.install_location().map_err(|error| error.to_string())
    }

    fn version(&self) -> Result<Option<String>, String> {
        self.0.display_version().map_err(|error| error.to_string())
    }

    fn write(&self, values: &RecordValues) -> Result<(), String> {
        let fields = desktop::RecordFields {
            display_name: &values.display_name,
            version: &values.display_version,
            major: values.major,
            minor: values.minor,
        };
        self.0.write(&fields).map_err(|error| error.to_string())
    }
}
