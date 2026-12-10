/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.954707
+ Revised: 	2026/12/10 12:52:41.320328
*/

//! The window's life: opened, hidden to the tray and brought back. Hiding closes the window and
//! showing opens it again where it was: GPUI can't hide a window on every system, and nothing is
//! rendered meanwhile. The session and its work go on.

use gpui_kit::{AnyWindowHandle, App, AppContext, Context, Entity, Subscription, WeakEntity, Window};
use session::{HideRequested, Session};
use settings::Language;
use tray::{OnEvent, Tray, TrayEvent};
use updates_ui::Updater;
use workspace::Workspace;

use crate::cli::StartMode;
use crate::window_geometry::{self, Visibility};
use crate::{app_tray, driver};

const LOG: &str = "claudemeter::window";

pub struct AppWindow {
    session: Entity<Session>,
    updater: Entity<Updater>,
    window: Option<AnyWindowHandle>,
    tray: Option<Tray>,
    /// The test driver stands in for the tray, so no icon appears on the desktop.
    is_driven: bool,
    language: Language,
    /// What the tray's tooltip says now, so it is only changed when the figures change.
    tray_summary: String,
    is_quitting: bool,
    _subscriptions: Vec<Subscription>,
}

impl AppWindow {
    pub fn new(session: Entity<Session>, updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            cx.subscribe(&session, |this: &mut Self, _, _: &HideRequested, cx| this.hide(cx)),
            cx.observe(&session, |this: &mut Self, _, cx| this.follow_session(cx)),
        ];
        let language = session.read(cx).language();
        Self {
            session,
            updater,
            window: None,
            tray: None,
            is_driven: driver::is_active(),
            language,
            tray_summary: String::new(),
            is_quitting: false,
            _subscriptions: subscriptions,
        }
    }

    pub fn window(&self) -> Option<AnyWindowHandle> {
        self.window
    }

    pub fn is_hidden(&self) -> bool {
        self.window.is_none()
    }

    /// Where the tray icon is on the screen, when there is one and the system says.
    pub fn tray_area(&self) -> Option<tray::TrayArea> {
        self.tray.as_ref().and_then(tray::Tray::area)
    }

    /// Shows the tray icon; without one the window is never hidden.
    pub fn start_tray(&mut self, on_event: OnEvent, cx: &mut Context<Self>) {
        if !self.is_driven || driver::keeps_tray() {
            match app_tray::start(self.language, on_event) {
                Ok(tray) => self.tray = Some(tray),
                Err(error) => tracing::warn!(target: LOG, %error, "no tray: the window is never hidden"),
            }
        }
        if self.is_driven || self.tray.is_some() {
            self.session.update(cx, |session, cx| session.tray_started(cx));
        }
    }

    pub fn on_tray_event(&mut self, event: TrayEvent, cx: &mut Context<Self>) {
        match event {
            TrayEvent::Open => self.show(cx),
            // While the service's wait runs, the window shows why nothing is asked.
            TrayEvent::Action if self.session.read(cx).is_waiting_out_a_refusal() => self.show(cx),
            TrayEvent::Action => self.session.update(cx, |session, cx| session.refresh_now(cx)),
            TrayEvent::Quit => cx.quit(),
        }
    }

    /// Opens the window at start: hidden when asked to and possible.
    pub fn start(&mut self, start: StartMode, cx: &mut Context<Self>) {
        if start == StartMode::Tray && self.session.read(cx).has_tray() {
            tracing::info!(target: LOG, "started in the tray");
            return;
        }
        self.show(cx);
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        if self.is_quitting {
            return;
        }
        if let Some(window) = self.window {
            let shown = window.update(cx, |_, window, _| window.activate_window());
            if let Err(error) = shown {
                tracing::error!(target: LOG, %error, "the window couldn't be brought to the front");
            }
            return;
        }
        match self.open(cx) {
            Ok(window) => self.window = Some(window),
            Err(error) => {
                tracing::error!(target: LOG, %error, "window could not be opened");
                // Without a window or a tray nothing could ever be reached again.
                if !self.session.read(cx).has_tray() {
                    cx.quit();
                }
            }
        }
    }

    fn open(&self, cx: &mut Context<Self>) -> Result<AnyWindowHandle, String> {
        let placement = self.session.read(cx).settings().window;
        let screens = window_geometry::screens(cx);
        let visibility =
            if self.is_driven && !driver::shows_window() { Visibility::Cloaked } else { Visibility::Shown };
        let (session, updater, owner) = (self.session.clone(), self.updater.clone(), cx.weak_entity());
        let opened = gpui_kit::open_window(
            window_geometry::window_options(placement, visibility, &screens),
            cx,
            |window, cx| {
                if visibility == Visibility::Cloaked {
                    window_geometry::show_cloaked(window, cx);
                }
                let closing = session.clone();
                window.on_window_should_close(cx, move |window, cx| should_close(&closing, owner.clone(), window, cx));
                cx.new(|cx| Workspace::new(session, updater, window, cx))
            },
        );
        opened.map(|(window, _)| window).map_err(|error| error.to_string())
    }

    /// Takes down where the window is now, so the save on quit has it: a move or resize is
    /// otherwise saved only after it has settled for a moment.
    pub fn remember_place(this: &Entity<Self>, cx: &mut App) {
        let (window, session) = {
            let me = this.read(cx);
            (me.window, me.session.clone())
        };
        let Some(window) = window else { return };
        if let Err(error) = window.update(cx, |_, window, cx| workspace::note_placement(&session, window, cx)) {
            tracing::debug!(target: LOG, %error, "no window to take the place of");
        }
    }

    /// Saves where the window is, then closes it; the app goes on in the tray.
    pub fn hide(&mut self, cx: &mut Context<Self>) {
        if !self.session.read(cx).has_tray() {
            return;
        }
        let Some(window) = self.window.take() else { return };
        let session = self.session.clone();
        let hidden = window.update(cx, |_, window, cx| {
            workspace::save_placement(&session, window, cx);
            window.remove_window();
        });
        match hidden {
            Ok(()) => tracing::info!(target: LOG, "window hidden to the tray"),
            Err(error) => tracing::error!(target: LOG, %error, "the window was gone already"),
        }
    }

    /// A window closed for good ends the app; one hidden doesn't.
    pub fn on_window_closed(&mut self, cx: &mut Context<Self>) {
        let is_gone = self.window.is_some_and(|open| !cx.windows().contains(&open));
        if is_gone {
            self.window = None;
            cx.quit();
        }
    }

    /// The tray follows a language switch and shows the latest figures in its tooltip.
    fn follow_session(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let language = session.language();
        let summary = meter_ui::words::tray_summary(language, session.meter().report.as_ref());
        if self.language == language && self.tray_summary == summary {
            return;
        }
        self.language = language;
        self.tray_summary = summary.clone();
        if let Some(Err(error)) = self.tray.as_ref().map(|tray| tray.relabel(&app_tray::labels(language, summary))) {
            tracing::error!(target: LOG, %error, "the tray kept its old words");
        }
    }

    /// Takes the icon away; called first when quitting.
    pub fn stop(&mut self) {
        self.is_quitting = true;
        if self.tray.take().is_some() {
            tracing::info!(target: LOG, "tray icon stopped");
        }
    }
}

/// Whether a close request may close the window; with the tray setting on it hides it instead.
fn should_close(session: &Entity<Session>, owner: WeakEntity<AppWindow>, window: &mut Window, cx: &mut App) -> bool {
    if !session.read(cx).closes_to_tray() {
        // The window goes with this close, and its place with it unless taken down now; the app
        // quits next, and its save on quit writes it.
        workspace::note_placement(session, window, cx);
        return true;
    }
    tracing::info!(target: LOG, "window closed: still running in the tray");
    // Hidden from outside this callback: GPUI is still handling the request.
    cx.defer(move |cx| hide_later(owner, cx));
    false
}

fn hide_later(owner: WeakEntity<AppWindow>, cx: &mut App) {
    if let Err(error) = owner.update(cx, |owner, cx| owner.hide(cx)) {
        tracing::debug!(target: LOG, %error, "the app was quitting already");
    }
}
