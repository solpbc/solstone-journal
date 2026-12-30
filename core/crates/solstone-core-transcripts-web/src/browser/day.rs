// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Single-pass day structural overview (`GET /app/transcripts/api/browser/day/{day}`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::{Path as RoutePath, State};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use serde_json::Value;
use solstone_core_convey_http::{coalesce::ResponseLocale, window_catalog::response_locale};
use solstone_core_format::segment::segment_start_and_end_seconds;
use solstone_core_location::DayBeside;
use solstone_core_processing_record::{MediaKind, media_kind};
use solstone_core_system_health::{
    DaySegment, EnumeratedSegmentDir, FilesystemSegmentSource, LocationOnlySegment,
    UnreadableSegmentDir, scan_day_with_location, scan_day_with_location_partial,
};

use crate::attach::{
    FolderSegmentSummary, TranscriptSegment, attach_folder_summaries,
    attach_processing_reason_codes, attach_think_to_segments, normalize_markdown_only_segments,
};
use crate::browser::cache::{compute_day_fingerprint, get_cached_day, put_cached_day};
use crate::browser::preview::location_words;
use crate::browser::{
    BrowserSegment, DayOverview, HourBucket, HourVisual, PHOTO_GROUP_GAP_SECS, PhotoGroup,
    PhotoGroupMember, SegmentCaptureZone, SourceSummary, UnreadableRecording, VisualRef,
    format_hhmm, has_ambiguous_named_default, is_library_photos_stream, overlaps_interval,
    raw_url_for, thumb_url_for, valid_calendar_day,
};
use crate::day::{from_native, invalid_day};
use crate::{AppState, TranscriptError};

pub(crate) async fn day(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_calendar_day(&day) {
        return invalid_day(locale);
    }
    let now = state.clock.now();
    let journal_root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsBrowserDay,
        move || match build_or_get_day_overview_for_memories(&journal_root, &day, now) {
            Ok(overview) => {
                Json(with_places(&journal_root, &day, locale, overview).as_ref()).into_response()
            }
            Err(error) => error.response(locale),
        },
    )
    .await
}

pub(crate) fn build_or_get_day_overview(
    journal_root: &Path,
    day: &str,
    now: Timestamp,
) -> Result<Arc<DayOverview>, TranscriptError> {
    build_or_get_day_overview_with_policy(journal_root, day, now, false)
}

pub(crate) fn build_or_get_day_overview_for_memories(
    journal_root: &Path,
    day: &str,
    now: Timestamp,
) -> Result<Arc<DayOverview>, TranscriptError> {
    build_or_get_day_overview_with_policy(journal_root, day, now, true)
}

fn build_or_get_day_overview_with_policy(
    journal_root: &Path,
    day: &str,
    now: Timestamp,
    allow_partial: bool,
) -> Result<Arc<DayOverview>, TranscriptError> {
    if has_ambiguous_named_default(journal_root, day).map_err(|err| {
        TranscriptError::display(sanitize_journal_error(journal_root, &err.to_string()))
    })? {
        return Err(TranscriptError::display(format!(
            "ambiguous _default directory under chronicle/{day}"
        )));
    }
    if let Some(cached) = get_cached_day(journal_root, day) {
        return Ok(cached);
    }
    // Snapshot the full day + external-dependency fingerprint before scanning so a
    // concurrent mutation mid-scan can never pin a stale overview under a post-mutation fingerprint.
    let pre_fp = compute_day_fingerprint(journal_root, day);
    let mut overview = build_day_overview(journal_root, day, now, allow_partial)?;
    let post_fp = compute_day_fingerprint(journal_root, day);
    overview.revision = post_fp.revision.clone();
    let arc = Arc::new(overview);
    if !arc.has_analyzing && arc.unreadable.is_empty() && pre_fp == post_fp {
        put_cached_day(journal_root, day, post_fp, Arc::clone(&arc));
    }
    Ok(arc)
}

/// The day with each location entry's place in `locale`. The cached day holds no
/// place: hiding one, showing it again or changing language takes effect at the
/// next read.
fn with_places(
    journal_root: &Path,
    day: &str,
    locale: &str,
    overview: Arc<DayOverview>,
) -> Arc<DayOverview> {
    if !overview.segments.iter().any(|seg| seg.location_only) {
        return overview;
    }
    let beside = DayBeside::read_in(journal_root, day, locale);
    let mut named = DayOverview::clone(&overview);
    for seg in named.segments.iter_mut().filter(|seg| seg.location_only) {
        let span = (seg.start_sec.unwrap_or(0), seg.end_sec.unwrap_or(0));
        seg.place = location_words(&beside, (&seg.stream, &seg.key), span);
    }
    Arc::new(named)
}

pub(crate) fn is_live_segment(dir: &Path) -> bool {
    matches!(
        solstone_core_segment::owner_deletion_state(dir),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    )
}

/// Filter tombstoned/staged segments and private library photos, normalize
/// non-suppressed segments, and attach browser conversation, folder, and social
/// summaries shared by Day and cold comparison.
pub(crate) fn prepare_visible_browser_segments(
    journal_root: &Path,
    day: &str,
    scan_segments: Vec<DaySegment>,
) -> (Vec<TranscriptSegment>, Vec<bool>) {
    let mut segments = Vec::with_capacity(scan_segments.len());
    let mut private_photo_suppressed = Vec::with_capacity(scan_segments.len());
    for seg in scan_segments {
        let dir =
            crate::segment_media::physical_segment_dir(journal_root, day, &seg.stream, &seg.key);
        if !is_live_segment(&dir) {
            continue;
        }
        let mut suppressed = false;
        if is_library_photos_stream(journal_root, &seg.stream)
            && solstone_core_segment::photo_observation::library_photo_is_private(&dir)
        {
            if crate::segment_media::has_independent_recording(&dir) {
                suppressed = true;
            } else {
                continue;
            }
        }
        segments.push(from_native(journal_root, day, seg));
        private_photo_suppressed.push(suppressed);
    }

    // Skip `normalize_markdown_only_segments` on private-photo-suppressed segments
    // (it would overwrite pending `audio` state with `"image"`), and strip any
    // residual `"image"` metadata from private composites so nothing leaks.
    for (seg, &suppressed) in segments.iter_mut().zip(&private_photo_suppressed) {
        if suppressed {
            seg.types.retain(|kind| kind != "image");
            seg.data_state.remove("image");
        } else {
            normalize_markdown_only_segments(journal_root, day, std::slice::from_mut(seg), true);
        }
    }
    attach_browser_conversations(journal_root, day, &mut segments);
    attach_folder_summaries(journal_root, day, &mut segments);
    crate::day::attach_social_summaries(journal_root, day, &mut segments);

    (segments, private_photo_suppressed)
}

pub(crate) fn build_ordinary_browser_segment(
    journal_root: &Path,
    day: &str,
    dir: &Path,
    seg: TranscriptSegment,
    timing: (&'static str, String, String, Option<u32>, Option<u32>),
    suppressed_photo: bool,
) -> BrowserSegment {
    let (timing, start, end, start_sec, end_sec) = timing;
    let visual = (!suppressed_photo)
        .then(|| {
            discover_visual(
                journal_root,
                day,
                &seg.stream,
                &seg.key,
                dir,
                &seg.types,
                seg.folder.as_ref(),
            )
        })
        .flatten();
    BrowserSegment {
        key: seg.key,
        stream: seg.stream,
        stream_layout: seg.stream_layout,
        timing,
        start,
        end,
        start_sec,
        end_sec,
        types: seg.types,
        data_state: seg.data_state,
        think: seg.think,
        processing_reason_code: seg.processing_reason_code,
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
    }
}

pub(crate) fn build_location_only_browser_segment(
    loc: LocationOnlySegment,
    start_sec: u32,
    end_sec: u32,
    timing: &'static str,
) -> BrowserSegment {
    BrowserSegment {
        key: loc.key,
        stream: loc.stream,
        stream_layout: loc.stream_layout.as_str(),
        timing,
        start: loc.start,
        end: loc.end,
        start_sec: Some(start_sec),
        end_sec: Some(end_sec),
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
    }
}

pub(crate) fn sanitize_journal_error(journal_root: &Path, raw: &str) -> String {
    const MAX_LEN: usize = 512;
    let mut roots = Vec::<String>::new();
    let mut push_root = |path: &Path| {
        let raw_s = path.to_string_lossy();
        if raw_s.is_empty() {
            return;
        }
        for variant in [
            raw_s.as_ref().to_owned(),
            raw_s.replace('\\', "/"),
            raw_s.replace('/', "\\"),
        ] {
            let trimmed = variant.trim_end_matches(['/', '\\']).to_owned();
            if trimmed.is_empty() {
                continue;
            }
            if !roots.contains(&trimmed) {
                roots.push(trimmed.clone());
            }
            if let Some(stripped) = trimmed
                .strip_prefix(r"\\?\")
                .or_else(|| trimmed.strip_prefix("//?/"))
            {
                let stripped = stripped.to_owned();
                if !stripped.is_empty() && !roots.contains(&stripped) {
                    roots.push(stripped);
                }
            } else {
                let ext_win = format!(r"\\?\{trimmed}");
                if !roots.contains(&ext_win) {
                    roots.push(ext_win);
                }
                let ext_fwd = format!("//?/{}", trimmed.replace('\\', "/"));
                if !roots.contains(&ext_fwd) {
                    roots.push(ext_fwd);
                }
            }
        }
    };
    push_root(journal_root);
    if let Ok(canon) = fs::canonicalize(journal_root) {
        push_root(&canon);
    }
    roots.sort_by_key(|r| std::cmp::Reverse(r.len()));

    let mut text = raw.to_owned();
    for root in &roots {
        for sep in ['/', '\\'] {
            let with_sep = format!("{root}{sep}");
            if text.contains(&with_sep) {
                text = text.replace(&with_sep, "");
            }
        }
        if text.contains(root.as_str()) {
            text = text.replace(root.as_str(), "");
        }
    }

    let mut cleaned = String::with_capacity(text.len().min(MAX_LEN));
    let mut last_was_space = false;
    for ch in text.chars() {
        let mapped = if matches!(ch, '\r' | '\n' | '\t') {
            Some(' ')
        } else if ch.is_control() {
            None
        } else {
            Some(ch)
        };
        let Some(c) = mapped else {
            continue;
        };
        if c == ' ' {
            if cleaned.is_empty() || last_was_space {
                continue;
            }
            last_was_space = true;
        } else {
            last_was_space = false;
        }
        if cleaned.len() + c.len_utf8() > MAX_LEN {
            break;
        }
        cleaned.push(c);
    }
    cleaned.trim_end().to_owned()
}

fn journal_relative_segment_path(
    day: &str,
    stream: &str,
    stream_layout: solstone_core_journal_io::SegmentLayout,
    key: &str,
) -> String {
    match stream_layout {
        solstone_core_journal_io::SegmentLayout::Direct => format!("chronicle/{day}/{key}"),
        solstone_core_journal_io::SegmentLayout::Named => {
            format!("chronicle/{day}/{stream}/{key}")
        }
    }
}

fn format_unreadable_hard_error(entry: &UnreadableRecording) -> TranscriptError {
    if entry.error.is_empty() {
        TranscriptError::health(format!("failed to read directory {}", entry.path))
    } else {
        TranscriptError::health(format!(
            "failed to read directory {}: {}",
            entry.path, entry.error
        ))
    }
}

/// Fail closed whenever a partial day has ambiguous privacy, stream binding,
/// or deletion state across any enumerated directory (unreadable or readable).
fn verify_partial_day_boundaries(
    journal_root: &Path,
    day: &str,
    unreadable: &[UnreadableSegmentDir],
    readable_enumerated: &[EnumeratedSegmentDir],
) -> Result<Vec<UnreadableRecording>, TranscriptError> {
    let mut stream_is_photos = BTreeMap::<String, bool>::new();
    let mut check_stream_photos = |stream: &str,
                                   layout: solstone_core_journal_io::SegmentLayout|
     -> Result<bool, TranscriptError> {
        if stream.eq_ignore_ascii_case(solstone_core_segment::PHOTOS_SOURCE) {
            return Ok(true);
        }
        if layout == solstone_core_journal_io::SegmentLayout::Direct {
            return Ok(false);
        }
        if let Some(&cached) = stream_is_photos.get(stream) {
            return Ok(cached);
        }
        let is_photos = solstone_core_segment::bound_stream_source(journal_root, stream)
            .map_err(|err| {
                TranscriptError::display(sanitize_journal_error(journal_root, &err.to_string()))
            })?
            .is_some_and(|src| src.eq_ignore_ascii_case(solstone_core_segment::PHOTOS_SOURCE));
        stream_is_photos.insert(stream.to_owned(), is_photos);
        Ok(is_photos)
    };

    let mut records = Vec::with_capacity(unreadable.len());
    for entry in unreadable {
        let rel_path =
            journal_relative_segment_path(day, &entry.stream, entry.stream_layout, &entry.key);
        let record = UnreadableRecording {
            stream: entry.stream.clone(),
            key: entry.key.clone(),
            path: rel_path,
            error: sanitize_journal_error(journal_root, &entry.message),
        };
        if check_stream_photos(&entry.stream, entry.stream_layout)? {
            return Err(format_unreadable_hard_error(&record));
        }
        records.push(record);
    }

    for entry in readable_enumerated {
        let deletion_state =
            solstone_core_segment::owner_deletion_state(&entry.path).map_err(|err| {
                TranscriptError::display(sanitize_journal_error(journal_root, &err.to_string()))
            })?;
        let is_photos = check_stream_photos(&entry.stream, entry.stream_layout)?;
        if deletion_state == solstone_core_segment::OwnerDeletionState::Live && is_photos {
            solstone_core_segment::photo_observation::library_photo_privacy(&entry.path).map_err(
                |err| {
                    TranscriptError::display(sanitize_journal_error(journal_root, &err.to_string()))
                },
            )?;
        }
    }

    Ok(records)
}

fn build_day_overview(
    journal_root: &Path,
    day: &str,
    now: Timestamp,
    allow_partial: bool,
) -> Result<DayOverview, TranscriptError> {
    let (scan, unreadable) = if allow_partial {
        let partial =
            scan_day_with_location_partial(&FilesystemSegmentSource, journal_root, day, now)
                .map_err(|err| {
                    TranscriptError::health(sanitize_journal_error(journal_root, &err.to_string()))
                })?;
        let unreadable = if partial.unreadable.is_empty() {
            Vec::new()
        } else {
            verify_partial_day_boundaries(
                journal_root,
                day,
                &partial.unreadable,
                &partial.readable_enumerated,
            )?
        };
        (partial.scan, unreadable)
    } else {
        let scan = scan_day_with_location(&FilesystemSegmentSource, journal_root, day, now)
            .map_err(|err| {
                TranscriptError::health(sanitize_journal_error(journal_root, &err.to_string()))
            })?;
        (scan, Vec::new())
    };
    let owner_tz = solstone_core_journal_config::owner_zone(journal_root);
    let owner_timezone = owner_tz
        .iana_name()
        .map(str::to_owned)
        .unwrap_or_else(|| "UTC".to_owned());

    let (mut visible, private_photo_suppressed) =
        prepare_visible_browser_segments(journal_root, day, scan.segments);
    attach_think_to_segments(journal_root, day, &mut visible).map_err(|err| {
        TranscriptError::display(sanitize_journal_error(journal_root, &err.to_string()))
    })?;
    attach_processing_reason_codes(journal_root, day, now, &mut visible);

    let day_date = solstone_core_time::parse_day(day)
        .ok_or_else(|| TranscriptError::display(format!("invalid day {day}")))?;

    let mut segments_with_zones: Vec<(BrowserSegment, Value)> =
        Vec::with_capacity(visible.len() + scan.location_only.len());

    for (seg, suppressed_photo) in visible.into_iter().zip(private_photo_suppressed) {
        let dir =
            crate::segment_media::physical_segment_dir(journal_root, day, &seg.stream, &seg.key);
        let timing = classify_timing(&seg, day_date, &owner_tz);
        let mut browser_seg =
            build_ordinary_browser_segment(journal_root, day, &dir, seg, timing, suppressed_photo);
        let holds_location = scan
            .holds_location
            .contains(&(browser_seg.stream.clone(), browser_seg.key.clone()));
        let zone_view = read_segment_zone(
            journal_root,
            &dir,
            day,
            &browser_seg.key,
            &owner_tz,
            !suppressed_photo,
        );
        browser_seg.capture_zone = extract_differing_capture_zone(&zone_view);
        browser_seg.holds_location = holds_location;
        browser_seg.location_readings = holds_location
            .then(|| crate::location::location_reading_count(&dir))
            .flatten();
        segments_with_zones.push((browser_seg, zone_view));
    }

    for loc in scan.location_only {
        let dir =
            crate::segment_media::physical_segment_dir(journal_root, day, &loc.stream, &loc.key);
        if !is_live_segment(&dir) {
            continue;
        }
        let (start_sec, end_sec, timing) = key_timing(&loc.key);
        let mut browser_seg = build_location_only_browser_segment(loc, start_sec, end_sec, timing);
        let zone_view =
            read_segment_zone(journal_root, &dir, day, &browser_seg.key, &owner_tz, true);
        browser_seg.capture_zone = extract_differing_capture_zone(&zone_view);
        browser_seg.location_readings = crate::location::location_reading_count(&dir);
        segments_with_zones.push((browser_seg, zone_view));
    }

    // Order timed/moment segments first by (start_sec, stream, key), then
    // date_only segments by (stream, key), keeping zone views aligned so
    // `day.zones.zones` reflects exact chronological first-appearance order.
    segments_with_zones.sort_by(|(left, _), (right, _)| {
        let left_group = u8::from(left.timing == "date_only");
        let right_group = u8::from(right.timing == "date_only");
        left_group
            .cmp(&right_group)
            .then_with(|| left.start_sec.cmp(&right.start_sec))
            .then_with(|| left.stream.cmp(&right.stream))
            .then_with(|| left.key.cmp(&right.key))
    });

    let total_segments = segments_with_zones.len();
    if !unreadable.is_empty() && total_segments == 0 {
        return Err(format_unreadable_hard_error(&unreadable[0]));
    }
    let mut segments = Vec::with_capacity(total_segments);
    let mut zone_views = Vec::with_capacity(total_segments);
    for (seg, zv) in segments_with_zones {
        segments.push(seg);
        zone_views.push(zv);
    }

    let zones_val =
        crate::capture_zone::summarize_day_zones(zone_views.into_iter(), segments.len());
    let zones = (!zones_val.is_null()).then_some(zones_val);
    let waiting_speech = solstone_core_system_health::waiting_speech(
        journal_root,
        segments.iter().map(|segment| {
            (
                crate::segment_media::physical_segment_dir(
                    journal_root,
                    day,
                    &segment.stream,
                    &segment.key,
                ),
                &segment.data_state,
            )
        }),
    );
    let date_only_count = segments.iter().filter(|s| s.timing == "date_only").count();
    let has_location = segments.iter().any(|s| s.holds_location || s.location_only);
    let sources = build_sources(&segments);
    let hours = build_hours(day, &segments);
    let photo_groups = build_photo_groups(day, &segments);
    let has_analyzing = segments
        .iter()
        .any(|s| s.data_state.values().any(|st| st == "analyzing"));

    Ok(DayOverview {
        day: day.to_owned(),
        revision: String::new(),
        owner_timezone,
        zones,
        waiting_speech,
        date_only_count,
        has_location,
        sources,
        hours,
        photo_groups,
        segments,
        unreadable,
        has_analyzing,
    })
}

/// Attach `claude_code_transcript.jsonl` and `codex_transcript.jsonl`
/// conversation metadata for non-`import.*` named streams that classic
/// `normalize_markdown_only_segments` skips.
fn attach_browser_conversations(
    journal_root: &Path,
    day: &str,
    segments: &mut [TranscriptSegment],
) {
    for segment in segments {
        if !segment.conversation_items.is_empty()
            || segment.stream.starts_with("import.")
            || is_library_photos_stream(journal_root, &segment.stream)
            || crate::segment_media::holds_obsidian_notes(journal_root, &segment.stream)
                .unwrap_or(false)
        {
            continue;
        }
        let directory = crate::segment_media::physical_segment_dir(
            journal_root,
            day,
            &segment.stream,
            &segment.key,
        );
        let relative = crate::segment_media::segment_rel(day, &segment.stream, &segment.key);
        for name in ["claude_code_transcript.jsonl", "codex_transcript.jsonl"] {
            if directory.join(name).is_file()
                && let Some(item) = solstone_core_format::content::conversation::conversation_item(
                    journal_root,
                    &relative,
                    name,
                )
            {
                if let Some(kind @ ("messages" | "conversation")) = item
                    .content_kind
                    .or(item.conversation_state.map(|_| "conversation"))
                    && !segment.data_state.contains_key(kind)
                {
                    segment.types.push(kind.to_owned());
                    segment
                        .data_state
                        .insert(kind.to_owned(), "analyzed".into());
                }
                segment.conversation_items.push(item);
            }
        }
        if !segment.conversation_items.is_empty()
            && !has_genuine_audio_recording(&directory, &segment.conversation_items)
        {
            segment.types.retain(|k| k != "audio");
            segment.data_state.remove("audio");
        }
    }
}

fn has_genuine_audio_recording(
    directory: &Path,
    conversation_items: &[solstone_core_format::content::conversation::ConversationItem],
) -> bool {
    let Ok(entries) = fs::read_dir(directory) else {
        return false;
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .any(|name| {
            let path = directory.join(&name);
            if conversation_items
                .iter()
                .any(|item| item.file == name && item.content_kind != Some("transcripts"))
            {
                return false;
            }
            name == solstone_core_format::audio_archive::AUDIO_ARCHIVE_PLACEMENT_FILENAME
                || path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .and_then(|ext| media_kind(&ext.to_ascii_lowercase()))
                    == Some(MediaKind::Audio)
                || solstone_core_system_health::is_audio_jsonl(&path)
        })
}

pub(crate) fn key_timing(key: &str) -> (u32, u32, &'static str) {
    let Some((times, end_seconds)) = segment_start_and_end_seconds(key) else {
        return (0, 0, "moment");
    };
    let start_sec =
        u32::from(times.hour) * 3_600 + u32::from(times.minute) * 60 + u32::from(times.second);
    let end_sec = (end_seconds.min(86_399) as u32).max(start_sec);
    let timing = if end_sec > start_sec {
        "span"
    } else {
        "moment"
    };
    (start_sec, end_sec, timing)
}

pub(crate) fn classify_timing(
    seg: &TranscriptSegment,
    day_date: Date,
    owner_tz: &TimeZone,
) -> (&'static str, String, String, Option<u32>, Option<u32>) {
    // A shared summary can include an untimed purchase alongside a real
    // noon purchase. Never offer that summary as evidence at the cursor.
    if matches!(seg.transaction_timing, Some("date_only" | "mixed")) {
        return ("date_only", String::new(), String::new(), None, None);
    }
    // Notes and documents are always date-only (never plotted at 00:00).
    if seg
        .item
        .as_ref()
        .is_some_and(|item| matches!(item.kind, "notes" | "documents"))
    {
        return ("date_only", String::new(), String::new(), None, None);
    }

    // Written or unresolved conversations (without a genuine audio recording).
    let has_recorded_audio = seg.data_state.contains_key("audio");
    if !seg.conversation_items.is_empty() && !has_recorded_audio {
        if let Some((start_sec, end_sec)) =
            derive_conversation_seconds(&seg.conversation_items, day_date, owner_tz)
        {
            let timing = if end_sec > start_sec {
                "span"
            } else {
                "moment"
            };
            return (
                timing,
                format_hhmm(start_sec),
                format_hhmm(end_sec),
                Some(start_sec),
                Some(end_sec),
            );
        }
        return ("date_only", String::new(), String::new(), None, None);
    }

    let (start_sec, end_sec, timing) = key_timing(&seg.key);
    (
        timing,
        seg.start.clone(),
        seg.end.clone(),
        Some(start_sec),
        Some(end_sec),
    )
}

pub(crate) fn derive_conversation_seconds(
    items: &[solstone_core_format::content::conversation::ConversationItem],
    day_date: Date,
    owner_tz: &TimeZone,
) -> Option<(u32, u32)> {
    let day_start = owner_tz
        .to_ambiguous_zoned_datetime(day_date.to_datetime(Time::midnight()))
        .compatible()
        .ok()?
        .timestamp()
        .as_second();
    let next_date = day_date.tomorrow().ok()?;
    let day_end = owner_tz
        .to_ambiguous_zoned_datetime(next_date.to_datetime(Time::midnight()))
        .compatible()
        .ok()?
        .timestamp()
        .as_second();

    let mut min_ts: Option<i64> = None;
    let mut max_ts: Option<i64> = None;
    for item in items {
        if item.untimed == Some(true) || item.content_kind.is_none() {
            continue;
        }
        let first = item
            .first_sent_at
            .as_deref()
            .and_then(|s| s.parse::<Timestamp>().ok())
            .map(|t| t.as_second());
        let last = item
            .last_sent_at
            .as_deref()
            .and_then(|s| s.parse::<Timestamp>().ok())
            .map(|t| t.as_second());
        let shared = item
            .shared_at
            .as_deref()
            .and_then(|s| s.parse::<Timestamp>().ok())
            .map(|t| t.as_second());
        let (s, e) = match (first, last, shared) {
            (Some(a), Some(b), _) => (a.min(b), a.max(b)),
            (Some(a), None, _) => (a, a),
            (None, Some(b), _) => (b, b),
            (None, None, Some(c)) => (c, c),
            (None, None, None) => continue,
        };
        min_ts = Some(min_ts.map_or(s, |cur| cur.min(s)));
        max_ts = Some(max_ts.map_or(e, |cur| cur.max(e)));
    }

    let (min_ts, max_ts) = (min_ts?, max_ts?);
    // Reject spans completely outside `day_date` in `owner_tz`.
    if max_ts < day_start || min_ts >= day_end {
        return None;
    }
    let clamped_start = min_ts.max(day_start);
    let clamped_end = max_ts.min(day_end - 1);
    let start_sec = timestamp_to_day_sec(clamped_start, day_date, owner_tz).unwrap_or(0);
    let end_sec = timestamp_to_day_sec(clamped_end, day_date, owner_tz)
        .unwrap_or(86_399)
        .max(start_sec);
    Some((start_sec, end_sec))
}

fn timestamp_to_day_sec(ts_sec: i64, day_date: Date, owner_tz: &TimeZone) -> Option<u32> {
    let zoned = Timestamp::new(ts_sec, 0)
        .ok()?
        .to_zoned_datetime(owner_tz.clone());
    if zoned.date() < day_date {
        return Some(0);
    }
    if zoned.date() > day_date {
        return Some(86_399);
    }
    let time = zoned.time();
    Some(
        u32::from(time.hour() as u8) * 3_600
            + u32::from(time.minute() as u8) * 60
            + u32::from(time.second() as u8),
    )
}

fn read_segment_zone(
    root: &Path,
    dir: &Path,
    day: &str,
    key: &str,
    owner_tz: &TimeZone,
    allow_image_meta: bool,
) -> Value {
    let has_events = dir.join("events.jsonl").is_file();
    if !allow_image_meta {
        if !has_events {
            return Value::Null;
        }
        let reported = solstone_core_callosum::read_device_ingest_events(dir)
            .ok()
            .and_then(|report| {
                report
                    .records
                    .into_iter()
                    .rev()
                    .find_map(|event| event.reported_zone())
            });
        return crate::capture_zone::capture_zone_view(day, key, reported, owner_tz);
    }
    if !has_events
        && !dir
            .join(solstone_core_format::content::IMAGE_META_FILENAME)
            .is_file()
    {
        return Value::Null;
    }
    crate::capture_zone::capture_zone_view(
        day,
        key,
        solstone_core_callosum::read_reported_zone(root, dir),
        owner_tz,
    )
}

fn extract_differing_capture_zone(view: &Value) -> Option<SegmentCaptureZone> {
    if view.get("differs").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let label = view.get("label").and_then(Value::as_str)?.to_owned();
    let tz = view.get("tz").and_then(Value::as_str).map(str::to_owned);
    let utc_offset_seconds = view
        .get("utc_offset_seconds")
        .and_then(Value::as_i64)
        .and_then(|v| i32::try_from(v).ok());
    Some(SegmentCaptureZone {
        label,
        tz,
        utc_offset_seconds,
    })
}

fn discover_visual(
    journal_root: &Path,
    day: &str,
    stream: &str,
    key: &str,
    dir: &Path,
    types: &[String],
    folder: Option<&FolderSegmentSummary>,
) -> Option<VisualRef> {
    let is_regular = |path: &Path| {
        fs::symlink_metadata(path)
            .ok()
            .is_some_and(|meta| meta.file_type().is_file())
    };

    // 1. Glow camera frames (`glow-*.gframe`).
    if types.iter().any(|t| t == "glow")
        && let Some(glow) = solstone_core_segment::glow::load(dir)
    {
        let analysis = glow.analysis();
        let frames: Vec<&str> = analysis
            .media
            .iter()
            .filter(|item| item.kind != "voice" && is_regular(&dir.join(&item.file)))
            .map(|item| item.file.as_str())
            .collect();
        if let Some(&first) = frames.first() {
            return Some(VisualRef {
                kind: "glow_frame",
                file: first.to_owned(),
                count: frames.len(),
                thumb_url: thumb_url_for(day, stream, key, first, 320),
                raw_url: raw_url_for(day, stream, key, first),
            });
        }
    }

    let entries = read_regular_filenames(dir);
    let is_email = solstone_core_format::content::segment_items::holds_private_items(stream);
    let is_photo_stream =
        stream == "import.image" || is_library_photos_stream(journal_root, stream);

    // 2. Photos / import.image originals (`original.*`, distinguishing `original.screenshot.*`).
    if is_photo_stream
        && let Some(name) = entries
            .iter()
            .find(|name| crate::segment_media::is_imported_image_original(name))
    {
        let kind = if name.starts_with("original.screenshot.") {
            "screenshot"
        } else {
            "photo"
        };
        return Some(VisualRef {
            kind,
            file: name.clone(),
            count: 1,
            thumb_url: thumb_url_for(day, stream, key, name, 320),
            raw_url: raw_url_for(day, stream, key, name),
        });
    }

    // 3. Screenshot still images (`screenshot_screen.*`).
    if let Some(name) = entries
        .iter()
        .find(|name| solstone_core_format::screenshots::is_screen_still_file_name(name))
    {
        return Some(VisualRef {
            kind: "screenshot",
            file: name.clone(),
            count: 1,
            thumb_url: thumb_url_for(day, stream, key, name, 320),
            raw_url: raw_url_for(day, stream, key, name),
        });
    }

    // 4. Folder inline photos / screenshots (`talents/folder_activity.json` landed_file).
    if folder.is_some()
        && let Some(visual) = discover_folder_visual(day, stream, key, dir)
    {
        return Some(visual);
    }

    // 5. Unclaimed still images (when `image` modality is active, excluding staging/email).
    if types.iter().any(|t| t == "image")
        && let Some(name) = entries.iter().find(|name| {
            !is_blocked_still_name(journal_root, stream, is_email, name)
                && Path::new(name.as_str())
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .and_then(|ext| media_kind(&ext.to_ascii_lowercase()))
                    == Some(MediaKind::Image)
        })
    {
        let kind = if solstone_core_segment::is_screenshots_stream(journal_root, stream) {
            "screenshot"
        } else {
            "image"
        };
        return Some(VisualRef {
            kind,
            file: name.clone(),
            count: 1,
            thumb_url: thumb_url_for(day, stream, key, name, 320),
            raw_url: raw_url_for(day, stream, key, name),
        });
    }

    None
}

fn discover_folder_visual(day: &str, stream: &str, key: &str, dir: &Path) -> Option<VisualRef> {
    let activity_path = dir
        .join("talents")
        .join(solstone_core_format::folder::FOLDER_ACTIVITY_FILE);
    let raw = fs::read(&activity_path).ok()?;
    let activity: solstone_core_format::folder::StoredFolderActivity =
        serde_json::from_slice(&raw).ok()?;
    let mut stills: Vec<(String, &'static str)> = Vec::new();
    for event in &activity.events {
        let Some(landed) = event.landed_file.as_deref() else {
            continue;
        };
        // Only plain basenames inside the segment directory.
        if landed.is_empty()
            || landed.contains('/')
            || landed.contains('\\')
            || landed == "."
            || landed == ".."
        {
            continue;
        }
        let is_img = Path::new(landed)
            .extension()
            .and_then(|ext| ext.to_str())
            .and_then(|ext| media_kind(&ext.to_ascii_lowercase()))
            == Some(MediaKind::Image);
        if !is_img {
            continue;
        }
        let path = dir.join(landed);
        if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.file_type().is_file()) {
            continue;
        }
        let kind = match event.kind.as_deref() {
            Some("screenshots") => "screenshot",
            Some("photos") => "photo",
            _ => "image",
        };
        if !stills.iter().any(|(existing, _)| existing == landed) {
            stills.push((landed.to_owned(), kind));
        }
    }
    let (first_file, kind) = stills.first()?.clone();
    Some(VisualRef {
        kind,
        file: first_file.clone(),
        count: stills.len(),
        thumb_url: thumb_url_for(day, stream, key, &first_file, 320),
        raw_url: raw_url_for(day, stream, key, &first_file),
    })
}

fn read_regular_filenames(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names = entries
        .flatten()
        .filter(|entry| {
            fs::symlink_metadata(entry.path()).is_ok_and(|meta| meta.file_type().is_file())
        })
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<Vec<_>>();
    names.sort();
    names
}

fn is_blocked_still_name(journal_root: &Path, stream: &str, is_email: bool, name: &str) -> bool {
    if is_email && solstone_core_format::content::segment_items::is_raw_attachment_name_ci(name) {
        return true;
    }
    if is_library_photos_stream(journal_root, stream)
        && (name.eq_ignore_ascii_case(solstone_core_format::content::LIBRARY_PHOTO_RAW)
            || solstone_core_segment::photo_observation::is_library_photo_original_filename(name)
            || solstone_core_segment::photo_observation::is_retained_original_filename(name))
    {
        return true;
    }
    false
}

fn build_sources(segments: &[BrowserSegment]) -> Vec<SourceSummary> {
    struct Acc {
        kinds: BTreeSet<String>,
        total: usize,
        timed: usize,
        date_only: usize,
        location_only: usize,
        has_visual: bool,
    }
    let mut map = BTreeMap::<String, Acc>::new();
    for seg in segments {
        let entry = map.entry(seg.stream.clone()).or_insert_with(|| Acc {
            kinds: BTreeSet::new(),
            total: 0,
            timed: 0,
            date_only: 0,
            location_only: 0,
            has_visual: false,
        });
        entry.total += 1;
        if seg.timing == "date_only" {
            entry.date_only += 1;
        } else {
            entry.timed += 1;
        }
        if seg.location_only {
            entry.location_only += 1;
        }
        if seg.visual.is_some() {
            entry.has_visual = true;
        }
        for kind in &seg.types {
            entry.kinds.insert(kind.clone());
        }
    }
    map.into_iter()
        .map(|(stream, acc)| SourceSummary {
            stream,
            kinds: acc.kinds.into_iter().collect(),
            total: acc.total,
            timed: acc.timed,
            date_only: acc.date_only,
            location_only: acc.location_only,
            has_visual: acc.has_visual,
        })
        .collect()
}

/// How far into a later hour an entry has to run to show there.
const RUNS_ON_SECS: u32 = 5 * 60;

/// Whether an entry shows in the hour from `from_sec`. One that only just runs
/// into it belongs to the hour before: shown here too, it would fill an hour
/// that counts nothing.
pub(super) fn shows_in_hour(start_sec: u32, end_sec: u32, from_sec: u32) -> bool {
    overlaps_interval(start_sec, end_sec, from_sec, from_sec + 3_600)
        && (from_sec <= start_sec || from_sec + RUNS_ON_SECS <= end_sec)
}

fn build_hours(day: &str, segments: &[BrowserSegment]) -> Vec<HourBucket> {
    let mut buckets = (0u8..24)
        .map(|hour| HourBucket {
            hour,
            count: 0,
            streams: Vec::new(),
            first_visual: None,
        })
        .collect::<Vec<_>>();
    let mut stream_sets: Vec<BTreeSet<String>> = (0..24).map(|_| BTreeSet::new()).collect();

    for seg in segments {
        let (Some(start_sec), Some(end_sec)) = (seg.start_sec, seg.end_sec) else {
            continue;
        };
        for hour in 0u8..24 {
            let from_sec = u32::from(hour) * 3_600;
            if !shows_in_hour(start_sec, end_sec, from_sec) {
                continue;
            }
            let idx = usize::from(hour);
            // An entry counts once, in the hour it starts, so the hours add up
            // to the day. Later hours a long one runs on into still list its
            // stream.
            if from_sec <= start_sec {
                buckets[idx].count += 1;
            }
            stream_sets[idx].insert(seg.stream.clone());
            if buckets[idx].first_visual.is_none()
                && let Some(vis) = &seg.visual
            {
                buckets[idx].first_visual = Some(HourVisual {
                    stream: seg.stream.clone(),
                    key: seg.key.clone(),
                    kind: vis.kind,
                    file: vis.file.clone(),
                    thumb_url: thumb_url_for(day, &seg.stream, &seg.key, &vis.file, 160),
                    raw_url: vis.raw_url.clone(),
                });
            }
        }
    }

    for (idx, set) in stream_sets.into_iter().enumerate() {
        buckets[idx].streams = set.into_iter().collect();
    }
    buckets
}

fn build_photo_groups(day: &str, segments: &[BrowserSegment]) -> Vec<PhotoGroup> {
    let mut by_stream = BTreeMap::<String, Vec<&BrowserSegment>>::new();
    for seg in segments {
        if seg.visual.is_some() && seg.start_sec.is_some() {
            by_stream.entry(seg.stream.clone()).or_default().push(seg);
        }
    }

    let mut groups: Vec<PhotoGroup> = Vec::new();
    for (stream, mut items) in by_stream {
        items.sort_by(|a, b| {
            a.start_sec
                .cmp(&b.start_sec)
                .then_with(|| a.key.cmp(&b.key))
        });
        let mut current: Vec<&BrowserSegment> = Vec::new();
        for seg in items {
            let seg_start = seg.start_sec.unwrap_or(0);
            let same_cluster = current.last().is_some_and(|prev| {
                let prev_start = prev.start_sec.unwrap_or(0);
                let prev_kind = prev.visual.as_ref().map(|v| v.kind);
                let cur_kind = seg.visual.as_ref().map(|v| v.kind);
                prev_kind == cur_kind
                    && seg_start.saturating_sub(prev_start) <= PHOTO_GROUP_GAP_SECS
            });
            if !same_cluster && !current.is_empty() {
                groups.push(finalize_photo_group(day, &stream, &current));
                current.clear();
            }
            current.push(seg);
        }
        if !current.is_empty() {
            groups.push(finalize_photo_group(day, &stream, &current));
        }
    }

    groups.sort_by(|a, b| {
        a.start_sec
            .cmp(&b.start_sec)
            .then_with(|| a.stream.cmp(&b.stream))
            .then_with(|| a.id.cmp(&b.id))
    });
    groups
}

fn finalize_photo_group(day: &str, stream: &str, members_src: &[&BrowserSegment]) -> PhotoGroup {
    let first = members_src[0];
    let first_vis = first.visual.as_ref().expect("photo group has visual");
    let start_sec = first.start_sec.unwrap_or(0);
    let end_sec = members_src
        .last()
        .and_then(|s| s.start_sec)
        .unwrap_or(start_sec);

    let representative = PhotoGroupMember {
        stream: stream.to_owned(),
        key: first.key.clone(),
        start_sec,
        file: first_vis.file.clone(),
        thumb_url: thumb_url_for(day, stream, &first.key, &first_vis.file, 320),
        raw_url: first_vis.raw_url.clone(),
    };
    let members = members_src
        .iter()
        .filter_map(|seg| {
            let vis = seg.visual.as_ref()?;
            let s = seg.start_sec?;
            Some(PhotoGroupMember {
                stream: stream.to_owned(),
                key: seg.key.clone(),
                start_sec: s,
                file: vis.file.clone(),
                thumb_url: thumb_url_for(day, stream, &seg.key, &vis.file, 160),
                raw_url: vis.raw_url.clone(),
            })
        })
        .collect::<Vec<_>>();
    PhotoGroup {
        id: format!("{stream}:{}", first.key),
        stream: stream.to_owned(),
        kind: first_vis.kind,
        start_sec,
        end_sec,
        count: members.len(),
        representative,
        members,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_posts_unread_picture_doesnt_stand_for_its_moment() {
        let journal = tempfile::tempdir().unwrap();
        let bluesky = format!("import.bluesky.{}", "a".repeat(64));
        let types = ["image".to_owned()];
        for stream in ["import.facebook", &bluesky] {
            let dir = journal
                .path()
                .join("chronicle")
                .join("20261206")
                .join(stream)
                .join("101600_0");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("att_{}.jpg", "12".repeat(32))), b"jpeg").unwrap();
            let shown = discover_visual(
                journal.path(),
                "20261206",
                stream,
                "101600_0",
                &dir,
                &types,
                None,
            );
            assert!(shown.is_none(), "{stream}: {shown:?}");
        }
    }
}
