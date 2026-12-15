# Hinweis auf Windows-Terminal-Delegation — Design

Stand 2026-12-15, Branch `feature/terminal-delegation-hint` (gestapelt auf `feature/readme-gallery`). Auftrag des Benutzers vom 2026-12-15: Unter Windows 11 soll der Editor anzeigen, wenn ein gewähltes Terminal (PowerShell, Eingabeaufforderung, Windows Terminal) sein Fenster an Windows Terminal abgibt und deshalb nicht platziert werden kann; der Launch soll dann sofort mit Erklärung scheitern statt nach 5 s. Grundlage: `.superpowers/sdd/terminal-delegation-hint-research.md`.

Ursache belegt (Ledger): `HKCU\Console\%%Startup` ohne `DelegationConsole` → Windows-11-Vorgabe → das Fenster gehört `WindowsTerminal.exe`, kein Nachfahre des Launchers; Zone 4 des Benutzers („Windows PowerShell“ mit `herdr`) scheitert nach 5 s.

Betroffene PRD-Abschnitte: §4.8 (Satz zur Delegation, Console Host als gelisteter Eintrag). §4.5, §4.9, §6 bleiben.

## Umfang

**Stufe 1 (dieser Branch):**

- S1 HerdCtrl liest die Windows-Einstellung für das Standardterminal und markiert Anwendungen, deren Fenster in Windows Terminal landen.
- S2 Der Launcher lässt eine solche Zone vor dem Start scheitern, startet nichts und erklärt, was zu tun ist.
- S3 Der Inspector zeigt einen Hinweis an der gewählten Anwendung, die Anwendungsauswahl eine Hinweiszeile.
- S4 „Console Host“ (`conhost.exe`, HerdCtrl-Standardterminal) steht in der Anwendungsauswahl, damit der Hinweis eine wählbare Alternative nennt.
- S5 Doku, PRD §4.8, Changelogs, README-Punkt, `VALIDATION.md`.

**Nicht jetzt:** Hinweis in der Launch-Sequenz, automatisches Umschalten auf Console Host, Schreiben der Windows-Einstellung, Erweiterung des `-TerminalProbe`.

## Pflichtpunkte

P1 **Erkennung** (neu `src/os/windows/console.rs`, in `src/os/windows/mod.rs` eingehängt): `enum ConsoleDelegation { ConsoleHost, WindowsTerminal }`, `console_delegation()` liest `HKCU\Console\%%Startup\DelegationConsole` über `registry::read_string` und die Build-Nummer über `RtlGetVersion`; reine Funktion `classify(value: Option<&str>, windows_11: bool)`: Windows 10 → `ConsoleHost`; Windows 11 → `ConsoleHost` nur bei CLSID `{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}` (Groß-/Kleinschreibung und Leerraum egal), sonst `WindowsTerminal`. Registry-Fehler gilt wie „fehlt“. Nur auf Workern. Keine neue Crate, keine neue `windows`-Feature.

P2 **Datenmodell** (`src/core/applications.rs`): `InstalledApp.opens_in_windows_terminal: bool`, alle Konstruktoren und Fixtures auf beiden Plattformen; Linux immer `false`.

P3 **Discovery** (`src/core/applications/windows.rs`): reine Funktion `opens_in_windows_terminal(file_name, delegation)`: `wt.exe` und `windowsterminal.exe` immer, `cmd.exe`, `powershell.exe`, `pwsh.exe` nur bei `WindowsTerminal`. `discover_with` liest die Delegation einmal und reicht sie an die Link-Auswertung durch; der synthetische Fallback „Command Prompt“ in `default_terminal` bekommt dasselbe Flag. Packaged Windows Terminal bleibt ausgeschlossen.

P4 **Console Host gelistet** (`windows.rs`): `discover_with` hängt den synthetischen Eintrag `console-host` („Console Host“, Beschreibung „Classic console window, HerdCtrl's default terminal“, `is_terminal`, Shell-Icon von `conhost.exe`, Flag `false`) an, wenn `conhost.exe` existiert. Die Validierung klärt, ob er ohne Programm im Terminal eine Shell öffnet.

P5 **Launcher** (`src/core/launcher.rs`): reine Funktion `windows_terminal_block(&InstalledApp) -> Option<String>`; Vorprüfung je Zone vor Matcher, Reuse und Start; meldet `Outcome::Failed` mit dem Text aus R4 und startet nichts. Das gilt auch für Retry.

P6 **UI**: Inspector (`src/ui/zone_editor.rs`) zeigt unter der Meta-Zeile der Anwendung `Icon::Warning` 14 px und umbrechenden Text in `text_muted` (Muster `src/ui/workspace.rs` `hints`). Anwendungsauswahl (`src/ui/app_picker.rs`) ersetzt bei markierten Apps die Beschreibungszeile durch `Icon::Warning` und `Opens in Windows Terminal · cannot be placed`. Keine neue Palette-Rolle, keine Warnfarbe.

P7 **Tests und Snapshots**: Tabellen für `classify`, `opens_in_windows_terminal`, `windows_terminal_block` (Text wörtlich); `console-host` im Ergebnis von `discover_with`-Logik ohne echtes Startmenü; kittest im Inspector (Hinweis da/nicht da). Neuer Zustand in `render_ui_snapshots` (Inspector mit markierter App, Picker offen), beide Themes. Galerie bleibt unverändert.

## Rulings

- R1 Die echte Einstellung wird gelesen, kein statischer Hinweis an allen Shells — sonst stört der Hinweis unter Windows 10 und bei „Windows Console Host“, wo alles funktioniert — Kosten, falls falsch: Windows 11 ohne installiertes Windows Terminal zeigt einen Hinweis zu viel (dokumentiert).
- R2 Abgelehnte Zonen starten nichts — ein nie platziertes Fenster bei jedem Launch und Retry wäre schlimmer; die übrigen Vorprüfungen starten ebenfalls nichts — Kosten: wer das Fenster trotzdem will, muss die Zone umstellen.
- R3 Console Host wird gelistet (Abweichung von §4.8 „Applications come from Start menu shortcuts and from the Apps folder“) — ohne ihn nennt der Hinweis eine Tat, die es nicht gibt; vom Auftrag des Benutzers vom 2026-12-15 gedeckt.
- R4 Texte: Picker `Opens in Windows Terminal · cannot be placed`; Inspector `Opens in Windows Terminal, which HerdCtrl cannot place. Choose Console Host, or set Windows Console Host under Settings → Privacy & security → For developers → Terminal.`; Launcher `Windows Terminal would host this window, which HerdCtrl cannot place. Nothing was started. Choose Console Host for this zone, or set Windows Console Host under Settings → Privacy & security → For developers → Terminal.`
- R5 Gelesen wird je Discovery (Editor-Worker und Launch-Worker), kein Cache — Refresh und jeder Launch sehen eine geänderte Einstellung.
