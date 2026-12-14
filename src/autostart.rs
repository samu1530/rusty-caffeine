//! "Start with Windows": one value under the current user's Run key.

use crate::ffi::*;
use crate::util::{from_wide, wide};
use std::ptr::null_mut;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "RustyCaffeine";

fn command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\"", exe.display()))
}

/// True only if Windows would start this exact exe, so a moved exe shows as off.
pub fn is_enabled() -> bool {
    let (key, value) = (wide(RUN_KEY), wide(VALUE));
    let mut buf = [0u16; 1024];
    let mut bytes = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    status == 0 && command().is_some_and(|c| c.eq_ignore_ascii_case(&from_wide(&buf)))
}

pub fn set(enabled: bool) -> bool {
    let (key, value) = (wide(RUN_KEY), wide(VALUE));
    if !enabled {
        return unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) } == 0;
    }
    let Some(command) = command() else { return false };
    let data = wide(&command);
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            REG_SZ,
            data.as_ptr().cast(),
            (data.len() * 2) as u32,
        )
    };
    status == 0
}
