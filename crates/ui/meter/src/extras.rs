/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:49:23.053928
+ Revised: 	2026/12/10 08:01:56.185075
*/

//! The usage screen's groups below the limits: extra-usage credits, limit resets, the linked API
//! organisation, and where the week's usage went.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div};
use session::Clock;
use settings::Language;
use ui::{Text, format_date, format_money, format_percent, section_title, tr, tr_with};
use usage::{Credits, LinkedOrg, ResetGrant, UsageShare};

use crate::bar;
use crate::sections::group;
use crate::{bar_level, words};

/// Extra-usage credits: what was used this month, against the cap when there is one, and whether
/// they are on.
pub fn credits(language: Language, credits: &Credits, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let used = format_money(language, &credits.used);
    let amount = match &credits.monthly_limit {
        Some(limit) => tr_with(language, Text::CreditsUsed, &[&used, &format_money(language, limit)]),
        None => tr_with(language, Text::CreditsUsedNoCap, &[&used]),
    };
    let bar =
        credits.percent_used().map(|percent| bar::render(percent, bar_level(percent, usage::Severity::Normal), cx));
    group(cx)
        .child(section_title(tr(language, Text::CreditsTitle), cx))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_sm().child(amount))
                .children(bar)
                .child(div().text_xs().text_color(muted).child(words::credits_state(language, credits))),
        )
        .into_any_element()
}

/// Each grant: what it is, how many are left, and until when; used-up and expired grants stay,
/// dimmed.
pub fn resets(language: Language, grants: &[ResetGrant], clock: Clock, cx: &App) -> AnyElement {
    let rows = grants.iter().map(|grant| reset_row(language, grant, clock, cx));
    group(cx).child(section_title(tr(language, Text::ResetsTitle), cx)).children(rows).into_any_element()
}

/// Whether a grant still has resets to use. Used up and expired both read as spent, dimmed.
fn is_spent(grant: &ResetGrant, now: DateTime<Utc>) -> bool {
    grant.is_used_up() || grant.ends_at.is_some_and(|ends| ends <= now)
}

fn reset_row(language: Language, grant: &ResetGrant, clock: Clock, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let used_up = grant.is_used_up();
    let spent = is_spent(grant, clock.now());
    let (count, color) = if used_up {
        (tr(language, Text::ResetUsed).to_owned(), theme.muted_foreground)
    } else {
        let left = if grant.left == 1 {
            tr_with(language, Text::ResetsLeftOne, &[&grant.total.to_string()])
        } else {
            tr_with(language, Text::ResetsLeft, &[&grant.left.to_string(), &grant.total.to_string()])
        };
        (left, if spent { theme.muted_foreground } else { theme.foreground })
    };
    let until = (!used_up).then_some(grant.ends_at).flatten().map(|at| {
        let date = format_date(language, clock.local(at));
        if spent {
            tr_with(language, Text::ResetExpired, &[&date])
        } else {
            tr_with(language, Text::ResetUseBy, &[&date])
        }
    });
    let label_color = if spent { theme.muted_foreground } else { theme.foreground };
    div()
        .flex()
        .justify_between()
        .gap_3()
        .text_xs()
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(div().text_color(label_color).child(grant.label.clone()))
                .children(until.map(|line| div().text_color(theme.muted_foreground).child(line))),
        )
        .child(div().flex_none().font_weight(FontWeight::MEDIUM).text_color(color).child(count))
        .into_any_element()
}

/// The linked API (Console) organisation: its balance and since when it is linked.
pub fn api_org(language: Language, org: &LinkedOrg, clock: Clock, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let linked = org.linked_at.map(|at| tr_with(language, Text::ApiLinked, &[&format_date(language, clock.local(at))]));
    let balance =
        org.balance.as_ref().map(|money| tr_with(language, Text::ApiBalance, &[&format_money(language, money)]));
    group(cx)
        .child(section_title(tr(language, Text::ApiCreditsTitle), cx))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(div().text_sm().child(org.name.clone()))
                .children(balance.map(|line| div().text_sm().font_weight(FontWeight::MEDIUM).child(line)))
                .children(linked.map(|line| div().text_xs().text_color(muted).child(line))),
        )
        .into_any_element()
}

/// Where the week's usage went, one share per surface, each as a percentage of the limit.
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
    group(cx)
        .child(section_title(tr(language, Text::BreakdownTitle), cx))
        .child(div().flex().flex_col().gap_1().children(rows))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn grant(left: u32, ends_at: Option<DateTime<Utc>>) -> ResetGrant {
        ResetGrant { label: "Reset".to_owned(), left, total: 2, ends_at, usable_now: left > 0 }
    }

    fn at(day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, 12, 0, 0).unwrap()
    }

    #[test]
    fn a_grant_past_its_end_is_spent_even_with_resets_left() {
        assert!(is_spent(&grant(1, Some(at(9))), at(10)));
    }

    #[test]
    fn a_grant_before_its_end_is_not_spent() {
        assert!(!is_spent(&grant(1, Some(at(11))), at(10)));
    }

    #[test]
    fn a_grant_without_an_end_is_spent_only_when_used_up() {
        assert!(!is_spent(&grant(1, None), at(10)));
        assert!(is_spent(&grant(0, None), at(10)));
    }
}
