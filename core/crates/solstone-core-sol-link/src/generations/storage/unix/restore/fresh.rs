// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! First restore for a jid. Positive installation evidence is independent
//! of the eligibility of any restored service account.
use super::super::super::{
    Cid,
    restore_import::{
        History,
        ledger::{Image, Reviewed},
    },
};
use super::*;
use io::whole_journal_restore::TargetRestoreHold;
use serde::{Deserialize, Serialize};

type Native = [u64; 2];
type Digest = [u8; 32];
const BASE_DIR: &str = "spl-lineage";
const WITNESSES: &str = "spl-witness";

/// The installer authorizes the exact observations, including absence
/// and any survivor of interrupted exclusive creation.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub lineage: Option<Native>,
    pub witnesses: Option<Native>,
    pub witness: Option<Native>,
    pub journal: Option<Native>,
    pub lock: Option<Native>,
    pub marker: Option<Native>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct First {
    jid: Id,
    grant: Digest,
    setup: Setup,
}

fn name(jid: Id) -> String {
    jid.iter().map(|b| format!("{b:02x}")).collect()
}

fn node(dir: &FlatDirectory, key: &str) -> Result<Option<Native>> {
    Ok(dir
        .observe(OsStr::new(key))
        .map_err(|_| BAD)?
        .map(|entry| [entry.device, entry.inode]))
}

fn checked(dir: &FlatDirectory, key: &str, want: &[u8]) -> Result<Option<Native>> {
    let Some(f) = Held::capture(dir, key)? else {
        return Ok(None);
    };
    if f.observed.bytes != want {
        return Err(BAD);
    }
    f.file.sync_all().map_err(|_| BAD)?;
    let entry = &f.observed.entry;
    Ok(Some([entry.device, entry.inode]))
}

fn existing(dir: &FlatDirectory, key: &str) -> Result<Option<(Native, FlatDirectory)>> {
    let Some(id) = node(dir, key)? else {
        return Ok(None);
    };
    let inner = child(dir, key, false)?;
    let m = File::from(inner.as_fd().try_clone_to_owned().map_err(|_| BAD)?)
        .metadata()
        .map_err(|_| BAD)?;
    if [m.dev(), m.ino()] != id {
        return Err(BAD);
    }
    Ok(Some((id, inner)))
}

impl Setup {
    fn read(d: &Destination<'_>, jid: Id, writing: bool, staging_marker: bool) -> Result<Self> {
        let key = name(jid);
        let root = FlatDirectory::from_root(d.profile).map_err(|_| BAD)?;
        let base = existing(&root, BASE_DIR)?;
        let outside = existing(&root, WITNESSES)?;
        for (part, present) in [(BASE_DIR, base.is_some()), (WITNESSES, outside.is_some())] {
            let path = d.profile.canonical_path().join(part);
            if d.journal.canonical_path().starts_with(&path) {
                return Err(BAD);
            }
            if present {
                let held = retained(&path, true)?;
                installation::separate(&held, d.journal)?;
                installation::separate(d.journal, &held)?;
                sync(&held)?;
            }
        }
        let witness = match &outside {
            Some((_, dir)) => checked(dir, &key, format!("spl-installed-v1/{key}\n").as_bytes())?,
            None => None,
        };
        let inner = match &base {
            Some((_, dir)) => existing(dir, &key)?,
            None => None,
        };
        let (lock, marker) = match &inner {
            Some((_, dir)) => {
                let lock = checked(dir, LOCK, b"")?;
                let marker = checked(
                    dir,
                    installation::UPGRADE,
                    format!("spl-upgrade-v1/{key}\n").as_bytes(),
                )?;
                // Only an interrupted marker or generation publication
                // can leave atomic candidates. Never infer a fresh
                // installation from an unrecorded existing directory.
                for entry in io::list_flat_directory(dir, 1024)
                    .map_err(|_| BAD)?
                    .ok_or(BAD)?
                {
                    let name = entry.name.to_str().ok_or(BAD)?;
                    match name {
                        LOCK | installation::UPGRADE => {}
                        HISTORY if writing => {}
                        _ if (writing || staging_marker) && candidate(name) => {
                            check_file(dir, name)?.ok_or(BAD)?;
                        }
                        _ => return Err(BAD),
                    }
                }
                sync(dir)?;
                (lock, marker)
            }
            None => (None, None),
        };
        sync(d.profile)?;
        Ok(Self {
            lineage: base.map(|x| x.0),
            witnesses: outside.map(|x| x.0),
            witness,
            journal: inner.map(|x| x.0),
            lock,
            marker,
        })
    }

    fn nodes(self) -> [Option<Native>; 6] {
        [
            self.lineage,
            self.witnesses,
            self.witness,
            self.journal,
            self.lock,
            self.marker,
        ]
    }

    fn next(self) -> Option<usize> {
        self.nodes().iter().position(Option::is_none)
    }

    fn permits(self, actual: Self) -> bool {
        let next = self.next();
        self.nodes()
            .iter()
            .zip(actual.nodes())
            .enumerate()
            .all(|(i, (a, b))| *a == b || next == Some(i))
    }
}

impl First {
    pub(super) fn intent(self) -> Intent {
        Intent::Install(self.grant, self.setup)
    }
    pub(super) fn verify(self, d: &Destination<'_>, writing: bool) -> Result<()> {
        if self.setup != Setup::read(d, self.jid, writing, self.setup.next() == Some(5))? {
            return Err(BAD);
        }
        Ok(())
    }

    fn create(
        self,
        slot: usize,
        d: &Destination<'_>,
        current: &dyn Fn() -> Result<()>,
    ) -> Result<Native> {
        let root = FlatDirectory::from_root(d.profile).map_err(|_| BAD)?;
        let key = name(self.jid);
        let owner = match slot {
            0 | 1 => root,
            2 => child(&root, WITNESSES, false)?,
            3 => child(&root, BASE_DIR, false)?,
            4 | 5 => child(&child(&root, BASE_DIR, false)?, &key, false)?,
            _ => return Err(BAD),
        };
        let file_name = [BASE_DIR, WITNESSES, &key, &key, LOCK, installation::UPGRADE][slot];
        current()?;
        let guard = if slot == 5 {
            let before = check_file(&owner, LOCK)?.ok_or(BAD)?;
            Some(acquire(&owner, &before, Duration::ZERO)?)
        } else {
            None
        };
        let current = || {
            current()?;
            if let Some(guard) = &guard {
                guard
                    .revalidate_bound(&owner, OsStr::new(LOCK))
                    .map_err(|_| BAD)?;
            }
            Ok(())
        };
        current()?;
        if slot == 5 {
            // A crash after staging the marker can leave an unpublished
            // candidate. Remove only verified private atomic files after
            // the original directory and lock have been checkpointed.
            for entry in io::list_flat_directory(&owner, 1024)
                .map_err(|_| BAD)?
                .ok_or(BAD)?
            {
                let name = entry.name.to_str().ok_or(BAD)?;
                if candidate(name) {
                    current()?;
                    check_file(&owner, name)?.ok_or(BAD)?;
                    owner.remove_observed_entry(&entry).map_err(|_| BAD)?;
                    sync(&owner)?;
                }
            }
        }
        let observed = match slot {
            0 | 1 | 3 => {
                let dir = owner
                    .create_child(OsStr::new(file_name), 0o700)
                    .map_err(|_| BAD)?;
                directory(&dir, true)?;
                sync(&dir)?;
                let m = File::from(dir.as_fd().try_clone_to_owned().map_err(|_| BAD)?)
                    .metadata()
                    .map_err(|_| BAD)?;
                [m.dev(), m.ino()]
            }
            4 => {
                let f = owner
                    .create_file(OsStr::new(LOCK), 0o600)
                    .map_err(|_| BAD)?;
                f.sync_all().map_err(|_| BAD)?;
                let m = f.metadata().map_err(|_| BAD)?;
                [m.dev(), m.ino()]
            }
            _ => {
                let payload = if slot == 2 {
                    format!("spl-installed-v1/{key}\n")
                } else {
                    format!("spl-upgrade-v1/{key}\n")
                };
                let file = installation::mark(&owner, file_name, payload.as_bytes(), &current)?
                    .ok_or(BAD)?;
                [file.observed.entry.device, file.observed.entry.inode]
            }
        };
        sync(&owner)?;
        current()?;
        Ok(observed)
    }
}

impl CopyLease<'_> {
    pub fn publish_new(
        &mut self,
        plan: Plan,
        image: &Image<'_>,
        review: Reviewed,
        selection: Option<&[Cid]>,
        hold: &TargetRestoreHold,
    ) -> Result<PublishedSet> {
        let result = self.import(plan, image, review, selection, hold);
        if let Ok(proof) = result {
            self.0.produced = Some(proof);
        } else {
            self.0.failed.set(true);
        }
        result
    }

    fn import(
        &mut self,
        plan: Plan,
        image: &Image<'_>,
        review: Reviewed,
        selection: Option<&[Cid]>,
        hold: &TargetRestoreHold,
    ) -> Result<PublishedSet> {
        let d = self.0.destination;
        let jid = plan.incoming.jid;
        if plan.history != History::Absent
            || image.history != History::Absent
            || image.binding != plan.incoming
            || image.target != d.expected_target
            || self.0.produced.is_some()
            || self.0.archive.pending != Some(plan)
            || !(image.attested)(image)
        {
            return Err(BAD);
        }
        let target = || {
            let root = hold.drained_root().map_err(|_| BAD)?;
            if root.identity() != d.journal.identity()
                || root.canonical_path() != d.journal.canonical_path()
                || load_committed_identity_bound(&root)
                    .map_err(|_| BAD)?
                    .instance_id()
                    .replace('-', "")
                    != name(jid)
            {
                return Err(BAD);
            }
            Ok(())
        };
        target()?;
        let clock = HomeFiles::clocks(jid)?.1;
        let high = clock.advance(image.now.max(image.high_water).max(self.0.archive.observed));
        clock.advance(stage::observe_time(image.target, high)?);
        let decision = review.apply(image, selection)?.decision();
        let grant = plan.installation(decision)?;
        let writing = self.0.archive.writing.is_some();
        let staging_marker = self
            .0
            .archive
            .first
            .is_some_and(|old| old.setup.next() == Some(5));
        let setup = Setup::read(&d, jid, writing, staging_marker)?;
        let first = First { jid, grant, setup };
        match self.0.archive.first {
            None if setup.nodes()[2..].iter().all(Option::is_none)
                && self.0.archive.writing.is_none() => {}
            Some(old) if old.grant == grant && old.jid == jid && old.setup.permits(setup) => {}
            _ => return Err(BAD),
        }
        d.check(first.intent())?;
        target()?;
        first.verify(&d, writing)?;
        if self.for_reconciliation(plan)?.is_some() {
            return Err(BAD);
        }
        let lease = &mut self.0;
        lease.install_settings(plan, image, decision, hold)?;
        lease.checkpoint = Some(plan.intent(Action::Reconcile)?);
        let mut first = first;
        loop {
            let current = || {
                d.check(first.intent())?;
                if !(image.attested)(image) {
                    return Err(BAD);
                }
                target()?;
                first.verify(&d, writing)
            };
            current()?;
            if lease.archive.first != Some(first) {
                lease.archive.first = Some(first);
                lease.write_checked(Phase::Pending(plan.incoming.operation), &current)?;
            }
            let Some(slot) = first.setup.next() else {
                break;
            };
            let created = first.create(slot, &d, &|| {
                lease.current()?;
                d.check(first.intent())?;
                if !(image.attested)(image) {
                    return Err(BAD);
                }
                target()?;
                if !first.setup.permits(Setup::read(&d, jid, false, slot == 5)?) {
                    return Err(BAD);
                }
                lease.verify_storage()
            })?;
            let next = Setup::read(&d, jid, false, slot == 5)?;
            if !first.setup.permits(next) || next.nodes()[slot] != Some(created) {
                return Err(BAD);
            }
            first.setup = next;
        }
        lease.installed = Some(first);
        lease.current()?;
        let home = HomeFiles::open(
            d.journal.canonical_path(),
            &d.profile.canonical_path().join(BASE_DIR),
            jid,
        )?;
        self.publish_files(plan, image, &home, hold, None, |fresh| {
            let proposal = fresh.review()?.apply(fresh, selection)?;
            if proposal.decision() != decision {
                return Err(BAD);
            }
            Ok(proposal)
        })
    }
}
