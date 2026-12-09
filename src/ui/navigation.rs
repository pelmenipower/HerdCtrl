//! Navigation: workspaces, displays and settings.
#![allow(dead_code)] // design-v1: wired in T12

use super::{
    actions::Action,
    icons::Icon,
    layout::{self, Edge},
    theme::{self, tokens, Role},
};
use crate::core::config::View;
use eframe::egui::{
    self,
    text::{LayoutJob, TextWrapping},
    Align, Layout, Pos2, Rect, Sense, TextFormat, Ui, UiBuilder, Vec2, WidgetInfo, WidgetType,
};

/// The page shown in the work area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Workspace,
    Displays,
    Settings,
}

pub struct NavModel<'a> {
    pub workspaces: &'a [View],
    pub selected: usize,
    pub page: Page,
}

const ENTRY_HEIGHT: f32 = 36.0;
const PADDING: f32 = 12.0;

/// Draws the navigation into `ui.max_rect()`. Returns `SelectWorkspace`, `NewWorkspace`,
/// `ShowDisplays` and `ShowSettings`.
pub fn show(ui: &mut Ui, model: &NavModel) -> Vec<Action> {
    let p = theme::palette(ui.ctx());
    layout::paint_panel(ui, p.bg_surface, Edge::Right);
    let rect = ui.max_rect();
    let inner = Rect::from_min_max(
        rect.min + Vec2::splat(PADDING),
        rect.max - Vec2::new(PADDING + 1.0, PADDING),
    );
    let bottom_height = 2.0 * ENTRY_HEIGHT + 4.0 + 1.0 + 8.0;
    let split = (inner.max.y - bottom_height).max(inner.min.y);
    let top = Rect::from_min_max(inner.min, Pos2::new(inner.max.x, split));
    let bottom = Rect::from_min_max(Pos2::new(inner.min.x, split), inner.max);
    let mut actions = Vec::new();

    let mut top_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(top)
            .layout(Layout::top_down(Align::Min)),
    );
    top_ui.style_mut().interaction.selectable_labels = false;
    top_ui.spacing_mut().item_spacing.y = 4.0;
    theme::label(&mut top_ui, "Workspaces");
    top_ui.add_space(2.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(&mut top_ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            if model.workspaces.is_empty() {
                ui.label(theme::text(Role::Body, "No workspaces yet").color(p.text_muted));
            }
            for (index, workspace) in model.workspaces.iter().enumerate() {
                let active = model.page == Page::Workspace && index == model.selected;
                let count = workspace.zones.len().to_string();
                if entry(ui, None, &workspace.name, Some(&count), active).clicked() {
                    actions.push(Action::SelectWorkspace(index));
                }
            }
            ui.add_space(6.0);
            if theme::ghost_button(ui, Some(Icon::Plus), "New workspace").clicked() {
                actions.push(Action::NewWorkspace);
            }
        });

    let mut bottom_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(bottom)
            .layout(Layout::top_down(Align::Min)),
    );
    bottom_ui.style_mut().interaction.selectable_labels = false;
    bottom_ui.spacing_mut().item_spacing.y = 2.0;
    bottom_ui.add_space(4.0);
    let line = Rect::from_min_size(
        Pos2::new(bottom.min.x, bottom.min.y + 4.0),
        Vec2::new(bottom.width(), 1.0),
    );
    bottom_ui.painter().rect_filled(line, 0.0, p.border_subtle);
    bottom_ui.add_space(5.0);
    if entry(
        &mut bottom_ui,
        Some(Icon::Monitors),
        "Displays",
        None,
        model.page == Page::Displays,
    )
    .clicked()
    {
        actions.push(Action::ShowDisplays);
    }
    if entry(
        &mut bottom_ui,
        Some(Icon::Settings),
        "Settings",
        None,
        model.page == Page::Settings,
    )
    .clicked()
    {
        actions.push(Action::ShowSettings);
    }
    actions
}

/// One 36 px row: optional icon, name, optional count in mono. Active rows get a 3 px gold mark.
fn entry(
    ui: &mut Ui,
    icon: Option<Icon>,
    name: &str,
    count: Option<&str>,
    active: bool,
) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), ENTRY_HEIGHT),
        Sense::click(),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    let hover = theme::animate(
        ui.ctx(),
        response.id.with("hover"),
        response.hovered(),
        theme::motion(ui.ctx()).hover,
    );
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, tokens::RADIUS_CONTROL, p.bg_raised);
        painter.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            0.0,
            p.accent,
        );
    } else if hover > 0.0 {
        painter.rect_filled(
            rect,
            tokens::RADIUS_CONTROL,
            p.bg_raised.gamma_multiply(hover),
        );
    }
    let mut x = rect.min.x + 12.0;
    if let Some(icon) = icon {
        icon.paint(
            painter,
            Rect::from_min_size(
                Pos2::new(x, rect.center().y - tokens::ICON / 2.0),
                Vec2::splat(tokens::ICON),
            ),
            if active { p.text_primary } else { p.text_muted },
        );
        x += tokens::ICON + 8.0;
    }
    let mut right = rect.max.x - 12.0;
    if let Some(count) = count {
        let galley = painter.layout_no_wrap(count.into(), Role::Mono.font(), p.text_muted);
        let pos = Pos2::new(
            right - galley.size().x,
            rect.center().y - galley.size().y / 2.0,
        );
        right = pos.x - 8.0;
        painter.galley(pos, galley, p.text_muted);
    }
    let font = if active {
        Role::Strong.font()
    } else {
        Role::Body.font()
    };
    let mut job =
        LayoutJob::single_section(name.to_owned(), TextFormat::simple(font, p.text_primary));
    job.wrap = TextWrapping {
        max_width: (right - x).max(10.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = painter.layout_job(job);
    painter.galley(
        Pos2::new(x, rect.center().y - galley.size().y / 2.0),
        galley,
        p.text_primary,
    );
    if response.has_focus() {
        theme::focus_ring(painter, rect, tokens::RADIUS_CONTROL);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::Zone;
    use egui_kittest::{kittest::Queryable, Harness};

    fn workspaces() -> Vec<View> {
        let named = |name: &str| View {
            name: name.into(),
            hotkey: String::new(),
            zones: Vec::new(),
        };
        vec![named("Writing"), named("Review")]
    }

    fn run(
        views: Vec<View>,
        selected: usize,
        page: Page,
        interact: impl FnOnce(&mut Harness<'_, Vec<Action>>),
    ) -> Vec<Action> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(Vec2::new(200.0, 500.0))
            .build_state(
                move |ctx, actions: &mut Vec<Action>| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let model = NavModel {
                                workspaces: &views,
                                selected,
                                page,
                            };
                            actions.extend(show(ui, &model));
                        });
                },
                Vec::new(),
            );
        harness.run_steps(3);
        interact(&mut harness);
        harness.run_steps(3);
        harness.state().clone()
    }

    #[test]
    fn selecting_a_workspace() {
        let actions = run(workspaces(), 0, Page::Workspace, |h| {
            h.get_by_label("Review").click();
        });
        assert_eq!(actions, vec![Action::SelectWorkspace(1)]);
    }

    #[test]
    fn new_workspace_button() {
        let actions = run(workspaces(), 0, Page::Workspace, |h| {
            h.get_by_label("New workspace").click();
        });
        assert_eq!(actions, vec![Action::NewWorkspace]);
    }

    #[test]
    fn displays_and_settings_entries() {
        let actions = run(workspaces(), 0, Page::Workspace, |h| {
            h.get_by_label("Displays").click();
            h.run_steps(2);
            h.get_by_label("Settings").click();
        });
        assert_eq!(actions, vec![Action::ShowDisplays, Action::ShowSettings]);
    }

    #[test]
    fn empty_list_says_so_and_keeps_the_button() {
        run(Vec::new(), 0, Page::Workspace, |h| {
            h.get_by_label("No workspaces yet");
            h.get_by_label("New workspace");
            h.get_by_label("WORKSPACES");
        });
    }

    #[test]
    fn zone_counts_show_next_to_the_names() {
        let mut views = workspaces();
        let zone = Zone {
            name: "Zone".into(),
            monitor: "DP-1".into(),
            command: String::new(),
            application: None,
            terminal_command: String::new(),
            run_in_terminal: false,
            delay_ms: 0,
            bounds: Default::default(),
        };
        views[0].zones = vec![zone; 3];
        run(views, 0, Page::Workspace, |h| {
            h.get_by_label("Writing");
        });
    }

    #[test]
    fn default_page_is_the_workspace() {
        assert_eq!(Page::default(), Page::Workspace);
    }
}
