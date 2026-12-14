//! Rusty Caffeine: keeps the PC awake on demand, and explains why it won't sleep or why it woke.

#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod autostart;
mod blips;
mod blockers;
mod countdown;
mod ffi;
mod info;
mod log;
mod menu;
mod power;
mod procs;
mod tray;
mod ui;
mod util;
mod wake;

use ffi::*;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::time::Duration;
use util::{message, wide};

/// From the tray icon.
pub const WM_TRAY: u32 = WM_APP + 1;
/// A watched process exited. wParam is the watch ID.
pub const WM_PROCESS_EXIT: u32 = WM_APP + 2;
/// "Sleep now" failed. wParam is the Windows error code.
pub const WM_SLEEP_FAILED: u32 = WM_APP + 3;

/// The hidden main window. Atomic because other threads post messages to it.
pub static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
/// Broadcast by Explorer when the taskbar is created again.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

pub fn main_hwnd() -> HWND {
    MAIN_HWND.load(Ordering::Relaxed)
}

fn main() {
    let args = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned());
    let options = app::Options::parse(args);

    // Held until the process exits.
    if !claim_single_instance(options.handoff) {
        message(0, "Rusty Caffeine is already running in the tray.", MB_OK | MB_ICONINFORMATION);
        return;
    }
    log::trim();

    // A hidden top-level window: message-only windows don't get power or taskbar broadcasts.
    let hwnd = ui::create_window("RustyCaffeineMain", "Rusty Caffeine", 0, 0, main_proc);
    if hwnd == 0 {
        message(0, "Rusty Caffeine could not start.", MB_OK | MB_ICONERROR);
        return;
    }
    MAIN_HWND.store(hwnd, Ordering::Relaxed);
    unsafe {
        let id = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        TASKBAR_CREATED.store(id, Ordering::Relaxed);
        // As admin, Windows would otherwise drop these messages from the non-admin Explorer.
        ChangeWindowMessageFilterEx(hwnd, id, MSGFLT_ALLOW, null_mut());
        ChangeWindowMessageFilterEx(hwnd, WM_TRAY, MSGFLT_ALLOW, null_mut());
    }
    app::start(options);

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            // Gives our windows Tab, Enter and Escape handling.
            let handled = [info::handle(), countdown::handle()]
                .into_iter()
                .any(|dialog| dialog != 0 && IsDialogMessageW(dialog, &msg) != 0);
            if !handled {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

/// Returns false if another copy is running. After "Restart as Admin", waits for the old
/// copy to exit first.
fn claim_single_instance(handoff: bool) -> bool {
    let name = wide("Local\\RustyCaffeineSingleInstance");
    let attempts = if handoff { 75 } else { 1 };
    for attempt in 0..attempts {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(200));
        }
        unsafe {
            let mutex = CreateMutexW(null(), 0, name.as_ptr());
            let error = GetLastError();
            if mutex != 0 {
                if error != ERROR_ALREADY_EXISTS {
                    return true;
                }
                CloseHandle(mutex);
            }
            // 0 means access denied: an admin copy owns it.
        }
    }
    false
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_TRAY => {
            // Icon version 4: the event is in the low word of lParam, the position in wParam.
            match l as u32 & 0xFFFF {
                NIN_SELECT | NIN_KEYSELECT => app::toggle(),
                WM_CONTEXTMENU => {
                    let (x, y) = (w as u16 as i16, (w >> 16) as u16 as i16);
                    menu::show(hwnd, x.into(), y.into());
                }
                _ => {}
            }
            0
        }
        WM_TIMER => {
            match w {
                app::TIMER_TICK => app::tick(),
                app::TIMER_DEADLINE => app::deadline_reached(),
                app::TIMER_RECHECK => app::recheck_app(),
                app::TIMER_HINT => app::record_wake_hint(),
                _ => {}
            }
            0
        }
        WM_PROCESS_EXIT => {
            app::process_exited(w);
            0
        }
        WM_SLEEP_FAILED => {
            let text = format!("Windows couldn't put the PC to sleep (error {w}).");
            message(hwnd, &text, MB_OK | MB_ICONERROR);
            0
        }
        WM_POWERBROADCAST => {
            match w {
                PBT_APMSUSPEND => app::suspending(),
                PBT_APMRESUMEAUTOMATIC => app::resumed(),
                _ => {}
            }
            1
        }
        WM_ENDSESSION => {
            if w != 0 {
                app::shutdown();
            }
            0
        }
        WM_DESTROY => {
            app::shutdown();
            tray::remove(hwnd);
            PostQuitMessage(0);
            0
        }
        _ if msg == TASKBAR_CREATED.load(Ordering::Relaxed) && msg != 0 => {
            tray::forget();
            app::refresh();
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
