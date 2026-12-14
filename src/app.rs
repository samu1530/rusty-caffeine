//! App state: the keep-awake mode, and watching for sleep that never happens.
//!
//! Everything here runs on the UI thread. `with` must never wrap a call that can dispatch
//! window messages (creating windows, message boxes, shell calls), or the state would be
//! borrowed twice.

use crate::blips::Blips;
use crate::ffi::*;
use crate::power::{self, Request};
use crate::procs::{self, Watch};
use crate::tray::{self, Icon};
use crate::util::{fmt_dur, fmt_left, message, now_ft, ticks, wide};
use crate::{blockers, countdown, log, main_hwnd, WM_SLEEP_FAILED};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::null;

pub const TIMER_TICK: usize = 1;
pub const TIMER_DEADLINE: usize = 2;
pub const TIMER_RECHECK: usize = 3;
pub const TIMER_HINT: usize = 4;

pub const TICK_MS: u32 = 30_000;
/// How long past its sleep time the PC must be awake before we call it blocked.
const GRACE_MS: u64 = 120_000;
/// A gap this long between ticks means the PC was asleep.
const GAP_MS: u64 = 90_000;
/// While sleep is blocked, how often to look for new blockers.
const REQUERY_MS: u64 = 300_000;
/// An app counts as closed if it hasn't come back after this long. This lets batch jobs
/// start their next file.
const RECHECK_MS: u32 = 10_000;
/// How long after a wake to check whether someone is using the PC.
const HINT_MS: u32 = 15_000;

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    Normal,
    Indefinite,
    /// Until this tick time.
    Until(u64),
    /// While an exe with this name is running.
    While(String),
}

/// Command-line options, used to carry state across "Restart as Admin".
#[derive(Debug, PartialEq)]
pub struct Options {
    pub handoff: bool,
    pub mode: Mode,
    pub screen: bool,
    pub sleep_after: bool,
}

impl Options {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Options {
        let mut options =
            Options { handoff: false, mode: Mode::Normal, screen: false, sleep_after: false };
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--handoff" => options.handoff = true,
                "--screen" => options.screen = true,
                "--sleep-after" => options.sleep_after = true,
                "--indefinite" => options.mode = Mode::Indefinite,
                "--until" => {
                    if let Some(tick) = args.next().and_then(|v| v.parse().ok()) {
                        options.mode = Mode::Until(tick);
                    }
                }
                "--while" => {
                    if let Some(name) = args.next() {
                        options.mode = Mode::While(name);
                    }
                }
                _ => {}
            }
        }
        options
    }
}

/// A stretch of time where the PC should have been asleep.
struct Episode {
    due: u64,
    last_seen: u64,
    queried: u64,
    names: Vec<String>,
}

pub struct App {
    pub mode: Mode,
    pub screen: bool,
    pub sleep_after: bool,
    pub elevated: bool,
    /// Sleep was blocked and the user hasn't looked at the log yet.
    attention: bool,
    request: Option<Request>,
    watch: Option<Watch>,
    watch_id: usize,
    /// Idle time before this tick doesn't count (startup, wake, or leaving keep-awake).
    floor: u64,
    last_tick: u64,
    timeout: u64,
    episode: Option<Episode>,
    blips: Blips,
    /// Cursor position and last input time when the PC went to sleep.
    before_sleep: Option<(i32, i32, u64)>,
}

thread_local! {
    static APP: RefCell<App> = const {
        RefCell::new(App {
            mode: Mode::Normal,
            screen: false,
            sleep_after: false,
            elevated: false,
            attention: false,
            request: None,
            watch: None,
            watch_id: 0,
            floor: 0,
            last_tick: 0,
            timeout: 0,
            episode: None,
            blips: Blips::new(),
            before_sleep: None,
        })
    };
}

pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with(|app| f(&mut app.borrow_mut()))
}

pub fn start(options: Options) {
    let elevated = power::is_elevated();
    with(|a| {
        a.elevated = elevated;
        a.screen = options.screen;
        a.sleep_after = options.sleep_after;
        a.last_tick = ticks();
    });
    unsafe { SetTimer(main_hwnd(), TIMER_TICK, TICK_MS, null()) };
    set_mode(options.mode);
}

/// Releases everything and writes any pending log lines.
pub fn shutdown() {
    with(|a| {
        a.stop_watching_sleep();
        a.request = None;
        a.watch = None;
    });
}

pub fn set_mode(mode: Mode) {
    countdown::close();
    let hwnd = main_hwnd();
    unsafe {
        KillTimer(hwnd, TIMER_DEADLINE);
        KillTimer(hwnd, TIMER_RECHECK);
    }
    let ok = with(|a| {
        a.stop_watching_sleep();
        a.watch = None;
        a.watch_id += 1;
        a.mode = mode.clone();
        a.floor = ticks();
        a.update_request()
    });
    if ok {
        match mode {
            Mode::Until(deadline) => {
                let ms = deadline.saturating_sub(ticks()).min(i32::MAX as u64) as u32;
                unsafe { SetTimer(hwnd, TIMER_DEADLINE, ms, null()) };
            }
            Mode::While(_) => check_app(),
            Mode::Normal | Mode::Indefinite => {}
        }
    }
    refresh();
    if !ok {
        message(hwnd, "Windows refused the request to keep the PC awake.", MB_OK | MB_ICONERROR);
    }
}

pub fn toggle() {
    let active = with(|a| a.mode != Mode::Normal);
    set_mode(if active { Mode::Normal } else { Mode::Indefinite });
}

pub fn toggle_screen() {
    let ok = with(|a| {
        a.screen = !a.screen;
        a.update_request()
    });
    refresh();
    if !ok {
        let text = "Windows refused the request to keep the PC awake.";
        message(main_hwnd(), text, MB_OK | MB_ICONERROR);
    }
}

pub fn deadline_reached() {
    let now = ticks();
    match with(|a| a.mode.clone()) {
        Mode::Until(deadline) if now >= deadline => set_mode(Mode::Normal),
        // Timers can fire slightly early; try again shortly.
        Mode::Until(deadline) => {
            let ms = (deadline - now).min(i32::MAX as u64) as u32;
            unsafe { SetTimer(main_hwnd(), TIMER_DEADLINE, ms, null()) };
        }
        _ => unsafe {
            KillTimer(main_hwnd(), TIMER_DEADLINE);
        },
    }
}

fn watched_app() -> Option<String> {
    with(|a| match &a.mode {
        Mode::While(name) => Some(name.clone()),
        _ => None,
    })
}

/// Waits on one running copy of the chosen app, or starts the closing delay if there is none.
fn check_app() {
    let Some(name) = watched_app() else { return };
    let pids = procs::pids_of(&name);
    if pids.is_empty() {
        unsafe { SetTimer(main_hwnd(), TIMER_RECHECK, RECHECK_MS, null()) };
        return;
    }
    with(|a| {
        a.watch_id += 1;
        // None if every copy runs as admin and we don't; then `tick` polls instead.
        a.watch = Watch::any(&pids, a.watch_id);
    });
}

pub fn process_exited(id: usize) {
    let current = with(|a| {
        let current = a.watch_id == id;
        if current {
            a.watch = None;
        }
        current
    });
    if current {
        check_app();
    }
}

pub fn recheck_app() {
    unsafe { KillTimer(main_hwnd(), TIMER_RECHECK) };
    let Some(name) = watched_app() else { return };
    if !procs::pids_of(&name).is_empty() {
        check_app();
        return;
    }
    let sleep_after = with(|a| a.sleep_after);
    set_mode(Mode::Normal);
    if sleep_after {
        countdown::open(&name);
    }
}

pub fn tick() {
    let now = ticks();
    let input = last_input(now);
    let (deadline_passed, poll_app) = with(|a| {
        if now - a.last_tick > GAP_MS {
            a.stop_watching_sleep();
            a.floor = now;
        }
        a.last_tick = now;
        a.watch_sleep(now, input);
        (
            matches!(a.mode, Mode::Until(deadline) if now >= deadline),
            matches!(a.mode, Mode::While(_)) && a.watch.is_none(),
        )
    });
    if deadline_passed {
        set_mode(Mode::Normal);
    } else if poll_app {
        check_app();
    }
    refresh();
}

pub fn suspending() {
    let mut cursor = POINT::default();
    unsafe { GetCursorPos(&mut cursor) };
    let input = last_input(ticks());
    with(|a| {
        a.stop_watching_sleep();
        a.before_sleep = Some((cursor.x, cursor.y, input));
    });
}

pub fn resumed() {
    with(|a| {
        a.floor = ticks();
        a.last_tick = a.floor;
    });
    unsafe { SetTimer(main_hwnd(), TIMER_HINT, HINT_MS, null()) };
}

/// Shortly after a wake, notes whether someone used the mouse or keyboard.
pub fn record_wake_hint() {
    unsafe { KillTimer(main_hwnd(), TIMER_HINT) };
    let Some((x, y, input_before)) = with(|a| a.before_sleep.take()) else { return };
    let mut cursor = POINT::default();
    unsafe { GetCursorPos(&mut cursor) };
    let hint = if last_input(ticks()) == input_before {
        "none"
    } else if (cursor.x, cursor.y) != (x, y) {
        "mouse"
    } else {
        "input"
    };
    log::add(log::WAKE_HINT, hint);
}

pub fn log_seen() {
    with(|a| a.attention = false);
    refresh();
}

/// Updates the tray icon and tooltip.
pub fn refresh() {
    let (icon, status) = with(|a| {
        if a.mode != Mode::Normal {
            (Icon::Cup, a.status())
        } else if a.attention {
            (Icon::Warning, "Sleep was blocked. Open the sleep log to see more.".to_string())
        } else {
            (Icon::Moon, a.status())
        }
    });
    tray::show(main_hwnd(), icon, &format!("Rusty Caffeine\n{status}"));
}

pub fn sleep_now() {
    set_mode(Mode::Normal);
    std::thread::spawn(|| {
        // Give the click and the menu a moment to finish, so they don't wake the PC again.
        std::thread::sleep(std::time::Duration::from_secs(1));
        if let Err(code) = power::sleep_now() {
            unsafe { PostMessageW(main_hwnd(), WM_SLEEP_FAILED, code as usize, 0) };
        }
    });
}

/// Starts an elevated copy with the same state, then exits this one.
pub fn restart_as_admin() {
    const SEE_MASK_NOASYNC: u32 = 0x100;
    let hwnd = main_hwnd();
    let Ok(exe) = std::env::current_exe() else { return };
    let (verb, file) = (wide("runas"), wide(&exe.to_string_lossy()));
    let args = wide(&with(|a| a.handoff_args()));
    let (ok, error) = unsafe {
        let mut info: SHELLEXECUTEINFOW = zeroed();
        info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOASYNC;
        info.hwnd = hwnd;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = args.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        (ShellExecuteExW(&mut info) != 0, GetLastError())
    };
    if ok {
        unsafe { DestroyWindow(hwnd) };
    } else if error != ERROR_CANCELLED {
        let text = format!("Could not restart as admin (error {error}).");
        message(hwnd, &text, MB_OK | MB_ICONERROR);
    }
}

/// Tick time of the last keyboard, mouse or other input.
fn last_input(now: u64) -> u64 {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return now;
    }
    // dwTime is 32-bit and wraps every 49.7 days. Input newer than `now` reads as idle 0.
    let idle = (now as u32).wrapping_sub(info.dwTime);
    if idle > u32::MAX / 2 {
        now
    } else {
        now - u64::from(idle)
    }
}

/// Converts a tick time to a FILETIME.
fn tick_to_ft(tick: u64) -> u64 {
    now_ft() - ticks().saturating_sub(tick) * 10_000
}

/// Admin only: "app.exe (reason)" for everything blocking sleep.
fn blocker_names() -> Vec<String> {
    let mut names = Vec::new();
    for blocker in blockers::requests().unwrap_or_default() {
        let name = if blocker.reason.is_empty() {
            blocker.name
        } else {
            format!("{} ({})", blocker.name, blocker.reason.trim_end_matches('.'))
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

impl App {
    /// One line for the tooltip and the top of the menu.
    pub fn status(&self) -> String {
        match &self.mode {
            Mode::Normal => match power::sleep_timeout() {
                0 => "Normal (Windows is set to never sleep)".to_string(),
                secs => format!("Normal (sleeps after {})", fmt_dur(secs.into())),
            },
            Mode::Indefinite => "Awake until turned off".to_string(),
            Mode::Until(deadline) => {
                format!("Awake, {} left", fmt_left(deadline.saturating_sub(ticks())))
            }
            Mode::While(name) => format!("Awake while {name} is running"),
        }
    }

    /// Applies the mode and screen setting. On failure, goes back to normal.
    fn update_request(&mut self) -> bool {
        let reason = match &self.mode {
            Mode::Normal => {
                self.request = None;
                return true;
            }
            Mode::Indefinite => "Keeping the PC awake until turned off".to_string(),
            Mode::Until(_) => "Keeping the PC awake on a timer".to_string(),
            Mode::While(name) => format!("Keeping the PC awake while {name} is running"),
        };
        // The new request is created before the old one is dropped, so there's no gap.
        self.request = Request::new(&reason, self.screen);
        if self.request.is_none() {
            self.mode = Mode::Normal;
        }
        self.request.is_some()
    }

    fn handoff_args(&self) -> String {
        let mut args = "--handoff".to_string();
        match &self.mode {
            Mode::Normal => {}
            Mode::Indefinite => args += " --indefinite",
            Mode::Until(deadline) => args += &format!(" --until {deadline}"),
            Mode::While(name) => args += &format!(" --while \"{name}\""),
        }
        if self.screen {
            args += " --screen";
        }
        if self.sleep_after {
            args += " --sleep-after";
        }
        args
    }

    /// Notices when the PC is idle past its sleep time but still awake.
    fn watch_sleep(&mut self, now: u64, input: u64) {
        if self.mode != Mode::Normal {
            return;
        }
        self.timeout = u64::from(power::sleep_timeout()) * 1000;
        if self.timeout == 0 {
            self.stop_watching_sleep();
            return;
        }
        if let Some(report) = self.blips.tick(now, input, self.timeout) {
            log_blips(&report);
        }

        let due = input.max(self.floor) + self.timeout;
        if now < due + GRACE_MS {
            self.end_episode();
            return;
        }
        let flags = power::execution_state();
        // With the screen deliberately kept on, someone is probably watching something.
        if flags & ES_DISPLAY_REQUIRED == 0 {
            self.attention = true;
        }
        match &mut self.episode {
            None => {
                let names = if self.elevated { blocker_names() } else { Vec::new() };
                let blocked = flags & (ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) != 0;
                let text = if !names.is_empty() {
                    format!("Sleep was due, but blocked by {}", names.join(", "))
                } else if blocked && !self.elevated {
                    "Sleep was due, but an app or driver blocked it. Restart as Admin to see which"
                        .to_string()
                } else if blocked {
                    "Sleep was due, but something Windows didn't name blocked it".to_string()
                } else {
                    "Sleep was due, but the PC stayed awake with nothing asking it to".to_string()
                };
                log::add_at(tick_to_ft(due), log::SLEEP, &text);
                self.episode = Some(Episode { due, last_seen: now, queried: now, names });
            }
            Some(episode) => {
                episode.last_seen = now;
                if self.elevated && now - episode.queried >= REQUERY_MS {
                    episode.queried = now;
                    for name in blocker_names() {
                        if !episode.names.contains(&name) {
                            log::add(log::SLEEP, &format!("Sleep is also blocked by {name}"));
                            episode.names.push(name);
                        }
                    }
                }
            }
        }
    }

    fn end_episode(&mut self) {
        if let Some(episode) = self.episode.take() {
            let secs = episode.last_seen.saturating_sub(episode.due) / 1000;
            log::add_at(
                tick_to_ft(episode.last_seen),
                log::SLEEP,
                &format!("Sleep had been blocked for {}", fmt_dur(secs)),
            );
        }
    }

    fn stop_watching_sleep(&mut self) {
        self.end_episode();
        if let Some(report) = self.blips.take(self.timeout) {
            log_blips(&report);
        }
    }
}

fn log_blips(report: &crate::blips::Report) {
    let span = fmt_dur((report.last - report.first) / 1000);
    log::add_at(
        tick_to_ft(report.last),
        log::SLEEP,
        &format!(
            "Brief input reset the sleep timer {} times over {span}. \
             Possibly a jittery mouse or a bumped desk",
            report.count
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Options {
        Options::parse(line.split(' ').map(str::to_string))
    }

    #[test]
    fn options() {
        assert_eq!(
            parse("--handoff --until 12345 --screen"),
            Options { handoff: true, mode: Mode::Until(12345), screen: true, sleep_after: false }
        );
        let options = parse("--while ffmpeg.exe --sleep-after");
        assert_eq!(options.mode, Mode::While("ffmpeg.exe".to_string()));
        assert!(options.sleep_after && !options.handoff);
        assert_eq!(parse("--until soon").mode, Mode::Normal);
    }

    #[test]
    fn handoff_round_trip() {
        with(|a| {
            a.mode = Mode::While("ffmpeg.exe".to_string());
            a.screen = true;
            assert_eq!(a.handoff_args(), "--handoff --while \"ffmpeg.exe\" --screen");
        });
    }
}
