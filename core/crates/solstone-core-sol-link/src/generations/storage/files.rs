// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Cross-platform single-file binding for one journal's SPL/2 identity record.
//! State lives at `<journal>/link/spl2.json` under exclusive lock
//! `<journal>/link/spl2.json.lock` so encrypted journal backups and restores
//! carry authentic point-in-time state on both Unix and Windows.

use super::{
    BAD, Id, Result,
    publication::{HomeClock, LockedRecords, Publication},
};
use crate::committed::load_committed_identity_bound;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use nix::unistd::fsync;
#[cfg(unix)]
use nix::unistd::geteuid;
#[cfg(windows)]
use solstone_core_journal_io::WindowsFlatDirectory as Directory;
use solstone_core_journal_io::{self as io, BoundParentLock, JournalRoot, LockOptions};
#[cfg(unix)]
use solstone_core_journal_io::{BoundAtomicOutcome, FlatDirectory as Directory};
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fmt,
    path::Path,
    sync::{Arc, Mutex, OnceLock},
};
#[cfg(unix)]
use std::{
    fs::File,
    os::unix::{
        fs::{MetadataExt, PermissionsExt},
        io::AsFd,
    },
};

const STATE: &str = "spl2.json";
const STATE_LOCK: &str = "spl2.json.lock";
const MAX_STATE_BYTES: usize = 16 * 1024 * 1024;

type Watermark = Arc<super::publication::Watermark>;
type Clocks = BTreeMap<Id, (Arc<Mutex<HomeClock>>, Watermark)>;
static CLOCKS: OnceLock<Mutex<Clocks>> = OnceLock::new();

/// Calls use the journal root and the jid derived from its committed CA.
pub struct HomeFiles {
    #[cfg(all(unix, feature = "test-hooks"))]
    pub(in crate::generations::storage) migration_pause: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    #[cfg(any(test, feature = "test-hooks"))]
    pub(crate) fail_write: std::sync::atomic::AtomicBool,
    root: JournalRoot,
    #[cfg(unix)]
    fixed_modes: bool,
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

/// The bound `link` folder, with what its drive does with file modes.
#[cfg(unix)]
struct Link {
    dir: Directory,
    fixed_modes: bool,
}

#[cfg(windows)]
type Link = Directory;

#[cfg(unix)]
impl std::ops::Deref for Link {
    type Target = Directory;

    fn deref(&self) -> &Directory {
        &self.dir
    }
}

#[cfg(unix)]
impl AsFd for Link {
    fn as_fd(&self) -> std::os::fd::BorrowedFd<'_> {
        self.dir.as_fd()
    }
}

/// Whether the drive takes a mode change and does not store it, as FAT, exFAT
/// and some network drives do. Nothing there can be made private: the journal
/// and its authority key are already as readable as the drive makes them, so
/// the mode of a file beside them says nothing. A drive that stores modes,
/// refuses the change or cannot be asked is held to the private modes.
#[cfg(unix)]
fn ignores_modes(link: &Directory) -> bool {
    let Ok(since) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) else {
        return false;
    };
    // Named as a temporary file so backups and copies of the journal omit it.
    let name = format!(".tmp_mode_{}_{}.tmp", std::process::id(), since.as_nanos());
    let name = OsStr::new(&name);
    let Ok(file) = link.create_file(name, 0o600) else {
        return false;
    };
    let change = file.set_permissions(std::fs::Permissions::from_mode(0o600));
    let shown = file.metadata().map(|meta| meta.mode());
    #[cfg(test)]
    let shown = if FIXED_MODES.get() { Ok(0o755) } else { shown };
    drop(file);
    let _ = nix::unistd::unlinkat(link, name, nix::unistd::UnlinkatFlags::NoRemoveDir);
    accepted_but_not_stored(change, shown)
}

#[cfg(unix)]
fn accepted_but_not_stored(change: std::io::Result<()>, shown: std::io::Result<u32>) -> bool {
    change.is_ok() && shown.is_ok_and(|mode| mode & 0o7777 != 0o600)
}

#[cfg(all(test, unix))]
thread_local! {
    /// Stands in for the mode such a drive shows after the change. The modes on
    /// disk are still the test's.
    pub(crate) static FIXED_MODES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(unix)]
fn check_directory(dir: &impl AsFd, label: &'static str, fixed_modes: bool) -> Result<()> {
    let file = File::from(dir.as_fd().try_clone_to_owned().map_err(|_| {
        log::warn!("spl2: refused {label} directory: could not inspect descriptor");
        BAD
    })?);
    let meta = file.metadata().map_err(|_| {
        log::warn!("spl2: refused {label} directory: could not read metadata");
        BAD
    })?;
    if !meta.is_dir() {
        log::warn!("spl2: refused {label} directory: not a directory");
        return Err(BAD);
    }
    let euid = geteuid().as_raw();
    if meta.uid() != euid {
        log::warn!(
            "spl2: refused {label} directory: owner mismatch (uid={} expected={euid})",
            meta.uid()
        );
        return Err(BAD);
    }
    if !fixed_modes && meta.mode() & 0o022 != 0 {
        log::warn!(
            "spl2: refused {label} directory: group or world writable (mode={:04o})",
            meta.mode() & 0o7777
        );
        return Err(BAD);
    }
    Ok(())
}

// Earlier versions made `link` under the owner's umask, which can leave it
// writable by a group. Take that away before `check_directory` refuses it.
// The caller has checked that this account owns the folder.
#[cfg(unix)]
fn close_link(link: &Directory) -> Result<()> {
    let file = File::from(link.as_fd().try_clone_to_owned().map_err(|_| BAD)?);
    let mode = file.metadata().map_err(|_| BAD)?.mode();
    if mode & 0o022 != 0 {
        file.set_permissions(std::fs::Permissions::from_mode(mode & 0o7777 & !0o022))
            .map_err(|_| BAD)?;
    }
    Ok(())
}

fn flat_directory_error_reason(err: &io::FlatDirectoryError) -> String {
    match err {
        io::FlatDirectoryError::InvalidRelativePath { reason, .. } => {
            format!("invalid relative path ({reason})")
        }
        io::FlatDirectoryError::InvalidName { reason, .. } => {
            format!("invalid name ({reason})")
        }
        io::FlatDirectoryError::NotDirectory { .. } => "not a directory".to_owned(),
        io::FlatDirectoryError::SymlinkRefused { .. } => "symlink refused".to_owned(),
        io::FlatDirectoryError::NotRegular { .. } => "not a regular file".to_owned(),
        io::FlatDirectoryError::SizeLimitExceeded { size, limit, .. } => {
            format!("size limit exceeded (size={size} limit={limit})")
        }
        io::FlatDirectoryError::IdentityChanged { .. } => "file identity changed".to_owned(),
        io::FlatDirectoryError::EnumerationChanged { .. } => {
            "directory enumeration changed".to_owned()
        }
        io::FlatDirectoryError::Io {
            operation, source, ..
        } => format!("io error during {operation} ({:?})", source.kind()),
    }
}

#[cfg(unix)]
fn open_link(root: &JournalRoot, fixed_modes: bool) -> Result<Link> {
    check_directory(root, "journal root", fixed_modes)?;
    let dir = Directory::open(root, Path::new("link")).map_err(|err| {
        log::warn!(
            "spl2: refused link directory: {}",
            flat_directory_error_reason(&err)
        );
        BAD
    })?;
    check_directory(&dir, "link", fixed_modes)?;
    Ok(Link { dir, fixed_modes })
}

#[cfg(windows)]
fn open_link(root: &JournalRoot) -> Result<Link> {
    let maybe =
        io::open_windows_flat_directory_bound(root, OsStr::new("link"), root.canonical_path())
            .map_err(|err| {
                log::warn!(
                    "spl2: refused link directory: {}",
                    flat_directory_error_reason(&err)
                );
                BAD
            })?;
    maybe.ok_or_else(|| {
        log::warn!("spl2: refused link directory: missing");
        BAD
    })
}

#[cfg(unix)]
fn check_file(dir: &Link, name: &str) -> Result<Option<File>> {
    let Some(entry) = dir.observe(OsStr::new(name)).map_err(|err| {
        log::warn!(
            "spl2: refused {name}: {}",
            flat_directory_error_reason(&err)
        );
        BAD
    })?
    else {
        return Ok(None);
    };
    if entry.kind == io::JournalEntryKind::Symlink {
        log::warn!("spl2: refused {name}: symlink refused");
        return Err(BAD);
    }
    if entry.kind != io::JournalEntryKind::RegularFile {
        log::warn!("spl2: refused {name}: not a regular file");
        return Err(BAD);
    }
    let file = dir.open_regular_file(&entry).map_err(|err| {
        log::warn!(
            "spl2: refused {name}: {}",
            flat_directory_error_reason(&err)
        );
        BAD
    })?;
    let metadata = file.metadata().map_err(|err| {
        log::warn!("spl2: refused {name}: metadata failed ({:?})", err.kind());
        BAD
    })?;
    if !metadata.is_file() {
        log::warn!("spl2: refused {name}: not a regular file");
        return Err(BAD);
    }
    let euid = geteuid().as_raw();
    if metadata.uid() != euid {
        log::warn!(
            "spl2: refused {name}: owner mismatch (uid={} expected={euid})",
            metadata.uid()
        );
        return Err(BAD);
    }
    if metadata.nlink() != 1 {
        log::warn!(
            "spl2: refused {name}: hardlinked (nlink={})",
            metadata.nlink()
        );
        return Err(BAD);
    }
    if !dir.fixed_modes && metadata.mode() & 0o7777 != 0o600 {
        log::warn!(
            "spl2: refused {name}: mode={:04o} expected=0600",
            metadata.mode() & 0o7777
        );
        return Err(BAD);
    }
    dir.verify_regular_file(&file, &entry).map_err(|err| {
        log::warn!(
            "spl2: refused {name}: {}",
            flat_directory_error_reason(&err)
        );
        BAD
    })?;
    Ok(Some(file))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn sync(dir: &impl AsFd) -> Result<()> {
    fsync(dir).map_err(|_| BAD)
}

#[cfg(unix)]
struct Held {
    file: File,
    observed: io::FileObservation,
}

#[cfg(unix)]
impl Held {
    fn capture(dir: &Link, name: &str) -> Result<Option<Self>> {
        let Some(file) = check_file(dir, name)? else {
            return Ok(None);
        };
        let observed = io::read_observed_file_bounded(dir, OsStr::new(name), MAX_STATE_BYTES)
            .map_err(|err| {
                log::warn!(
                    "spl2: refused {name}: {}",
                    flat_directory_error_reason(&err)
                );
                BAD
            })?
            .ok_or_else(|| {
                log::warn!("spl2: refused {name}: vanished during read");
                BAD
            })?;
        dir.verify_regular_file(&file, &observed.entry)
            .map_err(|err| {
                log::warn!(
                    "spl2: refused {name}: {}",
                    flat_directory_error_reason(&err)
                );
                BAD
            })?;
        Ok(Some(Self { file, observed }))
    }

    fn verify(held: &Option<Self>, dir: &Link, name: &str) -> Result<()> {
        match (held, Self::capture(dir, name)?) {
            (None, None) => Ok(()),
            (Some(saved), Some(current)) if saved.observed == current.observed => dir
                .verify_regular_file(&saved.file, &current.observed.entry)
                .map_err(|_| BAD),
            _ => Err(BAD),
        }
    }
}

// Store only identity and digest on Windows so no open read handle is kept
// across `atomic_replace_detailed_bound_checked` (preventing sharing conflicts).
#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Held {
    identity: io::WindowsFileIdentity,
    digest: [u8; 32],
}

#[cfg(windows)]
impl Held {
    fn capture(dir: &Link, name: &str) -> Result<Option<(Self, Vec<u8>)>> {
        let Some(read) = io::windows_sync_dir::read_single_link_file_bounded(
            dir,
            OsStr::new(name),
            MAX_STATE_BYTES,
        )
        .map_err(|err| {
            log::warn!(
                "spl2: refused {name}: {}",
                flat_directory_error_reason(&err)
            );
            BAD
        })?
        else {
            return Ok(None);
        };
        let bytes = read.bytes().to_vec();
        let held = Self {
            identity: read.identity(),
            digest: spl_core::ca::sha256(&bytes),
        };
        Ok(Some((held, bytes)))
    }

    fn verify(held: &Option<Self>, dir: &Link, name: &str) -> Result<()> {
        let current = Self::capture(dir, name)?.map(|(h, _)| h);
        if current == *held { Ok(()) } else { Err(BAD) }
    }
}

impl HomeFiles {
    #[cfg(all(unix, feature = "test-hooks"))]
    #[doc(hidden)]
    pub fn pause_after_migration_read(&self, pause: impl FnOnce() + Send + 'static) {
        *self.migration_pause.lock().unwrap() = Some(Box::new(pause));
    }

    #[cfg(feature = "test-hooks")]
    #[doc(hidden)]
    pub fn fail_next_write(&self) {
        self.fail_write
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

    /// Open a bound handle to `<journal>/link/spl2.json`.
    pub fn open(journal: &Path, jid: Id) -> Result<Self> {
        #[cfg(unix)]
        let (root, fixed_modes) = {
            let root = JournalRoot::open_no_follow(journal).map_err(|_| BAD)?;
            if !journal.is_absolute() || root.canonical_path() != journal {
                return Err(BAD);
            }
            root.revalidate_canonical_binding().map_err(|_| BAD)?;
            let link = Directory::open(&root, Path::new("link")).map_err(|err| {
                log::warn!(
                    "spl2: refused link directory: {}",
                    flat_directory_error_reason(&err)
                );
                BAD
            })?;
            // Both folders must be ours before anything is written in them.
            check_directory(&root, "journal root", true)?;
            check_directory(&link, "link", true)?;
            let fixed_modes = ignores_modes(&link);
            check_directory(&root, "journal root", fixed_modes)?;
            if !fixed_modes {
                close_link(&link)?;
            }
            (root, fixed_modes)
        };
        #[cfg(windows)]
        let root = {
            let root = JournalRoot::open(journal).map_err(|_| BAD)?;
            root.revalidate_canonical_binding().map_err(|_| BAD)?;
            root
        };
        let name = jid.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let (clock, watermark) = Self::clocks(jid)?;
        let home = Self {
            #[cfg(all(unix, feature = "test-hooks"))]
            migration_pause: Default::default(),
            #[cfg(any(test, feature = "test-hooks"))]
            fail_write: Default::default(),
            root,
            #[cfg(unix)]
            fixed_modes,
            jid,
            name,
            watermark,
            clock,
        };
        home.check_identity()?;
        Ok(home)
    }

    fn open_link(&self) -> Result<Link> {
        #[cfg(unix)]
        return open_link(&self.root, self.fixed_modes);
        #[cfg(windows)]
        open_link(&self.root)
    }

    fn check_identity(&self) -> Result<Link> {
        self.root.revalidate_canonical_binding().map_err(|_| BAD)?;
        let link = self.open_link()?;
        let identity = load_committed_identity_bound(&self.root).map_err(|_| BAD)?;
        if identity.instance_id().replace('-', "") != self.name
            || self.open_link()?.identity() != link.identity()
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
        self.watermark.advance(now);
        let mut guard = self
            .clock
            .try_lock()
            .map_err(|_| spl_core::proof::Refusal::Unavailable)?;
        if !guard.matches_root(self.root.identity()) {
            return Err(spl_core::proof::Refusal::Unavailable);
        }
        guard.screen(self.jid, view, now, auth)
    }

    /// Acquire the exclusive per-journal lock on `link/spl2.json.lock`.
    pub fn with_lock<T>(&self, run: impl FnOnce(&mut LockedFile<'_>) -> T) -> Result<T> {
        if io::read_only_locks_enabled() {
            return Err(BAD);
        }
        let link = self.check_identity()?;
        let guard = io::hold_exclusive_parent_lock_bound_checked(
            &link,
            OsStr::new(STATE),
            &self.root.canonical_path().join("link"),
            LockOptions {
                mode: Some(0o600),
                ..Default::default()
            },
            &|| {
                self.check_identity()
                    .and_then(|cur| (cur.identity() == link.identity()).then_some(()).ok_or(BAD))
                    .map_err(|_| String::new())
            },
        )
        .map_err(|_| BAD)?;
        let mut clock = self.clock.try_lock().map_err(|_| BAD)?;
        let mut records = LockedFile {
            home: self,
            guard,
            link,
            read: None,
            clock: &mut clock,
        };
        records.authority_paths()?;
        Ok(run(&mut records))
    }
}

pub struct LockedFile<'a> {
    home: &'a HomeFiles,
    guard: BoundParentLock,
    link: Link,
    read: Option<Option<Held>>,
    clock: &'a mut HomeClock,
}

impl fmt::Debug for LockedFile<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LockedFile([redacted])")
    }
}

impl LockedFile<'_> {
    fn authority_paths(&self) -> Result<()> {
        let link = self.home.check_identity()?;
        if link.identity() != self.link.identity() {
            return Err(BAD);
        }
        self.guard
            .revalidate_bound(&self.link, OsStr::new(STATE_LOCK))
            .map_err(|_| BAD)
    }

    fn authority(&self) -> Result<()> {
        self.authority_paths()?;
        if let Some(held) = &self.read {
            Held::verify(held, &self.link, STATE)?;
        }
        Ok(())
    }

    #[cfg(unix)]
    fn write_bytes(&mut self, bytes: &[u8]) -> Publication {
        let result =
            io::atomic_replace_bound_checked(&self.link, OsStr::new(STATE), bytes, 0o600, &|| {
                self.authority().map_err(|_| String::new())
            });
        let observation = match result {
            Err(_) => return Publication::Unpublished,
            Ok(BoundAtomicOutcome::Published { observation }) => observation,
            Ok(_) => return Publication::Uncertain,
        };
        let Ok(Some(current)) = Held::capture(&self.link, STATE) else {
            return Publication::Uncertain;
        };
        if current.observed != observation || current.observed.bytes != bytes {
            return Publication::Uncertain;
        }
        self.read = Some(Some(current));
        if self.authority_paths().is_err() {
            return Publication::Uncertain;
        }
        Publication::Durable
    }

    #[cfg(windows)]
    fn write_bytes(&mut self, bytes: &[u8]) -> Publication {
        let result = io::atomic_replace_detailed_bound_checked(
            &self.link,
            &self.guard,
            OsStr::new(STATE),
            bytes,
            0o600,
            &|| self.authority().map_err(|_| String::new()),
        );
        match result {
            Err(_) => return Publication::Unpublished,
            Ok(io::DetailedAtomicOutcome::Published) => {}
            Ok(_) => return Publication::Uncertain,
        }
        let Ok(Some((current, stored))) = Held::capture(&self.link, STATE) else {
            return Publication::Uncertain;
        };
        if stored != bytes {
            return Publication::Uncertain;
        }
        self.read = Some(Some(current));
        if self.authority_paths().is_err() {
            return Publication::Uncertain;
        }
        Publication::Durable
    }
}

impl LockedRecords for LockedFile<'_> {
    fn jid(&self) -> Id {
        self.home.jid
    }

    fn view_root(&self) -> Option<io::ObjectIdentity> {
        Some(self.home.root.identity())
    }

    fn clock(&mut self) -> &mut HomeClock {
        self.clock
    }

    fn read(&mut self) -> Result<Option<Vec<u8>>> {
        self.authority_paths()?;
        #[cfg(unix)]
        {
            let captured = Held::capture(&self.link, STATE)?;
            let bytes = captured.as_ref().map(|h| h.observed.bytes.clone());
            self.read = Some(captured);
            self.authority_paths()?;
            Ok(bytes)
        }
        #[cfg(windows)]
        {
            let captured = Held::capture(&self.link, STATE)?;
            let (held, bytes) = match captured {
                Some((h, b)) => (Some(h), Some(b)),
                None => (None, None),
            };
            self.read = Some(held);
            self.authority_paths()?;
            Ok(bytes)
        }
    }

    fn write(&mut self, bytes: &[u8]) -> Publication {
        if bytes.len() > MAX_STATE_BYTES {
            return Publication::Unpublished;
        }
        #[cfg(any(test, feature = "test-hooks"))]
        if self
            .home
            .fail_write
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            return Publication::Unpublished;
        }
        self.write_bytes(bytes)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod desktop {
    use super::*;
    use crate::{
        generations::{
            publication::admission::{Candidate, Committed, PairProjection, Status},
            storage::{
                ledger::{listed, omit_retired, seed_inventory},
                projection,
            },
        },
        ledger::AuthorizationGuard,
    };
    use io::whole_journal_restore::TargetUse;

    const LEDGER: &str = "authorized_clients.json";

    /// Keep target use until the bound authorization lock has been released.
    /// Only read membership for live devices. A tombstone needs no ledger row.
    pub struct AdmissionLedger<'a> {
        files: &'a HomeFiles,
        lock: AuthorizationGuard,
        target: TargetUse,
    }

    impl HomeFiles {
        pub fn owns_journal(&self, root: &JournalRoot) -> bool {
            root.identity() == self.root.identity()
                && self.root.revalidate_canonical_binding().is_ok()
                && root.revalidate_canonical_binding().is_ok()
        }

        pub(crate) fn validate_inventory(&self, bytes: &[u8]) -> Result<()> {
            seed_inventory(self.jid, bytes).map(|_| ())
        }

        pub(crate) fn omit_retired(
            &self,
            bytes: &[u8],
            retired: &std::collections::BTreeSet<[u8; 32]>,
        ) -> Result<Option<Vec<u8>>> {
            omit_retired(self.jid, bytes, retired)
        }

        pub fn admission_ledger(&self, target: TargetUse) -> Result<AdmissionLedger<'_>> {
            let lock = AuthorizationGuard::acquire(&target).map_err(|_| BAD)?;
            let guard = AdmissionLedger {
                files: self,
                lock,
                target,
            };
            guard.current().then_some(guard).ok_or(BAD)
        }
    }

    impl AdmissionLedger<'_> {
        pub(in crate::generations::storage) fn move_context(
            &self,
        ) -> Result<(&HomeFiles, crate::committed::CommittedIdentity)> {
            if !self.current() || io::read_only_locks_enabled() {
                return Err(BAD);
            }
            let identity = load_committed_identity_bound(&self.target.root()).map_err(|_| BAD)?;
            if identity.instance_id().replace('-', "") != self.files.name {
                return Err(BAD);
            }
            Ok((self.files, identity))
        }

        pub fn current(&self) -> bool {
            self.files.owns_journal(&self.target.root()) && self.lock.check().is_ok()
        }

        fn read_ledger(&self, link: &Link) -> Result<(Option<Held>, Option<Vec<u8>>)> {
            #[cfg(unix)]
            {
                let held = Held::capture(link, LEDGER)?;
                let bytes = held.as_ref().map(|h| h.observed.bytes.clone());
                Ok((held, bytes))
            }
            #[cfg(windows)]
            {
                let captured = Held::capture(link, LEDGER)?;
                Ok(match captured {
                    Some((h, b)) => (Some(h), Some(b)),
                    None => (None, None),
                })
            }
        }

        pub fn permits(&self, cid: [u8; 32]) -> Result<bool> {
            self.lists(|jid, data| Ok(seed_inventory(jid, data)?.contains(&cid)))
        }

        /// Only for a certificate the legacy handshake already verified
        /// against this journal's authority. That check, not the id recorded
        /// at pairing, ties the device to this journal, so a row from before
        /// the current id keeps its ordinary connection and nothing more.
        pub fn permits_legacy(&self, cid: [u8; 32]) -> Result<bool> {
            self.lists(|jid, data| Ok(listed(jid, data)?.contains_key(&cid)))
        }

        fn lists(&self, find: impl FnOnce(Id, &[u8]) -> Result<bool>) -> Result<bool> {
            if !self.current() {
                return Err(BAD);
            }
            let link = self.files.check_identity()?;
            let (held, bytes) = self.read_ledger(&link)?;
            let authorized = match &bytes {
                Some(data) => find(self.files.jid, data)?,
                None => false,
            };
            Held::verify(&held, &link, LEDGER)?;
            if !self.current() {
                return Err(BAD);
            }
            Ok(authorized)
        }

        fn successor_row(&self, c: Candidate) -> Result<(Link, Option<Held>, Option<Vec<u8>>)> {
            if !self.current() || io::read_only_locks_enabled() {
                return Err(BAD);
            }
            let link = self.files.check_identity()?;
            let (held, bytes) = self.read_ledger(&link)?;
            let data = bytes.as_deref().ok_or(BAD)?;
            let replace = projection::successor(self.files.jid, data, c)?;
            Held::verify(&held, &link, LEDGER)?;
            Ok((link, held, replace))
        }

        /// Check the complete source row before retiring any generation.
        pub fn check_successor(&self, c: Candidate) -> Result<()> {
            if c.status == Status::Moving
                && !crate::device_migration::can_promote(
                    &self.target,
                    c.predecessor.ok_or(BAD)?.cid,
                )
            {
                return Err(BAD);
            }
            self.successor_row(c).map(|_| ())
        }

        /// Called only under the still-held admission guards after publication.
        pub fn project_successor(&self, committed: &Committed) -> Result<bool> {
            if !committed.bound_to(self.files.root.identity()) {
                return Err(BAD);
            }
            let (link, held, replace) = self.successor_row(committed.candidate)?;
            // Active retry can be the first successful projection of a committed move.
            let changed = replace.is_some();
            self.publish_ledger(link, held, replace)?;
            Ok(changed)
        }

        pub fn pairing(&self, pair: PairProjection<'_>) -> Result<()> {
            let cid = pair.candidate.identity.cid;
            let (files, identity) = self.move_context()?;
            let link = files.check_identity()?;
            let (held, bytes) = self.read_ledger(&link)?;
            let replacement = projection::pair(
                files.jid,
                files.root.identity(),
                identity.instance_id(),
                bytes.as_deref(),
                &pair,
            )?;
            Held::verify(&held, &link, LEDGER)?;
            if pair.committed {
                self.publish_ledger(link, held, replacement)?;
                if !self.permits(cid)? {
                    return Err(BAD);
                }
            }
            Ok(())
        }

        fn publish_ledger(
            &self,
            link: Link,
            #[cfg_attr(windows, allow(unused_mut))] mut held: Option<Held>,
            replace: Option<Vec<u8>>,
        ) -> Result<()> {
            let current = || {
                if !self.current()
                    || io::read_only_locks_enabled()
                    || self.files.check_identity()?.identity() != link.identity()
                {
                    return Err(BAD);
                }
                Ok(())
            };
            if let Some(bytes) = replace {
                if bytes.len() > MAX_STATE_BYTES {
                    return Err(BAD);
                }
                #[cfg(unix)]
                {
                    let result = io::atomic_replace_bound_checked(
                        &link,
                        OsStr::new(LEDGER),
                        &bytes,
                        0o600,
                        &|| {
                            current()
                                .and_then(|()| Held::verify(&held, &link, LEDGER))
                                .map_err(|_| String::new())
                        },
                    )
                    .map_err(|_| BAD)?;
                    let BoundAtomicOutcome::Published { observation } = result else {
                        return Err(BAD);
                    };
                    held = Held::capture(&link, LEDGER)?;
                    if held.as_ref().ok_or(BAD)?.observed != observation
                        || observation.bytes != bytes
                    {
                        return Err(BAD);
                    }
                }
                #[cfg(windows)]
                {
                    let result = io::atomic_replace_detailed_bound_checked(
                        self.lock.link(),
                        self.lock.held(),
                        OsStr::new(LEDGER),
                        &bytes,
                        0o600,
                        &|| {
                            current()
                                .and_then(|()| Held::verify(&held, &link, LEDGER))
                                .map_err(|_| String::new())
                        },
                    )
                    .map_err(|_| BAD)?;
                    if !matches!(result, io::DetailedAtomicOutcome::Published) {
                        return Err(BAD);
                    }
                    let (next, stored) = Held::capture(&link, LEDGER)?.ok_or(BAD)?;
                    if stored != bytes {
                        return Err(BAD);
                    }
                    let _ = next;
                }
            }
            current()?;
            #[cfg(unix)]
            {
                held.as_ref().ok_or(BAD)?.file.sync_all().map_err(|_| BAD)?;
                sync(&link)?;
                Held::verify(&held, &link, LEDGER)?;
            }
            current()
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use desktop::AdmissionLedger;

#[cfg(all(test, feature = "full-tests"))]
mod tests;
