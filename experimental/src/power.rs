//! Keep-awake requests, sleep settings, "sleep now" and admin checks.

use crate::ffi::*;
use crate::util::wide;
use std::ptr::{null, null_mut};

/// Keeps the PC awake for as long as it exists.
///
/// `_reason` is kept alive alongside the handle; it's what `powercfg /requests` displays.
pub struct Request {
    handle: HANDLE,
    _reason: Vec<u16>,
}

impl Request {
    pub fn new(reason: &str, keep_screen_on: bool) -> Option<Request> {
        let mut reason = wide(reason);
        let context = REASON_CONTEXT {
            Version: 0,
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            SimpleReasonString: reason.as_mut_ptr(),
            reserved: [0; 2],
        };
        let handle = unsafe { PowerCreateRequest(&context) };
        if handle == 0 || handle == INVALID_HANDLE {
            return None;
        }
        let request = Request { handle, _reason: reason };
        let mut ok = unsafe { PowerSetRequest(handle, POWER_REQUEST_SYSTEM) } != 0;
        if keep_screen_on {
            ok &= unsafe { PowerSetRequest(handle, POWER_REQUEST_DISPLAY) } != 0;
        }
        ok.then_some(request)
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        // Closing the handle releases everything it requested.
        unsafe { CloseHandle(self.handle) };
    }
}

/// "Sleep after" from the active power plan, in seconds. 0 means never.
pub fn sleep_timeout() -> u32 {
    const SUB_SLEEP: GUID =
        GUID(0x238c9fa8, 0x0aad, 0x41ed, [0x83, 0xf4, 0x97, 0xbe, 0x24, 0x2c, 0x8f, 0x20]);
    const STANDBY_IDLE: GUID =
        GUID(0x29f6c1db, 0x86da, 0x48c5, [0x9f, 0xdb, 0xf2, 0xb6, 0x7b, 0x1f, 0x44, 0xda]);
    let mut scheme = null_mut();
    let mut secs = 0;
    unsafe {
        if PowerGetActiveScheme(0, &mut scheme) != 0 {
            return 0;
        }
        let status = PowerReadACValueIndex(0, scheme, &SUB_SLEEP, &STANDBY_IDLE, &mut secs);
        LocalFree(scheme.cast());
        if status == 0 {
            secs
        } else {
            0
        }
    }
}

/// System-wide ES_* flags: whether anything wants the PC or screen kept on.
/// Works without admin, but doesn't say who is asking.
pub fn execution_state() -> u32 {
    let mut flags = 0u32;
    let out: *mut u32 = &mut flags;
    let status =
        unsafe { CallNtPowerInformation(SYSTEM_EXECUTION_STATE, null(), 0, out.cast(), 4) };
    if status == 0 {
        flags
    } else {
        0
    }
}

/// Puts the PC to sleep. Blocks until it wakes, so never call it on the UI thread.
pub fn sleep_now() -> Result<(), u32> {
    unsafe {
        enable_shutdown_privilege();
        if SetSuspendState(0, 0, 0) != 0 {
            Ok(())
        } else {
            Err(GetLastError())
        }
    }
}

unsafe fn enable_shutdown_privilege() {
    let mut token = 0;
    let access = TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY;
    if OpenProcessToken(GetCurrentProcess(), access, &mut token) == 0 {
        return;
    }
    let name = wide("SeShutdownPrivilege");
    let mut luid = LUID::default();
    if LookupPrivilegeValueW(null(), name.as_ptr(), &mut luid) != 0 {
        let privilege = TOKEN_PRIVILEGE {
            PrivilegeCount: 1,
            Luid: luid,
            Attributes: SE_PRIVILEGE_ENABLED,
        };
        AdjustTokenPrivileges(token, 0, &privilege, 0, null_mut(), null_mut());
    }
    CloseHandle(token);
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token = 0;
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let (mut elevated, mut needed) = (0u32, 0u32);
        let out: *mut u32 = &mut elevated;
        let ok = GetTokenInformation(token, TOKEN_ELEVATION_CLASS, out.cast(), 4, &mut needed);
        CloseHandle(token);
        ok != 0 && elevated != 0
    }
}
