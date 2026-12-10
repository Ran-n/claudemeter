/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:07.708711
+ Revised: 	2026/12/10 09:39:39.735831
*/

//! The rules for an update's stages, as plain functions so they can be tested without a window:
//! Cancel applies only while the bytes are still being fetched; a new download starts only when
//! the updater is idle and no download thread is still running.

use crate::{Phase, Stage};

/// Whether Cancel stops the download: only before the install step has begun. Once the program is
/// being replaced the request would be ignored, so the button is not offered.
pub fn cancel_applies(phase: &Phase) -> bool {
    matches!(phase, Phase::Downloading { stage: Stage::Fetching, .. })
}

/// Whether the download thread slot is free or still holds a thread (a cancelled download that is
/// still stopping, for example).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadSlot {
    Free,
    Taken,
}

/// Whether "Update and restart" may start a download: idle, and the slot is free. A refused start
/// is not an error; the banner already shows what is running.
pub fn may_start_download(phase: &Phase, slot: DownloadSlot) -> bool {
    *phase == Phase::Idle && slot == DownloadSlot::Free
}

#[cfg(test)]
mod tests {
    use semver::Version;

    use super::*;

    fn downloading(stage: Stage) -> Phase {
        Phase::Downloading { version: Version::new(1, 2, 0), progress: None, stage }
    }

    #[test]
    fn cancel_works_only_while_fetching() {
        assert!(cancel_applies(&downloading(Stage::Fetching)));
        assert!(!cancel_applies(&downloading(Stage::Installing)));
        assert!(!cancel_applies(&Phase::Idle));
        assert!(!cancel_applies(&Phase::Installed { version: Version::new(1, 2, 0) }));
    }

    #[test]
    fn a_second_start_is_refused_while_a_worker_is_alive() {
        assert!(may_start_download(&Phase::Idle, DownloadSlot::Free));
        assert!(!may_start_download(&Phase::Idle, DownloadSlot::Taken), "a cancelled download still stopping");
        assert!(!may_start_download(&downloading(Stage::Fetching), DownloadSlot::Free));
        assert!(!may_start_download(&downloading(Stage::Installing), DownloadSlot::Free));
        assert!(!may_start_download(&Phase::Installed { version: Version::new(1, 2, 0) }, DownloadSlot::Free));
    }
}
