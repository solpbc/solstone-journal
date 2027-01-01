// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner-directed recording delete: the recording moves to the trash at once.
//!
//! The trash is the hold: a recording leaves the journal the moment the owner
//! confirms, and waits in the trash until its erase date, or is erased now when
//! the owner asks. Agent memories are recordings on their own stream, and the
//! agents page deletes them through this route.

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path as RoutePath, State};
use axum::http::header::USER_AGENT;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{ENGLISH, response_locale, strings, text},
};
use solstone_core_indexer_store::RetentionIndex;
use solstone_core_journal_io::is_segment_key;
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_retention::Target;
use solstone_core_retention::recording_trash::Recordings;
use solstone_core_retention::tombstone::TOMBSTONE_NAME;
use solstone_core_trash::{OriginalsWithin, TrashError};

use crate::day::valid_day;
use crate::{AppState, legacy_error_response};

/// Agent memories are segments on their own stream.
const AGENT_MEMORY_STREAM_PREFIX: &str = "agent-memory-";

/// What the owner asked for beyond the move to the trash.
#[derive(Debug, Default, serde::Deserialize)]
struct DeleteBody {
    /// Erase it now rather than leave it in the trash.
    #[serde(default)]
    erase: bool,
    /// And remove it from the backups too, as the owner chose with erase now.
    #[serde(default)]
    backups: bool,
}

pub(crate) async fn delete_segment(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath((day, stream, key)): RoutePath<(String, String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_day(&day) {
        return invalid_day(locale);
    }
    if !is_segment_key(&key) {
        return invalid_segment(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.segment.key.format",
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    if !valid_stream(&stream) {
        return invalid_segment(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.stream.format",
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    let request: DeleteBody = if body.iter().all(u8::is_ascii_whitespace) {
        DeleteBody::default()
    } else {
        match serde_json::from_slice(&body) {
            Ok(request) => request,
            Err(_) => {
                return legacy_error_response(
                    "invalid_request",
                    text(
                        locale,
                        "journal.window.transcripts.response.error.that.delete.couldn.t.be.read",
                    ),
                    text(
                        locale,
                        "journal.window.transcripts.response.detail.invalid.delete.body",
                    ),
                    StatusCode::BAD_REQUEST,
                );
            }
        }
    };
    let segment_dir =
        crate::segment_media::physical_segment_dir(&state.journal_root, &day, &stream, &key);
    if !segment_dir.is_dir() || is_tombstone_only(&segment_dir) {
        return invalid_segment(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.segment.not.found",
            ),
            StatusCode::NOT_FOUND,
        );
    }
    let page = page_of(&stream);
    let surface = Surface::of_request(
        page,
        headers
            .get(USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    );
    let root = state.journal_root.clone();
    let erase = request.erase;
    let backups = request.backups;
    let outcome = tokio::task::spawn_blocking(move || {
        trash_recording(&root, day, stream, key, page, surface, erase, backups)
    })
    .await;
    match outcome {
        Ok(Ok(Trashed {
            key,
            id,
            erase_at,
            erased,
            import,
            search,
        })) => {
            let mut answer = match (erase, erased) {
                (true, true) => json!({"success": true, "deleted": key, "erased": true}),
                // In the trash, but the erase the owner asked for was refused:
                // say where it is.
                (true, false) => json!({
                    "success": true,
                    "deleted": key,
                    "erased": false,
                    "erase_failed": true,
                    "trash": {"id": id, "erase_at": erase_at},
                }),
                (false, _) => json!({
                    "success": true,
                    "deleted": key,
                    "trash": {"id": id, "erase_at": erase_at},
                }),
            };
            if let Some(import) = import {
                answer["import"] = json!(import);
            }
            answer["search"] = json!(search);
            Json(answer).into_response()
        }
        Ok(Err(error)) => trash_error(locale, &error),
        Err(_) => legacy_error_response(
            "segment_delete_failed",
            text(
                locale,
                "journal.window.transcripts.response.error.your.journal.couldn.t.finish.that",
            ),
            text(
                locale,
                "journal.window.transcripts.response.detail.the.delete.task.stopped",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

/// The most segments one set may hold.
const SET_LIMIT: usize = 500;

#[derive(Debug, serde::Deserialize)]
struct SetBody {
    segments: Vec<SetSegment>,
    #[serde(default)]
    erase: bool,
    #[serde(default)]
    backups: bool,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize, PartialEq, Eq)]
struct SetSegment {
    day: String,
    stream: String,
    key: String,
}

impl SetSegment {
    /// Its journal-relative path.
    fn rel(&self) -> String {
        solstone_core_retention::layout::segment_rel(&self.day, &self.stream, &self.key)
    }
}

/// Whether `segments` name a set one request may ask for.
fn is_set(segments: &[SetSegment]) -> bool {
    !segments.is_empty()
        && segments.len() <= SET_LIMIT
        && segments.iter().all(|segment| {
            valid_day(&segment.day) && valid_stream(&segment.stream) && is_segment_key(&segment.key)
        })
}

/// The segments a set delete from `page` takes, each once, and those that
/// aren't there to take.
fn there(root: &Path, page: Page, segments: Vec<SetSegment>) -> (Vec<SetSegment>, Vec<SetSegment>) {
    let mut seen = Vec::new();
    for segment in segments {
        if !seen.contains(&segment) {
            seen.push(segment);
        }
    }
    seen.into_iter().partition(|segment| {
        let dir = crate::segment_media::physical_segment_dir(
            root,
            &segment.day,
            &segment.stream,
            &segment.key,
        );
        page_of(&segment.stream) == page && dir.is_dir() && !is_tombstone_only(&dir)
    })
}

/// A segment as the thing a delete from `page` moves.
fn chosen(page: Page, segment: &SetSegment) -> solstone_core_trash::Chosen {
    let unit = if page == Page::Agents {
        Unit::Memory {
            day: segment.day.clone(),
            segment: segment.key.clone(),
        }
    } else {
        Unit::Segment {
            day: segment.day.clone(),
            stream: segment.stream.clone(),
            segment: segment.key.clone(),
        }
    };
    solstone_core_trash::Chosen {
        unit,
        paths: vec![segment.rel()],
        label: None,
    }
}

/// Move a set of segments to the trash under one confirmation, each as its
/// own thing. One refused never stops the rest; a stop part-way through
/// finishes when the journal starts again.
pub(crate) async fn delete_segments(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let locale = response_locale(selected_locale);
    let Ok(request) = serde_json::from_slice::<SetBody>(&body) else {
        return legacy_error_response(
            "invalid_request",
            text(
                locale,
                "journal.window.transcripts.response.error.that.delete.couldn.t.be.read",
            ),
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.delete.body",
            ),
            StatusCode::BAD_REQUEST,
        );
    };
    if !is_set(&request.segments) {
        return invalid_segment(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.segment.in.the.set",
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    let user_agent = headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let root = state.journal_root.clone();
    let outcome = tokio::task::spawn_blocking(move || {
        // One set is one page's: memories from the agents page, recordings
        // from the transcripts page.
        let page = request
            .segments
            .first()
            .map_or(Page::Transcripts, |segment| page_of(&segment.stream));
        let surface = Surface::of_request(page, user_agent.as_deref());
        let action = if page == Page::Agents {
            Action::MemoryDelete
        } else {
            Action::SegmentDelete
        };
        let (order, missing) = there(&root, page, request.segments);
        let mut failed: Vec<serde_json::Value> = missing
            .into_iter()
            .map(|segment| json!({"segment": segment, "key": "other", "reason": set_missing(locale)}))
            .collect();
        let chosen: Vec<_> = order.iter().map(|segment| chosen(page, segment)).collect();
        let mut done = Vec::new();
        if !chosen.is_empty() {
            // An import whose every remaining segment is in the set goes whole,
            // as one item; each of its segments answers with it.
            let choices = solstone_core_import::segment_trash::choose(&root, chosen);
            let covers: Vec<(Vec<usize>, Option<String>)> = choices
                .iter()
                .map(|choice| (choice.covers.clone(), choice.import.clone()))
                .collect();
            let results = solstone_core_import::trash_kinds::with_kinds(&root, |kinds| {
                solstone_core_trash::detach_set_with(
                    &root,
                    kinds,
                    choices.into_iter().map(|choice| choice.chosen).collect(),
                    action,
                    surface,
                    request.erase,
                    request.backups,
                )
            })?;
            for ((covered, import), result) in covers.into_iter().zip(results) {
                for index in covered {
                    let Some(segment) = order.get(index) else {
                        continue;
                    };
                    match &result {
                        solstone_core_trash::SetResult::Moved { item, erased } => {
                            let mut row = json!({
                                "segment": segment,
                                "trash": {"id": item.id, "erase_at": item.erase_at},
                                "erased": erased,
                            });
                            if let Some(import) = &import {
                                row["import"] = json!(import);
                            }
                            done.push(row);
                        }
                        solstone_core_trash::SetResult::Refused(error) => failed.push(json!({
                            "segment": segment,
                            "key": solstone_core_import::import_trash::failure_key(error),
                            "reason": set_reason(locale, error),
                        })),
                    }
                }
            }
        }
        Ok::<_, TrashError>(json!({"done": done, "failed": failed}))
    })
    .await;
    match outcome {
        Ok(Ok(payload)) => Json(payload).into_response(),
        Ok(Err(error)) => trash_error(locale, &error),
        Err(_) => legacy_error_response(
            "segment_delete_failed",
            text(
                locale,
                "journal.window.transcripts.response.error.your.journal.couldn.t.finish.that",
            ),
            text(
                locale,
                "journal.window.transcripts.response.detail.the.delete.task.stopped",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[derive(Debug, serde::Deserialize)]
struct PreviewBody {
    segments: Vec<SetSegment>,
}

/// What deleting these segments would do to the imports that made them, for
/// the delete dialog: which it takes whole with their uploads, and which it
/// leaves. Reads only.
pub(crate) async fn preview_imports(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(selected_locale);
    let Ok(request) = serde_json::from_slice::<PreviewBody>(&body) else {
        return invalid_segment(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.segment.in.the.set",
            ),
            StatusCode::BAD_REQUEST,
        );
    };
    if !is_set(&request.segments) {
        return invalid_segment(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.invalid.segment.in.the.set",
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    let root = state.journal_root.clone();
    let outcome = tokio::task::spawn_blocking(move || {
        let paths: Vec<String> = request.segments.iter().map(SetSegment::rel).collect();
        let imports=solstone_core_import::segment_trash::preview(&root, &paths);
        let mut response=json!({"imports":imports});
        let mut items=Vec::new();
        for (segment, path) in request.segments.iter().zip(paths) {
            if let Ok(directory)=solstone_core_journal_io::paths::contained_path(&root,&path)
                && let Ok(entries)=std::fs::read_dir(directory)
                && let Some(relative)=path.strip_prefix("chronicle/") {
                let mut conversation_items=entries.filter_map(Result::ok).filter_map(|entry| {
                    solstone_core_format::content::conversation::conversation_item(&root,relative,entry.file_name().to_str()?)
                }).collect::<Vec<_>>();
                conversation_items.sort_by(|l,r|l.file.cmp(&r.file));
                if !conversation_items.is_empty() {
                    items.push(json!({"day":segment.day,"stream":segment.stream,"key":segment.key,"conversation_items":conversation_items}));
                }
            }
        }
        if !items.is_empty(){ response["segments"]=json!(items); }
        response
    })
    .await;
    match outcome {
        Ok(payload) => Json(payload).into_response(),
        Err(_) => legacy_error_response(
            "segment_preview_failed",
            text(
                locale,
                "journal.window.transcripts.response.error.your.journal.couldn.t.read.what",
            ),
            text(
                locale,
                "journal.window.transcripts.response.detail.the.preview.task.stopped",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

/// What erasing these segments now does with originals of theirs that wait in
/// the trash, for the delete dialog. Reads only.
pub(crate) async fn segments_originals(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(selected_locale);
    let segments = match serde_json::from_slice::<PreviewBody>(&body) {
        Ok(request) if is_set(&request.segments) => request.segments,
        _ => {
            return invalid_segment(
                locale,
                text(
                    locale,
                    "journal.window.transcripts.response.detail.invalid.segment.in.the.set",
                ),
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let root = state.journal_root.clone();
    originals_answer(locale, move || {
        let page = segments
            .first()
            .map_or(Page::Transcripts, |segment| page_of(&segment.stream));
        let (order, _) = there(&root, page, segments);
        let chosen = order.iter().map(|segment| chosen(page, segment)).collect();
        solstone_core_import::segment_trash::originals(&root, chosen)
    })
    .await
}

/// Answer what an erase does with originals waiting in the trash, or why that
/// can't be told: the dialog keeps the erase off until it can.
pub(crate) async fn originals_answer(
    locale: &str,
    read: impl FnOnce() -> Result<OriginalsWithin, TrashError> + Send + 'static,
) -> Response {
    let detail = match tokio::task::spawn_blocking(read).await {
        Ok(Ok(originals)) => return Json(originals).into_response(),
        Ok(Err(error)) => error.cause(),
        Err(_) => text(
            locale,
            "journal.window.transcripts.response.detail.the.preview.task.stopped",
        ),
    };
    legacy_error_response(
        "originals_unchecked",
        text(
            locale,
            "journal.window.transcripts.response.error.your.journal.couldn.t.read.what",
        ),
        detail,
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}

/// Why one segment of a set didn't move, in words the owner can read.
fn set_missing(locale: &str) -> String {
    text(
        locale,
        "journal.window.transcripts.response.set.member.missing",
    )
}

fn set_reason(locale: &str, error: &TrashError) -> String {
    match error {
        TrashError::Missing(_) | TrashError::NotInTrash => set_missing(locale),
        TrashError::Held(reason) => strings(
            locale,
            "journal.window.transcripts.response.set.member.held",
            [("reason", &held_reason(locale, reason))],
        ),
        _ => text(
            locale,
            "journal.window.transcripts.response.set.member.failed",
        ),
    }
}

/// A hold's reason as the owner reads it. The busy journal's is put in their
/// language, without its closing mark: the sentences it goes into bring their
/// own. Other holds stay as they were written.
fn held_reason<'a>(locale: &str, reason: &'a str) -> Cow<'a, str> {
    if solstone_core_retention::door::is_journal_busy(reason) {
        Cow::Owned(journal_busy_reason(locale))
    } else {
        Cow::Borrowed(reason)
    }
}

fn journal_busy_reason(locale: &str) -> String {
    let id = solstone_core_retention::door::JOURNAL_BUSY_COPY;
    solstone_core_cli_copy::try_render_for(locale, id, &[])
        .unwrap_or_else(|| solstone_core_cli_copy::render_for(ENGLISH, id, &[]))
        .trim_end_matches(['.', '।', '。', '။'])
        .to_owned()
}

/// Why a range left something behind, when another job has the journal.
pub(crate) fn journal_busy_sentence(locale: &str) -> String {
    strings(
        locale,
        "journal.window.transcripts.response.set.member.held",
        [("reason", &journal_busy_reason(locale))],
    )
}

struct Trashed {
    key: String,
    id: String,
    erase_at: String,
    erased: bool,
    /// The import the segment was the last of, which went whole.
    import: Option<String>,
    /// Whether search is up to date for what was made from it, or queued.
    search: solstone_core_import::made_from::SearchNow,
}

#[allow(clippy::too_many_arguments, reason = "the owner act's every part")]
fn trash_recording(
    root: &Path,
    day: String,
    stream: String,
    key: String,
    page: Page,
    surface: Surface,
    erase: bool,
    backups: bool,
) -> Result<Trashed, TrashError> {
    let (action, unit) = if page == Page::Agents {
        (
            Action::MemoryDelete,
            Unit::Memory {
                day: day.clone(),
                segment: key.clone(),
            },
        )
    } else {
        (
            Action::SegmentDelete,
            Unit::Segment {
                day: day.clone(),
                stream: stream.clone(),
                segment: key.clone(),
            },
        )
    };
    let index = RetentionIndex::new(root);
    let made = solstone_core_import::made_from::MadeFromIt::new();
    let target = Target {
        day,
        stream,
        dir: key.clone(),
    };
    // A memory is a recording alone; a segment can be the last of an import,
    // which then goes whole.
    let moved = if page == Page::Agents {
        Recordings::new(&index, &made)
            .trash(root, &target, unit, action, surface)
            .map(|item| (item, None))
    } else {
        solstone_core_import::segment_trash::trash_segment(
            root,
            &index,
            &made,
            unit,
            solstone_core_retention::layout::segment_rel(&target.day, &target.stream, &target.dir),
            action,
            surface,
        )
    };
    let (item, import) = match moved {
        Ok(moved) => moved,
        // It left the journal and is in the trash; a step after the move
        // failed, and the trash's sweep finishes it. Not erased now.
        Err(TrashError::Unfinished(id)) => {
            let erase_at = solstone_core_trash::item(root, &id)?
                .map(|item| item.erase_at)
                .unwrap_or_default();
            return Ok(Trashed {
                key,
                id,
                erase_at,
                erased: false,
                import: None,
                search: made.refresh_search(root),
            });
        }
        Err(error) => return Err(error),
    };
    let erased = erase
        && match solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            let id = &item.id;
            solstone_core_import::trash_kinds::erased(
                root,
                id,
                solstone_core_trash::erase_with(root, kinds, id, action, surface, None, backups),
            )
        }) {
            Ok(()) => true,
            Err(error) => {
                log::warn!("trash item {}: erase now was refused: {error}", item.id);
                false
            }
        };
    Ok(Trashed {
        key,
        id: item.id,
        erase_at: item.erase_at,
        erased,
        import,
        // Its holds are released: search may wait for its writer now.
        search: made.refresh_search(root),
    })
}

fn trash_error(locale: &str, error: &TrashError) -> Response {
    match error {
        TrashError::Missing(_) | TrashError::NotInTrash => invalid_segment(
            locale,
            text(
                locale,
                "journal.window.transcripts.response.detail.segment.not.found",
            ),
            StatusCode::NOT_FOUND,
        ),
        // `key` tells the page which of its own notes says why, as it does for a set.
        TrashError::Held(reason) => (
            StatusCode::CONFLICT,
            Json(json!({
                "error": strings(
                    locale,
                    "journal.window.transcripts.response.error.reason.nothing.was.deleted",
                    [("reason", &held_reason(locale, reason))],
                ),
                "reason_code": "segment_delete_held",
                "detail": reason,
                "key": solstone_core_import::import_trash::failure_key(error),
            })),
        )
            .into_response(),
        error => legacy_error_response(
            "segment_delete_failed",
            text(
                locale,
                "journal.window.transcripts.response.error.your.journal.couldn.t.move.that",
            ),
            error.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

fn page_of(stream: &str) -> Page {
    if stream.starts_with(AGENT_MEMORY_STREAM_PREFIX) {
        Page::Agents
    } else {
        Page::Transcripts
    }
}

/// A segment that holds only its tombstone was deleted before.
fn is_tombstone_only(path: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(path) else {
        return false;
    };
    let mut count = 0;
    for entry in entries {
        let Ok(entry) = entry else {
            return false;
        };
        if entry.file_name() == TOMBSTONE_NAME {
            count += 1;
        } else {
            return false;
        }
    }
    count == 1
}

/// Finish trash steps a stop interrupted and erase what has waited its days.
/// Runs when the journal's web app starts; the maintenance schedule runs it
/// hourly.
pub(crate) fn sweep_trash(journal_root: &Path) {
    // Unit route fixtures must finish startup before staging the next trash
    // operation. Integration tests still exercise the production thread.
    #[cfg(test)]
    finish_trash_sweep(journal_root);

    #[cfg(not(test))]
    start_trash_sweep(journal_root);
}

#[cfg(not(test))]
fn start_trash_sweep(journal_root: &Path) {
    // Off the request path: after a long time away, erasing what fell due can
    // take a while, and the pages need not wait for it.
    let journal_root = journal_root.to_path_buf();
    let spawned = std::thread::Builder::new()
        .name("trash-sweep".to_owned())
        .spawn(move || {
            finish_trash_sweep(&journal_root);
        });
    if let Err(error) = spawned {
        log::warn!("trash: the start-up sweep did not start: {error}");
    }
}

fn finish_trash_sweep(journal_root: &Path) {
    let swept = solstone_core_import::trash_kinds::sweep(journal_root, jiff::Timestamp::now());
    for failure in &swept.failed {
        log::warn!("trash: {failure}");
    }
}

pub(crate) fn valid_stream(value: &str) -> bool {
    if value == solstone_core_journal_io::DEFAULT_STREAM {
        return true;
    }
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

fn invalid_day(locale: &str) -> Response {
    legacy_error_response(
        "invalid_day",
        text(
            locale,
            "journal.window.transcripts.response.error.that.day.couldn.t.be.used",
        ),
        text(
            locale,
            "journal.window.transcripts.response.detail.invalid.day.format",
        ),
        StatusCode::BAD_REQUEST,
    )
}

fn invalid_segment(locale: &str, detail: String, status: StatusCode) -> Response {
    legacy_error_response(
        "invalid_segment_or_stream",
        text(
            locale,
            "journal.window.transcripts.response.error.that.segment.or.stream.couldn.t",
        ),
        detail,
        status,
    )
}

#[cfg(test)]
mod busy_reason_tests {
    use super::*;

    #[test]
    fn the_busy_reason_is_in_the_readers_language_with_one_closing_mark() {
        let english = journal_busy_sentence(ENGLISH);
        for locale in ["de", "hi", "ja", "my", "zh-Hans"] {
            // Without the unseen marks around the filled part, which would hide a pair.
            let said = journal_busy_sentence(locale).replace(['\u{2068}', '\u{2069}'], "");
            assert_ne!(said, english, "{locale}");
            for doubled in ["..", "।।", "。。", "။။"] {
                assert!(!said.contains(doubled), "{locale}: {said}");
            }
        }
        // Any other hold is said as it was written.
        let other = "couldn't hold your journal for this; try again";
        assert_eq!(held_reason("de", other), other);
    }
}
