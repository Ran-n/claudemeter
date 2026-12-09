/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.280480
+ Revised: 	2026/12/09 22:47:57.711370
*/

//! The settings page's entity: its own tabs, General and Appearance (each two panels side by side
//! that stack when narrow), Updates and About.

use gpui_kit::component::Selectable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Subscription, Window, div, px,
};
use session::Session;
use settings::{Language, SettingsTab};
use ui::{Text, panel, section_title, tr};
use updates_ui::Updater;

use crate::{about, appearance, meter, system};

/// Narrowest a column gets before the second one moves under the first.
const COLUMN_BASIS: f32 = 230.;

/// The tabs inside Settings, left to right.
const TABS: [(SettingsTab, Text); 4] = [
    (SettingsTab::General, Text::SettingsGeneral),
    (SettingsTab::Appearance, Text::SectionAppearance),
    (SettingsTab::Updates, Text::SectionUpdates),
    (SettingsTab::About, Text::SectionAbout),
];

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

    fn tab_bar(&self, language: Language, current: SettingsTab, cx: &mut Context<Self>) -> AnyElement {
        let buttons = TABS.map(|(tab, text)| {
            let session = self.session.clone();
            Button::new(("settings-tab", tab as usize))
                .ghost()
                .small()
                .label(tr(language, text))
                .selected(tab == current)
                .on_click(move |_, _, cx| {
                    session
                        .update(cx, |session, cx| session.update_settings(|settings| settings.settings_tab = tab, cx));
                })
        });
        div()
            .flex()
            .gap_1()
            .px_2()
            .py_1()
            .border_b_1()
            .border_color(cx.theme().border)
            .children(buttons)
            .into_any_element()
    }

    /// Usage beside system.
    fn general(&self, language: Language, cx: &mut Context<Self>) -> AnyElement {
        let usage = section(language, Text::SectionMeter, meter::render(self, language, cx), cx);
        let system = section(language, Text::SectionSystem, system::render(self, language, cx), cx);
        columns([usage, system])
    }

    /// Theme beside language.
    fn appearance(&self, language: Language, cx: &mut Context<Self>) -> AnyElement {
        let theme = section(language, Text::SectionAppearance, appearance::theme(self, language, cx), cx);
        let languages = section(language, Text::SectionLanguage, appearance::language(self, language, cx), cx);
        columns([theme, languages])
    }
}

fn section(language: Language, title: Text, body: AnyElement, cx: &mut Context<SettingsView>) -> AnyElement {
    panel(cx).child(section_title(tr(language, title), cx)).child(body).into_any_element()
}

/// Panels side by side, as wide as the room allows; the second moves under the first when narrow.
fn columns<const N: usize>(panels: [AnyElement; N]) -> AnyElement {
    let column = |panel| div().flex_grow(1.).flex_basis(px(COLUMN_BASIS)).min_w_0().child(panel);
    div().flex().flex_wrap().gap_2().children(panels.map(column)).into_any_element()
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (language, tab) = {
            let session = self.session.read(cx);
            (session.language(), session.settings().settings_tab)
        };
        let body = match tab {
            SettingsTab::General => self.general(language, cx),
            SettingsTab::Appearance => self.appearance(language, cx),
            SettingsTab::Updates => {
                section(language, Text::SectionUpdates, updates_ui::section(&self.updater, language, cx), cx)
            }
            SettingsTab::About => {
                let about = about::render(language, self.updater.read(cx).build(), window, cx);
                section(language, Text::SectionAbout, about, cx)
            }
        };
        let tab_bar = self.tab_bar(language, tab, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(tab_bar)
            .child(div().id("settings").flex_1().min_h_0().overflow_y_scroll().child(div().p_2().child(body)))
    }
}
