/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.122320
+ Revised: 	2026/12/10 09:39:36.182223
*/

use semver::Version;
use update::Target;

use super::*;
use crate::Stage;

#[test]
fn a_check_starts_when_idle() {
    assert!(may_start_check(CheckSlot::Free, Build::Release(Target::WindowsX86_64), &Phase::Idle));
}

#[test]
fn a_check_waits_for_a_download() {
    let phase = Phase::Downloading { version: Version::new(1, 2, 0), progress: None, stage: Stage::Fetching };
    assert!(!may_start_check(CheckSlot::Free, Build::Release(Target::WindowsX86_64), &phase));
}

#[test]
fn a_check_waits_for_an_installed_update_to_restart() {
    let phase = Phase::Installed { version: Version::new(1, 2, 0) };
    assert!(!may_start_check(CheckSlot::Free, Build::Release(Target::WindowsX86_64), &phase));
}

#[test]
fn a_second_check_waits_for_the_first() {
    assert!(!may_start_check(CheckSlot::Taken, Build::Release(Target::WindowsX86_64), &Phase::Idle));
}

#[test]
fn a_source_build_never_checks() {
    assert!(!may_start_check(CheckSlot::Free, Build::Source, &Phase::Idle));
}

#[test]
fn a_check_that_cannot_start_names_every_source() {
    let status = all_sources_failed(&ReleaseError::Crashed);
    let Status::Failed(reasons) = status else { panic!("not a failure") };
    let names: Vec<&str> = reasons.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["GitHub", "GitLab"]);
}
