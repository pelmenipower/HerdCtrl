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

### 4.3. View Management (Workspace Profiles)
* **Named Views:** Save combinations of zones as a distinct "View" (e.g., *"Dev Setup"*, *"Writing Mode"*).
* **Configuration File:** Persist all views, zones, monitor rules, and hotkey bindings in a clean, human-readable JSON file stored at `~/.config/herdctrl/layouts.json`.

### 4.4. Triggering Mechanisms
* **Dashboard Launcher:** Visual buttons inside the HerdCtrl GUI to launch any View instantly.
* **Global Hotkeys:** Assign custom key combinations (e.g., `Super + Shift + C`) to trigger specific views globally, even when HerdCtrl is running in the background.
* **Tray Process (user-approved scope extension):** A lightweight background process without an editor window owns the global hotkeys and shows a system tray icon (StatusNotifierItem). Its menu launches views, opens the editor, toggles start at login and quits. It reloads the configuration after saving and reports errors as desktop notifications.

### 4.5. The Launch & Move Engine (Linux/Ubuntu X11 Execution Pipeline)
Upon triggering a View:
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
* Monitors come from `EnumDisplayMonitors` (device name `DISPLAYn`, work area, effective DPI as scale). Applications come from Start menu shortcuts; Microsoft Store (MSIX) apps are not listed yet. Windows of elevated processes cannot be moved from a non-elevated HerdCtrl.
* Configuration lives in `%LOCALAPPDATA%\herdctrl\layouts.json`; `XDG_CONFIG_HOME` overrides it on every platform. Start at login is a `HKCU\…\Run` value. The tray stops on a named event instead of SIGTERM, so `install.ps1` can restart it.
* `install.ps1` installs per user into `%LOCALAPPDATA%\Programs\HerdCtrl`, verifies every download against `SHA256SUMS`, adds a Start menu shortcut and the user PATH, and updates, checks and uninstalls like `install.sh`. Releases ship one `SHA256SUMS` covering the Linux and Windows assets.

---

## 5. System Architecture & File Structure

```text
herdctrl/
├── Cargo.toml
├── install.sh        # Per-user installer and updater (installed as herdctrl-update)
├── update.sh         # Update entry point for the release page
├── install.ps1       # Windows per-user installer and updater (installed as herdctrl-update.ps1)
├── assets/
│   └── icon.png
└── src/
    ├── main.rs           # Application entrypoint & event loop
    ├── cli.rs            # Command-line modes (--tray, --version, --help)
    ├── tray.rs           # Background tray process & global hotkeys
    ├── tray/             # Platform tray icons, notifications, autostart (linux.rs, windows.rs)
    ├── ui/
    │   ├── mod.rs        # UI module routing
    │   ├── canvas.rs     # Interactive monitor canvas & zone drawing logic
    │   └── dashboard.rs  # Main View manager & configuration panel
    ├── core/
    │   ├── mod.rs
    │   ├── config.rs     # JSON load/save mechanisms
    │   ├── update.rs     # Release check state, version parsing, updater launch
    │   ├── monitor.rs    # Monitor discovery & coordinate translation
    │   └── launcher.rs   # Async process execution & handle polling
    └── os/
        ├── mod.rs        # Platform abstraction layer
        ├── linux.rs      # Ubuntu / X11 window positioning & wmctrl integration
        ├── gnome.rs      # GNOME 50 / Wayland bridge to the Shell extension
        └── windows/      # Win32 monitors, window placement, processes, registry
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
