/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.662669
+ Revised: 	2026/12/09 17:10:26.662669
*/

//! When to ask the usage service again.

use std::ops::RangeInclusive;
use std::time::Duration;

use crate::UsageError;

/// Minutes between refreshes the user may choose.
pub const REFRESH_MINUTES_RANGE: RangeInclusive<u32> = 1..=60;
/// The longest wait after the service asked to slow down.
pub const MAX_BACKOFF: Duration = Duration::from_secs(60 * 60);

/// The wait before the next refresh: the chosen interval, doubled for each refusal in a row
/// after the service asked to slow down (capped at [`MAX_BACKOFF`]).
pub fn next_refresh_in(minutes: u32, last: Option<&UsageError>, refusals_in_a_row: u32) -> Duration {
    let minutes = minutes.clamp(*REFRESH_MINUTES_RANGE.start(), *REFRESH_MINUTES_RANGE.end());
    let interval = Duration::from_secs(u64::from(minutes) * 60);
    match last {
        Some(UsageError::RateLimited) => {
            let doubling = 2u32.saturating_pow(refusals_in_a_row.min(16));
            interval.saturating_mul(doubling).min(MAX_BACKOFF).max(interval)
        }
        _ => interval,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIVE_MINUTES: Duration = Duration::from_secs(300);

    #[test]
    fn success_and_other_failures_wait_the_chosen_interval() {
        assert_eq!(next_refresh_in(5, None, 0), FIVE_MINUTES);
        assert_eq!(next_refresh_in(5, Some(&UsageError::SignedOut), 3), FIVE_MINUTES);
    }

    #[test]
    fn a_refusal_doubles_the_wait_up_to_an_hour() {
        let limited = Some(&UsageError::RateLimited);
        assert_eq!(next_refresh_in(5, limited, 1), FIVE_MINUTES * 2);
        assert_eq!(next_refresh_in(5, limited, 2), FIVE_MINUTES * 4);
        assert_eq!(next_refresh_in(5, limited, 40), MAX_BACKOFF);
    }

    #[test]
    fn an_interval_outside_the_range_is_brought_into_it() {
        assert_eq!(next_refresh_in(0, None, 0), Duration::from_secs(60));
        assert_eq!(next_refresh_in(999, None, 0), Duration::from_secs(3600));
    }
}
