/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.452370
+ Revised: 	2026/12/10 16:32:38.134254
*/

//! One usage limit: how much of it is used and when it starts again.

use chrono::{DateTime, Utc};

/// Which limit a figure belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitKind {
    /// The rolling five-hour session.
    Session,
    /// The weekly limit over every model.
    Weekly,
    /// A weekly limit for one model, by the name the service gives it (e.g. "Fable").
    WeeklyModel(String),
    /// A limit this version doesn't know, by the service's own name for it.
    Other(String),
}

/// How close the service says a limit is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Severity {
    #[default]
    Normal,
    Warning,
    Critical,
}

impl Severity {
    /// The service's word; anything unknown counts as normal so it never raises a false alarm.
    pub fn from_word(word: &str) -> Self {
        match word {
            "warning" => Severity::Warning,
            "critical" | "exceeded" | "limited" => Severity::Critical,
            _ => Severity::Normal,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Limit {
    pub kind: LimitKind,
    /// 0 to 100, with decimals where the service gives them.
    pub percent: f64,
    /// When the limit starts again; `None` when the service didn't say.
    pub resets_at: Option<DateTime<Utc>>,
    pub severity: Severity,
}

impl Limit {
    /// The percentage within 0–100, for drawing a bar.
    pub fn clamped_percent(&self) -> f64 {
        self.percent.clamp(0., 100.)
    }
}

/// The limit that stops you first: the fullest one, and of two equally full the one that starts
/// again later (it stops you longer). `None` without limits.
pub fn nearest_limit(limits: &[Limit]) -> Option<&Limit> {
    limits
        .iter()
        .max_by(|a, b| a.clamped_percent().total_cmp(&b.clamped_percent()).then_with(|| a.resets_at.cmp(&b.resets_at)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32) -> Option<DateTime<Utc>> {
        chrono::TimeZone::with_ymd_and_hms(&Utc, 2026, 12, 10, hour, 0, 0).single()
    }

    fn limit(kind: LimitKind, percent: f64, resets_at: Option<DateTime<Utc>>) -> Limit {
        Limit { kind, percent, resets_at, severity: Severity::Normal }
    }

    #[test]
    fn the_fullest_limit_is_the_nearest() {
        let limits = [
            limit(LimitKind::Session, 24.7, at(15)),
            limit(LimitKind::Weekly, 44.1, at(20)),
            limit(LimitKind::WeeklyModel("Fable".to_owned()), 0., at(20)),
        ];
        assert_eq!(nearest_limit(&limits).map(|limit| &limit.kind), Some(&LimitKind::Weekly));
        assert_eq!(nearest_limit(&[]), None);
    }

    #[test]
    fn of_two_full_limits_the_one_starting_later_stops_you() {
        let limits = [limit(LimitKind::Weekly, 100., at(20)), limit(LimitKind::Session, 100., at(15))];
        assert_eq!(nearest_limit(&limits).map(|limit| &limit.kind), Some(&LimitKind::Weekly));
        let over = [limit(LimitKind::Session, 130., at(15)), limit(LimitKind::Weekly, 100., at(20))];
        assert_eq!(nearest_limit(&over).map(|limit| &limit.kind), Some(&LimitKind::Weekly));
    }

    #[test]
    fn unknown_severity_words_count_as_normal() {
        assert_eq!(Severity::from_word("normal"), Severity::Normal);
        assert_eq!(Severity::from_word("warning"), Severity::Warning);
        assert_eq!(Severity::from_word("critical"), Severity::Critical);
        assert_eq!(Severity::from_word("sparkly"), Severity::Normal);
    }

    #[test]
    fn a_bar_never_leaves_its_track() {
        let limit = |percent| Limit { kind: LimitKind::Session, percent, resets_at: None, severity: Severity::Normal };
        assert_eq!(limit(130.).clamped_percent(), 100.);
        assert_eq!(limit(-2.).clamped_percent(), 0.);
        assert_eq!(limit(44.1).clamped_percent(), 44.1);
    }
}
