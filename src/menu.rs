//! The tray menu.

use crate::app::{self, Active, Choice};
use crate::config::fmt_secs;
use crate::ffi::*;
use crate::{wide, window};
use std::ptr::null;

const OFF: usize = 1;
const QUICK: usize = 2;
const KEEP_ON: usize = 3;
const UNTIL: usize = 4;
const SETTINGS: usize = 5;
const EXIT: usize = 6;
/// These plus the index in the list.
const COUNTDOWNS: usize = 1000;
const PRESETS: usize = 2000;

fn add(menu: HANDLE, id: usize, text: &str, checked: bool) {
    let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
    // In menus, a single & would underline the next letter.
    let text = wide(&text.replace('&', "&&"));
    unsafe { AppendMenuW(menu, flags, id, text.as_ptr()) };
}

fn separator(menu: HANDLE) {
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, null()) };
}

pub fn show(hwnd: HWND) {
    let view = app::view();
    let (config, active) = (&view.config, &view.active);
    let (menu, countdowns) = unsafe { (CreatePopupMenu(), CreatePopupMenu()) };

    add(menu, OFF, "Off (normal power plan)", *active == Active::Off);
    let quick = format!("Awake, screens off after {}", fmt_secs(config.screen_off_secs));
    add(menu, QUICK, &quick, *active == Active::Quick);
    add(menu, KEEP_ON, "Awake, keep screens on", *active == Active::KeepOn);
    if *active == Active::Plain {
        // Started from PowerToys or the command line. Choosing it again changes nothing.
        add(menu, 0, "Awake, normal screen timeout", true);
    }
    if !config.presets.is_empty() {
        separator(menu);
        for (i, preset) in config.presets.iter().enumerate() {
            let checked = matches!(active, Active::Preset(name) if *name == preset.name);
            add(menu, PRESETS + i, &preset.name, checked);
        }
    }
    separator(menu);
    for (i, (label, _)) in view.countdowns.iter().enumerate() {
        add(countdowns, COUNTDOWNS + i, label, false);
    }
    let checked = if view.counting_down { MF_CHECKED } else { 0 };
    let empty = if view.countdowns.is_empty() { MF_GRAYED } else { 0 };
    let title = wide("Awake for");
    // The main menu now owns the submenu and destroys it.
    unsafe {
        AppendMenuW(menu, MF_POPUP | checked | empty, countdowns as usize, title.as_ptr());
    }
    let daily = if config.until.repeat { " (repeats daily)" } else { "" };
    let until = format!("Awake until {}{daily}", config.until.end.show());
    add(menu, UNTIL, &until, *active == Active::Until);
    separator(menu);
    add(menu, SETTINGS, "Settings...", false);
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
        QUICK => app::choose(Choice::Quick),
        KEEP_ON => app::choose(Choice::KeepOn),
        UNTIL => app::choose(Choice::Until),
        SETTINGS => window::open(),
        EXIT => unsafe {
            DestroyWindow(hwnd);
        },
        id if id >= PRESETS => app::choose(Choice::Preset(id - PRESETS)),
        id if id >= COUNTDOWNS => {
            if let Some((_, secs)) = view.countdowns.get(id - COUNTDOWNS) {
                app::choose(Choice::Countdown(*secs));
            }
        }
        _ => {}
    }
}
