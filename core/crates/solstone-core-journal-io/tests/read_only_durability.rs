// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable reads of damaged files with read-only mode on, then off.
//!
//! The mode is one switch for the whole process, so this target holds a single
//! sequential test and nothing else.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_journal_io::durability::{
    ArtifactId, DurableRead, read_json_durable, read_json_durable_validated, read_jsonl_durable,
    set_aside_unless_read_only,
};
use solstone_core_journal_io::{
    HealthMarkerKind, HealthMarkerState, health_marker_path, read_health_marker,
    set_read_only_locks,
};

const DAY: &str = "20260120";
const ROWS: &[u8] = b"{\"n\":1}\n{\"n\":\"\xe2\x82\n{\"n\":2}\n";

/// Every name under `root`, with the bytes of each file.
fn tree(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path.clone());
                found.insert(path, None);
            } else {
                let bytes = fs::read(&path).unwrap();
                found.insert(path, Some(bytes));
            }
        }
    }
    found
}

struct Files {
    root: tempfile::TempDir,
    damaged: PathBuf,
    invalid: PathBuf,
    unreadable: PathBuf,
    aside: PathBuf,
    rows: PathBuf,
    strict: PathBuf,
    valid: PathBuf,
    marker: PathBuf,
}

fn files() -> Files {
    let root = tempfile::tempdir().unwrap();
    let at = |name: &str| root.path().join(name);
    let files = Files {
        damaged: at("damaged.json"),
        invalid: at("invalid.json"),
        unreadable: at("unreadable.json"),
        aside: at("aside.json"),
        rows: at("rows.jsonl"),
        strict: at("strict.json"),
        valid: at("valid.json"),
        marker: health_marker_path(root.path(), DAY, HealthMarkerKind::Stream),
        root,
    };
    fs::write(&files.damaged, b"{ not json").unwrap();
    fs::write(&files.invalid, b"{\"version\":2}").unwrap();
    // A folder where the file belongs can't be read on any platform.
    fs::create_dir(&files.unreadable).unwrap();
    fs::write(&files.aside, b"[]").unwrap();
    fs::write(&files.rows, ROWS).unwrap();
    fs::write(&files.strict, b"{ not json").unwrap();
    fs::write(&files.valid, b"{\"version\":1}").unwrap();
    fs::create_dir_all(files.marker.parent().unwrap()).unwrap();
    fs::write(&files.marker, b"not a marker").unwrap();
    files
}

fn read(path: &Path) -> DurableRead<Value> {
    read_json_durable(ArtifactId::AwarenessCurrent, path).unwrap()
}

fn read_version_one(path: &Path) -> DurableRead<Value> {
    read_json_durable_validated(ArtifactId::CatchupState, path, |value: &Value| {
        (value["version"] == 1)
            .then_some(())
            .ok_or_else(|| "version must be 1".to_owned())
    })
    .unwrap()
}

/// What doesn't depend on the mode: valid, missing and must-be-valid files.
fn assert_unaffected(files: &Files) {
    assert!(matches!(
        read_version_one(&files.valid),
        DurableRead::Present(value) if value == json!({"version": 1})
    ));
    assert!(matches!(
        read(&files.root.path().join("missing.json")),
        DurableRead::Absent
    ));
    let error = read_json_durable::<Value>(ArtifactId::JournalConfig, &files.strict).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(fs::read(&files.strict).unwrap(), b"{ not json");
}

fn assert_rows_kept(files: &Files) -> Vec<PathBuf> {
    let rows = read_jsonl_durable::<Value>(ArtifactId::AwarenessLog, &files.rows).unwrap();
    assert_eq!(rows.records, [json!({"n": 1}), json!({"n": 2})]);
    assert_eq!(rows.malformed_line_count, 1);
    rows.aside_paths
}

fn assert_marker_malformed(files: &Files) {
    assert!(matches!(
        read_health_marker(files.root.path(), DAY, HealthMarkerKind::Stream).unwrap(),
        HealthMarkerState::MalformedNonEmpty { .. }
    ));
}

#[test]
fn damaged_files_are_left_alone_in_read_only_mode_and_repaired_out_of_it() {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            set_read_only_locks(false);
        }
    }
    let _reset = Reset;
    let files = files();
    let before = tree(files.root.path());

    set_read_only_locks(true);
    assert_unaffected(&files);
    assert!(matches!(read(&files.damaged), DurableRead::SetAside(None)));
    assert!(matches!(
        read_version_one(&files.invalid),
        DurableRead::SetAside(None)
    ));
    assert!(matches!(
        read(&files.unreadable),
        DurableRead::Unreadable { path, .. } if path == files.unreadable
    ));
    assert_eq!(set_aside_unless_read_only(&files.aside).unwrap(), None);
    assert_eq!(assert_rows_kept(&files), Vec::<PathBuf>::new());
    assert_marker_malformed(&files);
    assert_eq!(tree(files.root.path()), before);

    set_read_only_locks(false);
    assert_unaffected(&files);
    for (path, aside, bytes) in [
        (
            &files.damaged,
            moved(read(&files.damaged)),
            &b"{ not json"[..],
        ),
        (
            &files.invalid,
            moved(read_version_one(&files.invalid)),
            b"{\"version\":2}",
        ),
        (
            &files.aside,
            set_aside_unless_read_only(&files.aside).unwrap().unwrap(),
            b"[]",
        ),
    ] {
        assert!(!path.exists(), "{}", path.display());
        assert_eq!(fs::read(aside).unwrap(), bytes, "{}", path.display());
    }
    assert!(moved(read(&files.unreadable)).is_dir());
    assert!(!files.unreadable.exists());

    let asides = assert_rows_kept(&files);
    assert_eq!(fs::read(&files.rows).unwrap(), b"{\"n\":1}\n{\"n\":2}\n");
    assert_eq!(asides.len(), 1);
    assert_eq!(fs::read(&asides[0]).unwrap(), b"{\"n\":\"\xe2\x82");

    assert_marker_malformed(&files);
    assert_eq!(fs::read(&files.marker).unwrap(), b"not a marker");
    let copies = fs::read_dir(files.marker.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| *path != files.marker)
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 1);
    assert_eq!(fs::read(&copies[0]).unwrap(), b"not a marker");
}

fn moved(read: DurableRead<Value>) -> PathBuf {
    match read {
        DurableRead::SetAside(Some(aside)) => aside,
        other => panic!("expected a set-aside read, found {other:?}"),
    }
}
