/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:55:19.413331
+ Revised: 	2026/12/10 08:00:08.426998
*/

//! The logon entry on Windows: a value under the user's Run key, so no administrator rights are
//! needed.

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};

use super::*;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn not_found_as_none<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

impl LogonEntry {
    /// The command line: the program always quoted (its path may hold spaces), each argument
    /// quoted only when it needs it.
    pub(super) fn text(&self) -> String {
        let program = format!("\"{}\"", self.program.display());
        self.arguments.iter().fold(program, |line, argument| format!("{line} {}", quote_argument(argument)))
    }

    pub(super) fn read(&self) -> io::Result<Option<String>> {
        let key = not_found_as_none(RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_KEY, KEY_READ))?;
        key.map_or(Ok(None), |key| not_found_as_none(key.get_value(&self.name)))
    }

    pub(super) fn write(&self) -> io::Result<()> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey_with_flags(RUN_KEY, KEY_WRITE)?;
        key.set_value(&self.name, &self.text())
    }

    pub(super) fn remove(&self) -> io::Result<()> {
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_KEY, KEY_WRITE)?;
        not_found_as_none(key.delete_value(&self.name)).map(drop)
    }
}
