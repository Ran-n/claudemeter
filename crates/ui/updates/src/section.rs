/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.941098
+ Revised: 	2026/12/10 09:39:37.363033
*/

//! Settings › Updates: the version, the status line, and the controls (none on a source build).

use chrono::DateTime;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable};
use gpui_kit::{AnyElement, App, Entity, IntoElement, ParentElement, SharedString, Styled, div};
use session::Session;
use settings::Language;
use ui::{Text, tr, tr_with};
use update::Status;

use crate::stages::cancel_applies;
use crate::words::{build_label, checked_when, status_line};
use crate::{AutoCheck, CheckOrigin, Phase, Updater};

pub fn render(updater: &Entity<Updater>, language: Language, cx: &App) -> AnyElement {
    let state = updater.read(cx);
    let muted = cx.theme().muted_foreground;
    let version = div().text_sm().child(build_label(language, state.services.build));
    let column = div().flex().flex_col().gap_2().child(version);
    if state.is_source_build() {
        let line = status_line(language, Some(&Status::SourceBuild), "");
        return column.child(div().text_sm().text_color(muted).child(line)).into_any_element();
    }
    let session = state.session.read(cx);
    let preferences = session.settings().updates.clone();
    let checked = checked_when(language, local_check_time(session, preferences.last_check));
    let toggler = updater.clone();
    column
        .child(div().text_sm().text_color(muted).child(line(state, language, &checked)))
        .child(
            Switch::new("update-auto")
                .checked(preferences.check_automatically)
                .label(tr(language, Text::UpdateCheckAutomatically))
                .on_click(move |&on, _, cx| {
                    let choice = if on { AutoCheck::On } else { AutoCheck::Off };
                    toggler.update(cx, |u, cx| u.set_check_automatically(choice, cx));
                }),
        )
        .child(div().flex().flex_wrap().gap_2().children(controls(updater, language, preferences.skipped(), cx)))
        .into_any_element()
}

/// The last successful check as the session's clock shows it; `None` before any.
fn local_check_time(session: &Session, last_check: Option<i64>) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    last_check.and_then(|at| DateTime::from_timestamp(at, 0)).map(|at| session.local(at))
}

/// "Checking…" or what the last check found, with the time it was made (`checked`).
fn line(state: &Updater, language: Language, checked: &str) -> String {
    if state.is_checking() {
        return tr(language, Text::UpdateChecking).to_owned();
    }
    status_line(language, state.status(), checked)
}

fn controls(updater: &Entity<Updater>, language: Language, skipped: Option<&str>, cx: &App) -> Vec<AnyElement> {
    let state = updater.read(cx);
    // A download owns the updater; a check started now would be refused, so the button waits.
    let is_downloading = matches!(state.phase(), Phase::Downloading { .. });
    let check = check_now(updater, language).disabled(state.is_checking() || is_downloading);
    let mut controls = vec![check.into_any_element()];
    controls.extend(skipped.map(|skipped| stop_skipping(updater, language, skipped)));
    if cancel_applies(state.phase()) {
        controls.push(crate::banner::cancel(updater, language));
    } else if matches!((state.phase(), state.status()), (Phase::Idle, Some(Status::Available(_)))) {
        controls.push(install(updater, language));
    }
    controls
}

fn check_now(updater: &Entity<Updater>, language: Language) -> Button {
    let updater = updater.clone();
    Button::new("update-check")
        .small()
        .outline()
        .label(tr(language, Text::UpdateCheckNow))
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.check_now(CheckOrigin::User, cx)))
}

fn stop_skipping(updater: &Entity<Updater>, language: Language, skipped: &str) -> AnyElement {
    let updater = updater.clone();
    Button::new("update-unskip")
        .small()
        .ghost()
        .label(SharedString::from(tr_with(language, Text::UpdateStopSkipping, &[skipped])))
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.stop_skipping(cx)))
        .into_any_element()
}

fn install(updater: &Entity<Updater>, language: Language) -> AnyElement {
    let updater = updater.clone();
    Button::new("update-install-settings")
        .small()
        .primary()
        .label(tr(language, Text::UpdateAndRestart))
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.update_and_restart(cx)))
        .into_any_element()
}
