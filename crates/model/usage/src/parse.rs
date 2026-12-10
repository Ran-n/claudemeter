/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.581684
+ Revised: 	2026/12/10 14:32:47.533548
*/

//! Reads the service's JSON field by field, so a missing, null or renamed field costs only that
//! figure. Uses `limits[]` first (its entries name themselves, so new limits show without a
//! release) and falls back to the older `five_hour` / `seven_day` fields when it is absent.
//!
//! A field that is absent is normal and silent. A field that is present but malformed is skipped
//! with a warning that names the kind of entry, never its content (names, e-mails and ids are
//! personal).

use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::{
    Account, Limit, LimitKind, LinkedOrg, Money, Plan, ResetGrant, Severity, UsageError, UsageReport, UsageShare,
};

mod credits;

use credits::{credits, money};

const LOG: &str = "claudemeter::usage";

/// Usage JSON into a report. An error is JSON that isn't an object, or one with no field for the
/// limits at all (a changed answer must not look like an account without limits). A limit field
/// that is there but null is the service saying "none now", and counts as an answer.
pub fn parse_usage(bytes: &[u8]) -> Result<UsageReport, UsageError> {
    let root = object(bytes)?;
    let limits = match root.get("limits").and_then(Value::as_array) {
        Some(entries) => entries.iter().filter_map(|entry| read_or_warn(entry, "usage limit", listed_limit)).collect(),
        None if LEGACY_FIELDS.iter().any(|field| root.get(*field).is_some()) => legacy_limits(&root),
        None => return Err(UsageError::Unreadable("the answer has no limits".to_owned())),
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
        is_partial: false,
    })
}

/// Account JSON (`/api/oauth/account`) into the linked API organisation: the membership whose
/// organisation can use the API but not chat. A malformed id or name is logged; the organisation
/// is then shown without its balance, or not at all when it has no name.
pub fn parse_linked_org(bytes: &[u8]) -> Result<Option<LinkedOrg>, UsageError> {
    let root = object(bytes)?;
    let Some(memberships) = root["memberships"].as_array() else { return Ok(None) };
    let Some(membership) = memberships.iter().find(|membership| is_api_only(&membership["organization"])) else {
        return Ok(None);
    };
    let organization = &membership["organization"];
    let Some(name) = text(&organization["name"]) else {
        tracing::warn!(target: LOG, "the linked API organisation has no name; it isn't shown");
        return Ok(None);
    };
    let uuid = text(&organization["uuid"]).filter(|uuid| is_uuid(uuid));
    if uuid.is_none() {
        tracing::warn!(target: LOG, "the linked API organisation's id is missing or malformed; its balance isn't read");
    }
    Ok(Some(LinkedOrg { uuid, name, linked_at: time(&membership["created_at"]), balance: None }))
}

/// Prepaid credits JSON (`/api/oauth/organizations/{org}/prepaid/credits`) into the balance.
pub fn parse_prepaid_balance(bytes: &[u8]) -> Result<Option<Money>, UsageError> {
    Ok(money(&object(bytes)?["balance"]["money"], "prepaid balance"))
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

/// Reads one entry. An absent (null) entry gives `None` quietly; a present but malformed one is
/// logged as skipped, naming only the kind of entry.
fn read_or_warn<T>(value: &Value, what: &'static str, read: fn(&Value) -> Option<T>) -> Option<T> {
    if value.is_null() {
        return None;
    }
    let parsed = read(value);
    if parsed.is_none() {
        tracing::warn!(target: LOG, entry = what, "a malformed entry was skipped");
    }
    parsed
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

/// The fields of the answer before limits were listed.
const LEGACY_FIELDS: [&str; 2] = ["five_hour", "seven_day"];

fn legacy_limits(root: &Value) -> Vec<Limit> {
    LEGACY_FIELDS
        .into_iter()
        .zip([LimitKind::Session, LimitKind::Weekly])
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

fn shares(root: &Value) -> Vec<UsageShare> {
    let Some(rows) = root["seven_day_breakdown"]["rows"].as_array() else { return Vec::new() };
    rows.iter().filter_map(|row| read_or_warn(row, "breakdown row", share)).collect()
}

fn share(row: &Value) -> Option<UsageShare> {
    let key = text(&row["key"]);
    Some(UsageShare {
        name: text(&row["display_name"]).or_else(|| key.clone())?,
        key: key.unwrap_or_default(),
        percent_of_limit: row["percent_of_limit"].as_f64()?,
    })
}

fn resets(root: &Value) -> Vec<ResetGrant> {
    let Some(grants) = root["cedar_ember"]["grants"].as_array() else { return Vec::new() };
    grants.iter().filter_map(|grant| read_or_warn(grant, "reset grant", reset_grant)).collect()
}

fn reset_grant(grant: &Value) -> Option<ResetGrant> {
    Some(ResetGrant {
        label: text(&grant["label"])?,
        left: u32::try_from(grant["resets_left"].as_u64()?).ok()?,
        total: u32::try_from(grant["resets_total"].as_u64().unwrap_or(0)).ok()?,
        ends_at: time(&grant["ends_at"]),
        usable_now: grant["usable_now"].as_bool().unwrap_or(false),
    })
}

#[cfg(test)]
mod tests;
