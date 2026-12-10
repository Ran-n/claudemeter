/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.939162
+ Revised: 	2026/12/10 11:48:37.926622
*/

//! Changing the settings: saved off the UI thread; a new refresh interval takes effect at once.

use gpui_kit::{AppContext, Context};
use settings::Settings;

use crate::{Notice, Session};

impl Session {
    /// Changes the settings and saves them in the background; nothing happens when nothing changed.
    pub fn update_settings(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let mut next = self.settings.clone();
        change(&mut next);
        if next == self.settings {
            return;
        }
        let interval_changed = next.meter.refresh_minutes != self.settings.meter.refresh_minutes;
        self.settings = next.clone();
        if interval_changed {
            self.schedule_refresh(cx);
        }
        cx.notify();
        let store = self.services.settings.clone();
        let save = self.save_order.next();
        let task = cx.spawn(async move |this, cx| {
            let Err(error) = cx.background_spawn(async move { save.run(store.as_ref(), &next) }).await else { return };
            tracing::error!(target: "claudemeter::session", %error, "settings not saved");
            if this.update(cx, |session, cx| session.report(Notice::SettingsNotSaved, cx)).is_err() {
                tracing::debug!(target: "claudemeter::session", "session closed before the settings error was shown");
            }
        });
        self.settings_save = Some(task);
    }
}
