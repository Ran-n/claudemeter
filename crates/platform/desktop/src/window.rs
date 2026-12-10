/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.159082
+ Revised: 	2026/12/10 08:01:55.098902
*/

/// Shows a window that was created hidden, cloaked: it renders (so it can be captured and receive
/// posted messages) but never appears on screen, in the taskbar or in Alt+Tab, and never takes
/// the focus. (It stays on the desktop: GPUI ignores posted clicks on a window beyond its edge.)
/// For the rendered UI tests. `hwnd` is the Win32 window handle; elsewhere nothing happens.
/// A failed cloak is logged, not returned: the window then shows, which the tests tolerate.
pub fn show_hidden(hwnd: isize) {
    if let Err(error) = try_show_hidden(hwnd) {
        tracing::warn!(target: "claudemeter::desktop", %error, "the test window could not be cloaked");
    }
}

/// [`show_hidden`] with the failure returned. Only `DwmSetWindowAttribute`'s result signals
/// failure: `ShowWindow` returns the window's previous visibility, so its result isn't checked.
#[cfg(windows)]
#[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
pub fn try_show_hidden(hwnd: isize) -> std::io::Result<()> {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow};
    let window = hwnd as windows_sys::Win32::Foundation::HWND;
    let cloak: i32 = 1;
    // SAFETY: plain Win32 calls on a window handle owned by this process; the attribute value is
    // a local BOOL that outlives the call, and its size is passed alongside.
    let result = unsafe {
        DwmSetWindowAttribute(window, DWMWA_CLOAK as u32, (&cloak as *const i32).cast(), size_of::<i32>() as u32)
    };
    // An HRESULT: zero is S_OK, anything else is a failure code.
    if result != 0 {
        return Err(std::io::Error::from_raw_os_error(result));
    }
    // SAFETY: as above; a plain show on the same handle.
    unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    Ok(())
}

/// Elsewhere there is no cloaked window to show.
#[cfg(not(windows))]
pub fn try_show_hidden(hwnd: isize) -> std::io::Result<()> {
    let _ = hwnd;
    Ok(())
}

/// Where a window sits among the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stacking {
    /// Above every ordinary window.
    OnTop,
    /// Among the others, as usual.
    Normal,
}

/// Puts the window `hwnd` on top or back among the others. Elsewhere than Windows it reports
/// that it isn't supported.
pub fn set_stacking(hwnd: isize, stacking: Stacking) -> std::io::Result<()> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
    // SAFETY: one Win32 call on a window handle owned by this process; no memory is passed.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
        };
        let after = match stacking {
            Stacking::OnTop => HWND_TOPMOST,
            Stacking::Normal => HWND_NOTOPMOST,
        };
        let window = hwnd as windows_sys::Win32::Foundation::HWND;
        if SetWindowPos(window, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, stacking);
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}
