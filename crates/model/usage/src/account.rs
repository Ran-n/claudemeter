/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.267777
+ Revised: 	2026/12/10 13:17:22.040571
*/

//! Who is signed in and on which plan.

/// The subscription, as far as the service tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Free,
    Pro,
    /// Max, with its usage multiple (5× or 20×) when known.
    Max(Option<u32>),
    Team,
    Enterprise,
    /// A plan this version doesn't know, by the service's own name.
    Other(String),
}

impl Plan {
    /// Reads the organisation type (`claude_max`) and rate-limit tier (`default_claude_max_5x`).
    pub fn from_service(organization_type: Option<&str>, rate_limit_tier: Option<&str>) -> Option<Plan> {
        let kind = organization_type.or(rate_limit_tier)?;
        let plan = if kind.contains("max") {
            Plan::Max(rate_limit_tier.and_then(multiple))
        } else if kind.contains("pro") {
            Plan::Pro
        } else if kind.contains("enterprise") {
            Plan::Enterprise
        } else if kind.contains("team") {
            Plan::Team
        } else if kind.contains("free") {
            Plan::Free
        } else {
            Plan::Other(kind.to_owned())
        };
        Some(plan)
    }
}

/// `…_5x` → 5.
fn multiple(tier: &str) -> Option<u32> {
    tier.rsplit('_').next()?.strip_suffix('x')?.parse().ok()
}

/// The API (Console) organisation linked to the account, whose API credits the plan tops up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedOrg {
    /// The service's id, to ask for its balance; never shown.
    pub uuid: Option<String>,
    pub name: String,
    /// When the account joined it, which claude.ai shows as "Linked".
    pub linked_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Its prepaid API credit balance, when the service gave it.
    pub balance: Option<crate::Money>,
}

/// The signed-in account; every part is optional because the service may leave any out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Account {
    pub name: Option<String>,
    pub email: Option<String>,
    pub organization: Option<String>,
    pub plan: Option<Plan>,
    pub api_org: Option<LinkedOrg>,
    /// The linked organisation or its balance couldn't be read this time (the rest could).
    pub is_partial: bool,
}

impl Account {
    /// A partial read keeps, for the parts it missed, what the last read had, and is whole again
    /// when that fills them; a whole one stands as it is.
    pub fn with_missing_parts_from(self, last: Option<Account>) -> Account {
        let Some(last_org) = last.and_then(|last| last.api_org).filter(|_| self.is_partial) else { return self };
        let api_org = match self.api_org {
            None => Some(last_org),
            Some(org) if org.balance.is_none() && org.uuid == last_org.uuid => {
                Some(LinkedOrg { balance: last_org.balance, ..org })
            }
            other => return Account { api_org: other, ..self },
        };
        // Filled only if the last read had the parts: a balance still unknown is asked again.
        let is_partial = api_org.as_ref().is_some_and(|org| org.uuid.is_some() && org.balance.is_none());
        Account { api_org, is_partial, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_plans_carry_their_multiple() {
        assert_eq!(Plan::from_service(Some("claude_max"), Some("default_claude_max_5x")), Some(Plan::Max(Some(5))));
        assert_eq!(Plan::from_service(Some("claude_max"), Some("default_claude_max_20x")), Some(Plan::Max(Some(20))));
        assert_eq!(Plan::from_service(Some("claude_max"), None), Some(Plan::Max(None)));
    }

    #[test]
    fn other_plans_are_named() {
        assert_eq!(Plan::from_service(Some("claude_pro"), None), Some(Plan::Pro));
        assert_eq!(Plan::from_service(Some("claude_team"), None), Some(Plan::Team));
        assert_eq!(Plan::from_service(Some("claude_enterprise"), None), Some(Plan::Enterprise));
        assert_eq!(Plan::from_service(Some("claude_free"), None), Some(Plan::Free));
        assert_eq!(Plan::from_service(Some("claude_galaxy"), None), Some(Plan::Other("claude_galaxy".to_owned())));
        assert_eq!(Plan::from_service(None, None), None);
    }

    fn org(uuid: &str, balance: Option<i64>) -> LinkedOrg {
        LinkedOrg {
            uuid: Some(uuid.to_owned()),
            name: "Org".to_owned(),
            linked_at: None,
            balance: balance.map(|minor| crate::Money { minor, currency: "USD".to_owned(), exponent: 2 }),
        }
    }

    #[test]
    fn a_partial_read_keeps_the_last_organisation_and_balance() {
        let last = Account { api_org: Some(org("a", Some(500))), ..Account::default() };
        let no_org = Account { is_partial: true, ..Account::default() };
        let filled = no_org.with_missing_parts_from(Some(last.clone()));
        assert_eq!((filled.api_org, filled.is_partial), (Some(org("a", Some(500))), false));
        let no_balance = Account { api_org: Some(org("a", None)), is_partial: true, ..Account::default() };
        assert_eq!(no_balance.with_missing_parts_from(Some(last.clone())).api_org, Some(org("a", Some(500))));
    }

    #[test]
    fn a_whole_read_or_another_organisation_takes_nothing_from_the_last() {
        let last = Account { api_org: Some(org("a", Some(500))), ..Account::default() };
        let unlinked = Account::default();
        assert_eq!(unlinked.with_missing_parts_from(Some(last.clone())).api_org, None);
        let other = Account { api_org: Some(org("b", None)), is_partial: true, ..Account::default() };
        let unfilled = other.with_missing_parts_from(Some(last));
        assert_eq!((unfilled.api_org, unfilled.is_partial), (Some(org("b", None)), true));
        let first = Account { is_partial: true, ..Account::default() }.with_missing_parts_from(None);
        assert!(first.is_partial);
        let last_without_balance = Account { api_org: Some(org("a", None)), ..Account::default() };
        let again = Account { api_org: Some(org("a", None)), is_partial: true, ..Account::default() };
        assert!(again.with_missing_parts_from(Some(last_without_balance)).is_partial);
    }
}
