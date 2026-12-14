//! The small "sleeping in 60 seconds" window shown after a watched app closes.

use crate::app;
use crate::ffi::*;
use crate::ui;
use crate::util::wide;
use std::cell::Cell;
use std::ptr::null;

const SECONDS: u32 = 60;
const ID_SLEEP: usize = 1;
const ID_CANCEL: usize = 2; // IDCANCEL, so Escape works too

thread_local! {
    static WINDOW: Cell<HWND> = const { Cell::new(0) };
    static LABEL: Cell<HWND> = const { Cell::new(0) };
    static FONT: Cell<HANDLE> = const { Cell::new(0) };
    static LEFT: Cell<u32> = const { Cell::new(0) };
}

pub fn handle() -> HWND {
    WINDOW.get()
}

/// Shows the countdown in the corner of the screen without taking focus.
pub fn open(app_name: &str) {
    close();
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
    let dpi = unsafe { GetDpiForSystem() };
    let s = |v: i32| ui::scale(v, dpi);
    let class = "RustyCaffeineCountdown";
    let hwnd = ui::create_window(class, "Rusty Caffeine", style, WS_EX_TOPMOST, proc);
    if hwnd == 0 {
        return;
    }
    let font = ui::font(dpi);
    let label = ui::child(hwnd, "STATIC", "", 0, 0, 0, font);
    let sleep = ui::child(hwnd, "BUTTON", "Sleep now", WS_TABSTOP, 0, ID_SLEEP, font);
    let cancel = ui::child(hwnd, "BUTTON", "Cancel", WS_TABSTOP, 0, ID_CANCEL, font);
    WINDOW.set(hwnd);
    LABEL.set(label);
    FONT.set(font);
    LEFT.set(SECONDS);
    unsafe {
        SetWindowTextW(hwnd, wide(&format!("{app_name} has closed")).as_ptr());
        MoveWindow(label, s(16), s(16), s(288), s(24), 0);
        MoveWindow(sleep, s(104), s(52), s(96), s(28), 0);
        MoveWindow(cancel, s(208), s(52), s(96), s(28), 0);

        let mut rect = RECT { left: 0, top: 0, right: s(320), bottom: s(96) };
        AdjustWindowRectExForDpi(&mut rect, style, 0, WS_EX_TOPMOST, dpi);
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        let mut work = RECT::default();
        let out: *mut RECT = &mut work;
        SystemParametersInfoW(SPI_GETWORKAREA, 0, out.cast(), 0);
        MoveWindow(hwnd, work.right - w - s(16), work.bottom - h - s(16), w, h, 0);
        update_label();
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, 1, 1000, null());
    }
}

pub fn close() {
    let hwnd = WINDOW.get();
    if hwnd != 0 {
        unsafe { DestroyWindow(hwnd) };
    }
}

fn update_label() {
    let text = wide(&format!("The PC will sleep in {} seconds.", LEFT.get()));
    unsafe { SetWindowTextW(LABEL.get(), text.as_ptr()) };
}

/// True during a full-screen game, video or presentation, where this window can't be seen.
fn full_screen_app_running() -> bool {
    const BUSY: i32 = 2;
    const D3D_FULL_SCREEN: i32 = 3;
    const PRESENTATION: i32 = 4;
    let mut state = 0;
    let status = unsafe { SHQueryUserNotificationState(&mut state) };
    status == 0 && [BUSY, D3D_FULL_SCREEN, PRESENTATION].contains(&state)
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_TIMER => {
            let left = LEFT.get().saturating_sub(1);
            LEFT.set(left);
            if left > 0 {
                update_label();
            } else if full_screen_app_running() {
                // Someone started a game in the meantime: don't put the PC to sleep on them.
                close();
            } else {
                app::sleep_now();
            }
            0
        }
        WM_COMMAND => {
            match w & 0xFFFF {
                // Also closes this window, because it leaves keep-awake mode.
                ID_SLEEP => app::sleep_now(),
                ID_CANCEL => close(),
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            WINDOW.set(0);
            LABEL.set(0);
            DeleteObject(FONT.replace(0));
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
