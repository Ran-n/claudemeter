/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.888665
+ Revised: 	2026/12/09 17:10:30.888665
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

use crate::UpdateServices;

/// Where an update stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Downloading {
        version: Version,
        progress: Option<Progress>,
    },
    /// Installed; it starts when the app closes.
    Installed {
        version: Version,
    },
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
}

/// How long quitting waits for a cancelled download to stop.
pub const QUIT_WAIT: Duration = Duration::from_secs(5);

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
    pub(crate) download_thread: Option<JoinHandle<()>>,
    pub(crate) timer: Option<Task<()>>,
    pub(crate) work: Option<Task<()>>,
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
            download_thread: None,
            timer: None,
            work: None,
            _subscriptions: vec![cx.observe(&session, |_, _, cx| cx.notify())],
        };
        updater.schedule(cx);
        updater
    }

    pub fn status(&self) -> Option<&Status> {
        self.status.as_ref()
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }

    pub fn is_checking(&self) -> bool {
        self.checking
    }

    pub fn is_source_build(&self) -> bool {
        self.services.build == update::Build::Source
    }

    pub fn build(&self) -> update::Build {
        self.services.build
    }

    pub fn current_version(&self) -> &Version {
        &self.services.current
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
        QuitPlan { download: self.download_thread.take(), relaunch }
    }
}

impl QuitPlan {
    /// Waits up to [`QUIT_WAIT`] for a cancelled download, so the app never exits mid-replace.
    pub fn wait_for_download(&mut self) {
        let Some(handle) = self.download.take() else { return };
        let deadline = std::time::Instant::now() + QUIT_WAIT;
        while !handle.is_finished() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        if !handle.is_finished() {
            tracing::warn!(target: "claudemeter::update", "the download didn't stop within 5 s of quitting");
        }
    }
}

pub(crate) fn now() -> i64 {
    chrono::Utc::now().timestamp()
}
