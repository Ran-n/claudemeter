/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.357269
+ Revised: 	2026/12/10 08:01:56.906982
*/

//! Small building blocks used by several screens.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, div, px};

/// A heading over a block of content.
pub fn section_title(title: impl Into<SharedString>, cx: &App) -> Div {
    div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(cx.theme().foreground).child(title.into())
}

/// A group of a page: a softly raised panel in the theme's panel colour.
pub fn panel(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .p_3()
        .rounded(theme.radius_lg)
        .bg(theme.group_box)
        .border_1()
        .border_color(theme.border)
}

/// Panels side by side, each at least `basis` pixels wide and sharing the room; the next one
/// wraps under the row when the window is too narrow for it.
pub fn side_by_side(panels: impl IntoIterator<Item = AnyElement>, basis: f32) -> AnyElement {
    let column = |panel| div().flex_grow(1.).flex_basis(px(basis)).min_w_0().child(panel);
    div().flex().flex_wrap().gap_2().children(panels.into_iter().map(column)).into_any_element()
}

/// A quiet centred message for panels with nothing to show yet.
pub fn empty_state(message: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .p_6()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(message.into())
}
