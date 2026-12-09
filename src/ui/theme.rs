//! The "Command Center" look: tokens as palettes for dark and light, embedded IBM Plex fonts,
//! motion helpers and the styled building blocks (buttons, fields, chips).
#![allow(dead_code)] // design-v1: wired in T12

use super::icons::Icon;
use eframe::egui::{
    self, epaint::Shadow, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily,
    FontId, Frame, Layout, Margin, Painter, Pos2, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Theme, Ui, UiBuilder, Vec2, Visuals, WidgetInfo,
    WidgetText, WidgetType,
};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};

pub mod tokens;

/// The color roles of one theme; values come from `tokens`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub bg_base: Color32,
    pub bg_surface: Color32,
    pub bg_raised: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub status_ok: Color32,
    pub status_ok_soft: Color32,
    pub status_run: Color32,
    pub status_idle: Color32,
    pub status_error: Color32,
    pub status_error_soft: Color32,
    pub text_danger: Color32,
    pub focus_ring: Color32,
    legacy: LegacyRoles, // compat(T12)
}

/// Old role names, resolved through `Deref` until the callers move to the new fields.
#[allow(dead_code)] // compat(T12)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegacyRoles {
    pub bg: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent_on: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub monitor: Color32,
    pub monitor_edge: Color32,
    pub hatch: Color32,
    pub zone: Color32,
    pub zone_edge: Color32,
}

#[allow(dead_code)] // compat(T12)
impl std::ops::Deref for Palette {
    type Target = LegacyRoles;
    fn deref(&self) -> &LegacyRoles {
        &self.legacy
    }
}

fn rgba(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// Builds a palette from one token module (`dark` or `light` share their constant names).
macro_rules! palette_from {
    ($t:ident) => {{
        use tokens::$t as t;
        let bg_base = rgba(t::BG_BASE);
        let bg_surface = rgba(t::BG_SURFACE);
        let bg_raised = rgba(t::BG_RAISED);
        let border_subtle = rgba(t::BORDER_SUBTLE);
        let border_strong = rgba(t::BORDER_STRONG);
        let text_primary = rgba(t::TEXT_PRIMARY);
        let text_muted = rgba(t::TEXT_MUTED);
        let accent = rgba(t::ACCENT);
        let on_accent = rgba(t::ON_ACCENT);
        let status_ok = rgba(t::STATUS_OK);
        let status_error = rgba(t::STATUS_ERROR);
        let status_error_soft = rgba(t::STATUS_ERROR_SOFT);
        let accent_soft = rgba(t::ACCENT_SOFT);
        Palette {
            bg_base,
            bg_surface,
            bg_raised,
            border_subtle,
            border_strong,
            text_primary,
            text_muted,
            accent,
            accent_hover: rgba(t::ACCENT_HOVER),
            accent_pressed: rgba(t::ACCENT_PRESSED),
            accent_soft,
            on_accent,
            status_ok,
            status_ok_soft: rgba(t::STATUS_OK_SOFT),
            status_run: rgba(t::STATUS_RUN),
            status_idle: rgba(t::STATUS_IDLE),
            status_error,
            status_error_soft,
            text_danger: rgba(t::TEXT_DANGER),
            focus_ring: rgba(t::FOCUS_RING),
            legacy: LegacyRoles {
                bg: bg_base,
                panel: bg_surface,
                raised: bg_raised,
                hover: bg_raised,
                border: border_subtle,
                text: text_primary,
                muted: text_muted,
                accent_on: on_accent,
                ok: status_ok,
                warn: text_muted,
                warn_soft: bg_raised,
                danger: status_error,
                danger_soft: status_error_soft,
                monitor: bg_base,
                monitor_edge: border_strong,
                hatch: border_subtle,
                zone: bg_raised,
                zone_edge: border_strong,
            },
        }
    }};
}

pub fn dark() -> Palette {
    palette_from!(dark)
}

pub fn light() -> Palette {
    palette_from!(light)
}

/// The palette of the theme the context currently shows.
pub fn palette(ctx: &egui::Context) -> Palette {
    match ctx.theme() {
        Theme::Dark => dark(),
        Theme::Light => light(),
    }
}

/// WCAG contrast ratio of two opaque colors (alpha is ignored).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(c: Color32) -> f32 {
        let channel = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Color for status TEXT: the status color if it reads at 4.5:1 on both grounds, else the
/// primary text color. Dots, borders and icons always use the real status color.
pub fn status_text(p: &Palette, status: Color32) -> Color32 {
    if contrast(status, p.bg_surface) >= 4.5 && contrast(status, p.bg_base) >= 4.5 {
        status
    } else {
        p.text_primary
    }
}

/// Linear mix in sRGB bytes, `t` clamped to 0..=1 (for hover transitions).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

pub const FAMILY_MEDIUM: &str = "medium";
pub const FAMILY_SEMIBOLD: &str = "semibold";
pub const FAMILY_BOLD: &str = "bold";

pub fn medium() -> FontFamily {
    FontFamily::Name(FAMILY_MEDIUM.into())
}

pub fn semibold() -> FontFamily {
    FontFamily::Name(FAMILY_SEMIBOLD.into())
}

pub fn bold() -> FontFamily {
    FontFamily::Name(FAMILY_BOLD.into())
}

/// Semibold, for headings and names.
#[allow(dead_code)] // compat(T12)
pub fn strong_family() -> FontFamily {
    semibold()
}

/// Embeds the fonts and installs both themes' visuals, the shared spacing and text styles.
pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_visuals_of(Theme::Dark, visuals(&dark(), true));
    ctx.set_visuals_of(Theme::Light, visuals(&light(), false));
    install_spacing(ctx);
}

/// IBM Plex Sans Condensed and IBM Plex Mono are the only fonts: egui's bundled ones (about
/// 1 MB resident) are left out, so every symbol in the UI must exist in these or be painted.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();
    for (name, bytes) in [
        (
            "plex-regular",
            &include_bytes!("../../assets/fonts/IBMPlexSansCondensed-Regular.ttf")[..],
        ),
        (
            "plex-medium",
            &include_bytes!("../../assets/fonts/IBMPlexSansCondensed-Medium.ttf")[..],
        ),
        (
            "plex-semibold",
            &include_bytes!("../../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf")[..],
        ),
        (
            "plex-bold",
            &include_bytes!("../../assets/fonts/IBMPlexSansCondensed-Bold.ttf")[..],
        ),
        (
            "plex-mono",
            &include_bytes!("../../assets/fonts/IBMPlexMono-Regular.ttf")[..],
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    // Each family falls back to the other fonts for glyphs it lacks.
    for (family, order) in [
        (FontFamily::Proportional, ["plex-regular", "plex-mono"]),
        (FontFamily::Monospace, ["plex-mono", "plex-regular"]),
    ] {
        fonts
            .families
            .insert(family, order.iter().map(|name| name.to_string()).collect());
    }
    for (family, first) in [
        (medium(), "plex-medium"),
        (semibold(), "plex-semibold"),
        (bold(), "plex-bold"),
    ] {
        fonts.families.insert(
            family,
            [first, "plex-regular", "plex-mono"]
                .iter()
                .map(|name| name.to_string())
                .collect(),
        );
    }
    ctx.set_fonts(fonts);
}

/// The type roles of the design: size, family, tracking and case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Heading,
    Title,
    Body,
    Strong,
    Primary,
    Label,
    Mono,
    Caption,
}

impl Role {
    pub fn font(self) -> FontId {
        match self {
            Self::Heading => FontId::new(20.0, semibold()),
            Self::Title => FontId::new(17.0, semibold()),
            Self::Body => FontId::new(14.0, FontFamily::Proportional),
            Self::Strong => FontId::new(14.0, semibold()),
            Self::Primary => FontId::new(15.0, bold()),
            Self::Label => FontId::new(12.0, medium()),
            Self::Mono => FontId::new(12.0, FontFamily::Monospace),
            Self::Caption => FontId::new(11.0, FontFamily::Monospace),
        }
    }

    /// Extra letter spacing in px (0.08 em for Primary, 0.1 em for Label).
    pub fn letter_spacing(self) -> f32 {
        match self {
            Self::Primary | Self::Label => 1.2,
            _ => 0.0,
        }
    }

    pub fn uppercase(self) -> bool {
        matches!(self, Self::Primary | Self::Label)
    }
}

/// Rich text in a role's font, tracking and case; the caller sets the color.
pub fn text(role: Role, text: impl Into<String>) -> RichText {
    let text = text.into();
    let text = if role.uppercase() {
        text.to_uppercase()
    } else {
        text
    };
    RichText::new(text)
        .font(role.font())
        .extra_letter_spacing(role.letter_spacing())
}

fn install_spacing(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.menu_margin = Margin::same(6);
        style.spacing.window_margin = Margin::same(20);
        style.interaction.selectable_labels = false;
        style.text_styles = [
            (TextStyle::Small, Role::Caption.font()),
            (TextStyle::Body, Role::Body.font()),
            (TextStyle::Button, Role::Body.font()),
            (TextStyle::Heading, Role::Heading.font()),
            (TextStyle::Monospace, Role::Mono.font()),
            (TextStyle::Name("title".into()), Role::Title.font()),
            (TextStyle::Name("label".into()), Role::Label.font()),
            (TextStyle::Name("strong".into()), Role::Strong.font()),
            (TextStyle::Name("primary".into()), Role::Primary.font()),
        ]
        .into();
    });
}

fn visuals(p: &Palette, dark: bool) -> Visuals {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let control = CornerRadius::same(4);
    let panel = CornerRadius::same(6);
    v.panel_fill = p.bg_surface;
    v.window_fill = p.bg_surface;
    v.extreme_bg_color = p.bg_surface;
    v.faint_bg_color = p.bg_raised;
    v.code_bg_color = p.bg_raised;
    v.window_stroke = Stroke::new(1.0_f32, p.border_subtle);
    v.window_corner_radius = panel;
    v.menu_corner_radius = panel;
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    v.hyperlink_color = p.status_run;
    v.warn_fg_color = p.text_muted;
    v.error_fg_color = p.text_danger;
    v.text_cursor.stroke = Stroke::new(2.0_f32, p.accent);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.bg_surface;
    w.noninteractive.weak_bg_fill = p.bg_surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.inactive.bg_fill = p.bg_surface;
    w.inactive.weak_bg_fill = p.bg_surface;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.hovered.bg_fill = p.bg_raised;
    w.hovered.weak_bg_fill = p.bg_raised;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.active.bg_fill = p.bg_base;
    w.active.weak_bg_fill = p.bg_base;
    w.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    w.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.open.bg_fill = p.bg_surface;
    w.open.weak_bg_fill = p.bg_surface;
    w.open.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    w.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    for state in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        state.corner_radius = control;
        state.expansion = 0.0;
    }
    v
}

// ---- Motion ----

/// Durations in seconds (and the reduced-motion flag) for transitions and the placing pulse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub hover: f32,
    pub select: f32,
    pub panel: f32,
    pub pulse: f32,
    pub reduced: bool,
}

impl Motion {
    pub const FULL: Motion = Motion {
        hover: tokens::MOTION_HOVER_MS as f32 / 1000.0,
        select: tokens::MOTION_SELECT_MS as f32 / 1000.0,
        panel: tokens::MOTION_PANEL_MS as f32 / 1000.0,
        pulse: tokens::MOTION_PLACING_PULSE_MS as f32 / 1000.0,
        reduced: false,
    };
    pub const REDUCED: Motion = Motion {
        hover: 0.0,
        select: 0.0,
        panel: 0.0,
        pulse: tokens::MOTION_PLACING_PULSE_MS as f32 / 1000.0,
        reduced: true,
    };
}

fn reduced_motion_id() -> egui::Id {
    egui::Id::new("herdctrl-reduced-motion")
}

/// Stores the system's reduced-motion setting in the context.
pub fn set_reduced_motion(ctx: &egui::Context, reduced: bool) {
    ctx.data_mut(|data| data.insert_temp(reduced_motion_id(), reduced));
}

/// The motion in effect; full unless `set_reduced_motion(ctx, true)` was called.
pub fn motion(ctx: &egui::Context) -> Motion {
    if ctx
        .data(|data| data.get_temp::<bool>(reduced_motion_id()))
        .unwrap_or(false)
    {
        Motion::REDUCED
    } else {
        Motion::FULL
    }
}

/// cubic-bezier(0.2, 0, 0, 1) for `t` in 0..=1 (clamped).
pub fn ease(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    // x(s) = 3(1-s)^2 s 0.2 + s^3 is monotonic on 0..=1; bisect for x(s) = t.
    let x = |s: f32| 0.6 * s * (1.0 - s) * (1.0 - s) + s * s * s;
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..32 {
        let mid = (lo + hi) / 2.0;
        if x(mid) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let s = (lo + hi) / 2.0;
    // y(s) = 3(1-s) s^2 + s^3 for control points y = 0 and y = 1.
    (3.0 * (1.0 - s) * s * s + s * s * s).clamp(0.0, 1.0)
}

/// Animates a bool to 0..=1 over `seconds` with the design's easing.
pub fn animate(ctx: &egui::Context, id: egui::Id, on: bool, seconds: f32) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, seconds, ease)
}

/// Opacity of the placing pulse: 0.18 +- 0.06 over the pulse period; fixed 0.12 when reduced.
pub fn pulse(time: f64, motion: Motion) -> f32 {
    if motion.reduced {
        return 0.12;
    }
    0.18 + 0.06 * (std::f64::consts::TAU * time / f64::from(motion.pulse)).sin() as f32
}

/// The accent at the pulse's opacity.
pub fn pulse_fill(p: &Palette, time: f64, motion: Motion) -> Color32 {
    let alpha = (pulse(time, motion) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), alpha)
}

// ---- Building blocks ----

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Primary,
    Secondary,
    Toolbar { selected: bool },
    Ghost,
    Danger,
}

fn galley(ui: &Ui, rich: RichText) -> Arc<egui::Galley> {
    WidgetText::from(rich).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    )
}

/// Painter for a control: disabled controls are drawn at 40 % without egui's own fade.
fn control_painter(ui: &Ui, enabled: bool) -> Painter {
    let mut painter = ui.painter().clone();
    if !enabled {
        painter.set_fade_to_color(None);
        painter.set_opacity(0.4);
    }
    painter
}

fn button_base(
    ui: &mut Ui,
    look: Look,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> Response {
    let (height, min_width, role) = match look {
        Look::Primary => (tokens::CONTROL_PRIMARY, 140.0, Role::Primary),
        Look::Secondary | Look::Danger => (tokens::CONTROL_SECONDARY, 0.0, Role::Body),
        Look::Toolbar { .. } | Look::Ghost => (tokens::CONTROL_COMPACT, 0.0, Role::Body),
    };
    ui.add_enabled_ui(enabled, |ui| {
        let p = palette(ui.ctx());
        let motion = motion(ui.ctx());
        let measure = galley(ui, text(role, label));
        let gap = if icon.is_some() && !label.is_empty() {
            8.0
        } else {
            0.0
        };
        let icon_width = if icon.is_some() { tokens::ICON } else { 0.0 };
        let content = icon_width + gap + measure.size().x;
        let width = (content + 24.0).max(min_width);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
        if ui.is_rect_visible(rect) {
            let hover = animate(
                ui.ctx(),
                response.id.with("hover"),
                response.hovered() && enabled,
                motion.hover,
            );
            let pressed = enabled && response.is_pointer_button_down_on();
            let (fill, stroke, color) = match look {
                Look::Primary => (
                    if pressed {
                        p.accent_pressed
                    } else {
                        mix(p.accent, p.accent_hover, hover)
                    },
                    Stroke::NONE,
                    p.on_accent,
                ),
                Look::Secondary => (
                    if pressed {
                        p.bg_base
                    } else {
                        mix(p.bg_surface, p.bg_raised, hover)
                    },
                    Stroke::new(1.0_f32, p.border_subtle),
                    p.text_primary,
                ),
                Look::Toolbar { selected: true } => (
                    p.accent_soft,
                    Stroke::new(1.0_f32, p.accent),
                    p.text_primary,
                ),
                Look::Toolbar { selected: false } => (
                    if pressed {
                        p.bg_base
                    } else {
                        mix(p.bg_surface, p.bg_raised, hover)
                    },
                    Stroke::new(1.0_f32, p.border_subtle),
                    p.text_primary,
                ),
                Look::Ghost => (
                    p.bg_raised.gamma_multiply(hover),
                    Stroke::NONE,
                    mix(p.text_muted, p.text_primary, hover),
                ),
                Look::Danger => (
                    p.bg_raised.gamma_multiply(hover),
                    Stroke::new(1.0_f32, p.border_subtle),
                    p.text_danger,
                ),
            };
            let painter = control_painter(ui, enabled);
            painter.rect(
                rect,
                tokens::RADIUS_CONTROL,
                fill,
                stroke,
                StrokeKind::Inside,
            );
            let mut x = rect.center().x - content / 2.0;
            if let Some(icon) = icon {
                icon.paint(
                    &painter,
                    Rect::from_min_size(
                        Pos2::new(x, rect.center().y - tokens::ICON / 2.0),
                        Vec2::splat(tokens::ICON),
                    ),
                    color,
                );
                x += icon_width + gap;
            }
            if !label.is_empty() {
                let shown = galley(ui, text(role, label).color(color));
                let pos = Pos2::new(x, rect.center().y - shown.size().y / 2.0);
                painter.galley(pos, shown, color);
            }
            if response.has_focus() {
                focus_ring(&painter, rect, tokens::RADIUS_CONTROL);
            }
        }
        response
    })
    .inner
}

/// The one gold call to action (launch, abort): 44 high, uppercase, icon and text on the accent.
pub fn primary_button(ui: &mut Ui, icon: Icon, text: &str, enabled: bool) -> Response {
    button_base(ui, Look::Primary, Some(icon), text, enabled)
}

pub fn secondary_button(ui: &mut Ui, icon: Option<Icon>, text: &str, enabled: bool) -> Response {
    button_base(ui, Look::Secondary, icon, text, enabled)
}

pub fn toolbar_button(
    ui: &mut Ui,
    icon: Option<Icon>,
    text: &str,
    selected: bool,
    enabled: bool,
) -> Response {
    button_base(ui, Look::Toolbar { selected }, icon, text, enabled)
}

pub fn ghost_button(ui: &mut Ui, icon: Option<Icon>, text: &str) -> Response {
    button_base(ui, Look::Ghost, icon, text, true)
}

pub fn danger_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    button_base(ui, Look::Danger, None, text, enabled)
}

/// 30 x 30 icon-only button; the tooltip doubles as its accessible label.
pub fn icon_button(ui: &mut Ui, icon: Icon, tooltip: &str) -> Response {
    let p = palette(ui.ctx());
    let size = Vec2::splat(tokens::CONTROL_COMPACT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), tooltip));
    if ui.is_rect_visible(rect) {
        let hover = animate(
            ui.ctx(),
            response.id.with("hover"),
            response.hovered(),
            motion(ui.ctx()).hover,
        );
        let painter = ui.painter();
        painter.rect_filled(
            rect,
            tokens::RADIUS_CONTROL,
            p.bg_raised.gamma_multiply(hover),
        );
        icon.paint(
            painter,
            Rect::from_center_size(rect.center(), Vec2::splat(tokens::ICON)),
            mix(p.text_muted, p.text_primary, hover),
        );
        if response.has_focus() {
            focus_ring(painter, rect, tokens::RADIUS_CONTROL);
        }
    }
    response.on_hover_text(tooltip)
}

/// Allocates a field's frame, fills it and reserves a slot for the stroke drawn after the content.
fn field_frame(
    ui: &mut Ui,
    height: f32,
    width: f32,
    fill: Color32,
) -> (Rect, egui::layers::ShapeIdx) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    ui.painter().rect_filled(rect, tokens::RADIUS_CONTROL, fill);
    let slot = ui.painter().add(egui::Shape::Noop);
    (rect, slot)
}

fn finish_field(ui: &Ui, rect: Rect, slot: egui::layers::ShapeIdx, response: &Response) {
    let p = palette(ui.ctx());
    let focused = response.has_focus();
    let edge = if focused {
        p.accent
    } else if response.hovered() {
        p.border_strong
    } else {
        p.border_subtle
    };
    ui.painter().set(
        slot,
        egui::Shape::rect_stroke(
            rect,
            tokens::RADIUS_CONTROL,
            Stroke::new(1.0_f32, edge),
            StrokeKind::Inside,
        ),
    );
    if focused {
        focus_ring(ui.painter(), rect, tokens::RADIUS_CONTROL);
    }
}

/// 34 high text input over the full width; `mono` switches to the mono font.
pub fn text_field(ui: &mut Ui, value: &mut String, hint: &str, mono: bool) -> Response {
    let p = palette(ui.ctx());
    let (rect, slot) = field_frame(
        ui,
        tokens::CONTROL_INPUT,
        ui.available_width(),
        p.bg_surface,
    );
    let mut inner = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(10.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    let role = if mono { Role::Mono } else { Role::Body };
    let response = inner.add(
        egui::TextEdit::singleline(value)
            .frame(false)
            .desired_width(f32::INFINITY)
            .font(role.font())
            .text_color(p.text_primary)
            .hint_text(text(role, hint).color(p.text_muted)),
    );
    finish_field(ui, rect, slot, &response);
    response
}

/// 34 high numeric field framed like `text_field`; the caller configures the `DragValue`.
pub fn number_field(ui: &mut Ui, drag: egui::DragValue<'_>) -> Response {
    let p = palette(ui.ctx());
    let width = ui.available_width().min(96.0);
    let (rect, slot) = field_frame(ui, tokens::CONTROL_INPUT, width, p.bg_surface);
    let mut inner = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(10.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    let style = inner.style_mut();
    style.override_font_id = Some(Role::Mono.font());
    let widgets = &mut style.visuals.widgets;
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        state.bg_fill = Color32::TRANSPARENT;
        state.weak_bg_fill = Color32::TRANSPARENT;
        state.bg_stroke = Stroke::NONE;
        state.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    }
    let response = inner.add(drag);
    finish_field(ui, rect, slot, &response);
    response
}

/// Section label: small, uppercase, muted.
pub fn label(ui: &mut Ui, text_: &str) -> Response {
    let p = palette(ui.ctx());
    ui.label(text(Role::Label, text_).color(p.text_muted))
}

/// A key combination as one chip ("Ctrl Shift D"); nothing for empty `parts`.
pub fn hotkey_chip(ui: &mut Ui, parts: &[String]) -> Response {
    if parts.is_empty() {
        return ui.allocate_response(Vec2::ZERO, Sense::hover());
    }
    let p = palette(ui.ctx());
    Frame::NONE
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .corner_radius(3)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(text(Role::Caption, parts.join(" ")).color(p.text_muted));
        })
        .response
}

/// A 7 px status dot.
pub fn status_dot(ui: &mut Ui, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
    response
}

/// 2 px focus ring around `rect`, drawn outside.
pub fn focus_ring(painter: &Painter, rect: Rect, radius: f32) {
    let color = palette(painter.ctx()).focus_ring;
    painter.rect_stroke(
        rect.expand(1.0),
        radius + 1.0,
        Stroke::new(2.0_f32, color),
        StrokeKind::Outside,
    );
}

/// Diagonal hatching, used for screen areas reserved by panels and docks.
pub fn hatch(painter: &Painter, rect: Rect, color: Color32) {
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let step = 6.0;
    let mut x = rect.left() - rect.height();
    while x < rect.right() {
        painter.line_segment(
            [
                Pos2::new(x, rect.bottom()),
                Pos2::new(x + rect.height(), rect.top()),
            ],
            Stroke::new(1.0_f32, color),
        );
        x += step;
    }
}

// ---- Compatibility with the old API until T12 ----

#[allow(dead_code)] // compat(T12)
pub fn strong(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(semibold())
}

#[allow(dead_code)] // compat(T12)
pub fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).monospace()
}

/// Small uppercase section label.
#[allow(dead_code)] // compat(T12)
pub fn caps(ui: &mut Ui, text_: &str) -> Response {
    label(ui, text_)
}

#[allow(dead_code)] // compat(T12)
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    primary_enabled(ui, true, text)
}

#[allow(dead_code)] // compat(T12)
pub fn primary_enabled(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    let p = palette(ui.ctx());
    let (fill, color) = if enabled {
        (p.accent, p.on_accent)
    } else {
        (p.bg_raised, p.text_muted)
    };
    ui.add_enabled(
        enabled,
        egui::Button::new(strong(text).color(color))
            .fill(fill)
            .stroke(Stroke::new(
                1.0_f32,
                if enabled { p.accent } else { p.border_subtle },
            ))
            .min_size(Vec2::new(0.0, 32.0)),
    )
}

/// Secondary button with the standard height.
#[allow(dead_code)] // compat(T12)
pub fn button(ui: &mut Ui, text: impl Into<egui::WidgetText>) -> Response {
    ui.add(egui::Button::new(text).min_size(Vec2::new(0.0, 30.0)))
}

/// Text-only accent button.
#[allow(dead_code)] // compat(T12)
pub fn ghost(ui: &mut Ui, text: &str) -> Response {
    let p = palette(ui.ctx());
    ui.add(
        egui::Button::new(RichText::new(text).color(p.accent))
            .frame(false)
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

/// A key cap such as `Ctrl`.
#[allow(dead_code)] // compat(T12)
pub fn kbd(ui: &mut Ui, text: &str) {
    let p = palette(ui.ctx());
    Frame::NONE
        .fill(p.bg_raised)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .corner_radius(5)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(mono(text).color(p.text_primary));
        });
}

#[allow(dead_code)] // compat(T12)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Ok,
    Warn,
    Danger,
    Muted,
    Accent,
}

#[allow(dead_code)] // compat(T12)
impl Tone {
    pub fn color(self, p: &Palette) -> Color32 {
        match self {
            Self::Ok => p.status_ok,
            Self::Warn => p.text_muted,
            Self::Danger => p.status_error,
            Self::Muted => p.text_muted,
            Self::Accent => p.accent,
        }
    }
}

/// Rounded status pill with a colored dot.
#[allow(dead_code)] // compat(T12)
pub fn pill(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    let p = palette(ui.ctx());
    let alert = matches!(tone, Tone::Warn | Tone::Danger | Tone::Accent);
    let (fill, edge) = match tone {
        Tone::Warn => (p.bg_raised, p.text_muted),
        Tone::Danger => (p.status_error_soft, p.status_error),
        Tone::Accent => (p.accent_soft, p.accent),
        _ => (Color32::TRANSPARENT, p.border_subtle),
    };
    Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, edge))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.horizontal(|ui| {
                dot(ui, tone.color(&p));
                ui.label(RichText::new(text).size(12.0).color(if alert {
                    p.text_primary
                } else {
                    p.text_muted
                }));
            });
        })
        .response
}

#[allow(dead_code)] // compat(T12)
pub fn dot(ui: &mut Ui, color: Color32) {
    status_dot(ui, color);
}

/// The HerdCtrl mark: two tiles over a wide one.
#[allow(dead_code)] // compat(T12)
pub fn logo(ui: &mut Ui, size: f32) {
    let p = palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let unit = size / 24.0;
    let stroke = Stroke::new(2.0 * unit, p.accent);
    for (x, y, w, h) in [
        (3.0, 3.0, 8.0, 8.0),
        (13.0, 3.0, 8.0, 8.0),
        (3.0, 13.0, 18.0, 8.0),
    ] {
        ui.painter().rect_stroke(
            Rect::from_min_size(rect.min + Vec2::new(x, y) * unit, Vec2::new(w, h) * unit),
            1.5 * unit,
            stroke,
            StrokeKind::Middle,
        );
    }
}

/// A painted icon for the appearance toggle: half disc (system), crescent (dark) or sun (light).
#[allow(dead_code)] // compat(T12)
pub fn appearance_icon(ui: &mut Ui, appearance: Appearance) -> Response {
    let p = palette(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 6.0, p.bg_raised);
    }
    let center = rect.center();
    let color = if response.hovered() {
        p.text_primary
    } else {
        p.text_muted
    };
    let painter = ui.painter();
    match appearance {
        Appearance::System => {
            painter.circle_stroke(center, 6.5, Stroke::new(1.5_f32, color));
            let half: Vec<Pos2> = (0..=16)
                .map(|step| {
                    let angle =
                        std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * step as f32 / 16.0;
                    center + 6.5 * Vec2::angled(angle)
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(half, color, Stroke::NONE));
        }
        Appearance::Dark => {
            painter.circle_filled(center, 6.5, color);
            painter.circle_filled(
                center + Vec2::new(3.5, -3.0),
                5.5,
                if response.hovered() {
                    p.bg_raised
                } else {
                    p.bg_surface
                },
            );
        }
        Appearance::Light => {
            painter.circle_filled(center, 3.5, color);
            for step in 0..8 {
                let direction = Vec2::angled(std::f32::consts::TAU * step as f32 / 8.0);
                painter.line_segment(
                    [center + direction * 5.5, center + direction * 8.0],
                    Stroke::new(1.5_f32, color),
                );
            }
        }
    }
    response
}

/// The user's appearance choice; `System` follows the desktop's light or dark style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Dark,
    Light,
}

impl Appearance {
    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Dark,
            Self::Dark => Self::Light,
            Self::Light => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Appearance: system",
            Self::Dark => "Appearance: dark",
            Self::Light => "Appearance: light",
        }
    }

    pub fn theme(self, system: Option<Theme>) -> Theme {
        match self {
            Self::Dark => Theme::Dark,
            Self::Light => Theme::Light,
            Self::System => system.unwrap_or(Theme::Dark),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    #[serde(default)]
    appearance: Appearance,
}

fn settings_path() -> Option<PathBuf> {
    crate::core::config::Config::path()
        .ok()
        .and_then(|path| Some(path.parent()?.join("ui.json")))
}

/// The saved appearance; editor-only, so it lives beside the layouts in `ui.json`.
pub fn load_appearance() -> Appearance {
    settings_path()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|raw| serde_json::from_slice::<Settings>(&raw).ok())
        .unwrap_or_default()
        .appearance
}

pub fn store_appearance(appearance: Appearance) -> Result<(), String> {
    let path = settings_path().ok_or("Configuration directory unavailable")?;
    std::fs::create_dir_all(path.parent().ok_or("Invalid settings path")?)
        .map_err(|e| e.to_string())?;
    let raw = serde_json::to_vec_pretty(&Settings { appearance }).map_err(|e| e.to_string())?;
    std::fs::write(path, raw).map_err(|e| e.to_string())
}

/// `AppsUseLightTheme`: 0 is dark, any other value light.
#[cfg(windows)]
fn theme_from_apps_use_light(value: Option<u32>) -> Option<Theme> {
    value.map(|light| {
        if light == 0 {
            Theme::Dark
        } else {
            Theme::Light
        }
    })
}

/// Reads the app light/dark preference from the registry (run on a worker).
#[cfg(windows)]
pub fn system_theme() -> Option<Theme> {
    use crate::os::windows::registry::{read_dword, PERSONALIZE_KEY};
    theme_from_apps_use_light(read_dword(PERSONALIZE_KEY, "AppsUseLightTheme").ok()?)
}

/// Reads the desktop's light/dark preference from the XDG settings portal (blocking; run on a worker).
#[cfg(target_os = "linux")]
pub fn system_theme() -> Option<Theme> {
    let connection = zbus::blocking::Connection::session().ok()?;
    let reply = connection
        .call_method(
            Some("org.freedesktop.portal.Desktop"),
            "/org/freedesktop/portal/desktop",
            Some("org.freedesktop.portal.Settings"),
            "ReadOne",
            &("org.freedesktop.appearance", "color-scheme"),
        )
        .ok()?;
    let value: zbus::zvariant::OwnedValue = reply.body().deserialize().ok()?;
    match u32::try_from(value).ok()? {
        1 => Some(Theme::Dark),
        // 0 means no preference; GNOME's default style is light.
        _ => Some(Theme::Light),
    }
}

/// A painted magnifier for search fields; the embedded fonts have no such glyph.
#[allow(dead_code)] // compat(T12)
pub fn search_icon(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
    let stroke = Stroke::new(1.6_f32, color);
    let center = rect.center() - Vec2::splat(1.5);
    ui.painter().circle_stroke(center, 5.0, stroke);
    let handle = Vec2::splat(5.0 / std::f32::consts::SQRT_2);
    ui.painter()
        .line_segment([center + handle, center + handle * 2.0], stroke);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    /// A harness whose first frame only installs the theme (fonts apply from the next frame).
    fn ui_harness<'a>(mut body: impl FnMut(&mut Ui) + 'a) -> Harness<'a> {
        let mut installed = false;
        let mut harness = Harness::builder().build_ui(move |ui| {
            if installed {
                body(ui);
            } else {
                install(ui.ctx());
                installed = true;
            }
        });
        harness.run_steps(2);
        harness
    }

    #[test]
    fn accent_tone_uses_the_accent_role() {
        for p in [dark(), light()] {
            assert_eq!(Tone::Accent.color(&p), p.accent);
        }
    }

    #[cfg(windows)]
    #[test]
    fn apps_use_light_theme_maps_to_a_theme() {
        assert_eq!(theme_from_apps_use_light(Some(0)), Some(Theme::Dark));
        assert_eq!(theme_from_apps_use_light(Some(1)), Some(Theme::Light));
        assert_eq!(theme_from_apps_use_light(Some(7)), Some(Theme::Light));
        assert_eq!(theme_from_apps_use_light(None), None);
    }

    #[test]
    fn appearance_cycles_and_falls_back_to_dark() {
        assert_eq!(Appearance::System.next(), Appearance::Dark);
        assert_eq!(Appearance::Light.next(), Appearance::System);
        assert_eq!(Appearance::System.theme(None), Theme::Dark);
        assert_eq!(Appearance::System.theme(Some(Theme::Light)), Theme::Light);
        assert_eq!(Appearance::Light.theme(Some(Theme::Dark)), Theme::Light);
        let raw = serde_json::to_string(&Settings {
            appearance: Appearance::Light,
        })
        .unwrap();
        assert_eq!(raw, r#"{"appearance":"light"}"#);
    }

    #[test]
    fn palettes_match_tokens() {
        let d = dark();
        assert_eq!(d.bg_base, rgba(tokens::dark::BG_BASE));
        assert_eq!(d.bg_surface, rgba(tokens::dark::BG_SURFACE));
        assert_eq!(d.bg_raised, rgba(tokens::dark::BG_RAISED));
        assert_eq!(d.border_subtle, rgba(tokens::dark::BORDER_SUBTLE));
        assert_eq!(d.border_strong, rgba(tokens::dark::BORDER_STRONG));
        assert_eq!(d.text_primary, rgba(tokens::dark::TEXT_PRIMARY));
        assert_eq!(d.text_muted, rgba(tokens::dark::TEXT_MUTED));
        assert_eq!(d.accent, rgba(tokens::dark::ACCENT));
        assert_eq!(d.accent_hover, rgba(tokens::dark::ACCENT_HOVER));
        assert_eq!(d.accent_pressed, rgba(tokens::dark::ACCENT_PRESSED));
        assert_eq!(d.accent_soft, rgba(tokens::dark::ACCENT_SOFT));
        assert_eq!(d.on_accent, rgba(tokens::dark::ON_ACCENT));
        assert_eq!(d.status_ok, rgba(tokens::dark::STATUS_OK));
        assert_eq!(d.status_ok_soft, rgba(tokens::dark::STATUS_OK_SOFT));
        assert_eq!(d.status_run, rgba(tokens::dark::STATUS_RUN));
        assert_eq!(d.status_idle, rgba(tokens::dark::STATUS_IDLE));
        assert_eq!(d.status_error, rgba(tokens::dark::STATUS_ERROR));
        assert_eq!(d.status_error_soft, rgba(tokens::dark::STATUS_ERROR_SOFT));
        assert_eq!(d.text_danger, rgba(tokens::dark::TEXT_DANGER));
        assert_eq!(d.focus_ring, rgba(tokens::dark::FOCUS_RING));
        let l = light();
        assert_eq!(l.bg_base, rgba(tokens::light::BG_BASE));
        assert_eq!(l.bg_surface, rgba(tokens::light::BG_SURFACE));
        assert_eq!(l.bg_raised, rgba(tokens::light::BG_RAISED));
        assert_eq!(l.border_subtle, rgba(tokens::light::BORDER_SUBTLE));
        assert_eq!(l.border_strong, rgba(tokens::light::BORDER_STRONG));
        assert_eq!(l.text_primary, rgba(tokens::light::TEXT_PRIMARY));
        assert_eq!(l.text_muted, rgba(tokens::light::TEXT_MUTED));
        assert_eq!(l.accent, rgba(tokens::light::ACCENT));
        assert_eq!(l.accent_hover, rgba(tokens::light::ACCENT_HOVER));
        assert_eq!(l.accent_pressed, rgba(tokens::light::ACCENT_PRESSED));
        assert_eq!(l.accent_soft, rgba(tokens::light::ACCENT_SOFT));
        assert_eq!(l.on_accent, rgba(tokens::light::ON_ACCENT));
        assert_eq!(l.status_ok, rgba(tokens::light::STATUS_OK));
        assert_eq!(l.status_ok_soft, rgba(tokens::light::STATUS_OK_SOFT));
        assert_eq!(l.status_run, rgba(tokens::light::STATUS_RUN));
        assert_eq!(l.status_idle, rgba(tokens::light::STATUS_IDLE));
        assert_eq!(l.status_error, rgba(tokens::light::STATUS_ERROR));
        assert_eq!(l.status_error_soft, rgba(tokens::light::STATUS_ERROR_SOFT));
        assert_eq!(l.text_danger, rgba(tokens::light::TEXT_DANGER));
        assert_eq!(l.focus_ring, rgba(tokens::light::FOCUS_RING));
    }

    #[test]
    fn legacy_roles_map_to_the_new_tokens() {
        for p in [dark(), light()] {
            assert_eq!(p.bg, p.bg_base);
            assert_eq!(p.panel, p.bg_surface);
            assert_eq!(p.raised, p.bg_raised);
            assert_eq!(p.hover, p.bg_raised);
            assert_eq!(p.border, p.border_subtle);
            assert_eq!(p.text, p.text_primary);
            assert_eq!(p.muted, p.text_muted);
            assert_eq!(p.accent_on, p.on_accent);
            assert_eq!(p.ok, p.status_ok);
            assert_eq!(p.warn, p.text_muted);
            assert_eq!(p.warn_soft, p.bg_raised);
            assert_eq!(p.danger, p.status_error);
            assert_eq!(p.danger_soft, p.status_error_soft);
            assert_eq!(p.monitor, p.bg_base);
            assert_eq!(p.monitor_edge, p.border_strong);
            assert_eq!(p.hatch, p.border_subtle);
            assert_eq!(p.zone, p.bg_raised);
            assert_eq!(p.zone_edge, p.border_strong);
        }
    }

    #[test]
    fn text_colors_keep_readable_contrast() {
        for p in [dark(), light()] {
            for ground in [p.bg_base, p.bg_surface, p.bg_raised] {
                assert!(contrast(p.text_primary, ground) >= 4.5);
                assert!(contrast(p.text_muted, ground) >= 4.5);
                assert!(contrast(p.text_danger, ground) >= 4.5);
            }
            assert!(contrast(p.on_accent, p.accent) >= 4.5);
            for status in [p.status_ok, p.status_run, p.status_error] {
                let shown = status_text(&p, status);
                assert!(contrast(shown, p.bg_surface) >= 4.5);
                assert!(contrast(shown, p.bg_base) >= 4.5);
            }
        }
    }

    #[test]
    fn status_text_falls_back_when_the_color_is_too_faint() {
        let p = light();
        assert_eq!(status_text(&p, p.status_run), p.text_primary);
        let d = dark();
        assert_eq!(status_text(&d, d.status_ok), d.status_ok);
    }

    #[test]
    fn contrast_is_symmetric_with_known_extremes() {
        let ratio = contrast(Color32::BLACK, Color32::WHITE);
        assert!((ratio - 21.0).abs() < 0.01);
        assert_eq!(
            contrast(Color32::WHITE, Color32::BLACK),
            contrast(Color32::BLACK, Color32::WHITE)
        );
    }

    #[test]
    fn mix_blends_and_clamps() {
        let (a, b) = (Color32::from_rgb(0, 0, 0), Color32::from_rgb(200, 100, 50));
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, 2.0), b);
        assert_eq!(mix(a, b, 0.5), Color32::from_rgb(100, 50, 25));
    }

    #[test]
    fn ease_is_monotonic_with_fixed_ends() {
        assert_eq!(ease(0.0), 0.0);
        assert!((ease(1.0) - 1.0).abs() < 1e-4);
        assert_eq!(ease(-1.0), 0.0);
        let mut last = 0.0;
        for step in 0..=100 {
            let value = ease(step as f32 / 100.0);
            assert!(value >= last - 1e-6, "step {step}");
            last = value;
        }
        let as_fn: fn(f32) -> f32 = ease;
        assert!(as_fn(0.5) > 0.5, "ease-out starts fast");
    }

    #[test]
    fn motion_defaults_to_full_and_follows_the_system_setting() {
        let ctx = egui::Context::default();
        assert_eq!(motion(&ctx), Motion::FULL);
        set_reduced_motion(&ctx, true);
        assert_eq!(motion(&ctx), Motion::REDUCED);
        set_reduced_motion(&ctx, false);
        assert_eq!(motion(&ctx), Motion::FULL);
        assert_eq!(Motion::FULL.hover, 0.12);
        assert_eq!(Motion::FULL.select, 0.18);
        assert_eq!(Motion::FULL.panel, 0.22);
        assert_eq!(Motion::FULL.pulse, 0.8);
        assert_eq!(
            (
                Motion::REDUCED.hover,
                Motion::REDUCED.select,
                Motion::REDUCED.panel
            ),
            (0.0, 0.0, 0.0)
        );
    }

    #[test]
    fn pulse_swings_between_twelve_and_twenty_four_percent() {
        for step in 0..80 {
            let value = pulse(f64::from(step) * 0.01, Motion::FULL);
            assert!((0.12 - 1e-4..=0.24 + 1e-4).contains(&value));
        }
        assert!((pulse(0.0, Motion::FULL) - 0.18).abs() < 1e-5);
        assert!((pulse(0.2, Motion::FULL) - 0.24).abs() < 1e-4);
        assert_eq!(pulse(0.2, Motion::REDUCED), 0.12);
        let fill = pulse_fill(&dark(), 0.2, Motion::REDUCED);
        assert_eq!(fill.a(), (0.12_f32 * 255.0).round() as u8);
    }

    #[test]
    fn role_fonts_follow_the_type_scale() {
        assert_eq!(Role::Heading.font(), FontId::new(20.0, semibold()));
        assert_eq!(Role::Title.font(), FontId::new(17.0, semibold()));
        assert_eq!(Role::Body.font(), FontId::proportional(14.0));
        assert_eq!(Role::Strong.font(), FontId::new(14.0, semibold()));
        assert_eq!(Role::Primary.font(), FontId::new(15.0, bold()));
        assert_eq!(Role::Label.font(), FontId::new(12.0, medium()));
        assert_eq!(Role::Mono.font(), FontId::monospace(12.0));
        assert_eq!(Role::Caption.font(), FontId::monospace(11.0));
        for role in [Role::Primary, Role::Label] {
            assert_eq!(role.letter_spacing(), 1.2);
            assert!(role.uppercase());
        }
        assert_eq!(Role::Body.letter_spacing(), 0.0);
        assert!(!Role::Mono.uppercase());
        assert_eq!(text(Role::Label, "Zones").text(), "ZONES");
    }

    #[test]
    fn fonts_cover_every_special_character() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let mut fonts: Vec<FontId> = [
            Role::Heading,
            Role::Title,
            Role::Body,
            Role::Strong,
            Role::Primary,
            Role::Label,
            Role::Mono,
            Role::Caption,
        ]
        .iter()
        .map(|role| role.font())
        .collect();
        fonts.push(FontId::new(14.0, medium()));
        fonts.push(FontId::new(14.0, bold()));
        for font in fonts {
            assert!(
                ctx.fonts(|f| f.has_glyphs(&font, "·×—…%→")),
                "{font:?} lacks a special character"
            );
        }
    }

    #[test]
    fn visuals_have_no_shadows_and_the_design_radii() {
        for (p, dark) in [(dark(), true), (light(), false)] {
            let v = visuals(&p, dark);
            assert_eq!(v.window_shadow, Shadow::NONE);
            assert_eq!(v.popup_shadow, Shadow::NONE);
            assert_eq!(v.window_corner_radius, CornerRadius::same(6));
            assert_eq!(v.menu_corner_radius, CornerRadius::same(6));
            assert_eq!(v.widgets.inactive.corner_radius, CornerRadius::same(4));
            assert_eq!(v.panel_fill, p.bg_surface);
            assert_eq!(v.extreme_bg_color, p.bg_surface);
            assert_eq!(v.selection.bg_fill, p.accent_soft);
            assert_eq!(v.hyperlink_color, p.status_run);
            assert_eq!(v.widgets.hovered.bg_fill, p.bg_raised);
            assert_eq!(v.widgets.active.bg_fill, p.bg_base);
        }
    }

    #[test]
    fn install_registers_the_named_text_styles() {
        let ctx = egui::Context::default();
        install(&ctx);
        let styles = ctx.style().text_styles.clone();
        for name in ["title", "label", "strong", "primary"] {
            assert!(styles.contains_key(&TextStyle::Name(name.into())), "{name}");
        }
        assert_eq!(styles[&TextStyle::Small], Role::Caption.font());
        assert_eq!(styles[&TextStyle::Heading], Role::Heading.font());
    }

    #[test]
    fn icon_button_is_found_by_its_tooltip_and_clicks() {
        let mut clicked = false;
        let mut harness = ui_harness(|ui| {
            if icon_button(ui, Icon::More, "More").clicked() {
                clicked = true;
            }
        });
        harness.run();
        harness.get_by_label("More").click();
        harness.run();
        drop(harness);
        assert!(clicked);
    }

    #[test]
    fn disabled_buttons_do_not_click() {
        let mut clicked = false;
        let mut harness = ui_harness(|ui| {
            if primary_button(ui, Icon::Play, "Launch", false).clicked() {
                clicked = true;
            }
        });
        harness.run();
        harness.get_by_label("Launch").click();
        harness.run();
        drop(harness);
        assert!(!clicked);
    }

    #[test]
    fn buttons_have_the_design_heights() {
        let mut sizes = Vec::new();
        let mut harness = ui_harness(|ui| {
            sizes = vec![
                primary_button(ui, Icon::Play, "Launch", true).rect.size(),
                secondary_button(ui, None, "Save", true).rect.size(),
                toolbar_button(ui, None, "Snap", true, true).rect.size(),
                ghost_button(ui, None, "Later").rect.size(),
                danger_button(ui, "Delete", true).rect.size(),
                icon_button(ui, Icon::Close, "Close").rect.size(),
            ];
        });
        harness.run();
        drop(harness);
        let heights: Vec<f32> = sizes.iter().map(|s| s.y).collect();
        assert_eq!(heights, [44.0, 36.0, 30.0, 30.0, 36.0, 30.0]);
        assert!(sizes[0].x >= 140.0);
        assert_eq!(sizes[5].x, 30.0);
    }

    #[test]
    fn fields_are_34_high_and_chips_skip_empty_parts() {
        let mut value = String::from("abc");
        let mut number = 5.0_f64;
        let mut heights = Vec::new();
        let mut empty = Vec2::splat(1.0);
        let mut chip = Vec2::ZERO;
        let mut harness = ui_harness(|ui| {
            heights = vec![
                text_field(ui, &mut value, "hint", false).rect.height(),
                number_field(ui, egui::DragValue::new(&mut number))
                    .rect
                    .height(),
            ];
            empty = hotkey_chip(ui, &[]).rect.size();
            chip = hotkey_chip(ui, &["Ctrl".to_string(), "K".to_string()])
                .rect
                .size();
        });
        harness.run();
        drop(harness);
        assert!(heights[0] > 0.0 && heights[0] <= 34.0, "{heights:?}");
        assert!(heights[1] > 0.0 && heights[1] <= 34.0);
        assert_eq!(empty, Vec2::ZERO);
        assert!(chip.x > 0.0);
    }
}
