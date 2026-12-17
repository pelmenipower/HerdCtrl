# Spec: Editor-Oberfläche „Command Center“ nach DESIGN.md (design-v1)

Stand 2026-12-09, Branch `feature/design-v1`. Quelle: `DESIGN.md` des Benutzers (Repo-Wurzel, unversioniert) mit Kit (`tokens.rs`, `tokens.json`, `tokens.css`, 48 Icons). Recherche: `.superpowers/sdd/design-v1-research.md` (unversioniert); ihre Abschnitte sind hier mit **R§n** zitiert und gelten als Teil dieser Spec, soweit diese Spec nichts anderes sagt.

## 1. Ziel und Umfang

Der Editor wird komplett nach DESIGN.md umgebaut (Benutzerentscheidung 2026-12-09): Tokens, eingebettete IBM-Plex-Schriften, Icon-Set, Maße, sechs Zonenzustände, neuer Fensteraufbau, Command Palette, sortierbare Launch-Sequenz, Event-Log, Abort, Bewegung mit reduzierter Bewegung, Tastaturbedienung auf der Karte. „Workspace“ ersetzt „View“ in jeder Anzeige; das JSON-Format bleibt.

Betroffene PRD-Abschnitte: 4.1 (Canvas), 4.2 (Zonen), 4.3/4.4 (Wording Workspace), 4.5 (Launch-Zustände, Abort), 4.7 (Update-Hinweis im Header bleibt), 5 (Dateistruktur), 6 (Binärgröße/Speicher/Start messen), **neu 4.9** (vom Benutzer freigegebene Erweiterung).

**Nicht in Stufe 1:** Tray-/App-Icon im neuen Stil, Umbenennung der Rust-Typen (`View`, `Config.views`), Icons in der Anwendungsauswahl, eigener Schalter für reduzierte Bewegung, Feinabstimmung des hellen Themes über die Tokens hinaus.

## 2. Pflichtpunkte

P1. **Tokens:** `src/ui/theme/tokens.rs` (Kit wörtlich + `STATUS_ERROR_SOFT`) ist die einzige Stelle mit Farb-/Maßliteralen. `theme.rs` baut daraus `Palette` mit genau diesen Feldern (dunkel und hell): `bg_base, bg_surface, bg_raised, border_subtle, border_strong, text_primary, text_muted, accent, accent_hover, accent_pressed, accent_soft, on_accent, status_ok, status_ok_soft, status_run, status_idle, status_error, status_error_soft, text_danger, focus_ring`. Alte Rollen entfallen (R§2.2). Kein `Color32::from_rgb` außerhalb `theme.rs`.

P2. **Schriften:** IBM Plex Sans Condensed 2.3.1 Regular/Medium/SemiBold/Bold und IBM Plex Mono 2.5.0 Regular aus `assets/fonts/` (liegen dort, mit OFL-Lizenzen). Inter und JetBrains Mono samt Lizenzdateien werden gelöscht. `FontDefinitions::empty()` bleibt. Familien: `Proportional` (Regular), `Name("medium")`, `Name("semibold")`, `Name("bold")`, `Monospace` (Plex Mono), je mit Fallbacks. Textstile nach DESIGN §3 (R§2.3). Test: alle Familien haben Glyphen für `·×—…%→`; es werden keine Symbolzeichen mehr als Text benutzt (`▶ ▢ ↻ ✓` → Icons).

P3. **Icons:** `src/ui/icons.rs` mit `enum Icon` (48 Varianten, Namen aus `assets/icons/*.svg`), Vektordaten und Pfad-Interpreter, gezeichnet mit egui-Shapes in einer `Color32` (R§5). Keine neue Crate. Test hält Tabelle und SVG-Dateien synchron. Icon-Buttons haben Tooltip und zugänglichen Namen (kittest `get_by_label`).

P4. **Bausteine** in `theme.rs`: `primary`, `secondary`, `ghost`, `danger`, `icon_button`, `text_field`, `number_field`, `label`, `hotkey_chip`, `status_dot`, `hatch`, `focus_ring`, `Motion`/`motion(ctx)`/`ease` (R§2.3, R§6). Zustände: Hover eine Stufe heller, Pressed eine dunkler, Disabled 40 % (eigene Bausteine), Fokus 2 px `focus_ring` mit 1 px Abstand. Keine Schatten (`Shadow::NONE`), Radien 3/4/6.

P5. **Fensteraufbau:** Regionen aus reiner Funktion `layout::regions` (R§7.1): Header 68, Navigation 190–220, Arbeitsfläche ≥ 560, Inspector 260–280 nur bei gewählter Zone, unter 1100 px Fensterbreite als Overlay von rechts, Fußzeile 48, Log zwischen Arbeitsfläche und Fußzeile (≤ 40 % Höhe). Tab-Reihenfolge Header → Navigation → Arbeitsfläche → Inspector → Fußzeile. Fenster-Minimum 960 × 600, Start 1280 × 800.

P6. **Header:** Logo + „HerdCtrl“, Palette-Feld mit `search`-Icon, „Search actions…“, Chip `Ctrl K`; rechts Update-Hinweis (falls vorhanden, Popup mit Update now/What's new wie heute), Tray-Status (Punkt + Text, „Start“ wenn aus), „Save“ (Secondary, nur bei Änderungen, Chip `Ctrl S`), Primary **LAUNCH** (`play`) bzw. **ABORT · n / m** (`stop`). Genau eine gefüllte Goldfläche je Ansicht.

P7. **Navigation:** Label „Workspaces“, Einträge 36 hoch (Name, rechts Zonenanzahl in `caption`; Hover `bg_raised`; aktiv `bg_raised` + 3 px Gold links + 600), darunter Ghost „New workspace“ (`plus`). Unten „Displays“ (`monitors`) und „Settings“ (`settings`). `enum Page { Workspace, Displays, Settings }`.

P8. **Arbeitsfläche:** Titelzeile (Name als rahmenloses Feld in `heading`, Hotkey-Chip + Recorder, Toolbar Secondary „Draw zone“, „Align edges“, „Identify“, Icon-Button „More“ mit „Duplicate workspace“ und „Delete workspace…“), Hinweiszeile (Überlappung, Display fehlt mit „Reassign“, Display-Fehler) in `text_muted` mit `warning`-Icon, Monitor-Karte, Label „Launch sequence“ + Tabelle. Leerzustände: ohne Workspace die Erststart-Karte im neuen Stil (R§10.9); Workspace ohne Zone: „Draw a zone on a display to start.“ + Secondary „Draw zone“.

P9. **Karte:** Monitore wie heute (Geometrie `preview_screens`, Interact-Ids unverändert), Beschriftung `1 · DP-2 · 1920 × 1200` in `caption`, Taskleiste/Topbar schraffiert `border_subtle`. Sechs Zonenzustände nach DESIGN §5 (R§7.5): Idle, Selected (Maße `W × H px`, Griffpunkte an allen vier Ecken, Resize an allen vier Ecken), Pending (gestrichelt), Placing (Puls 12 ↔ 24 %, „placing…“), Placed, Failed (Kurzgrund). Launch-Zustand bestimmt Rahmen/Füllung, Auswahl ergänzt Maße/Griffe. Überlappung: gestrichelter `border_strong` + Hinweiszeile, nicht rot. Placed/Failed bleiben bis zur nächsten Änderung oder zum nächsten Launch.

P10. **Tastatur auf der Karte:** Zone fokussierbar (Tab in Zonenreihenfolge), Pfeil = 1 % verschieben, Shift+Pfeil = 1 % Größe, mit Einrasten außer bei Alt oder Snap aus; Fokusring 2 px `focus_ring`; Esc nimmt den Fokus; `Delete` löscht die fokussierte Zone mit Rückfrage. Reine Funktion `nudge` mit Tests.

P11. **Launch-Sequenz** (`sequence.rs`, ersetzt `zone_list.rs`): Zeilen 32 hoch, Spalten `#`, Application, Display, Delay (`500 ms`), Status (`—` im Leerlauf, sonst Waiting/Placing/Placed/Failed mit Punkt). Drag-Handle bei Hover, `reorder` unverändert (Reihenfolge = Array `zones`). Gewählte Zeile = gewählte Zone (`accent_soft` + 3 px Gold). Klick wählt die Zone.

P12. **Inspector:** Titel „Zone n“ (`title`), im Overlay Icon-Button „Close“; Felder Name, Application-Karte („Change“; fehlende App: Pfad in Mono, „Not installed“ in `text_danger`), Program in terminal, Display (ComboBox), Geometrie 4 Felder mit Label „% of work area“ und px-Zeile darunter, Delay mit Einheit ms, Advanced (Custom command, Run in terminal), Danger „Delete zone“ **mit Rückfrage**. Inhalte und Validierung wie heute `zone_editor.rs`.

P13. **Launch-Zustände und Abort** (R§3.2, R§3.3): `Outcome::Placing` (nicht final) vor der Positionierung; `launch(..., cancel: Arc<AtomicBool>)`; bei Abbruch je offener Zone `Failed("Aborted")`; Prozesse werden nie beendet, PID-Prüfung und Wayland-Regeln unverändert. Tray übergibt ein nie gesetztes Token und meldet `Placing` nicht. `launch_run::ZoneState = Waiting | Placing | Placed {reused, after} | Failed(String)`; `summary()` → `6 of 6 placed in 5.0 s` bzw. `4 of 6 placed, 2 failed in 7.3 s` (bzw. `…, aborted`).

P14. **Fußzeile und Event-Log:** Status-Punkt, `HH:MM:SS · <summary>` des letzten Launchs oder „Unsaved changes“/„Ready“, rechts Ghost „Show event log“/„Hide event log“, bei Fehlern Secondary „Retry n failed“. Log: `EventLog` (max 500 Einträge), Zeilen `Zeit  LEVEL  Text` in Mono 12, `OK` grün, `RUN` gold (`status_run`), `ERR` rot, `INFO` muted; Quellen Launch, Reports, Save, Tray, Update, Identify, Display-Fehler. Lokale Zeit über `os::clock::local_hms()` (Linux `localtime_r`, Windows `GetLocalTime`).

P15. **Command Palette:** `actions.rs` mit `enum Action` (R§7.8, mindestens: NewWorkspace, DuplicateWorkspace, DeleteWorkspace, SelectWorkspace(i), Launch, Abort, RetryFailed, Save, DrawZone, AlignEdges, Identify, RefreshDisplays, DeleteZone, ChooseApplication, RecordHotkey, ToggleEventLog, ShowWorkspace, ShowDisplays, ShowSettings, ToggleSnap, ToggleAutostart, SetAppearance(..), StartTray, UpdateNow, ReleaseNotes, OpenPalette). Jede Aktion hat Label, Gruppe, Icon, optional Kürzel. Lokale Kürzel: `Ctrl K` Palette, `Ctrl S` Save, `Ctrl Enter` Launch, `Esc` Abort/Schließen, `Ctrl N` New workspace, `Ctrl D` Draw zone, `Ctrl L` Event log, `Ctrl ,` Settings, `Ctrl 1…9` Workspace. Palette als Panel unter dem Header-Feld, Filter als reine Funktion, Up/Down/Enter/Esc, deaktivierte Aktionen sichtbar und nicht ausführbar; Workspaces zeigen ihren globalen Hotkey (`Win`/`Super` über `SUPER_LABEL`) als Chip. Alle Header-/Navigation-/Toolbar-/Fußzeilen-Klicks und Kürzel laufen über `Dashboard::run(Action)`.

P16. **Seiten:** Displays (Backend-/Bridge-Status mit den Texten aus `os::Backend`, Display-Fehler, „Identify displays“, „Refresh displays“, Tabelle `#`, Name, Resolution, Scale, Work area, Position) und Settings (Appearance System/Dark/Light → `ui.json`; Snap to edges; Start at login; Pfad von `layouts.json`; Version; Anzeige „Reduced motion: on/off (system)“).

P17. **Bewegung:** 120 ms Hover, 180 ms Auswahl, 220 ms Inspector/Log (schieben), Puls 800 ms, Kurve `cubic-bezier(0.2, 0, 0, 1)`. Reduzierte Bewegung aus dem System (Windows `SPI_GETCLIENTAREAANIMATION`, GNOME `enable-animations` über das Settings-Portal) auf dem Theme-Worker; dann alle Dauern 0 und Puls statisch. Repaint 16 ms nur, solange eine Zone Placing ist oder eine Animation läuft.

P18. **Wording:** „Workspace“ statt „View“ in UI, Tray-Menü (`No workspaces yet`), Benachrichtigungen, Fehlertexten (`config.rs`, `launcher.rs`), GNOME-Extension-Text, CLI-Hilfe, Handbüchern, README, run-app-Skill; „Display“ statt „Monitor“ in UI-Texten. Standardname „Workspace n“. `struct View`/JSON `views` bleiben (Doc-Kommentar). Sprache nach DESIGN §9 (kein „Successfully“, keine Ausrufezeichen).

P19. **Nebenflächen:** App-Picker, Hotkey-Recorder (Anzeige als Chip, `hotkey_input::parts`), Identify-Fenster, Dialoge (Delete workspace, Delete zone, Close mit ungespeicherten Änderungen) im neuen Stil.

P20. **Tests:** bestehende Tests angepasst, nicht gestrichen (Interaktion, Canvas, Sequenz, Theme-Kontrast für alle Text/Grund-Paare beider Themen, Launch-Run, Tray-Menü). Neu: Icon-Sync, Glyphen, `layout::regions`, `nudge`, Palette-Filter, `ease`, `EventLog`, Abort im Launcher (`abort_ends_waiting_zones_without_killing`), kittest „Ctrl K → `log` → Enter öffnet das Log“, „Pfeil rechts verschiebt Zone um 1 %“. Snapshots: alle bisherigen Zustände plus Palette offen, Log offen, Overlay bei 960 px, Displays, Settings, Icon-Tafel; gerendert und angesehen, dunkel und hell.

P21. **Doku und Messung:** `docs/design-system.md` neu aus DESIGN.md (Deutsch, Verweis auf `theme.rs`/`tokens.rs`), beide Handbücher (Kapitel Oberfläche, Workspaces, Zonen/Tastatur, Launch-Sequenz/Abort, Command Palette, Event-Log, Displays, Settings, Schriften), README (Features, Galerie neu, Font-Lizenz), Changelogs, `docs/images/README.md`, run-app-Skill, `VALIDATION.md` (Binärgröße Windows lokal, Linux aus CI; Startzeit und Speicher Windows mit Methode und Datum).

## 3. Rulings (Stufe 3)

- R1 Navigationseintrag heißt „Displays“ (DESIGN §9 legt „Display“ fest), Icon `monitors` — Widerspruch im Kit — Kosten falls falsch: ein Label.
- R2 Resize an allen vier Ecken — DESIGN zeigt Griffpunkte an allen Ecken; Griffe ohne Funktion wären irreführend — Kosten: kleine Canvas-Änderung.
- R3 Abort beendet die Fenstersuche, nie Prozesse — Regel „nur eigene Prozesse beenden“ und Datenverlust beim Benutzer — Kosten: Folgeaufgabe „Abort and close“.
- R4 Start 1280 × 800, Minimum 960 × 600 — DESIGN §4 — Kosten: eine Zeile.
- R5 Disabled 40 % nur in eigenen Bausteinen, egui-Standardwidgets bleiben 50 % — egui hat den Wert fest — Kosten: kaum sichtbar.
- R6 Save bleibt explizit, Retry bleibt, Erststart-Karte bleibt — Tray bindet Hotkeys beim Speichern neu; Retry und GNOME-Hinweis sind bestehende Funktionen — Kosten: DESIGN-Abweichung, im Design-System dokumentiert.
- R7 Keine Warnfarbe — DESIGN „sonst nur Grautöne“ — Kosten: Überlappung weniger auffällig, dafür Hinweiszeile mit Icon.
- R8 Icons als Vektordaten ohne neue Crate, Schriften Plex statt Inter/JetBrains — PRD 6 Größe, keine Abhängigkeiten — Kosten: eigener Interpreter (~350 Zeilen).
- R9 Rust-Typen und JSON-Schlüssel bleiben `View`/`views` — Kompatibilität, kleiner Diff — Kosten: Begriffsbruch nur im Code.
- R10 Erweiterungstext „Workspace n“ wirkt erst nach Neuinstallation der GNOME-Erweiterung und Neuanmeldung — macht der Benutzer — Kosten: keine.
- R11 `DESIGN.md` und das ZIP bleiben unversioniert in der Wurzel (Dateien des Benutzers); verbindlich im Repo ist `docs/design-system.md` (CLAUDE.md) — Kosten: keine.
- R12 PRD §4.9 neu, Wording 4.3/4.4/4.5 auf Workspace — Benutzerentscheidung 2026-12-09.
