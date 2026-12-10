/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.322717
+ Revised: 	2026/12/10 09:39:37.877462
*/

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, IconName, Sizable};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use session::Notice;
use settings::Language;
use ui::{Text, tr};

use crate::Workspace;

/// A banner over the content while there is a problem to see; `None` otherwise.
pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Option<AnyElement> {
    let session = workspace.session.read(cx);
    let language = session.language();
    let message = message(session.notice()?, language);
    let entity = workspace.session.clone();
    Some(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .px_4()
            .py_2()
            .text_sm()
            .bg(cx.theme().danger)
            .text_color(cx.theme().danger_foreground)
            .child(message)
            .child(
                Button::new("dismiss-notice")
                    .xsmall()
                    .ghost()
                    .icon(IconName::Close)
                    .label(tr(language, Text::Dismiss))
                    .on_click(move |_, _, cx| entity.update(cx, |session, cx| session.dismiss_notice(cx))),
            )
            .into_any_element(),
    )
}

pub fn message(notice: &Notice, language: Language) -> String {
    match notice {
        Notice::SettingsNotSaved => tr(language, Text::SettingsNotSaved).to_owned(),
        Notice::SettingsDamaged => tr(language, Text::SettingsDamaged).to_owned(),
        Notice::SettingsUnreadable => tr(language, Text::SettingsUnreadable).to_owned(),
        Notice::LogsUnavailable => tr(language, Text::LogsUnavailable).to_owned(),
    }
}
