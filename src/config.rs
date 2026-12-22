//! Persistent configuration, app identity, paths, watch history, session playlist, and GLSL shaders.
//!
//! File formats (`watch_history.jsonl`, `last-playlist.m3u8`, `mpv.conf`, `input.conf`)
//! remain compatible with existing configurations under `~/.config/cine/`.

use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};

pub const APP_NAME: &str = "Cine NSH";
pub const APP_ID: &str = "io.github.dongfengweixiao.cine_nsh";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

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

/// Application preferences for Cine NSH (`io.github.dongfengweixiao.cine_nsh`).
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
            right_click: SecondaryClickAction::PlayPause,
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
        let config_dir = std::env::var_os("CINE_CONFIG_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::config_dir()
                    .unwrap_or_else(|| PathBuf::from("/tmp"))
                    .join("cine")
            });
        Self::from_config_dir(config_dir)
    }

    pub fn from_config_dir(config_dir: PathBuf) -> Self {
        let playlist_dir = config_dir.join("last-playlist");
        let shaders_dir = config_dir.join("shaders");
        let screenshot_dir = if std::env::var_os("CINE_CONFIG_DIR").is_some() {
            config_dir.join("screenshots")
        } else {
            dirs::picture_dir()
                .unwrap_or_else(|| config_dir.clone())
                .join("Cine NSH Screenshots")
        };

        let _ = fs::create_dir_all(&config_dir);
        let _ = fs::create_dir_all(&playlist_dir);
        let _ = fs::create_dir_all(&shaders_dir);

        let legacy_playlist = config_dir.join("last-playlist.m3u8");
        let last_playlist_file = playlist_dir.join("last-playlist.m3u8");
        if legacy_playlist.exists() && !last_playlist_file.exists() {
            let _ = fs::rename(&legacy_playlist, &last_playlist_file);
        }

        let paths = Self {
            settings_file: config_dir.join("settings.json"),
            input_conf: config_dir.join("input.conf"),
            mpv_conf: config_dir.join("mpv.conf"),
            watch_history_jsonl: config_dir.join("watch_history.jsonl"),
            last_playlist_file,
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
                let _ = fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(false)
                    .open(f);
            }
        }

        let _ = atomic_write(&paths.flip_h_shader, FLIP_H_SHADER.as_bytes());
        let _ = atomic_write(&paths.flip_v_shader, FLIP_V_SHADER.as_bytes());

        paths
    }
}

/// Atomically writes `data` to `dest` via a sibling temporary file + `sync_all` + `rename`,
/// preventing partial or corrupted writes on crash or power loss.
pub fn atomic_write(dest: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let file_name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("tmp");
    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp_path = dest.with_file_name(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));

    let write_res = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp_path)?;
        f.write_all(data)?;
        f.sync_all()?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }

    if let Err(e) = fs::rename(&tmp_path, dest) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }
    Ok(())
}

impl CineSettings {
    pub fn load(paths: &CinePaths) -> Self {
        match fs::read_to_string(&paths.settings_file) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, paths: &CinePaths) {
        if let Ok(json) = serde_json::to_string_pretty(self)
            && let Err(e) = atomic_write(&paths.settings_file, json.as_bytes())
        {
            log::warn!("Failed to persist settings.json: {e}");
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

    let mut raw_count = 0usize;

    for line in reader.lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<WatchHistoryEntry>(trimmed) else {
            continue;
        };
        raw_count += 1;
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

    // Match original Cine (`history.py:164-170`): compact duplicate lines on disk.
    if raw_count > order.len() {
        let mut compacted = String::new();
        for key in &order {
            if let Some(entry) = dedup.get(key)
                && let Ok(serialized) = serde_json::to_string(entry)
            {
                compacted.push_str(&serialized);
                compacted.push('\n');
            }
        }
        let _ = atomic_write(path, compacted.as_bytes());
    }

    let mut groups: HashMap<String, (String, Vec<WatchHistoryEntry>)> = HashMap::new();
    for key in order.into_iter().rev() {
        if let Some(entry) = dedup.remove(&key) {
            let dt = Local
                .timestamp_opt(entry.time, 0)
                .single()
                .unwrap_or_else(Local::now);
            let display_date = format_history_date(&dt, lang);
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

/// Formats a history date group header matching locale conventions (`2026年12月08日` in zh_CN,
/// `%x`-style localized date in other locales).
pub fn format_history_date(dt: &chrono::DateTime<Local>, lang: &str) -> String {
    if lang == "zh_CN" {
        dt.format("%Y年%m月%d日").to_string()
    } else if lang == "en" {
        dt.format("%m/%d/%Y").to_string()
    } else if lang == "en_GB" || lang == "pt_BR" || lang == "pt" || lang == "es" || lang == "fr" {
        dt.format("%d/%m/%Y").to_string()
    } else if lang == "de" || lang == "ru" || lang == "uk" || lang == "cs" || lang == "fi" {
        dt.format("%d.%m.%Y").to_string()
    } else {
        dt.format("%Y-%m-%d").to_string()
    }
}

/// Compares current playlist filenames with the saved `last-playlist.m3u8` file
/// (matching `Cine/src/save_session.py:is_same_playlist`).
pub fn is_same_playlist(last_playlist_file: &Path, current_filenames: &[String]) -> bool {
    let Ok(content) = fs::read_to_string(last_playlist_file) else {
        return false;
    };
    let saved: Vec<&str> = content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if saved.len() != current_filenames.len() {
        return false;
    }
    saved
        .iter()
        .zip(current_filenames.iter())
        .all(|(a, b)| *a == b.as_str())
}

/// Normalizes user URL input identically to `Cine/src/window.py:_on_open_url`:
/// accepts any scheme (`http://`, `rtsp://`, etc.) or existing local file path,
/// and prepends `https://` for bare hostnames/paths.
pub fn normalize_url_input(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.contains("://") || Path::new(trimmed).exists() {
        return Some(trimmed.to_owned());
    }
    Some(format!("https://{trimmed}"))
}

/// Strips the file extension when mpv's `media-title` equals the bare `filename`
/// (matching `Cine/src/window.py:sync_title`).
pub fn format_window_title(media_title: &str, filename: &str) -> String {
    if !filename.is_empty() && media_title == filename {
        let p = Path::new(media_title);
        if let Some(stem) = p.file_stem().and_then(|s| s.to_str())
            && !stem.is_empty()
        {
            return stem.to_owned();
        }
    }
    media_title.to_owned()
}

/// Exact port of `Cine/src/window.py:set_win_size_and_present` + `Cine/src/utils.py:get_window_w_h`.
pub fn compute_window_size(
    mut width: f64,
    mut height: f64,
    monitor_w: f64,
    monitor_h: f64,
    scale_factor: f64,
) -> (i32, i32) {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        width = 1920.0;
        height = 1080.0;
    }

    // Scale up small videos (`window.py:1809-1821`)
    const SCALE_TIERS: &[(f64, f64)] = &[
        (144.0, 1.6666),
        (240.0, 1.50),
        (360.0, 1.3333),
        (480.0, 1.15),
    ];
    let min_side = width.min(height);
    for &(threshold, multiplier) in SCALE_TIERS {
        if min_side <= threshold {
            width *= multiplier;
            height *= multiplier;
            break;
        }
    }

    if monitor_w <= 0.0 || monitor_h <= 0.0 {
        // Fallback (`utils.py:_get_fallback_w_h`)
        let aspect = width / height;
        let (max_w, max_h) = (1120.0_f64, 630.0_f64);
        let (mut nw, mut nh) = if aspect < 1.0 {
            (max_w, (max_w / aspect).round())
        } else {
            ((max_w * aspect).round(), max_w)
        };
        if nw > max_w || nh > max_h {
            let s = (max_w / nw).min(max_h / nh);
            nw = (nw * s).round();
            nh = (nh * s).round();
        }
        return (nw.max(332.0) as i32, nh.max(187.0) as i32);
    }

    let hidpi_scale = scale_factor.max(1.0);
    let monitor_area = monitor_w * monitor_h;
    let logical_monitor_area = monitor_area * hidpi_scale * hidpi_scale;
    let occupy_area_factor = if logical_monitor_area <= (1280.0 * 1024.0) {
        0.8
    } else {
        0.4
    };

    let video_area = width * height;
    let size_scale = (monitor_area / video_area * occupy_area_factor).sqrt();
    let target_scale = 1.0_f64.min(size_scale);
    let mut new_w = width * target_scale;
    let mut new_h = height * target_scale;

    let max_w = (monitor_w - 96.0).max(332.0);
    if new_w > max_w {
        new_w = max_w;
        new_h = height * new_w / width;
    }

    let max_h = (monitor_h - 104.0 * hidpi_scale).max(187.0);
    if new_h > max_h {
        new_h = max_h;
        new_w = width * new_h / height;
    }

    let target_aspect = width / height;
    let mut final_w = new_w.round().max(332.0) as i32;
    let mut final_h = new_h.round().max(187.0) as i32;
    let tolerance = 0.00001;

    for _ in 0..20 {
        let current_aspect = f64::from(final_w) / f64::from(final_h);
        if (current_aspect - target_aspect).abs() <= tolerance {
            break;
        }
        if current_aspect < target_aspect {
            final_w += 1;
        } else {
            final_h += 1;
        }
    }

    (final_w, final_h)
}

/// Parses mpv `#AARRGGBB` or `#RRGGBB` color string into `(r, g, b, a)` in `0.0..=1.0`.
pub fn parse_mpv_hex_rgba(hex: &str) -> (f32, f32, f32, f32) {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 8
        && let (Ok(a), Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
            u8::from_str_radix(&clean[6..8], 16),
        )
    {
        return (
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            f32::from(a) / 255.0,
        );
    }
    if clean.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        )
    {
        return (
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            1.0,
        );
    }
    (0.92, 0.92, 0.92, 1.0)
}

/// Formats `(r, g, b, a)` floats in `0.0..=1.0` as mpv `#AARRGGBB`.
pub fn format_mpv_hex_rgba(r: f32, g: f32, b: f32, a: f32) -> String {
    let to_u8 = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}{:02x}", to_u8(a), to_u8(r), to_u8(g), to_u8(b))
}

/// Case- and basic-diacritic-insensitive search fold (matching `playlist.py:remove_diacritics`).
pub fn fold_search_text(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'Á' | 'À' | 'Â' | 'Ä' | 'Ã' | 'Å' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' | 'Ø' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ñ' | 'Ñ' => 'n',
            'ç' | 'Ç' => 'c',
            'ý' | 'ÿ' | 'Ý' => 'y',
            other => other,
        })
        .collect::<String>()
        .to_lowercase()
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
    atomic_write(path, out.as_bytes()).is_ok()
}

pub fn clear_watch_history(path: &Path) -> bool {
    atomic_write(path, b"").is_ok()
}

/// Writes an M3U8 playlist file compatible with `src/save_session.py` and `src/playlist.py`.
pub fn write_m3u8_playlist(dest: &Path, items: &[(String, Option<String>)]) -> std::io::Result<()> {
    let mut buf = String::new();
    if !items.is_empty() {
        buf.push_str("#EXTM3U\n");
        for (item_path, title) in items {
            let display = display_title_for_path(item_path, title.as_deref());
            buf.push_str(&format!("#EXTINF:-1,{display}\n{item_path}\n"));
        }
    }
    atomic_write(dest, buf.as_bytes())
}

pub fn is_local_path(path: &str) -> bool {
    if let Some((scheme, _)) = path.split_once("://") {
        return scheme.eq_ignore_ascii_case("file");
    }
    if let Some((prefix, _)) = path.split_once(':')
        && prefix.len() > 1
        && prefix.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    {
        return prefix.eq_ignore_ascii_case("file");
    }
    true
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

/// Resolves the canonical font name for libmpv using `fc-match --brief`,
/// mirroring `Cine/src/preferences.py:_on_font_selected`.
pub fn resolve_font_name_via_fc_match(family: &str, style: &str) -> Option<String> {
    let query = format!("{family}:style={style}");
    let out = std::process::Command::new("fc-match")
        .args(["--brief", &query])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut fontformat = "";
    let mut postscript = "";
    let mut fullname = "";
    for line in text.lines() {
        let trimmed = line.trim();
        let extract = |prefix: &str| -> Option<&str> {
            let rest = trimmed.strip_prefix(prefix)?;
            let start = rest.find('"')? + 1;
            let end = rest[start..].find('"')? + start;
            Some(&rest[start..end])
        };
        if let Some(v) = extract("fontformat:") {
            fontformat = v;
        } else if let Some(v) = extract("postscriptname:") {
            postscript = v;
        } else if let Some(v) = extract("fullname:") {
            fullname = v;
        }
    }
    if fontformat.eq_ignore_ascii_case("CFF") && !postscript.is_empty() {
        return Some(postscript.to_owned());
    }
    if !fullname.is_empty() {
        return Some(fullname.to_owned());
    }
    if !postscript.is_empty() {
        return Some(postscript.to_owned());
    }
    None
}

/// Formats remaining time using Unicode minus `−` (U+2212) matching `Cine/src/window.py:1129`.
pub fn format_remaining_time(remaining: f64) -> String {
    format!("\u{2212}{}", format_time(remaining.max(0.0)))
}

/// Formats a local file using its filename stem (ignoring stream metadata title)
/// and URLs using their metadata title if present, matching `playlist.py` and `history.py`.
pub fn display_title_for_entry(path: &str, title: Option<&str>) -> String {
    if !is_local_path(path) {
        if let Some(t) = title.filter(|t| !t.trim().is_empty()) {
            return t.to_owned();
        }
        return path.to_owned();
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

static ISO639_MAP: OnceLock<HashMap<String, String>> = OnceLock::new();

fn load_iso639_map() -> &'static HashMap<String, String> {
    ISO639_MAP.get_or_init(|| {
        let mut map = HashMap::new();
        if let Ok(raw) = fs::read_to_string("/usr/share/iso-codes/json/iso_639-2.json")
            && let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(entries) = json.get("639-2").and_then(|v| v.as_array())
        {
            for entry in entries {
                let Some(full_name) = entry.get("name").and_then(|v| v.as_str()) else {
                    continue;
                };
                let name = full_name.split(';').next().unwrap_or(full_name).trim();
                if name.is_empty() {
                    continue;
                }
                for key in ["alpha_2", "alpha_3", "bibliographic"] {
                    if let Some(code) = entry.get(key).and_then(|v| v.as_str()) {
                        map.insert(code.to_ascii_lowercase(), name.to_owned());
                    }
                }
            }
        }
        map
    })
}

pub fn resolve_lang_name(code: Option<&str>) -> Option<String> {
    let raw = code?.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("und") {
        return None;
    }
    let base = raw.split(['-', '_']).next().unwrap_or(raw).to_ascii_lowercase();
    if let Some(name) = load_iso639_map().get(&base) {
        return Some(name.clone());
    }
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
        "ms" | "msa" | "may" => "Malay",
        _ => return None,
    };
    Some(name.to_owned())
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

    #[test]
    fn window_resize_and_title_match_original_cine() {
        // 2.40:1 3840x1600 video on a 1920x1080 monitor scales down cleanly without black bars.
        let (w, h) = compute_window_size(3840.0, 1600.0, 1920.0, 1080.0, 1.0);
        assert!(w <= (1920.0 * 0.85) as i32 + 1);
        assert!(h <= (1080.0 * 0.85) as i32 + 1);
        assert!(((w as f64 / h as f64) - (3840.0 / 1600.0)).abs() < 0.02);

        // Strips file extension when media-title equals filename, preserves real metadata titles.
        assert_eq!(format_window_title("31.mkv", "31.mkv"), "31");
        assert_eq!(format_window_title("My Movie", "31.mkv"), "My Movie");
        assert_eq!(format_window_title("", ""), "");

        // URL normalization & playlist comparison.
        assert_eq!(
            normalize_url_input("  example.com/stream.m3u8 ").as_deref(),
            Some("https://example.com/stream.m3u8")
        );
        assert_eq!(
            normalize_url_input("rtsp://cam.local/live").as_deref(),
            Some("rtsp://cam.local/live")
        );
        assert!(normalize_url_input("   ").is_none());

        // Color hex conversion round-trip.
        let (r, g, b, a) = parse_mpv_hex_rgba("#80112233");
        assert_eq!(format_mpv_hex_rgba(r, g, b, a), "#80112233");

        // ISO 639 language lookup treats "und" as None.
        assert!(resolve_lang_name(Some("und")).is_none());
        assert!(resolve_lang_name(Some("eng")).is_some());
    }

    #[test]
    fn atomic_write_creates_and_replaces_without_leaving_temp_files() {
        let dir = std::env::temp_dir().join(format!("cine-atomic-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let target = dir.join("settings.json");

        atomic_write(&target, br#"{"volume":80}"#).expect("initial atomic write");
        assert_eq!(fs::read_to_string(&target).unwrap(), r#"{"volume":80}"#);

        atomic_write(&target, br#"{"volume":100}"#).expect("overwrite atomic write");
        assert_eq!(fs::read_to_string(&target).unwrap(), r#"{"volume":100}"#);

        let entries: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert_eq!(entries.len(), 1, "no temporary files should remain");
        let _ = fs::remove_dir_all(&dir);
    }
}
