/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.782860
+ Revised: 	2026/12/09 17:54:24.694149
*/

//! The running app's state, shared by every screen.
//!
//! [`Session`] is a GPUI entity: screens read it while rendering and observe it for changes.
//! Everything that touches the disk or the network runs on the background executor, so the
//! window never waits on I/O. The usage rules live in the `usage` crate; this adds the timer.

mod clock;
mod hiding;
mod meter;
mod notice;
mod preferences;
mod services;

use gpui_kit::{Context, Task};
use settings::{Language, Settings};

pub use clock::Clock;
pub use hiding::{HideRequested, LogonChoice, LogonSync};
pub use meter::MeterState;
pub use notice::Notice;
pub use services::Services;

pub struct Session {
    services: Services,
    settings: Settings,
    meter: MeterState,
    notice: Option<Notice>,
    hiding: hiding::HidingState,
    /// The next automatic refresh; replaced whenever the schedule changes.
    refresh_timer: Option<Task<()>>,
    background: Vec<Task<()>>,
}

impl Session {
    /// Starts with the saved settings and asks for usage at once: it is what the app is for.
    pub fn new(services: Services, settings: Settings, notice: Option<Notice>, cx: &mut Context<Self>) -> Self {
        let mut session = Self {
            services,
            settings,
            meter: MeterState::default(),
            notice,
            hiding: hiding::HidingState::default(),
            refresh_timer: None,
            background: Vec::new(),
        };
        session.sync_logon(cx);
        session.refresh_now(cx);
        session
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The chosen language, or the system's when none was chosen.
    pub fn language(&self) -> Language {
        self.settings.language.unwrap_or_else(|| {
            sys_locale::get_locale().map(|locale| Language::for_locale(&locale)).unwrap_or(Language::English)
        })
    }

    /// What time it is for what the app shows (the countdowns, "Updated at").
    pub fn now(&self) -> chrono::DateTime<chrono::Utc> {
        self.services.clock.now()
    }

    pub fn clock(&self) -> Clock {
        self.services.clock
    }

    /// A moment as the wall clock shows it ("Updated at").
    pub fn local(&self, at: chrono::DateTime<chrono::Utc>) -> chrono::DateTime<chrono::FixedOffset> {
        self.services.clock.local(at)
    }

    pub fn notice(&self) -> Option<&Notice> {
        self.notice.as_ref()
    }

    pub fn dismiss_notice(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        cx.notify();
    }

    fn report(&mut self, notice: Notice, cx: &mut Context<Self>) {
        tracing::warn!(target: "claudemeter::session", ?notice, "shown to the user");
        self.notice = Some(notice);
        cx.notify();
    }

    /// Keeps a background task alive for as long as the session, dropping finished ones.
    fn keep(&mut self, task: Task<()>) {
        self.background.retain(|task| !task.is_ready());
        self.background.push(task);
    }
}
