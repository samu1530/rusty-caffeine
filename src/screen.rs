//! Temporarily shortens "turn off the screen after" in the Windows power plan.
//!
//! The normal value is written to disk before the plan is changed. If the app or the PC dies
//! while the short value is active, `recover` puts the normal one back at the next start.

use crate::config;
use crate::ffi::*;
use serde_json::{json, Value};
use std::cell::Cell;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;
use std::ptr::null_mut;

const SUB_VIDEO: GUID =
    GUID(0x7516b95f, 0xf776, 0x4464, [0x8c, 0x53, 0x06, 0x16, 0x7f, 0x40, 0xcc, 0x99]);
const VIDEO_IDLE: GUID =
    GUID(0x3c0bc021, 0xc8a8, 0x4e07, [0xa9, 0x73, 0x6b, 0x14, 0xcb, 0xcb, 0x2b, 0x7e]);

/// A change that has to be undone.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Change {
    scheme: GUID,
    normal: u32,
    short: u32,
}

thread_local! {
    static ACTIVE: Cell<Option<Change>> = const { Cell::new(None) };
}

/// Puts the normal timeout back if the app didn't get to do it last time. Must only run in
/// the one copy of the app that's allowed to run.
pub fn recover() {
    let saved = path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .and_then(|value: Value| Change::from_json(&value));
    if let Some(change) = saved {
        ACTIVE.set(Some(change));
        restore();
    }
}

/// Turns the screens off after `secs`, or goes back to normal for None. Returns false if
/// Windows or the disk didn't cooperate, in which case the normal timeout stays.
pub fn set(secs: Option<u32>) -> bool {
    let Some(short) = secs else { return restore() };
    let Some(scheme) = active_scheme() else { return false };
    if let Some(change) = ACTIVE.get() {
        if change.scheme == scheme && change.short == short {
            return true;
        }
        // A different timeout, or the user switched power plans.
        if !restore() {
            return false;
        }
    }
    let Some(normal) = read(&scheme) else { return false };
    if normal != 0 && normal <= short {
        // Already at least as quick.
        return true;
    }
    let change = Change { scheme, normal, short };
    if remember(&change).is_err() {
        return false;
    }
    ACTIVE.set(Some(change));
    if write(&scheme, short) {
        return true;
    }
    restore();
    false
}

/// Puts the normal timeout back. If that fails, the saved value is kept for another try.
pub fn restore() -> bool {
    let Some(change) = ACTIVE.get() else { return true };
    // If it's not our value anymore, the user changed it in the meantime: leave it.
    // If the plan is gone, there's nothing left to restore.
    if read(&change.scheme) == Some(change.short) && !write(&change.scheme, change.normal) {
        return false;
    }
    ACTIVE.set(None);
    if let Some(path) = path() {
        let _ = fs::remove_file(path);
    }
    true
}

fn path() -> Option<PathBuf> {
    Some(config::folder()?.join("restore-screen-timeout.json"))
}

fn remember(change: &Change) -> io::Result<()> {
    let path = path().ok_or(io::ErrorKind::NotFound)?;
    let mut file = File::create(path)?;
    file.write_all(change.to_json().to_string().as_bytes())?;
    // Must be on the disk, not just in a cache, before the power plan changes.
    file.sync_all()
}

impl Change {
    fn to_json(self) -> Value {
        let GUID(a, b, c, d) = self.scheme;
        json!({ "scheme": [a, b, c], "schemeTail": d, "normal": self.normal, "short": self.short })
    }

    fn from_json(value: &Value) -> Option<Change> {
        let number = |v: &Value| u32::try_from(v.as_u64()?).ok();
        let head = value.get("scheme")?;
        let tail = value.get("schemeTail")?;
        let mut d = [0u8; 8];
        for (i, byte) in d.iter_mut().enumerate() {
            *byte = u8::try_from(number(tail.get(i)?)?).ok()?;
        }
        let scheme = GUID(
            number(head.get(0)?)?,
            u16::try_from(number(head.get(1)?)?).ok()?,
            u16::try_from(number(head.get(2)?)?).ok()?,
            d,
        );
        let (normal, short) = (number(value.get("normal")?)?, number(value.get("short")?)?);
        Some(Change { scheme, normal, short })
    }
}

pub fn active_scheme() -> Option<GUID> {
    let mut scheme = null_mut();
    unsafe {
        if PowerGetActiveScheme(0, &mut scheme) != 0 || scheme.is_null() {
            return None;
        }
        let guid = *scheme;
        LocalFree(scheme.cast());
        Some(guid)
    }
}

/// Plugged-in screen timeout of a power plan, in seconds. 0 means never.
fn read(scheme: &GUID) -> Option<u32> {
    let mut secs = 0;
    let status = unsafe { PowerReadACValueIndex(0, scheme, &SUB_VIDEO, &VIDEO_IDLE, &mut secs) };
    (status == 0).then_some(secs)
}

fn write(scheme: &GUID, secs: u32) -> bool {
    unsafe {
        if PowerWriteACValueIndex(0, scheme, &SUB_VIDEO, &VIDEO_IDLE, secs) != 0 {
            return false;
        }
        // A change to the active plan only takes effect once it's activated again.
        active_scheme() != Some(*scheme) || PowerSetActiveScheme(0, scheme) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_change_round_trip() {
        let change = Change { scheme: VIDEO_IDLE, normal: 180, short: 60 };
        let text = change.to_json().to_string();
        assert_eq!(Change::from_json(&serde_json::from_str(&text).unwrap()), Some(change));
    }

    #[test]
    fn damaged_file_is_ignored() {
        for text in ["{}", r#"{"scheme":[1,2,3],"schemeTail":[1],"normal":1,"short":1}"#] {
            assert_eq!(Change::from_json(&serde_json::from_str(text).unwrap()), None);
        }
    }
}
