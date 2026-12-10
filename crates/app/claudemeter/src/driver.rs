/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.203378
+ Revised: 	2026/12/10 08:01:52.614245
*/

//! The rendered UI test driver: debug builds started with `CLAUDEMETER_UI_TEST=1` read one JSON
//! command per stdin line and answer with one `@@{…}` line on stdout. Clicks never come through
//! here: tests post them to the window, like a person would.
//!
//! Commands: `{"cmd":"show","settings":{…},"size":[w,h]}` (a partial settings object, merged),
//! `{"cmd":"state"}`, `{"cmd":"check"}` (Check now for updates), `{"cmd":"refresh"}` (ask for
//! usage now), `{"cmd":"tray","event":"open"}` (or `action`, `quit`: the tray's events, with no
//! icon on the desktop), `{"cmd":"quit"}`. The app's usage comes from the stand-in.

mod command;
mod privacy;
mod state;

use std::io::{BufRead, Write};
use std::sync::mpsc;
use std::time::Duration;

use gpui_kit::{App, AsyncApp, Entity, px, size};
use serde_json::{Value, json};
use session::Session;
use updates_ui::Updater;

use crate::app_window::AppWindow;
use command::Command;

/// Time for a change to be laid out and painted before the reply says it is done.
const SETTLE: Duration = Duration::from_millis(400);
const POLL: Duration = Duration::from_millis(50);

/// Whether this run is driven by the UI tests (debug builds only).
pub fn is_active() -> bool {
    cfg!(debug_assertions) && std::env::var_os("CLAUDEMETER_UI_TEST").is_some()
}

/// Whether the test window may be seen (`CLAUDEMETER_SHOW_TEST_WINDOW=1`), for watching a run.
pub fn shows_window() -> bool {
    std::env::var_os("CLAUDEMETER_SHOW_TEST_WINDOW").is_some_and(|value| value == "1")
}

/// Whether the driven app shows its real tray icon (`CLAUDEMETER_UI_TEST_TRAY=1`), for the
/// real-input tests that click it. Otherwise the tray's events come as driver commands.
pub fn keeps_tray() -> bool {
    std::env::var_os("CLAUDEMETER_UI_TEST_TRAY").is_some_and(|value| value == "1")
}

pub struct Driver {
    pub session: Entity<Session>,
    pub updater: Entity<Updater>,
    pub window: Entity<AppWindow>,
}

/// Starts reading commands; each answer is printed once its work has settled.
pub fn start(driver: Driver, cx: &mut App) {
    let lines = read_stdin();
    cx.spawn(async move |cx| {
        loop {
            match lines.try_recv() {
                Ok(line) => {
                    let reply = run(&driver, &line, cx).await;
                    answer(reply);
                }
                Err(mpsc::TryRecvError::Empty) => cx.background_executor().timer(POLL).await,
                Err(mpsc::TryRecvError::Disconnected) => {
                    cx.update(|cx| cx.quit());
                    break;
                }
            }
        }
    })
    .detach();
}

fn read_stdin() -> mpsc::Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("claudemeter-test-driver".to_owned()).spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    if let Err(error) = spawned {
        tracing::error!(target: "claudemeter::driver", %error, "the test driver couldn't read commands");
    }
    receiver
}

fn answer(reply: Value) {
    let mut stdout = std::io::stdout().lock();
    if writeln!(stdout, "@@{reply}").and_then(|()| stdout.flush()).is_err() {
        tracing::error!(target: "claudemeter::driver", "the test driver couldn't answer");
    }
}

async fn run(driver: &Driver, line: &str, cx: &mut AsyncApp) -> Value {
    let result = match Command::parse(line) {
        Ok(command) => execute(driver, command, cx).await,
        Err(error) => Err(error),
    };
    result.unwrap_or_else(|error| json!({ "ok": false, "error": error }))
}

async fn execute(driver: &Driver, command: Command, cx: &mut AsyncApp) -> Result<Value, String> {
    match command {
        Command::Show { settings, size: wanted } => {
            show(driver, settings, wanted, cx)?;
            cx.background_executor().timer(SETTLE).await;
            Ok(json!({ "ok": true }))
        }
        Command::State => cx.update(|cx| state::of(driver, cx)),
        Command::Check => {
            cx.update(|cx| {
                driver.updater.update(cx, |updater, cx| updater.check_now(updates_ui::CheckOrigin::User, cx))
            });
            Ok(json!({ "ok": true }))
        }
        Command::Tray(event) => {
            cx.update(|cx| driver.window.update(cx, |window, cx| window.on_tray_event(event, cx)));
            cx.background_executor().timer(SETTLE).await;
            Ok(json!({ "ok": true }))
        }
        Command::Refresh => {
            cx.update(|cx| driver.session.update(cx, |session, cx| session.refresh_now(cx)));
            cx.background_executor().timer(SETTLE).await;
            Ok(json!({ "ok": true }))
        }
        Command::Quit => {
            answer(json!({ "ok": true }));
            cx.update(|cx| cx.quit());
            Ok(json!({ "ok": true, "quitting": true }))
        }
    }
}

fn show(driver: &Driver, patch: Option<Value>, wanted: Option<(f32, f32)>, cx: &mut AsyncApp) -> Result<(), String> {
    cx.update(|cx| {
        if let Some(patch) = patch {
            let current = serde_json::to_value(driver.session.read(cx).settings()).map_err(|e| e.to_string())?;
            let next = serde_json::from_value(command::merge(current, patch)).map_err(|e| e.to_string())?;
            driver.session.update(cx, |session, cx| session.update_settings(|settings| *settings = next, cx));
        }
        if let Some((width, height)) = wanted {
            let window = driver.window.read(cx).window().ok_or("the window is hidden")?;
            window
                .update(cx, |_, window, _| window.resize(size(px(width), px(height))))
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    })
}
