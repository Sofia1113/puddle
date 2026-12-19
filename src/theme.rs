use gpui_kit::{rgba, Rgba, WindowAppearance};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    pub window_bg: Rgba,
    pub sidebar_bg: Rgba,
    pub panel_bg: Rgba,
    pub card_bg: Rgba,
    pub card_hover: Rgba,
    pub card_selected: Rgba,
    pub card_selected_border: Rgba,
    pub glass_border: Rgba,
    pub glass_highlight: Rgba,
    pub divider: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub accent: Rgba,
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
        let hover_hex = accent_theme.hover_rgb(dark);
        let active_hex = accent_theme.active_rgb(dark);
        if dark {
            Self {
                window_bg: tinted_glass(0x0E141D, accent_hex, 30, 0x72),
                sidebar_bg: tinted_glass(0x131C2B, accent_hex, 36, 0x56),
                panel_bg: tinted_glass(0x162131, accent_hex, 28, 0x4C),
                card_bg: tinted_glass(0x1E2B3E, accent_hex, 24, 0x48),
                card_hover: tinted_glass(0x283A52, accent_hex, 34, 0x62),
                card_selected: with_alpha(accent_hex, 0x40),
                card_selected_border: with_alpha(accent_hex, 0xA8),
                glass_border: tinted_glass(0xFFFFFF, accent_hex, 24, 0x2E),
                glass_highlight: tinted_glass(0xFFFFFF, accent_hex, 26, 0x52),
                divider: tinted_glass(0xFFFFFF, accent_hex, 20, 0x1E),
                text_primary: rgba(0xF9FAFBFF),
                text_secondary: rgba(0x9CA3AFFF),
                text_muted: rgba(0x6B7280FF),
                accent: with_alpha(accent_hex, 0xFF),
                accent_hover: with_alpha(hover_hex, 0xFF),
                accent_active: with_alpha(active_hex, 0xFF),
                accent_soft: with_alpha(accent_hex, 0x2E),
                accent_fg: rgba(0xFFFFFFFF),
                switch_off_bg: rgba(0x475569B8),
                segment_bg: rgba(0xFFFFFF10),
                segment_active_bg: rgba(0xFFFFFF24),
                segment_active_fg: rgba(0xF9FAFBFF),
                input_bg: rgba(0xFFFFFF0D),
                input_focus_bg: rgba(0xFFFFFF16),
                input_border: rgba(0xFFFFFF16),
                input_focus_border: with_alpha(accent_hex, 0x80),
                keycap_bg: rgba(0xFFFFFF14),
                keycap_border: rgba(0xFFFFFF24),
                danger: rgba(0xF87171FF),
                danger_soft: rgba(0xEF444424),
                danger_hover: rgba(0xEF44443C),
                danger_border: rgba(0xF8717148),
                success: rgba(0x34D399FF),
            }
        } else {
            Self {
                window_bg: tinted_glass(0xEEF4FA, accent_hex, 34, 0x52),
                sidebar_bg: tinted_glass(0xE8F0F9, accent_hex, 42, 0x5E),
                panel_bg: tinted_glass(0xF4F8FD, accent_hex, 32, 0x58),
                card_bg: tinted_glass(0xFFFFFF, accent_hex, 18, 0x66),
                card_hover: tinted_glass(0xFFFFFF, accent_hex, 28, 0x82),
                card_selected: with_alpha(accent_hex, 0x26),
                card_selected_border: with_alpha(accent_hex, 0x88),
                glass_border: tinted_glass(0xFFFFFF, accent_hex, 18, 0xBA),
                glass_highlight: tinted_glass(0xFFFFFF, accent_hex, 12, 0xEB),
                divider: tinted_glass(0x0F172A, accent_hex, 24, 0x16),
                text_primary: rgba(0x111827FF),
                text_secondary: rgba(0x4B5563FF),
                text_muted: rgba(0x6B7280FF),
                accent: with_alpha(accent_hex, 0xFF),
                accent_hover: with_alpha(hover_hex, 0xFF),
                accent_active: with_alpha(active_hex, 0xFF),
                accent_soft: with_alpha(accent_hex, 0x1A),
                accent_fg: rgba(0xFFFFFFFF),
                switch_off_bg: rgba(0xCBD5E1D9),
                segment_bg: rgba(0x0F172A0E),
                segment_active_bg: rgba(0xFFFFFFFF),
                segment_active_fg: rgba(0x111827FF),
                input_bg: rgba(0x0F172A0A),
                input_focus_bg: rgba(0xFFFFFFF2),
                input_border: rgba(0x0F172A14),
                input_focus_border: with_alpha(accent_hex, 0x60),
                keycap_bg: rgba(0x0F172A0C),
                keycap_border: rgba(0x0F172A1C),
                danger: rgba(0xDC2626FF),
                danger_soft: rgba(0xDC262614),
                danger_hover: rgba(0xDC262626),
                danger_border: rgba(0xDC262638),
                success: rgba(0x059669FF),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_surfaces_are_translucent_and_theme_tinted() {
        let blue = Palette::for_mode(false, AccentTheme::GlacierBlue);
        let amber = Palette::for_mode(false, AccentTheme::AmberGold);
        let dark = Palette::for_mode(true, AccentTheme::GlacierBlue);

        assert_ne!(blue.window_bg, amber.window_bg);
        assert_ne!(blue.sidebar_bg, amber.sidebar_bg);
        assert_ne!(blue.card_bg, amber.card_bg);
        assert_ne!(blue.card_selected, amber.card_selected);
        assert_ne!(blue.glass_border, amber.glass_border);
        assert_ne!(blue.glass_highlight, amber.glass_highlight);
        assert_ne!(dark.panel_bg, blue.panel_bg);
        assert!(blue.card_bg.a < 1.0);
        assert!(blue.window_bg.a < blue.sidebar_bg.a);
        assert!(blue.sidebar_bg.a < 1.0);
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
