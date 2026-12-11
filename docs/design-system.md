# HerdCtrl – Designsystem „Command Center in Grün und Gold“

Verbindliche Regeln für jede Oberfläche des Editors. Quelle der Gestaltung ist `DESIGN.md` (Stand v1, 2026-12-09, Datei des Benutzers in der Repo-Wurzel, unversioniert). **Quelle der Werte im Code** ist `src/ui/theme/tokens.rs` (Farben, Maße, Bewegung, wörtlich aus dem Kit, dazu `STATUS_ERROR_SOFT`) und `src/ui/theme.rs` (`Palette`, Textstile, Bausteine, Bewegung). Diese Datei beschreibt, wofür die Werte da sind, und hält die Abweichungen von `DESIGN.md` fest. Bei Widerspruch gilt diese Datei, dann `DESIGN.md`.

## Leitgedanken

1. **Die Monitor-Karte und die Launch-Sequenz sind das Produkt.** Alles andere ordnet sich unter.
2. **Farbe ist Bedeutung, nicht Dekoration.** Gold = Aktion und Auswahl. Grün = erledigt, gesund. Rot = Fehler, Löschen. Sonst nur Grautöne.
3. **Eine Sache, ein Ort.** Jede Information und jede Aktion existiert einmal (ein Launch-Button, eine Anwendungsliste).
4. **Zahlen sind exakt.** Maße, Delays, Hotkeys und Logs stehen in Monospace mit Einheit (`500 ms`, `60 %`, `1542 × 1392 px`).
5. **Ruhe im Leerlauf.** Status erscheint nur, wenn er etwas aussagt. Kein Glow, keine Verläufe, keine Schatten.

## Farben

Jede Farbe kommt aus `Palette` (`theme::palette(ctx)`), nie als `Color32::from_rgb` oder Literal außerhalb von `theme.rs` und `tokens.rs`. Fehlt eine Rolle, kommt sie zuerst als Rolle in `Palette` (Werte in `tokens::dark` und `tokens::light`) und erst dann in die Komponente. Das Thema wechselt nur die Palette; Maße, Schriften und Icons bleiben gleich.

| Rolle (`Palette`) | Dunkel | Hell | Verwendung |
|---|---|---|---|
| `bg_base` | `#0B0B0C` | `#F6F4EE` | Fensterhintergrund, Monitorflächen |
| `bg_surface` | `#141416` | `#FFFFFF` | Panels, Eingabefelder, Tabelle, Popups |
| `bg_raised` | `#1D1D20` | `#ECE9E1` | Zonen im Ruhezustand, aktiver Workspace, Hover |
| `border_subtle` | `#2A2A2E` | `#D9D5CA` | Trennlinien, Feldrahmen, Schraffur |
| `border_strong` | `#55524B` | `#A7A297` | Zonenrahmen, wartende Elemente |
| `text_primary` | `#EDEAE3` | `#151515` | Fließtext, Werte |
| `text_muted` | `#A7A297` | `#5C5850` | Labels, Meta-Angaben, Platzhalter |
| `accent` | `#FFB000` | `#FFB000` | Launch-Button, Auswahl, „läuft gerade“ |
| `accent_hover` / `accent_pressed` | `#FFC233` / `#E09A00` | gleich | Hover und Pressed auf Gold-Flächen |
| `accent_soft` | `#FFB000` @ 12 % | `#FFB000` @ 20 % | Füllung ausgewählter Zonen und Zeilen |
| `on_accent` | `#0B0B0C` | `#0B0B0C` | Text und Icons auf Gold |
| `status_ok` | `#3DDC84` | `#1E8E4E` | Platziert, Tray aktiv, letzter Launch ok |
| `status_ok_soft` | `#3DDC84` @ 10 % | `#1E8E4E` @ 12 % | Füllung platzierter Zonen |
| `status_run` | `#FFB000` | `#B87A00` | Gold als Text oder Linie (Log `RUN`, Links) |
| `status_idle` | `#55524B` | `#A7A297` | Wartet, ungespeichert, bereit |
| `status_error` | `#FF5A4F` | `#C6362C` | Fehlerrahmen, Fehlerpunkt |
| `status_error_soft` | `#FF5A4F` @ 10 % | `#C6362C` @ 12 % | Füllung fehlgeschlagener Zonen |
| `text_danger` | `#FF8A80` | `#B3261E` | Fehlertext, „Delete zone“ |
| `focus_ring` | `#FFD060` | `#B87A00` | Tastaturfokus |

Regeln:

- Gold nie für reine Information. Wenn nichts anklickbar oder ausgewählt ist, ist nichts gold.
- Pro Ansicht genau **eine** gefüllte Gold-Fläche: der Launch- bzw. Abort-Button.
- Status nie nur über Farbe: immer zusätzlich ein Wort (*Waiting*, *Placing*, *Placed*, *Failed*) oder Icon.
- Text mindestens 4,5 : 1 gegen seinen Hintergrund (WCAG AA). `text_muted` steht nie unter 12 px auf `bg_raised` (Zonenzahl und Zonennummer sind deshalb Mono 12). Der Test `text_colors_keep_readable_contrast` prüft alle Text/Grund-Paare beider Themes; ein neues Paar muss dort aufgenommen werden.
- **Statustext im hellen Theme:** Grün und Gold erreichen dort als Text keine 4,5 : 1. `theme::status_text(&palette, status)` liefert die Statusfarbe nur, wenn sie auf `bg_surface` und `bg_base` 4,5 : 1 hält, sonst `text_primary`. Text (Log-Tags, Statuswörter) geht immer durch diese Funktion; Punkte, Rahmen und Icons nutzen die echte Statusfarbe. Das ist eine Abweichung von `DESIGN.md`, das helle Theme nur als Vorschlag führt.
- Keine Verläufe, keine Glows, keine Schlagschatten (`Shadow::NONE`). Tiefe entsteht nur durch die drei Hintergrundstufen.

## Schrift

IBM Plex Sans Condensed 2.3.1 (Regular, Medium, SemiBold, Bold) und IBM Plex Mono 2.5.0 (Regular), eingebettet aus `assets/fonts` (SIL OFL 1.1, Lizenztexte daneben). egui-eigene Schriften sind bewusst nicht dabei (Speicher und Programmgröße). Jedes Zeichen im UI muss in Plex vorkommen oder gezeichnet werden: erlaubt sind `· × — … % →`; der Test `fonts_cover_every_special_character` prüft das für alle Familien.

Familien in `theme.rs`: `Proportional` (Regular), `theme::medium()`, `theme::semibold()`, `theme::bold()` (Namen `medium`, `semibold`, `bold`), `Monospace` (Plex Mono); jede mit Fallback auf die anderen. Textstile gibt es als `theme::Role`; `Role::font()` ist die einzige Quelle für Größe und Familie, `theme::text(role, …)` liefert `RichText` mit Buchstabenabstand und Versalien.

| `Role` | Schrift | Größe | Verwendung |
|---|---|---|---|
| `Heading` | Plex Sans Condensed SemiBold | 20 | Workspace-Name |
| `Title` | SemiBold | 17 | Inspector-Titel |
| `Body` | Regular | 14 | Standardtext, Buttons |
| `Strong` | SemiBold | 14 | App-Namen, aktive Einträge |
| `Primary` | Bold, Versalien, +0,08 em | 15 | nur Launch/Abort |
| `Label` | Medium, Versalien, +0,1 em | 12 | Abschnittsüberschriften |
| `Mono` | Plex Mono | 12 | Maße, Delays, Eingaben, Log |
| `Caption` | Plex Mono | 11 | Monitor-Beschriftung, Hotkey-Chips |

Schreibweise: Buttons in Satzschreibung („Draw zone“), Versalien nur für `Label` und den Launch-Button. Zahlen mit Einheit und Leerzeichen, echtes `×`. Die Zeilenhöhe folgt den Schriftmetriken von egui; die Werte 1,4 (Text), 1,7 (Log) und 1,0 (Buttons) aus `DESIGN.md` sind angenähert: Log-Zeilen sind 20 px hoch, Tabellenzeilen 32, Buttons zentrieren ihren Text in fester Höhe.

## Maße

Alle aus `tokens.rs`, nie als Literal im UI-Code.

- Abstandsskala `SPACE`: 2, 4, 6, 8, 12, 16, 20, 24, 32. 6 zwischen Label und Feld, 8 zwischen gleichartigen Controls, 12 zwischen Blöcken, 20 als Panel-Innenabstand.
- Radien: Zone 3 (`RADIUS_ZONE`), Control 4 (`RADIUS_CONTROL`), Panel 6 (`RADIUS_PANEL`). Nichts ist runder als 6, außer Status-Punkte (7 px).
- Linien: 1 px Standard, 2 px für Auswahl und Status an Zonen, 3 px als Markierung am linken Rand (aktiver Workspace, gewählte Zeile).
- Höhen: Toolbar-Button und Icon-Button 30, Eingabefeld 34, Secondary und Danger 36, Primary 44 (`CONTROL_*`).
- Icons 16 px (`ICON`), 20 px im Logo und in leeren Zuständen (`ICON_LARGE`).

### Fensteraufbau

| Bereich | Maß | Inhalt |
|---|---|---|
| Header | 68 hoch | Logo, Command Palette, Update-Hinweis, Tray-Status, Save, Launch |
| Navigation | 190–220 breit | Workspaces, unten Displays und Settings |
| Arbeitsfläche | flexibel, min. 560 | Titelzeile, Hinweiszeile, Monitor-Karte, Launch-Sequenz |
| Inspector | 260–280 breit | nur bei gewählter Zone; unter 1100 px Fensterbreite als Overlay von rechts |
| Log | bis 40 % der Fensterhöhe | zwischen Arbeitsfläche und Fußzeile |
| Fußzeile | 48 hoch | Status, „Show event log“, bei Fehlern „Retry n failed“ |

Die Regionen berechnet die reine Funktion `layout::regions`. Fenster: Start 1280 × 800, Minimum 960 × 600. Tab-Reihenfolge: Header → Navigation → Arbeitsfläche → Inspector → Fußzeile.

## Bausteine (`theme.rs`)

| Funktion | Zweck |
|---|---|
| `primary_button` | Die eine Gold-Fläche: **LAUNCH** (`play`) bzw. **ABORT · n / m** (`stop`), 44 hoch |
| `secondary_button` | Normale Aktion (Draw zone, Align edges, Identify, Save), 36 hoch |
| `toolbar_button` | Wie Secondary, 30 hoch, optional gewählt (`accent_soft`, Rahmen `accent`) |
| `ghost_button` | Textaktion ohne Rahmen (Show event log, New workspace) |
| `danger_button` | Rahmen `border_subtle`, Text `text_danger` (Delete zone, immer mit Rückfrage) |
| `icon_button` | 30 × 30, Pflicht: Tooltip, der zugleich der zugängliche Name ist |
| `text_field`, `number_field` | 34 hohe Eingaben; Fokus: Rahmen `accent` plus Fokusring |
| `label` | Abschnitts-Label (`Role::Label`, `text_muted`) |
| `hotkey_chip` | Tastenkombination als Chip (`Ctrl Shift D`), Teile mit Leerzeichen |
| `status_dot`, `hatch`, `focus_ring` | 7-px-Punkt, Schraffur für reservierte Bereiche, 2-px-Fokusring mit 1 px Abstand |

Zustände: Hover = eine Stufe heller (Übergang 120 ms), Pressed = eine dunkler, Fokus = 2 px `focus_ring`. Neue Oberflächen setzen sich aus diesen Bausteinen zusammen; ein neuer Baustein kommt nach `theme.rs`, nicht in die Komponente. Buttons haben Primary-Gold nur einmal je Ansicht.

### Zone, Tabelle, Palette, Log

- **Zone, sechs Zustände** (Canvas): Idle (1 px `border_strong`, `bg_raised`), Selected (2 px `accent`, `accent_soft`, Maße, Griffe an allen vier Ecken), Waiting (gestrichelt `border_strong`), Placing (2 px `accent`, Puls 12 ↔ 24 %, „placing…“), Placed (2 px `status_ok`, `status_ok_soft`), Failed (2 px `status_error`, `status_error_soft`, Kurzgrund). Der Launch-Zustand bestimmt Rahmen und Füllung, die Auswahl ergänzt Maße und Griffe. Eine Überlappung zeigt gestrichelten `border_strong` plus Hinweiszeile, nicht Rot.
- **Launch-Sequenz** (`sequence.rs`): Zeilen 32 hoch, Spalten `#`, Application, Display, Delay, Status (`—` im Leerlauf). Die Zeilenfolge ist die Startreihenfolge; ziehen über den Drag-Handle. Gewählte Zeile = gewählte Zone.
- **Command Palette** (`command_palette.rs`, `actions.rs`): `Ctrl K`, Panel unter dem Header-Feld, jede Aktion mit Label, Gruppe, Icon und Kürzel; deaktivierte Aktionen bleiben sichtbar.
- **Event-Log** (`event_log.rs`): Zeilen `Zeit  LEVEL  Text` in Mono 12; `OK` grün, `RUN` gold, `ERR` rot, `INFO` `text_muted` (Texte über `status_text`).

## Icons

`src/ui/icons.rs`: `enum Icon` mit 48 Varianten, gezeichnet aus Vektordaten mit egui-Shapes in einer `Color32` (`Icon::paint`, `Icon::ui`); keine Zusatz-Crate. Die Quellen sind die SVGs in `assets/icons` (16 × 16, Strich 1,5 px, runde Enden, `currentColor`); ein Test hält Tabelle und Dateien synchron. Icons erben die Textfarbe, nie eigene Farben. Größen 16, 20 (Logo, leere Zustände), 14 in dichten Zeilen. Gefüllt sind nur Transport und Status (`logo`, `play`, `stop`, `pause`, `status-dot`, Punkte in `more` und `drag-handle`, Hälfte in `theme`).

**Keine Symbolzeichen als Text.** `▶ ▢ ↻ ✓ ! ↑ ↓` und Ähnliches sind verboten; dafür gibt es Icons. Fehlt eines, kommt ein neues SVG nach `assets/icons` und ein Eintrag in `icons.rs` (gleiche Strichstärke, auf halbe Pixel ausgerichtet, höchstens zwei Formen plus ein Detail), nicht ein Zeichen im Text. Icon-only-Buttons brauchen immer Tooltip und zugänglichen Namen. Noch offen: Tray- und App-Icon im neuen Stil (das `logo`-Glyph ist die Vorlage).

## App-Icons

App-Icons sind Bitmaps der Anwendung, keine Vektor-Icons: unter Windows das Shell-Icon mit 48 px, unter Linux ein PNG aus dem Icon-Theme, aus `hicolor` oder `pixmaps`. Sie erscheinen nur im Picker (30 px) und im Inspector (34 px), gezeichnet von `app_tile` ohne Kachel und ohne Tönung. Ohne Icon bleibt die Buchstabenkachel (`accent_soft`, Glyph in `accent`, `Role::Strong`, `>_` für Terminals, `?` ohne Namen). Die Bilder werden im Gamma-Raum vormultipliziert wie die Soft-Farben, nie über `from_rgba_unmultiplied`. Nicht in Sequenz und Karte. Der Satz „Icons erben die Textfarbe, nie eigene Farben“ gilt für das Vektor-Set; App-Icons sind die Ausnahme.

## Bewegung (`theme::motion`)

`theme::motion(ctx)` liefert `Motion` mit `hover` 120 ms, `select` 180 ms, `panel` 220 ms (Inspector und Log schieben, nicht einblenden), `pulse` 800 ms. Kurve `cubic-bezier(0.2, 0, 0, 1)` (`theme::ease`), kein Überschwingen. `theme::animate` und `theme::pulse` setzen sie um. Bei reduzierter Bewegung im System (Windows `SPI_GETCLIENTAREAANIMATION`, GNOME `enable-animations`, gelesen auf dem Theme-Worker, `theme::set_reduced_motion`) sind alle Dauern 0 und der Puls ist eine statische Füllung. Neu gezeichnet wird alle 16 ms nur, solange eine Zone *Placing* ist oder eine Animation läuft.

## Bedienung

Alles ist per Tastatur erreichbar. Auf der Karte: Zone fokussieren (Tab), Pfeil verschiebt um 1 %, `Shift` + Pfeil ändert die Größe, `Alt` setzt das Einrasten aus, `Delete` löscht mit Rückfrage, `Esc` nimmt den Fokus. Der Fokusring ist immer sichtbar und heller als die Auswahl. Klickflächen mindestens 30 × 30. Kürzel: `Ctrl K`, `Ctrl S`, `Ctrl Enter`, `Esc`, `Ctrl N`, `Ctrl D`, `Ctrl L`, `Ctrl ,`, `Ctrl 1…9`; alle laufen wie die Klicks über `Dashboard::run(Action)`.

## Sprache der Oberfläche

Englisch, kurz, Verben zuerst. Keine Ausrufezeichen, kein „Successfully“; Ergebnisse als Fakt (`6 of 6 placed in 5.0 s`). Fehler sagen, was passiert ist und was hilft. Feste Begriffe: **Workspace** (nie View oder Profile), **Zone**, **Display** (in UI-Texten statt Monitor), **Launch**, **Delay**. Im Code und in `layouts.json` bleiben `View` und `views`.

## Abweichungen von `DESIGN.md`

| Punkt | Abweichung | Grund |
|---|---|---|
| Save, Retry, Erststart-Karte | bleiben (Save explizit mit `Ctrl S`, „Retry n failed“, Karte beim ersten Start) | Der Tray bindet Hotkeys beim Speichern neu; Retry und GNOME-Hinweis sind bestehende Funktionen (R6) |
| Warnfarbe | keine; Hinweise in `text_muted` mit `warning`-Icon | `DESIGN.md`: sonst nur Grautöne (R7) |
| Navigation | Eintrag heißt „Displays“ (Icon `monitors`), nicht „Monitors“ | `DESIGN.md` §9 legt „Display“ fest (R1) |
| Disabled 40 % | nur in den eigenen Bausteinen; egui-Standardwidgets bleiben bei 50 % | egui hat den Wert fest (R5) |
| Statustext hell | `status_text` fällt auf `text_primary` zurück | Kontrast unter 4,5 : 1 (B7) |
| Soft-Farben | Alpha-Werte stehen wie im Kit in `tokens.rs`; helle Variante 12 bzw. 20 % | Auf hellem Grund sind 10 bis 12 % kaum zu sehen; dazu `STATUS_ERROR_SOFT` als ergänzte Rolle. Durchscheinende Tokens werden im Gamma-Raum vormultipliziert (`Color32::gamma_multiply`, nie `from_rgba_unmultiplied`, das linear vormultipliziert und dreimal zu kräftig malt); so mischen sie wie CSS-`rgba()` auf jedem Grund. Der Test `soft_roles_blend_like_css` prüft das |
| Zeilenhöhe | angenähert über egui-Metriken | egui kennt keine relative Zeilenhöhe je Text |
| Zonenzahl, Zonennummer | Mono 12 statt Caption 11 auf `bg_raised` | `text_muted` nie unter 12 px auf `bg_raised` (K15) |
| Resize | an allen vier Ecken | Griffe ohne Funktion wären irreführend (R2) |
| Abort | beendet die Fenstersuche, nie Prozesse | Datenverlust beim Benutzer vermeiden (R3) |

## Prüfen

Sichtbare Änderungen prüfst du mit `cargo test --locked render_ui_snapshots -- --ignored` in beiden Themes (`target/ui-snapshots/`, unter anderem Palette offen, Log offen, Overlay bei 960 px, Displays, Settings und die Icon-Tafel). Ändert sich eine Fläche aus der README-Galerie, erzeugst du die Bilder mit `render_docs_screenshots` neu (siehe [images/README.md](images/README.md)).
