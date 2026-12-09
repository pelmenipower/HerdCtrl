//! Inspector frame around the zone editor (panel or overlay).
#![allow(dead_code)] // design-v1: wired in T12

use super::theme::{self, tokens};
use eframe::egui::{self, Order, Rect, Sense, Stroke, UiBuilder};

const PADDING: f32 = 20.0;

/// Draws the inspector frame in `rect`: `bg_surface`, a 1 px `border_subtle` line on the left,
/// 20 px padding and a vertical scroll area. The caller slides `rect` for the open/close
/// animation (`layout::regions`). With `overlay` the frame is a foreground `Area` at
/// `rect.min`; the result is true when the user clicked outside it (close requested).
pub fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    overlay: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> bool {
    if !overlay {
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        frame(&mut child, rect, add_contents);
        return false;
    }
    let area = egui::Area::new(egui::Id::new("inspector-overlay"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ui.ctx(), |ui| {
            ui.set_clip_rect(rect);
            frame(ui, rect, add_contents);
        });
    let overlay_layer = area.response.layer_id;
    let ctx = ui.ctx();
    let pressed = ctx.input(|input| {
        input
            .pointer
            .primary_pressed()
            .then(|| input.pointer.interact_pos())
            .flatten()
    });
    // Popups (combo boxes, tooltips) and dialogs above the work area are not outside.
    pressed.is_some_and(|pos| {
        !rect.contains(pos)
            && ctx
                .layer_id_at(pos)
                .is_none_or(|layer| layer != overlay_layer && layer.order < Order::Foreground)
    })
}

fn frame(ui: &mut egui::Ui, rect: Rect, add_contents: impl FnOnce(&mut egui::Ui)) {
    let p = theme::palette(ui.ctx());
    // Swallows pointer input so clicks do not reach the work area behind the inspector.
    ui.allocate_rect(rect, Sense::click_and_drag());
    ui.painter().rect_filled(rect, 0.0, p.bg_surface);
    ui.painter().line_segment(
        [rect.left_top(), rect.left_bottom()],
        Stroke::new(1.0_f32, p.border_subtle),
    );
    let inner = Rect::from_min_max(
        rect.min + egui::vec2(PADDING + 1.0, PADDING),
        rect.max - egui::vec2(PADDING, PADDING),
    );
    let mut content = ui.new_child(UiBuilder::new().max_rect(inner));
    content.set_clip_rect(rect.intersect(ui.clip_rect()));
    content.spacing_mut().item_spacing.y = tokens::SPACE[2];
    egui::ScrollArea::vertical()
        .id_salt("inspector-scroll")
        .auto_shrink([false, false])
        .show(&mut content, |ui| {
            ui.set_width(inner.width());
            add_contents(ui);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    struct Fixture {
        overlay: bool,
        closed: bool,
    }

    fn harness<'a>(overlay: bool) -> Harness<'a, Fixture> {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(egui::vec2(800.0, 500.0))
            .build_state(
                move |ctx, f: &mut Fixture| {
                    if !installed {
                        theme::install(ctx);
                        installed = true;
                        return;
                    }
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let rect =
                            Rect::from_min_size(egui::pos2(530.0, 0.0), egui::vec2(270.0, 500.0));
                        f.closed |= show(ui, rect, f.overlay, |ui| {
                            ui.label("inside");
                        });
                    });
                },
                Fixture {
                    overlay,
                    closed: false,
                },
            );
        harness.run_steps(3);
        harness
    }

    #[test]
    fn panel_shows_its_contents() {
        let harness = harness(false);
        assert!(harness.query_by_label("inside").is_some());
    }

    #[test]
    fn overlay_closes_on_a_click_outside_only() {
        let mut harness = harness(true);
        assert!(harness.query_by_label("inside").is_some());
        harness.get_by_label("inside").click();
        harness.run_steps(2);
        assert!(!harness.state().closed);
        // A press at a point left of the inspector asks to close.
        harness.input_mut().events.push(egui::Event::PointerButton {
            pos: egui::pos2(100.0, 200.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        harness.run_steps(2);
        assert!(harness.state().closed);
    }

    #[test]
    fn panel_never_asks_to_close() {
        let mut harness = harness(false);
        harness.input_mut().events.push(egui::Event::PointerButton {
            pos: egui::pos2(100.0, 200.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        harness.run_steps(2);
        assert!(!harness.state().closed);
    }
}
