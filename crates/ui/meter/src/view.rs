/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.490448
+ Revised: 	2026/12/09 17:54:24.556981
*/

//! The usage screen's entity: observes the session, and redraws every half minute so the
//! countdowns move. It exists only while the window is open, so nothing ticks while hidden.

use std::time::Duration;

use chrono::{DateTime, Utc};
use gpui_kit::App;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Disableable, IconName, Sizable};
use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Subscription, Task, Window, div,
};
use session::Session;
use settings::Language;
use ui::{Text, empty_state, format_clock, tr, tr_with};
use usage::{Limit, LimitKind};

use crate::{extras, sections, words};

/// How often the countdowns are redrawn; they show minutes, so this is plenty.
const TICK: Duration = Duration::from_secs(30);

pub struct MeterView {
    session: Entity<Session>,
    _tick: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl MeterView {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let tick = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(TICK).await;
            while view.update(cx, |_, cx| cx.notify()).is_ok() {
                cx.background_executor().timer(TICK).await;
            }
        });
        let subscriptions = vec![cx.observe(&session, |_, _, cx| cx.notify())];
        Self { session, _tick: tick, _subscriptions: subscriptions }
    }

    fn footer(&self, language: Language, cx: &mut Context<Self>) -> AnyElement {
        let session = self.session.read(cx);
        let meter = session.meter();
        let is_refreshing = meter.is_refreshing;
        let updated =
            meter.updated_at.map(|at| tr_with(language, Text::UpdatedAt, &[&format_clock(session.local(at))]));
        let session = self.session.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(div().children(updated))
            .child(
                Button::new("refresh")
                    .xsmall()
                    .ghost()
                    .icon(IconName::RefreshCw)
                    .label(tr(language, if is_refreshing { Text::Refreshing } else { Text::RefreshNow }))
                    .disabled(is_refreshing)
                    .on_click(move |_, _, cx| session.update(cx, |session, cx| session.refresh_now(cx))),
            )
            .into_any_element()
    }

    fn problem(&self, language: Language, cx: &mut Context<Self>) -> Option<AnyElement> {
        let session = self.session.read(cx);
        let meter = session.meter();
        let problem = meter.problem.as_ref()?;
        let older =
            meter.updated_at.map(|at| tr_with(language, Text::ShowingOlder, &[&format_clock(session.local(at))]));
        Some(
            div()
                .id("usage-problem")
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .rounded_md()
                .border_1()
                .border_color(cx.theme().danger)
                .text_xs()
                .text_color(cx.theme().danger)
                .child(words::problem_text(language, problem))
                .children(older)
                .into_any_element(),
        )
    }

    fn figures(&self, language: Language, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let session = self.session.read(cx);
        let (meter, show_breakdown) = (session.meter(), session.settings().meter.show_breakdown);
        let Some(report) = meter.report.as_ref() else { return Vec::new() };
        let clock = session.clock();
        let api_org = meter.account.as_ref().and_then(|account| account.api_org.as_ref());
        let mut blocks = limits(language, &report.limits, session.now(), cx);
        blocks.extend(report.credits.as_ref().map(|credits| extras::credits(language, credits, cx)));
        if !report.resets.is_empty() {
            blocks.push(extras::resets(language, &report.resets, clock, cx));
        }
        blocks.extend(api_org.map(|org| extras::api_org(language, org, clock, cx)));
        if show_breakdown && !report.shares.is_empty() {
            blocks.push(extras::breakdown(language, &report.shares, cx));
        }
        blocks
    }
}

/// The session large on its own, then the other limits as one group.
fn limits(language: Language, limits: &[Limit], now: DateTime<Utc>, cx: &App) -> Vec<AnyElement> {
    let hero = limits.iter().position(|limit| limit.kind == LimitKind::Session);
    let rows = limits
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != hero)
        .map(|(_, limit)| sections::limit(language, limit, now, cx))
        .collect::<Vec<_>>();
    let mut blocks: Vec<AnyElement> =
        hero.map(|index| sections::hero(language, &limits[index], now, cx)).into_iter().collect();
    if !rows.is_empty() {
        blocks.push(sections::group(cx).gap_3().children(rows).into_any_element());
    }
    blocks
}

impl Render for MeterView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let language = session.language();
        let meter = session.meter();
        let account = meter.account.as_ref().map(|account| sections::account(language, account, cx));
        let is_empty = meter.report.is_none() && meter.problem.is_none();
        let waiting = is_empty.then(|| empty_state(tr(language, Text::WaitingForFirst), cx).into_any_element());
        let problem = self.problem(language, cx);
        let figures = self.figures(language, cx);
        let footer = self.footer(language, cx);
        let figures = div()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .children(account)
            .children(problem)
            .children(waiting)
            .children(figures);
        // The footer stays in sight below the scrolling figures.
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().id("meter").flex_1().min_h_0().overflow_y_scroll().child(figures))
            .child(div().px_4().py_2().border_t_1().border_color(cx.theme().border).child(footer))
    }
}
