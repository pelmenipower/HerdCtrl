---
name: run-app
description: HerdCtrl (Rust/egui) bauen, starten, bedienen und Screenshots machen – ohne die echten Layouts, Fenster oder Hotkeys des Benutzers anzufassen. Laden, wenn die App laufen soll, eine Änderung in der echten Oberfläche geprüft, Speicher/Startzeit gemessen oder Screenshots für README, Handbuch oder Review erzeugt werden sollen.
---

# HerdCtrl starten und bedienen

HerdCtrl verschiebt echte Fenster und hält globale Hotkeys. Deshalb gilt: **erst simulieren, dann isoliert, und auf dem echten Desktop nur mit Rückfrage.**

Die Stufen 1 bis 3 und „Messen“ beschreiben Linux (Bash). Unter Windows gilt der Abschnitt „Windows“ am Ende (PowerShell). Stufe 1 läuft auf beiden Systemen.

## Toolchain (Linux)

Ist `cargo` nicht im `PATH`, liegt die Toolchain dieses Projekts oft unter `/tmp`:

```sh
export RUSTUP_HOME=/tmp/herdctrl-rustup CARGO_HOME=/tmp/herdctrl-cargo \
  PATH=/tmp/herdctrl-rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH
```

Immer mit `--locked`. Ändert sich `Cargo.lock`, vorher `cargo fetch`.

## Stufe 1: Oberfläche ohne Fenster (Standard)

Für fast jede sichtbare Änderung reicht `egui_kittest`. Es zeichnet `Dashboard::ui` mit festen Beispieldaten (vier Displays, zwei Workspaces, sechs Anwendungen) und ohne Hintergrund-Worker. Es öffnet kein Fenster und bewegt kein Fenster.

```sh
# Alle Zustände, dunkel und hell -> target/ui-snapshots/*.png
# (edit, launching, failed, aborted, picker, recording, first-run, update, empty-workspace,
#  palette-open, log-open, displays, settings, overlay-960, zone-focused, icons)
cargo test --locked render_ui_snapshots -- --ignored
# README-/Handbuch-Galerie -> docs/images/screenshot-*.png (überschreibt!)
cargo test --locked render_docs_screenshots -- --ignored
```

- Bilder **immer mit dem Read-Tool ansehen**, bevor du etwas behauptest oder committest. Die Tests vergleichen nichts.
- Zustände und Beispieldaten stehen in `src/ui/dashboard/snapshots.rs` (`dashboard()`, `launching`, `failed`, `aborted`, `picker`, `recording`, `first_run`, `update_available`, `empty_workspace`, `palette_open`, `log_open`, `displays`, `settings`, `render_icons`). Ein neuer Zustand ist eine neue Funktion und eine `render(...)`-Zeile.
- Beispieldaten dürfen nichts vom echten Rechner lesen. Werte wie `autostart`, `tray_running` und Displays setzt die Testfunktion fest.
- Bedienabläufe mit simulierter Maus und Tastatur stehen in `src/ui/dashboard/interactions.rs` (Harness aus `snapshots::harness`, Knöpfe über `harness.get_by_label(...)`). Sie laufen bei `cargo test` mit und brauchen keine GPU. Speichern in Tests startet keinen Tray (`cfg!(test)`).

## Stufe 2: Echtes Fenster, isoliert (Linux)

Alle Dateien von HerdCtrl hängen an `XDG_CONFIG_HOME`: `layouts.json`, `ui.json`, der Autostart-Eintrag und auch die Sperren für Editor und Tray (Hash des Layout-Pfads). Mit einem eigenen Verzeichnis bleibt alles vom Benutzer getrennt:

```sh
cargo build --release --locked
export RUN=$(mktemp -d)
XDG_CONFIG_HOME=$RUN ./target/release/herdctrl &
```

Wichtig:

- Isolierte Instanzen immer mit `HERDCTRL_NO_UPDATE_CHECK=1` starten (`XDG_CONFIG_HOME=$RUN HERDCTRL_NO_UPDATE_CHECK=1 ./target/release/herdctrl &`). Sonst fragt der Tray von sich aus bei github.com nach Updates und zeigt womöglich eine Update-Hinweis oder Benachrichtigung.
- Der Editor startet beim Öffnen **einen eigenen Tray** (`herdctrl --tray`) für diese Konfiguration. Beende beim Aufräumen genau die Prozesse, die du gestartet hast. Den Tray findest du, indem du bei jedem `herdctrl --tray` in `/proc/<pid>/environ` nach `XDG_CONFIG_HOME=$RUN` suchst. Fremde HerdCtrl-Prozesse des Benutzers nie beenden.
- Unter GNOME besitzt immer nur eine Instanz die Kürzel. Der echte Tray des Benutzers behält sie, die Erweiterung lehnt einen zweiten Besitzer ab. Der isolierte Tray kann dann eine Konflikt-Benachrichtigung zeigen; das ist erwartet.
- **Keinen Workspace starten, der echte Anwendungen betrifft.** Ein Start verschiebt vorhandene Fenster des Benutzers (Browser, Terminals). Zum Testen nur Zonen mit eigenen Befehlen für Wegwerf-Fenster verwenden, zum Beispiel `xterm -T herdctrl-test -e sleep 30`, und nur nach Rückfrage auf dem echten Desktop.
- Screenshots vom echten Desktop zeigen private Fenster. Unter Wayland gehen sie nur über das Screenshot-Portal mit Bestätigung. Für Doku-Bilder immer Stufe 1 nehmen.

### Ohne echten Desktop: Xvfb und Openbox

So läuft die CI (`.github/workflows/ci.yml`). Lokal brauchst du `xvfb`, `openbox`, `xterm`, `xdotool` und `x11-utils`:

```sh
Xvfb :99 -screen 0 1920x1080x24 & export DISPLAY=:99; openbox &
cargo test --locked x11_ -- --ignored --test-threads=1 --nocapture
python3 scripts/check-x11.py --runs 3 --output target/x11-acceptance.json
```

`check-x11.py` nutzt eine eigene Konfiguration, startet und beendet seine Instanzen selbst und drückt `Ctrl+Alt+Shift+F10`. Für Fenstergeometrie unter Openbox `xwininfo` verwenden, nicht `wmctrl -lG`: Letzteres zählt die Titelleiste doppelt.

## Stufe 3: Echter GNOME-Desktop (nur mit Freigabe, Linux)

Die Live-Tests öffnen eigene, rahmenlose GTK-Testfenster auf jedem Monitor und räumen sie wieder auf. Gespeicherte Layouts bleiben unverändert, aber Fenster erscheinen sichtbar auf dem Desktop des Benutzers. Vorher fragen:

```sh
HERDCTRL_LIVE_GNOME=1 cargo test --locked gnome_live_launch_and_resize_on_each_monitor -- --ignored --nocapture --test-threads=1
cargo build --release --locked
HERDCTRL_LIVE_GNOME=1 cargo test --locked gnome_live_identification_positions_and_cleans_up_labels -- --ignored --nocapture --test-threads=1
python3 scripts/check-gnome.py   # nur lesen
```

Änderungen an der Shell-Erweiterung wirken erst nach `bash scripts/install-gnome-extension.sh` **und** Ab- und Anmelden. Das kann nur der Benutzer selbst tun. Sag es ihm, statt es zu umgehen.

## Messen (Linux)

```sh
cargo build --release --locked
scripts/measure-rss.sh 5            # Editor: Zeit bis sichtbar, VmRSS, RssAnon (Median)
grep -E 'VmRSS|RssAnon' /proc/<tray-pid>/status
stat -c %s target/release/herdctrl
```

`measure-rss.sh` nutzt je Start ein Wegwerf-`XDG_CONFIG_HOME` und wartet auf das Fenster mit der eigenen `_NET_WM_PID`. Es misst die Sichtbarkeit des Fensters, nicht den ersten gezeichneten Frame. Ergebnisse mit Datum, Rechner und Methode in `VALIDATION.md` eintragen. Ungemessenes gilt nicht als erfüllt (siehe `AGENTS.md`).

## Windows

Gilt für Windows 10/11 mit PowerShell. Es gibt keine Erweiterung und kein `wmctrl`; der Launcher nutzt Win32. Der Desktop des Benutzers ist genauso tabu wie unter Linux.

### Bauen

Toolchain `stable-x86_64-pc-windows-msvc` mit den Visual-Studio-Build-Tools (Workload „Desktop development with C++“). Immer mit `--locked`:

```powershell
cargo build --release --locked      # target\release\herdctrl.exe
```

### Isoliert starten

Drei Umgebungsvariablen trennen alles vom Benutzer. Layouts, `ui.json`, `update.json` und die Namen von Sperre und Stop-Event hängen an `XDG_CONFIG_HOME`. Der Autostart liegt in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` und `...\Explorer\StartupApproved\Run`; `HERDCTRL_REGISTRY_ROOT` lenkt ihn auf einen Testschlüssel unter HKCU um (reine Test-Isolation, kein Produktverhalten):

```powershell
$id  = [guid]::NewGuid().ToString('N')
$run = Join-Path $env:TEMP "herdctrl-$id"; New-Item -ItemType Directory $run | Out-Null
$env:XDG_CONFIG_HOME          = $run                          # absolut, mit Laufwerk
$env:HERDCTRL_REGISTRY_ROOT   = "Software\HerdCtrlTest\$id"
$env:HERDCTRL_NO_UPDATE_CHECK = '1'                           # sonst fragt der Tray bei github.com nach Updates
$editor = Start-Process .\target\release\herdctrl.exe -PassThru   # Editor, startet einen eigenen Tray
# nur Tray: Start-Process .\target\release\herdctrl.exe -ArgumentList '--tray' -PassThru
```

Aufräumen: Tray beenden (unten), Editor mit `$editor.CloseMainWindow()` (notfalls `Stop-Process -Id $editor.Id`), dann `Remove-Item -Recurse $run` und `Remove-Item -Recurse "HKCU:\$env:HERDCTRL_REGISTRY_ROOT"` (nur den Testschlüssel). Danach die Variablen zurücksetzen (`Remove-Item Env:XDG_CONFIG_HOME` usw.), sonst gelten sie für die ganze Sitzung.

### Den eigenen Tray finden und beenden

Der Editor startet beim Öffnen einen Tray für diese Konfiguration. Finde ihn über Befehlszeile und Pfad unter `target\` (nie nur über den Namen) und beende ihn über das Stop-Event, nicht mit `Stop-Process`: Nur so entfernt er Icon und Hotkeys sauber. Das Event heißt `Local\herdctrl-tray-<fnv16>`. `<fnv16>` ist FNV-1a 64 (Offset `14695981039346656037`, Primzahl `1099511628211`) über die UTF-8-Bytes des Layout-Pfads, 16 Hexziffern klein. Der Pfadstring ist `$env:XDG_CONFIG_HOME` plus `\herdctrl\layouts.json` (kein zusätzlicher Trenner, wenn die Variable auf `\` oder `/` endet); ohne `XDG_CONFIG_HOME` ist die Basis `%LOCALAPPDATA%`:

```powershell
Add-Type -TypeDefinition @'
public static class Fnv {
  public static string Hash(byte[] b) {
    unchecked { ulong h = 14695981039346656037UL;
      foreach (byte x in b) { h ^= x; h *= 1099511628211UL; }
      return h.ToString("x16"); }
  }
}
'@
$base = if ($env:XDG_CONFIG_HOME) { $env:XDG_CONFIG_HOME } else { $env:LOCALAPPDATA }
$path = if ($base -match '[\/]$') { $base + 'herdctrl\layouts.json' } else { $base + '\herdctrl\layouts.json' }
$name = 'Local\herdctrl-tray-' + [Fnv]::Hash([Text.Encoding]::UTF8.GetBytes($path))
# Vektor: C:\Users\u\AppData\Local\herdctrl\layouts.json -> ccdc360177fa2db2

$repo = (Resolve-Path .\target).Path
$mine = Get-CimInstance Win32_Process -Filter "Name = 'herdctrl.exe'" |
  Where-Object { $_.ExecutablePath -like "$repo\*" -and $_.CommandLine -match '--tray' }
$mine | Select-Object ProcessId, CommandLine        # prüfen: nur eigene Prozesse

$ev = [Threading.EventWaitHandle]::OpenExisting($name)   # das Event gibt es nur, solange der Tray läuft
[void]$ev.Set()
$mine | ForEach-Object { Wait-Process -Id $_.ProcessId -Timeout 5 -ErrorAction SilentlyContinue }
```

Läuft der Tray nach 5 s noch, melde es als Fehler. Fremde HerdCtrl-Prozesse des Benutzers (installierte Exe unter `%LOCALAPPDATA%\Programs\HerdCtrl\`) nie beenden; der Pfadfilter `target\` schließt sie aus.

### Snapshots

`cargo test --locked render_ui_snapshots -- --ignored` läuft unter Windows über `egui_kittest` mit DX12 (ohne GPU über den Software-Adapter WARP) und schreibt nach `target\ui-snapshots\`. Bilder mit dem Read-Tool ansehen. `render_docs_screenshots` läuft auf beiden Systemen und schreibt die Galerie in doppelter Auflösung (2560 × 1600) nach `docs/images/`. Die Bilder zeigen die Sitzung des Systems, auf dem sie entstehen (Displays-Seite, Erststart-Karte); die Galerie von 2026-12-11 stammt von Windows.

### Prüfskripte

Beide Skripte brauchen vorher `cargo build --release --locked` (sie nutzen `target\release\herdctrl.exe`).

- `cargo test --locked windows_ -- --ignored --test-threads=1`: Integrationstests mit eigenem Testfenster (`CreateWindowExW`), keine fremden Fenster.
- `scripts\check-windows.ps1`: Abnahme mit selbst gestarteten Prozessen, isolierter Konfiguration, Testschlüssel und `HERDCTRL_NO_UPDATE_CHECK=1`. Mit `-TerminalProbe` kommt der Terminal-Messlauf dazu: „Run in terminal“ über das Standard-Terminal von HerdCtrl (`conhost.exe`, Abnahme) und, als bloße Messung, eine Zone, die an eine Startmenü-Verknüpfung zu `wt.exe` gebunden ist. Das Skript sendet globale Hotkeys per `keybd_event` an den Desktop: Nur ausführen, wenn der Benutzer das ausdrücklich freigibt, und die Tastatur währenddessen nicht benutzen.
- `scripts\check-windows.ps1 -StoreProbe -ConfirmRealWindows`: prüft Start und Platzierung paketierter Apps (Microsoft Store) mit isolierter Konfiguration (eigene `XDG_CONFIG_HOME`, eigener `HERDCTRL_REGISTRY_ROOT`, `HERDCTRL_NO_UPDATE_CHECK=1`). Fälle: Editor (`Microsoft.WindowsNotepad_8wekyb3d8bbwe!App`) geschlossen → gestartet und platziert; Editor schon offen → dasselbe Fenster wird umgeordnet; Rechner (UWP) nur als Messung. **Öffnet echte Fenster** und läuft deshalb nur nach ausdrücklicher Freigabe des Benutzers (R6); ohne `-ConfirmRealWindows` bricht das Skript ab. Pipeline-Agenten führen es nie aus. Vorher hält es die PIDs der Ziel-App per AUMID fest; läuft die App schon (etwa der Editor des Benutzers), werden ihre Fälle übersprungen, und beendet werden am Ende nur Prozesse, deren PID vorher nicht lief. Globale Hotkeys `Control+Alt+Shift+F10`/`F11`/`F12`: Tastatur währenddessen nicht benutzen. Während der Messung weder Editor noch Rechner öffnen: Prozesse, die die Messung vorher nicht gesehen hat, gelten als ihre eigenen und werden am Ende beendet (ungespeicherter Text ginge verloren).
- `scripts\installer.test.ps1`: testet `install.ps1` ohne Netz und ohne Eingriff in die echte Installation (`HERDCTRL_RELEASE_SOURCE`, umgelenkte `LOCALAPPDATA`/`APPDATA`/`TEMP`, `HERDCTRL_REGISTRY_ROOT`).

### Grenzen

- Keinen Workspace starten, der echte Anwendungen betrifft. Nur Wegwerf-Fenster mit eigenen Befehlen (zum Beispiel selbst gestartete `notepad`-Instanzen) und nur nach Rückfrage.
- Nur Prozesse beenden, die du selbst gestartet hast. `%LOCALAPPDATA%\herdctrl`, den echten `Run`-Schlüssel und `HKLM` nicht anfassen.
- Kein Administrator: HerdCtrl braucht keine Adminrechte, und Fenster erhöhter Prozesse lassen sich ohnehin nicht verschieben. Nie als Administrator testen.
- Nicht per Skript prüfbar: `AttachConsole` im interaktiven Terminal. `herdctrl --version` in `cmd.exe` und PowerShell prüft der Benutzer von Hand.
