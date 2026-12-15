# Hinweis auf Windows-Terminal-Delegation — Validierung

Stand 2026-12-15, Branch `feature/terminal-delegation-hint` (HEAD `e017100`, gestapelt auf `feature/readme-gallery`). Prüf-Agent (Opus). Geprüft: `docs/superpowers/specs/2026-12-15-terminal-delegation-hint-design.md` (Spec), `docs/superpowers/plans/2026-12-15-terminal-delegation-hint.md` (Plan), `.superpowers/sdd/terminal-delegation-hint-research.md` (Recherche), `AGENTS.md`, `PRD.md`, `CLAUDE.md`, `docs/design-system.md` und der Code (`src/core/applications.rs`, `src/core/applications/{linux,windows}.rs`, `src/core/applications/windows/apps_folder.rs`, `src/core/icons.rs`, `src/core/launcher.rs`, `src/core/launcher/{matching,linux_matching_tests}.rs`, `src/core/update.rs`, `src/os/mod.rs`, `src/os/process.rs`, `src/os/windows/{mod,registry,process,icons}.rs`, `src/ui/{zone_editor,app_picker,workspace,icons,theme}.rs`, `src/ui/dashboard.rs`, `src/ui/dashboard/{run,snapshots}.rs`, `scripts/check-windows.ps1`, `.github/workflows/ci.yml`, `Cargo.toml`, `VALIDATION.md`).

**Urteil: ready after corrections** — 4 Blocker (B1–B4, alle mit Fix), 14 Korrekturen (K1–K14), 7 Rulings (R6–R12), 0 offene Fragen. **Dieser Anhang ist bindend und geht Spec, Plan und Recherche vor.**

Ausgangslage (dieser Rechner, 2026-12-15): `cargo fmt --check` grün; `cargo clippy --all-targets --locked -- -D warnings` (Windows) und `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` grün; `cargo test --locked`: **335 bestanden, 12 ignoriert**.

## 1. Belege (nicht geraten)

| Was | Befund | Quelle |
|---|---|---|
| `RtlGetVersion` im `windows`-Crate | nur `windows::Wdk::System::SystemServices::RtlGetVersion`, Feature `Wdk_System_SystemServices` — **nicht aktiv** (`Cargo.toml:26-46`). Die Spec verbietet eine neue Feature. | `windows-0.58.0/src/Windows/Wdk/System/SystemServices/mod.rs:5998`, `windows-0.58.0/Cargo.toml:397` |
| `OSVERSIONINFOW`, `GetVersionExW` | `Win32_System_SystemInformation` (aktiv) | `Windows/Win32/System/SystemInformation/mod.rs:1189`, `:207` |
| `NTSTATUS` (mit `is_ok()`) | `Win32_Foundation` (aktiv) | `Windows/Win32/Foundation/mod.rs:10925` |
| `GetProcAddress` → `FARPROC = Option<unsafe extern "system" fn() -> isize>` | `Win32_System_LibraryLoader` (aktiv); bräuchte `transmute` | `LibraryLoader/mod.rs:282`, `Foundation/mod.rs:11090` |
| App-Manifest mit `supportedOS` | **keins** (kein `build.rs`, keine `.manifest`/`.rc`) | `grep` im Repo |
| Probe-Crate im Scratchpad gegen `windows = "=0.58.0"` mit **genau** den Features aus `Cargo.toml`, `#![deny(warnings)]`, `cargo clippy -- -D warnings` sauber | `#[link(name = "ntdll", kind = "raw-dylib")] extern "system" { fn RtlGetVersion(*mut OSVERSIONINFOW) -> NTSTATUS; }` → **Build 26100**; `GetProcAddress`+`transmute` → 26100; `GetVersionExW` → **6.2.9200** (manifestlos gedeckelt, also unbrauchbar) | gemessen 2026-12-15, Windows 11 Enterprise 26100, nur lesend |
| `HKCU\Console\%%Startup` | Schlüssel **existiert nicht** (`reg query` nur lesend) → `classify(None, true)` = `WindowsTerminal` — deckt sich mit dem Ledger | gemessen 2026-12-15 |
| `conhost.exe` ohne Client-Befehlszeile | `C:\Windows\System32\conhost.exe` enthält als UTF-16-String `%WINDIR%\system32\cmd.exe` (Offset `0xc4aa8`) — der eingebaute Standard-Client. Nur die Datei gelesen, nichts gestartet. | Scan der Binärdatei, 2026-12-15 |
| `conhost.exe` mit Befehlszeile auf einem Rechner mit WT-Delegation | `ConsoleWindowClass`-Fenster, Besitzer `cmd.exe`, Nachfahre des Trays, platziert — **keine** Übergabe an Windows Terminal | `VALIDATION.md:353-354` (Terminal-Probe 2026-12-08) |
| conhost gibt den Rest seiner Befehlszeile unverändert an den Client | Review Windows-Port B1 | `.superpowers/sdd/2026-12-08-windows-port/review.md:76` |
| egui: `ui.label` in `ui.horizontal` umbricht **nicht** (`TextWrapMode::Extend`, solange das Layout nicht `main_wrap` ist); `Label::wrap()` erzwingt Umbruch an `available_width` | `egui-0.31.1/src/ui.rs:668-693`, `widgets/label.rs:63` |
| Kein globales `wrap_mode` im Theme | `grep wrap_mode src/ui` → nur `snapshots.rs:270` |
| CI Windows | `windows-latest`, `cargo test --locked`, `windows_`-Tests (`--ignored`) und `check-windows.ps1 -Runs 3 -TerminalProbe` | `.github/workflows/ci.yml:76-92` |
| Terminal-Probe-Abnahme | nur Variante `default` (Run in terminal ohne App → `default_terminal` → conhost); `wt.exe` ist Messung | `scripts/check-windows.ps1:564-575` |
| `default_terminal`-Aufrufer | `launcher.rs:363` (Launch-Worker), `update.rs:394` (nur `cfg(linux)`) | `grep` |
| `discover`-Aufrufer | `dashboard.rs:237` (Worker-Thread), `launcher.rs:130` über `discover_for_launch` (Launch-Worker), sonst nur Tests | `grep` |
| Retry | `Action::RetryFailed` → `self.launch(view, Some(zones))` → derselbe `launcher::launch` | `src/ui/dashboard/run.rs:48-52` |

## 2. PRD-Prüfung

| PRD | Betroffen | Prüfung / Abweichung |
|---|---|---|
| §4.8 „Applications come from Start menu shortcuts and from the Apps folder“ | ja | **Abweichung:** ein synthetischer Eintrag *Console Host*. Ausdrücklicher Auftrag des Benutzers vom 2026-12-15 (Spec R3); als Produktänderung in §4.8 ausweisen (K12, wörtlicher Satz dort). |
| §4.8 „Windows Terminal packages are not listed“ | nein | Bleibt; `apps_folder.rs:94-103` unverändert. |
| §4.8 „the process ID is verified before every move“ | nein | Das Feature verschiebt nichts, sucht keine fremden Fenster, ordnet nichts über Titel zu; es lehnt nur vor dem Start ab. |
| §4.5 Launch-Pipeline | nein | Vorprüfung wie die drei bestehenden (`launcher.rs:186-218`); nichts wird gestartet. |
| §4.9 Editor, Design-System | ja (nur UI) | Kein neuer Zonenzustand, keine neue `Palette`-Rolle, keine Warnfarbe (`design-system.md:141`, R7): `Icon::Warning` + `text_muted`, Body 14 px auf `bg_raised` (≥ 12 px, `design-system.md:44`). |
| §6 Reliability (5-s-Timeout) | nein | Bleibt; Scheitern vor dem Start ist konform. |
| AGENTS.md „keine blockierenden Aufrufe im UI-Thread“ | ja | Registry und `RtlGetVersion` nur in `discover_with` und im `cmd`-Fallback von `default_terminal`; beide laufen nur auf Workern (§1). Der UI-Thread liest nur das `bool`. |
| AGENTS.md / CLAUDE.md „Desktop ist kein Testfeld“ | ja | Kein Test startet `conhost.exe`, eine Shell oder Windows Terminal; `console_delegation()` wird in Tests nicht aufgerufen (maschinenabhängig), nur `windows_build()` (liest). |

Abnahmekriterien dieses Features: (a) `classify`-, `is_windows_11_build`-, `opens_in_windows_terminal`-, `windows_terminal_block`-, `row_detail`-Tabellen grün; (b) `list_console_host` und `command_prompt` getestet ohne echtes Startmenü und ohne Registry; (c) kittest: Hinweis im Inspector da/nicht da; (d) `render_ui_snapshots` mit `delegation-inspector-{dark,light}` und `delegation-picker-{dark,light}` gerendert und angesehen, bestehende `edit-*`/`picker-*` **bytegleich**; (e) Galerie (`docs/images`) unverändert; (f) Windows- und Linux-Clippy grün; (g) beide Handbücher, Changelogs, README, PRD §4.8, `VALIDATION.md`.

## 3. Vertrag (bindend)

Texte in Anführungszeichen bzw. Codeblöcken sind wörtlich. Rust-Kommentare Englisch.

### 3.1 `src/core/applications.rs` (T2)

Neues Feld **am Ende** der Struktur (nach `icon`):

```rust
    /// The app's windows open inside the running Windows Terminal process (Windows 11 default
    /// terminal, or Windows Terminal itself), so HerdCtrl can neither match nor place them.
    /// Always false on Linux.
    pub opens_in_windows_terminal: bool,
```

Keine neue Methode, kein neuer Re-Export.

### 3.2 Alle `InstalledApp`-Literale (14 Stellen, `grep -rn "InstalledApp {" src`)

Jede Stelle genau einem Task; Wert überall `false`, außer wo T4 ihn später berechnet.

| # | Stelle | Plattform | Welle 1 (T2) | später |
|---|---|---|---|---|
| 1 | `src/core/applications.rs:120` (Test `app`) | beide | `false` | — |
| 2 | `src/core/applications/linux.rs:242` (`prepare`) | Linux | `false` | — |
| 3 | `src/core/applications/linux.rs:382` (Test) | Linux | `false` | — |
| 4 | `src/core/applications/windows/apps_folder.rs:108` (`app`) | Windows | `false` | — |
| 5 | `src/core/applications/windows.rs:189` (`prepare`) | Windows | `false` | T4: `opens_in_windows_terminal(&file_name, delegation)` |
| 6 | `src/core/applications/windows.rs:283` (`synthetic`) | Windows | `false` | T4: Parameter (3.5) |
| 7 | `src/core/icons.rs:126` (Test) | beide | `false` | — |
| 8 | `src/core/launcher.rs:627` (Test `installed_app`) | beide | `false` | — |
| 9 | `src/core/launcher/matching.rs:161` (Test) | beide | `false` | — |
| 10 | `src/core/launcher/linux_matching_tests.rs:16` | Linux | `false` | — |
| 11 | `src/core/launcher/linux_matching_tests.rs:78` | Linux | `false` | — |
| 12 | `src/ui/app_picker.rs:335` (Test) | beide | `false` | — |
| 13 | `src/ui/zone_editor.rs:346` (Test `installed`) | beide | `false` | — |
| 14 | `src/ui/dashboard/snapshots.rs:44` (`app`) | beide | `false` | — |

T2 setzt in Welle 1 **alle 14** (B1). Linux-Stellen 2, 3, 10, 11 werden nur mit `--target x86_64-unknown-linux-gnu` geprüft (K13).

### 3.3 `src/core/launcher.rs` (T2)

```rust
/// Why a zone with this app must not start: its window would belong to Windows Terminal.
const WINDOWS_TERMINAL_MESSAGE: &str = "Windows Terminal would host this window, which HerdCtrl cannot place. Nothing was started. Choose Console Host for this zone, or set Terminal to Windows Console Host under For developers in Windows Settings.";

/// Why a zone must not start: its window would belong to Windows Terminal. Pure.
fn windows_terminal_block(app: &applications::InstalledApp) -> Option<String> {
    app.opens_in_windows_terminal
        .then(|| WINDOWS_TERMINAL_MESSAGE.to_string())
}
```

Stelle der Vorprüfung: in `launch`, in der Zonen-Schleife **direkt nach** dem Block „choose a terminal application to run a terminal program“ (endet heute `launcher.rs:218` mit `continue; }`) und **vor** `let matcher = …` (`:219`):

```rust
                if let Some(error) = selected_app.as_ref().and_then(windows_terminal_block) {
                    let _ = events.send(Report::zone(index, &zone.name, Outcome::Failed(error)));
                    continue;
                }
```

Reihenfolge damit: Display fehlt → Auswahl-Fehler → Terminal nötig → **Windows Terminal** → Matcher/Reuse/Start. Weder `reserve` noch `scope.spawn` laufen für die Zone; Retry nimmt denselben Weg (`run.rs:48-52`). Funktion und Konstante sind plattformneutral (kein `cfg`), auf Linux immer `None`.

Test (T2, im bestehenden `mod tests`):

```rust
    #[test]
    fn only_apps_hosted_by_windows_terminal_are_blocked() {
        let mut app = installed_app();
        assert_eq!(windows_terminal_block(&app), None);
        app.opens_in_windows_terminal = true;
        assert_eq!(
            windows_terminal_block(&app).as_deref(),
            Some("Windows Terminal would host this window, which HerdCtrl cannot place. Nothing was started. Choose Console Host for this zone, or set Terminal to Windows Console Host under For developers in Windows Settings.")
        );
    }
```

### 3.4 `src/os/windows/console.rs` (neu) und `src/os/windows/mod.rs` (T4)

`src/os/windows/mod.rs`: `pub mod console;` alphabetisch **vor** `pub mod desktop;` (`mod.rs:33`). Kein `cfg` nötig: `src/os/mod.rs:9-10` bindet `windows` nur unter `cfg(windows)` ein, Linux kompiliert die Datei nie.

```rust
//! Windows 11's default-terminal setting: who draws a new console window.
use super::registry;
use windows::Win32::{Foundation::NTSTATUS, System::SystemInformation::OSVERSIONINFOW};

#[link(name = "ntdll", kind = "raw-dylib")]
extern "system" {
    /// The real OS version. `GetVersionExW` reports 6.2.9200 without a compatibility manifest.
    fn RtlGetVersion(info: *mut OSVERSIONINFOW) -> NTSTATUS;
}

/// Who draws a new console window: Windows 11's default-terminal setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleDelegation {
    /// A console program gets its own `conhost.exe` window (Windows 10, or Windows 11 set to
    /// Windows Console Host). HerdCtrl can match and place it.
    ConsoleHost,
    /// Windows 11 hands the window to the running Windows Terminal ("Let Windows decide" or
    /// Windows Terminal chosen). Not a descendant of the launcher: neither matched nor placed.
    WindowsTerminal,
}

/// `DelegationConsole` value of "Windows Console Host".
const CONSOLE_HOST_CLSID: &str = "{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}";
/// Below HKCU. `%%Startup` is the literal key name; never pass it through `format!`.
const STARTUP_KEY: &str = r"Console\%%Startup";
const FIRST_WINDOWS_11_BUILD: u32 = 22000;

/// Reads `HKCU\Console\%%Startup\DelegationConsole` and the OS build. Blocking (registry, one
/// ntdll call): worker threads only.
pub fn console_delegation() -> ConsoleDelegation {
    let value = registry::read_string(STARTUP_KEY, "DelegationConsole")
        .ok()
        .flatten();
    classify(value.as_deref(), is_windows_11())
}

/// Pure: Windows 10 never delegates; on Windows 11 only the console-host CLSID keeps conhost.
/// A missing value, a read error and the zero GUID all mean "Let Windows decide", which is
/// Windows Terminal.
fn classify(delegation_console: Option<&str>, windows_11: bool) -> ConsoleDelegation {
    match delegation_console {
        _ if !windows_11 => ConsoleDelegation::ConsoleHost,
        Some(clsid) if clsid.trim().eq_ignore_ascii_case(CONSOLE_HOST_CLSID) => {
            ConsoleDelegation::ConsoleHost
        }
        _ => ConsoleDelegation::WindowsTerminal,
    }
}

/// The OS build number, `None` if `RtlGetVersion` fails.
fn windows_build() -> Option<u32> {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid, writable OSVERSIONINFOW with its size set, as the API requires.
    let status = unsafe { RtlGetVersion(&mut info) };
    status.is_ok().then_some(info.dwBuildNumber)
}

/// Pure: build 22000 and later is Windows 11. An unknown build counts as Windows 11, so the
/// hint errs on the side of warning and the launcher on the side of starting nothing.
fn is_windows_11_build(build: Option<u32>) -> bool {
    build.is_none_or(|build| build >= FIRST_WINDOWS_11_BUILD)
}

fn is_windows_11() -> bool {
    is_windows_11_build(windows_build())
}
```

Sichtbarkeit: nur `ConsoleDelegation` und `console_delegation` sind `pub`; alles andere privat. Formatierung: so, wie `cargo fmt` sie liefert.

Tests (`#[cfg(test)] mod tests` in `console.rs`):
- `classify`: Win10 (`false`) mit `None`, Console-Host-CLSID, WT-CLSID → `ConsoleHost`; Win11 mit `None`, `""`, Null-GUID `{00000000-0000-0000-0000-000000000000}`, WT-CLSID `{2EACA947-7F5F-4CFA-BA87-8F7FBEEFBE69}` → `WindowsTerminal`; Win11 mit `"{b23d10c0-e52e-411e-9d5b-c09fdf709c7d}"` und `"  {B23D10C0-E52E-411E-9D5B-C09FDF709C7D}\n"` → `ConsoleHost`.
- `is_windows_11_build`: `None` → `true`, `Some(19045)` → `false`, `Some(21999)` → `false`, `Some(22000)` → `true`, `Some(26100)` → `true`.
- `windows_build()` → `is_some_and(|build| build > 0)` (liest nur; **keine** Annahme über den Build des Rechners, K7).
- `STARTUP_KEY == "Console\\%%Startup"`.
- `console_delegation()` wird **nicht** getestet (hängt an der Einstellung des Rechners).

### 3.5 `src/core/applications/windows.rs` (T4)

Import: `use crate::os::windows::console::{self, ConsoleDelegation};`

Neue und geänderte Elemente (alle privat bis auf die bestehenden `pub fn`):

```rust
/// Windows Terminal itself: always hosted by its one process, whatever the setting.
const WINDOWS_TERMINAL: [&str; 2] = ["wt.exe", "windowsterminal.exe"];
/// Shells whose console window Windows 11 hands to the running Windows Terminal.
const DELEGATED_SHELLS: [&str; 3] = ["cmd.exe", "powershell.exe", "pwsh.exe"];
const CONSOLE_HOST_ID: &str = "console-host";
const CONSOLE_HOST_DESCRIPTION: &str = "Classic console window that HerdCtrl can place";

/// Whether a window of `file_name` (lower case) would belong to Windows Terminal. Pure.
fn opens_in_windows_terminal(file_name: &str, delegation: ConsoleDelegation) -> bool {
    WINDOWS_TERMINAL.contains(&file_name)
        || (delegation == ConsoleDelegation::WindowsTerminal
            && DELEGATED_SHELLS.contains(&file_name))
}

pub fn discover_with(packaged: bool) -> Vec<InstalledApp>;          // Signatur unverändert
fn discover_in(roots: &[PathBuf], delegation: ConsoleDelegation) -> Vec<InstalledApp>;
fn prepare(link: &Path, id: String, delegation: ConsoleDelegation) -> Option<InstalledApp>;
fn synthetic(id: &str, name: &str, program: PathBuf, exec: &[&str],
             opens_in_windows_terminal: bool) -> InstalledApp;
/// The listed Console Host: `conhost.exe` without arguments (R6), its shell icon.
fn console_host_app(conhost: PathBuf) -> InstalledApp;
/// Appends Console Host unless `conhost` is `None` or an entry already has its id.
fn list_console_host(apps: &mut Vec<InstalledApp>, conhost: Option<PathBuf>);
/// The last resort: `%ComSpec%` with `/C`, flagged like a shortcut to the same program.
fn command_prompt(comspec: PathBuf, delegation: ConsoleDelegation) -> InstalledApp;
pub fn default_terminal(apps: &[InstalledApp]) -> Result<InstalledApp, String>; // Signatur unverändert
```

Bindende Bodies (Kern):

```rust
pub fn discover_with(packaged: bool) -> Vec<InstalledApp> {
    // … `programs` und `roots` unverändert …
    let delegation = console::console_delegation();
    let mut apps = discover_in(&roots, delegation);
    if packaged {
        apps.extend(apps_folder::discover());
    }
    list_console_host(&mut apps, console_host(std::env::var_os("WINDIR")));
    sort(&mut apps);
    apps
}
```

- `discover_in`: reicht `delegation` an `prepare(&link, id, delegation)` weiter, sonst unverändert (sortiert weiter selbst).
- `prepare`: `opens_in_windows_terminal: opens_in_windows_terminal(&file_name, delegation),` (`file_name` ist dort schon klein geschrieben, `windows.rs:177`).
- `synthetic`: neues Feld = Parameter; `icon: None` und `description: String::new()` bleiben.
- `console_host_app`:
  ```rust
  fn console_host_app(conhost: PathBuf) -> InstalledApp {
      let icon = Some(IconSource::Shell(conhost.to_string_lossy().into_owned()));
      InstalledApp {
          description: CONSOLE_HOST_DESCRIPTION.into(),
          icon,
          ..synthetic(CONSOLE_HOST_ID, "Console Host", conhost, &[], false)
      }
  }
  ```
  Ergebnis: `argv == [<conhost>]`, `is_terminal == true`, `terminal_exec == Some(vec![])`, `start == Start::Spawn`, `new_window_argv == None`, Flag `false`.
- `list_console_host`: `if let Some(conhost) = conhost { if !apps.iter().any(|app| app.application.id == CONSOLE_HOST_ID) { apps.push(console_host_app(conhost)); } }`
- `command_prompt`: Dateiname klein aus `comspec.file_name()` (leer, wenn keiner), dann `synthetic("command-prompt", "Command Prompt", comspec, &["/C"], opens_in_windows_terminal(&file_name, delegation))`.
- `default_terminal`: `choose_terminal` wie bisher; dann `if let Some(conhost) = console_host(…) { return Ok(console_host_app(conhost)); }` (statt `synthetic(…)`); `comspec` wie bisher; am Ende `Ok(command_prompt(comspec, console::console_delegation()))`. Die Delegation wird **nur** in diesem letzten Zweig gelesen (R11).
- `TERMINALS`, `known_exec_arg`, `choose_terminal`, `console_host`, `apps_folder.rs` unverändert.

Bestehende Tests anpassen (T4):
- `discover_in(…)`-Aufrufe in `links_are_read_filtered_and_masked_by_the_user_entry` (`:461`), `shells_are_terminals_and_default_terminal_always_answers` (`:480`), `links_carry_their_shell_icon` (`:567`): zweites Argument `ConsoleDelegation::ConsoleHost`.
- `menu_with(tag, names)` → `menu_with(tag: &str, names: &[&str], delegation: ConsoleDelegation)`; die zwei Aufrufer (`:514`, `:524`) mit `ConsoleDelegation::ConsoleHost`.
- `console_host_gets_the_shell_line_directly` (`:546`): `synthetic(…, &[], false)`; Assertion `icon == None` bleibt (gilt für `synthetic`).
- `shells_are_terminals_and_default_terminal_always_answers`: zusätzlich `assert!(!apps[0].opens_in_windows_terminal)` (Delegation `ConsoleHost`) und `assert!(!terminal.opens_in_windows_terminal)`; die übrigen Assertions (`id == "console-host"`, `terminal_exec == Some(vec![])`, `argv[0]` endet auf `conhost.exe`) gelten weiter.

Neue Tests (T4):
- `opens_in_windows_terminal`-Tabelle: `wt.exe`, `windowsterminal.exe` in beiden Delegationen `true`; `cmd.exe`, `powershell.exe`, `pwsh.exe` nur bei `WindowsTerminal`; `alacritty.exe`, `conhost.exe`, `notepad.exe` in beiden `false`.
- `delegated_shells_are_flagged_in_the_start_menu`: `ComGuard`, `menu_with("delegated", &["cmd.exe", "alacritty.exe", "wt.exe"], ConsoleDelegation::WindowsTerminal)` → Flag an `cmd.exe` und `wt.exe`, nicht an `alacritty.exe`; derselbe Aufbau mit `ConsoleHost` → nur `wt.exe`. Zuordnung über `argv[0]`-Dateiname, nicht über die Reihenfolge.
- `console_host_is_listed_once`: `list_console_host(&mut apps, None)` hängt nichts an; mit `Some(PathBuf::from(r"C:\Windows\System32\conhost.exe"))` genau ein Eintrag mit `id == "console-host"`, `name == "Console Host"`, `description == "Classic console window that HerdCtrl can place"`, `is_terminal`, `terminal_exec == Some(vec![])`, `argv == [r"C:\Windows\System32\conhost.exe"]`, `icon == Some(IconSource::Shell(r"C:\Windows\System32\conhost.exe".into()))`, Flag `false`; zweiter Aufruf hängt nichts mehr an. Kein Startmenü, keine Registry.
- `command_prompt_is_flagged_only_when_delegated`: `command_prompt(PathBuf::from(r"C:\Windows\System32\cmd.exe"), WindowsTerminal)` → Flag `true`, `id == "command-prompt"`, `terminal_exec == Some(vec!["/C".into()])`; mit `ConsoleHost` → `false`.

### 3.6 `src/ui/zone_editor.rs` (T3)

```rust
/// Shown under the application when its window would open in Windows Terminal.
const WINDOWS_TERMINAL_HINT: &str = "Opens in Windows Terminal, which HerdCtrl cannot place. Choose Console Host, or set Terminal to Windows Console Host under For developers in Windows Settings.";
```

In `edit`, neben `is_terminal` (`:61`):

```rust
    let opens_in_windows_terminal = installed.is_some_and(|app| app.opens_in_windows_terminal);
```

Im `Frame` der Anwendung, **nach** `if missing { … }` (`:150-152`), noch innerhalb der Closure:

```rust
            if opens_in_windows_terminal {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = tokens::SPACE[3];
                    Icon::Warning.ui(ui, 14.0, p.text_muted);
                    ui.add(
                        egui::Label::new(
                            theme::text(Role::Body, WINDOWS_TERMINAL_HINT).color(p.text_muted),
                        )
                        .wrap(),
                    );
                });
            }
```

`.wrap()` ist Pflicht (K11). Meta-Zeile, Rahmenfarbe (`border_subtle`), „Program in terminal“ bleiben unverändert. `missing` und der Hinweis schließen sich aus (`installed` ist bei `missing` `None`).

kittest (T3):
- `an_app_hosted_by_windows_terminal_shows_the_hint`: `let mut shell = installed("pwsh", true); shell.opens_in_windows_terminal = true;` → `query_by_label(WINDOWS_TERMINAL_HINT).is_some()`, `query_by_label("A text editor").is_some()`, `query_by_label("PROGRAM IN TERMINAL").is_some()`.
- Im selben Test oder eigenem: `installed("term", true)` ohne Flag → `query_by_label(WINDOWS_TERMINAL_HINT).is_none()`.

### 3.7 `src/ui/app_picker.rs` (T3)

```rust
/// Replaces the description of an app whose window would open in Windows Terminal.
const WINDOWS_TERMINAL_NOTE: &str = "Opens in Windows Terminal · cannot be placed";

/// The row's second line and whether it carries the warning icon. Pure.
fn row_detail(app: &InstalledApp) -> Option<(&str, bool)> {
    if app.opens_in_windows_terminal {
        Some((WINDOWS_TERMINAL_NOTE, true))
    } else if !app.description.is_empty() {
        Some((app.description.as_str(), false))
    } else {
        None
    }
}
```

In `row`: `let detail = row_detail(app);` — `name_y` hängt an `detail.is_none()` statt an `app.description.is_empty()` (sonst steht der Name bei einer markierten App ohne Beschreibung mittig über der Notiz, K9). Zweite Zeile: Galley wie bisher (`Role::Body`, `p.text_muted`, `truncate_at_width`) an `y = rect.top() + 24.0`. Mit Icon: `Icon::Warning.paint(&clip, Rect::from_min_size(pos2(x0, rect.top() + 24.0 + (galley.size().y - 14.0).max(0.0) / 2.0), Vec2::splat(14.0)), p.text_muted)` mit `x0 = tile.right() + 12.0`, Text ab `x0 + 20.0`, Breite `(width - 20.0).max(10.0)`. Ohne Icon: Position und Breite exakt wie heute (bytegleiche Snapshots, K10). Der Tag „Terminal“ bleibt.

Test (T3): `row_detail` — markiert mit Beschreibung → `Some((WINDOWS_TERMINAL_NOTE, true))`; nur Beschreibung → `Some(("Open a terminal", false))`; leer → `None`.

### 3.8 `src/ui/dashboard/snapshots.rs` (T5)

`app()` und `dashboard()`/`config()` **nicht** ändern (außer Stelle 14 aus Welle 1). Neu:

```rust
/// Zone 2 uses Windows PowerShell, whose window Windows 11 hands to Windows Terminal.
fn delegation(d: &mut Dashboard) {
    let mut shell = app("windows-powershell", "Windows PowerShell", "", true);
    shell.opens_in_windows_terminal = true;
    d.applications.push(shell);
    d.config.views[0].zones[1].application = Some(Application {
        id: "windows-powershell".into(),
        name: "Windows PowerShell".into(),
    });
}

fn delegation_picker(d: &mut Dashboard) {
    delegation(d);
    picker(d);
}
```

In `render_ui_snapshots` am Ende der Schleife: `render(&format!("delegation-inspector-{suffix}"), theme, delegation);` und `render(&format!("delegation-picker-{suffix}"), theme, delegation_picker);`. `render_docs_screenshots` bleibt unverändert und wird **nicht** ausgeführt.

## 4. Blocker (mit Fix)

**B1 — Welle 1 baut nicht (Plan).** T2 fügt das Feld in Welle 1 ein, aber `windows.rs:189`, `:283` (T4, Welle 2), `apps_folder.rs:108` (im Plan niemandem zugeordnet), `snapshots.rs:44` (T5, Welle 2) sowie `zone_editor.rs:346`/`app_picker.rs:335` (T3, parallel) fehlen dann → `cargo test`/`clippy` auf Windows rot nach Welle 1. **Fix:** T2 setzt in Welle 1 **alle 14** Literale (3.2), einschließlich der Test-Fixtures in `zone_editor.rs` und `app_picker.rs`; T3 läuft deshalb in Welle 2. Wellentabelle §7.

**B2 — `console.rs` allein in Welle 1 bricht Clippy.** HerdCtrl ist ein Binary-Crate (`src/main.rs`, kein `lib.rs`); `console_delegation`, `classify`, `ConsoleDelegation` hätten in Welle 1 keinen Aufrufer → `dead_code` → `-D warnings` rot. **Fix:** T1 geht in T4 auf (eine Aufgabe: `console.rs`, `os/windows/mod.rs`, `applications/windows.rs`), Welle 2. Kein `#[allow(dead_code)]`.

**B3 — `RtlGetVersion` ist mit den aktiven Features nicht erreichbar.** Die Spec nennt `RtlGetVersion` und verbietet zugleich neue Features; der Crate-Wrapper braucht `Wdk_System_SystemServices` (§1). `GetVersionExW` liefert ohne Manifest 6.2.9200 (gemessen) und ist unbrauchbar. **Fix:** eigener `#[link(name = "ntdll", kind = "raw-dylib")] extern "system"`-Block mit den Typen aus `Win32_Foundation`/`Win32_System_SystemInformation` (3.4); im Scratchpad gegen exakt die Feature-Liste kompiliert, Clippy sauber, Ergebnis 26100 (R7).

**B4 — Der Fallback „Command Prompt“ ist nicht testbar und hat keine Delegation.** `default_terminal(apps)` bekommt keine Delegation, und der Fallback ist auf jedem Rechner mit `conhost.exe` unerreichbar; die Spec-Erweiterung von `shells_are_terminals_and_default_terminal_always_answers` kann ihn also nie prüfen. **Fix:** reine `command_prompt(comspec, delegation)` mit eigenem Test; `default_terminal` liest die Delegation nur in diesem Zweig (3.5, R11). Signatur von `default_terminal` bleibt (Linux-Parität, `pub use platform::{default_terminal, discover}`).

## 5. Korrekturen

- **K1** `opens_in_windows_terminal` erwartet den klein geschriebenen Dateinamen; Konstanten `WINDOWS_TERMINAL`/`DELEGATED_SHELLS` wie 3.5. `windowsterminal.exe` ist nicht in `TERMINALS`; ein Link darauf ist also keine Terminal-App, wird aber markiert und abgelehnt — gewollt.
- **K2** `discover_with` sortiert heute nur im `packaged`-Zweig. Console Host wird in **beiden** Zweigen angehängt und danach einmal sortiert (3.5).
- **K3** Kein Doppeleintrag: `list_console_host` prüft die Id `console-host` (ein Link `Console-Host.lnk` im Startmenü-Wurzelordner hätte dieselbe Id).
- **K4** `default_terminal` liefert `console_host_app(conhost)` statt `synthetic(…)`: ein Konstruktor, gleiche Id, Beschreibung und Icon wie im Picker. `select_app` (`launcher.rs:347-367`) findet den gelisteten Eintrag über die Id.
- **K5** Beschreibung von Console Host: „Classic console window that HerdCtrl can place“ statt „Classic console window, HerdCtrl's default terminal“ — Standard ist conhost nur, wenn kein Alacritty/WezTerm/mintty/ConEmu installiert ist (`choose_terminal`), die Spec-Fassung wäre sonst falsch.
- **K6** Einstellungspfad versionsneutral. Die Seite *For developers* liegt je nach Windows-11-Version unter *Privacy & security* oder unter *System*; der Rechner des Benutzers hat Build 26100. Wörtliche Texte: Inspector 3.6, Launcher 3.3, Picker 3.7 (unverändert). Damit entfällt auch `→` in UI-Texten; `·` ist durch den Font-Test gedeckt (`theme.rs:1213`).
- **K7** Kein Test, der `is_windows_11() == true` auf dem Build-Rechner verlangt (CI-Runner und Server-Builds sind keine Windows-11-Clients). Stattdessen `is_windows_11_build`-Tabelle und `windows_build().is_some_and(|b| b > 0)`.
- **K8** Bestehende Tests in `windows.rs` mit `ConsoleDelegation::ConsoleHost` und `synthetic(…, false)` wie 3.5 — dann bleiben ihre Erwartungen unverändert und sie hängen nicht an der Registry des Rechners.
- **K9** Picker: `name_y` richtet sich nach `row_detail`, sonst überdeckt der mittig gesetzte Name die Notiz bei markierten Apps ohne Beschreibung (die Startmenü-Links von PowerShell haben oft eine, `cmd` nicht immer).
- **K10** Snapshots: die markierte App nur in `delegation()`, nicht in `dashboard()`; sonst ändert sich `screenshot-app-picker` der Galerie (Spec P7 „Galerie bleibt unverändert“). Vor/nach Welle 2 und 3 `edit-{dark,light}.png` und `picker-{dark,light}.png` aus `target/ui-snapshots` per Bytevergleich prüfen; Abweichung = Regression.
- **K11** Inspector-Hinweis mit `Label::wrap()` in `horizontal_top`. Das Muster aus `workspace.rs:185-203` (`ui.label` in `ui.horizontal`) bricht **nicht** um (§1) und liefe in der 300-px-Spalte über den Rand.
- **K12** Doku (T6), beide Handbücher gleich:
  - `docs/manual.md:219,225` / `docs/handbuch.md:229,235`: Editor markiert betroffene Apps (Inspector-Hinweis, Picker-Zeile), Zone scheitert sofort mit *Nothing was started*, **Console Host** wählbar (nur Windows), Einstellungsort „*For developers* in Windows Settings (under *System*, on older versions under *Privacy & security*)“; die bestehenden Pfade mit `›` dort ebenso anpassen.
  - `manual.md:235` / `handbuch.md:245` (Fehlersuche): neue Meldung *Windows Terminal would host this window …*; die 5-s-Meldung bleibt für die Restfälle (Kopie einer Shell unter anderem Namen, Custom command `powershell`, PowerShell aus dem Store, R8).
  - `manual.md:362` / Gegenstück im Handbuch (Abschnitt Anwendungsauswahl): Console Host in der Liste (Windows), Hinweiszeile.
  - `manual.md:614` / `handbuch.md:624` (Grenzen): „werden vor dem Start abgelehnt“.
  - `CHANGELOG.md`/`CHANGELOG.en.md` unter *Unveröffentlicht › Windows*: ein Eintrag *Neu*/*New*; Zeile `:36`/`:35` kürzen, nicht doppeln.
  - `README.md:52` (nicht `:53`): Satz ergänzen „Console zones use a classic console window, and the editor says when a chosen shell would open in Windows Terminal instead.“
  - `PRD.md:89` §4.8, nach „… cannot be matched safely.“ wörtlich: „Command Prompt and PowerShell stay listed. When the Windows 11 default terminal hands their console window to Windows Terminal, the editor marks them, and a zone using them or Windows Terminal itself fails before anything starts. The classic console (`conhost.exe`) is listed as **Console Host** (user-approved extension, 2026-12-15).“
  - `VALIDATION.md`: Datum, Build 26100 (`RtlGetVersion`), `GetVersionExW` 6.2.9200, `HKCU\Console\%%Startup` fehlt (nur lesend) → `WindowsTerminal`; Testzahlen; Hinweis, dass die `wt.exe`-Variante der `-TerminalProbe` jetzt kein Fenster mehr öffnet (abgelehnt, reine Messung, keine Abnahme); „Console Host ohne Programm: nicht gemessen“ bis zur Freigabe (R6).
- **K13** Nach **jeder** Welle zusätzlich `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (auf diesem Rechner installiert und grün); die Linux-Literale 2, 3, 10, 11 werden sonst nicht kompiliert.
- **K14** Keine Änderung an `scripts/check-windows.ps1` (Spec „Nicht jetzt“); die Abnahmevariante `default` nutzt `default_terminal` → conhost → nicht markiert, bleibt grün.

## 6. Rulings (bindend)

- **R6 Console Host ohne Programm startet `conhost.exe` ohne Argumente, nicht `conhost.exe %ComSpec%`.** Begründung: `argv` ist die Basis von `command()` **und** `terminal_command()` (`applications.rs:67-105`); ein zweites Element `%ComSpec%` würde jede Zone mit *Program in terminal* zu `conhost cmd.exe cmd.exe /D /S /C "…"` machen. Ohne Client-Befehlszeile startet conhost seinen eingebauten Standard `%WINDIR%\system32\cmd.exe` (String in der Binärdatei, §1); der Startweg ist derselbe wie beim gemessenen Fall mit Befehlszeile (`spawn_console`, `CreateProcessW` ohne `STARTF_USESTDHANDLES`, `src/os/windows/process.rs:338-389`), also ein `ConsoleWindowClass`-Fenster, Besitzer `cmd.exe` als Kind von conhost, Nachfahre des Launchers → starke Zuordnung über `own_processes` (`launcher.rs:428-434` `own_processes`, `:599-621` `pick`), Platzierung wie gemessen. Der Weg „Run in terminal ohne Befehl“ nutzt heute schon genau dieses `argv`. Kosten, falls falsch: eine Zone mit Console Host ohne Programm scheitert sichtbar nach 5 s (kein Sicherheitsproblem). Messung nur mit Freigabe des Benutzers (öffnet ein Fenster); bis dahin in `VALIDATION.md` „nicht gemessen“.
- **R7 `raw-dylib`-Extern statt `GetProcAddress` + `transmute`.** Kein Funktionszeiger-Cast, keine Laufzeitsuche, Typen aus aktiven Features, keine neue Crate/Feature; beides gemessen gleichwertig (26100).
- **R8 PowerShell aus dem Microsoft Store (paketiert, Apps-Ordner) wird nicht markiert.** Die Delegation greift dort auch, aber `apps_folder.rs` kennt keinen Exe-Namen; Erweiterung nicht jetzt. Kosten: diese Zone scheitert weiter nach 5 s; im Handbuch unter Fehlersuche genannt (K12).
- **R9 Der markierte Fallback „Command Prompt“ nennt Console Host, obwohl er nur ohne `conhost.exe` entsteht.** Hinnehmen (praktisch nie: conhost ist Teil jedes Windows 10/11); kein eigener Text.
- **R10 Wellen neu (B1, B2).** T1 und T4 werden ein Task; T3 rückt in Welle 2, T5 in Welle 3. Jeder Task kompiliert allein gegen den Stand der vorherigen Welle.
- **R11 `default_terminal` liest die Delegation selbst, nur im letzten Zweig.** Kein neuer Parameter, keine Linux-Änderung; einzige Windows-Aufrufer laufen auf dem Launch-Worker (`launcher.rs:363`).
- **R12 Versionsneutraler Einstellungstext (K6).** Gilt für UI-Texte; die Handbücher nennen beide Orte.

Spec-Rulings R1, R2, R3, R5 bleiben; R4 wird durch K6/3.3/3.6 ersetzt (Picker-Text unverändert).

## 7. Wellen und Tasks (ersetzt die Plan-Tabelle)

| Welle | Task | Dateien (exklusiv in dieser Welle) | Inhalt | Prüfung am Wellenende |
|---|---|---|---|---|
| 1 | **T2** | `src/core/applications.rs`, `src/core/applications/linux.rs`, `src/core/applications/windows.rs` (nur die zwei Literale `:189`, `:283`: `opens_in_windows_terminal: false`), `src/core/applications/windows/apps_folder.rs`, `src/core/icons.rs`, `src/core/launcher.rs`, `src/core/launcher/matching.rs`, `src/core/launcher/linux_matching_tests.rs`, `src/ui/zone_editor.rs` (nur Fixture `:346`), `src/ui/app_picker.rs` (nur Fixture `:335`), `src/ui/dashboard/snapshots.rs` (nur `app()` `:44`) | Feld (3.1), 14 Literale (3.2), `windows_terminal_block` + Vorprüfung + Test (3.3) | fmt; clippy Windows und Linux-Target; `cargo test --locked` (≥ 336 bestanden) |
| 2 | **T4** (= T1 + T4) | `src/os/windows/console.rs` (neu), `src/os/windows/mod.rs`, `src/core/applications/windows.rs` | 3.4 und 3.5 mit allen Tests | wie oben |
| 2 | **T3** | `src/ui/zone_editor.rs`, `src/ui/app_picker.rs` | 3.6 und 3.7 mit kittest/Tabellentest | wie oben; zusätzlich `render_ui_snapshots` und Bytevergleich `edit-*`/`picker-*` gegen den Stand nach Welle 1 (K10) |
| 3 | **T5** | `src/ui/dashboard/snapshots.rs` | 3.8; rendern, `delegation-inspector-*` und `delegation-picker-*` in beiden Themes ansehen; Hinweis umbricht im Inspector, Notiz mit Icon im Picker, Name nicht verdeckt | wie oben |
| 3 | **T6** (Orchestrator) | `docs/manual.md`, `docs/handbuch.md`, `CHANGELOG.md`, `CHANGELOG.en.md`, `README.md`, `PRD.md`, `VALIDATION.md` | K12 | — |

Abhängigkeiten: T3 und T4 brauchen nur das Feld aus Welle 1, nicht einander. T5 braucht T3 (sichtbares Ergebnis). Kein Task der Welle 2/3 berührt eine Datei eines anderen Tasks derselben Welle.

## 8. Spec-Abdeckung

| Pflichtpunkt | Abgedeckt durch | Anmerkung |
|---|---|---|
| P1 Erkennung | 3.4, B3, K7, R7 | — |
| P2 Datenmodell | 3.1, 3.2, B1 | Feld am Ende statt „hinter `is_terminal`“ (Konvention der Vorgänger-Validierungen) |
| P3 Discovery | 3.5, B4, K1, K2 | — |
| P4 Console Host | 3.5, K3–K5, R6 | offene Frage der Spec entschieden (R6) |
| P5 Launcher | 3.3 | Retry über denselben Weg (§1) |
| P6 UI | 3.6, 3.7, K9, K11 | — |
| P7 Tests/Snapshots | 3.3–3.8, K10 | Galerie unverändert |
| S5 Doku | K12 | — |
