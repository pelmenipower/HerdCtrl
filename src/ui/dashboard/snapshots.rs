//! Renders the editor's main states to PNG files for visual review against the mockups, and the
//! README gallery in `docs/images`. Opt-in, because both need a GPU adapter:
//! `cargo test --locked render_ui_snapshots -- --ignored` and
//! `cargo test --locked render_docs_screenshots -- --ignored`.
use super::*;
use crate::core::{applications::Start, config::Application, launcher::Outcome, monitor::Area};
use crate::ui::icons::Icon;
use eframe::egui::Margin;
use egui_kittest::Harness;

fn monitor(name: &str, x: i32, y: i32, height: u32, work_area: Option<Area>) -> Monitor {
    Monitor {
        name: name.into(),
        x,
        y,
        width: 1920,
        height,
        scale: 1.0,
        work_area,
    }
}

pub(super) fn monitors() -> Vec<Monitor> {
    vec![
        monitor("DP-2", 0, 0, 1200, None),
        monitor("DP-7", 1920, 0, 1200, None),
        monitor(
            "DP-5",
            0,
            1200,
            1080,
            Some(Area {
                x: 0,
                y: 1230,
                width: 1920,
                height: 991,
            }),
        ),
        monitor("DP-6", 1920, 1200, 1080, None),
    ]
}

fn app(id: &str, name: &str, description: &str, terminal: bool) -> InstalledApp {
    InstalledApp {
        application: Application {
            id: id.into(),
            name: name.into(),
        },
        description: description.into(),
        argv: vec!["/bin/true".into()],
        directory: None,
        desktop_file: format!("/usr/share/applications/{id}.desktop").into(),
        is_terminal: terminal,
        terminal_exec: terminal.then(|| vec!["--".into()]),
        new_window_argv: None,
        start: Start::Spawn,
        icon: None,
        opens_in_windows_terminal: false,
    }
}

pub(super) fn config() -> Config {
    serde_json::from_value(serde_json::json!({"views": [
        {"name": "Workstation", "hotkey": "Ctrl+Shift+KeyD", "zones": [
            {"name": "Browser main", "monitor": "DP-6", "application": {"id": "zen", "name": "Zen Browser"},
             "bounds": {"x": 0.0, "y": 0.0, "width": 1.0, "height": 1.0}},
            {"name": "herdr", "monitor": "DP-5", "application": {"id": "org.gnome.Ptyxis", "name": "Ptyxis"},
             "terminal_command": "herdr", "bounds": {"x": 0.0, "y": 0.0, "width": 0.5, "height": 1.0}},
            {"name": "Shellherd", "monitor": "DP-7", "application": {"id": "shellherd", "name": "Shellherd"},
             "bounds": {"x": 0.0, "y": 0.0, "width": 1.0, "height": 1.0}},
            {"name": "Browser docs", "monitor": "DP-2", "application": {"id": "zen", "name": "Zen Browser"},
             "bounds": {"x": 0.0, "y": 0.0, "width": 1.0, "height": 1.0}},
            {"name": "htop", "monitor": "DP-5", "application": {"id": "org.gnome.Ptyxis", "name": "Ptyxis"},
             "terminal_command": "htop", "bounds": {"x": 0.5, "y": 0.0, "width": 0.5, "height": 1.0}}
        ]},
        {"name": "Writing", "hotkey": "Super+Alt+KeyW", "zones": [
            {"name": "Editor", "monitor": "DP-5", "application": {"id": "org.gnome.TextEditor", "name": "Text Editor"},
             "bounds": {"x": 0.0, "y": 0.0, "width": 0.6, "height": 1.0}}
        ]}
    ]}))
    .unwrap()
}

pub(super) fn report(zone: usize, outcome: Outcome) -> Report {
    Report {
        zone: Some(zone),
        name: format!("Zone {}", zone + 1),
        outcome,
    }
}

/// The editor with sample views, monitors and applications, and no background workers.
pub(super) fn dashboard(path: PathBuf) -> Dashboard {
    let ctx = egui::Context::default();
    let mut dashboard = Dashboard::with_parts(&ctx, config(), path, None);
    dashboard.monitors = monitors();
    dashboard.selected_zone = Some(1);
    dashboard.tray_running = true;
    // Fixed, so images don't depend on this machine's autostart entry.
    dashboard.autostart = true;
    // Fixed times, so images don't depend on the clock.
    dashboard.events = EventLog::default();
    for (time, level, text) in [
        ("12:04:26", Level::Info, "Ready"),
        ("12:04:31", Level::Run, "Launching Workstation · 5 zones"),
        ("12:04:32", Level::Ok, "Browser main placed in 1.2 s"),
        (
            "12:04:34",
            Level::Err,
            "Browser docs: No new Zen Browser window appeared within 5 s.",
        ),
        ("12:04:36", Level::Ok, "3 of 5 placed, 1 failed in 5.0 s"),
    ] {
        dashboard.events.push_at(time, level, text);
    }
    dashboard.applications = vec![
        app("zen", "Zen Browser", "Browse the web", false),
        app(
            "org.gnome.Ptyxis",
            "Ptyxis",
            "Container-oriented terminal",
            true,
        ),
        app("shellherd", "Shellherd", "", false),
        app("org.gnome.Console", "Console", "Terminal emulator", true),
        app(
            "org.gnome.TextEditor",
            "Text Editor",
            "Edit text files",
            false,
        ),
        app(
            "org.gnome.Nautilus",
            "Files",
            "Access and organize files",
            false,
        ),
    ];
    dashboard
}

/// A 1280×800 harness. Fonts set in one frame apply from the next, so the first frame only
/// installs the theme. Motion is reduced, so snapshots and tests see no animation.
pub(super) fn harness<'a>(dashboard: Dashboard, theme: Theme) -> Harness<'a, Dashboard> {
    harness_sized(dashboard, theme, Vec2::new(1280.0, 800.0))
}

pub(super) fn harness_sized<'a>(
    dashboard: Dashboard,
    theme: Theme,
    size: Vec2,
) -> Harness<'a, Dashboard> {
    harness_scaled(dashboard, theme, size, 1.0)
}

/// Like `harness_sized`, drawn at `scale` physical pixels per point.
fn harness_scaled<'a>(
    dashboard: Dashboard,
    theme: Theme,
    size: Vec2,
    scale: f32,
) -> Harness<'a, Dashboard> {
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .build_state(
            move |ctx, dashboard: &mut Dashboard| {
                if installed {
                    dashboard.ui(ctx);
                } else {
                    theme::install(ctx);
                    ctx.set_theme(theme);
                    theme::set_reduced_motion(ctx, true);
                    installed = true;
                }
            },
            dashboard,
        );
    harness.run_steps(2);
    harness
}

fn render(name: &str, theme: Theme, setup: impl FnOnce(&mut Dashboard)) {
    render_to(
        "target/ui-snapshots",
        name,
        theme,
        Vec2::new(1280.0, 800.0),
        setup,
    );
}

fn render_to(
    directory: &str,
    name: &str,
    theme: Theme,
    size: Vec2,
    setup: impl FnOnce(&mut Dashboard),
) {
    render_with(directory, name, theme, size, setup, |_| {});
}

/// `after` runs on the harness once the editor has been laid out, e.g. to move the focus.
fn render_with(
    directory: &str,
    name: &str,
    theme: Theme,
    size: Vec2,
    setup: impl FnOnce(&mut Dashboard),
    after: impl FnOnce(&mut Harness<'_, Dashboard>),
) {
    render_scaled(directory, name, theme, size, 1.0, setup, after);
}

fn render_scaled(
    directory: &str,
    name: &str,
    theme: Theme,
    size: Vec2,
    scale: f32,
    setup: impl FnOnce(&mut Dashboard),
    after: impl FnOnce(&mut Harness<'_, Dashboard>),
) {
    let mut dashboard = dashboard(PathBuf::new());
    setup(&mut dashboard);
    let mut harness = harness_scaled(dashboard, theme, size, scale);
    harness.run_steps(2);
    after(&mut harness);
    let image = harness.render().expect("render with a wgpu adapter");
    image.save(png_path(directory, name)).unwrap();
}

fn png_path(directory: &str, name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(directory);
    std::fs::create_dir_all(&directory).unwrap();
    directory.join(format!("{name}.png"))
}

/// Every icon at 16 and 20 px with its file name.
fn render_icons(name: &str, theme: Theme) {
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(Vec2::new(960.0, 560.0))
        .build_state(
            move |ctx, _: &mut ()| {
                if !installed {
                    theme::install(ctx);
                    ctx.set_theme(theme);
                    installed = true;
                    return;
                }
                let p = theme::palette(ctx);
                egui::CentralPanel::default()
                    .frame(Frame::NONE.fill(p.bg_base).inner_margin(Margin::same(16)))
                    .show(ctx, |ui| {
                        egui::Grid::new("icons")
                            .spacing(Vec2::new(24.0, 12.0))
                            .show(ui, |ui| {
                                for (index, icon) in Icon::ALL.iter().enumerate() {
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            icon.ui(ui, 16.0, p.text_primary);
                                            icon.ui(ui, 20.0, p.accent);
                                        });
                                        ui.add(
                                            egui::Label::new(
                                                theme::text(theme::Role::Caption, icon.name())
                                                    .color(p.text_muted),
                                            )
                                            .wrap_mode(egui::TextWrapMode::Extend),
                                        );
                                    });
                                    if index % 8 == 7 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            },
            (),
        );
    harness.run_steps(2);
    let image = harness.render().expect("render with a wgpu adapter");
    image.save(png_path("target/ui-snapshots", name)).unwrap();
}

fn launching(d: &mut Dashboard) {
    let mut run = LaunchRun::new(0, 5, (0..5).collect());
    for zone in 0..2 {
        run.apply(&report(zone, Outcome::Arranged));
    }
    run.apply(&report(2, Outcome::Placing));
    d.run = Some(run);
    d.cancel = Some(Arc::new(AtomicBool::new(false)));
}

fn failed(d: &mut Dashboard) {
    let mut run = LaunchRun::new(0, 5, (0..5).collect());
    for zone in [0, 1, 2] {
        run.apply(&report(zone, Outcome::Arranged));
    }
    run.apply(&report(4, Outcome::Opened));
    run.apply(&report(
        3,
        Outcome::Failed("No new Zen Browser window appeared within 5 s.".into()),
    ));
    d.run = Some(run);
    d.last_launch = Some((
        "12:04:36".into(),
        "4 of 5 placed, 1 failed in 5.0 s".into(),
        false,
    ));
    d.selected_zone = Some(3);
}

fn aborted(d: &mut Dashboard) {
    let mut run = LaunchRun::new(0, 5, (0..5).collect());
    for zone in 0..2 {
        run.apply(&report(zone, Outcome::Arranged));
    }
    run.apply(&report(2, Outcome::Placing));
    run.abort();
    d.last_launch = Some((
        "12:04:33".into(),
        "2 of 5 placed, 3 aborted in 2.1 s".into(),
        false,
    ));
    d.run = Some(run);
}

fn picker(d: &mut Dashboard) {
    d.app_picker = Some(AppPicker::new(0, 1));
}

/// A 48 × 48 test icon: 4 px transparent margin, a 2 px ring at alpha 128, an opaque core in `color`.
fn sample_icon(color: [u8; 4]) -> AppIcon {
    const SIDE: usize = 48;
    let mut rgba = vec![0u8; SIDE * SIDE * 4];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let edge = x.min(y).min(SIDE - 1 - x).min(SIDE - 1 - y);
            let alpha = match edge {
                0..=3 => continue,
                4..=5 => 128,
                _ => 255,
            };
            let at = (y * SIDE + x) * 4;
            rgba[at..at + 3].copy_from_slice(&color[..3]);
            rgba[at + 3] = alpha;
        }
    }
    AppIcon::new(SIDE as u32, SIDE as u32, rgba).unwrap()
}

/// Sends icons for Zen Browser and Ptyxis through a fresh `icons_rx`, so the harness context
/// uploads them in `poll`.
fn with_icons(d: &mut Dashboard) {
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(vec![
        (
            "zen".to_string(),
            sample_icon(crate::ui::theme::tokens::dark::STATUS_OK),
        ),
        (
            "org.gnome.Ptyxis".to_string(),
            sample_icon(crate::ui::theme::tokens::dark::STATUS_ERROR),
        ),
    ])
    .unwrap();
    d.icons_rx = rx;
}

fn icons_picker(d: &mut Dashboard) {
    with_icons(d);
    picker(d);
}

fn icons_inspector(d: &mut Dashboard) {
    with_icons(d);
    d.selected_zone = Some(0);
}

/// Zone 2 uses Windows PowerShell, whose window Windows 11 hands to Windows Terminal.
fn delegation(d: &mut Dashboard) {
    let mut shell = app("windows-powershell", "Windows PowerShell", "", true);
    shell.opens_in_windows_terminal = true;
    d.applications.push(shell);
    d.config.views[0].zones[1].application = Some(Application {
        id: "windows-powershell".into(),
        name: "Windows PowerShell".into(),
    });
}

fn delegation_picker(d: &mut Dashboard) {
    delegation(d);
    picker(d);
}

fn recording(d: &mut Dashboard) {
    d.hotkey_recorder = Recorder::recording();
    d.dirty = true;
}

fn update_available(d: &mut Dashboard) {
    d.update = Some(crate::core::update::Version(0, 2, 0));
}

fn first_run(d: &mut Dashboard) {
    d.config.views.clear();
    d.selected_zone = None;
    d.tray_running = false;
    d.autostart = false;
}

fn empty_workspace(d: &mut Dashboard) {
    d.selected_view = 1;
    d.config.views[1].zones.clear();
    d.selected_zone = None;
}

fn palette_open(d: &mut Dashboard) {
    d.palette = Some(CommandPalette::new());
}

fn log_open(d: &mut Dashboard) {
    d.show_log = true;
}

fn displays(d: &mut Dashboard) {
    d.page = Page::Displays;
}

fn settings(d: &mut Dashboard) {
    d.page = Page::Settings;
}

#[test]
#[ignore = "needs a GPU adapter; writes PNGs to target/ui-snapshots"]
fn render_ui_snapshots() {
    for (suffix, theme) in [("dark", Theme::Dark), ("light", Theme::Light)] {
        render(&format!("edit-{suffix}"), theme, |_| {});
        render(&format!("launching-{suffix}"), theme, launching);
        render(&format!("failed-{suffix}"), theme, failed);
        render_with(
            "target/ui-snapshots",
            &format!("zone-focused-{suffix}"),
            theme,
            Vec2::new(1280.0, 800.0),
            |_| {},
            |harness| {
                use egui_kittest::kittest::Queryable;
                harness
                    .get_all_by_label("Zone 2 · Ptyxis")
                    .next()
                    .unwrap()
                    .focus();
                harness.run_steps(3);
            },
        );
        render(&format!("aborted-{suffix}"), theme, aborted);
        render(&format!("picker-{suffix}"), theme, picker);
        render(&format!("recording-{suffix}"), theme, recording);
        render(&format!("first-run-{suffix}"), theme, first_run);
        render(&format!("update-{suffix}"), theme, update_available);
        render(&format!("empty-workspace-{suffix}"), theme, empty_workspace);
        render(&format!("palette-open-{suffix}"), theme, palette_open);
        render(&format!("log-open-{suffix}"), theme, log_open);
        render(&format!("displays-{suffix}"), theme, displays);
        render(&format!("settings-{suffix}"), theme, settings);
        render_to(
            "target/ui-snapshots",
            &format!("overlay-960-{suffix}"),
            theme,
            Vec2::new(960.0, 600.0),
            |_| {},
        );
        render_icons(&format!("icons-{suffix}"), theme);
        render(&format!("icons-picker-{suffix}"), theme, icons_picker);
        render(&format!("icons-inspector-{suffix}"), theme, icons_inspector);
        render(&format!("delegation-inspector-{suffix}"), theme, delegation);
        render(
            &format!("delegation-picker-{suffix}"),
            theme,
            delegation_picker,
        );
    }
}

/// Regenerates the README and manual gallery at 2× (2560 × 1600 pixels), so the images stay
/// sharp on high-density screens. Review every image before committing it.
#[test]
#[ignore = "needs a GPU adapter; overwrites the PNGs in docs/images"]
fn render_docs_screenshots() {
    let docs = |name: &str, theme: Theme, setup: fn(&mut Dashboard)| {
        render_scaled(
            "docs/images",
            name,
            theme,
            Vec2::new(1280.0, 800.0),
            2.0,
            setup,
            |_| {},
        );
    };
    docs("screenshot-editor", Theme::Dark, |_| {});
    docs("screenshot-editor-light", Theme::Light, |_| {});
    docs("screenshot-launching", Theme::Dark, launching);
    docs("screenshot-launch-failed", Theme::Light, failed);
    docs("screenshot-app-picker", Theme::Dark, picker);
    docs("screenshot-command-palette", Theme::Dark, palette_open);
    docs("screenshot-displays", Theme::Dark, displays);
    docs("screenshot-hotkey", Theme::Dark, recording);
    docs("screenshot-first-run", Theme::Light, first_run);
}
