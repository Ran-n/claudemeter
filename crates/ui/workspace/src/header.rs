/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.216672
+ Revised: 	2026/12/10 18:03:53.665765
*/

//! The header, which is also the window's title bar: the usage tabs on the left; Settings,
//! hide-to-tray and close as icons on the right; the empty stretch between them drags the window.

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Disableable, IconName, Selectable, Sizable};
use gpui_kit::{AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, WindowControlArea, div};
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
        // More room above: the window's top edge resizes, and its band reaches past `py_1`.
        .pt_2()
        .pb_1()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(div().flex().items_center().gap_0p5().children(tabs))
        // Only the empty stretch drags: a drag area under the tabs would take their clicks.
        .child(div().id("drag-window").flex_1().self_stretch().window_control_area(WindowControlArea::Drag))
        .child(div().flex().items_center().gap_1().children(buttons).child(close(workspace, cx)))
        .into_any_element()
}

/// The close button: the system's own close, so it goes the way the window's close goes (to the
/// tray when that setting is on).
fn close(workspace: &Workspace, cx: &mut Context<Workspace>) -> AnyElement {
    let language = workspace.session.read(cx).language();
    div()
        .id("close-window")
        .window_control_area(WindowControlArea::Close)
        .child(
            Button::new("close-window-button")
                .ghost()
                .small()
                .icon(IconName::WindowClose)
                // Out of the tab order, as the system's own title bar buttons are: the mouse reaches
                // it through the window control area, the keyboard closes with Alt+F4.
                .tab_stop(false)
                .tooltip(tr(language, Text::CloseWindow))
                .accessibility_label(tr(language, Text::CloseWindow)),
        )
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
