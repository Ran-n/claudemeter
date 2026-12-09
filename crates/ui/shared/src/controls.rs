/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.357269
+ Revised: 	2026/12/09 17:10:30.357269
*/

//! Small building blocks used by several screens.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Div, ParentElement, SharedString, Styled, div};

/// A heading over a block of content.
pub fn section_title(title: impl Into<SharedString>, cx: &App) -> Div {
    div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(cx.theme().foreground).child(title.into())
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
