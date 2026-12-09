/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/09 17:54:24.481926
*/

//! The blocks of the usage screen, each drawn from data it is handed. The current session is the
//! page's one large figure; everything else is quiet rows.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div};
use settings::Language;
use ui::{Text, format_countdown, format_percent, reset_line, tr, tr_with};
use usage::{Account, Limit};

use crate::bar::{self, Thickness};
use crate::{bar_level, words};

/// A group of the page, set off from the one above by a rule.
pub fn group(cx: &App) -> Div {
    div().flex().flex_col().gap_2p5().pt_3().border_t_1().border_color(cx.theme().border)
}

/// Name with the plan beside it, then the email and organisation.
pub fn account(language: Language, account: &Account, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let plan = account.plan.as_ref().map(|plan| pill(words::plan_label(language, plan), cx));
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .children(
                    account.name.clone().map(|name| div().text_lg().font_weight(FontWeight::SEMIBOLD).child(name)),
                )
                .children(plan),
        )
        .children(account.email.clone().map(|email| div().text_xs().text_color(muted).child(email)))
        .children(account.organization.clone().map(|org| div().text_xs().text_color(muted).child(org)))
        .into_any_element()
}

fn pill(text: String, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex_none()
        .px_2()
        .py_0p5()
        .rounded_full()
        .bg(theme.secondary)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.secondary_foreground)
        .child(text)
}

/// The current session: its share large, a thick bar, and the countdown beside the label.
pub fn hero(language: Language, limit: &Limit, now: DateTime<Utc>, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let countdown = limit
        .resets_at
        .map(|at| match format_countdown(language, now, at) {
            Some(left) => tr_with(language, Text::ResetsIn, &[&left]),
            None => tr(language, Text::ResetsSoon).to_owned(),
        })
        .map(|line| div().text_xs().text_color(muted).child(line));
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(
            div()
                .flex()
                .justify_between()
                .items_baseline()
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(words::limit_label(language, &limit.kind)))
                .children(countdown),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap_1p5()
                .child(
                    div().text_3xl().font_weight(FontWeight::SEMIBOLD).child(format_percent(language, limit.percent)),
                )
                .child(div().pb_1().text_sm().text_color(muted).child(tr(language, Text::UsedWord))),
        )
        .child(bar::render(limit.percent, bar_level(limit.percent, limit.severity), Thickness::Thick, cx))
        .into_any_element()
}

/// Any other limit: label and share on one line, a thin bar, the reset under it.
pub fn limit(language: Language, limit: &Limit, now: DateTime<Utc>, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let used = tr_with(language, Text::PercentUsed, &[&format_percent(language, limit.percent)]);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .justify_between()
                .text_sm()
                .child(div().font_weight(FontWeight::MEDIUM).child(words::limit_label(language, &limit.kind)))
                .child(div().text_color(muted).child(used)),
        )
        .child(bar::render(limit.percent, bar_level(limit.percent, limit.severity), Thickness::Thin, cx))
        .children(limit.resets_at.map(|at| div().text_xs().text_color(muted).child(reset_line(language, now, at))))
        .into_any_element()
}
