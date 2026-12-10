/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:41.473873
+ Revised: 	2026/12/10 08:43:30.090803
*/

//! Starts the app's entities, opens the window, and closes everything cleanly on every way out.

use std::process::ExitCode;

use gpui_kit::{
    App, AppContext, Bounds, Entity, QuitMode, TitlebarOptions, WeakEntity, WindowBounds, WindowOptions, point, px,
    size,
};
use session::Session;
use settings::{SettingsStore, WINDOW_LAYOUT, WindowPlacement};
use single_instance::{Instance, Listener, Start};
use tray::TrayEvent;
use ui::Text;
use updates_ui::Updater;

use crate::app_tray::TrayEvents;
use crate::app_window::AppWindow;
use crate::cli::StartMode;
use crate::updating::AutomaticChecks;
use crate::{composition, driver, paths::AppPaths, updating};

/// A wide, low window: the limits' gauges sit side by side and fit without scrolling.
const DEFAULT_SIZE: (f32, f32) = (560., 340.);
const MIN_SIZE: (f32, f32) = (460., 300.);

/// Whether the window can be seen; the test driver's is cloaked unless asked to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Shown,
    Cloaked,
}

pub fn run(paths: &AppPaths, start: StartMode) -> ExitCode {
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
    let wiring = match composition::wire(paths) {
        Ok(wiring) => wiring,
        Err(error) => {
            tracing::error!(target: "claudemeter", %error, "could not start");
            tell_user(&ui::tr_with(session::system_language(), Text::StartFailed, &[error.as_str()]));
            return ExitCode::FAILURE;
        }
    };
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
        let settings_store = services.settings.clone();
        let session = cx.new(|cx| Session::new(services, settings, notice, cx));
        let updater = cx.new(|cx| Updater::new(self.update_services, session.clone(), cx));
        let window = cx.new(|cx| AppWindow::new(session.clone(), updater.clone(), cx));
        let mut quitting = Quitting {
            session: session.clone(),
            updater: updater.clone(),
            window: window.clone(),
            listener: self.listener,
            settings_store,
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

/// Makes this the one running copy, or hands over to the one that is.
fn take_instance(paths: &AppPaths, events: &TrayEvents, start: StartMode) -> Result<Option<Listener>, ExitCode> {
    let sink = events.sink();
    match Instance::acquire(&paths.lock) {
        Ok(Start::First(instance)) => {
            let listening = instance.listen(move || sink(TrayEvent::Open));
            Ok(listening.inspect_err(log_unlocked).ok())
        }
        Ok(Start::Another) if start == StartMode::Tray => Err(ExitCode::SUCCESS),
        Ok(Start::Another) => Err(show_running_copy(paths)),
        // A lock that can't be used must not keep the app from starting.
        Err(error) => {
            log_unlocked(&error);
            Ok(None)
        }
    }
}

fn log_unlocked(error: &std::io::Error) {
    tracing::error!(target: "claudemeter", %error, "a second copy of the app won't be noticed");
}

fn show_running_copy(paths: &AppPaths) -> ExitCode {
    match single_instance::ask_to_show(&paths.lock) {
        Ok(()) => {
            tracing::info!(target: "claudemeter", "already running: its window was asked for");
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(target: "claudemeter", %error, "already running, but it didn't answer");
            tell_user(ui::tr(session::system_language(), Text::NotAnswering));
            ExitCode::FAILURE
        }
    }
}

/// A failure before any window: printed for a terminal, and shown in a dialog (a release build has
/// no console), except under the test driver, where nobody would close it.
fn tell_user(message: &str) {
    eprintln!("{message}");
    if !driver::is_active() {
        desktop::show_error_box("claudemeter", message);
    }
}

/// Everything stopped on the way out, in order; each step runs even when an earlier one failed.
struct Quitting {
    session: Entity<Session>,
    updater: Entity<Updater>,
    window: Entity<AppWindow>,
    listener: Option<Listener>,
    settings_store: std::sync::Arc<dyn SettingsStore>,
}

impl Quitting {
    fn run(&mut self, cx: &mut App) {
        let is_hidden = self.window.read(cx).is_hidden();
        self.window.update(cx, |window, _| window.stop());
        tracing::info!(target: "claudemeter", "quitting: tray stopped");
        let mut plan = self.updater.update(cx, |updater, _| updater.prepare_quit());
        plan.wait_for_download();
        tracing::info!(target: "claudemeter", "quitting: updater stopped");
        self.session.update(cx, |session, _| session.stop());
        tracing::info!(target: "claudemeter", "quitting: refresh timer stopped");
        match self.settings_store.save(self.session.read(cx).settings()) {
            Ok(()) => tracing::info!(target: "claudemeter", "quitting: settings saved"),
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
            Some(program) => updating::relaunch(&program, if is_hidden { StartMode::Tray } else { StartMode::Window }),
            None => {}
        }
    }
}

/// Shows the test window cloaked: it renders and takes posted clicks, but never appears. Done from
/// a task: showing sends the window messages at once, and GPUI can't handle them while opening it.
pub fn show_cloaked(window: &gpui_kit::Window, cx: &App) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => {
            let handle = handle.hwnd.get();
            cx.spawn(async move |_| desktop::show_hidden(handle)).detach();
        }
        _ => tracing::warn!(target: "claudemeter::driver", "the test window can't be hidden on this system"),
    }
}

pub fn window_options(placement: Option<WindowPlacement>, visibility: Visibility) -> WindowOptions {
    let bounds = match placement {
        Some(saved) => {
            // A size chosen for an older layout (the tall column) doesn't fit this one: the
            // window reopens where it was, at the default size.
            let (width, height) = if saved.layout < WINDOW_LAYOUT || saved.width < MIN_SIZE.0 {
                DEFAULT_SIZE
            } else {
                (saved.width, saved.height.max(MIN_SIZE.1))
            };
            let rectangle = Bounds::new(point(px(saved.x), px(saved.y)), size(px(width), px(height)));
            if saved.maximized { WindowBounds::Maximized(rectangle) } else { WindowBounds::Windowed(rectangle) }
        }
        None => {
            WindowBounds::Windowed(Bounds::new(point(px(80.), px(60.)), size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1))))
        }
    };
    WindowOptions {
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(MIN_SIZE.0), px(MIN_SIZE.1))),
        titlebar: Some(TitlebarOptions { title: Some("claudemeter".into()), ..Default::default() }),
        app_id: Some("claudemeter".into()),
        show: visibility == Visibility::Shown,
        focus: visibility == Visibility::Shown,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED: WindowPlacement =
        WindowPlacement { x: 30., y: 40., width: 600., height: 420., maximized: false, layout: WINDOW_LAYOUT };

    #[test]
    fn a_window_opens_where_it_was() {
        let expected = Bounds::new(point(px(30.), px(40.)), size(px(600.), px(420.)));
        let options = window_options(Some(SAVED), Visibility::Shown);
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
        assert!(options.show && options.focus);
        let maximized = window_options(Some(WindowPlacement { maximized: true, ..SAVED }), Visibility::Shown);
        assert_eq!(maximized.window_bounds, Some(WindowBounds::Maximized(expected)));
    }

    #[test]
    fn a_saved_height_below_the_minimum_is_raised() {
        let options = window_options(Some(WindowPlacement { height: 1., ..SAVED }), Visibility::Cloaked);
        let expected = Bounds::new(point(px(30.), px(40.)), size(px(600.), px(MIN_SIZE.1)));
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
        assert!(!options.show && !options.focus);
    }

    #[test]
    fn a_window_from_the_old_narrow_layout_opens_at_the_default_size() {
        let expected = Bounds::new(point(px(30.), px(40.)), size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1)));
        // Saved before layouts were recorded, wide enough or not.
        for width in [380., 488.] {
            let old = WindowPlacement { width, height: 679., layout: 0, ..SAVED };
            let options = window_options(Some(old), Visibility::Shown);
            assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)), "{width}");
        }
        let narrow = WindowPlacement { width: 300., ..SAVED };
        let options = window_options(Some(narrow), Visibility::Shown);
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
    }
}
