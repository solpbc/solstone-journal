// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Unix binding for one home. The caller owns the trusted per-account
//! root, restore exclusion, and the outer authorization transaction.

use super::{
    BAD, Binding, Id, Result, candidate,
    publication::{HomeClock, LockedRecords, Publication},
};
use crate::committed::load_committed_identity_bound;
use nix::unistd::{fsync, geteuid};
use solstone_core_journal_io::{
    self as io, BoundAtomicOutcome, BoundParentLock, FlatDirectory, JournalRoot,
};
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fmt,
    fs::File,
    os::unix::{fs::MetadataExt, io::AsFd},
    path::Path,
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod admission;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use admission::AdmissionLedger;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod backup;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod marker;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use marker::Marker;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod installation;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod restore;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod startup;

const LOCK: &str = "lock";
const KEYS: &str = "credentials";
const HISTORY: &str = "history";
const PRIVATE: &str = "spl2";

type Watermark = Arc<super::publication::Watermark>;
type Clocks = BTreeMap<Id, (Arc<Mutex<HomeClock>>, Watermark)>;
static CLOCKS: OnceLock<Mutex<Clocks>> = OnceLock::new();

/// Calls use the admitted roots and the jid derived from the committed CA.
/// The account root must persist independently of journal replacement.
pub struct HomeFiles {
    #[cfg(feature = "test-hooks")]
    pub(in crate::generations::storage) migration_pause: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    #[cfg(test)]
    pub(crate) interrupt_protected: Mutex<Option<bool>>,
    #[cfg(any(test, feature = "test-hooks"))]
    pub(crate) fail_history: std::sync::atomic::AtomicBool,
    root: JournalRoot,
    external: JournalRoot,
    jid: Id,
    name: String,
    watermark: Watermark,
    clock: Arc<Mutex<HomeClock>>,
}

impl fmt::Debug for HomeFiles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HomeFiles([redacted])")
    }
}

fn directory(dir: &impl AsFd, private: bool) -> Result<()> {
    let file = File::from(dir.as_fd().try_clone_to_owned().map_err(|_| BAD)?);
    let meta = file.metadata().map_err(|_| BAD)?;
    if !meta.is_dir()
        || meta.uid() != geteuid().as_raw()
        || meta.mode() & 0o022 != 0
        || (private && meta.mode() & 0o7777 != 0o700)
    {
        return Err(BAD);
    }
    Ok(())
}

fn retained(path: &Path, private: bool) -> Result<JournalRoot> {
    let root = JournalRoot::open_no_follow(path).map_err(|_| BAD)?;
    if !path.is_absolute() || root.canonical_path() != path {
        return Err(BAD);
    }
    root.revalidate_canonical_binding().map_err(|_| BAD)?;
    directory(&root, private)?;
    Ok(root)
}

fn check_file(dir: &FlatDirectory, name: &str) -> Result<Option<File>> {
    let Some(entry) = dir.observe(OsStr::new(name)).map_err(|_| BAD)? else {
        return Ok(None);
    };
    let file = dir.open_regular_file(&entry).map_err(|_| BAD)?;
    let metadata = file.metadata().map_err(|_| BAD)?;
    if !metadata.is_file()
        || metadata.uid() != geteuid().as_raw()
        || metadata.nlink() != 1
        || metadata.mode() & 0o7777 != 0o600
    {
        return Err(BAD);
    }
    dir.verify_regular_file(&file, &entry).map_err(|_| BAD)?;
    Ok(Some(file))
}

fn sync(dir: &impl AsFd) -> Result<()> {
    fsync(dir).map_err(|_| BAD)
}

fn child(parent: &FlatDirectory, name: &str, create: bool) -> Result<FlatDirectory> {
    let name = OsStr::new(name);
    let dir = if create && parent.observe(name).map_err(|_| BAD)?.is_none() {
        parent.create_child(name, 0o700).map_err(|_| BAD)?
    } else {
        parent.descend_normal(Path::new(name)).map_err(|_| BAD)?
    };
    directory(&dir, true)?;
    if create {
        sync(parent)?;
    }
    Ok(dir)
}

impl HomeFiles {
    #[cfg(feature = "test-hooks")]
    #[doc(hidden)]
    pub fn pause_after_migration_read(&self, pause: impl FnOnce() + Send + 'static) {
        *self.migration_pause.lock().unwrap() = Some(Box::new(pause));
    }

    #[cfg(feature = "test-hooks")]
    #[doc(hidden)]
    pub fn fail_next_history_write(&self) {
        self.fail_history
            .store(true, std::sync::atomic::Ordering::Release);
    }

    fn clocks(jid: Id) -> Result<(Arc<Mutex<HomeClock>>, Watermark)> {
        Ok(CLOCKS
            .get_or_init(Mutex::default)
            .lock()
            .map_err(|_| BAD)?
            .entry(jid)
            .or_insert_with(|| {
                let state = HomeClock::default();
                let watermark = state.watermark();
                (Arc::new(Mutex::new(state)), watermark)
            })
            .clone())
    }

    pub fn open(journal: &Path, account: &Path, jid: Id) -> Result<Self> {
        let root = retained(journal, false)?;
        let external = retained(account, true)?;
        if journal.starts_with(account)
            || account.starts_with(journal)
            || root.identity() == external.identity()
        {
            return Err(BAD);
        }
        let name = jid.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let (clock, watermark) = Self::clocks(jid)?;
        let home = Self {
            #[cfg(test)]
            interrupt_protected: Default::default(),
            #[cfg(feature = "test-hooks")]
            migration_pause: Default::default(),
            #[cfg(any(test, feature = "test-hooks"))]
            fail_history: Default::default(),
            root,
            external,
            jid,
            name,
            clock,
            watermark,
        };
        home.check_identity()?;
        Ok(home)
    }

    fn roots(&self) -> Result<FlatDirectory> {
        self.root.revalidate_canonical_binding().map_err(|_| BAD)?;
        self.external
            .revalidate_canonical_binding()
            .map_err(|_| BAD)?;
        directory(&self.root, false)?;
        directory(&self.external, true)?;
        let link = FlatDirectory::open(&self.root, Path::new("link")).map_err(|_| BAD)?;
        directory(&link, false)?;
        Ok(link)
    }

    fn check_identity(&self) -> Result<FlatDirectory> {
        let link = self.roots()?;
        let identity = load_committed_identity_bound(&self.root).map_err(|_| BAD)?;
        if identity.instance_id().replace('-', "") != self.name
            || self.roots()?.identity() != link.identity()
        {
            return Err(BAD);
        }
        Ok(link)
    }

    /// Pure device-tag screen. Verify again from disk before every verdict.
    pub fn screen(
        &self,
        view: &super::publication::ProofView,
        now: u64,
        auth: &spl_core::proof::Auth,
    ) -> std::result::Result<(), spl_core::proof::Refusal> {
        // Observe even a rejected request while a durable operation is busy.
        self.watermark.advance(now);
        let mut guard = self
            .clock
            .try_lock()
            .map_err(|_| spl_core::proof::Refusal::Unavailable)?;
        let clock = &mut guard;
        if !clock.matches_roots(self.view_roots()) {
            return Err(spl_core::proof::Refusal::Unavailable);
        }
        clock.screen(self.jid, view, now, auth)
    }

    fn view_roots(&self) -> [io::ObjectIdentity; 2] {
        [self.root.identity(), self.external.identity()]
    }

    /// Explicit bootstrap authority is supplied only after installation
    /// checks rule out a restore. A normal open never creates either store.
    pub fn with_lock<T>(
        &self,
        bootstrap: bool,
        run: impl FnOnce(&mut UnixRecords<'_>) -> T,
    ) -> Result<T> {
        self.locked(bootstrap, io::DEFAULT_LOCK_TIMEOUT, run)
    }

    fn locked<T>(
        &self,
        bootstrap: bool,
        timeout: Duration,
        run: impl FnOnce(&mut UnixRecords<'_>) -> T,
    ) -> Result<T> {
        if io::read_only_locks_enabled() {
            return Err(BAD);
        }
        self.check_identity()?;
        let base = FlatDirectory::from_root(&self.external).map_err(|_| BAD)?;
        let lineage = child(&base, &self.name, bootstrap)?;
        let name = OsStr::new(LOCK);
        let before = match check_file(&lineage, LOCK)? {
            Some(file) => file,
            None if bootstrap => {
                let file = lineage.create_file(name, 0o600).map_err(|_| BAD)?;
                file.sync_all().map_err(|_| BAD)?;
                sync(&lineage)?;
                file
            }
            None => return Err(BAD),
        };
        let guard = acquire(&lineage, &before, timeout)?;
        let mut clock = self.clock.try_lock().map_err(|_| BAD)?;
        let link = self.check_identity()?;
        let protected = child(&link, PRIVATE, bootstrap)?;
        let mut records = UnixRecords {
            home: self,
            link,
            binding: Binding::New,
            history_read: None,
            protected_read: None,
            clock: &mut clock,
            guard,
            lineage,
            protected,
        };
        records.validate_paths()?;
        Ok(run(&mut records))
    }
}

fn acquire(lineage: &FlatDirectory, before: &File, timeout: Duration) -> Result<BoundParentLock> {
    let name = OsStr::new(LOCK);
    let guard =
        io::open_existing_parent_lock_bound(lineage, name, timeout, io::DEFAULT_LOCK_POLL_INTERVAL)
            .map_err(|_| BAD)?
            .ok_or(BAD)?;
    let current = lineage.observe(name).map_err(|_| BAD)?.ok_or(BAD)?;
    lineage
        .verify_regular_file(before, &current)
        .map_err(|_| BAD)?;
    check_file(lineage, LOCK)?.ok_or(BAD)?;
    guard.revalidate_bound(lineage, name).map_err(|_| BAD)?;
    Ok(guard)
}

// Retain both observations for the whole transaction. A read followed by
// a sync of an unrelated replacement must never release the original state.
struct Held {
    file: File,
    observed: io::FileObservation,
}

impl Held {
    fn capture(dir: &FlatDirectory, name: &str) -> Result<Option<Self>> {
        let Some(file) = check_file(dir, name)? else {
            return Ok(None);
        };
        let observed = io::read_observed_file(dir, OsStr::new(name))
            .map_err(|_| BAD)?
            .ok_or(BAD)?;
        dir.verify_regular_file(&file, &observed.entry)
            .map_err(|_| BAD)?;
        Ok(Some(Self { file, observed }))
    }

    fn verify(held: &Option<Self>, dir: &FlatDirectory, name: &str) -> Result<()> {
        match (held, Self::capture(dir, name)?) {
            (None, None) => Ok(()),
            (Some(saved), Some(current)) if saved.observed == current.observed => dir
                .verify_regular_file(&saved.file, &current.observed.entry)
                .map_err(|_| BAD),
            _ => Err(BAD),
        }
    }
}

pub struct UnixRecords<'a> {
    home: &'a HomeFiles,
    guard: BoundParentLock,
    link: FlatDirectory,
    binding: Binding,
    history_read: Option<Held>,
    protected_read: Option<Held>,
    clock: &'a mut HomeClock,
    lineage: FlatDirectory,
    protected: FlatDirectory,
}

impl fmt::Debug for UnixRecords<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UnixRecords([redacted])")
    }
}

impl UnixRecords<'_> {
    fn validate_paths(&self) -> Result<()> {
        let link = self.home.roots()?;
        let external = FlatDirectory::from_root(&self.home.external).map_err(|_| BAD)?;
        let h = child(&external, &self.home.name, false)?;
        let k = child(&link, PRIVATE, false)?;
        if link.identity() != self.link.identity()
            || h.identity() != self.lineage.identity()
            || k.identity() != self.protected.identity()
            || h.identity() == k.identity()
        {
            return Err(BAD);
        }
        check_file(&h, LOCK)?.ok_or(BAD)?;
        self.guard
            .revalidate_bound(&h, OsStr::new(LOCK))
            .map_err(|_| BAD)?;
        Ok(())
    }

    fn validate(&self) -> Result<()> {
        if !matches!(self.binding, Binding::Both) {
            return Err(BAD);
        }
        self.validate_paths()?;
        Held::verify(&self.history_read, &self.lineage, HISTORY)?;
        Held::verify(&self.protected_read, &self.protected, KEYS)
    }

    fn authority(&self) -> Result<()> {
        if self.home.check_identity()?.identity() != self.link.identity() {
            return Err(BAD);
        }
        self.validate()
    }

    fn sweep(&self, dir: &FlatDirectory) -> Result<()> {
        let entries = io::list_flat_directory(dir, 1024)
            .map_err(|_| BAD)?
            .ok_or(BAD)?;
        for entry in entries {
            let Some(name) = entry.name.to_str() else {
                continue;
            };
            // Only the exact process-id/sequence names staged by atomic_replace_bound.
            if !candidate(name) {
                continue;
            }
            self.authority()?;
            check_file(dir, name)?.ok_or(BAD)?;
            dir.remove_observed_entry(&entry).map_err(|_| BAD)?;
            sync(dir)?;
        }
        Ok(())
    }

    fn write(&mut self, history: bool, bytes: &[u8]) -> Publication {
        let (dir, name) = if history {
            (&self.lineage, HISTORY)
        } else {
            (&self.protected, KEYS)
        };
        let result = io::atomic_replace_bound_checked(dir, OsStr::new(name), bytes, 0o600, &|| {
            self.authority().map_err(|_| String::new())
        });
        let observation = match result {
            Err(_) => return Publication::Unpublished,
            Ok(BoundAtomicOutcome::Published { observation }) => observation,
            Ok(_) => return Publication::Uncertain,
        };
        let Ok(Some(current)) = Held::capture(dir, name) else {
            return Publication::Uncertain;
        };
        if current.observed != observation || current.observed.bytes != bytes {
            return Publication::Uncertain;
        }
        if history {
            self.history_read = Some(current);
        } else {
            self.protected_read = Some(current);
        }
        if self.authority().is_err() {
            return Publication::Uncertain;
        }
        Publication::Durable
    }
}

impl LockedRecords for UnixRecords<'_> {
    fn jid(&self) -> Id {
        self.home.jid
    }
    fn view_roots(&self) -> Option<[io::ObjectIdentity; 2]> {
        Some(self.home.view_roots())
    }
    fn clock(&mut self) -> &mut HomeClock {
        self.clock
    }
    fn history(&mut self) -> Result<Option<Vec<u8>>> {
        self.validate_paths()?;
        if matches!(self.binding, Binding::New) {
            self.history_read = Held::capture(&self.lineage, HISTORY)?;
            self.binding = Binding::History;
        }
        Held::verify(&self.history_read, &self.lineage, HISTORY)?;
        Ok(self.history_read.as_ref().map(|h| h.observed.bytes.clone()))
    }
    fn protected(&mut self) -> Result<Option<Vec<u8>>> {
        self.validate_paths()?;
        match self.binding {
            Binding::New => return Err(BAD),
            Binding::History => {
                self.protected_read = Held::capture(&self.protected, KEYS)?;
                self.binding = Binding::Both;
            }
            Binding::Both => {}
        }
        self.validate()?;
        self.sweep(&self.lineage)?;
        self.sweep(&self.protected)?;
        self.authority()?;
        Ok(self
            .protected_read
            .as_ref()
            .map(|h| h.observed.bytes.clone()))
    }
    fn write_history(&mut self, bytes: &[u8]) -> Publication {
        #[cfg(any(test, feature = "test-hooks"))]
        if self
            .home
            .fail_history
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            return Publication::Unpublished;
        }
        self.write(true, bytes)
    }
    fn write_protected(&mut self, bytes: &[u8]) -> Publication {
        #[cfg(test)]
        if let Some(survive) = self.home.interrupt_protected.lock().unwrap().take() {
            if survive {
                assert!(matches!(self.write(false, bytes), Publication::Durable));
            }
            return Publication::Uncertain;
        }
        self.write(false, bytes)
    }
    fn barrier(&mut self) -> Result<()> {
        self.validate()?;
        for (dir, held) in [
            (&self.protected, &self.protected_read),
            (&self.lineage, &self.history_read),
        ] {
            held.as_ref().ok_or(BAD)?.file.sync_all().map_err(|_| BAD)?;
            sync(dir)?;
        }
        self.authority()
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests;
