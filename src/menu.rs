//! The tray menu.

use crate::app::{self, Choice};
use crate::ffi::*;
use crate::settings::Mode;
use crate::wide;
use crate::window::{self, Page};
use std::ptr::null;

const OFF: usize = 1;
const ON: usize = 2;
const UNTIL: usize = 3;
const SETTINGS: usize = 4;
const EXIT: usize = 5;
/// These plus the index in the list.
const COUNTDOWNS: usize = 1000;

fn add(menu: HANDLE, id: usize, text: &str, checked: bool) {
    let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
    // In menus, a single & would underline the next letter.
    let text = wide(&text.replace('&', "&&"));
    unsafe { AppendMenuW(menu, flags, id, text.as_ptr()) };
}

pub fn show(hwnd: HWND) {
    let view = app::view();
    let (menu, countdowns) = unsafe { (CreatePopupMenu(), CreatePopupMenu()) };

    let (timed, until) = (view.mode == Mode::Timed, view.mode == Mode::Expirable);
    add(menu, OFF, "Off", view.mode == Mode::Passive);
    // Also for the schedule and the like, which don't have an entry of their own.
    add(menu, ON, "Keep awake", view.mode == Mode::Indefinite || (until && !view.by_user));
    for (i, (label, secs)) in view.countdowns.iter().enumerate() {
        add(countdowns, COUNTDOWNS + i, label, timed && view.running == u64::from(*secs));
        if i == 0 {
            unsafe { AppendMenuW(countdowns, MF_SEPARATOR, 0, null()) };
        }
    }
    let checked = if timed { MF_CHECKED } else { 0 };
    let title = wide("Keep awake for");
    // The main menu now owns the submenu and destroys it.
    unsafe { AppendMenuW(menu, MF_POPUP | checked, countdowns as usize, title.as_ptr()) };
    add(menu, UNTIL, &format!("Keep awake until {}", view.until), until && view.by_user);
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, null()) };
    add(menu, SETTINGS, "Settings", false);
    if view.can_exit {
        add(menu, EXIT, "Exit", false);
    }

    let id = unsafe {
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor);
        // Without these two calls, the menu doesn't close when you click elsewhere.
        SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let id = TrackPopupMenuEx(menu, flags, cursor.x, cursor.y, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        id as usize
    };

    match id {
        OFF => app::choose(Choice::Off),
        ON => app::choose(Choice::On),
        UNTIL => app::choose(Choice::Until),
        SETTINGS => window::open(Page::General, app::prepare_settings()),
        EXIT => unsafe {
            DestroyWindow(hwnd);
        },
        id if id >= COUNTDOWNS => {
            if let Some((_, secs)) = view.countdowns.get(id - COUNTDOWNS) {
                app::choose(Choice::For(*secs));
            }
        }
        _ => {}
    }
}
