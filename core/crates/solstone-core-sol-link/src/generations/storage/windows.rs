// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private, per-jid NTFS storage. The caller holds installation and restore
//! exclusion. Only the committed credentials are projected into backup.

use super::{
    BAD, Binding, Id, Result, candidate,
    publication::{HomeClock, LockedRecords, Publication},
};
use crate::committed::load_committed_identity_bound;
use solstone_core_journal_io::{
    self as io, JournalRoot, WindowsFileIdentity, WindowsFlatDirectory,
    windows_custody::{PrivateDirectory, PrivateLock, open_private_directory, open_private_file},
};
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fmt,
    fs::File,
    io::Read,
    path::Path,
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};

mod admission;
mod startup;
pub use admission::AdmissionLedger;

const LOCK: &str = "lock";
const HISTORY: &str = "history";
const KEYS: &str = "credentials";

type Watermark = Arc<super::publication::Watermark>;
type Clocks = BTreeMap<Id, (Arc<Mutex<HomeClock>>, Watermark)>;
static CLOCKS: OnceLock<Mutex<Clocks>> = OnceLock::new();

pub struct HomeFiles {
    root: JournalRoot,
    account: JournalRoot,
    base: WindowsFlatDirectory,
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

fn root(path: &Path) -> Result<JournalRoot> {
    let root = JournalRoot::open(path).map_err(|_| BAD)?;
    if !path.is_absolute() {
        return Err(BAD);
    }
    root.revalidate_canonical_binding().map_err(|_| BAD)?;
    Ok(root)
}

fn disjoint(path: &Path, other: &JournalRoot) -> Result<()> {
    for p in path.ancestors() {
        if root(p)?.identity() == other.identity() {
            return Err(BAD);
        }
    }
    Ok(())
}

fn child(root: &JournalRoot, name: &OsStr) -> Result<WindowsFlatDirectory> {
    io::open_windows_flat_directory_bound(root, name, root.canonical_path())
        .map_err(|_| BAD)?
        .ok_or(BAD)
}

impl HomeFiles {
    pub fn open(journal: &Path, account: &Path, jid: Id) -> Result<Self> {
        let journal_root = root(journal)?;
        let external = root(account)?;
        disjoint(account, &journal_root)?;
        disjoint(journal, &external)?;
        let base = child(
            &root(account.parent().ok_or(BAD)?)?,
            account.file_name().ok_or(BAD)?,
        )?;
        if base.object_identity() != external.identity() {
            return Err(BAD);
        }
        let name = jid.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let (clock, watermark) = CLOCKS
            .get_or_init(Mutex::default)
            .lock()
            .map_err(|_| BAD)?
            .entry(jid)
            .or_insert_with(|| {
                let state = HomeClock::default();
                let watermark = state.watermark();
                (Arc::new(Mutex::new(state)), watermark)
            })
            .clone();
        let home = Self {
            root: journal_root,
            account: external,
            base,
            name,
            jid,
            clock,
            watermark,
        };
        home.check_identity()?;
        Ok(home)
    }

    fn roots(&self) -> Result<WindowsFlatDirectory> {
        self.root.revalidate_canonical_binding().map_err(|_| BAD)?;
        self.account
            .revalidate_canonical_binding()
            .map_err(|_| BAD)?;
        self.base.revalidate_bound().map_err(|_| BAD)?;
        child(&self.root, OsStr::new("link"))
    }

    fn check_identity(&self) -> Result<WindowsFlatDirectory> {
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
        [self.root.identity(), self.account.identity()]
    }

    pub fn with_lock<T>(
        &self,
        bootstrap: bool,
        run: impl FnOnce(&mut WindowsRecords<'_>) -> T,
    ) -> Result<T> {
        self.locked(bootstrap, io::DEFAULT_LOCK_TIMEOUT, run)
    }

    fn locked<T>(
        &self,
        bootstrap: bool,
        timeout: Duration,
        run: impl FnOnce(&mut WindowsRecords<'_>) -> T,
    ) -> Result<T> {
        if io::read_only_locks_enabled() {
            return Err(BAD);
        }
        let link = self.check_identity()?;
        let dir = open_private_directory(&self.base, OsStr::new(&self.name), bootstrap)
            .map_err(|_| BAD)?;
        if self.check_identity()?.identity() != link.identity() {
            return Err(BAD);
        }
        let guard =
            PrivateLock::acquire(&dir, OsStr::new(LOCK), bootstrap, timeout).map_err(|_| BAD)?;
        let mut clock = self.clock.try_lock().map_err(|_| BAD)?;
        let mut records = WindowsRecords {
            home: self,
            clock: &mut clock,
            link,
            dir,
            guard,
            phase: Binding::New,
            keys: None,
            history: None,
        };
        records.binding()?;
        Ok(run(&mut records))
    }
}

struct Held {
    file: File,
    id: WindowsFileIdentity,
    bytes: Vec<u8>,
}

impl Held {
    fn capture(dir: &PrivateDirectory, name: &str) -> Result<Option<Self>> {
        let Some(mut file) = open_private_file(dir, OsStr::new(name)).map_err(|_| BAD)? else {
            return Ok(None);
        };
        let id = io::windows_file_identity(&file).map_err(|_| BAD)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(|_| BAD)?;
        let current = open_private_file(dir, OsStr::new(name))
            .map_err(|_| BAD)?
            .ok_or(BAD)?;
        if io::windows_file_identity(&current).map_err(|_| BAD)? != id {
            return Err(BAD);
        }
        Ok(Some(Self { file, id, bytes }))
    }

    fn verify(saved: &Option<Self>, dir: &PrivateDirectory, name: &str) -> Result<()> {
        match (saved, Self::capture(dir, name)?) {
            (None, None) => Ok(()),
            (Some(a), Some(b))
                if a.id == b.id
                    && a.bytes == b.bytes
                    && io::windows_file_identity(&a.file).map_err(|_| BAD)? == a.id =>
            {
                Ok(())
            }
            _ => Err(BAD),
        }
    }
}

pub struct WindowsRecords<'a> {
    home: &'a HomeFiles,
    clock: &'a mut HomeClock,
    link: WindowsFlatDirectory,
    dir: PrivateDirectory,
    guard: PrivateLock,
    phase: Binding,
    history: Option<Held>,
    keys: Option<Held>,
}

impl fmt::Debug for WindowsRecords<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WindowsRecords([redacted])")
    }
}

impl WindowsRecords<'_> {
    fn binding(&self) -> Result<()> {
        if self.home.check_identity()?.identity() != self.link.identity() {
            return Err(BAD);
        }
        self.guard
            .verify(&self.dir, OsStr::new(LOCK))
            .map_err(|_| BAD)
    }
    fn observed(&self, history: bool) -> Result<()> {
        if !matches!(self.phase, Binding::Both) {
            return Err(BAD);
        }
        if history {
            Held::verify(&self.history, &self.dir, HISTORY)
        } else {
            Held::verify(&self.keys, &self.dir, KEYS)
        }
    }
    fn validate(&self) -> Result<()> {
        self.binding()?;
        self.observed(true)?;
        self.observed(false)
    }

    fn sweep(&self) -> Result<()> {
        let entries =
            io::windows_sync_dir::list_matching_with_identities(&self.dir, 1024, |name| {
                name.to_str().is_some_and(candidate)
            })
            .map_err(|_| BAD)?
            .ok_or(BAD)?;
        for io::windows_sync_dir::IdentifiedEntry {
            entry,
            identity: id,
        } in entries
        {
            self.validate()?;
            io::remove_ntfs_stage(&self.dir, &entry.name, id, &|| {
                self.validate().map_err(|_| String::new())
            })
            .map_err(|_| BAD)?;
        }
        Ok(())
    }

    fn write(&mut self, history: bool, bytes: &[u8]) -> Publication {
        let name = if history { HISTORY } else { KEYS };
        let result = io::replace_ntfs_observed(
            &self.dir,
            OsStr::new(name),
            bytes,
            &|| {
                self.binding()
                    .and_then(|()| self.observed(!history))
                    .map_err(|_| String::new())
            },
            &|| self.observed(history).map_err(|_| String::new()),
        );
        let expected = match result {
            Ok(id) => id,
            Err(io::NtfsPublicationError::Unpublished) => return Publication::Unpublished,
            Err(io::NtfsPublicationError::Uncertain) => return Publication::Uncertain,
        };
        let Ok(Some(current)) = Held::capture(&self.dir, name) else {
            return Publication::Uncertain;
        };
        if current.bytes != bytes || current.id != expected {
            return Publication::Uncertain;
        }
        if history {
            self.history = Some(current);
        } else {
            self.keys = Some(current);
        }
        if self.validate().is_err() {
            return Publication::Uncertain;
        }
        Publication::Durable
    }
}

impl LockedRecords for WindowsRecords<'_> {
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
        self.binding()?;
        if matches!(self.phase, Binding::New) {
            self.history = Held::capture(&self.dir, HISTORY)?;
            self.phase = Binding::History;
        }
        Held::verify(&self.history, &self.dir, HISTORY)?;
        Ok(self.history.as_ref().map(|h| h.bytes.clone()))
    }
    fn protected(&mut self) -> Result<Option<Vec<u8>>> {
        self.binding()?;
        match self.phase {
            Binding::New => return Err(BAD),
            Binding::History => {
                self.keys = Held::capture(&self.dir, KEYS)?;
                self.phase = Binding::Both;
            }
            Binding::Both => {}
        }
        self.validate()?;
        self.sweep()?;
        self.validate()?;
        Ok(self.keys.as_ref().map(|h| h.bytes.clone()))
    }
    fn write_history(&mut self, bytes: &[u8]) -> Publication {
        self.write(true, bytes)
    }
    fn write_protected(&mut self, bytes: &[u8]) -> Publication {
        self.write(false, bytes)
    }
    fn barrier(&mut self) -> Result<()> {
        self.validate()?;
        for (name, held) in [(KEYS, &self.keys), (HISTORY, &self.history)] {
            let held = held.as_ref().ok_or(BAD)?;
            io::confirm_ntfs_record(&self.dir, OsStr::new(name), held.id, &held.bytes, &|| {
                self.validate().map_err(|_| String::new())
            })
            .map_err(|_| BAD)?;
        }
        self.validate()
    }
}

#[cfg(all(test, feature = "full-tests", feature = "test-hooks"))]
mod tests;
