//! The settings window, in the style of Windows 11's own settings.
//!
//! It runs as a second process of this exe, so the tray app stays small: everything the
//! window needs is gone from memory once it's closed. The layout is in assets/settings.xaml.
//!
//! Changes are saved right away. The tray app is told about them with window messages.

use crate::config::{
    fmt_minutes, fmt_secs, Config, Screen, When, STAY_MINUTES, WAKE_HOURS,
};
use crate::ffi::*;
use crate::time::{self, now_ft, show_hour, Clock, Day, FT_SEC};
use crate::{autostart, message, system, wake, wide};
use crate::{MAIN_CLASS, WM_CONFIG_CHANGED};
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::{size_of, transmute};
use std::ptr::null;
use std::rc::Rc;
use windows_core::{ComInterface, Interface, Result, HRESULT, HSTRING};
use windows_ext::IXamlSourceTransparency;
use windows_ext::Win32::Foundation::HWND as XamlHwnd;
use windows_ext::Win32::System::WinRT::Xaml::{
    IDesktopWindowXamlSourceNative, IDesktopWindowXamlSourceNative2,
};
use windows_ext::UI::Xaml::Controls::{
    Button, ComboBox, SelectionChangedEventHandler, TextBlock, ToggleSwitch,
};
use windows_ext::UI::Xaml::Hosting::{DesktopWindowXamlSource, WindowsXamlManager};
use windows_ext::UI::Xaml::Markup::XamlReader;
use windows_ext::UI::Xaml::{
    ElementTheme, FrameworkElement, RoutedEventHandler, UIElement, Visibility,
    Window as XamlWindow,
};

const CLASS: &str = "RustyCaffeineSettings";
const LAYOUT: &str = include_str!("../assets/settings.xaml");

/// Asks an open settings window to show a page and come to the front.
const WM_SHOW_PAGE: u32 = WM_APP + 1;
/// Something went wrong in an event handler. Messages are shown from here instead, because
/// XAML shouldn't be left waiting in the middle of an event.
const WM_PROBLEM: u32 = WM_APP + 2;

const PROBLEMS: [&str; 2] = [
    "The settings could not be saved.",
    "Windows didn't allow changing \"Start with Windows\".",
];
const NOT_SAVED: usize = 0;
const NO_AUTOSTART: usize = 1;

/// Size at 100% scaling, and the smallest it can be made.
const SIZE: (i32, i32) = (820, 520);
const MIN_SIZE: (i32, i32) = (700, 360);

/// Keeps "from now" on the Timers page up to date.
const TIMER_CLOCK: usize = 1;
const CLOCK_MS: u32 = 15_000;

/// How many days ahead "Keep awake until" can end.
const DAYS: i64 = 60;

/// Choices for turning the screens off, in seconds.
const SCREEN_OFF: [u32; 7] = [30, 60, 120, 300, 600, 900, 1800];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Page {
    #[default]
    General,
    Timers,
    Schedule,
    Wake,
}

impl Page {
    const ALL: [Page; 4] = [Page::General, Page::Timers, Page::Schedule, Page::Wake];

    /// Used on the command line and for the names in the layout.
    fn name(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Timers => "Timers",
            Page::Schedule => "Schedule",
            Page::Wake => "Wake",
        }
    }

    pub fn parse(name: &str) -> Page {
        Page::ALL.into_iter().find(|p| p.name() == name).unwrap_or_default()
    }
}

// Called by the tray app

/// Opens the window, or brings it to the front.
pub fn open(page: Page, powertoys: bool) {
    if activate(page) {
        return;
    }
    let started = std::env::current_exe().and_then(|exe| {
        let mut command = std::process::Command::new(exe);
        command.args(["--settings", page.name()]);
        if powertoys {
            command.arg("--powertoys");
        }
        command.spawn()
    });
    if started.is_err() {
        message(0, "Could not open the settings window.", MB_ICONWARNING);
    }
}

/// Closes the window, if it's open.
pub fn close() {
    let hwnd = find_window(CLASS);
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
    }
}

fn find_window(class: &str) -> HWND {
    let class = wide(class);
    unsafe { FindWindowW(class.as_ptr(), null()) }
}

/// Returns false if the window isn't open.
fn activate(page: Page) -> bool {
    let hwnd = find_window(CLASS);
    if hwnd == 0 {
        return false;
    }
    unsafe {
        PostMessageW(hwnd, WM_SHOW_PAGE, page as usize, 0);
        SetForegroundWindow(hwnd);
    }
    true
}

// Everything below runs in the settings process

/// A pair of drop-downs: hours and minutes.
type Time = (ComboBox, ComboBox);

struct Ui {
    root: FrameworkElement,
    /// Each page with the highlight of its button in the sidebar.
    pages: Vec<(UIElement, UIElement)>,
    screen: ComboBox,
    /// What the drop-down's choices mean.
    screens: Vec<(Screen, u32)>,
    locked: ToggleSwitch,
    startup: ToggleSwitch,
    keep_for: Time,
    for_note: TextBlock,
    until_day: ComboBox,
    /// What the drop-down's choices mean.
    days: Vec<Day>,
    until: Time,
    until_text: TextBlock,
    until_note: TextBlock,
    repeat: ToggleSwitch,
    on: Time,
    off: Time,
    wake: ComboBox,
    wake_at: Time,
    stay: ComboBox,
    config: RefCell<Config>,
    native: IDesktopWindowXamlSourceNative2,
    // Dropping these two ends XAML, so they come last.
    source: DesktopWindowXamlSource,
    _manager: WindowsXamlManager,
}

thread_local! {
    static WINDOW: Cell<HWND> = const { Cell::new(0) };
    /// The window XAML draws in, which fills ours.
    static ISLAND: Cell<HWND> = const { Cell::new(0) };
    static UI: RefCell<Option<Rc<Ui>>> = const { RefCell::new(None) };
}

/// A copy of the pointer, so nothing stays borrowed while controls call back into this file.
fn ui() -> Option<Rc<Ui>> {
    UI.with(|ui| ui.borrow().clone())
}

/// Shows the window until it's closed. Returns the exit code.
pub fn run(page: Page, powertoys: bool) -> i32 {
    if activate(page) {
        return 0;
    }
    if let Err(error) = create(page, powertoys) {
        let text = format!("Could not open the settings window.\n\n{error}");
        message(0, &text, MB_ICONWARNING);
        return 1;
    }
    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            if !handled_by_xaml(&msg) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    drop(UI.take());
    msg.wParam as i32
}

/// Gives XAML the first look at each message. It needs this for keys like Tab.
fn handled_by_xaml(msg: &MSG) -> bool {
    type PreTranslateMessage =
        unsafe extern "system" fn(*mut c_void, *const MSG, *mut BOOL) -> HRESULT;
    /// After the three functions of IUnknown, AttachToWindow and WindowHandle.
    const SLOT: usize = 5;
    let Some(ui) = ui() else { return false };
    let mut handled = 0;
    // The bindings don't include this function, so it's looked up by its position.
    unsafe {
        let this = ui.native.as_raw();
        let functions = *this.cast::<*const *const c_void>();
        let translate: PreTranslateMessage = transmute(*functions.add(SLOT));
        translate(this, msg, &mut handled).is_ok() && handled != 0
    }
}

fn create(page: Page, powertoys: bool) -> Result<()> {
    let config = Config::load();
    unsafe { CoInitializeEx(null(), COINIT_APARTMENTTHREADED) };
    let manager = WindowsXamlManager::InitializeForCurrentThread()?;
    let transparent = XamlWindow::Current()
        .and_then(|window| window.cast::<IXamlSourceTransparency>())
        .and_then(|window| window.SetIsBackgroundTransparent(true))
        .is_ok();

    let hwnd = create_window();
    if hwnd == 0 {
        return Err(HRESULT(E_FAIL).into());
    }
    WINDOW.set(hwnd);
    let source = DesktopWindowXamlSource::new()?;
    let native = source.cast::<IDesktopWindowXamlSourceNative>()?;
    unsafe {
        native.AttachToWindow(XamlHwnd(hwnd))?;
        ISLAND.set(native.WindowHandle()?.0);
    }

    let screens = screen_choices(&config);
    let days = day_choices(&config, now_ft());
    let layout = fill_in(&screens, &days, powertoys, wake::is_allowed());
    let root = XamlReader::Load(&HSTRING::from(layout.as_str()))?.cast::<FrameworkElement>()?;
    if transparent && set_attribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW) {
        // Windows draws the background instead, including the title bar's.
        set_attribute(hwnd, DWMWA_CAPTION_COLOR, DWMWA_COLOR_NONE);
        find::<UIElement>(&root, "SolidBackground")?.SetVisibility(Visibility::Collapsed)?;
    }
    let mut pages = Vec::new();
    for page in Page::ALL {
        let name = page.name();
        let shown = find(&root, &format!("{name}Page"))?;
        pages.push((shown, find(&root, &format!("{name}Mark"))?));
    }
    let time = |name: &str| -> Result<Time> {
        Ok((find(&root, &format!("{name}Hour"))?, find(&root, &format!("{name}Minute"))?))
    };

    let ui = Rc::new(Ui {
        pages,
        screen: find(&root, "ScreenBox")?,
        screens,
        locked: find(&root, "LockedSwitch")?,
        startup: find(&root, "StartupSwitch")?,
        keep_for: (find(&root, "ForHours")?, find(&root, "ForMinutes")?),
        for_note: find(&root, "ForNote")?,
        until_day: find(&root, "UntilDay")?,
        days,
        until: time("Until")?,
        until_text: find(&root, "UntilText")?,
        until_note: find(&root, "UntilNote")?,
        repeat: find(&root, "RepeatSwitch")?,
        on: time("On")?,
        off: time("Off")?,
        wake: find(&root, "WakeBox")?,
        wake_at: time("Wake")?,
        stay: find(&root, "StayBox")?,
        config: RefCell::new(config.clone()),
        native: source.cast()?,
        root,
        source,
        _manager: manager,
    });
    ui.show(&config, powertoys)?;
    ui.show_page(page)?;
    // Only now, so that filling in the controls doesn't count as a change.
    ui.connect()?;
    ui.source.SetContent(&ui.root)?;
    UI.set(Some(ui));

    update_theme();
    place(hwnd);
    unsafe {
        SetTimer(hwnd, TIMER_CLOCK, CLOCK_MS, null());
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
    Ok(())
}

fn find<T: ComInterface>(root: &FrameworkElement, name: &str) -> Result<T> {
    root.FindName(&HSTRING::from(name))?.cast::<T>()
}

fn screen_choices(config: &Config) -> Vec<(Screen, u32)> {
    let mut secs = SCREEN_OFF.to_vec();
    if !secs.contains(&config.screen_off_secs) {
        // Set by hand in the settings file.
        secs.push(config.screen_off_secs);
        secs.sort_unstable();
    }
    let mut choices: Vec<_> = secs.into_iter().map(|secs| (Screen::Quick, secs)).collect();
    // These two don't use the time, so choosing them keeps it as it is.
    choices.extend([Screen::On, Screen::Normal].map(|screen| (screen, config.screen_off_secs)));
    choices
}

fn day_choices(config: &Config, now: u64) -> Vec<Day> {
    let today = Day::of(now);
    let mut days: Vec<Day> = (0..DAYS).map(|n| today.plus(n)).collect();
    let end = Day::of(config.until_end(now));
    if !days.contains(&end) {
        // Set by hand in the settings file.
        days.push(end);
    }
    days
}

fn wake_choices() -> Vec<When> {
    [When::Never, When::Daily].into_iter().chain(WAKE_HOURS.map(When::Hours)).collect()
}

/// The layout with the choices of its drop-downs.
fn fill_in(
    screens: &[(Screen, u32)],
    days: &[Day],
    powertoys: bool,
    can_wake: bool,
) -> String {
    let items = |texts: Vec<String>| -> String {
        let escape = |t: &String| t.replace('&', "&amp;").replace('<', "&lt;");
        texts.iter().map(|t| format!("<x:String>{}</x:String>", escape(t))).collect()
    };
    let screens = screens.iter().map(|&(screen, secs)| match screen {
        Screen::Quick => format!("Off after {}", fmt_secs(secs)),
        Screen::On => "Stay on".to_string(),
        Screen::Normal => "Normal Windows timeout".to_string(),
    });
    let now = now_ft();
    let days = days.iter().map(|day| {
        let noon = day.at(Clock { hour: 12, minute: 0 }).unwrap_or(now);
        time::fmt_day(noon, now, true)
            .replacen("today (", "Today (", 1)
            .replacen("tomorrow (", "Tomorrow (", 1)
    });
    let startup =
        if powertoys { "PowerToys starts this app" } else { "The app always starts in Off" };
    let wakes = wake_choices().into_iter().map(|when| match when {
        When::Never => "Never".to_string(),
        When::Daily => "Every day".to_string(),
        When::Hours(1) => "Every hour".to_string(),
        When::Hours(hours) => format!("Every {hours} hours"),
    });
    let note = if can_wake {
        "Every few hours is counted from midnight. Rusty Caffeine has to be running, and the PC \
         asleep, not shut down."
    } else {
        "Windows is blocking this right now. In your power plan's advanced settings, set Sleep, \
         Allow wake timers to Enable."
    };
    LAYOUT
        .replace("%WAKES%", &items(wakes.collect()))
        .replace("%STAYS%", &items(STAY_MINUTES.map(|n| fmt_secs(n * 60)).to_vec()))
        .replace("%WAKENOTE%", note)
        .replace("%DAYS%", &items(days.collect()))
        .replace("%SCREENS%", &items(screens.collect()))
        .replace("%FORHOURS%", &items((0..=24).map(|n| n.to_string()).collect()))
        .replace("%HOURS%", &items((0..24).map(show_hour).collect()))
        .replace("%MINUTES%", &items((0..60).map(|n| format!("{n:02}")).collect()))
        .replace("%STARTUP%", startup)
}

/// Position of the chosen item.
fn index(list: &ComboBox) -> Result<u32> {
    Ok(list.SelectedIndex()?.max(0) as u32)
}

fn clock((hour, minute): &Time) -> Result<Clock> {
    Ok(Clock { hour: index(hour)? as u16, minute: index(minute)? as u16 })
}

fn set_clock((hour, minute): &Time, clock: Clock) -> Result<()> {
    hour.SetSelectedIndex(clock.hour.into())?;
    minute.SetSelectedIndex(clock.minute.into())
}

impl Ui {
    /// Fills in the controls.
    fn show(&self, config: &Config, powertoys: bool) -> Result<()> {
        let screen = self.screens.iter().position(|&(screen, secs)| {
            screen == config.screen && (screen != Screen::Quick || secs == config.screen_off_secs)
        });
        self.screen.SetSelectedIndex(screen.unwrap_or(0) as i32)?;
        self.locked.SetIsOn(config.allow_display_off_while_locked)?;
        self.startup.SetIsOn(autostart::is_enabled())?;
        self.startup.SetIsEnabled(!powertoys)?;
        self.keep_for.0.SetSelectedIndex((config.custom_minutes / 60) as i32)?;
        self.keep_for.1.SetSelectedIndex((config.custom_minutes % 60) as i32)?;
        let day = Day::of(config.until_end(now_ft()));
        let day = self.days.iter().position(|&choice| choice == day);
        self.until_day.SetSelectedIndex(day.unwrap_or(0) as i32)?;
        set_clock(&self.until, config.until)?;
        self.repeat.SetIsOn(config.schedule.repeat)?;
        set_clock(&self.on, config.schedule.start)?;
        set_clock(&self.off, config.schedule.end)?;
        let wake = wake_choices().into_iter().position(|when| when == config.wake.when);
        self.wake.SetSelectedIndex(wake.unwrap_or(0) as i32)?;
        set_clock(&self.wake_at, config.wake.at)?;
        let stay = STAY_MINUTES.into_iter().position(|stay| stay == config.wake.stay_minutes);
        self.stay.SetSelectedIndex(stay.unwrap_or(0) as i32)?;
        self.enable(config)?;
        self.describe(config)
    }

    /// Says in words what the timers are set to.
    fn describe(&self, config: &Config) -> Result<()> {
        let note = if self.minutes()? > 0 {
            "How long the PC stays awake".to_string()
        } else {
            let secs = config.custom_minutes * 60;
            format!("Choose at least 1 minute. Until then, it stays at {}.", fmt_secs(secs))
        };
        self.for_note.SetText(&HSTRING::from(note))?;

        let now = now_ft();
        let end = config.until_end(now);
        let (day, clock) = (time::fmt_day(end, now, true), time::fmt_at(end));
        self.until_text.SetText(&HSTRING::from(format!("Ends {day} at {clock}")))?;
        let left = fmt_minutes((end - now).div_ceil(60 * FT_SEC));
        let passed = self.days.get(index(&self.until_day)? as usize).is_some_and(|day| {
            day.at(config.until).is_some_and(|chosen| chosen != end)
        });
        let note = if passed {
            format!("{left} from now. The date and time you chose have already passed.")
        } else {
            format!("{left} from now")
        };
        self.until_note.SetText(&HSTRING::from(note))
    }

    /// Grays out what has no effect.
    fn enable(&self, config: &Config) -> Result<()> {
        let daily = config.wake.when == When::Daily;
        self.wake_at.0.SetIsEnabled(daily)?;
        self.wake_at.1.SetIsEnabled(daily)?;
        self.stay.SetIsEnabled(config.wake.when != When::Never)
    }

    fn show_page(&self, page: Page) -> Result<()> {
        for (i, (content, mark)) in self.pages.iter().enumerate() {
            let shown = i == page as usize;
            let visibility = if shown { Visibility::Visible } else { Visibility::Collapsed };
            content.SetVisibility(visibility)?;
            mark.SetVisibility(visibility)?;
        }
        Ok(())
    }

    fn connect(&self) -> Result<()> {
        for page in Page::ALL {
            let tab: Button = find(&self.root, &format!("{}Tab", page.name()))?;
            tab.Click(&RoutedEventHandler::new(move |_, _| match ui() {
                Some(ui) => ui.show_page(page),
                None => Ok(()),
            }))?;
        }
        let times = [&self.keep_for, &self.until, &self.on, &self.off, &self.wake_at];
        let lists = times.into_iter().flat_map(|(hour, minute)| [hour, minute]);
        for list in lists.chain([&self.screen, &self.until_day, &self.wake, &self.stay]) {
            list.SelectionChanged(&SelectionChangedEventHandler::new(|_, _| changed()))?;
        }
        for switch in [&self.locked, &self.repeat] {
            switch.Toggled(&RoutedEventHandler::new(|_, _| changed()))?;
        }
        self.startup.Toggled(&RoutedEventHandler::new(|_, _| startup_changed()))?;
        Ok(())
    }

    /// The length of the custom timer. Can be 0.
    fn minutes(&self) -> Result<u32> {
        Ok(index(&self.keep_for.0)? * 60 + index(&self.keep_for.1)?)
    }

    /// The settings as chosen in the window.
    fn read(&self) -> Result<Config> {
        let mut config = self.config.borrow().clone();
        if let Some(&(screen, secs)) = self.screens.get(index(&self.screen)? as usize) {
            config.screen = screen;
            if screen == Screen::Quick {
                config.screen_off_secs = secs;
            }
        }
        config.allow_display_off_while_locked = self.locked.IsOn()?;
        let minutes = self.minutes()?;
        if minutes > 0 {
            config.custom_minutes = minutes;
        }
        config.until = clock(&self.until)?;
        config.until_day = self.days.get(index(&self.until_day)? as usize).copied();
        config.schedule.repeat = self.repeat.IsOn()?;
        config.schedule.start = clock(&self.on)?;
        config.schedule.end = clock(&self.off)?;
        if let Some(&when) = wake_choices().get(index(&self.wake)? as usize) {
            config.wake.when = when;
        }
        config.wake.at = clock(&self.wake_at)?;
        if let Some(&stay) = STAY_MINUTES.get(index(&self.stay)? as usize) {
            config.wake.stay_minutes = stay;
        }
        Ok(config)
    }
}

fn changed() -> Result<()> {
    let Some(ui) = ui() else { return Ok(()) };
    let config = ui.read()?;
    ui.enable(&config)?;
    ui.describe(&config)?;
    if *ui.config.borrow() == config {
        return Ok(());
    }
    let saved = config.save().is_ok();
    ui.config.replace(config);
    if saved {
        let app = find_window(MAIN_CLASS);
        if app != 0 {
            unsafe { PostMessageW(app, WM_CONFIG_CHANGED, 0, 0) };
        }
    } else {
        report(NOT_SAVED);
    }
    Ok(())
}

fn startup_changed() -> Result<()> {
    let Some(ui) = ui() else { return Ok(()) };
    let wanted = ui.startup.IsOn()?;
    // Putting the switch back below lands here again, with nothing left to do.
    if wanted != autostart::is_enabled() && !autostart::set(wanted) {
        report(NO_AUTOSTART);
        ui.startup.SetIsOn(!wanted)?;
    }
    Ok(())
}

fn report(problem: usize) {
    unsafe { PostMessageW(WINDOW.get(), WM_PROBLEM, problem, 0) };
}

// The window itself

fn create_window() -> HWND {
    let (class, title) = (wide(CLASS), wide("Rusty Caffeine settings"));
    unsafe {
        let instance = GetModuleHandleW(null());
        let info = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: window_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            // winresource gives the exe icon the resource ID 1.
            hIcon: LoadIconW(instance, 1 as *const u16),
            hCursor: LoadCursorW(0, IDC_ARROW as *const u16),
            hbrBackground: 0,
            lpszMenuName: null(),
            lpszClassName: class.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&info);
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP,
            class.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            SIZE.0,
            SIZE.1,
            0,
            0,
            instance,
            null(),
        )
    }
}

fn set_attribute(hwnd: HWND, attribute: u32, value: u32) -> bool {
    let data: *const u32 = &value;
    unsafe { DwmSetWindowAttribute(hwnd, attribute, data.cast(), 4) >= 0 }
}

/// Follows the light or dark mode chosen in Windows.
fn update_theme() {
    let key = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    let dark = system::read_dword(HKEY_CURRENT_USER, key, "AppsUseLightTheme") == Some(0);
    set_attribute(WINDOW.get(), DWMWA_USE_IMMERSIVE_DARK_MODE, dark.into());
    if let Some(ui) = ui() {
        let theme = if dark { ElementTheme::Dark } else { ElementTheme::Light };
        let _ = ui.root.SetRequestedTheme(theme);
    }
}

fn scale(value: i32, dpi: u32) -> i32 {
    value * dpi as i32 / 96
}

/// Centers the window on its screen.
fn place(hwnd: HWND) {
    let mut monitor = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        rcMonitor: RECT::default(),
        rcWork: RECT::default(),
        dwFlags: 0,
    };
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut monitor);
        let area = monitor.rcWork;
        let w = scale(SIZE.0, dpi).min(area.right - area.left);
        let h = scale(SIZE.1, dpi).min(area.bottom - area.top);
        let x = (area.left + area.right - w) / 2;
        let y = (area.top + area.bottom - h) / 2;
        SetWindowPos(hwnd, 0, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
    fit_island(hwnd);
}

fn fit_island(hwnd: HWND) {
    let island = ISLAND.get();
    if island != 0 {
        let mut rect = RECT::default();
        unsafe {
            GetClientRect(hwnd, &mut rect);
            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW;
            SetWindowPos(island, 0, 0, 0, rect.right, rect.bottom, flags);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_SIZE => {
            fit_island(hwnd);
            0
        }
        WM_SETFOCUS => {
            if ISLAND.get() != 0 {
                SetFocus(ISLAND.get());
            }
            0
        }
        WM_GETMINMAXINFO => {
            let dpi = GetDpiForWindow(hwnd);
            // MINMAXINFO is five points; the fourth is the smallest size.
            let smallest = (l as *mut POINT).add(3);
            *smallest = POINT { x: scale(MIN_SIZE.0, dpi), y: scale(MIN_SIZE.1, dpi) };
            0
        }
        WM_DPICHANGED => {
            // Windows suggests a place and size for the new scaling.
            let rect = *(l as *const RECT);
            let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(hwnd, 0, rect.left, rect.top, width, height, flags);
            0
        }
        WM_SETTINGCHANGE => {
            update_theme();
            0
        }
        WM_TIMER => {
            if let Some(ui) = ui() {
                let config = ui.config.borrow().clone();
                let _ = ui.describe(&config);
            }
            0
        }
        WM_SHOW_PAGE => {
            if let (Some(ui), Some(&page)) = (ui(), Page::ALL.get(w)) {
                let _ = ui.show_page(page);
            }
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
            0
        }
        WM_PROBLEM => {
            if let Some(text) = PROBLEMS.get(w) {
                message(hwnd, text, MB_ICONWARNING);
            }
            0
        }
        WM_DESTROY => {
            ISLAND.set(0);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_has_all_names() {
        let mut names: Vec<String> =
            ["SolidBackground", "ScreenBox", "LockedSwitch", "StartupSwitch", "RepeatSwitch"]
                .into_iter()
                .chain(["ForHours", "ForMinutes", "ForNote", "WakeBox", "StayBox"])
                .chain(["UntilDay", "UntilText", "UntilNote"])
                .map(String::from)
                .collect();
        for page in Page::ALL {
            names.extend(["Page", "Mark", "Tab"].map(|part| format!("{}{part}", page.name())));
        }
        for time in ["Until", "On", "Off", "Wake"] {
            names.extend(["Hour", "Minute"].map(|part| format!("{time}{part}")));
        }
        for name in names {
            assert!(LAYOUT.contains(&format!("x:Name=\"{name}\"")), "{name}");
        }
    }

    #[test]
    fn layout_is_filled_in() {
        let screens = screen_choices(&Config::default());
        let days = day_choices(&Config::default(), now_ft());
        let names = [
            "SCREENS", "HOURS", "FORHOURS", "MINUTES", "STARTUP", "WAKES", "STAYS", "WAKENOTE",
            "DAYS",
        ];
        for on in [false, true] {
            let layout = fill_in(&screens, &days, on, on);
            for name in names {
                assert!(!layout.contains(&format!("%{name}%")), "{name}");
            }
            assert!(layout.contains("<x:String>Off after 1 minute</x:String>"));
            assert!(layout.contains("<x:String>Every 3 hours</x:String>"));
            assert!(layout.contains("<x:String>Tomorrow ("));
        }
    }

    #[test]
    fn screen_choices_include_the_current_one() {
        let config = Config { screen_off_secs: 45, ..Config::default() };
        let choices = screen_choices(&config);
        assert_eq!(choices.len(), SCREEN_OFF.len() + 3);
        assert_eq!(choices[1], (Screen::Quick, 45));
        assert_eq!(choices.last(), Some(&(Screen::Normal, 45)));
    }

    #[test]
    fn day_choices_include_the_current_one() {
        let now = now_ft();
        let days = day_choices(&Config::default(), now);
        assert_eq!(days.len(), DAYS as usize);
        assert_eq!(days[0], Day::of(now));
        let far = Day::of(now).plus(200);
        let config = Config { until_day: Some(far), ..Config::default() };
        assert_eq!(day_choices(&config, now).last(), Some(&far));
    }

    #[test]
    fn page_names() {
        for (i, page) in Page::ALL.into_iter().enumerate() {
            assert_eq!(Page::parse(page.name()), page);
            assert_eq!(page as usize, i);
        }
        assert_eq!(Page::parse("?"), Page::General);
    }
}
