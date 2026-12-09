//! Displays and Settings pages.
#![allow(dead_code)] // design-v1: wired in T12

use super::{
    actions::Action,
    icons::Icon,
    theme::{self, tokens, Appearance, Palette, Role},
};
use crate::{core::monitor::Monitor, os::Backend};
use eframe::egui::{self, Align, Layout, Ui, UiBuilder};

pub struct DisplaysModel<'a> {
    pub backend: Backend,
    pub monitors: &'a [Monitor],
    pub display_error: Option<&'a str>,
    pub identifying: bool,
}

pub struct SettingsModel<'a> {
    pub appearance: Appearance,
    pub snap: bool,
    pub autostart: bool,
    pub layouts_path: &'a std::path::Path,
    pub version: &'a str,
    pub reduced_motion: bool,
}

const MARGIN: f32 = 24.0;
const SNAP_TOOLTIP: &str =
    "Dock to monitor edges, halves, thirds, quarters and neighbouring zones without overlap";
const AUTOSTART_TOOLTIP: &str = "Start the tray, and with it the hotkeys, when you log in";

/// Page body: `bg_base` over the whole area, 24 px margin, vertical scrolling.
fn page(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui, &Palette)) {
    let p = theme::palette(ui.ctx());
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, p.bg_base);
    let mut body = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(MARGIN))
            .layout(Layout::top_down(Align::Min)),
    );
    body.spacing_mut().item_spacing.y = 8.0;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(&mut body, |ui| {
            ui.label(theme::text(Role::Heading, title).color(p.text_primary));
            ui.add_space(8.0);
            add_contents(ui, &p);
        });
}

/// Section heading with 12 px above and 6 px below, like the inspector fields.
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(12.0);
    theme::label(ui, title);
    ui.add_space(-2.0);
}

fn mono(p: &Palette, text: impl Into<String>) -> egui::RichText {
    theme::text(Role::Mono, text).color(p.text_primary)
}

/// Displays page. Returns `Identify` and `RefreshDisplays`.
pub fn displays(ui: &mut Ui, model: &DisplaysModel) -> Vec<Action> {
    let mut actions = Vec::new();
    page(ui, "Displays", |ui, p| {
        section(ui, "Session");
        ui.label(theme::text(Role::Body, model.backend.label()).color(p.text_primary));
        let connected = model.display_error.is_none() && model.backend.supported();
        let (title, detail) = model.backend.setup_step(connected);
        ui.label(theme::text(Role::Strong, title).color(p.text_primary));
        ui.label(theme::text(Role::Body, detail).color(p.text_muted));
        if let Some(pill) = model.backend.bridge_pill() {
            ui.horizontal(|ui| {
                theme::status_dot(ui, p.status_ok);
                ui.label(theme::text(Role::Body, pill).color(p.text_muted));
            });
        }
        if let Some(error) = model.display_error {
            ui.horizontal_wrapped(|ui| {
                Icon::Error.ui(ui, tokens::ICON, p.status_error);
                ui.label(theme::text(Role::Body, error).color(p.text_danger));
            });
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let enabled = !model.monitors.is_empty() || model.identifying;
            if theme::secondary_button(ui, Some(Icon::Identify), "Identify displays", enabled)
                .clicked()
            {
                actions.push(Action::Identify);
            }
            if theme::secondary_button(ui, Some(Icon::Refresh), "Refresh displays", true).clicked()
            {
                actions.push(Action::RefreshDisplays);
            }
        });
        ui.add_space(12.0);
        if model.monitors.is_empty() {
            ui.label(
                theme::text(
                    Role::Body,
                    "No displays available. Check the event log, then Refresh displays.",
                )
                .color(p.text_muted),
            );
        } else {
            egui::Grid::new("displays-table")
                .num_columns(6)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    for head in ["#", "Name", "Resolution", "Scale", "Work area", "Position"] {
                        theme::label(ui, head);
                    }
                    ui.end_row();
                    for (index, monitor) in model.monitors.iter().enumerate() {
                        let area = monitor.usable();
                        for cell in table_row(index, monitor, &area) {
                            ui.label(mono(p, cell));
                        }
                        ui.end_row();
                    }
                });
        }
        ui.add_space(8.0);
        ui.label(theme::text(Role::Body, model.backend.reserved_area_hint()).color(p.text_muted));
    });
    actions
}

/// The six cells of a display row: number, name, resolution, scale, work area, position.
pub fn table_row(
    index: usize,
    monitor: &Monitor,
    area: &crate::core::monitor::Area,
) -> [String; 6] {
    [
        (index + 1).to_string(),
        monitor.name.clone(),
        format!("{} × {}", monitor.width, monitor.height),
        format!("{:.0} %", monitor.scale * 100.0),
        format!("{} × {}", area.width, area.height),
        format!("{}, {}", monitor.x, monitor.y),
    ]
}

/// Settings page. Returns `SetAppearance`, `ToggleSnap` and `ToggleAutostart`.
pub fn settings(ui: &mut Ui, model: &SettingsModel) -> Vec<Action> {
    let mut actions = Vec::new();
    page(ui, "Settings", |ui, p| {
        section(ui, "Appearance");
        ui.horizontal(|ui| {
            for (appearance, label) in [
                (Appearance::System, "System"),
                (Appearance::Dark, "Dark"),
                (Appearance::Light, "Light"),
            ] {
                let selected = model.appearance == appearance;
                if theme::toolbar_button(ui, None, label, selected, true).clicked() {
                    actions.push(Action::SetAppearance(appearance));
                }
            }
        });
        section(ui, "Behaviour");
        let mut snap = model.snap;
        if ui
            .checkbox(&mut snap, "Snap to edges")
            .on_hover_text(SNAP_TOOLTIP)
            .changed()
        {
            actions.push(Action::ToggleSnap);
        }
        let mut autostart = model.autostart;
        if ui
            .checkbox(&mut autostart, "Start at login")
            .on_hover_text(AUTOSTART_TOOLTIP)
            .changed()
        {
            actions.push(Action::ToggleAutostart);
        }
        section(ui, "Files");
        ui.label(theme::text(Role::Body, "Layouts file").color(p.text_muted));
        ui.label(mono(p, model.layouts_path.display().to_string()));
        ui.add_space(4.0);
        ui.label(theme::text(Role::Body, "Version").color(p.text_muted));
        ui.label(mono(p, model.version));
        section(ui, "Motion");
        let state = if model.reduced_motion { "on" } else { "off" };
        ui.label(
            theme::text(Role::Body, format!("Reduced motion: {state} (system)"))
                .color(p.text_primary),
        );
    });
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::monitor::Area;
    use eframe::egui::Vec2;
    use egui_kittest::{kittest::Queryable, Harness};
    use std::path::PathBuf;

    fn monitor() -> Monitor {
        Monitor {
            name: "DP-2".into(),
            x: 1920,
            y: 0,
            width: 1920,
            height: 1200,
            scale: 1.25,
            work_area: Some(Area {
                x: 1920,
                y: 0,
                width: 1920,
                height: 1160,
            }),
        }
    }

    fn harness<'a, S: 'a>(state: S, mut ui: impl FnMut(&mut Ui, &mut S) + 'a) -> Harness<'a, S> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(Vec2::new(900.0, 600.0))
            .build_state(
                move |ctx, state: &mut S| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |view| ui(view, state));
                },
                state,
            );
        harness.run_steps(3);
        harness
    }

    #[test]
    fn display_table_cells() {
        let m = monitor();
        assert_eq!(
            table_row(1, &m, &m.usable()),
            [
                "2",
                "DP-2",
                "1920 × 1200",
                "125 %",
                "1920 × 1160",
                "1920, 0"
            ]
        );
    }

    #[test]
    fn displays_page_shows_texts_and_buttons() {
        let monitors = vec![monitor()];
        let mut h = harness(Vec::<Action>::new(), move |ui, actions| {
            let model = DisplaysModel {
                backend: Backend::detect(),
                monitors: &monitors,
                display_error: Some("Could not list displays: boom"),
                identifying: false,
            };
            actions.extend(displays(ui, &model));
        });
        h.get_by_label("Could not list displays: boom");
        h.get_by_label("1920 × 1200");
        h.get_by_label("125 %");
        h.get_by_label("Identify displays").click();
        h.run_steps(2);
        h.get_by_label("Refresh displays").click();
        h.run_steps(2);
        assert_eq!(*h.state(), vec![Action::Identify, Action::RefreshDisplays]);
    }

    #[test]
    fn displays_page_without_displays() {
        let h = harness((), |ui, _| {
            let model = DisplaysModel {
                backend: Backend::detect(),
                monitors: &[],
                display_error: None,
                identifying: false,
            };
            displays(ui, &model);
        });
        h.get_by_label("No displays available. Check the event log, then Refresh displays.");
    }

    fn settings_model(path: &PathBuf) -> SettingsModel<'_> {
        SettingsModel {
            appearance: Appearance::Dark,
            snap: true,
            autostart: false,
            layouts_path: path,
            version: "herdctrl 0.2.0",
            reduced_motion: true,
        }
    }

    #[test]
    fn settings_page_actions() {
        let path = PathBuf::from("/home/u/.config/herdctrl/layouts.json");
        let mut h = harness(Vec::<Action>::new(), move |ui, actions| {
            actions.extend(settings(ui, &settings_model(&path)));
        });
        h.get_by_label("Reduced motion: on (system)");
        h.get_by_label("herdctrl 0.2.0");
        h.get_by_label("Light").click();
        h.run_steps(2);
        h.get_by_label("Snap to edges").click();
        h.run_steps(2);
        h.get_by_label("Start at login").click();
        h.run_steps(2);
        assert_eq!(
            *h.state(),
            vec![
                Action::SetAppearance(Appearance::Light),
                Action::ToggleSnap,
                Action::ToggleAutostart
            ]
        );
    }
}
