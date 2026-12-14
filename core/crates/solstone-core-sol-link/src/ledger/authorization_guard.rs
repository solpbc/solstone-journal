// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_journal_io::{self as io, whole_journal_restore::TargetUse};
use std::{ffi::OsStr, path::Path, sync::Arc};

pub(crate) struct AuthorizationGuard {
    root: Arc<io::JournalRoot>,
    link: io::FlatDirectory,
    held: io::BoundParentLock,
}

impl AuthorizationGuard {
    pub(crate) fn acquire(target: &TargetUse) -> Result<Self, ()> {
        if io::read_only_locks_enabled() {
            return Err(());
        }
        let root = target.root();
        let link = io::FlatDirectory::open(&root, Path::new("link")).map_err(|_| ())?;
        let held = io::hold_exclusive_parent_lock_bound_checked(
            &link,
            OsStr::new("authorized_clients.json"),
            &root.canonical_path().join("link"),
            io::LockOptions {
                mode: Some(0o600),
                ..Default::default()
            },
            &|| same(&root, &link).map_err(|_| String::new()),
        )
        .map_err(|_| ())?;
        let guard = Self { root, link, held };
        guard.check()?;
        Ok(guard)
    }

    pub(crate) fn restore(hold: &io::whole_journal_restore::TargetRestoreHold) -> Result<Self, ()> {
        if io::read_only_locks_enabled() {
            return Err(());
        }
        let root = hold.drained_root().map_err(|_| ())?;
        let link = io::FlatDirectory::open(&root, Path::new("link")).map_err(|_| ())?;
        let held = io::open_existing_parent_lock_bound(
            &link,
            OsStr::new("authorized_clients.json.lock"),
            std::time::Duration::ZERO,
            io::DEFAULT_LOCK_POLL_INTERVAL,
        )
        .map_err(|_| ())?
        .ok_or(())?;
        let guard = Self { root, link, held };
        guard.check()?;
        Ok(guard)
    }

    pub(crate) fn check(&self) -> Result<(), ()> {
        same(&self.root, &self.link)?;
        self.held
            .revalidate_bound(&self.link, OsStr::new("authorized_clients.json.lock"))
            .map_err(|_| ())
    }
}

fn same(root: &io::JournalRoot, link: &io::FlatDirectory) -> Result<(), ()> {
    root.revalidate_canonical_binding().map_err(|_| ())?;
    let current = io::FlatDirectory::open(root, Path::new("link")).map_err(|_| ())?;
    (current.identity() == link.identity())
        .then_some(())
        .ok_or(())
}
