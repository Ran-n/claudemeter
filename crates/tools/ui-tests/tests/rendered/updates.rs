/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.200658
+ Revised: 	2026/12/10 08:01:55.968370
*/

//! The updater as a person meets it: the banner, its buttons, refusals, cancel and quit.

mod flows;
mod refusals;
mod rig;

use std::time::Duration;

use ui_tests::TestApp;
use ui_tests::image::Rect;
use ui_tests::layout::{Colors, banner, ink_columns};
use ui_tests::pixels::blobs;

use crate::Case;

pub fn cases() -> Vec<Case> {
    [flows::cases(), refusals::cases()].into_iter().flatten().collect()
}

/// Which banner a test expects: the accent bar of an offer or a download, or the danger bar of a problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bar {
    Offer,
    Problem,
}

/// The banner of kind `bar`, and its colours.
fn find_banner(app: &mut TestApp, bar: Bar) -> Result<(ui_tests::Image, Colors, Rect), String> {
    let state = app.state()?;
    let colors = Colors::from_state(&state)?;
    let image = app.capture()?;
    let color = match bar {
        Bar::Offer => colors.accent,
        Bar::Problem => colors.danger,
    };
    let Some(bar) = banner(&image, &colors, color) else {
        let saved =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/ui-test-output/no-banner.png");
        image.save(&saved)?;
        return Err(format!("no banner; the screen is in {}", saved.display()));
    };
    Ok((image, colors, bar))
}

/// The banner's primary button (Update and restart / Restart now).
fn primary_button(image: &ui_tests::Image, colors: &Colors, bar: Rect) -> Result<Rect, String> {
    blobs(image, colors.primary, 2, 600)
        .into_iter()
        .find(|rect| rect.y >= bar.y && rect.y + rect.height <= bar.y + bar.height + 1)
        .ok_or_else(|| "no primary button in the banner".to_owned())
}

/// The last ink cluster in the banner: its rightmost control (× or Cancel).
fn last_control(image: &ui_tests::Image, bar: Rect, color: [u8; 3]) -> Result<Rect, String> {
    ink_columns(image, bar, color, 14).pop().ok_or_else(|| "nothing in the banner".to_owned())
}

/// Waits for the app to exit on its own, and returns what it printed meanwhile.
fn wait_for_exit(app: &mut TestApp, timeout: Duration) -> Result<Vec<String>, String> {
    let deadline = std::time::Instant::now() + timeout;
    let mut printed = Vec::new();
    while std::time::Instant::now() < deadline {
        printed.extend(app.remaining_output());
        if app.has_exited() {
            printed.extend(app.remaining_output());
            return Ok(printed);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("the app didn't exit".to_owned())
}
