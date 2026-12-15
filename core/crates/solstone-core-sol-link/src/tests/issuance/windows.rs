// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

#[test]
fn operation_case_cannot_overwrite_a_winner() {
    let mut h = Home::new();
    let view = h.view();
    let first = h.run(Some(&view)).unwrap();
    let winner = h.stored();
    let raw = h.raw.clone();
    let mut request: RekeyRequest = serde_json::from_slice(&raw).unwrap();
    request.operation_id.make_ascii_uppercase();
    assert_ne!(request.operation_id, winner.operation_id);
    h.raw = serde_json::to_vec(&request).unwrap();
    assert_eq!(
        h.run(Some(&view)).unwrap_err().reason,
        Code::MigrationOperationConflict
    );
    assert!(h.stored() == winner);
    h.raw = raw;
    assert_eq!(h.run(Some(&view)).unwrap().response, first.response);
    assert_eq!(h.rows(), 2);
}

#[test]
fn checked_reservation_follows_existing_decision_and_preserves_metadata() {
    let h = Home::new();
    let first = h.run(None).unwrap();
    let decision = body(
        Choice::NewDevice,
        "123e4567-e89b-42d3-a456-426614174051",
        None,
    );
    decide(
        h.journal.path(),
        &first.response.cid,
        &decision,
        &mut direct_boundary,
    )
    .unwrap();
    let records = read_migration_records(h.journal.path()).unwrap();
    assert!(records.decisions[0].order > records.operations[0].order);
    let path = authorization_path(h.journal.path());
    let mut rows: Vec<Value> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rows[0]["future"] = json!({"kept":true});
    fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let mut h = h;
    let mut request: RekeyRequest = serde_json::from_slice(&h.raw).unwrap();
    request.operation_id = "123e4567-e89b-42d3-a456-426614174052".into();
    h.raw = serde_json::to_vec(&request).unwrap();
    fail(Event::Signed);
    let view = h.view();
    assert!(h.run(Some(&view)).is_err());
    let after = read_migration_records(h.journal.path()).unwrap();
    assert_eq!(after.operations.len(), 2);
    let op = after
        .operations
        .iter()
        .find(|op| op.operation_id == request.operation_id)
        .unwrap();
    assert_eq!(op.order, next_order(&records));
    assert_eq!(op.checkpoint, OperationCheckpoint::Reserved);
    assert!(h.run(Some(&view)).unwrap().created);
    let result: Vec<Value> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(&result[..2], rows.as_slice());
}

#[cfg(feature = "test-hooks")]
#[test]
fn rekey_withholds_until_each_named_file_is_confirmed() {
    use OperationCheckpoint::{CertRecorded, Issued};
    use solstone_core_journal_io::{
        atomic::{run_with_windows_detailed_atomic_faults as faults, take_failed_ntfs_flush},
        windows_file_identity,
    };
    for (point, n, checkpoint, rows) in [
        ("operation-writable", 2, CertRecorded, 1),
        ("operation-writable", 3, CertRecorded, 1),
        ("ledger-writable", 1, CertRecorded, 2),
        ("operation-writable", 4, Issued, 2),
    ] {
        let h = Home::new();
        let verify = |point: &str, record: &OperationRecord| {
            let path = if point == "ledger-writable" {
                authorization_path(h.journal.path())
            } else {
                h.journal
                    .path()
                    .join("link")
                    .join(RECORD_DIR)
                    .join(OPERATION_DIR)
                    .join(format!("{}.json", record.operation_id))
            };
            let file = fs::File::open(path).unwrap();
            assert_eq!(
                take_failed_ntfs_flush(),
                Some(windows_file_identity(&file).unwrap())
            );
        };
        let view = h.view();
        let (result, _, _) = faults([(point, n, 5)], || h.run(Some(&view)));
        assert_eq!(result.unwrap_err().status_code(), 503);
        let record = h.stored();
        verify(point, &record);
        assert_eq!(record.checkpoint, checkpoint);
        assert_eq!(h.rows(), rows);
        let child = record.issued_cid.as_deref().unwrap();
        h.assert_edge(child, true);
        let expected = rekey_response(&record).unwrap();
        let view = h.view();
        let recovered = h.run(Some(&view)).unwrap();
        assert!(!recovered.created && recovered.response == expected);
        assert_eq!(h.rows(), 2);
        for point in ["operation-writable", "ledger-writable"] {
            let view = h.view();
            let (result, _, _) = faults([(point, 1, 5)], || h.run(Some(&view)));
            assert_eq!(result.unwrap_err().status_code(), 503);
            verify(point, &record);
            let next = h.view();
            assert!(h.run(Some(&next)).unwrap().response == expected);
            assert_eq!(h.rows(), 2);
            h.assert_edge(child, true);
        }
    }
}

#[test]
fn rekey_refuses_refs_before_creating_the_ledger_sidecar() {
    let Some(root) = std::env::var_os("SOLSTONE_JOURNAL_WIN_REFS_ROOT") else {
        return;
    };
    let temp = tempfile::tempdir_in(root).unwrap();
    let path = temp.path().canonicalize().unwrap();
    fs::create_dir(path.join("link")).unwrap();
    let target = begin_target_use(&path).unwrap();
    assert!(crate::ledger::AuthorizationGuard::acquire(&target).is_err());
    assert!(
        !path
            .join("link/authorized_clients.json.lock")
            .try_exists()
            .unwrap()
    );
}
