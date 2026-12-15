// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;

use solstone_core_sol_link::ledger::{
    AuthorizationLedger, AuthorizedClientsMutationError, RemoveOutcome,
};

pub(crate) fn remove_paired_device(
    journal_root: &Path,
    cid: &str,
) -> Result<RemoveOutcome, AuthorizedClientsMutationError> {
    let outcome = AuthorizationLedger::new(journal_root).remove(cid)?;
    solstone_core_sol_link::evict_live_device(journal_root, cid);
    if let Err(_error) = solstone_core_push::remove_cid_registrations(journal_root, cid) {
        log::error!("push registrations for an unpaired device could not be removed");
    }
    if let Err(_error) = solstone_core_photos_library::remove_capable_device(journal_root, cid) {
        log::error!("photos library capability record for an unpaired device could not be removed");
    }
    if let Err(_error) =
        solstone_core_photos_library::remove_unpaired_holding_device(journal_root, cid)
    {
        log::error!("photos library holding record for an unpaired device could not be removed");
    }
    if let Err(_error) =
        solstone_core_photos_library::remove_unpaired_device_collections(journal_root, cid)
    {
        log::error!("photo collection records for an unpaired device could not be removed");
    }
    if outcome.authorized_removed {
        end_device_notices(journal_root, cid);
    }
    Ok(outcome)
}

#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", all(windows, test))
))]
pub(crate) fn cleanup_revoked(root: &Path, cid: &str, current: &dyn Fn() -> bool) -> bool {
    use solstone_core_photos_library as photos;
    use solstone_core_push as push;
    if !current() {
        return false;
    }
    #[cfg(windows)]
    let Ok(guard) = solstone_core_journal_io::windows_sync_dir::CleanupRoot::open(root, current)
    else {
        return false;
    };
    let mut ok = push::revoke_cid_registrations(root, cid).is_ok();
    if !current() {
        return false;
    }
    ok &= photos::revoke_device(
        root,
        cid,
        #[cfg(windows)]
        &guard,
    )
    .is_ok();
    if !current() {
        return false;
    }
    ok &= push::owner_notice::clear_after_removal(
        root,
        &solstone_core_ingest::ingest_rejected_notice_key(cid),
    )
    .is_some();
    #[cfg(windows)]
    for name in [
        "config/push-registry.json",
        "config/push-capabilities.json",
        "config/push-alert-pause.json",
        "health/owner-notices.json",
        "health/notifications.json",
    ] {
        ok &= guard.confirm(&root.join(name)).is_ok();
    }
    #[cfg(unix)]
    for dir in ["config", "health"] {
        ok &= solstone_core_journal_io::sync_dir(root, dir).is_ok();
    }
    #[cfg(windows)]
    {
        ok &= guard.check().is_ok();
    }
    ok
}

/// A device that is no longer paired can no longer have its uploads turned
/// away, so its notice ends without a word: the owner just removed it.
pub(crate) fn end_device_notices(journal_root: &Path, cid: &str) {
    solstone_core_push::owner_notice::clear(
        journal_root,
        "",
        &solstone_core_ingest::ingest_rejected_notice_key(cid),
        None,
        time::OffsetDateTime::now_utc(),
    );
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use solstone_core_callosum::CallosumEnvelope;
    use solstone_core_sol_link::ledger::{ClientEntry, ClientRole};
    use time::OffsetDateTime;

    use super::*;

    const CID: &str = "sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

    fn raise(journal: &Path) -> bool {
        raise_at(journal, CID, OffsetDateTime::UNIX_EPOCH)
    }

    fn raise_at(journal: &Path, cid: &str, now: OffsetDateTime) -> bool {
        let envelope = CallosumEnvelope {
            tract: "owner_notice".to_owned(),
            event: "raise".to_owned(),
            ts: None,
            extra: json!({
                "key": solstone_core_ingest::ingest_rejected_notice_key(cid),
                "title": "uploads turned away",
            })
            .as_object()
            .cloned()
            .unwrap(),
        };
        crate::owner_notices::handle(journal, "", &envelope, now).is_some()
    }

    #[cfg(all(windows, feature = "full-tests"))]
    mod retirement;

    #[test]
    fn unpairing_a_device_ends_its_upload_notice() {
        let journal = tempfile::tempdir().unwrap();
        AuthorizationLedger::new(journal.path())
            .add(ClientEntry::new(
                CID,
                "Test device",
                "2026-01-01T00:00:00Z",
                "test-instance",
                ClientRole::Roleless,
            ))
            .unwrap();
        assert!(raise(journal.path()));
        assert!(!raise(journal.path()), "still active");

        assert!(
            remove_paired_device(journal.path(), CID)
                .unwrap()
                .authorized_removed
        );
        assert!(raise(journal.path()), "the episode ended with the pairing");
    }

    fn prepare_scanners(root: &Path, cid_keep: &str) {
        use solstone_core_photos_library::types::{
            AssetAlbumRef, SMART_CAPTURED_BY_ME, SMART_RECENTLY_SAVED, SMART_RECENTS, ScanAssetRow,
            SmartAlbumCatalogEntry,
        };

        let mut ledger = AuthorizationLedger::new(root);
        for (cid, label, inst) in [(cid_keep, "Phone", "i-1"), (CID, "Mac", "m-1")] {
            ledger
                .add(ClientEntry::new(
                    cid,
                    label,
                    "2026-01-01T00:00:00Z",
                    inst,
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        let catalog = vec![
            SmartAlbumCatalogEntry {
                id: "sa-cbm".to_owned(),
                subtype: SMART_CAPTURED_BY_ME,
                title: Some("Captured by Me".to_owned()),
                count: 1,
            },
            SmartAlbumCatalogEntry {
                id: "sa-saved".to_owned(),
                subtype: SMART_RECENTLY_SAVED,
                title: Some("Recently Saved".to_owned()),
                count: 0,
            },
            SmartAlbumCatalogEntry {
                id: "sa-rec".to_owned(),
                subtype: SMART_RECENTS,
                title: Some("Recents".to_owned()),
                count: 1,
            },
        ];
        let row = |id: &str| ScanAssetRow {
            id: id.to_owned(),
            cloud_id: Some("C-UNPAIR".to_owned()),
            captured_at: Some("2026-12-01T12:00:00Z".to_owned()),
            media_type: "photo".to_owned(),
            favorite: true,
            albums: vec![AssetAlbumRef {
                id: "sa-cbm".to_owned(),
                kind: "smart".to_owned(),
                subtype: SMART_CAPTURED_BY_ME,
                title: Some("Captured by Me".to_owned()),
            }],
            ..ScanAssetRow::default()
        };
        for (cid, name, kind, rid) in [
            (cid_keep, "Phone", "iphone", "p-1"),
            (CID, "Mac", "mac", "m-1"),
        ] {
            solstone_core_photos_library::scan_start(
                root,
                cid,
                name,
                kind,
                "authorized",
                1,
                catalog.clone(),
            )
            .unwrap();
            solstone_core_photos_library::scan_batch(root, cid, 0, vec![row(rid)], Some(1))
                .unwrap();
            solstone_core_photos_library::scan_finish(
                root,
                cid,
                Some(1),
                None,
                Some("authorized"),
                Some(0),
            )
            .unwrap();
        }
        solstone_core_photos_library::choose_range(
            root,
            &solstone_core_photos_library::types::RangeSpec::Preset("all".into()),
        )
        .unwrap();
        assert!(solstone_core_photos_library::device_scan_dir(root, CID).is_dir());
    }

    #[test]
    fn unpairing_a_device_prunes_photos_library_holding_record() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let cid_keep = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
        prepare_scanners(root, cid_keep);
        remove_paired_device(root, CID).unwrap();

        assert!(!solstone_core_photos_library::device_scan_dir(root, CID).exists());
        assert_eq!(
            solstone_core_photos_library::capable_device_kinds(root),
            vec!["iphone".to_owned()]
        );
        let dash = solstone_core_photos_library::dashboard_state(root).unwrap();
        assert_eq!(dash.devices.len(), 1);
        assert_eq!(dash.devices[0].cid, cid_keep);
        let leased = solstone_core_photos_library::lease_wanted(root, cid_keep, 5, None).unwrap();
        assert_eq!(leased.wanted.len(), 1);
        assert!(leased.wanted[0].can_report_gone);
    }
}
