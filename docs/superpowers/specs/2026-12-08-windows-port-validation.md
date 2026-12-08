# Validierung: Windows-Portierung

Stand 2026-12-08, Prüf-Agent (Stufe 4). Geprüft gegen `PRD.md` (mit §4.8), `AGENTS.md`, `CLAUDE.md`, Spec `docs/superpowers/specs/2026-12-08-windows-port-design.md`, Plan `docs/superpowers/plans/2026-12-08-windows-port.md`, Recherche `.superpowers/sdd/windows-port-research.md` (§3, §5, §6 verbindlich laut Spec), Code auf `feature/windows-port` (0fbfc5b), Crate-Quellen `windows` 0.58.0, `global-hotkey` 0.7.0, `eframe`/`egui-wgpu`/`egui_kittest` 0.31.1, `wgpu` 24.0.5, `ksni` 0.3.7, Toolchain `rustc`/`cargo` 1.100.1 (MSVC).

**Dieser Anhang ist bindend und geht Spec, Plan und Recherche vor.** Wo er schweigt, gelten Spec und Recherche.

## 0. Urteil

**ready after corrections** – 8 Blocker (alle mit Fix), 31 Korrekturen, 12 Rulings (V1–V12).

Was belegt wurde (Methode):

| Frage | Ergebnis | Beleg |
|---|---|---|
| Existieren die APIs der Recherche in `windows` 0.58 mit der Feature-Liste? | Nein: `CreateEventW` braucht `Win32_Security`, `ExpandEnvironmentStringsW` braucht `Win32_System_Environment`, `GetModuleHandleW` braucht `Win32_System_LibraryLoader`. Mit der Liste aus §5.1 kompiliert eine Probe, die jede genannte API aufruft. | `cargo check --offline` eines Probe-Crates im Scratchpad gegen `windows =0.58.0` (rc 0); `#[cfg(feature = "Win32_Security")]` an `CreateEventW` in `System/Threading/mod.rs:322` |
| Wird DX12 gebaut? | **Nein im Release-Build.** `eframe` 0.31.1 bindet `wgpu` mit `default-features = false, features = ["metal","webgpu"]`; DX12 kommt nur über die Dev-Dependency `egui_kittest` (`dx12`). Unter Resolver 2 gilt das nur für Test-Builds. Release hätte nur Vulkan + GLES. | `eframe-0.31.1/Cargo.toml:255-261`, `egui_kittest-0.31.1/Cargo.toml:106-112`, `wgpu-24.0.5/Cargo.toml:113-119` |
| Fügt `cargo update -p herdctrl` nur Kanten hinzu? | Ja. Mit dem Block aus §5.1 kommen genau zwei Zeilen in `[[package]] herdctrl` dazu (`"wgpu"`, `"windows"`), keine Version ändert sich („Locking 0 packages“). | Kopie von `Cargo.toml`/`Cargo.lock` im Scratchpad, `cargo update -p herdctrl --offline`, `diff --strip-trailing-cr` |
| `File::try_lock` stabil, und sperrt es zwischen Prozessen? | Ja (seit 1.89; Toolchain 1.100.1). `File::create` auf eine von einem anderen Prozess gesperrte Datei gelingt, `try_lock` liefert `WouldBlock`. | Probe im Scratchpad: Elternprozess `locked`, Kindprozess `wouldblock` |
| Stört `#![windows_subsystem = "windows"]` die Tests? | Nein. Test-Harness-Ausgabe und Exit-Codes bleiben; das Haupt-Binary hat Subsystem 2 (GUI) und schreibt bei umgeleitetem stdout trotzdem in die Pipe. | Probe-Crate mit `cfg_attr(windows, windows_subsystem = "windows")`: `cargo test` grün, `subsys.exe \| cat` gibt `main-out` aus, PE-Header Subsystem 0x0002 |
| Konflikt `global-hotkey` 0.7 ↔ eigene Nachrichtenschleife? | Kein Konflikt, wenn Manager und Pump auf demselben Thread laufen und `PeekMessageW(hwnd = None)` alle Fenster des Threads bedient. Das Hotkey-Fenster ist ein unsichtbares Top-Level-Fenster (`WS_EX_TOOLWINDOW`, kein `HWND_MESSAGE`), `Drop` ruft `DestroyWindow` (muss auf dem Erzeuger-Thread passieren). | `global-hotkey-0.7.0/src/platform_impl/windows/mod.rs:22-75` |
| Kommt `TaskbarCreated`/`WM_ENDSESSION` bei einem `HWND_MESSAGE`-Fenster an? | Nein: Message-only-Fenster bekommen keine Broadcasts. Die Spec (§2.11, Recherche §3.7) setzt das aber voraus → Blocker B3. | Win32-Dokumentation „Message-Only Windows“ |
| FNV-Testvektor für einen Windows-Pfad | `C:\Users\u\AppData\Local\herdctrl\layouts.json` → `ccdc360177fa2db2`; Linux-Vektor `b7fc927f20e81cf5` bleibt. | Python-Nachrechnung (FNV-1a 64 über UTF-8) |
| Zeilenenden | `core.autocrlf=true`; alle 75 Textdateien liegen im Index mit LF, im Arbeitsbaum mit CRLF; es gibt keine `.gitattributes`. | `git ls-files --eol` |

## 1. PRD-Abgleich

| PRD | Betroffen durch | Abnahme | Abweichung |
|---|---|---|---|
| Kopf, §7 | R12 | Kopf nennt Windows 10/11, §7 ohne Windows | erledigt im Design-Commit |
| §4.1 Monitore (Auflösung, Offset, Skala) | T3 | `monitor_from_info`-Tests (negative Offsets, Taskleiste links/oben, 125/150/200 %), Integrationscheck | Skala = effektive DPI/96, rein informativ wie heute |
| §4.2/§4.3 Prozent-Zonen, Konfigurationsdatei | T2 (`Config::path`) | Pfadtests, Speichertest `disk_save_is_private…` läuft unter Windows | Windows-Pfad steht in §4.8 |
| §4.4 Dashboard, Hotkeys, Tray | T1, T2, T7 | `menu_entries`-Tests, `windows_`-Tests, `check-windows.ps1` (Hotkey per `keybd_event`) | PRD §4.4 nennt StatusNotifierItem; Windows nutzt `Shell_NotifyIconW` (durch §4.8 „same tray“ gedeckt) |
| §4.5 Launch-Engine | T1, T4, T5 | PID-Prüfung vor jedem `SetWindowPos`, `windows_`-Tests | §4.5 bleibt Linux; Windows in §4.8 |
| §4.6 GNOME/Wayland | T1 (nur Gates) | Linux-CI grün, `gnome_mock_dbus_roundtrip` | keine |
| §4.7 Installer, Update, SIGTERM | T2, T7, T8 | `installer.test.ps1`; „never executes a previously installed executable“ → Stamp `installed-version` (K24) | Stop-Event statt SIGTERM (in §4.8) |
| §4.8 Windows | alle | Pflichtpunkte 1–21 der Spec | `HERDCTRL_REGISTRY_ROOT` auch im Rust-Code (B8) ist eine Test-Isolation, kein Produktverhalten |
| §5 Dateistruktur | T1, T2 | — | neue Dateien `src/os/process.rs`, `src/core/applications/{linux,windows}.rs`, `src/core/launcher/linux_matching_tests.rs` stehen nicht im Baum; §5 ist schon heute nicht vollständig (z. B. `identify.rs`). Keine PRD-Änderung nötig. |
| §6 Laufzeitziele | Orchestrator | Messwerte mit Methode und Datum in `VALIDATION.md` | DX12+Vulkan+GLES vergrößern die Exe; erst messen (K31) |

## 2. Vertrag (bindend)

Alle Signaturen gelten wörtlich. „Linux“ heißt `#[cfg(target_os = "linux")]`, „Windows“ heißt `#[cfg(windows)]`. `cfg(unix)` bleibt nur bei Dateimodi und dem Verzeichnis-fsync.

### 2.1 Regeln, die für alle Tasks gelten

1. **Namensauflösung `windows`:** In jeder Datei, die selbst ein Untermodul `windows` deklariert (`src/os/mod.rs`, `src/tray.rs`, `src/core/applications.rs`), heißt das Crate `::windows::…` und das eigene Modul `self::windows`. In den Dateien unter `os/windows/`, `tray/windows.rs`, `applications/windows.rs` ist `use windows::Win32::…` eindeutig.
2. **Plattform-Alias:** Elterndateien binden das Plattformmodul einheitlich als `platform` ein:
   ```rust
   #[cfg(target_os = "linux")] mod linux;
   #[cfg(target_os = "linux")] use linux as platform;
   #[cfg(windows)] mod windows;
   #[cfg(windows)] use self::windows as platform;
   ```
   (`pub mod` statt `mod`, wo unten `pub` steht.)
3. **Kein toter Code unter Windows:** `cargo clippy --all-targets --locked -- -D warnings` muss unter Windows grün sein. Linux-only-Helfer werden mit `#[cfg(target_os = "linux")]` gegated, nicht mit `allow(dead_code)`. Einzige Ausnahme: `os::child_env::record` bekommt `#[cfg_attr(windows, allow(dead_code))]` mit dem Kommentar `// Only the Linux renderer records variables.` (T1).
4. **Win32-Typen:** `HWND`, `HANDLE`, `HMENU`, `HICON` sind in 0.58 `*mut c_void`-Newtypes und weder `Send` noch `Sync`. Statics speichern sie als `isize`/`usize` (`h.0 as isize`), nie als `HWND` in `OnceLock`.
5. **Fenster-ID:** `Window.id` ist unter Windows die Dezimalzahl von `hwnd.0 as usize` (`format!("{}", hwnd.0 as usize)`); zurück mit `id.parse::<usize>()` → `HWND(n as *mut c_void)`. `matching::reserve` sortiert dann unverändert.
6. **COM:** Jeder Thread, der COM braucht (Linkauflösung, `ShellExecuteW`), ruft `CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)` und bei Erfolg (`S_OK`/`S_FALSE`) am Ende `CoUninitialize` (RAII-Guard). Nie auf dem UI-Thread (dort hat winit COM bereits initialisiert).
7. **Kein `allow(dead_code)` auf Enum-Varianten**, keine nie konstruierten Varianten (Spec §3.2).

### 2.2 `src/os/mod.rs` (T1)

```rust
pub mod child_env;
pub mod process;
#[cfg(target_os = "linux")] pub mod gnome;
#[cfg(target_os = "linux")] pub mod linux;
#[cfg(windows)] pub mod windows;

use crate::core::monitor::Monitor;

/// A top-level window and the process that owns it. Never matched by title.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Window {
    pub id: String,
    pub pid: u32,
}

/// How the Super key is written for the user; the stored hotkey format stays `Super+…`.
#[cfg(target_os = "linux")] pub const SUPER_LABEL: &str = "Super";
#[cfg(windows)]             pub const SUPER_LABEL: &str = "Win";

#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend { X11, Gnome, UnsupportedWayland }

#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend { Windows }

impl Backend {
    pub fn detect() -> Self;
    pub fn label(self) -> &'static str;
    /// False only for a desktop HerdCtrl cannot control (unsupported Wayland compositor).
    pub fn supported(self) -> bool;
    /// First-run step: (title, detail). `connected` = displays loaded and `supported()`.
    pub fn setup_step(self, connected: bool) -> (&'static str, &'static str);
    /// Header pill shown while displays load fine, e.g. the GNOME extension state.
    pub fn bridge_pill(self) -> Option<&'static str>;
    pub fn monitors(self) -> Result<Vec<Monitor>, String>;
    pub fn windows(self) -> Result<Vec<Window>, String>;
    /// Verifies the window's PID immediately before moving it.
    pub fn position(self, window: &Window, monitor: &Monitor, bounds: (i32, i32, u32, u32)) -> Result<(), String>;
}

/// Whether the Super/Win key is held right now. Non-blocking; the only OS call the
/// hotkey recorder makes on the UI thread.
pub fn super_held() -> bool;
```

Wörtliche Texte (Linux unverändert aus `dashboard.rs:555-575`, `:1011-1024` und `os/mod.rs:45-51`):

| Methode | X11 | Gnome | UnsupportedWayland | Windows |
|---|---|---|---|---|
| `label` | `X11` | `GNOME 50 · Wayland` | `Wayland · unsupported` | `Windows` |
| `supported` | true | true | false | true |
| `setup_step(true)` | (`X11 session`, `Windows are moved through wmctrl.`) | (`GNOME extension connected`, `Lets HerdCtrl see monitors and move windows on Wayland.`) | (`Unsupported Wayland desktop`, `HerdCtrl supports GNOME 50 with its extension, or an X11 session.`) | (`Windows desktop`, `Windows are moved through the Win32 API.`) |
| `setup_step(false)` | wie `true` | (`GNOME extension not reachable`, `Run scripts/install-gnome-extension.sh, log out and back in, then Refresh displays.`) | wie `true` | wie `true` |
| `bridge_pill` | None | `Some("Extension connected")` | None | None |

Windows-Delegation: `detect()` → `Self::Windows`; `monitors()` → `self::windows::monitors::monitors()`; `windows()` → `self::windows::desktop::windows()`; `position(w, _monitor, b)` → `self::windows::desktop::position(w, b)`. Linux-Methoden sind die heutigen, verbatim; `for_session` und ihr Test bleiben Linux-only. `super_held()`: Linux → `linux::super_held()` (Code aus `hotkey_input.rs:184-214` verbatim verschoben), Windows → `self::windows::super_held()`.

`dashboard.rs` benutzt nur noch diese Methoden: `connected = self.display_error.is_none() && self.backend.supported()`; Header: `(Some(pill), None)` aus `bridge_pill()` → `Tone::Ok`, `(_, Some(error))` → `Displays unavailable`; Backend-Pill mit `Tone::Danger` genau dann, wenn `!supported()`. Keine Variantennamen mehr in `src/ui/`.

### 2.3 `src/os/process.rs` (neu, T1) – Fassade

```rust
use std::{collections::HashSet, path::{Path, PathBuf}, process::Command};

/// What a running process reveals about which application it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    pub executable: Option<PathBuf>,
    /// The running binary was deleted or replaced (Linux only; always false on Windows).
    pub executable_replaced: bool,
    /// `GIO_LAUNCHED_DESKTOP_FILE` (Linux only).
    pub desktop_file: Option<PathBuf>,
    /// `HERDCTRL_TERMINAL_COMMAND` (Linux only).
    pub terminal_command: Option<String>,
}

/// Adds `root` and every process descending from it to `known`; keeps earlier entries.
pub fn descendants(root: u32, known: &mut HashSet<u32>);
/// Whether `pid` or one of up to 64 ancestors is in `ancestors`.
pub fn has_ancestor(pid: u32, ancestors: &HashSet<u32>) -> bool;
pub fn identity(pid: u32) -> Identity;
/// The argv of a running process. Windows: always `None` in stage 1.
pub fn command_line(pid: u32) -> Option<Vec<String>>;
/// The absolute path `program` runs as (PATH search, Windows also PATHEXT).
pub fn executable_path(program: &str) -> Option<PathBuf>;
/// A native executable that names an application, not a shared interpreter or launcher.
pub fn identifies_app(path: &Path) -> bool;
/// Whether two executable paths name the same file. Linux: `a == b`.
/// Windows: equal after stripping `\\?\` (and `\\?\UNC\` → `\\`), ignoring case.
pub fn same_executable(a: &Path, b: &Path) -> bool;
/// `script` through the platform shell, without a terminal window.
/// Linux: `sh -c <script>`. Windows: `cmd.exe` + raw arg `/D /S /C "<script>"`, CREATE_NO_WINDOW.
pub fn shell_command(script: &str) -> Command;
/// Appends "run `script` through the platform shell" to a terminal's command line.
/// Linux: args `["sh", "-c", script]`. Windows: raw arg `cmd.exe /D /S /C "<script>"`.
pub fn append_shell(command: &mut Command, script: &str);
/// Stdio for launched programs. Linux: stdin/stdout/stderr = null (as today).
/// Windows: unchanged (inherit). A GUI-subsystem parent has no std handles, so a
/// console program gets the handles of its own new console instead of NUL.
pub fn quiet(command: &mut Command) -> &mut Command;
```

Linux-Implementierungen sind der heutige Code, verbatim verschoben: `descendants`/`has_ancestor`/`parent` aus `os/linux.rs`, `identity` aus `matching.rs:24-44` (`ProcessIdentity::read`), `command_line` aus `matching.rs:156-162` (`/proc/<pid>/cmdline`, NUL-getrennt, leere Teile entfernt, `String::from_utf8_lossy`), `executable_path` aus `applications.rs:147-163` (nach `os/linux.rs`), `identifies_app` aus `matching.rs:58-84` (ELF-Magic + Liste). Windows delegiert an `self::windows::process::*` bzw. implementiert `shell_command`/`append_shell`/`quiet`/`same_executable` direkt in `os/windows/mod.rs` (T1).

`shlex` im Linux-Zweig von `terminal_descendant` bleibt: `command_line` liefert Strings, der Vergleich wird `args[1..] == arguments[1..]` auf `String`-Ebene (vorher Bytes; für UTF-8-Argumente gleichwertig).

### 2.4 `src/os/linux.rs` (T1)

Bleibt bis auf: `Window` entfällt (kommt aus `super`), neu `pub fn executable_path(program: &str) -> Option<PathBuf>`, `pub fn super_held() -> bool`, `pub fn identity(pid) -> super::process::Identity`, `pub fn command_line(pid) -> Option<Vec<String>>`, `pub fn identifies_app(path: &Path) -> bool` (alle verbatim verschoben). `gnome.rs:2` wird `use super::Window;`. `x11_tests.rs` bekommt `use crate::os::linux;` (es nutzt heute `linux` über `use super::*`).

### 2.5 `src/os/windows/` 

**`mod.rs` (T1, in Welle 1 vollständig, nicht nur Stub):**

```rust
pub mod desktop;
pub mod monitors;
pub mod process;
pub mod registry;
#[cfg(test)] mod tests;

/// Per-monitor DPI awareness v2 for this process. Errors are ignored (already set, e.g. by winit).
pub fn enable_dpi_awareness();
/// Attaches to the parent's console when stdout has no handle, so `--version`, `--help`
/// and usage errors are readable in a terminal. Never replaces a redirected handle.
pub fn attach_parent_console();
/// Opens `url` in the default browser via `ShellExecuteW` on a new thread (COM per rule 6).
/// Returns at once; a failure is printed to stderr.
pub fn open_url(url: &str);
/// `GetAsyncKeyState(VK_LWIN) | GetAsyncKeyState(VK_RWIN)`, high bit.
pub fn super_held() -> bool;
/// NUL-terminated UTF-16.
pub fn wide(text: &str) -> Vec<u16>;
/// `\\?\C:\x` → `C:\x`, `\\?\UNC\s\x` → `\\s\x`, anything else unchanged.
pub fn strip_verbatim(path: &Path) -> PathBuf;
```
plus die Windows-Seite von `same_executable`, `shell_command`, `append_shell`, `quiet` (§2.3).

`attach_parent_console`: nur wenn `GetStdHandle(STD_OUTPUT_HANDLE)` fehlschlägt oder ein Null-Handle liefert, dann `AttachConsole(ATTACH_PARENT_PROCESS)` und Fehler ignorieren.

**`monitors.rs` (Stub T1, Inhalt T3):**
```rust
use windows::Win32::Foundation::RECT;
pub fn monitors() -> Result<Vec<Monitor>, String>;
/// `device` like `\\.\DISPLAY1` (prefix stripped → `DISPLAY1`); `dpi == 0` → scale 1.0.
/// x/y/width/height from `rect`, `work_area = Some(Area from work)`, scale = dpi / 96.
pub fn monitor_from_info(rect: RECT, work: RECT, dpi: u32, device: &str) -> Monitor;
```
Stub: `monitors()` → `Err("Monitors are not implemented on this platform yet".into())`; `monitor_from_info` darf im Stub fehlen (T3 legt sie an). `monitors()` meldet bei leerer Liste `Err("No active monitors found")`.

**`desktop.rs` (Stub T1, Inhalt T4):**
```rust
use windows::Win32::Foundation::RECT;
pub fn windows() -> Result<Vec<Window>, String>;
pub fn position(window: &Window, bounds: (i32, i32, u32, u32)) -> Result<(), String>;
/// visible && !owner_visible && !cloaked. `owner_visible`: an owner exists and is visible.
pub fn is_candidate(visible: bool, owner_visible: bool, cloaked: bool) -> bool;
/// Outer window rect (x, y, w, h) whose DWM frame equals `zone`. Invisible borders are
/// `frame - window` per side, clamped to >= 0.
pub fn outer_rect(zone: (i32, i32, u32, u32), window: RECT, frame: RECT) -> (i32, i32, i32, i32);
```
Stub: beide Hauptfunktionen `Err("Window control is not implemented on this platform yet".into())`.

Fehlertexte (wörtlich): `Window disappeared or its process changed` (IsWindow/PID-Prüfung), `The window belongs to a program running as administrator; HerdCtrl cannot move it` (`E_ACCESSDENIED`), `The window is not responding; HerdCtrl did not move it` (`IsHungAppWindow`, K10).

**`process.rs` (Stub T1, Inhalt T5):**
```rust
pub fn descendants(root: u32, known: &mut HashSet<u32>);
pub fn has_ancestor(pid: u32, ancestors: &HashSet<u32>) -> bool;
/// Only `executable` (QueryFullProcessImageNameW, PROCESS_NAME_WIN32); other fields default.
pub fn identity(pid: u32) -> crate::os::process::Identity;
/// PATH × PATHEXT search, case-insensitive; existence via `fs::symlink_metadata`
/// (App Execution Aliases cannot be opened); result through `std::path::absolute`,
/// never `fs::canonicalize` (verbatim prefix, fails on aliases).
pub fn executable_path(program: &str) -> Option<PathBuf>;
/// PE magic `MZ` and the file name (lowercase) not in: cmd.exe, powershell.exe, pwsh.exe,
/// wscript.exe, cscript.exe, java.exe, javaw.exe, python.exe, pythonw.exe, py.exe, pyw.exe,
/// node.exe, rundll32.exe, explorer.exe, wt.exe.
pub fn identifies_app(path: &Path) -> bool;
```
Stub: `descendants` fügt nur `root` ein, `has_ancestor` = `ancestors.contains(&pid)`, `identity` = `Identity::default()`, `executable_path` = `None`, `identifies_app` = `false`. (Linux bleibt bei ELF + bisheriger Liste.)

**`registry.rs` (T2, in Welle 1 vollständig):**
```rust
pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const STARTUP_APPROVED_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
pub const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
/// Set only by tests and isolated runs: a key below HKCU (e.g. `Software\HerdCtrlTest\abc`)
/// that the Run and StartupApproved keys are moved under.
pub const ROOT_ENV: &str = "HERDCTRL_REGISTRY_ROOT";
/// `RUN_KEY` / `STARTUP_APPROVED_KEY`, prefixed with `<root>\` when ROOT_ENV is a non-empty value.
pub fn autostart_key(key: &str) -> String;
/// All below HKCU. A missing key or value is Ok(None) / Ok(()).
pub fn read_string(key: &str, value: &str) -> Result<Option<String>, String>;
pub fn read_binary(key: &str, value: &str) -> Result<Option<Vec<u8>>, String>;
pub fn read_dword(key: &str, value: &str) -> Result<Option<u32>, String>;
/// REG_SZ, creates the key (RegSetKeyValueW).
pub fn write_string(key: &str, value: &str, data: &str) -> Result<(), String>;
pub fn delete_value(key: &str, value: &str) -> Result<(), String>;
```
`PERSONALIZE_KEY` wird nie umgelenkt (Theme ist Lesen).

**`tests.rs` (leer angelegt von T1, Inhalt T4):** nur `windows_`-Tests mit `#[ignore = "…"]`; jeder Test ruft zuerst `super::enable_dpi_awareness()` (sonst virtualisiert Windows die Rechtecke des DPI-unbewussten Test-Prozesses).

### 2.6 `src/core/applications.rs` und Plattformdateien

`applications.rs` (T1) behält `InstalledApp` (Felder unverändert) mit `command`, `new_window_command`, `command_for`, `terminal_command`, `matches` und deklariert:
```rust
pub use crate::os::process::executable_path;   // callers: matching.rs, update.rs
pub use platform::{default_terminal, discover};
```
`terminal_command(script)` wird: `let mut command = self.command(); command.args(separator); crate::os::process::append_shell(&mut command, script); command.env("HERDCTRL_TERMINAL_COMMAND", script); Ok(command)`. Fehlertexte unverändert.

Beide Plattformdateien liefern:
```rust
/// Blocking (file system, COM on Windows): worker threads only.
pub fn discover() -> Vec<InstalledApp>;
pub fn default_terminal(apps: &[InstalledApp]) -> Result<InstalledApp, String>;
```
- `applications/linux.rs` (T1): `locales`, `catalogue`, `executable`, `default_terminal`, `PREFERRED_TERMINALS`, `choose_terminal`, `known_exec_arg`, `expand_exec`, `new_window_argv`, `prepare` und alle heutigen Tests verbatim (`use super::*` bzw. `super::InstalledApp`).
- `applications/windows.rs` (Stub T1, Inhalt T6): Stub `discover` → `Vec::new()`, `default_terminal` → `Err("No default terminal is available. Choose a terminal application for this zone.".into())` (Text wie Linux). T6 ergänzt (privat, getestet): `fn discover_in(roots: &[PathBuf]) -> Vec<InstalledApp>`, `fn split_command_line(text: &str) -> Vec<String>` (`CommandLineToArgvW`, Ergebnis mit `LocalFree(HLOCAL(ptr as _))` freigeben), `fn known_exec_arg(program: &str) -> Option<Vec<String>>`.

Windows-`InstalledApp`-Felder: `application.id` = relativer Link-Pfad in Kleinbuchstaben mit `/` als Trenner, ohne `.lnk` (z. B. `accessories/notepad++`); `name` = Dateistamm des Links; `description` = Link-Beschreibung; `argv` = `[ziel, split_command_line(args)…]`; `directory` = Arbeitsverzeichnis oder `None`; `desktop_file` = Pfad der `.lnk`; `new_window_argv` = `None`. Synthetische Terminals in `default_terminal`, wenn keine passende App gefunden wird: `wt.exe` (`%LOCALAPPDATA%\Microsoft\WindowsApps\wt.exe`, Existenz über `symlink_metadata`) als `id = "windows-terminal"`, `name = "Windows Terminal"`, `terminal_exec = Some(["-w","new"])`; sonst `%ComSpec%` (Rückfall `C:\Windows\System32\cmd.exe`) als `id = "command-prompt"`, `name = "Command Prompt"`, `terminal_exec = Some(["/C"])`; beide `is_terminal = true`, `desktop_file = PathBuf::new()`.

### 2.7 `src/core/launcher.rs`, `launcher/matching.rs` (T1)

- `use crate::os::{process, Backend, Window};` – alle `linux::Window` → `Window`, `linux::descendants` → `process::descendants`, `linux::has_ancestor` → `process::has_ancestor`.
- Custom-Command: `let mut command = process::shell_command(&zone.command); crate::os::child_env::clean(&mut command); command`.
- Spawn: `process::quiet(&mut command).spawn()` statt der drei `Stdio::null()`.
- `matching.rs`: `ProcessIdentity` entfällt zugunsten `crate::os::process::Identity` (`identity(pid)`), `AppMatcher::new` filtert mit `process::identifies_app`, `owns` vergleicht mit `process::same_executable(expected, actual)` statt `==`, `terminal_descendant` liest `process::command_line(child)` und vergleicht Identitäten ebenfalls mit `same_executable`. Keine `std::os::unix`-Importe mehr.
- `mod gnome_tests; mod x11_tests;` werden `#[cfg(all(test, target_os = "linux"))]`; neu `#[cfg(all(test, target_os = "linux"))] mod linux_matching_tests;` (in `launcher.rs` deklariert, damit es auf `matching::…` zugreifen kann: Pfad `src/core/launcher/linux_matching_tests.rs`, Inhalt = die beiden heutigen Tests aus `matching.rs:196-316`, die `/bin/sleep` starten bzw. `/bin/sh` prüfen). `matching.rs` behält nur plattformneutrale Tests (`reserve`).

### 2.8 `src/core/config.rs`, `src/core/update.rs` (T2)

```rust
impl Config {
    /// XDG_CONFIG_HOME (absolute) else Linux `$HOME/.config`, Windows `%LOCALAPPDATA%`
    /// (absolute); then `.join("herdctrl").join("layouts.json")`.
    pub fn path() -> Result<PathBuf, String>;
}
```
Fehlertext Windows: `LOCALAPPDATA and XDG_CONFIG_HOME are unavailable` (Linux unverändert). Zwei `join` statt `join("herdctrl/layouts.json")`: unter Linux byte-gleich, unter Windows ohne gemischte Trenner (wichtig für Sperr- und Event-Namen, §2.11). Tests ohne `set_var` über eine private reine Funktion `fn path_from(xdg: Option<OsString>, base: Option<PathBuf>) -> Result<PathBuf, String>` (Parallel-Tests lesen `Config::path()`). `save`: Verzeichnis-`sync_all` nur `#[cfg(unix)]`.

`update.rs`:
```rust
#[cfg(target_os = "linux")] pub const UPDATE_SCRIPT_URL: &str = ".../releases/latest/download/update.sh"; // unchanged
#[cfg(windows)] pub const INSTALL_SCRIPT_URL: &str =
    "https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.ps1";
pub fn fetch_latest() -> Result<Version, String>;          // signature unchanged
pub fn open_release_notes(version: Version) -> Result<(), String>; // Windows: os::windows::open_url, Ok(())
pub fn launch_updater() -> Result<(), String>;               // signature unchanged
#[cfg(target_os = "linux")]
pub fn updater_script(updater: Option<&Path>, config_home: Option<&Path>) -> Result<String, String>; // unchanged
/// Arguments for `powershell.exe`. Single quotes only (no `"`), `'` in the path doubled.
#[cfg(windows)]
pub fn updater_args(updater: Option<&Path>) -> Result<Vec<String>, String>;
```
`updater_args` (wörtlich):
- `Some(p)`: `["-NoLogo", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", "& '<p>'; Write-Host ''; Read-Host 'Press Enter to close' | Out-Null"]`
- `None`: dieselben vier Optionen, dann `"-Command"` und `"Write-Host 'herdctrl-update.ps1 is not installed. This downloads the HerdCtrl installer and installs the latest release to %LOCALAPPDATA%\Programs\HerdCtrl.'; Read-Host 'Press Enter to continue, or close this window' | Out-Null; $t = Join-Path $env:TEMP 'herdctrl-install.ps1'; Invoke-WebRequest -UseBasicParsing -Uri '<INSTALL_SCRIPT_URL>' -OutFile $t; & $t; Remove-Item -Force $t; Read-Host 'Press Enter to close' | Out-Null"`
- Pfad nicht UTF-8 → `Err("Path is not valid UTF-8")`.

Windows-`fetch_latest`: `Command::new("curl.exe")` mit denselben curl-Argumenten wie heute, aber `-o NUL`; `creation_flags(CREATE_NO_WINDOW)`, stdout/stderr gepipt; 20-s-Wächter (`try_wait` alle 100 ms, danach `kill` und `Err("curl: timed out")`), Ergebnis mit `wait_with_output`. `NotFound` → `curl is not installed`. Windows-`launch_updater`: `Command::new("powershell.exe").args(updater_args(find_updater().as_deref())?)`, `creation_flags(CREATE_NEW_CONSOLE)`, `strip_handoff`, `child_env::clean`, **kein** `Stdio::null` (B4), `reap`. `find_updater` Windows: nur `herdctrl-update.ps1` neben der Exe. `config_home()` und `updater_script` sind Linux-only (Windows erbt `XDG_CONFIG_HOME` über die Umgebung). Store: Modus-Aufrufe nur `cfg(unix)`, Test-Assertion ebenso.

### 2.9 `src/tray.rs` (T2) und `src/tray/{linux,windows}.rs`

Plattformneutral in `tray.rs` (Kindmodule sehen private Items des Elternmoduls; deshalb reicht privat):

```rust
const TRAY_LOCK: &str = "tray";
pub const EDITOR_LOCK: &str = "editor";

#[cfg(target_os = "linux")] mod linux;
#[cfg(target_os = "linux")] use linux as platform;
#[cfg(windows)] mod windows;
#[cfg(windows)] use self::windows as platform;
pub use platform::{autostart_enabled, set_autostart};
use platform::{Hotkeys, Icon, Notifier};

#[derive(Clone, Debug, PartialEq)]
enum Message { Launch(usize), Edit, Autostart(bool), Quit,
               Checked(Result<update::Version, String>), UpdateCheck(bool), Update,
               UpdaterFailed(String) }                       // variants unchanged, derives added

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum UpdateCheck { On, Off, Unavailable }                  // unchanged

/// One tray menu row, the same on every platform.
#[derive(Clone, Debug, PartialEq)]
enum MenuEntry {
    /// `message: None` only for the disabled "No views yet" row.
    Item { label: String, enabled: bool, message: Option<Message> },
    Check { label: String, checked: bool, enabled: bool, message: Message },
    Separator,
}

/// What the tray icon shows; the platform icon keeps one and rebuilds its menu from it.
#[derive(Clone, Debug, PartialEq)]
struct MenuState {
    /// Unescaped labels, indexed like `Config::views`.
    views: Vec<String>,
    autostart: bool,
    update: Option<update::Version>,
    update_check: UpdateCheck,
}

impl MenuState {
    fn entries(&self) -> Vec<MenuEntry>;   // = menu_entries(&self.views, self.update, self.update_check, self.autostart)
}

/// Rows in the order of today's ksni menu (tray.rs:621-704).
fn menu_entries(views: &[String], update: Option<update::Version>, check: UpdateCheck, autostart: bool) -> Vec<MenuEntry>;
/// "name   hotkey" per view, no platform escaping (replaces `menu_views`).
fn view_labels(config: &Config) -> Vec<String>;
/// `Super+Shift+KeyD` → `<SUPER_LABEL>+Shift+D`.
fn shortcut_label(hotkey: &str) -> Option<String>;
fn fnv1a64(bytes: &[u8]) -> u64;                           // unchanged
/// Hash over `config.as_os_str().as_encoded_bytes()` (byte-identical to `as_bytes()` on Unix).
fn lock_name(kind: &str, config: &Path) -> String;
/// `Local\herdctrl-tray-<16 hex>`: the tray lock name without `.lock`.
fn stop_event_name(config: &Path) -> String;
pub fn lock(kind: &str) -> Result<Option<File>, String>;   // unchanged
pub fn is_running() -> bool;                               // unchanged
pub fn ensure_running() -> Result<(), String>;             // unchanged
fn executable() -> Result<PathBuf, String>;                // unchanged
fn spawn_self(args: &[&str]) -> Result<(), String>;        // unchanged
pub fn run() -> Result<(), String>;

/// global-hotkey bindings, shared by X11 and Windows (code from tray.rs:485-559, moved).
struct GlobalHotkeys { manager: GlobalHotKeyManager, bindings: Vec<(HotKey, usize)> }
impl GlobalHotkeys {
    /// Err → sends "Global hotkeys unavailable: {e}" on `events`, returns None.
    fn new(events: &Sender<String>) -> Option<Self>;
    fn configure(&mut self, config: &Config, notifier: &Notifier);
    fn triggered(&self) -> Vec<usize>;
}
impl Drop for GlobalHotkeys { /* unregister every binding, then the manager drops */ }
```

Texte von `menu_entries` (wörtlich, wie heute): `No views yet` (disabled), Separator, optional `Update to X.Y.Z…` (`Message::Update`), `Edit layouts…` (`Message::Edit`), Check `Start at login` (`Message::Autostart(!autostart)`), Check `Check for updates daily` (checked = `On`, enabled = `!= Unavailable`, `Message::UpdateCheck(check != On)`), Separator, `Quit HerdCtrl` (`Message::Quit`). View-Zeilen: `Item { label, enabled: true, message: Some(Launch(index)) }`. Hotkey-Hinweis in `GlobalHotkeys::configure`: `"{} hotkey needs at least one modifier ({SUPER_LABEL}, Ctrl, Alt or Shift)"`; die anderen Texte (`{} hotkey unavailable: {e}`, `{} hotkey invalid: {e}`) unverändert.

`run()` bleibt eine Schleife in `tray.rs`; die Plattform liefert nur die Hooks:

```rust
// in tray/linux.rs and tray/windows.rs, identical signatures
#[derive(Default)] pub(super) struct Notifier { /* platform */ }
impl Notifier { pub(super) fn show(&self, summary: &str, body: &str); }  // always eprintln!("{summary}: {body}") too

pub(super) struct Icon { /* platform */ }
impl Icon {
    pub(super) fn spawn(state: MenuState, tx: Sender<Message>, notifier: &Notifier) -> Result<Self, String>;
    pub(super) fn update(&self, change: impl FnOnce(&mut MenuState));
    /// Removes the icon (Windows: NIM_DELETE, DestroyWindow). Linux: shutdown().wait().
    pub(super) fn shutdown(self);
}

pub(super) struct Hotkeys { /* platform */ }
impl Hotkeys {
    /// Must run on the tray thread; the Windows message pump in `idle` serves it.
    pub(super) fn new(events: Sender<String>) -> Self;
    pub(super) fn configure(&mut self, config: &Config, notifier: &Notifier);
    pub(super) fn triggered(&self) -> Vec<usize>;
}   // dropping releases every grab (Linux GNOME worker, X11/Win32 unregister)

/// Linux: SIGTERM/SIGINT/SIGHUP handlers (today's code; `event` unused).
/// Windows: CreateEventW(manual reset, initially unset, name `event`), then ResetEvent;
/// SetConsoleCtrlHandler. Err only for logging, the tray keeps running.
pub(super) fn install_stop(event: &str) -> Result<(), String>;
pub(super) fn stop_requested() -> bool;
/// Waits at most 100 ms for the next message. Linux: rx.recv_timeout(100 ms).
/// Windows: MsgWaitForMultipleObjectsEx([stop event], 100, QS_ALLINPUT, MWMO_INPUTAVAILABLE),
/// then PeekMessageW(None, PM_REMOVE)/TranslateMessage/DispatchMessageW until empty,
/// then rx.try_recv(). A signalled stop event sets the stop flag.
pub(super) fn idle(rx: &Receiver<Message>) -> Option<Message>;

pub fn autostart_enabled() -> bool;
pub fn set_autostart(enabled: bool) -> Result<(), String>;
```

Linux (`tray/linux.rs`, T2): `Notifier` (zbus, verbatim), `Icon` = `ksni::blocking::Handle<KsniTray>` mit `struct KsniTray { state: MenuState, tx: Sender<Message>, icon: Vec<ksni::Icon> }`; `ksni::Tray::menu` mappt `state.entries()` auf `StandardItem`/`CheckmarkItem`/`Separator`, das Label durch `escape(label)` = `label.replace('_', "__")` (alle Labels; die festen enthalten kein `_`). `Hotkeys` = `enum Hotkeys { Gnome(gnome::hotkeys::Hotkeys), Global(super::GlobalHotkeys), Unavailable }` mit `Backend::detect()` in `new` und den heutigen Texten. Sigaction, `.desktop`-Autostart und ihre Tests verbatim.

Windows (`tray/windows.rs`, Stub T2, Inhalt T7): Stub-Verhalten nach Welle 1: `Notifier::show` nur `eprintln!`; `Icon::spawn` → `Err("Tray icon is not implemented on this platform yet".into())`; `Hotkeys` = `struct Hotkeys(Option<super::GlobalHotkeys>)` (darf schon echt sein); `install_stop` → `Ok(())`; `stop_requested` liest ein `AtomicBool`; `idle` → `rx.recv_timeout(100 ms).ok()`; `autostart_enabled` → `false`; `set_autostart` → `Err("Start at login is not implemented on this platform yet".into())`.

`run()` (T2) – Ablauf, verbindlich:
1. Sperre wie heute; `install_stop(&stop_event_name(&Config::path()?))`, Fehler → `eprintln!("HerdCtrl: stop handler not installed: {e}")`.
2. `Hotkeys::new(events.clone())`, `Notifier::default()`, `Updates::new(&notifier)` wie heute.
3. `let icon = Icon::spawn(MenuState { views: Vec::new(), autostart: autostart_enabled(), update: updates.available(), update_check: updates.check() }, tx.clone(), &notifier).map_err(|e| notifier.show("Tray icon unavailable", &e)).ok();`
4. Schleife wie heute; jedes `handle.update(|tray| tray.x = …)` wird `icon.update(|state| state.x = …)`; `rx.recv_timeout(…)` wird `match idle(&rx) { Some(Message::…) => …, None => {} }`; Views über `view_labels(&config)`.
5. Ende: `drop(hotkeys)`, dann `if let Some(icon) = icon { icon.shutdown() }`.

### 2.10 `main.rs`, `renderer.rs`, `theme.rs`, `hotkey_input.rs`, `identify.rs`, `dashboard.rs`

- `main.rs` (T2): erste Zeile `#![cfg_attr(windows, windows_subsystem = "windows")]`. Direkt nach `cli::parse(...)`: `#[cfg(windows)] os::windows::enable_dpi_awareness();` (alle Modi). In den Armen `Version`, `Help`, `Unknown` vor der Ausgabe `#[cfg(windows)] os::windows::attach_parent_console();`. Sonst unverändert.
- `renderer.rs` (T2): `gpus`, `wanted_vendors`, `loader_filter`, `Gpu`, `VENDOR_DRIVERS`, `INTEL`, `USER_DRIVER_ENVS`, die Driver-Konstanten, `FALLBACK_ENV`-Logik und ihre Tests sind Linux-only. Neutral bleiben `RENDERER_ENV`, `use_glow`, die drei öffentlichen Funktionen:
  ```rust
  pub fn prepare();                                         // Windows: empty
  pub fn configure(options: &mut eframe::NativeOptions);    // Windows: Wgpu, Backends::DX12 | Backends::VULKAN, LowPower; HERDCTRL_RENDERER=glow → Glow
  pub fn fall_back_to_glow(error: eframe::Error) -> Box<dyn std::error::Error>; // Windows: error.to_string().into(), no restart
  ```
  `wgpu` über `eframe::wgpu` ansprechen (gleiches Crate wie der direkte Eintrag aus §5.1).
- `theme.rs` (T2): `system_theme()` Windows = `registry::read_dword(PERSONALIZE_KEY, "AppsUseLightTheme")`: `Ok(Some(0))` → `Some(Theme::Dark)`, `Ok(Some(_))` → `Some(Theme::Light)`, sonst `None`. Linux-Zweig verbatim.
- `hotkey_input.rs` (T1): `super_held()` → `crate::os::super_held()`; Anzeige: `key_label("Super")` liefert `SUPER_LABEL`, sonst wie heute; gespeichert wird weiter `Super+…` (`MODIFIERS` unverändert). Texte unter Windows (wörtlich): Hinweis `Hold Win, Ctrl, Alt or Shift while pressing the key`, Tooltip `Click, then press the whole combination, e.g. Ctrl+Alt+D. Escape cancels.`; Linux unverändert. Umsetzung als zwei `const` mit `cfg`. Der Test `every_key_code_is_accepted_by_global_hotkey_and_gnome` prüft den GNOME-Accelerator nur unter Linux.
- `identify.rs` (T1): nur Test-Gates (`gnome_live_*` → `#[cfg(target_os = "linux")]`); Helper bleibt Glow.
- `dashboard.rs` (T1): §2.2; sonst nur die Plattformfassaden. `tray::autostart_enabled()`/`set_autostart()`/`is_running()`/`ensure_running()` bleiben an den heutigen Stellen (V3).

### 2.11 Konstanten, Namen, Pfade, Umgebungsvariablen

| Was | Wert |
|---|---|
| Konfiguration | `XDG_CONFIG_HOME` (absolut) sonst `%LOCALAPPDATA%`, dann `\herdctrl\layouts.json`; `update.json`, `ui.json` daneben |
| Pfadstring für Hashes (Rust) | `PathBuf::from(base).join("herdctrl").join("layouts.json")` – endet `base` auf `\` oder `/`, kommt kein zusätzlicher Trenner |
| Pfadstring in PowerShell (T8) | `$base` = `$env:XDG_CONFIG_HOME`, wenn nicht leer und `[IO.Path]::IsPathRooted($base)` und mit Laufwerk (`^[A-Za-z]:[\\/]` oder `^\\\\`), sonst `$env:LOCALAPPDATA`; `if ($base -match '[\\/]$') { $p = $base + 'herdctrl\layouts.json' } else { $p = $base + '\herdctrl\layouts.json' }` |
| Sperrdateien | `%XDG_RUNTIME_DIR%` sonst `%TEMP%`; `herdctrl-{kind}-{fnv16}.lock`, FNV-1a 64 über die UTF-8-Bytes des Pfadstrings |
| Stop-Event | `Local\herdctrl-tray-{fnv16}`; Beispiel `C:\Users\u\AppData\Local\herdctrl\layouts.json` → `Local\herdctrl-tray-ccdc360177fa2db2` |
| FNV in PowerShell (T8) | `Add-Type` mit C#-`unchecked`-`ulong`-Arithmetik (PS-Ganzzahlen laufen sonst über) und `[Text.Encoding]::UTF8.GetBytes`; Testvektoren `/home/u/.config/herdctrl/layouts.json` → `b7fc927f20e81cf5`, Windows-Pfad oben → `ccdc360177fa2db2` |
| Autostart | `HKCU\[<root>\]Software\Microsoft\Windows\CurrentVersion\Run`, Wert `HerdCtrl` = `"<exe>" --tray` (REG_SZ) |
| StartupApproved | `HKCU\[<root>\]Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run\HerdCtrl` (REG_BINARY, erstes Byte gerade = an) |
| Registry-Umlenkung | `HERDCTRL_REGISTRY_ROOT` = Schlüssel unter HKCU (z. B. `Software\HerdCtrlTest\<id>`); gilt in Rust für Run/StartupApproved, in `install.ps1` zusätzlich für `Environment` (PATH) |
| Installationsort | `%LOCALAPPDATA%\Programs\HerdCtrl\` mit `herdctrl.exe`, `herdctrl-update.ps1`, `herdctrl-update.cmd`, `herdctrl.ico`, `installed-version` |
| Startmenü | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\HerdCtrl.lnk` |
| Release-Assets | `herdctrl-vX.Y.Z-windows-x86_64.zip` (ein Ordner `herdctrl-vX.Y.Z-windows-x86_64\` mit `herdctrl.exe`, `install.ps1`, `herdctrl.ico`, `README.md`, `LICENSE`), `install.ps1`, gemeinsame `SHA256SUMS` (+ `SHA256SUMS.sigstore.json`); Linux-Namen unverändert. In PR-Dry-Runs `GITHUB_REF_NAME` mit `/` → `-` wie heute (Windows-Job mit `shell: bash`). |
| Installer-Einzeiler | `irm https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.ps1 \| iex` |
| Test-Umgebung `install.ps1` | `HERDCTRL_RELEASE_SOURCE` = Verzeichnis: `<dir>\latest` (Text `X.Y.Z`) ersetzt die Redirect-Abfrage, Assets liegen unter `<dir>\vX.Y.Z\<asset>` und werden per `Copy-Item` geholt; `HERDCTRL_REGISTRY_ROOT` wie oben; `LOCALAPPDATA`, `APPDATA`, `TEMP` werden aus `$env:` gelesen (nie `[Environment]::GetFolderPath`), damit der Test sie umlenkt |
| CI-Umgebung Windows | `HERDCTRL_NO_UPDATE_CHECK=1`, `HERDCTRL_REGISTRY_ROOT=Software\HerdCtrlCI\${{ github.run_id }}` |

### 2.12 Stubs, damit Windows nach Welle 1 kompiliert

| Datei | Owner Welle 1 | Stub-Inhalt (Welle 2 ersetzt) |
|---|---|---|
| `src/os/windows/monitors.rs` | T1 | `monitors()` → Err |
| `src/os/windows/desktop.rs` | T1 | `windows()`, `position()` → Err |
| `src/os/windows/process.rs` | T1 | §2.5 |
| `src/os/windows/tests.rs` | T1 | leer (`//! Opt-in Win32 integration tests (windows_*).`) |
| `src/core/applications/windows.rs` | T1 | `discover` leer, `default_terminal` Err |
| `src/tray/windows.rs` | T2 | §2.9 |

Echt schon in Welle 1: `src/os/windows/mod.rs` (T1), `src/os/windows/registry.rs` (T2). Fehlende Funktionen der Welle 2 (`monitor_from_info`, `is_candidate`, `outer_rect`, `enabled_from_registry`, `discover_in`, `split_command_line`) legen T3/T4/T7/T6 an; der Stub muss sie nicht enthalten. Unter Windows sind nach Welle 1 erlaubt: Editor startet, Monitore „unavailable“, keine Apps, kein Tray-Icon. Nicht erlaubt: Panik, `todo!()`, `unimplemented!()`.

## 3. Blocker (jeweils mit Fix; nach dem Fix nicht mehr blockierend)

**B1 – DX12 fehlt im Release-Build.** Spec §2.17/Recherche §3.8 setzen `Backends::DX12` mit WARP-Rückfall voraus und verbieten den Glow-Neustart. `eframe` 0.31.1 aktiviert in `wgpu` nur `metal`/`webgpu` (`default-features = false`); `dx12` kommt allein über die Dev-Dependency `egui_kittest`, also nur in Test-Builds. Der Release-Editor hätte unter Windows nur Vulkan und GLES; ohne Vulkan-Treiber (VMs, RDP, CI) startet er nicht. Der Test-Build würde DX12 haben und den Fehler verdecken. **Fix:** direkter Windows-Eintrag `wgpu = { version = "24.0.5", default-features = false, features = ["dx12"] }` (§5.1). Belegt: Lock bekommt nur die Kante `"wgpu"`, kein neues Paket.

**B2 – Feature-Liste unvollständig.** `CreateEventW` (Stop-Event) ist hinter `Win32_Security` gegated, `ExpandEnvironmentStringsW` (Startmenü-Links) hinter `Win32_System_Environment`, `GetModuleHandleW` (Fensterklasse) hinter `Win32_System_LibraryLoader`. **Fix:** Liste aus §5.1 (per Probe-Kompilat belegt).

**B3 – `HWND_MESSAGE` verliert `TaskbarCreated` und `WM_ENDSESSION`.** Message-only-Fenster erhalten keine Broadcasts; die Spec verlangt Icon-Neuaufbau nach Explorer-Neustart (Pflichtpunkt 11) und Stop bei `WM_ENDSESSION`. **Fix (T7):** verstecktes Top-Level-Fenster, nie angezeigt: `CreateWindowExW(WS_EX_TOOLWINDOW, class, w!("HerdCtrl tray"), WS_POPUP, 0, 0, 0, 0, None, None, hinstance, None)`, ohne `ShowWindow`. Es ist unsichtbar und fällt deshalb aus `desktop::windows()` heraus. `WM_QUERYENDSESSION` → `LRESULT(1)`; `WM_ENDSESSION` mit `wParam != 0` → Icon sofort entfernen (`NIM_DELETE`) und Stop-Flag setzen, da der Prozess nach der Rückkehr enden kann.

**B4 – `Stdio::null()` macht Konsolenprogramme unbrauchbar.** `launch_new` (`launcher.rs:335-338`) und `launch_updater` (`update.rs:299-301`) setzen stdin/stdout/stderr auf `NUL`. Unter Windows bekommt ein Konsolenprogramm (cmd.exe, powershell.exe als Terminal-App, der Updater) dann `NUL` statt seiner neuen Konsole: keine Ausgabe, `Read-Host` kehrt sofort zurück, „Run in terminal“ mit `cmd.exe` ist leer. **Fix:** `os::process::quiet` (§2.3) im Launcher; der Windows-Updater setzt keine Stdio. Rust reicht bei `inherit` ohne Eltern-Handle ein Null-Handle weiter, die neue Konsole füllt es.

**B5 – Exe-Identität vergleicht nie gleich.** `executable_path` nutzt `fs::canonicalize`; unter Windows liefert das `\\?\C:\…`, `QueryFullProcessImageNameW` liefert `C:\…`, und `PathBuf ==` unterscheidet Groß-/Kleinschreibung. `owns()` (`matching.rs:94-96`) wäre nie wahr; die schwache Stufe und die Wiederverwendung laufender Apps fielen aus (Spec Pflichtpunkt 9 „Vergleich ohne Groß-/Kleinschreibung“). Zusätzlich scheitert `canonicalize` (und `fs::metadata`) an App-Execution-Aliases wie `WindowsApps\wt.exe`. **Fix:** `process::same_executable` und Windows-`executable_path` ohne `canonicalize` (§2.3, §2.5).

**B6 – `cmd.exe /C` mit `Command::args` quotet falsch.** Rust quotet Argumente nach MSVC-Regeln (`\"`), `cmd.exe` versteht das nicht; Custom-Commands mit Anführungszeichen (`"C:\Program Files\x\x.exe" --flag`) brechen. Die Recherche-Fassade `shell_wrapper() -> [&str; 2]` kann das nicht ausdrücken. **Fix:** `shell_command`/`append_shell` mit `CommandExt::raw_arg`: `/D /S /C "<script>"` (`/S` nimmt genau die äußeren Anführungszeichen weg, `/D` schaltet AutoRun-Befehle aus der Registry ab). `shell_wrapper` entfällt.

**B7 – Austausch der laufenden Exe scheitert.** Recherche §3.10: `herdctrl.exe.new` schreiben, `Move-Item -Force`. Läuft der Editor (er wird nur gemeldet, nicht beendet), ist `herdctrl.exe` gegen Überschreiben gesperrt; außerdem kann der Rauchtest eine Datei ohne Endung `.exe` nicht starten. **Fix (T8):** neue Exe als `herdctrl.new.exe` ablegen, Rauchtest `$out = & $staged --version 2>&1` (die Zuweisung lässt PowerShell auf die GUI-Exe warten), dann laufende `herdctrl.exe` in `herdctrl.old.exe` umbenennen (bei laufendem Image erlaubt), `herdctrl.new.exe` → `herdctrl.exe`, `herdctrl.old.exe` best effort löschen (sonst beim nächsten Lauf). Schlägt ein Schritt fehl, den alten Zustand wiederherstellen und `Nothing was changed.` melden.

**B8 – Autostart ist nicht isolierbar.** Unter Linux trennt `XDG_CONFIG_HOME` auch den Autostart (`autostart_path` hängt am Konfigurationspfad). Unter Windows schreibt `set_autostart` immer in den echten `HKCU\…\Run`. Jeder isolierte Lauf (Skill `run-app`, `check-windows.ps1`, CI, ein Klick auf „Start at login“ in einem Test-Editor) würde den Autostart des Benutzers ändern; `CLAUDE.md` verbietet das. **Fix:** `HERDCTRL_REGISTRY_ROOT` gilt auch im Rust-Code für Run und StartupApproved (`registry::autostart_key`, §2.5); `check-windows.ps1`, `installer.test.ps1`, CI und der `run-app`-Abschnitt setzen die Variable immer zusammen mit `XDG_CONFIG_HOME`.

## 4. Korrekturen (bindend)

**K1 – Prüfung in Welle 1.** T1 und T2 hängen über den Vertrag voneinander ab; unter Windows kompiliert der Crate erst, wenn beide fertig sind. Jeder Umsetzer prüft mit `cargo check --all-targets --locked` und `cargo clippy --all-targets --locked -- -D warnings`, akzeptiert Fehler nur in Dateien der anderen Task und fasst diese nie an. Die drei Pflichtprüfungen macht der Orchestrator, wenn beide fertig sind. Empfohlen: Welle 0 installiert `rustup target add x86_64-unknown-linux-gnu`; dann prüft jede Welle zusätzlich `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (ohne Tests, ohne Linken; `x11-dl` übersteht fehlendes pkg-config). Scheitert das an Build-Skripten, entscheidet die Linux-CI (Spec Pflichtpunkt 1).

**K2 – `Config::path`** wie §2.8 (zwei `join`, `%LOCALAPPDATA%`, Fehlertext). `install.ps1`, `check-windows.ps1` und der `run-app`-Abschnitt bilden den Pfadstring nach §2.11.

**K3 – Toter Code und Gates.** Linux-only werden mindestens: `os::linux`, `os::gnome`, `Backend::for_session` und ihr Test, `applications/linux.rs`, `renderer`-Treiberlogik und ihre Tests, `update::{UPDATE_SCRIPT_URL, config_home, updater_script}` und deren Tests, die `/bin/sleep`-Tests, `launcher::{gnome_tests, x11_tests}`, `identify`-Live-Test, Signal-Test im Tray, `autostart_entry` und `quotes_autostart_exec`, `escapes_menu_mnemonics` (wandert nach `tray/linux.rs`). Unix-Dateimodi in `config.rs`/`update.rs` (Code und Assertions) unter `cfg(unix)`.

**K4 – Namensauflösung und Plattform-Alias** wie §2.1 Regeln 1–2.

**K5 – `Backend::supported`** fehlt in der Recherche; `dashboard.rs:566` und `:987` brauchen es. Texte wie §2.2.

**K6 – Win-Taste in der Anzeige.** `SUPER_LABEL` in `os` (T1). Tray-Labels (T2) und Recorder-Labels (T1) zeigen unter Windows `Win+…`; die Tests `labels_hotkeys_readably` und `records_held_modifiers_in_stored_order`/`label(…)` erwarten `format!("{SUPER_LABEL}+…")` statt eines festen `Super`. Gespeichert und an `global-hotkey` übergeben wird weiter `Super+…`.

**K7 – Matching.** Wie §2.7. `owns()` vergleicht mit `same_executable`; `terminal_descendant` liest `command_line`; die Linux-Tests ziehen nach `launcher/linux_matching_tests.rs` (in `launcher.rs` deklariert) und behalten ihre Assertions; `x11_tests.rs` importiert `crate::os::linux`.

**K8 – Windows-`executable_path`/`identifies_app`** wie §2.5: `PATHEXT` (Standard `.COM;.EXE;.BAT;.CMD`, wenn leer), ein Name mit Endung wird nicht erweitert, ein Name mit `\`, `/` oder Laufwerk wird direkt geprüft. `identifies_app` liest die ersten zwei Bytes; nicht lesbar → `false`.

**K9 – Wiederherstellen ohne Aktivieren.** `SW_RESTORE` aktiviert das Fenster (Fokuswechsel, Spec Pflichtpunkt 6 „kein Fokusdiebstahl“). T4 nutzt bei `IsIconic || IsZoomed`: `GetWindowPlacement`, `showCmd = SW_SHOWNOACTIVATE.0 as u32`, `SetWindowPlacement`. Der Test `windows_maximized_window_is_restored_first` prüft danach `!IsZoomed && !IsIconic` und dass `GetForegroundWindow()` unverändert ist. Zeigt der Test, dass das Fenster maximiert bleibt, nimmt T4 `ShowWindow(SW_RESTORE)` und vermerkt es im Report (dann gilt Spec §2.7 wörtlich).

**K10 – Hängende Fenster.** `SetWindowPos`/`SetWindowPlacement` auf ein Fenster eines hängenden Threads blockieren den Aufrufer; der Launcher-Worker hielte `VIEW_RUN` und alle weiteren Starts stünden. Vor dem Verschieben `IsHungAppWindow(hwnd)` → `Err("The window is not responding; HerdCtrl did not move it")`.

**K11 – Zweiter Durchlauf.** Nach `SetWindowPos` erneut `DWMWA_EXTENDED_FRAME_BOUNDS` lesen; weicht eine Kante um mehr als 1 px von der Zone ab, Ränder neu bestimmen und genau einmal erneut `SetWindowPos`. Davor wieder `IsWindow` + PID-Prüfung (jede `SetWindowPos`-Zeile hat eine unmittelbar vorangehende PID-Prüfung). Keine Schleife; `launcher::settle` bleibt.

**K12 – DPI.** `enable_dpi_awareness()` in `main` für alle Modi (Tray, Identify-Helfer, Editor) und am Anfang jedes `windows_`-Tests und jedes Tests, der echte Monitore liest.

**K13 – Stop-Event.** Name nach §2.11. Manuelles Reset, nach `CreateEventW` sofort `ResetEvent` (ein vom Installer noch offenes Event könnte gesetzt sein). `stop_requested()` = Flag oder `WaitForSingleObject(event, 0) == WAIT_OBJECT_0`. Das Handle liegt als `isize` in einem `static` (Regel 4). Test (Windows, kein Fenster): eindeutiger Name, `install_stop`, `OpenEventW(EVENT_MODIFY_STATE)` + `SetEvent`, `assert!(stop_requested())`, Flag zurücksetzen. Während das Popup-Menü offen ist, sieht der Tray das Event erst nach dem Schließen; der 5-s-Rückfall des Installers deckt das.

**K14 – Icon und Menü (T7).** Callback-Nachricht `WM_APP + 1`, `NIM_ADD` mit `NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP`, danach `NIM_SETVERSION` mit `NOTIFYICON_VERSION_4`. Ereignis = `LOWORD(lParam)`: `NIN_SELECT`/`NIN_KEYSELECT` → `Message::Edit`; `WM_CONTEXTMENU` → Menü an `GetCursorPos`. Vor `TrackPopupMenuEx((TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY).0, …)` `SetForegroundWindow(eigenes Fenster)`, danach `PostMessageW(eigenes Fenster, WM_NULL, …)` (nur eigenes Fenster). Menü bei jedem Öffnen aus `state.entries()`, ID = Index + 1, Rückgabe → `entries[id - 1]` → `Message` über `tx`. Labels: `&` → `&&`. Tooltip `HerdCtrl`. `TaskbarCreated` (`RegisterWindowMessageW`) → `NIM_ADD` + `NIM_SETVERSION` erneut. Zustand für die Fensterprozedur in einem `thread_local!`, nicht über globale `static mut`.

**K15 – Icon-Bild.** HICON in `GetSystemMetrics(SM_CXSMICON)`-Größe; entweder aus `assets/HerdCtrl-Iconset/herdctrl.ico` per `include_bytes!` + `LookupIconIdFromDirectoryEx` + `CreateIconFromResourceEx`, oder aus `assets/icon.png` herunterskaliert (32-bit-DIB, `CreateIconIndirect`). `DestroyIcon` in `shutdown`.

**K16 – Hotkeys.** `GlobalHotkeys` liegt neutral in `tray.rs` (§2.9), der X11-Code wird dorthin verschoben, nicht kopiert. `Drop` hebt alle Bindungen auf, bevor der Manager (und unter Windows sein Fenster) fällt; das geschieht auf dem Tray-Thread. Unter Windows `Hotkeys::new` immer auf dem Thread, der `idle` pumpt.

**K17 – Autostart.** `pub(super) fn enabled_from_registry(run: Option<&str>, approved: Option<&[u8]>) -> bool` = `run` vorhanden und enthält `--tray`, und (`approved` fehlt oder leer oder erstes Byte gerade). Tests: fehlt; `0x02`; `0x03`; `0x06`; leeres Binär; Wert ohne `--tray`. `set_autostart(true)` schreibt `format!("\"{}\" --tray", exe.display())` nach `autostart_key(RUN_KEY)` **und löscht** den StartupApproved-Wert (sonst bliebe ein in den Einstellungen deaktivierter Eintrag aus und der Haken spränge zurück). `set_autostart(false)` löscht beide Werte. Pfad nicht UTF-8 → `Err("Executable path is not UTF-8")` wie Linux.

**K18 – Benachrichtigung (T7).** `NIM_MODIFY` mit `NIF_INFO`, `szInfoTitle` ≤ 63, `szInfo` ≤ 255 UTF-16-Einheiten (an Zeichengrenze kürzen), `dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON` mit `hBalloonIcon`. Immer auch `eprintln!`. Ohne Icon nur `eprintln!`.

**K19 – Updater** wie §2.8: `-Command` mit einfachen Anführungszeichen statt `-File` (das Fenster bleibt bis Enter offen, wie unter Linux), `CREATE_NEW_CONSOLE`, keine Stdio-Umlenkung, `XDG_CONFIG_HOME` über die Umgebung. Tests `updater_args_*` ohne Prozessstart: Pfad mit Leerzeichen und `'`, `None`-Fall enthält `INSTALL_SCRIPT_URL`, kein Argument enthält `"`.

**K20 – `fetch_latest` unter Windows** wie §2.8 (`curl.exe`, `-o NUL`, `CREATE_NO_WINDOW`, eigener 20-s-Wächter). Rusts Programmsuche findet `System32\curl.exe` vor `PATH`-Einträgen; kein absoluter Pfad nötig.

**K21 – Release-Notes.** `update::open_release_notes` ruft unter Windows `os::windows::open_url` (eigener Thread mit COM), damit `ShellExecuteW` nicht auf dem UI-Thread läuft (`dashboard.rs:546`). Rückgabe `Ok(())`.

**K22 – Renderer** wie §2.10. Kein `/proc/self/exe`, kein `exec`, keine Vulkan-Loader-Variablen unter Windows.

**K23 – App-Picker (T6).** Quellen `%APPDATA%\Microsoft\Windows\Start Menu\Programs` vor `%ProgramData%\Microsoft\Windows\Start Menu\Programs`, rekursiv `*.lnk`; gleicher `id` → Benutzer gewinnt. COM nach Regel 6 einmal pro `discover()`-Aufruf. `GetPath(…, SLGP_RAWPATH.0 as u32)`, danach `ExpandEnvironmentStringsW`. Filter: Ziel endet (ohne Groß/Klein) auf `.exe` und existiert; Dateiname beginnt nicht mit `unins`; Linkname enthält nicht `uninstall` (ohne Groß/Klein); leeres Ziel (MSIX) raus. `is_terminal`/`terminal_exec` nach Recherche §3.6. Sortierung wie Linux (`name.to_lowercase()`, `id`). Test: `.lnk` im Temp-Verzeichnis per COM erzeugen (`SetPath`, `SetArguments`, `SetWorkingDirectory`, `SetDescription`, `IPersistFile::Save`), `discover_in` liest sie, ein `unins000.exe`-Link und ein Link ohne Ziel fallen heraus; `split_command_line` mit `"a b" c` und `\"`.

**K24 – `install.ps1`: Kodierung, Version, Rauchtest.** Die Datei ist reines ASCII (kein `…`, `·`, `–`, keine Umlaute): Windows PowerShell 5.1 liest BOM-lose Skripte als ANSI und `irm` dekodiert `application/octet-stream` ohne Zeichensatz. `installer.test.ps1` prüft, dass jedes Byte < 0x80 ist. Die installierte Version kommt nur aus `installed-version` (PRD §4.7: nie die alte Exe ausführen). Rauchtest nur mit der neuen Exe (B7).

**K25 – Benutzer-PATH.** Lesen mit `(Get-Item $key).GetValue('Path', '', 'DoNotExpandEnvironmentNames')`, Schreiben mit `Set-ItemProperty`/`New-ItemProperty -PropertyType ExpandString` (Typ erhalten, `%VAR%` nicht auflösen; nie `[Environment]::SetEnvironmentVariable`). Einträge ohne Groß/Klein und ohne abschließendes `\` vergleichen; nur den eigenen Eintrag anfügen oder entfernen. Danach `WM_SETTINGCHANGE` mit `"Environment"` per `SendMessageTimeout(HWND_BROADCAST, …, SMTO_ABORTIFHUNG, 5000)` über `Add-Type`. `$key` = `HKCU:\[<root>\]Environment`.

**K26 – Tray stoppen und neu starten (T8).** Pfad und FNV nach §2.11, Event `[Threading.EventWaitHandle]::OpenExisting($name)` → `.Set()`; bis 5 s auf das Ende warten; danach `Stop-Process` nur für `herdctrl.exe`-Prozesse mit `ExecutablePath` = installierte Exe (ohne Groß/Klein) und `--tray` in der `CommandLine`. Neustart nur, wenn vorher einer lief: `Start-Process -FilePath $exe -ArgumentList '--tray'`. Ein laufender Editor wird gemeldet (`The HerdCtrl editor is open; it uses the new version after a restart.`).

**K27 – `installer.test.ps1`.** Bricht ab, wenn `HERDCTRL_REGISTRY_ROOT` nicht gesetzt ist; legt den Testschlüssel an und löscht ihn am Ende (`finally`). Temp-`LOCALAPPDATA`/`APPDATA`/`TEMP`, Release-Verzeichnis nach §2.11, Fixture-Exe `target\release\herdctrl.exe` (vorher `cargo build --release --locked`). Fälle wie `installer.test.py` plus: laufender Editor blockiert den Austausch nicht (B7), PATH behält `REG_EXPAND_SZ` und fremde `%VAR%`-Einträge (K25), ASCII-Prüfung (K24). Tray-Stopp-Fall startet den Tray mit isoliertem `XDG_CONFIG_HOME` und prüft, dass das Event ihn beendet.

**K28 – `.gitattributes`** genau wie §5.2.

**K29 – CI und Release (T9).** `ci.yml`: Job `windows` auf `windows-latest` mit Env aus §2.11, Schritte wie Recherche §3.10 (Toolchain mit `rustfmt` und `clippy`); `cargo test --locked windows_ -- --ignored --test-threads=1 --nocapture`; Linux-Job unverändert. `release.yml`: Jobs `build-linux` (heutige Schritte bis einschließlich Packen, Upload `dist-linux`), `build-windows` (`windows-latest`, `shell: bash` für die Namensbildung, `cargo build --release --locked`, Ordner nach §2.11, ZIP mit `pwsh -Command Compress-Archive`, Upload `dist-windows`), `release` (`ubuntu-24.04`, `needs` beide, lädt beide, legt `install.sh`, `update.sh`, `install.ps1` dazu, `sha256sum -- *.tar.gz *.zip install.sh update.sh install.ps1 > SHA256SUMS`, dann die heutigen Signier-, Prüf-, Attest- und Draft-Schritte mit unveränderter Identität). Die Berechtigungen `contents: write`, `id-token: write`, `attestations: write` nur im Job `release`. Release-Notes um den PowerShell-Einzeiler ergänzen.

**K30 – Isolation in `check-windows.ps1` und `run-app`.** Immer `XDG_CONFIG_HOME` (Temp), `HERDCTRL_REGISTRY_ROOT` (Testschlüssel, am Ende gelöscht) und `HERDCTRL_NO_UPDATE_CHECK=1`. Nur selbst gestartete Prozesse beenden, Tray über das Event. Der Terminal-Messlauf (R13) startet eine Zone mit „Run in terminal“ über `wt.exe` und über `cmd.exe`, protokolliert Fensterbesitzer (PID, Exe) und ob `pick` ein Fenster fand, und testet ein Skript mit `;` (Windows Terminal trennt Befehle an `;`). Das Ergebnis steht als R13 in der Spec, bevor die Terminalregel als fertig gilt.

**K31 – Messung PRD §6.** Exe-Größe nach `cargo build --release --locked` (mit DX12, Vulkan, GLES, Glow), Editor-RAM und Startzeit, Tray-RAM, Zeit vom Stop-Event bis Prozessende; Methode und Datum in `VALIDATION.md`. Überschreitet die Exe 15 MB, wird das als Abweichung gemeldet und kein Backend stillschweigend entfernt.

## 5. Wellen

### 5.1 Welle 0 (Orchestrator, vor allen Tasks)

`Cargo.toml` – `[dependencies]` bleibt bis auf das Herausnehmen der Linux-Crates gleich; neu:

```toml
[dependencies]
eframe = { version = "0.31.1", default-features = false, features = ["glow", "wgpu", "x11"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
global-hotkey = "0.7"
shlex = "2"

[target.'cfg(target_os = "linux")'.dependencies]
freedesktop-desktop-entry = { version = "0.8.3", default-features = false }
ksni = { version = "0.3.7", default-features = false, features = ["async-io", "blocking"] }
zbus = { version = "5.19.0", default-features = false, features = ["async-io", "blocking-api"] }
x11-dl = "2.21.0"
libc = "0.2"

[target.'cfg(windows)'.dependencies]
# eframe builds wgpu without DX12; this adds it (same crate, no new package).
wgpu = { version = "24.0.5", default-features = false, features = ["dx12"] }
windows = { version = "0.58", features = [
    "Win32_Foundation",
    "Win32_Security",
    "Win32_Graphics_Dwm",
    "Win32_Graphics_Gdi",
    "Win32_Storage_FileSystem",
    "Win32_System_Com",
    "Win32_System_Console",
    "Win32_System_Diagnostics_ToolHelp",
    "Win32_System_Environment",
    "Win32_System_LibraryLoader",
    "Win32_System_Registry",
    "Win32_System_Threading",
    "Win32_UI_HiDpi",
    "Win32_UI_Input_KeyboardAndMouse",
    "Win32_UI_Shell",
    "Win32_UI_WindowsAndMessaging",
] }
```
`[profile.release]` und `[dev-dependencies]` unverändert. `description` darf `A native workspace layout editor and launcher for Linux and Windows` werden (kein Einfluss auf den Lock).

`Cargo.lock`: `RUSTUP_TOOLCHAIN=stable cargo update -p herdctrl --offline`. Erwartet (belegt): Ausgabe „Locking 0 packages“, `git diff Cargo.lock` zeigt genau `+ "wgpu",` und `+ "windows",` im Paket `herdctrl`. Jede andere Änderung → abbrechen und melden.

Optional: `rustup target add x86_64-unknown-linux-gnu` (K1).

PRD §4.8, Kopf, §5, §7 sind im Design-Commit erledigt.

### 5.2 `.gitattributes` (Welle 0)

```gitattributes
*.sh  text eol=lf
*.py  text eol=lf
*.mjs text eol=lf
*.js  text eol=lf
*.ps1 text eol=crlf
```

Folgen mit `core.autocrlf=true` auf dieser Maschine:
- Der Index enthält schon heute für alle 75 Textdateien LF; `git add --renormalize .` nach dem Anlegen darf nur `.gitattributes` als neu zeigen (prüfen). Kein Inhalt ändert sich in Commits.
- Die Arbeitskopien von `*.sh`, `*.py`, `*.mjs`, `*.js` bleiben CRLF, bis sie neu ausgecheckt werden; lokal ohne Folgen (sie laufen hier nicht). Wer sie auffrischen will: `git checkout -- install.sh update.sh 'scripts/*.py' 'scripts/*.mjs' 'scripts/*.sh' 'gnome-extension/**/*.js'` bei sauberem Baum.
- Neue `*.ps1` liegen im Index mit LF und im Arbeitsbaum mit CRLF, auf jedem Betriebssystem (auch auf dem Linux-Release-Runner). Das Release-`install.ps1` hat also CRLF; `SHA256SUMS` entsteht im selben Job über genau diese Bytes.
- `.rs`, `Cargo.toml`, `Cargo.lock`, `*.md` bleiben unter `autocrlf` (CRLF im Arbeitsbaum, LF im Index). `rustfmt` behält den Zeilenstil je Datei (`newline_style = Auto`), `cargo fmt --check` ist davon nicht betroffen. `windows-latest` hat ebenfalls `autocrlf=true`, das Verhalten ist dort gleich.
- `cargo update` schreibt `Cargo.lock` mit LF; Git normalisiert beim `add`, der Diff bleibt bei zwei Zeilen (CRLF-Warnungen sind harmlos).

### 5.3 Wellen und Dateien (ohne Überschneidung)

| Welle | Task | Dateien (ausschließlich) | Hängt ab von | Liefert |
|---|---|---|---|---|
| 0 | Orchestrator | `Cargo.toml`, `Cargo.lock`, `.gitattributes` | – | §5.1, §5.2 |
| 1 | T1 OS-Fassaden | `src/os/mod.rs`, `src/os/process.rs` (neu), `src/os/linux.rs`, `src/os/gnome.rs`, `src/os/gnome/hotkeys.rs` (nur falls nötig), `src/os/child_env.rs`, `src/os/windows/mod.rs` (neu, echt), `src/os/windows/monitors.rs`, `desktop.rs`, `process.rs` (neu, Stubs), `src/os/windows/tests.rs` (neu, leer), `src/core/launcher.rs`, `src/core/launcher/matching.rs`, `src/core/launcher/x11_tests.rs`, `src/core/launcher/gnome_tests.rs`, `src/core/launcher/linux_matching_tests.rs` (neu), `src/core/applications.rs`, `src/core/applications/linux.rs` (neu), `src/core/applications/windows.rs` (neu, Stub), `src/ui/dashboard.rs`, `src/ui/dashboard/snapshots.rs`, `src/ui/dashboard/interactions.rs`, `src/ui/hotkey_input.rs`, `src/ui/identify.rs` | Welle 0 | §2.2–§2.7, §2.10 (T1-Teile) |
| 1 | T2 Tray und Dateien | `src/tray.rs`, `src/tray/linux.rs` (neu), `src/tray/windows.rs` (neu, Stub), `src/os/windows/registry.rs` (neu, echt), `src/main.rs`, `src/cli.rs` (nur falls nötig), `src/core/config.rs`, `src/core/update.rs`, `src/ui/renderer.rs`, `src/ui/theme.rs` | Welle 0; Vertrag von T1 (`os::SUPER_LABEL`, `os::windows::{enable_dpi_awareness, attach_parent_console, open_url}`, `applications::{discover, default_terminal, executable_path}`) | §2.8–§2.10 (T2-Teile) |
| 2 | T3 Monitore | `src/os/windows/monitors.rs` | T1 | `monitors`, `monitor_from_info` + Tests |
| 2 | T4 Fenster | `src/os/windows/desktop.rs`, `src/os/windows/tests.rs` | T1 | `windows`, `position`, `is_candidate`, `outer_rect` + Tests, `windows_`-Integrationstests (eigenes `CreateWindowExW`-Fenster) |
| 2 | T5 Prozesse | `src/os/windows/process.rs` | T1 | §2.5 + Unit-Tests + eigener `windows_descendants_*`-Test (ignored) in derselben Datei |
| 2 | T6 App-Picker | `src/core/applications/windows.rs` | T1 | K23 |
| 2 | T7 Tray | `src/tray/windows.rs` | T2 | B3, K13–K18 |
| 2 | T8 Installer | `install.ps1`, `scripts/installer.test.ps1` | Vertrag §2.11, B7, K24–K27 | – |
| 2 | T9 CI und Check | `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `scripts/check-windows.ps1` | Vertrag §2.11, K29, K30 | – |
| 2 | T10 Skill | `.claude/skills/run-app/SKILL.md` | §2.11, B8, K30 | – |
| 3 | T11 EN | `docs/manual.md`, `README.md`, `CHANGELOG.en.md` | Welle 2, R13 | – |
| 3 | T12 DE | `docs/handbuch.md`, `CHANGELOG.md` | Welle 2, R13 | – |
| nach 3 | Orchestrator | `VALIDATION.md`, Spec (R13) | Messungen K31 | – |

T1 und T2 haben keine gemeinsame Datei: `os/windows/mod.rs` (T1) deklariert `pub mod registry;`, die Datei `registry.rs` gehört T2; `main.rs` (T2) ruft Funktionen aus `os/windows/mod.rs` (T1), ändert die Datei aber nicht. `main.rs` braucht keine neue `mod`-Zeile. Prüfung nach jeder Welle: K1, danach die drei Pflichtprüfungen; nach Welle 2 zusätzlich `cargo test --locked windows_ -- --ignored --test-threads=1` (mit `HERDCTRL_REGISTRY_ROOT`), `scripts/check-windows.ps1`, `scripts/installer.test.ps1`, `render_ui_snapshots` unter Windows ansehen.

## 6. Rulings dieser Validierung

- **V1** Direkter Windows-Eintrag `wgpu` mit `dx12` — ohne ihn fehlt DX12 im Release (B1) — Kosten falls falsch: eine Zeile, zweite Lock-Kante. Spec Pflichtpunkt 3 („nur die neue Kante“) gilt damit für zwei Kanten.
- **V2** Feature-Liste aus §5.1 — per Probe belegt — Kosten: keine.
- **V3** Ausnahmen für den UI-Thread unter Windows: `tray::autostart_enabled()` (ein HKCU-Wert, alle 2 s), `tray::set_autostart()` (Klick), `tray::is_running()`/`ensure_running()` (Dateisperre, `Command::spawn`) bleiben wie unter Linux an ihren Stellen; sie sind nicht blockierend wie die heutigen Datei- und Spawn-Aufrufe. `ShellExecuteW` wandert auf einen Thread (K21). Spec Pflichtpunkt 5 wird um diese Ausnahmen ergänzt — Kosten falls falsch: Umbau der Dashboard-Abfrage auf einen Worker.
- **V4** `HERDCTRL_REGISTRY_ROOT` auch im Rust-Code (B8) — einzige Möglichkeit, den Autostart wie unter Linux zu isolieren — Kosten: eine Umgebungsvariable, die nur Tests setzen.
- **V5** `shell_command`/`append_shell` mit `cmd.exe /D /S /C "…"` statt `shell_wrapper` (B6) — `/D` verhindert fremde AutoRun-Befehle — Kosten: Custom-Commands, die AutoRun-Makros erwarten, sehen sie nicht.
- **V6** Verstecktes Top-Level-Fenster statt `HWND_MESSAGE` (B3) — Broadcasts kommen nur so an — Kosten: keine (unsichtbar, nicht in der Fensterliste).
- **V7** Unter Windows keine Stdio-Umlenkung für gestartete Programme und den Updater (B4) — Konsolen brauchen ihre eigenen Handles — Kosten: aus einem Terminal gestartete Editoren reichen dessen Handles weiter.
- **V8** Wiederherstellen ohne Aktivieren, mit Messung (K9) — Spec verbietet Fokusdiebstahl — Kosten: Rückfall auf `SW_RESTORE`, falls der Test es verlangt.
- **V9** Hängende Fenster werden nicht verschoben (K10) — schützt `VIEW_RUN` — Kosten: ein Fenster, das gerade kurz hängt, bleibt liegen; `settle` versucht es erneut.
- **V10** Keine Windows-eigenen Launcher-Texte in Stufe 1: die Store-App-Grenze steht nur im Handbuch, der Single-Instance-Text („desktop entry“) bleibt neutral — `launcher.rs` bleibt frei von Plattformtexten — Kosten: ein etwas linuxiger Fehlertext unter Windows.
- **V11** Win-Taste: Anzeige „Win“, Speicherung „Super“; Windows-Beispiel `Ctrl+Alt+D` (Win-Kombinationen sind oft reserviert) — Kosten: keine.
- **V12** `install.ps1` tauscht die Exe per Umbenennen (B7) und sendet `WM_SETTINGCHANGE` als Broadcast (K25) — beides Standard für Per-User-Installer; die App selbst sendet nie Nachrichten an fremde Fenster — Kosten: eine liegengebliebene `herdctrl.old.exe` bis zum nächsten Lauf.

## 7. Offen und nicht belegt (Prüfauftrag an Welle 2 und Review)

- `AttachConsole` im interaktiven Terminal: belegt ist nur der umgeleitete Fall (Pipe). `check-windows.ps1` kann es nicht prüfen; manuelle Abnahme: `herdctrl --version` in `cmd.exe` und PowerShell zeigt die Zeile.
- WARP in CI: ob wgpu mit `PowerPreference::LowPower` auf `windows-latest` den DX12-Software-Adapter nimmt, zeigt erst der erste Lauf (`render_ui_snapshots`).
- Windows Terminal und `;`, Fensterbesitzer bei `wt.exe`/conhost: R13 (K30).
- `irm … | iex` mit `application/octet-stream`: in PowerShell 5.1 nicht lokal belegbar; manuell vor dem ersten Release prüfen (die Datei ist ASCII, K24).
