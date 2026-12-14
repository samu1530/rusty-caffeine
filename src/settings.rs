//! The settings file shared with PowerToys:
//! %LOCALAPPDATA%\Microsoft\PowerToys\Awake\settings.json

use crate::time;
use serde_json::{json, Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Passive = 0,
    Indefinite = 1,
    Timed = 2,
    Expirable = 3,
}

/// The part of the file Awake uses.
#[derive(Clone, Debug, PartialEq)]
pub struct Values {
    pub mode: Mode,
    pub keep_display_on: bool,
    pub allow_display_off_while_locked: bool,
    pub hours: u32,
    pub minutes: u32,
    /// FILETIME
    pub expires: Option<u64>,
    /// Menu label and seconds, in file order. Empty means the defaults.
    pub tray_times: Vec<(String, u32)>,
}

impl Default for Values {
    fn default() -> Values {
        Values {
            mode: Mode::Passive,
            keep_display_on: false,
            allow_display_off_while_locked: true,
            hours: 0,
            minutes: 1,
            expires: None,
            tray_times: Vec::new(),
        }
    }
}

impl Values {
    pub fn interval_secs(&self) -> u64 {
        u64::from(self.hours) * 3600 + u64::from(self.minutes) * 60
    }

    /// The file only holds hours and minutes, so this rounds up to whole minutes.
    pub fn set_interval_secs(&mut self, secs: u32) {
        let minutes = secs.div_ceil(60);
        (self.hours, self.minutes) = (minutes / 60, minutes % 60);
    }

    fn from_json(root: &Value) -> Option<Values> {
        let props = root.get("properties")?.as_object()?;
        let default = Values::default();
        let flag = |key: &str, default: bool| {
            props.get(key).and_then(Value::as_bool).unwrap_or(default)
        };
        let number = |key: &str, default: u32| {
            props
                .get(key)
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(default)
        };
        let mode = match number("mode", 0) {
            0 => Mode::Passive,
            1 => Mode::Indefinite,
            2 => Mode::Timed,
            3 => Mode::Expirable,
            _ => return None,
        };
        let tray_times = props
            .get("customTrayTimes")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(label, secs)| {
                Some((label.clone(), u32::try_from(secs.as_u64()?).ok()?))
            })
            .collect();
        Some(Values {
            mode,
            keep_display_on: flag("keepDisplayOn", default.keep_display_on),
            allow_display_off_while_locked: flag("allowDisplayOffWhileLocked", true),
            hours: number("intervalHours", default.hours),
            minutes: number("intervalMinutes", default.minutes),
            expires: props
                .get("expirationDateTime")
                .and_then(Value::as_str)
                .and_then(time::parse_iso),
            tray_times,
        })
    }
}

/// The settings file, including everything in it that Awake doesn't use.
pub struct Settings {
    path: PathBuf,
    root: Value,
}

impl Settings {
    pub fn folder() -> Option<PathBuf> {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        Some(local.join(r"Microsoft\PowerToys\Awake"))
    }

    /// Reads the file, or starts from the defaults if it doesn't exist. Returns None if it
    /// can't be read or understood, for example while PowerToys is still writing it.
    pub fn load(folder: &Path) -> Option<(Settings, Values)> {
        let path = folder.join("settings.json");
        let root: Value = match fs::read_to_string(&path) {
            Ok(text) => {
                serde_json::from_str(text.trim_start_matches('\u{feff}').trim_end_matches('\0'))
                    .ok()?
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                json!({ "properties": {}, "name": "Awake", "version": "1.0" })
            }
            Err(_) => return None,
        };
        let values = Values::from_json(&root)?;
        Some((Settings { path, root }, values))
    }

    /// Writes changed values back and leaves the rest of the file as it was.
    pub fn save(&mut self, values: &Values) -> io::Result<()> {
        self.update(values);
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        // Not written via a temporary file: PowerToys doesn't notice renames.
        fs::write(&self.path, self.root.to_string())
    }

    fn update(&mut self, values: &Values) {
        let old = Values::from_json(&self.root).unwrap_or_default();
        let Some(props) = self.root.get_mut("properties").and_then(Value::as_object_mut) else {
            return;
        };
        props.insert("keepDisplayOn".into(), json!(values.keep_display_on));
        props.insert("mode".into(), json!(values.mode as u32));
        props.insert("intervalHours".into(), json!(values.hours));
        props.insert("intervalMinutes".into(), json!(values.minutes));
        // Older PowerToys versions don't have this setting, so only add it if it was changed.
        let allow = "allowDisplayOffWhileLocked";
        if props.contains_key(allow) || !values.allow_display_off_while_locked {
            props.insert(allow.into(), json!(values.allow_display_off_while_locked));
        }
        if let Some(expires) = values.expires.filter(|_| values.expires != old.expires) {
            props.insert("expirationDateTime".into(), json!(time::to_iso(expires)));
        }
        props.entry("customTrayTimes").or_insert_with(|| Value::Object(Map::new()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = concat!(
        r#"{"properties":{"keepDisplayOn":false,"mode":0,"intervalHours":0,"intervalMinutes":1,"#,
        r#""expirationDateTime":"2026-10-18T18:15:14.2684905+05:30","customTrayTimes":"#,
        r#"{"8 hours":28800,"12 hours":43200}},"name":"Awake","version":"1.0"}"#
    );

    fn load(text: &str) -> (Settings, Values) {
        let root: Value = serde_json::from_str(text).unwrap();
        let values = Values::from_json(&root).unwrap();
        (Settings { path: PathBuf::new(), root }, values)
    }

    #[test]
    fn reads_powertoys_file() {
        let (_, v) = load(FILE);
        assert_eq!((v.mode, v.keep_display_on, v.hours, v.minutes), (Mode::Passive, false, 0, 1));
        assert!(v.allow_display_off_while_locked);
        assert!(v.expires.is_some());
        let times = [("8 hours".to_string(), 28800), ("12 hours".to_string(), 43200)];
        assert_eq!(v.tray_times, times);
    }

    #[test]
    fn saving_without_changes_keeps_the_file() {
        let (mut settings, v) = load(FILE);
        settings.update(&v);
        assert_eq!(settings.root.to_string(), FILE);
    }

    #[test]
    fn changes_survive_a_round_trip() {
        let text = FILE.replace("\"name\"", "\"future\":[1,2],\"name\"");
        let (mut settings, mut v) = load(&text);
        v.mode = Mode::Expirable;
        v.keep_display_on = true;
        v.allow_display_off_while_locked = false;
        v.expires = Some(time::now_ft() / time::FT_SEC * time::FT_SEC);
        settings.update(&v);
        let saved = settings.root.to_string();
        assert!(saved.contains("\"future\":[1,2]"), "{saved}");
        assert_eq!(load(&saved).1, v);
    }

    #[test]
    fn rejects_unknown_files() {
        for text in ["{}", "[]", r#"{"properties":{"mode":9}}"#] {
            assert!(Values::from_json(&serde_json::from_str(text).unwrap()).is_none(), "{text}");
        }
        assert_eq!(load(r#"{"properties":{}}"#).1, Values::default());
    }

    #[test]
    fn intervals_round_up_to_minutes() {
        let mut v = Values::default();
        for (secs, expected) in [(1800, (0, 30)), (3600, (1, 0)), (90, (0, 2)), (7199, (2, 0))] {
            v.set_interval_secs(secs);
            assert_eq!((v.hours, v.minutes), expected, "{secs}");
        }
    }
}
