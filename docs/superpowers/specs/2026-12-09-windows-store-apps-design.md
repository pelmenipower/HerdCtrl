# Store-Apps unter Windows — Design

Stand 2026-12-09, Branch `feature/windows-store-apps` (gestapelt auf `feature/design-v1`). Auftrag des Benutzers vom 2026-12-09: „Editor“ (Notepad) und andere Store-Apps sollen in der Anwendungsauswahl erscheinen und sich starten und platzieren lassen. Grundlage: `.superpowers/sdd/windows-store-apps-research.md` (Abschnitte 2–4, 10–13). App-Icons folgen auf eigenem Branch `feature/app-icons`.

Betroffene PRD-Abschnitte: §4.8 (Satz „Microsoft Store (MSIX) apps are not listed yet“ fällt), §5 (Dateibaum). §4.5 bleibt: Aktivierung ist die Windows-Ausnahme in §4.8.

## Umfang

**Stufe 1 (dieser Branch):**

- S1 Paketierte Apps aus `shell:AppsFolder` stehen in der Anwendungsauswahl, mit lokalisiertem Namen („Editor“).
- S2 Sie starten über `IApplicationActivationManager::ActivateApplication`; die zurückgegebene PID ist die Wurzel für die Fensterzuordnung wie heute die Kind-PID.
- S3 Laufende paketierte Prozesse werden über ihre AUMID erkannt (`GetApplicationUserModelId`): Wiederverwendung eines offenen Fensters und die Single-Instance-Meldung funktionieren wie bei Desktop-Apps.
- S4 Der Inspector zeigt für paketierte Apps ohne Beschreibung „Windows app“.
- S5 `scripts/check-windows.ps1 -StoreProbe` prüft Start und Platzierung mit isolierter Konfiguration; er läuft nur auf ausdrückliche Freigabe des Benutzers, weil er echte Fenster öffnet.
- S6 Doku, PRD, Changelogs, `VALIDATION.md` (Enumerationsdauer gemessen).

**Nicht jetzt:** paketiertes Windows Terminal als Terminal mit Argumenten (Programm im Terminal), Manifest-Auswertung, WinRT, Icons.

## Pflichtpunkte

P1 **Datenmodell** (`src/core/applications.rs`): `InstalledApp` bekommt `pub start: Start` mit `enum Start { Spawn, Activate(String) }` (AUMID). Bei `Activate` ist `argv` leer. `command_for` darf bei leerem `argv` nicht mehr panicken. Alle Konstruktoren (auch Test-Fixtures auf beiden Plattformen und in `ui/`) setzen `start: Start::Spawn`. Linux erzeugt nie `Activate`.

P2 **Enumeration** (neu `src/core/applications/windows/apps_folder.rs`): `SHGetKnownFolderItem(FOLDERID_AppsFolder)` → `BindToHandler(BHID_EnumItems)` → `IEnumShellItems`; je Item Anzeigename (`SIGDN_NORMALDISPLAY`), `PKEY_AppUserModel_ID` und `PKEY_AppUserModel_PackageFullName` (lokal definierte `PROPERTYKEY`s, `fmtid 9f4c2855-9f79-4b39-a8d0-e1d42de1d5f3`, pid 5 bzw. 21). Übernommen werden **nur** paketierte Einträge (reine Funktion `packaged(aumid, package_full_name)`: Paketname nicht leer, AUMID enthält `!`, kein `\`, `/`, `:`). Eigener `ComGuard`, nur auf Workern. Strings mit `CoTaskMemFree` freigeben.

P3 **Zusammenführung**: `windows.rs::discover` hängt die paketierten Apps an die `.lnk`-Liste und sortiert wie bisher. `id` = AUMID wörtlich (Link-IDs enthalten nie `!`, keine Migration, bestehende `layouts.json` laden unverändert). `description` leer. `desktop_file` = leerer Pfad oder ein klar gekennzeichneter Pseudo-Pfad; die Validierung legt das fest. `is_terminal` nur für `Microsoft.WindowsTerminal_8wekyb3d8bbwe!App`, `terminal_exec: None`.

P4 **Aktivierung** (`src/os/windows/process.rs`, Fassade in `src/os/process.rs`): `activate(aumid) -> io::Result<Child>`; `CoCreateInstance(ApplicationActivationManager, CLSCTX_LOCAL_SERVER)`, `ActivateApplication(aumid, null, AO_NOERRORUI)`, dann `OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION)`; das Ergebnis ist ein Prozess-Handle mit PID und `wait` (bestehende `ConsoleChild`-Struktur wiederverwenden). Scheitert `OpenProcess`, trotzdem die PID liefern, `wait` meldet dann keinen Status. Linux: `Err(Unsupported)`.

P5 **Launcher** (`src/core/launcher.rs::launch_new`): bei `Start::Activate` ohne Terminal-Skript `process::activate`, sonst wie bisher `spawn`. Danach unverändert: PID als Wurzel, `descendants`, `pick`, PID-Prüfung vor jedem Verschieben. Kein Zuordnen über Titel oder Fensterklasse. `Activate` mit „Run in terminal“/Programm im Terminal gibt eine klare Fehlermeldung (Terminal ohne `terminal_exec`, wie heute).

P6 **Identität** (`src/os/process.rs`, `src/os/windows/process.rs`, `src/core/launcher/matching.rs`): `Identity.aumid: Option<String>` (Linux immer `None`), gelesen mit `GetApplicationUserModelId`. `AppMatcher` kennt die erwartete AUMID; `owns` vergleicht zuerst die AUMID. Damit greifen `reusable`, `owns_pid`, `app_running` und die Single-Instance-Meldung. Deren Text wird plattformneutral.

P7 **Inspector** (`src/ui/zone_editor.rs`): Meta-Zeile „Windows app“ für `Start::Activate` ohne Beschreibung.

P8 **Cargo**: Features `Win32_UI_Shell_PropertiesSystem` und `Win32_Storage_Packaging_Appx`; keine neue Crate, `Cargo.lock` unverändert.

P9 **Messung**: Dauer von `apps_folder::discover` auf dem Rechner des Benutzers (nur lesend, startet nichts) in `VALIDATION.md`. Liegt sie über 300 ms, enumeriert der Launcher den AppsFolder nur, wenn eine Zone eine AUMID-ID (`!`) hat.

P10 **Tests**: `packaged`-Tabelle; `#[ignore]`-Test gegen den echten AppsFolder (nur lesen, zählt paketierte Einträge); `owns` per AUMID vor Exe; `activate("")` liefert einen Fehler, ohne etwas zu starten; eigener Prozess hat `aumid == None`; `command_for` mit leerem `argv` panict nicht. Bestehende Tests bleiben grün, Linux-Target baut (`cargo clippy --target x86_64-unknown-linux-gnu`, sofern installiert, sonst CI).

## Rulings

- R1 Shell-Item-API statt WinRT `PackageManager` — liefert mit `ActivateApplication` eine PID und braucht kein WinRT — Kosten: COM-Code auf dem Worker.
- R2 `Application.id` = AUMID ohne Präfix — `!` trennt sie von Link-IDs — Kosten, falls falsch: eine Migration später.
- R3 AUMID-Identität gehört in Stufe 1 — sonst scheitert der häufigste Fall „Editor ist schon offen“.
- R4 `AO_NOERRORUI`; der Vordergrundwechsel durch die Aktivierung wird hingenommen und dokumentiert.
- R5 UWP-Apps (Rechner, Einstellungen) werden nicht ausgeschlossen. Ihr Rahmen gehört `ApplicationFrameHost`; `effective_pid` löst ihn heute schon auf die CoreWindow-PID auf. Ob der Rahmen sich verschieben lässt, klärt der `-StoreProbe`; scheitert es, steht die normale Fehlermeldung im Log und die Grenze im Handbuch.
- R6 Der `-StoreProbe` öffnet echte Fenster und läuft deshalb nicht in der Pipeline, sondern nur auf Freigabe des Benutzers.
- R7 PRD §4.8 und §5 werden geändert; Grund ist der ausdrückliche Auftrag des Benutzers vom 2026-12-09.
