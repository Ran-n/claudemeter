/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.329439
+ Revised: 	2026/12/09 17:10:25.329439
*/

//! Run-time overrides read only by debug builds, so tests run the whole update path against a
//! local server with a test key. A release build never reads the environment for these.

/// Act as a release build for this target.
pub const TARGET_VAR: &str = "CLAUDEMETER_RELEASE_TARGET";
/// `<github-url>|<gitlab-url>`: ask these instead of the forges, plain HTTP allowed.
pub const SOURCES_VAR: &str = "CLAUDEMETER_UPDATE_SOURCES";
/// A public key (minisign form or hex) to trust instead of the built-in ones.
pub const KEY_VAR: &str = "CLAUDEMETER_UPDATE_KEY";
/// The download folder, so tests never write to the real cache.
pub const DIR_VAR: &str = "CLAUDEMETER_UPDATE_DIR";
/// A scratch program to replace (and report as restarted) instead of the running one.
pub const REPLACE_VAR: &str = "CLAUDEMETER_UPDATE_REPLACE";

/// The override's value in a debug build; always `None` in a release build.
pub fn value(name: &str) -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var(name).ok().filter(|value| !value.trim().is_empty())
}
