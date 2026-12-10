/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.538208
+ Revised: 	2026/12/10 12:43:18.123673
*/

//! What each limit, plan and problem is called on screen.

use settings::Language;
use ui::{Text, format_percent, http_reason, tr, tr_with};
use usage::{Account, Credits, LimitKind, Plan, UsageError, UsageReport, UsageShare};

/// A surface of the weekly breakdown: product names stay as the service sends them; "other" is
/// translated.
pub fn share_label(language: Language, share: &UsageShare) -> String {
    if share.key == "other" { tr(language, Text::ShareOther).to_owned() } else { share.name.clone() }
}

/// The organisation's name, unless it is only the default one named after the person
/// (`ada@example.com's Organization`), which says nothing the line doesn't already.
pub fn organisation(account: &Account) -> Option<String> {
    let organisation = account.organization.as_deref()?;
    let is_default = [account.email.as_deref(), account.name.as_deref()]
        .into_iter()
        .flatten()
        .any(|owner| organisation.eq_ignore_ascii_case(&format!("{owner}'s Organization")));
    (!is_default).then(|| organisation.to_owned())
}

/// The short name under a gauge, short enough for its width.
pub fn gauge_label(language: Language, kind: &LimitKind) -> String {
    match kind {
        LimitKind::Session => tr(language, Text::GaugeSession).to_owned(),
        LimitKind::Weekly => tr(language, Text::GaugeWeekly).to_owned(),
        LimitKind::WeeklyModel(model) => tr_with(language, Text::GaugeWeeklyModel, &[model]),
        LimitKind::Other(name) => name.replace('_', " "),
    }
}

/// The plan's own name (product names stay as they are), and its usage multiple when it has one.
pub fn plan_name(language: Language, plan: &Plan) -> (String, Option<String>) {
    let name = match plan {
        Plan::Free => tr(language, Text::PlanNameFree).to_owned(),
        Plan::Pro => "Pro".to_owned(),
        Plan::Max(_) => "Max".to_owned(),
        Plan::Team => "Team".to_owned(),
        Plan::Enterprise => "Enterprise".to_owned(),
        Plan::Other(name) => name.replace('_', " "),
    };
    let times = match plan {
        Plan::Max(Some(times)) => Some(tr_with(language, Text::PlanTimes, &[&times.to_string()])),
        _ => None,
    };
    (name, times)
}

/// What a usage problem says and what to do about it, in the language.
pub fn problem_text(language: Language, problem: &UsageError) -> String {
    match problem {
        UsageError::SignedOut => tr(language, Text::ProblemSignedOut).to_owned(),
        UsageError::SignInExpired => tr(language, Text::ProblemSignInExpired).to_owned(),
        UsageError::SignInRefused => tr(language, Text::ProblemSignInRefused).to_owned(),
        UsageError::RateLimited => tr(language, Text::ProblemRateLimited).to_owned(),
        UsageError::Unreachable(error) => tr_with(language, Text::ProblemUnreachable, &[&http_reason(language, error)]),
        UsageError::Unreadable(_) => tr(language, Text::ProblemUnreadable).to_owned(),
        UsageError::SignInUnreadable(_) => tr(language, Text::ProblemSignInUnreadable).to_owned(),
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
        // A reason this version has no words for: the service's code would be English in every
        // language, so it says only "off" and leaves the code to the log.
        Some(other) => {
            tracing::info!(target: "claudemeter::meter", reason = other, "credits are off for a reason with no words yet");
            tr(language, Text::CreditsOff).to_owned()
        }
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
    fn a_default_organisation_name_is_left_out() {
        let account = |organization: &str| Account {
            name: Some("Ada".to_owned()),
            email: Some("ada@example.com".to_owned()),
            organization: Some(organization.to_owned()),
            ..Account::default()
        };
        assert_eq!(organisation(&account("ada@example.com's Organization")), None);
        assert_eq!(organisation(&account("Ada's organization")), None);
        assert_eq!(organisation(&account("Breren")).as_deref(), Some("Breren"));
        assert_eq!(organisation(&Account::default()), None);
    }

    #[test]
    fn gauges_have_short_labels() {
        assert_eq!(gauge_label(EN, &LimitKind::Session), "Session");
        assert_eq!(gauge_label(EN, &LimitKind::WeeklyModel("Fable".to_owned())), "Fable week");
        assert_eq!(gauge_label(Language::Spanish, &LimitKind::WeeklyModel("Fable".to_owned())), "Semana Fable");
        assert_eq!(gauge_label(EN, &LimitKind::Other("monthly_tokens".to_owned())), "monthly tokens");
    }

    #[test]
    fn the_plan_shows_its_name_and_multiple_apart() {
        assert_eq!(plan_name(EN, &Plan::Max(Some(5))), ("Max".to_owned(), Some("5× usage".to_owned())));
        assert_eq!(plan_name(Language::Spanish, &Plan::Max(Some(20))).1.as_deref(), Some("20× de uso"));
        assert_eq!(plan_name(EN, &Plan::Max(None)), ("Max".to_owned(), None));
        assert_eq!(plan_name(Language::Spanish, &Plan::Free).0, "Gratuito");
        assert_eq!(plan_name(EN, &Plan::Other("edu_plus".to_owned())).0, "edu plus");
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
        // A reason with no words yet says only "off", in every language.
        assert_eq!(credits_state(EN, &credits), tr(EN, Text::CreditsOff));
        assert_eq!(credits_state(Language::Spanish, &credits), tr(Language::Spanish, Text::CreditsOff));
        credits.is_enabled = true;
        assert_eq!(credits_state(EN, &credits), "On: used when you reach a plan limit");
    }

    #[test]
    fn every_problem_tells_what_to_do() {
        for problem in
            [UsageError::SignedOut, UsageError::SignInExpired, UsageError::SignInRefused, UsageError::RateLimited]
        {
            assert!(problem_text(EN, &problem).ends_with('.'), "{problem:?}");
        }
        assert!(problem_text(EN, &UsageError::Unreachable(network::HttpError::Timeout)).contains("timed out"));
    }

    #[test]
    fn the_tray_sums_up_session_and_week() {
        let report = UsageReport {
            limits: vec![limit(LimitKind::Session, 24.7), limit(LimitKind::Weekly, 44.1)],
            ..UsageReport::default()
        };
        assert_eq!(tray_summary(EN, Some(&report)), "claudemeter — Session 24.7% · Week 44.1%");
        assert_eq!(tray_summary(EN, Some(&UsageReport::default())), "claudemeter — Session – · Week –");
        assert_eq!(tray_summary(EN, None), "claudemeter");
    }
}
