/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.357269
+ Revised: 	2026/12/09 18:03:37.211979
*/

//! Small building blocks used by several screens.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Div, ParentElement, SharedString, Styled, div};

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
