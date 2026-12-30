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

#[derive(Serialize, Deserialize, PartialEq, Eq)]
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
            && metadata::record_unconfirmed_attempt(
                &self.root,
                &self.id,
                generation,
                now(),
                None,
                Some(metadata::AttemptFailureStage::Interrupted),
            )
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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReviewedSelection {
    pub range: String,
    pub anchor: i64,
    pub total: usize,
    /// The importer's fingerprint of the export: its files, and every photo's
    /// content, time, place and marks. Older imports were saved without it.
    pub fingerprint: Option<String>,
}

impl ReviewedSelection {
    /// Whether this carries on `saved`: the same export, range and number of
    /// photos. Receipts are kept by position in the export, so another export
    /// must never pass. The importer refuses a changed export before it asks to
    /// resume, which is what an import with no saved fingerprint relies on.
    pub fn continues(&self, saved: &Self) -> bool {
        self.range == saved.range
            && self.anchor == saved.anchor
            && self.total == saved.total
            && (saved.fingerprint.is_none() || saved.fingerprint == self.fingerprint)
    }
}

#[derive(PartialEq, Eq)]
pub struct Previous {
    pub id: String,
    pub selection: ReviewedSelection,
    pub complete: bool,
    entries: BTreeMap<usize, Entry>,
}

impl Previous {
    /// Every photo a delivery was started for, by position in the export.
    pub fn ordinals(&self) -> impl Iterator<Item = usize> {
        self.entries.keys().copied()
    }

    pub fn receipts(&self) -> impl Iterator<Item = (usize, &ResultKind)> {
        self.entries
            .values()
            .filter_map(|row| Some((row.ordinal, row.result.as_ref()?)))
    }
}

impl PhotoImport {
    /// Read prior choices and receipts without starting a new attempt.
    pub fn inspect(root: &Path, key: &str) -> Result<Option<Previous>, String> {
        let mut found = None;
        let imports = root.join("imports");
        {
            let entries = match fs::read_dir(&imports) {
                Ok(entries) => entries,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(e.to_string()),
            };
            let mut unreadable = false;
            for entry in entries {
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
                    unreadable = true;
                    continue;
                };
                if meta.get("photo_run").and_then(|v| v.as_str()) != Some(key) {
                    continue;
                }
                if found.is_some()
                    || meta.get("source_type").and_then(|v| v.as_str()) != Some("google_takeout")
                {
                    return Ok(None);
                }
                found = Some((id, meta));
            }
            if found.is_none() && unreadable {
                return Err("unreadable import history".into());
            }
        }

        let Some((id, meta)) = found else {
            return Ok(None);
        };
        let selection: ReviewedSelection =
            serde_json::from_value(meta.get("photo_selection").cloned().unwrap_or_default())
                .map_err(|e| e.to_string())?;
        let entries = load_entries(&imports.join(&id))?;
        let complete =
            metadata::get_attempt_facts(&meta).is_some_and(|a| a.state == AttemptState::Completed);
        if complete
            && (entries.len() != selection.total || entries.values().any(|e| e.result.is_none()))
        {
            return Err("incomplete photo receipts".into());
        }
        Ok(Some(Previous {
            id,
            selection,
            complete,
            entries,
        }))
    }

    /// Recheck the exact reviewed history before opening it for delivery.
    pub fn open(
        root: &Path,
        key: &str,
        selection: &ReviewedSelection,
        previous: Option<&Previous>,
    ) -> Result<Option<Self>, String> {
        let total = selection.total;
        let (id, entries, complete) = if let Some(old) = previous {
            let Some(current) = Self::inspect(root, key)? else {
                return Ok(None);
            };
            if &current != old || !selection.continues(&old.selection) {
                return Ok(None);
            }
            (current.id, current.entries, current.complete)
        } else {
            let timestamp =
                validate_timestamp(&jiff::Timestamp::now().strftime("%Y%m%d_%H%M%S").to_string())
                    .map_err(|e| e.to_string())?;
            let mut staged = begin_staged_import(root).map_err(|e| e.to_string())?;
            let (allocated, _) = staged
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
            (
                allocated.import_id.as_str().to_owned(),
                BTreeMap::new(),
                false,
            )
        };
        let generation = if complete {
            None
        } else {
            Some(
                metadata::record_running_attempt(root, &id, now())
                    .map_err(|e| e.to_string())?
                    .generation,
            )
        };
        Ok(Some(Self {
            root: root.to_owned(),
            id,
            generation,
            entries,
            total,
        }))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProjectionStatus, project_import_result};

    #[test]
    fn dropping_unfinished_photo_import_projects_unconfirmed_interrupted() {
        let temp = tempfile::tempdir().unwrap();
        let selection = ReviewedSelection {
            range: "all".to_owned(),
            anchor: 0,
            total: 2,
            fingerprint: Some("b".repeat(64)),
        };
        let import_id = {
            let import = PhotoImport::open(temp.path(), "run-drop-test", &selection, None)
                .unwrap()
                .expect("opened photo import");
            import.id().to_owned()
        };

        let projection = project_import_result(temp.path(), &import_id);
        assert_eq!(projection.status, ProjectionStatus::Unconfirmed);
        assert_eq!(projection.error_stage.as_deref(), Some("interrupted"));
    }
}
