/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.029669
+ Revised: 	2026/12/10 09:39:37.548329
*/

//! Every updater sentence about the status, translated, built from typed reasons (never raw error
//! text). The problem sentences are in `words::problems`.

use chrono::{DateTime, FixedOffset};
use network::HttpError;
use settings::Language;
use ui::{Text, format_clock, tr, tr_with};
use update::{Build, ReleaseError, Status, Target};

pub(crate) use problems::problem_line;

mod problems;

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

/// The translated sentence for a failed network request, shared by the status and the problems.
fn http_reason(language: Language, error: &HttpError) -> String {
    match error {
        HttpError::Timeout => tr(language, Text::ReasonTimeout).to_owned(),
        HttpError::HostNotFound => tr(language, Text::ReasonHostNotFound).to_owned(),
        HttpError::ConnectionFailed => tr(language, Text::ReasonConnectionFailed).to_owned(),
        HttpError::TooLarge => tr(language, Text::ReasonTooLarge).to_owned(),
        HttpError::NotHttps => tr(language, Text::ReasonNotHttps).to_owned(),
        HttpError::Tls => tr(language, Text::ReasonTls).to_owned(),
        HttpError::Status(code) => tr_with(language, Text::ReasonStatus, &[&code.to_string()]),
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

/// "at 14:02" for the last successful check on the session's clock, or "never" before one.
pub(crate) fn checked_when(language: Language, checked: Option<DateTime<FixedOffset>>) -> String {
    match checked {
        Some(at) => tr_with(language, Text::CheckedAt, &[&format_clock(at)]),
        None => tr(language, Text::CheckedNever).to_owned(),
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
    fn a_check_time_reads_at_the_clock_or_never() {
        let at = DateTime::parse_from_rfc3339("2026-12-10T14:02:00+01:00").unwrap();
        assert_eq!(checked_when(Language::English, Some(at)), "at 14:02");
        assert_eq!(checked_when(Language::Spanish, Some(at)), "a las 14:02");
        assert_eq!(checked_when(Language::English, None), "never");
        assert_eq!(checked_when(Language::Spanish, None), "nunca");
    }

    #[test]
    fn a_source_build_says_how_to_update() {
        assert!(status_line(Language::English, Some(&Status::SourceBuild), "").contains("git pull"));
        assert!(
            build_label(Language::English, Build::Release(Target::WindowsX86_64)).ends_with("Windows x86-64 release")
        );
    }
}
