// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared lighter-export eligibility and four-population measurement.
//!
//! Reuses media offload's exact retention eligibility gate
//! (`solstone_core_retention::grouped::inspect_grouped` with
//! `DecisionPurpose::OffloadProposal`) so the `/app/export/` preview,
//! `/app/export/` preparation, and `solstone journal archive export
//! --without-processed-media` never disagree about a single file.
//!
//! An export lists the journal first and refuses what it can't read. The preview
//! walks the journal as it changes and skips what it can't read. Both ask the
//! same rules here and in `deny`.

use std::collections::{BTreeMap, BTreeSet};
use std::convert::Infallible;
use std::fs;
use std::io::Read as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::Map;
use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RESULT};
use solstone_core_format::segment::segment_key;
use solstone_core_journal_config::{owner_zone, read_journal_config};
use solstone_core_journal_io::is_day_key;
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_offload::ledger::{catalog_journal, had_a_line_cut};
use solstone_core_offload::status::recording_erased;
use solstone_core_retention::content::{
    ClosedHandlerSet, ContentName, HandlerRegistry, JournalMedia, MediaClassifier,
};
use solstone_core_retention::grouped::{DecisionPurpose, inspect_grouped};
use solstone_core_retention::policy::{Policy, policy_from_journal_config};
use solstone_core_retention::receipt::Target;
use solstone_core_retention::scan::scan_segment_checked;

use crate::deny::{LibraryPhoto, copied_while_photo_waits, deny_member, library_photo};
use crate::{DayWindow, Inventory};

/// Owner-chosen export copy mode.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportMode {
    /// Complete portable copy of everything currently in the journal.
    #[default]
    Full,
    /// Portable copy omitting only proven-processed audio and video eligible
    /// under offload's grouped retention gate.
    WithoutProcessedMedia,
}

impl ExportMode {
    /// Wire identifier shared by the export API and persisted job metadata.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::WithoutProcessedMedia => "without_processed_media",
        }
    }
}

/// Byte and file counts for one population in the export breakdown.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct PopulationBucket {
    pub bytes: u64,
    pub files: u64,
}

impl PopulationBucket {
    fn add(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
        self.files = self.files.saturating_add(1);
    }

    fn without(self, part: Self) -> Self {
        Self {
            bytes: self.bytes.saturating_sub(part.bytes),
            files: self.files.saturating_sub(part.files),
        }
    }
}

/// Backup-only offloaded media counts read from the offload ledger catalog.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct OffloadCatalogCounts {
    /// Capture with the walk so a prepared copy keeps its own omissions.
    #[serde(default)]
    pub repositories:
        std::collections::BTreeMap<String, std::collections::BTreeSet<Option<String>>>,
    pub days: u64,
    pub files: u64,
    pub bytes: u64,
    /// True when any offload ledger file or record was unreadable or corrupt.
    pub degraded: bool,
}

/// Four-population accounting for a journal export.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ExportBreakdown {
    pub full_bytes: u64,
    pub full_files: u64,
    pub light_bytes: u64,
    pub light_files: u64,
    /// Proven-processed media eligible to omit in `WithoutProcessedMedia`.
    pub processed_media_omitted: PopulationBucket,
    /// Owner media still processing, failed, or otherwise held by retention rules.
    pub unprocessed_or_failed_media: PopulationBucket,
    /// Transcripts, notes, photos, non-media imports, kept originals, settings, credentials.
    pub kept_non_media: PopulationBucket,
    /// Older recordings that already live only in backup.
    pub already_offloaded: OffloadCatalogCounts,
    /// True when config or one or more segment scans failed closed (held media instead of omitting).
    pub measurement_degraded: bool,
}

/// Partial progress reported while walking a journal during an estimate.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct EstimateProgress {
    pub segments_scanned: u64,
    pub segments_total: u64,
    pub files_measured: u64,
    pub files_total: u64,
    pub full_bytes_so_far: u64,
    pub light_bytes_so_far: u64,
    pub processed_media_bytes_so_far: u64,
    #[serde(default)]
    pub days_scanned: u64,
    #[serde(default)]
    pub days_total: u64,
}

/// Result of evaluating lighter-export eligibility over a frozen inventory.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LighterExportPlan {
    /// Exact slash-separated archive member names omitted in `WithoutProcessedMedia`.
    pub omitted_members: BTreeSet<String>,
    /// Exact four-population accounting for preview, UI, and CLI notices.
    pub breakdown: ExportBreakdown,
}

/// Error returned only when evaluation is cooperatively cancelled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EligibilityError {
    Cancelled,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct SegmentId {
    day: String,
    stream: String,
    dir: String,
    layout: SegmentLayout,
}

impl SegmentId {
    fn relative_prefix(&self) -> String {
        match self.layout {
            SegmentLayout::Direct => format!("chronicle/{}/{}", self.day, self.dir),
            SegmentLayout::Named => format!("chronicle/{}/{}/{}", self.day, self.stream, self.dir),
        }
    }
}

/// The recording a journal folder holds, by its place: `chronicle/<day>/<seg>` or
/// `chronicle/<day>/<stream>/<seg>`. The same name anywhere else is only a folder.
fn segment_folder(member: &str) -> Option<SegmentId> {
    let parts: Vec<&str> = member.split('/').collect();
    let (day, stream, dir, layout) = match parts.as_slice() {
        ["chronicle", day, dir] => (*day, "_default", *dir, SegmentLayout::Direct),
        ["chronicle", day, stream, dir] if !matches!(*stream, "health" | "talents") => {
            (*day, *stream, *dir, SegmentLayout::Named)
        }
        _ => return None,
    };
    (is_day_key(day) && segment_key(dir).is_some()).then(|| SegmentId {
        day: day.to_owned(),
        stream: stream.to_owned(),
        dir: dir.to_owned(),
        layout,
    })
}

/// Audio or video that something processes, so a lighter export could leave it out.
fn is_processable_media(name: &str) -> bool {
    ContentName::new(name).is_some_and(|name| {
        JournalMedia.is_owner_media(&name) && ClosedHandlerSet.expected_handler(&name).is_some()
    })
}

/// The running totals behind an [`ExportBreakdown`].
#[derive(Default)]
struct Sizes {
    full: PopulationBucket,
    omitted: PopulationBucket,
    held: PopulationBucket,
    degraded: bool,
}

impl Sizes {
    fn breakdown(self, already_offloaded: OffloadCatalogCounts) -> ExportBreakdown {
        let light = self.full.without(self.omitted);
        ExportBreakdown {
            full_bytes: self.full.bytes,
            full_files: self.full.files,
            light_bytes: light.bytes,
            light_files: light.files,
            processed_media_omitted: self.omitted,
            unprocessed_or_failed_media: self.held,
            kept_non_media: light.without(self.held),
            already_offloaded,
            measurement_degraded: self.degraded,
        }
    }
}

/// What retention needs to answer for a recording, read once per measure.
struct Retention {
    /// `None` when the journal's settings can't be read: nothing is left out.
    policy: Option<Policy>,
    today: Date,
    now: Timestamp,
}

impl Retention {
    fn read(journal: &Path) -> Self {
        let now = Timestamp::now();
        Self {
            policy: read_journal_config(journal)
                .ok()
                .map(|read| policy_from_journal_config(&read.config.unwrap_or_else(Map::new))),
            today: owner_zone(journal).to_datetime(now).date(),
            now,
        }
    }

    /// Which of a recording's `files` a lighter export leaves out.
    ///
    /// `files` is what the caller listed in `folder`, with sizes. Media is kept and
    /// `sizes` marked degraded when `folder` can't be checked, or when retention
    /// finds a file that wasn't listed at that size.
    fn omitted_from(
        &self,
        folder: &Path,
        recording: &SegmentId,
        files: &BTreeMap<String, u64>,
        sizes: &mut Sizes,
    ) -> BTreeSet<String> {
        let mut omitted = BTreeSet::new();
        if !files.keys().any(|name| is_processable_media(name)) {
            return omitted;
        }
        match (
            &self.policy,
            scan_segment_checked(folder, &ClosedHandlerSet, &JournalMedia),
        ) {
            (Some(policy), Ok(checked)) => {
                let target = Target {
                    day: recording.day.clone(),
                    stream: recording.stream.clone(),
                    dir: recording.dir.clone(),
                };
                let inspection = inspect_grouped(
                    &checked,
                    &target,
                    recording.layout,
                    policy,
                    self.today,
                    self.now,
                    DecisionPurpose::OffloadProposal,
                );
                for eligible in inspection.eligible() {
                    if files.get(eligible.name()) == Some(&eligible.bytes()) {
                        omitted.insert(eligible.name().to_owned());
                    } else {
                        sizes.degraded = true;
                    }
                }
            }
            _ => sizes.degraded = true,
        }
        for (name, bytes) in files {
            if omitted.contains(name) {
                sizes.omitted.add(*bytes);
            } else if is_processable_media(name) {
                sizes.held.add(*bytes);
            }
        }
        omitted
    }
}

/// Read the journal's offload catalog counts without missing v2 manifests.
///
/// `still_here` says whether a journal file is in the journal now. One that is
/// doesn't count as offloaded, because its bytes are still here.
pub fn summarize_offload_catalog(
    journal: &Path,
    day_window: Option<&DayWindow>,
    still_here: impl Fn(&str) -> bool,
) -> OffloadCatalogCounts {
    let catalog = catalog_journal(journal);
    let mut counts = OffloadCatalogCounts {
        // A line cut from the record may have named something the counts leave out.
        degraded: catalog.degraded() || had_a_line_cut(journal),
        ..OffloadCatalogCounts::default()
    };
    for day in &catalog.days {
        if day_window.is_some_and(|window| !window.contains_day(&day.day)) {
            continue;
        }
        counts.degraded |= day.degraded();
        let mut day_has_offloaded = false;
        for seg in &day.segments {
            counts.degraded |= seg.degraded();
            for witness in &seg.active {
                let folder = SegmentId {
                    day: day.day.clone(),
                    stream: seg.stream.clone(),
                    dir: witness
                        .segment_dir
                        .clone()
                        .unwrap_or_else(|| seg.segment.clone()),
                    layout: witness.layout.unwrap_or(if seg.stream == "_default" {
                        SegmentLayout::Direct
                    } else {
                        SegmentLayout::Named
                    }),
                }
                .relative_prefix();
                if still_here(&format!("{folder}/{}", witness.file.name)) {
                    continue;
                }
                // What the owner erased is not theirs to bring back. Only a record
                // that names its folder can say which that was.
                if witness.layout.is_some()
                    && witness.segment_dir.is_some()
                    && recording_erased(&journal.join(&folder))
                {
                    continue;
                }
                counts
                    .repositories
                    .entry(day.day.clone())
                    .or_default()
                    .insert(witness.repository_id.clone());
                day_has_offloaded = true;
                counts.files = counts.files.saturating_add(1);
                counts.bytes = counts.bytes.saturating_add(witness.file.bytes);
            }
        }
        counts.days = counts.days.saturating_add(u64::from(day_has_offloaded));
    }
    counts
}

/// Evaluate offload's grouped retention eligibility over `inventory`.
///
/// Fails closed: if `config/journal.json` is corrupt/unreadable or a segment
/// directory cannot be checked cleanly, `measurement_degraded` is set to `true`
/// and zero files from the unreadable scope are omitted.
pub fn evaluate_lighter_export(
    journal: &Path,
    inventory: &Inventory,
    day_window: Option<&DayWindow>,
    cancel: Option<&AtomicBool>,
) -> Result<LighterExportPlan, EligibilityError> {
    let mut sizes = Sizes::default();
    let mut listed = BTreeSet::new();
    // Group chronicle segment files so each segment directory is scanned once.
    let mut recordings: BTreeMap<SegmentId, BTreeMap<String, u64>> = BTreeMap::new();
    for entry in inventory.entries() {
        let member = entry.member_name().as_str();
        if day_window.is_some_and(|window| !window.contains_member(member)) {
            continue;
        }
        listed.insert(member);
        sizes.full.add(entry.size());
        if let Some((folder, name)) = member.rsplit_once('/')
            && let Some(recording) = segment_folder(folder)
        {
            recordings
                .entry(recording)
                .or_default()
                .insert(name.to_owned(), entry.size());
        }
    }
    if is_cancelled(cancel) {
        return Err(EligibilityError::Cancelled);
    }

    let already_offloaded =
        summarize_offload_catalog(journal, day_window, |member| listed.contains(member));
    let retention = Retention::read(journal);
    sizes.degraded = retention.policy.is_none();
    let mut omitted_members = BTreeSet::new();
    for (recording, files) in &recordings {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }
        let folder = recording.relative_prefix();
        for name in retention.omitted_from(&journal.join(&folder), recording, files, &mut sizes) {
            omitted_members.insert(format!("{folder}/{name}"));
        }
    }
    Ok(LighterExportPlan {
        omitted_members,
        breakdown: sizes.breakdown(already_offloaded),
    })
}

/// Stream a read-only size and lighter-export breakdown directly over a live
/// journal without freezing an archive inventory or opening every file.
///
/// Always finishes: a link, a pipe, a name that isn't UTF-8, and anything it
/// can't open or that has gone are skipped.
///
/// Emits incremental [`EstimateProgress`] updates throughout the walk so long
/// journals move the progress indicator immediately rather than sitting at 0/0.
pub fn estimate_live_export(
    journal: &Path,
    on_progress: impl FnMut(EstimateProgress),
) -> ExportBreakdown {
    let retention = Retention::read(journal);
    let mut walk = LiveWalk {
        sizes: Sizes {
            degraded: retention.policy.is_none(),
            ..Sizes::default()
        },
        retention,
        days_scanned: 0,
        days_total: 0,
        segments_scanned: 0,
        since_last_report: 0,
        on_progress,
    };
    match fs::read_dir(journal) {
        Ok(entries) => {
            // `chronicle` first, so days and media totals appear immediately.
            let mut entries: Vec<_> = entries.flatten().collect();
            entries.sort_by_key(|entry| (entry.file_name() != "chronicle", entry.file_name()));
            walk.measure("", journal, entries, false);
        }
        Err(_) => walk.sizes.degraded = true,
    }
    let already_offloaded = summarize_offload_catalog(journal, None, |member| {
        journal
            .join(member)
            .symlink_metadata()
            .is_ok_and(|meta| meta.is_file())
    });
    walk.report();
    walk.sizes.breakdown(already_offloaded)
}

/// One pass over a journal that may be changing.
struct LiveWalk<F> {
    retention: Retention,
    sizes: Sizes,
    days_scanned: u64,
    days_total: u64,
    segments_scanned: u64,
    since_last_report: u64,
    on_progress: F,
}

impl<F: FnMut(EstimateProgress)> LiveWalk<F> {
    fn report(&mut self) {
        self.since_last_report = 0;
        (self.on_progress)(EstimateProgress {
            segments_scanned: self.segments_scanned,
            segments_total: 0,
            files_measured: self.sizes.full.files,
            files_total: 0,
            full_bytes_so_far: self.sizes.full.bytes,
            light_bytes_so_far: self.sizes.full.without(self.sizes.omitted).bytes,
            processed_media_bytes_so_far: self.sizes.omitted.bytes,
            days_scanned: self.days_scanned,
            days_total: self.days_total,
        });
    }

    fn folder(&mut self, member: &str, path: &Path) {
        let Ok(entries) = fs::read_dir(path) else {
            return;
        };
        let entries = entries.flatten();
        if member == "chronicle" {
            // Listed whole, so a day that arrives later can't pass the total.
            let mut entries: Vec<_> = entries.collect();
            entries.sort_by_key(fs::DirEntry::file_name);
            self.days_total = entries.iter().filter(|entry| is_day_folder(entry)).count() as u64;
            self.report();
            self.measure(member, path, entries, false);
        } else if crate::deny::library_photo_segment(member) {
            let entries: Vec<_> = entries.collect();
            let waiting = photo_is_waiting(member, &entries);
            self.measure(member, path, entries, waiting);
        } else {
            self.measure(member, path, entries, false);
        }
    }

    /// Measure a folder's entries, and every folder below it.
    fn measure(
        &mut self,
        member: &str,
        path: &Path,
        entries: impl IntoIterator<Item = fs::DirEntry>,
        photo_waits: bool,
    ) {
        let recording = segment_folder(member);
        let mut files = BTreeMap::new();
        for entry in entries {
            let (Ok(kind), Ok(name)) = (entry.file_type(), entry.file_name().into_string()) else {
                continue;
            };
            if !kind.is_file() && !kind.is_dir() {
                continue;
            }
            if photo_waits && !(kind.is_file() && copied_while_photo_waits(Path::new(&name))) {
                continue;
            }
            let child = if member.is_empty() {
                name.clone()
            } else {
                format!("{member}/{name}")
            };
            if deny_member(&child, kind.is_file()) {
                continue;
            }
            if kind.is_dir() {
                self.folder(&child, &entry.path());
                if member == "chronicle" && is_day_key(&name) {
                    self.days_scanned = self.days_scanned.saturating_add(1);
                    self.report();
                }
                continue;
            }
            // `entry.metadata` can be out of date on Windows.
            let Ok(meta) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            self.sizes.full.add(meta.len());
            self.since_last_report = self.since_last_report.saturating_add(1);
            if self.since_last_report >= 256 {
                self.report();
            }
            if recording.is_some() {
                files.insert(name, meta.len());
            }
        }
        if let Some(recording) = recording {
            self.retention
                .omitted_from(path, &recording, &files, &mut self.sizes);
            self.segments_scanned = self.segments_scanned.saturating_add(1);
        }
    }
}

fn is_day_folder(entry: &fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|kind| kind.is_dir())
        && entry.file_name().to_str().is_some_and(is_day_key)
}

/// Whether the photo in this folder still waits to be approved. It does when its
/// result can't be read.
fn photo_is_waiting(member: &str, entries: &[fs::DirEntry]) -> bool {
    let find = |name: &str| entries.iter().find(|entry| entry.file_name() == name);
    let read = |entry: &fs::DirEntry| {
        // Opening a pipe would wait for its writer.
        if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
            return None;
        }
        let mut bytes = Vec::new();
        let file = fs::File::open(entry.path()).ok()?;
        file.take(4096).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    };
    library_photo::<Infallible>(
        member,
        || find(LIBRARY_PHOTO_INPUT).is_some(),
        || Ok(find(LIBRARY_PHOTO_RESULT).and_then(read)),
    ) == Ok(LibraryPhoto::Waiting)
}

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::Acquire))
}

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "unit tests for lighter-export eligibility"
)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicU64;

    use serde_json::json;
    use solstone_core_retention::archive_catalog::OffloadFile;

    use super::*;
    use crate::ArchiveSource;

    struct TempJournal(PathBuf);

    impl TempJournal {
        fn new(name: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "solstone-export-elig-{name}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("create temp journal");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn write(&self, rel: &str, bytes: &[u8]) {
            let full = self.0.join(rel);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("create parents");
            }
            fs::write(full, bytes).expect("write fixture");
        }
    }

    impl Drop for TempJournal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// What a handler writes beside media of `input_size` bytes.
    fn processing_record(handler: &str, state: &str, input_size: u64) -> String {
        let mut record = json!({
            "schema": "solstone.processing.v1",
            "handler": handler,
            "state": state,
            "input_size": input_size,
            "attempted_at": "2026-11-26T10:00:00Z"
        });
        match state {
            "empty" => record["reason_code"] = json!("no_speech"),
            "failed" => record["reason_code"] = json!("decode_failed"),
            _ => {}
        }
        let mut text = format!("{}\n", json!({"_solstone_processing": record}));
        if state == "analyzed" {
            let row = if handler == "describe" {
                json!({"timestamp": 0.0, "analysis": {"primary": "a page"}})
            } else {
                json!({"start": 0.0, "end": 1.2, "text": "hello world"})
            };
            text.push_str(&format!("{row}\n"));
        }
        text
    }

    fn processed_audio_sidecar(input_size: u64) -> String {
        processing_record("transcribe", "analyzed", input_size)
    }

    fn empty_audio_sidecar(input_size: u64) -> String {
        processing_record("transcribe", "empty", input_size)
    }

    /// The export's plan for a journal, once the live size has matched it.
    fn agreed_plan(journal: &TempJournal) -> LighterExportPlan {
        let source = ArchiveSource::open_live(journal.path()).expect("open live source");
        let plan = evaluate_lighter_export(journal.path(), source.inventory(), None, None)
            .expect("evaluate");
        assert_eq!(
            estimate_live_export(journal.path(), |_| {}),
            plan.breakdown,
            "the live size is the export's"
        );
        plan
    }

    fn bucket(bytes: u64, files: u64) -> PopulationBucket {
        PopulationBucket { bytes, files }
    }

    #[test]
    fn lighter_export_omits_only_proven_processed_media_and_keeps_photos_imports_unprocessed() {
        let journal = TempJournal::new("four-pop");
        journal.write("config/journal.json", br#"{"schema": 1}"#);
        // 1. Proven processed audio segment -> eligible to omit in lighter export.
        journal.write(
            "chronicle/20261125/mic/090000_60/audio.flac",
            &vec![b'A'; 4000],
        );
        journal.write(
            "chronicle/20261125/mic/090000_60/audio.jsonl",
            processed_audio_sidecar(4000).as_bytes(),
        );
        // 2. Imported audio segment that IS processed -> also omitted in lighter export.
        journal.write(
            "chronicle/20261125/import.plaud/100000_60/audio.m4a",
            &vec![b'P'; 3000],
        );
        journal.write(
            "chronicle/20261125/import.plaud/100000_60/audio.jsonl",
            processed_audio_sidecar(3000).as_bytes(),
        );
        // 3. Unprocessed audio segment (no sidecar) -> MUST stay in both modes.
        journal.write(
            "chronicle/20261125/mic/110000_60/audio.flac",
            &vec![b'U'; 2000],
        );
        // 4. Still photo & kept import original -> MUST stay in both modes.
        journal.write(
            "chronicle/20261125/photos/120000_0/photo.jpg",
            &vec![b'J'; 1500],
        );
        journal.write("imports/20261125_120000/original.pdf", &vec![b'D'; 1000]);

        // 5. Already offloaded recording on another day (only in backup).
        solstone_core_offload::ledger::v1_sample::append_v1_archive(
            journal.path(),
            "20261120",
            "mic",
            "080000_60",
            "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
            &[OffloadFile {
                name: "audio.flac".to_owned(),
                bytes: 50_000,
                sha256: "0".repeat(64),
            }],
            1_763_625_600,
        )
        .expect("append offload event");

        let source = ArchiveSource::open(journal.path()).expect("open source");
        let plan = evaluate_lighter_export(journal.path(), source.inventory(), None, None)
            .expect("evaluate");

        assert!(
            plan.omitted_members
                .contains("chronicle/20261125/mic/090000_60/audio.flac")
        );
        assert!(
            plan.omitted_members
                .contains("chronicle/20261125/import.plaud/100000_60/audio.m4a")
        );
        assert_eq!(plan.omitted_members.len(), 2);

        let b = plan.breakdown;
        assert!(!b.measurement_degraded);
        assert_eq!(b.processed_media_omitted.files, 2);
        assert_eq!(b.processed_media_omitted.bytes, 7000);
        assert_eq!(b.unprocessed_or_failed_media.files, 1);
        assert_eq!(b.unprocessed_or_failed_media.bytes, 2000);
        assert_eq!(
            b.full_bytes,
            b.light_bytes + b.processed_media_omitted.bytes
        );
        assert_eq!(
            b.light_bytes,
            b.unprocessed_or_failed_media.bytes + b.kept_non_media.bytes
        );
        assert_eq!(b.already_offloaded.days, 1);
        assert_eq!(b.already_offloaded.files, 1);
        assert_eq!(b.already_offloaded.bytes, 50_000);
        assert!(!b.already_offloaded.degraded);

        // A line was once cut from the record, and may have named something.
        journal.write("health/offload/20261120.wedged-1-cut.txt", b"{");
        assert!(summarize_offload_catalog(journal.path(), None, |_| false).degraded);
    }

    /// Erased after it moved, a recording isn't the owner's to bring back, so an
    /// export doesn't say it is missing. One whose folder is gone still counts:
    /// nobody chose that.
    #[test]
    fn what_the_owner_erased_after_it_moved_is_not_counted() {
        for (stream, layout, erased) in [
            ("_default", "direct", "chronicle/20260101/010000_001_full"),
            ("mic", "named", "chronicle/20260101/mic/010000_001_full"),
        ] {
            let journal = TempJournal::new(&format!("erased-{layout}"));
            let moved = json!({
                "event_kind": "offload_archive_v2",
                "schema_version": 2,
                "time": 2,
                "day": "20260101",
                "stream": stream,
                "segment": "010000_001",
                "segment_dir": "010000_001_full",
                "layout": layout,
                "journal_id": "native-root-v1:unix:0000000000000001:0000000000000002",
                "repository_id": "c".repeat(64),
                "snapshot_id": "b".repeat(64),
                "manifest_id": "manifest",
                "files": [{
                    "witness_id": "witness",
                    "name": "clip.webm",
                    "bytes": 11,
                    "sha256": "a".repeat(64),
                    "archive_path": "/stage/clip.webm",
                    "processing": {"record": null, "has_analysis_row": true}
                }]
            });
            journal.write(
                "health/offload/20260101.jsonl",
                format!("{moved}\n").as_bytes(),
            );
            let counted = || {
                let counts = summarize_offload_catalog(journal.path(), None, |_| false);
                (counts.days, counts.files, counts.bytes, counts.degraded)
            };
            assert_eq!(counted(), (1, 1, 11, false), "{layout}: its folder is gone");
            journal.write(&format!("{erased}/audio.jsonl"), b"{}");
            assert_eq!(counted(), (1, 1, 11, false), "{layout}: still wanted");
            journal.write(&format!("{erased}/tombstone.json"), b"{}");
            assert_eq!(counted(), (0, 0, 0, false), "{layout}: erased");
        }
    }

    #[test]
    fn corrupt_offload_ledger_and_corrupt_config_fail_closed() {
        let journal = TempJournal::new("fail-closed");
        journal.write("config/journal.json", b"{corrupt json");
        journal.write(
            "chronicle/20261125/mic/090000_60/audio.flac",
            &vec![b'A'; 4000],
        );
        journal.write(
            "chronicle/20261125/mic/090000_60/audio.jsonl",
            processed_audio_sidecar(4000).as_bytes(),
        );
        journal.write("health/offload/20261120.jsonl", b"{not valid jsonl\n");

        let source = ArchiveSource::open(journal.path()).expect("open source");
        let plan = evaluate_lighter_export(journal.path(), source.inventory(), None, None)
            .expect("evaluate");

        assert!(plan.breakdown.measurement_degraded);
        assert!(plan.breakdown.already_offloaded.degraded);
        assert!(
            plan.omitted_members.is_empty(),
            "corrupt config must fail closed and omit nothing"
        );
        assert_eq!(plan.breakdown.light_bytes, plan.breakdown.full_bytes);
    }

    #[test]
    fn preserve_all_keeps_empty_audio_in_lighter_export() {
        let journal = TempJournal::new("preserve-all");
        journal.write(
            "chronicle/20261125/mic/090000_60/audio.flac",
            &vec![b'E'; 1200],
        );
        journal.write(
            "chronicle/20261125/mic/090000_60/audio.jsonl",
            empty_audio_sidecar(1200).as_bytes(),
        );

        journal.write(
            "config/journal.json",
            br#"{"transcribe":{"preserve_all":true}}"#,
        );
        let source = ArchiveSource::open(journal.path()).expect("open");
        let kept_plan = evaluate_lighter_export(journal.path(), source.inventory(), None, None)
            .expect("evaluate preserve_all=true");
        assert!(kept_plan.omitted_members.is_empty());

        journal.write(
            "config/journal.json",
            br#"{"transcribe":{"preserve_all":false}}"#,
        );
        let source2 = ArchiveSource::open(journal.path()).expect("open");
        let omit_plan = evaluate_lighter_export(journal.path(), source2.inventory(), None, None)
            .expect("evaluate preserve_all=false");
        assert!(
            omit_plan
                .omitted_members
                .contains("chronicle/20261125/mic/090000_60/audio.flac")
        );
    }

    #[test]
    fn the_live_size_and_the_export_agree_on_every_kind_of_file() {
        #[derive(Clone, Copy, PartialEq)]
        enum Fate {
            /// In a whole export, left out of a lighter one.
            Omitted,
            /// Media still to be processed, in both.
            Held,
            /// Anything else, in both.
            Kept,
            /// In neither.
            NotCopied,
        }
        use Fate::{Held, Kept, NotCopied, Omitted};

        let mut table: Vec<(String, Vec<u8>, Fate)> = Vec::new();
        for (folder, media, handler, state, bytes, fate) in [
            (
                "chronicle/20261125/mic/090000_60",
                "audio.flac",
                "transcribe",
                "analyzed",
                4000,
                Omitted,
            ),
            (
                "chronicle/20261125/mic/091000_60",
                "audio.flac",
                "transcribe",
                "empty",
                1200,
                Omitted,
            ),
            (
                "chronicle/20261125/mic/092000_60",
                "audio.flac",
                "transcribe",
                "failed",
                1100,
                Held,
            ),
            (
                "chronicle/20261125/screen/090000_60",
                "screen.mp4",
                "describe",
                "analyzed",
                9000,
                Omitted,
            ),
            (
                "chronicle/20261125/screen/091000_60",
                "screen.mp4",
                "describe",
                "failed",
                8000,
                Held,
            ),
            // Directly under a day, and from an import.
            (
                "chronicle/20261125/100000_60",
                "audio.m4a",
                "transcribe",
                "analyzed",
                2100,
                Omitted,
            ),
            (
                "chronicle/20261125/import.plaud/100000_60",
                "audio.m4a",
                "transcribe",
                "analyzed",
                3000,
                Omitted,
            ),
            // A still image nothing has read holds what shares its folder.
            (
                "chronicle/20261125/mic/110000_60",
                "audio.flac",
                "transcribe",
                "analyzed",
                700,
                Held,
            ),
            (
                "chronicle/20261125/photos/120000_0",
                "audio.flac",
                "transcribe",
                "analyzed",
                600,
                Held,
            ),
            // Named like a recording, but not where a recording lives.
            (
                "chronicle/20261125/observer/failed/120000_1",
                "audio.flac",
                "transcribe",
                "analyzed",
                310,
                Kept,
            ),
            (
                "chronicle/20261125/health/120000_1",
                "audio.flac",
                "transcribe",
                "analyzed",
                320,
                Kept,
            ),
            (
                "chronicle/20261125/talents/120000_1",
                "audio.flac",
                "transcribe",
                "analyzed",
                330,
                Kept,
            ),
            (
                "chronicle/keepsakes/120000_1",
                "audio.flac",
                "transcribe",
                "analyzed",
                340,
                Kept,
            ),
            (
                "chronicle/keepsakes/mic/120000_1",
                "audio.flac",
                "transcribe",
                "analyzed",
                350,
                Kept,
            ),
            (
                "imports/20261125/120000_1",
                "audio.flac",
                "transcribe",
                "analyzed",
                360,
                Kept,
            ),
        ] {
            let stem = media.rsplit_once('.').unwrap().0;
            table.push((format!("{folder}/{media}"), vec![b'm'; bytes], fate));
            table.push((
                format!("{folder}/{stem}.jsonl"),
                processing_record(handler, state, bytes as u64).into_bytes(),
                Kept,
            ));
        }
        for (member, bytes, fate) in [
            ("chronicle/20261125/mic/093000_60/audio.flac", 2000, Held),
            // Backed up and removed, then brought back.
            ("chronicle/20261120/mic/081000_60/audio.flac", 500, Held),
            ("chronicle/20261125/mic/110000_60/photo.jpg", 1500, Kept),
            ("chronicle/20261125/mic/090000_60/clips/part.flac", 80, Kept),
            ("chronicle/20261125/mic/note.txt", 11, Kept),
            ("chronicle/20261125/note.txt", 12, Kept),
            ("chronicle/note.txt", 13, Kept),
            ("note.txt", 14, Kept),
            ("imports/20261125_120000/original.pdf", 1000, Kept),
            ("entities/ada/entity.json", 15, Kept),
            // Waiting for approval.
            (
                "chronicle/20261125/photos/120000_0/original.jpg",
                900,
                NotCopied,
            ),
            (
                "chronicle/20261125/photos/120000_0/library_photo.jpg",
                901,
                NotCopied,
            ),
            (
                "chronicle/20261125/photos/120000_0/library_photo_input.json",
                2,
                NotCopied,
            ),
            (
                "chronicle/20261125/photos/120000_0/image_transcript.md",
                16,
                NotCopied,
            ),
            (
                "chronicle/20261125/photos/120000_0/parts/tile.jpg",
                17,
                NotCopied,
            ),
            // Approved, with its private input still there.
            ("chronicle/20261125/photos/130000_0/original.jpg", 950, Kept),
            (
                "chronicle/20261125/photos/130000_0/library_photo.jpg",
                951,
                NotCopied,
            ),
            (
                "chronicle/20261125/photos/130000_0/library_photo_input.json",
                2,
                NotCopied,
            ),
            ("talents/planning/1767268800000.jsonl", 18, Kept),
            ("talents/planning/1767268900000_active.jsonl", 19, NotCopied),
            (".pds-restore-a1b2/live/signing.key", 700, NotCopied),
            (".trash/20261124/mic/090000_60/audio.flac", 5000, NotCopied),
            ("cache/tile.bin", 20, NotCopied),
            ("indexer/search.sqlite", 21, NotCopied),
        ] {
            table.push((member.to_owned(), vec![b'x'; bytes], fate));
        }
        for (member, text) in [
            (
                "config/journal.json",
                r#"{"transcribe":{"preserve_all":false}}"#,
            ),
            (
                "chronicle/20261125/photos/120000_0/library_photo_result.json",
                r#"{"status":"asked"}"#,
            ),
            (
                "chronicle/20261125/photos/130000_0/library_photo_result.json",
                r#"{"status":"kept"}"#,
            ),
        ] {
            table.push((member.to_owned(), text.as_bytes().to_vec(), Kept));
        }

        let journal = TempJournal::new("every-kind");
        for (member, bytes, _) in &table {
            journal.write(member, bytes);
        }
        for (segment, bytes) in [("080000_60", 50_000), ("081000_60", 500)] {
            solstone_core_offload::ledger::v1_sample::append_v1_archive(
                journal.path(),
                "20261120",
                "mic",
                segment,
                &"ab".repeat(32),
                &[OffloadFile {
                    name: "audio.flac".to_owned(),
                    bytes,
                    sha256: "0".repeat(64),
                }],
                1_763_625_600,
            )
            .expect("append offload event");
        }
        let ledger = "health/offload/20261120.jsonl";
        table.push((
            ledger.to_owned(),
            fs::read(journal.path().join(ledger)).expect("read ledger"),
            Kept,
        ));

        let members = |of: &[Fate]| -> BTreeSet<String> {
            table
                .iter()
                .filter(|(_, _, fate)| of.contains(fate))
                .map(|(member, _, _)| member.clone())
                .collect()
        };
        let total = |of: &[Fate]| {
            let mut sum = PopulationBucket::default();
            for (_, bytes, _) in table.iter().filter(|(_, _, fate)| of.contains(fate)) {
                sum.add(bytes.len() as u64);
            }
            sum
        };

        let source = ArchiveSource::open_live(journal.path()).expect("open live source");
        let copied: BTreeSet<String> = source
            .inventory()
            .entries()
            .iter()
            .map(|entry| entry.member_name().as_str().to_owned())
            .collect();
        assert_eq!(copied, members(&[Omitted, Held, Kept]));

        let plan = agreed_plan(&journal);
        assert_eq!(plan.omitted_members, members(&[Omitted]));
        let (full, light) = (total(&[Omitted, Held, Kept]), total(&[Held, Kept]));
        assert_eq!(
            plan.breakdown,
            ExportBreakdown {
                full_bytes: full.bytes,
                full_files: full.files,
                light_bytes: light.bytes,
                light_files: light.files,
                processed_media_omitted: bucket(19_300, 5),
                unprocessed_or_failed_media: bucket(12_900, 6),
                kept_non_media: total(&[Kept]),
                already_offloaded: OffloadCatalogCounts {
                    repositories: [("20261120".into(), [None].into())].into(),
                    days: 1,
                    files: 1,
                    bytes: 50_000,
                    degraded: false,
                },
                measurement_degraded: false,
            }
        );
    }

    #[test]
    fn a_waiting_photo_stays_out_of_the_size_whatever_its_folder_is_called() {
        let journal = TempJournal::new("photo-folder-name");
        let folder = "chronicle/20261125/photos/asset-1";
        journal.write(&format!("{folder}/original.jpg"), &[b'p'; 900]);
        journal.write(&format!("{folder}/library_photo_input.json"), b"{}");
        journal.write(&format!("{folder}/audio.flac"), &[b'a'; 40]);

        let breakdown = agreed_plan(&journal).breakdown;
        assert_eq!((breakdown.full_bytes, breakdown.full_files), (40, 1));
        assert_eq!(breakdown.kept_non_media, bucket(40, 1));
    }

    #[test]
    fn a_recording_inside_another_is_sized_as_the_export_treats_it() {
        let journal = TempJournal::new("nested-recording");
        let inner = "chronicle/20261125/090000_60/091000_60";
        let sidecar = processed_audio_sidecar(4000);
        journal.write(&format!("{inner}/audio.flac"), &[b'a'; 4000]);
        journal.write(&format!("{inner}/audio.jsonl"), sidecar.as_bytes());

        let plan = agreed_plan(&journal);
        assert_eq!(
            plan.omitted_members,
            BTreeSet::from([format!("{inner}/audio.flac")])
        );
        assert_eq!(plan.breakdown.processed_media_omitted, bucket(4000, 1));
        assert_eq!(plan.breakdown.light_bytes, sidecar.len() as u64);
    }

    #[test]
    fn media_retention_finds_but_the_copy_leaves_out_marks_the_size_degraded() {
        let journal = TempJournal::new("denied-media");
        let folder = "chronicle/20261125/mic/090000_60";
        for name in ["audio", ".removing_audio"] {
            journal.write(&format!("{folder}/{name}.flac"), &[b'a'; 400]);
            journal.write(
                &format!("{folder}/{name}.jsonl"),
                processed_audio_sidecar(400).as_bytes(),
            );
        }

        let plan = agreed_plan(&journal);
        assert_eq!(
            plan.omitted_members,
            BTreeSet::from([format!("{folder}/audio.flac")])
        );
        assert_eq!(plan.breakdown.full_files, 2);
        assert!(plan.breakdown.measurement_degraded);
    }

    #[test]
    fn the_live_size_reports_each_day_and_measures_recordings_first() {
        let journal = TempJournal::new("progress");
        for (day, bytes) in [("20261123", 100), ("20261124", 200), ("20261125", 300)] {
            let member = format!("chronicle/{day}/mic/090000_60/audio.flac");
            journal.write(&member, &vec![b'a'; bytes]);
        }
        journal.write("awareness/first-by-name.json", &[b'x'; 7]);
        journal.write("chronicle/keepsakes/note.txt", &[b'x'; 5]);

        let mut reports = Vec::new();
        estimate_live_export(journal.path(), |report| {
            reports.push((
                report.days_scanned,
                report.days_total,
                report.full_bytes_so_far,
            ));
        });
        assert_eq!(
            reports,
            [
                (0, 3, 0),
                (1, 3, 100),
                (2, 3, 300),
                (3, 3, 600),
                (3, 3, 612)
            ]
        );
    }

    #[test]
    fn the_live_size_finishes_while_the_journal_changes_under_it() {
        let journal = TempJournal::new("changing");
        let audio = |day: &str| format!("chronicle/{day}/mic/090000_60/audio.flac");
        journal.write(&audio("20261123"), &[b'a'; 100]);
        journal.write(&audio("20261124"), &[b'a'; 200]);
        journal.write(&audio("20261125"), &[b'a'; 300]);
        journal.write("entities/ada/entity.json", &[b'x'; 5]);
        journal.write("notes/loose.txt", &[b'x'; 7]);

        let mut changed = false;
        let breakdown = estimate_live_export(journal.path(), |_| {
            if changed {
                return;
            }
            // The root and `chronicle` are listed by now, and nothing in them is.
            changed = true;
            fs::remove_dir_all(journal.path().join("chronicle/20261124")).expect("remove a day");
            fs::remove_dir_all(journal.path().join("notes")).expect("remove a folder");
            journal.write("chronicle/20261125/mic/091000_60/audio.flac", &[b'a'; 11]);
        });
        assert!(changed);
        assert_eq!((breakdown.full_bytes, breakdown.full_files), (416, 4));
        assert_eq!(breakdown.unprocessed_or_failed_media, bucket(411, 3));
        assert!(!breakdown.measurement_degraded);
    }

    #[cfg(unix)]
    #[test]
    fn the_live_size_skips_links_pipes_and_what_it_cannot_open() {
        use std::os::unix::fs::{PermissionsExt as _, symlink};

        let journal = TempJournal::new("odd-entries");
        let recording = "chronicle/20261125/mic/090000_60";
        journal.write(&format!("{recording}/audio.flac"), &[b'a'; 400]);
        journal.write(
            &format!("{recording}/audio.jsonl"),
            processed_audio_sidecar(400).as_bytes(),
        );
        journal.write("notes/loose.txt", &[b'x'; 7]);
        journal.write("notes/closed/hidden.txt", &[b'x'; 9]);
        let notes = journal.path().join("notes");
        symlink(notes.join("loose.txt"), notes.join("file-link")).expect("link a file");
        symlink(journal.path().join("chronicle"), notes.join("folder-link"))
            .expect("link a folder");
        nix::unistd::mkfifo(&notes.join("pipe"), nix::sys::stat::Mode::S_IRWXU).expect("make pipe");
        let closed = notes.join("closed");
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).expect("close a folder");
        let breakdown = estimate_live_export(journal.path(), |_| {});
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).expect("open it again");

        // The superuser can open anything.
        let closed_files = u64::from(nix::unistd::Uid::effective().is_root());
        assert_eq!(breakdown.full_files, 3 + closed_files);
        assert_eq!(breakdown.processed_media_omitted, bucket(400, 1));
        assert!(!breakdown.measurement_degraded);
    }

    /// Other systems refuse to make such a name.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_that_is_not_text_is_skipped_and_holds_its_recording() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt as _;

        let journal = TempJournal::new("bad-names");
        for folder in [
            "chronicle/20261125/mic/090000_60",
            "chronicle/20261125/mic/091000_60",
        ] {
            journal.write(&format!("{folder}/audio.flac"), &[b'a'; 400]);
            journal.write(
                &format!("{folder}/audio.jsonl"),
                processed_audio_sidecar(400).as_bytes(),
            );
        }
        journal.write("notes/loose.txt", &[b'x'; 7]);
        let bad = OsStr::from_bytes(b"bad-\xff.txt");
        fs::write(journal.path().join("notes").join(bad), b"x").expect("write outside");
        let clean = estimate_live_export(journal.path(), |_| {});
        assert_eq!(clean.full_files, 5);
        assert_eq!(clean.processed_media_omitted, bucket(800, 2));
        assert!(!clean.measurement_degraded);

        let recording = journal.path().join("chronicle/20261125/mic/091000_60");
        fs::write(recording.join(bad), b"x").expect("write inside");
        let held = estimate_live_export(journal.path(), |_| {});
        assert_eq!(held.full_files, 5);
        assert_eq!(held.processed_media_omitted, bucket(400, 1));
        assert_eq!(held.unprocessed_or_failed_media, bucket(400, 1));
        assert!(held.measurement_degraded);
    }

    #[cfg(unix)]
    #[test]
    fn a_photo_whose_result_cannot_be_read_still_waits() {
        use std::os::unix::fs::{PermissionsExt as _, symlink};

        let journal = TempJournal::new("photo-result");
        let kept = br#"{"status":"kept"}"#;
        for (index, odd) in ["pipe", "link", "damaged", "closed"].iter().enumerate() {
            let folder = format!("chronicle/20261125/photos/1{index}0000_0");
            journal.write(&format!("{folder}/original.jpg"), &[b'p'; 900]);
            journal.write(&format!("{folder}/library_photo_input.json"), b"{}");
            let result = journal
                .path()
                .join(&folder)
                .join("library_photo_result.json");
            match *odd {
                "pipe" => {
                    nix::unistd::mkfifo(&result, nix::sys::stat::Mode::S_IRWXU).expect("make pipe")
                }
                "link" => {
                    journal.write("kept.json", kept);
                    symlink(journal.path().join("kept.json"), &result).expect("link");
                }
                "damaged" => fs::write(&result, b"{").expect("write"),
                // The superuser can read it, so for them there's nothing to test.
                _ if nix::unistd::Uid::effective().is_root() => {}
                _ => {
                    fs::write(&result, kept).expect("write");
                    fs::set_permissions(&result, fs::Permissions::from_mode(0o000)).expect("close");
                }
            }
        }

        let breakdown = estimate_live_export(journal.path(), |_| {});
        // Only the two results that are ordinary files, and the link's target.
        let closed = !nix::unistd::Uid::effective().is_root();
        assert_eq!(breakdown.full_files, 2 + u64::from(closed));
        assert!(breakdown.full_bytes < 900);
    }
}
