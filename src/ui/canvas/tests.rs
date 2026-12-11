use super::*;

struct Editor {
    context: egui::Context,
    canvas: Canvas,
    view: View,
    selected: Option<usize>,
    time: f64,
    monitors: Vec<Monitor>,
}

impl Editor {
    fn new() -> Self {
        let mut editor = Self {
            context: egui::Context::default(),
            canvas: Canvas::default(),
            view: View {
                name: "Editor acceptance".into(),
                hotkey: String::new(),
                zones: Vec::new(),
            },
            selected: None,
            time: 0.0,
            monitors: vec![Monitor {
                name: "DP-1".into(),
                x: -1920,
                y: -200,
                width: 1920,
                height: 1080,
                scale: 1.5,
                work_area: None,
            }],
        };
        crate::ui::theme::install(&editor.context);
        editor.frame(Vec::new());
        editor
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        self.time += 0.02;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 600.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let _ = self.context.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                // The pointer scripts below were written for a 310 px high canvas.
                let width = ui.available_width();
                ui.allocate_ui(Vec2::new(width, 314.0), |ui| {
                    self.canvas
                        .show(ui, &self.monitors, &mut self.view, &mut self.selected);
                });
            });
        });
    }

    fn pointer(&mut self, x: f32, y: f32, pressed: Option<bool>) {
        let pos = Pos2::new(x, y);
        let mut events = vec![egui::Event::PointerMoved(pos)];
        if let Some(pressed) = pressed {
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        self.frame(events);
    }

    fn draw(&mut self, intermediate: Pos2) {
        self.canvas.drawing = true;
        self.frame(Vec::new());
        self.pointer(350.0, 100.0, Some(true));
        self.pointer(intermediate.x, intermediate.y, None);
        self.pointer(600.0, 220.0, None);
        self.pointer(600.0, 220.0, Some(false));
        self.frame(Vec::new());
    }
}

fn values(bounds: Bounds) -> [f32; 4] {
    [bounds.x, bounds.y, bounds.width, bounds.height]
}

#[test]
fn drawing_preserves_press_origin_independent_of_pointer_sampling() {
    let mut first = Editor::new();
    first.draw(Pos2::new(370.0, 120.0));
    let mut second = Editor::new();
    second.draw(Pos2::new(400.0, 150.0));
    assert_eq!(first.view.zones.len(), 1);
    assert_eq!(second.view.zones.len(), 1);
    assert_eq!(
        values(first.view.zones[0].bounds),
        values(second.view.zones[0].bounds)
    );
    assert!(first.view.zones[0].bounds.valid());
    assert_eq!(first.selected, Some(0));
    assert!(!first.canvas.drawing);
}

#[test]
fn moving_clamps_zone_to_monitor_without_resizing() {
    let mut editor = Editor::new();
    editor.draw(Pos2::new(370.0, 120.0));
    let original = editor.view.zones[0].bounds;
    editor.pointer(450.0, 160.0, Some(true));
    editor.pointer(470.0, 180.0, None);
    editor.pointer(950.0, 550.0, None);
    editor.pointer(950.0, 550.0, Some(false));
    let moved = editor.view.zones[0].bounds;
    assert!(moved.x > original.x && moved.y > original.y);
    assert_eq!(moved.width, original.width);
    assert_eq!(moved.height, original.height);
    assert!(moved.valid());
    assert!((moved.x + moved.width - 1.0).abs() < 0.00001);
    assert!((moved.y + moved.height - 1.0).abs() < 0.00001);
}

#[test]
fn resizing_keeps_origin_and_changes_dimensions() {
    let mut editor = Editor::new();
    editor.draw(Pos2::new(370.0, 120.0));
    let original = editor.view.zones[0].bounds;
    editor.pointer(595.0, 215.0, Some(true));
    editor.pointer(610.0, 230.0, None);
    editor.pointer(650.0, 260.0, None);
    editor.pointer(650.0, 260.0, Some(false));
    let resized = editor.view.zones[0].bounds;
    assert_eq!(resized.x, original.x);
    assert_eq!(resized.y, original.y);
    assert!(resized.width > original.width);
    assert!(resized.height > original.height);
    assert!(resized.valid());
}

#[test]
fn drawing_outside_monitor_clamps_the_finished_zone() {
    let mut editor = Editor::new();
    editor.canvas.drawing = true;
    editor.frame(Vec::new());
    editor.pointer(350.0, 100.0, Some(true));
    editor.pointer(370.0, 120.0, None);
    editor.pointer(950.0, 550.0, None);
    editor.pointer(950.0, 550.0, Some(false));
    assert_eq!(editor.view.zones.len(), 1);
    let bounds = editor.view.zones[0].bounds;
    assert!(bounds.valid());
    assert!((bounds.x + bounds.width - 1.0).abs() < 0.00001);
    assert!((bounds.y + bounds.height - 1.0).abs() < 0.00001);
    assert!(!editor.canvas.drawing);
}

#[test]
fn imprecise_adjacent_draws_dock_without_overlap_and_resize_cannot_cross_neighbour() {
    let mut editor = Editor::new();
    let area = Rect::from_min_size(Pos2::new(8.0, 8.0), Vec2::new(984.0, 310.0));
    let screen = preview_screens(area, &editor.monitors)[0].1;
    let (left, top, width, height) = (screen.left(), screen.top(), screen.width(), screen.height());
    editor.canvas.drawing = true;
    editor.frame(Vec::new());
    editor.pointer(left + 2.0, top + 2.0, Some(true));
    editor.pointer(left + width * 0.5 + 4.0, top + height - 2.0, None);
    editor.pointer(left + width * 0.5 + 4.0, top + height - 2.0, Some(false));
    editor.canvas.drawing = true;
    editor.frame(Vec::new());
    editor.pointer(left + width * 0.5 + 3.0, top + 2.0, Some(true));
    editor.pointer(left + width - 2.0, top + height - 2.0, None);
    editor.pointer(left + width - 2.0, top + height - 2.0, Some(false));
    assert_eq!(editor.view.zones.len(), 2);
    assert_eq!(values(editor.view.zones[0].bounds), [0.0, 0.0, 0.5, 1.0]);
    assert_eq!(values(editor.view.zones[1].bounds), [0.5, 0.0, 0.5, 1.0]);
    editor.pointer(left + width * 0.5 - 5.0, top + height - 5.0, Some(true));
    editor.pointer(left + width * 0.7, top + height - 5.0, None);
    editor.pointer(left + width * 0.7, top + height - 5.0, Some(false));
    assert!(!has_overlaps(&editor.view));
    assert_eq!(editor.view.zones[0].bounds.width, 0.5);
}

#[test]
fn slow_drag_can_leave_a_snap_line_without_sticking_or_changing_size() {
    let mut editor = Editor::new();
    editor.draw(Pos2::new(370.0, 120.0));
    editor.view.zones[0].bounds = Bounds {
        x: 0.5,
        y: 0.25,
        width: 0.25,
        height: 0.5,
    };
    editor.frame(Vec::new());
    editor.pointer(530.0, 150.0, Some(true));
    for x in (532..=550).step_by(2) {
        editor.pointer(x as f32, 150.0, None);
    }
    editor.pointer(550.0, 150.0, Some(false));
    let result = editor.view.zones[0].bounds;
    assert!(
        result.x > 0.53,
        "Drag stuck to the original guide: {}",
        result.x
    );
    assert_eq!((result.width, result.height), (0.25, 0.5));
}

#[test]
fn align_edges_repairs_existing_overlap_without_changing_assignments() {
    let mut editor = Editor::new();
    editor.draw(Pos2::new(370.0, 120.0));
    editor.view.zones[0].bounds = Bounds {
        x: 0.0,
        y: 0.0,
        width: 0.52616876,
        height: 1.0,
    };
    editor.view.zones[0].command = "keep this command".into();
    let mut right = editor.view.zones[0].clone();
    right.name = "Right".into();
    right.bounds = Bounds {
        x: 0.50520825,
        y: 0.0,
        width: 0.49479175,
        height: 1.0,
    };
    editor.view.zones.push(right);
    // Same four-monitor preview scale as the user's canvas.
    editor
        .canvas
        .sizes
        .insert("DP-1".into(), Vec2::new(205.0, 130.0));
    assert!(has_overlaps(&editor.view));
    assert!(editor.canvas.align(&mut editor.view));
    assert!(!has_overlaps(&editor.view));
    assert_eq!(values(editor.view.zones[0].bounds), [0.0, 0.0, 0.5, 1.0]);
    assert_eq!(values(editor.view.zones[1].bounds), [0.5, 0.0, 0.5, 1.0]);
    assert!(editor
        .view
        .zones
        .iter()
        .all(|zone| zone.command == "keep this command"));
    assert_eq!(editor.view.zones[1].name, "Right");
}

impl Editor {
    fn multi_monitor() -> Self {
        let mut editor = Self::new();
        editor.draw(Pos2::new(370.0, 120.0));
        editor.monitors = vec![
            Monitor {
                name: "DP-1".into(),
                x: -1920,
                y: -1080,
                width: 1920,
                height: 1080,
                scale: 1.5,
                work_area: None,
            },
            Monitor {
                name: "DP-2".into(),
                x: 0,
                y: -1080,
                width: 2560,
                height: 1440,
                scale: 2.0,
                work_area: None,
            },
            Monitor {
                name: "DP-3".into(),
                x: -1920,
                y: 800,
                width: 1920,
                height: 1200,
                scale: 1.0,
                work_area: None,
            },
        ];
        editor.view.zones[0].bounds = Bounds {
            x: 0.0,
            y: 0.0,
            width: 0.5,
            height: 0.5,
        };
        editor.view.zones[0].command = "keep program".into();
        editor.view.zones[0].application = Some(crate::core::config::Application {
            id: "org.gnome.Ptyxis".into(),
            name: "Terminal".into(),
        });
        editor.view.zones[0].terminal_command = "herdr".into();
        editor.view.zones[0].delay_ms = 200;
        editor.frame(Vec::new());
        editor
    }

    fn screen(&self, name: &str) -> Rect {
        // Fixed 1000x600 test surface: the canvas is 984x310 at (8,8).
        let area = Rect::from_min_size(Pos2::new(8.0, 8.0), Vec2::new(984.0, 310.0));
        preview_screens(area, &self.monitors)
            .into_iter()
            .find(|(monitor, _)| monitor.name == name)
            .unwrap()
            .1
    }

    fn transfer(&mut self, source: &str, target: &str) {
        let from = self.screen(source).lerp_inside(Vec2::splat(0.25));
        let to = self.screen(target).lerp_inside(Vec2::splat(0.75));
        self.pointer(from.x, from.y, Some(true));
        self.pointer(to.x, to.y, None);
        self.pointer(to.x, to.y, Some(false));
        self.frame(Vec::new());
    }
}

#[test]
fn zone_moves_between_monitors_in_both_directions_and_persists_connector() {
    let mut editor = Editor::multi_monitor();
    let mut metadata = serde_json::to_value(&editor.view.zones[0]).unwrap();
    metadata.as_object_mut().unwrap().remove("monitor");
    metadata.as_object_mut().unwrap().remove("bounds");
    editor.transfer("DP-1", "DP-2");
    let mut moved_metadata = serde_json::to_value(&editor.view.zones[0]).unwrap();
    moved_metadata.as_object_mut().unwrap().remove("monitor");
    moved_metadata.as_object_mut().unwrap().remove("bounds");
    assert_eq!(moved_metadata, metadata);
    assert_eq!(editor.view.zones.len(), 1);
    assert_eq!(editor.view.zones[0].monitor, "DP-2");
    assert_eq!(values(editor.view.zones[0].bounds), [0.5, 0.5, 0.5, 0.5]);
    assert_eq!(editor.selected, Some(0));
    // Grab the moved zone at its center and return onto the earlier-rendered monitor.
    let from = editor.screen("DP-2").lerp_inside(Vec2::splat(0.75));
    let to = editor.screen("DP-1").lerp_inside(Vec2::splat(0.25));
    editor.pointer(from.x, from.y, Some(true));
    editor.pointer(to.x, to.y, None);
    editor.pointer(to.x, to.y, Some(false));
    assert_eq!(editor.view.zones[0].monitor, "DP-1");
    assert_eq!(values(editor.view.zones[0].bounds), [0.0, 0.0, 0.5, 0.5]);
    assert_eq!(editor.view.zones[0].command, "keep program");
    let saved = serde_json::to_string(&editor.view).unwrap();
    let restored: View = serde_json::from_str(&saved).unwrap();
    assert_eq!(restored.zones[0].monitor, "DP-1");
    assert_eq!(values(restored.zones[0].bounds), [0.0, 0.0, 0.5, 0.5]);
}

#[test]
fn transfer_crosses_monitor_gaps_and_works_with_snapping_disabled() {
    let mut editor = Editor::multi_monitor();
    editor.canvas.snap_enabled = false;
    editor.transfer("DP-1", "DP-3");
    assert_eq!(editor.view.zones[0].monitor, "DP-3");
    let bounds = editor.view.zones[0].bounds;
    assert!(bounds.valid());
    assert_eq!((bounds.width, bounds.height), (0.5, 0.5));
    assert!((bounds.x - 0.5).abs() < 0.00001 && (bounds.y - 0.5).abs() < 0.00001);
}

#[test]
fn occupied_monitor_rejects_transfer_and_escape_restores_original_monitor() {
    let mut editor = Editor::multi_monitor();
    let mut occupied = editor.view.zones[0].clone();
    occupied.monitor = "DP-2".into();
    occupied.bounds = Bounds {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
    };
    editor.view.zones.push(occupied);
    editor.frame(Vec::new());
    editor.transfer("DP-1", "DP-2");
    assert_eq!(editor.view.zones[0].monitor, "DP-1");
    assert!(!has_overlaps(&editor.view));
    assert!(editor
        .canvas
        .feedback
        .as_deref()
        .unwrap()
        .contains("No free space"));
    let from = editor.screen("DP-1").lerp_inside(Vec2::splat(0.25));
    let to = editor.screen("DP-3").lerp_inside(Vec2::splat(0.75));
    editor.pointer(from.x, from.y, Some(true));
    editor.pointer(to.x, to.y, None);
    editor.frame(Vec::new());
    assert_eq!(editor.view.zones[0].monitor, "DP-3");
    editor.frame(vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    editor.pointer(to.x, to.y, Some(false));
    assert_eq!(editor.view.zones[0].monitor, "DP-1");
    assert_eq!(values(editor.view.zones[0].bounds), [0.0, 0.0, 0.5, 0.5]);
}

#[test]
fn transfer_docks_in_free_space_beside_target_monitor_zone() {
    let mut editor = Editor::multi_monitor();
    editor.view.zones[0].bounds.height = 1.0;
    let mut neighbour = editor.view.zones[0].clone();
    neighbour.monitor = "DP-2".into();
    neighbour.bounds.x = 0.5;
    editor.view.zones.push(neighbour);
    editor.frame(Vec::new());
    editor.transfer("DP-1", "DP-2");
    assert_eq!(editor.view.zones[0].monitor, "DP-2");
    assert_eq!(values(editor.view.zones[0].bounds), [0.0, 0.0, 0.5, 1.0]);
    assert_eq!(values(editor.view.zones[1].bounds), [0.5, 0.0, 0.5, 1.0]);
    assert!(!has_overlaps(&editor.view));
}

#[test]
fn monitor_captions_have_separate_space_without_distorting_screens() {
    let monitors = vec![
        Monitor {
            name: "Portrait".into(),
            x: -1080,
            y: 0,
            width: 1080,
            height: 1920,
            scale: 1.5,
            work_area: None,
        },
        Monitor {
            name: "Top".into(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
            work_area: None,
        },
        Monitor {
            name: "Bottom".into(),
            x: 0,
            y: 1080,
            width: 1920,
            height: 1080,
            scale: 2.0,
            work_area: None,
        },
    ];
    let area = Rect::from_min_size(Pos2::new(8.0, 8.0), Vec2::new(984.0, 310.0));
    let screens = preview_screens(area, &monitors);
    for (monitor, screen) in &screens {
        let caption = monitor_caption(*screen);
        assert!(area.contains_rect(caption));
        assert!(area.contains_rect(*screen));
        assert!(
            (screen.aspect_ratio() - monitor.width as f32 / monitor.height as f32).abs() < 0.00001
        );
        for (_, other) in &screens {
            assert!(
                !caption.intersects(*other),
                "caption overlaps editable screen"
            );
        }
        let full_zone = zone_rect(
            *screen,
            Bounds {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: 1.0,
            },
        );
        assert_eq!(full_zone, *screen);
    }
}

#[test]
fn monitor_label_steps_down_until_it_fits() {
    let measure = |text: &str| text.chars().count() as f32 * 6.0;
    assert_eq!(
        monitor_label(2, "DP-5", 1920, 1200, 500.0, measure),
        "2 · DP-5 · 1920 × 1200"
    );
    assert_eq!(
        monitor_label(2, "DP-5", 1920, 1200, 100.0, measure),
        "2 · DP-5"
    );
    assert_eq!(monitor_label(2, "DP-5", 1920, 1200, 20.0, measure), "2");
    assert_eq!(monitor_label(2, "DP-5", 1920, 1200, 1.0, measure), "2");
}

#[test]
fn preview_uses_the_height() {
    let monitor = |name: &str, y: i32| Monitor {
        name: name.into(),
        x: 0,
        y,
        width: 1920,
        height: 1080,
        scale: 1.0,
        work_area: None,
    };
    let monitors = [monitor("Top", 0), monitor("Bottom", 1080)];
    let area = Rect::from_min_size(Pos2::new(8.0, 8.0), Vec2::new(984.0, 400.0));
    let screens = preview_screens(area, &monitors);
    let top = screens
        .iter()
        .map(|(_, r)| r.top())
        .fold(f32::MAX, f32::min)
        - 18.0;
    let bottom = screens
        .iter()
        .map(|(_, r)| r.bottom())
        .fold(f32::MIN, f32::max);
    assert!(area.contains_rect(Rect::from_min_max(
        Pos2::new(area.left(), top),
        Pos2::new(area.right(), bottom)
    )));
    assert!(bottom - top >= 0.9 * area.height(), "{}", bottom - top);
}

fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds {
    Bounds {
        x,
        y,
        width,
        height,
    }
}

fn near(actual: Bounds, expected: [f32; 4]) {
    for (a, e) in values(actual).into_iter().zip(expected) {
        assert!((a - e).abs() < 0.00001, "{actual:?} != {expected:?}");
    }
}

#[test]
fn nudge_moves_by_one_step_in_every_direction() {
    let zone = bounds(0.1, 0.2, 0.3, 0.4);
    near(
        nudge(zone, Key::ArrowRight, false, 0.01),
        [0.11, 0.2, 0.3, 0.4],
    );
    near(
        nudge(zone, Key::ArrowLeft, false, 0.01),
        [0.09, 0.2, 0.3, 0.4],
    );
    near(
        nudge(zone, Key::ArrowDown, false, 0.01),
        [0.1, 0.21, 0.3, 0.4],
    );
    near(
        nudge(zone, Key::ArrowUp, false, 0.01),
        [0.1, 0.19, 0.3, 0.4],
    );
    near(nudge(zone, Key::Enter, false, 0.01), values(zone));
}

#[test]
fn nudge_stops_at_the_edges_of_the_work_area() {
    let half = |x, y, key| nudge(bounds(x, y, 0.5, 0.5), key, false, 0.01);
    near(half(0.0, 0.0, Key::ArrowLeft), [0.0, 0.0, 0.5, 0.5]);
    near(half(0.0, 0.0, Key::ArrowUp), [0.0, 0.0, 0.5, 0.5]);
    near(half(0.5, 0.5, Key::ArrowRight), [0.5, 0.5, 0.5, 0.5]);
    near(half(0.5, 0.5, Key::ArrowDown), [0.5, 0.5, 0.5, 0.5]);
}

#[test]
fn nudge_with_shift_resizes_and_keeps_the_origin() {
    let zone = bounds(0.1, 0.2, 0.3, 0.4);
    near(
        nudge(zone, Key::ArrowRight, true, 0.01),
        [0.1, 0.2, 0.31, 0.4],
    );
    near(
        nudge(zone, Key::ArrowLeft, true, 0.01),
        [0.1, 0.2, 0.29, 0.4],
    );
    near(
        nudge(zone, Key::ArrowDown, true, 0.01),
        [0.1, 0.2, 0.3, 0.41],
    );
    near(nudge(zone, Key::ArrowUp, true, 0.01), [0.1, 0.2, 0.3, 0.39]);
}

#[test]
fn nudge_resize_keeps_the_minimum_and_the_work_area() {
    let tiny = bounds(0.2, 0.2, 0.01, 0.01);
    near(
        nudge(tiny, Key::ArrowLeft, true, 0.01),
        [0.2, 0.2, 0.01, 0.01],
    );
    near(
        nudge(tiny, Key::ArrowUp, true, 0.01),
        [0.2, 0.2, 0.01, 0.01],
    );
    let corner = bounds(0.5, 0.5, 0.5, 0.5);
    near(
        nudge(corner, Key::ArrowRight, true, 0.01),
        [0.5, 0.5, 0.5, 0.5],
    );
    near(
        nudge(corner, Key::ArrowDown, true, 0.01),
        [0.5, 0.5, 0.5, 0.5],
    );
}

const SIZE: Vec2 = Vec2::new(400.0, 300.0);

#[test]
fn key_step_without_snapping_is_the_plain_nudge() {
    let zone = bounds(0.25, 0.1, 0.2, 0.2);
    let moved = key_step(zone, Key::ArrowRight, false, false, &[], SIZE, false).unwrap();
    near(moved, [0.26, 0.1, 0.2, 0.2]);
    // Alt bypasses snapping, too.
    let moved = key_step(zone, Key::ArrowRight, false, true, &[], SIZE, true).unwrap();
    near(moved, [0.26, 0.1, 0.2, 0.2]);
    let at_edge = bounds(0.0, 0.0, 0.5, 0.5);
    assert!(key_step(at_edge, Key::ArrowLeft, false, true, &[], SIZE, true).is_none());
}

#[test]
fn key_step_is_not_held_back_by_a_snap_line() {
    // x = 0.25 is a grid line; a step of 1 % is inside the snap range.
    let zone = bounds(0.25, 0.1, 0.2, 0.2);
    let moved = key_step(zone, Key::ArrowRight, false, false, &[], SIZE, true).unwrap();
    near(moved, [0.26, 0.1, 0.2, 0.2]);
    let grown = key_step(zone, Key::ArrowRight, true, false, &[], SIZE, true).unwrap();
    assert!(grown.width > zone.width);
}

#[test]
fn key_step_never_pushes_into_a_neighbour() {
    let zone = bounds(0.25, 0.1, 0.2, 0.2);
    let neighbour = bounds(0.45, 0.0, 0.3, 1.0);
    for shift in [false, true] {
        let result = key_step(
            zone,
            Key::ArrowRight,
            shift,
            false,
            &[neighbour],
            SIZE,
            true,
        );
        assert!(result.is_none_or(|next| !docking::overlaps(next, neighbour)));
    }
}

#[test]
fn resizing_any_corner_keeps_the_opposite_corner() {
    let zone = bounds(0.4, 0.4, 0.2, 0.2);
    let drag = |corner, dx, dy| resize_corner(corner, zone, Vec2::new(dx, dy), &[], SIZE, false);
    near(drag(Corner::Nw, -0.1, -0.1).unwrap(), [0.3, 0.3, 0.3, 0.3]);
    near(drag(Corner::Ne, 0.1, -0.1).unwrap(), [0.4, 0.3, 0.3, 0.3]);
    near(drag(Corner::Sw, -0.1, 0.1).unwrap(), [0.3, 0.4, 0.3, 0.3]);
    near(drag(Corner::Se, 0.1, 0.1).unwrap(), [0.4, 0.4, 0.3, 0.3]);
    // Shrinking works from every corner as well.
    near(
        drag(Corner::Nw, 0.05, 0.05).unwrap(),
        [0.45, 0.45, 0.15, 0.15],
    );
    near(
        drag(Corner::Se, -0.05, -0.05).unwrap(),
        [0.4, 0.4, 0.15, 0.15],
    );
}

#[test]
fn resizing_a_corner_stays_in_the_work_area_and_above_the_minimum() {
    let zone = bounds(0.4, 0.4, 0.2, 0.2);
    near(
        resize_corner(Corner::Se, zone, Vec2::splat(5.0), &[], SIZE, false).unwrap(),
        [0.4, 0.4, 0.6, 0.6],
    );
    near(
        resize_corner(Corner::Nw, zone, Vec2::splat(-5.0), &[], SIZE, false).unwrap(),
        [0.0, 0.0, 0.6, 0.6],
    );
    near(
        resize_corner(Corner::Nw, zone, Vec2::splat(0.199), &[], SIZE, false).unwrap(),
        [0.59, 0.59, 0.01, 0.01],
    );
}

#[test]
fn resizing_a_corner_with_snapping_cannot_cross_a_neighbour() {
    let zone = bounds(0.4, 0.4, 0.2, 0.2);
    let neighbour = bounds(0.0, 0.0, 0.3, 1.0);
    let delta = Vec2::new(-0.3, 0.0);
    let next = resize_corner(Corner::Nw, zone, delta, &[neighbour], SIZE, true).unwrap();
    assert!(!docking::overlaps(next, neighbour));
    assert!((next.x + next.width - 0.6).abs() < 0.00001);
}

fn look(active: bool, overlap: bool, state: Option<&ZoneState>) -> ZoneLook {
    let motion = theme::Motion::FULL;
    zone_look(&theme::dark(), 0.0, motion, active, overlap, state)
}

fn placed() -> ZoneState {
    ZoneState::Placed {
        reused: false,
        after: std::time::Duration::ZERO,
    }
}

#[test]
fn idle_and_selected_zones_look_as_designed() {
    let p = theme::dark();
    let idle = look(false, false, None);
    assert_eq!(
        (idle.fill, idle.edge, idle.width),
        (p.bg_raised, p.border_strong, 1.0)
    );
    assert!(!idle.dashed && idle.caption.is_none());
    let selected = look(true, false, None);
    assert_eq!(
        (selected.fill, selected.edge, selected.width),
        (p.accent_soft, p.accent, 2.0)
    );
}

#[test]
fn launch_states_decide_border_fill_and_word() {
    let p = theme::dark();
    let waiting = look(false, false, Some(&ZoneState::Waiting));
    assert!(waiting.dashed);
    assert_eq!(
        (waiting.fill, waiting.edge, waiting.width),
        (Color32::TRANSPARENT, p.border_strong, 1.0)
    );
    assert_eq!(waiting.caption.unwrap().text, "Waiting");

    let placing = look(false, false, Some(&ZoneState::Placing));
    assert_eq!((placing.edge, placing.width), (p.accent, 2.0));
    assert_eq!(
        placing.fill,
        theme::pulse_fill(&p, 0.0, theme::Motion::FULL)
    );
    assert_eq!(placing.caption.unwrap().text, "placing…");

    let done = look(false, false, Some(&placed()));
    assert_eq!(
        (done.fill, done.edge, done.width),
        (p.status_ok_soft, p.status_ok, 2.0)
    );
    let caption = done.caption.unwrap();
    assert_eq!(
        (caption.icon, caption.text.as_str()),
        (Some(Icon::Check), "Placed")
    );

    let failed = look(false, false, Some(&ZoneState::Failed("Disk full".into())));
    assert_eq!(
        (failed.fill, failed.edge, failed.width),
        (p.status_error_soft, p.status_error, 2.0)
    );
    let caption = failed.caption.unwrap();
    assert_eq!(
        (caption.icon, caption.text.as_str(), caption.color),
        (Some(Icon::Error), "Disk full", p.text_danger)
    );

    let abort = ZoneState::Failed(crate::core::launcher::ABORTED.into());
    let aborted = look(false, false, Some(&abort));
    assert_eq!(aborted.caption.unwrap().text, "Aborted");
}

#[test]
fn the_six_states_are_told_apart() {
    let states = [
        look(false, false, None),
        look(true, false, None),
        look(false, false, Some(&ZoneState::Waiting)),
        look(false, false, Some(&ZoneState::Placing)),
        look(false, false, Some(&placed())),
        look(false, false, Some(&ZoneState::Failed("x".into()))),
    ];
    for (i, a) in states.iter().enumerate() {
        for b in &states[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn selection_adds_to_a_launch_state_without_replacing_it() {
    assert_eq!(
        look(true, false, Some(&placed())),
        look(false, false, Some(&placed()))
    );
}

#[test]
fn overlap_is_dashed_and_shows_only_without_a_launch_state() {
    let p = theme::dark();
    let overlapping = look(false, true, None);
    assert!(overlapping.dashed);
    assert_eq!(
        (overlapping.fill, overlapping.edge, overlapping.width),
        (p.bg_raised, p.border_strong, 1.0)
    );
    assert_eq!(
        look(false, true, Some(&placed())),
        look(false, false, Some(&placed()))
    );
}

#[test]
fn failure_reasons_are_cut_to_forty_characters() {
    let exact = "a".repeat(40);
    assert_eq!(short_reason(&exact), exact);
    let cut = short_reason(&"b".repeat(41));
    assert_eq!(cut.chars().count(), 40);
    assert!(cut.ends_with('…'));
}

mod keyboard {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    struct Kit {
        canvas: Canvas,
        view: View,
        selected: Option<usize>,
        monitors: Vec<Monitor>,
        themed: bool,
    }

    fn zone(name: &str, monitor: &str, x: f32) -> Zone {
        Zone {
            name: name.into(),
            monitor: monitor.into(),
            command: String::new(),
            application: None,
            terminal_command: String::new(),
            run_in_terminal: false,
            delay_ms: 0,
            bounds: bounds(x, 0.1, 0.2, 0.2),
        }
    }

    fn monitor(name: &str, x: i32) -> Monitor {
        Monitor {
            name: name.into(),
            x,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
            work_area: None,
        }
    }

    fn harness(zones: Vec<Zone>) -> Harness<'static, Kit> {
        let kit = Kit {
            canvas: Canvas::default(),
            view: View {
                name: "Keys".into(),
                hotkey: String::new(),
                zones,
            },
            selected: None,
            monitors: vec![monitor("DP-1", 0), monitor("DP-2", 1920)],
            themed: false,
        };
        let mut harness = Harness::builder()
            .with_size(Vec2::new(1000.0, 600.0))
            .build_ui_state(
                |ui, kit: &mut Kit| {
                    // Fonts set in one frame apply from the next.
                    if !kit.themed {
                        theme::install(ui.ctx());
                        kit.themed = true;
                        return;
                    }
                    kit.canvas
                        .show(ui, &kit.monitors, &mut kit.view, &mut kit.selected);
                },
                kit,
            );
        harness.run_steps(2);
        harness
    }

    #[test]
    fn arrow_right_moves_the_focused_zone_by_one_percent() {
        let mut harness = harness(vec![zone("One", "DP-1", 0.1)]);
        harness.get_by_label("Zone 1 · Choose an app").focus();
        harness.run_steps(3);
        harness.press_key(Key::ArrowRight);
        harness.run_steps(2);
        let bounds = harness.state().view.zones[0].bounds;
        assert!((bounds.x - 0.11).abs() < 0.00001, "x = {}", bounds.x);
        assert_eq!((bounds.y, bounds.width, bounds.height), (0.1, 0.2, 0.2));
    }

    #[test]
    fn shift_arrow_resizes_and_delete_asks_for_removal() {
        let mut harness = harness(vec![zone("One", "DP-1", 0.1)]);
        harness.get_by_label("Zone 1 · Choose an app").focus();
        harness.run_steps(3);
        harness.press_key_modifiers(egui::Modifiers::SHIFT, Key::ArrowDown);
        harness.run_steps(2);
        let bounds = harness.state().view.zones[0].bounds;
        assert!(
            (bounds.height - 0.21).abs() < 0.00001,
            "h = {}",
            bounds.height
        );
        assert!(bounds.x == 0.1 && (bounds.width - 0.2).abs() < 0.00001);
        assert_eq!(harness.state().canvas.delete_request, None);
        harness.press_key(Key::Delete);
        harness.run_steps(2);
        assert_eq!(harness.state().canvas.delete_request, Some(0));
        assert_eq!(harness.state().view.zones.len(), 1);
    }

    #[test]
    fn tab_visits_the_zones_in_list_order_not_monitor_order() {
        // Zones 1 and 3 live on the second monitor, which is drawn after the first.
        let mut harness = harness(vec![
            zone("One", "DP-2", 0.1),
            zone("Two", "DP-1", 0.1),
            zone("Three", "DP-2", 0.5),
        ]);
        let focused = |harness: &Harness<'_, Kit>| {
            ["Zone 1", "Zone 2", "Zone 3"]
                .into_iter()
                .find(|label| {
                    harness
                        .get_by_label(&format!("{label} · Choose an app"))
                        .is_focused()
                })
                .map(str::to_string)
        };
        let mut order = Vec::new();
        for _ in 0..3 {
            harness.press_key(Key::Tab);
            harness.run_steps(2);
            order.push(focused(&harness));
        }
        assert_eq!(
            order,
            ["Zone 1", "Zone 2", "Zone 3"].map(|label| Some(label.to_string()))
        );
    }
}
