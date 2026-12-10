/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.136684
+ Revised: 	2026/12/10 11:29:37.991573
*/

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// A source with a canned answer that counts how often it was asked.
struct Fake {
    name: &'static str,
    answer: Result<Release, ReleaseError>,
    asked: AtomicUsize,
    panics: bool,
}

impl Fake {
    fn new(name: &'static str, answer: Result<Release, ReleaseError>) -> Arc<Fake> {
        Arc::new(Fake { name, answer, asked: AtomicUsize::new(0), panics: false })
    }
}

impl ReleaseSource for Fake {
    fn name(&self) -> &str {
        self.name
    }
    fn latest(&self) -> Result<Release, ReleaseError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        assert!(!self.panics, "a crash in the source");
        self.answer.clone()
    }
}

#[test]
fn a_source_build_asks_nobody() {
    let fake = Fake::new("GitHub", Ok(release("9.0.0", "gh", &[])));
    let sources: Vec<Arc<dyn ReleaseSource>> = vec![fake.clone()];
    assert_eq!(check(Build::Source, &version("1.0.0"), None, &sources), Status::SourceBuild);
    assert_eq!(fake.asked.load(Ordering::SeqCst), 0);
}

#[test]
fn both_sources_are_asked() {
    let (github, gitlab) =
        (Fake::new("GitHub", Ok(release("1.1.0", "gh", &[]))), Fake::new("GitLab", Ok(release("1.2.0", "gl", &[]))));
    let sources: Vec<Arc<dyn ReleaseSource>> = vec![github.clone(), gitlab.clone()];
    let Status::Available(offer) = check(Build::Release(TARGET), &version("1.0.0"), None, &sources) else { panic!() };
    assert_eq!(offer.release.version, version("1.2.0"));
    assert_eq!((github.asked.load(Ordering::SeqCst), gitlab.asked.load(Ordering::SeqCst)), (1, 1));
}

#[test]
fn a_crashing_source_is_ignored() {
    let crashing = Arc::new(Fake {
        name: "GitHub",
        answer: Err(ReleaseError::Unparsable),
        asked: AtomicUsize::new(0),
        panics: true,
    });
    let sources: Vec<Arc<dyn ReleaseSource>> = vec![crashing, Fake::new("GitLab", Ok(release("1.1.0", "gl", &[])))];
    assert!(matches!(check(Build::Release(TARGET), &version("1.0.0"), None, &sources), Status::Available(_)));
    let only_crash: Vec<Arc<dyn ReleaseSource>> = vec![Arc::new(Fake {
        name: "GitHub",
        answer: Err(ReleaseError::Unparsable),
        asked: AtomicUsize::new(0),
        panics: true,
    })];
    assert_eq!(
        check(Build::Release(TARGET), &version("1.0.0"), None, &only_crash),
        Status::Failed(vec![("GitHub".to_owned(), ReleaseError::Crashed)])
    );
}

/// A source that stays silent longer than the test's deadline.
struct Silent;

impl ReleaseSource for Silent {
    fn name(&self) -> &str {
        "GitLab"
    }
    fn latest(&self) -> Result<Release, ReleaseError> {
        std::thread::sleep(std::time::Duration::from_secs(3));
        Err(ReleaseError::Unparsable)
    }
}

#[test]
fn a_panicked_source_is_crashed_and_a_silent_one_timed_out() {
    let panicking = Arc::new(Fake {
        name: "GitHub",
        answer: Err(ReleaseError::Unparsable),
        asked: AtomicUsize::new(0),
        panics: true,
    });
    let sources: Vec<Arc<dyn ReleaseSource>> = vec![panicking, Arc::new(Silent)];
    // Long enough for a caught panic to report even on a busy machine; the silent one still times out.
    let answers = gather(&sources, std::time::Duration::from_secs(2));
    assert_eq!(answers, vec![Err(ReleaseError::Crashed), Err(ReleaseError::Http(network::HttpError::Timeout))]);
}
