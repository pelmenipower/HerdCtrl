//! The application tile: the app's icon, or a letter tile without one.
use super::theme::{self, tokens, Role};
use crate::core::icons::AppIcon;
use eframe::egui::{self, Align2, Color32, ColorImage, Painter, Rect, TextureHandle};

/// What the tile shows without an icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fallback {
    /// First character of the name, drawn upper-cased.
    Initial(char),
    /// `>_`.
    Terminal,
    /// `?`.
    Unknown,
}

impl Fallback {
    /// `Terminal` for terminals, else the first character of `name`, else `Unknown`.
    pub fn of(name: Option<&str>, terminal: bool) -> Self {
        if terminal {
            return Self::Terminal;
        }
        name.and_then(|name| name.chars().next())
            .map_or(Self::Unknown, Self::Initial)
    }

    fn glyph(self) -> String {
        match self {
            Self::Initial(c) => c.to_uppercase().to_string(),
            Self::Terminal => ">_".into(),
            Self::Unknown => "?".into(),
        }
    }
}

/// With `icon`: the texture fitted into `rect` (aspect kept, centred), tint `Color32::WHITE`,
/// no tile behind it. Without: `rect_filled(rect, tokens::RADIUS_CONTROL, p.accent_soft)` and
/// the glyph at `rect.center()`, `Align2::CENTER_CENTER`, `Role::Strong.font()`, `p.accent`.
pub fn app_tile(painter: &Painter, rect: Rect, icon: Option<&TextureHandle>, fallback: Fallback) {
    if let Some(texture) = icon {
        let size = texture.size_vec2();
        let scale = (rect.width() / size.x).min(rect.height() / size.y);
        let fitted = Rect::from_center_size(rect.center(), size * scale);
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        // Neutral tint: the icon keeps its own colours.
        painter.image(texture.id(), fitted, uv, Color32::WHITE);
        return;
    }
    let p = theme::palette(painter.ctx());
    painter.rect_filled(rect, tokens::RADIUS_CONTROL, p.accent_soft);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        fallback.glyph(),
        Role::Strong.font(),
        p.accent,
    );
}

/// The texture image of `icon`, premultiplied in gamma space like the soft colours
/// (`c * a / 255`, rounded), never through `from_rgba_unmultiplied`.
pub fn color_image(icon: &AppIcon) -> ColorImage {
    fn mul(c: u8, a: u8) -> u8 {
        ((u16::from(c) * u16::from(a) + 127) / 255) as u8
    }
    ColorImage {
        size: [icon.width() as usize, icon.height() as usize],
        pixels: icon
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                Color32::from_rgba_premultiplied(
                    mul(p[0], p[3]),
                    mul(p[1], p[3]),
                    mul(p[2], p[3]),
                    p[3],
                )
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_is_terminal_then_initial_then_question_mark() {
        assert_eq!(Fallback::of(Some("zen"), false), Fallback::Initial('z'));
        assert_eq!(Fallback::of(Some("zen"), true), Fallback::Terminal);
        assert_eq!(Fallback::of(Some(""), false), Fallback::Unknown);
        assert_eq!(Fallback::of(None, false), Fallback::Unknown);
    }

    #[test]
    fn color_images_are_premultiplied_in_gamma_space() {
        let rgba = vec![255, 0, 0, 128, 10, 20, 30, 255, 200, 200, 200, 0];
        let image = color_image(&AppIcon::new(3, 1, rgba).unwrap());
        assert_eq!(image.size, [3, 1]);
        assert_eq!(image.pixels[0].to_array(), [128, 0, 0, 128]);
        assert_eq!(image.pixels[1].to_array(), [10, 20, 30, 255]);
        assert_eq!(image.pixels[2].to_array(), [0, 0, 0, 0]);
    }
}
