// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The items app: browse documents, notes, transcripts, photos, and screenshots
//! by kind across the journal, optionally scoped to a watched folder or import.
//!
//! Strictly read-only. Respects owner deletion markers (tombstones and sibling
//! staged removals), private Photos library stills, owner timezone `today`,
//! and symlink containment.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

use axum::extract::{Extension, Path as RoutePath, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_convey_http::request::ClientGone;
use solstone_core_format::audio_archive::{
    AUDIO_ARCHIVE_PLACEMENT_FILENAME, AudioArchivePlacement,
};
use solstone_core_format::content::conversation::{TurnTime, turn_time};
use solstone_core_format::content::{
    LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ, LIBRARY_PHOTO_RESULT, segment_items,
};
use solstone_core_format::folder::{
    DOCUMENT_TRANSCRIPT_FILE, FOLDER_ACTIVITY_FILE, FOLDER_TRANSCRIPT_FILE, FolderEventKind,
    StoredFolderActivity, StoredFolderEvent, folder_stream_source, is_folder_source_name,
    is_valid_folder_id,
};
use solstone_core_format::obsidian::{
    NOTE_TRANSCRIPT_FILE, OBSIDIAN_SOURCE, is_obsidian_stream_name,
};
use solstone_core_format::segment::{is_date_key, segment_key};
use solstone_core_import::daylio_entries::StoredOccurrence;
use solstone_core_import_sources::daylio;
use solstone_core_ingest::folder::{FolderState, list_synced_folders};
use solstone_core_journal_io::paths::{
    DEFAULT_STREAM, PathOrDay, StreamLocation, read_day_segments,
};
use solstone_core_segment::photo_observation::library_photo_is_private;
use solstone_core_segment::{
    OwnerDeletionState, PHOTOS_SOURCE, is_safe_stream_component, list_stream_bindings,
    owner_deletion_state_with_mtime,
};

use crate::asset_response;

/// Maximum bytes read when serving a single item's markdown or JSONL body.
const MAX_DETAIL_BYTES: usize = 2 * 1024 * 1024;
/// An import lists every segment and file it wrote. Fifty thousand posts take
/// about 40 MiB, and a list cut short drops the rest from the import.
const MAX_IMPORT_RECEIPT_BYTES: usize = 64 * 1024 * 1024;
/// Maximum bytes read per segment markdown file during list scanning.
const MAX_SCAN_FILE_BYTES: usize = 4 * 1024 * 1024;
/// Default page size on `GET /app/items/api/list`.
const DEFAULT_LIMIT: usize = 200;
/// Hard ceiling on `GET /app/items/api/list` page size.
const MAX_LIMIT: usize = 500;
/// Bounded worker pool for per-day key scans and cache validation.
const ITEMS_SCAN_WORKERS: usize = 4;
/// Canonical display order of the five item kinds.
const KINDS: [&str; 5] = ["documents", "notes", "transcripts", "photos", "screenshots"];

const AUDIO_EXTENSIONS: [&str; 6] = ["m4a", "mp3", "wav", "ogg", "opus", "flac"];
const IMAGE_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];
const INTERNAL_LIBRARY_PHOTO_FILES: [&str; 4] = [
    LIBRARY_PHOTO_RAW,
    LIBRARY_PHOTO_INPUT,
    LIBRARY_PHOTO_READ,
    LIBRARY_PHOTO_RESULT,
];

/// Everything outside the chronicle that decides which rows a day has.
///
/// Streams and folders are held as what they say, not as when their records
/// were written: every new segment rewrites its stream's record and every sync
/// its folder's, and neither changes a day that is over.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ConfigStamp {
    streams: HashMap<String, String>,
    folders: BTreeMap<String, FolderInfo>,
    imports: ImportsStamp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ImportsStamp {
    records: Vec<(String, Option<SystemTime>)>,
    daylio_records: Option<SystemTime>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DayStamp {
    day_mtime: Option<SystemTime>,
    stream_mtimes: Vec<(String, Option<SystemTime>)>,
    segments: Vec<SegmentStamp>,
}

/// One segment as a scan saw it. Writing in a folder inside it leaves its own
/// modification time alone, so the folders that decide or fill its rows are
/// stamped too, on every live segment: one without rows can gain some.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SegmentStamp {
    dir: PathBuf,
    modified: Option<SystemTime>,
    live: bool,
    talents: Option<SystemTime>,
    items: Option<SystemTime>,
    each_item: Vec<(String, Option<SystemTime>)>,
}

#[derive(Clone)]
struct CachedDayScan {
    stamp: DayStamp,
    degraded: bool,
    counts: BTreeMap<&'static str, usize>,
    segments: Vec<ScannedSegment>,
    rows: Vec<ScannedRow>,
}

/// The words a search looks through on one day.
struct DayWords {
    /// The scan these belong to. A day that changed is scanned anew, so words
    /// for any other scan are out of date.
    scan: Arc<CachedDayScan>,
    /// One per row of the scan.
    rows: Vec<String>,
}

#[derive(Default)]
struct ItemsScanCache {
    locale: String,
    today_year: String,
    config_stamp: Option<ConfigStamp>,
    days: HashMap<String, Arc<CachedDayScan>>,
    /// The facet titles in `words`.
    facet_titles: BTreeMap<String, String>,
    words: HashMap<String, Arc<DayWords>>,
}

struct ItemsState {
    journal_root: PathBuf,
    fixed_now: Option<jiff::Timestamp>,
    scan_cache: Mutex<ItemsScanCache>,
}

/// The items app's pages and read-only JSON routes, with an optional fixed clock.
pub fn router_with_clock(journal_root: PathBuf, fixed_now: Option<jiff::Timestamp>) -> Router {
    Router::new()
        .route("/app/items/", get(shell))
        .route("/app/items/workspace", get(workspace))
        .route("/app/items/static/{*rest}", get(static_file))
        .route("/app/items/api/list", get(list_route))
        .route("/app/items/api/item", get(item_route))
        .with_state(Arc::new(ItemsState {
            journal_root,
            fixed_now,
            scan_cache: Mutex::new(ItemsScanCache::default()),
        }))
}

async fn shell() -> Response {
    asset_response("/static/shell.html")
}

async fn workspace() -> Response {
    asset_response("/app/items/workspace")
}

async fn static_file(RoutePath(rest): RoutePath<String>) -> Response {
    asset_response(&format!("/app/items/static/{rest}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ScopeQuery {
    All,
    Folder(String),
    Import(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ItemSlot {
    Doc(usize),
    Note(usize),
    Transcript,
    Image(String),
    Email(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ItemId {
    day: String,
    stream: String,
    segment: String,
    slot: ItemSlot,
}

impl ItemId {
    fn encode(&self) -> String {
        let slot = match &self.slot {
            ItemSlot::Doc(i) => format!("doc:{i}"),
            ItemSlot::Note(i) => format!("note:{i}"),
            ItemSlot::Transcript => "tr:0".to_owned(),
            ItemSlot::Image(name) => format!("img:{name}"),
            ItemSlot::Email(id) => format!("email:{id}"),
        };
        format!("{}|{}|{}|{}", self.day, self.stream, self.segment, slot)
    }

    fn parse(raw: &str) -> Option<Self> {
        let mut parts = raw.splitn(4, '|');
        let day = parts.next()?;
        let stream = parts.next()?;
        let segment = parts.next()?;
        let slot_raw = parts.next()?;
        if !is_date_key(day) {
            return None;
        }
        if stream != DEFAULT_STREAM && !is_safe_stream_component(stream) {
            return None;
        }
        if segment_key(segment).as_deref() != Some(segment) {
            return None;
        }
        let slot = if let Some(rest) = slot_raw.strip_prefix("doc:") {
            ItemSlot::Doc(rest.parse().ok()?)
        } else if let Some(rest) = slot_raw.strip_prefix("note:") {
            ItemSlot::Note(rest.parse().ok()?)
        } else if slot_raw == "tr:0" {
            ItemSlot::Transcript
        } else if let Some(rest) = slot_raw.strip_prefix("img:") {
            if !is_safe_media_filename(rest) {
                return None;
            }
            ItemSlot::Image(rest.to_owned())
        } else {
            let rest = slot_raw.strip_prefix("email:")?;
            if !segment_items::valid_id(rest) {
                return None;
            }
            ItemSlot::Email(rest.to_owned())
        };
        Some(Self {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: segment.to_owned(),
            slot,
        })
    }
}

fn is_safe_media_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0'])
        && name != ".."
        && !name.chars().any(char::is_control)
        && !is_internal_library_photo_file(name)
}

fn is_internal_library_photo_file(name: &str) -> bool {
    INTERNAL_LIBRARY_PHOTO_FILES
        .iter()
        .any(|internal| name.eq_ignore_ascii_case(internal))
        || solstone_core_segment::photo_observation::is_library_photo_original_filename(name)
}

fn is_valid_import_id(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= 64
        && !raw.starts_with('.')
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn parse_scope(raw: Option<&str>) -> Result<ScopeQuery, ()> {
    match raw.map(str::trim).filter(|v| !v.is_empty()) {
        None | Some("all") => Ok(ScopeQuery::All),
        Some(other) => {
            if let Some(id) = other.strip_prefix("folder:") {
                if is_valid_folder_id(id) {
                    Ok(ScopeQuery::Folder(id.to_owned()))
                } else {
                    Err(())
                }
            } else if let Some(ts) = other.strip_prefix("import:") {
                if is_valid_import_id(ts) {
                    Ok(ScopeQuery::Import(ts.to_owned()))
                } else {
                    Err(())
                }
            } else {
                Err(())
            }
        }
    }
}

fn parse_kind(raw: Option<&str>) -> Result<Option<&'static str>, ()> {
    match raw.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(value) => KINDS
            .iter()
            .copied()
            .find(|known| *known == value)
            .map(Some)
            .ok_or(()),
    }
}

fn normalize_sub(kind: &str, raw: Option<&str>) -> &'static str {
    let candidate = raw.map(str::trim).unwrap_or("all");
    let allowed: &[&str] = match kind {
        "documents" => &["all", "pdf", "word-other", "text"],
        "notes" => &["all", "folders", "obsidian", "imported"],
        "transcripts" => &["all", "audio", "text"],
        "photos" | "screenshots" => &["all", "devices", "folders", "imported"],
        _ => &["all"],
    };
    allowed
        .iter()
        .copied()
        .find(|sub| *sub == candidate)
        .unwrap_or("all")
}

fn sub_keys_for(kind: &str) -> &'static [&'static str] {
    match kind {
        "documents" => &["all", "pdf", "word-other", "text"],
        "notes" => &["all", "folders", "obsidian", "imported"],
        "transcripts" => &["all", "audio", "text"],
        "photos" | "screenshots" => &["all", "devices", "folders", "imported"],
        _ => &["all"],
    }
}

fn check_owner_access(basis: Option<&Extension<AccessBasis>>, locale: &str) -> Option<Response> {
    if matches!(basis, Some(Extension(AccessBasis::PairingPeer { .. }))) {
        return Some(
            error_envelope(
                "owner_required",
                crate::window_catalog::text(
                    locale,
                    "journal.window.items.response.error.owner.required",
                ),
                "",
                StatusCode::FORBIDDEN,
            )
            .into_response(),
        );
    }
    None
}

/// The days a list is asked for, both ends in it. An end left out is open.
#[derive(Default)]
struct DaySpan {
    from: Option<String>,
    to: Option<String>,
}

impl DaySpan {
    fn parse(query: &BTreeMap<String, String>, locale: &str) -> Result<Self, String> {
        let end = |name: &str| {
            let Some(day) = query.get(name).filter(|day| !day.is_empty()) else {
                return Ok(None);
            };
            if solstone_core_time::parse_day(day).is_some() {
                return Ok(Some(day.clone()));
            }
            Err(crate::window_catalog::strings(
                locale,
                "journal.window.search.response.date.real",
                [("field", name)],
            ))
        };
        let (from, to) = (end("day_from")?, end("day_to")?);
        if from
            .as_ref()
            .zip(to.as_ref())
            .is_some_and(|(from, to)| from > to)
        {
            return Err(crate::window_catalog::text(
                locale,
                "journal.window.search.response.date.reverse",
            ));
        }
        Ok(Self { from, to })
    }

    fn has(&self, day: &str) -> bool {
        self.from.as_deref().is_none_or(|from| day >= from)
            && self.to.as_deref().is_none_or(|to| day <= to)
    }

    fn is_open(&self) -> bool {
        self.from.is_none() && self.to.is_none()
    }
}

async fn list_route(
    State(state): State<Arc<ItemsState>>,
    basis: Option<Extension<AccessBasis>>,
    client: Option<Extension<ClientGone>>,
    Query(query): Query<BTreeMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let locale = crate::window_catalog::request_locale(&headers);
    if let Some(refusal) = check_owner_access(basis.as_ref(), locale) {
        return refusal;
    }
    let scope = match parse_scope(query.get("scope").map(String::as_str)) {
        Ok(scope) => scope,
        Err(()) => {
            return error_envelope(
                "invalid_scope",
                crate::window_catalog::text(
                    locale,
                    "journal.window.items.response.error.invalid.scope",
                ),
                "",
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };
    let kind = match parse_kind(query.get("kind").map(String::as_str)) {
        Ok(kind) => kind,
        Err(()) => {
            return error_envelope(
                "invalid_kind",
                crate::window_catalog::text(
                    locale,
                    "journal.window.items.response.error.invalid.kind",
                ),
                "",
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };
    let days = match DaySpan::parse(&query, locale) {
        Ok(days) => days,
        Err(detail) => {
            return error_envelope("invalid_day", detail, "", StatusCode::BAD_REQUEST)
                .into_response();
        }
    };
    let sub_raw = query.get("sub").cloned();
    let q = query
        .get("q")
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let limit = query
        .get("limit")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(DEFAULT_LIMIT)
        .min(MAX_LIMIT);
    let offset = query
        .get("offset")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let holding = query
        .get("item")
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let locale_owned = locale.to_owned();
    let ClientGone(stop) = client.map(|Extension(gone)| gone).unwrap_or_default();

    spawn_blocking_response(OwnerReadRole::ItemsList, move || {
        let root = &state.journal_root;
        let payload = build_list_response_until(
            root,
            || current_owner_day(root, state.fixed_now),
            &scope,
            kind,
            sub_raw.as_deref(),
            q.as_deref(),
            &days,
            limit,
            offset,
            holding.as_deref(),
            &locale_owned,
            RowDetail::Keys,
            Some(&state.scan_cache),
            &stop,
        );
        match payload {
            Some(payload) => Json(payload).into_response(),
            None => StatusCode::NO_CONTENT.into_response(),
        }
    })
    .await
}

async fn item_route(
    State(state): State<Arc<ItemsState>>,
    basis: Option<Extension<AccessBasis>>,
    Query(query): Query<BTreeMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let locale = crate::window_catalog::request_locale(&headers);
    if let Some(refusal) = check_owner_access(basis.as_ref(), locale) {
        return refusal;
    }
    let Some(item_id) = query.get("id").map(String::as_str).and_then(ItemId::parse) else {
        return error_envelope(
            "invalid_item",
            crate::window_catalog::text(locale, "journal.window.items.response.error.invalid.item"),
            "",
            StatusCode::BAD_REQUEST,
        )
        .into_response();
    };
    let locale_owned = locale.to_owned();

    spawn_blocking_response(OwnerReadRole::ItemsRead, move || {
        let root = &state.journal_root;
        let today = current_owner_day(root, state.fixed_now);
        match read_item_detail(root, &today, &item_id, &locale_owned) {
            Some(detail) => Json(detail).into_response(),
            None => error_envelope(
                "item_not_found",
                crate::window_catalog::text(
                    &locale_owned,
                    "journal.window.items.response.error.item.not.found",
                ),
                "",
                StatusCode::NOT_FOUND,
            )
            .into_response(),
        }
    })
    .await
}

fn current_owner_day(root: &Path, fixed_now: Option<jiff::Timestamp>) -> String {
    let zone = solstone_core_journal_config::owner_zone(root);
    let now = fixed_now.unwrap_or_else(jiff::Timestamp::now);
    solstone_core_time::day_key(now.to_zoned_datetime(zone).date())
}

#[derive(Clone, Debug, Serialize)]
struct FacetBadge {
    name: String,
    title: String,
    color: Option<String>,
    icon: Option<String>,
    emoji: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct ItemRow {
    id: String,
    kind: &'static str,
    sub: &'static str,
    /// Empty for a photo or screenshot with nothing to name it by. The page
    /// then says what it is and when, on the owner's clock.
    title: String,
    filename: Option<String>,
    source_kind: &'static str,
    source_id: Option<String>,
    source_label: String,
    day: String,
    time: String,
    sort_key: String,
    stream: String,
    segment: String,
    facet: Option<FacetBadge>,
    format_label: Option<String>,
    pages: Option<u64>,
    size_bytes: Option<u64>,
    snippet: String,
    media_url: Option<String>,
    audio_url: Option<String>,
    day_href: String,
}

#[derive(Clone, Debug, Serialize)]
struct TurnRow {
    speaker: String,
    /// The time as the transcript wrote it, shown when `clock` is empty.
    time: String,
    /// When the line was said on the journal's clock, as `HH:MM:SS`.
    clock: Option<String>,
    text: String,
}

#[derive(Clone, Debug, Serialize)]
struct ItemDetail {
    id: String,
    kind: &'static str,
    sub: &'static str,
    title: String,
    filename: Option<String>,
    source_kind: &'static str,
    source_id: Option<String>,
    source_label: String,
    day: String,
    time: String,
    stream: String,
    segment: String,
    facet: Option<FacetBadge>,
    format_label: Option<String>,
    pages: Option<u64>,
    size_bytes: Option<u64>,
    origin_url: Option<String>,
    downloaded_by: Option<String>,
    day_href: String,
    markdown: Option<String>,
    turns: Vec<TurnRow>,
    audio_url: Option<String>,
    media_url: Option<String>,
    caption_markdown: Option<String>,
    caption_source: Option<&'static str>,
    /// The words the journal read in a photo.
    photo_text: Option<String>,
    /// What the journal wrote about a screenshot, whose caption is the words on it.
    description: Option<String>,
    /// The picture here is the reduced copy a photo library or folder sent.
    small_copy: bool,
    truncated: bool,
    merged_fallback: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FolderInfo {
    id: String,
    name: String,
    kinds: Vec<String>,
    facet: Option<String>,
}

#[derive(Clone, Debug)]
struct ImportInfo {
    id: String,
    label: String,
    source_type: String,
    source_title: Option<String>,
    has_filename: bool,
}

struct ScanContext {
    stream_sources: HashMap<String, String>,
    folders_by_id: BTreeMap<String, FolderInfo>,
    folder_id_by_source: HashMap<String, String>,
    imports_by_id: BTreeMap<String, ImportInfo>,
    import_by_segment: HashMap<(String, String, String), String>,
    daylio: Arc<DaylioRecords>,
    degraded: bool,
}

#[derive(Default)]
struct FacetBadgeCache {
    by_slug: HashMap<String, Option<FacetBadge>>,
}

impl FacetBadgeCache {
    fn facet_badge(&mut self, root: &Path, slug: &str) -> Option<FacetBadge> {
        if let Some(cached) = self.by_slug.get(slug) {
            return cached.clone();
        }
        let badge = read_facet_badge(root, slug);
        self.by_slug.insert(slug.to_owned(), badge.clone());
        badge
    }

    fn segment_facet(
        &mut self,
        root: &Path,
        seg_dir: &Path,
        owner_facet: Option<&str>,
    ) -> Option<FacetBadge> {
        if let Some(slug) = owner_facet
            && let Some(badge) = self.facet_badge(root, slug)
        {
            return Some(badge);
        }
        let facets_path = seg_dir.join("talents/facets.json");
        if !is_regular_file(&facets_path) {
            return None;
        }
        let raw = read_bounded_string(&facets_path, 64 * 1024).ok()?.0;
        let parsed: Value = serde_json::from_str(&raw).ok()?;
        let slug = parsed.as_array()?.iter().find_map(|row| {
            row.get("facet")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
        })?;
        self.facet_badge(root, slug)
    }
}

/// The facet badge for a list row; `RowDetail::Keys` rows carry none.
fn row_facet(
    facets: Option<&mut FacetBadgeCache>,
    root: &Path,
    seg_dir: &Path,
    owner_facet: Option<&str>,
    detail: RowDetail,
) -> Option<FacetBadge> {
    match (detail, facets) {
        (RowDetail::Full, Some(cache)) => cache.segment_facet(root, seg_dir, owner_facet),
        _ => None,
    }
}

impl ScanContext {
    fn load(root: &Path, include_imports: bool, locale: &str, today: &str) -> Self {
        let mut degraded = false;
        let mut stream_sources = HashMap::new();
        match list_stream_bindings(root) {
            Ok(bindings) => {
                for b in bindings {
                    stream_sources.insert(b.name, b.source);
                }
            }
            Err(_) => {
                // Missing streams directory is normal for an empty journal; only unreadable registries degrade.
                if root.join("streams").exists() {
                    degraded = true;
                }
            }
        }

        let mut folders_by_id = BTreeMap::new();
        let mut folder_id_by_source = HashMap::new();
        match list_synced_folders(root) {
            Ok(states) => {
                for state in states {
                    insert_folder_state(&mut folders_by_id, &mut folder_id_by_source, state);
                }
            }
            Err(_) => {
                if root.join("config/folders").exists() {
                    degraded = true;
                }
            }
        }

        let mut imports_by_id = BTreeMap::new();
        let mut import_by_segment = HashMap::new();
        let mut daylio = Arc::default();
        if include_imports {
            load_imports(
                root,
                locale,
                today,
                &mut imports_by_id,
                &mut import_by_segment,
                &mut degraded,
            );
            daylio = daylio_records(root);
            degraded |= daylio.degraded;
        }

        Self {
            stream_sources,
            folders_by_id,
            folder_id_by_source,
            imports_by_id,
            import_by_segment,
            daylio,
            degraded,
        }
    }

    /// The import each of a Daylio recording's notes belongs to. A journal
    /// merged from another can hold the notes without their records.
    fn daylio_note_imports(&self, day: &str, seg_key: &str, notes: &[&str]) -> Vec<Option<String>> {
        let segment = (day.to_owned(), seg_key.to_owned());
        if let Some(records) = self.daylio.by_segment.get(&segment) {
            return daylio::note_imports(notes, records)
                .into_iter()
                .map(|id| {
                    id.filter(|id| self.imports_by_id.contains_key(*id))
                        .map(str::to_owned)
                })
                .collect();
        }
        let listed = if self.daylio.degraded {
            None
        } else {
            let coord = (segment.0, daylio::STREAM.to_owned(), segment.1);
            self.import_by_segment.get(&coord).cloned()
        };
        vec![listed; notes.len()]
    }

    fn import_label(&self, import_id: Option<&str>, stream: &str, locale: &str) -> String {
        import_id
            .and_then(|id| self.imports_by_id.get(id))
            .map(|info| info.label.clone())
            .unwrap_or_else(|| friendly_import_stream_label(stream, locale))
    }

    fn bound_source(&self, stream: &str) -> Option<&str> {
        self.stream_sources.get(stream).map(String::as_str)
    }

    fn is_photos_stream(&self, stream: &str) -> bool {
        stream == PHOTOS_SOURCE || self.bound_source(stream) == Some(PHOTOS_SOURCE)
    }

    fn is_screenshots_stream(&self, stream: &str) -> bool {
        stream == "phone_screenshots"
            || stream == "screenshots"
            || self.bound_source(stream) == Some("screenshots")
    }

    fn is_obsidian_stream(&self, stream: &str) -> bool {
        self.bound_source(stream) == Some(OBSIDIAN_SOURCE) || is_obsidian_stream_name(stream)
    }

    fn folder_id_for_stream(&self, stream: &str) -> Option<&str> {
        if let Some(source) = self.bound_source(stream)
            && is_folder_source_name(source)
            && let Some(id) = self.folder_id_by_source.get(source)
        {
            return Some(id.as_str());
        }
        if is_folder_source_name(stream)
            && let Some(id) = self.folder_id_by_source.get(stream)
        {
            return Some(id.as_str());
        }
        None
    }
}

fn insert_folder_state(
    folders_by_id: &mut BTreeMap<String, FolderInfo>,
    folder_id_by_source: &mut HashMap<String, String>,
    state: FolderState,
) {
    let source = folder_stream_source(&state.id);
    folder_id_by_source.insert(source, state.id.clone());
    folders_by_id.insert(
        state.id.clone(),
        FolderInfo {
            id: state.id,
            name: state.name,
            kinds: state.kinds,
            facet: state.facet,
        },
    );
}

fn read_facet_badge(root: &Path, slug: &str) -> Option<FacetBadge> {
    let declaration = solstone_core_facets::observe_facet_declaration(root, slug)
        .ok()
        .flatten()?;
    let obj = declaration.value().as_object()?;
    if obj.contains_key("id")
        && !obj
            .get("id")
            .and_then(Value::as_str)
            .is_some_and(solstone_core_facets::is_well_formed_facet_id)
    {
        return None;
    }
    let title = obj
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| slug.to_owned());
    Some(FacetBadge {
        name: slug.to_owned(),
        title,
        color: obj.get("color").and_then(Value::as_str).map(str::to_owned),
        icon: obj.get("icon").and_then(Value::as_str).map(str::to_owned),
        emoji: obj.get("emoji").and_then(Value::as_str).map(str::to_owned),
    })
}

fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file())
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_dir())
}

fn read_bounded_string(path: &Path, max_bytes: usize) -> Result<(String, bool), std::io::Error> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    let mut file = File::open(path)?;
    let mut buf = Vec::with_capacity((meta.len() as usize).min(max_bytes + 1));
    let mut handle = (&mut file).take((max_bytes + 1) as u64);
    handle.read_to_end(&mut buf)?;
    let truncated = buf.len() > max_bytes;
    if truncated {
        buf.truncate(max_bytes);
        while !buf.is_empty() && std::str::from_utf8(&buf).is_err() {
            buf.pop();
        }
    }
    let text = String::from_utf8_lossy(&buf).into_owned();
    Ok((text, truncated))
}

fn excluded_import_source_type(source_type: &str) -> bool {
    matches!(
        source_type,
        "apple_health"
            | "audio_archive"
            | "oura"
            | "garmin"
            | "strava"
            | "ics"
            | "journal_archive"
            | "video"
    )
}

fn excluded_import_stream(stream: &str) -> bool {
    matches!(
        stream,
        "import.apple_health"
            | "import.oura"
            | "import.garmin"
            | "import.strava"
            | "import.ics"
            | "import.video"
    )
}

/// What the item list needs from one import's own files.
#[derive(Default)]
struct ImportReceipt {
    source_type: String,
    filename: Option<String>,
    segments: BTreeSet<(String, String, String)>,
    degraded: bool,
}

type ReceiptStamp = [Option<(u64, SystemTime)>; 4];
type ReceiptCache = HashMap<PathBuf, (ReceiptStamp, Arc<ImportReceipt>)>;

/// Read again only when one of an import's files changes: every list request
/// needs them, and a large import's run to tens of megabytes.
static IMPORT_RECEIPTS: LazyLock<Mutex<ReceiptCache>> = LazyLock::new(Default::default);

fn import_receipt(dir: &Path) -> Arc<ImportReceipt> {
    let stamp = [
        "import.json",
        "imported.json",
        "manifest.json",
        "content_manifest.jsonl",
    ]
    .map(|name| {
        let meta = fs::symlink_metadata(dir.join(name)).ok()?;
        Some((meta.len(), meta.modified().ok()?))
    });
    if let Ok(cache) = IMPORT_RECEIPTS.lock()
        && let Some((held, receipt)) = cache.get(dir)
        && *held == stamp
    {
        return Arc::clone(receipt);
    }
    let receipt = Arc::new(read_import_receipt(dir));
    // A file that could not be read is tried again next time.
    if !receipt.degraded
        && let Ok(mut cache) = IMPORT_RECEIPTS.lock()
    {
        cache.insert(dir.to_owned(), (stamp, Arc::clone(&receipt)));
    }
    receipt
}

fn read_import_receipt(dir: &Path) -> ImportReceipt {
    let mut degraded = false;
    let mut import_json: Option<Value> = None;
    let import_json_path = dir.join("import.json");
    if import_json_path.exists() {
        match read_bounded_string(&import_json_path, 256 * 1024)
            .ok()
            .and_then(|(raw, _)| serde_json::from_str::<Value>(&raw).ok())
        {
            Some(v) => import_json = Some(v),
            None => degraded = true,
        }
    }
    let mut imported_json: Option<Value> = None;
    let imported_json_path = dir.join("imported.json");
    if imported_json_path.exists() {
        match read_bounded_string(&imported_json_path, MAX_IMPORT_RECEIPT_BYTES)
            .ok()
            .and_then(|(raw, _)| serde_json::from_str::<Value>(&raw).ok())
        {
            Some(v) => imported_json = Some(v),
            None => degraded = true,
        }
    }
    let mut manifest_json: Option<Value> = None;
    let manifest_json_path = dir.join("manifest.json");
    if manifest_json_path.exists() {
        match read_bounded_string(&manifest_json_path, MAX_IMPORT_RECEIPT_BYTES)
            .ok()
            .and_then(|(raw, _)| serde_json::from_str::<Value>(&raw).ok())
        {
            Some(v) => manifest_json = Some(v),
            None => degraded = true,
        }
    }

    let source_type = imported_json
        .as_ref()
        .and_then(|v| {
            v.get("source_type")
                .or_else(|| v.get("importer"))
                .and_then(Value::as_str)
        })
        .or_else(|| {
            manifest_json
                .as_ref()
                .and_then(|v| v.get("source_type").and_then(Value::as_str))
        })
        .or_else(|| {
            import_json.as_ref().and_then(|v| {
                v.get("source_type")
                    .or_else(|| v.get("source"))
                    .and_then(Value::as_str)
            })
        })
        .unwrap_or("")
        .to_owned();

    if excluded_import_source_type(&source_type) {
        return ImportReceipt {
            source_type,
            degraded,
            ..Default::default()
        };
    }

    let default_stream = if source_type.is_empty() {
        String::new()
    } else {
        format!("import.{source_type}")
    };

    let mut segments = BTreeSet::new();
    if let Some(imported) = imported_json.as_ref() {
        collect_segments_from_imported_json(imported, &default_stream, &mut segments);
    }
    let manifest_jsonl = dir.join("content_manifest.jsonl");
    if is_regular_file(&manifest_jsonl) {
        match read_bounded_string(&manifest_jsonl, MAX_IMPORT_RECEIPT_BYTES) {
            Ok((raw, _)) => {
                for line in raw.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    match serde_json::from_str::<Value>(trimmed) {
                        Ok(val) => {
                            collect_segments_from_manifest_row(&val, &default_stream, &mut segments)
                        }
                        Err(_) => degraded = true,
                    }
                }
            }
            Err(_) => degraded = true,
        }
    }

    let filename = import_json
        .as_ref()
        .and_then(|v| v.get("original_filename").and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    ImportReceipt {
        source_type,
        filename,
        segments,
        degraded,
    }
}

const DAYLIO_RECORDS_DIR: &str = "config/daylio-imports/entries";
/// One Daylio note's record. A note is at most a 1 MiB row.
const MAX_DAYLIO_RECORD_BYTES: usize = 8 * 1024 * 1024;

/// Daylio's own record of each note, by the day and segment that holds it.
#[derive(Default)]
struct DaylioRecords {
    by_segment: HashMap<(String, String), Vec<StoredOccurrence>>,
    degraded: bool,
}

type DaylioRecordsCache = HashMap<PathBuf, (SystemTime, Arc<DaylioRecords>)>;

/// Read again only when the folder changes. An import, a delete and a recovery
/// each move files in or out of it.
static DAYLIO_RECORDS: LazyLock<Mutex<DaylioRecordsCache>> = LazyLock::new(Default::default);

fn daylio_records(root: &Path) -> Arc<DaylioRecords> {
    let dir = root.join(DAYLIO_RECORDS_DIR);
    let stamp = dir_mtime(&dir);
    if let Ok(cache) = DAYLIO_RECORDS.lock()
        && let Some((held, records)) = cache.get(&dir)
        && Some(*held) == stamp
    {
        return Arc::clone(records);
    }
    let records = Arc::new(read_daylio_records(&dir));
    if let Ok(mut cache) = DAYLIO_RECORDS.lock() {
        match stamp {
            // A record that could not be read is tried again next time.
            Some(stamp) if !records.degraded => {
                cache.insert(dir, (stamp, Arc::clone(&records)));
            }
            _ => {
                cache.remove(&dir);
            }
        }
    }
    records
}

fn read_daylio_records(dir: &Path) -> DaylioRecords {
    let mut records = DaylioRecords::default();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            records.degraded = error.kind() != std::io::ErrorKind::NotFound;
            return records;
        }
    };
    for entry in entries {
        let Ok(entry) = entry else {
            records.degraded = true;
            continue;
        };
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        match read_bounded_string(&path, MAX_DAYLIO_RECORD_BYTES)
            .ok()
            .and_then(|(raw, _)| serde_json::from_str::<StoredOccurrence>(&raw).ok())
        {
            Some(record) => records
                .by_segment
                .entry((record.day.clone(), record.segment.clone()))
                .or_default()
                .push(record),
            None => records.degraded = true,
        }
    }
    records
}

fn load_imports(
    root: &Path,
    locale: &str,
    today: &str,
    imports_by_id: &mut BTreeMap<String, ImportInfo>,
    import_by_segment: &mut HashMap<(String, String, String), String>,
    degraded: &mut bool,
) {
    let imports_dir = root.join("imports");
    if !is_real_dir(&imports_dir) {
        return;
    }
    let Ok(entries) = fs::read_dir(&imports_dir) else {
        *degraded = true;
        return;
    };
    let mut seen = HashSet::new();
    let mut shared_daylio = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            *degraded = true;
            continue;
        };
        let ts = entry.file_name().to_string_lossy().into_owned();
        if !is_valid_import_id(&ts) {
            continue;
        }
        let dir = entry.path();
        if !is_real_dir(&dir) {
            continue;
        }
        seen.insert(dir.clone());
        let receipt = import_receipt(&dir);
        *degraded |= receipt.degraded;
        if receipt.segments.is_empty() {
            continue;
        }
        let source_type = receipt.source_type.clone();
        let filename = receipt.filename.as_deref();
        let has_filename = filename.is_some();
        let source_title = if has_filename || source_type.is_empty() {
            None
        } else {
            Some(humanize_import_source_type(&source_type, locale))
        };
        let label = match (filename, source_title.as_deref()) {
            (Some(name), _) => name.to_owned(),
            (None, None) => format_import_date(&ts, today, locale),
            (None, Some(title)) => format!("{title} · {}", format_import_date(&ts, today, locale)),
        };

        for coord in &receipt.segments {
            if coord.1 == solstone_core_segment::PHOTOS_SOURCE {
                continue;
            }
            let other = import_by_segment.insert(coord.clone(), ts.clone());
            if other.is_some() && coord.1 == daylio::STREAM {
                shared_daylio.push(coord.clone());
            }
        }
        imports_by_id.insert(
            ts.clone(),
            ImportInfo {
                id: ts,
                label,
                source_type,
                source_title,
                has_filename,
            },
        );
    }

    // Two Daylio imports can list one recording, and neither says whose each
    // note is.
    for coord in shared_daylio {
        import_by_segment.remove(&coord);
    }

    if let Ok(mut cache) = IMPORT_RECEIPTS.lock() {
        cache.retain(|dir, _| !dir.starts_with(&imports_dir) || seen.contains(dir));
    }

    // Disambiguate same-day imports that resolved to identical labels by appending
    // their readable clock time (e.g. "imported files · Jun 30, 1:38 PM").
    let mut label_counts: HashMap<String, usize> = HashMap::new();
    for info in imports_by_id.values() {
        *label_counts.entry(info.label.clone()).or_insert(0) += 1;
    }
    for info in imports_by_id.values_mut() {
        if label_counts.get(&info.label).copied().unwrap_or(0) > 1
            && let Some(clock) = format_import_clock(&info.id, locale)
        {
            info.label = crate::window_catalog::strings(
                locale,
                "journal.window.body.date.time.before",
                [("date", &info.label), ("time", &clock)],
            );
        }
    }
}

fn humanize_import_source_type(source_type: &str, locale: &str) -> String {
    let message = match source_type {
        "text" => "journal.window.import.import.source.names.text.text",
        "image" => "journal.window.import.import.source.names.image.image",
        "document" => "journal.window.import.import.source.names.document.document",
        "audio_archive" => "journal.window.import.import.source.names.audio.archive.audio.archive",
        other if other.eq_ignore_ascii_case("generic") => "journal.window.items.import.generic",
        // The rest are named for the app they came from.
        _ => return source_type.replace(['_', '-'], " "),
    };
    crate::window_catalog::text(locale, message)
}

fn format_import_date(ts: &str, today: &str, locale: &str) -> String {
    const MONTHS: [&str; 12] = [
        "journal.window.date.months.short.jan",
        "journal.window.date.months.short.feb",
        "journal.window.date.months.short.mar",
        "journal.window.date.months.short.apr",
        "journal.window.date.months.short.may",
        "journal.window.date.months.short.jun",
        "journal.window.date.months.short.jul",
        "journal.window.date.months.short.aug",
        "journal.window.date.months.short.sep",
        "journal.window.date.months.short.oct",
        "journal.window.date.months.short.nov",
        "journal.window.date.months.short.dec",
    ];
    if ts.len() >= 8 && is_date_key(&ts[..8]) {
        let year = &ts[..4];
        let month_idx = ts[4..6]
            .parse::<usize>()
            .ok()
            .and_then(|m| m.checked_sub(1));
        let day = ts[6..8].parse::<u32>().ok();
        if let (Some(month), Some(day)) = (month_idx.and_then(|i| MONTHS.get(i)), day) {
            let month = crate::window_catalog::text(locale, month);
            let day = day.to_string();
            let same_year = today.len() >= 4 && &today[..4] == year;
            return if same_year {
                crate::window_catalog::strings(
                    locale,
                    "journal.window.map.date.short",
                    [("month", &month), ("day", &day)],
                )
            } else {
                crate::window_catalog::strings(
                    locale,
                    "journal.window.map.date.short.year",
                    [("month", &month), ("day", &day), ("year", year)],
                )
            };
        }
    }
    ts.to_owned()
}

fn format_import_clock(ts: &str, locale: &str) -> Option<String> {
    let (_, time_part) = ts.split_once('_')?;
    if time_part.len() < 4 || !time_part[..4].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let hour = time_part[..2].parse::<i8>().ok()?;
    let minute = time_part[2..4].parse::<i8>().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some(solstone_core_convey_http::window_catalog::clock(
        locale, hour, minute,
    ))
}

fn collect_segments_from_imported_json(
    imported: &Value,
    default_stream: &str,
    out: &mut BTreeSet<(String, String, String)>,
) {
    if let Some(arr) = imported.get("segments").and_then(Value::as_array) {
        for seg in arr {
            let day = seg.get("day").and_then(Value::as_str).unwrap_or("");
            let key = seg
                .get("segment")
                .or_else(|| seg.get("key"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let stream = seg
                .get("stream")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(default_stream);
            if is_date_key(day)
                && segment_key(key).as_deref() == Some(key)
                && !stream.is_empty()
                && (stream == DEFAULT_STREAM || is_safe_stream_component(stream))
            {
                out.insert((day.to_owned(), stream.to_owned(), key.to_owned()));
            }
        }
    }
    if let Some(files) = imported.get("all_created_files").and_then(Value::as_array) {
        for raw in files.iter().filter_map(Value::as_str) {
            if let Some(coord) = parse_chronicle_coord_from_path(raw) {
                out.insert(coord);
            }
        }
    }
}

fn collect_segments_from_manifest_row(
    row: &Value,
    default_stream: &str,
    out: &mut BTreeSet<(String, String, String)>,
) {
    let row_stream = row
        .get("stream")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_stream);
    if let Some(segs) = row.get("segments").and_then(Value::as_array) {
        for seg in segs {
            let day = seg.get("day").and_then(Value::as_str).unwrap_or("");
            let key = seg
                .get("key")
                .or_else(|| seg.get("segment"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let stream = seg
                .get("stream")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(row_stream);
            if is_date_key(day)
                && segment_key(key).as_deref() == Some(key)
                && !stream.is_empty()
                && (stream == DEFAULT_STREAM || is_safe_stream_component(stream))
            {
                out.insert((day.to_owned(), stream.to_owned(), key.to_owned()));
            }
        }
    }
}

fn parse_chronicle_coord_from_path(raw: &str) -> Option<(String, String, String)> {
    let normalized = raw.replace('\\', "/");
    let rest = normalized
        .split_once("chronicle/")
        .map(|(_, tail)| tail)
        .unwrap_or(&normalized);
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() >= 3 && is_date_key(parts[0]) {
        if segment_key(parts[1]).as_deref() == Some(parts[1]) {
            return Some((
                parts[0].to_owned(),
                DEFAULT_STREAM.to_owned(),
                parts[1].to_owned(),
            ));
        }
        if is_safe_stream_component(parts[1]) && segment_key(parts[2]).as_deref() == Some(parts[2])
        {
            return Some((
                parts[0].to_owned(),
                parts[1].to_owned(),
                parts[2].to_owned(),
            ));
        }
    }
    None
}

/// The days up to today. Unlike `day_dirs` it follows no link.
fn list_live_days(root: &Path, today: &str, degraded: &mut bool) -> Vec<String> {
    let chronicle = root.join("chronicle");
    if !is_real_dir(&chronicle) {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(&chronicle) else {
        *degraded = true;
        return Vec::new();
    };
    let mut days = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            *degraded = true;
            continue;
        };
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !is_date_key(&name) || name.as_str() > today {
            continue;
        }
        if !is_real_dir(&entry.path()) {
            continue;
        }
        days.push(name);
    }
    days.sort_by(|a, b| b.cmp(a));
    days
}

fn segment_mtime_and_live(seg_dir: &Path) -> (Option<SystemTime>, bool) {
    match owner_deletion_state_with_mtime(seg_dir) {
        Ok(stamp) => (
            stamp.modified,
            stamp.is_real_dir && stamp.state == OwnerDeletionState::Live,
        ),
        Err(_) => (dir_mtime(seg_dir), false),
    }
}

fn segment_is_live(seg_dir: &Path) -> bool {
    segment_mtime_and_live(seg_dir).1
}

/// How much of each row a segment scan builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowDetail {
    /// Every field the list response serializes.
    Full,
    /// The same rows in the same order, but only the fields that decide
    /// counts, scope membership and order: `id`, `kind`, `sub`, `sort_key`,
    /// `source_kind`, `source_id`, `source_label`, `day`, `stream`, `segment`.
    Keys,
}

/// A live segment that yielded at least one row during a list scan.
#[derive(Clone)]
struct ScannedSegment {
    day: String,
    stream: String,
    key: String,
    dir: PathBuf,
}

/// A row from a list scan, with where it came from so it can be rebuilt.
#[derive(Clone)]
struct ScannedRow {
    row: ItemRow,
    seg_index: usize,
    position: usize,
}

/// Filtering and sorting need only references into the current day scans.
struct ListRow<'a> {
    row: &'a ItemRow,
    segment: &'a ScannedSegment,
    position: usize,
    found: bool,
}

/// Rebuild the rows of one page in full. Each page segment is scanned again
/// with `RowDetail::Full`, which yields the same rows in the same order, so a
/// row is found again by its position. A row whose segment changed between
/// the two scans is dropped rather than shown with an empty title.
fn hydrate_page(
    root: &Path,
    ctx: &ScanContext,
    page: Vec<ListRow<'_>>,
    locale: &str,
    unread_days: &mut BTreeSet<String>,
) -> Vec<ItemRow> {
    let mut facets = FacetBadgeCache::default();
    let mut full_rows: HashMap<&Path, Vec<Option<ItemRow>>> = HashMap::new();
    let mut out = Vec::with_capacity(page.len());
    for scanned in page {
        let seg = scanned.segment;
        let rows = full_rows.entry(&seg.dir).or_insert_with(|| {
            let mut unread = false;
            let rows = extract_segment_items(
                root,
                ctx,
                Some(&mut facets),
                &mut unread,
                &seg.day,
                &seg.stream,
                &seg.key,
                &seg.dir,
                locale,
                RowDetail::Full,
            );
            if unread {
                unread_days.insert(seg.day.clone());
            }
            rows.into_iter().map(Some).collect()
        });
        if let Some(slot) = rows.get_mut(scanned.position)
            && slot.as_ref().is_some_and(|row| row.id == scanned.row.id)
            && let Some(row) = slot.take()
        {
            out.push(row);
        }
    }
    out
}

fn dir_mtime(path: &Path) -> Option<SystemTime> {
    fs::symlink_metadata(path).ok()?.modified().ok()
}

/// Each child's modification time, read from the child itself.
///
/// Not `DirEntry::metadata`: on Windows that returns the copy of the child's
/// metadata held in the directory listing, which NTFS refreshes only when
/// something opens and closes the child. A subdirectory that just gained an
/// entry keeps its old time there, so a stamp built from the listing can miss
/// a real change and later differ with no change at all. `symlink_metadata`
/// opens the child, as `dir_mtime` does, and is current.
fn dir_child_mtimes(dir: &Path) -> Vec<(String, Option<SystemTime>)> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let mtime = dir_mtime(&entry.path());
        out.push((name, mtime));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn imports_stamp(root: &Path) -> ImportsStamp {
    ImportsStamp {
        records: dir_child_mtimes(&root.join("imports")),
        daylio_records: dir_mtime(&root.join(DAYLIO_RECORDS_DIR)),
    }
}

fn segment_stamp(seg_dir: &Path) -> SegmentStamp {
    let (modified, live) = segment_mtime_and_live(seg_dir);
    let inside = |name: &str| live.then(|| dir_mtime(&seg_dir.join(name))).flatten();
    let items = inside(segment_items::ITEMS_DIR);
    SegmentStamp {
        dir: seg_dir.to_path_buf(),
        modified,
        live,
        talents: inside("talents"),
        items,
        each_item: items.map_or_else(Vec::new, |_| {
            dir_child_mtimes(&seg_dir.join(segment_items::ITEMS_DIR))
        }),
    }
}

fn cached_day_still_valid(root: &Path, day: &str, cached: &CachedDayScan) -> bool {
    let day_dir = root.join("chronicle").join(day);
    if dir_mtime(&day_dir) != cached.stamp.day_mtime {
        return false;
    }
    if dir_child_mtimes(&day_dir) != cached.stamp.stream_mtimes {
        return false;
    }
    cached
        .stamp
        .segments
        .iter()
        .all(|stamp| segment_stamp(&stamp.dir) == *stamp)
}

fn scan_day(
    root: &Path,
    ctx: &ScanContext,
    day: &str,
    locale: &str,
    detail: RowDetail,
) -> CachedDayScan {
    let mut facets = FacetBadgeCache::default();
    let day_dir = root.join("chronicle").join(day);
    let day_mtime = dir_mtime(&day_dir);
    let stream_mtimes = dir_child_mtimes(&day_dir);
    let mut degraded = false;
    let mut segments_out: Vec<ScannedSegment> = Vec::new();
    let mut rows_out: Vec<ScannedRow> = Vec::new();
    let mut segment_stamps: Vec<SegmentStamp> = Vec::new();

    match read_day_segments(root, PathOrDay::Day(day), |_| true) {
        Ok(listed) => {
            degraded |= !listed.unread.is_empty();
            for seg in listed.segments {
                let seg_path = seg.path().to_path_buf();
                // Stamped before it is read, so a write between the two is seen.
                let stamp = segment_stamp(&seg_path);
                let live = stamp.live;
                segment_stamps.push(stamp);
                let stream = stream_name_of(seg.stream());
                if !live {
                    continue;
                }
                let extracted = extract_segment_items(
                    root,
                    ctx,
                    Some(&mut facets),
                    &mut degraded,
                    day,
                    &stream,
                    seg.key(),
                    &seg_path,
                    locale,
                    detail,
                );
                if extracted.is_empty() {
                    continue;
                }
                let seg_index = segments_out.len();
                segments_out.push(ScannedSegment {
                    day: day.to_owned(),
                    stream,
                    key: seg.key().to_owned(),
                    dir: seg_path,
                });
                for (position, item) in extracted.into_iter().enumerate() {
                    rows_out.push(ScannedRow {
                        row: item,
                        seg_index,
                        position,
                    });
                }
            }
        }
        Err(_) => {
            degraded = true;
        }
    }

    let mut counts = BTreeMap::from([
        ("documents", 0usize),
        ("notes", 0usize),
        ("transcripts", 0usize),
        ("photos", 0usize),
        ("screenshots", 0usize),
    ]);
    for row in &rows_out {
        *counts.entry(row.row.kind).or_insert(0) += 1;
    }

    CachedDayScan {
        stamp: DayStamp {
            day_mtime,
            stream_mtimes,
            segments: segment_stamps,
        },
        degraded,
        counts,
        segments: segments_out,
        rows: rows_out,
    }
}

/// `work` for every index on a bounded pool, in index order.
fn in_parallel<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if count <= ITEMS_SCAN_WORKERS {
        return (0..count).map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..ITEMS_SCAN_WORKERS)
            .map(|_| {
                scope.spawn(|| {
                    let mut local = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            return local;
                        }
                        local.push((i, work(i)));
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| match handle.join() {
                Ok(local) => local,
                Err(payload) => std::panic::resume_unwind(payload),
            })
            .collect()
    });
    done.sort_unstable_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, value)| value).collect()
}

fn scan_days_keys_with_cache(
    root: &Path,
    ctx: &ScanContext,
    today: &str,
    days: &[String],
    locale: &str,
    mut inventory: Option<std::sync::MutexGuard<'_, ItemsScanCache>>,
    config_stamp: Option<ConfigStamp>,
) -> Vec<Arc<CachedDayScan>> {
    let today_year = today.get(..4).unwrap_or(today);
    let prior_days: HashMap<String, Arc<CachedDayScan>> =
        if let (Some(guard), Some(stamp)) = (inventory.as_mut(), config_stamp.as_ref()) {
            if !ctx.degraded
                && guard.locale == locale
                && guard.today_year == today_year
                && guard.config_stamp.as_ref() == Some(stamp)
            {
                std::mem::take(&mut guard.days)
            } else {
                guard.days.clear();
                guard.words.clear();
                guard.config_stamp = None;
                HashMap::new()
            }
        } else {
            HashMap::new()
        };

    let eval_day = |day: &str| -> Arc<CachedDayScan> {
        if day < today
            && let Some(cached) = prior_days.get(day)
            && cached_day_still_valid(root, day, cached)
        {
            Arc::clone(cached)
        } else {
            Arc::new(scan_day(root, ctx, day, locale, RowDetail::Keys))
        }
    };

    let day_scans = in_parallel(days.len(), |i| eval_day(&days[i]));

    if !ctx.degraded
        && let (Some(mut guard), Some(stamp)) = (inventory, config_stamp)
    {
        let mut updated_days: HashMap<String, Arc<CachedDayScan>> =
            HashMap::with_capacity(days.len());
        for (day, scan) in days.iter().zip(&day_scans) {
            if day.as_str() < today && !scan.degraded {
                updated_days.insert(day.clone(), Arc::clone(scan));
            }
        }
        // Count and ordinary list reads also replace days. Search words hold
        // a strong reference to their scan, so retire them at the same time.
        guard.words.retain(|day, words| {
            updated_days
                .get(day)
                .is_some_and(|scan| Arc::ptr_eq(scan, &words.scan))
        });
        guard.locale = locale.to_owned();
        guard.today_year = today_year.to_owned();
        guard.config_stamp = Some(stamp);
        guard.days = updated_days;
    }

    day_scans
}

/// The order a list is in. Rows of the same moment go by id.
fn newest_first(a: &ItemRow, b: &ItemRow) -> std::cmp::Ordering {
    b.sort_key.cmp(&a.sort_key).then_with(|| a.id.cmp(&b.id))
}

/// The text a search looks through for one row, in lower case. The parts are
/// kept apart so that no match runs from one into the next.
fn search_words(row: &ItemRow) -> String {
    [
        row.title.as_str(),
        &row.source_label,
        row.filename.as_deref().unwrap_or_default(),
        row.format_label.as_deref().unwrap_or_default(),
        row.facet.as_ref().map_or("", |facet| &facet.title),
        &row.snippet,
    ]
    .join("\0")
    .to_lowercase()
}

/// Reads one day's rows in full for their words, and says whether they may be
/// kept: not when a segment changed since the day was scanned, or can't be read.
fn read_day_words(
    root: &Path,
    ctx: &ScanContext,
    scan: &Arc<CachedDayScan>,
    locale: &str,
) -> (DayWords, bool) {
    let mut settled = !scan.degraded;
    let mut facets = FacetBadgeCache::default();
    let mut full = Vec::with_capacity(scan.segments.len());
    for seg in &scan.segments {
        let mut degraded = false;
        full.push(extract_segment_items(
            root,
            ctx,
            Some(&mut facets),
            &mut degraded,
            &seg.day,
            &seg.stream,
            &seg.key,
            &seg.dir,
            locale,
            RowDetail::Full,
        ));
        settled &= !degraded;
    }
    let rows = scan
        .rows
        .iter()
        .map(|scanned| {
            let row = full[scanned.seg_index]
                .iter()
                .find(|row| row.id == scanned.row.id);
            settled &= row.is_some();
            row.map(search_words).unwrap_or_default()
        })
        .collect();
    let words = DayWords {
        scan: Arc::clone(scan),
        rows,
    };
    (words, settled)
}

/// Whether a search finds each row of each day, in the scans' own order.
///
/// Days are read side by side and the words of a day that is over are kept, so
/// a second search reads only what changed. `None` when `stop` was set first;
/// the days read by then are kept for the search that took its place.
#[allow(clippy::too_many_arguments)]
fn find_rows(
    root: &Path,
    ctx: &ScanContext,
    today: &str,
    days: &[String],
    day_scans: &[Arc<CachedDayScan>],
    span: &DaySpan,
    needle: &str,
    locale: &str,
    scan_cache: Option<&Mutex<ItemsScanCache>>,
    stop: &AtomicBool,
) -> Option<Vec<Vec<bool>>> {
    let facet_titles: BTreeMap<String, String> = solstone_core_facets::list_facet_directories(root)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|slug| Some((read_facet_badge(root, &slug)?.title, slug)))
        .map(|(title, slug)| (slug, title))
        .collect();
    let kept: HashMap<String, Arc<DayWords>> = scan_cache.map_or_else(HashMap::new, |cache| {
        let guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        if guard.facet_titles == facet_titles {
            guard.words.clone()
        } else {
            HashMap::new()
        }
    });

    let searched = in_parallel(days.len(), |i| {
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        let scan = &day_scans[i];
        // All keys still contribute to the source inventory. Only the requested
        // days need their text read or searched, even when already in memory.
        if !span.has(&days[i]) {
            return Some((vec![false; scan.rows.len()], None));
        }
        // The scan is only the same one while nothing in its day has changed.
        let same_scan = |words: &&Arc<DayWords>| Arc::ptr_eq(&words.scan, scan);
        let (words, keep) = match kept.get(&days[i]).filter(same_scan) {
            Some(words) => (Arc::clone(words), true),
            None => {
                let (words, settled) = read_day_words(root, ctx, scan, locale);
                (Arc::new(words), settled && days[i].as_str() < today)
            }
        };
        let found: Vec<bool> = words.rows.iter().map(|row| row.contains(needle)).collect();
        Some((found, keep.then_some(words)))
    });

    if let Some(cache) = scan_cache {
        let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        let ItemsScanCache {
            days: scans,
            facet_titles: titles,
            words,
            ..
        } = &mut *guard;
        if *titles != facet_titles {
            *titles = facet_titles;
            words.clear();
        }
        // Words outlive neither their day nor the scan they were read for, and
        // another request may have scanned the day since.
        let current = |day: &String, words: &Arc<DayWords>| {
            scans
                .get(day)
                .is_some_and(|scan| Arc::ptr_eq(scan, &words.scan))
        };
        for (day, read) in days.iter().zip(&searched) {
            if let Some((_, Some(read))) = read
                && current(day, read)
            {
                words.insert(day.clone(), Arc::clone(read));
            }
        }
        words.retain(|day, words| current(day, words));
    }
    searched
        .into_iter()
        .map(|read| read.map(|(found, _)| found))
        .collect()
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn build_list_response(
    root: &Path,
    today: &str,
    scope: &ScopeQuery,
    requested_kind: Option<&'static str>,
    requested_sub: Option<&str>,
    query_text: Option<&str>,
    limit: usize,
    offset: usize,
    locale: &str,
) -> Value {
    build_list_response_cached(
        root,
        today,
        scope,
        requested_kind,
        requested_sub,
        query_text,
        limit,
        offset,
        locale,
        None,
    )
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn build_list_response_cached(
    root: &Path,
    today: &str,
    scope: &ScopeQuery,
    requested_kind: Option<&'static str>,
    requested_sub: Option<&str>,
    query_text: Option<&str>,
    limit: usize,
    offset: usize,
    locale: &str,
    scan_cache: Option<&Mutex<ItemsScanCache>>,
) -> Value {
    build_list_response_until(
        root,
        || today.to_owned(),
        scope,
        requested_kind,
        requested_sub,
        query_text,
        &DaySpan::default(),
        limit,
        offset,
        None,
        locale,
        RowDetail::Keys,
        scan_cache,
        &AtomicBool::new(false),
    )
    .expect("nothing stops this scan")
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
fn build_list_response_scanning(
    root: &Path,
    today: &str,
    scope: &ScopeQuery,
    requested_kind: Option<&'static str>,
    requested_sub: Option<&str>,
    query_text: Option<&str>,
    limit: usize,
    offset: usize,
    locale: &str,
    scan_detail: RowDetail,
) -> Value {
    build_list_response_until(
        root,
        || today.to_owned(),
        scope,
        requested_kind,
        requested_sub,
        query_text,
        &DaySpan::default(),
        limit,
        offset,
        None,
        locale,
        scan_detail,
        None,
        &AtomicBool::new(false),
    )
    .expect("nothing stops this scan")
}

/// The list response, or `None` when `stop` was set before a search was done.
///
/// `RowDetail::Keys` and `RowDetail::Full` give the same response. Keys does
/// less work: rows carry only what decides counts, scopes and order, a search
/// looks through the words kept for each day, and the returned page is rebuilt
/// in full from its own segments.
#[allow(clippy::too_many_arguments)]
fn build_list_response_until(
    root: &Path,
    owner_day: impl FnOnce() -> String,
    scope: &ScopeQuery,
    requested_kind: Option<&'static str>,
    requested_sub: Option<&str>,
    query_text: Option<&str>,
    span: &DaySpan,
    limit: usize,
    offset: usize,
    holding: Option<&str>,
    locale: &str,
    scan_detail: RowDetail,
    scan_cache: Option<&Mutex<ItemsScanCache>>,
    stop: &AtomicBool,
) -> Option<Value> {
    // Take turns building the inventory. A waiting request must see the date,
    // imports and days as they stand when its own scan starts.
    let inventory = scan_cache.map(|cache| cache.lock().unwrap_or_else(|e| e.into_inner()));
    if stop.load(Ordering::Relaxed) {
        return None;
    }
    let today = &owner_day()[..];
    let count_only =
        limit == 0 && matches!(scope, ScopeQuery::All) && query_text.is_none() && span.is_open();
    // Stamped before `ScanContext` reads the records, so a concurrent import
    // cannot pin pre-import rows under a post-import stamp.
    let imports = imports_stamp(root);
    // Always load imports so `limit=0` populates `scan_cache` with the exact same
    // `source_id` / `source_label` / `degraded` state as full list requests.
    let ctx = ScanContext::load(root, true, locale, today);
    let config_stamp = scan_cache.map(|_| ConfigStamp {
        streams: ctx.stream_sources.clone(),
        folders: ctx.folders_by_id.clone(),
        imports,
    });
    let mut degraded = ctx.degraded;

    let days = list_live_days(root, today, &mut degraded);
    if count_only {
        let day_scans =
            scan_days_keys_with_cache(root, &ctx, today, &days, locale, inventory, config_stamp);
        let unread_days = unread_days(&days, &day_scans, span);
        let mut counts = BTreeMap::from([
            ("documents", 0usize),
            ("notes", 0usize),
            ("transcripts", 0usize),
            ("photos", 0usize),
            ("screenshots", 0usize),
        ]);
        for day_scan in &day_scans {
            for (kind, n) in &day_scan.counts {
                *counts.entry(*kind).or_insert(0) += *n;
            }
        }
        let total_all: usize = counts.values().sum();
        let active_kind = requested_kind.unwrap_or("documents");
        return Some(json!({
            "kind": active_kind,
            "sub": "all",
            "scope": {
                "kind": "all",
                "id": Value::Null,
                "label": crate::window_catalog::text(locale, "journal.window.items.scope.all"),
                "enabled_kinds": Value::Null,
                "missing": false,
            },
            "scopes": { "folders": [], "imports": [] },
            "counts": counts,
            "sub_counts": {},
            "total_all": total_all,
            "total_matching": 0,
            "offset": 0,
            "has_more": false,
            "degraded": degraded || !unread_days.is_empty(),
            "degraded_days": named_days(degraded, &unread_days),
            "items": [],
        }));
    }

    let mut all_items: Vec<ListRow<'_>> = Vec::new();
    let mut folder_item_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut import_item_counts: BTreeMap<String, usize> = BTreeMap::new();

    let needle = query_text.map(str::to_lowercase);
    let (day_scans, found) = match scan_detail {
        RowDetail::Keys => {
            let day_scans = scan_days_keys_with_cache(
                root,
                &ctx,
                today,
                &days,
                locale,
                inventory,
                config_stamp,
            );
            let found = match needle.as_deref() {
                Some(needle) => Some(find_rows(
                    root, &ctx, today, &days, &day_scans, span, needle, locale, scan_cache, stop,
                )?),
                None => None,
            };
            (day_scans, found)
        }
        RowDetail::Full => {
            let day_scans: Vec<_> = days
                .iter()
                .map(|day| Arc::new(scan_day(root, &ctx, day, locale, RowDetail::Full)))
                .collect();
            let found = needle.as_deref().map(|needle| {
                let finds = |row: &ScannedRow| search_words(&row.row).contains(needle);
                day_scans
                    .iter()
                    .map(|scan| scan.rows.iter().map(finds).collect())
                    .collect::<Vec<Vec<bool>>>()
            });
            (day_scans, found)
        }
    };
    let mut unread_days = unread_days(&days, &day_scans, span);
    for (day_index, day_scan) in day_scans.iter().enumerate() {
        for (row_index, row) in day_scan.rows.iter().enumerate() {
            if row.row.source_kind == "folder"
                && let Some(fid) = &row.row.source_id
            {
                *folder_item_counts.entry(fid.clone()).or_insert(0) += 1;
            } else if row.row.source_kind == "import"
                && let Some(iid) = &row.row.source_id
            {
                *import_item_counts.entry(iid.clone()).or_insert(0) += 1;
            }
            all_items.push(ListRow {
                row: &row.row,
                segment: &day_scan.segments[row.seg_index],
                position: row.position,
                found: found.as_ref().is_none_or(|days| days[day_index][row_index]),
            });
        }
    }

    // Build scope metadata & filter by scope.
    let (scope_meta, scoped_items): (Value, Vec<ListRow<'_>>) = match scope {
        ScopeQuery::All => (
            json!({
                "kind": "all",
                "id": Value::Null,
                "label": crate::window_catalog::text(locale, "journal.window.items.scope.all"),
                "enabled_kinds": Value::Null,
                "missing": false,
            }),
            all_items,
        ),
        ScopeQuery::Folder(folder_id) => {
            if let Some(folder) = ctx.folders_by_id.get(folder_id) {
                let filtered = all_items
                    .into_iter()
                    .filter(|item| {
                        item.row.source_kind == "folder"
                            && item.row.source_id.as_deref() == Some(folder_id.as_str())
                    })
                    .collect();
                (
                    json!({
                        "kind": "folder",
                        "id": folder.id,
                        "label": folder.name,
                        "enabled_kinds": folder.kinds,
                        "missing": false,
                    }),
                    filtered,
                )
            } else {
                // Folder might still exist in historical segments even if config/folders entry was removed.
                let filtered: Vec<ListRow<'_>> = all_items
                    .into_iter()
                    .filter(|item| {
                        item.row.source_kind == "folder"
                            && item.row.source_id.as_deref() == Some(folder_id.as_str())
                    })
                    .collect();
                let missing = filtered.is_empty();
                let label = filtered
                    .first()
                    .map(|i| i.row.source_label.clone())
                    .unwrap_or_else(|| folder_id.clone());
                (
                    json!({
                        "kind": "folder",
                        "id": folder_id,
                        "label": label,
                        "enabled_kinds": Value::Null,
                        "missing": missing,
                    }),
                    filtered,
                )
            }
        }
        ScopeQuery::Import(import_id) => {
            if let Some(info) = ctx.imports_by_id.get(import_id) {
                let filtered = all_items
                    .into_iter()
                    .filter(|item| {
                        item.row.source_kind == "import"
                            && item.row.source_id.as_deref() == Some(import_id.as_str())
                    })
                    .collect();
                (
                    json!({
                        "kind": "import",
                        "id": info.id,
                        "label": info.label,
                        "enabled_kinds": Value::Null,
                        "missing": false,
                    }),
                    filtered,
                )
            } else {
                (
                    json!({
                        "kind": "import",
                        "id": import_id,
                        "label": import_id,
                        "enabled_kinds": Value::Null,
                        "missing": true,
                    }),
                    Vec::new(),
                )
            }
        }
    };

    // Apply the search and the days across scoped items so kind counts follow both.
    let matched_scope: Vec<ListRow<'_>> = scoped_items
        .into_iter()
        .filter(|item| item.found && span.has(&item.row.day))
        .collect();

    let mut counts = BTreeMap::from([
        ("documents", 0usize),
        ("notes", 0usize),
        ("transcripts", 0usize),
        ("photos", 0usize),
        ("screenshots", 0usize),
    ]);
    for item in &matched_scope {
        *counts.entry(item.row.kind).or_insert(0) += 1;
    }
    let total_all: usize = counts.values().sum();

    // An address that names no kind opens on the item it names, or else on the
    // newest thing there is.
    let active_kind = requested_kind.unwrap_or_else(|| {
        matched_scope
            .iter()
            .find(|item| holding == Some(item.row.id.as_str()))
            .or_else(|| {
                matched_scope
                    .iter()
                    .max_by(|a, b| newest_first(b.row, a.row))
            })
            .map_or("documents", |item| item.row.kind)
    });
    let active_sub = normalize_sub(active_kind, requested_sub);

    let mut sub_counts: BTreeMap<&'static str, usize> = sub_keys_for(active_kind)
        .iter()
        .map(|k| (*k, 0usize))
        .collect();
    let mut kind_items: Vec<ListRow<'_>> = Vec::new();
    for item in matched_scope {
        if item.row.kind != active_kind {
            continue;
        }
        *sub_counts.entry("all").or_insert(0) += 1;
        *sub_counts.entry(item.row.sub).or_insert(0) += 1;
        if active_sub == "all" || item.row.sub == active_sub {
            kind_items.push(item);
        }
    }

    kind_items.sort_by(|a, b| newest_first(a.row, b.row));
    let total_matching = kind_items.len();
    // The page asked for, or the one further down that holds the named item.
    let offset = holding
        .and_then(|id| kind_items.iter().position(|item| item.row.id == id))
        .filter(|index| limit > 0 && !(offset..offset.saturating_add(limit)).contains(index))
        .map_or(offset, |index| index / limit * limit);
    let page: Vec<ListRow<'_>> = kind_items.into_iter().skip(offset).take(limit).collect();
    let has_more = offset.saturating_add(page.len()) < total_matching;
    let page_items: Vec<ItemRow> = match scan_detail {
        RowDetail::Full => page.into_iter().map(|item| item.row.clone()).collect(),
        RowDetail::Keys => hydrate_page(root, &ctx, page, locale, &mut unread_days),
    };

    let mut folder_scopes: Vec<Value> = ctx
        .folders_by_id
        .values()
        .map(|folder| {
            json!({
                "id": folder.id,
                "name": folder.name,
                "kinds": folder.kinds,
                "count": folder_item_counts.get(&folder.id).copied().unwrap_or(0),
            })
        })
        .collect();
    folder_scopes.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or("")
            .to_lowercase()
            .cmp(&b["name"].as_str().unwrap_or("").to_lowercase())
    });

    let mut import_scopes: Vec<Value> = ctx
        .imports_by_id
        .values()
        .filter(|info| import_item_counts.get(&info.id).copied().unwrap_or(0) > 0)
        .map(|info| {
            json!({
                "id": info.id,
                "label": info.label,
                "source_type": info.source_type,
                "source_title": info.source_title,
                "has_filename": info.has_filename,
                "count": import_item_counts.get(&info.id).copied().unwrap_or(0),
            })
        })
        .collect();
    import_scopes.sort_by(|a, b| b["id"].as_str().cmp(&a["id"].as_str()));

    Some(json!({
        "kind": active_kind,
        "sub": active_sub,
        "scope": scope_meta,
        "scopes": {
            "folders": folder_scopes,
            "imports": import_scopes,
        },
        "counts": counts,
        "sub_counts": sub_counts,
        "total_all": total_all,
        "total_matching": total_matching,
        "offset": offset,
        "has_more": has_more,
        "degraded": degraded || !unread_days.is_empty(),
        "degraded_days": named_days(degraded, &unread_days),
        "items": page_items,
    }))
}

/// The days asked for that something in couldn't be read.
fn unread_days(days: &[String], scans: &[Arc<CachedDayScan>], span: &DaySpan) -> BTreeSet<String> {
    days.iter()
        .zip(scans)
        .filter(|(day, scan)| scan.degraded && span.has(day))
        .map(|(day, _)| day.clone())
        .collect()
}

/// Those days newest first, or none when the trouble isn't in them alone.
fn named_days(elsewhere: bool, unread: &BTreeSet<String>) -> Vec<&String> {
    if elsewhere {
        return Vec::new();
    }
    unread.iter().rev().collect()
}

fn stream_name_of(loc: &StreamLocation) -> String {
    match loc {
        StreamLocation::Direct => DEFAULT_STREAM.to_owned(),
        StreamLocation::Named(name) => name.to_string_lossy().into_owned(),
    }
}

fn segment_time_hm(seg_key: &str) -> String {
    if seg_key.len() >= 4 && seg_key.as_bytes()[..4].iter().all(u8::is_ascii_digit) {
        format!("{}:{}", &seg_key[0..2], &seg_key[2..4])
    } else {
        String::new()
    }
}

fn segment_sort_key(day: &str, seg_key: &str, event_at: Option<&str>) -> String {
    if let Some(at) = event_at
        && at.len() >= 19
    {
        return at.to_owned();
    }
    let hhmmss = seg_key.split('_').next().unwrap_or("000000");
    let padded = if hhmmss.len() == 6 && hhmmss.bytes().all(|b| b.is_ascii_digit()) {
        hhmmss
    } else {
        "000000"
    };
    format!("{day}T{padded}")
}

fn percent_encode_query_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                out.push('%');
                let hi = (byte >> 4) & 0x0f;
                let lo = byte & 0x0f;
                out.push(
                    char::from_digit(u32::from(hi), 16)
                        .unwrap()
                        .to_ascii_uppercase(),
                );
                out.push(
                    char::from_digit(u32::from(lo), 16)
                        .unwrap()
                        .to_ascii_uppercase(),
                );
            }
        }
    }
    out
}

fn segment_rel(day: &str, stream: &str, seg_key: &str) -> String {
    if stream == DEFAULT_STREAM {
        format!("{day}/{seg_key}")
    } else {
        format!("{day}/{stream}/{seg_key}")
    }
}

fn serve_file_url(day: &str, stream: &str, seg_key: &str, filename: &str) -> String {
    format!(
        "/app/transcripts/api/serve_file/{}/{}",
        segment_rel(day, stream, seg_key),
        percent_encode_query_value(filename)
    )
}

fn day_href_for(day: &str, stream: &str, seg_key: &str, tab: Option<&str>) -> String {
    let stream_q = format!("?stream={}", percent_encode_query_value(stream));
    match tab {
        Some(tab_id) => format!("/app/memories/{day}{stream_q}#{seg_key}/{tab_id}"),
        None => format!("/app/memories/{day}{stream_q}#{seg_key}"),
    }
}

fn email_item_day_href(day: &str, stream: &str, seg_key: &str, item_id: &str) -> String {
    format!("/app/memories/{day}?stream={stream}&item={item_id}#{seg_key}/transcript")
}

fn email_item_preview_url(day: &str, stream: &str, seg_key: &str, item_id: &str) -> String {
    format!("/app/transcripts/api/segment/{day}/{stream}/{seg_key}/items/{item_id}/preview")
}

// ── Splitters for multi-file watched-folder and Obsidian markdown ───────────

#[derive(Clone, Debug)]
struct SplitDoc {
    title: String,
    source_path: Option<String>,
    format: Option<String>,
    pages: Option<u64>,
    markdown: String,
}

/// Split `document_transcript.md` along real document preambles (`# <title>`
/// followed by `**Type:** Document`), never splitting on internal header `---`
/// or body horizontal rules.
fn split_document_markdown(raw: &str) -> Vec<SplitDoc> {
    let lines: Vec<&str> = raw.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let mut starts: Vec<usize> = Vec::new();
    let mut in_fence = false;
    for idx in 0..lines.len() {
        let trimmed = lines[idx].trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if lines[idx].starts_with("# ")
            && next_non_empty_line(&lines, idx + 1) == Some("**Type:** Document")
        {
            starts.push(idx);
        }
    }

    if starts.is_empty() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        return vec![parse_single_doc_chunk(trimmed)];
    }

    let mut out = Vec::with_capacity(starts.len());
    for (pos, &start) in starts.iter().enumerate() {
        let mut end = if pos + 1 < starts.len() {
            starts[pos + 1]
        } else {
            lines.len()
        };
        // Trim trailing inter-document `---` separator and blank lines belonging to the join.
        while end > start && lines[end - 1].trim().is_empty() {
            end -= 1;
        }
        if pos + 1 < starts.len() && end > start && lines[end - 1].trim() == "---" {
            end -= 1;
            while end > start && lines[end - 1].trim().is_empty() {
                end -= 1;
            }
        }
        let chunk = lines[start..end].join("\n");
        if !chunk.trim().is_empty() {
            out.push(parse_single_doc_chunk(&chunk));
        }
    }
    out
}

fn next_non_empty_line<'a>(lines: &'a [&'a str], mut idx: usize) -> Option<&'a str> {
    while idx < lines.len() {
        let trimmed = lines[idx].trim();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
        idx += 1;
    }
    None
}

fn parse_single_doc_chunk(chunk: &str) -> SplitDoc {
    let lines: Vec<&str> = chunk.lines().collect();
    let mut title = String::new();
    let mut source_path = None;
    let mut format = None;
    let mut pages = None;
    let mut saw_doc_type = false;
    let mut header_sep_idx = None;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if idx == 0
            && let Some(h) = trimmed.strip_prefix("# ")
        {
            title = h.trim().to_owned();
            continue;
        }
        if idx > 12 {
            break;
        }
        if trimmed == "---" {
            header_sep_idx = Some(idx);
            break;
        }
        if trimmed == "**Type:** Document" {
            saw_doc_type = true;
        } else if let Some(rest) = trimmed
            .strip_prefix("**Source:**")
            .or_else(|| trimmed.strip_prefix("**File:**"))
        {
            let val = rest.trim();
            if !val.is_empty() {
                source_path = Some(val.to_owned());
            }
        } else if let Some(rest) = trimmed.strip_prefix("**Format:**") {
            let val = rest.trim();
            if !val.is_empty() {
                format = Some(val.to_owned());
            }
        } else if let Some(rest) = trimmed.strip_prefix("**Pages:**") {
            pages = rest.trim().parse::<u64>().ok();
        }
    }
    if title.is_empty() {
        title = source_path
            .as_deref()
            .map(basename_of)
            .unwrap_or("document")
            .to_owned();
    }
    let body_markdown = if saw_doc_type
        && let Some(sep_idx) = header_sep_idx
        && sep_idx + 1 < lines.len()
    {
        let tail = lines[sep_idx + 1..].join("\n");
        let trimmed_tail = tail.trim();
        if trimmed_tail.is_empty() {
            chunk.to_owned()
        } else {
            trimmed_tail.to_owned()
        }
    } else {
        chunk.to_owned()
    };
    SplitDoc {
        title,
        source_path,
        format,
        pages,
        markdown: body_markdown,
    }
}

#[derive(Clone, Debug)]
struct SplitNote {
    title: String,
    source_path: Option<String>,
    markdown: String,
    snippet: String,
}

impl SplitNote {
    /// A note kept as a file arrives titled with its file name. Title it with
    /// its own first heading or line, let the preview go on from there, and
    /// leave out the file name and path the reader's header already shows.
    ///
    /// An entry that says what happened to a note (edited, renamed, removed)
    /// holds only what changed, so its first line isn't the note's and the
    /// file name stays.
    fn with_own_title(mut self) -> Self {
        if self.source_path.is_none() {
            return self;
        }
        let lines: Vec<&str> = self.markdown.lines().skip(2).collect();
        let head = lines
            .iter()
            .position(|line| line.trim().is_empty())
            .unwrap_or(lines.len());
        let whole = lines[..head]
            .iter()
            .all(|line| line.starts_with("Tags: ") || line.starts_with("Links: "));
        let opening = whole.then(|| note_opening(&lines[head..])).flatten();
        let markdown = lines.join("\n").trim().to_owned();
        if let Some((title, rest)) = opening {
            self.title = title;
            self.snippet = extract_snippet(&rest);
        }
        if !markdown.is_empty() {
            self.markdown = markdown;
        }
        self
    }

    /// An untitled Day One entry is filed under its day, and earlier imports
    /// filed it under the export's file name. Title it with its own opening
    /// words, or with the label of a photo above them, which the importer took
    /// from the entry. No file by that name ever existed, so none is passed on.
    fn with_day_one_title(mut self) -> Self {
        // A blank title used to leave only the extension.
        let export_name = self.title == ".md" || self.title.to_ascii_lowercase().ends_with(".json");
        let day = self.title.len() == 10 && self.title.parse::<jiff::civil::Date>().is_ok();
        if self.source_path.is_none() || !(export_name || day) {
            return self;
        }
        let lines: Vec<&str> = self.markdown.lines().skip(2).collect();
        // The author, when the export names one, stands right under the source.
        let head = lines
            .iter()
            .position(|line| line.trim().is_empty())
            .unwrap_or(lines.len());
        let (words, attachment) = without_day_one_attachments(&lines[head..]);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let (title, rest) = match (day_one_opening(&words), attachment) {
            (Some(opening), Some((label, leads))) if !leads || same_opening(&label, &opening.0) => {
                opening
            }
            (Some(opening), None) => opening,
            (_, attachment) => {
                let title = match attachment {
                    Some((label, _)) => truncate_word_boundary(&label, 68, 24),
                    None if export_name => "Day One".to_owned(),
                    None => self.title,
                };
                (title, words.join("\n"))
            }
        };
        self.snippet = extract_snippet(&rest);
        self.markdown = lines.join("\n").trim().to_owned();
        if self.markdown.is_empty() {
            self.markdown = format!("## {title}");
        }
        self.title = title;
        self.source_path = None;
        self
    }
}

/// The opening of a Day One entry's own words. The importer writes a line above
/// a later edit, and each comment under a line with its author and time.
fn day_one_opening(words: &[&str]) -> Option<(String, String)> {
    let edited = crate::window_catalog::text(
        crate::window_catalog::ENGLISH,
        "journal.window.notes.transcript.edited",
    );
    let start = words
        .iter()
        .position(|line| !line.trim().is_empty() && line.trim() != edited)?;
    let end = words
        .iter()
        .position(|line| {
            line.trim()
                .rsplit(' ')
                .next()
                .is_some_and(|stamp| stamp.parse::<jiff::Timestamp>().is_ok())
        })
        .unwrap_or(words.len());
    let (title, mut rest) = note_opening(words.get(start..end)?)?;
    for line in &words[end..] {
        rest.push('\n');
        rest.push_str(line);
    }
    Some((title, rest))
}

/// Whether an attachment's label repeats the line below it. The importer cuts a
/// long label short and drops a list marker from its front.
fn same_opening(label: &str, title: &str) -> bool {
    let (label, title) = (label.trim_end_matches('…'), title.trim_end_matches('…'));
    label.starts_with(title)
        || title.starts_with(label)
        || label.ends_with(title)
        || title.ends_with(label)
}

/// Day One text with its photos and recordings taken out, the first one's
/// label, and whether that one stands above every word.
fn without_day_one_attachments(lines: &[&str]) -> (Vec<String>, Option<(String, bool)>) {
    let mut words: Vec<String> = Vec::with_capacity(lines.len());
    let mut first = None;
    for line in lines {
        let mut line = (*line).to_owned();
        while let Some(at) = ["](/app/transcripts/", "](dayone-moment:"]
            .iter()
            .find_map(|target| line.find(target))
            && let Some(start) = line[..at].rfind('[')
            && let Some(len) = line[at..].find(')')
        {
            let label = strip_inline_markdown(&line[start + 1..at]);
            // Early imports labelled a recording with its generated file name.
            let generated = label.split_once('.').is_some_and(|(name, _)| {
                name.len() == 32 && name.bytes().all(|b| b.is_ascii_hexdigit())
            });
            if first.is_none() && !label.is_empty() && !generated {
                let leads = line[..start].trim().is_empty()
                    && words.iter().all(|line| line.trim().is_empty());
                first = Some((without_attachment_number(&label), leads));
            }
            let start = line[..start].strip_suffix('!').map_or(start, str::len);
            line.replace_range(start..=at + len, "");
        }
        words.push(line);
    }
    (words, first)
}

/// `Garden walk (photo 2)` as `Garden walk`.
fn without_attachment_number(label: &str) -> String {
    let index = label
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|digits| !digits.is_empty())
        .unwrap_or_default();
    [
        "journal.window.stored.image.entry.numbered",
        "journal.window.stored.attachment.entry.numbered.pdf",
        "journal.window.stored.attachment.entry.numbered.audio",
        "journal.window.stored.attachment.entry.numbered.video",
    ]
    .iter()
    .find_map(|id| {
        let number = crate::window_catalog::render(
            crate::window_catalog::ENGLISH,
            id,
            &[
                ("title", crate::window_catalog::CopyValue::String("")),
                ("index", crate::window_catalog::CopyValue::String(index)),
            ],
        );
        label.strip_suffix(number.as_str())
    })
    .unwrap_or(label)
    .to_owned()
}

/// A note's first heading or line that says something, and the text after it.
fn note_opening(lines: &[&str]) -> Option<(String, String)> {
    let mut start = lines.iter().position(|line| !line.trim().is_empty())?;
    if lines[start].trim() == "---"
        && let Some(end) = lines[start + 1..]
            .iter()
            .position(|line| matches!(line.trim(), "---" | "..."))
    {
        start += end + 2;
    }
    for (at, line) in lines.iter().enumerate().skip(start) {
        let line = line.trim();
        let only_tags = line
            .split_whitespace()
            .all(|word| word.starts_with('#') && !word.trim_start_matches('#').is_empty());
        if only_tags
            || ["```", "~~~", "![", "<!--"]
                .iter()
                .any(|s| line.starts_with(s))
        {
            continue;
        }
        let plain = strip_inline_markdown(line.trim_start_matches('#'));
        let text = ["[ ] ", "[x] ", "[X] "]
            .iter()
            .find_map(|mark| plain.strip_prefix(mark))
            .unwrap_or(&plain);
        if !text.contains(char::is_alphanumeric) {
            continue;
        }
        let title = truncate_word_boundary(text, 68, 24);
        let mut rest = match title.strip_suffix('…') {
            Some(kept) if title != text => format!("…{}\n", text[kept.len()..].trim_start()),
            _ => String::new(),
        };
        rest.push_str(&lines[at + 1..].join("\n"));
        return Some((title, rest));
    }
    None
}

/// Split `note_transcript.md` written by `obsidian::render_transcript_document`:
/// each note begins with `## <title>` immediately followed by `Source: <path>`.
/// Internal `## Subheading` lines inside a note body are preserved intact.
fn split_note_markdown(raw: &str) -> Vec<SplitNote> {
    let lines: Vec<&str> = raw.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let mut starts: Vec<usize> = Vec::new();
    let mut in_fence = false;
    for idx in 0..lines.len() {
        let trimmed = lines[idx].trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if lines[idx].starts_with("## ")
            && lines
                .get(idx + 1)
                .is_some_and(|next| next.starts_with("Source: "))
        {
            starts.push(idx);
        }
    }

    if starts.is_empty() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        let title = first_heading_or_line(trimmed).unwrap_or_else(|| "note".to_owned());
        return vec![SplitNote {
            title,
            source_path: None,
            markdown: trimmed.to_owned(),
            snippet: extract_snippet(trimmed),
        }];
    }

    let mut out = Vec::with_capacity(starts.len());
    for (pos, &start) in starts.iter().enumerate() {
        let mut end = if pos + 1 < starts.len() {
            starts[pos + 1]
        } else {
            lines.len()
        };
        while end > start && lines[end - 1].trim().is_empty() {
            end -= 1;
        }
        out.push(split_note_chunk(&lines[start..end]));
    }
    out
}

fn split_note_chunk(lines: &[&str]) -> SplitNote {
    // Shown as text, not as Markdown, so an importer's escapes are read here.
    let plain = |line: &str| solstone_core_format::markdown::plain_text_from_literal(line.trim());
    let title = plain(lines[0].strip_prefix("## ").unwrap_or(""));
    let source_path = lines
        .get(1)
        .and_then(|l| l.strip_prefix("Source: "))
        .map(plain)
        .filter(|s| !s.is_empty());
    let markdown = lines.join("\n");
    SplitNote {
        title: if title.is_empty() {
            source_path
                .as_deref()
                .map(basename_of)
                .unwrap_or("note")
                .to_owned()
        } else {
            title
        },
        // The title and path stand above the note's own words.
        snippet: extract_snippet(&lines[if source_path.is_some() { 2 } else { 0 }..].join("\n")),
        source_path,
        markdown,
    }
}

// Day One wraps each entry so it can reconcile later edits. An owner's
// Markdown inside the block can itself contain headings and source lines.
fn split_import_notes(raw: &str, stream: &str) -> Vec<SplitNote> {
    if stream != "import.day_one" {
        return split_note_markdown(raw);
    }
    let mut notes = Vec::new();
    let mut lines = Vec::new();
    let mut entry_id = None;
    for line in raw.lines() {
        if entry_id.is_none()
            && let Some(id) = line
                .strip_prefix("<!-- Day One ")
                .and_then(|s| s.strip_suffix(" -->"))
            && id.len() == 32
            && id.bytes().all(|b| b.is_ascii_hexdigit())
        {
            notes.extend(split_note_markdown(&lines.join("\n")));
            lines.clear();
            entry_id = Some(id);
        } else if let Some(id) = entry_id
            && let Some((close_id, digest)) = line
                .strip_prefix("<!-- /Day One ")
                .and_then(|s| s.strip_suffix(" -->"))
                .and_then(|s| s.split_once(' '))
            && close_id == id
            && digest.len() == 64
            && digest.bytes().all(|b| b.is_ascii_hexdigit())
        {
            push_day_one_entry(&mut notes, &lines);
            lines.clear();
            entry_id = None;
        } else {
            lines.push(line);
        }
    }
    if entry_id.is_some() {
        push_day_one_entry(&mut notes, &lines);
    } else {
        notes.extend(split_note_markdown(&lines.join("\n")));
    }
    notes
}

fn push_day_one_entry(notes: &mut Vec<SplitNote>, lines: &[&str]) {
    if lines.first().is_some_and(|s| s.starts_with("## ")) {
        notes.push(split_note_chunk(lines).with_day_one_title());
    } else {
        notes.extend(split_note_markdown(&lines.join("\n")));
    }
}

fn basename_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn is_synthetic_photo_heading(heading: &str) -> bool {
    matches!(
        heading.trim().to_ascii_lowercase().as_str(),
        "library_photo" | "original" | "original.jpg" | "original.png" | "image"
    )
}

/// The label a photo's caption file puts over the words read in the photo.
fn is_photo_text_label(line: &str) -> bool {
    line.trim()
        .strip_prefix('>')
        .is_some_and(|rest| rest.trim_start().starts_with("[visible text"))
}

/// What the journal wrote about a photo, and the words it read in it.
fn split_photo_caption(raw: &str) -> (String, Option<String>) {
    let lines: Vec<&str> = raw.lines().collect();
    let Some(label) = lines.iter().position(|line| is_photo_text_label(line)) else {
        return (clean_photo_caption_markdown(raw), None);
    };
    let words = lines[label + 1..]
        .iter()
        .map(|line| {
            let line = line.trim();
            line.strip_prefix('>').map_or(line, str::trim_start)
        })
        .collect::<Vec<_>>()
        .join("\n");
    let written = lines[..label].join("\n");
    let written = if written.trim().is_empty() {
        String::new()
    } else {
        clean_photo_caption_markdown(&written)
    };
    let words = words.trim();
    (written, (!words.is_empty()).then(|| words.to_owned()))
}

/// Strip the synthetic header preamble (`# library_photo`, `**Type:** Image`,
/// `**Format:** ...`, `**Dimensions:** ...`, `**Date:** ...`, `---`) and the
/// `[image description...]` banner from an auto-generated photo caption so the
/// reader shows only clean description prose.
fn clean_photo_caption_markdown(raw: &str) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    let mut start = 0usize;
    let mut saw_image_type = false;
    let mut sep_idx = None;
    for (idx, line) in lines.iter().enumerate().take(14) {
        let trimmed = line.trim();
        if trimmed == "**Type:** Image" || trimmed.starts_with("**Format:**") {
            saw_image_type = true;
        }
        if trimmed == "---" && saw_image_type {
            sep_idx = Some(idx);
            break;
        }
    }
    if let Some(sep) = sep_idx {
        start = sep + 1;
    } else if let Some(first_non_empty) = lines.iter().position(|l| !l.trim().is_empty()) {
        let trimmed = lines[first_non_empty].trim();
        if let Some(heading) = trimmed.strip_prefix("# ")
            && is_synthetic_photo_heading(heading)
        {
            start = first_non_empty + 1;
        }
    }

    let body = &lines[start..];
    let mut cleaned: Vec<String> = Vec::with_capacity(body.len());
    let mut in_model_quote = false;
    for line in body {
        let trimmed = line.trim();
        if trimmed.starts_with('>') && trimmed.to_ascii_lowercase().contains("[image description") {
            in_model_quote = true;
            continue;
        }
        if in_model_quote {
            if let Some(rest) = trimmed.strip_prefix('>') {
                let inner = rest.trim_start();
                if inner.is_empty() && cleaned.is_empty() {
                    continue;
                }
                cleaned.push(inner.to_owned());
                continue;
            }
            if trimmed.is_empty() && cleaned.is_empty() {
                continue;
            }
            in_model_quote = false;
        }
        if cleaned.is_empty() && trimmed.is_empty() {
            continue;
        }
        cleaned.push((*line).to_owned());
    }
    let out = cleaned.join("\n").trim().to_owned();
    if out.is_empty() {
        raw.trim().to_owned()
    } else {
        out
    }
}

fn is_unavailable_caption_line(text: &str) -> bool {
    let lower = text.trim().to_ascii_lowercase();
    lower == "unavailable"
        || lower.starts_with("unavailable —")
        || lower.starts_with("unavailable -")
        || lower.starts_with("[page text unavailable")
}

fn truncate_word_boundary(text: &str, max_chars: usize, min_break: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_owned();
    }
    let cut: String = trimmed.chars().take(max_chars).collect();
    let bounded = cut
        .rfind(char::is_whitespace)
        .filter(|&i| i >= min_break)
        .map(|i| cut[..i].trim_end())
        .unwrap_or(cut.trim_end());
    format!("{bounded}…")
}

/// A transcript row's preview: its first words, from where the title stops when
/// the title is those words.
fn transcript_snippet(title: &str, turns: &[TurnRow]) -> String {
    let words = (turns.iter().take(3))
        .map(|turn| turn.text.trim())
        .collect::<Vec<_>>()
        .join(" ");
    let said = title.trim_end_matches('…').trim();
    let rest = (words.strip_prefix(said))
        .filter(|rest| {
            let cut = title.ends_with('…') || !rest.starts_with(char::is_alphanumeric);
            !said.is_empty() && cut
        })
        .unwrap_or(&words);
    rest.trim_start().chars().take(160).collect()
}

fn strip_inline_markdown(input: &str) -> String {
    let trimmed = input.trim().trim_start_matches('>').trim();
    let trimmed = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
        .unwrap_or(trimmed);
    let chars: Vec<char> = trimmed.chars().collect();
    let mut out = String::with_capacity(trimmed.len());
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() && chars[i + 1].is_ascii_punctuation() {
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if ch == '&'
            && let Some((name, shown)) = solstone_core_format::markdown::ENTITIES
                .into_iter()
                .find(|(name, _)| chars[i..].iter().copied().take(name.len()).eq(name.chars()))
        {
            out.push(shown);
            i += name.len();
            continue;
        }
        if ch == '`' || ch == '*' {
            i += 1;
            continue;
        }
        if ch == '_' {
            let prev_alnum = i > 0 && chars[i - 1].is_alphanumeric();
            let next_alnum = i + 1 < chars.len() && chars[i + 1].is_alphanumeric();
            if chars.get(i + 1) == Some(&'_') {
                i += 2;
                continue;
            }
            if !prev_alnum || !next_alnum {
                i += 1;
                continue;
            }
        }
        if ch == '['
            && chars.get(i + 1) == Some(&'[')
            && let Some(close_rel) = chars[i + 2..].windows(2).position(|w| w == [']', ']'])
        {
            // `[[page|label]]` reads as its label, or as the page.
            let link: String = chars[i + 2..i + 2 + close_rel].iter().collect();
            out.push_str(link.rsplit('|').next().unwrap_or(&link));
            i += close_rel + 4;
            continue;
        }
        if ch == '['
            && let Some(close_rel) = chars[i + 1..].iter().position(|&c| c == ']')
        {
            let close_idx = i + 1 + close_rel;
            if chars.get(close_idx + 1) == Some(&'(')
                && let Some(paren_rel) = chars[close_idx + 2..].iter().position(|&c| c == ')')
            {
                let label: String = chars[i + 1..close_idx].iter().collect();
                out.push_str(&strip_inline_markdown(&label));
                i = close_idx + 2 + paren_rel + 1;
                continue;
            }
        }
        out.push(ch);
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn photo_title_from_caption(markdown: &str) -> Option<String> {
    if let Some(heading) = first_heading_or_line(markdown)
        && !is_synthetic_photo_heading(&heading)
    {
        let unescaped = solstone_core_format::markdown::plain_text_from_literal(
            heading
                .trim()
                .trim_start_matches(['#', '>', '-', '*'])
                .trim(),
        );
        if !unescaped.is_empty() && !is_unavailable_caption_line(&unescaped) {
            return Some(unescaped);
        }
        return None;
    }
    let body = clean_photo_caption_markdown(markdown);
    for line in body.lines() {
        let trimmed = line.trim().trim_start_matches(['#', '>', '-', '*']).trim();
        if trimmed.is_empty()
            || trimmed == "---"
            || trimmed.starts_with("**")
            || is_synthetic_photo_heading(trimmed)
        {
            continue;
        }
        let unescaped = solstone_core_format::markdown::plain_text_from_literal(trimmed);
        if unescaped.trim().is_empty() || is_unavailable_caption_line(&unescaped) {
            continue;
        }
        return Some(truncate_word_boundary(&unescaped, 68, 24));
    }
    None
}

fn is_screen_ocr_notice_line(trimmed: &str, locale: &str) -> bool {
    let stripped = trimmed.trim_start_matches('>').trim();
    if stripped.is_empty() {
        return false;
    }
    let lower = stripped.to_ascii_lowercase();
    if lower.starts_with("text recognized from your screens.") {
        return true;
    }
    let localized =
        solstone_core_cli_copy::render_for(locale, "journal.cli.describe.stored.note.ocr", &[]);
    let localized_trimmed = localized.trim();
    !localized_trimmed.is_empty() && stripped == localized_trimmed
}

fn is_screen_ocr_timed_heading(trimmed: &str) -> bool {
    let Some(rest) = trimmed.strip_prefix('#') else {
        return false;
    };
    let heading = rest.trim_start_matches('#').trim();
    let bytes = heading.as_bytes();
    // Matches clock headings like "0:00", "12:04", "0:00 — browser", "12:04 - app".
    let digit_prefix = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    (1..=2).contains(&digit_prefix)
        && bytes.get(digit_prefix) == Some(&b':')
        && bytes
            .get(digit_prefix + 1..digit_prefix + 3)
            .is_some_and(|m| m.iter().all(u8::is_ascii_digit))
}

fn clean_screen_text_for_preview(markdown: &str, locale: &str) -> String {
    let mut kept = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim();
        if is_screen_ocr_notice_line(trimmed, locale) {
            continue;
        }
        kept.push(line);
    }
    kept.join("\n")
}

fn clean_screen_text_for_detail(markdown: &str, locale: &str) -> String {
    let preview = clean_screen_text_for_preview(markdown, locale);
    let kept: Vec<&str> = preview
        .lines()
        .filter(|line| !is_screen_ocr_timed_heading(line.trim()))
        .collect();
    let out = kept.join("\n").trim().to_owned();
    if out.is_empty() {
        preview.trim().to_owned()
    } else {
        out
    }
}

/// What one word in the top line of a screen is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarWord {
    Clock,
    Weekday,
    Month,
    /// Up to three digits: a day, or a battery without its sign.
    Number,
    /// A network or a battery percentage.
    Signal,
    /// A symbol or a stray letter read from an icon.
    Mark,
    Dash,
    Word,
}

/// Whether a word is what signal bars or dots read as: "ll", "Il", "ooo", "oo•o".
fn signal_bars(word: &str) -> bool {
    let bars = word.chars().count() <= 3 && word.chars().all(|c| matches!(c, 'l' | 'i'));
    let mut dots = word.chars().filter(|c| c.is_alphanumeric()).peekable();
    bars || (dots.peek().is_some() && dots.all(|c| c == 'o'))
}

fn bar_word(raw: &str, locale: &str) -> BarWord {
    const WEEKDAYS: [&str; 7] = [
        "sunday",
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
    ];
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    if matches!(raw, "-" | "–" | "—") {
        return BarWord::Dash;
    }
    let bare = |s: &str| {
        s.trim_matches(|c: char| !c.is_alphanumeric() && c != '%')
            .to_lowercase()
    };
    let word = bare(raw);
    let digits = |s: &str, len: std::ops::RangeInclusive<usize>| {
        len.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
    };
    let clock = word
        .strip_suffix("am")
        .or_else(|| word.strip_suffix("pm"))
        .unwrap_or(&word);
    // The signal bars beside a clock can be read as one more digit.
    if let Some((hour, minute)) = clock.split_once(':')
        && digits(hour, 1..=2)
        && digits(minute, 2..=3)
        && hour.parse::<u8>().is_ok_and(|h| h < 24)
        && minute[..2].parse::<u8>().is_ok_and(|m| m < 60)
    {
        return BarWord::Clock;
    }
    if digits(&word, 1..=3) {
        return BarWord::Number;
    }
    if word.is_empty() || (word.len() == 1 && word.is_ascii()) || signal_bars(&word) {
        return BarWord::Mark;
    }
    let network = ["5g", "4g", "3g", "lte"].iter().any(|name| {
        word.strip_prefix(name).is_some_and(|rest| {
            matches!(rest, "e" | "uc" | "uw") || !rest.contains(|c: char| c.is_ascii_alphabetic())
        })
    });
    if network || word == "sos" || word.strip_suffix('%').is_some_and(|n| digits(n, 1..=3)) {
        return BarWord::Signal;
    }
    let english = |names: &[&str]| word.len() >= 3 && names.iter().any(|n| n.starts_with(&word));
    let named = |list: &str, names: &[&str]| {
        locale != crate::window_catalog::ENGLISH
            && names.iter().any(|name| {
                let id = format!("journal.window.date.{list}.short.{}", &name[..3]);
                bare(&crate::window_catalog::text(locale, &id)) == word
            })
    };
    if english(&WEEKDAYS) || named("weekdays", &WEEKDAYS) {
        BarWord::Weekday
    } else if english(&MONTHS) || word.contains('月') || named("months", &MONTHS) {
        BarWord::Month
    } else {
        BarWord::Word
    }
}

/// The status bar at the top of a screen's text, read line by line.
#[derive(Default)]
struct StatusBar {
    clock_seen: bool,
    /// Whether an app's or carrier's name was already taken.
    named: bool,
}

/// Each word of a line, as the status bar would have it. "am" and "pm" straight
/// after a clock belong to it.
fn bar_words(line: &str, locale: &str) -> Vec<BarWord> {
    let mut words: Vec<BarWord> = Vec::new();
    for raw in line.split_whitespace() {
        let after_clock = words.last() == Some(&BarWord::Clock);
        words.push(match raw.to_lowercase().as_str() {
            "am" | "pm" if after_clock => BarWord::Mark,
            _ => bar_word(raw, locale),
        });
    }
    words
}

const MOST_NAME_WORDS: usize = 3;

impl StatusBar {
    /// How many of a screen's first lines are a status bar read in pieces: the
    /// carrier beside its signal, on a line of its own above the clock.
    fn carrier_lines(first: &[&str], locale: &str) -> usize {
        let lines: Vec<Vec<BarWord>> = first.iter().map(|line| bar_words(line, locale)).collect();
        let Some(clock) = lines
            .iter()
            .position(|words| words.contains(&BarWord::Clock))
        else {
            return 0;
        };
        let carrier = |(line, words): (&&str, &Vec<BarWord>)| {
            let names = words.iter().filter(|w| **w == BarWord::Word).count();
            // "-114" ahead of the name is how strong the signal is. Any other
            // number can be part of the name, as in "Conference room 4".
            let strength = line.starts_with(['-', '–', '−']) && words[0] == BarWord::Number;
            let signal = words
                .iter()
                .any(|w| matches!(w, BarWord::Signal | BarWord::Mark));
            names == 0 || (names <= MOST_NAME_WORDS && (signal || strength))
        };
        let bar = !lines[clock].contains(&BarWord::Word)
            && first.iter().zip(&lines[..clock]).all(carrier);
        if bar { clock } else { 0 }
    }

    /// Whether `line` is more of the status bar. A line with nothing but
    /// clocks, dates, signals and marks is. A line that also has a name is only
    /// when it holds the first clock, with a weekday and month straight after it
    /// or a signal beside it. So a schedule or a chat that opens with a time
    /// keeps its words.
    fn takes(&mut self, line: &str, locale: &str) -> bool {
        let words = bar_words(line, locale);
        let count = |kind: BarWord| words.iter().filter(|word| **word == kind).count();
        let has = |kind: BarWord| count(kind) > 0;
        let names = count(BarWord::Word);
        // "‹ Mail" under the clock is the way back to another app.
        if self.clock_seen
            && !self.named
            && line.starts_with(['◀', '◂', '⏴', '‹', '<'])
            && names <= MOST_NAME_WORDS
        {
            self.named = true;
            return true;
        }
        if names == 0 {
            let date = has(BarWord::Number) && (has(BarWord::Weekday) || has(BarWord::Month));
            let no_date = !has(BarWord::Weekday) && !has(BarWord::Month);
            let taken = has(BarWord::Clock)
                || has(BarWord::Signal)
                || (self.clock_seen && (date || no_date));
            self.clock_seen |= has(BarWord::Clock);
            return taken;
        }
        let Some(clock) = words.iter().position(|word| *word == BarWord::Clock) else {
            return false;
        };
        let named = |part: &[BarWord]| part.iter().filter(|w| **w == BarWord::Word).count();
        let dated = has(BarWord::Weekday)
            && has(BarWord::Month)
            && words[clock + 1..]
                .iter()
                .find(|word| **word != BarWord::Mark)
                .is_some_and(|word| {
                    matches!(word, BarWord::Weekday | BarWord::Month | BarWord::Number)
                });
        let taken = !self.clock_seen
            && count(BarWord::Clock) == 1
            && !has(BarWord::Dash)
            && (dated || has(BarWord::Signal))
            && named(&words[..clock]) <= MOST_NAME_WORDS
            && named(&words[clock..]) <= MOST_NAME_WORDS;
        if taken {
            self.clock_seen = true;
            self.named = true;
        }
        taken
    }
}

/// What a line of a screen's text says, without its markdown. `None` for one that
/// only frames the text.
fn screen_words(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed == "---" || is_screen_ocr_timed_heading(trimmed) {
        return None;
    }
    let text = trimmed.trim_start_matches(['#', '>', '-', '*']).trim();
    if text.is_empty() || is_synthetic_photo_heading(text) {
        return None;
    }
    let words = solstone_core_format::markdown::plain_text_from_literal(text)
        .trim()
        .to_owned();
    (!words.is_empty()).then_some(words)
}

/// A screenshot's text from under its status bar, for its title and preview. The
/// opened item still shows all of it.
fn screen_text_below_status_bar(markdown: &str, locale: &str) -> String {
    let text = clean_screen_text_for_preview(markdown, locale);
    let first: Vec<String> = text.lines().filter_map(screen_words).take(3).collect();
    let first: Vec<&str> = first.iter().map(String::as_str).collect();
    let mut carrier = StatusBar::carrier_lines(&first, locale);
    let mut bar = StatusBar::default();
    let mut above = true;
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| {
            let Some(words) = above.then(|| screen_words(line)).flatten() else {
                return true;
            };
            if carrier > 0 {
                carrier -= 1;
                return false;
            }
            above = bar.takes(&words, locale);
            !above
        })
        .collect();
    kept.join("\n")
}

/// Whether a line says enough to tell one screen from the next. A button, a
/// badge or a scrap of an icon is one or two short bits, and doesn't.
fn is_phrase(line: &str, locale: &str) -> bool {
    const FEWEST_LETTERS: usize = 10;
    // One of these says about as much as three letters do.
    let weight = |c: char| if c >= '\u{2E80}' { 3 } else { 1 };
    line.split_whitespace()
        .filter(|raw| !raw.contains(|c: char| c.is_ascii_digit()))
        .filter(|raw| {
            matches!(
                bar_word(raw, locale),
                BarWord::Word | BarWord::Weekday | BarWord::Month
            )
        })
        .flat_map(str::chars)
        .filter(|c| c.is_alphabetic())
        .map(weight)
        .sum::<usize>()
        >= FEWEST_LETTERS
}

/// What the journal wrote about a screenshot, from the frame file beside it.
/// `None` until the journal has looked at it.
fn screenshot_description(seg_dir: &Path, image: &str) -> Option<String> {
    let frames = seg_dir.join(Path::new(image).with_extension("jsonl"));
    let (raw, _) = read_bounded_string(&frames, 1024 * 1024).ok()?;
    raw.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find_map(|frame| {
            let text = frame["analysis"]["visual_description"].as_str()?.trim();
            (!text.is_empty()).then(|| text.to_owned())
        })
}

/// A screenshot goes by what the journal wrote about it. One it hasn't looked
/// at yet has no title, and is called by its kind and time.
fn screenshot_title(description: Option<&str>) -> String {
    description
        .map(|text| truncate_word_boundary(text, 68, 24))
        .unwrap_or_default()
}

/// The words a list row carries for a screenshot: the start of what is on the
/// screen, with its first phrase, so that a search finds it by either.
fn screenshot_snippet(markdown: &str, locale: &str) -> String {
    let below = screen_text_below_status_bar(markdown, locale);
    let start = extract_snippet(&below);
    let normalized = |text: &str| {
        text.trim_end_matches('…')
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    match first_phrase_in_screen_text(&below, locale) {
        Some(phrase) if !normalized(&start).contains(&normalized(&phrase)) => {
            format!("{phrase} {start}")
        }
        _ => start,
    }
}

/// The first line under the status bar that is a phrase.
#[cfg(test)]
fn first_phrase_on_screen(markdown: &str, locale: &str) -> Option<String> {
    first_phrase_in_screen_text(&screen_text_below_status_bar(markdown, locale), locale)
}

fn first_phrase_in_screen_text(text: &str, locale: &str) -> Option<String> {
    text.lines()
        .filter_map(screen_words)
        .find(|words| !is_unavailable_caption_line(words) && is_phrase(words, locale))
        .map(|words| truncate_word_boundary(&words, 68, 24))
}

fn first_heading_or_line(markdown: &str) -> Option<String> {
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed == "---" {
            continue;
        }
        let cleaned = trimmed.trim_start_matches('#').trim();
        if !cleaned.is_empty() {
            return Some(cleaned.chars().take(100).collect());
        }
    }
    None
}

fn extract_snippet(markdown: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut past_preamble = false;
    let mut saw_type_header = false;
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "**Type:** Document" {
            saw_type_header = true;
            continue;
        }
        if saw_type_header && !past_preamble {
            if trimmed == "---" {
                past_preamble = true;
            }
            continue;
        }
        if trimmed.starts_with('#')
            || trimmed.starts_with("Source: ")
            || trimmed.starts_with("**Source:**")
            || trimmed.starts_with("**Format:**")
            || trimmed.starts_with("**Pages:**")
            || trimmed == "---"
            || trimmed.starts_with("> [image description")
            || is_photo_text_label(trimmed)
            || is_screen_ocr_notice_line(trimmed, "en-US")
        {
            continue;
        }
        let plain = strip_inline_markdown(trimmed);
        if plain.is_empty() {
            continue;
        }
        parts.push(plain);
        if parts.iter().map(|s| s.chars().count()).sum::<usize>() >= 200 {
            break;
        }
    }
    truncate_word_boundary(&parts.join(" "), 160, 80)
}

fn classify_doc_sub_and_format(
    filename: Option<&str>,
    format: Option<&str>,
    pages: Option<u64>,
) -> (&'static str, String) {
    if let Some(fmt) = format {
        let lower = fmt.to_lowercase();
        if lower.contains("pdf") {
            return ("pdf", "PDF".to_owned());
        }
        if lower.contains("plain")
            || lower.contains("text")
            || lower.contains("csv")
            || lower.contains("tsv")
            || lower.contains("html")
        {
            return ("text", fmt.to_owned());
        }
        return ("word-other", fmt.to_owned());
    }
    if let Some(name) = filename {
        let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
        match ext.as_str() {
            "pdf" => return ("pdf", "PDF".to_owned()),
            "docx" | "doc" | "docm" => return ("word-other", "DOCX".to_owned()),
            "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => {
                return ("word-other", ext.to_uppercase());
            }
            "pptx" | "ppt" | "pptm" | "ppsx" | "odp" => {
                return ("word-other", ext.to_uppercase());
            }
            "odt" | "epub" | "rtf" | "eml" => return ("word-other", ext.to_uppercase()),
            "txt" | "csv" | "tsv" | "html" | "htm" | "md" => return ("text", ext.to_uppercase()),
            _ => {}
        }
    }
    if pages.is_some() {
        return ("pdf", "PDF".to_owned());
    }
    ("text", "text".to_owned())
}

fn is_audio_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    !lower.ends_with(".lock")
        && lower
            .rsplit('.')
            .next()
            .is_some_and(|ext| AUDIO_EXTENSIONS.contains(&ext))
}

fn is_image_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    !lower.ends_with(".lock")
        && !is_internal_library_photo_file(&lower)
        && lower
            .rsplit('.')
            .next()
            .is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext))
}

fn has_audio_file(seg_dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(seg_dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        is_audio_file(&name) && is_regular_file(&entry.path())
    })
}

fn find_audio_file(seg_dir: &Path, day: &str, stream: &str, seg_key: &str) -> Option<String> {
    let mut candidates = Vec::new();
    if let Ok(entries) = fs::read_dir(seg_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_audio_file(&name) && is_regular_file(&entry.path()) {
                candidates.push(name);
            }
        }
    }
    candidates.sort();
    if let Some(name) = candidates.into_iter().next() {
        return Some(serve_file_url(day, stream, seg_key, &name));
    }
    // Check retained/archived original audio placement (served by serve_file via retained_playback).
    let placement_path = seg_dir.join(AUDIO_ARCHIVE_PLACEMENT_FILENAME);
    if is_regular_file(&placement_path)
        && let Ok((raw, _)) = read_bounded_string(&placement_path, 256 * 1024)
        && let Ok(placement) = serde_json::from_str::<AudioArchivePlacement>(&raw)
        && let Some(first) = placement.parts.first()
        && is_safe_media_filename(&first.stored_name)
    {
        return Some(serve_file_url(day, stream, seg_key, &first.stored_name));
    }
    None
}

fn find_jsonl_transcript_file(seg_dir: &Path) -> Option<PathBuf> {
    let preferred = [
        FOLDER_TRANSCRIPT_FILE,
        "conversation_transcript.jsonl",
        "audio.jsonl",
        "mic_audio.jsonl",
    ];
    for name in preferred {
        let candidate = seg_dir.join(name);
        if is_regular_file(&candidate) {
            return Some(candidate);
        }
    }
    let mut other = Vec::new();
    if let Ok(entries) = fs::read_dir(seg_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if (name.ends_with("_audio.jsonl") || name.ends_with("_transcript.jsonl"))
                && is_regular_file(&entry.path())
            {
                other.push(entry.path());
            }
        }
    }
    other.sort();
    other.into_iter().next()
}

/// Where a transcript's lines sit in the journal, for telling when each was said.
struct LineClock<'a> {
    stream: &'a str,
    segment: &'a str,
    zone: jiff::tz::TimeZone,
}

impl LineClock<'_> {
    /// When a line was said, as `HH:MM:SS`, given the time `written` on it and
    /// whether its file `counted` its times.
    /// `Err` when the line has no time of its own, and `Ok(None)` when it only
    /// knows its place in a recording.
    fn read(
        &self,
        row: &Map<String, Value>,
        written: &str,
        counted: bool,
    ) -> Result<Option<String>, ()> {
        if row.contains_key("cue_start") {
            return Ok(None);
        }
        let zoned = |instant: jiff::Timestamp| {
            instant
                .to_zoned_datetime(self.zone.clone())
                .strftime("%H:%M:%S")
                .to_string()
        };
        match turn_time(Some(self.stream), row) {
            TurnTime::Sent(instant) => return Ok(Some(zoned(instant))),
            TurnTime::Unknown => return Err(()),
            TurnTime::Recorded => {}
        }
        if let Some(instant) = row
            .get("source_ms")
            .and_then(Value::as_i64)
            .and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok())
        {
            return Ok(Some(zoned(instant)));
        }
        let start = if counted {
            self.segment_start()
        } else {
            Some(0)
        };
        Ok(start
            .zip(clock_seconds(written.trim()))
            .map(|(base, seconds)| clock_text(base + seconds)))
    }

    fn segment_start(&self) -> Option<i64> {
        let key = self.segment.split_once('_')?.0;
        let key = key.is_ascii().then(|| key.get(..6))??;
        clock_seconds(&format!("{}:{}:{}", &key[..2], &key[2..4], &key[4..]))
    }
}

fn clock_seconds(raw: &str) -> Option<i64> {
    // `HH:MM` alone is minutes and seconds into a recording.
    (raw.len() >= 8).then_some(())?;
    let time = raw.parse::<jiff::civil::Time>().ok()?;
    Some(i64::from(time.hour()) * 3600 + i64::from(time.minute()) * 60 + i64::from(time.second()))
}

fn clock_text(seconds: i64) -> String {
    let at = seconds.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", at / 3600, at % 3600 / 60, at % 60)
}

fn parse_jsonl_turns(
    path: &Path,
    max_bytes: usize,
    clock: Option<&LineClock>,
) -> Option<(Option<String>, Vec<TurnRow>, bool)> {
    let (raw, truncated) = read_bounded_string(path, max_bytes).ok()?;
    let mut untimed = false;
    let mut counted = false;
    let mut header_topic: Option<String> = None;
    let mut turns = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if idx == 0 && val.get("text").is_none() {
            untimed = val.get("untimed") == Some(&Value::Bool(true));
            counted = val.get("imported").is_some_and(Value::is_object);
            header_topic = val
                .get("title")
                .or_else(|| val.get("topics"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            continue;
        }
        let text = val
            .get("text")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        if text.is_empty() {
            continue;
        }
        let speaker = val
            .get("speaker")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("")
            .to_owned();
        let time = val
            .get("time")
            .or_else(|| val.get("start"))
            .and_then(|v| {
                v.as_str().map(str::to_owned).or_else(|| {
                    v.as_f64().map(|secs| {
                        let s = secs.max(0.0) as u64;
                        format!("{:02}:{:02}", s / 60, s % 60)
                    })
                })
            })
            .unwrap_or_default();
        // Early text imports wrote wall times, starting at the segment clock.
        // Later versions of that writer started at zero. Conversation files
        // count offsets even when the first happens to match the clock.
        if counted
            && turns.is_empty()
            && path
                .file_name()
                .is_some_and(|n| n == "imported_audio.jsonl")
            && let Some(clock) = clock
            && clock.stream == "import.text"
            && let Some(start) = clock_seconds(time.trim())
            && Some(start) == clock.segment_start()
        {
            counted = false;
        }
        // An untimed file's lines all start at zero, which is no time at all.
        let said = match (clock, val.as_object()) {
            _ if untimed => Err(()),
            (Some(clock), Some(row)) => clock.read(row, &time, counted),
            _ => Ok(None),
        };
        turns.push(TurnRow {
            speaker,
            time: if said.is_ok() { time } else { String::new() },
            clock: said.unwrap_or_default(),
            text: text.to_owned(),
        });
    }
    if turns.is_empty() {
        None
    } else {
        Some((header_topic, turns, truncated))
    }
}

/// Whether `parse_jsonl_turns(path, max_bytes, None)` would find at least one turn,
/// without building the turns.
fn jsonl_has_spoken_lines(path: &Path, max_bytes: usize) -> bool {
    let Ok((raw, _)) = read_bounded_string(path, max_bytes) else {
        return false;
    };
    raw.lines().any(is_spoken_jsonl_line)
}

/// A JSONL line `parse_jsonl_turns` turns into a turn: an object whose `text`
/// is a non-blank string. A header line never has one.
fn is_spoken_jsonl_line(line: &str) -> bool {
    let trimmed = line.trim();
    !trimmed.is_empty()
        && serde_json::from_str::<Value>(trimmed).is_ok_and(|val| {
            val.get("text")
                .and_then(Value::as_str)
                .is_some_and(|t| !t.trim().is_empty())
        })
}

/// Same answer as `jsonl_has_spoken_lines(path, max_bytes)`, but it stops
/// reading at the first spoken line, which is usually the second line of a
/// long transcript, and returns `false` directly when every line up to clean
/// EOF or `max_bytes` is newline-terminated valid UTF-8 with no spoken line.
/// Truncated trailing lines, missing trailing newlines, invalid UTF-8, or read
/// errors defer to the bounded read for exact parity.
fn jsonl_has_spoken_lines_early(path: &Path, max_bytes: usize) -> bool {
    use std::io::BufRead;
    if !is_regular_file(path) {
        return false;
    }
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut reader = std::io::BufReader::new(file.take(max_bytes as u64));
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => return false,
            Err(_) => break,
            Ok(_) => {}
        }
        if line.last() != Some(&b'\n') {
            break;
        }
        let Ok(text) = std::str::from_utf8(&line) else {
            break;
        };
        if is_spoken_jsonl_line(text) {
            return true;
        }
    }
    jsonl_has_spoken_lines(path, max_bytes)
}

/// The transcript turns a list row is built from. `RowDetail::Keys` only
/// needs to know whether there is a turn, so it stops at the first one and
/// returns no turns.
fn list_transcript_turns(path: &Path, detail: RowDetail) -> Option<(Option<String>, Vec<TurnRow>)> {
    const MAX_LIST_TRANSCRIPT_BYTES: usize = 256 * 1024;
    match detail {
        RowDetail::Full => parse_jsonl_turns(path, MAX_LIST_TRANSCRIPT_BYTES, None)
            .map(|(topic, turns, _)| (topic, turns)),
        RowDetail::Keys => jsonl_has_spoken_lines_early(path, MAX_LIST_TRANSCRIPT_BYTES)
            .then(|| (None, Vec::new())),
    }
}

/// On-disk size of a segment file, for full rows only.
fn list_file_size(seg_dir: &Path, name: &str, detail: RowDetail) -> Option<u64> {
    match detail {
        RowDetail::Full => fs::symlink_metadata(seg_dir.join(name))
            .ok()
            .map(|m| m.len()),
        RowDetail::Keys => None,
    }
}

/// What a folder segment says happened in the folder.
enum FolderRecord {
    Absent,
    /// It is there and can't be read. The files kept beside it still can be.
    Unread,
    Read(StoredFolderActivity),
}

fn read_folder_activity(seg_dir: &Path) -> FolderRecord {
    // One record holds every file that changed together, and a folder with
    // hundreds of thousands of files can change all at once.
    const MAX_FOLDER_ACTIVITY_BYTES: usize = 64 * 1024 * 1024;
    let path = seg_dir.join("talents").join(FOLDER_ACTIVITY_FILE);
    if !path.exists() {
        return FolderRecord::Absent;
    }
    read_bounded_string(&path, MAX_FOLDER_ACTIVITY_BYTES)
        .ok()
        .and_then(|(raw, _)| serde_json::from_str(&raw).ok())
        .map_or(FolderRecord::Unread, FolderRecord::Read)
}

fn read_import_kind_hint(seg_dir: &Path) -> Option<String> {
    let path = seg_dir.join("import_kind.json");
    if !is_regular_file(&path) {
        return None;
    }
    let (raw, _) = read_bounded_string(&path, 16 * 1024).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    val.get("kind")
        .or_else(|| val.get("content_kind"))
        .and_then(Value::as_str)
        .map(|s| s.trim().to_lowercase())
}

/// Whether the original of a photo is kept beside its reduced copy. A folder
/// that can't be read is taken to hold one, so nothing false is said of it.
fn holds_kept_original(seg_dir: &Path) -> bool {
    fs::read_dir(seg_dir).map_or(true, |entries| {
        entries.flatten().any(|entry| {
            entry.file_name().to_str().is_some_and(
                solstone_core_segment::photo_observation::is_retained_original_filename,
            )
        })
    })
}

fn list_segment_images(seg_dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(seg_dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_image_file(&name) && is_regular_file(&entry.path()) {
            files.push(name);
        }
    }
    let has_primary_original = files
        .iter()
        .any(|name| name.to_ascii_lowercase().starts_with("original."));
    if has_primary_original {
        files.retain(|name| {
            !solstone_core_segment::photo_observation::is_retained_original_filename(name)
        });
    }
    files.sort();
    files
}

fn is_screenshot_filename(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.starts_with("screenshot") || lower.contains("_screen.")
}

fn email_item_kind(path: &Path) -> Option<&'static str> {
    match path.file_name().and_then(|n| n.to_str())? {
        "document_transcript.md" => Some("documents"),
        "note_transcript.md" => Some("notes"),
        "image_transcript.md" => Some("photos"),
        "screenshot_transcript.md" => Some("screenshots"),
        _ => None,
    }
}

fn classify_import_segment_kind(stream: &str, seg_dir: &Path) -> Option<&'static str> {
    if stream == "import.document" {
        return is_regular_file(&seg_dir.join(DOCUMENT_TRANSCRIPT_FILE)).then_some("documents");
    }
    if stream == "import.text" {
        let hint = read_import_kind_hint(seg_dir);
        if is_regular_file(&seg_dir.join(DOCUMENT_TRANSCRIPT_FILE))
            || hint.as_deref() == Some("documents")
        {
            return Some("documents");
        }
        if is_regular_file(&seg_dir.join(NOTE_TRANSCRIPT_FILE)) || hint.as_deref() == Some("notes")
        {
            return Some("notes");
        }
        if find_jsonl_transcript_file(seg_dir).is_some() || hint.as_deref() == Some("transcripts") {
            return Some("transcripts");
        }
        return None;
    }
    if stream == "import.quick" {
        if is_regular_file(&seg_dir.join(DOCUMENT_TRANSCRIPT_FILE)) {
            return Some("documents");
        }
        if is_regular_file(&seg_dir.join(NOTE_TRANSCRIPT_FILE)) {
            return Some("notes");
        }
        if is_regular_file(&seg_dir.join(AUDIO_ARCHIVE_PLACEMENT_FILENAME))
            || find_jsonl_transcript_file(seg_dir).is_some()
            || has_audio_file(seg_dir)
        {
            return Some("transcripts");
        }
        return None;
    }
    if matches!(
        stream,
        "import.obsidian"
            | "import.evernote"
            | "import.apple_notes"
            | "import.google_keep"
            | "import.mem"
            | "import.old_blogs"
            | "import.apple_journal"
            | "import.day_one"
            | "import.daylio"
            | "import.kindle"
    ) {
        if is_regular_file(&seg_dir.join(NOTE_TRANSCRIPT_FILE))
            || is_regular_file(&seg_dir.join(DOCUMENT_TRANSCRIPT_FILE))
            || find_jsonl_transcript_file(seg_dir).is_some()
        {
            return Some("notes");
        }
        return None;
    }
    if stream == "import.image" {
        let hint = read_import_kind_hint(seg_dir);
        if is_regular_file(&seg_dir.join("screenshot_transcript.md"))
            || matches!(
                hint.as_deref(),
                Some("screen" | "screen_text" | "screenshots")
            )
        {
            return Some("screenshots");
        }
        if is_regular_file(&seg_dir.join("image_transcript.md"))
            || !list_segment_images(seg_dir).is_empty()
        {
            return Some("photos");
        }
        return None;
    }
    if matches!(
        stream,
        "import.audio"
            | "import.recording"
            | "import.plaud"
            | "import.limitless"
            | "import.archive"
            | "import.chatgpt"
            | "import.claude"
            | "import.gemini"
            | "import.granola"
    ) || stream.starts_with("import.granola.")
        || solstone_core_format::content::segment_items::chat_stream(stream)
    {
        if find_jsonl_transcript_file(seg_dir).is_some()
            || is_regular_file(&seg_dir.join(AUDIO_ARCHIVE_PLACEMENT_FILENAME))
            || is_regular_file(&seg_dir.join(NOTE_TRANSCRIPT_FILE))
        {
            return Some("transcripts");
        }
        return None;
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn extract_segment_items(
    root: &Path,
    ctx: &ScanContext,
    facets: Option<&mut FacetBadgeCache>,
    degraded: &mut bool,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    locale: &str,
    detail: RowDetail,
) -> Vec<ItemRow> {
    if seg_key.starts_with(".library-photo-") || excluded_import_stream(stream) {
        return Vec::new();
    }
    if ctx.is_photos_stream(stream) && library_photo_is_private(seg_dir) {
        return Vec::new();
    }

    let bound_folder_id = ctx.folder_id_for_stream(stream).map(str::to_owned);
    let (activity, folder) = match read_folder_activity(seg_dir) {
        FolderRecord::Absent => (None, bound_folder_id.is_some()),
        FolderRecord::Unread => {
            *degraded = true;
            (None, true)
        }
        FolderRecord::Read(activity) => (Some(activity), true),
    };

    if folder {
        return extract_folder_segment_items(
            root,
            ctx,
            facets,
            day,
            stream,
            seg_key,
            seg_dir,
            bound_folder_id.as_deref(),
            activity.as_ref(),
            detail,
        );
    }

    // A chat is an item of its own, beside the pictures sent in it.
    if segment_items::picture_chat_stream(stream) {
        let mut facets = facets;
        let mut rows = extract_import_segment_items(
            root,
            ctx,
            facets.as_deref_mut(),
            day,
            stream,
            seg_key,
            seg_dir,
            locale,
            detail,
        );
        rows.extend(extract_email_segment_items(
            root, ctx, facets, day, stream, seg_key, seg_dir, locale, detail,
        ));
        return rows;
    }

    if segment_items::thinking_waits_for_attachments(stream) {
        return extract_email_segment_items(
            root, ctx, facets, day, stream, seg_key, seg_dir, locale, detail,
        );
    }

    if stream.starts_with("import.") {
        return extract_import_segment_items(
            root, ctx, facets, day, stream, seg_key, seg_dir, locale, detail,
        );
    }

    if ctx.is_obsidian_stream(stream) {
        return extract_obsidian_segment_items(
            root, facets, day, stream, seg_key, seg_dir, locale, detail,
        );
    }

    if ctx.is_photos_stream(stream) {
        return extract_device_photo_items(
            root, facets, day, stream, seg_key, seg_dir, locale, detail,
        );
    }

    if ctx.is_screenshots_stream(stream) {
        return extract_device_screenshot_items(
            root, facets, day, stream, seg_key, seg_dir, locale, detail,
        );
    }

    extract_live_generic_items(root, facets, day, stream, seg_key, seg_dir, locale, detail)
}

#[allow(clippy::too_many_arguments)]
fn extract_folder_segment_items(
    root: &Path,
    ctx: &ScanContext,
    facets: Option<&mut FacetBadgeCache>,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    bound_folder_id: Option<&str>,
    activity: Option<&StoredFolderActivity>,
    detail: RowDetail,
) -> Vec<ItemRow> {
    let mut items = Vec::new();
    let folder_id = activity
        .map(|a| a.folder_id.clone())
        .or_else(|| bound_folder_id.map(str::to_owned));
    let folder_name = folder_id
        .as_deref()
        .and_then(|id| ctx.folders_by_id.get(id))
        .map(|f| f.name.clone())
        .or_else(|| activity.map(|a| a.folder_name.clone()))
        .or_else(|| folder_id.clone())
        .unwrap_or_else(|| stream.to_owned());
    let owner_facet = activity.and_then(|a| a.owner_facet.clone()).or_else(|| {
        folder_id
            .as_deref()
            .and_then(|id| ctx.folders_by_id.get(id))
            .and_then(|f| f.facet.clone())
    });
    let facet = row_facet(facets, root, seg_dir, owner_facet.as_deref(), detail);
    let events: &[StoredFolderEvent] = activity.map(|a| a.events.as_slice()).unwrap_or(&[]);
    let time = segment_time_hm(seg_key);

    // 1. Documents (`document_transcript.md`)
    let doc_path = seg_dir.join(DOCUMENT_TRANSCRIPT_FILE);
    if is_regular_file(&doc_path)
        && let Ok((raw, _)) = read_bounded_string(&doc_path, MAX_SCAN_FILE_BYTES)
    {
        for (idx, doc) in split_document_markdown(&raw).into_iter().enumerate() {
            let matched_ev = doc.source_path.as_deref().and_then(|sp| {
                events
                    .iter()
                    .find(|ev| ev.path == sp && ev.event != FolderEventKind::Removed)
            });
            let (sub, format_label) = classify_doc_sub_and_format(
                doc.source_path.as_deref(),
                doc.format.as_deref(),
                doc.pages,
            );
            let id = ItemId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                slot: ItemSlot::Doc(idx),
            }
            .encode();
            items.push(ItemRow {
                id,
                kind: "documents",
                sub,
                title: doc.title,
                filename: doc.source_path,
                source_kind: "folder",
                source_id: folder_id.clone(),
                source_label: folder_name.clone(),
                day: day.to_owned(),
                time: time.clone(),
                sort_key: segment_sort_key(day, seg_key, matched_ev.map(|e| e.at.as_str())),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                facet: facet.clone(),
                format_label: Some(format_label),
                pages: doc.pages,
                size_bytes: matched_ev.and_then(|e| e.size),
                snippet: extract_snippet(&doc.markdown),
                media_url: None,
                audio_url: None,
                day_href: day_href_for(day, stream, seg_key, Some("transcript")),
            });
        }
    }

    // 2. Notes (`note_transcript.md`)
    let note_path = seg_dir.join(NOTE_TRANSCRIPT_FILE);
    if is_regular_file(&note_path)
        && let Ok((raw, _)) = read_bounded_string(&note_path, MAX_SCAN_FILE_BYTES)
    {
        for (idx, note) in split_note_markdown(&raw)
            .into_iter()
            .map(SplitNote::with_own_title)
            .enumerate()
        {
            let matched_ev = note.source_path.as_deref().and_then(|sp| {
                events
                    .iter()
                    .find(|ev| ev.path == sp && ev.event != FolderEventKind::Removed)
            });
            let id = ItemId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                slot: ItemSlot::Note(idx),
            }
            .encode();
            items.push(ItemRow {
                id,
                kind: "notes",
                sub: "folders",
                title: note.title,
                filename: note.source_path,
                source_kind: "folder",
                source_id: folder_id.clone(),
                source_label: folder_name.clone(),
                day: day.to_owned(),
                time: time.clone(),
                sort_key: segment_sort_key(day, seg_key, matched_ev.map(|e| e.at.as_str())),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                facet: facet.clone(),
                format_label: Some("Markdown".to_owned()),
                pages: None,
                size_bytes: matched_ev.and_then(|e| e.size),
                snippet: note.snippet,
                media_url: None,
                audio_url: None,
                day_href: day_href_for(day, stream, seg_key, Some("transcript")),
            });
        }
    }

    // 3. Text transcripts (`folder_transcript.jsonl`)
    let tr_path = seg_dir.join(FOLDER_TRANSCRIPT_FILE);
    if is_regular_file(&tr_path)
        && let Some((topic, turns)) = list_transcript_turns(&tr_path, detail)
    {
        let matched_ev = events.iter().find(|ev| {
            ev.kind.as_deref() == Some("transcripts") && ev.event != FolderEventKind::Removed
        });
        let filename = matched_ev.map(|e| e.path.clone());
        let title = filename
            .as_deref()
            .map(basename_of)
            .map(str::to_owned)
            .or(topic)
            .unwrap_or_else(|| format!("{folder_name} · {time}"));
        let snippet = transcript_snippet(&title, &turns);
        let id = ItemId {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            slot: ItemSlot::Transcript,
        }
        .encode();
        items.push(ItemRow {
            id,
            kind: "transcripts",
            sub: "text",
            title,
            filename,
            source_kind: "folder",
            source_id: folder_id.clone(),
            source_label: folder_name.clone(),
            day: day.to_owned(),
            time: time.clone(),
            sort_key: segment_sort_key(day, seg_key, matched_ev.map(|e| e.at.as_str())),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            facet: facet.clone(),
            format_label: Some("transcript".to_owned()),
            pages: None,
            size_bytes: matched_ev.and_then(|e| e.size),
            snippet,
            media_url: None,
            audio_url: None,
            day_href: day_href_for(day, stream, seg_key, Some("transcript")),
        });
    }

    // 4. Photos & screenshots landed in the folder segment
    for img_name in list_segment_images(seg_dir) {
        let matched_ev = events
            .iter()
            .find(|ev| ev.landed_file.as_deref() == Some(img_name.as_str()));
        let is_screen = matched_ev
            .and_then(|ev| ev.kind.as_deref())
            .map(|k| k == "screenshots")
            .unwrap_or_else(|| is_screenshot_filename(&img_name));
        let kind = if is_screen { "screenshots" } else { "photos" };
        let tab = if is_screen { "screen" } else { "image" };
        let filename = matched_ev.map(|ev| ev.path.clone());
        let title = filename
            .as_deref()
            .map(basename_of)
            .unwrap_or(&img_name)
            .to_owned();
        let id = ItemId {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            slot: ItemSlot::Image(img_name.clone()),
        }
        .encode();
        items.push(ItemRow {
            id,
            kind,
            sub: "folders",
            title,
            filename,
            source_kind: "folder",
            source_id: folder_id.clone(),
            source_label: folder_name.clone(),
            day: day.to_owned(),
            time: time.clone(),
            sort_key: segment_sort_key(day, seg_key, matched_ev.map(|e| e.at.as_str())),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            facet: facet.clone(),
            format_label: img_name.rsplit('.').next().map(str::to_uppercase),
            pages: None,
            size_bytes: matched_ev
                .and_then(|e| e.size)
                .or_else(|| list_file_size(seg_dir, &img_name, detail)),
            snippet: String::new(),
            media_url: Some(serve_file_url(day, stream, seg_key, &img_name)),
            audio_url: None,
            day_href: day_href_for(day, stream, seg_key, Some(tab)),
        });
    }

    items
}

#[allow(clippy::too_many_arguments)]
fn extract_email_segment_items(
    root: &Path,
    ctx: &ScanContext,
    facets: Option<&mut FacetBadgeCache>,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    locale: &str,
    detail: RowDetail,
) -> Vec<ItemRow> {
    let Ok(paths) = segment_items::list(seg_dir) else {
        return Vec::new();
    };
    if paths.is_empty() {
        return Vec::new();
    }
    let facet = row_facet(facets, root, seg_dir, None, detail);
    let time = segment_time_hm(seg_key);
    let source_label = if stream == "import.email" {
        crate::window_catalog::text(locale, "journal.window.items.source.email")
    } else {
        friendly_import_stream_label(stream, locale)
    };
    let import_id = ctx
        .import_by_segment
        .get(&(day.to_owned(), stream.to_owned(), seg_key.to_owned()))
        .cloned();
    let mut out = Vec::new();
    for path in paths {
        let Some(kind) = email_item_kind(&path) else {
            continue;
        };
        let Some(item_dir) = path.parent() else {
            continue;
        };
        let Some(email_id) = item_dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !segment_items::valid_id(email_id) {
            continue;
        }
        let Ok((raw, _)) = read_bounded_string(&path, 512 * 1024) else {
            continue;
        };
        let doc = parse_single_doc_chunk(&raw);
        let (sub, format_label) = if kind == "documents" {
            let (s, f) = classify_doc_sub_and_format(
                doc.source_path.as_deref(),
                doc.format.as_deref(),
                doc.pages,
            );
            (s, Some(f))
        } else {
            ("imported", None)
        };
        let preview_path = item_dir.join("preview.jpg");
        let media_url = if matches!(kind, "photos" | "screenshots")
            && detail == RowDetail::Full
            && is_regular_file(&preview_path)
        {
            Some(email_item_preview_url(day, stream, seg_key, email_id))
        } else {
            None
        };
        let id = ItemId {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            slot: ItemSlot::Email(email_id.to_owned()),
        }
        .encode();
        out.push(ItemRow {
            id,
            kind,
            sub,
            title: doc.title,
            filename: doc.source_path,
            source_kind: if import_id.is_some() {
                "import"
            } else {
                "device"
            },
            source_id: import_id.clone(),
            source_label: source_label.clone(),
            day: day.to_owned(),
            time: time.clone(),
            sort_key: segment_sort_key(day, seg_key, None),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            facet: facet.clone(),
            format_label,
            pages: doc.pages,
            size_bytes: None,
            snippet: extract_snippet(&raw),
            media_url,
            audio_url: None,
            day_href: email_item_day_href(day, stream, seg_key, email_id),
        });
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn extract_import_segment_items(
    root: &Path,
    ctx: &ScanContext,
    facets: Option<&mut FacetBadgeCache>,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    locale: &str,
    detail: RowDetail,
) -> Vec<ItemRow> {
    let Some(kind) = classify_import_segment_kind(stream, seg_dir) else {
        return Vec::new();
    };
    let coord = (day.to_owned(), stream.to_owned(), seg_key.to_owned());
    let import_id = if stream == daylio::STREAM {
        // For a recording whose notes can't be read.
        ctx.daylio_note_imports(day, seg_key, &[""]).remove(0)
    } else {
        ctx.import_by_segment.get(&coord).cloned()
    };
    let import_label = ctx.import_label(import_id.as_deref(), stream, locale);
    let facet = row_facet(facets, root, seg_dir, None, detail);
    let time = segment_time_hm(seg_key);

    match kind {
        "documents" => {
            let doc_path = seg_dir.join(DOCUMENT_TRANSCRIPT_FILE);
            let Ok((raw, _)) = read_bounded_string(&doc_path, MAX_SCAN_FILE_BYTES) else {
                return Vec::new();
            };
            let docs = split_document_markdown(&raw);
            docs.into_iter()
                .enumerate()
                .map(|(idx, doc)| {
                    let (sub, fmt) = classify_doc_sub_and_format(
                        doc.source_path.as_deref(),
                        doc.format.as_deref(),
                        doc.pages,
                    );
                    let id = ItemId {
                        day: day.to_owned(),
                        stream: stream.to_owned(),
                        segment: seg_key.to_owned(),
                        slot: ItemSlot::Doc(idx),
                    }
                    .encode();
                    ItemRow {
                        id,
                        kind: "documents",
                        sub,
                        title: doc.title,
                        filename: doc.source_path,
                        source_kind: "import",
                        source_id: import_id.clone(),
                        source_label: import_label.clone(),
                        day: day.to_owned(),
                        time: time.clone(),
                        sort_key: segment_sort_key(day, seg_key, None),
                        stream: stream.to_owned(),
                        segment: seg_key.to_owned(),
                        facet: facet.clone(),
                        format_label: Some(fmt),
                        pages: doc.pages,
                        size_bytes: None,
                        snippet: extract_snippet(&doc.markdown),
                        media_url: None,
                        audio_url: None,
                        day_href: day_href_for(day, stream, seg_key, Some("transcript")),
                    }
                })
                .collect()
        }
        "notes" => {
            let sub = if stream == "import.obsidian" {
                "obsidian"
            } else {
                "imported"
            };
            let note_path = seg_dir.join(NOTE_TRANSCRIPT_FILE);
            if is_regular_file(&note_path)
                && let Ok((raw, _)) = read_bounded_string(&note_path, MAX_SCAN_FILE_BYTES)
            {
                let notes = split_import_notes(&raw, stream);
                let import_ids = if stream == daylio::STREAM {
                    let texts: Vec<&str> = notes.iter().map(|n| n.markdown.as_str()).collect();
                    ctx.daylio_note_imports(day, seg_key, &texts)
                } else {
                    vec![import_id; notes.len()]
                };
                return notes
                    .into_iter()
                    .map(|note| match sub {
                        "obsidian" => note.with_own_title(),
                        _ => note,
                    })
                    .zip(import_ids)
                    .enumerate()
                    .map(|(idx, (note, import_id))| {
                        let id = ItemId {
                            day: day.to_owned(),
                            stream: stream.to_owned(),
                            segment: seg_key.to_owned(),
                            slot: ItemSlot::Note(idx),
                        }
                        .encode();
                        ItemRow {
                            id,
                            kind: "notes",
                            sub,
                            title: note.title,
                            filename: note.source_path,
                            source_kind: "import",
                            source_label: ctx.import_label(import_id.as_deref(), stream, locale),
                            source_id: import_id,
                            day: day.to_owned(),
                            time: time.clone(),
                            sort_key: segment_sort_key(day, seg_key, None),
                            stream: stream.to_owned(),
                            segment: seg_key.to_owned(),
                            facet: facet.clone(),
                            format_label: None,
                            pages: None,
                            size_bytes: None,
                            snippet: note.snippet,
                            media_url: None,
                            audio_url: None,
                            day_href: day_href_for(day, stream, seg_key, Some("transcript")),
                        }
                    })
                    .collect();
            }
            // Fallback for notes stored in JSONL or document_transcript.md.
            let id = ItemId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                slot: ItemSlot::Note(0),
            }
            .encode();
            vec![ItemRow {
                id,
                kind: "notes",
                sub,
                title: import_label.clone(),
                filename: None,
                source_kind: "import",
                source_id: import_id,
                source_label: import_label,
                day: day.to_owned(),
                time,
                sort_key: segment_sort_key(day, seg_key, None),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                facet,
                format_label: None,
                pages: None,
                size_bytes: None,
                snippet: String::new(),
                media_url: None,
                audio_url: None,
                day_href: day_href_for(day, stream, seg_key, Some("transcript")),
            }]
        }
        "photos" | "screenshots" => {
            let images = list_segment_images(seg_dir);
            let preferred_image = images
                .iter()
                .find(|name| name.starts_with("original."))
                .or_else(|| images.first())
                .cloned();
            let md_file = if kind == "screenshots" {
                "screenshot_transcript.md"
            } else {
                "image_transcript.md"
            };
            let caption_raw = match detail {
                RowDetail::Full => read_bounded_string(&seg_dir.join(md_file), 128 * 1024)
                    .ok()
                    .map(|(s, _)| s),
                RowDetail::Keys => None,
            };
            let title = caption_raw
                .as_deref()
                .and_then(first_heading_or_line)
                .unwrap_or_else(|| import_label.clone());
            let slot = match &preferred_image {
                Some(name) => ItemSlot::Image(name.clone()),
                None => ItemSlot::Doc(0),
            };
            let id = ItemId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                slot,
            }
            .encode();
            let tab = if kind == "screenshots" {
                Some("screen")
            } else if preferred_image.is_some() {
                Some("image")
            } else {
                Some("transcript")
            };
            vec![ItemRow {
                id,
                kind,
                sub: "imported",
                title,
                filename: preferred_image.clone(),
                source_kind: "import",
                source_id: import_id,
                source_label: import_label,
                day: day.to_owned(),
                time,
                sort_key: segment_sort_key(day, seg_key, None),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                facet,
                format_label: preferred_image
                    .as_deref()
                    .and_then(|n| n.rsplit('.').next())
                    .map(str::to_uppercase),
                pages: None,
                size_bytes: preferred_image
                    .as_deref()
                    .and_then(|n| list_file_size(seg_dir, n, detail)),
                snippet: caption_raw
                    .as_deref()
                    .map(extract_snippet)
                    .unwrap_or_default(),
                media_url: preferred_image
                    .as_deref()
                    .map(|n| serve_file_url(day, stream, seg_key, n)),
                audio_url: None,
                day_href: day_href_for(day, stream, seg_key, tab),
            }]
        }
        "transcripts" => {
            let audio_import_stream = matches!(
                stream,
                "import.audio"
                    | "import.recording"
                    | "import.plaud"
                    | "import.limitless"
                    | "import.archive"
            );
            // The audio file decides `sub` unless the stream already does.
            let audio_url = if detail == RowDetail::Full || !audio_import_stream {
                find_audio_file(seg_dir, day, stream, seg_key)
            } else {
                None
            };
            let is_audio_stream = audio_import_stream || audio_url.is_some();
            let sub = if is_audio_stream { "audio" } else { "text" };
            let (title, snippet) = if detail == RowDetail::Keys {
                (String::new(), String::new())
            } else if let Some(tr_path) = find_jsonl_transcript_file(seg_dir)
                && let Some((topic, turns, _)) = parse_jsonl_turns(&tr_path, 256 * 1024, None)
            {
                let title = topic
                    .or_else(|| {
                        if import_id.is_none() && import_stream_name(stream).is_none() {
                            turns
                                .first()
                                .map(|t| truncate_word_boundary(&t.text, 72, 24))
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| import_label.clone());
                let snippet = transcript_snippet(&title, &turns);
                (title, snippet)
            } else if is_regular_file(&seg_dir.join(NOTE_TRANSCRIPT_FILE))
                && let Ok((raw, _)) =
                    read_bounded_string(&seg_dir.join(NOTE_TRANSCRIPT_FILE), 256 * 1024)
            {
                (
                    first_heading_or_line(&raw).unwrap_or_else(|| import_label.clone()),
                    extract_snippet(&raw),
                )
            } else {
                (import_label.clone(), String::new())
            };
            let id = ItemId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                slot: ItemSlot::Transcript,
            }
            .encode();
            vec![ItemRow {
                id,
                kind: "transcripts",
                sub,
                title,
                filename: None,
                source_kind: "import",
                source_id: import_id,
                source_label: import_label,
                day: day.to_owned(),
                time,
                sort_key: segment_sort_key(day, seg_key, None),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                facet,
                format_label: Some(
                    if is_audio_stream {
                        "audio"
                    } else {
                        "transcript"
                    }
                    .to_owned(),
                ),
                pages: None,
                size_bytes: None,
                snippet,
                media_url: None,
                audio_url,
                day_href: day_href_for(
                    day,
                    stream,
                    seg_key,
                    Some(if is_audio_stream {
                        "audio"
                    } else {
                        "transcript"
                    }),
                ),
            }]
        }
        _ => Vec::new(),
    }
}

fn friendly_import_stream_label(stream: &str, locale: &str) -> String {
    import_stream_name(stream)
        .map(str::to_owned)
        .unwrap_or_else(|| {
            crate::window_catalog::text(locale, "journal.window.items.source.import")
        })
}

fn import_stream_name(stream: &str) -> Option<&'static str> {
    if stream == "import.granola" || stream.starts_with("import.granola.") {
        return Some("Granola");
    }
    if solstone_core_format::content::segment_items::messenger_stream(stream) {
        return Some("Messenger");
    }
    if segment_items::telegram_stream(stream) {
        return Some("Telegram");
    }
    if segment_items::whatsapp_stream(stream) {
        return Some("WhatsApp");
    }
    if solstone_core_format::content::segment_items::linkedin_chat_stream(stream) {
        return Some("LinkedIn");
    }
    Some(match stream {
        "import.chatgpt" => "ChatGPT",
        "import.claude" => "Claude",
        "import.gemini" => "Gemini",
        "import.obsidian" => "Obsidian",
        "import.evernote" => "Evernote",
        "import.apple_notes" => "Apple Notes",
        "import.old_blogs" => "old blogs",
        "import.facebook" => "Facebook",
        "import.linkedin" => "LinkedIn",
        "import.mem" => "Mem",
        "import.apple_journal" => "Apple Journal",
        "import.day_one" => "Day One",
        "import.daylio" => "Daylio",
        "import.google_keep" => "Google Keep",
        "import.kindle" => "Kindle",
        "import.plaud" => "Plaud",
        "import.limitless" => "Limitless",
        _ => return None,
    })
}

#[allow(clippy::too_many_arguments)]
fn extract_obsidian_segment_items(
    root: &Path,
    facets: Option<&mut FacetBadgeCache>,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    locale: &str,
    detail: RowDetail,
) -> Vec<ItemRow> {
    let note_path = seg_dir.join(NOTE_TRANSCRIPT_FILE);
    if !is_regular_file(&note_path) {
        return Vec::new();
    }
    let Ok((raw, _)) = read_bounded_string(&note_path, MAX_SCAN_FILE_BYTES) else {
        return Vec::new();
    };
    let facet = row_facet(facets, root, seg_dir, None, detail);
    let time = segment_time_hm(seg_key);
    let source_label = crate::window_catalog::text(locale, "journal.window.items.source.obsidian");
    split_note_markdown(&raw)
        .into_iter()
        .map(SplitNote::with_own_title)
        .enumerate()
        .map(|(idx, note)| {
            let id = ItemId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                slot: ItemSlot::Note(idx),
            }
            .encode();
            ItemRow {
                id,
                kind: "notes",
                sub: "obsidian",
                title: note.title,
                filename: note.source_path,
                source_kind: "device",
                source_id: None,
                source_label: source_label.clone(),
                day: day.to_owned(),
                time: time.clone(),
                sort_key: segment_sort_key(day, seg_key, None),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                facet: facet.clone(),
                format_label: Some("Markdown".to_owned()),
                pages: None,
                size_bytes: None,
                snippet: note.snippet,
                media_url: None,
                audio_url: None,
                day_href: day_href_for(day, stream, seg_key, Some("transcript")),
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn extract_device_photo_items(
    root: &Path,
    facets: Option<&mut FacetBadgeCache>,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    locale: &str,
    detail: RowDetail,
) -> Vec<ItemRow> {
    let images = list_segment_images(seg_dir);
    // With images the caption only feeds titles and snippets; without, it is the row.
    let caption_raw = if detail == RowDetail::Full || images.is_empty() {
        read_bounded_string(&seg_dir.join("image_transcript.md"), 128 * 1024)
            .ok()
            .map(|(s, _)| s)
    } else {
        None
    };
    let facet = row_facet(facets, root, seg_dir, None, detail);
    let time = segment_time_hm(seg_key);
    let source_label = crate::window_catalog::text(locale, "journal.window.items.source.photos");
    // Standalone photo segments hide tabs in /app/memories/{day}.
    let standalone = detail == RowDetail::Keys
        || (find_audio_file(seg_dir, day, stream, seg_key).is_none()
            && !is_regular_file(&seg_dir.join("screen.jsonl"))
            && !is_regular_file(&seg_dir.join("talents/screen_text.md")));
    let tab = if standalone { None } else { Some("image") };

    if images.is_empty() {
        let Some(caption) = caption_raw else {
            return Vec::new();
        };
        let title = photo_title_from_caption(&caption).unwrap_or_default();
        let id = ItemId {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            slot: ItemSlot::Doc(0),
        }
        .encode();
        return vec![ItemRow {
            id,
            kind: "photos",
            sub: "devices",
            title,
            filename: None,
            source_kind: "device",
            source_id: None,
            source_label,
            day: day.to_owned(),
            time,
            sort_key: segment_sort_key(day, seg_key, None),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            facet,
            format_label: None,
            pages: None,
            size_bytes: None,
            snippet: extract_snippet(&caption),
            media_url: None,
            audio_url: None,
            day_href: day_href_for(day, stream, seg_key, tab),
        }];
    }

    images
        .into_iter()
        .map(|img_name| {
            let title = caption_raw
                .as_deref()
                .and_then(photo_title_from_caption)
                .unwrap_or_else(|| {
                    if is_synthetic_photo_heading(&img_name) {
                        String::new()
                    } else {
                        img_name.clone()
                    }
                });
            let id = ItemId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                slot: ItemSlot::Image(img_name.clone()),
            }
            .encode();
            ItemRow {
                id,
                kind: "photos",
                sub: "devices",
                title,
                filename: Some(img_name.clone()),
                source_kind: "device",
                source_id: None,
                source_label: source_label.clone(),
                day: day.to_owned(),
                time: time.clone(),
                sort_key: segment_sort_key(day, seg_key, None),
                stream: stream.to_owned(),
                segment: seg_key.to_owned(),
                facet: facet.clone(),
                format_label: img_name.rsplit('.').next().map(str::to_uppercase),
                pages: None,
                size_bytes: list_file_size(seg_dir, &img_name, detail),
                snippet: caption_raw
                    .as_deref()
                    .map(extract_snippet)
                    .unwrap_or_default(),
                media_url: Some(serve_file_url(day, stream, seg_key, &img_name)),
                audio_url: None,
                day_href: day_href_for(day, stream, seg_key, tab),
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn device_screenshot_row(
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    time: &str,
    source_label: &str,
    facet: Option<FacetBadge>,
    image: Option<&str>,
    snippet: String,
    detail: RowDetail,
) -> ItemRow {
    let title = match detail {
        RowDetail::Full => screenshot_title(
            screenshot_description(seg_dir, image.unwrap_or("screenshot_screen.png")).as_deref(),
        ),
        RowDetail::Keys => String::new(),
    };
    let slot = match image {
        Some(img_name) => ItemSlot::Image(img_name.to_owned()),
        None => ItemSlot::Doc(0),
    };
    let id = ItemId {
        day: day.to_owned(),
        stream: stream.to_owned(),
        segment: seg_key.to_owned(),
        slot,
    }
    .encode();
    ItemRow {
        id,
        kind: "screenshots",
        sub: "devices",
        title,
        filename: image.map(str::to_owned),
        source_kind: "device",
        source_id: None,
        source_label: source_label.to_owned(),
        day: day.to_owned(),
        time: time.to_owned(),
        sort_key: segment_sort_key(day, seg_key, None),
        stream: stream.to_owned(),
        segment: seg_key.to_owned(),
        facet,
        format_label: image.and_then(|img| img.rsplit('.').next().map(str::to_uppercase)),
        pages: None,
        size_bytes: image.and_then(|img| list_file_size(seg_dir, img, detail)),
        snippet,
        media_url: image.map(|img| serve_file_url(day, stream, seg_key, img)),
        audio_url: None,
        day_href: day_href_for(day, stream, seg_key, Some("screen")),
    }
}

#[allow(clippy::too_many_arguments)]
fn extract_device_screenshot_items(
    root: &Path,
    facets: Option<&mut FacetBadgeCache>,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    locale: &str,
    detail: RowDetail,
) -> Vec<ItemRow> {
    let images = list_segment_images(seg_dir);
    // With images the caption only feeds snippets; without, it decides the row.
    let caption_raw = if detail == RowDetail::Full || images.is_empty() {
        read_bounded_string(&seg_dir.join("screenshot_transcript.md"), 128 * 1024)
            .ok()
            .or_else(|| {
                read_bounded_string(&seg_dir.join("talents/screen_text.md"), 128 * 1024).ok()
            })
            .map(|(s, _)| s)
    } else {
        None
    };
    if images.is_empty() && caption_raw.is_none() {
        return Vec::new();
    }
    let facet = row_facet(facets, root, seg_dir, None, detail);
    let time = segment_time_hm(seg_key);
    let source_label =
        crate::window_catalog::text(locale, "journal.window.items.source.screenshots");
    let snippet = match detail {
        RowDetail::Full => caption_raw
            .as_deref()
            .map(|raw| screenshot_snippet(raw, locale))
            .unwrap_or_default(),
        RowDetail::Keys => String::new(),
    };

    if images.is_empty() {
        return vec![device_screenshot_row(
            day,
            stream,
            seg_key,
            seg_dir,
            &time,
            &source_label,
            facet,
            None,
            snippet,
            detail,
        )];
    }

    images
        .into_iter()
        .map(|img_name| {
            device_screenshot_row(
                day,
                stream,
                seg_key,
                seg_dir,
                &time,
                &source_label,
                facet.clone(),
                Some(&img_name),
                snippet.clone(),
                detail,
            )
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn extract_live_generic_items(
    root: &Path,
    facets: Option<&mut FacetBadgeCache>,
    day: &str,
    stream: &str,
    seg_key: &str,
    seg_dir: &Path,
    locale: &str,
    detail: RowDetail,
) -> Vec<ItemRow> {
    let mut out = Vec::new();
    let facet = row_facet(facets, root, seg_dir, None, detail);
    let time = segment_time_hm(seg_key);

    if let Some(tr_path) = find_jsonl_transcript_file(seg_dir)
        && let Some((topic, turns)) = list_transcript_turns(&tr_path, detail)
    {
        let audio_url = match detail {
            RowDetail::Full => find_audio_file(seg_dir, day, stream, seg_key),
            RowDetail::Keys => None,
        };
        let source_label =
            crate::window_catalog::text(locale, "journal.window.items.source.recording");
        let title = topic.unwrap_or_else(|| {
            turns
                .first()
                .map(|t| truncate_word_boundary(&t.text, 72, 24))
                .unwrap_or_else(|| format!("{source_label} · {time}"))
        });
        let snippet = transcript_snippet(&title, &turns);
        let id = ItemId {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            slot: ItemSlot::Transcript,
        }
        .encode();
        out.push(ItemRow {
            id,
            kind: "transcripts",
            sub: "audio",
            title,
            filename: None,
            source_kind: "device",
            source_id: None,
            source_label,
            day: day.to_owned(),
            time: time.clone(),
            sort_key: segment_sort_key(day, seg_key, None),
            stream: stream.to_owned(),
            segment: seg_key.to_owned(),
            facet: facet.clone(),
            format_label: Some("audio".to_owned()),
            pages: None,
            size_bytes: None,
            snippet,
            media_url: None,
            audio_url,
            day_href: day_href_for(day, stream, seg_key, Some("audio")),
        });
    }

    let screen_label =
        crate::window_catalog::text(locale, "journal.window.items.source.screenshots");
    for img_name in list_segment_images(seg_dir) {
        if !is_screenshot_filename(&img_name) {
            continue;
        }
        out.push(device_screenshot_row(
            day,
            stream,
            seg_key,
            seg_dir,
            &time,
            &screen_label,
            facet.clone(),
            Some(&img_name),
            String::new(),
            detail,
        ));
    }

    out
}

/// Bound a selected detail body to `max_bytes` on a UTF-8 character boundary.
fn bound_detail_text(mut text: String, max_bytes: usize) -> (String, bool) {
    if text.len() <= max_bytes {
        return (text, false);
    }
    text.truncate(text.floor_char_boundary(max_bytes));
    (text, true)
}

// ── Detail reader (`GET /app/items/api/item`) ───────────────────────────────

fn read_item_detail(
    root: &Path,
    today: &str,
    item_id: &ItemId,
    locale: &str,
) -> Option<ItemDetail> {
    if item_id.day.as_str() > today || item_id.segment.starts_with(".library-photo-") {
        return None;
    }
    if excluded_import_stream(&item_id.stream) {
        return None;
    }

    let day_dir = root.join("chronicle").join(&item_id.day);
    if !is_real_dir(&day_dir) {
        return None;
    }
    let seg_dir = if item_id.stream == DEFAULT_STREAM {
        day_dir.join(&item_id.segment)
    } else {
        let stream_dir = day_dir.join(&item_id.stream);
        if !is_real_dir(&stream_dir) {
            return None;
        }
        stream_dir.join(&item_id.segment)
    };
    if !segment_is_live(&seg_dir) {
        return None;
    }

    let ctx = ScanContext::load(root, item_id.stream.starts_with("import."), locale, today);
    if ctx.is_photos_stream(&item_id.stream) && library_photo_is_private(&seg_dir) {
        return None;
    }

    let mut facets = FacetBadgeCache::default();
    let mut degraded = ctx.degraded;
    let rows = extract_segment_items(
        root,
        &ctx,
        Some(&mut facets),
        &mut degraded,
        &item_id.day,
        &item_id.stream,
        &item_id.segment,
        &seg_dir,
        locale,
        RowDetail::Full,
    );
    let wanted_id = item_id.encode();
    let row = rows.into_iter().find(|r| r.id == wanted_id)?;

    let activity = match read_folder_activity(&seg_dir) {
        FolderRecord::Read(activity) => Some(activity),
        FolderRecord::Absent | FolderRecord::Unread => None,
    };
    let matched_event = activity.as_ref().and_then(|act| {
        row.filename.as_deref().and_then(|name| {
            act.events
                .iter()
                .find(|ev| ev.path == name && ev.event != FolderEventKind::Removed)
        })
    });

    let line_clock = LineClock {
        stream: &item_id.stream,
        segment: &item_id.segment,
        zone: solstone_core_journal_config::owner_zone(root),
    };
    let mut markdown = None;
    let mut turns = Vec::new();
    let mut caption_markdown = None;
    let mut caption_source = None;
    let mut photo_text = None;
    let mut description = None;
    let mut small_copy = false;
    let mut truncated = false;
    let mut merged_fallback = false;

    match &item_id.slot {
        ItemSlot::Doc(idx) => {
            if matches!(row.kind, "photos" | "screenshots") {
                let md_name = if row.kind == "screenshots" {
                    "screenshot_transcript.md"
                } else {
                    "image_transcript.md"
                };
                if let Ok((raw, trunc)) =
                    read_bounded_string(&seg_dir.join(md_name), MAX_DETAIL_BYTES)
                {
                    let (written, words) = split_photo_caption(&raw);
                    caption_markdown = (!written.is_empty()).then_some(written);
                    photo_text = words;
                    caption_source = Some("ai_description");
                    truncated = trunc;
                } else if row.kind == "screenshots"
                    && row.sub == "devices"
                    && let Ok((raw, trunc)) = read_bounded_string(
                        &seg_dir.join("talents/screen_text.md"),
                        MAX_DETAIL_BYTES,
                    )
                    && !raw.trim().is_empty()
                {
                    let cleaned = clean_screen_text_for_detail(&raw, locale);
                    if !cleaned.is_empty() {
                        caption_markdown = Some(cleaned);
                        caption_source = Some("screen_text");
                        truncated = trunc;
                    }
                }
            } else {
                let (raw, file_truncated) = read_bounded_string(
                    &seg_dir.join(DOCUMENT_TRANSCRIPT_FILE),
                    MAX_SCAN_FILE_BYTES,
                )
                .ok()?;
                let chunks = split_document_markdown(&raw);
                let doc = chunks.get(*idx)?;
                if chunks.len() == 1
                    && activity.as_ref().is_some_and(|a| {
                        a.events
                            .iter()
                            .filter(|e| {
                                e.kind.as_deref() == Some("documents")
                                    && e.event != FolderEventKind::Removed
                            })
                            .count()
                            > 1
                    })
                {
                    merged_fallback = true;
                }
                let (bounded, chunk_truncated) =
                    bound_detail_text(doc.markdown.clone(), MAX_DETAIL_BYTES);
                truncated = chunk_truncated || (file_truncated && *idx + 1 == chunks.len());
                markdown = Some(bounded);
            }
        }
        ItemSlot::Note(idx) => {
            let note_path = seg_dir.join(NOTE_TRANSCRIPT_FILE);
            if is_regular_file(&note_path) {
                let (raw, file_truncated) =
                    read_bounded_string(&note_path, MAX_SCAN_FILE_BYTES).ok()?;
                let chunks = split_import_notes(&raw, &item_id.stream);
                let note = chunks.get(*idx)?.clone();
                if chunks.len() == 1
                    && activity.as_ref().is_some_and(|a| {
                        a.events
                            .iter()
                            .filter(|e| {
                                e.kind.as_deref() == Some("notes")
                                    && e.event != FolderEventKind::Removed
                            })
                            .count()
                            > 1
                    })
                {
                    merged_fallback = true;
                }
                let note_markdown = match row.sub {
                    "folders" | "obsidian" => note.with_own_title().markdown,
                    _ => note.markdown,
                };
                let (bounded, chunk_truncated) = bound_detail_text(note_markdown, MAX_DETAIL_BYTES);
                truncated = chunk_truncated || (file_truncated && *idx + 1 == chunks.len());
                markdown = Some(bounded);
            } else if is_regular_file(&seg_dir.join(DOCUMENT_TRANSCRIPT_FILE)) {
                let (raw, trunc) =
                    read_bounded_string(&seg_dir.join(DOCUMENT_TRANSCRIPT_FILE), MAX_DETAIL_BYTES)
                        .ok()?;
                truncated = trunc;
                markdown = Some(raw);
            } else if let Some(tr_path) = find_jsonl_transcript_file(&seg_dir)
                && let Some((_, parsed_turns, trunc)) =
                    parse_jsonl_turns(&tr_path, MAX_DETAIL_BYTES, Some(&line_clock))
            {
                truncated = trunc;
                turns = parsed_turns;
            }
        }
        ItemSlot::Transcript => {
            if let Some(tr_path) = find_jsonl_transcript_file(&seg_dir)
                && let Some((_, parsed_turns, trunc)) =
                    parse_jsonl_turns(&tr_path, MAX_DETAIL_BYTES, Some(&line_clock))
            {
                truncated = trunc;
                turns = parsed_turns;
            } else if is_regular_file(&seg_dir.join(NOTE_TRANSCRIPT_FILE)) {
                let (raw, trunc) =
                    read_bounded_string(&seg_dir.join(NOTE_TRANSCRIPT_FILE), MAX_DETAIL_BYTES)
                        .ok()?;
                truncated = trunc;
                markdown = Some(raw);
            }
        }
        ItemSlot::Image(image) => {
            small_copy = row.kind == "photos"
                && ctx.is_photos_stream(&item_id.stream)
                && !holds_kept_original(&seg_dir);
            if row.kind == "screenshots" {
                description = screenshot_description(&seg_dir, image);
            }
            let read_caption =
                |name: &str| read_bounded_string(&seg_dir.join(name), MAX_DETAIL_BYTES).ok();
            let caption = if row.kind == "screenshots" {
                let primary = "screenshot_transcript.md";
                read_caption(primary)
                    .map(|text| (text, "ai_description"))
                    .or_else(|| {
                        // Only dedicated device lists also fall back on a read error.
                        if row.sub == "devices" && ctx.is_screenshots_stream(&item_id.stream)
                            || !is_regular_file(&seg_dir.join(primary))
                        {
                            read_caption("talents/screen_text.md").map(|text| (text, "screen_text"))
                        } else {
                            None
                        }
                    })
            } else {
                read_caption("image_transcript.md").map(|text| (text, "ai_description"))
            };
            if let Some(((raw, trunc), source_tag)) = caption
                && !raw.trim().is_empty()
            {
                let cleaned = if source_tag == "ai_description" {
                    let (written, words) = split_photo_caption(&raw);
                    photo_text = words;
                    written
                } else {
                    clean_screen_text_for_detail(&raw, locale)
                };
                caption_markdown = (!cleaned.is_empty()).then_some(cleaned);
                caption_source = Some(source_tag);
                truncated = trunc;
            }
        }
        ItemSlot::Email(email_id) => {
            let published = segment_items::published_item(&seg_dir, email_id)?;
            let (raw, trunc) = read_bounded_string(&published, MAX_DETAIL_BYTES).ok()?;
            truncated = trunc;
            if matches!(row.kind, "photos" | "screenshots") {
                caption_markdown = Some(raw);
                caption_source = Some("ai_description");
            } else {
                markdown = Some(raw);
            }
        }
    }

    Some(ItemDetail {
        id: row.id,
        kind: row.kind,
        sub: row.sub,
        title: row.title,
        filename: row.filename,
        source_kind: row.source_kind,
        source_id: row.source_id,
        source_label: row.source_label,
        day: row.day,
        time: row.time,
        stream: row.stream,
        segment: row.segment,
        facet: row.facet,
        format_label: row.format_label,
        pages: row.pages,
        size_bytes: row.size_bytes,
        origin_url: matched_event.and_then(|e| e.origin_url.clone()),
        downloaded_by: matched_event
            .and_then(|e| e.downloaded_by.clone().or_else(|| e.source_app.clone())),
        day_href: row.day_href,
        markdown,
        turns,
        audio_url: row.audio_url,
        media_url: row.media_url,
        caption_markdown,
        caption_source,
        photo_text,
        description,
        small_copy,
        truncated,
        merged_fallback,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use solstone_core_format::obsidian::{NoteEntry, render_transcript};
    use tower::ServiceExt;

    #[test]
    fn an_import_type_that_is_a_word_is_said_in_the_readers_language() {
        for kind in ["text", "image", "document"] {
            assert_eq!(super::humanize_import_source_type(kind, "en-US"), kind);
            assert_ne!(super::humanize_import_source_type(kind, "es-419"), kind);
        }
        assert_eq!(
            super::humanize_import_source_type("audio_archive", "en-US"),
            "audio archive"
        );
        assert_eq!(
            super::humanize_import_source_type("day_one", "de"),
            "day one"
        );
    }

    #[test]
    fn an_import_is_dated_in_the_readers_language() {
        const AT: &str = "20261027_140500";
        let date = |today, locale| {
            format_import_date(AT, today, locale).replace(['\u{2068}', '\u{2069}'], "")
        };
        assert_eq!(date("20261222", "en-US"), "Oct 27");
        assert_eq!(date("20270101", "en-US"), "Oct 27, 2026");
        assert_eq!(date("20261222", "de"), "27. Okt");
        assert_eq!(date("20261222", "zh-Hans"), "10月 27日");
        assert_eq!(format_import_clock(AT, "en-US").unwrap(), "2:05 PM");
        assert_eq!(format_import_clock(AT, "de").unwrap(), "14:05");
    }

    async fn get_json(
        root: &Path,
        uri: &str,
        basis: Option<AccessBasis>,
        fixed_now: Option<jiff::Timestamp>,
    ) -> (StatusCode, Value) {
        let app = router_with_clock(root.to_path_buf(), fixed_now);
        let mut req = Request::get(uri);
        if let Some(b) = basis {
            req = req.extension(b);
        }
        let resp = app.oneshot(req.body(Body::empty()).unwrap()).await.unwrap();
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let val = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, val)
    }

    fn seed_folder_config(root: &Path, id: &str, name: &str, kinds: &[&str], facet: Option<&str>) {
        let dir = root.join("config/folders").join(format!("dir_{id}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("folder.json"),
            serde_json::json!({
                "v": 1,
                "id": id,
                "name": name,
                "facet": facet,
                "kinds": kinds,
                "devices": {},
                "last_synced_at": "2026-12-01T14:00:00Z",
                "event_count": 5
            })
            .to_string(),
        )
        .unwrap();
    }

    #[tokio::test]
    async fn folder_bound_stream_splits_real_pdfs_and_notes_with_internal_rules_and_h2s() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "#2E6F9E", "", None).unwrap();
        seed_folder_config(
            root,
            "cedar-1",
            "Cedar Creek",
            &["documents", "notes", "transcripts", "photos"],
            Some("work"),
        );

        let bound = solstone_core_segment::bind_named_stream(
            root,
            "20261201",
            "140000_300",
            "laptop_dl",
            "sha256:1111111111111111111111111111111111111111111111111111111111111111",
            &folder_stream_source("cedar-1"),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(bound.stream, "laptop_dl");

        let seg = root.join("chronicle/20261201/laptop_dl/140000_300");
        fs::create_dir_all(seg.join("talents")).unwrap();

        // Two PDFs concatenated in exact folder.rs format, including internal --- and body --- rules.
        let pdf1 = "# Trail Map\n\n**Type:** Document\n**Pages:** 2\n**Source:** maps/trail.pdf\n\n---\n\n## Page 1\n\nNorth loop overview.\n\n---\n\nFooter line.\n";
        let pdf2 = "# Budget\n\n**Type:** Document\n**Pages:** 1\n**Source:** finance/budget.pdf\n\n---\n\n## Page 1\n\nTotals and notes.\n";
        fs::write(
            seg.join(DOCUMENT_TRANSCRIPT_FILE),
            format!("{pdf1}\n---\n\n{pdf2}"),
        )
        .unwrap();

        // Two nested notes written by obsidian::render_transcript with internal ## Subheading.
        let notes_md = render_transcript(&[
            NoteEntry {
                path: "trips/packing.md".to_owned(),
                status: None,
                body: "First line.\n\n## Gear list\n\nTent and stove.".to_owned(),
            },
            NoteEntry {
                path: "trips/menu.md".to_owned(),
                status: None,
                body: "## Breakfast\n\nOatmeal.".to_owned(),
            },
        ]);
        fs::write(seg.join(NOTE_TRANSCRIPT_FILE), notes_md).unwrap();

        // One transcript JSONL + two photos + one activity-only/refused event.
        fs::write(
            seg.join(FOLDER_TRANSCRIPT_FILE),
            "{\"title\":\"Standup\"}\n{\"speaker\":\"Alex\",\"time\":\"00:02\",\"text\":\"Welcome everyone.\"}\n",
        )
        .unwrap();
        fs::write(seg.join("photo_aabbccddeeff.jpg"), b"\xff\xd8\xff\xe0img1").unwrap();
        fs::write(seg.join("photo_112233445566.jpg"), b"\xff\xd8\xff\xe0img2").unwrap();

        fs::write(
            seg.join("talents").join(FOLDER_ACTIVITY_FILE),
            serde_json::json!({
                "v": 1,
                "folder_id": "cedar-1",
                "folder_name": "Cedar Creek",
                "owner_facet": "work",
                "events": [
                    {"key":"e1","event":"added","path":"maps/trail.pdf","at":"2026-12-01T14:01:00Z","at_ms":1,"offset_ms":60000,"size":2048,"kind":"documents"},
                    {"key":"e2","event":"added","path":"finance/budget.pdf","at":"2026-12-01T14:02:00Z","at_ms":2,"offset_ms":120000,"size":1024,"kind":"documents"},
                    {"key":"e3","event":"added","path":"trips/packing.md","at":"2026-12-01T14:03:00Z","at_ms":3,"offset_ms":180000,"size":300,"kind":"notes"},
                    {"key":"e4","event":"added","path":"trips/menu.md","at":"2026-12-01T14:04:00Z","at_ms":4,"offset_ms":240000,"size":120,"kind":"notes"},
                    {"key":"e5","event":"added","path":"calls/standup.vtt","at":"2026-12-01T14:04:10Z","at_ms":5,"offset_ms":250000,"size":500,"kind":"transcripts"},
                    {"key":"e6","event":"added","path":"pics/bridge.jpg","at":"2026-12-01T14:04:20Z","at_ms":6,"offset_ms":260000,"size":900,"kind":"photos","landed_file":"photo_aabbccddeeff.jpg"},
                    {"key":"e7","event":"added","path":"pics/creek.jpg","at":"2026-12-01T14:04:30Z","at_ms":7,"offset_ms":270000,"size":950,"kind":"photos","landed_file":"photo_112233445566.jpg"},
                    {"key":"e8","event":"added","path":"broken/corrupt.pdf","at":"2026-12-01T14:04:40Z","at_ms":8,"offset_ms":280000,"size":10,"kind":"other"}
                ]
            })
            .to_string(),
        )
        .unwrap();

        let now = "2026-12-02T12:00:00Z".parse().unwrap();
        let (status, body) = get_json(
            root,
            "/app/items/api/list?scope=folder:cedar-1&kind=documents",
            Some(AccessBasis::Localhost),
            Some(now),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["counts"]["documents"], 2);
        assert_eq!(body["counts"]["notes"], 2);
        assert_eq!(body["counts"]["transcripts"], 1);
        assert_eq!(body["counts"]["photos"], 2);
        assert_eq!(body["counts"]["screenshots"], 0);
        assert_eq!(body["total_all"], 7);
        assert_eq!(
            body["scope"]["enabled_kinds"],
            json!(["documents", "notes", "transcripts", "photos"])
        );

        let docs = body["items"].as_array().unwrap();
        assert_eq!(docs.len(), 2);
        let doc_files: BTreeSet<&str> =
            docs.iter().filter_map(|d| d["filename"].as_str()).collect();
        assert_eq!(
            doc_files,
            BTreeSet::from(["maps/trail.pdf", "finance/budget.pdf"])
        );

        // Fetch individual doc detail and verify internal horizontal rule stayed intact.
        let trail_id = docs
            .iter()
            .find(|d| d["filename"] == "maps/trail.pdf")
            .unwrap()["id"]
            .as_str()
            .unwrap();
        let (d_status, detail) = get_json(
            root,
            &format!(
                "/app/items/api/item?id={}",
                percent_encode_query_value(trail_id)
            ),
            Some(AccessBasis::Localhost),
            Some(now),
        )
        .await;
        assert_eq!(d_status, StatusCode::OK);
        assert!(
            detail["markdown"]
                .as_str()
                .unwrap()
                .contains("Footer line.")
        );
        assert_eq!(detail["pages"], 2);
        assert_eq!(detail["merged_fallback"], false);
        assert!(
            !detail["markdown"]
                .as_str()
                .unwrap()
                .contains("**Type:** Document")
        );

        // A DOCX with a page count must classify under word-other / DOCX, never PDF.
        assert_eq!(
            classify_doc_sub_and_format(Some("lease.docx"), Some("DOCX"), Some(3)),
            ("word-other", "DOCX".to_owned())
        );

        // Verify notes kept their internal ## Subheading without splitting into phantom items.
        let (n_status, notes_body) = get_json(
            root,
            "/app/items/api/list?scope=folder:cedar-1&kind=notes",
            None,
            Some(now),
        )
        .await;
        assert_eq!(n_status, StatusCode::OK);
        let notes = notes_body["items"].as_array().unwrap();
        assert_eq!(notes.len(), 2);
        let packing = notes
            .iter()
            .find(|n| n["filename"] == "trips/packing.md")
            .unwrap();
        // A note is titled by what it says, and the preview goes on from there.
        assert_eq!(packing["title"], "First line.");
        assert!(!packing["snippet"].as_str().unwrap().contains("First line."));
        assert!(notes.iter().any(|n| n["title"] == "Breakfast"));
        let (nd_status, nd_body) = get_json(
            root,
            &format!(
                "/app/items/api/item?id={}",
                percent_encode_query_value(packing["id"].as_str().unwrap())
            ),
            None,
            Some(now),
        )
        .await;
        assert_eq!(nd_status, StatusCode::OK);
        assert!(
            nd_body["markdown"]
                .as_str()
                .unwrap()
                .contains("## Gear list")
        );
        // The reader's header already has the path, so the note starts with itself.
        assert!(
            nd_body["markdown"]
                .as_str()
                .unwrap()
                .starts_with("First line.")
        );

        // Verify photo day_href uses #key/image (transcripts.js tab ID).
        let (p_status, photos_body) = get_json(
            root,
            "/app/items/api/list?scope=folder:cedar-1&kind=photos",
            None,
            Some(now),
        )
        .await;
        assert_eq!(p_status, StatusCode::OK);
        assert_eq!(
            photos_body["items"][0]["day_href"],
            "/app/memories/20261201?stream=laptop_dl#140000_300/image"
        );
    }

    #[tokio::test]
    async fn deletion_markers_private_photos_future_days_and_symlinks_are_excluded() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("config")).unwrap();
        // Owner zone Pacific/Honolulu (UTC-10): 2026-12-02T08:00:00Z is still
        // 2026-12-01 there, while UTC and the Americas from Denver east are
        // already on the 2nd, so a host zone in place of the owner's shows.
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"Pacific/Honolulu"}}"#,
        )
        .unwrap();
        let fixed_now: jiff::Timestamp = "2026-12-02T08:00:00Z".parse().unwrap();

        // (a) Live-named segment with sibling .removing_ staged marker.
        let staged = root.join("chronicle/20261201/import.document/100000_300");
        fs::create_dir_all(&staged).unwrap();
        fs::write(staged.join(DOCUMENT_TRANSCRIPT_FILE), "# Staged\n\nBody\n").unwrap();
        fs::create_dir_all(root.join("chronicle/20261201/import.document/.removing_100000_300"))
            .unwrap();

        // (b) Tombstoned segment.
        let tomb = root.join("chronicle/20261201/import.document/110000_300");
        fs::create_dir_all(&tomb).unwrap();
        fs::write(tomb.join(DOCUMENT_TRANSCRIPT_FILE), "# Tomb\n\nBody\n").unwrap();
        fs::write(tomb.join("tombstone.json"), r#"{"reason":"deleted"}"#).unwrap();

        // (c) Private library photo on a device-named stream bound to PHOTOS_SOURCE.
        let photo_stream = solstone_core_segment::bind_named_stream(
            root,
            "20261201",
            "120000_300",
            "phone_photos",
            "sha256:2222222222222222222222222222222222222222222222222222222222222222",
            PHOTOS_SOURCE,
            &Default::default(),
        )
        .unwrap();
        let priv_dir = root
            .join("chronicle/20261201")
            .join(&photo_stream.stream)
            .join("120000_300");
        fs::create_dir_all(&priv_dir).unwrap();
        fs::write(priv_dir.join(LIBRARY_PHOTO_RAW), b"\xff\xd8\xff\xe0raw").unwrap();
        fs::write(priv_dir.join("visible.jpg"), b"\xff\xd8\xff\xe0priv").unwrap();
        // Private still has library_photo.jpg without completed description/visibility marker.

        // (d) Future day in owner_zone (20261202 is tomorrow in Honolulu even though UTC is Dec 2).
        let future = root.join("chronicle/20261202/import.document/090000_300");
        fs::create_dir_all(&future).unwrap();
        fs::write(future.join(DOCUMENT_TRANSCRIPT_FILE), "# Future\n\nBody\n").unwrap();

        // (e) Live kept photo on today (20261201) + internal library_photo.jpg must never surface.
        let live_photo = root
            .join("chronicle/20261201")
            .join(&photo_stream.stream)
            .join("130000_300");
        fs::create_dir_all(&live_photo).unwrap();
        fs::write(live_photo.join("kept.jpg"), b"\xff\xd8\xff\xe0kept").unwrap();
        fs::write(
            live_photo.join(LIBRARY_PHOTO_RAW),
            b"\xff\xd8\xff\xe0internal",
        )
        .unwrap();
        fs::write(
            live_photo.join(LIBRARY_PHOTO_RESULT),
            r#"{"status":"kept"}"#,
        )
        .unwrap();
        fs::write(
            live_photo.join("image_transcript.md"),
            "# Sunny porch\n\nA warm afternoon.\n",
        )
        .unwrap();

        // Also seed a symlink segment escaping the journal root on Unix.
        #[cfg(unix)]
        let outside = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        {
            fs::write(
                outside.path().join(DOCUMENT_TRANSCRIPT_FILE),
                "# Escaped\n\nSecret\n",
            )
            .unwrap();
            let sym_parent = root.join("chronicle/20261201/import.document");
            fs::create_dir_all(&sym_parent).unwrap();
            std::os::unix::fs::symlink(outside.path(), sym_parent.join("140000_300")).unwrap();
        }

        let (status, body) = get_json(
            root,
            "/app/items/api/list",
            Some(AccessBasis::Localhost),
            Some(fixed_now),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["total_all"], 1);
        assert_eq!(body["kind"], "photos");
        let items = body["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["filename"], "kept.jpg");
        assert!(
            !items[0]["media_url"]
                .as_str()
                .unwrap()
                .contains(LIBRARY_PHOTO_RAW)
        );
        // Standalone photo segment omits /image tab suffix.
        assert_eq!(
            items[0]["day_href"],
            "/app/memories/20261201?stream=phone_photos#130000_300"
        );

        // Direct item reads on excluded segments return 404.
        for hidden_id in [
            "20261201|import.document|100000_300|doc:0",
            "20261201|import.document|110000_300|doc:0",
            #[cfg(unix)]
            "20261201|import.document|140000_300|doc:0",
            "20261202|import.document|090000_300|doc:0",
            "20261201|phone_photos|120000_300|img:visible.jpg",
        ] {
            let (st, _) = get_json(
                root,
                &format!(
                    "/app/items/api/item?id={}",
                    percent_encode_query_value(hidden_id)
                ),
                Some(AccessBasis::Localhost),
                Some(fixed_now),
            )
            .await;
            assert_eq!(st, StatusCode::NOT_FOUND, "must hide {hidden_id}");
        }
        // Internal library_photo.jpg rejected at syntax validation as 400.
        let (st, _) = get_json(
            root,
            "/app/items/api/item?id=20261201%7Cphone_photos%7C130000_300%7Cimg%3Alibrary_photo.jpg",
            Some(AccessBasis::Localhost),
            Some(fixed_now),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn day_one_entries_in_one_segment_have_individual_items_and_details() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now = "2026-12-02T12:00:00Z".parse().unwrap();
        let seg = root.join("chronicle/20261201/import.day_one/110000_300");
        fs::create_dir_all(&seg).unwrap();
        let entries = [
            (
                "a".repeat(32),
                "Walk",
                "Up the hill.\n## A clipping\nSource: my notebook",
            ),
            ("b".repeat(32), "Swim", "Into the lake."),
        ];
        let mut blocks = Vec::new();
        for (id, title, body) in &entries {
            let doc = render_transcript(&[NoteEntry {
                path: format!("{title}.md"),
                status: None,
                body: body.to_string(),
            }]);
            blocks.push(format!(
                "<!-- Day One {id} -->\n{doc}\n<!-- /Day One {id} {} -->",
                "0".repeat(64)
            ));
        }
        fs::write(seg.join(NOTE_TRANSCRIPT_FILE), blocks.join("\n\n")).unwrap();

        let (status, count) = get_json(root, "/app/items/api/list?limit=0", None, Some(now)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(count["counts"]["notes"], 2);
        let (status, list) =
            get_json(root, "/app/items/api/list?kind=notes", None, Some(now)).await;
        assert_eq!(status, StatusCode::OK);
        let rows = list["items"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for (_, title, body) in entries {
            let row = rows.iter().find(|row| row["title"] == title).unwrap();
            assert_eq!(row["sub"], "imported");
            assert_eq!(row["source_label"], "Day One");
            assert!(!row["snippet"].as_str().unwrap().contains("<!--"));
            let uri = format!(
                "/app/items/api/item?id={}",
                percent_encode_query_value(row["id"].as_str().unwrap())
            );
            let (status, detail) = get_json(root, &uri, None, Some(now)).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(
                detail["markdown"].as_str().unwrap().trim_end(),
                format!("## {title}\nSource: {title}.md\n\n{body}")
            );
        }
    }

    #[test]
    fn an_untitled_day_one_entry_is_named_by_its_own_words() {
        let note = |name: &str, author: Option<&str>, body: &str| {
            let id = "a".repeat(32);
            let doc = render_transcript(&[NoteEntry {
                path: format!("{name}.md"),
                status: author.map(str::to_owned),
                body: body.to_owned(),
            }]);
            let raw = format!(
                "<!-- Day One {id} -->\n{doc}\n<!-- /Day One {id} {} -->",
                "0".repeat(64)
            );
            let mut notes = split_import_notes(&raw, "import.day_one");
            assert_eq!(notes.len(), 1);
            notes.remove(0)
        };
        let photo = |label: &str| {
            format!(
                "[{label}](/app/transcripts/20250101?stream=import.day_one#120000_300/transcript)"
            )
        };
        let numbered = format!("{}\n\nMore words.", photo("Dock at dawn (photo 1)"));
        let repeated = format!(
            "{}\n\nSwept the porch and waited.\nThen soup.",
            photo("Swept the porch and waited. (photo 1)")
        );
        let inline = format!("Swept the porch {}\nThen soup.", photo("Swept the porch"));
        let edited = format!(
            "{}\n\nedited\nFound the words later.",
            photo("Day One · 2025-01-01")
        );
        let commented = format!(
            "{}\n\nSam 2025-02-03T12:00:00Z\nLovely.",
            photo("Day One · 2025-01-01")
        );
        let recording = format!(
            "Sam 2025-02-03T12:00:00Z\nLovely.\n\n{}",
            photo("Day One · 2025-01-01")
        );
        let listed = format!("{}\n\n1. Coffee\n2. Tea", photo("Coffee"));
        for (body, title, snippet) in [
            (
                recording.as_str(),
                "Day One · 2025-01-01",
                "Sam 2025-02-03T12:00:00Z Lovely.",
            ),
            (&listed, "1. Coffee", "2. Tea"),
            (
                "![](dayone-moment://p1)\n\nedited\nFound the words later.",
                "Found the words later.",
                "",
            ),
            (
                "Up the hill.\n\nSam 2025-02-03T12:00:00Z\nLovely.",
                "Up the hill.",
                "Sam 2025-02-03T12:00:00Z Lovely.",
            ),
            (
                "# Seed order\n\nBeans and peas.",
                "Seed order",
                "Beans and peas.",
            ),
            (
                "Swept the porch.\nThen soup.",
                "Swept the porch.",
                "Then soup.",
            ),
            (numbered.as_str(), "Dock at dawn", "More words."),
            (&repeated, "Swept the porch and waited.", "Then soup."),
            (&inline, "Swept the porch", "Then soup."),
            (
                "Swept the porch ![](dayone-moment://p1)\nThen soup.",
                "Swept the porch",
                "Then soup.",
            ),
            (
                &edited,
                "Day One · 2025-01-01",
                "edited Found the words later.",
            ),
            (
                &commented,
                "Day One · 2025-01-01",
                "Sam 2025-02-03T12:00:00Z Lovely.",
            ),
        ] {
            for (name, author) in [
                ("Journal.json", None),
                ("2025-01-01", None),
                ("2025-01-01", Some("Robin")),
            ] {
                let note = note(name, author, body);
                assert_eq!(note.title, title, "{name}: {body:?}");
                assert_eq!(note.snippet, snippet, "{name}: {body:?}");
                assert_eq!(note.source_path, None);
                let shown = match author {
                    Some(author) => format!("{author}\n\n{body}"),
                    None => body.to_owned(),
                };
                assert_eq!(note.markdown, shown);
            }
        }
        let generated = photo(&format!("{}.m4a", "0a".repeat(16)));
        for (name, title) in [
            ("Journal.json", "Day One"),
            ("", "Day One"),
            ("2025-01-01", "2025-01-01"),
        ] {
            for (body, snippet) in [
                ("", ""),
                ("❤️❤️", "❤️❤️"),
                (generated.as_str(), ""),
                (
                    "![](dayone-moment://p1)\n\nSam 2025-02-03T12:00:00Z\nLovely.",
                    "Sam 2025-02-03T12:00:00Z Lovely.",
                ),
            ] {
                let note = note(name, None, body);
                assert_eq!(note.title, title, "{name}: {body:?}");
                assert_eq!(note.snippet, snippet, "{name}: {body:?}");
                let shown = if body.is_empty() {
                    format!("## {title}")
                } else {
                    body.to_owned()
                };
                assert_eq!(note.markdown, shown);
            }
        }
        let titled = note("Walk", Some("Robin"), "Up the hill.");
        assert_eq!(titled.title, "Walk");
        assert_eq!(titled.source_path.as_deref(), Some("Walk.md"));
    }

    #[tokio::test]
    async fn daylio_notes_at_the_same_time_have_individual_items() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now = "2026-12-02T12:00:00Z".parse().unwrap();
        let segment = root.join("chronicle/20261201/import.daylio/110000_300");
        fs::create_dir_all(&segment).unwrap();
        let entries = [("Garden", "Picked herbs."), ("Kitchen", "Made soup.")];
        let notes = entries.map(|(title, body)| NoteEntry {
            path: format!("{title} · 11:00.md"),
            status: None,
            body: body.to_owned(),
        });
        fs::write(
            segment.join(NOTE_TRANSCRIPT_FILE),
            render_transcript(&notes),
        )
        .unwrap();

        let (_, counts) = get_json(root, "/app/items/api/list?limit=0", None, Some(now)).await;
        assert_eq!(counts["counts"]["notes"], 2);
        let (_, list) = get_json(root, "/app/items/api/list?kind=notes", None, Some(now)).await;
        let rows = list["items"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for (title, body) in entries {
            let title = format!("{title} · 11:00");
            let row = rows.iter().find(|row| row["title"] == title).unwrap();
            assert_eq!(row["source_label"], "Daylio");
            assert_eq!(row["sub"], "imported");
            let id = percent_encode_query_value(row["id"].as_str().unwrap());
            let (status, detail) = get_json(
                root,
                &format!("/app/items/api/item?id={id}"),
                None,
                Some(now),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert!(
                detail["markdown"]
                    .as_str()
                    .unwrap()
                    .trim_end()
                    .ends_with(body)
            );
        }
    }

    const GARDEN_IMPORT: &str = "20261201_180000";
    const KITCHEN_IMPORT: &str = "20261201_190000";
    const LATER_IMPORT: &str = "20261201_200000";

    /// Plan a one-note diary against what the journal holds, then write what an
    /// import leaves: notes, records and its own list of recordings.
    fn import_daylio(root: &Path, id: &str, zone: &str, row: &str, choices: Vec<daylio::Choice>) {
        let entries = root.join(DAYLIO_RECORDS_DIR);
        fs::create_dir_all(&entries).unwrap();
        let held = read_daylio_records(&entries);
        assert!(!held.degraded);
        let held: Vec<StoredOccurrence> = held.by_segment.into_values().flatten().collect();
        let ledger = daylio::Ledger {
            version: 1,
            occurrences: held.iter().map(|r| r.occurrence.clone()).collect(),
        };
        let csv = format!("full_date,date,weekday,time,mood,activities,note_title,note\n{row}\n");
        let source_zone = jiff::tz::TimeZone::get(zone).unwrap();
        let plan = daylio::plan(
            &daylio::read_diary(csv.as_bytes()).unwrap(),
            &daylio::PlanRequest {
                source_zone: &source_zone,
                source_zone_name: zone,
                journal_zone: &jiff::tz::TimeZone::UTC,
                journal_zone_name: "UTC",
                date_range: None,
                records: None,
                omit: BTreeSet::new(),
                fold_choices: BTreeMap::new(),
                choices,
                ledger: &ledger,
            },
        )
        .unwrap();
        assert!(plan.blockers.is_empty(), "{:?}", plan.blockers);
        assert!(!plan.files.is_empty());

        let mut segments = Vec::new();
        for file in &plan.files {
            let dir = root
                .join("chronicle")
                .join(&file.day)
                .join(daylio::STREAM)
                .join(&file.segment);
            if file.contents.is_empty() {
                fs::remove_dir_all(&dir).unwrap();
                continue;
            }
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(NOTE_TRANSCRIPT_FILE), &file.contents).unwrap();
            segments.push(json!({"day": file.day, "stream": daylio::STREAM, "key": file.segment}));
        }
        fs::remove_dir_all(&entries).unwrap();
        fs::create_dir_all(&entries).unwrap();
        for occurrence in plan.next_ledger.occurrences {
            let import_id = held
                .iter()
                .find(|r| r.occurrence.id == occurrence.id)
                .map_or(id, |r| r.import_id.as_str())
                .to_owned();
            let name = daylio::occurrence_file_stem(&occurrence.id).unwrap() + ".json";
            let record = StoredOccurrence {
                day: occurrence.journal_day.clone(),
                segment: occurrence.segment_key.clone(),
                import_id,
                occurrence,
            };
            fs::write(entries.join(name), serde_json::to_vec(&record).unwrap()).unwrap();
        }

        let import = root.join("imports").join(id);
        fs::create_dir_all(&import).unwrap();
        fs::write(
            import.join("import.json"),
            json!({"import_id": id, "source": "daylio", "original_filename": format!("{id}.csv")})
                .to_string(),
        )
        .unwrap();
        fs::write(
            import.join("manifest.json"),
            json!({"source_type": "daylio", "entry_count": 1}).to_string(),
        )
        .unwrap();
        fs::write(
            import.join("content_manifest.jsonl"),
            json!({"segments": segments}).to_string(),
        )
        .unwrap();
    }

    fn import_garden_and_kitchen(root: &Path) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        import_daylio(
            root,
            GARDEN_IMPORT,
            "UTC",
            "2026-12-01,December 1,Tuesday,11:00,good,,Garden,Picked herbs.",
            vec![],
        );
        import_daylio(
            root,
            KITCHEN_IMPORT,
            "UTC",
            "2026-12-01,December 1,Tuesday,11:00,rad,cooking,Kitchen,\"Made soup.\r\n\r\nShared it.\"",
            vec![daylio::Choice::AddDistinct { incoming: 1 }],
        );
    }

    fn daylio_items(root: &Path) -> Router {
        router_with_clock(
            root.to_path_buf(),
            Some("2026-12-02T12:00:00Z".parse().unwrap()),
        )
    }

    async fn ask(app: &Router, uri: &str) -> Value {
        let request = Request::get(uri).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    /// Cache the past day the way the count does. Every folder is dated back
    /// first, so a later change shows whatever the clock's resolution.
    async fn warm(root: &Path, app: &Router, notes: usize) {
        fn date_back(dir: &Path) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if is_real_dir(&path) {
                    date_back(&path);
                }
            }
            let at = filetime::FileTime::from_unix_time(1_764_590_400, 0);
            filetime::set_file_mtime(dir, at).unwrap();
        }
        for top in ["chronicle", "config", "imports"] {
            date_back(&root.join(top));
        }
        let counted = ask(app, "/app/items/api/list?limit=0").await;
        assert_eq!(counted["counts"]["notes"], notes);
    }

    /// Each import that lists notes, with the notes' titles. Counts, labels and
    /// the opened notes have to agree with it.
    async fn notes_by_import(app: &Router) -> BTreeMap<String, Vec<String>> {
        let all = ask(app, "/app/items/api/list?kind=notes").await;
        let mut found = BTreeMap::new();
        for scope in all["scopes"]["imports"].as_array().unwrap() {
            let id = scope["id"].as_str().unwrap();
            let uri = format!("/app/items/api/list?kind=notes&scope=import:{id}");
            let listed = ask(app, &uri).await;
            let rows = listed["items"].as_array().unwrap();
            assert_eq!(scope["count"], rows.len());
            assert_eq!(listed["counts"]["notes"], rows.len());
            let mut titles = Vec::new();
            for row in rows {
                let item = percent_encode_query_value(row["id"].as_str().unwrap());
                let opened = ask(app, &format!("/app/items/api/item?id={item}")).await;
                for note in [row, &opened] {
                    assert_eq!(note["source_id"], id);
                    assert_eq!(note["source_label"], format!("{id}.csv"));
                }
                let title = row["title"].as_str().unwrap();
                assert!(opened["markdown"].as_str().unwrap().contains(title));
                titles.push(title.to_owned());
            }
            found.insert(id.to_owned(), titles);
        }
        found
    }

    fn owned(pairs: &[(&str, &str)]) -> BTreeMap<String, Vec<String>> {
        pairs
            .iter()
            .map(|(id, title)| ((*id).to_owned(), vec![(*title).to_owned()]))
            .collect()
    }

    #[tokio::test]
    async fn daylio_notes_in_one_recording_stay_with_their_own_imports() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        import_garden_and_kitchen(root);
        let app = daylio_items(root);
        let both = owned(&[
            (GARDEN_IMPORT, "Garden · 11:00"),
            (KITCHEN_IMPORT, "Kitchen · 11:00"),
        ]);
        warm(root, &app, 2).await;
        assert_eq!(notes_by_import(&app).await, both);

        // A later import edits the first import's note.
        let garden = read_daylio_records(&root.join(DAYLIO_RECORDS_DIR))
            .by_segment
            .into_values()
            .flatten()
            .find(|r| r.import_id == GARDEN_IMPORT)
            .unwrap();
        import_daylio(
            root,
            LATER_IMPORT,
            "UTC",
            "2026-12-01,December 1,Tuesday,11:00,good,,Garden,Picked herbs and beans.",
            vec![daylio::Choice::RecordEdit {
                incoming: 1,
                target: garden.occurrence.id,
            }],
        );
        let note = root.join("chronicle/20261201/import.daylio/110000_300/note_transcript.md");
        let edited = fs::read_to_string(&note).unwrap();
        assert!(edited.matches("beans").count() > 1, "{edited}");
        assert_eq!(notes_by_import(&app).await, both);

        warm(root, &app, 2).await;
        let deleted = solstone_core_import_web::routes(root.to_path_buf())
            .oneshot(
                Request::delete(format!("/app/import/api/imports/{GARDEN_IMPORT}"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deleted.status(), StatusCode::OK);
        let deleted = to_bytes(deleted.into_body(), usize::MAX).await.unwrap();
        let deleted: Value = serde_json::from_slice(&deleted).unwrap();
        assert_eq!(
            notes_by_import(&app).await,
            owned(&[(KITCHEN_IMPORT, "Kitchen · 11:00")])
        );

        warm(root, &app, 1).await;
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::attach(
                root,
                kinds,
                deleted["trash"]["id"].as_str().unwrap(),
                solstone_core_removals::Action::Recover,
                solstone_core_removals::Surface::Web {
                    page: solstone_core_removals::Page::Import,
                },
            )
        })
        .unwrap();
        assert_eq!(notes_by_import(&app).await, both);
    }

    #[tokio::test]
    async fn a_moved_daylio_note_stays_with_the_import_that_brought_it() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let row = "2026-12-01,December 1,Tuesday,11:00,good,,Garden,Picked herbs.";
        import_daylio(root, GARDEN_IMPORT, "UTC", row, vec![]);
        let held = read_daylio_records(&root.join(DAYLIO_RECORDS_DIR));
        let occurrence = held.by_segment.into_values().flatten().next().unwrap();
        let app = daylio_items(root);
        warm(root, &app, 1).await;
        import_daylio(
            root,
            LATER_IMPORT,
            "Asia/Tokyo",
            row,
            vec![daylio::Choice::Replace {
                occurrence: occurrence.occurrence.id,
            }],
        );
        let stream = root.join("chronicle/20261201/import.daylio");
        assert!(stream.join("020000_300").is_dir());
        assert!(!stream.join("110000_300").exists());
        assert_eq!(
            notes_by_import(&app).await,
            owned(&[(GARDEN_IMPORT, "Garden · 11:00")])
        );
    }

    #[tokio::test]
    async fn a_daylio_note_without_a_record_is_not_given_to_a_guessed_import() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        import_garden_and_kitchen(root);
        let app = daylio_items(root);
        warm(root, &app, 2).await;

        fs::remove_dir_all(root.join(DAYLIO_RECORDS_DIR)).unwrap();
        assert!(notes_by_import(&app).await.is_empty());
        let list = ask(&app, "/app/items/api/list?kind=notes").await;
        assert_eq!(list["degraded"], false);
        for row in list["items"].as_array().unwrap() {
            assert_eq!(row["source_id"], Value::Null);
            assert_eq!(row["source_label"], "Daylio");
        }

        // One import alone lists this recording.
        let alone = tempfile::tempdir().unwrap();
        let root = alone.path();
        let row = "2026-12-01,December 1,Tuesday,11:00,good,,Garden,Picked herbs.";
        import_daylio(root, GARDEN_IMPORT, "UTC", row, vec![]);
        fs::remove_dir_all(root.join(DAYLIO_RECORDS_DIR)).unwrap();
        assert_eq!(
            notes_by_import(&daylio_items(root)).await,
            owned(&[(GARDEN_IMPORT, "Garden · 11:00")])
        );
    }

    #[tokio::test]
    async fn a_damaged_daylio_record_is_reported_and_read_again() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        import_garden_and_kitchen(root);
        let app = daylio_items(root);
        let both = notes_by_import(&app).await;
        assert_eq!(both.len(), 2);
        warm(root, &app, 2).await;

        let entries = root.join(DAYLIO_RECORDS_DIR);
        let path = fs::read_dir(&entries)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let record = fs::read(&path).unwrap();
        // Replaced the way the importer replaces a file.
        fs::remove_file(&path).unwrap();
        fs::write(&path, "{").unwrap();
        let list = ask(&app, "/app/items/api/list?kind=notes").await;
        assert_eq!(list["degraded"], true);
        assert_eq!(list["counts"]["notes"], 2);
        assert!(notes_by_import(&app).await.is_empty());

        // Repaired in place, which leaves the folder's own time alone.
        fs::write(&path, record).unwrap();
        let list = ask(&app, "/app/items/api/list?kind=notes").await;
        assert_eq!(list["degraded"], false);
        assert_eq!(notes_by_import(&app).await, both);

        // With no record left to read, the one import that lists the recording
        // could still be the wrong one.
        let alone = tempfile::tempdir().unwrap();
        let root = alone.path();
        let row = "2026-12-01,December 1,Tuesday,11:00,good,,Garden,Picked herbs.";
        import_daylio(root, GARDEN_IMPORT, "UTC", row, vec![]);
        for entry in fs::read_dir(root.join(DAYLIO_RECORDS_DIR)).unwrap() {
            fs::write(entry.unwrap().path(), "{").unwrap();
        }
        let app = daylio_items(root);
        let list = ask(&app, "/app/items/api/list?kind=notes").await;
        assert_eq!(list["degraded"], true);
        assert_eq!(list["counts"]["notes"], 1);
        assert!(notes_by_import(&app).await.is_empty());
    }

    #[tokio::test]
    async fn a_folder_record_of_any_size_a_folder_writes_is_read_and_a_damaged_one_keeps_its_files()
    {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let seg = root.join("chronicle/20261201/folder_aabbccddeeff/140000_300");
        fs::create_dir_all(seg.join("talents")).unwrap();
        fs::write(seg.join("photo_aabbccddeeff.jpg"), b"\xff\xd8\xff\xe0a").unwrap();
        let event = |n: usize, path: String, landed: Option<&str>| {
            json!({
                "key": format!("e{n}"), "event": "added", "path": path,
                "at": "2026-12-01T14:01:00Z", "at_ms": 1, "offset_ms": 60000,
                "size": 900, "kind": "photos", "landed_file": landed,
            })
        };
        let mut events: Vec<_> = (0..16_000)
            .map(|n| event(n, format!("pictures/of/the/bridge/number-{n}.jpg"), None))
            .collect();
        events.push(event(
            16_000,
            "bridge.jpg".into(),
            Some("photo_aabbccddeeff.jpg"),
        ));
        let record = json!({
            "v": 1, "folder_id": "cedar-1", "folder_name": "Cedar Creek", "events": events,
        })
        .to_string();
        assert!(record.len() > 2 * 1024 * 1024);
        let path = seg.join("talents").join(FOLDER_ACTIVITY_FILE);
        fs::write(&path, &record).unwrap();
        let now = "2026-12-02T12:00:00Z".parse().unwrap();
        let list = || get_json(root, "/app/items/api/list?kind=photos", None, Some(now));

        let (_, body) = list().await;
        assert_eq!(body["degraded"], false, "{body}");
        assert_eq!(body["degraded_days"], json!([]));
        assert_eq!(body["items"][0]["filename"], "bridge.jpg");
        assert_eq!(body["items"][0]["source_label"], "Cedar Creek");

        fs::write(&path, &record[..record.len() / 2]).unwrap();
        let (_, body) = list().await;
        assert_eq!(body["degraded_days"], json!(["20261201"]));
        assert_eq!(body["counts"]["photos"], 1, "{body}");
        assert_eq!(body["items"][0]["source_kind"], "folder");
    }

    #[tokio::test]
    async fn a_list_of_some_days_counts_only_those_days() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for day in ["20261128", "20261129", "20261130", "20261201"] {
            let seg = root.join(format!("chronicle/{day}/mic/100000_300"));
            fs::create_dir_all(&seg).unwrap();
            fs::write(
                seg.join("audio.jsonl"),
                "{\"title\":\"Talk\"}\n{\"speaker\":\"You\",\"start\":0,\"text\":\"Hello.\"}\n",
            )
            .unwrap();
        }
        let now = "2026-12-02T12:00:00Z".parse().unwrap();
        let ask = |query: &str| {
            let uri = format!("/app/items/api/list?{query}");
            async move { get_json(root, &uri, None, Some(now)).await }
        };
        for (query, days) in [
            ("", vec!["20261201", "20261130", "20261129", "20261128"]),
            (
                "day_from=20261129&day_to=20261130",
                vec!["20261130", "20261129"],
            ),
            ("day_from=20261130&day_to=20261130", vec!["20261130"]),
            ("day_from=20261130", vec!["20261201", "20261130"]),
            ("day_to=20261128&q=talk", vec!["20261128"]),
            ("day_from=20261202", vec![]),
        ] {
            let (status, body) = ask(&format!("kind=transcripts&{query}")).await;
            assert_eq!(status, StatusCode::OK);
            let rows = body["items"].as_array().unwrap();
            let shown: Vec<_> = rows
                .iter()
                .map(|row| row["day"].as_str().unwrap())
                .collect();
            assert_eq!(shown, days, "{query}");
            assert_eq!(body["counts"]["transcripts"], days.len(), "{query}");
            // The counts alone, as the page asks for them.
            let (_, body) = ask(&format!("limit=0&{query}")).await;
            assert_eq!(body["total_all"], days.len(), "{query}");
        }
        for query in [
            "day_from=20261130&day_to=20261129",
            "day_from=20260231",
            "day_to=2026-12-01",
        ] {
            assert_eq!(ask(query).await.0, StatusCode::BAD_REQUEST, "{query}");
        }
    }

    #[test]
    fn a_large_import_keeps_every_segment_linked_to_it() {
        let tmp = tempfile::tempdir().unwrap();
        let import = tmp.path().join("imports/20261201_120000");
        fs::create_dir_all(&import).unwrap();
        fs::write(
            import.join("import.json"),
            r#"{"source_type":"facebook","original_filename":"facebook.zip"}"#,
        )
        .unwrap();
        let words = "w".repeat(400);
        let key = |n: usize| format!("{:06}_300", n);
        let rows: String = (0..8_000)
            .map(|n| {
                json!({"social_text": words, "segments": [{"day": "20170714",
                    "stream": "import.facebook", "key": key(n)}]})
                .to_string()
                    + "\n"
            })
            .collect();
        assert!(rows.len() > 2 * 1024 * 1024);
        fs::write(import.join("content_manifest.jsonl"), rows).unwrap();
        let files: Vec<_> = (0..8_000)
            .map(|n| {
                format!(
                    "chronicle/20170714/import.facebook/{}/social_transcript.md",
                    key(n)
                )
            })
            .collect();
        let manifest = json!({"source_type": "facebook", "files_created": files}).to_string();
        assert!(manifest.len() > 512 * 1024);
        fs::write(import.join("manifest.json"), &manifest).unwrap();
        fs::write(import.join("imported.json"), &manifest).unwrap();

        let context =
            ScanContext::load(tmp.path(), true, crate::window_catalog::ENGLISH, "20261202");
        assert!(!context.degraded);
        assert!(context.import_by_segment.len() >= 8_000);

        // A changed file is read again.
        fs::write(import.join("imported.json"), "{}").unwrap();
        fs::write(import.join("manifest.json"), "{}").unwrap();
        fs::write(
            import.join("content_manifest.jsonl"),
            r#"{"segments":[{"day":"20170714","stream":"import.facebook","key":"000001_300"}]}"#,
        )
        .unwrap();
        let context =
            ScanContext::load(tmp.path(), true, crate::window_catalog::ENGLISH, "20261202");
        assert_eq!(context.import_by_segment.len(), 1);
    }

    #[tokio::test]
    async fn imported_text_keeps_its_clock_and_opens_with_the_words_from_the_list() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now = Some("2026-12-02T12:00:00Z".parse().unwrap());
        let dir = root.join("chronicle/20261201/import.text/000100_300");
        fs::create_dir_all(&dir).unwrap();
        let original = concat!(
            "{\"imported\":{\"id\":\"20261201_120000\"},\"raw\":\"notes.txt\"}\n",
            "{\"start\":\"00:01:00\",\"text\":\"Open the kiln.\"}\n",
            "{\"start\":\"00:01:35\",\"text\":\"It has cooled.\"}\n"
        );
        let audio = dir.join("imported_audio.jsonl");
        fs::write(&audio, original).unwrap();
        let list = "/app/items/api/list?kind=transcripts";
        let (status, rows) = get_json(root, list, None, now).await;
        assert_eq!(status, StatusCode::OK);
        let row = &rows["items"][0];
        assert_eq!(row["title"], "Open the kiln.");
        assert_eq!(row["snippet"], "It has cooled.");
        assert_eq!(row["source_kind"], "import");
        let item = format!(
            "/app/items/api/item?id={}",
            percent_encode_query_value(row["id"].as_str().unwrap())
        );
        let (status, detail) = get_json(root, &item, None, now).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(detail["title"], row["title"]);
        assert_eq!(detail["turns"][0]["clock"], "00:01:00");
        assert_eq!(detail["turns"][1]["clock"], "00:01:35");
        assert_eq!(fs::read_to_string(&audio).unwrap(), original);

        let receipt = root.join("imports/20261201_120000");
        fs::create_dir_all(&receipt).unwrap();
        fs::write(
            receipt.join("import.json"),
            r#"{"source_type":"text","original_filename":"notes.txt"}"#,
        )
        .unwrap();
        fs::write(
            receipt.join("content_manifest.jsonl"),
            r#"{"segments":[{"day":"20261201","stream":"import.text","key":"000100_300"}]}"#,
        )
        .unwrap();
        let (_, rows) = get_json(root, list, None, now).await;
        assert_eq!(rows["items"][0]["title"], "notes.txt");

        fs::write(&audio, original.replace("00:01:00", "00:00:00")).unwrap();
        let (_, detail) = get_json(root, &item, None, now).await;
        assert_eq!(detail["turns"][1]["clock"], "00:02:35");

        fs::write(dir.join("conversation_transcript.jsonl"), original).unwrap();
        let (_, detail) = get_json(root, &item, None, now).await;
        assert_eq!(detail["turns"][0]["clock"], "00:02:00");
    }

    #[tokio::test]
    async fn default_stream_granola_multistream_import_and_email_preview_work() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now: jiff::Timestamp = "2026-12-02T12:00:00Z".parse().unwrap();

        // 1. Direct-layout (_default) audio segment.
        let direct = root.join("chronicle/20261201/090000_300");
        fs::create_dir_all(&direct).unwrap();
        fs::write(
            direct.join("audio.jsonl"),
            "{\"title\":\"Morning walk\"}\n{\"speaker\":\"You\",\"time\":\"00:01\",\"text\":\"Testing direct stream.\"}\n",
        )
        .unwrap();
        fs::write(direct.join("audio.m4a"), b"fake-audio").unwrap();

        // 2. Granola meeting under import.granola.<id>.
        let granola = root.join("chronicle/20261201/import.granola.abc123/100000_300");
        fs::create_dir_all(&granola).unwrap();
        fs::write(
            granola.join("conversation_transcript.jsonl"),
            "{\"title\":\"Design sync\"}\n{\"speaker\":\"Sam\",\"time\":\"00:00\",\"text\":\"Let us ship.\"}\n",
        )
        .unwrap();

        // 3. Multi-stream Apple Journal import (note + image + tombstoned audio).
        let imp_dir = root.join("imports/20261201_120000");
        fs::create_dir_all(&imp_dir).unwrap();
        fs::write(
            imp_dir.join("import.json"),
            r#"{"source_type":"apple_journal","original_filename":"AppleJournalEntries.zip"}"#,
        )
        .unwrap();
        fs::write(
            imp_dir.join("content_manifest.jsonl"),
            concat!(
                "{\"segments\":[{\"day\":\"20261201\",\"stream\":\"import.apple_journal\",\"key\":\"110000_300\"}]}\n",
                "{\"segments\":[{\"day\":\"20261201\",\"stream\":\"import.image\",\"key\":\"110000_300\"}]}\n",
                "{\"segments\":[{\"day\":\"20261201\",\"stream\":\"import.audio\",\"key\":\"110000_300\"}]}\n"
            ),
        )
        .unwrap();
        let aj_note = root.join("chronicle/20261201/import.apple_journal/110000_300");
        fs::create_dir_all(&aj_note).unwrap();
        fs::write(
            aj_note.join(NOTE_TRANSCRIPT_FILE),
            "# Journal Entry\n\nGood day.\n",
        )
        .unwrap();
        let aj_img = root.join("chronicle/20261201/import.image/110000_300");
        fs::create_dir_all(&aj_img).unwrap();
        fs::write(aj_img.join("original.jpg"), b"\xff\xd8\xff\xe0pic").unwrap();
        fs::write(
            aj_img.join("image_transcript.md"),
            "# Lake\n\nCalm water.\n",
        )
        .unwrap();
        let aj_aud = root.join("chronicle/20261201/import.audio/110000_300");
        fs::create_dir_all(&aj_aud).unwrap();
        fs::write(aj_aud.join("tombstone.json"), r#"{"reason":"deleted"}"#).unwrap();

        // 4. import.email published image attachment with preview.jpg.
        let email_seg = root.join("chronicle/20261201/import.email/120000_300");
        let email_item_id = "a".repeat(64);
        let email_item_dir = email_seg.join("items").join(&email_item_id);
        fs::create_dir_all(&email_item_dir).unwrap();
        fs::write(
            email_seg.join("conversation_transcript.jsonl"),
            "{}\n{\"speaker\":\"Pat\",\"text\":\"See attached.\"}\n",
        )
        .unwrap();
        fs::write(
            email_item_dir.join("image_transcript.md"),
            "# Receipt photo\n\nCoffee shop.\n",
        )
        .unwrap();
        fs::write(email_item_dir.join("preview.jpg"), b"\xff\xd8\xff\xe0prev").unwrap();

        // 5. A chat with a picture sent in it.
        let chat = root
            .join("chronicle/20261201/import.facebook_messenger.0123456789ab")
            .join("130000_300");
        let chat_item = chat.join("items").join(&email_item_id);
        fs::create_dir_all(&chat_item).unwrap();
        fs::write(
            chat.join("conversation_transcript.jsonl"),
            "{\"title\":\"Sam\"}\n{\"speaker\":\"Sam\",\"text\":\"Look at this.\"}\n",
        )
        .unwrap();
        fs::write(chat_item.join("image_transcript.md"), "# Sam\n\nA kite.\n").unwrap();
        fs::write(chat_item.join("preview.jpg"), b"\xff\xd8\xff\xe0prev").unwrap();

        // A Telegram chat is a conversation even without a picture.
        let telegram = root.join("chronicle/20261201/import.telegram.0123456789ab/140000_300");
        fs::create_dir_all(&telegram).unwrap();
        fs::copy(
            chat.join("conversation_transcript.jsonl"),
            telegram.join("conversation_transcript.jsonl"),
        )
        .unwrap();
        // Check transcripts include _default audio, the Granola meeting and all three chats.
        let words = root.join("chronicle/20261201/import.whatsapp.0123456789ab/140000_300");
        fs::create_dir_all(&words).unwrap();
        fs::write(
            words.join("conversation_transcript.jsonl"),
            "{}\n{\"speaker\":\"Kay\",\"text\":\"Lunch\"}\n",
        )
        .unwrap();

        // The text-only chat has its own item too.
        let (st, tr_body) = get_json(
            root,
            "/app/items/api/list?kind=transcripts",
            None,
            Some(now),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let trs = tr_body["items"].as_array().unwrap();
        assert_eq!(trs.len(), 5);
        assert!(trs.iter().any(|r| r["source_label"] == "Telegram"));
        assert!(trs.iter().any(|r| r["source_label"] == "WhatsApp"));
        assert!(trs.iter().any(|r| r["source_label"] == "Messenger"));
        let direct_row = trs.iter().find(|r| r["stream"] == DEFAULT_STREAM).unwrap();
        assert_eq!(
            direct_row["audio_url"],
            "/app/transcripts/api/serve_file/20261201/090000_300/audio.m4a"
        );
        assert_eq!(
            direct_row["day_href"],
            "/app/memories/20261201?stream=_default#090000_300/audio"
        );
        assert!(trs.iter().any(|r| r["source_label"] == "Granola"));

        // Check multi-stream import scope spans note + image and skips tombstoned audio.
        let (st, imp_body) = get_json(
            root,
            "/app/items/api/list?scope=import:20261201_120000",
            None,
            Some(now),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(imp_body["counts"]["notes"], 1);
        assert_eq!(imp_body["counts"]["photos"], 1);
        assert_eq!(imp_body["counts"]["transcripts"], 0);
        assert_eq!(imp_body["total_all"], 2);

        // Check email attachment uses typed preview route and ?item=<id> deep-link.
        let (st, photos_body) =
            get_json(root, "/app/items/api/list?kind=photos", None, Some(now)).await;
        assert_eq!(st, StatusCode::OK);
        assert!(
            photos_body["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["source_label"] == "Messenger"),
            "{photos_body}"
        );
        let email_photo = photos_body["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["stream"] == "import.email")
            .unwrap();
        assert_eq!(
            email_photo["media_url"],
            format!(
                "/app/transcripts/api/segment/20261201/import.email/120000_300/items/{email_item_id}/preview"
            )
        );
        assert_eq!(
            email_photo["day_href"],
            format!(
                "/app/memories/20261201?stream=import.email&item={email_item_id}#120000_300/transcript"
            )
        );
    }

    #[tokio::test]
    async fn access_validation_partial_failure_and_truncation_behave_honestly() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now: jiff::Timestamp = "2026-12-02T12:00:00Z".parse().unwrap();

        // PairingPeer refused 403 owner_required on both APIs.
        let peer = AccessBasis::PairingPeer {
            carrier: solstone_core_convey_http::identity::Carrier::Direct,
        };
        let (st, body) = get_json(root, "/app/items/api/list", Some(peer.clone()), Some(now)).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "owner_required");

        let (st, body) = get_json(
            root,
            "/app/items/api/item?id=20261201%7C_default%7C090000_300%7Cdoc%3A0",
            Some(peer),
            Some(now),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "owner_required");

        // Malformed query params return 400.
        let (st, body) = get_json(
            root,
            "/app/items/api/list?scope=folder:../bad",
            None,
            Some(now),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "invalid_scope");

        let (st, body) = get_json(root, "/app/items/api/list?kind=bogus", None, Some(now)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "invalid_kind");

        let (st, body) = get_json(root, "/app/items/api/item?id=bad", None, Some(now)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "invalid_item");

        // Well-formed missing folder scope degrades gracefully with scope.missing = true.
        let (st, body) = get_json(
            root,
            "/app/items/api/list?scope=folder:gone-1",
            None,
            Some(now),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["scope"]["missing"], true);
        assert_eq!(body["total_all"], 0);

        // Corrupt folder_activity.json sets degraded = true while still returning readable items.
        let corrupt_seg = root.join("chronicle/20261201/folder_aabbccddeeff/100000_300");
        fs::create_dir_all(corrupt_seg.join("talents")).unwrap();
        fs::write(
            corrupt_seg.join("talents/folder_activity.json"),
            "{not-json",
        )
        .unwrap();
        let good_seg = root.join("chronicle/20261201/import.document/110000_300");
        fs::create_dir_all(&good_seg).unwrap();
        let huge = format!("# Big Doc\n\n{}", "a".repeat(MAX_DETAIL_BYTES + 1024));
        fs::write(good_seg.join(DOCUMENT_TRANSCRIPT_FILE), huge).unwrap();

        let (st, body) = get_json(root, "/app/items/api/list", None, Some(now)).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["degraded"], true);
        assert_eq!(body["degraded_days"], json!(["20261201"]));
        assert_eq!(body["total_all"], 1);
        let doc_id = body["items"][0]["id"].as_str().unwrap();

        let (st, detail) = get_json(
            root,
            &format!(
                "/app/items/api/item?id={}",
                percent_encode_query_value(doc_id)
            ),
            None,
            Some(now),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["truncated"], true);

        // limit=0 fast count path works cleanly.
        let (st, count_body) = get_json(root, "/app/items/api/list?limit=0", None, Some(now)).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(count_body["total_all"], 1);
        assert_eq!(count_body["items"], json!([]));
    }

    #[tokio::test]
    async fn attached_retained_original_photos_segment_lists_single_row_without_import_attribution()
    {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now: jiff::Timestamp = "2026-12-07T12:00:00Z".parse().unwrap();

        let seg = root.join("chronicle/20261206/photos/150000_0");
        fs::create_dir_all(&seg).unwrap();
        fs::write(seg.join("original.jpg"), b"\xff\xd8\xff\xe0preview").unwrap();
        fs::write(seg.join("retained_original.png"), b"\x89PNG\r\n\x1a\nfull").unwrap();
        fs::write(
            seg.join("library_photo_original.png"),
            b"\x89PNG\r\n\x1a\nraw",
        )
        .unwrap();
        fs::write(
            seg.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"kept"}"#,
        )
        .unwrap();
        fs::write(
            seg.join("image_meta.json"),
            serde_json::to_vec(&json!({
                "schema": 1,
                "original_filename": "trail.png"
            }))
            .unwrap(),
        )
        .unwrap();

        // Simulate an import record referencing this photos segment (e.g. from attached direct import).
        let imp = root.join("imports/imp-attached");
        fs::create_dir_all(&imp).unwrap();
        fs::write(
            imp.join("import.json"),
            serde_json::to_vec(&json!({
                "import_id": "imp-attached",
                "source_type": "image",
                "status": "completed",
                "filename": "trail.png"
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            imp.join("imported.json"),
            serde_json::to_vec(&json!({
                "segments": [{"day": "20261206", "stream": "photos", "segment": "150000_0"}],
                "all_created_files": []
            }))
            .unwrap(),
        )
        .unwrap();

        let (st, body) = get_json(root, "/app/items/api/list", None, Some(now)).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            body["total_all"], 1,
            "segment with original.jpg + retained_original.png + library_photo_original.png must list strictly 1 photo row"
        );
        let item = &body["items"][0];
        assert_eq!(item["kind"], "photos");
        assert_eq!(item["stream"], "photos");
        assert_ne!(
            item["source_kind"], "import",
            "photos segment must not be attributed to an attached direct import"
        );
    }

    /// A small journal with every row source: a watched folder, live audio
    /// with screenshots and facets, device photos, imports, email and a
    /// transcript with no spoken lines.
    fn seed_mixed_journal(root: &Path) {
        solstone_core_facets::create_facet(root, "work", "Work", "", "#2E6F9E", "", None).unwrap();

        seed_folder_config(
            root,
            "cedar-1",
            "Cedar Creek",
            &["documents", "notes"],
            None,
        );
        solstone_core_segment::bind_named_stream(
            root,
            "20261201",
            "140000_300",
            "laptop_dl",
            "sha256:1111111111111111111111111111111111111111111111111111111111111111",
            &folder_stream_source("cedar-1"),
            &Default::default(),
        )
        .unwrap();
        let folder_seg = root.join("chronicle/20261201/laptop_dl/140000_300");
        fs::create_dir_all(folder_seg.join("talents")).unwrap();
        fs::write(
            folder_seg.join(DOCUMENT_TRANSCRIPT_FILE),
            "# Trail Map\n\n**Type:** Document\n**Pages:** 2\n**Source:** maps/trail.pdf\n\n---\n\nNorth loop.\n\n---\n\n# Notes\n\n**Type:** Document\n**Source:** misc/notes.txt\n\n---\n\nPlain words.\n",
        )
        .unwrap();
        fs::write(
            folder_seg.join(FOLDER_TRANSCRIPT_FILE),
            "{\"title\":\"Standup\"}\n{\"speaker\":\"Ana\",\"text\":\"Folder call.\"}\n",
        )
        .unwrap();
        fs::write(
            folder_seg.join("photo_aabbccddeeff.jpg"),
            b"\xff\xd8\xff\xe0a",
        )
        .unwrap();
        fs::write(folder_seg.join("screenshot_1.png"), b"\x89PNGshot").unwrap();
        fs::write(
            folder_seg.join("talents").join(FOLDER_ACTIVITY_FILE),
            serde_json::json!({
                "v": 1,
                "folder_id": "cedar-1",
                "folder_name": "Cedar Creek",
                "owner_facet": "work",
                "events": [
                    {"key":"e1","event":"added","path":"maps/trail.pdf","at":"2026-12-01T14:01:00Z","at_ms":1,"offset_ms":60000,"size":2048,"kind":"documents"},
                    {"key":"e2","event":"added","path":"pics/bridge.jpg","at":"2026-12-01T14:04:20Z","at_ms":2,"offset_ms":260000,"size":900,"kind":"photos","landed_file":"photo_aabbccddeeff.jpg"}
                ]
            })
            .to_string(),
        )
        .unwrap();

        // Live audio on two streams with the same segment keys, so sort keys tie.
        for stream_dir in ["", "mic/"] {
            for n in 0..9u32 {
                let seg = root.join(format!(
                    "chronicle/20261201/{stream_dir}{:02}0000_300",
                    n + 8
                ));
                fs::create_dir_all(seg.join("talents")).unwrap();
                let transcript = if n == 4 {
                    "{\"title\":\"Silence\"}\n{\"speaker\":\"\",\"text\":\"  \"}\n".to_owned()
                } else {
                    format!(
                        "{{\"title\":\"Talk {n}\"}}\n{{\"speaker\":\"You\",\"start\":{n},\"text\":\"Line {n} here.\"}}\n"
                    )
                };
                fs::write(seg.join("audio.jsonl"), transcript).unwrap();
                if n % 2 == 0 {
                    fs::write(seg.join("audio.m4a"), b"fake-audio").unwrap();
                }
                if n % 3 == 0 {
                    fs::write(seg.join(format!("screenshot_{n}.png")), b"\x89PNGshot").unwrap();
                }
                if n % 4 == 1 {
                    fs::write(seg.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
                }
            }
        }

        // Device photos: one with an image and caption, one caption-only.
        let photos = solstone_core_segment::bind_named_stream(
            root,
            "20261201",
            "160000_300",
            "phone_photos",
            "sha256:2222222222222222222222222222222222222222222222222222222222222222",
            PHOTOS_SOURCE,
            &Default::default(),
        )
        .unwrap();
        let with_image = root
            .join("chronicle/20261201")
            .join(&photos.stream)
            .join("160000_300");
        fs::create_dir_all(&with_image).unwrap();
        fs::write(with_image.join("kept.jpg"), b"\xff\xd8\xff\xe0kept").unwrap();
        fs::write(
            with_image.join("image_transcript.md"),
            "# Porch\n\nWarm light.\n",
        )
        .unwrap();
        let caption_only = root
            .join("chronicle/20261201")
            .join(&photos.stream)
            .join("161000_300");
        fs::create_dir_all(&caption_only).unwrap();
        fs::write(
            caption_only.join("image_transcript.md"),
            "# Lake\n\nStill water.\n",
        )
        .unwrap();

        // Imports: a document, an audio recording and a chat transcript.
        let imp_dir = root.join("imports/20261201_120000");
        fs::create_dir_all(&imp_dir).unwrap();
        fs::write(
            imp_dir.join("import.json"),
            r#"{"source_type":"document","original_filename":"Papers.zip"}"#,
        )
        .unwrap();
        fs::write(
            imp_dir.join("content_manifest.jsonl"),
            concat!(
                "{\"segments\":[{\"day\":\"20261201\",\"stream\":\"import.document\",\"key\":\"120000_300\"}]}\n",
                "{\"segments\":[{\"day\":\"20261201\",\"stream\":\"import.audio\",\"key\":\"120000_300\"}]}\n"
            ),
        )
        .unwrap();
        let imp_doc = root.join("chronicle/20261201/import.document/120000_300");
        fs::create_dir_all(&imp_doc).unwrap();
        fs::write(
            imp_doc.join(DOCUMENT_TRANSCRIPT_FILE),
            "# Lease\n\n**Type:** Document\n**Pages:** 3\n**Source:** lease.pdf\n\n---\n\nTerms.\n",
        )
        .unwrap();
        let imp_audio = root.join("chronicle/20261201/import.audio/120000_300");
        fs::create_dir_all(&imp_audio).unwrap();
        fs::write(
            imp_audio.join("audio.jsonl"),
            "{\"title\":\"Voice memo\"}\n{\"text\":\"Remember the milk.\"}\n",
        )
        .unwrap();
        let chat = root.join("chronicle/20261201/import.chatgpt/121000_300");
        fs::create_dir_all(&chat).unwrap();
        fs::write(
            chat.join("conversation_transcript.jsonl"),
            "{\"title\":\"Recipe chat\"}\n{\"speaker\":\"You\",\"text\":\"Soup ideas?\"}\n",
        )
        .unwrap();
        // Its audio file, not its stream, makes this transcript an audio one.
        fs::write(chat.join("audio.m4a"), b"fake-audio").unwrap();

        // Email with a document and an image attachment.
        let email_seg = root.join("chronicle/20261201/import.email/130000_300");
        for (id, file, body) in [
            ("a", "image_transcript.md", "# Receipt\n\nCoffee.\n"),
            (
                "b",
                DOCUMENT_TRANSCRIPT_FILE,
                "# Invoice\n\n**Type:** Document\n**Source:** invoice.pdf\n\n---\n\nTotal due.\n",
            ),
        ] {
            let dir = email_seg.join("items").join(id.repeat(64));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(file), body).unwrap();
            fs::write(dir.join("preview.jpg"), b"\xff\xd8\xff\xe0prev").unwrap();
        }
    }

    #[test]
    fn key_scan_with_page_rebuild_matches_full_scan_byte_for_byte() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        seed_mixed_journal(root);
        let today = "20261202";

        // Every scanned row keeps its place and key fields; the costly fields wait for the page.
        let ctx = ScanContext::load(root, true, crate::window_catalog::ENGLISH, today);
        let mut facets = FacetBadgeCache::default();
        let mut degraded = ctx.degraded;
        let mut key_rows = 0;
        for day in list_live_days(root, today, &mut degraded) {
            for seg in solstone_core_journal_io::iter_segments(root, PathOrDay::Day(&day)).unwrap()
            {
                let stream = stream_name_of(seg.stream());
                let args = (&day, stream.as_str(), seg.key(), seg.path());
                let full = extract_segment_items(
                    root,
                    &ctx,
                    Some(&mut facets),
                    &mut degraded,
                    args.0,
                    args.1,
                    args.2,
                    args.3,
                    "en",
                    RowDetail::Full,
                );
                let keys = extract_segment_items(
                    root,
                    &ctx,
                    None,
                    &mut degraded,
                    args.0,
                    args.1,
                    args.2,
                    args.3,
                    "en",
                    RowDetail::Keys,
                );
                assert_eq!(full.len(), keys.len(), "{stream}/{}", seg.key());
                for (f, k) in full.iter().zip(&keys) {
                    assert_eq!(
                        (
                            &f.id,
                            f.kind,
                            f.sub,
                            &f.sort_key,
                            f.source_kind,
                            &f.source_id
                        ),
                        (
                            &k.id,
                            k.kind,
                            k.sub,
                            &k.sort_key,
                            k.source_kind,
                            &k.source_id
                        )
                    );
                    assert_eq!(f.source_label, k.source_label);
                    assert!(k.facet.is_none(), "keys rows read no facet files");
                    assert!(k.snippet.is_empty() || k.snippet == f.snippet);
                    key_rows += 1;
                }
            }
        }
        assert!(
            key_rows >= 30,
            "fixture should exercise many rows, got {key_rows}"
        );

        // (scope, kind, sub, q, limit, offset)
        type Call<'a> = (
            ScopeQuery,
            Option<&'static str>,
            Option<&'a str>,
            Option<&'a str>,
            usize,
            usize,
        );
        let mut calls: Vec<Call> = vec![
            (ScopeQuery::All, None, None, None, 200, 0),
            (ScopeQuery::All, None, None, Some("talk"), 200, 0),
            (
                ScopeQuery::Folder("cedar-1".to_owned()),
                None,
                None,
                None,
                200,
                0,
            ),
            (
                ScopeQuery::Folder("gone-folder".to_owned()),
                None,
                None,
                None,
                200,
                0,
            ),
            (
                ScopeQuery::Import("20261201_120000".to_owned()),
                Some("transcripts"),
                None,
                None,
                200,
                0,
            ),
            (
                ScopeQuery::Import("20260101_000000".to_owned()),
                None,
                None,
                None,
                200,
                0,
            ),
        ];
        for kind in KINDS {
            for sub in sub_keys_for(kind) {
                for offset in [0, 3, 7, 40] {
                    calls.push((ScopeQuery::All, Some(kind), Some(sub), None, 3, offset));
                }
            }
        }
        for (scope, kind, sub, q, limit, offset) in calls {
            let build = |detail| {
                serde_json::to_vec(&build_list_response_scanning(
                    root, today, &scope, kind, sub, q, limit, offset, "en", detail,
                ))
                .unwrap()
            };
            let full = build(RowDetail::Full);
            let keys = build(RowDetail::Keys);
            assert!(
                full == keys,
                "scope={scope:?} kind={kind:?} sub={sub:?} q={q:?} offset={offset}\nfull={}\nkeys={}",
                String::from_utf8_lossy(&full),
                String::from_utf8_lossy(&keys)
            );
        }

        // Naming an item answers with the page that holds it, however far down.
        let holding = |kind, id: &str, limit, offset| {
            build_list_response_until(
                root,
                || today.to_owned(),
                &ScopeQuery::All,
                kind,
                None,
                None,
                &DaySpan::default(),
                limit,
                offset,
                Some(id),
                "en",
                RowDetail::Keys,
                None,
                &AtomicBool::new(false),
            )
            .unwrap()
        };
        let ids = |body: &Value| -> Vec<String> {
            let rows = body["items"].as_array().unwrap();
            rows.iter()
                .map(|row| row["id"].as_str().unwrap().to_owned())
                .collect()
        };
        let all = holding(Some("transcripts"), "", 200, 0);
        let order = ids(&all);
        assert!(order.len() > 7, "got {}", order.len());
        assert_eq!(all["offset"], 0);
        let deep = holding(Some("transcripts"), &order[7], 3, 0);
        assert_eq!(deep["offset"], 6);
        assert_eq!(ids(&deep), order[6..order.len().min(9)]);
        // One the page already holds moves nothing, nor does one that is gone.
        assert_eq!(
            ids(&holding(Some("transcripts"), &order[1], 3, 0)),
            order[..3]
        );
        assert_eq!(
            ids(&holding(Some("transcripts"), "gone", 3, 3)),
            order[3..6]
        );
        // With no kind in the address, the item's own kind opens.
        let own = holding(None, &order[7], 3, 0);
        assert_eq!(own["kind"], "transcripts");
        assert!(ids(&own).contains(&order[7]));

        // The page itself is rebuilt in full.
        let body = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
        );
        let rows = body["items"].as_array().unwrap();
        let talk = rows.iter().find(|r| r["title"] == "Talk 1").unwrap();
        assert_eq!(talk["snippet"], "Line 1 here.");
        assert_eq!(talk["facet"]["name"], "work");
        assert!(rows.iter().all(|r| r["title"] != "Silence"));
    }

    /// Replaces a file the way the journal does: whole, by a rename.
    fn replace_file(path: &Path, body: &str) {
        let next = path.with_extension("next");
        fs::write(&next, body).unwrap();
        fs::rename(next, path).unwrap();
    }

    fn search_with(
        root: &Path,
        q: &str,
        kind: &'static str,
        cache: &Mutex<ItemsScanCache>,
    ) -> Value {
        build_list_response_cached(
            root,
            "20261202",
            &ScopeQuery::All,
            Some(kind),
            None,
            Some(q),
            200,
            0,
            "en",
            Some(cache),
        )
    }

    fn search_in_full(root: &Path, q: &str, kind: &'static str) -> Value {
        build_list_response_scanning(
            root,
            "20261202",
            &ScopeQuery::All,
            Some(kind),
            None,
            Some(q),
            200,
            0,
            "en",
            RowDetail::Full,
        )
    }

    #[test]
    fn search_through_kept_words_matches_a_full_read() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        seed_mixed_journal(root);
        let cache = Mutex::new(ItemsScanCache::default());
        // A title, a snippet, a file name, a source, a format, a facet, nothing.
        let mut found = 0;
        for q in [
            "talk 3",
            "line 1",
            "trail.pdf",
            "cedar",
            "markdown",
            "WORK",
            "zebra",
        ] {
            for kind in KINDS {
                let full = search_in_full(root, q, kind);
                found += full["total_matching"].as_u64().unwrap();
                for pass in ["cold", "kept"] {
                    assert_eq!(
                        search_with(root, q, kind, &cache),
                        full,
                        "{pass} {q} {kind}"
                    );
                }
            }
        }
        assert!(found >= 10, "the searches should find rows, found {found}");
        assert!(!cache.lock().unwrap().words.is_empty());
    }

    #[test]
    fn a_dated_search_only_reads_words_in_range_and_can_widen_again() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        seed_mixed_journal(root);
        let seg = root.join("chronicle/20261130/mic/090000_300");
        fs::create_dir_all(&seg).unwrap();
        fs::write(
            seg.join("audio.jsonl"),
            "{\"title\":\"Standup\"}\n{\"speaker\":\"You\",\"text\":\"Pears.\"}\n",
        )
        .unwrap();
        let cache = Mutex::new(ItemsScanCache::default());
        let search = |span: &DaySpan, detail| {
            build_list_response_until(
                root,
                || "20261203".to_owned(),
                &ScopeQuery::All,
                Some("transcripts"),
                None,
                Some("standup"),
                span,
                200,
                0,
                None,
                "en",
                detail,
                Some(&cache),
                &AtomicBool::new(false),
            )
            .unwrap()
        };
        let one = DaySpan {
            from: Some("20261130".into()),
            to: Some("20261130".into()),
        };
        let both = DaySpan::default();
        let checked = |span: &DaySpan| {
            let result = search(span, RowDetail::Keys);
            assert_eq!(result, search(span, RowDetail::Full));
            result["total_matching"].as_u64().unwrap()
        };
        assert_eq!(checked(&one), 1);
        let kept = |day: &str| cache.lock().unwrap().words.get(day).cloned();
        assert!(kept("20261130").is_some());
        assert!(kept("20261201").is_none());
        let all = checked(&both);
        assert!(all > 1);
        let other = kept("20261201").unwrap();
        assert_eq!(checked(&one), 1);
        assert_eq!(checked(&both), all);
        assert!(Arc::ptr_eq(&other, &kept("20261201").unwrap()));

        let old = Arc::downgrade(&kept("20261130").unwrap().scan);
        fs::create_dir_all(seg.join("talents")).unwrap();
        let count = |cache| {
            build_list_response_cached(
                root,
                "20261203",
                &ScopeQuery::All,
                None,
                None,
                None,
                0,
                0,
                "en",
                cache,
            )
        };
        assert_eq!(count(Some(&cache)), count(None));
        assert!(
            old.upgrade().is_none(),
            "a count must drop replaced search data"
        );
        assert!(Arc::ptr_eq(&other, &kept("20261201").unwrap()));
    }

    #[test]
    fn a_search_reads_again_only_what_changed() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        seed_mixed_journal(root);
        let cache = Mutex::new(ItemsScanCache::default());
        let total = |q: &str, kind| {
            let kept = search_with(root, q, kind, &cache);
            assert_eq!(kept, search_in_full(root, q, kind), "{q}");
            kept["total_matching"].as_u64().unwrap()
        };
        let words = |day: &str| cache.lock().unwrap().words.get(day).cloned();
        let seg = root.join("chronicle/20261201/mic/090000_300");
        fs::create_dir_all(seg.join("talents")).unwrap();
        fs::write(seg.join("talents/facets.json"), "[]").unwrap();
        // Long enough ago that any write below moves these on every clock.
        let earlier = filetime::FileTime::from_unix_time(1_764_590_400, 0);
        for dir in [seg.join("talents"), seg.clone()] {
            filetime::set_file_mtime(&dir, earlier).unwrap();
        }
        assert_eq!(total("orchard", "transcripts"), 0);
        let before = words("20261201").expect("a day that is over is kept");

        // A new segment moves its stream's record on, and a sync its folder's.
        for (record, field) in [
            ("streams/laptop_dl.json", "last_segment"),
            ("config/folders/dir_cedar-1/folder.json", "last_synced_at"),
        ] {
            let path = root.join(record);
            let mut body: Value =
                serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            body[field] = json!("150000_300");
            replace_file(&path, &body.to_string());
        }
        assert_eq!(total("orchard", "transcripts"), 0);
        assert!(Arc::ptr_eq(&before, &words("20261201").unwrap()));

        // A transcript put right.
        replace_file(
            &seg.join("audio.jsonl"),
            "{\"title\":\"Orchard\"}\n{\"speaker\":\"You\",\"text\":\"Pears.\"}\n",
        );
        assert_eq!(total("orchard", "transcripts"), 1);

        // A segment put in another facet, inside the segment's own folder.
        solstone_core_facets::create_facet(root, "grove", "Grove", "", "#2E6F9E", "", None)
            .unwrap();
        assert_eq!(total("grove", "transcripts"), 0);
        replace_file(&seg.join("talents/facets.json"), r#"[{"facet":"grove"}]"#);
        assert_eq!(total("grove", "transcripts"), 1);

        // A facet's own name.
        let path = root.join("facets/grove/facet.json");
        let mut facet: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        facet["title"] = json!("Hazel copse");
        replace_file(&path, &facet.to_string());
        assert_eq!(total("grove", "transcripts"), 0);
        assert_eq!(total("hazel", "transcripts"), 1);
    }

    /// An attachment read after its message came in lands in a folder inside the
    /// segment, and leaves the segment's own time alone.
    #[test]
    fn an_attachment_added_to_an_old_message_is_listed_and_found() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let earlier = filetime::FileTime::from_unix_time(1_764_590_400, 0);
        let day = root.join("chronicle/20261201/import.email");
        let message = |key: &str| {
            let seg = day.join(key);
            fs::create_dir_all(seg.join("items")).unwrap();
            fs::write(
                seg.join("conversation_transcript.jsonl"),
                "{}\n{\"speaker\":\"Pat\",\"text\":\"See attached.\"}\n",
            )
            .unwrap();
            seg
        };
        let attach = |seg: &Path, id: char, title: &str| {
            let item = seg.join("items").join(id.to_string().repeat(64));
            fs::create_dir_all(&item).unwrap();
            fs::write(
                item.join("image_transcript.md"),
                format!("# {title}\n\nA picture.\n"),
            )
            .unwrap();
        };
        let (first, bare) = (message("120000_300"), message("130000_300"));
        attach(&first, 'b', "Harbour");
        // The original is kept, and has not been read yet.
        let kept_original = bare.join("items").join("c".repeat(64));
        fs::create_dir_all(&kept_original).unwrap();
        fs::write(kept_original.join("original.png"), "a picture").unwrap();
        for seg in [&first, &bare] {
            filetime::set_file_mtime(seg.join("items"), earlier).unwrap();
            filetime::set_file_mtime(seg, earlier).unwrap();
        }
        filetime::set_file_mtime(&kept_original, earlier).unwrap();

        let cache = Mutex::new(ItemsScanCache::default());
        let agree = |q: &str| {
            let kept = search_with(root, q, "photos", &cache);
            assert_eq!(kept, search_in_full(root, q, "photos"), "{q}");
            kept["total_matching"].as_u64().unwrap()
        };
        let listed = || {
            let list = |detail, cache| {
                build_list_response_until(
                    root,
                    || "20261202".to_owned(),
                    &ScopeQuery::All,
                    Some("photos"),
                    None,
                    None,
                    &DaySpan::default(),
                    200,
                    0,
                    None,
                    "en",
                    detail,
                    cache,
                    &AtomicBool::new(false),
                )
                .unwrap()
            };
            let kept = list(RowDetail::Keys, Some(&cache));
            assert_eq!(kept, list(RowDetail::Full, None));
            kept["total_matching"].as_u64().unwrap()
        };
        assert_eq!((agree("harbour"), agree("lantern"), listed()), (1, 0, 1));

        // One that sorts before the attachment already there, then the one whose
        // folder was there all along.
        attach(&first, 'a', "Lantern");
        filetime::set_file_mtime(&first, earlier).unwrap();
        assert_eq!((agree("harbour"), agree("lantern"), listed()), (1, 1, 2));
        attach(&bare, 'c', "Lantern two");
        filetime::set_file_mtime(&bare, earlier).unwrap();
        assert_eq!((agree("harbour"), agree("lantern"), listed()), (1, 2, 3));
    }

    #[test]
    fn a_stopped_search_ends_and_leaves_what_was_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        seed_mixed_journal(root);
        let cache = Mutex::new(ItemsScanCache::default());
        search_with(root, "talk", "transcripts", &cache);
        let kept = cache.lock().unwrap().words.len();
        assert!(kept > 0);
        let stopped = build_list_response_until(
            root,
            || panic!("a canceled request must skip the inventory"),
            &ScopeQuery::All,
            None,
            None,
            Some("talk"),
            &DaySpan::default(),
            200,
            0,
            None,
            "en",
            RowDetail::Keys,
            Some(&cache),
            &AtomicBool::new(true),
        );
        assert!(stopped.is_none());
        assert_eq!(cache.lock().unwrap().words.len(), kept);
    }

    #[tokio::test]
    async fn a_search_nobody_waits_for_is_not_carried_out() {
        let tmp = tempfile::tempdir().unwrap();
        seed_mixed_journal(tmp.path());
        let router = router_with_clock(
            tmp.path().to_owned(),
            Some("2026-12-02T12:00:00Z".parse().unwrap()),
        );
        for (gone, status) in [(false, StatusCode::OK), (true, StatusCode::NO_CONTENT)] {
            let request = Request::get("/app/items/api/list?kind=transcripts&q=talk")
                .extension(AccessBasis::Localhost)
                .extension(ClientGone(Arc::new(AtomicBool::new(gone))))
                .body(Body::empty())
                .unwrap();
            let response = router.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), status, "gone: {gone}");
        }
    }

    #[test]
    fn list_scan_cache_matches_uncached_and_invalidates_on_tombstone() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let past_seg = root.join("chronicle/20261201/import.audio/120000_300");
        fs::create_dir_all(&past_seg).unwrap();
        fs::write(
            past_seg.join("audio.jsonl"),
            "{\"title\":\"Voice memo\"}\n{\"text\":\"hello cached world\"}\n",
        )
        .unwrap();
        let today = "20261211";
        let cache = Mutex::new(ItemsScanCache::default());

        let first = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        let second = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        let uncached = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
        );
        assert_eq!(first, second);
        assert_eq!(second, uncached);
        assert_eq!(second["counts"]["transcripts"], 1);
        assert!(cache.lock().unwrap().days.contains_key("20261201"));

        // Writing a tombstone inside the past day's segment invalidates that day immediately.
        fs::write(past_seg.join("tombstone.json"), "{}").unwrap();
        let after_delete = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(after_delete["counts"]["transcripts"], 0);
        assert!(after_delete["items"].as_array().unwrap().is_empty());
    }

    #[test]
    fn synthetic_library_photo_preamble_is_cleaned_for_title_and_caption() {
        let raw = "# library_photo\n\n**Type:** Image\n**Format:** JPEG\n**Dimensions:** 512×384\n**Date:** 2026-12-13\n\n---\n\n> [image description — model-derived]\n>\n> A sunny desk with a notebook and coffee mug.\n";
        let cleaned = clean_photo_caption_markdown(raw);
        assert!(!cleaned.contains("library_photo"));
        assert!(!cleaned.contains("**Type:**"));
        assert!(!cleaned.contains("[image description"));
        assert_eq!(cleaned, "A sunny desk with a notebook and coffee mug.");
        let title = photo_title_from_caption(raw).expect("derived title");
        assert!(!title.contains("library_photo"));
        assert!(title.starts_with("A sunny desk"));
    }

    #[test]
    fn the_words_in_a_photo_are_told_apart_from_its_description() {
        let raw = "# library_photo\n\n**Type:** Image\n\n---\n\n> [image description \u{2014} model-derived]\n>\n> A trail sign by a creek.\n\n> [visible text \u{2014} model-derived]\n>\n> CEDAR CREEK\n> 2 miles\n";
        assert_eq!(
            split_photo_caption(raw),
            (
                "A trail sign by a creek.".to_owned(),
                Some("CEDAR CREEK\n2 miles".to_owned())
            )
        );
        let snippet = extract_snippet(raw);
        assert!(snippet.contains("CEDAR CREEK"), "{snippet}");
        assert!(!snippet.contains("model-derived"), "{snippet}");

        // With no description, the words stand alone.
        let words_only = "> [visible text \u{2014} model-derived]\n> EXIT 12\n";
        assert_eq!(
            split_photo_caption(words_only),
            (String::new(), Some("EXIT 12".to_owned()))
        );
        // One with no words has none.
        let (written, words) = split_photo_caption("# Porch\n\nWarm light.\n");
        assert!(written.contains("Warm light."));
        assert_eq!(words, None);
    }

    #[tokio::test]
    async fn an_opened_photo_says_when_it_is_the_small_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now: jiff::Timestamp = "2026-12-07T12:00:00Z".parse().unwrap();
        for (key, original) in [("150000_0", false), ("160000_0", true)] {
            let seg = root.join("chronicle/20261206/photos").join(key);
            fs::create_dir_all(&seg).unwrap();
            fs::write(seg.join("original.jpg"), b"\xff\xd8\xff\xe0preview").unwrap();
            fs::write(
                seg.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
                br#"{"status":"kept"}"#,
            )
            .unwrap();
            if original {
                fs::write(seg.join("retained_original.png"), b"\x89PNG\r\n\x1a\nfull").unwrap();
            }
        }
        // A picture the owner brought in is the picture itself.
        let brought_in = root.join("chronicle/20261206/import.image/170000_0");
        fs::create_dir_all(&brought_in).unwrap();
        fs::write(brought_in.join("original.jpg"), b"\xff\xd8\xff\xe0whole").unwrap();

        let (_, list) = get_json(root, "/app/items/api/list?kind=photos", None, Some(now)).await;
        let mut said = BTreeMap::new();
        for item in list["items"].as_array().unwrap() {
            let id = percent_encode_query_value(item["id"].as_str().unwrap());
            let (st, detail) = get_json(
                root,
                &format!("/app/items/api/item?id={id}"),
                None,
                Some(now),
            )
            .await;
            assert_eq!(st, StatusCode::OK, "{detail}");
            said.insert(
                item["segment"].as_str().unwrap().to_owned(),
                detail["small_copy"].as_bool().unwrap(),
            );
        }
        assert_eq!(
            said,
            BTreeMap::from([
                ("150000_0".to_owned(), true),
                ("160000_0".to_owned(), false),
                ("170000_0".to_owned(), false),
            ])
        );
    }

    #[test]
    fn a_screenshot_goes_by_its_description_and_is_found_by_its_words() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let seg = root.join("chronicle/20261215/screenshots/120400_300");
        fs::create_dir_all(seg.join("talents")).unwrap();
        fs::write(seg.join("screenshot_screen.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        fs::write(
            seg.join("screenshot_screen.jsonl"),
            concat!(
                "{\"raw\":\"screenshot_screen.png\"}\n",
                "{\"frame_id\":1,\"analysis\":{\"visual_description\":\"A map with a walking route along the river.\"}}\n",
            ),
        )
        .unwrap();
        // The first phrase is further down than a list row's text reaches.
        fs::write(
            seg.join("talents/screen_text.md"),
            format!(
                "## 0:00 \u{2014} maps\n{}- Juniper Street\n",
                "- 14 min\n".repeat(40)
            ),
        )
        .unwrap();
        let list = |search: Option<&str>| {
            build_list_response(
                root,
                "20261215",
                &ScopeQuery::All,
                Some("screenshots"),
                None,
                search,
                50,
                0,
                "en",
            )
        };
        assert_eq!(
            list(None)["items"][0]["title"],
            "A map with a walking route along the river."
        );
        for words in ["walking route", "juniper"] {
            assert_eq!(list(Some(words))["total_matching"], 1, "{words}");
        }
    }

    #[test]
    fn an_address_with_no_kind_opens_on_the_newest_thing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let doc = root.join("chronicle/20261214/import.document/120000_300");
        fs::create_dir_all(&doc).unwrap();
        fs::write(
            doc.join(DOCUMENT_TRANSCRIPT_FILE),
            "# Lease\n\n**Type:** Document\n**Source:** lease.pdf\n\n---\n\nTerms.\n",
        )
        .unwrap();
        let opens_on = |search: Option<&str>| {
            build_list_response(
                root,
                "20261215",
                &ScopeQuery::All,
                None,
                None,
                search,
                50,
                0,
                "en",
            )["kind"]
                .clone()
        };
        assert_eq!(opens_on(None), "documents");
        let photo = root.join("chronicle/20261215/import.image/083000_0");
        fs::create_dir_all(&photo).unwrap();
        fs::write(photo.join("original.jpg"), b"\xff\xd8\xff\xe0whole").unwrap();
        assert_eq!(opens_on(None), "photos");
        // A search opens where its newest match is.
        assert_eq!(opens_on(Some("lease")), "documents");
    }

    #[test]
    fn screenshot_titles_start_below_the_status_bar() {
        let title = |lines: &[&str], locale: &str| {
            let text: String = lines.iter().map(|line| format!("- {line}\n")).collect();
            first_phrase_on_screen(&format!("## 0:00 — other\n{text}"), locale)
        };
        for bar in [
            &["6:14 Sun Dec 20 Mapleapp"][..],
            &["Testpilot 3:51 Sun Dec 20 Mapleapp"],
            &["Mailbox 9:11 Sat Dec 5 Browser"],
            &["9:18"],
            &["1:111", "l 5Gº75"],
            &["Fernwood LTE 9:41 AM 80%"],
            &["9:18", "5G 64", "◀ Mailbox"],
            &["9:18", "Sunday, December 20"],
            &["10:41 Tue Dec 15 Mapleapp", "ll 5Gº51"],
            &["9:18", ".ll 5G", "64"],
            &["•oo•o Fernwood", "7:45 AM", "1 75%"],
            &["-114 Fernwood LTE", "12:43 PM", "1X44%"],
            &["-114 Fernwood", "12:43 PM", "44"],
        ] {
            let with_words = [bar, &["Juniper Street", "Open until late"]].concat();
            assert_eq!(
                title(&with_words, "en-US").as_deref(),
                Some("Juniper Street"),
                "{bar:?}"
            );
            assert_eq!(title(bar, "en-US"), None, "{bar:?}");
        }
        // A number that isn't how strong the signal is belongs to the words.
        assert_eq!(
            title(&["Conference room 4", "9:30 AM", "Juniper Street"], "en-US").as_deref(),
            Some("Conference room 4")
        );
        assert_eq!(
            title(&["10:02 So. 20. Dez. Ahornapp", "Wacholderweg"], "de").as_deref(),
            Some("Wacholderweg")
        );
    }

    #[test]
    fn screenshot_titles_keep_words_that_come_with_a_time() {
        for line in [
            "9:00 Team standup",
            "7:30 AM Swim practice",
            "Mon 14 10:00 Dentist",
            "Sun Dec 20 10:00 Choir",
            "11:37 Thu, Dec 17 - it's ready",
            "8:15 Fri Dec 18 the river path floods after heavy rain",
            "World Clock",
        ] {
            let caption = format!("## 0:00 — other\n- {line}\n- Second line\n");
            assert_eq!(
                first_phrase_on_screen(&caption, "en-US").as_deref(),
                Some(line)
            );
            // One status bar is all there is: the line under it is the screen's.
            let caption = format!("## 0:00 — other\n- 9:41\n- {line}\n");
            assert_eq!(
                first_phrase_on_screen(&caption, "en-US").as_deref(),
                Some(line)
            );
        }
    }

    #[test]
    fn list_rows_decode_literal_titles_once() {
        for (saved, shown) in [("Q&amp;A", "Q&A"), ("&amp;amp;", "&amp;")] {
            assert_eq!(photo_title_from_caption(saved).as_deref(), Some(shown));
            assert_eq!(screen_words(saved).as_deref(), Some(shown));
        }
    }

    #[test]
    fn list_rows_keep_a_distinct_screen_phrase_only_once() {
        for words in [
            "Questions    about the spring picnic",
            "Questions about the spring picnic and directions to the park near the old library",
            "Questions for the Q&amp;A session",
        ] {
            let row = screenshot_snippet(&format!("## 0:00 — other\n- {words}"), "en-US");
            assert_eq!(row.matches("Questions").count(), 1, "{row}");
        }
        let text = format!(
            "## 0:00 — other\n{}- Open until late",
            "- Wifi\n".repeat(60)
        );
        let row = screenshot_snippet(&text, "en-US");
        assert!(row.starts_with("Open until late"), "{row}");
        assert!(row.contains("Wifi"));
    }

    #[test]
    fn screenshot_titles_pass_over_short_bits_for_a_phrase() {
        let title = |lines: &[&str]| {
            let text: String = lines.iter().map(|line| format!("- {line}\n")).collect();
            first_phrase_on_screen(&format!("## 0:00 — other\n{text}"), "en-US")
        };
        let bits = [
            "Done",
            "ll",
            "Wi-Fi",
            "May",
            "Sunday",
            "Fernwood",
            "◀ Back",
            "2:15 left",
            "3 × 4 = 12",
            "[\"4.17ft\",\"7.76ft\",\"9.54ft\",\"6.18ft\",\"0.05ft\"]",
        ];
        for bit in bits {
            assert_eq!(
                title(&[bit, "Open until late", "Juniper Street"]).as_deref(),
                Some("Open until late"),
                "{bit:?}"
            );
            assert_eq!(title(&[bit]), None, "{bit:?}");
        }
        assert_eq!(title(&bits), None);
        // Four of these say what ten letters do.
        assert_eq!(
            title(&["完成", "周末天气预报"]).as_deref(),
            Some("周末天气预报")
        );
    }

    #[test]
    fn a_name_above_a_time_is_the_screens_own() {
        let caption = "## 0:00 — other\n- Rosalind Okafor\n- 6:37 AM\n- See you there\n";
        assert_eq!(
            first_phrase_on_screen(caption, "en-US").as_deref(),
            Some("Rosalind Okafor")
        );
    }

    #[test]
    fn a_title_an_importer_escaped_shows_as_its_words() {
        let note = split_note_markdown(
            "## R&D: 5 &lt;days&gt; &grave;x&grave;\nSource: R&amp;amp;D.md\n\n5 &lt; 6 &amp; 7 &gt; 3\n",
        )
        .remove(0);
        assert_eq!(note.title, "R&D: 5 <days> `x`");
        assert_eq!(note.source_path.as_deref(), Some("R&amp;D.md"));
        assert_eq!(note.snippet, "5 < 6 & 7 > 3");
    }

    #[test]
    fn a_note_kept_as_a_file_is_titled_by_its_own_words() {
        let note = |status: Option<&str>, body: &str| {
            let text = render_transcript(&[NoteEntry {
                path: "garden/2026-12-05.md".to_owned(),
                status: status.map(str::to_owned),
                body: body.to_owned(),
            }]);
            split_note_markdown(&text).remove(0).with_own_title()
        };
        for (body, title) in [
            ("# Seed order\n\nBeans and peas.", "Seed order"),
            (
                "---\ntags: x\n---\n#garden #beds\n\n- [ ] Turn the compost",
                "Turn the compost",
            ),
            (
                "![[bed.png]]\n\nSee [[beds/north|the north bed]] first",
                "See the north bed first",
            ),
            ("", "2026-12-05"),
            ("---\n\n***", "2026-12-05"),
        ] {
            let note = note(None, body);
            assert_eq!(note.title, title, "{body:?}");
            assert!(!note.snippet.contains(title), "{body:?}");
            assert_eq!(note.source_path.as_deref(), Some("garden/2026-12-05.md"));
        }

        // An edit holds only what was written, so its first line isn't the note's.
        let edited = note(Some("edited"), "One more row of beans.");
        assert_eq!(edited.title, "2026-12-05");
        assert!(edited.markdown.contains("edited"));

        // A title too long for its line goes on in the preview.
        let long = "The north bed gets sun from ten in the morning until the walnut tree shades it at four";
        let long = note(None, long);
        assert!(long.title.ends_with('…'));
        assert!(
            long.snippet.ends_with("shades it at four"),
            "{}",
            long.snippet
        );
    }

    #[test]
    fn opened_transcript_lines_carry_the_clock_they_were_said_at() {
        let clock = |segment: &'static str, stream: &'static str, row: Value| {
            let line_clock = LineClock {
                stream,
                segment,
                zone: jiff::tz::TimeZone::get("America/Denver").unwrap(),
            };
            let written = row["start"].as_str().unwrap_or_default().to_owned();
            line_clock.read(
                row.as_object().unwrap(),
                &written,
                stream.starts_with("import."),
            )
        };
        let at = |time: &str| Ok(Some(time.to_owned()));
        // Recorded live: the clock is on the line, past midnight too.
        assert_eq!(
            clock("141500_300", "desk", json!({"start": "14:17:58"})),
            at("14:17:58")
        );
        assert_eq!(
            clock("235800_300", "desk", json!({"start": "00:01:10"})),
            at("00:01:10")
        );
        // The first words can come a second before the segment begins.
        assert_eq!(
            clock("130001_15", "desk", json!({"start": "12:59:59"})),
            at("12:59:59")
        );
        // Imported: a count from the start of the segment, or the moment itself.
        assert_eq!(
            clock("141500_300", "import.text", json!({"start": "00:02:58"})),
            at("14:17:58")
        );
        assert_eq!(
            clock("000100_300", "import.text", json!({"start": "00:02:58"})),
            at("00:03:58")
        );
        assert_eq!(
            clock(
                "141500_300",
                "import.text",
                json!({"start": "00:00:00", "source_ms": 1_766_265_478_000_i64})
            ),
            at("14:17:58")
        );
        assert_eq!(
            clock(
                "141500_300",
                "import.chatgpt",
                json!({"start": "00:00:00", "sent_at": "2025-12-20T21:17:58Z"})
            ),
            at("14:17:58")
        );
        // Captions know only their place in the recording, and some chats no time.
        assert_eq!(
            clock(
                "141500_300",
                "import.text",
                json!({"start": "00:00:03", "cue_start": "00:00:03", "source_ms": 1})
            ),
            Ok(None)
        );
        assert_eq!(
            clock(
                "141500_300",
                "import.chatgpt",
                json!({"start": "00:00:00", "sent_at": null})
            ),
            Err(())
        );
    }

    #[test]
    fn caption_titles_unescape_markdown_and_skip_unavailable_markers() {
        let escaped = "## 00:00 — browser\n\n11\\:37 Thu\\, Dec 17 \\- it\\'s ready\n";
        assert_eq!(
            first_phrase_on_screen(escaped, "en-US").as_deref(),
            Some("11:37 Thu, Dec 17 - it's ready")
        );

        let failed_photo = "# library_photo\n\n---\n\n> [image description]\n> unavailable — incomplete\\-json\\: unexpected eof\n";
        assert_eq!(photo_title_from_caption(failed_photo), None);

        let bare_failed = "unavailable — incomplete\\-json\\: ceiling\n";
        assert_eq!(photo_title_from_caption(bare_failed), None);
    }

    #[test]
    fn a_transcript_preview_starts_where_its_title_stops() {
        let turn = |text: &str| TurnRow {
            speaker: String::new(),
            time: String::new(),
            clock: None,
            text: text.to_owned(),
        };
        let turns = [
            turn(
                "the kiln has to cool all night before anyone opens the door, or the glaze will craze",
            ),
            turn("so tomorrow then"),
        ];
        let title = truncate_word_boundary(&turns[0].text, 72, 24);
        let said = title.trim_end_matches('…').to_owned();
        let rest = transcript_snippet(&title, &turns);
        assert_eq!(
            format!("{said} {rest}"),
            format!("{} {}", turns[0].text, turns[1].text)
        );
        // The whole first line is the title, so the next one follows.
        assert_eq!(transcript_snippet("so tomorrow then", &turns[1..]), "");
        // A title cut in a script without spaces stops between two letters.
        assert_eq!(
            transcript_snippet("窯は一晩…", &[turn("窯は一晩冷ます")]),
            "冷ます"
        );
        // A name of its own isn't the transcript's words, nor is part of one.
        for title in ["pottery class", "the ki"] {
            assert!(
                transcript_snippet(title, &turns).starts_with("the kiln has"),
                "{title}"
            );
        }
    }

    #[test]
    fn snippet_strips_inline_markdown_and_truncates_on_word_boundary() {
        let md = "During the `ai_conversation` on **Wednesday**, see [notes](https://example.com) and **keep** underscores intact.";
        let snippet = extract_snippet(md);
        assert_eq!(
            snippet,
            "During the ai_conversation on Wednesday, see notes and keep underscores intact."
        );
        let long = "alpha ".repeat(40);
        let cut = truncate_word_boundary(&long, 72, 24);
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= 73);
        assert!(!cut.ends_with("alph…"));
    }

    #[test]
    fn screen_text_detail_strips_timed_headings() {
        let raw = "## 00:00 — app\n\nVisible line\n";
        assert_eq!(clean_screen_text_for_detail(raw, "en-US"), "Visible line");
    }

    #[test]
    fn count_only_reads_reuses_warm_scan_cache() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261202";
        let past_seg = root.join("chronicle/20261201/import.audio/090000_300");
        fs::create_dir_all(&past_seg).unwrap();
        fs::write(
            past_seg.join("audio.jsonl"),
            "{\"title\":\"Voice memo\"}\n{\"text\":\"hello world\"}\n",
        )
        .unwrap();
        let cache = Mutex::new(ItemsScanCache::default());
        let warm = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(warm["total_all"], 1);
        let counts_only = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            None,
            None,
            None,
            0,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(counts_only["total_all"], 1);
        assert_eq!(counts_only["counts"]["transcripts"], 1);
    }

    #[test]
    fn count_only_matches_full_list_on_64_to_256kib_transcript_and_screen_text() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261202";

        // Spoken line starts past 64 KiB but before 256 KiB.
        let mid_seg = root.join("chronicle/20261201/090000_300");
        fs::create_dir_all(&mid_seg).unwrap();
        let mut mid_body = String::from("{\"title\":\"Late speech\"}\n");
        let filler = "{\"text\":\"   \",\"meta\":\"padding_padding_padding_padding\"}\n";
        while mid_body.len() < 80 * 1024 {
            mid_body.push_str(filler);
        }
        mid_body.push_str("{\"text\":\"finally spoken\"}\n");
        fs::write(mid_seg.join("audio.jsonl"), &mid_body).unwrap();

        // Negative twin: silent past 256 KiB before spoken text.
        let late_seg = root.join("chronicle/20261201/090500_300");
        fs::create_dir_all(&late_seg).unwrap();
        let mut late_body = String::from("{\"title\":\"Too late\"}\n");
        while late_body.len() < 260 * 1024 {
            late_body.push_str(filler);
        }
        late_body.push_str("{\"text\":\"past window\"}\n");
        fs::write(late_seg.join("audio.jsonl"), &late_body).unwrap();

        // Negative twin: purely silent transcript ending on clean newline EOF.
        let silent_seg = root.join("chronicle/20261201/091000_300");
        fs::create_dir_all(&silent_seg).unwrap();
        let silent_path = silent_seg.join("audio.jsonl");
        fs::write(
            &silent_path,
            "{\"title\":\"Silence\"}\n{\"text\":\"   \"}\n",
        )
        .unwrap();
        assert!(!jsonl_has_spoken_lines_early(&silent_path, 256 * 1024));

        // Screenshot segment with only `talents/screen_text.md`.
        let screen_seg = root.join("chronicle/20261201/screenshots/100000_300");
        fs::create_dir_all(screen_seg.join("talents")).unwrap();
        fs::write(
            screen_seg.join("talents/screen_text.md"),
            "# Screen capture\n\nNotes on screen.\n",
        )
        .unwrap();

        // Negative twin: empty screenshot segment without image or text files.
        let bare_screen_seg = root.join("chronicle/20261201/screenshots/100500_300");
        fs::create_dir_all(&bare_screen_seg).unwrap();

        let counts_only =
            build_list_response(root, today, &ScopeQuery::All, None, None, None, 0, 0, "en");
        let full_list = build_list_response_scanning(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            RowDetail::Full,
        );
        assert_eq!(counts_only["counts"], full_list["counts"]);
        assert_eq!(counts_only["total_all"], full_list["total_all"]);
        assert_eq!(counts_only["counts"]["transcripts"], 1);
        assert_eq!(counts_only["counts"]["screenshots"], 1);
    }

    #[test]
    fn jsonl_has_spoken_lines_early_matches_bounded_reader_on_eof_and_edge_cases() {
        let tmp = tempfile::tempdir().unwrap();
        let cases: &[(&str, &[u8], usize)] = &[
            ("empty", b"", 64),
            (
                "clean_eof_silent",
                b"{\"title\":\"h\"}\n{\"text\":\"\"}\n",
                64,
            ),
            ("no_trailing_nl_spoken", b"{\"text\":\"spoken\"}", 64),
            ("no_trailing_nl_silent", b"{\"text\":\"  \"}", 64),
            (
                "exact_boundary_silent",
                b"{\"text\":\"\"}\n{\"text\":\"\"}\n",
                12,
            ),
            (
                "invalid_utf8_then_spoken",
                b"\xff\xfe\n{\"text\":\"ok\"}\n",
                64,
            ),
            (
                "mid_utf8_truncation",
                "{\"text\":\"héllo\"}\n".as_bytes(),
                12,
            ),
        ];
        for (name, bytes, max_bytes) in cases {
            let p = tmp.path().join(format!("{name}.jsonl"));
            fs::write(&p, bytes).unwrap();
            assert_eq!(
                jsonl_has_spoken_lines_early(&p, *max_bytes),
                jsonl_has_spoken_lines(&p, *max_bytes),
                "case {name}"
            );
        }
    }

    #[test]
    fn scan_cache_detects_same_tick_tombstone_and_staged_removal() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261211";
        let day_dir = root.join("chronicle/20261201");
        let stream_dir = day_dir.join("import.audio");
        let seg_a = stream_dir.join("090000_300");
        let seg_b = stream_dir.join("100000_300");
        fs::create_dir_all(&seg_a).unwrap();
        fs::create_dir_all(&seg_b).unwrap();
        fs::write(seg_a.join("audio.jsonl"), "{\"text\":\"alpha\"}\n").unwrap();
        fs::write(seg_b.join("audio.jsonl"), "{\"text\":\"beta\"}\n").unwrap();

        let fixed = filetime::FileTime::from_unix_time(1_764_590_400, 0);
        for p in [&seg_a, &seg_b, &stream_dir, &day_dir] {
            filetime::set_file_mtime(p, fixed).unwrap();
        }
        let before_day_mtime = dir_mtime(&day_dir);
        let before_stream_mtime = dir_mtime(&stream_dir);
        let before_a_mtime = dir_mtime(&seg_a);
        let before_b_mtime = dir_mtime(&seg_b);

        let cache = Mutex::new(ItemsScanCache::default());
        let initial = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(initial["counts"]["transcripts"], 2);

        // Write tombstone inside `seg_a`, then restore its mtime so it mimics a same-tick write.
        fs::write(seg_a.join("tombstone.json"), "{}").unwrap();
        filetime::set_file_mtime(&seg_a, fixed).unwrap();
        assert_eq!(dir_mtime(&seg_a), before_a_mtime);
        assert_eq!(dir_mtime(&stream_dir), before_stream_mtime);
        assert_eq!(dir_mtime(&day_dir), before_day_mtime);

        let after_tomb = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(after_tomb["counts"]["transcripts"], 1);

        // Stage sibling removal `.removing_100000_300` and pin stream + day + seg_b mtimes.
        fs::create_dir_all(stream_dir.join(".removing_100000_300")).unwrap();
        filetime::set_file_mtime(&seg_b, fixed).unwrap();
        filetime::set_file_mtime(&stream_dir, fixed).unwrap();
        filetime::set_file_mtime(&day_dir, fixed).unwrap();
        assert_eq!(dir_mtime(&seg_b), before_b_mtime);
        assert_eq!(dir_mtime(&stream_dir), before_stream_mtime);
        assert_eq!(dir_mtime(&day_dir), before_day_mtime);

        let after_staged = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(after_staged["counts"]["transcripts"], 0);
    }

    #[test]
    fn scan_cache_sees_a_segment_added_to_a_cached_stream() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261211";
        let day_dir = root.join("chronicle/20261201");
        let stream_dir = day_dir.join("import.audio");
        let seg_a = stream_dir.join("090000_300");
        fs::create_dir_all(&seg_a).unwrap();
        fs::write(seg_a.join("audio.jsonl"), "{\"text\":\"alpha\"}\n").unwrap();

        // Start the day well before now, so a later arrival changes the stream
        // directory's time whatever the filesystem's clock granularity.
        let earlier = filetime::FileTime::from_unix_time(1_764_590_400, 0);
        for p in [&seg_a, &stream_dir, &day_dir] {
            filetime::set_file_mtime(p, earlier).unwrap();
        }

        let cache = Mutex::new(ItemsScanCache::default());
        let transcripts = || {
            build_list_response_cached(
                root,
                today,
                &ScopeQuery::All,
                Some("transcripts"),
                None,
                None,
                200,
                0,
                "en",
                Some(&cache),
            )["counts"]["transcripts"]
                .clone()
        };
        assert_eq!(transcripts(), 1);
        assert!(cache.lock().unwrap().days.contains_key("20261201"));

        // A later recording lands in the same stream of the already cached day.
        let seg_b = stream_dir.join("100000_300");
        fs::create_dir_all(&seg_b).unwrap();
        fs::write(seg_b.join("audio.jsonl"), "{\"text\":\"beta\"}\n").unwrap();
        assert_eq!(transcripts(), 2);
    }

    #[test]
    fn cold_count_only_populates_scan_cache_and_list_reuses_exact_arc() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261202";

        let past_seg = root.join("chronicle/20261201/import.audio/090000_300");
        fs::create_dir_all(&past_seg).unwrap();
        fs::write(
            past_seg.join("audio.jsonl"),
            "{\"title\":\"Imported talk\"}\n{\"text\":\"hello from import\"}\n",
        )
        .unwrap();
        let today_seg = root.join("chronicle/20261202/090000_300");
        fs::create_dir_all(&today_seg).unwrap();
        fs::write(today_seg.join("audio.jsonl"), "{\"text\":\"live today\"}\n").unwrap();

        let import_id = "20261201_090000";
        let import_dir = root.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_string(&json!({
                "source_type": "audio",
                "segments": [{
                    "day": "20261201",
                    "stream": "import.audio",
                    "segment": "090000_300"
                }]
            }))
            .unwrap(),
        )
        .unwrap();

        let cache = Mutex::new(ItemsScanCache::default());
        let cold_counts = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            None,
            None,
            None,
            0,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(cold_counts["total_all"], 2);
        assert_eq!(cold_counts["counts"]["transcripts"], 2);

        let arc_after_count = {
            let guard = cache.lock().unwrap();
            assert!(!guard.days.contains_key(today), "today must not be cached");
            Arc::clone(
                guard
                    .days
                    .get("20261201")
                    .expect("past day cached by cold limit=0"),
            )
        };

        let warm_list = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        let arc_after_list = {
            let guard = cache.lock().unwrap();
            Arc::clone(guard.days.get("20261201").expect("past day still cached"))
        };
        assert!(
            Arc::ptr_eq(&arc_after_count, &arc_after_list),
            "limit=200 must reuse exact CachedDayScan populated by cold limit=0"
        );

        let uncached_list = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
        );
        assert_eq!(warm_list, uncached_list);
        assert_eq!(warm_list["scopes"]["imports"].as_array().unwrap().len(), 1);
        assert_eq!(warm_list["scopes"]["imports"][0]["id"], import_id);

        // Year rollover invalidates the cache because import labels switch from "Dec 1" to "Dec 1, 2026".
        let next_year = build_list_response_cached(
            root,
            "20270102",
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        let arc_next_year = {
            let guard = cache.lock().unwrap();
            Arc::clone(guard.days.get("20261201").expect("re-cached for 2027"))
        };
        assert!(!Arc::ptr_eq(&arc_after_count, &arc_next_year));
        let uncached_next_year = build_list_response(
            root,
            "20270102",
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
        );
        assert_eq!(next_year, uncached_next_year);
        assert!(
            next_year["scopes"]["imports"][0]["label"]
                .as_str()
                .unwrap()
                .contains("2026")
        );
    }

    #[test]
    fn parallel_multi_day_scan_matches_full_scan_and_degraded_day_recovers() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261201";

        // 16 past days exceed ITEMS_SCAN_WORKERS (4) and exercise the parallel thread scope.
        for day_num in 1..=16u32 {
            let day = format!("202611{day_num:02}");
            let seg = root.join("chronicle").join(&day).join("090000_300");
            fs::create_dir_all(&seg).unwrap();
            fs::write(
                seg.join("audio.jsonl"),
                format!("{{\"text\":\"day {day_num} line\"}}\n"),
            )
            .unwrap();
            if day_num % 2 == 0 {
                let doc_seg = root
                    .join("chronicle")
                    .join(&day)
                    .join("import.document/100000_300");
                fs::create_dir_all(&doc_seg).unwrap();
                fs::write(
                    doc_seg.join(DOCUMENT_TRANSCRIPT_FILE),
                    format!(
                        "# Doc {day_num}\n\n**Type:** Document\n**Source:** d{day_num}.pdf\n\n---\n\nBody {day_num}.\n"
                    ),
                )
                .unwrap();
            }
        }

        let cache = Mutex::new(ItemsScanCache::default());
        let parallel_list = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        let full_seq = build_list_response_scanning(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            RowDetail::Full,
        );
        assert_eq!(parallel_list, full_seq);
        assert_eq!(parallel_list["counts"]["transcripts"], 16);
        assert_eq!(parallel_list["counts"]["documents"], 8);
        assert_eq!(parallel_list["degraded"], false);

        let parallel_counts = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            None,
            None,
            None,
            0,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(parallel_counts["counts"], full_seq["counts"]);
        assert_eq!(parallel_counts["total_all"], full_seq["total_all"]);

        // Corrupt folder_activity.json on one past day: must report degraded=true on
        // repeated calls, must not cache the degraded day, and must recover when fixed.
        let bad_seg = root.join("chronicle/20261105/090000_300");
        let talents_dir = bad_seg.join("talents");
        fs::create_dir_all(&talents_dir).unwrap();
        let activity_path = talents_dir.join(FOLDER_ACTIVITY_FILE);
        fs::write(&activity_path, "{corrupt json").unwrap();

        let degraded_first = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(degraded_first["degraded"], true);
        assert!(
            !cache.lock().unwrap().days.contains_key("20261105"),
            "degraded day must not be retained in cache"
        );

        let degraded_second = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            None,
            None,
            None,
            0,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(degraded_second["degraded"], true);
        assert_eq!(degraded_second["degraded_days"], json!(["20261105"]));

        let fixed_day_mtime = dir_mtime(&root.join("chronicle/20261105"));
        let fixed_seg_mtime = dir_mtime(&bad_seg);
        fs::remove_file(&activity_path).unwrap();
        if let Some(t) = fixed_seg_mtime {
            let _ = filetime::set_file_mtime(&bad_seg, filetime::FileTime::from_system_time(t));
        }
        if let Some(t) = fixed_day_mtime {
            let _ = filetime::set_file_mtime(
                root.join("chronicle/20261105"),
                filetime::FileTime::from_system_time(t),
            );
        }

        let recovered = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(recovered["degraded"], false);
        assert_eq!(recovered["degraded_days"], json!([]));
        assert!(cache.lock().unwrap().days.contains_key("20261105"));

        // A stream that can't be opened: said each time, and not cached.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let shut = root.join("chronicle/20261105/shut");
            fs::create_dir_all(shut.join("100000_300")).unwrap();
            let said = |cache| {
                let list = |kind, limit| {
                    build_list_response_cached(
                        root,
                        today,
                        &ScopeQuery::All,
                        kind,
                        None,
                        None,
                        limit,
                        0,
                        "en",
                        cache,
                    )["degraded"]
                        .clone()
                };
                [list(Some("transcripts"), 200), list(None, 0)]
            };
            fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
            assert!(fs::read_dir(&shut).is_err(), "run without root");
            let (cached, scanned) = (said(Some(&cache)), said(None));
            let kept = cache.lock().unwrap().days.contains_key("20261105");
            fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(
                [cached, scanned],
                [[json!(true), json!(true)], [json!(true), json!(true)]]
            );
            assert!(!kept);
            assert_eq!(said(Some(&cache)), [json!(false), json!(false)]);
        }
    }

    #[test]
    fn degraded_scan_context_does_not_poison_scan_cache_and_recovers_in_place() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261202";

        let seg = root.join("chronicle/20261201/import.audio/090000_300");
        fs::create_dir_all(&seg).unwrap();
        fs::write(seg.join("audio.jsonl"), "{\"text\":\"hello\"}\n").unwrap();

        let cache = Mutex::new(ItemsScanCache::default());
        search_with(root, "hello", "transcripts", &cache);
        let prior = Arc::downgrade(&cache.lock().unwrap().words["20261201"].scan);

        let import_id = "20261201_090000";
        let imports_dir = root.join("imports");
        let import_dir = imports_dir.join(import_id);
        fs::create_dir_all(&import_dir).unwrap();
        let imported_json = import_dir.join("imported.json");
        fs::write(&imported_json, "{corrupt json").unwrap();

        let fixed = filetime::FileTime::from_unix_time(1_764_590_400, 0);
        filetime::set_file_mtime(&import_dir, fixed).unwrap();
        filetime::set_file_mtime(&imports_dir, fixed).unwrap();

        let degraded_count = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            None,
            None,
            None,
            0,
            0,
            "en",
            Some(&cache),
        );
        assert!(
            prior.upgrade().is_none(),
            "a degraded count must release old search data"
        );
        assert_eq!(degraded_count["degraded"], true);
        {
            let guard = cache.lock().unwrap();
            assert!(guard.days.is_empty());
            assert!(guard.config_stamp.is_none());
        }

        let degraded_list = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(degraded_list["degraded"], true);
        assert_eq!(degraded_list["items"][0]["title"], "hello");
        assert!(
            degraded_list["scopes"]["imports"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert!(cache.lock().unwrap().days.is_empty());

        // Repair nested `imported.json` in place without changing parent directory mtimes.
        fs::write(
            &imported_json,
            serde_json::to_string(&json!({
                "source_type": "audio",
                "segments": [{
                    "day": "20261201",
                    "stream": "import.audio",
                    "segment": "090000_300"
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        filetime::set_file_mtime(&import_dir, fixed).unwrap();
        filetime::set_file_mtime(&imports_dir, fixed).unwrap();

        let recovered = build_list_response_cached(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            200,
            0,
            "en",
            Some(&cache),
        );
        assert_eq!(recovered["degraded"], false);
        assert_eq!(recovered["scopes"]["imports"].as_array().unwrap().len(), 1);
        assert_eq!(recovered["items"][0]["source_id"], import_id);
        assert!(cache.lock().unwrap().days.contains_key("20261201"));
    }

    #[test]
    fn device_screenshots_strip_ocr_notice_and_quick_audio_routes_to_transcripts() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let today = "20261215";

        // Device screenshot with OCR provenance notice + timed heading + recognized content.
        let shot_seg = root.join("chronicle/20261215/screenshots/120400_300");
        fs::create_dir_all(shot_seg.join("talents")).unwrap();
        fs::write(shot_seg.join("frame_001.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        fs::write(
            shot_seg.join("talents/screen_text.md"),
            "text recognized from your screens. it may contain recognition errors. this says what was visible, not what you read, typed or did. masking passwords and other secrets is best effort; your redaction rules do not apply.\n\n## 0:00 — browser\n- 12:04 Tue Dec 15 Mapleapp\n- Quarterly budget review notes\n- Line two\n",
        )
        .unwrap();

        // Device screenshot whose OCR file contains only the notice and a timed heading.
        let notice_only_seg = root.join("chronicle/20261215/screenshots/121000_300");
        fs::create_dir_all(notice_only_seg.join("talents")).unwrap();
        fs::write(notice_only_seg.join("frame_002.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        fs::write(
            notice_only_seg.join("talents/screen_text.md"),
            "> text recognized from your screens. it may contain recognition errors.\n\n## 0:00 — terminal\n",
        )
        .unwrap();

        // Quick-imported audio recording (JSONL transcript + .m4a file) must route to transcripts.
        let quick_audio = root.join("chronicle/20261215/import.quick/193106_300");
        fs::create_dir_all(&quick_audio).unwrap();
        fs::write(quick_audio.join("memo.m4a"), b"fake-m4a").unwrap();
        fs::write(
            quick_audio.join("transcript.jsonl"),
            "{\"title\":\"Voice memo\"}\n{\"ts\":\"19:31:06\",\"text\":\"Checking quick import routing.\"}\n",
        )
        .unwrap();

        // Quick-imported note (`note_transcript.md`) stays in notes.
        let quick_note = root.join("chronicle/20261215/import.quick/194000_300");
        fs::create_dir_all(&quick_note).unwrap();
        fs::write(
            quick_note.join(NOTE_TRANSCRIPT_FILE),
            "# Quick note\n\nBody text here.\n",
        )
        .unwrap();

        let shots = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("screenshots"),
            None,
            None,
            50,
            0,
            "en",
        );
        let shot_items = shots["items"].as_array().unwrap();
        assert_eq!(shot_items.len(), 2);
        let with_text = shot_items
            .iter()
            .find(|item| item["segment"] == "120400_300")
            .unwrap();
        // Nothing has described either one, so neither has a title of its own.
        assert_eq!(with_text["title"], "");
        assert!(
            !with_text["snippet"]
                .as_str()
                .unwrap()
                .contains("text recognized from your screens")
        );

        let notice_only = shot_items
            .iter()
            .find(|item| item["segment"] == "121000_300")
            .unwrap();
        assert!(
            !notice_only["title"]
                .as_str()
                .unwrap()
                .to_ascii_lowercase()
                .contains("text recognized")
        );
        // With no words to name it by, the page says what it is and when.
        assert_eq!(notice_only["title"], "");

        // The filter still finds one by the words on it.
        let found = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("screenshots"),
            None,
            Some("quarterly"),
            50,
            0,
            "en",
        );
        assert_eq!(found["items"].as_array().unwrap().len(), 1);
        assert_eq!(found["items"][0]["segment"], "120400_300");

        let transcripts = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("transcripts"),
            None,
            None,
            50,
            0,
            "en",
        );
        let tr_items = transcripts["items"].as_array().unwrap();
        assert!(
            tr_items.iter().any(|item| item["stream"] == "import.quick"
                && item["segment"] == "193106_300"
                && item["sub"] == "audio"),
            "quick-imported audio recording routes to transcripts/audio: {tr_items:?}"
        );

        let notes = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("notes"),
            None,
            None,
            50,
            0,
            "en",
        );
        let note_items = notes["items"].as_array().unwrap();
        assert!(
            note_items
                .iter()
                .any(|item| item["stream"] == "import.quick" && item["segment"] == "194000_300"),
            "quick-imported note stays in notes"
        );
        assert!(
            !note_items
                .iter()
                .any(|item| item["segment"] == "193106_300"),
            "quick-imported audio recording does not land in notes"
        );
    }

    #[test]
    fn friendly_import_stream_label_names_google_keep_distinct_from_generic_import() {
        let generic = friendly_import_stream_label("import.unrecognized", "en-US");
        let label = friendly_import_stream_label("import.google_keep", "en-US");
        assert!(!label.is_empty());
        assert_ne!(label, generic);
        assert_eq!(label, "Google Keep");
    }

    #[tokio::test]
    async fn device_screenshot_rows_and_generic_screenshots_preserve_parity_and_detail() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261215";
        let now: jiff::Timestamp = "2026-12-15T18:00:00Z".parse().unwrap();

        // Dedicated screenshot segment with multiple images, including a non-screenshot filename.
        solstone_core_facets::create_facet(root, "work", "Work", "", "#2E6F9E", "", None).unwrap();
        let dedicated = root.join("chronicle/20261215/screenshots/100000_300");
        fs::create_dir_all(dedicated.join("talents")).unwrap();
        fs::write(
            dedicated.join("talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        )
        .unwrap();
        fs::write(
            dedicated.join("custom_name.png"),
            b"\x89PNG\r\n\x1a\ncustom",
        )
        .unwrap();
        fs::write(
            dedicated.join("screenshot_02.png"),
            b"\x89PNG\r\n\x1a\nshot2",
        )
        .unwrap();
        fs::write(
            dedicated.join("custom_name.jsonl"),
            concat!(
                "{\"raw\":\"custom_name.png\"}\n",
                "{\"frame_id\":1,\"analysis\":{\"visual_description\":\"A train schedule board\"}}\n",
            ),
        )
        .unwrap();
        fs::write(
            dedicated.join("talents/screen_text.md"),
            "text recognized from your screens. it may contain recognition errors.\n\n## 0:00 — browser\n- 10:00 Tue Dec 15 Mapleapp\n- Platform nine departure\n",
        )
        .unwrap();

        // Dedicated caption-only screenshot (no image files) with frame description + transcript.
        let caption_only = root.join("chronicle/20261215/screenshots/101000_300");
        fs::create_dir_all(&caption_only).unwrap();
        fs::write(
            caption_only.join("screenshot_screen.jsonl"),
            concat!(
                "{\"raw\":\"screenshot_screen.png\"}\n",
                "{\"frame_id\":1,\"analysis\":{\"visual_description\":\"A handwritten grocery note\"}}\n",
            ),
        )
        .unwrap();
        fs::write(
            caption_only.join("screenshot_transcript.md"),
            "## 0:00 — notes\n- Sourdough loaf and olive oil\n",
        )
        .unwrap();

        // Empty dedicated screenshot segment (no images, no caption files).
        let empty = root.join("chronicle/20261215/screenshots/102000_300");
        fs::create_dir_all(&empty).unwrap();

        // Live generic segment beside audio: only screenshot filenames appear as screenshots.
        let generic = root.join("chronicle/20261215/110000_300");
        fs::create_dir_all(&generic).unwrap();
        fs::write(
            generic.join("audio.jsonl"),
            "{\"title\":\"Design sync\"}\n{\"speaker\":\"You\",\"text\":\"Reviewing the deck.\"}\n",
        )
        .unwrap();
        fs::write(generic.join("audio.m4a"), b"fake-audio").unwrap();
        fs::write(
            generic.join("screenshot_call.png"),
            b"\x89PNG\r\n\x1a\ncall",
        )
        .unwrap();
        fs::write(
            generic.join("screenshot_call.jsonl"),
            concat!(
                "{\"raw\":\"screenshot_call.png\"}\n",
                "{\"frame_id\":1,\"analysis\":{\"visual_description\":\"Shared slide deck\"}}\n",
            ),
        )
        .unwrap();
        fs::write(generic.join("camera_photo.jpg"), b"\xff\xd8\xff\xe0cam").unwrap();

        // Keys vs Full list parity and count-only parity.
        let keys_list = build_list_response_scanning(
            root,
            today,
            &ScopeQuery::All,
            Some("screenshots"),
            None,
            None,
            50,
            0,
            "en",
            RowDetail::Keys,
        );
        let full_list = build_list_response_scanning(
            root,
            today,
            &ScopeQuery::All,
            Some("screenshots"),
            None,
            None,
            50,
            0,
            "en",
            RowDetail::Full,
        );
        assert_eq!(keys_list, full_list);

        let count_only =
            build_list_response(root, today, &ScopeQuery::All, None, None, None, 0, 0, "en");
        assert_eq!(count_only["counts"]["screenshots"], 4);
        assert_eq!(count_only["counts"]["transcripts"], 1);
        assert_eq!(count_only["total_all"], 5);

        // Verify cheap Keys mode skips title, snippet, size, and facet reads even when a facet cache is passed.
        let ctx = ScanContext::load(root, true, "en", today);
        let mut keys_facets = FacetBadgeCache::default();
        let mut full_facets = FacetBadgeCache::default();
        for (stream, seg_key, seg_dir, expected_len) in [
            ("screenshots", "100000_300", &dedicated, 2usize),
            ("screenshots", "101000_300", &caption_only, 1usize),
            ("screenshots", "102000_300", &empty, 0usize),
            (DEFAULT_STREAM, "110000_300", &generic, 2usize),
        ] {
            let mut degraded = false;
            let key_rows = extract_segment_items(
                root,
                &ctx,
                Some(&mut keys_facets),
                &mut degraded,
                today,
                stream,
                seg_key,
                seg_dir,
                "en",
                RowDetail::Keys,
            );
            let full_rows = extract_segment_items(
                root,
                &ctx,
                Some(&mut full_facets),
                &mut degraded,
                today,
                stream,
                seg_key,
                seg_dir,
                "en",
                RowDetail::Full,
            );
            assert_eq!(key_rows.len(), expected_len, "{stream}/{seg_key}");
            assert_eq!(full_rows.len(), expected_len, "{stream}/{seg_key}");
            for row in key_rows.iter().filter(|r| r.kind == "screenshots") {
                assert!(row.title.is_empty(), "keys title should be empty: {row:?}");
                assert!(
                    row.snippet.is_empty(),
                    "keys snippet should be empty: {row:?}"
                );
                assert!(
                    row.size_bytes.is_none(),
                    "keys size should be None: {row:?}"
                );
                assert!(row.facet.is_none(), "keys facet should be None: {row:?}");
            }
            if seg_key == "100000_300" {
                assert!(
                    full_rows
                        .iter()
                        .all(|r| r.facet.as_ref().is_some_and(|f| f.name == "work"))
                );
            }
        }

        let items = full_list["items"].as_array().unwrap();
        assert_eq!(items.len(), 4);
        let by_id = |id: &str| items.iter().find(|it| it["id"] == id).unwrap();

        let ded_custom = by_id("20261215|screenshots|100000_300|img:custom_name.png");
        assert_eq!(ded_custom["title"], "A train schedule board");
        assert_eq!(ded_custom["filename"], "custom_name.png");
        assert_eq!(ded_custom["format_label"], "PNG");
        assert!(ded_custom["size_bytes"].as_u64().unwrap() > 0);
        assert!(ded_custom["media_url"].as_str().is_some());
        assert!(
            ded_custom["snippet"]
                .as_str()
                .unwrap()
                .contains("Platform nine departure")
        );
        assert!(
            ded_custom["day_href"]
                .as_str()
                .unwrap()
                .ends_with("/screen")
        );

        let ded_second = by_id("20261215|screenshots|100000_300|img:screenshot_02.png");
        assert_eq!(ded_second["title"], "");
        assert_eq!(ded_second["snippet"], ded_custom["snippet"]);

        let cap_row = by_id("20261215|screenshots|101000_300|doc:0");
        assert_eq!(cap_row["title"], "A handwritten grocery note");
        assert!(cap_row["filename"].is_null());
        assert!(cap_row["media_url"].is_null());
        assert!(cap_row["size_bytes"].is_null());
        assert!(
            cap_row["snippet"]
                .as_str()
                .unwrap()
                .contains("Sourdough loaf")
        );
        assert!(cap_row["day_href"].as_str().unwrap().ends_with("/screen"));

        let gen_row = by_id("20261215|_default|110000_300|img:screenshot_call.png");
        assert_eq!(gen_row["title"], "Shared slide deck");
        assert_eq!(gen_row["snippet"], "");
        assert_eq!(gen_row["filename"], "screenshot_call.png");
        assert!(gen_row["media_url"].as_str().is_some());
        assert!(gen_row["day_href"].as_str().unwrap().ends_with("/screen"));
        assert!(
            !items
                .iter()
                .any(|it| it["filename"].as_str() == Some("camera_photo.jpg")),
            "generic segment must ignore non-screenshot images"
        );

        // Search finds rows by description and snippet words (both dedicated images share the segment snippet).
        for (needle, expected) in [
            ("platform nine", 2),
            ("train schedule", 1),
            ("sourdough", 1),
            ("slide deck", 1),
        ] {
            let hit = build_list_response(
                root,
                today,
                &ScopeQuery::All,
                Some("screenshots"),
                None,
                Some(needle),
                50,
                0,
                "en",
            );
            assert_eq!(hit["total_matching"], expected, "search for {needle}");
        }

        // HTTP detail succeeds for all four listed screenshots and returns 404 for empty segment.
        for item in items {
            let id = item["id"].as_str().unwrap();
            let (st, detail) = get_json(
                root,
                &format!("/app/items/api/item?id={}", percent_encode_query_value(id)),
                None,
                Some(now),
            )
            .await;
            assert_eq!(st, StatusCode::OK, "detail for {id}");
            assert_eq!(detail["id"], id);
        }
        let (st, body) = get_json(
            root,
            &format!(
                "/app/items/api/item?id={}",
                percent_encode_query_value("20261215|screenshots|102000_300|doc:0")
            ),
            None,
            Some(now),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "item_not_found");
    }

    #[tokio::test]
    async fn dedicated_screenshot_detail_falls_back_to_screen_text() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261215";
        let now: jiff::Timestamp = "2026-12-15T18:00:00Z".parse().unwrap();

        let open_item = |id: &str| {
            let uri = format!("/app/items/api/item?id={}", percent_encode_query_value(id));
            async move { get_json(root, &uri, None, Some(now)).await }
        };

        // 1. Missing primary `screenshot_transcript.md`, readable `talents/screen_text.md`,
        //    plus `screenshot_screen.jsonl` (proves title comes from frame description while
        //    detail.description stays None and only cleaning + source label are borrowed).
        let missing_primary = root.join("chronicle/20261215/screenshots/100000_300");
        fs::create_dir_all(missing_primary.join("talents")).unwrap();
        fs::write(
            missing_primary.join("screenshot_screen.jsonl"),
            concat!(
                "{\"raw\":\"screenshot_screen.png\"}\n",
                "{\"frame_id\":1,\"analysis\":{\"visual_description\":\"Terminal build output\"}}\n",
            ),
        )
        .unwrap();
        fs::write(
            missing_primary.join("talents/screen_text.md"),
            "text recognized from your screens. it may contain recognition errors.\n\n## 0:00 — terminal\n- Build succeeded cleanly\n",
        )
        .unwrap();

        let (st, detail) = open_item("20261215|screenshots|100000_300|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["title"], "Terminal build output");
        assert!(detail["description"].is_null());
        assert_eq!(detail["caption_source"], "screen_text");
        assert_eq!(detail["caption_markdown"], "- Build succeeded cleanly");
        assert!(detail["photo_text"].is_null());
        assert_eq!(detail["truncated"], false);

        let missing_primary_list = build_list_response(
            root,
            today,
            &ScopeQuery::All,
            Some("screenshots"),
            None,
            Some("Build succeeded cleanly"),
            50,
            0,
            "en",
        );
        assert_eq!(missing_primary_list["total_matching"], 1);
        assert_eq!(
            missing_primary_list["items"][0]["id"],
            "20261215|screenshots|100000_300|doc:0"
        );
        assert_eq!(
            missing_primary_list["items"][0]["title"],
            "Terminal build output"
        );
        assert!(
            missing_primary_list["items"][0]["snippet"]
                .as_str()
                .unwrap()
                .contains("Build succeeded cleanly")
        );

        // 2. Existing regular `screenshot_transcript.md` fails to read; fallback succeeds.
        let unreadable_seg = root.join("chronicle/20261215/screenshots/101000_300");
        fs::create_dir_all(unreadable_seg.join("talents")).unwrap();
        let primary = unreadable_seg.join("screenshot_transcript.md");
        fs::write(&primary, "Primary text that cannot be read").unwrap();
        fs::write(
            unreadable_seg.join("talents/screen_text.md"),
            "## 0:00 — browser\n- Fallback OCR words\n",
        )
        .unwrap();

        {
            #[cfg(unix)]
            struct RestorePerms(PathBuf);
            #[cfg(unix)]
            impl Drop for RestorePerms {
                fn drop(&mut self) {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o644));
                }
            }
            #[cfg(unix)]
            let _restore = {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&primary, fs::Permissions::from_mode(0o000)).unwrap();
                RestorePerms(primary.clone())
            };
            #[cfg(windows)]
            let _lock = {
                use std::os::windows::fs::OpenOptionsExt;
                fs::OpenOptions::new()
                    .read(true)
                    .share_mode(0)
                    .open(&primary)
                    .unwrap()
            };

            assert!(is_regular_file(&primary));
            assert!(File::open(&primary).is_err(), "primary must be unreadable");

            // Verify both Keys and Full listing fall back while `primary` is unreadable.
            let keys_unreadable = build_list_response_scanning(
                root,
                today,
                &ScopeQuery::All,
                Some("screenshots"),
                None,
                None,
                50,
                0,
                "en",
                RowDetail::Keys,
            );
            let full_unreadable = build_list_response_scanning(
                root,
                today,
                &ScopeQuery::All,
                Some("screenshots"),
                None,
                None,
                50,
                0,
                "en",
                RowDetail::Full,
            );
            assert_eq!(keys_unreadable, full_unreadable);
            let unreadable_row = full_unreadable["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|it| it["id"] == "20261215|screenshots|101000_300|doc:0")
                .expect("unreadable-primary Doc(0) must list via fallback");
            assert!(
                unreadable_row["snippet"]
                    .as_str()
                    .unwrap()
                    .contains("Fallback OCR words")
            );

            let (st, detail) = open_item("20261215|screenshots|101000_300|doc:0").await;
            assert_eq!(st, StatusCode::OK);
            assert_eq!(detail["caption_source"], "screen_text");
            assert_eq!(detail["caption_markdown"], "- Fallback OCR words");
            assert_eq!(detail["truncated"], false);

            fs::write(unreadable_seg.join("screenshot.png"), b"\x89PNG\r\n\x1a\n").unwrap();
            let image_id = "20261215|screenshots|101000_300|img:screenshot.png";
            let listed = build_list_response_scanning(
                root,
                today,
                &ScopeQuery::All,
                Some("screenshots"),
                None,
                None,
                50,
                0,
                "en",
                RowDetail::Full,
            );
            assert!(listed["items"].as_array().unwrap().iter().any(|row| {
                row["id"] == image_id
                    && row["snippet"]
                        .as_str()
                        .unwrap()
                        .contains("Fallback OCR words")
            }));
            let (st, detail) = open_item(image_id).await;
            assert_eq!(st, StatusCode::OK);
            assert_eq!(detail["caption_source"], "screen_text");
            assert_eq!(detail["caption_markdown"], "- Fallback OCR words");
        }

        // 3. Readable primary `screenshot_transcript.md` wins over `talents/screen_text.md`.
        let both = root.join("chronicle/20261215/screenshots/102000_300");
        fs::create_dir_all(both.join("talents")).unwrap();
        fs::write(
            both.join("screenshot_transcript.md"),
            "# image\n\n> [image description]\n> Primary caption wins.\n",
        )
        .unwrap();
        fs::write(
            both.join("talents/screen_text.md"),
            "## 0:00 — browser\n- Ignored fallback\n",
        )
        .unwrap();
        let (st, detail) = open_item("20261215|screenshots|102000_300|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["caption_source"], "ai_description");
        assert_eq!(detail["caption_markdown"], "Primary caption wins.");

        fs::write(both.join("screenshot.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        let (st, detail) = open_item("20261215|screenshots|102000_300|img:screenshot.png").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["caption_source"], "ai_description");
        assert_eq!(detail["caption_markdown"], "Primary caption wins.");

        // 4. Oversized notice-only fallback cleans to empty -> caption & truncated stay absent/false.
        let empty_big = root.join("chronicle/20261215/screenshots/103000_300");
        fs::create_dir_all(empty_big.join("talents")).unwrap();
        let notice_only = format!(
            "> text recognized from your screens. it may contain recognition errors.\n{}",
            "\n".repeat(MAX_DETAIL_BYTES + 128)
        );
        fs::write(empty_big.join("talents/screen_text.md"), notice_only).unwrap();
        let (st, detail) = open_item("20261215|screenshots|103000_300|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert!(detail["caption_markdown"].is_null());
        assert!(detail["caption_source"].is_null());
        assert_eq!(detail["truncated"], false);

        // 5. Oversized readable fallback sets caption_source and truncated = true.
        let big_ocr = root.join("chronicle/20261215/screenshots/104000_300");
        fs::create_dir_all(big_ocr.join("talents")).unwrap();
        let long_ocr = format!("## 0:00 — browser\n{}", "x".repeat(MAX_DETAIL_BYTES + 256));
        fs::write(big_ocr.join("talents/screen_text.md"), long_ocr).unwrap();
        let (st, detail) = open_item("20261215|screenshots|104000_300|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["caption_source"], "screen_text");
        assert_eq!(detail["truncated"], true);
        assert!(detail["caption_markdown"].as_str().unwrap().len() <= MAX_DETAIL_BYTES);

        // 6. `import.image` Doc(0) screenshots stay unchanged (never read `talents/screen_text.md`).
        let imp_missing = root.join("chronicle/20261215/import.image/110000_0");
        fs::create_dir_all(imp_missing.join("talents")).unwrap();
        fs::write(
            imp_missing.join("import_kind.json"),
            r#"{"kind":"screenshots"}"#,
        )
        .unwrap();
        fs::write(
            imp_missing.join("talents/screen_text.md"),
            "## 0:00 — app\n- Must not leak into import.image\n",
        )
        .unwrap();
        let (st, detail) = open_item("20261215|import.image|110000_0|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["sub"], "imported");
        assert!(detail["caption_markdown"].is_null());
        assert!(detail["caption_source"].is_null());

        let imp_present = root.join("chronicle/20261215/import.image/111000_0");
        fs::create_dir_all(imp_present.join("talents")).unwrap();
        fs::write(
            imp_present.join("import_kind.json"),
            r#"{"kind":"screenshots"}"#,
        )
        .unwrap();
        fs::write(
            imp_present.join("screenshot_transcript.md"),
            "Imported screenshot caption.\n",
        )
        .unwrap();
        let (st, detail) = open_item("20261215|import.image|111000_0|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["caption_source"], "ai_description");
        assert_eq!(detail["caption_markdown"], "Imported screenshot caption.");

        // 7. Dedicated photos Doc(0) stays unchanged.
        let photo_only_ocr = root.join("chronicle/20261215/photos/120000_0");
        fs::create_dir_all(photo_only_ocr.join("talents")).unwrap();
        fs::write(
            photo_only_ocr.join("talents/screen_text.md"),
            "## 0:00 — camera\n- Ignored for photos\n",
        )
        .unwrap();
        let (st, _) = open_item("20261215|photos|120000_0|doc:0").await;
        assert_eq!(st, StatusCode::NOT_FOUND);

        let photo_with_cap = root.join("chronicle/20261215/photos/121000_0");
        fs::create_dir_all(photo_with_cap.join("talents")).unwrap();
        fs::write(
            photo_with_cap.join("image_transcript.md"),
            "# Trail\n\nPine trees.\n",
        )
        .unwrap();
        fs::write(
            photo_with_cap.join("talents/screen_text.md"),
            "## 0:00 — camera\n- Ignored for photos\n",
        )
        .unwrap();
        let (st, detail) = open_item("20261215|photos|121000_0|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["caption_source"], "ai_description");
        assert!(
            detail["caption_markdown"]
                .as_str()
                .unwrap()
                .contains("Pine trees.")
        );

        // List parity across all screenshot and photo segments (confirming photo 120000_0 is absent).
        for kind in ["screenshots", "photos"] {
            let keys_list = build_list_response_scanning(
                root,
                today,
                &ScopeQuery::All,
                Some(kind),
                None,
                None,
                50,
                0,
                "en",
                RowDetail::Keys,
            );
            let full_list = build_list_response_scanning(
                root,
                today,
                &ScopeQuery::All,
                Some(kind),
                None,
                None,
                50,
                0,
                "en",
                RowDetail::Full,
            );
            assert_eq!(keys_list, full_list, "parity for {kind}");
            if kind == "photos" {
                let ids: Vec<&str> = full_list["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|it| it["id"].as_str().unwrap())
                    .collect();
                assert_eq!(ids, vec!["20261215|photos|121000_0|doc:0"]);
            }
        }
    }

    // It reads files of 2 to 4 MiB many times over, 9 seconds in a test build.
    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn documents_and_notes_detail_matches_4mib_list_split_with_2mib_utf8_bound() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = "20261215";
        let now: jiff::Timestamp = "2026-12-15T18:00:00Z".parse().unwrap();

        let open_item = |id: &str| {
            let uri = format!("/app/items/api/item?id={}", percent_encode_query_value(id));
            async move { get_json(root, &uri, None, Some(now)).await }
        };

        seed_folder_config(root, "f-big", "Big Folder", &["documents", "notes"], None);

        // 1. Watched-folder 2-doc file (2-4 MiB) + 2-note file (2-4 MiB) with 2 folder events each.
        let folder_seg = root.join("chronicle/20261215/folder_big/100000_300");
        fs::create_dir_all(folder_seg.join("talents")).unwrap();
        fs::write(
            folder_seg.join("talents").join(FOLDER_ACTIVITY_FILE),
            json!({
                "v": 1,
                "folder_id": "f-big",
                "folder_name": "Big Folder",
                "events": [
                    {"key":"d1","event":"added","path":"first.pdf","at":"2026-12-15T10:00:00Z","at_ms":1,"offset_ms":0,"kind":"documents"},
                    {"key":"d2","event":"added","path":"late.pdf","at":"2026-12-15T10:01:00Z","at_ms":2,"offset_ms":60000,"kind":"documents"},
                    {"key":"n1","event":"added","path":"notes/raw0.md","at":"2026-12-15T10:02:00Z","at_ms":3,"offset_ms":120000,"kind":"notes"},
                    {"key":"n2","event":"added","path":"notes/raw1.md","at":"2026-12-15T10:03:00Z","at_ms":4,"offset_ms":180000,"kind":"notes"}
                ]
            })
            .to_string(),
        )
        .unwrap();

        // Doc 0 body exceeds 2 MiB with a 4-byte UTF-8 char straddling MAX_DETAIL_BYTES.
        let mut doc0_body = "a".repeat(MAX_DETAIL_BYTES - 2);
        doc0_body.push('🦀');
        doc0_body.push_str("tail-past-2mib");
        let folder_docs = format!(
            "# First Report\n\n**Type:** Document\n**Source:** first.pdf\n\n---\n\n{doc0_body}\n\n---\n\n# Late Report\n\n**Type:** Document\n**Source:** late.pdf\n\n---\n\nLate document body.\n"
        );
        fs::write(folder_seg.join(DOCUMENT_TRANSCRIPT_FILE), &folder_docs).unwrap();

        // Note 0 raw chunk > MAX_DETAIL_BYTES only because of its `## raw0.md\nSource: ...` header;
        // after `with_own_title()` strips the header, body fits within MAX_DETAIL_BYTES.
        let note0_inner_prefix = "# First Note\n\n";
        let note0_body = format!(
            "{note0_inner_prefix}{}",
            "n".repeat(MAX_DETAIL_BYTES - note0_inner_prefix.len())
        );
        let folder_notes = format!(
            "## raw0.md\nSource: notes/raw0.md\n\n{note0_body}\n\n## raw1.md\nSource: notes/raw1.md\n\n# Late Note\n\nLate folder note body.\n"
        );
        assert!(folder_notes.find("\n\n## raw1.md").unwrap() > MAX_DETAIL_BYTES);
        fs::write(folder_seg.join(NOTE_TRANSCRIPT_FILE), &folder_notes).unwrap();

        let (st, doc0) = open_item("20261215|folder_big|100000_300|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(doc0["truncated"], true);
        assert_eq!(doc0["merged_fallback"], false);
        let doc0_md = doc0["markdown"].as_str().unwrap();
        assert_eq!(doc0_md.len(), MAX_DETAIL_BYTES - 2);
        assert!(doc0_md.ends_with("aa"));

        let (st, doc1) = open_item("20261215|folder_big|100000_300|doc:1").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(doc1["markdown"], "Late document body.");
        assert_eq!(doc1["truncated"], false);
        assert_eq!(doc1["merged_fallback"], false);

        let (st, note0) = open_item("20261215|folder_big|100000_300|note:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(note0["truncated"], false);
        assert_eq!(note0["merged_fallback"], false);
        let note0_md = note0["markdown"].as_str().unwrap();
        assert!(note0_md.starts_with("# First Note\n\n"));
        assert_eq!(note0_md.len(), MAX_DETAIL_BYTES);

        let (st, note1) = open_item("20261215|folder_big|100000_300|note:1").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(note1["markdown"], "# Late Note\n\nLate folder note body.");
        assert_eq!(note1["truncated"], false);
        assert_eq!(note1["merged_fallback"], false);

        // 2. Obsidian segment: oversized selected note (3-byte UTF-8 straddling 2 MiB) + late note.
        let obs_seg = root.join("chronicle/20261215/vault_obsidian/101000_300");
        fs::create_dir_all(&obs_seg).unwrap();
        let obs_prefix = "# Oversized Vault Note\n\n";
        let mut obs0_body = format!(
            "{obs_prefix}{}",
            "b".repeat(MAX_DETAIL_BYTES - obs_prefix.len() - 1)
        );
        obs0_body.push('日');
        obs0_body.push_str("after-cjk");
        let obs_notes = format!(
            "## big.md\nSource: vault/big.md\n\n{obs0_body}\n\n## late.md\nSource: vault/late.md\n\n# Late Vault Note\n\nLate obsidian body.\n"
        );
        fs::write(obs_seg.join(NOTE_TRANSCRIPT_FILE), &obs_notes).unwrap();

        let (st, obs0) = open_item("20261215|vault_obsidian|101000_300|note:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(obs0["truncated"], true);
        let obs0_md = obs0["markdown"].as_str().unwrap();
        assert!(obs0_md.starts_with(obs_prefix));
        assert_eq!(obs0_md.len(), MAX_DETAIL_BYTES - 1);

        let (st, obs1) = open_item("20261215|vault_obsidian|101000_300|note:1").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(obs1["markdown"], "# Late Vault Note\n\nLate obsidian body.");
        assert_eq!(obs1["truncated"], false);

        // 3. `import.day_one` late note: Entry 0 (> 2 MiB) contains an internal `## ` + `Source: `
        //    so only the Day One parser keeps Entry 1 at Note(1).
        let day_one = root.join("chronicle/20261215/import.day_one/102000_300");
        fs::create_dir_all(&day_one).unwrap();
        let id0 = "0".repeat(32);
        let id1 = "1".repeat(32);
        let digest0 = "a".repeat(64);
        let digest1 = "b".repeat(64);
        let day_one_md = format!(
            "<!-- Day One {id0} -->\n## 2026-12-15\nSource: export.json\n\nMorning entry.\n\n## Embedded Heading\nSource: quoted.md\n\n{}\n<!-- /Day One {id0} {digest0} -->\n\n<!-- Day One {id1} -->\n## 2026-12-15\nSource: export.json\n\nLate Day One entry.\n<!-- /Day One {id1} {digest1} -->\n",
            "d".repeat(MAX_DETAIL_BYTES + 256)
        );
        fs::write(day_one.join(NOTE_TRANSCRIPT_FILE), &day_one_md).unwrap();

        let (st, do0) = open_item("20261215|import.day_one|102000_300|note:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(do0["truncated"], true);
        assert!(do0["markdown"].as_str().unwrap().len() <= MAX_DETAIL_BYTES);

        let (st, do1) = open_item("20261215|import.day_one|102000_300|note:1").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(do1["truncated"], false);
        assert!(
            do1["markdown"]
                .as_str()
                .unwrap()
                .contains("Late Day One entry.")
        );

        // 4. Cut last chunk in > 4 MiB document and note files, plus unlisted chunks past 4 MiB.
        let cut_doc_seg = root.join("chronicle/20261215/import.document/103000_300");
        fs::create_dir_all(&cut_doc_seg).unwrap();
        let doc_cut_body = format!(
            "# Early Doc\n\n**Type:** Document\n**Source:** early.pdf\n\n---\n\nShort early doc.\n\n---\n\n# Middle Doc\n\n**Type:** Document\n**Source:** mid.pdf\n\n---\n\n{}\n\n---\n\n# Trailing Cut Doc\n\n**Type:** Document\n**Source:** cut.pdf\n\n---\n\n{}\n\n---\n\n# Beyond Scan Cap\n\n**Type:** Document\n**Source:** beyond.pdf\n\n---\n\nNever listed.\n",
            "m".repeat(MAX_SCAN_FILE_BYTES - 16 * 1024),
            "t".repeat(64 * 1024)
        );
        assert!(doc_cut_body.len() > MAX_SCAN_FILE_BYTES);
        fs::write(cut_doc_seg.join(DOCUMENT_TRANSCRIPT_FILE), &doc_cut_body).unwrap();

        let (st, early_doc) = open_item("20261215|import.document|103000_300|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(early_doc["markdown"], "Short early doc.");
        assert_eq!(early_doc["truncated"], false);

        let (st, cut_doc) = open_item("20261215|import.document|103000_300|doc:2").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(cut_doc["truncated"], true);
        assert!(cut_doc["markdown"].as_str().unwrap().len() < MAX_DETAIL_BYTES);

        let (st, beyond_doc) = open_item("20261215|import.document|103000_300|doc:3").await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(beyond_doc["reason_code"], "item_not_found");

        let cut_note_seg = root.join("chronicle/20261215/import.obsidian/104000_300");
        fs::create_dir_all(&cut_note_seg).unwrap();
        let note_cut_body = format!(
            "## early.md\nSource: early.md\n\n# Early Note\n\nShort early note.\n\n## mid.md\nSource: mid.md\n\n# Middle Note\n\n{}\n\n## cut.md\nSource: cut.md\n\n# Cut Last Note\n\n{}\n\n## beyond.md\nSource: beyond.md\n\n# Beyond Note\n\nNever listed.\n",
            "k".repeat(MAX_SCAN_FILE_BYTES - 16 * 1024),
            "z".repeat(64 * 1024)
        );
        assert!(note_cut_body.len() > MAX_SCAN_FILE_BYTES);
        fs::write(cut_note_seg.join(NOTE_TRANSCRIPT_FILE), &note_cut_body).unwrap();

        let (st, early_note) = open_item("20261215|import.obsidian|104000_300|note:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(early_note["truncated"], false);

        let (st, cut_note) = open_item("20261215|import.obsidian|104000_300|note:2").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(cut_note["truncated"], true);
        assert!(cut_note["markdown"].as_str().unwrap().len() < MAX_DETAIL_BYTES);

        let (st, beyond_note) = open_item("20261215|import.obsidian|104000_300|note:3").await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(beyond_note["reason_code"], "item_not_found");

        // 5. Preserved merged_fallback = true when a folder has >1 events and 1 chunk.
        let merged_seg = root.join("chronicle/20261215/folder_big/105000_300");
        fs::create_dir_all(merged_seg.join("talents")).unwrap();
        fs::write(
            merged_seg.join("talents").join(FOLDER_ACTIVITY_FILE),
            json!({
                "v": 1,
                "folder_id": "f-big",
                "folder_name": "Big Folder",
                "events": [
                    {"key":"md1","event":"added","path":"a.pdf","at":"2026-12-15T10:50:00Z","at_ms":1,"offset_ms":0,"kind":"documents"},
                    {"key":"md2","event":"added","path":"b.pdf","at":"2026-12-15T10:51:00Z","at_ms":2,"offset_ms":60000,"kind":"documents"},
                    {"key":"mn1","event":"added","path":"a.md","at":"2026-12-15T10:52:00Z","at_ms":3,"offset_ms":120000,"kind":"notes"},
                    {"key":"mn2","event":"added","path":"b.md","at":"2026-12-15T10:53:00Z","at_ms":4,"offset_ms":180000,"kind":"notes"}
                ]
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            merged_seg.join(DOCUMENT_TRANSCRIPT_FILE),
            "Unstructured merged document text.\n",
        )
        .unwrap();
        fs::write(
            merged_seg.join(NOTE_TRANSCRIPT_FILE),
            "Unstructured merged note text.\n",
        )
        .unwrap();
        let (st, mdoc) = open_item("20261215|folder_big|105000_300|doc:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(mdoc["merged_fallback"], true);
        let (st, mnote) = open_item("20261215|folder_big|105000_300|note:0").await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(mnote["merged_fallback"], true);

        // 6. Missing files and nonexistent slots stay unavailable (HTTP 404).
        let missing_seg = root.join("chronicle/20261215/import.document/106000_300");
        fs::create_dir_all(&missing_seg).unwrap();
        let (st, _) = open_item("20261215|import.document|106000_300|doc:0").await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, _) = open_item("20261215|folder_big|100000_300|doc:99").await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, _) = open_item("20261215|folder_big|100000_300|note:99").await;
        assert_eq!(st, StatusCode::NOT_FOUND);

        // 7. Count-only and Keys vs Full list parity across all late-chunk fixtures.
        for kind in ["documents", "notes"] {
            let keys_list = build_list_response_scanning(
                root,
                today,
                &ScopeQuery::All,
                Some(kind),
                None,
                None,
                50,
                0,
                "en",
                RowDetail::Keys,
            );
            let full_list = build_list_response_scanning(
                root,
                today,
                &ScopeQuery::All,
                Some(kind),
                None,
                None,
                50,
                0,
                "en",
                RowDetail::Full,
            );
            assert_eq!(keys_list, full_list, "parity for {kind}");
        }
        let count_only =
            build_list_response(root, today, &ScopeQuery::All, None, None, None, 0, 0, "en");
        // 2 folder docs + 3 listed docs in >4 MiB file + 1 merged folder doc = 6 documents.
        assert_eq!(count_only["counts"]["documents"], 6);
        // 2 folder notes + 2 obsidian notes + 2 day_one notes + 3 listed notes in >4 MiB file + 1 merged note = 10 notes.
        assert_eq!(count_only["counts"]["notes"], 10);
    }
}
