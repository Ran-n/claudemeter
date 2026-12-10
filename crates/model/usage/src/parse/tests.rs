/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.541945
+ Revised: 	2026/12/10 12:43:17.881325
*/

use chrono::TimeZone;

use super::*;

const USAGE: &[u8] = include_bytes!("../../tests/fixtures/usage.json");
const PROFILE: &[u8] = include_bytes!("../../tests/fixtures/profile.json");
const ACCOUNT: &[u8] = include_bytes!("../../tests/fixtures/account.json");

fn euros(minor: i64) -> Money {
    Money { minor, currency: "EUR".to_owned(), exponent: 2 }
}

#[test]
fn a_real_answer_gives_session_weekly_and_the_model_limit() {
    let report = parse_usage(USAGE).unwrap();
    let kinds: Vec<_> = report.limits.iter().map(|limit| limit.kind.clone()).collect();
    assert_eq!(kinds, [LimitKind::Session, LimitKind::Weekly, LimitKind::WeeklyModel("Fable".to_owned())]);
    assert_eq!(report.limits[0].percent, 24.7);
    assert_eq!(report.limits[1].percent, 44.1);
    let session_reset = Utc.with_ymd_and_hms(2026, 12, 9, 17, 0, 0).unwrap();
    assert_eq!(report.limits[0].resets_at.map(|at| at.timestamp()), Some(session_reset.timestamp()));
}

#[test]
fn credits_come_in_minor_units_with_their_reason() {
    let credits = parse_usage(USAGE).unwrap().credits.unwrap();
    assert_eq!(credits.monthly_limit, Some(euros(1700)));
    assert_eq!(credits.used, euros(0));
    assert!(!credits.is_enabled);
    assert_eq!(credits.disabled_reason.as_deref(), Some("out_of_credits"));
}

#[test]
fn the_weekly_breakdown_names_each_surface() {
    let shares = parse_usage(USAGE).unwrap().shares;
    assert_eq!(shares.len(), 4);
    assert_eq!((shares[0].name.as_str(), shares[0].percent_of_limit), ("Claude Code", 43.));
    assert_eq!((shares[3].key.as_str(), shares[3].name.as_str()), ("other", "Other"));
}

#[test]
fn without_a_limits_list_the_older_fields_are_used() {
    let json = br#"{"five_hour":{"utilization":12,"resets_at":"2026-12-09T17:00:00Z"},"seven_day":{"utilization_precise":3.5}}"#;
    let report = parse_usage(json).unwrap();
    assert_eq!(report.limits.len(), 2);
    assert_eq!((report.limits[0].kind.clone(), report.limits[0].percent), (LimitKind::Session, 12.));
    assert_eq!((report.limits[1].percent, report.limits[1].resets_at), (3.5, None));
}

#[test]
fn an_unknown_limit_keeps_its_own_name() {
    let json = br#"{"limits":[{"kind":"monthly_tokens","percent":7,"severity":"warning"}]}"#;
    let limit = &parse_usage(json).unwrap().limits[0];
    assert_eq!(limit.kind, LimitKind::Other("monthly_tokens".to_owned()));
    assert_eq!((limit.percent, limit.severity), (7., Severity::Warning));
}

#[test]
fn nulls_and_missing_fields_cost_only_that_figure() {
    let json = br#"{"limits":[{"kind":"session","percent":null},{"kind":null},{"kind":"weekly_all","percent":5}],"spend":null,"extra_usage":null,"seven_day_breakdown":null}"#;
    let report = parse_usage(json).unwrap();
    assert_eq!(report.limits.len(), 1);
    assert_eq!(report.limits[0].kind, LimitKind::Weekly);
    assert_eq!((report.credits, report.shares.len()), (None, 0));
}

#[test]
fn older_extra_usage_fields_still_give_credits() {
    let json = br#"{"limits":[],"extra_usage":{"is_enabled":true,"monthly_limit":5000,"used_credits":1234.0,"currency":"USD","decimal_places":2}}"#;
    let credits = parse_usage(json).unwrap().credits.unwrap();
    let dollars = |minor| Money { minor, currency: "USD".to_owned(), exponent: 2 };
    assert_eq!((credits.monthly_limit, credits.used, credits.is_enabled), (Some(dollars(5000)), dollars(1234), true));
}

#[test]
fn anything_but_a_json_object_is_unreadable() {
    assert!(matches!(parse_usage(b"<html>"), Err(UsageError::Unreadable(_))));
    assert!(matches!(parse_usage(b"[1,2]"), Err(UsageError::Unreadable(_))));
    assert!(matches!(parse_profile(b""), Err(UsageError::Unreadable(_))));
}

#[test]
fn the_profile_gives_name_organization_and_plan() {
    let account = parse_profile(PROFILE).unwrap();
    assert_eq!(account.name.as_deref(), Some("Ada"));
    assert_eq!(account.email.as_deref(), Some("ada@example.com"));
    assert_eq!(account.organization.as_deref(), Some("Ada's Organization"));
    assert_eq!(account.plan, Some(Plan::Max(Some(5))));
}

#[test]
fn a_profile_without_a_display_name_uses_the_full_name() {
    let account = parse_profile(br#"{"account":{"full_name":"Ada Example","display_name":" "}}"#).unwrap();
    assert_eq!((account.name.as_deref(), account.plan), (Some("Ada Example"), None));
}

#[test]
fn reset_grants_count_what_is_left() {
    let resets = parse_usage(USAGE).unwrap().resets;
    assert_eq!(resets.len(), 3);
    assert_eq!((resets[0].left, resets[0].total, resets[0].usable_now), (0, 1, false));
    assert_eq!((resets[1].left, resets[1].usable_now), (1, true));
    assert_eq!(resets[1].ends_at, Some(Utc.with_ymd_and_hms(2027, 3, 9, 7, 59, 0).unwrap()));
    assert_eq!(crate::resets_left(&resets), 2);
}

#[test]
fn no_reset_field_means_no_resets() {
    assert!(parse_usage(br#"{"limits":[],"cedar_ember":{"eligible":false,"grants":[]}}"#).unwrap().resets.is_empty());
    assert!(parse_usage(br#"{"limits":[],"cedar_ember":{"grants":[{"resets_left":1}]}}"#).unwrap().resets.is_empty());
}

#[test]
fn the_linked_org_is_the_api_only_membership() {
    let org = parse_linked_org(ACCOUNT).unwrap().unwrap();
    assert_eq!(org.name, "Ada's Individual Org");
    assert_eq!(org.linked_at.map(|at| at.date_naive().to_string()).as_deref(), Some("2026-12-08"));
    assert_eq!(
        parse_linked_org(br#"{"memberships":[{"organization":{"name":"X","capabilities":["chat","api"]}}]}"#),
        Ok(None)
    );
    assert_eq!(parse_linked_org(br#"{}"#), Ok(None));
}

#[test]
fn only_a_plain_id_is_kept_for_the_balance_request() {
    assert_eq!(
        parse_linked_org(ACCOUNT).unwrap().unwrap().uuid.as_deref(),
        Some("00000000-0000-4000-8000-000000000002")
    );
    let odd = br#"{"memberships":[{"organization":{"uuid":"../../x?y=000000000000000000000000000","name":"X","capabilities":["api"]}}]}"#;
    let org = parse_linked_org(odd).unwrap().unwrap();
    assert_eq!((org.name.as_str(), org.uuid), ("X", None));
}

#[test]
fn the_prepaid_balance_is_read_in_minor_units() {
    let balance = parse_prepaid_balance(include_bytes!("../../tests/fixtures/prepaid.json")).unwrap().unwrap();
    assert_eq!(balance, Money { minor: 10000, currency: "USD".to_owned(), exponent: 2 });
    assert_eq!(parse_prepaid_balance(br#"{"balance":null}"#), Ok(None));
    assert!(parse_prepaid_balance(b"not json").is_err());
}

#[test]
fn a_currency_exponent_above_18_is_refused() {
    let json = br#"{"balance":{"money":{"amount_minor":1,"currency":"USD","exponent":19}}}"#;
    assert_eq!(parse_prepaid_balance(json).unwrap(), None);
}

#[test]
fn a_currency_exponent_of_18_is_kept() {
    let json = br#"{"balance":{"money":{"amount_minor":1,"currency":"USD","exponent":18}}}"#;
    assert_eq!(parse_prepaid_balance(json).unwrap().map(|money| money.exponent), Some(18));
}

#[test]
fn a_missing_extra_usage_amount_means_unknown_credits_not_zero() {
    let json = br#"{"limits":[],"extra_usage":{"currency":"USD","is_enabled":true,"decimal_places":2}}"#;
    assert_eq!(parse_usage(json).unwrap().credits, None);
}

#[test]
fn an_answer_with_no_limits_field_is_unreadable_not_an_account_without_limits() {
    assert!(matches!(parse_usage(br#"{"extra_usage":null}"#), Err(UsageError::Unreadable(_))));
    assert!(parse_usage(br#"{"limits":[]}"#).unwrap().limits.is_empty());
    assert!(parse_usage(br#"{"five_hour":null}"#).unwrap().limits.is_empty());
}
