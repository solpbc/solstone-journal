// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::{publication::backup_cut, restore_import::ledger::backup::marked};
use super::*;
use crate::ledger::AuthorizationGuard;
use io::whole_journal_restore::TargetUse;
use std::time::{SystemTime, UNIX_EPOCH};

const RECORD: &str = "consistency";
const LEDGER: &str = "authorized_clients.json";

fn now() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| BAD)?
        .as_secs())
}

fn settings(root: &JournalRoot) -> Result<io::FileObservation> {
    let dir = FlatDirectory::open(root, Path::new("config")).map_err(|_| BAD)?;
    let current = io::read_observed_file_bounded(
        &dir,
        OsStr::new("journal.json"),
        solstone_core_journal_config_write::MAX_BOUND_CONFIG_BYTES,
    )
    .map_err(|_| BAD)?
    .ok_or(BAD)?;
    if !marked(&current.bytes)? {
        return Err(BAD);
    }
    Ok(current)
}

impl HomeFiles {
    pub fn owns_journal(&self, root: &JournalRoot) -> bool {
        self.root.identity() == root.identity()
            && root.revalidate_canonical_binding().is_ok()
            && self.check_identity().is_ok()
    }

    /// Prepare the local record only. The installed caller must attest
    /// marker durability and exclusion from conflicting operations. The
    /// archiver must still verify the actual encrypted snapshot.
    pub fn prepare_device_backup(
        &self,
        target: &TargetUse,
        authorized: &dyn Fn() -> bool,
    ) -> Result<()> {
        self.prepare_backup_at(target, authorized, &now)
    }

    pub(super) fn prepare_backup_at(
        &self,
        target: &TargetUse,
        authorized: &dyn Fn() -> bool,
        now: &dyn Fn() -> Result<u64>,
    ) -> Result<()> {
        let root = target.root();
        if !authorized() || !self.owns_journal(&root) {
            return Err(BAD);
        }
        let marker = settings(&root)?;
        let auth = AuthorizationGuard::acquire(target).map_err(|_| BAD)?;
        self.locked(false, Duration::ZERO, |s| {
            let ledger = Held::capture(&s.link, LEDGER)?;
            let raw = ledger.as_ref().map(|l| l.observed.bytes.as_slice());
            let prior = Held::capture(&s.protected, RECORD)?;
            let granted = |s: &UnixRecords<'_>| {
                if !authorized() || settings(&root)? != marker {
                    return Err(BAD);
                }
                auth.check().map_err(|_| BAD)?;
                Held::verify(&ledger, &s.link, LEDGER)?;
                s.validate_paths()
            };
            granted(s)?;
            let (bytes, high) = backup_cut(s, now()?, raw)?;
            let write = || {
                let check = || {
                    granted(s)?;
                    Held::verify(&prior, &s.protected, RECORD)?;
                    s.authority()?;
                    if self.watermark.advance(0) > high {
                        return Err(BAD);
                    }
                    Ok(())
                };
                check()?;
                let published = io::atomic_replace_bound_checked(
                    &s.protected,
                    OsStr::new(RECORD),
                    &bytes,
                    0o600,
                    &|| check().map_err(|_| String::new()),
                )
                .map_err(|_| BAD)?;
                let BoundAtomicOutcome::Published { observation } = published else {
                    return Err(BAD);
                };
                granted(s)?;
                s.authority()?;
                let file = Held::capture(&s.protected, RECORD)?.ok_or(BAD)?;
                if file.observed != observation || file.observed.bytes != bytes {
                    return Err(BAD);
                }
                file.file.sync_all().map_err(|_| BAD)?;
                sync(&s.protected)?;
                Ok(Some(file))
            };
            let result = write();
            let confirm = |s: &UnixRecords<'_>| {
                let file = result.as_ref().map_err(|_| BAD)?;
                auth.check().map_err(|_| BAD)?;
                if settings(&root)? != marker {
                    return Err(BAD);
                }
                Held::verify(&ledger, &s.link, LEDGER)?;
                s.authority()?;
                Held::verify(file, &s.protected, RECORD)
            };
            let mut observed = high;
            // A screen or the wall clock may cross a deadline during
            // either the original write or its cleanup. Recheck after
            // each barrier. No cleanup under a withdrawn grant.
            for _ in 0..2 {
                let sample = self.watermark.advance(now()?);
                let sample = if sample <= observed {
                    confirm(s)?;
                    let last = self.watermark.advance(now()?);
                    if last <= observed {
                        return Ok(());
                    }
                    last
                } else {
                    sample
                };
                granted(s)?;
                s.authority()?;
                let (renewed, persisted) = backup_cut(s, sample, raw)?;
                if bytes != renewed {
                    return Err(BAD);
                }
                observed = persisted;
            }
            confirm(s)?;
            if self.watermark.advance(now()?) > observed {
                return Err(BAD);
            }
            Ok(())
        })?
    }
}
