/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:42:17.328429
+ Revised: 	2026/12/10 09:39:34.725844
*/

//! Pressing and moving: the mouse, one key, and the pointer put back afterwards.
#![expect(unsafe_code, reason = "test-only Win32 input; each call has its SAFETY note")]

use std::io;
use std::thread::sleep;
use std::time::Duration;

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

use super::screen::owner_at;

/// Pause between the steps of a drag, so the system's move loop sees every step.
const STEP: Duration = Duration::from_millis(25);
/// Pause before a press and after it, so the system has hit-tested the spot and entered its
/// move or resize loop before the pointer moves on.
const SETTLE: Duration = Duration::from_millis(150);
/// Steps a drag is cut into.
const DRAG_STEPS: i32 = 20;
/// `VK_ESCAPE`.
pub const ESCAPE: VIRTUAL_KEY = 0x1B;

/// The pointer's position when made; put back when dropped.
pub struct Cursor(POINT);

impl Cursor {
    pub fn keep() -> io::Result<Cursor> {
        let mut point = POINT { x: 0, y: 0 };
        // SAFETY: a local out-parameter.
        if unsafe { GetCursorPos(&mut point) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Cursor(point))
    }
}

impl Drop for Cursor {
    fn drop(&mut self) {
        // SAFETY: plain integers.
        unsafe { SetCursorPos(self.0.x, self.0.y) };
    }
}

/// Refuses a press unless the window under (x, y) passes `is_target`, given its process and class.
fn check_target(x: i32, y: i32, is_target: &dyn Fn(u32, &str) -> bool) -> io::Result<()> {
    match owner_at(x, y) {
        Some((pid, class)) if is_target(pid, &class) => Ok(()),
        other => Err(io::Error::other(format!("not pressing at ({x}, {y}): it is over {other:?}"))),
    }
}

/// Only the window of process `pid`.
pub fn of_process(pid: u32) -> impl Fn(u32, &str) -> bool {
    move |owner, _| owner == pid
}

fn mouse(flags: u32) -> io::Result<()> {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
    };
    // SAFETY: one input structure of the size given.
    let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    if sent == 1 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

pub fn move_to(x: i32, y: i32) -> io::Result<()> {
    // SAFETY: plain integers.
    if unsafe { SetCursorPos(x, y) } == 0 {
        return Err(io::Error::last_os_error());
    }
    sleep(STEP);
    Ok(())
}

/// A left click at screen point (x, y), if `is_target` accepts the window there.
pub fn click(x: i32, y: i32, is_target: &dyn Fn(u32, &str) -> bool) -> io::Result<()> {
    move_to(x, y)?;
    check_target(x, y, is_target)?;
    mouse(MOUSEEVENTF_LEFTDOWN)?;
    sleep(STEP);
    // Let go even if this fails once, so the button is never left down.
    mouse(MOUSEEVENTF_LEFTUP).or_else(|_| mouse(MOUSEEVENTF_LEFTUP))
}

/// A right click at screen point (x, y), if `is_target` accepts the window there.
pub fn right_click(x: i32, y: i32, is_target: &dyn Fn(u32, &str) -> bool) -> io::Result<()> {
    move_to(x, y)?;
    check_target(x, y, is_target)?;
    mouse(MOUSEEVENTF_RIGHTDOWN)?;
    sleep(STEP);
    mouse(MOUSEEVENTF_RIGHTUP)
}

/// Presses the left button at `from` (if `is_target` accepts the window there), moves to `to` in
/// small steps, and lets go.
pub fn drag(from: (i32, i32), to: (i32, i32), is_target: &dyn Fn(u32, &str) -> bool) -> io::Result<()> {
    move_to(from.0, from.1)?;
    sleep(SETTLE);
    check_target(from.0, from.1, is_target)?;
    mouse(MOUSEEVENTF_LEFTDOWN)?;
    sleep(SETTLE);
    let moved = (1..=DRAG_STEPS).try_for_each(|step| {
        let along = |a: i32, b: i32| a + (b - a) * step / DRAG_STEPS;
        move_to(along(from.0, to.0), along(from.1, to.1))
    });
    sleep(SETTLE);
    // Let go even when a step failed, so the button is never left down.
    let released = mouse(MOUSEEVENTF_LEFTUP);
    moved.and(released)
}

pub fn press_key(key: VIRTUAL_KEY) -> io::Result<()> {
    let input = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
    };
    let inputs = [input(0), input(KEYEVENTF_KEYUP)];
    // SAFETY: two input structures of the size given.
    let sent = unsafe { SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    if sent == 2 { Ok(()) } else { Err(io::Error::last_os_error()) }
}
