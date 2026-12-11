# App-Icons — Validierung

Stand 2026-12-09, Branch `feature/app-icons` (HEAD `2f311fd`, gestapelt auf `feature/windows-store-apps`). Prüf-Agent (Opus). Geprüft: `docs/superpowers/specs/2026-12-09-app-icons-design.md` (Spec), `.superpowers/sdd/windows-store-apps-research.md` §5–7, §11 B, §13 (Recherche), `AGENTS.md`, `PRD.md`, `CLAUDE.md`, `docs/design-system.md` und der Code (`src/core/applications.rs`, `src/core/applications/{linux,windows}.rs`, `src/core/applications/windows/apps_folder.rs`, `src/core/launcher.rs`, `src/core/launcher/{matching,linux_matching_tests}.rs`, `src/ui/dashboard.rs`, `src/ui/dashboard/{dialogs,interactions,run,snapshots}.rs`, `src/ui/{app_picker,zone_editor,theme,mod}.rs`, `src/ui/theme/tokens.rs`, `src/os/windows/mod.rs`, `src/os/mod.rs`, `src/os/linux.rs`, `src/main.rs`, `Cargo.toml`).

**Urteil: ready after corrections** — 7 Blocker (B1–B7, alle mit Fix), 18 Korrekturen (K1–K18), 0 offene Fragen. **Dieser Anhang ist bindend und geht Spec und Recherche vor.**

Ausgangslage (dieser Rechner, 2026-12-09): `cargo fmt --check` grün; `cargo clippy --all-targets --locked -- -D warnings` (Windows) und `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` grün; `cargo test --locked`: 321 bestanden, 11 ignoriert.

## 1. Belege (nicht geraten)

Alle Namen wurden in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/` nachgesehen und in zwei Wegwerf-Crates im Scratchpad kompiliert: `iconprobe` gegen `windows = "=0.58.0"` mit **genau** den Features aus `Cargo.toml` (`#![deny(warnings)]`, fehlerfrei) und `eguiprobe` gegen `eframe = "0.31.1"` (Lockfile des Projekts) mit einem Test, der PNG-Kodierung, `from_png_bytes`, die Vormultiplikation und `load_texture` prüft (bestanden). Es kommt **kein Cargo-Feature und keine Crate** dazu.

| Element | Fundstelle | Gate |
|---|---|---|
| `SHCreateItemFromParsingName<P0: Param<PCWSTR>, P1: Param<IBindCtx>, T: Interface>(pszpath, pbc) -> Result<T>` | `windows-0.58.0/src/Windows/Win32/UI/Shell/mod.rs:2783` | `Win32_UI_Shell` (aktiv) |
| `IShellItemImageFactory` (IID `bcc18b79-…`), `GetImage(&self, size: SIZE, flags: SIIGBF) -> Result<HBITMAP>` | `:18884`, `:18894` | `GetImage` nur mit `Win32_Graphics_Gdi` (aktiv) |
| `SIIGBF_BIGGERSIZEOK = SIIGBF(1)`, `SIIGBF_ICONONLY = SIIGBF(4)`, `BitOr for SIIGBF` | `:27376`, `:27379`, `:32066` | `Win32_UI_Shell` |
| `SIZE { cx: i32, cy: i32 }` | `Foundation/mod.rs:11021` | `Win32_Foundation` |
| `GetObjectW<P0: Param<HGDIOBJ>>(h, c: i32, pv: Option<*mut c_void>) -> i32`; `BITMAP` | `Graphics/Gdi/mod.rs:1572`, `:6479` | `Win32_Graphics_Gdi` |
| `GetDIBits<P0: Param<HDC>, P1: Param<HBITMAP>>(hdc, hbm, start: u32, clines: u32, lpvbits: Option<*mut c_void>, lpbmi: *mut BITMAPINFO, usage: DIB_USAGE) -> i32` | `:1310` | `Win32_Graphics_Gdi` |
| `CreateCompatibleDC<P0: Param<HDC>>(hdc) -> HDC`, `DeleteDC(hdc) -> BOOL`, `DeleteObject(ho) -> BOOL` | `:268`, `:545`, `:569` | `Win32_Graphics_Gdi` |
| `BITMAPINFO { bmiHeader, bmiColors }`, `BITMAPINFOHEADER`, `BI_RGB = BI_COMPRESSION(0)`, `DIB_RGB_COLORS = DIB_USAGE(0)` | `:6546`, `:6560`, `:3186`, `:3393` | `Win32_Graphics_Gdi` |
| `impl Free for HBITMAP` (→ `DeleteObject`), `impl CanInto<HGDIOBJ> for HBITMAP` | `:8538`, `:8554` | `Win32_Graphics_Gdi` |
| `windows::core::Owned<T: Free>` (RAII, `unsafe fn new`) | `windows-core-0.58.0/src/handles.rs:16`, re-export `windows.rs:12-13` | — |
| `GetGuiResources(hprocess, GR_GDIOBJECTS) -> u32` (nur Test) | `System/Threading/mod.rs:859`, `:2589` | `Win32_System_Threading` (aktiv) |
| `Context::load_texture(&self, name: impl Into<String>, image: impl Into<ImageData>, options: TextureOptions) -> TextureHandle`; `debug_assert!` auf `max_texture_side` | `egui-0.31.1/src/context.rs:2069`, `:2078` | — |
| `Painter::image(&self, TextureId, rect: Rect, uv: Rect, tint: Color32)`, `Painter::ctx(&self) -> &Context` | `egui-0.31.1/src/painter.rs:479`, `:133` | — |
| `ColorImage::from_rgba_unmultiplied` / `from_rgba_premultiplied`: **`assert_eq!(w*h*4, len)`** | `epaint-0.31.1/src/image.rs:96-112` | — |
| `Color32::from_rgba_unmultiplied` multipliziert **im linearen Raum** (LUT) | `ecolor-0.31.1/src/color32.rs:111-130` | — |
| `TextureOptions::LINEAR` (ohne Mipmaps), `TextureHandle::{id, size, size_vec2}`, `Drop` gibt frei | `epaint-0.31.1/src/textures.rs:176`, `texture_handle.rs:25,64,90,98` | — |
| egui-wgpu mischt vormultipliziert im **Gamma-Raum** (`fs_main_gamma_framebuffer`) | `egui-wgpu-0.31.1/src/egui.wgsl:117-128` | — |
| `eframe::icon_data::from_png_bytes(&[u8]) -> Result<IconData, image::ImageError>`; `image 0.25` nur mit `png`; `IconDataExt::to_png_bytes` | `eframe-0.31.1/src/icon_data.rs:24`, `:14`; `Cargo.toml:246-249` | — |
| `egui_kittest::Harness`: `pub ctx`, Texturen aus `textures_delta` je Schritt | `egui_kittest-0.31.1/src/lib.rs:58`, `:111`, `:250` | — |

**Laufzeitbefund** (`iconprobe`, Release, dieser Rechner, Windows 11 26100, 2026-12-09, nur lesend, nichts gestartet): `GetImage(48×48, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)` über `SHCreateItemFromParsingName`

| Quelle | Einträge | mit Icon | Größe | Lauf 1 (kalt) | Lauf 2 | rgb > a | Alpha alles 0 |
|---|---|---|---|---|---|---|---|
| Startmenü-`.lnk` (beide Wurzeln) | 207 | 207 | alle 48 × 48 | 5917 ms (max. 215 ms/Item) | 2489 ms | **177** | 0 |
| `shell:AppsFolder\<AUMID>` (paketiert) | 24 | 24 | alle 48 × 48 | 2910 ms (max. 246 ms) | 1508 ms | **22** | 0 |
| fehlende `.lnk` / unbekannte AUMID | 2 | 0 | — | 36 ms | — | — | — |
| eigene `.exe` (ohne Icon-Ressource) | 1 | 1 | 48 × 48 | 19 ms | — | 1 | 0 |

GDI-Objekte des Prozesses: 0 → 41 nach dem ersten Lauf (Shell-Caches), danach über 231 weitere Aufrufe konstant 41 → kein Leck je Aufruf.

## 2. PRD-Prüfung

| PRD | Betroffen | Prüfung / Abweichung |
|---|---|---|
| §4.9 „16 px vector icon set drawn without extra crates“ | ja | Bleibt wahr: App-Icons sind Bitmaps, keine Crate. Neuer Satz in K17 (ausdrücklicher Auftrag des Benutzers vom 2026-12-09, Spec R5). |
| §4.9 Design-System, „no gradients, glows or shadows“ | ja | App-Icons zeigen ihre eigenen Pixel (auch weiche Schatten der Windows-Icons); Gold-Kachel entfällt mit Icon (R2). Abschnitt in `design-system.md` (K17). Vormultiplikation im Gamma-Raum wie die Soft-Farben (B2). |
| §4.8 „process ID is verified before every move“, nur eigene Fenster | nein | Icons berühren weder Launcher noch Fensterzuordnung (R4). Kein Programm wird gestartet; `GetImage` liest nur. |
| §4.6 Wayland/GNOME | nein | Kein Compositor-Aufruf, kein `wmctrl`. Linux-Code nur in `cfg(target_os = "linux")`-Dateien. |
| AGENTS.md „keine blockierenden Prozessaufrufe … im UI-Thread“ | ja | COM, GDI, Dateien und `gsettings` nur auf dem Discovery-Worker; UI-Thread nur `ctx.load_texture` und eine Pixelumrechnung (K4, B6, B7). |
| §6 Speicher (< 30 MB) | ja | Bereits nicht erfüllt (Windows 103–270 MiB, Linux 29–31 MB). Neu: ~231 × 9 KiB Texturen + im Prozess geladene Shell-Icon-Code. Vorher/nachher messen (K16); kein Ziel wird als erfüllt ausgegeben. |
| §6 Startzeit | nein | Fenster und Liste erscheinen unverändert; Icons kommen danach (gemessen 4,0–8,8 s für alle 231 Icons, §1). |
| §5 Dateibaum | ja | `core/icons.rs`, `ui/app_tile.rs`, `os/windows/` „icons“ (K17). |

Abnahmekriterien dieses Features: Icons in Picker und Inspector (Snapshots `icons-picker-*`, `icons-inspector-*`), Buchstabenkachel ohne Icon pixelgleich (Bytevergleich der bestehenden Snapshots, K15), Worker-Lieferung in Batches und Abbruch bei Refresh (T1/T4-Tests), Windows-Icon einer `.lnk` (T2-Test), Linux-Theme-Lookup (T3-Tests mit Temp-Baum), Messwerte in `VALIDATION.md`, beide Handbücher, Changelogs, PRD, README-Satz, `design-system.md`. Linux-Icon-Quote wird auf diesem Rechner **nicht gemessen** (kein Linux-Desktop); bis zum Lauf des `#[ignore]`-Tests durch den Benutzer steht dort „nicht gemessen“.

## 3. Vertrag (bindend)

Texte in Anführungszeichen sind wörtlich. Neue Struktur-Felder kommen ans Ende.

### 3.1 `src/core/icons.rs` (neu) und `src/core/mod.rs`

`src/core/mod.rs`: `pub mod icons;` (alphabetisch nach `config`).

```rust
//! Application icons as plain RGBA. Loading runs on workers; the UI turns them into textures.
use super::applications::InstalledApp;

/// Largest side accepted from any source, in pixels.
pub const MAX_SIDE: u32 = 256;
/// Icons per message from the worker.
pub const BATCH: usize = 16;
/// Requested side of shell icons, in physical pixels.
#[cfg(windows)]
pub const SIZE: u32 = 48;

/// An icon in straight (not premultiplied) sRGB RGBA, rows top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppIcon {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl AppIcon {
    /// `None` unless both sides are in `1..=MAX_SIDE` and `rgba` holds exactly
    /// `width * height * 4` bytes.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self>;
    pub fn width(&self) -> u32;
    pub fn height(&self) -> u32;
    pub fn rgba(&self) -> &[u8];
}

/// Where an application's icon comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconSource {
    /// Shell parsing name: a `.lnk` path or `shell:AppsFolder\<AUMID>`.
    #[cfg(windows)]
    Shell(String),
    /// Icon theme name from `Icon=`, without a file extension.
    #[cfg(target_os = "linux")]
    Theme(String),
    /// Absolute `.png` path from `Icon=`.
    #[cfg(target_os = "linux")]
    File(std::path::PathBuf),
}

/// Loads the icon of every app with a source, in list order, and hands them to `deliver` in
/// batches of `BATCH` (the last one may be shorter; nothing when nothing loaded). Stops as soon
/// as `deliver` returns `false`. Blocking (files, processes, COM): worker threads only.
pub fn load_all(apps: &[InstalledApp], deliver: impl FnMut(Vec<(String, AppIcon)>) -> bool);

/// `load_all` without the platform: `load` turns one source into an icon.
fn deliver_batches(
    apps: &[InstalledApp],
    load: impl FnMut(&IconSource) -> Option<AppIcon>,
    deliver: impl FnMut(Vec<(String, AppIcon)>) -> bool,
);
```

`load_all` (bindend):
- Windows: `let _com = crate::os::windows::ComGuard::new();` **einmal** für den ganzen Lauf, dann `deliver_batches(apps, |source| { let IconSource::Shell(name) = source; crate::os::windows::icons::shell_icon(name, SIZE) }, deliver)`.
- Linux: `let lookup = super::applications::linux_icons::Lookup::current();` **einmal** je Lauf, dann `deliver_batches(apps, |source| lookup.load(source), deliver)`.
- `deliver_batches`: Apps ohne `icon` und Quellen, für die `load` `None` liefert, werden übersprungen; nach `false` von `deliver` wird **kein** weiteres Icon geladen. Der Schlüssel ist `app.application.id`.

### 3.2 `src/core/applications.rs`

```rust
use super::icons::IconSource;
#[cfg(target_os = "linux")]
pub(super) mod linux_icons; // Datei: src/core/applications/linux_icons.rs

pub struct InstalledApp {
    // … bestehende Felder unverändert …
    pub start: Start,
    /// The icon to show in the picker and inspector; `None` keeps the letter tile.
    pub icon: Option<IconSource>,
}
```

Jedes `InstalledApp`-Literal bekommt `icon` (B4). Produktionswerte: siehe 3.3/3.4; alle Test-Fixtures `icon: None`.

### 3.3 Windows: `src/os/windows/icons.rs` (neu), `src/os/windows/mod.rs`, Konstruktoren

`src/os/windows/mod.rs`: `pub mod icons;` (alphabetisch nach `desktop`).

```rust
//! Shell icons of Start menu shortcuts and packaged apps.
use crate::core::icons::AppIcon;

/// The icon Windows shows for `parsing_name` (a `.lnk` path or `shell:AppsFolder\<AUMID>`),
/// asked for at `size` × `size` px, as straight RGBA. `None` when the shell has none.
/// Blocking; needs COM on this thread (`ComGuard`): worker threads only.
pub fn shell_icon(parsing_name: &str, size: u32) -> Option<AppIcon>;

/// BGRA rows from `GetDIBits` → RGBA. A bitmap whose alpha is 0 everywhere has no alpha
/// channel and becomes opaque.
fn bgra_to_rgba(bgra: &[u8]) -> Vec<u8>;
```

Ablauf `shell_icon` (bindend, kompiliert geprüft):
1. `SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide(parsing_name).as_ptr()), None)` → `cast::<IShellItemImageFactory>()` → `GetImage(SIZE { cx: size as i32, cy: size as i32 }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)`.
2. Das `HBITMAP` sofort in `windows::core::Owned::new(..)` (gibt über `DeleteObject` frei, auch bei jedem frühen `return`).
3. `GetObjectW(*bitmap, size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as *mut _))`; `w = bmWidth`, `h = bmHeight.abs()`; `None`, wenn `w` oder `h` nicht in `1..=MAX_SIDE`.
4. `BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }`; `let dc = CreateCompatibleDC(None)` (kein Bildschirm-DC); `GetDIBits(dc, *bitmap, 0, h as u32, Some(buffer.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS)`; `DeleteDC(dc)` **vor** jeder Auswertung; Ergebnis `!= h` → `None`.
5. `AppIcon::new(w as u32, h as u32, bgra_to_rgba(&buffer))`.

Jeder `unsafe`-Block mit `// SAFETY:`-Kommentar wie im übrigen Modul.

Konstruktoren:
- `src/core/applications/windows.rs` `prepare`: `icon: Some(IconSource::Shell(link.to_string_lossy().into_owned()))`.
- `synthetic` (Console Host, Command Prompt): `icon: None`.
- `src/core/applications/windows/apps_folder.rs` `app`: `icon: Some(IconSource::Shell(format!(r"shell:AppsFolder\{aumid}")))` (vor dem Verschieben von `aumid` in `Start::Activate` bilden).

### 3.4 Linux: `src/core/applications/linux_icons.rs` (neu), Konstruktor

```rust
//! Linux application icons: PNG files from the icon theme, `hicolor` and `pixmaps`.
use crate::core::icons::{AppIcon, IconSource};
use std::path::{Path, PathBuf};

/// Files larger than this are skipped before reading.
const MAX_FILE: u64 = 512 * 1024;
/// Theme sizes in order of preference.
const SIZES: [u32; 5] = [48, 64, 32, 128, 256];

/// Theme chain and directories of one icon run; built once per run on the worker.
pub(crate) struct Lookup {
    themes: Vec<String>,
    bases: Vec<PathBuf>,
    pixmaps: PathBuf,
}

impl Lookup {
    /// Current theme from `gsettings get org.gnome.desktop.interface icon-theme`
    /// (`crate::os::linux::output`), else `gtk-icon-theme-name` in
    /// `$XDG_CONFIG_HOME/gtk-3.0/settings.ini` (default `~/.config`), else none; then its
    /// `Inherits` and `hicolor`. Bases: `$XDG_DATA_HOME/icons` (default `~/.local/share/icons`),
    /// `~/.icons`, each absolute `$XDG_DATA_DIRS` entry + `/icons` (default
    /// `/usr/local/share:/usr/share`). `pixmaps` = `/usr/share/pixmaps`.
    /// Blocking (process, files): worker threads only.
    pub(crate) fn current() -> Self;
    /// First candidate that decodes; `File` sources are read directly.
    pub(crate) fn load(&self, source: &IconSource) -> Option<AppIcon>;
}

/// The source for an `Icon=` value: an absolute path ending in `.png` (any case) → `File`;
/// another absolute path → `None` (SVG and XPM keep the letter); a name → `Theme` without a
/// trailing `.png`, `.svg` or `.xpm`; empty names and names with `/`, `\`, `.` or `..` → `None`.
pub(crate) fn source(icon: &str) -> Option<IconSource>;

/// For each theme, each size in `SIZES`, each base: `<base>/<theme>/<n>x<n>/apps/<name>.png`;
/// last `<pixmaps>/<name>.png`.
fn candidates(name: &str, themes: &[String], bases: &[PathBuf], pixmaps: &Path) -> Vec<PathBuf>;

/// `[current, its Inherits in order, "hicolor"]` without duplicates; names that `source` would
/// reject are dropped.
fn theme_chain(current: Option<String>, inherits: &[String]) -> Vec<String>;

/// `'Yaru'\n` → `Some("Yaru")`; `''` or garbage → `None`.
fn parse_gsettings(output: &str) -> Option<String>;

/// Value of `key` in `[section]` of an INI text (whitespace around `=` trimmed, `#`/`;`
/// comment lines skipped).
fn ini_value(text: &str, section: &str, key: &str) -> Option<String>;

/// Width and height from a PNG signature and IHDR header (bytes 16..24, big endian).
fn png_size(bytes: &[u8]) -> Option<(u32, u32)>;

/// Reads `path` if it is a file of at most `MAX_FILE` bytes whose PNG header says both sides
/// are in `1..=MAX_SIDE`, then decodes with `eframe::icon_data::from_png_bytes`.
fn read_png(path: &Path) -> Option<AppIcon>;
```

`Inherits` des aktuellen Themes: `index.theme` im ersten Basisverzeichnis, das `<base>/<theme>/index.theme` enthält, Schlüssel `Inherits` in `[Icon Theme]`, durch Komma getrennt. Nur eine Ebene (Spec P3).

Konstruktor `src/core/applications/linux.rs` `prepare`: `icon: entry.icon().and_then(super::linux_icons::source)`. T3 darf die `XDG_DATA_HOME`/`XDG_DATA_DIRS`-Logik aus `discover` in eine `fn` in `linux.rs` ziehen und aus `linux_icons.rs` mitbenutzen.

### 3.5 `src/ui/app_tile.rs` (neu) und `src/ui/mod.rs`

`src/ui/mod.rs`: `pub mod app_tile;` (nach `app_picker`).

```rust
//! The application tile: the app's icon, or a letter tile without one.
use super::theme::{self, tokens, Role};
use crate::core::icons::AppIcon;
use eframe::egui::{self, Align2, Color32, ColorImage, Painter, Rect, TextureHandle};

/// What the tile shows without an icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fallback {
    /// First character of the name, drawn upper-cased.
    Initial(char),
    /// `>_`.
    Terminal,
    /// `?`.
    Unknown,
}

impl Fallback {
    /// `Terminal` for terminals, else the first character of `name`, else `Unknown`.
    pub fn of(name: Option<&str>, terminal: bool) -> Self;
}

/// With `icon`: the texture fitted into `rect` (aspect kept, centred), tint `Color32::WHITE`,
/// no tile behind it. Without: `rect_filled(rect, tokens::RADIUS_CONTROL, p.accent_soft)` and
/// the glyph at `rect.center()`, `Align2::CENTER_CENTER`, `Role::Strong.font()`, `p.accent`.
pub fn app_tile(painter: &Painter, rect: Rect, icon: Option<&TextureHandle>, fallback: Fallback);

/// The texture image of `icon`, premultiplied in gamma space like the soft colours
/// (`c * a / 255`, rounded), never through `from_rgba_unmultiplied`.
pub fn color_image(icon: &AppIcon) -> ColorImage;
```

`color_image`: `ColorImage { size: [w, h], pixels: rgba.chunks_exact(4).map(|p| Color32::from_rgba_premultiplied(mul(p[0], p[3]), mul(p[1], p[3]), mul(p[2], p[3]), p[3])).collect() }` mit `fn mul(c: u8, a: u8) -> u8 { ((u16::from(c) * u16::from(a) + 127) / 255) as u8 }`. Kein Panic möglich, weil `AppIcon::new` die Länge zusichert. `Color32::WHITE` als neutrale Tönung mit Kommentar „Neutral tint: the icon keeps its own colours.“ ist die einzige Farbliteral-Ausnahme (keine Designfarbe).

### 3.6 Dashboard (`src/ui/dashboard.rs`, `src/ui/dashboard/dialogs.rs`)

Neue Felder in `Dashboard` (nach `applications_loading`):

```rust
/// Textures of application icons by app id; emptied on Refresh.
icon_textures: HashMap<String, egui::TextureHandle>,
/// Icons of the current discovery run; every run gets a new channel.
icons_rx: Receiver<Vec<(String, AppIcon)>>,
```

`with_parts`: `icon_textures: HashMap::new()`, `icons_rx` aus `let (_, icons_rx) = mpsc::channel();` (wie `theme_rx`). Kein Worker in `with_parts`.

```rust
/// Starts discovery; the same worker loads the icons after sending the list.
fn refresh_applications(&mut self, ctx: &egui::Context) {
    self.applications_loading = true;
    let tx = self.applications_tx.clone();
    let icons_tx = self.reset_icons();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let apps = applications::discover();
        let _ = tx.send(apps.clone());
        ctx.request_repaint();
        app_icons::load_all(&apps, |batch| {
            let sent = icons_tx.send(batch).is_ok();
            ctx.request_repaint();
            sent
        });
    });
}

/// Drops all icon textures and starts a new icon channel; a worker of an earlier run stops
/// at its next batch because its receiver is gone.
fn reset_icons(&mut self) -> Sender<Vec<(String, AppIcon)>>;
```

Import: `use crate::core::icons::{self as app_icons, AppIcon};`, `use std::collections::HashMap;`.

Aufrufer: `dashboard.rs` `Dashboard::new` → `app.refresh_applications(&cc.egui_ctx);`; `dialogs.rs:174` → `self.refresh_applications(ctx);`.

`poll` (direkt nach der Schleife über `applications_rx`):

```rust
while let Ok(batch) = self.icons_rx.try_recv() {
    for (id, icon) in batch {
        let texture = ctx.load_texture(
            format!("app-icon:{id}"),
            app_tile::color_image(&icon),
            egui::TextureOptions::LINEAR,
        );
        self.icon_textures.insert(id, texture);
    }
}
```

Weitere Aufrufer: `dialogs.rs:143` → `picker.show(ctx, &self.applications, self.applications_loading, &used, &self.icon_textures)`; `dashboard.rs` `inspector` → `EditorModel { …, icons: &self.icon_textures }`.

### 3.7 Picker und Inspector

`src/ui/app_picker.rs`:

```rust
/// `used` lists application ids already chosen in any view; they are offered first.
/// `icons` holds the icon textures by application id.
pub fn show(
    &mut self,
    ctx: &egui::Context,
    apps: &[InstalledApp],
    loading: bool,
    used: &[String],
    icons: &HashMap<String, egui::TextureHandle>,
) -> Choice;

fn row(ui: &mut egui::Ui, app: &InstalledApp, highlighted: bool, icon: Option<&egui::TextureHandle>) -> egui::Response;
```

`row` berechnet `tile` unverändert (`from_center_size(pos2(rect.left() + 24.0, rect.center().y), Vec2::splat(30.0))`) und ruft nur `app_tile(ui.painter(), tile, icon, Fallback::of(Some(&app.application.name), app.is_terminal))`. `icon = icons.get(&app.application.id)`.

`src/ui/zone_editor.rs`: `EditorModel` bekommt als letztes Feld `pub icons: &'a HashMap<String, egui::TextureHandle>,` (die Signatur `pub fn edit(ui: &mut egui::Ui, model: EditorModel) -> Outcome` bleibt). Die Kachel: `allocate_exact_size(Vec2::splat(34.0), Sense::hover())` unverändert, dann `app_tile(ui.painter(), tile, installed.and_then(|app| icons.get(&app.application.id)), Fallback::of(zone.application.as_ref().map(|app| app.name.as_str()), is_terminal))`.

### 3.8 Snapshot-Zustand (`src/ui/dashboard/snapshots.rs`)

```rust
/// A 48 × 48 test icon: 4 px transparent margin, a 2 px ring at alpha 128, an opaque core in `color`.
fn sample_icon(color: [u8; 4]) -> AppIcon;
/// Sends icons for Zen Browser (`tokens::dark::STATUS_OK`) and Ptyxis (`tokens::dark::STATUS_ERROR`)
/// through a fresh `icons_rx`, so the harness context uploads them in `poll`.
fn with_icons(d: &mut Dashboard);
fn icons_picker(d: &mut Dashboard);    // with_icons + picker
fn icons_inspector(d: &mut Dashboard); // with_icons + selected_zone = Some(0)
```

`render_ui_snapshots` rendert zusätzlich `icons-picker-{dark,light}` und `icons-inspector-{dark,light}`. `render_docs_screenshots` bleibt unverändert (Galerie ohne Icons).

## 4. Blocker

**B1 — Windows liefert gerade (nicht vormultiplizierte) Alpha-Werte; die Spec behandelt sie als vormultipliziert.** P2 („RGBA, vormultipliziert“) und Recherche §5 (`ColorImage::from_rgba_premultiplied`) gehen von vormultipliziertem BGRA aus. Gemessen (§1): 199 von 231 Icons haben Pixel mit `r`, `g` oder `b` > `a` — bei vormultiplizierten Daten unmöglich. Als vormultipliziert hochgeladen ergeben solche Pixel additive Farben: helle Säume und Schatten, die heller als der Hintergrund leuchten. **Fix:** `AppIcon` ist auf beiden Plattformen gerade sRGB-RGBA (3.1); das Feld `premultiplied` entfällt; `bgra_to_rgba` tauscht nur die Kanäle (3.3).

**B2 — `from_rgba_unmultiplied` verletzt die Mischregel des Designsystems.** Recherche §6 schreibt für Linux `ColorImage::from_rgba_unmultiplied` vor. `Color32::from_rgba_unmultiplied` multipliziert im linearen Raum (`color32.rs:111-130`), egui-wgpu mischt aber im Gamma-Raum (`egui.wgsl:117-128`); `docs/design-system.md` („nie `from_rgba_unmultiplied`, das linear vormultipliziert und dreimal zu kräftig malt“) verbietet das ausdrücklich. Weiche Kanten und Schlagschatten der Icons würden deutlich zu dunkel. **Fix:** eine Umrechnung für beide Plattformen, `app_tile::color_image` mit Gamma-Vormultiplikation (3.5) und Test.

**B3 — Die Wellen bleiben mit `-D warnings` nicht grün.** Die Crate ist ein reines Binary; `dead_code` warnt auch für `pub`. Nach dem Kern-Task sind `AppIcon` (nie konstruiert), alle `IconSource`-Varianten (alle Literale `None`), `load_all`/`deliver_batches`/`BATCH`/`SIZE` (nie gerufen), `InstalledApp.icon` (nur in totem Code gelesen) und die Plattform-Stubs tot — auf beiden Targets. Dauerhaft gilt: `Shell` wird unter Linux nie, `Theme`/`File` unter Windows nie gebaut. **Fix:** (a) Varianten per `cfg` statt `allow` (3.1). (b) W1: `#![allow(dead_code)] // W1 only: T4 removes it.` als erste Zeile nach dem Moduldoc in `src/core/icons.rs`; `#[allow(dead_code)] // W1 only: T4 removes it.` am Feld `icon`; die Stubs `src/os/windows/icons.rs` und `src/core/applications/linux_icons.rs` mit `#![allow(dead_code)] // W1 only: T2/T3 replace this file.`. (c) W2: T4 entfernt die beiden Attribute in `core/icons.rs` und `applications.rs`, T2/T3 ersetzen die Stubs vollständig. Nach W2 liefert `grep -rn "W1 only" src` nichts.

**B4 — Nicht jedes `InstalledApp`-Literal gehört einem Task; Windows und Linux kompilieren sonst nicht.** Die Recherche (§11 B1: „Fixture-Stellen wie A1“) nennt eine veraltete, unvollständige Liste. Tatsächlich 13 Literale in 10 Dateien: `src/core/applications.rs:115` (Test); `src/core/applications/linux.rs:235` (**Produktion**), `:358` (Test); `src/core/applications/windows.rs:188` (**Produktion**), `:281` (`synthetic`, **Produktion**); `src/core/applications/windows/apps_folder.rs:106` (**Produktion**); `src/core/launcher.rs:627`; `src/core/launcher/matching.rs:161`; `src/core/launcher/linux_matching_tests.rs:16`, `:77`; `src/ui/app_picker.rs:333`; `src/ui/dashboard/snapshots.rs:44`; `src/ui/zone_editor.rs:348`. **Fix:** T1 besitzt in W1 alle zehn Dateien und setzt überall `icon: None` (Produktionswerte erst in W2 durch T2/T3).

**B5 — Die Snapshot-Textur entstünde im falschen `egui::Context`.** Spec P6/Recherche §7 setzen die Textur in `dashboard.icon_textures` im Setup. `snapshots::dashboard()` baut aber einen eigenen `egui::Context` (`snapshots.rs:93`), das Harness einen anderen. Eine `TextureId::Managed(n)` aus dem fremden Manager zeigt im Harness auf eine andere Textur (etwa den Font-Atlas) oder auf keine. **Fix:** Icons über einen frischen `icons_rx` einspeisen (3.8); `poll` lädt sie im Harness-Kontext. Das prüft zugleich den echten Pfad.

**B6 — Ein Refresh leert die Texturen nicht verlässlich und lässt zwei Icon-Läufe laufen.** P4 sieht „einen zweiten Kanal“ vor; mit einem dauerhaften Sender schickt der Worker des vorigen Laufs nach dem Leeren weiter Icons, die die Map wieder füllen, und hält COM und Dateizugriffe bis zum Ende (gemessen bis 8,8 s). **Fix:** neuer Kanal je Lauf (`reset_icons`, 3.6); der alte Worker merkt am Sendefehler, dass niemand mehr zuhört, und hört nach dem laufenden Batch auf (`deliver` → `false`).

**B7 — Ein Icon kann den UI-Thread in eine Panik treiben oder riesige Texturen anlegen.** `ColorImage::from_rgba_*` hat ein `assert_eq!` auf die Länge (`image.rs:97/106`), `load_texture` ein `debug_assert!` auf die maximale Texturseite (`context.rs:2078`). P3 begrenzt nur die Dateigröße (512 KiB); ein gut komprimierbares PNG unter 512 KiB kann 8192 × 8192 px haben (256 MiB nach dem Decodieren auf dem Worker, eine zu große Textur im UI). Die Recherche nannte noch „> 256 px überspringen“, die Spec hat es verloren. **Fix:** `AppIcon::new` prüft Länge und `1..=MAX_SIDE` (Felder privat, 3.1); Linux liest den PNG-Header vor dem Decodieren (`png_size`, 3.4); Windows prüft die Bitmapgröße vor `GetDIBits` (3.3).

## 5. Korrekturen

- **K1** Name `AppIcon` statt `Icon`: `crate::ui::icons::Icon` (Vektor-Icons) ist in `app_picker.rs`, `zone_editor.rs` und `snapshots.rs` importiert; derselbe Name für den Kern-Typ führt über `use super::*` zu Verwechslungen.
- **K2** `IconSource` mit `cfg`-Varianten `Shell(String)`, `Theme(String)`, `File(PathBuf)` (3.1). `shell:AppsFolder\…` ist kein Dateipfad, daher `String` statt `PathBuf`.
- **K3** Statt `load(&IconSource)` je Icon: `load_all` mit einem Kontext je Lauf (3.1). Mit `load` je Icon würde unter Linux für jedes Icon `gsettings` über `timeout 2s` gestartet (über 100 Prozesse), oder ein versteckter globaler Cache nötig; unter Windows würde COM je Icon neu initialisiert. `ComGuard` einmal um die ganze Schleife; die inneren Guards von `discover` sind davon unabhängig.
- **K4** `refresh_applications(&mut self, ctx: &egui::Context)` (3.6). `request_repaint` nach der Liste und nach jedem Batch. Die Liste wird vor den Icons gesendet; der Launcher (`discover_for_launch`) lädt nie Icons (R4).
- **K5** `Fallback::Initial(char)` statt `Letter(char)`: Großschreibung kann mehrere Zeichen ergeben (`ß` → `SS`); `app_tile` zeichnet wie heute `c.to_uppercase().to_string()`. `Fallback::of` ersetzt die beiden heutigen Glyph-Berechnungen (`app_picker.rs:235-243`, `zone_editor.rs:91-98`) wortgleich.
- **K6** Pixelgleichheit ohne Icon: Kachelmaße 30 (Picker) und 34 (Inspector), Radius, Füllung, Schrift und Farbe genau wie heute (3.5/3.7). Mit Icon: das Bild füllt die ganze Kachel (Seitenverhältnis erhalten), kein `shrink(3.0)` — Windows-Icons haben eigenen Rand; ohne Kachel würden sie sonst kleiner wirken als die Buchstaben.
- **K7** Windows: `CreateCompatibleDC(None)` + `DeleteDC` statt `GetDC(None)`/`ReleaseDC` (kein Bildschirm-DC nötig); `HBITMAP` in `Owned` (3.3). Das `HBITMAP` aus `GetImage` ist in keinen DC gewählt, wie `GetDIBits` es verlangt.
- **K8** `bgra_to_rgba`: Alpha überall 0 → deckend (alte Icons ohne Alphakanal). Gemessen kam das hier nicht vor, schützt aber vor unsichtbaren Icons.
- **K9** Linux `Icon=`-Werte (3.4 `source`): Endung `.png`/`.svg`/`.xpm` bei Theme-Namen abschneiden (häufig in Fremd-Desktop-Dateien); absolute Pfade nur als `.png`; Namen mit `/`, `\`, `.`, `..` verwerfen (auch Theme-Namen aus `gsettings`, `settings.ini` und `Inherits`), damit kein Pfad aus dem Icon-Verzeichnis herausführt.
- **K10** Reihenfolge der Kandidaten: Theme → Größe → Basis, zuletzt `pixmaps` (3.4). So gewinnt bei gleichem Theme und gleicher Größe `~/.local/share/icons` vor `/usr/share/icons`. `pixmaps` ist ein Feld von `Lookup`, damit Tests ohne `/usr/share` laufen.
- **K11** Die Recherche-Schätzung „130 Einträge → unter 2 s“ ist falsch: gemessen 231 Icons in 8,8 s kalt und 4,0 s warm (§1). Kein Fehler, weil auf dem Worker; die Doku sagt „a few seconds after the list“ (K17) und nennt in `VALIDATION.md` den Messwert des echten Codes.
- **K12** Icons werden nur über die Spalte `application.id` gefunden (Windows: Link-ID bzw. AUMID, Linux: Desktop-ID). Der Inspector zeigt ein Icon nur für eine **installierte** App (`installed`), eine fehlende App behält die Buchstabenkachel mit Fehlerrahmen.
- **K13** `TextureOptions::LINEAR` ohne Mipmaps (48 → 30/34 px Verkleinerung um höchstens 1,6×). Texturname `format!("app-icon:{id}")`.
- **K14** Kein Icon in der Launch-Sequenz (`sequence.rs`) auf diesem Branch. Die Recherche §11 B5 nennt `sequence.rs` als Extra; die Spec schließt es aus („Nicht jetzt“). Spec gilt.
- **K15** Prüfung nach jeder Welle (Controller): `cargo fmt --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`; `cargo test --locked`. Snapshots: vor W2 `cargo test --locked render_ui_snapshots -- --ignored` rendern und `target/ui-snapshots` nach `target/ui-snapshots-w1` kopieren; nach W2 und nach W3 erneut rendern und alle bisherigen Dateien (`edit-*`, `picker-*`, `zone-focused-*`, `overlay-960-*` …) **bytegleich** vergleichen (`cmp`). Weicht ein Bild ab, ist das ein Fehler in `app_tile` (K6). Die neuen `icons-*`-Bilder in beiden Themes ansehen. Vor dem Push zusätzlich `cargo build --release --locked`.
- **K16** Messung (P7): Die Icons laden beim Start, nicht erst mit offenem Picker. Working Set daher ohne UI-Bedienung: Release-Editor mit leerem `XDG_CONFIG_HOME`, Test-Registry-Wurzel und `HERDCTRL_NO_UPDATE_CHECK=1` starten, Working Set 15 s nach dem sichtbaren Fenster (Icon-Lauf beendet), je 3 Läufe; „vorher“ mit dem Release-Build von `2f311fd` aus einem temporären `git worktree` unter `target/` (danach `git worktree remove`), „nachher“ mit dem Branch-Stand; nur eigene Prozesse beenden. Anzahl mit Icon: `#[ignore]`-Test von T2 (`-- --ignored --nocapture`), zwei Läufe (kalt/warm). Linux: „nicht gemessen“, mit dem Befehl für den Benutzer.
- **K17** Doku (T6), Inhalte bindend:
  - `PRD.md` §4.9, neuer Punkt nach dem ersten: „* Application rows in the picker and the inspector show the application's own icon (the shell icon on Windows, a PNG from the icon theme on Linux) and fall back to a letter tile. Icons load on a worker after the application list (user-approved extension, 2026-12-09).“ §5: unter `core/` `│   ├── icons.rs      # Application icons (RGBA) and the icon worker`; unter `ui/` `│   ├── app_tile.rs   # Application icon or letter tile`; Kommentar `windows/` → „Win32 monitors, window placement, processes, app activation, icons, registry“.
  - `docs/design-system.md`, neuer Abschnitt „## App-Icons“ nach „## Icons“: App-Icons sind Bitmaps der Anwendung (Windows 48 px Shell-Icon, Linux PNG aus Icon-Theme, `hicolor`, `pixmaps`), nur in Picker (30 px) und Inspector (34 px), gezeichnet von `app_tile` ohne Kachel und ohne Tönung; ohne Icon die Buchstabenkachel (`accent_soft`, Glyph `accent`, `Role::Strong`, `>_` für Terminals, `?` ohne Namen); Vormultiplikation im Gamma-Raum wie die Soft-Farben; nicht in Sequenz und Karte. Der Satz „Icons erben die Textfarbe, nie eigene Farben“ gilt für das Vektor-Set, App-Icons sind die Ausnahme.
  - `docs/manual.md` „### Inspector“, Zeile **Application**: „Card with the app's icon, name and description. Without an icon it shows the first letter, or `>_` for a terminal. **Change** opens the picker. A removed app shows *Not installed*.“ „### Application picker“, nach dem ersten Absatz: „Each app shows its icon: on Windows the icon of its Start menu entry, on Linux a PNG from the current icon theme, `hicolor` or `pixmaps`. Icons appear a few seconds after the list. Apps without an icon, and on Linux apps whose icon is only an SVG, show their first letter.“ „## Limitations“: „On Linux, apps whose icon exists only as SVG show a letter instead of their icon.“
  - `docs/handbuch.md` inhaltsgleich: Zeile **Application**: „Karte mit Icon, Name und Beschreibung der Anwendung. Ohne Icon steht dort der Anfangsbuchstabe, bei Terminals `>_`. **Change** öffnet die Auswahl. Eine deinstallierte Anwendung zeigt *Not installed*.“ „### Anwendungsauswahl“: „Jede Anwendung zeigt ihr Icon: unter Windows das Icon ihres Startmenü-Eintrags, unter Linux ein PNG aus dem aktuellen Icon-Theme, aus `hicolor` oder `pixmaps`. Die Icons erscheinen einige Sekunden nach der Liste. Anwendungen ohne Icon und unter Linux Anwendungen mit reinem SVG-Icon zeigen ihren Anfangsbuchstaben.“ „## Grenzen“: „Unter Linux zeigen Anwendungen, deren Icon nur als SVG vorliegt, statt des Icons einen Buchstaben.“
  - `CHANGELOG.md` *Unveröffentlicht* → „### Oberfläche“: „- Neu: Die Anwendungsauswahl und der Inspector zeigen das Icon jeder Anwendung (unter Windows das Shell-Icon, unter Linux ein PNG aus dem Icon-Theme). Die Icons laden nach der Liste im Hintergrund; ohne Icon bleibt die Buchstabenkachel. Grenze: Unter Linux zeigen Anwendungen mit reinem SVG-Icon weiter den Buchstaben.“ `CHANGELOG.en.md` → „### Interface“: „- New: the application picker and the inspector show each application's icon (the shell icon on Windows, a PNG from the icon theme on Linux). Icons load in the background after the list; without an icon the letter tile stays. Limit: on Linux, apps whose icon is only an SVG keep the letter.“
  - `README.md:30`: „pick any installed desktop app from a searchable list“ → „pick any installed desktop app, shown with its own icon, from a searchable list“. Galerie unverändert (kein `render_docs_screenshots`).
  - `VALIDATION.md`: neuer Abschnitt mit Datum, Rechner, Methode (K16), Icon-Quote und Dauer (Werte des echten Codes; zum Vergleich §1 dieser Datei), GDI-Befund, Working Set vorher/nachher; Linux-Quote „not measured“ mit `cargo test --locked linux_real_icons_are_readable -- --ignored --nocapture`.
- **K18** Risiko, im Handbuch nicht nötig, in `VALIDATION.md` zu nennen: `GetImage` lädt Icon-Code der Shell in den Editor-Prozess und kann für `.lnk` mit Ziel auf einem nicht erreichbaren Netzlaufwerk lange brauchen. Beides betrifft nur den Worker; kein Programm wird gestartet.

## 6. Wellen und Tasks (ersetzt Recherche §11 B)

Kein Datei-Überlapp innerhalb einer Welle (geprüft, inklusive Testmodule und Fixture-Dateien). Jeder Task kompiliert gegen den Stand nach der Vorwelle; innerhalb W2 hängen T2/T3/T4 nur am W1-Vertrag.

| Welle | Task | Dateien (exklusiv) | Inhalt | Punkte |
|---|---|---|---|---|
| W1 | T1 | `src/core/icons.rs` (neu, vollständig nach 3.1 + `#![allow(dead_code)]`); `src/core/mod.rs`; `src/core/applications.rs` (Feld, `linux_icons`-Deklaration, Test-Literal); `src/core/applications/linux.rs` (nur `icon: None` an `:235`, `:358`); `src/core/applications/windows.rs` (nur `icon: None` an `:188`, `:281`); `src/core/applications/windows/apps_folder.rs` (nur `icon: None` an `:106`); `src/core/launcher.rs` (nur `:627`); `src/core/launcher/matching.rs` (nur `:161`); `src/core/launcher/linux_matching_tests.rs` (`:16`, `:77`); `src/ui/app_picker.rs` (nur Test-Literal `:333`); `src/ui/zone_editor.rs` (nur Test-Literal `:348`); `src/ui/dashboard/snapshots.rs` (nur `:44`); `src/os/windows/mod.rs` (`pub mod icons;`); `src/os/windows/icons.rs` (Stub: `pub fn shell_icon(_: &str, _: u32) -> Option<AppIcon> { None }`); `src/core/applications/linux_icons.rs` (Stub: `pub(crate) struct Lookup;` mit `current()`/`load()` → `None`) | Kernvertrag, Batching, alle Literale | P1, P4 (Kern), B3, B4, B7 (`new`), K1–K3 |
| W2 | T2 | `src/os/windows/icons.rs` (ersetzen); `src/core/applications/windows.rs` (`prepare`, Tests); `src/core/applications/windows/apps_folder.rs` (`app`, Test) | Shell-Icon, Quellen | P2, B1, B3, B7, K7, K8 |
| W2 | T3 | `src/core/applications/linux_icons.rs` (ersetzen); `src/core/applications/linux.rs` (`prepare`, Tests, optional Hilfs-`fn` für Datenverzeichnisse) | Theme-Lookup, PNG, Quellen | P3, B3, B7, K9, K10 |
| W2 | T4 | `src/ui/app_tile.rs` (neu); `src/ui/mod.rs`; `src/ui/dashboard.rs`; `src/ui/dashboard/dialogs.rs`; `src/ui/dashboard/interactions.rs` (Tests); `src/ui/app_picker.rs`; `src/ui/zone_editor.rs`; `src/core/icons.rs` (nur `#![allow(dead_code)]` entfernen); `src/core/applications.rs` (nur `#[allow(dead_code)]` am Feld entfernen) | Kachel, Texturen, Worker-Start, Picker, Inspector | P4, P5, B2, B3, B6, K4–K6, K12, K13 |
| W3 | T5 | `src/ui/dashboard/snapshots.rs` | Zustände `icons-picker-*`, `icons-inspector-*`; Bytevergleich K15 | P6, B5 |
| W3 | T6 | `PRD.md`; `docs/design-system.md`; `docs/manual.md`; `docs/handbuch.md`; `CHANGELOG.md`; `CHANGELOG.en.md`; `README.md`; `VALIDATION.md` | Texte, Messungen (K16) | S5, P7, K11, K16–K18 |

Hinweise: `applications.rs`, `windows.rs`, `apps_folder.rs`, `linux.rs`, `app_picker.rs`, `zone_editor.rs`, `snapshots.rs` werden in W1 nur von T1 (Literale) und danach je Welle von genau einem Task geändert. T6 misst erst, wenn W2 grün ist; T6 führt den `#[ignore]`-Test von T2 selbst aus (liest nur).

### Tests je Task

Alle bestehenden Tests bleiben grün. Kein neuer Test startet ein Programm, öffnet ein Fenster oder liest echte Icons außer in `#[ignore]`-Tests. Windows-API-Tests im Windows-Modul, Linux-Tests im Linux-Modul.

- **T1** (`src/core/icons.rs`, `#[cfg(test)]`; Testquelle über einen Helfer mit `#[cfg(windows)] IconSource::Shell(..)` / `#[cfg(target_os = "linux")] IconSource::Theme(..)`)
  - `an_icon_needs_matching_pixels_and_a_side_up_to_256` — `new(2, 2, 16 Bytes)` ist `Some`; `new(0, 1, vec![])`, `new(2, 2, 15 Bytes)`, `new(257, 1, 1028 Bytes)` sind `None`.
  - `icons_are_delivered_in_batches_of_sixteen_in_list_order` — 40 Apps, jede fünfte ohne `icon`, eine mit einer Quelle, für die der Testlader `None` liefert: Batchgrößen `[16, 15]`, IDs in Listenreihenfolge ohne die übersprungenen.
  - `loading_stops_when_delivery_fails` — `deliver` liefert beim ersten Aufruf `false`: der Lader wurde genau 16-mal gerufen, `deliver` genau einmal.
  - `nothing_is_delivered_without_icons` — nur Apps ohne `icon`: `deliver` wird nie gerufen.
- **T2**
  - `os/windows/icons.rs`: `bgra_becomes_rgba` — `[1,2,3,4, 5,6,7,8]` → `[3,2,1,4, 7,6,5,8]`.
  - `os/windows/icons.rs`: `bitmaps_without_alpha_become_opaque` — `[1,2,3,0, 5,6,7,0]` → `[3,2,1,255, 7,6,5,255]`; ein Pixel mit Alpha > 0 lässt alle Alphawerte unverändert.
  - `os/windows/icons.rs`: `missing_items_have_no_icon` — mit `ComGuard`: `shell_icon(r"C:\herdctrl-nonexistent\x.lnk", 48)` und `shell_icon(r"shell:AppsFolder\Herdctrl.Missing_0000000000000!App", 48)` sind `None`.
  - `os/windows/icons.rs`: `shell_icons_release_their_bitmaps` — mit `ComGuard`: einmal `shell_icon(<current_exe>, 48)` aufwärmen, dann `GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS)` vor und nach fünf weiteren Aufrufen gleich.
  - `os/windows/icons.rs`: `#[ignore = "reads the real Start menu and Apps folder icons"] real_windows_icons_are_readable` — `discover()`, dann zweimal `load_all`, druckt „n of m applications with an icon in t ms“ je Lauf.
  - `applications/windows.rs`: `links_carry_their_shell_icon` — Temp-Startmenü mit `make_link` auf `current_exe`; `discover_in` liefert `icon == Some(IconSource::Shell(<Linkpfad als String>))`; `shell_icon(<Linkpfad>, 48)` ist `Some` mit Seiten in `1..=256` und mindestens einem Alpha > 0. `console_host_gets_the_shell_line_directly` prüft zusätzlich `synthetic(..).icon == None`.
  - `apps_folder.rs`: `packaged_entries_are_activated_by_their_aumid` zusätzlich `app.icon == Some(IconSource::Shell(format!(r"shell:AppsFolder\{aumid}")))`.
- **T3** (`linux_icons.rs`; PNG-Bytes im Test über `eframe::icon_data::IconDataExt::to_png_bytes`, kein Binärblob; Temp-Verzeichnisse mit PID wie in `linux.rs`)
  - `sources_are_theme_names_or_absolute_pngs` — `firefox` → `Theme("firefox")`; `firefox.png` und `firefox.svg` → `Theme("firefox")`; `/opt/x/app.png` und `/opt/x/APP.PNG` → `File`; `/opt/x/app.svg` → `None`; `""`, `../x`, `a/b`, `..` → `None`.
  - `candidates_go_theme_then_size_then_base_and_end_in_pixmaps` — `candidates("app", &["T", "hicolor"], &[b1, b2], p)`: erstes `b1/T/48x48/apps/app.png`, zweites `b2/T/48x48/apps/app.png`, drittes `b1/T/64x64/apps/app.png`, letztes `p/app.png`, Länge `2 * 5 * 2 + 1`.
  - `the_theme_chain_is_current_inherits_and_hicolor_once` — `(Some("Yaru"), ["Humanity", "hicolor"])` → `["Yaru", "Humanity", "hicolor"]`; `(None, [])` → `["hicolor"]`; `(Some("../x"), [])` → `["hicolor"]`.
  - `gsettings_and_ini_values_are_parsed` — `"'Yaru'\n"` → `Some("Yaru")`; `"''\n"` → `None`; INI `[Settings]\ngtk-icon-theme-name = Papirus\n` und `[Icon Theme]\nInherits=Humanity,hicolor\n` liefern die Werte; derselbe Schlüssel in einem anderen Abschnitt nicht.
  - `png_size_reads_the_header` — 3 × 2-PNG → `Some((3, 2))`; `b"not a png"` → `None`.
  - `lookup_prefers_48_px_and_skips_svg_large_and_oversized_files` — Temp-Baum: `T/32x32/apps/a.png` und `T/48x48/apps/a.png` (verschiedene Größen) → 48er gewinnt; nur `T/scalable/apps/b.svg` → `None`; 300 × 1-PNG → übersprungen; gültiges PNG mit Anhang auf > 512 KiB → übersprungen; `pixmaps/c.png` wird gefunden; `File(<Pfad>)` lädt direkt.
  - `#[ignore = "reads the real icon theme"] linux_real_icons_are_readable` — wie T2, für Linux.
  - `linux.rs`: `desktop_arguments_are_data_and_field_codes_expand_once` zusätzlich `app.icon == Some(IconSource::Theme("icon name".into()))`; neu `png_paths_are_icon_files_and_svg_paths_are_not` über `prepare` (`Icon=/usr/share/x/app.png` → `File`, `Icon=/usr/share/x/app.svg` → `None`, ohne `Icon=` → `None`).
- **T4**
  - `app_tile.rs`: `fallback_is_terminal_then_initial_then_question_mark` — `of(Some("zen"), false)` → `Initial('z')`; `of(Some("zen"), true)` → `Terminal`; `of(Some(""), false)` und `of(None, false)` → `Unknown`.
  - `app_tile.rs`: `color_images_are_premultiplied_in_gamma_space` — Pixel `[255, 0, 0, 128]` → `[128, 0, 0, 128]`; `[10, 20, 30, 255]` unverändert; `[200, 200, 200, 0]` → `[0, 0, 0, 0]`; `size == [w, h]`.
  - `interactions.rs`: `icons_from_the_worker_become_textures` — `dashboard(PathBuf::new())`, frischer Kanal als `icons_rx`, ein Batch mit `"zen"` (2 × 2); nach `harness(..)` enthält `state().icon_textures["zen"]` eine Textur der Größe `[2, 2]`.
  - `interactions.rs`: `refresh_drops_textures_and_stops_the_old_worker` — Textur wie oben laden, dann `reset_icons()`: Map leer, `send` über den alten Sender ist `Err`, über den neuen `Ok`.
  - `app_picker.rs`: bestehende Tests mit leerer `HashMap` als `icons`.
  - `zone_editor.rs`: Fixture bekommt `icons: HashMap<String, egui::TextureHandle>` (leer); alle bestehenden Tests grün.
- **T5** — keine neuen `cargo test`-Fälle; `render_ui_snapshots` mit den vier neuen Bildern; Bytevergleich K15 im Bericht nennen.
- **T6** — keine Tests; die Handbücher müssen inhaltsgleich sein.

## 7. Rulings dieser Validierung

- V-R1 Gerade Alpha-Werte überall, Gamma-Vormultiplikation im UI (B1, B2) — Kosten, falls ein Icon doch vormultipliziert ankäme: etwas dunklere Kanten statt leuchtender Säume.
- V-R2 Icon füllt die ganze Kachel (K6) — Kosten: ein Wert in `app_tile`, falls die Icons zu groß wirken.
- V-R3 Refresh leert sofort (Spec P4, B6) — Kosten: nach Refresh einige Sekunden Buchstaben statt Icons.
- V-R4 `MAX_SIDE = 256` für beide Plattformen (B7) — Kosten: Linux-Themes ohne PNG bis 256 px zeigen den Buchstaben.
- V-R5 README bekommt einen halben Satz, die Galerie bleibt ohne Icons (K17) — Kosten: keine.
