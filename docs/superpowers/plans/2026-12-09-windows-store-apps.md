# Plan: Store-Apps unter Windows

Spec: `docs/superpowers/specs/2026-12-09-windows-store-apps-design.md`. Die Validierung legt Signaturen und Wellen bindend fest.

| Task | Dateien (exklusiv) | Inhalt | Pflichtpunkte | Welle |
|---|---|---|---|---|
| T1 | `src/core/applications.rs`; Fixture-Stellen in `src/core/applications/linux.rs` (Tests), `src/core/applications/windows.rs` (Tests), `src/ui/app_picker.rs` (Tests), `src/ui/dashboard/snapshots.rs`, `src/core/launcher.rs` (nur Fixtures) | `Start`, Feld `start`, `command_for` ohne Panic | P1, P10 | 1 |
| T2 | `src/os/windows/process.rs`, `src/os/process.rs`, `Cargo.toml` | `activate`, `Identity.aumid` | P4, P6 (Identität), P8, P10 | 1 |
| T3 | `src/core/applications/windows/apps_folder.rs` (neu), `src/core/applications/windows.rs` (nur `discover`/`mod`) | Enumeration, Merge | P2, P3, P9 (Messung als `#[ignore]`-Test mit Ausgabe), P10 | 2 |
| T4 | `src/core/launcher.rs` (Logik), `src/core/launcher/matching.rs` | Aktivierungszweig, AUMID im Matcher, Texte | P5, P6, P10 | 2 |
| T5 | `src/ui/zone_editor.rs` | „Windows app“ | P7 | 2 |
| T6 | `scripts/check-windows.ps1`, `.claude/skills/run-app/SKILL.md` | `-StoreProbe` (nicht ausführen) | S5 | 3 |
| T7 | Doku (du) | PRD, Handbücher, Changelogs, README, VALIDATION | S6 | 4 |
