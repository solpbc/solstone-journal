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
use solstone_core_system::work_retry::{
    RetireReport, Unit, dismiss_stale_transient_checked, execution_claim,
    postpone_pending_transient_retry_checked, reconcile_accepted_checked, retire_inert_checked,
};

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

    // Seed pure and non-pure pending transient retry records for read-only safety checks.
    let pure_unit = Unit::Segment {
        day: "20260120".into(),
        stream: "desktop".into(),
        segment: "100100_60".into(),
        talent: "entities:detection".into(),
        direct: false,
    };
    let pure_id = pure_unit.id().unwrap();
    let pure_path = work_retry_dir.join(format!("{pure_id}.json"));
    let pure_json = serde_json::json!({
        "version": 1,
        "unit": pure_unit,
        "held": false,
        "reason": "trust_lock_busy",
        "input": "sense-a",
        "owner": null,
        "consumed": BTreeSet::from(["input:sense-a"]),
        "attempt": null,
        "failure_count": 1,
        "first_failure_ms": 1_760_000_000_000_i64,
        "next_retry_ms": 1_760_000_120_000_i64
    });
    write_json(&pure_path, &pure_json, JsonWriteOptions::default()).unwrap();
    let pure_bytes_before = fs::read(&pure_path).unwrap();

    let non_pure_unit = Unit::Segment {
        day: "20260120".into(),
        stream: "desktop".into(),
        segment: "100200_60".into(),
        talent: "entities:detection".into(),
        direct: false,
    };
    let non_pure_id = non_pure_unit.id().unwrap();
    let non_pure_path = work_retry_dir.join(format!("{non_pure_id}.json"));
    let non_pure_json = serde_json::json!({
        "version": 1,
        "unit": non_pure_unit,
        "held": false,
        "reason": "trust_lock_busy",
        "input": "sense-b",
        "owner": null,
        "consumed": BTreeSet::from(["input:sense-b", "owner:0123456789abcdef0123456789abcdef"]),
        "attempt": null,
        "failure_count": 1,
        "first_failure_ms": 1_760_000_000_000_i64,
        "next_retry_ms": 1_760_000_120_000_i64
    });
    write_json(&non_pure_path, &non_pure_json, JsonWriteOptions::default()).unwrap();
    let non_pure_bytes_before = fs::read(&non_pure_path).unwrap();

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

    // (b2) Transient reconcile, dismiss, and postpone are strict no-ops in read-only mode
    // for both pure and non-pure pending transient records, without touching records.lock.
    reconcile_accepted_checked(cleanup_journal.path(), &pure_unit, &|| Ok(())).unwrap();
    dismiss_stale_transient_checked(cleanup_journal.path(), &pure_unit, &|| Ok(())).unwrap();
    postpone_pending_transient_retry_checked(
        cleanup_journal.path(),
        &pure_unit,
        1_760_000_999_000,
        &|| Ok(()),
    )
    .unwrap();
    reconcile_accepted_checked(cleanup_journal.path(), &non_pure_unit, &|| Ok(())).unwrap();
    dismiss_stale_transient_checked(cleanup_journal.path(), &non_pure_unit, &|| Ok(())).unwrap();
    postpone_pending_transient_retry_checked(
        cleanup_journal.path(),
        &non_pure_unit,
        1_760_000_999_000,
        &|| Ok(()),
    )
    .unwrap();
    assert_eq!(fs::read(&pure_path).unwrap(), pure_bytes_before);
    assert_eq!(fs::read(&non_pure_path).unwrap(), non_pure_bytes_before);
    assert!(!work_retry_dir.join("records.lock").exists());

    // (c) execution_claim on a fresh journal succeeds without creating directories or files.
    let fresh = tempfile::tempdir().unwrap();
    let ro_claim = execution_claim(fresh.path(), &unit).unwrap();
    assert!(!fresh.path().join("health/work-retry").exists());
    assert!(!fresh.path().join("health/work-retry/claims").exists());
    drop(ro_claim);
    assert!(!fresh.path().join("health/work-retry").exists());
}
