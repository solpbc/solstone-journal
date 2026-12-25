// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which files in a segment are originals, and whether one is damaged now.
//!
//! The scan, the check of the kept originals and a move to the trash all ask
//! here, so what is listed and what may be moved can't differ. An empty
//! recording, picture, PDF or office file is damaged. Anything else is only by
//! a checksum taken now that differs from the one the journal saved: an empty
//! table or web page can be an ordinary export.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;
use solstone_core_doc_extract::{is_supported_extension, is_unambiguous_document_extension};
use solstone_core_format::content::segment_items::parse_raw_attachment_name;
use solstone_core_journal_io::durability::DurableObservation;
use solstone_core_journal_io::{PathError, contained_path, segment_key_os};
use solstone_core_processing_record::media_kind;
use solstone_core_retention::original_trash::modality;
use solstone_core_retention::{Target, layout::segment_rel};

use super::{
    ImportChecksumIndex, IntegrityFinding, is_valid_sha256, load_import_checksum_index,
    load_receipt, sha256_file, sort_findings, write_integrity_receipt,
};

pub(super) const EMPTY: &str = "zero_byte_original";
pub(super) const MISMATCH: &str = "checksum_mismatch";

/// What a document import saved about the file it read, kept as `original.*`.
const DOCUMENT_SOURCE: &str = "document_source.json";

#[derive(Clone, Copy, Eq, PartialEq)]
enum OriginalType {
    /// Audio, video or a picture.
    Media,
    /// A PDF or an office file, never empty by design.
    Document,
    /// A table or a web page, which can be empty by design.
    EmptyableDocument,
}

fn original_type(name: &str) -> Option<OriginalType> {
    let (_, extension) = name.rsplit_once('.')?;
    if media_kind(extension).is_some() {
        Some(OriginalType::Media)
    } else if extension.eq_ignore_ascii_case("pdf") || is_unambiguous_document_extension(extension)
    {
        Some(OriginalType::Document)
    } else if is_supported_extension(extension) {
        Some(OriginalType::EmptyableDocument)
    } else {
        None
    }
}

/// Whether a file of this name in a segment is an original, by its type.
#[must_use]
pub fn is_original_name(name: &str) -> bool {
    original_type(name).is_some()
}

pub(super) fn can_be_empty(name: &str) -> bool {
    original_type(name) == Some(OriginalType::EmptyableDocument)
}

/// `original.<extension>`, the name a document import keeps its source under.
fn is_imported_document(name: &str) -> bool {
    name.strip_prefix("original.")
        .is_some_and(|extension| !extension.contains('.'))
        && original_type(name).is_some_and(|kind| kind != OriginalType::Media)
}

/// A segment on disk and the names a finding gives it.
pub(super) struct Segment {
    pub(super) dir: PathBuf,
    pub(super) rel: String,
    pub(super) day: String,
    pub(super) stream: String,
    /// The folder's name, which can say more than the segment's key.
    pub(super) name: String,
}

impl Segment {
    fn of(journal: &Path, target: &Target) -> Option<Self> {
        let rel = segment_rel(&target.day, &target.stream, &target.dir);
        Some(Self {
            dir: contained_path(journal, &rel).ok()?,
            rel,
            day: target.day.clone(),
            stream: target.stream.clone(),
            name: target.dir.clone(),
        })
    }

    pub(super) fn finding(&self, kind: &str, name: &str) -> IntegrityFinding {
        let mut finding = IntegrityFinding::base(1, kind);
        finding.path = Some(format!("{}/{name}", self.rel));
        finding.day = Some(self.day.clone());
        finding.stream = Some(self.stream.clone());
        finding.segment = Some(self.name.clone());
        finding.file = Some(name.to_owned());
        finding.modality = modality(name).map(str::to_owned);
        finding
    }

    pub(super) fn mismatch(
        &self,
        name: &str,
        size: Option<u64>,
        expected: String,
        actual: String,
    ) -> IntegrityFinding {
        let mut finding = self.finding(MISMATCH, name);
        finding.size_bytes = size;
        finding.expected_sha256 = Some(expected);
        finding.actual_sha256 = Some(actual);
        finding
    }
}

/// What is known of one original now. What Health should list for it, if
/// anything, comes along.
#[derive(Debug)]
pub enum OriginalCheck {
    Damaged(Box<IntegrityFinding>),
    /// It is intact, a link, or nothing proves it. An empty file that the
    /// segment doesn't keep as an original is listed, and can't be moved.
    NotProven(Option<Box<IntegrityFinding>>),
    Missing,
    /// The file or what was saved about it couldn't be read, or time ran out.
    Unknown,
}

/// Something saved about an original is there and couldn't be read.
pub(super) struct Unreadable;

/// The files `ingest.json` names, with the checksums it has.
pub(super) type Ingest = Result<BTreeMap<String, Option<String>>, Unreadable>;

pub(super) fn read_saved(path: &Path) -> Result<Option<Value>, Unreadable> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| Unreadable),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(Unreadable),
    }
}

fn saved_sha256(record: &Value, field: &str) -> Option<String> {
    record
        .get(field)
        .and_then(Value::as_str)
        .filter(|sha| is_valid_sha256(sha))
        .map(str::to_ascii_lowercase)
}

pub(super) fn read_ingest(segment: &Path) -> Ingest {
    let record = read_saved(&segment.join("ingest.json"))?;
    Ok(record
        .as_ref()
        .and_then(|record| record.get("files"))
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(name, file)| (name.clone(), saved_sha256(file, "sha256")))
        .collect())
}

/// The originals of a journal and what it saved about them.
pub struct Originals<'a> {
    journal: &'a Path,
    imports: OnceCell<ImportChecksumIndex>,
}

impl<'a> Originals<'a> {
    #[must_use]
    pub fn new(journal: &'a Path) -> Self {
        Self {
            journal,
            imports: OnceCell::new(),
        }
    }

    pub(super) fn journal(&self) -> &'a Path {
        self.journal
    }

    pub(super) fn imports(&self) -> &ImportChecksumIndex {
        self.imports
            .get_or_init(|| load_import_checksum_index(self.journal))
    }

    /// The checksum the journal saved for `name` when it arrived.
    pub(super) fn saved_checksum(
        &self,
        segment: &Segment,
        name: &str,
        ingest: &Ingest,
    ) -> Result<Option<String>, Unreadable> {
        let ingest = ingest.as_ref().map_err(|_| Unreadable)?;
        if let Some(Some(saved)) = ingest.get(name) {
            return Ok(Some(saved.clone()));
        }
        if original_type(name) != Some(OriginalType::Media) {
            if !is_imported_document(name) {
                return Ok(None);
            }
            return Ok(read_saved(&segment.dir.join(DOCUMENT_SOURCE))?
                .and_then(|source| saved_sha256(&source, "source_sha256")));
        }
        let imports = self.imports();
        let key = segment_key_os(segment.name.as_ref()).unwrap_or(&segment.name);
        let tile = (segment.day.clone(), key.to_owned(), name.to_owned());
        let part = (
            segment.day.clone(),
            segment.stream.clone(),
            key.to_owned(),
            name.to_owned(),
        );
        match imports
            .tile_parts
            .get(&tile)
            .or_else(|| imports.audio_original_parts.get(&part))
        {
            Some(saved) => Ok(Some(saved.clone())),
            None if imports.unreadable => Err(Unreadable),
            None => Ok(None),
        }
    }

    /// Read what the imports say of this original, which can take a while in a
    /// journal with many. A hold on the segment doesn't cover them, so a caller
    /// that takes one does this first. An empty file needs none of it.
    pub fn read_ahead(&self, target: &Target, name: &str) {
        if let Some(segment) = Segment::of(self.journal, target)
            && fs::symlink_metadata(segment.dir.join(name)).is_ok_and(|metadata| metadata.len() > 0)
        {
            let _ = self.saved_checksum(&segment, name, &read_ingest(&segment.dir));
        }
    }

    /// Whether the file `name` in `target` is damaged now.
    #[must_use]
    pub fn check(&self, target: &Target, name: &str, budget: Duration) -> OriginalCheck {
        match Segment::of(self.journal, target) {
            Some(segment) => self.check_in(&segment, name, Instant::now(), budget),
            None => OriginalCheck::NotProven(None),
        }
    }

    pub(super) fn check_in(
        &self,
        segment: &Segment,
        name: &str,
        started: Instant,
        budget: Duration,
    ) -> OriginalCheck {
        let Some(kind) = original_type(name) else {
            return OriginalCheck::NotProven(None);
        };
        let file = segment.dir.join(name);
        // The name itself, never what a link there points at.
        let size = match fs::symlink_metadata(&file) {
            Ok(metadata) if metadata.file_type().is_file() => metadata.len(),
            Ok(_) => return OriginalCheck::NotProven(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return OriginalCheck::Missing;
            }
            Err(_) => return OriginalCheck::Unknown,
        };
        let ingest = read_ingest(&segment.dir);
        if size == 0 && kind != OriginalType::EmptyableDocument {
            let mut finding = Box::new(segment.finding(EMPTY, name));
            let kept_by_name = kind == OriginalType::Media
                || is_imported_document(name)
                || parse_raw_attachment_name(name).is_some();
            return match ingest {
                _ if kept_by_name => OriginalCheck::Damaged(finding),
                Ok(files) if files.contains_key(name) => OriginalCheck::Damaged(finding),
                Ok(_) => {
                    finding.can_trash = Some(false);
                    OriginalCheck::NotProven(Some(finding))
                }
                Err(Unreadable) => OriginalCheck::Unknown,
            };
        }
        let expected = match self.saved_checksum(segment, name, &ingest) {
            Ok(Some(expected)) => expected,
            Ok(None) => return OriginalCheck::NotProven(None),
            Err(Unreadable) => return OriginalCheck::Unknown,
        };
        match sha256_file(&file, started, budget) {
            Ok(Some(actual)) if actual == expected => OriginalCheck::NotProven(None),
            Ok(Some(actual)) => OriginalCheck::Damaged(Box::new(segment.mismatch(
                name,
                Some(size),
                expected,
                actual,
            ))),
            Ok(None) | Err(_) => OriginalCheck::Unknown,
        }
    }

    /// What a finding from an earlier pass says now, or nothing when it no
    /// longer holds. One that can't be looked at again stays as it was.
    pub(super) fn recheck(
        &self,
        prior: &IntegrityFinding,
        started: Instant,
        budget: Duration,
    ) -> Option<IntegrityFinding> {
        let (Some(day), Some(name)) = (&prior.day, &prior.file) else {
            return Some(prior.clone());
        };
        // Its own path says where it is. Its stream's name can't: a folder can
        // have the name of the stream that has none.
        let Some((rel, _)) = prior.path.as_deref().and_then(|path| path.rsplit_once('/')) else {
            return Some(prior.clone());
        };
        let dir = match contained_path(self.journal, rel) {
            Ok(dir) => dir,
            Err(PathError::Escape(_)) => return None,
            Err(_) => return Some(prior.clone()),
        };
        let segment = Segment {
            dir,
            rel: rel.to_owned(),
            day: day.clone(),
            stream: prior
                .stream
                .clone()
                .unwrap_or_else(|| solstone_core_segment::DEFAULT_STREAM.to_owned()),
            name: rel.rsplit('/').next().unwrap_or(rel).to_owned(),
        };
        match self.check_in(&segment, name, started, budget) {
            OriginalCheck::Damaged(now) | OriginalCheck::NotProven(Some(now)) => Some(*now),
            OriginalCheck::NotProven(None) | OriginalCheck::Missing => None,
            // A file with something in it isn't empty, whatever else of it
            // can't be read.
            OriginalCheck::Unknown
                if prior.kind == EMPTY
                    && fs::symlink_metadata(segment.dir.join(name))
                        .is_ok_and(|metadata| metadata.len() > 0) =>
            {
                None
            }
            OriginalCheck::Unknown => Some(prior.clone()),
        }
    }
}

pub(super) fn is_original_finding(finding: &IntegrityFinding) -> bool {
    finding.kind == EMPTY || finding.kind == MISMATCH
}

pub(super) fn is_listed(findings: &[IntegrityFinding], path: Option<&str>) -> bool {
    findings
        .iter()
        .any(|finding| is_original_finding(finding) && finding.path.as_deref() == path)
}

/// List an original once, by its newest finding.
pub(super) fn list(findings: &mut Vec<IntegrityFinding>, finding: IntegrityFinding) {
    findings.retain(|listed| !(is_original_finding(listed) && listed.path == finding.path));
    findings.push(finding);
}

/// Replace what the receipt lists for one original with what a check of it just
/// found, so an answer the owner got isn't contradicted by the next read.
pub fn settle_original_finding(
    journal: &Path,
    target: &Target,
    name: &str,
    now: Option<IntegrityFinding>,
) -> io::Result<()> {
    let DurableObservation::Present(mut receipt) = load_receipt(journal) else {
        return Ok(());
    };
    let path = format!(
        "{}/{name}",
        segment_rel(&target.day, &target.stream, &target.dir)
    );
    if !is_listed(&receipt.findings, Some(&path)) {
        return Ok(());
    }
    receipt
        .findings
        .retain(|listed| !(is_original_finding(listed) && listed.path.as_ref() == Some(&path)));
    receipt.findings.extend(now);
    sort_findings(&mut receipt.findings);
    receipt.recompute_verdict();
    write_integrity_receipt(journal, &receipt)
}

#[cfg(test)]
mod tests;
