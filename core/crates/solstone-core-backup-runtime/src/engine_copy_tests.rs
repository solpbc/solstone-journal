// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Explicit native-restic proof of the production backup selection.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::prepare_backup_args;

#[test]
#[ignore = "requires a native restic executable; set SOLSTONE_NATIVE_RESTIC and run explicitly"]
fn real_restic_preserves_owner_names_and_excludes_operational_secrets() {
    assert!(
        std::env::var_os("PATH").is_some(),
        "populated expansion control"
    );
    assert!(
        std::env::var_os("SOLSTONE_UNSET_COPY_TEST").is_none(),
        "unset expansion control"
    );
    let temp = tempfile::Builder::new()
        .prefix("journal-copy-")
        .tempdir()
        .unwrap();
    #[cfg(unix)]
    let root = temp
        .path()
        .join("journal [literal] café $PATH ${PATH} $SOLSTONE_UNSET_COPY_TEST * ? ");
    #[cfg(windows)]
    let root = temp
        .path()
        .join("journal [literal] café $PATH ${PATH} $SOLSTONE_UNSET_COPY_TEST");
    fs::create_dir(&root).unwrap();
    let root = fs::canonicalize(&root).unwrap();
    let kept = [
        "chronicle/20261201/photos/120001_0/original.jpg",
        "entities/cache/entity.json",
        "entities/indexer/entity.json",
        "facets/cache/facet.json",
        "facets/indexer/facet.json",
        "imports/item/original.key",
        "imports/health-dedupe.sqlite-notes/original.key",
        "imports/health-dedupe.sqlite-wal/original.key",
        "chronicle/20260101/indexer/120001_60.sqlite/original.key",
        "imports/item/.removing",
        "imports/item/notes.removing_original",
        "imports/item/cache/owner.sqlite",
        "chronicle/20260101/indexer/120000_60/slides.key",
        "chronicle/20260101/source/120000_60/audio.jsonl.lock",
        "chronicle/20260101/source/120000_60/.tmp_123_4.tmp",
        "chronicle/20260101/source/120000_60/brain.json",
        "imports/item/mcp-endpoint/pop.ed25519.pk8",
        "imports/item/mcp-endpoint/owner-state.json",
        "imports/item/mcp-endpoint/.create.lock",
        "imports/item/mcp-endpoint/.tmp_direct",
        "imports/item/mcp-endpoint/sme-account-replace.json",
        "imports/item/mcp-endpoint/byo/ingress.sock",
        "mcp-endpoint/pop.ed25519.pk8",
        "mcp-endpoint/tokens.json",
        "mcp-endpoint/oauth.json",
        "mcp-endpoint/permissions.json",
        "mcp-endpoint/agent-state.json",
        "mcp-endpoint/correction-suggestions/settings.json",
        "mcp-endpoint/correction-suggestions/records/s1.json",
        "mcp-endpoint/correction-suggestions/ask-outcomes/s1-accept.json",
        "mcp-endpoint/tls/account-production.pk8",
        "mcp-endpoint/tls/state.json",
        "mcp-endpoint/lan-ca.key",
        "mcp-endpoint/lan-leaf.pem",
        "mcp-endpoint/byo/accounts/prod/account.pk8",
        "mcp-endpoint/byo/certs/example.test/1/renewal.json",
        "mcp-endpoint/byo/certs/example.test/1/issuance.json",
        "mcp-endpoint/byo/relay/client-key",
        "mcp-endpoint/byo/relay/known-host",
        "mcp-endpoint/sme-account-replaced.json",
        "mcp-endpoint/sme-account-replaced-seen.json",
        "health/retention.log",
        "chronicle/20261112/health/oplog--service~tag--run--id--supervisor~tag.log",
        "chronicle/20261112/health/oplog--not-a-name.log",
        "chronicle/20261112/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.jsonl",
        "health/parent-loss-notes/active-generation.json",
        "health/speakers-analyze-notes/owner.json",
        "chronicle/20261112/health/120000_60/oplog--raw.log",
        "chronicle/20261114/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabfad7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log/owner.txt",
        "chronicle/notes/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log",
        "chronicle/2026a003/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log",
        "chronicle/20261112/health/120000_60/health/parent-loss/active-generation.json",
        "health/pruning-runs/run.jsonl",
        "chronicle/20260101/health/supervisor.process_instance",
        "chronicle/20260101/health/talent-provenance/run.json",
        "config/journal.json",
        "chronicle/20260102/indexer/indexer.sqlite/original.key",
        "chronicle/20261003/health/daily-units/u-entities.f-personal.json",
        "chronicle/20261201/photos/120000_0/audio.webm",
        "chronicle/20261003/import.audio/120001_7/owner.execution.lock",
        "chronicle/notes/health/daily-units/owner.execution.lock",
        "chronicle/2026a003/health/daily-units/owner.execution.lock",
        "chronicle/20261003/health/daily-units-original/owner.execution.lock",
        "chronicle/20260929/health/segment-think-original/owner.lock",
        "chronicle/20260929/health/120001_0/owner.lock",
        "chronicle/20260929/health/talent-provenance/activity-inputs/personal/activity.json",
        "chronicle/20260929/health/stream.updated",
        "chronicle/20260929/health/daily.updated",
        "chronicle/20260929/health/sense-day.lease-notes",
        "chronicle/notes/health/segment-think/import.document/120001_0.lock",
        "imports/20261118_120001/notes.zip",
        "imports/item/backup/hosted/binding.json",
    ];
    let omitted = [
        "chronicle/20261201/photos/120000_0/original.jpg",
        "chronicle/20261201/photos/120000_0/library_photo.jpg",
        "chronicle/20261112/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log",
        "chronicle/20261113/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log",
        "chronicle/20261114/health/oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log",
        "indexer/journal.sqlite",
        ".removing_root/owner.json",
        "chronicle/20260101/.removing_flat/owner.json",
        "chronicle/20260101/source/.removing_qualified/owner.json",
        "imports/item/deep/.removing_deep/owner.json",
        "chronicle/20260101/120000_60/.removing_original",
        "imports/.health-dedupe.sqlite.rebuild-journal",
        "cache/providers/model",
        ".cache/derived",
        "chronicle/20260101/indexer/indexer.sqlite-wal",
        "imports/health-dedupe.sqlite",
        "health/brain.json",
        "health/brain-fingerprint.key",
        "health/brain-refresh.lease",
        "health/callosum.sock",
        "health/incomplete-answers/20261205.jsonl",
        "health/supervisor.pid",
        "health/parent-loss/active-generation.json",
        "health/parent-loss/coordinator.lease",
        "health/parent-loss/generations/3/admissions/sense-1/acknowledgement.json",
        "health/speakers-analyze/install-generation.json",
        "health/speakers-analyze/install-generation.lock",
        "health/speakers-analyze/owner.json",
        "health/supervisor.process_instance",
        "health/callosum.pipe-secret",
        "health/local.port",
        "health/locks/backup-activity.lock",
        "chronicle/20261003/health/daily-units/u-entities.f-personal.execution.lock",
        "chronicle/20261003/health/daily-units/u-entities.f-personal.json.lock",
        "chronicle/20260929/health/segment-think/import.document/120001_0.lock",
        "chronicle/20260929/health/talent-provenance/activity-inputs/personal/activity.json.lock",
        "chronicle/20260929/health/stream.updated.lock",
        "chronicle/20260929/health/daily.updated.lock",
        "chronicle/20260929/health/sense-day.lease",
        "health/sync/state",
        "health/scheduler.json",
        "mcp-endpoint/.create.lock",
        "mcp-endpoint/.door-state-publication.lock",
        "mcp-endpoint/correction-suggestions/suggestions.lock.lock",
        "mcp-endpoint/oauth.json.tmp",
        "mcp-endpoint/_tmp_123_4.tmp",
        "mcp-endpoint/_stage_123_4.tmp",
        "mcp-endpoint/.tmp_direct",
        "mcp-endpoint/tls/.tmp_candidate",
        "mcp-endpoint/direct.sock",
        "mcp-endpoint/byo/ingress.sock",
        "mcp-endpoint/byo/cutover.sock",
        "mcp-endpoint/local-door-state.json",
        "mcp-endpoint/lan-door-state.json",
        "mcp-endpoint/byo-door-state.json",
        "mcp-endpoint/owner-state.json",
        "mcp-endpoint/owner-state.display.json",
        "mcp-endpoint/sme-account-replace.json",
        "mcp-endpoint/nested/.removing_old/key",
        "config/chatgpt-sign-in.json",
        "config/chatgpt-sign-in.json.unreadable-1",
        "config/plaud-sign-in.json",
        "config/plaud-sign-in.json.renewal",
        "config/plaud-sign-in.json.unreadable-1",
        "config/.tmp_123_4.tmp",
        "config/_stage_123_4.tmp",
        "link/ca/.tmp_123_4.tmp",
        "backup/hosted/binding.json",
        "backup/hosted/.tmp_123_4.tmp",
        "chronicle/20260101/source/.removing_120000_60/tombstone.json",
        // A Strava or Apple Health card's download isn't kept, so no snapshot holds it.
        "imports/20261118_120000/export [1].zip",
        "imports/20261118_120002/export.zip",
        // Nor what a stop left of a discarded import.
        "imports/20261118_120003/export.zip",
        "imports/20261118_120003/.import.json.discarded",
    ];
    for name in kept.iter().chain(&omitted) {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, name.as_bytes()).unwrap();
    }
    #[cfg(unix)]
    let endpoint_dirs = [
        "mcp-endpoint",
        "mcp-endpoint/tls",
        "mcp-endpoint/byo",
        "mcp-endpoint/byo/accounts",
        "mcp-endpoint/byo/accounts/prod",
        "mcp-endpoint/byo/certs",
        "mcp-endpoint/byo/certs/example.test",
        "mcp-endpoint/byo/certs/example.test/1",
        "mcp-endpoint/byo/relay",
        "mcp-endpoint/correction-suggestions",
        "mcp-endpoint/correction-suggestions/records",
        "mcp-endpoint/correction-suggestions/ask-outcomes",
    ];
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for dir in endpoint_dirs {
            fs::set_permissions(root.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
        }
        for name in kept.iter().filter(|name| name.starts_with("mcp-endpoint/")) {
            fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o600)).unwrap();
        }
    }
    fs::write(
        root.join("chronicle/20261201/photos/120000_0/library_photo_result.json"),
        solstone_core_journal_io::copy_excludes::PENDING_LIBRARY_PHOTO_TAG.as_bytes(),
    )
    .unwrap();
    for (id, source, file) in [
        ("20261118_120000", "strava", "export [1].zip"),
        ("20261118_120002", "apple_health", "export.zip"),
        ("20261118_120001", "document", "notes.zip"),
    ] {
        let metadata = serde_json::json!({
            "source_hint": source,
            "file_path": root.join("imports").join(id).join(file),
        });
        fs::write(
            root.join(format!("imports/{id}/import.json")),
            metadata.to_string(),
        )
        .unwrap();
    }
    let restic = std::env::var_os("SOLSTONE_NATIVE_RESTIC");
    #[cfg(windows)]
    let restic = restic.unwrap_or_else(|| pinned_windows_restic(temp.path()).into_os_string());
    #[cfg(not(windows))]
    let restic = restic.expect("native restic path required");
    let repository = temp.path().join("repository");
    let run = |args: &[String]| {
        let output = Command::new(&restic)
            .arg("--repo")
            .arg(&repository)
            .arg("--no-cache")
            .args(args)
            .env("RESTIC_PASSWORD", "synthetic-copy-test")
            .output()
            .expect("restic starts");
        assert!(
            output.status.success(),
            "restic {args:?}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };
    run(&["init".into()]);
    // Seed an older snapshot with the previous basename policy's omissions.
    let previous_prepared = prepare_backup_args(&root).unwrap();
    let mut previous = previous_prepared.args.clone();
    previous.extend([
        "--exclude".into(),
        "cache".into(),
        "--exclude".into(),
        "indexer".into(),
        "--exclude".into(),
        "*.lock".into(),
        "--exclude".into(),
        ".tmp*".into(),
        "--exclude".into(),
        "*.sqlite*".into(),
        "--exclude".into(),
        "mcp-endpoint".into(),
    ]);
    previous.push("--json".into());
    let snapshot_id = |output: Vec<u8>| {
        String::from_utf8(output)
            .unwrap()
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .find_map(|row| {
                row.get("snapshot_id")
                    .and_then(|id| id.as_str())
                    .map(str::to_owned)
            })
            .expect("backup produced a snapshot")
    };
    let old_snapshot = snapshot_id(run(&previous));
    // No source file changes, force flag, migration or rescan before the next run.
    let current_prepared = prepare_backup_args(&root).unwrap();
    let mut current = current_prepared.args.clone();
    current.push("--json".into());
    let processing_claims: Vec<_> = [
        "chronicle/20261003/health/daily-units/u-entities.f-personal.execution",
        "chronicle/20260929/health/segment-think/import.document/120001_0",
        "chronicle/20260929/health/talent-provenance/activity-inputs/personal/activity.json",
        "chronicle/20260929/health/stream.updated",
        "chronicle/20260929/health/daily.updated",
    ]
    .into_iter()
    .map(|path| {
        solstone_core_journal_io::locking::hold_lock(
            root.join(path),
            solstone_core_journal_io::locking::LockOptions::default(),
        )
        .unwrap()
    })
    .collect();
    let sense_lease_path = root.join("chronicle/20260929/health/sense-day.lease");
    fs::remove_file(&sense_lease_path).unwrap();
    let sense_lease = solstone_core_journal_io::acquire_file_lease(
        &sense_lease_path,
        solstone_core_journal_io::LeaseOptions::default(),
    )
    .unwrap()
    .expect("fresh Sense lease acquired");
    let new_snapshot = snapshot_id(run(&current));
    drop(sense_lease);
    drop(processing_claims);
    // A raw restic restore by ID bypasses the journal's catalog policy.
    let catalog: serde_json::Value =
        serde_json::from_slice(&run(&["snapshots".into(), "--json".into()])).unwrap();
    let snapshots = crate::restore_catalog::journal_snapshots(Some(&catalog)).unwrap();
    assert_eq!(snapshots.len(), 2);
    let selected = crate::restore_catalog::select_journal_snapshot(Some(&catalog)).unwrap();
    assert_eq!(selected.id, new_snapshot);
    assert_eq!(selected.path, crate::restic_filesystem_path(&root));
    assert_ne!(old_snapshot, new_snapshot);
    run(&["check".into()]);
    let previously_missing = [
        "entities/cache/entity.json",
        "entities/indexer/entity.json",
        "facets/cache/facet.json",
        "facets/indexer/facet.json",
        "imports/item/cache/owner.sqlite",
        "chronicle/20260101/indexer/120000_60/slides.key",
        "chronicle/20260101/source/120000_60/audio.jsonl.lock",
        "chronicle/20260101/source/120000_60/.tmp_123_4.tmp",
        "chronicle/20260102/indexer/indexer.sqlite/original.key",
        "imports/health-dedupe.sqlite-notes/original.key",
        "imports/health-dedupe.sqlite-wal/original.key",
        "chronicle/20260101/indexer/120001_60.sqlite/original.key",
        "chronicle/20261003/import.audio/120001_7/owner.execution.lock",
        "chronicle/notes/health/daily-units/owner.execution.lock",
        "chronicle/2026a003/health/daily-units/owner.execution.lock",
        "chronicle/20261003/health/daily-units-original/owner.execution.lock",
        "chronicle/20260929/health/segment-think-original/owner.lock",
        "chronicle/20260929/health/120001_0/owner.lock",
        "chronicle/notes/health/segment-think/import.document/120001_0.lock",
        "imports/item/mcp-endpoint/pop.ed25519.pk8",
        "imports/item/mcp-endpoint/owner-state.json",
        "imports/item/mcp-endpoint/.create.lock",
        "imports/item/mcp-endpoint/.tmp_direct",
        "imports/item/mcp-endpoint/sme-account-replace.json",
        "imports/item/mcp-endpoint/byo/ingress.sock",
        "mcp-endpoint/pop.ed25519.pk8",
        "mcp-endpoint/tokens.json",
        "mcp-endpoint/oauth.json",
        "mcp-endpoint/permissions.json",
        "mcp-endpoint/agent-state.json",
        "mcp-endpoint/correction-suggestions/settings.json",
        "mcp-endpoint/correction-suggestions/records/s1.json",
        "mcp-endpoint/correction-suggestions/ask-outcomes/s1-accept.json",
        "mcp-endpoint/tls/account-production.pk8",
        "mcp-endpoint/tls/state.json",
        "mcp-endpoint/lan-ca.key",
        "mcp-endpoint/lan-leaf.pem",
        "mcp-endpoint/byo/accounts/prod/account.pk8",
        "mcp-endpoint/byo/certs/example.test/1/renewal.json",
        "mcp-endpoint/byo/certs/example.test/1/issuance.json",
        "mcp-endpoint/byo/relay/client-key",
        "mcp-endpoint/byo/relay/known-host",
        "mcp-endpoint/sme-account-replaced.json",
        "mcp-endpoint/sme-account-replaced-seen.json",
    ];
    for (snapshot, previous) in [(old_snapshot, true), (new_snapshot, false)] {
        let restore = temp.path().join(format!("restored-{snapshot}"));
        run(&[
            "restore".into(),
            snapshot,
            "--target".into(),
            crate::restic_filesystem_path(&restore),
        ]);
        let tree_root = crate::restic_tree_path(&root);
        let restored_root = restore.join(Path::new(tree_root.trim_start_matches('/')));
        for name in kept {
            if previous && previously_missing.contains(&name) {
                assert!(
                    !restored_root.join(name).exists(),
                    "previous omission: {name}"
                );
                continue;
            }
            assert_eq!(
                fs::read(restored_root.join(name)).expect(name),
                name.as_bytes(),
                "{name}"
            );
        }
        for name in omitted {
            assert!(!restored_root.join(name).exists(), "{name}");
        }
        #[cfg(unix)]
        if !previous {
            use std::os::unix::fs::PermissionsExt;
            for dir in endpoint_dirs {
                assert_eq!(
                    fs::metadata(restored_root.join(dir))
                        .expect(dir)
                        .permissions()
                        .mode()
                        & 0o777,
                    0o700,
                    "restored dir mode for {dir}"
                );
            }
            for name in kept.iter().filter(|name| name.starts_with("mcp-endpoint/")) {
                assert_eq!(
                    fs::metadata(restored_root.join(name))
                        .expect(name)
                        .permissions()
                        .mode()
                        & 0o777,
                    0o600,
                    "restored file mode for {name}"
                );
            }
        }
    }
    // A snapshot taken before the resident identity was omitted carries
    // another machine's copies; restoring it over a live journal keeps this one's.
    let unfiltered = snapshot_id(run(&[
        "backup".into(),
        crate::restic_filesystem_path(&root),
        "--json".into(),
    ]));
    let live = temp.path().join("restored-over-live");
    let live_sentinels = [
        "health/supervisor.process_instance",
        "health/callosum.pipe-secret",
        "mcp-endpoint/local-door-state.json",
        "mcp-endpoint/lan-door-state.json",
        "mcp-endpoint/byo-door-state.json",
        "mcp-endpoint/owner-state.json",
        "mcp-endpoint/owner-state.display.json",
        "mcp-endpoint/sme-account-replace.json",
        "mcp-endpoint/.create.lock",
        "mcp-endpoint/.door-state-publication.lock",
        "mcp-endpoint/correction-suggestions/suggestions.lock.lock",
        "mcp-endpoint/.tmp_direct",
        "mcp-endpoint/tls/.tmp_candidate",
        "mcp-endpoint/oauth.json.tmp",
        "mcp-endpoint/direct.sock",
        "mcp-endpoint/byo/ingress.sock",
    ];
    for name in live_sentinels {
        let path = live.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"live resident").unwrap();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(live.join("mcp-endpoint"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    run(&crate::restore::restore_args(
        &unfiltered,
        &crate::restic_tree_path(&root),
        &crate::restic_filesystem_path(&live),
    ));
    for name in live_sentinels {
        assert_eq!(
            fs::read(live.join(name)).unwrap(),
            b"live resident",
            "{name}"
        );
    }
    for name in [
        "config/journal.json",
        "chronicle/20260101/health/supervisor.process_instance",
        "mcp-endpoint/pop.ed25519.pk8",
        "mcp-endpoint/tls/account-production.pk8",
        "mcp-endpoint/lan-ca.key",
        "mcp-endpoint/lan-leaf.pem",
        "mcp-endpoint/byo/accounts/prod/account.pk8",
        "mcp-endpoint/byo/relay/client-key",
        "mcp-endpoint/correction-suggestions/ask-outcomes/s1-accept.json",
        "mcp-endpoint/sme-account-replaced.json",
        "imports/item/mcp-endpoint/owner-state.json",
        "imports/item/mcp-endpoint/.create.lock",
        "imports/item/mcp-endpoint/.tmp_direct",
        "imports/item/mcp-endpoint/sme-account-replace.json",
        "imports/item/mcp-endpoint/byo/ingress.sock",
    ] {
        assert_eq!(
            fs::read(live.join(name)).expect(name),
            name.as_bytes(),
            "{name}"
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for dir in endpoint_dirs {
            assert_eq!(
                fs::metadata(live.join(dir))
                    .expect(dir)
                    .permissions()
                    .mode()
                    & 0o777,
                0o700,
                "live target dir mode for {dir}"
            );
        }
        for name in kept.iter().filter(|name| name.starts_with("mcp-endpoint/")) {
            assert_eq!(
                fs::metadata(live.join(name))
                    .expect(name)
                    .permissions()
                    .mode()
                    & 0o777,
                0o600,
                "live target file mode for {name}"
            );
        }
    }
    let owner_directory = "imports/health-dedupe.sqlite/original.key";
    fs::remove_file(root.join("imports/health-dedupe.sqlite")).unwrap();
    fs::create_dir(root.join("imports/health-dedupe.sqlite")).unwrap();
    fs::write(root.join(owner_directory), b"owner directory bytes").unwrap();
    let prepared = prepare_backup_args(&root).unwrap();
    let mut args = prepared.args.clone();
    args.push("--json".into());
    let snapshot = snapshot_id(run(&args));
    let restore = temp.path().join("restored-owner-directory");
    run(&[
        "restore".into(),
        snapshot,
        "--target".into(),
        crate::restic_filesystem_path(&restore),
    ]);
    let tree_root = crate::restic_tree_path(&root);
    let restored_root = restore.join(Path::new(tree_root.trim_start_matches('/')));
    assert_eq!(
        fs::read(restored_root.join(owner_directory)).unwrap(),
        b"owner directory bytes"
    );
    // Without an owner lookalike in any day, one shape leaves out every log.
    let removed = [
        "chronicle/20261112/health/oplog--not-a-name.log",
        "chronicle/20261112/health/oplog--service~tag--run--id--supervisor~tag.log",
    ];
    for name in removed {
        fs::remove_file(root.join(name)).unwrap();
    }
    fs::remove_dir_all(root.join("chronicle/20261114/health").join(
        "oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabfad7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log",
    ))
    .unwrap();
    let prepared = prepare_backup_args(&root).unwrap();
    let policy = fs::read_to_string(prepared._exclude_file.path()).unwrap();
    assert_eq!(
        policy
            .lines()
            .filter(|line| line.contains("oplog--"))
            .count(),
        1,
        "{policy}"
    );
    let mut args = prepared.args.clone();
    args.push("--json".into());
    let snapshot = snapshot_id(run(&args));
    let restore = temp.path().join("restored-one-shape");
    run(&[
        "restore".into(),
        snapshot,
        "--target".into(),
        crate::restic_filesystem_path(&restore),
    ]);
    let restored_root = restore.join(Path::new(tree_root.trim_start_matches('/')));
    for name in kept
        .iter()
        .filter(|name| !removed.contains(name) && !name.contains("8f03cabf"))
    {
        assert_eq!(
            fs::read(restored_root.join(name)).expect(name),
            name.as_bytes(),
            "{name}"
        );
    }
    for name in omitted.iter().filter(|name| name.contains("/oplog--")) {
        assert!(!restored_root.join(name).exists(), "{name}");
    }
}

#[cfg(windows)]
fn pinned_windows_restic(directory: &Path) -> std::path::PathBuf {
    // Explicit native proof only. Admission uses the same archive/member pins as
    // the Windows producer; the URL supplies bytes, never trust metadata.
    let mut response = solstone_core_https::agent_config().build().new_agent().get("https://github.com/restic/restic/releases/download/v0.19.0/restic_0.19.0_windows_amd64.zip")
        .call().expect("download native restic fixture");
    let bytes = response
        .body_mut()
        .with_config()
        .limit(16 * 1024 * 1024)
        .read_to_vec()
        .expect("read restic fixture");
    let archive = directory.join("restic.zip");
    fs::write(&archive, bytes).unwrap();
    let license = fs::canonicalize(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../distribution/licenses/restic/LICENSE"),
    )
    .expect("canonical restic license path");
    let admitted = solstone_core_distribution::produce::windows_archives::admit_restic(
        &archive,
        &license,
        solstone_core_installed_payload::WindowsArchitecture::X86_64,
    )
    .expect("producer pins admit restic fixture");
    let executable = directory.join("restic.exe");
    fs::write(&executable, &admitted.outputs()["restic.exe"]).unwrap();
    executable
}
