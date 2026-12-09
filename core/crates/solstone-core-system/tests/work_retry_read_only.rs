// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Dedicated integration test target for process-global read-only lock mode on
//! `work_retry`. Kept as a single sequential `#[test]` entry point so flipping
//! `set_read_only_locks(true)` cannot race sibling tests in the same process.

use std::collections::BTreeSet;
use std::fs;

use solstone_core_journal_io::{
    JsonWriteOptions, lock_is_held_by_any, set_read_only_locks, write_json,
};
use solstone_core_system::work_retry::{RetireReport, Unit, execution_claim, retire_inert_checked};

#[test]
fn read_only_locks_preserve_disk_across_claim_drop_cleanup_and_acquire() {
    struct ResetReadOnly;
    impl Drop for ResetReadOnly {
        fn drop(&mut self) {
            set_read_only_locks(false);
        }
    }
    let _reset = ResetReadOnly;

    let pre_toggle = tempfile::tempdir().unwrap();
    let unit = Unit::Segment {
        day: "20260120".into(),
        stream: "desktop".into(),
        segment: "100000_60".into(),
        talent: "documents".into(),
        direct: false,
    };
    let id = unit.id().unwrap();
    let claim = execution_claim(pre_toggle.path(), &unit).unwrap();
    let claim_base = pre_toggle
        .path()
        .join("health/work-retry/claims")
        .join(format!("{id}.execution"));
    let claim_sidecar = pre_toggle
        .path()
        .join("health/work-retry/claims")
        .join(format!("{id}.execution.lock"));
    assert!(lock_is_held_by_any(&claim_base).unwrap());

    // Seed a separate journal with an inert record, a legacy lock, and a stale claim
    // (without records.lock or execution-claims.lock).
    let cleanup_journal = tempfile::tempdir().unwrap();
    let work_retry_dir = cleanup_journal.path().join("health/work-retry");
    let claims_dir = work_retry_dir.join("claims");
    fs::create_dir_all(&claims_dir).unwrap();
    let record_json = serde_json::json!({
        "version": 1,
        "unit": unit,
        "held": false,
        "reason": "floor_failed",
        "input": "input-a",
        "owner": null,
        "consumed": BTreeSet::from(["input:input-a"]),
        "attempt": null,
        "failure_count": 0,
        "first_failure_ms": null
    });
    let inert_path = work_retry_dir.join(format!("{id}.json"));
    write_json(&inert_path, &record_json, JsonWriteOptions::default()).unwrap();
    let legacy_lock = work_retry_dir.join(format!("{}.json.lock", "a".repeat(64)));
    fs::write(&legacy_lock, b"").unwrap();
    let stale_claim = claims_dir.join(format!("{}.execution.lock", "b".repeat(64)));
    fs::write(&stale_claim, b"").unwrap();

    // Flip process-global read-only mode on.
    set_read_only_locks(true);

    // (a) Dropping the pre-toggle claim releases the OS lock without unlinking the file.
    drop(claim);
    assert!(!lock_is_held_by_any(&claim_base).unwrap());
    assert!(
        claim_sidecar.is_file(),
        "read-only drop must not unlink pre-toggle claim sidecar"
    );

    // (b) Cleanup is a strict no-op: leaves records, legacy locks, and stale claims untouched
    // and creates neither store lock nor coordinator lock.
    let report = retire_inert_checked(cleanup_journal.path(), &|| Ok(())).unwrap();
    assert_eq!(report, RetireReport::default());
    assert!(inert_path.is_file());
    assert!(legacy_lock.is_file());
    assert!(stale_claim.is_file());
    assert!(!work_retry_dir.join("records.lock").exists());
    assert!(!work_retry_dir.join("execution-claims.lock").exists());

    // (c) execution_claim on a fresh journal succeeds without creating directories or files.
    let fresh = tempfile::tempdir().unwrap();
    let ro_claim = execution_claim(fresh.path(), &unit).unwrap();
    assert!(!fresh.path().join("health/work-retry").exists());
    assert!(!fresh.path().join("health/work-retry/claims").exists());
    drop(ro_claim);
    assert!(!fresh.path().join("health/work-retry").exists());
}
