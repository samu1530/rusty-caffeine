//! Listing processes and getting notified when one exits.

use crate::ffi::*;
use crate::util::from_wide;
use crate::{MAIN_HWND, WM_PROCESS_EXIT};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::sync::atomic::Ordering;

/// Every running process as (pid, exe name).
fn snapshot() -> Vec<(u32, String)> {
    let mut found = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE {
            return found;
        }
        let mut entry: PROCESSENTRY32W = zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snap, &mut entry);
        while more != 0 {
            found.push((entry.th32ProcessID, from_wide(&entry.szExeFile)));
            more = Process32NextW(snap, &mut entry);
        }
        CloseHandle(snap);
    }
    found
}

pub fn pids_of(name: &str) -> Vec<u32> {
    snapshot()
        .into_iter()
        .filter(|(_, exe)| exe.eq_ignore_ascii_case(name))
        .map(|(pid, _)| pid)
        .collect()
}

/// Exe names worth offering in the menu: apps in this login session that aren't part of Windows.
pub fn user_apps() -> Vec<String> {
    let mut buf = [0u16; 1024];
    let len = unsafe { GetWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    let windows = from_wide(&buf[..len.min(buf.len())]).to_lowercase() + "\\";

    let own_pid = unsafe { GetCurrentProcessId() };
    let own_session = session_of(own_pid);
    let mut names: Vec<String> = snapshot()
        .into_iter()
        .filter(|&(pid, _)| pid != 0 && pid != own_pid && session_of(pid) == own_session)
        .filter(|&(pid, _)| {
            image_path(pid).is_some_and(|path| !path.to_lowercase().starts_with(&windows))
        })
        .map(|(_, name)| name)
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names
}

fn session_of(pid: u32) -> Option<u32> {
    let mut session = 0;
    (unsafe { ProcessIdToSessionId(pid, &mut session) } != 0).then_some(session)
}

fn image_path(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process == 0 {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        (ok != 0).then(|| from_wide(&buf))
    }
}

/// Posts WM_PROCESS_EXIT (wParam = `id`) to the main window when a process exits.
/// Windows does the waiting, so this costs no CPU.
pub struct Watch {
    process: HANDLE,
    wait: HANDLE,
}

impl Watch {
    /// Watches the first of `pids` we're allowed to open.
    pub fn any(pids: &[u32], id: usize) -> Option<Watch> {
        pids.iter().find_map(|&pid| unsafe {
            let process = OpenProcess(SYNCHRONIZE, 0, pid);
            if process == 0 {
                return None;
            }
            let mut wait = 0;
            let ok = RegisterWaitForSingleObject(
                &mut wait,
                process,
                on_exit,
                id as *mut c_void,
                INFINITE,
                WT_EXECUTEONLYONCE | WT_EXECUTEINWAITTHREAD,
            );
            if ok == 0 {
                CloseHandle(process);
                return None;
            }
            Some(Watch { process, wait })
        })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            // INVALID_HANDLE: wait for a running callback before closing the process handle.
            UnregisterWaitEx(self.wait, INVALID_HANDLE);
            CloseHandle(self.process);
        }
    }
}

unsafe extern "system" fn on_exit(id: *mut c_void, _timed_out: u8) {
    PostMessageW(MAIN_HWND.load(Ordering::Relaxed), WM_PROCESS_EXIT, id as usize, 0);
}
