//! The zone's properties inside the inspector.
use super::app_tile::{app_tile, Fallback};
use super::icons::Icon;
use super::theme::{self, tokens, Role};
use crate::core::{
    applications::{InstalledApp, Start},
    config::Zone,
    monitor::Monitor,
};
use eframe::egui::{self, Align, Frame, Layout, Margin, Stroke, Vec2};
use std::collections::HashMap;

/// What the zone editor asks the dashboard to do besides editing the zone in place.
#[derive(Default)]
pub struct Outcome {
    pub changed: bool,
    pub delete: bool,
    pub choose_application: bool,
    pub close: bool,
}

/// Everything the editor shows and edits for one zone. `view` and `index` only scope widget ids.
pub struct EditorModel<'a> {
    pub view: usize,
    pub index: usize,
    pub zone: &'a mut Zone,
    pub monitors: &'a [Monitor],
    pub applications: &'a [InstalledApp],
    pub applications_loading: bool,
    /// Expands the advanced section once, e.g. after "Custom command…".
    pub open_advanced: bool,
    /// Focuses the display chooser once ("Reassign").
    pub focus_display: bool,
    /// The inspector is an overlay: show the close button.
    pub overlay: bool,
    /// Icon textures by application id.
    pub icons: &'a HashMap<String, egui::TextureHandle>,
}

/// Shown under the application when its window would open in Windows Terminal.
const WINDOWS_TERMINAL_HINT: &str = "Opens in Windows Terminal, which HerdCtrl cannot place. Choose Console Host, or set Terminal to Windows Console Host under For developers in Windows Settings.";

/// Shows the properties of the zone in `model`.
pub fn edit(ui: &mut egui::Ui, model: EditorModel) -> Outcome {
    let EditorModel {
        view,
        index,
        zone,
        monitors,
        applications,
        applications_loading,
        open_advanced,
        focus_display,
        overlay,
        icons,
    } = model;
    let p = theme::palette(ui.ctx());
    let mut outcome = Outcome::default();
    let installed = zone.application.as_ref().and_then(|selected| {
        applications
            .iter()
            .find(|app| app.application.id == selected.id)
    });
    let is_terminal = installed.is_some_and(|app| app.is_terminal);
    let opens_in_windows_terminal = installed.is_some_and(|app| app.opens_in_windows_terminal);
    let is_packaged = installed.is_some_and(|app| matches!(app.start, Start::Activate(_)));
    let missing = zone.application.is_some() && installed.is_none() && !applications_loading;
    ui.spacing_mut().item_spacing.y = tokens::SPACE[2];

    ui.horizontal(|ui| {
        ui.label(theme::text(Role::Title, format!("Zone {}", index + 1)).color(p.text_primary));
        if overlay {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                outcome.close = theme::icon_button(ui, Icon::Close, "Close").clicked();
            });
        }
    });
    ui.add_space(tokens::SPACE[3]);

    theme::label(ui, "Name");
    outcome.changed |= theme::text_field(ui, &mut zone.name, "", false).changed();
    ui.add_space(tokens::SPACE[3]);

    theme::label(ui, "Application");
    let edge = if missing {
        p.status_error
    } else {
        p.border_subtle
    };
    Frame::NONE
        .fill(p.bg_raised)
        .stroke(Stroke::new(1.0_f32, edge))
        .corner_radius(tokens::RADIUS_PANEL)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(34.0), egui::Sense::hover());
                app_tile(
                    ui.painter(),
                    tile,
                    installed.and_then(|app| icons.get(&app.application.id)),
                    Fallback::of(
                        zone.application.as_ref().map(|app| app.name.as_str()),
                        is_terminal,
                    ),
                );
                let text_width = (ui.available_width() - 76.0).max(40.0);
                ui.allocate_ui(Vec2::new(text_width, 36.0), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.vertical(|ui| {
                        let (name, meta, meta_role) = match &zone.application {
                            Some(app) if missing => {
                                (app.name.as_str(), app.id.as_str(), Role::Mono)
                            }
                            Some(app) => (
                                app.name.as_str(),
                                installed
                                    .map(|app| app.description.as_str())
                                    .filter(|text| !text.is_empty())
                                    .unwrap_or(if is_terminal {
                                        "Terminal"
                                    } else if is_packaged {
                                        "Windows app"
                                    } else {
                                        "Desktop app"
                                    }),
                                Role::Body,
                            ),
                            None if zone.command.trim().is_empty() => {
                                ("No application", "Choose what opens here", Role::Body)
                            }
                            None => ("Custom command", "Set under Advanced", Role::Body),
                        };
                        ui.add(
                            egui::Label::new(theme::text(Role::Strong, name).color(p.text_primary))
                                .truncate(),
                        );
                        ui.add(
                            egui::Label::new(theme::text(meta_role, meta).color(p.text_muted))
                                .truncate(),
                        );
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clicked = if zone.application.is_some() {
                        theme::ghost_button(ui, None, "Change").clicked()
                    } else {
                        theme::secondary_button(ui, None, "Choose…", true).clicked()
                    };
                    outcome.choose_application |= clicked;
                });
            });
            if missing {
                ui.label(theme::text(Role::Body, "Not installed").color(p.text_danger));
            }
            if opens_in_windows_terminal {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = tokens::SPACE[3];
                    Icon::Warning.ui(ui, 14.0, p.text_muted);
                    ui.add(
                        egui::Label::new(
                            theme::text(Role::Body, WINDOWS_TERMINAL_HINT).color(p.text_muted),
                        )
                        .wrap(),
                    );
                });
            }
        });
    ui.add_space(tokens::SPACE[3]);

    if is_terminal {
        theme::label(ui, "Program in terminal");
        outcome.changed |= theme::text_field(
            ui,
            &mut zone.terminal_command,
            "Optional, e.g. herdr or htop",
            true,
        )
        .changed();
        ui.label(
            theme::text(
                Role::Body,
                "Reuses a terminal already running this program.",
            )
            .color(p.text_muted),
        );
        ui.add_space(tokens::SPACE[3]);
    }

    theme::label(ui, "Display");
    let current = monitors
        .iter()
        .enumerate()
        .find(|(_, monitor)| monitor.name == zone.monitor);
    let combo = egui::ComboBox::from_id_salt((view, index, "monitor"))
        .width(ui.available_width())
        .selected_text(
            current
                .map(|(number, monitor)| monitor_label(number, monitor))
                .unwrap_or_else(|| format!("Disconnected · {}", zone.monitor)),
        )
        .show_ui(ui, |ui| {
            for (number, monitor) in monitors.iter().enumerate() {
                outcome.changed |= ui
                    .selectable_value(
                        &mut zone.monitor,
                        monitor.name.clone(),
                        monitor_label(number, monitor),
                    )
                    .changed();
            }
        });
    if focus_display {
        combo.response.request_focus();
    }
    ui.add_space(tokens::SPACE[3]);

    theme::label(ui, "Geometry · % of work area");
    let bounds = &mut zone.bounds;
    let percent =
        |value: f64, _: std::ops::RangeInclusive<usize>| format!("{:.0} %", value * 100.0);
    let parse = |text: &str| {
        text.trim()
            .trim_end_matches('%')
            .trim()
            .parse::<f64>()
            .ok()
            .map(|value| value / 100.0)
    };
    let current_bounds = *bounds;
    let bounds_now = current_bounds;
    let mut fields: Vec<(&str, &mut f32, std::ops::RangeInclusive<f32>)> = vec![
        ("X", &mut bounds.x, 0.0..=1.0 - bounds_now.width),
        ("Y", &mut bounds.y, 0.0..=1.0 - bounds_now.height),
        ("W", &mut bounds.width, 0.01..=1.0 - bounds_now.x),
        ("H", &mut bounds.height, 0.01..=1.0 - bounds_now.y),
    ];
    // Two rows of two: X Y, then W H.
    for _ in 0..2 {
        let row: Vec<_> = fields.drain(..2).collect();
        ui.columns(2, |columns| {
            for (column, (label, value, range)) in columns.iter_mut().zip(row) {
                column.label(theme::text(Role::Caption, label).color(p.text_muted));
                outcome.changed |= theme::number_field(
                    column,
                    egui::DragValue::new(value)
                        .range(range)
                        .speed(0.005)
                        .custom_formatter(percent)
                        .custom_parser(parse),
                )
                .changed();
            }
        });
    }
    if let Some((_, monitor)) = current {
        let (x, y, width, height) = zone.bounds.pixels(monitor);
        ui.label(
            theme::text(Role::Mono, format!("{x}, {y} · {width} × {height} px"))
                .color(p.text_muted),
        );
    }
    ui.add_space(tokens::SPACE[3]);

    ui.horizontal(|ui| {
        theme::label(ui, "Delay");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            outcome.changed |= theme::number_field(
                ui,
                egui::DragValue::new(&mut zone.delay_ms)
                    .range(0..=60_000)
                    .suffix(" ms"),
            )
            .changed();
        });
    });

    let mut advanced =
        egui::CollapsingHeader::new(theme::text(Role::Body, "Advanced").color(p.text_muted))
            .id_salt((view, index, "advanced"));
    if open_advanced {
        advanced = advanced.open(Some(true));
    }
    advanced.show(ui, |ui| {
        ui.label(theme::text(Role::Body, "Custom command").color(p.text_muted));
        let response = theme::text_field(
            ui,
            &mut zone.command,
            "Replaces the selected application",
            true,
        );
        if open_advanced {
            response.request_focus();
        }
        if response.changed() {
            if zone.application.is_some() {
                zone.run_in_terminal = is_terminal;
            }
            zone.application = None;
            zone.terminal_command.clear();
            outcome.changed = true;
        }
        if zone.application.is_none() {
            outcome.changed |= ui
                .checkbox(&mut zone.run_in_terminal, "Run in terminal")
                .changed();
        }
    });

    ui.add_space(tokens::SPACE[4]);
    outcome.delete = theme::danger_button(ui, "Delete zone…", true).clicked();
    outcome
}

fn monitor_label(number: usize, monitor: &Monitor) -> String {
    format!(
        "Display {} · {} · {} × {}",
        number + 1,
        monitor.name,
        monitor.width,
        monitor.height
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::Application;
    use egui_kittest::{kittest::Queryable, Harness};
    use std::path::PathBuf;

    struct Fixture {
        zone: Zone,
        monitors: Vec<Monitor>,
        applications: Vec<InstalledApp>,
        loading: bool,
        overlay: bool,
        icons: HashMap<String, egui::TextureHandle>,
        outcome: Outcome,
    }

    fn zone(application: Option<(&str, &str)>) -> Zone {
        serde_json::from_value(serde_json::json!({
            "name": "Editor", "monitor": "DP-1",
            "application": application.map(|(id, name)| serde_json::json!({"id": id, "name": name})),
            "delay_ms": 250,
            "bounds": {"x": 0.0, "y": 0.0, "width": 0.5, "height": 1.0}
        }))
        .unwrap()
    }

    fn monitor() -> Monitor {
        serde_json::from_value(serde_json::json!({
            "name": "DP-1", "x": 0, "y": 0, "width": 1920, "height": 1200,
            "scale": 1.0
        }))
        .unwrap()
    }

    fn installed(id: &str, terminal: bool) -> InstalledApp {
        InstalledApp {
            application: Application {
                id: id.into(),
                name: id.into(),
            },
            description: "A text editor".into(),
            argv: Vec::new(),
            directory: None,
            desktop_file: PathBuf::new(),
            is_terminal: terminal,
            terminal_exec: None,
            new_window_argv: None,
            start: Start::Spawn,
            icon: None,
            opens_in_windows_terminal: false,
        }
    }

    fn harness<'a>(fixture: Fixture) -> Harness<'a, Fixture> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(egui::vec2(300.0, 700.0))
            .build_state(
                move |ctx, f: &mut Fixture| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let outcome = edit(
                            ui,
                            EditorModel {
                                view: 0,
                                index: 1,
                                zone: &mut f.zone,
                                monitors: &f.monitors,
                                applications: &f.applications,
                                applications_loading: f.loading,
                                open_advanced: false,
                                focus_display: false,
                                overlay: f.overlay,
                                icons: &f.icons,
                            },
                        );
                        f.outcome.changed |= outcome.changed;
                        f.outcome.close |= outcome.close;
                        f.outcome.delete |= outcome.delete;
                        f.outcome.choose_application |= outcome.choose_application;
                    });
                },
                fixture,
            );
        harness.run_steps(3);
        harness
    }

    fn fixture(application: Option<(&str, &str)>, apps: Vec<InstalledApp>) -> Fixture {
        Fixture {
            zone: zone(application),
            monitors: vec![monitor()],
            applications: apps,
            loading: false,
            overlay: false,
            icons: HashMap::new(),
            outcome: Outcome::default(),
        }
    }

    #[test]
    fn shows_title_fields_and_pixel_row() {
        let harness = harness(fixture(
            Some(("code", "Code")),
            vec![installed("code", false)],
        ));
        assert!(harness.query_by_label("Zone 2").is_some());
        for label in [
            "NAME",
            "APPLICATION",
            "DISPLAY",
            "GEOMETRY · % OF WORK AREA",
            "DELAY",
        ] {
            assert!(harness.query_by_label(label).is_some(), "{label}");
        }
        assert!(harness.query_by_label("Change").is_some());
        assert!(harness.query_by_label("A text editor").is_some());
        assert!(harness.query_by_label("0, 0 · 960 × 1200 px").is_some());
        assert!(harness.query_by_label("Delete zone…").is_some());
        assert!(harness.query_by_label("Close").is_none());
    }

    #[test]
    fn geometry_is_a_two_by_two_grid_inside_the_panel() {
        let harness = harness(fixture(None, Vec::new()));
        let boxes: Vec<_> = harness
            .get_all_by_role(egui::accesskit::Role::SpinButton)
            .take(4)
            .map(|n| n.bounding_box().unwrap())
            .collect();
        assert_eq!(boxes.len(), 4);
        for b in &boxes {
            assert!(b.x0 >= 0.0 && b.x1 <= 300.0, "{b:?}");
        }
        assert!(boxes[0].x1 <= boxes[1].x0, "X and Y side by side");
        assert!(boxes[2].x1 <= boxes[3].x0, "W and H side by side");
        assert_eq!(boxes[0].x0, boxes[2].x0, "columns line up");
        assert!(boxes[2].y0 > boxes[0].y1, "second row below the first");
    }

    #[test]
    fn delay_is_a_millisecond_field() {
        let harness = harness(fixture(None, Vec::new()));
        let delay = harness
            .get_all_by_role(egui::accesskit::Role::SpinButton)
            .last()
            .unwrap();
        assert_eq!(delay.numeric_value(), Some(250.0));
        assert!(
            delay.value().is_some_and(|v| v.ends_with("ms")),
            "{:?}",
            delay.value()
        );
    }

    #[test]
    fn an_app_hosted_by_windows_terminal_shows_the_hint() {
        let mut shell = installed("pwsh", true);
        shell.opens_in_windows_terminal = true;
        let harness = harness(fixture(Some(("pwsh", "pwsh")), vec![shell]));
        assert!(harness.query_by_label(WINDOWS_TERMINAL_HINT).is_some());
        assert!(harness.query_by_label("A text editor").is_some());
        assert!(harness.query_by_label("PROGRAM IN TERMINAL").is_some());
        let harness = super::tests::harness(fixture(
            Some(("term", "term")),
            vec![installed("term", true)],
        ));
        assert!(harness.query_by_label(WINDOWS_TERMINAL_HINT).is_none());
    }

    #[test]
    fn a_missing_application_is_marked_not_installed() {
        let harness = harness(fixture(Some(("gone", "Gone")), Vec::new()));
        assert!(harness.query_by_label("Not installed").is_some());
        assert!(harness.query_by_label("gone").is_some());
    }

    #[test]
    fn nothing_is_missing_while_applications_load() {
        let mut f = fixture(Some(("gone", "Gone")), Vec::new());
        f.loading = true;
        let harness = harness(f);
        assert!(harness.query_by_label("Not installed").is_none());
    }

    #[test]
    fn a_packaged_app_without_description_is_a_windows_app() {
        let mut packaged = installed("Vendor.App_abc!App", false);
        packaged.description = String::new();
        packaged.start = Start::Activate("Vendor.App_abc!App".into());
        let mut plain = installed("code", false);
        plain.description = String::new();
        let harness = harness(fixture(Some(("Vendor.App_abc!App", "App")), vec![packaged]));
        assert!(harness.query_by_label("Windows app").is_some());
        let harness = super::tests::harness(fixture(Some(("code", "Code")), vec![plain]));
        assert!(harness.query_by_label("Desktop app").is_some());
    }

    #[test]
    fn an_installed_terminal_shows_the_program_field() {
        let harness = harness(fixture(
            Some(("term", "Term")),
            vec![installed("term", true)],
        ));
        assert!(harness.query_by_label("PROGRAM IN TERMINAL").is_some());
    }

    #[test]
    fn close_button_exists_only_in_the_overlay_and_reports_close() {
        let mut f = fixture(None, Vec::new());
        f.overlay = true;
        let mut harness = harness(f);
        harness.get_by_label("Close").click();
        harness.run_steps(2);
        assert!(harness.state().outcome.close);
    }

    #[test]
    fn delete_only_reports_the_request() {
        let mut harness = harness(fixture(None, Vec::new()));
        harness.get_by_label("Delete zone…").click();
        harness.run_steps(2);
        assert!(harness.state().outcome.delete);
    }
}
