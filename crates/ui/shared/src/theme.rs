/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.544522
+ Revised: 	2026/12/09 17:10:30.544522
*/

use gpui_kit::component::theme::{Theme, ThemeMode as KitThemeMode};
use gpui_kit::{App, Window};
use settings::ThemeMode;

/// Applies the chosen theme; `System` follows the window's appearance.
pub fn apply_theme(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    match mode {
        ThemeMode::System => Theme::sync_system_appearance(window, cx),
        ThemeMode::Light => Theme::change(KitThemeMode::Light, window, cx),
        ThemeMode::Dark => Theme::change(KitThemeMode::Dark, window, cx),
    }
}
