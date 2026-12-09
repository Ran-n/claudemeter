/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.029669
+ Revised: 	2026/12/09 17:10:31.029669
*/

//! Every updater sentence, translated, built from typed reasons (never raw error text).

use network::HttpError;
use semver::Version;
use settings::Language;
use ui::{Text, tr, tr_with};
use update::{Build, DownloadError, InstallError, ReleaseError, Status, Target};

use crate::Problem;

/// "Version 1.2.3 · Windows x86-64 release" or "… · Built from source".
pub fn build_label(language: Language, build: Build) -> String {
    let kind = match build {
        Build::Release(target) => tr_with(language, Text::UpdateReleaseBuild, &[target_name(target)]),
        Build::Source => tr(language, Text::BuildFromSource).to_owned(),
    };
    tr_with(language, Text::UpdateVersion, &[env!("CARGO_PKG_VERSION"), &kind])
}

fn target_name(target: Target) -> &'static str {
    match target {
        Target::WindowsX86_64 => "Windows x86-64",
    }
}

fn http_reason(language: Language, error: &HttpError) -> String {
    match error {
        HttpError::Timeout => tr(language, Text::ReasonTimeout).to_owned(),
        HttpError::HostNotFound => tr(language, Text::ReasonHostNotFound).to_owned(),
        HttpError::ConnectionFailed => tr(language, Text::ReasonConnectionFailed).to_owned(),
        HttpError::TooLarge => tr(language, Text::ReasonTooLarge).to_owned(),
        HttpError::NotHttps => tr(language, Text::ReasonNotHttps).to_owned(),
        HttpError::Tls => tr(language, Text::ReasonTls).to_owned(),
        HttpError::Status(code) => tr_with(language, Text::ReasonStatus, &[&code.to_string()]),
        HttpError::Setup(_) => tr(language, Text::ReasonSetup).to_owned(),
    }
}

fn release_reason(language: Language, error: &ReleaseError) -> String {
    match error {
        ReleaseError::Http(error) => http_reason(language, error),
        ReleaseError::Crashed => tr(language, Text::ReasonCrashed).to_owned(),
        ReleaseError::Unparsable | ReleaseError::MissingField(_) | ReleaseError::BadTag(_) => {
            tr(language, Text::ReasonUnreadable).to_owned()
        }
    }
}

fn download_reason(language: Language, error: &DownloadError) -> String {
    match error {
        DownloadError::Http(error) => http_reason(language, error),
        DownloadError::BadChecksumFile => tr(language, Text::ReasonUnreadable).to_owned(),
        DownloadError::TooLarge => tr(language, Text::ReasonTooLarge).to_owned(),
        DownloadError::Stalled => tr(language, Text::ReasonStalled).to_owned(),
        DownloadError::TookTooLong => tr(language, Text::ReasonTookTooLong).to_owned(),
        DownloadError::Truncated => tr(language, Text::ReasonTruncated).to_owned(),
        DownloadError::Cancelled => tr(language, Text::ReasonCancelled).to_owned(),
        DownloadError::Disk(why) => tr_with(language, Text::ReasonDisk, &[why]),
        DownloadError::ChecksumMismatch | DownloadError::Signature(_) => {
            tr(language, Text::ReasonUnreadable).to_owned()
        }
    }
}

/// "GitHub: the server answered 429; GitLab: the request timed out".
fn reasons(language: Language, reasons: &[(String, ReleaseError)]) -> String {
    let parts: Vec<String> =
        reasons.iter().map(|(name, error)| format!("{name}: {}", release_reason(language, error))).collect();
    parts.join("; ")
}

/// The Settings line for a status; `checked` is the local time of the last successful check.
pub(crate) fn status_line(language: Language, status: Option<&Status>, checked: &str) -> String {
    match status {
        None => tr(language, Text::UpdateNotChecked).to_owned(),
        Some(Status::SourceBuild) => tr(language, Text::UpdateSourceBuild).to_owned(),
        Some(Status::UpToDate) => tr_with(language, Text::UpdateUpToDate, &[checked]),
        Some(Status::Available(offer)) => {
            tr_with(language, Text::UpdateAvailableLine, &[&offer.release.version.to_string(), checked])
        }
        Some(Status::NoBuild(version)) => tr_with(language, Text::UpdateNoBuild, &[&version.to_string()]),
        Some(Status::Skipped(version)) => tr_with(language, Text::UpdateSkippedLine, &[&version.to_string(), checked]),
        Some(Status::Failed(list)) => tr_with(language, Text::UpdateCheckFailed, &[&reasons(language, list)]),
    }
}

pub(crate) fn problem_line(language: Language, problem: &Problem, program: &str) -> String {
    let version = |version: &Version| version.to_string();
    match problem {
        Problem::CheckFailed(list) => tr_with(language, Text::UpdateCheckFailed, &[&reasons(language, list)]),
        Problem::Download { version: v, error: DownloadError::ChecksumMismatch, .. } => {
            tr_with(language, Text::UpdateChecksumRefused, &[&version(v)])
        }
        Problem::Download { version: v, error: DownloadError::Signature(_), .. } => {
            tr_with(language, Text::UpdateSignatureRefused, &[&version(v)])
        }
        Problem::Download { version: v, page, error } => {
            tr_with(language, Text::UpdateDownloadFailed, &[&version(v), &download_reason(language, error), page])
        }
        Problem::Install { page, error, .. } => {
            let why = match error {
                InstallError::Replace(why) => why.clone(),
                InstallError::Cancelled => tr(language, Text::ReasonCancelled).to_owned(),
            };
            tr_with(language, Text::UpdateReplaceFailed, &[program, &why, page])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sources_failing_reads_as_one_sentence() {
        let status = Status::Failed(vec![
            ("GitHub".to_owned(), ReleaseError::Http(HttpError::Status(429))),
            ("GitLab".to_owned(), ReleaseError::Http(HttpError::Timeout)),
        ]);
        assert_eq!(
            status_line(Language::English, Some(&status), "14:02"),
            "Couldn't check for updates: GitHub: the server answered 429; GitLab: the request timed out"
        );
        assert!(status_line(Language::Spanish, Some(&status), "14:02").contains("el servidor respondió 429"));
    }

    #[test]
    fn refusals_name_the_version_and_never_a_url() {
        let problem = Problem::Download {
            version: Version::new(1, 2, 0),
            page: "https://github.com/Ran-n/claudemeter/releases/tag/v1.2.0".to_owned(),
            error: DownloadError::ChecksumMismatch,
        };
        assert_eq!(
            problem_line(Language::English, &problem, "x"),
            "The download of claudemeter 1.2.0 didn't match its checksum, so it wasn't installed."
        );
    }

    #[test]
    fn a_source_build_says_how_to_update() {
        assert!(status_line(Language::English, Some(&Status::SourceBuild), "").contains("git pull"));
        assert!(
            build_label(Language::English, Build::Release(Target::WindowsX86_64)).ends_with("Windows x86-64 release")
        );
    }
}
