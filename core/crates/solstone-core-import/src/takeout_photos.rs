// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Import history for paired, selected stills. The photo pipeline owns
//! publication and processing. The import references its shared segments.

use crate::{
    AttemptState, begin_staged_import, metadata, read_import_metadata, validate_timestamp,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use solstone_core_journal_io::append_jsonl_no_follow;
use solstone_core_segment::photo_receipt::PhotoSegmentCoordinate;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

fn now() -> u64 {
    jiff::Timestamp::now().as_millisecond().max(0) as u64
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultKind {
    Received,
    Linked,
    LeftOut,
    Suppressed,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    ordinal: usize,
    proof: String,
    result: Option<ResultKind>,
    coordinate: Option<PhotoSegmentCoordinate>,
}

pub struct PhotoImport {
    root: PathBuf,
    id: String,
    generation: Option<u64>,
    entries: BTreeMap<usize, Entry>,
    total: usize,
}

impl Drop for PhotoImport {
    fn drop(&mut self) {
        if let Some(generation) = self.generation
            && metadata::record_unconfirmed_attempt(&self.root, &self.id, generation, now(), None)
                .is_err()
        {
            metadata::release_attempt(&self.root, &self.id);
        }
    }
}

fn load_entries(dir: &Path) -> Result<BTreeMap<usize, Entry>, String> {
    let mut entries: BTreeMap<usize, Entry> = BTreeMap::new();
    let path = dir.join("selected-copies.jsonl");
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Ok(entries);
    }
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    let bytes = bytes
        .strip_suffix(b"\n")
        .ok_or("incomplete photo receipt")?;
    for line in bytes.split(|b| *b == b'\n') {
        let row: Entry = serde_json::from_slice(line).map_err(|e| e.to_string())?;
        if entries
            .get(&row.ordinal)
            .is_some_and(|old| old.proof != row.proof || old.result.is_some())
        {
            return Err("inconsistent photo import".into());
        }
        entries.insert(row.ordinal, row);
    }
    Ok(entries)
}

impl PhotoImport {
    /// The key is a digest of the server nonce and the authenticated sender.
    pub fn open(
        root: &Path,
        key: &str,
        selection: &str,
        total: usize,
        resume: bool,
    ) -> Result<Self, String> {
        let mut found = None;
        let imports = root.join("imports");
        if resume {
            for entry in fs::read_dir(&imports).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if !crate::import_trash::is_import_id(&id)
                    || !entry.file_type().map_err(|e| e.to_string())?.is_dir()
                {
                    continue;
                }
                let Ok(meta) = read_import_metadata(root, &id) else {
                    continue;
                };
                if meta.get("photo_run").and_then(|v| v.as_str()) != Some(key) {
                    continue;
                }
                if found.is_some()
                    || meta.get("photo_selection").and_then(|v| v.as_str()) != Some(selection)
                    || meta.get("selected") != Some(&json!(total))
                {
                    return Err("changed photo selection".into());
                }
                found = Some((id, meta));
            }
        }
        let (id, meta) = if resume {
            found.ok_or("missing photo import")?
        } else {
            let timestamp =
                validate_timestamp(&jiff::Timestamp::now().strftime("%Y%m%d_%H%M%S").to_string())
                    .map_err(|e| e.to_string())?;
            let mut staged = begin_staged_import(root).map_err(|e| e.to_string())?;
            let (allocated, meta) = staged
                .publish(root, &timestamp, |actual| {
                    Ok(serde_json::Map::from_iter([
                        ("import_id".into(), json!(actual.as_str())),
                        ("source_type".into(), json!("google_takeout")),
                        ("photo_run".into(), json!(key)),
                        ("photo_selection".into(), json!(selection)),
                        ("selected".into(), json!(total)),
                        ("upload_timestamp".into(), json!(now())),
                    ]))
                })
                .map_err(|e| e.to_string())?;
            (allocated.import_id.as_str().to_owned(), meta)
        };
        let entries = load_entries(&imports.join(&id))?;
        let generation = if metadata::get_attempt_facts(&meta)
            .is_some_and(|a| a.state == AttemptState::Completed)
        {
            if entries.len() != total || entries.values().any(|e| e.result.is_none()) {
                return Err("incomplete photo receipts".into());
            }
            None
        } else {
            Some(
                metadata::record_running_attempt(root, &id, now())
                    .map_err(|e| e.to_string())?
                    .generation,
            )
        };
        Ok(Self {
            root: root.to_owned(),
            id,
            generation,
            entries,
            total,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn complete(&self) -> bool {
        self.generation.is_none()
    }
    pub fn receipts(&self) -> impl Iterator<Item = (usize, &ResultKind)> {
        self.entries
            .values()
            .filter_map(|row| Some((row.ordinal, row.result.as_ref()?)))
    }

    fn lock(&self) -> Result<solstone_core_journal_io::FileLock, String> {
        let guard = metadata::hold_import_lock(&self.root, &self.id).map_err(|e| e.to_string())?;
        let meta = read_import_metadata(&self.root, &self.id).map_err(|e| e.to_string())?;
        if !metadata::get_attempt_facts(&meta).is_some_and(|a| {
            Some(a.generation) == self.generation && a.state == AttemptState::Running
        }) {
            return Err("stale photo attempt".into());
        }
        Ok(guard)
    }

    /// Bind the incoming bytes before receipt. A linked copy may have been
    /// encoded differently by the original device.
    pub fn deliver(
        &mut self,
        ordinal: usize,
        proof: String,
        receive: impl FnOnce() -> Result<(ResultKind, Option<PhotoSegmentCoordinate>), String>,
    ) -> Result<ResultKind, String> {
        let _guard = self.lock()?;
        let path = self
            .root
            .join("imports")
            .join(&self.id)
            .join("selected-copies.jsonl");
        if let Some(old) = self.entries.get(&ordinal) {
            if old.proof != proof {
                return Err("changed photo delivery".into());
            }
            if let Some(done) = &old.result {
                return Ok(done.clone());
            }
        } else {
            if self.entries.len() >= self.total {
                return Err("unexpected photo delivery".into());
            }
            let intent = Entry {
                ordinal,
                proof: proof.clone(),
                result: None,
                coordinate: None,
            };
            append_jsonl_no_follow(&path, &intent).map_err(|e| e.to_string())?;
            self.entries.insert(ordinal, intent);
        }
        let (kind, coordinate) = receive()?;
        let row = Entry {
            ordinal,
            proof,
            result: Some(kind.clone()),
            coordinate,
        };
        append_jsonl_no_follow(&path, &row).map_err(|e| e.to_string())?;
        self.entries.insert(ordinal, row);
        Ok(kind)
    }

    pub fn finish(&mut self) -> Result<(), String> {
        if self.complete() {
            return Ok(());
        }
        if self.receipts().count() != self.total {
            return Err("outstanding photo delivery".into());
        }
        let _guard = self.lock()?;
        metadata::record_completed_attempt_unlocked(
            &self.root,
            &self.id,
            self.generation.unwrap(),
            now(),
            None,
            None,
        )
        .map_err(|e| e.to_string())?;
        self.generation = None;
        Ok(())
    }
}

pub(crate) fn references(dir: &Path) -> Result<Vec<PhotoSegmentCoordinate>, String> {
    Ok(load_entries(dir)?
        .into_values()
        .filter_map(|e| e.coordinate)
        .filter(|c| c.stream == solstone_core_segment::PHOTOS_SOURCE)
        .collect())
}
