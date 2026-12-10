/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.490448
+ Revised: 	2026/12/10 12:43:18.076426
*/

//! The usage tabs' entity: observes the session, and redraws every half minute so the countdowns
//! move. It exists only while the window is open, so nothing ticks while hidden.

use std::time::Duration;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Disableable, IconName, Sizable};
use gpui_kit::{
    AnyElement, App, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Task, Window, div,
};
use session::Session;
use settings::{Language, Page};
use ui::{Text, empty_state, format_clock, tr, tr_with};
use usage::UsageError;

use crate::tabs::{self, Figures};
use crate::words;

/// How often the countdowns are redrawn; they show minutes, so this is plenty.
const TICK: Duration = Duration::from_secs(30);

/// The usage tabs' screen: the figures, the problem in place of them, and the refresh footer.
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
        let is_waiting = session.is_waiting_out_a_refusal();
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
                    .disabled(is_refreshing || is_waiting)
                    .on_click(move |_, _, cx| session.update(cx, |session, cx| session.refresh_now(cx))),
            )
            .into_any_element()
    }

    /// The usage problem (with the time of the figures kept) and the account problem, each in place.
    fn problems(&self, language: Language, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let session = self.session.read(cx);
        let meter = session.meter();
        let older =
            meter.updated_at.map(|at| tr_with(language, Text::ShowingOlder, &[&format_clock(session.local(at))]));
        let usage = meter.problem.as_ref().map(|problem| problem_block(language, problem, older, cx));
        let account = meter.account_problem.as_ref().map(|problem| problem_block(language, problem, None, cx));
        usage.into_iter().chain(account).collect()
    }

    fn figures(&self, language: Language, page: Page, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let session = self.session.read(cx);
        let meter = session.meter();
        let Some(report) = meter.report.as_ref() else { return Vec::new() };
        let figures = Figures { language, report, account: meter.account.as_ref(), clock: session.clock() };
        tabs::content(page, figures, cx)
    }
}

/// A bordered box in the danger colour saying what went wrong, and when the shown figures are from.
fn problem_block(language: Language, problem: &UsageError, older: Option<String>, cx: &App) -> AnyElement {
    div()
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
        .into_any_element()
}

impl Render for MeterView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let language = session.language();
        let meter = session.meter();
        let page = session.settings().shown_page();
        let is_empty = meter.report.is_none() && meter.problem.is_none();
        let waiting = is_empty.then(|| empty_state(tr(language, Text::WaitingForFirst), cx).into_any_element());
        let problems = self.problems(language, cx);
        let figures = self.figures(language, page, cx);
        let footer = self.footer(language, cx);
        let figures = div().flex().flex_col().gap_2().p_2().children(problems).children(waiting).children(figures);
        // The footer stays in sight below the scrolling figures.
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().id("meter").flex_1().min_h_0().overflow_y_scroll().child(figures))
            .child(div().px_3().py_1().border_t_1().border_color(cx.theme().border).child(footer))
    }
}
