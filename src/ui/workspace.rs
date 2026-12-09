//! Work area: title row, toolbar, hints, empty states, and the split between map and sequence.

use super::{
    actions::Action,
    hotkey_input::{self, Recorder},
    icons::Icon,
    theme::{self, tokens, Role},
};
use crate::os::Backend;
use eframe::egui::{
    self, Align, Frame, Layout, Margin, PopupCloseBehavior, Pos2, Rect, Sense, Stroke, Ui, Vec2,
};

pub struct TitleModel<'a> {
    pub name: &'a mut String,
    pub hotkey: &'a mut String,
    pub recorder: &'a mut Recorder,
    /// Focus the name field once (after `New workspace`).
    pub focus_name: bool,
    pub drawing: bool,
    pub has_zones: bool,
    pub has_monitors: bool,
    pub identifying: bool,
}

pub struct TitleOutput {
    pub changed: bool,
    /// `DrawZone`, `AlignEdges`, `Identify`, `DuplicateWorkspace`, `DeleteWorkspace`.
    pub actions: Vec<Action>,
}

/// A line above the map. `MissingDisplay` offers `Reassign` for the first affected zone.
#[derive(Clone, Debug, PartialEq)]
pub enum Hint {
    Overlap,
    MissingDisplay { display: String, zones: Vec<usize> },
    DisplayError(String),
    Feedback(String),
}

pub struct FirstRunModel {
    pub backend: Backend,
    pub connected: bool,
    pub autostart: bool,
}

/// The map never gets less than this height.
const MAP_MIN: f32 = 240.0;
const SEQUENCE_HEADER: f32 = 40.0;
const SEQUENCE_ROW: f32 = 32.0;

/// Splits the work area below title and hints: the sequence table needs 40 + 32 × zones, the map
/// takes the rest but at least 240. Returns `(map, sequence)`.
pub fn split(rect: Rect, zones: usize) -> (Rect, Rect) {
    let wanted = SEQUENCE_HEADER + SEQUENCE_ROW * zones as f32;
    let table = wanted.min((rect.height() - MAP_MIN).max(0.0));
    let map_bottom = rect.max.y - table;
    (
        Rect::from_min_max(rect.min, Pos2::new(rect.max.x, map_bottom)),
        Rect::from_min_max(Pos2::new(rect.min.x, map_bottom), rect.max),
    )
}

/// Text of a hint line.
pub fn hint_text(hint: &Hint) -> String {
    match hint {
        Hint::Overlap => {
            "Zones overlap. Use Align edges, or move and resize the dashed zones.".into()
        }
        Hint::MissingDisplay { display, zones } => {
            let cannot = match zones.len() {
                1 => "1 zone cannot launch.".to_string(),
                n => format!("{n} zones cannot launch."),
            };
            format!("Display {display} is not connected. {cannot}")
        }
        Hint::DisplayError(text) | Hint::Feedback(text) => text.clone(),
    }
}

/// Name, hotkey and toolbar of the selected workspace.
pub fn title_row(ui: &mut Ui, model: TitleModel) -> TitleOutput {
    let p = theme::palette(ui.ctx());
    let mut out = TitleOutput {
        changed: false,
        actions: Vec::new(),
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let font = Role::Heading.font();
        let width = ui
            .painter()
            .layout_no_wrap(model.name.clone(), font.clone(), p.text_primary)
            .size()
            .x;
        let limit = (ui.available_width() * 0.35).clamp(80.0, 320.0);
        let response = ui
            .add(
                egui::TextEdit::singleline(&mut *model.name)
                    .font(font)
                    .text_color(p.text_primary)
                    .frame(false)
                    .desired_width((width + 8.0).clamp(80.0, limit)),
            )
            .on_hover_text("Rename workspace");
        if model.focus_name {
            response.request_focus();
        }
        out.changed |= response.changed();
        out.changed |= hotkey_input::show(ui, model.recorder, model.hotkey);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = theme::tokens::SPACE[3];
            more_menu(ui, &mut out.actions);
            let identify = if model.identifying {
                "Hide numbers"
            } else {
                "Identify"
            };
            if theme::toolbar_button(
                ui,
                Some(Icon::Identify),
                identify,
                false,
                model.has_monitors || model.identifying,
            )
            .clicked()
            {
                out.actions.push(Action::Identify);
            }
            if model.has_zones
                && theme::toolbar_button(ui, Some(Icon::AlignEdges), "Align edges", false, true)
                    .on_hover_text("Close gaps and overlaps between neighbouring zones")
                    .clicked()
            {
                out.actions.push(Action::AlignEdges);
            }
            if theme::toolbar_button(
                ui,
                Some(Icon::DrawZone),
                "Draw zone",
                model.drawing,
                model.has_monitors || model.drawing,
            )
            .clicked()
            {
                out.actions.push(Action::DrawZone);
            }
        });
    });
    out
}

/// The "More" icon button and its popup with duplicate and delete.
fn more_menu(ui: &mut Ui, actions: &mut Vec<Action>) {
    let response = theme::icon_button(ui, Icon::More, "More");
    let popup = egui::Id::new("workspace-more");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    egui::popup_below_widget(
        ui,
        popup,
        &response,
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(180.0);
            if theme::ghost_button(ui, Some(Icon::Duplicate), "Duplicate workspace")
                .on_hover_text(
                    "Copy this workspace with all zones and applications. The copy gets no hotkey.",
                )
                .clicked()
            {
                actions.push(Action::DuplicateWorkspace);
                ui.memory_mut(|m| m.close_popup());
            }
            if theme::danger_button(ui, "Delete workspace…", true).clicked() {
                actions.push(Action::DeleteWorkspace);
                ui.memory_mut(|m| m.close_popup());
            }
        },
    );
}

/// Hint lines above the map. `MissingDisplay` yields `ReassignZone(zones[0])`.
pub fn hints(ui: &mut Ui, hints: &[Hint]) -> Vec<Action> {
    let p = theme::palette(ui.ctx());
    let mut actions = Vec::new();
    for hint in hints {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::tokens::SPACE[3];
            Icon::Warning.ui(ui, 14.0, p.text_muted);
            ui.label(theme::text(Role::Body, hint_text(hint)).color(p.text_muted));
            if let Hint::MissingDisplay { zones, .. } = hint {
                if let Some(&zone) = zones.first() {
                    if theme::ghost_button(ui, None, "Reassign").clicked() {
                        actions.push(Action::ReassignZone(zone));
                    }
                }
            }
        });
    }
    actions
}

/// Empty workspace: one sentence and a button. Returns `DrawZone`.
pub fn empty_zones(ui: &mut Ui) -> Vec<Action> {
    let p = theme::palette(ui.ctx());
    let mut actions = Vec::new();
    ui.vertical_centered(|ui| {
        ui.add_space(theme::tokens::SPACE[7]);
        Icon::DrawZone.ui(ui, tokens::ICON_LARGE, p.text_muted);
        ui.add_space(theme::tokens::SPACE[3]);
        ui.label(theme::text(Role::Body, "Draw a zone on a display to start.").color(p.text_muted));
        ui.add_space(theme::tokens::SPACE[3]);
        if theme::secondary_button(ui, Some(Icon::DrawZone), "Draw zone", true).clicked() {
            actions.push(Action::DrawZone);
        }
    });
    actions
}

/// First-run card: set-up steps. Returns `NewWorkspace`, `ToggleAutostart`, `RefreshDisplays`.
pub fn first_run(ui: &mut Ui, model: &FirstRunModel) -> Vec<Action> {
    let p = theme::palette(ui.ctx());
    let mut actions = Vec::new();
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.12).max(24.0));
        Frame::NONE
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border_subtle))
            .corner_radius(tokens::RADIUS_PANEL as u8)
            .inner_margin(Margin::same(24))
            .show(ui, |ui| {
                ui.set_width(520.0_f32.min(ui.available_width()));
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = theme::tokens::SPACE[1];
                        ui.label(
                            theme::text(Role::Title, "Create your first workspace")
                                .color(p.text_primary),
                        );
                        ui.label(
                            theme::text(
                                Role::Body,
                                "A workspace is a set of windows you start together.",
                            )
                            .color(p.text_muted),
                        );
                    });
                    let (title, detail) = model.backend.setup_step(model.connected);
                    step(ui, 1, model.connected, title, detail, |ui| {
                        if theme::ghost_button(ui, Some(Icon::Refresh), "Refresh displays")
                            .clicked()
                        {
                            actions.push(Action::RefreshDisplays);
                        }
                    });
                    step(
                        ui,
                        2,
                        false,
                        "Draw zones and choose apps",
                        "Add a workspace, then draw a zone on a display for each window.",
                        |ui| {
                            if theme::secondary_button(ui, None, "New workspace", true).clicked() {
                                actions.push(Action::NewWorkspace);
                            }
                        },
                    );
                    step(
                        ui,
                        3,
                        model.autostart,
                        "Keep hotkeys running",
                        "The tray listens for hotkeys after you close this window.",
                        |ui| {
                            if !model.autostart
                                && theme::secondary_button(ui, None, "Start at login", true)
                                    .clicked()
                            {
                                actions.push(Action::ToggleAutostart);
                            }
                        },
                    );
                });
            });
    });
    actions
}

/// One numbered step; a done step shows a check. `action` fills the right-aligned slot.
fn step(
    ui: &mut Ui,
    number: usize,
    done: bool,
    title: &str,
    detail: &str,
    action: impl FnOnce(&mut Ui),
) {
    let p = theme::palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (mark, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
        let painter = ui.painter();
        if done {
            painter.circle(
                mark.center(),
                11.5,
                p.status_ok_soft,
                Stroke::new(1.0_f32, p.status_ok),
            );
            Icon::Check.paint(
                painter,
                Rect::from_center_size(mark.center(), Vec2::splat(tokens::ICON)),
                p.status_ok,
            );
        } else {
            painter.circle_stroke(mark.center(), 11.5, Stroke::new(1.0_f32, p.border_strong));
            let galley =
                painter.layout_no_wrap(number.to_string(), Role::Mono.font(), p.text_muted);
            painter.galley(mark.center() - galley.size() / 2.0, galley, p.text_muted);
        }
        let text_width = (ui.available_width() - 190.0).max(160.0);
        ui.vertical(|ui| {
            ui.set_max_width(text_width);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(theme::text(Role::Strong, title).color(p.text_primary));
            ui.label(theme::text(Role::Body, detail).color(p.text_muted));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), action);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    fn rect(height: f32) -> Rect {
        Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(800.0, height))
    }

    #[test]
    fn split_gives_the_table_forty_plus_32_per_zone() {
        let (map, sequence) = split(rect(700.0), 3);
        assert_eq!(sequence.height(), 40.0 + 96.0);
        assert_eq!(map.height(), 700.0 - 136.0);
        assert_eq!(map.max.y, sequence.min.y);
        assert_eq!(map.min, Pos2::new(10.0, 20.0));
        assert_eq!(sequence.max, rect(700.0).max);
    }

    #[test]
    fn split_keeps_the_map_at_240() {
        let (map, sequence) = split(rect(500.0), 10);
        assert_eq!(map.height(), 240.0);
        assert_eq!(sequence.height(), 260.0);
        let (map, sequence) = split(rect(200.0), 2);
        assert_eq!(map.height(), 200.0);
        assert_eq!(sequence.height(), 0.0);
    }

    #[test]
    fn hint_wording() {
        assert_eq!(
            hint_text(&Hint::Overlap),
            "Zones overlap. Use Align edges, or move and resize the dashed zones."
        );
        let one = Hint::MissingDisplay {
            display: "DP-5".into(),
            zones: vec![2],
        };
        assert_eq!(
            hint_text(&one),
            "Display DP-5 is not connected. 1 zone cannot launch."
        );
        let two = Hint::MissingDisplay {
            display: "DP-5".into(),
            zones: vec![2, 3],
        };
        assert_eq!(
            hint_text(&two),
            "Display DP-5 is not connected. 2 zones cannot launch."
        );
        assert_eq!(hint_text(&Hint::Feedback("Snapped".into())), "Snapped");
        assert_eq!(hint_text(&Hint::DisplayError("boom".into())), "boom");
    }

    struct State {
        name: String,
        hotkey: String,
        recorder: Recorder,
        drawing: bool,
        has_zones: bool,
        has_monitors: bool,
        identifying: bool,
        actions: Vec<Action>,
        changed: bool,
    }

    fn state() -> State {
        State {
            name: "Writing".into(),
            hotkey: "Super+Alt+KeyW".into(),
            recorder: Recorder::default(),
            drawing: false,
            has_zones: true,
            has_monitors: true,
            identifying: false,
            actions: Vec::new(),
            changed: false,
        }
    }

    fn harness<'a, S: 'a>(state: S, mut ui: impl FnMut(&mut Ui, &mut S) + 'a) -> Harness<'a, S> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(Vec2::new(1000.0, 600.0))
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

    fn title_harness(state: State) -> Harness<'static, State> {
        harness(state, |ui, s| {
            let out = title_row(
                ui,
                TitleModel {
                    name: &mut s.name,
                    hotkey: &mut s.hotkey,
                    recorder: &mut s.recorder,
                    focus_name: false,
                    drawing: s.drawing,
                    has_zones: s.has_zones,
                    has_monitors: s.has_monitors,
                    identifying: s.identifying,
                },
            );
            s.changed |= out.changed;
            s.actions.extend(out.actions);
        })
    }

    #[test]
    fn toolbar_buttons_send_their_actions() {
        let mut h = title_harness(state());
        h.get_by_label("Draw zone").click();
        h.run_steps(2);
        h.get_by_label("Align edges").click();
        h.run_steps(2);
        h.get_by_label("Identify").click();
        h.run_steps(2);
        assert_eq!(
            h.state().actions,
            vec![Action::DrawZone, Action::AlignEdges, Action::Identify]
        );
    }

    #[test]
    fn align_edges_needs_zones_and_identify_text_follows_state() {
        let mut s = state();
        s.has_zones = false;
        s.identifying = true;
        let h = title_harness(s);
        assert!(h.query_by_label("Align edges").is_none());
        h.get_by_label("Hide numbers");
        assert!(h.query_by_label("Identify").is_none());
    }

    #[test]
    fn more_menu_duplicates_and_deletes() {
        let mut h = title_harness(state());
        h.get_by_label("More").click();
        h.run_steps(2);
        h.get_by_label("Duplicate workspace").click();
        h.run_steps(2);
        h.get_by_label("More").click();
        h.run_steps(2);
        h.get_by_label("Delete workspace…").click();
        h.run_steps(2);
        assert_eq!(
            h.state().actions,
            vec![Action::DuplicateWorkspace, Action::DeleteWorkspace]
        );
    }

    #[test]
    fn drawing_marks_the_toolbar_button_selected() {
        let mut s = state();
        s.drawing = true;
        s.has_monitors = false;
        let mut h = title_harness(s);
        // Stays usable while drawing so the mode can be left.
        h.get_by_label("Draw zone").click();
        h.run_steps(2);
        assert_eq!(h.state().actions, vec![Action::DrawZone]);
    }

    #[test]
    fn typing_a_name_reports_a_change() {
        let mut h = title_harness(state());
        let field = h.get_all_by_value("Writing").next().unwrap();
        field.focus();
        h.run_steps(2);
        h.get_all_by_value("Writing")
            .next()
            .unwrap()
            .type_text(" 2");
        h.run_steps(3);
        assert!(h.state().changed);
        assert_eq!(h.state().name, "Writing 2");
    }

    #[test]
    fn hint_lines_and_reassign() {
        let list = vec![
            Hint::Overlap,
            Hint::MissingDisplay {
                display: "DP-5".into(),
                zones: vec![3, 4],
            },
        ];
        let mut h = harness(Vec::<Action>::new(), move |ui, actions| {
            actions.extend(hints(ui, &list));
        });
        h.get_by_label("Zones overlap. Use Align edges, or move and resize the dashed zones.");
        h.get_by_label("Display DP-5 is not connected. 2 zones cannot launch.");
        h.get_by_label("Reassign").click();
        h.run_steps(2);
        assert_eq!(*h.state(), vec![Action::ReassignZone(3)]);
    }

    #[test]
    fn empty_workspace_offers_draw_zone() {
        let mut h = harness(Vec::<Action>::new(), |ui, actions| {
            actions.extend(empty_zones(ui));
        });
        h.get_by_label("Draw a zone on a display to start.");
        h.get_by_label("Draw zone").click();
        h.run_steps(2);
        assert_eq!(*h.state(), vec![Action::DrawZone]);
    }

    #[test]
    fn first_run_card_actions() {
        let mut h = harness(Vec::<Action>::new(), |ui, actions| {
            let model = FirstRunModel {
                backend: Backend::detect(),
                connected: false,
                autostart: false,
            };
            actions.extend(first_run(ui, &model));
        });
        h.get_by_label("Create your first workspace");
        h.get_by_label("A workspace is a set of windows you start together.");
        h.get_by_label("New workspace").click();
        h.run_steps(2);
        h.get_by_label("Start at login").click();
        h.run_steps(2);
        h.get_by_label("Refresh displays").click();
        h.run_steps(2);
        assert_eq!(
            *h.state(),
            vec![
                Action::NewWorkspace,
                Action::ToggleAutostart,
                Action::RefreshDisplays
            ]
        );
    }

    #[test]
    fn first_run_with_autostart_hides_the_button() {
        let h = harness((), |ui, _| {
            let model = FirstRunModel {
                backend: Backend::detect(),
                connected: true,
                autostart: true,
            };
            first_run(ui, &model);
        });
        assert!(h.query_by_label("Start at login").is_none());
    }
}
