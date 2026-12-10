/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.703535
+ Revised: 	2026/12/10 09:39:35.808963
*/

//! The bar over the content for an offer, a download, an installed update or an update problem.

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, IconName, Sizable};
use gpui_kit::{AnyElement, App, Entity, IntoElement, ParentElement, SharedString, Styled, div};
use settings::Language;
use ui::{Text, format_decimal, tr, tr_with};
use update::{Progress, Status};

use crate::words::problem_line;
use crate::{Phase, Stage, Updater};

/// The banner, or `None` when there is nothing to say.
pub fn render(updater: &Entity<Updater>, language: Language, cx: &App) -> Option<AnyElement> {
    let Content { message, buttons, is_problem } = content(updater, language, cx)?;
    let (background, foreground) = if is_problem {
        (cx.theme().danger, cx.theme().danger_foreground)
    } else {
        (cx.theme().accent, cx.theme().accent_foreground)
    };
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .px_3()
            .py_2()
            .text_sm()
            .bg(background)
            .text_color(foreground)
            .child(div().flex_1().min_w_0().child(message))
            .child(div().flex().gap_2().children(buttons))
            .into_any_element(),
    )
}

/// What the banner says and offers.
struct Content {
    message: String,
    buttons: Vec<AnyElement>,
    is_problem: bool,
}

fn content(updater: &Entity<Updater>, language: Language, cx: &App) -> Option<Content> {
    let state = updater.read(cx);
    let content = match (&state.phase, &state.problem, &state.status) {
        (Phase::Downloading { version, stage: Stage::Installing, .. }, ..) => Content {
            message: tr_with(language, Text::UpdateInstalling, &[&version.to_string()]),
            buttons: Vec::new(),
            is_problem: false,
        },
        (Phase::Downloading { version, progress, stage: Stage::Fetching }, ..) => Content {
            message: downloading(language, version, *progress),
            buttons: vec![cancel(updater, language)],
            is_problem: false,
        },
        (Phase::Installed { version }, ..) => Content {
            message: tr_with(language, Text::UpdateInstalledWaiting, &[&version.to_string()]),
            buttons: vec![restart(updater, language)],
            is_problem: false,
        },
        (Phase::Idle, Some(problem), _) => Content {
            message: problem_line(language, problem, &state.services.program.display().to_string()),
            buttons: vec![close_problem(updater, language)],
            is_problem: true,
        },
        (Phase::Idle, None, Some(Status::Available(offer))) if !state.is_dismissed(&offer.release.version) => {
            let version = &offer.release.version;
            Content {
                message: tr_with(language, Text::UpdateBanner, &[&version.to_string()]),
                buttons: vec![
                    install(updater, language),
                    skip(updater, language, version),
                    close_offer(updater, language, version),
                ],
                is_problem: false,
            }
        }
        _ => return None,
    };
    Some(content)
}

fn downloading(language: Language, version: &semver::Version, progress: Option<Progress>) -> String {
    let version = version.to_string();
    match progress {
        Some(Progress::Bytes(bytes)) => {
            let mib = format_decimal(language, bytes as f64 / (1024. * 1024.));
            tr_with(language, Text::UpdateDownloadingSize, &[&version, &mib])
        }
        Some(Progress::Percent(percent)) => {
            tr_with(language, Text::UpdateDownloadingPercent, &[&version, &percent.to_string()])
        }
        None => tr_with(language, Text::UpdateDownloadingPercent, &[&version, "0"]),
    }
}

fn button(id: &'static str, label: &str) -> Button {
    Button::new(id).xsmall().label(SharedString::from(label.to_owned()))
}

fn install(updater: &Entity<Updater>, language: Language) -> AnyElement {
    let updater = updater.clone();
    button("update-install", tr(language, Text::UpdateAndRestart))
        .primary()
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.update_and_restart(cx)))
        .into_any_element()
}

fn skip(updater: &Entity<Updater>, language: Language, version: &semver::Version) -> AnyElement {
    let (updater, version) = (updater.clone(), version.clone());
    button("update-skip", tr(language, Text::UpdateSkip))
        .ghost()
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.skip(version.clone(), cx)))
        .into_any_element()
}

fn close_offer(updater: &Entity<Updater>, language: Language, version: &semver::Version) -> AnyElement {
    let (updater, version) = (updater.clone(), version.clone());
    Button::new("update-dismiss")
        .xsmall()
        .ghost()
        .icon(IconName::Close)
        .tooltip(tr(language, Text::Dismiss))
        .accessibility_label(tr(language, Text::Dismiss))
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.dismiss_offer(version.clone(), cx)))
        .into_any_element()
}

fn close_problem(updater: &Entity<Updater>, language: Language) -> AnyElement {
    let updater = updater.clone();
    Button::new("update-problem-dismiss")
        .xsmall()
        .ghost()
        .icon(IconName::Close)
        .tooltip(tr(language, Text::Dismiss))
        .accessibility_label(tr(language, Text::Dismiss))
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.dismiss_problem(cx)))
        .into_any_element()
}

pub(crate) fn cancel(updater: &Entity<Updater>, language: Language) -> AnyElement {
    let updater = updater.clone();
    button("update-cancel", tr(language, Text::UpdateCancel))
        .ghost()
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.cancel_download(cx)))
        .into_any_element()
}

fn restart(updater: &Entity<Updater>, language: Language) -> AnyElement {
    let updater = updater.clone();
    button("update-restart", tr(language, Text::UpdateRestartNow))
        .primary()
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.restart_now(cx)))
        .into_any_element()
}
