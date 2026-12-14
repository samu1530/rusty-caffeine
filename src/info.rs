//! The info window: what's blocking sleep, the sleep log and the wake log.

use crate::app::{self, Mode};
use crate::ffi::*;
use crate::util::{fmt_dur, fmt_time, message, wide};
use crate::{blockers, log, power, ui, wake};
use std::cell::{Cell, RefCell};
use std::mem::{size_of, zeroed};

pub const TAB_BLOCKERS: usize = 0;
pub const TAB_SLEEP: usize = 1;
pub const TAB_WAKE: usize = 2;

const MAX_WAKES: usize = 100;
const MAX_SLEEP_LINES: usize = 500;
/// Sleeps shorter than this are marked, because the wake was probably accidental.
const SHORT_SLEEP_SECS: u64 = 300;

const ID_CLOSE: usize = 2; // IDCANCEL, sent by the Escape key
const ID_TABS: usize = 100;
const ID_REFRESH: usize = 101;
const ID_ADMIN: usize = 102;
const ID_OVERRIDE: usize = 103;
const ID_LIST: usize = 104;

// Common control messages
const ICC_LISTVIEW_CLASSES: u32 = 0x1;
const ICC_TAB_CLASSES: u32 = 0x8;
const TCIF_TEXT: u32 = 1;
const TCM_GETCURSEL: u32 = 0x130B;
const TCM_SETCURSEL: u32 = 0x130C;
const TCM_INSERTITEMW: u32 = 0x133E;
const TCN_SELCHANGE: u32 = -551_i32 as u32;
const LVS_REPORT: u32 = 0x1;
const LVS_SINGLESEL: u32 = 0x4;
const LVS_SHOWSELALWAYS: u32 = 0x8;
const LVS_NOSORTHEADER: u32 = 0x8000;
const LVS_EX_FULLROWSELECT: isize = 0x20;
const LVS_EX_INFOTIP: isize = 0x400;
const LVS_EX_DOUBLEBUFFER: isize = 0x1_0000;
const LVCF_WIDTH: u32 = 0x2;
const LVCF_TEXT: u32 = 0x4;
const LVIF_TEXT: u32 = 0x1;
const LVNI_SELECTED: isize = 0x2;
const LVM_DELETEALLITEMS: u32 = 0x1009;
const LVM_GETNEXTITEM: u32 = 0x100C;
const LVM_DELETECOLUMN: u32 = 0x101C;
const LVM_SETCOLUMNWIDTH: u32 = 0x101E;
const LVM_SETEXTENDEDLISTVIEWSTYLE: u32 = 0x1036;
const LVM_INSERTITEMW: u32 = 0x104D;
const LVM_INSERTCOLUMNW: u32 = 0x1061;
const LVM_SETITEMTEXTW: u32 = 0x1074;
const LVN_ITEMCHANGED: u32 = -101_i32 as u32;
const LVSCW_AUTOSIZE_USEHEADER: isize = -2;
const BCM_SETSHIELD: u32 = 0x160C;

#[derive(Clone, Copy)]
struct Ui {
    hwnd: HWND,
    tabs: HWND,
    status: HWND,
    list: HWND,
    refresh: HWND,
    admin: HWND,
    over: HWND,
    font: HANDLE,
}

impl Ui {
    fn controls(&self) -> [HWND; 6] {
        [self.tabs, self.status, self.list, self.refresh, self.admin, self.over]
    }
}

/// What the Ignore button acts on, one per row of the blockers tab.
#[derive(Clone)]
struct Target {
    kind: String,
    name: String,
    ignored: bool,
}

thread_local! {
    static UI: Cell<Option<Ui>> = const { Cell::new(None) };
    static TARGETS: RefCell<Vec<Target>> = const { RefCell::new(Vec::new()) };
}

pub fn handle() -> HWND {
    UI.get().map_or(0, |ui| ui.hwnd)
}

/// Opens the window, or brings it to the front, on the given tab.
pub fn open(tab: usize) {
    let Some(ui) = UI.get().or_else(create) else { return };
    unsafe {
        SendMessageW(ui.tabs, TCM_SETCURSEL, tab, 0);
        fill(ui);
        ShowWindow(ui.hwnd, if IsIconic(ui.hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(ui.hwnd);
        SetFocus(ui.list);
    }
}

fn create() -> Option<Ui> {
    let init = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_LISTVIEW_CLASSES | ICC_TAB_CLASSES,
    };
    unsafe { InitCommonControlsEx(&init) };

    let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
    let hwnd = ui::create_window("RustyCaffeineInfo", "Rusty Caffeine", style, 0, proc);
    if hwnd == 0 {
        return None;
    }
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let font = ui::font(dpi);
    let button = |text: &str, id: usize| ui::child(hwnd, "BUTTON", text, WS_TABSTOP, 0, id, font);
    let list_style =
        WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER;
    let ui = Ui {
        hwnd,
        tabs: ui::child(hwnd, "SysTabControl32", "", WS_TABSTOP, 0, ID_TABS, font),
        status: ui::child(hwnd, "STATIC", "", 0, 0, 0, font),
        list: ui::child(hwnd, "SysListView32", "", list_style, WS_EX_CLIENTEDGE, ID_LIST, font),
        refresh: button("Refresh", ID_REFRESH),
        admin: button("Restart as Admin", ID_ADMIN),
        over: button("Ignore", ID_OVERRIDE),
        font,
    };
    UI.set(Some(ui));

    unsafe {
        for (i, title) in ["Blocking sleep now", "Sleep log", "Wake log"].iter().enumerate() {
            let mut title = wide(title);
            let mut item: TCITEMW = zeroed();
            item.mask = TCIF_TEXT;
            item.pszText = title.as_mut_ptr();
            let item: *const TCITEMW = &item;
            SendMessageW(ui.tabs, TCM_INSERTITEMW, i, item as isize);
        }
        let ex = LVS_EX_FULLROWSELECT | LVS_EX_INFOTIP | LVS_EX_DOUBLEBUFFER;
        SendMessageW(ui.list, LVM_SETEXTENDEDLISTVIEWSTYLE, ex as usize, ex);
        SendMessageW(ui.admin, BCM_SETSHIELD, 0, 1);
        // Windows picked the position; this sets the size and triggers the first layout.
        let (w, h) = (ui::scale(760, dpi), ui::scale(440, dpi));
        SetWindowPos(hwnd, 0, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
    Some(ui)
}

fn layout(ui: Ui) {
    unsafe {
        let dpi = GetDpiForWindow(ui.hwnd);
        let s = |v: i32| ui::scale(v, dpi);
        let mut rect = RECT::default();
        GetClientRect(ui.hwnd, &mut rect);
        let (w, h, m) = (rect.right, rect.bottom, s(12));
        let buttons = h - m - s(28);
        MoveWindow(ui.tabs, m, s(8), w - 2 * m, s(26), 1);
        MoveWindow(ui.status, m, s(44), w - 2 * m, s(20), 1);
        MoveWindow(ui.list, m, s(70), w - 2 * m, (buttons - m - s(70)).max(0), 1);
        MoveWindow(ui.refresh, w - m - s(96), buttons, s(96), s(28), 1);
        MoveWindow(ui.admin, m, buttons, s(160), s(28), 1);
        MoveWindow(ui.over, m, buttons, s(160), s(28), 1);
        SendMessageW(ui.list, LVM_SETCOLUMNWIDTH, last_column(ui), LVSCW_AUTOSIZE_USEHEADER);
    }
}

fn current_tab(ui: Ui) -> usize {
    unsafe { SendMessageW(ui.tabs, TCM_GETCURSEL, 0, 0) }.max(0) as usize
}

fn columns(tab: usize) -> &'static [(&'static str, i32)] {
    match tab {
        TAB_BLOCKERS => &[("Keeps on", 90), ("Type", 80), ("Name", 240), ("Reason", 0)],
        TAB_SLEEP => &[("When", 170), ("What happened", 0)],
        _ => &[("Woke at", 170), ("Slept for", 160), ("Woken by", 0)],
    }
}

fn last_column(ui: Ui) -> usize {
    columns(current_tab(ui)).len() - 1
}

/// Loads the current tab.
fn fill(ui: Ui) {
    let tab = current_tab(ui);
    let mut targets = Vec::new();
    let (status, rows) = match tab {
        TAB_BLOCKERS => blocker_rows(&mut targets),
        TAB_SLEEP => {
            app::log_seen();
            sleep_rows()
        }
        _ => wake_rows(),
    };
    TARGETS.set(targets);

    let elevated = app::with(|a| a.elevated);
    let show = |visible: bool| if visible { SW_SHOW } else { SW_HIDE };
    unsafe {
        SetWindowTextW(ui.status, wide(&status).as_ptr());
        ShowWindow(ui.admin, show(!elevated && tab != TAB_WAKE));
        ShowWindow(ui.over, show(elevated && tab == TAB_BLOCKERS));
        SendMessageW(ui.list, LVM_DELETEALLITEMS, 0, 0);
        while SendMessageW(ui.list, LVM_DELETECOLUMN, 0, 0) != 0 {}
        let dpi = GetDpiForWindow(ui.hwnd);
        for (i, (title, width)) in columns(tab).iter().enumerate() {
            let mut title = wide(title);
            let mut column: LVCOLUMNW = zeroed();
            column.mask = LVCF_TEXT | LVCF_WIDTH;
            column.cx = ui::scale(*width, dpi);
            column.pszText = title.as_mut_ptr();
            let column: *const LVCOLUMNW = &column;
            SendMessageW(ui.list, LVM_INSERTCOLUMNW, i, column as isize);
        }
        for (i, row) in rows.iter().enumerate() {
            for (j, text) in row.iter().enumerate() {
                let mut text = wide(text);
                let mut item: LVITEMW = zeroed();
                item.mask = LVIF_TEXT;
                item.iItem = i as i32;
                item.iSubItem = j as i32;
                item.pszText = text.as_mut_ptr();
                let item: *const LVITEMW = &item;
                let msg = if j == 0 { LVM_INSERTITEMW } else { LVM_SETITEMTEXTW };
                // INSERTITEM ignores wParam; SETITEMTEXT takes the row there.
                SendMessageW(ui.list, msg, if j == 0 { 0 } else { i }, item as isize);
            }
        }
        SendMessageW(ui.list, LVM_SETCOLUMNWIDTH, last_column(ui), LVSCW_AUTOSIZE_USEHEADER);
    }
    update_override_button(ui);
}

type Rows = Vec<Vec<String>>;

fn blocker_rows(targets: &mut Vec<Target>) -> (String, Rows) {
    let (elevated, active) = app::with(|a| (a.elevated, a.mode != Mode::Normal));
    let mut rows = Rows::new();
    let list = if elevated { blockers::requests() } else { None };
    let status = match &list {
        Some(list) if list.is_empty() => "Nothing else is blocking sleep right now.",
        Some(_) => "These are blocking sleep right now. Windows can ignore one until you undo it.",
        None if elevated => "Windows couldn't list what's blocking sleep.",
        None if active => {
            "Rusty Caffeine is keeping the PC awake. Restart as Admin to check for anything else."
        }
        None if power::execution_state() & (ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) != 0 => {
            "Something is blocking sleep right now. Restart as Admin to see what."
        }
        None => "Nothing is blocking sleep right now.",
    };
    for b in list.unwrap_or_default() {
        let keeps_on = match b.category.as_str() {
            "DISPLAY" => "Screen",
            "SYSTEM" => "PC",
            "AWAYMODE" => "Away mode",
            _ => "App",
        };
        rows.push(vec![keeps_on.to_string(), kind_label(&b.kind), b.name.clone(), b.reason]);
        targets.push(Target { kind: b.kind, name: b.name, ignored: false });
    }
    for o in blockers::overrides() {
        rows.push(vec![
            "Ignored".to_string(),
            kind_label(&o.kind),
            o.name.clone(),
            "Windows ignores its requests to stay awake".to_string(),
        ]);
        targets.push(Target { kind: o.kind, name: o.name, ignored: true });
    }
    (status.to_string(), rows)
}

fn kind_label(kind: &str) -> String {
    match kind {
        "PROCESS" => "App",
        "SERVICE" => "Service",
        "DRIVER" => "Driver",
        other => other,
    }
    .to_string()
}

fn sleep_rows() -> (String, Rows) {
    let status = match power::sleep_timeout() {
        0 => "Windows is set to never sleep, so there's nothing to check.".to_string(),
        secs => format!(
            "Times the PC should have slept but didn't. Windows is set to sleep after {}.",
            fmt_dur(secs.into())
        ),
    };
    let rows = log::read(log::SLEEP)
        .into_iter()
        .take(MAX_SLEEP_LINES)
        .map(|e| vec![fmt_time(e.time), e.text])
        .collect();
    (status, rows)
}

fn wake_rows() -> (String, Rows) {
    let hints = log::read(log::WAKE_HINT);
    let rows = wake::read(MAX_WAKES)
        .iter()
        .map(|w| {
            let secs = w.slept_secs();
            let mut slept = fmt_dur(secs);
            if secs < SHORT_SLEEP_SECS {
                slept += " (short)";
            }
            let hint = wake::hint_for(w, &hints);
            vec![fmt_time(w.woke_at), slept, w.describe(hint.as_deref())]
        })
        .collect();
    ("What woke the PC each time, newest first. Short sleeps are often accidental.".into(), rows)
}

fn selected_target(ui: Ui) -> Option<Target> {
    let row = unsafe { SendMessageW(ui.list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED) };
    let row = usize::try_from(row).ok()?;
    TARGETS.with(|t| t.borrow().get(row).cloned())
}

fn update_override_button(ui: Ui) {
    let target = selected_target(ui);
    let text = match &target {
        Some(t) if t.ignored => "Stop ignoring",
        _ => "Ignore",
    };
    unsafe {
        SetWindowTextW(ui.over, wide(text).as_ptr());
        EnableWindow(ui.over, target.is_some().into());
    }
}

fn toggle_override(ui: Ui) {
    let Some(target) = selected_target(ui) else { return };
    if !target.ignored {
        let text = format!(
            "Make Windows ignore requests to stay awake from \"{}\"?\n\n\
             The PC may then sleep while it's busy, for example during playback or a download. \
             This lasts until you select it here and choose \"Stop ignoring\".",
            target.name
        );
        if message(ui.hwnd, &text, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) != IDYES {
            return;
        }
    }
    if !blockers::set_override(&target.kind, &target.name, !target.ignored) {
        message(ui.hwnd, "Windows didn't accept the change.", MB_OK | MB_ICONERROR);
    }
    fill(ui);
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    // Messages sent while the window is still being created have no Ui yet.
    let Some(ui) = UI.get() else { return DefWindowProcW(hwnd, msg, w, l) };
    match msg {
        WM_SIZE => {
            layout(ui);
            0
        }
        WM_GETMINMAXINFO => {
            let dpi = GetDpiForWindow(hwnd);
            let info = &mut *(l as *mut MINMAXINFO);
            info.ptMinTrackSize = POINT { x: ui::scale(520, dpi), y: ui::scale(280, dpi) };
            0
        }
        WM_DPICHANGED => {
            let font = ui::font((w & 0xFFFF) as u32);
            for control in ui.controls() {
                SendMessageW(control, WM_SETFONT, font as usize, 1);
            }
            DeleteObject(ui.font);
            UI.set(Some(Ui { font, ..ui }));
            let r = *(l as *const RECT);
            let (width, height) = (r.right - r.left, r.bottom - r.top);
            SetWindowPos(hwnd, 0, r.left, r.top, width, height, SWP_NOZORDER | SWP_NOACTIVATE);
            0
        }
        WM_NOTIFY => {
            let header = &*(l as *const NMHDR);
            match (header.idFrom, header.code) {
                (ID_TABS, TCN_SELCHANGE) => fill(ui),
                (ID_LIST, LVN_ITEMCHANGED) => update_override_button(ui),
                _ => return DefWindowProcW(hwnd, msg, w, l),
            }
            0
        }
        WM_COMMAND => {
            match w & 0xFFFF {
                ID_REFRESH => fill(ui),
                ID_ADMIN => app::restart_as_admin(),
                ID_OVERRIDE => toggle_override(ui),
                ID_CLOSE => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            UI.set(None);
            TARGETS.set(Vec::new());
            DeleteObject(ui.font);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
