/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.234387
+ Revised: 	2026/12/09 17:10:30.234387
*/

//! Settings › System: staying in the tray and starting at logon.

use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Disableable};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use session::LogonChoice;
use settings::Language;
use ui::{Text, tr};

use crate::SettingsView;

pub fn render(view: &SettingsView, language: Language, cx: &mut Context<SettingsView>) -> AnyElement {
    let session = view.session.read(cx);
    let (system, has_tray) = (session.settings().system, session.has_tray());
    let (is_changing, has_failed) = (session.is_changing_logon(), session.has_logon_failed());
    let closer = view.session.clone();
    let close_to_tray = Switch::new("close-to-tray")
        .checked(system.close_to_tray && has_tray)
        .label(tr(language, Text::CloseToTray))
        .disabled(!has_tray)
        .on_click(move |&on, _, cx| {
            closer.update(cx, |session, cx| session.update_settings(|s| s.system.close_to_tray = on, cx));
        });
    let starter = view.session.clone();
    let logon = Switch::new("start-at-logon")
        .checked(system.start_at_logon)
        .label(tr(language, if has_tray { Text::StartAtLogonTray } else { Text::StartAtLogon }))
        .disabled(is_changing)
        .on_click(move |&on, _, cx| {
            let choice = if on { LogonChoice::On } else { LogonChoice::Off };
            starter.update(cx, |session, cx| session.switch_start_at_logon(choice, cx));
        });
    let note = |text: Text, color| div().text_sm().text_color(color).child(tr(language, text));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(close_to_tray)
        .children((!has_tray).then(|| note(Text::NoTray, cx.theme().muted_foreground)))
        .child(logon)
        .children(has_failed.then(|| note(Text::LogonFailed, cx.theme().danger)))
        .into_any_element()
}
