use gpui_kit::{
    div, img, px, rgba, Div, Image, ImageFormat, ObjectFit, ParentElement, Rgba, Styled,
    StyledImage, WindowAppearance,
};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex, OnceLock};

const CARVING_CORNER_PNG: &[u8] = include_bytes!("../assets/carving-corner.png");
const CARVING_MEDALLION_PNG: &[u8] = include_bytes!("../assets/carving-medallion.png");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppearanceMode {
    Light,
    Dark,
    System,
}

impl AppearanceMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "dark" => Self::Dark,
            "system" => Self::System,
            _ => Self::Light,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    pub fn is_dark(self, system_appearance: WindowAppearance) -> bool {
        match self {
            Self::Light => false,
            Self::Dark => true,
            Self::System => matches!(
                system_appearance,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccentTheme {
    GlacierBlue,
    AuroraViolet,
    CoralRose,
    AmberGold,
    EmeraldMint,
    GraphiteMono,
}

impl AccentTheme {
    pub const ALL: [AccentTheme; 6] = [
        Self::GlacierBlue,
        Self::AuroraViolet,
        Self::CoralRose,
        Self::AmberGold,
        Self::EmeraldMint,
        Self::GraphiteMono,
    ];

    pub fn from_str(s: &str) -> Self {
        match s {
            "aurora_violet" => Self::AuroraViolet,
            "coral_rose" => Self::CoralRose,
            "amber_gold" => Self::AmberGold,
            "emerald_mint" => Self::EmeraldMint,
            "graphite_mono" => Self::GraphiteMono,
            _ => Self::GlacierBlue,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::GlacierBlue => "glacier_blue",
            Self::AuroraViolet => "aurora_violet",
            Self::CoralRose => "coral_rose",
            Self::AmberGold => "amber_gold",
            Self::EmeraldMint => "emerald_mint",
            Self::GraphiteMono => "graphite_mono",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::GlacierBlue => "冰川蓝",
            Self::AuroraViolet => "极光紫",
            Self::CoralRose => "珊瑚玫",
            Self::AmberGold => "琥珀金",
            Self::EmeraldMint => "翡翠青",
            Self::GraphiteMono => "石墨灰",
        }
    }

    /// Primary fill accent color (buttons, switches, color swatches).
    pub fn hex_rgb(self) -> u32 {
        match self {
            Self::GlacierBlue => 0x2563EB,
            Self::AuroraViolet => 0x7C3AED,
            Self::CoralRose => 0xE11D48,
            Self::AmberGold => 0xD97706,
            Self::EmeraldMint => 0x059669,
            Self::GraphiteMono => 0x334155,
        }
    }

    /// High-contrast text accent color tuned specifically for light or dark Liquid Glass.
    pub fn text_rgb(self, dark: bool) -> u32 {
        if dark {
            match self {
                Self::GlacierBlue => 0x93C5FD,
                Self::AuroraViolet => 0xC4B5FD,
                Self::CoralRose => 0xFDA4AF,
                Self::AmberGold => 0xFCD34D,
                Self::EmeraldMint => 0x6EE7B7,
                Self::GraphiteMono => 0xE2E8F0,
            }
        } else {
            match self {
                Self::GlacierBlue => 0x1D4ED8,
                Self::AuroraViolet => 0x6D28D9,
                Self::CoralRose => 0xBE123C,
                Self::AmberGold => 0xB45309,
                Self::EmeraldMint => 0x047857,
                Self::GraphiteMono => 0x1E293B,
            }
        }
    }

    pub fn hover_rgb(self, dark: bool) -> u32 {
        if dark {
            match self {
                Self::GlacierBlue => 0x3B82F6,
                Self::AuroraViolet => 0x8B5CF6,
                Self::CoralRose => 0xF43F5E,
                Self::AmberGold => 0xF59E0B,
                Self::EmeraldMint => 0x10B981,
                Self::GraphiteMono => 0x475569,
            }
        } else {
            match self {
                Self::GlacierBlue => 0x1D4ED8,
                Self::AuroraViolet => 0x6D28D9,
                Self::CoralRose => 0xBE123C,
                Self::AmberGold => 0xB45309,
                Self::EmeraldMint => 0x047857,
                Self::GraphiteMono => 0x1E293B,
            }
        }
    }

    pub fn active_rgb(self, dark: bool) -> u32 {
        if dark {
            match self {
                Self::GlacierBlue => 0x1D4ED8,
                Self::AuroraViolet => 0x6D28D9,
                Self::CoralRose => 0xBE123C,
                Self::AmberGold => 0xB45309,
                Self::EmeraldMint => 0x047857,
                Self::GraphiteMono => 0x1E293B,
            }
        } else {
            match self {
                Self::GlacierBlue => 0x1E40AF,
                Self::AuroraViolet => 0x5B21B6,
                Self::CoralRose => 0x9F1239,
                Self::AmberGold => 0x92400E,
                Self::EmeraldMint => 0x065F46,
                Self::GraphiteMono => 0x0F172A,
            }
        }
    }

    /// Two harmonized RGB stops used exclusively for the Quick Picker Chinese carving glass pattern.
    pub fn carving_rgb(self, dark: bool) -> (u32, u32) {
        if dark {
            match self {
                Self::GlacierBlue => (0x7DD3FC, 0x3B82F6),
                Self::AuroraViolet => (0xC4B5FD, 0x8B5CF6),
                Self::CoralRose => (0xFDA4AF, 0xF43F5E),
                Self::AmberGold => (0xFDE68A, 0xF59E0B),
                Self::EmeraldMint => (0x6EE7B7, 0x14B8A6),
                Self::GraphiteMono => (0xE2E8F0, 0x94A3B8),
            }
        } else {
            match self {
                Self::GlacierBlue => (0x2563EB, 0x0284C7),
                Self::AuroraViolet => (0x7C3AED, 0x4F46E5),
                Self::CoralRose => (0xE11D48, 0xBE123C),
                Self::AmberGold => (0xD97706, 0xB45309),
                Self::EmeraldMint => (0x059669, 0x0D9488),
                Self::GraphiteMono => (0x334155, 0x64748B),
            }
        }
    }
}

pub fn with_alpha(rgb_hex: u32, alpha: u8) -> Rgba {
    rgba((rgb_hex << 8) | (alpha as u32))
}

fn tinted_glass(base: u32, accent: u32, tint: u8, alpha: u8) -> Rgba {
    let blend = |shift: u32| {
        let base_channel = ((base >> shift) & 0xff) as u32;
        let accent_channel = ((accent >> shift) & 0xff) as u32;
        ((base_channel * (100 - tint as u32) + accent_channel * tint as u32) / 100) as u32
    };
    let rgb = (blend(16) << 16) | (blend(8) << 8) | blend(0);
    with_alpha(rgb, alpha)
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub accent_theme: AccentTheme,
    // Main & Settings Liquid Glass surfaces (theme-tinted, balanced for text legibility)
    pub window_bg: Rgba,
    pub sidebar_bg: Rgba,
    pub panel_bg: Rgba,
    pub card_bg: Rgba,
    pub card_hover: Rgba,
    pub card_selected: Rgba,
    pub card_selected_border: Rgba,
    // Quick Picker neutral transparent glass surfaces (theme only colors the Chinese carving pattern)
    pub picker_bg: Rgba,
    pub picker_footer_bg: Rgba,
    pub picker_card_hover: Rgba,
    pub picker_card_selected: Rgba,
    pub picker_card_selected_border: Rgba,
    // Shared borders & typography
    pub glass_border: Rgba,
    pub glass_highlight: Rgba,
    pub divider: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub accent: Rgba,
    pub accent_text: Rgba,
    pub accent_hover: Rgba,
    pub accent_active: Rgba,
    pub accent_soft: Rgba,
    pub accent_fg: Rgba,
    pub switch_off_bg: Rgba,
    pub segment_bg: Rgba,
    pub segment_active_bg: Rgba,
    pub segment_active_fg: Rgba,
    pub input_bg: Rgba,
    pub input_focus_bg: Rgba,
    pub input_border: Rgba,
    pub input_focus_border: Rgba,
    pub keycap_bg: Rgba,
    pub keycap_border: Rgba,
    pub danger: Rgba,
    pub danger_soft: Rgba,
    pub danger_hover: Rgba,
    pub danger_border: Rgba,
    pub success: Rgba,
}

impl Palette {
    pub fn resolve(mode_str: &str, accent_str: &str, system_appearance: WindowAppearance) -> Self {
        let dark = AppearanceMode::from_str(mode_str).is_dark(system_appearance);
        let accent = AccentTheme::from_str(accent_str);
        Self::for_mode(dark, accent)
    }

    pub fn for_mode(dark: bool, accent_theme: AccentTheme) -> Self {
        let accent_hex = accent_theme.hex_rgb();
        let accent_text_hex = accent_theme.text_rgb(dark);
        let hover_hex = accent_theme.hover_rgb(dark);
        let active_hex = accent_theme.active_rgb(dark);
        if dark {
            Self {
                dark: true,
                accent_theme,
                // Rich obsidian Liquid Glass tinted with active theme, paired with high-legibility frosted cards
                window_bg: tinted_glass(0x0C111B, accent_hex, 18, 0x86),
                sidebar_bg: tinted_glass(0x101827, accent_hex, 22, 0x8E),
                panel_bg: tinted_glass(0x121B2B, accent_hex, 16, 0x84),
                card_bg: tinted_glass(0x172132, accent_hex, 10, 0xB8),
                card_hover: tinted_glass(0x213047, accent_hex, 16, 0xCC),
                card_selected: tinted_glass(0x1B273A, accent_hex, 28, 0xDE),
                card_selected_border: with_alpha(accent_text_hex, 0x94),
                // Neutral semi-transparent glass for Quick Picker (theme affects carving pattern only)
                picker_bg: rgba(0x0C121C66),
                picker_footer_bg: rgba(0x11182748),
                picker_card_hover: rgba(0xFFFFFF18),
                picker_card_selected: rgba(0xFFFFFF24),
                picker_card_selected_border: rgba(0xFFFFFF3E),
                // Crisp borders and high-contrast typography on dark glass
                glass_border: tinted_glass(0xFFFFFF, accent_text_hex, 18, 0x2E),
                glass_highlight: tinted_glass(0xFFFFFF, accent_text_hex, 22, 0x52),
                divider: tinted_glass(0xFFFFFF, accent_text_hex, 14, 0x1E),
                text_primary: rgba(0xF8FAFCFF),
                text_secondary: rgba(0xCBD5E1FF),
                text_muted: rgba(0x94A3B8FF),
                accent: with_alpha(accent_hex, 0xFF),
                accent_text: with_alpha(accent_text_hex, 0xFF),
                accent_hover: with_alpha(hover_hex, 0xFF),
                accent_active: with_alpha(active_hex, 0xFF),
                accent_soft: with_alpha(accent_text_hex, 0x22),
                accent_fg: rgba(0xFFFFFFFF),
                switch_off_bg: rgba(0x475569C4),
                segment_bg: rgba(0xFFFFFF12),
                segment_active_bg: rgba(0xFFFFFF26),
                segment_active_fg: rgba(0xF8FAFCFF),
                input_bg: rgba(0xFFFFFF12),
                input_focus_bg: rgba(0xFFFFFF1C),
                input_border: rgba(0xFFFFFF1E),
                input_focus_border: with_alpha(accent_text_hex, 0x8A),
                keycap_bg: rgba(0xFFFFFF16),
                keycap_border: rgba(0xFFFFFF26),
                danger: rgba(0xFCA5A5FF),
                danger_soft: rgba(0xEF44442C),
                danger_hover: rgba(0xEF444446),
                danger_border: rgba(0xF8717158),
                success: rgba(0x34D399FF),
            }
        } else {
            Self {
                dark: false,
                accent_theme,
                // Luminous theme-tinted Liquid Glass with clean frosted white cards for effortless reading
                window_bg: tinted_glass(0xEEF4FA, accent_hex, 18, 0x6A),
                sidebar_bg: tinted_glass(0xE8F0F9, accent_hex, 24, 0x76),
                panel_bg: tinted_glass(0xF4F8FD, accent_hex, 15, 0x72),
                card_bg: tinted_glass(0xFFFFFF, accent_hex, 5, 0xBA),
                card_hover: tinted_glass(0xFFFFFF, accent_hex, 10, 0xD8),
                card_selected: tinted_glass(0xFFFFFF, accent_hex, 16, 0xEB),
                card_selected_border: with_alpha(accent_hex, 0x8A),
                // Neutral semi-transparent glass for Quick Picker (theme affects carving pattern only)
                picker_bg: rgba(0xF8FAFC52),
                picker_footer_bg: rgba(0xFFFFFF46),
                picker_card_hover: rgba(0xFFFFFF8C),
                picker_card_selected: rgba(0xFFFFFFCC),
                picker_card_selected_border: rgba(0x0F172A26),
                // Crisp borders and high-contrast ink typography on light glass
                glass_border: tinted_glass(0xFFFFFF, accent_hex, 12, 0xCC),
                glass_highlight: tinted_glass(0xFFFFFF, accent_hex, 8, 0xF2),
                divider: tinted_glass(0x0F172A, accent_hex, 16, 0x18),
                text_primary: rgba(0x0F172AFF),
                text_secondary: rgba(0x334155FF),
                text_muted: rgba(0x526074FF),
                accent: with_alpha(accent_hex, 0xFF),
                accent_text: with_alpha(accent_text_hex, 0xFF),
                accent_hover: with_alpha(hover_hex, 0xFF),
                accent_active: with_alpha(active_hex, 0xFF),
                accent_soft: with_alpha(accent_hex, 0x18),
                accent_fg: rgba(0xFFFFFFFF),
                switch_off_bg: rgba(0x94A3B8CC),
                segment_bg: rgba(0x0F172A0E),
                segment_active_bg: rgba(0xFFFFFFF5),
                segment_active_fg: rgba(0x0F172AFF),
                input_bg: rgba(0xFFFFFF99),
                input_focus_bg: rgba(0xFFFFFFEC),
                input_border: rgba(0x0F172A1A),
                input_focus_border: with_alpha(accent_hex, 0x72),
                keycap_bg: rgba(0x0F172A0E),
                keycap_border: rgba(0x0F172A1E),
                danger: rgba(0xB91C1CFF),
                danger_soft: rgba(0xDC262618),
                danger_hover: rgba(0xDC26262C),
                danger_border: rgba(0xDC262640),
                success: rgba(0x059669FF),
            }
        }
    }
}

#[derive(Clone)]
struct CarvingAssets {
    corner_tl: Arc<Image>,
    corner_tr: Arc<Image>,
    corner_bl: Arc<Image>,
    corner_br: Arc<Image>,
    medallion: Arc<Image>,
}

fn tint_and_encode_png(
    src_bytes: &[u8],
    c1: u32,
    c2: u32,
    alpha_scale: f32,
    flip_x: bool,
    flip_y: bool,
) -> Arc<Image> {
    let decoded = image::load_from_memory(src_bytes)
        .expect("decode embedded carving png")
        .to_rgba8();
    let (w, h) = decoded.dimensions();
    let mut out = image::RgbaImage::new(w, h);
    let r1 = ((c1 >> 16) & 0xff) as f32;
    let g1 = ((c1 >> 8) & 0xff) as f32;
    let b1 = (c1 & 0xff) as f32;
    let r2 = ((c2 >> 16) & 0xff) as f32;
    let g2 = ((c2 >> 8) & 0xff) as f32;
    let b2 = (c2 & 0xff) as f32;
    let denom = ((w + h).max(1)) as f32;

    for y in 0..h {
        let sy = if flip_y { h - 1 - y } else { y };
        for x in 0..w {
            let sx = if flip_x { w - 1 - x } else { x };
            let px = decoded.get_pixel(sx, sy);
            if px[3] == 0 {
                continue;
            }
            let t = ((x + y) as f32 / denom).clamp(0.0, 1.0);
            let r = (r1 + (r2 - r1) * t).round() as u8;
            let g = (g1 + (g2 - g1) * t).round() as u8;
            let b = (b1 + (b2 - b1) * t).round() as u8;
            let a = ((px[3] as f32) * alpha_scale).round().clamp(0.0, 255.0) as u8;
            out.put_pixel(x, y, image::Rgba([r, g, b, a]));
        }
    }

    let mut png_bytes = Vec::new();
    let mut cursor = Cursor::new(&mut png_bytes);
    image::DynamicImage::ImageRgba8(out)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .expect("encode tinted carving png");
    Arc::new(Image::from_bytes(ImageFormat::Png, png_bytes))
}

fn carving_assets_for(dark: bool, theme: AccentTheme) -> CarvingAssets {
    static CACHE: OnceLock<Mutex<HashMap<(bool, AccentTheme), CarvingAssets>>> = OnceLock::new();
    let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().unwrap();
    if let Some(existing) = guard.get(&(dark, theme)) {
        return existing.clone();
    }
    let (c1, c2) = theme.carving_rgb(dark);
    let corner_alpha = if dark { 0.16 } else { 0.13 };
    let medallion_alpha = if dark { 0.10 } else { 0.08 };

    let assets = CarvingAssets {
        corner_tl: tint_and_encode_png(CARVING_CORNER_PNG, c1, c2, corner_alpha, false, false),
        corner_tr: tint_and_encode_png(CARVING_CORNER_PNG, c1, c2, corner_alpha, true, false),
        corner_bl: tint_and_encode_png(CARVING_CORNER_PNG, c1, c2, corner_alpha, false, true),
        corner_br: tint_and_encode_png(CARVING_CORNER_PNG, c1, c2, corner_alpha, true, true),
        medallion: tint_and_encode_png(CARVING_MEDALLION_PNG, c1, c2, medallion_alpha, false, false),
    };
    guard.insert((dark, theme), assets.clone());
    assets
}

/// Traditional Chinese carved lattice & lotus filigree glass background layer for the Quick Picker.
/// Composed of 4 corner Ruyi-cloud/meander brackets, top/bottom Huiwen trim, and a central Begonia
/// interlocking-lotus medallion tinted exclusively by the active `AccentTheme`.
pub fn chinese_carving_layer(pal: Palette) -> Div {
    let assets = carving_assets_for(pal.dark, pal.accent_theme);

    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        // Center Begonia & Interlocking Lotus medallion (scales gracefully at any dynamic height)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .p_4()
                .child(
                    img(assets.medallion)
                        .w(px(236.0))
                        .h(px(236.0))
                        .max_w_full()
                        .max_h_full()
                        .object_fit(ObjectFit::Contain),
                ),
        )
        // Four symmetrical corner Ruyi-cloud & Huiwen lattice brackets
        .child(
            img(assets.corner_tl)
                .absolute()
                .top(px(6.0))
                .left(px(6.0))
                .w(px(76.0))
                .h(px(76.0))
                .object_fit(ObjectFit::Contain),
        )
        .child(
            img(assets.corner_tr)
                .absolute()
                .top(px(6.0))
                .right(px(6.0))
                .w(px(76.0))
                .h(px(76.0))
                .object_fit(ObjectFit::Contain),
        )
        .child(
            img(assets.corner_bl)
                .absolute()
                .bottom(px(6.0))
                .left(px(6.0))
                .w(px(76.0))
                .h(px(76.0))
                .object_fit(ObjectFit::Contain),
        )
        .child(
            img(assets.corner_br)
                .absolute()
                .bottom(px(6.0))
                .right(px(6.0))
                .w(px(76.0))
                .h(px(76.0))
                .object_fit(ObjectFit::Contain),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_glass_is_theme_tinted_while_picker_glass_stays_neutral_with_themed_carving() {
        let blue_light = Palette::for_mode(false, AccentTheme::GlacierBlue);
        let amber_light = Palette::for_mode(false, AccentTheme::AmberGold);
        let blue_dark = Palette::for_mode(true, AccentTheme::GlacierBlue);
        let rose_dark = Palette::for_mode(true, AccentTheme::CoralRose);

        // Main & Settings Liquid Glass reflects theme color
        assert_ne!(blue_light.window_bg, amber_light.window_bg);
        assert_ne!(blue_light.sidebar_bg, amber_light.sidebar_bg);
        assert_ne!(blue_light.accent_text, amber_light.accent_text);
        assert_ne!(blue_dark.window_bg, rose_dark.window_bg);
        assert_ne!(blue_dark.accent_text, rose_dark.accent_text);

        // Quick Picker glass base stays neutral transparent glass across themes
        assert_eq!(blue_light.picker_bg, amber_light.picker_bg);
        assert_eq!(blue_dark.picker_bg, rose_dark.picker_bg);
        assert!(blue_light.picker_bg.a < 0.5);
        assert!(blue_dark.picker_bg.a < 0.6);

        // Chinese carving art color changes with theme and encodes cleanly
        assert_ne!(
            AccentTheme::GlacierBlue.carving_rgb(false),
            AccentTheme::AmberGold.carving_rgb(false)
        );
        let assets = carving_assets_for(true, AccentTheme::GlacierBlue);
        assert!(!assets.corner_tl.bytes().is_empty());
        assert!(!assets.medallion.bytes().is_empty());
    }

    #[test]
    fn appearance_and_accent_roundtrip() {
        assert_eq!(AppearanceMode::from_str("dark"), AppearanceMode::Dark);
        assert_eq!(AppearanceMode::from_str("system"), AppearanceMode::System);
        assert_eq!(AppearanceMode::from_str("unknown"), AppearanceMode::Light);
        assert!(AppearanceMode::System.is_dark(WindowAppearance::Dark));
        assert!(!AppearanceMode::System.is_dark(WindowAppearance::Light));

        for theme in AccentTheme::ALL {
            assert_eq!(AccentTheme::from_str(theme.as_str()), theme);
            assert!(!theme.label().is_empty());
        }
    }
}
