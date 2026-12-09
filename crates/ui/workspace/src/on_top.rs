/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.380272
+ Revised: 	2026/12/09 17:10:31.380272
*/

//! Keeps the window above others while the setting is on. GPUI has no switch for an ordinary
//! window, so the native window gets it through the `desktop` crate.

use desktop::Stacking;
use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn apply(window: &Window, stacking: Stacking) {
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => {
            if let Err(error) = desktop::set_stacking(handle.hwnd.get(), stacking) {
                tracing::error!(target: "claudemeter::workspace", %error, ?stacking, "the window's stacking wasn't changed");
            }
        }
        _ => {
            tracing::warn!(target: "claudemeter::workspace", "keeping the window on top isn't supported on this system")
        }
    }
}
