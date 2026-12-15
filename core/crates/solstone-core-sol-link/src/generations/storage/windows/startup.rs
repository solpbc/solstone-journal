// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline installation and service recovery under a supervisor grant.

use super::super::{
    publication::{self, ProofView},
    restore_import::ledger::backup::{FORMAT, MARKER, marked},
};
use super::*;
use crate::device_migration::pending_rekeys;
use crate::ledger::AuthorizationGuard;
use io::whole_journal_restore::{TargetUse, whole_journal_restore_blocks};
use io::windows_custody::create_private_directory;
use io::windows_sync_dir::{RetainedRead, read_single_link_file};
use solstone_core_journal_config::fingerprint_journal_config_bytes as fingerprint;
use solstone_core_journal_config_write::{
    BoundConfigOutcome, DirectoryFlush, MAX_BOUND_CONFIG_BYTES,
    conditional_update_journal_config_at_root_checked as update,
};
use std::time::{SystemTime, UNIX_EPOCH};

const SETTINGS: &str = "journal.json";
const SIDECAR: &str = "authorized_clients.json.lock";
const LEDGER: &str = "authorized_clients.json";
const RECEIPT: &str = "relay-upgrade";

fn now() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| BAD)?
        .as_secs())
}

fn read(dir: &WindowsFlatDirectory, name: &str) -> Result<Option<RetainedRead>> {
    if name == SETTINGS {
        return io::windows_sync_dir::read_single_link_file_bounded(
            dir,
            OsStr::new(name),
            MAX_BOUND_CONFIG_BYTES,
        )
        .map_err(|_| BAD);
    }
    read_single_link_file(dir, OsStr::new(name)).map_err(|_| BAD)
}

fn same(a: Option<&RetainedRead>, b: Option<&RetainedRead>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.identity() == b.identity() && a.observation() == b.observation(),
        _ => false,
    }
}

struct Marker {
    parent: WindowsFlatDirectory,
    file: RetainedRead,
}

impl Marker {
    fn read(root: &JournalRoot) -> Result<Self> {
        let parent = child(root, OsStr::new("config"))?;
        if !parent.is_local_ntfs() {
            return Err(BAD);
        }
        let file = read(&parent, SETTINGS)?.ok_or(BAD)?;
        Ok(Self { parent, file })
    }

    fn check(&self, root: &JournalRoot) -> Result<()> {
        if child(root, OsStr::new("config"))?.identity() != self.parent.identity()
            || !same(Some(&self.file), read(&self.parent, SETTINGS)?.as_ref())
        {
            return Err(BAD);
        }
        root.revalidate_canonical_binding().map_err(|_| BAD)
    }

    fn confirm(&self, root: &JournalRoot, grant: &dyn Fn() -> Result<()>) -> Result<()> {
        if !marked(self.file.bytes())? {
            return Err(BAD);
        }
        io::confirm_ntfs_observation(&self.parent, &self.file, &|| {
            grant()
                .and_then(|()| self.check(root))
                .map_err(|_| String::new())
        })
        .map_err(|_| BAD)
    }

    fn install(self, root: &Arc<JournalRoot>, grant: &dyn Fn() -> Result<()>) -> Result<Self> {
        if marked(self.file.bytes())? {
            return Err(BAD);
        }
        // The config writer uses an ordinary NT rename. Retaining an open
        // destination through that rename denies replacement on Windows.
        // Compare the full original identity and observation at each check.
        let id = self.file.identity();
        let original = self.file.observation().clone();
        drop(self.file);
        let outcome = update(
            root,
            &fingerprint(&original.bytes),
            |settings| {
                let mut next = settings.clone();
                next.insert(MARKER.into(), FORMAT.into());
                Some(next)
            },
            io::LockOptions::default(),
            &|| {
                grant().map_err(|_| String::new())?;
                let current = Self::read(root).map_err(|_| String::new())?;
                if current.parent.identity() != self.parent.identity()
                    || current.file.identity() != id
                    || current.file.observation() != &original
                {
                    return Err(String::new());
                }
                Ok(())
            },
        )
        .map_err(|_| BAD)?;
        let BoundConfigOutcome::Published(facts) = outcome else {
            return Err(BAD);
        };
        let next = Self::read(root)?;
        if facts.directory_flush != DirectoryFlush::Unavailable
            || facts.durability_uncertainty.is_some()
            || facts.observation_uncertainty.is_some()
            || facts.confirmation_refusal.is_some()
            || next.parent.identity() != self.parent.identity()
            || facts.published_file.as_ref() != Some(&next.file.observation().entry)
            || facts.published_identity != Some(next.file.identity().into())
            || facts.candidate_sha256 != fingerprint(next.file.bytes())
        {
            return Err(BAD);
        }
        next.confirm(root, grant)?;
        Ok(next)
    }
}

struct Roots<'a> {
    home: &'a HomeFiles,
    target: &'a TargetUse,
    witness: &'a JournalRoot,
    outside: WindowsFlatDirectory,
    link: WindowsFlatDirectory,
    grant: &'a dyn Fn() -> bool,
}

impl<'a> Roots<'a> {
    fn retain(
        home: &'a HomeFiles,
        target: &'a TargetUse,
        witness: &'a JournalRoot,
        grant: &'a dyn Fn() -> bool,
    ) -> Result<Self> {
        for other in [&home.root, &home.account] {
            disjoint(witness.canonical_path(), other)?;
            disjoint(other.canonical_path(), witness)?;
        }
        let path = witness.canonical_path();
        let outside = child(
            &root(path.parent().ok_or(BAD)?)?,
            path.file_name().ok_or(BAD)?,
        )?;
        let link = home.check_identity()?;
        let roots = Self {
            home,
            target,
            witness,
            outside,
            link,
            grant,
        };
        roots.check()?;
        Ok(roots)
    }

    fn check(&self) -> Result<()> {
        let root = self.target.root();
        if !(self.grant)()
            || io::read_only_locks_enabled()
            || !self.home.owns_journal(&root)
            || whole_journal_restore_blocks(root.canonical_path())
            || self.link.identity() != self.home.check_identity()?.identity()
            || self.outside.object_identity() != self.witness.identity()
            || !self.link.is_local_ntfs()
            || !self.outside.is_local_ntfs()
            || !self.home.base.is_local_ntfs()
        {
            return Err(BAD);
        }
        self.witness.revalidate_canonical_binding().map_err(|_| BAD)
    }

    fn empty(&self) -> Result<()> {
        self.check()?;
        for dir in [&self.home.base, &self.outside] {
            if dir
                .open_child_bound(OsStr::new(&self.home.name))
                .map_err(|_| BAD)?
                .is_some()
            {
                return Err(BAD);
            }
        }
        if self
            .link
            .open_child_bound(OsStr::new("spl2"))
            .map_err(|_| BAD)?
            .is_some()
        {
            return Err(BAD);
        }
        Ok(())
    }

    fn seed(&self) -> Result<()> {
        let h = self.home;
        self.empty()?;
        let auth = AuthorizationGuard::acquire_checked(self.target, self.grant).map_err(|_| BAD)?;
        let ledger = read(&self.link, LEDGER)?;
        if let Some(row) = &ledger {
            h.validate_inventory(row.bytes())?;
        }
        let edges = pending_rekeys(self.target, h.jid, &self.link).map_err(|_| BAD)?;
        let mut preview = crate::generations::Generations::new(h.jid);
        for &(issuer, child) in &edges {
            preview.legacy_issue(issuer, child)?;
        }
        let unchanged = || {
            self.check()?;
            auth.check().map_err(|_| BAD)?;
            if !same(ledger.as_ref(), read(&self.link, LEDGER)?.as_ref())
                || edges != pending_rekeys(self.target, h.jid, &self.link).map_err(|_| BAD)?
            {
                return Err(BAD);
            }
            Ok(())
        };
        let root = self.target.root();
        let marker = Marker::read(&root)?.install(&root, &|| {
            self.empty()?;
            unchanged()
        })?;
        let name = OsStr::new(&h.name);
        self.empty()?;
        let external = create_private_directory(&self.outside, name).map_err(|_| BAD)?;
        let valid = || {
            unchanged()?;
            marker.check(&root)
        };
        let before = format!("spl-upgrade-v1/{}\n", h.name);
        let first = write(&external, before.as_bytes(), &None, &valid)?;
        let witnessed = || {
            valid()?;
            Held::verify(&first, &external, RECEIPT)
        };
        witnessed()?;
        let local = create_private_directory(&h.base, name).map_err(|_| BAD)?;
        let inside = write(&local, before.as_bytes(), &None, &witnessed)?;
        let held = || {
            witnessed()?;
            Held::verify(&inside, &local, RECEIPT)
        };
        held()?;
        drop(
            PrivateLock::acquire(&local, OsStr::new(LOCK), true, Duration::ZERO)
                .map_err(|_| BAD)?,
        );
        h.with_lock(false, |s| {
            let current = || {
                held()?;
                if s.dir.identity() != local.identity() {
                    return Err(BAD);
                }
                s.binding()
            };
            current()?;
            if s.history()?.is_some() || s.protected()?.is_some() {
                return Err(BAD);
            }
            let time = now()?;
            publication::initialize(s, time)?;
            for &(issuer, child) in &edges {
                held()?;
                publication::legacy_issue(s, issuer, child, time).map_err(|_| BAD)?;
            }
            s.barrier()?;
            let installed = format!("spl-installed-v1/{}\n", h.name);
            write(&external, installed.as_bytes(), &first, &|| {
                valid()?;
                Held::verify(&inside, &local, RECEIPT)?;
                s.validate()
            })?;
            s.validate()
        })?
    }
}

fn write(
    dir: &PrivateDirectory,
    bytes: &[u8],
    prior: &Option<Held>,
    valid: &dyn Fn() -> Result<()>,
) -> Result<Option<Held>> {
    let id = io::replace_ntfs_observed(
        dir,
        OsStr::new(RECEIPT),
        bytes,
        &|| valid().map_err(|_| String::new()),
        &|| Held::verify(prior, dir, RECEIPT).map_err(|_| String::new()),
    )
    .map_err(|_| BAD)?;
    let read = Held::capture(dir, RECEIPT)?;
    let held = read.as_ref().ok_or(BAD)?;
    if held.id != id || held.bytes != bytes {
        return Err(BAD);
    }
    valid()?;
    Ok(read)
}
fn receipt(
    dir: &PrivateDirectory,
    expected: &str,
    valid: &dyn Fn() -> Result<()>,
) -> Result<Option<Held>> {
    valid()?;
    let held = Held::capture(dir, RECEIPT)?;
    let file = held.as_ref().ok_or(BAD)?;
    if file.bytes != expected.as_bytes() {
        return Err(BAD);
    }
    io::confirm_ntfs_record(dir, OsStr::new(RECEIPT), file.id, &file.bytes, &|| {
        valid().map_err(|_| String::new())
    })
    .map_err(|_| BAD)?;
    Held::verify(&held, dir, RECEIPT)?;
    Ok(held)
}

impl Roots<'_> {
    fn installed<T>(&self, run: impl FnOnce(&dyn Fn() -> bool) -> Result<T>) -> Result<T> {
        self.check()?;
        let root = self.target.root();
        let marker = Marker::read(&root)?;
        marker.confirm(&root, &|| self.check())?;
        let h = self.home;
        let name = OsStr::new(&h.name);
        let local = open_private_directory(&h.base, name, false).map_err(|_| BAD)?;
        let independent = open_private_directory(&self.outside, name, false).map_err(|_| BAD)?;
        let valid = || {
            self.check()?;
            marker.check(&root)
        };
        let inside = receipt(&local, &format!("spl-upgrade-v1/{}\n", h.name), &valid)?;
        let outside = receipt(
            &independent,
            &format!("spl-installed-v1/{}\n", h.name),
            &valid,
        )?;
        let lock = || {
            open_private_file(&local, OsStr::new(LOCK))
                .map_err(|_| BAD)?
                .ok_or(BAD)
        };
        let sidecar = || {
            io::windows_sync_dir::open_windows_regular_file_from_bound_parent(
                &self.link,
                OsStr::new(SIDECAR),
                &root.canonical_path().join("link"),
            )
            .map_err(|_| BAD)?
            .ok_or(BAD)
        };
        let original = sidecar()?;
        let expected = io::windows_file_identity(&original).map_err(|_| BAD)?;
        let retained = lock()?;
        let id = io::windows_file_identity(&retained).map_err(|_| BAD)?;
        let check = || {
            valid()?;
            Held::verify(&inside, &local, RECEIPT)?;
            Held::verify(&outside, &independent, RECEIPT)?;
            if io::windows_file_identity(&sidecar()?).map_err(|_| BAD)? != expected
                || io::windows_file_identity(&lock()?).map_err(|_| BAD)? != id
            {
                return Err(BAD);
            }
            Ok(())
        };
        check()?;
        let result = run(&|| check().is_ok())?;
        check()?;
        Ok(result)
    }

    fn guarded<T>(
        &self,
        ready: &dyn Fn() -> bool,
        run: impl FnOnce(&mut WindowsRecords<'_>) -> Result<T>,
    ) -> Result<T> {
        if !ready() {
            return Err(BAD);
        }
        let name = OsStr::new(SIDECAR);
        let lock = io::open_existing_parent_lock_bound(
            &self.link,
            name,
            io::DEFAULT_LOCK_TIMEOUT,
            io::DEFAULT_LOCK_POLL_INTERVAL,
        )
        .map_err(|_| BAD)?
        .ok_or(BAD)?;
        self.home.with_lock(false, |s| {
            let check = || {
                if !ready() {
                    return Err(BAD);
                }
                lock.revalidate_bound(&self.link, name).map_err(|_| BAD)
            };
            check()?;
            let value = run(s)?;
            s.barrier()?;
            check()?;
            Ok(value)
        })?
    }
}

impl HomeFiles {
    /// The managed installer must hold exclusive startup, archive and restore
    /// authority, including while the callback recovers retired devices.
    pub fn install_first(
        &self,
        target: &TargetUse,
        witness: &JournalRoot,
        authorized: &dyn Fn() -> bool,
        recover: impl FnOnce(&dyn Fn() -> bool) -> Result<()>,
    ) -> Result<ProofView> {
        let roots = Roots::retain(self, target, witness, authorized)?;
        roots.seed()?;
        self.start_installed(target, witness, authorized, recover)
    }

    /// Reopening is never permitted to initialize missing records.
    pub fn start_installed(
        &self,
        target: &TargetUse,
        witness: &JournalRoot,
        authorized: &dyn Fn() -> bool,
        recover: impl FnOnce(&dyn Fn() -> bool) -> Result<()>,
    ) -> Result<ProofView> {
        let roots = Roots::retain(self, target, witness, authorized)?;
        roots.installed(|ready| {
            roots.guarded(ready, |s| publication::inspect(s, now()?, |_, _| Ok(())))?;
            recover(ready)?;
            roots.guarded(ready, |s| publication::start_view(s, now()?))
        })
    }

    /// Rebinding a live listener must preserve its existing view.
    pub fn recheck_installed(
        &self,
        target: &TargetUse,
        lineage: &JournalRoot,
        witness: &JournalRoot,
        view: &ProofView,
        authorized: &dyn Fn() -> bool,
    ) -> Result<()> {
        if lineage.identity() != self.account.identity() {
            return Err(BAD);
        }
        lineage.revalidate_canonical_binding().map_err(|_| BAD)?;
        let roots = Roots::retain(self, target, witness, authorized)?;
        roots.installed(|ready| {
            roots.guarded(ready, |s| {
                publication::inspect_legacy(s, view, now()?, |_| ())
            })
        })
    }
}
