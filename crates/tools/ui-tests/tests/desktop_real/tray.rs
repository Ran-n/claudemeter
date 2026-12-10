/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:44:20.187236
+ Revised: 	2026/12/10 08:43:31.611396
*/

//! The tray icon under the real mouse: a left click brings the window back, a right click opens
//! the menu. The app shows its real icon here (`CLAUDEMETER_UI_TEST_TRAY=1`).

use std::thread::sleep;
use std::time::{Duration, Instant};

use desktop::real_input::pointer::{Cursor, ESCAPE, click, press_key, right_click};
use desktop::real_input::screen::{has_menu, owner_at};
use serde_json::Value;
use ui_tests::layout::{Colors, header_controls};
use ui_tests::{Home, TestApp};

use crate::{Case, launch};

const SOON: Duration = Duration::from_secs(5);
/// How long the taskbar may take to place a new icon.
const PLACING: Duration = Duration::from_secs(10);
/// The taskbar, whose notification area holds icons the user keeps in view.
const TASKBAR: &str = "Shell_TrayWnd";

pub fn cases() -> Vec<Case> {
    vec![("real tray click and menu", tray_click_and_menu)]
}

/// Only the taskbar, never a window of the user's.
fn is_taskbar(_: u32, class: &str) -> bool {
    class == TASKBAR
}

/// The middle of the icon, if it sits on the taskbar where it can be clicked.
fn icon_point(state: &Value) -> Result<(i32, i32), String> {
    let area = &state["tray_area"];
    let number = |key: &str| area[key].as_i64().and_then(|n| i32::try_from(n).ok());
    let (Some(x), Some(y), Some(width), Some(height)) = (number("x"), number("y"), number("width"), number("height"))
    else {
        return Err("unverified: the system doesn't say where the tray icon is".to_owned());
    };
    let point = (x + width / 2, y + height / 2);
    match owner_at(point.0, point.1) {
        Some((_, class)) if class == TASKBAR => Ok(point),
        other => Err(format!(
            "unverified: the tray icon isn't on the taskbar ({other:?}); drag claudemeter's icon out of the \
             hidden icons onto the taskbar and run again"
        )),
    }
}

/// The icon's middle once the taskbar has placed it: a new icon can take a few seconds.
fn placed_icon(app: &mut TestApp) -> Result<(i32, i32), String> {
    let deadline = Instant::now() + PLACING;
    loop {
        let found = icon_point(&app.state()?);
        if found.is_ok() || Instant::now() >= deadline {
            return found;
        }
        sleep(Duration::from_millis(250));
    }
}

fn hide(app: &mut TestApp) -> Result<(), String> {
    let colors = Colors::from_state(&app.state()?)?;
    let button = header_controls(&app.capture()?, &colors)?.pop().ok_or("no hide button")?;
    app.click(button.center())?;
    app.wait_for(SOON, |state| state["window"].is_null()).map(drop)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Open,
    Closed,
}

/// Waits until process `pid`'s popup menu is as `wanted`.
fn wait_for_menu(pid: u32, wanted: Menu) -> Result<(), String> {
    let deadline = Instant::now() + SOON;
    while Instant::now() < deadline {
        if has_menu(pid) == (wanted == Menu::Open) {
            return Ok(());
        }
        sleep(Duration::from_millis(50));
    }
    Err(format!("the tray menu wasn't {wanted:?} in time"))
}

fn tray_click_and_menu() -> Result<(), String> {
    let home = Home::new("real-tray")?;
    let mut app = launch(&home, &[("CLAUDEMETER_UI_TEST_TRAY", "1".to_owned())])?;
    let pid = app.pid();
    hide(&mut app)?;
    let icon = placed_icon(&mut app)?;
    let result = (|| {
        let _cursor = Cursor::keep().map_err(|error| error.to_string())?;
        click(icon.0, icon.1, &is_taskbar).map_err(|error| error.to_string())?;
        app.wait_for(SOON, |state| !state["window"].is_null())?;
        right_click(icon.0, icon.1, &is_taskbar).map_err(|error| error.to_string())?;
        wait_for_menu(pid, Menu::Open)?;
        press_key(ESCAPE).map_err(|error| error.to_string())?;
        wait_for_menu(pid, Menu::Closed)
    })();
    app.quit()?;
    result
}
