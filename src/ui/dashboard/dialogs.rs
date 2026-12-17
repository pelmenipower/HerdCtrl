//! Modal dialogs: delete workspace, delete zone, close with unsaved changes, application picker.
use super::*;
use crate::ui::theme::{tokens, Role};
use eframe::egui::{Margin, Stroke};
use std::collections::HashSet;

/// Modal with the panel look: raised surface, strong border, no shadow.
fn modal(id: &'static str, p: &theme::Palette) -> egui::Modal {
    egui::Modal::new(egui::Id::new(id)).frame(
        Frame::NONE
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border_strong))
            .inner_margin(Margin::same(24))
            .corner_radius(tokens::RADIUS_PANEL),
    )
}

impl Dashboard {
    pub(super) fn show_delete_workspace_dialog(&mut self, ctx: &egui::Context) {
        let Some(index) = self.confirm_delete else {
            return;
        };
        let Some(name) = self.config.views.get(index).map(|view| view.name.clone()) else {
            self.confirm_delete = None;
            return;
        };
        let p = theme::palette(ctx);
        let mut confirmed = false;
        let mut cancelled = false;
        let response = modal("delete-workspace-dialog", &p).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(
                theme::text(Role::Title, format!("Delete workspace “{name}”?"))
                    .color(p.text_primary),
            );
            ui.label(
                theme::text(
                    Role::Body,
                    "Its zones and hotkey are removed when you save.",
                )
                .color(p.text_muted),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                confirmed = theme::danger_button(ui, "Delete workspace", true).clicked();
                cancelled = theme::secondary_button(ui, None, "Cancel", true).clicked();
            });
        });
        if confirmed {
            self.confirm_delete = None;
            self.delete_view(index);
        } else if cancelled || response.should_close() {
            self.confirm_delete = None;
        }
    }

    pub(super) fn show_delete_zone_dialog(&mut self, ctx: &egui::Context) {
        let Some((view, index)) = self.confirm_delete_zone else {
            return;
        };
        let p = theme::palette(ctx);
        let mut confirmed = false;
        let mut cancelled = false;
        let response = modal("delete-zone-dialog", &p).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(
                theme::text(Role::Title, format!("Delete zone {}?", index + 1))
                    .color(p.text_primary),
            );
            ui.label(
                theme::text(
                    Role::Body,
                    "The zone is removed when you save. Its application keeps running.",
                )
                .color(p.text_muted),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                confirmed = theme::danger_button(ui, "Delete zone", true).clicked();
                cancelled = theme::secondary_button(ui, None, "Cancel", true).clicked();
            });
        });
        if confirmed {
            self.confirm_delete_zone = None;
            self.delete_zone(view, index);
        } else if cancelled || response.should_close() {
            self.confirm_delete_zone = None;
        }
    }

    pub(super) fn show_close_dialog(&mut self, ctx: &egui::Context) {
        if !self.close_dialog {
            return;
        }
        let p = theme::palette(ctx);
        let mut keep = false;
        let response = modal("close-dialog", &p).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.label(
                theme::text(Role::Title, "Save your workspaces before closing?")
                    .color(p.text_primary),
            );
            ui.label(
                theme::text(
                    Role::Body,
                    "Hotkeys keep working in the tray after you close this window.",
                )
                .color(p.text_muted),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if theme::secondary_button(ui, None, "Save and close", true).clicked() {
                    self.save();
                    if !self.dirty {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                if theme::secondary_button(ui, None, "Discard", true).clicked() {
                    self.dirty = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                keep = theme::ghost_button(ui, None, "Keep editing").clicked();
            });
        });
        if keep || response.should_close() {
            self.close_dialog = false;
        }
    }

    pub(super) fn show_app_picker(&mut self, ctx: &egui::Context) {
        let Some(picker) = &mut self.app_picker else {
            return;
        };
        let used: Vec<String> = self
            .config
            .views
            .iter()
            .flat_map(|view| &view.zones)
            .filter_map(|zone| zone.application.as_ref().map(|app| app.id.clone()))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let choice = picker.show(
            ctx,
            &self.applications,
            self.applications_loading,
            &used,
            &self.icon_textures,
        );
        if let Some(application) = choice.selected {
            let is_terminal = self
                .applications
                .iter()
                .any(|app| app.application.id == application.id && app.is_terminal);
            if let Some(zone) = self
                .config
                .views
                .get_mut(picker.view)
                .and_then(|view| view.zones.get_mut(picker.zone))
            {
                if is_terminal && zone.application.is_none() && !zone.command.trim().is_empty() {
                    zone.terminal_command = zone.command.clone();
                } else if !is_terminal {
                    zone.terminal_command.clear();
                }
                zone.application = Some(application);
                zone.command.clear();
                zone.run_in_terminal = false;
                self.dirty = true;
            }
        }
        if choice.custom && picker.view == self.selected_view {
            self.selected_zone = Some(picker.zone);
            self.open_advanced = true;
        }
        if choice.close {
            self.app_picker = None;
        }
        if choice.refresh {
            self.refresh_applications(ctx);
        }
    }
}
