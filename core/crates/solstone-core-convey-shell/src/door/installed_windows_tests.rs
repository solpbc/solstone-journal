// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

use super::*;
use installed::Desktop;
use solstone_core_installation_identity as install;
use solstone_core_journal_io::{
    JournalRoot, activity::ActivityLease, whole_journal_restore::TargetRestoreHold,
};
use solstone_core_system::lifecycle::{SupervisorLifecycle, WriterId};
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Host {
    desktop: Desktop,
    request: install::SetupAdmissionRequest,
    journal: Fixture,
    _base: tempfile::TempDir,
}

fn boot(journal: &Path) -> SupervisorLifecycle {
    SupervisorLifecycle::boot(
        journal,
        WriterId::parse("0123456789abcdef0123456789abcdef").unwrap(),
    )
    .unwrap()
}

impl Host {
    fn new() -> Self {
        let journal = Fixture::established(1);
        let base = tempfile::tempdir().unwrap();
        let _profile = install::TestLocalAppData::new(base.path().to_owned());
        let owner = install::owner_base().unwrap();
        let prefix = base.path().join("program");
        let exe = prefix.join("bin");
        fs::create_dir_all(&exe).unwrap();
        for anchor in [
            solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
            solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
            solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
        ] {
            let file = prefix.join("share").join(anchor);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, b"fixture").unwrap();
        }
        let request = install::SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: install::root_token_from_path(&prefix.join("share")).unwrap(),
            journal_token: install::journal_token_from_path(&journal.root).unwrap(),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: install::LegacyManifestEvidence::Absent,
            artifacts: install::ArtifactBindingEvidence::Fresh,
        };
        let guard = install::GuardFields::from_binding(
            install::admit_setup(request.clone()).unwrap().binding(),
        );
        let desktop = Desktop::synthetic(owner, exe, guard);
        Self {
            desktop,
            request,
            journal,
            _base: base,
        }
    }
    fn home(&self) -> PathBuf {
        self.desktop.profile().unwrap()
    }
    fn initialize(&self, life: &SupervisorLifecycle) -> bool {
        self.desktop
            .initialize(life, &self.journal.root, &self.journal.instance_id, &|| {
                true
            })
            .is_ok()
    }
}

#[test]
fn windows_managed_requires_current_installation_and_exclusive_startup() {
    let h = Host::new();
    let f = &h.journal;
    let root = Arc::new(JournalRoot::open(&f.root).unwrap());
    let life = boot(&f.root);
    let other = tempfile::tempdir().unwrap();
    assert!(!h.initialize(&boot(other.path())));
    assert!(
        h.desktop
            .initialize(&life, &f.root, &f.instance_id, &|| false)
            .is_err()
    );
    assert!(
        h.desktop
            .initialize(&life, &f.root, "wrong", &|| true)
            .is_err()
    );
    let activity = ActivityLease::try_acquire(root.clone()).unwrap();
    assert!(!h.initialize(&life));
    drop(activity);
    let origins = f.root.join("config/backup-origins.json");
    fs::write(&origins, b"{}").unwrap();
    assert!(!h.initialize(&life));
    fs::remove_file(origins).unwrap();
    let unfinished = f.root.join(".tmp-offload-interrupted");
    fs::write(&unfinished, b"pending").unwrap();
    assert!(!h.initialize(&life));
    fs::remove_file(unfinished).unwrap();
    let hold = TargetRestoreHold::acquire(root.clone()).unwrap();
    assert!(!h.initialize(&life));
    drop(hold);
    assert!(!h.home().join("spl-lineage").exists());
    install::admit_clean_uninstall(install::CleanUninstallRequest {
        owner: h.request.owner.clone(),
        root_token: h.request.root_token.clone(),
        artifacts: install::ArtifactBindingEvidence::Fresh,
    })
    .unwrap()
    .commit_tombstone()
    .unwrap();
    drop(install::admit_setup(h.request.clone()).unwrap());
    assert!(!h.initialize(&life));
    assert!(!h.home().join("spl-witness").exists());
}

#[test]
fn windows_managed_excludes_other_registered_homes() {
    for name in ["spl-lineage", "spl-witness"] {
        let h = Host::new();
        let life = boot(&h.journal.root);
        let mut other = h.request.clone();
        fs::create_dir(h.home().join("other")).unwrap();
        other.root_token = install::root_token_from_path(&h.home().join("other")).unwrap();
        other.journal_token =
            install::journal_token_from_path(&h.home().join(name).join("absent")).unwrap();
        drop(install::admit_setup(other).unwrap());
        assert!(!h.initialize(&life));
        assert!(!h.home().join(name).exists());
    }
}

#[tokio::test]
async fn network_windows_managed_preserves_the_running_population_on_rebind() {
    let h = Host::new();
    let f = &h.journal;
    let life = boot(&f.root);
    let mut other = h.request.clone();
    fs::create_dir(h.home().join("sibling")).unwrap();
    other.root_token = install::root_token_from_path(&h.home().join("sibling")).unwrap();
    other.journal_token = install::journal_token_from_path(&h.home().join("unrelated")).unwrap();
    drop(install::admit_setup(other).unwrap());
    let listener = door(f, LIMIT);
    let pop = &listener.loopback_carriers;
    assert!(
        pop.managed_fixture
            .set((h.desktop.clone(), h.home()))
            .is_ok()
    );
    assert!(pop.reopen(&f.root, &f.instance_id).is_err());
    assert!(!h.home().join("spl-witness").exists());
    let root = Arc::new(JournalRoot::open(&f.root).unwrap());
    let checked = std::cell::Cell::new(false);
    h.desktop
        .initialize(&life, &f.root, &f.instance_id, &|| {
            if !checked.get() && h.home().join("spl-witness").exists() {
                assert!(ActivityLease::try_acquire(root.clone()).is_err());
                checked.set(true);
            }
            true
        })
        .unwrap();
    assert!(checked.get());
    drop(ActivityLease::try_acquire(root).unwrap());
    assert!(!h.initialize(&life));
    assert!(listener.ensure_started().await);
    let service = pop.proofs().unwrap();
    let addr = local(&listener);
    let first = offered(addr, None).await.0;
    let mut peer = tls(TcpStream::connect(addr).await.unwrap(), f.client_config(0)).await;
    let mut decoder = spl_core::frame::FrameDecoder::new();
    let mut dialer = spl_core::frame::FrameDialer::default();
    for round in 0..2 {
        if round == 1 {
            assert!(listener.rebind().await);
            assert!(Arc::ptr_eq(&service, &pop.proofs().unwrap()));
            assert_eq!(first, offered(local(&listener), None).await.0);
        }
        assert_eq!(
            timeout(
                LIMIT,
                get_over_carrier(&mut peer, &mut decoder, &mut dialer, "/test")
            )
            .await
            .unwrap()
            .status,
            200
        );
    }
    listener.pause_for_recovery(&f.root).await.unwrap();
    closed(&mut peer).await;
    assert!(!listener.rebind().await);
    listener.resume_after_recovery(&f.root).await.unwrap();
    assert!(!Arc::ptr_eq(&service, &pop.proofs().unwrap()));
    listener.pause_for_recovery(&f.root).await.unwrap();
    listener.resume_after_recovery(&f.root).await.unwrap();
    let mut next = tls(
        TcpStream::connect(local(&listener)).await.unwrap(),
        f.client_config(0),
    )
    .await;
    let mut decoder = spl_core::frame::FrameDecoder::new();
    let mut dialer = spl_core::frame::FrameDialer::default();
    assert_eq!(
        timeout(
            LIMIT,
            get_over_carrier(&mut next, &mut decoder, &mut dialer, "/test")
        )
        .await
        .unwrap()
        .status,
        200
    );
    install::admit_clean_uninstall(install::CleanUninstallRequest {
        owner: h.request.owner.clone(),
        root_token: h.request.root_token.clone(),
        artifacts: install::ArtifactBindingEvidence::Fresh,
    })
    .unwrap()
    .commit_tombstone()
    .unwrap();
    drop(install::admit_setup(h.request.clone()).unwrap());
    assert!(!listener.rebind().await);
    assert!(pop.proofs().is_none());
    closed(&mut next).await;
    listener.shutdown_and_wait().await;
}

#[tokio::test]
async fn local_invitation_over_the_account_pipe_tracks_the_open_journal() {
    use solstone_core_local_endpoint::{fresh_generation, pipe_request};
    use spl_core::pairlink::v2::{Route, parse};

    let h = Host::new();
    let f = &h.journal;
    crate::local_network::save(&f.root, false).unwrap();
    let life = boot(&f.root);
    let listener = door(f, LIMIT);
    assert!(
        listener
            .loopback_carriers
            .managed_fixture
            .set((h.desktop.clone(), h.home()))
            .is_ok()
    );
    assert!(h.initialize(&life));
    let name = PathBuf::from(format!(r"\\.\pipe\solstone-local-{}", fresh_generation()));
    let _pipe =
        crate::local_endpoint::start_pipe(&name, Router::new(), listener.local_invitation_routes())
            .unwrap();
    let ask = |jid: &str| {
        let body = jid.as_bytes().to_vec();
        let pipe = name.clone();
        tokio::task::spawn_blocking(move || {
            pipe_request(&pipe, "POST", "/app/network/spl-local", Some(&body), LIMIT).unwrap()
        })
    };
    assert_eq!(ask(&f.instance_id).await.unwrap().status, 503);
    assert!(listener.ensure_started().await);
    let reply = ask(&f.instance_id).await.unwrap();
    assert_eq!(reply.status, 200);
    let reply: serde_json::Value = serde_json::from_slice(&reply.body).unwrap();
    assert_eq!(reply["jid"], f.instance_id);
    let link = parse(reply["fragment"].as_str().unwrap()).unwrap();
    assert!(matches!(link.route(), Route::Direct {addresses, port}
        if addresses == &[std::net::Ipv4Addr::LOCALHOST] && *port == local(&listener).port()));
    assert_eq!(
        ask("01984d90-3210-7143-b97e-201a446a1661")
            .await
            .unwrap()
            .status,
        409
    );
    assert_eq!(listener.listening_on_network(), Some(false));
    listener.shutdown_and_wait().await;
}
