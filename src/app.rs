//! App state: the active mode, its timer and the daily schedule.
//!
//! Everything here runs on the UI thread. `with` must never wrap a call that can dispatch
//! window messages (the tray icon, menus, message boxes, destroying a window), or the state
//! would be borrowed twice.

use crate::cli::Cli;
use crate::config::{Config, Screen, Timer};
use crate::ffi::*;
use crate::settings::{Mode, Settings, Values};
use crate::time::{self, daily_window, now_ft, ticks, FT_SEC};
use crate::{main_hwnd, message, screen, tray};
use std::cell::RefCell;
use std::path::Path;
use std::ptr::null;

pub const TIMER_DEADLINE: usize = 1;
pub const TIMER_RELOAD: usize = 2;
pub const TIMER_TOOLTIP: usize = 3;
pub const TIMER_SCHEDULE: usize = 4;

/// Recheck at least this often, in case the clock was changed.
const MAX_WAIT_MS: u64 = 3_600_000;
/// Lets PowerToys finish writing before the file is read.
const RELOAD_DELAY_MS: u32 = 50;
const RELOAD_RETRY_MS: u32 = 250;
const MAX_RELOAD_RETRIES: u32 = 8;
/// How long to keep the countdown in the tooltip live after the mouse last moved over it.
const HOVER_MS: u64 = 10_000;

#[derive(Clone, Copy)]
enum Deadline {
    /// Tick time, for countdowns.
    Tick(u64),
    /// FILETIME, for a set end time.
    Clock(u64),
}

impl Deadline {
    fn remaining_ms(self) -> u64 {
        match self {
            Deadline::Tick(end) => end.saturating_sub(ticks()),
            Deadline::Clock(end) => end.saturating_sub(now_ft()).div_ceil(FT_SEC / 1000),
        }
    }
}

/// Which mode is on. Decides the check mark in the menu and the name in the tooltip.
#[derive(Clone, Debug, PartialEq)]
pub enum Active {
    Off,
    /// Awake, screens off quickly.
    Quick,
    /// Awake, screens kept on.
    KeepOn,
    Preset(String),
    Until,
    /// Awake with the normal screen timeout, from PowerToys or the command line.
    Plain,
}

/// What the user picked in the menu.
pub enum Choice {
    Off,
    Quick,
    KeepOn,
    Preset(usize),
    /// Seconds. Uses the active mode's screen setting, or turns screens off quickly.
    Countdown(u32),
    Until,
}

/// When a mode ends by itself.
enum End {
    Never,
    Secs(u32),
    /// FILETIME
    At(u64),
}

struct App {
    /// The state as Awake and PowerToys know it.
    values: Values,
    /// The PowerToys settings file, if we're using it.
    settings: Option<Settings>,
    /// The PowerToys file couldn't be read at startup yet.
    starting: bool,
    config: Config,
    active: Active,
    /// Temporary screen timeout for the active mode, in seconds.
    screen_off: Option<u32>,
    screen_failed: bool,
    deadline: Option<Deadline>,
    /// A time limit from the command line ends the app, not just the mode.
    exit_when_done: bool,
    /// The process whose end will close this app, or 0.
    bound_pid: u32,
    locked: bool,
    reload_retries: u32,
    hovered_at: u64,
    /// Runs of the daily schedule that began before this FILETIME don't turn it on.
    schedule_from: u64,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with(|app| f(app.borrow_mut().as_mut().expect("app is started first")))
}

pub fn is_started() -> bool {
    APP.with(|app| app.borrow().is_some())
}

/// What the menu needs to know.
pub struct View {
    pub config: Config,
    pub active: Active,
    pub counting_down: bool,
    /// Label and seconds.
    pub countdowns: Vec<(String, u32)>,
    pub can_exit: bool,
}

/// `folder` is the PowerToys settings folder, if it should be used.
///
/// The app always starts in Off, whatever was active before. Only an explicit command line
/// option turns keep awake on.
pub fn start(cli: &Cli, bound_pid: u32, folder: Option<&Path>) {
    let mut config = Config::load();
    let mut values = Values::default();
    let mut settings = None;
    let mut starting = false;
    if let Some((loaded, from_file)) = folder.and_then(Settings::load) {
        settings = Some(loaded);
        values = from_file;
        config.allow_display_off_while_locked = values.allow_display_off_while_locked;
    } else {
        starting = folder.is_some();
        values.allow_display_off_while_locked = config.allow_display_off_while_locked;
    }
    let was_on = values.mode != Mode::Passive;
    values.mode = Mode::Passive;

    APP.set(Some(App {
        values: values.clone(),
        settings,
        starting,
        config,
        active: Active::Off,
        screen_off: None,
        screen_failed: false,
        deadline: None,
        exit_when_done: false,
        bound_pid,
        locked: is_locked(),
        reload_retries: 0,
        hovered_at: 0,
        schedule_from: now_ft(),
    }));
    if folder.is_some() {
        apply(values, Active::Off, None, true);
        if was_on {
            // So that the PowerToys settings page shows Off as well.
            save();
        }
        if starting {
            // Probably caught mid-write: try again in a moment.
            unsafe { SetTimer(main_hwnd(), TIMER_RELOAD, RELOAD_RETRY_MS, null()) };
        }
        return;
    }

    // Like Awake, a bound process takes priority over a time limit.
    let end = match cli.expire_at {
        _ if bound_pid != 0 => End::Never,
        Some(end) => End::At(end),
        None if cli.time_limit > 0 => End::Secs(cli.time_limit),
        None if cli.display_on => End::Never,
        None => {
            apply(values, Active::Off, None, true);
            return;
        }
    };
    let ends = !matches!(end, End::Never);
    let active = if cli.display_on { Active::KeepOn } else { Active::Plain };
    engage(active, cli.display_on, None, end);
    with(|a| a.exit_when_done = ends);
}

/// Turns on keep awake.
fn engage(active: Active, keep_on: bool, screen_off: Option<u32>, end: End) {
    let mut values = with(|a| {
        a.exit_when_done = false;
        a.values.clone()
    });
    values.keep_display_on = keep_on;
    match end {
        End::Never => values.mode = Mode::Indefinite,
        End::Secs(secs) => {
            values.mode = Mode::Timed;
            values.set_interval_secs(secs);
        }
        End::At(ft) => {
            values.mode = Mode::Expirable;
            // The settings file stores whole seconds.
            values.expires = Some(ft / FT_SEC * FT_SEC);
        }
    }
    apply(values, active, screen_off, true);
    if let End::Secs(secs) = end {
        // The settings only hold whole minutes; this makes the running timer exact.
        with(|a| a.deadline = Some(Deadline::Tick(ticks() + u64::from(secs) * 1000)));
        arm_timers();
        refresh_tray();
    }
    save();
}

fn turn_off() {
    let mut values = with(|a| {
        a.exit_when_done = false;
        a.values.clone()
    });
    values.mode = Mode::Passive;
    apply(values, Active::Off, None, true);
    save();
}

/// Keep the screens on, and the temporary timeout, for a screen setting.
fn resolve(screen: Screen, secs: u32) -> (bool, Option<u32>) {
    (screen == Screen::On, (screen == Screen::Quick).then_some(secs))
}

/// Switches to a mode picked by the user.
pub fn choose(choice: Choice) {
    let config = with(|a| a.config.clone());
    let quick = config.screen_off_secs;
    let now = now_ft();
    match choice {
        Choice::Off => {
            // Also skips the rest of today's run of the daily schedule.
            with(|a| a.schedule_from = now);
            turn_off();
        }
        Choice::Quick => engage(Active::Quick, false, Some(quick), End::Never),
        Choice::KeepOn => engage(Active::KeepOn, true, None, End::Never),
        Choice::Preset(index) => {
            let Some(preset) = config.presets.get(index) else { return };
            let (keep_on, off) = resolve(preset.screen, preset.screen_off_secs);
            let end = match preset.timer {
                Timer::None => End::Never,
                Timer::Minutes(minutes) => End::Secs(minutes.saturating_mul(60)),
                Timer::Until(end) => End::At(end.next(now)),
            };
            engage(Active::Preset(preset.name.clone()), keep_on, off, end);
        }
        Choice::Countdown(secs) => {
            let (active, keep_on, off) =
                with(|a| (a.active.clone(), a.values.keep_display_on, a.screen_off));
            let (active, keep_on, off) = match active {
                Active::Off => (Active::Quick, false, Some(quick)),
                // It no longer ends at the set time, so name it after its screen setting.
                Active::Until if keep_on => (Active::KeepOn, keep_on, off),
                Active::Until if off.is_some() => (Active::Quick, keep_on, off),
                Active::Until => (Active::Plain, keep_on, off),
                other => (other, keep_on, off),
            };
            engage(active, keep_on, off, End::Secs(secs));
        }
        Choice::Until => {
            let (keep_on, off) = resolve(config.until.screen, quick);
            engage(Active::Until, keep_on, off, End::At(config.until.end.next(now)));
        }
    }
    let (failed, screen_off) = with(|a| (std::mem::take(&mut a.screen_failed), a.screen_off));
    if failed {
        let text = if screen_off.is_some() {
            "Windows didn't allow changing the screen timeout, so the screens may not turn off \
             quickly. The PC is still being kept awake."
        } else {
            "Windows didn't allow putting your normal screen timeout back. The app will try \
             again the next time you change modes or start it."
        };
        message(main_hwnd(), text, MB_ICONWARNING);
    }
}

/// Switches to new values. Keeps a running timer going unless `restart` is set or the new
/// values change when it should end.
fn apply(mut values: Values, active: Active, screen_off: Option<u32>, restart: bool) {
    let moved = with(|a| {
        // Like Awake, an end time in the past is moved to five minutes from now.
        let expired = a.settings.is_some()
            && values.mode == Mode::Expirable
            && values.expires.is_none_or(|end| end <= now_ft());
        if expired {
            values.expires = Some(now_ft() / FT_SEC * FT_SEC + 300 * FT_SEC);
        }
        let same_timer = !restart
            && a.deadline.is_some()
            && a.values.mode == values.mode
            && a.values.interval_secs() == values.interval_secs()
            && a.values.expires == values.expires;
        if !same_timer {
            a.deadline = match values.mode {
                Mode::Timed => Some(Deadline::Tick(ticks() + values.interval_secs() * 1000)),
                Mode::Expirable => values.expires.map(Deadline::Clock),
                Mode::Passive | Mode::Indefinite => None,
            };
        }
        a.values = values;
        a.active = active;
        a.screen_off = screen_off;
        expired
    });
    keep_awake();
    if moved {
        save();
    }
    arm_timers();
    refresh_tray();
}

/// Updates the PowerToys file, if we're using it.
fn save() {
    with(|a| {
        if let Some(settings) = &mut a.settings {
            // If this fails, the change still applies until the app exits.
            let _ = settings.save(&a.values);
        }
    });
}

/// Sets the timers for the end of the mode and the next start of the daily schedule.
fn arm_timers() {
    let now = now_ft();
    let (deadline, schedule) = with(|a| {
        let until = a.config.until;
        let waiting = until.repeat && a.values.mode == Mode::Passive;
        (
            a.deadline.map(Deadline::remaining_ms),
            waiting.then(|| (until.start.next(now) - now).div_ceil(FT_SEC / 1000)),
        )
    });
    let hwnd = main_hwnd();
    for (id, wait) in [(TIMER_DEADLINE, deadline), (TIMER_SCHEDULE, schedule)] {
        unsafe {
            match wait {
                // Also used when there's no time left, so modes always end in `check_timers`.
                Some(ms) => SetTimer(hwnd, id, ms.min(MAX_WAIT_MS) as u32, null()),
                None => KillTimer(hwnd, id) as usize,
            };
        }
    }
}

/// Ends the mode if its time is up, and starts the daily schedule if it's due.
pub fn check_timers() {
    if with(|a| a.deadline.map(Deadline::remaining_ms)) == Some(0) {
        if with(|a| a.exit_when_done) {
            unsafe { DestroyWindow(main_hwnd()) };
            return;
        }
        turn_off();
    }
    let now = now_ft();
    let due = with(|a| -> Option<(Screen, u32, u64)> {
        let until = a.config.until;
        // After the clock was set back, this could otherwise block the schedule for a long time.
        a.schedule_from = a.schedule_from.min(now + 1);
        // A mode the user turned on keeps going; the schedule takes over once it ends.
        if !until.repeat || a.values.mode != Mode::Passive {
            return None;
        }
        let (start, end) = daily_window(now, until.start, until.end)?;
        if start < a.schedule_from {
            return None;
        }
        a.schedule_from = start + 1;
        Some((until.screen, a.config.screen_off_secs, end))
    });
    if let Some((screen, secs, end)) = due {
        let (keep_on, off) = resolve(screen, secs);
        engage(Active::Until, keep_on, off, End::At(end));
    } else {
        arm_timers();
    }
}

/// The PC woke up, the clock changed, or the power source or plan did.
pub fn reapply() {
    keep_awake();
    check_timers();
}

pub fn set_locked(locked: bool) {
    with(|a| a.locked = locked);
    keep_awake();
}

/// Takes over changes from the settings window. Returns false if they couldn't be saved to
/// disk; they still apply until the app exits.
pub fn set_config(config: Config) -> bool {
    let saved = config.save().is_ok();
    let (until_changed, daily_run) = with(|a| {
        let old = a.config.until;
        let changed = old != config.until;
        let daily_run = old.repeat
            && config.until.repeat
            && daily_window(now_ft(), old.start, old.end).is_some();
        if changed && config.until.repeat {
            // Start right away if it's already within the new hours.
            a.schedule_from = 0;
        }
        a.values.allow_display_off_while_locked = config.allow_display_off_while_locked;
        // Use a new screen timeout right away.
        if a.screen_off.is_some() {
            let secs = match &a.active {
                Active::Quick | Active::Until => Some(config.screen_off_secs),
                Active::Preset(name) => config
                    .presets
                    .iter()
                    .find(|p| p.name == *name && p.screen == Screen::Quick)
                    .map(|p| p.screen_off_secs),
                _ => None,
            };
            a.screen_off = secs.or(a.screen_off);
        }
        a.config = config;
        (changed && a.active == Active::Until, daily_run)
    });
    keep_awake();
    save();
    if until_changed && daily_run {
        // The schedule check below turns it on again if it's still within the new hours.
        turn_off();
    } else if until_changed {
        choose(Choice::Until);
    }
    check_timers();
    refresh_tray();
    saved
}

pub fn config() -> Config {
    with(|a| a.config.clone())
}

/// Whether PowerToys starts and stops this app.
pub fn run_by_powertoys() -> bool {
    with(|a| (a.settings.is_some() || a.starting) && a.bound_pid != 0)
}

/// Something changed in the PowerToys settings folder.
pub fn settings_changed() {
    with(|a| a.reload_retries = 0);
    unsafe { SetTimer(main_hwnd(), TIMER_RELOAD, RELOAD_DELAY_MS, null()) };
}

pub fn reload() {
    let hwnd = main_hwnd();
    unsafe { KillTimer(hwnd, TIMER_RELOAD) };
    let Some(folder) = Settings::folder() else { return };
    let Some((settings, mut values)) = Settings::load(&folder) else {
        let retry = with(|a| {
            a.reload_retries += 1;
            a.reload_retries <= MAX_RELOAD_RETRIES
        });
        if retry {
            unsafe { SetTimer(hwnd, TIMER_RELOAD, RELOAD_RETRY_MS, null()) };
        }
        return;
    };
    let (change, reset) = with(|a| {
        a.settings = Some(settings);
        let mut reset = false;
        if std::mem::take(&mut a.starting) && values.mode != Mode::Passive {
            // Left over from the last time.
            values.mode = Mode::Passive;
            reset = true;
        }
        // Our own saves land here too.
        if a.values == values {
            return (None, reset);
        }
        a.config.allow_display_off_while_locked = values.allow_display_off_while_locked;
        a.exit_when_done = false;
        let same_mode =
            a.values.mode == values.mode && a.values.keep_display_on == values.keep_display_on;
        let (active, screen_off) = if values.mode == Mode::Passive {
            if a.values.mode != Mode::Passive {
                // Turned off in PowerToys, which counts like turning it off in the menu.
                a.schedule_from = now_ft();
            }
            (Active::Off, None)
        } else if same_mode {
            (a.active.clone(), a.screen_off)
        } else if values.keep_display_on {
            (Active::KeepOn, None)
        } else {
            (Active::Plain, None)
        };
        (Some((values, active, screen_off)), reset)
    });
    if let Some((values, active, screen_off)) = change {
        apply(values, active, screen_off, false);
    }
    if reset {
        save();
    }
}

/// The mouse is over the tray icon: keep the remaining time up to date while it might be
/// showing. The rest of the time, the app doesn't need to wake up every second.
pub fn hovered() {
    let counting = with(|a| {
        a.hovered_at = ticks();
        a.deadline.is_some()
    });
    if counting {
        unsafe { SetTimer(main_hwnd(), TIMER_TOOLTIP, 1000, null()) };
        refresh_tray();
    }
}

pub fn update_tooltip() {
    let done =
        with(|a| a.deadline.is_none() || ticks().saturating_sub(a.hovered_at) > HOVER_MS);
    if done {
        unsafe { KillTimer(main_hwnd(), TIMER_TOOLTIP) };
    }
    refresh_tray();
}

pub fn refresh_tray() {
    let (awake, tooltip) = with(|a| (a.values.mode != Mode::Passive, a.tooltip()));
    tray::show(main_hwnd(), awake, &tooltip);
}

pub fn view() -> View {
    with(|a| View {
        config: a.config.clone(),
        active: a.active.clone(),
        counting_down: a.values.mode == Mode::Timed,
        // Custom times set in PowerToys win over our own.
        countdowns: if a.values.tray_times.is_empty() {
            let secs = a.config.countdowns.iter().map(|minutes| minutes * 60);
            secs.map(|secs| (crate::config::fmt_secs(secs), secs)).collect()
        } else {
            a.values.tray_times.clone()
        },
        // When PowerToys started us, it's the one that turns us off.
        can_exit: a.bound_pid == 0 || (a.settings.is_none() && !a.starting),
    })
}

/// Back to normal Windows behavior. Called when the app exits or Windows shuts down.
pub fn release() {
    with(|a| {
        // Off, so that a late message can't turn anything back on.
        a.values.mode = Mode::Passive;
        a.deadline = None;
        a.config.until.repeat = false;
    });
    keep_awake();
}

/// Tells Windows what to keep on. The flags belong to this thread and last until they're
/// changed or the app exits.
fn keep_awake() {
    let screen_off = with(|a| {
        let flags = execution_flags(&a.values, a.locked);
        if unsafe { SetThreadExecutionState(flags) } == 0 {
            a.values.mode = Mode::Passive;
            a.deadline = None;
        }
        if a.values.mode == Mode::Passive {
            a.active = Active::Off;
            a.screen_off = None;
        }
        a.screen_off
    });
    // Outside `with`, because Windows announces power plan changes to all windows.
    let failed = !screen::set(screen_off);
    with(|a| a.screen_failed = failed);
}

impl App {
    fn tooltip(&self) -> String {
        let config = &self.config;
        let mode = match &self.active {
            Active::Off if config.until.repeat => {
                format!("Off, turns on daily at {}", config.until.start.show())
            }
            Active::Off => "Off".to_string(),
            Active::Quick => "Awake, screens off quickly".to_string(),
            Active::KeepOn => "Awake, screens kept on".to_string(),
            Active::Preset(name) => format!("Awake: {}", shorten(name, 40)),
            Active::Until | Active::Plain => "Awake".to_string(),
        };
        let mut text = format!("Rusty Caffeine\n{mode}");
        if let Some(deadline) = self.deadline {
            if let Some(end) = self.values.expires.filter(|_| self.values.mode == Mode::Expirable) {
                text += &format!("\nUntil {}", time::fmt_until(end));
            }
            text += &format!("\n{} remaining", time::fmt_remaining(deadline.remaining_ms()));
        }
        if self.settings.is_none() && self.bound_pid != 0 {
            text += &format!("\nPID: {}", self.bound_pid);
        }
        text
    }
}

/// Windows cuts tooltips off at 127 characters; this saves room for the time.
fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    text.chars().take(max - 1).chain(['…']).collect()
}

fn execution_flags(values: &Values, locked: bool) -> u32 {
    if values.mode == Mode::Passive {
        return ES_CONTINUOUS;
    }
    let display = values.keep_display_on && !(locked && values.allow_display_off_while_locked);
    ES_CONTINUOUS | ES_SYSTEM_REQUIRED | if display { ES_DISPLAY_REQUIRED } else { 0 }
}

/// Whether the workstation is locked right now. Later changes arrive as messages.
fn is_locked() -> bool {
    const WTS_CURRENT_SESSION: u32 = u32::MAX;
    const WTS_SESSION_INFO_EX: i32 = 25;
    // WTSINFOEXW: level (4 bytes), padding (4), session ID (4), state (4), then the flags.
    const FLAGS_OFFSET: usize = 16;
    const WTS_SESSIONSTATE_LOCK: i32 = 0;
    let mut data: *mut u8 = std::ptr::null_mut();
    let mut len = 0;
    unsafe {
        if WTSQuerySessionInformationW(
            0,
            WTS_CURRENT_SESSION,
            WTS_SESSION_INFO_EX,
            &mut data,
            &mut len,
        ) == 0
        {
            return false;
        }
        let locked = len as usize >= FLAGS_OFFSET + 4
            && data.add(FLAGS_OFFSET).cast::<i32>().read_unaligned() == WTS_SESSIONSTATE_LOCK;
        WTSFreeMemory(data.cast());
        locked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_match_awake() {
        let mut v = Values::default();
        assert_eq!(execution_flags(&v, false), 0x8000_0000);
        v.mode = Mode::Indefinite;
        // (screen on, locked, allow off while locked) -> flags
        for (screen, locked, allow, expected) in [
            (false, false, true, 0x8000_0001_u32),
            (false, true, false, 0x8000_0001),
            (true, false, false, 0x8000_0003),
            (true, false, true, 0x8000_0003),
            (true, true, false, 0x8000_0003),
            (true, true, true, 0x8000_0001),
        ] {
            v.keep_display_on = screen;
            v.allow_display_off_while_locked = allow;
            assert_eq!(execution_flags(&v, locked), expected, "{screen} {locked} {allow}");
        }
    }

    #[test]
    fn screen_settings() {
        assert_eq!(resolve(Screen::Quick, 60), (false, Some(60)));
        assert_eq!(resolve(Screen::On, 60), (true, None));
        assert_eq!(resolve(Screen::Normal, 60), (false, None));
    }

    #[test]
    fn deadlines_count_down() {
        let timed = Deadline::Tick(ticks() + 60_000).remaining_ms();
        assert!((59_000..=60_000).contains(&timed), "{timed}");
        let clock = Deadline::Clock(now_ft() + 60 * FT_SEC).remaining_ms();
        assert!((59_000..=60_000).contains(&clock), "{clock}");
        assert_eq!(Deadline::Clock(0).remaining_ms(), 0);
    }

    #[test]
    fn long_names_are_shortened() {
        assert_eq!(shorten("Game install", 40), "Game install");
        assert_eq!(shorten("abcdef", 4), "abc…");
    }
}
