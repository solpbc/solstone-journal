// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Safe, journal-root-explicit merge of a portable journal archive.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_entity::{
    AmbiguityObservation, BroughtIn, DismissedName, EntityResolutionOutcome, JournalEntity, NameOf,
    PairRefusals, PoliteCandidateMeta, archive_dedupe_akas, archive_dedupe_emails,
    every_journal_entity, live_journal_entities, notify_entity_change, read_journal_principal,
    record_ambiguity_observations, record_brought_in, resolve_name_evidence_ruling_out,
};
use solstone_core_entity_matching::{canonical_entity_type, normalize_resolution_query};
use solstone_core_facets::{
    ObservationParseSource, hold_facet_trust_lock, parse_observation_file, read_activity_file,
    read_experience_file, read_facet_entity_link, read_facet_entity_observations, read_log_file,
    read_news_file, serialize_observation_rows,
};
use solstone_core_format::content::body_hidden_days::{
    HIDDEN_DAYS_RELATIVE_PATH, HiddenDays, MAX_HIDDEN_DAYS_BYTES, hidden_days_path,
    parse_hidden_days, read_hidden_days,
};
use solstone_core_import::ImportPreview;
use solstone_core_ingest_resolve::segment_key_candidates;
use solstone_core_journal_io::{
    AtomicWriteOptions, DirectoryIdentityWitness, FileLock, HealthMarker, HealthMarkerKind,
    JournalRootError, LockError, LockOptions, PathError, PathOrDay, RecordIdentity, Segment,
    StagedDirOptions, StreamLocation, append_jsonl, atomic_replace, contained_path,
    health_marker_path, hold_lock, is_day_key, is_publication_candidate_name, iter_segments,
    publish_staged_dir, realpath_non_strict, write_bytes_exclusive,
};
use solstone_core_location::body_hidden::{BodyHiddenError, merge_hidden_body_days};
use solstone_core_segment::touch_stream_health_marker;
use zip::ZipArchive;

use crate::{ArchiveSafetyPhase, ImportSourcesError, MergeMutationState};

/// Installation and service trees reported as warnings during preview.
/// These names are tested only at the archive root; they never prune an
/// identically named entity, facet, import member or capture source.
const AUTHORED_TOP_LEVEL_PRUNES: &[&str] = &[
    "config",
    "link",
    "tokens",
    "awareness",
    "apps",
    "backup",
    "solstone",
];
const JOURNAL_FAMILY_ROOTS: &[&str] = &["chronicle", "entities", "facets", "imports"];
const ZIP_LOCAL: [u8; 4] = [b'P', b'K', 3, 4];
const ZIP_EOCD: [u8; 4] = [b'P', b'K', 5, 6];
const ZIP_SPAN: [u8; 4] = [b'P', b'K', 7, 8];
use solstone_core_cli_copy::MessageDetail;

const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
/// Fuzzy name-match floor for an imported entity, on the matcher's 0-100
/// similarity scale: the same floor every other entity resolution uses.
const ENTITY_FUZZY_THRESHOLD: f64 = 90.0;
/// Why an archive merge stops when this journal's hidden body days can't be
/// read.
#[cfg(test)]
const TARGET_HIDDEN_DAYS_UNREADABLE: &str =
    "this journal can't read which days of body data you hid, so this archive can't be imported";
/// Why an archive merge stops when the archive's hidden body days can't be
/// read.
#[cfg(test)]
const ARCHIVE_HIDDEN_DAYS_UNREADABLE: &str =
    "this archive's hidden days of body data can't be read, so this archive can't be imported";
#[cfg(test)]
const LEGACY_TRANSFER_ARCHIVE: &str = "a .tgz or .tar.gz archive isn't supported. if it's an old transfer archive, export that day again as a .zip from the journal it came from and merge that, or merge this file into a new, empty journal on an earlier 2.x release, export that journal as a .zip, and merge that .zip into your journal";

const GIB: u64 = 1024 * 1024 * 1024;
const DEFAULT_ARCHIVE_CAP: u64 = 50 * GIB;
const DEFAULT_EXPANDED_CAP: u64 = 100 * GIB;
const DEFAULT_SPACE_RESERVE: u64 = GIB;

/// Returns bytes available to the current account on the volume containing `path`,
/// as the system reports it. `path` must exist: this asks that path's volume and
/// never falls back to a parent.
pub fn available_bytes(path: &Path) -> Result<u64, String> {
    available_bytes_detail(path).map_err(|detail| detail.to_string())
}

#[cfg(unix)]
fn available_bytes_detail(path: &Path) -> Result<u64, MessageDetail> {
    let stat =
        nix::sys::statvfs::statvfs(path).map_err(|error| MessageDetail::from(error.to_string()))?;
    // Cast explicitly: `statvfs`'s field widths differ by platform (u64 on Linux,
    // u32 on Darwin), so multiplying them unconverted only compiles on Linux.
    (stat.blocks_available() as u64)
        .checked_mul(stat.fragment_size() as u64)
        .ok_or_else(|| MessageDetail::message("journal.cli.journal.archive.space.overflow", []))
}

#[cfg(windows)]
fn available_bytes_detail(path: &Path) -> Result<u64, MessageDetail> {
    solstone_core_journal_io::windows_available_disk_bytes(path)
        .map_err(|error| MessageDetail::from(error.to_string()))
}

#[cfg(not(any(unix, windows)))]
fn available_bytes_detail(_path: &Path) -> Result<u64, MessageDetail> {
    Err(MessageDetail::message(
        "journal.cli.journal.archive.space.platform",
        [],
    ))
}

/// A request sink for the one full reindex requested after a completed merge.
pub trait FullReindexRequester {
    /// Returns whether the request was accepted. An error is retained as rejection detail.
    fn request_full_reindex(&self) -> Result<bool, String>;
}

/// Options for one archive merge transaction.
#[derive(Debug, Clone)]
pub struct ArchiveMergeOptions {
    /// Directory that receives transient extraction, staging, and decision-log artifacts.
    pub working_root: PathBuf,
    /// Upper bound for the compressed archive file.
    pub max_archive_bytes: u64,
    /// Upper bound for all extracted file payloads.
    pub max_uncompressed_bytes: u64,
    /// Bytes that must remain free after the planned extraction.
    pub free_space_reserve_bytes: u64,
    /// Bounded advisory lock acquisition options.
    pub lock_options: LockOptions,
}

impl Default for ArchiveMergeOptions {
    fn default() -> Self {
        Self {
            working_root: std::env::temp_dir().join("solstone-archive-merge"),
            max_archive_bytes: DEFAULT_ARCHIVE_CAP,
            max_uncompressed_bytes: DEFAULT_EXPANDED_CAP,
            free_space_reserve_bytes: DEFAULT_SPACE_RESERVE,
            lock_options: LockOptions::default(),
        }
    }
}

/// Aggregate copy/merge results, matching the Python merge-summary counters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeSummary {
    pub segments_copied: usize,
    pub segments_skipped: usize,
    pub segments_errored: usize,
    pub entities_created: usize,
    pub entities_merged: usize,
    pub entities_skipped: usize,
    pub entities_staged: usize,
    pub facets_created: usize,
    pub facets_merged: usize,
    /// Facet links to an entity deleted or merged in this journal that the
    /// import left out, with their notes.
    #[serde(default)]
    pub entity_links_skipped: usize,
    pub imports_copied: usize,
    pub imports_skipped: usize,
    pub errors: Vec<String>,
    /// Body sources whose windows came in placed on another time zone than the
    /// one this journal holds for them, so their times may read wrong.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body_zones_differ: Vec<BodyZoneDiffers>,
    /// Days of body data the archive's owner hid that weren't hidden here,
    /// and now are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub body_days_hidden: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub places_changed: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub places_hidden: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub names_hidden: usize,
}

impl MergeSummary {
    /// Whether an import, or a facet's link, in the archive wasn't brought in.
    /// Settings and the like never are, and don't count.
    pub fn left_something_out(&self) -> bool {
        self.imports_skipped > 0 || self.entity_links_skipped > 0
    }
}

fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// One body source merged from an archive whose fixed zone differs from this
/// journal's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyZoneDiffers {
    /// The source's name, in words.
    pub source: String,
    /// How many hours of its windows came in.
    pub hours: u64,
}

/// What happened to a source segment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentDisposition {
    pub day: String,
    pub stream: String,
    pub key: String,
    pub disposition: SegmentDispositionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SegmentDispositionKind {
    Copied,
    IdenticalExisting,
    /// The segment's own key held different content, so it was copied to the
    /// first free key ingest would choose for it.
    CopiedToNewKey {
        landed_segment: String,
    },
    /// Its own key and every key ingest would try held different content.
    DifferingContentCollision,
    /// The owner's removal of the segment at this key is part-way through, so
    /// the archive's copy is not placed there now. A key the owner already
    /// removed is not this: the archive's copy is new data and comes back.
    DeletedByOwner,
}

/// Whether an archive entity's principal claim was retained, cleared, or separately reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrincipalAdoption {
    NotClaimed,
    PreservedExistingTargetPrincipal,
    RefusedOnNameMatch,
    ClearedOnCreate,
    ConflictReportedSeparately,
}

/// Result for one source entity. Staged records are readable below `staging_path`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityDisposition {
    pub source_id: String,
    /// The owner-visible label; the source id when the source name is missing or empty.
    pub source_name: String,
    pub target_id: Option<String>,
    pub disposition: EntityDispositionKind,
    pub fields_changed: Vec<String>,
    pub principal_adoption: PrincipalAdoption,
    pub staging_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityDispositionKind {
    Created,
    Merged,
    Skipped,
    StagedAmbiguous,
    StagedIdCollision,
    /// Deleted in this journal: held, not created, so an import never brings
    /// back an entity the owner deleted.
    StagedDeletedHere,
}

impl EntityDispositionKind {
    pub fn is_set_aside(self) -> bool {
        matches!(
            self,
            Self::StagedAmbiguous | Self::StagedIdCollision | Self::StagedDeletedHere
        )
    }
}

fn owner_visible_entity_name(name: &str, source_id: &str) -> String {
    if name.is_empty() {
        source_id.to_owned()
    } else {
        name.to_owned()
    }
}

/// Informational collision only; it never changes merge control flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrincipalCollision {
    pub target_entity_id: String,
    pub source_entity_id: String,
    /// The names the owner is shown; each falls back to its entity id.
    pub target_name: String,
    pub source_name: String,
    /// The claiming entity was staged rather than merged or created, so it is
    /// not in this journal yet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub staged: bool,
}

/// A staged entity that claims to be the source journal's owner gets the same
/// owner-identity warning as a merged or created one, marked as staged.
fn note_staged_principal_claim(
    state: &mut MergeState,
    source_claims_principal: bool,
    target_principal: Option<&Value>,
    source_id: &str,
    source_name: &str,
) -> PrincipalAdoption {
    if !source_claims_principal || target_principal.is_none() {
        return PrincipalAdoption::NotClaimed;
    }
    if state.principal_collision.is_none() {
        state.principal_collision = Some(PrincipalCollision {
            staged: true,
            ..principal_collision(target_principal, source_id, source_name)
        });
    }
    PrincipalAdoption::ConflictReportedSeparately
}

fn principal_collision(
    target_principal: Option<&Value>,
    source_id: &str,
    source_name: &str,
) -> PrincipalCollision {
    let field = |key| {
        target_principal
            .and_then(|value| value.get(key))
            .and_then(Value::as_str)
            .unwrap_or_default()
    };
    let target_entity_id = field("id").to_owned();
    let target_name = Some(field("name"))
        .filter(|name| !name.is_empty())
        .unwrap_or(&target_entity_id)
        .to_owned();
    PrincipalCollision {
        staged: false,
        target_name,
        target_entity_id,
        source_entity_id: source_id.to_owned(),
        source_name: if source_name.is_empty() {
            source_id.to_owned()
        } else {
            source_name.to_owned()
        },
    }
}

/// Signal consumed by the future dispatcher dedupe/retry layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryDisposition {
    IdempotentNoop,
    Applied,
    Incomplete,
}

/// Outcome of the explicitly injected reindex request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReindexStatus {
    Accepted,
    NotAccepted { detail: String },
    NotRequested,
}

/// Complete library result; no CLI or process-global state is involved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchiveMergeResult {
    pub entries_written: usize,
    pub entities_seeded: usize,
    pub owner_entity_after: Option<Value>,
    pub principal_collision: Option<PrincipalCollision>,
    pub errors: Vec<String>,
    pub merge_summary: MergeSummary,
    pub entity_dispositions: Vec<EntityDisposition>,
    pub segment_dispositions: Vec<SegmentDisposition>,
    pub retry_disposition: RetryDisposition,
    pub reindex_status: ReindexStatus,
    pub decision_log_path: PathBuf,
    pub staging_path: PathBuf,
}

/// Read-only listing of what a journal archive would copy. Never writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchivePlan {
    pub days: Vec<String>,
    pub entity_count: u64,
    pub facet_count: u64,
    pub warning_count: u64,
    pub warnings: Vec<String>,
    pub payload_files: usize,
    pub summary: String,
}

impl From<ArchivePlan> for ImportPreview {
    fn from(plan: ArchivePlan) -> Self {
        Self {
            date_range: match (plan.days.first(), plan.days.last()) {
                (Some(first), Some(last)) => (first.clone(), last.clone()),
                _ => (String::new(), String::new()),
            },
            item_count: plan.days.len() as u64,
            entity_count: plan.entity_count,
            summary: plan.summary,
        }
    }
}

/// Plan a journal-archive merge from its archive metadata. Creates nothing.
pub fn plan_journal_archive(archive_path: &Path) -> Result<ArchivePlan, ImportSourcesError> {
    require_zip_archive(archive_path)?;
    plan_zip_archive(archive_path).map(|(plan, _)| plan)
}

/// Recognize a journal export by its manifest or a journal record under its archive root.
pub(crate) fn claims_journal_archive(path: &Path) -> bool {
    require_zip_archive(path).is_ok() && plan_zip_archive(path).is_ok_and(|(_, claims)| claims)
}

fn plan_zip_archive(archive_path: &Path) -> Result<(ArchivePlan, bool), ImportSourcesError> {
    let file = File::open(archive_path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => ImportSourcesError::ArchiveNotFound {
            path: archive_path.to_path_buf(),
        },
        _ => ImportSourcesError::ArchiveInvalid {
            path: archive_path.to_path_buf(),
            detail: archive_detail(&error),
        },
    })?;
    let archive = ZipArchive::new(file).map_err(|error| ImportSourcesError::ArchiveInvalid {
        path: archive_path.to_path_buf(),
        detail: archive_detail(&error),
    })?;
    let (mut archive, proved_names) = crate::zip_names::prove_open_zip(archive)
        .map_err(|failure| crate::zip_names::archive_invalid(archive_path, failure))?;
    let mut names = Vec::with_capacity(archive.len());
    let mut directories = Vec::with_capacity(archive.len());
    let mut root_candidates = BTreeSet::new();
    for (index, proved_name) in proved_names.iter().enumerate() {
        let entry =
            archive
                .by_index(index)
                .map_err(|error| ImportSourcesError::ArchiveInvalid {
                    path: archive_path.to_path_buf(),
                    detail: archive_detail(&error),
                })?;
        let name = proved_name.replace('\\', "/");
        let is_dir = entry.is_dir() || name.ends_with('/');
        if let Some(first) = member_components(&name).first().copied()
            && first != "__MACOSX"
            && first != ".DS_Store"
        {
            root_candidates.insert(std::ffi::OsString::from(first));
        }
        directories.push(is_dir);
        names.push(name);
    }
    let root = archive_root(&root_candidates)?;
    let mut days = BTreeSet::new();
    let mut entity_ids = BTreeSet::new();
    let mut facet_ids = BTreeSet::new();
    let mut prune_warnings = BTreeSet::new();
    let mut has_macosx = false;
    let mut has_ds_store = false;
    let mut payload_files = 0_usize;
    let mut recognized = false;
    for (index, (name, is_dir)) in names.iter().zip(directories).enumerate() {
        let relative = strip_archive_root(name, &root);
        let components = member_components(relative);
        if components.contains(&".DS_Store")
            || Path::new(relative)
                .file_name()
                .is_some_and(|file_name| file_name == ".DS_Store")
        {
            has_ds_store = true;
        }
        if components.first().copied() == Some("__MACOSX") {
            has_macosx = true;
        }
        let Some(first) = components.first().copied() else {
            continue;
        };
        if !is_dir && !recognized {
            recognized = match components.as_slice() {
                ["_export.json"] => archive.by_index(index).ok().is_some_and(|member| {
                    if member.size() > 64 * 1024 {
                        return false;
                    }
                    let parsed: Result<Value, _> = serde_json::from_reader(member.take(64 * 1024));
                    parsed.is_ok_and(|manifest| {
                        manifest["solstone_version"].is_string()
                            && manifest["exported_at"].is_string()
                    })
                }),
                ["chronicle", day, _, ..] => is_day_key(day),
                [
                    "imports",
                    id,
                    "import.json" | "imported.json" | "manifest.json",
                ] => solstone_core_import::validate_timestamp(id).is_ok(),
                _ => false,
            };
        }
        if AUTHORED_TOP_LEVEL_PRUNES.contains(&first) {
            prune_warnings.insert(first.to_owned());
        }
        if first == "chronicle" && components.get(1).copied().is_some_and(is_day_key) {
            days.insert(components[1].to_owned());
        }
        if first == "entities" && components.len() == 3 && components[2] == "entity.json" && !is_dir
        {
            recognized = true;
            entity_ids.insert(components[1].to_owned());
        }
        if first == "facets" && components.len() == 3 && components[2] == "facet.json" && !is_dir {
            recognized = true;
            facet_ids.insert(components[1].to_owned());
        }
        if !is_dir && JOURNAL_FAMILY_ROOTS.contains(&first) {
            payload_files += 1;
        }
    }
    let mut warnings = prune_warnings.into_iter().collect::<Vec<_>>();
    if has_macosx {
        warnings.push("__MACOSX".to_owned());
    }
    if has_ds_store {
        warnings.push(".DS_Store".to_owned());
    }
    let entity_count = entity_ids.len() as u64;
    let facet_count = facet_ids.len() as u64;
    let warning_count = warnings.len() as u64;
    let days = days.into_iter().collect::<Vec<_>>();
    let day_count = days.len() as u64;
    let locale = solstone_core_cli_copy::cli_locale();
    let day_label =
        crate::save::cardinal_count(locale, "journal.cli.importer.count.day", day_count);
    let entity_label =
        crate::save::cardinal_count(locale, "journal.cli.importer.count.entity", entity_count);
    let facet_label =
        crate::save::cardinal_count(locale, "journal.cli.importer.count.facet", facet_count);
    let warning_label =
        crate::save::cardinal_count(locale, "journal.cli.importer.count.warning", warning_count);
    let summary = solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.importer.summary.archive",
        [
            ("days", &day_label),
            ("entities", &entity_label),
            ("facets", &facet_label),
            ("warnings", &warning_label),
        ],
    );
    Ok((
        ArchivePlan {
            days,
            entity_count,
            facet_count,
            warning_count,
            warnings,
            payload_files,
            summary,
        },
        recognized,
    ))
}

/// Journal archives are zip files, recognized by magic rather than extension.
/// A gzip stream is the retired transfer archive format and is refused with
/// its own wording so an owner holding one knows what to do instead.
fn require_zip_archive(path: &Path) -> Result<(), ImportSourcesError> {
    let mut file = File::open(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => ImportSourcesError::ArchiveNotFound {
            path: path.to_path_buf(),
        },
        _ => ImportSourcesError::ArchiveInvalid {
            path: path.to_path_buf(),
            detail: archive_detail(&error),
        },
    })?;
    let mut magic = [0_u8; 4];
    let read = file
        .read(&mut magic)
        .map_err(|error| ImportSourcesError::ArchiveInvalid {
            path: path.to_path_buf(),
            detail: archive_detail(&error),
        })?;
    if read >= 2 && magic[..2] == GZIP_MAGIC {
        return Err(ImportSourcesError::ArchiveInvalid {
            path: path.to_path_buf(),
            detail: MessageDetail::message("journal.cli.journal.archive.import.legacy", []),
        });
    }
    if read >= 4 && (magic == ZIP_LOCAL || magic == ZIP_EOCD || magic == ZIP_SPAN) {
        return Ok(());
    }
    Err(ImportSourcesError::ArchiveInvalid {
        path: path.to_path_buf(),
        detail: MessageDetail::message("journal.cli.journal.archive.import.magic", []),
    })
}

fn member_components(name: &str) -> Vec<&str> {
    name.trim_end_matches('/')
        .split('/')
        .filter(|part| !part.is_empty())
        .collect()
}

fn strip_archive_root<'a>(name: &'a str, root: &Path) -> &'a str {
    let Some(root) = root.to_str().filter(|value| !value.is_empty()) else {
        return name;
    };
    match name.strip_prefix(root) {
        Some(rest) if rest.is_empty() => rest,
        Some(rest) => rest.strip_prefix('/').unwrap_or(name),
        None => name,
    }
}

/// Validate an archive before admission without acquiring locks or creating directories.
pub fn validate_archive_preflight(
    archive_path: &Path,
    options: &ArchiveMergeOptions,
) -> Result<(), ImportSourcesError> {
    require_zip_archive(archive_path)?;
    validate_archive(archive_path, options)?;
    Ok(())
}

/// The journal's own working root for archive merges: extractions and run records.
pub fn archive_merge_working_root(journal_root: &Path) -> PathBuf {
    journal_root.join("imports").join("archive-merge-work")
}

/// Where a run keeps its copy of each path it is about to publish. It goes when
/// the run ends, so a run that still has one was stopped.
const STAGED_PUBLISH: &str = "staged-publish";

/// A run's record of what it did, kept after it ends. A later merge marks days,
/// and a sweep removes a folder, on what its rows say.
const DECISION_LOG: &str = "decision-log.jsonl";

/// The state of the row a run writes just before it fills a folder beside the
/// place it will land. Its detail holds the `destination`, the folder's name as
/// `staging_name`, and for a segment the `marker_generation` its day was at,
/// null when the marker couldn't be read.
const PLACING: &str = "placing";

fn archive_merge_lock_path(journal_root: &Path) -> PathBuf {
    journal_root.join("health/locks/archive-merge")
}

/// The merge lock, if no merge is running on this journal. Held, it keeps one
/// from starting.
#[must_use]
pub fn hold_lock_if_no_merge_running(journal_root: &Path) -> Option<FileLock> {
    let no_wait = LockOptions {
        timeout: Duration::ZERO,
        ..LockOptions::default()
    };
    hold_lock(archive_merge_lock_path(journal_root), no_wait).ok()
}

/// What [`clear_merge_leftovers`] did.
#[derive(Debug, Default)]
pub struct MergeLeftovers {
    pub removed: usize,
    /// What it couldn't remove, and why.
    pub kept: Vec<(PathBuf, io::Error)>,
}

/// Remove the copies of recordings that stopped merges left in the journal's
/// merge working root and beside where they were landing. A merge holds the
/// merge lock for its whole life and the system releases it when the holder
/// dies, so a lock taken here proves no copy is in use; a busy lock removes
/// nothing.
pub fn sweep_merge_leftovers(journal_root: &Path) -> MergeLeftovers {
    let working_root = archive_merge_working_root(journal_root);
    if !working_root.is_dir() {
        return MergeLeftovers::default();
    }
    match hold_lock_if_no_merge_running(journal_root) {
        Some(_lock) => clear_merge_leftovers(journal_root, &working_root),
        None => MergeLeftovers::default(),
    }
}

/// Remove every extraction, every run's staged copy of what it published, and
/// the copy a stopped run was part-way through placing. The caller holds the
/// merge lock. A run's records stay: what it set aside, its decision log, what
/// it had replaced and hadn't put back, and the folder's own name, which an
/// erase uses to find the staged copy in older backups.
fn clear_merge_leftovers(journal_root: &Path, working_root: &Path) -> MergeLeftovers {
    let mut cleared = MergeLeftovers::default();
    for path in folders(working_root, &mut cleared.kept) {
        if path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("extract-"))
        {
            cleared.clear(path);
        }
    }
    for run in folders(&working_root.join("runs"), &mut cleared.kept) {
        let staged = run.join(STAGED_PUBLISH);
        if fs::symlink_metadata(&staged).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        {
            continue;
        }
        let again = match part_placed_copy(journal_root, &run) {
            Ok(None) => false,
            Ok(Some(path)) => !cleared.clear(path),
            Err(unread) => {
                cleared.kept.push(unread);
                true
            }
        };
        if cleared.clear(staged.clone()) && again {
            // Empty, it still says the run was stopped, so the next sweep tries
            // the part-placed copy again.
            let _ = fs::create_dir(&staged);
        }
    }
    cleared
}

impl MergeLeftovers {
    /// Remove one leftover folder. Whether it's gone.
    fn clear(&mut self, path: PathBuf) -> bool {
        match fs::remove_dir_all(&path) {
            Ok(()) => self.removed += 1,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                self.kept.push((path, error));
                return false;
            }
        }
        true
    }
}

/// The hidden folder a stopped run was filling, if it's still there. Only the
/// run's own log says the folder is the run's: other writers make folders with
/// names like it, and one that landed was renamed. An error comes with the path
/// that couldn't be read.
fn part_placed_copy(
    journal_root: &Path,
    run: &Path,
) -> Result<Option<PathBuf>, (PathBuf, io::Error)> {
    let mut last = None;
    read_decisions(run, |row| {
        if row["state"] == PLACING {
            last = Some(row["detail"].clone());
        }
    })
    .map_err(|error| (run.join(DECISION_LOG), error))?;
    let Some(placing) = last else {
        return Ok(None);
    };
    let (Some((parent, _)), Some(name)) = (
        placing["destination"]
            .as_str()
            .and_then(|destination| destination.rsplit_once('/')),
        placing["staging_name"].as_str(),
    ) else {
        return Ok(None);
    };
    let single = Path::new(name).file_name() == Some(OsStr::new(name));
    if !single || !is_publication_candidate_name(OsStr::new(name)) {
        return Ok(None);
    }
    let parent = match contained_path(journal_root, parent) {
        Ok(parent) => parent,
        Err(PathError::Io { path, source }) if source.kind() != io::ErrorKind::NotFound => {
            return Err((path, source));
        }
        Err(_) => return Ok(None),
    };
    let path = parent.join(name);
    match fs::symlink_metadata(&path) {
        Ok(metadata) => Ok(metadata.is_dir().then_some(path)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err((path, error)),
    }
}

/// Give `each` every row of a run's decision log. A run that wrote none has
/// none, and a last line a stopped run cut short is passed over.
fn read_decisions(run: &Path, mut each: impl FnMut(&Value)) -> io::Result<()> {
    let log = match File::open(run.join(DECISION_LOG)) {
        Ok(log) => log,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for line in BufReader::new(log).split(b'\n') {
        if let Ok(row) = serde_json::from_slice::<Value>(&line?) {
            each(&row);
        }
    }
    Ok(())
}

/// The folders directly in `parent`. One that isn't there holds none.
fn folders(parent: &Path, unread: &mut Vec<(PathBuf, io::Error)>) -> Vec<PathBuf> {
    let entries = match fs::read_dir(parent) {
        Ok(entries) => entries,
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                unread.push((parent.to_path_buf(), error));
            }
            return Vec::new();
        }
    };
    let mut found = Vec::new();
    for entry in entries {
        match entry.and_then(|entry| Ok((entry.file_type()?.is_dir(), entry.path()))) {
            Ok((true, path)) => found.push(path),
            Ok((false, _)) => {}
            Err(error) => unread.push((parent.to_path_buf(), error)),
        }
    }
    found
}

/// Plan eligible recordings against this destination using the merge's own
/// collision/deletion rules. Extraction and decision logs stay in disposable scratch.
pub fn preview_size(
    archive: &Path,
    target: &Path,
) -> Result<solstone_core_import::size::ImportSize, ImportSourcesError> {
    require_zip_archive(archive)?;
    let scratch = tempfile::tempdir().map_err(|error| ImportSourcesError::StagingWrite {
        path: std::env::temp_dir(),
        detail: archive_detail(&error),
    })?;
    let options = ArchiveMergeOptions {
        working_root: scratch.path().to_path_buf(),
        ..Default::default()
    };
    let validated = validate_archive(archive, &options)?;
    let source = extract_archive(
        archive,
        &validated,
        &scratch.path().join("extract"),
        &options,
    )?;
    let mut state = MergeState::new(
        scratch.path().join("decisions.jsonl"),
        scratch.path().join("entities"),
        scratch.path().join("publish"),
        scratch.path().join("undo"),
    );
    stage_segments(&source, target, &mut state)?;
    let mut size = solstone_core_import::size::ImportSize {
        skipped: state.summary.segments_skipped,
        ..Default::default()
    };
    let mut other_files = 0;
    for name in ["entities", "facets", "imports"] {
        let directory = source.join(name);
        if directory.is_dir() {
            other_files += sorted_files_recursive(&directory)?.len();
        }
    }
    if other_files > 0 {
        size.other_units = Some(("other archive files".to_owned(), other_files));
    }
    for relative in state.chronicle_units.keys() {
        let parts = relative.split('/').collect::<Vec<_>>();
        let (day, stream, segment) = match parts.as_slice() {
            ["chronicle", day, stream, segment] => (*day, *stream, *segment),
            ["chronicle", day, segment] => {
                (*day, solstone_core_journal_io::DEFAULT_STREAM, *segment)
            }
            _ => {
                return Err(ImportSourcesError::SegmentMerge {
                    path: target.join(relative),
                    detail: MessageDetail::message(
                        "journal.cli.journal.archive.import.coordinate",
                        [],
                    ),
                });
            }
        };
        size.recordings
            .insert(solstone_core_import::size::Recording {
                day: day.to_owned(),
                stream: stream.to_owned(),
                segment: segment.to_owned(),
            });
    }
    Ok(size)
}

/// Validate, extract, and merge an archive while holding the target merge lock.
pub fn merge_journal_archive(
    archive_path: &Path,
    target_journal_root: &Path,
    options: &ArchiveMergeOptions,
    reindexer: Option<&dyn FullReindexRequester>,
) -> Result<ArchiveMergeResult, ImportSourcesError> {
    require_zip_archive(archive_path)?;
    let validated = validate_archive(archive_path, options)?;
    let protected = archive_merge_lock_path(target_journal_root);
    let owner_path = protected
        .parent()
        .expect("lock has parent")
        .join("archive-merge.owner.json");
    let sidecar_path = protected.with_file_name("archive-merge.lock");
    let _lock = hold_lock(&protected, options.lock_options).map_err(|error| match error {
        LockError::Timeout(_) => ImportSourcesError::LockBusy {
            protected_path: protected.clone(),
            sidecar_path: Box::new(sidecar_path),
            owner_metadata_path: Box::new(owner_path.clone()),
            owner: read_owner_metadata(&owner_path),
            remedy: MessageDetail::message(
                "journal.cli.journal.archive.import.owner",
                [("path", &(owner_path.display()))],
            ),
        },
        LockError::Io { .. } => ImportSourcesError::LockFailed {
            path: protected.clone(),
            detail: archive_detail(&error),
        },
    })?;
    write_owner_metadata(&owner_path)?;
    // What a killed merge left. The hourly sweep reports what can't be removed.
    clear_merge_leftovers(target_journal_root, &options.working_root);
    // A merged journal may hold old Strava records again, and they must stay
    // hidden from the moment they land.
    if let Err(detail) = crate::strava::reopen_strava_conversion(target_journal_root) {
        let _ = fs::remove_file(&owner_path);
        return Err(ImportSourcesError::ImportMerge {
            path: target_journal_root.join("imports"),
            detail: detail.into(),
        });
    }

    let token = run_token();
    let extraction_dir = options.working_root.join(format!("extract-{token}"));
    let artifact_dir = options.working_root.join("runs").join(token);
    let extraction = match extract_archive(archive_path, &validated, &extraction_dir, options) {
        Ok(extraction) => extraction,
        Err(error) => {
            let _ = fs::remove_file(&owner_path);
            return Err(error);
        }
    };
    let outcome = merge_extracted(&extraction, target_journal_root, &artifact_dir, reindexer);
    // Published or undone, the run has no more use for its own copy.
    let _ = fs::remove_dir_all(artifact_dir.join(STAGED_PUBLISH));
    #[cfg(test)]
    let extraction_cleanup = if EXTRACTION_CLEANUP_FAIL.with(|cell| cell.get()) {
        Err(io::Error::other(
            "injected post-merge extraction cleanup failure",
        ))
    } else {
        fs::remove_dir_all(&extraction_dir).and_then(|()| {
            if extraction_dir.exists() {
                Err(io::Error::other(MessageDetail::message(
                    "journal.cli.journal.archive.import.directory.remains",
                    [],
                )))
            } else {
                Ok(())
            }
        })
    };
    #[cfg(not(test))]
    let extraction_cleanup = fs::remove_dir_all(&extraction_dir).and_then(|()| {
        if extraction_dir.exists() {
            Err(io::Error::other(MessageDetail::message(
                "journal.cli.journal.archive.import.directory.remains",
                [],
            )))
        } else {
            Ok(())
        }
    });
    let _ = fs::remove_file(&owner_path);
    match (outcome, extraction_cleanup) {
        (Ok(result), Ok(())) => Ok(result),
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(ImportSourcesError::ExtractionCleanupFailed {
            extraction_dir,
            detail: archive_detail(&error),
            mutation: MergeMutationState::MayHaveMutated,
        }),
    }
}

#[derive(Debug)]
struct ValidatedArchive {
    root: PathBuf,
    expanded_size: u64,
}

fn validate_archive(
    path: &Path,
    options: &ArchiveMergeOptions,
) -> Result<ValidatedArchive, ImportSourcesError> {
    let metadata = fs::metadata(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => ImportSourcesError::ArchiveNotFound {
            path: path.to_path_buf(),
        },
        _ => ImportSourcesError::ArchiveInvalid {
            path: path.to_path_buf(),
            detail: archive_detail(&error),
        },
    })?;
    if metadata.len() > options.max_archive_bytes {
        return Err(ImportSourcesError::ArchiveTooLarge {
            path: path.to_path_buf(),
            bytes: metadata.len(),
            maximum: options.max_archive_bytes,
        });
    }
    validate_zip_archive(path, options)
}

fn validate_zip_archive(
    path: &Path,
    options: &ArchiveMergeOptions,
) -> Result<ValidatedArchive, ImportSourcesError> {
    let file = File::open(path).map_err(|error| ImportSourcesError::ArchiveInvalid {
        path: path.to_path_buf(),
        detail: archive_detail(&error),
    })?;
    let archive = ZipArchive::new(file).map_err(|error| ImportSourcesError::ArchiveInvalid {
        path: path.to_path_buf(),
        detail: archive_detail(&error),
    })?;
    let (mut archive, proved_names) = crate::zip_names::prove_open_zip(archive)
        .map_err(|failure| crate::zip_names::archive_invalid(path, failure))?;
    let mut root_candidates = BTreeSet::new();
    let mut expanded_size = 0_u64;
    for (index, name) in proved_names.iter().enumerate() {
        if !solstone_core_import::work_continues() {
            return Err(ImportSourcesError::ArchiveInvalid {
                path: path.to_path_buf(),
                detail: MessageDetail::message("journal.cli.journal.archive.import.stopped", []),
            });
        }
        let entry =
            archive
                .by_index(index)
                .map_err(|error| ImportSourcesError::ArchiveInvalid {
                    path: path.to_path_buf(),
                    detail: archive_detail(&error),
                })?;
        validate_entry(
            name,
            entry.unix_mode(),
            entry.encrypted(),
            ArchiveSafetyPhase::Validation,
        )?;
        let normalized = Path::new(name.as_str());
        if let Some(Component::Normal(first)) = normalized.components().next()
            && first != "__MACOSX"
            && first != ".DS_Store"
        {
            root_candidates.insert(first.to_os_string());
        }
        if !entry.is_dir() {
            expanded_size = expanded_size.checked_add(entry.size()).ok_or(
                ImportSourcesError::ArchiveUncompressedTooLarge {
                    bytes: u64::MAX,
                    maximum: options.max_uncompressed_bytes,
                },
            )?;
        }
    }
    if expanded_size > options.max_uncompressed_bytes {
        return Err(ImportSourcesError::ArchiveUncompressedTooLarge {
            bytes: expanded_size,
            maximum: options.max_uncompressed_bytes,
        });
    }
    let root = archive_root(&root_candidates)?;
    Ok(ValidatedArchive {
        root,
        expanded_size,
    })
}

fn validate_entry(
    name: &str,
    unix_mode: Option<u32>,
    encrypted: bool,
    phase: ArchiveSafetyPhase,
) -> Result<(), ImportSourcesError> {
    if encrypted {
        return Err(ImportSourcesError::ArchiveEntryEncrypted {
            phase,
            entry: name.to_owned(),
        });
    }
    let path = Path::new(name);
    if name.starts_with('/')
        || name.starts_with('\\')
        || name.contains("\\")
        || path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(ImportSourcesError::ArchiveUnsafeEntry {
            phase,
            entry: name.to_owned(),
            reason: MessageDetail::message("journal.cli.journal.archive.import.traversal", []),
        });
    }
    if unix_mode.is_some_and(|mode| mode & 0o170000 == 0o120000) {
        return Err(ImportSourcesError::ArchiveUnsafeEntry {
            phase,
            entry: name.to_owned(),
            reason: MessageDetail::message("journal.cli.journal.archive.import.symlink", []),
        });
    }
    Ok(())
}

fn archive_root(candidates: &BTreeSet<std::ffi::OsString>) -> Result<PathBuf, ImportSourcesError> {
    let journal_names = ["chronicle", "entities", "facets", "imports", "_export.json"];
    if candidates
        .iter()
        .any(|name| journal_names.iter().any(|known| name == known))
    {
        return Ok(PathBuf::new());
    }
    if candidates.len() == 1 {
        return Ok(PathBuf::from(
            candidates.iter().next().expect("one candidate"),
        ));
    }
    Err(ImportSourcesError::ArchiveInvalid {
        path: PathBuf::new(),
        detail: MessageDetail::message("journal.cli.journal.archive.import.unambiguous", []),
    })
}

fn extract_archive(
    path: &Path,
    validated: &ValidatedArchive,
    run_dir: &Path,
    options: &ArchiveMergeOptions,
) -> Result<PathBuf, ImportSourcesError> {
    extract_zip_archive(
        path,
        &validated.root,
        validated.expanded_size,
        run_dir,
        options,
    )
}

fn extract_zip_archive(
    path: &Path,
    root: &Path,
    expanded_size: u64,
    run_dir: &Path,
    options: &ArchiveMergeOptions,
) -> Result<PathBuf, ImportSourcesError> {
    fs::create_dir_all(run_dir).map_err(|error| ImportSourcesError::ExtractionFailed {
        archive: path.to_path_buf(),
        extraction_dir: run_dir.to_path_buf(),
        detail: archive_detail(&error),
    })?;
    #[cfg(test)]
    if EXTRACT_CLEANUP_FAIL.with(|cell| cell.get()) {
        return cleanup_extraction(
            path,
            run_dir,
            ImportSourcesError::ExtractionFailed {
                archive: path.to_path_buf(),
                extraction_dir: run_dir.to_path_buf(),
                detail: "injected extract failure".to_owned().into(),
            },
        );
    }
    let required = expanded_size.saturating_add(options.free_space_reserve_bytes);
    let available =
        available_bytes_detail(run_dir).map_err(|detail| ImportSourcesError::ExtractionFailed {
            archive: path.to_path_buf(),
            extraction_dir: run_dir.to_path_buf(),
            detail,
        })?;
    if available < required {
        return cleanup_extraction(
            path,
            run_dir,
            ImportSourcesError::ArchiveInsufficientSpace {
                available,
                required,
                path: run_dir.to_path_buf(),
            },
        );
    }
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) => {
            return cleanup_extraction(
                path,
                run_dir,
                ImportSourcesError::ExtractionFailed {
                    archive: path.to_path_buf(),
                    extraction_dir: run_dir.to_path_buf(),
                    detail: archive_detail(&error),
                },
            );
        }
    };
    let archive = match ZipArchive::new(file) {
        Ok(archive) => archive,
        Err(error) => {
            return cleanup_extraction(
                path,
                run_dir,
                ImportSourcesError::ExtractionFailed {
                    archive: path.to_path_buf(),
                    extraction_dir: run_dir.to_path_buf(),
                    detail: archive_detail(&error),
                },
            );
        }
    };
    let (mut archive, proved_names) = match crate::zip_names::prove_open_zip(archive) {
        Ok(opened) => opened,
        Err(failure) => {
            return cleanup_extraction(
                path,
                run_dir,
                crate::zip_names::archive_invalid(path, failure),
            );
        }
    };
    let mut copied = 0_u64;
    for (index, name) in proved_names.iter().enumerate() {
        if !solstone_core_import::work_continues() {
            return cleanup_extraction(
                path,
                run_dir,
                ImportSourcesError::ExtractionFailed {
                    archive: path.to_path_buf(),
                    extraction_dir: run_dir.to_path_buf(),
                    detail: MessageDetail::message(
                        "journal.cli.journal.archive.import.stopped",
                        [],
                    ),
                },
            );
        }
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(error) => {
                return cleanup_extraction(
                    path,
                    run_dir,
                    ImportSourcesError::ExtractionFailed {
                        archive: path.to_path_buf(),
                        extraction_dir: run_dir.to_path_buf(),
                        detail: archive_detail(&error),
                    },
                );
            }
        };
        // With stable archive bytes this duplicates validation; it detects entries that change
        // between validation's read and this extraction read.
        if let Err(error) = validate_entry(
            name,
            entry.unix_mode(),
            entry.encrypted(),
            ArchiveSafetyPhase::Extraction,
        ) {
            return cleanup_extraction(path, run_dir, error);
        }
        let output = run_dir.join(name);
        if entry.is_dir() {
            if let Err(error) = fs::create_dir_all(&output) {
                return cleanup_extraction(
                    path,
                    run_dir,
                    ImportSourcesError::ExtractionFailed {
                        archive: path.to_path_buf(),
                        extraction_dir: run_dir.to_path_buf(),
                        detail: archive_detail(&error),
                    },
                );
            };
            continue;
        }
        if let Some(parent) = output.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            return cleanup_extraction(
                path,
                run_dir,
                ImportSourcesError::ExtractionFailed {
                    archive: path.to_path_buf(),
                    extraction_dir: run_dir.to_path_buf(),
                    detail: archive_detail(&error),
                },
            );
        }
        let mut output_file = match File::create(&output) {
            Ok(file) => file,
            Err(error) => {
                return cleanup_extraction(
                    path,
                    run_dir,
                    ImportSourcesError::ExtractionFailed {
                        archive: path.to_path_buf(),
                        extraction_dir: run_dir.to_path_buf(),
                        detail: archive_detail(&error),
                    },
                );
            }
        };
        let mut buffer = [0_u8; 32 * 1024];
        loop {
            let read = match entry.read(&mut buffer) {
                Ok(read) => read,
                Err(error) => {
                    return cleanup_extraction(
                        path,
                        run_dir,
                        ImportSourcesError::ExtractionFailed {
                            archive: path.to_path_buf(),
                            extraction_dir: run_dir.to_path_buf(),
                            detail: archive_detail(&error),
                        },
                    );
                }
            };
            if read == 0 {
                break;
            }
            copied = copied.saturating_add(read as u64);
            if copied > options.max_uncompressed_bytes {
                return cleanup_extraction(
                    path,
                    run_dir,
                    ImportSourcesError::ArchiveUncompressedTooLarge {
                        bytes: copied,
                        maximum: options.max_uncompressed_bytes,
                    },
                );
            }
            if let Err(error) = std::io::Write::write_all(&mut output_file, &buffer[..read]) {
                return cleanup_extraction(
                    path,
                    run_dir,
                    ImportSourcesError::ExtractionFailed {
                        archive: path.to_path_buf(),
                        extraction_dir: run_dir.to_path_buf(),
                        detail: archive_detail(&error),
                    },
                );
            }
        }
    }
    Ok(run_dir.join(root))
}

fn cleanup_extraction(
    path: &Path,
    run_dir: &Path,
    original: ImportSourcesError,
) -> Result<PathBuf, ImportSourcesError> {
    #[cfg(test)]
    if EXTRACT_CLEANUP_FAIL.with(|cell| cell.get()) {
        return Err(ImportSourcesError::ExtractionCleanupFailed {
            extraction_dir: run_dir.to_path_buf(),
            detail: format!(
                "injected extraction cleanup failure while handling {}",
                path.display()
            )
            .into(),
            mutation: MergeMutationState::NotMutated,
        });
    }
    match fs::remove_dir_all(run_dir).and_then(|()| {
        if run_dir.exists() {
            Err(io::Error::other(MessageDetail::message(
                "journal.cli.journal.archive.import.directory.remains",
                [],
            )))
        } else {
            Ok(())
        }
    }) {
        Ok(()) => Err(original),
        Err(error) => Err(ImportSourcesError::ExtractionCleanupFailed {
            extraction_dir: run_dir.to_path_buf(),
            detail: archive_detail(&error).context_with(
                "journal.cli.journal.archive.import.handling",
                [("path", &path.display())],
            ),
            mutation: MergeMutationState::NotMutated,
        }),
    }
}

fn write_owner_metadata(path: &Path) -> Result<(), ImportSourcesError> {
    let value = json!({"run_token": run_token(), "started_at": solstone_core_time::utc_rfc3339(Timestamp::now())});
    fs::write(
        path,
        serde_json::to_vec(&value).expect("JSON value serializes"),
    )
    .map_err(|error| ImportSourcesError::LockFailed {
        path: path.to_path_buf(),
        detail: archive_detail(&error),
    })
}

fn read_owner_metadata(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Value>(&text)
        .ok()
        .map(|value| value.to_string())
}

fn run_token() -> String {
    let mut bytes = [0_u8; 12];
    if getrandom::fill(&mut bytes).is_ok() {
        return bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string()
}

fn merge_extracted(
    source: &Path,
    target: &Path,
    run_dir: &Path,
    reindexer: Option<&dyn FullReindexRequester>,
) -> Result<ArchiveMergeResult, ImportSourcesError> {
    let decision_log_path = run_dir.join(DECISION_LOG);
    let staging_path = run_dir.join("staged-entities");
    let staged_publish = run_dir.join(STAGED_PUBLISH);
    let publish_undo = run_dir.join("publish-undo");
    let mut state = MergeState::new(
        decision_log_path.clone(),
        staging_path.clone(),
        staged_publish,
        publish_undo,
    );
    fs::create_dir_all(&state.staged_publish).map_err(|error| {
        ImportSourcesError::StagingWrite {
            path: state.staged_publish.clone(),
            detail: archive_detail(&error),
        }
    })?;
    log_skipped_extras(source, &mut state)?;
    stage_and_publish(source, target, &mut state)?;
    let reindex_status = match reindexer {
        None => ReindexStatus::NotRequested,
        Some(reindexer) => match reindexer.request_full_reindex() {
            Ok(true) => ReindexStatus::Accepted,
            Ok(false) => ReindexStatus::NotAccepted {
                detail: "request was not accepted".to_owned(),
            },
            Err(detail) => ReindexStatus::NotAccepted { detail },
        },
    };
    let retry_disposition = if matches!(reindex_status, ReindexStatus::NotAccepted { .. })
        || !state.summary.errors.is_empty()
        || state.has_conflict
        || state.has_staged
    {
        RetryDisposition::Incomplete
    } else if state.writes == 0 {
        RetryDisposition::IdempotentNoop
    } else {
        RetryDisposition::Applied
    };
    Ok(ArchiveMergeResult {
        // `ImportResult.entries_written` is the imported stream-entry count, not every
        // owner-state mutation. This retains the archive verb's captured seam contract.
        entries_written: state.summary.segments_copied + state.summary.imports_copied,
        entities_seeded: 0,
        owner_entity_after: state.owner_entity_after,
        principal_collision: state.principal_collision,
        errors: state.summary.errors.clone(),
        merge_summary: state.summary,
        entity_dispositions: state.entity_dispositions,
        segment_dispositions: state.segment_dispositions,
        retry_disposition,
        reindex_status,
        decision_log_path,
        staging_path,
    })
}

/// One path the import publishes, keyed by its path under the journal, so a
/// path staged twice in one import publishes once.
#[derive(Clone)]
enum PublishUnit {
    /// A new directory; nothing may be there at publish.
    Tree,
    /// A file, created or replaced.
    File,
    /// A file only this merge may create: one already there stops the merge.
    NewFile,
}

type PublishUnits = BTreeMap<String, PublishUnit>;

#[derive(Clone, Copy)]
enum UndoKind {
    UnlinkNew,
    Restore,
}

struct UndoRecord {
    kind: UndoKind,
    relative: String,
    segment_binding: Option<PublishedSegment>,
}

// Retain the staged object through its known same-parent publication. Reopening
// the live name only compares identity; it never establishes rollback ownership.
// The retained root keeps its identity from being reused until the merge ends.
struct PublishedSegment {
    root: solstone_core_journal_io::JournalRoot,
    ancestors: Vec<Rc<DirectoryIdentityWitness>>,
    live_path: PathBuf,
}

/// One retained witness per directory above the published segments, shared by
/// every segment beneath it. A witness pins one directory object and checks one
/// canonical path against that object, so sharing it is the same check as a
/// copy per segment; descriptors then grow with distinct directories, not with
/// segments times path depth.
#[derive(Default)]
struct AncestorWitnesses(BTreeMap<PathBuf, Rc<DirectoryIdentityWitness>>);

impl AncestorWitnesses {
    fn bind(&mut self, path: &Path) -> Result<Rc<DirectoryIdentityWitness>, JournalRootError> {
        if let Some(witness) = self.0.get(path) {
            // The name must still resolve to the directory an earlier segment
            // retained. A replaced ancestor refuses rather than starting a
            // second binding the earlier segments' undo could not honour.
            witness.revalidate_canonical_binding()?;
            return Ok(Rc::clone(witness));
        }
        let witness = Rc::new(DirectoryIdentityWitness::open(path)?);
        self.0.insert(path.to_path_buf(), Rc::clone(&witness));
        Ok(witness)
    }
}

impl PublishedSegment {
    fn capture(
        staging: &Path,
        destination: &Path,
        witnesses: &mut AncestorWitnesses,
    ) -> io::Result<Self> {
        let refusal = io::Error::other;
        let root = solstone_core_journal_io::JournalRoot::open(staging).map_err(refusal)?;
        let parent = solstone_core_journal_io::JournalRoot::open(
            destination.parent().expect("publication has a parent"),
        )
        .map_err(refusal)?;
        if root.canonical_path().parent() != Some(parent.canonical_path()) {
            return Err(io::Error::other(MessageDetail::message(
                "journal.cli.journal.archive.import.stage.changed",
                [],
            )));
        }
        let ancestors = root
            .canonical_path()
            .ancestors()
            .skip(1)
            .map(|path| witnesses.bind(path).map_err(refusal))
            .collect::<io::Result<Vec<_>>>()?;
        root.revalidate_canonical_binding().map_err(refusal)?;
        Ok(Self {
            live_path: parent
                .canonical_path()
                .join(destination.file_name().expect("publication has a name")),
            root,
            ancestors,
        })
    }

    fn revalidate(&self, destination: &Path) -> io::Result<()> {
        let refusal = io::Error::other;
        self.root.revalidate().map_err(refusal)?;
        for ancestor in &self.ancestors {
            ancestor.revalidate_canonical_binding().map_err(refusal)?;
        }
        let named = solstone_core_journal_io::JournalRoot::open(destination).map_err(refusal)?;
        if named.identity() != self.root.identity() || named.canonical_path() != self.live_path {
            return Err(io::Error::other(MessageDetail::message(
                "journal.cli.journal.archive.import.segment.changed",
                [],
            )));
        }
        named.revalidate_canonical_binding().map_err(refusal)
    }
}

/// Descriptors set aside before segments publish and released when undo
/// starts. Every published segment keeps its root open until the merge ends,
/// so a large archive can exhaust the open-file limit mid-publication; undo
/// must still be able to open what it needs to remove each segment.
#[derive(Default)]
struct UndoReserve {
    #[cfg(unix)]
    _held: Vec<File>,
}

impl UndoReserve {
    #[cfg(unix)]
    fn hold(seed: &Path, count: usize) -> io::Result<Self> {
        let seed = File::open(seed)?;
        let mut held = Vec::with_capacity(count);
        for _ in 1..count {
            held.push(seed.try_clone()?);
        }
        held.push(seed);
        Ok(Self { _held: held })
    }

    // Windows has no comparably small per-process handle ceiling.
    #[cfg(not(unix))]
    fn hold(_seed: &Path, _count: usize) -> io::Result<Self> {
        Ok(Self {})
    }
}

/// Descriptors undo needs at once for the most demanding staged unit. Undoing
/// a segment admits it and its ancestry twice (output discovery, then the live
/// directory binding), locks each output it holds, and walks paths; the rest is
/// headroom for short path walks and the owned-file undo.
fn undo_reserve_size(target: &Path, state: &MergeState) -> io::Result<usize> {
    let target_depth = fs::canonicalize(target)?.components().count();
    let mut widest = 0;
    for relative in state.chronicle_units.keys() {
        let ancestors = target_depth + relative.split('/').count() - 1;
        let outputs = fs::read_dir(state.staged_publish.join(relative))?.count();
        widest = widest.max(2 * (ancestors + 1) + outputs);
    }
    Ok(widest + 16)
}

/// Raise the soft open-file limit by `extra`, within the hard limit. A merge
/// keeps one descriptor per published segment until it commits or undoes; the
/// default soft limit is a compatibility ceiling, not a resource bound. If the
/// platform refuses, the limit stays as it was and the undo reserve still lets
/// an exhausted publication undo cleanly.
#[cfg(unix)]
fn raise_open_file_limit(extra: usize) {
    use nix::sys::resource::{Resource, getrlimit, setrlimit};
    let Ok((soft, hard)) = getrlimit(Resource::RLIMIT_NOFILE) else {
        return;
    };
    let wanted = soft
        .saturating_add(u64::try_from(extra).unwrap_or(u64::MAX))
        .min(hard);
    if wanted > soft {
        let _ = setrlimit(Resource::RLIMIT_NOFILE, wanted, hard);
    }
}

#[cfg(not(unix))]
fn raise_open_file_limit(_extra: usize) {}

struct MergeState {
    summary: MergeSummary,
    entity_dispositions: Vec<EntityDisposition>,
    /// The archive's entity ids that this journal has for the other of a person
    /// and a place: the city here, say, where the archive has a friend.
    ids_apart: std::collections::BTreeSet<String>,
    segment_dispositions: Vec<SegmentDisposition>,
    owner_entity_after: Option<Value>,
    principal_collision: Option<PrincipalCollision>,
    decision_log_path: PathBuf,
    staging_path: PathBuf,
    staged_publish: PathBuf,
    publish_undo: PathBuf,
    chronicle_units: PublishUnits,
    entity_units: PublishUnits,
    facet_units: PublishUnits,
    import_units: PublishUnits,
    moved: MovedSegments,
    /// Where this journal already held a segment of the archive, by its path
    /// under the journal.
    held: BTreeSet<String>,
    pending_ambiguities: Vec<AmbiguityObservation>,
    pending_brought_in: Vec<BroughtIn>,
    published: Vec<UndoRecord>,
    ancestor_witnesses: AncestorWitnesses,
    undo_reserve: UndoReserve,
    published_entity_json: bool,
    writes: usize,
    has_conflict: bool,
    has_staged: bool,
}

impl MergeState {
    fn note_moved(&mut self, day: &str, identity: RecordIdentity<'_>, landed: &str) {
        if landed != identity.name {
            self.moved.insert(
                (
                    day.to_owned(),
                    identity.stream.to_owned(),
                    identity.name.to_owned(),
                ),
                landed.to_owned(),
            );
        }
    }

    fn new(
        decision_log_path: PathBuf,
        staging_path: PathBuf,
        staged_publish: PathBuf,
        publish_undo: PathBuf,
    ) -> Self {
        Self {
            summary: MergeSummary::default(),
            entity_dispositions: Vec::new(),
            ids_apart: std::collections::BTreeSet::new(),
            segment_dispositions: Vec::new(),
            owner_entity_after: None,
            principal_collision: None,
            decision_log_path,
            staging_path,
            staged_publish,
            publish_undo,
            chronicle_units: PublishUnits::new(),
            entity_units: PublishUnits::new(),
            facet_units: PublishUnits::new(),
            import_units: PublishUnits::new(),
            moved: MovedSegments::new(),
            held: BTreeSet::new(),
            pending_ambiguities: Vec::new(),
            pending_brought_in: Vec::new(),
            published: Vec::new(),
            ancestor_witnesses: AncestorWitnesses::default(),
            undo_reserve: UndoReserve::default(),
            published_entity_json: false,
            writes: 0,
            has_conflict: false,
            has_staged: false,
        }
    }
    fn decision(&self, state: &str, domain: &str, detail: Value) -> Result<(), ImportSourcesError> {
        append_jsonl(&self.decision_log_path, &json!({"state": state, "domain": domain, "detail": detail, "at": solstone_core_time::utc_rfc3339(Timestamp::now())}))
            .map_err(|error| ImportSourcesError::DecisionLogWrite { path: self.decision_log_path.clone(), detail: archive_detail(&error) })
    }
}

fn stage_segments(
    source: &Path,
    target: &Path,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    let chronicle = source.join("chronicle");
    if !chronicle.is_dir() {
        return Ok(());
    }
    let mut days = Vec::new();
    for day in sorted_dirs(&chronicle).map_err(|error| ImportSourcesError::SegmentMerge {
        path: chronicle.clone(),
        detail: archive_detail(&error),
    })? {
        let day_name = file_name(&day)?;
        let segments = iter_segments(source, PathOrDay::Directory(&day)).map_err(|error| {
            ImportSourcesError::SegmentMerge {
                path: day.clone(),
                detail: archive_detail(&error),
            }
        })?;
        days.push((day.clone(), day_name, segments));
    }
    solstone_core_journal_io::utf8_identities(
        days.iter().flat_map(|(_, _, segments)| segments.iter()),
    )
    .map_err(|error| ImportSourcesError::SegmentMerge {
        path: chronicle.clone(),
        detail: archive_detail(&error),
    })?;
    // Every source segment's own path, so a colliding segment moved to a new
    // key never takes the key another segment of this archive arrives with.
    let mut own_paths = BTreeSet::new();
    for (_, day_name, segments) in &days {
        for segment in segments {
            if let Ok(identity) = segment.record_identity() {
                own_paths.insert(segment_relative_for(day_name, segment, identity));
            }
        }
    }
    for (_day, day_name, segments) in days {
        for segment in segments {
            let identity =
                segment
                    .record_identity()
                    .map_err(|error| ImportSourcesError::SegmentMerge {
                        path: segment.path().to_path_buf(),
                        detail: archive_detail(&error),
                    })?;
            // Disposition (c): destination follows StreamLocation + exact UTF-8
            // basename so Named("_default") stays under `_default/` and same-key
            // siblings (`093000_300_a` / `_b`) land at distinct paths.
            let mut relative = segment_relative_for(&day_name, &segment, identity);
            let mut disposition = SegmentDispositionKind::Copied;
            let own_key = key_state(&target.join(&relative))?;
            if own_key == KeyState::Removing {
                state.summary.segments_skipped += 1;
                state.segment_dispositions.push(SegmentDisposition {
                    day: day_name.clone(),
                    stream: identity.stream.to_owned(),
                    key: identity.key.to_owned(),
                    disposition: SegmentDispositionKind::DeletedByOwner,
                });
                continue;
            }
            // A key the owner removed takes the archive's copy as a free key
            // would; its tombstone gives way at publication.
            if own_key == KeyState::Live {
                match place_colliding_segment(
                    target, &day_name, &segment, identity, &own_paths, state,
                )? {
                    CollisionPlacement::Held {
                        relative: held,
                        segment: landed,
                    } => {
                        state.note_moved(&day_name, identity, &landed);
                        state.held.insert(held);
                        state.summary.segments_skipped += 1;
                        state.segment_dispositions.push(SegmentDisposition {
                            day: day_name.clone(),
                            stream: identity.stream.to_owned(),
                            key: identity.key.to_owned(),
                            disposition: SegmentDispositionKind::IdenticalExisting,
                        });
                        continue;
                    }
                    CollisionPlacement::Exhausted => {
                        state.has_conflict = true;
                        state.summary.segments_skipped += 1;
                        state.segment_dispositions.push(SegmentDisposition {
                            day: day_name.clone(),
                            stream: identity.stream.to_owned(),
                            key: identity.key.to_owned(),
                            disposition: SegmentDispositionKind::DifferingContentCollision,
                        });
                        continue;
                    }
                    CollisionPlacement::Free {
                        relative: moved,
                        segment: landed_segment,
                    } => {
                        state.note_moved(&day_name, identity, &landed_segment);
                        relative = moved;
                        disposition = SegmentDispositionKind::CopiedToNewKey { landed_segment };
                    }
                }
            }
            let destination = target.join(&relative);
            state.decision(
                "prepared",
                "segments",
                json!({"day": day_name, "stream": identity.stream, "key": identity.key}),
            )?;
            stage_tree(state, segment.path(), &relative, |error| {
                ImportSourcesError::SegmentMerge {
                    path: destination.clone(),
                    detail: archive_detail(&error),
                }
            })?;
            state.decision("committed", "segments", json!({"destination": relative}))?;
            state.summary.segments_copied += 1;
            state.writes += 1;
            state.chronicle_units.insert(relative, PublishUnit::Tree);
            state.segment_dispositions.push(SegmentDisposition {
                day: day_name.clone(),
                stream: identity.stream.to_owned(),
                key: identity.key.to_owned(),
                disposition,
            });
        }
    }
    Ok(())
}

enum CollisionPlacement {
    /// The journal already holds this segment's exact content at one of its keys.
    Held { relative: String, segment: String },
    /// The first key ingest would choose that nothing holds or claims.
    Free { relative: String, segment: String },
    /// Every key ingest would try holds different content.
    Exhausted,
}

/// Place a segment whose own path in the journal holds different content the
/// way ingest places a colliding upload: on the first key in
/// [`segment_key_candidates`] order that is free.  A key that already holds the
/// same content means the segment is already here -- a merge retried after an
/// earlier one moved it -- so that wins over any free key.
fn place_colliding_segment(
    target: &Path,
    day: &str,
    segment: &Segment,
    identity: RecordIdentity<'_>,
    own_paths: &BTreeSet<String>,
    state: &MergeState,
) -> Result<CollisionPlacement, ImportSourcesError> {
    // A name that does not begin with its key keeps only its own path.
    let candidates = match identity.name.strip_prefix(identity.key) {
        Some(rest) => segment_key_candidates(identity.key)
            .map_err(|error| ImportSourcesError::SegmentMerge {
                path: segment.path().to_path_buf(),
                detail: archive_detail(&error),
            })?
            .into_iter()
            .map(|key| format!("{key}{rest}"))
            .collect::<Vec<_>>(),
        None => vec![identity.name.to_owned()],
    };
    let mut free = None;
    for name in &candidates {
        let relative = segment_relative_for(day, segment, RecordIdentity { name, ..identity });
        let destination = target.join(&relative);
        let candidate = key_state(&destination)?;
        if candidate == KeyState::Live {
            if segment_contains(segment.path(), &destination)? {
                return Ok(CollisionPlacement::Held {
                    relative,
                    segment: name.clone(),
                });
            }
        } else if free.is_none()
            && candidate != KeyState::Removing
            && !state.chronicle_units.contains_key(&relative)
            && !own_paths.contains(&relative)
        {
            free = Some(CollisionPlacement::Free {
                relative,
                segment: name.clone(),
            });
        }
    }
    Ok(free.unwrap_or(CollisionPlacement::Exhausted))
}

fn stage_entities(
    source: &Path,
    target: &Path,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    // Every folder of the archive, collision losers included, so each gets a
    // disposition; the entity the archive resolves an id to comes first.
    let source_entities =
        every_journal_entity(source).map_err(|error| ImportSourcesError::EntityMerge {
            entity_id: "source".to_owned(),
            detail: archive_detail(&error),
        })?;
    // One entity per id, in the folder the owner resolves it to: a name
    // match on a collision loser must never write to the winner's folder.
    // Names are matched only against what this journal held before the
    // merge: the source journal already kept its own entities apart, so two
    // of them are never folded into, or set aside against, each other.
    let mut target_entities =
        live_journal_entities(target).map_err(|error| ImportSourcesError::EntityMerge {
            entity_id: "target".to_owned(),
            detail: archive_detail(&error),
        })?;
    let target_principal =
        read_journal_principal(target).map_err(|error| ImportSourcesError::EntityMerge {
            entity_id: "principal".to_owned(),
            detail: archive_detail(&error),
        })?;
    let mut target_polite_guards = solstone_core_entity::load_journal_polite_guards(target)
        .map_err(|error| ImportSourcesError::EntityMerge {
            entity_id: "target".to_owned(),
            detail: archive_detail(&error),
        })?;
    let refusals =
        PairRefusals::load(target).map_err(|detail| ImportSourcesError::EntityMerge {
            entity_id: "target".to_owned(),
            detail: detail.into(),
        })?;
    // Names the owner has said "no" about, and who came in under them since.
    let dismissed = solstone_core_entity::dismissed_journal_names(target).map_err(|error| {
        ImportSourcesError::EntityMerge {
            entity_id: "target".to_owned(),
            detail: archive_detail(&error),
        }
    })?;
    // Archive ids whose links must not follow the id here if they're set aside.
    let mut not_by_id = BTreeSet::new();
    let mut seen_ids = BTreeSet::new();
    // Ids this merge creates, so a second archive entity claiming one is an
    // id collision.
    let mut created_ids = BTreeSet::new();
    let archive_ids: BTreeSet<String> = source_entities.iter().map(|one| one.id.clone()).collect();
    for source_entity in source_entities {
        let source_id = source_entity.id.clone();
        let source_value = source_entity.value;
        let name = source_value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let source_claims_principal = source_value.get("is_principal") == Some(&Value::Bool(true));
        let source_type = source_value.get("type").and_then(Value::as_str);
        if target_entities.iter().any(|(_, here)| {
            here.id == source_id
                && solstone_core_entity::types_apart(here.entity_type(), source_type)
        }) {
            state.ids_apart.insert(source_id.clone());
        }
        let target_resolution_entities: Vec<_> = target_entities
            .iter()
            .map(|(_, entity)| entity.resolution_entity())
            .collect();
        let target_polite_meta: Vec<_> = target_entities
            .iter()
            .map(|(_, entity)| {
                PoliteCandidateMeta::typed(entity.entity_type(), entity.is_principal())
            })
            .collect();
        // A person never folds into a place of the same name, nor a place into a
        // person. Keep Layer A polite merging off (`as_written`) while passing
        // typed candidate metadata so 4+ char cross-type / guarded polite pairs
        // veto Tiers 7-8 and low-confidence ambiguity collection cleanly.
        let origin = json!({"source_entity_id": source_id, "lane":"archive_merge"});
        let query = normalize_resolution_query(name);
        // The owner's answer brings in one folder of an id: the one the
        // archive itself reads, which comes first.
        let told_apart = dismissed
            .get(&query)
            .filter(|_| seen_ids.insert(source_id.clone()));
        let owner_said_no =
            |id: &str| told_apart.is_some_and(|answer| answer.candidate_ids.contains(id));
        if let Some((_, here)) = holder(&target_entities, &source_id)
            && (told_apart.is_some()
                || dismissed
                    .values()
                    .flat_map(|answer| &answer.brought_in)
                    .any(|(there, came_in_as)| *there == source_id && *came_in_as != here.id))
        {
            not_by_id.insert(source_id.clone());
        }
        // Whoever the name finds is ruled out when the owner keeps the two
        // separate, has said they aren't the same, or they are of two kinds,
        // and the name is looked up again.
        let mut ruled_out = vec![false; target_entities.len()];
        let mut resolution = loop {
            let resolution = resolve_name_evidence_ruling_out(
                target,
                name,
                &target_resolution_entities,
                &ruled_out,
                &target_polite_meta,
                Some(&target_polite_guards),
                NameOf::typed(source_type).as_written(),
                json!({"kind":"journal"}),
                origin.clone(),
                ENTITY_FUZZY_THRESHOLD,
            )
            .map_err(|error| ImportSourcesError::EntityMerge {
                entity_id: source_id.clone(),
                detail: archive_detail(&error),
            })?;
            let found: Vec<usize> = match resolution.entity_index {
                Some(index) => vec![index],
                None => (0..target_entities.len())
                    .filter(|index| {
                        let id = &target_entities[*index].1.id;
                        resolution.candidates.iter().any(|one| one.id == *id)
                    })
                    .collect(),
            };
            let mut again = false;
            for index in found {
                let (dir, here) = &target_entities[index];
                let refused = refusals.refused(&source_id, &here.id).map_err(|detail| {
                    ImportSourcesError::EntityMerge {
                        entity_id: here.id.clone(),
                        detail: detail.into(),
                    }
                })?;
                ruled_out[index] = refused
                    || owner_said_no(&here.id)
                    || is_another_kind(target, dir, here, source_type)?;
                again |= ruled_out[index];
            }
            if !again {
                break resolution;
            }
        };
        // The one in the way has the id, or only the folder of that name.
        let in_the_way = holder(&target_entities, &source_id)
            .or_else(|| target_entities.iter().find(|(dir, _)| *dir == source_id));
        let id_of_one_told_apart = in_the_way.is_some_and(|(_, here)| owner_said_no(&here.id));
        // The journal asks one question per name, so after a "no" a looser
        // match can't be asked about: this is someone it doesn't have.
        if told_apart.is_some()
            && (in_the_way.is_none() || id_of_one_told_apart)
            && matches!(resolution.outcome, EntityResolutionOutcome::Ambiguous)
            && resolution
                .tier
                .is_some_and(|tier| !tier.is_high_confidence())
        {
            resolution.outcome = EntityResolutionOutcome::NoMatch;
        }
        let nobody = matches!(resolution.outcome, EntityResolutionOutcome::NoMatch);
        let id_of_another_kind = match in_the_way {
            // Without a name, the next import couldn't tell it was here.
            Some((dir, here)) if nobody && !name.trim().is_empty() => {
                is_another_kind(target, dir, here, source_type)?
            }
            _ => false,
        };
        if id_of_another_kind
            && let Some(index) = earlier_copy(
                target,
                &target_entities,
                &source_id,
                name,
                source_type,
                &archive_ids,
                told_apart.map(|answer| &answer.candidate_ids),
            )?
        {
            resolution.outcome = EntityResolutionOutcome::Resolved;
            resolution.entity_index = Some(index);
        }
        let earlier = match told_apart {
            Some(answer) => {
                brought_in_before(target, &target_entities, answer, &source_id, source_type)?
            }
            None => None,
        };
        match earlier {
            Some(BroughtInBefore::Here(index)) => {
                resolution.outcome = EntityResolutionOutcome::Resolved;
                resolution.entity_index = Some(index);
            }
            Some(BroughtInBefore::Gone(disposition)) => {
                // The archive's id may be nobody's here; nothing is filed
                // under it.
                state.ids_apart.insert(source_id.clone());
                stage_entity(
                    &source_id,
                    &source_value,
                    disposition,
                    note_staged_principal_claim(
                        state,
                        source_claims_principal,
                        target_principal.as_ref(),
                        &source_id,
                        name,
                    ),
                    state,
                )?;
                continue;
            }
            None => {}
        }
        match resolution.outcome {
            EntityResolutionOutcome::Resolved => {
                let index = resolution.entity_index.expect("resolved entity has index");
                let (target_dir, target_entity) = &mut target_entities[index];
                let mut merged = target_entity.value.clone();
                // A hidden entity keeps the names and emails it was hidden
                // with, so an archive adds none to it. Nor does an archive's
                // copy the owner hid add its names and emails to one shown here.
                let fields_changed = if solstone_core_entity::entity_is_hidden(&merged)
                    || solstone_core_entity::entity_is_hidden(&source_value)
                {
                    Vec::new()
                } else {
                    merge_entity_fields(&mut merged, &source_value)
                };
                let target_is_principal = merged.get("is_principal") == Some(&Value::Bool(true));
                let principal_adoption = if !source_claims_principal {
                    PrincipalAdoption::NotClaimed
                } else if target_is_principal {
                    PrincipalAdoption::PreservedExistingTargetPrincipal
                } else {
                    PrincipalAdoption::RefusedOnNameMatch
                };
                if source_claims_principal
                    && target_principal.is_some()
                    && state.principal_collision.is_none()
                {
                    state.principal_collision = Some(principal_collision(
                        target_principal.as_ref(),
                        &source_id,
                        name,
                    ));
                }
                let target_id = target_entity.id.clone();
                if let Some(answer) = told_apart {
                    note_brought_in(state, answer, &query, &source_id, &target_id);
                }
                state.decision("prepared", "entities", json!({"source_id": source_id, "target_id": target_id, "fields_changed": fields_changed, "principal_adoption": principal_adoption}))?;
                if !fields_changed.is_empty() {
                    let relative = identity_relative(target, target_dir)?;
                    stage_json_file(state, &relative, &merged)?;
                    target_entity.value = merged.clone();
                    if solstone_core_entity::entity_type_is_person(
                        merged.get("type").and_then(Value::as_str),
                    ) {
                        let forms = merged
                            .get("name")
                            .and_then(Value::as_str)
                            .into_iter()
                            .chain(
                                merged
                                    .get("aka")
                                    .and_then(Value::as_array)
                                    .into_iter()
                                    .flat_map(|items| items.iter().filter_map(Value::as_str)),
                            );
                        if merged.get("blocked") == Some(&Value::Bool(true)) {
                            target_polite_guards.record_blocked_person_forms(forms);
                        } else {
                            target_polite_guards.record_person_forms(target_is_principal, forms);
                        }
                    }
                    state.summary.entities_merged += 1;
                    state.writes += 1;
                    state.owner_entity_after = Some(merged);
                    state.entity_units.insert(relative, PublishUnit::File);
                } else {
                    state.summary.entities_skipped += 1;
                }
                // A committed-log failure after this point can abort without returning the
                // disposition despite the durable entity write above; keep this narrow risk
                // explicit until decision logging gains a recoverable commit protocol.
                state.decision(
                    "committed",
                    "entities",
                    json!({"source_id": source_id, "target_id": target_id}),
                )?;
                state.entity_dispositions.push(EntityDisposition {
                    source_name: owner_visible_entity_name(name, &source_id),
                    source_id,
                    target_id: Some(target_id),
                    disposition: if fields_changed.is_empty() {
                        EntityDispositionKind::Skipped
                    } else {
                        EntityDispositionKind::Merged
                    },
                    fields_changed,
                    principal_adoption,
                    staging_path: None,
                });
            }
            EntityResolutionOutcome::Ambiguous => {
                let asks = !resolution.keeps_answer
                    && resolution
                        .tier
                        .is_some_and(|tier| !tier.is_high_confidence());
                if asks {
                    state.pending_ambiguities.push(AmbiguityObservation {
                        scope: json!({"kind":"journal"}),
                        query: name.to_owned(),
                        normalized_query: normalize_resolution_query(name),
                        observed_tier: resolution
                            .tier
                            .map(|tier| i64::from(tier as u8))
                            .unwrap_or_default(),
                        ranked_candidates: resolution
                            .candidates
                            .iter()
                            .map(|candidate| {
                                json!({
                                "id": candidate.id,
                                "name": candidate.name,
                                "tier": i64::from(candidate.tier as u8),
                                "score": candidate.score,
                                })
                            })
                            .collect(),
                        origin: if resolution.possible_person {
                            solstone_core_entity::possible_person_origin(&origin)
                        } else {
                            origin
                        },
                    });
                }
                // Its links would go to whoever has its id here, who may not
                // be the one, so they wait too.
                if let Some((dir, here)) = holder(&target_entities, &source_id)
                    && (asks
                        || resolution.possible_person
                        || is_another_kind(target, dir, here, source_type)?)
                {
                    state.ids_apart.insert(source_id.clone());
                }
                stage_entity(
                    &source_id,
                    &source_value,
                    EntityDispositionKind::StagedAmbiguous,
                    note_staged_principal_claim(
                        state,
                        source_claims_principal,
                        target_principal.as_ref(),
                        &source_id,
                        name,
                    ),
                    state,
                )?;
            }
            EntityResolutionOutcome::NoMatch => {
                // An entity the owner deleted here is held, not created; its
                // links are left out when facets are staged.
                if matches!(
                    solstone_core_entity::retired_state(target, &source_id),
                    Ok(Some(solstone_core_entity::RetiredState::Deleted))
                ) {
                    stage_entity(
                        &source_id,
                        &source_value,
                        EntityDispositionKind::StagedDeletedHere,
                        note_staged_principal_claim(
                            state,
                            source_claims_principal,
                            target_principal.as_ref(),
                            &source_id,
                            name,
                        ),
                        state,
                    )?;
                    continue;
                }
                // Merges are permanent: an entity merged away in this journal is
                // never created again, so the whole import stops before any
                // entity or facet is published, and segments and imports
                // already published are undone.
                if let Some(successor) = solstone_core_entity::merged_away(target, &source_id)
                    .map_err(|detail| ImportSourcesError::EntityMerge {
                        entity_id: source_id.clone(),
                        detail: detail.into(),
                    })?
                {
                    // Who it matches here is ruled out, or the owner has
                    // answered about its name, so only it is held.
                    if ruled_out.contains(&true) || told_apart.is_some() {
                        stage_entity(
                            &source_id,
                            &source_value,
                            EntityDispositionKind::StagedIdCollision,
                            note_staged_principal_claim(
                                state,
                                source_claims_principal,
                                target_principal.as_ref(),
                                &source_id,
                                name,
                            ),
                            state,
                        )?;
                        continue;
                    }
                    let survivor = solstone_core_entity::live_merge_successor(target, &successor)
                        .unwrap_or(successor);
                    return Err(ImportSourcesError::EntityMerge {
                        entity_id: source_id.clone(),
                        detail: MessageDetail::message(
                            "journal.cli.journal.archive.import.redirect.entity",
                            [("source_id", &(source_id)), ("survivor", &(survivor))],
                        ),
                    });
                }
                // Taken by a live entity, by an entity this merge created,
                // or by any identity file at the folder of that name, even a
                // damaged one: all are left as they are.
                let occupied =
                    solstone_core_entity::entity_identity_destination_occupied(target, &source_id)
                        .map_err(|error| ImportSourcesError::EntityMerge {
                            entity_id: source_id.clone(),
                            detail: archive_detail(&error),
                        })?;
                let taken = occupied
                    || created_ids.contains(&source_id)
                    || target_entities
                        .iter()
                        .any(|(_, entity)| entity.id == source_id);
                let new_id = if !taken {
                    source_id.clone()
                } else if id_of_another_kind {
                    // The one with its id here is of another kind, so this is
                    // a second entity and gets an id of its own.
                    let id = unused_id(source, target, &source_id, &archive_ids, &created_ids)?;
                    if earlier_copy_deleted(target, &source_id, &id, &archive_ids)? {
                        state.ids_apart.insert(source_id.clone());
                        stage_entity(
                            &source_id,
                            &source_value,
                            EntityDispositionKind::StagedDeletedHere,
                            note_staged_principal_claim(
                                state,
                                source_claims_principal,
                                target_principal.as_ref(),
                                &source_id,
                                name,
                            ),
                            state,
                        )?;
                        continue;
                    }
                    id
                } else if id_of_one_told_apart {
                    // The owner says the one with its id here is someone else.
                    unused_id(source, target, &source_id, &archive_ids, &created_ids)?
                } else {
                    stage_entity(
                        &source_id,
                        &source_value,
                        EntityDispositionKind::StagedIdCollision,
                        note_staged_principal_claim(
                            state,
                            source_claims_principal,
                            target_principal.as_ref(),
                            &source_id,
                            name,
                        ),
                        state,
                    )?;
                    continue;
                };
                let moved_to = (new_id != source_id).then(|| new_id.clone());
                let mut created = source_value.clone();
                if moved_to.is_some() {
                    created["id"] = Value::String(new_id.clone());
                }
                let principal_adoption = if source_claims_principal {
                    if target_principal.is_some() {
                        PrincipalAdoption::ConflictReportedSeparately
                    } else {
                        PrincipalAdoption::ClearedOnCreate
                    }
                } else {
                    PrincipalAdoption::NotClaimed
                };
                if source_claims_principal
                    && target_principal.is_some()
                    && state.principal_collision.is_none()
                {
                    state.principal_collision = Some(principal_collision(
                        target_principal.as_ref(),
                        &source_id,
                        name,
                    ));
                }
                if source_claims_principal {
                    created
                        .as_object_mut()
                        .expect("entity is object")
                        .remove("is_principal");
                }
                state.decision("prepared", "entities", json!({"source_id": source_id, "target_id": moved_to, "create": true, "principal_adoption": principal_adoption}))?;
                let relative = identity_relative(target, &new_id)?;
                stage_json_file(state, &relative, &created)?;
                state.decision(
                    "committed",
                    "entities",
                    json!({"source_id": source_id, "target_id": moved_to, "create": true}),
                )?;
                if let Some(answer) = told_apart {
                    note_brought_in(state, answer, &query, &source_id, &new_id);
                }
                created_ids.insert(new_id);
                state.entity_units.insert(relative, PublishUnit::File);
                state.summary.entities_created += 1;
                state.writes += 1;
                state.entity_dispositions.push(EntityDisposition {
                    source_name: owner_visible_entity_name(name, &source_id),
                    source_id,
                    target_id: moved_to,
                    disposition: EntityDispositionKind::Created,
                    fields_changed: Vec::new(),
                    principal_adoption,
                    staging_path: None,
                });
            }
        }
    }
    for one in &state.entity_dispositions {
        if one.disposition.is_set_aside() && not_by_id.contains(&one.source_id) {
            state.ids_apart.insert(one.source_id.clone());
        }
    }
    Ok(())
}

/// What became of someone an earlier import brought in.
enum BroughtInBefore {
    /// The entity they are now, by its place in the live entities.
    Here(usize),
    /// No longer here to be matched, and not to be made again.
    Gone(EntityDispositionKind),
}

/// Who an earlier import brought the archive's `source_id` in as, under a name
/// the owner said "no" about: that entity, or whoever the owner has merged it
/// into since.
fn brought_in_before(
    target: &Path,
    entities: &[(String, JournalEntity)],
    answer: &DismissedName,
    source_id: &str,
    archived: Option<&str>,
) -> Result<Option<BroughtInBefore>, ImportSourcesError> {
    let place = |id: &str| entities.iter().position(|(_, entity)| entity.id == id);
    for (_, came_in_as) in answer
        .brought_in
        .iter()
        .filter(|(there, _)| there == source_id)
    {
        let mut found = place(came_in_as);
        if found.is_none() {
            let retired =
                solstone_core_entity::retired_state(target, came_in_as).map_err(|detail| {
                    ImportSourcesError::EntityMerge {
                        entity_id: came_in_as.clone(),
                        detail: detail.into(),
                    }
                })?;
            let gone = match retired {
                Some(solstone_core_entity::RetiredState::Merged { successor }) => {
                    let survivor = solstone_core_entity::live_merge_successor(target, &successor)
                        .unwrap_or(successor);
                    found = place(&survivor);
                    EntityDispositionKind::StagedIdCollision
                }
                Some(solstone_core_entity::RetiredState::Deleted) => {
                    EntityDispositionKind::StagedDeletedHere
                }
                // Its record can't be read.
                None => EntityDispositionKind::StagedIdCollision,
            };
            if found.is_none() {
                return Ok(Some(BroughtInBefore::Gone(gone)));
            }
        }
        if let Some(index) = found {
            let (dir, here) = &entities[index];
            if !is_another_kind(target, dir, here, archived)? {
                return Ok(Some(BroughtInBefore::Here(index)));
            }
        }
    }
    Ok(None)
}

fn note_brought_in(
    state: &mut MergeState,
    answer: &DismissedName,
    query: &str,
    source_id: &str,
    entity_id: &str,
) {
    let known = answer
        .brought_in
        .iter()
        .any(|(there, here)| there == source_id && here == entity_id);
    if !known {
        state.pending_brought_in.push(BroughtIn {
            normalized_query: query.to_owned(),
            source_entity_id: source_id.to_owned(),
            entity_id: entity_id.to_owned(),
        });
    }
}

/// The live entity here that has `id`, with its folder.
fn holder<'a>(
    entities: &'a [(String, JournalEntity)],
    id: &str,
) -> Option<&'a (String, JournalEntity)> {
    entities.iter().find(|(_, entity)| entity.id == id)
}

/// Whether an archive entity of `archived` type can't be `here`: one is a
/// person and the other a tool, company or project. Only types that are written
/// down count, and an entity here that was once saved as `archived` is the same
/// one, which the owner has corrected since.
fn is_another_kind(
    target: &Path,
    dir: &str,
    here: &JournalEntity,
    archived: Option<&str>,
) -> Result<bool, ImportSourcesError> {
    let written = |kind: Option<&str>| {
        let kind = kind.filter(|kind| !kind.trim().is_empty());
        kind.map(|kind| canonical_entity_type(Some(kind)).to_owned())
    };
    let (Some(archived), Some(kind)) = (written(archived), written(here.entity_type())) else {
        return Ok(false);
    };
    let is_thing = |kind: &str| matches!(kind, "Tool" | "Company" | "Project");
    if !(archived == "Person" && is_thing(&kind) || kind == "Person" && is_thing(&archived)) {
        return Ok(false);
    }
    let history = solstone_core_entity::read_visible_history(target, dir).map_err(|error| {
        ImportSourcesError::EntityMerge {
            entity_id: here.id.clone(),
            detail: archive_detail(&error),
        }
    })?;
    Ok(!history.iter().any(|event| {
        ["identity_before", "identity_after"].iter().any(|side| {
            event.value()[side].as_object().is_some_and(|saved| {
                canonical_entity_type(saved.get("type").and_then(Value::as_str)) == archived
            })
        })
    }))
}

/// The live entity an earlier import made from the archive's `source_id` under
/// an id of its own (`unused_id`), whose name the owner has changed since. Its
/// history still has the archive's name.
fn earlier_copy(
    target: &Path,
    entities: &[(String, JournalEntity)],
    source_id: &str,
    name: &str,
    archived: Option<&str>,
    archive_ids: &BTreeSet<String>,
    told_apart: Option<&BTreeSet<String>>,
) -> Result<Option<usize>, ImportSourcesError> {
    let named = |saved: &Value| saved.get("name").and_then(Value::as_str) == Some(name);
    for (index, (dir, here)) in entities.iter().enumerate() {
        let numbered = here
            .id
            .strip_prefix(source_id)
            .and_then(|rest| rest.strip_prefix('_'))
            .is_some_and(|number| number.parse::<u32>().is_ok());
        if !numbered
            || told_apart.is_some_and(|ids| ids.contains(&here.id))
            || archive_ids.contains(&here.id)
            || is_another_kind(target, dir, here, archived)?
        {
            continue;
        }
        let history = solstone_core_entity::read_visible_history(target, dir).map_err(|error| {
            ImportSourcesError::EntityMerge {
                entity_id: here.id.clone(),
                detail: archive_detail(&error),
            }
        })?;
        if named(&here.value)
            || history.iter().any(|event| {
                named(&event.value()["identity_before"]) || named(&event.value()["identity_after"])
            })
        {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

/// Whether the owner deleted what an earlier import may have made from `base`:
/// an id before `free`, the first free one, that isn't the archive's own. Only
/// the id of a deleted entity is kept, so its name can't be compared.
fn earlier_copy_deleted(
    target: &Path,
    base: &str,
    free: &str,
    archive_ids: &BTreeSet<String>,
) -> Result<bool, ImportSourcesError> {
    for id in (2..)
        .map(|number| format!("{base}_{number}"))
        .take_while(|id| id != free)
        .filter(|id| !archive_ids.contains(id))
    {
        let retired = solstone_core_entity::retired_state(target, &id).map_err(|detail| {
            ImportSourcesError::EntityMerge {
                entity_id: base.to_owned(),
                detail: detail.into(),
            }
        })?;
        if retired == Some(solstone_core_entity::RetiredState::Deleted) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The first of `base_2`, `base_3`, … that nothing has here, in the archive, or
/// in what this import has created.
fn unused_id(
    source: &Path,
    target: &Path,
    base: &str,
    archive_ids: &BTreeSet<String>,
    created_ids: &BTreeSet<String>,
) -> Result<String, ImportSourcesError> {
    let failed = |detail: String| ImportSourcesError::EntityMerge {
        entity_id: base.to_owned(),
        detail: detail.into(),
    };
    let mut reserved = solstone_core_entity::linked_entity_ids(source).map_err(failed)?;
    reserved.extend(archive_ids.iter().chain(created_ids).cloned());
    solstone_core_entity::fresh_entity_id_excluding(target, base, &reserved).map_err(failed)
}

/// The journal-relative path, with `/` separators, of an entity folder's
/// identity file, as the entity store names it.
fn identity_relative(target: &Path, entity_dir: &str) -> Result<String, ImportSourcesError> {
    let error = |detail: MessageDetail| ImportSourcesError::EntityMerge {
        entity_id: entity_dir.to_owned(),
        detail,
    };
    let root = realpath_non_strict(target).map_err(|e| error(archive_detail(&e)))?;
    let path = solstone_core_entity::entity_identity_path(target, entity_dir)
        .map_err(|e| error(archive_detail(&e)))?;
    let relative = path.strip_prefix(&root).map_err(|_| {
        error(MessageDetail::message(
            "journal.cli.journal.archive.import.path.outside",
            [("path", &(path.display()))],
        ))
    })?;
    relative
        .components()
        .map(|component| component.as_os_str().to_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
        .ok_or_else(|| {
            error(MessageDetail::message(
                "journal.cli.journal.archive.import.path.encoding",
                [("path", &(path.display()))],
            ))
        })
}

fn merge_entity_fields(target: &mut Value, source: &Value) -> Vec<String> {
    let survivor = target.clone();
    let Some(target_object) = target.as_object_mut() else {
        return Vec::new();
    };
    let mut changed = Vec::new();
    let target_akas = strings(target_object.get("aka"));
    let source_akas = strings(source.get("aka"));
    let akas = archive_dedupe_akas(&target_akas, &source_akas);
    if akas != target_akas && !akas.is_empty() {
        target_object.insert("aka".to_owned(), json!(akas));
        changed.push("aka".to_owned());
    }
    let target_emails = strings(target_object.get("emails"));
    let source_emails = strings(source.get("emails"));
    let emails = archive_dedupe_emails(&target_emails, &source_emails);
    if emails != target_emails && !emails.is_empty() {
        target_object.insert("emails".to_owned(), json!(emails));
        changed.push("emails".to_owned());
    }
    if solstone_core_entity::apply_merged_label(target_object, &survivor, source) {
        changed.push("label".to_owned());
    }
    changed
}

fn stage_entity(
    source_id: &str,
    source: &Value,
    disposition: EntityDispositionKind,
    principal_adoption: PrincipalAdoption,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    fs::create_dir_all(&state.staging_path).map_err(|error| ImportSourcesError::StagingWrite {
        path: state.staging_path.clone(),
        detail: archive_detail(&error),
    })?;
    // Two archive entities can share an id; each keeps its own staged file.
    let mut name = format!("{source_id}.json");
    let mut sequence = 1;
    let path = loop {
        let path = contained_path(&state.staging_path, &name).map_err(|error| {
            ImportSourcesError::StagingWrite {
                path: state.staging_path.clone(),
                detail: archive_detail(&error),
            }
        })?;
        if !path.exists() {
            break path;
        }
        sequence += 1;
        name = format!("{source_id}-{sequence}.json");
    };
    state.decision(
        "prepared",
        "entities",
        json!({"source_id": source_id, "staged": true}),
    )?;
    fs::write(
        &path,
        serde_json::to_vec_pretty(source).expect("Value serializes"),
    )
    .map_err(|error| ImportSourcesError::StagingWrite {
        path: path.clone(),
        detail: archive_detail(&error),
    })?;
    state.decision(
        "committed",
        "entities",
        json!({"source_id": source_id, "staged": true}),
    )?;
    state.summary.entities_staged += 1;
    state.has_staged = true;
    state.writes += 1;
    let source_name = source
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    state.entity_dispositions.push(EntityDisposition {
        source_name: owner_visible_entity_name(source_name, source_id),
        source_id: source_id.to_owned(),
        target_id: None,
        disposition,
        fields_changed: Vec::new(),
        principal_adoption,
        staging_path: Some(path),
    });
    Ok(())
}

/// A facet name this journal merged or renamed away leads to the facet it
/// went into. Importing a facet under it would give that name back to another
/// facet, so the whole import is refused, before anything is copied. A deleted
/// facet's name leads nowhere and doesn't refuse.
fn refuse_retired_facet_names(source: &Path, target: &Path) -> Result<(), ImportSourcesError> {
    let source_facets = source.join("facets");
    if !source_facets.is_dir() {
        return Ok(());
    }
    let retired = solstone_core_facets::read_retired_facets(target)
        .entries_for_write()
        .map_err(|error| ImportSourcesError::FacetMerge {
            facet: "facets".to_owned(),
            detail: archive_detail(&error),
        })?;
    for facet_path in
        sorted_dirs(&source_facets).map_err(|error| ImportSourcesError::FacetMerge {
            facet: "facets".to_owned(),
            detail: archive_detail(&error),
        })?
    {
        let facet = file_name(&facet_path)?;
        if retired.get(&facet).is_some_and(|entry| entry.redirects()) {
            return Err(ImportSourcesError::FacetMerge {
                facet: facet.clone(),
                detail: MessageDetail::message(
                    "journal.cli.journal.archive.import.redirect.facet",
                    [("facet", &(facet))],
                ),
            });
        }
    }
    Ok(())
}

fn stage_facets(
    source: &Path,
    target: &Path,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    let source_facets = source.join("facets");
    if !source_facets.is_dir() {
        return Ok(());
    }
    let source_facet_dirs =
        sorted_dirs(&source_facets).map_err(|error| ImportSourcesError::FacetMerge {
            facet: "facets".to_owned(),
            detail: archive_detail(&error),
        })?;
    // Checked again here, under the lock, in case a name was retired since.
    refuse_retired_facet_names(source, target)?;
    let mut claimed_ids = std::collections::HashSet::new();
    for facet_path in source_facet_dirs {
        let facet = file_name(&facet_path)?;
        let target_facet = target.join("facets").join(&facet);
        if fs::symlink_metadata(&target_facet).is_err() {
            let relative = format!("facets/{facet}");
            state.decision(
                "prepared",
                "facets",
                json!({"facet": facet, "create": true}),
            )?;
            stage_tree(state, &facet_path, &relative, |error| {
                ImportSourcesError::FacetMerge {
                    facet: facet.clone(),
                    detail: archive_detail(&error),
                }
            })?;
            // The archive's facet id is kept unless this journal already
            // uses it; then the new facet gets its own. Either way its
            // activities carry the id it ends with.
            let facet_id = solstone_core_facets::settle_imported_facet_id(
                target,
                &state.staged_publish,
                &facet,
                &claimed_ids,
            )
            .map_err(|error| ImportSourcesError::FacetMerge {
                facet: facet.clone(),
                detail: archive_detail(&error),
            })?;
            claimed_ids.extend(facet_id.clone());
            stamp_staged_activity_days(state, &facet, facet_id.as_deref())?;
            gate_staged_facet_links(target, &facet, state)?;
            state.decision(
                "committed",
                "facets",
                json!({"facet": facet, "create": true, "id": facet_id}),
            )?;
            state.summary.facets_created += 1;
            state.writes += 1;
            state.facet_units.insert(relative, PublishUnit::Tree);
            continue;
        }
        merge_facet_relationships(source, target, &facet, state)?;
        merge_facet_content(&facet_path, &target_facet, source, target, &facet, state)?;
        state.summary.facets_merged += 1;
    }
    Ok(())
}

/// One target link folder an import writes: the link it creates, if the
/// facet has none, and the notes the folder ends with.
struct PlannedLink {
    /// The entity this folder's link names; only notes about it join.
    entity_id: String,
    create: Option<serde_json::Map<String, Value>>,
    rows: Vec<solstone_core_facets::ObservationRow>,
    receiving_existed: bool,
    changed: bool,
}

/// Merge an archive facet's entity links into the same facet here. Each link
/// joins this journal's link to the same entity -- or, when the facet has
/// none, becomes a new link in the folder named by the entity's id, taking in
/// notes already written under that name -- and every note is kept. This
/// journal's link fields win. An incoming link whose folder here holds
/// another entity's link is left out and counted; an import never moves one.
fn merge_facet_relationships(
    source: &Path,
    target: &Path,
    facet: &str,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    use solstone_core_facets::facet_links::{FolderState, LinkDirs, fold_observation_rows};
    let facet_error = |detail: MessageDetail| ImportSourcesError::FacetMerge {
        facet: facet.to_owned(),
        detail,
    };
    let entities = source.join("facets").join(facet).join("entities");
    if !entities.is_dir() {
        return Ok(());
    }
    let here = LinkDirs::for_facet(target, facet);
    let mut planned: std::collections::BTreeMap<String, PlannedLink> =
        std::collections::BTreeMap::new();
    for source_relationship in
        sorted_dirs(&entities).map_err(|error| facet_error(archive_detail(&error)))?
    {
        let entity_dir = file_name(&source_relationship)?;
        let Some(source_link) = read_facet_entity_link(source, facet, &entity_dir)
            .map_err(|error| facet_error(archive_detail(&error)))?
        else {
            continue;
        };
        let linked = match link_gate(target, state, facet, source_link.entity_id())? {
            LinkGate::Keep => source_link.entity_id().to_owned(),
            LinkGate::Remap(to) => to,
            LinkGate::Skip(reason) => {
                skip_link_because(state, facet, &entity_dir, reason)?;
                continue;
            }
        };
        if !solstone_core_facets::facet_links::is_folder_name(&linked) {
            skip_link_because(state, facet, &entity_dir, "entity_id_not_a_folder_name")?;
            continue;
        }
        let into = match here
            .find(&linked)
            .map_err(|error| facet_error(archive_detail(&error)))?
        {
            Some(link) => link.dir,
            None => linked.clone(),
        };
        // A folder already planned for another entity never takes these notes.
        if planned
            .get(&into)
            .is_some_and(|plan| plan.entity_id != linked)
        {
            skip_link_because(state, facet, &entity_dir, "folder_holds_another_entity")?;
            continue;
        }
        if !planned.contains_key(&into) {
            let create = match here
                .state(&into)
                .map_err(|error| facet_error(archive_detail(&error)))?
            {
                FolderState::Link(link) if link.entity_id == linked => None,
                FolderState::Absent | FolderState::Orphan => {
                    let mut fields = source_link.value().as_object().cloned().unwrap_or_default();
                    fields.insert("entity_id".to_owned(), Value::String(linked.clone()));
                    Some(fields)
                }
                _ => {
                    skip_link_because(state, facet, &entity_dir, "folder_holds_another_entity")?;
                    continue;
                }
            };
            let receiving = read_facet_entity_observations(target, facet, &into)
                .map_err(|error| facet_error(archive_detail(&error)))?;
            let rows = match &receiving {
                Some(text) => {
                    let path = here
                        .observations_path(&into)
                        .map_err(|error| facet_error(archive_detail(&error)))?;
                    parse_observation_file(text, ObservationParseSource::Path(&path))
                        .map_err(|error| facet_error(archive_detail(&error)))?
                        .full_rows
                }
                None => Vec::new(),
            };
            planned.insert(
                into.clone(),
                PlannedLink {
                    entity_id: linked.clone(),
                    changed: create.is_some(),
                    create,
                    rows,
                    receiving_existed: receiving.is_some(),
                },
            );
        }
        let plan = planned.get_mut(&into).expect("planned above");
        let incoming = read_facet_entity_observations(source, facet, &entity_dir)
            .map_err(|error| facet_error(archive_detail(&error)))?;
        let Some(text) = incoming else {
            continue;
        };
        let path = LinkDirs::for_facet(source, facet)
            .observations_path(&entity_dir)
            .map_err(|error| facet_error(archive_detail(&error)))?;
        let mut rows = parse_observation_file(&text, ObservationParseSource::Path(&path))
            .map_err(|error| facet_error(archive_detail(&error)))?
            .full_rows;
        if plan.receiving_existed {
            for row in &mut rows {
                if row.by.is_none() {
                    row.by = Some("import".to_owned());
                }
            }
        }
        let (folded, report) = fold_observation_rows(std::mem::take(&mut plan.rows), rows)
            .map_err(|error| facet_error(archive_detail(&error)))?;
        plan.rows = folded;
        plan.changed |= report.added > 0 || report.renumbered > 0;
    }
    for (into, plan) in planned {
        if !plan.changed {
            continue;
        }
        let create = plan.create.is_some();
        state.decision(
            "prepared",
            "facets",
            if create {
                json!({"facet": facet, "relationship": into, "create": true})
            } else {
                json!({"facet": facet, "relationship": into, "observations": true})
            },
        )?;
        if let Some(fields) = plan.create {
            let link_relative = here.link_rel(&into);
            stage_json_file(state, &link_relative, &Value::Object(fields))?;
            state.facet_units.insert(link_relative, PublishUnit::File);
        }
        if !plan.rows.is_empty() {
            let relative = here.observations_rel(&into);
            stage_bytes(
                state,
                &relative,
                serialize_observation_rows(&plan.rows).as_bytes(),
            )?;
            state.facet_units.insert(relative, PublishUnit::File);
        }
        state.decision(
            "committed",
            "facets",
            json!({"facet": facet, "relationship": into}),
        )?;
        state.writes += 1;
    }
    Ok(())
}

/// What an imported facet link to `entity_id` becomes.
enum LinkGate {
    /// The id is live here, new, or held for the owner: imported as it is.
    /// An id shared with this journal is read as the same entity.
    Keep,
    /// The import matched the archive's entity by name to this live one,
    /// under another id.
    Remap(String),
    /// Not imported, and why. The id is merged or deleted here, with nothing
    /// it could point to: a link would sit where nothing lists it. Or it's
    /// another entity's here, which would take the link as its own.
    Skip(&'static str),
}

fn link_gate(
    target: &Path,
    state: &MergeState,
    facet: &str,
    entity_id: &str,
) -> Result<LinkGate, ImportSourcesError> {
    // The archive's entity went into a live one here, so its links do too,
    // whatever this journal holds under the archive's id.
    let resolved = state
        .entity_dispositions
        .iter()
        .find(|disposition| disposition.source_id == entity_id)
        .and_then(|disposition| disposition.target_id.clone());
    match resolved {
        Some(resolved) if resolved != entity_id => return Ok(LinkGate::Remap(resolved)),
        None if state.ids_apart.contains(entity_id) => return Ok(LinkGate::Skip("entity_unclear")),
        _ => {}
    }
    let retired = solstone_core_entity::retired_state(target, entity_id).map_err(|detail| {
        ImportSourcesError::FacetMerge {
            facet: facet.to_owned(),
            detail: detail.into(),
        }
    })?;
    Ok(if retired.is_none() {
        LinkGate::Keep
    } else {
        LinkGate::Skip("entity_retired")
    })
}

fn skip_link_because(
    state: &mut MergeState,
    facet: &str,
    entity_dir: &str,
    reason: &str,
) -> Result<(), ImportSourcesError> {
    state.decision(
        "prepared",
        "facets",
        json!({"facet": facet, "relationship": entity_dir, "skipped": reason}),
    )?;
    state.summary.entity_links_skipped += 1;
    Ok(())
}

/// Apply the link gate to a facet copied whole into staging: a link to an
/// entity matched by name to another id here is repointed at it, a link to a
/// merged or deleted id with no match is left out with its folder, and a
/// second link to one entity is left out.
fn gate_staged_facet_links(
    target: &Path,
    facet: &str,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    let staging_error = |detail: MessageDetail| ImportSourcesError::FacetMerge {
        facet: facet.to_owned(),
        detail,
    };
    let entities = join_contained(&state.staged_publish, &format!("facets/{facet}/entities"))
        .map_err(|error| staging_error(archive_detail(&error)))?;
    if !entities.is_dir() {
        return Ok(());
    }
    let (scanned, _) = solstone_core_facets::facet_links::LinkDirs::at(
        &state.staged_publish,
        &format!("facets/{facet}/entities"),
    )
    .scan()
    .map_err(|error| staging_error(archive_detail(&error)))?;
    let mut links = Vec::new();
    for link in scanned {
        let Value::Object(fields) = link.value else {
            continue;
        };
        links.push((link.dir.clone(), fields, link.entity_id));
    }
    // Every link ends in the folder named by the entity it links, and a
    // second link to one entity folds into the first, keeping its notes.
    let staged = solstone_core_facets::facet_links::LinkDirs::at(
        &state.staged_publish,
        &format!("facets/{facet}/entities"),
    );
    let mut kept = std::collections::BTreeSet::new();
    let mut gated = Vec::new();
    for (name, link, entity_id) in links {
        let gate = link_gate(target, state, facet, &entity_id)?;
        gated.push((name, link, gate));
    }
    // Links relinked in place go first and links kept as they are next, and
    // those are settled into their own folders before any other link folds
    // in, so a folder is the right entity's by the time a remap reaches it.
    gated.sort_by_key(|(name, _, gate)| match gate {
        LinkGate::Remap(to) if to == name => 0,
        LinkGate::Remap(_) => 2,
        LinkGate::Keep | LinkGate::Skip(_) => 1,
    });
    let settle_kept = |kept: &std::collections::BTreeSet<String>| {
        for entity_id in kept {
            match staged.settle(entity_id, &mut |_| Ok(())) {
                Ok(_) => {}
                // An archive's folder held by another entity's link stays as
                // it arrived; the doctor can repair it once imported.
                Err(solstone_core_facets::facet_links::LinkFolderError::NeedsRepair { .. }) => {}
                Err(error) => return Err(staging_error(archive_detail(&error))),
            }
        }
        Ok(())
    };
    let mut settled = false;
    for (name, mut link, gate) in gated {
        if !settled && matches!(&gate, LinkGate::Remap(to) if *to != name) {
            settle_kept(&kept)?;
            settled = true;
        }
        match gate {
            LinkGate::Keep => {
                kept.insert(
                    link.get("entity_id")
                        .and_then(Value::as_str)
                        .filter(|id| !id.is_empty())
                        .map_or_else(|| name.clone(), str::to_owned),
                );
            }
            LinkGate::Remap(to) if to == name => {
                link.insert("entity_id".to_owned(), Value::String(to.clone()));
                fs::write(
                    staged
                        .link_path(&name)
                        .map_err(|error| staging_error(archive_detail(&error)))?,
                    serde_json::to_vec_pretty(&Value::Object(link)).expect("Value serializes"),
                )
                .map_err(|error| staging_error(archive_detail(&error)))?;
                kept.insert(to);
            }
            LinkGate::Remap(to) => {
                match staged.take_in(
                    &to,
                    &staged,
                    &name,
                    solstone_core_facets::facet_links::LinkFieldPolicy::Merge,
                    &mut |_| Ok(()),
                ) {
                    Ok(_) => {
                        fs::remove_dir_all(entities.join(&name))
                            .map_err(|error| staging_error(archive_detail(&error)))?;
                        kept.insert(to);
                    }
                    // The folder stays as it arrived, notes and all; the
                    // doctor can fold it once imported.
                    Err(solstone_core_facets::facet_links::LinkFolderError::NeedsRepair {
                        ..
                    }) => {}
                    Err(error) => return Err(staging_error(archive_detail(&error))),
                }
            }
            LinkGate::Skip(reason) => {
                fs::remove_dir_all(entities.join(&name))
                    .map_err(|error| staging_error(archive_detail(&error)))?;
                skip_link_because(state, facet, &name, reason)?;
            }
        }
    }
    settle_kept(&kept)?;
    Ok(())
}

fn merge_facet_content(
    source_facet: &Path,
    _target_facet: &Path,
    source: &Path,
    target: &Path,
    facet: &str,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    // Read once, and only when an activity or experience day comes in.
    let mut facet_id = None;
    for relative in ["activities", "experiences", "logs", "news"] {
        let source_dir = source_facet.join(relative);
        if !source_dir.is_dir() {
            continue;
        }
        for file in sorted_files_recursive(&source_dir)? {
            let relative_file = file
                .strip_prefix(&source_dir)
                .expect("under source")
                .to_string_lossy()
                .replace('\\', "/");
            let source_contents = match relative {
                "activities" => read_activity_file(source, facet, &relative_file),
                "experiences" => read_experience_file(source, facet, &relative_file),
                "logs" => read_log_file(source, facet, &relative_file),
                "news" => read_news_file(source, facet, &relative_file),
                _ => unreachable!(),
            }
            .map_err(|error| ImportSourcesError::FacetMerge {
                facet: facet.to_owned(),
                detail: archive_detail(&error),
            })?
            .unwrap_or_default();
            let source_contents = if matches!(relative, "activities" | "experiences")
                && is_activity_day(&relative_file)
            {
                if facet_id.is_none() {
                    facet_id = Some(target_facet_id(target, facet)?);
                }
                stamp_activity_rows(
                    &source_contents,
                    facet_id.as_ref().and_then(Option::as_deref),
                )
            } else {
                source_contents
            };
            let target_contents = match relative {
                "activities" => read_activity_file(target, facet, &relative_file),
                "experiences" => read_experience_file(target, facet, &relative_file),
                "logs" => read_log_file(target, facet, &relative_file),
                "news" => read_news_file(target, facet, &relative_file),
                _ => unreachable!(),
            }
            .map_err(|error| ImportSourcesError::FacetMerge {
                facet: facet.to_owned(),
                detail: archive_detail(&error),
            })?;
            let merged = match (relative, target_contents.as_deref()) {
                ("news", Some(_)) => continue, // Target markdown is authoritative.
                ("logs", Some(existing)) => dedupe_lines(existing, &source_contents),
                ("activities" | "experiences", Some(existing))
                    if relative_file.ends_with(".jsonl") =>
                {
                    dedupe_jsonl(existing, &source_contents)
                }
                (_, Some(_)) => continue, // Nested activity bytes are create-only.
                (_, None) => source_contents,
            };
            if target_contents.as_ref() == Some(&merged) {
                continue;
            }
            state.decision(
                "prepared",
                "facets",
                json!({"facet": facet, "file": relative_file}),
            )?;
            let staged_relative = format!("facets/{facet}/{relative}/{relative_file}");
            stage_bytes(state, &staged_relative, merged.as_bytes())?;
            state.facet_units.insert(staged_relative, PublishUnit::File);
            state.decision(
                "committed",
                "facets",
                json!({"facet": facet, "file": relative_file}),
            )?;
            state.writes += 1;
        }
    }
    Ok(())
}

/// The id facet `facet` has in this journal: `None` when its declaration has
/// no well-formed id, is missing or is damaged. An unreadable declaration
/// stops the import, since rows can't be given an id that can't be read.
fn target_facet_id(target: &Path, facet: &str) -> Result<Option<String>, ImportSourcesError> {
    use solstone_core_facets::DestinationObservation;
    match solstone_core_facets::observe_facet_destination(target, facet) {
        Ok(DestinationObservation::Ready { id, .. }) => Ok(Some(id)),
        Ok(DestinationObservation::Unreadable(detail)) => Err(ImportSourcesError::FacetMerge {
            facet: facet.to_owned(),
            detail: detail.into(),
        }),
        Ok(_) => Ok(None),
        Err(error) => Err(ImportSourcesError::FacetMerge {
            facet: facet.to_owned(),
            detail: archive_detail(&error),
        }),
    }
}

/// An activity day file, `<YYYYMMDD>.jsonl` directly under `activities/`.
fn is_activity_day(relative_file: &str) -> bool {
    relative_file
        .strip_suffix(".jsonl")
        .is_some_and(solstone_core_journal_io::is_day_key)
}

/// Give every activity row that names its facet the id that facet has in this
/// journal, or no id when it has none, so imported rows stay editable. A line
/// that isn't a JSON object passes through byte for byte.
fn stamp_activity_rows(text: &str, facet_id: Option<&str>) -> String {
    let mut stamped = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let row = match serde_json::from_str::<Value>(body) {
            Ok(Value::Object(row)) if row.contains_key("destination_id") => row,
            _ => {
                stamped.push_str(line);
                continue;
            }
        };
        if row.get("destination_id").and_then(Value::as_str) == facet_id {
            stamped.push_str(line);
            continue;
        }
        let mut row = row;
        match facet_id {
            Some(id) => {
                row.insert("destination_id".to_owned(), Value::String(id.to_owned()));
            }
            None => {
                row.remove("destination_id");
            }
        }
        stamped.push_str(&serde_json::to_string(&Value::Object(row)).expect("Value serializes"));
        stamped.push_str(&line[body.len()..]);
    }
    stamped
}

/// Stamp the activity and experience day files of a facet the import creates.
fn stamp_staged_activity_days(
    state: &MergeState,
    facet: &str,
    facet_id: Option<&str>,
) -> Result<(), ImportSourcesError> {
    let staging_error = |detail: MessageDetail| ImportSourcesError::FacetMerge {
        facet: facet.to_owned(),
        detail,
    };
    for subdir in ["activities", "experiences"] {
        let dir = join_contained(&state.staged_publish, &format!("facets/{facet}/{subdir}"))
            .map_err(|error| staging_error(archive_detail(&error)))?;
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir).map_err(|error| staging_error(archive_detail(&error)))? {
            let entry = entry.map_err(|error| staging_error(archive_detail(&error)))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) || !is_activity_day(&name) {
                continue;
            }
            let bytes =
                fs::read(entry.path()).map_err(|error| staging_error(archive_detail(&error)))?;
            // Bytes that aren't text are copied as they came.
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            let stamped = stamp_activity_rows(&text, facet_id);
            if stamped != text {
                fs::write(entry.path(), stamped)
                    .map_err(|error| staging_error(archive_detail(&error)))?;
            }
        }
    }
    Ok(())
}

fn stage_imports(
    source: &Path,
    target: &Path,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    let imports = source.join("imports");
    if !imports.is_dir() {
        return Ok(());
    }
    for source_import in sorted_dirs(&imports).map_err(|error| ImportSourcesError::ImportMerge {
        path: imports.clone(),
        detail: archive_detail(&error),
    })? {
        let name = file_name(&source_import)?;
        // Another journal's unfinished run means nothing here.
        if body_sources().any(|source| name == format!(".{source}-run")) {
            continue;
        }
        let destination = target.join("imports").join(&name);
        if fs::symlink_metadata(&destination).is_ok() {
            state.summary.imports_skipped += 1;
            continue;
        }
        let relative = format!("imports/{name}");
        state.decision("prepared", "imports", json!({"destination": relative}))?;
        stage_tree(state, &source_import, &relative, |error| {
            ImportSourcesError::ImportMerge {
                path: destination.clone(),
                detail: archive_detail(&error),
            }
        })?;
        follow_moved_segments(state, &relative).map_err(|error| {
            ImportSourcesError::ImportMerge {
                path: destination.clone(),
                detail: archive_detail(&error),
            }
        })?;
        state.decision("committed", "imports", json!({"destination": relative}))?;
        state.summary.imports_copied += 1;
        state.writes += 1;
        state.import_units.insert(relative, PublishUnit::Tree);
    }
    stage_body_zones(&imports, target, state)
}

/// The archive's segments that sit under another name here: by day, stream and
/// the name they arrived with.
type MovedSegments = BTreeMap<(String, String, String), String>;

/// The records an import's undo reads its segments from. Anything else in the
/// folder can be the owner's own file.
const IMPORT_RECORDS: [&str; 4] = [
    "imported.json",
    "manifest.json",
    "content_manifest.jsonl",
    "audio-import.json",
];

/// The fields of those records that hold the paths of files an import made.
/// A path anywhere else can be the owner's own words.
const PATH_FIELDS: [&str; 3] = ["all_created_files", "files_created", "file_path"];

/// Name each moved segment where it is now in an import's staged records. Under
/// its old name it would be the segment this journal already had there, and
/// undoing the import would take that one.
fn follow_moved_segments(state: &MergeState, relative: &str) -> io::Result<()> {
    if state.moved.is_empty() {
        return Ok(());
    }
    // A row that names no stream means the one its import writes to.
    let id = relative.trim_start_matches("imports/");
    let source = solstone_core_import::import_trash::source_of(&state.staged_publish, id);
    let own = format!("import.{source}");
    for name in IMPORT_RECORDS {
        let path = state.staged_publish.join(relative).join(name);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        // Bytes that aren't text are copied as they came.
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        let mut changed = false;
        let mut follow = |text: &str, pretty: bool| {
            let mut value = serde_json::from_str::<Value>(text).ok()?;
            if !follow_moved(&mut value, &state.moved, &own) {
                return None;
            }
            changed = true;
            Some(if pretty {
                format!("{value:#}\n")
            } else {
                value.to_string()
            })
        };
        let text = if name.ends_with(".jsonl") {
            text.split('\n')
                .map(|line| follow(line, false).unwrap_or_else(|| line.to_owned()))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            follow(&text, true).unwrap_or(text)
        };
        if changed {
            fs::write(&path, text)?;
        }
    }
    Ok(())
}

fn follow_moved(value: &mut Value, moved: &MovedSegments, own: &str) -> bool {
    let mut changed = false;
    match value {
        Value::Array(items) => {
            for item in items {
                changed |= follow_moved(item, moved, own);
            }
        }
        Value::Object(fields) => {
            let field = |name: &str| fields.get(name).and_then(Value::as_str);
            let landed = field("day").and_then(|day| {
                let (name, key) = ["segment", "key"]
                    .into_iter()
                    .find_map(|name| Some((name, field(name)?)))?;
                let stream = field("stream").unwrap_or(own);
                let place = (day.to_owned(), stream.to_owned(), key.to_owned());
                Some((name, moved.get(&place)?.clone()))
            });
            if let Some((name, landed)) = landed {
                fields.insert(name.to_owned(), Value::String(landed));
                changed = true;
            }
            for (name, item) in fields.iter_mut() {
                changed |= if PATH_FIELDS.contains(&name.as_str()) {
                    follow_moved_paths(item, moved)
                } else {
                    follow_moved(item, moved, own)
                };
            }
        }
        _ => {}
    }
    changed
}

/// A created file's path, or a list of them: `<day>/<stream>/<segment>/<file>`.
fn follow_moved_paths(value: &mut Value, moved: &MovedSegments) -> bool {
    match value {
        Value::Array(items) => items.iter_mut().fold(false, |changed, item| {
            follow_moved_paths(item, moved) | changed
        }),
        Value::String(text) => {
            let mut parts: Vec<String> = text.split('/').map(str::to_owned).collect();
            for at in 2..parts.len() {
                let place = (
                    parts[at - 2].clone(),
                    parts[at - 1].clone(),
                    parts[at].clone(),
                );
                if let Some(landed) = moved.get(&place) {
                    parts[at].clone_from(landed);
                    *text = parts.join("/");
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

/// The sources whose windows sit in `import.<source>` and whose fixed zone is
/// kept in `imports/.<source>-zone.json`.
fn body_sources() -> impl Iterator<Item = &'static str> {
    solstone_core_format::content::body_records::BODY_RECORD_STREAMS
        .iter()
        .filter_map(|stream| stream.strip_prefix("import."))
        .chain(std::iter::once("strava"))
}

fn zone_named(bytes: &[u8]) -> Option<String> {
    serde_json::from_slice::<Value>(bytes)
        .ok()?
        .get("zone")?
        .as_str()
        .map(str::to_owned)
}

/// A body source's windows read on the zone that placed them, so a merged
/// journal needs it. A target with none takes the archive's; one with another
/// keeps its own, and the summary says how much came in on the other clock.
fn stage_body_zones(
    imports: &Path,
    target: &Path,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    for source in body_sources() {
        let name = format!(".{source}-zone.json");
        let source_file = imports.join(&name);
        if !fs::symlink_metadata(&source_file).is_ok_and(|metadata| metadata.is_file()) {
            continue;
        }
        let import_error = |path: PathBuf, error: io::Error| ImportSourcesError::ImportMerge {
            path,
            detail: archive_detail(&error),
        };
        let bytes =
            fs::read(&source_file).map_err(|error| import_error(source_file.clone(), error))?;
        let destination = target.join("imports").join(&name);
        match fs::read(&destination) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let relative = format!("imports/{name}");
                stage_bytes(state, &relative, &bytes)?;
                state.import_units.insert(relative, PublishUnit::NewFile);
            }
            Err(error) => return Err(import_error(destination, error)),
            // Only two zones this can name can differ.
            Ok(held) => {
                let differs = matches!(
                    (zone_named(&held), zone_named(&bytes)),
                    (Some(held), Some(arriving)) if held != arriving
                );
                let covered = if differs {
                    body_seconds_staged(state, source)
                } else {
                    0
                };
                if covered > 0 {
                    state.summary.body_zones_differ.push(BodyZoneDiffers {
                        source: solstone_core_format::content::body_records::source_words(source)
                            .to_owned(),
                        hours: covered.unsigned_abs() / 3600,
                    });
                }
            }
        }
    }
    Ok(())
}

/// How many seconds of the clock `source`'s body windows in this merge cover,
/// each counted once however many windows hold it. A whole-day window holds
/// dated rows with no time, so it covers none.
fn body_seconds_staged(state: &MergeState, source: &str) -> i64 {
    let stream = format!("import.{source}");
    let mut spans = state
        .chronicle_units
        .keys()
        .filter_map(|relative| {
            let mut parts = relative.split('/');
            let (Some("chronicle"), Some(day), Some(found), Some(key)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return None;
            };
            if found != stream {
                return None;
            }
            let staged = join_contained(&state.staged_publish, relative).ok()?;
            if !solstone_core_segment::is_body_only_dir(&stream, &staged) {
                return None;
            }
            window_span(day, key)
        })
        .collect::<Vec<_>>();
    spans.sort_unstable();
    let mut covered = 0;
    let mut reached = i64::MIN;
    for (start, end) in spans {
        let from = start.max(reached);
        if end > from {
            covered += end - from;
            reached = end;
        }
    }
    covered
}

/// The stretch of the clock a window's key names, in seconds. `None` for a key
/// that names no stretch, and for a whole-day window. More may follow the length.
fn window_span(day: &str, key: &str) -> Option<(i64, i64)> {
    let (clock, rest) = key.split_once('_')?;
    let length = rest.split('_').next()?.parse::<i64>().ok()?;
    if length >= 86_400 {
        return None;
    }
    let time = jiff::civil::Time::strptime("%H%M%S", clock).ok()?;
    let start = jiff::tz::Offset::UTC
        .to_timestamp(
            jiff::civil::Date::strptime("%Y%m%d", day)
                .ok()?
                .to_datetime(time),
        )
        .ok()?
        .as_second();
    Some((start, start + length))
}

fn log_skipped_extras(source: &Path, state: &mut MergeState) -> Result<(), ImportSourcesError> {
    let Ok(entries) = fs::read_dir(source) else {
        return Ok(());
    };
    let mut names = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    names.sort();
    for path in names {
        let name = file_name(&path)?;
        if JOURNAL_FAMILY_ROOTS.contains(&name.as_str()) {
            continue;
        }
        // The archive's hidden body days are merged, not skipped.
        let files = if path.is_dir() {
            extra_files(&path)
                .into_iter()
                .map(|file| {
                    file.strip_prefix(source)
                        .expect("under source")
                        .to_string_lossy()
                        .replace('\\', "/")
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let skipped = files
            .iter()
            .filter(|relative| {
                !matches!(
                    relative.as_str(),
                    HIDDEN_DAYS_RELATIVE_PATH | "solstone/apps/map/places.json"
                )
            })
            .collect::<Vec<_>>();
        if skipped.is_empty() && !files.is_empty() {
            continue;
        }
        state.decision("skipped", "extra", json!({"path": name}))?;
        for relative in skipped {
            state.decision("skipped", "extra", json!({"path": relative}))?;
        }
    }
    Ok(())
}

fn stage_tree(
    state: &MergeState,
    source: &Path,
    relative: &str,
    map_error: impl FnOnce(io::Error) -> ImportSourcesError,
) -> Result<(), ImportSourcesError> {
    stage_tree_inner(state, source, relative).map_err(map_error)
}

fn stage_tree_inner(state: &MergeState, source: &Path, relative: &str) -> io::Result<()> {
    let destination = join_contained(&state.staged_publish, relative)
        .map_err(|error| io::Error::other(error.to_string()))?;
    fs::create_dir_all(&destination)?;
    copy_tree(source, &destination)
}

fn stage_json_file(
    state: &MergeState,
    relative: &str,
    value: &Value,
) -> Result<(), ImportSourcesError> {
    let bytes = serde_json::to_vec_pretty(value).expect("Value serializes");
    stage_bytes(state, relative, &bytes)
}

fn stage_bytes(state: &MergeState, relative: &str, bytes: &[u8]) -> Result<(), ImportSourcesError> {
    let path = join_contained(&state.staged_publish, relative).map_err(|error| {
        ImportSourcesError::StagingWrite {
            path: state.staged_publish.clone(),
            detail: archive_detail(&error),
        }
    })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| ImportSourcesError::StagingWrite {
            path: path.clone(),
            detail: archive_detail(&error),
        })?;
    }
    fs::write(&path, bytes).map_err(|error| ImportSourcesError::StagingWrite {
        path: path.clone(),
        detail: archive_detail(&error),
    })
}

/// The days of body data the archive's owner hid, read as strictly as this
/// journal's own: none when the archive holds no store.
fn archive_hidden_days(source: &Path) -> Result<BTreeSet<String>, ImportSourcesError> {
    let refuse = || ImportSourcesError::ImportMerge {
        path: PathBuf::from(HIDDEN_DAYS_RELATIVE_PATH),
        detail: MessageDetail::message("journal.cli.journal.archive.import.hidden.archive", []),
    };
    let path = source.join(HIDDEN_DAYS_RELATIVE_PATH);
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_HIDDEN_DAYS_BYTES as u64 => {}
        _ => return Err(refuse()),
    }
    let bytes = fs::read(&path).map_err(|_| refuse())?;
    parse_hidden_days(&bytes).ok_or_else(refuse)
}

fn target_hidden_days_refusal(target: &Path) -> ImportSourcesError {
    ImportSourcesError::ImportMerge {
        path: hidden_days_path(target),
        detail: MessageDetail::message("journal.cli.journal.archive.import.hidden.target", []),
    }
}

/// Hide here the days the archive's owner hid, just before any of its content
/// is published. Nothing undoes this: a failure or stop after it leaves the
/// days hidden, never a hidden day open, and says so
/// ([`note_days_left_hidden`]); the owner can unhide them. A retry adds them
/// again and changes nothing more.
fn hide_archive_days(
    target: &Path,
    arriving: &BTreeSet<String>,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    if arriving.is_empty() {
        return Ok(());
    }
    let (added, _search_queued) =
        merge_hidden_body_days(target, arriving).map_err(|error| match error {
            BodyHiddenError::Unreadable => target_hidden_days_refusal(target),
            error => ImportSourcesError::ImportMerge {
                path: hidden_days_path(target),
                detail: archive_detail(&error),
            },
        })?;
    if added == 0 {
        return Ok(());
    }
    state.summary.body_days_hidden = added;
    state.writes += 1;
    state.decision("committed", "body_hidden_days", json!({"added": added}))
}

/// What a merge that failed after hiding the archive's days says of them.
fn days_left_hidden_words(days: usize) -> MessageDetail {
    MessageDetail::cardinal(
        "journal.cli.journal.archive.import.hidden.warning",
        [("days", i64::try_from(days).unwrap_or(i64::MAX))],
        if days == 1 {
            "1 day of body data was hidden in the archive, so it's hidden in this journal too; you can unhide it on the body page.".to_owned()
        } else {
            format!(
                "{days} days of body data were hidden in the archive, so they're hidden in this journal too; you can unhide them on the body page."
            )
        },
        [],
    )
}

/// What `error` says, for a new [`ImportSourcesError::MergePublishFailed`] to
/// carry. That error adds its own words when shown, so one already in hand
/// gives only its detail.
fn publish_detail(error: ImportSourcesError) -> MessageDetail {
    match error {
        ImportSourcesError::MergePublishFailed { detail, .. } => detail,
        error => error.message(),
    }
}

/// `error`, saying how many of the archive's days this merge hid stay hidden.
/// The journal has changed, so the merge may have changed it.
fn note_days_left_hidden(error: ImportSourcesError, days: usize) -> ImportSourcesError {
    if days == 0 {
        return error;
    }
    ImportSourcesError::MergePublishFailed {
        detail: MessageDetail::with_details(
            "journal.cli.journal.archive.import.hidden.details",
            [
                ("detail", publish_detail(error)),
                ("warning", days_left_hidden_words(days)),
            ],
        ),
        mutation: MergeMutationState::MayHaveMutated,
    }
}

/// Validate every shared record before the first change. A new facet
/// publishes as a whole, including its original hidden names.
fn merge_archive_choices(
    source: &Path,
    target: &Path,
    state: &mut MergeState,
) -> Result<usize, ImportSourcesError> {
    use solstone_core_facets::{
        check_hidden_names_readable, hidden_names::read_hidden_names_detailed,
        merge_archived_hidden_names_locked, queue_facet_detections,
    };
    use solstone_core_location::places::{PlaceStore, store_path};
    let places =
        PlaceStore::read_strict(source).map_err(|error| ImportSourcesError::ImportMerge {
            path: store_path(source),
            detail: archive_detail(&error),
        })?;
    let mut shared = Vec::new();
    let mut created = 0;
    let facets = source.join("facets");
    if facets.is_dir() {
        for dir in sorted_dirs(&facets).map_err(|error| ImportSourcesError::FacetMerge {
            facet: "facets".into(),
            detail: archive_detail(&error),
        })? {
            let facet = file_name(&dir)?;
            let Some(names) =
                read_hidden_names_detailed(source, &facet).map_err(|(path, error)| {
                    ImportSourcesError::ImportMerge {
                        path,
                        detail: archive_detail(&error),
                    }
                })?
            else {
                continue;
            };
            if names.is_empty() {
                continue;
            }
            if target
                .join("facets")
                .join(&facet)
                .try_exists()
                .map_err(|error| ImportSourcesError::FacetMerge {
                    facet: facet.clone(),
                    detail: archive_detail(&error),
                })?
            {
                check_hidden_names_readable(target, &facet).map_err(|error| {
                    ImportSourcesError::FacetMerge {
                        facet: facet.clone(),
                        detail: archive_detail(&error),
                    }
                })?;
                shared.push(facet);
            } else {
                created += names.len();
            }
        }
    }
    let (changed, hidden) =
        PlaceStore::merge_archive_admitted(target, places).map_err(|error| {
            ImportSourcesError::ImportMerge {
                path: store_path(target),
                detail: archive_detail(&error),
            }
        })?;
    if changed > 0 {
        state.summary.places_changed = changed;
        state.summary.places_hidden = hidden;
        state.writes += 1;
        state.decision(
            "committed",
            "places",
            json!({"hidden":hidden,"changed":changed}),
        )?;
    }
    for facet in shared {
        let added = merge_archived_hidden_names_locked(source, &facet, target, &facet).map_err(
            |error| ImportSourcesError::FacetMerge {
                facet: facet.clone(),
                detail: archive_detail(&error),
            },
        )?;
        let queued = queue_facet_detections(target, &facet);
        if added > 0 {
            state.summary.names_hidden += added;
            state.writes += 1;
            state.decision(
                "committed",
                "hidden_names",
                json!({"facet":facet,"added":added,"search_queued":queued}),
            )?;
        }
    }
    Ok(created)
}

/// Stage and publish what the archive brings. The archive's hidden body days
/// are read first, with this journal's, and either one damaged stops the
/// import before anything is written. Segments and raw imports are new
/// directories: they are staged and published first with live-name exclusion, and one
/// whose destination appeared in between stops the import. Just before they
/// publish, after every check that can stop the import with nothing changed,
/// the archive's hidden days are hidden here, and they stay hidden whatever
/// happens after. Entities and
/// facets are then staged and published under one hold of the facet trust
/// lock, which takes the entity lock first, so nothing changes what staging
/// read before it is published, and a failure is undone before the lock is
/// released.
fn stage_and_publish(
    source: &Path,
    target: &Path,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    let arriving_hidden_days = archive_hidden_days(source)?;
    if read_hidden_days(target) == HiddenDays::Unreadable {
        return Err(target_hidden_days_refusal(target));
    }
    refuse_retired_facet_names(source, target)?;
    stage_segments(source, target, state)?;
    stage_imports(source, target, state)?;
    #[cfg(test)]
    run_before_publish();
    // Staging is read-only with respect to live raw sources. Admission stays
    // outermost through publication, rollback and stream-marker failure.
    let _admission =
        solstone_core_journal_io::hold_daily_location_admission(target).map_err(|error| {
            ImportSourcesError::MergePublishFailed {
                detail: archive_detail(&error),
                mutation: MergeMutationState::NotMutated,
            }
        })?;
    let chronicle_units = state.chronicle_units.clone();
    let import_units = state.import_units.clone();
    let not_mutated = |error: io::Error| ImportSourcesError::MergePublishFailed {
        detail: archive_detail(&error),
        mutation: MergeMutationState::NotMutated,
    };
    let reserve = undo_reserve_size(target, state).map_err(not_mutated)?;
    // Each segment's root, at most one shared ancestor witness per segment,
    // the reserve, and as much again for publication's own transient use.
    raise_open_file_limit(2 * (chronicle_units.len() + reserve));
    state.undo_reserve = UndoReserve::hold(target, reserve).map_err(not_mutated)?;
    publish_staged(
        source,
        target,
        state,
        &chronicle_units,
        &import_units,
        &arriving_hidden_days,
    )
    .map_err(|error| {
        let error = note_days_left_hidden(error, state.summary.body_days_hidden);
        if state.summary.places_hidden == 0 && state.summary.names_hidden == 0 {
            if state.summary.places_changed > 0 {
                return ImportSourcesError::MergePublishFailed {
                    detail: publish_detail(error),
                    mutation: MergeMutationState::MayHaveMutated,
                };
            }
            return error;
        }
        ImportSourcesError::MergePublishFailed {
            detail: MessageDetail::with_details(
                "journal.cli.journal.archive.import.hidden.details",
                [
                    ("detail", publish_detail(error)),
                    (
                        "warning",
                        MessageDetail::message(
                            "journal.cli.journal.archive.import.hidden.partial",
                            [],
                        ),
                    ),
                ],
            ),
            mutation: MergeMutationState::MayHaveMutated,
        }
    })
}

/// Publish what was staged, after the archive's hidden days are hidden here.
fn publish_staged(
    source: &Path,
    target: &Path,
    state: &mut MergeState,
    chronicle_units: &PublishUnits,
    import_units: &PublishUnits,
    arriving_hidden_days: &BTreeSet<String>,
) -> Result<(), ImportSourcesError> {
    let facet_lock = match hold_facet_trust_lock(target) {
        Ok(lock) => lock,
        Err(error) => {
            let error = ImportSourcesError::FacetMerge {
                facet: "lock".to_owned(),
                detail: archive_detail(&error),
            };
            return Err(abandon(target, state, error));
        }
    };
    refuse_retired_facet_names(source, target)?;
    let created = merge_archive_choices(source, target, state)?;
    hide_archive_days(target, arriving_hidden_days, state)?;
    #[cfg(test)]
    run_after_hidden_days();
    if let Err(error) = publish_units(target, state, chronicle_units)
        .and_then(|()| publish_units(target, state, import_units))
    {
        return Err(abort_publish(target, state, error, || {}));
    }
    {
        if let Err(error) =
            stage_entities(source, target, state).and_then(|()| stage_facets(source, target, state))
        {
            drop(facet_lock);
            return Err(abandon(target, state, error));
        }
        #[cfg(test)]
        run_while_locked();
        if let Err(error) = publish_owned_files(target, state) {
            return Err(abort_publish(target, state, error, || drop(facet_lock)));
        }
    }
    drop(facet_lock);
    state.summary.names_hidden += created;
    touch_stream_markers(target, state)
}

/// Mark every day this merge brought something to: the days it placed a segment
/// in, and the days of segments an earlier run placed and was stopped before
/// marking.
fn touch_stream_markers(target: &Path, state: &MergeState) -> Result<(), ImportSourcesError> {
    let mut days = state
        .chronicle_units
        .keys()
        .filter_map(|relative| chronicle_day(relative))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    days.extend(days_left_unmarked(target, state));
    let mut marker_failures = Vec::new();
    for day in days {
        if let Err(error) = touch_stream_health_marker(target, &day) {
            marker_failures.push(
                solstone_core_journal_io::cli_diagnostics::atomic_message(&error).context_with(
                    "journal.cli.journal.archive.import.marker.day",
                    [("day", &(day))],
                ),
            );
        }
    }
    if !marker_failures.is_empty() {
        return Err(ImportSourcesError::MergePublishFailed {
            detail: MessageDetail::joined(marker_failures, "; ")
                .context_with("journal.cli.journal.archive.import.marker", []),
            mutation: MergeMutationState::MayHaveMutated,
        });
    }
    Ok(())
}

/// The days of segments already here that some run placed and didn't get to
/// mark. A run's log names each segment it brought, and how far the day's marker
/// had moved when it placed it. A day with no marker, or one still where a run
/// found it, was never marked for that run. A segment no log names was never a
/// merge's, so its day is left alone.
fn days_left_unmarked(target: &Path, state: &MergeState) -> BTreeSet<String> {
    let mut placed_at = BTreeMap::<String, BTreeSet<Option<u64>>>::new();
    if state.held.is_empty() {
        return BTreeSet::new();
    }
    let runs = state
        .decision_log_path
        .ancestors()
        .nth(2)
        .expect("a run's log is in its folder under the runs");
    for run in folders(runs, &mut Vec::new()) {
        // One that can't be read names nothing. Another run's log mustn't fail
        // this merge.
        let _ = read_decisions(&run, |row| {
            let detail = &row["detail"];
            if let Some(relative) = detail["destination"].as_str()
                && state.held.contains(relative)
                && let Some(day) = chronicle_day(relative)
            {
                let found = placed_at
                    .entry(day.to_owned())
                    .or_insert_with(|| BTreeSet::from([Some(0)]));
                if row["state"] == PLACING {
                    found.insert(detail["marker_generation"].as_u64());
                }
            }
        });
    }
    placed_at.retain(|day, found| found.contains(&marker_generation(target, day)));
    placed_at.into_keys().collect()
}

/// How far a day's stream marker has moved: 0 with none, `None` when it can't be
/// read. The marker's own reader sets a damaged one aside, and this runs once a
/// segment, so it only looks.
fn marker_generation(target: &Path, day: &str) -> Option<u64> {
    match fs::read(health_marker_path(target, day, HealthMarkerKind::Stream)) {
        Ok(bytes) if bytes.is_empty() => Some(0),
        Ok(bytes) => serde_json::from_slice::<HealthMarker>(&bytes)
            .ok()
            .map(|marker| marker.generation),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Some(0),
        Err(_) => None,
    }
}

/// The day a path under the journal's `chronicle` is in.
fn chronicle_day(relative: &str) -> Option<&str> {
    let mut components = relative.split('/');
    match (components.next(), components.next()) {
        (Some("chronicle"), Some(day)) if is_day_key(day) => Some(day),
        _ => None,
    }
}

fn publish_owned_files(target: &Path, state: &mut MergeState) -> Result<(), ImportSourcesError> {
    let entity_units = state.entity_units.clone();
    let facet_units = state.facet_units.clone();
    // Set before publishing: a failure partway still runs post-change entity
    // notification on undo, which is harmless if nothing was written.
    state.published_entity_json = !entity_units.is_empty();
    publish_units(target, state, &entity_units)?;
    if state.published_entity_json {
        notify_entity_change(target).map_err(|error| ImportSourcesError::MergePublishFailed {
            detail: archive_detail(&error),
            mutation: MergeMutationState::MayHaveMutated,
        })?;
    }
    publish_pending_ambiguities(target, state)?;
    publish_units(target, state, &facet_units)
}

/// A failure before the entity and facet files publish: undo the directories
/// already published and report the failure as it was, or with what the undo
/// couldn't restore.
fn abandon(target: &Path, state: &mut MergeState, error: ImportSourcesError) -> ImportSourcesError {
    if state.published.is_empty() {
        return error;
    }
    let undo_failures = undo_publish(target, state, || {});
    if undo_failures.is_empty() {
        // Nothing is left to restore, so nothing is left for an operator.
        let _ = fs::remove_dir_all(&state.publish_undo);
        return error;
    }
    ImportSourcesError::MergePublishFailed {
        detail: undo_error(error, undo_failures),
        mutation: MergeMutationState::MayHaveMutated,
    }
}

fn create_publish_undo(state: &MergeState) -> Result<(), ImportSourcesError> {
    fs::create_dir_all(&state.publish_undo).map_err(|error| ImportSourcesError::StagingWrite {
        path: state.publish_undo.clone(),
        detail: archive_detail(&error),
    })
}

fn abort_publish(
    target: &Path,
    state: &mut MergeState,
    error: ImportSourcesError,
    release_owned: impl FnOnce(),
) -> ImportSourcesError {
    let mutation = if state.published.is_empty() {
        MergeMutationState::NotMutated
    } else {
        MergeMutationState::MayHaveMutated
    };
    let undo_failures = undo_publish(target, state, release_owned);
    let detail = if undo_failures.is_empty() {
        publish_detail(error)
    } else {
        undo_error(error, undo_failures)
    };
    ImportSourcesError::MergePublishFailed { detail, mutation }
}

fn publish_units(
    target: &Path,
    state: &mut MergeState,
    units: &PublishUnits,
) -> Result<(), ImportSourcesError> {
    if !units.is_empty() {
        create_publish_undo(state)?;
    }
    for (relative, unit) in units {
        publish_one(target, state, relative, unit)?;
    }
    Ok(())
}

fn publish_one(
    target: &Path,
    state: &mut MergeState,
    relative: &str,
    unit: &PublishUnit,
) -> Result<(), ImportSourcesError> {
    let relative = relative.to_owned();
    let mutation = if state.published.is_empty() {
        MergeMutationState::NotMutated
    } else {
        MergeMutationState::MayHaveMutated
    };
    if state.published.is_empty() {
        maybe_fail_publish(0)?;
    }
    let destination = join_contained(target, &relative).map_err(|error| {
        ImportSourcesError::MergePublishFailed {
            detail: archive_detail(&error),
            mutation,
        }
    })?;
    let staged = join_contained(&state.staged_publish, &relative).map_err(|error| {
        ImportSourcesError::MergePublishFailed {
            detail: archive_detail(&error),
            mutation,
        }
    })?;
    match unit {
        PublishUnit::Tree => {
            if state.chronicle_units.contains_key(&relative) {
                reclaim_removed_key(&destination).map_err(|error| {
                    ImportSourcesError::MergePublishFailed {
                        detail: archive_detail(&error),
                        mutation,
                    }
                })?;
            }
            if fs::symlink_metadata(&destination).is_ok() {
                return Err(ImportSourcesError::MergePublishFailed {
                    detail: MessageDetail::message(
                        "journal.cli.journal.archive.import.appeared",
                        [("relative", &(relative))],
                    ),
                    mutation,
                });
            }
            // Chronicle units are always whole new segments (stage_segments).
            // Prepare persistent claim entries on the staged object, then keep
            // only outside exclusion and original directory authority at rename.
            let is_segment = state.chronicle_units.contains_key(&relative);
            let mut segment_binding = None;
            let mut live_name = None;
            publish_staged_dir(&destination, StagedDirOptions::default(), |staging| {
                record_placing(target, state, &relative, staging).map_err(io::Error::other)?;
                copy_tree(&staged, staging)?;
                #[cfg(test)]
                run_while_placing(staging);
                if is_segment {
                    let staged_claims =
                        solstone_core_segment::output_attempt::OutputClaims::discover(
                            staging,
                            LockOptions::default(),
                        )?;
                    segment_binding = Some(PublishedSegment::capture(
                        staging,
                        &destination,
                        &mut state.ancestor_witnesses,
                    )?);
                    live_name = Some(
                        solstone_core_segment::output_attempt::SegmentMutation::acquire(
                            &destination,
                            LockOptions::default(),
                        )?,
                    );
                    if fs::symlink_metadata(&destination).is_ok() {
                        return Err(io::Error::other(MessageDetail::message(
                            "journal.cli.journal.archive.import.segment.appeared",
                            [],
                        )));
                    }
                    // No processor can enter the absent live directory. The
                    // private staging claims must close before Windows rename.
                    drop(staged_claims);
                }
                Ok(())
            })
            .map_err(|error| ImportSourcesError::MergePublishFailed {
                detail: archive_detail(&error),
                mutation,
            })?;
            state.published.push(UndoRecord {
                kind: UndoKind::UnlinkNew,
                relative,
                segment_binding,
            });
            // Record the completed pivot before any fallible post-pivot check.
            // Abort must never call live bytes NotMutated or lose their undo.
            if let Some(binding) = &state.published.last().unwrap().segment_binding {
                #[cfg(all(test, feature = "full-tests"))]
                AFTER_RAW_PIVOT.with(|slot| {
                    if let Some(action) = slot.borrow_mut().take() {
                        action();
                    }
                });
                binding.revalidate(&destination).map_err(|error| {
                    ImportSourcesError::MergePublishFailed {
                        detail: archive_detail(&error),
                        mutation: MergeMutationState::MayHaveMutated,
                    }
                })?;
            }
        }
        PublishUnit::File => {
            publish_file(state, &destination, &staged, relative, mutation)?;
        }
        PublishUnit::NewFile => {
            if fs::symlink_metadata(&destination).is_ok() {
                return Err(ImportSourcesError::MergePublishFailed {
                    detail: MessageDetail::message(
                        "journal.cli.journal.archive.import.appeared",
                        [("relative", &(relative))],
                    ),
                    mutation,
                });
            }
            publish_file(state, &destination, &staged, relative, mutation)?;
        }
    }
    maybe_crash_publish(state.published.len());
    maybe_fail_publish(state.published.len())?;
    Ok(())
}

/// Write down the hidden folder about to be filled and, for a segment, how far
/// its day's marker has moved. If the run is stopped, this is what says the
/// folder is its own, and which days it never got to mark.
fn record_placing(
    target: &Path,
    state: &MergeState,
    relative: &str,
    staging: &Path,
) -> Result<(), ImportSourcesError> {
    let day = chronicle_day(relative);
    let family = relative.split('/').next().unwrap_or_default();
    state.decision(
        PLACING,
        if day.is_some() { "segments" } else { family },
        json!({
            "destination": relative,
            "staging_name": file_name(staging)?,
            "marker_generation": day.and_then(|day| marker_generation(target, day)),
        }),
    )
}

fn publish_file(
    state: &mut MergeState,
    destination: &Path,
    staged: &Path,
    relative: String,
    mutation: MergeMutationState,
) -> Result<(), ImportSourcesError> {
    match fs::symlink_metadata(destination) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let bytes =
                fs::read(staged).map_err(|error| ImportSourcesError::MergePublishFailed {
                    detail: archive_detail(&error),
                    mutation,
                })?;
            write_bytes_exclusive(
                destination,
                &bytes,
                AtomicWriteOptions { mode: Some(0o600) },
            )
            .map_err(|error| ImportSourcesError::MergePublishFailed {
                detail: archive_detail(&error),
                mutation,
            })?;
            state.published.push(UndoRecord {
                kind: UndoKind::UnlinkNew,
                relative,
                segment_binding: None,
            });
        }
        Ok(metadata) if metadata.is_file() => {
            let undo = join_contained(&state.publish_undo, &relative).map_err(|error| {
                ImportSourcesError::MergePublishFailed {
                    detail: archive_detail(&error),
                    mutation,
                }
            })?;
            if let Some(parent) = undo.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    ImportSourcesError::MergePublishFailed {
                        detail: archive_detail(&error),
                        mutation,
                    }
                })?;
            }
            fs::copy(destination, &undo).map_err(|error| {
                ImportSourcesError::MergePublishFailed {
                    detail: archive_detail(&error),
                    mutation,
                }
            })?;
            let bytes =
                fs::read(staged).map_err(|error| ImportSourcesError::MergePublishFailed {
                    detail: archive_detail(&error),
                    mutation,
                })?;
            atomic_replace(
                destination,
                &bytes,
                AtomicWriteOptions { mode: Some(0o600) },
            )
            .map_err(|error| ImportSourcesError::MergePublishFailed {
                detail: archive_detail(&error),
                mutation,
            })?;
            state.published.push(UndoRecord {
                kind: UndoKind::Restore,
                relative,
                segment_binding: None,
            });
        }
        Ok(_) => {
            return Err(ImportSourcesError::MergePublishFailed {
                detail: MessageDetail::message(
                    "journal.cli.journal.archive.import.kind",
                    [("relative", &(relative))],
                ),
                mutation,
            });
        }
        Err(error) => {
            return Err(ImportSourcesError::MergePublishFailed {
                detail: archive_detail(&error),
                mutation,
            });
        }
    }
    Ok(())
}

fn publish_pending_ambiguities(
    target: &Path,
    state: &mut MergeState,
) -> Result<(), ImportSourcesError> {
    if state.pending_ambiguities.is_empty() && state.pending_brought_in.is_empty() {
        return Ok(());
    }
    create_publish_undo(state)?;
    let mutation = if state.published.is_empty() {
        MergeMutationState::NotMutated
    } else {
        MergeMutationState::MayHaveMutated
    };
    let live = target.join("entities/ambiguities.jsonl");
    let relative = "entities/ambiguities.jsonl";
    match fs::symlink_metadata(&live) {
        Ok(metadata) if metadata.is_file() => {
            let undo = join_contained(&state.publish_undo, relative).map_err(|error| {
                ImportSourcesError::MergePublishFailed {
                    detail: archive_detail(&error),
                    mutation,
                }
            })?;
            if let Some(parent) = undo.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    ImportSourcesError::MergePublishFailed {
                        detail: archive_detail(&error),
                        mutation,
                    }
                })?;
            }
            fs::copy(&live, &undo).map_err(|error| ImportSourcesError::MergePublishFailed {
                detail: archive_detail(&error),
                mutation,
            })?;
            state.published.push(UndoRecord {
                kind: UndoKind::Restore,
                relative: relative.to_owned(),
                segment_binding: None,
            });
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            state.published.push(UndoRecord {
                kind: UndoKind::UnlinkNew,
                relative: relative.to_owned(),
                segment_binding: None,
            });
        }
        Ok(_) => {
            return Err(ImportSourcesError::MergePublishFailed {
                detail: MessageDetail::message(
                    "journal.cli.journal.archive.import.ambiguities",
                    [],
                ),
                mutation,
            });
        }
        Err(error) => {
            return Err(ImportSourcesError::MergePublishFailed {
                detail: archive_detail(&error),
                mutation,
            });
        }
    }
    // One read and one rewrite for every observation; a rewrite per
    // observation made a large archive's publication quadratic.
    record_ambiguity_observations(target, &state.pending_ambiguities)
        .and_then(|_| record_brought_in(target, &state.pending_brought_in))
        .map_err(|error| ImportSourcesError::MergePublishFailed {
            detail: archive_detail(&error),
            mutation,
        })?;
    Ok(())
}

fn undo_error(error: ImportSourcesError, failures: Vec<MessageDetail>) -> MessageDetail {
    MessageDetail::with_details(
        "journal.cli.journal.archive.import.undo",
        [
            ("detail", publish_detail(error)),
            ("failures", MessageDetail::joined(failures, "; ")),
        ],
    )
}

fn undo_publish(
    target: &Path,
    state: &mut MergeState,
    release_owned: impl FnOnce(),
) -> Vec<MessageDetail> {
    #[cfg(test)]
    maybe_drop_undo_preimages(state);
    state.undo_reserve = UndoReserve::default();
    let mut failures = Vec::new();
    let mut undone = 0_usize;
    let mut release_owned = Some(release_owned);
    // Undo entity/facet files and notify post-change observers under their
    // original trust lock, then release it before waiting for any segment
    // output attempt.
    for owned_phase in [true, false] {
        if !owned_phase {
            if state.published_entity_json
                && let Err(error) = notify_entity_change(target)
            {
                failures.push(
                    archive_detail(&error)
                        .context_with("journal.cli.journal.archive.import.undo.rewrite", []),
                );
            }
            release_owned.take().unwrap()();
            #[cfg(all(test, feature = "full-tests"))]
            BEFORE_RAW_UNDO.with(|cell| {
                if let Some(action) = cell.borrow_mut().take() {
                    action();
                }
            });
        }
        for record in state.published.iter().rev().filter(|record| {
            let owned = !state.chronicle_units.contains_key(&record.relative)
                && !state.import_units.contains_key(&record.relative);
            owned == owned_phase
        }) {
            let destination = match join_contained(target, &record.relative) {
                Ok(destination) => destination,
                Err(error) => {
                    failures.push(archive_detail(&error).context_with(
                        "journal.cli.journal.archive.import.undo.coordinate",
                        [("relative", &record.relative)],
                    ));
                    continue;
                }
            };
            if let Some(binding) = &record.segment_binding
                && let Err(error) = binding.revalidate(&destination)
            {
                failures.push(archive_detail(&error).context_with(
                    "journal.cli.journal.archive.import.undo.coordinate",
                    [("relative", &record.relative)],
                ));
                continue;
            }
            // Only chronicle trees are segment publications; entity/facet/import
            // files never enter the processing output-attempt namespace.
            let claims =
                if state.chronicle_units.contains_key(&record.relative) && destination.exists() {
                    match solstone_core_segment::output_attempt::OutputClaims::discover(
                        &destination,
                        LockOptions::default(),
                    ) {
                        Ok(claims) => Some(claims),
                        Err(error) => {
                            failures.push(archive_detail(&error).context_with(
                                "journal.cli.journal.archive.import.undo.coordinate",
                                [("relative", &record.relative)],
                            ));
                            continue;
                        }
                    }
                } else {
                    None
                };
            let mutation = match claims
                .map(|claims| claims.into_directory_mutation(&destination))
                .transpose()
            {
                Ok(commit) => commit,
                Err(error) => {
                    failures.push(archive_detail(&error).context_with(
                        "journal.cli.journal.archive.import.undo.coordinate",
                        [("relative", &record.relative)],
                    ));
                    continue;
                }
            };
            #[cfg(all(test, feature = "full-tests"))]
            AFTER_RAW_UNDO_CLAIMS.with(|slot| {
                if record.segment_binding.is_some()
                    && let Some(action) = slot.borrow_mut().take()
                {
                    action();
                }
            });
            if let Some(mutation) = &mutation
                && let Err(error) = mutation.revalidate()
            {
                failures.push(archive_detail(&error).context_with(
                    "journal.cli.journal.archive.import.undo.coordinate",
                    [("relative", &record.relative)],
                ));
                continue;
            }
            if let Some(binding) = &record.segment_binding
                && let Err(error) = binding.revalidate(&destination)
            {
                failures.push(archive_detail(&error).context_with(
                    "journal.cli.journal.archive.import.undo.coordinate",
                    [("relative", &record.relative)],
                ));
                continue;
            }
            match record.kind {
                UndoKind::UnlinkNew => {
                    let result = if destination.is_dir() {
                        fs::remove_dir_all(&destination)
                    } else {
                        fs::remove_file(&destination)
                    };
                    if let Err(error) = result {
                        failures.push(archive_detail(&error).context_with(
                            "journal.cli.journal.archive.import.undo.unlink",
                            [("relative", &record.relative)],
                        ));
                    }
                    remove_empty_parents(target, &record.relative);
                }
                UndoKind::Restore => {
                    let undo = state.publish_undo.join(&record.relative);
                    if let Err(error) = fs::rename(&undo, &destination) {
                        failures.push(archive_detail(&error).context_with(
                            "journal.cli.journal.archive.import.undo.restore",
                            [("relative", &record.relative)],
                        ));
                    }
                }
            }
            undone += 1;
            maybe_crash_undo(undone);
        }
    }
    failures
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static BEFORE_RAW_UNDO: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static AFTER_RAW_PIVOT: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static AFTER_RAW_UNDO_CLAIMS: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

fn extra_files(path: &Path) -> Vec<PathBuf> {
    let mut output = Vec::new();
    fn visit(current: &Path, output: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(current) else {
            return;
        };
        for entry in entries.filter_map(Result::ok) {
            let ty = entry.file_type().ok();
            if ty.as_ref().is_some_and(std::fs::FileType::is_dir) {
                visit(&entry.path(), output);
            } else if ty.as_ref().is_some_and(std::fs::FileType::is_file) {
                output.push(entry.path());
            }
        }
    }
    visit(path, &mut output);
    output.sort();
    output
}

fn remove_empty_parents(target: &Path, relative: &str) {
    let mut current = target.join(relative);
    while let Some(parent) = current.parent() {
        if parent == target {
            break;
        }
        if fs::remove_dir(parent).is_err() {
            break;
        }
        current = parent.to_path_buf();
    }
}

fn archive_detail<E: std::fmt::Display + std::any::Any>(error: &E) -> MessageDetail {
    let cause = error as &dyn std::any::Any;
    if let Some(error) = cause.downcast_ref::<ImportSourcesError>() {
        return error.message();
    }
    if let Some(error) = cause.downcast_ref::<io::Error>() {
        if let Some(archive) = error
            .get_ref()
            .and_then(|cause| cause.downcast_ref::<ImportSourcesError>())
        {
            return archive.message();
        }
        return solstone_core_segment::output_attempt::claim_detail(error);
    }
    if let Some(error) = cause.downcast_ref::<solstone_core_journal_io::AtomicWriteError>() {
        return solstone_core_journal_io::cli_diagnostics::atomic_message(error);
    }
    if let Some(error) = cause.downcast_ref::<solstone_core_journal_io::PathError>() {
        return solstone_core_journal_io::cli_diagnostics::path_message(error);
    }
    if let Some(error) = cause.downcast_ref::<LockError>() {
        return solstone_core_journal_io::cli_diagnostics::lock_message(error);
    }
    error.to_string().into()
}

fn join_contained(root: &Path, relative: &str) -> Result<PathBuf, ImportSourcesError> {
    contained_path(root, relative).map_err(|error| ImportSourcesError::StagingWrite {
        path: root.to_path_buf(),
        detail: archive_detail(&error),
    })
}

/// What a segment key in the target journal holds, for placing an archive
/// segment there. Planning only reads; the tombstone gives way at publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum KeyState {
    /// Nothing is there.
    Free,
    /// The owner removed the segment and only its tombstone stands: the key is
    /// free again for what arrives.
    Removed,
    /// Something live is there.
    Live,
    /// A removal is part-way through (a staged sibling, an occupied marker, or
    /// a tombstone beside other files).
    Removing,
}

fn key_state(path: &Path) -> Result<KeyState, ImportSourcesError> {
    let io = |detail: MessageDetail| ImportSourcesError::SegmentMerge {
        path: path.to_path_buf(),
        detail,
    };
    match solstone_core_segment::owner_deletion_state(path)
        .map_err(|error| io(archive_detail(&error)))?
    {
        solstone_core_segment::OwnerDeletionState::Live => {
            Ok(if fs::symlink_metadata(path).is_ok() {
                KeyState::Live
            } else {
                KeyState::Free
            })
        }
        solstone_core_segment::OwnerDeletionState::Deleted => {
            let mut entries = fs::read_dir(path).map_err(|error| io(archive_detail(&error)))?;
            let only_tombstone = match (entries.next(), entries.next()) {
                (Some(entry), None) => {
                    entry
                        .map_err(|error| io(archive_detail(&error)))?
                        .file_name()
                        == "tombstone.json"
                }
                _ => false,
            };
            Ok(if only_tombstone {
                KeyState::Removed
            } else {
                KeyState::Removing
            })
        }
        solstone_core_segment::OwnerDeletionState::Staged
        | solstone_core_segment::OwnerDeletionState::Occupied => Ok(KeyState::Removing),
    }
}

/// At publication, a removed key's tombstone gives way to the archive segment
/// arriving there, and its emptied folder makes room for the staged pivot. A
/// removal in progress, or anything written into the folder meanwhile, stays
/// and the publication refuses as for any occupied name.
fn reclaim_removed_key(destination: &Path) -> io::Result<()> {
    if key_state(destination).map_err(io::Error::other)? != KeyState::Removed {
        return Ok(());
    }
    if solstone_core_segment::reclaim_for_arrival(destination).map_err(io::Error::other)?
        == solstone_core_segment::Arrival::Reclaimed
    {
        // `remove_dir` takes only an empty folder.
        fs::remove_dir(destination)?;
    }
    Ok(())
}

fn segment_relative_for(day: &str, segment: &Segment, identity: RecordIdentity<'_>) -> String {
    match segment.stream() {
        StreamLocation::Direct => format!("chronicle/{day}/{}", identity.name),
        StreamLocation::Named(_) => {
            format!("chronicle/{day}/{}/{}", identity.stream, identity.name)
        }
    }
}

#[cfg(test)]
thread_local! {
    static PUBLISH_CRASH_AFTER: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    static PUBLISH_FAIL_AFTER: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    static UNDO_CRASH_AFTER: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    static UNDO_DROP_PREIMAGES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EXTRACTION_CLEANUP_FAIL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EXTRACT_CLEANUP_FAIL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BEFORE_PUBLISH: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static WHILE_LOCKED: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static AFTER_HIDDEN_DAYS: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static WHILE_PLACING: std::cell::RefCell<Option<PlacingHook>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
type PlacingHook = Box<dyn FnOnce(&Path)>;

/// Run `action` once, on the first hidden folder a merge has filled and not yet
/// placed.
#[cfg(test)]
pub fn inject_while_placing(action: Option<PlacingHook>) {
    WHILE_PLACING.with(|cell| *cell.borrow_mut() = action);
}

#[cfg(test)]
fn run_while_placing(staging: &Path) {
    if let Some(action) = WHILE_PLACING.with(|cell| cell.borrow_mut().take()) {
        action(staging);
    }
}

/// Run `action` once, after segments and imports are staged and before they
/// are published.
#[cfg(test)]
pub fn inject_before_publish(action: Option<Box<dyn FnOnce()>>) {
    BEFORE_PUBLISH.with(|cell| *cell.borrow_mut() = action);
}

/// Run `action` once, after entities and facets are staged and before they
/// are published, with the import's locks held.
#[cfg(test)]
pub fn inject_while_locked(action: Option<Box<dyn FnOnce()>>) {
    WHILE_LOCKED.with(|cell| *cell.borrow_mut() = action);
}

#[cfg(test)]
fn run_while_locked() {
    if let Some(action) = WHILE_LOCKED.with(|cell| cell.borrow_mut().take()) {
        action();
    }
}

/// Run `action` once, after the archive's hidden body days are hidden here
/// and before anything of the archive is published.
#[cfg(test)]
pub fn inject_after_hidden_days(action: Option<Box<dyn FnOnce()>>) {
    AFTER_HIDDEN_DAYS.with(|cell| *cell.borrow_mut() = action);
}

#[cfg(test)]
fn run_after_hidden_days() {
    if let Some(action) = AFTER_HIDDEN_DAYS.with(|cell| cell.borrow_mut().take()) {
        action();
    }
}

#[cfg(test)]
fn run_before_publish() {
    if let Some(action) = BEFORE_PUBLISH.with(|cell| cell.borrow_mut().take()) {
        action();
    }
}

#[cfg(test)]
pub fn inject_publish_crash_after(count: Option<usize>) {
    PUBLISH_CRASH_AFTER.with(|cell| cell.set(count));
}

#[cfg(test)]
pub fn inject_publish_fail_after(count: Option<usize>) {
    PUBLISH_FAIL_AFTER.with(|cell| cell.set(count));
}

#[cfg(test)]
pub fn inject_undo_crash_after(count: Option<usize>) {
    UNDO_CRASH_AFTER.with(|cell| cell.set(count));
}

#[cfg(test)]
pub fn inject_undo_drop_preimages(drop: bool) {
    UNDO_DROP_PREIMAGES.with(|cell| cell.set(drop));
}

#[cfg(test)]
pub fn inject_extraction_cleanup_fail(fail: bool) {
    EXTRACTION_CLEANUP_FAIL.with(|cell| cell.set(fail));
}

#[cfg(test)]
pub fn inject_extract_cleanup_fail(fail: bool) {
    EXTRACT_CLEANUP_FAIL.with(|cell| cell.set(fail));
}

#[cfg(test)]
fn maybe_drop_undo_preimages(state: &MergeState) {
    if UNDO_DROP_PREIMAGES.with(|cell| cell.replace(false)) {
        let _ = fs::remove_dir_all(&state.publish_undo);
    }
}

fn maybe_crash_publish(count: usize) {
    #[cfg(test)]
    {
        PUBLISH_CRASH_AFTER.with(|cell| {
            if cell.get() == Some(count) {
                cell.set(None);
                panic!("injected crash mid-publish");
            }
        });
    }
    let _ = count;
}

fn maybe_fail_publish(count: usize) -> Result<(), ImportSourcesError> {
    #[cfg(test)]
    {
        let fail = PUBLISH_FAIL_AFTER.with(|cell| {
            if cell.get() == Some(count) {
                cell.set(None);
                true
            } else {
                false
            }
        });
        if fail {
            let mutation = if count == 0 {
                MergeMutationState::NotMutated
            } else {
                MergeMutationState::MayHaveMutated
            };
            return Err(ImportSourcesError::MergePublishFailed {
                detail: "injected publish failure".to_owned().into(),
                mutation,
            });
        }
    }
    let _ = count;
    Ok(())
}

fn maybe_crash_undo(count: usize) {
    #[cfg(test)]
    {
        UNDO_CRASH_AFTER.with(|cell| {
            if cell.get() == Some(count) {
                cell.set(None);
                panic!("injected crash mid-undo");
            }
        });
    }
    let _ = count;
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
fn dedupe_jsonl(target: &str, source: &str) -> String {
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for line in target.lines().chain(source.lines()) {
        let key = serde_json::from_str::<Value>(line)
            .ok()
            .and_then(|value| value.get("id").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or_else(|| line.to_owned());
        if seen.insert(key) {
            rows.push(line);
        }
    }
    if rows.is_empty() {
        String::new()
    } else {
        format!("{}\n", rows.join("\n"))
    }
}

fn dedupe_lines(target: &str, source: &str) -> String {
    let mut seen = BTreeSet::new();
    let mut lines = Vec::new();
    for line in target.lines().chain(source.lines()) {
        if seen.insert(line) {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}
fn file_name(path: &Path) -> Result<String, ImportSourcesError> {
    path.file_name()
        .and_then(|value| value.to_str())
        .map(str::to_owned)
        .ok_or_else(|| ImportSourcesError::ArchiveInvalid {
            path: path.to_path_buf(),
            detail: MessageDetail::message("journal.cli.journal.archive.import.name", []),
        })
}
fn sorted_dirs(path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(path)?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            entry
                .file_type()
                .ok()
                .filter(|kind| kind.is_dir())
                .map(|_| entry.path())
        })
        .collect::<Vec<_>>();
    paths.sort();
    Ok(paths)
}
fn sorted_files_recursive(path: &Path) -> Result<Vec<PathBuf>, ImportSourcesError> {
    let mut output = Vec::new();
    fn visit(path: &Path, output: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            if ty.is_symlink() {
                continue;
            }
            if ty.is_dir() {
                visit(&entry.path(), output)?;
            } else if ty.is_file() {
                output.push(entry.path());
            }
        }
        Ok(())
    }
    visit(path, &mut output).map_err(|error| ImportSourcesError::FacetMerge {
        facet: path.display().to_string(),
        detail: archive_detail(&error),
    })?;
    output.sort();
    Ok(output)
}
fn copy_tree(source: &Path, destination: &Path) -> Result<(), io::Error> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_symlink() {
            return Err(io::Error::other(
                "refusing symbolic link while copying archive",
            ));
        }
        let target = destination.join(entry.file_name());
        if ty.is_dir() {
            fs::create_dir(&target)?;
            copy_tree(&entry.path(), &target)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
/// Compare only the archive's entries: processing can add files to a segment,
/// but a missing or changed archived file must still land separately. The one
/// exception is a Glow's face files, which erasing face data takes from a
/// segment: that is still the same recording.
fn segment_contains(source: &Path, destination: &Path) -> Result<bool, ImportSourcesError> {
    fn file_digest(path: &Path) -> io::Result<Vec<u8>> {
        let mut hasher = Sha256::new();
        let mut file = File::open(path)?;
        let mut buffer = [0_u8; 32 * 1024];
        loop {
            let count = file.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            hasher.update(&buffer[..count]);
        }
        Ok(hasher.finalize().to_vec())
    }

    fn contains(source: &Path, destination: &Path) -> io::Result<bool> {
        let source_meta = fs::symlink_metadata(source)?;
        let destination_meta = match fs::symlink_metadata(destination) {
            Ok(meta) => meta,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        if source_meta.is_symlink() || destination_meta.is_symlink() {
            return Err(io::Error::other(MessageDetail::message(
                "journal.cli.journal.archive.import.segment.symlink",
                [],
            )));
        }
        if source_meta.is_dir() {
            if !destination_meta.is_dir() {
                return Ok(false);
            }
            for entry in fs::read_dir(source)? {
                let entry = entry?;
                let held = destination.join(entry.file_name());
                let erased = entry
                    .file_name()
                    .to_str()
                    .is_some_and(solstone_core_segment::glow::is_face_file)
                    && fs::symlink_metadata(&held)
                        .is_err_and(|error| error.kind() == io::ErrorKind::NotFound);
                if !erased && !contains(&entry.path(), &held)? {
                    return Ok(false);
                }
            }
            Ok(true)
        } else if source_meta.is_file() && destination_meta.is_file() {
            Ok(source_meta.len() == destination_meta.len()
                && file_digest(source)? == file_digest(destination)?)
        } else {
            Ok(false)
        }
    }

    contains(source, destination).map_err(|error| ImportSourcesError::SegmentMerge {
        path: destination.to_path_buf(),
        detail: archive_detail(&error),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    #[cfg(feature = "full-tests")]
    use std::ffi::OsString;
    use std::io::Write;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    #[test]
    fn an_owners_label_in_the_archive_beats_the_journals() {
        let of = |text: &str, set_by: &str| json!({"name":"Pepper","type":"Person","label":{"text":text,"set_by":set_by,"at":1}});
        let mut here = of("cat", "journal");
        assert_eq!(
            merge_entity_fields(&mut here, &of("old cat", "owner")),
            ["label"]
        );
        assert_eq!(here, of("old cat", "owner"));
        assert!(merge_entity_fields(&mut here, &of("tabby", "owner")).is_empty());
        assert_eq!(here, of("old cat", "owner"));
    }

    struct FaultReset;
    impl Drop for FaultReset {
        fn drop(&mut self) {
            inject_publish_crash_after(None);
            inject_publish_fail_after(None);
            inject_undo_crash_after(None);
            inject_undo_drop_preimages(false);
            inject_extraction_cleanup_fail(false);
            inject_extract_cleanup_fail(false);
            inject_before_publish(None);
            inject_while_locked(None);
            inject_after_hidden_days(None);
            inject_while_placing(None);
            #[cfg(feature = "full-tests")]
            {
                BEFORE_RAW_UNDO.with(|slot| *slot.borrow_mut() = None);
                AFTER_RAW_PIVOT.with(|slot| *slot.borrow_mut() = None);
                AFTER_RAW_UNDO_CLAIMS.with(|slot| *slot.borrow_mut() = None);
            }
        }
    }

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn segment_containment_checks_nested_entry_types() {
        let tree = PlanTree::new();
        let source = tree.path.join("source");
        let destination = tree.path.join("destination");
        fs::create_dir_all(source.join("nested")).unwrap();
        fs::write(source.join("nested/value"), b"same").unwrap();
        fs::create_dir_all(&destination).unwrap();
        fs::write(destination.join("nested"), b"same").unwrap();
        assert!(!segment_contains(&source, &destination).unwrap());
        fs::remove_file(destination.join("nested")).unwrap();
        fs::create_dir_all(destination.join("nested/value")).unwrap();
        assert!(!segment_contains(&source, &destination).unwrap());
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn segment_containment_refuses_matching_symlink_referents() {
        use std::os::unix::fs::symlink;

        for linked in ["", "nested", "nested/value"] {
            let tree = PlanTree::new();
            let source = tree.path.join("source");
            let destination = tree.path.join("destination");
            fs::create_dir_all(source.join("nested")).unwrap();
            fs::write(source.join("nested/value"), b"same").unwrap();
            let link = if linked.is_empty() {
                destination.clone()
            } else {
                destination.join(linked)
            };
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            symlink(source.join(linked), &link).unwrap();
            let error = segment_contains(&source, &destination).unwrap_err();
            assert!(error.to_string().contains("symbolic link"), "{error}");
            assert!(fs::symlink_metadata(link).unwrap().is_symlink());
            assert_eq!(fs::read(source.join("nested/value")).unwrap(), b"same");
        }
    }

    #[test]
    fn merge_leftovers_go_only_while_no_merge_holds_the_lock() {
        let journal = tempfile::tempdir().unwrap();
        let work = archive_merge_working_root(journal.path());
        let extraction = work.join("extract-killed");
        let run = work.join("runs").join("killed");
        let staged = run.join("staged-publish");
        for path in [
            extraction.join("chronicle/20260101/audio.flac"),
            staged.join("chronicle/20260101/audio.flac"),
            run.join("publish-undo/entities/kept.json"),
            run.join("staged-entities/aside.json"),
            run.join("decision-log.jsonl"),
            work.join("runs/older/decision-log.jsonl"),
        ] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"x").unwrap();
        }

        let held = hold_lock(
            archive_merge_lock_path(journal.path()),
            LockOptions::default(),
        )
        .unwrap();
        assert_eq!(sweep_merge_leftovers(journal.path()).removed, 0);
        assert!(extraction.exists() && staged.exists(), "a running merge");
        drop(held);

        let swept = sweep_merge_leftovers(journal.path());
        assert_eq!((swept.removed, swept.kept.len()), (2, 0));
        assert!(!extraction.exists() && !staged.exists());
        for kept in [
            "publish-undo/entities/kept.json",
            "staged-entities/aside.json",
            "decision-log.jsonl",
        ] {
            assert!(run.join(kept).exists(), "{kept}");
        }
        assert!(work.join("runs/older").is_dir());
        assert_eq!(sweep_merge_leftovers(journal.path()).removed, 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_leftover_that_will_not_go_is_named_and_stops_no_other() {
        use std::os::unix::fs::PermissionsExt;
        let journal = tempfile::tempdir().unwrap();
        let runs = archive_merge_working_root(journal.path()).join("runs");
        for run in ["a", "b", "c"] {
            let staged = runs.join(run).join("staged-publish");
            fs::create_dir_all(&staged).unwrap();
            fs::write(staged.join("audio.flac"), b"x").unwrap();
        }
        let stuck = runs.join("b/staged-publish");
        fs::set_permissions(&stuck, fs::Permissions::from_mode(0o500)).unwrap();
        let swept = sweep_merge_leftovers(journal.path());
        fs::set_permissions(&stuck, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(swept.removed, 2);
        assert_eq!(swept.kept.len(), 1);
        assert_eq!(swept.kept[0].0, stuck);
    }

    #[test]
    fn a_journal_that_never_merged_gains_no_lock_from_the_reaper() {
        let journal = tempfile::tempdir().unwrap();
        assert_eq!(sweep_merge_leftovers(journal.path()).removed, 0);
        assert!(!journal.path().join("health").exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn later_day_identity_failure_does_not_stage_earlier_day() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let tree = PlanTree::new();
        let source = tree.path.join("source");
        let target = tree.path.join("target");
        let run = tree.path.join("run");
        fs::create_dir_all(source.join("chronicle/20260101/120000_60")).unwrap();
        fs::write(source.join("chronicle/20260101/120000_60/value"), b"early").unwrap();
        let late = source
            .join("chronicle/20260102")
            .join(OsStr::from_bytes(b"s\xff"))
            .join("120000_60");
        fs::create_dir_all(&late).unwrap();
        fs::write(late.join("value"), b"late").unwrap();
        fs::create_dir_all(&target).unwrap();
        let staged = run.join("staged-publish");
        fs::create_dir_all(&staged).unwrap();
        let mut state = MergeState::new(
            run.join("decision-log.jsonl"),
            run.join("staged-entities"),
            staged.clone(),
            run.join("publish-undo"),
        );

        assert!(stage_segments(&source, &target, &mut state).is_err());
        assert_eq!(state.writes, 0);
        assert!(state.chronicle_units.is_empty());
        assert!(!staged.join("chronicle").exists());
        assert!(!target.join("chronicle").exists());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn plan_dry_run_leaves_chronicle_day_absent_and_writes_nothing() {
        // Observe a private temp root in a fresh process: another test's
        // TempDir is not evidence that this read-only plan wrote anything.
        if std::env::var_os("SOLSTONE_ARCHIVE_DRY_RUN_CHILD").is_none() {
            let private_temp = tempfile::tempdir().unwrap();
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "archive::tests::plan_dry_run_leaves_chronicle_day_absent_and_writes_nothing",
                    "--test-threads=1",
                ])
                .env("SOLSTONE_ARCHIVE_DRY_RUN_CHILD", "1")
                .env("TMPDIR", private_temp.path())
                .env("TMP", private_temp.path())
                .env("TEMP", private_temp.path())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "isolated dry-run assertion failed:\n{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .contains("test result: ok. 1 passed; 0 failed;"),
                "isolated assertion did not execute"
            );
            return;
        }
        let tree = PlanTree::new();
        let day = "20260311";
        let archive = write_zip(
            &tree.path,
            &[(&format!("chronicle/{day}/120000_60/value"), b"would copy")],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let before_target = collect_tree(&target);
        let temp = std::env::temp_dir();
        let before_temp = list_names(&temp);
        let default_work = temp.join("solstone-archive-merge");
        let default_work_existed = default_work.exists();
        let before_work = if default_work_existed {
            collect_tree(&default_work)
        } else {
            BTreeSet::new()
        };

        let plan = plan_journal_archive(&archive).unwrap();
        assert_eq!(plan.days, vec![day.to_owned()]);
        assert!(!target.join("chronicle").join(day).exists());
        assert_eq!(collect_tree(&target), before_target);
        assert!(!target.join("health/locks/archive-merge").exists());
        assert!(!target.join("health/locks/archive-merge.lock").exists());
        assert!(
            !target
                .join("health/locks/archive-merge.owner.json")
                .exists()
        );
        assert!(!target.join("imports/archive-merge-work").exists());
        assert!(!target.join("working_root").exists());
        assert!(
            collect_tree(&target)
                .iter()
                .all(|path| !path.ends_with("decision-log.jsonl"))
        );
        if default_work_existed {
            assert_eq!(collect_tree(&default_work), before_work);
        } else {
            assert!(!default_work.exists());
        }
        let gained = list_names(&temp)
            .difference(&before_temp)
            .cloned()
            .collect::<Vec<_>>();
        for name in &gained {
            let text = name.to_string_lossy();
            assert!(
                !text.starts_with("extract-"),
                "plan created extract member {text}"
            );
            assert!(
                !text.contains("solstone-archive-merge"),
                "plan created working_root {text}"
            );
            assert!(
                !text.starts_with(".tmp"),
                "plan created TempDir member {text}"
            );
        }
    }

    #[test]
    fn plan_summary_matches_oracle_wording() {
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", b"day"),
                ("config/journal.json", b"{}"),
            ],
        );
        let plan = plan_journal_archive(&archive).unwrap();
        assert_eq!(
            plan.summary,
            "journal export: 1 day, 0 entities, 0 facets (1 warning)"
        );
        assert_eq!(plan.days, vec!["20260311".to_owned()]);
        assert_eq!(plan.entity_count, 0);
        assert_eq!(plan.facet_count, 0);
        assert_eq!(plan.warning_count, 1);
        assert_eq!(plan.warnings, vec!["config".to_owned()]);
        let preview: ImportPreview = plan.into();
        assert_eq!(preview.item_count, 1);
        assert_eq!(
            preview.summary,
            "journal export: 1 day, 0 entities, 0 facets (1 warning)"
        );
    }

    #[test]
    fn plan_refuses_gzip_magic_without_writing() {
        let tree = PlanTree::new();
        let gzip = tree.path.join("archive.tar.gz");
        fs::write(&gzip, [0x1f, 0x8b, 0x08, 0x00]).unwrap();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let error = plan_journal_archive(&gzip).unwrap_err();
        match error {
            ImportSourcesError::ArchiveInvalid { detail, .. } => {
                assert_eq!(detail.to_string(), LEGACY_TRANSFER_ARCHIVE);
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert!(collect_tree(&target).is_empty());
    }

    #[test]
    fn merge_refuses_gzip_magic_with_the_same_wording_as_plan() {
        let tree = PlanTree::new();
        let gzip = tree.path.join("archive.tar.gz");
        fs::write(&gzip, [0x1f, 0x8b, 0x08, 0x00]).unwrap();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        let planned = plan_journal_archive(&gzip).unwrap_err();
        let applied = merge_journal_archive(&gzip, &target, &options, None).unwrap_err();
        match (&planned, &applied) {
            (
                ImportSourcesError::ArchiveInvalid {
                    detail: plan_detail,
                    ..
                },
                ImportSourcesError::ArchiveInvalid {
                    detail: apply_detail,
                    ..
                },
            ) => {
                assert_eq!(plan_detail.to_string(), LEGACY_TRANSFER_ARCHIVE);
                assert_eq!(apply_detail, plan_detail);
            }
            other => panic!("unexpected errors: {other:?}"),
        }
        assert!(collect_tree(&target).is_empty());
    }

    #[test]
    fn archive_preserves_recorded_topic_inputs_and_does_not_assign_legacy_inputs() {
        use solstone_core_format::content::AdmittedCategory as Kind;
        use solstone_core_format::content::topics::{TopicDocument, provenance};

        let tree = PlanTree::new();
        let text = "## Topics\n\n- Shared ideas\n";
        let kinds = [Kind::Transcripts, Kind::ScreenText].into();
        let record = provenance(text, Some(&kinds)).to_string();
        let new = "chronicle/20260101/desk/093000_300/talents/topics.md";
        let old = "chronicle/20260101/desk/093500_300/talents/topics.md";
        let archive = write_zip(
            &tree.path,
            &[
                (new, text.as_bytes()),
                (
                    "chronicle/20260101/desk/093000_300/talents/topics.provenance.json",
                    record.as_bytes(),
                ),
                (old, text.as_bytes()),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(result.merge_summary.segments_copied, 2);

        let restored = TopicDocument::read(&target, new).unwrap();
        assert_eq!(restored.text, text);
        assert_eq!(restored.kinds, Some(kinds));
        let legacy = TopicDocument::read(&target, old).unwrap();
        assert_eq!(legacy.text, text);
        assert_eq!(legacy.kinds, None);
    }

    #[test]
    fn merge_copies_same_key_siblings_to_distinct_destinations() {
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260101/other/093000_300_a/value", b"a"),
                ("chronicle/20260101/other/093000_300_b/value", b"b"),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let preview = preview_size(&archive, &target).unwrap();
        assert_eq!(preview.recordings.len(), 2);
        assert_eq!(preview.days().len(), 1);
        assert!(
            collect_tree(&target).is_empty(),
            "preview writes nothing to the journal"
        );
        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(
            result.merge_summary.segments_copied,
            preview.recordings.len()
        );
        let again = preview_size(&archive, &target).unwrap();
        assert!(again.recordings.is_empty());
        assert_eq!(again.skipped, 2);
        assert_eq!(
            fs::read(target.join("chronicle/20260101/other/093000_300_a/value")).unwrap(),
            b"a"
        );
        assert_eq!(
            fs::read(target.join("chronicle/20260101/other/093000_300_b/value")).unwrap(),
            b"b"
        );
    }

    #[test]
    fn merge_keeps_named_default_apart_from_direct_layout() {
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260101/080000_300/value", b"direct"),
                ("chronicle/20260101/_default/080000_300/value", b"named"),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        let message = error.to_string();
        assert!(
            message.contains(
                "named stream directory \"_default\" cannot be spelled as a record identity"
            ),
            "{message}"
        );
        assert!(!target.join("chronicle/20260101/080000_300/value").exists());
        assert!(
            !target
                .join("chronicle/20260101/_default/080000_300/value")
                .exists()
        );
    }

    fn write_target(target: &Path, relative: &str, bytes: &[u8]) {
        let path = target.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn facet_id_of(root: &Path, facet: &str) -> String {
        match solstone_core_facets::observe_facet_destination(root, facet).unwrap() {
            solstone_core_facets::DestinationObservation::Ready { id, .. } => id,
            other => panic!("{facet} has no id: {other:?}"),
        }
    }

    fn edit_activity(root: &Path, facet: &str, day: &str, row: &str) {
        let patch = serde_json::Map::from_iter([("note".to_owned(), json!("edited"))]);
        let edited = solstone_core_facets::update_activity_record(
            root,
            facet,
            day,
            row,
            &patch,
            "owner",
            "",
            "2026-01-03T00:00:00Z",
        )
        .unwrap_or_else(|error| panic!("{facet}/{day}/{row}: {error}"));
        assert!(edited.is_some(), "{facet}/{day}/{row} was not found");
    }

    #[test]
    fn a_merged_identity_is_written_to_the_folder_that_holds_its_id() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(
            &target,
            "entities/a/entity.json",
            br#"{"id":"b","name":"Ada Lovelace","type":"Person"}"#,
        );
        let archive = write_zip(
            &tree.path,
            &[(
                "entities/ada/entity.json",
                br#"{"id":"ada","name":"Ada Lovelace","type":"Person","aka":["Countess"]}"#,
            )],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let merged: Value =
            serde_json::from_slice(&fs::read(target.join("entities/a/entity.json")).unwrap())
                .unwrap();
        assert_eq!(merged["aka"], json!(["Countess"]));
        assert!(!target.join("entities/b").exists());
    }

    #[test]
    fn a_name_matching_a_collision_loser_never_writes_to_the_winner() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let winner = br#"{"id":"ada","name":"Ada Lovelace","type":"Person"}"#;
        write_target(&target, "entities/ada/entity.json", winner);
        write_target(
            &target,
            "entities/zz/entity.json",
            br#"{"id":"ada","name":"Ada Byron","type":"Person"}"#,
        );
        let archive = write_zip(
            &tree.path,
            &[(
                "entities/byron/entity.json",
                br#"{"id":"byron","name":"Ada Byron","type":"Person","aka":["Augusta"]}"#,
            )],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(
            fs::read(target.join("entities/ada/entity.json")).unwrap(),
            winner
        );
    }

    #[test]
    fn two_archive_folders_claiming_one_id_are_each_accounted_for() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(
            &target,
            "entities/dup/entity.json",
            br#"{"id":"dup","name":"Here Already","type":"Person"}"#,
        );
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "entities/a/entity.json",
                    br#"{"id":"dup","name":"Alpha One","type":"Person"}"#,
                ),
                (
                    "entities/b/entity.json",
                    br#"{"id":"dup","name":"Beta Two","type":"Person"}"#,
                ),
            ],
        );
        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let staged = result
            .entity_dispositions
            .iter()
            .filter_map(|disposition| disposition.staging_path.clone())
            .collect::<Vec<_>>();
        assert_eq!(staged.len(), 2, "{:?}", result.entity_dispositions);
        assert_ne!(staged[0], staged[1]);
        assert!(staged.iter().all(|path| path.exists()));
    }

    #[test]
    fn an_archive_id_claimed_twice_is_created_from_the_folder_the_archive_resolves_it_to() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "entities/ann/entity.json",
                    br#"{"name":"Qxjvplmzt","type":"Person"}"#,
                ),
                (
                    "entities/z_ann/entity.json",
                    br#"{"id":"ann","name":"Wrbnkqydx","type":"Person"}"#,
                ),
            ],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let created: Value =
            serde_json::from_slice(&fs::read(target.join("entities/ann/entity.json")).unwrap())
                .unwrap();
        assert_eq!(created["name"], "Wrbnkqydx");
    }

    #[test]
    fn a_created_entity_never_replaces_a_folder_of_its_name() {
        for occupant in [
            &br#"{"id":"other","name":"Somebody Else","type":"Person"}"#[..],
            b"{",
            b"null",
        ] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            write_target(&target, "entities/xavier/entity.json", occupant);
            let archive = write_zip(
                &tree.path,
                &[(
                    "entities/xavier/entity.json",
                    br#"{"id":"xavier","name":"Xavier Quill","type":"Person"}"#,
                )],
            );
            let result =
                merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
            assert_eq!(result.merge_summary.entities_created, 0);
            assert_eq!(
                fs::read(target.join("entities/xavier/entity.json")).unwrap(),
                occupant
            );
        }
    }

    #[test]
    fn imported_activities_take_the_id_their_facet_has_here() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        solstone_core_facets::create_facet(&target, "work", "Work", "", "", "", None).unwrap();
        let here = facet_id_of(&target, "work");
        let archive_id = "0b6a2f35-4f4e-4a55-8a0e-3f0f6f1d2a11";
        let own = format!(
            "{}\n",
            json!({"id":"mine","title":"Mine","destination_id":here})
        );
        write_target(
            &target,
            "facets/work/activities/20260101.jsonl",
            own.as_bytes(),
        );
        let row = |id: &str| json!({"id":id,"title":id,"destination_id":archive_id}).to_string();
        let declaration = json!({"id":archive_id,"title":"Work"}).to_string();
        let shared_day = format!("{}\n", row("theirs"));
        let archive_day = format!("{}\n{{torn\n", row("later"));
        let archive = write_zip(
            &tree.path,
            &[
                ("facets/work/facet.json", declaration.as_bytes()),
                (
                    "facets/work/activities/20260101.jsonl",
                    shared_day.as_bytes(),
                ),
                (
                    "facets/work/activities/20260102.jsonl",
                    archive_day.as_bytes(),
                ),
            ],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();

        let day_one =
            fs::read_to_string(target.join("facets/work/activities/20260101.jsonl")).unwrap();
        assert!(day_one.starts_with(&own), "{day_one}");
        let day_two =
            fs::read_to_string(target.join("facets/work/activities/20260102.jsonl")).unwrap();
        assert!(day_two.ends_with("{torn\n"), "{day_two}");
        edit_activity(&target, "work", "20260101", "theirs");
        edit_activity(&target, "work", "20260102", "later");
    }

    #[test]
    fn merge_facet_content_preserves_news_markdown_bytes() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(
            &target,
            "facets/work/facet.json",
            br#"{"id":"00000000-0000-4000-8000-000000000001","title":"Work"}"#,
        );
        let news_bytes = b"# Weekly Newsletter\n\n- Accomplished item 1\n- Item 2\n";
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "facets/work/facet.json",
                    br#"{"id":"00000000-0000-4000-8000-000000000001","title":"Work"}"#,
                ),
                ("facets/work/news/20260305.md", news_bytes),
            ],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let target_news = fs::read(target.join("facets/work/news/20260305.md")).unwrap();
        assert_eq!(target_news, news_bytes);
    }

    #[test]
    fn stamping_keeps_line_endings_and_passes_other_lines_through() {
        let text = "{\"id\":\"a\",\"destination_id\":\"old\"}\r\n{torn\n\n{\"id\":\"b\"}\n{\"id\":\"c\",\"destination_id\":\"old\"}";
        assert_eq!(
            stamp_activity_rows(text, Some("new")),
            "{\"id\":\"a\",\"destination_id\":\"new\"}\r\n{torn\n\n{\"id\":\"b\"}\n{\"id\":\"c\",\"destination_id\":\"new\"}"
        );
        assert_eq!(
            stamp_activity_rows(text, None),
            "{\"id\":\"a\"}\r\n{torn\n\n{\"id\":\"b\"}\n{\"id\":\"c\"}"
        );
        assert!(is_activity_day("20260101.jsonl"));
        assert!(!is_activity_day("notes.jsonl"));
        assert!(!is_activity_day("nested/20260101.jsonl"));
    }

    const FOLDED_LINE: &str = "exercise_070000_300";

    /// A journal that says nothing's left to convert, with a code record
    /// holding a line an archive is about to bring back.
    fn finished_strava_journal(target: &Path) {
        write_target(target, "facets/work/facet.json", br#"{"title":"Work"}"#);
        let key = format!("20260102|work|{FOLDED_LINE}");
        let record = json!({"id": "body_0123456789abcdef", "source": "body",
            "activity": "workout",
            "account": {"key": "import.strava\u{1f}1", "start": "2026-01-02T07:00:00+00:00",
                "end": "2026-01-02T07:30:00+00:00", "recorder": "r"},
            "converted": {"lines": {key: {"sha256": "x", "hidden": false, "fields": {}}}}});
        write_target(
            target,
            "facets/work/activities/20260102.jsonl",
            format!("{record}\n").as_bytes(),
        );
        write_target(target, "imports/.strava-converted", b"");
    }

    fn strava_line() -> String {
        json!({"id": FOLDED_LINE, "activity": "exercise", "stream": "import.strava",
            "segments": ["070000_300"], "created_at": 1})
        .to_string()
    }

    #[test]
    fn a_merged_back_line_a_record_already_holds_never_shows() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        finished_strava_journal(&target);
        let line = strava_line();
        let archive = write_zip(
            &tree.path,
            &[("facets/work/activities/20260102.jsonl", line.as_bytes())],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let day = fs::read_to_string(target.join("facets/work/activities/20260102.jsonl")).unwrap();
        assert!(day.contains(FOLDED_LINE), "{day}");
        // This reader lists ordinary records, so the line would be its only row.
        let rows =
            solstone_core_facets::load_activity_records(&target, "work", "20260102", true).unwrap();
        assert!(rows.is_empty(), "{rows:?}");
    }

    #[test]
    fn a_merge_that_stops_part_way_has_already_taken_the_marker_away() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        finished_strava_journal(&target);
        fs::remove_file(target.join("facets/work/facet.json")).unwrap();
        fs::create_dir(target.join("facets/work/facet.json")).unwrap();
        let line = strava_line();
        let archive = write_zip(
            &tree.path,
            &[("facets/work/activities/20260103.jsonl", line.as_bytes())],
        );
        assert!(merge_journal_archive(&archive, &target, &merge_options(&tree), None).is_err());
        assert!(!target.join("imports/.strava-converted").exists());
        assert_eq!(crate::strava::strava_conversion_epoch(&target), 1);
    }

    #[test]
    fn a_merge_into_a_journal_with_no_marker_adds_nothing_to_imports() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(&target, "facets/work/facet.json", br#"{"title":"Work"}"#);
        let archive = write_zip(&tree.path, &[("facets/work/notes.txt", b"hello")]);
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert!(!target.join("imports/.strava-epoch").exists());
    }

    #[test]
    fn activities_imported_into_a_facet_without_an_id_carry_none_and_stay_editable() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(&target, "facets/work/facet.json", br#"{"title":"Work"}"#);
        let row = json!({"id":"theirs","title":"theirs","destination_id":"0b6a2f35-4f4e-4a55-8a0e-3f0f6f1d2a11"}).to_string() + "\n";
        let archive = write_zip(
            &tree.path,
            &[("facets/work/activities/20260102.jsonl", row.as_bytes())],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let day = fs::read_to_string(target.join("facets/work/activities/20260102.jsonl")).unwrap();
        assert!(!day.contains("destination_id"), "{day}");
        edit_activity(&target, "work", "20260102", "theirs");
    }

    #[test]
    fn activities_into_a_facet_whose_declaration_cannot_be_read_stop_the_import() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir_all(target.join("facets/work/facet.json")).unwrap();
        let row = json!({"id":"theirs","title":"theirs","destination_id":"x"}).to_string() + "\n";
        let archive = write_zip(
            &tree.path,
            &[("facets/work/activities/20260102.jsonl", row.as_bytes())],
        );
        assert!(merge_journal_archive(&archive, &target, &merge_options(&tree), None).is_err());
        assert!(!target.join("facets/work/activities").exists());
    }

    #[test]
    fn a_new_facet_whose_id_is_taken_here_gets_its_own_and_keeps_its_activities_editable() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        solstone_core_facets::create_facet(&target, "zeta", "Zeta", "", "", "", None).unwrap();
        let taken = facet_id_of(&target, "zeta");
        let free = "5f1d3c2b-8a7e-4b6d-9c0a-1e2f3a4b5c6d";
        let declaration = |id: &str| json!({"id":id,"title":"Imported"}).to_string();
        let row = json!({"id":"r1","title":"r1","destination_id":taken}).to_string() + "\n";
        let (x, y, twin) = (declaration(&taken), declaration(free), declaration(free));
        let kept_row = json!({"id":"r2","title":"r2","destination_id":free}).to_string()
            + "
";
        let archive = write_zip(
            &tree.path,
            &[
                ("facets/xray/facet.json", x.as_bytes()),
                ("facets/xray/activities/20260101.jsonl", row.as_bytes()),
                ("facets/yank/facet.json", y.as_bytes()),
                ("facets/yank/activities/20260101.jsonl", kept_row.as_bytes()),
                ("facets/yolk/facet.json", twin.as_bytes()),
            ],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();

        assert_eq!(facet_id_of(&target, "zeta"), taken);
        let xray = facet_id_of(&target, "xray");
        assert_ne!(xray, taken);
        assert!(solstone_core_facets::is_well_formed_facet_id(&xray));
        edit_activity(&target, "xray", "20260101", "r1");
        let (yank, yolk) = (facet_id_of(&target, "yank"), facet_id_of(&target, "yolk"));
        assert_eq!(yank, free);
        edit_activity(&target, "yank", "20260101", "r2");
        assert_ne!(yolk, free);
    }

    #[test]
    fn a_new_facet_keeps_no_archive_id_while_a_declaration_here_cannot_be_read() {
        let free = "5f1d3c2b-8a7e-4b6d-9c0a-1e2f3a4b5c6d";
        // A declaration that can't be read may hold the id; one that reads
        // with an id that isn't well formed can't.
        for (unreadable, keeps) in [(true, false), (false, true)] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            if unreadable {
                fs::create_dir_all(target.join("facets/broken/facet.json")).unwrap();
            } else {
                write_target(
                    &target,
                    "facets/legacy/facet.json",
                    br#"{"id":"legacy","title":"Legacy"}"#,
                );
            }
            let declaration = json!({"id":free,"title":"Imported"}).to_string();
            let archive = write_zip(
                &tree.path,
                &[("facets/yank/facet.json", declaration.as_bytes())],
            );
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
            let yank = facet_id_of(&target, "yank");
            assert_eq!(yank == free, keeps, "unreadable {unreadable}: {yank}");
            assert!(solstone_core_facets::is_well_formed_facet_id(&yank));
        }
    }

    #[test]
    fn two_archive_entities_matching_one_both_land_in_it() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(
            &target,
            "entities/ada/entity.json",
            br#"{"id":"ada","name":"Ada Lovelace","type":"Person"}"#,
        );
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "entities/one/entity.json",
                    br#"{"id":"one","name":"Ada Lovelace","type":"Person","aka":["Countess"]}"#,
                ),
                (
                    "entities/two/entity.json",
                    br#"{"id":"two","name":"Ada Lovelace","type":"Person","aka":["Enchantress"]}"#,
                ),
            ],
        );
        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(result.merge_summary.entities_merged, 2);
        let merged: Value =
            serde_json::from_slice(&fs::read(target.join("entities/ada/entity.json")).unwrap())
                .unwrap();
        let aka = merged["aka"].as_array().unwrap();
        assert!(aka.contains(&json!("Countess")) && aka.contains(&json!("Enchantress")));
    }

    #[test]
    fn an_archive_adds_no_name_to_a_hidden_entity_and_one_to_its_visible_twin() {
        for (blocked, grows) in [(true, false), (false, true)] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            let original =
                json!({"id":"ada","name":"Ada Lovelace","type":"Person","blocked":blocked})
                    .to_string();
            write_target(&target, "entities/ada/entity.json", original.as_bytes());
            let archive = write_zip(
                &tree.path,
                &[(
                    "entities/one/entity.json",
                    br#"{"id":"one","name":"Ada Lovelace","type":"Person","aka":["Countess"],"emails":["ada@example.com"]}"#,
                )],
            );
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
            let after = fs::read(target.join("entities/ada/entity.json")).unwrap();
            assert_eq!(after != original.as_bytes(), grows, "blocked {blocked}");
        }
    }

    #[test]
    fn a_file_staged_twice_is_restored_as_it_was_when_the_import_is_undone() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let original = br#"{"id":"ada","name":"Ada Lovelace","type":"Person"}"#;
        write_target(&target, "entities/ada/entity.json", original);
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "entities/one/entity.json",
                    br#"{"id":"one","name":"Ada Lovelace","type":"Person","aka":["Countess"]}"#,
                ),
                (
                    "entities/two/entity.json",
                    br#"{"id":"two","name":"Ada Lovelace","type":"Person","aka":["Enchantress"]}"#,
                ),
                ("facets/newfacet/facet.json", br#"{"title":"New"}"#),
            ],
        );
        // The entity file, then the new facet; fail after both.
        inject_publish_fail_after(Some(2));
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        // The error adds the merge's own words when shown, so its detail must not.
        let ImportSourcesError::MergePublishFailed { detail, .. } = &error else {
            panic!("expected MergePublishFailed, got {error:?}");
        };
        assert!(detail.context_fields().is_none_or(
            |(message, ..)| message.id() != "journal.cli.journal.archive.import.publish"
        ));
        assert_eq!(
            fs::read(target.join("entities/ada/entity.json")).unwrap(),
            original
        );
        assert!(!target.join("facets/newfacet").exists());
    }

    #[test]
    fn entities_and_facets_are_staged_and_published_under_one_hold_of_the_locks() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(
            &target,
            "entities/ada/entity.json",
            br#"{"id":"ada","name":"Ada Lovelace","type":"Person"}"#,
        );
        let archive = write_zip(
            &tree.path,
            &[(
                "entities/ada/entity.json",
                br#"{"id":"ada","name":"Ada Lovelace","type":"Person","aka":["Countess"]}"#,
            )],
        );
        let root = target.clone();
        let held = std::rc::Rc::new(std::cell::Cell::new(false));
        let seen = held.clone();
        inject_while_locked(Some(Box::new(move || {
            // Another writer can't get in between staging and publish: both
            // trust locks are still held.
            let options = solstone_core_journal_io::LockOptions {
                timeout: std::time::Duration::from_millis(100),
                ..solstone_core_journal_io::LockOptions::default()
            };
            seen.set(
                ["health/locks/entity-trust", "health/locks/facet-trust"]
                    .iter()
                    .all(|lock| {
                        solstone_core_journal_io::hold_lock(root.join(lock), options).is_err()
                    }),
            );
        })));
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert!(held.get());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn raw_archive_publication_and_rollback_hold_location_admission() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "chronicle/20260311/120000_60/location.jsonl",
                    b"synthetic location",
                ),
                ("facets/new/facet.json", br#"{"title":"New"}"#),
            ],
        );
        let assert_held = |root: &Path| {
            assert!(
                hold_lock(
                    root.join("health/daily-location-admission"),
                    LockOptions {
                        timeout: Duration::ZERO,
                        ..LockOptions::default()
                    }
                )
                .is_err(),
                "archive lost location admission"
            );
        };
        let publish_seen = std::rc::Rc::new(std::cell::Cell::new(false));
        let seen = publish_seen.clone();
        let root = target.clone();
        inject_while_locked(Some(Box::new(move || {
            assert!(
                root.join("chronicle/20260311/120000_60/location.jsonl")
                    .exists()
            );
            assert_held(&root);
            seen.set(true);
        })));
        let undo_seen = std::rc::Rc::new(std::cell::Cell::new(false));
        let seen = undo_seen.clone();
        let root = target.clone();
        BEFORE_RAW_UNDO.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move || {
                assert_held(&root);
                for lock in ["health/locks/entity-trust", "health/locks/facet-trust"] {
                    hold_lock(
                        root.join(lock),
                        LockOptions {
                            timeout: Duration::ZERO,
                            ..LockOptions::default()
                        },
                    )
                    .expect("owned locks released before raw rollback");
                }
                seen.set(true);
            }))
        });
        inject_publish_fail_after(Some(2));
        assert!(merge_journal_archive(&archive, &target, &merge_options(&tree), None).is_err());
        assert!(publish_seen.get() && undo_seen.get());
        assert!(
            !target
                .join("chronicle")
                .join("20260311")
                .join("120000_60")
                .exists(),
            "ABA restored absent raw state"
        );
        hold_lock(
            target.join("health/daily-location-admission"),
            LockOptions {
                timeout: Duration::ZERO,
                ..LockOptions::default()
            },
        )
        .expect("admission released after rollback");
    }

    #[test]
    fn a_merged_facet_name_refuses_the_import_before_anything_is_copied() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        solstone_core_facets::create_facet(&target, "kept", "Kept", "", "", "", None).unwrap();
        let kept = solstone_core_facets::read_facet_declaration(&target, "kept")
            .unwrap()
            .unwrap()
            .value()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        // `gone` was merged into `kept`; `old` was deleted by an earlier build.
        fs::write(
            target.join("facets/retired.json"),
            serde_json::json!({"names": {
                "gone": {"state": "merged", "id": null, "successor": kept},
                "old": {"state": "deleted", "id": null},
            }})
            .to_string(),
        )
        .unwrap();
        let source = tree.path.join("source-facets");
        fs::create_dir_all(source.join("facets/old")).unwrap();
        refuse_retired_facet_names(&source, &target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", b"day"),
                ("facets/gone/facet.json", br#"{"title":"Gone"}"#),
            ],
        );
        let reached = std::rc::Rc::new(std::cell::Cell::new(false));
        let flag = reached.clone();
        inject_before_publish(Some(Box::new(move || flag.set(true))));
        let error = merge_journal_archive(&archive, &target, &merge_options(&tree), None)
            .unwrap_err()
            .to_string();
        assert!(error.contains("leads there now"), "{error}");
        assert!(!reached.get());
        assert!(!target.join("chronicle/20260311").exists());
    }

    #[test]
    fn a_directory_that_appears_after_staging_stops_the_import_and_is_kept() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", b"day"),
                ("imports/batch/value", b"theirs"),
            ],
        );
        let path = target.join("imports/batch");
        inject_before_publish(Some(Box::new(move || {
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("value"), b"mine").unwrap();
        })));
        let error = merge_journal_archive(&archive, &target, &merge_options(&tree), None)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("appeared while the import was running"),
            "{error}"
        );
        assert_eq!(
            fs::read(target.join("imports/batch/value")).unwrap(),
            b"mine"
        );
        assert!(
            !target
                .join("chronicle")
                .join("20260311")
                .join("120000_60")
                .exists()
        );
    }

    #[test]
    fn a_zone_file_appearing_during_a_merge_stops_it_with_nothing_of_the_archive_left() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "chronicle/20260311/import.apple_health/090000_3600/body.jsonl",
                    b"{}\n",
                ),
                (
                    "imports/.apple_health-zone.json",
                    br#"{"zone":"America/Denver"}"#,
                ),
            ],
        );
        let path = target.join("imports/.apple_health-zone.json");
        let appeared = path.clone();
        inject_before_publish(Some(Box::new(move || {
            fs::create_dir_all(appeared.parent().unwrap()).unwrap();
            fs::write(&appeared, br#"{"zone":"Asia/Tokyo"}"#).unwrap();
        })));
        let error = merge_journal_archive(&archive, &target, &merge_options(&tree), None)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("appeared while the import was running"),
            "{error}"
        );
        assert_eq!(fs::read(&path).unwrap(), br#"{"zone":"Asia/Tokyo"}"#);
        assert!(
            !target
                .join("chronicle/20260311/import.apple_health/090000_3600")
                .exists()
        );
    }

    #[test]
    fn raw_archive_pivot_publishes_claim_inodes_and_refuses_owner_deleted_names() {
        for deleted in [false, true] {
            let _reset = FaultReset;
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            fs::create_dir(&target).unwrap();
            let archive = write_zip(
                &tree.path,
                &[(
                    "chronicle/20260311/120000_60/audio.flac",
                    b"synthetic audio",
                )],
            );
            if deleted {
                let retired = target.join("chronicle/20260311/.removing_120000_60");
                inject_before_publish(Some(Box::new(move || {
                    fs::create_dir_all(&retired).unwrap();
                    fs::write(retired.join("tombstone.json"), b"{}").unwrap();
                })));
            }
            let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None);
            let segment = target.join("chronicle").join("20260311").join("120000_60");
            if deleted {
                assert!(result.is_err());
                assert!(!segment.exists());
                assert!(
                    target
                        .join("chronicle/20260311/.removing_120000_60/tombstone.json")
                        .exists()
                );
            } else {
                result.unwrap();
                assert_eq!(
                    fs::read(segment.join("audio.flac")).unwrap(),
                    b"synthetic audio"
                );
                assert!(segment.join("audio.jsonl.lock").is_file());
                let claims = solstone_core_segment::output_attempt::OutputClaims::discover(
                    &segment,
                    LockOptions::default(),
                )
                .unwrap();
                assert!(claims.commit(&segment).is_ok());
            }
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn raw_archive_undo_keeps_commit_exclusion_after_releasing_child_claims() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "chronicle/20260311/120000_60/audio.flac",
                    b"synthetic audio",
                ),
                ("facets/new/facet.json", br#"{"title":"New"}"#),
            ],
        );
        let segment = target.join("chronicle").join("20260311").join("120000_60");
        let root = segment.clone();
        let reached = std::rc::Rc::new(std::cell::Cell::new(false));
        let seen = reached.clone();
        AFTER_RAW_UNDO_CLAIMS.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move || {
                let contender = solstone_core_segment::output_attempt::OutputClaims::discover(
                    &root,
                    LockOptions {
                        timeout: Duration::ZERO,
                        ..LockOptions::default()
                    },
                )
                .unwrap();
                assert_eq!(
                    contender.commit(&root).err().unwrap().kind(),
                    io::ErrorKind::WouldBlock
                );
                assert_eq!(
                    fs::read(root.join("audio.flac")).unwrap(),
                    b"synthetic audio"
                );
                seen.set(true);
            }))
        });
        inject_publish_fail_after(Some(2));
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert!(reached.get());
        assert!(!error.to_string().contains("undo incomplete"), "{error}");
        assert!(!segment.exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn raw_archive_post_pivot_refusal_keeps_mutation_and_recovery_evidence() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[(
                "chronicle/20260311/120000_60/audio.flac",
                b"synthetic audio",
            )],
        );
        let segment = target.join("chronicle").join("20260311").join("120000_60");
        let displaced = tree.path.join("published-original");
        let root = segment.clone();
        let previous = displaced.clone();
        AFTER_RAW_PIVOT.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move || {
                fs::rename(&root, previous).unwrap();
                fs::create_dir(&root).unwrap();
                fs::write(root.join("owner.txt"), b"replacement owner bytes").unwrap();
            }))
        });
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert!(
            matches!(
                error,
                ImportSourcesError::MergePublishFailed {
                    mutation: MergeMutationState::MayHaveMutated,
                    ..
                }
            ),
            "{error}"
        );
        assert!(error.to_string().contains("undo incomplete"), "{error}");
        assert_eq!(
            fs::read(segment.join("owner.txt")).unwrap(),
            b"replacement owner bytes"
        );
        assert_eq!(
            fs::read(displaced.join("audio.flac")).unwrap(),
            b"synthetic audio"
        );
        let work = tree.path.join("work");
        assert!(find_named(&work, "publish-undo").unwrap().is_dir());
        assert!(find_named(&work, "staged-publish").is_none());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn raw_archive_undo_refuses_the_original_segment_in_a_replaced_day() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                (
                    "chronicle/20260311/120000_60/audio.flac",
                    b"synthetic audio",
                ),
                ("facets/new/facet.json", br#"{"title":"New"}"#),
            ],
        );
        let root = target.clone();
        let old_day = tree.path.join("original-day");
        let prevented = std::rc::Rc::new(std::cell::Cell::new(false));
        let seen = prevented.clone();
        BEFORE_RAW_UNDO.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move || {
                let day = root.join("chronicle/20260311");
                if let Err(error) = fs::rename(&day, &old_day) {
                    // Windows can prevent this forged ancestor move while its
                    // descendant directory authority remains open.
                    assert!(
                        cfg!(windows) && error.kind() == io::ErrorKind::PermissionDenied,
                        "{error}"
                    );
                    seen.set(true);
                    return;
                }
                fs::create_dir(&day).unwrap();
                fs::rename(old_day.join("120000_60"), day.join("120000_60")).unwrap();
                fs::write(day.join("owner.txt"), b"replacement day").unwrap();
            }))
        });
        inject_publish_fail_after(Some(2));
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        if prevented.get() {
            assert!(!error.to_string().contains("undo incomplete"), "{error}");
            assert!(
                !target
                    .join("chronicle")
                    .join("20260311")
                    .join("120000_60")
                    .exists()
            );
            return;
        }
        assert!(error.to_string().contains("undo incomplete"), "{error}");
        assert_eq!(
            fs::read(target.join("chronicle/20260311/owner.txt")).unwrap(),
            b"replacement day"
        );
        assert_eq!(
            fs::read(target.join("chronicle/20260311/120000_60/audio.flac")).unwrap(),
            b"synthetic audio"
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn published_segment_authority_refuses_transplant_into_a_replacement_journal() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let relative = "chronicle/20260311/120000_60";
        let segment = target.join("chronicle").join("20260311").join("120000_60");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("audio.flac"), b"synthetic audio").unwrap();
        let authority =
            PublishedSegment::capture(&segment, &segment, &mut AncestorWitnesses::default())
                .unwrap();
        let original = tree.path.join("original-journal");
        if let Err(error) = fs::rename(&target, &original) {
            // Retained descendant authority can itself prevent this forged
            // ancestor move on Windows. The original binding must remain valid.
            assert!(
                cfg!(windows) && error.kind() == io::ErrorKind::PermissionDenied,
                "{error}"
            );
            authority.revalidate(&segment).unwrap();
            assert_eq!(
                fs::read(segment.join("audio.flac")).unwrap(),
                b"synthetic audio"
            );
            return;
        }
        fs::create_dir_all(segment.parent().unwrap()).unwrap();
        fs::rename(original.join(relative), &segment).unwrap();
        fs::write(target.join("owner.txt"), b"replacement journal").unwrap();
        assert!(authority.revalidate(&segment).is_err());
        assert_eq!(
            fs::read(target.join("owner.txt")).unwrap(),
            b"replacement journal"
        );
        assert_eq!(
            fs::read(segment.join("audio.flac")).unwrap(),
            b"synthetic audio"
        );
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn raw_archive_undo_reports_an_independent_windows_reader_and_keeps_evidence() {
        use std::os::windows::fs::OpenOptionsExt;
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let relative = "chronicle/20260311/120000_60/audio.flac";
        let archive = write_zip(
            &tree.path,
            &[
                (relative, b"synthetic audio"),
                ("facets/new/facet.json", br#"{"title":"New"}"#),
            ],
        );
        let raw = target.join(relative);
        let path = raw.clone();
        let reader = std::rc::Rc::new(std::cell::RefCell::new(None));
        let held = reader.clone();
        AFTER_RAW_UNDO_CLAIMS.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move || {
                // This independent reader deliberately withholds all sharing.
                *held.borrow_mut() = Some(
                    fs::OpenOptions::new()
                        .read(true)
                        .share_mode(0)
                        .open(path)
                        .unwrap(),
                );
            }))
        });
        inject_publish_fail_after(Some(2));
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert!(
            matches!(
                error,
                ImportSourcesError::MergePublishFailed {
                    mutation: MergeMutationState::MayHaveMutated,
                    ..
                }
            ),
            "{error}"
        );
        assert!(error.to_string().contains("undo incomplete"), "{error}");
        assert!(reader.borrow_mut().take().is_some());
        assert_eq!(fs::read(&raw).unwrap(), b"synthetic audio");
        assert!(find_named(&tree.path.join("work"), "staged-publish").is_none());
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(fs::read(raw).unwrap(), b"synthetic audio");
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn raw_archive_undo_releases_trust_locks_after_owned_files_are_restored() {
        for replaced in [false, true] {
            let _reset = FaultReset;
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            fs::create_dir(&target).unwrap();
            let archive = write_zip(
                &tree.path,
                &[
                    (
                        "chronicle/20260311/120000_60/audio.flac",
                        b"synthetic audio",
                    ),
                    (
                        "entities/new-person/entity.json",
                        br#"{"id":"new-person","name":"Qxjvplmzt","type":"Person"}"#,
                    ),
                ],
            );
            let root = target.clone();
            let reached = std::rc::Rc::new(std::cell::Cell::new(false));
            let seen = reached.clone();
            BEFORE_RAW_UNDO.with(|cell| {
                *cell.borrow_mut() = Some(Box::new(move || {
                    assert!(!root.join("entities/new-person/entity.json").exists());
                    for lock in ["health/locks/entity-trust", "health/locks/facet-trust"] {
                        let _guard = hold_lock(
                            root.join(lock),
                            LockOptions {
                                timeout: Duration::ZERO,
                                ..LockOptions::default()
                            },
                        )
                        .expect("trust lock must be released before raw attempt acquisition");
                    }
                    if replaced {
                        let segment = root.join("chronicle/20260311/120000_60");
                        fs::rename(&segment, root.join("previous")).unwrap();
                        fs::create_dir(&segment).unwrap();
                        fs::write(segment.join("owner.txt"), b"keep").unwrap();
                    }
                    seen.set(true);
                }));
            });
            inject_publish_fail_after(Some(2));
            let error =
                merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
            assert!(reached.get());
            let segment = target.join("chronicle").join("20260311").join("120000_60");
            if replaced {
                assert_eq!(fs::read(segment.join("owner.txt")).unwrap(), b"keep");
                assert!(error.to_string().contains("undo incomplete"));
            } else {
                assert!(!segment.exists());
            }
        }
    }

    /// Every ending of a merge: it leaves no copy of a recording in its run,
    /// and keeps the records an import shows.
    #[cfg(feature = "full-tests")]
    #[test]
    fn a_merge_that_ends_leaves_no_copy_of_a_recording_in_its_run() {
        for ending in ["applied", "again", "publish fails", "undo fails"] {
            let _reset = FaultReset;
            let tree = PlanTree::new();
            let archive = write_zip(
                &tree.path,
                &[
                    ("chronicle/20260311/120000_60/audio.flac", b"made-up audio"),
                    (
                        "entities/new-person/entity.json",
                        br#"{"id":"new-person","name":"Qxjvplmzt","type":"Person"}"#,
                    ),
                ],
            );
            let target = tree.path.join("target");
            fs::create_dir(&target).unwrap();
            let options = merge_options(&tree);
            match ending {
                "applied" => {
                    merge_journal_archive(&archive, &target, &options, None).unwrap();
                }
                "again" => {
                    merge_journal_archive(&archive, &target, &options, None).unwrap();
                    merge_journal_archive(&archive, &target, &options, None).unwrap();
                }
                _ => {
                    inject_publish_fail_after(Some(1));
                    if ending == "undo fails" {
                        let live = target.join("chronicle/20260311/120000_60");
                        let moved = tree.path.join("moved");
                        BEFORE_RAW_UNDO.with(|cell| {
                            *cell.borrow_mut() = Some(Box::new(move || {
                                fs::rename(&live, &moved).unwrap();
                            }));
                        });
                    }
                    merge_journal_archive(&archive, &target, &options, None).unwrap_err();
                }
            }
            let work = tree.path.join("work");
            assert!(find_named(&work, "staged-publish").is_none(), "{ending}");
            assert!(find_named(&work, "audio.flac").is_none(), "{ending}");
            assert!(
                find_named(&work, "decision-log.jsonl").is_some(),
                "{ending}"
            );
        }
    }

    #[test]
    fn a_merge_that_died_leaves_copies_the_next_one_clears() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/audio.flac", b"made-up audio"),
                (
                    "entities/new-person/entity.json",
                    br#"{"id":"new-person","name":"Qxjvplmzt","type":"Person"}"#,
                ),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let options = merge_options(&tree);
        inject_publish_crash_after(Some(1));
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                merge_journal_archive(&archive, &target, &options, None)
            }))
            .is_err()
        );
        inject_publish_crash_after(None);
        let work = tree.path.join("work");
        assert!(find_named(&work, "staged-publish").is_some());
        merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert!(find_named(&work, "staged-publish").is_none());
        assert!(find_named(&work, "audio.flac").is_none());
        assert!(
            find_named(&work, "publish-undo").is_some(),
            "what the first one had replaced stays"
        );
    }

    /// Merge `archive` and stop the run dead once it has placed `count` things.
    fn stop_after_placing(
        archive: &Path,
        target: &Path,
        options: &ArchiveMergeOptions,
        count: usize,
    ) {
        inject_publish_crash_after(Some(count));
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                merge_journal_archive(archive, target, options, None)
            }))
            .is_err()
        );
        inject_publish_crash_after(None);
    }

    fn generations(target: &Path, days: &[&str]) -> Vec<Option<u64>> {
        days.iter()
            .map(|day| marker_generation(target, day))
            .collect()
    }

    #[test]
    fn a_retry_marks_the_days_a_stopped_merge_brought_and_a_repeat_marks_none() {
        use solstone_core_journal_io::{
            DayMarkerPairStatus, day_marker_pair_status, publish_daily_marker_if_current,
        };
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        // A new day, one already marked, one where a key is taken and another
        // segment is still to come, and one the stopped run never reached.
        let days = ["20260311", "20260312", "20260313", "20260314"];
        write_target(
            &target,
            "chronicle/20260312/110000_60/value",
            b"here before",
        );
        write_target(&target, "chronicle/20260313/120000_60/value", b"another");
        for day in &days[1..3] {
            touch_stream_health_marker(&target, day).unwrap();
        }
        let read = || Ok("read".to_owned());
        publish_daily_marker_if_current(&target, days[1], 1, "read", read).unwrap();
        let brought = b"brought".as_slice();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", brought),
                ("chronicle/20260312/120000_60/value", brought),
                ("chronicle/20260313/120000_60/value", brought),
                ("chronicle/20260313/130000_60/value", brought),
                ("chronicle/20260314/120000_60/value", brought),
            ],
        );
        let options = merge_options(&tree);
        let stopped = [Some(0), Some(1), Some(1), Some(0)];

        stop_after_placing(&archive, &target, &options, 3);
        assert_eq!(generations(&target, &days), stopped);
        assert!(target.join("chronicle/20260313/120000_61/value").is_file());
        for day in &days[..2] {
            let status = day_marker_pair_status(&target, day).unwrap();
            assert_eq!(status, DayMarkerPairStatus::Complete, "{day}");
        }

        // A merge of something else marks only what it brings, though it finds a
        // segment already here on a day the stopped run was in.
        let other = write_zip(
            &tree.path,
            &[
                ("chronicle/20260312/110000_60/value", b"here before"),
                ("chronicle/20260401/120000_60/value", b"other"),
            ],
        );
        merge_journal_archive(&other, &target, &options, None).unwrap();
        assert_eq!(marker_generation(&target, "20260401"), Some(1));
        assert_eq!(generations(&target, &days), stopped);

        let retry = merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert_eq!(retry.retry_disposition, RetryDisposition::Applied);
        assert_eq!(retry.merge_summary.segments_skipped, 3);
        assert_eq!(retry.merge_summary.segments_copied, 2);
        assert_eq!(
            generations(&target, &days),
            [Some(1), Some(2), Some(2), Some(1)]
        );
        for day in days {
            let status = day_marker_pair_status(&target, day).unwrap();
            assert_eq!(status, DayMarkerPairStatus::Dirty, "{day}");
        }

        let settled = journal_family_snapshot(&target);
        let repeat = merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert_eq!(repeat.retry_disposition, RetryDisposition::IdempotentNoop);
        assert_eq!(journal_family_snapshot(&target), settled);
    }

    #[test]
    fn a_marker_that_would_not_write_is_refused_again_until_it_can_be() {
        const DAY: &str = "20260311";
        for damaged in [true, false] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            let archive = write_zip(
                &tree.path,
                &[
                    ("chronicle/20260311/120000_60/value", b"day"),
                    ("chronicle/20260311/130000_60/value", b"day"),
                ],
            );
            let options = merge_options(&tree);
            let health = target.join("chronicle/20260311/health");
            let marker = health.join("stream.updated");
            if damaged {
                write_target(&health, "stream.updated", b"damaged");
            } else {
                fs::create_dir_all(&marker).unwrap();
            }
            for attempt in 1..=2 {
                let error = merge_journal_archive(&archive, &target, &options, None).unwrap_err();
                assert_eq!(
                    error.mutation_state(),
                    MergeMutationState::MayHaveMutated,
                    "{attempt}: {error}"
                );
                assert!(error.to_string().contains(DAY), "{attempt}: {error}");
                // Marking sets a damaged marker aside. Placing segments doesn't.
                let aside = fs::read_dir(&health)
                    .unwrap()
                    .filter(|entry| {
                        let name = entry.as_ref().unwrap().file_name();
                        name.to_string_lossy().contains("wedged")
                    })
                    .count();
                assert_eq!(aside, if damaged { attempt } else { 0 });
            }
            if damaged {
                fs::remove_file(&marker).unwrap();
            } else {
                fs::remove_dir(&marker).unwrap();
            }
            merge_journal_archive(&archive, &target, &options, None).unwrap();
            assert_eq!(marker_generation(&target, DAY), Some(1));
        }
    }

    #[test]
    fn damage_to_a_marker_after_a_merge_finished_does_not_fail_its_repeat() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let archive = write_zip(
            &tree.path,
            &[("chronicle/20260311/120000_60/value", b"day")],
        );
        let options = merge_options(&tree);
        merge_journal_archive(&archive, &target, &options, None).unwrap();
        write_target(
            &target,
            "chronicle/20260311/health/stream.updated",
            b"damaged",
        );
        let settled = journal_family_snapshot(&target);
        let repeat = merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert_eq!(repeat.retry_disposition, RetryDisposition::IdempotentNoop);
        assert_eq!(journal_family_snapshot(&target), settled);
    }

    /// A log from before runs recorded their placements says which segments it
    /// brought, and not how far a marker had moved.
    #[test]
    fn a_stopped_merge_that_recorded_no_placements_gets_its_missing_markers() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let days = ["20260311", "20260312"];
        touch_stream_health_marker(&target, days[1]).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", b"day"),
                ("chronicle/20260312/120000_60/value", b"day"),
            ],
        );
        let options = merge_options(&tree);
        stop_after_placing(&archive, &target, &options, 2);
        let log = find_named(&options.working_root, DECISION_LOG).unwrap();
        let rows = fs::read_to_string(&log).unwrap();
        let older = rows
            .lines()
            .filter(|row| !row.contains(PLACING))
            .map(|row| format!("{row}\n"))
            .collect::<String>();
        assert!(older.len() < rows.len());
        fs::write(&log, older).unwrap();

        merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert_eq!(generations(&target, &days), [Some(1), Some(1)]);
    }

    /// Runs' folders have random names, so no log is the latest.
    #[test]
    fn any_runs_record_of_an_unmarked_day_is_enough() {
        for (case, recorded, now, marked) in [
            ("one run stopped here", vec![json!(1), json!(2)], 2, 3),
            ("read in the other order", vec![json!(2), json!(1)], 2, 3),
            ("the marker went", vec![json!(5)], 0, 1),
            ("marked since", vec![json!(0), json!(1), json!(null)], 2, 2),
        ] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            let path = "chronicle/20260311/120000_60/value";
            write_target(&target, path, b"day");
            for _ in 0..now {
                touch_stream_health_marker(&target, "20260311").unwrap();
            }
            let options = merge_options(&tree);
            for (run, generation) in recorded.iter().enumerate() {
                let detail = json!({
                    "destination": "chronicle/20260311/120000_60",
                    "staging_name": ".stage_7_8.tmp",
                    "marker_generation": generation,
                });
                let row = json!({"state": PLACING, "domain": "segments", "detail": detail});
                let log = format!("runs/{run}/{DECISION_LOG}");
                write_target(&options.working_root, &log, format!("{row}\n").as_bytes());
            }
            // One that can't be read stops nothing.
            fs::create_dir_all(options.working_root.join("runs/unread").join(DECISION_LOG))
                .unwrap();
            let archive = write_zip(&tree.path, &[(path, b"day")]);
            merge_journal_archive(&archive, &target, &options, None).unwrap();
            assert_eq!(
                marker_generation(&target, "20260311"),
                Some(marked),
                "{case}"
            );
        }
    }

    #[test]
    fn nothing_is_placed_without_a_record_of_it() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[("chronicle/20260311/120000_60/value", b"day")],
        );
        let options = merge_options(&tree);
        let working_root = options.working_root.clone();
        inject_before_publish(Some(Box::new(move || {
            let log = find_named(&working_root, DECISION_LOG).unwrap();
            fs::remove_file(&log).unwrap();
            fs::create_dir(&log).unwrap();
        })));
        inject_while_placing(Some(Box::new(|_| panic!("copied without a record"))));
        merge_journal_archive(&archive, &target, &options, None).unwrap_err();
        assert!(!target.join("chronicle/20260311/120000_60").exists());
    }

    #[test]
    fn segments_no_merge_brought_are_never_marked_by_one() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let days = ["20260311", "20260312"];
        let members = [
            ("chronicle/20260311/120000_60/value", b"own".as_slice()),
            ("chronicle/20260312/120000_60/value", b"own"),
        ];
        for (path, bytes) in members {
            write_target(&target, path, bytes);
        }
        touch_stream_health_marker(&target, days[1]).unwrap();
        let archive = write_zip(&tree.path, &members);
        for _ in 0..2 {
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
            assert_eq!(generations(&target, &days), [Some(0), Some(1)]);
        }
        assert!(!target.join("chronicle/20260311/health").exists());
    }

    #[test]
    fn a_copy_a_stopped_merge_was_placing_goes_and_one_like_it_stays() {
        for (path, landing, domain) in [
            (
                "chronicle/20260311/mic/120000_60/audio.flac",
                "chronicle/20260311/mic",
                "segments",
            ),
            (
                "imports/20260311_120000/imported.json",
                "imports",
                "imports",
            ),
            ("facets/work/facet.json", "facets", "facets"),
        ] {
            let _reset = FaultReset;
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            fs::create_dir(&target).unwrap();
            let archive = write_zip(&tree.path, &[(path, b"{}")]);
            let options = ArchiveMergeOptions {
                working_root: archive_merge_working_root(&target),
                ..ArchiveMergeOptions::default()
            };
            // A stop runs no cleanup, so keep the folder out of its way.
            let aside = tree.path.join("aside");
            let kept = aside.clone();
            let name = std::rc::Rc::new(std::cell::RefCell::new(None));
            let seen = name.clone();
            inject_while_placing(Some(Box::new(move |staging| {
                *seen.borrow_mut() = Some(staging.file_name().unwrap().to_owned());
                fs::rename(staging, &kept).unwrap();
                panic!("stopped while placing");
            })));
            assert!(
                catch_unwind(AssertUnwindSafe(|| {
                    merge_journal_archive(&archive, &target, &options, None)
                }))
                .is_err()
            );
            inject_while_placing(None);
            let landing = target.join(landing);
            let left = landing.join(name.borrow_mut().take().unwrap());
            let alike = landing.join(".stage_1_2.tmp");
            fs::create_dir(&alike).unwrap();
            for entry in walk_files(&aside) {
                fs::copy(&entry, alike.join(entry.file_name().unwrap())).unwrap();
            }
            fs::rename(&aside, &left).unwrap();
            let run = find_named(&options.working_root, STAGED_PUBLISH)
                .unwrap()
                .parent()
                .unwrap()
                .to_path_buf();

            let mut placing = Vec::new();
            read_decisions(&run, |row| {
                if row["state"] == PLACING {
                    placing.push(row["domain"].clone());
                }
            })
            .unwrap();
            assert_eq!(placing, [domain], "{path}");

            let swept = sweep_merge_leftovers(&target);
            assert_eq!((swept.removed, swept.kept.len()), (3, 0), "{path}");
            assert!(!left.exists(), "{path}");
            assert!(!walk_files(&alike).is_empty(), "{path}");
            assert!(run.join("publish-undo").is_dir() && run.join(DECISION_LOG).is_file());

            merge_journal_archive(&archive, &target, &options, None).unwrap();
            assert!(target.join(path).is_file(), "{path}");
            assert!(alike.is_dir(), "{path}");
            assert_eq!(sweep_merge_leftovers(&target).removed, 0, "{path}");
        }
    }

    #[test]
    fn a_folder_is_left_alone_unless_a_stopped_runs_last_placement_names_it() {
        const NAME: &str = ".stage_7_8.tmp";
        let landing = "chronicle/20260311/mic";
        let row = |name: &str| {
            let detail =
                json!({"destination": format!("{landing}/120000_60"), "staging_name": name});
            format!(
                "{}\n",
                json!({"state": PLACING, "domain": "segments", "detail": detail})
            )
        };
        for (case, log, stopped, goes) in [
            ("named", row(NAME), true, true),
            (
                "after a line cut short",
                format!("{}{{\"sta", row(NAME)),
                true,
                true,
            ),
            ("the run ended", row(NAME), false, false),
            (
                "placed something later",
                row(NAME) + &row(".stage_7_9.tmp"),
                true,
                false,
            ),
            ("not a hidden folder's name", row("120000_60"), true, false),
            ("not one name", row(&format!("../mic/{NAME}")), true, false),
            (
                "outside the journal",
                row(NAME).replace(landing, "../outside"),
                true,
                false,
            ),
            ("no record", String::new(), true, false),
        ] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            for name in [NAME, "120000_60"] {
                write_target(&target, &format!("{landing}/{name}/audio.flac"), b"x");
            }
            let outside = tree.path.join("outside");
            write_target(&outside, &format!("{NAME}/audio.flac"), b"x");
            let run = archive_merge_working_root(&target).join("runs/one");
            fs::create_dir_all(&run).unwrap();
            fs::write(run.join(DECISION_LOG), log).unwrap();
            if stopped {
                fs::create_dir(run.join(STAGED_PUBLISH)).unwrap();
            }
            assert!(sweep_merge_leftovers(&target).kept.is_empty(), "{case}");
            assert_eq!(!target.join(landing).join(NAME).exists(), goes, "{case}");
            assert!(outside.join(NAME).is_dir(), "{case}");
            assert!(target.join(landing).join("120000_60").is_dir(), "{case}");
            assert!(!run.join(STAGED_PUBLISH).exists(), "{case}");
        }
    }

    #[test]
    fn an_archive_cannot_bring_a_run_whose_log_this_journal_would_act_on() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let here = "chronicle/20260311/120000_60";
        write_target(&target, &format!("{here}/value"), b"own");
        write_target(&target, "chronicle/20260311/.stage_7_8.tmp/value", b"x");
        let detail = json!({
            "destination": here,
            "staging_name": ".stage_7_8.tmp",
            "marker_generation": 0,
        });
        let log = json!({"state": PLACING, "domain": "segments", "detail": detail}).to_string();
        let run = "imports/archive-merge-work/runs/one";
        let archive = write_zip(
            &tree.path,
            &[
                (&format!("{here}/value"), b"own"),
                (&format!("{run}/{DECISION_LOG}"), log.as_bytes()),
                (&format!("{run}/{STAGED_PUBLISH}/value"), b"x"),
            ],
        );
        let options = ArchiveMergeOptions {
            working_root: archive_merge_working_root(&target),
            ..ArchiveMergeOptions::default()
        };
        for _ in 0..2 {
            merge_journal_archive(&archive, &target, &options, None).unwrap();
            assert_eq!(sweep_merge_leftovers(&target).removed, 0);
        }
        assert!(!target.join(run).exists());
        assert!(
            target
                .join("chronicle/20260311/.stage_7_8.tmp/value")
                .is_file()
        );
        assert_eq!(marker_generation(&target, "20260311"), Some(0));
    }

    #[test]
    fn a_stopped_runs_staged_copy_goes_though_its_log_cannot_be_read() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let run = archive_merge_working_root(&target).join("runs/one");
        fs::create_dir_all(run.join(DECISION_LOG)).unwrap();
        write_target(&run, &format!("{STAGED_PUBLISH}/value"), b"x");
        let swept = sweep_merge_leftovers(&target);
        assert_eq!((swept.removed, swept.kept.len()), (1, 1));
        assert_eq!(swept.kept[0].0, run.join(DECISION_LOG));
        assert!(!run.join(STAGED_PUBLISH).join("value").exists());

        // Read again, the log still gets the part-placed copy cleared.
        let left = "chronicle/20260311/.stage_7_8.tmp";
        write_target(&target, &format!("{left}/value"), b"x");
        let detail = json!({
            "destination": "chronicle/20260311/120000_60",
            "staging_name": ".stage_7_8.tmp",
        });
        let log = json!({"state": PLACING, "domain": "segments", "detail": detail}).to_string();
        fs::remove_dir(run.join(DECISION_LOG)).unwrap();
        fs::write(run.join(DECISION_LOG), log).unwrap();
        let swept = sweep_merge_leftovers(&target);
        assert_eq!((swept.removed, swept.kept.len()), (2, 0));
        assert!(!target.join(left).exists() && !run.join(STAGED_PUBLISH).exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_part_placed_copy_that_will_not_go_is_tried_again_and_a_link_is_left() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let landing = target.join("chronicle/20260311");
        let run = archive_merge_working_root(&target).join("runs/one");
        let staged = run.join(STAGED_PUBLISH);
        let detail = json!({
            "destination": "chronicle/20260311/120000_60",
            "staging_name": ".stage_7_8.tmp",
        });
        let log = json!({"state": PLACING, "domain": "segments", "detail": detail}).to_string();
        write_target(&staged, "audio.flac", b"x");
        fs::write(run.join(DECISION_LOG), log).unwrap();
        let left = landing.join(".stage_7_8.tmp");
        write_target(&left, "audio.flac", b"x");
        fs::set_permissions(&left, fs::Permissions::from_mode(0o500)).unwrap();
        let swept = sweep_merge_leftovers(&target);
        fs::set_permissions(&left, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!((swept.removed, swept.kept.len()), (1, 1));
        assert_eq!(swept.kept[0].0, left);
        assert!(!staged.join("audio.flac").exists());
        assert_eq!(sweep_merge_leftovers(&target).removed, 2);
        assert!(!left.exists() && !staged.exists());

        // Neither the folder itself nor the one it was in may be a link out.
        let elsewhere = tree.path.join("elsewhere");
        write_target(&elsewhere, "audio.flac", b"x");
        symlink(&elsewhere, &left).unwrap();
        fs::create_dir(&staged).unwrap();
        assert_eq!(sweep_merge_leftovers(&target).removed, 1);
        assert!(fs::symlink_metadata(&left).unwrap().is_symlink());
        assert!(elsewhere.join("audio.flac").is_file());

        fs::remove_dir_all(&landing).unwrap();
        fs::create_dir(elsewhere.join(".stage_7_8.tmp")).unwrap();
        symlink(&elsewhere, &landing).unwrap();
        fs::create_dir(&staged).unwrap();
        assert_eq!(sweep_merge_leftovers(&target).removed, 1);
        assert!(elsewhere.join(".stage_7_8.tmp").is_dir());
    }

    #[test]
    fn crash_mid_publish_leaves_undo_and_does_not_auto_resume() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", b"day"),
                (
                    "entities/new-person/entity.json",
                    br#"{"id":"new-person","name":"Qxjvplmzt","type":"Person"}"#,
                ),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        inject_publish_crash_after(Some(1));
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            merge_journal_archive(&archive, &target, &options, None)
        }));
        assert!(panicked.is_err());
        let undo = find_named(&tree.path.join("work"), "publish-undo");
        assert!(
            undo.is_some(),
            "crash mid-publish must leave publish-undo visible"
        );
        let first_run = undo
            .as_ref()
            .and_then(|path| path.parent())
            .unwrap()
            .to_path_buf();
        inject_publish_crash_after(None);
        let second = merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert_ne!(
            second.staging_path.parent().map(Path::to_path_buf),
            Some(first_run),
            "second merge must be a new transaction, not a resume"
        );
        assert!(find_named(&tree.path.join("work"), "publish-undo").is_some());
    }

    #[test]
    fn crash_mid_undo_leaves_operator_visible_undo() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", b"day"),
                (
                    "entities/new-person/entity.json",
                    br#"{"id":"new-person","name":"Qxjvplmzt","type":"Person"}"#,
                ),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        inject_publish_fail_after(Some(1));
        inject_undo_crash_after(Some(1));
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            merge_journal_archive(&archive, &target, &options, None)
        }));
        assert!(panicked.is_err());
        assert!(
            find_named(&tree.path.join("work"), "publish-undo").is_some(),
            "crash mid-undo must leave publish-undo visible"
        );
        inject_publish_fail_after(None);
        inject_undo_crash_after(None);
        let first_undo = find_named(&tree.path.join("work"), "publish-undo").unwrap();
        let first_run = first_undo.parent().unwrap().to_path_buf();
        let second = merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert_ne!(
            second.staging_path.parent().map(Path::to_path_buf),
            Some(first_run)
        );
        assert!(first_undo.is_dir());
    }

    #[test]
    fn rerun_completes_a_merge_whose_undo_died_after_a_partial_publish() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let segments = [
            "chronicle/20260311/120000_60/value",
            "chronicle/20260311/121000_60/value",
            "chronicle/20260311/122000_60/value",
        ];
        let archive = write_zip(
            &tree.path,
            &[
                (segments[0], b"first"),
                (segments[1], b"second"),
                (segments[2], b"third"),
                (
                    "entities/new-person/entity.json",
                    br#"{"id":"new-person","name":"Qxjvplmzt","type":"Person"}"#,
                ),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        inject_publish_fail_after(Some(2));
        inject_undo_crash_after(Some(1));
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            merge_journal_archive(&archive, &target, &options, None)
        }));
        assert!(panicked.is_err());
        let present = |relative: &str| target.join(relative).exists();
        let left = segments.iter().filter(|segment| present(segment)).count();
        assert!(
            (1..segments.len()).contains(&left),
            "the failed run must leave the journal half-merged, found {left} segments"
        );

        inject_publish_fail_after(None);
        inject_undo_crash_after(None);
        let rerun = merge_journal_archive(&archive, &target, &options, None).unwrap();
        for (segment, value) in segments.iter().zip(["first", "second", "third"]) {
            assert_eq!(fs::read_to_string(target.join(segment)).unwrap(), value);
        }
        assert!(present("entities/new-person/entity.json"));
        assert_eq!(rerun.merge_summary.segments_skipped, left);
        assert_eq!(rerun.merge_summary.segments_copied, segments.len() - left);
        assert!(rerun.segment_dispositions.iter().all(|row| matches!(
            row.disposition,
            SegmentDispositionKind::Copied | SegmentDispositionKind::IdenticalExisting
        )));
    }

    #[test]
    fn a_glow_whose_face_data_was_erased_is_still_the_archives_glow() {
        const GLOW: &str = "chronicle/20260311/phone_glow_2/120000_60";
        let member = |name: &str| format!("{GLOW}/{name}");
        for (frame, faces, held) in [
            // Erased here since the archive was made.
            ("frame", None, true),
            ("frame", Some("sample"), true),
            // Another recording, or another sample, is not the same segment.
            ("other", None, false),
            ("frame", Some("other"), false),
        ] {
            let tree = PlanTree::new();
            let archive = write_zip(
                &tree.path,
                &[
                    (&member("glow.json"), b"{}"),
                    (&member("glow-0.gframe"), b"frame"),
                    (&member("glow-0.gfaces"), b"sample"),
                ],
            );
            let target = tree.path.join("target");
            fs::create_dir_all(target.join(GLOW)).unwrap();
            fs::write(target.join(member("glow.json")), "{}").unwrap();
            fs::write(target.join(member("glow-0.gframe")), frame).unwrap();
            if let Some(faces) = faces {
                fs::write(target.join(member("glow-0.gfaces")), faces).unwrap();
            }
            let merged =
                merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
            let [row] = merged.segment_dispositions.as_slice() else {
                panic!("one segment: {:?}", merged.segment_dispositions);
            };
            assert_eq!(
                matches!(row.disposition, SegmentDispositionKind::IdenticalExisting),
                held,
                "{frame} {faces:?}: {:?}",
                row.disposition
            );
            // Nothing of the archive is added to the Glow that is here.
            assert_eq!(
                fs::read_to_string(target.join(member("glow-0.gfaces"))).ok(),
                faces.map(str::to_owned)
            );
        }
    }

    #[test]
    fn failed_undo_is_carried_in_merge_publish_failed_detail() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        fs::create_dir_all(tree.path.join("target/entities/person")).unwrap();
        fs::write(
            tree.path.join("target/entities/person/entity.json"),
            br#"{"id":"person","name":"Person","type":"Person"}"#,
        )
        .unwrap();
        let archive = write_zip(
            &tree.path,
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person","aka":["Alias"]}"#,
            )],
        );
        let target = tree.path.join("target");
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        inject_publish_fail_after(Some(1));
        inject_undo_drop_preimages(true);
        let error = merge_journal_archive(&archive, &target, &options, None).unwrap_err();
        match error {
            ImportSourcesError::MergePublishFailed { detail, .. } => {
                assert!(
                    detail.to_string().contains("undo incomplete"),
                    "expected nested undo failures in {detail}"
                );
                assert!(
                    detail
                        .to_string()
                        .contains("restore entities/person/entity.json"),
                    "{detail}"
                );
            }
            other => panic!("expected MergePublishFailed, got {other:?}"),
        }
    }

    #[test]
    fn archive_publish_and_undo_retire_stale_cache_and_notify_search() {
        let has_entity_search_todo = |root: &Path| {
            let Ok(entries) = fs::read_dir(root.join("indexer/todo")) else {
                return false;
            };
            entries.filter_map(Result::ok).any(|entry| {
                fs::read_to_string(entry.path())
                    .ok()
                    .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                    .is_some_and(|value| {
                        value.get("key").and_then(Value::as_str) == Some("@entity-search")
                    })
            })
        };

        // 1. Normal archive publish retires stale cache and enqueues @entity-search.
        {
            let _reset = FaultReset;
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            fs::create_dir_all(target.join("entities")).unwrap();
            let cache = target.join("entities/.identity-map-cache.json");
            fs::write(&cache, br#"{"schema_version":1,"resolved":{}}"#).unwrap();
            let archive = write_zip(
                &tree.path,
                &[(
                    "entities/new-person/entity.json",
                    br#"{"id":"new-person","name":"New Person","type":"Person"}"#,
                )],
            );
            let options = ArchiveMergeOptions {
                working_root: tree.path.join("work"),
                ..ArchiveMergeOptions::default()
            };
            merge_journal_archive(&archive, &target, &options, None).unwrap();
            assert!(!cache.exists());
            assert!(has_entity_search_todo(&target));
        }

        // 2. Obstructed cache during publish fails with MayHaveMutated while STILL
        //    enqueuing @entity-search.
        {
            let _reset = FaultReset;
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            let cache = target.join("entities/.identity-map-cache.json");
            fs::create_dir_all(&cache).unwrap();
            let archive = write_zip(
                &tree.path,
                &[(
                    "entities/new-person/entity.json",
                    br#"{"id":"new-person","name":"New Person","type":"Person"}"#,
                )],
            );
            let options = ArchiveMergeOptions {
                working_root: tree.path.join("work"),
                ..ArchiveMergeOptions::default()
            };
            let error = merge_journal_archive(&archive, &target, &options, None).unwrap_err();
            assert!(matches!(
                error,
                ImportSourcesError::MergePublishFailed {
                    mutation: MergeMutationState::MayHaveMutated,
                    ..
                }
            ));
            assert!(has_entity_search_todo(&target));
        }

        // 3. Independent `undo_publish` verification (without running `publish_owned_files`):
        //    retires freshly seeded stale cache, enqueues @entity-search, and accumulates
        //    the rewrite failure before releasing owned locks when obstructed.
        {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            fs::create_dir_all(target.join("entities")).unwrap();
            let cache = target.join("entities/.identity-map-cache.json");
            fs::write(&cache, br#"{"schema_version":1,"resolved":{}}"#).unwrap();

            let mut state = MergeState::new(
                tree.path.join("decision.jsonl"),
                tree.path.join("staging"),
                tree.path.join("staged"),
                tree.path.join("undo"),
            );
            state.published_entity_json = true;
            let mut released = false;
            let failures = undo_publish(&target, &mut state, || {
                assert!(!cache.exists(), "cache must be retired before lock release");
                released = true;
            });
            assert!(released);
            assert!(failures.is_empty(), "{failures:?}");
            assert!(has_entity_search_todo(&target));

            // Obstructed cache on undo_publish still enqueues @entity-search, accumulates
            // the failure, and still releases owned locks.
            let _ = fs::remove_dir_all(target.join("indexer/todo"));
            fs::create_dir_all(&cache).unwrap();
            let mut released = false;
            let failures = undo_publish(&target, &mut state, || {
                released = true;
            });
            assert!(released);
            assert_eq!(failures.len(), 1, "{failures:?}");
            assert!(has_entity_search_todo(&target));
        }
    }

    fn find_named(root: &Path, name: &str) -> Option<PathBuf> {
        fn visit(current: &Path, name: &str) -> Option<PathBuf> {
            let entries = fs::read_dir(current).ok()?;
            for entry in entries.filter_map(Result::ok) {
                if entry.file_name() == name {
                    return Some(entry.path());
                }
                if entry.file_type().ok()?.is_dir()
                    && let Some(found) = visit(&entry.path(), name)
                {
                    return Some(found);
                }
            }
            None
        }
        visit(root, name)
    }

    #[test]
    fn a_recorded_summary_says_what_was_left_out_as_the_merge_did() {
        // Every field by name: a new one doesn't compile here until someone
        // decides whether it means a thing was left out, in both places.
        let MergeSummary {
            segments_copied,
            segments_skipped,
            segments_errored,
            entities_created,
            entities_merged,
            entities_skipped,
            entities_staged,
            facets_created,
            facets_merged,
            entity_links_skipped,
            imports_copied,
            imports_skipped,
            errors: _,
            body_zones_differ: _,
            body_days_hidden,
            places_changed,
            places_hidden,
            names_hidden,
        } = MergeSummary::default();
        let none = [
            segments_copied,
            segments_skipped,
            segments_errored,
            entities_created,
            entities_merged,
            entities_skipped,
            entities_staged,
            facets_created,
            facets_merged,
            entity_links_skipped,
            imports_copied,
            imports_skipped,
            body_days_hidden,
            places_changed,
            places_hidden,
            names_hidden,
        ];
        assert!(none.iter().all(|count| *count == 0));
        let recorded = |summary: &MergeSummary| {
            solstone_core_import::merged_zip_trash::says_nothing_left_out(
                &serde_json::to_value(summary).unwrap(),
            )
        };
        let whole = MergeSummary::default();
        assert!(!whole.left_something_out() && recorded(&whole));
        let changes: [fn(&mut MergeSummary) -> &mut usize; 16] = [
            |summary| &mut summary.segments_copied,
            |summary| &mut summary.segments_skipped,
            |summary| &mut summary.segments_errored,
            |summary| &mut summary.entities_created,
            |summary| &mut summary.entities_merged,
            |summary| &mut summary.entities_skipped,
            |summary| &mut summary.entities_staged,
            |summary| &mut summary.facets_created,
            |summary| &mut summary.facets_merged,
            |summary| &mut summary.entity_links_skipped,
            |summary| &mut summary.imports_copied,
            |summary| &mut summary.imports_skipped,
            |summary| &mut summary.body_days_hidden,
            |summary| &mut summary.places_changed,
            |summary| &mut summary.places_hidden,
            |summary| &mut summary.names_hidden,
        ];
        let mut left_out = 0;
        for change in changes {
            let mut summary = MergeSummary::default();
            *change(&mut summary) = 1;
            assert_eq!(
                recorded(&summary),
                !summary.left_something_out(),
                "{summary:?}"
            );
            left_out += usize::from(summary.left_something_out());
        }
        assert_eq!(left_out, 2);
    }

    #[test]
    fn recognizes_empty_journal_exports_and_distinguishes_other_import_folders() {
        for (member, contents, expected) in [
            (
                "_export.json",
                br#"{"solstone_version":"2","exported_at":"today"}"#.as_slice(),
                true,
            ),
            ("wrapper/imports/20261101_131000/import.json", b"{}", true),
            ("imports/receipts.csv", b"name,date", false),
            ("_export.json", b"{}", false),
        ] {
            let root = tempfile::tempdir().unwrap();
            let file = write_zip(root.path(), &[(member, contents)]);
            assert_eq!(super::claims_journal_archive(&file), expected, "{member}");
        }
    }

    fn write_zip(tree: &Path, members: &[(&str, &[u8])]) -> PathBuf {
        let archive = tree.join(format!("plan-{}.zip", NEXT.fetch_add(1, Ordering::Relaxed)));
        let mut writer = ZipWriter::new(File::create(&archive).unwrap());
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, bytes) in members {
            writer.start_file(*name, options).unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap();
        archive
    }

    fn merge_options(tree: &PlanTree) -> ArchiveMergeOptions {
        ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        }
    }

    fn journal_family_snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
        let mut snapshot = BTreeMap::new();
        for family in ["chronicle", "entities", "facets", "imports"] {
            let path = root.join(family);
            if !path.exists() {
                continue;
            }
            for entry in walk_files(&path) {
                let relative = entry
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                snapshot.insert(relative, fs::read(entry).unwrap());
            }
        }
        snapshot
    }

    fn walk_files(path: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                files.extend(walk_files(&entry.path()));
            } else if entry.file_type().unwrap().is_file() {
                files.push(entry.path());
            }
        }
        files.sort();
        files
    }

    #[cfg(feature = "full-tests")]
    fn list_names(path: &Path) -> BTreeSet<OsString> {
        fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect()
    }

    fn collect_tree(path: &Path) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        fn visit(root: &Path, current: &Path, names: &mut BTreeSet<String>) {
            let Ok(entries) = fs::read_dir(current) else {
                return;
            };
            for entry in entries {
                let entry = entry.unwrap();
                let relative = entry
                    .path()
                    .strip_prefix(root)
                    .expect("under root")
                    .to_string_lossy()
                    .replace('\\', "/");
                names.insert(relative);
                if entry.file_type().unwrap().is_dir() {
                    visit(root, &entry.path(), names);
                }
            }
        }
        visit(path, path, &mut names);
        names
    }

    struct PlanTree {
        path: PathBuf,
    }

    impl PlanTree {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "solstone-archive-plan-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for PlanTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn extraction_cleanup_failure_at_extract_is_not_mutated() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[("chronicle/20260101/120000_60/value", b"source")],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let before_target = journal_family_snapshot(&target);
        inject_extract_cleanup_fail(true);

        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert!(matches!(
            error,
            ImportSourcesError::ExtractionCleanupFailed {
                mutation: MergeMutationState::NotMutated,
                ..
            }
        ));
        assert_eq!(journal_family_snapshot(&target), before_target);
    }

    #[test]
    fn extraction_cleanup_failure_post_merge_is_may_have_mutated() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[("chronicle/20260101/120000_60/value", b"source")],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        inject_extraction_cleanup_fail(true);

        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert!(matches!(
            error,
            ImportSourcesError::ExtractionCleanupFailed {
                mutation: MergeMutationState::MayHaveMutated,
                ..
            }
        ));
        assert_eq!(
            fs::read(target.join("chronicle/20260101/120000_60/value")).unwrap(),
            b"source"
        );
    }

    #[test]
    fn merge_publish_failed_before_first_commit_is_not_mutated() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[("chronicle/20260101/120000_60/value", b"source")],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let before_target = journal_family_snapshot(&target);
        inject_publish_fail_after(Some(0));

        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert_eq!(error.mutation_state(), MergeMutationState::NotMutated);
        assert_eq!(journal_family_snapshot(&target), before_target);
    }

    #[test]
    fn merge_publish_failed_after_first_commit_is_may_have_mutated() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260101/120000_60/value", b"a"),
                ("chronicle/20260102/120000_60/value", b"b"),
            ],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        inject_publish_fail_after(Some(1));

        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert_eq!(error.mutation_state(), MergeMutationState::MayHaveMutated);
    }

    #[test]
    fn stream_marker_failure_after_publish_is_may_have_mutated() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let archive = write_zip(
            &tree.path,
            &[("chronicle/20260101/120000_60/value", b"source")],
        );
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        // Cause touch_stream_health_marker to fail by creating a directory where the file would be
        fs::create_dir_all(target.join("chronicle/20260101/health/stream.updated")).unwrap();

        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert_eq!(error.mutation_state(), MergeMutationState::MayHaveMutated);
    }

    fn write_bytes_zip(tree: &Path, bytes: &[u8]) -> PathBuf {
        let archive = tree.join(format!("hand-{}.zip", NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::write(&archive, bytes).unwrap();
        archive
    }

    fn extract_named(bytes: &[u8]) -> Result<(PlanTree, PathBuf), ImportSourcesError> {
        let tree = PlanTree::new();
        let archive = write_bytes_zip(&tree.path, bytes);
        let run_dir = tree.path.join("run");
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        extract_zip_archive(&archive, Path::new(""), 64, &run_dir, &options)?;
        Ok((tree, run_dir))
    }

    fn extract_error(bytes: &[u8]) -> (ImportSourcesError, PathBuf) {
        let tree = PlanTree::new();
        let archive = write_bytes_zip(&tree.path, bytes);
        let run_dir = tree.path.join("run");
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        let error = extract_zip_archive(&archive, Path::new(""), 64, &run_dir, &options)
            .expect_err("extract must fail");
        let run_exists = run_dir.exists();
        drop(tree);
        (
            error,
            PathBuf::from(if run_exists { "exists" } else { "gone" }),
        )
    }

    #[test]
    fn zip2_name_extract_matrix_keeps_zip2_identities() {
        use crate::zip_names::fixtures::{Member, UTF8_FLAG, ascii, build_zip, extra_7075};

        let flagged = build_zip(&[ascii("café.txt", b"utf8")]);
        let (_tree, run) = extract_named(&flagged).expect("flagged utf8");
        assert_eq!(fs::read(run.join("café.txt")).unwrap(), b"utf8");

        let mut cp437 = b"Cura".to_vec();
        cp437.push(0x87);
        cp437.extend_from_slice(b"ao.txt");
        let unflagged = build_zip(&[Member {
            name: cp437,
            flags: 0,
            extra: Vec::new(),
            data: b"island".to_vec(),
        }]);
        let (_tree, run) = extract_named(&unflagged).expect("unflagged cp437");
        assert_eq!(fs::read(run.join("Curaçao.txt")).unwrap(), b"island");

        let box_drawings = build_zip(&[Member {
            name: vec![0xC3, 0xA9],
            flags: 0,
            extra: Vec::new(),
            data: b"cp".to_vec(),
        }]);
        let (_tree, run) = extract_named(&box_drawings).expect("unflagged c3 a9");
        assert_eq!(fs::read(run.join("├⌐")).unwrap(), b"cp");

        let zip9_pair = build_zip(&[
            Member {
                name: vec![0xC3, 0xA9],
                flags: 0,
                extra: Vec::new(),
                data: b"a".to_vec(),
            },
            Member {
                name: "é".as_bytes().to_vec(),
                flags: UTF8_FLAG,
                extra: Vec::new(),
                data: b"b".to_vec(),
            },
        ]);
        // These raw names differ under ZIP2, but ZIP9 collapses their raw keys.
        // Refuse before extraction rather than silently publishing one member.
        let (error, run_state) = extract_error(&zip9_pair);
        assert!(matches!(error, ImportSourcesError::ArchiveInvalid { .. }));
        assert_eq!(run_state, PathBuf::from("gone"));

        let collision = build_zip(&[
            Member {
                name: vec![0x82],
                flags: 0,
                extra: Vec::new(),
                data: b"a".to_vec(),
            },
            Member {
                name: "é".as_bytes().to_vec(),
                flags: UTF8_FLAG,
                extra: Vec::new(),
                data: b"b".to_vec(),
            },
        ]);
        let (error, leftover) = extract_error(&collision);
        assert!(
            matches!(error, ImportSourcesError::ArchiveInvalid { .. }),
            "{error:?}"
        );
        assert_eq!(leftover, PathBuf::from("gone"));

        let unicode_path = build_zip(&[Member {
            name: b"raw".to_vec(),
            flags: 0,
            extra: extra_7075(b"raw", b"unicode.txt", None),
            data: b"u".to_vec(),
        }]);
        let (_tree, run) = extract_named(&unicode_path).expect("valid 0x7075");
        assert_eq!(fs::read(run.join("unicode.txt")).unwrap(), b"u");

        let bad_crc = build_zip(&[Member {
            name: b"raw".to_vec(),
            flags: 0,
            extra: extra_7075(b"raw", b"unicode.txt", Some(0)),
            data: b"u".to_vec(),
        }]);
        assert!(matches!(
            extract_error(&bad_crc).0,
            ImportSourcesError::ArchiveInvalid { .. }
        ));

        let bad_utf8 = build_zip(&[Member {
            name: b"raw".to_vec(),
            flags: 0,
            extra: extra_7075(b"raw", &[0xFF], None),
            data: b"u".to_vec(),
        }]);
        assert!(matches!(
            extract_error(&bad_utf8).0,
            ImportSourcesError::ArchiveInvalid { .. }
        ));

        let tree = PlanTree::new();
        let good_bytes = build_zip(&[ascii("ok.txt", b"payload")]);
        let good = write_bytes_zip(&tree.path, &good_bytes);
        let mut truncated_bytes = good_bytes.clone();
        truncated_bytes.truncate(truncated_bytes.len() / 2);
        let truncated = write_bytes_zip(&tree.path, &truncated_bytes);
        let options = ArchiveMergeOptions {
            working_root: tree.path.join("work"),
            ..ArchiveMergeOptions::default()
        };
        let trunc_run = tree.path.join("trunc-run");
        let trunc_err =
            extract_zip_archive(&truncated, Path::new(""), 64, &trunc_run, &options).unwrap_err();
        assert!(
            matches!(
                trunc_err,
                ImportSourcesError::ExtractionFailed { .. }
                    | ImportSourcesError::ArchiveInvalid { .. }
            ),
            "{trunc_err:?}"
        );
        assert!(!trunc_run.exists(), "truncated extract must clean up");
        let twin_run = tree.path.join("twin-run");
        extract_zip_archive(&good, Path::new(""), 64, &twin_run, &options).unwrap();
        assert_eq!(fs::read(twin_run.join("ok.txt")).unwrap(), b"payload");
    }

    #[test]
    fn zip2_name_plan_and_validate_refuse_unproved_and_collision() {
        use crate::zip_names::fixtures::{Member, UTF8_FLAG, ascii, build_zip};

        let tree = PlanTree::new();
        let flagged = write_bytes_zip(&tree.path, &build_zip(&[ascii("chronicle/x", b"ok")]));
        plan_zip_archive(&flagged).expect("flagged utf8 plans");
        validate_zip_archive(&flagged, &ArchiveMergeOptions::default()).expect("flagged validates");

        let collision = write_bytes_zip(
            &tree.path,
            &build_zip(&[
                Member {
                    name: vec![0x82],
                    flags: 0,
                    extra: Vec::new(),
                    data: b"a".to_vec(),
                },
                Member {
                    name: "é".as_bytes().to_vec(),
                    flags: UTF8_FLAG,
                    extra: Vec::new(),
                    data: b"b".to_vec(),
                },
            ]),
        );
        assert!(matches!(
            plan_zip_archive(&collision),
            Err(ImportSourcesError::ArchiveInvalid { .. })
        ));
        assert!(matches!(
            validate_zip_archive(&collision, &ArchiveMergeOptions::default()),
            Err(ImportSourcesError::ArchiveInvalid { .. })
        ));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn archive_merge_fits_and_undoes_within_a_low_open_file_limit() {
        // The limit is process-wide, so lower it only in a fresh process.
        if std::env::var_os("SOLSTONE_ARCHIVE_NOFILE_CHILD").is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "archive::tests::archive_merge_fits_and_undoes_within_a_low_open_file_limit",
                    "--test-threads=1",
                ])
                .env("SOLSTONE_ARCHIVE_NOFILE_CHILD", "1")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "isolated open-file-limit merge failed:\n{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .contains("test result: ok. 1 passed; 0 failed;"),
                "isolated assertion did not execute"
            );
            return;
        }
        use nix::sys::resource::{Resource, setrlimit};
        const LIMIT: u64 = 256;
        // Lower the hard limit too: the merge must fit, not raise its way out.
        setrlimit(Resource::RLIMIT_NOFILE, LIMIT, LIMIT).unwrap();
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let segment = |index: usize| {
            format!(
                "chronicle/20260311/{:02}{:02}{:02}_60/audio.flac",
                index / 3600,
                index / 60 % 60,
                index % 60
            )
        };
        let archive_of = |count: usize| {
            let names = (0..count).map(segment).collect::<Vec<_>>();
            let members = names
                .iter()
                .map(|name| (name.as_str(), &b"synthetic audio"[..]))
                .collect::<Vec<_>>();
            write_zip(&tree.path, &members)
        };

        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let fits = 100;
        // Keeping a directory per ancestor per segment would need far more.
        let ancestors = fs::canonicalize(&target).unwrap().components().count() + 2;
        assert!((fits * ancestors) as u64 > LIMIT);
        merge_journal_archive(&archive_of(fits), &target, &merge_options(&tree), None).unwrap();
        for index in 0..fits {
            assert_eq!(
                fs::read(target.join(segment(index))).unwrap(),
                b"synthetic audio"
            );
        }

        // Publication fails with no descriptor left anywhere in the process,
        // as an exhausted merge does. Undo must still remove what it published.
        let exhausted = tree.path.join("exhausted");
        fs::create_dir(&exhausted).unwrap();
        let hoard = Rc::new(std::cell::RefCell::new(Vec::new()));
        let held = hoard.clone();
        let seed = tree.path.clone();
        AFTER_RAW_PIVOT.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move || {
                loop {
                    match File::open(&seed) {
                        Ok(file) => held.borrow_mut().push(file),
                        Err(error) => {
                            assert_eq!(
                                error.raw_os_error(),
                                Some(nix::errno::Errno::EMFILE as i32)
                            );
                            break;
                        }
                    }
                }
            }))
        });
        let error = merge_journal_archive(&archive_of(3), &exhausted, &merge_options(&tree), None)
            .unwrap_err();
        assert!(!hoard.borrow().is_empty());
        drop(hoard);
        assert!(
            matches!(
                error,
                ImportSourcesError::MergePublishFailed {
                    mutation: MergeMutationState::MayHaveMutated,
                    ..
                }
            ),
            "{error}"
        );
        assert!(!error.to_string().contains("undo incomplete"), "{error}");
        // Only the persistent live-name lock entries may remain.
        let left = journal_family_snapshot(&exhausted)
            .into_keys()
            .filter(|path| !path.ends_with(".lock"))
            .collect::<Vec<_>>();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn archive_merge_records_every_uncertain_name_in_one_ambiguity_rewrite() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let source = tree.path.join("source");
        fs::create_dir(&target).unwrap();
        fs::create_dir(&source).unwrap();
        let save = |root: &Path, id: &str, name: &str| {
            solstone_core_entity::save_entity_identity(
                root,
                id,
                &json!({"id": id, "name": name, "type": "Person"}),
                None,
            )
            .unwrap();
        };
        // Each bare first name matches two people here only by first word,
        // and the archive names each twice.
        let firsts = ["Sam", "Alex", "Robin", "Morgan"];
        for first in firsts {
            let lower = first.to_lowercase();
            for last in ["Alpha", "Beta"] {
                save(
                    &target,
                    &format!("{lower}-{}", last.to_lowercase()),
                    &format!("{first} {last}"),
                );
            }
            for copy in 0..2 {
                save(&source, &format!("source-{lower}-{copy}"), first);
            }
        }
        let files = walk_files(&source)
            .into_iter()
            .map(|path| {
                let name = path
                    .strip_prefix(&source)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                (name, fs::read(path).unwrap())
            })
            .collect::<Vec<_>>();
        let members = files
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect::<Vec<_>>();
        let archive = write_zip(&tree.path, &members);

        solstone_core_entity::reset_test_counters();
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();

        assert_eq!(solstone_core_entity::ambiguity_rewrite_count(), 1);
        let rows = solstone_core_entity::read_ambiguities(
            &target,
            solstone_core_journal_io::MalformedPolicy::Raise,
        )
        .unwrap();
        assert_eq!(rows.len(), firsts.len());
        assert!(
            rows.iter().all(|row| row["occurrence_count"] == 2),
            "{rows:?}"
        );
    }

    const ARCHIVE_STORE: &str = "solstone/apps/body/hidden-days.json";

    fn hidden_here(target: &Path) -> HiddenDays {
        read_hidden_days(target)
    }

    fn days(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    fn hide_here(target: &Path, items: &[&str]) {
        solstone_core_location::body_hidden::set_body_days_hidden(target, &days(items), true)
            .unwrap();
    }

    fn store_bytes(target: &Path) -> Option<Vec<u8>> {
        fs::read(hidden_days_path(target)).ok()
    }

    #[test]
    fn import_choices_aliases_are_local_and_survive_a_failure() {
        use solstone_core_location::places::{Alias, PlaceStore};
        let _reset = FaultReset;
        for fail in [false, true] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            fs::create_dir(&target).unwrap();
            let archive=write_zip(&tree.path,&[
                ("chronicle/20260101/120000_60/value",b"day"),
                ("solstone/apps/map/places.json",br#"{"version":1,"places":[
                    {"id":"111111111111","latitude":0.0,"longitude":0.0,"alias":"work","days":["20260101"]},
                    {"id":"222222222222","latitude":0.0,"longitude":0.01,"alias":"work","days":["20260101"]}
                ]}"#)
            ]);
            if fail {
                inject_publish_fail_after(Some(0));
            }
            let merged = merge_journal_archive(&archive, &target, &merge_options(&tree), None);
            if fail {
                assert_eq!(
                    merged.unwrap_err().mutation_state(),
                    MergeMutationState::MayHaveMutated
                );
            } else {
                assert_eq!(merged.unwrap().merge_summary.places_changed, 2);
            }
            inject_publish_fail_after(None);
            let retry =
                merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
            assert_eq!(retry.merge_summary.places_changed, 0);
            let places = PlaceStore::read_strict(&target).unwrap().places;
            assert_eq!(places.len(), 2);
            assert!(places.iter().all(|p| p.alias == Some(Alias::Work)));
        }
    }

    #[test]
    fn import_choices_survive_publish_failure() {
        use solstone_core_location::places::PlaceStore;
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(&target, "facets/work/facet.json", br#"{"title":"Work"}"#);
        let archive=write_zip(&tree.path,&[
            ("chronicle/20260101/120000_60/value",b"day"),
            ("facets/work/facet.json",br#"{"title":"Work"}"#),
            ("facets/work/hidden-names.json",br#"{"names":[{"name":"Dana Lee","hidden_at":"2026-01-01T00:00:00Z"}]}"#),
            ("solstone/apps/map/places.json",br#"{"version":1,"places":[{"id":"aaaaaaaaaaaa","latitude":0.0,"longitude":0.0,"hidden":true,"days":["20260101"]}]}"#)
        ]);
        let check = |journal: &Path| {
            assert!(PlaceStore::read_strict(journal).unwrap().hides(0., 0.));
            assert_eq!(
                solstone_core_facets::hidden_names::read_hidden_names(journal, "work")
                    .names()
                    .unwrap()
                    .len(),
                1
            );
            assert!(!journal.join("chronicle/20260101/120000_60/value").exists());
        };
        let journal = target.clone();
        inject_after_hidden_days(Some(Box::new(move || check(&journal))));
        inject_publish_fail_after(Some(0));
        let err =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert_eq!(err.mutation_state(), MergeMutationState::MayHaveMutated);
        assert!(
            err.to_string().contains(
                &MessageDetail::message("journal.cli.journal.archive.import.hidden.partial", [])
                    .to_string()
            )
        );
        check(&target);
    }

    #[test]
    fn import_choices_survive_location_rebuild_and_repeat() {
        use solstone_core_location::{
            Reconciler, place_at,
            places::PlaceStore,
            projection::{Reach, document_path, hidden_reach},
            read_journal_day, reconcile_journal,
        };
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(&target, "facets/work/facet.json", br#"{"title":"Work"}"#);
        write_target(
            &target,
            "facets/work/entities/20260101.jsonl",
            br#"{"type":"Person","name":"Dana Lee","description":"seen"}
{"type":"Person","name":"Pat Hill","description":"seen"}
"#,
        );
        let listed = || {
            solstone_core_facets::load_detected_entities_recent_at(
                &target,
                "work",
                30,
                "2026-01-03T12:00:00Z".parse().unwrap(),
            )
            .unwrap()
            .detected
            .into_iter()
            .map(|row| row["name"].as_str().unwrap().to_string())
            .collect::<BTreeSet<_>>()
        };
        assert_eq!(listed(), days(&["Dana Lee", "Pat Hill"]));
        let places = "solstone/apps/map/places.json";
        write_target(
            &target,
            places,
            br#"{"version":1,"places":[
          {"id":"111111111111","latitude":39.7527,"longitude":-105.0,"name":"My cafe","days":["20260101"]}
        ]}"#,
        );
        let archive = write_zip(&tree.path, &[
            ("facets/work/facet.json",br#"{"title":"Work"}"#),
            ("facets/work/hidden-names.json",br#"{"names":[{"name":"Dana Lee","hidden_at":"2026-01-01T00:00:00Z"}]}"#),
            ("chronicle/20260101/phone_mobile-segment/120000_300/location.jsonl",br#"{"accuracy":"full","fix_count":0,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"light"}
{"arrival":"2026-01-01T11:00:00Z","departure":"2026-01-01T11:45:00Z","h_acc":1,"lat":39.7527,"lon":-105.0,"schema":"solstone.location.visit/1"}
{"arrival":"2026-01-01T12:00:00Z","departure":"2026-01-01T12:45:00Z","h_acc":1,"lat":39.7527,"lon":-104.99901,"schema":"solstone.location.visit/1"}
{"arrival":"2026-01-01T13:00:00Z","departure":"2026-01-01T13:45:00Z","h_acc":1,"lat":39.7527,"lon":-104.99,"schema":"solstone.location.visit/1"}
"#),
            (places,br#"{"version":1,"places":[
              {"id":"222222222222","latitude":39.7527,"longitude":-104.99953,"name":"Old cafe","hidden":true,"days":["20260101"]},
              {"id":"111111111111","latitude":39.7527,"longitude":-104.99,"name":"Park","days":["20260101"]}
            ]}"#)
        ]);
        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let store = PlaceStore::read_strict(&target).unwrap();
        assert!(
            store.hides(39.7527, -104.99901),
            "{store:?}, listed {:?}",
            listed()
        );
        assert_eq!(listed(), days(&["Pat Hill"]));
        assert_eq!(
            (
                result.merge_summary.places_hidden,
                result.merge_summary.names_hidden
            ),
            (2, 1)
        );
        let queued = solstone_core_indexer_store::todo::inspect(&target).unwrap();
        assert!(queued.keys.iter().any(|key| key == "facets/work/entities"));
        let report = reconcile_journal(&target, &mut Reconciler::default()).unwrap();
        assert!(report.failures.is_empty(), "{report:?}");
        let store = PlaceStore::read_strict(&target).unwrap();
        let day = read_journal_day(&target, "20260101", &store).unwrap();
        let reach = day
            .entries
            .iter()
            .map(|e| hidden_reach(&store, e))
            .collect::<Vec<_>>();
        assert_eq!(
            reach,
            [Reach::Whole, Reach::Whole, Reach::Clear],
            "{store:?}"
        );
        let search = fs::read_to_string(document_path(&target, "20260101")).unwrap();
        assert!(
            search.contains("Park") && !search.contains("cafe"),
            "{search} {store:?}"
        );
        let at = |hour| {
            place_at(
                &target,
                format!("2026-01-01T{hour}:15:00Z")
                    .parse::<jiff::Timestamp>()
                    .unwrap()
                    .as_second(),
                &mut Default::default(),
            )
        };
        assert!(at(12).is_none());
        assert!(at(13).is_some());
        let keys = solstone_core_facets::hidden_names::facet_hidden_keys(&target, "work").unwrap();
        assert!(keys.is_hidden("Dana Lee") && !keys.is_hidden("Pat Hill"));
        assert_eq!(listed(), days(&["Pat Hill"]));
        assert!(store.hides(39.7527, -104.99901));
        assert!(store.hides(39.7527, -105.0001));
        assert!(!store.hides(39.7527, -104.99));
        assert_eq!(
            store.get("111111111111").unwrap().name.as_deref(),
            Some("My cafe")
        );
        assert!(
            store
                .places
                .iter()
                .any(|p| p.name.as_deref() == Some("Park"))
        );
        assert!(
            !fs::read_to_string(result.decision_log_path)
                .unwrap()
                .contains("places.json")
        );
        let again = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(again.retry_disposition, RetryDisposition::IdempotentNoop);
    }

    #[test]
    fn an_archives_hidden_days_are_hidden_here_counted_once_and_not_skipped() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        hide_here(&target, &["20260101"]);
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260102/120000_60/value", b"day"),
                (
                    ARCHIVE_STORE,
                    br#"{"days":["20260101","20260102","20260103"]}"#,
                ),
                ("solstone/apps/other.json", b"{}"),
            ],
        );

        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();

        assert_eq!(result.merge_summary.body_days_hidden, 2);
        assert_eq!(
            hidden_here(&target),
            HiddenDays::Days(days(&["20260101", "20260102", "20260103"]))
        );
        let log = fs::read_to_string(&result.decision_log_path).unwrap();
        assert!(!log.contains("hidden-days.json"), "{log}");
        assert!(log.contains("solstone/apps/other.json"), "{log}");

        // Merged again, the store is as it was and nothing is counted.
        let before = store_bytes(&target);
        let again = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(again.merge_summary.body_days_hidden, 0);
        assert_eq!(again.retry_disposition, RetryDisposition::IdempotentNoop);
        assert_eq!(store_bytes(&target), before);
    }

    #[test]
    fn an_archive_whose_only_extra_is_its_hidden_days_lists_nothing_skipped() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260102/120000_60/value", b"day"),
                (ARCHIVE_STORE, br#"{"days":["20260102"]}"#),
            ],
        );
        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let log = fs::read_to_string(&result.decision_log_path).unwrap();
        assert!(!log.contains("\"skipped\""), "{log}");
    }

    #[test]
    fn a_damaged_store_on_either_side_refuses_the_merge_with_nothing_written() {
        let _reset = FaultReset;
        // The archive's.
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        hide_here(&target, &["20260101"]);
        let before = (journal_family_snapshot(&target), store_bytes(&target));
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260102/120000_60/value", b"day"),
                (ARCHIVE_STORE, b"{not json"),
            ],
        );
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert!(
            matches!(&error, ImportSourcesError::ImportMerge { detail, .. } if detail.to_string() == ARCHIVE_HIDDEN_DAYS_UNREADABLE),
            "{error}"
        );
        assert_eq!(error.mutation_state(), MergeMutationState::NotMutated);
        assert_eq!(
            (journal_family_snapshot(&target), store_bytes(&target)),
            before
        );

        // This journal's, whatever the archive holds.
        let path = hidden_days_path(&target);
        fs::write(&path, b"{not json").unwrap();
        let before = journal_family_snapshot(&target);
        for members in [
            vec![
                ("chronicle/20260102/120000_60/value", &b"day"[..]),
                (ARCHIVE_STORE, &br#"{"days":["20260102"]}"#[..]),
            ],
            vec![("chronicle/20260102/120000_60/value", &b"day"[..])],
        ] {
            let archive = write_zip(&tree.path, &members);
            let error =
                merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
            assert!(
                matches!(&error, ImportSourcesError::ImportMerge { detail, .. } if detail.to_string() == TARGET_HIDDEN_DAYS_UNREADABLE),
                "{error}"
            );
            assert_eq!(journal_family_snapshot(&target), before);
            assert_eq!(fs::read(&path).unwrap(), b"{not json");
        }
    }

    #[test]
    fn the_days_are_hidden_before_anything_publishes_and_stay_hidden_when_it_fails() {
        let _reset = FaultReset;
        // A failure at the first publish, at a later one, and a destination
        // that appears after the days were hidden: each merge is undone, and
        // the days it hid stay hidden, as it says.
        for case in 0..3 {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            fs::create_dir(&target).unwrap();
            hide_here(&target, &["20260101"]);
            let before = journal_family_snapshot(&target);
            let archive = write_zip(
                &tree.path,
                &[
                    ("chronicle/20260102/120000_60/value", b"a"),
                    ("chronicle/20260103/120000_60/value", b"b"),
                    ("imports/batch/value", b"theirs"),
                    (
                        ARCHIVE_STORE,
                        br#"{"days":["20260101","20260102","20260104"]}"#,
                    ),
                ],
            );
            let seen = Rc::new(std::cell::RefCell::new(None));
            let witness = seen.clone();
            let journal = target.clone();
            let appears = target.join("imports/batch");
            inject_after_hidden_days(Some(Box::new(move || {
                *witness.borrow_mut() = Some(read_hidden_days(&journal));
                if case == 2 {
                    fs::create_dir_all(&appears).unwrap();
                    fs::write(appears.join("value"), b"mine").unwrap();
                }
            })));
            match case {
                0 => inject_publish_fail_after(Some(0)),
                1 => inject_publish_fail_after(Some(1)),
                _ => {}
            }

            let error =
                merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();

            let hidden = HiddenDays::Days(days(&["20260101", "20260102", "20260104"]));
            // Hidden before the first publish, and still.
            assert_eq!(seen.borrow().clone(), Some(hidden.clone()), "case {case}");
            assert_eq!(hidden_here(&target), hidden, "case {case}");
            assert!(
                error
                    .to_string()
                    .contains(&days_left_hidden_words(2).to_string()),
                "case {case}: {error}"
            );
            assert_eq!(
                error.mutation_state(),
                MergeMutationState::MayHaveMutated,
                "case {case}"
            );
            // None of the archive's content is left.
            for segment in ["20260102", "20260103"] {
                let published = target.join("chronicle").join(segment).join("120000_60");
                assert!(!published.exists(), "case {case}");
            }
            // An undo leaves a published segment's lock sidecar behind.
            let mut after = journal_family_snapshot(&target);
            after.retain(|path, _| !path.ends_with(".lock") && !path.starts_with("imports/batch"));
            assert_eq!(after, before, "case {case}");
        }
    }

    #[test]
    fn a_merge_stopped_after_its_days_are_hidden_keeps_them_hidden_and_says_so() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir_all(target.join("facets/work/facet.json")).unwrap();
        let row = json!({"id":"theirs","title":"theirs","destination_id":"x"}).to_string() + "\n";
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260102/120000_60/value", b"a"),
                ("facets/work/activities/20260102.jsonl", row.as_bytes()),
                (ARCHIVE_STORE, br#"{"days":["20260102"]}"#),
            ],
        );
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert_eq!(hidden_here(&target), HiddenDays::Days(days(&["20260102"])));
        assert!(
            error
                .to_string()
                .contains(&days_left_hidden_words(1).to_string()),
            "{error}"
        );
        assert!(!target.join("chronicle/20260102/120000_60").exists());
    }

    #[test]
    fn a_merge_that_stops_before_its_days_are_hidden_changes_none() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260311/120000_60/value", b"day"),
                (ARCHIVE_STORE, br#"{"days":["20260311"]}"#),
            ],
        );
        // Publication's admission can't be held, so the merge stops just
        // before the days would be hidden.
        let sidecar = target.join("health/daily-location-admission.lock");
        inject_before_publish(Some(Box::new(move || {
            let _ = fs::remove_file(&sidecar);
            fs::create_dir_all(&sidecar).unwrap();
        })));
        let error =
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap_err();
        assert!(
            error.to_string().contains("daily-location-admission"),
            "{error}"
        );
        assert_eq!(
            error.mutation_state(),
            MergeMutationState::NotMutated,
            "{error}"
        );
        assert_eq!(store_bytes(&target), None);
        assert!(!target.join("chronicle/20260311/120000_60").exists());
    }

    #[test]
    fn a_merge_that_dies_part_way_leaves_the_days_hidden() {
        let _reset = FaultReset;
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        fs::create_dir(&target).unwrap();
        let archive = write_zip(
            &tree.path,
            &[
                ("chronicle/20260102/120000_60/value", b"a"),
                ("chronicle/20260103/120000_60/value", b"b"),
                (ARCHIVE_STORE, br#"{"days":["20260102"]}"#),
            ],
        );
        inject_publish_crash_after(Some(1));
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            merge_journal_archive(&archive, &target, &merge_options(&tree), None)
        }));
        assert!(panicked.is_err());
        assert_eq!(hidden_here(&target), HiddenDays::Days(days(&["20260102"])));
    }

    /// Merge a journal of `arriving` entities, each linked in `work`, into one
    /// that holds `here`, twice, and check the second changes nothing. Each is
    /// `(id, type, name)`. Gives back the merged journal's own ids and types.
    fn merged_twice(
        here: &[(&str, &str, &str)],
        arriving: &[(&str, &str, &str)],
        check: impl Fn(&Path, &ArchiveMergeResult),
    ) -> BTreeMap<String, String> {
        let identity = |(id, kind, name): &(&str, &str, &str)| json!({"id": id, "name": name, "type": kind, "aka": [format!("{name} {kind}")]});
        let link = |(id, kind, _): &(&str, &str, &str)| json!({"entity_id": id, "description": format!("a {kind}")});
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        let mut members = vec![(
            "facets/work/facet.json".to_owned(),
            json!({"title": "Work"}).to_string(),
        )];
        for entity in here {
            let id = entity.0;
            write_target(
                &target,
                &format!("entities/{id}/entity.json"),
                identity(entity).to_string().as_bytes(),
            );
        }
        for entity in arriving {
            let id = entity.0;
            for (path, value) in [
                (format!("entities/{id}/entity.json"), identity(entity)),
                (
                    format!("facets/work/entities/{id}/entity.json"),
                    link(entity),
                ),
            ] {
                members.push((path, value.to_string()));
            }
        }
        let members: Vec<_> = members
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_bytes()))
            .collect();
        let archive = write_zip(&tree.path, &members);
        let entities = || {
            let mut files = journal_family_snapshot(&target);
            files.retain(|path, _| path.starts_with("entities/"));
            files
        };
        let before = entities();
        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        check(&target, &result);
        let after = entities();
        for (path, bytes) in before {
            assert_eq!(after.get(&path), Some(&bytes), "{path} changed");
        }
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(entities(), after, "a second import changed something");
        solstone_core_entity::load_all_journal_entities(&target)
            .unwrap()
            .into_iter()
            .map(|entity| {
                let kind = entity.entity_type().unwrap().to_owned();
                (entity.id, kind)
            })
            .collect()
    }

    fn ids_of(entities: &[(&str, &str, &str)]) -> BTreeMap<String, String> {
        entities
            .iter()
            .map(|(id, kind, _)| ((*id).to_owned(), (*kind).to_owned()))
            .collect()
    }

    #[test]
    fn an_arriving_friend_and_a_city_here_stay_two_and_the_reverse() {
        let friend = ("austin", "Person", "Austin");
        let city = ("austin__place", "Place", "Austin");
        for (here, arriving) in [(city, friend), (friend, city)] {
            let after = merged_twice(&[here], &[arriving], |target, result| {
                assert_eq!(result.merge_summary.entities_created, 1);
                let link = fs::read(
                    target.join(format!("facets/work/entities/{}/entity.json", arriving.0)),
                )
                .unwrap();
                let link: Value = serde_json::from_slice(&link).unwrap();
                assert_eq!(link["entity_id"], arriving.0);
            });
            assert_eq!(after, ids_of(&[here, arriving]));
        }
        // A company of the name is the place, as it is here.
        let company = ("snooze", "Company", "Snooze");
        let place = ("snooze__place", "Place", "Snooze");
        for (here, arriving) in [(company, place), (place, company)] {
            let tree = PlanTree::new();
            let target = tree.path.join("target");
            let identity = |(id, kind, name): (&str, &str, &str)| {
                json!({"id": id, "name": name, "type": kind}).to_string()
            };
            write_target(
                &target,
                &format!("entities/{}/entity.json", here.0),
                identity(here).as_bytes(),
            );
            let path = format!("entities/{}/entity.json", arriving.0);
            let archive = write_zip(&tree.path, &[(&path, identity(arriving).as_bytes())]);
            merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
            assert!(!target.join(path).exists(), "{}", arriving.1);
        }
    }

    /// Each of two that arrive is the one here on its own side, links and all.
    #[test]
    fn an_arriving_person_and_tool_of_one_name_are_the_two_here() {
        for (person, tool) in [("atlas", "atlas_2"), ("atlas_2", "atlas")] {
            let here = [(person, "Person", "Atlas"), (tool, "Tool", "Atlas")];
            let arriving = [("one", "Person", "Atlas"), ("two", "Tool", "Atlas")];
            let after = merged_twice(&here, &arriving, |target, result| {
                assert_eq!(result.merge_summary.entities_staged, 0);
                assert_eq!(result.merge_summary.entities_created, 0);
                let linked: BTreeMap<_, _> =
                    solstone_core_facets::list_scoped_facet_entities(target, "work", true, true)
                        .unwrap()
                        .into_iter()
                        .map(|entity| {
                            (entity.entity_id, entity.relationship["description"].clone())
                        })
                        .collect();
                assert_eq!(
                    linked,
                    BTreeMap::from([
                        (person.to_owned(), json!("a Person")),
                        (tool.to_owned(), json!("a Tool")),
                    ])
                );
            });
            assert_eq!(after, ids_of(&here));
        }
    }

    #[test]
    fn an_arriving_friend_whose_id_a_city_here_holds_is_held_with_its_links() {
        // The owner made the entity a place, so it kept a person's id. The
        // reverse is a friend here and an old-id city arriving.
        let friend = ("austin", "Person", "Austin");
        let city = ("austin", "Place", "Austin");
        let second = ("austin__person", "Person", "Austin");
        let third = ("austin_3", "Person", "Austin");
        for (here, arriving) in [
            (vec![city], friend),
            (vec![friend], city),
            // Two here have the name, so whose it is isn't clear either.
            (vec![city, second, third], friend),
        ] {
            let after = merged_twice(&here, &[arriving], |target, result| {
                assert_eq!(result.merge_summary.entities_staged, 1);
                assert_eq!(result.merge_summary.entities_created, 0);
                assert_eq!(result.merge_summary.entity_links_skipped, 1);
                assert!(!target.join("facets/work/entities/austin").exists());
                let log = fs::read_to_string(&result.decision_log_path).unwrap();
                assert!(log.contains("entity_unclear"), "{log}");
                assert!(!log.contains("entity_retired"), "{log}");
            });
            assert_eq!(after, ids_of(&here));
        }
        // One friend here has the name: that's who arrives, links and all.
        merged_with_a_friend_here(city, second, friend);
    }

    fn merged_with_a_friend_here(
        city: (&str, &str, &str),
        here: (&str, &str, &str),
        arriving: (&str, &str, &str),
    ) {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        for (id, kind, name) in [city, here] {
            write_target(
                &target,
                &format!("entities/{id}/entity.json"),
                json!({"id": id, "name": name, "type": kind})
                    .to_string()
                    .as_bytes(),
            );
        }
        let (id, kind, name) = arriving;
        let entity = json!({"id": id, "name": name, "type": kind}).to_string();
        let link = json!({"entity_id": id, "description": "a friend"}).to_string();
        let day = "facets/work/activities/20260101.jsonl";
        let took_part = json!([{"entity_id": id, "name": name, "role": "attendee"}]);
        let activity = json!({"id": "a", "title": "Lunch", "participation": took_part}).to_string();
        let archive = write_zip(
            &tree.path,
            &[
                (day, activity.as_bytes()),
                (&format!("entities/{id}/entity.json"), entity.as_bytes()),
                (
                    &format!("facets/work/entities/{id}/entity.json"),
                    link.as_bytes(),
                ),
            ],
        );
        merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        let linked: Vec<_> =
            solstone_core_facets::list_scoped_facet_entities(&target, "work", true, true)
                .unwrap()
                .into_iter()
                .map(|entity| (entity.entity_id, entity.relationship["description"].clone()))
                .collect();
        assert_eq!(linked, [(here.0.to_owned(), json!("a friend"))]);
        // Who took part keeps the name it was written down with. Its id is the
        // city's here, so that name is how every reader tells it's the friend.
        let arrived: Value =
            serde_json::from_str(fs::read_to_string(target.join(day)).unwrap().trim()).unwrap();
        assert_eq!(arrived["participation"], took_part);
    }

    #[test]
    fn archive_merge_does_not_cross_merge_polite_variants_across_types_titles_or_principal() {
        let tree = PlanTree::new();
        let target = tree.path.join("target");
        write_target(
            &target,
            "entities/tanaka_co/entity.json",
            r#"{"id":"tanaka_co","name":"田中","type":"Company"}"#.as_bytes(),
        );
        write_target(
            &target,
            "entities/suzuki_person/entity.json",
            r#"{"id":"suzuki_person","name":"鈴木さん","type":"Person"}"#.as_bytes(),
        );
        write_target(
            &target,
            "entities/yamada_bucho/entity.json",
            r#"{"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person"}"#.as_bytes(),
        );
        write_target(
            &target,
            "entities/yamada_kacho/entity.json",
            r#"{"id":"yamada_kacho","name":"山田課長","type":"Person"}"#.as_bytes(),
        );
        write_target(
            &target,
            "entities/owner_kim/entity.json",
            r#"{"id":"owner_kim","name":"김민수","type":"Person","is_principal":true}"#.as_bytes(),
        );
        write_target(
            &target,
            "entities/colleague_kim/entity.json",
            r#"{"id":"colleague_kim","name":"김민수 과장","type":"Person"}"#.as_bytes(),
        );
        // 4+ char cross-type and colliding-principal pairs that would otherwise hit
        // Tier 7 Prefix / Tier 8 Fuzzy without polite-heuristic vetoes.
        write_target(
            &target,
            "entities/tanaka_taro_co/entity.json",
            r#"{"id":"tanaka_taro_co","name":"田中太郎","type":"Company"}"#.as_bytes(),
        );
        write_target(
            &target,
            "entities/alice_smith_person/entity.json",
            r#"{"id":"alice_smith_person","name":"Alice Smith님","type":"Person"}"#.as_bytes(),
        );
        write_target(
            &target,
            "entities/bob_owner/entity.json",
            r#"{"id":"bob_owner","name":"Bob Martin","type":"Person","is_principal":true}"#
                .as_bytes(),
        );
        write_target(
            &target,
            "entities/bob_colleague/entity.json",
            r#"{"id":"bob_colleague","name":"Bob Martin 과장","type":"Person"}"#.as_bytes(),
        );

        let archive = write_zip(
            &tree.path,
            &[
                (
                    "entities/arc_tanaka_san/entity.json",
                    r#"{"id":"arc_tanaka_san","name":"田中さん","type":"Person","aka":["Tanaka-san"]}"#
                        .as_bytes(),
                ),
                (
                    "entities/arc_suzuki_co/entity.json",
                    r#"{"id":"arc_suzuki_co","name":"鈴木","type":"Company","aka":["Suzuki Corp"]}"#
                        .as_bytes(),
                ),
                (
                    "entities/arc_yamada_san/entity.json",
                    r#"{"id":"arc_yamada_san","name":"山田さん","type":"Person","aka":["Yamada-san"]}"#
                        .as_bytes(),
                ),
                (
                    "entities/arc_kim_nim/entity.json",
                    r#"{"id":"arc_kim_nim","name":"김민수님","type":"Person","aka":["Minsoo-nim"]}"#
                        .as_bytes(),
                ),
                (
                    "entities/arc_tanaka_taro_san/entity.json",
                    r#"{"id":"arc_tanaka_taro_san","name":"田中太郎さん","type":"Person","aka":["Taro-san"]}"#
                        .as_bytes(),
                ),
                (
                    "entities/arc_alice_co/entity.json",
                    r#"{"id":"arc_alice_co","name":"Alice Smith","type":"Company","aka":["Alice Corp"]}"#
                        .as_bytes(),
                ),
                (
                    "entities/arc_bob_nim/entity.json",
                    r#"{"id":"arc_bob_nim","name":"Bob Martin님","type":"Person","aka":["Bob-nim"]}"#
                        .as_bytes(),
                ),
            ],
        );

        let result = merge_journal_archive(&archive, &target, &merge_options(&tree), None).unwrap();
        assert_eq!(result.merge_summary.entities_merged, 0);
        for (dir, forbidden_aka) in [
            ("tanaka_co", "Tanaka-san"),
            ("suzuki_person", "Suzuki Corp"),
            ("yamada_bucho", "Yamada-san"),
            ("owner_kim", "Minsoo-nim"),
            ("tanaka_taro_co", "Taro-san"),
            ("alice_smith_person", "Alice Corp"),
            ("bob_owner", "Bob-nim"),
        ] {
            let value: Value = serde_json::from_slice(
                &fs::read(target.join(format!("entities/{dir}/entity.json"))).unwrap(),
            )
            .unwrap();
            let akas = value
                .get("aka")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            assert!(
                !akas.contains(&json!(forbidden_aka)),
                "{dir} must not absorb {forbidden_aka} across fail-closed archive merge"
            );
        }
        assert!(
            !target.join("entities/ambiguities.jsonl").exists(),
            "cross-type / guarded 4+ char polite pairs must not record false ambiguity rows"
        );
    }
}
