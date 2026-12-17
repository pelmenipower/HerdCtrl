# Validierung: design-v1 „Command Center“ (Stufe 4)

Stand 2026-12-09, Branch `feature/design-v1` @ e96c3ed. Geprüft: `AGENTS.md`, `PRD.md` (inkl. neu §4.9), `CLAUDE.md`, `DESIGN.md`, Spec `2026-12-09-design-v1-design.md`, Plan `plans/2026-12-09-design-v1.md`, Recherche `.superpowers/sdd/design-v1-research.md`, Ledger, Code (`src/ui/**`, `src/core/{launcher,config,monitor}.rs`, `src/tray*.rs`, `src/os/**`, `src/main.rs`, `Cargo.toml`), egui/epaint/emath/egui_kittest 0.31.1 und windows 0.58 im Cargo-Registry.

Ausgangslage gemessen: `cargo clippy --all-targets --locked -- -D warnings` grün auf `x86_64-pc-windows-msvc` und `x86_64-unknown-linux-gnu`.

**Urteil: ready after corrections** — 9 Blocker (B1–B9), 27 Korrekturen (K1–K27). Alle Blocker haben hier einen festen Fix.

**Dieser Anhang ist bindend und geht Spec, Plan und Recherche vor.** Wo die Recherche andere Namen nennt (z. B. `local_time_hms`, `Page::Monitors`, `theme::primary(ui, icon, …)`), gilt dieses Dokument.

---

## 0. PRD-Abgleich

| PRD | Betroffen durch | Prüfung (siehe §5) | Abweichung |
|---|---|---|---|
| 4.1 Canvas | Karte (P9) | V9 | keine |
| 4.2 Zonen, Delay | Inspector, Tastatur (P10, P12) | V10, V12 | keine |
| 4.3/4.4 Workspaces, Dashboard-Launcher | Wording, Navigation, Header (P6, P7, P18) | V6, V7, V18 | JSON `views` und Rust `View` bleiben (R9, PRD 4.3/4.9 decken das) |
| 4.5 Launch-Engine | `Outcome::Placing`, Abort (P13) | V13, V22 | keine; PID-Prüfung, Wayland-Regeln und Zuordnung bleiben unverändert |
| 4.6 GNOME/Wayland | reduzierte Bewegung über das Settings-Portal (P17), Extension-Text (P18) | V17, V23 | Extension-Text wirkt erst nach Neuinstallation und Neuanmeldung (R10) |
| 4.7 Updates | Update-Hinweis im Header (P6) | V6 | Ghost-Hinweis statt Pille (erfüllt „editor shows it in the header“) |
| 4.9 Command Center | P1–P21 | V1–V21 | Abweichungen zu DESIGN.md: R5, R6, R7, B7 (Kontrast im hellen Theme), K15 |
| 5 Dateistruktur | neue Dateien `header.rs`, `navigation.rs`, `footer.rs`, `pages.rs`, `layout.rs`, `workspace.rs`, `inspector.rs`, `command_palette.rs`, `event_log.rs`, `os/clock.rs`, `os/accessibility.rs` | – | **Offen für den Benutzer:** PRD §5 nennt sie nicht einzeln (dort steht `dashboard.rs` für Header bis Fußzeile). Kein PRD-Edit ohne Auftrag (AGENTS.md); im Abschlussbericht nennen. |
| 6 NFR | Fonts, Icons, Repaint | V21 | nur gemessen nennen (Binärgröße, Start, RAM in `VALIDATION.md` mit Methode und Datum) |

---

## 1. Vertrag (bindend)

Allgemeine Regeln für alle Tasks:

- **R-dead** (B1): Jede Datei, die in Welle 1 oder 2 neue Elemente bekommt, die die Binary erst in T12 benutzt, beginnt mit der Zeile `#![allow(dead_code)] // design-v1: wired in T12` (als erste Inner-Attribut-Zeile nach dem Modul-Doc-Kommentar). Kein `#[expect(...)]`, kein `#[deprecated]` (beides bricht `-D warnings`, sobald die Lage sich ändert). T12 entfernt alle diese Zeilen (`rg "wired in T12"` muss danach leer sein) und behebt dann gemeldeten toten Code.
- **R-compat** (B2, B3): Kompatibilitäts-Elemente tragen den Kommentar `// compat(T12)` und `#[allow(dead_code)]`. T12 entfernt sie alle (`rg "compat\(T12\)"` danach leer).
- **R-color**: Außerhalb von `src/ui/theme.rs` und `src/ui/theme/tokens.rs` kein `Color32::from_rgb*`, `from_gray`, `from_black_alpha`, `WHITE`, `BLACK`; erlaubt ist nur `Color32::TRANSPARENT`. Farben kommen aus `Palette` oder `theme::*`-Funktionen.
- **R-text**: Keine Symbolzeichen als Text (`▶ ▢ ↻ ✓ ↑↓ ! …` als Icon-Ersatz). Erlaubt sind `· × — … % →` in Sätzen und Zahlen. Schriftgrößen und Familien nur über `theme::Role::font()`.
- **R-ui-thread**: Keine Prozess-, D-Bus-, Registry-, Sleep- oder Datei-Aufrufe im UI-Thread außer den heute schon vorhandenen (`tray::is_running`, `tray::autostart_enabled`, `tray::ensure_running`, `update::open_release_notes`, `theme::load/store_appearance`, `Config::save`). `os::clock::local_hms()` ist erlaubt (nicht blockierend). `os::accessibility::reduced_motion()` und `theme::system_theme()` nur auf Workern.

### 1.1 `src/ui/theme.rs` (T1)

```rust
pub mod tokens; // src/ui/theme/tokens.rs, heute NICHT eingebunden (K2); Inhalt bleibt wörtlich

use super::icons::Icon;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub bg_base: Color32,
    pub bg_surface: Color32,
    pub bg_raised: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub status_ok: Color32,
    pub status_ok_soft: Color32,
    pub status_run: Color32,
    pub status_idle: Color32,
    pub status_error: Color32,
    pub status_error_soft: Color32,
    pub text_danger: Color32,
    pub focus_ring: Color32,
    legacy: LegacyRoles, // compat(T12)
}

pub fn dark() -> Palette;   // aus tokens::dark über Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
pub fn light() -> Palette;  // aus tokens::light
pub fn palette(ctx: &egui::Context) -> Palette; // nach ctx.theme()

/// WCAG-Kontrast zweier deckender Farben (Alpha wird ignoriert).
pub fn contrast(a: Color32, b: Color32) -> f32;
/// Farbe für Status-TEXT (B7): `status`, wenn contrast(status, p.bg_surface) >= 4.5 und
/// contrast(status, p.bg_base) >= 4.5, sonst `p.text_primary`. Punkte/Rahmen/Icons nutzen
/// immer die echte Statusfarbe.
pub fn status_text(p: &Palette, status: Color32) -> Color32;
/// Lineare Mischung in sRGB-Bytes, t in 0..=1 (für Hover-Übergänge).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32;
```

Schriften:

```rust
pub const FAMILY_MEDIUM: &str = "medium";
pub const FAMILY_SEMIBOLD: &str = "semibold";
pub const FAMILY_BOLD: &str = "bold";
pub fn medium() -> FontFamily;   // FontFamily::Name("medium".into())
pub fn semibold() -> FontFamily;
pub fn bold() -> FontFamily;

pub fn install(ctx: &egui::Context);        // Fonts, Visuals beider Themes, Spacing, Text-Styles
pub fn install_fonts(ctx: &egui::Context);  // nur Fonts (Identify-Helfer)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Heading, Title, Body, Strong, Primary, Label, Mono, Caption }
impl Role {
    /// Heading 20 semibold, Title 17 semibold, Body 14 Proportional, Strong 14 semibold,
    /// Primary 15 bold, Label 12 medium, Mono 12 Monospace, Caption 11 Monospace.
    pub fn font(self) -> FontId;
    /// Primary 1.2, Label 1.2, sonst 0.0 (px; 0,08 em bzw. 0,1 em).
    pub fn letter_spacing(self) -> f32;
    /// true für Primary und Label.
    pub fn uppercase(self) -> bool;
}
/// RichText mit Font, Buchstabenabstand und ggf. Versalien; ohne Farbe.
pub fn text(role: Role, text: impl Into<String>) -> RichText;
```

Font-Daten-Schlüssel: `plex-regular`, `plex-medium`, `plex-semibold`, `plex-bold`, `plex-mono`. Familien: `Proportional` = [plex-regular, plex-mono], `medium` = [plex-medium, plex-regular, plex-mono], `semibold` = [plex-semibold, plex-regular, plex-mono], `bold` = [plex-bold, plex-regular, plex-mono], `Monospace` = [plex-mono, plex-regular]. `FontDefinitions::empty()` bleibt. Text-Styles in `install`: `Small` = Caption, `Body` = Body, `Button` = Body, `Heading` = Heading, `Monospace` = Mono, dazu `Name("title")`, `Name("label")`, `Name("strong")`, `Name("primary")` (K3).

Visuals (beide Themes): `window_shadow = popup_shadow = Shadow::NONE`; `window_corner_radius = menu_corner_radius = CornerRadius::same(6)`; Widget-Radien 4; `panel_fill = window_fill = bg_surface`; `extreme_bg_color = bg_surface` (Eingabefelder); `selection.bg_fill = accent_soft`, `selection.stroke = 1 px accent`; `text_cursor` 2 px `accent`; `widgets.hovered.*bg_fill = bg_raised`; `widgets.inactive.*bg_fill = bg_surface`, `bg_stroke = 1 px border_subtle`; `widgets.active.*bg_fill = bg_base`; `hyperlink_color = status_run`; `warn_fg_color = text_muted`; `error_fg_color = text_danger`. Spacing: `item_spacing 8×8`, `button_padding 12×6`, `interact_size.y 30`, `menu_margin 6`, `window_margin 20`.

Bausteine (alle geben die `Response` des klickbaren Bereichs zurück; Disabled siehe K5):

```rust
/// 44 hoch, min. 140 breit, Versalien (Role::Primary); Füllung accent / hover accent_hover /
/// pressed accent_pressed; Icon 16 und Text in on_accent. Nur für Launch und Abort.
pub fn primary_button(ui: &mut Ui, icon: Icon, text: &str, enabled: bool) -> Response;
/// 36 hoch, bg_surface, 1 px border_subtle, Text text_primary, Hover bg_raised, Pressed bg_base.
pub fn secondary_button(ui: &mut Ui, icon: Option<Icon>, text: &str, enabled: bool) -> Response;
/// 30 hoch, Secondary-Optik; selected: Füllung accent_soft, Rahmen 1 px accent.
pub fn toolbar_button(ui: &mut Ui, icon: Option<Icon>, text: &str, selected: bool, enabled: bool) -> Response;
/// transparent, ohne Rahmen, Text text_muted, Hover bg_raised + text_primary, 30 hoch.
pub fn ghost_button(ui: &mut Ui, icon: Option<Icon>, text: &str) -> Response;
/// 36 hoch, transparent, 1 px border_subtle, Text text_danger.
pub fn danger_button(ui: &mut Ui, text: &str, enabled: bool) -> Response;
/// 30 × 30, Icon 16 text_muted (Hover text_primary + bg_raised); on_hover_text(tooltip) und
/// response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tooltip)).
pub fn icon_button(ui: &mut Ui, icon: Icon, tooltip: &str) -> Response;
/// 34 hoch, volle verfügbare Breite, bg_surface, 1 px border_subtle (Fokus: accent + focus_ring).
pub fn text_field(ui: &mut Ui, value: &mut String, hint: &str, mono: bool) -> Response;
/// 34 hoch, Mono; rahmt einen vom Aufrufer konfigurierten DragValue (Range, Suffix, Formatter).
pub fn number_field(ui: &mut Ui, drag: egui::DragValue<'_>) -> Response;
/// Abschnitts-Label: Role::Label, text_muted.
pub fn label(ui: &mut Ui, text: &str) -> Response;
/// Role::Caption in text_muted, 1 px border_subtle, Radius 3, Innenabstand 2 × 6, Teile mit
/// Leerzeichen verbunden („Ctrl Shift D“). Leere `parts` → nichts zeichnen, leere Response.
pub fn hotkey_chip(ui: &mut Ui, parts: &[String]) -> Response;
/// 7-px-Punkt.
pub fn status_dot(ui: &mut Ui, color: Color32) -> Response;
/// Schraffur (Signatur unverändert).
pub fn hatch(painter: &Painter, rect: Rect, color: Color32);
/// 2 px p.focus_ring um rect.expand(1.0), StrokeKind::Outside, Radius radius + 1.
pub fn focus_ring(painter: &Painter, rect: Rect, radius: f32);
```

Bewegung:

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion { pub hover: f32, pub select: f32, pub panel: f32, pub pulse: f32, pub reduced: bool }
impl Motion {
    pub const FULL: Motion;     // 0.12, 0.18, 0.22, 0.8 (aus tokens::MOTION_*), reduced false
    pub const REDUCED: Motion;  // 0.0, 0.0, 0.0, 0.8, reduced true
}
/// Speichert den Systemwert im Context (ctx.data, Id "herdctrl-reduced-motion").
pub fn set_reduced_motion(ctx: &egui::Context, reduced: bool);
pub fn motion(ctx: &egui::Context) -> Motion; // FULL, wenn nie gesetzt
/// cubic-bezier(0.2, 0, 0, 1); t wird auf 0..=1 begrenzt; ease(0)=0, ease(1)=1, monoton.
pub fn ease(t: f32) -> f32; // muss als `fn(f32) -> f32` übergeben werden können (K6)
/// ctx.animate_bool_with_time_and_easing(id, on, seconds, ease)
pub fn animate(ctx: &egui::Context, id: egui::Id, on: bool, seconds: f32) -> f32;
/// Deckkraft des Placing-Pulses: 0.18 + 0.06·sin(2π·time/pulse) (12 % ↔ 24 %); reduced → 0.12.
pub fn pulse(time: f64, motion: Motion) -> f32;
/// accent mit Deckkraft pulse(..).
pub fn pulse_fill(p: &Palette, time: f64, motion: Motion) -> Color32;
```

Bleibt unverändert: `Appearance` (+ `next`, `label`, `theme`), `load_appearance`, `store_appearance`, `system_theme`.

Kompatibilität bis T12 (B2), alle `// compat(T12)` + `#[allow(dead_code)]`, auf die neuen Tokens umgestellt (keine Literale):

```rust
pub struct LegacyRoles { pub bg, pub panel, pub raised, pub hover, pub border, pub text, pub muted,
    pub accent_on, pub ok, pub warn, pub warn_soft, pub danger, pub danger_soft, pub monitor,
    pub monitor_edge, pub hatch, pub zone, pub zone_edge: Color32 }
impl std::ops::Deref for Palette { type Target = LegacyRoles; fn deref(&self) -> &LegacyRoles { &self.legacy } }
```

Abbildung: bg→bg_base, panel→bg_surface, raised→bg_raised, hover→bg_raised, border→border_subtle, text→text_primary, muted→text_muted, accent_on→on_accent, ok→status_ok, warn→text_muted, warn_soft→bg_raised, danger→status_error, danger_soft→status_error_soft, monitor→bg_base, monitor_edge→border_strong, hatch→border_subtle, zone→bg_raised, zone_edge→border_strong. (`p.accent`, `p.accent_soft` sind echte Felder.)

Weiter vorhanden bis T12, Signaturen unverändert: `strong_family()` (→ `semibold()`), `strong()`, `mono()`, `caps()`, `primary(ui, &str)`, `primary_enabled()`, `button()`, `ghost(ui, &str)`, `kbd()`, `enum Tone` + `Tone::color`, `pill()`, `dot()`, `logo()`, `appearance_icon()`, `search_icon()`. Die neuen Namen (`primary_button`, `ghost_button`, …) kollidieren nicht mit ihnen.

### 1.2 `src/ui/icons.rs` (W0b-Skelett, T2 füllt)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    AlignEdges, Check, ChevronDown, ChevronLeft, ChevronRight, ChevronUp, Close, Command, Delay,
    DragHandle, DrawZone, Duplicate, Edit, Error, Eye, Grid, Hotkey, Identify, Info, Layout, Lock,
    Log, Logo, Maximize, Minimize, Monitor, Monitors, More, Move, Pause, Pin, Play, Plus, Power,
    Refresh, Resize, Search, Settings, Snap, StatusDot, Stop, Theme, Trash, Tray, Warning, Window,
    Workspace, Zone,
}
impl Icon {
    pub const ALL: [Icon; 48];                       // in obiger Reihenfolge
    pub fn name(self) -> &'static str;               // Dateistamm, z. B. "align-edges", "status-dot"
    /// Zeichnet das Icon in `rect` (16er viewBox auf rect skaliert, Strich 1,5 × rect.width()/16).
    pub fn paint(self, painter: &egui::Painter, rect: egui::Rect, color: egui::Color32);
    /// allocate_exact_size(Vec2::splat(size), Sense::hover()) + paint.
    pub fn ui(self, ui: &mut egui::Ui, size: f32, color: egui::Color32) -> egui::Response;
}
```

W0b schreibt nur Enum, `ALL`, `name`, `ui` und ein leeres `paint` (`let _ = (painter, rect, color);`). T2 ersetzt `paint` und ergänzt Daten, Interpreter und Tests (K4).

### 1.3 `src/core/launcher.rs` (T3)

```rust
pub const ABORTED: &str = "Aborted";

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Not final: the zone's window is being searched for and placed.
    Placing,
    Arranged,
    Opened,
    Failed(String),
}
impl Outcome { pub fn is_final(&self) -> bool; } // false nur für Placing
// Report unverändert; is_success() == !Failed; Display für Placing: "{name}: placing…"

pub fn launch(view: View, events: Sender<Report>, cancel: Arc<AtomicBool>);
```

Abbruch-Punkte (B6) mit `cancel.load(Ordering::Relaxed)`:

1. direkt nach dem Erwerb von `VIEW_RUN`, nach `applications::discover()`, nach `backend.monitors()` und `backend.windows()`: abgebrochen → für **jede** Zone `Report::zone(i, name, Outcome::Failed(ABORTED.into()))`, Rückkehr;
2. im Zonen-Thread vor `backend.position` (Wiederverwendung) und direkt nach dem Erwerb des App-Locks, **vor** `process::spawn`: abgebrochen → `Failed(ABORTED)`, es wird nichts gestartet und nichts bewegt;
3. in `launch_new` je Schleifendurchlauf vor `backend.windows()` und vor `thread::sleep(80 ms)`: abgebrochen → `Err(ABORTED.into())`;
4. `settle`: vor jeder Pause prüfen; abgebrochen → Rückkehr ohne weiteres `position`.

Die Fenstersuche in `launch_new` wird in eine testbare Funktion gezogen:

```rust
/// Ruft `poll` bis zum Fenster, Fehler, Ablauf von `deadline` oder Abbruch auf; schläft 80 ms
/// zwischen den Aufrufen. Abbruch vor einem Aufruf → Err(ABORTED.into()), ohne `poll` zu rufen.
fn wait_for_window(
    cancel: &AtomicBool,
    deadline: Instant,
    poll: impl FnMut() -> Result<Option<Window>, String>,
    timeout: impl FnOnce() -> String,
) -> Result<Window, String>;
```

Der Prozess-Exit-Check und die Delay-Phase liegen in `poll` (bzw. davor); der Test `abort_ends_waiting_zones_without_killing` prüft diese Funktion (V13).

`Placing` wird genau gesendet: im Wiederverwendungszweig unmittelbar vor `backend.position`, in `launch_new` einmal beim ersten Durchlauf nach `delay_end` (vor `backend.windows()`). Die Zone bekommt danach genau einen finalen Report. Es gibt weder `kill` noch `TerminateProcess`, weder vor noch nach einem Abbruch; der Warte-Thread (`child.wait()`) bleibt.

Text-Änderungen in T3: `"monitor {} is disconnected"` → `"display {} is disconnected"` (die Linux-Tests prüfen nur `is disconnected`), `"launch the view again"` → `"launch the workspace again"`.

### 1.4 `src/ui/launch_run.rs` (T3)

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum ZoneState { Waiting, Placing, Placed { reused: bool, after: Duration }, Failed(String) }
impl ZoneState {
    pub fn is_final(&self) -> bool;    // Placed | Failed
    pub fn is_aborted(&self) -> bool;  // Failed(s) mit s == launcher::ABORTED
    /// "Waiting", "Placing", "Placed", "Failed"; abgebrochen: "Aborted".
    pub fn word(&self) -> &'static str;
}

pub struct LaunchRun {
    pub view: usize,
    pub states: Vec<Option<ZoneState>>,
    pub finished: Option<Duration>,
    launched: Vec<usize>,
    started: Instant,
    aborted: bool,
}
impl LaunchRun {
    pub fn new(view: usize, zone_count: usize, launched: Vec<usize>) -> Self; // gestartete Zonen = Waiting
    /// Placing nur aus Waiting. Finale Reports nur auf noch nicht finale Plätze (erste finale
    /// Meldung gewinnt, B5). zone == None: alle nicht finalen Plätze bekommen den Fehler.
    /// Placed { reused: outcome == Arranged, after: started.elapsed() }.
    pub fn apply(&mut self, report: &Report);
    /// Alle nicht finalen Plätze → Failed(ABORTED); aborted = true; finished = Some(elapsed).
    pub fn abort(&mut self);
    pub fn is_running(&self) -> bool;   // finished.is_none()
    pub fn pending(&self) -> usize;     // Waiting + Placing
    pub fn placing(&self) -> bool;      // irgendein Placing
    pub fn done(&self) -> usize;        // finale Plätze
    pub fn placed(&self) -> usize;
    pub fn total(&self) -> usize;
    pub fn failed(&self) -> Vec<usize>; // Zonenindizes mit Failed, inkl. Aborted
    pub fn aborted_count(&self) -> usize;
    pub fn elapsed(&self) -> Duration;
    pub fn age(&self) -> Duration;
    pub fn state(&self, index: usize) -> Option<&ZoneState>;
    pub fn summary(&self) -> String;    // K13
}
pub fn describe(state: &ZoneState) -> String; // state.word().to_string()
pub fn ago(age: Duration) -> String;          // unverändert; T12 löscht es, falls unbenutzt
```

`badge()` entfällt in T3; `use super::theme::Tone` entfällt.

### 1.5 `src/ui/event_log.rs`, `src/os/clock.rs`, `src/os/accessibility.rs` (T4)

```rust
// event_log.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level { Ok, Run, Err, Info }
impl Level {
    pub fn tag(self) -> &'static str;              // "OK", "RUN", "ERR", "INFO"
    pub fn color(self, p: &Palette) -> Color32;    // status_ok, status_run, status_error, text_muted
}
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub time: String, pub level: Level, pub text: String }
#[derive(Default)]
pub struct EventLog { entries: VecDeque<Entry> }
impl EventLog {
    pub const CAP: usize = 500;
    pub fn push(&mut self, level: Level, text: impl Into<String>);   // time = os::clock::local_hms()
    pub fn push_at(&mut self, time: impl Into<String>, level: Level, text: impl Into<String>);
    pub fn entries(&self) -> std::collections::vec_deque::Iter<'_, Entry>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn last(&self) -> Option<&Entry>;
}
pub const ROW: f32 = 20.0;
/// 16 + ROW × max(len, 1); die 40-%-Grenze setzt layout::regions.
pub fn wanted_height(log: &EventLog) -> f32;
/// Füllt ui.max_rect(): bg_surface, 1 px border_subtle oben, ScrollArea::vertical()
/// .stick_to_bottom(true).auto_shrink([false, false]); Zeile = 7-px-Punkt in level.color,
/// Zeit (Mono 12, text_muted), Tag auf 4 Zeichen gepolstert (Mono 12,
/// theme::status_text(p, level.color(p)); Info: text_muted), Text (Mono 12, text_primary; Info: text_muted).
pub fn show(ui: &mut egui::Ui, log: &EventLog);

// os/clock.rs
pub fn local_hms() -> String;                      // "HH:MM:SS" lokal; Fehler → UTC aus SystemTime
pub(crate) fn format_hms(h: u32, m: u32, s: u32) -> String;
// Linux: libc::localtime_r; Windows: windows::Win32::System::SystemInformation::GetLocalTime

// os/accessibility.rs
/// Blocking on Linux (session D-Bus); call on a worker only. Any error → false.
pub fn reduced_motion() -> bool;
// Windows: SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut BOOL, 0); reduziert = !BOOL
// Linux: Portal org.freedesktop.portal.Settings.ReadOne("org.gnome.desktop.interface",
//        "enable-animations") → bool; false ⇒ reduziert
```

### 1.6 `src/ui/actions.rs`, `src/ui/command_palette.rs`, `src/ui/hotkey_input.rs` (T5)

```rust
// actions.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    NewWorkspace, DuplicateWorkspace, RenameWorkspace, DeleteWorkspace, SelectWorkspace(usize),
    Launch, Abort, RetryFailed, Save,
    DrawZone, AlignEdges, Identify, RefreshDisplays,
    DeleteZone, ChooseApplication, ReassignZone(usize),
    RecordHotkey, ToggleEventLog,
    ShowWorkspace, ShowDisplays, ShowSettings,
    ToggleSnap, ToggleAutostart, SetAppearance(Appearance),
    StartTray, UpdateNow, ReleaseNotes, OpenPalette,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkspaceInfo { pub name: String, pub hotkey: String }

#[derive(Clone, Debug, Default)]
pub struct ActionState {
    pub workspaces: Vec<WorkspaceInfo>,
    pub selected: Option<usize>,       // None = kein Workspace
    pub zones: usize,                  // Zonen des gewählten Workspaces
    pub zone_selected: Option<usize>,
    pub launch_blocker: Option<&'static str>,
    pub running: bool,
    pub failed: usize,
    pub dirty: bool,
    pub has_monitors: bool,
    pub identifying: bool,
    pub drawing: bool,
    pub snap: bool,
    pub autostart: bool,
    pub tray_running: bool,
    pub update: bool,
    pub log_open: bool,
    pub appearance: Appearance,
}

impl Action {
    pub fn label(&self, s: &ActionState) -> String;      // K17, wörtlich
    pub fn group(&self) -> &'static str;                 // "Workspace", "Launch", "Zone", "Displays", "View", "Settings"
    pub fn icon(&self) -> Icon;
    pub fn shortcut(&self) -> Option<Shortcut>;
    /// Globaler Hotkey als Chip-Teile, nur für SelectWorkspace(i) mit gesetztem Hotkey.
    pub fn global_hotkey(&self, s: &ActionState) -> Option<Vec<String>>;
    pub fn enabled(&self, s: &ActionState) -> bool;
}
/// Palettenliste in fester Reihenfolge (K17); ohne OpenPalette und ReassignZone.
pub fn all(s: &ActionState) -> Vec<Action>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut { pub ctrl: bool, pub key: egui::Key }
impl Shortcut {
    /// ["Ctrl", "K"]; Key::Comma → ",", Key::Enter → "Enter", Key::Escape → "Esc",
    /// Key::Delete → "Delete", Key::Num1..Num9 → "1".."9".
    pub fn parts(&self) -> Vec<String>;
}
/// Verbraucht höchstens ein Ctrl-Kürzel dieses Frames (Modifiers::COMMAND, ohne Shift/Alt; Ereignis-
/// Prüfung exakt, nicht über consume_key mit matches_logically) und liefert die Aktion, falls enabled.
/// Esc und Delete gehören nicht dazu (B9, B8).
pub fn shortcut_action(ctx: &egui::Context, s: &ActionState) -> Option<Action>;

// command_palette.rs
pub struct CommandPalette { pub query: String, highlighted: usize, focus_pending: bool }
impl CommandPalette { pub fn new() -> Self; } // query leer, focus_pending true
impl Default for CommandPalette { fn default() -> Self { Self::new() } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteResult { Run(Action), Close }
/// Rein, ohne egui: Rangfolge siehe K17.
pub fn filter(query: &str, candidates: &[Action], s: &ActionState) -> Vec<Action>;
/// egui::Area "command-palette" (Order::Foreground) an anchor.left_bottom() + (0, 4), Breite
/// anchor.width().clamp(320, 480); Feld mit Fokus und Hinweis "Search actions…", bis 10 Zeilen à 32
/// (Icon 16, Label, Gruppe text_muted, rechts Chips), deaktivierte Zeilen 40 %.
pub fn show(ctx: &egui::Context, palette: &mut CommandPalette, anchor: Rect, s: &ActionState) -> Option<PaletteResult>;

// hotkey_input.rs (show/has_modifier/Recorder bleiben signaturgleich)
/// "Super+Alt+KeyW" → [SUPER_LABEL, "Alt", "W"]; "Ctrl+Digit1" → ["Ctrl", "1"]; "" → [].
pub fn parts(hotkey: &str) -> Vec<String>;
impl Recorder { pub fn start(&mut self); }   // neu, für Action::RecordHotkey
```

### 1.7 Welle 2: Modelle und Render-Funktionen

Alle geben `Vec<Action>` oder eine Output-Struct zurück und kennen `Dashboard` nicht.

```rust
// layout.rs (T10)
pub const OVERLAY_BELOW: f32 = 1100.0;
pub fn nav_width(window_width: f32) -> f32;        // < 1100: 190, >= 1400: 220, sonst 200
pub fn inspector_width(window_width: f32) -> f32;  // < 1200: 260, >= 1400: 280, sonst 270
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regions {
    pub header: Rect, pub nav: Rect, pub work: Rect,
    pub inspector: Option<Rect>, pub inspector_overlay: bool,
    pub log: Option<Rect>, pub footer: Rect,
}
/// `inspector` und `log` sind animierte Öffnungsgrade 0..=1 (0 → None). Header oben und Fußzeile
/// unten über die volle Breite; Log über der Fußzeile, volle Breite, Höhe
/// min(log_wanted, 0.4 × screen.height()) × log. Dazwischen Nav | Work | Inspector. Unter
/// OVERLAY_BELOW: inspector_overlay = true, Inspector liegt rechts über Work und ist um
/// (1 − inspector) × Breite nach rechts verschoben; sonst nimmt er Work die Breite × inspector weg.
pub fn regions(screen: Rect, inspector: f32, log: f32, log_wanted: f32) -> Regions;

// header.rs (T10)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LaunchState { Ready, Blocked(&'static str), Running { done: usize, total: usize } }
pub struct HeaderModel { pub tray_running: bool, pub dirty: bool, pub update: Option<update::Version>, pub launch: LaunchState }
pub struct HeaderOutput { pub actions: Vec<Action>, pub palette_anchor: Rect }
pub fn show(ui: &mut egui::Ui, model: &HeaderModel) -> HeaderOutput;

// navigation.rs (T10)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page { #[default] Workspace, Displays, Settings }
pub struct NavModel<'a> { pub workspaces: &'a [View], pub selected: usize, pub page: Page }
pub fn show(ui: &mut egui::Ui, model: &NavModel) -> Vec<Action>; // SelectWorkspace, NewWorkspace, ShowDisplays, ShowSettings

// footer.rs (T10)
#[derive(Clone, Debug, PartialEq)]
pub enum FooterStatus {
    Ready, Unsaved,
    Running { name: String, done: usize, total: usize },
    Last { time: String, summary: String, ok: bool },
}
pub struct FooterModel { pub status: FooterStatus, pub log_open: bool, pub retry: usize }
pub fn show(ui: &mut egui::Ui, model: &FooterModel) -> Vec<Action>; // ToggleEventLog, RetryFailed

// pages.rs (T10)
pub struct DisplaysModel<'a> { pub backend: Backend, pub monitors: &'a [Monitor], pub display_error: Option<&'a str>, pub identifying: bool }
pub fn displays(ui: &mut egui::Ui, model: &DisplaysModel) -> Vec<Action>; // Identify, RefreshDisplays
pub struct SettingsModel<'a> { pub appearance: Appearance, pub snap: bool, pub autostart: bool, pub layouts_path: &'a std::path::Path, pub version: &'a str, pub reduced_motion: bool }
pub fn settings(ui: &mut egui::Ui, model: &SettingsModel) -> Vec<Action>; // SetAppearance, ToggleSnap, ToggleAutostart

// workspace.rs (T10, K8)
pub struct TitleModel<'a> {
    pub name: &'a mut String, pub hotkey: &'a mut String, pub recorder: &'a mut Recorder,
    pub focus_name: bool, pub drawing: bool, pub has_zones: bool, pub has_monitors: bool, pub identifying: bool,
}
pub struct TitleOutput { pub changed: bool, pub actions: Vec<Action> } // DrawZone, AlignEdges, Identify, DuplicateWorkspace, DeleteWorkspace
pub fn title_row(ui: &mut egui::Ui, model: TitleModel) -> TitleOutput;
#[derive(Clone, Debug, PartialEq)]
pub enum Hint { Overlap, MissingDisplay { display: String, zones: Vec<usize> }, DisplayError(String), Feedback(String) }
pub fn hints(ui: &mut egui::Ui, hints: &[Hint]) -> Vec<Action>;   // MissingDisplay → ReassignZone(zones[0])
pub fn empty_zones(ui: &mut egui::Ui) -> Vec<Action>;              // DrawZone
pub struct FirstRunModel { pub backend: Backend, pub connected: bool, pub autostart: bool }
pub fn first_run(ui: &mut egui::Ui, model: &FirstRunModel) -> Vec<Action>; // NewWorkspace, ToggleAutostart, RefreshDisplays
/// Teilt die Arbeitsfläche unter Titel/Hinweisen: Tabelle 40 + 32 × zones, Karte den Rest, Karte min. 240.
pub fn split(rect: Rect, zones: usize) -> (Rect, Rect); // (map, sequence)

// sequence.rs (T8, K10)
pub struct SequenceOutput { pub changed: bool, pub delete: Option<usize> }
pub fn show(
    ui: &mut egui::Ui, view: usize, zones: &mut Vec<Zone>, selected: &mut Option<usize>,
    states: &[Option<ZoneState>], monitors: &[Monitor], reorder: bool,
) -> SequenceOutput;
fn reorder(zones: &mut Vec<Zone>, selected: &mut Option<usize>, from: usize, slot: usize) -> bool; // wörtlich aus zone_list

// zone_editor.rs (T9, K11)
pub struct EditorModel<'a> {
    pub view: usize, pub index: usize, pub zone: &'a mut Zone, pub monitors: &'a [Monitor],
    pub applications: &'a [InstalledApp], pub applications_loading: bool,
    pub open_advanced: bool, pub focus_display: bool, pub overlay: bool,
}
#[derive(Default)]
pub struct Outcome { pub changed: bool, pub delete: bool, pub choose_application: bool, pub close: bool }
pub fn edit(ui: &mut egui::Ui, model: EditorModel) -> Outcome;
/// compat(T12): alte Signatur, ruft edit(..) mit applications_loading false, focus_display false, overlay false.
pub fn show(ui, view, index, zone, monitors, applications, open_advanced) -> Outcome;

// inspector.rs (T9)
/// Zeichnet den Inspector-Rahmen in `rect` (bg_surface, 1 px border_subtle links, Innenabstand 20,
/// vertikale ScrollArea). overlay: egui::Area (Order::Foreground, Id "inspector-overlay") an rect.min.
/// Rückgabe true = Schließen gewünscht (nur overlay: Klick außerhalb des Rechtecks).
pub fn show(ui: &mut egui::Ui, rect: Rect, overlay: bool, add_contents: impl FnOnce(&mut egui::Ui)) -> bool;

// canvas.rs (T7)
pub struct Canvas {
    pub drawing: bool, pub snap_enabled: bool, pub feedback: Option<String>,
    pub status: Vec<Option<ZoneState>>,   // Typwechsel (B3), von T7 in dashboard.rs nachgezogen
    pub delete_request: Option<usize>,    // Delete auf fokussierter Zone; T12 bestätigt und leert
    // privat wie heute
}
pub fn show(&mut self, ui: &mut egui::Ui, monitors: &[Monitor], view: &mut View, selected: &mut Option<usize>) -> bool; // unverändert
pub fn has_overlaps(view: &View) -> bool;   // unverändert
pub fn align(&mut self, view: &mut View) -> bool; // unverändert
/// Rein: Pfeiltaste verschiebt um step (resize=false) bzw. ändert Breite/Höhe um step (resize=true);
/// Ergebnis bleibt in 0..=1, Breite/Höhe ≥ 0.01. Andere Tasten → bounds unverändert.
pub fn nudge(bounds: Bounds, key: egui::Key, resize: bool, step: f32) -> Bounds;
pub const NUDGE_STEP: f32 = 0.01;
```

### 1.8 T12: Zusammenbau in `Dashboard`

Neue Felder (Namen bindend für Tests): `page: Page`, `palette: Option<CommandPalette>`, `events: EventLog` (ersetzt `log: Vec<String>`), `show_log: bool` (bleibt), `cancel: Option<Arc<AtomicBool>>`, `reports: Receiver<Report>` (je Launch neu, `report_tx` entfällt, B5), `last_launch: Option<(String, String, bool)>` (Zeit, Summary, ok), `inspector_dismissed: bool`, `focus_display: bool`, `focus_name: bool`, `confirm_delete_zone: Option<usize>`, `reduced_motion: bool`, `theme_rx: Receiver<(Option<Theme>, bool)>`.

`fn run(&mut self, action: Action, ctx: &egui::Context)` führt jede Aktion aus; Header, Navigation, Toolbar, Hinweise, Fußzeile, Seiten, Palette und `actions::shortcut_action` liefern nur Aktionen. Pro Frame in dieser Reihenfolge: `poll` → Kürzel (wenn nicht `hotkey_recorder.is_recording()`) → Esc-Kette (B9) → `layout::regions` → Header, Nav, Work bzw. Seite, Inspector, Log, Fußzeile (in dieser Reihenfolge erzeugt, für die Tab-Reihenfolge) → Palette → Dialoge → App-Picker → gesammelte Aktionen ausführen. Repaint: `request_repaint_after(100 ms)` wie heute, zusätzlich `request_repaint_after(16 ms)` nur, solange `run.placing()` und nicht `reduced_motion`. Theme-Worker sendet `(theme::system_theme(), os::accessibility::reduced_motion())`; Empfang ruft `theme::set_reduced_motion`. `main.rs`: `with_inner_size([1280.0, 800.0])`, `with_min_inner_size([tokens::WINDOW_MIN.0, tokens::WINDOW_MIN.1])`.

---

## 2. Blocker

**B1 — Toter Code bricht `clippy -D warnings` nach Welle 1 und 2.** HerdCtrl ist eine reine Binary (`src/main.rs`, kein `lib.rs`); `pub` schützt nicht vor `dead_code`. Alles, was Welle 1/2 baut und erst T12 verdrahtet (Icons, Bausteine, Actions, Palette, EventLog, Clock, Accessibility, Header …), erzeugt Warnungen → rote Welle. **Fix:** Regel R-dead (§1): `#![allow(dead_code)] // design-v1: wired in T12` je betroffener Datei; T12 entfernt alle und räumt auf. Gilt auch für `theme.rs`, `launch_run.rs`, `canvas.rs` (`delete_request`), `zone_editor.rs` (`edit`-Felder), `hotkey_input.rs` (`parts`, `start`).

**B2 — Theme-Umbau bricht acht Aufrufer-Dateien, die erst in Welle 2/3 dran sind.** `canvas.rs`, `zone_list.rs`, `zone_editor.rs`, `app_picker.rs`, `hotkey_input.rs`, `identify.rs`, `launch_run.rs`, `dashboard.rs` (≈ 60 Feldzugriffe wie `p.muted`, `p.border`, dazu `Tone`, `pill`, `kbd`, `caps`, `strong*`, `button`, `primary(ui, &str)`, `primary_enabled`, `logo`, `appearance_icon`, `search_icon`, `dot`). Außerdem kollidiert die Spec-Signatur `primary(ui, icon, text, enabled)` mit dem alten `primary(ui, &str)`. **Fix:** `LegacyRoles` hinter `Deref` (Feldzugriff löst automatisch auf) plus alle alten Funktionen als `compat(T12)` (§1.1); die neuen Bausteine heißen `primary_button`, `secondary_button`, `toolbar_button`, `ghost_button`, `danger_button` (keine Namenskollision). T12 löscht den Kompat-Block in `theme.rs`.

**B3 — API-Brüche in `dashboard.rs` zwischen den Wellen.** T3 ändert `launcher::launch` (dashboard.rs:343), `ZoneState::Pending` (dashboard.rs:1143) und entfernt `badge` (dashboard.rs:1317); T7 ändert den Typ von `Canvas::status`. `dashboard.rs` gehört erst T12. **Fix:** eng begrenzte Kompat-Rechte:
- T3 (Welle 1a) darf in `src/ui/dashboard.rs` nur ändern: den Aufruf in `fn launch` zu `launcher::launch(subset, self.report_tx.clone(), Arc::new(AtomicBool::new(false)))` (+ Imports), in `status_chip` den Arm `ZoneState::Waiting | ZoneState::Placing => ("…", Tone::Muted)`, und in `ui` die Zuweisung `self.canvas.status = (0..run.states.len()).map(|i| run.state(i).map(|s| (launch_run::describe(s), if matches!(s, ZoneState::Failed(_)) { Tone::Danger } else { Tone::Muted }))).collect();`.
- T7 (Welle 2) darf nur diese eine Zuweisung durch `self.canvas.status = run.states.clone();` ersetzen.
- Alle anderen Welle-2-Tasks halten jede Signatur, die `dashboard.rs`, `dashboard/snapshots.rs` oder `dashboard/interactions.rs` benutzen, quellkompatibel (`zone_editor::show` als Wrapper, `AppPicker::{new, show, view, zone}`, `Choice`, `Identification`, `hotkey_input::{show, has_modifier, Recorder}`). `zone_list.rs` bleibt bis T12 bestehen (K10).

**B4 — Abhängigkeiten innerhalb von Welle 1.** `theme.rs` (T1) braucht den Typ `Icon` (T2) für `primary_button` usw.; `event_log::show` (T4) und `command_palette`/`hotkey_input` (T5) brauchen die neuen Palette-Felder und Bausteine (T1). Parallel im selben Arbeitsbaum kompiliert keiner von ihnen, bevor der andere fertig ist. **Fix:** Welle 0b (Orchestrator, mechanisch, ein Commit „Add the icon enum skeleton“): `icons.rs`-Skelett nach §1.2. Welle 1 wird geteilt: **1a** T1, T2, T3, T6; **1b** T4, T5 (nach grüner Prüfung von 1a). Siehe §4.

**B5 — Verspätete Reports landen nach Abort oder Neustart im falschen Lauf.** Heute teilen sich alle Läufe `report_tx`/`reports`; `launch()` leert nur bereits angekommene Meldungen (dashboard.rs:340). Nach einem Abort laufen die Zonen-Threads noch bis zum nächsten Abbruch-Punkt und melden `Failed("Aborted")` oder einen späten Erfolg; ein neuer Lauf mit gleichen Indizes würde diese Meldungen übernehmen. **Fix:** T12 legt je Launch einen neuen Kanal an (`let (tx, rx) = mpsc::channel(); self.reports = rx;`), Feld `report_tx` entfällt; Sendefehler des alten Laufs werden schon heute ignoriert (`let _ = events.send`). `LaunchRun::apply` übernimmt nur die erste finale Meldung je Zone (§1.4). Je Lauf ein eigenes `Arc<AtomicBool>`.

**B6 — Abort-Semantik unvollständig.** Spec/Recherche prüfen `cancel` nur in der Fenster-Schleife. Offen waren: Zonen, die am App-Lock warten (bis 5 s + Delay), Läufe hinter `VIEW_RUN`, noch nicht gestartete Prozesse, `settle` (1,75 s Nachplatzieren), der Wiederverwendungszweig. Ohne Festlegung startet ein Abort ggf. noch Programme oder verschiebt Fenster. **Fix:** Abbruch-Punkte 1–4 in §1.3: nach einem Abbruch wird **nichts mehr gestartet und nichts mehr bewegt**, jede offene Zone bekommt `Failed(ABORTED)`, kein Prozess wird beendet. In der UI setzt `Action::Abort` das Token, ruft `run.abort()` und schreibt `INFO` „Launch aborted. Started programs keep running.“

**B7 — Kontrast im hellen Theme.** Nachgerechnet (WCAG): hell `status_run #B87A00` auf `#FFFFFF` 3,6 : 1, auf `#F6F4EE` 3,3 : 1; hell `status_ok #1E8E4E` auf `#FFFFFF` 4,2 : 1. DESIGN verlangt Text ≥ 4,5 : 1, die Spec färbt aber Log-Tags (`OK`, `RUN`), Status-Wörter und den Update-Hinweis in diesen Farben; der geforderte Kontrasttest „alle Text/Grund-Paare beider Themen“ (P20) kann so nicht grün werden. Die Spec schließt Feinabstimmung des hellen Themes aus. **Fix:** Statusfarbe als Text nur über `theme::status_text(p, farbe)` (§1.1): im dunklen Theme bleibt die Farbe, im hellen fällt Text unter 4,5 : 1 auf `text_primary` zurück; die Farbe trägt dort ein 7-px-Punkt bzw. Icon davor (Log-Zeilen, Tabelle, Fußzeile; Update-Hinweis mit `Icon::Info` in `status_run`). Kontrasttest prüft für beide Themes: `text_primary`, `text_muted`, `text_danger` auf `bg_base`/`bg_surface`/`bg_raised` (muted auf raised nur ≥ 4,5, da DESIGN dort ≥ 12 px verlangt), `on_accent` auf `accent`, und `status_text(p, c)` für `c ∈ {status_ok, status_run, status_error}` auf `bg_surface` und `bg_base`. In `docs/design-system.md` als Abweichung nennen.

**B8 — Tastatur auf der Karte funktioniert so nicht.**
(a) egui vergibt die Tab-Reihenfolge in Erzeugungsreihenfolge; `Canvas::show` erzeugt Zonen je Monitor (canvas.rs:233-238), nicht in Zonenreihenfolge.
(b) `Sense::drag()` und `Sense::click()` enthalten `FOCUSABLE` (egui sense.rs:59-66); Resize-Griffe (heute einer, neu vier) und die Zeichenfläche `(name, "draw")` würden zu zusätzlichen Tab-Stopps.
(c) `consume_key(Modifiers::NONE, ArrowRight)` passt über `matches_logically` auch bei gedrücktem Shift; Shift-Größe und Alt-Freilauf wären nicht unterscheidbar.
(d) Zonen haben keinen zugänglichen Namen; der geforderte kittest-Test kann sie nicht finden.
(e) Ein Klick gibt in egui keinen Tastaturfokus.
**Fix (T7):** Monitore zuerst malen und die Zeichen-Interaktion anlegen, dann **eine** Schleife über `view.zones` in Indexreihenfolge (Monitor per Name nachschlagen) für Interaktion und Malerei; Griffe und Zeichenfläche mit `Sense::DRAG` (ohne `FOCUSABLE`), Zonen behalten `Sense::click_and_drag()` und Id `(index, "move")`. Bei Klick/Drag-Start `response.request_focus()`. Bei Fokus jedes Frame `ui.memory_mut(|m| m.set_focus_lock_filter(id, EventFilter { horizontal_arrows: true, vertical_arrows: true, tab: false, escape: false }))` (existiert, memory/mod.rs:888; wirkt ab dem zweiten Fokus-Frame). Tasten aus `input.events` (`Event::Key { key, pressed: true, modifiers, .. }`) lesen und `modifiers.shift`/`modifiers.alt` exakt auswerten; danach `nudge`, dann wie beim Ziehen `docking::move_zone`/`docking::resize` (bei `docking`-Ergebnis `None` bleibt die Zone stehen), außer Alt oder Snap aus. `response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, format!("Zone {} · {}", index + 1, title)))`. Fokusring über `theme::focus_ring` bei `response.has_focus()`. Delete bei Fokus → `delete_request = Some(index)`. Esc überlässt T7 egui (gibt den Fokus ab); während eines Zieh-Vorgangs bleibt Esc „zurücksetzen“ wie heute.

**B9 — Esc ist mehrfach belegt.** Spec: „Esc Abort/Schließen“; daneben schließen Palette, App-Picker, Modals, Overlay-Inspector mit Esc, Zonen geben den Fokus ab, der Recorder bricht ab, das Ziehen setzt zurück. Ohne Reihenfolge bricht ein Esc beim Schließen der Palette den Launch ab. **Fix (T12, Frame-Anfang, Taste nur bei Handlung verbrauchen):** 1. Recorder nimmt auf → nichts (Recorder). 2. Palette offen → Palette. 3. Modal/App-Picker offen → dort. 4. Irgendein Widget hat Fokus (`ctx.memory(|m| m.focused().is_some())`) → egui. 5. Canvas zieht → Canvas. 6. Overlay-Inspector offen → `inspector_dismissed = true`. 7. Launch läuft → `Action::Abort`. Sonst nichts.

---

## 3. Korrekturen

**K1 — Datei-Eigentum (ersetzt die Plan-Tabelle).** Siehe §4. Ergänzt bzw. korrigiert: `src/os/mod.rs` (Text „Lets HerdCtrl see monitors…“ → „Lets HerdCtrl see displays and move windows on Wayland.“) und `src/os/linux.rs:77`, `src/os/windows/monitors.rs:21,24` („No active X11 displays found“, „Could not list displays“, „No active displays found“) → T6; `src/core/monitor.rs` (`display_name` → `"Display {} · {}"`) → T11, weil `identify.rs:454` den Text prüft; `src/core/launcher/{gnome_tests,x11_tests,linux_matching_tests}.rs` → T3; `src/ui/sequence/tests.rs` neu → T8; `src/ui/zone_list.rs` + `src/ui/zone_list/` löschen → T12; `src/ui/theme.rs` in Welle 3 (Kompat-Block entfernen) → T12; `src/ui/mod.rs` → nur T12 (alle neuen Module sind seit Welle 0 deklariert; `zone_list` entfernen); `src/main.rs` → T12 (Welle 0 hat die Fenstergrößen anders als die Recherche nicht geändert); `Cargo.toml`/`Cargo.lock` → niemand; `assets/fonts/Inter*`, `JetBrainsMono*` löschen → T1; `src/tray/linux.rs:304` (Autostart-Kommentar „Global hotkeys for HerdCtrl workspaces“) → T3; `src/cli.rs` (`USAGE`: „Open the workspace editor“) → T6.

**K2 — `tokens.rs` ist nicht eingebunden.** `theme.rs` deklariert heute kein `mod tokens;`; die Datei wird nicht kompiliert. T1 fügt `pub mod tokens;` ein (Pfad `src/ui/theme/tokens.rs` stimmt für ein Nicht-`mod.rs`-Modul). `#![allow(dead_code)]` in `tokens.rs` bleibt (Kit-Datei).

**K3 — Schriftfamilien und Text-Styles.** Benannte `TextStyle::Name(..)` paniken, wenn ein Context sie nicht registriert hat (der Identify-Helfer ruft nur `install_fonts`). Regel: Code nutzt `Role::font()` (FontId) bzw. `theme::text(role, ..)`, nie `TextStyle::Name`. Die Familie `"strong"` entfällt; `strong_family()` (compat) liefert `semibold()`. Glyphentest: neuer `Context`, `install_fonts`, ein `ctx.run(RawInput::default(), |_| {})`, dann `ctx.fonts(|f| f.has_glyphs(&role.font(), "·×—…%→"))` für alle `Role` plus `FontId::new(14.0, medium()/bold())` (API vorhanden, epaint fonts.rs:518).

**K4 — Icon-Daten und Interpreter.** Bestand der 48 SVGs (nachgezählt, ohne Sprite): 40 `<path>`, 18 `<circle>`, 20 `<rect>` (Recherche nennt das Doppelte). Pfadbefehle: `M L H V S a h l v z` (kein `A`, `C`, `Q`). `eye.svg` beginnt mit `S` direkt nach `M` (erster Kontrollpunkt = aktueller Punkt) und wiederholt `S` implizit; implizite Parameterwiederholung muss für alle Befehle gehen (nach `M` folgen implizite `L`). Füllung **und** Strich können gleichzeitig gelten (`play.svg`: `fill="currentColor"` mit geerbtem Strich; `theme.svg`-Halbkreis: Füllung, `stroke="none"`). Daher `Prim::Path { d: &'static str, fill: bool, stroke: bool }`, `Prim::Circle { cx, cy, r, fill, stroke }`, `Prim::Rect { x, y, w, h, rx, fill, stroke }`. Gefüllte Formen sind konvex (Dreieck, Halbkreis, Rechtecke, Kreise) → `Shape::convex_polygon`, `rect_filled`, `circle_filled`. Tests: `every_icon_matches_its_svg` (jeder `d`, `circle`, `rect` der Datei kommt in der Tabelle vor, Anzahl stimmt, Fill/Stroke stimmt), `every_svg_has_an_icon` (Dateien in `assets/icons` ↔ `Icon::ALL`, über `env!("CARGO_MANIFEST_DIR")`), `every_path_parses` (≥ 2 Punkte, endliche Koordinaten in 0..=16).

**K5 — Disabled 40 %.** egui dimmt deaktivierte UIs selbst (`Ui::disable` setzt `fade_to_color`). Eigene Bausteine: Inhalt in `ui.add_enabled_ui(enabled, …)` (damit `on_disabled_hover_text` und AccessKit „disabled“ stimmen), gemalt mit `let mut painter = ui.painter().clone(); painter.set_fade_to_color(None); painter.set_opacity(0.4);` (beide API vorhanden, painter.rs:86/96). egui-Standardwidgets bleiben bei 50 % (R5).

**K6 — Bewegung.** `animate_bool_with_time_and_easing` nimmt `easing: fn(f32) -> f32` (context.rs:2864); `theme::ease` muss eine freie `fn` sein. Dauer 0 ist sicher (animation_manager.rs: nicht endliche Werte → Endwert). Reduzierte Bewegung liegt im Context (`set_reduced_motion`), damit Welle-2-Funktionen sie ohne Dashboard lesen. Inspector und Log schieben über `theme::animate(ctx, id, open, motion.panel)` → Öffnungsgrad an `layout::regions`. `Shape::dashed_line(path: &[Pos2], stroke, dash, gap) -> Vec<Shape>` existiert (epaint shape.rs:169); für ein Rechteck geschlossenen Pfad mit 5 Punkten übergeben und `painter.extend(..)`. Strich 4/3 px.

**K7 — Header-Rückgabe.** Die Palette braucht die Lage ihres Feldes; `header::show` liefert `HeaderOutput { actions, palette_anchor }` statt `Vec<Action>`. Header-Inhalt links → rechts: `Icon::Logo` 20 in `accent` + „HerdCtrl“ (Strong); Palettenfeld (Secondary-Optik, 34 hoch, 320–480 breit, `Icon::Search`, Platzhalter „Search actions…“ in `text_muted`, rechts Chip `Ctrl K`, Klick → `OpenPalette`, `widget_info` Label „Search actions“); rechts: Update-Hinweis nur bei `update`: Ghost mit `Icon::Info` und Text „Update to 0.2.0“ (Popup: Secondary „Update now“ → `UpdateNow`, Ghost „What's new“ → `ReleaseNotes`); Tray: Punkt `status_ok` + „Tray active“ (Tooltip „Global hotkeys run in the tray. Saving applies changes.“) bzw. Punkt `status_idle` + „Tray off“ + Ghost „Start“ → `StartTray`; bei `dirty` Secondary „Save“ + Chip `Ctrl S` → `Save`; Primary `Icon::Play` „Launch“ (Versalien) → `Launch`, deaktiviert mit `on_disabled_hover_text(blocker)`; laufend `Icon::Stop` „Abort · 2 / 6“ → `Abort`.

**K8 — `workspace.rs` ohne Closures.** Eine Funktion mit Closures für Karte und Tabelle erzeugt Borrow-Konflikte (`&mut view.name` im Modell und `&mut view` in der Karte). Daher getrennte Funktionen (§1.7); T12 ruft `title_row`, `hints`, dann `canvas.show` im Map-Rechteck und `sequence::show` im Tabellen-Rechteck aus `split`. Texte: Titel-Feld rahmenlos in Heading, Tooltip „Rename workspace“; Toolbar `toolbar_button(Icon::DrawZone, "Draw zone", selected = drawing)`, `toolbar_button(Icon::AlignEdges, "Align edges")` (nur mit Zonen), `toolbar_button(Icon::Identify, "Identify")` bzw. „Hide numbers“ während `identifying`, `icon_button(Icon::More, "More")` mit Popup: Ghost „Duplicate workspace“, Danger-Text „Delete workspace…“. Hinweise (je Zeile `Icon::Warning` 14 + `text_muted`): Overlap „Zones overlap. Use Align edges, or move and resize the dashed zones.“; MissingDisplay „Display {display} is not connected. {n} zone(s) cannot launch.“ + Ghost „Reassign“ (Singular „1 zone cannot launch.“, Plural „{n} zones cannot launch.“); DisplayError: Fehlertext; Feedback: Text der Karte. Leerer Workspace: „Draw a zone on a display to start.“ + Secondary „Draw zone“. Erststart-Karte: Titel „Create your first workspace“, Satz „A workspace is a set of windows you start together.“, Schritte (Backend aus `Backend::setup_step`, „New workspace“ als Secondary, „Start at login“) mit `Icon::Check` statt „✓“.

**K9 — `Page` und Navigation.** `Page` lebt in `navigation.rs` (Welle 2 braucht ihn, Dashboard importiert). `SelectWorkspace(i)` setzt immer auch `page = Workspace`. Einträge 36 hoch, `Sense::click()`, `widget_info` Label = Name; Zonenanzahl rechts in **Mono 12** (K15). Abschnitt `label` „Workspaces“, darunter Ghost `Icon::Plus` „New workspace“; leer: „No workspaces yet“ in `text_muted`. Unten Einträge `Icon::Monitors` „Displays“ und `Icon::Settings` „Settings“.

**K10 — Sequenz statt Umbenennung.** T8 legt `sequence.rs` und `sequence/tests.rs` neu an (`reorder` und die fünf Tests werden kopiert und auf 32-px-Zeilen umgestellt); `zone_list.rs` bleibt bis T12 (sonst bricht `dashboard.rs` in Welle 2). Spalten: `#` (Mono, 28), Application (Strong; leer: „Choose an app“ in `text_muted`; ohne App mit Befehl: „Custom command“; Terminal-Programm: „ · herdr“ in Mono `text_muted`), Display (`2 · DP-5`; nicht verbunden: `Icon::Warning` + `DP-5` in `text_muted`), Delay (`500 ms`, Mono, rechtsbündig, 72), Status (90: `—` ohne Lauf, sonst Punkt in Statusfarbe + `ZoneState::word()` über `status_text`; Waiting-Punkt `status_idle`, Placing `status_run`, Placed `status_ok`, Failed/Aborted `status_error`). Kopfzeile in Role::Label. `reorder == false` (Lauf aktiv) → kein Drag-Handle, kein Ziehen. Zeilen `Sense::click_and_drag()`, `widget_info` Label „Zone {n} · {Application}“; Delete auf fokussierter Zeile → `delete: Some(i)`.

**K11 — Inspector-Inhalt und Löschen.** Die Rückfrage gehört dem Dashboard (T12, Modal Id `delete-zone-dialog`: Titel „Delete zone {n}?“, Satz „The zone is removed when you save. Its application keeps running.“, Danger „Delete zone“, Secondary „Cancel“). `zone_editor` meldet nur `delete: true` (Danger „Delete zone…“). Bis T12 löscht das alte Dashboard weiterhin sofort (akzeptiert für die Übergangszeit). Titel „Zone {n}“ (Title), im Overlay `icon_button(Icon::Close, "Close")` → `close`. Felder und Labels: „Name“, „Application“ (Karte mit Name, Beschreibung; Ghost „Change“; nicht installiert = `zone.application` gesetzt, nicht in `applications`, `!applications_loading`: Id in Mono, Rahmen `status_error`, Text „Not installed“ in `text_danger`), „Program in terminal“ (Mono), „Display“ (ComboBox „Display {n} · {name} · {w} × {h}“; `focus_display` → `request_focus` einmal), „Geometry · % of work area“ (vier `number_field` X Y W H, Format `{:.0} %`, Parser wie heute mit `%`), px-Zeile `"{x}, {y} · {w} × {h} px"` (Mono, `text_muted`), „Delay“ (`number_field`, 0..=60000, Suffix „ ms“), Abschnitt „Advanced“ (CollapsingHeader; „Custom command“ Mono, Checkbox „Run in terminal“). `Action::ReassignZone(i)` → `selected_zone = Some(i)`, `page = Workspace`, `inspector_dismissed = false`, `focus_display = true`.

**K12 — Lebenszyklus der Launch-Zustände.** Indizes in `LaunchRun` gelten nur, solange sich die Zonenliste nicht ändert. Während `run.is_running()`: Sequenz ohne Ziehen, `DeleteZone`, `DeleteWorkspace` und Zonen-Delete deaktiviert (`enabled == false`, Grund im Tooltip „Wait for the launch to finish or abort it“). Nach Laufende bleiben Placed/Failed sichtbar, bis der Workspace des Laufs geändert wird (jede Änderung, die `dirty` setzt) oder ein neuer Launch startet; dann `self.run = None`. Die Fußzeile nutzt `last_launch` (gesetzt beim Laufende), nicht `run`. Retry nur, solange `run` besteht.

**K13 — Wörtliche Zusammenfassungen.** `summary()`: alle platziert `"6 of 6 placed in 5.0 s"`; mit Fehlern `"4 of 6 placed, 2 failed in 7.3 s"`; mit Abbruch `"3 of 6 placed, 3 aborted in 2.1 s"`; beides `"3 of 6 placed, 1 failed, 2 aborted in 2.1 s"` (failed zählt ohne Aborted; Sekunden `{:.1}`). Fußzeile: `Running` → Punkt `status_run` + „Launching {name} · {done} / {total}“; `Unsaved` → Punkt `status_idle` + „Unsaved changes“; `Last` → Punkt `status_ok` bzw. `status_error` + „{time} · {summary}“; `Ready` → Punkt `status_idle` + „Ready“. Vorrang: Running > Unsaved > Last > Ready. Rechts Ghost `Icon::Log` „Show event log“/„Hide event log“; davor bei `retry > 0` und nicht laufend Secondary „Retry {n} failed“ (n = `failed().len()`, inkl. Aborted).

**K14 — Event-Log-Quellen (T12, wörtlich).** Launch-Start `RUN` „Launching {workspace} · {n} zones“ (1: „1 zone“); `Placing` `RUN` „{zone} placing…“; `Arranged` `OK` „{zone} placed (window was already open)“; `Opened` `OK` „{zone} placed in {s:.1} s“; `Failed(ABORTED)` → kein Eintrag je Zone, stattdessen beim Abort `INFO` „Launch aborted. Started programs keep running.“; `Failed(e)` `ERR` „{zone}: {e}“; `zone == None` `ERR` „{e}“; Laufende `OK`/`ERR` `summary()`. Save ok `INFO` „Workspaces saved. The tray applies the hotkeys.“; Save mit Tray-Fehler `ERR` „Workspaces saved, but the tray could not start, so hotkeys are inactive: {e}“; Save-Fehler `ERR` „Save failed: {e}“; Hotkey-Validierung `ERR` wie heute („Invalid hotkey for {name}. Example: Super+Shift+KeyD“, „Hotkey for {name} needs at least one modifier ({SUPER_LABEL}, Ctrl, Alt or Shift)“) und Log öffnen. Tray-Startfehler `ERR` „Tray could not start: {e}“; Updater `INFO` „Updater opened in a terminal“ / `ERR` „Updater could not start: {e}“; Release-Notes-Fehler `ERR` „Release notes could not open: {e}“; Identify `INFO` „Display numbers shown for 5 seconds: {liste}“ / `ERR` „Could not identify displays: {e}“; Display-Fehler `ERR` Fehlertext; Appearance-Fehler `ERR` „Appearance not saved: {e}“; Autostart-Fehler `ERR` „Start at login not changed: {e}“; Start `INFO` „Ready“. Bei `ERR` außerhalb eines Laufs öffnet sich das Log nicht automatisch, außer bei Save-Fehlern (wie heute).

**K15 — „text_muted nie auf bg_raised unter 12 px“.** Betroffen: Zonenanzahl in der Navigation (Caption 11 auf aktivem/hover `bg_raised`) und Zonennummer auf Idle-Zonen (`bg_raised`). Beide in Mono 12. Hotkey-Chips (Caption 11) nie auf `bg_raised` legen.

**K16 — Griffe an vier Ecken.** Neue Ids `(index, "resize")` (unten rechts, unverändert für die Tests), `(index, "resize-nw")`, `(index, "resize-ne")`, `(index, "resize-sw")`, je 10 × 10 an der Ecke, `Sense::DRAG`, nach der Move-Interaktion angelegt. Für alle Ecken: gegenüberliegende Ecke fix, mit Snap `docking::draw(fix, zeiger, &neighbours, size)`, ohne Snap `from_points` begrenzt auf 0..=1; Mindestgröße 0.01. Griffpunkte 6 px nur bei Auswahl. `canvas/docking.rs` bleibt sonst unverändert.

**K17 — Palette: Liste, Labels, Filter.** Reihenfolge von `all()`: Launch, Abort, RetryFailed, Save, NewWorkspace, DuplicateWorkspace, RenameWorkspace, DeleteWorkspace, RecordHotkey, SelectWorkspace(0..n), DrawZone, AlignEdges, ChooseApplication, DeleteZone, Identify, RefreshDisplays, ToggleEventLog, ShowWorkspace, ShowDisplays, ShowSettings, ToggleSnap, ToggleAutostart, SetAppearance(System), SetAppearance(Dark), SetAppearance(Light), StartTray, UpdateNow, ReleaseNotes. Labels: „Launch {name}“ (ohne Workspace „Launch“), „Abort launch“, „Retry {n} failed“, „Save“, „New workspace“, „Duplicate workspace“, „Rename workspace“, „Delete workspace…“, „Record hotkey“, „Switch to {name}“, „Draw zone“/„Stop drawing“, „Align edges“, „Choose application…“, „Delete zone…“, „Identify displays“/„Hide display numbers“, „Refresh displays“, „Show event log“/„Hide event log“, „Show workspace“, „Show displays“, „Show settings“, „Turn off snap to edges“/„Turn on snap to edges“, „Turn off start at login“/„Turn on start at login“, „Use system appearance“, „Use dark appearance“, „Use light appearance“, „Start tray“, „Update now“, „What's new“, „Search actions“ (OpenPalette), „Reassign zone {i+1}“. Kürzel: OpenPalette Ctrl K, Save Ctrl S, Launch Ctrl Enter, Abort Esc, NewWorkspace Ctrl N, DrawZone Ctrl D, ToggleEventLog Ctrl L, ShowSettings Ctrl ,, SelectWorkspace(i < 9) Ctrl {i+1}, DeleteZone Delete. Verfügbarkeit u. a.: Launch = `selected.is_some() && launch_blocker.is_none() && !running`; Abort = `running`; RetryFailed = `failed > 0 && !running`; Save = `dirty`; DeleteZone/ChooseApplication = `zone_selected.is_some()` (DeleteZone zusätzlich `!running`); Identify/RefreshDisplays = `has_monitors || identifying` bzw. immer; StartTray = `!tray_running`; UpdateNow/ReleaseNotes = `update`; SetAppearance(a) = `appearance != a`. Filter: Abfrage in Kleinbuchstaben in Wörter zerlegen; jedes Wort muss Teilstring von „{label} {group}“ (klein) sein, sonst raus. Rang 0, wenn jedes Wort einem ganzen Label-Wort gleicht; Rang 1, wenn jedes Wort Präfix eines Label-Worts ist; sonst Rang 2; stabil in `all()`-Reihenfolge. Leere Abfrage = alle. Damit liefert `log` zuerst „Show event log“ (vor „Turn on start at login“). Markierung startet auf dem ersten aktivierten Treffer, Up/Down laufen über alle Zeilen (vor dem TextEdit verbrauchen), Enter auf deaktivierter Zeile tut nichts, Esc und Klick außerhalb schließen, kein Treffer: „No matching action“. `Ctrl K` bei offener Palette schließt sie.

**K18 — Tests und Snapshots.** Snapshots deterministisch: Log-Einträge mit `push_at("12:04:31", …)`, `theme::set_reduced_motion(ctx, true)` im Harness (statischer Puls), Lauf-Zustände über `LaunchRun::apply`. `get_by_label` verlangt genau einen Treffer: „Draw zone“ steht im leeren Workspace doppelt (Toolbar und Leerzustand), in Tests `get_all_by_label(..).next()` nutzen. `Harness::run()` endet nur ohne Sofort-Repaint; der 16-ms-Repaint ist ein verzögerter und bricht das nicht. kittest-Texteingabe in das fokussierte Palettenfeld über `harness.input_mut().events.push(egui::Event::Text("log".into()))` (nicht `get_by_role(Role::TextInput)`: auch das Namensfeld des Workspaces ist ein TextInput, `get_by_role` verlangt genau einen Treffer), Fokus auf Zonen über `get_by_label("Zone 1 · Zen Browser").focus()` (AccessKit-Focus, egui memory/mod.rs:610). Pflichttests T12: `ctrl_k_log_enter_opens_the_event_log`, `arrow_right_moves_the_focused_zone_by_one_percent`, `escape_closes_the_palette_without_aborting`, `abort_marks_open_zones_aborted_and_shows_launch_again`, `new_workspace_adds_and_starts_drawing` (ersetzt `plus_adds_a_view…`, Label „New workspace“), `delete_workspace_goes_through_more_and_a_confirmation` (Labels „More“, „Delete workspace…“, „Delete workspace“), `delete_zone_asks_first`, `inspector_is_an_overlay_below_1100`, bestehende `ctrl_s_saves…` und `picker_moves…` angepasst. Snapshot-Zustände (je dunkel und hell): editor, launching, failed, aborted, picker, recording, update-available, first-run, empty-workspace, palette-open, log-open, overlay-960 (960 × 600), displays, settings, icons (alle 48 in 16 und 20 px).

**K19 — Wording-Treffer, die der Plan übersah.** `app_picker.rs:146` „In your views“ → „In your workspaces“ (T11); Tray „Edit layouts…“ → „Edit workspaces…“ und „No views yet“ → „No workspaces yet“ (T3, Tests tray.rs:689-740 mitziehen); `config.rs:98` „A workspace needs a name“ (T6); `os/gnome/hotkeys.rs:101` und `controller.mjs:78,80` „Workspace {n}: …“ (T6); `cli.rs` `USAGE` „Open the workspace editor“ (T6). Launcher-Text behält „is disconnected“ (Linux-Tests prüfen das).

**K20 — Identify-Fenster.** T11 ersetzt die Literale in `identify.rs:379-401` durch `theme::dark()`-Rollen (Fläche `bg_base`, Rahmen 2 px `accent`, Nummer `accent` in `Role::Heading`-Familie bei Größe wie heute, Text `text_primary`, Unterzeile `text_muted`); Linux-Live-Test bleibt `#[ignore]` und unverändert in der Logik.

**K21 — Reduzierte Bewegung erkennen.** Einmal beim Start auf dem Theme-Worker (wie `system_theme`, keine Live-Aktualisierung in Stufe 1; Handbuch sagt „beim Start gelesen“). Windows: `SPI_GETCLIENTAREAANIMATION` liefert „Animationen an“ (Feature `Win32_UI_WindowsAndMessaging` ist aktiv; `SystemParametersInfoW` gibt `windows_core::Result<()>`). Linux: `ReadOne` wie in `theme.rs:520-537`, Wert als `bool` aus `OwnedValue`; jeder Fehler (kein Portal, X11 ohne GNOME) → `false`. Test: reine Abbildungsfunktion `reduced_from_enable_animations(Option<bool>) -> bool` bzw. `reduced_from_client_area_animation(Option<bool>) -> bool`.

**K22 — Worker für Aktionen.** `UpdateNow` wie heute auf einem Thread (`update::launch_updater` blockiert); `ReleaseNotes` und `StartTray` bleiben die heutigen nicht blockierenden Spawns; `Identify` über `Identification` wie heute; `RefreshDisplays` über `refresh()`. Nach `StartTray` `tray_checked` zurücksetzen wie heute. `tray::autostart_enabled()` bleibt im 2-s-Takt (bestehend, kein neuer Aufruf).

**K23 — Overlay-Inspector.** Unter 1100 px: sichtbar, wenn `selected_zone.is_some() && !inspector_dismissed`. Schließen über Close-Icon, Esc (B9) oder Klick außerhalb → `inspector_dismissed = true`. Jede neue Zonenwahl (Karte, Tabelle, Reassign) setzt `inspector_dismissed = false`. Docked (≥ 1100) ignoriert `inspector_dismissed`.

**K24 — Seiten (wörtlich).** Displays: Titel „Displays“ (Heading); Abschnitt `label` „Session“ mit `Backend::label()`, `setup_step(connected)` (Titel Strong, Text `text_muted`), `bridge_pill()` falls vorhanden; Display-Fehler mit `Icon::Error` in `status_error` + Text `text_danger`; Buttons Secondary „Identify displays“ (`Identify`) und „Refresh displays“ (`RefreshDisplays`); Tabelle (`label`-Kopf) `#`, Name, Resolution (`1920 × 1200`), Scale (`{:.0} %` aus `scale × 100`), Work area (`{w} × {h}` aus `usable()`), Position (`{x}, {y}`), alles Mono; darunter `Backend::reserved_area_hint()` in `text_muted`. Settings: Titel „Settings“; `label` „Appearance“ mit drei `toolbar_button` „System“, „Dark“, „Light“ (selected = aktuell); `label` „Behaviour“ mit Checkboxen „Snap to edges“ und „Start at login“ (Tooltips wie heute); `label` „Files“ mit „Layouts file“ + Pfad (Mono, wählbar) und „Version“ + `cli::version_line()`; `label` „Motion“ mit „Reduced motion: on (system)“ bzw. „Reduced motion: off (system)“.

**K25 — Zonendarstellung (wörtlich).** Idle: 1 px `border_strong`, Füllung `bg_raised`, Nummer Mono 12 `text_muted` oben links, App-Name Strong. Selected: 2 px `accent`, `accent_soft`, Maße `"{w} × {h} px"` Caption unten rechts, Griffpunkte. Pending (Waiting): 1 px gestrichelt `border_strong`, keine Füllung, Caption „Waiting“. Placing: 2 px `accent`, `pulse_fill`, Caption „placing…“. Placed: 2 px `status_ok`, `status_ok_soft`, `Icon::Check` 14 in `status_ok` + Caption „Placed“. Failed: 2 px `status_error`, `status_error_soft`, `Icon::Error` 14 + Kurzgrund (≤ 40 Zeichen, sonst gekürzt mit „…“) in `text_danger`; Aborted zeigt „Aborted“. Überlappung (nur ohne Launch-Zustand): 1 px gestrichelt `border_strong` mit `bg_raised`. Launch-Zustand bestimmt Rahmen/Füllung, Auswahl ergänzt nur Maße und Griffe. Monitor-Beschriftung `"{n} · {name} · {w} × {h}"` (Caption, `text_muted`), Monitorfläche `bg_base`, Rahmen 1 px `border_subtle`, Radius 6, Taskleiste `hatch(.., border_subtle)`. Leere Monitorliste: „No displays available. Check the event log, then Refresh displays.“ Kein Gold-Nummern-Badge mehr.

**K26 — Toolbar-Taste „Refresh displays“.** Die Spec nimmt sie aus der Toolbar (P8) und setzt sie auf die Displays-Seite und in die Palette; dabei bleibt es. Die Erststart-Karte bietet sie zusätzlich (GNOME-Hinweis „…then Refresh displays“ in `Backend::setup_step`).

**K27 — Hilfsfunktionen im Dashboard.** `hotkey_chip_label` und ihr Test ziehen nach `hotkey_input::parts` um (T5 übernimmt den Test sinngemäß: `parts("Super+Alt+KeyW") == [SUPER_LABEL, "Alt", "W"]`, `parts("Ctrl+ArrowUp") == ["Ctrl", "ArrowUp"]`); T12 löscht die Dashboard-Kopie. Standardname neuer Workspaces „Workspace {n}“. Dialog „Delete workspace “{name}”?“ mit Satz „Its zones and hotkey are removed when you save.“, Danger „Delete workspace“, Secondary „Cancel“; Close-Dialog „Save your workspaces before closing?“ mit Secondary „Save and close“, „Discard“, Ghost „Keep editing“ (kein Gold im Modal).

---

## 4. Wellen (bindend)

| Welle | Task | Eigene Dateien | Pflichtpunkte |
|---|---|---|---|
| 0b | Orchestrator | `src/ui/icons.rs` (Skelett §1.2, mit `#![allow(dead_code)] // design-v1: wired in T12`) | B4 |
| 1a | T1 Theme | `src/ui/theme.rs`, `src/ui/theme/tokens.rs`, `assets/fonts/` (Inter*, JetBrainsMono* löschen) | P1, P2, P4, P17 (Motion, ease), B2, B7, K2, K3, K5, K6 |
| 1a | T2 Icons | `src/ui/icons.rs` | P3, K4 |
| 1a | T3 Launcher | `src/core/launcher.rs`, `src/core/launcher/*.rs` (Tests), `src/ui/launch_run.rs`, `src/tray.rs`, `src/tray/linux.rs`, `src/tray/windows.rs`; **nur** die drei Stellen aus B3 in `src/ui/dashboard.rs` | P13, P18 (Tray, Launcher), B3, B6, K13, K19 |
| 1a | T6 Wording | `src/core/config.rs`, `src/os/gnome/hotkeys.rs`, `gnome-extension/**`, `src/cli.rs`, `src/os/mod.rs` (nur Text), `src/os/linux.rs` (nur Fehlertext), `src/os/windows/monitors.rs` (nur Fehlertexte) | P18, K1, K19 |
| 1b | T4 Log, Uhr, Bewegung | `src/ui/event_log.rs`, `src/os/clock.rs`, `src/os/accessibility.rs` | P14 (Modell, Anzeige), P17 (Erkennung), K21 |
| 1b | T5 Actions, Palette | `src/ui/actions.rs`, `src/ui/command_palette.rs`, `src/ui/hotkey_input.rs` | P15, P19 (Recorder), K17, K27 |
| 2 | T7 Karte | `src/ui/canvas.rs`, `src/ui/canvas/tests.rs`, `src/ui/canvas/docking.rs`; **nur** die Zeile aus B3 in `src/ui/dashboard.rs` | P9, P10, B8, K16, K25 |
| 2 | T8 Sequenz | `src/ui/sequence.rs`, `src/ui/sequence/tests.rs` (neu) | P11, K10 |
| 2 | T9 Inspector | `src/ui/zone_editor.rs`, `src/ui/inspector.rs` | P12, K11, K23 (Rahmen) |
| 2 | T10 Rahmen | `src/ui/header.rs`, `src/ui/navigation.rs`, `src/ui/footer.rs`, `src/ui/pages.rs`, `src/ui/layout.rs`, `src/ui/workspace.rs` | P5–P8, P14 (Fußzeile), P16, K7, K8, K9, K13, K24, K26 |
| 2 | T11 Nebenflächen | `src/ui/app_picker.rs`, `src/ui/identify.rs`, `src/core/monitor.rs` (nur `display_name`) | P19, K19, K20 |
| 3 | T12 Integration | `src/ui/dashboard.rs`, `src/ui/dashboard/**` (Aufteilung in Untermodule erlaubt, z. B. `run.rs`, `keys.rs`, `dialogs.rs`), `src/ui/mod.rs`, `src/main.rs`, `src/ui/zone_list.rs` + `src/ui/zone_list/` (löschen), `src/ui/theme.rs` (nur Kompat-Block löschen), `src/ui/launch_run.rs` (nur Unbenutztes löschen), dazu in allen Dateien die Zeilen `wired in T12` und `compat(T12)` | P5–P20 (Zusammenbau), B1, B5, B9, K11–K14, K18, K22, K23, K27 |
| 4 | T13 Handbücher | `docs/manual.md`, `docs/handbuch.md` | P21 |
| 4 | T14 Übrige Doku | `README.md`, `CHANGELOG.md`, `CHANGELOG.en.md`, `docs/design-system.md`, `docs/images/README.md`, `.claude/skills/run-app/SKILL.md` | P21, B7 (Abweichung dokumentieren) |
| 4 | Orchestrator | `docs/images/*.png` (`render_docs_screenshots`), `VALIDATION.md` | P20 (ansehen), P21 (Messung) |

Keine Datei gehört zwei Tasks derselben Welle. Die Kompat-Stellen in `dashboard.rs` (T3 in 1a, T7 in 2) liegen in verschiedenen Wellen. Nach jeder Welle (1a, 1b, 2, 3, 4): `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` auf Windows und `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`.

---

## 5. Abnahme

| V | Pflichtpunkt | Prüfbar durch |
|---|---|---|
| V1 | P1 Tokens | `Palette` hat nach T12 genau die 20 Felder (kein `legacy`, kein `Deref`); `rg "from_rgb|from_gray|from_black_alpha|Color32::(WHITE|BLACK)" src --glob '!src/ui/theme*'` leer; Test `palettes_match_tokens` vergleicht jedes Feld mit `tokens::{dark,light}`; Kontrasttest nach B7 grün für beide Themes. |
| V2 | P2 Schriften | `assets/fonts` enthält nur die fünf Plex-Dateien und zwei OFL-Lizenzen; Test `fonts_cover_every_special_character` (K3) grün; `rg "[▶▢↻✓]" src` leer. |
| V3 | P3 Icons | Tests `every_icon_matches_its_svg`, `every_svg_has_an_icon`, `every_path_parses` grün; `Cargo.lock` unverändert; Snapshot `icons-dark/light` angesehen (keine verzerrten Bögen, `eye`, `refresh`, `theme`, `play` korrekt); jeder `icon_button` per `get_by_label` auffindbar (Test mit „More“ und „Close“). |
| V4 | P4 Bausteine | Alle Signaturen aus §1.1 vorhanden; Test `ease_is_monotonic_with_fixed_ends` (ease(0)=0, ease(1)=1, 100 Stützstellen nicht fallend); kein `Shadow` ≠ `NONE` in `visuals`; Radien 3/4/6; Fokusring im Snapshot sichtbar. |
| V5 | P5 Aufbau | Tests in `layout.rs`: 1280 × 800 → Header 68, Fußzeile 48, Nav 200, Inspector 270, Work ≥ 560; 960 × 600 → `inspector_overlay`; Log ≤ 40 % Höhe; `main.rs` 1280 × 800 / 960 × 600; Tab-Test: erste Tab-Taste fokussiert ein Header-Element, Nav-Einträge vor Karten-Zonen. |
| V6 | P6 Header | Snapshot editor: genau eine gefüllte Goldfläche (Launch); Save nur bei `dirty`; laufend „ABORT · n / m“ mit Stop-Icon; Update-Hinweis + Popup mit „Update now“/„What's new“; Tray aus → „Tray off“ + „Start“. |
| V7 | P7 Navigation | 36-px-Einträge, aktiv mit 3-px-Goldmarke; Test `new_workspace_adds_and_starts_drawing`; „Displays“/„Settings“ schalten `page`. |
| V8 | P8 Arbeitsfläche | Toolbar-Labels wörtlich (K8); `delete_workspace_goes_through_more_and_a_confirmation`; Hinweiszeilen für Überlappung und fehlendes Display mit „Reassign“; Leerzustände im Snapshot. |
| V9 | P9 Karte | Canvas-Tests (bestehende 12 + neue) grün; Ids `(i,"move")`, `(i,"resize")` unverändert; sechs Zustände im Snapshot launching/failed/aborted unterscheidbar mit Wort/Icon; Beschriftung „1 · DP-2 · 1920 × 1200“. |
| V10 | P10 Tastatur | Tests `nudge_*` (rein: verschieben, vergrößern, Ränder, Mindestgröße), kittest `arrow_right_moves_the_focused_zone_by_one_percent`, Tab-Reihenfolge = Zonenreihenfolge, Delete fragt nach (`delete_zone_asks_first`), Alt umgeht Einrasten. |
| V11 | P11 Sequenz | `sequence/tests.rs` (5 portierte Tests auf 32 px) grün; Ziehen gesperrt während eines Laufs; Status „—“ im Leerlauf. |
| V12 | P12 Inspector | Nur bei gewählter Zone sichtbar; Overlay unter 1100 (`inspector_is_an_overlay_below_1100`); „Not installed“ bei fehlender App; Delete mit Rückfrage. |
| V13 | P13 Launch/Abort | Tests `launch_run`: Waiting→Placing→Placed, erste finale Meldung gewinnt, `abort()` setzt offene Zonen auf Aborted, `summary()` für alle vier Formen (K13); Launcher-Test `abort_ends_waiting_zones_without_killing` über die herausgezogene Warte-Funktion (Token vorher gesetzt → `Err(ABORTED)` ohne Abfrage; nach zwei Abfragen gesetzt → `Err(ABORTED)` nach genau zwei); `rg "kill|TerminateProcess" src/core/launcher.rs` leer; Tray-Menütests mit „No workspaces yet“/„Edit workspaces…“. |
| V14 | P14 Fußzeile/Log | `EventLog`-Tests: Kappung 500, Reihenfolge, Tags; `format_hms(7, 5, 9) == "07:05:09"`; Fußzeilentexte nach K13; „Retry n failed“ nur nach Lauf mit Fehlern. |
| V15 | P15 Palette | `filter`-Tests (leer = alle, `log` → „Show event log“ zuerst, Teilwörter, keine Treffer); Kürzel-Chips „Ctrl K“, „Ctrl ,“; kittest `ctrl_k_log_enter_opens_the_event_log` und `escape_closes_the_palette_without_aborting`; jede Header-/Nav-/Toolbar-/Fußzeilen-Fläche liefert eine `Action` (Code-Review: keine Zustandsänderung außerhalb `run`). |
| V16 | P16 Seiten | Snapshots displays/settings; Texte nach K24; Appearance schreibt `ui.json` (bestehender Test). |
| V17 | P17 Bewegung | `reduced_from_*`-Tests; Dauern 0 bei `REDUCED`; 16-ms-Repaint nur bei `placing()` und nicht reduziert (Code-Review in `Dashboard::ui`); `reduced_motion()` nur im Worker (`rg "reduced_motion\(\)" src/ui` nur im Thread-Closure). |
| V18 | P18 Wording | `rg -i "\bviews?\b" src gnome-extension --glob '!*.json'` trifft nur Code-Bezeichner, Doc-Kommentare zum JSON-Schlüssel und `"views"`; `rg "\"[^\"]*Monitor[^\"]*\"" src/ui` leer; Doc-Kommentar an `View`. |
| V19 | P19 Nebenflächen | Snapshots picker/recording; Recorder zeigt Chip; Identify ohne Literale; `display_name` „Display n · name“ mit angepasstem Test. |
| V20 | P20 Tests | Alle bisherigen Tests laufen weiter oder sind namentlich ersetzt (K18); `render_ui_snapshots` gerendert, jedes Bild dunkel und hell angesehen (Orchestrator vermerkt es im Ledger). |
| V21 | P21 Doku/Messung | Beide Handbücher mit Kapiteln Oberfläche, Workspaces, Zonen/Tastatur, Launch-Sequenz/Abort, Command Palette, Event-Log, Displays, Settings, Schriften; `docs/design-system.md` neu inkl. B7/R5/R6/R7; Changelogs unter *Unveröffentlicht*; README Features + Galerie + OFL-Hinweis; `VALIDATION.md` mit Binärgröße (Windows lokal, Linux CI-Artefakt), Startzeit und RAM Windows, je Methode und Datum. |
| V22 | B5/B6 | Code-Review: neuer Kanal und neues Token je Launch; Abbruch-Punkte 1–4 vorhanden; nach Abort kein `spawn` und kein `position`. |
| V23 | Sicherheit/UI-Thread | Keine neuen Prozess-/D-Bus-/Sleep-Aufrufe im UI-Thread (R-ui-thread); PID-Prüfung, `Backend::position` und Wayland-Pfad unverändert (`git diff` auf `src/os/` zeigt nur Texte und die zwei neuen Dateien). |
