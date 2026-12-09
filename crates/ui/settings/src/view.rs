/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.280480
+ Revised: 	2026/12/09 17:10:30.280480
*/

//! The settings page's entity: one scrolling column of sections.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled,
    Subscription, Window, div,
};
use session::Session;
use ui::{Text, section_title, tr};
use updates_ui::Updater;

use crate::{about, appearance, meter, system};

pub struct SettingsView {
    pub(crate) session: Entity<Session>,
    pub(crate) updater: Entity<Updater>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    pub fn new(session: Entity<Session>, updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
        let subscriptions =
            vec![cx.observe(&session, |_, _, cx| cx.notify()), cx.observe(&updater, |_, _, cx| cx.notify())];
        Self { session, updater, _subscriptions: subscriptions }
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let language = self.session.read(cx).language();
        let section = |title: Text, body: gpui_kit::AnyElement, cx: &mut Context<Self>| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .pb_4()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(section_title(tr(language, title), cx))
                .child(body)
        };
        let meter = meter::render(self, language, cx);
        let appearance = appearance::theme(self, language, cx);
        let languages = appearance::language(self, language, cx);
        let system = system::render(self, language, cx);
        let updates = updates_ui::section(&self.updater, language, cx);
        let about = about::render(language, self.updater.read(cx).build(), window, cx);
        div().id("settings").size_full().overflow_y_scroll().child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(section(Text::SectionMeter, meter, cx))
                .child(section(Text::SectionAppearance, appearance, cx))
                .child(section(Text::SectionLanguage, languages, cx))
                .child(section(Text::SectionSystem, system, cx))
                .child(section(Text::SectionUpdates, updates, cx))
                .child(section(Text::SectionAbout, about, cx)),
        )
    }
}
