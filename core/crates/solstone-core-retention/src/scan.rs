// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reading a segment directory into the facts the release predicate decides on.
//!
//! [`eligibility`](crate::eligibility) deliberately takes what the caller found
//! rather than reading disk itself, so the decision is testable without a
//! filesystem. This is the caller: the one place that turns a directory into
//! [`FoundContent`].
//!
//! # ⛔ The marker key is read from the second row only
//!
//! A sidecar's first row is always the metadata header. Segment-wide metadata is
//! merged into that header, so a stray key there — `start` on an audio sidecar, say
//! — would make a **header-only** file look as though it carried transcript rows,
//! and the raw would be released with nothing standing in for it.
//!
//! The two reference implementations disagree about this. The general-purpose row
//! probe accepts the key on *either* of the first two rows; the retention path
//! narrows it to the second, with a comment naming exactly this hazard. This follows
//! retention, because this is the caller that deletes.
//!
//! # ⚠ Reads are bounded, which narrows against the reference
//!
//! The reference's retention path streams lines with no byte limit, so a sidecar
//! whose header is larger than the bound here would yield it a record and yields
//! none here. That holds the raw instead of releasing it — the same direction as
//! every other narrowing in this crate, and the reason a bound is affordable.
//!
//! ⚠ A truncated final line cannot parse, so exceeding the bound can only lose
//! evidence, never manufacture it.
//!
//! Each of the two rows is judged on its own bytes ([`read_leading_rows`]): a
//! character cut by the bound, or anything past the second row, never refuses
//! or hides them. Bytes in those two rows that are not UTF-8 still refuse a
//! checked observation, and still yield no evidence to a path scan.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

use solstone_core_journal_io::journal_root::JournalEntryKind;
use solstone_core_journal_io::media::{MediaDirectory, MediaEntry};
use solstone_core_journal_io::paths::{DirEntryKind, list_dir_entries};
use solstone_core_processing_record::{LeadingRow, analysis_row_key, read_leading_rows, vocab};

use crate::content::{ContentName, HandlerRegistry, MediaClassifier};
use crate::eligibility::{FoundContent, SidecarFacts};

/// The extension every sidecar wears.
const SIDECAR_EXTENSION: &str = "jsonl";

/// How much of a sidecar may be read to find its first two rows.
pub const READ_BOUND: u64 = 2 * vocab::MAX_FIRST_ROW_BYTES as u64;

/// The sidecar filename for a content file.
///
/// ⛔ Replaces the final extension rather than appending, matching both reference
/// implementations: `chunk_audio.flac` is described by `chunk_audio.jsonl`.
pub fn sidecar_name(content: &ContentName) -> Option<String> {
    let (stem, _) = content.as_str().rsplit_once('.')?;
    if stem.is_empty() {
        return None;
    }
    if solstone_core_segment::glow::is_input(Path::new(content.as_str())) {
        return Some(format!("{stem}.gtext"));
    }
    Some(format!("{stem}.{SIDECAR_EXTENSION}"))
}

/// The first two nonblank rows of a file, within a fixed byte budget.
///
/// `None` when the file cannot be read, or those rows are not UTF-8.
fn first_two_rows(path: &Path, marker_key: Option<&str>) -> Option<Vec<LeadingRow>> {
    let file = File::open(path).ok()?;
    let rows = read_leading_rows(BufReader::new(file.take(READ_BOUND)), marker_key).ok()?;
    (!rows.contains(&LeadingRow::NotUtf8)).then_some(rows)
}

/// Read one sidecar into the facts the predicate needs.
///
/// `marker_key` is the row key that proves this modality's analysis rows exist;
/// `None` means no handler claims the content, so no row can prove anything.
pub fn read_sidecar(path: &Path, marker_key: Option<&str>) -> SidecarFacts {
    first_two_rows(path, marker_key)
        .map(|rows| sidecar_facts(&rows, marker_key))
        .unwrap_or_default()
}

fn sidecar_facts(rows: &[LeadingRow], marker_key: Option<&str>) -> SidecarFacts {
    let record = match rows.first() {
        Some(LeadingRow::Object { record, .. }) => record.clone(),
        _ => None,
    };

    // ⛔ Row 1 is the header and is never consulted for the marker key. See the
    // module note: a stray key there would make a header-only file look
    // chunk-bearing.
    let has_analysis_row = marker_key.is_some()
        && matches!(rows.get(1), Some(LeadingRow::Object { has_key: true, .. }));

    SidecarFacts {
        record,
        has_analysis_row,
    }
}

fn verify_camera_skip(dir: &Path, name: &ContentName, sidecar: &mut SidecarFacts) {
    if name.as_str().ends_with(".gframe")
        && sidecar.record.as_ref().is_some_and(|r| {
            r["state"] == vocab::STATE_EMPTY
                && !solstone_core_segment::glow::skip_matches(
                    &dir.join(name.as_str()).with_extension("gtext"),
                    r,
                )
        })
    {
        *sidecar = SidecarFacts::default();
    }
}

/// Read every media file in a segment directory, with its sidecar's facts.
///
/// Emits one entry per file the classifier calls owner media. ⛔ Symlinks and
/// directories are not content: `list_dir_entries` reports kinds without following
/// links, and anything that is not a plain file is skipped, so a symlink named like
/// media can never be released.
pub fn scan_segment(
    segment: &Path,
    registry: &dyn HandlerRegistry,
    classifier: &dyn MediaClassifier,
) -> Vec<FoundContent> {
    let Ok(entries) = list_dir_entries(segment) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries {
        if entry.kind != DirEntryKind::File {
            continue;
        }
        let Some(name) = entry.name.to_str().and_then(ContentName::new) else {
            continue;
        };
        if !classifier.is_owner_media(&name) {
            continue;
        }
        // ⛔ The size on disk, read from the entry this loop is about to propose
        // deleting -- not a size recorded anywhere else.
        let Ok(size) = entry.path.metadata().map(|meta| meta.len()) else {
            continue;
        };
        let marker = registry
            .expected_handler(&name)
            .and_then(analysis_row_key)
            .map(str::to_owned);
        let mut sidecar = match sidecar_name(&name) {
            Some(sidecar) => read_sidecar(&segment.join(sidecar), marker.as_deref()),
            None => SidecarFacts::default(),
        };
        verify_camera_skip(segment, &name, &mut sidecar);
        found.push(FoundContent {
            name,
            size,
            sidecar,
        });
    }
    if apply_voice_runs(segment, &mut found, |name| {
        checked_sidecar(&segment.join(name), Some("text"))
    })
    .is_err()
    {
        for f in &mut found {
            f.sidecar = SidecarFacts::default();
        }
    }
    found
}

// Project the verified sizes recorded by the group writer. Never use the
// current file size to manufacture an expected size for a member.
fn apply_voice_runs(
    dir: &Path,
    found: &mut [FoundContent],
    mut proof: impl FnMut(&str) -> io::Result<SidecarFacts>,
) -> io::Result<()> {
    use solstone_core_segment::glow::{self, runs};
    if !found
        .iter()
        .any(|f| runs::run_name(f.name.as_str()).is_some())
    {
        return Ok(());
    }
    let Some(g) = glow::load(dir) else {
        for f in found
            .iter_mut()
            .filter(|f| runs::run_name(f.name.as_str()).is_some())
        {
            f.sidecar = SidecarFacts::default();
        }
        return Ok(());
    };
    let mut projected = BTreeMap::new();
    for run in g.voice_runs().into_iter().filter(|r| r.len() > 1) {
        let leader = run.first().ok_or_else(invalid_observation)?;
        let name = runs::run_name(&leader.file).ok_or_else(invalid_observation)?;
        let facts = proof(&name)?;
        let mut record = facts.record;
        let matches = record
            .as_ref()
            .is_some_and(|p| runs::matches_run(dir, &run, p));
        let mut conflict = false;
        if record
            .as_ref()
            .is_some_and(|p| p.get("state").is_some_and(|state| state == "empty"))
        {
            for item in &run {
                let old = Path::new(&item.file).with_extension("gtext");
                let prior = proof(old.to_str().ok_or_else(invalid_observation)?)?;
                if prior.has_analysis_row
                    || prior
                        .record
                        .as_ref()
                        .and_then(|p| p.get("state"))
                        .is_some_and(|s| s == "analyzed")
                {
                    conflict = true;
                    break;
                }
            }
        }
        let sizes = record
            .as_mut()
            .and_then(serde_json::Value::as_object_mut)
            .and_then(|r| r.remove(runs::RUN))
            .and_then(|s| serde_json::from_value::<Vec<u64>>(s.get("sizes")?.clone()).ok());
        let valid = matches
            && !conflict
            && sizes.as_ref().is_some_and(|v| {
                v.len() == run.len()
                    && v.first().copied()
                        == record
                            .as_ref()
                            .and_then(|r| r.get("input_size"))
                            .and_then(serde_json::Value::as_u64)
            });
        for (idx, item) in run.iter().enumerate() {
            let mut member = SidecarFacts::default();
            if valid
                && let Some(mut r) = record.clone()
                && let Some(bytes) = sizes.as_ref().and_then(|v| v.get(idx))
                && let Some(object) = r.as_object_mut()
            {
                object.insert("input_size".to_string(), serde_json::Value::from(*bytes));
                member.record = Some(r);
                member.has_analysis_row = facts.has_analysis_row;
            }
            projected.insert(item.file.as_str(), member);
        }
    }
    for f in found {
        if let Some(member) = projected.remove(f.name.as_str()) {
            f.sidecar = member;
        }
    }
    Ok(())
}
/// A complete read observation, without release or archive authority.
/// Callers needing a stable decision must also hold writer and segment exclusion.
pub struct CheckedSegment {
    pub(crate) found: Vec<FoundContent>,
    pub(crate) bound_entries: BTreeMap<ContentName, MediaEntry>,
}

impl CheckedSegment {
    pub fn files(&self) -> &[FoundContent] {
        &self.found
    }

    /// The exact bound raw entry, including its native change stamp. Path scans
    /// return None. This is read evidence, without hash or release authority.
    pub fn bound_entry(&self, name: &ContentName) -> Option<&MediaEntry> {
        self.bound_entries.get(name)
    }
}

fn invalid_observation() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "segment observation is incomplete",
    )
}

fn checked_sidecar(path: &Path, marker: Option<&str>) -> io::Result<SidecarFacts> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(SidecarFacts::default());
        }
        Err(error) => return Err(error),
    };
    if !metadata.is_file() {
        return Err(invalid_observation());
    }
    let mut file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(invalid_observation());
    }
    let mut buffer = Vec::new();
    file.by_ref().take(READ_BOUND).read_to_end(&mut buffer)?;
    checked_sidecar_facts(&buffer, marker, Some(path))
}

fn checked_sidecar_facts(
    buffer: &[u8],
    marker: Option<&str>,
    output: Option<&Path>,
) -> io::Result<SidecarFacts> {
    let rows = read_leading_rows(buffer, marker)?;
    if rows.contains(&LeadingRow::NotUtf8) {
        return Err(invalid_observation());
    }
    let mut facts = sidecar_facts(&rows, marker);
    if let Some(path) = output.filter(|p| solstone_core_segment::glow::runs::is_run_output(p)) {
        let leader = buffer
            .split(|b| *b == b'\n')
            .next()
            .and_then(|line| serde_json::from_slice::<serde_json::Value>(line).ok())
            .and_then(|h| solstone_core_segment::glow::runs::run_name(h.get("raw")?.as_str()?));
        if leader
            .as_deref()
            .is_none_or(|name| path.file_name() != Some(OsStr::new(name)))
        {
            return Ok(SidecarFacts::default());
        }
        let row = buffer
            .split(|b| *b == b'\n')
            .nth(1)
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok());
        facts.has_analysis_row = row.as_ref().is_some_and(|r| {
            r.get("start").is_some()
                && r.get("text")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|t| !t.trim().is_empty())
        });
    }
    Ok(facts)
}

/// Read all owner-media siblings, refusing missing directories and read errors.
/// Unlike the soft scanner, an unreadable sibling cannot disappear from a group.
pub fn scan_segment_checked(
    segment: &Path,
    registry: &dyn HandlerRegistry,
    classifier: &dyn MediaClassifier,
) -> io::Result<CheckedSegment> {
    if !std::fs::symlink_metadata(segment)?.is_dir() {
        return Err(invalid_observation());
    }
    let mut found = Vec::new();
    for entry in std::fs::read_dir(segment)? {
        let entry = entry?;
        let filename = entry.file_name();
        let name = filename.to_str().ok_or_else(invalid_observation)?;
        let Some(name) = ContentName::new(name) else {
            return Err(invalid_observation());
        };
        if !classifier.is_owner_media(&name) {
            continue;
        }
        let metadata = std::fs::symlink_metadata(entry.path())?;
        if !metadata.is_file() {
            return Err(invalid_observation());
        }
        let marker = registry.expected_handler(&name).and_then(analysis_row_key);
        let mut sidecar = match sidecar_name(&name) {
            Some(sidecar) => checked_sidecar(&segment.join(sidecar), marker)?,
            None => SidecarFacts::default(),
        };
        verify_camera_skip(segment, &name, &mut sidecar);
        found.push(FoundContent {
            name,
            size: metadata.len(),
            sidecar,
        });
    }
    apply_voice_runs(segment, &mut found, |name| {
        checked_sidecar(&segment.join(name), Some("text"))
    })?;
    found.sort_by(|left, right| left.name.as_str().cmp(right.name.as_str()));
    Ok(CheckedSegment {
        found,
        bound_entries: BTreeMap::new(),
    })
}

/// Read every owner-media sibling through an already admitted native directory.
///
/// The caller supplies the complete-listing limit and holds any required writer
/// and segment exclusion. Overflow, source changes and binding uncertainty
/// refuse the whole observation. Long sidecars need only a stable READ_BOUND
/// prefix. Only a skipped Glow frame requires its bounded original for proof.
///
/// This point-in-time evidence does not grant P or release authority. A caller
/// joining a separate raw digest must compare fresh zero-prefix entries before
/// and after hashing with `bound_entry`, including the private native stamp.
pub fn scan_segment_bound(
    segment: &MediaDirectory,
    registry: &dyn HandlerRegistry,
    classifier: &dyn MediaClassifier,
    maximum_entries: usize,
) -> io::Result<CheckedSegment> {
    let entries = segment
        .entries(maximum_entries)?
        .ok_or_else(invalid_observation)?;
    let by_name = entries
        .iter()
        .map(|entry| (entry.name.as_os_str(), entry))
        .collect::<BTreeMap<_, _>>();
    let mut found = Vec::new();
    let mut bound_entries = BTreeMap::new();
    for entry in &entries {
        let name = entry.name.to_str().ok_or_else(invalid_observation)?;
        let name = ContentName::new(name).ok_or_else(invalid_observation)?;
        if !classifier.is_owner_media(&name) {
            continue;
        }
        if entry.kind != JournalEntryKind::RegularFile {
            return Err(invalid_observation());
        }
        let raw = segment
            .read_prefix(&entry.name, 0)?
            .ok_or_else(invalid_observation)?;
        if raw.entry != *entry {
            return Err(invalid_observation());
        }
        let marker = registry.expected_handler(&name).and_then(analysis_row_key);
        let sidecar = match sidecar_name(&name) {
            Some(sidecar) => match by_name.get(OsStr::new(&sidecar)) {
                Some(listed) => {
                    if listed.kind != JournalEntryKind::RegularFile {
                        return Err(invalid_observation());
                    }
                    let prefix = segment
                        .read_prefix(
                            OsStr::new(&sidecar),
                            usize::try_from(READ_BOUND).map_err(|_| invalid_observation())?,
                        )?
                        .ok_or_else(invalid_observation)?;
                    if prefix.entry != **listed {
                        return Err(invalid_observation());
                    }
                    let mut facts = checked_sidecar_facts(&prefix.bytes, marker, None)?;
                    if name.as_str().ends_with(".gframe")
                        && facts
                            .record
                            .as_ref()
                            .is_some_and(|r| r["state"] == vocab::STATE_EMPTY)
                    {
                        if entry.size > 2_097_152 {
                            return Err(invalid_observation());
                        }
                        let source = segment
                            .read_prefix(&entry.name, entry.size as usize)?
                            .ok_or_else(invalid_observation)?;
                        if source.entry != *entry {
                            return Err(invalid_observation());
                        }
                        let header = prefix
                            .bytes
                            .split(|b| *b == b'\n')
                            .next()
                            .and_then(|line| serde_json::from_slice(line).ok())
                            .ok_or_else(invalid_observation)?;
                        if !solstone_core_segment::glow::verified_skip(
                            name.as_str(),
                            &header,
                            &source.bytes,
                        ) {
                            facts = SidecarFacts::default();
                        }
                    }
                    facts
                }
                None => SidecarFacts::default(),
            },
            None => SidecarFacts::default(),
        };
        bound_entries.insert(name.clone(), raw.entry);
        found.push(FoundContent {
            name,
            size: entry.size,
            sidecar,
        });
    }
    apply_voice_runs(segment.diagnostic_path(), &mut found, |name| {
        let name = OsStr::new(name);
        let Some(entry) = by_name.get(name) else {
            return Ok(SidecarFacts::default());
        };
        if entry.kind != JournalEntryKind::RegularFile {
            return Err(invalid_observation());
        }
        let prefix = segment
            .read_prefix(
                name,
                usize::try_from(READ_BOUND).map_err(|_| invalid_observation())?,
            )?
            .ok_or_else(invalid_observation)?;
        if prefix.entry != **entry {
            return Err(invalid_observation());
        }
        checked_sidecar_facts(&prefix.bytes, Some("text"), Some(Path::new(name)))
    })?;
    let final_entries = segment
        .entries(maximum_entries)?
        .ok_or_else(invalid_observation)?;
    if final_entries != entries {
        return Err(invalid_observation());
    }
    segment.revalidate()?;
    found.sort_by(|left, right| left.name.as_str().cmp(right.name.as_str()));
    Ok(CheckedSegment {
        found,
        bound_entries,
    })
}

#[test]
#[allow(clippy::disallowed_methods, clippy::expect_used)] // Synthetic media and proofs.
fn glow_release_rechecks_name_and_bytes_after_selection() {
    use crate::content::{ClosedHandlerSet, JournalMedia};
    use crate::eligibility::{FileVerdict, resolve_file};
    use sha2::{Digest, Sha256};
    if !solstone_core_segment::glow::ENABLED {
        return;
    }
    let temp = tempfile::tempdir().expect("synthetic camera fixture");
    let dir = temp.path();
    let raw = dir.join("glow-0.gframe");
    let write = |name: &str| {
        let header = serde_json::json!({"raw":name,"_solstone_processing":{
            "state":"empty","schema":vocab::SCHEMA,"handler":"depict","reason_code":"ok",
            "glow_selection_v1":"skip","input_size":3,"input_sha256":format!("{:x}",Sha256::digest(b"abc"))
        }});
        std::fs::write(raw.with_extension("gtext"), format!("{header}\n"))
            .expect("synthetic camera fixture");
    };
    let check = |expected| {
        let checked = scan_segment_checked(dir, &ClosedHandlerSet, &JournalMedia)
            .expect("synthetic camera fixture");
        for found in [
            scan_segment(dir, &ClosedHandlerSet, &JournalMedia),
            checked.found,
        ] {
            assert_eq!(found.len(), 1);
            let f = found.first().expect("one input");
            assert_eq!(
                matches!(
                    resolve_file(
                        &ClosedHandlerSet,
                        "20260101",
                        "phone",
                        "120000_60",
                        &f.name,
                        f.size,
                        &f.sidecar
                    ),
                    FileVerdict::Releasable(_)
                ),
                expected
            );
        }
    };
    std::fs::write(&raw, b"abc").expect("synthetic camera fixture");
    write("glow-0.gframe");
    check(true);
    std::fs::write(&raw, b"xyz").expect("synthetic camera fixture");
    check(false);
    std::fs::write(&raw, b"abc").expect("synthetic camera fixture");
    write("glow-1.gframe");
    check(false);
}
