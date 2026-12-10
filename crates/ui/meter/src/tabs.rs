/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 22:48:02.692516
+ Revised: 	2026/12/10 16:32:38.571937
*/

//! What each usage tab shows: the limits, the credits, the resets, or where the week went. A
//! tab with nothing to show says so instead of standing empty.

use gpui_kit::{AnyElement, App, IntoElement, ParentElement, Styled, div};
use session::Clock;
use settings::{Language, Page};
use ui::{Text, empty_state, side_by_side, tr};
use usage::{Account, UsageReport};

use crate::{extras, sections};

/// Narrowest a credits or API panel gets before the next one wraps under it.
const PANEL_BASIS: f32 = 200.;

/// What a usage tab is drawn from.
#[derive(Clone, Copy)]
pub struct Figures<'a> {
    pub language: Language,
    pub report: &'a UsageReport,
    pub account: Option<&'a Account>,
    pub clock: Clock,
}

/// The blocks of `page`, top to bottom.
pub fn content(page: Page, figures: Figures, cx: &App) -> Vec<AnyElement> {
    match page {
        Page::Credits => credits(figures, cx),
        Page::Resets => resets(figures, cx),
        Page::Activity => activity(figures, cx),
        Page::Meter | Page::Settings => usage(figures, cx),
    }
}

/// The account, then the nearest limit's bar (with two limits or more; one is its own gauge) over
/// every limit's gauge in one row that wraps when the window is narrow. A report with neither
/// limits nor an account says so.
fn usage(figures: Figures, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, account, clock } = figures;
    let gauges = report.limits.iter().map(|limit| sections::limit(language, limit, clock.now(), cx));
    let nearest = usage::nearest_limit(&report.limits)
        .filter(|_| report.limits.len() > 1)
        .map(|limit| sections::nearest(language, limit, clock.now(), cx));
    let row =
        div().flex().flex_col().gap_2().children(nearest).child(div().flex().flex_wrap().gap_2().children(gauges));
    let mut blocks: Vec<AnyElement> =
        account.map(|account| sections::account(language, account, cx)).into_iter().collect();
    if !report.limits.is_empty() {
        blocks.push(sections::group(cx).child(row).into_any_element());
    } else if account.is_none() {
        blocks.push(nothing(language, Text::NoLimits, cx));
    }
    blocks
}

/// Extra-usage credits and the linked API organisation, side by side.
fn credits(figures: Figures, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, account, clock } = figures;
    let api_org = account.and_then(|account| account.api_org.as_ref());
    let panels: Vec<AnyElement> = report
        .credits
        .as_ref()
        .map(|credits| extras::credits(language, credits, cx))
        .into_iter()
        .chain(api_org.map(|org| extras::api_org(language, org, clock, cx)))
        .collect();
    if panels.is_empty() {
        return vec![nothing(language, Text::NoCredits, cx)];
    }
    vec![side_by_side(panels, PANEL_BASIS)]
}

fn resets(figures: Figures, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, clock, .. } = figures;
    if report.resets.is_empty() {
        return vec![nothing(language, Text::NoResets, cx)];
    }
    vec![extras::resets(language, &report.resets, clock, cx)]
}

fn activity(figures: Figures, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, .. } = figures;
    if report.shares.is_empty() {
        return vec![nothing(language, Text::NoActivity, cx)];
    }
    vec![extras::breakdown(language, &report.shares, cx)]
}

fn nothing(language: Language, text: Text, cx: &App) -> AnyElement {
    empty_state(tr(language, text), cx).into_any_element()
}
