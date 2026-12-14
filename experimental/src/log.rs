//! The app's own history, in %LOCALAPPDATA%\RustyCaffeine\history.txt.
//!
//! One entry per line: `<FILETIME>\t<kind>\t<text>`.

use crate::util::now_ft;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

/// Something about the PC not going to sleep.
pub const SLEEP: char = 'S';
/// What happened right after a wake: "mouse", "input" or "none".
pub const WAKE_HINT: char = 'W';

const MAX_BYTES: usize = 256 * 1024;

pub struct Entry {
    pub time: u64,
    pub kind: char,
    pub text: String,
}

fn path() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("RustyCaffeine");
    fs::create_dir_all(&dir).ok()?;
    Some(dir.join("history.txt"))
}

pub fn add(kind: char, text: &str) {
    add_at(now_ft(), kind, text);
}

pub fn add_at(time: u64, kind: char, text: &str) {
    let Some(path) = path() else { return };
    let text = text.replace(['\t', '\r', '\n'], " ");
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        // Logging is best effort: a full disk shouldn't stop the app.
        let _ = file.write_all(format!("{time}\t{kind}\t{text}\n").as_bytes());
    }
}

/// All entries of one kind, newest first.
pub fn read(kind: char) -> Vec<Entry> {
    let bytes = path().and_then(|p| fs::read(p).ok()).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    text.lines().rev().filter_map(parse).filter(|e| e.kind == kind).collect()
}

fn parse(line: &str) -> Option<Entry> {
    let mut parts = line.splitn(3, '\t');
    Some(Entry {
        time: parts.next()?.parse().ok()?,
        kind: parts.next()?.chars().next()?,
        text: parts.next()?.to_string(),
    })
}

/// Drops the oldest half once the file gets big. Called at startup.
pub fn trim() {
    let Some(path) = path() else { return };
    let Ok(bytes) = fs::read(&path) else { return };
    if bytes.len() <= MAX_BYTES {
        return;
    }
    let half = bytes.len() / 2;
    let start = bytes[half..].iter().position(|&b| b == b'\n').map_or(half, |i| half + i + 1);
    let _ = fs::write(&path, &bytes[start..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lines() {
        let e = parse("123\tS\tBlocked by a.exe").unwrap();
        assert_eq!((e.time, e.kind, e.text.as_str()), (123, SLEEP, "Blocked by a.exe"));
        assert!(parse("garbage").is_none());
        assert!(parse("").is_none());
    }
}
