/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.117742
+ Revised: 	2026/12/09 17:54:24.278577
*/

//! Both screens in light and dark, and in Spanish (the longest labels): the window's size, the
//! scheme's background, readable text, nothing off the edge, plus a reviewed baseline each.

use serde_json::{Value, json};
use ui_tests::layout::{Colors, contrast, edges_are_clear, header_controls, luminance};
use ui_tests::snapshot;

use crate::{Case, Shared};

/// The window's default size, and the smallest it may be made.
pub const NORMAL: (u32, u32) = (380, 640);
pub const MINIMUM: (u32, u32) = (320, 360);
/// Tall enough to show all of Settings, About included.
pub const TALL: (u32, u32) = (380, 1500);
/// WCAG AA for body text.
const MIN_CONTRAST: f64 = 4.5;

pub fn cases() -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    let variants = [
        ("light", "english", NORMAL, "normal"),
        ("dark", "english", NORMAL, "normal"),
        ("light", "english", MINIMUM, "min"),
        ("dark", "english", MINIMUM, "min"),
        ("light", "spanish", NORMAL, "normal-es"),
        ("dark", "spanish", NORMAL, "normal-es"),
    ];
    for (page, extra) in [("meter", json!({})), ("settings", json!({}))] {
        for (theme, language, size, tag) in variants {
            let name = format!("{page}-{theme}-{tag}");
            let wanted = merged(&extra, json!({"page":page,"theme":theme,"language":language}));
            cases.push((
                format!("screen {name}"),
                Box::new(move |shared: &mut Shared| check_screen(shared, &name, wanted, size)),
            ));
        }
    }
    // The whole of each page at once: every group of the usage page, every section of Settings.
    let tall =
        [("light", "english", "light-tall"), ("dark", "english", "dark-tall"), ("light", "spanish", "light-tall-es")];
    for page in ["meter", "settings"] {
        for (theme, language, tag) in tall {
            let name = format!("{page}-{tag}");
            let wanted = json!({"page":page,"theme":theme,"language":language});
            cases.push((
                format!("screen {name}"),
                Box::new(move |shared: &mut Shared| check_screen(shared, &name, wanted, TALL)),
            ));
        }
    }
    cases
}

fn merged(base: &Value, more: Value) -> Value {
    let mut result = base.clone();
    if let (Some(target), Value::Object(more)) = (result.as_object_mut(), more) {
        target.extend(more);
    }
    result
}

fn check_screen(shared: &mut Shared, name: &str, settings: Value, size: (u32, u32)) -> Result<(), String> {
    let app = shared.app();
    let is_dark = settings["theme"] == "dark";
    app.show(settings, size)?;
    let state = app.state()?;
    let colors = Colors::from_state(&state)?;
    let image = app.capture()?;
    let scale = state["window"]["scale"].as_f64().unwrap_or(1.);
    let expected = ((f64::from(size.0) * scale).round() as u32, (f64::from(size.1) * scale).round() as u32);
    let result = (|| {
        if (image.width, image.height) != expected {
            return Err(format!("the window is {}x{}, not {}x{}", image.width, image.height, expected.0, expected.1));
        }
        check_scheme(&image, &colors, is_dark)?;
        header_controls(&image, &colors)?;
        edges_are_clear(&image, colors.background)
    })();
    // The shared app goes back to the normal size whatever happened.
    app.show(json!({"page":"meter"}), NORMAL)?;
    result.or_else(|error| {
        snapshot::keep_failed(name, &image)?;
        Err(format!("{error}; see target/ui-test-output/{name}-actual.png"))
    })?;
    snapshot::check(name, &image)
}

/// The window's background is the theme's, dark or light as asked, and text reads on it.
fn check_scheme(image: &ui_tests::Image, colors: &Colors, is_dark: bool) -> Result<(), String> {
    let corner = image.pixel(image.width - 2, image.height - 2);
    if corner.iter().zip(colors.background).any(|(a, b)| a.abs_diff(b) > 4) {
        return Err(format!("the background is {corner:?}, not the theme's {:?}", colors.background));
    }
    if (luminance(colors.background) < 0.5) != is_dark {
        return Err(format!(
            "the background {:?} doesn't match the {} scheme",
            colors.background,
            if is_dark { "dark" } else { "light" }
        ));
    }
    let ratio = contrast(colors.foreground, colors.background);
    if ratio < MIN_CONTRAST {
        return Err(format!("text contrast is {ratio:.2}:1, below {MIN_CONTRAST}:1"));
    }
    Ok(())
}
