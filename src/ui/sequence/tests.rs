use super::*;
use crate::core::config::{Config, View};
use crate::core::monitor::Monitor;
use crate::ui::theme;
use egui::{Event, Pos2, Vec2};
use std::time::Duration;

struct Editor {
    context: egui::Context,
    zones: Vec<Zone>,
    selected: Option<usize>,
    rects: Vec<Rect>,
    changed: bool,
    width: f32,
    view: usize,
    time: f64,
    states: Vec<Option<ZoneState>>,
    monitors: Vec<Monitor>,
    reorder: bool,
    delete: Option<usize>,
    height: f32,
}

impl Editor {
    fn new(width: f32) -> Self {
        let zones = (0..4)
            .map(|index| {
                serde_json::from_value(serde_json::json!({
                    "name": format!("Zone {index}"), "monitor": format!("DP-{index}"),
                    "application": {"id": format!("app-{index}"), "name": format!("App {index}")},
                    "terminal_command": format!("program-{index}"), "delay_ms": index * 100,
                    "bounds": {"x": 0.0, "y": 0.0, "width": 0.5, "height": 1.0}
                }))
                .unwrap()
            })
            .collect();
        let mut editor = Self {
            context: egui::Context::default(),
            zones,
            selected: Some(1),
            rects: Vec::new(),
            changed: false,
            width,
            view: 0,
            time: 0.0,
            states: Vec::new(),
            monitors: Vec::new(),
            reorder: true,
            delete: None,
            height: 400.0,
        };
        crate::ui::theme::install(&editor.context);
        editor.frame(Vec::new());
        editor.frame(Vec::new());
        editor
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.02;
        let _ = self.context.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(self.width, self.height),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let (output, rects) = show_list(
                        ui,
                        self.view,
                        &mut self.zones,
                        &mut self.selected,
                        &self.states,
                        &self.monitors,
                        self.reorder,
                    );
                    self.changed |= output.changed;
                    self.delete = self.delete.or(output.delete);
                    self.rects = rects;
                });
            },
        );
    }

    fn pointer(&mut self, pos: Pos2, pressed: Option<bool>) {
        let mut events = vec![Event::PointerMoved(pos)];
        if let Some(pressed) = pressed {
            events.push(Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        self.frame(events);
    }

    fn drag(&mut self, from: usize, target: Pos2) {
        self.pointer(self.rects[from].center(), Some(true));
        self.pointer(target, None);
        self.frame(Vec::new());
        assert!(!self.changed, "no reorder before release");
        self.pointer(target, Some(false));
        self.frame(Vec::new());
    }

    fn names(&self) -> Vec<&str> {
        self.zones.iter().map(|zone| zone.name.as_str()).collect()
    }
}

#[test]
fn pointer_drag_reorders_right_preserves_selected_zone_and_saved_assignments() {
    let mut editor = Editor::new(800.0);
    let original: Vec<_> = editor
        .zones
        .iter()
        .map(|zone| serde_json::to_value(zone).unwrap())
        .collect();
    let target = editor.rects[3].center_bottom() - Vec2::new(0.0, 2.0);
    editor.drag(1, target);
    assert!(editor.changed);
    assert_eq!(editor.names(), ["Zone 0", "Zone 2", "Zone 3", "Zone 1"]);
    assert_eq!(editor.selected, Some(3));
    let config = Config {
        views: vec![View {
            name: "Work".into(),
            hotkey: "Super+KeyD".into(),
            zones: editor.zones,
        }],
    };
    let restored: Config = serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
    for (zone, original_index) in restored.views[0].zones.iter().zip([0, 2, 3, 1]) {
        assert_eq!(
            serde_json::to_value(zone).unwrap(),
            original[original_index]
        );
    }
    assert_eq!(restored.views[0].hotkey, "Super+KeyD");
}

#[test]
fn pointer_drag_up_preserves_other_selection() {
    let mut editor = Editor::new(230.0);
    assert!(
        editor.rects[3].top() > editor.rects[0].top(),
        "{:?}",
        editor.rects
    );
    let target = editor.rects[0].center_top() + Vec2::new(0.0, 2.0);
    editor.drag(3, target);
    assert!(editor.changed);
    assert_eq!(editor.names(), ["Zone 3", "Zone 0", "Zone 1", "Zone 2"]);
    assert_eq!(editor.selected, Some(2));
}

#[test]
fn clicking_selects_without_reordering_and_outside_drop_cancels() {
    let mut editor = Editor::new(800.0);
    let position = editor.rects[2].center();
    editor.pointer(position, Some(true));
    editor.pointer(position, Some(false));
    assert_eq!(editor.selected, Some(2));
    assert!(!editor.changed);
    editor.drag(2, Pos2::new(500.0, 300.0));
    assert!(!editor.changed);
    assert_eq!(editor.names(), ["Zone 0", "Zone 1", "Zone 2", "Zone 3"]);
    assert!(!egui::DragAndDrop::has_any_payload(&editor.context));
}

#[test]
fn escape_cancels_and_drag_cannot_reorder_another_view() {
    let mut editor = Editor::new(800.0);
    editor.pointer(editor.rects[0].center(), Some(true));
    let target = editor.rects[3].center_bottom() - Vec2::new(0.0, 2.0);
    editor.pointer(target, None);
    editor.frame(Vec::new());
    editor.frame(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    editor.pointer(target, Some(false));
    assert!(!editor.changed);
    egui::DragAndDrop::set_payload(
        &editor.context,
        ZoneDrag {
            view: 42,
            source: 0,
        },
    );
    editor.pointer(target, Some(false));
    assert!(!editor.changed);
}

#[test]
fn selected_neighbor_follows_identity_and_adjacent_drop_is_noop() {
    let mut editor = Editor::new(800.0);
    assert!(reorder(&mut editor.zones, &mut editor.selected, 0, 4));
    assert_eq!(editor.selected, Some(0));
    assert!(!reorder(&mut editor.zones, &mut editor.selected, 0, 1));
    assert!(!reorder(&mut editor.zones, &mut editor.selected, 99, 0));
}

fn key(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn rows_are_32_px_high_without_gaps_below_a_40_px_header() {
    let editor = Editor::new(800.0);
    assert!(editor.rects.iter().all(|rect| rect.height() == 32.0));
    assert_eq!(editor.rects[1].top() - editor.rects[0].top(), 32.0);
    assert_eq!(editor.rects[0].top(), editor.rects[0].top().max(40.0));
}

#[test]
fn drag_is_locked_while_a_launch_runs_but_clicking_still_selects() {
    let mut editor = Editor::new(800.0);
    editor.reorder = false;
    let target = editor.rects[3].center_bottom() - Vec2::new(0.0, 2.0);
    editor.drag(0, target);
    assert!(!editor.changed);
    assert_eq!(editor.names(), ["Zone 0", "Zone 1", "Zone 2", "Zone 3"]);
    assert!(!egui::DragAndDrop::has_any_payload(&editor.context));
    let position = editor.rects[2].center();
    editor.pointer(position, Some(true));
    editor.pointer(position, Some(false));
    assert_eq!(editor.selected, Some(2));
}

#[test]
fn delete_on_the_focused_row_requests_deletion() {
    let mut editor = Editor::new(800.0);
    editor.frame(vec![key(egui::Key::Delete)]);
    assert_eq!(editor.delete, None, "no focus yet");
    let position = editor.rects[2].center();
    editor.pointer(position, Some(true));
    editor.pointer(position, Some(false));
    editor.frame(vec![key(egui::Key::Delete)]);
    assert_eq!(editor.delete, Some(2));
    assert_eq!(editor.zones.len(), 4, "the caller confirms and deletes");
}

#[test]
fn rows_render_states_and_monitors_without_panicking() {
    let mut editor = Editor::new(800.0);
    editor.monitors = vec![Monitor {
        name: "DP-1".into(),
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
        scale: 1.0,
        work_area: None,
    }];
    editor.states = vec![
        None,
        Some(ZoneState::Waiting),
        Some(ZoneState::Placing),
        Some(ZoneState::Placed {
            reused: false,
            after: Duration::from_millis(900),
        }),
    ];
    editor.frame(Vec::new());
    editor.states[3] = Some(ZoneState::Failed("boom".into()));
    editor.frame(Vec::new());
}

#[test]
fn application_cell_names_the_app_the_program_or_the_missing_choice() {
    let mut zone: Zone = serde_json::from_value(serde_json::json!({
        "name": "Z", "monitor": "DP-5",
        "bounds": {"x": 0.0, "y": 0.0, "width": 0.5, "height": 1.0}
    }))
    .unwrap();
    assert_eq!(
        application_label(&zone),
        ("Choose an app".to_string(), None, false)
    );
    zone.terminal_command = " herdr ".into();
    assert_eq!(
        application_label(&zone),
        ("Custom command".to_string(), None, true)
    );
    zone.application = Some(
        serde_json::from_value(serde_json::json!({"id": "term", "name": "Terminal"})).unwrap(),
    );
    assert_eq!(
        application_label(&zone),
        ("Terminal".to_string(), Some("herdr".to_string()), true)
    );
}

#[test]
fn display_cell_numbers_connected_displays_and_flags_missing_ones() {
    let monitor = |name: &str| Monitor {
        name: name.into(),
        x: 0,
        y: 0,
        width: 1,
        height: 1,
        scale: 1.0,
        work_area: None,
    };
    let editor = Editor::new(800.0);
    let mut zone = editor.zones[0].clone();
    zone.monitor = "DP-5".into();
    let monitors = [monitor("HDMI-1"), monitor("DP-5")];
    assert_eq!(display_label(&zone, &monitors), Some("2 · DP-5".into()));
    assert_eq!(display_label(&zone, &monitors[..1]), None);
}

#[test]
fn rows_scroll_when_the_table_is_shorter_than_its_rows() {
    let mut editor = Editor::new(800.0);
    let template = serde_json::to_value(&editor.zones[0]).unwrap();
    editor.zones = (0..10)
        .map(|_| serde_json::from_value(template.clone()).unwrap())
        .collect();
    editor.height = 200.0;
    editor.selected = Some(0);
    editor.frame(Vec::new());
    editor.frame(Vec::new());
    assert!(editor.rects[9].top() >= 200.0, "row 10 starts out of view");
    // Selecting the last row scrolls it into the visible table.
    editor.selected = Some(9);
    for _ in 0..60 {
        editor.frame(Vec::new());
    }
    assert!(
        editor.rects[9].bottom() <= 200.0 + 1.0,
        "{:?}",
        editor.rects[9]
    );
    let center = editor.rects[9].center();
    editor.selected = None;
    editor.pointer(center, Some(true));
    editor.pointer(center, Some(false));
    assert_eq!(editor.selected, Some(9));
}

#[test]
fn placing_text_reads_on_the_ground_in_every_state_and_theme() {
    let states = [
        ZoneState::Waiting,
        ZoneState::Placing,
        ZoneState::Placed {
            reused: false,
            after: Duration::ZERO,
        },
        ZoneState::Failed("x".into()),
    ];
    for p in [theme::dark(), theme::light()] {
        for state in &states {
            let shown = theme::status_text(&p, status_color(&p, state));
            assert!(theme::contrast(shown, p.bg_base) >= 4.5, "{}", state.word());
        }
        assert_eq!(status_color(&p, &ZoneState::Placing), p.status_run);
    }
}
