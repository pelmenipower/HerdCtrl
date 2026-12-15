# HerdCtrl – Handbuch

<img src="../assets/HerdCtrl-Iconset/herdctrl.png" width="96" alt="HerdCtrl">

Ausführliche Beschreibung von HerdCtrl. Der Kurzüberblick steht in der [README](../README.md). English version: [manual.md](manual.md).

HerdCtrl ordnet Programmfenster in benannten **Workspaces** an. Ein Workspace besteht aus **Zonen**, die du auf deine Bildschirme zeichnest. Jede Zone enthält eine Anwendung, ein Programm im Terminal oder einen eigenen Befehl. Startest du einen Workspace per Knopf, Tray-Menü oder globalem Hotkey, öffnet HerdCtrl, was fehlt, und schiebt jedes Fenster in seine Zone.

Die Oberfläche ist englisch. Bedienelemente stehen hier mit ihrem Namen in der App, zum Beispiel **Launch**.

- [Installation](#installation)
- [Update und Deinstallation](#update-und-deinstallation)
- [HerdCtrl unter Windows](#herdctrl-unter-windows)
- [Erster Start](#erster-start)
- [Der Editor](#der-editor)
- [Workspaces](#workspaces)
- [Zonen](#zonen)
- [Anwendungen, Terminals und Befehle](#anwendungen-terminals-und-befehle)
- [Displays](#displays)
- [Globale Hotkeys](#globale-hotkeys)
- [Einen Workspace starten](#einen-workspace-starten)
- [Command Palette](#command-palette)
- [Event-Log](#event-log)
- [Settings](#settings)
- [Tray](#tray)
- [Darstellung](#darstellung)
- [Dateien](#dateien)
- [Grenzen](#grenzen)
- [Fehlerbehebung](#fehlerbehebung)
- [Entwicklung](#entwicklung)

## Installation

### Unterstützte Sitzungen

| Sitzung | Fenstersteuerung | Bildschirmdaten | Hotkeys |
|---|---|---|---|
| Ubuntu **X11**, EWMH-Fenstermanager | `wmctrl` | `xrandr --verbose` | X11-Tastengriffe (physische Tastencodes) |
| **GNOME 50 unter Wayland** | HerdCtrl-Shell-Erweiterung (Mutter-API) | Erweiterung: Anschlüsse, logische Rechtecke, Skalierung, Arbeitsbereich | Compositor-Griffe über die Erweiterung (aktuelles Tastaturlayout) |
| **Windows 10/11** (x86_64) | Win32-API, Zuordnung über die Prozess-ID (vor jedem Verschieben geprüft) | `EnumDisplayMonitors`: Gerät `DISPLAYn`, Arbeitsbereich, Skalierung | Hotkeys, die der Tray bei Windows registriert |

Andere Wayland-Compositoren erkennt HerdCtrl und meldet sie als **Wayland · unsupported**. Wayland-Fenster steuert HerdCtrl nie über `wmctrl`.

Der Editor selbst läuft unter Linux über X11 bzw. XWayland. Unter GNOME schränkt das nicht ein, welche Fenster er steuern kann: native Wayland- und XWayland-Fenster gehen beide.

### Renderer

Der Editor zeichnet mit **Vulkan** (wgpu) und lässt den Vulkan-Loader nur den Treiber der **primären GPU** öffnen (die, auf der die Firmware gestartet hat, laut `/sys/class/drm`). So wird LLVM nicht geladen, das der OpenGL-Treiber von Mesa und der Software-Treiber lavapipe brauchen, und der Editor bleibt bei 29 bis 31 statt etwa 85 MB. Auf Laptops mit zusätzlicher dedizierter GPU bleibt diese im Ruhezustand.

- Funktioniert kein Vulkan-Gerät, startet sich der Editor selbst mit **OpenGL** neu und meldet *Vulkan renderer unavailable (…); using OpenGL*. Das passiert in virtuellen Maschinen und auf alten GPUs und kostet einen zusätzlichen Start.
- OpenGL erzwingst du mit `HERDCTRL_RENDERER=glow`. Das hilft auch, wenn das Fenster Darstellungsfehler zeigt oder der Editor nach einem GPU-Reset abstürzt.
- Eine eigene Treiberwahl bleibt unangetastet: `VK_LOADER_DRIVERS_SELECT`, `VK_LOADER_DRIVERS_DISABLE`, `VK_ICD_FILENAMES`, `VK_DRIVER_FILES` oder `VK_ADD_DRIVER_FILES`. Mit `VK_LOADER_DRIVERS_SELECT` lässt du den Editor auf einer anderen GPU zeichnen.
- Die Variablen, die HerdCtrl für sein eigenes Fenster setzt, entfernt es für jedes Programm, das es startet. Deine Anwendungen sehen also wie gewohnt alle Treiber.
- Die Bildschirmnummern bei **Identify displays** nutzen immer OpenGL, sie sind nur wenige Sekunden offen.

### Installieren (empfohlen)

Für Ubuntu 24.04 oder neuer (x86_64), Release 0.2.0 oder neuer:

```sh
curl -fsSL https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.sh | bash
```

Der Installer arbeitet nur für deinen Benutzer, ohne `sudo` für HerdCtrl selbst. Er lädt das Release, prüft die Prüfsummen (und die Sigstore-Signatur, wenn `cosign` installiert ist) und prüft alles, bevor er etwas überschreibt. Danach legt er ab:

- `~/.local/bin/herdctrl` und `~/.local/bin/herdctrl-update`
- Desktop-Eintrag und Icons unter `~/.local/share`
- `~/.local/share/herdctrl/installed-version` (Stempel mit der installierten Version)
- unter GNOME/Wayland die GNOME-Shell-Erweiterung

Fehlende Laufzeitpakete installiert er mit APT; dabei fragt `sudo` nach deinem Passwort. `--no-packages` überspringt das. `~/.local/bin` muss in deinem `PATH` liegen; sonst sagt der Installer es dir.

Optionen (`bash install.sh --help`):

| Option | Wirkung |
|---|---|
| `--version X.Y.Z` | Dieses Release statt des neuesten installieren |
| `--archive PATH` | Lokales `herdctrl-vX.Y.Z-linux-x86_64.tar.gz` installieren. **Prüft keine Prüfsummen**; nimm nur Dateien, denen du vertraust. |
| `--check` | Installierte und neueste Version melden; Exit-Code 10, wenn ein Update bereitsteht |
| `--reinstall` | Auch installieren, wenn diese Version schon installiert ist |
| `--no-packages` | Fehlende Laufzeitpakete nicht mit APT installieren |
| `--extension` | Die GNOME-Shell-Erweiterung auch außerhalb von GNOME/Wayland installieren |
| `--no-extension` | Die Erweiterung nicht installieren |
| `--uninstall`, `--purge` | Siehe [Update und Deinstallation](#update-und-deinstallation) |

Exit-Codes: 0 Erfolg oder nichts zu tun, 1 Fehler, 2 falsche Bedienung, 10 Update verfügbar (`--check`).

Der Installer gibt es erst ab Release 0.2.0. Release 0.1.0 hat noch keinen; dafür gilt weiter [Aus dem Quellcode bauen](#aus-dem-quellcode-bauen) oder das Tarball unter [Download prüfen](#download-prüfen).

### Aus dem Quellcode bauen

Installiere eine stabile Rust-Toolchain mit [rustup](https://rustup.rs), dann:

```sh
sudo apt-get install build-essential pkg-config libx11-dev libxi-dev libxcursor-dev \
  libxrandr-dev libxkbcommon-dev libxkbcommon-x11-0 libxcb-xkb1 libgl1-mesa-dev \
  libvulkan1 mesa-vulkan-drivers wmctrl x11-xserver-utils
cargo build --release --locked
./target/release/herdctrl
```

Heraus kommt eine einzige Programmdatei, `target/release/herdctrl`. Kopiere sie an einen Ort in deinem `PATH` (zum Beispiel `~/.local/bin`), wenn **Start at login** und **Edit workspaces…** im Tray auch nach einem Neubau in einem anderen Ordner funktionieren sollen. Beide verwenden den Pfad der laufenden Programmdatei.

Unter X11 braucht HerdCtrl zur Laufzeit `xrandr`, `wmctrl` und GNU `timeout`. Ein Desktop-Eintrag und Icons für das hicolor-Thema liegen in `assets/HerdCtrl-Iconset/linux/`.

### Download prüfen

Fertige x86_64-Dateien für Ubuntu 24.04 oder neuer liegen auf der [Releases-Seite](https://github.com/pelmenipower/HerdCtrl/releases). Das Archiv enthält die Programmdatei `herdctrl`, die Desktop-Dateien und die Lizenz. Installiert sein müssen die Laufzeitpakete aus dem Bau-Befehl oben (ohne die `-dev`-Pakete und den Compiler). Release-Dateien baut und signiert der Workflow `.github/workflows/release.yml` auf GitHub, nie ein Entwicklerrechner. Es gibt keinen gespeicherten Signaturschlüssel: [Sigstore](https://www.sigstore.dev) hält die GitHub-Identität des Workflows in einem öffentlichen Transparenzlog fest. Jedes Release enthält `SHA256SUMS`, dessen Signatur `SHA256SUMS.sigstore.json`, das Programmarchiv und das ZIP der Erweiterung.

Prüfe zuerst die Signatur mit [cosign](https://docs.sigstore.dev/cosign/system_config/installation/), dann die Dateien (`v0.1.0` durch das Release ersetzen):

```sh
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/pelmenipower/HerdCtrl/.github/workflows/release.yml@refs/tags/v0.1.0 \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```

Alternativ prüft `gh attestation verify herdctrl-v0.1.0-linux-x86_64.tar.gz --repo pelmenipower/HerdCtrl` die Build-Bescheinigung von GitHub. Linux warnt beim Start nicht vor unsignierten Programmen. Ob ein Download echt ist, zeigen deshalb nur diese Prüfungen. Windows-Versionen sind unter [HerdCtrl unter Windows](#herdctrl-unter-windows) beschrieben; sie sind nicht signiert.

### GNOME-50-Erweiterung

Unter GNOME/Wayland spricht HerdCtrl über den Session-D-Bus mit seiner eigenen Shell-Erweiterung. Installiere sie einmal aus dem Repository:

```sh
bash scripts/install-gnome-extension.sh
```

Das nutzt GNOMEs eigenen Installer für deinen Benutzer. Kennt GNOME die Erweiterung noch nicht, melde dich ab und wieder an, dann:

```sh
gnome-extensions enable herdctrl@herdctrl.local
```

Nach einem Update einer schon geladenen Erweiterung musst du dich wieder ab- und anmelden, denn GNOME lädt Erweiterungscode nur beim Anmelden. Im Editor liest **Refresh displays** (Seite Displays) die Bildschirme neu ein. Die Seite Displays sollte **GNOME 50 · Wayland** und **Extension connected** zeigen.

Eine Diagnose, die nichts verändert, zeigt, was die Erweiterung meldet:

```sh
python3 scripts/check-gnome.py
```

Sie braucht `gdbus` (Paket `libglib2.0-bin`). Das ZIP der Erweiterung baut `python3 scripts/package-gnome-extension.py` nach `target/herdctrl@herdctrl.local.shell-extension.zip`.

Ziel ist GNOME 50. Andere GNOME-Versionen müssen eigens geprüft werden.

Ohne Quellbaum (Installation per Installer) holt `herdctrl-update --extension` die Erweiterung aus dem Release. Bei einem Update der Erweiterung ist ein Neuanmelden nötig; der Installer weist darauf hin.

### Tray-Symbol

Der Tray nutzt das StatusNotifierItem-Protokoll. GNOME zeigt ihn nur mit der AppIndicator-Erweiterung an (`ubuntu-appindicators@ubuntu.com`, unter Ubuntu standardmäßig an). Ohne Tray-Host funktionieren die Hotkeys trotzdem, nur das Symbol fehlt. Es erscheint, sobald ein Host da ist, zum Beispiel nach dem Entsperren.

## Update und Deinstallation

### Update

- `herdctrl-update` prüft das neueste Release und installiert es, wenn es neuer ist. Einen laufenden Tray beendet es und startet ihn mit der neuen Version neu; ein offener Editor bleibt bis zum Schließen in der alten Version. Unter GNOME/Wayland wartet es nur dann 16 Sekunden, wenn der alte Tray hart beendet werden musste oder die vorherige Version unbekannt ist, damit GNOME seine Kürzel freigibt. Ohne grafische Sitzung läuft der alte Tray weiter, bis du ihn beendest.
- `herdctrl-update --check` meldet nur die installierte und die neueste Version. Exit-Code 10 heißt: Update verfügbar.
- Ohne installiertes `herdctrl-update` (oder aus einem Terminal ohne Pfad):

```sh
curl -fsSL https://github.com/pelmenipower/HerdCtrl/releases/latest/download/update.sh | bash
```

  `update.sh` führt das installierte `herdctrl-update` aus, sonst den geprüften Installer des neuesten Releases. Optionen des Installers (`--reinstall`, `--version`, `--extension` …) gelten auch für `herdctrl-update`.
- `herdctrl-update --extension` installiert die GNOME-Shell-Erweiterung nachträglich, ohne Quellbaum. Das geht auch, wenn die aktuelle Version schon installiert ist. Nach dem Update einer bereits geladenen Erweiterung ab- und wieder anmelden.
- `--reinstall` wiederholt die Installation der aktuellen Version.
- Ein Update biegt außerdem einen vorhandenen Autostart-Eintrag (**Start at login**) auf `~/.local/bin/herdctrl` um, auch wenn er einen selbst gebauten Stand startete.
- Im **Tray** erscheint bei einem neuen Release eine Benachrichtigung („HerdCtrl X is available“) und der Menüeintrag **Update to X…**. Er öffnet den Updater in einem Terminal.
- Im **Editor** zeigt der Header den Hinweis **Update to X** (nur wenn ein neueres Release existiert). Sein Popup bietet **Update now** (öffnet den Updater in einem Terminal) und **What's new** (Release-Notizen im Browser).

Update per Installer gibt es ab Release 0.2.0. Eine Installation von 0.1.0 (per Quellcode oder Tarball) hat keinen Stempel; der Installer meldet sie als „unknown“ und ersetzt sie bei `herdctrl-update` oder dem Einzeiler.

### Deinstallieren

```sh
herdctrl-update --uninstall           # Programm, Desktop-Eintrag, Icons, Erweiterung; deine Layouts bleiben
herdctrl-update --uninstall --purge   # zusätzlich ~/.config/herdctrl
```

Der Installer beendet vorher den laufenden Tray und entfernt den Autostart-Eintrag, wenn er auf diese Installation zeigt. Ein Autostart-Eintrag, der ein anderes HerdCtrl startet, bleibt unberührt.

### Update-Prüfung und Datenschutz

Der Tray fragt höchstens einmal pro Tag per HTTPS bei github.com nach dem neuesten Release (ein `curl`-Aufruf, der nur die Weiterleitung von `releases/latest` liest). GitHub sieht dabei deine IP-Adresse und den curl-User-Agent; HerdCtrl sendet nichts anderes und lädt nichts herunter.

- Ausschalten: Haken **Check for updates daily** im Tray-Menü wegnehmen, oder `HERDCTRL_NO_UPDATE_CHECK` setzen (zum Beispiel `HERDCTRL_NO_UPDATE_CHECK=1`). Mit der Variablen (jeder nichtleere Wert außer `0`) ist der Haken ausgegraut und es gibt keine Anfrage; `0` oder leer schalten die Prüfung nicht ab.
- Ergebnis und Einstellung stehen in `~/.config/herdctrl/update.json` (siehe [Dateien](#dateien)). Ist die Datei ungültig, steht der Haken auf „aus“, bleibt aber bedienbar; Einschalten schreibt eine neue Datei.
- `herdctrl --version` gibt die Version aus, `herdctrl --help` die Aufrufe (`--tray`, `--version`, `--help`).

## HerdCtrl unter Windows

HerdCtrl läuft unter Windows 10 und 11 (x86_64) mit demselben Editor, denselben Workspaces, demselben Tray und denselben Hotkeys. Alles oben zu Zonen, Workspaces und zum Start von Anwendungen gilt auch hier; dieser Abschnitt nennt, was anders ist.

### Installieren unter Windows

Ein Befehl in PowerShell installiert HerdCtrl für den aktuellen Benutzer:

```powershell
irm https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.ps1 | iex
```

Der Installer legt das Programm in `%LOCALAPPDATA%\Programs\HerdCtrl` ab, legt einen Eintrag im Startmenü an und trägt den Ordner in deinen Benutzer-`PATH` ein. Er braucht keine Adminrechte. Öffne danach ein neues Terminal, damit `herdctrl` gefunden wird.

`install.ps1` kennt diese Optionen (als Datei ausführen, um sie zu übergeben, etwa `.\install.ps1 -Check`):

| Option | Wirkung |
|---|---|
| `-Check` | Installierte und neueste Version melden; Exit-Code 10, wenn ein Update verfügbar ist |
| `-Version X.Y.Z` | Dieses Release statt des neuesten installieren |
| `-Archive PATH` | Lokale Release-ZIP installieren. **Prüft keine Prüfsummen**; nimm nur Dateien, denen du vertraust. |
| `-Reinstall` | Auch installieren, wenn diese Version schon installiert ist |
| `-Uninstall` | Programm, Startmenü-Eintrag und `PATH`-Eintrag entfernen; deine Layouts bleiben |
| `-Purge` | Mit `-Uninstall`: zusätzlich die Konfiguration löschen |

Downloads werden gegen `SHA256SUMS` geprüft, bevor etwas installiert wird, und zusätzlich gegen die Sigstore-Signatur, wenn `cosign` installiert ist. Der Installer legt außerdem `herdctrl-update` (einen kleinen Aufrufer für `herdctrl-update.ps1`) in den Installationsordner, damit es im `PATH` liegt.

**Update:** den Einzeiler noch einmal ausführen, `herdctrl-update` aufrufen oder `herdctrl-update.ps1` aus dem Installationsordner starten. Das Tray-Menü bietet **Update to X…**, wenn ein neueres Release existiert. Ein Update installiert das nächste Release mit dem Installer-Skript, das schon auf dem Rechner liegt, und ersetzt dieses Skript dabei; Änderungen am Installer wirken deshalb erst ein Update später.

**SmartScreen:** Die Exe ist nicht signiert, deshalb kann Windows SmartScreen beim ersten Start warnen. Vergleiche den Download mit `SHA256SUMS` aus dem Release und wähle dann *Weitere Informationen › Trotzdem ausführen*.

### Besonderheiten unter Windows

- **Dateien:** Die Layouts liegen in `%LOCALAPPDATA%\herdctrl\layouts.json`, neben `ui.json` und `update.json`. Ist `XDG_CONFIG_HOME` gesetzt, hat es Vorrang. Die Sperren für Editor und Tray sind `herdctrl-{tray,editor}-<hash>.lock` in `%TEMP%`.
- **Autostart:** **Start at login** schreibt einen Wert unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Unter *Einstellungen › Apps › Autostart* kann Windows ihn ein- und ausschalten.
- **Tray:** Das Symbol erscheint im Infobereich der Taskleiste, und **Quit HerdCtrl** beendet den Tray.
- **Hotkeys:** Die Taste heißt **Win**. Viele Win-Kombinationen hat Windows selbst reserviert; empfohlen sind Kombinationen mit `Ctrl+Alt+…`. Ist eine Kombination schon belegt, meldet der Tray das.
- **Terminals:** Standard ist eine klassische Konsole (`conhost.exe`), weil alle Fenster von Windows Terminal in einem gemeinsamen Windows-Terminal-Prozess liegen und sich nicht sicher zuordnen und platzieren lassen. Ist Alacritty, WezTerm, mintty oder ConEmu installiert, bevorzugt HerdCtrl diesen Emulator. Die klassische Konsole steht außerdem als **Console Host** in der Anwendungsauswahl und lässt sich für jede Zone wählen. Windows Terminal und unter Windows 11 meist auch Eingabeaufforderung, Windows PowerShell und PowerShell lassen sich nicht platzieren; der Editor markiert sie (siehe [Grenzen unter Windows](#grenzen-unter-windows)).
- **Renderer:** Standard ist wgpu (DX12 oder Vulkan, mit WARP als Rückfall ohne GPU-Treiber). `HERDCTRL_RENDERER=glow` nutzt OpenGL und spart Speicher.

### Grenzen unter Windows

- **Microsoft-Store-Apps** (zum Beispiel Editor, Rechner oder Paint) stehen unter ihrem Namen aus dem Startmenü in der Anwendungsauswahl. HerdCtrl startet sie über Windows und platziert das Fenster des Prozesses, den Windows meldet. Eine bereits offene App wird wie jede andere wiederverwendet. Windows holt eine Store-App beim Start in den Vordergrund. Store-Apps können kein Programm im Terminal ausführen (**Program in terminal**). Ob sich Apps platzieren lassen, deren Fenster Windows selbst zeichnet (Rechner, Einstellungen), ist auf einem echten Desktop noch nicht bestätigt. Windows Terminal aus dem Microsoft Store steht nicht in der Liste, Gründe unter **Eingabeaufforderung, PowerShell und Windows Terminal** weiter unten. **Abort** kann eine Aktivierung nicht unterbrechen, die Windows schon ausführt; die App öffnet sich trotzdem, HerdCtrl startet und verschiebt aber nichts weiter. Eine minimierte Store-App oder eine, deren Fenster Windows selbst zeichnet, wird unter Umständen mit dem falschen Prozess gemeldet; sie wird dann nicht wiederverwendet, und die Zone meldet *No new … window appeared*.
- **Eingabeaufforderung, PowerShell und Windows Terminal:** Unter Windows 11 ist Windows Terminal das Standard-Terminal, und ein Konsolenprogramm, das ein neues Konsolenfenster braucht (`cmd.exe`, PowerShell), wird an den laufenden Windows-Terminal-Prozess übergeben. Ein solches Fenster gehört diesem Prozess und nicht HerdCtrl, deshalb kann HerdCtrl es nicht platzieren. HerdCtrl liest die Windows-Einstellung dazu und markiert die betroffenen Apps: In der Anwendungsauswahl lautet ihre zweite Zeile *Opens in Windows Terminal · cannot be placed*, und der Inspector zeigt unter der Anwendung einen Hinweis. Windows Terminal selbst ist immer markiert, Eingabeaufforderung, Windows PowerShell und PowerShell nur, solange Windows ihre Konsole an Windows Terminal übergibt. Eine Zone mit markierter App scheitert sofort, bevor etwas startet, mit *Windows Terminal would host this window, which HerdCtrl cannot place. Nothing was started.* Wähle für die Zone stattdessen **Console Host** oder einen anderen Emulator, oder stelle in den Windows-Einstellungen unter *Für Entwickler* (unter *System*, in älteren Versionen unter *Datenschutz und Sicherheit*) **Terminal** auf **Windows-Konsolenhost**; nach **Refresh** in der Auswahl verschwindet die Markierung. Unter Windows 11 ohne installiertes Windows Terminal (zum Beispiel Windows 11 LTSC) markiert und verweigert HerdCtrl diese Shells trotzdem, obwohl Windows ihnen eine klassische Konsole gäbe; wähle für solche Zonen **Console Host**, oder stelle **Terminal** auf **Windows-Konsolenhost**. PowerShell aus dem Microsoft Store wird noch nicht markiert; eine solche Zone meldet weiter nach 5 s *No new … window appeared*.
- HerdCtrl kann Fenster von Programmen, die als Administrator laufen, nicht verschieben. Starte HerdCtrl selbst nicht als Administrator.
- Fenster auf anderen virtuellen Desktops werden nicht wiederverwendet.
- Laufende Terminalfenster mit Skript werden nicht wiederverwendet.

### Fehlerbehebung unter Windows

- Mit `herdctrl --version` in einem Terminal siehst du, welche Version installiert ist.
- Beende den Tray über sein Menü (**Quit HerdCtrl**), bevor du neu installierst oder Dateien löschst.
- Meldet der Tray, dass ein Hotkey belegt ist, nimm eine andere Kombination auf, am besten `Ctrl+Alt+…`.
- Eine Zone meldet *Windows Terminal would host this window*: Wähle für sie **Console Host**, oder stelle in den Windows-Einstellungen **Terminal** auf **Windows-Konsolenhost**, siehe [Grenzen unter Windows](#grenzen-unter-windows).
- Eine Zone mit Terminal meldet *No new … window appeared*: Das Konsolenprogramm hat das Fenster auf eine Weise übernommen, die HerdCtrl nicht erkennt (zum Beispiel PowerShell aus dem Microsoft Store), siehe [Grenzen unter Windows](#grenzen-unter-windows).

## Erster Start

<img src="images/screenshot-first-run.png" alt="Karte beim ersten Start mit drei Schritten" width="100%">

Ohne Workspaces zeigt die Arbeitsfläche die Karte **Create your first workspace** mit dem Satz *A workspace is a set of windows you start together.* und drei Schritten. Ein erledigter Schritt bekommt ein Häkchen:

1. **GNOME extension connected** (unter X11 und Windows steht hier stattdessen die Sitzung): ob die Erweiterung antwortet. **Refresh displays** liest die Bildschirme neu ein.
2. **Draw zones and choose apps**: **New workspace** legt einen leeren Workspace an und beginnt gleich mit dem Zeichnen.
3. **Keep hotkeys running**: **Start at login** trägt den Tray in den Autostart deiner Sitzung ein.

## Der Editor

<img src="images/screenshot-editor.png" alt="Der Editor mit fünf Zonen auf vier Bildschirmen" width="100%">

Das Fenster hat fünf Bereiche. Die Mindestgröße ist 960 × 600 px; der Editor öffnet mit 1280 × 800 px.

| Bereich | Inhalt |
|---|---|
| **Header** (68 px) | Logo, das Suchfeld der [Command Palette](#command-palette) (**Search actions…**, `Ctrl K`), rechts davon: ein Update-Hinweis, wenn ein neueres Release existiert, der Zustand des Trays, **Save** (nur bei ungespeicherten Änderungen) und die einzige goldene Schaltfläche, **Launch**. |
| **Navigation** (190 bis 220 px) | Die Überschrift **Workspaces** mit allen Workspaces und ihrer Zonenanzahl, **New workspace** und unten **Displays** und **Settings**. Der aktive Eintrag trägt eine goldene Markierung am linken Rand. |
| **Arbeitsfläche** | Titelzeile mit Workspace-Name, Hotkey und Werkzeugleiste, darunter die Bildschirm-Karte und die Tabelle der Launch-Sequenz. Die Seiten **Displays** und **Settings** ersetzen diesen Bereich. |
| **Inspector** (260 bis 280 px) | Nur sichtbar, solange eine Zone gewählt ist: Name, Anwendung, Bildschirm, Geometrie, Verzögerung und **Advanced**. Unter 1100 px Fensterbreite öffnet er sich als Overlay von rechts, statt der Arbeitsfläche Platz zu nehmen. |
| **Fußzeile** (48 px) | Ergebnis oder Zustand des letzten Starts, **Retry n failed** nach einem Start mit Fehlern und **Show event log** / **Hide event log**. |

Details zum Header:

- **Tray active** (grüner Punkt) oder **Tray off** mit einer Schaltfläche **Start**. Der Tooltip sagt: *Global hotkeys run in the tray. Saving applies changes.*
- **Update to X** erscheint nur, wenn ein neueres Release existiert. Das Popup bietet **Update now** (öffnet den Updater in einem Terminal) und **What's new** (Release-Notes im Browser).
- **Launch** ist deaktiviert, solange der Start nicht möglich ist. Der Tooltip nennt den Grund: *Create a workspace first*, *No displays available*, *Draw a zone first* oder *Choose an application for each zone*. Läuft ein Start, wird daraus **Abort · n / m**.

Die Fußzeile zeigt *Launching {name} · n / m* während eines Starts, sonst *Unsaved changes*, sonst den letzten Start (*12:04:31 · 6 of 6 placed in 5.0 s*), sonst *Ready*.

**Strg+S** speichert. Schließt du den Editor mit ungespeicherten Änderungen, fragt er *Save your workspaces before closing?* mit **Save and close**, **Discard** und **Keep editing**.

Pro Layout-Datei läuft nur ein Editor. Ein zweiter Start von `herdctrl` endet mit *The HerdCtrl editor is already open*.

## Workspaces

Ein Workspace ist ein benannter Satz Zonen. Es können mehrere Workspaces nebeneinander existieren; die Navigation listet sie, die Zahl rechts ist die Zonenanzahl. Ein Klick auf einen Eintrag öffnet ihn, ebenso **Strg+1** bis **Strg+9**.

- **New workspace** (Navigation, **Strg+N** oder Palette) legt einen Workspace namens *Workspace n* an und beginnt sofort mit dem Zeichnen einer Zone.
- **Umbenennen:** Klicke in der Titelzeile auf den Namen und tippe. Der Tooltip lautet *Rename workspace*.
- **Duplicate workspace** (Menü **More**) kopiert den Workspace mit allen Zonen und Anwendungen. Die Kopie bekommt keinen Hotkey, weil ein Hotkey nur zu einem Workspace gehören kann.
- **Delete workspace…** (Menü **More**) fragt *Delete workspace "{name}"?* mit dem Satz *Its zones and hotkey are removed when you save.* Bestätige mit **Delete workspace** oder wähle **Cancel**. Gelöscht wird beim Speichern.
- **Hotkey:** Die Titelzeile hat **Record** (oder **Change**) und **Clear**; siehe [Globale Hotkeys](#globale-hotkeys).
- Während ein Start läuft, lassen sich Zonen nicht umsortieren. Löschen von Zonen oder Workspaces tut dann nichts; das Event-Log meldet *Wait for the launch to finish or abort it*.
- Solange ein Dialog offen ist, wirken keine Tastenkürzel.

Die Werkzeugleiste in der Titelzeile hat **Draw zone**, **Align edges** (nur mit Zonen), **Identify** (**Hide numbers**, solange die Nummern sichtbar sind) und **More**. Eine Hinweiszeile unter dem Titel erscheint, wenn etwas Aufmerksamkeit braucht:

- *Zones overlap. Use Align edges, or move and resize the dashed zones.*
- *Display DP-5 is not connected. 1 zone cannot launch.* (oder *2 zones cannot launch.*) mit einer Schaltfläche **Reassign**, die die erste betroffene Zone wählt und ihr Feld **Display** fokussiert.
- Der Text eines Display-Fehlers, falls sich die Bildschirme nicht lesen lassen.

Ein leerer Workspace sagt *Draw a zone on a display to start.* mit einer Schaltfläche **Draw zone**.

Die JSON-Datei nennt die Liste der Workspaces weiterhin `views`. Der Schlüssel heißt aus Kompatibilitätsgründen so, damit vorhandene Dateien ohne Umstellung laden (siehe [layouts.json](#layoutsjson)).

## Zonen

### Zeichnen, verschieben, Größe ändern

1. **Draw zone** wählen (oder **Strg+D** drücken) und auf einem Bildschirm ein Rechteck aufziehen. Danach öffnet sich die Anwendungsauswahl.
2. Eine Zone ziehen, um sie zu verschieben. Auf einem anderen Bildschirm losgelassen, wechselt sie dorthin: Sie behält relative Größe und Anwendung, übernimmt den neuen Bildschirm und rastet dort in freien Platz ein. Ist das Ziel voll, bleibt sie an der letzten gültigen Stelle. **Esc** während des Ziehens stellt Bildschirm und Größe wieder her.
3. Die Größe änderst du an den Griffen in den Ecken. Eine gewählte Zone zeigt an allen vier Ecken einen kleinen Griff, die gegenüberliegende Ecke bleibt fest. Die Mindestgröße ist 1 % des Bildschirms.
4. In der Tabelle der Launch-Sequenz ziehst du Zeilen in eine andere **Startreihenfolge**. Die Nummer an jeder Zone ist ihre Position darin.

### Tastatur

Zonen lassen sich ohne Maus bedienen. Mit **Tab** erreichst du die Zonen (in der Reihenfolge der Sequenz-Tabelle), oder du klickst eine Zone an. Eine fokussierte Zone zeigt einen Ring.

| Tasten | Wirkung |
|---|---|
| **←** **→** **↑** **↓** | Zone um 1 % der Arbeitsfläche des Bildschirms verschieben |
| **Umschalt** + Pfeil | Breite (links/rechts) oder Höhe (oben/unten) um 1 % ändern |
| **Alt** + Pfeil | Verschieben oder Größe ändern ohne Einrasten an Rändern und Nachbarn |
| **Entf** | Zone löschen, nach einer Rückfrage (*Delete zone n?*, *The zone is removed when you save. Its application keeps running.*) |
| **Esc** | Fokus abgeben; beim Ziehen die ursprüngliche Position wiederherstellen |

Ohne Alt rasten Verschieben und Größenänderung wie beim Ziehen ein (bei eingeschaltetem **Snap to edges**). Würde das eingerastete Ergebnis eine andere Zone überlappen, bleibt die Zone, wo sie war.

### Zonenzustände

Eine Zone zeigt ihren Zustand auf der Karte durch Rahmen, Füllung und ein Wort oder Symbol, nie nur durch Farbe:

| Zustand | Darstellung |
|---|---|
| **Idle** | Dünner grauer Rahmen, Nummer oben links, Anwendungsname |
| **Selected** | 2 px goldener Rahmen, zarte goldene Füllung, Größe in px unten rechts, Eckgriffe |
| **Waiting** | Gestrichelter Rahmen, keine Füllung, *Waiting*: während eines Starts ist die Zone noch nicht dran |
| **Placing** | Goldener Rahmen mit sanft pulsierender Füllung, *placing…* |
| **Placed** | Grüner Rahmen und grüne Füllung, Häkchen, *Placed* |
| **Failed** | Roter Rahmen und rote Füllung, Fehlersymbol und ein kurzer Grund (*Aborted* nach einem Abbruch) |

Zonen, die eine andere überlappen (außerhalb eines Starts), werden mit gestricheltem Rahmen gezeichnet und in der Hinweiszeile genannt. Während und nach einem Start bestimmt der Startzustand Rahmen und Füllung; die Auswahl ergänzt nur Größe und Griffe.

### Einrasten und Überlappungen

**Snap to edges** (auf der Seite Settings) ist standardmäßig an. Beim Zeichnen, Verschieben und Größenändern rasten Zonen an Bildschirmrändern, Hälften, Dritteln, Vierteln und den Kanten benachbarter Zonen ein, ohne sich zu überlappen. Hilfslinien zeigen, wo eine Zone einrastet.

**Align edges** räumt ungenau platzierte Zonen auf. Überlappende Zonen werden markiert und erklärt statt still umgeschrieben. Sehr volle Layouts brauchen eventuell Handarbeit. Für freie Platzierung schaltest du das Einrasten ab.

### Inspector

Der Inspector zeigt die gewählte Zone als **Zone n**. Unter 1100 px ist er ein Overlay mit Schließen-Knopf; auch **Esc** oder ein Klick daneben schließt ihn, und eine neue Zonenwahl öffnet ihn wieder.

| Feld | Bedeutung |
|---|---|
| **Name** | Freie Bezeichnung, erscheint im Log und in Benachrichtigungen. |
| **Application** | Karte mit Icon, Name und Beschreibung der Anwendung. Ohne Icon steht dort der Anfangsbuchstabe, bei Terminals `>_`. **Change** öffnet die Auswahl. Eine deinstallierte Anwendung zeigt *Not installed*. |
| **Program in terminal** | Nur bei Terminal-Anwendungen: das Programm darin, zum Beispiel `herdr`. |
| **Display** | Zielbildschirm mit Nummer, Name und Auflösung, zum Beispiel *Display 2 · DP-5 · 1920 × 1200*. Ein getrennter Bildschirm zeigt *Disconnected*. |
| **Geometry · % of work area** | X, Y, Breite und Höhe in Prozent des **Arbeitsbereichs** des Bildschirms, darunter die Pixel (`0, 0 · 960 × 1200 px`). |
| **Delay** | Millisekunden Wartezeit vor dem Start dieser Zone (0 bis 60000), für langsame Programme. |
| **Advanced** | **Custom command** und **Run in terminal**. |
| **Delete zone…** | Entfernt die Zone aus dem Workspace, nach einer Rückfrage. |

Zonen werden als Anteile (0,0 bis 1,0) ihres Bildschirms gespeichert und passen sich so an Auflösung und Skalierung an.

## Anwendungen, Terminals und Befehle

### Anwendungsauswahl

<img src="images/screenshot-app-picker.png" alt="Anwendungsauswahl" width="100%">

Die Auswahl listet die installierten Desktop-Anwendungen deines Benutzers und des Systems mit übersetzten Namen. Anwendungen, die einer deiner Workspaces schon nutzt, stehen oben, und Terminals tragen die Markierung **Terminal**. Tippen sucht, **↑↓** bewegt die Auswahl und **Enter** übernimmt sie. **Refresh** liest die Desktop-Einträge neu ein, und **Custom command…** öffnet stattdessen den erweiterten Bereich der Zone.

Unter Windows enthält die Liste auch **Console Host**, die klassische Konsole, die HerdCtrl platzieren kann, und eine Anwendung, deren Fenster in Windows Terminal aufgehen würde, zeigt als zweite Zeile *Opens in Windows Terminal · cannot be placed* (siehe [Grenzen unter Windows](#grenzen-unter-windows)).

Jede Anwendung zeigt ihr Icon: unter Windows das Icon ihres Startmenü-Eintrags (Console Host: das Icon von `conhost.exe`), unter Linux ein PNG aus dem aktuellen Icon-Theme, aus `hicolor` oder `pixmaps`. Die Icons erscheinen einige Sekunden nach der Liste. Anwendungen ohne verwendbares Icon zeigen ihren Anfangsbuchstaben, Terminals `>_`. Unter Linux werden nur PNG-Icons bis 256 px (und 512 KiB) in den Theme-Größen 32, 48, 64, 128 und 256 px, aus `hicolor` oder `pixmaps` angezeigt; Anwendungen, deren Icon nur als SVG, XPM, in einer anderen PNG-Größe oder als größeres PNG vorliegt, zeigen einen Buchstaben.

Gespeichert werden ID und Name der Anwendung, nicht ihre Befehlszeile. Beim Start ermittelt HerdCtrl die aktuelle Programmdatei aus dem Desktop-Eintrag, damit Updates und verschobene Installationen weiter funktionieren. Ist eine Anwendung deinstalliert, bittet eine Meldung um eine andere.

Anwendungen starten direkt, ohne Shell. Neue Fenster von Ptyxis und GNOME Text Editor startet HerdCtrl mit deren Option für eine eigene Instanz, damit sich die Fenster sicher zuordnen lassen.

### Programme im Terminal

Wähle ein Terminal (zum Beispiel **Ptyxis**) und trage unter **Program in terminal** das Programm ein, etwa `herdr` oder `htop`. HerdCtrl öffnet das Terminal und startet das Programm darin über `sh -c`. Ein späterer Start findet das Terminal, in dem dieses Programm noch läuft, und verschiebt es nur.

Unter Windows gilt das mit einer anderen Shell und einer Einschränkung für Eingabeaufforderung, PowerShell und Windows Terminal; siehe [HerdCtrl unter Windows](#herdctrl-unter-windows).

### Eigene Befehle

**Advanced → Custom command** führt eine Befehlszeile über `sh -c` mit deinen Benutzerrechten aus. Sie ersetzt die Anwendungsauswahl. Trage nur Befehle ein, denen du vertraust.

- **Run in terminal** startet den Befehl in deinem Standard-Terminal: die Wahl von `xdg-terminal-exec`, sonst das erste installierte aus Ptyxis, GNOME Terminal, Console, Ghostty, Konsole, Alacritty, kitty, WezTerm und foot. Interaktive Programme brauchen das.
- Alternativ nennst du das Terminal selbst, zum Beispiel `xterm -e htop`.
- Bei anderen Programmen hilft eine Option für eine neue Instanz, wenn das Programm sonst nur ein vorhandenes Fenster in den Vordergrund holt.

## Displays

Die Seite **Displays** (Navigation unten, oder **Show displays** in der Palette) zeigt, was HerdCtrl über deine Bildschirme weiß.

<img src="images/screenshot-displays.png" alt="Die Seite Displays mit vier Bildschirmen, Auflösung, Skalierung, Arbeitsbereich und Position" width="100%">

- **Session:** die Sitzung (zum Beispiel `X11`, `GNOME 50 · Wayland` oder *Wayland · unsupported*), ihr Zustand (zum Beispiel *GNOME extension connected*) und unter GNOME die Anzeige *Extension connected*. Ein Display-Fehler steht hier in Rot.
- **Identify displays** zeigt ein paar Sekunden lang eine große Nummer auf jedem Bildschirm. **Hide numbers** (Werkzeugleiste) blendet sie früher aus. **Refresh displays** liest die Bildschirme neu ein, nachdem du die Anordnung geändert hast.
- **Tabelle:** `#`, Name (der Anschluss, zum Beispiel `DP-5`), Auflösung (`1920 × 1200`), Skalierung (`125 %`), Arbeitsbereich (`1920 × 1160`) und Position (`1920, 0`).
- Eine Legende erklärt die schraffierten Streifen, zum Beispiel *Hatched areas: top bar and dock stay free*.

Die Bildschirmnummern folgen der aktuellen Anordnung, von oben nach unten und von links nach rechts. Auf der Karte zeigt die Beschriftung über jedem Bildschirm Nummer, Name und Auflösung (*1 · DP-2 · 1920 × 1200*). Layouts speichern **Anschlussnamen** (zum Beispiel `DP-5`), keine Nummern. Steckst du Bildschirme in anderer Reihenfolge ein, wandert eine gespeicherte Zone deshalb nicht auf einen anderen Bildschirm. Lässt sich kein Bildschirm lesen, sagt die Karte *No displays available. Check the event log, then Refresh displays.*

### Arbeitsbereich

Unter GNOME füllen Zonen den **Arbeitsbereich** jedes Bildschirms: Obere Leiste und ein festes Dock bleiben sichtbar. Die Karte zeigt die reservierten Streifen schraffiert. Dafür braucht es die Erweiterung vom 2026-11-09 oder neuer (nach dem Update ab- und wieder anmelden). Unter X11 und mit älteren Erweiterungen nutzen Zonen den ganzen Bildschirm.

### Koordinaten

- **X11:** Geometrie aus `xrandr --verbose`, auch mit negativen Versätzen. Die Karte zeigt den horizontalen XRandR-Transformationsfaktor. Toolkit-Skalierung pro Bildschirm, ungleichmäßige Transformationen und beliebige Drehungen sind nicht vollständig abgebildet.
- **GNOME:** logische Bildschirmrechtecke und Skalierung vom Compositor. Die Platzierung nutzt dieselben logischen Koordinaten, ohne noch einmal mit der Skalierung zu multiplizieren. Gespiegelte Anschlüsse teilen sich einen logischen Bildschirm.
- Ist der Bildschirm einer Zone getrennt, schlägt sie mit sichtbarem Fehler fehl, statt auf einen anderen Bildschirm auszuweichen.

## Globale Hotkeys

<img src="images/screenshot-hotkey.png" alt="Hotkey-Aufnahme" width="100%">

1. In der Titelzeile des Workspaces auf **Record** (oder **Change**) klicken.
2. Die ganze Kombination drücken, zum Beispiel **Super+Alt** halten und **D** drücken. Mindestens ein Modifikator (Super, Strg, Alt oder Umschalt) ist nötig.
3. **Save**. Der Tray übernimmt neue Hotkeys nach etwa einer Sekunde. Bis dahin zeigt die Fußzeile *Unsaved changes*.

**Escape** oder **Cancel** beendet die Aufnahme, ebenso ein Klick in ein Textfeld. Nicht unterstützte Tasten zeigen einen Hinweis. **Clear** entfernt den Hotkey. Gespeichert wird er als Text, zum Beispiel `Super+Alt+KeyD`.

Gut zu wissen:

- egui meldet die Super-Taste unter Linux nicht. Die Aufnahme fragt deshalb den X-Server, ob Super gedrückt ist (der Editor läuft unter X11/XWayland).
- Eine Kombination, die schon der Desktop oder der laufende Tray greift, kommt bei der Aufnahme nie an. Um die aktuelle Kombination eines Workspaces neu aufzunehmen, löschst du sie zuerst und speicherst.
- Unter GNOME richten sich Buchstaben nach dem aktuellen Tastaturlayout, unter X11 zählen physische Tastencodes.
- Konflikte mit Kürzeln, die der Desktop schon belegt, kommen als Benachrichtigung.
- GNOME: bis zu 256 Hotkeys. Die Griffe enden, wenn der Tray beendet wird. Nach einem Absturz laufen sie nach etwa 20 Sekunden ab, und das Abschalten der Erweiterung gibt sie sofort frei.

## Einen Workspace starten

<img src="images/screenshot-launching.png" alt="Ein Workspace beim Start" width="100%">

**Launch** (Header oder **Strg+Enter**), das Tray-Menü und der Hotkey lösen denselben Ablauf aus. Ein Start setzt jede Zone des Workspaces in Gang; jede Zone hat ihre eigene Startverzögerung.

### Launch-Sequenz

Die Tabelle unter der Karte listet die Zonen in Startreihenfolge:

| Spalte | Inhalt |
|---|---|
| **#** | Position in der Startreihenfolge. |
| **Application** | Name der Anwendung; *Choose an app*, wenn keine gesetzt ist, *Custom command* bei einem Befehl und bei Terminal-Zonen das Programm (`Ptyxis · herdr`). |
| **Display** | `2 · DP-5`, oder `DP-5` mit Warnsymbol, wenn der Bildschirm nicht verbunden ist. |
| **Delay** | Die Startverzögerung der Zone (`500 ms`). |
| **Status** | `—` im Leerlauf; während und nach einem Start ein farbiger Punkt und das Wort *Waiting*, *Placing*, *Placed*, *Failed* oder *Aborted*. |

Die Zeilenreihenfolge ist die Zonenreihenfolge in `layouts.json` und zugleich die Reihenfolge, in der HerdCtrl die Zonen anstößt. Wichtig zu wissen, was das bedeutet: Zonen warten **nicht** aufeinander. Jede Zone läuft parallel, nach ihrer eigenen Verzögerung. Nur Zonen **derselben Anwendung** (auch Terminal-Zonen) starten nacheinander, in Tabellenreihenfolge, damit sich jedes neue Fenster seiner Zone zuordnen lässt. Mit der Verzögerung verschaffst du langsamen Programmen einen Vorsprung. Eine Zeile ziehst du am Griff in eine andere Position; während eines Starts geht das nicht.

### Start, Abbruch, Wiederholung

- Während eines Starts zeigt jede Zone auf der Karte *Waiting*, *placing…*, *Placed* oder den Fehler, und der Header zeigt **Abort · n / m** (fertige Zonen von allen Zonen). Die Fußzeile sagt *Launching {name} · n / m*.
- **Abort** (derselbe Knopf, oder **Esc**, wenn nichts anderes die Taste braucht) hört auf, auf Fenster zu warten. Es startet keine weiteren Programme und verschiebt keine weiteren Fenster. Zonen, die nicht fertig waren, zeigen *Aborted*. Abort **beendet keine Programme**, die schon gestartet wurden; sie laufen weiter (*Launch aborted. Started programs keep running.*).
- Danach zeigt die Fußzeile das Ergebnis: *6 of 6 placed in 5.0 s*, *4 of 6 placed, 2 failed in 7.3 s*, *3 of 6 placed, 3 aborted in 2.1 s* oder *3 of 6 placed, 1 failed, 2 aborted in 2.1 s*.
- **Retry n failed** (Fußzeile, oder in der Palette) startet nur die fehlgeschlagenen oder abgebrochenen Zonen neu. Der Knopf bleibt, bis du den Workspace änderst oder einen neuen Start auslöst.

Startet der Tray einen Workspace, bleiben erfolgreiche Platzierungen still, und Fehler kommen als Desktop-Benachrichtigung.

<img src="images/screenshot-launch-failed.png" alt="Start mit einer fehlgeschlagenen Zone" width="100%">

### Wie Fenster gefunden werden

1. HerdCtrl sucht zuerst ein **offenes Fenster** der Anwendung der Zone. Anwendungen erkennt es an ihrer eigenen Programmdatei oder der Prozessidentität aus dem Desktop-Eintrag, Microsoft-Store-Apps an ihrer App-Kennung (AUMID), nie am Fenstertitel. Gemeinsam genutzte Interpreter wie `python` allein kennzeichnen keine Anwendung.
2. Gibt es mehrere passende Fenster, nimmt es die niedrigste stabile Fenster-ID, die keine andere Zone dieses Workspaces belegt. Wiederholte Starts nutzen deshalb dieselben Fenster.
3. Ist kein freies Fenster da, startet es die Anwendung und wartet auf ein neues Fenster dieses Prozesses oder seiner Kinder. Bei einer Microsoft-Store-App zählt nur der Prozess, den Windows meldet, nicht seine früheren Kindprozesse. Fenster, die ein schon laufender Prozess derselben Anwendung übernimmt, zählen auch.
4. Läuft eine Anwendung schon, startet HerdCtrl sie über die **Neues-Fenster-Aktion** ihres Desktop-Eintrags, sofern es eine gibt. Ohne diese Aktion holt die Anwendung meist nur ihr Fenster nach vorn, und die Zone meldet, dass kein zweites Fenster erschienen ist. Eine Microsoft-Store-App, die schon läuft, wird erneut aktiviert, was ihr offenes Fenster meist nur nach vorn holt; erscheint kein zweites Fenster, meldet die Zone *{name} is already running and offers no way to open a second window, so none opened. Open another window manually, then launch the workspace again.*
5. Vor dem Verschieben prüft HerdCtrl die PID des Fensters erneut, damit nie ein fremdes Fenster bewegt wird.

### Zeiten

- Jede Zone wartet ihre **Startverzögerung** ab und dann bis zu **5 Sekunden** auf ihr Fenster. Jeder Hilfsaufruf ist auf 2 Sekunden begrenzt.
- Ein neu geöffnetes Fenster wird 0,25, 0,75 und 1,75 Sekunden nach der ersten Platzierung erneut gesetzt, weil Programme wie Ptyxis (restore-window-size) oder Zen ihre gemerkte Größe erst danach anwenden.
- Zonen laufen parallel, aber alle Zonen derselben Anwendung, auch Terminal-Zonen, starten nacheinander (in der Reihenfolge der Launch-Sequenz), damit jedes neue Fenster seiner Zone zugeordnet werden kann. Jede kann bis zu ihrer Verzögerung plus 5 Sekunden dauern.
- Ganze Workspace-Starts laufen nacheinander: Zweimal schnell den Hotkey drücken startet nicht alles doppelt.
- Läuft die Positionierung in den Timeout, bleiben die Programme trotzdem offen.

Programme, die sich selbst aktualisieren (die laufende Programmdatei erscheint als *(deleted)*), erkennt HerdCtrl weiter über den Desktop-Eintrag, aus dem sie gestartet wurden.

## Command Palette

<img src="images/screenshot-command-palette.png" alt="Die Command Palette mit Start- und Workspace-Aktionen und ihren Kürzeln" width="100%">

Drücke **Strg+K** oder klicke auf das Suchfeld im Header (*Search actions…*). Tippe ein paar Buchstaben dessen, was du willst (zum Beispiel `log`), bewege dich mit **↑** und **↓** und drücke **Enter**. **Esc**, ein Klick daneben oder nochmals **Strg+K** schließt die Palette. Ohne Treffer steht dort *No matching action*. Nicht verfügbare Aktionen erscheinen abgedunkelt und tun nichts.

Jede Aktion des Editors steht in der Palette (Workspace, Start, Zonen, Displays, Event-Log, Seiten, Einstellungen, Tray, Update), jeweils mit Gruppe und Kürzel. Die Kürzel:

| Kürzel | Aktion |
|---|---|
| **Strg+K** | Command Palette öffnen |
| **Strg+S** | Speichern (nur bei ungespeicherten Änderungen) |
| **Strg+Enter** | Den gewählten Workspace starten |
| **Esc** | Laufenden Start abbrechen (siehe Hinweis unten) |
| **Strg+N** | Neuer Workspace |
| **Strg+D** | Zone zeichnen (nochmals: Zeichnen beenden) |
| **Strg+L** | Event-Log ein- oder ausblenden |
| **Strg+,** | Einstellungen zeigen |
| **Strg+1** bis **Strg+9** | Zu Workspace 1 bis 9 wechseln |
| **Entf** | Fokussierte Zone löschen, nach einer Rückfrage |

Kürzel greifen nicht, solange du einen Hotkey aufnimmst. **Esc** tut pro Druck genau eine Sache, in dieser Reihenfolge: Hotkey-Aufnahme beenden, Palette schließen, Dialog oder Anwendungsauswahl schließen, ein fokussiertes Element loslassen, eine gezogene Zone zurücksetzen, den Overlay-Inspector schließen, einen laufenden Start abbrechen.

## Event-Log

**Show event log** (Fußzeile oder **Strg+L**) öffnet ein Feld über der Fußzeile, höchstens 40 % der Fensterhöhe. Jede Zeile hat die lokale Uhrzeit (`12:04:31`), eine Stufe und den Text:

| Stufe | Verwendung |
|---|---|
| `OK` | Eine Zone wurde platziert, der Start war erfolgreich |
| `RUN` | Ein Start begann, eine Zone wird platziert |
| `ERR` | Ein Fehler: Zonenfehler, Speicherfehler, Probleme mit Tray oder Updater |
| `INFO` | Neutrale Meldungen, zum Beispiel *Workspaces saved. The tray applies the hotkeys.* |

Das Log behält die letzten 500 Einträge der Sitzung und wird nicht gespeichert. Es läuft zur neuesten Zeile mit. Fehler beim Speichern oder bei einem Hotkey öffnen es automatisch.

## Settings

Die Seite **Settings** (Navigation unten oder **Strg+,**):

| Abschnitt | Inhalt |
|---|---|
| **Appearance** | **System**, **Dark** oder **Light**. |
| **Behaviour** | **Snap to edges** und **Start at login** (derselbe Schalter wie im Tray-Menü). |
| **Files** | **Layouts file** mit Pfad (markierbarer Text) und **Version**. |
| **Motion** | *Reduced motion: on (system)* oder *Reduced motion: off (system)*. |

## Tray

`herdctrl --tray` ist ein kleiner Hintergrundprozess ohne Editorfenster und ohne Renderer. Er hält die globalen Hotkeys und zeigt ein Symbol in der oberen Leiste.

| Menüeintrag | Wirkung |
|---|---|
| *Workspace-Name (Hotkey)* | Startet diesen Workspace. Ohne Workspaces zeigt das Menü den deaktivierten Eintrag *No workspaces yet*. |
| **Update to X…** | Nur wenn ein neueres Release bekannt ist: öffnet den Updater in einem Terminal. |
| **Edit workspaces…** | Öffnet den Editor. |
| **Start at login** | Schreibt oder entfernt `~/.config/autostart/herdctrl.desktop`. |
| **Check for updates daily** | Schaltet die tägliche Update-Prüfung (siehe [Update-Prüfung und Datenschutz](#update-prüfung-und-datenschutz)). |
| **Quit HerdCtrl** | Beendet den Tray und gibt die Hotkeys frei. |

- Der Editor startet beim Öffnen auch den Tray, falls er nicht läuft. Speichern im Editor startet ihn wieder, falls du ihn beendet hattest.
- Der Tray lädt `layouts.json` etwa eine Sekunde nach jeder Änderung neu, auch wenn du die Datei von Hand bearbeitest.
- Pro Layout-Datei läuft nur ein Tray, ein zweiter beendet sich.
- Fehler (fehlgeschlagene Starts, belegte Kürzel, ungültige Konfiguration) erscheinen als Desktop-Benachrichtigungen.
## Darstellung

Wähle **System**, **Dark** oder **Light** unter **Appearance** auf der Seite Settings (oder in der Command Palette über den Namen: *Use dark appearance* und so weiter). Mit **System** liest HerdCtrl beim Start die Hell/Dunkel-Einstellung des Desktops aus dem XDG-Settings-Portal. Die Wahl liegt in `~/.config/herdctrl/ui.json`.

<img src="images/screenshot-editor-light.png" alt="Helles Thema" width="100%">

- **Dark** ist die Voreinstellung. Das Thema **Light** ist vorläufig: Es nutzt dieselbe Aufteilung und dieselben Rollen, aber seine Farben sind noch nicht fein abgestimmt. Wo eine Statusfarbe als Text auf hellem Grund zu blass ist, bleibt der Text in der normalen Textfarbe, und der farbige Punkt oder das Symbol davor trägt den Status.
- **Reduzierte Bewegung:** Der Editor animiert Panels, Hover-Wechsel und das Pulsieren einer Zone, die gerade platziert wird. Schaltet das System Animationen ab (Windows: Animationen im Clientbereich; GNOME: *enable-animations*), werden Animationen durch sofortige Wechsel und eine statische Hervorhebung ersetzt. HerdCtrl liest diese Einstellung beim Start, eine Änderung im System braucht also einen Neustart des Editors. Settings zeigt den Zustand als *Reduced motion: on (system)* oder *off (system)*.
- **Schriften und Symbole:** Der Editor nutzt IBM Plex Sans Condensed und IBM Plex Mono, in das Programm eingebettet, und einen kleinen Satz Vektorsymbole, den HerdCtrl selbst zeichnet. Beide Schriften stehen unter der SIL Open Font License 1.1. Die Gestaltungsregeln stehen in [design-system.md](design-system.md).

## Dateien

| Datei | Inhalt |
|---|---|
| `$XDG_CONFIG_HOME/herdctrl/layouts.json` (Standard `~/.config/herdctrl/layouts.json`) | Alle Workspaces, Zonen und Hotkeys |
| `~/.config/herdctrl/ui.json` | Darstellung |
| `~/.config/herdctrl/update.json` | Update-Prüfung: Einstellung, Zeit der letzten Prüfung, neueste Version, zuletzt gemeldete Version |
| `~/.local/share/herdctrl/installed-version` | Stempel des Installers mit der installierten Version |
| `~/.config/autostart/herdctrl.desktop` | Existiert, solange **Start at login** an ist |
| `%LOCALAPPDATA%\herdctrl\layouts.json` | Windows: Ort der Layouts; `ui.json` und `update.json` liegen im selben Ordner. Ist `XDG_CONFIG_HOME` gesetzt, hat es Vorrang. |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` | Windows: Wert, solange **Start at login** an ist |
| `%TEMP%\herdctrl-{tray,editor}-<hash>.lock` | Windows: Sperren für Editor und Tray |
| `$XDG_RUNTIME_DIR/herdctrl-{tray,editor}-<hash>.lock` | Sperren für Editor und Tray, ein Paar je Layout-Datei (der Hash ist FNV-1a über den Pfad und bleibt zwischen Toolchains gleich) |

### layouts.json

Die Liste der Workspaces heißt aus Kompatibilitätsgründen weiter `views`; der Schlüssel behält diesen Namen, damit vorhandene Dateien unverändert laden.

```json
{
  "views": [
    {
      "name": "Workstation",
      "hotkey": "Super+Alt+KeyD",
      "zones": [
        {
          "name": "herdr",
          "monitor": "DP-5",
          "application": { "id": "org.gnome.Ptyxis", "name": "Ptyxis" },
          "terminal_command": "herdr",
          "delay_ms": 0,
          "bounds": { "x": 0.0, "y": 0.0, "width": 0.5, "height": 1.0 }
        },
        {
          "name": "Notizen",
          "monitor": "DP-6",
          "command": "xterm -e vim ~/notizen.md",
          "delay_ms": 500,
          "bounds": { "x": 0.5, "y": 0.0, "width": 0.5, "height": 1.0 }
        }
      ]
    }
  ]
}
```

| Feld | Bedeutung |
|---|---|
| `hotkey` | Leer oder `Modifikator+…+Taste` mit Tastennamen wie `KeyD`, `Digit1` oder `F10` |
| `monitor` | Anschlussname des Bildschirms |
| `application` | ID des Desktop-Eintrags und Anzeigename |
| `terminal_command` | Programm in einer Terminal-Anwendung |
| `command` | Eigener Befehl (statt `application`) |
| `run_in_terminal` | `command` im Standard-Terminal ausführen |
| `delay_ms` | Startverzögerung |
| `bounds` | Anteile am Arbeitsbereich des Bildschirms |

Unbekannte Felder werden abgelehnt. Gespeichert wird über eine private Zwischendatei, die atomar umbenannt wird. Eine ungültige Datei bricht den Start mit Fehlermeldung ab, statt überschrieben zu werden. Liegt nach einer Unterbrechung noch `layouts.json.tmp` herum, prüfst und entfernst du sie vor dem nächsten Speichern.

## Grenzen

- **Speicher:** Der Editor braucht mit dem Vulkan-Renderer 29 bis 31 MB (gemessen mit Intel-GPU; das PRD-Ziel von 30 MB wird nur bei einem Teil der Starts erreicht), nach einem Rückfall auf OpenGL etwa 85 MB. Der proprietäre NVIDIA-Treiber ist nicht gemessen. Auf AMD-GPUs hängt schon der Vulkan-Treiber an LLVM, dort braucht der Editor mehr. Der Tray, der dauerhaft läuft, braucht etwa 2 MB eigenen Speicher. Details in [VALIDATION.md](../VALIDATION.md).
- Wrapper-Skripte, Sandbox-Anwendungen und Terminal-Server, die alle Fenster in einem Prozess führen (GNOME Console, GNOME Terminal), lassen sich nicht immer sicher erkennen. HerdCtrl rät nicht: Es startet ein neues Fenster, ordnet nach Startreihenfolge zu oder meldet einen Timeout.
- Eine Anwendungszone und ein eigener Befehl für **dasselbe Programm** in einem Workspace werden nicht unterstützt, weil sich ihre Fenster nicht sicher unterscheiden lassen.
- Fenstermanager und Programme können Mindestgrößen erzwingen oder Rahmen hinzufügen. Pixelgenaue Außenmaße hängen deshalb vom Desktop ab.
- Sehr kurzlebige Startprozesse können enden, bevor HerdCtrl ihre Kinder sieht.
- Unter Windows 11 öffnen sich Fenster von Eingabeaufforderung, PowerShell und Windows Terminal im Windows-Terminal-Prozess und lassen sich nicht platzieren; Zonen damit werden vor dem Start abgelehnt. Siehe [Grenzen unter Windows](#grenzen-unter-windows).
- Unter Linux zeigen Anwendungen, deren Icon nur als SVG, XPM, als PNG außerhalb der Theme-Größen 32, 48, 64, 128 und 256 px oder als PNG über 256 px oder 512 KiB vorliegt, statt des Icons einen Buchstaben.
- Noch nicht geprüft: absolute Fensterursprünge nativer Wayland-Fenster, gebrochene Skalierung und das Ein- und Ausstecken von Bildschirmen unter GNOME.

## Fehlerbehebung

| Symptom | Abhilfe |
|---|---|
| `Library libxkbcommon-x11.so could not be loaded` | `libxkbcommon-x11-0` und `libxcb-xkb1` installieren. Sie werden auch unter Wayland gebraucht, weil der Editor über XWayland läuft. |
| Die Seite Displays zeigt einen roten Display-Fehler, oder die Karte sagt *No displays available* | Erweiterung installieren und aktivieren, ab- und wieder anmelden, dann **Refresh displays**. Prüfen mit `python3 scripts/check-gnome.py`. |
| Die Seite Displays zeigt **Wayland · unsupported** | Der Compositor ist nicht GNOME 50. Eine X11-Sitzung oder GNOME 50 verwenden. |
| Tray-Symbol fehlt | AppIndicator-Erweiterung aktivieren. Hotkeys funktionieren auch ohne Symbol. |
| Hotkey tut nichts | **Tray active** im Header prüfen, nach der Aufnahme speichern und auf eine Konflikt-Benachrichtigung achten. Eventuell belegt der Desktop die Kombination. |
| Eine Zone meldet immer *No new … window appeared* | Die Anwendung holt nur ihr vorhandenes Fenster nach vorn. Ein Fenster je Anwendung verwenden oder einen eigenen Befehl mit Neues-Fenster-Option. |
| Editorfenster bleibt leer, zeigt Darstellungsfehler oder stürzt ab | Mit `HERDCTRL_RENDERER=glow` starten, um OpenGL zu nutzen, und GPU und Treiber melden. |
| Zonen überdecken die obere Leiste | Erweiterung aktualisieren und ab- und wieder anmelden, damit sie den Arbeitsbereich meldet. |

## Entwicklung

Regeln für Mitwirkende und Coding-Agenten stehen in [AGENTS.md](../AGENTS.md) und [CLAUDE.md](../CLAUDE.md). Die Produktanforderungen stehen in [PRD.md](../PRD.md), Messungen und Abnahmen in [VALIDATION.md](../VALIDATION.md). Die Gestaltungsregeln stehen in [design-system.md](design-system.md).

### Prüfungen

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
node scripts/gnome-controller.test.mjs
python3 scripts/package-gnome-extension.py
```

Die CI führt das unter Ubuntu aus, dazu einen Rust↔GJS-Protokolltest auf einem isolierten D-Bus und die X11-Integration unter Xvfb und Openbox. Die Build-Ergebnisse (Programmdatei, Erweiterungs-ZIP, X11-Messung als JSON) werden hochgeladen. Releases veröffentlicht die CI nicht.

### UI-Tests und Screenshots

`cargo test` bedient den Editor über `egui_kittest` mit simulierter Maus und Tastatur, ohne GPU: Workspace anlegen, mit Strg+S speichern, Workspace über das Menü und eine Rückfrage löschen, die Command Palette (Strg+K), eine fokussierte Zone mit den Pfeiltasten verschieben, das Inspector-Overlay unter 1100 px und eine Anwendung mit den Pfeiltasten wählen.

Zwei Tests auf Abruf zeichnen den Editor über einen wgpu-Adapter mit festen Beispieldaten:

```sh
# Alle Hauptzustände, dunkel und hell, nach target/ui-snapshots/
cargo test --locked render_ui_snapshots -- --ignored
# Die Galerie für README und Handbuch in docs/images/
cargo test --locked render_docs_screenshots -- --ignored
```

Sie vergleichen nicht mit gespeicherten Bildern. Sieh dir jedes neu erzeugte Bild an, bevor du es committest. Details in [images/README.md](images/README.md).

### X11-Integration

Auf einem X11-Desktop:

```sh
sudo apt-get install xterm xdotool x11-utils
cargo test --locked x11_ -- --ignored --test-threads=1 --nocapture
cargo build --release --locked
python3 scripts/check-x11.py --output /tmp/herdctrl-x11-acceptance.json
```

Die Rust-Tests öffnen auf jedem Bildschirm kurzlebige Terminals und vergleichen deren Client-Geometrie (`xwininfo`) mit 32 Pixeln Toleranz. Sie prüfen außerdem, dass ein fremdes Fenster liegen bleibt, dass der Timeout ohne Fenster greift und dass ein getrenntes Ziel abgelehnt wird, bevor etwas startet. Die Python-Prüfung nutzt eine eigene temporäre Konfiguration, drückt `Strg+Alt+Umschalt+F10`, während ein anderes Fenster den Fokus hat, und misst Startzeit und Speicher. Halte dieses Kürzel frei und fass die Testfenster während des Laufs nicht an.

### GNOME-Live-Tests

Auf Abruf in einer echten GNOME-50-Sitzung. Sie brauchen `python3-gi`, `gir1.2-gtk-4.0` und `x11-utils` und lassen gespeicherte Layouts unverändert:

```sh
HERDCTRL_LIVE_GNOME=1 cargo test --locked gnome_live_launch_and_resize_on_each_monitor -- --ignored --nocapture --test-threads=1
cargo build --release --locked
HERDCTRL_LIVE_GNOME=1 cargo test --locked gnome_live_identification_positions_and_cleans_up_labels -- --ignored --nocapture --test-threads=1
```

Der erste öffnet auf jedem Bildschirm rahmenlose GTK-Testfenster, nativ unter Wayland und unter XWayland, und schreibt `target/gnome-live-acceptance.json`. Der zweite prüft die Bildschirmnummern.

### Speicher und Startzeit messen

```sh
cargo build --release --locked
scripts/measure-rss.sh 5
```

Das Skript startet den Editor mit einer Wegwerf-Konfiguration, wartet auf das Fenster, das zu seiner eigenen PID gehört, und meldet die Zeit bis zum sichtbaren Fenster, VmRSS und RssAnon. `HERDCTRL_RENDERER=glow scripts/measure-rss.sh 5` misst zum Vergleich den OpenGL-Rückfall.

### Icon

Das Fenstersymbol stammt aus `assets/icon.png`, die Quelle ist `assets/icon.svg` (`rsvg-convert -w 256 -h 256 assets/icon.svg -o assets/icon.png`). Das vollständige Icon-Set mit hicolor-Ordnern und Desktop-Eintrag liegt in `assets/HerdCtrl-Iconset/`.
