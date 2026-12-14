//! What is blocking sleep, according to `powercfg`. Listing blockers needs admin.

use crate::ffi::*;
use crate::util::from_wide;
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CATEGORIES: [&str; 4] = ["DISPLAY", "SYSTEM", "AWAYMODE", "EXECUTION"];

#[derive(Debug, Clone, PartialEq)]
pub struct Blocker {
    /// DISPLAY, SYSTEM, AWAYMODE...
    pub category: String,
    /// PROCESS, SERVICE or DRIVER
    pub kind: String,
    /// Short name, which is also the name `powercfg /requestsoverride` expects.
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Override {
    pub kind: String,
    pub name: String,
}

/// Runs the real powercfg.exe by full path, since this may happen as admin.
fn powercfg(args: &[&str]) -> Option<String> {
    let mut buf = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len == 0 || len >= buf.len() {
        return None;
    }
    let exe = format!("{}\\powercfg.exe", from_wide(&buf));
    let out = Command::new(exe).args(args).creation_flags(CREATE_NO_WINDOW).output().ok()?;
    out.status.success().then(|| decode_oem(&out.stdout))
}

/// Console tools write text in the system's OEM code page.
fn decode_oem(bytes: &[u8]) -> String {
    const CP_OEMCP: u32 = 1;
    if bytes.is_empty() {
        return String::new();
    }
    let mut buf = vec![0u16; bytes.len()];
    let len = unsafe {
        MultiByteToWideChar(
            CP_OEMCP,
            0,
            bytes.as_ptr(),
            bytes.len() as i32,
            buf.as_mut_ptr(),
            buf.len() as i32,
        )
    };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

/// Everything currently blocking sleep except this app. None if not running as admin.
pub fn requests() -> Option<Vec<Blocker>> {
    let mut list = parse_requests(&powercfg(&["/requests"])?);
    let own = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default();
    list.retain(|b| !b.name.eq_ignore_ascii_case(&own));
    Some(list)
}

pub fn overrides() -> Vec<Override> {
    powercfg(&["/requestsoverride"]).map(|s| parse_overrides(&s)).unwrap_or_default()
}

/// Makes Windows ignore (or stop ignoring) this caller's requests until changed back.
pub fn set_override(kind: &str, name: &str, ignore: bool) -> bool {
    let mut args = vec!["/requestsoverride", kind, name];
    if ignore {
        args.extend(["DISPLAY", "SYSTEM", "AWAYMODE"]);
    }
    powercfg(&args).is_some()
}

// Only the fixed markers are matched, because the rest of the text follows the system language.
fn parse_requests(text: &str) -> Vec<Blocker> {
    let mut list: Vec<Blocker> = Vec::new();
    let mut category = String::new();
    // Whether the next plain line describes the last blocker.
    let mut wants_reason = false;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_suffix(':').filter(|n| is_category(n)) {
            category = name.to_string();
            wants_reason = false;
        } else if let Some((kind, caller)) = parse_caller(line) {
            list.push(Blocker {
                category: category.clone(),
                name: short_name(kind, caller),
                kind: kind.to_string(),
                reason: String::new(),
            });
            wants_reason = true;
        } else if line.is_empty() {
            wants_reason = false;
        } else if wants_reason {
            if let Some(last) = list.last_mut() {
                if !last.reason.is_empty() {
                    last.reason.push(' ');
                }
                last.reason.push_str(line);
            }
        }
    }
    // PERFBOOST and ACTIVELOCKSCREEN requests don't stop the PC from sleeping.
    list.retain(|b| CATEGORIES.contains(&b.category.as_str()));
    list
}

fn is_category(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_uppercase())
}

/// Splits `[PROCESS] \Device\...\app.exe`.
fn parse_caller(line: &str) -> Option<(&str, &str)> {
    let (kind, caller) = line.strip_prefix('[')?.split_once(']')?;
    is_category(kind).then_some((kind, caller.trim()))
}

fn short_name(kind: &str, caller: &str) -> String {
    let file_name = |path: &str| path.rsplit('\\').next().unwrap_or(path).to_string();
    // The last "(...)" group, if the text ends with one.
    let tail = caller.strip_suffix(')').and_then(|s| s.rsplit_once(" ("));
    match (kind, tail) {
        // \Device\...\svchost.exe (wuauserv)
        ("SERVICE", Some((_, service))) => service.to_string(),
        ("PROCESS" | "SERVICE", _) => file_name(caller),
        // Realtek High Definition Audio (HDAUDIO\FUNC_01&...)
        (_, Some((device, id))) if id.contains('\\') => device.to_string(),
        _ => caller.to_string(),
    }
}

fn parse_overrides(text: &str) -> Vec<Override> {
    let mut list = Vec::new();
    let mut kind = String::new();
    for line in text.lines().map(str::trim) {
        if let Some((section, "")) = parse_caller(line) {
            kind = section.to_string();
            continue;
        }
        // "app.exe DISPLAY SYSTEM": the name may contain spaces, the types never do.
        let mut name = line;
        while let Some((rest, _)) =
            name.rsplit_once(' ').filter(|(_, word)| CATEGORIES.contains(word))
        {
            name = rest.trim_end();
        }
        if !name.is_empty() && !kind.is_empty() {
            list.push(Override { kind: kind.clone(), name: name.to_string() });
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUESTS: &str = r"DISPLAY:
[PROCESS] \Device\HarddiskVolume3\Program Files\Video (x86)\vlc.exe
Playing video

SYSTEM:
[DRIVER] Realtek High Definition Audio (HDAUDIO\FUNC_01&VEN_10EC\4&1)
An audio stream is currently in use.
[SERVICE] \Device\HarddiskVolume3\Windows\System32\svchost.exe (wuauserv)
[DRIVER] \FileSystem\srvnet
An active remote client has recently sent requests to this machine.

AWAYMODE:
None.

PERFBOOST:
[DRIVER] Legacy Kernel Caller

";

    #[test]
    fn reads_requests() {
        let list = parse_requests(REQUESTS);
        let short: Vec<_> =
            list.iter().map(|b| (b.category.as_str(), b.kind.as_str(), b.name.as_str())).collect();
        assert_eq!(
            short,
            [
                ("DISPLAY", "PROCESS", "vlc.exe"),
                ("SYSTEM", "DRIVER", "Realtek High Definition Audio"),
                ("SYSTEM", "SERVICE", "wuauserv"),
                ("SYSTEM", "DRIVER", r"\FileSystem\srvnet"),
            ]
        );
        assert_eq!(list[0].reason, "Playing video");
        assert_eq!(list[1].reason, "An audio stream is currently in use.");
        assert_eq!(list[2].reason, "");
    }

    #[test]
    fn nothing_blocking() {
        assert!(parse_requests("DISPLAY:\r\nNone.\r\n\r\nSYSTEM:\r\nKeine.\r\n").is_empty());
    }

    #[test]
    fn reads_overrides() {
        let text = "[SERVICE]\r\n\r\n[PROCESS]\r\nsteam.exe SYSTEM\r\n\
                    my app.exe DISPLAY SYSTEM AWAYMODE\r\n\r\n[DRIVER]\r\n";
        let names: Vec<_> = parse_overrides(text).into_iter().map(|o| (o.kind, o.name)).collect();
        assert_eq!(
            names,
            [
                ("PROCESS".to_string(), "steam.exe".to_string()),
                ("PROCESS".to_string(), "my app.exe".to_string()),
            ]
        );
    }
}
