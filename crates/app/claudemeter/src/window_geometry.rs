/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:39:39.272800
+ Revised: 	2026/12/10 16:32:37.983997
*/

//! Where and how big the window opens, and the test driver's cloaked window. The window's life
//! (opening, hiding, coming back) is in `app_window`.

use gpui_kit::{App, Bounds, Pixels, Point, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};
use settings::{WINDOW_LAYOUT, WindowPlacement};

/// A wide, low window: the limits' gauges sit side by side and fit without scrolling.
const DEFAULT_SIZE: (f32, f32) = (560., 380.);
const MIN_SIZE: (f32, f32) = (460., 340.);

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

/// Where a new window goes when there is no usable saved place: near the main screen's corner.
const DEFAULT_ORIGIN: (f32, f32) = (80., 60.);
/// How much of the saved title bar must be on a screen for the saved place to be used: enough to
/// grab it. Less, and the screen it was on is gone (unplugged, or the layout changed).
const VISIBLE_GRIP: (f32, f32) = (100., 20.);

/// The options for a new window: the saved place and size when still on a connected screen
/// (`screens`, the main one first), otherwise the default place.
pub fn window_options(
    placement: Option<WindowPlacement>,
    visibility: Visibility,
    screens: &[Bounds<Pixels>],
) -> WindowOptions {
    let bounds = match placement {
        Some(saved) => {
            // A size chosen for an older layout (the tall column) doesn't fit this one: the
            // window reopens where it was, at the default size.
            let (width, height) = if saved.layout < WINDOW_LAYOUT || saved.width < MIN_SIZE.0 {
                DEFAULT_SIZE
            } else {
                (saved.width, saved.height.max(MIN_SIZE.1))
            };
            let origin = if is_on_a_screen(&saved, width, screens) {
                point(px(saved.x), px(saved.y))
            } else {
                default_origin(screens)
            };
            let rectangle = Bounds::new(origin, size(px(width), px(height)));
            if saved.maximized { WindowBounds::Maximized(rectangle) } else { WindowBounds::Windowed(rectangle) }
        }
        None => {
            WindowBounds::Windowed(Bounds::new(default_origin(screens), size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1))))
        }
    };
    WindowOptions {
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(MIN_SIZE.0), px(MIN_SIZE.1))),
        // The header is the title bar: it drags the window and holds the close button.
        titlebar: Some(TitlebarOptions {
            title: Some("claudemeter".into()),
            appears_transparent: true,
            ..Default::default()
        }),
        app_id: Some("claudemeter".into()),
        show: visibility == Visibility::Shown,
        focus: visibility == Visibility::Shown,
        ..Default::default()
    }
}

/// The connected screens' areas, the main one first.
pub fn screens(cx: &App) -> Vec<Bounds<Pixels>> {
    let main = cx.primary_display().map(|display| display.bounds());
    main.into_iter().chain(cx.displays().iter().map(|display| display.bounds())).collect()
}

/// Whether enough of the saved title bar lies on one of `screens` to grab it. With no screens
/// known, the saved place is trusted.
fn is_on_a_screen(saved: &WindowPlacement, width: f32, screens: &[Bounds<Pixels>]) -> bool {
    let title_bar = Bounds::new(point(px(saved.x), px(saved.y)), size(px(width), px(VISIBLE_GRIP.1)));
    screens.is_empty()
        || screens.iter().any(|screen| {
            let shared = screen.intersect(&title_bar);
            f32::from(shared.size.width) >= VISIBLE_GRIP.0 && f32::from(shared.size.height) >= VISIBLE_GRIP.1
        })
}

fn default_origin(screens: &[Bounds<Pixels>]) -> Point<Pixels> {
    let corner = screens.first().map_or(point(px(0.), px(0.)), |main| main.origin);
    point(corner.x + px(DEFAULT_ORIGIN.0), corner.y + px(DEFAULT_ORIGIN.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED: WindowPlacement =
        WindowPlacement { x: 30., y: 40., width: 600., height: 420., maximized: false, layout: WINDOW_LAYOUT };

    #[test]
    fn a_window_opens_where_it_was() {
        let expected = Bounds::new(point(px(30.), px(40.)), size(px(600.), px(420.)));
        let options = window_options(Some(SAVED), Visibility::Shown, &[]);
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
        assert!(options.show && options.focus);
        let maximized = window_options(Some(WindowPlacement { maximized: true, ..SAVED }), Visibility::Shown, &[]);
        assert_eq!(maximized.window_bounds, Some(WindowBounds::Maximized(expected)));
    }

    #[test]
    fn a_saved_height_below_the_minimum_is_raised() {
        let options = window_options(Some(WindowPlacement { height: 1., ..SAVED }), Visibility::Cloaked, &[]);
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
            let options = window_options(Some(old), Visibility::Shown, &[]);
            assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)), "{width}");
        }
        let narrow = WindowPlacement { width: 300., ..SAVED };
        let options = window_options(Some(narrow), Visibility::Shown, &[]);
        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(expected)));
    }

    #[test]
    fn a_place_on_a_screen_that_is_gone_moves_to_the_main_screen() {
        let main = Bounds::new(point(px(0.), px(0.)), size(px(1920.), px(1080.)));
        let unplugged = WindowPlacement { x: 2500., y: 100., ..SAVED };
        let options = window_options(Some(unplugged), Visibility::Shown, &[main]);
        let Some(WindowBounds::Windowed(bounds)) = options.window_bounds else { panic!("windowed") };
        assert_eq!(bounds.origin, point(px(80.), px(60.)));
        assert_eq!(bounds.size, size(px(600.), px(420.)));
        let kept = window_options(Some(SAVED), Visibility::Shown, &[main]);
        let Some(WindowBounds::Windowed(bounds)) = kept.window_bounds else { panic!("windowed") };
        assert_eq!(bounds.origin, point(px(30.), px(40.)));
    }
}
