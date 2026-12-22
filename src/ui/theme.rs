//! Visual design tokens, palette constants, `nsh-longbridge` theme scope, and shadow/divider helpers.

use std::sync::LazyLock;

use nsh_core::prelude::*;
use nsh_longbridge::{
    DialogHeaderAlign, HostConventions, ScopeTokens, ThemeAppearance, ToastPlacement,
    provide_theme_scope_with,
};

// Motion duration tokens (milliseconds), aligned with DESIGN.md.
pub const MOTION_INSTANT: f32 = 120.0;
pub const MOTION_FAST: f32 = 180.0;
pub const MOTION_BASE: f32 = 240.0;
pub const MOTION_SLOW: f32 = 360.0;

// Shared `nsh-longbridge` dark cinema theme scope (parsed once, shared across all views).
pub static CINE_TOKENS: LazyLock<ScopeTokens> = LazyLock::new(|| {
    let mut tokens = HostConventions::default()
        .toast_placement(ToastPlacement::BottomCenter)
        .dialog_header_align(DialogHeaderAlign::Center)
        .menu_shortcut_visible(true)
        .scope_tokens();

    tokens = tokens
        .set("radius", "10px")
        .set("control-height", 32)
        .set("duration", 150)
        .set("background", "#050506")
        .set("foreground", "#e5e5e5")
        .set("card", "#222226")
        .set("card-foreground", "#e5e5e5")
        .set("popover", "#19191b")
        .set("popover-foreground", "#e5e5e5")
        .set("primary", "#3584e4")
        .set("primary-foreground", "#ffffff")
        .set("secondary", "#262628")
        .set("secondary-foreground", "#e5e5e5")
        .set("muted", "#262628")
        .set("muted-foreground", "#a8a8ae")
        .set("accent", "#343438")
        .set("accent-foreground", "#ffffff")
        .set("destructive", "#e01b24")
        .set("destructive-foreground", "#ffffff")
        .set("border", "rgba(255, 255, 255, 0.12)")
        .set("input", "rgba(255, 255, 255, 0.16)")
        .set("ring", "#78aeed")
        .set("overlay", "rgba(0, 0, 0, 0.56)")
        .set("dialog", "#050506")
        .set("dialog-border", "rgba(255, 255, 255, 0.12)")
        .set("dialog-radius", "16px")
        .set("sheet", "rgba(5, 5, 6, 0.94)")
        .set("sheet-border", "rgba(255, 255, 255, 0.13)")
        .set("toast", "rgba(25, 25, 27, 0.96)")
        .set("toast-border", "rgba(255, 255, 255, 0.12)")
        .set("toast-radius", "9999px")
        .set("toast-offset", 44);

    tokens
});

/// Provides Cine NSH's dark cinema theme scope to all `nsh-longbridge` components in the current
/// component subtree without adding a wrapper view node.
pub fn apply_cine_theme_scope() {
    let _ = provide_theme_scope_with(CINE_TOKENS.clone(), Some(ThemeAppearance::Dark));
}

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
