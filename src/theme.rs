use cpui::{Color, Theme};

/// True macOS Sequoia / iOS 18 inspired Light & Dark tokens.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub sidebar_bg: Color,
    pub canvas_bg: Color,
    pub card_bg: Color,
    pub subtle_bg: Color,
    pub border_soft: Color,
    pub divider: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub online: Color,
    pub online_soft: Color,
    pub offline: Color,
    pub warn: Color,
    pub warn_soft: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub star: Color,
    pub indigo: Color,
    pub indigo_soft: Color,
    pub teal: Color,
    pub teal_soft: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
}

impl Palette {
    pub fn from_theme(theme: &Theme) -> Self {
        if theme.is_dark() {
            Self {
                sidebar_bg: Color::hex(0x161618),
                canvas_bg: Color::hex(0x0E0E10),
                card_bg: Color::hex(0x1C1C1E),
                subtle_bg: Color::hex(0x26262A),
                border_soft: Color::hex(0x2C2C30),
                divider: Color::hex(0x2A2A2E),
                accent: Color::hex(0x0A84FF),
                accent_soft: Color::hex(0x0A84FF).alpha(0.16),
                online: Color::hex(0x30D158),
                online_soft: Color::hex(0x30D158).alpha(0.16),
                offline: Color::hex(0x636366),
                warn: Color::hex(0xFF9F0A),
                warn_soft: Color::hex(0xFF9F0A).alpha(0.16),
                danger: Color::hex(0xFF453A),
                danger_soft: Color::hex(0xFF453A).alpha(0.16),
                star: Color::hex(0xFFD60A),
                indigo: Color::hex(0x5E5CE6),
                indigo_soft: Color::hex(0x5E5CE6).alpha(0.18),
                teal: Color::hex(0x40C8E0),
                teal_soft: Color::hex(0x40C8E0).alpha(0.16),
                text_primary: Color::hex(0xF5F5F7),
                text_secondary: Color::hex(0x98989D),
                text_tertiary: Color::hex(0x6E6E73),
            }
        } else {
            Self {
                sidebar_bg: Color::hex(0xF5F5F7),
                canvas_bg: Color::hex(0xEFEFF4),
                card_bg: Color::hex(0xFFFFFF),
                subtle_bg: Color::hex(0xF2F2F7),
                border_soft: Color::hex(0xE2E2E7),
                divider: Color::hex(0xE5E5EA),
                accent: Color::hex(0x007AFF),
                accent_soft: Color::hex(0x007AFF).alpha(0.10),
                online: Color::hex(0x28CD41),
                online_soft: Color::hex(0x34C759).alpha(0.12),
                offline: Color::hex(0xAEAEB2),
                warn: Color::hex(0xFF9500),
                warn_soft: Color::hex(0xFF9500).alpha(0.13),
                danger: Color::hex(0xFF3B30),
                danger_soft: Color::hex(0xFF3B30).alpha(0.11),
                star: Color::hex(0xF5A623),
                indigo: Color::hex(0x5856D6),
                indigo_soft: Color::hex(0x5856D6).alpha(0.11),
                teal: Color::hex(0x00A3BF),
                teal_soft: Color::hex(0x30B0C7).alpha(0.12),
                text_primary: Color::hex(0x1D1D1F),
                text_secondary: Color::hex(0x6E6E73),
                text_tertiary: Color::hex(0x8E8E93),
            }
        }
    }
}

pub fn apple_light_theme() -> Theme {
    Theme {
        background: Color::hex(0xEFEFF4),
        foreground: Color::hex(0x1D1D1F),
        surface: Color::hex(0xFFFFFF),
        muted: Color::hex(0xE8E8ED),
        muted_foreground: Color::hex(0x6E6E73),
        border: Color::hex(0xDCDCE1),
        border_strong: Color::hex(0xC7C7CC),
        accent: Color::hex(0x007AFF),
        accent_hover: Color::hex(0x0066D6),
        accent_active: Color::hex(0x0055B3),
        accent_foreground: Color::hex(0xFFFFFF),
        secondary: Color::hex(0xE5E5EA),
        secondary_foreground: Color::hex(0x1D1D1F),
        danger: Color::hex(0xFF3B30),
        danger_hover: Color::hex(0xE03126),
        danger_active: Color::hex(0xC92A20),
        danger_foreground: Color::hex(0xFFFFFF),
        success: Color::hex(0x34C759),
        warning: Color::hex(0xFF9500),
        ring: Color::hex(0x007AFF).alpha(0.32),
        shadow: Color::hex(0x000000).alpha(0.06),
        selection: Color::hex(0x007AFF).alpha(0.18),
        radius_sm: 6.0,
        radius: 9.0,
        radius_lg: 13.0,
        control_height_sm: 26.0,
        control_height: 32.0,
        control_height_lg: 38.0,
        row_height: 34.0,
        motion: 0.0, // Disable all built-in animations for snappy, zero-waste responsiveness.
        ..Theme::light()
    }
}

pub fn apple_dark_theme() -> Theme {
    Theme {
        background: Color::hex(0x0E0E10),
        foreground: Color::hex(0xF5F5F7),
        surface: Color::hex(0x1C1C1E),
        muted: Color::hex(0x28282C),
        muted_foreground: Color::hex(0x98989D),
        border: Color::hex(0x2F2F34),
        border_strong: Color::hex(0x48484E),
        accent: Color::hex(0x0A84FF),
        accent_hover: Color::hex(0x3399FF),
        accent_active: Color::hex(0x0071E3),
        accent_foreground: Color::hex(0xFFFFFF),
        secondary: Color::hex(0x2C2C30),
        secondary_foreground: Color::hex(0xF5F5F7),
        danger: Color::hex(0xFF453A),
        danger_hover: Color::hex(0xFF6961),
        danger_active: Color::hex(0xD9372D),
        danger_foreground: Color::hex(0xFFFFFF),
        success: Color::hex(0x30D158),
        warning: Color::hex(0xFF9F0A),
        ring: Color::hex(0x0A84FF).alpha(0.45),
        shadow: Color::hex(0x000000).alpha(0.40),
        selection: Color::hex(0x0A84FF).alpha(0.28),
        radius_sm: 6.0,
        radius: 9.0,
        radius_lg: 13.0,
        control_height_sm: 26.0,
        control_height: 32.0,
        control_height_lg: 38.0,
        row_height: 34.0,
        motion: 0.0, // Disable all built-in animations for snappy, zero-waste responsiveness.
        ..Theme::dark()
    }
}
