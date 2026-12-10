/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:39:38.770852
+ Revised: 	2026/12/10 14:16:18.494322
*/

//! Failures before any window, told to the user: a release build has no console, so a message
//! only printed would never be seen.

use settings::Language;
use ui::{Text, tr};

use crate::driver;

/// Prints `text` in the system's language for a terminal, and shows it in a dialog, except under
/// the test driver, where nobody would close it. The caller logs the details.
pub fn tell_user(text: Text) {
    tell_user_in(session::system_language(), text);
}

/// [`tell_user`] in `language`: for a failure after the settings were read.
pub fn tell_user_in(language: Language, text: Text) {
    let message = tr(language, text);
    eprintln!("{message}");
    if !driver::is_active() {
        desktop::show_error_box("claudemeter", message);
    }
}
