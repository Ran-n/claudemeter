/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.735452
+ Revised: 	2026/12/10 08:01:56.515028
*/

//! Hidden mode, as the screens see it: whether there is a tray to hide to, the wish to hide, and
//! starting at logon.

use std::sync::Arc;

use gpui_kit::{AppContext, Context, EventEmitter};

use crate::Session;

/// Makes the system's logon entry match the choice; blocks, so it runs off the UI thread.
pub type LogonSync = Arc<dyn Fn(LogonChoice) -> std::io::Result<()> + Send + Sync>;

/// What the user picked on the start-at-logon switch (and what the entry is set to).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogonChoice {
    On,
    Off,
}

/// One change of the logon entry: what is wanted, and whether the user asked (only then is a
/// failure shown; the start-up check only logs it).
#[derive(Debug, Clone, Copy)]
struct LogonRequest {
    choice: LogonChoice,
    is_asked: bool,
}

/// The user pressed Hide; whoever owns the window hides it.
pub struct HideRequested;

impl EventEmitter<HideRequested> for Session {}

#[derive(Debug, Clone, Default)]
pub(crate) struct HidingState {
    has_tray: bool,
    is_changing_logon: bool,
    has_logon_failed: bool,
}

impl Session {
    /// Without a tray a hidden window couldn't be brought back, so it is never hidden.
    pub fn has_tray(&self) -> bool {
        self.hiding.has_tray
    }

    /// The tray icon is up (or the test driver stands in for it): the window may hide.
    pub fn tray_started(&mut self, cx: &mut Context<Self>) {
        self.hiding.has_tray = true;
        cx.notify();
    }

    pub fn request_hide(&mut self, cx: &mut Context<Self>) {
        if self.hiding.has_tray {
            cx.emit(HideRequested);
        }
    }

    /// Whether closing the window hides it.
    pub fn closes_to_tray(&self) -> bool {
        self.hiding.has_tray && self.settings.system.close_to_tray
    }

    pub fn is_changing_logon(&self) -> bool {
        self.hiding.is_changing_logon
    }

    /// The last change of the logon entry failed.
    pub fn has_logon_failed(&self) -> bool {
        self.hiding.has_logon_failed
    }

    /// The switch in Settings: writes or removes the logon entry; the setting changes only once
    /// that worked.
    pub fn switch_start_at_logon(&mut self, choice: LogonChoice, cx: &mut Context<Self>) {
        if self.hiding.is_changing_logon {
            return;
        }
        self.change_logon(LogonRequest { choice, is_asked: true }, cx);
    }

    /// At start: an entry that is missing, stale (the app moved) or unwanted is put right. The
    /// switch waits for it, so it can't undo a change made meanwhile.
    pub(crate) fn sync_logon(&mut self, cx: &mut Context<Self>) {
        let choice = if self.settings.system.start_at_logon { LogonChoice::On } else { LogonChoice::Off };
        let request = LogonRequest { choice, is_asked: false };
        self.change_logon(request, cx);
    }

    fn change_logon(&mut self, request: LogonRequest, cx: &mut Context<Self>) {
        self.hiding.is_changing_logon = true;
        self.hiding.has_logon_failed = false;
        cx.notify();
        let sync = self.services.logon.clone();
        let task = cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { sync(request.choice) }).await;
            let applied = this.update(cx, |session, cx| session.finish_logon(request, result, cx));
            if applied.is_err() {
                tracing::debug!(target: "claudemeter::session", "session closed before the logon entry was changed");
            }
        });
        self.keep(task);
    }

    fn finish_logon(&mut self, request: LogonRequest, result: std::io::Result<()>, cx: &mut Context<Self>) {
        self.hiding.is_changing_logon = false;
        match result {
            Ok(()) => {
                let on = request.choice == LogonChoice::On;
                self.update_settings(|settings| settings.system.start_at_logon = on, cx);
            }
            Err(error) => {
                tracing::error!(target: "claudemeter::session", %error, "the logon entry was not changed");
                self.hiding.has_logon_failed = request.is_asked;
            }
        }
        cx.notify();
    }
}
