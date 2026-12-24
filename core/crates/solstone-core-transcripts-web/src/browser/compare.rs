// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded cross-day same-interval comparison (`GET /app/transcripts/api/browser/compare/{day}`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path as RoutePath, Query, State};
use axum::response::{IntoResponse, Response};
use jiff::civil::Date;
use jiff::{Span, Timestamp};
use serde::{Deserialize, Serialize};
use solstone_core_convey_http::{coalesce::ResponseLocale, window_catalog::response_locale};
use solstone_core_format::segment::segment_start_and_end_seconds;
use solstone_core_location::DayBeside;
use solstone_core_system_health::{
    FilesystemSegmentSource, HealthError, SegmentSource, scan_day_with_location,
};

use crate::attach::{attach_folder_summaries, normalize_markdown_only_segments};
use crate::browser::cache::get_cached_day;
use crate::browser::day::{
    attach_browser_conversations, classify_timing, discover_visual, key_timing,
};
use crate::browser::preview::extract_segment_preview;
use crate::browser::{
    BrowserSegment, HourVisual, has_ambiguous_named_default, invalid_request_value,
    is_library_photos_stream, overlaps_interval, parse_bool_flag, thumb_url_for,
    valid_browser_stream, valid_calendar_day,
};
use crate::day::{from_native, invalid_day};
use crate::{AppState, TranscriptError};

const MAX_COMPARE_DAYS: usize = 14;
const MAX_CUES_PER_DAY: usize = 2;

#[derive(Debug, Deserialize)]
pub(crate) struct CompareQuery {
    from_min: Option<String>,
    to_min: Option<String>,
    stream: Option<String>,
    days: Option<String>,
    include_location: Option<String>,
}

struct ParsedCompareQuery {
    from_min: u32,
    to_min: u32,
    stream: Option<String>,
    explicit_days: Option<Vec<String>>,
    include_location: bool,
}

#[derive(Serialize)]
struct CompareCue {
    stream: String,
    key: String,
    start_sec: u32,
    text: String,
    provenance: &'static str,
    modality: String,
}

#[derive(Serialize)]
struct CompareDay {
    day: String,
    count: usize,
    streams: Vec<String>,
    visual: Option<HourVisual>,
    cues: Vec<CompareCue>,
}

#[derive(Serialize)]
struct CompareResponse {
    anchor_day: String,
    from_min: u32,
    to_min: u32,
    stream: Option<String>,
    days: Vec<CompareDay>,
}

pub(crate) async fn compare(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
    query: Result<Query<CompareQuery>, QueryRejection>,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_calendar_day(&day) {
        return invalid_day(locale);
    }
    let Query(raw_query) = match query {
        Ok(q) => q,
        Err(err) => return invalid_request_value(locale, err.body_text()),
    };
    let parsed = match parse_compare_query(&raw_query) {
        Ok(p) => p,
        Err(detail) => return invalid_request_value(locale, detail),
    };
    let now = state.clock.now();
    let journal_root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsBrowserCompare,
        move || match build_compare_response(locale, &journal_root, &day, now, parsed) {
            Ok(resp) => Json(resp).into_response(),
            Err(error) => error.response(locale),
        },
    )
    .await
}

fn parse_compare_query(raw: &CompareQuery) -> Result<ParsedCompareQuery, String> {
    let from_min = raw
        .from_min
        .as_deref()
        .ok_or_else(|| "from_min is required".to_owned())?
        .parse::<u32>()
        .map_err(|_| "from_min must be an integer 0..=1439".to_owned())?;
    let to_min = raw
        .to_min
        .as_deref()
        .ok_or_else(|| "to_min is required".to_owned())?
        .parse::<u32>()
        .map_err(|_| "to_min must be an integer 1..=1440".to_owned())?;
    if from_min > 1439 || to_min == 0 || to_min > 1440 || to_min <= from_min {
        return Err("invalid from_min/to_min interval".to_owned());
    }
    let stream = match raw.stream.as_deref() {
        None | Some("") => None,
        Some(s) => {
            if !valid_browser_stream(s) {
                return Err("invalid stream filter".to_owned());
            }
            Some(s.to_owned())
        }
    };
    let include_location =
        parse_bool_flag(raw.include_location.as_deref(), true).map_err(|e| e.to_owned())?;

    let explicit_days = match raw.days.as_deref() {
        None => None,
        Some(raw_days) => {
            let mut list = Vec::new();
            let mut seen = BTreeSet::new();
            for part in raw_days.split(',') {
                let d = part.trim();
                if d.is_empty() || !valid_calendar_day(d) {
                    return Err("days must be comma-separated YYYYMMDD calendar dates".to_owned());
                }
                if seen.insert(d.to_owned()) {
                    list.push(d.to_owned());
                }
            }
            if list.is_empty() || list.len() > MAX_COMPARE_DAYS {
                return Err(format!("days must specify 1..={MAX_COMPARE_DAYS} dates"));
            }
            Some(list)
        }
    };

    Ok(ParsedCompareQuery {
        from_min,
        to_min,
        stream,
        explicit_days,
        include_location,
    })
}

/// The days of the week `anchor_day` is in, Sunday first, through today.
fn default_week_days(anchor_day: &str, owner_today: &str) -> Vec<String> {
    let Some(anchor) = solstone_core_time::parse_day(anchor_day) else {
        return vec![anchor_day.to_owned()];
    };
    let into_week = i64::from(anchor.weekday().to_sunday_zero_offset());
    let Ok(sunday) = anchor.checked_sub(Span::new().days(into_week)) else {
        return vec![anchor_day.to_owned()];
    };
    let mut days = Vec::with_capacity(7);
    for offset in 0i64..7 {
        if let Ok(date) = sunday.checked_add(Span::new().days(offset)) {
            let key = solstone_core_time::day_key(date);
            if key.as_str() <= owner_today || key == anchor_day {
                days.push(key);
            }
        }
    }
    days
}

fn build_compare_response(
    locale: &str,
    journal_root: &Path,
    anchor_day: &str,
    now: Timestamp,
    query: ParsedCompareQuery,
) -> Result<CompareResponse, TranscriptError> {
    let owner_today = solstone_core_journal_config::owner_day(journal_root, now);
    let target_days = query
        .explicit_days
        .unwrap_or_else(|| default_week_days(anchor_day, &owner_today));
    let from_sec = query.from_min * 60;
    let to_sec = query.to_min * 60;
    let owner_tz = solstone_core_journal_config::owner_zone(journal_root);

    let mut days = Vec::with_capacity(target_days.len());
    for target_day in target_days {
        let day_result = build_compare_day(
            locale,
            journal_root,
            &target_day,
            from_sec,
            to_sec,
            query.stream.as_deref(),
            query.include_location,
            &owner_tz,
            now,
        )?;
        days.push(day_result);
    }

    Ok(CompareResponse {
        anchor_day: anchor_day.to_owned(),
        from_min: query.from_min,
        to_min: query.to_min,
        stream: query.stream,
        days,
    })
}

struct VecSegmentSource(Vec<solstone_core_journal_io::Segment>);

impl SegmentSource for VecSegmentSource {
    fn segments(
        &self,
        _journal: &Path,
        _day: &str,
    ) -> Result<Vec<solstone_core_journal_io::Segment>, HealthError> {
        Ok(self.0.clone())
    }
}

/// True when a segment directory holds a potentially timed written conversation
/// whose `first_sent_at`/`last_sent_at` can place it in a different window than
/// its directory key (e.g., `000000_0`). Note `claude_code_transcript.jsonl` and
/// `codex_transcript.jsonl` are recognized in any named stream.
fn may_hold_timed_conversation(dir: &Path, stream: &str) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    let native_chat_stream = matches!(stream, "import.chatgpt" | "import.claude" | "import.gemini");
    entries.flatten().any(|entry| {
        let Some(name) = entry.file_name().into_string().ok() else {
            return false;
        };
        matches!(
            name.as_str(),
            "claude_code_transcript.jsonl"
                | "codex_transcript.jsonl"
                | "conversation_transcript.jsonl"
        ) || (native_chat_stream && name == "imported_audio.jsonl")
    })
}

#[allow(clippy::too_many_arguments)]
fn build_compare_day(
    locale: &str,
    journal_root: &Path,
    day: &str,
    from_sec: u32,
    to_sec: u32,
    stream_filter: Option<&str>,
    include_location: bool,
    owner_tz: &jiff::tz::TimeZone,
    now: Timestamp,
) -> Result<CompareDay, TranscriptError> {
    if has_ambiguous_named_default(journal_root, day).map_err(TranscriptError::display)? {
        return Err(TranscriptError::display(format!(
            "ambiguous _default directory under chronicle/{day}"
        )));
    }
    let day_date = solstone_core_time::parse_day(day)
        .ok_or_else(|| TranscriptError::display(format!("invalid day {day}")))?;

    // Fast path: reuse a warm validated DayOverview cache entry when available.
    if let Some(overview) = get_cached_day(journal_root, day) {
        let matched: Vec<&BrowserSegment> = overview
            .segments
            .iter()
            .filter(|seg| {
                if seg.timing == "date_only" {
                    return false;
                }
                if !include_location && seg.location_only {
                    return false;
                }
                if let Some(sf) = stream_filter
                    && seg.stream != sf
                {
                    return false;
                }
                let (Some(s), Some(e)) = (seg.start_sec, seg.end_sec) else {
                    return false;
                };
                overlaps_interval(s, e, from_sec, to_sec)
            })
            .collect();
        return Ok(summarize_compare_day(
            locale,
            journal_root,
            day,
            day_date,
            owner_tz,
            now,
            &matched,
        ));
    }

    // Cold path: pre-filter segment directories by key overlap (plus timed
    // conversation fallback) before scanning segment contents.
    let day_path = journal_root.join("chronicle").join(day);
    if !day_path.is_dir() {
        return Ok(CompareDay {
            day: day.to_owned(),
            count: 0,
            streams: Vec::new(),
            visual: None,
            cues: Vec::new(),
        });
    }

    let all_segments = FilesystemSegmentSource
        .segments(journal_root, day)
        .map_err(TranscriptError::health)?;
    let mut candidates = Vec::new();
    for seg in all_segments {
        let identity = seg.record_identity().map_err(TranscriptError::health)?;
        if let Some(sf) = stream_filter
            && identity.stream != sf
        {
            continue;
        }
        let raw_name = seg.name().to_str().ok_or_else(|| {
            TranscriptError::health(
                solstone_core_system_health::HealthError::UnrepresentableSegment {
                    path: seg.path().to_path_buf(),
                },
            )
        })?;
        let Some((times, end_seconds)) = segment_start_and_end_seconds(raw_name) else {
            continue;
        };
        let start_sec =
            u32::from(times.hour) * 3_600 + u32::from(times.minute) * 60 + u32::from(times.second);
        let end_sec = (end_seconds.min(86_399) as u32).max(start_sec);
        if overlaps_interval(start_sec, end_sec, from_sec, to_sec)
            || may_hold_timed_conversation(seg.path(), identity.stream)
        {
            candidates.push(seg);
        }
    }

    if candidates.is_empty() {
        return Ok(CompareDay {
            day: day.to_owned(),
            count: 0,
            streams: Vec::new(),
            visual: None,
            cues: Vec::new(),
        });
    }

    let scan = scan_day_with_location(&VecSegmentSource(candidates), journal_root, day, now)
        .map_err(TranscriptError::health)?;

    let mut private_suppressed = BTreeSet::<(String, String)>::new();
    let mut visible = Vec::with_capacity(scan.segments.len());
    for seg in scan.segments {
        let dir =
            crate::segment_media::physical_segment_dir(journal_root, day, &seg.stream, &seg.key);
        if !matches!(
            solstone_core_segment::owner_deletion_state(&dir),
            Ok(solstone_core_segment::OwnerDeletionState::Live)
        ) {
            continue;
        }
        if is_library_photos_stream(journal_root, &seg.stream)
            && solstone_core_segment::photo_observation::library_photo_is_private(&dir)
        {
            if crate::segment_media::has_independent_recording(&dir) {
                private_suppressed.insert((seg.stream.clone(), seg.key.clone()));
            } else {
                continue;
            }
        }
        visible.push(from_native(journal_root, day, seg));
    }

    for seg in &mut visible {
        let is_suppressed = private_suppressed.contains(&(seg.stream.clone(), seg.key.clone()));
        if is_suppressed {
            seg.types.retain(|kind| kind != "image");
            seg.data_state.remove("image");
        } else {
            normalize_markdown_only_segments(journal_root, day, std::slice::from_mut(seg), true);
        }
    }
    attach_browser_conversations(journal_root, day, &mut visible);
    attach_folder_summaries(journal_root, day, &mut visible);
    crate::day::attach_social_summaries(journal_root, day, &mut visible);

    let mut browser_segments: Vec<BrowserSegment> = Vec::new();
    for seg in visible {
        let (timing, start, end, start_sec, end_sec) = classify_timing(&seg, day_date, owner_tz);
        if timing == "date_only" {
            continue;
        }
        let (Some(s), Some(e)) = (start_sec, end_sec) else {
            continue;
        };
        if !overlaps_interval(s, e, from_sec, to_sec) {
            continue;
        }
        let suppressed_photo = private_suppressed.contains(&(seg.stream.clone(), seg.key.clone()));
        let dir =
            crate::segment_media::physical_segment_dir(journal_root, day, &seg.stream, &seg.key);
        let visual = if suppressed_photo {
            None
        } else {
            discover_visual(
                journal_root,
                day,
                &seg.stream,
                &seg.key,
                &dir,
                &seg.types,
                seg.folder.as_ref(),
            )
        };
        browser_segments.push(BrowserSegment {
            key: seg.key,
            stream: seg.stream,
            stream_layout: seg.stream_layout,
            timing,
            start,
            end,
            start_sec: Some(s),
            end_sec: Some(e),
            types: seg.types,
            data_state: seg.data_state,
            think: None,
            processing_reason_code: BTreeMap::new(),
            capture_zone: None,
            item: seg.item,
            conversation_items: seg.conversation_items,
            folder: seg.folder,
            transaction_timing: seg.transaction_timing,
            social_item: seg.social_item,
            location_only: false,
            holds_location: false,
            location_readings: None,
            place: None,
            visual,
            private_photo_suppressed: suppressed_photo,
        });
    }

    if include_location {
        for loc in scan.location_only {
            let dir = crate::segment_media::physical_segment_dir(
                journal_root,
                day,
                &loc.stream,
                &loc.key,
            );
            if !matches!(
                solstone_core_segment::owner_deletion_state(&dir),
                Ok(solstone_core_segment::OwnerDeletionState::Live)
            ) {
                continue;
            }
            let (s, e, timing) = key_timing(&loc.key);
            if !overlaps_interval(s, e, from_sec, to_sec) {
                continue;
            }
            browser_segments.push(BrowserSegment {
                key: loc.key,
                stream: loc.stream,
                stream_layout: loc.stream_layout.as_str(),
                timing,
                start: loc.start,
                end: loc.end,
                start_sec: Some(s),
                end_sec: Some(e),
                types: vec!["location".to_owned()],
                data_state: BTreeMap::from([("location".to_owned(), "analyzed".to_owned())]),
                think: None,
                processing_reason_code: BTreeMap::new(),
                capture_zone: None,
                item: None,
                conversation_items: Vec::new(),
                folder: None,
                transaction_timing: None,
                social_item: None,
                location_only: true,
                holds_location: true,
                location_readings: None,
                place: None,
                visual: None,
                private_photo_suppressed: false,
            });
        }
    }

    browser_segments.sort_by(|a, b| {
        a.start_sec
            .cmp(&b.start_sec)
            .then_with(|| a.stream.cmp(&b.stream))
            .then_with(|| a.key.cmp(&b.key))
    });

    let refs: Vec<&BrowserSegment> = browser_segments.iter().collect();
    Ok(summarize_compare_day(
        locale,
        journal_root,
        day,
        day_date,
        owner_tz,
        now,
        &refs,
    ))
}

fn summarize_compare_day(
    locale: &str,
    journal_root: &Path,
    day: &str,
    day_date: Date,
    owner_tz: &jiff::tz::TimeZone,
    now: Timestamp,
    matched: &[&BrowserSegment],
) -> CompareDay {
    let mut streams = BTreeSet::new();
    let mut visual: Option<HourVisual> = None;
    let mut cues: Vec<CompareCue> = Vec::new();
    let mut cue_streams = BTreeSet::<String>::new();
    let mut cue_texts = BTreeSet::<String>::new();
    let mut lazy_beside: Option<DayBeside> = None;

    for seg in matched {
        streams.insert(seg.stream.clone());
        if visual.is_none()
            && let Some(vis) = &seg.visual
        {
            visual = Some(HourVisual {
                stream: seg.stream.clone(),
                key: seg.key.clone(),
                kind: vis.kind,
                file: vis.file.clone(),
                thumb_url: thumb_url_for(day, &seg.stream, &seg.key, &vis.file, 160),
                raw_url: vis.raw_url.clone(),
            });
        }
    }

    // Extract at most 2 short text cues from distinct non-photo streams,
    // deduplicating identical cue text (for example two devices recording the
    // same location in the same window).
    for seg in matched {
        if cues.len() >= MAX_CUES_PER_DAY {
            break;
        }
        let is_pure_photo = !seg.types.is_empty()
            && seg.types.iter().all(|t| t == "image")
            && seg.conversation_items.is_empty()
            && seg.folder.is_none();
        if is_pure_photo || cue_streams.contains(&seg.stream) {
            continue;
        }
        let extracted = extract_segment_preview(
            locale,
            journal_root,
            day,
            day_date,
            owner_tz,
            now,
            seg,
            1,
            &mut lazy_beside,
        );
        if let Some(first_line) = extracted.lines.into_iter().next() {
            let normalized = first_line.text.trim().to_lowercase();
            if normalized.is_empty() || !cue_texts.insert(normalized) {
                continue;
            }
            cue_streams.insert(seg.stream.clone());
            cues.push(CompareCue {
                stream: seg.stream.clone(),
                key: seg.key.clone(),
                start_sec: seg.start_sec.unwrap_or(0),
                text: first_line.text,
                provenance: first_line.provenance,
                modality: first_line.modality,
            });
        }
    }

    CompareDay {
        day: day.to_owned(),
        count: matched.len(),
        streams: streams.into_iter().collect(),
        visual,
        cues,
    }
}
