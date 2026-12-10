/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.157982
+ Revised: 	2026/12/10 08:01:56.046703
*/

//! Offer, install and restart; skip; settings before a check; cancel and quit mid-download;
//! quit during a hanging check.

use std::time::Duration;

use serde_json::json;
use test_forge::Reply;
use ui_tests::snapshot;

use super::rig::{BINARY, NEW, Rig, new_program};
use super::{Bar, find_banner, last_control, primary_button, wait_for_exit};
use crate::Case;

pub fn cases() -> Vec<Case> {
    vec![
        ("update settings before a check".to_owned(), Box::new(|_| settings_before_check())),
        ("update offer, install and restart".to_owned(), Box::new(|_| install_and_restart())),
        ("update skip this version".to_owned(), Box::new(|_| skip_version())),
        ("update cancel mid-download".to_owned(), Box::new(|_| cancel_download())),
        ("update quit mid-download".to_owned(), Box::new(|_| quit_mid_download())),
        ("update quit during a hanging check".to_owned(), Box::new(|_| quit_during_check())),
    ]
}

/// Settings › Updates on a release build, before any check ("Not checked yet"), in both themes.
fn settings_before_check() -> Result<(), String> {
    let rig = Rig::new("update-settings")?;
    let mut app = rig.launch()?;
    for theme in ["light", "dark"] {
        app.show(json!({"page":"settings","settings_tab":"updates","theme":theme}), crate::screens::NORMAL)?;
        snapshot::check(&format!("settings-updates-release-{theme}"), &app.capture()?)?;
    }
    app.quit().map(drop)
}

/// The offer banner in both themes; a click on Update and restart installs and restarts.
fn install_and_restart() -> Result<(), String> {
    let rig = Rig::new("update-install")?;
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    for theme in ["dark", "light"] {
        app.show(json!({"theme":theme}), crate::screens::NORMAL)?;
        let (image, _, _) = find_banner(&mut app, Bar::Offer)?;
        snapshot::check(&format!("banner-offer-{theme}"), &image)?;
    }
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    let printed = wait_for_exit(&mut app, Duration::from_secs(30))?;
    let relaunch = printed.iter().find(|line| line.contains("\"relaunch\"")).ok_or("no restart was reported")?;
    if !relaunch.contains("program.exe") {
        return Err(format!("it would restart something else: {relaunch}"));
    }
    if std::fs::read(&rig.program).map_err(|e| e.to_string())? != new_program() {
        return Err("the program wasn't replaced with the download".to_owned());
    }
    rig.no_downloads_left()
}

/// Skip this version: the banner goes, the choice is saved, and nothing is downloaded.
fn skip_version() -> Result<(), String> {
    let rig = Rig::new("update-skip")?;
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    let primary = primary_button(&image, &colors, bar)?;
    let right_of_primary = ui_tests::image::Rect {
        x: primary.x + primary.width + 2,
        width: bar.x + bar.width - primary.x - primary.width - 2,
        ..bar
    };
    let skip = ui_tests::layout::ink_columns(&image, right_of_primary, colors.accent, 14);
    app.click(skip.first().ok_or("no Skip button")?.center())?;
    app.wait_for(Duration::from_secs(5), |s| s["settings"]["updates"]["skipped_version"] == NEW)?;
    let state = app.state()?;
    if !state["update"]["status"].as_str().unwrap_or_default().starts_with("Skipped") {
        return Err(format!("status after skipping: {}", state["update"]["status"]));
    }
    if rig.forge.hits(BINARY) != 0 {
        return Err("skipping downloaded the program".to_owned());
    }
    app.quit().map(drop)
}

/// Cancel during a slow download: back to the offer, the partial file deleted, nothing replaced.
fn cancel_download() -> Result<(), String> {
    let rig = Rig::new("update-cancel")?;
    rig.forge.route(BINARY, Reply::ok(new_program()).paced(2000, Duration::from_millis(40)));
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    app.wait_for(Duration::from_secs(10), |s| s["update"]["phase"].as_str().unwrap_or("").starts_with("downloading"))?;
    std::thread::sleep(Duration::from_millis(600));
    // No baseline here: the percentage moves while it downloads.
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(last_control(&image, bar, colors.accent)?.center())?;
    app.wait_for(Duration::from_secs(10), |s| s["update"]["phase"] == "idle")?;
    std::thread::sleep(Duration::from_secs(1));
    rig.no_downloads_left()?;
    rig.program_unchanged()?;
    app.quit().map(drop)
}

/// Quitting mid-download stops it, deletes it, and exits without replacing anything.
fn quit_mid_download() -> Result<(), String> {
    let rig = Rig::new("update-quit")?;
    rig.forge.route(BINARY, Reply::ok(new_program()).paced(2000, Duration::from_millis(40)));
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    app.wait_for(Duration::from_secs(10), |s| s["update"]["phase"].as_str().unwrap_or("").starts_with("downloading"))?;
    let printed = app.quit()?;
    if printed.iter().any(|line| line.contains("relaunch")) {
        return Err("quitting mid-download restarted".to_owned());
    }
    rig.no_downloads_left()?;
    rig.program_unchanged()
}

/// A check that never answers doesn't keep the app from quitting.
fn quit_during_check() -> Result<(), String> {
    let rig = Rig::new("update-hang")?;
    rig.forge.route("/github", Reply::hanging());
    rig.forge.route("/gitlab", Reply::hanging());
    let mut app = rig.launch()?;
    app.send(json!({ "cmd": "check" }))?;
    app.wait_for(Duration::from_secs(5), |s| s["update"]["checking"] == true)?;
    app.quit().map(drop)
}
