/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.279300
+ Revised: 	2026/12/09 17:10:25.279300
*/

//! Asking every source at once and deciding what, if anything, to offer.

use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use semver::Version;

use crate::release::{Asset, Release, ReleaseError};
use crate::source::ReleaseSource;
use crate::target::{Build, Form, asset_name, checksum_name, signature_name};

/// A source that hasn't answered by then counts as failed (its own HTTP timeouts end it sooner).
pub const CHECK_DEADLINE: Duration = Duration::from_secs(90);

/// A release with this target's program, checksum and signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub release: Release,
    pub binary: Asset,
    pub checksum: Asset,
    pub signature: Asset,
}

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    SourceBuild,
    UpToDate,
    Available(Box<Offer>),
    /// Newer, but this target's program, `.b3` or `.minisig` is missing.
    NoBuild(Version),
    Skipped(Version),
    /// Every source failed: `(source, reason)` in source order.
    Failed(Vec<(String, ReleaseError)>),
}

/// Offered when newer and either a full release or the running one is a pre-release too.
pub fn is_offered(candidate: &Version, current: &Version) -> bool {
    candidate > current && (candidate.pre.is_empty() || !current.pre.is_empty())
}

/// Asks every source at the same time; a slow one costs only its own wait.
pub fn check(build: Build, current: &Version, skipped: Option<&Version>, sources: &[Arc<dyn ReleaseSource>]) -> Status {
    if build == Build::Source {
        return Status::SourceBuild;
    }
    let (sender, receiver) = mpsc::channel();
    for (index, source) in sources.iter().enumerate() {
        let (sender, source) = (sender.clone(), source.clone());
        let spawned = std::thread::Builder::new().name("claudemeter-update-source".to_owned()).spawn(move || {
            let _ = sender.send((index, source.latest()));
        });
        if let Err(error) = spawned {
            tracing::warn!(target: "claudemeter::update", %error, "could not start a source's thread");
        }
    }
    drop(sender);
    // A source whose thread panics never answers and keeps `Crashed`.
    let mut answers: Vec<Result<Release, ReleaseError>> = sources.iter().map(|_| Err(ReleaseError::Crashed)).collect();
    let deadline = Instant::now() + CHECK_DEADLINE;
    let mut pending = sources.len();
    while pending > 0 {
        let Some(left) = deadline.checked_duration_since(Instant::now()) else { break };
        match receiver.recv_timeout(left) {
            Ok((index, answer)) => {
                answers[index] = answer;
                pending -= 1;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                for answer in answers.iter_mut().filter(|answer| matches!(answer, Err(ReleaseError::Crashed))) {
                    *answer = Err(ReleaseError::Http(network::HttpError::Timeout));
                }
                break;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let named = sources.iter().map(|source| source.name().to_owned()).zip(answers).collect();
    decide(build, current, skipped, named)
}

/// The decision over the sources' answers, in source order.
pub fn decide(
    build: Build,
    current: &Version,
    skipped: Option<&Version>,
    answers: Vec<(String, Result<Release, ReleaseError>)>,
) -> Status {
    let Build::Release(target) = build else { return Status::SourceBuild };
    let mut newest: Option<Release> = None;
    let mut reasons = Vec::new();
    for (name, answer) in answers {
        match answer {
            // Strictly newer, so on a tie the earlier source's files stay.
            Ok(release) if newest.as_ref().is_none_or(|best| release.version > best.version) => newest = Some(release),
            Ok(_) => {}
            Err(error) => {
                tracing::debug!(target: "claudemeter::update", source = %name, %error, "a source failed");
                reasons.push((name, error));
            }
        }
    }
    let Some(release) = newest else { return Status::Failed(reasons) };
    if !is_offered(&release.version, current) {
        return Status::UpToDate;
    }
    if skipped.is_some_and(|skipped| release.version <= *skipped) {
        return Status::Skipped(release.version);
    }
    let name = asset_name(&release.version, target, Form::Portable);
    let found = |name: &str| release.asset(name).cloned();
    match (found(&name), found(&checksum_name(&name)), found(&signature_name(&name))) {
        (Some(binary), Some(checksum), Some(signature)) => {
            Status::Available(Box::new(Offer { release, binary, checksum, signature }))
        }
        _ => Status::NoBuild(release.version),
    }
}

#[cfg(test)]
mod tests;
