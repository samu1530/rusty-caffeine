//! Small helpers shared by the windows.

use crate::ffi::*;
use crate::util::wide;
use std::mem::size_of;
use std::ptr::null;

/// Converts a size at 100% scaling to the given DPI.
pub fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

/// Registers the class if needed and creates a hidden top-level window. Returns 0 on failure.
pub fn create_window(class: &str, title: &str, style: u32, ex_style: u32, proc: WndProc) -> HWND {
    let (class, title) = (wide(class), wide(title));
    unsafe {
        let instance = GetModuleHandleW(null());
        // winresource gives the exe icon the resource ID 1.
        let icon = LoadIconW(instance, 1 as *const u16);
        let info = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: icon,
            hCursor: LoadCursorW(0, IDC_ARROW as *const u16),
            hbrBackground: COLOR_BTNFACE + 1,
            lpszMenuName: null(),
            lpszClassName: class.as_ptr(),
            hIconSm: 0,
        };
        // Fails harmlessly when the class exists from an earlier window.
        RegisterClassExW(&info);
        CreateWindowExW(
            ex_style,
            class.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            0,
            0,
            0,
            0,
            instance,
            null(),
        )
    }
}

/// Creates a visible child control, to be positioned later.
pub fn child(
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    ex_style: u32,
    id: usize,
    font: HANDLE,
) -> HWND {
    let (class, text) = (wide(class), wide(text));
    unsafe {
        let hwnd = CreateWindowExW(
            ex_style,
            class.as_ptr(),
            text.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | style,
            0,
            0,
            0,
            0,
            parent,
            id as HANDLE,
            GetModuleHandleW(null()),
            null(),
        );
        SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
        hwnd
    }
}

/// The standard 9 pt Windows UI font.
pub fn font(dpi: u32) -> HANDLE {
    const DEFAULT_CHARSET: u32 = 1;
    const CLEARTYPE_QUALITY: u32 = 5;
    const FW_NORMAL: i32 = 400;
    let face = wide("Segoe UI");
    unsafe {
        CreateFontW(
            -scale(12, dpi),
            0,
            0,
            0,
            FW_NORMAL,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            face.as_ptr(),
        )
    }
}
