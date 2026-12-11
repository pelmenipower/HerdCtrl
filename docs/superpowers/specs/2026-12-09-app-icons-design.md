# App-Icons — Design

Stand 2026-12-09, Branch `feature/app-icons` (gestapelt auf `feature/windows-store-apps`). Auftrag des Benutzers vom 2026-12-09: Die Anwendungen sollen ihre echten Icons zeigen statt nur einen Anfangsbuchstaben. Grundlage: `.superpowers/sdd/windows-store-apps-research.md` Abschnitte 5–7, 11 (Feature B), 13 (R-B1–R-B3).

Betroffene PRD-Abschnitte: §4.9 (neuer Satz zu App-Icons), §5 (Dateibaum). Der Satz „a 16 px vector icon set drawn without extra crates“ bleibt wahr: App-Icons sind Bitmaps, es kommt keine Crate dazu.

## Umfang

**Stufe 1 (dieser Branch):**

- S1 Die Anwendungsauswahl und der Inspector zeigen das Icon der Anwendung. Ohne Icon bleibt die bisherige Buchstabenkachel (bzw. `>_` für Terminals).
- S2 Windows: Shell-Icon für `.lnk`-Apps und Store-Apps (`shell:AppsFolder\<AUMID>`).
- S3 Linux: PNG aus dem Icon-Theme, `hicolor` und `pixmaps`, oder ein absoluter PNG-Pfad aus `Icon=`. SVG-only-Icons behalten die Buchstabenkachel.
- S4 Icons laden auf einem Worker nach der App-Liste. Die Liste erscheint sofort, die Icons kommen nach. Im UI-Thread gibt es nur `load_texture`.
- S5 Doku, PRD, Changelogs, `design-system.md` (Abschnitt App-Icons), `VALIDATION.md`: Working Set vorher/nachher, Anzahl der Apps mit Icon auf Windows.

**Nicht jetzt:** Icons in der Launch-Sequenz und auf den Zonenkarten, SVG, Datei-Cache.

## Pflichtpunkte

P1 **Kern** (neu `src/core/icons.rs`): `Icon { width, height, rgba: Vec<u8>, premultiplied: bool }` und `IconSource` (Windows: Shell-Parsing-Name; Linux: Theme-Name oder Datei). `load(&IconSource) -> Option<Icon>` als `cfg`-Fassade. Der Kern bleibt ohne egui-Typen. `InstalledApp` bekommt `icon: Option<IconSource>`, alle Konstruktoren und Fixtures `None` bzw. den echten Wert.

P2 **Windows** (neu `src/os/windows/icons.rs`): `SHCreateItemFromParsingName` → `IShellItemImageFactory::GetImage(48×48, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)` → `GetDIBits` (32 bpp, top-down) → RGBA, vormultipliziert. Alle GDI-Objekte werden freigegeben, die Funktion läuft nur auf Workern mit `ComGuard`. Reine Funktion `bgra_to_rgba` mit Test. Ein Test erzeugt wie die bestehenden Tests eine `.lnk` auf `current_exe` und liest deren Icon, ohne etwas zu starten.

P3 **Linux** (neu `src/core/applications/linux_icons.rs`): Kandidatenpfade als reine Funktion mit Test, nach Theme (aktuelles Theme, dessen `Inherits`, `hicolor`), Basisverzeichnissen (`$XDG_DATA_HOME/icons`, `~/.icons`, `$XDG_DATA_DIRS/icons`), Größen (48, 64, 32, 128, 256) und zuletzt `pixmaps`. Das aktuelle Theme kommt aus `gsettings`, sonst aus `gtk-3.0/settings.ini`, sonst `hicolor`, und wird nur auf dem Worker gelesen. PNG wird über `eframe::icon_data::from_png_bytes` decodiert. Dateien über 512 KiB werden übersprungen.

P4 **Worker** (`src/ui/dashboard.rs` und Kern): Nach dem Senden der App-Liste lädt derselbe Worker die Icons und sendet sie in Batches von 16 über einen zweiten Kanal `(app id, Icon)`. Danach folgt `request_repaint`. **Refresh** leert die Texturen.

P5 **UI** (neu `src/ui/app_tile.rs`): `app_tile(ui/painter, rect, Option<&TextureHandle>, Fallback)`. Mit Icon wird das Bild ohne Gold-Kachel gezeichnet, ohne Icon die bisherige Kachel. Die Texturen liegen in `Dashboard` als `HashMap<String, TextureHandle>`; Picker und Inspector bekommen sie als Parameter.

P6 **Tests und Snapshots**: Bestehende Snapshots bleiben unverändert, weil die Fixtures kein Icon haben. Ein neuer Snapshot-Zustand setzt eine im Code erzeugte Textur für zwei Fixture-Apps und rendert Picker und Inspector. Tests sind deterministisch, kein Test liest echte Icons in Snapshots.

P7 **Messung**: Working Set des Editors mit offenem Picker vorher/nachher. Anzahl der Apps mit Icon auf diesem Rechner über einen `#[ignore]`-Test, der nur liest.

## Rulings

- R1 48 px, `IShellItemImageFactory`, PNG-only, keine neue Crate. Kosten: GNOME-Core-Apps mit reinem SVG zeigen weiter den Buchstaben.
- R2 Mit Icon keine Gold-Kachel; Gold bleibt Aktion und Auswahl (Designsystem).
- R3 Icons nur in Picker und Inspector. Die Sequenz kommt als Extra, die Zonenkarten gar nicht.
- R4 Die Icons laden auf dem Discovery-Worker, nicht beim Launch; der Launcher braucht sie nicht.
- R5 PRD §4.9 und §5 werden geändert; Grund ist der ausdrückliche Auftrag des Benutzers vom 2026-12-09.
