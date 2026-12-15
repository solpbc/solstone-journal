// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::{
    restore_import::ledger::backup::{FORMAT, MARKER, marked},
    sha256,
};
use super::*;
use solstone_core_journal_config::fingerprint_journal_config_bytes;
use solstone_core_journal_config_write::{
    BoundConfigOutcome, DirectoryFlush, MAX_BOUND_CONFIG_BYTES,
    conditional_update_journal_config_at_root_checked as update,
};

const LEAF: &str = "journal.json";
type Digest = [u8; 32];

/// Retained only for the startup or restore operation. Never expose
/// the settings contents or infer upgrade authority from the version.
pub struct Marker {
    dir: FlatDirectory,
    file: File,
    observed: io::FileObservation,
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    pub(super) static FAIL_SYNC: std::cell::Cell<Option<usize>> = const {std::cell::Cell::new(None)};
}

impl Marker {
    pub(super) fn read(root: &JournalRoot) -> Result<Self> {
        let dir = FlatDirectory::open(root, Path::new("config")).map_err(|_| BAD)?;
        let observed =
            io::read_observed_file_bounded(&dir, OsStr::new(LEAF), MAX_BOUND_CONFIG_BYTES)
                .map_err(|_| BAD)?
                .ok_or(BAD)?;
        let file = dir.open_regular_file(&observed.entry).map_err(|_| BAD)?;
        let result = Self {
            dir,
            file,
            observed,
        };
        result.check(root)?;
        Ok(result)
    }

    fn check(&self, root: &JournalRoot) -> Result<()> {
        let dir = FlatDirectory::open(root, Path::new("config")).map_err(|_| BAD)?;
        let meta = self.file.metadata().map_err(|_| BAD)?;
        if self.dir.identity() != dir.identity()
            || meta.nlink() != 1
            || meta.uid() != geteuid().as_raw()
            || io::read_observed_file_bounded(&dir, OsStr::new(LEAF), MAX_BOUND_CONFIG_BYTES)
                .map_err(|_| BAD)?
                .as_ref()
                != Some(&self.observed)
        {
            return Err(BAD);
        }
        dir.verify_regular_file(&self.file, &self.observed.entry)
            .map_err(|_| BAD)?;
        root.revalidate_canonical_binding().map_err(|_| BAD)
    }

    pub fn current(&self, root: &JournalRoot) -> bool {
        self.check(root).is_ok() && marked(&self.observed.bytes) == Ok(true)
    }

    pub(super) fn digest(&self) -> Digest {
        sha256(&self.observed.bytes)
    }

    pub(super) fn after(&self, allow_install: bool) -> Result<Digest> {
        if marked(&self.observed.bytes)? {
            return Ok(self.digest());
        }
        if !allow_install {
            return Err(BAD);
        }
        let mut config: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&self.observed.bytes).map_err(|_| BAD)?;
        config.insert(MARKER.into(), FORMAT.into());
        let mut bytes = serde_json::to_vec_pretty(&config).map_err(|_| BAD)?;
        bytes.push(b'\n');
        if bytes.len() > MAX_BOUND_CONFIG_BYTES {
            return Err(BAD);
        }
        Ok(sha256(&bytes))
    }

    pub(super) fn install(
        self,
        root: &Arc<JournalRoot>,
        after: Digest,
        authorized: &dyn Fn() -> Result<()>,
    ) -> Result<Self> {
        authorized()?;
        self.check(root)?;
        let next = if self.digest() == after {
            self
        } else {
            if self.after(true)? != after {
                return Err(BAD);
            }
            let expected = fingerprint_journal_config_bytes(&self.observed.bytes);
            let result = update(
                root,
                &expected,
                |config| {
                    let mut updated = config.clone();
                    updated.insert(MARKER.into(), FORMAT.into());
                    Some(updated)
                },
                io::LockOptions::default(),
                &|| {
                    authorized()
                        .and_then(|_| self.check(root))
                        .map_err(|_| String::new())
                },
            )
            .map_err(|_| BAD)?;
            let BoundConfigOutcome::Published(facts) = result else {
                return Err(BAD);
            };
            let published = Self::read(root)?;
            if facts.directory_flush != DirectoryFlush::Synced
                || facts.durability_uncertainty.is_some()
                || facts.observation_uncertainty.is_some()
                || facts.confirmation_refusal.is_some()
                || facts.published_file.as_ref() != Some(&published.observed.entry)
                || facts.candidate_sha256
                    != fingerprint_journal_config_bytes(&published.observed.bytes)
                || published.dir.identity() != self.dir.identity()
            {
                return Err(BAD);
            }
            published
        };
        authorized()?;
        if !next.current(root) || next.digest() != after {
            return Err(BAD);
        }
        for file in [next.file.as_fd(), next.dir.as_fd(), root.as_fd()] {
            #[cfg(all(test, feature = "full-tests"))]
            if let Some(remaining) = FAIL_SYNC.take() {
                let Some(remaining) = remaining.checked_sub(1) else {
                    return Err(BAD);
                };
                FAIL_SYNC.set(Some(remaining));
            }
            sync(&file)?;
        }
        authorized()?;
        next.check(root)?;
        Ok(next)
    }
}

impl HomeFiles {
    /// One explicit installation, never recovery. Validate legacy inputs
    /// under authorization before consuming a first-run marker. A marked
    /// snapshot with no local witnesses requires restore reconciliation.
    pub(super) fn mark_first_install(
        &self,
        target: &io::whole_journal_restore::TargetUse,
        witness: &JournalRoot,
        authorized: &dyn Fn() -> bool,
    ) -> Result<Marker> {
        let root = target.root();
        if !authorized()
            || !self.owns_journal(&root)
            || !self.before_first_upgrade(&root, witness)?
        {
            return Err(BAD);
        }
        let auth = crate::ledger::AuthorizationGuard::acquire(target).map_err(|_| BAD)?;
        let link = self.check_identity()?;
        let ledger = Held::capture(&link, "authorized_clients.json")?;
        if let Some(file) = &ledger {
            self.validate_inventory(&file.observed.bytes)?;
        }
        let pending =
            crate::device_migration::pending_rekeys(target, self.jid, &link).map_err(|_| BAD)?;
        let mut preview = crate::generations::Generations::new(self.jid);
        for &(issuer, child) in &pending {
            preview.legacy_issue(issuer, child)?;
        }
        let marker = Marker::read(&root)?;
        if marked(&marker.observed.bytes)? {
            return Err(BAD);
        }
        let after = marker.after(true)?;
        marker.install(&root, after, &|| {
            if !authorized()
                || !self.owns_journal(&root)
                || self.check_identity()?.identity() != link.identity()
                || !self.before_first_upgrade(&root, witness)?
                || pending
                    != crate::device_migration::pending_rekeys(target, self.jid, &link)
                        .map_err(|_| BAD)?
            {
                return Err(BAD);
            }
            auth.check().map_err(|_| BAD)?;
            Held::verify(&ledger, &link, "authorized_clients.json")
        })
    }

    /// Caller holds installation, target and startup exclusion throughout.
    pub(super) fn startup_marker(
        &self,
        root: &Arc<JournalRoot>,
        witness: &JournalRoot,
        first_upgrade: bool,
        authorized: &dyn Fn() -> bool,
    ) -> Result<Marker> {
        let valid = || {
            if !authorized() || !self.owns_journal(root) {
                return Err(BAD);
            }
            self.check_identity()?;
            Ok(())
        };
        valid()?;
        let first = self.before_first_upgrade(root, witness)?;
        if first && !first_upgrade {
            return Err(BAD);
        }
        let marker = Marker::read(root)?;
        let after = marker.after(first)?;
        marker.install(root, after, &|| {
            valid()?;
            if self.before_first_upgrade(root, witness)? != first {
                return Err(BAD);
            }
            Ok(())
        })
    }
}
