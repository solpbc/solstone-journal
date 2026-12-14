// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop restore exclusion is local to the retained destination.
//! The independent installation grant must attest the owner profile,
//! registered journals and current operation even before link/ exists.

use super::super::sha256;
use super::*;
use std::cell::Cell;

#[path = "../destination.rs"]
mod common;
pub use common::{Admission, CopyLease, Destination, Intent, Outcome, Prior, target};
use common::{BASE, Phase, RECEIPT};

mod fresh;
pub use fresh::Setup;
mod publish;
pub use publish::{Layout, PublishedSet};
mod settings;
pub use settings::Settings;
mod source;
mod stage;
use stage::Archive;
pub use stage::{Action, Plan, Source};

pub struct HelperHold(BoundParentLock);

struct Lease<'a> {
    destination: Destination<'a>,
    intent: Intent,
    container: FlatDirectory,
    name: String,
    dir: FlatDirectory,
    lock: Arc<HelperHold>,
    record: Option<Held>,
    failed: Cell<bool>,
    original: Option<source::Original<'a>>,
    archive: Archive,
    published: Option<Plan>,
    produced: Option<PublishedSet>,
    verified: Option<PublishedSet>,
    generation_clock: Option<Watermark>,
    installed: Option<fresh::First>,
    marker: Option<(Settings, Marker)>,
    copy_closed: bool,
    checkpoint: Option<Intent>,
}

impl<'a> Destination<'a> {
    fn check(&self, intent: Intent) -> Result<()> {
        if io::read_only_locks_enabled()
            || self.expected_target != target(self.journal)
            || !(self.authorized)(intent)
        {
            return Err(BAD);
        }
        for dir in [self.profile, self.journal] {
            dir.revalidate_canonical_binding().map_err(|_| BAD)?;
            if retained(dir.canonical_path(), false)?.identity() != dir.identity() {
                return Err(BAD);
            }
        }
        installation::separate(self.journal, self.profile)?;
        Ok(())
    }

    fn container(&self, create: bool) -> Result<FlatDirectory> {
        let parent = FlatDirectory::from_root(self.profile).map_err(|_| BAD)?;
        if self
            .journal
            .canonical_path()
            .starts_with(self.profile.canonical_path().join(BASE))
        {
            return Err(BAD);
        }
        let dir = child(&parent, BASE, create)?;
        let owner = retained(&self.profile.canonical_path().join(BASE), true)?;
        if dir.identity() != owner.identity() {
            return Err(BAD);
        }
        installation::separate(&owner, self.journal)?;
        installation::separate(self.journal, &owner)?;
        Ok(dir)
    }

    fn acquire(self, intent: Intent, prior: Option<Phase>) -> Result<Lease<'a>> {
        self.check(intent)?;
        let expected = prior
            .map(|phase| phase.bytes(self.expected_target))
            .transpose()?;
        let first = expected.is_none();
        let container = self.container(first)?;
        self.check(intent)?;
        let name = self
            .expected_target
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let dir = if first {
            container
                .create_child(OsStr::new(&name), 0o700)
                .map_err(|_| BAD)?
        } else {
            child(&container, &name, false)?
        };
        directory(&dir, true)?;
        self.check(intent)?;
        if self.container(false)?.identity() != container.identity()
            || child(&container, &name, false)?.identity() != dir.identity()
        {
            return Err(BAD);
        }
        let file = if first {
            dir.create_file(OsStr::new(LOCK), 0o600).map_err(|_| BAD)?
        } else {
            lock_file(&dir)?
        };
        let lock = acquire(&dir, &file, Duration::ZERO)?;
        let record = observe(&dir)?;
        let archive = Archive::open(record.as_ref(), expected.as_deref(), prior, &self)?;
        let mut lease = Lease {
            original: None,
            published: None,
            produced: None,
            verified: None,
            generation_clock: None,
            installed: None,
            marker: None,
            copy_closed: archive.copied,
            archive,
            checkpoint: None,
            destination: self,
            intent,
            container,
            name,
            dir,
            lock: Arc::new(HelperHold(lock)),
            record,
            failed: Cell::new(false),
        };
        lease.current()?;
        file.sync_all().map_err(|_| BAD)?;
        lease.confirm()?;
        lease.recover_archive(prior)?;
        Ok(lease)
    }
}

fn lock_file(dir: &FlatDirectory) -> Result<File> {
    let f = check_file(dir, LOCK)?.ok_or(BAD)?;
    if f.metadata().map_err(|_| BAD)?.len() != 0 {
        return Err(BAD);
    }
    Ok(f)
}

fn observe(dir: &FlatDirectory) -> Result<Option<Held>> {
    let Some(file) = check_file(dir, RECEIPT)? else {
        return Ok(None);
    };
    let len = stage::PREFIX;
    let observed = io::read_observed_file_bounded(dir, OsStr::new(RECEIPT), stage::MAX)
        .map_err(|_| BAD)?
        .ok_or(BAD)?;
    if observed.bytes.len() < len {
        return Err(BAD);
    }
    dir.verify_regular_file(&file, &observed.entry)
        .map_err(|_| BAD)?;
    Ok(Some(Held { file, observed }))
}

impl Lease<'_> {
    fn current(&self) -> Result<()> {
        let result = self.verify();
        if result.is_err() {
            self.failed.set(true);
        }
        result
    }

    fn verify(&self) -> Result<()> {
        if self.failed.get() {
            return Err(BAD);
        }
        self.destination.check(self.intent)?;
        if let Some(intent) = self.checkpoint {
            self.destination.check(intent)?;
        }
        if let Some((settings, _)) = &self.marker {
            self.destination.check(Intent::Settings(*settings))?;
        }
        if let Some(first) = self.installed {
            self.destination.check(first.intent())?;
        }
        if let Some(proof) = self.verified {
            self.destination.check(proof.intent()?)?;
            proof.current(
                self.destination.expected_target,
                self.generation_clock.as_ref().ok_or(BAD)?,
            )?;
        }
        self.verify_storage()
    }

    // End permission checks with native observations only. Calling a
    // provider again here could invalidate an already checked receipt.
    fn verify_storage(&self) -> Result<()> {
        if self.failed.get() {
            return Err(BAD);
        }
        if let Some((_, marker)) = &self.marker
            && !marker.current(self.destination.journal)
        {
            return Err(BAD);
        }
        if let Some(first) = self.installed {
            first.verify(
                &self.destination,
                self.archive.writing.is_some() || self.verified.is_some(),
            )?;
        }
        let base = self.destination.container(false)?;
        if base.identity() != self.container.identity()
            || child(&base, &self.name, false)?.identity() != self.dir.identity()
        {
            return Err(BAD);
        }
        lock_file(&self.dir)?;
        self.lock
            .0
            .revalidate_bound(&self.dir, OsStr::new(LOCK))
            .map_err(|_| BAD)?;
        match (&self.record, observe(&self.dir)?) {
            (None, None) => Ok(()),
            (Some(old), Some(now)) if old.observed == now.observed => self
                .dir
                .verify_regular_file(&old.file, &now.observed.entry)
                .map_err(|_| BAD),
            _ => Err(BAD),
        }
    }

    fn confirm(&self) -> Result<()> {
        self.current()?;
        if let Some(r) = &self.record {
            r.file.sync_all().map_err(|_| BAD)?;
        }
        sync(&self.dir)?;
        sync(&self.container)?;
        sync(self.destination.profile)?;
        self.current()
    }

    fn publish(&mut self, phase: Phase) -> Result<()> {
        self.current()?;
        if let Phase::Complete(op) = phase {
            self.finalize_archive(op)?;
        }
        self.write_phase(phase)
    }

    fn write_phase(&mut self, phase: Phase) -> Result<()> {
        let result = self.write_checked(phase, &|| Ok(()));
        if result.is_err() {
            self.failed.set(true);
        }
        result
    }

    fn write_checked(&mut self, phase: Phase, check: &dyn Fn() -> Result<()>) -> Result<()> {
        let bytes = self.encode_archive(phase)?;
        let result = io::atomic_replace_bound_checked(
            &self.dir,
            OsStr::new(RECEIPT),
            &bytes,
            0o600,
            &|| {
                self.current()
                    .and_then(|_| check())
                    .and_then(|_| self.verify_storage())
                    .map_err(|_| String::new())
            },
        )
        .map_err(|_| BAD)?;
        let BoundAtomicOutcome::Published { observation } = result else {
            return Err(BAD);
        };
        let next = observe(&self.dir)?.ok_or(BAD)?;
        if next.observed != observation || next.observed.bytes != bytes {
            return Err(BAD);
        }
        self.record = Some(next);
        self.confirm()?;
        check()?;
        self.verify_storage()
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests;

#[cfg(all(test, feature = "full-tests"))]
pub(super) fn test_time(target: [u8; 32], now: u64) -> u64 {
    stage::observe_time(target, now).unwrap()
}

#[cfg(all(test, feature = "full-tests"))]
pub(super) fn forget_time(target: [u8; 32]) {
    stage::forget_time(target);
}
