// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Originals by month and device, so the owner can answer for many at once.
//!
//! The answer is still given to the existing approve and decline routes, a
//! batch at a time. What is here only reads:
//!
//! 1. [`group`] names the whole set from one read of the register, and cuts it
//!    into batches. The numbers the owner agrees to are that set's.
//! 2. [`review`] turns one batch into the review context the writers need, and
//!    only when every mark in it is still the very mark the owner agreed to.
//! 3. [`selection`] says what deleting the rows the owner ticked would do.
//!
//! A mark is named by its id and its revision together. A mark that was kept
//! and then offered again has the same id, and is a new question.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use axum::{
    Json,
    body::Bytes,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_journal_io::JournalRoot;
use solstone_core_retention::marks::{Mark, MarkId, MarkState};
use solstone_core_retention::original_trash::{erase_after_days, of_policy_marks};
use solstone_core_retention::remove_marked::reviewed_files;
use solstone_core_retention::review_context::{ReviewRefusal, load_at_root, read_review_context};

use super::{
    LIST_REGISTER_UNAVAILABLE, LIST_REVIEW_TOO_LARGE, MAX_REVIEW_CONTEXT_BYTES, OUTCOME_UNKNOWN,
    REQUEST_INVALID, REQUEST_TOO_LARGE, REVIEW_PAGE_SIZE, action_context, listed_marks,
    project_mark, request_response, uncached,
};

const GROUP_READY: &str = "group.ready";
const REVIEW_READY: &str = "review.ready";
const REVIEW_CHANGED: &str = "review.changed";
const SELECTION_READY: &str = "selection.ready";

/// One month and device, as a row above the list.
#[derive(Debug, Eq, PartialEq, Serialize)]
pub(super) struct Group {
    month: String,
    device: String,
    /// Distinct files, and their size.
    originals: usize,
    bytes: u64,
    /// Rows a deletion left unfinished. They are no part of the numbers above
    /// or of an answer for the group: each needs a look by itself.
    failed: usize,
}

pub(super) fn holds(month: &str, device: &str, mark: &Mark) -> bool {
    mark.target.day.get(..6) == Some(month) && mark.target.stream == device
}

/// The groups of `listed`, newest month first.
pub(super) fn groups(listed: &[&Mark]) -> Vec<Group> {
    let mut by_group = BTreeMap::<(Reverse<&str>, &str), Vec<&Mark>>::new();
    for mark in listed {
        if let Some(month) = mark.target.day.get(..6) {
            by_group
                .entry((Reverse(month), &mark.target.stream))
                .or_default()
                .push(mark);
        }
    }
    by_group
        .into_iter()
        .map(|((Reverse(month), device), marks)| {
            let (failed, segments) = by_segment(&marks);
            let files = segments
                .values()
                .map(|marks| Files::of(marks))
                .fold(Files::default(), Files::and);
            Group {
                month: month.to_owned(),
                device: device.to_owned(),
                originals: files.to_trash.len() + files.permanent.len(),
                bytes: total(&files.to_trash).saturating_add(total(&files.permanent)),
                failed,
            }
        })
        .collect()
}

/// What is waiting in each segment, newest first, and how many rows a deletion
/// left unfinished.
type Segments<'m> = BTreeMap<(Reverse<&'m str>, Reverse<&'m str>), Vec<&'m Mark>>;

fn by_segment<'m>(marks: &[&'m Mark]) -> (usize, Segments<'m>) {
    let mut failed = 0;
    let mut segments = Segments::new();
    for mark in marks {
        if mark.state == MarkState::Marked {
            segments
                .entry((Reverse(&mark.target.day), Reverse(&mark.target.dir)))
                .or_default()
                .push(mark);
        } else {
            failed += 1;
        }
    }
    (failed, segments)
}

/// The distinct files a set of marks names, by where an approval of that same
/// set puts them. Two marks can name one file.
#[derive(Debug, Default, Eq, PartialEq)]
struct Files {
    to_trash: BTreeMap<String, u64>,
    permanent: BTreeMap<String, u64>,
}

impl Files {
    /// `marks` must hold every mark of the set for each segment it touches: a
    /// file a backup mark also names isn't kept in the trash.
    fn of(marks: &[&Mark]) -> Self {
        // The removal's own rule for what the trash keeps, not a copy of it.
        let trashed = of_policy_marks(marks.iter().copied())
            .into_iter()
            .flat_map(|release| release.paths)
            .collect::<BTreeSet<_>>();
        let mut sizes = BTreeMap::<String, u64>::new();
        for mark in marks {
            if let Some(offer) = &mark.offload {
                sizes.extend(
                    reviewed_files(mark)
                        .into_iter()
                        .zip(offer.proof.files.iter().map(|file| file.bytes)),
                );
            }
        }
        for mark in marks.iter().filter(|mark| mark.offload.is_none()) {
            let paths = reviewed_files(mark);
            // This mark has one size for all its files. What the files already
            // sized don't account for goes to the first of the others.
            let sized = paths
                .iter()
                .filter_map(|path| sizes.get(path))
                .fold(0_u64, |sum, bytes| sum.saturating_add(*bytes));
            let mut rest = mark.proposal.bytes.saturating_sub(sized);
            for path in paths {
                sizes
                    .entry(path)
                    .or_insert_with(|| std::mem::take(&mut rest));
            }
        }
        let (to_trash, permanent) = sizes
            .into_iter()
            .partition(|(path, _)| trashed.contains(path));
        Self {
            to_trash,
            permanent,
        }
    }

    fn and(mut self, more: Self) -> Self {
        self.to_trash.extend(more.to_trash);
        self.permanent.extend(more.permanent);
        self
    }
}

fn total(files: &BTreeMap<String, u64>) -> u64 {
    files
        .values()
        .fold(0, |sum, bytes| sum.saturating_add(*bytes))
}

fn count_and_bytes(files: &BTreeMap<String, u64>) -> Value {
    json!({"count": files.len(), "bytes": total(files)})
}

#[derive(Deserialize)]
pub struct GroupQuery {
    month: String,
    device: String,
}

/// The whole of one group as it stands now, for the owner to answer once.
pub async fn group(
    State(journal_root): State<PathBuf>,
    Query(query): Query<GroupQuery>,
) -> Response {
    answered(
        tokio::task::spawn_blocking(move || agreed_set(&journal_root, &query.month, &query.device))
            .await,
    )
}

/// Batches being cut: each goes to the writers whole or not at all.
#[derive(Default)]
struct Batch<'m> {
    marks: Vec<&'m Mark>,
    bytes: usize,
    repository: Option<&'m str>,
}

fn agreed_set(journal_root: &Path, month: &str, device: &str) -> Result<Value, &'static str> {
    let root = JournalRoot::open(journal_root).map_err(|_| LIST_REGISTER_UNAVAILABLE)?;
    let register = load_at_root(&root).map_err(|_| LIST_REGISTER_UNAVAILABLE)?;
    let observation = root.identity().observation_id();
    let mut marks = listed_marks(&root, &register);
    marks.retain(|mark| holds(month, device, mark));
    let (failed, segments) = by_segment(&marks);
    // What the context holds besides its marks.
    let room = MAX_REVIEW_CONTEXT_BYTES.saturating_sub(observation.len() + 64);

    let mut files = Files::default();
    let mut batches = Vec::<Batch<'_>>::new();
    let mut left_out = Vec::new();
    let (mut policy, mut backup) = (false, false);
    for marks in segments.into_values() {
        let offers = || marks.iter().filter_map(|mark| mark.offload.as_ref());
        let repositories = offers()
            .map(|offer| offer.proof.repository_id.as_str())
            .collect::<BTreeSet<_>>();
        let mut bytes = 0_usize;
        for mark in &marks {
            let mark = serde_json::to_vec(mark).map_err(|_| OUTCOME_UNKNOWN)?;
            bytes = bytes.saturating_add(mark.len() + 1);
        }
        // One approval proves one repository.
        if marks.len() > REVIEW_PAGE_SIZE || bytes > room || repositories.len() > 1 {
            left_out.extend(
                marks
                    .iter()
                    .filter_map(|mark| project_mark((*mark).clone())),
            );
            continue;
        }
        let repository = repositories.first().copied();
        policy |= marks.iter().any(|mark| mark.offload.is_none());
        backup |= repository.is_some();
        files = files.and(Files::of(&marks));
        let fits = batches.last().is_some_and(|batch| {
            batch.marks.len() + marks.len() <= REVIEW_PAGE_SIZE
                && batch.bytes + bytes <= room
                && (repository.is_none()
                    || batch.repository.is_none()
                    || batch.repository == repository)
        });
        if !fits {
            batches.push(Batch::default());
        }
        if let Some(batch) = batches.last_mut() {
            batch.marks.extend(marks);
            batch.bytes += bytes;
            batch.repository = batch.repository.or(repository);
        }
    }
    let batches = batches
        .into_iter()
        .map(|batch| {
            batch
                .marks
                .into_iter()
                .map(|mark| {
                    // The day and folder name the recording, for a page that
                    // has to say where it stopped.
                    Some(json!({
                        "id": mark.id,
                        "revision": mark.revision()?,
                        "day": mark.target.day,
                        "dir": mark.target.dir,
                    }))
                })
                .collect::<Option<Vec<_>>>()
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(OUTCOME_UNKNOWN)?;
    Ok(json!({
        "state": GROUP_READY,
        "trash_days": erase_after_days(journal_root),
        "to_trash": count_and_bytes(&files.to_trash),
        "permanent": count_and_bytes(&files.permanent),
        "policy": policy,
        "backup": backup,
        "batches": batches,
        "left_out": left_out,
        "failed": failed,
    }))
}

/// One mark the owner agreed to.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Agreed {
    id: String,
    revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batched {
    marks: Vec<Agreed>,
}

/// The review context for exactly one batch, or which of its marks changed.
/// ⛔ A batch with anything changed gets no context at all.
pub async fn review(
    State(journal_root): State<PathBuf>,
    body: Result<Bytes, axum::extract::rejection::BytesRejection>,
) -> Response {
    let batch = match agreed_batch(body) {
        Ok(batch) => batch,
        Err((status, state)) => return uncached(request_response(status, state)),
    };
    answered(tokio::task::spawn_blocking(move || review_batch(&journal_root, &batch)).await)
}

fn agreed_batch(
    body: Result<Bytes, axum::extract::rejection::BytesRejection>,
) -> Result<Vec<(MarkId, String)>, (StatusCode, &'static str)> {
    const INVALID: (StatusCode, &str) = (StatusCode::BAD_REQUEST, REQUEST_INVALID);
    const TOO_LARGE: (StatusCode, &str) = (StatusCode::PAYLOAD_TOO_LARGE, REQUEST_TOO_LARGE);
    let body = body.map_err(|error| {
        if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
            TOO_LARGE
        } else {
            INVALID
        }
    })?;
    let request: Batched = serde_json::from_slice(&body).map_err(|_| INVALID)?;
    if request.marks.len() > REVIEW_PAGE_SIZE {
        return Err(TOO_LARGE);
    }
    if request.marks.is_empty() {
        return Err(INVALID);
    }
    request
        .marks
        .into_iter()
        .map(|mark| Some((MarkId::parse(&mark.id)?, mark.revision)))
        .collect::<Option<Vec<_>>>()
        .ok_or(INVALID)
}

fn review_batch(journal_root: &Path, batch: &[(MarkId, String)]) -> Result<Value, &'static str> {
    let root = JournalRoot::open(journal_root).map_err(|_| LIST_REGISTER_UNAVAILABLE)?;
    let changed = |ids: Vec<&MarkId>| json!({"state": REVIEW_CHANGED, "changed": ids});
    let register = load_at_root(&root).map_err(|_| LIST_REGISTER_UNAVAILABLE)?;
    let gone = batch
        .iter()
        .filter(|(id, revision)| !is_agreed(register.marks.get(id), revision))
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    if !gone.is_empty() {
        return Ok(changed(gone));
    }
    let ids = batch.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
    // The context is a read of its own, so it is held to the same question.
    let context = match read_review_context(&root, &ids) {
        Ok(context) => context,
        Err(ReviewRefusal::Missing { id }) => return Ok(changed(vec![&id])),
        Err(ReviewRefusal::Duplicate) => return Err(REQUEST_INVALID),
        Err(_) => return Err(LIST_REGISTER_UNAVAILABLE),
    };
    let gone = batch
        .iter()
        .zip(context.marks())
        .filter(|((id, revision), mark)| *id != mark.id || !is_agreed(Some(mark), revision))
        .map(|((id, _), _)| id)
        .collect::<Vec<_>>();
    if !gone.is_empty() || context.marks().len() != batch.len() {
        return Ok(changed(gone));
    }
    let serialized = serde_json::to_string(&context).map_err(|_| OUTCOME_UNKNOWN)?;
    if serialized.len() > MAX_REVIEW_CONTEXT_BYTES {
        return Err(LIST_REVIEW_TOO_LARGE);
    }
    let files = Files::of(&context.marks().iter().collect::<Vec<_>>());
    Ok(json!({
        "state": REVIEW_READY,
        "review_context": serialized,
        "trash_days": erase_after_days(journal_root),
        // What a report must account for, file by file, before the next batch.
        "to_trash": files.to_trash.keys().collect::<Vec<_>>(),
        "permanent": files.permanent.keys().collect::<Vec<_>>(),
    }))
}

fn is_agreed(mark: Option<&Mark>, revision: &str) -> bool {
    mark.is_some_and(|mark| {
        mark.state == MarkState::Marked && mark.revision().as_deref() == Some(revision)
    })
}

/// Where deleting exactly the rows the owner ticked puts their files. Two rows
/// can name one file, so no sum over the rows says it.
///
/// It takes the body an approval of those rows takes, and answers from that
/// alone. The register is not read, so the dialog and the approval are about
/// the same marks, and it is the approval that refuses any that have changed.
pub async fn selection(body: Result<Bytes, axum::extract::rejection::BytesRejection>) -> Response {
    let context = match action_context(body) {
        Ok(context) => context,
        Err((status, state)) => return uncached(request_response(status, state)),
    };
    let files = Files::of(&context.marks().iter().collect::<Vec<_>>());
    uncached(
        Json(json!({
            "state": SELECTION_READY,
            "to_trash": files.to_trash.len(),
            "permanent": files.permanent.len(),
        }))
        .into_response(),
    )
}

fn answered(result: Result<Result<Value, &'static str>, tokio::task::JoinError>) -> Response {
    let answer = match result {
        Ok(Ok(answer)) => answer,
        Ok(Err(state)) => json!({"state": state}),
        Err(_) => json!({"state": OUTCOME_UNKNOWN}),
    };
    uncached(Json(answer).into_response())
}

#[cfg(test)]
mod tests;
