//! Internationalization (i18n) and Localization (l10n) backed by Cine's GNU Gettext `.po` catalogs.
//!
//! All 26 upstream Cine translations are embedded from `cine-nsh/assets/po/` and parsed lazily on
//! first use with zero external dependencies, matching system locale preferences reported by NSH
//! (`locale_settings()` / `locale()`) as well as POSIX `LANGUAGE` / `LC_ALL` / `LC_MESSAGES` / `LANG`.

use std::{
    collections::HashMap,
    sync::OnceLock,
};

use nsh_core::platform::{Locale, LocaleSettings};

/// Embedded `(locale_code, po_source)` pairs copied from upstream Cine's `po/` directory.
const RAW_CATALOGS: &[(&str, &str)] = &[
    ("ar", include_str!("../assets/po/ar.po")),
    ("cs", include_str!("../assets/po/cs.po")),
    ("de", include_str!("../assets/po/de.po")),
    ("el", include_str!("../assets/po/el.po")),
    ("en_GB", include_str!("../assets/po/en_GB.po")),
    ("es", include_str!("../assets/po/es.po")),
    ("et", include_str!("../assets/po/et.po")),
    ("fa", include_str!("../assets/po/fa.po")),
    ("fi", include_str!("../assets/po/fi.po")),
    ("fr", include_str!("../assets/po/fr.po")),
    ("id", include_str!("../assets/po/id.po")),
    ("it", include_str!("../assets/po/it.po")),
    ("ko", include_str!("../assets/po/ko.po")),
    ("my", include_str!("../assets/po/my.po")),
    ("nl", include_str!("../assets/po/nl.po")),
    ("oc", include_str!("../assets/po/oc.po")),
    ("pt", include_str!("../assets/po/pt.po")),
    ("pt_BR", include_str!("../assets/po/pt_BR.po")),
    ("ru", include_str!("../assets/po/ru.po")),
    ("si", include_str!("../assets/po/si.po")),
    ("sv", include_str!("../assets/po/sv.po")),
    ("ta", include_str!("../assets/po/ta.po")),
    ("tr", include_str!("../assets/po/tr.po")),
    ("uk", include_str!("../assets/po/uk.po")),
    ("ur", include_str!("../assets/po/ur.po")),
    ("zh_CN", include_str!("../assets/po/zh_CN.po")),
];

/// Supplementary Simplified Chinese translations for UI strings unique to `cine-nsh`
/// (never overrides entries already defined in `assets/po/zh_CN.po`).
const EXTRA_ZH_CN: &[(&str, &str)] = &[
    ("About Cine NSH", "关于 Cine NSH"),
    ("Application ID", "应用包名"),
    ("Close", "关闭"),
    ("Custom", "自定义"),
    ("Playlist is empty", "播放列表为空"),
    ("Move Up", "上移"),
    ("Move Down", "下移"),
    ("Clear Search", "清除搜索"),
    ("Search playlist", "搜索播放列表"),
    ("Item Actions", "项目操作"),
    ("Select Aspect Ratio", "选择宽高比"),
    ("Select Crop", "选择裁剪比例"),
    ("Decrease Zoom", "缩小"),
    ("Increase Zoom", "放大"),
    ("Decrease Hue", "减少色调"),
    ("Increase Hue", "增加色调"),
    ("Drop files to play", "拖放文件即可播放"),
    ("Today", "今天"),
    ("Yesterday", "昨天"),
    ("No Watch History", "暂无观看记录"),
    ("Videos you play will appear here", "您播放过的视频将显示在此处"),
    ("Watch History Cleared", "观看记录已清除"),
    ("Playback & Window", "播放与窗口"),
    ("Session & History", "会话与记录"),
    ("Mouse Actions", "鼠标操作"),
    ("Mouse Click Actions", "鼠标点击操作"),
    ("Preferred Languages", "首选语言"),
    ("Language Preferences", "语言偏好"),
    ("Apply EBU R128 loudness normalization filter", "启用 EBU R128 响度标准化滤镜"),
    ("Configuration", "配置文件"),
    ("Open mpv.conf & input.conf directory", "打开 mpv.conf 与 input.conf 目录"),
    ("Display remaining time instead of total duration", "显示剩余时间而非总时长"),
    ("Use mpv loudnorm filter", "启用 mpv loudnorm 音量标准化滤镜"),
    ("Show preview when hovering seek bar", "悬停进度条时显示缩略图预览"),
    ("Subtitle Track Added", "已添加字幕轨道"),
    ("Screenshot Saved", "截图已保存"),
    ("Session Cleared", "会话已清除"),
    ("Playlist Saved", "播放列表已保存"),
    ("Save failed", "保存失败"),
    ("Playback error", "播放错误"),
    ("Video Options Reset", "视频选项已重置"),
    ("Shuffle On", "随机播放已开启"),
    ("Shuffle Off", "随机播放已关闭"),
    ("Subtitles On", "字幕已显示"),
    ("Subtitles Hidden", "字幕已隐藏"),
    ("Off", "关闭"),
    ("No tracks available", "暂无可用轨道"),
    ("Add Subtitle Track…", "添加字幕轨道…"),
    ("Add Audio Track…", "添加音频轨道…"),
    ("Video Tracks", "视频轨道"),
    ("Audio Tracks", "音频轨道"),
    (
        "Enter a video stream URL (HTTP/HTTPS, HLS, YouTube via yt-dlp, or local path):",
        "输入视频流链接（HTTP/HTTPS、HLS、yt-dlp 支持的站点或本地路径）：",
    ),
    (
        "Clean, distraction-free video player powered by libmpv OpenGL rendering inside a native Rust NSH shell.",
        "基于 Rust NSH 原生外壳与 libmpv OpenGL 渲染的简洁无干扰视频播放器。",
    ),
    ("Rust + NSH (Native Shell) + libmpv", "Rust + NSH (Native Shell) + libmpv"),
    ("Seek ±5 Seconds", "快退 / 快进 5 秒"),
    ("Seek ±10 Seconds", "快退 / 快进 10 秒"),
    ("Previous / Next Frame", "上一帧 / 下一帧"),
    ("Previous / Next Chapter", "上一章节 / 下一章节"),
    ("Decrease / Increase Speed", "减慢 / 加快播放速度"),
    ("Previous / Next Playlist Item", "上一个 / 下一个播放列表项"),
    ("Volume Up / Down", "音量加 / 减"),
    ("Next / Previous Audio Track", "下一条 / 上一条音频轨道"),
    ("Decrease / Increase Audio Delay", "减少 / 增加音频延迟"),
    ("Next / Previous Subtitle Track", "下一条 / 上一条字幕轨道"),
    ("Decrease / Increase Subtitle Delay", "减少 / 增加字幕延迟"),
    ("Decrease / Increase Subtitle Scale", "减小 / 增大字幕"),
    ("Zoom In / Out", "放大 / 缩小"),
    ("Contrast - / +", "对比度 - / +"),
    ("Brightness - / +", "亮度 - / +"),
    ("Gamma - / +", "伽马值 - / +"),
    ("Saturation - / +", "饱和度 - / +"),
    ("Adjust Playback Speed", "调节播放速度"),
    ("Cycle Loop Mode", "切换循环模式"),
    ("Toggle A-B Loop", "设置/清除 A-B 循环"),
    ("Toggle Fullscreen", "切换全屏"),
    ("Video & Display", "视频与显示"),
    ("Cycle Audio Track", "切换音频轨道"),
    ("Cycle Subtitle Track", "切换字幕轨道"),
    ("Adjust Subtitle Delay", "调节字幕延迟"),
    ("Adjust Contrast", "调节对比度"),
    ("Adjust Brightness", "调节亮度"),
    ("Adjust Gamma", "调节伽马值"),
    ("Adjust Saturation", "调节饱和度"),
    ("Screenshot (With Subtitles)", "截图（含字幕）"),
    ("Screenshot (Video Only)", "截图（不含字幕）"),
    ("Open Playlist", "打开播放列表"),
    ("Save Current Session", "保存当前会话"),
    ("Open Preferences", "打开偏好设置"),
    ("Close Dialog / Exit Fullscreen", "关闭弹窗 / 退出全屏"),
    ("Decrease", "减少"),
    ("Increase", "增加"),
    ("Media Files", "媒体文件"),
    ("Audio Files", "音频文件"),
    ("M3U8 Playlist", "M3U8 播放列表"),
    ("Search shortcuts", "搜索快捷键"),
    ("No Chapters", "暂无章节"),
    ("Engine", "引擎"),
    ("License", "许可证"),
    ("Acknowledgements", "致谢"),
];

#[derive(Debug, Default)]
pub struct Catalog {
    lang: &'static str,
    singular: HashMap<String, String>,
    plural: HashMap<String, Vec<String>>,
}

impl Catalog {
    pub fn lang(&self) -> &'static str {
        self.lang
    }

    pub fn get(&self, msgid: &str) -> Option<&str> {
        self.singular
            .get(msgid)
            .map(String::as_str)
            .filter(|s| !s.is_empty())
    }

    pub fn get_plural(&self, singular_id: &str, n: usize) -> Option<&str> {
        let forms = self.plural.get(singular_id)?;
        if forms.is_empty() {
            return None;
        }
        let idx = plural_index(self.lang, n).min(forms.len() - 1);
        forms
            .get(idx)
            .map(String::as_str)
            .filter(|s| !s.is_empty())
    }
}

static CATALOGS: OnceLock<HashMap<&'static str, Catalog>> = OnceLock::new();
static EMPTY_EN: OnceLock<Catalog> = OnceLock::new();

fn all_catalogs() -> &'static HashMap<&'static str, Catalog> {
    CATALOGS.get_or_init(|| {
        let mut map = HashMap::with_capacity(RAW_CATALOGS.len());
        for &(code, src) in RAW_CATALOGS {
            let mut cat = parse_po(code, src);
            if code == "zh_CN" {
                for &(k, v) in EXTRA_ZH_CN {
                    cat.singular
                        .entry(k.to_owned())
                        .or_insert_with(|| v.to_owned());
                }
            }
            map.insert(code, cat);
        }
        map
    })
}

pub fn catalog(lang: &str) -> &'static Catalog {
    if lang == "en" {
        return EMPTY_EN.get_or_init(|| Catalog {
            lang: "en",
            singular: HashMap::new(),
            plural: HashMap::new(),
        });
    }
    all_catalogs().get(lang).unwrap_or_else(|| {
        EMPTY_EN.get_or_init(|| Catalog {
            lang: "en",
            singular: HashMap::new(),
            plural: HashMap::new(),
        })
    })
}

pub fn supported_locales() -> Vec<&'static str> {
    let mut list: Vec<&'static str> = RAW_CATALOGS.iter().map(|&(code, _)| code).collect();
    list.push("en");
    list.sort_unstable();
    list
}

/// Translates `msgid` for the resolved catalog code `lang` (falling back to `msgid`).
pub fn translate(lang: &str, msgid: &str) -> String {
    let cat = catalog(lang);
    if let Some(found) = cat.get(msgid) {
        return found.to_owned();
    }
    if msgid == "About Cine NSH"
        && let Some(about_base) = cat.get("About Cine")
    {
        return about_base.replace("Cine", crate::config::APP_NAME);
    }
    msgid.to_owned()
}

/// Translates a pluralized message for `lang`, falling back to `singular` / `plural`.
pub fn translate_n(lang: &str, singular: &str, plural: &str, n: usize) -> String {
    if let Some(t) = catalog(lang).get_plural(singular, n) {
        return t.to_owned();
    }
    if n == 1 {
        singular.to_owned()
    } else {
        plural.to_owned()
    }
}

/// Translates a pluralized template containing `{n}` (e.g. `"{n} item"` / `"{n} items"`).
pub fn format_count(lang: &str, singular: &str, plural: &str, n: usize) -> String {
    translate_n(lang, singular, plural, n).replace("{n}", &n.to_string())
}

/// Resolves the best matching Cine catalog from an ordered list of BCP-47 / POSIX tags.
pub fn resolve_lang_from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> &'static str {
    for raw in tags {
        let stripped = raw.split(['.', '@']).next().unwrap_or("").trim();
        if stripped.is_empty() {
            continue;
        }
        let lower = stripped.to_ascii_lowercase().replace('-', "_");
        if lower == "c" || lower == "posix" {
            return "en";
        }
        // Specific regional matches first
        if lower == "en_gb" {
            return "en_GB";
        }
        if lower == "pt_br" {
            return "pt_BR";
        }
        if lower == "zh_cn"
            || lower == "zh_sg"
            || lower.starts_with("zh_hans")
            || lower == "zh"
        {
            return "zh_CN";
        }
        if lower == "en" || lower.starts_with("en_") {
            return "en";
        }
        // Exact match in RAW_CATALOGS
        for &(code, _) in RAW_CATALOGS {
            if code.eq_ignore_ascii_case(&lower) {
                return code;
            }
        }
        // Base language match (e.g. `de_AT` -> `de`, `es_MX` -> `es`, `zh_TW` -> `zh_CN`)
        let base = lower.split('_').next().unwrap_or("");
        if base == "zh" {
            return "zh_CN";
        }
        for &(code, _) in RAW_CATALOGS {
            if code.eq_ignore_ascii_case(base) {
                return code;
            }
        }
    }
    "en"
}

/// Resolves the best matching catalog from NSH's reactive `LocaleSettings` and `Locale`.
pub fn resolve_lang_from_nsh(settings: LocaleSettings, loc: Locale) -> &'static str {
    let mut tags: Vec<&str> = settings
        .languages
        .as_slice()
        .iter()
        .map(Locale::as_str)
        .collect();
    let loc_str = loc.as_str();
    if !tags.contains(&loc_str) {
        tags.push(loc_str);
    }
    resolve_lang_from_tags(tags)
}

/// Resolves the system locale from POSIX environment variables (for background threads / CLI startup).
pub fn system_lang() -> &'static str {
    let mut tags: Vec<String> = Vec::new();
    if let Ok(language) = std::env::var("LANGUAGE") {
        for part in language.split(':') {
            if !part.trim().is_empty() {
                tags.push(part.trim().to_owned());
            }
        }
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var)
            && !val.trim().is_empty()
        {
            tags.push(val.trim().to_owned());
        }
    }
    let refs: Vec<&str> = tags.iter().map(String::as_str).collect();
    resolve_lang_from_tags(refs)
}

/// Convenience helper for background/native component messages using the process locale.
pub fn tr_sys(msgid: &str) -> String {
    translate(system_lang(), msgid)
}

/// Exact GNU Gettext `Plural-Forms` index selector for every bundled Cine catalog.
fn plural_index(lang: &str, n: usize) -> usize {
    match lang {
        // nplurals=1; plural=0;
        "id" | "ko" | "my" | "tr" | "zh_CN" => 0,
        // nplurals=2; plural=n > 1;
        "fa" | "fr" | "oc" | "pt_BR" | "si" => usize::from(n > 1),
        // nplurals=3; plural=(n==1) ? 0 : (n>=2 && n<=4) ? 1 : 2;
        "cs" => {
            if n == 1 {
                0
            } else if (2..=4).contains(&n) {
                1
            } else {
                2
            }
        }
        // nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);
        "ru" | "uk" => {
            let m10 = n % 10;
            let m100 = n % 100;
            if m10 == 1 && m100 != 11 {
                0
            } else if (2..=4).contains(&m10) && !(10..20).contains(&m100) {
                1
            } else {
                2
            }
        }
        // nplurals=6; Arabic CLDR plural rule
        "ar" => {
            let m100 = n % 100;
            if n == 0 {
                0
            } else if n == 1 {
                1
            } else if n == 2 {
                2
            } else if (3..=10).contains(&m100) {
                3
            } else if (11..=99).contains(&m100) {
                4
            } else {
                5
            }
        }
        // Standard nplurals=2; plural=n != 1;
        _ => usize::from(n != 1),
    }
}

#[derive(Default)]
struct EntryBuilder {
    fuzzy: bool,
    msgid: Option<String>,
    msgid_plural: Option<String>,
    msgstr: Option<String>,
    msgstr_plural: Vec<(usize, String)>,
}

enum ActiveField {
    None,
    MsgId,
    MsgIdPlural,
    MsgStr,
    MsgStrPlural(usize),
}

fn flush_entry(entry: &mut EntryBuilder, cat: &mut Catalog) {
    let fuzzy = entry.fuzzy;
    let msgid = entry.msgid.take();
    let msgid_plural = entry.msgid_plural.take();
    let msgstr = entry.msgstr.take();
    let mut msgstr_plural = std::mem::take(&mut entry.msgstr_plural);
    entry.fuzzy = false;

    if fuzzy {
        return;
    }
    let Some(id) = msgid else {
        return;
    };
    // Skip empty PO header entry
    if id.is_empty() {
        return;
    }

    if msgid_plural.is_some() && !msgstr_plural.is_empty() {
        msgstr_plural.sort_by_key(|(idx, _)| *idx);
        let max_idx = msgstr_plural.last().map(|(i, _)| *i).unwrap_or(0);
        let mut forms = vec![String::new(); max_idx + 1];
        for (idx, val) in msgstr_plural {
            if idx < forms.len() {
                forms[idx] = val;
            }
        }
        cat.plural.insert(id, forms);
    } else if let Some(val) = msgstr
        && !val.is_empty()
    {
        cat.singular.insert(id, val);
    }
}

fn parse_po(lang: &'static str, src: &str) -> Catalog {
    let mut cat = Catalog {
        lang,
        singular: HashMap::new(),
        plural: HashMap::new(),
    };
    let mut entry = EntryBuilder::default();
    let mut field = ActiveField::None;

    for raw_line in src.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            flush_entry(&mut entry, &mut cat);
            field = ActiveField::None;
            continue;
        }
        if let Some(flags) = line.strip_prefix("#,") {
            if flags.split(',').any(|f| f.trim() == "fuzzy") {
                entry.fuzzy = true;
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }

        if let Some(rest) = line.strip_prefix("msgid_plural ") {
            if let Some(s) = unquote_po(rest.trim()) {
                entry.msgid_plural = Some(s);
                field = ActiveField::MsgIdPlural;
            }
        } else if let Some(rest) = line.strip_prefix("msgid ") {
            if entry.msgid.is_some() {
                flush_entry(&mut entry, &mut cat);
            }
            if let Some(s) = unquote_po(rest.trim()) {
                entry.msgid = Some(s);
                field = ActiveField::MsgId;
            }
        } else if let Some(rest) = line.strip_prefix("msgstr[") {
            if let Some((idx_str, after)) = rest.split_once(']')
                && let Ok(idx) = idx_str.trim().parse::<usize>()
                && let Some(s) = unquote_po(after.trim())
            {
                entry.msgstr_plural.push((idx, s));
                field = ActiveField::MsgStrPlural(idx);
            }
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            if let Some(s) = unquote_po(rest.trim()) {
                entry.msgstr = Some(s);
                field = ActiveField::MsgStr;
            }
        } else if line.starts_with('"')
            && let Some(cont) = unquote_po(line)
        {
            match field {
                ActiveField::MsgId => {
                    if let Some(s) = entry.msgid.as_mut() {
                        s.push_str(&cont);
                    }
                }
                ActiveField::MsgIdPlural => {
                    if let Some(s) = entry.msgid_plural.as_mut() {
                        s.push_str(&cont);
                    }
                }
                ActiveField::MsgStr => {
                    if let Some(s) = entry.msgstr.as_mut() {
                        s.push_str(&cont);
                    }
                }
                ActiveField::MsgStrPlural(idx) => {
                    if let Some((_, s)) = entry
                        .msgstr_plural
                        .iter_mut()
                        .rev()
                        .find(|(i, _)| *i == idx)
                    {
                        s.push_str(&cont);
                    }
                }
                ActiveField::None => {}
            }
        }
    }

    flush_entry(&mut entry, &mut cat);
    cat
}

fn unquote_po(raw: &str) -> Option<String> {
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_26_po_catalogs_parse_and_translate() {
        assert_eq!(RAW_CATALOGS.len(), 26);
        for &(code, _) in RAW_CATALOGS {
            let cat = catalog(code);
            assert_eq!(cat.lang(), code);
            assert!(
                !cat.singular.is_empty(),
                "expected non-empty catalog for {code}"
            );
        }

        // Simplified Chinese (from upstream `zh_CN.po` + cine-nsh extras)
        assert_eq!(translate("zh_CN", "Open…"), "打开…");
        assert_eq!(translate("zh_CN", "Preferences"), "偏好设置");
        assert_eq!(translate("zh_CN", "Playlist"), "播放列表");
        assert_eq!(translate("zh_CN", "Aspect Ratio"), "宽高比");
        assert_eq!(translate("zh_CN", "Reset All"), "重置全部");
        assert_eq!(translate("zh_CN", "Close"), "关闭");
        assert_eq!(format_count("zh_CN", "{n} item", "{n} items", 3), "3 个项目");

        // German & English fallback
        assert_eq!(translate("de", "Preferences"), "Einstellungen");
        assert_eq!(translate("en", "Preferences"), "Preferences");
        assert_eq!(format_count("en", "{n} item", "{n} items", 1), "1 item");
        assert_eq!(format_count("en", "{n} item", "{n} items", 4), "4 items");

        // Slavic 3-form plurals (Russian)
        assert_ne!(
            format_count("ru", "{n} item", "{n} items", 1),
            format_count("ru", "{n} item", "{n} items", 2)
        );
        assert_ne!(
            format_count("ru", "{n} item", "{n} items", 2),
            format_count("ru", "{n} item", "{n} items", 5)
        );

        // Arabic 6-form plurals
        assert!(!format_count("ar", "{n} item", "{n} items", 0).is_empty());
        assert!(!format_count("ar", "{n} item", "{n} items", 2).is_empty());
        assert!(!format_count("ar", "{n} item", "{n} items", 5).is_empty());
    }

    #[test]
    fn locale_tag_resolution_handles_bcp47_and_posix() {
        assert_eq!(resolve_lang_from_tags(["zh-Hans-CN", "en-US"]), "zh_CN");
        assert_eq!(resolve_lang_from_tags(["zh_CN.UTF-8"]), "zh_CN");
        assert_eq!(resolve_lang_from_tags(["pt-BR"]), "pt_BR");
        assert_eq!(resolve_lang_from_tags(["en-GB"]), "en_GB");
        assert_eq!(resolve_lang_from_tags(["en-US", "zh-CN"]), "en");
        assert_eq!(resolve_lang_from_tags(["de-AT"]), "de");
        assert_eq!(resolve_lang_from_tags(["C"]), "en");
        assert_eq!(resolve_lang_from_tags(["fr_FR.UTF-8"]), "fr");
    }
}
