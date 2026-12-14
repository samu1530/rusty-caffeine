//! The settings window. Built from native controls when opened, and gone completely once
//! it's closed. Nothing changes until Save.
//!
//! Setting a control's text or selection can send messages back to this window right away,
//! so no RefCell may be borrowed during such calls.

use crate::config::{Config, Preset, Screen, Timer, Until, MAX_MINUTES, SCREEN_OFF_RANGE};
use crate::ffi::*;
use crate::time::Clock;
use crate::{app, autostart, from_wide, message, wide};
use std::cell::{Cell, RefCell};
use std::mem::size_of;
use std::ptr::null;

// Control IDs. 1 and 2 are what Enter and Escape send.
const SAVE: i32 = 1;
const CANCEL: i32 = 2;
const SCREEN_OFF: i32 = 10;
const LOCKED: i32 = 11;
const UNTIL_END: i32 = 12;
const UNTIL_SCREEN: i32 = 13;
const REPEAT: i32 = 14;
const UNTIL_START: i32 = 15;
const COUNTDOWNS: i32 = 16;
const LIST: i32 = 17;
const ADD: i32 = 18;
const REMOVE: i32 = 19;
const NAME: i32 = 20;
const PRESET_SCREEN: i32 = 21;
const PRESET_SECS: i32 = 22;
const TIMER: i32 = 23;
const TIMER_VALUE: i32 = 24;
const TIMER_HINT: i32 = 25;
const START_WITH_WINDOWS: i32 = 26;
const LABEL: i32 = -1;

// Control styles and messages
const BS_DEFPUSHBUTTON: u32 = 0x1;
const BS_AUTOCHECKBOX: u32 = 0x3;
const BS_GROUPBOX: u32 = 0x7;
const ES_AUTOHSCROLL: u32 = 0x80;
const ES_NUMBER: u32 = 0x2000;
const CBS_DROPDOWNLIST: u32 = 0x3;
const LBS_NOTIFY: u32 = 0x1;
const LBS_NOINTEGRALHEIGHT: u32 = 0x100;
const DTS_TIMEFORMAT: u32 = 0x9;
const BM_GETCHECK: u32 = 0xF0;
const BM_SETCHECK: u32 = 0xF1;
const EM_SETLIMITTEXT: u32 = 0xC5;
const CB_ADDSTRING: u32 = 0x143;
const CB_GETCURSEL: u32 = 0x147;
const CB_SETCURSEL: u32 = 0x14E;
const LB_ADDSTRING: u32 = 0x180;
const LB_INSERTSTRING: u32 = 0x181;
const LB_DELETESTRING: u32 = 0x182;
const LB_SETCURSEL: u32 = 0x186;
const LB_GETCURSEL: u32 = 0x188;
const DTM_GETSYSTEMTIME: u32 = 0x1001;
const DTM_SETSYSTEMTIME: u32 = 0x1002;
const DTM_SETFORMATW: u32 = 0x1032;
const ICC_DATE_CLASSES: u32 = 0x100;
const BN_CLICKED: u32 = 0;
const SELCHANGE: u32 = 1; // Same for list and combo boxes
const EN_CHANGE: u32 = 0x300;

const STYLE: u32 = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
/// Size of the contents at 100% scaling.
const SIZE: (i32, i32) = (520, 550);

// Positions in the two lists of choices for a custom mode.
const SCREENS: [&str; 3] = ["Turn off quickly", "Keep on", "Normal screen timeout"];
const TIMERS: [&str; 3] = ["No timer", "For a number of minutes", "Until a time"];
const TIMER_MINUTES: usize = 1;
const TIMER_UNTIL: usize = 2;

/// A custom mode while it's being edited. Keeps the text as typed until Save checks it.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    name: String,
    /// Index in SCREENS
    screen: usize,
    secs: String,
    /// Index in TIMERS
    timer: usize,
    value: String,
}

/// Where a control goes at 100% scaling: x, y, width, height.
type Place = [i32; 4];

thread_local! {
    static WINDOW: Cell<HWND> = const { Cell::new(0) };
    static FONT: Cell<HANDLE> = const { Cell::new(0) };
    /// The control to return to when the window is activated again.
    static FOCUS: Cell<HWND> = const { Cell::new(0) };
    static CONTROLS: RefCell<Vec<(HWND, Place)>> = const { RefCell::new(Vec::new()) };
    static DRAFTS: RefCell<Vec<Draft>> = const { RefCell::new(Vec::new()) };
    /// Set while the app itself fills in controls, to tell that apart from typing.
    static FILLING: Cell<bool> = const { Cell::new(false) };
}

pub fn handle() -> HWND {
    WINDOW.get()
}

/// Opens the window, or brings it to the front.
pub fn open() {
    let mut hwnd = WINDOW.get();
    if hwnd == 0 {
        hwnd = create();
        if hwnd == 0 {
            message(0, "Could not open the settings window.", MB_ICONWARNING);
            return;
        }
        fill(&app::config());
    }
    unsafe {
        ShowWindow(hwnd, if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(hwnd);
        SetFocus(item(SCREEN_OFF));
    }
}

fn create() -> HWND {
    let (class, title) = (wide("RustyCaffeineSettings"), wide("Rusty Caffeine settings"));
    let init = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_DATE_CLASSES,
    };
    unsafe {
        InitCommonControlsEx(&init);
        let instance = GetModuleHandleW(null());
        let info = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: window_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            // winresource gives the exe icon the resource ID 1.
            hIcon: LoadIconW(instance, 1 as *const u16),
            hCursor: LoadCursorW(0, IDC_ARROW as *const u16),
            hbrBackground: COLOR_BTNFACE + 1,
            lpszMenuName: null(),
            lpszClassName: class.as_ptr(),
            hIconSm: 0,
        };
        // Fails harmlessly when the class exists from the last time.
        RegisterClassExW(&info);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            STYLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            SIZE.0,
            SIZE.1,
            0,
            0,
            instance,
            null(),
        );
        if hwnd == 0 {
            return 0;
        }
        WINDOW.set(hwnd);
        FILLING.set(true);
        create_controls(hwnd);
        FILLING.set(false);

        let dpi = GetDpiForWindow(hwnd);
        let mut rect =
            RECT { left: 0, top: 0, right: scale(SIZE.0, dpi), bottom: scale(SIZE.1, dpi) };
        AdjustWindowRectExForDpi(&mut rect, STYLE, 0, 0, dpi);
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        // Centered, so that Save can't end up below the edge of the screen.
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut monitor);
        let area = monitor.rcWork;
        let x = (area.left + area.right - w) / 2;
        let y = ((area.top + area.bottom - h) / 2).max(area.top);
        SetWindowPos(hwnd, 0, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        layout(dpi);
        hwnd
    }
}

/// Creates the controls in Tab order.
fn create_controls(hwnd: HWND) {
    let add = |class: &str, text: &str, style: u32, ex_style: u32, id: i32, place: Place| {
        let (class, text) = (wide(class), wide(text));
        let control = unsafe {
            CreateWindowExW(
                ex_style,
                class.as_ptr(),
                text.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                0,
                0,
                0,
                0,
                hwnd,
                id as HANDLE,
                GetModuleHandleW(null()),
                null(),
            )
        };
        CONTROLS.with(|c| c.borrow_mut().push((control, place)));
    };
    let label = |text: &str, place: Place| add("STATIC", text, 0, 0, LABEL, place);
    let group = |text: &str, place: Place| add("BUTTON", text, BS_GROUPBOX, 0, LABEL, place);
    let button = |text: &str, style: u32, id: i32, place: Place| {
        add("BUTTON", text, WS_TABSTOP | style, 0, id, place);
    };
    let edit = |style: u32, id: i32, place: Place| {
        add("EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL | style, WS_EX_CLIENTEDGE, id, place);
        unsafe { SendMessageW(item(id), EM_SETLIMITTEXT, 100, 0) };
    };
    let combo = |choices: &[&str], id: i32, place: Place| {
        let style = WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST;
        add("COMBOBOX", "", style, 0, id, place);
        for choice in choices {
            send_text(id, CB_ADDSTRING, 0, choice);
        }
    };
    let time = |id: i32, place: Place| {
        add("SysDateTimePick32", "", WS_TABSTOP | DTS_TIMEFORMAT, 0, id, place);
        let mut format = [0u16; 80];
        const LOCALE_SSHORTTIME: u32 = 0x79;
        unsafe {
            // Hours and minutes in the user's own format; the default adds seconds.
            if GetLocaleInfoEx(null(), LOCALE_SSHORTTIME, format.as_mut_ptr(), 80) > 0 {
                SendMessageW(item(id), DTM_SETFORMATW, 0, format.as_ptr() as isize);
            }
        }
    };

    group("Screens off quickly", [12, 8, 496, 84]);
    label("Turn screens off after", [24, 33, 150, 20]);
    edit(ES_NUMBER, SCREEN_OFF, [178, 30, 60, 23]);
    label("seconds", [246, 33, 100, 20]);
    let text = "When keeping screens on, let them turn off while the PC is locked";
    button(text, BS_AUTOCHECKBOX, LOCKED, [24, 62, 470, 20]);

    group("Awake until a set time", [12, 100, 496, 84]);
    label("End at", [24, 125, 50, 20]);
    time(UNTIL_END, [78, 122, 90, 23]);
    label("Screens", [196, 125, 54, 20]);
    combo(&SCREENS, UNTIL_SCREEN, [254, 121, 180, 200]);
    button("Repeat every day, starting at", BS_AUTOCHECKBOX, REPEAT, [24, 154, 196, 20]);
    time(UNTIL_START, [224, 152, 90, 23]);

    group("Countdowns in the tray menu", [12, 192, 496, 54]);
    edit(0, COUNTDOWNS, [24, 213, 200, 23]);
    label("minutes, separated by commas", [232, 216, 250, 20]);

    group("Custom modes in the tray menu", [12, 254, 496, 214]);
    add(
        "LISTBOX",
        "",
        WS_TABSTOP | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT,
        WS_EX_CLIENTEDGE,
        LIST,
        [24, 276, 170, 150],
    );
    button("Add", 0, ADD, [24, 432, 82, 26]);
    button("Remove", 0, REMOVE, [112, 432, 82, 26]);
    label("Name", [210, 279, 76, 20]);
    edit(0, NAME, [290, 276, 206, 23]);
    label("Screens", [210, 311, 76, 20]);
    combo(&SCREENS, PRESET_SCREEN, [290, 307, 206, 200]);
    label("Off after", [210, 343, 76, 20]);
    edit(ES_NUMBER, PRESET_SECS, [290, 340, 60, 23]);
    label("seconds", [358, 343, 100, 20]);
    label("Timer", [210, 375, 76, 20]);
    combo(&TIMERS, TIMER, [290, 371, 206, 200]);
    edit(0, TIMER_VALUE, [290, 404, 90, 23]);
    add("STATIC", "", 0, 0, TIMER_HINT, [388, 407, 108, 20]);

    button("Start with Windows", BS_AUTOCHECKBOX, START_WITH_WINDOWS, [16, 480, 480, 20]);
    button("Save", BS_DEFPUSHBUTTON, SAVE, [324, 510, 88, 28]);
    button("Cancel", 0, CANCEL, [420, 510, 88, 28]);
}

fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

/// Positions all controls and sets their font for a display scale.
fn layout(dpi: u32) {
    const DEFAULT_CHARSET: u32 = 1;
    const CLEARTYPE_QUALITY: u32 = 5;
    let face = wide("Segoe UI");
    let font = unsafe {
        let (height, normal) = (-scale(12, dpi), 400);
        CreateFontW(
            height, 0, 0, 0, normal, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0,
            face.as_ptr(),
        )
    };
    let controls = CONTROLS.with(|c| c.borrow().clone());
    for (control, [x, y, w, h]) in controls {
        unsafe {
            SendMessageW(control, WM_SETFONT, font as usize, 0);
            MoveWindow(control, scale(x, dpi), scale(y, dpi), scale(w, dpi), scale(h, dpi), 1);
        }
    }
    unsafe { DeleteObject(FONT.replace(font)) };
}

// Short helpers for single controls

fn item(id: i32) -> HWND {
    unsafe { GetDlgItem(WINDOW.get(), id) }
}

fn send(id: i32, msg: u32, w: usize) -> isize {
    unsafe { SendMessageW(item(id), msg, w, 0) }
}

fn send_text(id: i32, msg: u32, w: usize, text: &str) {
    let text = wide(text);
    unsafe { SendMessageW(item(id), msg, w, text.as_ptr() as isize) };
}

fn text(id: i32) -> String {
    let mut buf = [0u16; 256];
    unsafe { GetWindowTextW(item(id), buf.as_mut_ptr(), buf.len() as i32) };
    from_wide(&buf).trim().to_string()
}

fn set_text(id: i32, text: &str) {
    let text = wide(text);
    unsafe { SetWindowTextW(item(id), text.as_ptr()) };
}

fn checked(id: i32) -> bool {
    send(id, BM_GETCHECK, 0) == 1
}

fn set_checked(id: i32, on: bool) {
    send(id, BM_SETCHECK, on.into());
}

fn enable(id: i32, on: bool) {
    unsafe { EnableWindow(item(id), on.into()) };
}

/// Position of the selected choice. A combo box here always has one.
fn selected(id: i32) -> usize {
    send(id, CB_GETCURSEL, 0).max(0) as usize
}

fn time(id: i32) -> Clock {
    let mut st = SYSTEMTIME::default();
    let out: *mut SYSTEMTIME = &mut st;
    unsafe { SendMessageW(item(id), DTM_GETSYSTEMTIME, 0, out as isize) };
    Clock { hour: st.wHour, minute: st.wMinute }
}

fn set_time(id: i32, clock: Clock) {
    let st = SYSTEMTIME {
        wYear: 2000,
        wMonth: 1,
        wDay: 1,
        wHour: clock.hour,
        wMinute: clock.minute,
        ..SYSTEMTIME::default()
    };
    let st: *const SYSTEMTIME = &st;
    unsafe { SendMessageW(item(id), DTM_SETSYSTEMTIME, 0, st as isize) };
}

fn screen_index(screen: Screen) -> usize {
    Screen::ALL.iter().position(|&s| s == screen).unwrap_or(0)
}

impl Draft {
    fn new(preset: &Preset) -> Draft {
        let (timer, value) = match preset.timer {
            Timer::None => (0, String::new()),
            Timer::Minutes(minutes) => (TIMER_MINUTES, minutes.to_string()),
            Timer::Until(end) => (TIMER_UNTIL, end.show()),
        };
        Draft {
            name: preset.name.clone(),
            screen: screen_index(preset.screen),
            secs: preset.screen_off_secs.to_string(),
            timer,
            value,
        }
    }

    /// Returns the control with the problem and what's wrong with it.
    fn check(&self) -> Result<Preset, (i32, String)> {
        if self.name.is_empty() {
            return Err((NAME, "Give this mode a name.".to_string()));
        }
        let screen = Screen::ALL[self.screen.min(2)];
        let screen_off_secs = match parse_secs(&self.secs) {
            Ok(secs) => secs,
            // Not used by the other choices, so don't complain about it.
            Err(_) if screen != Screen::Quick => 60,
            Err(error) => return Err((PRESET_SECS, error)),
        };
        let timer = match self.timer {
            TIMER_MINUTES => Timer::Minutes(
                parse_minutes(&self.value).ok_or_else(|| (TIMER_VALUE, minutes_error()))?,
            ),
            TIMER_UNTIL => {
                let error = || (TIMER_VALUE, "Enter a time such as 17:30 or 5:30 PM.".to_string());
                Timer::Until(Clock::parse(&self.value).ok_or_else(error)?)
            }
            _ => Timer::None,
        };
        Ok(Preset { name: self.name.clone(), screen, screen_off_secs, timer })
    }
}

fn parse_secs(text: &str) -> Result<u32, String> {
    let (min, max) = SCREEN_OFF_RANGE;
    text.parse()
        .ok()
        .filter(|secs| (min..=max).contains(secs))
        .ok_or_else(|| format!("Enter a number of seconds from {min} to {max}."))
}

fn parse_minutes(text: &str) -> Option<u32> {
    text.parse().ok().filter(|minutes| (1..=MAX_MINUTES).contains(minutes))
}

fn minutes_error() -> String {
    format!("Enter a whole number of minutes from 1 to {MAX_MINUTES}.")
}

/// "30, 60 120" and so on. An empty list is fine.
fn parse_countdowns(text: &str) -> Option<Vec<u32>> {
    text.split([',', ';', ' ']).filter(|part| !part.is_empty()).map(parse_minutes).collect()
}

/// Shows the current settings.
fn fill(config: &Config) {
    FILLING.set(true);
    set_text(SCREEN_OFF, &config.screen_off_secs.to_string());
    set_checked(LOCKED, config.allow_display_off_while_locked);
    set_time(UNTIL_END, config.until.end);
    send(UNTIL_SCREEN, CB_SETCURSEL, screen_index(config.until.screen));
    set_checked(REPEAT, config.until.repeat);
    set_time(UNTIL_START, config.until.start);
    let countdowns: Vec<String> = config.countdowns.iter().map(u32::to_string).collect();
    set_text(COUNTDOWNS, &countdowns.join(", "));
    for preset in &config.presets {
        send_text(LIST, LB_ADDSTRING, 0, &preset.name);
    }
    DRAFTS.set(config.presets.iter().map(Draft::new).collect());
    if app::run_by_powertoys() {
        set_text(START_WITH_WINDOWS, "Start with Windows (PowerToys already starts this app)");
        enable(START_WITH_WINDOWS, false);
    } else {
        set_checked(START_WITH_WINDOWS, autostart::is_enabled());
    }
    FILLING.set(false);
    select(0);
}

/// Position of the selected custom mode.
fn current() -> Option<usize> {
    usize::try_from(send(LIST, LB_GETCURSEL, 0)).ok()
}

/// Selects a custom mode, if it exists, and shows its details.
fn select(index: usize) {
    send(LIST, LB_SETCURSEL, index);
    show_draft();
}

fn current_draft() -> Option<Draft> {
    let index = current()?;
    DRAFTS.with(|d| d.borrow().get(index).cloned())
}

fn show_draft() {
    let empty = Draft {
        name: String::new(),
        screen: 0,
        secs: String::new(),
        timer: 0,
        value: String::new(),
    };
    let draft = current_draft().unwrap_or(empty);
    FILLING.set(true);
    set_text(NAME, &draft.name);
    send(PRESET_SCREEN, CB_SETCURSEL, draft.screen);
    set_text(PRESET_SECS, &draft.secs);
    send(TIMER, CB_SETCURSEL, draft.timer);
    set_text(TIMER_VALUE, &draft.value);
    FILLING.set(false);
    update_enabled();
}

/// Grays out what doesn't apply to the current choices.
fn update_enabled() {
    enable(UNTIL_START, checked(REPEAT));
    let draft = current_draft();
    for id in [REMOVE, NAME, PRESET_SCREEN, TIMER] {
        enable(id, draft.is_some());
    }
    enable(PRESET_SECS, draft.as_ref().is_some_and(|d| d.screen == 0));
    let timer = draft.map_or(0, |d| d.timer);
    enable(TIMER_VALUE, timer != 0);
    let hint = match timer {
        TIMER_MINUTES => "minutes",
        TIMER_UNTIL => "such as 17:30",
        _ => "",
    };
    set_text(TIMER_HINT, hint);
}

/// Takes over what was typed or chosen for the selected custom mode.
fn edited(id: i32) {
    if FILLING.get() {
        return;
    }
    let Some(index) = current() else { return };
    let old_timer = current_draft().map(|d| d.timer);
    if id == TIMER && old_timer != Some(selected(TIMER)) {
        // The old value doesn't fit the new kind of timer.
        FILLING.set(true);
        let value = match selected(TIMER) {
            TIMER_MINUTES => "60".to_string(),
            TIMER_UNTIL => Clock { hour: 17, minute: 30 }.show(),
            _ => String::new(),
        };
        set_text(TIMER_VALUE, &value);
        FILLING.set(false);
    }
    let draft = Draft {
        name: text(NAME),
        screen: selected(PRESET_SCREEN),
        secs: text(PRESET_SECS),
        timer: selected(TIMER),
        value: text(TIMER_VALUE),
    };
    if id == NAME {
        send(LIST, LB_DELETESTRING, index);
        send_text(LIST, LB_INSERTSTRING, index, &draft.name);
        send(LIST, LB_SETCURSEL, index);
    }
    DRAFTS.with(|d| {
        if let Some(slot) = d.borrow_mut().get_mut(index) {
            *slot = draft;
        }
    });
    update_enabled();
}

fn add_preset() {
    let names: Vec<String> = DRAFTS.with(|d| d.borrow().iter().map(|d| d.name.clone()).collect());
    let name = (1..)
        .map(|n| if n == 1 { "New mode".to_string() } else { format!("New mode {n}") })
        .find(|name| !names.contains(name))
        .unwrap_or_default();
    let draft = Draft {
        name: name.clone(),
        screen: 0,
        secs: "60".to_string(),
        timer: 0,
        value: String::new(),
    };
    DRAFTS.with(|d| d.borrow_mut().push(draft));
    send_text(LIST, LB_ADDSTRING, 0, &name);
    select(names.len());
    unsafe { SetFocus(item(NAME)) };
}

fn remove_preset() {
    let Some(index) = current() else { return };
    let left = DRAFTS.with(|d| {
        let mut drafts = d.borrow_mut();
        if index < drafts.len() {
            drafts.remove(index);
        }
        drafts.len()
    });
    send(LIST, LB_DELETESTRING, index);
    select(index.min(left.saturating_sub(1)));
    // Remove is grayed out once the list is empty, which would strand the keyboard there.
    if left == 0 {
        unsafe { SetFocus(item(ADD)) };
    }
}

/// Reads all settings from the window. On a problem, returns the control and the message.
fn collect() -> Result<Config, (i32, String)> {
    let screen_off_secs = parse_secs(&text(SCREEN_OFF)).map_err(|error| (SCREEN_OFF, error))?;
    let countdowns = parse_countdowns(&text(COUNTDOWNS)).ok_or_else(|| {
        (COUNTDOWNS, "Enter minutes separated by commas, such as 30, 60.".to_string())
    })?;
    let drafts = DRAFTS.with(|d| d.borrow().clone());
    let mut presets: Vec<Preset> = Vec::new();
    for (i, draft) in drafts.iter().enumerate() {
        let result = match draft.check() {
            Ok(preset) if presets.iter().any(|p| p.name == preset.name) => {
                Err((NAME, "Another mode already has this name.".to_string()))
            }
            other => other,
        };
        match result {
            Ok(preset) => presets.push(preset),
            Err(problem) => {
                select(i);
                return Err(problem);
            }
        }
    }
    Ok(Config {
        screen_off_secs,
        allow_display_off_while_locked: checked(LOCKED),
        until: Until {
            end: time(UNTIL_END),
            screen: Screen::ALL[selected(UNTIL_SCREEN).min(2)],
            repeat: checked(REPEAT),
            start: time(UNTIL_START),
        },
        countdowns,
        presets,
    })
}

fn save(hwnd: HWND) {
    let config = match collect() {
        Ok(config) => config,
        Err((id, error)) => {
            message(hwnd, &error, MB_ICONWARNING);
            unsafe { SetFocus(item(id)) };
            return;
        }
    };
    let start = checked(START_WITH_WINDOWS);
    if !app::run_by_powertoys() && start != autostart::is_enabled() && !autostart::set(start) {
        message(hwnd, "Could not change the Start with Windows setting.", MB_ICONWARNING);
    }
    if !app::set_config(config) {
        let text = "The settings could not be saved. They only apply until you exit the app.";
        message(hwnd, text, MB_ICONWARNING);
    }
    unsafe { DestroyWindow(hwnd) };
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_COMMAND => {
            let (id, code) = ((w & 0xFFFF) as i32, (w >> 16 & 0xFFFF) as u32);
            match (id, code) {
                (SAVE, BN_CLICKED) => save(hwnd),
                (CANCEL, BN_CLICKED) => {
                    DestroyWindow(hwnd);
                }
                (ADD, BN_CLICKED) => add_preset(),
                (REMOVE, BN_CLICKED) => remove_preset(),
                (REPEAT, BN_CLICKED) => update_enabled(),
                (LIST, SELCHANGE) => show_draft(),
                (NAME | PRESET_SECS | TIMER_VALUE, EN_CHANGE)
                | (PRESET_SCREEN | TIMER, SELCHANGE) => edited(id),
                _ => {}
            }
            0
        }
        WM_ACTIVATE if w & 0xFFFF == 0 => {
            FOCUS.set(GetFocus());
            DefWindowProcW(hwnd, msg, w, l)
        }
        WM_SETFOCUS => {
            SetFocus(FOCUS.get());
            0
        }
        WM_DPICHANGED => {
            let rect = *(l as *const RECT);
            let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(hwnd, 0, rect.left, rect.top, width, height, flags);
            layout((w & 0xFFFF) as u32);
            0
        }
        WM_DESTROY => {
            WINDOW.set(0);
            FOCUS.set(0);
            CONTROLS.set(Vec::new());
            DRAFTS.set(Vec::new());
            DeleteObject(FONT.replace(0));
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(screen: usize, secs: &str, timer: usize, value: &str) -> Draft {
        Draft {
            name: "Test".to_string(),
            screen,
            secs: secs.to_string(),
            timer,
            value: value.to_string(),
        }
    }

    #[test]
    fn lists_match() {
        assert_eq!(screen_index(Screen::Quick), 0);
        assert_eq!(SCREENS.len(), Screen::ALL.len());
    }

    #[test]
    fn countdown_lists() {
        assert_eq!(parse_countdowns("30, 60;120"), Some(vec![30, 60, 120]));
        assert_eq!(parse_countdowns(""), Some(vec![]));
        assert_eq!(parse_countdowns("30, soon"), None);
        assert_eq!(parse_countdowns("0"), None);
    }

    #[test]
    fn drafts_become_presets() {
        let preset = draft(0, "45", TIMER_MINUTES, "90").check().unwrap();
        assert_eq!((preset.screen, preset.screen_off_secs), (Screen::Quick, 45));
        assert_eq!(preset.timer, Timer::Minutes(90));
        assert_eq!(Draft::new(&preset).check(), Ok(preset));

        let preset = draft(1, "", TIMER_UNTIL, "17:30").check().unwrap();
        assert_eq!(preset.timer, Timer::Until(Clock { hour: 17, minute: 30 }));
        assert_eq!(Draft::new(&preset).check(), Ok(preset));
    }

    #[test]
    fn mistakes_point_at_the_control() {
        let problem = |draft: Draft| draft.check().unwrap_err().0;
        assert_eq!(problem(Draft { name: String::new(), ..draft(0, "60", 0, "") }), NAME);
        assert_eq!(problem(draft(0, "5", 0, "")), PRESET_SECS);
        assert_eq!(problem(draft(0, "60", TIMER_MINUTES, "x")), TIMER_VALUE);
        assert_eq!(problem(draft(0, "60", TIMER_UNTIL, "99:00")), TIMER_VALUE);
    }
}
