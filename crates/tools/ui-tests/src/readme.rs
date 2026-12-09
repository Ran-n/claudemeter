/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.778807
+ Revised: 	2026/12/09 17:10:28.778807
*/

//! The README's screenshots: one SVG per screen that holds the light and the dark baseline and
//! shows the one matching the reader's colour scheme (a `<picture>` element would be stripped by
//! GitLab and Codeberg). Written from the reviewed baselines with
//! `CLAUDEMETER_UPDATE_BASELINES=1 cargo test -p claudemeter-ui-tests --lib`; the test below fails
//! while an SVG and its baselines differ.

use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::Image;
use crate::snapshot::updating;

/// (README file, light baseline, dark baseline)
pub const SCREENSHOTS: [(&str, &str, &str); 3] = [
    ("meter", "meter-light-normal", "meter-dark-normal"),
    ("settings", "settings-light-normal", "settings-dark-normal"),
    ("meter-es", "meter-light-normal-es", "meter-dark-normal-es"),
];

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn baseline(name: &str) -> Result<(Image, Vec<u8>), String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("baselines").join(format!("{name}.png"));
    let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok((Image::load(&path)?, bytes))
}

/// The SVG for one screen, from its two baselines.
pub fn svg(light: &str, dark: &str) -> Result<String, String> {
    let ((image, light_png), (_, dark_png)) = (baseline(light)?, baseline(dark)?);
    let (width, height) = (image.width, image.height);
    let picture = |class: &str, png: &[u8]| {
        format!(
            r#"<image class="{class}" width="{width}" height="{height}" href="data:image/png;base64,{}"/>"#,
            STANDARD.encode(png)
        )
    };
    Ok(format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#,
            "<style>.dark{{display:none}}@media (prefers-color-scheme: dark){{.light{{display:none}}.dark{{display:inline}}}}</style>",
            "{light}{dark}</svg>\n"
        ),
        w = width,
        h = height,
        light = picture("light", &light_png),
        dark = picture("dark", &dark_png),
    ))
}

/// Writes every SVG (when updating) or says which ones differ from their baselines.
pub fn check_all() -> Result<(), String> {
    let folder = repository().join("assets").join("screenshots");
    let mut stale = Vec::new();
    for (file, light, dark) in SCREENSHOTS {
        let expected = svg(light, dark)?;
        let path = folder.join(format!("{file}.svg"));
        if updating() {
            std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
            std::fs::write(&path, expected).map_err(|error| error.to_string())?;
        } else if std::fs::read_to_string(&path).ok().as_deref() != Some(expected.as_str()) {
            stale.push(file);
        }
    }
    if stale.is_empty() {
        Ok(())
    } else {
        Err(format!("README screenshots out of date: {stale:?}; rerun with CLAUDEMETER_UPDATE_BASELINES=1"))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn readme_screenshots_match_the_baselines() {
        super::check_all().unwrap();
    }
}
