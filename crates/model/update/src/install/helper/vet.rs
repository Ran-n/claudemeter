/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:06.552735
+ Revised: 	2026/12/10 13:48:33.998805
*/

//! Which files the administrator's copy will read: an ordinary file named with the download prefix,
//! not a link or reparse point, in a folder that isn't one either. These checks keep the helper
//! from being led elsewhere through a link; the signature and the hash are what make a file trusted.

use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};

use desktop::sibling;

use crate::install::DOWNLOAD_PREFIX;

/// The `.minisig` text is at most this long (a real one is about 350 bytes).
const SIGNATURE_LIMIT: u64 = 1024;
const SIGNATURE_SUFFIX: &str = ".minisig";
/// `FILE_ATTRIBUTE_REPARSE_POINT`: symbolic links, junctions and other reparse points.
#[cfg(windows)]
const REPARSE_POINT: u32 = 0x400;

fn refuse(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why)
}

/// The download, as its canonical path, when it is a plain file named as a download, directly in
/// the canonical update folder.
pub fn vet_download(download: &Path, folder: &Path) -> io::Result<PathBuf> {
    let named =
        download.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(DOWNLOAD_PREFIX));
    if !named {
        return Err(refuse("the download isn't named as an update download"));
    }
    vet_plain_file(download, folder)
}

/// The `.minisig` text beside the download, read after the same checks as the download.
pub fn read_signature(download: &Path, folder: &Path) -> io::Result<String> {
    let path = vet_plain_file(&sibling(download, SIGNATURE_SUFFIX), folder)?;
    if std::fs::metadata(&path)?.len() > SIGNATURE_LIMIT {
        return Err(refuse("the signature file is too large"));
    }
    std::fs::read_to_string(path)
}

/// Checks a path is an ordinary file whose canonical parent is the canonical folder.
fn vet_plain_file(path: &Path, folder: &Path) -> io::Result<PathBuf> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || is_reparse_point(&meta) || !meta.is_file() {
        return Err(refuse("a link, or something other than a file, can't be used"));
    }
    // The folder is checked as well: a junction there would move the file somewhere else.
    let folder_meta = std::fs::symlink_metadata(folder)?;
    if folder_meta.file_type().is_symlink() || is_reparse_point(&folder_meta) || !folder_meta.is_dir() {
        return Err(refuse("the update folder is a link, so it can't be used"));
    }
    let canonical = std::fs::canonicalize(path)?;
    let folder = std::fs::canonicalize(folder)?;
    if canonical.parent() != Some(folder.as_path()) {
        return Err(refuse("the file isn't directly inside the update folder"));
    }
    Ok(canonical)
}

#[cfg(windows)]
fn is_reparse_point(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_: &Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder_with(name: &str) -> (tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(name);
        std::fs::write(&path, b"x").unwrap();
        (folder, path)
    }

    #[test]
    fn a_download_directly_inside_the_folder_is_accepted() {
        let (folder, path) = folder_with("claudemeter-update-1");
        assert_eq!(vet_download(&path, folder.path()).unwrap(), std::fs::canonicalize(&path).unwrap());
    }

    #[test]
    fn a_file_outside_the_folder_is_refused() {
        let (_, outside) = folder_with("claudemeter-update-2");
        let folder = tempfile::tempdir().unwrap();
        assert!(vet_download(&outside, folder.path()).is_err());
    }

    #[test]
    fn a_file_in_a_subfolder_is_refused() {
        let (folder, _) = folder_with("claudemeter-update-3");
        std::fs::create_dir(folder.path().join("sub")).unwrap();
        let nested = folder.path().join("sub").join("claudemeter-update-4");
        std::fs::write(&nested, b"x").unwrap();
        assert!(vet_download(&nested, folder.path()).is_err());
    }

    #[test]
    fn a_wrong_prefix_is_refused() {
        let (folder, path) = folder_with("evil.exe");
        assert!(vet_download(&path, folder.path()).is_err());
    }

    #[test]
    fn a_folder_is_not_a_download() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("claudemeter-update-dir")).unwrap();
        let path = folder.path().join("claudemeter-update-dir");
        assert!(vet_download(&path, folder.path()).is_err());
    }

    #[test]
    fn the_signature_is_read_only_beside_a_vetted_download() {
        let (folder, path) = folder_with("claudemeter-update-5");
        std::fs::write(folder.path().join("claudemeter-update-5.minisig"), b"sig").unwrap();
        assert_eq!(read_signature(&path, folder.path()).unwrap(), "sig");
        std::fs::write(folder.path().join("claudemeter-update-5.minisig"), vec![b'a'; 2048]).unwrap();
        assert!(read_signature(&path, folder.path()).is_err(), "too large");
    }

    /// A linked folder is refused even though the file behind the link is a plain download. Only
    /// unix can make such a link without privileges, so the Windows reparse branch is not run here.
    #[cfg(unix)]
    #[test]
    fn a_download_reached_through_a_linked_folder_is_refused() {
        let real = tempfile::tempdir().unwrap();
        std::fs::write(real.path().join("claudemeter-update-7"), b"x").unwrap();
        let base = tempfile::tempdir().unwrap();
        let link = base.path().join("updates");
        std::os::unix::fs::symlink(real.path(), &link).unwrap();
        assert!(vet_download(&link.join("claudemeter-update-7"), &link).is_err());
    }

    /// The Windows form: a directory junction, which any user can make.
    #[cfg(windows)]
    #[test]
    fn a_download_reached_through_a_junction_is_refused() {
        let real = tempfile::tempdir().unwrap();
        std::fs::write(real.path().join("claudemeter-update-8"), b"x").unwrap();
        let base = tempfile::tempdir().unwrap();
        let link = base.path().join("updates");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(real.path())
            .output()
            .unwrap();
        assert!(made.status.success(), "the junction couldn't be made");
        assert!(vet_download(&link.join("claudemeter-update-8"), &link).is_err());
    }

    #[test]
    fn a_missing_signature_is_an_error() {
        let (folder, path) = folder_with("claudemeter-update-6");
        assert!(read_signature(&path, folder.path()).is_err());
    }
}
