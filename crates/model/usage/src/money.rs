/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.500084
+ Revised: 	2026/12/10 08:01:54.491053
*/

//! Extra-usage credits: money in the service's minor units (cents), never floating point until shown.

/// The largest exponent an amount may carry. Real currencies use 0 to 3; 18 keeps every scale
/// (`10^exponent`) well inside the integer range the amounts are computed in.
pub const MAX_EXPONENT: u32 = 18;

/// An amount in minor units: 1700 with exponent 2 is 17.00.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    pub minor: i64,
    /// ISO 4217 code, e.g. "EUR".
    pub currency: String,
    /// Digits after the decimal point.
    pub exponent: u32,
}

impl Money {
    /// `17.00 EUR` style text with `separator` between units and cents.
    pub fn formatted(&self, separator: char) -> String {
        let sign = if self.minor < 0 { "-" } else { "" };
        let absolute = self.minor.unsigned_abs();
        if self.exponent == 0 {
            return format!("{sign}{absolute} {}", self.currency);
        }
        let scale = 10u64.saturating_pow(self.exponent);
        let width = self.exponent as usize;
        format!("{sign}{}{separator}{:0width$} {}", absolute / scale, absolute % scale, self.currency)
    }
}

/// The monthly extra-usage allowance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credits {
    pub is_enabled: bool,
    /// The monthly cap; `None` when the service gives none.
    pub monthly_limit: Option<Money>,
    pub used: Money,
    /// The service's reason when credits are off (e.g. `out_of_credits`).
    pub disabled_reason: Option<String>,
}

impl Credits {
    /// Share of the cap used, 0–100; `None` without a cap.
    pub fn percent_used(&self) -> Option<f64> {
        let limit = self.monthly_limit.as_ref().filter(|limit| limit.minor > 0)?;
        Some((self.used.minor as f64 / limit.minor as f64 * 100.).clamp(0., 100.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn euros(minor: i64) -> Money {
        Money { minor, currency: "EUR".to_owned(), exponent: 2 }
    }

    #[test]
    fn minor_units_are_shown_as_units_and_cents() {
        assert_eq!(euros(1700).formatted('.'), "17.00 EUR");
        assert_eq!(euros(5).formatted(','), "0,05 EUR");
        assert_eq!(euros(-250).formatted('.'), "-2.50 EUR");
        assert_eq!(Money { minor: 300, currency: "JPY".to_owned(), exponent: 0 }.formatted('.'), "300 JPY");
    }

    #[test]
    fn the_share_used_needs_a_cap() {
        let credits =
            Credits { is_enabled: true, monthly_limit: Some(euros(1700)), used: euros(425), disabled_reason: None };
        assert_eq!(credits.percent_used(), Some(25.));
        let uncapped = Credits { monthly_limit: None, ..credits.clone() };
        assert_eq!(uncapped.percent_used(), None);
        let zero = Credits { monthly_limit: Some(euros(0)), ..credits };
        assert_eq!(zero.percent_used(), None);
    }
}
