//! Persistent configuration, paths, watch history, session playlist, and GLSL shaders.
//!
//! File formats (`watch_history.jsonl`, `last-playlist.m3u8`, `mpv.conf`, `input.conf`)
//! remain compatible with the original Python/GTK Cine installation under `~/.config/cine/`.

use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};

pub const FLIP_H_SHADER: &str = include_str!("../assets/shaders/flip-h.glsl");
pub const FLIP_V_SHADER: &str = include_str!("../assets/shaders/flip-v.glsl");

pub const SUB_EXTS: &[&str] = &[
    "aqt", "ass", "dfxp", "idx", "jss", "lrc", "mks", "mpl", "pgs", "rt", "sbv", "scc", "smi",
    "srt", "ssa", "sub", "sup", "ttml", "txt", "vtt",
];

pub const VIDEO_EXTS: &[&str] = &[
    "mp4", "mkv", "webm", "mov", "avi", "m4v", "wmv", "flv", "ts", "m2ts", "mts", "ogv", "mpg",
    "mpeg", "vob", "3gp", "3g2", "rmvb", "asf", "divx", "f4v", "mxf", "iso",
];

pub const AUDIO_EXTS: &[&str] = &[
    "mp3", "flac", "ogg", "opus", "wav", "m4a", "aac", "wma", "alac", "aiff", "ape", "wv", "ac3",
    "dts", "mka", "weba",
];

pub const PLAYLIST_EXTS: &[&str] = &["m3u", "m3u8", "pls", "xspf"];

pub const IMAGE_EXTS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif", "avif", "jxl", "svg",
];

pub const ISO_EXTS: &[&str] = &["iso", "img"];

pub const ASPECT_LABELS: &[&str] = &[
    "Original", "16:9", "4:3", "1:1", "16:10", "2.00:1", "2.21:1", "2.35:1", "2.39:1", "5:4",
];

pub const ASPECT_RATIOS: &[Option<f64>] = &[
    None,
    Some(16.0 / 9.0),
    Some(4.0 / 3.0),
    Some(1.0),
    Some(16.0 / 10.0),
    Some(2.00),
    Some(2.21),
    Some(2.35),
    Some(2.39),
    Some(5.0 / 4.0),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LoopMode {
    #[default]
    Off,
    Playlist,
    File,
}

impl LoopMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Playlist,
            Self::Playlist => Self::File,
            Self::File => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Playlist => "Loop Playlist",
            Self::File => "Loop File",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PrimaryClickAction {
    PlayPause,
    FocusPlayPause,
    #[default]
    Bypass,
}

impl PrimaryClickAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::PlayPause => "Play/Pause",
            Self::FocusPlayPause => "Focus/Play/Pause",
            Self::Bypass => "Bypass",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::PlayPause => Self::FocusPlayPause,
            Self::FocusPlayPause => Self::Bypass,
            Self::Bypass => Self::PlayPause,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SecondaryClickAction {
    #[default]
    PlayPause,
    ContextMenu,
    Bypass,
}

impl SecondaryClickAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::PlayPause => "Play/Pause",
            Self::ContextMenu => "Context Menu",
            Self::Bypass => "Bypass",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::PlayPause => Self::ContextMenu,
            Self::ContextMenu => Self::Bypass,
            Self::Bypass => Self::PlayPause,
        }
    }
}

/// Application preferences mirroring `io.github.diegopvlk.Cine.gschema.xml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CineSettings {
    pub open_new_windows: bool,
    pub normalize_volume: bool,
    pub subtitle_font: String,
    pub subtitle_scale: f64,
    pub subtitle_languages: String,
    pub audio_languages: String,
    pub graphics_offload: bool,
    pub hwdec: bool,
    pub save_video_position: bool,
    pub subtitle_color: String,
    pub subtitle_bg: bool,
    pub subtitle_bg_color: String,
    pub volume: i32,
    pub show_remaining: bool,
    pub thumbnail_preview: bool,
    pub save_session: bool,
    pub is_maximized: bool,
    pub left_click: PrimaryClickAction,
    pub right_click: SecondaryClickAction,
    pub loop_state: LoopMode,
    pub auto_window_resize: bool,
}

impl Default for CineSettings {
    fn default() -> Self {
        Self {
            open_new_windows: true,
            normalize_volume: false,
            subtitle_font: "Adwaita Sans SemiBold".to_owned(),
            subtitle_scale: 1.0,
            subtitle_languages: String::new(),
            audio_languages: String::new(),
            graphics_offload: false,
            hwdec: true,
            save_video_position: false,
            subtitle_color: "#ebebeb".to_owned(),
            subtitle_bg: false,
            subtitle_bg_color: "#97000000".to_owned(),
            volume: 100,
            show_remaining: false,
            thumbnail_preview: false,
            save_session: false,
            is_maximized: false,
            left_click: PrimaryClickAction::Bypass,
            right_click: SecondaryClickAction::ContextMenu,
            loop_state: LoopMode::Off,
            auto_window_resize: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CinePaths {
    pub config_dir: PathBuf,
    pub settings_file: PathBuf,
    pub input_conf: PathBuf,
    pub mpv_conf: PathBuf,
    pub watch_history_jsonl: PathBuf,
    pub last_playlist_file: PathBuf,
    pub screenshot_dir: PathBuf,
    pub flip_h_shader: PathBuf,
    pub flip_v_shader: PathBuf,
}

impl CinePaths {
    pub fn resolve() -> Self {
        let base_config = dirs::config_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        let config_dir = base_config.join("cine");
        let playlist_dir = config_dir.join("last-playlist");
        let shaders_dir = config_dir.join("shaders");
        let screenshot_dir = dirs::picture_dir()
            .unwrap_or_else(|| config_dir.clone())
            .join("Cine Screenshots");

        let _ = fs::create_dir_all(&config_dir);
        let _ = fs::create_dir_all(&playlist_dir);
        let _ = fs::create_dir_all(&shaders_dir);

        let paths = Self {
            settings_file: config_dir.join("settings.json"),
            input_conf: config_dir.join("input.conf"),
            mpv_conf: config_dir.join("mpv.conf"),
            watch_history_jsonl: config_dir.join("watch_history.jsonl"),
            last_playlist_file: playlist_dir.join("last-playlist.m3u8"),
            screenshot_dir,
            flip_h_shader: shaders_dir.join("flip-h.glsl"),
            flip_v_shader: shaders_dir.join("flip-v.glsl"),
            config_dir,
        };

        for f in [
            &paths.input_conf,
            &paths.mpv_conf,
            &paths.watch_history_jsonl,
            &paths.last_playlist_file,
        ] {
            if !f.exists() {
                let _ = fs::OpenOptions::new().create(true).write(true).open(f);
            }
        }

        let _ = fs::write(&paths.flip_h_shader, FLIP_H_SHADER);
        let _ = fs::write(&paths.flip_v_shader, FLIP_V_SHADER);

        paths
    }
}

impl CineSettings {
    pub fn load(paths: &CinePaths) -> Self {
        match fs::read_to_string(&paths.settings_file) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, paths: &CinePaths) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&paths.settings_file, json);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WatchHistoryEntry {
    pub path: String,
    pub time: i64,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryDayGroup {
    pub day_key: String,
    pub display_date: String,
    pub entries: Vec<WatchHistoryEntry>,
}

/// Loads, deduplicates per calendar day (matching `src/history.py`), and groups watch history.
pub fn load_watch_history(path: &Path, lang: &str) -> Vec<HistoryDayGroup> {
    let Ok(file) = fs::File::open(path) else {
        return Vec::new();
    };
    let reader = BufReader::new(file);
    let mut order: Vec<(String, String)> = Vec::new();
    let mut dedup: HashMap<(String, String), WatchHistoryEntry> = HashMap::new();
    let today = Local::now().date_naive();

    for line in reader.lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<WatchHistoryEntry>(trimmed) else {
            continue;
        };
        let dt = Local
            .timestamp_opt(entry.time, 0)
            .single()
            .unwrap_or_else(Local::now);
        let day_key = dt.format("%Y-%m-%d").to_string();
        let key = (day_key, entry.path.clone());
        if dedup.contains_key(&key) {
            order.retain(|k| k != &key);
        }
        order.push(key.clone());
        dedup.insert(key, entry);
    }

    let mut groups: HashMap<String, (String, Vec<WatchHistoryEntry>)> = HashMap::new();
    for key in order.into_iter().rev() {
        if let Some(entry) = dedup.remove(&key) {
            let dt = Local
                .timestamp_opt(entry.time, 0)
                .single()
                .unwrap_or_else(Local::now);
            let date = dt.date_naive();
            let display_date = if date == today {
                crate::i18n::translate(lang, "Today")
            } else if today.signed_duration_since(date).num_days() == 1 {
                crate::i18n::translate(lang, "Yesterday")
            } else {
                dt.format("%Y-%m-%d").to_string()
            };
            groups
                .entry(key.0)
                .or_insert_with(|| (display_date, Vec::new()))
                .1
                .push(entry);
        }
    }

    let mut result: Vec<HistoryDayGroup> = groups
        .into_iter()
        .map(|(day_key, (display_date, entries))| HistoryDayGroup {
            day_key,
            display_date,
            entries,
        })
        .collect();
    result.sort_by(|a, b| b.day_key.cmp(&a.day_key));
    result
}

pub fn remove_watch_history_entry(path: &Path, target_path: &str, target_time: i64) -> bool {
    let Ok(content) = fs::read_to_string(path) else {
        return false;
    };
    let mut kept = Vec::new();
    for line in content.lines() {
        if let Ok(entry) = serde_json::from_str::<WatchHistoryEntry>(line)
            && entry.path == target_path
            && entry.time == target_time
        {
            continue;
        }
        kept.push(line);
    }
    let out = if kept.is_empty() {
        String::new()
    } else {
        format!("{}\n", kept.join("\n"))
    };
    fs::write(path, out).is_ok()
}

pub fn clear_watch_history(path: &Path) -> bool {
    fs::write(path, "").is_ok()
}

/// Writes an M3U8 playlist file compatible with `src/save_session.py` and `src/playlist.py`.
pub fn write_m3u8_playlist(dest: &Path, items: &[(String, Option<String>)]) -> std::io::Result<()> {
    let mut file = fs::File::create(dest)?;
    if items.is_empty() {
        return Ok(());
    }
    writeln!(file, "#EXTM3U")?;
    for (item_path, title) in items {
        let display = display_title_for_path(item_path, title.as_deref());
        writeln!(file, "#EXTINF:-1,{display}")?;
        writeln!(file, "{item_path}")?;
    }
    Ok(())
}

pub fn is_local_path(path: &str) -> bool {
    if let Some((scheme, _)) = path.split_once("://") {
        scheme.eq_ignore_ascii_case("file")
    } else {
        true
    }
}

pub fn strip_file_uri(input: &str) -> String {
    if let Some(rest) = input.strip_prefix("file://") {
        percent_decode(rest)
    } else {
        input.to_owned()
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex, 16)
        {
            out.push(val);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn is_subtitle_file(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| SUB_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext)))
}

pub fn is_audio_file(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| AUDIO_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext)))
}

pub fn is_media_file(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            VIDEO_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext))
                || AUDIO_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext))
                || PLAYLIST_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext))
        })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaylistItemKind {
    Directory { empty: bool },
    Video,
    Audio,
    Playlist,
    Image,
    Iso,
    Url,
    Missing,
    Multimedia,
}

/// Classifies a playlist item path into the icon category used by original Cine's `playlist.py`.
pub fn classify_playlist_item(path: &str) -> PlaylistItemKind {
    if !is_local_path(path) {
        return PlaylistItemKind::Url;
    }
    let clean = strip_file_uri(path);
    let p = Path::new(&clean);
    if p.is_dir() {
        let empty = fs::read_dir(p)
            .map(|mut rd| rd.next().is_none())
            .unwrap_or(false);
        return PlaylistItemKind::Directory { empty };
    }
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
    if ISO_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext)) {
        return PlaylistItemKind::Iso;
    }
    if PLAYLIST_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext)) {
        return PlaylistItemKind::Playlist;
    }
    if VIDEO_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext)) {
        return PlaylistItemKind::Video;
    }
    if AUDIO_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext)) {
        return PlaylistItemKind::Audio;
    }
    if IMAGE_EXTS.iter().any(|s| s.eq_ignore_ascii_case(ext)) {
        return PlaylistItemKind::Image;
    }
    if !p.exists() && clean.starts_with('/') {
        return PlaylistItemKind::Missing;
    }
    PlaylistItemKind::Multimedia
}

/// Returns the parent directory name (or full path fallback) shown as context for playlist entries.
pub fn parent_dir_label(path: &str) -> Option<String> {
    if !is_local_path(path) {
        return None;
    }
    let clean = strip_file_uri(path);
    let parent = Path::new(&clean).parent()?;
    parent
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            let s = parent.to_string_lossy();
            (!s.is_empty()).then(|| s.into_owned())
        })
}

pub fn display_title_for_path(path: &str, title: Option<&str>) -> String {
    if !is_local_path(path) {
        if let Some(t) = title.filter(|t| !t.trim().is_empty()) {
            return t.to_owned();
        }
        return path.to_owned();
    }
    if let Some(t) = title.filter(|t| !t.trim().is_empty()) {
        return t.to_owned();
    }
    let clean = strip_file_uri(path);
    let p = Path::new(&clean);
    if p.is_dir() {
        return p
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&clean)
            .to_owned();
    }
    p.file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&clean)
        .to_owned()
}

pub fn format_time(seconds: f64) -> String {
    if !seconds.is_finite() || seconds <= 0.0 {
        return "0:00".to_owned();
    }
    let total = seconds.floor() as u64;
    let d = total / 86_400;
    let h = (total % 86_400) / 3_600;
    let m = (total % 3_600) / 60;
    let s = total % 60;

    if d > 0 {
        format!("{d}:{h:02}:{m:02}:{s:02}")
    } else if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn resolve_lang_name(code: Option<&str>) -> Option<&'static str> {
    let raw = code?.trim();
    if raw.is_empty() {
        return None;
    }
    let base = raw.split(['-', '_']).next().unwrap_or(raw).to_ascii_lowercase();
    let name = match base.as_str() {
        "en" | "eng" => "English",
        "zh" | "zho" | "chi" => "Chinese",
        "ja" | "jpn" => "Japanese",
        "ko" | "kor" => "Korean",
        "es" | "spa" => "Spanish",
        "fr" | "fra" | "fre" => "French",
        "de" | "deu" | "ger" => "German",
        "pt" | "por" => "Portuguese",
        "ru" | "rus" => "Russian",
        "it" | "ita" => "Italian",
        "ar" | "ara" => "Arabic",
        "hi" | "hin" => "Hindi",
        "nl" | "nld" | "dut" => "Dutch",
        "pl" | "pol" => "Polish",
        "tr" | "tur" => "Turkish",
        "vi" | "vie" => "Vietnamese",
        "th" | "tha" => "Thai",
        "uk" | "ukr" => "Ukrainian",
        "sv" | "swe" => "Swedish",
        "cs" | "ces" | "cze" => "Czech",
        "id" | "ind" => "Indonesian",
        "und" => "Undetermined",
        _ => return None,
    };
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_time_matches_cine_spec() {
        assert_eq!(format_time(0.0), "0:00");
        assert_eq!(format_time(-5.0), "0:00");
        assert_eq!(format_time(65.0), "1:05");
        assert_eq!(format_time(3661.0), "1:01:01");
        assert_eq!(format_time(90061.0), "1:01:01:01");
    }

    #[test]
    fn subtitle_and_media_extension_detection() {
        assert!(is_subtitle_file("/movies/film.srt"));
        assert!(is_subtitle_file("/movies/film.ASS"));
        assert!(!is_subtitle_file("/movies/film.mkv"));
        assert!(is_media_file("/movies/film.mkv"));
        assert!(is_audio_file("/music/song.flac"));
        assert!(is_local_path("/movies/film.mkv"));
        assert!(!is_local_path("https://example.com/video.mp4"));
        assert_eq!(
            classify_playlist_item("https://example.com/video.mp4"),
            PlaylistItemKind::Url
        );
        assert_eq!(
            classify_playlist_item("/movies/film.mkv"),
            PlaylistItemKind::Video
        );
        assert_eq!(
            classify_playlist_item("/music/song.flac"),
            PlaylistItemKind::Audio
        );
        assert_eq!(
            classify_playlist_item("/lists/mix.m3u8"),
            PlaylistItemKind::Playlist
        );
        assert_eq!(
            classify_playlist_item("/pics/cover.png"),
            PlaylistItemKind::Image
        );
        assert_eq!(
            classify_playlist_item("/discs/bluray.iso"),
            PlaylistItemKind::Iso
        );
        assert_eq!(
            parent_dir_label("/home/user/Videos/clip.mp4").as_deref(),
            Some("Videos")
        );
    }
}
