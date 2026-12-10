/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.544522
+ Revised: 	2026/12/10 08:01:57.303224
*/

//! The app's look: its own light and dark palettes (`assets/theme/claudemeter.json`, drawn from
//! the app icon's slate, green and gold) over the kit's defaults, which fill any colour left out.

use std::rc::Rc;

use gpui_kit::component::theme::{Theme, ThemeMode as KitThemeMode, ThemeSet};
use gpui_kit::{App, Window};
use settings::ThemeMode;

const PALETTE: &str = include_str!("../../../../assets/theme/claudemeter.json");

/// Applies the chosen theme; `System` follows the window's appearance.
pub fn apply_theme(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    install_palette(cx);
    match mode {
        ThemeMode::System => Theme::sync_system_appearance(window, cx),
        ThemeMode::Light => Theme::change(KitThemeMode::Light, window, cx),
        ThemeMode::Dark => Theme::change(KitThemeMode::Dark, window, cx),
    }
}

/// Makes the app's palettes the ones the kit loads for light and dark; once is enough.
fn install_palette(cx: &mut App) {
    let theme = Theme::global_mut(cx);
    if theme.light_theme.name.starts_with("claudemeter") {
        return;
    }
    match palette() {
        Ok(set) => {
            for config in set.themes {
                if config.mode.is_dark() {
                    theme.dark_theme = Rc::new(config);
                } else {
                    theme.light_theme = Rc::new(config);
                }
            }
        }
        Err(error) => {
            tracing::error!(target: "claudemeter::theme", %error, "palette unreadable, using the kit's colours")
        }
    }
}

fn palette() -> Result<ThemeSet, serde_json::Error> {
    serde_json::from_str(PALETTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A colour of the light palette, as the JSON writes it.
    fn light(key: &str) -> (f64, f64, f64) {
        let palette: serde_json::Value = serde_json::from_str(PALETTE).unwrap();
        let hex = palette["themes"][0]["colors"][key].as_str().unwrap().trim_start_matches('#').to_owned();
        let channel = |range: std::ops::Range<usize>| f64::from(u8::from_str_radix(&hex[range], 16).unwrap()) / 255.;
        (channel(0..2), channel(2..4), channel(4..6))
    }

    /// WCAG 2.x contrast ratio of two sRGB colours.
    fn contrast(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
        let luminance = |(r, g, b): (f64, f64, f64)| {
            let linear = |c: f64| if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
            0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
        };
        let (lighter, darker) = (luminance(a).max(luminance(b)), luminance(a).min(luminance(b)));
        (lighter + 0.05) / (darker + 0.05)
    }

    const WHITE: (f64, f64, f64) = (1., 1., 1.);

    #[test]
    fn white_text_on_the_light_danger_reaches_text_contrast() {
        assert!(contrast(WHITE, light("danger.background")) >= 4.5);
    }

    #[test]
    fn danger_text_on_the_light_page_reaches_text_contrast() {
        assert!(contrast(light("danger.background"), light("background")) >= 4.5);
    }

    #[test]
    fn the_light_warning_fill_reaches_non_text_contrast_on_the_track() {
        assert!(contrast(light("warning.background"), light("muted.background")) >= 3.);
    }

    #[test]
    fn the_light_success_fill_reaches_non_text_contrast_on_the_track() {
        assert!(contrast(light("success.background"), light("muted.background")) >= 3.);
    }

    #[test]
    fn the_light_success_text_reaches_text_contrast_on_a_panel() {
        assert!(contrast(light("success.background"), WHITE) >= 4.5);
    }

    #[test]
    fn the_palette_has_a_light_and_a_dark_theme() {
        let set = palette().unwrap();
        let modes: Vec<bool> = set.themes.iter().map(|theme| theme.mode.is_dark()).collect();
        assert_eq!(modes, [false, true]);
        assert!(set.themes.iter().all(|theme| theme.name.starts_with("claudemeter")));
    }
}
