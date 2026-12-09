/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.375275
+ Revised: 	2026/12/09 17:54:24.354010
*/

//! A usage bar: how full, and in which colour.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, IntoElement, ParentElement, Styled, div, px, relative};
use usage::Severity;

/// From this share the bar turns to the warning colour.
pub const WARNING_FROM: f64 = 75.;
/// From this share the bar turns to the danger colour.
pub const DANGER_FROM: f64 = 90.;
/// How tall a bar is: the session's stands out, the rest stay quiet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thickness {
    Thick,
    Thin,
}

impl Thickness {
    fn height(self) -> f32 {
        match self {
            Self::Thick => 12.,
            Self::Thin => 6.,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarLevel {
    Normal,
    Warning,
    Danger,
}

/// The worse of what the share and the service's own severity say.
pub fn bar_level(percent: f64, severity: Severity) -> BarLevel {
    let by_share = if percent >= DANGER_FROM {
        BarLevel::Danger
    } else if percent >= WARNING_FROM {
        BarLevel::Warning
    } else {
        BarLevel::Normal
    };
    match (by_share, severity) {
        (BarLevel::Danger, _) | (_, Severity::Critical) => BarLevel::Danger,
        (BarLevel::Warning, _) | (_, Severity::Warning) => BarLevel::Warning,
        _ => BarLevel::Normal,
    }
}

/// A rounded track filled to `percent` (0–100).
pub fn render(percent: f64, level: BarLevel, thickness: Thickness, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let fill = match level {
        BarLevel::Normal => theme.success,
        BarLevel::Warning => theme.warning,
        BarLevel::Danger => theme.danger,
    };
    let share = (percent.clamp(0., 100.) / 100.) as f32;
    div()
        .w_full()
        .h(px(thickness.height()))
        .rounded_full()
        .bg(theme.muted)
        .child(div().h_full().w(relative(share)).rounded_full().bg(fill))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_sets_the_colour() {
        assert_eq!(bar_level(10., Severity::Normal), BarLevel::Normal);
        assert_eq!(bar_level(75., Severity::Normal), BarLevel::Warning);
        assert_eq!(bar_level(90., Severity::Normal), BarLevel::Danger);
    }

    #[test]
    fn the_services_severity_can_only_raise_it() {
        assert_eq!(bar_level(10., Severity::Warning), BarLevel::Warning);
        assert_eq!(bar_level(10., Severity::Critical), BarLevel::Danger);
        assert_eq!(bar_level(95., Severity::Warning), BarLevel::Danger);
    }
}
