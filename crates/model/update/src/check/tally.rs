/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:58:00.215878
+ Revised: 	2026/12/10 08:01:58.602436
*/

//! The sources' answers folded into one picture: the newest installable offer, the newest offered version, and why each failed source failed.

use semver::Version;

use super::is_offered;
use crate::check::Offer;
use crate::release::{Release, ReleaseError};
use crate::target::{Form, Target, asset_name, checksum_name, signature_name};

/// The sources' answers folded together. Only offered releases count, and only those with this
/// target's files can be `complete`, so a newer release without files never hides an older one
/// that can be installed.
pub(super) struct Tally {
    /// At least one source answered (even with nothing new).
    pub(super) answered: bool,
    /// The newest offered release that has this target's three files.
    pub(super) complete: Option<Offer>,
    /// The newest offered version, whether or not it has files.
    pub(super) newest_offered: Option<Version>,
    pub(super) reasons: Vec<(String, ReleaseError)>,
    target: Target,
    current: Version,
}

impl Tally {
    pub(super) fn new(target: Target, current: &Version) -> Self {
        Self {
            answered: false,
            complete: None,
            newest_offered: None,
            reasons: Vec::new(),
            target,
            current: current.clone(),
        }
    }

    pub(super) fn add(&mut self, name: String, answer: Result<Release, ReleaseError>) {
        match answer {
            Ok(release) => {
                self.answered = true;
                self.add_release(release);
            }
            Err(error) => {
                tracing::debug!(target: "claudemeter::update", source = %name, %error, "a source failed");
                self.reasons.push((name, error));
            }
        }
    }

    fn add_release(&mut self, release: Release) {
        if !is_offered(&release.version, &self.current) {
            return;
        }
        if self.newest_offered.as_ref().is_none_or(|best| release.version > *best) {
            self.newest_offered = Some(release.version.clone());
        }
        // Strictly newer, so on a tie the earlier source's files stay.
        if let Some(offer) = offer_for(release, self.target)
            && self.complete.as_ref().is_none_or(|best| offer.release.version > best.release.version)
        {
            self.complete = Some(offer);
        }
    }
}

/// The release with this target's program, checksum and signature; `None` when any is missing.
fn offer_for(release: Release, target: Target) -> Option<Offer> {
    let name = asset_name(&release.version, target, Form::Portable);
    let found = |name: &str| release.asset(name).cloned();
    let (binary, checksum, signature) = (found(&name)?, found(&checksum_name(&name))?, found(&signature_name(&name))?);
    Some(Offer { release, binary, checksum, signature })
}
