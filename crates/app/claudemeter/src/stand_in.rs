/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.480322
+ Revised: 	2026/12/09 23:23:53.061817
*/

//! The usage the test driver's app shows: fixed figures from the repository's fixtures, with a
//! made-up account, so rendered tests never reach the internet or show a real person.

use chrono::{DateTime, Utc};
use usage::{
    Account, LinkedOrg, UsageError, UsageReport, UsageSource, parse_linked_org, parse_prepaid_balance, parse_profile,
    parse_usage,
};

const USAGE: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/usage.json");
const PROFILE: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/profile.json");
const ACCOUNT: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/account.json");
const PREPAID: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/prepaid.json");

/// The moment the fixture was taken: 1 h 48 min before the session resets.
const NOW: &str = "2026-12-09T15:11:33Z";

pub fn now() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(NOW).expect("a fixed time").with_timezone(&Utc)
}

pub struct StandInUsage;

impl UsageSource for StandInUsage {
    fn usage(&self) -> Result<UsageReport, UsageError> {
        parse_usage(USAGE)
    }

    fn account(&self) -> Result<Account, UsageError> {
        let balance = parse_prepaid_balance(PREPAID)?;
        let api_org = parse_linked_org(ACCOUNT)?.map(|org| LinkedOrg { balance, ..org });
        Ok(Account { api_org, ..parse_profile(PROFILE)? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stand_in_shows_figures_and_a_made_up_account() {
        assert_eq!(StandInUsage.usage().unwrap().limits.len(), 3);
        assert_eq!(StandInUsage.account().unwrap().email.as_deref(), Some("ada@example.com"));
    }
}
