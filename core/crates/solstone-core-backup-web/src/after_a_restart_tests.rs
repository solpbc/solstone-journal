// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A restore of a whole journal during setup that stopped, then the computer
//! restarted and gave the journal's disk another device number.

use super::first_restore_tests::{Fixture, approve_hosted_restore, setup, setup_drain, start};
use super::*;
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::copy_excludes::INIT_RESTORE_FILE;
use solstone_core_journal_io::saved_place::saved_before_a_restart;
use solstone_core_journal_io::whole_journal_restore::{
    WHOLE_JOURNAL_RESTORE_FILE, WholeJournalRestoreReadiness, read_whole_journal_restore,
};

fn is_stopped(fixture: &Fixture) {
    let root = fixture.root.path();
    assert!(root.join("restored-original").exists() && !root.join("restored-derived").exists());
    assert!(root.join(INIT_RESTORE_FILE).exists());
}

/// Leaves a restore from the owner's own storage where a stopped copy does.
async fn stopped() -> Fixture {
    let fixture = Fixture::new(true, false, 0);
    let (status, body) = start(&fixture).await;
    assert_eq!(status, 409, "{body}");
    is_stopped(&fixture);
    fixture.stop().await;
    fixture
}

fn restart(fixture: &Fixture) {
    let path = fixture.root.path().join(WHOLE_JOURNAL_RESTORE_FILE);
    let saved = fs::read_to_string(&path).unwrap();
    fs::write(&path, saved_before_a_restart(&fixture.retained, &saved)).unwrap();
}

/// What the setup page sends when the owner enters their key and their
/// storage's keys and carries on.
async fn carry_on(fixture: &Fixture) -> Result<(), crate::RestoreRefusal> {
    let mut deps = crate::BackupWebDeps::with_root(fixture.retained.clone()).unwrap();
    deps.runner = fixture.runner.clone();
    deps.executable = fixture.deps.executable.clone();
    deps.clock = fixture.deps.clock.clone();
    deps.journal_maintenance = Arc::new(OkMaintenance);
    let mut drain = setup_drain(&fixture.retained);
    let body = serde_json::to_vec(&restore_body()).unwrap();
    let work = tokio::task::spawn_blocking(move || {
        crate::recover_recorded_journal_with(&deps, &body, &mut *drain)
    });
    tokio::time::timeout(FIXTURE_WAIT, work)
        .await
        .unwrap()
        .unwrap()
}

fn finished(fixture: &Fixture) {
    assert_eq!(
        read_whole_journal_restore(fixture.root.path()),
        WholeJournalRestoreReadiness::Absent
    );
    assert!(fixture.root.path().join("restored-derived").is_file());
    assert!(!fixture.root.path().join(INIT_RESTORE_FILE).exists());
}

#[tokio::test]
async fn the_owner_can_carry_it_on() {
    let fixture = stopped().await;
    restart(&fixture);
    assert_eq!(carry_on(&fixture).await, Ok(()));
    finished(&fixture);
}

/// Earlier releases emptied the journal when the owner chose to start over,
/// kept the record they couldn't read, and removed the setup marker.
fn start_over_as_earlier_releases_did(fixture: &Fixture) {
    let root = fixture.root.path();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name().unwrap() == "health" {
            continue;
        }
        if path.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    }
    fs::remove_file(root.join(INIT_RESTORE_FILE)).unwrap();
    crate::hosted_transfer::forget(&fixture.retained).unwrap();
    assert!(root.join(WHOLE_JOURNAL_RESTORE_FILE).exists());
    assert!(!root.join("restored-original").exists());
}

#[tokio::test]
async fn an_owner_who_had_already_started_over_can_still_restore() {
    let fixture = stopped().await;
    restart(&fixture);
    start_over_as_earlier_releases_did(&fixture);
    assert_eq!(carry_on(&fixture).await, Ok(()));
    finished(&fixture);
}

#[tokio::test]
async fn an_owner_who_had_already_started_over_can_sign_in_and_restore() {
    let mut fixture = Fixture::new(true, false, 0);
    // The backup holds the identity of the journal it is of. This one has none
    // until the copy brings it.
    let backed_up = tempfile::tempdir().unwrap();
    let instance_id = super::write_test_committed_identity(backed_up.path());
    *fixture.runner.brings.lock().unwrap() =
        ["link/state.json", "link/ca/cert.pem", "link/ca/private.pem"]
            .map(|file| (file, fs::read(backed_up.path().join(file)).unwrap()))
            .to_vec();
    let grant = solstone_core_backup::HostedBinding {
        instance_id,
        broker_token: "restore1.test-grant".into(),
        broker_endpoint: fixture.deps.portal_base.clone(),
        ..crate::test_support::hosted_binding()
    };
    let confirmed = HttpResponse {
        status: 200,
        headers: vec![],
        body: br#"{"broker_token":"confirmed-successor"}"#.to_vec(),
    };
    fixture.deps.http = Arc::new(HttpScript::with_responses(vec![
        Ok(credentials_response()),
        Ok(credentials_response()),
        Ok(credentials_response()),
        Ok(credentials_response()),
        Ok(confirmed),
        Ok(credentials_response()),
    ]));
    let choose = || {
        let chosen = json!({"snapshot_id": JOURNAL_SNAPSHOT_ID});
        let drain = setup_drain(&fixture.retained);
        setup(&fixture.deps, "hosted/choose", chosen, drain)
    };
    // Setup marks the journal when the owner goes to sign in.
    solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path()).unwrap();
    let first = approve_hosted_restore(&fixture.deps, grant.clone()).await;
    assert_eq!(first.phase, "choose_backup", "{:?}", first.reason_code);
    let (status, body) = choose().await;
    assert_eq!(status, 409, "{body}");
    is_stopped(&fixture);
    restart(&fixture);
    start_over_as_earlier_releases_did(&fixture);

    let again = approve_hosted_restore(&fixture.deps, grant).await;
    assert_eq!(again.phase, "choose_backup", "{:?}", again.reason_code);
    let (status, body) = choose().await;
    assert_eq!(status, 200, "{body}");
    finished(&fixture);
    fixture.stop().await;
}

#[tokio::test]
async fn starting_over_at_setup_leaves_a_journal_that_can_be_set_up() {
    let root = crate::test_support::root("fresh");
    let (deps, _package) = prepared(
        root.path().to_path_buf(),
        Arc::new(ScriptRunner::with_outputs(vec![])),
    );
    let record = root.path().join(WHOLE_JOURNAL_RESTORE_FILE);
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    fs::write(root.path().join(INIT_RESTORE_FILE), b"{}").unwrap();
    solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore(
        root.path(),
        &solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Byo {
            repository: "s3:made-up".into(),
            backend: "s3".into(),
        },
        JOURNAL_SNAPSHOT_ID,
        "/original",
    )
    .unwrap();
    fs::create_dir_all(root.path().join("chronicle")).unwrap();
    fs::write(root.path().join("chronicle/copied"), b"partial").unwrap();
    let saved = fs::read_to_string(&record).unwrap();
    let retained = JournalRoot::open(root.path()).unwrap();
    fs::write(&record, saved_before_a_restart(&retained, &saved)).unwrap();

    let (status, body) = init_api(&deps, "abandon", json!({})).await;

    assert_eq!(status, 200, "{body}");
    assert!(!record.exists());
    assert!(!root.path().join("chronicle/copied").exists());
    assert!(!root.path().join(INIT_RESTORE_FILE).exists());
}
