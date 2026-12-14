//! The right-click menu.

use crate::app::{self, Mode};
use crate::ffi::*;
use crate::util::{message, ticks, wide};
use crate::{autostart, info, procs};
use std::ptr::null;

const NORMAL: usize = 1;
const INDEFINITE: usize = 2;
const SCREEN: usize = 3;
const SLEEP_AFTER: usize = 4;
const SLEEP_NOW: usize = 5;
const BLOCKERS: usize = 6;
const SLEEP_LOG: usize = 7;
const WAKE_LOG: usize = 8;
const AUTOSTART: usize = 9;
const ADMIN: usize = 10;
const EXIT: usize = 11;
/// Timer presets: this plus the number of minutes.
const MINUTES: usize = 1000;
/// Running apps: this plus the index in the list.
const APPS: usize = 2000;

const PRESETS: [(usize, &str); 3] = [(30, "30 minutes"), (60, "1 hour"), (120, "2 hours")];

struct Menu(HANDLE);

impl Menu {
    fn new() -> Menu {
        Menu(unsafe { CreatePopupMenu() })
    }

    fn add(&self, flags: u32, id: usize, text: &str) {
        // In menus, a single & would underline the next letter.
        let text = wide(&text.replace('&', "&&"));
        unsafe { AppendMenuW(self.0, MF_STRING | flags, id, text.as_ptr()) };
    }

    fn check(&self, id: usize, text: &str, checked: bool) {
        self.add(if checked { MF_CHECKED } else { 0 }, id, text);
    }

    fn submenu(&self, menu: Menu, text: &str, checked: bool) {
        let flags = if checked { MF_POPUP | MF_CHECKED } else { MF_POPUP };
        // The parent menu now owns the submenu and destroys it.
        self.add(flags, menu.0 as usize, text);
    }

    fn separator(&self) {
        unsafe { AppendMenuW(self.0, MF_SEPARATOR, 0, null()) };
    }
}

pub fn show(hwnd: HWND, x: i32, y: i32) {
    let (mode, screen, sleep_after, elevated, status) =
        app::with(|a| (a.mode.clone(), a.screen, a.sleep_after, a.elevated, a.status()));
    let start_with_windows = autostart::is_enabled();

    let mut apps = procs::user_apps();
    let watched = match &mode {
        Mode::While(name) => Some(name.clone()),
        _ => None,
    };
    // Keep the chosen app visible even if it isn't listed right now.
    if let Some(name) = &watched {
        if !apps.iter().any(|a| a.eq_ignore_ascii_case(name)) {
            apps.insert(0, name.clone());
        }
    }
    let app_menu = Menu::new();
    for (i, name) in apps.iter().enumerate() {
        let checked = watched.as_ref().is_some_and(|w| w.eq_ignore_ascii_case(name));
        app_menu.check(APPS + i, name, checked);
    }

    let menu = Menu::new();
    menu.add(MF_GRAYED, 0, &status);
    menu.separator();
    menu.check(NORMAL, "Normal sleep", mode == Mode::Normal);
    menu.check(INDEFINITE, "Keep awake until turned off", mode == Mode::Indefinite);
    for (minutes, label) in PRESETS {
        menu.add(0, MINUTES + minutes, &format!("Keep awake for {label}"));
    }
    menu.submenu(app_menu, "Keep awake while an app runs", watched.is_some());
    menu.separator();
    menu.check(SCREEN, "Keep the screen on too", screen);
    menu.check(SLEEP_AFTER, "Sleep when the app closes", sleep_after);
    menu.separator();
    menu.add(0, SLEEP_NOW, "Sleep now");
    menu.separator();
    menu.add(0, BLOCKERS, "What's blocking sleep?");
    menu.add(0, SLEEP_LOG, "Sleep log");
    menu.add(0, WAKE_LOG, "Wake log");
    menu.separator();
    menu.check(AUTOSTART, "Start with Windows", start_with_windows);
    if elevated {
        menu.add(MF_GRAYED, 0, "Running as admin");
    } else {
        menu.add(0, ADMIN, "Restart as Admin");
    }
    menu.add(0, EXIT, "Exit");

    let id = unsafe {
        // Without these two calls, the menu doesn't close when you click elsewhere.
        SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let id = TrackPopupMenuEx(menu.0, flags, x, y, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu.0);
        id as usize
    };

    match id {
        NORMAL => app::set_mode(Mode::Normal),
        INDEFINITE => app::set_mode(Mode::Indefinite),
        SCREEN => app::toggle_screen(),
        SLEEP_AFTER => app::with(|a| a.sleep_after = !a.sleep_after),
        SLEEP_NOW => app::sleep_now(),
        BLOCKERS => info::open(info::TAB_BLOCKERS),
        SLEEP_LOG => info::open(info::TAB_SLEEP),
        WAKE_LOG => info::open(info::TAB_WAKE),
        AUTOSTART => {
            if !autostart::set(!start_with_windows) {
                let text = "Could not change the startup setting.";
                message(hwnd, text, MB_OK | MB_ICONERROR);
            }
        }
        ADMIN => app::restart_as_admin(),
        EXIT => unsafe {
            DestroyWindow(hwnd);
        },
        id if id >= APPS => {
            if let Some(name) = apps.get(id - APPS) {
                app::set_mode(Mode::While(name.clone()));
            }
        }
        id if id > MINUTES => {
            let ms = (id - MINUTES) as u64 * 60_000;
            app::set_mode(Mode::Until(ticks() + ms));
        }
        _ => {}
    }
}
