/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:41.473873
+ Revised: 	2026/12/10 13:48:33.919111
*/

//! Starts the app's entities, opens the window, and closes everything cleanly on every way out.

use std::process::ExitCode;

use gpui_kit::{App, AppContext, Entity, QuitMode, WeakEntity};
use session::{Notice, Session};
use single_instance::Listener;
use ui::Text;
use updates_ui::Updater;

use crate::app_tray::TrayEvents;
use crate::app_window::AppWindow;
use crate::cli::StartMode;
use crate::instance::take_instance;
use crate::logging::LogFile;
use crate::start_error::tell_user;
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
    let launch = Launch { wiring, update_services, listener, events, start };
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| launch.open(cx));
    ExitCode::SUCCESS
}

/// What the UI thread starts from.
struct Launch {
    wiring: composition::Wiring,
    update_services: updates_ui::UpdateServices,
    listener: Option<Listener>,
    events: TrayEvents,
    start: StartMode,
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
        match plan.relaunch {
            // The test driver reports what would start instead of starting it.
            Some(program) if driver::is_active() => {
                println!("@@{}", serde_json::json!({ "relaunch": program }));
            }
            Some(program) => {
                let start = if is_hidden { StartMode::Tray } else { StartMode::Window };
                // This copy is closing: without a word the app would just be gone.
                if !updating::relaunch(&program, start) {
                    tell_user(Text::RelaunchFailed);
                }
            }
            None => {}
        }
    }
}
