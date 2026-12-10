/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:06.466993
+ Revised: 	2026/12/10 14:16:18.536316
*/

//! The administrator's note: one line in `<download>.reason`, written by the helper when it stops
//! with exit code 1 or 2, read and deleted by the app. The file sits in the user's folder, so the
//! app treats it as untrusted: it is size-capped, only its first line is used, and only a known
//! code is turned into a translated sentence. The detail is for the log.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;

use desktop::sibling;

/// The note's file name suffix, added to the download's name.
pub const NOTE_SUFFIX: &str = ".reason";
/// The most the app reads from a note; a longer file is cut off.
const NOTE_LIMIT: u64 = 512;

/// Why the helper stopped, as a stable code the app can translate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperReason {
    /// The signature isn't from a trusted release key, or isn't readable.
    Unsigned,
    /// The signed statement names another file, another version, or isn't a statement.
    WrongStatement,
    /// The version isn't newer than this copy's.
    NotNewer,
    /// The copy beside the program doesn't match the signed download.
    Checksum,
    /// The swap into the program's place failed.
    ReplaceFailed,
    /// The program was replaced, but the all-users record wasn't brought to the new version.
    Record,
}

impl HelperReason {
    pub fn code(self) -> &'static str {
        match self {
            HelperReason::Unsigned => "unsigned",
            HelperReason::WrongStatement => "wrong-statement",
            HelperReason::NotNewer => "not-newer",
            HelperReason::Checksum => "checksum",
            HelperReason::ReplaceFailed => "replace-failed",
            HelperReason::Record => "record",
        }
    }

    pub fn from_code(code: &str) -> Option<HelperReason> {
        [
            HelperReason::Unsigned,
            HelperReason::WrongStatement,
            HelperReason::NotNewer,
            HelperReason::Checksum,
            HelperReason::ReplaceFailed,
            HelperReason::Record,
        ]
        .into_iter()
        .find(|reason| reason.code() == code)
    }
}

/// What the note says: a known reason when the code is one, and the English detail for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub reason: Option<HelperReason>,
    pub detail: String,
}

/// Writes the note beside the download, into a file created fresh: whatever stood at its name (a
/// note left by an interrupted run, or a link) is removed first, never written through.
pub fn write_note(download: &Path, reason: HelperReason, detail: &str) -> std::io::Result<()> {
    let path = sibling(download, NOTE_SUFFIX);
    // A note left by an interrupted run is taken away first; the new one is still created fresh,
    // never written through whatever stands at that name.
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let mut file = OpenOptions::new().write(true).create_new(true).open(&path)?;
    // One line: control characters in the detail become spaces; the separator is written by us.
    let detail: String = detail.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    writeln!(file, "{}\t{detail}", reason.code())
}

/// Reads the note beside the download and deletes it. `None` when there is no note or it can't
/// be read (the failure is the caller's to log, so it is not hidden: see `install::elevation`).
pub fn take_note(download: &Path) -> std::io::Result<Option<Note>> {
    let path = sibling(download, NOTE_SUFFIX);
    let mut text = String::new();
    match std::fs::File::open(&path) {
        Ok(file) => file.take(NOTE_LIMIT).read_to_string(&mut text).map(drop)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    std::fs::remove_file(&path)?;
    Ok(parse_note(&text))
}

/// Reads the first line: `code<TAB>detail`. Unknown codes keep the detail and have no reason.
pub fn parse_note(text: &str) -> Option<Note> {
    let line = text.lines().next()?.trim();
    if line.is_empty() {
        return None;
    }
    let (code, detail) = line.split_once('\t').unwrap_or((line, ""));
    Some(Note { reason: HelperReason::from_code(code), detail: detail.to_owned() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for reason in [
            HelperReason::Unsigned,
            HelperReason::WrongStatement,
            HelperReason::NotNewer,
            HelperReason::Checksum,
            HelperReason::ReplaceFailed,
            HelperReason::Record,
        ] {
            assert_eq!(HelperReason::from_code(reason.code()), Some(reason));
        }
        assert_eq!(HelperReason::from_code("bogus"), None);
    }

    #[test]
    fn an_unknown_code_keeps_its_detail_for_the_log() {
        let note = parse_note("bogus\tsomething odd\r\nsecond line").unwrap();
        assert_eq!(note, Note { reason: None, detail: "something odd".to_owned() });
        assert_eq!(parse_note("   \n"), None);
    }

    #[test]
    fn a_note_is_written_and_taken_once() {
        let folder = tempfile::tempdir().unwrap();
        let download = folder.path().join("claudemeter-update-x");
        std::fs::write(&download, b"x").unwrap();
        // A note an interrupted run left behind is replaced, not a reason for the new one to fail.
        write_note(&download, HelperReason::Record, "left from before").unwrap();
        write_note(&download, HelperReason::Checksum, "the copy\tdidn't\nmatch").unwrap();
        let note = take_note(&download).unwrap().unwrap();
        assert_eq!(note.reason, Some(HelperReason::Checksum));
        assert_eq!(note.detail, "the copy didn't match");
        assert!(!sibling(&download, NOTE_SUFFIX).exists());
        assert_eq!(take_note(&download).unwrap(), None);
    }

    #[test]
    fn a_file_planted_at_the_note_name_is_never_written_through() {
        let folder = tempfile::tempdir().unwrap();
        let download = folder.path().join("claudemeter-update-x");
        let outside = folder.path().join("elsewhere.txt");
        std::fs::write(&outside, b"keep").unwrap();
        std::fs::hard_link(&outside, sibling(&download, NOTE_SUFFIX)).unwrap();
        write_note(&download, HelperReason::Checksum, "detail").unwrap();
        assert_eq!(std::fs::read(&outside).unwrap(), b"keep");
    }
}
