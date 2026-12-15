# Product Requirement Document (PRD): HerdCtrl

**Project Name:** HerdCtrl  
**Version:** 1.0 (Specification)  
**Target OS:** Ubuntu (Linux / X11), plus GNOME 50 on Wayland via the HerdCtrl Shell extension, plus Windows 10/11 (x86_64) via the Win32 API

**Tech Stack:** Rust (`egui` / `eframe`, `serde_json`, `wmctrl` / X11 API bindings)

---

## 1. Executive Summary

**HerdCtrl** is a native, minimalist, cross-platform desktop application designed to define screen layouts visually, assign applications or terminal commands to designated grid zones, and orchestrate their launch and positioning with a single click or global hotkey.

Derived from the concept of a sheepdog herding its pack, **HerdCtrl** keeps application windows, custom scripts, and terminal sessions strictly organized in their designated places across multi-monitor setups.

---

## 2. Core Objectives

1. **Zero-Bloat Performance:** Built entirely in Rust using `egui` (Immediate Mode GUI), compiling to a lightweight, fast, single executable without heavy web runtimes (No Electron / Node.js).
2. **Multi-Monitor Awareness:** Full detection of multiple physical displays, taking into account native resolution, offsets, and scaling.
3. **Visual Grid Editor:** Interactive canvas to draw, drag, and resize application zones across monitor representations.
4. **Automated Window Herding:** Execute terminal commands or binaries, poll for window handles, and position them accurately via absolute pixel translation derived from percentage-based zones.
5. **Global System Hotkeys:** Trigger complete workspace layouts seamlessly via custom system-wide keyboard shortcuts or an in-app dashboard.

---

## 3. Target Audience

Power users, developers, and sysadmins who frequently open complex setups (e.g., specific terminal sessions running scripts alongside browsers and editors) and need an instant, reliable way to organize them into exact display regions.

---

## 4. Functional Requirements

### 4.1. Display & Multi-Monitor Support
* **Hardware Detection:** Automatically query connected display devices, capturing width, height, scale factor, and position coordinates $(X, Y)$ relative to the virtual screen space.
* **Canvas Preview:** Render an interactive canvas representing the physical monitor setup accurately.

### 4.2. Visual Zone Canvas (The Herd Editor)
* **Drag-and-Drop Drawing:** Draw rectangular zones per screen using mouse input.
* **Relative Percentage Coordinates:** Store zone position and bounds in relative float percentages ($0.0$ to $1.0$). If resolution or monitor scale changes, zones rescale dynamically.
* **Zone Properties:** Each zone contains:
  * **Zone Name:** Friendly label (e.g., *"Terminal Top-Right"*).
  * **Command / Executable:** Executable path or inline command (e.g., `alacritty -e herdr` or `zen-browser`).
  * **Launch Delay (ms):** Optional delay buffer to allow heavy applications time to spawn before applying movement vectors.

### 4.3. Workspace Management
* **Named Workspaces:** Save combinations of zones as a distinct "Workspace" (e.g., *"Dev Setup"*, *"Writing Mode"*). Earlier versions called them "views"; the JSON key `views` stays for compatibility (see 4.9).
* **Configuration File:** Persist all workspaces, zones, monitor rules, and hotkey bindings in a clean, human-readable JSON file stored at `~/.config/herdctrl/layouts.json`.

### 4.4. Triggering Mechanisms
* **Dashboard Launcher:** Visual buttons inside the HerdCtrl GUI to launch any Workspace instantly.
* **Global Hotkeys:** Assign custom key combinations (e.g., `Super + Shift + C`) to trigger specific workspaces globally, even when HerdCtrl is running in the background.
* **Tray Process (user-approved scope extension):** A lightweight background process without an editor window owns the global hotkeys and shows a system tray icon (StatusNotifierItem). Its menu launches workspaces, opens the editor, toggles start at login and quits. It reloads the configuration after saving and reports errors as desktop notifications.

### 4.5. The Launch & Move Engine (Linux/Ubuntu X11 Execution Pipeline)
Upon triggering a Workspace:
1. **Geometry Calculation:** Query active screen geometries; calculate target pixel dimensions $(X, Y, W, H)$ from the saved relative percentage bounds.
2. **Process Spawning:** Launch each zone's defined shell command asynchronously via `std::process::Command`, recording the target Process ID (PID).
3. **Window Polling:** Execute an asynchronous polling loop to wait until a valid window handle associated with the process appears in the window manager window stack.
4. **Window Manipulation:** Apply position and resize attributes to the window handle using native system calls / `wmctrl` (`wmctrl -r <WINDOW> -e 0,x,y,w,h`).

---

### 4.6. GNOME / Wayland support (user-approved scope extension)

* Support the current Ubuntu GNOME 50 Wayland desktop through a bundled, separately enabled GNOME Shell extension. Keep the Rust application and X11 backend; no Electron or Node.js runtime is required.
* The extension exposes a versioned session D-Bus bridge for logical monitor geometry, connector names and scaling, process-associated windows, window movement/resizing, and global shortcuts. Both native Wayland and XWayland application windows are eligible.
* Use compositor logical coordinates consistently for the canvas and placement; do not multiply them by monitor scale again. Existing percentage-based layouts remain compatible.
* The Rust UI may run via XWayland. This does not limit the compositor bridge to X11 windows.
* Missing/disabled extensions, shortcut conflicts, disconnected monitors and unsupported Wayland compositors must produce actionable messages. Never silently route Wayland window control through `wmctrl`.
* Keep bridge calls and shortcut polling outside the UI thread, bound helper calls with timeouts, release shortcut grabs on disable and after an expired application heartbeat, and do not move unrelated windows.
* Provide repeatable bridge/protocol tests and extension installation instructions. Real GNOME desktop acceptance remains distinct from simulated tests. Support for other GNOME versions requires explicit compatibility verification.

---

### 4.7 Installation and updates (user-approved scope extension)

* Linux releases install per user with one command: `install.sh` (Windows uses `install.ps1`, see 4.8). It downloads the signed release, verifies every file against the release's `SHA256SUMS` before installing anything (and the Sigstore bundle when `cosign` is available), places the executable in `~/.local/bin`, adds the desktop entry and icons, installs the GNOME Shell extension on GNOME/Wayland, and installs missing runtime packages through APT, the only step that needs sudo.
* Running the installer again updates. It stops a running tray, installs, starts the tray with the new version, and points an existing autostart entry at the installed executable. `--check` reports the installed and latest version without installing; `--uninstall` removes the installation and keeps the configuration unless asked otherwise. The installer never executes a previously installed executable to learn its version.
* The tray checks for a newer release at most once a day with a single HTTPS request to the GitHub releases page (no account, no telemetry beyond the IP address and curl's user agent), notifies once per new version, and offers the update in its menu; the editor shows it in the header. The check can be turned off. The application never downloads or replaces itself: the installer, started in a terminal on request, is the only update path.
* `herdctrl --version` prints the version and unknown arguments are rejected instead of starting the editor. The tray releases its hotkey grabs and lock on SIGTERM, so an updater can restart it without waiting for the extension's heartbeat expiry.

### 4.8 Windows support (user-approved scope extension)

* Windows 10/11 (x86_64) is a supported desktop with the same editor, launcher, tray, hotkeys, autostart, update check and installer as Linux. Window control uses the Win32 API: windows are listed by process ID, the process ID is verified before every move, invisible DWM frame borders are compensated, maximized windows are restored first, and the process runs per-monitor DPI aware v2 so zones map to physical pixels on mixed-DPI setups.
* Monitors come from `EnumDisplayMonitors` (device name `DISPLAYn`, work area, effective DPI as scale). Applications come from Start menu shortcuts and from the Apps folder (packaged/Store apps, identified by their AppUserModelID). Packaged apps start through the shell's activation manager; the process ID it returns is the root for window matching (only that process, never its earlier children), and running packaged processes are recognised by their AppUserModelID (user-approved extension, 2026-12-09). Windows Terminal packages are not listed: one Windows Terminal process hosts every console window, so its windows cannot be matched safely. Command Prompt and PowerShell stay listed. When the Windows 11 default terminal hands their console window to Windows Terminal, the editor marks them, and a zone using them or Windows Terminal itself fails before anything starts. The classic console (`conhost.exe`) is listed as **Console Host** (user-approved extension, 2026-12-15). Windows of elevated processes cannot be moved from a non-elevated HerdCtrl.
* Configuration lives in `%LOCALAPPDATA%\herdctrl\layouts.json`; `XDG_CONFIG_HOME` overrides it on every platform. Start at login is a `HKCU\…\Run` value. The tray stops on a named event instead of SIGTERM, so `install.ps1` can restart it.
* `install.ps1` installs per user into `%LOCALAPPDATA%\Programs\HerdCtrl`, verifies every download against `SHA256SUMS`, adds a Start menu shortcut and the user PATH, and updates, checks and uninstalls like `install.sh`. Releases ship one `SHA256SUMS` covering the Linux and Windows assets.

### 4.9 Editor interface "Command Center" (user-approved scope extension)

* The editor follows `docs/design-system.md` (from `docs/design/DESIGN.md`, 2026-12-09): dark default and light theme from one token set, IBM Plex Sans Condensed and IBM Plex Mono embedded in the binary, a 16 px vector icon set drawn without extra crates, and no gradients, glows or shadows.
* Application rows in the picker and the inspector show the application's own icon (the shell icon on Windows, a PNG from the icon theme on Linux) and fall back to a letter tile. Icons load on a worker after the application list (user-approved extension, 2026-12-09).
* Window layout: header (logo, command palette, tray status, save, the single primary **Launch** button), navigation (workspaces, then Displays and Settings), work area (title row, monitor map, launch sequence), an inspector shown only while a zone is selected (an overlay below 1100 px width) and a footer with the last launch and the event log. Minimum window size 960 × 600.
* Zones show six states on the map: idle, selected, pending, placing, placed and failed, always with a word or icon besides the colour. The launch sequence is a table (`#`, application, display, delay, status) whose row order is the zone order in `layouts.json`; rows can be dragged to reorder.
* While a workspace launches, **Launch** becomes **Abort · n / m**. Abort stops waiting for windows and reports the remaining zones as aborted; it never ends processes HerdCtrl started.
* A command palette (`Ctrl K`) reaches every editor action and shows its shortcut. An event log with local time and level (`OK`, `RUN`, `ERR`, `INFO`) opens from the footer. Zones can be moved and resized with the keyboard; motion follows the system's reduced-motion setting.
* The UI, tray, notifications and documentation call layouts "workspaces". The configuration format is unchanged: existing `layouts.json` files load without migration.

---

## 5. System Architecture & File Structure

```text
herdctrl/
├── Cargo.toml
├── install.sh        # Per-user installer and updater (installed as herdctrl-update)
├── update.sh         # Update entry point for the release page
├── install.ps1       # Windows per-user installer and updater (installed as herdctrl-update.ps1)
├── assets/
│   ├── icon.png
│   ├── fonts/        # IBM Plex (SIL OFL 1.1)
│   └── icons/        # SVG sources of the icon set
└── src/
    ├── main.rs           # Application entrypoint & event loop
    ├── cli.rs            # Command-line modes (--tray, --version, --help)
    ├── tray.rs           # Background tray process & global hotkeys
    ├── tray/             # Platform tray icons, notifications, autostart (linux.rs, windows.rs)
    ├── ui/
    │   ├── mod.rs        # UI module routing
    │   ├── theme.rs      # Design tokens, fonts, building blocks (theme/tokens.rs)
    │   ├── icons.rs      # Vector icon set
    │   ├── app_tile.rs   # Application icon or letter tile
    │   ├── canvas.rs     # Interactive monitor canvas & zone drawing logic
    │   ├── sequence.rs   # Launch sequence table
    │   ├── actions.rs    # Editor actions, shortcuts, command palette entries
    │   └── dashboard.rs  # Main workspace manager: header, navigation, work area, inspector, footer
    ├── core/
    │   ├── mod.rs
    │   ├── config.rs     # JSON load/save mechanisms
    │   ├── icons.rs      # Application icons (RGBA) and the icon worker
    │   ├── update.rs     # Release check state, version parsing, updater launch
    │   ├── monitor.rs    # Monitor discovery & coordinate translation
    │   └── launcher.rs   # Async process execution & handle polling
    └── os/
        ├── mod.rs        # Platform abstraction layer
        ├── linux.rs      # Ubuntu / X11 window positioning & wmctrl integration
        ├── gnome.rs      # GNOME 50 / Wayland bridge to the Shell extension
        └── windows/      # Win32 monitors, window placement, processes, app activation, icons, registry
```

---

## 6. Non-Functional Requirements

* **Binary Size:** $< 15 \text{ MB}$ compiled binary.
* **Startup Time:** $< 100 \text{ ms}$ warm start.
* **Memory Footprint:** $< 30 \text{ MB}$ RAM footprint when active.
* **Reliability:** Timeout mechanisms on window handle polling (default $5 \text{ seconds}$) to prevent non-blocking UI freezes if an app fails to start.

---

## 7. Future Scope (v1.x+)

* macOS support via Accessibility API (`AXUIElement`).
* Additional Wayland compositor integrations (e.g., Hyprland / KDE Plasma IPC); GNOME 50 is covered by section 4.6.
