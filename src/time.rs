//! Dates and times. Points in time are FILETIME values: 100 ns ticks in UTC.

use crate::ffi::*;
use crate::{from_wide, wide};
use std::ptr::null;

pub const FT_SEC: u64 = 10_000_000;
const FT_MIN: i64 = 60 * FT_SEC as i64;

/// Milliseconds since boot, including time spent asleep.
pub fn ticks() -> u64 {
    unsafe { GetTickCount64() }
}

pub fn now_ft() -> u64 {
    let mut ft = 0;
    unsafe { GetSystemTimeAsFileTime(&mut ft) };
    ft
}

fn to_ft(st: &SYSTEMTIME) -> Option<u64> {
    let mut ft = 0;
    let ok = unsafe { SystemTimeToFileTime(st, &mut ft) };
    (ok != 0).then_some(ft)
}

fn local_to_ft(local: &SYSTEMTIME) -> Option<u64> {
    let mut utc = SYSTEMTIME::default();
    if unsafe { TzSpecificLocalTimeToSystemTime(null(), local, &mut utc) } == 0 {
        return None;
    }
    to_ft(&utc)
}

fn to_local(ft: u64) -> SYSTEMTIME {
    let (mut utc, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        FileTimeToSystemTime(&ft, &mut utc);
        SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local);
    }
    local
}

/// A time of day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    pub hour: u16,
    pub minute: u16,
}

impl Clock {
    /// Parses "19:00", "7 PM" and whatever else Windows accepts as a time.
    pub fn parse(text: &str) -> Option<Clock> {
        // Some versions of Windows put a narrow no-break space before AM and PM.
        let st = windows_parse(text.trim().replace('\u{202F}', " ").as_str())?;
        // Anything with a date isn't just a time of day.
        ((st.wYear, st.wMonth, st.wDay) == DAY_ZERO)
            .then_some(Clock { hour: st.wHour, minute: st.wMinute })
    }

    /// This time on the day `days` after `now`'s local date.
    fn on_day(self, now: u64, days: i64) -> u64 {
        Day::of(now).plus(days).at(self).unwrap_or(now)
    }

    /// The first time after `now` that the clock shows this time.
    pub fn next(self, now: u64) -> u64 {
        (0..=2).map(|day| self.on_day(now, day)).find(|&ft| ft > now).unwrap_or(now)
    }

    /// The last time, up to and including `now`, that the clock showed this time.
    pub fn latest(self, now: u64) -> u64 {
        (-2..=0).rev().map(|day| self.on_day(now, day)).find(|&ft| ft <= now).unwrap_or(now)
    }

    /// In the user's own format, such as "19:00" or "7:00 PM".
    pub fn show(self) -> String {
        fmt_clock(&SYSTEMTIME {
            wYear: 2000,
            wMonth: 1,
            wDay: 1,
            wHour: self.hour,
            wMinute: self.minute,
            ..SYSTEMTIME::default()
        })
    }
}

impl std::fmt::Display for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// A local date.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    year: u16,
    month: u16,
    day: u16,
}

impl Day {
    pub fn of(ft: u64) -> Day {
        let st = to_local(ft);
        Day { year: st.wYear, month: st.wMonth, day: st.wDay }
    }

    /// Parses "2026-12-14".
    pub fn parse(text: &str) -> Option<Day> {
        if text.len() != 10 {
            return None;
        }
        parse_iso(&format!("{text}T12:00")).map(Day::of)
    }

    pub fn at(self, time: Clock) -> Option<u64> {
        local_to_ft(&SYSTEMTIME {
            wYear: self.year,
            wMonth: self.month,
            wDay: self.day,
            wHour: time.hour,
            wMinute: time.minute,
            ..SYSTEMTIME::default()
        })
    }

    pub fn plus(self, days: i64) -> Day {
        // Counting from noon keeps daylight saving changes from skipping a day.
        self.at(Clock { hour: 12, minute: 0 })
            .and_then(|noon| noon.checked_add_signed(days * 86_400 * FT_SEC as i64))
            .map_or(self, Day::of)
    }
}

impl std::fmt::Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// The run of a daily schedule that contains `now`, as start and end. A schedule whose end
/// isn't after its start runs past midnight.
pub fn daily_window(now: u64, start: Clock, end: Clock) -> Option<(u64, u64)> {
    let overnight = (end.hour, end.minute) <= (start.hour, start.minute);
    [0, -1]
        .into_iter()
        .map(|day| (start.on_day(now, day), end.on_day(now, day + i64::from(overnight))))
        .find(|&(from, to)| from <= now && now < to)
}

/// Parses ISO 8601, or anything Windows understands in the user's own date format.
/// A time without a date means today.
pub fn parse(text: &str) -> Option<u64> {
    let text = text.trim();
    parse_iso(text).or_else(|| parse_local(text))
}

/// `2026-10-18T18:15:14.2684905+05:30`. The time, seconds, fraction and offset are optional;
/// without an offset it's local time.
pub fn parse_iso(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    if !s.is_ascii() || b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let num = |from: usize, to: usize| -> Option<u16> {
        let digits = s.get(from..to)?;
        if digits.bytes().all(|c| c.is_ascii_digit()) {
            digits.parse().ok()
        } else {
            None
        }
    };
    let mut st = SYSTEMTIME {
        wYear: num(0, 4)?,
        wMonth: num(5, 7)?,
        wDay: num(8, 10)?,
        ..SYSTEMTIME::default()
    };
    let mut fraction = 0;
    let mut end = 10;
    if b.len() > 10 {
        if !matches!(b[10], b'T' | b't' | b' ') || b.get(13) != Some(&b':') {
            return None;
        }
        st.wHour = num(11, 13)?;
        st.wMinute = num(14, 16)?;
        end = 16;
        if b.get(16) == Some(&b':') {
            st.wSecond = num(17, 19)?;
            end = 19;
            if b.get(19) == Some(&b'.') {
                let mut unit = FT_SEC / 10;
                end = 20;
                while let Some(&digit) = b.get(end).filter(|c| c.is_ascii_digit()) {
                    fraction += u64::from(digit - b'0') * unit;
                    unit /= 10;
                    end += 1;
                }
            }
        }
    }
    let offset_minutes = match s[end..].trim() {
        "" => return Some(local_to_ft(&st)? + fraction),
        "Z" | "z" => 0,
        offset => {
            let sign = match offset.as_bytes()[0] {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let (hours, minutes) = offset[1..].split_once(':')?;
            let (hours, minutes): (u8, u8) = (hours.parse().ok()?, minutes.parse().ok()?);
            sign * (i64::from(hours) * 60 + i64::from(minutes))
        }
    };
    (to_ft(&st)? + fraction).checked_add_signed(-offset_minutes * FT_MIN)
}

fn parse_local(text: &str) -> Option<u64> {
    let mut st = windows_parse(text)?;
    if (st.wYear, st.wMonth, st.wDay) == DAY_ZERO {
        let today = to_local(now_ft());
        (st.wYear, st.wMonth, st.wDay) = (today.wYear, today.wMonth, today.wDay);
    }
    local_to_ft(&st)
}

/// How Windows reports a time without a date.
const DAY_ZERO: (u16, u16, u16) = (1899, 12, 30);

fn windows_parse(text: &str) -> Option<SYSTEMTIME> {
    const LOCALE_USER_DEFAULT: u32 = 0x400;
    let text = wide(text);
    let mut date = 0.0;
    let mut st = SYSTEMTIME::default();
    let ok = unsafe {
        VarDateFromStr(text.as_ptr(), LOCALE_USER_DEFAULT, 0, &mut date) >= 0
            && VariantTimeToSystemTime(date, &mut st) != 0
    };
    ok.then_some(st)
}

/// Local time with its UTC offset, as PowerToys writes it.
pub fn to_iso(ft: u64) -> String {
    let st = to_local(ft);
    let whole = ft - ft % FT_SEC;
    let local = SYSTEMTIME { wMilliseconds: 0, ..st };
    let offset = (to_ft(&local).unwrap_or(whole) as i64 - whole as i64) / FT_MIN;
    let sign = if offset < 0 { '-' } else { '+' };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        st.wYear,
        st.wMonth,
        st.wDay,
        st.wHour,
        st.wMinute,
        st.wSecond,
        offset.abs() / 60,
        offset.abs() % 60
    )
}

/// "today", "tomorrow" or "Thursday, December 17", with the date in the user's own format.
/// `full` adds the date to the first two, like "today (Tuesday, December 15)".
pub fn fmt_day(ft: u64, now: u64, full: bool) -> String {
    const LOCALE_SMONTHDAY: u32 = 0x78;
    let (day, today) = (Day::of(ft), Day::of(now));
    let near = match day {
        _ if day == today => "today",
        _ if day == today.plus(1) => "tomorrow",
        _ => "",
    };
    if !near.is_empty() && !full {
        return near.to_string();
    }
    // The user's own order of day and month, such as "MMMM d".
    let mut order = [0u16; 80];
    unsafe { GetLocaleInfoEx(null(), LOCALE_SMONTHDAY, order.as_mut_ptr(), 80) };
    let pattern = wide(&format!("dddd, {}", from_wide(&order)));
    let mut date = [0u16; 80];
    let st = to_local(ft);
    unsafe {
        GetDateFormatEx(null(), 0, &st, pattern.as_ptr(), date.as_mut_ptr(), 80, null());
    }
    let date = from_wide(&date);
    if near.is_empty() {
        date
    } else {
        format!("{near} ({date})")
    }
}

/// Only the time of day, in the user's own format.
pub fn fmt_at(ft: u64) -> String {
    fmt_clock(&to_local(ft))
}

fn fmt_clock(st: &SYSTEMTIME) -> String {
    const TIME_NOSECONDS: u32 = 2;
    fmt_time(st, TIME_NOSECONDS)
}

/// Only the hour, in the user's own format, such as "19" or "7 PM".
pub fn show_hour(hour: u16) -> String {
    const TIME_NOMINUTESORSECONDS: u32 = 1;
    let st = SYSTEMTIME { wYear: 2000, wMonth: 1, wDay: 1, wHour: hour, ..SYSTEMTIME::default() };
    fmt_time(&st, TIME_NOMINUTESORSECONDS)
}

fn fmt_time(st: &SYSTEMTIME, flags: u32) -> String {
    let mut time = [0u16; 64];
    unsafe { GetTimeFormatEx(null(), flags, st, null(), time.as_mut_ptr(), 64) };
    from_wide(&time)
}

/// "2 days 1:02:05", "1:02:05", or "10:00" when under an hour.
pub fn fmt_remaining(ms: u64) -> String {
    let secs = ms / 1000;
    let (h, m, s) = (secs / 3600, secs % 3600 / 60, secs % 60);
    if h >= 24 {
        let days = h / 24;
        format!("{days} day{} {}:{m:02}:{s:02}", if days == 1 { "" } else { "s" }, h % 24)
    } else if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hours_are_distinct() {
        let mut hours: Vec<String> = (0..24).map(show_hour).collect();
        hours.dedup();
        assert_eq!(hours.len(), 24);
        assert!(hours.iter().all(|hour| !hour.is_empty()), "{hours:?}");
    }

    #[test]
    fn iso_with_offset() {
        let utc = parse_iso("2026-10-18T12:45:14Z").unwrap();
        assert_eq!(parse_iso("2026-10-18T18:15:14+05:30"), Some(utc));
        assert_eq!(parse_iso("2026-10-18T05:45:14-07:00"), Some(utc));
        // Exactly what PowerToys writes.
        assert_eq!(parse_iso("2026-10-18T18:15:14.2684905+05:30"), Some(utc + 2_684_905));
    }

    #[test]
    fn iso_rejects_junk() {
        for text in ["", "17:00:00", "2026-13-01", "2026-10-18Tnoon", "2026-10-18T18:15?"] {
            assert_eq!(parse_iso(text), None, "{text}");
        }
        // PowerToys' old "not set" value, too early for a FILETIME.
        assert_eq!(parse_iso("0001-01-01T00:00:00+00:00"), None);
    }

    #[test]
    fn iso_round_trip() {
        let ft = now_ft() / FT_SEC * FT_SEC;
        assert_eq!(parse_iso(&to_iso(ft)), Some(ft));
    }

    #[test]
    fn local_formats() {
        let today = parse("17:00:00").unwrap();
        let iso = to_iso(today);
        assert!(iso.contains("T17:00:00"), "{iso}");
        assert_eq!(iso[..10], to_iso(now_ft())[..10]);
        assert_eq!(parse("5 PM"), Some(today));
        assert_eq!(parse("2026-12-14 17:00"), parse("2026-12-14T17:00:00"));
        assert_eq!(parse("nonsense"), None);
    }

    #[test]
    fn clock_times() {
        let seven = Clock { hour: 19, minute: 0 };
        assert_eq!(Clock::parse("19:00"), Some(seven));
        assert_eq!(Clock::parse(" 7 PM "), Some(seven));
        assert_eq!(Clock::parse("2026-12-14 19:00"), None);
        assert_eq!(Clock::parse("25:00"), None);
        assert_eq!(Clock::parse(&seven.show()), Some(seven));
        assert_eq!(seven.to_string(), "19:00");

        let now = now_ft();
        let next = seven.next(now);
        assert!(next > now && next - now <= 25 * 3600 * FT_SEC);
        assert!(to_iso(next).contains("T19:00:00"));
        // Exactly at that time, the next one is tomorrow.
        assert!(seven.next(next) > next);
        assert_eq!(seven.latest(next), next);
        assert!(seven.latest(next - 1) < next - 1);
        assert!(seven.latest(now) <= now);
    }

    #[test]
    fn days() {
        let day = Day::parse("2026-12-31").unwrap();
        assert_eq!(day.to_string(), "2026-12-31");
        assert_eq!(day.plus(1).to_string(), "2027-01-01");
        assert_eq!(day.plus(-31).to_string(), "2026-11-30");
        assert_eq!(day.at(Clock { hour: 9, minute: 5 }), parse_iso("2026-12-31T09:05"));
        for text in ["", "2026-13-01", "2026-12-31T09:05", "19:00"] {
            assert_eq!(Day::parse(text), None, "{text}");
        }

        let now = parse_iso("2026-12-15T23:00").unwrap();
        let name = |text, full| fmt_day(parse_iso(text).unwrap(), now, full);
        assert_eq!(name("2026-12-15T23:30", false), "today");
        assert_eq!(name("2026-12-16T00:10", false), "tomorrow");
        assert!(name("2026-12-16T00:10", true).starts_with("tomorrow ("));
        assert!(name("2026-12-16T00:10", true).contains("16"));
        assert!(name("2026-12-17T09:00", false).contains("17"));
        assert_eq!(name("2026-12-17T09:00", false), name("2026-12-17T09:00", true));
    }

    #[test]
    fn daily_windows() {
        let clock = |text| Clock::parse(text).unwrap();
        let at = |text| parse_iso(text).unwrap();
        let day = |now| daily_window(at(now), clock("09:00"), clock("19:00"));
        let hours = Some((at("2026-12-14T09:00"), at("2026-12-14T19:00")));
        assert_eq!(day("2026-12-14T08:59"), None);
        assert_eq!(day("2026-12-14T09:00"), hours);
        assert_eq!(day("2026-12-14T18:59"), hours);
        assert_eq!(day("2026-12-14T19:00"), None);

        let night = |now| daily_window(at(now), clock("22:00"), clock("06:00"));
        let hours = Some((at("2026-12-14T22:00"), at("2026-12-15T06:00")));
        assert_eq!(night("2026-12-14T23:00"), hours);
        assert_eq!(night("2026-12-15T05:00"), hours);
        assert_eq!(night("2026-12-15T06:00"), None);
    }

    #[test]
    fn remaining() {
        assert_eq!(fmt_remaining(3_725_000), "1:02:05");
        assert_eq!(fmt_remaining(600_000), "10:00");
        assert_eq!(fmt_remaining(59_999), "0:59");
        assert_eq!(fmt_remaining(86_400_000), "1 day 0:00:00");
        assert_eq!(fmt_remaining(176_523_000), "2 days 1:02:03");
    }
}
