/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/09 17:26:03.991617
*/

//! The blocks of the usage screen, each drawn from data it is handed.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, IntoElement, ParentElement, Styled, div};
use settings::Language;
use ui::{Text, format_money, format_percent, reset_line, section_title, tr, tr_with};
use usage::{Account, Credits, Limit, UsageShare};

use crate::{bar, bar_level, words};

pub fn account(language: Language, account: &Account, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .children(account.name.clone().map(|name| div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(name)))
        .children(account.email.clone().map(|email| div().text_xs().text_color(muted).child(email)))
        .children(words::account_line(language, account).map(|line| div().text_xs().text_color(muted).child(line)))
        .into_any_element()
}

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
                .child(div().font_weight(gpui_kit::FontWeight::MEDIUM).child(words::limit_label(language, &limit.kind)))
                .child(used),
        )
        .child(bar::render(limit.percent, bar_level(limit.percent, limit.severity), cx))
        .children(limit.resets_at.map(|at| div().text_xs().text_color(muted).child(reset_line(language, now, at))))
        .into_any_element()
}

pub fn credits(language: Language, credits: &Credits, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let used = format_money(language, &credits.used);
    let amount = match &credits.monthly_limit {
        Some(limit) => tr_with(language, Text::CreditsUsed, &[&used, &format_money(language, limit)]),
        None => tr_with(language, Text::CreditsUsedNoCap, &[&used]),
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(section_title(tr(language, Text::CreditsTitle), cx))
        .child(div().text_sm().child(amount))
        .children(
            credits.percent_used().map(|percent| bar::render(percent, bar_level(percent, usage::Severity::Normal), cx)),
        )
        .child(div().text_xs().text_color(muted).child(words::credits_state(language, credits)))
        .into_any_element()
}

pub fn breakdown(language: Language, shares: &[UsageShare], cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let rows = shares.iter().map(|share| {
        div()
            .flex()
            .justify_between()
            .text_xs()
            .child(words::share_label(language, share))
            .child(div().text_color(muted).child(format_percent(language, share.percent_of_limit)))
    });
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(section_title(tr(language, Text::BreakdownTitle), cx))
        .children(rows)
        .into_any_element()
}
