// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Products in a mixed export contribute to a single reviewed plan and receipt.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_import::size::{ImportSize, Recording};

use super::keep::Media;
use super::{Member, invalid};
use crate::save::SegmentFile;

#[derive(Debug)]
pub struct PlannedAsset {
    pub member: Member,
    pub file_name: String,
    pub digest: String,
    pub at: Timestamp,
    pub media: Media,
    pub keep_original: bool,
    /// Adding an original to a previously processed note requires no new analysis.
    pub process: bool,
}

pub struct ProductPlan {
    pub source: &'static str,
    /// Where these files go: `import.<source>`, unless the source keeps more
    /// than one stream. Only one plan of such a source carries its records.
    pub stream: String,
    pub files: Vec<SegmentFile>,
    pub items: Vec<Value>,
    pub assets: Vec<PlannedAsset>,
    /// Pictures copied into this plan's own segments when it is confirmed.
    pub pictures: Vec<crate::facebook::PlannedPicture>,
    pub records: Value,
    pub metadata: Value,
    pub entries: usize,
    pub skipped: usize,
    pub choices: Vec<Value>,
    pub lines: Vec<String>,
    /// Shown in the review only. They can name people, so the finish text and
    /// the receipt leave them out.
    pub asides: Vec<String>,
    /// Thoughts beyond one for each segment.
    pub thoughts: usize,
    /// Pictures come in as photos of their own: each keeps its file, and one no
    /// model could describe yet is described later instead of stopping the import.
    pub photos: bool,
    /// Pictures that another ZIP of the same export could still bring in.
    pub elsewhere: usize,
    /// The owner answered something worth keeping, even if nothing is added.
    pub settles: bool,
    pub ready: bool,
}

impl ProductPlan {
    pub fn new(source: &'static str) -> Self {
        Self {
            source,
            stream: format!("import.{source}"),
            files: Vec::new(),
            items: Vec::new(),
            assets: Vec::new(),
            pictures: Vec::new(),
            records: json!([]),
            metadata: Value::Null,
            entries: 0,
            skipped: 0,
            choices: Vec::new(),
            lines: Vec::new(),
            asides: Vec::new(),
            thoughts: 0,
            photos: false,
            elsewhere: 0,
            settles: false,
            ready: true,
        }
    }
}

/// Deterministic input for the common preview token. Display text is localized;
/// source records, placements, resolved options and byte digests are not.
pub fn digest(
    products: &[ProductPlan],
    selection: &std::collections::BTreeMap<String, String>,
) -> io::Result<String> {
    let mut hash = Sha256::new();
    hash.update(b"takeout-review-v1\0");
    hash.update(serde_json::to_vec(selection)?);
    for plan in products {
        hash.update(serde_json::to_vec(&(
            plan.source,
            &plan.stream,
            plan.ready,
            &plan.records,
            &plan.metadata,
        ))?);
        for file in &plan.files {
            hash.update(serde_json::to_vec(&(
                &file.day,
                &file.segment,
                &file.name,
                &file.contents,
            ))?);
        }
        if !plan.pictures.is_empty() {
            hash.update(serde_json::to_vec(&plan.pictures)?);
        }
        for asset in &plan.assets {
            hash.update(serde_json::to_vec(&(
                &asset.digest,
                asset.at.as_microsecond(),
                asset.process,
                asset.keep_original,
            ))?);
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub fn size(products: &[ProductPlan]) -> ImportSize {
    let mut size = ImportSize::default();
    for plan in products {
        size.skipped += plan.skipped;
        for file in &plan.files {
            size.recordings.insert(Recording {
                day: file.day.clone(),
                stream: plan.stream.clone(),
                segment: file.segment.clone(),
            });
        }
    }
    size
}

/// Product state travels with its import through trash, restore and erase.
/// A product rechecks that each recorded placement is still live before reuse.
pub fn live_records(journal: &Path, source: &str) -> io::Result<Vec<Value>> {
    let root = journal.join("imports");
    let listing = match fs::read_dir(&root) {
        Ok(listing) => listing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = BTreeSet::new();
    for entry in listing {
        let entry = entry?;
        if !entry.file_type()?.is_dir()
            || !solstone_core_import::import_trash::is_import_id(
                &entry.file_name().to_string_lossy(),
            )
        {
            continue;
        }
        let path = entry.path().join(format!("takeout-{source}.json"));
        if path.try_exists()?
            && entry.path().join("imported.json").try_exists()?
            && solstone_core_import::project_import_result(
                journal,
                &entry.file_name().to_string_lossy(),
            )
            .status
                == solstone_core_import::ProjectionStatus::Success
        {
            paths.insert(path);
        }
    }
    let mut records = Vec::new();
    for path in paths {
        let saved =
            serde_json::from_reader::<_, Value>(crate::nofollow_open::open_regular_file(&path)?)?;
        records.extend(
            saved
                .as_array()
                .ok_or_else(|| invalid("invalid product receipt"))?
                .iter()
                .cloned(),
        );
    }
    Ok(records)
}

#[derive(Default)]
pub struct LiveMedia {
    pub processed: BTreeSet<(i64, String)>,
    pub originals: BTreeSet<String>,
}

/// Only receipts from completed, still-live imports can satisfy attachment work.
/// An audio chunk's segment survives normal raw release after transcription.
pub fn live_media(journal: &Path, source: &str) -> io::Result<LiveMedia> {
    let mut live = LiveMedia::default();
    for row in live_records(journal, &format!("media-{source}"))? {
        let digest = row["digest"]
            .as_str()
            .ok_or_else(|| invalid("missing media digest"))?;
        let at = row["at"]
            .as_i64()
            .ok_or_else(|| invalid("missing media instant"))?;
        let path = |v: &Value| -> io::Result<std::path::PathBuf> {
            let rel = v
                .as_str()
                .ok_or_else(|| invalid("invalid media receipt"))?
                .replace('\\', "/");
            solstone_core_journal_io::contained_path(journal, &rel).map_err(io::Error::other)
        };
        if let Some(rel) = row["original"].as_str() {
            let id = row["import_id"]
                .as_str()
                .filter(|id| solstone_core_import::import_trash::is_import_id(id))
                .ok_or_else(|| invalid("invalid original receipt"))?;
            if !rel.starts_with(&format!("originals/{digest}/")) {
                return Err(invalid("invalid original receipt"));
            }
            let original = path(&json!(format!("imports/{id}/{rel}")))?;
            if original.is_file() {
                live.originals.insert(digest.to_owned());
            }
        }
        let mut present = false;
        if let Some(files) = row["files"].as_array() {
            present = !files.is_empty();
            for file in files {
                let file = path(file)?;
                present &= file.is_file()
                    && !solstone_core_segment::owner_deleted(
                        file.parent()
                            .ok_or_else(|| invalid("invalid file receipt"))?,
                    )
                    .map_err(io::Error::other)?;
            }
        }
        if let Some(segments) = row["segments"].as_array() {
            present = !segments.is_empty();
            for seg in segments {
                let seg = path(seg)?;
                present &= seg.is_dir()
                    && !solstone_core_segment::owner_deleted(&seg).map_err(io::Error::other)?;
            }
        }
        if present {
            live.processed.insert((at, digest.to_owned()));
        }
    }
    Ok(live)
}

/// The first free segment name at `clock`, trying each length in turn.
pub(crate) fn free_segment(
    journal: &Path,
    stream: &str,
    day: &str,
    clock: &str,
    mut lengths: impl Iterator<Item = i64>,
    reserved: &mut BTreeSet<(String, String)>,
) -> io::Result<String> {
    let dir = journal.join("chronicle").join(day).join(stream);
    loop {
        let length = lengths
            .next()
            .ok_or_else(|| io::Error::other("no available segment"))?;
        let key = format!("{clock}_{length}");
        if !dir.join(&key).try_exists()?
            && !dir.join(format!(".removing_{key}")).try_exists()?
            && reserved.insert((day.to_owned(), key.clone()))
        {
            return Ok(key);
        }
    }
}
