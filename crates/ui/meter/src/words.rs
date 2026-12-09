/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.538208
+ Revised: 	2026/12/09 17:26:03.959872
*/

//! What each limit, plan and problem is called on screen.

use settings::Language;
use ui::{Text, format_percent, tr, tr_with};
use usage::{Account, Credits, LimitKind, Plan, UsageError, UsageReport, UsageShare};

/// A surface of the weekly breakdown: product names stay as the service sends them; "other" is
/// translated.
pub fn share_label(language: Language, share: &UsageShare) -> String {
    if share.key == "other" { tr(language, Text::ShareOther).to_owned() } else { share.name.clone() }
}

pub fn limit_label(language: Language, kind: &LimitKind) -> String {
    match kind {
        LimitKind::Session => tr(language, Text::LimitSession).to_owned(),
        LimitKind::Weekly => tr(language, Text::LimitWeekly).to_owned(),
        LimitKind::WeeklyModel(model) => tr_with(language, Text::LimitWeeklyModel, &[model]),
        LimitKind::Other(name) => tr_with(language, Text::LimitOther, &[&name.replace('_', " ")]),
    }
}

pub fn plan_label(language: Language, plan: &Plan) -> String {
    match plan {
        Plan::Free => tr(language, Text::PlanFree).to_owned(),
        Plan::Pro => tr(language, Text::PlanPro).to_owned(),
        Plan::Max(None) => tr(language, Text::PlanMax).to_owned(),
        Plan::Max(Some(times)) => tr_with(language, Text::PlanMaxTimes, &[&times.to_string()]),
        Plan::Team => tr(language, Text::PlanTeam).to_owned(),
        Plan::Enterprise => tr(language, Text::PlanEnterprise).to_owned(),
        Plan::Other(name) => tr_with(language, Text::PlanOther, &[name]),
    }
}

/// `Max plan (5×) · Org name`, leaving out what the service didn't give.
pub fn account_line(language: Language, account: &Account) -> Option<String> {
    let parts: Vec<String> =
        [account.plan.as_ref().map(|plan| plan_label(language, plan)), account.organization.clone()]
            .into_iter()
            .flatten()
            .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

pub fn problem_text(language: Language, problem: &UsageError) -> String {
    match problem {
        UsageError::SignedOut => tr(language, Text::ProblemSignedOut).to_owned(),
        UsageError::SignInExpired => tr(language, Text::ProblemSignInExpired).to_owned(),
        UsageError::RateLimited => tr(language, Text::ProblemRateLimited).to_owned(),
        UsageError::Unreachable(detail) => tr_with(language, Text::ProblemUnreachable, &[detail]),
        UsageError::Unreadable(detail) => tr_with(language, Text::ProblemUnreadable, &[detail]),
    }
}

/// Whether credits are on, and if not why, in the user's words where the reason is known.
pub fn credits_state(language: Language, credits: &Credits) -> String {
    if credits.is_enabled {
        return tr(language, Text::CreditsOn).to_owned();
    }
    match credits.disabled_reason.as_deref() {
        Some("out_of_credits") => {
            tr_with(language, Text::CreditsOffReason, &[tr(language, Text::CreditsReasonOutOfCredits)])
        }
        Some(other) => tr_with(language, Text::CreditsOffReason, &[&other.replace('_', " ")]),
        None => tr(language, Text::CreditsOff).to_owned(),
    }
}

/// The tray tooltip: `claudemeter — Session 25 % · Week 45 %`, or the name alone before figures arrive.
pub fn tray_summary(language: Language, report: Option<&UsageReport>) -> String {
    let name = tr(language, Text::AppName);
    let Some(report) = report else { return name.to_owned() };
    let figure = |wanted: LimitKind| {
        report
            .limits
            .iter()
            .find(|limit| limit.kind == wanted)
            .map(|limit| format_percent(language, limit.percent))
            .unwrap_or_else(|| "–".to_owned())
    };
    let summary = tr_with(language, Text::TraySummary, &[&figure(LimitKind::Session), &figure(LimitKind::Weekly)]);
    format!("{name} — {summary}")
}

#[cfg(test)]
mod tests {
    use usage::{Limit, Money, Severity};

    use super::*;

    const EN: Language = Language::English;

    fn limit(kind: LimitKind, percent: f64) -> Limit {
        Limit { kind, percent, resets_at: None, severity: Severity::Normal }
    }

    #[test]
    fn only_the_other_share_is_translated() {
        let share =
            |key: &str, name: &str| UsageShare { key: key.to_owned(), name: name.to_owned(), percent_of_limit: 1. };
        assert_eq!(share_label(Language::Spanish, &share("other", "Other")), "Otros");
        assert_eq!(share_label(Language::Spanish, &share("claude_code", "Claude Code")), "Claude Code");
        assert_eq!(share_label(EN, &share("", "Cowork")), "Cowork");
    }

    #[test]
    fn every_limit_kind_has_a_label() {
        assert_eq!(limit_label(EN, &LimitKind::Session), "Current session");
        assert_eq!(limit_label(EN, &LimitKind::WeeklyModel("Fable".to_owned())), "This week (Fable)");
        assert_eq!(limit_label(EN, &LimitKind::Other("monthly_tokens".to_owned())), "Limit: monthly tokens");
        assert_eq!(limit_label(Language::Spanish, &LimitKind::Weekly), "Esta semana (todos los modelos)");
    }

    #[test]
    fn the_account_line_leaves_out_what_is_missing() {
        let account =
            Account { plan: Some(Plan::Max(Some(5))), organization: Some("Org".to_owned()), ..Account::default() };
        assert_eq!(account_line(EN, &account).unwrap(), "Max plan (5×) · Org");
        assert_eq!(account_line(EN, &Account { organization: None, ..account }).unwrap(), "Max plan (5×)");
        assert_eq!(account_line(EN, &Account::default()), None);
    }

    #[test]
    fn credits_say_why_they_are_off() {
        let euros = |minor| Money { minor, currency: "EUR".to_owned(), exponent: 2 };
        let mut credits = Credits {
            is_enabled: false,
            monthly_limit: Some(euros(1700)),
            used: euros(0),
            disabled_reason: Some("out_of_credits".to_owned()),
        };
        assert_eq!(credits_state(EN, &credits), "Off (no credits left)");
        credits.disabled_reason = Some("spend_cap".to_owned());
        assert_eq!(credits_state(EN, &credits), "Off (spend cap)");
        credits.is_enabled = true;
        assert_eq!(credits_state(EN, &credits), "On: used when you reach a plan limit");
    }

    #[test]
    fn every_problem_tells_what_to_do() {
        for problem in [UsageError::SignedOut, UsageError::SignInExpired, UsageError::RateLimited] {
            assert!(problem_text(EN, &problem).ends_with('.'), "{problem:?}");
        }
        assert!(problem_text(EN, &UsageError::Unreachable("the request timed out".to_owned())).contains("timed out"));
    }

    #[test]
    fn the_tray_sums_up_session_and_week() {
        let report = UsageReport {
            limits: vec![limit(LimitKind::Session, 24.7), limit(LimitKind::Weekly, 44.1)],
            ..UsageReport::default()
        };
        assert_eq!(tray_summary(EN, Some(&report)), "claudemeter — Session 24.7 % · Week 44.1 %");
        assert_eq!(tray_summary(EN, Some(&UsageReport::default())), "claudemeter — Session – · Week –");
        assert_eq!(tray_summary(EN, None), "claudemeter");
    }
}
