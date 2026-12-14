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

// Errors
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const ERROR_CANCELLED: u32 = 1223;

// Window messages
pub const WM_NULL: u32 = 0x0000;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_ENDSESSION: u32 = 0x0016;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_NOTIFY: u32 = 0x004E;
pub const WM_CONTEXTMENU: u32 = 0x007B;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_POWERBROADCAST: u32 = 0x0218;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_USER: u32 = 0x0400;
pub const WM_APP: u32 = 0x8000;

pub const PBT_APMSUSPEND: usize = 0x0004;
pub const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

// Window styles
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
pub const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_EX_TOPMOST: u32 = 0x0008;
pub const WS_EX_CLIENTEDGE: u32 = 0x0200;
pub const CW_USEDEFAULT: i32 = i32::MIN;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const COLOR_BTNFACE: isize = 15;
pub const IDC_ARROW: usize = 32512;
pub const SM_CXSMICON: i32 = 49;
pub const SPI_GETWORKAREA: u32 = 0x0030;
pub const MSGFLT_ALLOW: u32 = 1;

// Menus
pub const MF_STRING: u32 = 0x0000;
pub const MF_GRAYED: u32 = 0x0001;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_POPUP: u32 = 0x0010;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_NONOTIFY: u32 = 0x0080;
pub const TPM_RETURNCMD: u32 = 0x0100;

// Message boxes
pub const MB_OK: u32 = 0x0000;
pub const MB_YESNO: u32 = 0x0004;
pub const MB_ICONERROR: u32 = 0x0010;
pub const MB_ICONWARNING: u32 = 0x0030;
pub const MB_ICONINFORMATION: u32 = 0x0040;
pub const MB_DEFBUTTON2: u32 = 0x0100;
pub const IDYES: i32 = 6;

// Tray icon
pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIM_SETVERSION: u32 = 4;
pub const NIF_MESSAGE: u32 = 0x01;
pub const NIF_ICON: u32 = 0x02;
pub const NIF_TIP: u32 = 0x04;
pub const NIF_SHOWTIP: u32 = 0x80;
pub const NIN_SELECT: u32 = WM_USER;
pub const NIN_KEYSELECT: u32 = WM_USER + 1;

// Processes and tokens
pub const SYNCHRONIZE: u32 = 0x0010_0000;
pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub const TH32CS_SNAPPROCESS: u32 = 2;
pub const INFINITE: u32 = u32::MAX;
pub const WT_EXECUTEINWAITTHREAD: u32 = 0x4;
pub const WT_EXECUTEONLYONCE: u32 = 0x8;
pub const TOKEN_QUERY: u32 = 0x0008;
pub const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
pub const TOKEN_ELEVATION_CLASS: i32 = 20;
pub const SE_PRIVILEGE_ENABLED: u32 = 2;

// Power
pub const POWER_REQUEST_DISPLAY: i32 = 0;
pub const POWER_REQUEST_SYSTEM: i32 = 1;
pub const POWER_REQUEST_CONTEXT_SIMPLE_STRING: u32 = 1;
pub const SYSTEM_EXECUTION_STATE: i32 = 16;
pub const ES_SYSTEM_REQUIRED: u32 = 1;
pub const ES_DISPLAY_REQUIRED: u32 = 2;

// Registry
pub const HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
pub const RRF_RT_REG_SZ: u32 = 2;
pub const REG_SZ: u32 = 1;

// Event log
pub const EVT_QUERY_CHANNEL_PATH: u32 = 0x1;
pub const EVT_QUERY_REVERSE: u32 = 0x200;
pub const EVT_RENDER_XML: u32 = 1;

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
#[derive(Clone, Copy)]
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
pub struct MINMAXINFO {
    pub ptReserved: POINT,
    pub ptMaxSize: POINT,
    pub ptMaxPosition: POINT,
    pub ptMinTrackSize: POINT,
    pub ptMaxTrackSize: POINT,
}

#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: HWND,
    pub idFrom: usize,
    pub code: u32,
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
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: u32,
    pub dwICC: u32,
}

#[repr(C)]
pub struct TCITEMW {
    pub mask: u32,
    pub dwState: u32,
    pub dwStateMask: u32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: isize,
}

#[repr(C)]
pub struct LVCOLUMNW {
    pub mask: u32,
    pub fmt: i32,
    pub cx: i32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iSubItem: i32,
    pub iImage: i32,
    pub iOrder: i32,
    pub cxMin: i32,
    pub cxDefault: i32,
    pub cxIdeal: i32,
}

#[repr(C)]
pub struct LVITEMW {
    pub mask: u32,
    pub iItem: i32,
    pub iSubItem: i32,
    pub state: u32,
    pub stateMask: u32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: isize,
    pub iIndent: i32,
    pub iGroupId: i32,
    pub cColumns: u32,
    pub puColumns: *mut u32,
    pub piColFmt: *mut i32,
    pub iGroup: i32,
}

#[repr(C)]
pub struct SHELLEXECUTEINFOW {
    pub cbSize: u32,
    pub fMask: u32,
    pub hwnd: HWND,
    pub lpVerb: *const u16,
    pub lpFile: *const u16,
    pub lpParameters: *const u16,
    pub lpDirectory: *const u16,
    pub nShow: i32,
    pub hInstApp: HANDLE,
    pub lpIDList: *mut c_void,
    pub lpClass: *const u16,
    pub hkeyClass: HANDLE,
    pub dwHotKey: u32,
    pub hMonitor: HANDLE,
    pub hProcess: HANDLE,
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

/// The "simple string" form. The tail pads it to the size of the full union.
#[repr(C)]
pub struct REASON_CONTEXT {
    pub Version: u32,
    pub Flags: u32,
    pub SimpleReasonString: *mut u16,
    pub reserved: [usize; 2],
}

#[repr(C)]
pub struct LASTINPUTINFO {
    pub cbSize: u32,
    pub dwTime: u32,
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

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LUID {
    pub LowPart: u32,
    pub HighPart: i32,
}

/// TOKEN_PRIVILEGES with exactly one entry.
#[repr(C)]
pub struct TOKEN_PRIVILEGE {
    pub PrivilegeCount: u32,
    pub Luid: LUID,
    pub Attributes: u32,
}

// Catch layout mistakes at compile time (sizes are for 64-bit Windows).
#[cfg(target_pointer_width = "64")]
const _: () = {
    use std::mem::size_of;
    assert!(size_of::<MSG>() == 48);
    assert!(size_of::<WNDCLASSEXW>() == 80);
    assert!(size_of::<NMHDR>() == 24);
    assert!(size_of::<NOTIFYICONDATAW>() == 976);
    assert!(size_of::<TCITEMW>() == 40);
    assert!(size_of::<LVCOLUMNW>() == 56);
    assert!(size_of::<LVITEMW>() == 88);
    assert!(size_of::<SHELLEXECUTEINFOW>() == 112);
    assert!(size_of::<PROCESSENTRY32W>() == 568);
    assert!(size_of::<REASON_CONTEXT>() == 32);
    assert!(size_of::<TOKEN_PRIVILEGE>() == 16);
};

#[link(name = "kernel32")]
extern "system" {
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn LocalFree(p: *mut c_void) -> *mut c_void;
    pub fn GetModuleHandleW(name: *const u16) -> HANDLE;
    pub fn CreateMutexW(attrs: *const c_void, owner: BOOL, name: *const u16) -> HANDLE;
    pub fn GetTickCount64() -> u64;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn GetCurrentProcessId() -> u32;
    pub fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    pub fn ProcessIdToSessionId(pid: u32, session: *mut u32) -> BOOL;
    pub fn QueryFullProcessImageNameW(h: HANDLE, flags: u32, buf: *mut u16, len: *mut u32)
        -> BOOL;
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
    pub fn UnregisterWaitEx(wait: HANDLE, completion: HANDLE) -> BOOL;
    pub fn PowerCreateRequest(context: *const REASON_CONTEXT) -> HANDLE;
    pub fn PowerSetRequest(h: HANDLE, kind: i32) -> BOOL;
    pub fn GetSystemDirectoryW(buf: *mut u16, len: u32) -> u32;
    pub fn GetWindowsDirectoryW(buf: *mut u16, len: u32) -> u32;
    pub fn MultiByteToWideChar(
        cp: u32,
        flags: u32,
        src: *const u8,
        src_len: i32,
        dst: *mut u16,
        dst_len: i32,
    ) -> i32;
    // FILETIME is passed as a u64; both are 8 bytes, low half first.
    pub fn GetSystemTimeAsFileTime(ft: *mut u64);
    pub fn FileTimeToSystemTime(ft: *const u64, st: *mut SYSTEMTIME) -> BOOL;
    pub fn SystemTimeToFileTime(st: *const SYSTEMTIME, ft: *mut u64) -> BOOL;
    pub fn SystemTimeToTzSpecificLocalTime(
        tz: *const c_void,
        utc: *const SYSTEMTIME,
        local: *mut SYSTEMTIME,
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
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn IsDialogMessageW(dialog: HWND, msg: *const MSG) -> BOOL;
    pub fn PostMessageW(hwnd: HWND, msg: u32, w: usize, l: isize) -> BOOL;
    pub fn SendMessageW(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize;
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
    pub fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn IsIconic(hwnd: HWND) -> BOOL;
    pub fn EnableWindow(hwnd: HWND, enable: BOOL) -> BOOL;
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    pub fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, w: i32, h: i32, f: u32) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: BOOL) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
    pub fn GetDpiForSystem() -> u32;
    pub fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
    pub fn AdjustWindowRectExForDpi(
        rect: *mut RECT,
        style: u32,
        menu: BOOL,
        ex_style: u32,
        dpi: u32,
    ) -> BOOL;
    pub fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, flags: u32) -> BOOL;
    pub fn LoadCursorW(instance: HANDLE, name: *const u16) -> HANDLE;
    pub fn LoadIconW(instance: HANDLE, name: *const u16) -> HANDLE;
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
    pub fn GetLastInputInfo(info: *mut LASTINPUTINFO) -> BOOL;
    pub fn GetCursorPos(pt: *mut POINT) -> BOOL;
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

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(action: u32, data: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteExW(info: *mut SHELLEXECUTEINFOW) -> BOOL;
    pub fn SHQueryUserNotificationState(state: *mut i32) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(init: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "powrprof")]
extern "system" {
    pub fn SetSuspendState(hibernate: u8, force: u8, disable_wake: u8) -> u8;
    pub fn CallNtPowerInformation(
        level: i32,
        input: *const c_void,
        input_len: u32,
        output: *mut c_void,
        output_len: u32,
    ) -> i32;
    pub fn PowerGetActiveScheme(root: HANDLE, scheme: *mut *mut GUID) -> u32;
    pub fn PowerReadACValueIndex(
        root: HANDLE,
        scheme: *const GUID,
        subgroup: *const GUID,
        setting: *const GUID,
        value: *mut u32,
    ) -> u32;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn OpenProcessToken(process: HANDLE, access: u32, token: *mut HANDLE) -> BOOL;
    pub fn GetTokenInformation(
        token: HANDLE,
        class: i32,
        data: *mut c_void,
        len: u32,
        needed: *mut u32,
    ) -> BOOL;
    pub fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: *mut LUID) -> BOOL;
    pub fn AdjustTokenPrivileges(
        token: HANDLE,
        disable_all: BOOL,
        new: *const TOKEN_PRIVILEGE,
        len: u32,
        previous: *mut c_void,
        needed: *mut u32,
    ) -> BOOL;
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

#[link(name = "wevtapi")]
extern "system" {
    pub fn EvtQuery(session: HANDLE, path: *const u16, query: *const u16, flags: u32) -> HANDLE;
    pub fn EvtNext(
        results: HANDLE,
        count: u32,
        events: *mut HANDLE,
        timeout: u32,
        flags: u32,
        returned: *mut u32,
    ) -> BOOL;
    pub fn EvtRender(
        context: HANDLE,
        event: HANDLE,
        flags: u32,
        buffer_bytes: u32,
        buffer: *mut c_void,
        used_bytes: *mut u32,
        properties: *mut u32,
    ) -> BOOL;
    pub fn EvtClose(h: HANDLE) -> BOOL;
}
