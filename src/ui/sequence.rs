//! Launch sequence table with drag reordering.
#![allow(dead_code)] // design-v1: wired in T12

use super::icons::Icon;
use super::launch_run::ZoneState;
use super::theme::{self, Role};
use crate::core::{config::Zone, monitor::Monitor};
use eframe::egui::{self, Align2, Rect, Sense, Stroke, Vec2};

const ROW: f32 = 32.0;
const HEADER: f32 = 40.0;
const PAD: f32 = 8.0;
const NUMBER_X: f32 = 28.0;
const APP_X: f32 = 64.0;
const DISPLAY_W: f32 = 120.0;
const DELAY_W: f32 = 72.0;
const STATUS_W: f32 = 90.0;

#[derive(Clone)]
struct ZoneDrag {
    view: usize,
    source: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequenceOutput {
    pub changed: bool,
    /// A zone whose deletion was requested (Delete on the focused row); the caller confirms.
    pub delete: Option<usize>,
}

/// Reorder only the list; geometry and application assignments travel with the zone.
fn reorder(zones: &mut Vec<Zone>, selected: &mut Option<usize>, from: usize, slot: usize) -> bool {
    if from >= zones.len() || slot > zones.len() {
        return false;
    }
    let to = slot - usize::from(slot > from);
    if from == to {
        return false;
    }
    let zone = zones.remove(from);
    zones.insert(to, zone);
    if let Some(index) = selected {
        *index = if *index == from {
            to
        } else if from < *index && *index <= to {
            *index - 1
        } else if to <= *index && *index < from {
            *index + 1
        } else {
            *index
        };
    }
    true
}

/// Application cell: name, optional terminal program, and whether anything is set.
fn application_label(zone: &Zone) -> (String, Option<String>, bool) {
    let command = zone.terminal_command.trim();
    match (&zone.application, command.is_empty()) {
        (Some(app), true) => (app.name.clone(), None, true),
        (Some(app), false) => (app.name.clone(), Some(command.to_string()), true),
        (None, false) => ("Custom command".into(), None, true),
        (None, true) => ("Choose an app".into(), None, false),
    }
}

/// "2 · DP-5" for a connected display, `None` for one that is not connected.
fn display_label(zone: &Zone, monitors: &[Monitor]) -> Option<String> {
    monitors
        .iter()
        .position(|monitor| monitor.name == zone.monitor)
        .map(|index| format!("{} · {}", index + 1, zone.monitor))
}

pub fn show(
    ui: &mut egui::Ui,
    view: usize,
    zones: &mut Vec<Zone>,
    selected: &mut Option<usize>,
    states: &[Option<ZoneState>],
    monitors: &[Monitor],
    reorder: bool,
) -> SequenceOutput {
    show_list(ui, view, zones, selected, states, monitors, reorder).0
}

fn show_list(
    ui: &mut egui::Ui,
    view: usize,
    zones: &mut Vec<Zone>,
    selected: &mut Option<usize>,
    states: &[Option<ZoneState>],
    monitors: &[Monitor],
    allow_reorder: bool,
) -> (SequenceOutput, Vec<Rect>) {
    let mut output = SequenceOutput::default();
    if zones.is_empty() {
        return (output, Vec::new());
    }
    let p = theme::palette(ui.ctx());
    let motion = theme::motion(ui.ctx());
    let time = ui.input(|input| input.time);
    let mut rects = Vec::with_capacity(zones.len());
    let list = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let (head, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), HEADER), Sense::hover());
        let status_x = head.right() - PAD - STATUS_W;
        let delay_right = status_x - PAD;
        let display_x = delay_right - DELAY_W - PAD - DISPLAY_W;
        let y = head.bottom() - 12.0;
        let caption = |ui: &egui::Ui, text: &str, x: f32, align: Align2| {
            let galley =
                ui.painter()
                    .layout_no_wrap(text.to_uppercase(), Role::Label.font(), p.text_muted);
            let width = galley.size().x;
            let left = if align == Align2::RIGHT_CENTER {
                x - width
            } else {
                x
            };
            ui.painter().galley(
                egui::pos2(left, y - galley.size().y / 2.0),
                galley,
                p.text_muted,
            );
        };
        caption(ui, "#", head.left() + NUMBER_X + 8.0, Align2::LEFT_CENTER);
        caption(ui, "Application", head.left() + APP_X, Align2::LEFT_CENTER);
        caption(ui, "Display", display_x, Align2::LEFT_CENTER);
        caption(ui, "Delay", delay_right, Align2::RIGHT_CENTER);
        caption(ui, "Status", status_x, Align2::LEFT_CENTER);
        ui.painter().hline(
            head.x_range(),
            head.bottom() - 0.5,
            Stroke::new(1.0_f32, p.border_subtle),
        );
        for (index, zone) in zones.iter().enumerate() {
            let sense = if allow_reorder {
                Sense::click_and_drag()
            } else {
                Sense::click()
            };
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), sense);
            let active = *selected == Some(index);
            if active {
                ui.painter().rect_filled(rect, 0.0, p.accent_soft);
                ui.painter().rect_filled(
                    Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
                    0.0,
                    p.accent,
                );
            } else if response.hovered() {
                ui.painter().rect_filled(rect, 0.0, p.bg_raised);
            }
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() - 0.5,
                Stroke::new(1.0_f32, p.border_subtle),
            );
            if allow_reorder && response.hovered() {
                Icon::DragHandle.paint(
                    ui.painter(),
                    Rect::from_center_size(
                        egui::pos2(rect.left() + PAD + 8.0, rect.center().y),
                        Vec2::splat(theme::tokens::ICON),
                    ),
                    p.text_muted,
                );
            }
            ui.painter().text(
                egui::pos2(rect.left() + NUMBER_X + 12.0, rect.center().y),
                Align2::CENTER_CENTER,
                (index + 1).to_string(),
                Role::Mono.font(),
                if active { p.accent } else { p.text_muted },
            );
            let status_x = rect.right() - PAD - STATUS_W;
            let delay_right = status_x - PAD;
            let display_x = delay_right - DELAY_W - PAD - DISPLAY_W;
            // Application.
            let (name, program, set) = application_label(zone);
            let mut job = egui::text::LayoutJob::default();
            job.append(
                &name,
                0.0,
                egui::TextFormat::simple(
                    Role::Strong.font(),
                    if set { p.text_primary } else { p.text_muted },
                ),
            );
            if let Some(program) = program {
                job.append(
                    &format!(" · {program}"),
                    0.0,
                    egui::TextFormat::simple(Role::Mono.font(), p.text_muted),
                );
            }
            job.wrap = egui::text::TextWrapping::truncate_at_width(
                (display_x - (rect.left() + APP_X) - PAD).max(10.0),
            );
            let galley = ui.fonts(|fonts| fonts.layout_job(job));
            ui.painter().galley(
                egui::pos2(rect.left() + APP_X, rect.center().y - galley.size().y / 2.0),
                galley,
                p.text_primary,
            );
            // Display.
            let mut text_x = display_x;
            let display = match display_label(zone, monitors) {
                Some(label) => (label, p.text_primary),
                None if zone.monitor.is_empty() => ("—".to_string(), p.text_muted),
                None => {
                    let icon = Rect::from_min_size(
                        egui::pos2(text_x, rect.center().y - theme::tokens::ICON / 2.0),
                        Vec2::splat(theme::tokens::ICON),
                    );
                    Icon::Warning.paint(ui.painter(), icon, p.status_run);
                    text_x += theme::tokens::ICON + 4.0;
                    (zone.monitor.clone(), p.text_muted)
                }
            };
            let galley = ui
                .painter()
                .layout_no_wrap(display.0, Role::Mono.font(), display.1);
            ui.painter().galley(
                egui::pos2(text_x, rect.center().y - galley.size().y / 2.0),
                galley,
                display.1,
            );
            // Delay.
            ui.painter().text(
                egui::pos2(delay_right, rect.center().y),
                Align2::RIGHT_CENTER,
                format!("{} ms", zone.delay_ms),
                Role::Mono.font(),
                p.text_primary,
            );
            // Status.
            match states.get(index).and_then(Option::as_ref) {
                None => {
                    ui.painter().text(
                        egui::pos2(status_x, rect.center().y),
                        Align2::LEFT_CENTER,
                        "—",
                        Role::Mono.font(),
                        p.text_muted,
                    );
                }
                Some(state) => {
                    let color = match state {
                        ZoneState::Waiting => p.status_idle,
                        ZoneState::Placing => theme::pulse_fill(&p, time, motion),
                        ZoneState::Placed { .. } => p.status_ok,
                        ZoneState::Failed(_) => p.status_error,
                    };
                    ui.painter().circle_filled(
                        egui::pos2(status_x + 3.5, rect.center().y),
                        3.5,
                        color,
                    );
                    ui.painter().text(
                        egui::pos2(status_x + 15.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        state.word(),
                        Role::Mono.font(),
                        theme::status_text(&p, color),
                    );
                }
            }
            rects.push(rect);
            if response.clicked() {
                *selected = Some(index);
                response.request_focus();
            }
            if response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Delete)) {
                output.delete = Some(index);
            }
            let label = format!("Zone {} · {}", index + 1, application_label(zone).0);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label.clone())
            });
            if allow_reorder {
                response.dnd_set_drag_payload(ZoneDrag {
                    view,
                    source: index,
                });
                response
                    .on_hover_cursor(egui::CursorIcon::Grab)
                    .on_hover_text("Drag to change the launch order");
            }
        }
    });
    if allow_reorder {
        if let Some(payload) = egui::DragAndDrop::payload::<ZoneDrag>(ui.ctx()) {
            if payload.view == view && payload.source < zones.len() {
                if let Some(pointer) = ui.ctx().pointer_interact_pos() {
                    // Use the nearest row, including the gaps between rows.
                    if list.response.rect.expand(8.0).contains(pointer) {
                        let (index, rect) = rects
                            .iter()
                            .enumerate()
                            .min_by(|(_, a), (_, b)| {
                                a.distance_sq_to_pos(pointer)
                                    .total_cmp(&b.distance_sq_to_pos(pointer))
                            })
                            .expect("nonempty zone list");
                        let after = pointer.y > rect.center().y;
                        let slot = index + usize::from(after);
                        let y = if after {
                            rect.bottom() + 1.0
                        } else {
                            rect.top() - 1.0
                        };
                        ui.painter()
                            .hline(rect.x_range(), y, Stroke::new(2.0_f32, p.accent));
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        if ui.input(|input| input.pointer.any_released()) {
                            egui::DragAndDrop::clear_payload(ui.ctx());
                            output.changed = reorder(zones, selected, payload.source, slot);
                        }
                    }
                }
            }
        }
    }
    (output, rects)
}

#[cfg(test)]
mod tests;
