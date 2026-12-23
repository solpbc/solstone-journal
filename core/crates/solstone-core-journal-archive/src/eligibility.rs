// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared lighter-export eligibility and four-population measurement.
//!
//! Reuses media offload's exact retention eligibility gate
//! (`solstone_core_retention::grouped::inspect_grouped` with
//! `DecisionPurpose::OffloadProposal`) so the `/app/export/` preview,
//! `/app/export/` preparation, and `solstone journal archive export
//! --without-processed-media` never disagree about a single file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Map;
use solstone_core_format::segment::segment_key;
use solstone_core_journal_config::{owner_zone, read_journal_config};
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_offload::ledger::catalog_journal;
use solstone_core_retention::content::{
    ClosedHandlerSet, HandlerRegistry, JournalMedia, MediaClassifier,
};
use solstone_core_retention::grouped::{DecisionPurpose, inspect_grouped};
use solstone_core_retention::policy::{Policy, policy_from_journal_config};
use solstone_core_retention::receipt::Target;
use solstone_core_retention::scan::scan_segment_checked;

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

/// Backup-only offloaded media counts read from the offload ledger catalog.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct OffloadCatalogCounts {
    pub days: u64,
    pub files: u64,
    pub bytes: u64,
    /// True when any offload ledger file or record was unreadable or corrupt.
    pub degraded: bool,
}

/// Four-population accounting for a journal export.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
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

/// Parse a chronicle segment member (`chronicle/<day>/<seg>/<file>` or
/// `chronicle/<day>/<stream>/<seg>/<file>`) into its segment identity and leaf name.
fn parse_segment_member(member: &str) -> Option<(SegmentId, &str)> {
    let parts: Vec<&str> = member.split('/').collect();
    match parts.as_slice() {
        ["chronicle", day, dir, leaf]
            if is_eight_digit_day(day)
                && *dir != "health"
                && *dir != "talents"
                && segment_key(dir).is_some()
                && !leaf.is_empty() =>
        {
            Some((
                SegmentId {
                    day: (*day).to_owned(),
                    stream: "_default".to_owned(),
                    dir: (*dir).to_owned(),
                    layout: SegmentLayout::Direct,
                },
                *leaf,
            ))
        }
        ["chronicle", day, stream, dir, leaf]
            if is_eight_digit_day(day)
                && *stream != "health"
                && *stream != "talents"
                && segment_key(dir).is_some()
                && !leaf.is_empty() =>
        {
            Some((
                SegmentId {
                    day: (*day).to_owned(),
                    stream: (*stream).to_owned(),
                    dir: (*dir).to_owned(),
                    layout: SegmentLayout::Named,
                },
                *leaf,
            ))
        }
        _ => None,
    }
}

fn is_eight_digit_day(day: &str) -> bool {
    day.len() == 8 && day.bytes().all(|b| b.is_ascii_digit())
}

/// Read the journal's offload catalog counts without missing v2 manifests.
///
/// Any active witness whose exact local member path is still present in
/// `local_members` is excluded from `already_offloaded` because those bytes are
/// still present locally in the journal.
pub fn summarize_offload_catalog(
    journal: &Path,
    local_members: &BTreeSet<&str>,
    day_window: Option<&DayWindow>,
) -> OffloadCatalogCounts {
    let catalog = catalog_journal(journal);
    let mut days = 0u64;
    let mut files = 0u64;
    let mut bytes = 0u64;
    let mut degraded = catalog.degraded();

    for day in &catalog.days {
        if day_window.is_some_and(|window| !window.contains_day(&day.day)) {
            continue;
        }
        if day.degraded() {
            degraded = true;
        }
        let mut day_has_offloaded = false;
        for seg in &day.segments {
            if seg.degraded() {
                degraded = true;
            }
            for witness in &seg.active {
                let dir_name = witness.segment_dir.as_deref().unwrap_or(&seg.segment);
                let local_path = match witness.layout {
                    Some(SegmentLayout::Direct) => {
                        format!("chronicle/{}/{dir_name}/{}", day.day, witness.file.name)
                    }
                    Some(SegmentLayout::Named) => format!(
                        "chronicle/{}/{}/{dir_name}/{}",
                        day.day, seg.stream, witness.file.name
                    ),
                    None if seg.stream == "_default" => {
                        format!("chronicle/{}/{dir_name}/{}", day.day, witness.file.name)
                    }
                    None => format!(
                        "chronicle/{}/{}/{dir_name}/{}",
                        day.day, seg.stream, witness.file.name
                    ),
                };
                if local_members.contains(local_path.as_str()) {
                    continue;
                }
                day_has_offloaded = true;
                files = files.saturating_add(1);
                bytes = bytes.saturating_add(witness.file.bytes);
            }
        }
        if day_has_offloaded {
            days = days.saturating_add(1);
        }
    }

    OffloadCatalogCounts {
        days,
        files,
        bytes,
        degraded,
    }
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
    mut on_progress: impl FnMut(EstimateProgress),
) -> Result<LighterExportPlan, EligibilityError> {
    let mut selected_entries = Vec::new();
    let mut local_members = BTreeSet::new();
    let mut full_bytes = 0u64;
    let mut full_files = 0u64;

    for entry in inventory.entries() {
        let name = entry.member_name().as_str();
        if day_window.is_some_and(|window| !window.contains_member(name)) {
            continue;
        }
        selected_entries.push(entry);
        local_members.insert(name);
        full_bytes = full_bytes.saturating_add(entry.size());
        full_files = full_files.saturating_add(1);
    }

    if is_cancelled(cancel) {
        return Err(EligibilityError::Cancelled);
    }

    let already_offloaded = summarize_offload_catalog(journal, &local_members, day_window);

    let (policy, mut measurement_degraded): (Option<Policy>, bool) =
        match read_journal_config(journal) {
            Ok(read) => {
                let map = read.config.unwrap_or_else(Map::new);
                (Some(policy_from_journal_config(&map)), false)
            }
            Err(_) => (None, true),
        };

    // Group chronicle segment files so each segment directory is scanned once.
    let mut segments: BTreeMap<SegmentId, BTreeMap<String, u64>> = BTreeMap::new();
    for entry in &selected_entries {
        if let Some((seg_id, leaf)) = parse_segment_member(entry.member_name().as_str()) {
            segments
                .entry(seg_id)
                .or_default()
                .insert(leaf.to_owned(), entry.size());
        }
    }

    let now = Timestamp::now();
    let today = owner_zone(journal).to_datetime(now).date();
    let segments_total = segments.len() as u64;
    let mut segments_scanned = 0u64;

    let mut omitted_members = BTreeSet::new();
    let mut processed_media_omitted = PopulationBucket::default();
    let mut unprocessed_or_failed_media = PopulationBucket::default();

    // Non-segment files are always kept (transcripts, notes, photos, imports, settings, creds).
    let segment_file_count: u64 = segments.values().map(|files| files.len() as u64).sum();
    let mut files_measured = full_files.saturating_sub(segment_file_count);

    on_progress(EstimateProgress {
        segments_scanned: 0,
        segments_total,
        files_measured,
        files_total: full_files,
        full_bytes_so_far: full_bytes,
        light_bytes_so_far: full_bytes,
        processed_media_bytes_so_far: 0,
        days_scanned: 0,
        days_total: 0,
    });

    for (seg_id, inv_files) in &segments {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }

        let rel_prefix = seg_id.relative_prefix();
        let seg_path = journal.join(&rel_prefix);

        let has_candidate_media = inv_files.keys().any(|leaf| {
            solstone_core_retention::content::ContentName::new(leaf).is_some_and(|name| {
                JournalMedia.is_owner_media(&name)
                    && ClosedHandlerSet.expected_handler(&name).is_some()
            })
        });

        let mut seg_omitted_names = BTreeSet::new();
        let mut seg_held_media_names = BTreeSet::new();

        if has_candidate_media {
            match (
                &policy,
                scan_segment_checked(&seg_path, &ClosedHandlerSet, &JournalMedia),
            ) {
                (Some(policy), Ok(checked)) => {
                    let target = Target {
                        day: seg_id.day.clone(),
                        stream: seg_id.stream.clone(),
                        dir: seg_id.dir.clone(),
                    };
                    let inspection = inspect_grouped(
                        &checked,
                        &target,
                        seg_id.layout,
                        policy,
                        today,
                        now,
                        DecisionPurpose::OffloadProposal,
                    );
                    for eligible in inspection.eligible() {
                        if inv_files.get(eligible.name()).copied() == Some(eligible.bytes()) {
                            seg_omitted_names.insert(eligible.name().to_owned());
                        } else {
                            // Size changed between inventory and scan: fail closed for this file.
                            measurement_degraded = true;
                            seg_held_media_names.insert(eligible.name().to_owned());
                        }
                    }
                    for found in checked.files() {
                        let name = found.name.as_str();
                        if inv_files.contains_key(name)
                            && !seg_omitted_names.contains(name)
                            && ClosedHandlerSet.expected_handler(&found.name).is_some()
                        {
                            seg_held_media_names.insert(name.to_owned());
                        }
                    }
                }
                _ => {
                    // Config corrupt or segment unreadable: fail closed and keep all owner media.
                    measurement_degraded = true;
                    for leaf in inv_files.keys() {
                        if let Some(content_name) =
                            solstone_core_retention::content::ContentName::new(leaf)
                            && JournalMedia.is_owner_media(&content_name)
                            && ClosedHandlerSet.expected_handler(&content_name).is_some()
                        {
                            seg_held_media_names.insert(leaf.clone());
                        }
                    }
                }
            }
        }

        for name in seg_omitted_names {
            if let Some(&size) = inv_files.get(&name) {
                omitted_members.insert(format!("{rel_prefix}/{name}"));
                processed_media_omitted.bytes = processed_media_omitted.bytes.saturating_add(size);
                processed_media_omitted.files = processed_media_omitted.files.saturating_add(1);
            }
        }
        for name in seg_held_media_names {
            if let Some(&size) = inv_files.get(&name) {
                unprocessed_or_failed_media.bytes =
                    unprocessed_or_failed_media.bytes.saturating_add(size);
                unprocessed_or_failed_media.files =
                    unprocessed_or_failed_media.files.saturating_add(1);
            }
        }

        segments_scanned = segments_scanned.saturating_add(1);
        files_measured = files_measured.saturating_add(inv_files.len() as u64);

        if segments_scanned.is_multiple_of(32) || segments_scanned == segments_total {
            on_progress(EstimateProgress {
                segments_scanned,
                segments_total,
                files_measured,
                files_total: full_files,
                full_bytes_so_far: full_bytes,
                light_bytes_so_far: full_bytes.saturating_sub(processed_media_omitted.bytes),
                processed_media_bytes_so_far: processed_media_omitted.bytes,
                days_scanned: 0,
                days_total: 0,
            });
        }
    }

    let light_bytes = full_bytes.saturating_sub(processed_media_omitted.bytes);
    let light_files = full_files.saturating_sub(processed_media_omitted.files);
    let kept_non_media = PopulationBucket {
        bytes: light_bytes.saturating_sub(unprocessed_or_failed_media.bytes),
        files: light_files.saturating_sub(unprocessed_or_failed_media.files),
    };

    Ok(LighterExportPlan {
        omitted_members,
        breakdown: ExportBreakdown {
            full_bytes,
            full_files,
            light_bytes,
            light_files,
            processed_media_omitted,
            unprocessed_or_failed_media,
            kept_non_media,
            already_offloaded,
            measurement_degraded,
        },
    })
}

/// Stream a read-only size and lighter-export breakdown directly over a live
/// journal without freezing an archive inventory or opening every file.
///
/// Emits incremental [`EstimateProgress`] updates throughout the walk so long
/// journals move the progress indicator immediately rather than sitting at 0/0.
pub fn estimate_live_export(
    journal: &Path,
    day_window: Option<&DayWindow>,
    cancel: Option<&AtomicBool>,
    mut on_progress: impl FnMut(EstimateProgress),
) -> Result<ExportBreakdown, EligibilityError> {
    let (policy, mut measurement_degraded): (Option<Policy>, bool) =
        match read_journal_config(journal) {
            Ok(read) => {
                let map = read.config.unwrap_or_else(Map::new);
                (Some(policy_from_journal_config(&map)), false)
            }
            Err(_) => (None, true),
        };
    let now = Timestamp::now();
    let today = owner_zone(journal).to_datetime(now).date();

    let days_total = count_chronicle_days(journal, day_window);
    let mut state = LiveEstimateAcc {
        days_total,
        policy: policy.as_ref(),
        today,
        now,
        measurement_degraded,
        ..LiveEstimateAcc::default()
    };
    on_progress(state.progress());

    let top_entries = match fs::read_dir(journal) {
        Ok(entries) => entries,
        Err(_) => {
            state.measurement_degraded = true;
            return Ok(state.finish(summarize_offload_catalog_live(journal, day_window)));
        }
    };

    let mut top_names: Vec<(String, std::path::PathBuf, fs::FileType)> = Vec::new();
    for entry in top_entries.flatten() {
        let raw_name = entry.file_name();
        if solstone_core_journal::is_trash_root_name(raw_name.as_os_str()) {
            continue;
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let Some(name) = raw_name.to_str().map(str::to_owned) else {
            continue;
        };
        top_names.push((name, entry.path(), ft));
    }
    // Walk `chronicle` first so day progress and media totals appear immediately.
    top_names.sort_by(|a, b| {
        let a_chron = a.0 == "chronicle";
        let b_chron = b.0 == "chronicle";
        b_chron.cmp(&a_chron).then_with(|| a.0.cmp(&b.0))
    });

    for (name, path, ft) in top_names {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() && crate::deny::deny_top_level(&name) == crate::deny::DenyAction::TreePrune {
            continue;
        }
        if crate::deny::deny_member(&name, ft.is_file()) {
            continue;
        }
        if ft.is_file() {
            if day_window.is_some_and(|w| !w.contains_member(&name)) {
                continue;
            }
            if let Ok(meta) = fs::symlink_metadata(&path) {
                state.add_file(meta.len(), &mut on_progress);
            }
            continue;
        }
        if !ft.is_dir() {
            continue;
        }
        if name == "chronicle" {
            walk_live_chronicle(&path, day_window, cancel, &mut state, &mut on_progress)?;
        } else {
            walk_live_dir(
                &path,
                &name,
                day_window,
                cancel,
                &mut state,
                &mut on_progress,
            )?;
        }
    }

    if is_cancelled(cancel) {
        return Err(EligibilityError::Cancelled);
    }

    let already_offloaded = summarize_offload_catalog_live(journal, day_window);
    on_progress(state.progress());
    measurement_degraded = state.measurement_degraded;
    let mut breakdown = state.finish(already_offloaded);
    breakdown.measurement_degraded = measurement_degraded;
    Ok(breakdown)
}

#[derive(Default)]
struct LiveEstimateAcc<'a> {
    policy: Option<&'a Policy>,
    today: jiff::civil::Date,
    now: Timestamp,
    days_scanned: u64,
    days_total: u64,
    segments_scanned: u64,
    files_measured: u64,
    full_bytes: u64,
    processed_media_omitted: PopulationBucket,
    unprocessed_or_failed_media: PopulationBucket,
    measurement_degraded: bool,
    since_last_report: u64,
}

impl LiveEstimateAcc<'_> {
    fn progress(&self) -> EstimateProgress {
        EstimateProgress {
            segments_scanned: self.segments_scanned,
            segments_total: 0,
            files_measured: self.files_measured,
            files_total: 0,
            full_bytes_so_far: self.full_bytes,
            light_bytes_so_far: self
                .full_bytes
                .saturating_sub(self.processed_media_omitted.bytes),
            processed_media_bytes_so_far: self.processed_media_omitted.bytes,
            days_scanned: self.days_scanned,
            days_total: self.days_total,
        }
    }

    fn add_file(&mut self, bytes: u64, on_progress: &mut impl FnMut(EstimateProgress)) {
        self.full_bytes = self.full_bytes.saturating_add(bytes);
        self.files_measured = self.files_measured.saturating_add(1);
        self.since_last_report = self.since_last_report.saturating_add(1);
        if self.since_last_report >= 256 {
            self.since_last_report = 0;
            on_progress(self.progress());
        }
    }

    fn finish(self, already_offloaded: OffloadCatalogCounts) -> ExportBreakdown {
        let light_bytes = self
            .full_bytes
            .saturating_sub(self.processed_media_omitted.bytes);
        let light_files = self
            .files_measured
            .saturating_sub(self.processed_media_omitted.files);
        let kept_non_media = PopulationBucket {
            bytes: light_bytes.saturating_sub(self.unprocessed_or_failed_media.bytes),
            files: light_files.saturating_sub(self.unprocessed_or_failed_media.files),
        };
        ExportBreakdown {
            full_bytes: self.full_bytes,
            full_files: self.files_measured,
            light_bytes,
            light_files,
            processed_media_omitted: self.processed_media_omitted,
            unprocessed_or_failed_media: self.unprocessed_or_failed_media,
            kept_non_media,
            already_offloaded,
            measurement_degraded: self.measurement_degraded,
        }
    }
}

fn count_chronicle_days(journal: &Path, day_window: Option<&DayWindow>) -> u64 {
    let Ok(entries) = fs::read_dir(journal.join("chronicle")) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !is_eight_digit_day(&name) {
            continue;
        }
        if day_window.is_some_and(|w| !w.contains_day(&name)) {
            continue;
        }
        total = total.saturating_add(1);
    }
    total
}

fn walk_live_chronicle(
    chronicle_dir: &Path,
    day_window: Option<&DayWindow>,
    cancel: Option<&AtomicBool>,
    state: &mut LiveEstimateAcc<'_>,
    on_progress: &mut impl FnMut(EstimateProgress),
) -> Result<(), EligibilityError> {
    let Ok(entries) = fs::read_dir(chronicle_dir) else {
        return Ok(());
    };
    let mut children: Vec<(String, std::path::PathBuf, fs::FileType)> = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        children.push((name, entry.path(), ft));
    }
    children.sort_by(|a, b| a.0.cmp(&b.0));

    for (day, day_path, ft) in children {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }
        if ft.is_symlink() {
            continue;
        }
        let member = format!("chronicle/{day}");
        if crate::deny::deny_member(&member, ft.is_file()) {
            continue;
        }
        if ft.is_file() {
            if day_window.is_some_and(|w| !w.contains_member(&member)) {
                continue;
            }
            if let Ok(meta) = fs::symlink_metadata(&day_path) {
                state.add_file(meta.len(), on_progress);
            }
            continue;
        }
        if !ft.is_dir() {
            continue;
        }
        if !is_eight_digit_day(&day) {
            walk_live_dir(&day_path, &member, day_window, cancel, state, on_progress)?;
            continue;
        }
        if day_window.is_some_and(|w| !w.contains_day(&day)) {
            continue;
        }
        walk_live_day(&day_path, &day, day_window, cancel, state, on_progress)?;
        state.days_scanned = state.days_scanned.saturating_add(1);
        state.since_last_report = 0;
        on_progress(state.progress());
    }
    Ok(())
}

fn walk_live_day(
    day_dir: &Path,
    day: &str,
    day_window: Option<&DayWindow>,
    cancel: Option<&AtomicBool>,
    state: &mut LiveEstimateAcc<'_>,
    on_progress: &mut impl FnMut(EstimateProgress),
) -> Result<(), EligibilityError> {
    let Ok(entries) = fs::read_dir(day_dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let member = format!("chronicle/{day}/{name}");
        if crate::deny::deny_member(&member, ft.is_file()) {
            continue;
        }
        let path = entry.path();
        if ft.is_file() {
            if let Ok(meta) = fs::symlink_metadata(&path) {
                state.add_file(meta.len(), on_progress);
            }
            continue;
        }
        if !ft.is_dir() {
            continue;
        }
        if name == "health" || name == "talents" {
            walk_live_dir(&path, &member, day_window, cancel, state, on_progress)?;
        } else if segment_key(&name).is_some() {
            let seg_id = SegmentId {
                day: day.to_owned(),
                stream: "_default".to_owned(),
                dir: name,
                layout: SegmentLayout::Direct,
            };
            measure_live_segment(
                &path,
                &member,
                &seg_id,
                day_window,
                cancel,
                state,
                on_progress,
            )?;
        } else {
            walk_live_stream(&path, day, &name, day_window, cancel, state, on_progress)?;
        }
    }
    Ok(())
}

fn walk_live_stream(
    stream_dir: &Path,
    day: &str,
    stream: &str,
    day_window: Option<&DayWindow>,
    cancel: Option<&AtomicBool>,
    state: &mut LiveEstimateAcc<'_>,
    on_progress: &mut impl FnMut(EstimateProgress),
) -> Result<(), EligibilityError> {
    let Ok(entries) = fs::read_dir(stream_dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let member = format!("chronicle/{day}/{stream}/{name}");
        if crate::deny::deny_member(&member, ft.is_file()) {
            continue;
        }
        let path = entry.path();
        if ft.is_file() {
            if let Ok(meta) = fs::symlink_metadata(&path) {
                state.add_file(meta.len(), on_progress);
            }
            continue;
        }
        if !ft.is_dir() {
            continue;
        }
        if segment_key(&name).is_some() {
            let seg_id = SegmentId {
                day: day.to_owned(),
                stream: stream.to_owned(),
                dir: name,
                layout: SegmentLayout::Named,
            };
            measure_live_segment(
                &path,
                &member,
                &seg_id,
                day_window,
                cancel,
                state,
                on_progress,
            )?;
        } else {
            walk_live_dir(&path, &member, day_window, cancel, state, on_progress)?;
        }
    }
    Ok(())
}

fn measure_live_segment(
    seg_dir: &Path,
    seg_member: &str,
    seg_id: &SegmentId,
    day_window: Option<&DayWindow>,
    cancel: Option<&AtomicBool>,
    state: &mut LiveEstimateAcc<'_>,
    on_progress: &mut impl FnMut(EstimateProgress),
) -> Result<(), EligibilityError> {
    let Ok(entries) = fs::read_dir(seg_dir) else {
        return Ok(());
    };
    let mut children: Vec<(String, std::path::PathBuf, fs::FileType)> = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        children.push((name, entry.path(), ft));
    }

    let mut pending_photo = crate::deny::library_photo_segment(seg_member)
        && children
            .iter()
            .any(|(n, _, _)| n == solstone_core_format::content::LIBRARY_PHOTO_INPUT);
    if pending_photo
        && let Some((_, result_path, ft)) = children
            .iter()
            .find(|(n, _, _)| n == solstone_core_format::content::LIBRARY_PHOTO_RESULT)
        && ft.is_file()
        && let Ok(file) = fs::File::open(result_path)
    {
        let mut bytes = Vec::new();
        if file.take(4096).read_to_end(&mut bytes).is_ok()
            && crate::deny::kept_library_result(&bytes)
        {
            pending_photo = false;
        }
    }

    let mut inv_files: BTreeMap<String, u64> = BTreeMap::new();
    let mut has_candidate_media = false;

    for (name, path, ft) in children {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }
        if ft.is_symlink() {
            continue;
        }
        if pending_photo {
            if !ft.is_file() {
                continue;
            }
            if name != solstone_core_format::content::LIBRARY_PHOTO_RESULT
                && !solstone_core_processing_record::media::independent_recording(Path::new(&name))
            {
                continue;
            }
        }
        let member = format!("{seg_member}/{name}");
        if crate::deny::deny_member(&member, ft.is_file()) {
            continue;
        }
        if ft.is_file() {
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            let len = meta.len();
            state.add_file(len, on_progress);
            if !has_candidate_media
                && solstone_core_retention::content::ContentName::new(&name).is_some_and(|cn| {
                    JournalMedia.is_owner_media(&cn)
                        && ClosedHandlerSet.expected_handler(&cn).is_some()
                })
            {
                has_candidate_media = true;
            }
            inv_files.insert(name, len);
        } else if ft.is_dir() {
            walk_live_dir(&path, &member, day_window, cancel, state, on_progress)?;
        }
    }

    if has_candidate_media {
        let mut seg_omitted_names = BTreeSet::new();
        let mut seg_held_media_names = BTreeSet::new();
        match (
            state.policy,
            scan_segment_checked(seg_dir, &ClosedHandlerSet, &JournalMedia),
        ) {
            (Some(policy), Ok(checked)) => {
                let target = Target {
                    day: seg_id.day.clone(),
                    stream: seg_id.stream.clone(),
                    dir: seg_id.dir.clone(),
                };
                let inspection = inspect_grouped(
                    &checked,
                    &target,
                    seg_id.layout,
                    policy,
                    state.today,
                    state.now,
                    DecisionPurpose::OffloadProposal,
                );
                for eligible in inspection.eligible() {
                    if inv_files.get(eligible.name()).copied() == Some(eligible.bytes()) {
                        seg_omitted_names.insert(eligible.name().to_owned());
                    } else {
                        state.measurement_degraded = true;
                        seg_held_media_names.insert(eligible.name().to_owned());
                    }
                }
                for found in checked.files() {
                    let name = found.name.as_str();
                    if inv_files.contains_key(name)
                        && !seg_omitted_names.contains(name)
                        && ClosedHandlerSet.expected_handler(&found.name).is_some()
                    {
                        seg_held_media_names.insert(name.to_owned());
                    }
                }
            }
            _ => {
                state.measurement_degraded = true;
                for leaf in inv_files.keys() {
                    if let Some(content_name) =
                        solstone_core_retention::content::ContentName::new(leaf)
                        && JournalMedia.is_owner_media(&content_name)
                        && ClosedHandlerSet.expected_handler(&content_name).is_some()
                    {
                        seg_held_media_names.insert(leaf.clone());
                    }
                }
            }
        }
        for name in seg_omitted_names {
            if let Some(&size) = inv_files.get(&name) {
                state.processed_media_omitted.bytes =
                    state.processed_media_omitted.bytes.saturating_add(size);
                state.processed_media_omitted.files =
                    state.processed_media_omitted.files.saturating_add(1);
            }
        }
        for name in seg_held_media_names {
            if let Some(&size) = inv_files.get(&name) {
                state.unprocessed_or_failed_media.bytes =
                    state.unprocessed_or_failed_media.bytes.saturating_add(size);
                state.unprocessed_or_failed_media.files =
                    state.unprocessed_or_failed_media.files.saturating_add(1);
            }
        }
    }

    state.segments_scanned = state.segments_scanned.saturating_add(1);
    Ok(())
}

fn walk_live_dir(
    dir: &Path,
    prefix: &str,
    day_window: Option<&DayWindow>,
    cancel: Option<&AtomicBool>,
    state: &mut LiveEstimateAcc<'_>,
    on_progress: &mut impl FnMut(EstimateProgress),
) -> Result<(), EligibilityError> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        if is_cancelled(cancel) {
            return Err(EligibilityError::Cancelled);
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let member = format!("{prefix}/{name}");
        if crate::deny::deny_member(&member, ft.is_file()) {
            continue;
        }
        let path = entry.path();
        if ft.is_file() {
            if day_window.is_some_and(|w| !w.contains_member(&member)) {
                continue;
            }
            if let Ok(meta) = fs::symlink_metadata(&path) {
                state.add_file(meta.len(), on_progress);
            }
        } else if ft.is_dir() {
            walk_live_dir(&path, &member, day_window, cancel, state, on_progress)?;
        }
    }
    Ok(())
}

fn summarize_offload_catalog_live(
    journal: &Path,
    day_window: Option<&DayWindow>,
) -> OffloadCatalogCounts {
    let catalog = catalog_journal(journal);
    let mut days = 0u64;
    let mut files = 0u64;
    let mut bytes = 0u64;
    let mut degraded = catalog.degraded();

    for day in &catalog.days {
        if day_window.is_some_and(|window| !window.contains_day(&day.day)) {
            continue;
        }
        if day.degraded() {
            degraded = true;
        }
        let mut day_has_offloaded = false;
        for seg in &day.segments {
            if seg.degraded() {
                degraded = true;
            }
            for witness in &seg.active {
                let dir_name = witness.segment_dir.as_deref().unwrap_or(&seg.segment);
                let local_path = match witness.layout {
                    Some(SegmentLayout::Direct) => {
                        format!("chronicle/{}/{dir_name}/{}", day.day, witness.file.name)
                    }
                    Some(SegmentLayout::Named) => format!(
                        "chronicle/{}/{}/{dir_name}/{}",
                        day.day, seg.stream, witness.file.name
                    ),
                    None if seg.stream == "_default" => {
                        format!("chronicle/{}/{dir_name}/{}", day.day, witness.file.name)
                    }
                    None => format!(
                        "chronicle/{}/{}/{dir_name}/{}",
                        day.day, seg.stream, witness.file.name
                    ),
                };
                if journal
                    .join(&local_path)
                    .symlink_metadata()
                    .is_ok_and(|meta| meta.is_file())
                {
                    continue;
                }
                day_has_offloaded = true;
                files = files.saturating_add(1);
                bytes = bytes.saturating_add(witness.file.bytes);
            }
        }
        if day_has_offloaded {
            days = days.saturating_add(1);
        }
    }

    OffloadCatalogCounts {
        days,
        files,
        bytes,
        degraded,
    }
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

    fn processed_audio_sidecar(input_size: u64) -> String {
        let header = json!({
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "handler": "transcribe",
                "state": "analyzed",
                "input_size": input_size,
                "attempted_at": "2026-11-26T10:00:00Z"
            }
        });
        let row = json!({
            "start": 0.0,
            "end": 1.2,
            "text": "hello world"
        });
        format!("{header}\n{row}\n")
    }

    fn empty_audio_sidecar(input_size: u64) -> String {
        let header = json!({
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "handler": "transcribe",
                "state": "empty",
                "reason_code": "no_speech",
                "input_size": input_size,
                "attempted_at": "2026-11-26T10:00:00Z"
            }
        });
        format!("{header}\n")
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
        solstone_core_offload::ledger::append_offload_event(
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
        let plan = evaluate_lighter_export(journal.path(), source.inventory(), None, None, |_| {})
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
        let plan = evaluate_lighter_export(journal.path(), source.inventory(), None, None, |_| {})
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
        let kept_plan =
            evaluate_lighter_export(journal.path(), source.inventory(), None, None, |_| {})
                .expect("evaluate preserve_all=true");
        assert!(kept_plan.omitted_members.is_empty());

        journal.write(
            "config/journal.json",
            br#"{"transcribe":{"preserve_all":false}}"#,
        );
        let source2 = ArchiveSource::open(journal.path()).expect("open");
        let omit_plan =
            evaluate_lighter_export(journal.path(), source2.inventory(), None, None, |_| {})
                .expect("evaluate preserve_all=false");
        assert!(
            omit_plan
                .omitted_members
                .contains("chronicle/20261125/mic/090000_60/audio.flac")
        );
    }

    #[test]
    fn estimate_live_export_matches_inventory_breakdown_and_streams_progress() {
        let journal = TempJournal::new("live-estimate");
        journal.write(
            "chronicle/20261124/mic/090000_60/audio.flac",
            &vec![b'A'; 4000],
        );
        journal.write(
            "chronicle/20261124/mic/090000_60/audio.jsonl",
            processed_audio_sidecar(4000).as_bytes(),
        );
        journal.write(
            "chronicle/20261125/mic/110000_60/audio.flac",
            &vec![b'U'; 2000],
        );
        journal.write(
            "chronicle/20261125/photos/120000_0/photo.jpg",
            &vec![b'J'; 1500],
        );
        journal.write("imports/20261125_120000/original.pdf", &vec![b'D'; 1000]);
        // Neither walk counts a running log or a server being adopted.
        journal.write("talents/planning/1767268900000_active.jsonl", b"{}\n");
        journal.write(".pds-restore-a1b2/live/signing.key", &[b'K'; 700]);

        let source = ArchiveSource::open(journal.path()).expect("open source");
        let expected =
            evaluate_lighter_export(journal.path(), source.inventory(), None, None, |_| {})
                .expect("evaluate")
                .breakdown;

        let mut progress_events = Vec::new();
        let actual = estimate_live_export(journal.path(), None, None, |p| {
            progress_events.push(p);
        })
        .expect("live estimate");

        assert_eq!(actual, expected);
        assert!(
            progress_events.iter().any(|p| p.days_total == 2),
            "initial progress reports chronicle day total"
        );
        assert!(
            progress_events
                .iter()
                .any(|p| p.days_scanned == 1 && p.full_bytes_so_far > 0),
            "mid-walk progress advances days_scanned and full_bytes_so_far"
        );
        assert_eq!(progress_events.last().unwrap().days_scanned, 2);
    }
}
