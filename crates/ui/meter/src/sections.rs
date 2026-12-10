/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/10 16:32:38.531372
*/

//! The blocks of the usage tab, each drawn from data it is handed: the account with its plan, the
//! nearest limit as one bar, and every limit as the same arc gauge, the app icon's, side by side.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use settings::Language;
use ui::{Text, format_percent, reset_line, tr, tr_with};
use usage::{Account, Limit, Plan};

use crate::bar;
use crate::gauge::{self, GaugeColors, Inside};
use crate::{bar_level, words};

/// How wide each limit's gauge is.
const GAUGE_SIZE: f32 = 96.;

/// A group of the page: the shared panel.
pub fn group(cx: &App) -> Div {
    ui::panel(cx)
}

/// The name over the email and organisation; the plan on the right, its name large and its
/// multiple under it.
pub fn account(language: Language, account: &Account, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let details = [account.email.clone(), words::organisation(account)].into_iter().flatten();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .children(
                    account.name.clone().map(|name| div().text_base().font_weight(FontWeight::SEMIBOLD).child(name)),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x_3()
                        .text_xs()
                        .text_color(muted)
                        .children(details.map(|line| div().child(line))),
                ),
        )
        .children(account.plan.as_ref().map(|plan| plan_mark(language, plan, cx)))
        .into_any_element()
}

/// The plan's name set large in the app's green, with the multiple small under it.
fn plan_mark(language: Language, plan: &Plan, cx: &App) -> Div {
    let theme = cx.theme();
    let (name, times) = words::plan_name(language, plan);
    div()
        .flex_none()
        .flex()
        .flex_col()
        .items_end()
        .child(div().text_xl().font_weight(FontWeight::BOLD).text_color(theme.success).child(name))
        .children(times.map(|times| div().text_xs().text_color(theme.muted_foreground).child(times)))
}

/// The limit that stops you first, as one bar: its name, when it starts again and its share
/// above it. Once it resets, the next refresh brings up whichever is then the fullest.
pub fn nearest(language: Language, limit: &Limit, now: DateTime<Utc>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let level = bar_level(limit.percent, limit.severity);
    let name = words::gauge_label(language, &limit.kind);
    let share = tr_with(language, Text::PercentUsed, &[&format_percent(language, limit.percent)]);
    let title = div()
        .flex()
        .items_baseline()
        .gap_2()
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(tr_with(language, Text::NearestLimit, &[&name])))
        .child(div().text_xs().text_color(theme.muted_foreground).child(when(language, limit, now)));
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .child(title)
                .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(share)),
        )
        .child(bar::render(limit.percent, level, cx))
        .into_any_element()
}

/// When `limit` starts again, or that it hasn't started.
fn when(language: Language, limit: &Limit, now: DateTime<Utc>) -> String {
    match limit.resets_at {
        Some(at) => reset_line(language, now, at),
        None => tr(language, Text::NotStarted).to_owned(),
    }
}

/// Every limit, drawn the same: the gauge with its share inside, its name, and when it resets.
pub fn limit(language: Language, limit: &Limit, now: DateTime<Utc>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let colors = GaugeColors { track: theme.muted, fill: bar::fill(bar_level(limit.percent, limit.severity), cx) };
    let inside = Inside {
        figure: div()
            .text_lg()
            .font_weight(FontWeight::SEMIBOLD)
            .child(format_percent(language, limit.percent))
            .into_any_element(),
        caption: div()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(tr(language, Text::UsedWord))
            .into_any_element(),
    };
    let when = when(language, limit, now);
    // Every tile takes an equal share of the row, so each gauge sits in the middle of its share
    // whatever the length of the text under it.
    // Each tile starts at the gauge's width and grows to share its row; the row wraps when full.
    div()
        .flex_grow(1.)
        .flex_basis(px(GAUGE_SIZE))
        .min_w(px(GAUGE_SIZE))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(gauge::render(limit.percent, colors, GAUGE_SIZE, inside))
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(words::gauge_label(language, &limit.kind)))
        .child(div().text_xs().text_color(theme.muted_foreground).child(when))
        .into_any_element()
}
