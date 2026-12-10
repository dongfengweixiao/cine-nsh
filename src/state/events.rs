//! Native event & libmpv property ingestion into [`CineState`].

use nsh_core::{JsonValue, prelude::*};
use serde_json::json;

use super::{
    ActiveModal, ActivePopover, ChapterInfo, CineState, EditionInfo, PlaylistItem, TrackInfo,
    models::{json_id_str, match_aspect_override, match_crop_string, parse_mpv_ab_time},
};
use crate::config::{
    APP_NAME, LoopMode, display_title_for_path, format_window_title, is_audio_file, is_local_path,
};

impl CineState {
    pub fn handle_mpv_event(&self, event: &NativeEvent) {
        match event.name.as_ref() {
            "native_menu_ready" => {
                let mounted = event
                    .data
                    .get("mounted")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                self.native_menu_mounted.set(mounted);
            }
            "toggle_main_menu" => {
                if self.active_modal.get_untracked() == ActiveModal::None
                    && !self.drag_hover.get_untracked()
                {
                    self.toggle_popover(ActivePopover::MainMenu);
                }
            }
            "chrome_hover" => {
                let hovered = event
                    .data
                    .get("hovered")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                self.osd_hovered.set(hovered);
                if hovered {
                    self.osd_visible.set(true);
                } else if !self.idle.get_untracked() {
                    self.bump_osd();
                }
            }
            "loading" => {
                let loading = event
                    .data
                    .get("loading")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                self.loading.set(loading);
            }
            "file_loaded" => {
                self.ab_loop_a.set(false);
                self.ab_loop_b.set(false);
                self.ab_loop_a_time.set(None);
                self.ab_loop_b_time.set(None);
                self.bump_osd();
                if self.settings.get_untracked().auto_window_resize {
                    self.send_mpv("auto_resize_window", json!({}));
                }
            }
            "color_picked" => {
                if let (Some(key), Some(color)) = (
                    event.data.get("key").and_then(|v| v.as_str()),
                    event.data.get("color").and_then(|v| v.as_str()),
                ) {
                    let color = color.to_owned();
                    self.update_settings(|s| match key {
                        "subtitle_color" => s.subtitle_color = color,
                        "subtitle_bg_color" => s.subtitle_bg_color = color,
                        _ => {}
                    });
                }
            }
            "font_picked" => {
                if let Some(font) = event.data.get("font").and_then(|v| v.as_str()) {
                    let font = font.to_owned();
                    self.update_settings(|s| s.subtitle_font = font);
                }
            }
            "toast" => {
                if let Some(msg) = event.data.get("message").and_then(|v| v.as_str()) {
                    self.show_toast(msg);
                }
            }
            "error" => {
                self.loading.set(false);
                if let Some(msg) = event.data.get("message").and_then(|v| v.as_str()) {
                    self.show_toast(msg);
                }
            }
            "flip_state" => {
                let h = event.data.get("h").and_then(|v| v.as_bool()).unwrap_or(false);
                let v = event.data.get("v").and_then(|v| v.as_bool()).unwrap_or(false);
                self.options.update(|o| {
                    o.flip_h = h;
                    o.flip_v = v;
                });
            }
            "prop" => {
                let Some(name) = event.data.get("name").and_then(|v| v.as_str()) else {
                    return;
                };
                let value = event.data.get("value").unwrap_or(&JsonValue::Null);
                self.apply_mpv_property(name, value);
            }
            _ => {}
        }
    }

    pub fn apply_mpv_property(&self, name: &str, value: &JsonValue) {
        match name {
            "idle-active" => {
                if let Some(idle) = value.as_bool() {
                    let prev_idle = self.idle.get_untracked();
                    self.idle.set(idle);
                    if idle {
                        self.osd_hovered.set(false);
                        self.osd_visible.set(true);
                        self.send_mpv("set_cursor_hidden", json!({ "hidden": false }));
                        self.loading.set(false);
                        self.buffering.set(false);
                        self.title.set(APP_NAME.to_owned());
                        self.time_pos.set(0.0);
                        self.duration.set(0.0);
                        self.tracks.set(Vec::new());
                        self.chapters.set(Vec::new());
                        self.editions.set(Vec::new());
                        self.ab_loop_a.set(false);
                        self.ab_loop_b.set(false);
                        self.ab_loop_a_time.set(None);
                        self.ab_loop_b_time.set(None);
                        self.seek_hover_ratio.set(None);
                        if self.active_modal.get_untracked() == ActiveModal::Playlist {
                            self.close_modal();
                        }
                    } else if prev_idle {
                        self.bump_osd();
                    }
                }
            }
            "pause" => {
                if let Some(p) = value.as_bool() {
                    self.paused.set(p);
                    if p && !self.idle.get_untracked() {
                        self.bump_osd();
                    }
                }
            }
            "eof-reached" => {
                if let Some(e) = value.as_bool() {
                    self.eof.set(e);
                }
            }
            "paused-for-cache" => {
                if let Some(b) = value.as_bool() {
                    self.buffering.set(b);
                }
            }
            "time-pos" => {
                if !self.seeking_drag.get_untracked()
                    && let Some(t) = value.as_f64()
                {
                    self.time_pos.set(t.max(0.0));
                }
            }
            "duration" => {
                if let Some(d) = value.as_f64() {
                    self.duration.set(d.max(0.0));
                }
            }
            "volume" => {
                if let Some(v) = value.as_f64() {
                    self.volume.set(v.clamp(0.0, 150.0));
                }
            }
            "mute" => {
                if let Some(m) = value.as_bool() {
                    self.muted.set(m);
                }
            }
            "speed" => {
                if let Some(s) = value.as_f64() {
                    self.speed.set(s);
                }
            }
            "media-title" => {
                if let Some(t) = value.as_str()
                    && !t.is_empty()
                {
                    let fname = self.filename.get_untracked();
                    self.title.set(format_window_title(t, &fname));
                }
            }
            "filename" => {
                if let Some(f) = value.as_str() {
                    self.filename.set(f.to_owned());
                    let cur_title = self.title.get_untracked();
                    if !f.is_empty() && (cur_title == APP_NAME || cur_title == f) {
                        self.title.set(format_window_title(f, f));
                    }
                }
            }
            "path" => {
                if let Some(p) = value.as_str() {
                    self.path.set(p.to_owned());
                    self.is_local_media.set(is_local_path(p));
                    if is_audio_file(p) {
                        self.is_audio_only.set(true);
                    }
                }
            }
            "video-params/w" => {
                if let Some(w) = value.as_i64() {
                    self.video_w.set(w);
                }
            }
            "video-params/h" => {
                if let Some(h) = value.as_i64() {
                    self.video_h.set(h);
                }
            }
            "video-params/rotate" => {
                if let Some(r) = value.as_i64() {
                    self.video_rotate.set(r);
                    if self.settings.get_untracked().auto_window_resize {
                        self.send_mpv("auto_resize_window", json!({ "rotate": r }));
                    }
                }
            }
            "video-out-params/dw" => {
                if let Some(dw) = value.as_i64() {
                    self.video_dwidth.set(dw);
                    let dh = self.video_dheight.get_untracked();
                    if dw > 0 && dh > 0 && self.settings.get_untracked().auto_window_resize {
                        self.send_mpv(
                            "auto_resize_window",
                            json!({ "w": dw, "h": dh, "rotate": self.video_rotate.get_untracked() }),
                        );
                    }
                }
            }
            "video-out-params/dh" => {
                if let Some(dh) = value.as_i64() {
                    self.video_dheight.set(dh);
                    let dw = self.video_dwidth.get_untracked();
                    if dw > 0 && dh > 0 && self.settings.get_untracked().auto_window_resize {
                        self.send_mpv(
                            "auto_resize_window",
                            json!({ "w": dw, "h": dh, "rotate": self.video_rotate.get_untracked() }),
                        );
                    }
                }
            }
            "playlist-pos" => {
                if let Some(pos) = value.as_i64() {
                    self.playlist_pos.set(pos);
                    self.playlist.update(|items| {
                        for item in items.iter_mut() {
                            item.playing = (item.index as i64) == pos;
                        }
                    });
                }
            }
            "playlist-count" => {
                if let Some(cnt) = value.as_i64() {
                    self.playlist_count.set(cnt);
                }
            }
            "playlist" => {
                if let Some(arr) = value.as_array() {
                    let items: Vec<PlaylistItem> = arr
                        .iter()
                        .enumerate()
                        .filter_map(|(i, item)| {
                            let filename = item.get("filename")?.as_str()?.to_owned();
                            let raw_title = item.get("title").and_then(|v| v.as_str());
                            let title = display_title_for_path(&filename, raw_title);
                            let playing = item
                                .get("current")
                                .or_else(|| item.get("playing"))
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            Some(PlaylistItem {
                                index: i,
                                filename,
                                title,
                                playing,
                            })
                        })
                        .collect();
                    self.playlist_count.set(items.len() as i64);
                    self.playlist.set(items);
                }
            }
            "track-list" => {
                if let Some(arr) = value.as_array() {
                    let parsed: Vec<TrackInfo> = arr
                        .iter()
                        .filter_map(|item| {
                            let id = item.get("id")?.as_i64()?;
                            let track_type = item.get("type")?.as_str()?.to_owned();
                            Some(TrackInfo {
                                id,
                                track_type,
                                title: item
                                    .get("title")
                                    .and_then(|v| v.as_str())
                                    .map(ToOwned::to_owned),
                                lang: item
                                    .get("lang")
                                    .and_then(|v| v.as_str())
                                    .map(ToOwned::to_owned),
                                codec: item
                                    .get("codec")
                                    .and_then(|v| v.as_str())
                                    .map(ToOwned::to_owned),
                                selected: item
                                    .get("selected")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                external: item
                                    .get("external")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                default_track: item
                                    .get("default")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                albumart: item
                                    .get("albumart")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                            })
                        })
                        .collect();
                    let has_non_albumart_video = parsed
                        .iter()
                        .any(|t| t.track_type == "video" && !t.albumart);
                    let has_audio = parsed.iter().any(|t| t.track_type == "audio");
                    self.is_audio_only
                        .set(has_audio && !has_non_albumart_video);
                    self.tracks.set(parsed);
                }
            }
            "chapter-list" => {
                if let Some(arr) = value.as_array() {
                    let chapter_word = self.t_now("Chapter");
                    let parsed: Vec<ChapterInfo> = arr
                        .iter()
                        .enumerate()
                        .map(|(i, item)| ChapterInfo {
                            index: i as i64,
                            title: item
                                .get("title")
                                .and_then(|v| v.as_str())
                                .filter(|s| !s.is_empty())
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| format!("{chapter_word} {}", i + 1)),
                            time: item.get("time").and_then(|v| v.as_f64()).unwrap_or(0.0),
                        })
                        .collect();
                    self.chapters.set(parsed);
                }
            }
            "chapter" => {
                if let Some(ch) = value.as_i64() {
                    self.current_chapter.set(ch);
                }
            }
            "edition-list" => {
                if let Some(arr) = value.as_array() {
                    let parsed: Vec<EditionInfo> = arr
                        .iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let id = item.get("id").and_then(|v| v.as_i64()).unwrap_or(i as i64);
                            let title = item
                                .get("title")
                                .and_then(|v| v.as_str())
                                .filter(|s| !s.is_empty())
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| format!("Edition {}", id + 1));
                            EditionInfo { id, title }
                        })
                        .collect();
                    self.editions.set(parsed);
                }
            }
            "current-edition" => {
                if let Some(ed) = value.as_i64() {
                    self.current_edition.set(ed);
                }
            }
            "vid" => self.selected_vid.set(json_id_str(value)),
            "aid" => self.selected_aid.set(json_id_str(value)),
            "sid" => self.selected_sid.set(json_id_str(value)),
            "secondary-sid" => self.selected_secondary_sid.set(json_id_str(value)),
            "sub-visibility" => {
                if let Some(v) = value.as_bool() {
                    self.sub_visible.set(v);
                }
            }
            "ab-loop-a" => {
                let ts = parse_mpv_ab_time(value);
                self.ab_loop_a.set(ts.is_some());
                self.ab_loop_a_time.set(ts);
            }
            "ab-loop-b" => {
                let ts = parse_mpv_ab_time(value);
                self.ab_loop_b.set(ts.is_some());
                self.ab_loop_b_time.set(ts);
            }
            "loop-file" => {
                let on = value.as_str() == Some("inf");
                self.loop_file_on.set(on);
                let mode = if self.loop_playlist_on.get_untracked() {
                    LoopMode::Playlist
                } else if on {
                    LoopMode::File
                } else {
                    LoopMode::Off
                };
                self.loop_mode.set(mode);
            }
            "loop-playlist" => {
                let on = value.as_str() == Some("inf");
                self.loop_playlist_on.set(on);
                let mode = if on {
                    LoopMode::Playlist
                } else if self.loop_file_on.get_untracked() {
                    LoopMode::File
                } else {
                    LoopMode::Off
                };
                self.loop_mode.set(mode);
            }
            "video-aspect-override" => {
                if let Some(val) = value.as_f64() {
                    let idx = match_aspect_override(val);
                    self.options.update(|o| o.aspect_idx = idx);
                }
            }
            "video-crop" => {
                if let Some(crop_str) = value.as_str() {
                    let (idx, custom) = match_crop_string(crop_str);
                    self.options.update(|o| {
                        o.crop_idx = idx;
                        o.custom_crop = custom;
                    });
                }
            }
            "video-rotate" => {
                if let Some(r) = value.as_i64() {
                    self.options.update(|o| o.rotate = r.rem_euclid(360));
                }
            }
            "video-zoom" => {
                if let Some(z) = value.as_f64() {
                    self.options.update(|o| o.zoom = z);
                }
            }
            "contrast" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.contrast = v);
                }
            }
            "brightness" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.brightness = v);
                }
            }
            "gamma" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.gamma = v);
                }
            }
            "saturation" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.saturation = v);
                }
            }
            "hue" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.hue = v);
                }
            }
            "sub-delay" => {
                if let Some(v) = value.as_f64() {
                    self.options.update(|o| o.sub_delay = v);
                }
            }
            "audio-delay" => {
                if let Some(v) = value.as_f64() {
                    self.options.update(|o| o.audio_delay = v);
                }
            }
            _ => {}
        }
    }
}
