//! Event log with local time and level.
#![allow(dead_code)] // design-v1: wired in T12

use std::collections::VecDeque;

use eframe::egui::{self, Color32, Sense, Stroke, Vec2};

use super::theme::{self, Palette, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Ok,
    Run,
    Err,
    Info,
}

impl Level {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Run => "RUN",
            Self::Err => "ERR",
            Self::Info => "INFO",
        }
    }

    pub fn color(self, p: &Palette) -> Color32 {
        match self {
            Self::Ok => p.status_ok,
            Self::Run => p.status_run,
            Self::Err => p.status_error,
            Self::Info => p.text_muted,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub time: String,
    pub level: Level,
    pub text: String,
}

#[derive(Default)]
pub struct EventLog {
    entries: VecDeque<Entry>,
}

impl EventLog {
    pub const CAP: usize = 500;

    pub fn push(&mut self, level: Level, text: impl Into<String>) {
        self.push_at(crate::os::clock::local_hms(), level, text);
    }

    pub fn push_at(&mut self, time: impl Into<String>, level: Level, text: impl Into<String>) {
        if self.entries.len() == Self::CAP {
            self.entries.pop_front();
        }
        self.entries.push_back(Entry {
            time: time.into(),
            level,
            text: text.into(),
        });
    }

    pub fn entries(&self) -> std::collections::vec_deque::Iter<'_, Entry> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn last(&self) -> Option<&Entry> {
        self.entries.back()
    }
}

pub const ROW: f32 = 20.0;

/// 16 + ROW × max(len, 1); layout::regions applies the 40 % cap.
pub fn wanted_height(log: &EventLog) -> f32 {
    16.0 + ROW * log.len().max(1) as f32
}

/// Fills `ui.max_rect()`; the newest entry is at the bottom and the view sticks to it.
pub fn show(ui: &mut egui::Ui, log: &EventLog) {
    let p = theme::palette(ui.ctx());
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, p.bg_surface);
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, p.border_subtle),
    );
    let mut inner =
        ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(16.0, 8.0))));
    egui::ScrollArea::vertical()
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(&mut inner, |ui| {
            for entry in log.entries() {
                row(ui, &p, entry);
            }
        });
}

fn row(ui: &mut egui::Ui, p: &Palette, entry: &Entry) {
    let color = entry.level.color(p);
    let (tag_color, text_color) = if entry.level == Level::Info {
        (p.text_muted, p.text_muted)
    } else {
        (theme::status_text(p, color), p.text_primary)
    };
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), ROW),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 3.5, color);
            ui.label(theme::text(Role::Mono, &entry.time).color(p.text_muted));
            ui.label(theme::text(Role::Mono, format!("{:<4}", entry.level.tag())).color(tag_color));
            ui.label(theme::text(Role::Mono, &entry.text).color(text_color));
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn tags_and_colors() {
        let p = theme::dark();
        let tags: Vec<_> = [Level::Ok, Level::Run, Level::Err, Level::Info]
            .map(Level::tag)
            .into();
        assert_eq!(tags, ["OK", "RUN", "ERR", "INFO"]);
        assert_eq!(Level::Ok.color(&p), p.status_ok);
        assert_eq!(Level::Run.color(&p), p.status_run);
        assert_eq!(Level::Err.color(&p), p.status_error);
        assert_eq!(Level::Info.color(&p), p.text_muted);
    }

    #[test]
    fn keeps_order_and_caps_at_500() {
        let mut log = EventLog::default();
        assert!(log.is_empty() && log.last().is_none());
        for i in 0..EventLog::CAP + 5 {
            log.push_at("00:00:00", Level::Info, format!("e{i}"));
        }
        assert_eq!(log.len(), EventLog::CAP);
        assert_eq!(log.entries().next().unwrap().text, "e5");
        assert_eq!(log.last().unwrap().text, format!("e{}", EventLog::CAP + 4));
    }

    #[test]
    fn push_stamps_the_local_time() {
        let mut log = EventLog::default();
        log.push(Level::Ok, "done");
        let e = log.last().unwrap();
        assert_eq!(e.time.len(), 8);
        assert_eq!((e.level, e.text.as_str()), (Level::Ok, "done"));
    }

    #[test]
    fn wanted_height_grows_per_row() {
        let mut log = EventLog::default();
        assert_eq!(wanted_height(&log), 36.0);
        log.push_at("t", Level::Ok, "a");
        assert_eq!(wanted_height(&log), 36.0);
        log.push_at("t", Level::Ok, "b");
        assert_eq!(wanted_height(&log), 56.0);
    }

    #[test]
    fn show_renders_rows() {
        let mut log = EventLog::default();
        log.push_at("07:05:09", Level::Err, "Terminal failed");
        let mut harness = egui_kittest::Harness::new_ui(|ui| {
            theme::install(ui.ctx());
            ui.set_max_size(Vec2::new(600.0, 100.0));
            show(ui, &log);
        });
        harness.run();
        assert!(harness.query_by_label("Terminal failed").is_some());
    }
}
