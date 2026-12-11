//! HerdCtrl design tokens from the design kit (docs/design/DESIGN.md, 2026-12-09); colors are RGBA.
//! `STATUS_ERROR_SOFT` is added here: DESIGN.md asks for red at 10 % on failed zones.
#![allow(dead_code)]

pub mod dark {
    pub const BG_BASE: [u8; 4] = [0x0B, 0x0B, 0x0C, 0xFF];
    pub const BG_SURFACE: [u8; 4] = [0x14, 0x14, 0x16, 0xFF];
    pub const BG_RAISED: [u8; 4] = [0x1D, 0x1D, 0x20, 0xFF];
    pub const BORDER_SUBTLE: [u8; 4] = [0x2A, 0x2A, 0x2E, 0xFF];
    pub const BORDER_STRONG: [u8; 4] = [0x55, 0x52, 0x4B, 0xFF];
    pub const TEXT_PRIMARY: [u8; 4] = [0xED, 0xEA, 0xE3, 0xFF];
    pub const TEXT_MUTED: [u8; 4] = [0xA7, 0xA2, 0x97, 0xFF];
    pub const ACCENT: [u8; 4] = [0xFF, 0xB0, 0x00, 0xFF];
    pub const ACCENT_HOVER: [u8; 4] = [0xFF, 0xC2, 0x33, 0xFF];
    pub const ACCENT_PRESSED: [u8; 4] = [0xE0, 0x9A, 0x00, 0xFF];
    pub const ACCENT_SOFT: [u8; 4] = [0xFF, 0xB0, 0x00, 0x1F];
    pub const ON_ACCENT: [u8; 4] = [0x0B, 0x0B, 0x0C, 0xFF];
    pub const STATUS_OK: [u8; 4] = [0x3D, 0xDC, 0x84, 0xFF];
    pub const STATUS_OK_SOFT: [u8; 4] = [0x3D, 0xDC, 0x84, 0x1A];
    pub const STATUS_RUN: [u8; 4] = [0xFF, 0xB0, 0x00, 0xFF];
    pub const STATUS_IDLE: [u8; 4] = [0x55, 0x52, 0x4B, 0xFF];
    pub const STATUS_ERROR: [u8; 4] = [0xFF, 0x5A, 0x4F, 0xFF];
    pub const STATUS_ERROR_SOFT: [u8; 4] = [0xFF, 0x5A, 0x4F, 0x1A];
    pub const TEXT_DANGER: [u8; 4] = [0xFF, 0x8A, 0x80, 0xFF];
    pub const FOCUS_RING: [u8; 4] = [0xFF, 0xD0, 0x60, 0xFF];
}

pub mod light {
    pub const BG_BASE: [u8; 4] = [0xF6, 0xF4, 0xEE, 0xFF];
    pub const BG_SURFACE: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
    pub const BG_RAISED: [u8; 4] = [0xEC, 0xE9, 0xE1, 0xFF];
    pub const BORDER_SUBTLE: [u8; 4] = [0xD9, 0xD5, 0xCA, 0xFF];
    pub const BORDER_STRONG: [u8; 4] = [0xA7, 0xA2, 0x97, 0xFF];
    pub const TEXT_PRIMARY: [u8; 4] = [0x15, 0x15, 0x15, 0xFF];
    pub const TEXT_MUTED: [u8; 4] = [0x5C, 0x58, 0x50, 0xFF];
    pub const ACCENT: [u8; 4] = [0xFF, 0xB0, 0x00, 0xFF];
    pub const ACCENT_HOVER: [u8; 4] = [0xFF, 0xC2, 0x33, 0xFF];
    pub const ACCENT_PRESSED: [u8; 4] = [0xE0, 0x9A, 0x00, 0xFF];
    pub const ACCENT_SOFT: [u8; 4] = [0xFF, 0xB0, 0x00, 0x33];
    pub const ON_ACCENT: [u8; 4] = [0x0B, 0x0B, 0x0C, 0xFF];
    pub const STATUS_OK: [u8; 4] = [0x1E, 0x8E, 0x4E, 0xFF];
    pub const STATUS_OK_SOFT: [u8; 4] = [0x1E, 0x8E, 0x4E, 0x1F];
    pub const STATUS_RUN: [u8; 4] = [0xB8, 0x7A, 0x00, 0xFF];
    pub const STATUS_IDLE: [u8; 4] = [0xA7, 0xA2, 0x97, 0xFF];
    pub const STATUS_ERROR: [u8; 4] = [0xC6, 0x36, 0x2C, 0xFF];
    pub const STATUS_ERROR_SOFT: [u8; 4] = [0xC6, 0x36, 0x2C, 0x1F];
    pub const TEXT_DANGER: [u8; 4] = [0xB3, 0x26, 0x1E, 0xFF];
    pub const FOCUS_RING: [u8; 4] = [0xB8, 0x7A, 0x00, 0xFF];
}

pub const FONT_UI: &str = "IBM Plex Sans Condensed";
pub const FONT_MONO: &str = "IBM Plex Mono";

pub const SPACE: [f32; 9] = [2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0];
pub const RADIUS_ZONE: f32 = 3.0;
pub const RADIUS_CONTROL: f32 = 4.0;
pub const RADIUS_PANEL: f32 = 6.0;
pub const CONTROL_COMPACT: f32 = 30.0;
pub const CONTROL_INPUT: f32 = 34.0;
pub const CONTROL_SECONDARY: f32 = 36.0;
pub const CONTROL_PRIMARY: f32 = 44.0;
pub const ICON: f32 = 16.0;
pub const ICON_LARGE: f32 = 20.0;
pub const HEADER: f32 = 68.0;
pub const NAV: f32 = 200.0;
pub const INSPECTOR: f32 = 270.0;
pub const FOOTER: f32 = 48.0;
pub const WINDOW_MIN: (f32, f32) = (960.0, 600.0);
pub const MOTION_HOVER_MS: u64 = 120;
pub const MOTION_SELECT_MS: u64 = 180;
pub const MOTION_PANEL_MS: u64 = 220;
pub const MOTION_PLACING_PULSE_MS: u64 = 800;
