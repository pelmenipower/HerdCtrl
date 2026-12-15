# HerdCtrl – User guide

<img src="../assets/HerdCtrl-Iconset/herdctrl.png" width="96" alt="HerdCtrl">

Complete description of HerdCtrl. The short overview is in the [README](../README.md). Deutsche Fassung: [handbuch.md](handbuch.md).

HerdCtrl arranges application windows into named **workspaces**. A workspace is a set of **zones** drawn on your displays. Each zone holds one application, a program in a terminal, or a custom command. Launching a workspace, by button, tray menu or global hotkey, starts what is missing and moves every window into its zone.

- [Installation](#installation)
- [Update and uninstall](#update-and-uninstall)
- [HerdCtrl on Windows](#herdctrl-on-windows)
- [First start](#first-start)
- [The editor](#the-editor)
- [Workspaces](#workspaces)
- [Zones](#zones)
- [Applications, terminals and commands](#applications-terminals-and-commands)
- [Displays](#displays)
- [Global hotkeys](#global-hotkeys)
- [Launching a workspace](#launching-a-workspace)
- [Command palette](#command-palette)
- [Event log](#event-log)
- [Settings](#settings)
- [Tray](#tray)
- [Appearance](#appearance)
- [Files](#files)
- [Limitations](#limitations)
- [Troubleshooting](#troubleshooting)
- [Development](#development)

## Installation

### Supported sessions

| Session | Window control | Display data | Hotkeys |
|---|---|---|---|
| Ubuntu **X11**, EWMH window manager | `wmctrl` | `xrandr --verbose` | X11 key grabs (physical key codes) |
| **GNOME 50 on Wayland** | HerdCtrl Shell extension (Mutter API) | Extension: connectors, logical rectangles, scale, work area | Compositor grabs through the extension (current keyboard layout) |
| **Windows 10/11** (x86_64) | Win32 API, matched by process ID (checked before every move) | `EnumDisplayMonitors`: device `DISPLAYn`, work area, scale | Hotkeys the tray registers with Windows |

Other Wayland compositors are detected and reported as **Wayland · unsupported**. HerdCtrl never routes Wayland window control through `wmctrl`.

The editor itself runs through X11 or XWayland. On GNOME this does not limit which windows it can control: native Wayland and XWayland windows are both supported.

### Renderer

The editor draws with **Vulkan** (wgpu) and lets the Vulkan loader open only the driver of the **primary GPU** (the one the firmware booted on, from `/sys/class/drm`). That avoids loading LLVM, which Mesa's OpenGL driver and the lavapipe software driver need, and keeps the editor at 29 to 31 MB instead of about 85 MB. On laptops with a second, discrete GPU, that GPU stays asleep.

- If no Vulkan device works, the editor restarts itself with **OpenGL** and prints *Vulkan renderer unavailable (…); using OpenGL*. This happens in virtual machines and on old GPUs, and costs one extra start.
- To force OpenGL, start it with `HERDCTRL_RENDERER=glow`. Do the same if the window shows drawing errors or the editor crashes after a GPU reset.
- A driver choice you set yourself is left alone: `VK_LOADER_DRIVERS_SELECT`, `VK_LOADER_DRIVERS_DISABLE`, `VK_ICD_FILENAMES`, `VK_DRIVER_FILES` or `VK_ADD_DRIVER_FILES`. Use `VK_LOADER_DRIVERS_SELECT` to make the editor draw on another GPU.
- The variables HerdCtrl sets for its own window are removed again for every program it starts, so your apps see all drivers as usual.
- The display identification labels always use OpenGL; they are open for a few seconds only.

### Install with one command

For releases from 0.2.0 on, one command installs HerdCtrl for the current user (no `sudo` for the program itself):

```sh
curl -fsSL https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.sh | bash
```

The installer downloads the release, verifies every file against `SHA256SUMS` (and the Sigstore signature if `cosign` is installed) before installing anything, installs missing runtime packages with APT (it asks for `sudo` only for that), and puts `herdctrl` and `herdctrl-update` into `~/.local/bin` and the desktop entry and icons into `~/.local/share`. It also writes `~/.local/share/herdctrl/installed-version`, a stamp with the installed version. On GNOME/Wayland it installs the Shell extension too; log out and back in once so GNOME loads it. `~/.local/bin` must be in your `PATH`; the installer tells you if it is not. Release 0.1.0 has no installer: use the archive or build from source as before.

`bash install.sh --help` lists the options:

| Option | Effect |
|---|---|
| `--version X.Y.Z` | Install this release instead of the latest |
| `--archive PATH` | Install a local `herdctrl-vX.Y.Z-linux-x86_64.tar.gz`. Does **not** check checksums; use only files you trust. |
| `--check` | Report the installed and latest version; exit code 10 if an update is available |
| `--reinstall` | Install even if this version is already installed |
| `--no-packages` | Do not install missing runtime packages with APT |
| `--extension` | Install the GNOME Shell extension outside GNOME/Wayland as well |
| `--no-extension` | Do not install the extension |
| `--uninstall`, `--purge` | See [Update and uninstall](#update-and-uninstall) |

Exit codes: 0 success or nothing to do, 1 error, 2 usage error, 10 update available (`--check`).

### Version

`herdctrl --version` prints the version, `herdctrl --help` the usage (`herdctrl [--tray | --version | --help]`).

### Build

Install a stable Rust toolchain with [rustup](https://rustup.rs), then:

```sh
sudo apt-get install build-essential pkg-config libx11-dev libxi-dev libxcursor-dev \
  libxrandr-dev libxkbcommon-dev libxkbcommon-x11-0 libxcb-xkb1 libgl1-mesa-dev \
  libvulkan1 mesa-vulkan-drivers wmctrl x11-xserver-utils
cargo build --release --locked
./target/release/herdctrl
```

The result is a single executable, `target/release/herdctrl`. Copy it somewhere on your `PATH` (for example `~/.local/bin`) if you want the tray's **Start at login** and **Edit workspaces…** to keep working after you rebuild in another directory. Both use the path of the running executable.

X11 needs `xrandr`, `wmctrl` and GNU `timeout` at runtime. A desktop entry and themed icons are prepared in `assets/HerdCtrl-Iconset/linux/`.

### Verify a download

Prebuilt x86_64 files for Ubuntu 24.04 or newer are on the [Releases page](https://github.com/pelmenipower/HerdCtrl/releases). The archive contains the `herdctrl` executable, the desktop files and the license; the runtime packages from the build command above (without the `-dev` packages and the compiler) must be installed. Release files are built and signed by the workflow `.github/workflows/release.yml` on GitHub, never on a developer machine. There is no stored signing key: [Sigstore](https://www.sigstore.dev) records the workflow's GitHub identity in a public transparency log. Each release contains `SHA256SUMS`, its signature bundle `SHA256SUMS.sigstore.json`, the program archive and the extension ZIP.

Check the signature with [cosign](https://docs.sigstore.dev/cosign/system_config/installation/), then the files (replace `v0.1.0` with the release):

```sh
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/pelmenipower/HerdCtrl/.github/workflows/release.yml@refs/tags/v0.1.0 \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```

Alternatively, `gh attestation verify herdctrl-v0.1.0-linux-x86_64.tar.gz --repo pelmenipower/HerdCtrl` checks GitHub's build attestation. Linux does not warn about unsigned programs on start, so these checks are the way to make sure a download is genuine. Windows builds are described in [HerdCtrl on Windows](#herdctrl-on-windows); they are not code-signed.

### GNOME 50 extension

On GNOME/Wayland, HerdCtrl talks to its own Shell extension over the session D-Bus. Install it once from the repository:

```sh
bash scripts/install-gnome-extension.sh
```

This uses GNOME's own installer for your user. If GNOME does not know the extension yet, log out and back in, then:

```sh
gnome-extensions enable herdctrl@herdctrl.local
```

After updating an extension that is already loaded, log out and back in again; GNOME only loads extension code at login. In the editor, **Refresh displays** (Displays page) re-reads the displays. The Displays page should show **GNOME 50 · Wayland** and **Extension connected**.

A read-only diagnostic prints what the extension reports:

```sh
python3 scripts/check-gnome.py
```

It needs `gdbus` (package `libglib2.0-bin`). To build the extension ZIP separately, run `python3 scripts/package-gnome-extension.py`. It is written to `target/herdctrl@herdctrl.local.shell-extension.zip`.

GNOME 50 is the compatibility target. Other GNOME versions need their own verification.

### Tray icon

The tray uses the StatusNotifierItem protocol. GNOME shows it only with the AppIndicator extension (`ubuntu-appindicators@ubuntu.com`, enabled by default on Ubuntu). Without a tray host, hotkeys keep working, but the icon is hidden. It appears as soon as a host becomes available, for example after unlocking the screen.

## Update and uninstall

### Update

- `herdctrl-update` checks the latest release and installs it if it is newer. It stops a running tray and starts it again with the new version; an open editor stays on the old version until you close it. On GNOME/Wayland it waits 16 seconds only if the old tray had to be killed or the previous version is unknown, so that GNOME releases its shortcuts. Without a graphical session the old tray keeps running until you quit it.
- `herdctrl-update --check` only reports the installed and latest version. Exit code 10 means an update is available.
- Without the installed script (or from a terminal without the path):

```sh
curl -fsSL https://github.com/pelmenipower/HerdCtrl/releases/latest/download/update.sh | bash
```

  `update.sh` runs the installed `herdctrl-update`, otherwise the verified installer of the latest release. All installer options (`--reinstall`, `--version`, `--extension` …) also work with `herdctrl-update`.
- `herdctrl-update --extension` installs the GNOME Shell extension from the release, for installs without a source tree. It also works when the current version is already installed. After updating an already loaded extension, log out and back in.
- `--reinstall` repeats the installation of the current version.
- An update also points an existing autostart entry (**Start at login**) at `~/.local/bin/herdctrl`, including entries that started a source build.
- **Tray:** when a release is found, a notification ("HerdCtrl X is available") appears once and the menu gets **Update to X…**. It opens the updater in a terminal.
- **Editor:** the header shows the hint **Update to X** (only when a newer release exists). **Update now** opens the updater in a terminal, **What's new** opens the release notes in the browser.

Updating through the installer exists from release 0.2.0 on. An install of 0.1.0 (from source or the tarball) has no stamp; the installer reports it as "unknown" and replaces it when you run `herdctrl-update` or the one-liner.

### Uninstall

```sh
herdctrl-update --uninstall           # program, desktop entry, icons, extension; your layouts stay
herdctrl-update --uninstall --purge   # also removes ~/.config/herdctrl
```

The installer first stops the running tray and removes the autostart entry if it points to this installation. An autostart entry that starts another HerdCtrl is left alone.

### Update check and privacy

The tray asks GitHub at most once a day whether a newer release exists: one HTTPS request to `github.com`, sent with `curl`, which only reads the redirect of `releases/latest`. GitHub sees your IP address and the `curl` user agent; HerdCtrl sends nothing else and downloads nothing.

- Turn it off with the tray item **Check for updates daily**, or set `HERDCTRL_NO_UPDATE_CHECK` in the tray's environment (any non-empty value except `0`). With the variable set, the checkmark is greyed out and no request is made. Setting it to `0` or empty does not turn the check off.
- The result and the setting are stored in `~/.config/herdctrl/update.json` (see [Files](#files)). If that file is invalid, the checkmark shows as off but stays clickable; turning it on writes a new file.

## HerdCtrl on Windows

HerdCtrl runs on Windows 10 and 11 (x86_64) with the same editor, workspaces, tray and hotkeys. Everything above about zones, workspaces and launching applies; this section lists what differs.

### Install on Windows

One command in PowerShell installs HerdCtrl for the current user:

```powershell
irm https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.ps1 | iex
```

The installer puts the program into `%LOCALAPPDATA%\Programs\HerdCtrl`, adds a Start menu entry and adds the folder to your user `PATH`. It needs no administrator rights. Open a new terminal afterwards so that `herdctrl` is found.

`install.ps1` takes these options (run it as a file to pass them, for example `.\install.ps1 -Check`):

| Option | Effect |
|---|---|
| `-Check` | Report the installed and latest version; exit code 10 if an update is available |
| `-Version X.Y.Z` | Install this release instead of the latest |
| `-Archive PATH` | Install a local release ZIP. Does **not** check checksums; use only files you trust. |
| `-Reinstall` | Install even if this version is already installed |
| `-Uninstall` | Remove the program, the Start menu entry and the `PATH` entry; your layouts stay |
| `-Purge` | With `-Uninstall`, also remove the configuration |

Downloads are verified against `SHA256SUMS` before anything is installed, and against the Sigstore signature as well if `cosign` is installed. The installer also puts `herdctrl-update` (a small shim for `herdctrl-update.ps1`) into the installation folder, so it is on your `PATH`.

**Update:** run the one-liner again, run `herdctrl-update`, or run `herdctrl-update.ps1` from the installation folder. The tray menu offers **Update to X…** when a newer release exists. An update installs the next release with the installer script that is already on your machine and replaces that script as part of the update, so changes to the installer take effect one update later.

**SmartScreen:** the executable is not code-signed, so Windows SmartScreen may warn when you start it for the first time. Check the download against `SHA256SUMS` from the release, then choose *More info › Run anyway*.

### Windows specifics

- **Files:** the layouts are stored in `%LOCALAPPDATA%\herdctrl\layouts.json`, next to `ui.json` and `update.json`. `XDG_CONFIG_HOME` takes precedence if it is set. The single-instance locks of editor and tray are `herdctrl-{tray,editor}-<hash>.lock` in `%TEMP%`.
- **Autostart:** **Start at login** writes a value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Windows can switch it on and off under *Settings › Apps › Startup*.
- **Tray:** the icon appears in the taskbar's notification area, and **Quit HerdCtrl** stops the tray.
- **Hotkeys:** the key is called **Win**. Windows reserves many Win combinations, so `Ctrl+Alt+…` is recommended. If a combination is already taken, the tray reports it.
- **Terminals:** the default is a classic console window (`conhost.exe`), because Windows Terminal windows all live in one shared Windows Terminal process and cannot be matched and placed safely. If Alacritty, WezTerm, mintty or ConEmu is installed, HerdCtrl prefers that emulator. The classic console is also listed in the application picker as **Console Host**, so you can choose it for any zone. Windows Terminal, and on Windows 11 usually also Command Prompt, Windows PowerShell and PowerShell, cannot be placed; the editor marks them (see [Limitations on Windows](#limitations-on-windows)).
- **Renderer:** the default is wgpu (DX12 or Vulkan, with WARP as the fallback without a GPU driver). `HERDCTRL_RENDERER=glow` uses OpenGL and saves memory.

### Limitations on Windows

- **Microsoft Store apps** (for example Notepad, called *Editor* on a German system, Calculator or Paint) appear in the application picker under their Start menu name. HerdCtrl starts them through Windows and places the window of the process that Windows reports. An app that is already open is reused like any other app. Windows brings a Store app to the front when it starts. Store apps cannot run a program in a terminal (**Program in terminal**). Placement of apps whose window is drawn by Windows itself (Calculator, Settings) is not yet confirmed on a real desktop. Windows Terminal from the Microsoft Store is not listed, for the reasons under **Command Prompt, PowerShell and Windows Terminal** below. **Abort** cannot interrupt an activation that Windows is already carrying out; the app still opens, but HerdCtrl starts and moves nothing more. A Store app that is minimised or whose window Windows draws itself may be reported with the wrong process, so it is not reused and the zone reports *No new … window appeared*.
- **Command Prompt, PowerShell and Windows Terminal:** on Windows 11, Windows Terminal is the default terminal, and a console program that needs a new console window (`cmd.exe`, PowerShell) is handed to the running Windows Terminal process. Such a window belongs to that process rather than to HerdCtrl, so HerdCtrl cannot place it. HerdCtrl reads the Windows setting for this and marks the affected apps: in the application picker their second line reads *Opens in Windows Terminal · cannot be placed*, and the inspector shows a hint under the application. Windows Terminal itself is always marked; Command Prompt, Windows PowerShell and PowerShell only while Windows hands their console to Windows Terminal. A zone with a marked app fails at once, before anything starts, with *Windows Terminal would host this window, which HerdCtrl cannot place. Nothing was started.* Choose **Console Host** or another emulator for the zone instead, or set **Terminal** to **Windows Console Host** under *For developers* in Windows Settings (under *System*, on older versions under *Privacy & security*); after **Refresh** in the picker the mark disappears. On Windows 11 without Windows Terminal installed (for example Windows 11 LTSC), HerdCtrl still marks and refuses these shells although Windows would give them a classic console; choose **Console Host** for such zones, or set **Terminal** to **Windows Console Host**. PowerShell from the Microsoft Store is not marked yet; such a zone still reports *No new … window appeared* after 5 s.
- HerdCtrl cannot move windows of programs that run as administrator. Do not start HerdCtrl itself as administrator.
- Windows on other virtual desktops are not reused.
- Running terminal windows with a script are not reused.

### Troubleshooting on Windows

- Run `herdctrl --version` in a terminal to see which version is installed.
- Quit the tray from its menu (**Quit HerdCtrl**) before reinstalling or deleting files.
- If the tray reports that a hotkey is taken, record another combination, preferably `Ctrl+Alt+…`.
- A zone says *Windows Terminal would host this window*: choose **Console Host** for it, or set **Terminal** to **Windows Console Host** in Windows Settings, see [Limitations on Windows](#limitations-on-windows).
- A zone with a terminal says *No new … window appeared*: the console program took the window in a way HerdCtrl does not recognise (for example PowerShell from the Microsoft Store), see [Limitations on Windows](#limitations-on-windows).

## First start

<img src="images/screenshot-first-run.png" alt="First-start card with three steps" width="100%">

Without workspaces, the work area shows the card **Create your first workspace** with the sentence *A workspace is a set of windows you start together.* and three steps. Each step gets a check mark when it is done:

1. **GNOME extension connected** (on X11 and Windows this step names the session instead): whether the extension answers. **Refresh displays** reads the displays again.
2. **Draw zones and choose apps**: **New workspace** adds an empty workspace and starts drawing.
3. **Keep hotkeys running**: **Start at login** adds the tray to your session's autostart.

## The editor

<img src="images/screenshot-editor.png" alt="The editor with five zones on four displays" width="100%">

The window has five areas. The minimum size is 960 × 600 px; the editor opens at 1280 × 800 px.

| Area | Content |
|---|---|
| **Header** (68 px) | Logo, the search field of the [command palette](#command-palette) (**Search actions…**, `Ctrl K`), then on the right: an update hint when a newer release exists, the tray state, **Save** (only while there are unsaved changes) and the one gold button, **Launch**. |
| **Navigation** (190 to 220 px) | The heading **Workspaces** with every workspace and its number of zones, **New workspace**, and at the bottom **Displays** and **Settings**. The active entry has a gold marker at its left edge. |
| **Work area** | Title row with the workspace name, hotkey and toolbar, then the display map and below it the launch sequence table. The **Displays** and **Settings** pages replace this area. |
| **Inspector** (260 to 280 px) | Only visible while a zone is selected: name, application, display, geometry, delay and **Advanced**. Below 1100 px window width it opens as an overlay on the right instead of taking space from the work area. |
| **Footer** (48 px) | The last launch result or state, **Retry n failed** after a launch with failures, and **Show event log** / **Hide event log**. |

Header details:

- **Tray active** (green dot) or **Tray off** with a **Start** button. The tooltip says: *Global hotkeys run in the tray. Saving applies changes.*
- **Update to X** appears only when a newer release exists. Its popup has **Update now** (opens the updater in a terminal) and **What's new** (release notes in the browser).
- **Launch** is disabled while it cannot run. Hover it for the reason: *Create a workspace first*, *No displays available*, *Draw a zone first* or *Choose an application for each zone*. While a launch runs, it becomes **Abort · n / m**.

The footer shows *Launching {name} · n / m* while a launch runs, otherwise *Unsaved changes*, otherwise the last launch (*12:04:31 · 6 of 6 placed in 5.0 s*), otherwise *Ready*.

**Ctrl+S** saves. Closing the editor with unsaved changes asks *Save your workspaces before closing?* with **Save and close**, **Discard** and **Keep editing**.

Only one editor runs per layouts file. Starting `herdctrl` a second time exits with *The HerdCtrl editor is already open*.

## Workspaces

A workspace is a named set of zones. Several workspaces can exist side by side; the navigation lists them, and the number on the right is the zone count. Click an entry to open it, or press **Ctrl+1** to **Ctrl+9**.

- **New workspace** (navigation, **Ctrl+N** or the palette) adds a workspace called *Workspace n* and starts drawing a zone right away.
- **Rename:** click the name in the title row and type. The tooltip reads *Rename workspace*.
- **Duplicate workspace** (menu **More**) copies the workspace with all zones and applications. The copy gets no hotkey, because a hotkey can only belong to one workspace.
- **Delete workspace…** (menu **More**) asks *Delete workspace "{name}"?* with the sentence *Its zones and hotkey are removed when you save.* Confirm with **Delete workspace** or choose **Cancel**. The deletion takes effect when you save.
- **Hotkey:** the title row has **Record** (or **Change**) and **Clear**; see [Global hotkeys](#global-hotkeys).
- While a launch runs, zones cannot be reordered. Deleting a zone or workspace does nothing then; the event log says *Wait for the launch to finish or abort it*.
- Shortcuts do nothing while a dialog is open.

The toolbar in the title row has **Draw zone**, **Align edges** (only with zones), **Identify** (**Hide numbers** while the numbers are shown) and **More**. A hint line appears under the title when something needs attention:

- *Zones overlap. Use Align edges, or move and resize the dashed zones.*
- *Display DP-5 is not connected. 1 zone cannot launch.* (or *2 zones cannot launch.*) with a **Reassign** button that selects the first affected zone and focuses its **Display** field.
- The text of a display error, if displays cannot be read.

An empty workspace says *Draw a zone on a display to start.* with a **Draw zone** button.

The JSON file still calls the list of workspaces `views`. The key keeps that name for compatibility, so existing files load without conversion (see [layouts.json](#layoutsjson)).

## Zones

### Draw, move, resize

1. Select **Draw zone** (or press **Ctrl+D**), then drag a rectangle on a display. The application picker opens.
2. Drag a zone to move it. Drop it on another display to transfer it: it keeps its relative size and application, takes over the new display and snaps into free space there. If the destination is full, the zone stays at its last valid position. **Esc** during a drag restores the original display and size.
3. Resize with the handles at the corners. A selected zone shows a small handle at each of its four corners, and the opposite corner stays fixed. The minimum size is 1 % of the display.
4. Drag rows in the launch sequence table to change the **launch order**. The number on each zone is its position in that order.

### Keyboard

Zones can be used without a mouse. Press **Tab** to reach the zones (in the order of the sequence table), or click a zone. A focused zone shows a ring.

| Keys | Effect |
|---|---|
| **←** **→** **↑** **↓** | Move the zone by 1 % of the work area |
| **Shift** + arrow | Change width (left/right) or height (up/down) by 1 % |
| **Alt** + arrow | Move or resize without snapping to edges and neighbours |
| **Delete** | Delete the zone, after a confirmation (*Delete zone n?*, *The zone is removed when you save. Its application keeps running.*) |
| **Esc** | Release the focus; during a drag, restore the original position |

Without Alt, moves and resizes snap like a drag does (when **Snap to edges** is on). If the snapped result would overlap another zone, the zone stays where it was.

### Zone states

A zone shows its state on the map by border, fill and a word or icon, never by colour alone:

| State | Looks like |
|---|---|
| **Idle** | Thin grey border, number at the top left, application name |
| **Selected** | 2 px gold border, soft gold fill, size in px at the bottom right, corner handles |
| **Waiting** | Dashed border, no fill, *Waiting*: during a launch, the zone has not started yet |
| **Placing** | Gold border with a gently pulsing fill, *placing…* |
| **Placed** | Green border and fill, check icon, *Placed* |
| **Failed** | Red border and fill, error icon and a short reason (*Aborted* after an abort) |

Zones that overlap another one (outside a launch) are drawn with a dashed border and named in the hint line. During and after a launch, the launch state decides border and fill; selecting a zone only adds its size and the handles.

### Snapping and overlaps

**Snap to edges** (on the Settings page) is on by default. Drawing, moving and resizing dock to display borders, halves, thirds, quarters and the edges of neighbouring zones while avoiding overlaps. Guides show where a zone will snap.

**Align edges** tidies zones that were placed imprecisely. Overlapping zones are highlighted and explained instead of being rewritten silently; very crowded layouts may need manual resizing. Turn snapping off for free placement.

### Inspector

The inspector shows the selected zone as **Zone n**. Below 1100 px it is an overlay with a close button; **Esc** or a click outside also closes it, and selecting a zone opens it again.

| Field | Meaning |
|---|---|
| **Name** | Free label, shown in the log and notifications. |
| **Application** | Card with the app's icon, name and description. Without an icon it shows the first letter, or `>_` for a terminal. **Change** opens the picker. A removed app shows *Not installed*. |
| **Program in terminal** | Only for terminal apps: the program to run inside, for example `herdr`. |
| **Display** | Target display by number, name and resolution, for example *Display 2 · DP-5 · 1920 × 1200*. A disconnected display shows *Disconnected*. |
| **Geometry · % of work area** | X, Y, width and height in percent of the display's **work area**, with the resulting pixels (`0, 0 · 960 × 1200 px`) below. |
| **Delay** | Milliseconds to wait before starting this zone (0 to 60000), for apps that need time. |
| **Advanced** | **Custom command** and **Run in terminal**. |
| **Delete zone…** | Removes the zone from the workspace, after a confirmation. |

Zones are stored as fractions (0.0 to 1.0) of their display, so they follow resolution and scale changes.

## Applications, terminals and commands

### Application picker

<img src="images/screenshot-app-picker.png" alt="Application picker" width="100%">

The picker lists the installed desktop applications of your user and the system, with localized names. Apps that one of your workspaces already uses come first, and terminal apps are marked **Terminal**. Type to search, move with **↑↓** and choose with **Enter**. **Refresh** reads the desktop entries again, and **Custom command…** opens the zone's advanced section instead.

On Windows the list also contains **Console Host**, the classic console that HerdCtrl can place, and an app whose window would open in Windows Terminal shows *Opens in Windows Terminal · cannot be placed* as its second line (see [Limitations on Windows](#limitations-on-windows)).

Each app shows its icon: on Windows the icon of its Start menu entry (Console Host: the icon of `conhost.exe`), on Linux a PNG from the current icon theme, `hicolor` or `pixmaps`. Icons appear a few seconds after the list. Apps without a usable icon show their first letter, terminals `>_`. On Linux, only PNG icons up to 256 px (and 512 KiB) in the theme sizes 32, 48, 64, 128 and 256 px, in `hicolor` or in `pixmaps` are shown; apps whose icon exists only as SVG, XPM, another PNG size or a larger PNG show a letter.

The layout stores the app's ID and name, not its command line. At launch, HerdCtrl resolves the current executable from the desktop entry, so updates and moved installs keep working. A removed app produces a message asking you to choose another one.

Apps are started directly, without a shell. New Ptyxis and GNOME Text Editor windows are started with their independent-instance option so their windows can be matched reliably.

### Programs in a terminal

Choose a terminal app (for example **Ptyxis**) and enter the **Program in terminal**, for example `herdr` or `htop`. HerdCtrl opens the terminal and runs the program inside it via `sh -c`. A later launch finds the terminal that still runs this program and only moves it.

On Windows the same applies with a different shell and a restriction on Command Prompt, PowerShell and Windows Terminal; see [HerdCtrl on Windows](#herdctrl-on-windows).

### Custom commands

**Advanced → Custom command** runs a command line through `sh -c` with your user's rights. It replaces the application selection. Only enter commands you trust.

- **Run in terminal** runs the command in your default terminal: the `xdg-terminal-exec` choice, otherwise the first installed of Ptyxis, GNOME Terminal, Console, Ghostty, Konsole, Alacritty, kitty, WezTerm and foot. Interactive programs need this.
- Alternatively, include the terminal yourself, for example `xterm -e htop`.
- For other programs, add a new-instance option if the program would otherwise only focus an existing window.

## Displays

The **Displays** page (navigation, bottom, or **Show displays** in the palette) shows what HerdCtrl knows about your screens.

<img src="images/screenshot-displays.png" alt="The Displays page with four displays, their resolution, scale, work area and position" width="100%">

- **Session:** the session (for example `X11`, `GNOME 50 · Wayland` or *Wayland · unsupported*), its state (for example *GNOME extension connected*) and, on GNOME, the pill *Extension connected*. A display error appears here in red.
- **Identify displays** shows a large number on every screen for a few seconds. **Hide numbers** (toolbar) removes them early. **Refresh displays** reads the displays again after you change the arrangement.
- **Table:** `#`, name (the connector, for example `DP-5`), resolution (`1920 × 1200`), scale (`125 %`), work area (`1920 × 1160`) and position (`1920, 0`).
- A legend explains the hatched strips, for example *Hatched areas: top bar and dock stay free*.

Display numbers follow the current arrangement, top to bottom and left to right. On the map, the caption above each display shows number, name and resolution (*1 · DP-2 · 1920 × 1200*). Layouts store **connector names** (for example `DP-5`), not numbers, so plugging displays in a different order does not move a saved zone to another screen. When no display can be read, the map says *No displays available. Check the event log, then Refresh displays.*

### Work area

On GNOME, zones fill each display's **work area**: the top bar and a fixed dock stay visible. The map shows the reserved strips hatched. This needs the extension from 2026-11-09 or later (log out and back in after updating). On X11 and with older extensions, zones use the whole display.

### Coordinates

- **X11:** geometry from `xrandr --verbose`, including negative offsets. The map shows the horizontal XRandR transform factor. Per-display toolkit scaling, non-uniform transforms and arbitrary rotation are not fully modelled.
- **GNOME:** logical display rectangles and scale from the compositor. Placement uses the same logical coordinates without multiplying by the scale again. Mirrored connectors share one logical display.
- A zone whose display is disconnected fails with a visible error instead of moving to another screen.

## Global hotkeys

<img src="images/screenshot-hotkey.png" alt="Hotkey recorder" width="100%">

1. Click **Record** (or **Change**) in the title row of the workspace.
2. Press the whole combination, for example hold **Super+Alt** and press **D**. At least one modifier (Super, Ctrl, Alt or Shift) is needed.
3. **Save**. The tray applies the new hotkeys within about a second, and the footer says *Unsaved changes* until you save.

**Escape** or **Cancel** stops recording, and so does clicking a text field. Unsupported keys show a hint. **Clear** removes the hotkey. The layout stores it as text, for example `Super+Alt+KeyD`.

Things to know:

- egui does not report the Super key on Linux, so the recorder asks the X server whether Super is held (the editor runs on X11/XWayland).
- A combination the desktop or the running tray already grabs never reaches the recorder. To record the current combination of a workspace again, clear it and save first.
- On GNOME, letter keys follow the current keyboard layout. X11 uses physical key codes.
- Conflicts with shortcuts the desktop already uses are reported as notifications.
- GNOME: up to 256 hotkeys. Grabs end when the tray quits. After a crash they expire within about 20 seconds, and disabling the extension releases them immediately.

## Launching a workspace

<img src="images/screenshot-launching.png" alt="A workspace while launching" width="100%">

**Launch** (header or **Ctrl+Enter**), the tray menu and the hotkey all start the same sequence. A launch starts every zone of the workspace; each zone has its own launch delay.

### Launch sequence

The table under the map lists the zones in launch order:

| Column | Content |
|---|---|
| **#** | Position in the launch order. |
| **Application** | App name; *Choose an app* if none is set, *Custom command* for a command, and the program for terminal zones (`Ptyxis · herdr`). |
| **Display** | `2 · DP-5`, or `DP-5` with a warning icon if that display is not connected. |
| **Delay** | The zone's launch delay (`500 ms`). |
| **Status** | `—` while idle; during and after a launch a coloured dot and the word *Waiting*, *Placing*, *Placed*, *Failed* or *Aborted*. |

The row order is the zone order in `layouts.json`, and it is the order in which HerdCtrl starts the zones. Be aware of what that means: zones do **not** wait for each other. Every zone runs in parallel, after its own delay. Only zones of the **same application** (including terminal zones) start one after another, in table order, so that each new window can be assigned to its zone. Use the delay to give slow apps a head start. Drag a row by its handle to reorder; this is not possible while a launch runs.

### Launch, abort, retry

- During a launch each zone on the map shows *Waiting*, *placing…*, *Placed* or the failure, and the header shows **Abort · n / m** (finished zones out of all zones). The footer says *Launching {name} · n / m*.
- **Abort** (the same button, or **Esc** when nothing else uses it) stops waiting for windows. It starts no further programs and moves no further windows. Zones that were not finished show *Aborted*. Abort **never ends programs** that were already started; they keep running (*Launch aborted. Started programs keep running.*).
- The footer then shows the result: *6 of 6 placed in 5.0 s*, *4 of 6 placed, 2 failed in 7.3 s*, *3 of 6 placed, 3 aborted in 2.1 s* or *3 of 6 placed, 1 failed, 2 aborted in 2.1 s*.
- **Retry n failed** (footer, or in the palette) launches only the zones that failed or were aborted. It stays available until you change the workspace or start a new launch.

When a launch is started from the tray, successful placements stay quiet, and errors arrive as desktop notifications.

<img src="images/screenshot-launch-failed.png" alt="Launch with one failed zone" width="100%">

### How windows are found

1. HerdCtrl first looks for an **open window** of the zone's application. It identifies apps by their own executable or desktop-entry process identity, and Microsoft Store apps by their app ID (AUMID), never by window title. Shared interpreters such as `python` alone do not identify an app.
2. If several matching windows exist, it takes the lowest stable window ID that no other zone of this workspace has taken. Repeated launches therefore reuse the same windows.
3. If there is no free window, it starts the app and waits for a new window of that process or its children. For a Microsoft Store app only the process that Windows reports counts, not its earlier child processes. Windows delegated to an already running process of the same app also count.
4. Apps that are already running are started through their desktop entry's **new-window action** when they have one. An app without that action usually only focuses its window; that zone then reports that no second window opened. A Microsoft Store app that is already running is activated again, which usually only brings its open window to the front; if no second window appears, the zone reports *{name} is already running and offers no way to open a second window, so none opened. Open another window manually, then launch the workspace again.*
5. Before moving, the window's PID is checked again, so unrelated windows are never moved.

### Timing

- Each zone waits for its **launch delay**, then up to **5 seconds** for its window. Each helper call is limited to 2 seconds.
- A newly opened window is placed again 0.25, 0.75 and 1.75 seconds after the first placement, because apps such as Ptyxis (restore-window-size) or Zen apply their remembered size afterwards.
- Zones run in parallel, but all zones of the same application, including terminal zones, start one after another (in the order of the launch sequence), so that each new window can be assigned to its zone. Each of them can take up to its delay plus 5 seconds.
- Complete workspace launches are queued: pressing the hotkey twice quickly does not start everything twice.
- Apps keep running if positioning times out.

Apps that update themselves (the running binary shows as *(deleted)*) are still recognized through the desktop entry they were launched from.

## Command palette

<img src="images/screenshot-command-palette.png" alt="The command palette with launch and workspace actions and their shortcuts" width="100%">

Press **Ctrl+K** or click the search field in the header (*Search actions…*). Type a few letters of what you want (for example `log`), move with **↑** and **↓**, and press **Enter**. **Esc**, a click outside or **Ctrl+K** again closes the palette. Without a match it says *No matching action*. Unavailable actions are shown dimmed and do nothing.

Every action of the editor is in the palette (workspace actions, launch, zones, displays, event log, pages, settings, tray, update), each with its group and shortcut. The shortcuts:

| Shortcut | Action |
|---|---|
| **Ctrl+K** | Open the command palette |
| **Ctrl+S** | Save (only while there are unsaved changes) |
| **Ctrl+Enter** | Launch the selected workspace |
| **Esc** | Abort the running launch (see the note below) |
| **Ctrl+N** | New workspace |
| **Ctrl+D** | Draw zone (again: stop drawing) |
| **Ctrl+L** | Show or hide the event log |
| **Ctrl+,** | Show settings |
| **Ctrl+1** to **Ctrl+9** | Switch to workspace 1 to 9 |
| **Delete** | Delete the focused zone, after a confirmation |

Shortcuts do not fire while you record a hotkey. **Esc** does one thing per press, in this order: stop recording a hotkey, close the palette, close a dialog or the application picker, release a focused widget, restore a dragged zone, close the overlay inspector, abort a running launch.

## Event log

**Show event log** (footer or **Ctrl+L**) opens a panel above the footer, at most 40 % of the window height. Each line has the local time (`12:04:31`), a level and the text:

| Level | Used for |
|---|---|
| `OK` | A zone was placed, the launch succeeded |
| `RUN` | A launch started, a zone is placing |
| `ERR` | A failure: zone errors, save errors, tray or updater problems |
| `INFO` | Neutral messages, for example *Workspaces saved. The tray applies the hotkeys.* |

The log keeps the last 500 entries of the session; it is not saved. It scrolls to the newest line. Errors in saving or in a hotkey open it automatically.

## Settings

The **Settings** page (navigation, bottom, or **Ctrl+,**):

| Section | Content |
|---|---|
| **Appearance** | **System**, **Dark** or **Light**. |
| **Behaviour** | **Snap to edges** and **Start at login** (the same switch as in the tray menu). |
| **Files** | **Layouts file** with its path (selectable text) and **Version**. |
| **Motion** | *Reduced motion: on (system)* or *Reduced motion: off (system)*. |

## Tray

`herdctrl --tray` is a small background process without an editor window or renderer. It owns the global hotkeys and shows an icon in the top bar.

| Menu item | Action |
|---|---|
| *Workspace name (hotkey)* | Launches that workspace. Without workspaces the menu shows a disabled entry *No workspaces yet*. |
| **Update to X…** | Appears when a newer release exists; opens the updater in a terminal. |
| **Edit workspaces…** | Opens the editor. |
| **Start at login** | Writes or removes `~/.config/autostart/herdctrl.desktop`. |
| **Check for updates daily** | Checkmark; turns the daily update check on or off (see [Update check and privacy](#update-check-and-privacy)). |
| **Quit HerdCtrl** | Ends the tray and releases the hotkeys. |

- Starting the editor also starts the tray if it is not running. Saving in the editor starts it again if you had quit it.
- The tray reloads `layouts.json` within about a second after it changes, also when you edit the file by hand.
- Only one tray runs per layouts file; a second one exits.
- Errors (launch failures, taken shortcuts, invalid configuration) appear as desktop notifications.
## Appearance

Choose **System**, **Dark** or **Light** under **Appearance** on the Settings page (or by name in the command palette: *Use dark appearance* and so on). With **System**, HerdCtrl reads the desktop's light/dark preference from the XDG settings portal at startup. The choice is stored in `~/.config/herdctrl/ui.json`.

<img src="images/screenshot-editor-light.png" alt="Light theme" width="100%">

- **Dark** is the default. The **Light** theme is preliminary: it uses the same layout and roles, but its colours have not been fine-tuned yet. Where a status colour is too pale as text on the light background, the text stays in the normal text colour and the coloured dot or icon in front of it carries the status.
- **Reduced motion:** the editor animates panels, hover changes and the pulse of a placing zone. If the system turns animations off (Windows: client area animations; GNOME: *enable-animations*), the animations are replaced by instant changes and a static highlight. HerdCtrl reads this setting at startup, so a change in the system needs a restart of the editor. Settings shows the state as *Reduced motion: on (system)* or *off (system)*.
- **Fonts and icons:** the editor uses IBM Plex Sans Condensed and IBM Plex Mono, embedded in the program, and a small vector icon set drawn by HerdCtrl itself. Both fonts are licensed under the SIL Open Font License 1.1. The visual rules are in [design-system.md](design-system.md).

## Files

| File | Content |
|---|---|
| `$XDG_CONFIG_HOME/herdctrl/layouts.json` (default `~/.config/herdctrl/layouts.json`) | All workspaces, zones and hotkeys |
| `~/.config/herdctrl/ui.json` | Appearance |
| `~/.config/autostart/herdctrl.desktop` | Exists while **Start at login** is on |
| `~/.config/herdctrl/update.json` | Update check state: last check, latest version, announced version, check on/off |
| `~/.local/share/herdctrl/installed-version` | Stamp with the version the installer put in place |
| `$XDG_RUNTIME_DIR/herdctrl-{tray,editor}-<hash>.lock` | Single-instance locks for editor and tray, one pair per layouts file; `<hash>` is an FNV hash of the layouts path |
| `%LOCALAPPDATA%\herdctrl\layouts.json` | Windows: where the layouts live; `ui.json` and `update.json` are in the same folder. `XDG_CONFIG_HOME` takes precedence if it is set. |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` | Windows: a value that exists while **Start at login** is on |
| `%TEMP%\herdctrl-{tray,editor}-<hash>.lock` | Windows: the single-instance locks |

### layouts.json

The key for the list of workspaces is called `views` for compatibility with earlier versions; it keeps that name so existing files load unchanged.

```json
{
  "views": [
    {
      "name": "Workstation",
      "hotkey": "Super+Alt+KeyD",
      "zones": [
        {
          "name": "herdr",
          "monitor": "DP-5",
          "application": { "id": "org.gnome.Ptyxis", "name": "Ptyxis" },
          "terminal_command": "herdr",
          "delay_ms": 0,
          "bounds": { "x": 0.0, "y": 0.0, "width": 0.5, "height": 1.0 }
        },
        {
          "name": "Notes",
          "monitor": "DP-6",
          "command": "xterm -e vim ~/notes.md",
          "delay_ms": 500,
          "bounds": { "x": 0.5, "y": 0.0, "width": 0.5, "height": 1.0 }
        }
      ]
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `hotkey` | Empty or `Modifier+…+Key` with key names such as `KeyD`, `Digit1` or `F10` |
| `monitor` | Connector name of the display |
| `application` | Desktop entry ID and display name |
| `terminal_command` | Program inside a terminal app |
| `command` | Custom command (instead of `application`) |
| `run_in_terminal` | Run `command` in the default terminal |
| `delay_ms` | Launch delay |
| `bounds` | Fractions of the display's work area |

Unknown fields are rejected. Saving writes a private temporary file and renames it atomically. An invalid file stops the start with an error message instead of being overwritten. A leftover `layouts.json.tmp` after an interruption must be checked and removed before the next save.

## Limitations

- **Memory:** the editor needs 29 to 31 MB with the Vulkan renderer (measured on an Intel GPU; the PRD target of 30 MB is met only in some starts), and about 85 MB after a fallback to OpenGL. NVIDIA's own driver was not measured. On AMD GPUs the Vulkan driver itself links LLVM, so the editor needs more there. The tray, which keeps running, needs about 2 MB of its own memory. Details in [VALIDATION.md](../VALIDATION.md).
- Wrapper scripts, sandboxed apps and terminal servers that host every window in one process (GNOME Console, GNOME Terminal) cannot always be identified. HerdCtrl does not guess. It starts a new window, matches by launch order or reports a timeout.
- Mixing an application zone and a custom command for the **same program** in one workspace is not supported, because their windows cannot be told apart reliably.
- Window managers and apps can enforce minimum sizes or add decorations, so pixel-exact outer placement depends on the desktop.
- Very short-lived launcher processes may exit before HerdCtrl sees their children.
- On Windows 11, windows of Command Prompt, PowerShell and Windows Terminal open in the Windows Terminal process and cannot be placed; zones using them are refused before they start. See [Limitations on Windows](#limitations-on-windows).
- On Linux, apps whose icon exists only as SVG, XPM, as a PNG outside the theme sizes 32, 48, 64, 128 and 256 px, or as a PNG over 256 px or 512 KiB show a letter instead of their icon.
- Not yet verified: native Wayland absolute window origins, fractional scaling and display hot-plugging on GNOME.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `Library libxkbcommon-x11.so could not be loaded` | Install `libxkbcommon-x11-0` and `libxcb-xkb1`. They are needed on Wayland too, because the editor runs through XWayland. |
| The Displays page shows a red display error, or the map says *No displays available* | Install and enable the extension, log out and back in, then **Refresh displays**. Check with `python3 scripts/check-gnome.py`. |
| The Displays page says **Wayland · unsupported** | Your compositor is not GNOME 50. Use an X11 session or GNOME 50. |
| Tray icon missing | Enable the AppIndicator extension. Hotkeys work without the icon. |
| Hotkey does nothing | Check **Tray active** in the header, save after recording, and look for a conflict notification. The desktop may own the combination. |
| A zone keeps saying *No new … window appeared* | The app only focuses its existing window. Use one window per app, or a custom command with a new-window option. |
| Editor window stays empty, shows drawing errors or crashes | Start it with `HERDCTRL_RENDERER=glow` to use OpenGL, and report the GPU and driver. |
| Zones cover the top bar | Update the extension and log out and back in, so it reports the work area. |

## Development

The rules for contributors and coding agents are in [AGENTS.md](../AGENTS.md). The product requirements are in [PRD.md](../PRD.md), and measurements and acceptance results in [VALIDATION.md](../VALIDATION.md). The visual rules are in [design-system.md](design-system.md).

### Checks

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
node scripts/gnome-controller.test.mjs
python3 scripts/package-gnome-extension.py
```

CI runs these on Ubuntu, plus a Rust↔GJS protocol round trip on an isolated D-Bus and the X11 integration under Xvfb and Openbox. The build artifacts (binary, extension ZIP, X11 measurement JSON) are uploaded. CI does not publish releases.

### UI tests and screenshots

`cargo test` drives the editor with simulated pointer and keyboard input through `egui_kittest`, without a GPU: adding a workspace, saving with Ctrl+S, deleting a workspace through its menu and a confirmation, the command palette (Ctrl+K), moving a focused zone with the arrow keys, the inspector overlay below 1100 px, and choosing an app with the arrow keys.

Two opt-in tests render the editor through a wgpu adapter with fixed sample data:

```sh
# All main states, dark and light, to target/ui-snapshots/
cargo test --locked render_ui_snapshots -- --ignored
# The README and manual gallery in docs/images/
cargo test --locked render_docs_screenshots -- --ignored
```

They do not compare against stored images. Review every regenerated image before committing it. Details in [images/README.md](images/README.md).

### X11 integration

On an X11 desktop:

```sh
sudo apt-get install xterm xdotool x11-utils
cargo test --locked x11_ -- --ignored --test-threads=1 --nocapture
cargo build --release --locked
python3 scripts/check-x11.py --output /tmp/herdctrl-x11-acceptance.json
```

The Rust tests open temporary terminals on each display and compare their client geometry (`xwininfo`) within 32 pixels. They also check that an unrelated window stays put, that the no-window timeout works, and that a disconnected target is rejected before anything starts. The Python check uses its own temporary configuration, presses `Ctrl+Alt+Shift+F10` while another window has focus, and records startup time and memory. Keep that shortcut free, and do not touch the test windows while it runs.

### GNOME live tests

Opt-in on a real GNOME 50 session. They need `python3-gi`, `gir1.2-gtk-4.0` and `x11-utils`, and they leave saved layouts unchanged:

```sh
HERDCTRL_LIVE_GNOME=1 cargo test --locked gnome_live_launch_and_resize_on_each_monitor -- --ignored --nocapture --test-threads=1
cargo build --release --locked
HERDCTRL_LIVE_GNOME=1 cargo test --locked gnome_live_identification_positions_and_cleans_up_labels -- --ignored --nocapture --test-threads=1
```

The first one opens temporary undecorated GTK windows on each display, both native Wayland and XWayland, and writes `target/gnome-live-acceptance.json`. The second one checks the display numbers.

### Measuring memory and start time

```sh
cargo build --release --locked
scripts/measure-rss.sh 5
```

The script starts the editor with a temporary configuration, waits for the window that belongs to its own PID, and reports the time to a visible window, VmRSS and RssAnon. `HERDCTRL_RENDERER=glow scripts/measure-rss.sh 5` measures the OpenGL fallback for comparison.

### Icon

The window icon is embedded from `assets/icon.png`, and `assets/icon.svg` is its source (`rsvg-convert -w 256 -h 256 assets/icon.svg -o assets/icon.png`). The complete icon set, including the hicolor folders and a desktop entry, is in `assets/HerdCtrl-Iconset/`.
