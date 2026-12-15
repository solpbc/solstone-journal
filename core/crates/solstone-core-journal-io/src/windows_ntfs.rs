// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Explicit per-file publication barrier on positively identified local NTFS.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read};
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, OwnedHandle};

use windows_sys::Wdk::Storage::FileSystem::{
    FileFsDeviceInformation, NtQueryVolumeInformationFile,
};
use windows_sys::Wdk::System::SystemServices::{FILE_FS_DEVICE_INFORMATION, FILE_REMOTE_DEVICE};
use windows_sys::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, GENERIC_READ, GENERIC_WRITE, STATUS_SUCCESS,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_DEVICE_DISK, FILE_READ_ATTRIBUTES, SYNCHRONIZE,
};
use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;

use super::{
    DetailedAtomicOutcome, checkpoint, flush_handle, open_existing_relative, publish_relative,
};
use crate::journal_root::reports_ntfs;
use crate::name_admission::check_portable_component;
use crate::windows_custody::{PrivateDirectory, private_file, private_parent};
use crate::windows_identity::WindowsFileIdentity;
use crate::windows_sync_dir::{WindowsFlatDirectory, validate_windows_regular_handle};

/// Only a definite failure before the rename permits continuing with the old state.
#[derive(Debug, Eq, PartialEq)]
pub enum NtfsPublicationError {
    Unpublished,
    Uncertain,
}

#[derive(Clone, Copy)]
struct Volume {
    ntfs: bool,
    result: i32,
    completion: i32,
    length: usize,
    device: FILE_FS_DEVICE_INFORMATION,
}

impl Volume {
    fn query(parent: &WindowsFlatDirectory, handle: &OwnedHandle) -> Self {
        #[cfg(all(test, feature = "full-tests"))]
        if let Some(volume) = TEST_VOLUME.get() {
            return volume;
        }
        let mut device = FILE_FS_DEVICE_INFORMATION::default();
        let mut status = IO_STATUS_BLOCK::default();
        status.Anonymous.Status = -1;
        // SAFETY: the flat-directory and relative file constructors use synchronous
        // handles. Both initialized buffers live for the duration of the call.
        #[allow(unsafe_code)]
        let (result, completion) = unsafe {
            let result = NtQueryVolumeInformationFile(
                handle.as_raw_handle(),
                &mut status,
                (&mut device as *mut FILE_FS_DEVICE_INFORMATION).cast(),
                size_of::<FILE_FS_DEVICE_INFORMATION>() as u32,
                FileFsDeviceInformation,
            );
            (result, status.Anonymous.Status)
        };
        Self {
            ntfs: reports_ntfs(parent.diagnostic_path(), handle),
            result,
            completion,
            length: status.Information,
            device,
        }
    }

    fn proven(&self) -> bool {
        self.ntfs
            && self.result == STATUS_SUCCESS
            && self.completion == STATUS_SUCCESS
            && self.length == size_of::<FILE_FS_DEVICE_INFORMATION>()
            && self.device.DeviceType == FILE_DEVICE_DISK
            && self.device.Characteristics & FILE_REMOTE_DEVICE == 0
    }
}

pub(crate) fn local_ntfs(parent: &WindowsFlatDirectory) -> bool {
    Volume::query(parent, parent.handle()).proven()
}

enum Parent<'a> {
    Private(&'a PrivateDirectory),
    Observed(&'a WindowsFlatDirectory),
    Ledger(&'a WindowsFlatDirectory, &'a crate::BoundParentLock),
    Operation(
        &'a WindowsFlatDirectory,
        &'a WindowsFlatDirectory,
        &'a crate::BoundParentLock,
    ),
}

impl std::ops::Deref for Parent<'_> {
    type Target = WindowsFlatDirectory;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Private(dir) => dir,
            Self::Observed(dir) | Self::Ledger(dir, _) | Self::Operation(dir, ..) => dir,
        }
    }
}

struct Record<'a> {
    parent: Parent<'a>,
    name: &'a OsStr,
    authority: &'a dyn Fn() -> Result<(), String>,
}

impl Record<'_> {
    fn authorize(&self) -> Option<()> {
        check_portable_component(self.name.to_str()?).ok()?;
        (self.authority)().ok()?;
        match self.parent {
            Parent::Private(parent) => private_parent(parent).then_some(())?,
            Parent::Observed(parent) => {
                if !parent.is_local_ntfs() || !super::current_parent(parent) {
                    return None;
                }
            }
            Parent::Operation(parent, link, lock) => {
                if !preflight_ntfs_ledger(link, lock) {
                    return None;
                }
                let base = link
                    .open_child_bound(OsStr::new("device-migrations"))
                    .ok()??;
                let current = base.open_child_bound(OsStr::new("operations")).ok()??;
                parent.revalidate_bound().ok()?;
                if current.identity() != parent.identity()
                    || !local_ntfs(parent)
                    || !super::current_parent(parent)
                {
                    return None;
                }
            }
            Parent::Ledger(parent, lock) => {
                parent.revalidate_bound().ok()?;
                if !local_ntfs(parent) || !super::current_parent(parent) {
                    return None;
                }
                lock.revalidate_bound(parent, OsStr::new("authorized_clients.json.lock"))
                    .ok()?;
            }
        }
        Some(())
    }

    fn identify(&self, file: &OwnedHandle) -> Option<WindowsFileIdentity> {
        match self.parent {
            Parent::Private(_) => private_file(file.as_raw_handle()).then_some(())?,
            Parent::Observed(_) | Parent::Ledger(..) | Parent::Operation(..) => {
                (crate::windows_identity::file_link_count(file.as_raw_handle()).ok()? == 1)
                    .then_some(())?;
            }
        }
        validate_windows_regular_handle(file.as_raw_handle(), self.parent.diagnostic_path()).ok()
    }

    fn current(&self) -> Option<Option<WindowsFileIdentity>> {
        match open_existing_relative(
            self.parent.handle(),
            self.name,
            FILE_READ_ATTRIBUTES
                | windows_sys::Win32::Storage::FileSystem::READ_CONTROL
                | SYNCHRONIZE,
        ) {
            Ok(handle) => Some(Some(self.identify(&handle)?)),
            Err(e) if e.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32) => Some(None),
            Err(_) => None,
        }
    }

    fn verify(
        &self,
        handle: &OwnedHandle,
        expected: WindowsFileIdentity,
        contents: &[u8],
    ) -> Option<()> {
        self.authorize()?;
        if self.identify(handle)? != expected || !Volume::query(&self.parent, handle).proven() {
            return None;
        }
        let mut file = File::from(handle.try_clone().ok()?);
        std::io::Seek::rewind(&mut file).ok()?;
        let mut bytes = Vec::new();
        file.take(contents.len() as u64 + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes != contents || self.current()? != Some(expected) {
            return None;
        }
        Some(())
    }

    fn confirm(&self, expected: WindowsFileIdentity, contents: &[u8]) -> Option<()> {
        self.authorize()?;
        checkpoint("ntfs-reopen").ok()?;
        let access = GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE;
        // Force the actual FlushFileBuffers call on the matching file to fail.
        #[cfg(any(test, feature = "test-hooks"))]
        let access = if checkpoint("ntfs-writable").is_err()
            || match self.parent {
                Parent::Ledger(..) => checkpoint("ledger-writable").is_err(),
                Parent::Operation(..) => checkpoint("operation-writable").is_err(),
                Parent::Observed(_) => {
                    checkpoint("observed-writable").is_err()
                        || (self.name == OsStr::new("push-registry.json")
                            && checkpoint("push-writable").is_err())
                }
                Parent::Private(_) => false,
            } {
            access & !GENERIC_WRITE
        } else {
            access
        };
        let file = open_existing_relative(self.parent.handle(), self.name, access).ok()?;
        self.verify(&file, expected, contents)?;
        flush_handle(file.as_raw_handle()).ok()?;
        checkpoint("ntfs-recheck").ok()?;
        self.verify(&file, expected, contents)
    }
}

/// Replace one private record in an existing retained parent. The caller holds
/// exclusion and verifies custody and namespace through the authority callback.
/// The returned full identity comes from the stage that was actually renamed.
pub fn publish_ntfs_record(
    parent: &PrivateDirectory,
    name: &OsStr,
    contents: &[u8],
    authority: &dyn Fn() -> Result<(), String>,
) -> Result<WindowsFileIdentity, NtfsPublicationError> {
    replace_ntfs_observed(parent, name, contents, authority, &|| Ok(()))
}

/// Check the old target through the last rename authorization. The continuing
/// authority check covers the sibling and lock even after the target changes.
pub fn replace_ntfs_observed(
    parent: &PrivateDirectory,
    name: &OsStr,
    contents: &[u8],
    authority: &dyn Fn() -> Result<(), String>,
    old_target: &dyn Fn() -> Result<(), String>,
) -> Result<WindowsFileIdentity, NtfsPublicationError> {
    let record = Record {
        parent: Parent::Private(parent),
        name,
        authority,
    };
    replace(&record, contents, old_target)
}

fn replace(
    record: &Record<'_>,
    contents: &[u8],
    old_target: &dyn Fn() -> Result<(), String>,
) -> Result<WindowsFileIdentity, NtfsPublicationError> {
    use NtfsPublicationError::{Uncertain, Unpublished};
    let parent = &record.parent;
    let name = record.name;
    record.authorize().ok_or(Unpublished)?;
    let before = record.current().ok_or(Unpublished)?;
    let mut origin = None;
    let outcome = publish_relative(
        &parent.diagnostic_path().join(name),
        parent.diagnostic_path(),
        parent.handle(),
        parent.handle(),
        parent.identity(),
        name,
        contents,
        0o600,
        &|| {
            record.authorize().ok_or_else(String::new)?;
            old_target()?;
            (record.current() == Some(before))
                .then_some(())
                .ok_or_else(String::new)
        },
        Some(&mut origin),
    )
    .map_err(|_| Unpublished)?;
    let (_held, expected) = origin.ok_or(Uncertain)?;
    if !matches!(outcome, DetailedAtomicOutcome::Published) {
        return Err(Uncertain);
    }
    record.confirm(expected, contents).ok_or(Uncertain)?;
    Ok(expected)
}

/// Reconfirm a retained, single-link observation without creating or replacing a file.
pub fn confirm_ntfs_observation(
    parent: &WindowsFlatDirectory,
    read: &crate::windows_sync_dir::RetainedRead,
    authority: &dyn Fn() -> Result<(), String>,
) -> Result<(), NtfsPublicationError> {
    let record = Record {
        parent: Parent::Observed(parent),
        name: &read.observation().entry.name,
        authority,
    };
    checkpoint_public(record, Some(read), None)
}

/// Prove the ledger can use the NTFS barrier before retiring a predecessor.
pub fn preflight_ntfs_ledger(parent: &WindowsFlatDirectory, lock: &crate::BoundParentLock) -> bool {
    Record {
        parent: Parent::Ledger(parent, lock),
        name: OsStr::new("authorized_clients.json"),
        authority: &|| Ok(()),
    }
    .authorize()
    .is_some()
}

/// Publish or reconfirm only the public certificate ledger. Its parent
/// predates private device storage. New files still use a private stage.
pub fn checkpoint_ntfs_ledger(
    parent: &WindowsFlatDirectory,
    lock: &crate::BoundParentLock,
    previous: Option<&crate::windows_sync_dir::RetainedRead>,
    replacement: Option<&[u8]>,
    authority: &dyn Fn() -> Result<(), String>,
) -> Result<(), NtfsPublicationError> {
    let name = OsStr::new("authorized_clients.json");
    let record = Record {
        parent: Parent::Ledger(parent, lock),
        name,
        authority,
    };
    checkpoint_public(record, previous, replacement)
}

/// The caller holds the home ledger lock while publishing a checked rekey.
pub fn checkpoint_ntfs_operation(
    link: &WindowsFlatDirectory,
    lock: &crate::BoundParentLock,
    operations: &WindowsFlatDirectory,
    name: &OsStr,
    previous: Option<&crate::windows_sync_dir::RetainedRead>,
    replacement: Option<&[u8]>,
    authority: &dyn Fn() -> Result<(), String>,
) -> Result<(), NtfsPublicationError> {
    let id = name
        .to_str()
        .and_then(|s| s.strip_suffix(".json"))
        .ok_or(NtfsPublicationError::Unpublished)?;
    if id.len() != 36
        || !id.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(NtfsPublicationError::Unpublished);
    }
    let record = Record {
        parent: Parent::Operation(operations, link, lock),
        name,
        authority,
    };
    checkpoint_public(record, previous, replacement)
}

fn checkpoint_public(
    record: Record<'_>,
    previous: Option<&crate::windows_sync_dir::RetainedRead>,
    replacement: Option<&[u8]>,
) -> Result<(), NtfsPublicationError> {
    use NtfsPublicationError::{Uncertain, Unpublished};
    let parent = &*record.parent;
    let old_target = || match previous {
        Some(read) => {
            let file = read.verify_and_hold(parent).map_err(|_| String::new())?;
            let id = crate::windows_identity::file_identity(file.as_raw_handle())
                .map_err(|_| String::new())?;
            (record.current() == Some(Some(id)))
                .then_some(())
                .ok_or_else(String::new)
        }
        None => (record.current() == Some(None))
            .then_some(())
            .ok_or_else(String::new),
    };
    if let Some(bytes) = replacement {
        replace(&record, bytes, &old_target)?;
    } else {
        let read = previous.ok_or(Unpublished)?;
        record.authorize().ok_or(Unpublished)?;
        let guard = read.verify_and_hold(parent).map_err(|_| Unpublished)?;
        let id = crate::windows_identity::file_identity(guard.as_raw_handle())
            .map_err(|_| Unpublished)?;
        drop(guard);
        record.confirm(id, read.bytes()).ok_or(Uncertain)?;
    }
    Ok(())
}

/// Re-establish the same barrier on recovery while holding the same custody
/// and exclusion. The caller supplies the identity and bytes just observed.
pub fn confirm_ntfs_record(
    parent: &PrivateDirectory,
    name: &OsStr,
    expected: WindowsFileIdentity,
    contents: &[u8],
    authority: &dyn Fn() -> Result<(), String>,
) -> Result<(), NtfsPublicationError> {
    Record {
        parent: Parent::Private(parent),
        name,
        authority,
    }
    .confirm(expected, contents)
    .ok_or(NtfsPublicationError::Uncertain)
}

/// Under lock remove only a staging file observed in this private directory.
/// A lost unlink may leave an empty file. Every sweep renews its empty flush.
pub fn remove_ntfs_stage(
    parent: &PrivateDirectory,
    name: &OsStr,
    id: WindowsFileIdentity,
    authority: &dyn Fn() -> Result<(), String>,
) -> Result<(), NtfsPublicationError> {
    use windows_sys::Wdk::Storage::FileSystem::{
        FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
    };
    use windows_sys::Win32::Storage::FileSystem::DELETE;
    let refuse = NtfsPublicationError::Uncertain;
    let Some((pid, sequence)) = name
        .to_str()
        .and_then(|s| s.strip_prefix(".tmp_"))
        .and_then(|s| s.strip_suffix(".tmp"))
        .and_then(|s| s.split_once('_'))
    else {
        return Err(refuse);
    };
    if !pid.parse::<u32>().is_ok_and(|n| n.to_string() == pid)
        || !sequence
            .parse::<u64>()
            .is_ok_and(|n| n.to_string() == sequence)
    {
        return Err(refuse);
    }
    let record = Record {
        parent: Parent::Private(parent),
        name,
        authority,
    };
    record.authorize().ok_or(NtfsPublicationError::Uncertain)?;
    let handle = crate::windows_ntcreate::nt_create_relative_share_read(
        parent.handle().as_raw_handle(),
        name,
        GENERIC_READ | GENERIC_WRITE | DELETE | SYNCHRONIZE,
        FILE_OPEN,
        FILE_NON_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT | FILE_OPEN_REPARSE_POINT,
    )
    .map_err(|_| NtfsPublicationError::Uncertain)?;
    if record.identify(&handle) != Some(id) {
        return Err(refuse);
    }
    record.authorize().ok_or(NtfsPublicationError::Uncertain)?;
    empty_and_remove(parent.handle(), name, handle).map_err(|_| NtfsPublicationError::Uncertain)?;
    record.authorize().ok_or(NtfsPublicationError::Uncertain)?;
    if record.current() != Some(None) {
        return Err(refuse);
    }
    Ok(())
}

pub(super) fn empty_and_remove(
    parent: &OwnedHandle,
    name: &OsStr,
    handle: OwnedHandle,
) -> io::Result<()> {
    use crate::windows_identity::{file_identity, file_link_count};
    // The private writer and sweep both exclude other writers and deletion.
    let read = open_existing_relative(parent, name, GENERIC_READ | SYNCHRONIZE)?;
    super::validate_regular_handle(handle.as_raw_handle())?;
    if file_identity(read.as_raw_handle())? != file_identity(handle.as_raw_handle())?
        || file_link_count(handle.as_raw_handle())? != 1
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let file = File::from(handle);
    file.set_len(0)?;
    let raw = file.as_raw_handle();
    #[cfg(any(test, feature = "test-hooks"))]
    let raw = if checkpoint("ntfs-empty-writable").is_err() {
        read.as_raw_handle()
    } else {
        raw
    };
    flush_handle(raw)?;
    if file.metadata()?.len() != 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    drop(read);
    super::cleanup_stage_handle(file)
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static TEST_VOLUME: std::cell::Cell<Option<Volume>> = const {std::cell::Cell::new(None)};
    static FAILED: std::cell::Cell<Option<WindowsFileIdentity>> = const {std::cell::Cell::new(None)};
    static FLUSHES: std::cell::RefCell<Vec<WindowsFileIdentity>> = const {std::cell::RefCell::new(Vec::new())};
}

#[cfg(all(test, feature = "full-tests"))]
pub(super) fn record_flush(handle: std::os::windows::io::RawHandle, success: bool) {
    if let Ok(id) = crate::windows_identity::file_identity(handle) {
        if success {
            FLUSHES.with_borrow_mut(|log| log.push(id));
        } else {
            FAILED.set(Some(id));
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::super::{
        run_with_windows_detailed_atomic_barrier as barrier,
        run_with_windows_detailed_atomic_faults as faults,
        tests::{LOCK_NAME, assert_directory_contains_only, bound_parent_fixture},
    };
    use super::NtfsPublicationError::{Uncertain, Unpublished};
    use super::*;
    use crate::windows_file_identity;
    use std::fs;
    use std::path::Path;

    fn private_fixture() -> (
        crate::test_support::TempDir,
        PrivateDirectory,
        crate::windows_custody::PrivateLock,
        std::path::PathBuf,
    ) {
        let (tmp, root, _outer, path) = bound_parent_fixture();
        let dir = crate::windows_custody::open_private_directory(&root, OsStr::new("owner"), true)
            .unwrap();
        let lock = crate::windows_custody::PrivateLock::acquire(
            &dir,
            OsStr::new(LOCK_NAME),
            true,
            std::time::Duration::from_secs(1),
        )
        .unwrap();
        (tmp, dir, lock, path.join("owner"))
    }

    fn name() -> &'static OsStr {
        OsStr::new("ledger")
    }
    fn id(path: &Path) -> WindowsFileIdentity {
        windows_file_identity(&File::open(path).unwrap()).unwrap()
    }
    fn publish(
        parent: &PrivateDirectory,
        bytes: &[u8],
    ) -> Result<WindowsFileIdentity, NtfsPublicationError> {
        publish_ntfs_record(parent, name(), bytes, &|| Ok(()))
    }
    fn confirm(
        parent: &PrivateDirectory,
        expected: WindowsFileIdentity,
        bytes: &[u8],
    ) -> Result<(), NtfsPublicationError> {
        confirm_ntfs_record(parent, name(), expected, bytes, &|| Ok(()))
    }

    fn ledger_lock(parent: &WindowsFlatDirectory) -> crate::BoundParentLock {
        crate::locking::acquire_existing_parent_lock_bound(
            parent,
            OsStr::new("authorized_clients.json.lock"),
            std::time::Duration::from_secs(1),
            std::time::Duration::from_millis(10),
        )
        .unwrap()
    }

    #[test]
    fn ledger_requires_same_lock_target_authority_and_single_link() {
        use crate::windows_sync_dir::read_single_link_file;
        let (_temp, parent, wrong, dir) = bound_parent_fixture();
        let lock = ledger_lock(&parent);
        let ledger = OsStr::new("authorized_clients.json");
        let path = dir.join(ledger);
        let read = |name| read_single_link_file(&parent, name).unwrap().unwrap();
        let publish = |old| checkpoint_ntfs_ledger(&parent, &lock, old, Some(b"new"), &|| Ok(()));
        assert_eq!(
            checkpoint_ntfs_ledger(&parent, &wrong, None, Some(b"new"), &|| Ok(())),
            Err(Unpublished)
        );
        assert!(!path.exists());
        fs::write(&path, b"old").unwrap();
        fs::write(dir.join("other"), b"old").unwrap();
        let old = read(ledger);
        let other = read(OsStr::new("other"));
        assert_eq!(publish(None), Err(Unpublished));
        assert_eq!(publish(Some(&other)), Err(Unpublished));
        assert_eq!(
            checkpoint_ntfs_ledger(&parent, &lock, Some(&other), None, &|| Ok(())),
            Err(Uncertain)
        );
        let calls = std::cell::Cell::new(0);
        assert_eq!(
            checkpoint_ntfs_ledger(&parent, &lock, Some(&old), Some(b"new"), &|| {
                calls.set(calls.get() + 1);
                (calls.get() == 1).then_some(()).ok_or_else(String::new)
            }),
            Err(Unpublished)
        );
        assert!(calls.get() > 1);
        let alias = dir.join("alias");
        fs::hard_link(&path, &alias).unwrap();
        assert_eq!(publish(Some(&old)), Err(Unpublished));
        fs::remove_file(alias).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"old");
        let previous = read(ledger);
        publish(Some(&previous)).unwrap();
        assert_eq!(publish(Some(&previous)), Err(Unpublished));
        assert_eq!(fs::read(&path).unwrap(), b"new");
    }

    #[test]
    fn ledger_refuses_unproven_volume() {
        let (_temp, parent, _outer, dir) = bound_parent_fixture();
        let lock = ledger_lock(&parent);
        let volume = Volume::query(&parent, parent.handle());
        assert!(volume.proven());
        TEST_VOLUME.set(Some(Volume {
            ntfs: false,
            ..volume
        }));
        assert!(!preflight_ntfs_ledger(&parent, &lock));
        let result = checkpoint_ntfs_ledger(&parent, &lock, None, Some(b"new"), &|| Ok(()));
        TEST_VOLUME.set(None);
        assert_eq!(result, Err(Unpublished));
        assert!(!dir.join("authorized_clients.json").exists());
        if let Some(root) = std::env::var_os("SOLSTONE_JOURNAL_WIN_REFS_ROOT") {
            let temp = tempfile::tempdir_in(root).unwrap();
            let home = crate::JournalRoot::open(temp.path()).unwrap();
            let link = crate::windows_sync_dir::create_or_open_windows_flat_directory_bound(
                &home,
                OsStr::new("link"),
                home.canonical_path(),
            )
            .unwrap();
            let lock = ledger_lock(&link);
            assert!(!local_ntfs(&link));
            assert_eq!(
                checkpoint_ntfs_ledger(&link, &lock, None, Some(b"new"), &|| Ok(())),
                Err(Unpublished)
            );
            assert!(!temp.path().join("link/authorized_clients.json").exists());
        }
    }

    #[test]
    fn ntfs_create_replace_and_recover_flush_the_renamed_identity() {
        let (_tmp, parent, _lock, dir) = private_fixture();
        for bytes in [b"first", b"later"] {
            let (result, steps, moves) = faults([], || publish(&parent, bytes));
            let expected = result.unwrap();
            assert_eq!(id(&dir.join(name())), expected);
            assert_eq!(moves, 1);
            assert!(steps.ends_with(&[
                "authorized-rename",
                "post-publication-observation",
                "post-publication-reread",
                "ntfs-reopen",
                "ntfs-writable",
                "ntfs-recheck"
            ]));
            assert_eq!(FLUSHES.take(), [expected, expected]);
            confirm(&parent, expected, bytes).unwrap();
            assert_eq!(FLUSHES.take(), [expected]);
            assert_eq!(confirm(&parent, expected, b"wrong"), Err(Uncertain));
            assert!(FLUSHES.take().is_empty());
        }
    }

    #[test]
    fn ntfs_last_old_target_veto_prevents_replacement() {
        use super::super::run_with_windows_detailed_atomic_faults_and_barrier;
        use std::cell::Cell;
        use std::rc::Rc;

        let (_tmp, parent, _lock, dir) = private_fixture();
        let old = publish(&parent, b"old").unwrap();
        let path = dir.join(name());
        let allowed = Rc::new(Cell::new(true));
        let veto = allowed.clone();
        let replace = || {
            replace_ntfs_observed(&parent, name(), b"new", &|| Ok(()), &|| {
                (allowed.get() && id(&path) == old)
                    .then_some(())
                    .ok_or_else(String::new)
            })
        };
        let (result, steps, hit) = run_with_windows_detailed_atomic_faults_and_barrier(
            [],
            "rename",
            1,
            move || veto.set(false),
            replace,
        );
        assert!(hit);
        assert_eq!(result, Err(Unpublished));
        assert!(!steps.contains(&"authorized-rename"));
        assert_eq!(id(&path), old);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_directory_contains_only(&dir, &[LOCK_NAME, "ledger"]);

        FLUSHES.take();
        allowed.set(true);
        let (result, _, moves) = faults([], replace);
        let new = result.unwrap();
        assert_eq!(moves, 1);
        assert_ne!(new, old);
        assert_eq!(id(&path), new);
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(FLUSHES.take(), [new, new]);
    }

    #[test]
    fn ntfs_refuses_unproven_device_before_staging_and_during_recovery() {
        let (_tmp, parent, _lock, dir) = private_fixture();
        let good = Volume::query(&parent, parent.handle());
        assert!(good.proven());
        let path = dir.join(name());
        publish(&parent, b"saved").unwrap();
        FLUSHES.take();
        let expected = id(&path);
        for volume in [
            Volume {
                ntfs: false,
                ..good
            },
            Volume {
                result: 259,
                ..good
            },
            Volume {
                completion: -1,
                ..good
            },
            Volume {
                length: good.length - 1,
                ..good
            },
            Volume {
                length: good.length + 1,
                ..good
            },
            Volume {
                device: FILE_FS_DEVICE_INFORMATION {
                    DeviceType: 0,
                    ..good.device
                },
                ..good
            },
            Volume {
                device: FILE_FS_DEVICE_INFORMATION {
                    Characteristics: FILE_REMOTE_DEVICE,
                    ..good.device
                },
                ..good
            },
        ] {
            TEST_VOLUME.set(Some(volume));
            let (result, steps, moves) = faults([], || publish(&parent, b"new"));
            assert_eq!(result, Err(Unpublished));
            assert!(!steps.contains(&"temp-create"));
            assert_eq!(moves, 0);
            assert_eq!(confirm(&parent, expected, b"saved"), Err(Uncertain));
            TEST_VOLUME.set(None);
            assert_eq!(fs::read(&path).unwrap(), b"saved");
            assert!(FLUSHES.take().is_empty());
        }
    }

    #[test]
    fn ntfs_retryable_access_denial_still_requires_a_successful_move_and_flush() {
        let (_tmp, parent, _lock, dir) = private_fixture();
        let (result, steps, moves) =
            faults([("authorized-rename", 1, 5)], || publish(&parent, b"new"));
        let expected = result.unwrap();
        assert_eq!(id(&dir.join(name())), expected);
        assert_eq!(moves, 1);
        assert_eq!(
            steps.iter().filter(|s| **s == "authorized-rename").count(),
            2
        );
        assert_eq!(FLUSHES.take(), [expected, expected]);
    }

    #[test]
    fn ntfs_publication_errors_preserve_the_rename_boundary() {
        for old in [false, true] {
            for (step, moved) in [
                ("fsync-file", false),
                ("authorized-rename", false),
                ("post-publication-observation", true),
                ("ntfs-writable", true),
                ("ntfs-recheck", true),
            ] {
                let (_tmp, parent, _lock, dir) = private_fixture();
                let path = dir.join(name());
                if old {
                    publish(&parent, b"old").unwrap();
                    FLUSHES.take();
                }
                let previous = old.then(|| id(&path));
                let (result, seen, moves) = faults([(step, 1, 112)], || publish(&parent, b"new"));
                assert!(seen.contains(&step));
                assert_eq!(moves, usize::from(moved));
                assert_eq!(result, Err(if moved { Uncertain } else { Unpublished }));
                assert_directory_contains_only(
                    &dir,
                    if old || moved {
                        &[LOCK_NAME, "ledger"]
                    } else {
                        &[LOCK_NAME]
                    },
                );
                let log = FLUSHES.take();
                if moved {
                    let expected = id(&path);
                    assert_eq!(FAILED.take(), (step == "ntfs-writable").then_some(expected));
                    assert_eq!(fs::read(&path).unwrap(), b"new");
                    assert_eq!(
                        log,
                        vec![expected; if step == "ntfs-recheck" { 2 } else { 1 }]
                    );
                    let (result, _, moves) = faults([("ntfs-writable", 1, 5)], || {
                        confirm(&parent, expected, b"new")
                    });
                    assert_eq!(result, Err(Uncertain));
                    assert_eq!(moves, 0);
                    assert_eq!(FAILED.take(), Some(expected));
                    assert!(FLUSHES.take().is_empty());
                    confirm(&parent, expected, b"new").unwrap();
                    assert_eq!(FLUSHES.take(), [expected]);
                } else if old {
                    assert_eq!(Some(id(&path)), previous);
                    assert_eq!(fs::read(&path).unwrap(), b"old");
                } else {
                    assert!(!path.try_exists().unwrap());
                }
            }
        }
    }

    #[test]
    fn ntfs_identical_bytes_on_another_file_are_never_confirmation() {
        for step in ["ntfs-reopen", "ntfs-recheck"] {
            let (_tmp, parent, _lock, dir) = private_fixture();
            let moved = dir.clone();
            let (result, hit) = barrier(
                step,
                1,
                move || {
                    fs::rename(moved.join(name()), moved.join("original")).unwrap();
                    fs::write(moved.join(name()), b"same").unwrap();
                },
                || publish(&parent, b"same"),
            );
            assert!(hit);
            assert_eq!(result, Err(Uncertain));
            let original = id(&dir.join("original"));
            assert_ne!(original, id(&dir.join(name())));
            assert_eq!(confirm(&parent, original, b"same"), Err(Uncertain));
            assert_eq!(fs::read(dir.join(name())).unwrap(), b"same");
            assert_eq!(
                FLUSHES.take(),
                vec![original; if step == "ntfs-reopen" { 1 } else { 2 }]
            );
        }
    }

    #[test]
    fn ntfs_link_count_and_leaf_are_checked_before_mutation() {
        let (_tmp, parent, _lock, dir) = private_fixture();
        let path = dir.join(name());
        publish(&parent, b"old").unwrap();
        FLUSHES.take();
        let expected = id(&path);
        for leaf in ["ledger:stream", "../other", "CON", "ledger."] {
            let leaf = OsStr::new(leaf);
            assert_eq!(
                publish_ntfs_record(&parent, leaf, b"new", &|| Ok(())),
                Err(Unpublished)
            );
            assert_eq!(
                confirm_ntfs_record(&parent, leaf, expected, b"old", &|| Ok(())),
                Err(Uncertain)
            );
        }
        fs::hard_link(&path, dir.join("alias")).unwrap();
        assert_eq!(publish(&parent, b"new"), Err(Unpublished));
        assert_eq!(confirm(&parent, expected, b"old"), Err(Uncertain));
        assert_eq!(id(&path), expected);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert!(FLUSHES.take().is_empty());
    }

    #[test]
    fn ntfs_authority_loss_or_content_change_after_flush_denies_success() {
        use std::cell::Cell;
        use std::rc::Rc;
        for lose_authority in [true, false] {
            let (_tmp, parent, _lock, dir) = private_fixture();
            let live = Rc::new(Cell::new(true));
            let lost = live.clone();
            let path = dir.join(name());
            let (result, hit) = barrier(
                "ntfs-recheck",
                1,
                move || {
                    if lose_authority {
                        lost.set(false);
                    } else {
                        fs::write(path, b"mutated").unwrap();
                    }
                },
                || {
                    publish_ntfs_record(&parent, name(), b"new", &|| {
                        live.get().then_some(()).ok_or_else(String::new)
                    })
                },
            );
            assert!(hit);
            assert_eq!(result, Err(Uncertain));
            let expected = id(&dir.join(name()));
            assert_eq!(FLUSHES.take(), [expected, expected]);
        }
    }

    use crate::windows_custody::{
        PrivateLock, WRITTEN,
        control::{broaden, inspect},
        open_private_directory,
    };
    use std::time::Duration;

    fn stage(dir: &Path) -> std::path::PathBuf {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| crate::is_publication_candidate_name(p.file_name().unwrap()))
            .unwrap()
    }

    fn assert_only_owner(path: &Path, directory: bool) {
        let sid = solstone_core_win_sid::owner_sid().unwrap();
        let sddl = inspect(path);
        assert!(sddl.starts_with(&format!("O:{sid}D:P")));
        assert_eq!(sddl.matches('(').count(), 1);
        let flags = if directory { "OICI" } else { "" };
        assert!(sddl.ends_with(&format!("(A;{flags};FA;;;{sid})")));
    }

    #[test]
    fn ntfs_custody_excludes_inherited_grants_and_checks_each_generated_object() {
        let (_tmp, root, _lock, outer) = bound_parent_fixture();
        broaden(&outer);
        let before = inspect(&outer);
        let sub = OsStr::new("private");
        assert!(open_private_directory(&root, sub, false).is_err());
        assert!(!outer.join(sub).try_exists().unwrap());
        let dir = open_private_directory(&root, sub, true).unwrap();
        let path = outer.join(sub);
        assert_only_owner(&path, true);
        let lock_name = OsStr::new(LOCK_NAME);
        assert!(PrivateLock::acquire(&dir, lock_name, false, Duration::ZERO).is_err());
        assert!(!path.join(lock_name).try_exists().unwrap());
        let lock = PrivateLock::acquire(&dir, lock_name, true, Duration::ZERO).unwrap();
        let initial = id(&path.join(lock_name));
        assert_only_owner(&path.join(lock_name), false);
        let observe = path.clone();
        let (result, hit) = barrier(
            "write",
            1,
            move || assert_only_owner(&stage(&observe), false),
            || publish(&dir, b"first"),
        );
        assert!(hit);
        result.unwrap();
        assert_only_owner(&path.join(name()), false);
        drop(lock);
        let reopened = open_private_directory(&root, sub, false).unwrap();
        let next = PrivateLock::acquire(&reopened, lock_name, false, Duration::ZERO).unwrap();
        next.verify(&reopened, lock_name).unwrap();
        assert_eq!(initial, id(&path.join(lock_name)));
        publish(&reopened, b"replacement").unwrap();
        assert_only_owner(&path.join(name()), false);
        assert_eq!(inspect(&outer), before);
        let held = match fs::rename(&path, outer.join("moved")) {
            Ok(()) => Some(next),
            // Some Windows volumes exclude a directory rename while a child
            // file is locked. Prove exclusion and repeat after releasing it.
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32)) => {
                next.verify(&reopened, lock_name).unwrap();
                drop(next);
                fs::rename(&path, outer.join("moved")).unwrap();
                None
            }
            Err(e) => panic!("{e}"),
        };
        let replacement = open_private_directory(&root, sub, true).unwrap();
        assert_ne!(replacement.identity(), reopened.identity());
        if let Some(next) = held {
            assert!(next.verify(&replacement, lock_name).is_err());
            assert!(next.verify(&reopened, lock_name).is_err());
        }
        assert!(crate::windows_custody::open_private_file(&reopened, name()).is_err());
        assert!(
            PrivateLock::acquire(&reopened, OsStr::new("missing"), true, Duration::ZERO).is_err()
        );
        assert!(!outer.join("moved/missing").try_exists().unwrap());
        assert!(!path.join("missing").try_exists().unwrap());
        assert_eq!(publish(&reopened, b"wrong"), Err(Unpublished));
        assert_eq!(
            fs::read(outer.join("moved").join(name())).unwrap(),
            b"replacement"
        );
        assert!(!path.join(name()).try_exists().unwrap());
        broaden(&path);
        let broad = inspect(&path);
        assert!(open_private_directory(&root, sub, true).is_err());
        assert_eq!(inspect(&path), broad);
    }

    #[test]
    fn ntfs_failed_stage_empty_flush_is_retried_before_unlink() {
        for step in ["fsync-file", "authorized-rename"] {
            let (_tmp, dir, _held, path) = private_fixture();
            let (result, steps, moves) =
                faults([(step, 1, 112), ("ntfs-empty-writable", 1, 5)], || {
                    publish(&dir, b"data")
                });
            assert_eq!(result, Err(Unpublished));
            assert_eq!(moves, 0);
            assert!(!steps.contains(&"cleanup"));
            let orphan = stage(&path);
            let expected = id(&orphan);
            assert_eq!(FAILED.take(), Some(expected));
            assert!(fs::read(&orphan).unwrap().is_empty());
            let sweep =
                || remove_ntfs_stage(&dir, orphan.file_name().unwrap(), expected, &|| Ok(()));
            FLUSHES.take();
            let (result, steps, _) = faults([("ntfs-empty-writable", 1, 5)], sweep);
            assert_eq!(result, Err(Uncertain));
            assert!(!steps.contains(&"cleanup"));
            assert_eq!(FAILED.take(), Some(expected));
            assert_eq!(id(&orphan), expected);
            sweep().unwrap();
            assert_eq!(FLUSHES.take(), [expected]);
            assert_directory_contains_only(&path, &[LOCK_NAME]);
        }
    }

    #[test]
    fn ntfs_custody_rejects_lock_replacement_while_waiting() {
        let (_tmp, dir, held, path) = private_fixture();
        let lock_name = OsStr::new(LOCK_NAME);
        let initial = id(&path.join(lock_name));
        let copy = path.clone();
        let replacement = crate::windows_custody::create(
            dir.handle(),
            OsStr::new("other"),
            GENERIC_READ | GENERIC_WRITE,
            false,
        )
        .unwrap();
        drop(replacement);
        let (result, hit) = barrier(
            "ntfs-lock",
            2,
            move || {
                fs::rename(copy.join(LOCK_NAME), copy.join("first")).unwrap();
                fs::rename(copy.join("other"), copy.join(LOCK_NAME)).unwrap();
            },
            || PrivateLock::acquire(&dir, lock_name, false, Duration::from_secs(1)),
        );
        assert!(hit && result.is_err());
        assert_eq!(id(&path.join("first")), initial);
        assert_ne!(id(&path.join(lock_name)), initial);
        assert_only_owner(&path.join(lock_name), false);
        assert!(held.verify(&dir, lock_name).is_err());
        assert_eq!(
            publish_ntfs_record(&dir, name(), b"lost", &|| held
                .verify(&dir, lock_name)
                .map_err(|_| String::new())),
            Err(Unpublished)
        );
        assert!(!path.join(name()).try_exists().unwrap());
    }

    #[test]
    fn ntfs_custody_stage_cannot_be_displaced_at_write_or_move() {
        use std::cell::Cell;
        use std::rc::Rc;
        for step in ["write", "rename"] {
            let (_tmp, dir, _held, path) = private_fixture();
            let old = publish(&dir, b"first").unwrap();
            fs::write(path.join("substitute"), b"unchanged").unwrap();
            let other = id(&path.join("substitute"));
            let live = Rc::new(Cell::new(true));
            let interrupted = live.clone();
            let copy = path.clone();
            WRITTEN.take();
            let (result, hit) = barrier(
                step,
                1,
                move || {
                    let file = stage(&copy);
                    assert!(fs::rename(&file, copy.join("displaced")).is_err());
                    assert!(fs::rename(copy.join("substitute"), &file).is_err());
                    interrupted.set(false);
                },
                || {
                    publish_ntfs_record(&dir, name(), b"second", &|| {
                        live.get().then_some(()).ok_or_else(String::new)
                    })
                },
            );
            assert!(hit);
            assert_eq!(result, Err(Unpublished));
            assert_eq!(WRITTEN.take(), if step == "write" { 0 } else { 6 });
            assert_eq!(id(&path.join(name())), old);
            assert_eq!(id(&path.join("substitute")), other);
            assert_eq!(fs::read(path.join("substitute")).unwrap(), b"unchanged");
            assert_directory_contains_only(&path, &[LOCK_NAME, "ledger", "substitute"]);
        }
    }

    #[test]
    fn ntfs_custody_checks_stage_before_write_and_after_reopen_on_every_attempt() {
        for (step, ordinal) in [("write", 1), ("rename", 1), ("rename", 2)] {
            let (_tmp, dir, _held, path) = private_fixture();
            let old = publish(&dir, b"first").unwrap();
            WRITTEN.take();
            let found = path.clone();
            let retry = (ordinal == 2).then_some(("authorized-rename", 1, 5));
            let (result, _, hit) =
                super::super::run_with_windows_detailed_atomic_faults_and_barrier(
                    retry,
                    step,
                    ordinal,
                    move || broaden(&stage(&found)),
                    || publish(&dir, b"second"),
                );
            assert!(hit);
            assert_eq!(result, Err(Unpublished));
            assert_eq!(WRITTEN.take(), if step == "write" { 0 } else { 6 });
            assert_eq!(id(&path.join(name())), old);
            assert_eq!(fs::read(path.join(name())).unwrap(), b"first");
            assert_directory_contains_only(&path, &[LOCK_NAME, "ledger"]);
        }
    }

    #[test]
    fn ntfs_custody_preserves_the_actual_survivor_after_acl_loss() {
        for during_recovery in [false, true] {
            let (_tmp, dir, _held, path) = private_fixture();
            let target = path.join(name());
            let changed = target.clone();
            let old = publish(&dir, b"saved").unwrap();
            let (result, hit) = barrier(
                "ntfs-recheck",
                1,
                move || broaden(&changed),
                || {
                    if during_recovery {
                        confirm(&dir, old, b"saved")
                    } else {
                        publish(&dir, b"later").map(drop)
                    }
                },
            );
            assert!(hit);
            assert_eq!(result, Err(Uncertain));
            let survivor = id(&target);
            let bytes = fs::read(&target).unwrap();
            assert_eq!(survivor == old, during_recovery);
            assert_eq!(bytes, if during_recovery { b"saved" } else { b"later" });
            let security = inspect(&target);
            assert_eq!(confirm(&dir, survivor, &bytes), Err(Uncertain));
            assert_eq!(publish(&dir, b"no"), Err(Unpublished));
            assert_eq!(inspect(&target), security);
            assert_eq!(id(&target), survivor);
            assert_eq!(fs::read(&target).unwrap(), bytes);
        }
    }
}
