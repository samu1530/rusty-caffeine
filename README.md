# Rusty Caffeine

A replacement for [PowerToys Awake](https://learn.microsoft.com/windows/powertoys/awake), written in Rust. It's one small exe that doesn't need .NET.

It has Awake's modes, command line and PowerToys integration, plus:

- **Screens off quickly:** keep the PC awake while its screens turn off after a minute, or any time you set
- **Custom modes:** your own mix of screen behavior and timer, right in the tray menu
- **Awake until a time:** once, or every day
- **Always starts in Off:** a restart never leaves the PC awake by accident
- **Crash-safe:** your normal screen timeout comes back, even after a power cut
- **A settings window** that only uses memory while it's open

This is an independent project, not affiliated with or endorsed by Microsoft. It contains no PowerToys files.

## Getting started

Turn Awake off in PowerToys first, because only one Awake can run at a time. Then run `rusty-caffeine.exe` and click its tray icon with either button.

| Menu item | What it does |
|---|---|
| Off | Your normal Windows power plan |
| Awake, screens off after 1 minute | Keeps the PC awake and turns the screens off quickly. Your normal screen timeout comes back as soon as this mode ends |
| Awake, keep screens on | Keeps the PC and the screens on |
| Your custom modes | Set up in Settings, each with its own screen behavior and optional timer |
| Awake for | Countdowns. They keep the active mode's screen behavior, or turn the screens off quickly if nothing was active |
| Awake until 19:00 | Stays awake until the next time the clock shows this time, then turns off |

The icon is a moon when off and a coffee cup when awake. Hover over it to see the mode and the time left.

**The app always starts in Off**, including after a restart. The active mode is never saved. Only two things turn it on without a click: the daily schedule, and command line options that ask for it.

Settings has everything else, including **Start with Windows**. Its window only exists while it's open.

### Repeat every day

"Awake until a set time" runs once by default. With **Repeat every day**, it also turns on by itself at the start time you set.

- If the app starts in the middle of those hours, it stays off until the next day's start. Saving a change to these settings during those hours turns it on right away.
- Turning it off in the menu lasts until the next day's start.
- If another mode is active at the start time, the schedule waits until that mode ends.
- An end time before the start time means the next morning.
- It can't wake a sleeping PC. If the PC was asleep at the start time, the schedule turns on once it wakes up.

### The screen timeout

To turn the screens off quickly, the app changes "turn off the screen after" for plugged-in use in your active power plan. It saves your normal value to disk first and puts it back when the mode ends, when you exit, and when Windows shuts down. After a crash or power cut, it puts it back the next time the app starts, so turn on **Start with Windows** if you rely on that.

If you change the timeout in Windows yourself while a mode is active, your change is kept. If your normal timeout is already shorter, nothing is changed. A screen saver or another app can still keep the screens on.

### Using the PC remotely

An awake mode keeps the PC reachable while its screens are off. It doesn't stop someone from putting the PC to sleep by hand, and it doesn't turn itself back on after Windows Update restarts the PC, unless the daily schedule does. Some remote desktop apps can't show the desktop while the screens are off, so try yours before you leave.

## Using it inside PowerToys

PowerToys can run this in place of its own Awake, including the settings page and on/off switch.

1. Turn Awake off in PowerToys.
2. In `C:\Program Files\PowerToys`, rename `PowerToys.Awake.exe` to `PowerToys.Awake.exe.bak`. This needs admin.
3. Copy `rusty-caffeine.exe` there and name it `PowerToys.Awake.exe`.
4. Turn Awake back on.

To undo it, turn Awake off, delete the copy and rename the original back. PowerToys updates and repairs put the original back too, so you'd need to repeat these steps.

The settings page in PowerToys then works as usual, and the extra features are in this app's own Settings. Countdowns set in PowerToys (`customTrayTimes`) replace the ones from Settings. PowerToys starts the app, so **Start with Windows** is unavailable, and each start sets the mode to Off.

To share settings with PowerToys without replacing its exe, run `rusty-caffeine.exe --use-pt-config`.

## Command line

Without options, the app starts in Off.

| Option | Effect |
|---|---|
| `-c`, `--use-pt-config` | Share settings with PowerToys. Ignores everything except `--pid` |
| `-d`, `--display-on` | Keep the screen on too |
| `-t`, `--time-limit <seconds>` | Keep awake for this long, then exit |
| `-e`, `--expire-at <time>` | Keep awake until then, then exit. `17:00` means today |
| `-p`, `--pid <pid>` | Exit when this process ends. Overrides the two options above |
| `-u`, `--use-parent-pid` | Exit when the process that started this one ends |

The exit code is 0 normally and 1 for errors, including when Awake is already running.

The app's own settings are in `%LOCALAPPDATA%\RustyCaffeine\settings.json`. The ones shared with PowerToys are in `%LOCALAPPDATA%\Microsoft\PowerToys\Awake\settings.json`, and changes to that file apply right away.

## Differences from Awake

- It always starts in Off. Awake continues with its last mode, or keeps the PC awake when started on its own.
- Without PowerToys, Awake opens a console window and its tray menu doesn't work. This shows no console, and the menu works.
- An `--expire-at` time in the past is an error. Awake keeps running but does nothing.
- If another program saves the settings without changing the timer, a running timer carries on. Awake restarts it.
- "Let screens turn off while the PC is locked" follows Awake's latest source code. Older PowerToys versions don't have it and keep the screen on when locked; turn the option off in Settings to get that behavior.
- English only, with no log files or telemetry.

## Building

The **Build** workflow on GitHub runs the tests and uploads `rusty-caffeine.exe` as an artifact on the run's page. The `experimental` folder holds an older, unfinished app that isn't part of the build.

To build locally, install Rust with the MSVC toolchain and run `cargo build --release`.

The exe isn't signed, so SmartScreen may warn about it the first time.
