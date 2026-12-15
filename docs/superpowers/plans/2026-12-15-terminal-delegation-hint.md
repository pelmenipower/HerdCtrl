# Plan: Hinweis auf Windows-Terminal-Delegation

Spec: `docs/superpowers/specs/2026-12-15-terminal-delegation-hint-design.md`. Die Validierung legt Signaturen und Wellen bindend fest.

| Task | Dateien (exklusiv) | Inhalt | Pflichtpunkte | Welle |
|---|---|---|---|---|
| T1 | `src/os/windows/console.rs` (neu), `src/os/windows/mod.rs` | `ConsoleDelegation`, Lesen, `classify`, Tests | P1, P7 | 1 |
| T2 | `src/core/applications.rs`, alle Fixture-/Konstruktorstellen außer `windows.rs`, `src/core/launcher.rs` | Feld, `windows_terminal_block`, Vorprüfung, Tests | P2, P5, P7 | 1 |
| T3 | `src/ui/zone_editor.rs`, `src/ui/app_picker.rs` | Inspector-Hinweis, Picker-Zeile, kittest | P6, P7 | 1 |
| T4 | `src/core/applications/windows.rs` | Flag in der Discovery, Console Host gelistet, Tests | P3, P4, P7 | 2 |
| T5 | `src/ui/dashboard/snapshots.rs` | neuer Snapshot-Zustand, rendern, ansehen | P7 | 2 |
| T6 | Doku (du) | Handbücher, Changelogs, README, PRD §4.8, VALIDATION | S5 | 3 |
