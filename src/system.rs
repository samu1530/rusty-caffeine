//! Single instance, waiting on other processes, group policy and console output.

use crate::ffi::*;
use crate::{main_hwnd, wide, WM_EXIT_REQUESTED, WM_SETTINGS_CHANGED};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::Path;
use std::ptr::{null, null_mut};

/// Shared with PowerToys Awake, so only one of the two can run at a time.
const MUTEX: &str = "Awake";
/// PowerToys signals this when Awake is turned off in its settings.
const EXIT_EVENT: &str = "Local\\PowerToysAwakeExitEvent-c0d5e305-35fc-4fb5-83ec-f6070cfaf7fe";

/// Returns false if Awake or another copy of this app is running. The mutex is held until
/// the app exits.
pub fn claim_single_instance() -> bool {
    let name = wide(MUTEX);
    let mutex = unsafe { CreateMutexW(null(), 1, name.as_ptr()) };
    // 0 means access denied: a copy running as admin owns it.
    mutex != 0 && unsafe { GetLastError() } != ERROR_ALREADY_EXISTS
}

/// Closes the app when PowerToys asks for it.
pub fn watch_exit_event() {
    let name = wide(EXIT_EVENT);
    let event = unsafe { CreateEventW(null(), 1, 0, name.as_ptr()) };
    if event != 0 {
        exit_when_signaled(event);
    }
}

/// Closes the app when a process ends. Returns false if there's no such process.
pub fn watch_process(pid: u32) -> bool {
    let process = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if process != 0 {
        exit_when_signaled(process);
        return true;
    }
    // Any other error means the process exists but we may not wait on it. Like Awake,
    // keep running without the link.
    unsafe { GetLastError() != ERROR_INVALID_PARAMETER }
}

/// Windows does the waiting, so this costs no CPU. The handles stay open until the app exits.
fn exit_when_signaled(handle: HANDLE) {
    let mut wait = 0;
    let flags = WT_EXECUTEINWAITTHREAD | WT_EXECUTEONLYONCE;
    unsafe {
        RegisterWaitForSingleObject(&mut wait, handle, request_exit, null_mut(), INFINITE, flags)
    };
}

unsafe extern "system" fn request_exit(_: *mut c_void, _timed_out: u8) {
    PostMessageW(main_hwnd(), WM_EXIT_REQUESTED, 0, 0);
}

/// Posts WM_SETTINGS_CHANGED whenever a file in the folder is written or created.
pub fn watch_folder(folder: &Path) {
    let path = wide(&folder.to_string_lossy());
    let filter = FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME;
    unsafe {
        let change = FindFirstChangeNotificationW(path.as_ptr(), 0, filter);
        if change == 0 || change == INVALID_HANDLE {
            return;
        }
        let mut wait = 0;
        RegisterWaitForSingleObject(
            &mut wait,
            change,
            folder_changed,
            change as *mut c_void,
            INFINITE,
            WT_EXECUTEINWAITTHREAD,
        );
    }
}

unsafe extern "system" fn folder_changed(change: *mut c_void, _timed_out: u8) {
    PostMessageW(main_hwnd(), WM_SETTINGS_CHANGED, 0, 0);
    // Resets the handle, so this isn't called again until the next change.
    FindNextChangeNotification(change as HANDLE);
}

/// The process that started this one.
pub fn parent_pid() -> Option<u32> {
    unsafe {
        let own = GetCurrentProcessId();
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE {
            return None;
        }
        let mut entry: PROCESSENTRY32W = zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut parent = None;
        let mut more = Process32FirstW(snap, &mut entry);
        while more != 0 && parent.is_none() {
            if entry.th32ProcessID == own {
                parent = Some(entry.th32ParentProcessID);
            }
            more = Process32NextW(snap, &mut entry);
        }
        CloseHandle(snap);
        parent.filter(|&pid| pid != 0)
    }
}

/// Whether the administrator turned off Awake, or all of PowerToys, through group policy.
pub fn disabled_by_policy() -> bool {
    let policy = |name: &str| {
        [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER]
            .into_iter()
            .find_map(|root| read_dword(root, r"SOFTWARE\Policies\PowerToys", name))
    };
    policy("ConfigureEnabledUtilityAwake").or_else(|| policy("ConfigureGlobalUtilityEnabledState"))
        == Some(0)
}

/// Reads a number from the registry.
pub fn read_dword(root: HANDLE, key: &str, name: &str) -> Option<u32> {
    let (key, name) = (wide(key), wide(name));
    let mut value = 0u32;
    let mut len = 4;
    let out: *mut u32 = &mut value;
    let status = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            out.cast(),
            &mut len,
        )
    };
    (status == 0).then_some(value)
}

/// Connects to the terminal that started the app. Returns false if there isn't one.
pub fn attach_console() -> bool {
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 }
}

/// Writes to a redirected output if there is one, and otherwise to the attached terminal.
pub fn print(text: &str) {
    let write = |handle: HANDLE| {
        let mut written = 0;
        handle != 0
            && handle != INVALID_HANDLE
            && unsafe {
                WriteFile(handle, text.as_ptr(), text.len() as u32, &mut written, null_mut())
            } != 0
    };
    if write(unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }) {
        return;
    }
    let name = wide("CONOUT$");
    unsafe {
        let console = CreateFileW(
            name.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_READ_WRITE,
            null(),
            OPEN_EXISTING,
            0,
            0,
        );
        if write(console) {
            CloseHandle(console);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_parent() {
        // cargo runs the tests, so there always is one.
        assert!(parent_pid().is_some());
    }

    #[test]
    fn missing_process_is_reported() {
        // Process IDs are multiples of 4 and stay far below this.
        assert!(!watch_process(0xFFFF_FFF0));
    }
}
