/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:49.643731
+ Revised: 	2026/12/09 17:10:49.643731
*/

//! Another process's window, for the rendered UI tests: find it, capture its pixels with
//! `PrintWindow` (works while covered or cloaked), and click it with posted messages, never
//! the real mouse.
#![expect(unsafe_code, reason = "test-only Win32 capture and posted input; each call has its SAFETY note")]

use std::io;

/// A window's client area, top-down rows of RGBA.
pub struct Capture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[cfg(windows)]
mod imp {
    use std::io;

    use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject,
    };
    use windows_sys::Win32::Storage::Xps::PrintWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClientRect, GetWindowThreadProcessId, PostMessageW, WM_CHAR, WM_CLOSE, WM_KEYDOWN, WM_KEYUP,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    };

    use super::Capture;

    /// The left button is down (`MK_LBUTTON`).
    const LEFT_BUTTON: usize = 0x0001;
    /// One notch of a mouse wheel (`WHEEL_DELTA`).
    const WHEEL_NOTCH: i32 = 120;
    /// `VK_RETURN`.
    const ENTER: usize = 0x0D;
    /// `PW_CLIENTONLY | PW_RENDERFULLCONTENT`: the client area, DirectX content included.
    const PRINT_FLAGS: u32 = 1 | 2;

    struct Search {
        pid: u32,
        found: Option<isize>,
    }

    unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> i32 {
        // SAFETY: `data` is the `Search` passed to EnumWindows below, alive for the whole call.
        let search = unsafe { &mut *(data as *mut Search) };
        let mut pid = 0u32;
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: a valid window handle from EnumWindows and local out-parameters.
        let sized = unsafe {
            GetWindowThreadProcessId(window, &mut pid);
            GetClientRect(window, &mut rect) != 0
        } && rect.right > 200
            && rect.bottom > 200;
        if pid == search.pid && sized {
            search.found = Some(window as isize);
            return 0;
        }
        1
    }

    pub fn find_window(pid: u32) -> Option<isize> {
        let mut search = Search { pid, found: None };
        // SAFETY: the callback only reads and writes `search`, which outlives the call.
        unsafe { EnumWindows(Some(visit), &mut search as *mut Search as LPARAM) };
        search.found
    }

    pub fn capture(hwnd: isize) -> io::Result<Capture> {
        let window = hwnd as HWND;
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: GDI calls on a live window; every object made here is released before returning,
        // and the pixel buffer is exactly width * height * 4 bytes as GetDIBits writes.
        unsafe {
            if GetClientRect(window, &mut rect) == 0 {
                return Err(io::Error::last_os_error());
            }
            let (width, height) = (rect.right, rect.bottom);
            let screen = GetDC(window);
            let memory = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, width, height);
            let previous = SelectObject(memory, bitmap);
            let printed = PrintWindow(window, memory, PRINT_FLAGS) != 0;
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bgra = vec![0u8; (width * height * 4) as usize];
            let rows = GetDIBits(memory, bitmap, 0, height as u32, bgra.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
            SelectObject(memory, previous);
            DeleteObject(bitmap);
            DeleteDC(memory);
            ReleaseDC(window, screen);
            if !printed || rows != height {
                return Err(io::Error::other("the window couldn't be captured"));
            }
            for pixel in bgra.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
                pixel[3] = 255;
            }
            Ok(Capture { width: width as u32, height: height as u32, rgba: bgra })
        }
    }

    fn post(hwnd: isize, message: u32, keys: usize, (x, y): (i32, i32)) -> io::Result<()> {
        let position = (((y as u32 & 0xFFFF) << 16) | (x as u32 & 0xFFFF)) as LPARAM;
        // SAFETY: posting a message copies its two integers; nothing is borrowed.
        let posted = unsafe { PostMessageW(hwnd as HWND, message, keys as WPARAM, position) };
        if posted == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }

    pub fn hover(hwnd: isize, x: i32, y: i32) -> io::Result<()> {
        post(hwnd, WM_MOUSEMOVE, 0, (x, y))
    }

    pub fn click(hwnd: isize, x: i32, y: i32) -> io::Result<()> {
        post(hwnd, WM_MOUSEMOVE, 0, (x, y))?;
        post(hwnd, WM_LBUTTONDOWN, LEFT_BUTTON, (x, y))?;
        post(hwnd, WM_LBUTTONUP, 0, (x, y))
    }

    /// `notches` turns of the wheel over client point (x, y); positive scrolls down. The wheel
    /// message carries screen coordinates, unlike the button messages.
    pub fn scroll(hwnd: isize, x: i32, y: i32, notches: i32) -> io::Result<()> {
        let mut point = POINT { x, y };
        // SAFETY: a window handle and a local point the call fills in.
        if unsafe { ClientToScreen(hwnd as HWND, &mut point) } == 0 {
            return Err(io::Error::last_os_error());
        }
        post(hwnd, WM_MOUSEMOVE, 0, (x, y))?;
        let delta = (-notches * WHEEL_NOTCH) as u16 as usize;
        post(hwnd, WM_MOUSEWHEEL, delta << 16, (point.x, point.y))
    }

    pub fn type_text(hwnd: isize, text: &str) -> io::Result<()> {
        text.encode_utf16().try_for_each(|unit| post(hwnd, WM_CHAR, usize::from(unit), (0, 0)))
    }

    pub fn press_enter(hwnd: isize) -> io::Result<()> {
        post(hwnd, WM_KEYDOWN, ENTER, (0, 0))?;
        post(hwnd, WM_KEYUP, ENTER, (0, 0))
    }

    pub fn close(hwnd: isize) -> io::Result<()> {
        post(hwnd, WM_CLOSE, 0, (0, 0))
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io;

    use super::Capture;

    pub fn find_window(_pid: u32) -> Option<isize> {
        None
    }

    pub fn capture(_hwnd: isize) -> io::Result<Capture> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    pub fn hover(_hwnd: isize, _x: i32, _y: i32) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    pub fn click(_hwnd: isize, _x: i32, _y: i32) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    pub fn scroll(_hwnd: isize, _x: i32, _y: i32, _notches: i32) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    pub fn type_text(_hwnd: isize, _text: &str) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    pub fn press_enter(_hwnd: isize) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    pub fn close(_hwnd: isize) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
}

/// The main window of process `pid`, once it has one.
pub fn find_window(pid: u32) -> Option<isize> {
    imp::find_window(pid)
}

/// The client area's pixels, in physical pixels.
pub fn capture(hwnd: isize) -> io::Result<Capture> {
    imp::capture(hwnd)
}

/// Moves the window's idea of the mouse to client coordinates (physical pixels), as a posted message.
pub fn hover(hwnd: isize, x: i32, y: i32) -> io::Result<()> {
    imp::hover(hwnd, x, y)
}

/// A left click at client coordinates (physical pixels), sent as window messages.
pub fn click(hwnd: isize, x: i32, y: i32) -> io::Result<()> {
    imp::click(hwnd, x, y)
}

/// Turns the mouse wheel `notches` times over client coordinates (physical pixels); positive
/// scrolls down. Posted, like the clicks.
pub fn scroll(hwnd: isize, x: i32, y: i32, notches: i32) -> io::Result<()> {
    imp::scroll(hwnd, x, y, notches)
}

/// Types into whatever has the keyboard focus inside the window, as posted characters.
pub fn type_text(hwnd: isize, text: &str) -> io::Result<()> {
    imp::type_text(hwnd, text)
}

pub fn press_enter(hwnd: isize) -> io::Result<()> {
    imp::press_enter(hwnd)
}

/// Asks the window to close, like its close button.
pub fn close(hwnd: isize) -> io::Result<()> {
    imp::close(hwnd)
}
