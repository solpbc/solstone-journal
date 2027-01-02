// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded on-demand preview extraction (`GET /app/transcripts/api/browser/window/{day}`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path as RoutePath, Query, State};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{ENGLISH, response_locale, text},
};
use solstone_core_format::audio_archive::{
    AUDIO_ARCHIVE_PLACEMENT_FILENAME, AudioArchivePlacement,
};
use solstone_core_format::calendar::{OwnerAddresses, parse_calendar_note, render_calendar_note};
use solstone_core_format::content::granola::{
    HEADER_KEY as GRANOLA_HEADER_KEY, STREAM_PREFIX as GRANOLA_STREAM_PREFIX,
};
use solstone_core_format::content::screen_text::{parse_heading_offset, screen_text_clock};
use solstone_core_format::content::{Family, produce_chunks_for_locale};
use solstone_core_format::reaction_display;
use solstone_core_journal_io::durability::SET_ASIDE_MARKER;
use solstone_core_location::DayBeside;

use crate::browser::day::{build_or_get_day_overview_for_memories, shows_in_hour};
use crate::browser::{
    BrowserSegment, MAX_PREVIEW_LINE_CHARS, MAX_PREVIEW_READ_BYTES, VisualRef, format_hhmmss,
    invalid_request_value, is_library_photos_stream, overlaps_interval, parse_bool_flag,
    valid_browser_stream, valid_calendar_day, valid_clock_key,
};
use crate::day::invalid_day;
use crate::{AppState, TranscriptError};

const MAX_LIMIT: usize = 60;
const DEFAULT_LIMIT: usize = 40;
const MAX_PICKS: usize = 24;

#[derive(Debug, Deserialize)]
pub(crate) struct WindowQuery {
    mode: Option<String>,
    picks: Option<String>,
    from_min: Option<String>,
    to_min: Option<String>,
    stream: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
    max_lines: Option<String>,
    include_location: Option<String>,
    skip_visual_hours: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum WindowMode {
    Window { from_min: u32, to_min: u32 },
    Picks(Vec<(String, String)>),
    Hours { skip_visual_hours: bool },
    DateOnly,
}

impl WindowMode {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Window { .. } => "window",
            Self::Picks(_) => "picks",
            Self::Hours { .. } => "hours",
            Self::DateOnly => "date_only",
        }
    }
}

struct ParsedWindowQuery {
    mode: WindowMode,
    stream: Option<String>,
    limit: usize,
    offset: usize,
    max_lines: usize,
    include_location: bool,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct PreviewLine {
    pub(crate) text: String,
    pub(crate) provenance: &'static str,
    pub(crate) modality: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) offset_sec: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) clock: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tab: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct WindowItem {
    pub(crate) stream: String,
    pub(crate) key: String,
    pub(crate) stream_layout: &'static str,
    pub(crate) timing: &'static str,
    pub(crate) start_sec: Option<u32>,
    pub(crate) end_sec: Option<u32>,
    pub(crate) hour: Option<u8>,
    pub(crate) preview_state: &'static str,
    pub(crate) partial: bool,
    pub(crate) damaged: bool,
    pub(crate) lines: Vec<PreviewLine>,
    pub(crate) visual: Option<VisualRef>,
}

/// Wire response for `GET /app/transcripts/api/browser/window/{day}`.
/// Pagination keys (`returned`, `total`, `has_more`, `next_cursor`) intentionally
/// precede `items` in declaration order so clients can inspect bounds first.
#[derive(Serialize)]
struct WindowResponse {
    day: String,
    revision: String,
    mode: &'static str,
    from_min: Option<u32>,
    to_min: Option<u32>,
    stream: Option<String>,
    returned: usize,
    total: usize,
    has_more: bool,
    next_cursor: Option<String>,
    items: Vec<WindowItem>,
}

pub(crate) struct ExtractedPreview {
    pub(crate) preview_state: &'static str,
    pub(crate) partial: bool,
    pub(crate) damaged: bool,
    pub(crate) lines: Vec<PreviewLine>,
}

pub(crate) async fn window(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
    query: Result<Query<WindowQuery>, QueryRejection>,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_calendar_day(&day) {
        return invalid_day(locale);
    }
    let Query(raw_query) = match query {
        Ok(q) => q,
        Err(err) => return invalid_request_value(locale, err.body_text()),
    };
    let parsed = match parse_window_query(&raw_query) {
        Ok(p) => p,
        Err(detail) => return invalid_request_value(locale, detail),
    };
    let now = state.clock.now();
    let journal_root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsBrowserWindow,
        move || match build_window_response(locale, &journal_root, &day, now, parsed) {
            Ok(resp) => Json(resp).into_response(),
            Err(error) => error.response(locale),
        },
    )
    .await
}

fn parse_window_query(raw: &WindowQuery) -> Result<ParsedWindowQuery, String> {
    let mode_str = raw.mode.as_deref().unwrap_or("window");
    let limit = match raw.limit.as_deref() {
        None => DEFAULT_LIMIT,
        Some(v) => {
            let n = v
                .parse::<usize>()
                .map_err(|_| "limit must be an integer between 1 and 60".to_owned())?;
            if n == 0 || n > MAX_LIMIT {
                return Err("limit must be between 1 and 60".to_owned());
            }
            n
        }
    };
    let max_lines = match raw.max_lines.as_deref() {
        None => 3,
        Some(v) => {
            let n = v
                .parse::<usize>()
                .map_err(|_| "max_lines must be an integer between 1 and 3".to_owned())?;
            if !(1..=3).contains(&n) {
                return Err("max_lines must be between 1 and 3".to_owned());
            }
            n
        }
    };
    let offset = match raw.cursor.as_deref() {
        None | Some("") => 0,
        Some(cur) => cur
            .strip_prefix("o:")
            .and_then(|rest| rest.parse::<usize>().ok())
            .ok_or_else(|| "invalid cursor".to_owned())?,
    };
    let include_location =
        parse_bool_flag(raw.include_location.as_deref(), true).map_err(|e| e.to_owned())?;
    let skip_visual_hours =
        parse_bool_flag(raw.skip_visual_hours.as_deref(), false).map_err(|e| e.to_owned())?;
    let stream = match raw.stream.as_deref() {
        None | Some("") => None,
        Some(s) => {
            if !valid_browser_stream(s) {
                return Err("invalid stream filter".to_owned());
            }
            Some(s.to_owned())
        }
    };

    let mode = match mode_str {
        "window" => {
            let from_min = match raw.from_min.as_deref() {
                None => 0,
                Some(v) => v
                    .parse::<u32>()
                    .map_err(|_| "from_min must be an integer 0..=1439".to_owned())?,
            };
            let to_min = match raw.to_min.as_deref() {
                None => 1440,
                Some(v) => v
                    .parse::<u32>()
                    .map_err(|_| "to_min must be an integer 1..=1440".to_owned())?,
            };
            if from_min > 1439 || to_min == 0 || to_min > 1440 || to_min <= from_min {
                return Err("invalid from_min/to_min interval".to_owned());
            }
            WindowMode::Window { from_min, to_min }
        }
        "picks" => {
            let picks_raw = raw
                .picks
                .as_deref()
                .ok_or_else(|| "picks is required when mode=picks".to_owned())?;
            let pairs: Vec<(String, String)> = serde_json::from_str(picks_raw)
                .map_err(|_| "picks must be a JSON array of [stream, key] pairs".to_owned())?;
            if pairs.is_empty() || pairs.len() > MAX_PICKS {
                return Err(format!("picks must contain 1..={MAX_PICKS} pairs"));
            }
            let mut deduped = Vec::with_capacity(pairs.len());
            let mut seen = BTreeSet::<(String, String)>::new();
            for (s, k) in pairs {
                if !valid_browser_stream(&s) || !valid_clock_key(&k) {
                    return Err("picks contains invalid stream or segment key".to_owned());
                }
                if seen.insert((s.clone(), k.clone())) {
                    deduped.push((s, k));
                }
            }
            WindowMode::Picks(deduped)
        }
        "hours" => WindowMode::Hours { skip_visual_hours },
        "date_only" => WindowMode::DateOnly,
        _ => return Err("mode must be one of window, picks, hours, date_only".to_owned()),
    };

    Ok(ParsedWindowQuery {
        mode,
        stream,
        limit,
        offset,
        max_lines,
        include_location,
    })
}

fn build_window_response(
    locale: &str,
    journal_root: &Path,
    day: &str,
    now: Timestamp,
    query: ParsedWindowQuery,
) -> Result<WindowResponse, TranscriptError> {
    let overview = build_or_get_day_overview_for_memories(journal_root, day, now)?;
    let owner_tz = solstone_core_journal_config::owner_zone(journal_root);
    let day_date = solstone_core_time::parse_day(day)
        .ok_or_else(|| TranscriptError::display(format!("invalid day {day}")))?;
    let mut lazy_beside: Option<DayBeside> = None;

    match &query.mode {
        WindowMode::Picks(pairs) => {
            let index: BTreeMap<(&str, &str), &BrowserSegment> = overview
                .segments
                .iter()
                .map(|seg| ((seg.stream.as_str(), seg.key.as_str()), seg))
                .collect();
            let mut items = Vec::with_capacity(pairs.len());
            for (s, k) in pairs {
                let Some(&seg) = index.get(&(s.as_str(), k.as_str())) else {
                    continue;
                };
                if !query.include_location && seg.location_only {
                    continue;
                }
                items.push(build_window_item(
                    locale,
                    journal_root,
                    day,
                    day_date,
                    &owner_tz,
                    now,
                    seg,
                    query.max_lines,
                    &mut lazy_beside,
                ));
            }
            let total = items.len();
            Ok(WindowResponse {
                day: day.to_owned(),
                revision: overview.revision.clone(),
                mode: query.mode.as_str(),
                from_min: None,
                to_min: None,
                stream: None,
                returned: total,
                total,
                has_more: false,
                next_cursor: None,
                items,
            })
        }
        WindowMode::Window { from_min, to_min } => {
            let from_sec = from_min * 60;
            let to_sec = to_min * 60;
            let matching: Vec<&BrowserSegment> = overview
                .segments
                .iter()
                .filter(|seg| {
                    if !query.include_location && seg.location_only {
                        return false;
                    }
                    if let Some(ref sf) = query.stream
                        && seg.stream != *sf
                    {
                        return false;
                    }
                    let (Some(s), Some(e)) = (seg.start_sec, seg.end_sec) else {
                        return false;
                    };
                    overlaps_interval(s, e, from_sec, to_sec)
                })
                .collect();
            let total = matching.len();
            let page_end = query.offset.saturating_add(query.limit).min(total);
            let slice = if query.offset < total {
                &matching[query.offset..page_end]
            } else {
                &[]
            };
            let items: Vec<WindowItem> = slice
                .iter()
                .map(|seg| {
                    build_window_item(
                        locale,
                        journal_root,
                        day,
                        day_date,
                        &owner_tz,
                        now,
                        seg,
                        query.max_lines,
                        &mut lazy_beside,
                    )
                })
                .collect();
            let has_more = page_end < total;
            let next_cursor = has_more.then(|| format!("o:{page_end}"));
            Ok(WindowResponse {
                day: day.to_owned(),
                revision: overview.revision.clone(),
                mode: query.mode.as_str(),
                from_min: Some(*from_min),
                to_min: Some(*to_min),
                stream: query.stream,
                returned: items.len(),
                total,
                has_more,
                next_cursor,
                items,
            })
        }
        WindowMode::DateOnly => {
            let matching: Vec<&BrowserSegment> = overview
                .segments
                .iter()
                .filter(|seg| {
                    seg.timing == "date_only"
                        && query.stream.as_deref().is_none_or(|sf| seg.stream == sf)
                })
                .collect();
            let total = matching.len();
            let page_end = query.offset.saturating_add(query.limit).min(total);
            let slice = if query.offset < total {
                &matching[query.offset..page_end]
            } else {
                &[]
            };
            let items: Vec<WindowItem> = slice
                .iter()
                .map(|seg| {
                    build_window_item(
                        locale,
                        journal_root,
                        day,
                        day_date,
                        &owner_tz,
                        now,
                        seg,
                        query.max_lines,
                        &mut lazy_beside,
                    )
                })
                .collect();
            let has_more = page_end < total;
            let next_cursor = has_more.then(|| format!("o:{page_end}"));
            Ok(WindowResponse {
                day: day.to_owned(),
                revision: overview.revision.clone(),
                mode: query.mode.as_str(),
                from_min: None,
                to_min: None,
                stream: query.stream,
                returned: items.len(),
                total,
                has_more,
                next_cursor,
                items,
            })
        }
        WindowMode::Hours { skip_visual_hours } => {
            let mut items = Vec::new();
            for hour in 0u8..24 {
                if *skip_visual_hours
                    && query.stream.is_none()
                    && overview
                        .hours
                        .get(usize::from(hour))
                        .is_some_and(|h| h.first_visual.is_some())
                {
                    continue;
                }
                let from_sec = u32::from(hour) * 3_600;
                let candidates: Vec<&BrowserSegment> = overview
                    .segments
                    .iter()
                    .filter(|seg| {
                        if !query.include_location && seg.location_only {
                            return false;
                        }
                        if let Some(ref sf) = query.stream
                            && seg.stream != *sf
                        {
                            return false;
                        }
                        let (Some(s), Some(e)) = (seg.start_sec, seg.end_sec) else {
                            return false;
                        };
                        shows_in_hour(s, e, from_sec)
                    })
                    .collect();
                if candidates.is_empty() {
                    continue;
                }
                if *skip_visual_hours && candidates.iter().any(|seg| seg.visual.is_some()) {
                    continue;
                }
                // Pick the first chronological segment with readable lines (checking at most 8
                // entries per hour to keep bounded work); if none have lines, emit the first.
                let mut fallback: Option<WindowItem> = None;
                let mut chosen: Option<WindowItem> = None;
                for seg in candidates.iter().take(8) {
                    let mut item = build_window_item(
                        locale,
                        journal_root,
                        day,
                        day_date,
                        &owner_tz,
                        now,
                        seg,
                        query.max_lines,
                        &mut lazy_beside,
                    );
                    item.hour = Some(hour);
                    if !item.lines.is_empty() {
                        chosen = Some(item);
                        break;
                    }
                    if fallback.is_none() {
                        fallback = Some(item);
                    }
                }
                if let Some(item) = chosen.or(fallback) {
                    items.push(item);
                }
            }
            let total = items.len();
            Ok(WindowResponse {
                day: day.to_owned(),
                revision: overview.revision.clone(),
                mode: query.mode.as_str(),
                from_min: None,
                to_min: None,
                stream: query.stream,
                returned: total,
                total,
                has_more: false,
                next_cursor: None,
                items,
            })
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_window_item(
    locale: &str,
    journal_root: &Path,
    day: &str,
    day_date: Date,
    owner_tz: &TimeZone,
    now: Timestamp,
    seg: &BrowserSegment,
    max_lines: usize,
    lazy_beside: &mut Option<DayBeside>,
) -> WindowItem {
    let extracted = extract_segment_preview(
        locale,
        journal_root,
        day,
        day_date,
        owner_tz,
        now,
        seg,
        max_lines,
        lazy_beside,
    );
    WindowItem {
        stream: seg.stream.clone(),
        key: seg.key.clone(),
        stream_layout: seg.stream_layout,
        timing: seg.timing,
        start_sec: seg.start_sec,
        end_sec: seg.end_sec,
        hour: seg.start_sec.map(|s| (s / 3_600).min(23) as u8),
        preview_state: extracted.preview_state,
        partial: extracted.partial,
        damaged: extracted.damaged,
        lines: extracted.lines,
        visual: seg.visual.clone(),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn extract_segment_preview(
    locale: &str,
    journal_root: &Path,
    day: &str,
    day_date: Date,
    owner_tz: &TimeZone,
    now: Timestamp,
    seg: &BrowserSegment,
    max_lines: usize,
    lazy_beside: &mut Option<DayBeside>,
) -> ExtractedPreview {
    let dir = crate::segment_media::physical_segment_dir(journal_root, day, &seg.stream, &seg.key);

    // A missing summary never authorizes falling back to other text or rows.
    if crate::segment::transactions::is_source(&seg.stream) {
        let prefix =
            crate::segment::transactions::live_dir(journal_root, day, &seg.stream, &seg.key)
                .filter(|dir| {
                    seg.data_state
                        .get("transaction")
                        .is_some_and(|state| state == "analyzed")
                        && Some(crate::segment::transactions::timing(dir)) == seg.transaction_timing
                })
                .and_then(|dir| crate::segment::transactions::summary(&dir))
                .and_then(|path| read_bounded_prefix(&path));
        let mut lines = Vec::new();
        let mut partial = false;
        if let Some(prefix) = prefix.filter(|p| !p.invalid_utf8_in_body) {
            let text = clean_line(&prefix.text);
            if !text.is_empty() {
                partial = prefix.truncated || text.chars().count() > MAX_PREVIEW_LINE_CHARS;
                lines.push(PreviewLine {
                    text: truncate_chars(&text, MAX_PREVIEW_LINE_CHARS),
                    provenance: "described",
                    modality: "transaction".into(),
                    offset_sec: None,
                    clock: None,
                    tab: None,
                });
            }
        }
        return ExtractedPreview {
            preview_state: finalize_preview_state(
                seg,
                &lines,
                lines.is_empty()
                    && seg
                        .data_state
                        .get("transaction")
                        .is_some_and(|s| s == "analyzed"),
            ),
            partial,
            damaged: false,
            lines,
        };
    }
    // Location-only segments: instantiate DayBeside lazily only when reached.
    if seg.location_only {
        let beside =
            lazy_beside.get_or_insert_with(|| DayBeside::read_in(journal_root, day, locale));
        let span = (
            seg.start_sec.unwrap_or(0),
            seg.end_sec.unwrap_or_else(|| seg.start_sec.unwrap_or(0)),
        );
        if let Some(line) = location_words(beside, (&seg.stream, &seg.key), span) {
            return ExtractedPreview {
                preview_state: "ready",
                partial: false,
                damaged: false,
                lines: vec![PreviewLine {
                    text: line,
                    provenance: "metadata",
                    modality: "location".to_owned(),
                    offset_sec: None,
                    clock: None,
                    tab: None,
                }],
            };
        }
        return ExtractedPreview {
            preview_state: "metadata_only",
            partial: false,
            damaged: false,
            lines: Vec::new(),
        };
    }

    let mut lines = Vec::<PreviewLine>::new();
    let mut damaged = false;
    let mut explicit_unavailable = false;
    let seg_start_sec = seg.start_sec.unwrap_or(0);

    // Glow segments have their own structure (typed text + voice/frame `.gtext`).
    if seg.types.iter().any(|t| t == "glow")
        && let Some(glow) = solstone_core_segment::glow::load(&dir)
    {
        extract_glow_preview(
            &dir,
            &glow,
            now,
            seg_start_sec,
            max_lines,
            &mut lines,
            &mut damaged,
        );
        let state = finalize_preview_state(seg, &lines, false);
        let partial = is_partial_segment(seg, &lines);
        return ExtractedPreview {
            preview_state: state,
            partial,
            damaged,
            lines,
        };
    }

    let files = list_segment_files(&dir);
    let is_granola = seg.stream.starts_with(GRANOLA_STREAM_PREFIX);

    // 1. Written / AI chat / Email / import.text conversations (including unresolved items).
    if !seg.conversation_items.is_empty() && lines.len() < max_lines {
        extract_conversation_preview(
            &dir,
            &seg.stream,
            &seg.conversation_items,
            day_date,
            owner_tz,
            max_lines,
            &mut lines,
            &mut damaged,
        );
    }

    // 2. Spoken audio (`audio.jsonl` and archive placement parts), skipping files already
    //    owned by `seg.conversation_items` so chat transcripts are never re-parsed as audio.
    if seg.data_state.contains_key("audio") && lines.len() < max_lines {
        extract_audio_preview(
            &dir,
            &files,
            &seg.conversation_items,
            seg_start_sec,
            is_granola,
            max_lines,
            &mut lines,
            &mut damaged,
        );
    }

    // 3. Screen (`*screen.jsonl`, then `talents/screen_text.md`).
    if seg.data_state.contains_key("screen") && lines.len() < max_lines {
        extract_screen_preview(
            &dir,
            Some(&seg.key),
            files.iter().filter(|path| is_screen_analysis(path)),
            seg_start_sec,
            max_lines,
            &mut lines,
            &mut damaged,
        );
    }

    // 4. Browser pages (`browser_*.jsonl`).
    if seg.data_state.contains_key("browser") && lines.len() < max_lines {
        extract_browser_preview(&files, max_lines, &mut lines, &mut damaged);
    }

    // 5. Photos / images (suppressed completely when private_photo_suppressed!).
    if !seg.private_photo_suppressed
        && seg.data_state.contains_key("image")
        && lines.len() < max_lines
    {
        let standalone_photo = is_standalone_photo(journal_root, &dir, seg);
        let photo_tab = (!standalone_photo).then_some("image");
        if extract_photo_preview(
            journal_root,
            &dir,
            &seg.stream,
            &files,
            photo_tab,
            max_lines,
            &mut lines,
            &mut damaged,
        ) {
            explicit_unavailable = true;
        }
    }

    // 6. Social media (`import.bluesky.*`, `import.facebook`).
    if solstone_core_format::content::segment_items::social_source(&seg.stream)
        && lines.len() < max_lines
    {
        extract_social_preview(
            locale,
            seg.social_item.as_ref(),
            &dir,
            max_lines,
            &mut lines,
        );
    }

    // 7. Folder activity (`talents/folder_activity.json`).
    if seg.folder.is_some() && lines.len() < max_lines {
        let tab = seg
            .folder
            .as_ref()
            .is_some_and(|f| !f.activity_only)
            .then_some("transcript");
        extract_folder_preview(&dir, seg, tab, max_lines, &mut lines);
    }

    // 8. Desktop activity / Protected video.
    let has_protected_video = files.iter().any(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with("_protected_video.jsonl"))
    });
    if (seg.data_state.contains_key("desktop_activity") || has_protected_video)
        && lines.len() < max_lines
    {
        extract_desktop_or_video_preview(
            locale,
            day,
            &seg.stream,
            &seg.key,
            &files,
            max_lines,
            &mut lines,
        );
    }

    // 9. Markdown / Notes / Documents / Home / Retired body cards / non-import `*_transcript.md`.
    //    `scan.rs` maps non-import markdown transcripts (`meeting_transcript.md`, watched-folder
    //    `note_transcript.md`/`document_transcript.md`) under `data_state["audio"]` and
    //    deterministic `home_transcript.md` under `data_state["home"]`. Photo descriptions are
    //    explicitly excluded inside `extract_markdown_preview` so photo privacy/unavailable gates stay intact.
    let has_non_photo_markdown = files.iter().any(|p| {
        p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
            !matches!(
                n,
                "image_transcript.md" | "screenshot_transcript.md" | "social_transcript.md"
            ) && solstone_core_format::content::markdown_transcript_name(n)
        })
    });
    if (seg.data_state.contains_key("markdown")
        || seg.data_state.contains_key("home")
        || seg.data_state.contains_key("audio")
        || has_non_photo_markdown)
        && lines.len() < max_lines
    {
        extract_markdown_preview(&dir, &files, max_lines, &mut lines);
    }

    // 10. Calendar notes inside composite segments (when other modalities produced nothing).
    let has_calendar_file = files.iter().any(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("calendar_") && n.ends_with(".jsonl"))
    });
    if lines.is_empty()
        && (has_calendar_file
            || solstone_core_segment::is_calendar_stream(journal_root, &seg.stream))
    {
        extract_calendar_preview(&files, max_lines, &mut lines);
    }

    // 11. Fallback: `talents/screen_text.md` when not already covered above.
    if lines.is_empty() && dir.join("talents/screen_text.md").is_file() {
        extract_screen_text_md(
            &dir.join("talents/screen_text.md"),
            &seg.key,
            max_lines,
            &mut lines,
        );
    }

    let preview_state = finalize_preview_state(seg, &lines, explicit_unavailable);
    let partial = is_partial_segment(seg, &lines);
    ExtractedPreview {
        preview_state,
        partial,
        damaged,
        lines,
    }
}

fn finalize_preview_state(
    seg: &BrowserSegment,
    lines: &[PreviewLine],
    explicit_unavailable: bool,
) -> &'static str {
    if !lines.is_empty() {
        return "ready";
    }
    if explicit_unavailable {
        return "unavailable";
    }
    let states: Vec<&str> = seg.data_state.values().map(String::as_str).collect();
    if states.contains(&"analyzing") {
        return "analyzing";
    }
    if states.contains(&"pending") {
        return "pending";
    }
    if states.contains(&"waiting_for_language") {
        return "waiting_for_language";
    }
    if states
        .iter()
        .any(|s| matches!(*s, "failed" | "failed_final"))
    {
        return "failed";
    }
    if states.contains(&"purged") {
        return "unavailable";
    }
    if states.contains(&"empty") {
        return "empty";
    }
    if seg.folder.is_some() || seg.visual.is_some() || seg.location_only {
        return "metadata_only";
    }
    "empty"
}

fn is_partial_segment(seg: &BrowserSegment, lines: &[PreviewLine]) -> bool {
    if lines.is_empty() {
        return false;
    }
    let has_incomplete = seg.data_state.values().any(|s| {
        matches!(
            s.as_str(),
            "pending" | "analyzing" | "waiting_for_language" | "failed" | "failed_final"
        )
    });
    has_incomplete && seg.data_state.len() > 1
}

fn is_standalone_photo(journal_root: &Path, dir: &Path, seg: &BrowserSegment) -> bool {
    if seg.folder.is_some() || seg.types.iter().any(|t| t == "glow") {
        return false;
    }
    let is_photo_stream =
        seg.stream == "import.image" || is_library_photos_stream(journal_root, &seg.stream);
    let is_image_only = seg.types.iter().any(|t| t == "image")
        && !seg
            .types
            .iter()
            .any(|t| matches!(t.as_str(), "audio" | "screen" | "markdown" | "browser"));
    if !is_photo_stream && !is_image_only {
        return false;
    }
    if seg.data_state.contains_key("audio")
        || seg.data_state.contains_key("screen")
        || seg.data_state.contains_key("browser")
        || dir.join("signals.jsonl").is_file()
    {
        return false;
    }
    let talents_dir = dir.join("talents");
    if talents_dir.is_dir()
        && fs::read_dir(&talents_dir).ok().is_some_and(|mut entries| {
            entries.any(|e| {
                e.ok().is_some_and(|e| {
                    e.path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                })
            })
        })
    {
        return false;
    }
    true
}

struct BoundedPrefix {
    text: String,
    truncated: bool,
    invalid_utf8_in_body: bool,
}

/// Read at most `limit` bytes from `path`.
///
/// When a file exceeds the limit, any partial multi-byte UTF-8 sequence at the cut
/// boundary is trimmed cleanly and `truncated` is set to `true` so JSONL readers
/// drop the partial trailing line rather than flagging a healthy file as damaged.
fn read_bounded_prefix(path: &Path) -> Option<BoundedPrefix> {
    read_prefix(path, MAX_PREVIEW_READ_BYTES)
}

fn read_prefix(path: &Path, limit: usize) -> Option<BoundedPrefix> {
    if !fs::symlink_metadata(path)
        .ok()
        .is_some_and(|m| m.file_type().is_file())
    {
        return None;
    }
    let file = fs::File::open(path).ok()?;
    let mut buf = Vec::with_capacity(limit.min(8192));
    file.take((limit as u64) + 1).read_to_end(&mut buf).ok()?;
    let truncated = buf.len() > limit;
    if truncated {
        buf.truncate(limit);
    }

    match std::str::from_utf8(&buf) {
        Ok(s) => Some(BoundedPrefix {
            text: s.to_owned(),
            truncated,
            invalid_utf8_in_body: false,
        }),
        Err(err) => {
            // If truncated right in the middle of a valid multi-byte UTF-8 char
            // (`error_len().is_none()`), trim just the incomplete trailing bytes.
            if truncated && err.error_len().is_none() {
                let valid = &buf[..err.valid_up_to()];
                let text = std::str::from_utf8(valid).unwrap_or_default().to_owned();
                Some(BoundedPrefix {
                    text,
                    truncated: true,
                    invalid_utf8_in_body: false,
                })
            } else {
                Some(BoundedPrefix {
                    text: String::from_utf8_lossy(&buf).into_owned(),
                    truncated,
                    invalid_utf8_in_body: true,
                })
            }
        }
    }
}

/// Parse complete JSONL lines from a bounded read without treating a mid-line
/// cut at its end as file damage.
fn parse_bounded_jsonl(path: &Path) -> Option<(Vec<Map<String, Value>>, bool)> {
    let limit = if is_terminal_analysis(path) {
        MAX_TERMINAL_READ_BYTES
    } else {
        MAX_PREVIEW_READ_BYTES
    };
    let prefix = read_prefix(path, limit)?;
    let mut damaged = prefix.invalid_utf8_in_body;
    let body = if prefix.truncated {
        match prefix.text.rfind('\n') {
            Some(pos) => &prefix.text[..pos],
            // Single line longer than the read — cannot be parsed completely, not necessarily corrupt.
            None => return Some((Vec::new(), damaged)),
        }
    } else {
        prefix.text.as_str()
    };

    let mut rows = Vec::new();
    for raw_line in body.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match serde_json::from_str::<Value>(trimmed) {
            Ok(Value::Object(map)) => rows.push(map),
            _ => damaged = true,
        }
    }
    Some((rows, damaged))
}

/// Where a location entry was recorded, in the words its preview and its row
/// share. Nothing for a place that is hidden or has no name.
pub(crate) fn location_words(
    beside: &DayBeside,
    (stream, segment): (&str, &str),
    span: (u32, u32),
) -> Option<String> {
    let words = clean_line(&beside.recorded(span, stream, segment)?.words);
    (!words.is_empty()).then_some(words)
}

fn clean_line(raw: &str) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    truncate_chars(&collapsed, MAX_PREVIEW_LINE_CHARS)
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let keep = max_chars.saturating_sub(1);
    if keep == 0 {
        return "…".to_owned();
    }
    let last_byte = text
        .char_indices()
        .nth(keep)
        .map(|(idx, _)| idx)
        .unwrap_or(text.len());
    let slice = &text[..last_byte];
    // Prefer trimming back to the last word boundary when reasonable.
    if let Some(space) = slice.rfind(' ')
        && space > last_byte / 2
    {
        return format!("{}…", slice[..space].trim_end());
    }
    format!("{}…", slice.trim_end())
}

fn clean_markdown_snippet(md: &str) -> Option<String> {
    let mut parts = Vec::new();
    for raw in md.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "---" || trimmed.starts_with("```") {
            continue;
        }
        let stripped = trimmed
            .trim_start_matches('#')
            .trim_start_matches(['-', '*', '>'])
            .trim();
        if !stripped.is_empty() {
            parts.push(solstone_core_format::markdown::plain_text_from_literal(
                stripped,
            ));
        }
        if parts.len() >= 4 {
            break;
        }
    }
    let joined = clean_line(&parts.join(" "));
    (!joined.is_empty()).then_some(joined)
}

fn push_unique_line(lines: &mut Vec<PreviewLine>, max_lines: usize, candidate: PreviewLine) {
    if lines.len() >= max_lines || candidate.text.is_empty() {
        return;
    }
    if lines.iter().any(|existing| existing.text == candidate.text) {
        return;
    }
    lines.push(candidate);
}

fn list_segment_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<std::path::PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|path| {
            fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file())
                && !path
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().contains(SET_ASIDE_MARKER))
        })
        .collect();
    files.sort();
    files
}

/// Parse wall-clock `"HH:MM:SS"` or `"HH:MM:SS.mmm"` from `audio.jsonl` `"start"`.
fn parse_wall_clock_hms(raw: &str) -> Option<(u32, String)> {
    let trimmed = raw.trim();
    let core = trimmed.split('.').next().unwrap_or(trimmed);
    let mut parts = core.split(':');
    let h = parts.next()?.parse::<u32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    let s = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || h > 23 || m > 59 || s > 59 {
        return None;
    }
    Some((h * 3_600 + m * 60 + s, format!("{h:02}{m:02}{s:02}")))
}

fn clock_offset_from_segment(clock_sec: u32, seg_start_sec: u32) -> Option<u32> {
    let mut delta = i64::from(clock_sec) - i64::from(seg_start_sec);
    if delta < -43_200 {
        delta += 86_400;
    } else if delta > 43_200 {
        delta -= 86_400;
    }
    u32::try_from(delta).ok()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn extract_audio_preview(
    dir: &Path,
    files: &[std::path::PathBuf],
    conversation_items: &[solstone_core_format::content::conversation::ConversationItem],
    seg_start_sec: u32,
    is_granola: bool,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
    damaged: &mut bool,
) {
    let placement_stems: BTreeSet<String> = fs::read(dir.join(AUDIO_ARCHIVE_PLACEMENT_FILENAME))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<AudioArchivePlacement>(&bytes).ok())
        .map(|p| {
            p.parts
                .into_iter()
                .filter_map(|part| {
                    Path::new(&part.stored_name)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();

    let tab = if is_granola {
        Some("transcript")
    } else {
        Some("audio")
    };

    for path in files {
        if lines.len() >= max_lines {
            break;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if conversation_items.iter().any(|item| item.file == name) {
            continue;
        }
        let is_audio = solstone_core_system_health::is_audio_jsonl(path)
            || (name.ends_with(".jsonl")
                && placement_stems.contains(name.trim_end_matches(".jsonl")));
        if !is_audio {
            continue;
        }
        let Some((rows, file_damaged)) = parse_bounded_jsonl(path) else {
            continue;
        };
        if file_damaged {
            *damaged = true;
        }

        // Check Granola header metadata / notes / summary on row 0 (`first["granola"]`, no "start").
        let mut granola_notes: Option<String> = None;
        let mut granola_summary: Option<String> = None;
        if is_granola
            && let Some(first) = rows.first()
            && !first.contains_key("start")
            && let Some(note) = first.get(GRANOLA_HEADER_KEY).and_then(Value::as_object)
        {
            let title = note
                .get("title")
                .and_then(Value::as_str)
                .map(clean_line)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    note.get("calendar_event")
                        .and_then(|ev| ev.get("event_title"))
                        .and_then(Value::as_str)
                        .map(clean_line)
                        .filter(|s| !s.is_empty())
                });
            if let Some(title) = title {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: title,
                        provenance: "metadata",
                        modality: "audio".to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab,
                    },
                );
            }
            granola_notes = note
                .get("private_notes_text")
                .and_then(Value::as_str)
                .map(clean_line)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    note.get("private_notes_markdown")
                        .and_then(Value::as_str)
                        .and_then(clean_markdown_snippet)
                });
            granola_summary = note
                .get("summary_text")
                .and_then(Value::as_str)
                .map(clean_line)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    note.get("summary_markdown")
                        .and_then(Value::as_str)
                        .and_then(clean_markdown_snippet)
                });
        }

        for row in &rows {
            if lines.len() >= max_lines {
                break;
            }
            let Some(start_str) = row.get("start").and_then(Value::as_str) else {
                continue;
            };
            // Prefer "corrected" over "text" matching audio.rs.
            let spoken = row
                .get("corrected")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    row.get("text")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                });
            let Some(spoken) = spoken else {
                continue;
            };
            let text = if is_granola
                && let Some(speaker) = row
                    .get("speaker")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            {
                clean_line(&format!("{speaker}: {spoken}"))
            } else {
                clean_line(spoken)
            };
            let (clock, offset_sec) = match parse_wall_clock_hms(start_str) {
                Some((clock_sec, hhmmss)) => (
                    Some(hhmmss),
                    clock_offset_from_segment(clock_sec, seg_start_sec),
                ),
                None => (None, None),
            };
            push_unique_line(
                lines,
                max_lines,
                PreviewLine {
                    text,
                    provenance: "recorded",
                    modality: "audio".to_owned(),
                    offset_sec,
                    clock,
                    tab,
                },
            );
        }

        // Fill remaining Granola lines from owner private notes (`recorded`), then AI
        // summary (`described`), keeping provenance strictly honest.
        if let Some(notes) = granola_notes {
            push_unique_line(
                lines,
                max_lines,
                PreviewLine {
                    text: notes,
                    provenance: "recorded",
                    modality: "audio".to_owned(),
                    offset_sec: None,
                    clock: None,
                    tab,
                },
            );
        }
        if let Some(summary) = granola_summary {
            push_unique_line(
                lines,
                max_lines,
                PreviewLine {
                    text: summary,
                    provenance: "described",
                    modality: "audio".to_owned(),
                    offset_sec: None,
                    clock: None,
                    tab,
                },
            );
        }
    }
}

fn is_screen_analysis(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "screen.jsonl" || name.ends_with("_screen.jsonl"))
}

/// One terminal screen, with the codes that color and place its text, can fill
/// tens of kilobytes. This reads a few of them, so they can be told apart.
const MAX_TERMINAL_READ_BYTES: usize = 256 * 1024;

fn is_terminal_analysis(path: &Path) -> bool {
    is_screen_analysis(path)
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("tmux_"))
}

/// Whether `analysis` is the only screen analysis in the segment.
pub(super) fn only_screen_analysis(dir: &Path, analysis: &Path) -> bool {
    !list_segment_files(dir)
        .iter()
        .any(|path| is_screen_analysis(path) && path != analysis)
}

/// Lines from the screen analyses at `analyses`, then, when `segment_text` names
/// the segment, the screen text kept for the segment as a whole.
pub(super) fn extract_screen_preview<'p>(
    dir: &Path,
    segment_text: Option<&str>,
    analyses: impl IntoIterator<Item = &'p std::path::PathBuf>,
    seg_start_sec: u32,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
    damaged: &mut bool,
) {
    // Prefer `talents/screen_text.md` OCR text when present alongside screencasts
    // if `screen.jsonl` yields no extracted text, or collect extracted screen lines first.
    let mut described_fallbacks = Vec::<PreviewLine>::new();

    // What a terminal printed says more than the line it always opens with, so
    // that comes first, from every terminal session here.
    let analyses = analyses.into_iter().collect::<Vec<_>>();
    let mut sessions = BTreeMap::new();
    for path in &analyses {
        if lines.len() >= max_lines {
            break;
        }
        if !is_terminal_analysis(path) {
            continue;
        }
        let Some((rows, file_damaged)) = parse_bounded_jsonl(path) else {
            continue;
        };
        *damaged |= file_damaged;
        let screens = rows.iter().map(TerminalScreen::read).collect::<Vec<_>>();
        for (row, text) in new_terminal_lines(&rows, &screens, max_lines) {
            let Some((offset_sec, clock)) = screen_moment(row, seg_start_sec) else {
                continue;
            };
            push_unique_line(
                lines,
                max_lines,
                PreviewLine {
                    text,
                    provenance: "extracted",
                    modality: "screen".to_owned(),
                    offset_sec,
                    clock,
                    tab: Some("screen"),
                },
            );
        }
        sessions.insert(*path, (rows, screens));
    }

    for path in analyses {
        if lines.len() >= max_lines {
            break;
        }
        let (rows, screens) = if let Some(session) = sessions.remove(path) {
            session
        } else {
            let Some((rows, file_damaged)) = parse_bounded_jsonl(path) else {
                continue;
            };
            *damaged |= file_damaged;
            let screens = rows.iter().map(TerminalScreen::read).collect();
            (rows, screens)
        };
        for (at, row) in rows.iter().enumerate() {
            if lines.len() >= max_lines {
                break;
            }
            let Some((offset_sec, clock)) = screen_moment(row, seg_start_sec) else {
                continue;
            };

            if let Some(extracted) = extract_screen_content_line(row, &screens, at) {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: extracted,
                        provenance: "extracted",
                        modality: "screen".to_owned(),
                        offset_sec,
                        clock,
                        tab: Some("screen"),
                    },
                );
            } else if described_fallbacks.len() < max_lines
                && let Some(desc) = extract_screen_analysis_line(row)
            {
                described_fallbacks.push(PreviewLine {
                    text: desc,
                    provenance: "described",
                    modality: "screen".to_owned(),
                    offset_sec,
                    clock,
                    tab: Some("screen"),
                });
            }
        }
    }

    // Check `talents/screen_text.md` before falling back to VLM visual descriptions
    // so OCR/extracted text takes priority over described text.
    let screen_text_path = dir.join("talents/screen_text.md");
    if let Some(seg_key) = segment_text
        && lines.len() < max_lines
        && screen_text_path.is_file()
    {
        extract_screen_text_md(&screen_text_path, seg_key, max_lines, lines);
    }

    for fb in described_fallbacks {
        if lines.len() >= max_lines {
            break;
        }
        push_unique_line(lines, max_lines, fb);
    }
}

/// A line of saved screen text as its preview shows it: the words, without
/// Markdown marks, drawn borders and blocks, or glyphs only the font they were
/// typed in can draw. `C#`, `#1`, `x**2` and `src/**/*.rs` are words.
fn without_screen_marks(line: &str) -> String {
    let line = line.trim();
    if let Some(info) = line.strip_prefix("```")
        && !info.contains(|ch: char| ch == '`' || ch.is_whitespace())
    {
        return String::new();
    }
    let mut words = String::with_capacity(line.len());
    let mut before = None;
    let mut rest = line;
    while let Some(ch) = rest.chars().next() {
        let run = if ch == '*' {
            rest.len() - rest.trim_start_matches('*').len()
        } else {
            ch.len_utf8()
        };
        let after = rest[run..].chars().next();
        match ch {
            '*' if run > 1 => {
                let code = |side: Option<char>| side.is_some_and(|ch| ch.is_ascii_alphanumeric());
                if before == Some('/') || after == Some('/') || (code(before) && code(after)) {
                    words.push_str(&rest[..run]);
                }
            }
            '`' => {}
            '\u{2500}'..='\u{259f}'
            | '\u{e000}'..='\u{f8ff}'
            | '\u{f0000}'..='\u{ffffd}'
            | '\u{100000}'..='\u{10fffd}' => words.push(' '),
            _ => words.push(ch),
        }
        before = Some(ch);
        rest = &rest[run..];
    }
    words
        .split_whitespace()
        .filter(|word| !word.trim_start_matches('#').is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Saved screen text of one or more lines as one preview line. Each line is
/// masked before its marks go, so a mark can't keep a secret from the mask. A
/// control character nobody sees after a prompt would be masked as its answer,
/// and the real one on the next line shown. One inside a secret stays, so the
/// secret is still masked whole.
fn screen_words(text: &str) -> String {
    let mut words = String::new();
    for line in text.lines() {
        if words.chars().count() > MAX_PREVIEW_LINE_CHARS {
            break;
        }
        words.push(' ');
        words.push_str(&without_screen_marks(
            &solstone_core_format::content::screen_text::redact_inline(
                line.trim_end_matches(|ch: char| ch.is_control() || ch.is_whitespace()),
            ),
        ));
    }
    clean_line(&words)
}

/// Strip ANSI CSI/OSC/DCS/C1 escape sequences (honoring SGR conceal `\x1b[8m` /
/// `\x1b[28m` / `\x1b[0m`) and apply `screen_text::redact_text_preserving_lines`
/// so terminal previews never leak ANSI garbage, concealed text, or credentials.
fn sanitize_terminal_plain(content: &str) -> String {
    fn consume_csi(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, conceal: &mut bool) {
        let mut params = String::new();
        let mut final_byte = None;
        for ch in chars.by_ref() {
            if ('\u{40}'..='\u{7e}').contains(&ch) {
                final_byte = Some(ch);
                break;
            }
            params.push(ch);
        }
        if final_byte == Some('m')
            && params
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b';' | b':'))
        {
            if params.is_empty() {
                *conceal = false;
                return;
            }
            let mut parts = params.split(';');
            while let Some(part) = parts.next() {
                let (head, has_subparams) = match part.split_once(':') {
                    Some((head, _)) => (head, true),
                    None => (part, false),
                };
                match head.parse::<u32>().unwrap_or(0) {
                    0 | 28 => *conceal = false,
                    8 => *conceal = true,
                    38 | 48 | 58 if !has_subparams => {
                        match parts.next().and_then(|next| next.parse::<u32>().ok()) {
                            Some(5) => {
                                parts.next();
                            }
                            Some(2) => {
                                parts.nth(2);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn consume_control_string(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
        allow_bel: bool,
    ) {
        while let Some(ch) = chars.next() {
            if allow_bel && ch == '\u{07}' {
                break;
            }
            if ch == '\u{9c}' {
                break;
            }
            if ch == '\u{1b}' && chars.peek() == Some(&'\\') {
                chars.next();
                break;
            }
        }
    }

    let mut output = String::with_capacity(content.len());
    let mut conceal = false;
    let mut chars = content.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\u{1b}' => match chars.next() {
                Some('[') => consume_csi(&mut chars, &mut conceal),
                Some(']') => consume_control_string(&mut chars, true),
                Some('P' | 'X' | '^' | '_') => consume_control_string(&mut chars, false),
                Some('\u{20}'..='\u{2f}') => {
                    for next in chars.by_ref() {
                        if ('\u{30}'..='\u{7e}').contains(&next) {
                            break;
                        }
                    }
                }
                Some(_) | None => {}
            },
            '\u{9b}' => consume_csi(&mut chars, &mut conceal),
            '\u{9d}' => consume_control_string(&mut chars, true),
            '\u{90}' | '\u{98}' | '\u{9e}' | '\u{9f}' => consume_control_string(&mut chars, false),
            '\n' => output.push('\n'),
            '\t' if !conceal => output.push('\t'),
            _ if !ch.is_control() && !conceal => output.push(ch),
            _ => {}
        }
    }
    solstone_core_format::content::screen_text::redact_text_preserving_lines(&output)
}

/// When a screen was seen: seconds into its segment, and the clock time. None
/// for a row that doesn't say.
fn screen_moment(
    row: &Map<String, Value>,
    seg_start_sec: u32,
) -> Option<(Option<u32>, Option<String>)> {
    let ts_val = row.get("timestamp")?;
    let offset_sec = ts_val
        .as_f64()
        .or_else(|| ts_val.as_str().and_then(|s| s.parse::<f64>().ok()))
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| v.floor() as u32);
    let clock = offset_sec.map(|off| format_hhmmss(seg_start_sec.saturating_add(off)));
    Some((offset_sec, clock))
}

/// The active pane of a terminal screen: its window's name, and its lines that
/// hold words. Escape codes, concealed text and credentials are left out.
struct TerminalScreen {
    /// Which pane of which window this is. A window's name can change, and two
    /// windows can share one, so this is by their ids.
    place: [Option<String>; 2],
    window: Option<String>,
    lines: Vec<String>,
}

impl TerminalScreen {
    fn read(row: &Map<String, Value>) -> Option<Self> {
        let tmux = row.get("content")?.get("tmux")?.as_object()?;
        let window = tmux
            .get("window")
            .and_then(Value::as_object)
            .and_then(|w| w.get("name"))
            .and_then(Value::as_str)
            .map(sanitize_terminal_plain)
            .map(|s| clean_line(&without_screen_marks(&s)))
            .filter(|s| !s.is_empty());
        let pane = tmux
            .get("panes")
            .and_then(Value::as_array)
            .and_then(|panes| {
                panes
                    .iter()
                    .find(|p| p.get("active").and_then(Value::as_bool) == Some(true))
                    .or_else(|| panes.first())
            });
        let place =
            [tmux.get("window"), pane].map(|part| Some(part?.get("id")?.as_str()?.to_owned()));
        let lines = pane
            .and_then(|pane| pane.get("content"))
            .and_then(Value::as_str)
            .map(sanitize_terminal_plain)
            .map(|text| {
                text.lines()
                    .map(|line| clean_line(&without_screen_marks(line)))
                    .filter(|line| line.chars().any(char::is_alphanumeric))
                    .collect()
            })
            .unwrap_or_default();
        Some(Self {
            place,
            window,
            lines,
        })
    }

    /// Whether both show the same pane. A saved screen without ids goes by its
    /// window's name.
    fn is_beside(&self, other: &Self) -> bool {
        self.place == other.place
            && (self.place.iter().all(Option::is_some) || self.window == other.window)
    }

    /// `line` with the window it is in, unless it already says so.
    fn named(&self, line: &str) -> String {
        match &self.window {
            Some(window) if !line.contains(window.as_str()) => {
                clean_line(&format!("{window}: {line}"))
            }
            _ => line.to_owned(),
        }
    }
}

/// The words of a terminal line, without the mark a credential leaves.
fn terminal_words(line: &str) -> impl Iterator<Item = &str> {
    line.split("[REDACTED]")
        .flat_map(|kept| kept.split(|ch: char| !ch.is_alphabetic()))
        .filter(|word| !word.is_empty())
}

/// Whether `line` holds enough to tell that a longer one goes on from it. A bare
/// prompt, or a word or two after one, begins many lines that have nothing to
/// do with each other.
fn may_be_half_typed(line: &str) -> bool {
    const PROMPT_ENDS: [char; 8] = [
        '$', '#', '%', '>', '\u{276f}', '\u{279c}', '\u{3bb}', '\u{bb}',
    ];
    let typed = line
        .match_indices(PROMPT_ENDS)
        .map(|(at, mark)| &line[at + mark.len()..])
        .find(|rest| rest.is_empty() || rest.starts_with(' '))
        .unwrap_or(line);
    solstone_core_format::unspaced::has_three_words(typed)
}

/// `line` of `screens[at]` as the entry shows it. A line caught while it was
/// typed gives way to the longest later one in its pane that begins with all of
/// it. One that still stands by itself beside the longer line was whole.
fn typed_out(screens: &[Option<TerminalScreen>], at: usize, line: &str) -> Option<String> {
    let screen = screens.get(at)?.as_ref()?;
    let mut longest: Option<(&TerminalScreen, &String)> = None;
    if may_be_half_typed(line) {
        for later in screens[at + 1..].iter().flatten() {
            if !later.is_beside(screen) {
                continue;
            }
            for grown in &later.lines {
                if grown.len() > line.len()
                    && grown.starts_with(line)
                    && longest.is_none_or(|(_, kept)| grown.len() > kept.len())
                {
                    longest = Some((later, grown));
                }
            }
            if longest.is_some() && later.lines.iter().any(|kept| kept == line) {
                longest = None;
                break;
            }
        }
    }
    let (shown, line) = longest.map_or((screen, line), |(later, grown)| (later, grown.as_str()));
    Some(shown.named(line))
}

/// For up to `max_lines` terminal screens, the first line with a word that the
/// screen before it in the same pane didn't have. Most of a terminal stays as
/// it was, and what it opens with can be the same all day.
fn new_terminal_lines<'r>(
    rows: &'r [Map<String, Value>],
    screens: &[Option<TerminalScreen>],
    max_lines: usize,
) -> Vec<(&'r Map<String, Value>, String)> {
    let mut before = BTreeMap::<[Option<String>; 2], BTreeSet<String>>::new();
    let mut found = Vec::<(&Map<String, Value>, String)>::new();
    for (at, (row, screen)) in rows.iter().zip(screens).enumerate() {
        if found.len() >= max_lines {
            break;
        }
        let Some(screen) = screen else {
            continue;
        };
        let words = screen
            .lines
            .iter()
            .flat_map(|line| terminal_words(line))
            .map(str::to_owned)
            .collect();
        if let Some(seen) = before.insert(screen.place.clone(), words)
            && let Some(text) = screen
                .lines
                .iter()
                .find(|line| terminal_words(line).any(|word| !seen.contains(word)))
                .and_then(|line| typed_out(screens, at, line))
            // Every step of a line being typed shows as the one it became.
            && !found.iter().any(|(_, shown)| *shown == text)
        {
            found.push((row, text));
        }
    }
    found
}

fn extract_screen_content_line(
    row: &Map<String, Value>,
    screens: &[Option<TerminalScreen>],
    at: usize,
) -> Option<String> {
    let content = row.get("content")?.as_object()?;
    if content.is_empty() {
        return None;
    }
    if let Some(screen) = &screens[at] {
        if let Some(line) = screen.lines.first() {
            return typed_out(screens, at, line);
        }
        if screen.window.is_some() {
            return screen.window.clone();
        }
    }
    // Generic extracted fields inside content categories (also redacted inline).
    for key in [
        "ocr",
        "visible_text",
        "text",
        "terminal",
        "code",
        "documents",
        "browser",
        "messaging",
        "window_title",
        "title",
    ] {
        if let Some(val) = content.get(key)
            && let Some(line) = first_meaningful_json_string(val)
        {
            return Some(clean_line(
                &solstone_core_format::content::screen_text::redact_inline(&line),
            ));
        }
    }
    for (key, val) in content {
        if key == "media" {
            continue;
        }
        if let Some(line) = first_meaningful_json_string(val) {
            return Some(clean_line(
                &solstone_core_format::content::screen_text::redact_inline(&line),
            ));
        }
    }
    None
}

fn first_meaningful_json_string(val: &Value) -> Option<String> {
    match val {
        Value::String(s) => {
            let cleaned = screen_words(s);
            (!cleaned.is_empty()).then_some(cleaned)
        }
        Value::Array(arr) => arr.iter().find_map(first_meaningful_json_string),
        Value::Object(map) => {
            for preferred in [
                "title",
                "window_title",
                "command",
                "text",
                "summary",
                "content",
                "url",
            ] {
                if let Some(v) = map.get(preferred)
                    && let Some(line) = first_meaningful_json_string(v)
                {
                    return Some(line);
                }
            }
            map.iter()
                .filter(|(k, _)| !matches!(k.as_str(), "photo_file" | "raw" | "box_2d"))
                .find_map(|(_, v)| first_meaningful_json_string(v))
        }
        _ => None,
    }
}

fn extract_screen_analysis_line(row: &Map<String, Value>) -> Option<String> {
    match row.get("analysis")? {
        Value::String(s) => {
            let cleaned = clean_line(s);
            (!cleaned.is_empty()).then_some(cleaned)
        }
        Value::Object(map) => {
            for key in ["visual_description", "description", "summary", "activity"] {
                if let Some(s) = map.get(key).and_then(Value::as_str) {
                    let cleaned = clean_line(s);
                    if !cleaned.is_empty() {
                        return Some(cleaned);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

pub(super) fn extract_screen_text_md(
    path: &Path,
    seg_key: &str,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
) {
    let Some(prefix) = read_bounded_prefix(path) else {
        return;
    };
    // The record opens with a notice about the text, ahead of its first timed
    // heading. The notice describes every record alike, so it is never the
    // preview of one. A record without timed headings has only its own lines.
    let timed = prefix
        .text
        .lines()
        .any(|line| parse_heading_offset(line.trim()).is_some());
    let mut current_offset_ms: Option<i64> = None;
    for raw_line in prefix.text.lines() {
        if lines.len() >= max_lines {
            break;
        }
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('>') {
            continue;
        }
        if timed && current_offset_ms.is_none() && !trimmed.starts_with('#') {
            continue;
        }
        if !trimmed.chars().any(char::is_alphanumeric) {
            continue;
        }
        if trimmed.starts_with('#') {
            if let Some(offset_ms) = parse_heading_offset(trimmed) {
                current_offset_ms = Some(offset_ms);
            }
            continue;
        }
        let body = trimmed.strip_prefix("- ").unwrap_or(trimmed);
        let unescaped = solstone_core_format::markdown::plain_text_from_literal(body);
        let cleaned = clean_line(&without_screen_marks(&unescaped));
        if !cleaned.chars().any(char::is_alphanumeric) {
            continue;
        }
        let offset_sec = current_offset_ms.and_then(|ms| u32::try_from(ms / 1000).ok());
        let clock = current_offset_ms
            .and_then(|ms| screen_text_clock(seg_key, ms))
            .map(|c| c.replace(':', ""));
        push_unique_line(
            lines,
            max_lines,
            PreviewLine {
                text: cleaned,
                provenance: "extracted",
                modality: "screen".to_owned(),
                offset_sec,
                clock,
                tab: Some("md-screen_text"),
            },
        );
    }
}

fn extract_glow_preview(
    dir: &Path,
    glow: &solstone_core_segment::glow::Glow,
    now: Timestamp,
    seg_start_sec: u32,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
    damaged: &mut bool,
) {
    let analysis = glow.analysis();
    let has_voice = analysis.media.iter().any(|m| m.kind == "voice");
    let has_frames = analysis.media.iter().any(|m| m.kind != "voice");
    let has_tabs = has_voice || has_frames;

    if !analysis.text.trim().is_empty() {
        let offset_sec = analysis.text_at_ms.map(|ms| (ms / 1000) as u32);
        let clock = offset_sec.map(|off| format_hhmmss(seg_start_sec.saturating_add(off)));
        push_unique_line(
            lines,
            max_lines,
            PreviewLine {
                text: clean_line(&analysis.text),
                provenance: "recorded",
                modality: "glow".to_owned(),
                offset_sec,
                clock,
                tab: has_tabs.then_some("glow"),
            },
        );
    }

    let mut media_lines: Vec<(u64, PreviewLine)> = Vec::new();
    let mut seen_media_texts: std::collections::HashSet<String> =
        lines.iter().map(|l| l.text.clone()).collect();
    for item in &analysis.media {
        if media_lines.len() >= max_lines {
            break;
        }
        // Match `src/glow.rs:detail` — never read `.gtext` unless `glow_item_data_state`
        // certifies the raw input and sidecar as `DataState::Analyzed` (blocks symlinks,
        // failed/empty outputs, stale `input_size`, and unaccepted voice runs).
        if solstone_core_system_health::glow_item_data_state(dir, item, now)
            != solstone_core_system_health::DataState::Analyzed
        {
            continue;
        }
        let gtext = solstone_core_segment::glow::output(dir.join(&item.file));
        let Some((rows, file_damaged)) = parse_bounded_jsonl(&gtext) else {
            continue;
        };
        if file_damaged {
            *damaged = true;
        }
        let is_voice = item.kind == "voice";
        for row in rows.iter().skip(1) {
            if media_lines.len() >= max_lines {
                break;
            }
            let Some(text) = row
                .get("text")
                .and_then(Value::as_str)
                .map(clean_line)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            if !seen_media_texts.insert(text.clone()) {
                continue;
            }
            let seek_ms = if is_voice {
                solstone_core_segment::glow::seek_ms(&Value::Object(row.clone()))
            } else {
                0
            };
            let at_ms = item.at_ms.saturating_add(seek_ms);
            let offset_sec = Some((at_ms / 1000) as u32);
            let clock = Some(format_hhmmss(
                seg_start_sec.saturating_add((at_ms / 1000) as u32),
            ));
            media_lines.push((
                at_ms,
                PreviewLine {
                    text,
                    provenance: if is_voice { "recorded" } else { "described" },
                    modality: "glow".to_owned(),
                    offset_sec,
                    clock,
                    tab: if !has_tabs {
                        None
                    } else if is_voice {
                        Some("audio")
                    } else {
                        Some("frames")
                    },
                },
            ));
        }
    }

    if analysis.notes.is_empty() {
        for (_, line) in media_lines {
            push_unique_line(lines, max_lines, line);
        }
    } else {
        let mut combined = media_lines;
        for note in &analysis.notes {
            let text = clean_line(&note.text);
            if text.is_empty() {
                continue;
            }
            let offset_sec = Some((note.at_ms / 1000) as u32);
            let clock = Some(format_hhmmss(
                seg_start_sec.saturating_add((note.at_ms / 1000) as u32),
            ));
            combined.push((
                note.at_ms,
                PreviewLine {
                    text,
                    provenance: "recorded",
                    modality: "glow".to_owned(),
                    offset_sec,
                    clock,
                    tab: has_tabs.then_some("glow"),
                },
            ));
        }
        combined.sort_by_key(|(at_ms, _)| *at_ms);
        for (_, line) in combined {
            if lines.len() >= max_lines {
                break;
            }
            push_unique_line(lines, max_lines, line);
        }
    }
}

/// Returns `true` when photo description was explicitly detected as unavailable.
#[allow(clippy::too_many_arguments)]
pub(super) fn extract_photo_preview(
    journal_root: &Path,
    dir: &Path,
    stream: &str,
    files: &[std::path::PathBuf],
    tab: Option<&'static str>,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
    damaged: &mut bool,
) -> bool {
    let mut explicitly_unavailable = false;
    let is_photo_stream =
        stream == "import.image" || is_library_photos_stream(journal_root, stream);

    if is_photo_stream {
        let read_meta_caption = || {
            read_bounded_prefix(&dir.join(solstone_core_format::content::IMAGE_META_FILENAME))
                .and_then(|prefix| serde_json::from_str::<Value>(&prefix.text).ok())
                .and_then(|meta| {
                    meta.get("caption")
                        .and_then(Value::as_str)
                        .map(clean_line)
                        .filter(|s| !s.is_empty())
                })
        };

        // Match `src/segment.rs:imported_image_entry`: when `photo_observation.json`
        // is present, it is authoritative for description, visible text, and
        // unavailable state. Consult `image_meta.json` / `image_transcript.md`
        // only as caption fallback when `obs.owner_caption` is absent.
        if let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(dir) {
            let caption = obs
                .owner_caption
                .as_ref()
                .map(|c| clean_line(&c.text))
                .filter(|s| !s.is_empty())
                .or_else(read_meta_caption)
                .or_else(|| {
                    ["image_transcript.md", "screenshot_transcript.md"]
                        .iter()
                        .find_map(|candidate| {
                            let path = dir.join(candidate);
                            let prefix = read_bounded_prefix(&path)?;
                            parse_image_transcript_preview(journal_root, &path, &prefix.text).0
                        })
                });
            if let Some(cap) = caption {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: cap,
                        provenance: "recorded",
                        modality: "image".to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab,
                    },
                );
            }
            if let Some(vis) = obs
                .visible_text
                .as_ref()
                .map(|t| clean_line(&t.text))
                .filter(|s| !s.is_empty())
            {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: vis,
                        provenance: "extracted",
                        modality: "image".to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab,
                    },
                );
            }
            if let Some(desc) = obs
                .description
                .as_ref()
                .map(|d| clean_line(&d.text))
                .filter(|s| !s.is_empty())
            {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: desc,
                        provenance: "described",
                        modality: "image".to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab,
                    },
                );
            }
            if lines.is_empty()
                && matches!(obs.state.dashboard_state(), "unavailable" | "no_processing")
            {
                explicitly_unavailable = true;
            }
        } else {
            // Legacy photo without `photo_observation.json`: check `image_meta.json`
            // caption, then `image_transcript.md` / `screenshot_transcript.md`.
            if lines.len() < max_lines
                && let Some(cap) = read_meta_caption()
            {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: cap,
                        provenance: "recorded",
                        modality: "image".to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab,
                    },
                );
            }
            if lines.len() < max_lines {
                for candidate in ["image_transcript.md", "screenshot_transcript.md"] {
                    let path = dir.join(candidate);
                    let Some(prefix) = read_bounded_prefix(&path) else {
                        continue;
                    };
                    let (caption, visible_text, desc, unavail) =
                        parse_image_transcript_preview(journal_root, &path, &prefix.text);
                    if let Some(cap) = caption {
                        push_unique_line(
                            lines,
                            max_lines,
                            PreviewLine {
                                text: cap,
                                provenance: "recorded",
                                modality: "image".to_owned(),
                                offset_sec: None,
                                clock: None,
                                tab,
                            },
                        );
                    }
                    if let Some(vis) = visible_text {
                        push_unique_line(
                            lines,
                            max_lines,
                            PreviewLine {
                                text: vis,
                                provenance: "extracted",
                                modality: "image".to_owned(),
                                offset_sec: None,
                                clock: None,
                                tab,
                            },
                        );
                    }
                    if let Some(desc) = desc {
                        push_unique_line(
                            lines,
                            max_lines,
                            PreviewLine {
                                text: desc,
                                provenance: "described",
                                modality: "image".to_owned(),
                                offset_sec: None,
                                clock: None,
                                tab,
                            },
                        );
                    } else if unavail {
                        explicitly_unavailable = true;
                    }
                    break;
                }
            }
        }
    }

    // Unclaimed image sidecars (`<image_stem>.jsonl`), matching
    // `solstone_core_system_health::unclaimed_image_state` strictly by pairing
    // each sidecar to an actual unclaimed image file present in the segment.
    if lines.len() < max_lines
        && !stream.starts_with("import.")
        && !is_library_photos_stream(journal_root, stream)
        && !dir
            .join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME)
            .is_file()
    {
        let mut expected_sidecars = BTreeSet::<std::path::PathBuf>::new();
        for raw in files {
            let Some(raw_name) = raw.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let is_image = raw
                .extension()
                .and_then(|ext| ext.to_str())
                .and_then(|ext| {
                    solstone_core_processing_record::media_kind(&ext.to_ascii_lowercase())
                })
                == Some(solstone_core_processing_record::MediaKind::Image);
            if !is_image
                || solstone_core_format::screenshots::is_screen_still_file_name(raw_name)
                || solstone_core_segment::photo_observation::is_library_photo_original_filename(
                    raw_name,
                )
                || solstone_core_format::content::segment_items::is_raw_attachment_name_ci(raw_name)
            {
                continue;
            }
            expected_sidecars.insert(raw.with_extension("jsonl"));
        }

        for path in files {
            if lines.len() >= max_lines {
                break;
            }
            if !expected_sidecars.contains(path) {
                continue;
            }
            let Some((rows, file_damaged)) = parse_bounded_jsonl(path) else {
                continue;
            };
            if file_damaged {
                *damaged = true;
            }
            let proc_hdr = rows
                .first()
                .and_then(|r| r.get("_solstone_processing"))
                .and_then(Value::as_object);
            if let Some(proc_hdr) = proc_hdr {
                if proc_hdr.get("state").and_then(Value::as_str) == Some("failed") {
                    continue;
                }
                if proc_hdr
                    .get("handler")
                    .and_then(Value::as_str)
                    .is_some_and(|h| h != solstone_core_processing_record::vocab::HANDLER_DEPICT)
                {
                    continue;
                }
            }
            for row in &rows {
                if lines.len() >= max_lines {
                    break;
                }
                if let Some(text) = row
                    .get("text")
                    .and_then(Value::as_str)
                    .map(clean_line)
                    .filter(|s| !s.is_empty())
                {
                    push_unique_line(
                        lines,
                        max_lines,
                        PreviewLine {
                            text,
                            provenance: "described",
                            modality: "image".to_owned(),
                            offset_sec: None,
                            clock: None,
                            tab,
                        },
                    );
                }
            }
        }
    }

    explicitly_unavailable && lines.is_empty()
}

fn parse_image_transcript_preview(
    journal_root: &Path,
    transcript_path: &Path,
    text: &str,
) -> (Option<String>, Option<String>, Option<String>, bool) {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum BlockSection {
        None,
        Description,
        VisibleText,
    }

    let mut caption_lines = Vec::new();
    let mut in_caption = false;
    let mut model_lines = Vec::new();
    let mut visible_lines = Vec::new();
    let mut section = BlockSection::None;

    for raw_line in text.lines() {
        let line = raw_line.trim_end_matches('\r');
        if line.trim() == "**Caption:**" {
            in_caption = true;
            section = BlockSection::None;
            continue;
        }
        if line.starts_with('>') {
            in_caption = false;
            let stripped = line
                .strip_prefix("> ")
                .or_else(|| line.strip_prefix('>'))
                .unwrap_or("");
            let trimmed_inner = stripped.trim();
            if trimmed_inner.starts_with("[image description") {
                section = BlockSection::Description;
                continue;
            }
            if trimmed_inner.starts_with("[visible text") {
                section = BlockSection::VisibleText;
                continue;
            }
            match section {
                BlockSection::Description => model_lines.push(stripped),
                BlockSection::VisibleText => visible_lines.push(stripped),
                BlockSection::None => {}
            }
            continue;
        }
        section = BlockSection::None;
        if in_caption {
            if line.trim() == "---" {
                in_caption = false;
            } else {
                caption_lines.push(line);
            }
        }
    }

    let caption = {
        let raw_caption = caption_lines.join(" ");
        let plain = solstone_core_format::markdown::plain_text_from_literal(&raw_caption);
        let joined = clean_line(&plain);
        (!joined.is_empty()).then_some(joined)
    };
    let visible_text = {
        let raw_vis = visible_lines.join(" ");
        let plain_vis = solstone_core_format::markdown::plain_text_from_literal(&raw_vis);
        let joined = clean_line(&plain_vis);
        (!joined.is_empty()).then_some(joined)
    };
    let raw_model = model_lines.join(" ");
    let plain_model = solstone_core_format::markdown::plain_text_from_literal(&raw_model);
    let model_text = clean_line(&plain_model);
    let is_unavailable =
        match solstone_core_format::stored_markdown::imported_image_description_is_unavailable(
            journal_root,
            transcript_path,
            text,
        ) {
            Some(unavailable) => unavailable || model_text.is_empty(),
            None => {
                model_text.is_empty()
                    || model_text.starts_with("unavailable —")
                    || model_text.starts_with("unavailable -")
                    || model_text == "unavailable"
            }
        };
    let description = (!is_unavailable).then_some(model_text);
    (caption, visible_text, description, is_unavailable)
}

fn extract_browser_preview(
    files: &[std::path::PathBuf],
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
    damaged: &mut bool,
) {
    for path in files {
        if lines.len() >= max_lines {
            break;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with("browser_") || !name.ends_with(".jsonl") {
            continue;
        }
        let Some((rows, file_damaged)) = parse_bounded_jsonl(path) else {
            continue;
        };
        if file_damaged {
            *damaged = true;
        }
        for row in &rows {
            if lines.len() >= max_lines {
                break;
            }
            match row.get("t").and_then(Value::as_str) {
                Some("segment_start") => {
                    let title = row
                        .get("title")
                        .and_then(Value::as_str)
                        .map(clean_line)
                        .unwrap_or_default();
                    let site = row
                        .get("site")
                        .and_then(Value::as_str)
                        .map(clean_line)
                        .unwrap_or_default();
                    let url = row
                        .get("url")
                        .and_then(Value::as_str)
                        .map(clean_line)
                        .unwrap_or_default();
                    let heading = match (title.is_empty(), site.is_empty(), url.is_empty()) {
                        (false, false, _) if title != site => {
                            clean_line(&format!("{title} ({site})"))
                        }
                        (false, _, _) => title,
                        (true, false, _) => site,
                        (true, true, false) => url,
                        (true, true, true) => String::new(),
                    };
                    if !heading.is_empty() {
                        push_unique_line(
                            lines,
                            max_lines,
                            PreviewLine {
                                text: heading,
                                provenance: "recorded",
                                modality: "browser".to_owned(),
                                offset_sec: None,
                                clock: None,
                                tab: Some("browser"),
                            },
                        );
                    }
                    if let Some(blocks) = row.get("blocks").and_then(Value::as_array) {
                        for block in blocks {
                            if lines.len() >= max_lines {
                                break;
                            }
                            if let Some(text) = block
                                .get("text")
                                .and_then(Value::as_str)
                                .map(clean_line)
                                .filter(|s| !s.is_empty())
                            {
                                push_unique_line(
                                    lines,
                                    max_lines,
                                    PreviewLine {
                                        text,
                                        provenance: "recorded",
                                        modality: "browser".to_owned(),
                                        offset_sec: None,
                                        clock: None,
                                        tab: Some("browser"),
                                    },
                                );
                            }
                        }
                    }
                }
                Some("delta") => {
                    if matches!(
                        row.get("op").and_then(Value::as_str),
                        Some("add" | "update")
                    ) && let Some(text) = row
                        .get("block")
                        .and_then(Value::as_object)
                        .and_then(|block| block.get("text"))
                        .and_then(Value::as_str)
                        .map(clean_line)
                        .filter(|s| !s.is_empty())
                    {
                        push_unique_line(
                            lines,
                            max_lines,
                            PreviewLine {
                                text,
                                provenance: "recorded",
                                modality: "browser".to_owned(),
                                offset_sec: None,
                                clock: None,
                                tab: Some("browser"),
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn extract_conversation_preview(
    dir: &Path,
    stream: &str,
    items: &[solstone_core_format::content::conversation::ConversationItem],
    day_date: Date,
    owner_tz: &TimeZone,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
    damaged: &mut bool,
) {
    for item in items {
        if lines.len() >= max_lines {
            break;
        }
        let item_modality = if stream == "import.email" {
            "messages"
        } else if item.content_kind == Some("transcripts") {
            "audio"
        } else {
            "conversation"
        };
        let path = dir.join(&item.file);
        if item.file.ends_with(".md") {
            if let Some(prefix) = read_bounded_prefix(&path) {
                extract_markdown_lines(&prefix.text, item_modality, max_lines, lines);
            }
            continue;
        }
        let Some((rows, file_damaged)) = parse_bounded_jsonl(&path) else {
            continue;
        };
        if file_damaged {
            *damaged = true;
        }
        let untimed = item.untimed == Some(true) || item.content_kind.is_none();
        // Header subject / title for email or thread.
        if let Some(first) = rows.first()
            && !first.contains_key("start")
        {
            let subject = first
                .get("subject")
                .or_else(|| first.get("title"))
                .and_then(Value::as_str)
                .map(clean_line)
                .filter(|s| !s.is_empty());
            if let Some(subject) = subject {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: subject,
                        provenance: "recorded",
                        modality: item_modality.to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab: Some("transcript"),
                    },
                );
            }
        }
        for row in &rows {
            if lines.len() >= max_lines {
                break;
            }
            if !row.contains_key("start") {
                continue;
            }
            // Real `import.email` producer rows store `"subject"` on each turn row.
            if let Some(subject) = row
                .get("subject")
                .and_then(Value::as_str)
                .map(clean_line)
                .filter(|s| !s.is_empty())
            {
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: subject,
                        provenance: "recorded",
                        modality: item_modality.to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab: Some("transcript"),
                    },
                );
                if lines.len() >= max_lines {
                    break;
                }
            }
            let Some(text) = row
                .get("text")
                .and_then(Value::as_str)
                .map(clean_line)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let clock = if untimed {
                None
            } else {
                row.get("sent_at")
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse::<Timestamp>().ok())
                    .and_then(|ts| {
                        let zoned = ts.to_zoned_datetime(owner_tz.clone());
                        (zoned.date() == day_date).then(|| {
                            let t = zoned.time();
                            format!("{:02}{:02}{:02}", t.hour(), t.minute(), t.second())
                        })
                    })
            };
            let formatted = if let Some(speaker) = row
                .get("speaker")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "Unknown")
            {
                clean_line(&format!("{speaker}: {text}"))
            } else {
                text
            };
            push_unique_line(
                lines,
                max_lines,
                PreviewLine {
                    text: formatted,
                    provenance: "recorded",
                    modality: item_modality.to_owned(),
                    offset_sec: None,
                    clock,
                    tab: Some("transcript"),
                },
            );
        }
    }
}

fn extract_markdown_preview(
    dir: &Path,
    files: &[std::path::PathBuf],
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
) {
    let is_excluded_markdown = |path: &Path| {
        path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
            matches!(
                n,
                "image_transcript.md" | "screenshot_transcript.md" | "social_transcript.md"
            )
        })
    };
    let md_files: Vec<&std::path::PathBuf> = files
        .iter()
        .filter(|path| {
            !is_excluded_markdown(path)
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(solstone_core_format::content::markdown_transcript_name)
        })
        .collect();
    if md_files.is_empty() {
        let fallback = crate::segment_media::markdown_files(dir);
        for path in fallback {
            if lines.len() >= max_lines {
                break;
            }
            if is_excluded_markdown(&path) {
                continue;
            }
            if let Some(prefix) = read_bounded_prefix(&path) {
                extract_markdown_lines(&prefix.text, "markdown", max_lines, lines);
            }
        }
        return;
    }
    for path in md_files {
        if lines.len() >= max_lines {
            break;
        }
        if let Some(prefix) = read_bounded_prefix(path) {
            extract_markdown_lines(&prefix.text, "markdown", max_lines, lines);
        }
    }
}

fn extract_markdown_lines(
    text: &str,
    modality: &str,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
) {
    let mut in_frontmatter = false;
    for (idx, raw_line) in text.lines().enumerate() {
        if lines.len() >= max_lines {
            break;
        }
        let trimmed = raw_line.trim();
        if idx == 0 && trimmed == "---" {
            in_frontmatter = true;
            continue;
        }
        if in_frontmatter {
            if trimmed == "---" {
                in_frontmatter = false;
            }
            continue;
        }
        if trimmed.is_empty() || trimmed == "---" || trimmed.starts_with("```") {
            continue;
        }
        let stripped = trimmed
            .trim_start_matches('#')
            .trim_start_matches(['-', '*', '>'])
            .trim();
        let unescaped = solstone_core_format::markdown::plain_text_from_literal(stripped);
        let cleaned = clean_line(&unescaped);
        if cleaned.is_empty() {
            continue;
        }
        push_unique_line(
            lines,
            max_lines,
            PreviewLine {
                text: cleaned,
                provenance: "recorded",
                modality: modality.to_owned(),
                offset_sec: None,
                clock: None,
                tab: Some("transcript"),
            },
        );
    }
}

/// A folder line is `metadata` when only the file's details came in.
fn folder_provenance(contents_came_in: bool) -> &'static str {
    if contents_came_in {
        "recorded"
    } else {
        "metadata"
    }
}

fn extract_folder_preview(
    dir: &Path,
    seg: &BrowserSegment,
    tab: Option<&'static str>,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
) {
    let activity_path = dir
        .join("talents")
        .join(solstone_core_format::folder::FOLDER_ACTIVITY_FILE);
    let parsed = read_bounded_prefix(&activity_path)
        .filter(|prefix| !prefix.truncated)
        .and_then(|prefix| {
            serde_json::from_str::<solstone_core_format::folder::StoredFolderActivity>(&prefix.text)
                .ok()
        });
    let Some(activity) = parsed else {
        if let Some(folder) = &seg.folder {
            push_unique_line(
                lines,
                max_lines,
                PreviewLine {
                    text: clean_line(&format!(
                        "{} ({} files)",
                        folder.folder_name, folder.file_count
                    )),
                    provenance: folder_provenance(folder.content_count > 0),
                    modality: "folder_activity".to_owned(),
                    offset_sec: None,
                    clock: None,
                    tab,
                },
            );
        }
        return;
    };
    let folder_name = clean_line(&activity.folder_name);
    // Events with the same words share one line (a file renamed, then edited),
    // so read them all before saying whether its contents came in.
    let mut summaries = Vec::<(String, bool)>::new();
    for event in &activity.events {
        let path_name = Path::new(&event.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&event.path);
        let summary = if folder_name.is_empty() {
            clean_line(path_name)
        } else {
            clean_line(&format!("{folder_name}: {path_name}"))
        };
        let landed = event.landed_file.is_some();
        match summaries.iter_mut().find(|(text, _)| *text == summary) {
            Some((_, any_landed)) => *any_landed |= landed,
            None => summaries.push((summary, landed)),
        }
    }
    for (text, landed) in summaries {
        push_unique_line(
            lines,
            max_lines,
            PreviewLine {
                text,
                provenance: folder_provenance(landed),
                modality: "folder_activity".to_owned(),
                offset_sec: None,
                clock: None,
                tab,
            },
        );
    }
}

/// A stored post carries lines written for search that name its account and
/// record by code: a header, a bare address, and `role: address` references.
/// They say nothing to the owner reading a list. The owner's own words can
/// hold the same letters, so only a line with one of those shapes counts.
fn is_social_record_line(line: &str) -> bool {
    let line = line.trim();
    if reaction_display::is_code(line) {
        return true;
    }
    if let [_, account, _] = line.split(" \u{b7} ").collect::<Vec<_>>()[..]
        && reaction_display::is_code(account)
    {
        return true;
    }
    line.split_once(": ").is_some_and(|(role, value)| {
        let named = matches!(role, "publishing account" | "acting account")
            || !role.contains(char::is_whitespace);
        // A reference ends with its version, and a contributor with their
        // account, each in parentheses.
        named
            && (value
                .split_whitespace()
                .next()
                .is_some_and(reaction_display::is_code)
                || value
                    .strip_suffix(')')
                    .and_then(|value| value.rsplit_once(" ("))
                    .is_some_and(|(_, account)| reaction_display::is_code(account)))
    })
}

pub(super) fn extract_social_preview(
    locale: &str,
    social: Option<&Value>,
    dir: &Path,
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
) {
    let field = |name: &str| {
        social
            .and_then(|social| social.get(name))
            .and_then(Value::as_str)
            .map(clean_line)
            .filter(|text| !text.is_empty())
    };
    let push = |text: String, lines: &mut Vec<PreviewLine>| {
        push_unique_line(
            lines,
            max_lines,
            PreviewLine {
                text,
                provenance: "recorded",
                modality: "markdown".to_owned(),
                offset_sec: None,
                clock: None,
                tab: Some("transcript"),
            },
        );
    };
    // A like or a repost holds a pointer to someone else's post, not its text.
    if let Some(reaction) = field("item_kind").and_then(|kind| {
        reaction_display::sentence(locale, &kind, field("author_label").as_deref())
    }) {
        push(reaction, lines);
        return;
    }
    if let Some(text) = ["text", "summary", "title"].into_iter().find_map(field) {
        push(text, lines);
    }
    if lines.len() < max_lines
        && let Some(prefix) = read_bounded_prefix(&dir.join("social_transcript.md"))
    {
        let handle = field("account_handle").map(|handle| format!("@{handle}"));
        let words = prefix
            .text
            .lines()
            .filter(|line| !is_social_record_line(line) && Some(line.trim()) != handle.as_deref())
            .collect::<Vec<_>>()
            .join("\n");
        extract_markdown_lines(&words, "markdown", max_lines, lines);
    }
    if lines.is_empty() && field("item_kind").as_deref() == Some("article") {
        let is_whitewind = field("collection").as_deref() == Some("com.whtwnd.blog.entry")
            || field("uri")
                .as_deref()
                .is_some_and(|uri| uri.contains("/com.whtwnd.blog.entry/"));
        let key = if is_whitewind {
            "journal.window.transcripts.social.kind.whitewind.article"
        } else {
            "journal.window.transcripts.social.kind.article"
        };
        push(text(locale, key), lines);
    }
}

/// What was open on the computer, in the words the opened entry uses. A record
/// that only says what the computer couldn't tell has nothing to preview.
fn desktop_activity_line(locale: &str, source: &Map<String, Value>) -> Option<String> {
    let field = |name: &str| {
        source
            .get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    let words = |name: &str| {
        text(
            locale,
            &format!("journal.window.transcripts.desktop.{name}"),
        )
    };
    let mut parts = match field("kind")? {
        "foreground" => vec![field("app")?.to_owned()],
        "terminal" => vec![field("exe").map_or_else(|| words("terminal"), str::to_owned)],
        "activity" => match field("state")? {
            state @ ("active" | "idle" | "locked") => vec![words(state)],
            _ => return None,
        },
        _ => return None,
    };
    let folder = field("cwd").and_then(|cwd| cwd.split(['/', '\\']).rfind(|part| !part.is_empty()));
    for part in [folder, field("title"), field("pane_title")]
        .into_iter()
        .flatten()
    {
        if !parts.iter().any(|said| said == part) {
            parts.push(part.to_owned());
        }
    }
    Some(parts.join(" \u{b7} "))
}

fn extract_desktop_or_video_preview(
    locale: &str,
    day: &str,
    stream: &str,
    key: &str,
    files: &[std::path::PathBuf],
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
) {
    for path in files {
        if lines.len() >= max_lines {
            break;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let rel = format!("{day}/{stream}/{key}/{name}");
        let (family, modality) = if name.ends_with("_desktop_activity.jsonl") {
            (Family::DesktopActivity, "desktop_activity")
        } else if name.ends_with("_protected_video.jsonl") {
            (Family::ProtectedVideo, "protected_video")
        } else {
            continue;
        };
        let Some(prefix) = read_bounded_prefix(path) else {
            continue;
        };
        let body = if prefix.truncated {
            match prefix.text.rfind('\n') {
                Some(pos) => &prefix.text[..pos],
                None => continue,
            }
        } else {
            prefix.text.as_str()
        };
        let produced = produce_chunks_for_locale(family, &rel, body, ENGLISH);
        if family == Family::DesktopActivity {
            // Whether the computer was in use matters only when nothing says what was open.
            let (states, open): (Vec<_>, Vec<_>) = produced
                .chunks
                .iter()
                .filter_map(|chunk| chunk.source.as_ref())
                .filter(|source| {
                    source
                        .get("kind")
                        .is_some_and(|kind| kind != "availability")
                })
                .partition(|source| source.get("kind").is_some_and(|kind| kind == "activity"));
            let shown = if open.is_empty() { states } else { open };
            for source in shown {
                let Some(line) = desktop_activity_line(locale, source) else {
                    continue;
                };
                push_unique_line(
                    lines,
                    max_lines,
                    PreviewLine {
                        text: clean_line(&line),
                        provenance: "recorded",
                        modality: modality.to_owned(),
                        offset_sec: None,
                        clock: None,
                        tab: Some("transcript"),
                    },
                );
            }
            continue;
        }
        for chunk in produced.chunks {
            if lines.len() >= max_lines {
                break;
            }
            for raw_line in chunk.content.lines() {
                if lines.len() >= max_lines {
                    break;
                }
                let cleaned = clean_line(raw_line.trim_start_matches(['#', '-', '*', ' ']));
                if !cleaned.is_empty() {
                    push_unique_line(
                        lines,
                        max_lines,
                        PreviewLine {
                            text: cleaned,
                            provenance: "recorded",
                            modality: modality.to_owned(),
                            offset_sec: None,
                            clock: None,
                            tab: Some("transcript"),
                        },
                    );
                }
            }
        }
    }
}

fn extract_calendar_preview(
    files: &[std::path::PathBuf],
    max_lines: usize,
    lines: &mut Vec<PreviewLine>,
) {
    for path in files {
        if lines.len() >= max_lines {
            break;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with("calendar_") || !name.ends_with(".jsonl") {
            continue;
        }
        let Some(prefix) = read_bounded_prefix(path) else {
            continue;
        };
        let body = if prefix.truncated {
            match prefix.text.rfind('\n') {
                Some(pos) => &prefix.text[..pos],
                None => continue,
            }
        } else {
            prefix.text.as_str()
        };
        for raw_line in body.lines() {
            if lines.len() >= max_lines {
                break;
            }
            if let Ok(note) = parse_calendar_note(raw_line) {
                let rendered = render_calendar_note(&note, &OwnerAddresses::NONE);
                let text = rendered
                    .lines()
                    .map(clean_line)
                    .find(|line| !line.is_empty())
                    .unwrap_or_default();
                if !text.is_empty() {
                    push_unique_line(
                        lines,
                        max_lines,
                        PreviewLine {
                            text,
                            provenance: "recorded",
                            modality: "calendar".to_owned(),
                            offset_sec: None,
                            clock: None,
                            tab: Some("transcript"),
                        },
                    );
                }
            }
        }
    }
}
