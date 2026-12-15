// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_journal_io::{
    atomic::{run_with_windows_detailed_atomic_faults as faults, take_failed_ntfs_flush},
    windows_file_identity,
};
use solstone_core_photos_library as photos;
use std::fs;

const PEER: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";

fn interrupt(root: &Path, ordinal: usize, path: &Path) {
    let (ok, _, _) = faults([("observed-writable", ordinal, 5)], || {
        cleanup_revoked(root, CID, &|| true)
    });
    assert!(!ok);
    let file = fs::File::open(path).unwrap();
    assert_eq!(
        take_failed_ntfs_flush(),
        Some(windows_file_identity(&file).unwrap())
    );
}

#[test]
fn confirm_history_even_when_the_episode_is_already_clear() {
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    fs::create_dir(root.join("config")).unwrap();
    for cid in [CID, PEER] {
        assert!(raise_at(root, cid, OffsetDateTime::now_utc()));
    }
    let history = root.join("health/notifications.json");
    let mut before: serde_json::Value =
        serde_json::from_slice(&fs::read(&history).unwrap()).unwrap();
    let key = solstone_core_ingest::ingest_rejected_notice_key(CID);
    let id = before["episodes"][&key].clone();
    assert!(id.is_string());
    before["pending"] = json!([{"id":id,"generation":before["generation"],"hashes":["a".repeat(64)],"starts":0,"recorded":true,"due":"2026-12-01T00:00:00Z"}]);
    fs::write(&history, before.to_string()).unwrap();
    for _ in 0..2 {
        interrupt(root, 1, &root.join("health/owner-notices.json"));
        interrupt(root, 2, &history);
    }
    assert!(cleanup_revoked(root, CID, &|| true));
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(history).unwrap()).unwrap();
    let items = saved["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items.iter().filter(|v| v["state"] == "resolved").count(), 1);
    assert!(
        saved
            .get("pending")
            .is_none_or(|v| v.as_array().unwrap().is_empty())
    );
    assert_eq!(
        solstone_core_push::owner_notice::active_keys(root, "ingest_rejected"),
        [solstone_core_ingest::ingest_rejected_notice_key(PEER)]
    );
}

#[test]
fn confirm_holding_before_removing_an_orphan_scan() {
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    let holding = photos::holding_root(root);
    let scan = photos::device_scan_dir(root, CID);
    fs::create_dir_all(&scan).unwrap();
    interrupt(root, 1, &holding.join("state.json"));
    assert!(scan.exists());
    assert!(cleanup_revoked(root, CID, &|| true));
    assert!(!scan.exists());
    assert!(holding.join("selection/decisions.json").is_file());
}

#[test]
fn confirm_watched_folder_marker_before_deletion() {
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    let collection = photos::folder_scan_start(
        root,
        CID,
        photos::FolderScanStartRequest {
            folder_id: "camera-roll".to_owned(),
            scan_id: Some("test-a".to_owned()),
            activate: true,
            display_name: None,
            device_name: None,
            device_kind: None,
            access_state: "authorized".to_owned(),
            total_items: 0,
            interpretation: None,
            keep_originals: None,
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    let folder = photos::collection_root(root, &collection);
    let marker = folder.with_file_name(format!(
        ".{}.turned_off.json",
        photos::collection_storage_key(&collection)
    ));
    for _ in 0..2 {
        interrupt(root, 2, &marker);
        assert!(folder.join("state.json").is_file());
    }
    assert!(cleanup_revoked(root, CID, &|| true));
    assert!(marker.is_file());
    assert!(!folder.exists());
    fs::create_dir(&folder).unwrap();
    let saved = fs::read(&marker).unwrap();
    fs::remove_file(&marker).unwrap();
    assert!(!cleanup_revoked(root, CID, &|| true));
    fs::write(&marker, b"{}").unwrap();
    assert!(!cleanup_revoked(root, CID, &|| true));
    fs::write(&marker, saved).unwrap();
    interrupt(root, 1, &marker);
    assert!(cleanup_revoked(root, CID, &|| true));
}

#[test]
fn retain_the_flat_inventory_until_the_peer_scan_is_confirmed() {
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    prepare_scanners(root, PEER);
    AuthorizationLedger::new(root).remove(CID).unwrap();
    let peer = photos::device_scan_dir(root, PEER);
    let holding = photos::holding_root(root);
    let state = holding.join("state.json");
    let mut saved: serde_json::Value = serde_json::from_slice(&fs::read(&state).unwrap()).unwrap();
    saved["last_valid_scan_cid"] = json!(PEER);
    fs::write(&state, saved.to_string()).unwrap();
    let scan = holding.join("scan");
    let files = ["batch-000000.json", "smart_albums.json"];
    let bytes = files.map(|name| fs::read(peer.join(name)).unwrap());
    for name in files {
        fs::rename(peer.join(name), scan.join(name)).unwrap();
    }
    fs::remove_dir_all(&peer).unwrap();
    // Capability list, migrated metadata, batch, then catalog.
    for (ordinal, name) in [(2, "meta.json"), (3, files[0]), (4, files[1])] {
        interrupt(root, ordinal, &peer.join(name));
        assert_eq!(files.map(|file| fs::read(scan.join(file)).unwrap()), bytes);
    }
    for (file, data) in files.into_iter().zip(&bytes) {
        fs::remove_file(peer.join(file)).unwrap();
        assert!(!cleanup_revoked(root, CID, &|| true));
        assert_eq!(files.map(|name| fs::read(scan.join(name)).unwrap()), bytes);
        fs::write(peer.join(file), data).unwrap();
    }
    assert!(cleanup_revoked(root, CID, &|| true));
    assert_eq!(files.map(|file| fs::read(peer.join(file)).unwrap()), bytes);
    assert!(files.iter().all(|file| !scan.join(file).exists()));
    let wanted = photos::lease_wanted(root, PEER, 5, None).unwrap();
    assert_eq!(wanted.wanted.len(), 1);
}

#[test]
fn refuse_unproven_storage_before_cleanup() {
    let Some(volume) = std::env::var_os("SOLSTONE_JOURNAL_WIN_REFS_ROOT") else {
        return;
    };
    let journal = tempfile::tempdir_in(volume).unwrap();
    let root = journal.path();
    fs::create_dir_all(root.join("config/photos")).unwrap();
    fs::create_dir(root.join("health")).unwrap();
    let files = [
        "config/push-registry.json",
        "config/photos/capable_devices.json",
        "health/owner-notices.json",
    ];
    for name in files {
        fs::write(root.join(name), b"{}").unwrap();
    }
    assert!(solstone_core_journal_io::windows_sync_dir::CleanupRoot::open(root, &|| true).is_err());
    assert!(!cleanup_revoked(root, CID, &|| true));
    for name in files {
        assert_eq!(fs::read(root.join(name)).unwrap(), b"{}");
    }
    assert!(!root.join("config/push-registry.json.lock").exists());
}
