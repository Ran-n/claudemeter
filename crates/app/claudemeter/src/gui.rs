/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:41.473873
+ Revised: 	2026/12/10 14:16:18.454612
*/

//! Starts the app's entities, opens the window, and closes everything cleanly on every way out.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, OnceLock};

use gpui_kit::{App, AppContext, Entity, QuitMode, WeakEntity};
use session::{Notice, Session};
use settings::Language;
use single_instance::Listener;
use ui::Text;
use updates_ui::Updater;

use crate::app_tray::TrayEvents;
use crate::app_window::AppWindow;
use crate::cli::StartMode;
use crate::instance::take_instance;
use crate::logging::LogFile;
use crate::start_error::{tell_user, tell_user_in};
use crate::updating::AutomaticChecks;
use crate::{composition, driver, paths::AppPaths, updating};

pub fn run(paths: &AppPaths, start: StartMode, log_file: &LogFile) -> ExitCode {
    let events = TrayEvents::new();
    let listener = match take_instance(paths, &events, start) {
        Ok(listener) => listener,
        Err(code) => return code,
    };
    // Kept until the process ends, so the installer asks the user to quit first.
    let _running = desktop::RunningMark::hold()
        .inspect_err(
            |error| tracing::warn!(target: "claudemeter", %error, "the installer can't tell the app is running"),
        )
        .ok();
    let mut wiring = match composition::wire(paths) {
        Ok(wiring) => wiring,
        Err(error) => {
            tracing::error!(target: "claudemeter", %error, "could not start");
            tell_user(Text::StartFailed);
            return ExitCode::FAILURE;
        }
    };
    if matches!(log_file, LogFile::TerminalOnly) && wiring.notice.is_none() {
        wiring.notice = Some(Notice::LogsUnavailable);
    }
    let checks = if driver::is_active() { AutomaticChecks::Never } else { AutomaticChecks::Allowed };
    let update_services = updating::services(paths, checks);
    updating::start_up_chores(&update_services);
    let relaunch_failed = Arc::new(OnceLock::new());
    let launch = Launch { wiring, update_services, listener, events, start, relaunch_failed: relaunch_failed.clone() };
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| launch.open(cx));
    // Told only now: a dialog inside GPUI's quit would run a message loop while the app is busy.
    if let Some(language) = relaunch_failed.get() {
        tell_user_in(*language, Text::RelaunchFailed);
    }
    ExitCode::SUCCESS
}

/// What the UI thread starts from.
struct Launch {
    wiring: composition::Wiring,
    update_services: updates_ui::UpdateServices,
    listener: Option<Listener>,
    events: TrayEvents,
    start: StartMode,
    /// Set, with the app's language, when the updated program couldn't be started on quit.
    relaunch_failed: Arc<OnceLock<Language>>,
}

impl Launch {
    fn open(self, cx: &mut App) {
        gpui_kit::init(cx);
        // The app outlives its window while hidden in the tray.
        cx.set_quit_mode(QuitMode::Explicit);
        let composition::Wiring { services, settings, notice } = self.wiring;
        let session = cx.new(|cx| Session::new(services, settings, notice, cx));
        let updater = cx.new(|cx| Updater::new(self.update_services, session.clone(), cx));
        let window = cx.new(|cx| AppWindow::new(session.clone(), updater.clone(), cx));
        let mut quitting = Quitting {
            session: session.clone(),
            updater: updater.clone(),
            window: window.clone(),
            listener: self.listener,
            relaunch_failed: self.relaunch_failed,
        };
        // Done before returning: GPUI gives quit futures only a moment.
        cx.on_app_quit(move |cx| {
            quitting.run(cx);
            async {}
        })
        .detach();
        follow_window_closed(&window, cx);
        let sink = self.events.sink();
        self.events.follow(&window, cx);
        let start = self.start;
        window.update(cx, |window, cx| {
            window.start_tray(sink, cx);
            window.start(start, cx);
        });
        if driver::is_active() {
            driver::start(driver::Driver { session, updater, window }, cx);
        }
    }
}

fn follow_window_closed(window: &Entity<AppWindow>, cx: &mut App) {
    let closed = window.downgrade();
    // Deferred: GPUI calls this while `AppWindow::hide` is still closing the window.
    cx.on_window_closed(move |cx, _| {
        cx.defer({
            let closed = closed.clone();
            move |cx| forward_closed(&closed, cx)
        })
    })
    .detach();
}

fn forward_closed(window: &WeakEntity<AppWindow>, cx: &mut App) {
    if let Err(error) = window.update(cx, |window, cx| window.on_window_closed(cx)) {
        tracing::debug!(target: "claudemeter", %error, "a window closed while quitting");
    }
}

/// Everything stopped on the way out, in order; each step runs even when an earlier one failed.
struct Quitting {
    session: Entity<Session>,
    updater: Entity<Updater>,
    window: Entity<AppWindow>,
    listener: Option<Listener>,
    relaunch_failed: Arc<OnceLock<Language>>,
}

impl Quitting {
    fn run(&mut self, cx: &mut App) {
        let is_hidden = self.window.read(cx).is_hidden();
        AppWindow::remember_place(&self.window, cx);
        self.window.update(cx, |window, _| window.stop());
        tracing::info!(target: "claudemeter", "quitting: tray stopped");
        let mut plan = self.updater.update(cx, |updater, _| updater.prepare_quit());
        plan.wait_for_download();
        tracing::info!(target: "claudemeter", "quitting: updater stopped");
        self.session.update(cx, |session, _| session.stop());
        tracing::info!(target: "claudemeter", "quitting: refresh timer stopped");
        match self.session.update(cx, |session, _| session.save_now()) {
            Ok(()) => tracing::info!(target: "claudemeter", "quitting: settings handed to the store"),
            Err(error) => tracing::error!(target: "claudemeter", %error, "settings not saved on quit"),
        }
        // Before the relaunch: the new copy must find the lock free.
        drop(self.listener.take());
        tracing::info!(target: "claudemeter", "quitting: single-instance lock released");
        let start = if is_hidden { StartMode::Tray } else { StartMode::Window };
        self.relaunch(plan.relaunch, start, cx);
    }

    /// Starts the installed update; one that couldn't start is noted for `run` to tell once GPUI
    /// has finished: this copy is closing, and without a word the app would just be gone.
    fn relaunch(&self, program: Option<PathBuf>, start: StartMode, cx: &App) {
        let Some(program) = program else { return };
        // The test driver reports what would start instead of starting it.
        if driver::is_active() {
            println!("@@{}", serde_json::json!({ "relaunch": program }));
            return;
        }
        if updating::relaunch(&program, start) {
            return;
        }
        if self.relaunch_failed.set(self.session.read(cx).language()).is_err() {
            tracing::debug!(target: "claudemeter", "a relaunch failure was already noted");
        }
    }
}
