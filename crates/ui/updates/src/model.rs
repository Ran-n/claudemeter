/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.888665
+ Revised: 	2026/12/10 10:53:34.084471
*/

//! The updater's state in the window: the last status, the download, and what the banner shows.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use gpui_kit::{Context, Entity, Subscription, Task};
use semver::Version;
use session::Session;
use update::{DownloadError, InstallError, Progress, ReleaseError, Status};

use crate::{UpdateServices, newer};

/// Where an update stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Downloading {
        version: Version,
        progress: Option<Progress>,
        stage: Stage,
    },
    /// Installed; it starts when the app closes.
    Installed {
        version: Version,
    },
}

/// Inside a download: fetching and checking the bytes (Cancel works), or the install step, which
/// has begun: the program is being replaced, and Cancel no longer applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Fetching,
    Installing,
}

/// A failure to show in the banner until dismissed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Only after **Check now**; automatic checks only update the Settings line.
    CheckFailed(Vec<(String, ReleaseError)>),
    Download {
        version: Version,
        page: String,
        error: DownloadError,
    },
    Install {
        version: Version,
        page: String,
        error: InstallError,
    },
}

/// What the app must do on its way out.
pub struct QuitPlan {
    /// A download still running; the app waits for it (it was told to stop).
    pub download: Option<JoinHandle<()>>,
    /// The installed program to start once everything is closed.
    pub relaunch: Option<std::path::PathBuf>,
    /// How long to wait for the download thread: longer once it is installing, which can't stop.
    pub wait: Duration,
    /// The program to start if the install under way finishes during the wait.
    pub relaunch_if_installed: Option<(Arc<AtomicBool>, std::path::PathBuf)>,
}

/// How long quitting waits for a cancelled download to stop.
pub const QUIT_WAIT: Duration = Duration::from_secs(5);
/// How long quitting waits for an install under way. A direct swap is a copy and two renames, done
/// in well under this; an elevated install is the helper's, which finishes by itself if we go.
pub const INSTALL_QUIT_WAIT: Duration = Duration::from_secs(60);

/// The updater's entity in the window: keeps the last status, the running download and the
/// timers, and tells the banner and Settings what to show.
pub struct Updater {
    pub(crate) services: UpdateServices,
    pub(crate) session: Entity<Session>,
    pub(crate) status: Option<Status>,
    pub(crate) checking: bool,
    pub(crate) phase: Phase,
    pub(crate) problem: Option<Problem>,
    /// The offer hidden with ×, until the next start or another version.
    pub(crate) dismissed: Option<Version>,
    /// Seconds since the epoch of a failed check after the last success.
    pub(crate) failed_at: Option<i64>,
    /// No automatic check before this (start-up plus a minute).
    pub(crate) earliest: i64,
    /// Bumped whenever the schedule changes, so stale timers do nothing.
    pub(crate) generation: u64,
    pub(crate) cancel: Arc<AtomicBool>,
    /// Raised by the download thread once the new program is in place, read at quit: an install
    /// that finishes while quitting waits for it still restarts into the new version.
    pub(crate) installed: Arc<AtomicBool>,
    pub(crate) download_thread: Option<JoinHandle<()>>,
    pub(crate) timer: Option<Task<()>>,
    /// The check's forwarding task; its own slot, so a download never orphans it (or the reverse).
    pub(crate) check_work: Option<Task<()>>,
    /// The download's forwarding task.
    pub(crate) work: Option<Task<()>>,
    /// Polls for newer data; kept so it runs as long as the updater.
    pub(crate) newer_watch: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Updater {
    pub fn new(services: UpdateServices, session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let earliest = now().saturating_add(update::FIRST_CHECK_DELAY.as_secs() as i64);
        let status = (services.build == update::Build::Source).then_some(Status::SourceBuild);
        let mut updater = Self {
            services,
            session: session.clone(),
            status,
            checking: false,
            phase: Phase::Idle,
            problem: None,
            dismissed: None,
            failed_at: None,
            earliest,
            generation: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            installed: Arc::new(AtomicBool::new(false)),
            download_thread: None,
            timer: None,
            check_work: None,
            work: None,
            newer_watch: None,
            _subscriptions: vec![cx.observe(&session, |_, _, cx| cx.notify())],
        };
        updater.schedule(cx);
        updater.newer_watch = Some(newer::watch(cx));
        updater
    }

    /// The result of the last check that finished, or `None` before any.
    pub fn status(&self) -> Option<&Status> {
        self.status.as_ref()
    }

    /// Where the update stands: idle, downloading, or installed and waiting for the restart.
    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    /// The failure the banner shows until dismissed, if any.
    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }

    /// Whether a check of the sources is under way right now.
    pub fn is_checking(&self) -> bool {
        self.checking
    }

    /// A copy built from source has no release to compare with, so it never checks or installs.
    pub fn is_source_build(&self) -> bool {
        self.services.build == update::Build::Source
    }

    /// How this copy was built: a release for a target, or from source.
    pub fn build(&self) -> update::Build {
        self.services.build
    }

    pub(crate) fn is_dismissed(&self, version: &Version) -> bool {
        self.dismissed.as_ref() == Some(version)
    }

    pub fn dismiss_offer(&mut self, version: Version, cx: &mut Context<Self>) {
        self.dismissed = Some(version);
        cx.notify();
    }

    pub fn dismiss_problem(&mut self, cx: &mut Context<Self>) {
        self.problem = None;
        cx.notify();
    }

    /// Called once on quit: stops a download and says what to wait for and what to start.
    pub fn prepare_quit(&mut self) -> QuitPlan {
        self.cancel.store(true, Ordering::SeqCst);
        self.generation += 1;
        let relaunch = matches!(self.phase, Phase::Installed { .. }).then(|| self.services.program.clone());
        // Any download, not only one the UI already knows is installing: the thread may have begun
        // the install a moment before its "installing" event reached the UI.
        let relaunch_if_installed = matches!(self.phase, Phase::Downloading { .. })
            .then(|| (self.installed.clone(), self.services.program.clone()));
        QuitPlan {
            download: self.download_thread.take(),
            relaunch,
            wait: quit_wait(&self.phase),
            relaunch_if_installed,
        }
    }
}

impl QuitPlan {
    /// Waits for the download thread: up to [`QUIT_WAIT`] for a cancelled download, and up to
    /// [`INSTALL_QUIT_WAIT`] for an install, so the app doesn't exit halfway through replacing itself.
    pub fn wait_for_download(&mut self) {
        let Some(handle) = self.download.take() else { return };
        let deadline = std::time::Instant::now() + self.wait;
        while !handle.is_finished() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        if !handle.is_finished() {
            tracing::warn!(target: "claudemeter::update", "the download didn't stop within {} s of quitting", self.wait.as_secs());
        }
        if let Some((installed, program)) = self.relaunch_if_installed.take()
            && installed.load(Ordering::SeqCst)
        {
            tracing::info!(target: "claudemeter::update", "the update finished installing while quitting; restarting into it");
            self.relaunch = Some(program);
        }
    }
}

/// How long quitting waits for the download thread in `phase`.
fn quit_wait(phase: &Phase) -> Duration {
    match phase {
        Phase::Downloading { stage: Stage::Installing, .. } => INSTALL_QUIT_WAIT,
        _ => QUIT_WAIT,
    }
}

pub(crate) fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn downloading(stage: Stage) -> Phase {
        Phase::Downloading { version: semver::Version::new(9, 0, 0), progress: None, stage }
    }

    /// A quit plan whose install flag is `flag`, with a thread that has already ended.
    fn plan_for(flag: Arc<AtomicBool>) -> QuitPlan {
        let thread = std::thread::spawn(|| {});
        QuitPlan {
            download: Some(thread),
            relaunch: None,
            wait: QUIT_WAIT,
            relaunch_if_installed: Some((flag, std::path::PathBuf::from("claudemeter.exe"))),
        }
    }

    #[test]
    fn an_install_that_finishes_while_quitting_still_restarts() {
        let mut plan = plan_for(Arc::new(AtomicBool::new(true)));
        plan.wait_for_download();
        assert_eq!(plan.relaunch, Some(std::path::PathBuf::from("claudemeter.exe")));
        let mut unfinished = plan_for(Arc::new(AtomicBool::new(false)));
        unfinished.wait_for_download();
        assert_eq!(unfinished.relaunch, None);
    }

    #[test]
    fn quitting_waits_longer_for_an_install_than_for_a_download() {
        assert_eq!(quit_wait(&downloading(Stage::Installing)), INSTALL_QUIT_WAIT);
        assert_eq!(quit_wait(&downloading(Stage::Fetching)), QUIT_WAIT);
        assert_eq!(quit_wait(&Phase::Idle), QUIT_WAIT);
    }
}
