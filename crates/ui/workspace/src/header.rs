/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.216672
+ Revised: 	2026/12/09 17:10:31.216672
*/

//! The header: the app's name, the two pages, and the hide-to-tray button.

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Disableable, IconName, Selectable, Sizable};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use settings::Page;
use ui::{Text, tr};

use crate::Workspace;

pub fn render(workspace: &Workspace, current: Page, cx: &mut Context<Workspace>) -> AnyElement {
    let session = workspace.session.read(cx);
    let language = session.language();
    let page_button = |page: Page, icon: IconName, text: Text| {
        Button::new(("page", page as usize))
            .ghost()
            .small()
            .icon(icon)
            .label(tr(language, text))
            .selected(page == current)
            .on_click(cx.listener(move |workspace, _, _, cx| workspace.show(page, cx)))
    };
    let pages = [
        page_button(Page::Meter, IconName::ChartPie, Text::NavMeter),
        page_button(Page::Settings, IconName::Settings, Text::NavSettings),
    ];
    let has_tray = session.has_tray();
    let hider = workspace.session.clone();
    let hide = Button::new("hide-to-tray")
        .ghost()
        .xsmall()
        .icon(IconName::Minimize)
        .tooltip(tr(language, if has_tray { Text::HideToTray } else { Text::NoTray }))
        .disabled(!has_tray)
        .on_click(move |_, _, cx| hider.update(cx, |session, cx| session.request_hide(cx)));
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_2()
        .py_1()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(div().flex().items_center().gap_1().children(pages))
        .child(hide)
        .into_any_element()
}
