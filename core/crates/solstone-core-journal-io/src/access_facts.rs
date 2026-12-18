// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One durable fact per new device pairing or agent grant.
//!
//! The fact is the recoverable record of a notice that is owed. It is not the
//! ledger and it is not the oauth store. A crash after the grant or pairing is
//! durable and before this file is published is not recovered: nothing here
//! scans authorized clients or oauth grants to fill that gap.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{FileLock, JsonWriteOptions, LockOptions, hold_lock, write_json};

const LOCK_FILE: &str = "health/access-notice-facts.lock";
const OWNER_ONLY_MODE: u32 = 0o600;
const VERSION: u32 = 1;

#[derive(Debug)]
pub enum RecordError {
    Unreadable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedAccess {
    pub occurrence: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnpublishedFact {
    pub occurrence: String,
    pub kind: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessFact {
    pub occurrence: String,
    pub kind: String,
    pub lookup: String,
    pub subject: Option<String>,
    pub label: String,
    pub published: bool,
}

#[derive(Debug)]
pub enum FactsRead {
    Missing,
    Ready(Vec<AccessFact>),
    Unreadable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    facts: Vec<FactRow>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FactRow {
    occurrence: String,
    kind: String,
    lookup: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
    label: String,
    published: bool,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex_encode(Sha256::digest(bytes).as_slice())
}

pub fn safe_label(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 48 || name.chars().any(char::is_control) {
        String::new()
    } else {
        name.to_owned()
    }
}

pub fn record_device(
    journal: &Path,
    fingerprint: &str,
    label: &str,
) -> Result<RecordedAccess, RecordError> {
    record(
        journal,
        "device",
        &sha256_hex(fingerprint.as_bytes()),
        None,
        label,
    )
}

/// Preserve the reason for a device grant until the notice is delivered.
pub fn record_device_move(
    journal: &Path,
    fingerprint: &str,
    label: &str,
) -> Result<RecordedAccess, RecordError> {
    record(
        journal,
        "device_move",
        &sha256_hex(fingerprint.as_bytes()),
        None,
        label,
    )
}

pub fn record_agent(
    journal: &Path,
    grant_id: &str,
    client_id: &str,
    label: &str,
) -> Result<RecordedAccess, RecordError> {
    record(
        journal,
        "agent",
        grant_id,
        Some(sha256_hex(client_id.as_bytes())),
        label,
    )
}

pub fn mark_published(journal: &Path, occurrence: &str) -> Result<(), RecordError> {
    let _lock = lock(journal)?;
    let mut document = match load(journal)? {
        Some(document) => document,
        None => return Err(RecordError::Unreadable),
    };
    let Some(row) = document
        .facts
        .iter_mut()
        .find(|row| row.occurrence == occurrence)
    else {
        return Err(RecordError::Unreadable);
    };
    if row.published {
        return Ok(());
    }
    row.published = true;
    publish(journal, &document)
}

pub fn unpublished(journal: &Path) -> Result<Vec<UnpublishedFact>, RecordError> {
    let Some(document) = load(journal)? else {
        return Ok(Vec::new());
    };
    Ok(document
        .facts
        .into_iter()
        .filter(|row| !row.published)
        .map(|row| UnpublishedFact {
            occurrence: row.occurrence,
            kind: row.kind,
            label: row.label,
        })
        .collect())
}

/// Drop published facts whose occurrence is no longer a history target.
/// Unpublished rows stay so a notice that never went out can still be recovered.
pub fn drop_published_absent(journal: &Path, live: &[String]) -> Result<(), RecordError> {
    if !facts_path(journal).exists() {
        return Ok(());
    }
    let _lock = lock(journal)?;
    let Some(mut document) = load(journal)? else {
        return Ok(());
    };
    let before = document.facts.len();
    document.facts.retain(|row| {
        !row.published || live.iter().any(|occurrence| occurrence == &row.occurrence)
    });
    if document.facts.len() == before {
        return Ok(());
    }
    publish(journal, &document)
}

pub fn read_facts(journal: &Path) -> FactsRead {
    match load(journal) {
        Ok(None) => FactsRead::Missing,
        Ok(Some(document)) => FactsRead::Ready(document.facts.into_iter().map(into_fact).collect()),
        Err(_) => FactsRead::Unreadable,
    }
}

fn record(
    journal: &Path,
    kind: &str,
    lookup: &str,
    subject: Option<String>,
    label: &str,
) -> Result<RecordedAccess, RecordError> {
    let _lock = lock(journal)?;
    let mut document = match load(journal) {
        Ok(Some(document)) => document,
        Ok(None) => Document {
            version: VERSION,
            facts: Vec::new(),
        },
        Err(RecordError::Unreadable) => {
            log::warn!("access notice fact file was not updated");
            return Err(RecordError::Unreadable);
        }
    };
    if let Some(existing) = document
        .facts
        .iter()
        .find(|row| row.kind == kind && row.lookup == lookup)
    {
        return Ok(RecordedAccess {
            occurrence: existing.occurrence.clone(),
            label: existing.label.clone(),
        });
    }
    let occurrence = fresh_occurrence(&document)?;
    let label = safe_label(label);
    document.facts.push(FactRow {
        occurrence: occurrence.clone(),
        kind: kind.to_owned(),
        lookup: lookup.to_owned(),
        subject,
        label: label.clone(),
        published: false,
    });
    publish(journal, &document)?;
    Ok(RecordedAccess { occurrence, label })
}

fn fresh_occurrence(document: &Document) -> Result<String, RecordError> {
    for _ in 0..8 {
        let mut bytes = [0_u8; 16];
        if getrandom::fill(&mut bytes).is_err() {
            return Err(RecordError::Unreadable);
        }
        let occurrence = hex_encode(&bytes);
        if !document
            .facts
            .iter()
            .any(|row| row.occurrence == occurrence)
        {
            return Ok(occurrence);
        }
    }
    Err(RecordError::Unreadable)
}

fn lock(journal: &Path) -> Result<FileLock, RecordError> {
    let _ = fs::create_dir_all(journal.join("health"));
    hold_lock(
        lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    )
    .map_err(|_| RecordError::Unreadable)
}

fn load(journal: &Path) -> Result<Option<Document>, RecordError> {
    let path = facts_path(journal);
    match fs::read(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(RecordError::Unreadable),
        Ok(bytes) => {
            let document: Document =
                serde_json::from_slice(&bytes).map_err(|_| RecordError::Unreadable)?;
            if document.version != VERSION {
                return Err(RecordError::Unreadable);
            }
            Ok(Some(document))
        }
    }
}

fn publish(journal: &Path, document: &Document) -> Result<(), RecordError> {
    write_json(
        facts_path(journal),
        document,
        JsonWriteOptions {
            mode: Some(OWNER_ONLY_MODE),
            indent: Some(2),
            ..JsonWriteOptions::default()
        },
    )
    .map_err(|_| RecordError::Unreadable)
}

fn into_fact(row: FactRow) -> AccessFact {
    AccessFact {
        occurrence: row.occurrence,
        // The history target is the same device row for either kind of grant.
        kind: if row.kind == "device_move" {
            "device".to_owned()
        } else {
            row.kind
        },
        lookup: row.lookup,
        subject: row.subject,
        label: row.label,
        published: row.published,
    }
}

fn facts_path(journal: &Path) -> PathBuf {
    journal.join("health/access-notice-facts.json")
}

fn lock_path(journal: &Path) -> PathBuf {
    journal.join(LOCK_FILE)
}

/// `hold_lock` flocks `name.lock`, so the file that stays on disk is this sidecar.
#[cfg(test)]
fn held_lock(journal: &Path) -> PathBuf {
    let path = lock_path(journal);
    let mut name = path.file_name().expect("lock name").to_os_string();
    name.push(".lock");
    path.parent().expect("health").join(name)
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0xf) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "full-tests")]
    use std::process::Command;

    fn journal() -> tempfile::TempDir {
        let mut builder = tempfile::Builder::new();
        builder.prefix("solstone-access-facts-");
        #[cfg(unix)]
        {
            builder.tempdir_in("/var/tmp").unwrap()
        }
        #[cfg(windows)]
        {
            builder.tempdir().unwrap()
        }
    }

    #[test]
    fn record_from_env_if_set() {
        let Ok(root) = std::env::var("ACCESS_NOTICE_CHILD_ROOT") else {
            return;
        };
        let fingerprint = std::env::var("ACCESS_NOTICE_CHILD_FP").unwrap();
        record_device(Path::new(&root), &fingerprint, "phone").unwrap();
    }

    #[test]
    fn the_same_fingerprint_is_one_occurrence_and_the_hash_is_independent() {
        let journal = journal();
        let fingerprint = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let client_id = "https://agent.example/cimd.json";
        let first = record_device(journal.path(), fingerprint, " phone ").unwrap();
        let again = record_device(journal.path(), fingerprint, "other").unwrap();
        assert_eq!(first.occurrence, again.occurrence);
        assert_eq!(first.label, "phone");
        let second = record_device(
            journal.path(),
            "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "phone",
        )
        .unwrap();
        assert_ne!(first.occurrence, second.occurrence);
        let agent = record_agent(journal.path(), "grant-a", client_id, "Agent").unwrap();
        let agent_again = record_agent(journal.path(), "grant-a", client_id, "Agent").unwrap();
        assert_eq!(agent.occurrence, agent_again.occurrence);
        mark_published(journal.path(), &agent.occurrence).unwrap();
        let kept = record_agent(journal.path(), "grant-a", client_id, "Agent").unwrap();
        assert_eq!(kept.occurrence, agent.occurrence);
        let bytes = fs::read(facts_path(journal.path())).unwrap();
        let document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let facts = document["facts"].as_array().unwrap();
        assert_eq!(facts.len(), 3);
        let device = facts
            .iter()
            .find(|row| row["occurrence"] == first.occurrence)
            .unwrap();
        assert_eq!(device["lookup"], sha256_hex(fingerprint.as_bytes()));
        assert_eq!(device["published"], false);
        let stored_agent = facts
            .iter()
            .find(|row| row["occurrence"] == agent.occurrence)
            .unwrap();
        assert_eq!(stored_agent["lookup"], "grant-a");
        assert_eq!(stored_agent["subject"], sha256_hex(client_id.as_bytes()));
        assert_eq!(stored_agent["published"], true);
        let text = String::from_utf8(bytes).unwrap();
        assert!(!text.contains(fingerprint));
        assert!(!text.contains(client_id));
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let mode = fs::metadata(facts_path(journal.path())).unwrap().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        assert!(held_lock(journal.path()).exists());
    }

    #[test]
    fn empty_odd_and_long_names_store_an_empty_label() {
        let journal = journal();
        for (index, label) in ["", "   ", "line\nbreak", &"x".repeat(49)]
            .into_iter()
            .enumerate()
        {
            let recorded =
                record_device(journal.path(), &format!("sha256:{index:064x}"), label).unwrap();
            assert!(recorded.label.is_empty(), "{label:?}");
        }
        let kept = record_device(journal.path(), "sha256:kept", &"y".repeat(48)).unwrap();
        assert_eq!(kept.label, "y".repeat(48));
    }

    #[test]
    fn a_failed_publish_leaves_the_previous_document() {
        let journal = journal();
        let first = record_device(journal.path(), "sha256:one", "one").unwrap();
        let health = journal.path().join("health");
        let entries_in = || -> std::collections::BTreeSet<std::ffi::OsString> {
            fs::read_dir(&health)
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect()
        };
        let before = entries_in();
        #[cfg(unix)]
        let failed = {
            use std::os::unix::fs::PermissionsExt;
            let original = fs::metadata(&health).unwrap().permissions();
            let mut blocked = original.clone();
            blocked.set_mode(original.mode() & !0o222);
            fs::set_permissions(&health, blocked).unwrap();
            let failed = record_device(journal.path(), "sha256:two", "two");
            fs::set_permissions(&health, original).unwrap();
            failed
        };
        #[cfg(windows)]
        let failed = {
            use std::os::windows::fs::OpenOptionsExt;
            // Hold the published document with read sharing only (no delete sharing)
            // so load() still reads the previous document while atomic replacement fails.
            let _hold = fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(facts_path(journal.path()))
                .unwrap();
            match read_facts(journal.path()) {
                FactsRead::Ready(facts) => assert_eq!(facts.len(), 1),
                other => panic!("previous facts must remain readable while held: {other:?}"),
            }
            record_device(journal.path(), "sha256:two", "two")
        };
        assert!(failed.is_err());
        assert_eq!(entries_in(), before);
        let bytes = fs::read(facts_path(journal.path())).unwrap();
        let document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(document["facts"].as_array().unwrap().len(), 1);
        let second = record_device(journal.path(), "sha256:two", "two").unwrap();
        assert_ne!(first.occurrence, second.occurrence);
        let bytes = fs::read(facts_path(journal.path())).unwrap();
        let document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(document["facts"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn read_facts_and_unpublished_do_not_create_health_dir_or_lock_files() {
        let journal = journal();
        assert!(matches!(read_facts(journal.path()), FactsRead::Missing));
        assert!(unpublished(journal.path()).unwrap().is_empty());
        assert!(!journal.path().join("health").exists());
        assert!(!held_lock(journal.path()).exists());
    }

    #[test]
    fn an_unreadable_file_is_left_in_place() {
        let journal = journal();
        fs::create_dir_all(journal.path().join("health")).unwrap();
        let path = facts_path(journal.path());
        fs::write(&path, b"{").unwrap();
        assert!(record_device(journal.path(), "sha256:one", "one").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"{");
        assert!(unpublished(journal.path()).is_err());
    }

    // Spawns another process, so the gate stays `all(test, feature = "full-tests")`.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn two_processes_record_distinct_fingerprints_and_keep_the_lock_inode() {
        let journal = journal();
        record_device(journal.path(), "sha256:seed", "seed").unwrap();
        let lock = held_lock(journal.path());
        #[cfg(unix)]
        let inode = {
            use std::os::unix::fs::MetadataExt;
            fs::metadata(&lock).unwrap().ino()
        };
        let exe = std::env::current_exe().unwrap();
        let mut children = Vec::new();
        for fingerprint in ["sha256:left", "sha256:right"] {
            children.push(
                Command::new(&exe)
                    .arg("record_from_env_if_set")
                    .env("ACCESS_NOTICE_CHILD_ROOT", journal.path())
                    .env("ACCESS_NOTICE_CHILD_FP", fingerprint)
                    .spawn()
                    .unwrap(),
            );
        }
        for child in children {
            assert!(child.wait_with_output().unwrap().status.success());
        }
        #[cfg(unix)]
        assert_eq!(
            {
                use std::os::unix::fs::MetadataExt;
                fs::metadata(&lock).unwrap().ino()
            },
            inode
        );
        assert!(lock.exists());
        match read_facts(journal.path()) {
            FactsRead::Ready(facts) => assert_eq!(facts.len(), 3),
            other => panic!("facts missing after two processes: {other:?}"),
        }
    }
}
