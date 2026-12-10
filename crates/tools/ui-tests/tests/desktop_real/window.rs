/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:44:20.220425
+ Revised: 	2026/12/10 16:32:38.299479
*/

//! The window under the real mouse: the system's move loop from the header (the app's own title
//! bar), its resize loop, the header's close button, the first click on a window without the
//! focus, and a tooltip shown by hovering.

use std::thread::sleep;
use std::time::Duration;

use desktop::real_input::pointer::{Cursor, click, drag, move_to, of_process};
use desktop::real_input::screen::{Area, Decoy, client_to_screen, foreground_pid, window_area};
use ui_tests::layout::{Colors, header_controls, header_parts};
use ui_tests::{Home, TestApp};

use crate::{Case, launch};

const SOON: Duration = Duration::from_secs(5);
/// Longer than the window's placement save waits after the last move.
const SAVED: Duration = Duration::from_millis(1500);
/// How far a drag or a resize goes, in physical pixels.
const SHIFT: (i32, i32) = (90, 60);
/// How far a restored window may sit from where it was (rounding through logical pixels).
const SLACK: i32 = 3;
/// Changed pixels that make a tooltip, beyond the hovered button's own highlight.
const TOOLTIP_PIXELS: usize = 150;
/// Steps the pointer takes onto the gear.
const HOVER_STEPS: i32 = 6;

pub fn cases() -> Vec<Case> {
    vec![
        ("real drag by the header", dragged_by_the_header),
        ("real close by the header's X", closed_by_the_x),
        ("real resize from the corner", resized_from_the_corner),
        ("real first click on an unfocused window", first_click_counts),
        ("real hover shows a tooltip", hover_shows_a_tooltip),
    ]
}

fn place(app: &TestApp) -> Result<Area, String> {
    window_area(app.window()?).map_err(|error| error.to_string())
}

fn is_near(a: Area, b: Area) -> bool {
    [(a.left, b.left), (a.top, b.top), (a.right, b.right), (a.bottom, b.bottom)]
        .iter()
        .all(|(x, y)| (x - y).abs() <= SLACK)
}

/// Quits after the placement was saved, starts again, and gives where the window opened.
fn reopened(app: TestApp, home: &Home) -> Result<Area, String> {
    sleep(SAVED);
    app.quit()?;
    let app = launch(home, &[])?;
    let area = place(&app);
    app.quit()?;
    area
}

/// The empty stretch of the header, on screen: the part that drags the window.
fn drag_point(app: &mut TestApp) -> Result<(i32, i32), String> {
    let colors = Colors::from_state(&app.state()?)?;
    let parts = header_parts(&app.capture()?, &colors)?;
    client_to_screen(app.window()?, parts.drag_point()).map_err(|error| error.to_string())
}

/// The system's move loop, started from the header, moves the window, and it reopens there.
fn dragged_by_the_header() -> Result<(), String> {
    let home = Home::new("real-drag")?;
    let mut app = launch(&home, &[])?;
    let pid = app.pid();
    let before = place(&app)?;
    let from = drag_point(&mut app)?;
    {
        let _cursor = Cursor::keep().map_err(|error| error.to_string())?;
        drag(from, (from.0 + SHIFT.0, from.1 + SHIFT.1), &of_process(pid)).map_err(|error| error.to_string())?;
    }
    sleep(Duration::from_millis(300));
    let after = place(&app)?;
    let expected = Area {
        left: before.left + SHIFT.0,
        top: before.top + SHIFT.1,
        right: before.right + SHIFT.0,
        bottom: before.bottom + SHIFT.1,
    };
    if !is_near(after, expected) {
        return Err(format!("dragged from {before:?}, the window is at {after:?}"));
    }
    let again = reopened(app, &home)?;
    if is_near(again, after) { Ok(()) } else { Err(format!("left at {after:?}, it reopened at {again:?}")) }
}

/// The header's X is the system's close: with close-to-tray off (the default), the app ends.
fn closed_by_the_x() -> Result<(), String> {
    let home = Home::new("real-close")?;
    let mut app = launch(&home, &[])?;
    let colors = Colors::from_state(&app.state()?)?;
    let close = header_parts(&app.capture()?, &colors)?.close;
    let at = client_to_screen(app.window()?, close.center()).map_err(|error| error.to_string())?;
    {
        let _cursor = Cursor::keep().map_err(|error| error.to_string())?;
        click(at.0, at.1, &of_process(app.pid())).map_err(|error| error.to_string())?;
    }
    let status = app.wait_for_exit()?;
    if status.success() { Ok(()) } else { Err(format!("the app ended with {status}")) }
}

/// The system's resize loop grows the window from its corner, and it reopens at that size.
fn resized_from_the_corner() -> Result<(), String> {
    let home = Home::new("real-resize")?;
    let app = launch(&home, &[])?;
    let pid = app.pid();
    let before = place(&app)?;
    // Inside the window's invisible resize border, where the system offers the corner.
    let from = (before.right - 4, before.bottom - 4);
    {
        let _cursor = Cursor::keep().map_err(|error| error.to_string())?;
        drag(from, (from.0 + SHIFT.0, from.1 + SHIFT.1), &of_process(pid)).map_err(|error| error.to_string())?;
    }
    sleep(Duration::from_millis(300));
    let after = place(&app)?;
    let grown = (after.width() - before.width(), after.height() - before.height());
    if (grown.0 - SHIFT.0).abs() > SLACK || (grown.1 - SHIFT.1).abs() > SLACK {
        return Err(format!("resized by {SHIFT:?}, the window grew by {grown:?}"));
    }
    let again = reopened(app, &home)?;
    if is_near(again, after) { Ok(()) } else { Err(format!("left at {after:?}, it reopened at {again:?}")) }
}

/// A click on a tab of a window without the focus both activates it and opens the tab.
fn first_click_counts() -> Result<(), String> {
    let home = Home::new("real-first-click")?;
    let mut app = launch(&home, &[])?;
    let pid = app.pid();
    let colors = Colors::from_state(&app.state()?)?;
    let controls = header_controls(&app.capture()?, &colors)?;
    let credits = client_to_screen(app.window()?, controls[1].center()).map_err(|error| error.to_string())?;
    let area = place(&app)?;
    let decoy = Decoy::in_front((area.left, area.bottom + 20)).map_err(|error| error.to_string())?;
    if !decoy.has_focus() || foreground_pid() == pid {
        return Err("the decoy window couldn't take the focus".to_owned());
    }
    {
        let _cursor = Cursor::keep().map_err(|error| error.to_string())?;
        click(credits.0, credits.1, &of_process(pid)).map_err(|error| error.to_string())?;
    }
    decoy.pump();
    app.wait_for(SOON, |state| state["settings"]["page"] == "credits").map(drop)?;
    drop(decoy);
    app.quit().map(drop)
}

/// Resting the real pointer on the gear shows its tooltip.
fn hover_shows_a_tooltip() -> Result<(), String> {
    let home = Home::new("real-hover")?;
    let mut app = launch(&home, &[])?;
    let colors = Colors::from_state(&app.state()?)?;
    let before = app.capture()?;
    let gear = header_parts(&before, &colors)?.settings;
    let at = client_to_screen(app.window()?, gear.center()).map_err(|error| error.to_string())?;
    // GPUI shows tooltips only in the active window, and the window may have started behind the
    // previous case's: a click on empty space below the panel brings it forward, as a person would.
    let empty = client_to_screen(app.window()?, (before.width as i32 / 2, before.height as i32 - 50))
        .map_err(|error| error.to_string())?;
    let during = {
        let _cursor = Cursor::keep().map_err(|error| error.to_string())?;
        click(empty.0, empty.1, &of_process(app.pid())).map_err(|error| error.to_string())?;
        // Onto the gear in small steps from below it, as a hand moves.
        for step in (0..=HOVER_STEPS).rev() {
            move_to(at.0, at.1 + step * 4).map_err(|error| error.to_string())?;
        }
        sleep(Duration::from_millis(1500));
        let capture = desktop::test_window::capture(app.window()?).map_err(|error| error.to_string())?;
        move_to(at.0, at.1 + gear.height as i32 * 4).map_err(|error| error.to_string())?;
        capture
    };
    let margin = 6;
    let changed = (0..during.height.min(before.height))
        .flat_map(|y| (0..during.width.min(before.width)).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let inside = x + margin >= gear.x
                && x <= gear.x + gear.width + margin
                && y + margin >= gear.y
                && y <= gear.y + gear.height + margin;
            let at = ((y * during.width + x) * 4) as usize;
            !inside && during.rgba[at..at + 3] != before.pixel(x, y)
        })
        .count();
    app.quit()?;
    if changed >= TOOLTIP_PIXELS {
        Ok(())
    } else {
        Err(format!("hovering the gear changed only {changed} pixels outside it: no tooltip"))
    }
}
