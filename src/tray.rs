//! The tray icon. Its images are drawn in code, so they're sharp at any display scale.

use crate::ffi::*;
use crate::WM_TRAY;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};

const ICON_ID: u32 = 1;

struct Shown {
    awake: bool,
    tip: String,
    handle: HANDLE,
}

thread_local! {
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
}

/// Adds or updates the icon. Does nothing if it already looks like this.
pub fn show(hwnd: HWND, awake: bool, tip: &str) {
    let same = SHOWN.with(|s| {
        s.borrow().as_ref().is_some_and(|shown| shown.awake == awake && shown.tip == tip)
    });
    if same {
        return;
    }
    // Don't hold the borrow during shell calls: they can dispatch messages to us.
    let old = SHOWN.take();
    let handle = draw(awake);
    let mut data = data(hwnd);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = WM_TRAY;
    data.hIcon = handle;
    // Leave room for the final NUL.
    for (dst, src) in data.szTip[..127].iter_mut().zip(tip.encode_utf16()) {
        *dst = src;
    }
    let action = if old.is_some() { NIM_MODIFY } else { NIM_ADD };
    let ok = unsafe { Shell_NotifyIconW(action, &data) } != 0;
    if let Some(old) = old {
        unsafe { DestroyIcon(old.handle) };
    }
    if ok {
        SHOWN.set(Some(Shown { awake, tip: tip.to_string(), handle }));
        return;
    }
    // Explorer isn't ready or lost the icon. Start clean and try again shortly.
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &data);
        DestroyIcon(handle);
        forget();
        SetTimer(hwnd, crate::TIMER_TRAY_RETRY, 2000, std::ptr::null());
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

fn draw(awake: bool) -> HANDLE {
    let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()) }.clamp(16, 256);
    let pixels = render(awake, size as usize);
    // Unused because the pixels have alpha, but Windows still wants one:
    // 1 bit per pixel, with rows padded to 16 bits.
    let mask = vec![0u8; ((size + 15) / 16 * 2 * size) as usize];
    unsafe { CreateIcon(0, size, size, 1, 32, mask.as_ptr(), pixels.as_ptr()) }
}

/// BGRA pixels, smoothed by taking 4x4 samples per pixel.
fn render(awake: bool, size: usize) -> Vec<u8> {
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
                    if let Some(bgr) = color_at(awake, at(px, sx), at(py, sy)) {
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
///
/// A moon when off, a steaming coffee cup when awake.
fn color_at(awake: bool, x: f32, y: f32) -> Option<[u8; 3]> {
    const BLUE: [u8; 3] = [0xFF, 0xA8, 0x6E];
    const AMBER: [u8; 3] = [0x2E, 0x9E, 0xF5];

    let circle = |cx: f32, cy: f32, r: f32| (x - cx).powi(2) + (y - cy).powi(2) <= r * r;
    let rounded = |l: f32, t: f32, r: f32, b: f32, radius: f32| {
        (l..=r).contains(&x)
            && (t..=b).contains(&y)
            && circle(x.clamp(l + radius, r - radius), y.clamp(t + radius, b - radius), radius)
    };

    if !awake {
        let moon = circle(0.47, 0.52, 0.43) && !circle(0.68, 0.36, 0.36);
        return moon.then_some(BLUE);
    }
    let body = rounded(0.08, 0.36, 0.70, 0.92, 0.14);
    let handle = x > 0.64 && circle(0.72, 0.58, 0.22) && !circle(0.72, 0.58, 0.11);
    let steam = rounded(0.22, 0.06, 0.31, 0.27, 0.04) || rounded(0.47, 0.06, 0.56, 0.27, 0.04);
    (body || handle || steam).then_some(AMBER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_render() {
        for awake in [false, true] {
            let icon = render(awake, 16);
            assert_eq!(icon.len(), 16 * 16 * 4);
            let solid = icon.chunks(4).filter(|p| p[3] == 255).count();
            assert!(solid > 20 && solid < 200, "{solid} solid pixels");
        }
    }
}
