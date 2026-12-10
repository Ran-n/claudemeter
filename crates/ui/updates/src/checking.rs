/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.745534
+ Revised: 	2026/12/10 14:32:47.588018
*/

//! The schedule and the check itself.

use std::time::Duration;

use gpui_kit::Context;
use semver::Version;
use update::{Build, ReleaseError, Status, check, forge_sources, next_check_at};

use crate::model::now;
use crate::{Phase, Problem, Purpose, Updater, worker};

const LOG: &str = "claudemeter::update";

/// The status when no source could be asked: every source is named with the same reason.
fn all_sources_failed(reason: &ReleaseError) -> Status {
    Status::Failed(["GitHub", "GitLab"].map(|name| (name.to_owned(), reason.clone())).to_vec())
}

/// A check starts only when none is running and the phase is idle: a download owns the updater's
/// work until it ends, and a check started then would be refused by the user's own button anyway.
pub(crate) fn may_start_check(slot: CheckSlot, build: Build, phase: &Phase) -> bool {
    slot == CheckSlot::Free && build != Build::Source && *phase == Phase::Idle
}

/// Whether a check is already running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckSlot {
    Free,
    Taken,
}

/// Who asked for a check: only a check the user asked for shows its failure in the banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckOrigin {
    User,
    Timer,
    /// Newer data was met: checks at once, ignoring the skipped and the hidden version.
    NewerData,
}

/// The "Check for updates automatically" switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoCheck {
    On,
    Off,
}

impl Updater {
    /// The automatic check, unless the schedule changed since its timer was armed.
    fn check_if_current(&mut self, generation: u64, cx: &mut Context<Self>) {
        if self.generation == generation {
            self.check_now(CheckOrigin::Timer, cx);
        }
    }

    /// Arms the next automatic check; any earlier timer stops counting.
    pub(crate) fn schedule(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        let preferences = self.session.read(cx).settings().updates.clone();
        if !self.services.automatic_checks || !preferences.check_automatically || self.is_source_build() {
            self.timer = None;
            return;
        }
        let at = next_check_at(preferences.last_check, self.failed_at, now(), self.earliest);
        let wait = Duration::from_secs(u64::try_from(at - now()).unwrap_or(0));
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            if this.update(cx, |updater, cx| updater.check_if_current(generation, cx)).is_err() {
                tracing::debug!(target: LOG, "window closed before the check was due");
            }
        }));
    }

    pub fn set_check_automatically(&mut self, choice: AutoCheck, cx: &mut Context<Self>) {
        let on = choice == AutoCheck::On;
        self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.check_automatically = on, cx));
        self.schedule(cx);
    }

    /// Asks every source on the updater's own thread. Refused while a check or a download is
    /// under way, so the one a user sees is never replaced.
    pub fn check_now(&mut self, origin: CheckOrigin, cx: &mut Context<Self>) {
        let slot = if self.checking { CheckSlot::Taken } else { CheckSlot::Free };
        if !may_start_check(slot, self.services.build, &self.phase) {
            return;
        }
        // Newer data ignores a skipped version, and un-hides a dismissed offer, so it is shown.
        let skipped = match origin {
            CheckOrigin::NewerData => None,
            _ => self.session.read(cx).settings().updates.skipped().and_then(|text| Version::parse(text).ok()),
        };
        if origin == CheckOrigin::NewerData {
            self.dismissed = None;
        }
        let http = match (self.services.http_for)(Purpose::Check) {
            Ok(http) => http,
            Err(error) => return self.finish_check(all_sources_failed(&ReleaseError::Http(error)), origin, cx),
        };
        let sources = forge_sources(http, &self.services.sources);
        let (build, current) = (self.services.build, self.services.current.clone());
        let spawned = worker::spawn("claudemeter-update", move |sender| {
            worker::tell(&sender, check(build, &current, skipped.as_ref(), &sources));
        });
        let receiver = match spawned {
            Ok((_, receiver)) => receiver,
            Err(error) => {
                tracing::error!(target: LOG, %error, "could not start the check");
                return self.finish_check(all_sources_failed(&ReleaseError::Crashed), origin, cx);
            }
        };
        self.checking = true;
        cx.notify();
        // A check still running at quit is abandoned with the window: it only reads.
        self.check_work = Some(cx.spawn(async move |this, cx| {
            let status = worker::next_batch(&receiver, cx).await.and_then(|mut batch| batch.pop());
            let status = status.unwrap_or_else(|| all_sources_failed(&ReleaseError::Crashed));
            let applied = this.update(cx, |updater, cx| updater.finish_check(status, origin, cx));
            if applied.is_err() {
                tracing::debug!(target: LOG, "window closed before the check finished");
            }
        }));
    }

    fn finish_check(&mut self, status: Status, origin: CheckOrigin, cx: &mut Context<Self>) {
        self.checking = false;
        match status {
            Status::Failed(reasons) => {
                tracing::warn!(target: LOG, ?reasons, "update check failed");
                self.failed_at = Some(now());
                if origin == CheckOrigin::User {
                    self.problem = Some(Problem::CheckFailed(reasons.clone()));
                }
                // A failed check never removes an offer already known.
                if !matches!(self.status, Some(Status::Available(_) | Status::Skipped(_) | Status::NoBuild(_))) {
                    self.status = Some(Status::Failed(reasons));
                }
            }
            status => {
                tracing::info!(target: LOG, ?status, "update check finished");
                self.failed_at = None;
                if matches!(self.problem, Some(Problem::CheckFailed(_))) {
                    self.problem = None;
                }
                self.status = Some(status);
                let at = now();
                self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.last_check = Some(at), cx));
            }
        }
        self.schedule(cx);
        cx.notify();
    }

    /// Quiet about this version (and older ones) until a newer one comes out.
    pub fn skip(&mut self, version: Version, cx: &mut Context<Self>) {
        let text = version.to_string();
        self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.skipped_version = Some(text), cx));
        if matches!(&self.status, Some(Status::Available(offer)) if offer.release.version == version) {
            self.status = Some(Status::Skipped(version));
        }
        cx.notify();
    }

    /// Offers the skipped version again and checks at once.
    pub fn stop_skipping(&mut self, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.skipped_version = None, cx));
        self.check_now(CheckOrigin::User, cx);
    }
}

#[cfg(test)]
mod tests;
