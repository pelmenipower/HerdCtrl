# HerdCtrl – DESIGN.md

Verbindliche Gestaltungsregeln für die HerdCtrl-Oberfläche (Richtung „Command Center in Grün und Gold“).
Dieses Dokument ist die Quelle der Wahrheit. Die Werte stehen maschinenlesbar in `tokens.json`,
als Rust-Konstanten in `tokens.rs` und als CSS-Variablen in `tokens.css`.

Stand: v1, 2026-12-09. Das UI-Framework der App ist noch nicht festgelegt in diesem Dokument;
alle Angaben sind framework-neutral in logischen Pixeln (dp) formuliert.

---

## 1. Leitgedanken

1. **Die Monitor-Karte und die Launch-Sequenz sind das Produkt.** Alles andere ordnet sich unter.
2. **Farbe ist Bedeutung, nicht Dekoration.** Gold = Aktion und Auswahl. Grün = erledigt/gesund. Rot = Fehler/Löschen. Sonst nur Grautöne.
3. **Eine Sache, ein Ort.** Jede Information und jede Aktion existiert genau einmal (ein Launch-Button, eine App-Liste).
4. **Zahlen sind exakt.** Maße, Delays, Hotkeys und Logs stehen immer in Monospace mit Einheit.
5. **Ruhe im Leerlauf.** Status erscheint nur, wenn er etwas aussagt. Kein Glow, keine Verläufe, keine Schatten.

---

## 2. Farben

### 2.1 Dunkles Theme (Standard)

| Token | Wert | Verwendung |
|---|---|---|
| `bg.base` | `#0B0B0C` | Fensterhintergrund, Monitorflächen |
| `bg.surface` | `#141416` | Panels, Eingabefelder, Tabelle |
| `bg.raised` | `#1D1D20` | Zonen im Ruhezustand, aktiver Workspace, Hover |
| `border.subtle` | `#2A2A2E` | Trennlinien, Feldrahmen |
| `border.strong` | `#55524B` | Zonenrahmen, wartende Elemente |
| `text.primary` | `#EDEAE3` | Fließtext, Werte |
| `text.muted` | `#A7A297` | Labels, Meta-Angaben, Platzhalter |
| `accent` | `#FFB000` | Launch-Button, Auswahl, „läuft gerade“ |
| `accent.hover` | `#FFC233` | Hover auf Gold-Flächen |
| `accent.pressed` | `#E09A00` | Gedrückt |
| `accent.soft` | `#FFB000` @ 12 % | Füllung ausgewählter Zonen/Zeilen |
| `on.accent` | `#0B0B0C` | Text und Icons auf Gold |
| `status.ok` | `#3DDC84` | Platziert, Tray aktiv, letzter Launch ok |
| `status.ok.soft` | `#3DDC84` @ 10 % | Füllung platzierter Zonen |
| `status.idle` | `#55524B` | Wartet |
| `status.error` | `#FF5A4F` | Fehler-Rahmen, Fehler-Punkt |
| `text.danger` | `#FF8A80` | Fehlertext, „Delete zone“ |
| `focus.ring` | `#FFD060` | Tastaturfokus |

### 2.2 Helles Theme (Vorschlag, noch nicht als Mockup geprüft)

| Token | Wert |
|---|---|
| `bg.base` / `bg.surface` / `bg.raised` | `#F6F4EE` / `#FFFFFF` / `#ECE9E1` |
| `border.subtle` / `border.strong` | `#D9D5CA` / `#A7A297` |
| `text.primary` / `text.muted` | `#151515` / `#5C5850` |
| `accent` (Flächen) | `#FFB000` mit Text `#0B0B0C` |
| `status.run` (Gold als Text/Linie) | `#B87A00` |
| `status.ok` / `status.error` / `text.danger` | `#1E8E4E` / `#C6362C` / `#B3261E` |

Gold ist auf hellem Grund als Text zu schwach, deshalb dort `#B87A00` für Linien und Text und `#FFB000` nur für gefüllte Flächen.

### 2.3 Regeln

- Gold nie für reine Information verwenden. Wenn nichts anklickbar oder ausgewählt ist, ist nichts gold.
- Pro Ansicht genau **eine** gefüllte Gold-Fläche: der Launch-Button.
- Status nie nur über Farbe: immer zusätzlich Text (`Placing`, `Placed`, `Failed`) oder Icon.
- Kontrast: Text mindestens 4,5 : 1 gegen seinen Hintergrund. `text.muted` nie auf `bg.raised` unter 12 px.
- Keine Verläufe, keine Glows, keine Schlagschatten. Tiefe entsteht nur durch die drei Hintergrundstufen.

---

## 3. Typografie

| Rolle | Schrift | Größe / Gewicht | Verwendung |
|---|---|---|---|
| `heading` | IBM Plex Sans Condensed | 20 / 600 | Workspace-Name |
| `title` | IBM Plex Sans Condensed | 17 / 600 | Inspector-Titel |
| `body` | IBM Plex Sans Condensed | 14 / 400 | Standardtext, Buttons |
| `body.strong` | IBM Plex Sans Condensed | 14 / 600 | App-Namen, aktive Einträge |
| `button.primary` | IBM Plex Sans Condensed | 15 / 700, Versalien, +0,08 em | nur Launch/Abort |
| `label` | IBM Plex Sans Condensed | 12 / 500, Versalien, +0,1 em | Abschnittsüberschriften |
| `mono` | IBM Plex Mono | 12–13 / 400 | Maße, Delays, Eingabewerte, Log |
| `caption` | IBM Plex Mono | 11 / 400 | Monitor-Beschriftung, Hotkey-Chips |

- Beide Schriften stehen unter der SIL Open Font License und dürfen in die Binary eingebettet werden.
- Zeilenhöhe: 1,4 für Text, 1,7 im Log, 1,0 in Buttons.
- Fallback: `system-ui` bzw. `Consolas`/`Menlo`.
- Schreibweise: Buttons in Satzschreibung („Draw zone“), Versalien nur für `label` und den Launch-Button.
- Zahlen mit Einheit und Leerzeichen: `500 ms`, `60 %`, `1542 × 1392 px` (echtes ×, kein x).

---

## 4. Raster, Abstände, Formen

- **Abstandsskala (4er-Basis):** 2, 4, 6, 8, 12, 16, 20, 24, 32.
  - 6 zwischen Label und Feld, 8 zwischen gleichartigen Controls, 12 zwischen Blöcken, 20 als Panel-Innenabstand.
- **Radien:** Zone 3, Control 4, Panel 6. Nichts ist runder als 6, außer Status-Punkte.
- **Linien:** 1 px Standard, 2 px für Auswahl und Status an Zonen, 3 px als Markierung am linken Rand (aktiver Workspace, ausgewählte Zeile).
- **Höhen:** Toolbar-Button 30, Eingabefeld 34, Sekundär-Button 36, Launch-Button 44.
- **Icons:** 16 px in Controls, 20 px im Logo und in leeren Zuständen.

### Fensteraufbau

| Bereich | Maß | Inhalt |
|---|---|---|
| Header | 68 hoch | Logo, Command Palette, Tray-Status, Launch |
| Navigation | 190–220 breit | Workspaces, unten Monitors und Settings |
| Arbeitsfläche | flexibel, min. 560 | Titelzeile, Monitor-Karte, Launch-Sequenz |
| Inspector | 260–280 breit | nur sichtbar, wenn eine Zone gewählt ist |
| Fußzeile | 48 hoch | letzter Launch, „Show event log“ |

Mindestgröße des Fensters: 960 × 600. Unter 1100 Breite klappt der Inspector als Overlay von rechts ein.

---

## 5. Komponenten

### Buttons

| Variante | Aussehen | Einsatz |
|---|---|---|
| Primary | Füllung `accent`, Text `on.accent`, 44 hoch | genau einmal: Launch bzw. Abort |
| Secondary | `bg.surface`, Rahmen `border.subtle` | Draw zone, Align edges, Identify |
| Ghost | transparent, ohne Rahmen | Show event log, Tabs |
| Danger | transparent, Rahmen `border.subtle`, Text `text.danger` | Delete zone (immer mit Rückfrage) |
| Icon | 30 × 30 bzw. 36 × 36, Pflicht: Tooltip + zugänglicher Name | Refresh, More |

Zustände für alle: Hover = eine Hintergrundstufe heller, Pressed = eine dunkler, Disabled = 40 % Deckkraft, Fokus = 2 px `focus.ring` mit 1 px Abstand.

Während eines Launchs wird der Primary-Button zu **Abort · n / m** (gleiche Farbe, Stop-Icon).

### Eingabefelder

- 34 hoch, `bg.surface`, Rahmen `border.subtle`, Werte in Monospace.
- Fokus: Rahmen `accent` plus Fokusring. Fehler: Rahmen `status.error` und ein Satz darunter in `text.danger`.
- Geometrie-Felder: Einheit steht im Label („% of work area“), das Ergebnis in px als Zeile darunter.

### Workspace-Eintrag

- Ruhe: transparent. Hover: `bg.raised`. Aktiv: `bg.raised`, 3 px Gold am linken Rand, Name in 600.
- Rechts die Anzahl der Zonen in `caption`.

### Monitor-Karte

- Monitore in echter Anordnung und im echten Seitenverhältnis, Fläche `bg.base`, darüber `caption` mit Nummer, Name, Auflösung.
- Die Taskleiste wird als nicht belegbarer Streifen gezeigt (schraffiert in `border.subtle`).

### Zone – sechs Zustände

| Zustand | Rahmen | Füllung | Zusatz |
|---|---|---|---|
| Idle | 1 px `border.strong` | `bg.raised` | Nummer in `text.muted` |
| Selected | 2 px `accent` | `accent.soft` | Maße in px, Griffpunkte an den Ecken |
| Pending | 1 px gestrichelt `border.strong` | keine | während Launch, noch nicht dran |
| Placing | 2 px `accent` | `accent.soft` | Text „placing…“, Puls 800 ms |
| Placed | 2 px `status.ok` | `status.ok.soft` | – |
| Failed | 2 px `status.error` | Rot @ 10 % | Kurzgrund, Details im Log |

### Launch-Sequenz (Tabelle)

- Spalten: `#`, Application, Display, Delay, Status. Zeilenhöhe 32, Trennlinie `border.subtle`.
- Die Reihenfolge der Zeilen ist die Startreihenfolge; Zeilen lassen sich ziehen (`drag-handle` erscheint bei Hover).
- Ausgewählte Zeile = ausgewählte Zone: `accent.soft` plus 3 px Gold links.
- Status ist im Leerlauf leer („—“) und zeigt nur während und nach einem Launch `Waiting`, `Placing`, `Placed`, `Failed`.

### Command Palette

- Feld im Header, öffnet mit `Ctrl K`. Ergebnisliste als Panel (`bg.surface`, Radius 6) direkt darunter.
- Jede Aktion der App ist hier erreichbar; rechts in der Zeile steht ihr Hotkey als Chip.

### Hotkey-Chip

- `caption`, Rahmen `border.subtle`, Radius 3, Innenabstand 2 × 6. Tasten mit Leerzeichen getrennt: `Ctrl Shift D`.

### Fußzeile und Event-Log

- Eine Zeile: Status-Punkt, Zeit und Ergebnis des letzten Launchs, rechts „Show event log“.
- Das Log klappt nach oben auf (max. 40 % der Fensterhöhe), Monospace 12, Zeilen `Zeit  LEVEL  Text`.
- `OK` grün, `RUN` gold, `ERR` rot, alles andere `text.muted`.

### Leere und Fehlerzustände

- Kein Workspace: ein Satz und ein Secondary-Button „New workspace“.
- Monitor fehlt (abgesteckt): betroffene Zonen gestrichelt, Hinweiszeile über der Karte mit „Reassign“.
- App nicht gefunden: Zeile `Failed`, im Inspector der Pfad und „Change“.

---

## 6. Icons

- **Raster:** 16 × 16, 1 px Schutzrand, `viewBox="0 0 16 16"`.
- **Strich:** 1,5 px, runde Enden und Ecken, `stroke="currentColor"`, keine Füllung.
- **Gefüllt** sind nur Transport und Status: `logo`, `play`, `stop`, `pause`, `status-dot`, die Punkte in `more`/`drag-handle`, die Hälfte in `theme`.
- **Farbe:** Icons erben die Textfarbe. Niemals eigene Farben im SVG.
- **Größen:** 16 (Standard), 20 (Logo, leere Zustände), 14 in dichten Zeilen.
- Icon-only-Buttons brauchen immer Tooltip und zugänglichen Namen.

| Gruppe | Icons |
|---|---|
| Marke | `logo` |
| Launch | `play`, `stop`, `pause`, `delay` |
| Fenster | `close`, `minimize`, `maximize`, `window`, `theme` |
| Navigation | `chevron-down`, `chevron-up`, `chevron-right`, `chevron-left`, `more`, `search`, `command` |
| Workspaces | `workspace`, `layout`, `plus`, `duplicate`, `edit`, `trash`, `drag-handle` |
| Zonen | `zone`, `draw-zone`, `align-edges`, `snap`, `grid`, `move`, `resize`, `pin`, `lock`, `eye` |
| Monitore | `monitor`, `monitors`, `identify`, `refresh` |
| System | `settings`, `hotkey`, `tray`, `power`, `log` |
| Status | `check`, `info`, `warning`, `error`, `status-dot` |

Dateien: `icons/<name>.svg` (48 Stück) und `icons/sprite.svg` mit allen als `<symbol>`.

Neue Icons: gleiche Strichstärke, auf halbe Pixel ausrichten (z. B. 2,5 / 13,5), maximal zwei Formen plus ein Detail.

**Noch offen:** Tray-Icon und App-Icon (.ico mit 16/24/32/48/256 px) sind nicht Teil dieses Sets. Das `logo`-Glyph ist dafür die Vorlage: Gold auf `bg.base`.

---

## 7. Bewegung

| Anlass | Dauer | Hinweis |
|---|---|---|
| Hover, Pressed | 120 ms | nur Farbe |
| Auswahl wechseln | 180 ms | Rahmen und Füllung |
| Inspector, Log auf/zu | 220 ms | schieben, nicht einblenden |
| Zone „placing“ | 800 ms Puls | Deckkraft der Füllung 12 % ↔ 24 % |

- Kurve: `cubic-bezier(0.2, 0, 0, 1)`. Kein Federn, kein Überschwingen.
- Bei „Animationen reduzieren“ im Betriebssystem: alle Übergänge 0 ms, der Puls wird zu einer statischen Füllung.

---

## 8. Bedienung und Barrierefreiheit

- Alles ist per Tastatur erreichbar; Tab-Reihenfolge: Header → Navigation → Arbeitsfläche → Inspector → Fußzeile.
- Zonen in der Karte: Pfeiltasten verschieben um einen Rasterschritt, `Shift` + Pfeil ändert die Größe, `Alt` setzt das Einrasten aus.
- Der Fokusring ist immer sichtbar und nie durch Gold-Auswahl ersetzt (Fokus ist heller: `focus.ring`).
- Klickflächen mindestens 30 × 30, der Launch-Button 44 hoch.
- Jede Statusfarbe hat ein Wort oder Icon als zweites Merkmal.

---

## 9. Sprache der Oberfläche

- Englisch, kurz, Verben zuerst: „Draw zone“, „Align edges“, „Show event log“.
- Keine Ausrufezeichen, kein „Successfully“. Ergebnis als Fakt: `6 of 6 placed in 5.0 s`.
- Fehler sagen, was passiert ist und was hilft: `Outlook did not open a window within 10 s. Raise the delay or check the path.`
- Begriffe fest: **Workspace** (nicht View/Profile mischen), **Zone**, **Display**, **Launch**, **Delay**.

---

## 10. Umsetzung in Rust

- `tokens.rs` in das UI-Crate legen; Farben sind `[u8; 4]` (RGBA) und lassen sich in jeden Framework-Farbtyp umwandeln.
- Schriften per `include_bytes!` einbetten und beim Start registrieren, damit die App ohne installierte Fonts gleich aussieht.
- Icons per `include_str!`/`include_bytes!` einbetten. `currentColor` vor dem Rendern durch die Token-Farbe ersetzen, falls der SVG-Renderer es nicht auflöst.
- Theme-Wechsel: nur das Farb-Modul (`dark`/`light`) tauschen; Maße, Schriften und Icons bleiben gleich.
- Keine Farbe, kein Abstand und kein Radius als Literal im UI-Code – immer über die Konstanten.

---

## 11. Dateien in diesem Paket

| Datei | Inhalt |
|---|---|
| `DESIGN.md` | dieses Dokument |
| `tokens.json` | alle Werte, maschinenlesbar |
| `tokens.rs` | Rust-Konstanten (dark + light) |
| `tokens.css` | CSS-Variablen, falls die Oberfläche in einer Webview läuft |
| `icons/*.svg` | 48 Einzel-Icons |
| `icons/sprite.svg` | alle Icons als Symbole |
