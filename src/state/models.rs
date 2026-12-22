//! Reactive data models, UI modal/popover enums, and mpv property value matchers.

use nsh_core::JsonValue;

use crate::{
    config::{ASPECT_RATIOS, PlaylistItemKind, classify_playlist_item, resolve_lang_name},
    i18n,
};

#[derive(Debug, Clone, PartialEq)]
pub struct TrackInfo {
    pub id: i64,
    pub track_type: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub codec: Option<String>,
    pub selected: bool,
    pub external: bool,
    pub default_track: bool,
    pub albumart: bool,
}

impl TrackInfo {
    /// Formats track labels as `"{display_title} ‣ {lang}"` (omitting `und`), or `"{Track} {id}"`.
    pub fn display_label(&self, lang: &str) -> String {
        let title = self
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let raw_lang = self
            .lang
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("und"));

        let resolved = if title.is_none() {
            resolve_lang_name(raw_lang)
        } else {
            None
        };
        let display_title = title.map(ToOwned::to_owned).or(resolved);

        let mut parts = Vec::new();
        if let Some(dt) = display_title {
            parts.push(dt);
        }
        if let Some(code) = raw_lang {
            parts.push(code.to_owned());
        }
        if parts.is_empty() {
            format!("{} {}", i18n::translate(lang, "Track"), self.id)
        } else {
            parts.join(" ‣ ")
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EditionInfo {
    pub id: i64,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChapterInfo {
    pub index: i64,
    pub title: String,
    pub time: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItem {
    pub index: usize,
    pub filename: String,
    pub title: String,
    pub playing: bool,
    pub kind: PlaylistItemKind,
}

impl PlaylistItem {
    pub fn new(index: usize, filename: String, title: String, playing: bool) -> Self {
        let kind = classify_playlist_item(&filename);
        Self {
            index,
            filename,
            title,
            playing,
            kind,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePopover {
    None,
    OpenMenu,
    MainMenu,
    Volume,
    Subtitles,
    AudioTracks,
    VideoTracks,
    Chapters,
    Options,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    OpenUrl { append: bool },
    Playlist,
    History,
    Preferences,
    Shortcuts,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VideoOptions {
    pub aspect_idx: usize,
    pub crop_idx: usize,
    pub custom_crop: bool,
    pub rotate: i64,
    pub flip_h: bool,
    pub flip_v: bool,
    pub zoom: f64,
    pub contrast: i64,
    pub brightness: i64,
    pub gamma: i64,
    pub saturation: i64,
    pub hue: i64,
    pub sub_delay: f64,
    pub audio_delay: f64,
}

impl Default for VideoOptions {
    fn default() -> Self {
        Self {
            aspect_idx: 0,
            crop_idx: 0,
            custom_crop: false,
            rotate: 0,
            flip_h: false,
            flip_v: false,
            zoom: 0.0,
            contrast: 0,
            brightness: 0,
            gamma: 0,
            saturation: 0,
            hue: 0,
            sub_delay: 0.0,
            audio_delay: 0.0,
        }
    }
}

impl VideoOptions {
    pub fn has_any_modified(&self, speed: f64) -> bool {
        self.aspect_idx != 0
            || self.crop_idx != 0
            || self.custom_crop
            || self.rotate != 0
            || self.flip_h
            || self.flip_v
            || self.zoom.abs() > 0.001
            || self.contrast != 0
            || self.brightness != 0
            || self.gamma != 0
            || self.saturation != 0
            || self.hue != 0
            || self.sub_delay.abs() > 0.001
            || self.audio_delay.abs() > 0.001
            || (speed - 1.0).abs() > 0.001
    }
}

pub(super) fn parse_mpv_ab_time(v: &JsonValue) -> Option<f64> {
    match v {
        JsonValue::Number(n) => n.as_f64().filter(|x| x.is_finite() && *x >= 0.0),
        JsonValue::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() || trimmed == "no" {
                None
            } else {
                trimmed
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite() && *x >= 0.0)
            }
        }
        _ => None,
    }
}

pub(super) fn format_compact_speed(v: f64) -> String {
    let s = format!("{v:.2}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

pub(super) fn json_id_str(v: &JsonValue) -> String {
    match v {
        JsonValue::String(s) => s.clone(),
        JsonValue::Number(n) => n.to_string(),
        JsonValue::Bool(false) | JsonValue::Null => "no".to_owned(),
        JsonValue::Bool(true) => "auto".to_owned(),
        _ => "no".to_owned(),
    }
}

/// Maps mpv's `video-aspect-override` numeric value back into `ASPECT_RATIOS` index.
pub fn match_aspect_override(val: f64) -> usize {
    if !val.is_finite() || val <= 0.0 {
        return 0;
    }
    for (i, r) in ASPECT_RATIOS.iter().enumerate().skip(1) {
        if let Some(ratio) = r
            && (val - *ratio).abs() < 0.001
        {
            return i;
        }
    }
    0
}

/// Maps mpv's `video-crop` string (e.g. `"1900x958"` or `"1900x958+0+60"`) back into
/// `(preset_idx, is_custom_nonempty_crop)`.
pub fn match_crop_string(crop_str: &str) -> (usize, bool) {
    let trimmed = crop_str.trim();
    if trimmed.is_empty() {
        return (0, false);
    }
    let Some((w_part, rest)) = trimmed.split_once('x') else {
        return (0, true);
    };
    let h_part = rest.split(['+', '-']).next().unwrap_or(rest);
    let (Ok(w), Ok(h)) = (w_part.parse::<f64>(), h_part.parse::<f64>()) else {
        return (0, true);
    };
    if w <= 0.0 || h <= 0.0 {
        return (0, true);
    }
    let current_ratio = w / h;
    for (i, r) in ASPECT_RATIOS.iter().enumerate().skip(1) {
        if let Some(ratio) = r
            && (current_ratio - *ratio).abs() < 0.01
        {
            return (i, false);
        }
    }
    (0, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_and_crop_matching_aligns_with_cine_options() {
        assert_eq!(match_aspect_override(-1.0), 0);
        assert_eq!(match_aspect_override(16.0 / 9.0), 1);
        assert_eq!(match_aspect_override(4.0 / 3.0), 2);
        assert_eq!(match_aspect_override(2.35), 7);

        assert_eq!(match_crop_string(""), (0, false));
        assert_eq!(match_crop_string("1920x1080"), (1, false));
        assert_eq!(match_crop_string("1920x817+0+131"), (7, false));
        assert_eq!(match_crop_string("1200x700"), (0, true));
    }

    #[test]
    fn track_display_label_matches_cine_format() {
        let t1 = TrackInfo {
            id: 1,
            track_type: "sub".to_owned(),
            title: Some("Simplified Chinese".to_owned()),
            lang: Some("zh-Hans".to_owned()),
            codec: None,
            selected: true,
            external: false,
            default_track: false,
            albumart: false,
        };
        assert_eq!(t1.display_label("Track"), "Simplified Chinese ‣ zh-Hans");

        let t2 = TrackInfo {
            id: 2,
            track_type: "audio".to_owned(),
            title: None,
            lang: Some("und".to_owned()),
            codec: None,
            selected: false,
            external: false,
            default_track: false,
            albumart: false,
        };
        assert_eq!(t2.display_label("Track"), "Track 2");
    }
}
