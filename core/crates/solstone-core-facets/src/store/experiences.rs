// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable single-lock JSONL storage and owner-hold mutations for facet-scoped
//! Experiences under `facets/<facet>/experiences/<YYYYMMDD>.jsonl`.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use jiff::Span;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::experiences::{
    ActivityRef, ExperienceCut, ExperienceMoment, ExperienceRecord, JournalAddition,
    MembershipSource, OwnerEditRevisions, OwnerHolds,
};
use solstone_core_format::segment::is_date_key;
use solstone_core_journal_io::durability::{ArtifactId, artifact};
use solstone_core_journal_io::{
    AtomicWriteOptions, LockError, LockOptions, PathError, ReadError, atomic_replace,
    contained_path, hold_lock, read_text,
};
use solstone_core_segment::{GoneSegments, effective_activity_stream};

use super::activity_records::{
    EDIT_BEFORE, EDIT_SET, load_activity_records, load_activity_records_readable,
    load_activity_records_strict,
};
use super::declaration::{
    FacetIdentityError, observe_facet_write_identity, require_observed_facet_write_identity,
};
use super::error::FacetStoreError;
use super::paths::{FacetContentKind, content_file_path, experiences_dir};
use super::publication;

mod days;
mod joined;
mod merge;
mod moments;
mod restore;
mod shared;

pub use days::ExperienceDays;
use days::named_days;
pub use joined::JoinedActivity;
pub use merge::ReturningActivities;
pub use moments::moment_taken_out;
pub use restore::{ExperienceLosses, drop_unwritten_words, restore_experiences_snapshot};
pub use shared::{SharesMove, activity_shares_lock, experience_shares_lock};
use shared::{rename_facet, shares_of_day};

/// Errors returned by Experience store reads and mutations.
#[derive(Debug)]
pub enum ExperienceStoreError {
    InvalidDay(String),
    InvalidExperienceId(String),
    UnreadableExperienceDay(PathBuf),
    EmptyActivities,
    MissingExperience {
        facet: String,
        anchor_day: String,
        id: String,
    },
    AlreadyExists {
        facet: String,
        anchor_day: String,
        id: String,
    },
    DestinationMuted {
        facet: String,
    },
    /// The experience isn't at the revision the change was made over.
    Changed {
        id: String,
    },
    Path(PathError),
    Lock(LockError),
    Read(ReadError),
    Write(solstone_core_journal_io::AtomicWriteError),
    Json(serde_json::Error),
    Activity(super::activity_records::ActivityRecordStoreError),
    Facet(FacetStoreError),
    Identity(FacetIdentityError),
    TrustLock(crate::trust_lock::FacetTrustLockError),
}

impl std::fmt::Display for ExperienceStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDay(day) => write!(f, "invalid experience day key: {day}"),
            Self::InvalidExperienceId(id) => write!(f, "invalid experience id: {id}"),
            Self::UnreadableExperienceDay(path) => {
                write!(f, "unreadable experience records in {}", path.display())
            }
            Self::EmptyActivities => {
                write!(
                    f,
                    "an experience requires at least one constituent activity"
                )
            }
            Self::MissingExperience {
                facet,
                anchor_day,
                id,
            } => write!(f, "experience not found: {facet}/{anchor_day}/{id}"),
            Self::AlreadyExists {
                facet,
                anchor_day,
                id,
            } => write!(f, "experience already exists: {facet}/{anchor_day}/{id}"),
            Self::DestinationMuted { facet } => {
                write!(f, "destination facet is muted: {facet}")
            }
            Self::Changed { id } => write!(f, "experience has changed: {id}"),
            Self::Path(error) => error.fmt(f),
            Self::Lock(error) => error.fmt(f),
            Self::Read(error) => error.fmt(f),
            Self::Write(error) => error.fmt(f),
            Self::Json(error) => error.fmt(f),
            Self::Activity(error) => error.fmt(f),
            Self::Facet(error) => error.fmt(f),
            Self::Identity(error) => error.fmt(f),
            Self::TrustLock(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ExperienceStoreError {}

impl ExperienceStoreError {
    /// What was in the way of saving, which another try can find gone. A file that
    /// can't be read stays as it is, so that isn't.
    pub fn unsaved(&self) -> Option<Unsaved> {
        match self {
            Self::Lock(error)
            | Self::TrustLock(crate::trust_lock::FacetTrustLockError::Lock(error)) => {
                Some(error.into())
            }
            Self::Write(_) => Some(Unsaved::Failed),
            _ => None,
        }
    }
}

/// Why something couldn't be saved for now, the worse of two last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unsaved {
    /// Another job holds a lock.
    Busy,
    /// The lock or the file couldn't be written.
    Failed,
}

impl From<&LockError> for Unsaved {
    fn from(error: &LockError) -> Self {
        match error {
            LockError::Timeout(_) => Self::Busy,
            LockError::Io { .. } => Self::Failed,
        }
    }
}

impl From<PathError> for ExperienceStoreError {
    fn from(error: PathError) -> Self {
        Self::Path(error)
    }
}
impl From<LockError> for ExperienceStoreError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}
impl From<ReadError> for ExperienceStoreError {
    fn from(error: ReadError) -> Self {
        Self::Read(error)
    }
}
impl From<solstone_core_journal_io::AtomicWriteError> for ExperienceStoreError {
    fn from(error: solstone_core_journal_io::AtomicWriteError) -> Self {
        Self::Write(error)
    }
}
impl From<serde_json::Error> for ExperienceStoreError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}
impl From<FacetStoreError> for ExperienceStoreError {
    fn from(error: FacetStoreError) -> Self {
        Self::Facet(error)
    }
}
impl From<FacetIdentityError> for ExperienceStoreError {
    fn from(error: FacetIdentityError) -> Self {
        Self::Identity(error)
    }
}
impl From<crate::trust_lock::FacetTrustLockError> for ExperienceStoreError {
    fn from(error: crate::trust_lock::FacetTrustLockError) -> Self {
        Self::TrustLock(error)
    }
}

/// Direct owner edit patch on an existing Experience.
#[derive(Debug, Clone, Default)]
pub struct ExperienceDirectPatch {
    pub title: Option<String>,
    pub summary: Option<String>,
    pub locations: Option<Vec<String>>,
    pub moments: Option<Vec<ExperienceMoment>>,
    /// Explicit hold names to release (`"title"`, `"summary"`, `"activities"`, or `"moment:<id>"`).
    pub release_holds: Vec<String>,
    pub note: Option<String>,
    /// The `revision` the owner's words were written over, 0 for one without a
    /// number. With any other number there, nothing is written.
    pub expected_revision: Option<u64>,
}

/// Structural owner edit adding and/or removing constituent activities.
#[derive(Debug, Clone, Default)]
pub struct ExperienceActivitiesMutation {
    pub add: Vec<ActivityRef>,
    pub remove: Vec<ActivityRef>,
    pub note: Option<String>,
}

/// Output of a `experience_compose` pass applied onto a stored Experience.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ComposedExperienceUpdate {
    pub title: String,
    pub summary: String,
    pub locations: Vec<String>,
    pub entity_refs: Vec<String>,
    pub moments: Vec<ExperienceMoment>,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
}

/// Result of cascading trashed segments or removed activities across stored Experiences.
#[derive(Debug, Clone, Default)]
pub struct ExperienceCascadeResult {
    /// Pre-cascade Experience snapshots saved once for trash recovery.
    pub snapshots: Vec<ExperienceRecord>,
    /// `(primary_facet, anchor_day, experience_id)` triples requiring `experience_compose`.
    pub recompose: Vec<(String, String, String)>,
    /// Journal-relative Experience day file paths modified by the cascade.
    pub changed_files: Vec<String>,
    /// Experience IDs retired cleanly because zero constituent activities remained live.
    pub retired_ids: Vec<String>,
    /// What couldn't be read or written, and why. The rest is still cut.
    pub failed: Vec<String>,
    /// An Experience it's in couldn't be saved for now. Another try can do that.
    pub unsaved: Option<Unsaved>,
}

/// Who a cut is for.
#[derive(Debug, Clone, Copy)]
pub enum CutBy<'a> {
    /// An item in the trash, which keeps each Experience as it was.
    Trash(&'a str),
    /// A delete for good, by its operation. What a cut Experience said before
    /// goes in the same write, as nothing could find it by a second one.
    ForGood(&'a str),
}

/// Preserve malformed or non-Experience JSONL lines at their original positions on rewrite.
#[derive(Default)]
struct ExperienceDayLines {
    rows: Vec<ExperienceRecord>,
    kept: Vec<(usize, Vec<u8>)>,
}

fn validate_day(day: &str) -> Result<(), ExperienceStoreError> {
    if is_date_key(day) && solstone_core_time::parse_day(day).is_some() {
        Ok(())
    } else {
        Err(ExperienceStoreError::InvalidDay(day.to_owned()))
    }
}

fn validate_exp_id(id: &str) -> Result<(), ExperienceStoreError> {
    if !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    {
        Ok(())
    } else {
        Err(ExperienceStoreError::InvalidExperienceId(id.to_owned()))
    }
}

fn experience_day_path(
    root: &Path,
    facet: &str,
    anchor_day: &str,
) -> Result<PathBuf, ExperienceStoreError> {
    validate_day(anchor_day)?;
    let _registered = artifact(ArtifactId::FacetExperiences);
    contained_path(
        root,
        &format!("facets/{facet}/experiences/{anchor_day}.jsonl"),
    )
    .map_err(Into::into)
}

fn read_day_lines_tolerant(path: &Path) -> Result<ExperienceDayLines, ExperienceStoreError> {
    let mut lines = ExperienceDayLines::default();
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(lines),
        Err(source) => {
            return Err(ReadError::Io {
                path: path.to_owned(),
                source,
            }
            .into());
        }
    };
    for (idx, line) in bytes.split(|byte| *byte == b'\n').enumerate() {
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        match serde_json::from_slice::<ExperienceRecord>(line) {
            Ok(row) => lines.rows.push(row),
            Err(error) => {
                log::warn!(
                    "skipping malformed experience line {}:{} ({error})",
                    path.display(),
                    idx + 1
                );
                lines.kept.push((lines.rows.len(), line.to_vec()));
            }
        }
    }
    Ok(lines)
}

/// Read one of `facet`'s days. A row that a facet merge moved here reads as
/// this facet's before anything has saved it. Also says how many did.
fn read_facet_day(
    root: &Path,
    facet: &str,
    path: &Path,
) -> Result<(ExperienceDayLines, usize), ExperienceStoreError> {
    let mut day = read_day_lines_tolerant(path)?;
    let moved = adopt_moved_experiences(root, facet, &mut day.rows);
    Ok((day, moved))
}

/// Read each of `rows`, found in `facet`'s folder, as that facet's when a facet
/// merge moved it there, and count them.
///
/// The row's facet id says so: this facet's, or a retired one's whose merges
/// lead here. A row with no id, or one the journal has no record of, goes by its
/// facet's name in the same way. ⛔ A name that merely isn't this facet's says
/// nothing.
///
/// Only whose the row is changes. ⛔ Its references stay as written: a share
/// remembers what the owner left out by the facet each one names, and the two are
/// renamed together, by [`SharesMove`] and [`save_moved_experiences`].
fn adopt_moved_experiences(root: &Path, facet: &str, rows: &mut [ExperienceRecord]) -> usize {
    if rows.iter().all(|row| row.primary_facet == facet) {
        return 0;
    }
    let Ok(facets) =
        solstone_core_indexer_store::classification::FacetDeclarationSet::from_journal(root)
    else {
        return 0;
    };
    let Some(here) = facets.live_id(facet) else {
        return 0;
    };
    let mut adopted = 0;
    for row in rows.iter_mut().filter(|row| row.primary_facet != facet) {
        let moved = match row.destination_id.as_deref() {
            Some(id) if facets.knows_id(id) => id == here || facets.id_resolves_to(id, here),
            _ => {
                facets
                    .live_name_for_reference(&row.primary_facet)
                    .as_deref()
                    == Some(facet)
            }
        };
        if moved {
            row.primary_facet = facet.to_owned();
            row.destination_id = Some(here.to_owned());
            adopted += 1;
        }
    }
    adopted
}

/// Save what a merge of `source` into `destination` changes in every facet's
/// Experiences, and count them: the ones that moved are the destination's, and an
/// activity any of them names in `source` is the destination's too.
///
/// Call it once the merge has committed, with the [`SharesMove`] still held, and
/// wake sharing after. Nothing about an Experience changed, so its revision stays.
///
/// # Errors
///
/// Each day is saved on its own, and every one is tried. The first that couldn't be
/// is returned. Until something saves it, what it names in `source` can't be found.
pub fn save_moved_experiences(
    root: &Path,
    source: &str,
    destination: &str,
) -> Result<usize, ExperienceStoreError> {
    let _facet_lock = crate::hold_facet_trust_lock(root)?;
    let save_day = |facet: &str, day: &str| -> Result<usize, ExperienceStoreError> {
        let rename = |rows: &mut Vec<ExperienceRecord>| -> Result<(), ExperienceStoreError> {
            for row in rows {
                let mut value = serde_json::to_value(&*row)?;
                if rename_facet(&mut value, source, destination, facet) {
                    *row = serde_json::from_value(value)?;
                }
            }
            Ok(())
        };
        let path = experience_day_path(root, facet, day)?;
        let before = read_day_lines_tolerant(&path)?.rows;
        let mut after = read_facet_day(root, facet, &path)?.0.rows;
        rename(&mut after)?;
        let changed = after.iter().zip(&before).filter(|(now, was)| now != was);
        let changed = changed.count();
        if changed > 0 {
            locked_modify_experiences_inner(
                root,
                facet,
                day,
                false,
                true,
                false,
                |mut rows, _| {
                    rename(&mut rows)?;
                    Ok((rows, true, ()))
                },
            )?;
        }
        Ok(changed)
    };
    let mut saved = 0;
    let mut unsaved = None;
    let mut keep = |facet: &str, error: ExperienceStoreError| {
        log::warn!("facet {facet}: an experience isn't saved after a merge: {error}");
        unsaved.get_or_insert(error);
    };
    for facet in super::map::list_declared_facet_names(root)? {
        match list_experience_day_stems(root, &facet) {
            Ok(days) => {
                for day in days {
                    match save_day(&facet, &day) {
                        Ok(count) => saved += count,
                        Err(error) => keep(&facet, error),
                    }
                }
            }
            Err(error) => keep(&facet, error),
        }
    }
    unsaved.map_or(Ok(saved), Err)
}

fn write_day_lines(
    path: &Path,
    rows: &[ExperienceRecord],
    kept: &[(usize, Vec<u8>)],
) -> Result<(), ExperienceStoreError> {
    let mut bytes = Vec::new();
    let mut kept_iter = kept.iter().peekable();
    for (index, row) in rows.iter().enumerate() {
        while let Some((_, raw_line)) = kept_iter.next_if(|(before, _)| *before <= index) {
            bytes.extend_from_slice(raw_line);
            bytes.push(b'\n');
        }
        serde_json::to_writer(&mut bytes, row)?;
        bytes.push(b'\n');
    }
    for (_, raw_line) in kept_iter {
        bytes.extend_from_slice(raw_line);
        bytes.push(b'\n');
    }
    atomic_replace(path, &bytes, AtomicWriteOptions { mode: Some(0o600) })?;
    Ok(())
}

fn locked_modify_experiences<T>(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    create_if_missing: bool,
    allow_muted: bool,
    modify: impl FnOnce(
        Vec<ExperienceRecord>,
        &str,
    ) -> Result<(Vec<ExperienceRecord>, bool, T), ExperienceStoreError>,
) -> Result<T, ExperienceStoreError> {
    locked_modify_experiences_inner(
        root,
        facet,
        anchor_day,
        create_if_missing,
        allow_muted,
        true,
        modify,
    )
}

fn locked_modify_experiences_inner<T>(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    create_if_missing: bool,
    allow_muted: bool,
    wake_shares: bool,
    modify: impl FnOnce(
        Vec<ExperienceRecord>,
        &str,
    ) -> Result<(Vec<ExperienceRecord>, bool, T), ExperienceStoreError>,
) -> Result<T, ExperienceStoreError> {
    let _facet_lock = crate::hold_facet_trust_lock(root)?;
    let expected_facet_id = observe_facet_write_identity(root, facet)?;
    if !allow_muted
        && super::declaration::read_facet_declaration(root, facet)?.and_then(|decl| decl.muted)
            == Some(true)
    {
        return Err(ExperienceStoreError::DestinationMuted {
            facet: facet.to_owned(),
        });
    }
    let (result, written_path) = {
        let _entity_lock =
            solstone_core_entity::hold_entity_trust_lock(root).map_err(|error| match error {
                solstone_core_entity::EntityTrustLockError::Path(path_err) => {
                    ExperienceStoreError::Path(path_err)
                }
                solstone_core_entity::EntityTrustLockError::Lock(lock_err) => {
                    ExperienceStoreError::Lock(lock_err)
                }
            })?;
        require_observed_facet_write_identity(root, facet, &expected_facet_id)?;
        let path = experience_day_path(root, facet, anchor_day)?;
        let _file_lock = hold_lock(&path, LockOptions::default())?;
        if !path.exists() && !create_if_missing {
            return Err(ExperienceStoreError::MissingExperience {
                facet: facet.to_owned(),
                anchor_day: anchor_day.to_owned(),
                id: String::new(),
            });
        }
        let (ExperienceDayLines { rows, kept }, _) = read_facet_day(root, facet, &path)?;
        let (mut next_rows, changed, output) = modify(rows, &expected_facet_id)?;
        if changed {
            next_rows.sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
            write_day_lines(&path, &next_rows, &kept)?;
            (output, Some(path))
        } else {
            (output, None)
        }
    };
    if let Some(path) = written_path {
        publication::publish_saved(root, &path);
        if wake_shares {
            crate::wake_experience_shares(root);
        }
    }
    Ok(result)
}

/// List valid `YYYYMMDD` day stems under `facets/<facet>/experiences/` (strict `^\d{8}\.jsonl$`).
pub fn list_experience_day_stems(
    root: &Path,
    facet: &str,
) -> Result<Vec<String>, ExperienceStoreError> {
    let dir = experiences_dir(root, facet)?;
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(ReadError::Io { path: dir, source }.into());
        }
    };
    let mut stems = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let Some(stem) = name.strip_suffix(".jsonl") else {
            continue;
        };
        if is_date_key(stem) && solstone_core_time::parse_day(stem).is_some() {
            stems.push(stem.to_owned());
        }
    }
    stems.sort();
    Ok(stems)
}

/// Read raw text of a file under `facets/<facet>/experiences/` (used by archive merge).
pub fn read_experience_file(
    root: &Path,
    facet: &str,
    relative_path: &str,
) -> Result<Option<String>, FacetStoreError> {
    let path = content_file_path(root, facet, FacetContentKind::Experiences, relative_path)?;
    if !path.exists() {
        return Ok(None);
    }
    let content = read_text(&path, String::new())?;
    Ok(Some(content))
}

/// Write raw text of a file under `facets/<facet>/experiences/` atomically (used by archive merge).
pub fn write_experience_file(
    root: &Path,
    facet: &str,
    relative_path: &str,
    content: &str,
) -> Result<(), super::error::FacetWriteError> {
    let path = content_file_path(root, facet, FacetContentKind::Experiences, relative_path)?;
    atomic_replace(
        &path,
        content.as_bytes(),
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(super::error::FacetWriteError::ContentWrite)?;
    publication::publish_saved(root, &path);
    #[cfg(feature = "social-memory-dev")]
    crate::wake_experience_shares(root);
    Ok(())
}

/// Tolerantly load Experiences anchored on `(facet, anchor_day)`.
/// Missing directories or malformed lines never fail startup.
pub fn load_experiences(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    include_hidden: bool,
) -> Result<Vec<ExperienceRecord>, ExperienceStoreError> {
    let path = experience_day_path(root, facet, anchor_day)?;
    let mut rows = read_facet_day(root, facet, &path)?.0.rows;
    if !include_hidden {
        rows.retain(|row| !row.hidden);
    }
    rows.sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
    Ok(rows)
}

/// How many days before the one asked for an Experience that is still going may have
/// started.
const LONGEST_EXPERIENCE_DAYS: usize = 31;

/// Load the Experiences anchored on `day`, and those from the days before it that have
/// an activity on `day` or end on it. A file from longer ago than the day before that
/// can't be read is passed over.
pub fn load_experiences_overlapping_day(
    root: &Path,
    facet: &str,
    day: &str,
    include_hidden: bool,
) -> Result<Vec<ExperienceRecord>, ExperienceStoreError> {
    validate_day(day)?;
    let mut out = load_experiences(root, facet, day, include_hidden)?;
    let mut seen_ids: BTreeSet<String> = out.iter().map(|row| row.id.clone()).collect();
    let iso_day = format_iso_day(day);
    let days_before = std::iter::successors(prev_day_key(day), |day| prev_day_key(day));
    for (at, anchor) in days_before.take(LONGEST_EXPERIENCE_DAYS).enumerate() {
        let rows = match load_experiences(root, facet, &anchor, include_hidden) {
            Err(error) if at > 0 => {
                log::warn!("experiences on {day}: skipping unreadable {facet}/{anchor}: {error}");
                continue;
            }
            rows => rows?,
        };
        for row in rows {
            let touches_day = row.activities.iter().any(|act| act.day == day)
                || row.ended_at.starts_with(&iso_day);
            if touches_day && seen_ids.insert(row.id.clone()) {
                out.push(row);
            }
        }
    }
    out.sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
    Ok(out)
}

/// Whether an Experience record is live and carries owner-readable text
/// (a non-empty title or summary).
#[must_use]
pub fn is_displayable_experience(record: &ExperienceRecord) -> bool {
    !record.hidden && (!record.title.trim().is_empty() || !record.summary.trim().is_empty())
}

/// Load all live (non-hidden, unmuted-facet) Experiences anchored on `day`
/// across declared enabled facets using fail-closed inventory observation.
pub fn load_live_experiences_on_day(
    root: &Path,
    day: &str,
) -> Result<Vec<ExperienceRecord>, ExperienceStoreError> {
    validate_day(day)?;
    let inventory = crate::observe_declared_facet_inventory(root)?;
    let mut out = Vec::new();
    for facet in inventory.enabled {
        match load_experiences(root, &facet, day, false) {
            Ok(rows) => out.extend(rows),
            Err(error) => {
                log::warn!(
                    "load_live_experiences_on_day: skipping unreadable {facet}/{day}: {error}"
                );
            }
        }
    }
    out.sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
    Ok(out)
}

/// Load all live (non-hidden, unmuted-facet) Experiences anchored on any day
/// in the 7-day Sunday-to-Saturday week starting at `start_day` (`YYYYMMDD`).
pub fn load_live_experiences_in_week(
    root: &Path,
    start_day: &str,
) -> Result<Vec<ExperienceRecord>, ExperienceStoreError> {
    validate_day(start_day)?;
    let Some(start) = solstone_core_time::parse_day(start_day) else {
        return Err(ExperienceStoreError::InvalidDay(start_day.to_owned()));
    };
    let inventory = crate::observe_declared_facet_inventory(root)?;
    let mut out = Vec::new();
    for offset in 0..7_i64 {
        let Ok(date) = start.checked_add(Span::new().days(offset)) else {
            continue;
        };
        let day = solstone_core_time::day_key(date);
        for facet in &inventory.enabled {
            match load_experiences(root, facet, &day, false) {
                Ok(rows) => out.extend(rows),
                Err(error) => {
                    log::warn!(
                        "load_live_experiences_in_week: skipping unreadable {facet}/{day}: {error}"
                    );
                }
            }
        }
    }
    out.sort_by(|a, b| {
        a.anchor_day
            .cmp(&b.anchor_day)
            .then_with(|| a.started_at.cmp(&b.started_at))
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(out)
}

/// Load all Experiences in `facet` whose `anchor_day` is within `[from_day, to_day]` inclusive.
pub fn list_experiences_in_range(
    root: &Path,
    facet: &str,
    from_day: &str,
    to_day: &str,
    include_hidden: bool,
) -> Result<Vec<ExperienceRecord>, ExperienceStoreError> {
    validate_day(from_day)?;
    validate_day(to_day)?;
    let mut out = Vec::new();
    for stem in list_experience_day_stems(root, facet)? {
        if stem.as_str() >= from_day && stem.as_str() <= to_day {
            out.extend(load_experiences(root, facet, &stem, include_hidden)?);
        }
    }
    out.sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
    Ok(out)
}

/// Look up a single Experience by `(facet, anchor_day, id)`.
pub fn get_experience(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    exp_id: &str,
) -> Result<Option<ExperienceRecord>, ExperienceStoreError> {
    validate_day(anchor_day)?;
    validate_exp_id(exp_id)?;
    let rows = load_experiences(root, facet, anchor_day, true)?;
    Ok(rows.into_iter().find(|row| row.id == exp_id))
}

/// Whether an owner ask still needs this experience composed. A damaged
/// row could be the requested experience, so absence must be conclusive.
pub fn experience_needs_composition(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    id: &str,
    asked_at_ms: i64,
) -> Result<bool, ExperienceStoreError> {
    validate_exp_id(id)?;
    let path = experience_day_path(root, facet, anchor_day)?;
    let (day, _) = read_facet_day(root, facet, &path)?;
    let Some(record) = day.rows.into_iter().find(|r| r.id == id) else {
        return if day.kept.is_empty() {
            Ok(false)
        } else {
            Err(ExperienceStoreError::UnreadableExperienceDay(path))
        };
    };
    if record.hidden
        || record
            .composed_at
            .as_deref()
            .and_then(|s| s.parse::<jiff::Timestamp>().ok())
            .is_some_and(|ts| ts.as_millisecond() >= asked_at_ms)
    {
        return Ok(false);
    }
    Ok(!experience_composition_inputs(root, &record)?
        .rows
        .is_empty())
}

/// What there is to compose an Experience from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperienceCompositionInputs {
    /// Constituent activities with usable segment times, by day and facet.
    pub rows: BTreeMap<(String, String), Vec<Map<String, Value>>>,
    pub rewrite: ExperienceRewrite,
}

/// What the writer must remember from the input read, even if the day is
/// repaired during generation. A known deletion matters to waiting copies
/// even when no current moment is eligible to stay.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExperienceRewrite {
    #[serde(default)]
    needs_review: bool,
    pub untold_moments: BTreeSet<String>,
    unread: Vec<ActivityRef>,
    removed: Vec<ActivityRef>,
}

pub fn experience_composition_inputs(
    root: &Path,
    record: &ExperienceRecord,
) -> Result<ExperienceCompositionInputs, ExperienceStoreError> {
    let mut days = BTreeMap::<_, Vec<_>>::new();
    for member in &record.activities {
        days.entry((
            member.effective_facet(&record.primary_facet),
            member.day.as_str(),
        ))
        .or_default()
        .push(member);
    }
    let mut inputs = ExperienceCompositionInputs::default();
    let mut unreadable = None;
    let mut told = BTreeMap::new();
    for ((facet, day), members) in days {
        match super::activity_records::composer_inputs_for_day(root, facet, day, &members) {
            Ok(found) => {
                inputs.rewrite.needs_review |= found.needs_review;
                inputs.rewrite.removed.extend(found.removed);
                inputs.rewrite.unread.extend(
                    found
                        .told
                        .iter()
                        .filter(|(_, usable)| !usable)
                        .map(|(act, _)| act.clone()),
                );
                let members = found.told.iter();
                told.extend(
                    members.map(|(act, is)| (touched_key(&record.primary_facet, act), *is)),
                );
                if let Some(error) = found.damaged {
                    unreadable = Some(ExperienceStoreError::Activity(error));
                }
                if !found.rows.is_empty() {
                    let of = (day.to_owned(), facet.to_owned());
                    inputs.rows.insert(of, found.rows);
                }
            }
            Err(error) => {
                inputs
                    .rewrite
                    .unread
                    .extend(members.iter().copied().cloned());
                let members = members.iter();
                told.extend(members.map(|act| (touched_key(&record.primary_facet, act), false)));
                unreadable = Some(ExperienceStoreError::Activity(error));
            }
        }
    }
    inputs.rewrite.untold_moments = untold_moments(record, &told);
    if inputs.rows.is_empty()
        && let Some(error) = unreadable
    {
        return Err(error);
    }
    Ok(inputs)
}

/// Deterministic experience ID derived from primary facet, anchor day, and sorted constituent keys.
#[must_use]
pub fn deterministic_experience_id(
    primary_facet: &str,
    anchor_day: &str,
    activities: &[ActivityRef],
) -> String {
    let mut keys = activities
        .iter()
        .map(|act| {
            format!(
                "{}|{}|{}|{}",
                act.day,
                act.effective_facet(primary_facet),
                act.stream,
                act.id
            )
        })
        .collect::<Vec<_>>();
    keys.sort();
    keys.dedup();
    let mut hasher = Sha256::new();
    hasher.update(primary_facet.as_bytes());
    hasher.update(b"\0");
    hasher.update(anchor_day.as_bytes());
    for key in &keys {
        hasher.update(b"\0");
        hasher.update(key.as_bytes());
    }
    let digest = format!("{:x}", hasher.finalize());
    format!("exp_{anchor_day}_{}", &digest[..8])
}

/// Compute chronological `(started_at, ended_at)` across constituent activities from journal files.
pub fn compute_activities_span(
    root: &Path,
    primary_facet: &str,
    activities: &[ActivityRef],
) -> (String, String) {
    known_activities_span(root, primary_facet, activities).unwrap_or_else(|| {
        let day = activities
            .iter()
            .map(|act| act.day.as_str())
            .min()
            .unwrap_or("19700101");
        let midnight = format!("{}T00:00:00", format_iso_day(day));
        (midnight.clone(), midnight)
    })
}

/// [`compute_activities_span`], or `None` when no activity's times can be read.
fn known_activities_span(
    root: &Path,
    primary_facet: &str,
    activities: &[ActivityRef],
) -> Option<(String, String)> {
    activities_span(root, primary_facet, activities, true)
}

/// [`compute_activities_span`] from the activities the owner still sees, so that
/// the times don't tell when a hidden one was. With only hidden ones, from those.
/// `None` when no activity's times can be read.
fn shown_activities_span(
    root: &Path,
    primary_facet: &str,
    activities: &[ActivityRef],
) -> Option<(String, String)> {
    activities_span(root, primary_facet, activities, false)
        .or_else(|| known_activities_span(root, primary_facet, activities))
}

/// Work out again when each earlier version was, after a recording was taken out
/// of it.
fn respan_priors(root: &Path, exp: &mut ExperienceRecord) {
    for prior in exp
        .journal_additions
        .iter_mut()
        .filter_map(|add| add.prior.as_mut())
    {
        let left = shown_activities_span(root, &exp.primary_facet, &prior.activities);
        if let Some((started_at, ended_at)) = left {
            prior.started_at = started_at;
            prior.ended_at = ended_at;
        }
    }
}

fn activities_span(
    root: &Path,
    primary_facet: &str,
    activities: &[ActivityRef],
    include_hidden: bool,
) -> Option<(String, String)> {
    let mut min_bound: Option<(String, u32)> = None;
    let mut max_bound: Option<(String, u32)> = None;
    let mut day_cache: BTreeMap<(String, String), Vec<Map<String, Value>>> = BTreeMap::new();

    for act in activities {
        let facet = act.effective_facet(primary_facet).to_owned();
        let rows = day_cache
            .entry((facet.clone(), act.day.clone()))
            .or_insert_with(|| {
                load_activity_records_readable(root, &facet, &act.day, include_hidden)
                    .unwrap_or_default()
            });
        let found = rows.iter().find(|row| is_row_of(root, act, row));
        // One a delete passed over still has the times of what was deleted.
        if let Some(row) = found
            && !GoneSegments::new(root, &act.day).record_names_removed_segment(row)
            && let Some((start_s, end_s)) = activity_row_bounds_secs(row)
        {
            let start_pair = (act.day.clone(), start_s);
            let (end_day, end_mod) = if end_s >= 86_400 {
                (
                    next_day_key(&act.day).unwrap_or_else(|| act.day.clone()),
                    end_s - 86_400,
                )
            } else {
                (act.day.clone(), end_s)
            };
            let end_pair = (end_day, end_mod);
            if min_bound.as_ref().is_none_or(|cur| start_pair < *cur) {
                min_bound = Some(start_pair);
            }
            if max_bound.as_ref().is_none_or(|cur| end_pair > *cur) {
                max_bound = Some(end_pair);
            }
        }
    }

    let stamp =
        |(day, sec): (String, u32)| format!("{}T{}:00", format_iso_day(&day), format_hm(sec));
    Some((stamp(min_bound?), stamp(max_bound?)))
}

/// `default` and `_default` are how a command or a page can name an activity that has no
/// stream of its own. A saved Experience needs the name every reader gives it: `_default`
/// when it was recorded straight into the day's folder, and otherwise no stream at all.
/// The word is kept as given when more than one activity on the day has that id, when the
/// one that does has a stream, and when any of the day can't be read.
pub fn resolve_default_stream(root: &Path, primary_facet: &str, act: &mut ActivityRef) {
    if !matches!(act.stream.as_str(), "default" | "_default") {
        return;
    }
    let facet = act.effective_facet(primary_facet);
    let Ok(rows) = load_activity_records_strict(root, facet, &act.day, true) else {
        return;
    };
    let mut same_id = rows.iter().filter(|row| text(row, "id") == act.id);
    if let (Some(row), None) = (same_id.next(), same_id.next())
        && text(row, "stream").is_empty()
    {
        let name = effective_activity_stream(root, &act.day, row).unwrap_or_default();
        act.stream = name.to_owned();
    }
}

/// [`resolve_default_stream`] for adding to or removing from a saved Experience, which may
/// already hold the activity. The name saved there is the one meant: as given first, then
/// either name for an activity with no stream, unless another activity really has one of
/// those words as its stream.
pub fn match_default_stream(
    root: &Path,
    experience: &ExperienceRecord,
    act: &mut ActivityRef,
    adding: bool,
) {
    if !matches!(act.stream.as_str(), "default" | "_default") {
        return;
    }
    let primary_facet = &experience.primary_facet;
    let saved = [act.stream.as_str(), "_default", ""]
        .into_iter()
        .find(|stream| {
            let mut wanted = act.clone();
            wanted.stream = (*stream).to_owned();
            let key = owned_key(primary_facet, &wanted);
            let mut held = experience.activities.iter();
            held.any(|held| owned_key(primary_facet, held) == key)
        })
        .map(str::to_owned);
    match saved {
        Some(stream) if stream == act.stream => {}
        Some(stream) => {
            let facet = act.effective_facet(primary_facet);
            let rows =
                load_activity_records_readable(root, facet, &act.day, true).unwrap_or_default();
            let taken = rows.iter().any(|row| {
                text(row, "id") == act.id && matches!(text(row, "stream"), "default" | "_default")
            });
            if !taken {
                act.stream = stream;
            }
        }
        None if adding => resolve_default_stream(root, primary_facet, act),
        None => {}
    }
}

fn text<'a>(row: &'a Map<String, Value>, field: &str) -> &'a str {
    row.get(field).and_then(Value::as_str).unwrap_or_default()
}

/// Create a manual owner Experience from `1..N` activities (supports explicit cross-facet refs).
#[allow(clippy::too_many_arguments)]
pub fn create_owner_experience(
    root: &Path,
    primary_facet: &str,
    mut activities: Vec<ActivityRef>,
    title: Option<String>,
    summary: Option<String>,
    actor: &str,
    now_iso: &str,
) -> Result<ExperienceRecord, ExperienceStoreError> {
    if activities.is_empty() {
        return Err(ExperienceStoreError::EmptyActivities);
    }
    normalize_activity_refs(primary_facet, &mut activities)?;
    let anchor_day = activities
        .iter()
        .map(|act| act.day.clone())
        .min()
        .ok_or(ExperienceStoreError::EmptyActivities)?;
    let (started_at, ended_at) = compute_activities_span(root, primary_facet, &activities);
    let base_id = deterministic_experience_id(primary_facet, &anchor_day, &activities);

    let title_clean = title.map(|v| v.trim().to_owned()).unwrap_or_default();
    let summary_clean = summary.map(|v| v.trim().to_owned()).unwrap_or_default();

    locked_modify_experiences(
        root,
        primary_facet,
        &anchor_day,
        true,
        false,
        |mut rows, facet_id| {
            let mut id = base_id.clone();
            let mut suffix = 2u32;
            while rows.iter().any(|existing| existing.id == id) {
                id = format!("{base_id}_{suffix}");
                suffix += 1;
            }
            let revision = revision_after_shares(root, primary_facet, &anchor_day, &id);
            let mut owner_holds = OwnerHolds {
                activities: true,
                title: !title_clean.is_empty(),
                summary: !summary_clean.is_empty(),
                moment_ids: BTreeSet::new(),
                excluded_activities: Vec::new(),
            };
            let mut held_fields = vec!["activities"];
            if owner_holds.title {
                held_fields.push("title");
            }
            if owner_holds.summary {
                held_fields.push("summary");
            }
            let edit = json!({
                "timestamp": now_iso,
                "actor": actor,
                "fields": held_fields,
                "note": "created"
            });
            owner_holds.excluded_activities.clear();
            let record = ExperienceRecord {
                id,
                primary_facet: primary_facet.to_owned(),
                destination_id: Some(facet_id.to_owned()),
                anchor_day: anchor_day.clone(),
                started_at: started_at.clone(),
                ended_at: ended_at.clone(),
                membership_source: MembershipSource::Owner,
                hidden: false,
                owner_holds,
                edits: vec![edit],
                title: if title_clean.is_empty() {
                    "Untitled experience".to_owned()
                } else {
                    title_clean.clone()
                },
                summary: summary_clean.clone(),
                locations: Vec::new(),
                activities: activities.clone(),
                entity_refs: Vec::new(),
                moments: Vec::new(),
                category: None,
                composed_at: None,
                cut_revision: None,
                cuts_out: Vec::new(),
                created_at: Some(now_iso.to_owned()),
                updated_at: Some(now_iso.to_owned()),
                revision,
                journal_additions: Vec::new(),
                detect_recompose_pending: false,
                owner_edit_revisions: OwnerEditRevisions::default(),
            };
            rows.push(record.clone());
            Ok((rows, true, record))
        },
    )
}

/// What [`upsert_detected_experience_outcome`] did with one detected candidate.
#[derive(Clone, Debug, PartialEq)]
pub enum DetectedUpsert {
    /// A row was created, or an existing row grew, absorbed another or ends later.
    Written(ExperienceRecord),
    /// An existing row already holds every activity of the candidate; nothing was written.
    Current(ExperienceRecord),
    /// Nothing was written and no row detection may grow holds the whole candidate: a muted
    /// row, an owner hold or exclusion, a row the owner edited or shared (even one holding
    /// the whole candidate), or the later-day guard kept it out, or nothing usable was left.
    /// A candidate only partly kept out is `Written`.
    Withheld,
}

/// Upsert an auto-detected Experience while strictly respecting muted tombstones,
/// `owner_holds`, and `excluded_activities`.
///
/// Returns `Ok(Some(record))` when created or updated, or `Ok(None)` when nothing was written:
/// suppressed by a muted Experience, an owner hold or exclusion, or already held whole by an
/// existing row. [`upsert_detected_experience_outcome`] tells those apart.
#[allow(clippy::too_many_arguments)]
pub fn upsert_detected_experience(
    root: &Path,
    primary_facet: &str,
    anchor_day: &str,
    extends_id: Option<&str>,
    title_hint: &str,
    category: Option<&str>,
    activities: Vec<ActivityRef>,
    started_at: &str,
    ended_at: &str,
    now_iso: &str,
) -> Result<Option<ExperienceRecord>, ExperienceStoreError> {
    Ok(
        match upsert_detected_experience_outcome(
            root,
            primary_facet,
            anchor_day,
            extends_id,
            title_hint,
            category,
            activities,
            started_at,
            ended_at,
            now_iso,
        )? {
            DetectedUpsert::Written(record) => Some(record),
            DetectedUpsert::Current(_) | DetectedUpsert::Withheld => None,
        },
    )
}

/// [`upsert_detected_experience`], saying whether the candidate was written, was already
/// held whole by an existing row, or was withheld.
#[allow(clippy::too_many_arguments)]
pub fn upsert_detected_experience_outcome(
    root: &Path,
    primary_facet: &str,
    anchor_day: &str,
    extends_id: Option<&str>,
    title_hint: &str,
    category: Option<&str>,
    mut activities: Vec<ActivityRef>,
    started_at: &str,
    ended_at: &str,
    now_iso: &str,
) -> Result<DetectedUpsert, ExperienceStoreError> {
    if activities.is_empty() {
        return Ok(DetectedUpsert::Withheld);
    }
    normalize_activity_refs(primary_facet, &mut activities)?;
    // Enforce single-facet isolation for auto-detected Experiences.
    activities.retain(|act| act.effective_facet(primary_facet) == primary_facet);
    if activities.is_empty() {
        return Ok(DetectedUpsert::Withheld);
    }
    let candidate_id = extends_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| deterministic_experience_id(primary_facet, anchor_day, &activities));
    locked_modify_experiences(
        root,
        primary_facet,
        anchor_day,
        true,
        false,
        |mut rows, facet_id| {
            // Rows a share names may not be absorbed; an unreadable share record absorbs
            // nothing. Read under the lock: a facet merge brings shares here with the rows.
            let shared = shared_experience_ids(root, primary_facet, anchor_day);
            // Check whether any existing Experience (including hidden: true muted ones!)
            // already covers or explicitly excludes these activities.
            let incoming_keys: BTreeSet<(String, String, String, String)> = activities
                .iter()
                .map(|act| owned_key(primary_facet, act))
                .collect();

            let matched_indices: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter_map(|(idx, existing)| {
                    let overlaps = existing.id == candidate_id
                        || existing.activities.iter().any(|act| {
                            incoming_keys.contains(&owned_key(&existing.primary_facet, act))
                        });
                    overlaps.then_some(idx)
                })
                .collect();

            // Keys of activities held by overlapping rows this candidate may not merge into.
            let mut excluded_keys: BTreeSet<(String, String, String, String)> = BTreeSet::new();
            let mut eligible: Vec<usize> = Vec::new();
            if !matched_indices.is_empty() {
                // Muted Experience tombstones keep their activities covered so detection never resurrects them.
                if matched_indices.iter().any(|&i| rows[i].hidden) {
                    return Ok((rows, false, DetectedUpsert::Withheld));
                }
                // Respect owner-locked membership on any overlapping Experience.
                if matched_indices
                    .iter()
                    .any(|&i| rows[i].owner_holds.activities)
                {
                    return Ok((rows, false, DetectedUpsert::Withheld));
                }
                // Any overlap folds in a row detection may replace. A row the owner edited or
                // shared grows only by a true extension, a candidate holding every activity it
                // has; anything less would regroup it, so it is left exactly as it is.
                eligible = matched_indices
                    .iter()
                    .copied()
                    .filter(|&i| {
                        let row = &rows[i];
                        shared
                            .as_ref()
                            .is_some_and(|shared| detection_may_replace(row, shared))
                            || row.activities.iter().all(|act| {
                                incoming_keys.contains(&owned_key(&row.primary_facet, act))
                            })
                    })
                    .collect();
                if eligible.is_empty() {
                    for &i in &matched_indices {
                        excluded_keys.extend(
                            rows[i]
                                .activities
                                .iter()
                                .map(|act| owned_key(&rows[i].primary_facet, act)),
                        );
                    }
                }
            }

            if !eligible.is_empty() {
                // Choose a single canonical target among the rows this candidate may merge into
                // (prefer matching candidate_id, then composed, then largest activity count).
                let primary_idx = *eligible
                    .iter()
                    .max_by_key(|&&i| {
                        (
                            rows[i].id == candidate_id,
                            rows[i].composed_at.is_some(),
                            rows[i].activities.len(),
                            usize::MAX - i,
                        )
                    })
                    .unwrap();

                // Cross-day snowball guard: only absorb `act.day > anchor_day` into an existing
                // `anchor_day` Experience when continuing a late-evening episode across midnight
                // (never absorb daytime activities from the next day into `anchor_day`).
                let primary_is_late_evening = {
                    let mut parts = rows[primary_idx].ended_at.split(['T', ' ']);
                    let date_compact: String = parts
                        .next()
                        .unwrap_or("")
                        .chars()
                        .filter(|c| c.is_ascii_digit())
                        .collect();
                    let time_part = parts.next().unwrap_or("");
                    let hour: u32 = time_part
                        .get(0..2)
                        .and_then(|h| h.parse().ok())
                        .unwrap_or(0);
                    (date_compact.as_str() == anchor_day && hour >= 20)
                        || (date_compact.as_str() > anchor_day && hour < 4)
                };
                let incoming_has_later_day =
                    activities.iter().any(|act| act.day.as_str() > anchor_day);
                let incoming_ended_after_early_morning = {
                    let time_part = ended_at.split(['T', ' ']).nth(1).unwrap_or("");
                    let hour: u32 = time_part
                        .get(0..2)
                        .and_then(|h| h.parse().ok())
                        .unwrap_or(0);
                    hour >= 4
                };
                let allow_later_day = !incoming_has_later_day
                    || ((extends_id.is_some() || primary_is_late_evening)
                        && !incoming_ended_after_early_morning);

                // Collect activities from any other overlapping row detection may replace so
                // they fold cleanly into `primary_idx` without leaving ghost subset duplicates
                // behind. A row the owner edited or shared is never absorbed, and keeps its
                // activities rather than also lending them to the primary.
                let mut absorbed_rows: Vec<usize> = Vec::new();
                let mut kept_keys: BTreeSet<(String, String, String, String)> = BTreeSet::new();
                let mut extra_acts: Vec<ActivityRef> = Vec::new();
                let mut extra_started: Option<String> = None;
                let mut extra_ended: Option<String> = None;
                for &idx in &matched_indices {
                    if idx == primary_idx {
                        continue;
                    }
                    let absorbable = shared
                        .as_ref()
                        .is_some_and(|shared| detection_may_replace(&rows[idx], shared));
                    if !absorbable {
                        kept_keys.extend(
                            rows[idx]
                                .activities
                                .iter()
                                .map(|act| owned_key(&rows[idx].primary_facet, act)),
                        );
                        continue;
                    }
                    extra_acts.extend(rows[idx].activities.iter().cloned());
                    if extra_started
                        .as_deref()
                        .is_none_or(|s| rows[idx].started_at.as_str() < s)
                    {
                        extra_started = Some(rows[idx].started_at.clone());
                    }
                    if extra_ended
                        .as_deref()
                        .is_none_or(|e| rows[idx].ended_at.as_str() > e)
                    {
                        extra_ended = Some(rows[idx].ended_at.clone());
                    }
                    absorbed_rows.push(idx);
                }

                let replaceable = shared
                    .as_ref()
                    .is_some_and(|shared| detection_may_replace(&rows[primary_idx], shared));
                let existing = &mut rows[primary_idx];
                let prior = restore::words_before(existing);
                let mut added_activities = Vec::new();
                // Whether any candidate activity was left out rather than found in the row.
                let mut skipped_any = false;
                for act in activities.iter().chain(extra_acts.iter()) {
                    let key = owned_key(&existing.primary_facet, act);
                    // Already in the row: nothing to add, and nothing left out.
                    if existing
                        .activities
                        .iter()
                        .any(|cur| owned_key(&existing.primary_facet, cur) == key)
                    {
                        continue;
                    }
                    if (!allow_later_day && act.day.as_str() > anchor_day)
                        || existing
                            .owner_holds
                            .excludes_activity(&existing.primary_facet, act)
                        || kept_keys.contains(&key)
                    {
                        skipped_any = true;
                        continue;
                    }
                    existing.activities.push(act.clone());
                    added_activities.push(act.clone());
                }
                let added_any = !added_activities.is_empty();
                // The same activities can end later than they did: a recording can arrive
                // after detection has run. One can also be deleted while it runs, so the
                // activities as they are now have to reach that end too.
                let ends_later = replaceable
                    && !skipped_any
                    && ended_at > existing.ended_at.as_str()
                    && known_activities_span(root, &existing.primary_facet, &existing.activities)
                        .is_some_and(|(_, ends)| ends.as_str() >= ended_at);
                if !added_any && absorbed_rows.is_empty() && !ends_later {
                    let outcome = if skipped_any {
                        DetectedUpsert::Withheld
                    } else {
                        DetectedUpsert::Current(existing.clone())
                    };
                    return Ok((rows, false, outcome));
                }
                existing.activities.sort();
                // The candidate's times cover activities this row may not have taken, so
                // when it left one out the span comes from what it holds.
                let span = if skipped_any {
                    known_activities_span(root, &existing.primary_facet, &existing.activities)
                } else {
                    Some((started_at.to_owned(), ended_at.to_owned()))
                };
                if let Some((started, ended)) = span {
                    if started < existing.started_at {
                        existing.started_at = started;
                    }
                    if ended > existing.ended_at {
                        existing.ended_at = ended;
                    }
                }
                if let Some(es) = extra_started
                    && es.as_str() < existing.started_at.as_str()
                {
                    existing.started_at = es;
                }
                if let Some(ee) = extra_ended
                    && ee.as_str() > existing.ended_at.as_str()
                {
                    existing.ended_at = ee;
                }
                let span_changed =
                    existing.started_at != prior.started_at || existing.ended_at != prior.ended_at;
                if added_any || span_changed {
                    existing.revision = existing.revision.saturating_add(1);
                    existing.journal_additions.push(JournalAddition {
                        revision: existing.revision,
                        timestamp: now_iso.to_owned(),
                        activities: added_activities,
                        moment_ids: Vec::new(),
                        media_refs: Vec::new(),
                        rewrote_words: span_changed,
                        owner_started: false,
                        prior: Some(prior),
                    });
                    existing.detect_recompose_pending = true;
                }
                existing.updated_at = Some(now_iso.to_owned());
                let updated = existing.clone();

                // Remove absorbed redundant auto-detected duplicate shells in reverse order.
                absorbed_rows.sort_unstable();
                for idx in absorbed_rows.into_iter().rev() {
                    rows.remove(idx);
                }
                return Ok((rows, true, DetectedUpsert::Written(updated)));
            }

            // Filter out any activities explicitly excluded across existing rows on this day.
            let offered = activities.len();
            let filtered: Vec<ActivityRef> = activities
                .into_iter()
                .filter(|act| {
                    !excluded_keys.contains(&owned_key(primary_facet, act))
                        && !rows.iter().any(|existing| {
                            existing
                                .owner_holds
                                .excludes_activity(&existing.primary_facet, act)
                        })
                })
                .collect();
            if filtered.is_empty() {
                return Ok((rows, false, DetectedUpsert::Withheld));
            }
            // What is left of a candidate that overlapped only kept rows is its own Experience.
            let id = if excluded_keys.is_empty() {
                candidate_id
            } else {
                deterministic_experience_id(primary_facet, anchor_day, &filtered)
            };
            if rows.iter().any(|existing| existing.id == id) {
                return Ok((rows, false, DetectedUpsert::Withheld));
            }
            let revision = revision_after_shares(root, primary_facet, anchor_day, &id);

            // As above: the candidate's times can come from an activity left out of it here.
            let (started_at, ended_at) = (filtered.len() < offered)
                .then(|| known_activities_span(root, primary_facet, &filtered))
                .flatten()
                .map(|(start, end)| {
                    (
                        start.max(started_at.to_owned()),
                        end.min(ended_at.to_owned()),
                    )
                })
                .unwrap_or_else(|| (started_at.to_owned(), ended_at.to_owned()));

            let mut record = ExperienceRecord {
                id,
                primary_facet: primary_facet.to_owned(),
                destination_id: Some(facet_id.to_owned()),
                anchor_day: anchor_day.to_owned(),
                started_at,
                ended_at,
                membership_source: MembershipSource::Auto,
                hidden: false,
                owner_holds: OwnerHolds::default(),
                edits: Vec::new(),
                title: title_hint.trim().to_owned(),
                summary: String::new(),
                locations: Vec::new(),
                activities: filtered,
                entity_refs: Vec::new(),
                moments: Vec::new(),
                category: category.map(str::to_owned),
                composed_at: None,
                cut_revision: None,
                cuts_out: Vec::new(),
                created_at: Some(now_iso.to_owned()),
                updated_at: Some(now_iso.to_owned()),
                revision,
                journal_additions: Vec::new(),
                detect_recompose_pending: false,
                owner_edit_revisions: OwnerEditRevisions::default(),
            };
            if revision > 0 {
                // A share still names the one that was here, and this is all new to it.
                let nothing = moments::nothing_said(&record);
                let made = moments::addition(nothing, &record, now_iso, false);
                record.journal_additions.extend(made);
            }
            rows.push(record.clone());
            Ok((rows, true, DetectedUpsert::Written(record)))
        },
    )
}

/// Whether detection may replace `row`: automatic membership the owner never
/// touched (no hide, hold, exclusion or edit) and not shared.
fn detection_may_replace(row: &ExperienceRecord, shared: &BTreeSet<String>) -> bool {
    row.membership_source == MembershipSource::Auto
        && !row.hidden
        && row.owner_holds == OwnerHolds::default()
        && row.owner_edit_revisions.is_empty()
        && !shared.contains(&row.id)
}

/// Ids of this day's Experiences in `facet` that a share names, or `None`
/// when the share record exists but cannot be read.
fn shared_experience_ids(root: &Path, facet: &str, anchor_day: &str) -> Option<BTreeSet<String>> {
    Some(
        shares_of_day(root, facet, anchor_day)?
            .into_keys()
            .collect(),
    )
}

/// The revision a row made again under `id` starts from. A share outlives the row
/// it was made from: from zero, what is written next would pass for what the owner
/// looked over before, and a moment could get an id they left out.
fn revision_after_shares(root: &Path, facet: &str, anchor_day: &str, id: &str) -> u64 {
    shares_of_day(root, facet, anchor_day)
        .and_then(|shares| shares.get(id).copied())
        .map_or(0, |reviewed| reviewed.saturating_add(1))
}

/// Replace this day's automatic Experiences in `primary_facet` with what a
/// fresh detection made, before its `candidates` are upserted.
///
/// Every row [`detection_may_replace`] allows is retired unless one candidate
/// holds all of its activities. So a candidate that only extends a row still
/// merges into it and keeps its id, while a grouping detection now splits,
/// narrows or no longer makes is replaced rather than folded into. Pass an
/// empty `candidates` when detection examined the facet and found nothing.
/// Returns the retired ids.
pub fn retire_regrouped_auto_experiences(
    root: &Path,
    primary_facet: &str,
    anchor_day: &str,
    candidates: &[Vec<ActivityRef>],
) -> Result<Vec<String>, ExperienceStoreError> {
    let mut candidate_keys = Vec::with_capacity(candidates.len());
    for activities in candidates {
        let mut activities = activities.clone();
        normalize_activity_refs(primary_facet, &mut activities)?;
        candidate_keys.push(
            activities
                .iter()
                .filter(|act| act.effective_facet(primary_facet) == primary_facet)
                .map(|act| owned_key(primary_facet, act))
                .collect::<BTreeSet<_>>(),
        );
    }
    locked_modify_experiences(
        root,
        primary_facet,
        anchor_day,
        true,
        false,
        |rows, _facet_id| {
            // Under the lock, as in the upsert.
            let Some(shared) = shared_experience_ids(root, primary_facet, anchor_day) else {
                return Ok((rows, false, Vec::new()));
            };
            let mut retired = Vec::new();
            let mut kept = Vec::with_capacity(rows.len());
            for row in rows {
                let keys: BTreeSet<_> = row
                    .activities
                    .iter()
                    .map(|act| owned_key(&row.primary_facet, act))
                    .collect();
                let reproduced = candidate_keys.iter().any(|c| c.is_superset(&keys));
                if !keys.is_empty() && detection_may_replace(&row, &shared) && !reproduced {
                    retired.push(row.id);
                } else {
                    kept.push(row);
                }
            }
            let changed = !retired.is_empty();
            Ok((kept, changed, retired))
        },
    )
}

/// Whether any facet holds, on `anchor_day`, an automatic Experience detection
/// may replace that is larger than current detection makes one: more than
/// `max_activities` activities, or longer than `max_span_hours`.
pub fn day_holds_oversized_auto_experience(
    root: &Path,
    anchor_day: &str,
    max_activities: usize,
    max_span_hours: i64,
) -> bool {
    let Ok(facets) = super::map::list_facet_directories(root) else {
        return false;
    };
    facets.iter().any(|facet| {
        let Ok(rows) = load_experiences(root, facet, anchor_day, true) else {
            return false;
        };
        let oversized: Vec<&ExperienceRecord> = rows
            .iter()
            .filter(|row| {
                row.activities.len() > max_activities
                    || span_hours(&row.started_at, &row.ended_at)
                        .is_some_and(|hours| hours > max_span_hours)
            })
            .collect();
        if oversized.is_empty() {
            return false;
        }
        let Some(shared) = shared_experience_ids(root, facet, anchor_day) else {
            return false;
        };
        oversized
            .into_iter()
            .any(|row| detection_may_replace(row, &shared))
    })
}

/// A stored time to the minute: `YYYY-MM-DD HH:MM`, or an ISO-8601 local time.
fn civil_minute(value: &str) -> Option<jiff::civil::DateTime> {
    let value = value.trim().trim_end_matches('Z');
    let value = value.get(..16).unwrap_or(value).replace(' ', "T");
    format!("{value}:00").parse().ok()
}

fn span_hours(started_at: &str, ended_at: &str) -> Option<i64> {
    Some(
        civil_minute(started_at)?
            .duration_until(civil_minute(ended_at)?)
            .as_secs()
            / 3600,
    )
}

/// Include staged names even when the normal folder no longer exists.
/// Ordinary segment discovery omits them. A failed removal can leave only
/// the staging folder, including after the recording has been erased.
fn removed_on_day(root: &Path, day: &str) -> Option<Vec<(String, String, String)>> {
    use solstone_core_format::segment::{STAGED_REMOVAL_PREFIX, segment_key};
    use solstone_core_journal_io::{DEFAULT_STREAM, day_path};
    use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};

    let path = day_path(root, day, false).ok()?;
    let entries = match std::fs::read_dir(path) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Some(vec![]),
        Err(_) => return None,
    };
    let mut removed = Vec::new();
    let mut inspect = |entry: &std::fs::DirEntry, stream: &str| {
        let name = entry.file_name();
        let name = name.to_str()?;
        let staged = name.strip_prefix(STAGED_REMOVAL_PREFIX);
        let Some(key) = segment_key(staged.unwrap_or(name)) else {
            return Some(false);
        };
        if staged.is_some()
            || !matches!(
                owner_deletion_state(&entry.path()),
                Ok(OwnerDeletionState::Live)
            )
        {
            removed.push((day.to_owned(), stream.to_owned(), key));
        }
        Some(true)
    };
    for entry in entries {
        let entry = entry.ok()?;
        if inspect(&entry, DEFAULT_STREAM)?
            || entry.file_name() == "health"
            || !entry.path().metadata().ok()?.is_dir()
        {
            continue;
        }
        let stream = entry.file_name();
        for segment in std::fs::read_dir(entry.path()).ok()? {
            inspect(&segment.ok()?, stream.to_str()?)?;
        }
    }
    Some(removed)
}

/// A delete on an older journal could skip a damaged day. Check under the
/// Experience lock. The unread row could have used any part of its stream.
/// Each waiting copy can also cite recordings independently of its activities.
fn settle_rewrite(
    root: &Path,
    record: &mut ExperienceRecord,
    prior: &mut solstone_core_format::content::experiences::ExperienceWordsSnapshot,
    rewrite: &ExperienceRewrite,
) -> (BTreeSet<String>, bool) {
    use solstone_core_removals::Unit;

    let mut stay = rewrite.untold_moments.clone();
    if rewrite.unread.is_empty() && rewrite.removed.is_empty() {
        return (stay, false);
    }
    let mut days = BTreeSet::new();
    let mut check_mail = false;
    // A mixed moment can still tell what a different constituent lost,
    // even if its surviving recordings were readable this time.
    let backing = record
        .moments
        .iter()
        .filter(|m| stay.contains(&m.id))
        .flat_map(|m| &m.activity_refs)
        .chain(&rewrite.unread);
    for act in backing.clone().chain(&rewrite.removed) {
        days.insert(act.day.as_str());
        check_mail |= act.stream.is_empty() || act.stream == "import.email";
    }
    let earlier = record
        .journal_additions
        .iter()
        .filter_map(|add| add.prior.as_ref());
    for m in record
        .moments
        .iter()
        .chain(earlier.flat_map(|said| &said.moments))
    {
        for name in m.segment_refs.iter().chain(&m.media_refs) {
            let mut parts = name.split('/');
            if let (Some(day), Some(stream)) = (parts.next(), parts.next()) {
                days.insert(day);
                check_mail |= matches!(stream, "import.email" | STREAMLESS_REF_STREAM);
            }
        }
    }
    let mut removed = Vec::new();
    let mut unknown = BTreeSet::new();
    for &day in &days {
        if let Some(found) = removed_on_day(root, day) {
            removed.extend(found);
        } else {
            unknown.insert(day);
        }
    }
    // Mailbox deletions can leave the rest of the segment in place.
    if check_mail {
        match solstone_core_removals::history(root, usize::MAX) {
            Ok(history) if history.entries.len() == history.total => {
                for entry in history.entries {
                    if let Unit::Email { day, segment } | Unit::EmailAttachment { day, segment } =
                        entry.unit
                        && days.contains(day.as_str())
                    {
                        removed.push((day, "import.email".to_owned(), segment));
                    }
                }
            }
            _ => unknown.extend(days.iter().copied()),
        }
    }
    let names = cited_as(root, &removed);
    let facet = &record.primary_facet;
    let at_risk = backing.filter(|act| {
        unknown.contains(act.day.as_str())
            || removed.iter().any(|(day, stream, _)| {
                *day == act.day && (act.stream.is_empty() || act.stream == *stream)
            })
    });
    let affected: BTreeSet<_> = at_risk
        .chain(&rewrite.removed)
        .map(|a| touched_key(facet, a))
        .collect();
    let uncertain: BTreeSet<String> = unknown.into_iter().map(str::to_owned).collect();
    let cites = |m: &ExperienceMoment| {
        m.segment_refs.iter().chain(&m.media_refs).any(|name| {
            names.contains(name)
                || name
                    .split('/')
                    .next()
                    .is_some_and(|d| uncertain.contains(d))
        }) || m
            .activity_refs
            .iter()
            .any(|a| affected.contains(&touched_key(facet, a)))
    };
    let held = &record.owner_holds;
    let dropped: Vec<_> = record
        .moments
        .iter()
        .filter(|m| !held.moment_ids.contains(&m.id) && cites(m))
        .collect();
    for m in &dropped {
        stay.remove(&m.id);
    }
    let old = |m: &ExperienceMoment| {
        !held.moment_ids.contains(&m.id)
            && (cites(m)
                || dropped
                    .iter()
                    .any(|lost| lost.id == m.id || moments::says_the_same(lost, m)))
    };
    let missed = !affected.is_empty()
        || !dropped.is_empty()
        || record
            .journal_additions
            .iter()
            .filter_map(|add| add.prior.as_ref())
            .any(|said| said.moments.iter().any(old));
    if missed {
        for said in record
            .journal_additions
            .iter_mut()
            .filter_map(|add| add.prior.as_mut())
            .chain([prior])
        {
            said.moments.retain(|m| !old(m));
            if !held.title {
                said.title.clear();
            }
            if !held.summary {
                said.summary.clear();
            }
        }
    }
    (stay, missed)
}

/// The moments of `record` the composer can't write again, though none of what they
/// rest on is gone. `told` has the activities that are there, and whether it gets them.
///
/// None after a delete: they could tell what the deleted recording said, and nothing
/// would write over that. And not one that rests on an activity that's gone, or that
/// lost one to the owner since the last compose: it could tell of that. Nor one the owner
/// let go of since: held, it was never written again, and what it lost before that
/// compose isn't known here. What the owner holds stays anyway.
fn untold_moments(
    record: &ExperienceRecord,
    told: &BTreeMap<(String, String, String), bool>,
) -> BTreeSet<String> {
    if restore::cut_since_composed(record) {
        return BTreeSet::new();
    }
    let mut lost = BTreeSet::new();
    let since = record.edits.iter().rev();
    for edit in
        since.take_while(|edit| edit.get("actor").and_then(Value::as_str) != Some(COMPOSE_ACTOR))
    {
        let texts = |key: &str| {
            let list = edit.get(key).and_then(Value::as_array);
            list.into_iter().flatten().filter_map(Value::as_str)
        };
        lost.extend(texts(EDIT_TRIMMED));
        for field in texts("fields") {
            // An older edit of the activities doesn't say which moments lost one.
            let unsaid = field == "activities" && edit.get(EDIT_TRIMMED).is_none();
            if unsaid || field == "release_hold:moments" {
                return BTreeSet::new();
            }
            lost.extend(field.strip_prefix("release_hold:moment:"));
        }
    }
    let moments = record.moments.iter().filter(|moment| {
        let refs = moment.activity_refs.iter();
        let rests_on: Option<Vec<bool>> = refs
            .map(|act| told.get(&touched_key(&record.primary_facet, act)).copied())
            .collect();
        !record.owner_holds.moment_ids.contains(&moment.id)
            && !lost.contains(moment.id.as_str())
            && rests_on.is_some_and(|told| told.contains(&false))
    });
    moments.map(|moment| moment.id.clone()).collect()
}

/// Apply Talent 2 (`experience_compose`) output onto a stored Experience while preserving
/// every owner-held field and every owner-held moment whose backing activities still live.
///
/// `loaded` is the row the words were composed from. When the stored row is no
/// longer exactly that, nothing is written and the answer is `None`: a recording
/// may have been deleted since, and the words could still tell what it said. The
/// row's `composed_at` stays as it was, so what asked for the words still does.
pub fn apply_composed_experience(
    root: &Path,
    loaded: &ExperienceRecord,
    composed: ComposedExperienceUpdate,
    now_iso: &str,
) -> Result<Option<ExperienceRecord>, ExperienceStoreError> {
    apply_partly_composed_experience(
        root,
        loaded,
        &ExperienceRewrite::default(),
        composed,
        now_iso,
    )
}

/// [`apply_composed_experience`], for words composed from
/// [`ExperienceCompositionInputs`] with this input evidence. Untold moments stay,
/// even if the composer could be told of them by now, unless a deletion could have affected them.
pub fn apply_partly_composed_experience(
    root: &Path,
    loaded: &ExperienceRecord,
    rewrite: &ExperienceRewrite,
    composed: ComposedExperienceUpdate,
    now_iso: &str,
) -> Result<Option<ExperienceRecord>, ExperienceStoreError> {
    let (facet, anchor_day, exp_id) = (&loaded.primary_facet, &loaded.anchor_day, &loaded.id);
    validate_exp_id(exp_id)?;
    locked_modify_experiences(root, facet, anchor_day, false, true, |mut rows, _| {
        let Some(existing) = rows.iter_mut().find(|row| row.id == *exp_id) else {
            return Err(ExperienceStoreError::MissingExperience {
                facet: facet.clone(),
                anchor_day: anchor_day.clone(),
                id: exp_id.clone(),
            });
        };
        if existing != loaded {
            return Ok((rows, false, None));
        }
        let mut prior = restore::words_before(existing);
        // A delete left words here that this compose is to put right.
        let cut = restore::cut_since_composed(existing);
        let written_before = cut || existing.composed_at.is_some();
        let hides_one = {
            let facet = &existing.primary_facet;
            let mut activities = existing.activities.iter();
            activities.any(|act| activity_may_be_hidden(root, facet, act))
        };
        // A hidden or mismatched row can disappear while the writer works.
        let owner_started = written_before
            && !existing.detect_recompose_pending
            && !hides_one
            && !rewrite.needs_review;
        let (stay, missed_delete) = settle_rewrite(root, existing, &mut prior, rewrite);
        let live_keys: BTreeSet<(String, String, String, String)> = existing
            .activities
            .iter()
            .map(|act| owned_key(&existing.primary_facet, act))
            .collect();

        // The history names only what was written, so a title the composer gave
        // no answer for is never taken for one it made.
        let mut fields = Vec::new();
        if !existing.owner_holds.title && !composed.title.trim().is_empty() {
            existing.title = composed.title.trim().to_owned();
            fields.push("title");
        } else if !existing.owner_holds.title && (existing.cut_revision.is_some() || missed_delete)
        {
            // Nothing else would write over what a deleted recording may have given.
            existing.title.clear();
        }
        if !existing.owner_holds.summary && !composed.summary.trim().is_empty() {
            existing.summary = composed.summary.trim().to_owned();
            fields.push("summary");
        } else if !existing.owner_holds.summary && missed_delete {
            existing.summary.clear();
        }
        if !restore::owner_set_places(existing) {
            existing.locations = composed.locations;
            fields.push("locations");
        }
        fields.extend(["entity_refs", "moments"]);
        existing.entity_refs = composed.entity_refs;

        // Preserve owner-held moments whose backing activities remain live (or custom moments
        // with empty activity_refs); replace all unheld moments with newly composed ones.
        let held_moments: Vec<ExperienceMoment> = existing
            .moments
            .iter()
            .filter(|moment| {
                existing.owner_holds.moment_ids.contains(&moment.id)
                    && (moment.activity_refs.is_empty()
                        || moment.activity_refs.iter().any(|act| {
                            live_keys.contains(&owned_key(&existing.primary_facet, act))
                        }))
            })
            .cloned()
            .collect();
        existing.revision = existing.revision.saturating_add(1);
        existing.moments = moments::settled(
            existing,
            held_moments,
            &stay,
            composed.moments,
            existing.revision,
        );

        if let Some(started) = composed.started_at
            && !started.is_empty()
        {
            existing.started_at = started;
        }
        if let Some(ended) = composed.ended_at
            && !ended.is_empty()
        {
            existing.ended_at = ended;
        }
        existing.detect_recompose_pending = false;
        if cut || missed_delete {
            moments::drop_gone(&mut prior, existing);
        }
        let wrote = moments::addition(prior, existing, now_iso, owner_started);
        existing.journal_additions.extend(wrote);
        existing.composed_at = Some(now_iso.to_owned());
        existing.cut_revision = None;
        existing.updated_at = Some(now_iso.to_owned());
        existing.edits.push(json!({
            "timestamp": now_iso,
            "actor": COMPOSE_ACTOR,
            "fields": fields,
            "revision": existing.revision
        }));
        let out = existing.clone();
        Ok((rows, true, Some(out)))
    })
}

/// Apply direct owner edits (`title`, `summary`, `locations`, `moments`, and/or `release_holds`),
/// stamping `owner:update` / `cli:update` and updating `owner_holds`.
pub fn update_experience_direct(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    exp_id: &str,
    patch: ExperienceDirectPatch,
    actor: &str,
    now_iso: &str,
) -> Result<ExperienceRecord, ExperienceStoreError> {
    validate_exp_id(exp_id)?;
    let wake_shares = patch.release_holds.is_empty();
    locked_modify_experiences_inner(
        root,
        facet,
        anchor_day,
        false,
        true,
        wake_shares,
        |mut rows, _| {
            let Some(existing) = rows.iter_mut().find(|row| row.id == exp_id) else {
                return Err(ExperienceStoreError::MissingExperience {
                    facet: facet.to_owned(),
                    anchor_day: anchor_day.to_owned(),
                    id: exp_id.to_owned(),
                });
            };
            if patch
                .expected_revision
                .is_some_and(|expected| expected != existing.revision)
            {
                return Err(ExperienceStoreError::Changed {
                    id: exp_id.to_owned(),
                });
            }
            let mut fields = Vec::new();
            let mut before = Map::new();
            let mut set = Map::new();
            let mut edited_title = false;
            let mut edited_summary = false;
            let mut edited_locations = false;
            let mut edited_moments = false;
            let mut took_one_out = false;
            let mut changed_moment_ids: Vec<String> = Vec::new();
            let mut surviving_moment_ids: Option<BTreeSet<String>> = None;

            if let Some(title) = patch.title {
                let trimmed = title.trim().to_owned();
                before.insert("title".to_owned(), Value::String(existing.title.clone()));
                set.insert("title".to_owned(), Value::String(trimmed.clone()));
                existing.title = trimmed;
                existing.owner_holds.title = true;
                edited_title = true;
                fields.push("title".to_owned());
            }
            if let Some(summary) = patch.summary {
                let trimmed = summary.trim().to_owned();
                before.insert(
                    "summary".to_owned(),
                    Value::String(existing.summary.clone()),
                );
                set.insert("summary".to_owned(), Value::String(trimmed.clone()));
                existing.summary = trimmed;
                existing.owner_holds.summary = true;
                edited_summary = true;
                fields.push("summary".to_owned());
            }
            if let Some(locations) = patch.locations {
                before.insert("locations".to_owned(), json!(existing.locations));
                let clean: Vec<String> = locations
                    .into_iter()
                    .map(|v| v.trim().to_owned())
                    .filter(|v| !v.is_empty())
                    .collect();
                set.insert("locations".to_owned(), json!(clean));
                existing.locations = clean;
                edited_locations = true;
                fields.push("locations".to_owned());
            }
            if let Some(new_moments) = patch.moments {
                before.insert("moments".to_owned(), json!(existing.moments));
                let prev_by_id: BTreeMap<String, ExperienceMoment> = existing
                    .moments
                    .iter()
                    .map(|m| (m.id.clone(), m.clone()))
                    .collect();
                let new_ids: BTreeSet<String> = new_moments.iter().map(|m| m.id.clone()).collect();
                // Drop holds for moments the owner deleted; stamp holds for added or edited moments.
                existing
                    .owner_holds
                    .moment_ids
                    .retain(|mid| new_ids.contains(mid));
                for moment in &new_moments {
                    let changed = prev_by_id.get(&moment.id).is_none_or(|prev| prev != moment);
                    if changed {
                        existing.owner_holds.moment_ids.insert(moment.id.clone());
                        changed_moment_ids.push(moment.id.clone());
                    }
                }
                took_one_out = prev_by_id.keys().any(|id| !new_ids.contains(id));
                surviving_moment_ids = Some(new_ids);
                edited_moments = true;
                set.insert("moments".to_owned(), json!(new_moments));
                existing.moments = new_moments;
                fields.push("moments".to_owned());
            }
            for hold in &patch.release_holds {
                match hold.as_str() {
                    "title" => {
                        existing.owner_holds.title = false;
                        if !edited_title {
                            existing.owner_edit_revisions.title = 0;
                        }
                        fields.push("release_hold:title".to_owned());
                    }
                    "summary" => {
                        existing.owner_holds.summary = false;
                        if !edited_summary {
                            existing.owner_edit_revisions.summary = 0;
                        }
                        fields.push("release_hold:summary".to_owned());
                    }
                    "activities" => {
                        existing.owner_holds.activities = false;
                        fields.push("release_hold:activities".to_owned());
                    }
                    "moments" => {
                        existing.owner_holds.moment_ids.clear();
                        if !edited_moments {
                            existing.owner_edit_revisions.moment_ids.clear();
                        }
                        fields.push("release_hold:moments".to_owned());
                    }
                    other if other.starts_with("moment:") => {
                        let mid = &other["moment:".len()..];
                        existing.owner_holds.moment_ids.remove(mid);
                        if !changed_moment_ids.iter().any(|id| id == mid) {
                            existing.owner_edit_revisions.moment_ids.remove(mid);
                        }
                        fields.push(format!("release_hold:{other}"));
                    }
                    _ => {}
                }
            }
            if fields.is_empty() {
                let unchanged = existing.clone();
                return Ok((rows, false, unchanged));
            }
            existing.revision = existing.revision.saturating_add(1);
            let rev = existing.revision;
            if edited_title {
                existing.owner_edit_revisions.title = rev;
            }
            if edited_summary {
                existing.owner_edit_revisions.summary = rev;
            }
            if edited_locations {
                existing.owner_edit_revisions.locations = rev;
            }
            moments::keep_taken_out(existing);
            if took_one_out && existing.owner_edit_revisions.moment_taken_out == 0 {
                existing.owner_edit_revisions.moment_taken_out = rev;
            }
            if let Some(new_ids) = surviving_moment_ids {
                existing.owner_edit_revisions.moments = rev;
                existing
                    .owner_edit_revisions
                    .moment_ids
                    .retain(|mid, _| new_ids.contains(mid));
                for mid in changed_moment_ids {
                    existing.owner_edit_revisions.moment_ids.insert(mid, rev);
                }
            }
            let mut edit = Map::new();
            edit.insert("timestamp".to_owned(), Value::String(now_iso.to_owned()));
            edit.insert("actor".to_owned(), Value::String(actor.to_owned()));
            edit.insert("fields".to_owned(), json!(fields));
            if !before.is_empty() {
                edit.insert(EDIT_BEFORE.to_owned(), Value::Object(before));
            }
            if !set.is_empty() {
                edit.insert(EDIT_SET.to_owned(), Value::Object(set));
            }
            if let Some(note) = patch.note.filter(|v| !v.trim().is_empty()) {
                edit.insert("note".to_owned(), Value::String(note));
            }
            existing.edits.push(Value::Object(edit));
            existing.updated_at = Some(now_iso.to_owned());
            let out = existing.clone();
            Ok((rows, true, out))
        },
    )
}

/// Structural owner edit adding and/or removing constituent activities (supports cross-facet add).
/// Locks `activities` membership, records removed IDs in `excluded_activities`, drops unheld
/// moments whose backing activities were all removed, and preserves held fields/moments.
pub fn mutate_experience_activities(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    exp_id: &str,
    mut mutation: ExperienceActivitiesMutation,
    actor: &str,
    now_iso: &str,
) -> Result<ExperienceRecord, ExperienceStoreError> {
    validate_exp_id(exp_id)?;
    normalize_activity_refs(facet, &mut mutation.add)?;
    normalize_activity_refs(facet, &mut mutation.remove)?;

    locked_modify_experiences_inner(
        root,
        facet,
        anchor_day,
        false,
        true,
        false,
        |mut rows, _| {
            let Some(existing) = rows.iter_mut().find(|row| row.id == exp_id) else {
                return Err(ExperienceStoreError::MissingExperience {
                    facet: facet.to_owned(),
                    anchor_day: anchor_day.to_owned(),
                    id: exp_id.to_owned(),
                });
            };
            let pfacet = existing.primary_facet.clone();
            let before_acts = existing.activities.clone();

            let remove_keys: BTreeSet<(String, String, String, String)> = mutation
                .remove
                .iter()
                .map(|act| owned_key(&pfacet, act))
                .collect();
            let mut next_acts = existing.activities.clone();
            next_acts.retain(|act| !remove_keys.contains(&owned_key(&pfacet, act)));
            for removed in &mutation.remove {
                existing.owner_holds.add_excluded(&pfacet, removed.clone());
            }
            for added in &mutation.add {
                existing.owner_holds.clear_excluded(&pfacet, added);
                let key = owned_key(&pfacet, added);
                if !next_acts.iter().any(|cur| owned_key(&pfacet, cur) == key) {
                    next_acts.push(added.clone());
                }
            }
            if next_acts.is_empty() {
                return Err(ExperienceStoreError::EmptyActivities);
            }
            next_acts.sort();

            let live_keys: BTreeSet<(String, String, String, String)> = next_acts
                .iter()
                .map(|act| owned_key(&pfacet, act))
                .collect();

            // Drop unheld moments whose backing activity_refs were ALL removed; prune removed refs.
            let held_moment_ids = existing.owner_holds.moment_ids.clone();
            // One that keeps others can still tell of what was removed, so it is named.
            let mut trimmed = Vec::new();
            existing.moments.retain_mut(|moment| {
                let refs = moment.activity_refs.len();
                let had_refs = refs > 0;
                moment
                    .activity_refs
                    .retain(|act| live_keys.contains(&owned_key(&pfacet, act)));
                if moment.activity_refs.len() < refs {
                    trimmed.push(moment.id.clone());
                }
                if had_refs
                    && moment.activity_refs.is_empty()
                    && !held_moment_ids.contains(&moment.id)
                {
                    return false;
                }
                true
            });

            existing.activities = next_acts;
            existing.membership_source = MembershipSource::Owner;
            existing.owner_holds.activities = true;
            let (started_at, ended_at) =
                compute_activities_span(root, &pfacet, &existing.activities);
            existing.started_at = started_at;
            existing.ended_at = ended_at;
            existing.revision = existing.revision.saturating_add(1);
            existing.owner_edit_revisions.activities = existing.revision;
            existing.updated_at = Some(now_iso.to_owned());

            let mut edit = Map::new();
            edit.insert("timestamp".to_owned(), Value::String(now_iso.to_owned()));
            edit.insert("actor".to_owned(), Value::String(actor.to_owned()));
            edit.insert("fields".to_owned(), json!(["activities"]));
            edit.insert(EDIT_BEFORE.to_owned(), json!({"activities": before_acts}));
            edit.insert(
                EDIT_SET.to_owned(),
                json!({"activities": existing.activities}),
            );
            edit.insert(EDIT_TRIMMED.to_owned(), json!(trimmed));
            if let Some(note) = mutation.note.filter(|v| !v.trim().is_empty()) {
                edit.insert("note".to_owned(), Value::String(note));
            }
            existing.edits.push(Value::Object(edit));

            let out = existing.clone();
            Ok((rows, true, out))
        },
    )
}

/// Mute (`hidden = true`) or unmute (`hidden = false`) an Experience without hard-deleting it.
#[allow(clippy::too_many_arguments)]
pub fn set_experience_hidden(
    root: &Path,
    facet: &str,
    anchor_day: &str,
    exp_id: &str,
    hidden: bool,
    actor: &str,
    reason: Option<&str>,
    now_iso: &str,
) -> Result<ExperienceRecord, ExperienceStoreError> {
    validate_exp_id(exp_id)?;
    locked_modify_experiences(root, facet, anchor_day, false, true, |mut rows, _| {
        let Some(existing) = rows.iter_mut().find(|row| row.id == exp_id) else {
            return Err(ExperienceStoreError::MissingExperience {
                facet: facet.to_owned(),
                anchor_day: anchor_day.to_owned(),
                id: exp_id.to_owned(),
            });
        };
        let was_hidden = existing.hidden;
        existing.hidden = hidden;
        existing.revision = existing.revision.saturating_add(1);
        existing.updated_at = Some(now_iso.to_owned());
        let mut edit = Map::new();
        edit.insert("timestamp".to_owned(), Value::String(now_iso.to_owned()));
        edit.insert("actor".to_owned(), Value::String(actor.to_owned()));
        edit.insert("fields".to_owned(), json!(["hidden"]));
        edit.insert(EDIT_BEFORE.to_owned(), json!({"hidden": was_hidden}));
        edit.insert(EDIT_SET.to_owned(), json!({"hidden": hidden}));
        if let Some(reason) = reason.filter(|v| !v.trim().is_empty()) {
            edit.insert("note".to_owned(), Value::String(reason.to_owned()));
        }
        existing.edits.push(Value::Object(edit));
        let out = existing.clone();
        Ok((rows, true, out))
    })
}

/// The actor an Experience's history names for what its composer wrote.
pub const COMPOSE_ACTOR: &str = "experience_compose";

/// In an edit of the activities: the moments that lost one of theirs by it, if any. An
/// edit without it is from before this was kept.
const EDIT_TRIMMED: &str = "trimmed_moments";

/// The stream the Experience composer writes into `segment_refs`/`media_refs`
/// for an activity that names no stream.
pub const STREAMLESS_REF_STREAM: &str = "audio";

/// Cascade trashed segments and/or retired activities across all facets' Experiences.
///
/// - Prunes dead `segment_refs`, `media_refs`, and trashed/missing `activities`.
/// - If `>= 1` constituent activity remains live, strips unheld derived prose/moments
///   touching the removed span and returns coordinates for `OwnerAsk` re-composition.
/// - If `0` constituent activities remain live, retires the Experience row cleanly.
///
/// `touched_activities` names `(day, facet, id)` for every activity row that sat
/// over the removed span, whether it was narrowed or removed. An Experience over
/// one of them is touched even when no moment ref names a removed segment: moment
/// refs are a sample, and a streamless row's refs carry the `audio` placeholder.
///
/// An Experience is found by the days it names, whichever it is filed under. One
/// that can't be read or written keeps no other from being cut.
pub fn cascade_experiences_for_removed_segments(
    root: &Path,
    removed_segments: &[(String, String, String)],
    removed_activities: &[(String, String, String, String)],
    touched_activities: &[(String, String, String)],
    by: CutBy,
    days: &mut ExperienceDays,
    now_iso: &str,
) -> Result<ExperienceCascadeResult, ExperienceStoreError> {
    let mut result = ExperienceCascadeResult::default();
    if removed_segments.is_empty() && removed_activities.is_empty() && touched_activities.is_empty()
    {
        return Ok(result);
    }

    let seg_keys = cited_as(root, removed_segments);
    let touched: BTreeSet<(String, String, String)> = touched_activities.iter().cloned().collect();
    let seg_days: BTreeSet<String> = removed_segments
        .iter()
        .map(|(day, _, _)| day.clone())
        .chain(removed_activities.iter().map(|(day, _, _, _)| day.clone()))
        .chain(touched_activities.iter().map(|(day, _, _)| day.clone()))
        .collect();
    let mut candidate_anchor_days = seg_days.clone();
    for day in &seg_days {
        if let Some(prev) = prev_day_key(day) {
            candidate_anchor_days.insert(prev);
        }
    }
    let removed_act_set: BTreeSet<(String, String, String, String)> =
        removed_activities.iter().cloned().collect();

    let (CutBy::Trash(cut_by) | CutBy::ForGood(cut_by)) = by;
    let facets = crate::list_declared_facet_names(root)?;
    for facet in facets {
        let stems = match list_experience_day_stems(root, &facet) {
            Ok(stems) => stems,
            Err(error) => {
                result.failed.push(format!("{facet}: {error}"));
                continue;
            }
        };
        for anchor_day in stems {
            let near = candidate_anchor_days.contains(&anchor_day);
            let current = experience_day_path(root, &facet, &anchor_day).and_then(|path| {
                if !near && !days.name(&path, &seg_days)? {
                    return Ok(None);
                }
                read_facet_day(root, &facet, &path).map(|(day, _)| Some(day))
            });
            let current = match current {
                Ok(Some(current)) => current,
                Ok(None) => continue,
                Err(error) => {
                    result.failed.push(format!("{facet}/{anchor_day}: {error}"));
                    continue;
                }
            };
            if current
                .kept
                .iter()
                .any(|(_, line)| !named_days(line).is_disjoint(&seg_days))
            {
                result.failed.push(format!(
                    "{facet}/{anchor_day}: a line that can't be read names a deleted day"
                ));
            }
            // Check quickly whether any row touches the removed segments/activities.
            let unread = UnreadDays::new(root, removed_segments);
            let touches = current.rows.iter().any(|exp| {
                let touched = unread.touched_by(exp, &touched);
                experience_touches_removed(
                    root,
                    exp,
                    &seg_keys,
                    &seg_days,
                    &removed_act_set,
                    &touched,
                )
            });
            if !touches {
                continue;
            }

            let cut = locked_modify_experiences_inner(
                root,
                &facet,
                &anchor_day,
                false,
                true,
                false,
                |rows, _| {
                    let mut next = Vec::with_capacity(rows.len());
                    let mut snaps = Vec::new();
                    let mut recomposes = Vec::new();
                    let mut retired = Vec::new();
                    let mut any_changed = false;
                    let unread = UnreadDays::new(root, removed_segments);

                    for mut exp in rows {
                        // What the delete says it was over, it had read.
                        let had_row = &touched;
                        let touched = unread.touched_by(&exp, had_row);
                        if !experience_touches_removed(
                            root,
                            &exp,
                            &seg_keys,
                            &seg_days,
                            &removed_act_set,
                            &touched,
                        ) {
                            next.push(exp);
                            continue;
                        }
                        snaps.push(exp.clone());
                        any_changed = true;
                        let pfacet = exp.primary_facet.clone();

                        // Prune activities that were explicitly removed or are no longer on
                        // disk. One of a day nothing was deleted from isn't this delete's.
                        let still_backed = cut_recordings(&mut exp, &seg_keys, &touched, |act| {
                            !removed_act_set.contains(&owned_key(&pfacet, act))
                                && (!seg_days.contains(&act.day)
                                    || activity_on_disk(root, &pfacet, act, false).unwrap_or_else(
                                        || !had_row.contains(&touched_key(&pfacet, act)),
                                    ))
                        });
                        // With only rows the composer can't read left, nothing would ever
                        // write over the title the removed recording gave.
                        if !still_backed
                            || !exp
                                .activities
                                .iter()
                                .any(|act| activity_composable(root, &pfacet, act))
                        {
                            retired.push(exp.id.clone());
                            continue;
                        }
                        if let Some((started_at, ended_at)) =
                            shown_activities_span(root, &pfacet, &exp.activities)
                        {
                            exp.started_at = started_at;
                            exp.ended_at = ended_at;
                        }
                        respan_priors(root, &mut exp);
                        exp.revision = exp.revision.saturating_add(1);
                        exp.composed_at = None;
                        exp.cut_revision = Some(exp.revision);
                        // One that stopped and ran again, or cut here on two days, is still the
                        // one delete, as of the last time.
                        match exp.cuts_out.iter_mut().find(|cut| cut.by == cut_by) {
                            Some(cut) => cut.revision = exp.revision,
                            None => exp.cuts_out.push(ExperienceCut {
                                by: cut_by.to_owned(),
                                revision: exp.revision,
                            }),
                        }
                        if matches!(by, CutBy::ForGood(_)) {
                            // Whatever is in its history was there before this.
                            forget_until(&mut exp, None);
                        }
                        exp.updated_at = Some(now_iso.to_owned());
                        recomposes.push((pfacet, exp.anchor_day.clone(), exp.id.clone()));
                        next.push(exp);
                    }
                    Ok((next, any_changed, (snaps, recomposes, retired, any_changed)))
                },
            );
            let (snaps, recomposes, retired, changed) = match cut {
                Ok(cut) => cut,
                Err(error) => {
                    result.failed.push(format!("{facet}/{anchor_day}: {error}"));
                    result.unsaved = result.unsaved.max(error.unsaved());
                    continue;
                }
            };
            if changed {
                result.snapshots.extend(snaps);
                result.recompose.extend(recomposes);
                result.retired_ids.extend(retired);
                result
                    .changed_files
                    .push(format!("facets/{facet}/experiences/{anchor_day}.jsonl"));
            }
        }
    }
    Ok(result)
}

/// How moments cite these segments, as `(day, stream, key)`. The composer writes
/// `{day}/audio/{key}` for an activity that names no stream. It stands for the segment
/// unless a live `audio` stream segment holds the same key that day.
fn cited_as(root: &Path, segments: &[(String, String, String)]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for (day, stream, seg) in segments {
        names.insert(format!("{day}/{stream}/{seg}"));
        if stream != STREAMLESS_REF_STREAM
            && !solstone_core_segment::segment_live(root, day, STREAMLESS_REF_STREAM, seg)
        {
            names.insert(format!("{day}/{STREAMLESS_REF_STREAM}/{seg}"));
        }
    }
    names
}

/// What a delete for good takes of each Experience the trash keeps a copy of, given as
/// [`cascade_experiences_for_removed_segments`] is given it. `None` for one it isn't in.
pub fn taken_from_kept_experiences(
    root: &Path,
    kept: &[ExperienceRecord],
    removed_segments: &[(String, String, String)],
    removed_activities: &[(String, String, String, String)],
    touched_activities: &[(String, String, String)],
) -> Vec<Option<ExperienceLosses>> {
    let names = cited_as(root, removed_segments);
    let removed: BTreeSet<_> = removed_activities.iter().cloned().collect();
    let touched: BTreeSet<_> = touched_activities.iter().cloned().collect();
    let unread = UnreadDays::new(root, removed_segments);
    let taken = |exp: &ExperienceRecord| {
        let facet = &exp.primary_facet;
        let touched = unread.touched_by(exp, &touched);
        let (activities_gone, rest): (BTreeSet<_>, BTreeSet<_>) = exp
            .activities
            .iter()
            .cloned()
            .partition(|act| removed.contains(&owned_key(facet, act)));
        let activities_narrowed: BTreeSet<_> = rest
            .into_iter()
            .filter(|act| touched.contains(&touched_key(facet, act)))
            .collect();
        let cited = exp.moments.iter().any(|moment| {
            let mut refs = moment.segment_refs.iter().chain(&moment.media_refs);
            refs.any(|name| names.contains(name))
        });
        let in_it = cited || !activities_gone.is_empty() || !activities_narrowed.is_empty();
        in_it.then(|| ExperienceLosses {
            refs: names.clone(),
            activities_gone,
            activities_narrowed,
            had_a_part: true,
            ..Default::default()
        })
    };
    kept.iter().map(taken).collect()
}

/// Take what `seg_keys` and the activities `keep` refuses gave an Experience out
/// of it: its links, the moments resting on them, and the overview unless the
/// owner holds it. `touched` names activities that lost some of their recordings.
/// `false` when no activity is left, and then only the links are cut.
fn cut_recordings(
    exp: &mut ExperienceRecord,
    seg_keys: &BTreeSet<String>,
    touched: &BTreeSet<(String, String, String)>,
    keep: impl Fn(&ActivityRef) -> bool,
) -> bool {
    exp.activities.retain(|act| keep(act));
    if exp.activities.is_empty() {
        return false;
    }
    let pfacet = exp.primary_facet.clone();
    let live_keys: BTreeSet<(String, String, String, String)> = exp
        .activities
        .iter()
        .map(|act| owned_key(&pfacet, act))
        .collect();
    let held_moments = exp.owner_holds.moment_ids.clone();
    let cut_moment = |moment: &mut ExperienceMoment| {
        let touched_seg = moment
            .segment_refs
            .iter()
            .any(|sref| seg_keys.contains(sref))
            || moment.media_refs.iter().any(|mref| seg_keys.contains(mref))
            || moment
                .activity_refs
                .iter()
                .any(|act| touched.contains(&touched_key(&pfacet, act)));
        moment.segment_refs.retain(|sref| !seg_keys.contains(sref));
        moment.media_refs.retain(|mref| !seg_keys.contains(mref));
        let had_act_refs = !moment.activity_refs.is_empty();
        moment
            .activity_refs
            .retain(|act| live_keys.contains(&owned_key(&pfacet, act)));
        let lost_backing = had_act_refs && moment.activity_refs.is_empty();
        !(touched_seg || lost_backing) || held_moments.contains(&moment.id)
    };
    exp.moments.retain_mut(cut_moment);

    // Strip unheld derived prose so removed recording details never linger
    // while experience_compose rebuilds via OwnerAsk.
    if !exp.owner_holds.summary {
        exp.summary.clear();
    }
    for addition in &mut exp.journal_additions {
        addition
            .activities
            .retain(|act| live_keys.contains(&owned_key(&pfacet, act)));
        addition.media_refs.retain(|mref| !seg_keys.contains(mref));
        if let Some(prior) = addition.prior.as_mut() {
            prior
                .activities
                .retain(|act| live_keys.contains(&owned_key(&pfacet, act)));
            prior.moments.retain_mut(cut_moment);
            if !exp.owner_holds.summary {
                prior.summary.clear();
            }
            // The row keeps its title until it's written again, but a share may be
            // sending this one until the owner looks.
            if !exp.owner_holds.title {
                prior.title.clear();
            }
        }
    }
    true
}

/// Take what `row` said at or before `until`, or ever, out of its history, and say
/// whether there was anything.
fn forget_until(row: &mut ExperienceRecord, until: Option<&str>) -> bool {
    let mut forgot = false;
    let earlier = |at: &str| until.is_none_or(|until| !at.is_empty() && at <= until);
    moments::keep_taken_out(row);
    for edit in &mut row.edits {
        if let Some(obj) = edit.as_object_mut() {
            let ts = obj.get("timestamp").and_then(Value::as_str).unwrap_or("");
            if earlier(ts) && restore::drop_before(obj) {
                forgot = true;
            }
        }
    }
    for addition in &mut row.journal_additions {
        if earlier(&addition.timestamp) && addition.prior.take().is_some() {
            forgot = true;
        }
    }
    forgot
}

/// On trash erase, scrub `before` edit values recorded at or before `before_iso`.
/// Gives the files it changed, and what stays because it couldn't be, and why. It stops
/// at a lock another job holds, as the rest would wait for it too.
pub fn scrub_experience_edit_befores(
    root: &Path,
    snapshots: &[ExperienceRecord],
    before_iso: &str,
) -> (Vec<String>, Vec<(String, ExperienceStoreError)>) {
    let mut by_day: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for snap in snapshots {
        by_day
            .entry((snap.primary_facet.clone(), snap.anchor_day.clone()))
            .or_default()
            .insert(snap.id.clone());
    }
    let (mut changed_files, mut failed) = (Vec::new(), Vec::new());
    for ((facet, anchor_day), ids) in by_day {
        let changed =
            locked_modify_experiences(root, &facet, &anchor_day, false, true, |mut rows, _| {
                let mut modified = false;
                for row in rows.iter_mut().filter(|row| ids.contains(&row.id)) {
                    modified |= forget_until(row, Some(before_iso));
                }
                Ok((rows, modified, modified))
            });
        match changed {
            Ok(true) => {
                changed_files.push(format!("facets/{facet}/experiences/{anchor_day}.jsonl"));
            }
            // Everything filed under that day has gone since.
            Ok(false) | Err(ExperienceStoreError::MissingExperience { .. }) => {}
            Err(error) => {
                let busy = error.unsaved() == Some(Unsaved::Busy);
                failed.push((format!("{facet}/{anchor_day}"), error));
                if busy {
                    break;
                }
            }
        }
    }
    (changed_files, failed)
}

/// Which activities a delete couldn't read, and that may be over what it removed.
struct UnreadDays<'a> {
    root: &'a Path,
    removed: Vec<&'a (String, String, String)>,
    /// Whether each facet's day can be read whole, as it can but for a damaged one.
    whole: RefCell<BTreeMap<(String, String), bool>>,
}

impl<'a> UnreadDays<'a> {
    fn new(root: &'a Path, removed: &'a [(String, String, String)]) -> Self {
        use solstone_core_journal_io::paths::DEFAULT_STREAM;
        let makes_activities = |stream: &str| {
            stream == DEFAULT_STREAM
                || solstone_core_segment::is_activity_producing_named_stream(root, stream)
        };
        let removed = removed
            .iter()
            .filter(|(_, stream, _)| makes_activities(stream));
        Self {
            root,
            removed: removed.collect(),
            whole: RefCell::default(),
        }
    }

    fn is_whole(&self, facet: &str, day: &str) -> bool {
        let mut whole = self.whole.borrow_mut();
        *whole
            .entry((facet.to_owned(), day.to_owned()))
            .or_insert_with(|| {
                super::activity_records::activity_rows_on_disk(self.root, facet, day, false).whole
            })
    }

    /// `touched`, and the activities of `exp` that can't be read and that a removed
    /// recording may have been part of: any of their day and stream. A delete can't say
    /// what those were over, so what they gave goes as if they had been. The times the
    /// Experience is known by don't narrow it, as they are worked out again without such
    /// an activity.
    fn touched_by(
        &self,
        exp: &ExperienceRecord,
        touched: &BTreeSet<(String, String, String)>,
    ) -> BTreeSet<(String, String, String)> {
        let mut out = touched.clone();
        for act in &exp.activities {
            let may_hold = self.removed.iter().any(|(day, stream, _)| {
                *day == act.day && (act.stream == *stream || act.stream.is_empty())
            });
            let key = touched_key(&exp.primary_facet, act);
            if may_hold
                && !out.contains(&key)
                && !self.is_whole(act.effective_facet(&exp.primary_facet), &act.day)
                && activity_on_disk(self.root, &exp.primary_facet, act, false).is_none()
            {
                out.insert(key);
            }
        }
        out
    }
}

fn experience_touches_removed(
    root: &Path,
    exp: &ExperienceRecord,
    seg_keys: &BTreeSet<String>,
    seg_days: &BTreeSet<String>,
    removed_act_set: &BTreeSet<(String, String, String, String)>,
    touched: &BTreeSet<(String, String, String)>,
) -> bool {
    if exp.activities.iter().any(|act| {
        removed_act_set.contains(&owned_key(&exp.primary_facet, act))
            || touched.contains(&touched_key(&exp.primary_facet, act))
            // One missing from another day was gone before this delete.
            || (seg_days.contains(&act.day)
                && !activity_still_live(root, &exp.primary_facet, act))
    }) {
        return true;
    }
    exp.moments.iter().any(|moment| {
        moment
            .segment_refs
            .iter()
            .any(|sref| seg_keys.contains(sref))
            || moment.media_refs.iter().any(|mref| seg_keys.contains(mref))
    })
}

/// Whether the journal still has `act`, with a recording behind it. One the
/// owner hid, or another record stands for now, is still there. When its day
/// file can't be read, nothing shows that it's gone.
fn activity_still_live(root: &Path, primary_facet: &str, act: &ActivityRef) -> bool {
    activity_on_disk(root, primary_facet, act, false).unwrap_or(true)
}

/// Whether the composer could still write from `act`, or its day file can't be
/// read and so can't say.
fn activity_composable(root: &Path, primary_facet: &str, act: &ActivityRef) -> bool {
    activity_on_disk(root, primary_facet, act, true).unwrap_or(true)
}

/// Whether `row` of `act`'s day is the activity `act` names. One that names no stream
/// is the first by that id.
fn is_row_of(root: &Path, act: &ActivityRef, row: &Map<String, Value>) -> bool {
    text(row, "id") == act.id
        && (act.stream.is_empty()
            || effective_activity_stream(root, &act.day, row) == Some(act.stream.as_str()))
}

/// A rewrite waits if the composer could read a hidden activity or fall
/// back by id to another stream that the share sheet cannot show.
fn activity_may_be_hidden(root: &Path, primary_facet: &str, act: &ActivityRef) -> bool {
    let facet = act.effective_facet(primary_facet);
    // Keep the distinction used by existing shares. A malformed JSON line
    // in readable text supplied no words. If the day itself could not be
    // read as text, only a positive match can clear the uncertainty.
    let (rows, unreadable) = match load_activity_records(root, facet, &act.day, true) {
        Ok(rows) => (rows, false),
        Err(_) => (
            load_activity_records_readable(root, facet, &act.day, true).unwrap_or_default(),
            true,
        ),
    };
    let mut named = false;
    let mut matched = false;
    for row in &rows {
        if row.get("id").and_then(Value::as_str) != Some(act.id.as_str()) {
            continue;
        }
        if row.get("hidden").and_then(Value::as_bool) == Some(true) {
            return true;
        }
        named = true;
        matched |= is_row_of(root, act, row);
    }
    // A damaged line can be this activity until we find it.
    !matched && (named || unreadable)
}

/// Whether the day file has `act` with a recording behind it, or `None` when it has no
/// row for it and can't be read whole. With `current`, only as a row the day still uses.
fn activity_on_disk(
    root: &Path,
    primary_facet: &str,
    act: &ActivityRef,
    current: bool,
) -> Option<bool> {
    let facet = act.effective_facet(primary_facet);
    let day = super::activity_records::activity_rows_on_disk(root, facet, &act.day, current);
    let mut named = false;
    let found = day.rows.iter().any(|row| {
        let row_id = row.get("id").and_then(Value::as_str).unwrap_or("");
        if row_id != act.id {
            return false;
        }
        named = true;
        if !is_row_of(root, act, row) {
            return false;
        }
        let segs = row
            .get("segments")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0);
        segs > 0
    });
    (named || day.whole).then_some(found)
}

/// Activity ids are unique within one facet's day file, so a touched activity
/// is matched without its stream: a streamless row's ref carries `stream: ""`.
fn touched_key(primary_facet: &str, act: &ActivityRef) -> (String, String, String) {
    (
        act.day.clone(),
        act.effective_facet(primary_facet).to_owned(),
        act.id.clone(),
    )
}

fn owned_key(primary_facet: &str, act: &ActivityRef) -> (String, String, String, String) {
    (
        act.day.clone(),
        act.effective_facet(primary_facet).to_owned(),
        act.stream.clone(),
        act.id.clone(),
    )
}

fn normalize_activity_refs(
    primary_facet: &str,
    refs: &mut Vec<ActivityRef>,
) -> Result<(), ExperienceStoreError> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(refs.len());
    for mut item in std::mem::take(refs) {
        validate_day(&item.day)?;
        item.id = item.id.trim().to_owned();
        item.stream = item.stream.trim().to_owned();
        if item.id.is_empty() {
            return Err(ExperienceStoreError::InvalidExperienceId(
                "empty activity id".to_owned(),
            ));
        }
        if item
            .facet
            .as_deref()
            .is_some_and(|f| f.trim().is_empty() || f.trim() == primary_facet)
        {
            item.facet = None;
        } else if let Some(f) = item.facet.as_mut() {
            *f = f.trim().to_owned();
        }
        let key = owned_key(primary_facet, &item);
        if seen.insert(key) {
            out.push(item);
        }
    }
    out.sort();
    *refs = out;
    Ok(())
}

pub(crate) fn parse_seg_bounds_secs(seg: &str) -> Option<(u32, u32)> {
    let key = solstone_core_format::segment::segment_key(seg)?;
    let (start, length) = solstone_core_format::segment::segment_start_and_length(&key)?;
    let start = u32::try_from(start).ok()?;
    Some((start, start.saturating_add(length.try_into().ok()?)))
}

pub(crate) fn activity_row_bounds_secs(row: &Map<String, Value>) -> Option<(u32, u32)> {
    let segs = row.get("segments").and_then(Value::as_array)?;
    let bounds: Vec<(u32, u32)> = segs
        .iter()
        .filter_map(Value::as_str)
        .filter_map(parse_seg_bounds_secs)
        .collect();
    if bounds.is_empty() {
        return None;
    }
    let has_late = bounds.iter().any(|(s, _)| *s >= 20 * 3600);
    let has_early = bounds.iter().any(|(s, _)| *s < 4 * 3600);
    if has_late && has_early {
        let min_s = bounds
            .iter()
            .map(|(s, _)| if *s < 4 * 3600 { *s + 86_400 } else { *s })
            .min()?;
        let max_e = bounds
            .iter()
            .map(|(s, e)| if *s < 4 * 3600 { *e + 86_400 } else { *e })
            .max()?;
        Some((min_s, max_e))
    } else {
        let min_s = bounds.iter().map(|(s, _)| *s).min()?;
        let max_e = bounds.iter().map(|(_, e)| *e).max()?;
        Some((min_s, max_e))
    }
}

pub(crate) fn format_iso_day(day: &str) -> String {
    if day.len() == 8 {
        format!("{}-{}-{}", &day[0..4], &day[4..6], &day[6..8])
    } else {
        day.to_owned()
    }
}

pub(crate) fn format_hm(sec: u32) -> String {
    let sec_mod = sec % 86_400;
    let hh = sec_mod / 3600;
    let mm = (sec_mod % 3600) / 60;
    format!("{hh:02}:{mm:02}")
}

pub(crate) fn prev_day_key(day: &str) -> Option<String> {
    let date = solstone_core_time::parse_day(day)?;
    let prev = date.checked_sub(Span::new().days(1)).ok()?;
    Some(solstone_core_time::day_key(prev))
}

pub(crate) fn next_day_key(day: &str) -> Option<String> {
    let date = solstone_core_time::parse_day(day)?;
    let next = date.checked_add(Span::new().days(1)).ok()?;
    Some(solstone_core_time::day_key(next))
}

#[cfg(test)]
mod tests {
    use super::merge::merged;
    use super::*;
    use crate::create_facet;
    use tempfile::TempDir;

    fn test_journal() -> TempDir {
        let dir = TempDir::new().expect("tempdir");
        create_facet(
            dir.path(),
            "personal",
            "Personal",
            "Personal facet",
            "#6366f1",
            "✨",
            None,
        )
        .expect("personal facet");
        create_facet(
            dir.path(),
            "work",
            "Work",
            "Work facet",
            "#0ea5e9",
            "💼",
            None,
        )
        .expect("work facet");
        dir
    }

    #[test]
    fn a_long_experience_is_on_each_day_it_has_an_activity() {
        let dir = test_journal();
        let on = |day: &str| ActivityRef {
            day: day.to_owned(),
            stream: "watch".to_owned(),
            id: "walk_180000_300".to_owned(),
            facet: None,
        };
        create_owner_experience(
            dir.path(),
            "personal",
            vec![on("20260304"), on("20260305"), on("20260307")],
            Some("A week away".to_owned()),
            None,
            "owner:create",
            "2026-03-08T21:00:00Z",
        )
        .unwrap();
        let titles = |day: &str| {
            let rows = load_experiences_overlapping_day(dir.path(), "personal", day, false);
            rows.map(|rows| rows.into_iter().map(|row| row.title).collect::<Vec<_>>())
        };
        for (day, listed) in [
            ("20260304", true),
            ("20260305", true),
            ("20260306", false),
            ("20260307", true),
            ("20260308", false),
        ] {
            assert_eq!(titles(day).unwrap().len(), usize::from(listed), "{day}");
        }

        // An old day that can't be read hides nothing else. The day before still tells.
        let unreadable = |day| {
            let file = experience_day_path(dir.path(), "personal", day).unwrap();
            std::fs::create_dir(file).unwrap();
        };
        unreadable("20260302");
        assert_eq!(titles("20260307").unwrap(), ["A week away"]);
        unreadable("20260306");
        assert!(titles("20260307").is_err());
    }

    #[test]
    fn a_moment_reworded_after_a_delete_gets_its_links_back() {
        let dir = test_journal();
        let walk = ActivityRef {
            day: "20260304".to_owned(),
            stream: "watch".to_owned(),
            id: "walk_180000_300".to_owned(),
            facet: None,
        };
        let recording = "20260304/watch/180000_300".to_owned();
        let mut kept = create_owner_experience(
            dir.path(),
            "personal",
            vec![walk.clone()],
            Some("A walk".to_owned()),
            None,
            "owner:create",
            "2026-03-04T21:00:00Z",
        )
        .unwrap();
        kept.moments = vec![ExperienceMoment {
            id: "m1".to_owned(),
            started_at: "2026-03-04 18:00".to_owned(),
            ended_at: "2026-03-04 18:05".to_owned(),
            summary: "By the creek.".to_owned(),
            activity_refs: vec![walk],
            segment_refs: vec![recording.clone()],
            media_refs: vec![recording.clone()],
        }];
        let back_over = |live: &ExperienceRecord| {
            merged(
                dir.path(),
                &kept,
                &kept,
                live,
                &ExperienceLosses {
                    back: BTreeSet::from([recording.clone()]),
                    ..Default::default()
                },
                &BTreeSet::from([(
                    "20260304".to_owned(),
                    "personal".to_owned(),
                    "walk_180000_300".to_owned(),
                )]),
            )
        };
        assert_eq!(back_over(&kept), kept);

        // The delete takes the links, then the owner rewords what is left.
        let mut now = kept.clone();
        now.revision += 1;
        now.owner_edit_revisions
            .moment_ids
            .insert("m1".to_owned(), now.revision);
        now.owner_holds.moment_ids.insert("m1".to_owned());
        let cut = ExperienceMoment {
            activity_refs: vec![],
            segment_refs: vec![],
            media_refs: vec![],
            ..now.moments[0].clone()
        };
        now.moments[0] = ExperienceMoment {
            summary: "By the creek, at dusk.".to_owned(),
            ..cut.clone()
        };
        now.edits.push(json!({
            "timestamp": "2026-03-04T22:00:00Z",
            "actor": "owner:web",
            "fields": ["moments"],
            "before": {"moments": [cut]},
            "set": {"moments": now.moments},
        }));
        let back = back_over(&now);
        let mut expected = kept.moments[0].clone();
        expected.summary = "By the creek, at dusk.".to_owned();
        assert_eq!(back.moments, [expected]);
        assert!(back.owner_holds.moment_ids.contains("m1"));
    }

    /// Write a day file as it is given, one record or damaged line to each entry.
    fn write_lines(root: &Path, facet: &str, day: &str, lines: &[&str]) {
        let folder = root.join("facets").join(facet).join("activities");
        std::fs::create_dir_all(&folder).expect("activities folder");
        std::fs::write(folder.join(format!("{day}.jsonl")), lines.join("\n")).expect("day file");
    }

    fn at_stream(stream: &str) -> ActivityRef {
        ActivityRef {
            day: "20260304".to_owned(),
            stream: stream.to_owned(),
            id: "a".to_owned(),
            facet: None,
        }
    }

    #[test]
    fn default_stands_for_no_stream_only_when_one_activity_can_be_meant() {
        const PLAIN: &str = r#"{"id":"a","title":"Dinner"}"#;
        const HIDDEN: &str = r#"{"id":"a","title":"Dinner","hidden":true}"#;
        const WATCH: &str = r#"{"id":"a","stream":"watch"}"#;
        const HIDDEN_WATCH: &str = r#"{"id":"a","stream":"watch","hidden":true}"#;
        const NAMED: &str = r#"{"id":"a","stream":"default"}"#;
        const NAMED_UNDER: &str = r#"{"id":"a","stream":"_default"}"#;
        const OTHER: &str = r#"{"id":"b"}"#;
        const DAMAGED: &str = r#"{"id":"#;
        let cases: [(&[&str], bool); 14] = [
            (&[PLAIN], true),
            (&[OTHER, PLAIN], true),
            (&[HIDDEN], true),
            (&[WATCH], false),
            (&[NAMED, NAMED_UNDER], false),
            (&[NAMED, NAMED_UNDER, PLAIN], false),
            (&[PLAIN, NAMED, NAMED_UNDER], false),
            (&[PLAIN, WATCH], false),
            (&[WATCH, PLAIN], false),
            (&[PLAIN, HIDDEN_WATCH], false),
            (&[PLAIN, DAMAGED], false),
            (&[DAMAGED, PLAIN], false),
            (&[OTHER], false),
            (&[], false),
        ];
        for (rows, left_out) in cases {
            for given in ["default", "_default"] {
                let dir = test_journal();
                write_lines(dir.path(), "personal", "20260304", rows);
                let mut act = at_stream(given);
                resolve_default_stream(dir.path(), "personal", &mut act);
                let expected = if left_out { "" } else { given };
                assert_eq!(act, at_stream(expected), "{given} {rows:?}");
            }
        }

        let dir = test_journal();
        // No file for the day, then one only in the facet the reference names.
        for (facet, expected) in [(None, "default"), (Some("work"), "")] {
            write_lines(dir.path(), "work", "20260304", &[PLAIN]);
            let mut act = at_stream("default");
            act.facet = facet.map(str::to_owned);
            resolve_default_stream(dir.path(), "personal", &mut act);
            assert_eq!(act.stream, expected, "{facet:?}");
        }
        write_lines(dir.path(), "personal", "20260304", &[PLAIN]);
        for given in ["watch", ""] {
            let mut act = at_stream(given);
            resolve_default_stream(dir.path(), "personal", &mut act);
            assert_eq!(act, at_stream(given));
        }
    }

    /// An activity recorded straight into the day's folder, which other readers name
    /// `_default`.
    const IN_DAY_FOLDER: &str = r#"{"id":"a","title":"Dinner","segments":["180000_600"]}"#;

    fn record_in_day_folder(root: &Path) {
        let folder = root.join("chronicle/20260304/180000_600");
        std::fs::create_dir_all(folder).expect("recording folder");
    }

    #[test]
    fn an_activity_recorded_in_the_day_folder_gets_the_name_other_readers_use() {
        let dir = test_journal();
        record_in_day_folder(dir.path());
        write_lines(dir.path(), "personal", "20260304", &[IN_DAY_FOLDER]);
        for given in ["default", "_default"] {
            let mut act = at_stream(given);
            resolve_default_stream(dir.path(), "personal", &mut act);
            assert_eq!(act, at_stream("_default"));
        }
        // The same activity with its recording somewhere else.
        std::fs::rename(
            dir.path().join("chronicle/20260304/180000_600"),
            dir.path().join("elsewhere"),
        )
        .expect("move the recording");
        let mut act = at_stream("default");
        resolve_default_stream(dir.path(), "personal", &mut act);
        assert_eq!(act, at_stream(""));
    }

    #[test]
    fn default_matches_the_reference_already_saved() {
        const PLAIN: &str = r#"{"id":"a","title":"Dinner"}"#;
        const NAMED: &str = r#"{"id":"a","stream":"default"}"#;
        const WATCH: &str = r#"{"id":"a","stream":"watch"}"#;
        // The rows, the stream saved, and what `default` means to add and to remove.
        let cases: [(&[&str], &str, &str, &str); 11] = [
            (&[PLAIN], "", "", ""),
            (&[PLAIN], "default", "default", "default"),
            (&[PLAIN], "watch", "", "default"),
            (&[PLAIN, WATCH], "", "", ""),
            (&[PLAIN, NAMED], "", "default", "default"),
            (&[NAMED, PLAIN], "", "default", "default"),
            (&[NAMED], "default", "default", "default"),
            (&[], "", "", ""),
            (&[IN_DAY_FOLDER], "_default", "_default", "_default"),
            (&[IN_DAY_FOLDER], "", "", ""),
            (&[IN_DAY_FOLDER], "watch", "_default", "default"),
        ];
        for (rows, saved, add, remove) in cases {
            let dir = test_journal();
            record_in_day_folder(dir.path());
            write_lines(dir.path(), "personal", "20260304", rows);
            let experience = create_owner_experience(
                dir.path(),
                "personal",
                vec![at_stream(saved)],
                None,
                None,
                "owner",
                "2026-03-04T21:00:00Z",
            )
            .expect("create");
            assert_eq!(experience.activities, [at_stream(saved)]);
            let meant = |experience: &ExperienceRecord, adding| {
                let mut act = at_stream("default");
                match_default_stream(dir.path(), experience, &mut act, adding);
                act
            };
            let label = format!("{rows:?} saved as {saved:?}");
            assert_eq!(meant(&experience, true), at_stream(add), "{label}");
            assert_eq!(meant(&experience, false), at_stream(remove), "{label}");
        }
    }

    /// An Experience made before `default` was understood holds the word itself. Once the
    /// owner adds the activity again, the word still means the one to take out. With both
    /// taken out, adding by the word brings back the one that can be found.
    #[test]
    fn default_means_the_reference_saved_as_default_first() {
        let dir = test_journal();
        write_lines(dir.path(), "personal", "20260304", &[r#"{"id":"a"}"#]);
        let both = vec![at_stream(""), at_stream("default")];
        let now = "2026-03-04T21:00:00Z";
        let mut experience =
            create_owner_experience(dir.path(), "personal", both, None, None, "owner", now)
                .expect("create");
        assert_eq!(experience.activities.len(), 2);
        let meant = |experience: &ExperienceRecord, adding| {
            let mut act = at_stream("default");
            match_default_stream(dir.path(), experience, &mut act, adding);
            act
        };
        assert_eq!(meant(&experience, true), at_stream("default"));
        assert_eq!(meant(&experience, false), at_stream("default"));
        experience.owner_holds.excluded_activities = std::mem::take(&mut experience.activities);
        assert_eq!(meant(&experience, true), at_stream(""));
    }

    #[test]
    fn owner_create_edit_holds_cross_facet_and_mute_prevent_resurrection() {
        let dir = test_journal();
        let a1 = ActivityRef {
            day: "20260304".to_owned(),
            stream: "watch".to_owned(),
            id: "social_180000_300".to_owned(),
            facet: None,
        };
        let a2_cross = ActivityRef {
            day: "20260304".to_owned(),
            stream: "notes".to_owned(),
            id: "work_190000_300".to_owned(),
            facet: Some("work".to_owned()),
        };

        let created = create_owner_experience(
            dir.path(),
            "personal",
            vec![a1.clone()],
            Some("Dinner downtown".to_owned()),
            None,
            "owner:create",
            "2026-03-04T21:00:00Z",
        )
        .expect("create");
        assert_eq!(created.membership_source, MembershipSource::Owner);
        assert!(created.owner_holds.activities);
        assert!(created.owner_holds.title);
        assert!(!created.owner_holds.summary);

        // Add explicit cross-facet activity.
        let with_cross = mutate_experience_activities(
            dir.path(),
            "personal",
            "20260304",
            &created.id,
            ExperienceActivitiesMutation {
                add: vec![a2_cross.clone()],
                remove: vec![],
                note: Some("add cross-facet".to_owned()),
            },
            "owner:activities",
            "2026-03-04T21:05:00Z",
        )
        .expect("cross-facet add");
        assert_eq!(with_cross.activities.len(), 2);

        // Direct moment edit stamps hold on m1.
        let edited = update_experience_direct(
            dir.path(),
            "personal",
            "20260304",
            &created.id,
            ExperienceDirectPatch {
                moments: Some(vec![ExperienceMoment {
                    id: "m1".to_owned(),
                    started_at: "2026-03-04 18:00".to_owned(),
                    ended_at: "2026-03-04 19:00".to_owned(),
                    summary: "Owner edited moment.".to_owned(),
                    activity_refs: vec![a1.clone()],
                    segment_refs: vec![],
                    media_refs: vec![],
                }]),
                ..Default::default()
            },
            "owner:update",
            "2026-03-04T21:06:00Z",
        )
        .expect("direct edit");
        assert!(edited.owner_holds.moment_ids.contains("m1"));

        // Re-composition must preserve owner-held title and held moment m1 while writing unheld summary + m2.
        let composed = apply_composed_experience(
            dir.path(),
            &get_experience(dir.path(), "personal", "20260304", &created.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: "Model replacement title".to_owned(),
                summary: "Alex had dinner and took notes.".to_owned(),
                locations: vec!["Downtown".to_owned()],
                entity_refs: vec!["maya".to_owned()],
                moments: vec![
                    ExperienceMoment {
                        id: "m1".to_owned(),
                        started_at: "2026-03-04 18:00".to_owned(),
                        ended_at: "2026-03-04 19:00".to_owned(),
                        summary: "Model replacement m1".to_owned(),
                        activity_refs: vec![a1.clone()],
                        segment_refs: vec![],
                        media_refs: vec![],
                    },
                    ExperienceMoment {
                        id: "m2".to_owned(),
                        started_at: "2026-03-04 19:00".to_owned(),
                        ended_at: "2026-03-04 19:30".to_owned(),
                        summary: "Model m2.".to_owned(),
                        activity_refs: vec![a2_cross.clone()],
                        segment_refs: vec![],
                        media_refs: vec![],
                    },
                ],
                started_at: None,
                ended_at: None,
            },
            "2026-03-04T21:07:00Z",
        )
        .expect("compose")
        .expect("the row it was composed from");
        assert_eq!(composed.title, "Dinner downtown");
        assert_eq!(composed.summary, "Alex had dinner and took notes.");
        assert_eq!(composed.moments.len(), 2);
        assert_eq!(composed.moments[0].summary, "Owner edited moment.");
        assert_eq!(composed.moments[1].summary, "Model m2.");

        // Removing a2_cross drops unheld m2 and tombstones a2_cross in excluded_activities.
        let after_remove = mutate_experience_activities(
            dir.path(),
            "personal",
            "20260304",
            &created.id,
            ExperienceActivitiesMutation {
                add: vec![],
                remove: vec![a2_cross.clone()],
                note: None,
            },
            "owner:activities",
            "2026-03-04T21:08:00Z",
        )
        .expect("remove");
        assert_eq!(after_remove.activities.len(), 1);
        assert_eq!(after_remove.moments.len(), 1);
        assert!(
            after_remove
                .owner_holds
                .excludes_activity("personal", &a2_cross)
        );

        // Muting hides from default loads and prevents auto-detection from resurrecting it.
        let muted = set_experience_hidden(
            dir.path(),
            "personal",
            "20260304",
            &created.id,
            true,
            "owner:mute",
            Some("not worth keeping"),
            "2026-03-04T21:09:00Z",
        )
        .expect("mute");
        assert!(muted.hidden);
        assert!(
            load_experiences(dir.path(), "personal", "20260304", false)
                .expect("load visible")
                .is_empty()
        );
        assert_eq!(
            load_experiences(dir.path(), "personal", "20260304", true)
                .expect("load hidden")
                .len(),
            1
        );
        let resurrected = upsert_detected_experience(
            dir.path(),
            "personal",
            "20260304",
            None,
            "Redetected dinner",
            Some("social_gathering"),
            vec![a1],
            "2026-03-04T18:00:00",
            "2026-03-04T19:00:00",
            "2026-03-04T22:00:00Z",
        )
        .expect("upsert");
        assert!(resurrected.is_none());
    }

    #[test]
    fn upsert_reconciles_overlapping_auto_rows_and_blocks_daytime_snowball() {
        let dir = test_journal();
        let a1 = ActivityRef {
            day: "20260304".to_owned(),
            stream: "watch".to_owned(),
            id: "act_1".to_owned(),
            facet: None,
        };
        let a2 = ActivityRef {
            day: "20260304".to_owned(),
            stream: "watch".to_owned(),
            id: "act_2".to_owned(),
            facet: None,
        };
        let a3 = ActivityRef {
            day: "20260304".to_owned(),
            stream: "watch".to_owned(),
            id: "act_3".to_owned(),
            facet: None,
        };

        // Two initially disjoint auto rows on the same day.
        upsert_detected_experience(
            dir.path(),
            "personal",
            "20260304",
            None,
            "Part 1",
            Some("social_gathering"),
            vec![a1.clone()],
            "2026-03-04T18:00:00",
            "2026-03-04T18:30:00",
            "2026-03-04T19:00:00Z",
        )
        .expect("part 1");
        upsert_detected_experience(
            dir.path(),
            "personal",
            "20260304",
            None,
            "Part 2",
            Some("social_gathering"),
            vec![a2.clone()],
            "2026-03-04T18:45:00",
            "2026-03-04T19:15:00",
            "2026-03-04T19:20:00Z",
        )
        .expect("part 2");
        assert_eq!(
            load_experiences(dir.path(), "personal", "20260304", false)
                .unwrap()
                .len(),
            2
        );

        // Bridging detection covering a1, a2, a3 collapses into ONE canonical row with zero ghosts.
        let bridged = upsert_detected_experience(
            dir.path(),
            "personal",
            "20260304",
            None,
            "Combined dinner",
            Some("social_gathering"),
            vec![a1.clone(), a2.clone(), a3.clone()],
            "2026-03-04T18:00:00",
            "2026-03-04T19:45:00",
            "2026-03-04T20:00:00Z",
        )
        .expect("bridge")
        .expect("updated");
        let after = load_experiences(dir.path(), "personal", "20260304", false).unwrap();
        assert_eq!(after.len(), 1);
        assert_eq!(bridged.activities.len(), 3);

        // Next-day daytime activities must NOT snowball into a previous-day Experience.
        let next_day_noon = ActivityRef {
            day: "20260305".to_owned(),
            stream: "watch".to_owned(),
            id: "act_next_noon".to_owned(),
            facet: None,
        };
        let blocked = upsert_detected_experience_outcome(
            dir.path(),
            "personal",
            "20260304",
            None,
            "Runaway cross-day merge",
            Some("social_gathering"),
            vec![a3, next_day_noon],
            "2026-03-04T19:30:00",
            "2026-03-05T14:00:00",
            "2026-03-05T20:00:00Z",
        )
        .expect("snowball guard");
        // The row holds a3 but the next-day activity was left out, so it is not "current".
        assert_eq!(blocked, DetectedUpsert::Withheld);
        let final_rows = load_experiences(dir.path(), "personal", "20260304", false).unwrap();
        assert_eq!(final_rows[0].activities.len(), 3);
    }

    fn act(id: &str) -> ActivityRef {
        ActivityRef {
            day: "20260304".to_owned(),
            stream: "watch".to_owned(),
            id: id.to_owned(),
            facet: None,
        }
    }

    fn write_activities(dir: &TempDir, rows: &[(&str, &str)]) {
        let folder = dir.path().join("facets/personal/activities");
        std::fs::create_dir_all(&folder).unwrap();
        let lines: String = rows
            .iter()
            .map(|(id, segment)| {
                let row = json!({
                    "id": id, "stream": "watch", "activity": "social", "segments": [segment]
                });
                format!("{row}\n")
            })
            .collect();
        std::fs::write(folder.join("20260304.jsonl"), lines).unwrap();
    }

    fn detect(dir: &TempDir, acts: &[&str], start: &str, end: &str) -> ExperienceRecord {
        upsert_detected_experience(
            dir.path(),
            "personal",
            "20260304",
            None,
            "Detected",
            None,
            acts.iter().map(|id| act(id)).collect(),
            start,
            end,
            "2026-03-04T23:00:00Z",
        )
        .expect("upsert")
        .expect("written")
    }

    const MERGED: &str = "77777777-7777-4777-8777-777777777777";
    const EARLIER: &str = "88888888-8888-4888-8888-888888888888";
    const DELETED: &str = "66666666-6666-4666-8666-666666666666";
    const UNKNOWN: &str = "55555555-5555-4555-8555-555555555555";

    /// `project`, and `older` before it, were merged into `personal`; `club`
    /// was too, before it had an id; `gone` was deleted.
    fn merged_into_personal(dir: &TempDir) -> (String, String) {
        let id = |facet: &str| crate::observe_facet_write_identity(dir.path(), facet).unwrap();
        let (personal, work) = (id("personal"), id("work"));
        std::fs::write(
            dir.path().join("facets/retired.json"),
            json!({"names": {
                "older": {"state": "merged", "id": EARLIER, "successor": MERGED},
                "project": {"state": "merged", "id": MERGED, "successor": personal},
                "club": {"state": "merged", "id": null, "successor": personal},
                "gone": {"state": "deleted", "id": DELETED},
            }})
            .to_string(),
        )
        .unwrap();
        (personal, work)
    }

    fn moved_row(id: &str, facet: &str, destination: Option<&str>) -> ExperienceRecord {
        let of = |id: &str, facet: Option<&str>| ActivityRef {
            facet: facet.map(str::to_owned),
            ..act(id)
        };
        serde_json::from_value(json!({
            "id": id,
            "primary_facet": facet,
            "destination_id": destination,
            "anchor_day": "20260304",
            "started_at": "2026-03-04 18:00",
            "ended_at": "2026-03-04 18:05",
            "title": "A walk",
            "revision": 3,
            "activities": [act("walk"), act("talk"), of("call", Some("work")), of("swim", Some("older"))],
            "owner_holds": {"title": true, "excluded_activities": [act("nap")]},
            "edits": [{"actor": "owner:web", "fields": ["title"]}],
            "moments": [{"id": "m1", "started_at": "", "ended_at": "", "summary": "By the creek.",
                "activity_refs": [act("talk")]}],
            "journal_additions": [{"revision": 2, "activities": [act("talk")],
                "prior": {"started_at": "", "ended_at": "", "activities": [act("walk")]}}],
        }))
        .unwrap()
    }

    fn write_day(dir: &TempDir, rows: &[ExperienceRecord]) -> (PathBuf, String) {
        let path = dir
            .path()
            .join("facets/personal/experiences/20260304.jsonl");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = rows
            .iter()
            .map(|row| serde_json::to_string(row).unwrap() + "\n")
            .collect::<String>()
            + "not a row\n";
        std::fs::write(&path, &text).unwrap();
        (path, text)
    }

    #[test]
    fn an_experience_a_facet_merge_moved_reads_and_saves_as_its_new_facets() {
        let dir = test_journal();
        let (personal, work) = merged_into_personal(&dir);
        for (facet, destination, moved) in [
            ("project", Some(MERGED), true),
            ("older", Some(EARLIER), true),
            // Its facet had no id when it was merged.
            ("club", None, true),
            ("club", Some(UNKNOWN), true),
            // An archive from another journal says whose it is by the id alone.
            ("nowhere", Some(personal.as_str()), true),
            // Any other facet's row stays what it says it is.
            ("gone", Some(DELETED), false),
            ("gone", None, false),
            ("work", Some(work.as_str()), false),
            ("work", None, false),
            ("project", Some(work.as_str()), false),
            ("nowhere", Some(UNKNOWN), false),
            ("nowhere", None, false),
        ] {
            let case = format!("{facet} {destination:?}");
            let row = moved_row("exp_moved", facet, destination);
            let own = ExperienceRecord {
                started_at: "2026-03-04 07:00".to_owned(),
                ..moved_row("exp_own", "personal", Some(&personal))
            };
            let (path, text) = write_day(&dir, &[own.clone(), row.clone()]);
            let mut expected = row.clone();
            if moved {
                expected.primary_facet = "personal".to_owned();
                expected.destination_id = Some(personal.clone());
            }
            let read = || load_experiences(dir.path(), "personal", "20260304", true).unwrap();
            assert_eq!(read(), [own.clone(), expected.clone()], "{case}");
            // Reading writes nothing.
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "{case}");

            // Another facet was merged, and no row names it.
            let save = || save_moved_experiences(dir.path(), "last", "personal").unwrap();
            assert_eq!(save(), usize::from(moved), "{case}");
            let lines = [
                serde_json::to_string(&own).unwrap(),
                serde_json::to_string(&expected).unwrap(),
                "not a row".to_owned(),
                String::new(),
            ];
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                lines.join("\n"),
                "{case}"
            );
            assert_eq!(save(), 0);
        }
    }

    /// The rows an earlier merge left are never saved until something writes
    /// their day. A delete elsewhere in the day must not take them, a story can
    /// be asked for, and the first edit saves them.
    #[test]
    fn an_experience_left_by_an_earlier_facet_merge_keeps_its_activities() {
        let dir = test_journal();
        merged_into_personal(&dir);
        write_activities(&dir, &[("walk", "180000_300"), ("talk", "180500_300")]);
        let mut row = moved_row("exp_moved", "project", Some(MERGED));
        row.activities.truncate(2);
        let (path, text) = write_day(&dir, &[row]);
        let delete = |segment: &str| {
            cascade_experiences_for_removed_segments(
                dir.path(),
                &[("20260304".into(), "watch".into(), segment.into())],
                &[],
                &[],
                CutBy::Trash("deleted"),
                &mut ExperienceDays::default(),
                "2026-03-04T23:00:00Z",
            )
            .unwrap()
        };
        assert!(delete("090000_300").changed_files.is_empty());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert!(
            experience_needs_composition(dir.path(), "personal", "20260304", "exp_moved", 1)
                .unwrap()
        );

        set_experience_hidden(
            dir.path(),
            "personal",
            "20260304",
            "exp_moved",
            true,
            "owner:web",
            None,
            "2026-03-04T23:00:00Z",
        )
        .unwrap();
        let first = std::fs::read_to_string(&path).unwrap();
        let stored: Value = serde_json::from_str(first.lines().next().unwrap()).unwrap();
        assert_eq!(stored["primary_facet"], "personal");
        assert_eq!(stored["revision"], 4);

        // One of its own activities is gone, so that one is taken out.
        write_activities(&dir, &[("talk", "180500_300")]);
        assert_eq!(delete("180000_300").snapshots.len(), 1);
        let left = get_experience(dir.path(), "personal", "20260304", "exp_moved")
            .unwrap()
            .expect("still there");
        assert_eq!(left.activities, [act("talk")]);
    }

    #[test]
    fn a_compose_writes_over_the_row_it_was_given_and_no_other() {
        let dir = test_journal();
        let given = detect(
            &dir,
            &["a1", "a2"],
            "2026-03-04T08:00:00",
            "2026-03-04T09:00:00",
        );
        let words = |title: &str| ComposedExperienceUpdate {
            title: title.to_owned(),
            summary: "Two walks.".to_owned(),
            locations: vec![],
            entity_refs: vec![],
            moments: vec![],
            started_at: None,
            ended_at: None,
        };
        let compose = |from: &ExperienceRecord, title: &str| {
            apply_composed_experience(dir.path(), from, words(title), "2026-03-04T23:10:00Z")
                .unwrap()
        };
        let stored = || {
            get_experience(dir.path(), "personal", "20260304", &given.id)
                .unwrap()
                .unwrap()
        };

        // A history that says which words are new: this answer had no title.
        let first = compose(&stored(), "").unwrap();
        assert_eq!(first.title, "Detected");
        assert!(!names(&first, "title"));
        assert!(names(&first, "summary"));
        assert!(names(&first, "moments"));

        assert_eq!(compose(&given, "Late"), None, "it has changed since");
        assert_eq!(stored(), first);

        let next = compose(&first, "Walks").unwrap();
        assert_eq!(next.title, "Walks");
        assert!(names(&next, "title"));
    }

    #[test]
    fn a_line_that_is_not_text_costs_neither_the_times_nor_whose_rewrite_it_is() {
        let dir = test_journal();
        write_activities(
            &dir,
            &[
                ("call", "154000_600"),
                ("meeting", "160200_1440"),
                ("private", "161000_300"),
            ],
        );
        let file = dir.path().join("facets/personal/activities/20260304.jsonl");
        let rows = std::fs::read_to_string(&file).unwrap();
        let hidden = rows.replace(r#""id":"private""#, r#""hidden":true,"id":"private""#);
        assert_ne!(hidden, rows);
        std::fs::write(&file, [b"\xff\xfe not text\n", hidden.as_bytes()].concat()).unwrap();

        let call = detect(
            &dir,
            &["call"],
            "2026-03-04T15:40:00",
            "2026-03-04T15:50:00",
        );
        let add = |id: &str| {
            let mutation = ExperienceActivitiesMutation {
                add: vec![act(id)],
                remove: vec![],
                note: None,
            };
            mutate_experience_activities(
                dir.path(),
                "personal",
                "20260304",
                &call.id,
                mutation,
                "owner:update",
                "2026-03-04T23:05:00Z",
            )
            .unwrap()
        };
        let compose = |from: &ExperienceRecord, title: &str| {
            let words = ComposedExperienceUpdate {
                title: title.to_owned(),
                summary: "A call and a meeting.".to_owned(),
                locations: vec![],
                entity_refs: vec![],
                moments: vec![],
                started_at: None,
                ended_at: None,
            };
            let row = apply_composed_experience(dir.path(), from, words, "2026-03-04T23:10:00Z")
                .unwrap()
                .unwrap();
            let owner_started = row.journal_additions.last().unwrap().owner_started;
            (row, owner_started)
        };

        assert!(activity_may_be_hidden(dir.path(), "personal", &act("lost")));
        let grown = add("meeting");
        assert_eq!(grown.started_at, "2026-03-04T15:40:00");
        assert_eq!(grown.ended_at, "2026-03-04T16:26:00");

        let (first, _) = compose(&grown, "Calls");
        let (_, owner_started) = compose(&first, "Calls and a meeting");
        assert!(owner_started, "nothing in it is hidden");

        let (_, owner_started) = compose(&add("private"), "Three of them");
        assert!(!owner_started, "one the owner hid is in it");
    }

    fn names(row: &ExperienceRecord, field: &str) -> bool {
        row.edits.last().unwrap()["fields"]
            .as_array()
            .unwrap()
            .contains(&json!(field))
    }

    fn ids(dir: &TempDir) -> BTreeSet<String> {
        load_experiences(dir.path(), "personal", "20260304", true)
            .unwrap()
            .into_iter()
            .map(|row| row.id)
            .collect()
    }

    #[test]
    fn redetection_replaces_a_grouping_it_splits_and_keeps_one_it_only_extends() {
        let dir = test_journal();
        let day_blob = detect(
            &dir,
            &["a1", "a2", "a3", "a4"],
            "2026-03-04T08:00:00",
            "2026-03-04T22:00:00",
        );
        let evening = detect(&dir, &["b1"], "2026-03-04T23:00:00", "2026-03-04T23:30:00");

        // The new run splits the blob in two and extends the evening one.
        let candidates = vec![
            vec![act("a1"), act("a2")],
            vec![act("a3"), act("a4")],
            vec![act("b1"), act("b2")],
        ];
        let retired =
            retire_regrouped_auto_experiences(dir.path(), "personal", "20260304", &candidates)
                .unwrap();
        assert_eq!(retired, vec![day_blob.id.clone()]);
        assert_eq!(ids(&dir), BTreeSet::from([evening.id.clone()]));

        for (acts, start) in [
            (&["a1", "a2"][..], "2026-03-04T08:00:00"),
            (&["a3", "a4"][..], "2026-03-04T15:00:00"),
            (&["b1", "b2"][..], "2026-03-04T23:00:00"),
        ] {
            detect(&dir, acts, start, start);
        }
        let rows = load_experiences(dir.path(), "personal", "20260304", true).unwrap();
        assert_eq!(rows.len(), 3);
        let extended = rows
            .iter()
            .find(|r| r.id == evening.id)
            .expect("kept its id");
        assert_eq!(extended.activities.len(), 2);

        // Running again with the same result changes nothing.
        let again =
            retire_regrouped_auto_experiences(dir.path(), "personal", "20260304", &candidates)
                .unwrap();
        assert!(again.is_empty());
    }

    #[test]
    fn a_candidate_an_untouched_row_already_holds_is_current_and_writes_nothing() {
        let dir = test_journal();
        let row = detect(
            &dir,
            &["a1", "a2"],
            "2026-03-04T08:00:00",
            "2026-03-04T09:00:00",
        );
        let file = dir
            .path()
            .join("facets/personal/experiences/20260304.jsonl");
        let before = std::fs::read(&file).unwrap();
        let outcome = |acts: &[&str]| {
            upsert_detected_experience_outcome(
                dir.path(),
                "personal",
                "20260304",
                None,
                "Detected again",
                None,
                acts.iter().map(|id| act(id)).collect(),
                "2026-03-04T08:00:00",
                "2026-03-04T09:00:00",
                "2026-03-04T23:30:00Z",
            )
            .unwrap()
        };

        let stored = load_experiences(dir.path(), "personal", "20260304", true).unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, row.id);
        assert_eq!(
            outcome(&["a1", "a2"]),
            DetectedUpsert::Current(stored[0].clone())
        );
        assert_eq!(std::fs::read(&file).unwrap(), before);
        assert!(
            upsert_detected_experience(
                dir.path(),
                "personal",
                "20260304",
                None,
                "Detected again",
                None,
                vec![act("a1"), act("a2")],
                "2026-03-04T08:00:00",
                "2026-03-04T09:00:00",
                "2026-03-04T23:30:00Z",
            )
            .unwrap()
            .is_none()
        );

        // A row already holding a next-day activity is current, though the later-day guard
        // would keep a new next-day activity out.
        let evening = |day: &str, id: &str| ActivityRef {
            day: day.to_owned(),
            stream: "watch".to_owned(),
            id: id.to_owned(),
            facet: None,
        };
        let late = || vec![evening("20260303", "e1"), evening("20260304", "e2")];
        let late_upsert = || {
            upsert_detected_experience_outcome(
                dir.path(),
                "personal",
                "20260303",
                None,
                "Late night",
                None,
                late(),
                "2026-03-03T23:00:00",
                "2026-03-04T05:00:00",
                "2026-03-04T23:30:00Z",
            )
            .unwrap()
        };
        let DetectedUpsert::Written(late_row) = late_upsert() else {
            panic!("first upsert writes");
        };
        assert_eq!(late_row.activities.len(), 2);
        let late_file = dir
            .path()
            .join("facets/personal/experiences/20260303.jsonl");
        let late_before = std::fs::read(&late_file).unwrap();
        assert!(matches!(late_upsert(), DetectedUpsert::Current(row) if row.id == late_row.id));
        assert_eq!(std::fs::read(&late_file).unwrap(), late_before);

        // A muted row withholds what it covers.
        set_experience_hidden(
            dir.path(),
            "personal",
            "20260304",
            &row.id,
            true,
            "owner:mute",
            None,
            "2026-03-04T23:40:00Z",
        )
        .unwrap();
        assert_eq!(outcome(&["a1", "a2"]), DetectedUpsert::Withheld);
    }

    #[test]
    fn detecting_the_same_activities_again_moves_only_an_untouched_rows_end() {
        let dir = test_journal();
        write_activities(
            &dir,
            &[
                ("a1", "080000_4800"),
                ("b1", "100000_4800"),
                ("c1", "120000_4800"),
                ("d1", "140000_3600"),
            ],
        );
        let untouched = detect(&dir, &["a1"], "2026-03-04T08:00:00", "2026-03-04T09:00:00");
        detect(&dir, &["d1"], "2026-03-04T14:00:00", "2026-03-04T15:00:00");
        let titled = detect(&dir, &["b1"], "2026-03-04T10:00:00", "2026-03-04T11:00:00");
        update_experience_direct(
            dir.path(),
            "personal",
            "20260304",
            &titled.id,
            ExperienceDirectPatch {
                title: Some("Mine".to_owned()),
                summary: None,
                locations: None,
                moments: None,
                release_holds: Vec::new(),
                note: None,
                expected_revision: None,
            },
            "owner:update",
            "2026-03-04T23:10:00Z",
        )
        .unwrap();
        let shared = detect(&dir, &["c1"], "2026-03-04T12:00:00", "2026-03-04T13:00:00");
        let sent = dir.path().join("social/sent");
        std::fs::create_dir_all(&sent).unwrap();
        std::fs::write(
            sent.join("experience-shares.json"),
            serde_json::to_vec(&json!([{ "address": {
                "facet": "personal", "anchor_day": "20260304", "exp_id": shared.id
            }}]))
            .unwrap(),
        )
        .unwrap();
        let file = dir
            .path()
            .join("facets/personal/experiences/20260304.jsonl");
        let again = |id: &str, start: &str, end: &str| {
            upsert_detected_experience_outcome(
                dir.path(),
                "personal",
                "20260304",
                None,
                "Detected again",
                None,
                vec![act(id)],
                start,
                end,
                "2026-03-04T23:30:00Z",
            )
            .unwrap()
        };

        // The owner's words and what someone was sent stay as they are, and so does an end
        // the activity no longer reaches: its last recording was deleted meanwhile.
        let before = std::fs::read(&file).unwrap();
        for (id, start, end) in [
            ("b1", "2026-03-04T10:00:00", "2026-03-04T11:20:00"),
            ("c1", "2026-03-04T12:00:00", "2026-03-04T13:20:00"),
            ("d1", "2026-03-04T14:00:00", "2026-03-04T15:20:00"),
        ] {
            assert!(matches!(again(id, start, end), DetectedUpsert::Current(_)));
        }
        assert_eq!(std::fs::read(&file).unwrap(), before);

        let later = || again("a1", "2026-03-04T08:00:00", "2026-03-04T09:20:00");
        let DetectedUpsert::Written(moved) = later() else {
            panic!("a later end is written");
        };
        assert_eq!(moved.id, untouched.id);
        assert_eq!(moved.started_at, "2026-03-04T08:00:00");
        assert_eq!(moved.ended_at, "2026-03-04T09:20:00");
        assert_eq!(moved.activities, untouched.activities);
        assert!(moved.detect_recompose_pending);

        // The same answer again, or an earlier end, writes nothing.
        let after = std::fs::read(&file).unwrap();
        assert!(matches!(later(), DetectedUpsert::Current(_)));
        assert!(matches!(
            again("a1", "2026-03-04T08:00:00", "2026-03-04T09:00:00"),
            DetectedUpsert::Current(_)
        ));
        assert_eq!(std::fs::read(&file).unwrap(), after);
    }

    #[test]
    fn an_activity_left_out_of_an_experience_doesnt_set_its_times() {
        let dir = test_journal();
        // A call 15:40 to 15:50, a meeting 16:02 to 16:26, a photo at 16:13, an errand
        // 16:15 to 16:20, a walk 16:10 to 16:15, and a talk from 23:58 past midnight.
        write_activities(
            &dir,
            &[
                ("call", "154000_600"),
                ("meeting", "160200_1440"),
                ("photo", "161300_0"),
                ("errand", "161500_300"),
                ("walk", "161000_300"),
                ("talk", "235800_360"),
            ],
        );

        let meeting = detect(
            &dir,
            &["call", "meeting"],
            "2026-03-04T15:40:00",
            "2026-03-04T16:26:00",
        );
        update_experience_direct(
            dir.path(),
            "personal",
            "20260304",
            &meeting.id,
            ExperienceDirectPatch {
                title: Some("Mine".to_owned()),
                summary: None,
                locations: None,
                moments: None,
                release_holds: Vec::new(),
                note: None,
                expected_revision: None,
            },
            "owner:update",
            "2026-03-04T23:10:00Z",
        )
        .unwrap();
        // The retitled row keeps the meeting, so the rest is an Experience of its own.
        let rest = detect(
            &dir,
            &["meeting", "photo", "errand"],
            "2026-03-04T16:02:00",
            "2026-03-04T16:26:00",
        );
        assert_eq!(rest.activities, vec![act("errand"), act("photo")]);
        assert_eq!(rest.started_at, "2026-03-04T16:13:00");
        assert_eq!(rest.ended_at, "2026-03-04T16:20:00");

        // The same when the rest grows by one and the meeting is offered with it.
        let grown = detect(
            &dir,
            &["meeting", "photo", "errand", "walk"],
            "2026-03-04T16:02:00",
            "2026-03-04T16:26:00",
        );
        assert_eq!(grown.id, rest.id);
        assert_eq!(grown.activities.len(), 3);
        assert_eq!(grown.started_at, "2026-03-04T16:10:00");
        assert_eq!(grown.ended_at, "2026-03-04T16:20:00");

        // Detection counts a recording only to the end of its day. What's left does too.
        let talk = detect(
            &dir,
            &["meeting", "talk"],
            "2026-03-04T16:02:00",
            "2026-03-04T23:59:00",
        );
        assert_eq!(talk.activities, vec![act("talk")]);
        assert_eq!(talk.started_at, "2026-03-04T23:58:00");
        assert_eq!(talk.ended_at, "2026-03-04T23:59:00");
    }

    #[test]
    fn redetection_never_absorbs_an_edited_or_shared_row_into_a_larger_one() {
        let dir = test_journal();
        let edited = detect(&dir, &["a1"], "2026-03-04T08:00:00", "2026-03-04T09:00:00");
        update_experience_direct(
            dir.path(),
            "personal",
            "20260304",
            &edited.id,
            ExperienceDirectPatch {
                title: Some("Mine".to_owned()),
                summary: Some("In my words.".to_owned()),
                locations: None,
                moments: None,
                release_holds: Vec::new(),
                note: None,
                expected_revision: None,
            },
            "owner:update",
            "2026-03-04T23:10:00Z",
        )
        .unwrap();
        let shared = detect(&dir, &["c1"], "2026-03-04T12:00:00", "2026-03-04T13:00:00");
        let sent = dir.path().join("social/sent");
        std::fs::create_dir_all(&sent).unwrap();
        std::fs::write(
            sent.join("experience-shares.json"),
            serde_json::to_vec(&json!([{ "address": {
                "facet": "personal", "anchor_day": "20260304", "exp_id": shared.id
            }}]))
            .unwrap(),
        )
        .unwrap();
        let larger = detect(
            &dir,
            &["b1", "b2"],
            "2026-03-04T09:30:00",
            "2026-03-04T11:00:00",
        );

        // A candidate spanning all three folds only what detection may replace.
        let merged = detect(
            &dir,
            &["a1", "b1", "b3", "c1"],
            "2026-03-04T08:00:00",
            "2026-03-04T13:00:00",
        );
        assert_eq!(merged.id, larger.id);
        let rows = load_experiences(dir.path(), "personal", "20260304", true).unwrap();
        assert_eq!(
            ids(&dir),
            BTreeSet::from([edited.id.clone(), shared.id.clone(), larger.id.clone()])
        );
        let row = |id: &str| rows.iter().find(|row| row.id == id).unwrap();
        assert_eq!(row(&edited.id).title, "Mine");
        assert_eq!(row(&edited.id).summary, "In my words.");
        assert_eq!(row(&edited.id).activities, vec![act("a1")]);
        assert_eq!(row(&shared.id).activities, vec![act("c1")]);
        assert_eq!(
            row(&larger.id).activities,
            vec![act("b1"), act("b2"), act("b3")]
        );

        // An unreadable share record absorbs nothing.
        std::fs::write(sent.join("experience-shares.json"), b"{").unwrap();
        let untouched = detect(&dir, &["d1"], "2026-03-04T14:00:00", "2026-03-04T15:00:00");
        let unchanged = upsert_detected_experience_outcome(
            dir.path(),
            "personal",
            "20260304",
            None,
            "Detected",
            None,
            vec![act("b1"), act("d1")],
            "2026-03-04T09:30:00",
            "2026-03-04T15:00:00",
            "2026-03-04T23:20:00Z",
        )
        .unwrap();
        // d1's row holds it, but b1 stays in a row detection may not absorb: withheld.
        assert_eq!(unchanged, DetectedUpsert::Withheld);
        assert!(ids(&dir).contains(&untouched.id));
    }

    #[test]
    fn an_edited_row_grows_only_by_a_candidate_holding_all_its_activities() {
        let dir = test_journal();
        let edited = detect(
            &dir,
            &["a1", "a2"],
            "2026-03-04T08:00:00",
            "2026-03-04T09:00:00",
        );
        update_experience_direct(
            dir.path(),
            "personal",
            "20260304",
            &edited.id,
            ExperienceDirectPatch {
                title: Some("Mine".to_owned()),
                summary: None,
                locations: None,
                moments: None,
                release_holds: Vec::new(),
                note: None,
                expected_revision: None,
            },
            "owner:update",
            "2026-03-04T23:10:00Z",
        )
        .unwrap();

        // A partial overlap is a regroup: the edited row keeps exactly what it has, and the
        // candidate's other activities become an Experience of their own.
        let rest = detect(
            &dir,
            &["a2", "a3"],
            "2026-03-04T08:30:00",
            "2026-03-04T10:00:00",
        );
        assert_ne!(rest.id, edited.id);
        assert_eq!(rest.activities, vec![act("a3")]);
        let rows = load_experiences(dir.path(), "personal", "20260304", true).unwrap();
        let kept = rows.iter().find(|row| row.id == edited.id).unwrap();
        assert_eq!(kept.activities, vec![act("a1"), act("a2")]);
        assert_eq!(kept.title, "Mine");

        // A candidate holding all of its activities is a true extension: same id, same words.
        let grown = detect(
            &dir,
            &["a1", "a2", "a4"],
            "2026-03-04T08:00:00",
            "2026-03-04T11:00:00",
        );
        assert_eq!(grown.id, edited.id);
        assert_eq!(grown.title, "Mine");
        assert_eq!(grown.activities, vec![act("a1"), act("a2"), act("a4")]);
        assert_eq!(ids(&dir), BTreeSet::from([edited.id, rest.id]));
    }

    #[test]
    fn redetection_that_finds_nothing_clears_only_untouched_automatic_rows() {
        let dir = test_journal();
        let untouched = detect(&dir, &["a1"], "2026-03-04T08:00:00", "2026-03-04T09:00:00");
        let titled = detect(&dir, &["a2"], "2026-03-04T10:00:00", "2026-03-04T11:00:00");
        update_experience_direct(
            dir.path(),
            "personal",
            "20260304",
            &titled.id,
            ExperienceDirectPatch {
                title: Some("Mine".to_owned()),
                summary: None,
                locations: None,
                moments: None,
                release_holds: Vec::new(),
                note: None,
                expected_revision: None,
            },
            "owner:update",
            "2026-03-04T23:10:00Z",
        )
        .unwrap();
        let muted = detect(&dir, &["a3"], "2026-03-04T12:00:00", "2026-03-04T13:00:00");
        set_experience_hidden(
            dir.path(),
            "personal",
            "20260304",
            &muted.id,
            true,
            "owner:mute",
            None,
            "2026-03-04T23:11:00Z",
        )
        .unwrap();
        let shared = detect(&dir, &["a4"], "2026-03-04T14:00:00", "2026-03-04T15:00:00");
        let sent = dir.path().join("social/sent");
        std::fs::create_dir_all(&sent).unwrap();
        std::fs::write(
            sent.join("experience-shares.json"),
            serde_json::to_vec(&json!([{ "address": {
                "facet": "personal", "anchor_day": "20260304", "exp_id": shared.id
            }}]))
            .unwrap(),
        )
        .unwrap();

        let retired =
            retire_regrouped_auto_experiences(dir.path(), "personal", "20260304", &[]).unwrap();
        assert_eq!(retired, vec![untouched.id]);
        assert_eq!(
            ids(&dir),
            BTreeSet::from([titled.id, muted.id, shared.id.clone()])
        );

        // An unreadable share record retires nothing.
        std::fs::write(sent.join("experience-shares.json"), b"{").unwrap();
        detect(&dir, &["a5"], "2026-03-04T16:00:00", "2026-03-04T17:00:00");
        assert!(
            retire_regrouped_auto_experiences(dir.path(), "personal", "20260304", &[])
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn an_oversized_untouched_automatic_experience_marks_its_day() {
        let dir = test_journal();
        detect(
            &dir,
            &["a1", "a2"],
            "2026-03-04T08:00:00",
            "2026-03-04T09:00:00",
        );
        assert!(!day_holds_oversized_auto_experience(
            dir.path(),
            "20260304",
            15,
            12
        ));
        let long = detect(&dir, &["b1"], "2026-03-04T06:00:00", "2026-03-04T19:30:00");
        assert!(day_holds_oversized_auto_experience(
            dir.path(),
            "20260304",
            15,
            12
        ));
        set_experience_hidden(
            dir.path(),
            "personal",
            "20260304",
            &long.id,
            true,
            "owner:mute",
            None,
            "2026-03-04T23:11:00Z",
        )
        .unwrap();
        assert!(!day_holds_oversized_auto_experience(
            dir.path(),
            "20260304",
            15,
            12
        ));
        let many: Vec<String> = (0..16).map(|i| format!("c{i}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        detect(&dir, &many, "2026-03-04T10:00:00", "2026-03-04T11:00:00");
        assert!(day_holds_oversized_auto_experience(
            dir.path(),
            "20260304",
            15,
            12
        ));
        assert!(!day_holds_oversized_auto_experience(
            dir.path(),
            "20260305",
            15,
            12
        ));
    }

    #[test]
    fn detection_leaves_a_shared_experience_a_facet_merge_brought() {
        for shared in [false, true] {
            let dir = test_journal();
            let root = dir.path();
            write_activities(&dir, &[("a", "080000_900"), ("b", "090000_900")]);
            let (from, to) = ("2026-03-04T08:00:00", "2026-03-04T09:15:00");
            let row = detect(&dir, &["a", "b"], from, to);
            let sent = root.join("social").join("sent");
            std::fs::create_dir_all(&sent).unwrap();
            let address = json!({"facet": "personal", "anchor_day": "20260304", "exp_id": row.id});
            let share = json!({"link_id": "friend", "address": address, "unlisted": []});
            let shares = if shared { vec![share] } else { Vec::new() };
            std::fs::write(
                sent.join("experience-shares.json"),
                json!(shares).to_string(),
            )
            .unwrap();

            // `personal` is merged into `work`.
            let mut shares = SharesMove::prepare(root, "personal", "work").unwrap();
            let facets = root.join("facets");
            let id = |facet: &str| crate::observe_facet_write_identity(root, facet).unwrap();
            let retired = json!({"names": {"personal": {
                "state": "merged", "id": id("personal"), "successor": id("work"),
            }}});
            for folder in ["activities", "experiences"] {
                let to = facets.join("work").join(folder);
                let _ = std::fs::remove_dir_all(&to);
                std::fs::rename(facets.join("personal").join(folder), to).unwrap();
            }
            std::fs::remove_dir_all(facets.join("personal")).unwrap();
            std::fs::write(facets.join("retired.json"), retired.to_string()).unwrap();
            shares.save().unwrap();
            save_moved_experiences(root, "personal", "work").unwrap();
            drop(shares);

            let candidates = [vec![act("a")]];
            let gone = retire_regrouped_auto_experiences(root, "work", "20260304", &candidates);

            let expected = if shared { vec![] } else { vec![row.id.clone()] };
            assert_eq!(gone.unwrap(), expected);
            let left = get_experience(root, "work", "20260304", &row.id).unwrap();
            let left = left.map(|left| left.activities);
            assert_eq!(left, shared.then_some(row.activities));
        }
    }

    const REWRITTEN_AT: &str = "2026-03-04T23:30:00Z";

    /// Walks at 8, 9 and 10 o'clock, each its own activity.
    fn write_walks(dir: &TempDir) {
        let walks = [
            ("a", "080000_900"),
            ("b", "090000_900"),
            ("c", "100000_900"),
        ];
        write_activities(dir, &walks);
    }

    fn walk(id: &str, hour: u32, words: &str, by: &[&str]) -> ExperienceMoment {
        ExperienceMoment {
            id: id.to_owned(),
            started_at: format!("2026-03-04 {hour:02}:00"),
            ended_at: format!("2026-03-04 {hour:02}:15"),
            summary: words.to_owned(),
            activity_refs: by.iter().map(|id| act(id)).collect(),
            segment_refs: vec![],
            media_refs: vec![],
        }
    }

    /// Writes the Experience again, as the composer would, with these `untold` moments.
    fn rewrite(
        dir: &TempDir,
        id: &str,
        untold: &ExperienceRewrite,
        moments: Vec<ExperienceMoment>,
    ) -> ExperienceRecord {
        let words = ComposedExperienceUpdate {
            title: "Three walks".to_owned(),
            summary: "Alex walked.".to_owned(),
            locations: vec![],
            entity_refs: vec![],
            moments,
            started_at: None,
            ended_at: None,
        };
        let row = read_row(dir, id);
        apply_partly_composed_experience(dir.path(), &row, untold, words, REWRITTEN_AT)
            .unwrap()
            .unwrap()
    }

    fn read_row(dir: &TempDir, id: &str) -> ExperienceRecord {
        get_experience(dir.path(), "personal", "20260304", id)
            .unwrap()
            .unwrap()
    }

    /// The three walks with a moment each, `m1` to `m3`.
    fn three_walks() -> (TempDir, String) {
        let dir = test_journal();
        write_walks(&dir);
        let (from, to) = ("2026-03-04T08:00:00", "2026-03-04T10:15:00");
        let id = detect(&dir, &["a", "b", "c"], from, to).id;
        let moments = vec![
            walk("m1", 8, "first", &["a"]),
            walk("m2", 9, "second", &["b"]),
            walk("m3", 10, "third", &["c"]),
        ];
        rewrite(&dir, &id, &ExperienceRewrite::default(), moments);
        (dir, id)
    }

    /// What the composer writes when it was given the first and the last walk.
    fn without_the_second() -> Vec<ExperienceMoment> {
        vec![
            walk("m1", 8, "first again", &["a"]),
            walk("m2", 10, "third again", &["c"]),
        ]
    }

    fn told(row: &ExperienceRecord) -> Vec<(&str, &str)> {
        let moments = row.moments.iter();
        moments
            .map(|m| (m.id.as_str(), m.summary.as_str()))
            .collect()
    }

    const ONLY_TWO: [(&str, &str); 2] = [("m1", "first again"), ("m3", "third again")];

    /// What is on disk of the walk at `hour`.
    fn line(id: &str, hour: u32) -> Value {
        json!({"id": id, "stream": "watch", "activity": "social",
            "segments": [format!("{hour:02}0000_900")]})
    }

    /// The moments the composer isn't told all of, with these lines in the day file.
    /// It can all be read again after that.
    fn untold_with(dir: &TempDir, id: &str, lines: &[Vec<u8>]) -> ExperienceRewrite {
        let path = dir.path().join("facets/personal/activities/20260304.jsonl");
        let whole = std::fs::read(&path).unwrap();
        std::fs::write(&path, lines.join(&b'\n')).unwrap();
        let inputs = experience_composition_inputs(dir.path(), &read_row(dir, id)).unwrap();
        std::fs::write(&path, whole).unwrap();
        inputs.rewrite
    }

    /// As [`untold_with`], with only the second walk's line cut short.
    fn untold_of_the_second(dir: &TempDir, id: &str) -> ExperienceRewrite {
        let [a, c] = [line("a", 8), line("c", 10)].map(|row| row.to_string().into_bytes());
        untold_with(dir, id, &[a, br#"{"id": "b", "stre"#.to_vec(), c])
    }

    #[test]
    fn a_moment_stays_when_the_composer_is_not_told_of_an_activity_still_there() {
        let bytes = |row: Value| row.to_string().into_bytes();
        let short = br#"{"id": "b", "stre"#.to_vec();
        let mut hidden = line("b", 9);
        hidden["hidden"] = json!(true);
        let mut no_time = line("b", 9);
        no_time["segments"] = json!(["morning"]);
        let mut no_list = line("b", 9);
        no_list["segments"] = json!("090000_900");
        let mut no_recording = line("b", 9);
        no_recording["segments"] = json!([]);
        let mut plan = line("b", 9);
        plan["source"] = json!("anticipated");
        for (case, second, stays) in [
            ("a line cut short", vec![short.clone()], true),
            ("a line that isn't text", vec![b"\xff\xfe".to_vec()], true),
            ("no time the composer can use", vec![bytes(no_time)], true),
            (
                "nothing that is a list of times",
                vec![bytes(no_list)],
                true,
            ),
            ("gone from a day read whole", vec![], false),
            (
                "no recording left behind it",
                vec![bytes(no_recording)],
                false,
            ),
            (
                "hidden, and the composer reads it",
                vec![bytes(hidden)],
                false,
            ),
            (
                "a plan, beside a line cut short",
                vec![bytes(plan), br#"{"id": "#.to_vec()],
                false,
            ),
        ] {
            let (dir, id) = three_walks();
            let mut day = vec![bytes(line("a", 8))];
            day.extend(second);
            day.push(bytes(line("c", 10)));
            let untold = untold_with(&dir, &id, &day);
            let expected: &[&str] = if stays { &["m2"] } else { &[] };
            assert!(
                untold.untold_moments.iter().eq(expected),
                "{case}: {untold:?}"
            );

            // The day is as it was by the time the words are there.
            let after = rewrite(&dir, &id, &untold, without_the_second());
            let mut words = ONLY_TWO.to_vec();
            if stays {
                words.insert(1, ("m2", "second"));
            }
            assert_eq!(told(&after), words, "{case}");
            // Nothing new was said in it, for a share that waits for what is.
            let new = &after.journal_additions.last().unwrap().moment_ids;
            assert_eq!(new, &["m1", "m3"], "{case}");

            // With all of it read, the composer has the word again.
            let mut all = without_the_second();
            all.push(walk("m3", 9, "second again", &["b"]));
            let whole = rewrite(&dir, &id, &ExperienceRewrite::default(), all);
            assert_eq!(whole.moments[1].summary, "second again", "{case}");
            assert_eq!(whole.moments[1].id == "m2", stays, "{case}");
        }
    }

    /// Each activity counts by itself, also where a day gives the composer nothing.
    #[test]
    fn a_moment_stays_only_when_nothing_it_rests_on_is_gone() {
        for (deleted, how) in [(false, "as it was"), (true, "after a delete")] {
            let dir = test_journal();
            write_activities(&dir, &[("a", "080000_900"), ("z", "110000_900")]);
            let of = |day: &str, id: &str| ActivityRef {
                day: day.to_owned(),
                ..act(id)
            };
            let days = dir.path().join("facets/personal/activities");
            let next = |ids: &[&str], more: &str| {
                let rows: String = ids.iter().map(|id| format!("{}\n", line(id, 9))).collect();
                std::fs::write(days.join("20260305.jsonl"), rows + more).unwrap();
            };
            next(&["b", "plan"], "");
            std::fs::write(days.join("20260306.jsonl"), line("gone", 9).to_string()).unwrap();
            let [a, z] = ["a", "z"].map(|id| of("20260304", id));
            let [b, plan] = ["b", "plan"].map(|id| of("20260305", id));
            let gone = of("20260306", "gone");
            let all = [&a, &z, &b, &plan, &gone].map(ActivityRef::clone).to_vec();
            let at = "2026-03-06T21:00:00Z";
            let row = create_owner_experience(
                dir.path(),
                "personal",
                all,
                None,
                None,
                "owner:create",
                at,
            )
            .unwrap();
            let rests_on = |id: &str, acts: &[&ActivityRef]| ExperienceMoment {
                activity_refs: acts.iter().map(|act| (*act).clone()).collect(),
                ..walk(id, 9, id, &[])
            };
            let moments = vec![
                rests_on("m1", &[&a]),
                rests_on("m2", &[&b]),
                rests_on("m3", &[&plan]),
                rests_on("m4", &[&gone]),
                rests_on("m5", &[&a, &b]),
                rests_on("m6", &[&b, &gone]),
                rests_on("m7", &[&b, &plan]),
            ];
            rewrite(&dir, &row.id, &ExperienceRewrite::default(), moments);
            if deleted {
                let segment = ("20260304".into(), "watch".into(), "110000_900".into());
                let of = (
                    "20260304".into(),
                    "personal".into(),
                    "watch".into(),
                    "z".into(),
                );
                let removed = &[segment];
                cascade_experiences_for_removed_segments(
                    dir.path(),
                    removed,
                    &[of],
                    &[],
                    CutBy::Trash("deleted"),
                    &mut ExperienceDays::default(),
                    at,
                )
                .unwrap();
            }

            // The next day has no row the composer can use: one line can't be read, and
            // one is a plan by now. The day after has lost its only one.
            let mut other = line("plan", 9);
            other["source"] = json!("anticipated");
            next(&[], &format!("{other}\n{{\"id\": \"b\""));
            std::fs::write(days.join("20260306.jsonl"), "").unwrap();
            let row = read_row(&dir, &row.id);
            let inputs = experience_composition_inputs(dir.path(), &row).unwrap();
            assert_eq!(inputs.rows.len(), 1, "{how}");
            let expected: &[&str] = if deleted { &[] } else { &["m2", "m5"] };
            assert!(
                inputs.rewrite.untold_moments.iter().eq(expected),
                "{how}: {inputs:?}"
            );
        }
    }

    #[test]
    fn a_whole_day_that_could_not_be_opened_keeps_its_moments() {
        let dir = test_journal();
        write_walks(&dir);
        let next = ActivityRef {
            day: "20260305".to_owned(),
            ..act("d")
        };
        let days = dir.path().join("facets/personal/activities");
        std::fs::create_dir_all(days.join("20260305.jsonl")).unwrap();
        let both = vec![act("a"), next.clone()];
        let row = create_owner_experience(
            dir.path(),
            "personal",
            both,
            None,
            None,
            "owner:create",
            "2026-03-05T21:00:00Z",
        )
        .unwrap();
        let mut late = walk("m2", 9, "the day after", &[]);
        late.activity_refs = vec![next];
        let first = vec![walk("m1", 8, "first", &["a"]), late];
        rewrite(&dir, &row.id, &ExperienceRewrite::default(), first);

        let inputs = experience_composition_inputs(dir.path(), &read_row(&dir, &row.id)).unwrap();
        let again = vec![walk("m1", 8, "first again", &["a"])];
        let after = rewrite(&dir, &row.id, &inputs.rewrite, again);
        assert_eq!(
            told(&after),
            [("m1", "first again"), ("m2", "the day after")]
        );
    }

    /// Its words are of both, and the owner took one of them out.
    #[test]
    fn a_moment_that_lost_an_activity_to_the_owner_does_not_stay() {
        let (dir, id) = three_walks();
        let mut moments = without_the_second();
        moments.push(walk("m2", 9, "second", &["b"]));
        moments.push(walk("m4", 11, "second and third", &["b", "c"]));
        let row = rewrite(&dir, &id, &ExperienceRewrite::default(), moments);
        let ids = |at: usize| row.moments[at].id.clone();
        let (second, both) = (ids(1), ids(3));
        assert!(
            untold_of_the_second(&dir, &id)
                .untold_moments
                .iter()
                .eq([&second, &both])
        );
        let change = ExperienceActivitiesMutation {
            remove: vec![act("c")],
            ..Default::default()
        };
        let (day, at) = ("20260304", "2026-03-04T23:40:00Z");
        mutate_experience_activities(dir.path(), "personal", day, &id, change, "owner", at)
            .unwrap();
        assert!(read_row(&dir, &id).moments.iter().any(|m| m.id == both));
        let untold = untold_of_the_second(&dir, &id);
        assert!(untold.untold_moments.iter().eq([&second]));
        let after = rewrite(&dir, &id, &untold, vec![walk("m1", 8, "first", &["a"])]);
        assert_eq!(after.moments.len(), 2);
        // Written since, so what is there now tells nothing of it.
        assert!(
            untold_of_the_second(&dir, &id)
                .untold_moments
                .iter()
                .eq([&second])
        );
    }

    #[test]
    fn what_was_put_in_takes_no_moment_with_it() {
        let (dir, id) = three_walks();
        let walks = [
            ("a", "080000_900"),
            ("b", "090000_900"),
            ("c", "100000_900"),
            ("d", "110000_900"),
        ];
        write_activities(&dir, &walks);
        let change = ExperienceActivitiesMutation {
            add: vec![act("d")],
            ..Default::default()
        };
        let (day, at) = ("20260304", "2026-03-04T23:20:00Z");
        mutate_experience_activities(dir.path(), "personal", day, &id, change, "owner", at)
            .unwrap();
        let untold = untold_of_the_second(&dir, &id);
        assert!(untold.untold_moments.iter().eq(["m2"]), "{untold:?}");
    }

    #[test]
    fn an_older_edit_of_the_activities_leaves_nothing_to_stay() {
        let (dir, id) = three_walks();
        let moments = vec![
            walk("m1", 8, "first", &["a"]),
            walk("m2", 9, "second and third", &["b", "c"]),
        ];
        rewrite(&dir, &id, &ExperienceRewrite::default(), moments);
        let change = ExperienceActivitiesMutation {
            remove: vec![act("c")],
            ..Default::default()
        };
        let (day, at) = ("20260304", "2026-03-04T23:20:00Z");
        mutate_experience_activities(dir.path(), "personal", day, &id, change, "owner", at)
            .unwrap();
        // As an older journal wrote it, which said nothing of the moment.
        let file = dir
            .path()
            .join("facets/personal/experiences/20260304.jsonl");
        let mut row: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let edit = row["edits"].as_array_mut().unwrap().last_mut().unwrap();
        let named = edit.as_object_mut().unwrap().remove("trimmed_moments");
        assert_eq!(named.unwrap().as_array().unwrap().len(), 1);
        std::fs::write(&file, format!("{row}\n")).unwrap();

        let untold = untold_of_the_second(&dir, &id);
        assert!(untold.untold_moments.is_empty(), "{untold:?}");
    }

    #[test]
    fn what_was_let_go_of_does_not_stay_because_its_activity_could_not_be_read() {
        let edit = |dir: &TempDir, id: &str, patch| {
            let (day, at) = ("20260304", "2026-03-04T23:20:00Z");
            update_experience_direct(dir.path(), "personal", day, id, patch, "owner", at).unwrap()
        };
        let remove = |dir: &TempDir, id: &str| {
            let change = ExperienceActivitiesMutation {
                remove: vec![act("b")],
                ..Default::default()
            };
            let (day, at) = ("20260304", "2026-03-04T23:21:00Z");
            mutate_experience_activities(dir.path(), "personal", day, id, change, "owner", at)
                .unwrap()
        };
        let hold_the_second = |dir: &TempDir, id: &str| {
            let mut moments = read_row(dir, id).moments;
            moments[1].summary = "second, in my words".to_owned();
            let patch = ExperienceDirectPatch {
                moments: Some(moments),
                ..Default::default()
            };
            assert!(edit(dir, id, patch).owner_holds.moment_ids.contains("m2"));
        };
        let let_go_of_it = |dir: &TempDir, id: &str| {
            let patch = ExperienceDirectPatch {
                release_holds: vec!["moment:m2".to_owned()],
                ..Default::default()
            };
            assert!(edit(dir, id, patch).owner_holds.moment_ids.is_empty());
        };

        // The owner took the activity out.
        let (dir, id) = three_walks();
        remove(&dir, &id);
        let after = rewrite(
            &dir,
            &id,
            &untold_of_the_second(&dir, &id),
            without_the_second(),
        );
        assert_eq!(told(&after), ONLY_TWO);
        assert_eq!(after.owner_holds.excluded_activities, [act("b")]);

        // The owner took the moment out.
        let (dir, id) = three_walks();
        let mut moments = read_row(&dir, &id).moments;
        moments.remove(1);
        let patch = ExperienceDirectPatch {
            moments: Some(moments),
            release_holds: vec!["moments".to_owned()],
            ..Default::default()
        };
        edit(&dir, &id, patch);
        let after = rewrite(
            &dir,
            &id,
            &untold_of_the_second(&dir, &id),
            without_the_second(),
        );
        assert!(!told(&after).iter().any(|(_, words)| *words == "second"));

        // The owner's own words, let go of after the activity was taken out.
        let (dir, id) = three_walks();
        hold_the_second(&dir, &id);
        remove(&dir, &id);
        let_go_of_it(&dir, &id);
        let after = rewrite(
            &dir,
            &id,
            &untold_of_the_second(&dir, &id),
            without_the_second(),
        );
        assert_eq!(told(&after), ONLY_TWO);

        // Let go of while the activity is still in it. The composer can't write its own.
        let (dir, id) = three_walks();
        hold_the_second(&dir, &id);
        let_go_of_it(&dir, &id);
        let after = rewrite(
            &dir,
            &id,
            &untold_of_the_second(&dir, &id),
            without_the_second(),
        );
        assert_eq!(told(&after), ONLY_TWO);
    }

    /// The owner's words aren't written again, so a rewrite doesn't take what they tell
    /// of something that was taken out before it.
    #[test]
    fn what_the_owner_let_go_of_does_not_stay_for_what_it_lost_before_the_last_rewrite() {
        let (day, at) = ("20260304", "2026-03-04T23:20:00Z");
        for how in ["taken out", "deleted"] {
            for release in ["moment:m2", "moments"] {
                let (dir, id) = three_walks();
                let first = || walk("m1", 8, "first", &["a"]);
                let both = walk("m2", 9, "second and third", &["b", "c"]);
                rewrite(
                    &dir,
                    &id,
                    &ExperienceRewrite::default(),
                    vec![first(), both],
                );
                let mut moments = read_row(&dir, &id).moments;
                let both = moments[1].id.clone();
                moments[1].summary = "second and third, in my words".to_owned();
                let edit = |patch| {
                    update_experience_direct(dir.path(), "personal", day, &id, patch, "owner", at)
                        .unwrap()
                };
                edit(ExperienceDirectPatch {
                    moments: Some(moments),
                    ..Default::default()
                });
                if how == "taken out" {
                    let change = ExperienceActivitiesMutation {
                        remove: vec![act("c")],
                        ..Default::default()
                    };
                    let root = dir.path();
                    mutate_experience_activities(root, "personal", day, &id, change, "owner", at)
                        .unwrap();
                } else {
                    let [day, stream, of] = [day, "watch", "c"].map(str::to_owned);
                    let segment = (day.clone(), stream.clone(), "100000_900".to_owned());
                    let of = (day, "personal".to_owned(), stream, of);
                    cascade_experiences_for_removed_segments(
                        dir.path(),
                        &[segment],
                        &[of],
                        &[],
                        CutBy::Trash("deleted"),
                        &mut ExperienceDays::default(),
                        at,
                    )
                    .unwrap();
                }
                let row = rewrite(&dir, &id, &ExperienceRewrite::default(), vec![first()]);
                assert_eq!(row.moments[1].activity_refs, [act("b")], "{how}");
                edit(ExperienceDirectPatch {
                    release_holds: vec![release.replace("m2", &both)],
                    ..Default::default()
                });
                assert!(
                    untold_of_the_second(&dir, &id).untold_moments.is_empty(),
                    "{how}, {release}"
                );
            }
        }
    }

    #[test]
    fn a_moment_written_again_since_it_lost_an_activity_stays() {
        let (dir, id) = three_walks();
        let first = || walk("m1", 8, "first", &["a"]);
        let both = walk("m2", 9, "second and third", &["b", "c"]);
        let row = rewrite(
            &dir,
            &id,
            &ExperienceRewrite::default(),
            vec![first(), both],
        );
        let both = row.moments[1].id.clone();
        let change = ExperienceActivitiesMutation {
            remove: vec![act("c")],
            ..Default::default()
        };
        let (day, at) = ("20260304", "2026-03-04T23:20:00Z");
        mutate_experience_activities(dir.path(), "personal", day, &id, change, "owner", at)
            .unwrap();
        assert!(untold_of_the_second(&dir, &id).untold_moments.is_empty());
        let again = vec![first(), walk("m2", 9, "second again", &["b"])];
        let row = rewrite(&dir, &id, &ExperienceRewrite::default(), again);
        assert_eq!(told(&row)[1], (both.as_str(), "second again"));
        assert!(
            untold_of_the_second(&dir, &id)
                .untold_moments
                .iter()
                .eq([&both])
        );
    }

    #[test]
    fn what_the_owner_holds_stays_once_when_its_activity_could_not_be_read() {
        let (dir, id) = three_walks();
        let mut moments = read_row(&dir, &id).moments;
        moments[1].summary = "second, in my words".to_owned();
        let patch = ExperienceDirectPatch {
            moments: Some(moments),
            ..Default::default()
        };
        let (day, at) = ("20260304", "2026-03-04T23:20:00Z");
        update_experience_direct(dir.path(), "personal", day, &id, patch, "owner", at).unwrap();
        let after = rewrite(
            &dir,
            &id,
            &untold_of_the_second(&dir, &id),
            without_the_second(),
        );
        let [first, third] = ONLY_TWO;
        assert_eq!(told(&after), [first, ("m2", "second, in my words"), third]);
        assert!(after.owner_holds.moment_ids.contains("m2"));
    }

    #[test]
    fn only_a_delete_that_could_affect_the_moment_prevents_carrying_it_forward() {
        use solstone_core_removals::{Action, Removal, Surface, Unit};
        let tombstone = |dir: &TempDir, day: &str| {
            let place = dir.path().join(format!("chronicle/{day}/watch/110000_900"));
            std::fs::create_dir_all(&place).unwrap();
            std::fs::write(place.join("tombstone.json"), "{}").unwrap();
        };
        let email = |dir: &TempDir, day: &str| {
            Removal::begin(dir.path(), Action::MailboxDelete, Surface::Cli).record(Unit::Email {
                day: day.to_owned(),
                segment: "110000_900".to_owned(),
            });
        };
        // One that can't be read could be of any day.
        let unreadable = |dir: &TempDir, _: &str| {
            let record = dir.path().join(solstone_core_removals::RECORD_DIR);
            std::fs::create_dir_all(&record).unwrap();
            std::fs::write(record.join("0.json"), "not an entry").unwrap();
        };
        let (day, next) = ("20260304", "20260305");
        for (what, delete, of, stays) in [
            (
                "a recording",
                &tombstone as &dyn Fn(&TempDir, &str),
                day,
                false,
            ),
            ("a recording", &tombstone, next, true),
            ("an unrelated email", &email, day, true),
            ("an email", &email, next, true),
            ("no mail involved", &unreadable, next, true),
        ] {
            for while_it_is_written in [false, true] {
                let (dir, id) = three_walks();
                if !while_it_is_written {
                    delete(&dir, of);
                }
                let untold = untold_of_the_second(&dir, &id);
                if while_it_is_written {
                    delete(&dir, of);
                }
                let after = rewrite(&dir, &id, &untold, without_the_second());
                let mut words = ONLY_TWO.to_vec();
                if stays {
                    words.insert(1, ("m2", "second"));
                }
                assert_eq!(told(&after), words, "{what}, {of}, {while_it_is_written}");
            }
        }
    }

    #[test]
    fn a_staged_removal_without_the_original_directory_counts_in_its_stream() {
        for stream in ["watch", "phone"] {
            let (dir, id) = three_walks();
            let untold = untold_of_the_second(&dir, &id);
            let staged = dir
                .path()
                .join(format!("chronicle/20260304/{stream}/.removing_110000_900"));
            std::fs::create_dir_all(&staged).unwrap();
            std::fs::write(staged.join("tombstone.json"), "{}").unwrap();
            let row = rewrite(&dir, &id, &untold, without_the_second());
            assert_eq!(told(&row).contains(&("m2", "second")), stream == "phone");
        }
    }

    #[test]
    fn a_photo_from_another_stream_and_an_email_that_shared_a_segment() {
        use solstone_core_removals::{Action, Removal, Surface, Unit};
        for (stream, cited, stays) in [
            ("phone", None, true),
            ("phone", Some("phone"), false),
            ("phone", Some("audio"), false),
            ("import.email", Some("import.email"), false),
        ] {
            let (dir, id) = three_walks();
            let mut second = walk("m2", 9, "second", &["b"]);
            if let Some(source) = cited {
                second
                    .media_refs
                    .push(format!("20260304/{source}/090000_900"));
            }
            rewrite(&dir, &id, &ExperienceRewrite::default(), vec![second]);
            let untold = untold_of_the_second(&dir, &id);
            assert_eq!(untold.untold_moments.len(), 1);
            let place = dir
                .path()
                .join(format!("chronicle/20260304/{stream}/090000_900"));
            std::fs::create_dir_all(&place).unwrap();
            if stream == "import.email" {
                Removal::begin(dir.path(), Action::MailboxDelete, Surface::Cli).record(
                    Unit::Email {
                        day: "20260304".into(),
                        segment: "090000_900".into(),
                    },
                );
            } else {
                std::fs::write(place.join("tombstone.json"), "{}").unwrap();
            }
            let after = rewrite(&dir, &id, &untold, vec![]);
            assert_eq!(!after.moments.is_empty(), stays, "{stream} {cited:?}");
        }
    }

    #[test]
    fn a_moment_across_midnight_stays_only_if_nothing_was_deleted_from_either_day() {
        for (deleted, stays) in [
            ("20260303", true),
            ("20260304", false),
            ("20260305", false),
            ("20260306", true),
        ] {
            let (dir, id) = three_walks();
            let next = dir.path().join("facets/personal/activities/20260305.jsonl");
            std::fs::write(&next, line("d", 0).to_string()).unwrap();
            let late = ActivityRef {
                day: "20260305".to_owned(),
                ..act("d")
            };
            let add = ExperienceActivitiesMutation {
                add: vec![late.clone()],
                ..Default::default()
            };
            let (day, at) = ("20260304", "2026-03-05T08:00:00Z");
            mutate_experience_activities(dir.path(), "personal", day, &id, add, "owner", at)
                .unwrap();
            let mut home = walk("m2", 23, "home past midnight", &["c"]);
            home.activity_refs.push(late);
            let first = || walk("m1", 8, "first", &["a"]);
            rewrite(
                &dir,
                &id,
                &ExperienceRewrite::default(),
                vec![first(), home],
            );

            std::fs::write(&next, br#"{"id": "d", "stre"#).unwrap();
            let read = experience_composition_inputs(dir.path(), &read_row(&dir, &id)).unwrap();
            let place = format!("chronicle/{deleted}/watch/110000_900");
            std::fs::create_dir_all(dir.path().join(&place)).unwrap();
            std::fs::write(dir.path().join(place).join("tombstone.json"), "{}").unwrap();
            let after = rewrite(&dir, &id, &read.rewrite, vec![first()]);
            let summaries: Vec<_> = after.moments.iter().map(|m| m.summary.as_str()).collect();
            let expected: &[&str] = if stays {
                &["first", "home past midnight"]
            } else {
                &["first"]
            };
            assert_eq!(summaries, expected, "{deleted}");
        }
    }

    #[test]
    fn after_a_delete_only_what_could_be_read_is_told() {
        let (dir, id) = three_walks();
        let third = ("20260304", "watch", "100000_900");
        let segment = (third.0.into(), third.1.into(), third.2.into());
        let of = (
            third.0.into(),
            "personal".into(),
            third.1.into(),
            "c".into(),
        );
        let at = "2026-03-04T23:20:00Z";
        cascade_experiences_for_removed_segments(
            dir.path(),
            &[segment],
            &[of],
            &[],
            CutBy::Trash("deleted"),
            &mut ExperienceDays::default(),
            at,
        )
        .unwrap();
        assert_eq!(
            told(&read_row(&dir, &id)),
            [("m1", "first"), ("m2", "second")]
        );
        // Nothing shows that the second one has no word of the deleted recording.
        let first = vec![walk("m1", 8, "first again", &["a"])];
        let after = rewrite(&dir, &id, &untold_of_the_second(&dir, &id), first);
        assert_eq!(told(&after), [("m1", "first again")]);
    }

    #[test]
    fn live_experience_helpers_exclude_hidden_muted_and_malformed_facets_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let write = |rel: &str, text: &str| {
            let path = dir.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write("facets/personal/facet.json", r#"{"title":"Personal"}"#);
        write(
            "facets/muted_one/facet.json",
            r#"{"title":"Muted","muted":true}"#,
        );
        write("facets/broken/facet.json", "{not json");

        let make_row =
            |id: &str, facet: &str, day: &str, title: &str, summary: &str, hidden: bool| {
                json!({
                    "id": id,
                    "primary_facet": facet,
                    "anchor_day": day,
                    "started_at": format!("{}-{}-{}T10:00:00", &day[0..4], &day[4..6], &day[6..8]),
                    "ended_at": format!("{}-{}-{}T11:00:00", &day[0..4], &day[4..6], &day[6..8]),
                    "hidden": hidden,
                    "title": title,
                    "summary": summary,
                })
                .to_string()
            };
        write(
            "facets/personal/experiences/20260308.jsonl",
            &[
                make_row(
                    "exp_shown",
                    "personal",
                    "20260308",
                    "Sunday brunch",
                    "Pancakes with friends.",
                    false,
                ),
                make_row(
                    "exp_hidden",
                    "personal",
                    "20260308",
                    "Hidden event",
                    "Should stay out.",
                    true,
                ),
                make_row("exp_blank", "personal", "20260308", "   ", "", false),
            ]
            .join("\n"),
        );
        write(
            "facets/personal/experiences/20260314.jsonl",
            &make_row(
                "exp_sat",
                "personal",
                "20260314",
                "",
                "Saturday market walk.",
                false,
            ),
        );
        write(
            "facets/personal/experiences/20260315.jsonl",
            &make_row(
                "exp_next_week",
                "personal",
                "20260315",
                "Next Sunday",
                "Outside week.",
                false,
            ),
        );
        write(
            "facets/muted_one/experiences/20260308.jsonl",
            &make_row(
                "exp_muted",
                "muted_one",
                "20260308",
                "Muted event",
                "Must stay out.",
                false,
            ),
        );
        write(
            "facets/broken/experiences/20260308.jsonl",
            &make_row(
                "exp_broken",
                "broken",
                "20260308",
                "Malformed facet",
                "Must stay out.",
                false,
            ),
        );

        let day = load_live_experiences_on_day(dir.path(), "20260308").unwrap();
        let day_ids: Vec<&str> = day.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(day_ids, vec!["exp_blank", "exp_shown"]);
        let day_displayable: Vec<&str> = day
            .iter()
            .filter(|e| is_displayable_experience(e))
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(day_displayable, vec!["exp_shown"]);

        let week = load_live_experiences_in_week(dir.path(), "20260308").unwrap();
        let week_displayable: Vec<&str> = week
            .iter()
            .filter(|e| is_displayable_experience(e))
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(week_displayable, vec!["exp_shown", "exp_sat"]);
    }
}
