/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:48:25.432297
+ Revised: 	2026/12/10 16:14:21.588863
*/

//! A named mutex that marks the app as running, for the installer: Uninstall checks for it
//! (`CheckForMutexes` in `packaging/windows/claudemeter.iss`) and asks the user to quit first;
//! Setup closes a running copy itself (`CloseApplications=force`).
//! It isn't the single-instance lock (that is `platform/single-instance`); it only says "running".

/// The mutex's name; must equal `RunningMutex` in `packaging/windows/claudemeter.iss`.
pub const RUNNING_MUTEX: &str = "claudemeter-running";

/// Held until the process ends: the system closes the handle then, which is what the installer
/// relies on (Inno Setup's docs advise against closing it earlier).
pub struct RunningMark {
    #[cfg(windows)]
    _handle: isize,
}

impl RunningMark {
    /// Creates (or opens) the mutex.
    pub fn hold() -> std::io::Result<RunningMark> {
        #[cfg(windows)]
        {
            let name: Vec<u16> = RUNNING_MUTEX.encode_utf16().chain(Some(0)).collect();
            #[expect(unsafe_code, reason = "one reviewed Win32 call; see SAFETY")]
            // SAFETY: a null-terminated name and no security attributes; nothing of ours is kept.
            let handle =
                unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
            if handle.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            Ok(RunningMark { _handle: handle as isize })
        }
        #[cfg(not(windows))]
        Ok(RunningMark {})
    }
}
