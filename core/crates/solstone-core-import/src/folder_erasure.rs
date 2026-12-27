// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Version identities from folder segments the owner put in the trash. A
//! recovery releases only that trash item's identities. Permanent erasure
//! leaves them here without retaining the file, its name or its contents.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use solstone_core_format::folder::{FOLDER_ACTIVITY_FILE, StoredFolderActivity};
use solstone_core_retention::receipt::Target;
use solstone_core_trash::Item;

const SQLITE_BUSY_TIMEOUT: Duration = Duration::from_secs(5);

fn store(journal: &Path) -> PathBuf {
    journal.join("config/folder-erasure/versions.sqlite3")
}

fn has_erased_table(db: &Connection) -> Result<bool, String> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='erased')",
        [],
        |row| row.get(0),
    )
    .map_err(|e| e.to_string())
}

/// Comparison state includes the previous text and belongs in the trash
/// alongside the segment while that version is the current baseline.
/// Only path changes that cannot be inferred from the current text need
/// extra state. No names or note contents survive in this index.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct NotePosition {
    pub at_ms: i64,
    /// The path and time of the event that supplied the text. None after removal.
    pub source: Option<String>,
}

pub type NotePositions = BTreeMap<String, NotePosition>;

pub fn note_source(path: &str, at_ms: i64) -> String {
    format!("{:x}", Sha256::digest(format!("{path}\0{at_ms}")))
}

pub fn note_positions_path(folder: &str) -> String {
    let folder_hash = format!("{:x}", Sha256::digest(folder.as_bytes()));
    format!("config/folders/{}/note-positions.json", &folder_hash[..32])
}

pub fn note_relative_path(folder: &str, path: &str) -> String {
    note_by_hash(folder, &format!("{:x}", Sha256::digest(path.as_bytes())))
}

fn note_by_hash(folder: &str, note_hash: &str) -> String {
    let folder_hash = format!("{:x}", Sha256::digest(folder.as_bytes()));
    format!(
        "config/folders/{}/notes/{}/{note_hash}.json",
        &folder_hash[..32],
        &note_hash[..2]
    )
}

fn positions(path: &Path) -> Result<NotePositions, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(NotePositions::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub(crate) fn note_returns(journal: &Path, item: &Item, path: &str) -> bool {
    if journal.join(path).exists() {
        return false;
    }
    let Some((folder, name)) = path.split_once("/notes/") else {
        return true;
    };
    let Some(hash) = name
        .rsplit('/')
        .next()
        .and_then(|name| name.strip_suffix(".json"))
    else {
        return true;
    };
    let Ok(index) = positions(&journal.join(folder).join("note-positions.json")) else {
        return false;
    };
    let Some(position) = index.get(hash) else {
        return true;
    };
    let Ok(held) = solstone_core_trash::held_file(journal, &item.id, path) else {
        return false;
    };
    let Ok(bytes) = fs::read(held) else {
        return false;
    };
    let Ok(note) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return false;
    };
    note["changed_at_ms"]
        .as_i64()
        .is_some_and(|at| at >= position.at_ms && position.source.is_some())
}

pub(crate) fn note_companions(journal: &Path, paths: &[String]) -> Result<Vec<String>, String> {
    let mut found = BTreeSet::new();
    for rel in paths {
        if solstone_core_retention::layout::parse_segment_rel(rel).is_none() {
            continue;
        }
        if let Some(activity) = read_activity(&journal.join(rel))? {
            found.extend(current_notes(journal, activity)?);
        }
    }
    Ok(found.into_iter().collect())
}

fn read_activity(dir: &Path) -> Result<Option<StoredFolderActivity>, String> {
    match fs::read(dir.join("talents").join(FOLDER_ACTIVITY_FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn current_notes(journal: &Path, activity: StoredFolderActivity) -> Result<Vec<String>, String> {
    let mut found = BTreeSet::new();
    let index = positions(&journal.join(note_positions_path(&activity.folder_id)))?;
    let mut moved = BTreeMap::new();
    for (hash, position) in &index {
        if let Some(source) = &position.source {
            if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
                return Err("invalid folder note identity".into());
            }
            moved.insert(source, hash);
        }
    }
    for event in activity.events {
        if event.kind.as_deref() != Some("notes") {
            continue;
        }
        let source = note_source(&event.path, event.at_ms);
        let original = format!("{:x}", Sha256::digest(event.path.as_bytes()));
        let hash = moved.get(&source).copied().unwrap_or(&original);
        let note = note_by_hash(&activity.folder_id, hash);
        let bytes = match fs::read(journal.join(&note)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.to_string()),
        };
        #[derive(serde::Deserialize)]
        struct Baseline {
            content_hash: String,
            changed_at_ms: Option<i64>,
        }
        let held: Baseline = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let matches = match index.get(hash) {
            Some(position) => {
                position.source.as_ref() == Some(&source)
                    && held.changed_at_ms == Some(position.at_ms)
            }
            None => held.changed_at_ms.is_none_or(|time| time == event.at_ms),
        };
        if matches && Some(held.content_hash.as_str()) == event.content_hash.as_deref() {
            found.insert(note);
        }
    }
    Ok(found.into_iter().collect())
}

pub struct ErasedVersions(Option<Connection>);

impl ErasedVersions {
    pub fn open(journal: &Path) -> Result<Self, String> {
        let path = store(journal);
        if !path.try_exists().map_err(|e| e.to_string())? {
            return Ok(Self(None));
        }
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| e.to_string())?;
        db.busy_timeout(SQLITE_BUSY_TIMEOUT)
            .map_err(|e| e.to_string())?;
        if !has_erased_table(&db)? {
            return Ok(Self(None));
        }
        Ok(Self(Some(db)))
    }

    pub fn contains(&self, key: &str) -> Result<bool, String> {
        let Some(db) = &self.0 else { return Ok(false) };
        db.prepare_cached("SELECT EXISTS(SELECT 1 FROM erased WHERE version = ?1)")
            .and_then(|mut q| q.query_row([key], |row| row.get(0)))
            .map_err(|e| e.to_string())
    }
}

/// A metadata-only file has no byte hash. Match its relative path, byte
/// length if known and modification time (event time on older clients).
pub fn details_key(path: &str, size: Option<u64>, modified_ms: i64) -> String {
    let mut digest = Sha256::new();
    digest.update(path.as_bytes());
    digest.update([0]);
    if let Some(n) = size {
        digest.update(n.to_be_bytes());
    }
    digest.update(modified_ms.to_be_bytes());
    format!("details:{:x}", digest.finalize())
}

pub(crate) fn remember(journal: &Path, item: &Item, segments: &[Target]) -> Result<(), String> {
    let mut held = Vec::new();
    for segment in segments {
        let rel = solstone_core_retention::layout::segment_rel(
            &segment.day,
            &segment.stream,
            &segment.dir,
        );
        let path =
            solstone_core_trash::held_file(journal, &item.id, &rel).map_err(|e| e.to_string())?;
        held.push(path);
    }
    remember_directories(journal, &item.id, &held)
}

pub(crate) fn remember_directories(
    journal: &Path,
    identity: &str,
    dirs: &[PathBuf],
) -> Result<(), String> {
    let mut keys = Vec::new();
    for dir in dirs {
        let Some(activity) = read_activity(dir)? else {
            continue;
        };
        for event in activity.events {
            let details = details_key(
                &event.path,
                event.size,
                event.modified_at_ms.unwrap_or(event.at_ms),
            );
            // Older clients could attach an unverified hash to a details-only event.
            if let Some(hash) = event.kind.and(event.content_hash) {
                keys.push(hash);
                keys.push(format!("without-bytes:{details}"));
            } else {
                keys.push(details);
            }
        }
    }
    if keys.is_empty() {
        return Ok(());
    }
    let path = store(journal);
    solstone_core_journal_io::paths::create_directory_with_mode(
        &journal.join("config/folder-erasure"),
        0o700,
    )
    .map_err(|e| e.to_string())?;
    let mut db = Connection::open(path).map_err(|e| e.to_string())?;
    db.busy_timeout(SQLITE_BUSY_TIMEOUT)
        .map_err(|e| e.to_string())?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS erased (version TEXT NOT NULL, item TEXT NOT NULL, PRIMARY KEY(version, item)) WITHOUT ROWID;
        CREATE INDEX IF NOT EXISTS erased_by_item ON erased(item);").map_err(|e| e.to_string())?;
    {
        let mut insert = tx
            .prepare("INSERT OR IGNORE INTO erased VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;
        for key in keys {
            insert
                .execute(params![key, identity])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())
}

pub(crate) fn prepare_permanent(journal: &Path, item: &Item, held: &Path) -> Result<(), String> {
    if !held
        .join("talents")
        .join(FOLDER_ACTIVITY_FILE)
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Ok(());
    }
    // Permanent erase runs outside the trash lock. Serialize with folder
    // arrivals while clearing comparison text left by older trash items.
    let _hold = solstone_core_segment::hold_source_mutation(journal, "folder")
        .map_err(|e| e.to_string())?;
    remember_directories(journal, &item.id, &[held.to_owned()])?;
    if let Some(activity) = read_activity(held)? {
        for note in current_notes(journal, activity)? {
            solstone_core_trash::set_aside(journal, item, &note).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub(crate) fn recover(journal: &Path, item: &Item) -> Result<(), String> {
    let path = store(journal);
    if path.try_exists().map_err(|e| e.to_string())? {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
            .map_err(|e| e.to_string())?;
        db.busy_timeout(SQLITE_BUSY_TIMEOUT)
            .map_err(|e| e.to_string())?;
        if !has_erased_table(&db)? {
            return Ok(());
        }
        db.execute("DELETE FROM erased WHERE item = ?1", [&item.id])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_removals::{Action, Surface, Unit};
    use solstone_core_trash::State;

    fn dummy_item(id: &str) -> Item {
        Item {
            schema: 1,
            id: id.to_owned(),
            state: State::Attaching,
            unit: Unit::Segment {
                day: "20261220".to_owned(),
                stream: "folder".to_owned(),
                segment: "seg1".to_owned(),
            },
            action: Action::SegmentDelete,
            surface: Surface::Cli,
            trashed_at: "2026-12-20T00:00:00Z".to_owned(),
            settled_at: None,
            erase_at: "2027-01-19T00:00:00Z".to_owned(),
            paths: Vec::new(),
            bytes: 0,
            pending: None,
            label: None,
            refs: Vec::new(),
            needs: Vec::new(),
            operation: None,
            linked: false,
            stretch: None,
        }
    }

    #[test]
    fn folder_erasure_handles_zero_byte_and_corrupt_databases() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let path = store(root);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let item = dummy_item("item-1");

        // 1. Zero-byte DB: ErasedVersions::open + contains returns false, recover returns Ok(()).
        fs::write(&path, b"").unwrap();
        let erased = ErasedVersions::open(root).unwrap();
        assert!(!erased.contains("k").unwrap());
        recover(root, &item).unwrap();

        // 2. Corrupt bytes fail closed on both open and recover.
        fs::write(&path, b"not a sqlite database").unwrap();
        assert!(ErasedVersions::open(root).is_err());
        assert!(recover(root, &item).is_err());

        // 3. Initialized DB configures a non-zero busy_timeout on read-only open.
        fs::remove_file(&path).unwrap();
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(
                "CREATE TABLE erased (version TEXT NOT NULL, item TEXT NOT NULL, PRIMARY KEY(version, item)) WITHOUT ROWID;
                 INSERT INTO erased VALUES ('v1', 'item-1');",
            )
            .unwrap();
        }
        let opened = ErasedVersions::open(root).unwrap();
        assert!(opened.contains("v1").unwrap());
        let timeout: i64 = opened
            .0
            .as_ref()
            .unwrap()
            .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
            .unwrap();
        assert!(timeout > 0, "expected non-zero busy_timeout, got {timeout}");
        drop(opened);
        recover(root, &item).unwrap();
        assert!(!ErasedVersions::open(root).unwrap().contains("v1").unwrap());
    }
}
