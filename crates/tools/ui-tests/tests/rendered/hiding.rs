/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:54.265058
+ Revised: 	2026/12/10 12:19:37.719221
*/

//! Hidden mode, each case on an app of its own. Under the driver the app has no tray icon: its
//! events come as driver commands, and the logon entry is never touched.

use std::time::Duration;

use serde_json::{Value, json};
use ui_tests::image::Rect;
use ui_tests::layout::{Colors, header_controls};
use ui_tests::{Home, TestApp};

use crate::screens::NORMAL;
use crate::{Case, Shared};

const SOON: Duration = Duration::from_secs(5);

/// A case that starts an app of its own.
type OwnCase = (&'static str, fn() -> Result<(), String>);

pub fn cases() -> Vec<Case> {
    let cases: [OwnCase; 7] = [
        ("hidden by the button and back", hidden_by_the_button),
        ("hidden by closing", hidden_by_closing),
        ("hidden closing off quits", closing_quits),
        ("hidden quits from the tray", quits_from_the_tray),
        ("hidden refresh from the tray", refreshes_from_the_tray),
        ("hidden start", starts_hidden),
        ("hidden shown by a second launch", shown_by_a_second_launch),
    ];
    cases
        .into_iter()
        .map(|(name, case)| -> Case { (name.to_owned(), Box::new(move |_: &mut Shared| case())) })
        .collect()
}

fn launch(home: &Home) -> Result<TestApp, String> {
    let mut app = home.launch(&[])?;
    app.show(json!({"page":"settings","theme":"light","language":"english"}), NORMAL)?;
    Ok(app)
}

fn is_hidden(state: &Value) -> bool {
    state["window"].is_null()
}

fn is_shown(state: &Value) -> bool {
    !is_hidden(state)
}

fn tray(app: &mut TestApp, event: &str) -> Result<(), String> {
    app.send(json!({ "cmd": "tray", "event": event })).map(drop)
}

/// Ended by itself, and well.
fn ended_well(app: &mut TestApp) -> Result<(), String> {
    let status = app.wait_for_exit()?;
    if status.success() { Ok(()) } else { Err(format!("the app ended with {status}")) }
}

fn hide_button(app: &mut TestApp) -> Result<Rect, String> {
    let colors = Colors::from_state(&app.state()?)?;
    header_controls(&app.capture()?, &colors)?.pop().ok_or_else(|| "no hide button".to_owned())
}

fn hidden_by_the_button() -> Result<(), String> {
    let home = Home::new("hiding")?;
    let mut app = launch(&home)?;
    let button = hide_button(&mut app)?;
    app.click(button.center())?;
    let hidden = app.wait_for(SOON, is_hidden)?;
    // Where the window comes back. GPUI gives it only to a window it shows itself, and this one is
    // shown cloaked, so it can't be measured here; `gui::window_options` has its own test.
    let saved = &hidden["settings"]["window"];
    if (saved["width"].as_f64(), saved["height"].as_f64()) != (Some(f64::from(NORMAL.0)), Some(f64::from(NORMAL.1))) {
        return Err(format!("hidden, but its place was saved as {saved}"));
    }
    if app.window().is_ok() {
        return Err("hidden, but its window is still there".to_owned());
    }
    tray(&mut app, "open")?;
    app.wait_for(SOON, is_shown)?;
    std::thread::sleep(Duration::from_millis(600));
    let colors = Colors::from_state(&app.state()?)?;
    header_controls(&app.capture()?, &colors).map_err(|error| format!("came back without its content: {error}"))?;
    app.quit().map(drop)
}

fn hidden_by_closing() -> Result<(), String> {
    let home = Home::new("hiding")?;
    let mut app = launch(&home)?;
    app.show(json!({"system":{"close_to_tray":true}}), NORMAL)?;
    app.close_window()?;
    app.wait_for(SOON, is_hidden)?;
    tray(&mut app, "open")?;
    let state = app.wait_for(SOON, is_shown)?;
    if state["settings"]["page"] != "settings" {
        return Err(format!("came back on {}", state["settings"]["page"]));
    }
    // Again: the window that came back closes to the tray too.
    app.close_window()?;
    app.wait_for(SOON, is_hidden)?;
    app.quit().map(drop)
}

fn closing_quits() -> Result<(), String> {
    let home = Home::new("hiding")?;
    let mut app = launch(&home)?;
    app.close_window()?;
    ended_well(&mut app)?;
    // The window's place is written on the way out, even with no time for the delayed save.
    let saved = std::fs::read_to_string(home.path().join("config").join("settings.json"))
        .map_err(|error| format!("no settings after quitting: {error}"))?;
    let settings: Value = serde_json::from_str(&saved).map_err(|error| error.to_string())?;
    if settings["window"].is_object() { Ok(()) } else { Err(format!("the window's place wasn't saved: {saved}")) }
}

fn quits_from_the_tray() -> Result<(), String> {
    let home = Home::new("hiding")?;
    let mut app = launch(&home)?;
    app.show(json!({"system":{"close_to_tray":true}}), NORMAL)?;
    app.close_window()?;
    app.wait_for(SOON, is_hidden)?;
    // The app may be gone before it answers.
    let _ = tray(&mut app, "quit");
    ended_well(&mut app)?;
    // Everything was let go of: the same folder starts again.
    let again = launch(&home)?;
    again.quit().map(drop)
}

/// The tray's Refresh asks for usage without opening the window.
fn refreshes_from_the_tray() -> Result<(), String> {
    let home = Home::new("hiding")?;
    let mut app = home.launch_minimized()?;
    let before = app.wait_for(SOON, is_hidden)?;
    tray(&mut app, "action")?;
    let after = app.wait_for(SOON, |state| state["meter"]["refreshes"] != before["meter"]["refreshes"])?;
    if is_shown(&after) {
        return Err("refreshing opened the window".to_owned());
    }
    app.quit().map(drop)
}

fn starts_hidden() -> Result<(), String> {
    let home = Home::new("hiding")?;
    let mut app = home.launch_minimized()?;
    if is_shown(&app.state()?) || app.window().is_ok() {
        return Err("--minimized opened a window".to_owned());
    }
    tray(&mut app, "open")?;
    app.wait_for(SOON, is_shown)?;
    app.window()?;
    app.quit().map(drop)
}

fn shown_by_a_second_launch() -> Result<(), String> {
    let home = Home::new("hiding")?;
    let mut app = home.launch_minimized()?;
    app.wait_for(SOON, is_hidden)?;
    let second = TestApp::launch_again(&home.path())?;
    if !second.success() {
        return Err(format!("the second copy ended with {second}"));
    }
    app.wait_for(SOON, is_shown)?;
    app.quit().map(drop)
}
