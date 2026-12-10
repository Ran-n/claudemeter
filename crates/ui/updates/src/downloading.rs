/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.796531
+ Revised: 	2026/12/10 08:01:57.569177
*/

//! "Update and restart": the verified download and the swap on their own thread, then the restart.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use gpui_kit::{AsyncApp, Context, WeakEntity};
use update::{DownloadError, DownloadJob, InstallError, Limits, Offer, Progress, Status, Watch, download, install};

use crate::{Phase, Problem, Purpose, Updater, worker};

const LOG: &str = "claudemeter::update";

/// What the download thread reports.
enum Event {
    Progress(Progress),
    Done(Result<(), Failure>),
}

enum Failure {
    Download(DownloadError),
    Install(InstallError),
}

impl Updater {
    pub fn update_and_restart(&mut self, cx: &mut Context<Self>) {
        let Some(Status::Available(offer)) = self.status.clone() else { return };
        if self.phase != Phase::Idle {
            return;
        }
        let http = match (self.services.http_for)(Purpose::Download) {
            Ok(http) => http,
            Err(error) => return self.fail(&offer, Failure::Download(DownloadError::Http(error)), cx),
        };
        // Each download gets a fresh cancel flag.
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = cancel.clone();
        let services = self.services.clone();
        let job = (*offer).clone();
        let spawned = worker::spawn("claudemeter-update-download", move |sender| {
            let report = sender.clone();
            let mut progress = move |step| drop(report.send(Event::Progress(step)));
            let keys = services.keys.clone();
            let folder = services.download_folder.clone();
            let job = DownloadJob { http: &*http, offer: &job, keys: &keys, folder: &folder };
            let result = download(job, Watch { limits: Limits::default(), cancel: &cancel }, &mut progress)
                .map_err(Failure::Download)
                .and_then(|file| install(file, &*services.replacer, &cancel).map_err(Failure::Install));
            let _ = sender.send(Event::Done(result));
        });
        let (handle, receiver) = match spawned {
            Ok(started) => started,
            Err(error) => return self.fail(&offer, Failure::Download(DownloadError::Disk(error.to_string())), cx),
        };
        self.download_thread = Some(handle);
        self.follow_download(offer, receiver, cx);
    }

    /// Shows the download and hands each event from its thread to [`Updater::on_event`].
    fn follow_download(&mut self, offer: Box<Offer>, receiver: mpsc::Receiver<Event>, cx: &mut Context<Self>) {
        self.problem = None;
        self.phase = Phase::Downloading { version: offer.release.version.clone(), progress: None };
        cx.notify();
        self.work = Some(cx.spawn(async move |this, cx| forward_events(this, offer, receiver, cx).await));
    }

    fn on_events(&mut self, offer: &Offer, batch: Vec<Event>, cx: &mut Context<Self>) {
        batch.into_iter().for_each(|event| self.on_event(offer, event, cx));
    }

    fn on_event(&mut self, offer: &Offer, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Progress(step) => {
                if let Phase::Downloading { progress, .. } = &mut self.phase {
                    *progress = Some(step);
                }
            }
            Event::Done(Ok(())) => {
                self.download_thread = None;
                self.phase = Phase::Installed { version: offer.release.version.clone() };
                self.restart_now(cx);
            }
            Event::Done(Err(failure)) => {
                self.download_thread = None;
                self.phase = Phase::Idle;
                self.fail(offer, failure, cx);
            }
        }
        cx.notify();
    }

    fn fail(&mut self, offer: &Offer, failure: Failure, cx: &mut Context<Self>) {
        let (version, page) = (offer.release.version.clone(), offer.release.page.clone());
        // The banner shows a translated sentence; the raw system text goes to the log only.
        match &failure {
            Failure::Download(error) => tracing::warn!(target: LOG, %error, "download failed"),
            Failure::Install(error) => tracing::warn!(target: LOG, %error, "install failed"),
        }
        self.problem = match failure {
            Failure::Download(DownloadError::Cancelled) | Failure::Install(InstallError::Cancelled) => None,
            Failure::Download(error) => Some(Problem::Download { version, page, error }),
            Failure::Install(error) => Some(Problem::Install { version, page, error }),
        };
        cx.notify();
    }

    /// Stops the download; its thread deletes the file. The automatic check that came due during
    /// the download is armed again, so it runs now that the phase is idle.
    pub fn cancel_download(&mut self, cx: &mut Context<Self>) {
        self.cancel.store(true, Ordering::SeqCst);
        if matches!(self.phase, Phase::Downloading { .. }) {
            self.phase = Phase::Idle;
            self.schedule(cx);
        }
        cx.notify();
    }

    /// Closes the way every quit does; the quit handler starts the installed program.
    pub fn restart_now(&mut self, cx: &mut Context<Self>) {
        if matches!(self.phase, Phase::Installed { .. }) {
            tracing::info!(target: LOG, "restarting into the update");
            cx.quit();
        }
    }
}

/// Hands the download thread's events to the updater until the thread ends or the window goes.
async fn forward_events(
    updater: WeakEntity<Updater>,
    offer: Box<Offer>,
    receiver: mpsc::Receiver<Event>,
    cx: &mut AsyncApp,
) {
    while let Some(batch) = worker::next_batch(&receiver, cx).await {
        if updater.update(cx, |updater, cx| updater.on_events(&offer, batch, cx)).is_err() {
            return;
        }
    }
}
