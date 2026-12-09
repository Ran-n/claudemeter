/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.823169
+ Revised: 	2026/12/09 17:10:29.823169
*/

//! The latest usage and the timer that asks for the next. A refresh runs off the UI thread;
//! the account is asked once and again only after a failure, since it rarely changes.

use chrono::{DateTime, Utc};
use gpui_kit::{AppContext, Context};
use usage::{Account, UsageError, UsageReport};

use crate::Session;

const LOG: &str = "claudemeter::meter";

/// What the meter shows: the last figures that arrived, and the last problem if the latest
/// refresh failed (the old figures stay, marked by their time).
#[derive(Debug, Clone, Default)]
pub struct MeterState {
    pub report: Option<UsageReport>,
    pub account: Option<Account>,
    pub problem: Option<UsageError>,
    /// When the shown figures arrived.
    pub updated_at: Option<DateTime<Utc>>,
    pub is_refreshing: bool,
    /// Refreshes finished since start, failed ones included.
    pub refreshes: u64,
    /// Refusals in a row from a service asking to slow down, for the back-off.
    pub refusals_in_a_row: u32,
}

/// One refresh's results, carried back to the UI thread.
struct Fetched {
    report: Result<UsageReport, UsageError>,
    account: Option<Result<Account, UsageError>>,
}

impl Session {
    pub fn meter(&self) -> &MeterState {
        &self.meter
    }

    /// Asks for usage now, unless a refresh is already under way; the timer restarts after it.
    pub fn refresh_now(&mut self, cx: &mut Context<Self>) {
        if self.meter.is_refreshing {
            return;
        }
        self.meter.is_refreshing = true;
        self.refresh_timer = None;
        cx.notify();
        let source = self.services.usage.clone();
        let needs_account = self.meter.account.is_none();
        let task = cx.spawn(async move |this, cx| {
            let fetched = cx
                .background_spawn(async move {
                    let report = source.usage();
                    let account = (needs_account && report.is_ok()).then(|| source.account());
                    Fetched { report, account }
                })
                .await;
            if this.update(cx, |session, cx| session.finish_refresh(fetched, cx)).is_err() {
                tracing::debug!(target: LOG, "session closed before the usage arrived");
            }
        });
        self.keep(task);
    }

    fn finish_refresh(&mut self, fetched: Fetched, cx: &mut Context<Self>) {
        self.meter.is_refreshing = false;
        self.meter.refreshes += 1;
        match fetched.report {
            Ok(report) => {
                tracing::info!(target: LOG, limits = report.limits.len(), "usage updated");
                self.meter.report = Some(report);
                self.meter.updated_at = Some(self.now());
                self.meter.problem = None;
                self.meter.refusals_in_a_row = 0;
            }
            Err(error) => {
                tracing::warn!(target: LOG, %error, "usage not updated");
                let is_refusal = error == UsageError::RateLimited;
                self.meter.refusals_in_a_row = if is_refusal { self.meter.refusals_in_a_row + 1 } else { 0 };
                self.meter.problem = Some(error);
            }
        }
        match fetched.account {
            Some(Ok(account)) => self.meter.account = Some(account),
            Some(Err(error)) => tracing::warn!(target: LOG, %error, "account not read; asked again next time"),
            None => {}
        }
        self.schedule_refresh(cx);
        cx.notify();
    }

    /// Sets the next automatic refresh from the chosen interval and the back-off.
    pub(crate) fn schedule_refresh(&mut self, cx: &mut Context<Self>) {
        if self.meter.is_refreshing {
            return;
        }
        let wait = usage::next_refresh_in(
            self.settings.meter.refresh_minutes,
            self.meter.problem.as_ref(),
            self.meter.refusals_in_a_row,
        );
        tracing::debug!(target: LOG, seconds = wait.as_secs(), "next refresh scheduled");
        self.refresh_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            if this.update(cx, |session, cx| session.refresh_now(cx)).is_err() {
                tracing::debug!(target: LOG, "session closed before its refresh");
            }
        }));
    }

    /// Stops the timer; called when quitting.
    pub fn stop(&mut self) {
        self.refresh_timer = None;
        self.background.clear();
    }
}
