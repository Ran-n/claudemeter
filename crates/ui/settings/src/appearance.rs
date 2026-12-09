/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.108610
+ Revised: 	2026/12/09 17:10:30.108610
*/

use gpui_kit::component::Selectable;
use gpui_kit::component::button::{Button, ButtonGroup};
use gpui_kit::{AnyElement, Context, IntoElement};
use settings::{Language, ThemeMode};
use ui::{Text, tr};

use crate::SettingsView;

pub fn theme(view: &SettingsView, language: Language, cx: &mut Context<SettingsView>) -> AnyElement {
    let current = view.session.read(cx).settings().theme;
    let choices = [
        (ThemeMode::System, Text::ThemeSystem),
        (ThemeMode::Light, Text::ThemeLight),
        (ThemeMode::Dark, Text::ThemeDark),
    ];
    let buttons = choices.map(|(mode, label)| {
        let session = view.session.clone();
        Button::new(("theme", mode as usize)).label(tr(language, label)).selected(mode == current).on_click(
            move |_, _, cx| {
                session.update(cx, |session, cx| session.update_settings(|settings| settings.theme = mode, cx));
            },
        )
    });
    ButtonGroup::new("theme-group").outline().children(buttons).into_any_element()
}

pub fn language(view: &SettingsView, shown_in: Language, cx: &mut Context<SettingsView>) -> AnyElement {
    let current = view.session.read(cx).settings().language;
    let choices = [
        (None, Text::LanguageSystem),
        (Some(Language::English), Text::LanguageEnglish),
        (Some(Language::Spanish), Text::LanguageSpanish),
    ];
    let buttons = choices.into_iter().enumerate().map(|(index, (choice, label))| {
        let session = view.session.clone();
        Button::new(("language", index)).label(tr(shown_in, label)).selected(choice == current).on_click(
            move |_, _, cx| {
                session.update(cx, |session, cx| session.update_settings(|settings| settings.language = choice, cx));
            },
        )
    });
    ButtonGroup::new("language-group").outline().children(buttons).into_any_element()
}
