/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.216672
+ Revised: 	2026/12/10 08:01:57.839153
*/

//! The header: the usage tabs on the left; Settings and hide-to-tray as icons on the right.

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Disableable, IconName, Selectable, Sizable};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use settings::Page;
use ui::{Text, tr};

use crate::Workspace;

pub fn render(workspace: &Workspace, current: Page, cx: &mut Context<Workspace>) -> AnyElement {
    let tabs = tabs(workspace, current, cx);
    let buttons = buttons(workspace, current, cx);
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_2()
        .py_1()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(div().flex().items_center().gap_0p5().children(tabs))
        .child(div().flex().items_center().gap_1().children(buttons))
        .into_any_element()
}

fn tabs(workspace: &Workspace, current: Page, cx: &mut Context<Workspace>) -> Vec<Button> {
    let session = workspace.session.read(cx);
    let language = session.language();
    let show_breakdown = session.settings().meter.show_breakdown;
    TABS.into_iter()
        .filter(|(page, _)| *page != Page::Activity || show_breakdown)
        .map(|(page, text)| {
            Button::new(("page", page as usize))
                .ghost()
                .small()
                .label(tr(language, text))
                .selected(page == current)
                .on_click(cx.listener(move |workspace, _, _, cx| workspace.show(page, cx)))
        })
        .collect()
}

/// Settings, then hide-to-tray, as icons.
fn buttons(workspace: &Workspace, current: Page, cx: &mut Context<Workspace>) -> [Button; 2] {
    let session = workspace.session.read(cx);
    let (language, has_tray) = (session.language(), session.has_tray());
    let settings = Button::new("page-settings")
        .ghost()
        .small()
        .icon(IconName::Settings)
        .tooltip(tr(language, Text::NavSettings))
        .accessibility_label(tr(language, Text::NavSettings))
        .selected(current == Page::Settings)
        .on_click(cx.listener(|workspace, _, _, cx| workspace.show(Page::Settings, cx)));
    let hider = workspace.session.clone();
    let hide = Button::new("hide-to-tray")
        .ghost()
        .small()
        .icon(IconName::Minimize)
        .tooltip(tr(language, if has_tray { Text::HideToTray } else { Text::NoTray }))
        .accessibility_label(tr(language, if has_tray { Text::HideToTray } else { Text::NoTray }))
        .disabled(!has_tray)
        .on_click(move |_, _, cx| hider.update(cx, |session, cx| session.request_hide(cx)));
    [settings, hide]
}

/// The usage tabs, left to right; Activity only while the breakdown is shown.
const TABS: [(Page, Text); 4] = [
    (Page::Meter, Text::NavMeter),
    (Page::Credits, Text::NavCredits),
    (Page::Resets, Text::NavResets),
    (Page::Activity, Text::NavActivity),
];
