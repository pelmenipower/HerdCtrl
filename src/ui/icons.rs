//! Vector icon set drawn with egui shapes (sources in assets/icons).

use eframe::egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};
use std::f32::consts::PI;

/// One icon of the design kit; the variant name is the file stem in CamelCase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// The whole kit stays in step with assets/icons; not every icon is drawn yet.
#[allow(dead_code)]
pub enum Icon {
    AlignEdges,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    Close,
    Command,
    Delay,
    DragHandle,
    DrawZone,
    Duplicate,
    Edit,
    Error,
    Eye,
    Grid,
    Hotkey,
    Identify,
    Info,
    Layout,
    Lock,
    Log,
    Logo,
    Maximize,
    Minimize,
    Monitor,
    Monitors,
    More,
    Move,
    Pause,
    Pin,
    Play,
    Plus,
    Power,
    Refresh,
    Resize,
    Search,
    Settings,
    Snap,
    StatusDot,
    Stop,
    Theme,
    Trash,
    Tray,
    Warning,
    Window,
    Workspace,
    Zone,
}

impl Icon {
    #[cfg_attr(not(test), allow(dead_code))]
    pub const ALL: [Icon; 48] = [
        Icon::AlignEdges,
        Icon::Check,
        Icon::ChevronDown,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::ChevronUp,
        Icon::Close,
        Icon::Command,
        Icon::Delay,
        Icon::DragHandle,
        Icon::DrawZone,
        Icon::Duplicate,
        Icon::Edit,
        Icon::Error,
        Icon::Eye,
        Icon::Grid,
        Icon::Hotkey,
        Icon::Identify,
        Icon::Info,
        Icon::Layout,
        Icon::Lock,
        Icon::Log,
        Icon::Logo,
        Icon::Maximize,
        Icon::Minimize,
        Icon::Monitor,
        Icon::Monitors,
        Icon::More,
        Icon::Move,
        Icon::Pause,
        Icon::Pin,
        Icon::Play,
        Icon::Plus,
        Icon::Power,
        Icon::Refresh,
        Icon::Resize,
        Icon::Search,
        Icon::Settings,
        Icon::Snap,
        Icon::StatusDot,
        Icon::Stop,
        Icon::Theme,
        Icon::Trash,
        Icon::Tray,
        Icon::Warning,
        Icon::Window,
        Icon::Workspace,
        Icon::Zone,
    ];

    /// File stem in `assets/icons`, e.g. `align-edges`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn name(self) -> &'static str {
        match self {
            Icon::AlignEdges => "align-edges",
            Icon::Check => "check",
            Icon::ChevronDown => "chevron-down",
            Icon::ChevronLeft => "chevron-left",
            Icon::ChevronRight => "chevron-right",
            Icon::ChevronUp => "chevron-up",
            Icon::Close => "close",
            Icon::Command => "command",
            Icon::Delay => "delay",
            Icon::DragHandle => "drag-handle",
            Icon::DrawZone => "draw-zone",
            Icon::Duplicate => "duplicate",
            Icon::Edit => "edit",
            Icon::Error => "error",
            Icon::Eye => "eye",
            Icon::Grid => "grid",
            Icon::Hotkey => "hotkey",
            Icon::Identify => "identify",
            Icon::Info => "info",
            Icon::Layout => "layout",
            Icon::Lock => "lock",
            Icon::Log => "log",
            Icon::Logo => "logo",
            Icon::Maximize => "maximize",
            Icon::Minimize => "minimize",
            Icon::Monitor => "monitor",
            Icon::Monitors => "monitors",
            Icon::More => "more",
            Icon::Move => "move",
            Icon::Pause => "pause",
            Icon::Pin => "pin",
            Icon::Play => "play",
            Icon::Plus => "plus",
            Icon::Power => "power",
            Icon::Refresh => "refresh",
            Icon::Resize => "resize",
            Icon::Search => "search",
            Icon::Settings => "settings",
            Icon::Snap => "snap",
            Icon::StatusDot => "status-dot",
            Icon::Stop => "stop",
            Icon::Theme => "theme",
            Icon::Trash => "trash",
            Icon::Tray => "tray",
            Icon::Warning => "warning",
            Icon::Window => "window",
            Icon::Workspace => "workspace",
            Icon::Zone => "zone",
        }
    }

    /// Drawing primitives copied from the SVG source (`assets/icons/<name>.svg`).
    fn prims(self) -> &'static [Prim] {
        match self {
            Icon::AlignEdges => &[
                Prim::Path { d: "M2.75 2v12", fill: false, stroke: true },
                Prim::Rect { x: 5.25, y: 3.5, w: 8.0, h: 3.0, rx: 0.5, fill: false, stroke: true, dashed: false },
                Prim::Rect { x: 5.25, y: 9.5, w: 5.0, h: 3.0, rx: 0.5, fill: false, stroke: true, dashed: false },
            ],
            Icon::Check => &[
                Prim::Path { d: "M3 8.5l3.25 3.25L13 5", fill: false, stroke: true },
            ],
            Icon::ChevronDown => &[
                Prim::Path { d: "M4 6l4 4 4-4", fill: false, stroke: true },
            ],
            Icon::ChevronLeft => &[
                Prim::Path { d: "M10 4L6 8l4 4", fill: false, stroke: true },
            ],
            Icon::ChevronRight => &[
                Prim::Path { d: "M6 4l4 4-4 4", fill: false, stroke: true },
            ],
            Icon::ChevronUp => &[
                Prim::Path { d: "M4 10l4-4 4 4", fill: false, stroke: true },
            ],
            Icon::Close => &[
                Prim::Path { d: "M4 4l8 8M12 4l-8 8", fill: false, stroke: true },
            ],
            Icon::Command => &[
                Prim::Path { d: "M3 4.5L6.5 8 3 11.5M8.5 12h4.5", fill: false, stroke: true },
            ],
            Icon::Delay => &[
                Prim::Circle { cx: 8.0, cy: 8.0, r: 5.75, fill: false, stroke: true },
                Prim::Path { d: "M8 4.75V8l2.25 1.5", fill: false, stroke: true },
            ],
            Icon::DragHandle => &[
                Prim::Circle { cx: 6.0, cy: 4.0, r: 1.0, fill: true, stroke: false },
                Prim::Circle { cx: 6.0, cy: 8.0, r: 1.0, fill: true, stroke: false },
                Prim::Circle { cx: 6.0, cy: 12.0, r: 1.0, fill: true, stroke: false },
                Prim::Circle { cx: 10.0, cy: 4.0, r: 1.0, fill: true, stroke: false },
                Prim::Circle { cx: 10.0, cy: 8.0, r: 1.0, fill: true, stroke: false },
                Prim::Circle { cx: 10.0, cy: 12.0, r: 1.0, fill: true, stroke: false },
            ],
            Icon::DrawZone => &[
                Prim::Rect { x: 2.5, y: 2.5, w: 11.0, h: 11.0, rx: 1.0, fill: false, stroke: true, dashed: true },
                Prim::Path { d: "M8 5.75v4.5M5.75 8h4.5", fill: false, stroke: true },
            ],
            Icon::Duplicate => &[
                Prim::Rect { x: 5.5, y: 5.5, w: 8.0, h: 8.0, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M10.5 5.5v-2a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2", fill: false, stroke: true },
            ],
            Icon::Edit => &[
                Prim::Path { d: "M10.75 2.75l2.5 2.5L6 12.5l-3.25.75L3.5 10zM9 4.5L11.5 7", fill: false, stroke: true },
            ],
            Icon::Error => &[
                Prim::Circle { cx: 8.0, cy: 8.0, r: 5.75, fill: false, stroke: true },
                Prim::Path { d: "M6 6l4 4M10 6l-4 4", fill: false, stroke: true },
            ],
            Icon::Eye => &[
                Prim::Path { d: "M1.75 8S4 3.75 8 3.75 14.25 8 14.25 8 12 12.25 8 12.25 1.75 8 1.75 8z", fill: false, stroke: true },
                Prim::Circle { cx: 8.0, cy: 8.0, r: 1.75, fill: false, stroke: true },
            ],
            Icon::Grid => &[
                Prim::Rect { x: 2.5, y: 2.5, w: 11.0, h: 11.0, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M2.5 6.2h11M2.5 9.8h11M6.2 2.5v11M9.8 2.5v11", fill: false, stroke: true },
            ],
            Icon::Hotkey => &[
                Prim::Rect { x: 1.75, y: 3.75, w: 12.5, h: 8.5, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M4.5 6.6h.01M7 6.6h.01M9.5 6.6h.01M11.6 6.6h.01M5 9.6h6", fill: false, stroke: true },
            ],
            Icon::Identify => &[
                Prim::Rect { x: 1.75, y: 2.75, w: 12.5, h: 8.5, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M5.5 13.75h5M7.25 5.75l1-.75v4", fill: false, stroke: true },
            ],
            Icon::Info => &[
                Prim::Circle { cx: 8.0, cy: 8.0, r: 5.75, fill: false, stroke: true },
                Prim::Path { d: "M8 7.25V11M8 5h.01", fill: false, stroke: true },
            ],
            Icon::Layout => &[
                Prim::Rect { x: 2.5, y: 2.5, w: 11.0, h: 11.0, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M8.5 2.5v11M8.5 8h5", fill: false, stroke: true },
            ],
            Icon::Lock => &[
                Prim::Rect { x: 3.5, y: 7.25, w: 9.0, h: 6.0, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M5.5 7.25v-2a2.5 2.5 0 0 1 5 0v2", fill: false, stroke: true },
            ],
            Icon::Log => &[
                Prim::Path { d: "M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01", fill: false, stroke: true },
            ],
            Icon::Logo => &[
                Prim::Rect { x: 1.5, y: 1.5, w: 6.0, h: 13.0, rx: 1.0, fill: true, stroke: false, dashed: false },
                Prim::Rect { x: 9.0, y: 1.5, w: 5.5, h: 6.0, rx: 1.0, fill: true, stroke: false, dashed: false },
                Prim::Rect { x: 9.0, y: 9.0, w: 5.5, h: 5.5, rx: 1.0, fill: true, stroke: false, dashed: false },
            ],
            Icon::Maximize => &[
                Prim::Rect { x: 3.5, y: 3.5, w: 9.0, h: 9.0, rx: 1.0, fill: false, stroke: true, dashed: false },
            ],
            Icon::Minimize => &[
                Prim::Path { d: "M3.5 8h9", fill: false, stroke: true },
            ],
            Icon::Monitor => &[
                Prim::Rect { x: 1.75, y: 2.75, w: 12.5, h: 8.5, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M5.5 13.75h5M8 11.25v2.5", fill: false, stroke: true },
            ],
            Icon::Monitors => &[
                Prim::Rect { x: 1.75, y: 5.25, w: 9.0, h: 6.5, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M5 2.75h8.25a1 1 0 0 1 1 1V9M4.25 14h4", fill: false, stroke: true },
            ],
            Icon::More => &[
                Prim::Circle { cx: 3.5, cy: 8.0, r: 1.1, fill: true, stroke: false },
                Prim::Circle { cx: 8.0, cy: 8.0, r: 1.1, fill: true, stroke: false },
                Prim::Circle { cx: 12.5, cy: 8.0, r: 1.1, fill: true, stroke: false },
            ],
            Icon::Move => &[
                Prim::Path { d: "M8 2v12M2 8h12M6 4l2-2 2 2M6 12l2 2 2-2M4 6L2 8l2 2M12 6l2 2-2 2", fill: false, stroke: true },
            ],
            Icon::Pause => &[
                Prim::Rect { x: 3.5, y: 3.0, w: 3.0, h: 10.0, rx: 1.0, fill: true, stroke: false, dashed: false },
                Prim::Rect { x: 9.5, y: 3.0, w: 3.0, h: 10.0, rx: 1.0, fill: true, stroke: false, dashed: false },
            ],
            Icon::Pin => &[
                Prim::Path { d: "M6 2.5h4l-.5 4.25 2 2.25h-7l2-2.25zM8 9v4.5", fill: false, stroke: true },
            ],
            Icon::Play => &[
                Prim::Path { d: "M4.75 3v10L13 8z", fill: true, stroke: true },
            ],
            Icon::Plus => &[
                Prim::Path { d: "M8 3v10M3 8h10", fill: false, stroke: true },
            ],
            Icon::Power => &[
                Prim::Path { d: "M8 2.25v5.5M4.6 4.4a5 5 0 1 0 6.8 0", fill: false, stroke: true },
            ],
            Icon::Refresh => &[
                Prim::Path { d: "M13 8a5 5 0 1 1-1.6-3.67M13 2.75v2.5h-2.5", fill: false, stroke: true },
            ],
            Icon::Resize => &[
                Prim::Path { d: "M9.5 2.75h3.75V6.5M6.5 13.25H2.75V9.5M13 3L9.25 6.75M3 13l3.75-3.75", fill: false, stroke: true },
            ],
            Icon::Search => &[
                Prim::Circle { cx: 7.0, cy: 7.0, r: 4.25, fill: false, stroke: true },
                Prim::Path { d: "M10.2 10.2l3.3 3.3", fill: false, stroke: true },
            ],
            Icon::Settings => &[
                Prim::Path { d: "M2.5 5h6M12 5h1.5M2.5 11H4M7.5 11h6", fill: false, stroke: true },
                Prim::Circle { cx: 10.25, cy: 5.0, r: 1.75, fill: false, stroke: true },
                Prim::Circle { cx: 5.75, cy: 11.0, r: 1.75, fill: false, stroke: true },
            ],
            Icon::Snap => &[
                Prim::Path { d: "M4 2.75v5a4 4 0 0 0 8 0v-5H9.5v5a1.5 1.5 0 0 1-3 0v-5zM4 5.25h2.5M9.5 5.25H12", fill: false, stroke: true },
            ],
            Icon::StatusDot => &[
                Prim::Circle { cx: 8.0, cy: 8.0, r: 3.0, fill: true, stroke: false },
            ],
            Icon::Stop => &[
                Prim::Rect { x: 3.5, y: 3.5, w: 9.0, h: 9.0, rx: 1.5, fill: true, stroke: false, dashed: false },
            ],
            Icon::Theme => &[
                Prim::Circle { cx: 8.0, cy: 8.0, r: 5.75, fill: false, stroke: true },
                Prim::Path { d: "M8 2.25a5.75 5.75 0 0 1 0 11.5z", fill: true, stroke: false },
            ],
            Icon::Trash => &[
                Prim::Path { d: "M2.75 4.25h10.5M6.25 4.25v-1.5h3.5v1.5M4.25 4.25l.5 8.5a1 1 0 0 0 1 1h4.5a1 1 0 0 0 1-1l.5-8.5M6.75 7v4M9.25 7v4", fill: false, stroke: true },
            ],
            Icon::Tray => &[
                Prim::Path { d: "M2.5 9.5v2.75a1 1 0 0 0 1 1h9a1 1 0 0 0 1-1V9.5M8 2.5v7M5.25 7L8 9.75 10.75 7", fill: false, stroke: true },
            ],
            Icon::Warning => &[
                Prim::Path { d: "M8 2.5l6 10.75H2zM8 6.5v3M8 11.25h.01", fill: false, stroke: true },
            ],
            Icon::Window => &[
                Prim::Rect { x: 2.0, y: 3.0, w: 12.0, h: 10.0, rx: 1.0, fill: false, stroke: true, dashed: false },
                Prim::Path { d: "M2 6h12", fill: false, stroke: true },
            ],
            Icon::Workspace => &[
                Prim::Path { d: "M8 2.25l5.75 3L8 8.25l-5.75-3zM2.25 8L8 11l5.75-3M2.25 10.75L8 13.75l5.75-3", fill: false, stroke: true },
            ],
            Icon::Zone => &[
                Prim::Rect { x: 2.5, y: 3.5, w: 11.0, h: 9.0, rx: 1.0, fill: false, stroke: true, dashed: false },
            ],
        }
    }

    /// Shapes for the icon inside `rect` (16 × 16 viewBox scaled to the rect).
    fn shapes(self, rect: Rect, color: Color32) -> Vec<Shape> {
        let scale = rect.width() / 16.0;
        let map = |p: Pt| Pos2::new(rect.min.x + p.0 * scale, rect.min.y + p.1 * scale);
        let width = STROKE_WIDTH * scale;
        let stroke = Stroke::new(width, color);
        let mut out = Vec::new();
        for prim in self.prims() {
            let (subpaths, fill, has_stroke, dashed) = match *prim {
                Prim::Path { d, fill, stroke } => {
                    (parse_path(d).unwrap_or_default(), fill, stroke, false)
                }
                Prim::Circle {
                    cx,
                    cy,
                    r,
                    fill,
                    stroke,
                } => {
                    let sub = Subpath {
                        points: circle_points(cx, cy, r),
                        closed: true,
                    };
                    (vec![sub], fill, stroke, false)
                }
                Prim::Rect {
                    x,
                    y,
                    w,
                    h,
                    rx,
                    fill,
                    stroke,
                    dashed,
                } => {
                    let sub = Subpath {
                        points: rounded_rect_points(x, y, w, h, rx),
                        closed: true,
                    };
                    (vec![sub], fill, stroke, dashed)
                }
            };
            for sub in subpaths {
                let pts: Vec<Pos2> = sub.points.iter().copied().map(map).collect();
                if pts.len() < 2 {
                    continue;
                }
                if fill && pts.len() >= 3 {
                    out.push(Shape::convex_polygon(pts.clone(), color, Stroke::NONE));
                }
                if !has_stroke {
                    continue;
                }
                if dashed {
                    let mut closed = pts.clone();
                    closed.push(pts[0]);
                    out.extend(Shape::dashed_line(
                        &closed,
                        stroke,
                        2.0 * scale,
                        2.4 * scale,
                    ));
                } else if sub.closed {
                    out.push(Shape::closed_line(pts, stroke));
                } else {
                    // Round caps: egui paths have butt ends, so add discs.
                    out.push(Shape::circle_filled(pts[0], width / 2.0, color));
                    out.push(Shape::circle_filled(pts[pts.len() - 1], width / 2.0, color));
                    out.push(Shape::line(pts, stroke));
                }
            }
        }
        out
    }

    /// Paints the icon into `rect` (the 16 × 16 viewBox scaled to the rect).
    pub fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        painter.extend(self.shapes(rect, color));
    }

    /// Allocates a square of `size` and paints the icon into it.
    pub fn ui(self, ui: &mut Ui, size: f32, color: Color32) -> Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        self.paint(ui.painter(), rect, color);
        response
    }
}

/// Stroke width in viewBox units.
const STROKE_WIDTH: f32 = 1.5;

/// One drawing primitive of an icon; fill uses the icon colour, stroke is 1.5 wide.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Prim {
    Path {
        d: &'static str,
        fill: bool,
        stroke: bool,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        fill: bool,
        stroke: bool,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rx: f32,
        fill: bool,
        stroke: bool,
        dashed: bool,
    },
}

/// A flattened sub-path in viewBox coordinates.
#[derive(Clone, Debug, PartialEq)]
struct Subpath {
    points: Vec<Pt>,
    closed: bool,
}

type Pt = (f32, f32);

fn circle_points(cx: f32, cy: f32, r: f32) -> Vec<Pt> {
    const N: usize = 32;
    (0..N)
        .map(|i| {
            let a = i as f32 / N as f32 * 2.0 * PI;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn rounded_rect_points(x: f32, y: f32, w: f32, h: f32, rx: f32) -> Vec<Pt> {
    let r = rx.min(w / 2.0).min(h / 2.0).max(0.0);
    if r <= 0.0 {
        return vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
    }
    const STEPS: usize = 4;
    let mut pts = Vec::new();
    // Corner centres with the start angle of each quarter turn, clockwise.
    let corners = [
        (x + w - r, y + r, -PI / 2.0),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, PI / 2.0),
        (x + r, y + r, PI),
    ];
    for (cx, cy, a0) in corners {
        for i in 0..=STEPS {
            let a = a0 + i as f32 / STEPS as f32 * PI / 2.0;
            pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts
}

/// Cursor over path data.
struct Scanner<'a> {
    b: &'a [u8],
    i: usize,
}

impl Scanner<'_> {
    fn skip_sep(&mut self) {
        while self.i < self.b.len()
            && (self.b[self.i].is_ascii_whitespace() || self.b[self.i] == b',')
        {
            self.i += 1;
        }
    }

    fn at_number(&mut self) -> bool {
        self.skip_sep();
        self.b
            .get(self.i)
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, b'.' | b'-' | b'+'))
    }

    fn number(&mut self) -> Option<f32> {
        self.skip_sep();
        let start = self.i;
        if matches!(self.b.get(self.i), Some(b'-' | b'+')) {
            self.i += 1;
        }
        while self.b.get(self.i).is_some_and(u8::is_ascii_digit) {
            self.i += 1;
        }
        if self.b.get(self.i) == Some(&b'.') {
            self.i += 1;
            while self.b.get(self.i).is_some_and(u8::is_ascii_digit) {
                self.i += 1;
            }
        }
        std::str::from_utf8(&self.b[start..self.i])
            .ok()?
            .parse()
            .ok()
    }

    /// Arc flags are single characters and may touch the next number.
    fn flag(&mut self) -> Option<bool> {
        self.skip_sep();
        let c = *self.b.get(self.i)?;
        self.i += 1;
        match c {
            b'0' => Some(false),
            b'1' => Some(true),
            _ => None,
        }
    }
}

fn cubic(p0: Pt, p1: Pt, p2: Pt, p3: Pt, out: &mut Vec<Pt>) {
    const N: usize = 10;
    for i in 1..=N {
        let t = i as f32 / N as f32;
        let u = 1.0 - t;
        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        out.push((
            a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
            a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
        ));
    }
}

/// Parameters of an SVG elliptical arc.
struct Arc {
    rx: f32,
    ry: f32,
    rot_deg: f32,
    large: bool,
    sweep: bool,
}

/// SVG elliptical arc (spec F.6.5), flattened; the last point is exactly `to`.
fn arc(from: Pt, a: Arc, to: Pt, out: &mut Vec<Pt>) {
    if from == to {
        return;
    }
    let (mut rx, mut ry) = (a.rx.abs(), a.ry.abs());
    if rx == 0.0 || ry == 0.0 {
        out.push(to);
        return;
    }
    let (sin_p, cos_p) = a.rot_deg.to_radians().sin_cos();
    let dx = (from.0 - to.0) / 2.0;
    let dy = (from.1 - to.1) / 2.0;
    let x1 = cos_p * dx + sin_p * dy;
    let y1 = -sin_p * dx + cos_p * dy;
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut coef = (num / den).max(0.0).sqrt();
    if a.large == a.sweep {
        coef = -coef;
    }
    let cxp = coef * rx * y1 / ry;
    let cyp = -coef * ry * x1 / rx;
    let cx = cos_p * cxp - sin_p * cyp + (from.0 + to.0) / 2.0;
    let cy = sin_p * cxp + cos_p * cyp + (from.1 + to.1) / 2.0;
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let theta = angle(1.0, 0.0, (x1 - cxp) / rx, (y1 - cyp) / ry);
    let mut delta = angle(
        (x1 - cxp) / rx,
        (y1 - cyp) / ry,
        (-x1 - cxp) / rx,
        (-y1 - cyp) / ry,
    );
    if !a.sweep && delta > 0.0 {
        delta -= 2.0 * PI;
    } else if a.sweep && delta < 0.0 {
        delta += 2.0 * PI;
    }
    let steps = ((delta.abs() / (PI / 16.0)).ceil() as usize).max(2);
    for i in 1..steps {
        let t = theta + delta * i as f32 / steps as f32;
        let (st, ct) = t.sin_cos();
        out.push((
            cx + rx * ct * cos_p - ry * st * sin_p,
            cy + rx * ct * sin_p + ry * st * cos_p,
        ));
    }
    out.push(to);
}

/// Parses and flattens SVG path data (`M L H V S A Z`, absolute and relative).
/// Returns `None` on malformed data.
fn parse_path(d: &str) -> Option<Vec<Subpath>> {
    let mut sc = Scanner {
        b: d.as_bytes(),
        i: 0,
    };
    let mut done: Vec<Subpath> = Vec::new();
    let mut cur: Vec<Pt> = Vec::new();
    let mut pos: Pt = (0.0, 0.0);
    let mut start: Pt = (0.0, 0.0);
    // Second control point of the previous cubic, for smooth `S` continuation.
    let mut last_ctrl: Option<Pt> = None;
    let mut cmd = b' ';
    let mut first = true;
    loop {
        sc.skip_sep();
        let Some(&c) = sc.b.get(sc.i) else { break };
        if c.is_ascii_alphabetic() {
            cmd = c;
            sc.i += 1;
            if first && !matches!(cmd, b'M' | b'm') {
                return None;
            }
            if matches!(cmd, b'z' | b'Z') {
                if cur.is_empty() {
                    return None;
                }
                done.push(Subpath {
                    points: std::mem::take(&mut cur),
                    closed: true,
                });
                pos = start;
                last_ctrl = None;
                continue;
            }
        } else if !sc.at_number() || matches!(cmd, b' ' | b'z' | b'Z') {
            return None;
        }
        first = false;
        let rel = cmd.is_ascii_lowercase();
        let (ox, oy) = if rel { pos } else { (0.0, 0.0) };
        let mut keep_ctrl = None;
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let p = (ox + sc.number()?, oy + sc.number()?);
                if !cur.is_empty() {
                    done.push(Subpath {
                        points: std::mem::take(&mut cur),
                        closed: false,
                    });
                }
                cur.push(p);
                pos = p;
                start = p;
                // Further pairs after M are implicit line-tos.
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' | b'H' | b'V' => {
                let p = match cmd.to_ascii_uppercase() {
                    b'L' => (ox + sc.number()?, oy + sc.number()?),
                    b'H' => (ox + sc.number()?, pos.1),
                    _ => (pos.0, oy + sc.number()?),
                };
                if cur.is_empty() {
                    cur.push(pos);
                }
                cur.push(p);
                pos = p;
            }
            b'S' => {
                let c2 = (ox + sc.number()?, oy + sc.number()?);
                let p = (ox + sc.number()?, oy + sc.number()?);
                let c1 = last_ctrl.map_or(pos, |l| (2.0 * pos.0 - l.0, 2.0 * pos.1 - l.1));
                if cur.is_empty() {
                    cur.push(pos);
                }
                cubic(pos, c1, c2, p, &mut cur);
                pos = p;
                keep_ctrl = Some(c2);
            }
            b'A' => {
                let rx = sc.number()?;
                let ry = sc.number()?;
                let rot_deg = sc.number()?;
                let large = sc.flag()?;
                let sweep = sc.flag()?;
                let p = (ox + sc.number()?, oy + sc.number()?);
                if cur.is_empty() {
                    cur.push(pos);
                }
                arc(
                    pos,
                    Arc {
                        rx,
                        ry,
                        rot_deg,
                        large,
                        sweep,
                    },
                    p,
                    &mut cur,
                );
                pos = p;
            }
            _ => return None,
        }
        last_ctrl = keep_ctrl;
    }
    if !cur.is_empty() {
        done.push(Subpath {
            points: cur,
            closed: false,
        });
    }
    if done.is_empty() {
        None
    } else {
        Some(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};
    use std::collections::HashMap;

    fn close(a: Pt, b: Pt) -> bool {
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
    }

    #[test]
    fn relative_and_absolute_lines() {
        let s = parse_path("M2 3l1 1h2v-2H0V9z").unwrap();
        assert_eq!(s.len(), 1);
        assert!(s[0].closed);
        let want = [
            (2.0, 3.0),
            (3.0, 4.0),
            (5.0, 4.0),
            (5.0, 2.0),
            (0.0, 2.0),
            (0.0, 9.0),
        ];
        assert_eq!(s[0].points.len(), want.len());
        for (p, w) in s[0].points.iter().zip(want) {
            assert!(close(*p, w), "{p:?} vs {w:?}");
        }
    }

    #[test]
    fn implicit_lineto_after_move_and_multiple_subpaths() {
        let s = parse_path("M1 1 2 2m3 3h1").unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].points, vec![(1.0, 1.0), (2.0, 2.0)]);
        assert_eq!(s[1].points, vec![(5.0, 5.0), (6.0, 5.0)]);
    }

    #[test]
    fn compact_numbers_parse() {
        let s = parse_path("M4.5 6.6h.01M10 4v-1.5h3.5").unwrap();
        assert!(close(s[0].points[1], (4.51, 6.6)));
        assert!(close(*s[1].points.last().unwrap(), (13.5, 2.5)));
    }

    #[test]
    fn arc_ends_at_target_and_stays_on_circle() {
        // Half circle with radius 4 from (4,8) to (12,8), sweep 1: passes over the top (y < 8).
        let s = parse_path("M4 8a4 4 0 0 1 8 0").unwrap();
        let pts = &s[0].points;
        assert!(close(*pts.last().unwrap(), (12.0, 8.0)));
        for p in pts {
            let r = ((p.0 - 8.0).powi(2) + (p.1 - 8.0).powi(2)).sqrt();
            assert!((r - 4.0).abs() < 1e-3, "{p:?}");
            assert!(p.1 <= 8.0 + 1e-3);
        }
        // Sweep 0 goes under.
        let s = parse_path("M4 8a4 4 0 0 0 8 0").unwrap();
        assert!(s[0].points.iter().all(|p| p.1 >= 8.0 - 1e-3));
    }

    #[test]
    fn arc_large_flag_and_compact_flags() {
        // Flags written without separators, as in refresh.svg ("1 1-1.6-3.67").
        let s = parse_path("M13 8a5 5 0 1 1-1.6-3.67").unwrap();
        let pts = &s[0].points;
        assert!(close(*pts.last().unwrap(), (11.4, 4.33)));
        let s2 = parse_path("M13 8a5 5 0 11-1.6-3.67").unwrap();
        assert_eq!(s2[0].points.len(), pts.len());
        // Large arc around centre (8,8) covers more than half a turn.
        assert!(pts.len() > 16);
    }

    #[test]
    fn arc_with_too_small_radius_is_scaled() {
        let s = parse_path("M0 0a1 1 0 0 1 10 0").unwrap();
        assert!(close(*s[0].points.last().unwrap(), (10.0, 0.0)));
        // Scaled to the half circle of radius 5.
        assert!(s[0].points.iter().any(|p| (p.1 + 5.0).abs() < 0.1));
    }

    #[test]
    fn smooth_cubic_starts_with_current_point_and_repeats() {
        let s = parse_path("M1.75 8S4 3.75 8 3.75 14.25 8 14.25 8z").unwrap();
        let pts = &s[0].points;
        assert!(close(pts[0], (1.75, 8.0)));
        assert!(close(*pts.last().unwrap(), (14.25, 8.0)));
        assert_eq!(pts.len(), 1 + 20);
        // Curve bulges upwards between the end points.
        assert!(pts.iter().any(|p| p.1 < 4.5));
    }

    #[test]
    fn malformed_data_is_rejected() {
        assert!(parse_path("").is_none());
        assert!(parse_path("L1 1").is_none());
        assert!(parse_path("M1").is_none());
        assert!(parse_path("M1 1Q2 2").is_none());
    }

    #[test]
    fn every_path_parses() {
        for icon in Icon::ALL {
            for prim in icon.prims() {
                if let Prim::Path { d, .. } = prim {
                    let subs = parse_path(d)
                        .unwrap_or_else(|| panic!("{} fails to parse: {d}", icon.name()));
                    for sub in subs {
                        assert!(sub.points.len() >= 2, "{}: {d}", icon.name());
                        for p in sub.points {
                            assert!(
                                p.0.is_finite()
                                    && p.1.is_finite()
                                    && (-1e-3..=16.001).contains(&p.0)
                                    && (-1e-3..=16.001).contains(&p.1),
                                "{}: {p:?} out of range in {d}",
                                icon.name()
                            );
                        }
                    }
                }
            }
        }
    }

    fn svg_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons")
    }

    /// `(tag, attributes)` of every drawing element in an SVG file.
    fn elements(svg: &str) -> Vec<(String, HashMap<String, String>)> {
        let mut out = Vec::new();
        let mut rest = &svg[svg.find('>').unwrap() + 1..];
        while let Some(lt) = rest.find('<') {
            let Some(end) = rest[lt..].find("/>").map(|e| lt + e) else {
                break;
            };
            let (tag, attrs) = rest[lt + 1..end].split_once(' ').unwrap();
            let mut map = HashMap::new();
            let mut a = attrs;
            while let Some((k, v)) = a.split_once("=\"") {
                let (val, tail) = v.split_once('"').unwrap();
                map.insert(k.trim().to_string(), val.to_string());
                a = tail;
            }
            out.push((tag.to_string(), map));
            rest = &rest[end + 2..];
        }
        out
    }

    fn num(a: &HashMap<String, String>, k: &str) -> f32 {
        a.get(k).map_or(0.0, |v| v.parse().unwrap())
    }

    #[test]
    fn every_icon_matches_its_svg() {
        for icon in Icon::ALL {
            let path = svg_dir().join(format!("{}.svg", icon.name()));
            let svg = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            let els = elements(&svg);
            let prims = icon.prims();
            assert_eq!(els.len(), prims.len(), "{}: primitive count", icon.name());
            for ((tag, a), prim) in els.iter().zip(prims) {
                let fill = a.get("fill").is_some_and(|f| f == "currentColor");
                let stroke = a.get("stroke").is_none_or(|s| s != "none");
                let ok = match (tag.as_str(), *prim) {
                    (
                        "path",
                        Prim::Path {
                            d,
                            fill: f,
                            stroke: s,
                        },
                    ) => d == a["d"] && f == fill && s == stroke,
                    (
                        "circle",
                        Prim::Circle {
                            cx,
                            cy,
                            r,
                            fill: f,
                            stroke: s,
                        },
                    ) => {
                        cx == num(a, "cx")
                            && cy == num(a, "cy")
                            && r == num(a, "r")
                            && f == fill
                            && s == stroke
                    }
                    (
                        "rect",
                        Prim::Rect {
                            x,
                            y,
                            w,
                            h,
                            rx,
                            fill: f,
                            stroke: s,
                            dashed,
                        },
                    ) => {
                        x == num(a, "x")
                            && y == num(a, "y")
                            && w == num(a, "width")
                            && h == num(a, "height")
                            && rx == num(a, "rx")
                            && f == fill
                            && s == stroke
                            && dashed == a.contains_key("stroke-dasharray")
                    }
                    _ => false,
                };
                assert!(ok, "{}: {tag} {a:?} differs from {prim:?}", icon.name());
            }
        }
    }

    #[test]
    fn every_svg_has_an_icon() {
        let mut files: Vec<String> = std::fs::read_dir(svg_dir())
            .unwrap()
            .filter_map(|e| {
                let p = e.unwrap().path();
                (p.extension()? == "svg")
                    .then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
            })
            .collect();
        files.sort();
        let mut names: Vec<&str> = Icon::ALL.iter().map(|i| i.name()).collect();
        names.sort();
        assert_eq!(files, names);
    }

    #[test]
    fn paint_stays_inside_rect() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(32.0, 32.0));
        // Stroke of 1.5 viewBox units at scale 2 is 3 px; half of it may reach over the edge.
        let tol = STROKE_WIDTH + 0.05;
        for icon in Icon::ALL {
            let shapes = icon.shapes(rect, crate::ui::theme::dark().text_primary);
            assert!(!shapes.is_empty(), "{}", icon.name());
            for s in shapes {
                let b = s.visual_bounding_rect();
                assert!(
                    rect.expand(tol).contains_rect(b),
                    "{}: {b:?} outside {rect:?}",
                    icon.name()
                );
            }
        }
    }

    #[test]
    fn paint_emits_shapes() {
        let ctx = eframe::egui::Context::default();
        let out = ctx.run(Default::default(), |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                Icon::Stop.ui(ui, 16.0, crate::ui::theme::dark().text_primary);
            });
        });
        let has_icon_shape = out
            .shapes
            .iter()
            .any(|s| matches!(s.shape, Shape::Vec(_) | Shape::Path(_)));
        assert!(has_icon_shape);
    }
}
