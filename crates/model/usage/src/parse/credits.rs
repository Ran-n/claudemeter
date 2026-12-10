/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:55:25.225819
+ Revised: 	2026/12/10 14:56:24.848483
*/

//! Extra-usage credits and money amounts: the `spend` fields, the older `extra_usage` fields and
//! the prepaid balance. Amounts are minor units, so no floating point is read.

use serde_json::Value;

use super::{LOG, read_or_warn, text};
use crate::money::MAX_EXPONENT;
use crate::{Credits, Money};

/// From `spend` when present (amounts in minor units); else from the older `extra_usage`.
pub(super) fn credits(root: &Value) -> Option<Credits> {
    let spend = &root["spend"];
    if let Some(used) = money(&spend["used"], "spend used") {
        return Some(Credits {
            is_enabled: spend["enabled"].as_bool().unwrap_or(false),
            monthly_limit: money(&spend["limit"], "spend limit"),
            used,
            disabled_reason: text(&spend["disabled_reason"]),
        });
    }
    legacy_credits(&root["extra_usage"])
}

/// The older `extra_usage` fields. Without a used amount the credits are unknown (`None`), never
/// shown as zero.
fn legacy_credits(extra: &Value) -> Option<Credits> {
    let currency = text(&extra["currency"])?;
    let exponent = if extra["decimal_places"].is_null() { 2 } else { exponent(&extra["decimal_places"])? };
    let Some(used) = extra["used_credits"].as_f64() else {
        tracing::warn!(target: LOG, "extra usage has no used amount; the credits are shown as unknown");
        return None;
    };
    let amount = |minor: i64| Money { minor, currency: currency.clone(), exponent };
    Some(Credits {
        is_enabled: extra["is_enabled"].as_bool().unwrap_or(false),
        monthly_limit: extra["monthly_limit"].as_i64().map(amount),
        used: amount(used.round() as i64),
        disabled_reason: text(&extra["disabled_reason"]),
    })
}

/// An amount in minor units; a present but malformed one is logged and gives `None`.
pub(super) fn money(value: &Value, what: &'static str) -> Option<Money> {
    read_or_warn(value, what, read_money)
}

fn read_money(value: &Value) -> Option<Money> {
    Some(Money {
        minor: value["amount_minor"].as_i64()?,
        currency: text(&value["currency"])?,
        exponent: exponent(&value["exponent"])?,
    })
}

/// Digits after the decimal point, at most [`MAX_EXPONENT`]. A larger one would overflow the
/// scale the amount is shown with, so the amount is refused.
fn exponent(value: &Value) -> Option<u32> {
    // A missing one is the caller's to report; a wrong one is reported here.
    let Some(exponent) = value.as_u64().and_then(|number| u32::try_from(number).ok()) else {
        if !value.is_null() {
            tracing::warn!(target: LOG, "a currency exponent that isn't a small whole number was refused");
        }
        return None;
    };
    if exponent > MAX_EXPONENT {
        tracing::warn!(target: LOG, exponent, "a currency exponent above the limit was refused");
        return None;
    }
    Some(exponent)
}
