/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.782860
+ Revised: 	2026/12/10 11:48:37.865173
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
mod save_order;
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
    /// The system's language, read once at start: reading it on every frame is needless work.
    system_language: Language,
    meter: MeterState,
    notice: Option<Notice>,
    hiding: hiding::HidingState,
    /// The next automatic refresh; replaced whenever the schedule changes.
    refresh_timer: Option<Task<()>>,
    /// The pending settings save. A newer change replaces it, which drops one that hasn't started;
    /// one already running is numbered, so it can't overwrite a newer one.
    settings_save: Option<Task<()>>,
    save_order: save_order::SaveOrder,
    background: Vec<Task<()>>,
}

impl Session {
    /// Starts with the saved settings and asks for usage at once: it is what the app is for.
    pub fn new(services: Services, settings: Settings, notice: Option<Notice>, cx: &mut Context<Self>) -> Self {
        let mut session = Self {
            services,
            settings,
            system_language: system_language(),
            meter: MeterState::default(),
            notice,
            hiding: hiding::HidingState::default(),
            refresh_timer: None,
            settings_save: None,
            save_order: save_order::SaveOrder::default(),
            background: Vec::new(),
        };
        session.sync_logon(cx);
        session.refresh_now(cx);
        session
    }

    /// The settings as they are now, including changes not yet saved to disk.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The chosen language, or the system's when none was chosen.
    pub fn language(&self) -> Language {
        resolve_language(self.settings.language, self.system_language)
    }

    /// What time it is for what the app shows (the countdowns, "Updated at").
    pub fn now(&self) -> chrono::DateTime<chrono::Utc> {
        self.services.clock.now()
    }

    /// The clock the session reads, handed to screens that format times with it.
    pub fn clock(&self) -> Clock {
        self.services.clock
    }

    /// A moment as the wall clock shows it ("Updated at").
    pub fn local(&self, at: chrono::DateTime<chrono::Utc>) -> chrono::DateTime<chrono::FixedOffset> {
        self.services.clock.local(at)
    }

    /// The app-level problem to show, if one is waiting to be dismissed.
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

/// The language of the system, or English when the system doesn't say.
pub fn system_language() -> Language {
    sys_locale::get_locale().map(|locale| Language::for_locale(&locale)).unwrap_or(Language::English)
}

/// What the app shows: the chosen language, or the system's when none was chosen.
fn resolve_language(choice: Option<Language>, system: Language) -> Language {
    choice.unwrap_or(system)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_language_wins_over_the_system() {
        assert_eq!(resolve_language(Some(Language::Spanish), Language::English), Language::Spanish);
    }

    #[test]
    fn without_a_choice_the_system_language_is_used() {
        assert_eq!(resolve_language(None, Language::Spanish), Language::Spanish);
    }
}
