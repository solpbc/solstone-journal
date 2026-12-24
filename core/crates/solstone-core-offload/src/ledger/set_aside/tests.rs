// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;

use super::*;

#[test]
fn a_line_was_cut_when_its_copy_is_there_whatever_it_holds() {
    let journal = tempfile::tempdir().unwrap();
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    assert!(!any(&root), "no record");
    let folder = journal.path().join("health/offload");
    fs::create_dir_all(&folder).unwrap();
    for other in ["20260101.jsonl", "ledger.lock", "20260101-cut.txt"] {
        fs::write(folder.join(other), b"").unwrap();
    }
    assert!(!any(&root), "nothing was cut");
    let copy = folder.join(name("20260101"));
    fs::write(&copy, b"").unwrap();
    assert!(any(&root));
    fs::remove_file(&copy).unwrap();
    fs::create_dir(&copy).unwrap();
    assert!(any(&root), "it can't be read");
}

#[test]
fn a_record_that_cannot_be_listed_may_have_had_a_line_cut() {
    let journal = tempfile::tempdir().unwrap();
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    fs::create_dir(journal.path().join("health")).unwrap();
    fs::write(journal.path().join("health/offload"), b"").unwrap();
    assert!(any(&root));
}
