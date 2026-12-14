//! Wakes the PC from sleep.
//!
//! Windows does the waking: it hands the next wake timer to the PC's clock hardware before
//! going to sleep. The timer is gone once the app closes, so nothing is left behind.

use crate::ffi::*;
use crate::screen;
use std::cell::Cell;
use std::ptr::null;

const SUB_SLEEP: GUID =
    GUID(0x238c9fa8, 0x0aad, 0x41ed, [0x83, 0xf4, 0x97, 0xbe, 0x24, 0x2c, 0x8f, 0x20]);
const WAKE_TIMERS: GUID =
    GUID(0xbd3b718a, 0x0680, 0x4d9d, [0x8a, 0xb2, 0xe1, 0xd2, 0xb4, 0xac, 0x80, 0x6d]);

thread_local! {
    static TIMER: Cell<HANDLE> = const { Cell::new(0) };
}

/// Wakes the PC at this FILETIME, or never. Replaces the time that was set before.
pub fn set(at: Option<u64>) {
    unsafe {
        let Some(at) = at else {
            if TIMER.get() != 0 {
                CancelWaitableTimer(TIMER.get());
            }
            return;
        };
        if TIMER.get() == 0 {
            TIMER.set(CreateWaitableTimerW(null(), 0, null()));
        }
        // Positive times are points in time, so they stay right if the PC sleeps.
        let due = at as i64;
        // Nothing waits for the timer: the app notices the time by itself once the PC is on.
        SetWaitableTimer(TIMER.get(), &due, 0, null(), null(), 1);
    }
}

/// Whether the power plan lets apps wake the PC while it's plugged in.
pub fn is_allowed() -> bool {
    const ENABLED: u32 = 1;
    let mut value = ENABLED;
    if let Some(scheme) = screen::active_scheme() {
        // If this fails, the value stays as it is: better no warning than a wrong one.
        unsafe { PowerReadACValueIndex(0, &scheme, &SUB_SLEEP, &WAKE_TIMERS, &mut value) };
    }
    value == ENABLED
}
