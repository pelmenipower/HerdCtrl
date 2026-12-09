//! Footer: last launch and event log toggle.
#![allow(dead_code)] // design-v1: wired in T12

use super::{
    actions::Action,
    icons::Icon,
    layout::{self, Edge},
    theme::{self, Role},
};
use eframe::egui::{Align, Layout, Rect, Ui, UiBuilder, Vec2};

#[derive(Clone, Debug, PartialEq)]
pub enum FooterStatus {
    Ready,
    Unsaved,
    Running {
        name: String,
        done: usize,
        total: usize,
    },
    Last {
        time: String,
        summary: String,
        ok: bool,
    },
}

pub struct FooterModel {
    pub status: FooterStatus,
    pub log_open: bool,
    /// Failed zones of the last launch; the retry button shows when above 0 and nothing runs.
    pub retry: usize,
}

/// The status line: dot colour roles and text. Pure so the wording is testable.
pub fn status_text(status: &FooterStatus) -> String {
    match status {
        FooterStatus::Ready => "Ready".into(),
        FooterStatus::Unsaved => "Unsaved changes".into(),
        FooterStatus::Running { name, done, total } => {
            format!("Launching {name} · {done} / {total}")
        }
        FooterStatus::Last { time, summary, .. } => format!("{time} · {summary}"),
    }
}

/// Draws the footer into `ui.max_rect()`. Returns `ToggleEventLog` and `RetryFailed`.
pub fn show(ui: &mut Ui, model: &FooterModel) -> Vec<Action> {
    let p = theme::palette(ui.ctx());
    layout::paint_panel(ui, p.bg_surface, Edge::Top);
    let rect = ui.max_rect();
    let inner = Rect::from_min_max(
        rect.min + Vec2::new(20.0, 1.0),
        rect.max - Vec2::new(20.0, 0.0),
    );
    let mut actions = Vec::new();
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.style_mut().interaction.selectable_labels = false;
            ui.spacing_mut().item_spacing.x = 8.0;
            let (dot, text) = match &model.status {
                FooterStatus::Running { .. } => (p.status_run, p.text_primary),
                FooterStatus::Unsaved => (p.status_idle, p.text_primary),
                FooterStatus::Last { ok: true, .. } => (p.status_ok, p.text_primary),
                FooterStatus::Last { ok: false, .. } => (p.status_error, p.text_primary),
                FooterStatus::Ready => (p.status_idle, p.text_muted),
            };
            theme::status_dot(ui, dot);
            ui.label(theme::text(Role::Body, status_text(&model.status)).color(text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if model.log_open {
                    "Hide event log"
                } else {
                    "Show event log"
                };
                if theme::ghost_button(ui, Some(Icon::Log), label).clicked() {
                    actions.push(Action::ToggleEventLog);
                }
                let running = matches!(model.status, FooterStatus::Running { .. });
                if model.retry > 0 && !running {
                    let label = format!("Retry {} failed", model.retry);
                    if theme::secondary_button(ui, None, &label, true).clicked() {
                        actions.push(Action::RetryFailed);
                    }
                }
            });
        },
    );
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    use egui_kittest::{kittest::Queryable, Harness};

    fn model(status: FooterStatus) -> FooterModel {
        FooterModel {
            status,
            log_open: false,
            retry: 0,
        }
    }

    fn run(
        model: FooterModel,
        interact: impl FnOnce(&mut Harness<'_, (FooterModel, Vec<Action>)>),
    ) -> Vec<Action> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(Vec2::new(1280.0, 48.0))
            .build_state(
                move |ctx, state: &mut (FooterModel, Vec<Action>)| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let actions = show(ui, &state.0);
                            state.1.extend(actions);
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
    fn status_wording() {
        assert_eq!(status_text(&FooterStatus::Ready), "Ready");
        assert_eq!(status_text(&FooterStatus::Unsaved), "Unsaved changes");
        assert_eq!(
            status_text(&FooterStatus::Running {
                name: "Writing".into(),
                done: 2,
                total: 6
            }),
            "Launching Writing · 2 / 6"
        );
        assert_eq!(
            status_text(&FooterStatus::Last {
                time: "12:04:31".into(),
                summary: "6 of 6 placed in 5.0 s".into(),
                ok: true
            }),
            "12:04:31 · 6 of 6 placed in 5.0 s"
        );
    }

    #[test]
    fn status_line_is_findable() {
        run(model(FooterStatus::Unsaved), |h| {
            h.get_by_label("Unsaved changes");
        });
        run(model(FooterStatus::Ready), |h| {
            h.get_by_label("Ready");
        });
    }

    #[test]
    fn log_toggle_follows_the_state() {
        let actions = run(model(FooterStatus::Ready), |h| {
            h.get_by_label("Show event log").click();
        });
        assert_eq!(actions, vec![Action::ToggleEventLog]);
        let open = FooterModel {
            log_open: true,
            ..model(FooterStatus::Ready)
        };
        let actions = run(open, |h| h.get_by_label("Hide event log").click());
        assert_eq!(actions, vec![Action::ToggleEventLog]);
    }

    #[test]
    fn retry_shows_after_a_run_with_failures_only() {
        let failed = FooterModel {
            retry: 2,
            ..model(FooterStatus::Last {
                time: "12:00:00".into(),
                summary: "4 of 6 placed, 2 failed in 7.3 s".into(),
                ok: false,
            })
        };
        let actions = run(failed, |h| h.get_by_label("Retry 2 failed").click());
        assert_eq!(actions, vec![Action::RetryFailed]);
        run(model(FooterStatus::Ready), |h| {
            assert!(h.query_by_label("Retry 0 failed").is_none());
        });
        let running = FooterModel {
            retry: 2,
            ..model(FooterStatus::Running {
                name: "Writing".into(),
                done: 1,
                total: 3,
            })
        };
        run(running, |h| {
            assert!(h.query_by_label("Retry 2 failed").is_none());
        });
    }
}
