// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Capture only a drained installed home. Retain setup and destination
//! exclusion across discovery, staging and issuance of the copy permit.

use super::super::super::{
    publication as tx,
    restore_import::{Binding, History, Staged},
};
use super::*;
use crate::ledger::AuthorizationGuard;
use io::whole_journal_restore::TargetRestoreHold;

#[derive(Clone, Copy)]
pub(super) struct Original<'a> {
    pub(super) home: &'a HomeFiles,
    pub(super) hold: &'a TargetRestoreHold,
}

impl Original<'_> {
    pub(super) fn locked<T>(
        self,
        d: Destination<'_>,
        intent: Intent,
        finish: &dyn Fn() -> Result<()>,
        run: impl FnOnce(&mut UnixRecords<'_>, &dyn Fn() -> Result<()>) -> Result<T>,
    ) -> Result<T> {
        let home = self.home;
        let witness = retained(&d.profile.canonical_path().join("spl-witness"), true)?;
        let outside = FlatDirectory::from_root(&witness).map_err(|_| BAD)?;
        let live = || {
            d.check(intent)?;
            let root = self.hold.drained_root().map_err(|_| BAD)?;
            if root.identity() != d.journal.identity()
                || root.canonical_path() != d.journal.canonical_path()
                || home.external.canonical_path() != d.profile.canonical_path().join("spl-lineage")
                || home.root.canonical_path() != root.canonical_path()
            {
                return Err(BAD);
            }
            home.upgrade_roots(&root, &witness, &[])
        };
        live()?;
        let link = home.check_identity()?;
        let sidecar = "authorized_clients.json.lock";
        let before = check_file(&link, sidecar)?.ok_or(BAD)?;
        let auth = AuthorizationGuard::restore(self.hold).map_err(|_| BAD)?;
        live()?;
        home.locked(false, Duration::ZERO, |s| {
            let marker = Held::capture(&s.lineage, installation::UPGRADE)?;
            let installed = Held::capture(&outside, &home.name)?;
            for (record, expected, dir) in [
                (
                    &marker,
                    format!("spl-upgrade-v1/{}\n", home.name),
                    &s.lineage,
                ),
                (
                    &installed,
                    format!("spl-installed-v1/{}\n", home.name),
                    &outside,
                ),
            ] {
                let r = record.as_ref().ok_or(BAD)?;
                if r.observed.bytes != expected.as_bytes() {
                    return Err(BAD);
                }
                r.file.sync_all().map_err(|_| BAD)?;
                sync(dir)?;
            }
            let base = FlatDirectory::from_root(&home.external).map_err(|_| BAD)?;
            let lineage = child(&base, &home.name, false)?;
            if lineage.identity() != s.lineage.identity() {
                return Err(BAD);
            }
            let valid = || {
                live()?;
                auth.check().map_err(|_| BAD)?;
                if home.check_identity()?.identity() != link.identity() {
                    return Err(BAD);
                }
                check_file(&link, sidecar)?.ok_or(BAD)?;
                let entry = link
                    .observe(OsStr::new(sidecar))
                    .map_err(|_| BAD)?
                    .ok_or(BAD)?;
                link.verify_regular_file(&before, &entry).map_err(|_| BAD)?;
                if child(&base, &home.name, false)?.identity() != lineage.identity() {
                    return Err(BAD);
                }
                Held::verify(&marker, &lineage, installation::UPGRADE)?;
                Held::verify(&installed, &outside, &home.name)
            };
            valid()?;
            let result = run(s, &valid)?;
            valid()?;
            s.authority()?;
            finish()?;
            Ok(result)
        })?
    }

    pub(super) fn check(self, lease: &Lease<'_>, expected: Source, action: Action) -> Result<()> {
        let plan = lease.archive.pending.ok_or(BAD)?;
        if self.home.jid != expected.jid || plan.outgoing != Some(expected) {
            return Err(BAD);
        }
        self.locked(
            lease.destination,
            Intent::InspectSource(plan.incoming.operation, self.home.jid),
            &|| lease.verify_storage(),
            |s, _| {
                tx::matches_source(s, expected.committed)?;
                lease.grant(action, plan)
            },
        )
    }
}

impl<'a> CopyLease<'a> {
    /// Discovery does not issue a permit. Persist and independently
    /// authorize the exact plan before preparing it.
    pub fn identify_source(&self, home: &HomeFiles, hold: &TargetRestoreHold) -> Result<Source> {
        let lease = &self.0;
        if lease.archive.pending.is_some() {
            return Err(BAD);
        }
        lease.current()?;
        let target = lease.destination.expected_target;
        let result = Original { home, hold }.locked(
            lease.destination,
            Intent::InspectSource(self.1, home.jid),
            &|| lease.verify_storage(),
            |s, valid| {
                let now = stage::observe_time(target, lease.archive.observed)?;
                let (records, high) = tx::restore_source(s, now)?;
                stage::observe_time(target, high)?;
                lease.current()?;
                valid()?;
                Ok(Source {
                    jid: home.jid,
                    committed: sha256(&records.history),
                })
            },
        );
        if result.is_err() {
            lease.failed.set(true);
        }
        lease.current()?;
        result
    }

    /// Before the first overwrite, including a resumed operation, bind
    /// the existing source to this lease. No use after replacement.
    pub fn prepare_existing(
        &mut self,
        plan: Plan,
        home: &'a HomeFiles,
        hold: &'a TargetRestoreHold,
    ) -> Result<()> {
        let original = Original { home, hold };
        let result = self.bind_existing(plan, original);
        if result.is_err() {
            self.0.failed.set(true);
        }
        result
    }

    fn bind_existing(&mut self, plan: Plan, original: Original<'a>) -> Result<()> {
        let expected = plan.outgoing.ok_or(BAD)?;
        if original.home.jid != expected.jid
            || plan.incoming.operation != self.1
            || self.0.copy_closed
            || self.0.published.is_some()
            || Arc::get_mut(&mut self.0.lock).is_none()
        {
            return Err(BAD);
        }
        let dest = self.0.destination;
        let target = dest.expected_target;
        if let Some(pending) = self.0.archive.pending {
            if pending != plan {
                return Err(BAD);
            }
            self.0.grant(Action::Prepare, plan)?;
            original.check(&self.0, expected, Action::Prepare)?;
        } else {
            self.0.grant(Action::Prepare, plan)?;
            original.locked(
                dest,
                Intent::InspectSource(self.1, original.home.jid),
                &|| Ok(()),
                |s, valid| {
                    let now = stage::observe_time(target, self.0.archive.observed)?;
                    let (records, high) = tx::restore_source(s, now)?;
                    let observed = stage::observe_time(target, high)?;
                    let binding = Binding {
                        jid: expected.jid,
                        ..plan.incoming
                    };
                    let history = History::Surviving {
                        target,
                        committed: expected.committed,
                    };
                    let check = || {
                        valid()?;
                        s.authority()
                    };
                    let saved =
                        Staged::prepare(binding, history, &records, observed, &|_, _, _| {
                            check().is_ok()
                        })?;
                    self.install(plan, Some(saved), &check)
                },
            )?;
        }
        self.0.grant(Action::Prepare, plan)?;
        self.0.original = Some(original);
        Ok(())
    }
}
