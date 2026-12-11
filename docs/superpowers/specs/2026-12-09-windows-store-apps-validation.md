# Store-Apps unter Windows — Validierung

Stand 2026-12-09, Branch `feature/windows-store-apps` (HEAD `530df66`). Prüf-Agent (Opus). Geprüft: `docs/superpowers/specs/2026-12-09-windows-store-apps-design.md` (Spec), `docs/superpowers/plans/2026-12-09-windows-store-apps.md` (Plan), `.superpowers/sdd/windows-store-apps-research.md` (Recherche), `AGENTS.md`, `PRD.md`, `CLAUDE.md` und der Code (`src/core/applications.rs`, `src/core/applications/{windows,linux}.rs`, `src/core/launcher.rs`, `src/core/launcher/{matching,linux_matching_tests}.rs`, `src/os/process.rs`, `src/os/linux.rs`, `src/os/windows/{mod,process,desktop}.rs`, `src/ui/{zone_editor,app_picker}.rs`, `src/ui/dashboard/{snapshots,dialogs}.rs`, `Cargo.toml`).

**Urteil: ready after corrections** — 5 Blocker (B1–B5, alle mit Fix), 16 Korrekturen (K1–K16), 0 offene Fragen. **Dieser Anhang ist bindend und geht Spec, Plan und Recherche vor.**

Ausgangslage: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (Windows) und `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` sind grün; `cargo test --locked`: 307 bestanden, 10 ignoriert. Das Linux-Target ist auf diesem Rechner installiert, die Linux-Prüfung ist also nach jeder Welle möglich und Pflicht (K14).

## 1. Belege (nicht geraten)

Alle windows-Crate-Namen wurden in `~/.cargo/registry/src/*/windows-0.58.0/` nachgesehen **und** in einer Wegwerf-Crate im Scratchpad gegen `windows = "=0.58.0"` mit genau den Features aus K-Cargo kompiliert (fehlerfrei, ohne Warnung). Laufzeitbefunde stammen aus reinen Lesezugriffen; es wurde nichts gestartet, kein Fenster geöffnet oder bewegt.

| Element | Fundstelle (windows 0.58.0) | Feature-Gate |
|---|---|---|
| `SHGetKnownFolderItem<P0: Param<HANDLE>, T: Interface>(rfid: *const GUID, flags: KNOWN_FOLDER_FLAG, htoken: P0) -> Result<T>` | `UI/Shell/mod.rs:3427` | `Win32_UI_Shell` (aktiv) |
| `FOLDERID_AppsFolder` = `1e87508d-89c2-42f0-8a7e-645a0f50ca58`, `KF_FLAG_DEFAULT` = `KNOWN_FOLDER_FLAG(0)` | `:25633`, `:26173` | `Win32_UI_Shell` |
| `IShellItem::BindToHandler<P0: Param<IBindCtx>, T>(pbc, bhid: *const GUID) -> Result<T>` | `:18590` | `Win32_System_Com` (aktiv) |
| `BHID_EnumItems` = `94f60519-2850-4924-aa5a-d15e84868039` | `:24716` | `Win32_UI_Shell` |
| `IEnumShellItems::Next(&self, rgelt: &mut [Option<IShellItem>], pceltfetched: Option<*mut u32>) -> Result<()>` | `:10524` | `Win32_UI_Shell` |
| `IShellItem::GetDisplayName(&self, SIGDN) -> Result<PWSTR>`, `SIGDN_NORMALDISPLAY` = `SIGDN(0)` | `:18602`, `:27275` | `Win32_UI_Shell` |
| `IShellItem2::GetString(&self, key: *const PROPERTYKEY) -> Result<PWSTR>` | `:18704` | **`Win32_UI_Shell_PropertiesSystem`** (neu) |
| `PROPERTYKEY { pub fmtid: GUID, pub pid: u32 }` | `UI/Shell/PropertiesSystem/mod.rs:2428` | `Win32_UI_Shell_PropertiesSystem` |
| `IApplicationActivationManager::ActivateApplication<P0, P1: Param<PCWSTR>>(&self, aumid, arguments, ACTIVATEOPTIONS) -> Result<u32>` | `UI/Shell/mod.rs:6720` | `Win32_UI_Shell` |
| CLSID `ApplicationActivationManager` = `45ba127d-10a8-46ea-8ab7-56ea9078943c`; `AO_NOERRORUI` = `ACTIVATEOPTIONS(2)` | `:33789`, `:24544` | `Win32_UI_Shell` |
| `CoCreateInstance`, `CLSCTX_LOCAL_SERVER` = `CLSCTX(4)`, `CoTaskMemFree(Option<*const c_void>)` | `System/Com/mod.rs:105`, `:4877`, `:543` | `Win32_System_Com` |
| `GetApplicationUserModelId<P0: Param<HANDLE>>(hprocess, len: *mut u32, PWSTR) -> WIN32_ERROR` | `Storage/Packaging/Appx/mod.rs:145` | **`Win32_Storage_Packaging_Appx`** (neu) |
| `GetCurrentApplicationUserModelId(len: *mut u32, PWSTR) -> WIN32_ERROR`; `APPLICATION_USER_MODEL_ID_MAX_LENGTH: u32 = 130` | `:161`, `:3267` | `Win32_Storage_Packaging_Appx` |
| `ERROR_SUCCESS`, `APPMODEL_ERROR_NO_APPLICATION` = 15703 | `Foundation/mod.rs:4036`, `:169` | `Win32_Foundation` |
| `PROCESS_SYNCHRONIZE: PROCESS_ACCESS_RIGHTS` = `0x0010_0000`; `BitOr` für `PROCESS_ACCESS_RIGHTS` | `System/Threading/mod.rs:2698`, `:3068` | `Win32_System_Threading` (aktiv) |

- `PKEY_AppUserModel_ID` steht in der Crate nur unter `Win32_Storage_EnhancedStorage` (`EnhancedStorage/mod.rs:559`, `pid: 5`). `PKEY_AppUserModel_PackageFullName` steht weder in der Crate noch im SDK (`Windows Kits/10/Include/10.0.22621.0`, kein Treffer). Die `pid` wurde zur Laufzeit mit `PSGetPropertyKeyFromName("System.AppUserModel.PackageFullName")` aufgelöst: `fmtid 9f4c2855-9f79-4b39-a8d0-e1d42de1d5f3`, **`pid 21`** (zum Vergleich `System.AppUserModel.ID` → `pid 5`, `PackageFamilyName` → `pid 17`). Damit ist der Wert belegt, nicht geraten.
- Die Features `Win32_UI_Shell_PropertiesSystem = ["Win32_UI_Shell"]` und `Win32_Storage_Packaging_Appx = ["Win32_Storage_Packaging"]` (`windows-0.58.0/Cargo.toml:731`, `:579`) ziehen keine Crate nach; `Cargo.lock` bleibt unverändert.
- Messung der Enumeration (native Rust-Implementierung nach §3.4, Release-Build, Scratch-Crate, dieser Rechner, Windows 11 26100, 2026-12-09, drei Läufe): **229 Einträge, 24 paketiert, 454 / 370 / 378 ms**. Das liegt über der 300-ms-Schwelle aus P9; die Folge ist in K12 festgelegt (Gating jetzt, nicht später). PowerShell über IDispatch brauchte 756–922 ms (nur als Plausibilitätsprüfung).
- Eigener Prozess (Scratch-Binary, gestartet aus einer Git-Bash): `GetApplicationUserModelId` → keine AUMID.

## 2. PRD-Prüfung

| PRD | Betroffen | Prüfung / Abweichung |
|---|---|---|
| §4.8 Satz 2 „Microsoft Store (MSIX) apps are not listed yet“ | ja | Fällt; ausdrücklicher Auftrag des Benutzers vom 2026-12-09 (Spec R7). Neuer Wortlaut in K16. |
| §4.8 „process ID is verified before every move“ | ja | Bleibt erfüllt: `desktop.rs::verify` (`:158-164`) vor jedem `SetWindowPos`, unverändert. B4 schließt eine neue Lücke bei der Auswahl. |
| §4.8 „windows are listed by process ID“ | ja | Unverändert; UWP-Rahmen über `effective_pid` (`desktop.rs:99-128`) auf die CoreWindow-PID. |
| §4.5 Schritt 2 („`std::process::Command` … recording the PID“) | ja | Abweichung nur für paketierte Windows-Apps: Start über den Activation Manager, dessen PID die Wurzel ist. In §4.8 dokumentiert (K16), §4.5 bleibt als Linux-Pipeline. |
| §4.9 Abort („stops waiting … never ends processes“) | ja | Erfüllt: Aktivierung beendet nichts. Grenze: Ein laufender `ActivateApplication`-Aufruf lässt sich nicht unterbrechen; der Abbruch greift danach (`wait_for_window` prüft `cancel` vor dem ersten Poll). Im Handbuch nennen (K16). |
| §6 Reliability (5-s-Timeout) | ja | Die Frist beginnt wie heute nach dem Start (`launcher.rs:470-471`). Die Dauer des Aktivierungsaufrufs selbst ist nicht begrenzt; sie läuft auf dem Zonen-Worker, nie im UI-Thread. Akzeptierte, dokumentierte Abweichung. |
| §6 Startzeit/Speicher | nein | Discovery läuft auf Workern (`dashboard.rs:220-226`, `launcher.rs:120-128`). Der Launch-Pfad zahlt die ~0,4 s nur bei Zonen mit paketierter App (K12). |
| §5 Dateibaum | ja | `os/windows/`-Kommentar ergänzen (K16). |
| §4.3 `layouts.json` | ja | Unverändert kompatibel: `Application { id, name }`; AUMID-IDs enthalten `!`, Link-IDs nie (`windows.rs:86-89`). |

Abnahmekriterien dieses Features (Pipeline): Store-Apps erscheinen im Picker (Unit-Tests T3 + `#[ignore]`-Lesetest), Start über Aktivierung mit PID-Wurzel (T4-Tests), Wiederverwendung und Single-Instance über AUMID (T4-Matcher-Test), Inspector-Text (T1-Test), beide Handbücher, Changelogs, PRD (T7). Real-Desktop-Abnahme (`-StoreProbe`) nur durch den Benutzer (R6) — bis dahin gilt UWP-Platzierung als **unbestätigt**.

## 3. Vertrag (bindend)

Neue Felder kommen jeweils **ans Ende** der Struktur. Texte in Anführungszeichen sind wörtlich.

### 3.1 `src/core/applications.rs`

```rust
/// How a listed application starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// `argv` through `process::spawn` (every Linux app, Windows Start menu shortcuts).
    Spawn,
    /// A packaged Windows app, activated through the shell by its AppUserModelID; `argv` is empty.
    #[allow(dead_code)] // W1 only: T3 narrows this to `cfg_attr(not(windows), allow(dead_code))`.
    Activate(String),
}

pub struct InstalledApp {
    // … bestehende Felder unverändert …
    pub start: Start,
}

/// Applications a launch needs. `packaged`: also list packaged Windows apps (Apps folder,
/// about 0.4 s); Linux ignores it. Blocking: worker threads only.
pub fn discover_for_launch(packaged: bool) -> Vec<InstalledApp>;
// Windows: `platform::discover_with(packaged)`; Linux: `{ let _ = packaged; platform::discover() }`

/// Whether `id` names a packaged app: AppUserModelIDs contain `!`, link and desktop-entry ids never.
pub fn is_packaged_id(id: &str) -> bool; // id.contains('!')
```

`command_for` (privat, Signatur unverändert `fn command_for(&self, argv: &[String]) -> Command`) indiziert nicht mehr: Programm = `argv.first()` oder `""`, Argumente = Rest oder leer. Doc-Kommentar: „An empty `argv` (packaged apps) yields a command with an empty program that fails to spawn.“ Der Launcher ruft `command()`/`new_window_command()` für `Activate` nie auf (K3).

### 3.2 `src/core/applications/windows.rs` und `windows/apps_folder.rs`

```rust
// windows.rs
mod apps_folder;
/// Start menu shortcuts and packaged apps, sorted. Blocking (file system, COM): workers only.
pub fn discover() -> Vec<InstalledApp>;                       // = discover_with(true)
/// Like `discover`; `packaged == false` skips the Apps folder.
pub fn discover_with(packaged: bool) -> Vec<InstalledApp>;
fn sort(apps: &mut [InstalledApp]); // Schlüssel wie heute: (name.to_lowercase(), id.clone()); discover_in nutzt ihn auch

// windows/apps_folder.rs
//! Packaged (MSIX and Microsoft Store) apps from `shell:AppsFolder`.
use super::super::{Application, InstalledApp, Start};
use crate::os::windows::{process::is_aumid, ComGuard};

/// `System.AppUserModel.ID` (propkey.h).
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};
/// `System.AppUserModel.PackageFullName`; not in the SDK headers, value from `PSGetPropertyKeyFromName`.
const PKEY_APP_USER_MODEL_PACKAGE_FULL_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 21,
};

/// Packaged apps only; everything else comes from the Start menu. Empty when COM fails.
/// Blocking (COM): worker threads only.
pub(super) fn discover() -> Vec<InstalledApp>;
/// Whether an Apps folder entry is a packaged app: it has a package and a plain AUMID.
fn packaged(aumid: &str, package_full_name: &str) -> bool; // !package_full_name.is_empty() && is_aumid(aumid)
/// The picker entry of a packaged app.
fn app(aumid: String, name: String) -> InstalledApp;
/// The text of a shell-allocated string, which is freed.
unsafe fn take(text: PWSTR) -> String; // to_string().unwrap_or_default(), dann CoTaskMemFree(Some(text.0 as *const _))
```

`app(aumid, name)` liefert genau: `application: Application { id: aumid.clone(), name }`, `description: String::new()`, `argv: Vec::new()`, `directory: None`, `desktop_file: PathBuf::new()` (K9), `is_terminal: false` (K10), `terminal_exec: None`, `new_window_argv: None`, `start: Start::Activate(aumid)`.

`discover()` (kompiliert geprüft, §1): `let _com = ComGuard::new();` → `SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, HANDLE::default())` → `BindToHandler::<IEnumShellItems>(None, &BHID_EnumItems)` → Schleife mit `let mut batch: [Option<IShellItem>; 16] = Default::default(); let mut fetched = 0u32; let result = items.Next(&mut batch, Some(&mut fetched as *mut u32));`, Elemente `batch.iter_mut().take(fetched as usize).filter_map(Option::take)`, Abbruch bei `result.is_err() || fetched == 0` (S_FALSE zählt als `Ok`). Je Element: `cast::<IShellItem2>()`, zuerst `GetString(&PKEY_APP_USER_MODEL_PACKAGE_FULL_NAME)` und `GetString(&PKEY_APP_USER_MODEL_ID)` (Fehler = leerer Text), nur bei `packaged(..)` dann `GetDisplayName(SIGDN_NORMALDISPLAY)`; leerer Name → überspringen; doppelte AUMID (`HashSet`) → überspringen. Jeder `PWSTR` geht durch `take`. Fehler irgendwo → bisher Gesammeltes bzw. leere Liste, kein Panic, keine Meldung.

### 3.3 `src/os/process.rs`

```rust
pub struct Identity {
    // … bestehende Felder …
    /// AppUserModelID of a packaged process (Windows; `None` for unpackaged processes and on Linux).
    #[allow(dead_code)] // W1 only: T4 removes it.
    pub aumid: Option<String>,
}

pub enum Child {
    Std(std::process::Child),
    #[cfg(windows)]
    Handle(platform::ProcessHandle), // vorher Console(platform::ConsoleChild)
}

/// Starts the packaged app `aumid` through the shell's activation manager and returns the process
/// the shell reports (an already running app reports its existing process). Blocking (COM,
/// out-of-process call): worker threads only. Linux: always `ErrorKind::Unsupported`.
#[allow(dead_code)] // W1 only: T4 removes it.
pub fn activate(aumid: &str) -> std::io::Result<Child>;
// Windows: platform::activate(aumid).map(Child::Handle)
// Linux:   Err(io::Error::new(io::ErrorKind::Unsupported, "packaged apps start only on Windows"))
```

`spawn` liefert auf Windows `Child::Handle` statt `Child::Console`; sonst unverändert.

### 3.4 `src/os/windows/process.rs`

```rust
/// A started or activated process; the handle (if any) is closed on drop.
pub struct ProcessHandle { process: Option<isize>, pid: u32 } // vorher ConsoleChild { process: isize, pid }
impl ProcessHandle {
    pub fn id(&self) -> u32;
    /// Without a handle: Err(io::Error::other("no handle to the process")).
    pub fn wait(&mut self) -> io::Result<ExitStatus>;
}
impl Drop for ProcessHandle { /* CloseHandle nur bei Some */ }

pub fn spawn_console(command: &Command) -> io::Result<ProcessHandle>; // nur Typname geändert

/// `<package family>!<app id>`: both parts non-empty, one `!`, no `\`, `/`, `:`, NUL or whitespace.
pub(crate) fn is_aumid(text: &str) -> bool;

/// Activates `aumid` (see `os::process::activate`). Checks `is_aumid` before any COM call.
pub fn activate(aumid: &str) -> io::Result<ProcessHandle>;

/// `executable` and `aumid` from one `PROCESS_QUERY_LIMITED_INFORMATION` handle.
pub fn identity(pid: u32) -> Identity;
fn image_path(handle: HANDLE) -> Option<PathBuf>; // vorher image_path(pid)
fn aumid(handle: HANDLE) -> Option<String>;
```

`activate` im Detail (kompiliert geprüft):
1. `!is_aumid(aumid)` → `Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{aumid:?} is not an app user model ID")))` — **vor** `ComGuard` und COM.
2. `let _com = ComGuard::new();` `CoCreateInstance::<_, IApplicationActivationManager>(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)`; Fehler → `io::Error::other(format!("the Windows app activation service is unavailable: {error}"))`.
3. `ActivateApplication(PCWSTR(wide(aumid).as_ptr()), PCWSTR::null(), AO_NOERRORUI)` (der `wide`-Puffer lebt in einer Variablen bis nach dem Aufruf); Fehler → `io::Error::other(format!("Windows could not activate {aumid}: {error}"))`.
4. `pid == 0` → `io::Error::other(format!("Windows activated {aumid} but reported no process"))` (K5).
5. `OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()` → `process: Option<isize>` (K1); scheitert es, trotzdem `Ok(ProcessHandle { process: None, pid })`.

`aumid(handle)`: Puffer `[0u16; APPLICATION_USER_MODEL_ID_MAX_LENGTH as usize]`, `len = buffer.len() as u32`, `GetApplicationUserModelId(handle, &mut len, PWSTR(buffer.as_mut_ptr()))`; nur bei `ERROR_SUCCESS` Text bis zum ersten NUL, leerer Text → `None`; jeder andere Code (auch `APPMODEL_ERROR_NO_APPLICATION`) → `None`. `identity(pid)`: `OpenProcess` scheitert → `Identity::default()`; sonst `Identity { executable: image_path(handle), aumid: aumid(handle), ..Identity::default() }`, dann `CloseHandle`.

### 3.5 `src/os/linux.rs`

`identity` (`:212-224`) setzt zusätzlich `aumid: None`. Sonst keine Änderung.

### 3.6 `src/core/launcher/matching.rs`

```rust
pub(super) struct AppMatcher {
    executable: Option<PathBuf>,
    pub(super) desktop_file: Option<PathBuf>,
    /// Packaged apps: their AppUserModelID, which alone then decides ownership.
    aumid: Option<String>,
    is_terminal: bool,
    terminal_command: String,
}
// new(): aumid = match &app.start { Start::Activate(aumid) => Some(aumid.clone()), Start::Spawn => None }
// owns(): als erste Zeile
//   if let Some(expected) = &self.aumid {
//       return identity.aumid.as_deref().is_some_and(|actual| actual.eq_ignore_ascii_case(expected));
//   }
//   danach der bestehende Exe-/desktop_file-Vergleich unverändert.
```

Ein `Spawn`-Matcher ignoriert `identity.aumid` (keine Änderung seines Verhaltens).

### 3.7 `src/core/launcher.rs`

```rust
/// The AUMID to activate instead of spawning: a packaged app without a terminal program.
fn activation<'a>(app: Option<&'a applications::InstalledApp>, script: &str) -> Option<&'a str>;
// Some(aumid) genau für Some(Start::Activate(aumid)) && script.trim().is_empty()

/// Processes whose new windows belong to this zone. An activated root can be an app that ran long
/// before the launch, so only the process itself counts then, never programs it started earlier.
fn own_processes(root: u32, activated: bool, known: &mut HashSet<u32>);
// activated: known.insert(root); sonst process::descendants(root, known)

/// Timeout text for an app that is running but opened no second window.
fn single_instance_message(name: &str) -> String;
```

Wörtlicher Text von `single_instance_message`: `"{name} is already running and offers no way to open a second window, so none opened. Open another window manually, then launch the workspace again."` (ersetzt `launcher.rs:534`, gilt für Linux und Windows; K13).

`launch` (`:120-128`): `applications::discover_for_launch(packaged)` mit `packaged = view.zones.iter().any(|zone| zone.application.as_ref().is_some_and(|app| applications::is_packaged_id(&app.id)))` im selben `if` wie heute (K12).

`launch_new` (`:423-542`) — Struktur bindend (K3):

```rust
let script = script(zone);
let app_running = /* unverändert */;
let activated = activation(app, script);
let mut single_instance = None;
let started = match activated {
    Some(aumid) => {
        if app_running {
            single_instance = app.map(|app| app.application.name.as_str());
        }
        process::activate(aumid)
    }
    None => {
        let mut command = /* die bestehende if/else-Kette :435-452 unverändert, inkl. `?` und
                             "Choose an application for this zone before launching" */;
        process::spawn(&mut command)
    }
};
let child = started.map_err(|error| format!("Could not start application: {error}"))?;
let pid = child.id();
/* roots + RootGuard unverändert */
let (exit_tx, exit_rx) = std::sync::mpsc::channel();
// An activated app may be a process that ran before the launch: its exit is not this zone's
// error. Its handle stays open until the search ends, so its PID cannot be reused meanwhile.
let _activated_process = if activated.is_some() {
    drop(exit_tx);
    Some(child)
} else {
    let mut child = child;
    thread::spawn(move || {
        if let Ok(status) = child.wait() {
            let _ = exit_tx.send(status);
        }
    });
    None
};
// im Poll: own_processes(pid, activated.is_some(), &mut pids) statt process::descendants(pid, &mut pids)
// Timeout: if let Some(name) = single_instance { return single_instance_message(name); }
```

Alles andere (`pick`, `weak`, `claimed`, `initial`, `position` mit PID-Prüfung, `settle`, Texte „No new {} window appeared within 5 s.“ usw.) bleibt unverändert.

### 3.8 `src/ui/zone_editor.rs`

```rust
use crate::core::{applications::{InstalledApp, Start}, config::Zone, monitor::Monitor};
let is_packaged = installed.is_some_and(|app| matches!(app.start, Start::Activate(_)));
// Meta-Zeile (:115-119):
.unwrap_or(if is_terminal { "Terminal" } else if is_packaged { "Windows app" } else { "Desktop app" })
```

Wörtlicher UI-Text: **„Windows app“**. Kein neuer Tag im Picker, keine Änderung an Kachel, Glyph oder `theme.rs`.

### 3.9 `Cargo.toml`

In die `windows`-Featureliste alphabetisch einsortiert: `"Win32_Storage_Packaging_Appx"` (nach `"Win32_Storage_FileSystem"`) und `"Win32_UI_Shell_PropertiesSystem"` (nach `"Win32_UI_Shell"`). `Cargo.lock` bleibt unverändert (`--locked` muss grün sein).

### 3.10 Entscheidung `desktop_file` für paketierte Apps (offen in P3)

**`desktop_file = PathBuf::new()`** — kein Pseudo-Pfad. Alle Verwendungen geprüft:

| Stelle | Wirkung bei leerem Pfad |
|---|---|
| `applications.rs:44` `GIO_LAUNCHED_DESKTOP_FILE` in `command_for` | Wird für `Activate` nie aufgerufen (K3). Selbst wenn: leerer Wert, folgenlos. |
| `matching.rs:27` `fs::canonicalize(&app.desktop_file).ok()` | `canonicalize("")` scheitert → `None`; ein Pseudo-Pfad wie `shell:AppsFolder\…` würde ebenfalls scheitern, wäre aber irreführend und könnte als Datei missverstanden werden. |
| `matching.rs:38-41` Vergleich mit `Identity.desktop_file` | Unter Windows ist `Identity.desktop_file` immer `None` (`windows/process.rs:325-330`); außerdem entscheidet bei `Activate` die AUMID allein (3.6). |
| `os/linux.rs:217`, `applications/linux.rs:246` | Linux-only; Linux erzeugt nie `Activate`. |
| UI (`app_picker.rs`, `zone_editor.rs`, `dialogs.rs`, `snapshots.rs`) | Kein Lesezugriff auf `desktop_file` außer in Fixtures. |
| Folge-Branch `feature/app-icons` | Nutzt laut Recherche §6 eine eigene `IconSource::ShellPath("shell:AppsFolder\<AUMID>")`, nicht `desktop_file`. |

## 4. Blocker

**B1 — Die Wellen bleiben mit `-D warnings` nicht grün.** Die Crate ist ein reines Binary (kein `lib.rs`), daher warnt `dead_code` auch für `pub`-Elemente. Nach W1 sind `Start::Activate` (nie konstruiert), `os::process::activate` (nie gerufen) und `Identity.aumid` (nie gelesen) tot → Clippy rot auf beiden Targets. Dauerhaft gilt auf Linux: `Activate` wird nie konstruiert. **Fix:** die drei `#[allow(dead_code)]` mit Kommentar „W1 only“ wie in 3.1/3.3; in W2 ersetzt T3 das Attribut an `Activate` durch `#[cfg_attr(not(windows), allow(dead_code))] // Linux never lists packaged apps.` und T4 entfernt die beiden in `os/process.rs`. Außerdem liest T1 `start` schon in W1 produktiv (Inspector, K11) und ruft `discover_for_launch`/`is_packaged_id` aus dem Launcher (K12), damit keine weiteren toten Elemente entstehen. Nach W2 darf kein `allow(dead_code)` aus diesem Feature übrig sein außer dem `cfg_attr` an `Activate`.

**B2 — Linux-Build bricht: `Identity`-Literal in `src/os/linux.rs:212-224` gehört keinem Task.** Das Literal nennt alle Felder ohne `..Default::default()`; mit `aumid` kompiliert Linux nicht mehr. **Fix:** T2 besitzt `src/os/linux.rs` und ergänzt `aumid: None` (3.5).

**B3 — T1-Dateiliste im Plan ist falsch und unvollständig.** `InstalledApp`-Literale stehen in: `applications.rs:83` (Test), `applications/linux.rs:235` (**Produktion**) und `:357` (Test), `applications/windows.rs:171` (`prepare`, **Produktion**) und `:263` (`synthetic`, **Produktion**), `launcher/linux_matching_tests.rs:13` und `:73`, `ui/app_picker.rs:332`, `ui/dashboard/snapshots.rs:44`, `ui/zone_editor.rs:341`. Der Plan nennt `src/core/launcher.rs (nur Fixtures)` — dort gibt es kein Literal — und lässt `linux_matching_tests.rs`, `zone_editor.rs` und die Produktionskonstruktoren aus; Windows und Linux kompilierten nach W1 nicht. **Fix:** Dateiliste T1 wie in §6; jedes Literal bekommt `start: Start::Spawn` (Import `Start` ergänzen).

**B4 — Aktivierung einer laufenden App macht einen alten Prozess zur Wurzel, und `descendants` nimmt dessen ganzen Baum als „eigen“.** `ActivateApplication` liefert bei laufender App die PID des bestehenden Prozesses (Recherche §3). `process::descendants(pid)` (`launcher.rs:478`, `windows/process.rs:181-185`) sammelt dann alle Nachfahren, die irgendwann gestartet wurden — bei Windows Terminal jede Shell und jedes daraus gestartete GUI-Programm (z. B. `code .`). Erscheint während der Suche ein neues Fenster eines solchen Programms, wählt `pick` es im starken Rang und verschiebt ein fremdes Fenster. Das verletzt „nur eigene Fenster bewegen“. **Fix:** `own_processes` (3.7): bei Aktivierung zählt nur die Wurzel-PID selbst. Paketierte Apps besitzen ihre Fenster im eigenen Prozess (Win32-Paket: `Notepad.exe`, `WindowsTerminal.exe`; UWP: CoreWindow-PID = Aktivierungs-PID über `effective_pid`). Zusätzlich bleibt der Prozess-Handle bis zum Ende der Suche offen (K3), damit die Wurzel-PID nicht wiederverwendet werden kann.

**B5 — Der geforderte Test `activate("")` ruft den echten Activation Manager.** P10 verlangt, dass `activate("")` scheitert, „ohne etwas zu starten“. Wie spezifiziert ginge der Aufruf an den Out-of-process-Dienst der Benutzersitzung; ob und mit welchem Fehler er für `""` scheitert, ist nicht zugesichert (nicht deterministisch, berührt den Desktop des Benutzers). **Fix:** `is_aumid` prüft vor jedem COM-Aufruf (3.4 Schritt 1); der Test prüft nur ungültige IDs und erwartet `ErrorKind::InvalidInput`. Kein Test ruft `activate` mit einer gültigen AUMID.

## 5. Korrekturen

- **K1** `SYNCHRONIZE` (Spec P4) ist in `Storage::FileSystem` ein `FILE_ACCESS_RIGHTS` und passt nicht zu `OpenProcess`. Richtig: `windows::Win32::System::Threading::PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION`.
- **K2** API-Details aus §3.2/§3.4 genau so: `htoken` = `HANDLE::default()`, `pbc` = `None`, `Some(&mut fetched as *mut u32)`, Abbruch bei `fetched == 0`, jeder `PWSTR` über `take` mit `CoTaskMemFree`. Kompiliert geprüft.
- **K3** Die Verzweigung in `launch_new` kommt **vor** dem Aufbau des `Command` (Recherche-Snippet §3 baut `command` zuerst und hätte mit heutigem `command_for` bei leerem `argv` gepanikt). Für aktivierte Prozesse kein `wait`-Thread und keine Exit-Prüfung (ein bestehender Prozess, den der Benutzer schließt, ist kein Fehler dieser Zone; der Hinweistext „For terminal programs, enable Run in terminal …“ passt dort nicht); der `Child` lebt bis zum Ende von `launch_new` (3.7).
- **K4** `own_processes` statt `descendants` im Poll (B4).
- **K5** `ActivateApplication` mit PID 0 ist ein Fehler (Text 3.4); eine Wurzel 0 darf nie in `roots` landen.
- **K6** Gemeinsamer Validator `is_aumid` in `os/windows/process.rs`; `apps_folder::packaged` nutzt ihn, damit Liste und Start dieselbe Regel haben.
- **K7** `ConsoleChild` → `ProcessHandle` mit `process: Option<isize>`, Variante `Child::Console` → `Child::Handle` (nur `os/process.rs` und `os/windows/process.rs` betroffen; `os/windows/tests.rs:180` nutzt nur `spawn`).
- **K8** `identity` öffnet einen Handle für Pfad und AUMID (statt zwei `OpenProcess` je Fenster und Poll); fester Puffer mit `APPLICATION_USER_MODEL_ID_MAX_LENGTH`; AUMID-Vergleich im Matcher `eq_ignore_ascii_case` (Paketfamiliennamen sind ohne Groß-/Kleinschreibung eindeutig). `GetApplicationUserModelId` liefert nur für Prozesse mit Paketidentität etwas; eine per `SetCurrentProcessExplicitAppUserModelID` gesetzte AUMID unpaketierter Programme (z. B. VS Code) zählt nicht. Das ist gewollt.
- **K9** `desktop_file = PathBuf::new()` (3.10).
- **K10** `is_terminal = false` für **alle** paketierten Apps, auch `Microsoft.WindowsTerminal_8wekyb3d8bbwe!App` (Abweichung von P3). Grund: Mit `terminal_exec: None` scheitert jeder Start mit Programm („Terminal does not describe how to run a program. Choose another terminal application.“), der Inspector würde aber das Feld „Program in terminal“ anbieten (`zone_editor.rs:152`), und `dialogs.rs:155-156` verschöbe einen vorhandenen Custom Command dorthin. Mit `false` gibt es diesen toten Pfad nicht; ein Skript auf einer paketierten App weist `launcher.rs:202-213` mit „choose a terminal application to run a terminal program“ ab. `default_terminal` ist unberührt (`choose_terminal` verlangt `argv`, `windows.rs:249-259`). Stufe 2 (Terminal mit Argumenten) setzt `is_terminal` zusammen mit einem `terminal_exec`.
- **K11** P7 („Windows app“) wandert in T1, der `zone_editor.rs` wegen des Fixtures ohnehin besitzt; T5 entfällt. So liest W1 `start` produktiv (B1).
- **K12** P9 ist entschieden, nicht bedingt: gemessen 370–454 ms > 300 ms (§1). Der Launcher listet paketierte Apps nur, wenn eine Zone eine AUMID-ID hat (`discover_for_launch`, `is_packaged_id`, 3.1/3.2/3.7). T1 legt Fassade und Aufruf in W1 an (`windows::discover_with` zunächst als `{ let _ = packaged; <heutiger discover-Rumpf> }`), T3 füllt `discover_with` in W2. Picker (`dashboard.rs:224`) ruft weiter `discover()` mit allen Apps. Der Messwert des echten Codes kommt aus T3s `#[ignore]`-Test in `VALIDATION.md` (T7).
- **K13** Single-Instance-Text plattformneutral, wörtlich wie in 3.7. `docs/manual.md:457` und die Entsprechung im Handbuch nennen danach beide Fälle (T7).
- **K14** Prüfung nach jeder Welle (Controller): `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (Target installiert, Ausgangslage grün), `cargo test --locked`. Vor dem Push zusätzlich `cargo build --release --locked`. Nach W1 `cargo test --locked render_ui_snapshots -- --ignored` (rendert offscreen, öffnet keine Desktop-Fenster) und prüfen, dass sich kein Bild ändert (Fixtures sind `Spawn`).
- **K15** Test „eigener Prozess hat `aumid == None`“ ist nicht deterministisch, falls Tests aus einem paketierten Prozess heraus laufen. Stattdessen: `identity(std::process::id()).aumid` gleich dem Ergebnis von `GetCurrentApplicationUserModelId` (Testhelfer im Testmodul, `None` bei Fehlercode). Auf CI und in Git-Bash ist beides `None`.
- **K16** Doku (T7), Inhalte bindend:
  - `PRD.md` §4.8 Satz 2 ersetzen durch: „Applications come from Start menu shortcuts and from the Apps folder (packaged and Microsoft Store apps, identified by their AppUserModelID). Packaged apps start through the shell's activation manager; the process ID it returns is the root for window matching, and running packaged processes are recognised by their AppUserModelID.“ §5: Kommentar zu `windows/` → „Win32 monitors, window placement, processes, app activation, registry“. §4.5 und §4.9 bleiben.
  - `docs/manual.md:224` / `docs/handbuch.md:234` / `CHANGELOG.md:30` / `CHANGELOG.en.md:29`: die Store-Grenze entfernen; neue Einträge unter *Unveröffentlicht*/*Unreleased*: Store-Apps im Picker („Editor“/„Notepad“, Rechner, Windows Terminal …), Start über Windows-Aktivierung, schon laufende Store-Apps werden wiederverwendet. Grenzen: Aktivierung holt die App in den Vordergrund; ein laufender Aktivierungsaufruf lässt sich nicht abbrechen (der Abbruch greift danach); Windows Terminal aus dem Store führt in dieser Version kein „Program in terminal“ aus (Desktop-Terminal oder Console Host verwenden); UWP-Apps (Rechner, Einstellungen) sind bis zum `-StoreProbe` des Benutzers unbestätigt. Beide Handbücher inhaltsgleich; Abschnitt „new-window action“ (`manual.md:457`) um den Windows-Fall ergänzen.
  - `README.md:40` um „including Microsoft Store apps such as Notepad“ ergänzen; Galerie unverändert.
  - `VALIDATION.md`: Enumerationsdauer (Methode, Rechner, Datum, Wert aus T3s `#[ignore]`-Test, dazu die Scratch-Messung aus §1), Hinweis, dass der Launch-Pfad nur bei AUMID-Zonen enumeriert; `-StoreProbe`-Ergebnis erst nach Lauf durch den Benutzer, bis dahin „nicht gemessen“.

`-StoreProbe` (T6) zusätzlich bindend: nur isolierte `XDG_CONFIG_HOME`/`HERDCTRL_REGISTRY_ROOT` wie `-TerminalProbe`; vor jedem Fall die PIDs der Ziel-App per AUMID festhalten; am Ende nur Prozesse schließen, deren PID vorher nicht lief — ein schon offener Editor des Benutzers wird nie geschlossen; die Pipeline führt das Skript nicht aus (R6).

## 6. Wellen und Tasks (ersetzt die Plan-Tabelle)

Kein Datei-Überlapp innerhalb einer Welle (geprüft, inklusive Testmodule und Fixture-Dateien). Abhängigkeiten laufen nur über Wellengrenzen; jeder Task kompiliert gegen den Stand nach der Vorwelle.

| Welle | Task | Dateien (exklusiv) | Inhalt | Pflichtpunkte |
|---|---|---|---|---|
| W1 | T1 | `src/core/applications.rs`; `src/core/applications/linux.rs`; `src/core/applications/windows.rs` (nur `prepare`, `synthetic`, Import, `discover_with`-Platzhalter); `src/core/launcher.rs` (nur `:120-128`, Discovery-Aufruf); `src/core/launcher/linux_matching_tests.rs`; `src/ui/app_picker.rs` (Test); `src/ui/dashboard/snapshots.rs`; `src/ui/zone_editor.rs` | `Start`, Feld `start` überall `Spawn`, `command_for` ohne Index, `discover_for_launch`, `is_packaged_id`, Launcher-Gating, Inspector „Windows app“ | P1, P7, P9 (Gating), B1, B3, K9, K11, K12 |
| W1 | T2 | `src/os/process.rs`; `src/os/windows/process.rs`; `src/os/linux.rs`; `Cargo.toml` | `Identity.aumid`, `ProcessHandle`, `is_aumid`, `activate` (Fassade + Windows), Identität mit AUMID, Features | P4, P6 (Identität), P8, B1, B2, B5, K1, K5–K8, K15 |
| W2 | T3 | `src/core/applications/windows/apps_folder.rs` (neu); `src/core/applications/windows.rs` (`mod`, `discover`, `discover_with`, `sort`, Moduldoku); `src/core/applications.rs` (nur Attribut an `Activate`) | Enumeration, Merge, Sortierung, Messung | P2, P3, P9 (Messung), B1, K2, K6, K10 |
| W2 | T4 | `src/core/launcher.rs` (`launch_new`, Helfer, Tests); `src/core/launcher/matching.rs`; `src/os/process.rs` (nur die zwei `allow(dead_code)` entfernen) | Aktivierungszweig, `own_processes`, Matcher-AUMID, neutraler Text | P5, P6, B1, B4, K3, K4, K8, K13 |
| W3 | T6 | `scripts/check-windows.ps1`; `.claude/skills/run-app/SKILL.md` | `-StoreProbe` schreiben, **nicht ausführen** | S5, K16 (Probe-Regeln) |
| W4 | T7 | `PRD.md`; `docs/manual.md`; `docs/handbuch.md`; `CHANGELOG.md`; `CHANGELOG.en.md`; `README.md`; `VALIDATION.md` | Texte und Messwerte | S6, K16 |

Hinweis W1: `applications/windows.rs` wird in W1 nur von T1 und in W2 nur von T3 geändert; `applications.rs` in W1 von T1, in W2 nur das eine Attribut von T3; `os/process.rs` in W1 von T2, in W2 nur die zwei Attribute von T4; `launcher.rs` in W1 nur `:120-128` von T1, in W2 von T4.

### Tests je Task

Alle bestehenden Tests bleiben grün. Kein neuer Test startet ein Programm, öffnet ein Fenster oder ruft `activate` mit einer gültigen AUMID. Plattformneutrale Tests ohne `cfg`, Windows-API-Tests mit `#[cfg(windows)]` bzw. im Windows-Modul.

- **T1**
  - `applications.rs`: `an_empty_argv_builds_a_command_instead_of_panicking` — App mit `argv: vec![]`, `start: Start::Activate("Vendor.App_abc!App".into())`: `command().get_program()` ist leer, keine Argumente, `new_window_command()` ist `None`.
  - `applications.rs`: `packaged_ids_contain_a_bang` — `is_packaged_id("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App")` wahr; `"tools/demo"`, `"org.gnome.Ptyxis"`, `"console-host"` falsch.
  - `zone_editor.rs`: `a_packaged_app_without_description_is_a_windows_app` — Fixture mit leerer Beschreibung und `Start::Activate(..)` zeigt „Windows app“; dieselbe App mit `Start::Spawn` zeigt „Desktop app“.
- **T2**
  - `windows/process.rs`: `aumids_are_a_family_and_an_app_without_path_characters` — wahr: `Microsoft.WindowsNotepad_8wekyb3d8bbwe!App`, `windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel`; falsch: `""`, `"!App"`, `"Pkg_x!"`, `"Microsoft.VisualStudioCode"`, `"A!B!C"`, `r"C:\Windows\notepad.exe"`, `r"Pkg_x!App\x"`, `"Pkg_x!A:B"`, `"Pkg x!App"`, `"Pkg_x!A/B"`.
  - `windows/process.rs`: `activate_refuses_ids_that_are_no_aumid_without_the_shell` — `activate("")`, `activate("Microsoft.VisualStudioCode")`, `activate(r"C:\Windows\notepad.exe")` → `ErrorKind::InvalidInput`.
  - `windows/process.rs`: `a_handle_without_process_has_no_exit_status` — `ProcessHandle { process: None, pid: 7 }`: `id() == 7`, `wait()` ist `Err`, Drop ohne Panic.
  - `windows/process.rs`: `identity_of_this_process_has_the_aumid_of_its_own_package` (K15); bestehender `identity_of_this_process_is_its_executable` bleibt.
  - `os/process.rs`: `#[cfg(target_os = "linux")] activate_is_unsupported_on_linux` — `ErrorKind::Unsupported`.
- **T3** (`apps_folder.rs`, `#[cfg(test)]`)
  - `packaged_needs_a_package_and_a_plain_aumid` — wahr: (`Microsoft.WindowsNotepad_8wekyb3d8bbwe!App`, `Microsoft.WindowsNotepad_11.2410.21.0_x64__8wekyb3d8bbwe`); falsch: (`Microsoft.VisualStudioCode`, `x`), (`Microsoft.WindowsNotepad_8wekyb3d8bbwe!App`, `""`), (`{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\cmd.exe`, `""`), (`""`, `p`).
  - `packaged_entries_are_activated_by_their_aumid` — `app(..)` mit Windows-Terminal-AUMID: Felder genau wie 3.2, insbesondere `is_terminal == false`, `argv` leer, `desktop_file` leer, `start == Start::Activate(<aumid>)`, `id == aumid`.
  - `#[ignore = "reads the real Apps folder"] windows_real_apps_folder_lists_packaged_apps` — nur lesend: ruft `discover()` dreimal, druckt Anzahl und Dauer je Lauf in ms; T3 führt ihn einmal mit `-- --ignored --nocapture` aus (öffnet nichts) und meldet die Werte an T7.
  - `windows.rs`: bestehende Tests unverändert grün (sie rufen `discover_in`, nicht den AppsFolder).
- **T4**
  - `matching.rs`: `owns_matches_the_aumid_before_the_executable` — Spawn-App mit `argv = [current_exe]`: besitzt `process::identity(std::process::id())` und auch dieselbe Identität mit gesetztem `aumid`; paketierte App (`Start::Activate("Vendor.App_abc!App")`, `argv` leer): besitzt `Identity { aumid: Some("vendor.app_ABC!app"), .. }`, nicht `Some("Vendor.Other_abc!App")` mit gleicher `executable`, nicht `aumid: None` mit gleicher `executable`.
  - `launcher.rs`: `only_packaged_apps_without_a_program_are_activated` — `activation` liefert die AUMID für `Activate` mit leerem oder Leerzeichen-Skript, `None` für `Activate` mit Skript, für `Spawn` und für `None`.
  - `launcher.rs`: `an_activated_root_owns_only_itself` — `own_processes(4242, true, &mut known)` mit vorbelegtem `{1}` ergibt `{1, 4242}` (ohne OS-Aufruf).
  - `launcher.rs`: `single_instance_message_names_the_app` — exakter Text aus 3.7 für `"Editor"`.
- **T6** — keine Rust-Tests; PowerShell-Syntax mit `powershell -NoProfile -Command "[ScriptBlock]::Create((Get-Content -Raw scripts/check-windows.ps1)) | Out-Null"` prüfen, Skript nicht starten.
- **T7** — keine Tests; die Handbücher müssen inhaltsgleich sein.

## 7. Rulings dieser Validierung

- V-R1 `desktop_file` leer statt Pseudo-Pfad (3.10) — Kosten, falls falsch: ein Feld in `app()` ändern.
- V-R2 `is_terminal = false` für alle paketierten Apps (K10) — Kosten: Windows Terminal aus dem Store trägt im Picker keinen Tag „Terminal“ bis Stufe 2.
- V-R3 Aktivierte Wurzel ohne Nachfahren (B4) — Kosten: Eine paketierte App, deren Fenster einem Kindprozess gehört, würde nur über den schwachen Rang (AUMID) gefunden; für die geprüften Pakete (Editor, Terminal, Rechner, Einstellungen) gehört das Fenster dem Aktivierungsprozess.
- V-R4 Gating der AppsFolder-Enumeration im Launcher jetzt (K12) — gemessen statt vermutet.
- V-R5 Keine Exit-Auswertung für aktivierte Prozesse (K3).
