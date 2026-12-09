//! Header: logo, command palette field, tray status, save and launch.
#![allow(dead_code)] // design-v1: wired in T12

use super::{
    actions::Action,
    icons::Icon,
    layout::{self, Edge},
    theme::{self, tokens, Role},
};
use crate::core::update;
use eframe::egui::{
    self, Align, Layout, PopupCloseBehavior, Pos2, Rect, Sense, Ui, UiBuilder, Vec2, WidgetInfo,
    WidgetType,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LaunchState {
    Ready,
    /// Launch is not possible; the reason shows as a tooltip.
    Blocked(&'static str),
    Running {
        done: usize,
        total: usize,
    },
}

pub struct HeaderModel {
    pub tray_running: bool,
    pub dirty: bool,
    pub update: Option<update::Version>,
    pub launch: LaunchState,
}

pub struct HeaderOutput {
    pub actions: Vec<Action>,
    /// Where the command palette field sits; the palette opens below it.
    pub palette_anchor: Rect,
}

const TRAY_TOOLTIP: &str = "Global hotkeys run in the tray. Saving applies changes.";

/// Width of the palette field: 320–480 when the header has room, narrower when the right side
/// (update hint, tray, save, launch) needs it.
pub fn palette_width(total: f32, model: &HeaderModel) -> f32 {
    let mut right = 190.0 + 140.0;
    if !model.tray_running {
        right += 70.0;
    }
    if model.dirty {
        right += 140.0;
    }
    if model.update.is_some() {
        right += 170.0;
    }
    let left = 40.0 + 130.0 + 24.0;
    (total - left - right).clamp(200.0, 480.0)
}

/// Draws the header into `ui.max_rect()`.
pub fn show(ui: &mut Ui, model: &HeaderModel) -> HeaderOutput {
    let p = theme::palette(ui.ctx());
    layout::paint_panel(ui, p.bg_surface, Edge::Bottom);
    let rect = ui.max_rect();
    let inner = Rect::from_min_max(
        rect.min + Vec2::new(20.0, 0.0),
        rect.max - Vec2::new(20.0, 1.0),
    );
    let mut actions = Vec::new();
    let mut anchor = Rect::from_min_size(inner.min, Vec2::ZERO);
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.style_mut().interaction.selectable_labels = false;
            ui.spacing_mut().item_spacing.x = 12.0;
            Icon::Logo.ui(ui, tokens::ICON_LARGE, p.accent);
            ui.label(theme::text(Role::Strong, "HerdCtrl").color(p.text_primary));
            ui.add_space(12.0);
            anchor = palette_field(ui, palette_width(rect.width(), model), &mut actions);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                right_side(ui, model, &mut actions);
            });
        },
    );
    HeaderOutput {
        actions,
        palette_anchor: anchor,
    }
}

/// Right-aligned part, added right to left: launch, save, tray, update hint.
fn right_side(ui: &mut Ui, model: &HeaderModel, actions: &mut Vec<Action>) {
    let p = theme::palette(ui.ctx());
    match model.launch {
        LaunchState::Ready => {
            if theme::primary_button(ui, Icon::Play, "Launch", true).clicked() {
                actions.push(Action::Launch);
            }
        }
        LaunchState::Blocked(reason) => {
            theme::primary_button(ui, Icon::Play, "Launch", false).on_disabled_hover_text(reason);
        }
        LaunchState::Running { done, total } => {
            let label = format!("Abort · {done} / {total}");
            if theme::primary_button(ui, Icon::Stop, &label, true).clicked() {
                actions.push(Action::Abort);
            }
        }
    }
    if model.dirty {
        let chip = Action::Save
            .shortcut()
            .map(|shortcut| shortcut.parts())
            .unwrap_or_default();
        theme::hotkey_chip(ui, &chip);
        if theme::secondary_button(ui, None, "Save", true).clicked() {
            actions.push(Action::Save);
        }
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if model.tray_running {
            theme::status_dot(ui, p.status_ok);
            ui.label(theme::text(Role::Body, "Tray active").color(p.text_primary));
        } else {
            theme::status_dot(ui, p.status_idle);
            ui.label(theme::text(Role::Body, "Tray off").color(p.text_muted));
            if theme::ghost_button(ui, None, "Start").clicked() {
                actions.push(Action::StartTray);
            }
        }
    })
    .response
    .on_hover_text(TRAY_TOOLTIP);
    if let Some(version) = model.update {
        update_hint(ui, version, actions);
    }
}

/// Ghost-style hint with an info icon; opens a popup with the two update actions.
fn update_hint(ui: &mut Ui, version: update::Version, actions: &mut Vec<Action>) {
    let p = theme::palette(ui.ctx());
    let label = format!("Update to {version}");
    let color = theme::status_text(&p, p.status_run);
    let galley = ui
        .painter()
        .layout_no_wrap(label.clone(), Role::Body.font(), color);
    let width = 12.0 + tokens::ICON + 8.0 + galley.size().x + 12.0;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, tokens::CONTROL_COMPACT), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label.clone()));
    let hover = theme::animate(
        ui.ctx(),
        response.id.with("hover"),
        response.hovered(),
        theme::motion(ui.ctx()).hover,
    );
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        tokens::RADIUS_CONTROL,
        p.bg_raised.gamma_multiply(hover),
    );
    Icon::Info.paint(
        painter,
        Rect::from_min_size(
            Pos2::new(rect.min.x + 12.0, rect.center().y - tokens::ICON / 2.0),
            Vec2::splat(tokens::ICON),
        ),
        p.status_run,
    );
    painter.galley(
        Pos2::new(
            rect.min.x + 12.0 + tokens::ICON + 8.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        color,
    );
    if response.has_focus() {
        theme::focus_ring(painter, rect, tokens::RADIUS_CONTROL);
    }
    let popup = egui::Id::new("update-popup");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    egui::popup_below_widget(
        ui,
        popup,
        &response,
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(160.0);
            if theme::secondary_button(ui, None, "Update now", true).clicked() {
                actions.push(Action::UpdateNow);
                ui.memory_mut(|m| m.close_popup());
            }
            if theme::ghost_button(ui, None, "What's new").clicked() {
                actions.push(Action::ReleaseNotes);
                ui.memory_mut(|m| m.close_popup());
            }
        },
    );
}

/// The palette field: a button that looks like a search box. Returns its rectangle.
fn palette_field(ui: &mut Ui, width: f32, actions: &mut Vec<Action>) -> Rect {
    let p = theme::palette(ui.ctx());
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, tokens::CONTROL_INPUT), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Search actions"));
    let hover = theme::animate(
        ui.ctx(),
        response.id.with("hover"),
        response.hovered(),
        theme::motion(ui.ctx()).hover,
    );
    let pressed = response.is_pointer_button_down_on();
    let painter = ui.painter().clone();
    painter.rect(
        rect,
        tokens::RADIUS_CONTROL,
        if pressed {
            p.bg_base
        } else {
            theme::mix(p.bg_surface, p.bg_raised, hover)
        },
        egui::Stroke::new(1.0_f32, p.border_subtle),
        egui::StrokeKind::Inside,
    );
    Icon::Search.paint(
        &painter,
        Rect::from_min_size(
            Pos2::new(rect.min.x + 10.0, rect.center().y - tokens::ICON / 2.0),
            Vec2::splat(tokens::ICON),
        ),
        p.text_muted,
    );
    let hint = painter.layout_no_wrap("Search actions…".into(), Role::Body.font(), p.text_muted);
    painter.galley(
        Pos2::new(
            rect.min.x + 10.0 + tokens::ICON + 8.0,
            rect.center().y - hint.size().y / 2.0,
        ),
        hint,
        p.text_muted,
    );
    if response.has_focus() {
        theme::focus_ring(&painter, rect, tokens::RADIUS_CONTROL);
    }
    let chip = Action::OpenPalette
        .shortcut()
        .map(|shortcut| shortcut.parts())
        .unwrap_or_default();
    let mut chip_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(8.0, 0.0)))
            .layout(Layout::right_to_left(Align::Center)),
    );
    chip_ui.style_mut().interaction.selectable_labels = false;
    theme::hotkey_chip(&mut chip_ui, &chip);
    if response.clicked() {
        actions.push(Action::OpenPalette);
    }
    rect
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::update::Version;
    use egui_kittest::{kittest::Queryable, Harness};

    fn model() -> HeaderModel {
        HeaderModel {
            tray_running: true,
            dirty: false,
            update: None,
            launch: LaunchState::Ready,
        }
    }

    /// Renders the header at 1280 px and returns the actions after `interact` ran.
    fn run(
        model: HeaderModel,
        interact: impl FnOnce(&mut Harness<'_, (HeaderModel, Vec<Action>)>),
    ) -> Vec<Action> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(Vec2::new(1280.0, 68.0))
            .build_state(
                move |ctx, state: &mut (HeaderModel, Vec<Action>)| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let out = show(ui, &state.0);
                            state.1.extend(out.actions);
                        });
                },
                (model, Vec::new()),
            );
        harness.run_steps(3);
        interact(&mut harness);
        harness.run_steps(3);
        harness.state().1.clone()
    }

    #[test]
    fn palette_width_stays_in_range() {
        assert_eq!(palette_width(1280.0, &model()), 480.0);
        let busy = HeaderModel {
            tray_running: false,
            dirty: true,
            update: Some(Version(0, 2, 0)),
            launch: LaunchState::Ready,
        };
        assert!(palette_width(960.0, &model()) >= 320.0);
        assert!(palette_width(960.0, &busy) >= 200.0);
        assert!(palette_width(960.0, &busy) < palette_width(1280.0, &busy));
    }

    #[test]
    fn launch_click_sends_launch() {
        let actions = run(model(), |h| h.get_by_label("Launch").click());
        assert_eq!(actions, vec![Action::Launch]);
    }

    #[test]
    fn blocked_launch_sends_nothing() {
        let blocked = HeaderModel {
            launch: LaunchState::Blocked("Add a zone first"),
            ..model()
        };
        let actions = run(blocked, |h| {
            assert!(h.get_by_label("Launch").is_disabled());
            h.get_by_label("Launch").click();
        });
        assert!(actions.is_empty());
    }

    #[test]
    fn running_shows_abort_with_progress() {
        let running = HeaderModel {
            launch: LaunchState::Running { done: 2, total: 6 },
            ..model()
        };
        let actions = run(running, |h| {
            assert!(h.query_by_label("Launch").is_none());
            h.get_by_label("Abort · 2 / 6").click();
        });
        assert_eq!(actions, vec![Action::Abort]);
    }

    #[test]
    fn palette_field_opens_the_palette() {
        let actions = run(model(), |h| h.get_by_label("Search actions").click());
        assert_eq!(actions, vec![Action::OpenPalette]);
    }

    #[test]
    fn save_shows_only_when_dirty() {
        run(model(), |h| assert!(h.query_by_label("Save").is_none()));
        let dirty = HeaderModel {
            dirty: true,
            ..model()
        };
        let actions = run(dirty, |h| h.get_by_label("Save").click());
        assert_eq!(actions, vec![Action::Save]);
    }

    #[test]
    fn tray_state_and_start() {
        run(model(), |h| {
            h.get_by_label("Tray active");
            assert!(h.query_by_label("Start").is_none());
        });
        let off = HeaderModel {
            tray_running: false,
            ..model()
        };
        let actions = run(off, |h| {
            h.get_by_label("Tray off");
            h.get_by_label("Start").click();
        });
        assert_eq!(actions, vec![Action::StartTray]);
    }

    #[test]
    fn update_hint_opens_a_popup_with_both_actions() {
        let with_update = HeaderModel {
            update: Some(Version(0, 2, 0)),
            ..model()
        };
        let actions = run(with_update, |h| {
            h.get_by_label("Update to 0.2.0").click();
            h.run_steps(2);
            h.get_by_label("What's new").click();
            h.run_steps(2);
            h.get_by_label("Update to 0.2.0").click();
            h.run_steps(2);
            h.get_by_label("Update now").click();
        });
        assert_eq!(actions, vec![Action::ReleaseNotes, Action::UpdateNow]);
    }

    #[test]
    fn exactly_one_primary_surface() {
        // Launch is the only gold-filled control; with everything on, Save stays secondary.
        let busy = HeaderModel {
            dirty: true,
            update: Some(Version(0, 2, 0)),
            ..model()
        };
        run(busy, |h| {
            assert_eq!(h.get_all_by_label("Launch").count(), 1);
            assert_eq!(h.get_all_by_label("Save").count(), 1);
        });
    }

    #[test]
    fn anchor_is_the_palette_field() {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(Vec2::new(1280.0, 68.0))
            .build_state(
                move |ctx, anchor: &mut Rect| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| *anchor = show(ui, &model()).palette_anchor);
                },
                Rect::NOTHING,
            );
        harness.run_steps(3);
        let anchor = *harness.state();
        assert_eq!(anchor.height(), 34.0);
        assert!((320.0..=480.0).contains(&anchor.width()));
        assert!(anchor.min.x > 20.0);
    }
}
