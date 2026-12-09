/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.920874
+ Revised: 	2026/12/09 22:47:54.575098
*/

//! The About section's pictures, the Breren logo and the app icon, compared closely with reviewed
//! baselines: a picture shrunk from a far larger bitmap comes out jagged and fails here.

use serde_json::json;
use ui_tests::image::{Image, Rect};
use ui_tests::pixels::blobs;
use ui_tests::snapshot;

use crate::screens::TALL;
use crate::{Case, Shared};

/// Logical sizes in About, and where each picture's marker colour sits in its SVG (0..1).
const LOGO_SIZE: f64 = 48.;
const ICON_SIZE: f64 = 40.;
/// The logo's huts cluster around its centre; the icon's gold hub is at (128, 150) of 256.
const ICON_MARKER: (f64, f64) = (128. / 256., 150. / 256.);
const ICON_GOLD: [u8; 3] = [0xf2, 0xb2, 0x33];

pub fn cases() -> Vec<Case> {
    [("light", [0x6b, 0x44, 0x23]), ("dark", [0xc9, 0x94, 0x4f])]
        .into_iter()
        .map(|(theme, hut)| -> Case {
            (format!("about pictures {theme}"), Box::new(move |shared: &mut Shared| about_pictures(shared, theme, hut)))
        })
        .collect()
}

fn about_pictures(shared: &mut Shared, theme: &str, hut: [u8; 3]) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"settings","settings_tab":"about","theme":theme,"language":"english"}), TALL)?;
    let scale = app.state()?["window"]["scale"].as_f64().unwrap_or(1.);
    // The wheel takes About to its end, wherever its pictures sit.
    app.scroll((190, 600), 40)?;
    let image = app.capture()?;
    let result = (|| {
        let logo =
            square_around(marker_center(&image, hut, 2, "the Breren logo's huts")?, (0.5, 0.5), LOGO_SIZE * scale);
        let icon =
            square_around(marker_center(&image, ICON_GOLD, 6, "the app icon's hub")?, ICON_MARKER, ICON_SIZE * scale);
        snapshot::check(&format!("about-logo-{theme}"), &image.crop(logo))?;
        snapshot::check(&format!("about-icon-{theme}"), &image.crop(icon))
    })();
    // The shared app goes back to the top of Settings and the normal size, whatever happened.
    app.scroll((190, 600), -40)?;
    app.show(json!({"page":"meter"}), crate::screens::NORMAL)?;
    result.map_err(|error| match snapshot::keep_failed(&format!("about-{theme}"), &image) {
        Ok(()) => format!("{error}; whole window in target/ui-test-output/about-{theme}-actual.png"),
        Err(keeping) => format!("{error}; keeping the capture failed too: {keeping}"),
    })
}

/// The middle of every blob of `color` together (the logo's huts are six small circles).
fn marker_center(image: &Image, color: [u8; 3], tolerance: u8, what: &str) -> Result<(f64, f64), String> {
    let found = blobs(image, color, tolerance, 4);
    if found.is_empty() {
        return Err(format!("{what} aren't on screen"));
    }
    let left = found.iter().map(|rect| rect.x).min().unwrap_or(0);
    let top = found.iter().map(|rect| rect.y).min().unwrap_or(0);
    let right = found.iter().map(|rect| rect.x + rect.width).max().unwrap_or(0);
    let bottom = found.iter().map(|rect| rect.y + rect.height).max().unwrap_or(0);
    Ok((f64::from(left + right) / 2., f64::from(top + bottom) / 2.))
}

/// The picture's square, two pixels larger on every side, given where its marker landed.
fn square_around(marker: (f64, f64), at: (f64, f64), side: f64) -> Rect {
    let (x, y) = (marker.0 - at.0 * side - 2., marker.1 - at.1 * side - 2.);
    let side = (side + 4.).round() as u32;
    Rect { x: x.round().max(0.) as u32, y: y.round().max(0.) as u32, width: side, height: side }
}
