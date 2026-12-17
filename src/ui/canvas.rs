use super::{
    icons::Icon,
    launch_run::ZoneState,
    theme::{self, tokens, Palette, Role},
};
use crate::core::{
    config::{View, Zone},
    monitor::{Bounds, Monitor},
};
use eframe::egui::{
    self, Align2, Color32, EventFilter, Key, Modifiers, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Vec2, WidgetInfo, WidgetType,
};
use std::{collections::HashMap, sync::Arc};

mod docking;
#[cfg(test)]
mod tests;

/// One keyboard step: 1 % of the work area.
const STEP: f32 = 0.01;
/// Smallest zone edge, as a fraction of the work area.
const MIN_SIZE: f32 = 0.01;
/// Side of a resize handle in px.
const HANDLE: f32 = 10.0;
/// Side of the dots drawn on a selected zone's corners in px.
const GRIP: f32 = 6.0;
/// Longest failure reason shown on a zone, in characters.
const REASON_MAX: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Corner {
    Nw,
    Ne,
    Sw,
    Se,
}

impl Corner {
    // The last handle is created last and wins where handles overlap on tiny zones.
    const ALL: [Corner; 4] = [Corner::Nw, Corner::Ne, Corner::Sw, Corner::Se];

    /// Interact id suffix; the bottom right one keeps its original id.
    fn id(self) -> &'static str {
        match self {
            Self::Nw => "resize-nw",
            Self::Ne => "resize-ne",
            Self::Sw => "resize-sw",
            Self::Se => "resize",
        }
    }

    fn west(self) -> bool {
        matches!(self, Self::Nw | Self::Sw)
    }

    fn north(self) -> bool {
        matches!(self, Self::Nw | Self::Ne)
    }

    fn cursor(self) -> egui::CursorIcon {
        if self.west() == self.north() {
            egui::CursorIcon::ResizeNwSe
        } else {
            egui::CursorIcon::ResizeNeSw
        }
    }

    /// The corner of `area` this handle belongs to.
    fn at(self, area: Rect) -> Pos2 {
        Pos2::new(
            if self.west() {
                area.left()
            } else {
                area.right()
            },
            if self.north() {
                area.top()
            } else {
                area.bottom()
            },
        )
    }

    /// The handle rectangle, inside the zone so neighbouring zones keep their own handles.
    fn handle(self, area: Rect) -> Rect {
        let corner = self.at(area);
        let inward = Vec2::new(
            if self.west() { HANDLE } else { -HANDLE },
            if self.north() { HANDLE } else { -HANDLE },
        );
        Rect::from_two_pos(corner, corner + inward)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum DragKind {
    Move,
    Resize(Corner),
}
struct Drag {
    zone: usize,
    kind: DragKind,
    origin: Bounds,
    pointer: Pos2,
    monitor: String,
    grab: Vec2,
}

pub struct Canvas {
    pub drawing: bool,
    pub snap_enabled: bool,
    pub feedback: Option<String>,
    /// Launch state per zone index, painted on the zones; `None` for zones that are not part of a run.
    pub status: Vec<Option<ZoneState>>,
    /// Set when `Delete` was pressed on a focused zone; the dashboard asks before deleting.
    pub delete_request: Option<usize>,
    start: Option<(String, Pos2)>,
    drag: Option<Drag>,
    sizes: HashMap<String, Vec2>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            drawing: false,
            snap_enabled: true,
            feedback: None,
            status: Vec::new(),
            delete_request: None,
            start: None,
            drag: None,
            sizes: HashMap::new(),
        }
    }
}

pub fn has_overlaps(view: &View) -> bool {
    view.zones.iter().enumerate().any(|(index, a)| {
        view.zones[index + 1..]
            .iter()
            .any(|b| a.monitor == b.monitor && docking::overlaps(a.bounds, b.bounds))
    })
}

impl Canvas {
    pub fn align(&mut self, view: &mut View) -> bool {
        let mut changed = false;
        for (monitor, size) in &self.sizes {
            let zones: Vec<_> = view
                .zones
                .iter()
                .filter(|zone| &zone.monitor == monitor)
                .map(|zone| zone.bounds)
                .collect();
            let aligned = docking::align(&zones, *size);
            for (zone, bounds) in view
                .zones
                .iter_mut()
                .filter(|zone| &zone.monitor == monitor)
                .zip(aligned)
            {
                changed |= values(zone.bounds) != values(bounds);
                zone.bounds = bounds;
            }
        }
        self.feedback = Some(
            if has_overlaps(view) {
                "Some zones still overlap. Move or resize them to make more space."
            } else {
                "Zone edges aligned."
            }
            .into(),
        );
        changed
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        monitors: &[Monitor],
        view: &mut View,
        selected: &mut Option<usize>,
    ) -> bool {
        let p = theme::palette(ui.ctx());
        // Never taller than the space left, so the map cannot paint over the launch sequence.
        let height = (ui.available_height() - 4.0).clamp(120.0, 900.0);
        let (area, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        self.sizes.clear();
        if monitors.is_empty() {
            ui.painter().text(
                area.center(),
                Align2::CENTER_CENTER,
                "No displays available. Check the event log, then Refresh displays.",
                Role::Body.font(),
                p.text_muted,
            );
            return false;
        }
        let screens = preview_screens(area, monitors);
        // Zones live in each monitor's work area, as they are placed; panels and docks stay hatched.
        let areas: Vec<_> = screens
            .iter()
            .map(|(monitor, screen)| (*monitor, work_rect(monitor, *screen)))
            .collect();
        // Process captured movement once, independently of monitor rendering order.
        let mut changed = self.move_across_monitors(ui, &areas, view);
        // Monitors first, then one pass over the zones in list order: egui hands out the Tab
        // order in creation order, and that must be the order of the launch sequence.
        for (number, ((monitor, screen), (_, rect))) in screens.iter().zip(&areas).enumerate() {
            let (screen, rect) = (*screen, *rect);
            self.sizes.insert(monitor.name.clone(), rect.size());
            ui.painter().rect(
                screen,
                tokens::RADIUS_PANEL,
                p.bg_base,
                Stroke::new(1.0_f32, p.border_subtle),
                StrokeKind::Inside,
            );
            for strut in [
                Rect::from_x_y_ranges(screen.x_range(), screen.top()..=rect.top()),
                Rect::from_x_y_ranges(screen.x_range(), rect.bottom()..=screen.bottom()),
                Rect::from_x_y_ranges(screen.left()..=rect.left(), rect.y_range()),
                Rect::from_x_y_ranges(rect.right()..=screen.right(), rect.y_range()),
            ] {
                if strut.width() >= 1.0 && strut.height() >= 1.0 {
                    theme::hatch(ui.painter(), strut.shrink(1.0), p.border_subtle);
                }
            }
            let all: Vec<_> = view
                .zones
                .iter()
                .filter(|zone| zone.monitor == monitor.name)
                .map(|zone| zone.bounds)
                .collect();
            if self.snap_enabled && (self.drawing || self.drag.is_some()) {
                for fraction in [0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75] {
                    let color = p.border_strong.gamma_multiply(0.6);
                    ui.painter().line_segment(
                        [
                            Pos2::new(rect.left() + rect.width() * fraction, rect.top()),
                            Pos2::new(rect.left() + rect.width() * fraction, rect.bottom()),
                        ],
                        Stroke::new(1.0_f32, color),
                    );
                    ui.painter().line_segment(
                        [
                            Pos2::new(rect.left(), rect.top() + rect.height() * fraction),
                            Pos2::new(rect.right(), rect.top() + rect.height() * fraction),
                        ],
                        Stroke::new(1.0_f32, color),
                    );
                }
            }
            if self.drawing {
                // `Sense::DRAG` alone: the drawing surface is not a Tab stop.
                let response =
                    ui.interact(rect, ui.id().with((&monitor.name, "draw")), Sense::DRAG);
                if response.drag_started() {
                    self.feedback = None;
                    self.start = response
                        .interact_pointer_pos()
                        .map(|pos| (monitor.name.clone(), relative(rect, pos)));
                }
                if let Some((name, start)) = &self.start {
                    if name == &monitor.name {
                        if let Some(end) = response.interact_pointer_pos() {
                            let end = relative(rect, rect.clamp(end));
                            let candidate = if self.snap_enabled {
                                docking::draw(*start, end, &all, rect.size())
                            } else {
                                Some(from_points(*start, end))
                            };
                            let preview = zone_rect(
                                rect,
                                candidate.unwrap_or_else(|| from_points(*start, end)),
                            );
                            let color = if candidate.is_some() {
                                p.accent
                            } else {
                                p.status_error
                            };
                            ui.painter().rect_stroke(
                                preview,
                                tokens::RADIUS_ZONE,
                                Stroke::new(2.0_f32, color),
                                StrokeKind::Inside,
                            );
                            if let Some(bounds) = candidate.filter(|_| self.snap_enabled) {
                                guides(ui, &p, rect, bounds, &all);
                            }
                            if response.drag_stopped() {
                                if let Some(bounds) = candidate
                                    .filter(|_| preview.width() >= 8.0 && preview.height() >= 8.0)
                                {
                                    view.zones.push(Zone {
                                        name: format!("Zone {}", view.zones.len() + 1),
                                        monitor: monitor.name.clone(),
                                        command: String::new(),
                                        application: None,
                                        terminal_command: String::new(),
                                        run_in_terminal: false,
                                        delay_ms: 0,
                                        bounds,
                                    });
                                    *selected = Some(view.zones.len() - 1);
                                    changed = true;
                                    self.drawing = false;
                                } else {
                                    self.feedback=Some("No free space here. Start in an empty area or resize an existing zone.".into());
                                }
                                self.start = None;
                            }
                        }
                    }
                }
            }
            // Captions live outside the editable screen, in a dedicated row gutter.
            let caption = monitor_caption(screen);
            let label = monitor_label(
                number + 1,
                &monitor.name,
                monitor.width,
                monitor.height,
                caption.width(),
                |text| {
                    ui.painter()
                        .layout_no_wrap(text.into(), Role::Caption.font(), p.text_muted)
                        .size()
                        .x
                },
            );
            ui.painter()
                .with_clip_rect(caption.intersect(ui.clip_rect()))
                .text(
                    caption.left_center(),
                    Align2::LEFT_CENTER,
                    label,
                    Role::Caption.font(),
                    p.text_muted,
                );
            ui.interact(
                caption,
                ui.id().with((&monitor.name, "caption")),
                Sense::hover(),
            )
            .on_hover_text(format!(
                "{} · {} × {}",
                monitor.display_name(number),
                monitor.width,
                monitor.height
            ));
        }
        changed |= self.zones(ui, &p, &areas, view, selected);
        changed
    }

    /// Interaction and painting of all zones, in list order.
    fn zones(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        areas: &[(&Monitor, Rect)],
        view: &mut View,
        selected: &mut Option<usize>,
    ) -> bool {
        let mut changed = false;
        let time = ui.input(|input| input.time);
        let motion = theme::motion(ui.ctx());
        let all: Vec<(String, Bounds)> = view
            .zones
            .iter()
            .map(|zone| (zone.monitor.clone(), zone.bounds))
            .collect();
        for index in 0..view.zones.len() {
            let Some((monitor, rect)) = areas
                .iter()
                .find(|(monitor, _)| monitor.name == view.zones[index].monitor)
                .map(|(monitor, rect)| (*monitor, *rect))
            else {
                continue;
            };
            let neighbours: Vec<_> = all
                .iter()
                .enumerate()
                .filter(|(other, (name, _))| *other != index && *name == monitor.name)
                .map(|(_, (_, bounds))| *bounds)
                .collect();
            let zone = &mut view.zones[index];
            let title = zone_title(zone);
            let mut focused = false;
            if !self.drawing {
                let old_rect = zone_rect(rect, zone.bounds);
                let move_response = ui.interact(
                    old_rect,
                    ui.id().with((index, "move")),
                    Sense::click_and_drag(),
                );
                move_response.widget_info(|| {
                    WidgetInfo::labeled(
                        WidgetType::Button,
                        true,
                        format!("Zone {} · {}", index + 1, title),
                    )
                });
                if move_response.clicked() || move_response.drag_started() {
                    *selected = Some(index);
                    // A click does not focus by itself in egui.
                    move_response.request_focus();
                }
                if move_response.drag_started() {
                    self.begin_drag(ui, index, DragKind::Move, zone, rect);
                }
                focused = move_response.has_focus();
                if focused {
                    changed |= self.keys(ui, move_response.id, index, zone, &neighbours, rect);
                }
                for corner in Corner::ALL {
                    let response = ui.interact(
                        corner.handle(old_rect),
                        ui.id().with((index, corner.id())),
                        Sense::DRAG,
                    );
                    if response.hovered() || response.dragged() {
                        ui.ctx().set_cursor_icon(corner.cursor());
                    }
                    if response.drag_started() {
                        *selected = Some(index);
                        self.begin_drag(ui, index, DragKind::Resize(corner), zone, rect);
                    }
                    if response.dragged() {
                        if let Some(drag) = self.drag.as_ref().filter(|drag| {
                            drag.zone == index && drag.kind == DragKind::Resize(corner)
                        }) {
                            if let Some(pos) = response.interact_pointer_pos() {
                                let delta = (pos - drag.pointer) / rect.size();
                                if let Some(next) = resize_corner(
                                    corner,
                                    drag.origin,
                                    delta,
                                    &neighbours,
                                    rect.size(),
                                    self.snap_enabled,
                                ) {
                                    changed |= values(zone.bounds) != values(next);
                                    zone.bounds = next;
                                }
                            }
                        }
                    }
                    if response.drag_stopped() {
                        self.drag = None;
                    }
                }
            }
            let zone_area = zone_rect(rect, zone.bounds);
            let active = *selected == Some(index);
            let overlap = neighbours
                .iter()
                .any(|other| docking::overlaps(zone.bounds, *other));
            let state = self.status.get(index).and_then(Option::as_ref);
            let look = zone_look(p, time, motion, active, overlap, state);
            let (_, _, width, height) = zone.bounds.pixels(monitor);
            paint_zone(
                ui,
                p,
                &look,
                zone_area,
                index,
                zone,
                active.then(|| format!("{width} × {height} px")),
            );
            if active && !self.drawing {
                for corner in Corner::ALL {
                    let center = corner.at(zone_area)
                        + Vec2::new(
                            if corner.west() { 5.0 } else { -5.0 },
                            if corner.north() { 5.0 } else { -5.0 },
                        );
                    ui.painter().rect_filled(
                        Rect::from_center_size(center, Vec2::splat(GRIP)),
                        1.0,
                        p.accent,
                    );
                }
            }
            if focused {
                theme::focus_ring(
                    &ui.painter().clone(),
                    zone_area.shrink(3.0),
                    tokens::RADIUS_ZONE,
                );
            }
            if self.snap_enabled && self.drag.as_ref().is_some_and(|drag| drag.zone == index) {
                guides(ui, p, rect, zone.bounds, &neighbours);
            }
        }
        changed
    }

    /// Arrow keys move the focused zone (Shift resizes it), Delete asks to remove it.
    fn keys(
        &mut self,
        ui: &egui::Ui,
        id: egui::Id,
        index: usize,
        zone: &mut Zone,
        neighbours: &[Bounds],
        rect: Rect,
    ) -> bool {
        // Arrows must not move the focus away from the zone.
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                id,
                EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    tab: false,
                    escape: false,
                },
            );
        });
        if self.drag.is_some() {
            return false;
        }
        let presses: Vec<(Key, Modifiers)> = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    _ => None,
                })
                .collect()
        });
        let mut changed = false;
        for (key, modifiers) in presses {
            if key == Key::Delete {
                self.delete_request = Some(index);
            } else if !modifiers.ctrl && !modifiers.command && !modifiers.mac_cmd {
                if let Some(next) = key_step(
                    zone.bounds,
                    key,
                    modifiers.shift,
                    modifiers.alt,
                    neighbours,
                    rect.size(),
                    self.snap_enabled,
                ) {
                    changed |= values(zone.bounds) != values(next);
                    zone.bounds = next;
                    self.feedback = None;
                }
            }
        }
        changed
    }

    fn move_across_monitors(
        &mut self,
        ui: &egui::Ui,
        screens: &[(&Monitor, Rect)],
        view: &mut View,
    ) -> bool {
        let p = theme::palette(ui.ctx());
        let Some(drag) = self
            .drag
            .as_ref()
            .filter(|drag| drag.kind == DragKind::Move)
        else {
            return false;
        };
        let Some(zone) = view.zones.get(drag.zone) else {
            self.drag = None;
            return false;
        };
        if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            let zone = &mut view.zones[drag.zone];
            let changed =
                zone.monitor != drag.monitor || values(zone.bounds) != values(drag.origin);
            zone.monitor.clone_from(&drag.monitor);
            zone.bounds = drag.origin;
            self.drag = None;
            self.feedback = None;
            return changed;
        }
        let mut changed = false;
        if let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) {
            // In a gap/outside the preview, retain edge clamping on the last valid screen.
            let target = screens
                .iter()
                .find(|(_, rect)| rect.contains(pointer))
                .or_else(|| {
                    screens
                        .iter()
                        .find(|(monitor, _)| monitor.name == zone.monitor)
                });
            if let Some((monitor, rect)) = target {
                let position = relative(*rect, pointer) - drag.grab;
                let wanted = Bounds {
                    x: position.x,
                    y: position.y,
                    ..drag.origin
                };
                let neighbours: Vec<_> = view
                    .zones
                    .iter()
                    .enumerate()
                    .filter(|(index, zone)| *index != drag.zone && zone.monitor == monitor.name)
                    .map(|(_, zone)| zone.bounds)
                    .collect();
                let next = if self.snap_enabled {
                    docking::move_zone(wanted, &neighbours, rect.size())
                } else {
                    Some(Bounds {
                        x: wanted.x.clamp(0.0, 1.0 - wanted.width),
                        y: wanted.y.clamp(0.0, 1.0 - wanted.height),
                        ..wanted
                    })
                };
                if let Some(bounds) = next {
                    let zone = &mut view.zones[drag.zone];
                    changed = zone.monitor != monitor.name || values(zone.bounds) != values(bounds);
                    zone.monitor.clone_from(&monitor.name);
                    zone.bounds = bounds;
                    self.feedback = None;
                    ui.painter().rect_stroke(
                        *rect,
                        tokens::RADIUS_CONTROL,
                        Stroke::new(2.0_f32, p.accent),
                        StrokeKind::Outside,
                    );
                } else {
                    self.feedback = Some(
                        "No free space on this display. The zone stays at its last valid position."
                            .into(),
                    );
                    ui.painter().rect_stroke(
                        *rect,
                        tokens::RADIUS_CONTROL,
                        Stroke::new(2.0_f32, p.status_error),
                        StrokeKind::Outside,
                    );
                }
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
        }
        if ui.input(|input| {
            input.pointer.button_released(egui::PointerButton::Primary)
                || !input.pointer.primary_down()
        }) {
            self.drag = None;
        }
        changed
    }

    fn begin_drag(&mut self, ui: &egui::Ui, index: usize, kind: DragKind, zone: &Zone, rect: Rect) {
        if let Some(pointer) = ui.input(|input| input.pointer.press_origin()) {
            self.feedback = None;
            ui.ctx().request_repaint();
            self.drag = Some(Drag {
                zone: index,
                kind,
                origin: zone.bounds,
                pointer,
                monitor: zone.monitor.clone(),
                grab: relative(rect, pointer) - Pos2::new(zone.bounds.x, zone.bounds.y),
            });
        }
    }
}

/// `bounds` after one arrow key: the arrows move the zone by `step` (as a fraction of the work
/// area), with `shift` they change its width or height instead. Stays inside the work area
/// and never gets thinner than `MIN_SIZE`.
fn nudge(bounds: Bounds, key: Key, shift: bool, step: f32) -> Bounds {
    let (dx, dy) = match key {
        Key::ArrowLeft => (-step, 0.0),
        Key::ArrowRight => (step, 0.0),
        Key::ArrowUp => (0.0, -step),
        Key::ArrowDown => (0.0, step),
        _ => return bounds,
    };
    if shift {
        Bounds {
            width: (bounds.width + dx).clamp(MIN_SIZE.min(1.0 - bounds.x), 1.0 - bounds.x),
            height: (bounds.height + dy).clamp(MIN_SIZE.min(1.0 - bounds.y), 1.0 - bounds.y),
            ..bounds
        }
    } else {
        Bounds {
            x: (bounds.x + dx).clamp(0.0, 1.0 - bounds.width),
            y: (bounds.y + dy).clamp(0.0, 1.0 - bounds.height),
            ..bounds
        }
    }
}

/// The result of one arrow key press on a zone; `None` when the zone stays where it is.
/// Like a drag it snaps to edges and neighbours, except with `alt` or when snapping is off.
fn key_step(
    bounds: Bounds,
    key: Key,
    shift: bool,
    alt: bool,
    neighbours: &[Bounds],
    size: Vec2,
    snap: bool,
) -> Option<Bounds> {
    let nudged = nudge(bounds, key, shift, STEP);
    if values(nudged) == values(bounds) {
        return None;
    }
    if alt || !snap {
        return Some(nudged);
    }
    let snapped = if shift {
        docking::resize(
            bounds,
            Pos2::new(nudged.x + nudged.width, nudged.y + nudged.height),
            neighbours,
            size,
        )
    } else {
        docking::move_zone(nudged, neighbours, size)
    };
    match snapped {
        Some(next) if values(next) != values(bounds) => Some(next),
        // One step is smaller than the snap range, so the zone would stay on its edge forever.
        // Take the step when it is free.
        _ if !neighbours
            .iter()
            .any(|other| docking::overlaps(nudged, *other)) =>
        {
            Some(nudged)
        }
        _ => None,
    }
}

/// The zone after dragging `corner` by `delta` (fractions of the work area) while the opposite
/// corner stays put.
fn resize_corner(
    corner: Corner,
    origin: Bounds,
    delta: Vec2,
    neighbours: &[Bounds],
    size: Vec2,
    snap: bool,
) -> Option<Bounds> {
    let fixed = Pos2::new(
        if corner.west() {
            origin.x + origin.width
        } else {
            origin.x
        },
        if corner.north() {
            origin.y + origin.height
        } else {
            origin.y
        },
    );
    let grabbed = Pos2::new(
        if corner.west() {
            origin.x
        } else {
            origin.x + origin.width
        },
        if corner.north() {
            origin.y
        } else {
            origin.y + origin.height
        },
    ) + delta;
    // Keeps at least MIN_SIZE between the corners, on the side the pointer is on.
    let apart = |fixed: f32, moving: f32| {
        let moving = moving.clamp(0.0, 1.0);
        if (moving - fixed).abs() >= MIN_SIZE {
            moving
        } else if moving >= fixed || fixed - MIN_SIZE < 0.0 {
            fixed + MIN_SIZE
        } else {
            fixed - MIN_SIZE
        }
    };
    let moving = Pos2::new(apart(fixed.x, grabbed.x), apart(fixed.y, grabbed.y));
    let next = if snap {
        docking::draw(fixed, moving, neighbours, size)
    } else {
        Some(from_points(fixed, moving))
    };
    next.filter(|bounds| bounds.width >= MIN_SIZE - 0.00001 && bounds.height >= MIN_SIZE - 0.00001)
}

// Keep the physical screen aspect ratios. Extra space between preview rows is
// presentation-only: all editing and placement still use the full screen rect.
fn preview_screens(area: Rect, monitors: &[Monitor]) -> Vec<(&Monitor, Rect)> {
    if monitors.is_empty() {
        return Vec::new();
    }
    let min_x = monitors.iter().map(|monitor| monitor.x).min().unwrap() as f32;
    let min_y = monitors.iter().map(|monitor| monitor.y).min().unwrap() as f32;
    let max_x = monitors
        .iter()
        .map(|monitor| monitor.x as f32 + monitor.width as f32)
        .fold(f32::NEG_INFINITY, f32::max);
    let max_y = monitors
        .iter()
        .map(|monitor| monitor.y as f32 + monitor.height as f32)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut rows: Vec<_> = monitors.iter().map(|monitor| monitor.y).collect();
    rows.sort_unstable();
    rows.dedup();
    let gap = 22.0_f32;
    let extra = gap * (rows.len() - 1) as f32;
    // The top row's caption needs 18 px above it and a 4 px breath below the last row.
    let (above, below) = (18.0_f32, 4.0_f32);
    let factor = ((area.width() - 8.0).max(1.0) / (max_x - min_x))
        .min((area.height() - above - below - extra).max(1.0) / (max_y - min_y));
    let origin = area.center()
        - (Vec2::new(max_x - min_x, max_y - min_y) * factor + Vec2::new(0.0, extra)) / 2.0
        + Vec2::new(0.0, (above - below) / 2.0);
    monitors
        .iter()
        .map(|monitor| {
            let row = rows.binary_search(&monitor.y).expect("monitor row exists");
            let rect = Rect::from_min_size(
                origin
                    + Vec2::new(monitor.x as f32 - min_x, monitor.y as f32 - min_y) * factor
                    + Vec2::new(0.0, row as f32 * gap),
                Vec2::new(monitor.width as f32, monitor.height as f32) * factor,
            );
            (monitor, rect)
        })
        .collect()
}

/// The part of a previewed monitor that `monitor.usable()` leaves for windows.
fn work_rect(monitor: &Monitor, screen: Rect) -> Rect {
    let area = monitor.usable();
    let scale = Vec2::new(
        screen.width() / monitor.width.max(1) as f32,
        screen.height() / monitor.height.max(1) as f32,
    );
    Rect::from_min_size(
        screen.min + Vec2::new((area.x - monitor.x) as f32, (area.y - monitor.y) as f32) * scale,
        Vec2::new(area.width as f32, area.height as f32) * scale,
    )
}

/// What a zone looks like in its current state.
#[derive(Clone, Debug, PartialEq)]
struct ZoneLook {
    fill: Color32,
    edge: Color32,
    width: f32,
    dashed: bool,
    caption: Option<Caption>,
}

/// The state word (with its icon) at the bottom of a zone.
#[derive(Clone, Debug, PartialEq)]
struct Caption {
    icon: Option<Icon>,
    text: String,
    color: Color32,
}

/// Shortens a failure to what fits on a zone; the full text is in the event log.
fn short_reason(error: &str) -> String {
    if error.chars().count() <= REASON_MAX {
        error.to_string()
    } else {
        let mut text: String = error.chars().take(REASON_MAX - 1).collect();
        text.push('…');
        text
    }
}

/// The six zone states. A launch state decides border and fill, the selection only adds the
/// size and the handles. An overlap shows only on zones without a launch state.
fn zone_look(
    p: &Palette,
    time: f64,
    motion: theme::Motion,
    active: bool,
    overlap: bool,
    state: Option<&ZoneState>,
) -> ZoneLook {
    let caption = |icon, text: &str, color| {
        Some(Caption {
            icon,
            text: text.into(),
            color,
        })
    };
    let (fill, edge, width, dashed, caption) = match state {
        Some(ZoneState::Waiting) => (
            Color32::TRANSPARENT,
            p.border_strong,
            1.0,
            true,
            caption(None, "Waiting", p.text_muted),
        ),
        Some(ZoneState::Placing) => (
            theme::pulse_fill(p, time, motion),
            p.accent,
            2.0,
            false,
            caption(None, "placing…", p.text_primary),
        ),
        Some(ZoneState::Placed { .. }) => (
            p.status_ok_soft,
            p.status_ok,
            2.0,
            false,
            caption(
                Some(Icon::Check),
                "Placed",
                theme::status_text(p, p.status_ok),
            ),
        ),
        Some(failed @ ZoneState::Failed(error)) => (
            p.status_error_soft,
            p.status_error,
            2.0,
            false,
            caption(
                Some(Icon::Error),
                &if failed.is_aborted() {
                    "Aborted".to_string()
                } else {
                    short_reason(error)
                },
                p.text_danger,
            ),
        ),
        None if active => (p.accent_soft, p.accent, 2.0, overlap, None),
        None if overlap => (p.bg_raised, p.border_strong, 1.0, true, None),
        None => (p.bg_raised, p.border_strong, 1.0, false, None),
    };
    ZoneLook {
        fill,
        edge,
        width,
        dashed,
        caption,
    }
}

fn zone_title(zone: &Zone) -> &str {
    zone.application
        .as_ref()
        .map(|app| app.name.as_str())
        .unwrap_or(if zone.command.trim().is_empty() {
            "Choose an app"
        } else {
            "Custom command"
        })
}

fn paint_zone(
    ui: &egui::Ui,
    p: &Palette,
    look: &ZoneLook,
    area: Rect,
    index: usize,
    zone: &Zone,
    dimensions: Option<String>,
) {
    let card = area.shrink(3.0);
    ui.painter()
        .rect_filled(card, tokens::RADIUS_ZONE, look.fill);
    let stroke = Stroke::new(look.width, look.edge);
    if look.dashed {
        let (min, max) = (card.min, card.max);
        let outline = [
            min,
            Pos2::new(max.x, min.y),
            max,
            Pos2::new(min.x, max.y),
            min,
        ];
        ui.painter()
            .extend(Shape::dashed_line(&outline, stroke, 4.0, 3.0));
    } else {
        ui.painter()
            .rect_stroke(card, tokens::RADIUS_ZONE, stroke, StrokeKind::Inside);
    }
    let painter = ui
        .painter()
        .with_clip_rect(card.shrink(2.0).intersect(ui.clip_rect()));
    let inner_width = (card.width() - 16.0).max(0.0);
    let number = painter.text(
        Pos2::new(card.left() + 8.0, card.top() + 16.0),
        Align2::LEFT_CENTER,
        (index + 1).to_string(),
        Role::Mono.font(),
        p.text_muted,
    );
    let configured = zone.application.is_some() || !zone.command.trim().is_empty();
    let title_color = if configured {
        p.text_primary
    } else {
        p.text_muted
    };
    let title_x = number.right() + 8.0;
    let title = truncated(
        &painter,
        zone_title(zone),
        Role::Strong.font(),
        title_color,
        card.right() - 8.0 - title_x,
    );
    painter.galley(
        Pos2::new(title_x, card.top() + 16.0 - title.size().y / 2.0),
        title,
        title_color,
    );
    let detail = if !zone.terminal_command.trim().is_empty() {
        format!("$ {}", zone.terminal_command.trim())
    } else if zone.application.is_none() && !zone.command.trim().is_empty() {
        format!("$ {}", zone.command.trim())
    } else {
        String::new()
    };
    let mut free_top = card.top() + 28.0;
    if !detail.is_empty() {
        let galley = truncated(
            &painter,
            &detail,
            Role::Mono.font(),
            p.text_muted,
            inner_width,
        );
        painter.galley(
            Pos2::new(card.left() + 8.0, card.top() + 34.0 - galley.size().y / 2.0),
            galley,
            p.text_muted,
        );
        free_top = card.top() + 42.0;
    }
    let bottom = card.bottom() - 12.0;
    let icon_width = match &look.caption {
        Some(caption) if caption.icon.is_some() => 20.0,
        _ => 0.0,
    };
    let caption_galley = look.caption.as_ref().map(|caption| {
        truncated(
            &painter,
            &caption.text,
            Role::Caption.font(),
            caption.color,
            inner_width - icon_width,
        )
    });
    let caption_width = caption_galley
        .as_ref()
        .map_or(0.0, |galley| galley.size().x + icon_width);
    if let (Some(caption), Some(galley)) = (&look.caption, caption_galley) {
        let mut x = card.left() + 8.0;
        if let Some(icon) = caption.icon {
            icon.paint(
                &painter,
                Rect::from_center_size(Pos2::new(x + 7.0, bottom), Vec2::splat(14.0)),
                caption.color,
            );
            x += icon_width;
        }
        painter.galley(
            Pos2::new(x, bottom - galley.size().y / 2.0),
            galley,
            caption.color,
        );
    }
    if let Some(text) = dimensions {
        let galley = painter.layout_no_wrap(text, Role::Caption.font(), p.text_muted);
        let width = galley.size().x;
        // Beside the caption if both fit, else one line up, else not at all (the inspector has them).
        let y = if caption_width + width + 24.0 <= card.width() {
            Some(bottom)
        } else if width <= inner_width && bottom - 16.0 - galley.size().y / 2.0 >= free_top {
            Some(bottom - 16.0)
        } else {
            None
        };
        if let Some(y) = y {
            painter.galley(
                Pos2::new(card.right() - 8.0 - width, y - galley.size().y / 2.0),
                galley,
                p.text_muted,
            );
        }
    }
}

/// Text cut to `width` with an ellipsis ("…") instead of a hard clip.
fn truncated(
    painter: &egui::Painter,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    painter.layout_job(job)
}

/// The monitor caption in the longest of three forms that fits `available`.
fn monitor_label(
    number: usize,
    name: &str,
    width: u32,
    height: u32,
    available: f32,
    measure: impl Fn(&str) -> f32,
) -> String {
    let forms = [
        format!("{number} · {name} · {width} × {height}"),
        format!("{number} · {name}"),
        number.to_string(),
    ];
    let last = forms[2].clone();
    forms
        .into_iter()
        .find(|form| measure(form) <= available)
        .unwrap_or(last)
}

fn monitor_caption(screen: Rect) -> Rect {
    Rect::from_min_size(
        screen.left_top() + Vec2::new(2.0, -18.0),
        Vec2::new((screen.width() - 4.0).max(0.0), 14.0),
    )
}

fn values(bounds: Bounds) -> [f32; 4] {
    [bounds.x, bounds.y, bounds.width, bounds.height]
}
fn relative(rect: Rect, pos: Pos2) -> Pos2 {
    let pos = (pos - rect.min) / rect.size();
    Pos2::new(pos.x, pos.y)
}
fn from_points(start: Pos2, end: Pos2) -> Bounds {
    Bounds {
        x: start.x.min(end.x),
        y: start.y.min(end.y),
        width: (end.x - start.x).abs(),
        height: (end.y - start.y).abs(),
    }
}
fn zone_rect(rect: Rect, bounds: Bounds) -> Rect {
    Rect::from_min_size(
        rect.min + Vec2::new(bounds.x * rect.width(), bounds.y * rect.height()),
        Vec2::new(bounds.width * rect.width(), bounds.height * rect.height()),
    )
}
fn guides(ui: &egui::Ui, p: &Palette, rect: Rect, bounds: Bounds, others: &[Bounds]) {
    let (x, y) = docking::lines(others);
    let stroke = Stroke::new(1.5_f32, p.accent.gamma_multiply(0.75));
    for x in x {
        if (x - bounds.x).abs() < 0.00001 || (x - bounds.x - bounds.width).abs() < 0.00001 {
            let p = rect.left() + x * rect.width();
            ui.painter().line_segment(
                [Pos2::new(p, rect.top()), Pos2::new(p, rect.bottom())],
                stroke,
            );
        }
    }
    for y in y {
        if (y - bounds.y).abs() < 0.00001 || (y - bounds.y - bounds.height).abs() < 0.00001 {
            let p = rect.top() + y * rect.height();
            ui.painter().line_segment(
                [Pos2::new(rect.left(), p), Pos2::new(rect.right(), p)],
                stroke,
            );
        }
    }
}
