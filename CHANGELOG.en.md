# Changelog

All notable changes to HerdCtrl. Deutsche Fassung: [CHANGELOG.md](CHANGELOG.md). Versions follow [Semantic Versioning](https://semver.org/). Only the maintainer sets versions and publishes releases; until then, new entries go under **Unreleased**.

## [Unreleased]

### Documentation

- Changed: the README is reorganised (why, features by topic, gallery, install, documentation). The gallery shows the new editor at 2× (2560 × 1600) and adds the command palette and the Displays page; both manuals show the new images.
- Removed: unused icon files (`herdctrl.icns`, the 16 PNG sizes under `png/`, the unedited raw artwork). The design brief is now versioned as `docs/design/DESIGN.md`.

### Interface

- New: the application picker and the inspector show each application's icon (the shell icon on Windows, a PNG from the icon theme on Linux). Icons load in the background after the list; without an icon the letter tile stays. Limit: on Linux, apps whose icon is only an SVG keep the letter.
- New: the editor is rebuilt on the "Command Center in green and gold" design system: header with the Launch button, navigation, a work area with the display map and the launch sequence, an inspector for the selected zone, and a footer. Gold marks action and selection only, green means placed, red means failure. The rules are in `docs/design-system.md`.
- Changed: "view" is now **workspace** everywhere (interface, tray menu, notifications, error texts, manuals). `layouts.json` keeps the key `views`, so existing layouts load unchanged. The default name is "Workspace n", and monitors are called **displays** in the interface.
- Changed: IBM Plex Sans Condensed and IBM Plex Mono (SIL OFL 1.1, licenses in `assets/fonts`) replace Inter and JetBrains Mono. New colour palette for the dark and the light theme, and drawn icons instead of symbol characters in text.
- New: command palette on `Ctrl K`: every action can be found by name, with its shortcut beside it. More shortcuts: `Ctrl S` save, `Ctrl Enter` launch, `Esc` abort or close, `Ctrl N` new workspace, `Ctrl D` draw zone, `Ctrl L` event log, `Ctrl ,` settings, `Ctrl 1…9` select workspace.
- New: the launch sequence is a table (`#`, Application, Display, Delay, Status). Rows can be dragged and set the start order.
- New: **Abort** stops the search for windows that are still missing; open zones are reported as aborted. Programs are never closed. The footer summarises the last launch (`6 of 6 placed in 5.0 s`) and offers **Retry n failed**.
- New: event log (**Show event log**) with timestamps for launches, saves, tray, updates, identify and display errors.
- New: zones on the map can be used from the keyboard: Tab focuses, arrow keys move by 1 %, `Shift` + arrow resizes, `Alt` skips snapping, `Delete` removes with confirmation.
- New: six zone states on the map: idle, selected, pending, placing, placed and failed. Resize handles sit on all four corners.
- New: **Displays** page (backend, extension status, displays with resolution and scale) and **Settings** page (appearance, snapping, start at login, layouts path, version).
- New: the editor honours the system's reduced-motion setting.
- Changed: the window opens at 1280 × 800 and shrinks to 960 × 600; below 1100 px the inspector appears as an overlay.
- Note: the changed GNOME extension text ("Workspace n") takes effect only after reinstalling the extension (`scripts/install-gnome-extension.sh`) and logging in again.

### Windows

- New: Microsoft Store apps such as Notepad, Calculator or Paint appear in the application picker. HerdCtrl starts them through Windows, places the window of the process Windows reports, and recognises a Store app that is already running so its window is reused. Layouts store the Windows app ID (AUMID); existing layouts stay valid. Limits: Windows Terminal from the Store is not listed, Store apps cannot run a program in a terminal, Windows brings the app to the foreground when it starts, **Abort** cannot stop a start Windows is already running, and placement of Calculator and Settings is not yet confirmed.
- New: HerdCtrl runs on Windows 10 and 11 (x86_64): editor, tray, global hotkeys, launching and placing windows by process ID. The hotkey key is called **Win**; `Ctrl+Alt+…` is recommended because Windows reserves many Win combinations, and the tray reports taken combinations.
- New: per-user installer `install.ps1` (one `irm | iex` command, no administrator rights) with `-Check`, `-Version`, `-Archive`, `-Reinstall`, `-Uninstall` and `-Purge`, and `herdctrl-update.ps1`, also reachable from the tray menu. It installs to `%LOCALAPPDATA%\Programs\HerdCtrl`, adds a Start menu entry and the user `PATH`, and verifies downloads against `SHA256SUMS`. The executable is not code-signed, so SmartScreen may warn.
- New: layouts live in `%LOCALAPPDATA%\herdctrl\layouts.json` (`XDG_CONFIG_HOME` takes precedence); **Start at login** uses the `HKCU\...\Run` registry key, which Windows lists under *Settings › Apps › Startup*.
- New: terminal zones use a classic console (`conhost.exe`) by default, or Alacritty, WezTerm, mintty or ConEmu when installed. Windows Terminal windows are not moved, and on Windows 11 neither are windows of Command Prompt and PowerShell, which open in the Windows Terminal process.
- New: the editor marks terminals whose windows Windows Terminal takes over (Windows Terminal always, Command Prompt and PowerShell while Windows 11 hands their console to Windows Terminal): a hint in the application picker and the inspector, and a zone using one fails at once without starting anything instead of after 5 s. The classic console is listed as **Console Host** in the application picker.
- Known limits: windows of programs running as administrator cannot be moved; windows on other virtual desktops and running terminal windows with a script are not reused.

### Installation and updates

- New: per-user installer `install.sh` (one `curl | bash` command) and `herdctrl-update` with `--check`, `--reinstall`, `--extension`, `--uninstall` and `--purge`. Downloads are verified against `SHA256SUMS`; `--archive` for a local file does not check checksums. It works for releases from 0.2.0 on.
- New: the tray checks for releases once a day (one HTTPS request to github.com), notifies once and adds **Update to X…** to its menu. **Check for updates daily** and `HERDCTRL_NO_UPDATE_CHECK` turn the check off.
- New: the editor header shows an **Update available** pill with **Update now** and **What's new**.
- New: `herdctrl --version` and `herdctrl --help`. State is kept in `update.json` and an installed-version stamp.

## [0.1.0] – 2026-11-15

First version, developed on `feature/initial-app` from 2026-10-31 to 2026-11-10.

### Editor

- New: draw views as zones on a true-to-scale preview of all monitors. Zones can be moved, resized and dragged onto other monitors. They snap to borders, halves, thirds, quarters and neighbouring zones without overlapping. **Align edges** tidies them up, and overlaps are flagged instead of rewritten.
- New: application picker for installed desktop apps, with search and keyboard control. Apps already in use come first, terminals are marked, and **Custom command…** stays available.
- New: programs inside a terminal (for example `herdr` in Ptyxis) and custom commands with **Run in terminal**. The default terminal comes from `xdg-terminal-exec` or a list of known terminals.
- New: record hotkeys by pressing the whole combination, including Super. Combinations without a modifier are refused.
- New: "Werkbank" interface with dark, light and system themes and embedded Inter and JetBrains Mono fonts. It adds status pills in the header, a zone list in launch order, a properties panel, a first-start checklist, Ctrl+S to save and a prompt on close.
- New: **Identify monitors** shows monitor numbers on the screens. **Duplicate view** copies a view without its hotkey, and **Delete view** asks for confirmation.

### Launching and windows

- New: open windows are reused instead of started twice. Several zones of the same app each get their own window, never guessed from window titles. New windows are opened through the desktop entry's new-window action.
- New: progress per zone (*opening…*, *placed*, *failed*), **Retry zone** for failed zones and a log. Error messages name the app and the timeout.
- New: newly opened windows are placed again after 0.25, 0.75 and 1.75 seconds, because apps such as Ptyxis or Zen restore their remembered size afterwards.
- New: on GNOME, zones fill the work area, so the top bar and dock stay free.
- Fixed: apps that updated themselves (executable shown as *(deleted)*) are recognized again.
- Fixed: launches of the same app run one after another, so zones no longer take each other's windows.

### Memory

- New: the editor draws with Vulkan and opens only the driver of the installed GPU. It needs 28.8 to 30.5 instead of 77.3 MB and is visible after 30 instead of 59 ms (Intel GPU, GNOME 50). egui's bundled fonts are dropped; three symbols were replaced or are painted instead. On laptops with two GPUs, the discrete one stays asleep. Without a usable Vulkan device it falls back to OpenGL by itself (then about 85 MB); `HERDCTRL_RENDERER=glow` forces that. Programs HerdCtrl starts do not inherit the editor's driver selection. The binary grows to 9.2 MB.

### Tray and hotkeys

- New: `herdctrl --tray` owns the global hotkeys with about 2 MB of its own memory, even while the editor is closed. Its menu launches views, opens the editor, toggles **Start at login** and quits HerdCtrl. It picks up configuration changes within about a second and reports errors as desktop notifications.
- Fixed: without a tray host (for example while the screen is locked), the tray's memory grew with every attempt to register the icon (observed: from 1.8 to 19 MB of its own memory during an hour of screen lock). It now waits for a host instead of registering the icon again and again.

### GNOME 50 / Wayland

- New: bundled GNOME Shell extension with a versioned D-Bus interface for monitors, work area, windows and global shortcuts. HerdCtrl calls it directly over D-Bus instead of spawning `gdbus`.

### Documentation and checks

- New: MIT License.
- New: release workflow for `v*` tags. It builds the Linux files, signs `SHA256SUMS` keylessly with Sigstore, adds a GitHub build attestation and only creates a draft for the maintainer to publish. Both manuals describe how to verify a download.
- Docs: README modelled on Shellherd with a gallery, a complete user guide in English and German, the design system, instructions for the screenshots, `CLAUDE.md`, and the `run-app` and `feature-pipeline` skills.
- Tests: interaction tests with `egui_kittest` that need no GPU. Also opt-in screenshots, an X11 integration under Xvfb and Openbox in CI (now measured with `xwininfo`), a Rust↔GJS protocol test and live GNOME tests.
- Measured: see *Memory*; the tray needs 1.8 MB of its own memory. Details in [VALIDATION.md](VALIDATION.md).
