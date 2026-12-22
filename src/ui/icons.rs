//! Unified Lucide vector icons (`nsh-icon` + `nsh-icon-lucide`) and embedded Cine NSH app logo.
//!
//! Only the icons referenced by [`Icon::lucide`] are compiled into the binary; tinting is handled
//! natively via `text_color` without runtime SVG string rewriting.

use nsh_core::{element::ImageSrc, prelude::*};
use nsh_icon_lucide::Lucide;

use crate::ui::theme::{TEXT_PRIMARY, c_rgb};

pub const APP_LOGO_SVG: &str =
    include_str!("../../assets/icons/apps/io.github.dongfengweixiao.cine_nsh.svg");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Prev,
    Next,
    VolMute,
    VolLow,
    VolMid,
    VolMax,
    VolOver,
    Subs,
    SubsOff,
    Audio,
    AudioOff,
    Video,
    Chapters,
    Shuffle,
    AbLoop,
    Repeat,
    RepeatFile,
    Playlist,
    Options,
    Fullscreen,
    Restore,
    Undo,
    RotateLeft,
    RotateRight,
    FlipH,
    FlipV,
    Folder,
    Globe,
    AudioGeneric,
    VideoGeneric,
    ListAdd,
    Multimedia,
    ImageGeneric,
    Iso,
    PlaylistM3u,
    Warning,
    PlayOrSub,
    Menu,
    History,
    Close,
    Trash,
    ClearAll,
    Search,
    Save,
    ChevronDown,
    ChevronRight,
    Ellipsis,
    Minus,
    Plus,
    Spinner,
}

impl Icon {
    /// Maps each Cine NSH semantic icon to its unified `Lucide` vector icon constant.
    pub const fn lucide(self) -> nsh_icon::Icon {
        match self {
            Self::Play | Self::PlayOrSub => Lucide::Play,
            Self::Pause => Lucide::Pause,
            Self::Prev => Lucide::SkipBack,
            Self::Next => Lucide::SkipForward,
            Self::VolMute => Lucide::VolumeX,
            Self::VolLow => Lucide::Volume,
            Self::VolMid => Lucide::Volume1,
            Self::VolMax | Self::VolOver => Lucide::Volume2,
            Self::Subs => Lucide::Captions,
            Self::SubsOff => Lucide::CaptionsOff,
            Self::Audio => Lucide::AudioLines,
            Self::AudioOff => Lucide::AudioLinesOff,
            Self::Video | Self::VideoGeneric => Lucide::Film,
            Self::Chapters => Lucide::ListOrdered,
            Self::Shuffle => Lucide::Shuffle,
            Self::AbLoop => Lucide::Repeat2,
            Self::Repeat => Lucide::Repeat,
            Self::RepeatFile => Lucide::Repeat1,
            Self::Playlist => Lucide::ListVideo,
            Self::Options => Lucide::SlidersHorizontal,
            Self::Fullscreen => Lucide::Maximize,
            Self::Restore => Lucide::Minimize,
            Self::Undo | Self::RotateLeft => Lucide::RotateCcw,
            Self::RotateRight => Lucide::RotateCw,
            Self::FlipH => Lucide::FlipHorizontal2,
            Self::FlipV => Lucide::FlipVertical2,
            Self::Folder => Lucide::Folder,
            Self::Globe => Lucide::Globe,
            Self::AudioGeneric => Lucide::Music,
            Self::ListAdd => Lucide::ListPlus,
            Self::Multimedia => Lucide::Clapperboard,
            Self::ImageGeneric => Lucide::Image,
            Self::Iso => Lucide::Disc,
            Self::PlaylistM3u => Lucide::ListMusic,
            Self::Warning => Lucide::TriangleAlert,
            Self::Menu => Lucide::Menu,
            Self::History => Lucide::RotateCcwClock,
            Self::Close => Lucide::X,
            Self::Trash => Lucide::Trash,
            Self::ClearAll => Lucide::CircleX,
            Self::Search => Lucide::Search,
            Self::Save => Lucide::Download,
            Self::ChevronDown => Lucide::ChevronDown,
            Self::ChevronRight => Lucide::ChevronRight,
            Self::Ellipsis => Lucide::Ellipsis,
            Self::Minus => Lucide::Minus,
            Self::Plus => Lucide::Plus,
            Self::Spinner => Lucide::LoaderCircle,
        }
    }
}

/// Decorative Lucide vector icon in the primary foreground color, hidden from screen readers.
pub fn icon(which: Icon, size_px: f32) -> Svg {
    nsh_icon::icon(which.lucide())
        .size(px(size_px))
        .text_color(c_rgb(TEXT_PRIMARY))
}

/// Decorative Lucide vector icon tinted with an explicit `Hsla` color.
pub fn icon_tinted(which: Icon, size_px: f32, color: Hsla) -> Svg {
    nsh_icon::icon(which.lucide())
        .size(px(size_px))
        .text_color(color)
}

/// Reactive decorative Lucide vector icon whose glyph updates in place without rebuilding its node.
pub fn icon_reactive(which: impl Fn() -> Icon + 'static, size_px: f32) -> Svg {
    nsh_icon::icon(move || which().lucide().src())
        .size(px(size_px))
        .text_color(c_rgb(TEXT_PRIMARY))
}

/// Reactive decorative Lucide vector icon with reactive tint color.
pub fn icon_reactive_tinted(
    which: impl Fn() -> Icon + 'static,
    size_px: f32,
    color: impl Fn() -> Hsla + 'static,
) -> Svg {
    nsh_icon::icon(move || which().lucide().src())
        .size(px(size_px))
        .text_color(color)
}

/// Decorative Lucide vector icon tinted with a `#RRGGBB` hex string.
pub fn icon_colored(which: Icon, size_px: f32, hex_color: &str) -> Svg {
    let hex_val = u32::from_str_radix(hex_color.trim().trim_start_matches('#'), 16)
        .unwrap_or(TEXT_PRIMARY);
    icon_tinted(which, size_px, c_rgb(hex_val))
}

/// Cine NSH brand application logo SVG.
pub fn app_logo(size_px: f32) -> Svg {
    svg(ImageSrc::svg_markup(APP_LOGO_SVG))
        .w(px(size_px))
        .h(px(size_px))
        .accessibility_elements_hidden(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_ICONS: [Icon; 52] = [
        Icon::Play,
        Icon::Pause,
        Icon::Prev,
        Icon::Next,
        Icon::VolMute,
        Icon::VolLow,
        Icon::VolMid,
        Icon::VolMax,
        Icon::VolOver,
        Icon::Subs,
        Icon::SubsOff,
        Icon::Audio,
        Icon::AudioOff,
        Icon::Video,
        Icon::Chapters,
        Icon::Shuffle,
        Icon::AbLoop,
        Icon::Repeat,
        Icon::RepeatFile,
        Icon::Playlist,
        Icon::Options,
        Icon::Fullscreen,
        Icon::Restore,
        Icon::Undo,
        Icon::RotateLeft,
        Icon::RotateRight,
        Icon::FlipH,
        Icon::FlipV,
        Icon::Folder,
        Icon::Globe,
        Icon::AudioGeneric,
        Icon::VideoGeneric,
        Icon::ListAdd,
        Icon::Multimedia,
        Icon::ImageGeneric,
        Icon::Iso,
        Icon::PlaylistM3u,
        Icon::Warning,
        Icon::PlayOrSub,
        Icon::Menu,
        Icon::History,
        Icon::Close,
        Icon::Trash,
        Icon::ClearAll,
        Icon::Search,
        Icon::Save,
        Icon::ChevronDown,
        Icon::ChevronRight,
        Icon::Ellipsis,
        Icon::Minus,
        Icon::Plus,
        Icon::Spinner,
    ];

    #[test]
    fn all_svgs_encode_as_valid_data_uris_and_parse() {
        assert!(!ImageSrc::svg_markup(APP_LOGO_SVG).is_empty());
        nsh_core::svg::drawing(APP_LOGO_SVG).expect("parse app logo SVG");

        for ic in ALL_ICONS {
            let lucide = ic.lucide();
            assert!(
                lucide.data_uri().starts_with("data:image/svg+xml,"),
                "expected SVG data URI for {ic:?}"
            );
            assert!(!lucide.src().is_empty());
        }
    }
}
