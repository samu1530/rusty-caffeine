//! Rusty Caffeine: a replacement for PowerToys Awake, written in Rust.

#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod autostart;
mod cli;
mod config;
mod ffi;
mod menu;
mod screen;
mod settings;
mod system;
mod time;
mod tray;
mod wake;
mod window;

use cli::{Cli, Command};
use ffi::*;
use settings::Settings;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};

/// From the tray icon.
pub const WM_TRAY: u32 = WM_APP + 1;
/// PowerToys turned Awake off, or the process we're bound to ended.
pub const WM_EXIT_REQUESTED: u32 = WM_APP + 2;
/// Something changed in the settings folder.
pub const WM_SETTINGS_CHANGED: u32 = WM_APP + 3;

/// From the settings window: the settings file changed.
pub const WM_CONFIG_CHANGED: u32 = WM_APP + 4;
/// The hidden main window's class, which is how the settings window finds it.
pub const MAIN_CLASS: &str = "RustyCaffeineMain";

/// The other timers belong to `app`.
pub const TIMER_TRAY_RETRY: usize = 10;

/// The hidden main window. Atomic because other threads post messages to it.
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
/// Broadcast by Explorer when the taskbar is created again.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// The second click of a double-click doesn't count, or it would undo the first.
static SKIP_CLICK: AtomicBool = AtomicBool::new(false);

/// GUID_ACTIVE_POWERSCHEME: tells us when the user switches power plans.
const ACTIVE_POWER_PLAN: GUID =
    GUID(0x31f9f286, 0x5084, 0x42fe, [0xb7, 0x20, 0x2b, 0x02, 0x64, 0x99, 0x37, 0x63]);

pub fn main_hwnd() -> HWND {
    MAIN_HWND.load(Ordering::Relaxed)
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Reads a UTF-16 buffer up to its first NUL.
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn main() {
    let args: Vec<String> =
        std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let has_console = system::attach_console();
    let code = match cli::parse(&args) {
        Ok(Command::Run(cli)) => match run(&cli) {
            Ok(code) => code,
            Err(error) => {
                system::print(&format!("{error}\r\n"));
                if args.is_empty() && !has_console {
                    // Started by double-clicking: without this, nothing would seem to happen.
                    message(0, error, MB_ICONINFORMATION);
                }
                1
            }
        },
        Ok(Command::Settings { page, powertoys }) => window::run(page, powertoys),
        Ok(Command::Help) => {
            system::print(&cli::HELP.replace('\n', "\r\n"));
            0
        }
        Ok(Command::Version) => {
            system::print(concat!(env!("CARGO_PKG_VERSION"), "\r\n"));
            0
        }
        Err(error) => {
            let help = cli::HELP.replace('\n', "\r\n");
            system::print(&format!("{error}\r\n\r\n{help}"));
            1
        }
    };
    std::process::exit(code);
}

/// Shows a message box. `flags` is one of the MB_ICON constants.
pub fn message(owner: HWND, text: &str, flags: u32) {
    let (text, title) = (wide(text), wide("Rusty Caffeine"));
    unsafe { MessageBoxW(owner, text.as_ptr(), title.as_ptr(), flags) };
}

/// Runs until the app is closed. Returns the exit code.
fn run(cli: &Cli) -> Result<i32, &'static str> {
    if system::disabled_by_policy() {
        return Err("Awake is turned off by a group policy on this PC.");
    }
    if !system::claim_single_instance() {
        return Err("Awake is already running. Turn it off in PowerToys or exit it first.");
    }
    // Only now is it certain that no other copy is using the short screen timeout.
    screen::recover();

    // Like Awake, --use-pt-config ignores every other option except --pid.
    let bound_pid = if cli.pid != 0 {
        u32::try_from(cli.pid).map_err(|_| "The process ID must be a positive number.")?
    } else if cli.use_parent_pid && !cli.use_config {
        system::parent_pid().ok_or("Could not find the process that started this one.")?
    } else {
        0
    };
    if bound_pid == std::process::id() {
        return Err("The process ID is this app's own.");
    }
    if !cli.use_config && bound_pid == 0 && cli.expire_at.is_some_and(|end| end <= time::now_ft()) {
        return Err("The end time is in the past.");
    }

    let hwnd = create_window();
    if hwnd == 0 {
        return Err("Could not create the app's window.");
    }
    MAIN_HWND.store(hwnd, Ordering::Relaxed);
    system::watch_exit_event();
    if bound_pid != 0 && !system::watch_process(bound_pid) {
        return Err("There is no process with that ID.");
    }

    let folder = if cli.use_config { Settings::folder() } else { None };
    app::start(cli, bound_pid, folder.as_deref());
    if let Some(folder) = &folder {
        // The folder has to exist to be watched.
        let _ = std::fs::create_dir_all(folder);
        system::watch_folder(folder);
    }

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(msg.wParam as i32)
}

/// A hidden top-level window: message-only windows don't get power or taskbar broadcasts.
fn create_window() -> HWND {
    let (class, title) = (wide(MAIN_CLASS), wide("Rusty Caffeine"));
    unsafe {
        let instance = GetModuleHandleW(null());
        let info = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: main_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: 0,
            hCursor: 0,
            hbrBackground: 0,
            lpszMenuName: null(),
            lpszClassName: class.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&info);
        let (class, title) = (class.as_ptr(), title.as_ptr());
        let hwnd = CreateWindowExW(0, class, title, 0, 0, 0, 0, 0, 0, 0, instance, null());
        if hwnd != 0 {
            let id = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
            TASKBAR_CREATED.store(id, Ordering::Relaxed);
            // As admin, Windows would otherwise drop these messages from the non-admin Explorer.
            ChangeWindowMessageFilterEx(hwnd, id, MSGFLT_ALLOW, null_mut());
            ChangeWindowMessageFilterEx(hwnd, WM_TRAY, MSGFLT_ALLOW, null_mut());
            WTSRegisterSessionNotification(hwnd, 0);
            RegisterPowerSettingNotification(hwnd, &ACTIVE_POWER_PLAN, 0);
        }
        hwnd
    }
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    // Messages can arrive earlier, for example while a startup error is being shown.
    if !app::is_started() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    match msg {
        WM_TRAY => {
            match l as u32 {
                WM_LBUTTONDBLCLK => SKIP_CLICK.store(true, Ordering::Relaxed),
                WM_LBUTTONUP => {
                    if !SKIP_CLICK.swap(false, Ordering::Relaxed) {
                        app::toggle();
                    }
                }
                WM_RBUTTONUP => menu::show(hwnd),
                WM_MOUSEMOVE => app::hovered(),
                _ => {}
            }
            0
        }
        WM_TIMER => {
            match w {
                app::TIMER_DEADLINE | app::TIMER_SCHEDULE => app::check_timers(),
                app::TIMER_RELOAD => app::reload(),
                app::TIMER_TOOLTIP => app::update_tooltip(),
                TIMER_TRAY_RETRY => {
                    KillTimer(hwnd, TIMER_TRAY_RETRY);
                    app::refresh_tray();
                }
                _ => {}
            }
            0
        }
        WM_SETTINGS_CHANGED => {
            app::settings_changed();
            0
        }
        WM_CONFIG_CHANGED => {
            app::reload_config();
            0
        }
        WM_EXIT_REQUESTED => {
            DestroyWindow(hwnd);
            0
        }
        WM_POWERBROADCAST => {
            if matches!(
                w,
                PBT_APMRESUMEAUTOMATIC
                    | PBT_APMRESUMESUSPEND
                    | PBT_APMPOWERSTATUSCHANGE
                    | PBT_POWERSETTINGCHANGE
            ) {
                app::reapply();
            }
            1
        }
        WM_TIMECHANGE => {
            app::reapply();
            0
        }
        WM_WTSSESSION_CHANGE => {
            match w {
                WTS_SESSION_LOCK => app::set_locked(true),
                WTS_SESSION_UNLOCK => app::set_locked(false),
                _ => {}
            }
            0
        }
        WM_ENDSESSION => {
            if w != 0 {
                // Windows is shutting down and may end the app without WM_DESTROY.
                app::release();
            }
            0
        }
        WM_DESTROY => {
            app::release();
            tray::remove(hwnd);
            PostQuitMessage(0);
            0
        }
        _ if msg == TASKBAR_CREATED.load(Ordering::Relaxed) && msg != 0 => {
            tray::forget();
            app::refresh_tray();
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
