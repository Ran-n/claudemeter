/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.432955
+ Revised: 	2026/12/10 12:19:37.868881
*/

//! The shell's entity: follows the theme and the on-top setting, saves where the window is,
//! and shows the current tab under the header, the notice and the update banner.

use std::time::Duration;

use desktop::Stacking;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Task, Window,
    WindowBounds, div,
};
use meter_ui::MeterView;
use session::Session;
use settings::{Page, ThemeMode, WindowPlacement};
use settings_ui::SettingsView;
use ui::apply_theme;
use updates_ui::Updater;

use crate::{header, notice_bar, on_top};

/// Window moves are saved once they stop for this long.
const PLACEMENT_SAVE_DELAY: Duration = Duration::from_millis(500);

/// The window's root: the header, the notice, the update banner and the page under them.
pub struct Workspace {
    pub(crate) session: Entity<Session>,
    pub(crate) updater: Entity<Updater>,
    meter: Entity<MeterView>,
    settings: Entity<SettingsView>,
    applied_theme: Option<ThemeMode>,
    applied_stacking: Option<Stacking>,
    placement_save: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(
        session: Entity<Session>,
        updater: Entity<Updater>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let meter = cx.new(|cx| MeterView::new(session.clone(), cx));
        let settings = cx.new(|cx| SettingsView::new(session.clone(), updater.clone(), cx));
        let subscriptions = vec![
            cx.observe_in(&session, window, |this: &mut Self, _, window, cx| this.sync_window(window, cx)),
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                this.applied_theme = None;
                this.sync_window(window, cx);
            }),
            cx.observe(&updater, |_, _, cx| cx.notify()),
            cx.observe_window_bounds(window, |this: &mut Self, window, cx| this.schedule_placement_save(window, cx)),
        ];
        let mut workspace = Self {
            session,
            updater,
            meter,
            settings,
            applied_theme: None,
            applied_stacking: None,
            placement_save: None,
            _subscriptions: subscriptions,
        };
        workspace.sync_window(window, cx);
        workspace
    }

    pub(crate) fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| session.update_settings(|settings| settings.page = page, cx));
    }

    /// Applies the theme and the on-top setting when they changed.
    fn sync_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (mode, stacking) = {
            let settings = self.session.read(cx).settings();
            let stacking = if settings.meter.always_on_top { Stacking::OnTop } else { Stacking::Normal };
            (settings.theme, stacking)
        };
        if self.applied_theme != Some(mode) {
            apply_theme(mode, Some(window), cx);
            self.applied_theme = Some(mode);
        }
        if self.applied_stacking != Some(stacking) {
            on_top::apply(window, stacking);
            self.applied_stacking = Some(stacking);
        }
        cx.notify();
    }

    /// Saves where the window is once it has stopped moving, so a drag doesn't write the file many times.
    fn schedule_placement_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let placement = placement_of(window.window_bounds());
        self.placement_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PLACEMENT_SAVE_DELAY).await;
            if this.update(cx, |workspace, cx| workspace.save_placement(placement, cx)).is_err() {
                tracing::debug!(target: "claudemeter::workspace", "window closed before its placement was saved");
            }
        }));
    }

    fn save_placement(&mut self, placement: WindowPlacement, cx: &mut Context<Self>) {
        self.session
            .update(cx, |session, cx| session.update_settings(|settings| settings.window = Some(placement), cx));
    }
}

/// Notes where the window is in the settings held in memory, without saving: for a window going
/// away as the app quits, whose save on quit writes it.
pub fn note_placement(session: &Entity<Session>, window: &Window, cx: &mut App) {
    let placement = placement_of(window.window_bounds());
    session.update(cx, |session, _| session.note_window(placement));
}

/// Saves where the window is at once, for a window about to go.
pub fn save_placement(session: &Entity<Session>, window: &Window, cx: &mut App) {
    let placement = placement_of(window.window_bounds());
    session.update(cx, |session, cx| session.update_settings(|settings| settings.window = Some(placement), cx));
}

fn placement_of(bounds: WindowBounds) -> WindowPlacement {
    let (rectangle, maximized) = match bounds {
        WindowBounds::Windowed(rectangle) => (rectangle, false),
        WindowBounds::Maximized(rectangle) | WindowBounds::Fullscreen(rectangle) => (rectangle, true),
    };
    WindowPlacement {
        x: rectangle.origin.x.into(),
        y: rectangle.origin.y.into(),
        width: rectangle.size.width.into(),
        height: rectangle.size.height.into(),
        maximized,
        layout: settings::WINDOW_LAYOUT,
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let (page, language) = (session.settings().shown_page(), session.language());
        let content = if page.shows_usage() {
            self.meter.clone().into_any_element()
        } else {
            self.settings.clone().into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(header::render(self, page, cx))
            .children(notice_bar::render(self, cx))
            .children(updates_ui::banner(&self.updater, language, cx))
            .child(div().flex_1().min_h_0().child(content))
    }
}
