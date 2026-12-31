// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who said an activity's lines, in the owner's words.
//!
//! The owner names one speaker for a set of the activity's transcript lines.
//! The answers go to the owner line-label store and teach no voice, and the
//! activity records an `owner:lines` edit with each line's answer token and
//! what the owner had said before. Removing that edit puts back what it
//! replaced, line by line, unless a later answer has taken the line since.
//! A line the owner had taught to someone else stops teaching them
//! (`owner_line_labels` says how); removing the edit names them again and
//! teaches nothing. The activity's edit history is the record of both; they
//! write nothing else beyond the answers, the activity and the owner's ask.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use axum::{
    body::Bytes,
    extract::{Path as RoutePath, RawQuery, State},
    http::StatusCode,
    response::Response,
};
use serde_json::{Map, Value};
use solstone_core_facets::{
    ActivityRecord, ActivityRecordStoreError, EDIT_LINES, EDIT_SPEAKER, OWNER_LINES_ACTOR,
    edit_removed,
};
use solstone_core_journal_io::is_day_key;
use solstone_core_speaker_id::owner_line_labels::{OwnerLineEntry, owner_line_entry_from_value};
use solstone_core_speaker_resolve::owner_line_labels::{
    LineRevert, LineSpeaker, OwnerLine, OwnerLineLabelError, current_owner_line_entries,
    revert_owner_line_labels_then,
};
use solstone_core_system::owner_ask::{AskedActivity, activities_over};
use solstone_core_time::{Precision, utc_z};

use super::{
    ACTOR_HEADER, ACTOR_OWNER, internal, not_asked, not_found, object_body, query_value,
    store_error, think_again_over, with_ask,
};
use crate::{Clock, http};

/// One line as a request or an edit names it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct LineKey {
    stream: String,
    segment: String,
    source: String,
    sentence_id: i64,
}

impl LineKey {
    fn from_value(value: &Value) -> Option<Self> {
        let object = value.as_object()?;
        let text = |key: &str| {
            object
                .get(key)
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        };
        let key = Self {
            stream: text("stream").filter(|stream| valid_stream(stream))?,
            segment: text("segment")
                .filter(|segment| solstone_core_journal_io::is_segment_key(segment))?,
            source: text("source")?,
            sentence_id: object.get("sentence_id")?.as_i64()?,
        };
        Some(key)
    }

    fn owner_line(&self, root: &Path, day: &str) -> OwnerLine {
        OwnerLine {
            segment_dir: segment_dir(root, day, &self.stream, &self.segment),
            source: self.source.clone(),
            sentence_id: self.sentence_id,
        }
    }
}

/// A segment's directory: `_default` stream segments sit directly under the day,
/// resolving live suffixed `<key>_*` directories when the exact folder is absent.
pub(super) fn segment_dir(root: &Path, day: &str, stream: &str, segment: &str) -> PathBuf {
    solstone_core_system::activity_state::live_segment_dir(root, day, stream, segment)
        .unwrap_or_else(|| {
            solstone_core_system::activity_state::segment_dir(root, day, stream, segment)
        })
}

fn valid_stream(stream: &str) -> bool {
    !matches!(stream, "." | "..")
        && stream
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn refused(reason_code: &str, detail: http::Detail, status: StatusCode) -> Response {
    http::error(
        reason_code,
        "journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t",
        detail,
        status,
    )
}

/// The reply for a refusal from the owner line-label store.
pub(super) fn store_refused(error: &OwnerLineLabelError) -> Response {
    let status = match error {
        OwnerLineLabelError::NoLines => StatusCode::BAD_REQUEST,
        OwnerLineLabelError::Lock(_) | OwnerLineLabelError::MergeRecoveryPending => {
            StatusCode::SERVICE_UNAVAILABLE
        }
        OwnerLineLabelError::Write(_) => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::CONFLICT,
    };
    let owned = error.clone();
    refused(
        error.reason_code(),
        http::Detail::localized(move |locale| owned.render_in(locale)),
        status,
    )
}

fn owner_only() -> Response {
    http::error(
        "activity_owner_only",
        "journal.window.facets.activities.response.error.message.only.you.can.say.who.said",
        http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs",
        ),
        StatusCode::FORBIDDEN,
    )
}

/// Keep the stream and key paired even when several devices recorded at once.
fn activity_segments(
    root: &Path,
    day: &str,
    record: &ActivityRecord,
) -> BTreeSet<(String, String)> {
    use solstone_core_system::activity_state::{ActivityRecordings, effective_activity_stream};
    let stream = effective_activity_stream(root, day, record);
    let mut recordings = ActivityRecordings::default();
    let mut pairs = BTreeSet::new();
    for key in record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if let Some(stream) = stream {
            pairs.insert((stream.to_owned(), key.to_owned()));
        } else {
            for name in recordings.unnamed_live_streams(root, day, record, key) {
                pairs.insert((name, key.to_owned()));
            }
        }
    }
    pairs
}

/// Ask the journal to think again every activity, in any facet, over the
/// lines' segments, and the day's briefing. `this` is always named.
fn ask_over(root: &Path, day: &str, this: AskedActivity, lines: &[LineKey]) -> Map<String, Value> {
    let pairs = lines
        .iter()
        .map(|line| (line.stream.clone(), line.segment.clone()))
        .collect::<BTreeSet<_>>();
    let mut activities = activities_over(root, day, &pairs).unwrap_or_else(|error| {
        log::warn!("owner lines: other activities over the lines not found: {error}");
        Vec::new()
    });
    if !activities.contains(&this) {
        activities.push(this);
    }
    think_again_over(root, day, &activities)
}

pub(super) async fn set_lines(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    if headers.get(ACTOR_HEADER).and_then(|v| v.to_str().ok()) != Some(ACTOR_OWNER) {
        return owner_only();
    }
    let facet = query_value(query.as_deref(), "facet").unwrap_or_default();
    set_lines_checked(&root, &clock, &day, &span_id, &facet, &body, || Ok(()))
}

/// Save who said the lines `body` names, then the activity's edit recording
/// it. `edit_check` runs under the activity day's lock just before the edit
/// is written; when the edit can't be written the answers are put back.
pub(super) fn set_lines_checked(
    root: &Path,
    clock: &Clock,
    day: &str,
    span_id: &str,
    facet: &str,
    body: &[u8],
    edit_check: impl FnOnce() -> Result<(), String>,
) -> Response {
    if facet.is_empty() || !is_day_key(day) {
        return not_found(span_id.to_owned());
    }
    let body = object_body(body);
    let lines = match body.get("lines").map(Value::as_array) {
        Some(Some(lines)) if lines.is_empty() => {
            return store_refused(&OwnerLineLabelError::NoLines);
        }
        Some(Some(lines)) => lines,
        _ => {
            return refused(
                "owner_line_invalid",
                http::Detail::catalog(
                    "journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of",
                ),
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let Some(lines) = lines
        .iter()
        .map(LineKey::from_value)
        .collect::<Option<BTreeSet<_>>>()
    else {
        return refused(
            "owner_line_invalid",
            http::Detail::catalog(
                "journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment",
            ),
            StatusCode::BAD_REQUEST,
        );
    };
    let lines = lines.into_iter().collect::<Vec<_>>();
    let Some(speaker) = body.get("speaker").and_then(LineSpeaker::from_tagged) else {
        return refused(
            "owner_line_speaker_invalid",
            http::Detail::catalog(
                "journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person",
            ),
            StatusCode::BAD_REQUEST,
        );
    };
    let record = match solstone_core_facets::get_activity_record(root, facet, day, span_id) {
        Ok(Some(record)) => record,
        Ok(None) | Err(ActivityRecordStoreError::MissingDayFile { .. }) => {
            return not_found(span_id.to_owned());
        }
        Err(error) => return store_error(error),
    };
    let held = activity_segments(root, day, &record);
    if let Some(line) = lines
        .iter()
        .find(|line| !held.contains(&(line.stream.clone(), line.segment.clone())))
    {
        return refused(
            "owner_line_outside_activity",
            http::Detail::with_arg(
                "journal.window.facets.activities.response.detail.segment.outside.activity",
                "segment_path",
                format!("{}/{}", line.stream, line.segment),
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    let line_targets: Vec<solstone_core_speaker_resolve::owner_line_labels::LineAnswerTarget> =
        lines
            .iter()
            .map(
                |line| solstone_core_speaker_resolve::owner_line_labels::LineAnswerTarget {
                    stream: line.stream.clone(),
                    segment: line.segment.clone(),
                    source: line.source.clone(),
                    sentence_id: line.sentence_id,
                },
            )
            .collect();
    let timestamp = utc_z(clock.now().timestamp(), Precision::Secs);
    let applied = solstone_core_speaker_resolve::owner_line_labels::apply_owner_line_answers(
        root,
        day,
        facet,
        span_id,
        &line_targets,
        &speaker,
        &timestamp,
        &Map::new(),
        &|| Ok(()),
        edit_check,
        Some(&super::request_correction_thinking),
    );
    match applied {
        Ok(applied) => {
            let ask = if applied.asked {
                Map::from_iter([("asked".to_owned(), Value::Bool(true))])
            } else if let Some(reason) = applied.ask_reason {
                Map::from_iter([
                    ("asked".to_owned(), Value::Bool(false)),
                    ("ask_reason".to_owned(), Value::String(reason)),
                ])
            } else {
                not_asked()
            };
            with_ask(applied.record, ask)
        }
        Err(solstone_core_speaker_resolve::owner_line_labels::ApplyOwnerLineAnswersError::NotFound) => {
            not_found(span_id.to_owned())
        }
        Err(solstone_core_speaker_resolve::owner_line_labels::ApplyOwnerLineAnswersError::CheckpointRefused(msg)) => {
            internal(msg)
        }
        Err(solstone_core_speaker_resolve::owner_line_labels::ApplyOwnerLineAnswersError::LineLabel(err)) => {
            store_refused(&err)
        }
        Err(solstone_core_speaker_resolve::owner_line_labels::ApplyOwnerLineAnswersError::ActivityStore(err)) => {
            store_error(err)
        }
    }
}

/// One `owner:lines` edit's lines with each line's token and prior answer.
struct LinesEdit {
    removed: bool,
    lines: BTreeMap<LineKey, (String, Option<Value>)>,
}

fn lines_edits(record: &ActivityRecord) -> Vec<Option<LinesEdit>> {
    record
        .get("edits")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .map(|edit| {
            (edit.get("actor").and_then(Value::as_str) == Some(OWNER_LINES_ACTOR)).then(|| {
                LinesEdit {
                    removed: edit_removed(edit),
                    lines: edit
                        .get(EDIT_LINES)
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(|line| {
                            let key = LineKey::from_value(line)?;
                            let set_at = line.get("set_at")?.as_str()?.to_owned();
                            let prior = line.get("prior").filter(|prior| !prior.is_null()).cloned();
                            Some((key, (set_at, prior)))
                        })
                        .collect(),
                }
            })
        })
        .collect()
}

/// Remove the `owner:lines` edit at `position` and put back its lines. `None`
/// when the activity holds no such edit there that is still in place, so the
/// ordinary removal answers instead.
#[allow(clippy::too_many_arguments)] // The fields that name the one edit removed.
pub(super) fn remove_lines_edit(
    root: &Path,
    facet: &str,
    day: &str,
    span_id: &str,
    position: usize,
    edit_timestamp: &str,
    edit_actor: &str,
    removed_at: &str,
) -> Option<Response> {
    if edit_actor != OWNER_LINES_ACTOR {
        return None;
    }
    // A lines edit is never removed without putting its lines back.
    let record = match solstone_core_facets::get_activity_record(root, facet, day, span_id) {
        Ok(Some(record)) => record,
        Ok(None) | Err(ActivityRecordStoreError::MissingDayFile { .. }) => {
            return Some(not_found(span_id.to_owned()));
        }
        Err(error) => return Some(store_error(error)),
    };
    let edit = record
        .get("edits")
        .and_then(Value::as_array)?
        .iter()
        .filter_map(Value::as_object)
        .nth(position)?;
    if edit.get("timestamp").and_then(Value::as_str) != Some(edit_timestamp)
        || edit_removed(edit)
        || !edit.get(EDIT_LINES).is_some_and(Value::is_array)
    {
        return None;
    }
    let mut edits = lines_edits(&record);
    if let Some(Some(edit)) = edits.get_mut(position) {
        edit.removed = true;
    }
    let Some(Some(target)) = edits.get(position) else {
        return None;
    };
    let mut reverts = Vec::new();
    for key in target.lines.keys() {
        let covering = edits
            .iter()
            .enumerate()
            .filter_map(|(index, edit)| {
                let edit = edit.as_ref()?;
                edit.lines.get(key).map(|line| (index, edit.removed, line))
            })
            .collect::<Vec<_>>();
        // A later edit that still stands keeps the line.
        if covering
            .iter()
            .any(|(index, removed, _)| *index > position && !removed)
        {
            continue;
        }
        let tokens = covering
            .iter()
            .filter(|(_, removed, _)| *removed)
            .map(|(_, _, (set_at, _))| set_at.clone())
            .collect::<BTreeSet<_>>();
        // The line goes back to what the oldest removed edit in the newest
        // run of removed edits found there.
        let run_start = covering
            .iter()
            .rposition(|(_, removed, _)| !removed)
            .map_or(0, |kept| kept + 1);
        let restore = match &covering[run_start].2.1 {
            Some(prior) => match owner_line_entry_from_value(prior) {
                Ok(entry) => Some(entry),
                Err(detail) => {
                    return Some(refused(
                        "owner_line_edit_unreadable",
                        http::Detail::with_arg(
                            "journal.window.facets.activities.response.detail.previous.answer.unreadable",
                            "read_error",
                            detail.to_string(),
                        ),
                        StatusCode::CONFLICT,
                    ));
                }
            },
            None => None,
        };
        reverts.push(LineRevert {
            line: key.owner_line(root, day),
            tokens,
            restore,
        });
    }
    let removed = revert_owner_line_labels_then(root, &reverts, |_| {
        match solstone_core_facets::remove_activity_edit(
            root,
            facet,
            day,
            span_id,
            position,
            edit_timestamp,
            edit_actor,
            removed_at,
        ) {
            Ok(Some(record)) => Ok(record),
            Ok(None) | Err(ActivityRecordStoreError::MissingDayFile { .. }) => {
                Err(Box::new(not_found(span_id.to_owned())))
            }
            Err(ActivityRecordStoreError::EditRefused(refusal)) => {
                Err(Box::new(super::edit_refused(refusal)))
            }
            Err(error) => Err(Box::new(store_error(error))),
        }
    });
    let record = match removed {
        Ok(Ok(record)) => record,
        Ok(Err(response)) => return Some(*response),
        Err(error) => return Some(store_refused(&error)),
    };
    let lines = target.lines.keys().cloned().collect::<Vec<_>>();
    let this = AskedActivity {
        facet: facet.to_owned(),
        activity: span_id.to_owned(),
    };
    let ask = ask_over(root, day, this, &lines);
    Some(with_ask(record, ask))
}

/// What the day view says of an `owner:lines` edit: how many lines and who.
pub(super) fn history_fields(edit: &Map<String, Value>) -> Option<(usize, Value)> {
    (edit.get("actor").and_then(Value::as_str) == Some(OWNER_LINES_ACTOR)).then(|| {
        (
            edit.get(EDIT_LINES)
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
            edit.get(EDIT_SPEAKER).cloned().unwrap_or(Value::Null),
        )
    })
}

/// Segments' current owner answers, read once each while building a view.
#[derive(Default)]
pub(super) struct Answers(BTreeMap<PathBuf, Option<Vec<OwnerLineEntry>>>);

impl Answers {
    /// Whether some `owner:lines` edit still in place on `record` has a line
    /// whose answer still carries that edit's token.
    pub(super) fn hold(&mut self, root: &Path, day: &str, record: &ActivityRecord) -> bool {
        lines_edits(record)
            .into_iter()
            .flatten()
            .filter(|edit| !edit.removed)
            .any(|edit| {
                edit.lines.iter().any(|(key, (set_at, _))| {
                    let dir = segment_dir(root, day, &key.stream, &key.segment);
                    self.0
                        .entry(dir)
                        .or_insert_with_key(|dir| current_owner_line_entries(dir).ok())
                        .as_ref()
                        .is_some_and(|entries| {
                            entries.iter().any(|entry| {
                                entry.key() == (key.source.as_str(), key.sentence_id)
                                    && entry.set_at == *set_at
                            })
                        })
                })
            })
    }
}

#[cfg(test)]
#[path = "lines_tests.rs"]
mod tests;
