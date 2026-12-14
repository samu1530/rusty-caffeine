//! App state: the active mode, its timer, the daily schedule and waking the PC.
//!
//! Everything here runs on the UI thread. `with` must never wrap a call that can dispatch
//! window messages (the tray icon, menus, message boxes, destroying a window), or the state
//! would be borrowed twice.

use crate::cli::Cli;
use crate::config::{fmt_secs, Config, When};
use crate::ffi::*;
use crate::settings::{Mode, Settings, Values};
use crate::time::{self, daily_window, now_ft, ticks, FT_SEC};
use crate::{main_hwnd, message, screen, tray, wake, window};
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

/// Lengths in the "Keep awake for" menu after the one from the settings, in seconds.
const COUNTDOWNS: [u32; 3] = [30 * 60, 60 * 60, 2 * 60 * 60];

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

/// What turned keep awake on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Active {
    Off,
    /// The menu, the tray icon or the settings window. The screens follow the settings.
    User,
    /// The daily schedule. The screens follow the settings.
    Schedule,
    /// The time after waking the PC. The screens follow Windows, as nobody may be there.
    Wake,
    /// PowerToys or the command line, which also decide about the screens.
    Outside,
}

/// What the user picked.
pub enum Choice {
    Off,
    On,
    /// Seconds
    For(u32),
    /// The end chosen in the settings.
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
    /// The same for waking the PC.
    wake_from: u64,
    /// The app is closing, so nothing may turn on anymore.
    released: bool,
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
    pub mode: Mode,
    /// Whether the user started the mode, rather than the schedule or PowerToys.
    pub by_user: bool,
    /// Length of the running countdown in seconds, or 0.
    pub running: u64,
    /// Label and seconds. The first one is from the settings.
    pub countdowns: Vec<(String, u32)>,
    /// When "Keep awake until" would end.
    pub until: String,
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
        wake_from: now_ft(),
        released: false,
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
    engage(Active::Outside, cli.display_on, None, end);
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

/// Turns on keep awake with the screens as chosen in the settings.
fn engage_with_settings(active: Active, end: End) {
    let (keep_on, screen_off) = with(|a| a.config.screens());
    engage(active, keep_on, screen_off, end);
}

/// Does what the user picked.
pub fn choose(choice: Choice) {
    if with(|a| a.released) {
        return;
    }
    let now = now_ft();
    match choice {
        Choice::Off => {
            // Also skips the rest of today's run of the daily schedule.
            with(|a| (a.schedule_from, a.wake_from) = (now, now));
            turn_off();
        }
        Choice::On => engage_with_settings(Active::User, End::Never),
        Choice::For(secs) => engage_with_settings(Active::User, End::Secs(secs)),
        Choice::Until => {
            let end = with(|a| a.config.until_end(now));
            engage_with_settings(Active::User, End::At(end));
        }
    }
    warn_about_screens();
}

/// A click on the tray icon.
pub fn toggle() {
    let off = with(|a| a.values.mode == Mode::Passive);
    choose(if off { Choice::On } else { Choice::Off });
}

/// Tells the user if the screen timeout couldn't be changed the last time.
fn warn_about_screens() {
    let (failed, screen_off) = with(|a| (std::mem::take(&mut a.screen_failed), a.screen_off));
    if failed {
        let text = if screen_off.is_some() {
            "Windows didn't allow changing the screen timeout, so the screens may not turn off \
             when they should. The PC is still being kept awake."
        } else {
            "Windows didn't allow putting your normal screen timeout back. The app will try \
             again the next time you turn keep awake on or off, or start the app."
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

/// Sets the timers for the end of the mode, the next start of the daily schedule and the next
/// time to wake the PC.
fn arm_timers() {
    let now = now_ft();
    let (deadline, next_start, next_wake) = with(|a| {
        let schedule = a.config.schedule;
        let waiting = schedule.repeat && a.values.mode == Mode::Passive;
        let next_start = waiting.then(|| schedule.start.next(now));
        (a.deadline.map(Deadline::remaining_ms), next_start, a.config.wake.next(now))
    });
    wake::set(next_wake);
    // Waking counts in every mode: once its time has passed, the one after that has to be set.
    let schedule = next_start
        .into_iter()
        .chain(next_wake)
        .min()
        .map(|at| at.saturating_sub(now).div_ceil(FT_SEC / 1000));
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

/// Ends the mode if its time is up, and turns keep awake on if the daily schedule is due or
/// the PC was just woken.
pub fn check_timers() {
    if with(|a| a.deadline.map(Deadline::remaining_ms)) == Some(0) {
        if with(|a| a.exit_when_done) {
            unsafe { DestroyWindow(main_hwnd()) };
            return;
        }
        turn_off();
    }
    let now = now_ft();
    let due = with(|a| -> Option<(Active, u64)> {
        let schedule = a.config.schedule;
        // After the clock was set back, these could otherwise block both for a long time.
        a.schedule_from = a.schedule_from.min(now + 1);
        a.wake_from = a.wake_from.min(now + 1);
        // If the user turned keep awake on, the schedule takes over once that ends.
        if a.values.mode != Mode::Passive {
            return None;
        }
        let hours = daily_window(now, schedule.start, schedule.end)
            .filter(|&(start, _)| schedule.repeat && start >= a.schedule_from);
        if let Some((start, end)) = hours {
            a.schedule_from = start + 1;
            return Some((Active::Schedule, end));
        }
        let (start, end) =
            a.config.wake.window(now).filter(|&(start, _)| start >= a.wake_from)?;
        a.wake_from = start + 1;
        Some((Active::Wake, end))
    });
    match due {
        Some((Active::Wake, end)) => engage(Active::Wake, false, None, End::At(end)),
        Some((active, end)) => engage_with_settings(active, End::At(end)),
        None => arm_timers(),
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

/// Takes over changes made in the settings window.
pub fn reload_config() {
    // If the file can't be read right now, the current settings are better than the defaults.
    let Some(config) = Config::read() else { return };
    let now = now_ft();
    let change = with(|a| {
        if a.released || a.config == config {
            return None;
        }
        let changed = a.config.schedule != config.schedule;
        if changed && config.schedule.repeat {
            // Start right away if it's already within the new hours.
            a.schedule_from = 0;
        }
        // A timer that's running follows the settings it was started with.
        let old = u64::from(a.config.custom_minutes) * 60;
        let moved = match a.values.mode {
            _ if a.active != Active::User => None,
            Mode::Timed => (config.custom_minutes != a.config.custom_minutes
                && a.values.interval_secs() == old)
                .then_some(End::Secs(config.custom_minutes * 60)),
            Mode::Expirable => {
                let end = config.until_end(now);
                let same = (config.until, config.until_day) == (a.config.until, a.config.until_day)
                    || a.values.expires == Some(end);
                (!same).then_some(End::At(end))
            }
            Mode::Passive | Mode::Indefinite => None,
        };
        let woken = a.active == Active::Wake;
        let wake_changed = a.config.wake != config.wake;
        if wake_changed {
            // New times count from now on, but a new length also applies to the current run.
            a.wake_from = if woken { 0 } else { now };
        }
        a.values.allow_display_off_while_locked = config.allow_display_off_while_locked;
        if matches!(a.active, Active::User | Active::Schedule) {
            (a.values.keep_display_on, a.screen_off) = config.screens();
        }
        a.config = config;
        let rerun = (changed && a.active == Active::Schedule) || (wake_changed && woken);
        Some((rerun, moved))
    });
    let Some((rerun, moved)) = change else { return };
    keep_awake();
    save();
    if rerun {
        // The check below turns it on again if it should still be on.
        turn_off();
    }
    if let Some(end) = moved {
        engage_with_settings(Active::User, end);
    }
    check_timers();
    refresh_tray();
    warn_about_screens();
}

/// Makes the settings file ready for the settings window. Returns whether PowerToys starts
/// and stops this app.
pub fn prepare_settings() -> bool {
    let (current, shared, powertoys) = with(|a| {
        let shared = a.settings.is_some();
        (a.config.clone(), shared, (shared || a.starting) && a.bound_pid != 0)
    });
    let allow = current.allow_display_off_while_locked;
    match Config::read() {
        // One setting is shared with PowerToys, and may have been changed there.
        Some(file) if shared && file.allow_display_off_while_locked != allow => {
            let _ = Config { allow_display_off_while_locked: allow, ..file }.save();
        }
        Some(_) => {}
        None => {
            let _ = current.save();
        }
    }
    // The file may also have been edited by hand.
    reload_config();
    powertoys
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
                (a.schedule_from, a.wake_from) = (now_ft(), now_ft());
            }
            (Active::Off, None)
        } else if same_mode {
            (a.active, a.screen_off)
        } else {
            (Active::Outside, None)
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
    let now = now_ft();
    with(|a| {
        // Custom times set in PowerToys win over our own.
        let times = if a.values.tray_times.is_empty() {
            COUNTDOWNS.map(|secs| (fmt_secs(secs), secs)).to_vec()
        } else {
            a.values.tray_times.clone()
        };
        let chosen = a.config.custom_minutes * 60;
        let mut countdowns = vec![(format!("{} (set in Settings)", fmt_secs(chosen)), chosen)];
        countdowns.extend(times.into_iter().filter(|&(_, secs)| secs != chosen));
        let end = a.config.until_end(now);
        View {
            mode: a.values.mode,
            by_user: a.active == Active::User,
            running: if a.values.mode == Mode::Timed { a.values.interval_secs() } else { 0 },
            countdowns,
            until: format!("{}, {}", time::fmt_day(end, now, false), time::fmt_at(end)),
            // When PowerToys started us, it's the one that turns us off.
            can_exit: a.bound_pid == 0 || (a.settings.is_none() && !a.starting),
        }
    })
}

/// Back to normal Windows behavior. Called when the app exits or Windows shuts down.
pub fn release() {
    window::close();
    with(|a| {
        a.released = true;
        // Off, so that a late message can't turn anything back on.
        a.values.mode = Mode::Passive;
        a.deadline = None;
        a.config.schedule.repeat = false;
        a.config.wake.when = When::Never;
    });
    wake::set(None);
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
        let schedule = self.config.schedule;
        let mode = match self.screen_off {
            _ if self.values.mode == Mode::Passive && schedule.repeat => {
                format!("Off, turns on daily at {}", schedule.start.show())
            }
            _ if self.values.mode == Mode::Passive => "Off".to_string(),
            _ if self.values.keep_display_on => "Awake, screens stay on".to_string(),
            Some(secs) => format!("Awake, screens off after {}", fmt_secs(secs)),
            None => "Awake".to_string(),
        };
        let mut text = format!("Rusty Caffeine\n{mode}");
        let now = now_ft();
        let next_wake = self.config.wake.next(now);
        if let Some(at) = next_wake.filter(|_| self.values.mode == Mode::Passive) {
            text += &format!("\nWakes the PC at {}", time::fmt_at(at));
        }
        if let Some(deadline) = self.deadline {
            if let Some(end) = self.values.expires.filter(|_| self.values.mode == Mode::Expirable) {
                let day = time::fmt_day(end, now, false);
                text += &format!("\nUntil {day}, {}", time::fmt_at(end));
            }
            text += &format!("\n{} remaining", time::fmt_remaining(deadline.remaining_ms()));
        }
        if self.settings.is_none() && self.bound_pid != 0 {
            text += &format!("\nPID: {}", self.bound_pid);
        }
        text
    }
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
    fn deadlines_count_down() {
        let timed = Deadline::Tick(ticks() + 60_000).remaining_ms();
        assert!((59_000..=60_000).contains(&timed), "{timed}");
        let clock = Deadline::Clock(now_ft() + 60 * FT_SEC).remaining_ms();
        assert!((59_000..=60_000).contains(&clock), "{clock}");
        assert_eq!(Deadline::Clock(0).remaining_ms(), 0);
    }
}
