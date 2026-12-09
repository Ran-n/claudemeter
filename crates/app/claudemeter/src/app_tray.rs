/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.906638
+ Revised: 	2026/12/09 17:10:23.906638
*/

//! The tray as this app uses it: its picture, its words, and its events brought to the UI thread.

use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gpui_kit::{App, AsyncApp, Entity, WeakEntity};
use settings::Language;
use tray::{OnEvent, Tray, TrayError, TrayEvent, TrayLabels, TrayPicture};
use ui::{Text, tr, tr_with};

use crate::app_window::AppWindow;

const ICON: &[u8] = include_bytes!("../../../../assets/icon/claudemeter-256.png");

/// Events from other threads: the tray, a second launch.
pub struct TrayEvents {
    sender: UnboundedSender<TrayEvent>,
    receiver: UnboundedReceiver<TrayEvent>,
}

impl TrayEvents {
    pub fn new() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }

    pub fn sink(&self) -> OnEvent {
        let sender = self.sender.clone();
        std::sync::Arc::new(move |event| {
            if sender.unbounded_send(event).is_err() {
                tracing::debug!(target: "claudemeter::tray", ?event, "the app was quitting already");
            }
        })
    }

    /// Hands every event to the window, on the UI thread.
    pub fn follow(self, window: &Entity<AppWindow>, cx: &mut App) {
        let window = window.downgrade();
        cx.spawn(async move |cx| forward(self.receiver, window, cx).await).detach();
    }
}

/// Until the window entity is gone.
async fn forward(mut receiver: UnboundedReceiver<TrayEvent>, window: WeakEntity<AppWindow>, cx: &mut AsyncApp) {
    while let Some(event) = receiver.next().await {
        if window.update(cx, |window, cx| window.on_tray_event(event, cx)).is_err() {
            return;
        }
    }
}

pub fn start(language: Language, on_event: OnEvent) -> Result<Tray, TrayError> {
    Tray::start(TrayPicture::from_png(ICON)?, &labels(language, tr(language, Text::AppName).to_owned()), on_event)
}

/// The menu in `language`, with `tooltip` (the latest figures) on the icon.
pub fn labels(language: Language, tooltip: String) -> TrayLabels {
    let name = tr(language, Text::AppName);
    TrayLabels {
        tooltip,
        open: tr_with(language, Text::TrayOpen, &[name]),
        action: tr(language, Text::TrayRefresh).to_owned(),
        quit: tr(language, Text::TrayQuit).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_has_words_in_every_language() {
        for language in Language::ALL {
            let labels = labels(language, String::new());
            assert!(labels.open.contains("claudemeter") && !labels.open.contains("{}"), "{labels:?}");
            assert!(!labels.action.is_empty() && !labels.quit.is_empty());
        }
    }

    #[test]
    fn an_event_after_quitting_is_dropped_quietly() {
        let events = TrayEvents::new();
        let sink = events.sink();
        drop(events);
        sink(TrayEvent::Open);
    }
}
