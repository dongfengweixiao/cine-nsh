//! Visual design tokens, palette constants, and shadow/divider helpers.

use nsh_core::prelude::*;

// Palette
pub const BG_CANVAS: u32 = 0x050506;
pub const BG_START_BOTTOM: u32 = 0x0C0C0E;
pub const BG_SURFACE: u32 = 0x050506;
pub const BG_CARD: u32 = 0x3C3C3E; // rgba(60, 60, 62, 0.66)
pub const ADW_CARD_BG: u32 = 0x222226;
pub const BG_POPOVER: u32 = 0x19191B; // rgba(25, 25, 27, 0.975)
pub const BG_ELEVATED: u32 = 0x262628;
pub const BG_HOVER: u32 = 0x343438;
pub const BG_ACTIVE: u32 = 0x424246;
pub const BORDER_SUBTLE: u32 = 0x2E3038;

pub const CINE_LIGHT_PILL: u32 = 0xE5E5E5;
pub const CINE_LIGHT_PILL_HOVER: u32 = 0xFFFFFF;
pub const CINE_LIGHT_PILL_FG: u32 = 0x000000;

pub const ACCENT: u32 = 0x3584E4;
pub const ACCENT_STANDALONE: u32 = 0x78AEED;
pub const ACCENT_HOVER: u32 = 0x4A96F0;
pub const ACCENT_SOFT: u32 = 0x1E3A5F;
pub const DESTRUCTIVE: u32 = 0xE01B24;
pub const DESTRUCTIVE_FG: u32 = 0xFF7B80;
pub const DESTRUCTIVE_HOVER: u32 = 0xF0353E;

pub const TEXT_PRIMARY: u32 = 0xE5E5E5;
pub const TEXT_SECONDARY: u32 = 0xA8A8AE;
pub const TEXT_MUTED: u32 = 0x808086;

pub fn c_rgb(hex: u32) -> Hsla {
    rgb(hex).to_hsla()
}

pub fn c_rgba(hex: u32, alpha: f32) -> Hsla {
    rgb(hex).to_hsla().opacity(alpha)
}

pub fn card_bg() -> Hsla {
    c_rgba(BG_CARD, 0.66)
}

pub fn card_hover_bg() -> Hsla {
    c_rgba(0x47474A, 0.72)
}

pub fn card_active_bg() -> Hsla {
    c_rgba(0x525256, 0.78)
}

pub fn sheet_bg() -> Hsla {
    c_rgba(BG_CANVAS, 0.925)
}

pub fn popover_bg() -> Hsla {
    c_rgba(BG_POPOVER, 0.975)
}

pub fn modal_backdrop_bg() -> Hsla {
    c_rgba(0x000000, 0.56)
}

pub fn separator_line() -> View {
    view().w_full().h(px(1.0)).bg(c_rgba(0xFFFFFF, 0.08))
}

pub fn card_divider() -> View {
    view().w_full().h(px(1.0)).bg(c_rgba(0xFFFFFF, 0.06))
}

pub fn card_row_divider() -> View {
    view().w_full().h(px(1.0)).bg(c_rgba(0x000000, 0.50))
}

pub fn drop_shadow(color: Hsla, blur: f32, offset_y: f32) -> [BoxShadow; 1] {
    [BoxShadow {
        offset_x: px(0.0),
        offset_y: px(offset_y),
        blur: px(blur),
        spread: px(0.0),
        color: color.into(),
        inset: false,
    }]
}
