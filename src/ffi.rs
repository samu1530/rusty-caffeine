//! Hand-written declarations for the few Win32 APIs the app uses.
//!
//! All handle types are plain `isize` (0 = null), which has the same ABI as a pointer.
// Struct fields we never read still have to be declared to get the layout right.
#![allow(dead_code, non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HANDLE = isize;
pub type HWND = isize;
pub type BOOL = i32;
pub type WndProc = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;
pub type WaitCallback = unsafe extern "system" fn(*mut c_void, u8);

pub const INVALID_HANDLE: HANDLE = -1;
pub const ERROR_INVALID_PARAMETER: u32 = 87;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

// Window messages
pub const WM_NULL: u32 = 0x0000;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_TIMECHANGE: u32 = 0x001E;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_ENDSESSION: u32 = 0x0016;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_POWERBROADCAST: u32 = 0x0218;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_WTSSESSION_CHANGE: u32 = 0x02B1;
pub const WM_APP: u32 = 0x8000;

pub const PBT_APMRESUMESUSPEND: usize = 0x0007;
pub const PBT_APMPOWERSTATUSCHANGE: usize = 0x000A;
pub const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;
pub const PBT_POWERSETTINGCHANGE: usize = 0x8013;
pub const WTS_SESSION_LOCK: usize = 7;
pub const WTS_SESSION_UNLOCK: usize = 8;

// Menus and message boxes
pub const MF_STRING: u32 = 0x0000;
pub const MF_GRAYED: u32 = 0x0001;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_POPUP: u32 = 0x0010;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_NONOTIFY: u32 = 0x0080;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const MB_ICONWARNING: u32 = 0x0030;
pub const MB_ICONINFORMATION: u32 = 0x0040;

// Windows and controls
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_EX_CLIENTEDGE: u32 = 0x0200;
pub const CW_USEDEFAULT: i32 = i32::MIN;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const COLOR_BTNFACE: isize = 15;
pub const IDC_ARROW: usize = 32512;

// Tray icon
pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 1;
pub const NIF_ICON: u32 = 2;
pub const NIF_TIP: u32 = 4;
pub const SM_CXSMICON: i32 = 49;
pub const MSGFLT_ALLOW: u32 = 1;

// Waiting
pub const SYNCHRONIZE: u32 = 0x0010_0000;
pub const TH32CS_SNAPPROCESS: u32 = 2;
pub const INFINITE: u32 = u32::MAX;
pub const WT_EXECUTEINWAITTHREAD: u32 = 0x4;
pub const WT_EXECUTEONLYONCE: u32 = 0x8;
pub const FILE_NOTIFY_CHANGE_FILE_NAME: u32 = 0x01;
pub const FILE_NOTIFY_CHANGE_LAST_WRITE: u32 = 0x10;

// Keep-awake flags
pub const ES_SYSTEM_REQUIRED: u32 = 0x1;
pub const ES_DISPLAY_REQUIRED: u32 = 0x2;
pub const ES_CONTINUOUS: u32 = 0x8000_0000;

// Registry
pub const HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
pub const HKEY_LOCAL_MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
pub const REG_SZ: u32 = 1;
pub const RRF_RT_REG_SZ: u32 = 0x02;
pub const RRF_RT_REG_DWORD: u32 = 0x10;

// Console
pub const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
pub const STD_OUTPUT_HANDLE: u32 = -11_i32 as u32;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const FILE_SHARE_READ_WRITE: u32 = 3;
pub const OPEN_EXISTING: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: u32,
    pub dwICC: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GUID(pub u32, pub u16, pub u16, pub [u8; 8]);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: WndProc,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HANDLE,
    pub hIcon: HANDLE,
    pub hCursor: HANDLE,
    pub hbrBackground: HANDLE,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HANDLE,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HANDLE,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: GUID,
    pub hBalloonIcon: HANDLE,
}

#[repr(C)]
pub struct PROCESSENTRY32W {
    pub dwSize: u32,
    pub cntUsage: u32,
    pub th32ProcessID: u32,
    pub th32DefaultHeapID: usize,
    pub th32ModuleID: u32,
    pub cntThreads: u32,
    pub th32ParentProcessID: u32,
    pub pcPriClassBase: i32,
    pub dwFlags: u32,
    pub szExeFile: [u16; 260],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SYSTEMTIME {
    pub wYear: u16,
    pub wMonth: u16,
    pub wDayOfWeek: u16,
    pub wDay: u16,
    pub wHour: u16,
    pub wMinute: u16,
    pub wSecond: u16,
    pub wMilliseconds: u16,
}

// Catch layout mistakes at compile time (sizes are for 64-bit Windows).
#[cfg(target_pointer_width = "64")]
const _: () = {
    use std::mem::size_of;
    assert!(size_of::<MSG>() == 48);
    assert!(size_of::<MONITORINFO>() == 40);
    assert!(size_of::<WNDCLASSEXW>() == 80);
    assert!(size_of::<NOTIFYICONDATAW>() == 976);
    assert!(size_of::<PROCESSENTRY32W>() == 568);
};

#[link(name = "kernel32")]
extern "system" {
    pub fn GetLastError() -> u32;
    pub fn LocalFree(p: *mut c_void) -> *mut c_void;
    pub fn GetLocaleInfoEx(locale: *const u16, kind: u32, buf: *mut u16, len: i32) -> i32;
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn GetModuleHandleW(name: *const u16) -> HANDLE;
    pub fn CreateMutexW(attrs: *const c_void, owner: BOOL, name: *const u16) -> HANDLE;
    pub fn CreateEventW(attrs: *const c_void, manual: BOOL, set: BOOL, name: *const u16) -> HANDLE;
    pub fn GetTickCount64() -> u64;
    pub fn GetCurrentProcessId() -> u32;
    pub fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    pub fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    pub fn Process32FirstW(snap: HANDLE, entry: *mut PROCESSENTRY32W) -> BOOL;
    pub fn Process32NextW(snap: HANDLE, entry: *mut PROCESSENTRY32W) -> BOOL;
    pub fn RegisterWaitForSingleObject(
        wait: *mut HANDLE,
        object: HANDLE,
        callback: WaitCallback,
        context: *mut c_void,
        ms: u32,
        flags: u32,
    ) -> BOOL;
    pub fn FindFirstChangeNotificationW(path: *const u16, subtree: BOOL, filter: u32) -> HANDLE;
    pub fn FindNextChangeNotification(h: HANDLE) -> BOOL;
    pub fn SetThreadExecutionState(flags: u32) -> u32;
    pub fn AttachConsole(pid: u32) -> BOOL;
    pub fn GetStdHandle(which: u32) -> HANDLE;
    pub fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        attrs: *const c_void,
        disposition: u32,
        flags: u32,
        template: HANDLE,
    ) -> HANDLE;
    pub fn WriteFile(
        h: HANDLE,
        data: *const u8,
        len: u32,
        written: *mut u32,
        overlapped: *mut c_void,
    ) -> BOOL;
    // FILETIME is passed as a u64; both are 8 bytes, low half first.
    pub fn GetSystemTimeAsFileTime(ft: *mut u64);
    pub fn FileTimeToSystemTime(ft: *const u64, st: *mut SYSTEMTIME) -> BOOL;
    pub fn SystemTimeToFileTime(st: *const SYSTEMTIME, ft: *mut u64) -> BOOL;
    pub fn SystemTimeToTzSpecificLocalTime(
        tz: *const c_void,
        utc: *const SYSTEMTIME,
        local: *mut SYSTEMTIME,
    ) -> BOOL;
    pub fn TzSpecificLocalTimeToSystemTime(
        tz: *const c_void,
        local: *const SYSTEMTIME,
        utc: *mut SYSTEMTIME,
    ) -> BOOL;
    pub fn GetDateFormatEx(
        locale: *const u16,
        flags: u32,
        st: *const SYSTEMTIME,
        format: *const u16,
        buf: *mut u16,
        len: i32,
        calendar: *const u16,
    ) -> i32;
    pub fn GetTimeFormatEx(
        locale: *const u16,
        flags: u32,
        st: *const SYSTEMTIME,
        format: *const u16,
        buf: *mut u16,
        len: i32,
    ) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(class: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HANDLE,
        instance: HANDLE,
        param: *const c_void,
    ) -> HWND;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize;
    pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> BOOL;
    pub fn TranslateMessage(msg: *const MSG) -> BOOL;
    pub fn IsDialogMessageW(dialog: HWND, msg: *const MSG) -> BOOL;
    pub fn SendMessageW(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize;
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn PostMessageW(hwnd: HWND, msg: u32, w: usize, l: isize) -> BOOL;
    pub fn PostQuitMessage(code: i32);
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn ChangeWindowMessageFilterEx(
        hwnd: HWND,
        msg: u32,
        action: u32,
        result: *mut c_void,
    ) -> BOOL;
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, callback: *const c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    pub fn RegisterPowerSettingNotification(hwnd: HWND, setting: *const GUID, flags: u32) -> HANDLE;
    pub fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    pub fn IsIconic(hwnd: HWND) -> BOOL;
    pub fn GetFocus() -> HWND;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn EnableWindow(hwnd: HWND, enable: BOOL) -> BOOL;
    pub fn GetDlgItem(hwnd: HWND, id: i32) -> HWND;
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    pub fn GetWindowTextW(hwnd: HWND, buf: *mut u16, len: i32) -> i32;
    pub fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, w: i32, h: i32, f: u32) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: BOOL) -> BOOL;
    pub fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HANDLE;
    pub fn GetMonitorInfoW(monitor: HANDLE, info: *mut MONITORINFO) -> BOOL;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
    pub fn AdjustWindowRectExForDpi(
        rect: *mut RECT,
        style: u32,
        menu: BOOL,
        ex_style: u32,
        dpi: u32,
    ) -> BOOL;
    pub fn LoadCursorW(instance: HANDLE, name: *const u16) -> HANDLE;
    pub fn LoadIconW(instance: HANDLE, name: *const u16) -> HANDLE;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn GetCursorPos(pt: *mut POINT) -> BOOL;
    pub fn GetDpiForSystem() -> u32;
    pub fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
    pub fn CreateIcon(
        instance: HANDLE,
        w: i32,
        h: i32,
        planes: u8,
        bits: u8,
        and_mask: *const u8,
        pixels: *const u8,
    ) -> HANDLE;
    pub fn DestroyIcon(icon: HANDLE) -> BOOL;
    pub fn CreatePopupMenu() -> HANDLE;
    pub fn DestroyMenu(menu: HANDLE) -> BOOL;
    pub fn AppendMenuW(menu: HANDLE, flags: u32, id: usize, text: *const u16) -> BOOL;
    pub fn TrackPopupMenuEx(
        menu: HANDLE,
        flags: u32,
        x: i32,
        y: i32,
        hwnd: HWND,
        params: *const c_void,
    ) -> i32;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, title: *const u16, flags: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(action: u32, data: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegGetValueW(
        key: HANDLE,
        subkey: *const u16,
        value: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut c_void,
        len: *mut u32,
    ) -> i32;
    pub fn RegSetKeyValueW(
        key: HANDLE,
        subkey: *const u16,
        value: *const u16,
        kind: u32,
        data: *const c_void,
        len: u32,
    ) -> i32;
    pub fn RegDeleteKeyValueW(key: HANDLE, subkey: *const u16, value: *const u16) -> i32;
}

#[link(name = "oleaut32")]
extern "system" {
    pub fn VarDateFromStr(text: *const u16, locale: u32, flags: u32, date: *mut f64) -> i32;
    pub fn VariantTimeToSystemTime(date: f64, st: *mut SYSTEMTIME) -> i32;
}

#[link(name = "wtsapi32")]
extern "system" {
    pub fn WTSRegisterSessionNotification(hwnd: HWND, flags: u32) -> BOOL;
    pub fn WTSQuerySessionInformationW(
        server: HANDLE,
        session: u32,
        class: i32,
        buffer: *mut *mut u8,
        bytes: *mut u32,
    ) -> BOOL;
    pub fn WTSFreeMemory(p: *mut c_void);
}

#[link(name = "powrprof")]
extern "system" {
    pub fn PowerGetActiveScheme(root: HANDLE, scheme: *mut *mut GUID) -> u32;
    pub fn PowerSetActiveScheme(root: HANDLE, scheme: *const GUID) -> u32;
    pub fn PowerReadACValueIndex(
        root: HANDLE,
        scheme: *const GUID,
        subgroup: *const GUID,
        setting: *const GUID,
        value: *mut u32,
    ) -> u32;
    pub fn PowerWriteACValueIndex(
        root: HANDLE,
        scheme: *const GUID,
        subgroup: *const GUID,
        setting: *const GUID,
        value: u32,
    ) -> u32;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(init: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> HANDLE;
    pub fn DeleteObject(h: HANDLE) -> BOOL;
}
