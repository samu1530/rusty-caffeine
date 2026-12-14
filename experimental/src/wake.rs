//! What woke the PC, read from the Windows event log. Doesn't need admin.

use crate::ffi::*;
use crate::log;
use crate::util::{from_wide, parse_iso, wide, FT_SEC};
use std::ptr::null_mut;

const QUERY: &str =
    "*[System[Provider[@Name='Microsoft-Windows-Power-Troubleshooter'] and EventID=1]]";

pub struct Wake {
    pub slept_at: u64,
    pub woke_at: u64,
    source: u32,
    text: String,
    timer_owner: String,
    timer_context: String,
}

impl Wake {
    fn from_xml(xml: &str) -> Option<Wake> {
        let field = |name: &str| field(xml, name).unwrap_or_default();
        Some(Wake {
            slept_at: parse_iso(&field("SleepTime"))?,
            woke_at: parse_iso(&field("WakeTime"))?,
            source: field("WakeSourceType").parse().unwrap_or(0),
            text: field("WakeSourceText"),
            timer_owner: field("WakeTimerOwner"),
            timer_context: field("WakeTimerContext"),
        })
    }

    pub fn slept_secs(&self) -> u64 {
        self.woke_at.saturating_sub(self.slept_at) / FT_SEC
    }

    /// Plain-English cause. `hint` is what we saw right after the wake, if we were running.
    pub fn describe(&self, hint: Option<&str>) -> String {
        let base = match self.source {
            1 => "Power button".to_string(),
            2 => "Sleep button".to_string(),
            3 => "Switching from sleep to hibernate".to_string(),
            4 => "Windows expected you back".to_string(),
            5 => return self.describe_device(hint),
            6..=8 => {
                // The context names the scheduled task; the owner is often just svchost.exe.
                let detail = [&self.timer_context, &self.text, &self.timer_owner]
                    .into_iter()
                    .find(|s| !s.is_empty());
                match detail {
                    Some(detail) => format!("Timer: {detail}"),
                    None => "Timer".to_string(),
                }
            }
            _ if !self.text.is_empty() => self.text.clone(),
            _ => "Unknown (Windows didn't record a cause)".to_string(),
        };
        match hint {
            Some("none") => format!("{base} (nobody used the PC right after)"),
            _ => base,
        }
    }

    fn describe_device(&self, hint: Option<&str>) -> String {
        let text = self.text.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
        let what = if has(&["usb", "hid", "mouse", "keyboard"]) {
            match hint {
                Some("mouse") => "USB device, probably the mouse (it moved right after)",
                Some("input") => "USB device, probably a key or mouse button press",
                Some("none") => "USB device, but nobody used the PC right after",
                _ => "USB device (mouse, keyboard or other)",
            }
        } else if has(&["ethernet", "network", "gbe", "wi-fi", "wireless", "lan"]) {
            "Network adapter"
        } else {
            "Device"
        };
        format!("{what}: {}", self.text)
    }
}

/// Up to `max` wakes, newest first.
pub fn read(max: usize) -> Vec<Wake> {
    let (path, query) = (wide("System"), wide(QUERY));
    let flags = EVT_QUERY_CHANNEL_PATH | EVT_QUERY_REVERSE;
    let mut wakes = Vec::new();
    unsafe {
        let results = EvtQuery(0, path.as_ptr(), query.as_ptr(), flags);
        if results == 0 {
            return wakes;
        }
        while wakes.len() < max {
            let (mut event, mut returned) = (0, 0);
            if EvtNext(results, 1, &mut event, 2000, 0, &mut returned) == 0 || returned == 0 {
                break;
            }
            let wake = render_xml(event).and_then(|xml| Wake::from_xml(&xml));
            EvtClose(event);
            wakes.extend(wake);
        }
        EvtClose(results);
    }
    wakes
}

unsafe fn render_xml(event: HANDLE) -> Option<String> {
    let (mut used, mut props) = (0, 0);
    // The first call only reports how many bytes are needed.
    EvtRender(0, event, EVT_RENDER_XML, 0, null_mut(), &mut used, &mut props);
    let mut buf = vec![0u16; used as usize / 2 + 1];
    let bytes = (buf.len() * 2) as u32;
    let ok = EvtRender(
        0,
        event,
        EVT_RENDER_XML,
        bytes,
        buf.as_mut_ptr().cast(),
        &mut used,
        &mut props,
    );
    (ok != 0).then(|| from_wide(&buf))
}

/// Text of `<Data Name='name'>...</Data>`.
fn field(xml: &str, name: &str) -> Option<String> {
    let start = ['\'', '"'].iter().find_map(|q| {
        let tag = format!("<Data Name={q}{name}{q}>");
        xml.find(&tag).map(|i| i + tag.len())
    })?;
    let rest = &xml[start..];
    let text = &rest[..rest.find("</Data>")?];
    Some(
        text.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&")
            .trim()
            .to_string(),
    )
}

/// The hint recorded within two minutes of a wake, if any.
pub fn hint_for(wake: &Wake, hints: &[log::Entry]) -> Option<String> {
    hints
        .iter()
        .find(|h| h.time.abs_diff(wake.woke_at) < 120 * FT_SEC)
        .map(|h| h.text.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Shape taken from a real event.
    fn xml(source: u32, text: &str, context: &str) -> String {
        format!(
            "<Event><EventData><Data Name='SleepTime'>2026-12-12T18:14:24.0158031Z</Data>\
             <Data Name='WakeTime'>2026-12-12T18:15:35.3567016Z</Data>\
             <Data Name='WakeSourceType'>{source}</Data>\
             <Data Name='WakeSourceTextLength'>63</Data>\
             <Data Name='WakeSourceText'>{text}</Data>\
             <Data Name='WakeTimerOwner'></Data>\
             <Data Name='WakeTimerContext'>{context}</Data></EventData></Event>"
        )
    }

    #[test]
    fn usb_wake() {
        let wake = Wake::from_xml(&xml(5, "Intel(R) USB 3.20 Controller", "")).unwrap();
        assert_eq!(wake.slept_secs(), 71);
        assert!(wake.describe(None).starts_with("USB device (mouse"));
        assert!(wake.describe(Some("mouse")).contains("probably the mouse"));
    }

    #[test]
    fn network_and_timer_wakes() {
        let wake = Wake::from_xml(&xml(5, "Realtek PCIe GbE Family Controller", "")).unwrap();
        assert!(wake.describe(None).starts_with("Network adapter"));
        let wake = Wake::from_xml(&xml(6, "", "Task &apos;A &amp; B&apos;")).unwrap();
        assert_eq!(wake.describe(None), "Timer: Task 'A & B'");
    }

    #[test]
    fn incomplete_events_are_skipped() {
        assert!(Wake::from_xml("<Event></Event>").is_none());
    }
}
