# Rusty Caffeine

A replacement for [PowerToys Awake](https://learn.microsoft.com/windows/powertoys/awake), written in Rust. It's one small exe that doesn't need .NET.

It has Awake's modes, command line and PowerToys integration, plus:

- **One click:** click the tray icon to turn keep awake on or off
- **Screens off while awake:** the PC keeps running while its screens turn off after a minute, or any time you choose
- **Timers:** your own length, 30 minutes, 1 hour, 2 hours, or until a date and time
- **Daily schedule:** turns on and off by itself at the times you set
- **Wakes the PC from sleep:** at a set time every day, or every few hours
- **Always starts in Off:** a restart never leaves the PC awake by accident
- **Crash-safe:** your normal screen timeout comes back, even after a power cut
- **A Windows 11 style settings window** that only uses memory while it's open

This is an independent project, not affiliated with or endorsed by Microsoft. It contains no PowerToys files.

## Getting started

Turn Awake off in PowerToys first, because only one Awake can run at a time. Then run `rusty-caffeine.exe`.

- **Left click** the tray icon to turn keep awake on, and again to turn it off.
- **Right click** it for the menu.

| Menu item | What it does |
|---|---|
| Off | Your normal Windows power plan |
| Keep awake | Keeps the PC awake until you turn it off |
| Keep awake for | The length set in Settings, 30 minutes, 1 hour or 2 hours |
| Keep awake until … | Until the date and time set in Settings. The menu shows when that is, such as "tomorrow, 7:00 PM" |
| Settings | What the screens do while awake, timers, the daily schedule, waking the PC and **Start with Windows** |

The icon is a moon when off and a coffee cup when awake. Hover over it to see the mode and the time left.

**The app always starts in Off**, including after a restart. Whether it was on is never saved. Only three things turn it on without a click: the daily schedule, waking the PC, and command line options that ask for it.

Changes in Settings are saved and used right away. The window runs separately from the tray app, so all of its memory is freed when you close it.

### Timers

Set the length, and the end date and time, on the Timers page. Then start either one from the tray menu. Hover over the icon to see the time left.

- If you change a timer that's running, it follows: a new length starts counting from that moment, and a new end applies right away.
- The end date can be up to 60 days ahead. Once it has passed, **Keep awake until** uses the next time the clock shows the chosen time, so it also works from day to day.

### The daily schedule

Turn on **Repeat every day** on the Schedule page and choose when to turn on and off.

- If the app starts in the middle of those hours, it stays off until the next day's start. Changing the schedule during those hours turns it on right away.
- Turning it off by hand lasts until the next day's start.
- If you already turned keep awake on, the schedule waits until that ends.
- An end time before the start time means the next morning. Two equal times mean the whole day.
- It doesn't wake a sleeping PC by itself. If the PC was asleep at the start time, the schedule turns on once it wakes up. To wake it for the schedule, set the same time on the Wake page.

### Waking the PC

On the Wake page, choose **Every day** with a time, or **Every hour** up to **Every 12 hours**. Then choose how long the PC stays awake, from 5 minutes to 8 hours.

- The hours are counted from midnight, so you always know when the PC can be reached. Every 3 hours means 00:00, 03:00, 06:00 and so on.
- After that time, the PC goes back to sleep when Windows is set to, unless you've turned keep awake on.
- If the PC is already on at a wake time, it's kept awake for the same length. Staying awake for as long as the interval, or longer, means it never sleeps.
- Turning it off by hand lasts until the next wake time.
- It doesn't turn the screens on or change their timeout.
- The app has to be running and the PC asleep. It can't turn on a PC that was shut down, so turn on **Start with Windows** if you rely on this.
- Windows has to allow wake timers, and the Wake page tells you if it doesn't. Some PCs also need a setting in the BIOS, and laptops on battery or with Modern Standby may ignore wake timers.

To test it, set a time a few minutes ahead and put the PC to sleep. Afterwards, `powercfg /lastwake` shows what woke it.

### The screen timeout

With **Screens while awake** set to a time, the app changes "turn off the screen after" for plugged-in use in your active power plan. It saves your normal value to disk first and puts it back when keep awake ends, when you exit, and when Windows shuts down. After a crash or power cut, it puts it back the next time the app starts, so turn on **Start with Windows** if you rely on that.

If you change the timeout in Windows yourself while keep awake is on, your change is kept. If your normal timeout is already shorter, nothing is changed. A screen saver or another app can still keep the screens on.

### Using the PC remotely

Keep awake leaves the PC reachable while its screens are off. It doesn't stop someone from putting the PC to sleep by hand, and it doesn't turn itself back on after Windows Update restarts the PC, unless the daily schedule does. Some remote desktop apps can't show the desktop while the screens are off, so try yours before you leave.

## Using it inside PowerToys

PowerToys can run this in place of its own Awake, including the settings page and on/off switch.

1. Turn Awake off in PowerToys.
2. In `C:\Program Files\PowerToys`, rename `PowerToys.Awake.exe` to `PowerToys.Awake.exe.bak`. This needs admin.
3. Copy `rusty-caffeine.exe` there and name it `PowerToys.Awake.exe`.
4. Turn Awake back on.

To undo it, turn Awake off, delete the copy and rename the original back. PowerToys updates and repairs put the original back too, so you'd need to repeat these steps.

The settings page in PowerToys then works as usual, and the extra features are in this app's own Settings. Countdowns set in PowerToys (`customTrayTimes`) replace the three times in the menu. PowerToys starts the app, so **Start with Windows** is unavailable, and each start sets the mode to Off.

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
- **Screens can turn off when locked** follows Awake's latest source code. Older PowerToys versions don't have it and keep the screen on when locked; turn the option off in Settings to get that behavior.
- English only, with no log files or telemetry.

## Building

The **Build** workflow on GitHub runs the tests and uploads `rusty-caffeine.exe` as an artifact on the run's page. The `experimental` folder holds an older, unfinished app that isn't part of the build.

To build locally, install Rust with the MSVC toolchain and run `cargo build --release`.

The exe isn't signed, so SmartScreen may warn about it the first time.

## Credits

The look of the settings window comes from Rusty Twinkle Tray, based on [rusty-twinkle-tray](https://github.com/sidit77/rusty-twinkle-tray) by sidit77. The bindings in `lib/windows-ext` are from the same project. Its MIT license is in [lib/windows-ext/License.md](lib/windows-ext/License.md).
