// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use installed::{UnixDesktop, UnixStartupEvidence, inherited};
use solstone_core_installation_identity as install;
use solstone_core_journal_io::JournalRoot;
use std::{
    ffi::OsString,
    fs,
    os::unix::fs::{MetadataExt, symlink},
    path::Path,
};

fn private(path: &Path) {
    fs::create_dir_all(path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

pub(super) struct Host {
    home: tempfile::TempDir,
    desktop: UnixDesktop,
    evidence: UnixStartupEvidence,
    root: Arc<JournalRoot>,
}

impl Host {
    fn new(f: &Fixture) -> Self {
        private(&f.root);
        private(&f.root.join("link"));
        private_ledger(f);
        let home = tempfile::tempdir_in(f.root.parent().unwrap()).unwrap();
        private(home.path());
        let (desktop, evidence) = UnixDesktop::synthetic(home.path(), &f.root);
        let root = Arc::new(JournalRoot::open_no_follow(&f.root).unwrap());
        Self {
            home,
            desktop,
            evidence,
            root,
        }
    }
    pub(super) fn boot(
        &self,
    ) -> Result<Arc<linked::Service>, solstone_core_sol_link::generations::Denied> {
        self.desktop.start(&self.root, &self.evidence, &|_| true)
    }
    pub(super) fn path(&self, name: &str) -> PathBuf {
        self.desktop.profile().unwrap().join(name)
    }
}

#[tokio::test]
async fn installed_start_and_reboot() {
    let f = Fixture::established(2);
    let mut h = Host::new(&f);
    h.evidence.first_upgrade = false;
    assert!(h.boot().is_err());
    assert!(!h.path("spl-lineage").exists());
    assert!(!h.path("spl-witness").exists());
    h.evidence.first_upgrade = true;
    stage(&mut h, &f);
    let door = identity_door(&f);
    door.loopback_carriers.attach(h.boot().unwrap());
    assert!(door.ensure_started().await);
    ping(&mut legacy(&f, &door, 1).await).await;
    let mut keyed = accepted(open(&door).await, &f, Carrier::ViaSpl).await;
    ping(&mut keyed).await;
    closed(&mut legacy(&f, &door, 0).await).await;
    door.shutdown_and_wait().await;
}

#[tokio::test]
async fn installed_boot_enforces_migration_and_removal_after_a_legacy_ledger_rewrite() {
    let f = Fixture::established(2);
    let mut host = Host::new(&f);
    let path = f.root.join("link/authorized_clients.json");
    let original = fs::read(&path).unwrap();
    let phone = target(&f, 0);
    let sibling = target(&f, 1);
    let check_ledger = |present| {
        let mut ledger = AuthorizationLedger::new(&f.root);
        assert!(ledger.get(&sibling).is_some());
        assert_eq!(ledger.get(&phone).is_some(), present);
    };
    // Model a historical installation writing only the legacy device list.
    // The installed journal keeps its own protected state and lineage.
    let rewrite = || {
        fs::write(&path, &original).unwrap();
        private_ledger(&f);
        check_ledger(true);
    };

    stage(&mut host, &f);
    let first = identity_door(&f);
    first.loopback_carriers.attach(host.boot().unwrap());
    assert!(first.ensure_started().await);
    ping(&mut legacy(&f, &first, 0).await).await;
    drop(accepted(open(&first).await, &f, Carrier::ViaSpl).await);
    first.shutdown_and_wait().await;
    drop(first);

    rewrite();
    let second = identity_door(&f);
    second.loopback_carriers.attach(host.boot().unwrap());
    check_ledger(true);
    assert!(second.ensure_started().await);
    closed(&mut legacy(&f, &second, 0).await).await;
    ping(&mut legacy(&f, &second, 1).await).await;
    drop(accepted(open(&second).await, &f, Carrier::ViaSpl).await);
    let route = format!("/app/network/api/clients/{phone}");
    assert_eq!(owner_remove(&f, &second, &route, "", "DELETE").await, 200);
    check_ledger(false);
    second.shutdown_and_wait().await;
    drop(second);

    rewrite();
    let third = identity_door(&f);
    third.loopback_carriers.attach(host.boot().unwrap());
    check_ledger(false);
    assert!(third.ensure_started().await);
    let mut retired = legacy(&f, &third, 0).await;
    let err = timeout(LIMIT, retired.read_u8())
        .await
        .unwrap()
        .unwrap_err();
    assert!(matches!(
        err.get_ref()
            .and_then(|e| e.downcast_ref::<rustls::Error>()),
        Some(rustls::Error::AlertReceived(
            rustls::AlertDescription::AccessDenied
        ))
    ));
    refuse(&third, 1, ProofKind::Traffic).await;
    ping(&mut legacy(&f, &third, 1).await).await;
    third.shutdown_and_wait().await;
}

fn stage(h: &mut Host, f: &Fixture) {
    let service = h.boot().unwrap();
    let cid = spl_core::ca::sha256(f.client_der(0));
    service
        .files
        .with_lock(false, |s| {
            publication::migrate(s, ID, cid, Parents { dev: DEV, mig: MIG }, now())
        })
        .unwrap()
        .unwrap();
    drop(service);
    h.evidence.first_upgrade = false;
}

pub(super) fn attach(f: &Fixture, d: &DoorLifecycle) -> Host {
    let mut h = Host::new(f);
    stage(&mut h, f);
    d.loopback_carriers.attach(h.boot().unwrap());
    h
}
fn setup(d: &UnixDesktop, prefix: &Path, journal: &Path) -> install::GuardFields {
    let request = install::SetupAdmissionRequest {
        owner: d.owner.clone(),
        root_token: install::root_token_from_path(prefix).unwrap(),
        journal_token: install::journal_token_from_path(journal).unwrap(),
        journal_is_explicit: true,
        accept_prepared_retarget: false,
        legacy_manifest: install::LegacyManifestEvidence::Absent,
        artifacts: install::ArtifactBindingEvidence::Fresh,
    };
    install::GuardFields::from_binding(install::admit_setup(request).unwrap().binding())
}

#[test]
fn installed_guard_environment_and_version_selection() {
    let f = Fixture::established(1);
    let mut h = Host::new(&f);
    let env = install::service_guard_environment(&h.desktop.guard);
    assert!(inherited(|_| None).is_err());
    for k in env.keys() {
        for bad in [None, Some(OsString::from("!"))] {
            assert!(
                inherited(|key| if key == k {
                    bad.clone()
                } else {
                    env.get(key).map(OsString::from)
                })
                .is_err()
            );
        }
    }
    let prefix = h.home.path().join("program");
    h.boot().unwrap();
    h.evidence.first_upgrade = false;
    let profile = h.desktop.profile().unwrap();
    let marks = || {
        ["spl-lineage", "spl-witness"]
            .map(|name| profile.join(name).join(f.instance_id.replace('-', "")))
            .map(|p| fs::metadata(p).unwrap().ino())
    };
    let before = marks();
    let old = h.desktop.guard.clone();
    install::admit_clean_uninstall(install::CleanUninstallRequest {
        owner: h.desktop.owner.clone(),
        root_token: install::root_token_from_path(&prefix).unwrap(),
        artifacts: install::ArtifactBindingEvidence::Guarded(old.clone()),
    })
    .unwrap()
    .commit_tombstone()
    .unwrap();
    assert!(h.boot().is_err());
    let new = setup(&h.desktop, &prefix, &f.root);
    assert_ne!(new, old);
    assert!(h.boot().is_err());
    h.evidence.installation = new.clone();
    assert!(h.boot().is_err());
    h.desktop.guard = new.clone();
    h.evidence.installation = old;
    assert!(h.boot().is_err());
    h.evidence.installation = new;
    fs::create_dir_all(prefix.join("versions/two/bin")).unwrap();
    fs::remove_file(prefix.join("current")).unwrap();
    symlink("versions/two", prefix.join("current")).unwrap();
    assert!(h.boot().is_err());
    h.desktop.exe_dir = prefix.join("versions/two/bin");
    h.boot().unwrap();
    assert_eq!(before, marks());
}

#[test]
fn installed_excludes_registered_journals_even_below_a_nested_alias() {
    for name in ["spl-lineage", "spl-witness", "other"] {
        for nested in [true, false] {
            let f = Fixture::established(1);
            let h = Host::new(&f);
            let home = h.home.path();
            let second = home.join("second");
            private(&second);
            let alias = home.join("alias");
            let path = if nested {
                let dir = h.path(name).join("nested");
                private(&dir);
                symlink(dir, &alias).unwrap();
                alias.join("missing/journal")
            } else {
                symlink(h.desktop.profile().unwrap(), &alias).unwrap();
                alias.join(name).join("journal")
            };
            setup(&h.desktop, &second, &path);
            let config = f.root.join("config/journal.json");
            let before = fs::read(&config).unwrap();
            assert_eq!(h.boot().is_ok(), name == "other");
            if name != "other" {
                assert_eq!(fs::read(&config).unwrap(), before);
                assert!(
                    !h.path("spl-lineage")
                        .join(f.instance_id.replace('-', ""))
                        .exists()
                );
            }
        }
    }
}

#[test]
fn installed_rechecks_journal_restore_authority_and_retained_roots() {
    let f = Fixture::established(1);
    let other = Fixture::established(1);
    let mut h = Host::new(&f);
    let other_root = Arc::new(JournalRoot::open_no_follow(&other.root).unwrap());
    let inputs = [
        f.root.join("config/journal.json"),
        other.root.join("config/journal.json"),
    ];
    let capture = || inputs.each_ref().map(|p| fs::read(p).unwrap());
    let before = capture();
    assert!(
        h.desktop
            .start(&other_root, &h.evidence, &|_| true)
            .is_err()
    );
    assert!(h.desktop.start(&h.root, &h.evidence, &|_| false).is_err());
    h.evidence.jid = other.instance_id.clone();
    assert!(h.boot().is_err());
    h.evidence.jid = f.instance_id.clone();
    let hold =
        solstone_core_journal_io::whole_journal_restore::TargetRestoreHold::acquire(h.root.clone())
            .unwrap();
    assert!(h.boot().is_err());
    drop(hold);
    let lineage = h.path("spl-lineage");
    let witness = h.path("spl-witness");
    assert!(!lineage.exists() && !witness.exists());
    symlink(&other.root, &lineage).unwrap();
    assert!(h.boot().is_err());
    fs::remove_file(&lineage).unwrap();
    private(&lineage);
    fs::set_permissions(&lineage, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(h.boot().is_err());
    assert_eq!(fs::metadata(&lineage).unwrap().mode() & 0o777, 0o755);
    assert_eq!(capture(), before);
    private(&lineage);
    private(&witness);
    h.evidence.first_upgrade = false;
    assert!(h.boot().is_err());
    assert_eq!(capture(), before);
    h.evidence.first_upgrade = true;
    let moved = h.home.path().join("moved");
    let name = f.instance_id.replace('-', "");
    let result = h.desktop.start(&h.root, &h.evidence, &|_| {
        // Swap the witness directory only after first publication through it.
        if witness.join(&name).is_file() && !moved.exists() {
            fs::rename(&witness, &moved).unwrap();
            private(&witness);
        }
        true
    });
    assert!(result.is_err());
    assert!(moved.join(&name).is_file());
    assert!(h.boot().is_err());
    assert!(fs::read_dir(&witness).unwrap().next().is_none());
}

#[test]
fn installed_excludes_provider_inodes_before_publication() {
    let f = Fixture::established(1);
    let h = Host::new(&f);
    let owner = &h.desktop.owner;
    let registry = owner.path().join("namespaces");
    let prefix = h.home.path().join("program");
    let token = install::root_token_from_path(&prefix).unwrap();
    let census = || install::read_installation_journal_census(owner, &token, true).unwrap();
    let chosen = registry.join(install::namespace_name(owner.platform(), &token).as_hex());
    let empty = registry.join("ab".repeat(32));
    private(&empty);
    let before = census();
    let protected = installed::provider_directories(owner).unwrap();

    let lineage = h.path("spl-lineage");
    private(&lineage);
    let other = JournalRoot::open_no_follow(&lineage).unwrap();
    let base = owner.path();
    for dir in [base.parent().unwrap(), &base, &registry, &chosen, &empty] {
        // Independently opened handles with the identity a bind mount would expose.
        let alias = JournalRoot::open_no_follow(dir).unwrap();
        assert!(!installed::distinct(&protected, &other, &alias));
        assert!(!installed::distinct(&protected, &alias, &other));
    }
    symlink(&registry, h.path("spl-witness")).unwrap();
    assert!(h.boot().is_err());
    assert_eq!(before, census());
    assert_eq!(fs::read_dir(registry).unwrap().count(), 2);
    assert!(fs::read_dir(lineage).unwrap().next().is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn managed_listener_verifies_before_bind_and_reopens_only_after_drain() {
    use solstone_core_setup::wrapper::{WrapperCommand, render_wrapper, wrapper_paths};
    let f = Fixture::established(2);
    let mut h = Host::new(&f);
    stage(&mut h, &f);
    let door = identity_door(&f);
    let pop = &door.loopback_carriers;
    assert!(
        pop.managed_fixture
            .set((h.desktop.clone(), h.home.path().to_owned()))
            .is_ok()
    );
    let wrapper = wrapper_paths(h.home.path()).solstone;
    let exe = h.desktop.exe_dir.join("solstone");
    fs::write(&exe, b"fixture").unwrap();
    private(wrapper.parent().unwrap());
    let body = json!({"fingerprint":target(&f,0)}).to_string();
    let remove = || owner_remove(&f, &door, "/app/link/unpair", &body, "POST");
    assert_eq!(remove().await, 503);
    assert!(!door.ensure_started().await);
    assert!(pop.proofs().is_none());
    assert_eq!(remove().await, 503);
    assert!(
        AuthorizationLedger::new(&f.root)
            .get(&target(&f, 0))
            .is_some()
    );
    let text = render_wrapper(WrapperCommand::Solstone, &f.root, &exe, &h.desktop.guard).unwrap();
    fs::write(&wrapper, text).unwrap();
    assert!(door.rebind().await);
    let mut old = pop.proofs().unwrap();
    for missing in [
        wrapper.clone(),
        h.path("spl-witness"),
        f.root.join("config/journal.json"),
    ] {
        let parked = missing.with_extension("parked");
        fs::rename(&missing, &parked).unwrap();
        if missing.ends_with("journal.json") {
            let mut config: serde_json::Value =
                serde_json::from_slice(&fs::read(&parked).unwrap()).unwrap();
            config
                .as_object_mut()
                .unwrap()
                .remove("spl_backup_version")
                .unwrap();
            fs::write(&missing, serde_json::to_vec(&config).unwrap()).unwrap();
            fs::set_permissions(&missing, fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert!(!door.rebind().await);
        assert_eq!(remove().await, 503);
        assert!(
            AuthorizationLedger::new(&f.root)
                .get(&target(&f, 0))
                .is_some()
        );
        fs::rename(&parked, &missing).unwrap();
        assert!(door.rebind().await);
        assert!(!Arc::ptr_eq(&old, &pop.proofs().unwrap()));
        old = pop.proofs().unwrap();
    }
    let mut peer = accepted(open(&door).await, &f, Carrier::ViaSpl).await;
    let mut sibling = legacy(&f, &door, 1).await;
    ping(&mut peer).await;
    assert!(door.rebind().await);
    assert!(Arc::ptr_eq(&old, &pop.proofs().unwrap()));
    ping(&mut peer).await;
    ping(&mut sibling).await;
    door.pause_for_recovery(&f.root).await.unwrap();
    closed(&mut peer).await;
    closed(&mut sibling).await;
    door.resume_after_recovery(&f.root).await.unwrap();
    assert!(!Arc::ptr_eq(&old, &pop.proofs().unwrap()));
    let credentials = f.root.join("link/spl2/credentials");
    let saved = credentials.with_extension("parked");
    fs::rename(&credentials, &saved).unwrap();
    assert!(!door.rebind().await);
    assert_eq!(remove().await, 503);
    fs::rename(&saved, &credentials).unwrap();
    door.pause_for_recovery(&f.root).await.unwrap();
    door.resume_after_recovery(&f.root).await.unwrap();
    let mut fresh = accepted(open(&door).await, &f, Carrier::ViaSpl).await;
    ping(&mut fresh).await;
    assert_eq!(remove().await, 200);
    closed(&mut fresh).await;
    door.pause_for_recovery(&f.root).await.unwrap();
    fs::write(&wrapper, b"incomplete").unwrap();
    assert!(door.resume_after_recovery(&f.root).await.is_err());
    assert!(pop.proofs().is_none());
    door.shutdown_and_wait().await;
}

use solstone_core_journal_io::activity::{ActivityAdmissionError, ActivityLease};
use solstone_core_system::lifecycle::{
    PreReadySupervisorLifecycle, SupervisorBootAdmission, WriterId,
};

fn ready(f: &Fixture) -> PreReadySupervisorLifecycle {
    SupervisorBootAdmission::acquire(
        &f.root,
        WriterId::parse("0123456789abcdef0123456789abcdef").unwrap(),
    )
    .unwrap()
    .activate()
    .unwrap()
}

fn prepared(f: &Fixture) -> Host {
    use solstone_core_setup::wrapper::{WrapperCommand, render_wrapper, wrapper_paths};
    let h = Host::new(f);
    let wrapper = wrapper_paths(h.home.path()).solstone;
    let exe = h.desktop.exe_dir.join("solstone");
    fs::write(&exe, b"fixture").unwrap();
    private(wrapper.parent().unwrap());
    let text = render_wrapper(WrapperCommand::Solstone, &f.root, &exe, &h.desktop.guard).unwrap();
    fs::write(&wrapper, text).unwrap();
    h
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn first_managed_install_requires_exclusive_startup_and_preserves_legacy() {
    for count in [0, 2] {
        let f = Fixture::established(count);
        let h = prepared(&f);
        let ledger = f.root.join("link/authorized_clients.json");
        if count == 0 {
            fs::remove_file(&ledger).unwrap();
        }
        let original = fs::read(&ledger).ok();
        let config = f.root.join("config/journal.json");
        let before = fs::read(&config).unwrap();
        let attempt = |l: &PreReadySupervisorLifecycle, live: &dyn Fn() -> bool| {
            h.desktop
                .initialize(l, h.home.path(), &f.root, &f.instance_id, live)
        };
        let first = ready(&f);
        let archive = ActivityLease::try_acquire(h.root.clone()).unwrap();
        assert!(attempt(&first, &|| true).is_err());
        assert!(fs::read(&config).unwrap() == before);
        drop(archive);
        first.abort_pre_ready().unwrap();

        let startup = ready(&f);
        let challenged = std::cell::Cell::new(false);
        let live = || {
            if !challenged.get() && fs::read(&config).unwrap() != before {
                assert!(matches!(
                    ActivityLease::try_acquire(h.root.clone()),
                    Err(ActivityAdmissionError::Busy)
                ));
                assert!(
                    !h.path("spl-witness")
                        .join(f.instance_id.replace('-', ""))
                        .exists()
                );
                challenged.set(true);
            }
            true
        };
        attempt(&startup, &live).unwrap();
        assert!(challenged.get());
        ActivityLease::try_acquire(h.root.clone())
            .unwrap()
            .revalidate()
            .unwrap();
        assert!(fs::read(&ledger).ok() == original);
        let marked = fs::read(&config).unwrap();
        assert!(marked != before);
        let door = identity_door(&f);
        assert!(
            door.loopback_carriers
                .managed_fixture
                .set((h.desktop.clone(), h.home.path().to_owned()))
                .is_ok()
        );
        assert!(door.ensure_started().await);
        let old = door.loopback_carriers.proofs().unwrap();
        let mut peer = if count == 0 {
            None
        } else {
            Some(legacy(&f, &door, 0).await)
        };
        assert!(attempt(&startup, &|| true).is_err());
        assert!(fs::read(&config).unwrap() == marked);
        assert!(Arc::ptr_eq(&old, &door.loopback_carriers.proofs().unwrap()));
        if let Some(peer) = &mut peer {
            ping(peer).await;
        }
        drop(peer);
        door.shutdown_and_wait().await;
        startup.abort_pre_ready().unwrap();
        let restart = ready(&f);
        assert!(
            h.desktop
                .reopen(h.home.path(), &f.root, &f.instance_id, None, &|| true)
                .is_ok()
        );
        restart.abort_pre_ready().unwrap();
    }
}

#[test]
fn first_managed_install_rejects_unverified_or_interrupted_inputs() {
    let f = Fixture::established(1);
    let h = prepared(&f);
    let config = f.root.join("config/journal.json");
    let ledger = f.root.join("link/authorized_clients.json");
    let ops = f.root.join("link/device-migrations/operations");
    let origin = f.root.join("config/backup-origins.json");
    let before = fs::read(&config).unwrap();
    let valid = fs::read(&ledger).unwrap();
    let install = |live: &dyn Fn() -> bool| {
        let lifecycle = ready(&f);
        let result = h
            .desktop
            .initialize(&lifecycle, h.home.path(), &f.root, &f.instance_id, live);
        lifecycle.abort_pre_ready().unwrap();
        assert!(result.is_err());
        for name in ["spl-lineage", "spl-witness"] {
            assert!(!h.path(name).join(f.instance_id.replace('-', "")).exists());
        }
        assert!(!f.root.join("link/spl2").exists());
    };
    let other = Fixture::established(1);
    let wrong = ready(&other);
    assert!(
        h.desktop
            .initialize(&wrong, h.home.path(), &f.root, &f.instance_id, &|| true)
            .is_err()
    );
    wrong.abort_pre_ready().unwrap();
    let wrapper = solstone_core_setup::wrapper::wrapper_paths(h.home.path()).solstone;
    let original = fs::read(&wrapper).unwrap();
    let other_host = prepared(&other);
    let wrong_wrapper =
        fs::read(solstone_core_setup::wrapper::wrapper_paths(other_host.home.path()).solstone)
            .unwrap();
    fs::write(&wrapper, wrong_wrapper).unwrap();
    install(&|| true);
    fs::write(&wrapper, original).unwrap();
    install(&|| false);
    fs::write(&origin, b"{}").unwrap();
    install(&|| true);
    fs::remove_file(origin).unwrap();
    fs::write(&ledger, b"broken").unwrap();
    install(&|| true);
    assert!(fs::read(&ledger).unwrap() == b"broken");
    fs::write(&ledger, valid).unwrap();
    private(ops.parent().unwrap());
    private(&ops);
    let op = ops.join("01984d90-3210-7143-b97e-201a446a1661.json");
    fs::write(&op, b"{").unwrap();
    fs::set_permissions(&op, fs::Permissions::from_mode(0o600)).unwrap();
    install(&|| true);
    fs::remove_file(op).unwrap();
    assert!(fs::read(&config).unwrap() == before);
    install(&|| fs::read(&config).unwrap() == before);
    let interrupted = fs::read(&config).unwrap();
    assert!(interrupted != before);
    install(&|| true);
    assert!(
        h.desktop
            .reopen(h.home.path(), &f.root, &f.instance_id, None, &|| true)
            .is_err()
    );
    assert!(fs::read(&config).unwrap() == interrupted);
}

pub(super) fn managed_host(f: &Fixture, door: &DoorLifecycle) -> Host {
    use solstone_core_setup::wrapper::{WrapperCommand, render_wrapper, wrapper_paths};
    let mut host = Host::new(f);
    stage(&mut host, f);
    let wrapper = wrapper_paths(host.home.path()).solstone;
    let exe = host.desktop.exe_dir.join("solstone");
    fs::write(&exe, b"fixture").unwrap();
    private(wrapper.parent().unwrap());
    fs::write(
        &wrapper,
        render_wrapper(WrapperCommand::Solstone, &f.root, &exe, &host.desktop.guard).unwrap(),
    )
    .unwrap();

    set_fixture(&host, door);
    host
}

fn set_fixture(host: &Host, door: &DoorLifecycle) {
    assert!(
        door.loopback_carriers
            .managed_fixture
            .set((host.desktop.clone(), host.home.path().to_owned()))
            .is_ok()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn managed_population_excludes_competing_roots_and_views_through_stop() {
    use publication::admission::Identity;
    let f = Fixture::established(2);
    let first = identity_door(&f);
    let host = managed_host(&f, &first);
    first.adopt(DoorLifecycle::reserve_root(&f.root, 0).unwrap());
    assert!(first.ensure_started().await);
    let port = local(&first).port();
    let relay = &first.parts.relay_admissions;
    let before = relay.door_availability().unwrap();
    assert!(DoorLifecycle::reserve_root(&f.root.join("."), 0).is_err());
    assert!(DoorLifecycle::reserve_root(host.home.path(), port).is_ok());
    let contender = identity_door(&f);
    set_fixture(&host, &contender);
    assert!(!contender.ensure_started().await);
    assert_eq!(relay.door_availability(), Some(before));
    let mut peer = accepted(open(&first).await, &f, Carrier::ViaSpl).await;
    ping(&mut peer).await;
    ping(&mut legacy(&f, &first, 1).await).await;
    let network = first
        .running
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .network_carriers
        .as_ref()
        .unwrap()
        .clone();
    let (release, hold_worker) = std::sync::mpsc::channel();
    let (entered, wait) = tokio::sync::oneshot::channel();
    network.spawn(move |scope| {
        Box::pin(async move {
            scope.workers.spawn_blocking(move || {
                entered.send(()).unwrap();
                hold_worker.recv_timeout(Duration::from_secs(10)).unwrap();
            });
            std::future::pending().await
        })
    });
    wait.await.unwrap();
    {
        let mut rebinding = Box::pin(first.rebind());
        assert!(
            timeout(Duration::from_millis(70), &mut rebinding)
                .await
                .is_err()
        );
        assert!(first.rebinding.try_lock().is_err());
        let error = timeout(Duration::from_secs(4), first.pause_for_recovery(&f.root))
            .await
            .expect("recovery must also bound the wait behind rebind")
            .unwrap_err();
        assert_eq!(error, "paired door has not drained");
    }
    for _ in 0..2 {
        assert!(
            timeout(Duration::from_millis(70), first.pause_for_recovery(&f.root))
                .await
                .is_err()
        );
    }
    release.send(()).unwrap();
    first.pause_for_recovery(&f.root).await.unwrap();
    first.resume_after_recovery(&f.root).await.unwrap();
    let hold = || {
        let (lease, _) = first
            .loopback_carriers
            .live()
            .generation(Identity {
                id: ID,
                cid: spl_core::ca::sha256(f.client_der(0)),
            })
            .unwrap();
        lease.work().writer().unwrap()
    };
    let writer = hold();
    assert!(
        timeout(Duration::from_millis(70), first.pause_for_recovery(&f.root))
            .await
            .is_err()
    );
    assert!(
        timeout(Duration::from_millis(70), first.pause_for_recovery(&f.root))
            .await
            .is_err()
    );
    assert!(first.loopback_carriers.resume().is_err());
    drop(writer);
    first.pause_for_recovery(&f.root).await.unwrap();
    first.resume_after_recovery(&f.root).await.unwrap();
    let wrapper = solstone_core_setup::wrapper::wrapper_paths(host.home.path()).solstone;
    let original = fs::read(&wrapper).unwrap();
    let writer = hold();
    fs::write(&wrapper, b"invalid").unwrap();
    assert!(!first.rebind().await);
    assert!(first.loopback_carriers.needs_drain());
    fs::write(&wrapper, original).unwrap();
    drop(writer);
    assert!(first.rebind().await);
    let writer = hold();
    assert!(
        timeout(Duration::from_millis(70), first.shutdown_and_wait())
            .await
            .is_err()
    );
    assert!(
        timeout(Duration::from_millis(70), first.shutdown_and_wait())
            .await
            .is_err()
    );
    assert!(DoorLifecycle::reserve_root(&f.root, 0).is_err());
    assert!(!contender.ensure_started().await);
    let installation = first.loopback_carriers.installation.clone();
    let (release, held) = std::sync::mpsc::channel();
    let (entered, wait) = tokio::sync::oneshot::channel();
    let job = tokio::task::spawn_blocking(move || {
        let _cleanup = installation.read().unwrap();
        entered.send(()).unwrap();
        held.recv_timeout(Duration::from_secs(10)).unwrap();
    });
    wait.await.unwrap();
    drop(writer);
    assert!(
        timeout(Duration::from_millis(70), first.shutdown_and_wait())
            .await
            .is_err()
    );
    release.send(()).unwrap();
    job.await.unwrap();
    first.shutdown_and_wait().await;
    let replacement = DoorLifecycle::new(first.parts.to_options());
    replacement.adopt(DoorLifecycle::reserve_root(&f.root, 0).unwrap());
    set_fixture(&host, &replacement);
    assert!(replacement.ensure_started().await);
    let new = relay.door_availability().unwrap();
    first.shutdown();
    first.shutdown_and_wait().await;
    assert_eq!(relay.door_availability(), Some(new));
    ping(&mut legacy(&f, &replacement, 1).await).await;
    replacement.shutdown_and_wait().await;
}
