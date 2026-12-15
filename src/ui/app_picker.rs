use super::app_tile::{app_tile, Fallback};
use super::icons::Icon;
use super::theme::{self, text, tokens, Role};
use crate::core::{applications::InstalledApp, config::Application};
use eframe::egui::{self, Align2, Margin, Sense, Stroke, Vec2};
use std::collections::HashMap;

pub struct AppPicker {
    pub view: usize,
    pub zone: usize,
    query: String,
    focus: bool,
    highlighted: usize,
}

pub struct Choice {
    pub selected: Option<Application>,
    pub close: bool,
    pub refresh: bool,
    /// The user wants a custom command instead of an application.
    pub custom: bool,
}

impl AppPicker {
    pub fn new(view: usize, zone: usize) -> Self {
        Self {
            view,
            zone,
            query: String::new(),
            focus: true,
            highlighted: 0,
        }
    }

    /// `used` lists application ids already chosen in any view; they are offered first.
    /// `icons` holds the icon textures by application id.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        apps: &[InstalledApp],
        loading: bool,
        used: &[String],
        icons: &HashMap<String, egui::TextureHandle>,
    ) -> Choice {
        let p = theme::palette(ctx);
        let mut choice = Choice {
            selected: None,
            close: false,
            refresh: false,
            custom: false,
        };
        let modal = egui::Modal::new(egui::Id::new("choose-application"))
            .frame(
                egui::Frame::NONE
                    .fill(p.bg_surface)
                    .stroke(Stroke::new(1.0_f32, p.border_strong))
                    .inner_margin(Margin::ZERO)
                    .corner_radius(tokens::RADIUS_PANEL),
            )
            .show(ctx, |ui| {
                ui.set_width(560.0);
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 2.0);
                let search = egui::Frame::NONE
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            Icon::Search.ui(ui, 16.0, p.text_muted);
                            let search = ui.add(
                                egui::TextEdit::singleline(&mut self.query)
                                    .frame(false)
                                    .font(Role::Body.font())
                                    .text_color(p.text_primary)
                                    .desired_width(ui.available_width() - 56.0)
                                    .hint_text(
                                        text(Role::Body, "Search applications")
                                            .color(p.text_muted),
                                    ),
                            );
                            theme::hotkey_chip(ui, &["Esc".to_string()]);
                            search
                        })
                        .inner
                    })
                    .inner;
                if self.focus {
                    search.request_focus();
                    self.focus = false;
                }
                if search.changed() {
                    self.highlighted = 0;
                }
                ui.separator();
                let filtered: Vec<&InstalledApp> = if loading {
                    Vec::new()
                } else if self.query.trim().is_empty() {
                    // Apps already used in a view first, then everything else.
                    let mut first: Vec<_> = apps
                        .iter()
                        .filter(|app| used.contains(&app.application.id))
                        .collect();
                    first.extend(
                        apps.iter()
                            .filter(|app| !used.contains(&app.application.id)),
                    );
                    first
                } else {
                    apps.iter().filter(|app| app.matches(&self.query)).collect()
                };
                let used_count = if self.query.trim().is_empty() {
                    filtered
                        .iter()
                        .take_while(|app| used.contains(&app.application.id))
                        .count()
                } else {
                    0
                };
                let (down, up, enter) = ui.input(|i| {
                    (
                        i.key_pressed(egui::Key::ArrowDown),
                        i.key_pressed(egui::Key::ArrowUp),
                        i.key_pressed(egui::Key::Enter),
                    )
                });
                if down {
                    self.highlighted = (self.highlighted + 1).min(filtered.len().saturating_sub(1));
                }
                if up {
                    self.highlighted = self.highlighted.saturating_sub(1);
                }
                if enter && (search.has_focus() || search.lost_focus()) {
                    choice.selected = filtered
                        .get(self.highlighted)
                        .map(|app| app.application.clone());
                }
                egui::Frame::NONE
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(340.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                if loading {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label(
                                            text(Role::Body, "Finding your applications…")
                                                .color(p.text_primary),
                                        );
                                    });
                                } else if filtered.is_empty() {
                                    ui.label(
                                        text(
                                            Role::Body,
                                            "No applications found. Try another search or refresh the list.",
                                        )
                                        .color(p.text_muted),
                                    );
                                }
                                for (index, app) in filtered.iter().enumerate() {
                                    if index == 0 && used_count > 0 {
                                        section(ui, "In your workspaces");
                                    }
                                    if index == used_count {
                                        section(
                                            ui,
                                            if self.query.trim().is_empty() {
                                                "All applications"
                                            } else {
                                                "Results"
                                            },
                                        );
                                    }
                                    let response = row(
                                        ui,
                                        app,
                                        index == self.highlighted,
                                        icons.get(&app.application.id),
                                    );
                                    if index == self.highlighted && (up || down) {
                                        response.scroll_to_me(None);
                                    }
                                    if response.hovered() {
                                        self.highlighted = index;
                                    }
                                    if response.clicked() {
                                        choice.selected = Some(app.application.clone());
                                    }
                                }
                            });
                    });
                ui.separator();
                egui::Frame::NONE
                    .inner_margin(Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            theme::hotkey_chip(ui, &["↑↓".to_string()]);
                            ui.label(text(Role::Mono, "move").color(p.text_muted));
                            theme::hotkey_chip(ui, &["Enter".to_string()]);
                            ui.label(text(Role::Mono, "choose").color(p.text_muted));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                choice.custom =
                                    theme::ghost_button(ui, None, "Custom command…").clicked();
                                ui.add_enabled_ui(!loading, |ui| {
                                    choice.refresh =
                                        theme::ghost_button(ui, Some(Icon::Refresh), "Refresh")
                                            .clicked();
                                });
                            });
                        });
                    });
            });
        choice.close |= modal.should_close() || choice.selected.is_some() || choice.custom;
        choice
    }
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        theme::label(ui, title);
    });
    ui.add_space(2.0);
}

/// Replaces the description of an app whose window would open in Windows Terminal.
const WINDOWS_TERMINAL_NOTE: &str = "Opens in Windows Terminal · cannot be placed";

/// The row's second line and whether it carries the warning icon. Pure.
fn row_detail(app: &InstalledApp) -> Option<(&str, bool)> {
    if app.opens_in_windows_terminal {
        Some((WINDOWS_TERMINAL_NOTE, true))
    } else if !app.description.is_empty() {
        Some((app.description.as_str(), false))
    } else {
        None
    }
}

fn row(
    ui: &mut egui::Ui,
    app: &InstalledApp,
    highlighted: bool,
    icon: Option<&egui::TextureHandle>,
) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
    if highlighted {
        ui.painter()
            .rect_filled(rect, tokens::RADIUS_CONTROL, p.accent_soft);
    }
    let tile = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 24.0, rect.center().y),
        Vec2::splat(30.0),
    );
    app_tile(
        ui.painter(),
        tile,
        icon,
        Fallback::of(Some(&app.application.name), app.is_terminal),
    );
    let mut right = rect.right() - 8.0;
    if app.is_terminal {
        let tag =
            ui.painter()
                .layout_no_wrap("Terminal".into(), Role::Caption.font(), p.text_muted);
        let tag_rect = egui::Rect::from_min_size(
            egui::pos2(right - tag.size().x - 12.0, rect.center().y - 10.0),
            Vec2::new(tag.size().x + 12.0, 20.0),
        );
        ui.painter().rect_stroke(
            tag_rect,
            tokens::RADIUS_ZONE,
            Stroke::new(1.0_f32, p.border_subtle),
            egui::StrokeKind::Inside,
        );
        ui.painter().galley(
            tag_rect.min + Vec2::new(6.0, (20.0 - tag.size().y) / 2.0),
            tag,
            p.text_muted,
        );
        right = tag_rect.left() - 8.0;
    }
    let width = (right - tile.right() - 12.0).max(10.0);
    let clip = ui.painter().with_clip_rect(egui::Rect::from_x_y_ranges(
        tile.right() + 12.0..=right,
        rect.y_range(),
    ));
    let detail = row_detail(app);
    let name_y = if detail.is_none() {
        rect.center().y - 8.0
    } else {
        rect.top() + 6.0
    };
    clip.text(
        egui::pos2(tile.right() + 12.0, name_y),
        Align2::LEFT_TOP,
        &app.application.name,
        Role::Strong.font(),
        p.text_primary,
    );
    if let Some((note, warn)) = detail {
        let x0 = tile.right() + 12.0;
        let mut job = egui::text::LayoutJob::simple_singleline(
            note.to_owned(),
            Role::Body.font(),
            p.text_muted,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(if warn {
            (width - 20.0).max(10.0)
        } else {
            width
        });
        let galley = ui.fonts(|fonts| fonts.layout_job(job));
        let y = rect.top() + 24.0;
        if warn {
            Icon::Warning.paint(
                &clip,
                egui::Rect::from_min_size(
                    egui::pos2(x0, y + (galley.size().y - 14.0).max(0.0) / 2.0),
                    Vec2::splat(14.0),
                ),
                p.text_muted,
            );
            clip.galley(egui::pos2(x0 + 20.0, y), galley, p.text_muted);
        } else {
            clip.galley(egui::pos2(x0, y), galley, p.text_muted);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::applications::Start;

    fn app_with(description: &str, flagged: bool) -> InstalledApp {
        InstalledApp {
            application: Application {
                id: "t".into(),
                name: "T".into(),
            },
            description: description.into(),
            argv: vec![],
            directory: None,
            desktop_file: "t".into(),
            is_terminal: true,
            terminal_exec: None,
            new_window_argv: None,
            start: Start::Spawn,
            icon: None,
            opens_in_windows_terminal: flagged,
        }
    }

    #[test]
    fn row_detail_prefers_the_windows_terminal_note() {
        assert_eq!(
            row_detail(&app_with("Open a terminal", true)),
            Some((WINDOWS_TERMINAL_NOTE, true))
        );
        assert_eq!(
            row_detail(&app_with("", true)),
            Some((WINDOWS_TERMINAL_NOTE, true))
        );
        assert_eq!(
            row_detail(&app_with("Open a terminal", false)),
            Some(("Open a terminal", false))
        );
        assert_eq!(row_detail(&app_with("", false)), None);
    }

    #[test]
    fn loading_state_renders_and_keeps_the_picker_open() {
        let context = egui::Context::default();
        theme::install(&context);
        let mut picker = AppPicker::new(0, 0);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1100.0, 740.0),
            )),
            ..Default::default()
        };
        let mut choice = None;
        let _ = context.run(input, |ctx| {
            choice = Some(picker.show(ctx, &[], true, &["x".into()], &HashMap::new()));
        });
        let choice = choice.unwrap();
        assert!(!choice.close && choice.selected.is_none() && !choice.refresh);
    }

    #[test]
    fn search_and_enter_select_the_application() {
        let context = egui::Context::default();
        theme::install(&context);
        let apps = vec![InstalledApp {
            application: Application {
                id: "terminal".into(),
                name: "Terminal".into(),
            },
            description: "Open a terminal".into(),
            argv: vec!["/bin/true".into()],
            directory: None,
            desktop_file: "/tmp/terminal.desktop".into(),
            is_terminal: true,
            terminal_exec: Some(vec!["--".into()]),
            new_window_argv: None,
            start: Start::Spawn,
            icon: None,
            opens_in_windows_terminal: false,
        }];
        let mut picker = AppPicker::new(0, 0);
        for events in [vec![], vec![egui::Event::Text("term".into())]] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1100.0, 740.0),
                )),
                events,
                ..Default::default()
            };
            let _ = context.run(input, |ctx| {
                picker.show(ctx, &apps, false, &[], &HashMap::new());
            });
        }
        let mut selected = None;
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = context.run(input, |ctx| {
            selected = picker
                .show(ctx, &apps, false, &[], &HashMap::new())
                .selected;
        });
        assert_eq!(picker.query, "term");
        assert_eq!(selected, Some(apps[0].application.clone()));
    }
}
