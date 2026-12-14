//! The app's own settings, in %LOCALAPPDATA%\RustyCaffeine\settings.json.
//!
//! These are kept apart from the PowerToys file, because PowerToys drops settings it doesn't
//! know. The active mode is never stored here: the app always starts in Off.

use crate::time::Clock;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

/// Range for the screen-off timeout, in seconds.
pub const SCREEN_OFF_RANGE: (u32, u32) = (10, 86_400);
/// Longest timer, in minutes (a year).
pub const MAX_MINUTES: u32 = 525_600;

/// What the screens do while the PC is kept awake.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    /// Turn off after a short time, set separately.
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Timer {
    None,
    Minutes(u32),
    Until(Clock),
}

/// A custom mode in the tray menu.
#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    pub screen: Screen,
    pub screen_off_secs: u32,
    pub timer: Timer,
}

/// "Awake until a set time".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Until {
    pub end: Clock,
    pub screen: Screen,
    /// Also turn on by itself every day at `start`.
    pub repeat: bool,
    pub start: Clock,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub screen_off_secs: u32,
    pub allow_display_off_while_locked: bool,
    pub until: Until,
    /// Minutes
    pub countdowns: Vec<u32>,
    pub presets: Vec<Preset>,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            screen_off_secs: 60,
            allow_display_off_while_locked: true,
            until: Until {
                end: Clock { hour: 19, minute: 0 },
                screen: Screen::Quick,
                repeat: false,
                start: Clock { hour: 9, minute: 0 },
            },
            countdowns: vec![30, 60, 120],
            presets: Vec::new(),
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
        folder()
            .and_then(|folder| fs::read_to_string(folder.join("settings.json")).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .map(|root: Value| Config::from_json(&root))
            .unwrap_or_default()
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
        let until = root.get("until").unwrap_or(&null);
        let flag = |value: Option<&Value>, default: bool| {
            value.and_then(Value::as_bool).unwrap_or(default)
        };
        let list = |key: &str| root.get(key).and_then(Value::as_array);
        Config {
            screen_off_secs: number(root.get("screenOffSeconds"), SCREEN_OFF_RANGE)
                .unwrap_or(default.screen_off_secs),
            allow_display_off_while_locked: flag(root.get("allowDisplayOffWhileLocked"), true),
            until: Until {
                end: clock(until.get("end")).unwrap_or(default.until.end),
                screen: Screen::from_json(until.get("screen")),
                repeat: flag(until.get("repeatDaily"), false),
                start: clock(until.get("start")).unwrap_or(default.until.start),
            },
            countdowns: match list("countdownMinutes") {
                Some(items) => {
                    items.iter().filter_map(|n| number(Some(n), (1, MAX_MINUTES))).collect()
                }
                None => default.countdowns,
            },
            presets: list("presets").into_iter().flatten().filter_map(Preset::from_json).collect(),
        }
    }

    fn to_json(&self) -> Value {
        let presets: Vec<Value> = self.presets.iter().map(Preset::to_json).collect();
        json!({
            "screenOffSeconds": self.screen_off_secs,
            "allowDisplayOffWhileLocked": self.allow_display_off_while_locked,
            "until": {
                "end": self.until.end.to_string(),
                "screen": self.until.screen.name(),
                "repeatDaily": self.until.repeat,
                "start": self.until.start.to_string(),
            },
            "countdownMinutes": self.countdowns,
            "presets": presets,
        })
    }
}

impl Preset {
    fn from_json(value: &Value) -> Option<Preset> {
        let name = value.get("name")?.as_str()?.trim();
        if name.is_empty() {
            return None;
        }
        let timer = if let Some(minutes) = number(value.get("minutes"), (1, MAX_MINUTES)) {
            Timer::Minutes(minutes)
        } else if let Some(end) = clock(value.get("until")) {
            Timer::Until(end)
        } else {
            Timer::None
        };
        Some(Preset {
            name: name.to_string(),
            screen: Screen::from_json(value.get("screen")),
            screen_off_secs: number(value.get("screenOffSeconds"), SCREEN_OFF_RANGE)
                .unwrap_or(60),
            timer,
        })
    }

    fn to_json(&self) -> Value {
        let mut value = json!({
            "name": self.name,
            "screen": self.screen.name(),
            "screenOffSeconds": self.screen_off_secs,
        });
        match self.timer {
            Timer::None => {}
            Timer::Minutes(minutes) => value["minutes"] = json!(minutes),
            Timer::Until(end) => value["until"] = json!(end.to_string()),
        }
        value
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let preset = |name: &str, screen, timer| Preset {
            name: name.to_string(),
            screen,
            screen_off_secs: 45,
            timer,
        };
        let mut config = Config::default();
        config.until.repeat = true;
        config.countdowns = vec![15];
        config.presets = vec![
            preset("Game install", Screen::Quick, Timer::None),
            preset("Movie", Screen::On, Timer::Minutes(150)),
            preset("Work", Screen::Normal, Timer::Until(Clock { hour: 17, minute: 30 })),
        ];
        assert_eq!(Config::from_json(&config.to_json()), config);
    }

    #[test]
    fn bad_values_get_defaults() {
        assert_eq!(Config::from_json(&json!({})), Config::default());
        let root = json!({
            "screenOffSeconds": 0,
            "until": { "end": "soon" },
            "presets": [{ "name": " " }, { "screen": "on" }, 5],
        });
        assert_eq!(Config::from_json(&root), Config::default());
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
    }
}
