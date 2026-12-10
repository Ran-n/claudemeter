/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.991166
+ Revised: 	2026/12/10 16:32:38.337847
*/

//! Real clicks (posted to the window) change what the app shows and remembers.

use std::time::Duration;

use serde_json::json;
use ui_tests::image::Rect;
use ui_tests::layout::{Colors, header_controls, header_parts, ink_columns, ink_rows};

use crate::screens::NORMAL;
use crate::{Case, Shared};

const SOON: Duration = Duration::from_secs(5);

pub fn cases() -> Vec<Case> {
    vec![
        ("click pages".to_owned(), Box::new(click_pages)),
        ("click settings tabs".to_owned(), Box::new(click_settings_tabs)),
        ("click refresh".to_owned(), Box::new(click_refresh)),
    ]
}

/// Each header tab opens its page, and the gear opens Settings; the choice is saved.
fn click_pages(shared: &mut Shared) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"meter","theme":"light","language":"english"}), NORMAL)?;
    let result = (|| {
        let colors = Colors::from_state(&app.state()?)?;
        let parts = header_parts(&app.capture()?, &colors)?;
        let (tabs, settings) = (&parts.tabs, parts.settings);
        let order = [
            (tabs[1], "credits"),
            (tabs[2], "resets"),
            (tabs[3], "activity"),
            (settings, "settings"),
            (tabs[0], "meter"),
        ];
        for (control, page) in order {
            app.click(control.center())?;
            app.wait_for(SOON, |state| state["settings"]["page"] == page)?;
        }
        Ok(())
    })();
    app.show(json!({"page":"meter"}), NORMAL)?;
    result
}

/// The tabs inside Settings open their part; the choice is saved.
fn click_settings_tabs(shared: &mut Shared) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"settings","settings_tab":"general","theme":"light","language":"english"}), NORMAL)?;
    let result = (|| {
        let tabs = settings_tabs(app)?;
        for (index, tab) in [(1, "appearance"), (2, "updates"), (3, "about"), (0, "general")] {
            app.click(tabs[index].center())?;
            app.wait_for(SOON, |state| state["settings"]["settings_tab"] == tab)?;
        }
        Ok(())
    })();
    app.show(json!({"page":"meter","settings_tab":"general"}), NORMAL)?;
    result
}

/// The four tabs inside Settings, once they are drawn: a capture taken while the page is still
/// being laid out after the previous case can show fewer, so it is retried for a moment.
fn settings_tabs(app: &mut ui_tests::TestApp) -> Result<Vec<Rect>, String> {
    let deadline = std::time::Instant::now() + SOON;
    loop {
        let colors = Colors::from_state(&app.state()?)?;
        let image = app.capture()?;
        let header = header_controls(&image, &colors)?;
        let below = header[0].y + header[0].height + 2;
        let area = Rect { x: 0, y: below, width: image.width, height: image.height - below };
        let bar = ink_rows(&image, area, colors.background, 2).into_iter().next().ok_or("no tabs in Settings")?;
        let tabs = ink_columns(&image, bar, colors.background, 10);
        if tabs.len() == 4 {
            return Ok(tabs);
        }
        if std::time::Instant::now() >= deadline {
            return Err(format!("{} tabs in Settings, not 4", tabs.len()));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Refresh, at the right end of the meter's last line, asks for usage again.
fn click_refresh(shared: &mut Shared) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"meter","theme":"light","language":"english"}), NORMAL)?;
    let state = app.state()?;
    let before = state["meter"]["refreshes"].clone();
    let colors = Colors::from_state(&state)?;
    let image = app.capture()?;
    let content = Rect { x: 0, y: 60, width: image.width, height: image.height - 60 };
    let last_line = ink_rows(&image, content, colors.background, 4).pop().ok_or("an empty meter")?;
    let button = ink_columns(&image, last_line, colors.background, 10).pop().ok_or("no Refresh button")?;
    app.click(button.center())?;
    app.wait_for(SOON, |state| state["meter"]["refreshes"] != before).map(drop)
}
