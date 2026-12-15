// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The installer holds startup and restore exclusion throughout this call.
//! Only the initial pair of pre-generation records permits seeding.

use super::super::publication;
use super::{
    installation::{UPGRADE, mark},
    *,
};
use crate::device_migration::pending_rekeys;
use io::whole_journal_restore::{TargetUse, whole_journal_restore_blocks};
use std::time::{SystemTime, UNIX_EPOCH};

fn observed(dir: &FlatDirectory, name: &str) -> Result<Option<Held>> {
    let file = Held::capture(dir, name)?.ok_or(BAD)?;
    file.file.sync_all().map_err(|_| BAD)?;
    sync(dir)?;
    Ok(Some(file))
}

struct UpgradeReceipt {
    link: FlatDirectory,
    lineage: FlatDirectory,
    file: File,
    first: Option<Held>,
    second: Option<Held>,
}

impl UpgradeReceipt {
    pub(super) fn check(
        &self,
        name: &str,
        link: &FlatDirectory,
        lineage: &FlatDirectory,
        independent: &FlatDirectory,
    ) -> Result<()> {
        if self.link.identity() != link.identity() || self.lineage.identity() != lineage.identity()
        {
            return Err(BAD);
        }
        Held::verify(&self.first, independent, name)?;
        Held::verify(&self.second, lineage, UPGRADE)?;
        let entry = lineage
            .observe(OsStr::new(LOCK))
            .map_err(|_| BAD)?
            .ok_or(BAD)?;
        lineage
            .verify_regular_file(&self.file, &entry)
            .map_err(|_| BAD)
    }
}
impl HomeFiles {
    /// The installer holds exclusive startup, backup, issuance and
    /// destination authority throughout. No relay or listener is opened.
    /// The callback reconciles secondary state before a view can be used.
    pub fn start_installed(
        &self,
        target: &TargetUse,
        witness: &JournalRoot,
        first_upgrade: bool,
        authorized: &dyn Fn() -> bool,
        recover: impl FnOnce(&dyn Fn() -> bool) -> Result<()>,
    ) -> Result<publication::ProofView> {
        let journal = target.root();
        let current = || authorized() && !whole_journal_restore_blocks(journal.canonical_path());
        let marker = self.startup_marker(&journal, witness, first_upgrade, &current)?;
        self.start_marked(target, witness, first_upgrade, marker, &current, recover)
    }

    /// Managed installer only, with startup, archive and restore exclusion.
    /// Refuse any existing marker including an incomplete installation.
    pub fn install_first(
        &self,
        target: &TargetUse,
        witness: &JournalRoot,
        authorized: &dyn Fn() -> bool,
        recover: impl FnOnce(&dyn Fn() -> bool) -> Result<()>,
    ) -> Result<publication::ProofView> {
        let journal = target.root();
        let current = || authorized() && !whole_journal_restore_blocks(journal.canonical_path());
        let marker = self.mark_first_install(target, witness, &current)?;
        self.start_marked(target, witness, true, marker, &current, recover)
    }

    fn start_marked(
        &self,
        target: &TargetUse,
        witness: &JournalRoot,
        first_upgrade: bool,
        marker: Marker,
        current: &dyn Fn() -> bool,
        recover: impl FnOnce(&dyn Fn() -> bool) -> Result<()>,
    ) -> Result<publication::ProofView> {
        let journal = target.root();
        let granted = || current() && marker.current(&journal);
        let receipt = if self.before_first_upgrade(&journal, witness)? {
            if !first_upgrade {
                return Err(BAD);
            }
            Some(self.first_receipt(&journal, witness, &granted)?)
        } else {
            None
        };
        self.with_unix_generation_start(
            target,
            witness,
            first_upgrade,
            receipt,
            &granted,
            |ready| {
                recover(ready)?;
                if !ready() {
                    return Err(BAD);
                }
                let auth = crate::ledger::AuthorizationGuard::acquire(target).map_err(|_| BAD)?;
                self.with_lock(false, |s| {
                    if !ready() {
                        return Err(BAD);
                    }
                    auth.check().map_err(|_| BAD)?;
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map_err(|_| BAD)?
                        .as_secs();
                    let view = publication::start_view(s, now)?;
                    if !ready() {
                        return Err(BAD);
                    }
                    auth.check().map_err(|_| BAD)?;
                    s.authority()?;
                    Ok(view)
                })?
            },
        )
    }

    /// Check the installed records under the retained service without
    /// replacing the proof view used by live carriers on an ordinary rebind.
    pub fn recheck_installed(
        &self,
        target: &TargetUse,
        lineage: &JournalRoot,
        witness: &JournalRoot,
        view: &publication::ProofView,
        authorized: &dyn Fn() -> bool,
    ) -> Result<()> {
        let journal = target.root();
        if self.external.identity() != lineage.identity() {
            return Err(BAD);
        }
        let marker = self.startup_marker(&journal, witness, false, authorized)?;
        let granted = || authorized() && marker.current(&journal);
        self.with_unix_generation_start(target, witness, false, None, &granted, |ready| {
            let auth = crate::ledger::AuthorizationGuard::acquire(target).map_err(|_| BAD)?;
            self.with_lock(false, |s| {
                if !ready() {
                    return Err(BAD);
                }
                auth.check().map_err(|_| BAD)?;
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| BAD)?
                    .as_secs();
                publication::inspect_legacy(s, view, now, |_| ())?;
                auth.check().map_err(|_| BAD)?;
                s.authority()
            })?
        })
    }

    fn first_receipt(
        &self,
        journal: &JournalRoot,
        witness: &JournalRoot,
        authorized: &dyn Fn() -> bool,
    ) -> Result<UpgradeReceipt> {
        let link = self.check_identity()?;
        let current = || {
            self.upgrade_roots(journal, witness, &[])?;
            if !authorized() || self.roots()?.identity() != link.identity() {
                return Err(BAD);
            }
            Ok(())
        };
        current()?;
        let base = FlatDirectory::from_root(&self.external).map_err(|_| BAD)?;
        let independent = FlatDirectory::from_root(witness).map_err(|_| BAD)?;
        let name = OsStr::new(&self.name);
        if independent.observe(name).map_err(|_| BAD)?.is_some()
            || base.observe(name).map_err(|_| BAD)?.is_some()
        {
            return Err(BAD);
        }
        current()?;
        // Exclusive creation consumes the attempt even on a later failure.
        let lineage = base.create_child(name, 0o700).map_err(|_| BAD)?;
        directory(&lineage, true)?;
        sync(&base)?;
        current()?;
        let file = lineage
            .create_file(OsStr::new(LOCK), 0o600)
            .map_err(|_| BAD)?;
        file.sync_all().map_err(|_| BAD)?;
        sync(&lineage)?;
        let guard = acquire(&lineage, &file, Duration::ZERO)?;
        let bound = || {
            current()?;
            if child(&base, &self.name, false)?.identity() != lineage.identity() {
                return Err(BAD);
            }
            check_file(&lineage, LOCK)?.ok_or(BAD)?;
            guard
                .revalidate_bound(&lineage, OsStr::new(LOCK))
                .map_err(|_| BAD)
        };
        bound()?;
        let empty = io::list_flat_directory(&lineage, 1)
            .map_err(|_| BAD)?
            .ok_or(BAD)?;
        if empty.len() != 1 || empty[0].name != OsStr::new(LOCK) {
            return Err(BAD);
        }
        let bytes = format!("spl-upgrade-v1/{}\n", self.name);
        let first = mark(&independent, &self.name, bytes.as_bytes(), &bound)?;
        let witnessed = || {
            bound()?;
            Held::verify(&first, &independent, &self.name)
        };
        let second = mark(&lineage, UPGRADE, bytes.as_bytes(), &witnessed)?;
        let verify = || {
            witnessed()?;
            Held::verify(&second, &lineage, UPGRADE)?;
            let entries = io::list_flat_directory(&lineage, 2)
                .map_err(|_| BAD)?
                .ok_or(BAD)?;
            if entries.len() != 2 {
                return Err(BAD);
            }
            Ok(())
        };
        sync(&base)?;
        verify()?;

        Ok(UpgradeReceipt {
            link,
            lineage,
            file,
            first,
            second,
        })
    }

    /// Both the installer grant and retained roots must be live through
    /// the offline reconciliation. Only the inner file locks are released.
    fn with_unix_generation_start<T>(
        &self,
        target: &TargetUse,
        witness: &JournalRoot,
        first_upgrade: bool,
        receipt: Option<UpgradeReceipt>,
        authorized: &dyn Fn() -> bool,
        recover: impl FnOnce(&dyn Fn() -> bool) -> Result<T>,
    ) -> Result<T> {
        let journal = target.root();
        let root = journal.canonical_path();
        let link = self.check_identity()?;
        let current = || {
            self.upgrade_roots(&journal, witness, &[])?;
            if !authorized()
                || whole_journal_restore_blocks(root)
                || self.check_identity()?.identity() != link.identity()
            {
                return Err(BAD);
            }
            Ok(())
        };
        current()?;
        let base = FlatDirectory::from_root(&self.external).map_err(|_| BAD)?;
        let lineage = child(&base, &self.name, false)?;
        let independent = FlatDirectory::from_root(witness).map_err(|_| BAD)?;
        let before = format!("spl-upgrade-v1/{}\n", self.name);
        let installed = format!("spl-installed-v1/{}\n", self.name);
        let inside = observed(&lineage, UPGRADE)?;
        let lock = observed(&lineage, LOCK)?;
        let mut outside = observed(&independent, &self.name)?;
        sync(&base)?;
        if let Some(receipt) = receipt {
            receipt.check(&self.name, &link, &lineage, &independent)?;
        }
        let check = |outside: &Option<Held>| {
            current()?;
            if lineage.identity() != child(&base, &self.name, false)?.identity() {
                return Err(BAD);
            }
            Held::verify(&inside, &lineage, UPGRADE)?;
            Held::verify(&lock, &lineage, LOCK)?;
            Held::verify(outside, &independent, &self.name)
        };
        check(&outside)?;
        if inside.as_ref().ok_or(BAD)?.observed.bytes != before.as_bytes() {
            return Err(BAD);
        }
        let fresh = outside.as_ref().ok_or(BAD)?.observed.bytes == before.as_bytes();
        if fresh {
            if !first_upgrade {
                return Err(BAD);
            }
            let auth = crate::ledger::AuthorizationGuard::acquire(target).map_err(|_| BAD)?;
            let bound = || {
                check(&outside)?;
                auth.check().map_err(|_| BAD)
            };
            bound()?;
            let edges = pending_rekeys(target, self.jid, &link).map_err(|_| BAD)?;
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| BAD)?
                .as_secs();
            // Never let bootstrap recreate a missing lineage or lock.
            // The sole creatable path here is link/spl2.
            let name = OsStr::new(PRIVATE);
            if link.observe(name).map_err(|_| BAD)?.is_none() {
                let guard = acquire(&lineage, &lock.as_ref().ok_or(BAD)?.file, Duration::ZERO)?;
                bound()?;
                if lineage
                    .observe(OsStr::new(HISTORY))
                    .map_err(|_| BAD)?
                    .is_some()
                {
                    return Err(BAD);
                }
                let private = link.create_child(name, 0o700).map_err(|_| BAD)?;
                directory(&private, true)?;
                sync(&link)?;
                drop(guard);
            }
            let private = child(&link, PRIVATE, false)?;
            sync(&link)?;
            let valid = || {
                bound()?;
                if child(&link, PRIVATE, false)?.identity() != private.identity() {
                    return Err(BAD);
                }
                Ok(())
            };
            valid()?;
            outside = self.with_lock(false, |s| -> Result<Option<Held>> {
                valid()?;
                if s.lineage.identity() != lineage.identity()
                    || s.protected.identity() != private.identity()
                {
                    return Err(BAD);
                }
                for (dir, allowed) in [
                    (&lineage, &[LOCK, UPGRADE, HISTORY][..]),
                    (&private, &[KEYS][..]),
                ] {
                    for entry in io::list_flat_directory(dir, 1024)
                        .map_err(|_| BAD)?
                        .ok_or(BAD)?
                    {
                        let name = entry.name.to_str().ok_or(BAD)?;
                        if !allowed.contains(&name) && !candidate(name) {
                            return Err(BAD);
                        }
                        check_file(dir, name)?.ok_or(BAD)?;
                    }
                }
                // Check both revisions before ordinary recovery can sweep
                // candidates or select a survivor of an interrupted write.
                let history = s.history()?;
                s.protected_read = Held::capture(&s.protected, KEYS)?;
                s.binding = Binding::Both;
                s.authority()?;
                let count = publication::seed_prefix(
                    self.jid,
                    history.as_deref(),
                    s.protected_read
                        .as_ref()
                        .map(|p| p.observed.bytes.as_slice()),
                    &edges,
                )?;
                valid()?;
                publication::initialize(s, now)?;
                for &(issuer, child) in &edges[count..] {
                    valid()?;
                    publication::legacy_issue(s, issuer, child, now).map_err(|_| BAD)?;
                }
                s.barrier()?;
                valid()?;
                let result = io::atomic_replace_bound_checked(
                    &independent,
                    OsStr::new(&self.name),
                    installed.as_bytes(),
                    0o600,
                    &|| {
                        valid()
                            .and_then(|_| s.authority())
                            .map_err(|_| String::new())
                    },
                )
                .map_err(|_| BAD)?;
                let BoundAtomicOutcome::Published { observation } = result else {
                    return Err(BAD);
                };
                let next = observed(&independent, &self.name)?;
                if next.as_ref().ok_or(BAD)?.observed != observation {
                    return Err(BAD);
                }
                s.authority()?;
                auth.check().map_err(|_| BAD)?;
                Ok(next)
            })??;
        }
        if outside.as_ref().ok_or(BAD)?.observed.bytes != installed.as_bytes() {
            return Err(BAD);
        }
        let private = child(&link, PRIVATE, false)?;
        let ready = || {
            check(&outside)?;
            if child(&link, PRIVATE, false)?.identity() != private.identity() {
                return Err(BAD);
            }
            Ok(())
        };
        ready()?;
        let result = recover(&|| ready().is_ok())?;
        ready()?;
        Ok(result)
    }
}
