/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.039885
+ Revised: 	2026/12/10 09:39:37.078386
*/

//! The watch for newer data. A loader raises `settings::NEWER_DATA` when it meets data from a newer
//! version; this polls the flag and starts a check at once, whatever the automatic setting, the
//! skipped version and the hidden offer. A failure only changes the Settings line.

use std::time::Duration;

use gpui_kit::{Context, Task};
use settings::NEWER_DATA;
use update::Build;

use crate::checking::{CheckOrigin, CheckSlot, may_start_check};
use crate::{Phase, Updater};

/// How often the flag is looked at.
const POLL: Duration = Duration::from_millis(500);

/// The newer-data flag as read at one poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NewerFlag {
    Raised,
    Clear,
}

/// Whether a check for newer data starts now: the flag is up, and a check could start.
pub(crate) fn newer_check_due(flag: NewerFlag, build: Build, slot: CheckSlot, phase: &Phase) -> bool {
    flag == NewerFlag::Raised && may_start_check(slot, build, phase)
}

/// Polls the flag every [`POLL`] for as long as the updater lives.
pub(crate) fn watch(cx: &mut Context<Updater>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(POLL).await;
            if this.update(cx, |updater, cx| updater.newer_tick(cx)).is_err() {
                break;
            }
        }
    })
}

impl Updater {
    /// Clears the flag and checks when the check can start. A flag seen while a check or a
    /// download runs stays up, so the next poll starts the check.
    fn newer_tick(&mut self, cx: &mut Context<Self>) {
        let slot = if self.checking { CheckSlot::Taken } else { CheckSlot::Free };
        let flag = if NEWER_DATA.is_raised() { NewerFlag::Raised } else { NewerFlag::Clear };
        if newer_check_due(flag, self.services.build, slot, &self.phase) {
            NEWER_DATA.clear();
            tracing::info!(target: "claudemeter::update", "checking now: newer data was met");
            self.check_now(CheckOrigin::NewerData, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use update::Target;

    use super::*;
    use crate::Stage;

    const RELEASE: Build = Build::Release(Target::WindowsX86_64);

    #[test]
    fn a_raised_flag_checks_when_idle() {
        assert!(newer_check_due(NewerFlag::Raised, RELEASE, CheckSlot::Free, &Phase::Idle));
    }

    #[test]
    fn no_flag_means_no_check() {
        assert!(!newer_check_due(NewerFlag::Clear, RELEASE, CheckSlot::Free, &Phase::Idle));
    }

    #[test]
    fn a_raised_flag_waits_for_a_running_check_or_download() {
        assert!(!newer_check_due(NewerFlag::Raised, RELEASE, CheckSlot::Taken, &Phase::Idle));
        let downloading =
            Phase::Downloading { version: semver::Version::new(1, 2, 0), progress: None, stage: Stage::Fetching };
        assert!(!newer_check_due(NewerFlag::Raised, RELEASE, CheckSlot::Free, &downloading));
    }

    #[test]
    fn a_source_build_never_checks_for_newer_data() {
        assert!(!newer_check_due(NewerFlag::Raised, Build::Source, CheckSlot::Free, &Phase::Idle));
    }
}
