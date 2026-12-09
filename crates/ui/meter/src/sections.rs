/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/09 22:02:19.394133
*/

//! The blocks of the usage screen, each drawn from data it is handed. The current session is the
//! page's one large figure, an arc gauge like the app icon's; everything else sits in quiet panels.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div};
use session::Clock;
use settings::Language;
use ui::{Text, format_clock, format_countdown, format_percent, reset_line, tr, tr_with};
use usage::{Account, Limit};

use crate::bar;
use crate::gauge::{self, GaugeColors, Inside};
use crate::{bar_level, words};

/// A group of the page: the shared panel.
pub fn group(cx: &App) -> Div {
    ui::panel(cx)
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
        .bg(theme.accent)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.accent_foreground)
        .child(text)
}

/// The current session: an arc gauge with its share inside, and the time left beside it.
pub fn hero(language: Language, limit: &Limit, clock: Clock, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let colors = GaugeColors { track: theme.muted, fill: bar::fill(bar_level(limit.percent, limit.severity), cx) };
    let inside = Inside {
        figure: div()
            .text_2xl()
            .font_weight(FontWeight::SEMIBOLD)
            .child(format_percent(language, limit.percent))
            .into_any_element(),
        caption: div()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(tr(language, Text::UsedWord))
            .into_any_element(),
    };
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(gauge::render(limit.percent, colors, GAUGE_SIZE, inside))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .min_w_0()
                .child(
                    div().text_sm().font_weight(FontWeight::SEMIBOLD).child(words::limit_label(language, &limit.kind)),
                )
                .children(limit.resets_at.map(|at| time_left(language, at, clock, cx))),
        )
        .into_any_element()
}

const GAUGE_SIZE: f32 = 128.;

/// "Resets in" over the countdown, and the wall-clock time under it.
fn time_left(language: Language, at: DateTime<Utc>, clock: Clock, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let Some(countdown) = format_countdown(language, clock.now(), at) else {
        return div().text_xs().text_color(muted).child(tr(language, Text::ResetsSoon)).into_any_element();
    };
    div()
        .flex()
        .flex_col()
        .child(div().text_xs().text_color(muted).child(tr(language, Text::ResetsInLabel)))
        .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(countdown))
        .child(div().text_xs().text_color(muted).child(tr_with(
            language,
            Text::ResetsAt,
            &[&format_clock(clock.local(at))],
        )))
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
        .child(bar::render(limit.percent, bar_level(limit.percent, limit.severity), cx))
        .children(limit.resets_at.map(|at| div().text_xs().text_color(muted).child(reset_line(language, now, at))))
        .into_any_element()
}
