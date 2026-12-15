<div align="center">

<img src="assets/HerdCtrl-Iconset/herdctrl.png" width="128" alt="HerdCtrl logo">

# HerdCtrl

**Your whole desk, one hotkey away.**<br>
Draw zones on your monitors, assign an app to each, and herd every window into place.

[![CI](https://github.com/pelmenipower/HerdCtrl/actions/workflows/ci.yml/badge.svg)](https://github.com/pelmenipower/HerdCtrl/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-2E7D32)](LICENSE)
![Linux](https://img.shields.io/badge/Linux-X11%20%7C%20GNOME%2050%20Wayland-E95420?logo=linux&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)
![Rust](https://img.shields.io/badge/built%20with-Rust-B7410E?logo=rust&logoColor=white)

[Install](#install) · [Quick start](#quick-start) · [User guide](docs/manual.md) · [Handbuch (DE)](docs/handbuch.md) · [Changelog](CHANGELOG.en.md)

<br>

<img src="docs/images/screenshot-editor.png" alt="HerdCtrl Command Center: workspaces on the left, five zones on four displays in the middle, the launch sequence below and the properties of a Ptyxis terminal running herdr on the right" width="100%">

</div>

## Why HerdCtrl

You open the same windows every morning: a browser on the left screen, the editor in the middle, two terminals running specific programs below. HerdCtrl turns that routine into a **workspace** you draw once. Press its hotkey and HerdCtrl starts whatever is missing, reuses what is already open and moves every window into its zone, across all your monitors.

- **Native and small.** Written in Rust with `egui`. No Electron, no Node.js, a single binary under 10 MB.
- **Exact, not guessed.** Windows are matched by process, never by title, and checked again before every move.
- **Readable configuration.** Everything lives in one JSON file you can read, diff and back up.

## Features

**Design your workspace**
- **Visual zone editor:** draw zones on a true-to-scale map of all monitors, then move, resize and drag them between monitors. Zones snap to borders, halves, thirds, quarters and their neighbours without overlapping.
- **Applications, not command lines:** choose any installed app, shown with its real icon, from a searchable list. Apps you already use come first, terminals are marked, and **Custom command…** is always there.
- **Terminal programs:** run `herdr`, `htop` or any other program inside your terminal (Ptyxis, GNOME Terminal, Console, Ghostty, kitty and more).
- **Multi-monitor aware:** negative offsets, mixed resolutions and scaling. Zones respect panels, docks and the taskbar.

**Launch it**
- **Global hotkeys from a tiny tray process:** `herdctrl --tray` owns the hotkeys and lists every workspace in its menu. It keeps running after you close the editor and can start at login.
- **Reuses open windows:** an open window of the right app is moved instead of starting a second one. Several zones with the same app each get their own window.
- **Live launch sequence:** every zone shows *waiting*, *placing*, *placed* or *failed*. **Abort** stops the search without closing anything, and **Retry n failed** repeats only what failed.
- **Event log:** a timestamped history of launches, saves, tray messages and display errors.

**Work fast**
- **Command palette:** `Ctrl K` finds every action by name, with its shortcut next to it.
- **Keyboard first:** every action has a shortcut; zones can be focused with Tab and nudged with the arrow keys.
- **Dark, light or system theme**, IBM Plex type and support for the system's reduced-motion setting.

**Runs where you work**
- **Linux:** Ubuntu on X11 and GNOME 50 on Wayland (with the bundled Shell extension).
- **Windows 10 and 11:** the same editor, tray and hotkeys, natively. Microsoft Store apps such as Notepad can be chosen like any other app. Console zones use a classic console window, and the editor says when a chosen shell would open in Windows Terminal instead.
- **One-command install and updates** per user, with checksum verification and no administrator rights.

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-launching.png" alt="A workspace launching: some zones placed, one placing and the rest waiting, with an Abort button in the header"></td>
    <td width="50%"><img src="docs/images/screenshot-launch-failed.png" alt="Light theme after a launch in which one Zen Browser zone failed, with a Retry 1 failed button in the footer and the failure in the launch sequence"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Live progress</b> for every zone while a workspace launches</sub></td>
    <td align="center"><sub><b>Failures are explicit</b> and can be retried on their own</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-app-picker.png" alt="Application picker with a search field, apps used in your workspaces first and terminal apps marked"></td>
    <td width="50%"><img src="docs/images/screenshot-command-palette.png" alt="Command palette listing launch and workspace actions with their keyboard shortcuts"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Pick an installed app</b> with the keyboard or the mouse</sub></td>
    <td align="center"><sub><b>Command palette:</b> every action, one shortcut away</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-displays.png" alt="Displays page listing four displays with resolution, scale, work area and position"></td>
    <td width="50%"><img src="docs/images/screenshot-hotkey.png" alt="Hotkey recorder waiting for a key combination next to the workspace name"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Displays</b> with work areas and positions</sub></td>
    <td align="center"><sub><b>Record a global hotkey</b> by pressing the combination</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/screenshot-editor-light.png" alt="The Command Center in the light theme"></td>
    <td width="50%"><img src="docs/images/screenshot-first-run.png" alt="First-start card with three steps: desktop detected, create your first workspace, start at login"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Light theme</b></sub></td>
    <td align="center"><sub><b>First start</b> walks you through the setup</sub></td>
  </tr>
</table>

<sub>Rendered from the real editor code with fixed sample data, so no personal windows or paths appear. [How they are made](docs/images/README.md).</sub>

## Supported platforms

| Platform | Status |
|---|---|
| Ubuntu **X11** with an EWMH window manager | ✅ Supported, uses `xrandr` and `wmctrl` |
| **GNOME 50 on Wayland** | ✅ Supported with the bundled HerdCtrl Shell extension; native Wayland and XWayland windows |
| **Windows 10 / 11** (x86_64) | ✅ Supported, see [HerdCtrl on Windows](docs/manual.md#herdctrl-on-windows) |
| Other Wayland compositors (KDE, Hyprland, Sway, …) | ❌ Not supported; HerdCtrl says so instead of silently trying |

## Install

**Linux** (releases from 0.2.0 on), per user, with checksum verification:

```sh
curl -fsSL https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.sh | bash
```

**Windows 10 / 11**, in PowerShell, per user and without administrator rights:

```powershell
irm https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.ps1 | iex
```

Update with `herdctrl-update`, from the tray menu or from the editor's update notice. `herdctrl-update --uninstall` removes HerdCtrl, and `--purge` also removes the configuration. The daily update check can be turned off; see [Update check and privacy](docs/manual.md#update-check-and-privacy). The Windows executable is not code-signed, so SmartScreen may warn on first start ([details](docs/manual.md#install-on-windows)).

On **GNOME 50 / Wayland**, install the Shell extension once, log out and back in, then enable it:

```sh
bash scripts/install-gnome-extension.sh
gnome-extensions enable herdctrl@herdctrl.local
```

The **Displays** page should then show **GNOME 50 · Wayland** and **Extension connected**. The tray icon on GNOME needs the AppIndicator extension, which Ubuntu enables by default.

<details>
<summary><b>Build from source</b></summary>

<br>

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

On Windows, install the Visual Studio Build Tools (workload *Desktop development with C++*) and run `cargo build --release --locked`. More in the [user guide](docs/manual.md#installation).

</details>

## Quick start

1. Start `herdctrl`. The first-start card checks your desktop and monitors.
2. Click **New workspace**, then **Draw zone**, and drag a rectangle on a monitor.
3. Pick an app. For a terminal, also enter the **Program in terminal**, for example `herdr`.
4. Click **Record** next to the workspace name and press a combination such as `Super Alt D`.
5. **Save** (`Ctrl S`), then press your hotkey or click **Launch** (`Ctrl Enter`).

The tray keeps listening for the hotkey after you close the editor. Turn on **Start at login** to have it ready after every login.

## Measured footprint

| Target | Measured on Linux | |
|---|---|---|
| Binary < 15 MB | 9.2 MB release binary | ✅ |
| Warm start < 100 ms | 30 ms to a visible editor window (median of 5, three series, GNOME 50) | ✅ |
| RAM < 30 MB | Editor 28.8 to 30.5 MB VmRSS with Vulkan on an Intel GPU; tray 8.7 MB | ⚠️ borderline |

The editor draws with Vulkan and loads only your GPU's driver, which avoids the roughly 40 MB LLVM library that Mesa's OpenGL driver pulls in. Without a usable Vulkan device it falls back to OpenGL (about 85 MB). Methods, dates and the Windows measurements are in [VALIDATION.md](VALIDATION.md).

## Documentation

| | |
|---|---|
| [User guide](docs/manual.md) · [Handbuch](docs/handbuch.md) | Everything about workspaces, zones, launching, the tray and troubleshooting |
| [Changelog](CHANGELOG.en.md) · [Änderungen](CHANGELOG.md) | What changed in each release |
| [Product spec](PRD.md) | Requirements and scope |
| [Design system](docs/design-system.md) | Colours, type, spacing and components of the interface |
| [Measurements](VALIDATION.md) | How size, start time and memory were measured |

## Contributing

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Contributors and coding agents follow [AGENTS.md](AGENTS.md) and [PRD.md](PRD.md). The [development section](docs/manual.md#development) of the user guide covers the X11 and GNOME integration tests, UI snapshots and memory measurement. Pull requests target `staging`; `main` only receives merges from `staging`.

## License

HerdCtrl is released under the [MIT License](LICENSE). The interface embeds IBM Plex Sans Condensed and IBM Plex Mono under the SIL Open Font License 1.1 (license texts in [`assets/fonts`](assets/fonts)).
