//! Embedded vector icons bundled in `cine-nsh/assets/icons/`.

use nsh_core::{element::ImageSrc, prelude::*};

pub const APP_LOGO_SVG: &str =
    include_str!("../../assets/icons/apps/io.github.diegopvlk.Cine.svg");

const RAW_PLAY: &str =
    include_str!("../../assets/icons/actions/cine-playback-start-symbolic.svg");
const RAW_PAUSE: &str =
    include_str!("../../assets/icons/actions/cine-playback-pause-symbolic.svg");
const RAW_PREV: &str =
    include_str!("../../assets/icons/actions/cine-skip-backward-symbolic.svg");
const RAW_NEXT: &str =
    include_str!("../../assets/icons/actions/cine-skip-forward-symbolic.svg");
const RAW_VOL_MUTE: &str =
    include_str!("../../assets/icons/actions/cine-volume-mute-symbolic.svg");
const RAW_VOL_LOW: &str =
    include_str!("../../assets/icons/actions/cine-volume-low-symbolic.svg");
const RAW_VOL_MID: &str =
    include_str!("../../assets/icons/actions/cine-volume-mid-symbolic.svg");
const RAW_VOL_MAX: &str =
    include_str!("../../assets/icons/actions/cine-volume-max-symbolic.svg");
const RAW_VOL_OVER: &str =
    include_str!("../../assets/icons/actions/cine-volume-overamp-symbolic.svg");
const RAW_SUBS: &str =
    include_str!("../../assets/icons/actions/cine-subtitles-symbolic.svg");
const RAW_SUBS_OFF: &str =
    include_str!("../../assets/icons/actions/cine-subtitles-off-symbolic.svg");
const RAW_AUDIO: &str =
    include_str!("../../assets/icons/actions/cine-audio-symbolic.svg");
const RAW_AUDIO_OFF: &str =
    include_str!("../../assets/icons/actions/cine-audio-off-symbolic.svg");
const RAW_VIDEO: &str =
    include_str!("../../assets/icons/actions/cine-video-symbolic.svg");
const RAW_CHAPTERS: &str =
    include_str!("../../assets/icons/actions/cine-chapters-symbolic.svg");
const RAW_SHUFFLE: &str =
    include_str!("../../assets/icons/actions/cine-playlist-shuffle-symbolic.svg");
const RAW_AB_LOOP: &str =
    include_str!("../../assets/icons/actions/cine-ab-loop-symbolic.svg");
const RAW_REPEAT: &str =
    include_str!("../../assets/icons/actions/cine-playlist-repeat-symbolic.svg");
const RAW_REPEAT_FILE: &str =
    include_str!("../../assets/icons/actions/cine-repeat-file-symbolic.svg");
const RAW_PLAYLIST: &str =
    include_str!("../../assets/icons/actions/cine-playlist-symbolic.svg");
const RAW_OPTIONS: &str =
    include_str!("../../assets/icons/actions/cine-options-symbolic.svg");
const RAW_FULLSCREEN: &str =
    include_str!("../../assets/icons/actions/cine-view-fullscreen-symbolic.svg");
const RAW_RESTORE: &str =
    include_str!("../../assets/icons/actions/cine-view-restore-symbolic.svg");
const RAW_UNDO: &str =
    include_str!("../../assets/icons/actions/edit-undo-symbolic.svg");
const RAW_ROTATE_LEFT: &str =
    include_str!("../../assets/icons/actions/object-rotate-left-symbolic.svg");
const RAW_ROTATE_RIGHT: &str =
    include_str!("../../assets/icons/actions/object-rotate-right-symbolic.svg");
const RAW_FLIP_H: &str =
    include_str!("../../assets/icons/actions/object-flip-horizontal-symbolic.svg");
const RAW_FLIP_V: &str =
    include_str!("../../assets/icons/actions/object-flip-vertical-symbolic.svg");
const RAW_FOLDER: &str =
    include_str!("../../assets/icons/actions/cine-folder-symbolic.svg");
const RAW_GLOBE: &str =
    include_str!("../../assets/icons/actions/cine-globe-symbolic.svg");
const RAW_AUDIO_GENERIC: &str =
    include_str!("../../assets/icons/actions/cine-audio-x-generic-symbolic.svg");
const RAW_VIDEO_GENERIC: &str =
    include_str!("../../assets/icons/actions/cine-video-x-generic-symbolic.svg");
const RAW_LIST_ADD: &str =
    include_str!("../../assets/icons/actions/cine-list-add-symbolic.svg");
const RAW_MULTIMEDIA: &str =
    include_str!("../../assets/icons/actions/cine-applications-multimedia-symbolic.svg");
const RAW_IMAGE_GENERIC: &str =
    include_str!("../../assets/icons/actions/cine-image-x-generic-symbolic.svg");
const RAW_ISO: &str = include_str!("../../assets/icons/actions/cine-iso-symbolic.svg");
const RAW_PLAYLIST_M3U: &str =
    include_str!("../../assets/icons/actions/cine-playlist-m3u-symbolic.svg");
const RAW_WARNING: &str = include_str!("../../assets/icons/actions/cine-warning-symbolic.svg");

const RAW_MENU: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path fill="currentColor" d="M2 3.5h12v1.5H2zm0 3.75h12v1.5H2zM2 11h12v1.5H2z"/></svg>"##;
const RAW_HISTORY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path fill="currentColor" d="M8 2a6 6 0 1 0 6 6h-1.5A4.5 4.5 0 1 1 8 3.5V6l3-2.5L8 1v1zm-.75 3v3.5l2.75 1.65.75-1.23-2-1.2V5h-1.5z"/></svg>"##;
const RAW_CLOSE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path fill="currentColor" d="M4.2 3.1 8 6.9l3.8-3.8 1.1 1.1L9.1 8l3.8 3.8-1.1 1.1L8 9.1l-3.8 3.8-1.1-1.1L6.9 8 3.1 4.2z"/></svg>"##;
const RAW_TRASH: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path fill="currentColor" d="M6 2h4l.5 1H13v1.5H3V3h2.5L6 2zm-2 3.5h8l-.6 8.2a1 1 0 0 1-1 .8H5.6a1 1 0 0 1-1-.8L4 5.5z"/></svg>"##;
const RAW_SEARCH: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path fill="currentColor" d="M6.8 2a4.8 4.8 0 1 0 3.04 8.51l3.33 3.33 1.06-1.06-3.33-3.33A4.8 4.8 0 0 0 6.8 2zm0 1.5a3.3 3.3 0 1 1 0 6.6 3.3 3.3 0 0 1 0-6.6z"/></svg>"##;
const RAW_SAVE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path fill="currentColor" d="M3 2h8l2 2v9a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1zm2 1.5v3h5v-3H5zm0 6v3h6v-3H5z"/></svg>"##;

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
    Menu,
    History,
    Close,
    Trash,
    Search,
    Save,
}

impl Icon {
    fn raw_svg(self) -> &'static str {
        match self {
            Self::Play => RAW_PLAY,
            Self::Pause => RAW_PAUSE,
            Self::Prev => RAW_PREV,
            Self::Next => RAW_NEXT,
            Self::VolMute => RAW_VOL_MUTE,
            Self::VolLow => RAW_VOL_LOW,
            Self::VolMid => RAW_VOL_MID,
            Self::VolMax => RAW_VOL_MAX,
            Self::VolOver => RAW_VOL_OVER,
            Self::Subs => RAW_SUBS,
            Self::SubsOff => RAW_SUBS_OFF,
            Self::Audio => RAW_AUDIO,
            Self::AudioOff => RAW_AUDIO_OFF,
            Self::Video => RAW_VIDEO,
            Self::Chapters => RAW_CHAPTERS,
            Self::Shuffle => RAW_SHUFFLE,
            Self::AbLoop => RAW_AB_LOOP,
            Self::Repeat => RAW_REPEAT,
            Self::RepeatFile => RAW_REPEAT_FILE,
            Self::Playlist => RAW_PLAYLIST,
            Self::Options => RAW_OPTIONS,
            Self::Fullscreen => RAW_FULLSCREEN,
            Self::Restore => RAW_RESTORE,
            Self::Undo => RAW_UNDO,
            Self::RotateLeft => RAW_ROTATE_LEFT,
            Self::RotateRight => RAW_ROTATE_RIGHT,
            Self::FlipH => RAW_FLIP_H,
            Self::FlipV => RAW_FLIP_V,
            Self::Folder => RAW_FOLDER,
            Self::Globe => RAW_GLOBE,
            Self::AudioGeneric => RAW_AUDIO_GENERIC,
            Self::VideoGeneric => RAW_VIDEO_GENERIC,
            Self::ListAdd => RAW_LIST_ADD,
            Self::Multimedia => RAW_MULTIMEDIA,
            Self::ImageGeneric => RAW_IMAGE_GENERIC,
            Self::Iso => RAW_ISO,
            Self::PlaylistM3u => RAW_PLAYLIST_M3U,
            Self::Warning => RAW_WARNING,
            Self::Menu => RAW_MENU,
            Self::History => RAW_HISTORY,
            Self::Close => RAW_CLOSE,
            Self::Trash => RAW_TRASH,
            Self::Search => RAW_SEARCH,
            Self::Save => RAW_SAVE,
        }
    }

    pub fn tinted_markup(self, hex_color: &str) -> String {
        let raw = self.raw_svg();
        // Symbolic GNOME/GTK4 (Grappa) SVGs use `url("#gpa:foreground") rgb(0,0,0)`,
        // `url(#gpa:foreground) #000000`, `rgb(0,0,0)`, `foreground`, `#222222`,
        // `#2e3436`, `#000`/`#000000`, `currentColor`, or omit fill.
        let mut s = raw
            .replace("url(&quot;#gpa:foreground&quot;) rgb(0,0,0)", hex_color)
            .replace("url(\"#gpa:foreground\") rgb(0,0,0)", hex_color)
            .replace("url(#gpa:foreground) rgb(0,0,0)", hex_color)
            .replace("url(#gpa:foreground) #000000", hex_color)
            .replace("url(#gpa:foreground) #000", hex_color)
            .replace("rgb(0,0,0)", hex_color)
            .replace("rgb(0, 0, 0)", hex_color)
            .replace("fill=\"foreground\"", &format!("fill=\"{hex_color}\""))
            .replace("fill='foreground'", &format!("fill='{hex_color}'"))
            .replace("stroke=\"foreground\"", &format!("stroke=\"{hex_color}\""))
            .replace("stroke='foreground'", &format!("stroke='{hex_color}'"))
            .replace("#222222", hex_color)
            .replace("#222", hex_color)
            .replace("#2e3436", hex_color)
            .replace("#000000", hex_color)
            .replace("#000", hex_color)
            .replace("#f4f6fa", hex_color)
            .replace("currentColor", hex_color);
        if !s.contains("fill=") {
            s = s.replacen("<svg", &format!("<svg fill=\"{hex_color}\""), 1);
        }
        s
    }
}

pub fn icon(which: Icon, size_px: f32) -> Svg {
    svg(ImageSrc::svg_markup(&which.tinted_markup("#f4f6fa")))
        .w(px(size_px))
        .h(px(size_px))
}

pub fn icon_colored(which: Icon, size_px: f32, hex_color: &str) -> Svg {
    svg(ImageSrc::svg_markup(&which.tinted_markup(hex_color)))
        .w(px(size_px))
        .h(px(size_px))
}

pub fn app_logo(size_px: f32) -> Svg {
    svg(ImageSrc::svg_markup(APP_LOGO_SVG))
        .w(px(size_px))
        .h(px(size_px))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_ICONS: [Icon; 44] = [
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
        Icon::Menu,
        Icon::History,
        Icon::Close,
        Icon::Trash,
        Icon::Search,
        Icon::Save,
    ];

    #[test]
    fn all_svgs_encode_as_valid_data_uris_and_parse() {
        assert!(!ImageSrc::svg_markup(APP_LOGO_SVG).is_empty());
        nsh_core::svg::drawing(APP_LOGO_SVG).expect("parse app logo SVG");

        for ic in ALL_ICONS {
            let tinted = ic.tinted_markup("#f4f6fa");
            assert!(
                !tinted.contains("gpa:foreground") && !tinted.contains("rgb(0,0,0)"),
                "unreplaced dark foreground in {ic:?}"
            );
            assert!(!ImageSrc::svg_markup(&tinted).is_empty());
            nsh_core::svg::drawing(&tinted).unwrap_or_else(|e| panic!("parse {ic:?}: {e}"));
        }

        // Verify dark tinting works for light-pill icons (e.g. Watch History).
        let dark_history = Icon::History.tinted_markup("#0a0a0c");
        assert!(dark_history.contains("#0a0a0c"));
        assert!(!dark_history.contains("currentColor"));
    }
}
