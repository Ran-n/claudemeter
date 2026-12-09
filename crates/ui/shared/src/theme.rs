/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.544522
+ Revised: 	2026/12/09 18:03:37.447104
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

    #[test]
    fn the_palette_has_a_light_and_a_dark_theme() {
        let set = palette().unwrap();
        let modes: Vec<bool> = set.themes.iter().map(|theme| theme.mode.is_dark()).collect();
        assert_eq!(modes, [false, true]);
        assert!(set.themes.iter().all(|theme| theme.name.starts_with("claudemeter")));
    }
}
