// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(unix)]
use io::FlatDirectory as Directory;
#[cfg(windows)]
use io::WindowsFlatDirectory as Directory;
use solstone_core_journal_io::{self as io, whole_journal_restore::TargetUse};
use std::{ffi::OsStr, sync::Arc};

pub(crate) fn open_link(root: &io::JournalRoot) -> Result<Directory, ()> {
    #[cfg(unix)]
    {
        Directory::open(root, std::path::Path::new("link")).map_err(|_| ())
    }
    #[cfg(windows)]
    {
        io::open_windows_flat_directory_bound(root, OsStr::new("link"), root.canonical_path())
            .map_err(|_| ())?
            .ok_or(())
    }
}

pub(crate) struct AuthorizationGuard {
    root: Arc<io::JournalRoot>,
    link: Directory,
    held: io::BoundParentLock,
}

impl AuthorizationGuard {
    pub(crate) fn acquire(target: &TargetUse) -> Result<Self, ()> {
        Self::acquire_checked(target, &|| true)
    }

    pub(crate) fn acquire_checked(
        target: &TargetUse,
        authorized: &dyn Fn() -> bool,
    ) -> Result<Self, ()> {
        if !authorized() || io::read_only_locks_enabled() {
            return Err(());
        }
        let root = target.root();
        let link = open_link(&root)?;
        #[cfg(windows)]
        if !link.is_local_ntfs() {
            return Err(());
        }
        let held = io::hold_exclusive_parent_lock_bound_checked(
            &link,
            OsStr::new("authorized_clients.json"),
            &root.canonical_path().join("link"),
            io::LockOptions {
                mode: Some(0o600),
                ..Default::default()
            },
            &|| {
                authorized().then_some(()).ok_or_else(String::new)?;
                same(&root, &link).map_err(|_| String::new())
            },
        )
        .map_err(|_| ())?;
        let guard = Self { root, link, held };
        authorized().then_some(()).ok_or(())?;
        guard.check()?;
        Ok(guard)
    }

    #[cfg(windows)]
    pub(crate) fn held(&self) -> &io::BoundParentLock {
        &self.held
    }

    #[cfg(unix)]
    pub(crate) fn restore(hold: &io::whole_journal_restore::TargetRestoreHold) -> Result<Self, ()> {
        if io::read_only_locks_enabled() {
            return Err(());
        }
        let root = hold.drained_root().map_err(|_| ())?;
        let link = open_link(&root)?;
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

    pub(crate) fn link(&self) -> &Directory {
        &self.link
    }

    pub(crate) fn entries(&self, bytes: &[u8]) -> Result<Vec<super::ClientEntry>, ()> {
        let path = self
            .root
            .canonical_path()
            .join("link/authorized_clients.json");
        Ok(super::parse_authorized(&path, bytes)
            .map_err(|_| ())?
            .ok_or(())?
            .entries)
    }

    /// Keep the exact existing rows, including fields introduced by a
    /// newer app. Only the newly issued entry needs the legacy encoder.
    pub(crate) fn append_device(
        &self,
        bytes: &[u8],
        mut entry: super::ClientEntry,
    ) -> Result<Vec<u8>, ()> {
        let path = self
            .root
            .canonical_path()
            .join("link/authorized_clients.json");
        let clients = super::parse_authorized(&path, bytes)
            .map_err(|_| ())?
            .ok_or(())?;
        if clients.get(&entry.fingerprint).is_some() {
            return Err(());
        }
        entry.kind = super::CERT_KIND.to_owned();
        entry.label_ordinal =
            super::allocate_label_ordinal(&clients, entry.base_label(), &entry.fingerprint);
        let mut rows: Vec<&serde_json::value::RawValue> =
            serde_json::from_slice(bytes).map_err(|_| ())?;
        let added =
            serde_json::value::to_raw_value(&super::client_to_json(&entry)).map_err(|_| ())?;
        rows.push(&added);
        serde_json::to_vec_pretty(&rows).map_err(|_| ())
    }

    // Revocation has already fenced this set. Retry each metadata
    // cleanup even when an earlier attempt removed the ledger rows.
    pub(crate) fn retire_metadata(
        &self,
        cids: &[String],
        authorized: &dyn Fn() -> bool,
    ) -> Result<(), ()> {
        self.check()?;
        let root = self.root.canonical_path();
        let devices = root.join("link/devices.json");
        #[cfg(windows)]
        io::windows_sync_dir::read_single_link_file(&self.link, OsStr::new("devices.json"))
            .map_err(|_| ())?;
        #[cfg(unix)]
        if let Some(entry) = self
            .link
            .observe(OsStr::new("devices.json"))
            .map_err(|_| ())?
        {
            self.link.open_regular_file(&entry).map_err(|_| ())?;
        }
        let mut complete = true;
        for cid in cids {
            authorized().then_some(()).ok_or(())?;
            crate::live_presence::evict_live_device(root, cid);
            complete &= super::remove_device(&devices, cid).is_ok();
            authorized().then_some(()).ok_or(())?;
            complete &= crate::source_declarations::retire_locked(root, cid).is_ok();
            authorized().then_some(()).ok_or(())?;
            complete &=
                crate::client_description_store::remove_description_strict(root, cid).is_ok();
        }
        self.check()?;
        complete.then_some(()).ok_or(())
    }

    pub(crate) fn check(&self) -> Result<(), ()> {
        same(&self.root, &self.link)?;
        #[cfg(windows)]
        if !io::preflight_ntfs_ledger(&self.link, &self.held) {
            return Err(());
        }
        self.held
            .revalidate_bound(&self.link, OsStr::new("authorized_clients.json.lock"))
            .map_err(|_| ())
    }
}

fn same(root: &io::JournalRoot, link: &Directory) -> Result<(), ()> {
    root.revalidate_canonical_binding().map_err(|_| ())?;
    let current = open_link(root)?;
    (current.identity() == link.identity())
        .then_some(())
        .ok_or(())
}
