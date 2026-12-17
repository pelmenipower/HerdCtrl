<div align="center">

<img src="assets/HerdCtrl-Iconset/herdctrl.png" width="112" alt="HerdCtrl logo">

# HerdCtrl

**Draw zones on your monitors, assign an app to each, and herd every window into place with one hotkey.**

[![CI](https://github.com/pelmenipower/HerdCtrl/actions/workflows/ci.yml/badge.svg)](https://github.com/pelmenipower/HerdCtrl/actions/workflows/ci.yml)
![Platform](https://img.shields.io/badge/platform-Ubuntu%20X11%20%7C%20GNOME%2050%20Wayland%20%7C%20Windows%2010%2F11-E95420)
![Rust](https://img.shields.io/badge/Rust-egui%20%2F%20eframe-B7410E)

[User guide (English)](docs/manual.md) · [Handbuch (German)](docs/handbuch.md) · [Changelog](CHANGELOG.en.md) · [Änderungen (German)](CHANGELOG.md) · [Measurements](VALIDATION.md) · [Product spec](PRD.md)

</div>

<p align="center">
  <img src="docs/images/screenshot-editor.png" alt="HerdCtrl Command Center: workspaces on the left, five zones on four displays in the middle, the launch sequence below and the properties of a Ptyxis terminal running herdr on the right" width="100%">
</p>

HerdCtrl is a small native app for Linux and Windows for people who open the same window setup every day: browsers, editors and terminals running specific programs, spread over several monitors. You draw the setup once as a **workspace**. A click or a global hotkey then starts what is missing and moves every window into its zone. Windows that are already open are reused.

It is written in Rust with `egui`, has no Electron or Node.js runtime, and keeps its configuration in one readable JSON file.

## Features

- **Command Center interface:** a header with the one gold **Launch** button, a workspace list, the display map and the launch sequence in the middle, and an inspector for the selected zone. Colour carries meaning only: gold for action and selection, green for placed, red for failures.
- **Command palette:** press `Ctrl K` to find every action by name, with its shortcut shown next to it.
- **Visual zone editor:** draw zones on a true-to-scale preview of all monitors, then move, resize and drag them onto another monitor. Snapping docks zones to borders, halves, thirds, quarters and neighbouring zones without overlaps.
- **Applications, not command lines:** pick any installed desktop app, shown with its own icon, from a searchable list. Apps you already use come first, terminals are marked, and **Custom command…** remains available.
- **Terminal programs:** run `herdr`, `htop` or any other program inside your terminal (Ptyxis, GNOME Terminal, Console, Ghostty, kitty and more). Repeated launches reuse the running session.
- **Reuses open windows:** an open window of the right app is moved instead of starting a second one. Several zones with the same app each get their own window, and HerdCtrl never guesses from window titles.
- **Global hotkeys from a tiny tray process:** `herdctrl --tray` owns the hotkeys and shows a tray menu with every workspace. It needs about 2 MB of its own memory, keeps running after you close the editor, and can start at login.
- **Launch sequence and abort:** the sequence table lists every zone in start order and can be reordered by dragging. While a workspace launches, each zone shows *waiting*, *placing*, *placed* or *failed*, and **Abort** stops the search for windows that are still missing (it never closes programs). **Retry n failed** repeats only the failed zones, and errors from the tray arrive as desktop notifications.
- **Event log:** the footer summarises the last launch (for example *6 of 6 placed in 5.0 s*); **Show event log** opens a timestamped list of launches, saves, tray messages and display errors.
- **Keyboard control:** every action has a shortcut or a palette entry, and zones on the map can be focused with Tab and nudged with the arrow keys (1 % per step, `Shift` resizes, `Alt` skips snapping).
- **Respects panels and docks:** on GNOME, zones fill each monitor's work area, so the top bar and a fixed dock stay visible.
- **Multi-monitor aware:** negative offsets, mixed resolutions and scaling. **Identify displays** shows the matching number on every screen.
- **One-command install and updates:** `install.sh` and `herdctrl-update` install per user, verify checksums, and the tray and editor tell you when a new release is out.
- **Windows 10 and 11:** the same editor, tray and hotkeys run natively on Windows, installed per user with `install.ps1` and no administrator rights. Microsoft Store apps such as Notepad can be chosen like any other app.
- **Dark, light or system appearance:** the system setting is read from the XDG settings portal on Linux and the Windows app theme setting on Windows. IBM Plex Sans Condensed and IBM Plex Mono are embedded, and the interface honours the system's reduced-motion setting.

## Screenshots

These images are rendered from the real editor code with fixed sample data, not from a live desktop, so they contain no personal windows or paths. [How to reproduce them](docs/images/README.md).

<table>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-launching.png" alt="A workspace launching: some zones placed, one placing and the rest waiting, with an Abort button in the header"></td>
    <td width="50%"><img src="docs/images/screenshot-launch-failed.png" alt="Light theme after a launch in which one Zen Browser zone failed, with a Retry 1 failed button in the footer and the failure in the launch sequence"></td>
  </tr>
  <tr>
    <td align="center"><sub>Live progress per zone while a workspace launches</sub></td>
    <td align="center"><sub>A failed zone is marked and can be retried on its own</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-app-picker.png" alt="Application picker with a search field, apps used in your workspaces first and terminal apps marked"></td>
    <td width="50%"><img src="docs/images/screenshot-hotkey.png" alt="Hotkey recorder waiting for a key combination next to the workspace name"></td>
  </tr>
  <tr>
    <td align="center"><sub>Pick an installed app with the keyboard or mouse</sub></td>
    <td align="center"><sub>Record a global hotkey by pressing the whole combination</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-editor-light.png" alt="The Command Center in the light theme"></td>
    <td width="50%"><img src="docs/images/screenshot-first-run.png" alt="First-start checklist: GNOME extension connected, four monitors detected, create your first workspace, start at login"></td>
  </tr>
  <tr>
    <td align="center"><sub>Light theme</sub></td>
    <td align="center"><sub>First start walks through the setup</sub></td>
  </tr>
</table>

## Supported desktops

| Session | Status |
|---|---|
| Ubuntu **X11** with an EWMH window manager | Supported. Uses `xrandr` and `wmctrl`. |
| **GNOME 50 on Wayland** | Supported with the bundled HerdCtrl Shell extension. Native Wayland and XWayland windows. |
| **Windows 10/11** (x86_64) | Supported. Per-user install with `install.ps1`; see [HerdCtrl on Windows](docs/manual.md#herdctrl-on-windows). |
| Other Wayland compositors (KDE, Hyprland, Sway, …) | Not supported. HerdCtrl says so instead of silently trying. |

## Install

On Linux, for releases from 0.2.0 on, one command installs HerdCtrl for the current user and verifies the download:

```sh
curl -fsSL https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.sh | bash
```

Update later with `herdctrl-update`, from the tray menu or with the editor's update notice; remove it with `herdctrl-update --uninstall` (`--purge` also removes the configuration). The daily update check can be turned off; see the [user guide](docs/manual.md#update-check-and-privacy).

On Windows 10/11, run this in PowerShell (per user, no administrator rights):

```powershell
irm https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.ps1 | iex
```

The executable is not code-signed, so SmartScreen may warn on first start; see the [user guide](docs/manual.md#install-on-windows).

## Install from source

Signed x86_64 builds for Ubuntu 24.04 or newer are on the [Releases page](https://github.com/pelmenipower/HerdCtrl/releases); the [user guide](docs/manual.md#verify-a-download) explains how to verify them. To build it yourself, use a stable Rust toolchain ([rustup](https://rustup.rs)):

```sh
sudo apt-get install build-essential pkg-config libx11-dev libxi-dev libxcursor-dev \
  libxrandr-dev libxkbcommon-dev libxkbcommon-x11-0 libxcb-xkb1 libgl1-mesa-dev \
  libvulkan1 mesa-vulkan-drivers wmctrl x11-xserver-utils
git clone https://github.com/pelmenipower/HerdCtrl.git
cd HerdCtrl
cargo build --release --locked
./target/release/herdctrl
```

On **GNOME 50 / Wayland**, install the Shell extension once, log out and back in, then enable it:

```sh
bash scripts/install-gnome-extension.sh
gnome-extensions enable herdctrl@herdctrl.local
```

The **Displays** page of the editor should then show **GNOME 50 · Wayland** and **Extension connected**. On GNOME, the tray icon needs the AppIndicator extension, which Ubuntu enables by default. More details are in the [user guide](docs/manual.md#installation).

## Quick start

1. Start `herdctrl`. The first-start card checks the extension and your monitors.
2. Click **New workspace**, then **Draw zone**, and drag a rectangle on a monitor.
3. Pick an app. For a terminal, also enter the **Program in terminal**, for example `herdr`.
4. Click **Record** next to the workspace name and press a combination such as Super+Alt+D.
5. **Save** (Ctrl+S) and press your hotkey, or click **Launch** (`Ctrl Enter`).

The tray keeps listening for the hotkey after you close the editor. Turn on **Start at login** to have it ready after every login.

## Measured footprint

| Target (PRD) | Measured | |
|---|---|---|
| Binary < 15 MB | 9.2 MB release binary | ✅ |
| Warm start < 100 ms | 30 ms to a visible editor window (median of 5, three series, GNOME 50) | ✅, measured to window visibility, not first frame |
| RAM < 30 MB | Editor: 28.8 or 30.5 MB VmRSS with the Vulkan renderer on an Intel GPU, depending on the start (was 77 MB). Tray: 8.7 MB VmRSS | ⚠️ borderline: met in some starts only; AMD and NVIDIA not measured |

The editor draws with Vulkan and loads only the driver of your GPU, which avoids the roughly 40 MB LLVM library that Mesa's OpenGL driver pulls in. The remaining 1.8 MB difference between starts is a command-buffer pool inside Intel's Vulkan driver whose size depends on start-up timing. Without a usable Vulkan device it falls back to OpenGL by itself (about 85 MB). On AMD GPUs the Vulkan driver links LLVM too, so the saving is smaller there. How these numbers were taken is in [VALIDATION.md](VALIDATION.md).

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

Contributors and coding agents follow [AGENTS.md](AGENTS.md) (rules) and [PRD.md](PRD.md) (product spec). The [user guide](docs/manual.md#development) explains the integration tests on X11 and GNOME, the UI snapshots and the memory measurement. Pull requests go to `staging`; `main` only receives merges from `staging`.

## License

HerdCtrl is released under the [MIT License](LICENSE). The interface uses IBM Plex Sans Condensed and IBM Plex Mono under the SIL Open Font License 1.1 (license texts in `assets/fonts`).
