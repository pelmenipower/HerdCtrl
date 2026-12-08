# Plan: Windows-Portierung

Spec: `docs/superpowers/specs/2026-12-08-windows-port-design.md`. Die Inhalte der Tasks stehen in der Recherche `.superpowers/sdd/windows-port-research.md` §3 und §7. Den bindenden Vertrag (Signaturen) liefert die Validierung.

Alle Rust-Befehle laufen mit `RUSTUP_TOOLCHAIN=stable`. Kein Umsetzer committet; jeder schreibt seinen Report nach `.superpowers/sdd/2026-12-08-windows-port/report-<task>.md`.

## Welle 0 (Orchestrator)

- `Cargo.toml`: Abhängigkeiten nach Zielplattform trennen, `windows = "0.58"` mit Features. `Cargo.lock` nur um die neue Kante ergänzen.
- `.gitattributes`.
- PRD §4.8, Kopf, §5, §7 (R12).

## Welle 1 (2 parallel): plattformneutraler Umbau

| Task | Dateien |
|---|---|
| T1 OS-Fassaden | `src/os/mod.rs`, `src/os/linux.rs`, `src/os/gnome.rs`, `src/os/gnome/hotkeys.rs`, `src/os/windows/mod.rs` + leere Stubs `monitors.rs`/`desktop.rs`/`process.rs`, `src/core/launcher.rs`, `src/core/launcher/*`, `src/core/applications.rs`, `src/core/applications/{linux,windows}.rs`, `src/ui/dashboard.rs`, `src/ui/dashboard/*`, `src/ui/hotkey_input.rs`, `src/ui/identify.rs` |
| T2 Tray und Dateien | `src/tray.rs`, `src/tray/{linux,windows}.rs`, `src/os/windows/registry.rs`, `src/main.rs`, `src/cli.rs`, `src/core/config.rs`, `src/core/update.rs`, `src/ui/renderer.rs`, `src/ui/theme.rs` |

Nach der Welle müssen Clippy, Tests und das Release-Build unter Windows grün sein; die Windows-Teile dürfen noch `Err("not implemented on this platform")` liefern. Der Linux-Build wird versucht, wie in Spec Pflichtpunkt 1 beschrieben. Danach ein Commit je Task.

## Welle 2 (8 parallel): Windows-Implementierungen

| Task | Dateien |
|---|---|
| T3 Monitore | `src/os/windows/monitors.rs` |
| T4 Desktop | `src/os/windows/desktop.rs`, `src/os/windows/tests.rs` |
| T5 Prozesse | `src/os/windows/process.rs` |
| T6 App-Picker | `src/core/applications/windows.rs` |
| T7 Tray | `src/tray/windows.rs` |
| T8 Installer | `install.ps1`, `scripts/installer.test.ps1` |
| T9 CI und Check | `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `scripts/check-windows.ps1` |
| T10 Skill | `.claude/skills/run-app/SKILL.md` |

Nach der Welle laufen: die drei Pflichtprüfungen, `cargo test --locked windows_ -- --ignored --test-threads=1`, `scripts/check-windows.ps1` (isoliert, mit Terminal-Messlauf, daraus R13), `scripts/installer.test.ps1` und die Snapshots unter Windows, die anschließend angesehen werden.

## Welle 3 (2 parallel): Doku

| Task | Dateien |
|---|---|
| T11 EN | `docs/manual.md`, `README.md`, `CHANGELOG.en.md` |
| T12 DE | `docs/handbuch.md`, `CHANGELOG.md` |

Danach trägt der Orchestrator die Messwerte in `VALIDATION.md` ein.

## Review, Fix-Welle, Abschluss

Wie im Skill `feature-pipeline`, Schritte 7 bis 9.
