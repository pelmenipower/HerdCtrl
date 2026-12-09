//! Window regions computed from the window size.
#![allow(dead_code)] // design-v1: wired in T12

use super::theme::tokens;
use eframe::egui::{pos2, vec2, Color32, Rect, Stroke, Ui};

/// Below this window width the inspector floats over the work area.
pub const OVERLAY_BELOW: f32 = 1100.0;
/// The event log never takes more than this share of the window height.
const LOG_SHARE: f32 = 0.4;

/// Navigation width: 190 below 1100, 220 from 1400, else 200.
pub fn nav_width(window_width: f32) -> f32 {
    if window_width < OVERLAY_BELOW {
        190.0
    } else if window_width >= 1400.0 {
        220.0
    } else {
        200.0
    }
}

/// Inspector width: 260 below 1200, 280 from 1400, else 270.
pub fn inspector_width(window_width: f32) -> f32 {
    if window_width < 1200.0 {
        260.0
    } else if window_width >= 1400.0 {
        280.0
    } else {
        270.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regions {
    pub header: Rect,
    pub nav: Rect,
    pub work: Rect,
    pub inspector: Option<Rect>,
    pub inspector_overlay: bool,
    pub log: Option<Rect>,
    pub footer: Rect,
}

/// Splits `screen` into the window regions. `inspector` and `log` are animated opening
/// degrees in 0..=1 (0 gives `None`). Below `OVERLAY_BELOW` the inspector overlays the work
/// area; above it takes width from it. Either way it slides in from the right edge.
pub fn regions(screen: Rect, inspector: f32, log: f32, log_wanted: f32) -> Regions {
    let inspector = inspector.clamp(0.0, 1.0);
    let log = log.clamp(0.0, 1.0);
    let width = screen.width();
    let header = Rect::from_min_size(screen.min, vec2(width, tokens::HEADER));
    let footer = Rect::from_min_size(
        pos2(
            screen.min.x,
            (screen.max.y - tokens::FOOTER).max(header.max.y),
        ),
        vec2(width, tokens::FOOTER),
    );
    let log_height = log_wanted.min(LOG_SHARE * screen.height()).max(0.0) * log;
    let log_height = log_height.min((footer.min.y - header.max.y).max(0.0));
    let log_rect = (log > 0.0 && log_height > 0.0).then(|| {
        Rect::from_min_max(
            pos2(screen.min.x, footer.min.y - log_height),
            pos2(screen.max.x, footer.min.y),
        )
    });
    let body_bottom = footer.min.y - log_height;
    let body_top = header.max.y;
    let nav = Rect::from_min_max(
        pos2(screen.min.x, body_top),
        pos2(screen.min.x + nav_width(width), body_bottom),
    );
    let overlay = width < OVERLAY_BELOW;
    let inspector_rect = (inspector > 0.0).then(|| {
        let inspector_width = inspector_width(width);
        Rect::from_min_size(
            pos2(screen.max.x - inspector_width * inspector, body_top),
            vec2(inspector_width, body_bottom - body_top),
        )
    });
    let work_right = match inspector_rect {
        Some(rect) if !overlay => rect.min.x,
        _ => screen.max.x,
    };
    let work = Rect::from_min_max(pos2(nav.max.x, body_top), pos2(work_right, body_bottom));
    Regions {
        header,
        nav,
        work,
        inspector: inspector_rect,
        inspector_overlay: overlay,
        log: log_rect,
        footer,
    }
}

/// The edge of a region that carries the 1 px separator line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

/// Fills `ui.max_rect()` and draws a 1 px `border_subtle` line along `edge`.
pub fn paint_panel(ui: &Ui, fill: Color32, edge: Edge) {
    let p = super::theme::palette(ui.ctx());
    let rect = ui.max_rect();
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, fill);
    let stroke = Stroke::new(1.0_f32, p.border_subtle);
    let (a, b) = match edge {
        Edge::Top => (rect.left_top(), rect.right_top()),
        Edge::Bottom => (rect.left_bottom(), rect.right_bottom()),
        Edge::Left => (rect.left_top(), rect.left_bottom()),
        Edge::Right => (rect.right_top(), rect.right_bottom()),
    };
    let shift = match edge {
        Edge::Top => vec2(0.0, 0.5),
        Edge::Bottom => vec2(0.0, -0.5),
        Edge::Left => vec2(0.5, 0.0),
        Edge::Right => vec2(-0.5, 0.0),
    };
    painter.line_segment([a + shift, b + shift], stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(width: f32, height: f32) -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height))
    }

    #[test]
    fn widths_follow_the_window_width() {
        assert_eq!(nav_width(960.0), 190.0);
        assert_eq!(nav_width(1099.0), 190.0);
        assert_eq!(nav_width(1100.0), 200.0);
        assert_eq!(nav_width(1399.0), 200.0);
        assert_eq!(nav_width(1400.0), 220.0);
        assert_eq!(inspector_width(1199.0), 260.0);
        assert_eq!(inspector_width(1200.0), 270.0);
        assert_eq!(inspector_width(1399.0), 270.0);
        assert_eq!(inspector_width(1400.0), 280.0);
    }

    #[test]
    fn default_window_has_the_designed_regions() {
        let r = regions(screen(1280.0, 800.0), 1.0, 0.0, 0.0);
        assert_eq!(r.header.height(), 68.0);
        assert_eq!(r.footer.height(), 48.0);
        assert_eq!(r.header.width(), 1280.0);
        assert_eq!(r.footer.width(), 1280.0);
        assert_eq!(r.nav.width(), 200.0);
        let inspector = r.inspector.unwrap();
        assert_eq!(inspector.width(), 270.0);
        assert!(!r.inspector_overlay);
        assert_eq!(r.work.width(), 1280.0 - 200.0 - 270.0);
        assert!(r.work.width() >= 560.0);
        assert_eq!(r.log, None);
        assert_eq!(r.work.min.y, 68.0);
        assert_eq!(r.work.max.y, 800.0 - 48.0);
        assert_eq!(r.work.min.x, r.nav.max.x);
        assert_eq!(r.work.max.x, inspector.min.x);
    }

    #[test]
    fn without_inspector_the_work_area_takes_the_width() {
        let r = regions(screen(1280.0, 800.0), 0.0, 0.0, 0.0);
        assert_eq!(r.inspector, None);
        assert_eq!(r.work.max.x, 1280.0);
    }

    #[test]
    fn inspector_slides_in_from_the_right() {
        let r = regions(screen(1280.0, 800.0), 0.5, 0.0, 0.0);
        let inspector = r.inspector.unwrap();
        assert_eq!(inspector.min.x, 1280.0 - 135.0);
        assert_eq!(r.work.max.x, inspector.min.x);
        let overlay = regions(screen(1000.0, 700.0), 0.5, 0.0, 0.0);
        let inspector = overlay.inspector.unwrap();
        assert_eq!(inspector.min.x, 1000.0 - 130.0);
        assert_eq!(overlay.work.max.x, 1000.0);
    }

    #[test]
    fn below_1100_the_inspector_overlays_the_work_area() {
        let r = regions(screen(960.0, 600.0), 1.0, 0.0, 0.0);
        assert!(r.inspector_overlay);
        let inspector = r.inspector.unwrap();
        assert_eq!(inspector.width(), 260.0);
        assert_eq!(inspector.max.x, 960.0);
        assert_eq!(r.work.max.x, 960.0, "work keeps its width under an overlay");
        assert_eq!(r.work.width(), 960.0 - 190.0);
        assert!(!regions(screen(1100.0, 700.0), 1.0, 0.0, 0.0).inspector_overlay);
    }

    #[test]
    fn log_sits_above_the_footer_and_stays_within_40_percent() {
        let r = regions(screen(1280.0, 800.0), 1.0, 1.0, 5000.0);
        let log = r.log.unwrap();
        assert_eq!(log.height(), 320.0);
        assert_eq!(log.max.y, r.footer.min.y);
        assert_eq!(log.width(), 1280.0);
        assert_eq!(r.work.max.y, log.min.y);
        assert_eq!(r.nav.max.y, log.min.y);
        let small = regions(screen(1280.0, 800.0), 1.0, 1.0, 36.0);
        assert_eq!(small.log.unwrap().height(), 36.0);
        let half = regions(screen(1280.0, 800.0), 1.0, 0.5, 100.0);
        assert_eq!(half.log.unwrap().height(), 50.0);
    }

    #[test]
    fn minimum_window_keeps_room_for_the_map() {
        let r = regions(screen(960.0, 600.0), 1.0, 1.0, 5000.0);
        let log = r.log.unwrap();
        assert!(log.height() <= 0.4 * 600.0);
        assert!(r.work.height() >= 240.0, "work {}", r.work.height());
        assert!(r.work.width() >= 560.0);
    }
}
