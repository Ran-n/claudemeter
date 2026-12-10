/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:39:39.272800
+ Revised: 	2026/12/10 09:39:39.272800
*/

//! Where and how big the window opens, and the test driver's cloaked window. The window's life
//! (opening, hiding, coming back) is in `app_window`.

use gpui_kit::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};
use settings::{WINDOW_LAYOUT, WindowPlacement};

/// A wide, low window: the limits' gauges sit side by side and fit without scrolling.
const DEFAULT_SIZE: (f32, f32) = (560., 340.);
const MIN_SIZE: (f32, f32) = (460., 300.);

/// Whether the window can be seen; the test driver's is cloaked unless asked to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Shown,
    Cloaked,
}

/// Shows the test window cloaked: it renders and takes posted clicks, but never appears. Done from
/// a task: showing sends the window messages at once, and GPUI can't handle them while opening it.
pub fn show_cloaked(window: &gpui_kit::Window, cx: &App) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => {
            let handle = handle.hwnd.get();
            cx.spawn(async move |_| desktop::show_hidden(handle)).detach();
        }
        _ => tracing::warn!(target: "claudemeter::driver", "the test window can't be hidden on this system"),
    }
}

pub fn window_options(placement: Option<WindowPlacement>, visibility: Visibility) -> WindowOptions {
    let bounds = match placement {
        Some(saved) => {
            // A size chosen for an older layout (the tall column) doesn't fit this one: the
            // window reopens where it was, at the default size.
            let (width, height) = if saved.layout < WINDOW_LAYOUT || saved.width < MIN_SIZE.0 {
                DEFAULT_SIZE
            } else {
                (saved.width, saved.height.max(MIN_SIZE.1))
            };
            let rectangle = Bounds::new(point(px(saved.x), px(saved.y)), size(px(width), px(height)));
            if saved.maximized { WindowBounds::Maximized(rectangle) } else { WindowBounds::Windowed(rectangle) }
        }
        None => {
            WindowBounds::Windowed(Bounds::new(point(px(80.), px(60.)), size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1))))
        }
    };
    WindowOptions {
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(MIN_SIZE.0), px(MIN_SIZE.1))),
        titlebar: Some(TitlebarOptions { title: Some("claudemeter".into()), ..Default::default() }),
        app_id: Some("claudemeter".into()),
        show: visibility == Visibility::Shown,
        focus: visibility == Visibility::Shown,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED: WindowPlacement =
        WindowPlacement { x: 30., y: 40., width: 600., height: 420., maximized: false, layout: WINDOW_LAYOUT };

    #[test]
    fn a_window_opens_where_it_was() {
        let expected = Bounds::new(point(px(30.), px(40.)), size(px(600.), px(420.)));
        let options = window_options(Some(SAVED), Visibility::Shown);
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
        assert!(options.show && options.focus);
        let maximized = window_options(Some(WindowPlacement { maximized: true, ..SAVED }), Visibility::Shown);
        assert_eq!(maximized.window_bounds, Some(WindowBounds::Maximized(expected)));
    }

    #[test]
    fn a_saved_height_below_the_minimum_is_raised() {
        let options = window_options(Some(WindowPlacement { height: 1., ..SAVED }), Visibility::Cloaked);
        let expected = Bounds::new(point(px(30.), px(40.)), size(px(600.), px(MIN_SIZE.1)));
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
        assert!(!options.show && !options.focus);
    }

    #[test]
    fn a_window_from_the_old_narrow_layout_opens_at_the_default_size() {
        let expected = Bounds::new(point(px(30.), px(40.)), size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1)));
        // Saved before layouts were recorded, wide enough or not.
        for width in [380., 488.] {
            let old = WindowPlacement { width, height: 679., layout: 0, ..SAVED };
            let options = window_options(Some(old), Visibility::Shown);
            assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)), "{width}");
        }
        let narrow = WindowPlacement { width: 300., ..SAVED };
        let options = window_options(Some(narrow), Visibility::Shown);
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
    }
}
