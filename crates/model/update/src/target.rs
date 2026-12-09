/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.110701
+ Revised: 	2026/12/09 17:10:26.110701
*/

//! Which build this is, and the one definition of every release file's name.

use semver::Version;

use crate::debug;

/// The program's file name stem and the prefix of every release file.
pub const APP: &str = "claudemeter";
/// The name shown to people.
pub const APP_DISPLAY: &str = "claudemeter";

/// A platform releases are built for: `<os>-<arch>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    WindowsX86_64,
}

impl Target {
    /// Every supported target; the release workflow builds each. claudemeter supports Windows
    /// only: it reads Claude Code's sign-in where Windows keeps it (see `docs/design-decisions.md`).
    pub const ALL: [Target; 1] = [Target::WindowsX86_64];

    pub fn key(self) -> &'static str {
        match self {
            Target::WindowsX86_64 => "windows-x86_64",
        }
    }

    pub fn from_key(key: &str) -> Option<Target> {
        Self::ALL.into_iter().find(|target| target.key() == key)
    }

    fn portable_suffix(self) -> &'static str {
        match self {
            Target::WindowsX86_64 => ".exe",
        }
    }

    /// Inno Setup on Windows.
    fn setup_extension(self) -> &'static str {
        match self {
            Target::WindowsX86_64 => "exe",
        }
    }
}

/// The two forms every target ships in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// One file that runs from wherever it is put; also what the updater downloads.
    Portable,
    Setup,
}

impl Form {
    pub fn from_key(key: &str) -> Option<Form> {
        match key {
            "portable" => Some(Form::Portable),
            "setup" => Some(Form::Setup),
            _ => None,
        }
    }
}

/// `claudemeter-<version>-<target>-portable[.exe]` or `claudemeter-<version>-<target>-setup.<ext>`.
pub fn asset_name(version: &Version, target: Target, form: Form) -> String {
    let stem = format!("{APP}-{version}-{}", target.key());
    match form {
        Form::Portable => format!("{stem}-portable{}", target.portable_suffix()),
        Form::Setup => format!("{stem}-setup.{}", target.setup_extension()),
    }
}

pub fn checksum_name(asset: &str) -> String {
    format!("{asset}.b3")
}

pub fn signature_name(asset: &str) -> String {
    format!("{asset}.minisig")
}

/// A release build knows its target; anything else was built from source and never updates itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    Release(Target),
    Source,
}

/// This program's build: the target compiled in by the release workflow (or, in a debug build,
/// the test override).
pub fn build() -> Build {
    let overridden = debug::value(debug::TARGET_VAR);
    build_from(overridden.as_deref().or(option_env!("CLAUDEMETER_RELEASE_TARGET")))
}

/// The build a target value describes; an unknown value is logged and means a build from source.
pub fn build_from(value: Option<&str>) -> Build {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Build::Source,
        Some(key) => Target::from_key(key).map(Build::Release).unwrap_or_else(|| {
            tracing::warn!(target: "claudemeter::update", key, "unknown release target; treating this as a build from source");
            Build::Source
        }),
    }
}

pub fn current_version() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("the package version is semver")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_every_form_with_its_marker() {
        let version = Version::parse("1.2.3-beta.1").unwrap();
        assert_eq!(
            asset_name(&version, Target::WindowsX86_64, Form::Portable),
            "claudemeter-1.2.3-beta.1-windows-x86_64-portable.exe"
        );
        assert_eq!(
            asset_name(&version, Target::WindowsX86_64, Form::Setup),
            "claudemeter-1.2.3-beta.1-windows-x86_64-setup.exe"
        );
        assert_eq!(checksum_name("a"), "a.b3");
        assert_eq!(signature_name("a"), "a.minisig");
    }

    #[test]
    fn only_a_known_target_is_a_release_build() {
        assert_eq!(build_from(None), Build::Source);
        assert_eq!(build_from(Some("")), Build::Source);
        assert_eq!(build_from(Some("plan9-mips")), Build::Source);
        assert_eq!(build_from(Some("linux-x86_64")), Build::Source, "not a supported target");
        assert_eq!(build_from(Some("windows-x86_64")), Build::Release(Target::WindowsX86_64));
        for target in Target::ALL {
            assert_eq!(Target::from_key(target.key()), Some(target));
        }
    }
}
