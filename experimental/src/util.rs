//! Strings, times and message boxes.

use crate::ffi::*;
use std::ptr::null;

/// FILETIME ticks (100 ns) per second.
pub const FT_SEC: u64 = 10_000_000;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Reads a UTF-16 buffer up to its first NUL.
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Milliseconds since boot, including time spent asleep.
pub fn ticks() -> u64 {
    unsafe { GetTickCount64() }
}

/// Current UTC time as a FILETIME value.
pub fn now_ft() -> u64 {
    let mut ft = 0;
    unsafe { GetSystemTimeAsFileTime(&mut ft) };
    ft
}

/// Parses event log times such as `2026-12-12T18:15:35.3567016Z`.
pub fn parse_iso(s: &str) -> Option<u64> {
    let num = |a: usize, b: usize| s.get(a..b)?.parse::<u16>().ok();
    let st = SYSTEMTIME {
        wYear: num(0, 4)?,
        wMonth: num(5, 7)?,
        wDayOfWeek: 0,
        wDay: num(8, 10)?,
        wHour: num(11, 13)?,
        wMinute: num(14, 16)?,
        wSecond: num(17, 19)?,
        wMilliseconds: 0,
    };
    let mut ft = 0;
    (unsafe { SystemTimeToFileTime(&st, &mut ft) } != 0).then_some(ft)
}

/// Local date and time in the user's own format.
pub fn fmt_time(ft: u64) -> String {
    let (mut utc, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    let (mut date, mut time) = ([0u16; 64], [0u16; 64]);
    let pattern = wide("ddd d MMM");
    const TIME_NOSECONDS: u32 = 2;
    unsafe {
        FileTimeToSystemTime(&ft, &mut utc);
        SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local);
        GetDateFormatEx(null(), 0, &local, pattern.as_ptr(), date.as_mut_ptr(), 64, null());
        GetTimeFormatEx(null(), TIME_NOSECONDS, &local, null(), time.as_mut_ptr(), 64);
    }
    format!("{}, {}", from_wide(&date), from_wide(&time))
}

pub fn fmt_dur(secs: u64) -> String {
    let (h, m) = (secs / 3600, secs % 3600 / 60);
    match (h, m) {
        (0, 0) => format!("{secs} sec"),
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// Like `fmt_dur` but rounds up to whole minutes, for countdowns.
pub fn fmt_left(ms: u64) -> String {
    fmt_dur(ms.div_ceil(60_000).max(1) * 60)
}

pub fn message(owner: HWND, text: &str, flags: u32) -> i32 {
    let (text, title) = (wide(text), wide("Rusty Caffeine"));
    unsafe { MessageBoxW(owner, text.as_ptr(), title.as_ptr(), flags) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_times() {
        let a = parse_iso("2026-12-12T18:14:24.0158031Z").unwrap();
        let b = parse_iso("2026-12-12T18:15:35.3567016Z").unwrap();
        assert_eq!((b - a) / FT_SEC, 71);
        assert_eq!(parse_iso("1601-01-01T00:00:01Z"), Some(FT_SEC));
        assert_eq!(parse_iso("nonsense"), None);
    }

    #[test]
    fn durations() {
        assert_eq!(fmt_dur(12), "12 sec");
        assert_eq!(fmt_dur(1800), "30 min");
        assert_eq!(fmt_dur(7200), "2 h");
        assert_eq!(fmt_dur(22_560), "6 h 16 min");
        assert_eq!(fmt_left(59_000), "1 min");
        assert_eq!(fmt_left(3_600_000), "1 h");
    }
}
