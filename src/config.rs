//! The app's own settings, in %LOCALAPPDATA%\RustyCaffeine\settings.json.
//!
//! These are kept apart from the PowerToys file, because PowerToys drops settings it doesn't
//! know. The active mode is never stored here: the app always starts in Off.

use crate::time::{Clock, Day, FT_SEC};
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

/// Range for the screen-off timeout, in seconds.
pub const SCREEN_OFF_RANGE: (u32, u32) = (10, 86_400);
/// Longest custom timer, in minutes. The settings window goes up to 24 hours and 59 minutes.
const MAX_MINUTES: u32 = 24 * 60 + 59;

/// What the screens do while the PC is kept awake.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    /// Turn off after a set time.
    Quick,
    /// Stay on.
    On,
    /// Follow the Windows power plan.
    Normal,
}

impl Screen {
    pub const ALL: [Screen; 3] = [Screen::Quick, Screen::On, Screen::Normal];

    fn name(self) -> &'static str {
        match self {
            Screen::Quick => "offQuickly",
            Screen::On => "on",
            Screen::Normal => "normal",
        }
    }

    fn from_json(value: Option<&Value>) -> Screen {
        let name = value.and_then(Value::as_str).unwrap_or_default();
        Screen::ALL.into_iter().find(|s| s.name() == name).unwrap_or(Screen::Quick)
    }
}

/// Turns keep awake on and off every day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Schedule {
    pub repeat: bool,
    pub start: Clock,
    pub end: Clock,
}

/// Choices for waking the PC every few hours. A day is a multiple of each of them, so the
/// times are the same every day.
pub const WAKE_HOURS: [u16; 7] = [1, 2, 3, 4, 6, 8, 12];
/// Choices for how long the PC stays awake after that, in minutes.
pub const STAY_MINUTES: [u32; 8] = [5, 10, 15, 30, 60, 120, 240, 480];

/// When to wake the PC from sleep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Never,
    /// At `Wake::at`.
    Daily,
    /// Every few hours, counted from midnight.
    Hours(u16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wake {
    pub when: When,
    pub at: Clock,
    pub stay_minutes: u32,
}

impl Wake {
    /// The times of day to wake the PC.
    fn times(&self) -> Vec<Clock> {
        match self.when {
            When::Never => Vec::new(),
            When::Daily => vec![self.at],
            When::Hours(step) => {
                (0..24).step_by(step.into()).map(|hour| Clock { hour, minute: 0 }).collect()
            }
        }
    }

    /// The next time to wake the PC after `now`.
    pub fn next(&self, now: u64) -> Option<u64> {
        self.times().into_iter().map(|time| time.next(now)).min()
    }

    /// If the PC should be awake at `now`, since when and until when.
    pub fn window(&self, now: u64) -> Option<(u64, u64)> {
        let start = self.times().into_iter().map(|time| time.latest(now)).max()?;
        let end = start + u64::from(self.stay_minutes) * 60 * FT_SEC;
        (now < end).then_some((start, end))
    }

    fn from_json(value: &Value, default: Wake) -> Wake {
        let hours = number(value.get("everyHours"), (1, 24)).unwrap_or(0) as u16;
        let when = match value.get("when").and_then(Value::as_str) {
            Some("daily") => When::Daily,
            Some("hours") if WAKE_HOURS.contains(&hours) => When::Hours(hours),
            _ => When::Never,
        };
        let stay = number(value.get("stayAwakeMinutes"), (1, MAX_MINUTES));
        Wake {
            when,
            at: clock(value.get("at")).unwrap_or(default.at),
            stay_minutes: stay
                .filter(|stay| STAY_MINUTES.contains(stay))
                .unwrap_or(default.stay_minutes),
        }
    }

    fn to_json(self) -> Value {
        let mut value = json!({
            "when": "never",
            "at": self.at.to_string(),
            "stayAwakeMinutes": self.stay_minutes,
        });
        match self.when {
            When::Never => {}
            When::Daily => value["when"] = json!("daily"),
            When::Hours(hours) => {
                value["when"] = json!("hours");
                value["everyHours"] = json!(hours);
            }
        }
        value
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub screen: Screen,
    /// For `Screen::Quick`.
    pub screen_off_secs: u32,
    pub allow_display_off_while_locked: bool,
    /// Length of the first choice in the "Keep awake for" menu.
    pub custom_minutes: u32,
    /// End of "Keep awake until". See `until_end`.
    pub until: Clock,
    pub until_day: Option<Day>,
    pub schedule: Schedule,
    pub wake: Wake,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            screen: Screen::Quick,
            screen_off_secs: 60,
            allow_display_off_while_locked: true,
            custom_minutes: 180,
            until: Clock { hour: 19, minute: 0 },
            until_day: None,
            schedule: Schedule {
                repeat: false,
                start: Clock { hour: 9, minute: 0 },
                end: Clock { hour: 19, minute: 0 },
            },
            wake: Wake {
                when: When::Never,
                at: Clock { hour: 9, minute: 0 },
                stay_minutes: 30,
            },
        }
    }
}

/// The app's own folder, created if needed.
pub fn folder() -> Option<PathBuf> {
    let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("RustyCaffeine");
    fs::create_dir_all(&folder).ok()?;
    Some(folder)
}

fn number(value: Option<&Value>, range: (u32, u32)) -> Option<u32> {
    let n = u32::try_from(value?.as_u64()?).ok()?;
    (range.0..=range.1).contains(&n).then_some(n)
}

fn clock(value: Option<&Value>) -> Option<Clock> {
    Clock::parse(value?.as_str()?)
}

impl Config {
    /// Missing or invalid settings get their defaults.
    pub fn load() -> Config {
        Config::read().unwrap_or_default()
    }

    /// Returns None if there's no file, or it can't be read or understood.
    pub fn read() -> Option<Config> {
        let text = fs::read_to_string(folder()?.join("settings.json")).ok()?;
        let root: Value = serde_json::from_str(&text).ok()?;
        Some(Config::from_json(&root))
    }

    pub fn save(&self) -> io::Result<()> {
        let folder = folder().ok_or(io::ErrorKind::NotFound)?;
        // Written to a second file first, so a power cut can't leave half a settings file.
        let new = folder.join("settings.new.json");
        let mut file = File::create(&new)?;
        file.write_all(format!("{:#}", self.to_json()).as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(new, folder.join("settings.json"))
    }

    fn from_json(root: &Value) -> Config {
        let default = Config::default();
        let null = Value::Null;
        let schedule = root.get("schedule").unwrap_or(&null);
        let flag = |value: Option<&Value>, default: bool| {
            value.and_then(Value::as_bool).unwrap_or(default)
        };
        Config {
            screen: Screen::from_json(root.get("screen")),
            screen_off_secs: number(root.get("screenOffSeconds"), SCREEN_OFF_RANGE)
                .unwrap_or(default.screen_off_secs),
            allow_display_off_while_locked: flag(root.get("allowDisplayOffWhileLocked"), true),
            custom_minutes: number(root.get("customMinutes"), (1, MAX_MINUTES))
                .unwrap_or(default.custom_minutes),
            until: clock(root.get("until")).unwrap_or(default.until),
            until_day: root.get("untilDate").and_then(Value::as_str).and_then(Day::parse),
            schedule: Schedule {
                repeat: flag(schedule.get("repeatDaily"), false),
                start: clock(schedule.get("start")).unwrap_or(default.schedule.start),
                end: clock(schedule.get("end")).unwrap_or(default.schedule.end),
            },
            wake: Wake::from_json(root.get("wake").unwrap_or(&null), default.wake),
        }
    }

    fn to_json(&self) -> Value {
        json!({
            "screen": self.screen.name(),
            "screenOffSeconds": self.screen_off_secs,
            "allowDisplayOffWhileLocked": self.allow_display_off_while_locked,
            "customMinutes": self.custom_minutes,
            "until": self.until.to_string(),
            "untilDate": self.until_day.map(|day| day.to_string()),
            "schedule": {
                "repeatDaily": self.schedule.repeat,
                "start": self.schedule.start.to_string(),
                "end": self.schedule.end.to_string(),
            },
            "wake": self.wake.to_json(),
        })
    }

    /// When "Keep awake until" ends if it's started at `now`. Once the chosen date has passed,
    /// it's the next time the clock shows the chosen time.
    pub fn until_end(&self, now: u64) -> u64 {
        self.until_day
            .and_then(|day| day.at(self.until))
            .filter(|&end| end > now)
            .unwrap_or_else(|| self.until.next(now))
    }

    /// Whether to keep the screens on, and the temporary screen timeout in seconds.
    pub fn screens(&self) -> (bool, Option<u32>) {
        match self.screen {
            Screen::Quick => (false, Some(self.screen_off_secs)),
            Screen::On => (true, None),
            Screen::Normal => (false, None),
        }
    }
}

/// "45 seconds", "30 minutes", "2 hours" or "1 h 30 min".
pub fn fmt_secs(secs: u32) -> String {
    let unit = |n: u32, name: &str| format!("{n} {name}{}", if n == 1 { "" } else { "s" });
    match (secs / 3600, secs % 3600 / 60, secs % 60) {
        (0, 0, s) => unit(s, "second"),
        (0, m, 0) => unit(m, "minute"),
        (h, 0, _) => unit(h, "hour"),
        (0, m, s) => format!("{m} min {s} s"),
        (h, m, _) => format!("{h} h {m} min"),
    }
}

/// Like `fmt_secs`, but for longer times: "2 days 3 h".
pub fn fmt_minutes(minutes: u64) -> String {
    let (days, hours) = (minutes / 1440, minutes % 1440 / 60);
    let name = if days == 1 { "day" } else { "days" };
    match (days, hours) {
        (0, _) => fmt_secs(minutes as u32 * 60),
        (_, 0) => format!("{days} {name}"),
        _ => format!("{days} {name} {hours} h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::parse_iso;

    #[test]
    fn round_trip() {
        for screen in Screen::ALL {
            let config = Config {
                screen,
                screen_off_secs: 45,
                allow_display_off_while_locked: false,
                custom_minutes: 150,
                until: Clock { hour: 17, minute: 30 },
                until_day: Day::parse("2026-12-16"),
                schedule: Schedule {
                    repeat: true,
                    start: Clock { hour: 22, minute: 5 },
                    end: Clock { hour: 0, minute: 0 },
                },
                ..Config::default()
            };
            assert_eq!(Config::from_json(&config.to_json()), config);
        }
        for when in [When::Never, When::Daily, When::Hours(3)] {
            let wake = Wake { when, at: Clock { hour: 6, minute: 45 }, stay_minutes: 120 };
            let config = Config { wake, ..Config::default() };
            assert_eq!(Config::from_json(&config.to_json()), config);
        }
    }

    #[test]
    fn until_a_date() {
        let at = |text| parse_iso(text).unwrap();
        let until = Clock { hour: 19, minute: 0 };
        let none = Config { until, ..Config::default() };
        assert_eq!(none.until_end(at("2026-12-14T08:00")), at("2026-12-14T19:00"));
        assert_eq!(none.until_end(at("2026-12-14T19:00")), at("2026-12-15T19:00"));
        let set = Config { until_day: Day::parse("2026-12-18"), ..none };
        assert_eq!(set.until_end(at("2026-12-14T20:00")), at("2026-12-18T19:00"));
        // The date has passed.
        assert_eq!(set.until_end(at("2026-12-18T19:00")), at("2026-12-19T19:00"));
        assert_eq!(set.until_end(at("2026-12-25T08:00")), at("2026-12-25T19:00"));
    }

    #[test]
    fn wake_times() {
        let at = |text| parse_iso(text).unwrap();
        let wake = |when| Wake { when, at: Clock { hour: 9, minute: 30 }, stay_minutes: 30 };

        let never = wake(When::Never);
        assert_eq!(never.next(at("2026-12-14T08:00")), None);
        assert_eq!(never.window(at("2026-12-14T08:00")), None);

        let daily = wake(When::Daily);
        let run = Some((at("2026-12-14T09:30"), at("2026-12-14T10:00")));
        assert_eq!(daily.next(at("2026-12-14T08:00")), Some(at("2026-12-14T09:30")));
        assert_eq!(daily.next(at("2026-12-14T09:30")), Some(at("2026-12-15T09:30")));
        assert_eq!(daily.window(at("2026-12-14T09:29")), None);
        assert_eq!(daily.window(at("2026-12-14T09:30")), run);
        assert_eq!(daily.window(at("2026-12-14T09:59")), run);
        assert_eq!(daily.window(at("2026-12-14T10:00")), None);

        let hours = wake(When::Hours(3));
        assert_eq!(hours.next(at("2026-12-14T07:10")), Some(at("2026-12-14T09:00")));
        assert_eq!(hours.next(at("2026-12-14T22:00")), Some(at("2026-12-15T00:00")));
        assert_eq!(hours.window(at("2026-12-14T07:10")), None);
        let run = Some((at("2026-12-14T21:00"), at("2026-12-14T21:30")));
        assert_eq!(hours.window(at("2026-12-14T21:10")), run);

        // Past midnight, and only the latest of two runs that overlap.
        let long = Wake { stay_minutes: 240, ..wake(When::Hours(3)) };
        let run = Some((at("2026-12-15T00:00"), at("2026-12-15T04:00")));
        assert_eq!(long.window(at("2026-12-15T00:05")), run);
        let late = Wake { at: Clock { hour: 23, minute: 50 }, ..wake(When::Daily) };
        let run = Some((at("2026-12-14T23:50"), at("2026-12-15T00:20")));
        assert_eq!(late.window(at("2026-12-15T00:05")), run);
    }

    #[test]
    fn wake_hours_fit_in_a_day() {
        assert!(WAKE_HOURS.iter().all(|&hours| 24 % hours == 0));
        assert!(STAY_MINUTES.contains(&Config::default().wake.stay_minutes));
    }

    #[test]
    fn bad_values_get_defaults() {
        assert_eq!(Config::from_json(&json!({})), Config::default());
        let root = json!({
            "screen": "?",
            "screenOffSeconds": 0,
            "customMinutes": 100_000,
            "until": { "end": "19:00" },
            "untilDate": "tomorrow",
            "schedule": { "start": "soon" },
            "wake": { "when": "hours", "everyHours": 5, "at": 9, "stayAwakeMinutes": 7 },
        });
        assert_eq!(Config::from_json(&root), Config::default());
    }

    #[test]
    fn screen_settings() {
        let with = |screen| Config { screen, ..Config::default() }.screens();
        assert_eq!(with(Screen::Quick), (false, Some(60)));
        assert_eq!(with(Screen::On), (true, None));
        assert_eq!(with(Screen::Normal), (false, None));
    }

    #[test]
    fn readable_durations() {
        for (secs, text) in [
            (45, "45 seconds"),
            (60, "1 minute"),
            (90, "1 min 30 s"),
            (1800, "30 minutes"),
            (7200, "2 hours"),
            (3630, "1 hour"),
            (5400, "1 h 30 min"),
        ] {
            assert_eq!(fmt_secs(secs), text);
        }
        for (minutes, text) in [
            (5, "5 minutes"),
            (90, "1 h 30 min"),
            (1440, "1 day"),
            (2 * 1440 + 185, "2 days 3 h"),
        ] {
            assert_eq!(fmt_minutes(minutes), text);
        }
    }
}
