//! The tray icon. Its images are drawn in code, so they're sharp at any display scale.

use crate::ffi::*;
use crate::WM_TRAY;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};

const ICON_ID: u32 = 1;

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    /// Normal Windows sleep.
    Moon,
    /// Keeping the PC awake.
    Cup,
    /// Sleep was blocked by something else.
    Warning,
}

struct Shown {
    icon: Icon,
    tip: String,
    handle: HANDLE,
}

thread_local! {
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
}

/// Adds or updates the icon. Does nothing if it already looks like this.
pub fn show(hwnd: HWND, icon: Icon, tip: &str) {
    let same = SHOWN.with(|s| {
        s.borrow().as_ref().is_some_and(|shown| shown.icon == icon && shown.tip == tip)
    });
    if same {
        return;
    }
    // Don't hold the borrow during shell calls: they can dispatch messages to us.
    let old = SHOWN.take();
    let handle = draw(icon);
    let mut data = data(hwnd);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
    data.uCallbackMessage = WM_TRAY;
    data.hIcon = handle;
    // Leave room for the final NUL.
    for (dst, src) in data.szTip[..127].iter_mut().zip(tip.encode_utf16()) {
        *dst = src;
    }
    let ok = unsafe {
        if old.is_some() {
            Shell_NotifyIconW(NIM_MODIFY, &data) != 0
        } else {
            let added = Shell_NotifyIconW(NIM_ADD, &data) != 0;
            data.uVersion = 4;
            added && Shell_NotifyIconW(NIM_SETVERSION, &data) != 0
        }
    };
    if let Some(old) = old {
        unsafe { DestroyIcon(old.handle) };
    }
    if ok {
        SHOWN.set(Some(Shown { icon, tip: tip.to_string(), handle }));
    } else {
        // Explorer isn't ready or lost the icon. Start clean; the next tick adds it again.
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &data);
            DestroyIcon(handle);
        }
    }
}

/// Forgets the icon after Explorer restarts, so the next `show` adds it again.
pub fn forget() {
    if let Some(old) = SHOWN.take() {
        unsafe { DestroyIcon(old.handle) };
    }
}

pub fn remove(hwnd: HWND) {
    unsafe { Shell_NotifyIconW(NIM_DELETE, &data(hwnd)) };
    forget();
}

fn data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = ICON_ID;
    data
}

fn draw(icon: Icon) -> HANDLE {
    let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()) }.clamp(16, 256);
    let pixels = render(icon, size as usize);
    // Unused because the pixels have alpha, but Windows still wants one:
    // 1 bit per pixel, with rows padded to 16 bits.
    let mask = vec![0u8; ((size + 15) / 16 * 2 * size) as usize];
    unsafe { CreateIcon(0, size, size, 1, 32, mask.as_ptr(), pixels.as_ptr()) }
}

/// BGRA pixels, smoothed by taking 4x4 samples per pixel.
fn render(icon: Icon, size: usize) -> Vec<u8> {
    const SAMPLES: usize = 4;
    let mut pixels = Vec::with_capacity(size * size * 4);
    let at = |pixel: usize, sample: usize| {
        (pixel as f32 + (sample as f32 + 0.5) / SAMPLES as f32) / size as f32
    };
    for py in 0..size {
        for px in 0..size {
            let (mut hits, mut sum) = (0u32, [0u32; 3]);
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    if let Some(bgr) = color_at(icon, at(px, sx), at(py, sy)) {
                        hits += 1;
                        for (total, channel) in sum.iter_mut().zip(bgr) {
                            *total += u32::from(channel);
                        }
                    }
                }
            }
            let average = |total: u32| total.checked_div(hits).unwrap_or(0) as u8;
            let alpha = (hits * 255 / (SAMPLES * SAMPLES) as u32) as u8;
            pixels.extend([average(sum[0]), average(sum[1]), average(sum[2]), alpha]);
        }
    }
    pixels
}

/// Color (blue, green, red) at a point in the unit square, or None where transparent.
fn color_at(icon: Icon, x: f32, y: f32) -> Option<[u8; 3]> {
    const BLUE: [u8; 3] = [0xFF, 0xA8, 0x6E];
    const AMBER: [u8; 3] = [0x2E, 0x9E, 0xF5];
    const RED: [u8; 3] = [0x3D, 0x4D, 0xFF];

    let circle = |cx: f32, cy: f32, r: f32| (x - cx).powi(2) + (y - cy).powi(2) <= r * r;
    let rounded = |l: f32, t: f32, r: f32, b: f32, radius: f32| {
        (l..=r).contains(&x)
            && (t..=b).contains(&y)
            && circle(x.clamp(l + radius, r - radius), y.clamp(t + radius, b - radius), radius)
    };
    let moon = || circle(0.47, 0.52, 0.43) && !circle(0.68, 0.36, 0.36);

    match icon {
        Icon::Moon => moon().then_some(BLUE),
        Icon::Cup => {
            let body = rounded(0.08, 0.36, 0.70, 0.92, 0.14);
            let handle = x > 0.64 && circle(0.72, 0.58, 0.22) && !circle(0.72, 0.58, 0.11);
            let steam = rounded(0.22, 0.06, 0.31, 0.27, 0.04)
                || rounded(0.47, 0.06, 0.56, 0.27, 0.04);
            (body || handle || steam).then_some(AMBER)
        }
        Icon::Warning => {
            if circle(0.74, 0.74, 0.24) {
                Some(RED)
            } else if circle(0.74, 0.74, 0.32) {
                None
            } else {
                moon().then_some(BLUE)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_render() {
        for icon in [Icon::Moon, Icon::Cup, Icon::Warning] {
            let pixels = render(icon, 16);
            assert_eq!(pixels.len(), 16 * 16 * 4);
            let solid = pixels.chunks(4).filter(|p| p[3] == 255).count();
            assert!(solid > 30 && solid < 200, "{solid} solid pixels");
        }
    }
}
