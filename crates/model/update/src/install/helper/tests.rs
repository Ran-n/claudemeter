/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.899773
+ Revised: 	2026/12/10 08:19:51.899773
*/

use std::cell::RefCell;

use desktop::StdOps;

use super::*;
use crate::signature::hashes::digest;

/// An all-users record in memory: where it says the program is, and its version.
struct Fake {
    folder: Option<PathBuf>,
    version: RefCell<Option<String>>,
    refuse_write: bool,
    writes: RefCell<usize>,
}

impl Fake {
    fn absent() -> Self {
        Self { folder: None, version: RefCell::new(None), refuse_write: false, writes: RefCell::new(0) }
    }

    fn installed(folder: &Path, version: &str) -> Self {
        Self { folder: Some(folder.to_path_buf()), version: RefCell::new(Some(version.to_owned())), ..Self::absent() }
    }
}

impl InstallRecord for Fake {
    fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
        Ok(self.folder.clone())
    }

    fn version(&self) -> Result<Option<String>, String> {
        Ok(self.version.borrow().clone())
    }

    fn write(&self, values: &crate::RecordValues) -> Result<(), String> {
        if self.refuse_write {
            return Err("access is denied".to_owned());
        }
        *self.version.borrow_mut() = Some(values.display_version.clone());
        *self.writes.borrow_mut() += 1;
        Ok(())
    }
}

fn never_asked(_: &Path) -> Result<Version, String> {
    Err("the version must not be read here".to_owned())
}

fn version_020(_: &Path) -> Result<Version, String> {
    Ok(Version::new(0, 2, 0))
}

/// A folder with the old program, and a download holding `download_bytes`.
struct Scene {
    folder: tempfile::TempDir,
    program: PathBuf,
    download: PathBuf,
}

fn scene(download_bytes: &[u8]) -> Scene {
    let folder = tempfile::tempdir().unwrap();
    let program = folder.path().join("claudemeter.exe");
    let download = folder.path().join("download");
    std::fs::write(&program, b"old version").unwrap();
    std::fs::write(&download, download_bytes).unwrap();
    Scene { folder, program, download }
}

fn job(scene: &Scene, verified: &[u8]) -> ReplaceJob {
    ReplaceJob {
        program: scene.program.clone(),
        download: scene.download.clone(),
        blake3: digest(verified).blake3_hex(),
    }
}

fn run(
    scene: &Scene,
    verified: &[u8],
    record: &Fake,
    version_of: &dyn Fn(&Path) -> Result<Version, String>,
) -> HelperExit {
    let ports = HelperPorts { ops: &StdOps, record, version_of };
    run_helper(&job(scene, verified), &ports)
}

#[test]
fn a_verified_download_replaces_the_program_and_keeps_the_old_one_aside() {
    let scene = scene(b"new version");
    let outcome = run(&scene, b"new version", &Fake::absent(), &never_asked);
    assert_eq!(outcome, HelperExit::Done);
    assert_eq!(std::fs::read(&scene.program).unwrap(), b"new version");
    assert_eq!(std::fs::read(scene.folder.path().join("claudemeter.exe.old")).unwrap(), b"old version");
    assert!(!scene.folder.path().join("claudemeter.exe.new").exists());
}

#[test]
fn a_changed_download_is_refused_and_nothing_is_replaced() {
    let scene = scene(b"tampered bytes");
    let outcome = run(&scene, b"new version", &Fake::absent(), &never_asked);
    assert_eq!(outcome, HelperExit::Failed);
    assert_eq!(std::fs::read(&scene.program).unwrap(), b"old version");
    assert!(!scene.folder.path().join("claudemeter.exe.new").exists());
    assert!(!scene.folder.path().join("claudemeter.exe.old").exists());
}

#[test]
fn a_missing_download_fails_without_touching_the_program() {
    let scene = scene(b"new version");
    std::fs::remove_file(&scene.download).unwrap();
    assert_eq!(run(&scene, b"new version", &Fake::absent(), &never_asked), HelperExit::Failed);
    assert_eq!(std::fs::read(&scene.program).unwrap(), b"old version");
}

#[test]
fn an_all_users_record_for_this_folder_is_brought_to_the_new_version() {
    let scene = scene(b"new version");
    let record = Fake::installed(scene.folder.path(), "0.1.0");
    assert_eq!(run(&scene, b"new version", &record, &version_020), HelperExit::Done);
    assert_eq!(record.version.borrow().as_deref(), Some("0.2.0"));
    assert_eq!(*record.writes.borrow(), 1);
}

#[test]
fn a_record_that_is_already_right_is_left_alone() {
    let scene = scene(b"new version");
    let record = Fake::installed(scene.folder.path(), "0.2.0");
    assert_eq!(run(&scene, b"new version", &record, &version_020), HelperExit::Done);
    assert_eq!(*record.writes.borrow(), 0);
}

#[test]
fn a_record_that_cannot_be_written_still_leaves_the_program_swapped() {
    let scene = scene(b"new version");
    let record = Fake { refuse_write: true, ..Fake::installed(scene.folder.path(), "0.1.0") };
    assert_eq!(run(&scene, b"new version", &record, &version_020), HelperExit::Swapped);
    assert_eq!(std::fs::read(&scene.program).unwrap(), b"new version");
}

#[test]
fn a_new_program_whose_version_cannot_be_read_is_swapped_not_failed() {
    let scene = scene(b"new version");
    let record = Fake::installed(scene.folder.path(), "0.1.0");
    let unreadable = |_: &Path| Err("no version line".to_owned());
    assert_eq!(run(&scene, b"new version", &record, &unreadable), HelperExit::Swapped);
}

#[test]
fn a_portable_copy_elsewhere_never_reads_the_version_or_the_record() {
    let scene = scene(b"new version");
    let elsewhere = Fake::installed(Path::new(r"D:\tools"), "0.1.0");
    assert_eq!(run(&scene, b"new version", &elsewhere, &never_asked), HelperExit::Done);
    assert_eq!(*elsewhere.writes.borrow(), 0);
}

#[test]
fn the_exit_codes_are_zero_one_and_two() {
    assert_eq!(HelperExit::Done.code(), 0);
    assert_eq!(HelperExit::Failed.code(), 1);
    assert_eq!(HelperExit::Swapped.code(), 2);
}

#[test]
fn the_version_comes_from_the_version_line() {
    assert_eq!(parse_version_line("claudemeter 0.2.0\r\n"), Some(Version::new(0, 2, 0)));
    assert_eq!(parse_version_line("claudemeter 1.10.3"), Some(Version::new(1, 10, 3)));
    assert_eq!(parse_version_line("claudemeter 0.2"), None);
    assert_eq!(parse_version_line("something else 1.0.0"), None);
    assert_eq!(parse_version_line(""), None);
}
