/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:16:36.482416
+ Revised: 	2026/12/09 17:16:36.482416
*/

use chrono::{DateTime, FixedOffset, Local, Offset, Utc};

/// What time it is, and how to show a moment on the wall clock.
///
/// The app uses the system's; the test driver's app a fixed moment shown in UTC, so its screens
/// are the same on every machine whatever its time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clock {
    System,
    Fixed(DateTime<Utc>),
}

impl Clock {
    pub fn now(self) -> DateTime<Utc> {
        match self {
            Self::System => Utc::now(),
            Self::Fixed(at) => at,
        }
    }

    /// The moment in the time zone the person reads the clock in.
    pub fn local(self, at: DateTime<Utc>) -> DateTime<FixedOffset> {
        match self {
            Self::System => at.with_timezone(&Local).fixed_offset(),
            Self::Fixed(_) => at.with_timezone(&Utc.fix()),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn a_fixed_clock_stands_still_and_reads_in_utc() {
        let at = Utc.with_ymd_and_hms(2026, 12, 9, 15, 11, 33).unwrap();
        let clock = Clock::Fixed(at);
        assert_eq!(clock.now(), at);
        assert_eq!(clock.local(at).format("%H:%M").to_string(), "15:11");
    }

    #[test]
    fn the_system_clock_shows_the_same_moment() {
        let at = Utc::now();
        assert_eq!(Clock::System.local(at), at);
    }
}
