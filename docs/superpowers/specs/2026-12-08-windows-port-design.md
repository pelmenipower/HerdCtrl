# Design: Windows-Portierung

Stand 2026-12-08. Grundlage ist die Recherche `.superpowers/sdd/windows-port-research.md` (Konzept-Agent). Ihre Abschnitte 3 (Zielarchitektur), 5 (Testbarkeit) und 6 (Regeln und Risiken) gelten als Teil dieser Spec, soweit unten nichts anderes steht. Der Ablauf steht im Plan `docs/superpowers/plans/2026-12-08-windows-port.md`.

Auftrag des Benutzers vom 2026-12-08: Die funktionierende Unix-Integration soll nach Windows portiert werden, mit voller Parität. Der Benutzer hat freigegeben, dass Windows aus PRD §7 in den Umfang kommt und die PRD einen eigenen Abschnitt bekommt.

Betroffene PRD-Abschnitte: Kopf (Target OS), 4.1 (Monitore), 4.3 (Konfigurationspfad), 4.4 (Tray, Hotkeys), 4.5 (Launch-Engine), 4.7 (Installer, SIGTERM), 5 (Dateistruktur), 6 (Laufzeitziele je Plattform), 7 (Windows fällt aus dem Future Scope), neu 4.8.

## 1. Umfang

**Erste Stufe (dieser Branch):** Editor; Monitore mit Arbeitsbereich und DPI; Fensterliste und Platzierung mit PID-Prüfung, DWM-Rändern, Restore und zweitem Durchlauf; Prozessbaum; App-Picker aus Startmenü-`.lnk`; Terminals über `wt.exe`/`cmd.exe`; Tray mit Menü, Benachrichtigung, globalen Hotkeys, Stop-Event und Autostart; Systemtheme; Hotkey-Recorder mit Win-Taste; Update-Check und Updater-Start; `install.ps1` mit Test; Windows-Job in der CI; Release-ZIP mit gemeinsamem `SHA256SUMS`; `scripts/check-windows.ps1`; Doku DE/EN; PRD 4.8; Messwerte in `VALIDATION.md`.

**Nicht in Stufe 1** (Recherche §8, Extras): Store-/MSIX-Apps, Wiederverwendung von Terminalfenstern mit Skript, Picker-Icons, Exe-Ressourcen und Manifest, WinRT-Toasts, Code-Signatur, Job-Objekte, Tray-Logdatei, EDID-Anzeige, arm64, `winget`.

## 2. Pflichtpunkte (Abnahme)

Jeder Punkt wird im Review einzeln geprüft.

1. **Linux unverändert.** Verschobener Code wird wörtlich verschoben, Linux-Tests ziehen mit. Alle Linux-Gates sind `cfg(target_os = "linux")`, alle Windows-Gates `cfg(windows)`. `cfg(unix)` bleibt nur bei Dateimodi und dem Verzeichnis-fsync. Der Linux-Job der CI muss grün sein. Lokal kann Linux nicht laufen; dort wird zusätzlich `cargo check --target x86_64-unknown-linux-gnu` versucht. Scheitert das an C-Abhängigkeiten, entscheidet die CI.
2. **Bauen unter Windows:** `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` und `cargo build --release --locked` laufen grün auf `x86_64-pc-windows-msvc`.
3. **Abhängigkeiten** wie Recherche §3.1. `windows = "0.58"` ist die einzige neue Win32-Crate, die Linux-Crates stehen unter `[target.'cfg(target_os = "linux")'.dependencies]`. `Cargo.lock` bekommt nur die neue Kante; die aufgelösten Versionen der vorhandenen Pakete bleiben gleich.
4. **Plattformcode in eigenen Dateien** (Modulschnitt Recherche §3.2). In gemeinsamen Dateien stehen höchstens Fassaden-`cfg`; `dashboard.rs` enthält keine Backend-Variantennamen mehr.
5. **Keine Win32-, COM-, Registry- oder Prozessaufrufe im UI-Thread.** Ausnahme ist `GetAsyncKeyState` im Recorder, das nicht blockiert.
6. **Fenster nur über PID.** Unmittelbar vor jedem `SetWindowPos` prüft der Code `IsWindow` und die PID. Kein `FindWindow`, kein Titelvergleich, kein `SetForegroundWindow` und kein `SendMessage` an fremde Fenster. Fehlertexte wie in Recherche §3.4 (Prozess gewechselt, Administrator).
7. **Platzierung:** `SW_RESTORE` bei minimierten oder maximierten Fenstern, Ausgleich der DWM-Ränder über die reine Funktion `outer_rect`, `SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER` und ein zweiter Durchlauf, wenn der Rahmen danach abweicht. Der Prozess setzt beim Start Per-Monitor-DPI-v2.
8. **Monitore:** Der Name ist `DISPLAYn`, dazu Arbeitsbereich aus `rcWork` und `scale = effektive DPI / 96`. Reine Funktion `monitor_from_info` mit Tests.
9. **Prozesse:** Toolhelp für `descendants`/`has_ancestor`, Identität über den Exe-Pfad (Vergleich ohne Groß-/Kleinschreibung), Custom-Command über `cmd.exe /C` mit `CREATE_NO_WINDOW`.
10. **App-Picker:** Startmenü des Benutzers und des Systems, rekursiv `.lnk`; der Benutzereintrag maskiert den gleichen relativen Pfad im System. Links werden per COM auf dem Worker aufgelöst. Filter wie in Recherche §3.6. Getestet wird mit einer `.lnk`, die der Test per COM selbst erzeugt; kein Binär-Fixture im Repo.
11. **Tray:** plattformneutrales `MenuEntry`-Modell; Windows-Icon über `Shell_NotifyIconW` mit Popup-Menü, Balloon-Benachrichtigung und Neuaufbau bei `TaskbarCreated`. Die Schleife pumpt Nachrichten über `MsgWaitForMultipleObjectsEx`. `global-hotkey` 0.7 lebt auf dem Tray-Thread. Beendet wird über das benannte Event `Local\herdctrl-tray-<fnv16>` (Name gleich dem Lock ohne `.lock`) sowie über `WM_ENDSESSION` und Konsolen-Ctrl. Beim Beenden entfernt der Tray das Icon und gibt die Hotkeys frei.
12. **Autostart** über `HKCU\…\Run\HerdCtrl = "<exe>" --tray`. Ob er aktiv ist, entscheidet zusätzlich `StartupApproved`; das prüft die reine Funktion `enabled_from_registry` mit Tests.
13. **Dateien:** Konfiguration unter `%LOCALAPPDATA%\herdctrl\`, `XDG_CONFIG_HOME` hat auf allen Plattformen Vorrang. Speichern funktioniert unter Windows; heute scheitert es am Verzeichnis-fsync in `config.rs:151`, dafür kommt ein Test.
14. **Main:** GUI-Subsystem unter Windows. `--version`, `--help` und unbekannte Argumente bleiben im aufrufenden Terminal lesbar (`AttachConsole`).
15. **Update:** `curl.exe` mit eigenem 20-s-Wächter, `ShellExecuteW` für die Release-Notes, Updater `herdctrl-update.ps1` in einer neuen PowerShell-Konsole. `updater_args` wird ohne Prozessstart getestet. Kein HTTP im Prozess, kein Selbst-Update.
16. **Theme und Recorder:** `AppsUseLightTheme` steuert *System*. Die Win-Taste wird als Super erkannt, die Taste heißt unter Windows „Win“, das gespeicherte Format bleibt `Super+…`.
17. **Renderer:** Unter Windows nutzt der Editor wgpu mit DX12 (WARP als Rückfall) und Vulkan, startet nicht neu mit Glow und liest kein `/sys`. Der Identify-Helfer bleibt auf Glow.
18. **`install.ps1`** gemäß Recherche §3.10: kompatibel mit Windows PowerShell 5.1, Prüfsumme vor dem Entpacken, atomarer Austausch, Tray-Stopp über das Event mit 5 s Rückfall, Autostart nur umbiegen und nie neu anlegen, `-Check` mit Exit-Code 10/0, `-Uninstall`/`-Purge`, keine Adminrechte, kein `HKLM`. Isoliert testbar über `HERDCTRL_RELEASE_SOURCE` und `HERDCTRL_REGISTRY_ROOT` (`scripts/installer.test.ps1`).
19. **CI/Release:** Windows-Job wie in Recherche §3.10. `release.yml` aufgeteilt in `build-linux`, `build-windows` und `release`, mit einem gemeinsamen `SHA256SUMS`. Die cosign-Identität bleibt gleich, `install.sh` läuft unverändert weiter. Neue `.gitattributes`.
20. **Integrationsnachweis:** `windows_`-Tests (`#[ignore]`) mit einem eigenen `CreateWindowExW`-Testfenster; `scripts/check-windows.ps1` nur mit selbst gestarteten Prozessen und isolierter Konfiguration. Dazu ein Messlauf, der zeigt, welchem Prozess das Terminalfenster gehört. Das Ergebnis wird als Ruling R13 nachgetragen, bevor die Terminalregel als fertig gilt.
21. **Doku:** Handbuch und Manual mit gleichem Inhalt (unterstützte Systeme, Installation unter Windows, Dateien, Hotkeys, Grenzen, Fehlerbehebung), README (Badge, Satz, Feature, Einzeiler), beide Changelogs unter *Unveröffentlicht*, `run-app`-Skill mit Windows-Abschnitt, `VALIDATION.md` mit Messwerten nach Recherche §5.4 (Methode, Datum). Keine Versionsnummer erhöhen.

## 3. Rulings

Übernommen aus Recherche §9 als R1–R12, unverändert:

- R1 `windows = "0.58"` als einzige Win32-Crate.
- R2 Tray von Hand statt `tray-icon`/`muda`.
- R3 `global-hotkey` 0.7 bleibt, die Tray-Schleife pumpt Nachrichten.
- R4 `%LOCALAPPDATA%` statt `%APPDATA%`.
- R5 Monitorname `DISPLAYn`.
- R6 Dateisperre statt Named Mutex, benanntes Event statt SIGTERM.
- R7 GUI-Subsystem plus `AttachConsole`.
- R8 `cmd.exe /C` mit `CREATE_NO_WINDOW` für Custom-Commands.
- R9 Store-/MSIX-Apps und Wiederverwendung von Terminalfenstern mit Skript nicht in Stufe 1.
- R10 Die Terminalregel wird erst nach dem Messlauf festgeschrieben (R13).
- R11 Der Release-Workflow wird in Build-Jobs und einen Signier-Job geteilt.
- R12 (neu) PRD bekommt §4.8; die Zeile in §7 entfällt, Kopf und §5 werden nachgezogen. Grund ist der ausdrückliche Auftrag des Benutzers vom 2026-12-08. Falls das falsch ist: die PRD-Änderung zurücknehmen, ein Commit.
