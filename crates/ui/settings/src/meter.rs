/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.185717
+ Revised: 	2026/12/09 17:10:30.185717
*/

//! Settings › Usage: how often to refresh, staying on top, the weekly breakdown.

use gpui_kit::component::button::{Button, ButtonGroup};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Selectable};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use settings::Language;
use ui::{Text, tr};

use crate::SettingsView;

/// The intervals offered, in minutes; all inside `usage::REFRESH_MINUTES_RANGE`.
pub const REFRESH_CHOICES: [u32; 5] = [1, 5, 15, 30, 60];

pub fn render(view: &SettingsView, language: Language, cx: &mut Context<SettingsView>) -> AnyElement {
    let preferences = view.session.read(cx).settings().meter;
    let buttons = REFRESH_CHOICES.map(|minutes| {
        let session = view.session.clone();
        Button::new(("refresh-every", minutes as usize))
            .label(minutes.to_string())
            .selected(preferences.refresh_minutes == minutes)
            .on_click(move |_, _, cx| {
                session.update(cx, |session, cx| session.update_settings(|s| s.meter.refresh_minutes = minutes, cx));
            })
    });
    let on_top = view.session.clone();
    let breakdown = view.session.clone();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().text_sm().child(tr(language, Text::RefreshEvery)))
        .child(ButtonGroup::new("refresh-group").outline().children(buttons))
        .child(
            Switch::new("always-on-top")
                .checked(preferences.always_on_top)
                .label(tr(language, Text::AlwaysOnTop))
                .on_click(move |&on, _, cx| {
                    on_top.update(cx, |session, cx| session.update_settings(|s| s.meter.always_on_top = on, cx));
                }),
        )
        .child(
            Switch::new("show-breakdown")
                .checked(preferences.show_breakdown)
                .label(tr(language, Text::ShowBreakdown))
                .on_click(move |&on, _, cx| {
                    breakdown.update(cx, |session, cx| session.update_settings(|s| s.meter.show_breakdown = on, cx));
                }),
        )
        .child(div().text_xs().text_color(cx.theme().muted_foreground).child(tr(language, Text::UnofficialNote)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_is_an_allowed_interval() {
        assert!(REFRESH_CHOICES.iter().all(|minutes| usage::REFRESH_MINUTES_RANGE.contains(minutes)));
        assert!(REFRESH_CHOICES.contains(&settings::DEFAULT_REFRESH_MINUTES));
    }
}
