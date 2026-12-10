/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:11:40.842306
+ Revised: 	2026/12/10 08:43:32.856262
*/

//! The process-wide "newer data" signal. A loader raises it when the file it read was written by a
//! newer version, and the updater polls it, so an update is offered wherever such data is met.

use std::sync::atomic::{AtomicBool, Ordering};

/// A flag that says newer data was met. Tests make their own instances; the app uses [`NEWER_DATA`].
#[derive(Debug, Default)]
pub struct NewerData(AtomicBool);

impl NewerData {
    pub const fn new() -> Self {
        Self(AtomicBool::new(false))
    }

    pub fn raise(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_raised(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    pub fn clear(&self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Raised by every loader that meets data written by a newer version.
pub static NEWER_DATA: NewerData = NewerData::new();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raised_then_cleared() {
        let flag = NewerData::new();
        assert!(!flag.is_raised());
        flag.raise();
        assert!(flag.is_raised());
        flag.clear();
        assert!(!flag.is_raised());
    }
}
