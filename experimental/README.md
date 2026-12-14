# Experimental: sleep diagnostics

**Paused and unfinished.** This is an older app that has never been compiled. The current app is in the main folder of this repo.

A tiny Windows tray app that keeps your PC awake when you ask, and tells you why it won't sleep or why it woke up. Made for desktop PCs that use S3 sleep.

## Tray icon

| Icon | Meaning |
|---|---|
| Blue moon | Normal Windows sleep |
| Amber cup | Rusty Caffeine is keeping the PC awake |
| Moon with a red dot | Something else blocked sleep. Open the sleep log to clear it |

Left-click turns keep awake on or off. Right-click opens the menu.

## Features

- **Keep awake** until turned off, for 30 minutes, 1 hour or 2 hours, or while an app runs.
  - An app counts as closed once every copy has been gone for 10 seconds, so batch jobs can move on to the next file.
  - Download clients often stay open after finishing, so a timer suits them better.
- **Keep the screen on too** is off by default, so the screen can turn off during overnight jobs.
- **Sleep when the app closes** shows a 60-second countdown you can cancel. It won't put the PC to sleep during a full-screen game or video.
- **What's blocking sleep?** lists the apps, services and drivers keeping the PC awake. Needs admin.
- **Sleep log** records when the PC should have slept but didn't, for how long, and whether brief stray input kept resetting the sleep timer. It names the culprit if the app is running as admin at the time.
- **Wake log** shows what woke the PC each time and how long it had slept. Windows only records the USB controller, not the exact device, so the app also notes whether the mouse moved right after waking.

The app runs without admin rights. **Restart as Admin** keeps your current mode and lasts until you exit or reboot.

## Good to know

- The red dot stays off if an app is also keeping the screen on, such as a video player. The sleep log still records it.
- Non-stop input, such as a mouse that jitters every few seconds, looks the same as someone using the PC, so the sleep log can't flag it.
- "Ignore" in the blocker list is a Windows setting (`powercfg /requestsoverride`). It stays in effect until you choose "Stop ignoring", even if you delete this app.
- The app's own log is in `%LOCALAPPDATA%\RustyCaffeine\history.txt`.

## Building

Push to GitHub. The **Build** workflow runs the tests and uploads `rusty-caffeine.exe` as an artifact on the run's page.

To build locally, install Rust with the MSVC toolchain and run `cargo build --release`.

The exe isn't signed, so SmartScreen may warn about it the first time.
