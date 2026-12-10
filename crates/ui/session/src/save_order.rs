/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:48:38.034362
+ Revised: 	2026/12/10 12:19:37.792938
*/

//! Settings saves reach the disk in the order they were made, whatever order their threads run in.

use std::sync::{Arc, Mutex, PoisonError};

use settings::{Settings, SettingsError, SettingsStore};

/// Numbers each save as it is made; a save that runs after a newer one was written is dropped,
/// so an older snapshot never overwrites a newer one.
#[derive(Default)]
pub struct SaveOrder {
    made: u64,
    /// The number of the newest save on disk.
    written: Arc<Mutex<u64>>,
}

/// One numbered save, ready to run off the UI thread.
pub struct NumberedSave {
    number: u64,
    written: Arc<Mutex<u64>>,
}

impl SaveOrder {
    pub fn next(&mut self) -> NumberedSave {
        self.made += 1;
        NumberedSave { number: self.made, written: Arc::clone(&self.written) }
    }
}

impl NumberedSave {
    /// Writes the settings unless a newer save is on disk already.
    pub fn run(self, store: &dyn SettingsStore, settings: &Settings) -> Result<(), SettingsError> {
        // A save that panicked leaves at worst an older number: the next save still goes through.
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        if *written > self.number {
            tracing::debug!(target: "claudemeter::session", "an older settings save was dropped: a newer one is saved");
            return Ok(());
        }
        store.save(settings)?;
        *written = self.number;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<u32>>);

    impl SettingsStore for Recorder {
        fn load(&self) -> Result<Settings, SettingsError> {
            Ok(Settings::default())
        }

        fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
            self.0.lock().unwrap().push(settings.meter.refresh_minutes);
            Ok(())
        }
    }

    fn with_minutes(minutes: u32) -> Settings {
        let mut settings = Settings::default();
        settings.meter.refresh_minutes = minutes;
        settings
    }

    #[test]
    fn an_older_save_that_runs_late_never_overwrites_a_newer_one() {
        let store = Recorder::default();
        let mut order = SaveOrder::default();
        let older = order.next();
        let newer = order.next();
        newer.run(&store, &with_minutes(15)).unwrap();
        older.run(&store, &with_minutes(5)).unwrap();
        assert_eq!(*store.0.lock().unwrap(), vec![15]);
    }

    struct Refuses;

    impl SettingsStore for Refuses {
        fn load(&self) -> Result<Settings, SettingsError> {
            Ok(Settings::default())
        }

        fn save(&self, _: &Settings) -> Result<(), SettingsError> {
            Err(SettingsError::Io("the disk is full".to_owned()))
        }
    }

    #[test]
    fn a_failed_newer_save_leaves_room_for_the_next_one() {
        let store = Recorder::default();
        let mut order = SaveOrder::default();
        let older = order.next();
        assert!(order.next().run(&Refuses, &with_minutes(15)).is_err());
        older.run(&store, &with_minutes(5)).unwrap();
        order.next().run(&store, &with_minutes(30)).unwrap();
        assert_eq!(*store.0.lock().unwrap(), vec![5, 30]);
    }

    #[test]
    fn saves_that_run_in_order_are_all_written() {
        let store = Recorder::default();
        let mut order = SaveOrder::default();
        order.next().run(&store, &with_minutes(5)).unwrap();
        order.next().run(&store, &with_minutes(15)).unwrap();
        assert_eq!(*store.0.lock().unwrap(), vec![5, 15]);
    }
}
