/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:42:17.367078
+ Revised: 	2026/12/10 07:42:17.367078
*/

//! What is where on the screen: windows' places and owners, a popup menu, and a decoy window
//! that takes the focus.
#![expect(unsafe_code, reason = "test-only Win32 queries; each call has its SAFETY note")]

use std::io;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, FindWindowW, GA_ROOT, GetAncestor, GetClassNameW,
    GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, MSG, PM_REMOVE, PeekMessageW,
    SetForegroundWindow, TranslateMessage, WS_OVERLAPPEDWINDOW, WS_VISIBLE, WindowFromPoint,
};

/// A window's outer rectangle on the screen, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

/// Makes this process see physical pixels, as the app does; without it a scaled display gives
/// every position here in another unit than the app's captures. Call once, before anything else.
pub fn see_physical_pixels() -> io::Result<()> {
    // SAFETY: a constant context; the call only changes this process's DPI mode.
    if unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Client point (x, y) of window `hwnd` on the screen.
pub fn client_to_screen(hwnd: isize, (x, y): (i32, i32)) -> io::Result<(i32, i32)> {
    let mut point = POINT { x, y };
    // SAFETY: a window handle and a local point the call fills in.
    if unsafe { ClientToScreen(hwnd as HWND, &mut point) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((point.x, point.y))
}

pub fn window_area(hwnd: isize) -> io::Result<Area> {
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: a window handle and a local out-parameter.
    if unsafe { GetWindowRect(hwnd as HWND, &mut rect) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Area { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom })
}

/// The process owning the top-level window at screen point (x, y), and that window's class.
pub fn owner_at(x: i32, y: i32) -> Option<(u32, String)> {
    // SAFETY: plain values in; the handles come straight from the system.
    let root = unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
    if root.is_null() {
        return None;
    }
    let mut pid = 0u32;
    let mut class = [0u16; 128];
    // SAFETY: a live handle and local buffers of the stated length.
    let length = unsafe {
        GetWindowThreadProcessId(root, &mut pid);
        GetClassNameW(root, class.as_mut_ptr(), class.len() as i32)
    };
    Some((pid, String::from_utf16_lossy(&class[..usize::try_from(length).unwrap_or(0)])))
}

/// The process whose window has the keyboard focus.
pub fn foreground_pid() -> u32 {
    let mut pid = 0u32;
    // SAFETY: the foreground handle may be null, which the call accepts; `pid` is local.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid
}

/// A visible popup menu (`#32768`) of process `pid`.
pub fn has_menu(pid: u32) -> bool {
    let class: Vec<u16> = "#32768\0".encode_utf16().collect();
    // SAFETY: a null-terminated class name; the handle is only queried.
    unsafe {
        let menu = FindWindowW(class.as_ptr(), std::ptr::null());
        if menu.is_null() || IsWindowVisible(menu) == 0 {
            return false;
        }
        let mut owner = 0u32;
        GetWindowThreadProcessId(menu, &mut owner);
        owner == pid
    }
}

/// A plain window of the test's own, brought to the front so another window loses the focus.
/// Closed when dropped.
pub struct Decoy(HWND);

impl Decoy {
    pub fn in_front(at: (i32, i32)) -> io::Result<Decoy> {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let title: Vec<u16> = "claudemeter test decoy\0".encode_utf16().collect();
        // SAFETY: null-terminated strings and the module's own handle; the window is destroyed on drop.
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                at.0,
                at.1,
                300,
                200,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            )
        };
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        let decoy = Decoy(window);
        decoy.pump();
        // SAFETY: our own live window.
        unsafe { SetForegroundWindow(window) };
        decoy.pump();
        Ok(decoy)
    }

    /// Handles the decoy's pending messages, so it never looks hung.
    pub fn pump(&self) {
        // SAFETY: a local message filled by the system, for this thread's windows only.
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    pub fn has_focus(&self) -> bool {
        // SAFETY: only compares handles.
        unsafe { GetForegroundWindow() == self.0 }
    }
}

impl Drop for Decoy {
    fn drop(&mut self) {
        // SAFETY: our own window, made on this thread.
        unsafe { DestroyWindow(self.0) };
    }
}
