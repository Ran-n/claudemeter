/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.581684
+ Revised: 	2026/12/09 23:23:53.225742
*/

//! Reads the service's JSON field by field, so a missing, null or renamed field costs only that
//! figure. Uses `limits[]` first (its entries name themselves, so new limits show without a
//! release) and falls back to the older `five_hour` / `seven_day` fields when it is absent.

use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::{
    Account, Credits, Limit, LimitKind, LinkedOrg, Money, Plan, ResetGrant, Severity, UsageError, UsageReport,
    UsageShare,
};

/// Usage JSON into a report; only JSON that isn't an object at all is an error.
pub fn parse_usage(bytes: &[u8]) -> Result<UsageReport, UsageError> {
    let root = object(bytes)?;
    let limits = match root.get("limits").and_then(Value::as_array) {
        Some(entries) => entries.iter().filter_map(listed_limit).collect(),
        None => legacy_limits(&root),
    };
    Ok(UsageReport { limits, credits: credits(&root), shares: shares(&root), resets: resets(&root) })
}

/// Profile JSON into the account.
pub fn parse_profile(bytes: &[u8]) -> Result<Account, UsageError> {
    let root = object(bytes)?;
    let (person, organization) = (&root["account"], &root["organization"]);
    let name = text(&person["display_name"]).or_else(|| text(&person["full_name"]));
    Ok(Account {
        name,
        email: text(&person["email"]),
        organization: text(&organization["name"]),
        plan: Plan::from_service(organization["organization_type"].as_str(), organization["rate_limit_tier"].as_str()),
        api_org: None,
    })
}

/// Account JSON (`/api/oauth/account`) into the linked API organisation: the membership whose
/// organisation can use the API but not chat.
pub fn parse_linked_org(bytes: &[u8]) -> Result<Option<LinkedOrg>, UsageError> {
    let root = object(bytes)?;
    let Some(memberships) = root["memberships"].as_array() else { return Ok(None) };
    Ok(memberships.iter().find(|membership| is_api_only(&membership["organization"])).and_then(|membership| {
        let organization = &membership["organization"];
        Some(LinkedOrg {
            uuid: text(&organization["uuid"]).filter(|uuid| is_uuid(uuid)),
            name: text(&organization["name"])?,
            linked_at: time(&membership["created_at"]),
            balance: None,
        })
    }))
}

/// Prepaid credits JSON (`/api/oauth/organizations/{org}/prepaid/credits`) into the balance.
pub fn parse_prepaid_balance(bytes: &[u8]) -> Result<Option<Money>, UsageError> {
    Ok(money(&object(bytes)?["balance"]["money"]))
}

/// Only a plain id goes into a request path.
fn is_uuid(text: &str) -> bool {
    text.len() == 36 && text.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn is_api_only(organization: &Value) -> bool {
    let Some(capabilities) = organization["capabilities"].as_array() else { return false };
    let has = |wanted: &str| capabilities.iter().any(|capability| capability.as_str() == Some(wanted));
    has("api") && !has("chat")
}

fn object(bytes: &[u8]) -> Result<Value, UsageError> {
    let value: Value = serde_json::from_slice(bytes).map_err(|error| UsageError::Unreadable(error.to_string()))?;
    if value.is_object() { Ok(value) } else { Err(UsageError::Unreadable("the answer isn't a JSON object".to_owned())) }
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}

fn time(value: &Value) -> Option<DateTime<Utc>> {
    value.as_str().and_then(|text| DateTime::parse_from_rfc3339(text).ok()).map(|time| time.with_timezone(&Utc))
}

/// The precise figure when there is one, else the rounded one.
fn percent(entry: &Value, precise: &str, rounded: &str) -> Option<f64> {
    entry[precise].as_f64().or_else(|| entry[rounded].as_f64())
}

fn listed_limit(entry: &Value) -> Option<Limit> {
    let kind = match entry["kind"].as_str()? {
        "session" => LimitKind::Session,
        "weekly_all" => LimitKind::Weekly,
        other => match text(&entry["scope"]["model"]["display_name"]) {
            Some(model) => LimitKind::WeeklyModel(model),
            None => LimitKind::Other(other.to_owned()),
        },
    };
    Some(Limit {
        kind,
        percent: percent(entry, "percent_precise", "percent")?,
        resets_at: time(&entry["resets_at"]),
        severity: entry["severity"].as_str().map(Severity::from_word).unwrap_or_default(),
    })
}

fn legacy_limits(root: &Value) -> Vec<Limit> {
    [("five_hour", LimitKind::Session), ("seven_day", LimitKind::Weekly)]
        .into_iter()
        .filter_map(|(field, kind)| {
            let entry = &root[field];
            Some(Limit {
                kind,
                percent: percent(entry, "utilization_precise", "utilization")?,
                resets_at: time(&entry["resets_at"]),
                severity: Severity::Normal,
            })
        })
        .collect()
}

fn money(value: &Value) -> Option<Money> {
    Some(Money {
        minor: value["amount_minor"].as_i64()?,
        currency: text(&value["currency"])?,
        exponent: u32::try_from(value["exponent"].as_u64()?).ok()?,
    })
}

/// From `spend` when present (amounts in minor units); else from the older `extra_usage`.
fn credits(root: &Value) -> Option<Credits> {
    let spend = &root["spend"];
    if let Some(used) = money(&spend["used"]) {
        return Some(Credits {
            is_enabled: spend["enabled"].as_bool().unwrap_or(false),
            monthly_limit: money(&spend["limit"]),
            used,
            disabled_reason: text(&spend["disabled_reason"]),
        });
    }
    let extra = &root["extra_usage"];
    let currency = text(&extra["currency"])?;
    let exponent = u32::try_from(extra["decimal_places"].as_u64().unwrap_or(2)).ok()?;
    let amount = |minor: i64| Money { minor, currency: currency.clone(), exponent };
    Some(Credits {
        is_enabled: extra["is_enabled"].as_bool().unwrap_or(false),
        monthly_limit: extra["monthly_limit"].as_i64().map(amount),
        used: amount(extra["used_credits"].as_f64().unwrap_or(0.).round() as i64),
        disabled_reason: text(&extra["disabled_reason"]),
    })
}

fn shares(root: &Value) -> Vec<UsageShare> {
    let Some(rows) = root["seven_day_breakdown"]["rows"].as_array() else { return Vec::new() };
    rows.iter()
        .filter_map(|row| {
            let key = text(&row["key"]);
            Some(UsageShare {
                name: text(&row["display_name"]).or_else(|| key.clone())?,
                key: key.unwrap_or_default(),
                percent_of_limit: row["percent_of_limit"].as_f64()?,
            })
        })
        .collect()
}

fn resets(root: &Value) -> Vec<ResetGrant> {
    let Some(grants) = root["cedar_ember"]["grants"].as_array() else { return Vec::new() };
    grants
        .iter()
        .filter_map(|grant| {
            Some(ResetGrant {
                label: text(&grant["label"])?,
                left: u32::try_from(grant["resets_left"].as_u64()?).ok()?,
                total: u32::try_from(grant["resets_total"].as_u64().unwrap_or(0)).ok()?,
                ends_at: time(&grant["ends_at"]),
                usable_now: grant["usable_now"].as_bool().unwrap_or(false),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
