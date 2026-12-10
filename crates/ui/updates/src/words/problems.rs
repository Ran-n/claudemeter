/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:07.896686
+ Revised: 	2026/12/10 11:29:38.356631
*/

//! The sentences for an update's problems (a failed check, download or install), translated from
//! typed reasons; the system's own words are logged, never shown.

use semver::Version;
use settings::Language;
use ui::{Text, tr, tr_with};
use update::{DownloadError, HelperReason, InstallError};

use super::{http_reason, reasons};
use crate::Problem;

fn download_reason(language: Language, error: &DownloadError) -> String {
    match error {
        DownloadError::Http(error) => http_reason(language, error),
        DownloadError::BadChecksumFile => tr(language, Text::ReasonUnreadable).to_owned(),
        DownloadError::TooLarge => tr(language, Text::ReasonTooLarge).to_owned(),
        DownloadError::Stalled => tr(language, Text::ReasonStalled).to_owned(),
        DownloadError::TookTooLong => tr(language, Text::ReasonTookTooLong).to_owned(),
        DownloadError::Truncated => tr(language, Text::ReasonTruncated).to_owned(),
        DownloadError::Cancelled => tr(language, Text::ReasonCancelled).to_owned(),
        DownloadError::Interrupted => tr(language, Text::ReasonInterrupted).to_owned(),
        // The system's own words for the failure are logged, not shown: they are English.
        DownloadError::Disk(_) => tr(language, Text::ReasonDisk).to_owned(),
        DownloadError::ChecksumMismatch | DownloadError::Signature(_) => {
            tr(language, Text::ReasonUnreadable).to_owned()
        }
    }
}

/// The translated reason the administrator's copy gave. Its English detail is logged, not shown.
fn helper_reason(language: Language, reason: HelperReason) -> String {
    let text = match reason {
        HelperReason::Unsigned => Text::ReasonHelperUnsigned,
        HelperReason::WrongStatement => Text::ReasonHelperWrongStatement,
        HelperReason::NotNewer => Text::ReasonHelperNotNewer,
        HelperReason::Checksum => Text::ReasonHelperChecksum,
        HelperReason::ReplaceFailed | HelperReason::Record => Text::ReasonReplace,
    };
    tr(language, text).to_owned()
}

/// The banner sentence for a problem.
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
                InstallError::Administrator { reason: Some(reason), .. } => helper_reason(language, *reason),
                InstallError::Replace(_) | InstallError::Administrator { .. } => {
                    tr(language, Text::ReasonReplace).to_owned()
                }
                InstallError::Cancelled => tr(language, Text::ReasonCancelled).to_owned(),
                InstallError::NoPermission => tr(language, Text::ReasonNoPermission).to_owned(),
            };
            tr_with(language, Text::UpdateReplaceFailed, &[program, &why, page])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_disk_failure_shows_a_sentence_not_the_system_text() {
        let problem = Problem::Download {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0".to_owned(),
            error: DownloadError::Disk("Access is denied. (os error 5)".to_owned()),
        };
        let english = problem_line(Language::English, &problem, "x");
        assert!(!english.contains("os error"), "{english}");
        assert!(english.contains("it couldn't be saved"), "{english}");
        assert!(problem_line(Language::Spanish, &problem, "x").contains("no se ha podido guardar"));
    }

    #[test]
    fn a_download_that_died_says_so_not_that_the_disk_failed() {
        let problem = Problem::Download {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0".to_owned(),
            error: DownloadError::Interrupted,
        };
        let english = problem_line(Language::English, &problem, "x");
        assert!(english.contains("the download stopped unexpectedly"), "{english}");
        assert!(!english.contains("saved"), "{english}");
        let spanish = problem_line(Language::Spanish, &problem, "x");
        assert!(spanish.contains("la descarga se detuvo de forma inesperada"), "{spanish}");
    }

    #[test]
    fn a_failed_swap_shows_a_sentence_not_the_system_text() {
        let problem = Problem::Install {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0".to_owned(),
            error: InstallError::Replace("The process cannot access the file".to_owned()),
        };
        let english = problem_line(Language::English, &problem, "C:/app/claudemeter.exe");
        assert!(!english.contains("cannot access"), "{english}");
        assert!(english.contains("the old program couldn't be replaced"), "{english}");
        assert!(problem_line(Language::Spanish, &problem, "x").contains("no se ha podido sustituir"));
    }

    #[test]
    fn an_administrator_refusal_gives_its_translated_reason_not_the_detail() {
        let problem = Problem::Install {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0".to_owned(),
            error: InstallError::Administrator {
                reason: Some(HelperReason::Checksum),
                detail: "the copy didn't match (os error 5)".to_owned(),
            },
        };
        let english = problem_line(Language::English, &problem, "C:/app/claudemeter.exe");
        assert!(english.contains("the copy beside the program doesn't match the download"), "{english}");
        assert!(!english.contains("os error"), "{english}");
        assert!(problem_line(Language::Spanish, &problem, "x").contains("no coincide con la descarga"));
    }
}
