// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Stable sidecar advisory locks.

use std::ffi::{OsStr, OsString};
#[cfg(unix)]
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::io;
#[cfg(unix)]
use std::os::fd::AsFd;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
#[cfg(windows)]
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use nix::errno::Errno;
#[cfg(unix)]
use nix::fcntl::{AT_FDCWD, AtFlags, Flock, FlockArg, OFlag, openat};
#[cfg(unix)]
use nix::sys::stat::{FileStat, Mode, SFlag, fchmod, fstat, fstatat};
#[cfg(windows)]
use windows_sys::Wdk::Storage::FileSystem::{
    FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_IF, FILE_OPEN_REPARSE_POINT,
    FILE_SYNCHRONOUS_IO_NONALERT,
};
#[cfg(windows)]
use windows_sys::Win32::Foundation::{
    ERROR_DIRECTORY, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, GENERIC_READ, GENERIC_WRITE,
    INVALID_HANDLE_VALUE,
};
#[cfg(windows)]
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_ATTRIBUTE_TAG_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, FILE_TRAVERSE, FileAttributeTagInfo, FileIdInfo,
    GetFileInformationByHandleEx, OPEN_ALWAYS, OPEN_EXISTING, SYNCHRONIZE,
};

use crate::errors::{ExistingParentLockError, LockError, LockTimeout};

fn authorize_bound_lock(
    path: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), ExistingParentLockError> {
    checkpoint().map_err(|detail| ExistingParentLockError::Io {
        operation: "authorize persistent lock",
        path: path.to_path_buf(),
        source: io::Error::new(io::ErrorKind::Interrupted, detail),
    })
}
#[cfg(windows)]
use crate::windows_identity::{WindowsFileIdentity, file_identity};
#[cfg(windows)]
use crate::windows_lock::{
    WindowsLockGuard, is_contention as windows_contention, try_lock_exclusive, try_lock_shared,
};
#[cfg(windows)]
use crate::windows_ntcreate::nt_create_relative;

/// Python-compatible default lock-acquisition timeout.
pub const DEFAULT_LOCK_TIMEOUT: Duration = Duration::from_secs(10);
/// Python-compatible maximum lock poll interval.
pub const DEFAULT_LOCK_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Sidecar lock acquisition options.
#[derive(Debug, Clone, Copy)]
pub struct LockOptions {
    /// Maximum time to wait for the advisory lock.
    pub timeout: Duration,
    /// Upper bound for each randomized retry delay.
    pub poll_interval: Duration,
    /// Sidecar file mode at creation. Windows does not apply this field; it has no ACL equivalent.
    pub mode: Option<u32>,
}

#[cfg(all(test, windows))]
mod windows_tests {
    use std::fs::{self, File};
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::fs::symlink_file;
    use std::os::windows::io::AsRawHandle;
    use std::time::Duration;

    use super::*;
    use crate::test_support::TempDir;
    use crate::windows_lock::{
        WindowsLockFileExSubstitution, try_lock_exclusive, with_forced_post_lock_identity_mismatch,
        with_lock_file_ex_substitution, with_lock_file_ex_trace, with_unlock_file_ex_observation,
    };

    fn layout() -> (TempDir, PathBuf) {
        let temporary = TempDir::new();
        let locks = temporary.path().join("locks");
        fs::create_dir(&locks).unwrap();
        (temporary, locks)
    }

    fn path_identity(path: &Path) -> LockEntryIdentity {
        let file = open_windows_path(
            path,
            FILE_READ_ATTRIBUTES,
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT,
        )
        .unwrap();
        lock_entry_identity_windows(&file).unwrap()
    }

    #[test]
    fn unpaired_surrogate_names_derive_independent_sidecars() {
        let (_temporary, locks) = layout();
        let first = locks.join(OsString::from_wide(&[b's' as u16, 0xD800]));
        let second = locks.join(OsString::from_wide(&[b's' as u16, 0xD801]));
        let first_guard = hold_lock(&first, LockOptions::default()).unwrap();
        let second_guard = hold_lock(&second, LockOptions::default()).unwrap();
        assert!(lock_is_held(&first).unwrap());
        assert!(lock_is_held(&second).unwrap());
        let entries = fs::read_dir(&locks)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        assert_eq!(entries.len(), 2);
        assert_ne!(entries[0], entries[1]);
        drop(first_guard);
        drop(second_guard);
    }

    #[test]
    fn lock_file_ex_trace_records_the_retained_handle() {
        let (_temporary, locks) = layout();
        let path = locks.join("trace.lock");
        let file = open_windows_path(
            &path,
            GENERIC_READ | GENERIC_WRITE,
            OPEN_ALWAYS,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        )
        .unwrap();
        let expected = file.as_raw_handle();
        let (guard, trace) = with_lock_file_ex_trace(|| try_lock_exclusive(file).unwrap());
        assert_eq!(trace, vec![expected]);
        drop(guard);
    }

    #[test]
    fn unlocked_lock_file_ex_substitution_is_falsifiable() {
        let (_temporary, locks) = layout();
        let path = locks.join("target");
        let (guard, consumed) =
            with_lock_file_ex_substitution(1, WindowsLockFileExSubstitution::Skip, || {
                hold_lock(&path, LockOptions::default()).unwrap()
            });
        assert!(consumed);
        let second = hold_lock(
            &path,
            LockOptions {
                timeout: Duration::ZERO,
                ..LockOptions::default()
            },
        );
        assert!(
            second.is_ok(),
            "a skipped LockFileEx must leave the sidecar unlocked"
        );
        drop(second);
        drop(guard);
    }

    #[test]
    fn wrong_handle_lock_file_ex_substitution_is_falsifiable() {
        let (_temporary, locks) = layout();
        let target = locks.join("target");
        let redirected = locks.join("redirected");
        let redirect_file = open_windows_path(
            &redirected,
            GENERIC_READ | GENERIC_WRITE,
            OPEN_ALWAYS,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        )
        .unwrap();
        let (guard, consumed) = with_lock_file_ex_substitution(
            1,
            WindowsLockFileExSubstitution::ReplaceHandle(redirect_file.as_raw_handle()),
            || hold_lock(&target, LockOptions::default()).unwrap(),
        );
        assert!(consumed);
        assert!(hold_lock(&target, LockOptions::default()).is_ok());
        assert!(matches!(
            try_lock_exclusive(File::open(&redirected).unwrap()),
            Err((_, error)) if windows_contention(&error)
        ));
        let ((), observations) = with_unlock_file_ex_observation(|| drop(guard));
        assert_eq!(observations.len(), 1);
        let observation = observations[0];
        assert_eq!(observation.handle, redirect_file.as_raw_handle());
        assert_eq!(observation.length_low, u32::MAX);
        assert_eq!(observation.length_high, u32::MAX);
        assert!(observation.succeeded);
        assert_eq!(observation.error, None);
        assert!(try_lock_exclusive(File::open(&redirected).unwrap()).is_ok());
        drop(redirect_file);
    }

    #[test]
    fn forced_post_lock_identity_mismatch_releases_the_stale_lock() {
        let (_temporary, locks) = layout();
        let (result, consumed) = with_forced_post_lock_identity_mismatch(1, || {
            acquire_existing_parent_lock(
                &locks,
                OsStr::new("entry"),
                Duration::from_secs(1),
                Duration::from_millis(10),
            )
        });
        assert!(consumed);
        assert!(matches!(
            result,
            Err(ExistingParentLockError::NamespaceChanged { .. })
        ));
        let fresh = acquire_existing_parent_lock(
            &locks,
            OsStr::new("entry"),
            Duration::from_secs(1),
            Duration::from_millis(10),
        );
        assert!(fresh.is_ok());
    }

    #[test]
    fn skipped_lock_file_ex_cannot_consume_forced_post_lock_identity_mismatch() {
        let (_temporary, locks) = layout();
        let (((result, forced_consumed), trace), skip_consumed) =
            with_lock_file_ex_substitution(1, WindowsLockFileExSubstitution::Skip, || {
                with_lock_file_ex_trace(|| {
                    with_forced_post_lock_identity_mismatch(1, || {
                        acquire_existing_parent_lock(
                            &locks,
                            OsStr::new("entry"),
                            Duration::from_secs(1),
                            Duration::from_millis(10),
                        )
                    })
                })
            });
        assert!(skip_consumed);
        assert!(trace.is_empty());
        assert!(!forced_consumed);
        assert!(result.is_ok());
    }

    #[test]
    fn real_post_lock_entry_replacement_returns_namespace_changed_and_releases_lock() {
        let (_temporary, locks) = layout();
        let entry = locks.join("entry");
        let replacement = locks.join("replacement");
        fs::write(&entry, b"old").unwrap();
        fs::write(&replacement, b"new").unwrap();

        let (result, consumed) =
            with_windows_entry_replacement_hook(1, entry.clone(), replacement, || {
                acquire_existing_parent_lock(
                    &locks,
                    OsStr::new("entry"),
                    Duration::from_secs(1),
                    Duration::from_millis(10),
                )
            });
        assert!(consumed);
        assert!(matches!(
            result,
            Err(ExistingParentLockError::NamespaceChanged { .. })
        ));
        assert_eq!(fs::read(&entry).unwrap(), b"new");
        let fresh = acquire_existing_parent_lock(
            &locks,
            OsStr::new("entry"),
            Duration::from_secs(1),
            Duration::from_millis(10),
        );
        assert!(fresh.is_ok());
    }

    #[test]
    fn stable_directory_lock_entry_is_unsafe() {
        let (_temporary, locks) = layout();
        fs::create_dir(locks.join("entry")).unwrap();
        let error = acquire_existing_parent_lock(
            &locks,
            OsStr::new("entry"),
            Duration::from_secs(1),
            Duration::from_millis(10),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            ExistingParentLockError::UnsafeLockEntry {
                kind: "directory",
                ..
            }
        ));
    }

    #[test]
    fn wrong_kind_replacement_between_observations_is_not_unsafe() {
        let (_temporary, locks) = layout();
        let entry = locks.join("entry");
        let displaced = locks.join("displaced");
        let replacement = locks.join("replacement");
        fs::create_dir(&entry).unwrap();
        fs::write(entry.join("sentinel"), b"old").unwrap();
        fs::create_dir(&replacement).unwrap();
        fs::write(replacement.join("sentinel"), b"new").unwrap();

        let (result, consumed) = with_windows_wrong_kind_replacement_hook(
            entry.clone(),
            displaced.clone(),
            replacement,
            || {
                acquire_existing_parent_lock(
                    &locks,
                    OsStr::new("entry"),
                    Duration::from_secs(1),
                    Duration::from_millis(10),
                )
            },
        );
        assert!(consumed);
        assert!(matches!(
            result,
            Err(ExistingParentLockError::NamespaceChanged { .. })
        ));
        assert_eq!(fs::read(displaced.join("sentinel")).unwrap(), b"old");
        assert_eq!(fs::read(entry.join("sentinel")).unwrap(), b"new");
    }

    #[test]
    fn successful_reparse_open_still_checks_the_second_named_observation() {
        let (_temporary, locks) = layout();
        let entry = locks.join("entry");
        let displaced = locks.join("displaced");
        let replacement = locks.join("replacement");
        let old_target = locks.join("old-target");
        let new_target = locks.join("new-target");
        fs::write(&old_target, b"old").unwrap();
        fs::write(&new_target, b"new").unwrap();
        symlink_file(&old_target, &entry).unwrap();
        symlink_file(&new_target, &replacement).unwrap();
        let old_link_identity = path_identity(&entry);
        let new_link_identity = path_identity(&replacement);
        let (result, consumed) = with_windows_wrong_kind_replacement_hook(
            entry.clone(),
            displaced.clone(),
            replacement,
            || {
                acquire_existing_parent_lock(
                    &locks,
                    OsStr::new("entry"),
                    Duration::from_secs(1),
                    Duration::from_millis(10),
                )
            },
        );
        assert!(consumed);
        assert!(matches!(
            result,
            Err(ExistingParentLockError::NamespaceChanged { .. })
        ));
        assert_eq!(path_identity(&displaced), old_link_identity);
        assert_eq!(path_identity(&entry), new_link_identity);
        assert_eq!(fs::read(&old_target).unwrap(), b"old");
        assert_eq!(fs::read(&new_target).unwrap(), b"new");
    }

    #[test]
    fn successful_reparse_open_classification_failures_remain_io() {
        for ordinal in [2, 3] {
            let (_temporary, locks) = layout();
            let target = locks.join("target");
            let entry = locks.join("entry");
            fs::write(&target, b"target").unwrap();
            symlink_file(&target, &entry).unwrap();
            let link_identity = path_identity(&entry);
            let target_identity = path_identity(&target);
            let (result, consumed) = with_windows_lock_entry_observation_fault(ordinal, || {
                acquire_existing_parent_lock(
                    &locks,
                    OsStr::new("entry"),
                    Duration::from_secs(1),
                    Duration::from_millis(10),
                )
            });
            assert!(consumed, "classification fault ordinal {ordinal}");
            assert!(matches!(result, Err(ExistingParentLockError::Io { .. })));
            assert_eq!(path_identity(&entry), link_identity);
            assert_eq!(path_identity(&target), target_identity);
            assert_eq!(fs::read(&target).unwrap(), b"target");
        }
    }
}

#[cfg(all(test, windows))]
struct WindowsEntryReplacementHookState {
    ordinal: usize,
    seen: usize,
    consumed: bool,
}

#[cfg(all(test, windows))]
thread_local! {
    static WINDOWS_ENTRY_REPLACEMENT_HOOK: std::cell::RefCell<Option<WindowsEntryReplacementHookState>> = const {
        std::cell::RefCell::new(None)
    };
    static WINDOWS_ENTRY_REPLACEMENT_PATHS: std::cell::RefCell<Option<(PathBuf, PathBuf)>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(all(test, windows))]
fn run_windows_entry_replacement_hook() {
    let should_replace = WINDOWS_ENTRY_REPLACEMENT_HOOK.with(|state| {
        let mut state = state.borrow_mut();
        let Some(state) = state.as_mut() else {
            return false;
        };
        state.seen += 1;
        if state.seen != state.ordinal {
            return false;
        }
        state.consumed = true;
        true
    });
    if should_replace {
        let (entry, replacement) = WINDOWS_ENTRY_REPLACEMENT_PATHS.with(|paths| {
            paths
                .borrow()
                .as_ref()
                .expect("Windows entry replacement paths remain active")
                .clone()
        });
        fs::remove_file(&entry).unwrap();
        fs::rename(&replacement, &entry).unwrap();
    }
}

#[cfg(all(windows, not(test)))]
fn run_windows_entry_replacement_hook() {}

#[cfg(all(test, windows))]
fn with_windows_entry_replacement_hook<T>(
    ordinal: usize,
    entry: PathBuf,
    replacement: PathBuf,
    operation: impl FnOnce() -> T,
) -> (T, bool) {
    WINDOWS_ENTRY_REPLACEMENT_HOOK.with(|state| {
        assert!(
            state.borrow().is_none(),
            "Windows entry replacement hook is already active"
        );
        *state.borrow_mut() = Some(WindowsEntryReplacementHookState {
            ordinal,
            seen: 0,
            consumed: false,
        });
    });
    WINDOWS_ENTRY_REPLACEMENT_PATHS.with(|paths| {
        assert!(
            paths.borrow().is_none(),
            "Windows entry replacement paths are already active"
        );
        *paths.borrow_mut() = Some((entry, replacement));
    });
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            WINDOWS_ENTRY_REPLACEMENT_HOOK.with(|state| {
                state.borrow_mut().take();
            });
            WINDOWS_ENTRY_REPLACEMENT_PATHS.with(|paths| {
                paths.borrow_mut().take();
            });
        }
    }
    let restore = Restore;
    let result = operation();
    let state = WINDOWS_ENTRY_REPLACEMENT_HOOK.with(|state| {
        state
            .borrow_mut()
            .take()
            .expect("Windows entry replacement hook remains active")
    });
    let _paths = WINDOWS_ENTRY_REPLACEMENT_PATHS.with(|paths| {
        paths
            .borrow_mut()
            .take()
            .expect("Windows entry replacement paths remain active")
    });
    drop(restore);
    (result, state.consumed)
}

#[cfg(all(test, windows))]
thread_local! {
    static WINDOWS_WRONG_KIND_REPLACEMENT_PATHS: std::cell::RefCell<Option<(PathBuf, PathBuf, PathBuf)>> = const {
        std::cell::RefCell::new(None)
    };
    static WINDOWS_WRONG_KIND_REPLACEMENT_CONSUMED: std::cell::Cell<bool> = const {
        std::cell::Cell::new(false)
    };
}

#[cfg(all(test, windows))]
fn run_windows_wrong_kind_replacement_hook() {
    WINDOWS_WRONG_KIND_REPLACEMENT_PATHS.with(|paths| {
        let Some((entry, displaced, replacement)) = paths.borrow_mut().take() else {
            return;
        };
        fs::rename(&entry, displaced).unwrap();
        fs::rename(replacement, entry).unwrap();
        WINDOWS_WRONG_KIND_REPLACEMENT_CONSUMED.with(|consumed| consumed.set(true));
    });
}

#[cfg(all(windows, not(test)))]
fn run_windows_wrong_kind_replacement_hook() {}

#[cfg(all(test, windows))]
pub(crate) fn with_windows_wrong_kind_replacement_hook<T>(
    entry: PathBuf,
    displaced: PathBuf,
    replacement: PathBuf,
    operation: impl FnOnce() -> T,
) -> (T, bool) {
    WINDOWS_WRONG_KIND_REPLACEMENT_PATHS.with(|paths| {
        assert!(
            paths.borrow().is_none(),
            "Windows wrong-kind replacement hook is already active"
        );
        *paths.borrow_mut() = Some((entry, displaced, replacement));
    });
    WINDOWS_WRONG_KIND_REPLACEMENT_CONSUMED.with(|consumed| consumed.set(false));
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            WINDOWS_WRONG_KIND_REPLACEMENT_PATHS.with(|paths| {
                paths.borrow_mut().take();
            });
            WINDOWS_WRONG_KIND_REPLACEMENT_CONSUMED.with(|consumed| consumed.set(false));
        }
    }
    let restore = Restore;
    let result = operation();
    let consumed = WINDOWS_WRONG_KIND_REPLACEMENT_CONSUMED.with(std::cell::Cell::get);
    drop(restore);
    (result, consumed)
}

#[cfg(all(test, windows))]
struct WindowsLockEntryObservationFaultState {
    ordinal: usize,
    seen: usize,
    consumed: bool,
}

#[cfg(all(test, windows))]
thread_local! {
    static WINDOWS_LOCK_ENTRY_OBSERVATION_FAULT: std::cell::RefCell<Option<WindowsLockEntryObservationFaultState>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(all(test, windows))]
fn windows_lock_entry_observation_fault() -> io::Result<()> {
    WINDOWS_LOCK_ENTRY_OBSERVATION_FAULT.with(|state| {
        let mut state = state.borrow_mut();
        let Some(state) = state.as_mut() else {
            return Ok(());
        };
        state.seen += 1;
        if state.seen == state.ordinal {
            state.consumed = true;
            return Err(io::Error::from_raw_os_error(
                windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED as i32,
            ));
        }
        Ok(())
    })
}

#[cfg(all(windows, not(test)))]
fn windows_lock_entry_observation_fault() -> io::Result<()> {
    Ok(())
}

#[cfg(all(test, windows))]
pub(crate) fn with_windows_lock_entry_observation_fault<T>(
    ordinal: usize,
    operation: impl FnOnce() -> T,
) -> (T, bool) {
    WINDOWS_LOCK_ENTRY_OBSERVATION_FAULT.with(|state| {
        assert!(
            state.borrow().is_none(),
            "Windows lock-entry observation fault is already active"
        );
        *state.borrow_mut() = Some(WindowsLockEntryObservationFaultState {
            ordinal,
            seen: 0,
            consumed: false,
        });
    });
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            WINDOWS_LOCK_ENTRY_OBSERVATION_FAULT.with(|state| {
                state.borrow_mut().take();
            });
        }
    }
    let restore = Restore;
    let result = operation();
    let state = WINDOWS_LOCK_ENTRY_OBSERVATION_FAULT.with(|state| {
        state
            .borrow_mut()
            .take()
            .expect("Windows lock-entry observation fault remains active")
    });
    drop(restore);
    (result, state.consumed)
}

impl Default for LockOptions {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_LOCK_TIMEOUT,
            poll_interval: DEFAULT_LOCK_POLL_INTERVAL,
            mode: None,
        }
    }
}

static READ_ONLY_LOCKS: AtomicBool = AtomicBool::new(false);

/// Enable or disable process-wide read-only advisory-lock mode.
///
/// When enabled, ordinary sidecar locks (`hold_lock`, `hold_lock_checked`,
/// `hold_shared_lock`, and `hold_lock_bound_checked`) validate path/name and
/// authority checkpoints and return a no-op [`FileLock`] without creating
/// `.lock` sidecars on disk. Retained exclusive parent locks
/// (`hold_exclusive_parent_lock_bound_checked`) never bypass OS locking.
pub fn set_read_only_locks(enabled: bool) {
    READ_ONLY_LOCKS.store(enabled, Ordering::Release);
}

/// Whether process-wide read-only advisory-lock mode is enabled.
pub fn read_only_locks_enabled() -> bool {
    READ_ONLY_LOCKS.load(Ordering::Acquire)
}

/// An exclusive advisory-lock guard. Dropping it releases the lock.
#[derive(Debug)]
pub struct FileLock {
    // Declared first: the holder is forgotten before the advisory lock releases.
    _ownership: Option<crate::path_ownership::OwnershipToken>,
    #[cfg(unix)]
    _guard: Option<Flock<File>>,
    #[cfg(windows)]
    _guard: Option<WindowsLockGuard>,
    path: PathBuf,
}

impl FileLock {
    /// The protected path, rather than the sidecar lock path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn noop(path: &Path) -> Self {
        Self {
            _ownership: None,
            _guard: None,
            path: path.to_path_buf(),
        }
    }

    fn owned_by_this_thread(mut self, path: &Path) -> Self {
        self._ownership = Some(crate::path_ownership::register_exclusive(path));
        self
    }
}

/// Hold `path`'s exclusive canonical lock unless this thread already holds it.
///
/// `None` means the caller's own outer [`hold_lock`] already excludes every
/// other writer, so taking it again (which would wait on itself) is skipped.
#[cfg(any(unix, windows))]
pub fn hold_or_reuse_lock(
    path: impl AsRef<Path>,
    options: LockOptions,
) -> Result<Option<FileLock>, LockError> {
    hold_or_reuse_lock_checked(path, options, &|| Ok(()))
}

/// [`hold_or_reuse_lock`] with [`hold_lock_checked`]'s authority checkpoint.
#[cfg(any(unix, windows))]
pub fn hold_or_reuse_lock_checked(
    path: impl AsRef<Path>,
    options: LockOptions,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Option<FileLock>, LockError> {
    let path = path.as_ref();
    if crate::path_ownership::current_thread_holds_lock(path) {
        return Ok(None);
    }
    hold_lock_checked(path, options, checkpoint).map(Some)
}

/// An exclusive persistent lock entry beneath an existing parent directory.
///
/// Dropping this guard releases its advisory lock but does not remove the entry.
#[derive(Debug)]
pub struct ExistingParentLock {
    #[cfg(unix)]
    _guard: Flock<File>,
    #[cfg(windows)]
    _guard: WindowsLockGuard,
    path: PathBuf,
}

impl ExistingParentLock {
    /// The persistent lock entry this guard holds.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// An exclusive persistent lock entry beneath a caller-supplied parent directory.
///
/// Dropping this guard releases its advisory lock but does not remove the entry.
/// There is no `path()`: the parent is a retained descriptor, not a pathname.
#[derive(Debug)]
pub struct BoundParentLock {
    #[cfg(unix)]
    _guard: Flock<File>,
    #[cfg(unix)]
    require_private_mode: bool,
    #[cfg(windows)]
    _guard: WindowsLockGuard,
    #[cfg(windows)]
    parent_identity: WindowsFileIdentity,
}

#[cfg(unix)]
impl BoundParentLock {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub(crate) fn duplicate_descriptor(
        &self,
        name: &OsStr,
    ) -> Result<std::os::fd::OwnedFd, ExistingParentLockError> {
        self._guard
            .try_clone()
            .map(Into::into)
            .map_err(|source| ExistingParentLockError::Io {
                operation: "duplicate retained activity lock",
                path: name.into(),
                source,
            })
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn recovery_observation(
        &self,
        parent: &impl AsFd,
        name: &OsStr,
    ) -> Result<crate::archive_recovery::RecoveryLockObservation, ExistingParentLockError> {
        use std::os::unix::fs::MetadataExt;
        self.revalidate_bound(parent, name)?;
        let metadata = self
            ._guard
            .metadata()
            .map_err(|source| ExistingParentLockError::Io {
                operation: "observe retained activity lock",
                path: PathBuf::from(name),
                source,
            })?;
        let observation = crate::archive_recovery::RecoveryLockObservation {
            device: metadata.dev(),
            inode: metadata.ino(),
            size: metadata.len(),
            modified_seconds: metadata.mtime(),
            modified_nanoseconds: metadata.mtime_nsec(),
            changed_seconds: metadata.ctime(),
            changed_nanoseconds: metadata.ctime_nsec(),
            mode: metadata.mode(),
            links: metadata.nlink(),
        };
        self.revalidate_bound(parent, name)?;
        Ok(observation)
    }

    /// Recheck the held persistent lock against its exact name in the retained
    /// parent. The caller separately validates that parent's journal binding.
    pub fn revalidate_bound(
        &self,
        parent: &impl AsFd,
        name: &OsStr,
    ) -> Result<(), ExistingParentLockError> {
        let name = NormalLockName::parse(name).ok_or_else(|| {
            ExistingParentLockError::InvalidLockPath {
                name: name.to_owned(),
            }
        })?;
        verify_final_lock_entry(
            parent,
            &name,
            &self._guard,
            None,
            &PathBuf::from(name.as_os_str()),
            self.require_private_mode,
        )?;
        Ok(())
    }
}

#[cfg(windows)]
impl BoundParentLock {
    /// Recheck the held persistent lock against its exact name in the retained
    /// parent. The caller separately validates that parent's journal binding.
    pub fn revalidate_bound(
        &self,
        parent: &impl AsHandle,
        name: &OsStr,
    ) -> Result<(), ExistingParentLockError> {
        let name = NormalLockName::parse(name).ok_or_else(|| {
            ExistingParentLockError::InvalidLockPath {
                name: name.to_owned(),
            }
        })?;
        let path = PathBuf::from(name.as_os_str());
        validate_parent_handle_windows(parent, &path)?;
        let current = file_identity(parent.as_handle().as_raw_handle())
            .map_err(|source| existing_io("stat bound persistent lock parent", &path, source))?;
        if current != self.parent_identity {
            return Err(ExistingParentLockError::ParentChanged { parent: path });
        }
        validate_lock_entry_windows(self._guard.file(), &path)?;
        verify_final_lock_entry_windows(parent, &name, self._guard.file(), &path)
    }

    /// Full identity of the retained parent validated while acquiring this lock.
    pub(crate) const fn parent_identity(&self) -> WindowsFileIdentity {
        self.parent_identity
    }
}

/// Acquire a caller-selected persistent lock entry under an existing parent.
///
/// This refuses to follow a symlink at the final parent component or lock entry
/// and binds subsequent operations to the inspected directory identity. It does
/// not resolve or pin ancestors of `parent`, nor detect a non-cooperating
/// mutation after final verification; cooperating callers never replace or
/// unlink the persistent entry.
#[cfg(unix)]
pub fn acquire_existing_parent_lock(
    parent: &Path,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<ExistingParentLock, ExistingParentLockError> {
    let name =
        NormalLockName::parse(name).ok_or_else(|| ExistingParentLockError::InvalidLockPath {
            name: name.to_os_string(),
        })?;
    let path = parent.join(name.as_os_str());
    let inspected_parent = inspect_parent(parent)?;
    run_race_hook(AFTER_PARENT_INSPECTION);
    let parent_fd = open_bound_parent(parent, inspected_parent)?;
    let guard = acquire_lock_in_parent(&parent_fd, &name, &path, timeout, poll_interval, true)?;
    Ok(ExistingParentLock {
        _guard: guard,
        path,
    })
}

/// Acquire a persistent lock entry beneath an already-bound parent directory.
///
/// The parent is the caller-supplied directory descriptor. This never opens a
/// parent via `AT_FDCWD`. Cooperating callers never replace or unlink the
/// persistent entry. The returned guard has no pathname.
#[cfg(unix)]
pub fn acquire_existing_parent_lock_bound(
    parent: &impl AsFd,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<BoundParentLock, ExistingParentLockError> {
    acquire_existing_parent_lock_bound_checked(parent, name, timeout, poll_interval, &|| Ok(()))
}

/// Acquire a retained-parent persistent lock with caller checkpoints throughout
/// contention and after acquisition. Keeps the existing lock entry and budgets.
#[cfg(unix)]
pub fn acquire_existing_parent_lock_bound_checked(
    parent: &impl AsFd,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<BoundParentLock, ExistingParentLockError> {
    let name =
        NormalLockName::parse(name).ok_or_else(|| ExistingParentLockError::InvalidLockPath {
            name: name.to_os_string(),
        })?;
    let path = PathBuf::from(name.as_os_str());
    let status = fstat(parent)
        .map_err(|source| existing_io("stat bound persistent lock parent", &path, source))?;
    if !is_kind(&status, SFlag::S_IFDIR) {
        return Err(ExistingParentLockError::UnsafeParent {
            parent: path,
            kind: file_kind(&status),
        });
    }
    let guard = acquire_lock_in_parent_retained(
        parent,
        &name,
        &path,
        timeout,
        poll_interval,
        true,
        checkpoint,
    )
    .map_err(|failure| failure.error)?;
    let lock = BoundParentLock {
        _guard: guard,
        require_private_mode: true,
    };
    lock.revalidate_bound(parent, name.as_os_str())?;
    Ok(lock)
}

/// Hold an existing persistent entry without creating it or its parent.
/// Absence is an observation; replacement during acquisition is refused.
#[cfg(unix)]
pub fn open_existing_parent_lock_bound(
    parent: &impl AsFd,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<Option<BoundParentLock>, ExistingParentLockError> {
    open_existing_parent_lock_retained(parent, name, timeout, poll_interval).map_err(|failure| {
        let BoundLockAcquisitionFailure { guard, error } = failure;
        drop(guard);
        error
    })
}

/// Custody on a refused existing-only acquisition. No guard is synthesized.
#[cfg(unix)]
pub(crate) struct BoundLockAcquisitionFailure {
    pub(crate) guard: Option<BoundParentLock>,
    pub(crate) error: ExistingParentLockError,
}

#[cfg(unix)]
impl From<ExistingParentLockError> for BoundLockAcquisitionFailure {
    fn from(error: ExistingParentLockError) -> Self {
        Self { guard: None, error }
    }
}

#[cfg(unix)]
pub(crate) fn open_existing_parent_lock_retained(
    parent: &impl AsFd,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<Option<BoundParentLock>, BoundLockAcquisitionFailure> {
    let name =
        NormalLockName::parse(name).ok_or_else(|| ExistingParentLockError::InvalidLockPath {
            name: name.to_os_string(),
        })?;
    let path = PathBuf::from(name.as_os_str());
    let status = fstat(parent)
        .map_err(|source| existing_io("stat bound persistent lock parent", &path, source))?;
    if !is_kind(&status, SFlag::S_IFDIR) {
        return Err(ExistingParentLockError::UnsafeParent {
            parent: path,
            kind: file_kind(&status),
        }
        .into());
    }
    if inspect_lock_entry(parent, &name, &path)?.is_none() {
        return Ok(None);
    }
    let guard = acquire_lock_in_parent_retained(
        parent,
        &name,
        &path,
        timeout,
        poll_interval,
        false,
        &|| Ok(()),
    )
    .map_err(|failure| BoundLockAcquisitionFailure {
        guard: failure.guard.map(|guard| BoundParentLock {
            _guard: guard,
            require_private_mode: false,
        }),
        error: failure.error,
    })?;
    Ok(Some(BoundParentLock {
        _guard: guard,
        require_private_mode: false,
    }))
}

#[cfg(unix)]
fn acquire_lock_in_parent(
    parent_fd: &impl AsFd,
    name: &NormalLockName,
    path: &Path,
    timeout: Duration,
    poll_interval: Duration,
    allow_create: bool,
) -> Result<Flock<File>, ExistingParentLockError> {
    acquire_lock_in_parent_retained(
        parent_fd,
        name,
        path,
        timeout,
        poll_interval,
        allow_create,
        &|| Ok(()),
    )
    .map_err(|failure| failure.error)
}

#[cfg(unix)]
struct LockAcquisitionFailure {
    guard: Option<Flock<File>>,
    error: ExistingParentLockError,
}

#[cfg(unix)]
impl From<ExistingParentLockError> for LockAcquisitionFailure {
    fn from(error: ExistingParentLockError) -> Self {
        Self { guard: None, error }
    }
}

#[cfg(unix)]
fn acquire_lock_in_parent_retained(
    parent_fd: &impl AsFd,
    name: &NormalLockName,
    path: &Path,
    timeout: Duration,
    poll_interval: Duration,
    allow_create: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Flock<File>, LockAcquisitionFailure> {
    let deadline = Instant::now() + timeout;
    loop {
        authorize_bound_lock(path, checkpoint)?;
        let existing = inspect_lock_entry(parent_fd, name, path)?;
        let file = match existing {
            Some(_) => match openat(parent_fd, name.as_os_str(), ENTRY_OPEN_FLAGS, Mode::empty()) {
                Ok(fd) => File::from(fd),
                Err(Errno::ENOENT) => {
                    return Err(ExistingParentLockError::NamespaceChanged {
                        path: path.to_path_buf(),
                    }
                    .into());
                }
                Err(source) => {
                    return Err(existing_io("open persistent lock entry", path, source).into());
                }
            },
            None if !allow_create => {
                return Err(ExistingParentLockError::NamespaceChanged {
                    path: path.to_path_buf(),
                }
                .into());
            }
            None => match openat(
                parent_fd,
                name.as_os_str(),
                ENTRY_CREATE_FLAGS,
                Mode::from_bits_truncate(nix::libc::mode_t::from(0o600u16)),
            ) {
                Ok(fd) => File::from(fd),
                Err(Errno::EEXIST) => {
                    authorize_bound_lock(path, checkpoint)?;
                    wait_or_expire(deadline, poll_interval, path, timeout)?;
                    continue;
                }
                Err(source) => {
                    return Err(existing_io("create persistent lock entry", path, source).into());
                }
            },
        };

        match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
            Ok(guard) => {
                run_race_hook(AFTER_LOCK_FLOCK);
                if let Err(error) =
                    verify_final_lock_entry(parent_fd, name, &guard, existing, path, allow_create)
                {
                    return Err(LockAcquisitionFailure {
                        guard: Some(guard),
                        error,
                    });
                }
                if let Err(error) = authorize_bound_lock(path, checkpoint) {
                    return Err(LockAcquisitionFailure {
                        guard: Some(guard),
                        error,
                    });
                }
                if timeout.is_zero() {
                    return Ok(guard);
                }
                if Instant::now() >= deadline {
                    return Err(LockAcquisitionFailure {
                        guard: Some(guard),
                        error: timeout_error(path, timeout),
                    });
                }
                return Ok(guard);
            }
            Err((file, error)) if is_contention(error) => {
                drop(file);
                authorize_bound_lock(path, checkpoint)?;
                wait_or_expire(deadline, poll_interval, path, timeout)?;
            }
            Err((file, source)) => {
                drop(file);
                return Err(existing_io("lock persistent entry", path, source).into());
            }
        }
    }
}

/// Acquire the stable `path.name + ".lock"` sidecar with bounded jittered polling.
///
/// The kernel releases the advisory lock automatically when this process dies,
/// because the RAII guard owns the locked file descriptor.
#[cfg(unix)]
pub fn hold_lock(path: impl AsRef<Path>, options: LockOptions) -> Result<FileLock, LockError> {
    hold_lock_checked(path, options, &|| Ok(()))
}

/// Acquire [`hold_lock`]'s sidecar after `checkpoint` accepts the parent and sidecar creation.
#[cfg(unix)]
pub fn hold_lock_checked(
    path: impl AsRef<Path>,
    options: LockOptions,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, LockError> {
    let path = path.as_ref();
    hold_sidecar_lock(path, options, FlockArg::LockExclusiveNonblock, checkpoint)
        .map(|lock| lock.owned_by_this_thread(path))
}

/// Hold the same sidecar as `hold_lock`, allowing concurrent Unix readers while
/// excluding publication. Uses the same bounded acquisition and file policy.
#[cfg(unix)]
pub fn hold_shared_lock(
    path: impl AsRef<Path>,
    options: LockOptions,
) -> Result<FileLock, LockError> {
    hold_sidecar_lock(
        path.as_ref(),
        options,
        FlockArg::LockSharedNonblock,
        &|| Ok(()),
    )
}

#[cfg(unix)]
fn hold_sidecar_lock(
    path: &Path,
    options: LockOptions,
    operation: FlockArg,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, LockError> {
    let parent = parent_dir(path);
    let check = || {
        checkpoint()
            .map_err(|detail| io_error(path, io::Error::new(io::ErrorKind::Interrupted, detail)))
    };
    check()?;
    let file_name = path.file_name().ok_or_else(|| {
        io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "lock path has no file name"),
        )
    })?;
    if read_only_locks_enabled() {
        return Ok(FileLock::noop(path));
    }
    fs::create_dir_all(parent).map_err(|source| io_error(path, source))?;
    let sidecar = derive_sidecar_path(parent, file_name);
    let mut open_options = OpenOptions::new();
    open_options.write(true).create(true);
    #[cfg(unix)]
    open_options
        .mode(options.mode.unwrap_or(0o666))
        .custom_flags(nix::libc::O_NOFOLLOW);
    hold_file_lock_unix(path, options, operation, checkpoint, || {
        open_options.open(&sidecar)
    })
}

#[cfg(unix)]
fn hold_file_lock_unix(
    path: &Path,
    options: LockOptions,
    operation: FlockArg,
    checkpoint: &dyn Fn() -> Result<(), String>,
    open: impl Fn() -> io::Result<File>,
) -> Result<FileLock, LockError> {
    let check = || {
        checkpoint()
            .map_err(|detail| io_error(path, io::Error::new(io::ErrorKind::Interrupted, detail)))
    };
    let deadline = Instant::now() + options.timeout;
    loop {
        check()?;
        let file = open().map_err(|source| io_error(path, source))?;
        match Flock::lock(file, operation) {
            Ok(guard) => {
                check()?;
                return Ok(FileLock {
                    _ownership: None,
                    _guard: Some(guard),
                    path: path.to_path_buf(),
                });
            }
            Err((file, Errno::EACCES | Errno::EAGAIN)) => {
                drop(file);
                check()?;
                if Instant::now() >= deadline {
                    return Err(LockError::Timeout(LockTimeout {
                        path: path.to_path_buf(),
                        timeout: options.timeout,
                    }));
                }
                thread::sleep(retry_delay(options.poll_interval));
            }
            Err((file, error)) => {
                drop(file);
                return Err(io_error(path, io::Error::from_raw_os_error(error as i32)));
            }
        }
    }
}

/// Hold the ordinary sidecar beneath a retained parent. Lock names, modes,
/// shared/exclusive semantics and acquisition budgets match the pathname API.
/// diagnostic_parent supplies error metadata only.
#[cfg(unix)]
pub fn hold_lock_bound_checked(
    parent: &impl AsFd,
    name: &OsStr,
    diagnostic_parent: &Path,
    options: LockOptions,
    shared: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, LockError> {
    if NormalLockName::parse(name).is_none() {
        return Err(io_error(
            Path::new(name),
            io::Error::new(io::ErrorKind::InvalidInput, "invalid protected lock name"),
        ));
    }
    let path = diagnostic_parent.join(name);
    if read_only_locks_enabled() {
        checkpoint().map_err(|detail| {
            io_error(&path, io::Error::new(io::ErrorKind::Interrupted, detail))
        })?;
        return Ok(FileLock::noop(&path));
    }
    let sidecar = derive_sidecar_path(Path::new(""), name);
    let operation = if shared {
        FlockArg::LockSharedNonblock
    } else {
        FlockArg::LockExclusiveNonblock
    };
    let open = || {
        openat(
            parent,
            sidecar.as_os_str(),
            OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW,
            Mode::from_bits_truncate(options.mode.unwrap_or(0o666) as nix::libc::mode_t),
        )
        .map(File::from)
        .map_err(io::Error::from)
    };
    hold_file_lock_unix(&path, options, operation, checkpoint, || {
        let result = open();
        // Concurrent creators on macOS can see ENOENT even with O_CREAT.
        // Retry once on the same retained directory and single-component name.
        if cfg!(target_os = "macos")
            && matches!(&result, Err(error) if error.kind() == io::ErrorKind::NotFound)
        {
            checkpoint().map_err(|detail| io::Error::new(io::ErrorKind::Interrupted, detail))?;
            return open();
        }
        result
    })
}

/// Hold the ordinary exclusive sidecar while retaining its native parent/name
/// authority. Existing modes and creation umask match `hold_lock`; nonregular
/// names refuse without blocking, including substitution immediately at open.
#[cfg(unix)]
pub fn hold_exclusive_parent_lock_bound_checked(
    parent: &impl AsFd,
    name: &OsStr,
    diagnostic_parent: &Path,
    options: LockOptions,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<BoundParentLock, LockError> {
    if NormalLockName::parse(name).is_none() {
        return Err(io_error(
            Path::new(name),
            io::Error::new(io::ErrorKind::InvalidInput, "invalid protected lock name"),
        ));
    }
    let path = diagnostic_parent.join(name);
    let sidecar = derive_sidecar_path(Path::new(""), name);
    let sidecar = NormalLockName::parse(sidecar.as_os_str()).expect("normal name plus lock suffix");
    let guard = hold_file_lock_unix(
        &path,
        options,
        FlockArg::LockExclusiveNonblock,
        checkpoint,
        || {
            let existing = inspect_lock_entry(parent, &sidecar, &path).map_err(io::Error::other)?;
            run_race_hook(BEFORE_ORDINARY_BOUND_LOCK_OPEN);
            let file = File::from(openat(
                parent,
                sidecar.as_os_str(),
                OFlag::O_WRONLY
                    | OFlag::O_CREAT
                    | OFlag::O_NONBLOCK
                    | OFlag::O_CLOEXEC
                    | OFlag::O_NOFOLLOW,
                Mode::from_bits_truncate(options.mode.unwrap_or(0o666) as nix::libc::mode_t),
            )?);
            verify_final_lock_entry(parent, &sidecar, &file, existing, &path, false)
                .map_err(io::Error::other)?;
            Ok(file)
        },
    )?;
    // Move the same exclusive native guard. No unlock/reacquire window, chmod,
    // path reopening or conversion of a shared caller-supplied guard.
    let lock = BoundParentLock {
        _guard: guard
            ._guard
            .expect("exclusive parent lock holds a native guard"),
        require_private_mode: false,
    };
    run_race_hook(AFTER_LOCK_FLOCK);
    lock.revalidate_bound(parent, sidecar.as_os_str())
        .map_err(|e| io_error(&path, io::Error::other(e)))?;
    checkpoint().map_err(|e| io_error(&path, io::Error::other(e)))?;
    Ok(lock)
}

/// Reports whether another process currently holds `path`'s sidecar lock.
/// This probe never creates the sidecar; a missing sidecar means no lock is held.
#[cfg(unix)]
pub fn lock_is_held(path: impl AsRef<Path>) -> Result<bool, LockError> {
    let path = path.as_ref();
    let parent = parent_dir(path);
    let file_name = path.file_name().ok_or_else(|| {
        io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "lock path has no file name"),
        )
    })?;
    let sidecar = derive_sidecar_path(parent, file_name);
    let mut open_options = OpenOptions::new();
    open_options.read(true).create(false);
    #[cfg(unix)]
    open_options.custom_flags(nix::libc::O_NOFOLLOW);
    let file = match open_options.open(&sidecar) {
        Ok(file) => file,
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(source) => return Err(io_error(path, source)),
    };

    match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
        Ok(guard) => {
            drop(guard);
            Ok(false)
        }
        Err((file, Errno::EACCES | Errno::EAGAIN)) => {
            drop(file);
            Ok(true)
        }
        Err((file, source)) => {
            drop(file);
            Err(io_error(path, io::Error::from_raw_os_error(source as i32)))
        }
    }
}

/// Reports whether any holder, shared or exclusive, currently holds `path`'s
/// sidecar lock, probing with a non-blocking exclusive try on every platform.
/// This probe never creates the sidecar; a missing sidecar means no lock is held.
/// Two overlapping probes can make one of them read the lock as held.
#[cfg(unix)]
pub fn lock_is_held_by_any(path: impl AsRef<Path>) -> Result<bool, LockError> {
    lock_is_held(path)
}

/// Read-lock an existing authority sidecar without creating directories or files.
/// A missing sidecar means that its first writer has not established the lock yet.
#[cfg(unix)]
pub fn hold_existing_lock(
    path: impl AsRef<Path>,
    options: LockOptions,
) -> Result<Option<FileLock>, LockError> {
    let path = path.as_ref();
    let file_name = path.file_name().ok_or_else(|| {
        io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "lock path has no file name"),
        )
    })?;
    let sidecar = derive_sidecar_path(parent_dir(path), file_name);
    let deadline = Instant::now() + options.timeout;
    loop {
        let file = match OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_NOFOLLOW)
            .open(&sidecar)
        {
            Ok(file) => file,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(io_error(path, source)),
        };
        if !file
            .metadata()
            .map_err(|source| io_error(path, source))?
            .is_file()
        {
            return Err(io_error(
                path,
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "lock sidecar is not a regular file",
                ),
            ));
        }
        match Flock::lock(file, FlockArg::LockSharedNonblock) {
            Ok(guard) => {
                return Ok(Some(FileLock {
                    _ownership: None,
                    _guard: Some(guard),
                    path: path.to_path_buf(),
                }));
            }
            Err((file, Errno::EACCES | Errno::EAGAIN)) => {
                drop(file);
                if Instant::now() >= deadline {
                    return Err(LockError::Timeout(LockTimeout {
                        path: path.to_path_buf(),
                        timeout: options.timeout,
                    }));
                }
                thread::sleep(retry_delay(options.poll_interval));
            }
            Err((file, error)) => {
                drop(file);
                return Err(io_error(path, io::Error::from_raw_os_error(error as i32)));
            }
        }
    }
}

/// Sidecar path: parent joined with file_name's native bytes plus ".lock".
fn derive_sidecar_path(parent: &Path, file_name: &OsStr) -> PathBuf {
    let mut name = file_name.to_os_string();
    name.push(".lock");
    parent.join(name)
}

#[cfg(unix)]
const PARENT_OPEN_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_DIRECTORY)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);
#[cfg(unix)]
const ENTRY_OPEN_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_NONBLOCK)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);
#[cfg(unix)]
const ENTRY_CREATE_FLAGS: OFlag = ENTRY_OPEN_FLAGS.union(OFlag::O_CREAT).union(OFlag::O_EXCL);

#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LockEntryIdentity {
    device: nix::libc::dev_t,
    inode: nix::libc::ino_t,
}

struct NormalLockName(OsString);

impl NormalLockName {
    fn parse(value: &OsStr) -> Option<Self> {
        let mut components = Path::new(value).components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(component)), None) if component == value => {
                Some(Self(component.to_os_string()))
            }
            _ => None,
        }
    }

    fn as_os_str(&self) -> &OsStr {
        &self.0
    }
}

#[cfg(unix)]
fn inspect_parent(parent: &Path) -> Result<LockEntryIdentity, ExistingParentLockError> {
    let status = match fstatat(AT_FDCWD, parent, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(status) => status,
        Err(Errno::ENOENT) => {
            return Err(ExistingParentLockError::MissingParent {
                parent: parent.to_path_buf(),
            });
        }
        Err(source) => return Err(existing_io("stat persistent lock parent", parent, source)),
    };
    if !is_kind(&status, SFlag::S_IFDIR) {
        return Err(ExistingParentLockError::UnsafeParent {
            parent: parent.to_path_buf(),
            kind: file_kind(&status),
        });
    }
    Ok(identity(&status))
}

#[cfg(unix)]
fn open_bound_parent(
    parent: &Path,
    inspected: LockEntryIdentity,
) -> Result<std::os::fd::OwnedFd, ExistingParentLockError> {
    let fd = match openat(AT_FDCWD, parent, PARENT_OPEN_FLAGS, Mode::empty()) {
        Ok(fd) => fd,
        Err(Errno::ENOENT | Errno::ENOTDIR | Errno::ELOOP) => {
            return Err(ExistingParentLockError::ParentChanged {
                parent: parent.to_path_buf(),
            });
        }
        Err(source) => return Err(existing_io("open persistent lock parent", parent, source)),
    };
    let status = fstat(&fd)
        .map_err(|source| existing_io("stat opened persistent lock parent", parent, source))?;
    if !is_kind(&status, SFlag::S_IFDIR) || identity(&status) != inspected {
        return Err(ExistingParentLockError::ParentChanged {
            parent: parent.to_path_buf(),
        });
    }
    Ok(fd)
}

#[cfg(unix)]
fn inspect_lock_entry(
    parent: &impl AsFd,
    name: &NormalLockName,
    path: &Path,
) -> Result<Option<LockEntryIdentity>, ExistingParentLockError> {
    let status = match fstatat(parent, name.as_os_str(), AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(status) => status,
        Err(Errno::ENOENT) => return Ok(None),
        Err(source) => return Err(existing_io("stat persistent lock entry", path, source)),
    };
    // Inspect kind and identity before opening; mode repair requires the exact fd.
    validate_lock_entry(&status, path)?;
    Ok(Some(identity(&status)))
}

#[cfg(unix)]
fn verify_final_lock_entry(
    parent: &impl AsFd,
    name: &NormalLockName,
    opened: &File,
    expected_existing: Option<LockEntryIdentity>,
    path: &Path,
    require_private_mode: bool,
) -> Result<LockEntryIdentity, ExistingParentLockError> {
    let status = verify_lock_entry_identity(parent, name, opened, expected_existing, path)?;
    if require_private_mode && permission_mode(&status) != 0o600 {
        set_private_lock_mode(opened).map_err(|source| ExistingParentLockError::Io {
            operation: "make persistent lock entry private",
            path: path.to_owned(),
            source,
        })?;
        run_race_hook(AFTER_LOCK_MODE_REPAIR);
        // FAT/exFAT can report successful chmod without storing the mode.
        // Success never authorizes a different kind, inode, or name after repair.
        return verify_lock_entry_identity(parent, name, opened, Some(identity(&status)), path)
            .map(|status| identity(&status));
    }
    Ok(identity(&status))
}

#[cfg(unix)]
fn verify_lock_entry_identity(
    parent: &impl AsFd,
    name: &NormalLockName,
    opened: &File,
    expected_existing: Option<LockEntryIdentity>,
    path: &Path,
) -> Result<FileStat, ExistingParentLockError> {
    let opened_status = fstat(opened)
        .map_err(|source| existing_io("stat opened persistent lock entry", path, source))?;
    validate_lock_entry(&opened_status, path)?;
    let named_status = match fstatat(parent, name.as_os_str(), AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(status) => status,
        Err(Errno::ENOENT) => {
            return Err(ExistingParentLockError::NamespaceChanged {
                path: path.to_path_buf(),
            });
        }
        Err(source) => return Err(existing_io("stat persistent lock entry", path, source)),
    };
    validate_lock_entry(&named_status, path)?;
    let opened_identity = identity(&opened_status);
    if opened_identity != identity(&named_status)
        || expected_existing.is_some_and(|expected| expected != opened_identity)
    {
        return Err(ExistingParentLockError::NamespaceChanged {
            path: path.to_path_buf(),
        });
    }
    Ok(opened_status)
}

#[cfg(unix)]
fn validate_lock_entry(status: &FileStat, path: &Path) -> Result<(), ExistingParentLockError> {
    if !is_kind(status, SFlag::S_IFREG) {
        return Err(ExistingParentLockError::UnsafeLockEntry {
            path: path.to_path_buf(),
            kind: file_kind(status),
        });
    }
    Ok(())
}

#[cfg(unix)]
fn set_private_lock_mode(opened: &File) -> io::Result<()> {
    #[cfg(all(test, feature = "full-tests"))]
    if let Some(repair) = LOCK_MODE_REPAIR.with(|slot| slot.get()) {
        return repair(opened);
    }
    #[cfg(target_os = "macos")]
    {
        let volume = nix::sys::statfs::fstatfs(opened).map_err(io::Error::from)?;
        // These volumes do not store Unix modes. On exFAT, even a no-op chmod
        // can change a new empty file's synthetic inode, so inspect before mutating.
        if matches!(volume.filesystem_type_name(), "exfat" | "msdos") {
            return Ok(());
        }
    }
    fchmod(opened, Mode::S_IRUSR | Mode::S_IWUSR).map_err(io::Error::from)
}

#[cfg(all(test, unix, feature = "full-tests"))]
type LockModeRepair = fn(&File) -> io::Result<()>;

#[cfg(all(test, unix, feature = "full-tests"))]
thread_local! {
    static LOCK_MODE_REPAIR: std::cell::Cell<Option<LockModeRepair>> = const { std::cell::Cell::new(None) };
}

#[cfg(unix)]
fn identity(status: &FileStat) -> LockEntryIdentity {
    LockEntryIdentity {
        device: status.st_dev,
        inode: status.st_ino,
    }
}

#[cfg(unix)]
fn is_kind(status: &FileStat, kind: SFlag) -> bool {
    SFlag::from_bits_truncate(status.st_mode) & SFlag::S_IFMT == kind
}

#[cfg(unix)]
fn file_kind(status: &FileStat) -> &'static str {
    match SFlag::from_bits_truncate(status.st_mode) & SFlag::S_IFMT {
        SFlag::S_IFREG => "regular file",
        SFlag::S_IFDIR => "directory",
        SFlag::S_IFLNK => "symlink",
        SFlag::S_IFIFO => "fifo",
        SFlag::S_IFSOCK => "socket",
        _ => "other",
    }
}

#[cfg(unix)]
fn permission_mode(status: &FileStat) -> u32 {
    // `mode_t` is u32 on Linux and u16 on Apple targets.
    mode_to_u32(status.st_mode & nix::libc::mode_t::from(0o7777u16))
}

#[cfg(all(unix, target_vendor = "apple"))]
fn mode_to_u32(mode: nix::libc::mode_t) -> u32 {
    u32::from(mode)
}

#[cfg(all(unix, not(target_vendor = "apple")))]
fn mode_to_u32(mode: nix::libc::mode_t) -> u32 {
    mode
}

#[cfg(unix)]
fn is_contention(error: Errno) -> bool {
    error == Errno::EACCES || error == Errno::EAGAIN || error == Errno::EWOULDBLOCK
}

fn timeout_error(path: &Path, timeout: Duration) -> ExistingParentLockError {
    ExistingParentLockError::Timeout(LockTimeout {
        path: path.to_path_buf(),
        timeout,
    })
}

fn wait_or_expire(
    deadline: Instant,
    poll_interval: Duration,
    path: &Path,
    timeout: Duration,
) -> Result<(), ExistingParentLockError> {
    if Instant::now() >= deadline {
        return Err(timeout_error(path, timeout));
    }
    thread::sleep(retry_delay(poll_interval));
    Ok(())
}

#[cfg(unix)]
fn existing_io(operation: &'static str, path: &Path, source: Errno) -> ExistingParentLockError {
    ExistingParentLockError::Io {
        operation,
        path: path.to_path_buf(),
        source: io::Error::from_raw_os_error(source as i32),
    }
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LockEntryIdentity {
    volume_serial: u64,
    file_id: [u8; 16],
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowsLockEntryKind {
    Regular,
    Directory,
    ReparsePoint,
}

#[cfg(windows)]
impl WindowsLockEntryKind {
    const fn unsafe_label(self) -> Option<&'static str> {
        match self {
            Self::Regular => None,
            Self::Directory => Some("directory"),
            Self::ReparsePoint => Some("reparse point"),
        }
    }
}

#[cfg(windows)]
#[derive(Debug)]
struct ObservedWindowsLockEntry {
    _file: File,
    identity: LockEntryIdentity,
    kind: WindowsLockEntryKind,
}

#[cfg(windows)]
pub fn acquire_existing_parent_lock(
    parent: &Path,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<ExistingParentLock, ExistingParentLockError> {
    let name =
        NormalLockName::parse(name).ok_or_else(|| ExistingParentLockError::InvalidLockPath {
            name: name.to_os_string(),
        })?;
    let path = parent.join(name.as_os_str());
    let parent_handle = open_existing_parent_windows(parent)?;
    let guard =
        acquire_lock_in_parent_windows(&parent_handle, &name, &path, timeout, poll_interval, true)?;
    Ok(ExistingParentLock {
        _guard: guard,
        path,
    })
}

#[cfg(windows)]
pub fn acquire_existing_parent_lock_bound(
    parent: &impl AsHandle,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<BoundParentLock, ExistingParentLockError> {
    acquire_existing_parent_lock_bound_checked(parent, name, timeout, poll_interval, &|| Ok(()))
}

/// Acquire a retained-parent persistent lock with caller checkpoints throughout
/// contention and after acquisition. Keeps the existing lock entry and budgets.
#[cfg(windows)]
pub fn acquire_existing_parent_lock_bound_checked(
    parent: &impl AsHandle,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<BoundParentLock, ExistingParentLockError> {
    let name =
        NormalLockName::parse(name).ok_or_else(|| ExistingParentLockError::InvalidLockPath {
            name: name.to_os_string(),
        })?;
    let path = PathBuf::from(name.as_os_str());
    validate_parent_handle_windows(parent, &path)?;
    let parent_identity = file_identity(parent.as_handle().as_raw_handle())
        .map_err(|source| existing_io("stat bound persistent lock parent", &path, source))?;
    let guard = acquire_lock_in_parent_windows_checked(
        parent,
        &name,
        &path,
        timeout,
        poll_interval,
        true,
        checkpoint,
    )?;
    let lock = BoundParentLock {
        _guard: guard,
        parent_identity,
    };
    lock.revalidate_bound(parent, name.as_os_str())?;
    Ok(lock)
}

/// Hold an existing persistent entry without creating it or its parent.
/// Absence is an observation; replacement during acquisition is refused.
#[cfg(windows)]
pub fn open_existing_parent_lock_bound(
    parent: &impl AsHandle,
    name: &OsStr,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<Option<BoundParentLock>, ExistingParentLockError> {
    let name =
        NormalLockName::parse(name).ok_or_else(|| ExistingParentLockError::InvalidLockPath {
            name: name.to_os_string(),
        })?;
    let path = PathBuf::from(name.as_os_str());
    validate_parent_handle_windows(parent, &path)?;
    let parent_identity = file_identity(parent.as_handle().as_raw_handle())
        .map_err(|source| existing_io("stat bound persistent lock parent", &path, source))?;
    if observe_lock_entry_windows(parent, &name, &path)?.is_none() {
        return Ok(None);
    }
    let guard =
        acquire_lock_in_parent_windows(parent, &name, &path, timeout, poll_interval, false)?;
    Ok(Some(BoundParentLock {
        _guard: guard,
        parent_identity,
    }))
}

#[cfg(windows)]
fn acquire_lock_in_parent_windows(
    parent: &impl AsHandle,
    name: &NormalLockName,
    path: &Path,
    timeout: Duration,
    poll_interval: Duration,
    allow_create: bool,
) -> Result<WindowsLockGuard, ExistingParentLockError> {
    acquire_lock_in_parent_windows_checked(
        parent,
        name,
        path,
        timeout,
        poll_interval,
        allow_create,
        &|| Ok(()),
    )
}

#[cfg(windows)]
fn acquire_lock_in_parent_windows_checked(
    parent: &impl AsHandle,
    name: &NormalLockName,
    path: &Path,
    timeout: Duration,
    poll_interval: Duration,
    allow_create: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<WindowsLockGuard, ExistingParentLockError> {
    let deadline = Instant::now() + timeout;
    loop {
        authorize_bound_lock(path, checkpoint)?;
        let observed = observe_lock_entry_windows(parent, name, path)?;
        if observed.is_none() && !allow_create {
            return Err(ExistingParentLockError::NamespaceChanged {
                path: path.to_path_buf(),
            });
        }
        let disposition = if allow_create {
            FILE_OPEN_IF
        } else {
            FILE_OPEN
        };
        if let Some(first) = observed
            .as_ref()
            .filter(|entry| entry.kind.unsafe_label().is_some())
        {
            match nt_create_relative(
                parent.as_handle().as_raw_handle(),
                name.as_os_str(),
                GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE,
                disposition,
                FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
            ) {
                Ok(opened) => {
                    let opened = classify_windows_lock_entry(File::from(opened), path)?;
                    run_windows_wrong_kind_replacement_hook();
                    let second = observe_lock_entry_windows(parent, name, path)?;
                    let Some(second) = second else {
                        return Err(ExistingParentLockError::NamespaceChanged {
                            path: path.to_path_buf(),
                        });
                    };
                    if first.identity == opened.identity
                        && first.identity == second.identity
                        && first.kind == opened.kind
                        && first.kind == second.kind
                    {
                        return Err(ExistingParentLockError::UnsafeLockEntry {
                            path: path.to_path_buf(),
                            kind: first
                                .kind
                                .unsafe_label()
                                .expect("wrong-kind observation has an unsafe label"),
                        });
                    }
                    return Err(ExistingParentLockError::NamespaceChanged {
                        path: path.to_path_buf(),
                    });
                }
                Err(_primary_error) => {
                    run_windows_wrong_kind_replacement_hook();
                    let second = observe_lock_entry_windows(parent, name, path)?;
                    let Some(second) = second else {
                        return Err(ExistingParentLockError::NamespaceChanged {
                            path: path.to_path_buf(),
                        });
                    };
                    if first.identity == second.identity && first.kind == second.kind {
                        return Err(ExistingParentLockError::UnsafeLockEntry {
                            path: path.to_path_buf(),
                            kind: first
                                .kind
                                .unsafe_label()
                                .expect("wrong-kind observation has an unsafe label"),
                        });
                    }
                    return Err(ExistingParentLockError::NamespaceChanged {
                        path: path.to_path_buf(),
                    });
                }
            }
        }
        let file = nt_create_relative(
            parent.as_handle().as_raw_handle(),
            name.as_os_str(),
            GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE,
            disposition,
            FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
        )
        .map(File::from)
        .map_err(|source| existing_io("open persistent lock entry", path, source))?;
        validate_lock_entry_windows(&file, path)?;

        match try_lock_exclusive(file) {
            Ok(guard) => {
                run_windows_entry_replacement_hook();
                verify_final_lock_entry_windows(parent, name, guard.file(), path)?;
                authorize_bound_lock(path, checkpoint)?;
                if timeout.is_zero() {
                    return Ok(guard);
                }
                if Instant::now() >= deadline {
                    drop(guard);
                    return Err(timeout_error(path, timeout));
                }
                return Ok(guard);
            }
            Err((file, error)) if windows_contention(&error) => {
                drop(file);
                authorize_bound_lock(path, checkpoint)?;
                wait_or_expire(deadline, poll_interval, path, timeout)?;
            }
            Err((file, source)) => {
                drop(file);
                return Err(existing_io("lock persistent entry", path, source));
            }
        }
    }
}

#[cfg(windows)]
fn observe_lock_entry_windows(
    parent: &impl AsHandle,
    name: &NormalLockName,
    path: &Path,
) -> Result<Option<ObservedWindowsLockEntry>, ExistingParentLockError> {
    let file = match nt_create_relative(
        parent.as_handle().as_raw_handle(),
        name.as_os_str(),
        FILE_READ_ATTRIBUTES | SYNCHRONIZE,
        FILE_OPEN,
        FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
    ) {
        Ok(file) => File::from(file),
        Err(source)
            if matches!(
                source.raw_os_error(),
                Some(code)
                    if code == ERROR_FILE_NOT_FOUND as i32
                        || code == ERROR_PATH_NOT_FOUND as i32
            ) =>
        {
            return Ok(None);
        }
        Err(source) => {
            return Err(existing_io("inspect persistent lock entry", path, source));
        }
    };
    classify_windows_lock_entry(file, path).map(Some)
}

#[cfg(windows)]
fn classify_windows_lock_entry(
    file: File,
    path: &Path,
) -> Result<ObservedWindowsLockEntry, ExistingParentLockError> {
    windows_lock_entry_observation_fault()
        .map_err(|source| existing_io("classify persistent lock entry", path, source))?;
    let attributes = attribute_tag_windows(&file)
        .map_err(|source| existing_io("stat persistent lock entry", path, source))?;
    let kind = if is_reparse_point_windows(attributes) {
        WindowsLockEntryKind::ReparsePoint
    } else if attributes.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        WindowsLockEntryKind::Directory
    } else {
        WindowsLockEntryKind::Regular
    };
    let identity = lock_entry_identity_windows(&file)
        .map_err(|source| existing_io("stat persistent lock entry", path, source))?;
    Ok(ObservedWindowsLockEntry {
        _file: file,
        identity,
        kind,
    })
}

#[cfg(windows)]
fn open_existing_parent_windows(parent: &Path) -> Result<File, ExistingParentLockError> {
    let file = open_windows_path(
        parent,
        FILE_READ_ATTRIBUTES | FILE_LIST_DIRECTORY | FILE_TRAVERSE,
        OPEN_EXISTING,
        FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
    )
    .map_err(|source| match source.raw_os_error() {
        Some(code)
            if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32 =>
        {
            ExistingParentLockError::MissingParent {
                parent: parent.to_path_buf(),
            }
        }
        _ => existing_io("open persistent lock parent", parent, source),
    })?;
    validate_parent_file_windows(&file, parent)?;
    Ok(file)
}

#[cfg(windows)]
fn validate_parent_handle_windows(
    parent: &impl AsHandle,
    diagnostic: &Path,
) -> Result<(), ExistingParentLockError> {
    let attributes = attribute_tag_windows(parent)
        .map_err(|source| existing_io("stat bound persistent lock parent", diagnostic, source))?;
    if attributes.FileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0 {
        return Err(ExistingParentLockError::UnsafeParent {
            parent: diagnostic.to_path_buf(),
            kind: "not a directory",
        });
    }
    if is_reparse_point_windows(attributes) {
        return Err(ExistingParentLockError::UnsafeParent {
            parent: diagnostic.to_path_buf(),
            kind: "reparse point",
        });
    }
    Ok(())
}

#[cfg(windows)]
fn validate_parent_file_windows(file: &File, parent: &Path) -> Result<(), ExistingParentLockError> {
    validate_parent_handle_windows(file, parent)
}

#[cfg(windows)]
fn verify_final_lock_entry_windows(
    parent: &impl AsHandle,
    name: &NormalLockName,
    opened: &File,
    path: &Path,
) -> Result<(), ExistingParentLockError> {
    let opened_identity = lock_entry_identity_windows(opened)
        .map_err(|source| existing_io("stat opened persistent lock entry", path, source))?;
    let named = nt_create_relative(
        parent.as_handle().as_raw_handle(),
        name.as_os_str(),
        GENERIC_READ | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
        FILE_OPEN,
        FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
    )
    .map(File::from)
    .map_err(|source| match source.raw_os_error() {
        Some(code) if code == ERROR_DIRECTORY as i32 => ExistingParentLockError::UnsafeLockEntry {
            path: path.to_path_buf(),
            kind: "directory",
        },
        Some(code)
            if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32 =>
        {
            ExistingParentLockError::NamespaceChanged {
                path: path.to_path_buf(),
            }
        }
        _ => existing_io("open persistent lock entry", path, source),
    })?;
    validate_lock_entry_windows(&named, path)?;
    let named_identity = lock_entry_identity_windows(&named)
        .map_err(|source| existing_io("stat persistent lock entry", path, source))?;
    if crate::windows_lock::force_post_lock_identity_mismatch() || opened_identity != named_identity
    {
        return Err(ExistingParentLockError::NamespaceChanged {
            path: path.to_path_buf(),
        });
    }
    Ok(())
}

#[cfg(windows)]
fn validate_lock_entry_windows(file: &File, path: &Path) -> Result<(), ExistingParentLockError> {
    let attributes = attribute_tag_windows(file)
        .map_err(|source| existing_io("stat persistent lock entry", path, source))?;
    if is_reparse_point_windows(attributes) {
        return Err(ExistingParentLockError::UnsafeLockEntry {
            path: path.to_path_buf(),
            kind: "reparse point",
        });
    }
    if attributes.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        return Err(ExistingParentLockError::UnsafeLockEntry {
            path: path.to_path_buf(),
            kind: "directory",
        });
    }
    Ok(())
}

#[cfg(windows)]
fn lock_entry_identity_windows(file: &impl AsHandle) -> io::Result<LockEntryIdentity> {
    let mut info = windows_sys::Win32::Storage::FileSystem::FILE_ID_INFO::default();
    // SAFETY: `info` is writable for its exact buffer size and `file` is a retained
    // handle valid for GetFileInformationByHandleEx.
    #[allow(unsafe_code)]
    let result = unsafe {
        GetFileInformationByHandleEx(
            file.as_handle().as_raw_handle(),
            FileIdInfo,
            (&mut info as *mut windows_sys::Win32::Storage::FileSystem::FILE_ID_INFO).cast(),
            std::mem::size_of::<windows_sys::Win32::Storage::FileSystem::FILE_ID_INFO>() as u32,
        )
    };
    (result != 0)
        .then_some(LockEntryIdentity {
            volume_serial: info.VolumeSerialNumber,
            file_id: info.FileId.Identifier,
        })
        .ok_or_else(io::Error::last_os_error)
}

#[cfg(windows)]
pub(crate) fn attribute_tag_windows(file: &impl AsHandle) -> io::Result<FILE_ATTRIBUTE_TAG_INFO> {
    let mut info = FILE_ATTRIBUTE_TAG_INFO::default();
    // SAFETY: `info` is writable for its exact buffer size and `file` is a retained
    // handle valid for GetFileInformationByHandleEx.
    #[allow(unsafe_code)]
    let result = unsafe {
        GetFileInformationByHandleEx(
            file.as_handle().as_raw_handle(),
            FileAttributeTagInfo,
            (&mut info as *mut FILE_ATTRIBUTE_TAG_INFO).cast(),
            std::mem::size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
        )
    };
    (result != 0)
        .then_some(info)
        .ok_or_else(io::Error::last_os_error)
}

#[cfg(windows)]
pub(crate) fn is_reparse_point_windows(attributes: FILE_ATTRIBUTE_TAG_INFO) -> bool {
    attributes.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(windows)]
pub(crate) fn open_windows_path(
    path: &Path,
    desired_access: u32,
    disposition: u32,
    flags: u32,
) -> io::Result<File> {
    let mut wide = path.as_os_str().encode_wide().collect::<Vec<_>>();
    if wide.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Windows lock path contains an interior NUL",
        ));
    }
    wide.push(0);
    // SAFETY: `wide` is NUL-terminated and remains live for the duration of CreateFileW;
    // all other values are documented constants for a synchronous file open.
    #[allow(unsafe_code)]
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            desired_access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            disposition,
            flags,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreateFileW returned one owned valid handle and the conversion occurs exactly once.
    #[allow(unsafe_code)]
    Ok(unsafe { File::from_raw_handle(handle) })
}

#[cfg(windows)]
pub fn hold_lock(path: impl AsRef<Path>, options: LockOptions) -> Result<FileLock, LockError> {
    hold_lock_checked(path, options, &|| Ok(()))
}

/// Acquire [`hold_lock`]'s sidecar after `checkpoint` accepts the parent and sidecar creation.
#[cfg(windows)]
pub fn hold_lock_checked(
    path: impl AsRef<Path>,
    options: LockOptions,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, LockError> {
    let path = path.as_ref();
    hold_sidecar_lock_windows(path, options, checkpoint, false)
        .map(|lock| lock.owned_by_this_thread(path))
}

/// Hold a stable sidecar for concurrent readers, excluding generation removal.
#[cfg(windows)]
pub fn hold_shared_lock(
    path: impl AsRef<Path>,
    options: LockOptions,
) -> Result<FileLock, LockError> {
    hold_sidecar_lock_windows(path.as_ref(), options, &|| Ok(()), true)
}

#[cfg(windows)]
fn hold_sidecar_lock_windows(
    path: &Path,
    options: LockOptions,
    checkpoint: &dyn Fn() -> Result<(), String>,
    shared: bool,
) -> Result<FileLock, LockError> {
    let check = || {
        checkpoint()
            .map_err(|detail| io_error(path, io::Error::new(io::ErrorKind::Interrupted, detail)))
    };
    check()?;
    let parent = parent_dir(path);
    let file_name = path.file_name().ok_or_else(|| {
        io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "lock path has no file name"),
        )
    })?;
    if read_only_locks_enabled() {
        return Ok(FileLock::noop(path));
    }
    fs::create_dir_all(parent).map_err(|source| io_error(path, source))?;
    let sidecar = derive_sidecar_path(parent, file_name);
    hold_file_lock_windows(path, options, checkpoint, shared, || {
        open_windows_path(
            &sidecar,
            GENERIC_READ | GENERIC_WRITE,
            OPEN_ALWAYS,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        )
    })
}

#[cfg(windows)]
fn hold_file_lock_windows(
    path: &Path,
    options: LockOptions,
    checkpoint: &dyn Fn() -> Result<(), String>,
    shared: bool,
    open: impl Fn() -> io::Result<File>,
) -> Result<FileLock, LockError> {
    let check = || {
        checkpoint()
            .map_err(|detail| io_error(path, io::Error::new(io::ErrorKind::Interrupted, detail)))
    };
    let deadline = Instant::now() + options.timeout;
    loop {
        check()?;
        let file = open().map_err(|source| io_error(path, source))?;
        let attributes = attribute_tag_windows(&file).map_err(|source| io_error(path, source))?;
        if is_reparse_point_windows(attributes) {
            return Err(io_error(
                path,
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "lock sidecar is a reparse point",
                ),
            ));
        }
        let acquired = if shared {
            try_lock_shared(file)
        } else {
            try_lock_exclusive(file)
        };
        match acquired {
            Ok(guard) => {
                check()?;
                return Ok(FileLock {
                    _ownership: None,
                    _guard: Some(guard),
                    path: path.to_path_buf(),
                });
            }
            Err((file, error)) if windows_contention(&error) => {
                drop(file);
                check()?;
                if Instant::now() >= deadline {
                    return Err(LockError::Timeout(LockTimeout {
                        path: path.to_path_buf(),
                        timeout: options.timeout,
                    }));
                }
                thread::sleep(retry_delay(options.poll_interval));
            }
            Err((file, source)) => {
                drop(file);
                return Err(io_error(path, source));
            }
        }
    }
}

/// Windows retained-parent counterpart of the ordinary shared/exclusive lock.
#[cfg(windows)]
pub fn hold_lock_bound_checked(
    parent: &impl AsHandle,
    name: &OsStr,
    diagnostic_parent: &Path,
    options: LockOptions,
    shared: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, LockError> {
    if NormalLockName::parse(name).is_none() {
        return Err(io_error(
            Path::new(name),
            io::Error::new(io::ErrorKind::InvalidInput, "invalid protected lock name"),
        ));
    }
    let path = diagnostic_parent.join(name);
    if read_only_locks_enabled() {
        checkpoint().map_err(|detail| {
            io_error(&path, io::Error::new(io::ErrorKind::Interrupted, detail))
        })?;
        return Ok(FileLock::noop(&path));
    }
    hold_lock_bound_checked_inner(parent, name, &path, options, shared, checkpoint)
}

#[cfg(windows)]
fn hold_lock_bound_checked_inner(
    parent: &impl AsHandle,
    name: &OsStr,
    path: &Path,
    options: LockOptions,
    shared: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, LockError> {
    if NormalLockName::parse(name).is_none() {
        return Err(io_error(
            Path::new(name),
            io::Error::new(io::ErrorKind::InvalidInput, "invalid protected lock name"),
        ));
    }
    let sidecar = derive_sidecar_path(Path::new(""), name);
    hold_file_lock_windows(path, options, checkpoint, shared, || {
        nt_create_relative(
            parent.as_handle().as_raw_handle(),
            sidecar.as_os_str(),
            GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE,
            FILE_OPEN_IF,
            FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
        )
        .map(File::from)
    })
}

/// Ordinary exclusive sidecar with the same retained native guard and parent
/// capability required by Windows bound atomic replacement.
#[cfg(windows)]
pub fn hold_exclusive_parent_lock_bound_checked(
    parent: &impl AsHandle,
    name: &OsStr,
    diagnostic_parent: &Path,
    options: LockOptions,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<BoundParentLock, LockError> {
    let path = diagnostic_parent.join(name);
    validate_parent_handle_windows(parent, &path)
        .map_err(|e| io_error(&path, io::Error::other(e)))?;
    let parent_identity =
        file_identity(parent.as_handle().as_raw_handle()).map_err(|e| io_error(&path, e))?;
    let guard = hold_lock_bound_checked_inner(parent, name, &path, options, false, checkpoint)?;
    let lock = BoundParentLock {
        _guard: guard
            ._guard
            .expect("exclusive parent lock holds a native guard"),
        parent_identity,
    };
    let sidecar = derive_sidecar_path(Path::new(""), name);
    lock.revalidate_bound(parent, sidecar.as_os_str())
        .map_err(|e| io_error(&path, io::Error::other(e)))?;
    checkpoint().map_err(|e| io_error(&path, io::Error::other(e)))?;
    Ok(lock)
}

/// Reports whether another holder excludes a shared lock on `path`'s sidecar.
/// A shared holder reads as absent; [`lock_is_held_by_any`] sees every holder.
#[cfg(windows)]
pub fn lock_is_held(path: impl AsRef<Path>) -> Result<bool, LockError> {
    probe_sidecar_windows(path.as_ref(), false)
}

/// Reports whether any holder, shared or exclusive, currently holds `path`'s
/// sidecar lock, probing with a non-blocking exclusive try on every platform.
/// This probe never creates the sidecar; a missing sidecar means no lock is held.
/// Two overlapping probes can make one of them read the lock as held.
#[cfg(windows)]
pub fn lock_is_held_by_any(path: impl AsRef<Path>) -> Result<bool, LockError> {
    probe_sidecar_windows(path.as_ref(), true)
}

#[cfg(windows)]
fn probe_sidecar_windows(path: &Path, exclusive: bool) -> Result<bool, LockError> {
    let parent = parent_dir(path);
    let file_name = path.file_name().ok_or_else(|| {
        io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "lock path has no file name"),
        )
    })?;
    let sidecar = derive_sidecar_path(parent, file_name);
    let file = match open_windows_path(
        &sidecar,
        GENERIC_READ,
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
    ) {
        Ok(file) => file,
        Err(source)
            if matches!(
                source.raw_os_error(),
                Some(code) if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32
            ) =>
        {
            return Ok(false);
        }
        Err(source) => return Err(io_error(path, source)),
    };
    let attributes = attribute_tag_windows(&file).map_err(|source| io_error(path, source))?;
    if is_reparse_point_windows(attributes) {
        return Err(io_error(
            path,
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "lock sidecar is a reparse point",
            ),
        ));
    }
    let probe = if exclusive {
        try_lock_exclusive(file)
    } else {
        try_lock_shared(file)
    };
    match probe {
        Ok(guard) => {
            drop(guard);
            Ok(false)
        }
        Err((file, error)) if windows_contention(&error) => {
            drop(file);
            Ok(true)
        }
        Err((file, source)) => {
            drop(file);
            Err(io_error(path, source))
        }
    }
}

/// Hold the existing authority sidecar without creating directories or files.
#[cfg(windows)]
pub fn hold_existing_lock(
    path: impl AsRef<Path>,
    options: LockOptions,
) -> Result<Option<FileLock>, LockError> {
    let path = path.as_ref();
    let file_name = path.file_name().ok_or_else(|| {
        io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "lock path has no file name"),
        )
    })?;
    let sidecar = derive_sidecar_path(parent_dir(path), file_name);
    let deadline = Instant::now() + options.timeout;
    loop {
        let file = match open_windows_path(
            &sidecar,
            GENERIC_READ,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        ) {
            Ok(file) => file,
            Err(source) if matches!(source.raw_os_error(), Some(code) if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32) =>
            {
                return Ok(None);
            }
            Err(source) => return Err(io_error(path, source)),
        };
        let attributes = attribute_tag_windows(&file).map_err(|source| io_error(path, source))?;
        if is_reparse_point_windows(attributes) {
            return Err(io_error(
                path,
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "lock sidecar is a reparse point",
                ),
            ));
        }
        match try_lock_exclusive(file) {
            Ok(guard) => {
                return Ok(Some(FileLock {
                    _ownership: None,
                    _guard: Some(guard),
                    path: path.to_path_buf(),
                }));
            }
            Err((file, error)) if windows_contention(&error) => {
                drop(file);
                if Instant::now() >= deadline {
                    return Err(LockError::Timeout(LockTimeout {
                        path: path.to_path_buf(),
                        timeout: options.timeout,
                    }));
                }
                thread::sleep(retry_delay(options.poll_interval));
            }
            Err((file, source)) => {
                drop(file);
                return Err(io_error(path, source));
            }
        }
    }
}

#[cfg(windows)]
fn existing_io(operation: &'static str, path: &Path, source: io::Error) -> ExistingParentLockError {
    ExistingParentLockError::Io {
        operation,
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(unix)]
const AFTER_PARENT_INSPECTION: usize = 0;
#[cfg(unix)]
const AFTER_LOCK_FLOCK: usize = 1;
#[cfg(unix)]
const BEFORE_ORDINARY_BOUND_LOCK_OPEN: usize = 2;
#[cfg(unix)]
const AFTER_LOCK_MODE_REPAIR: usize = 3;

#[cfg(all(test, unix))]
type RaceHooks = [Option<fn()>; 4];

#[cfg(all(test, unix))]
thread_local! {
    static RACE_HOOKS: std::cell::Cell<RaceHooks> =
        const { std::cell::Cell::new([None; 4]) };
}

#[cfg(all(test, unix))]
fn run_race_hook(point: usize) {
    if let Some(callback) = RACE_HOOKS.with(|hooks| hooks.get()[point]) {
        callback();
    }
}

#[cfg(all(unix, not(test)))]
fn run_race_hook(_point: usize) {}

#[cfg(all(test, unix))]
struct RaceHook(usize);

#[cfg(all(test, unix))]
impl RaceHook {
    fn install(point: usize, callback: fn()) -> Self {
        RACE_HOOKS.with(|hooks| {
            let mut values = hooks.get();
            assert!(values[point].is_none());
            values[point] = Some(callback);
            hooks.set(values);
        });
        Self(point)
    }
}

#[cfg(all(test, unix))]
impl Drop for RaceHook {
    fn drop(&mut self) {
        RACE_HOOKS.with(|hooks| {
            let mut values = hooks.get();
            values[self.0] = None;
            hooks.set(values);
        });
    }
}

fn retry_delay(poll_interval: Duration) -> Duration {
    let sleep_max = if poll_interval.is_zero() {
        DEFAULT_LOCK_POLL_INTERVAL
    } else {
        poll_interval.min(DEFAULT_LOCK_POLL_INTERVAL)
    };
    let sleep_min = Duration::from_millis(10).min(sleep_max);
    if sleep_min >= sleep_max {
        return sleep_max;
    }
    let span = sleep_max - sleep_min;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let entropy = now ^ u128::from(std::process::id());
    let offset = entropy % (span.as_nanos() + 1);
    sleep_min + Duration::from_nanos(offset as u64)
}

fn parent_dir(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn io_error(path: &Path, source: io::Error) -> LockError {
    LockError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Hold the daily location admission lock.
///
/// The protected path is `journal/health/daily-location-admission`. The flock
/// sidecar is that name plus `.lock`. One writer of location input holds this
/// before its own file lock.
#[cfg(any(unix, windows))]
pub fn hold_daily_location_admission(journal: &Path) -> Result<FileLock, LockError> {
    hold_lock(
        daily_location_admission_path(journal),
        LockOptions::default(),
    )
}

/// The maintained protected path, shared by pathname and retained-root callers.
pub fn daily_location_admission_path(journal: &Path) -> PathBuf {
    journal.join("health").join("daily-location-admission")
}

#[cfg(all(test, unix))]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::fs;
    use std::io;
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::time::Duration;

    use super::*;
    use crate::test_support::TempDir;

    thread_local! {
        static PARENT_SWAP: RefCell<Option<(PathBuf, PathBuf)>> = const { RefCell::new(None) };
        static ENTRY_REPLACEMENT: RefCell<Option<(PathBuf, PathBuf)>> = const { RefCell::new(None) };
    }

    #[derive(Debug, PartialEq, Eq)]
    struct EntrySnapshot {
        kind: &'static str,
        mode: u32,
        identity: LockEntryIdentity,
        bytes: Vec<u8>,
    }

    fn snapshot(path: &Path) -> EntrySnapshot {
        let status = fs::symlink_metadata(path).unwrap();
        let kind = if status.file_type().is_symlink() {
            "symlink"
        } else if status.is_dir() {
            "directory"
        } else {
            "regular file"
        };
        EntrySnapshot {
            kind,
            mode: status.permissions().mode() & 0o7777,
            identity: LockEntryIdentity {
                device: std::os::unix::fs::MetadataExt::dev(&status) as nix::libc::dev_t,
                inode: std::os::unix::fs::MetadataExt::ino(&status) as nix::libc::ino_t,
            },
            bytes: if status.is_file() {
                fs::read(path).unwrap()
            } else {
                Vec::new()
            },
        }
    }

    fn acquire(
        parent: &Path,
        name: &OsStr,
        timeout: Duration,
    ) -> Result<ExistingParentLock, ExistingParentLockError> {
        acquire_existing_parent_lock(parent, name, timeout, Duration::from_millis(10))
    }

    fn swap_parent_hook() {
        PARENT_SWAP.with(|state| {
            let (parent, replacement) = state.borrow_mut().take().unwrap();
            fs::rename(&parent, parent.with_file_name("old-parent")).unwrap();
            fs::rename(replacement, parent).unwrap();
        });
    }

    fn replace_entry_hook() {
        ENTRY_REPLACEMENT.with(|state| {
            let (entry, replacement) = state.borrow_mut().take().unwrap();
            fs::remove_file(&entry).unwrap();
            fs::rename(replacement, entry).unwrap();
        });
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn retained_existing_acquisition_keeps_actual_guard_on_post_flock_refusal() {
        fn deny_parent_search() {
            ENTRY_REPLACEMENT.with(|state| {
                let (_, parent) = state.borrow_mut().take().unwrap();
                fs::set_permissions(parent, fs::Permissions::from_mode(0o000)).unwrap();
            });
        }
        let temp = tempfile::tempdir().unwrap();
        let parent = File::open(temp.path()).unwrap();
        drop(
            acquire_existing_parent_lock_bound(
                &parent,
                OsStr::new("lock"),
                Duration::ZERO,
                Duration::ZERO,
            )
            .unwrap(),
        );
        ENTRY_REPLACEMENT.with(|state| {
            *state.borrow_mut() = Some((temp.path().join("lock"), temp.path().into()))
        });
        let hook = RaceHook::install(AFTER_LOCK_FLOCK, deny_parent_search);
        let failure = open_existing_parent_lock_retained(
            &parent,
            OsStr::new("lock"),
            Duration::ZERO,
            Duration::ZERO,
        )
        .err()
        .unwrap();
        drop(hook);
        fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700)).unwrap();
        assert!(failure.guard.is_some());
        assert!(matches!(failure.error, ExistingParentLockError::Io { .. }));
        assert!(matches!(
            open_existing_parent_lock_bound(
                &parent,
                OsStr::new("lock"),
                Duration::ZERO,
                Duration::ZERO
            ),
            Err(ExistingParentLockError::Timeout(_))
        ));
        drop(failure);
        assert!(
            open_existing_parent_lock_bound(
                &parent,
                OsStr::new("lock"),
                Duration::ZERO,
                Duration::ZERO
            )
            .unwrap()
            .is_some()
        );
    }

    #[test]
    fn lock_sidecar_symlink_is_refused_without_opening_its_target() {
        let temporary = TempDir::new();
        let protected = temporary.path().join("health-dedupe.sqlite");
        let outside = temporary.path().join("outside");
        fs::write(&outside, b"outside-owner-sentinel").unwrap();
        symlink(&outside, temporary.path().join("health-dedupe.sqlite.lock")).unwrap();

        assert!(hold_lock(&protected, LockOptions::default()).is_err());
        assert_eq!(fs::read(outside).unwrap(), b"outside-owner-sentinel");
    }

    #[test]
    fn timeout_reports_the_protected_path_and_timeout() {
        let temporary = TempDir::new();
        let path = temporary.path().join("config.json");
        let _first = hold_lock(&path, LockOptions::default()).unwrap();
        let options = LockOptions {
            timeout: Duration::from_millis(50),
            ..LockOptions::default()
        };

        let error = hold_lock(&path, options).unwrap_err();
        match error {
            LockError::Timeout(timeout) => {
                assert_eq!(timeout.path, path);
                assert_eq!(timeout.timeout, Duration::from_millis(50));
            }
            LockError::Io { .. } => panic!("expected timeout"),
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn daily_location_admission_lock_times_out_on_its_sidecar() {
        let temporary = TempDir::new();
        let protected = temporary
            .path()
            .join("health")
            .join("daily-location-admission");
        let first = hold_daily_location_admission(temporary.path()).unwrap();
        assert_eq!(first.path(), protected);
        assert!(
            protected
                .with_file_name("daily-location-admission.lock")
                .exists()
        );
        let options = LockOptions {
            timeout: Duration::from_millis(50),
            ..LockOptions::default()
        };
        let error = hold_lock(&protected, options).unwrap_err();
        match error {
            LockError::Timeout(timeout) => {
                assert_eq!(timeout.path, protected);
                assert_eq!(timeout.timeout, Duration::from_millis(50));
            }
            LockError::Io { .. } => panic!("expected timeout"),
        }
    }

    #[test]
    fn existing_parent_lock_persists_at_0600_with_a_stable_inode() {
        let temporary = TempDir::new();
        let parent = temporary.path().join("locks");
        fs::create_dir(&parent).unwrap();
        let first = acquire(&parent, OsStr::new("state.lock"), Duration::from_secs(1)).unwrap();
        assert_eq!(first.path(), parent.join("state.lock"));
        assert!(!parent.join("state.lock.lock").exists());
        let entry = parent.join("state.lock");
        let identity = snapshot(&entry).identity;
        drop(first);
        assert_eq!(snapshot(&entry).mode, 0o600);
        let second = acquire(&parent, OsStr::new("state.lock"), Duration::from_secs(1)).unwrap();
        assert_eq!(snapshot(&entry).identity, identity);
        drop(second);
        assert_eq!(snapshot(&entry).identity, identity);
    }

    #[test]
    fn existing_parent_lock_refusals_do_not_mutate_entries() {
        let temporary = TempDir::new();
        let parent = temporary.path().join("parent");
        fs::create_dir(&parent).unwrap();
        for name in [
            OsStr::new(""),
            OsStr::new("/"),
            OsStr::new("."),
            OsStr::new(".."),
        ] {
            assert!(matches!(
                acquire(&parent, name, Duration::ZERO),
                Err(ExistingParentLockError::InvalidLockPath { .. })
            ));
            assert_eq!(fs::read_dir(&parent).unwrap().count(), 0);
        }
        assert!(matches!(
            acquire(&parent.join("missing"), OsStr::new("lock"), Duration::ZERO),
            Err(ExistingParentLockError::MissingParent { .. })
        ));
        let ordinary_parent = temporary.path().join("ordinary-parent");
        fs::write(&ordinary_parent, b"keep").unwrap();
        let before = snapshot(&ordinary_parent);
        assert!(matches!(
            acquire(&ordinary_parent, OsStr::new("lock"), Duration::ZERO),
            Err(ExistingParentLockError::UnsafeParent {
                kind: "regular file",
                ..
            })
        ));
        assert_eq!(snapshot(&ordinary_parent), before);
        let linked_parent = temporary.path().join("linked-parent");
        symlink(&parent, &linked_parent).unwrap();
        assert!(matches!(
            acquire(&linked_parent, OsStr::new("lock"), Duration::ZERO),
            Err(ExistingParentLockError::UnsafeParent {
                kind: "symlink",
                ..
            })
        ));
        for (name, directory) in [("directory", true), ("link", false)] {
            let entry = parent.join(name);
            if directory {
                fs::create_dir(&entry).unwrap();
            } else {
                symlink(&ordinary_parent, &entry).unwrap();
            }
            let before = snapshot(&entry);
            assert!(matches!(
                acquire(&parent, OsStr::new(name), Duration::ZERO),
                Err(ExistingParentLockError::UnsafeLockEntry { .. })
            ));
            assert_eq!(snapshot(&entry), before);
        }
        let nul = OsString::from_vec(b"nul\0lock".to_vec());
        // nix translates an interior NUL in an otherwise normal component to EINVAL.
        assert!(matches!(
            acquire(&parent, &nul, Duration::ZERO),
            Err(ExistingParentLockError::Io { .. })
        ));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn private_lock_repairs_readable_entries_and_rechecks() {
        let temp = TempDir::new();
        let path = temp.path().join("private.lock");
        fs::write(&path, b"preserve").unwrap();
        let before = snapshot(&path);
        let parent = File::open(temp.path()).unwrap();
        for mode in [0o644, 0o777, 0o400] {
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
            let lock = acquire_existing_parent_lock_bound(
                &parent,
                OsStr::new("private.lock"),
                Duration::ZERO,
                Duration::ZERO,
            )
            .unwrap();
            lock.revalidate_bound(&parent, OsStr::new("private.lock"))
                .unwrap();
            assert_eq!(snapshot(&path).mode, 0o600);
            assert_eq!(snapshot(&path).identity, before.identity);
            assert_eq!(snapshot(&path).bytes, before.bytes);
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn private_lock_accepts_mount_modes_and_refuses_failed_repair() {
        thread_local! { static CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                LOCK_MODE_REPAIR.with(|slot| slot.set(None));
            }
        }
        let _reset = Reset;
        let temp = TempDir::new();
        let path = temp.path().join("fixed.lock");
        fs::write(&path, b"preserve").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o777)).unwrap();
        let before = snapshot(&path);
        let parent = File::open(temp.path()).unwrap();
        LOCK_MODE_REPAIR.with(|slot| {
            slot.set(Some(|_| {
                CALLS.with(|calls| calls.set(calls.get() + 1));
                Ok(())
            }))
        });
        let lock = acquire_existing_parent_lock_bound(
            &parent,
            OsStr::new("fixed.lock"),
            Duration::ZERO,
            Duration::ZERO,
        )
        .unwrap();
        lock.revalidate_bound(&parent, OsStr::new("fixed.lock"))
            .unwrap();
        lock.revalidate_bound(&parent, OsStr::new("fixed.lock"))
            .unwrap();
        assert_eq!(CALLS.with(|calls| calls.get()), 4);
        assert_eq!(snapshot(&path), before);
        LOCK_MODE_REPAIR.with(|slot| {
            slot.set(Some(|_| {
                CALLS.with(|calls| calls.set(calls.get() + 1));
                Err(io::Error::from(io::ErrorKind::PermissionDenied))
            }))
        });
        assert!(matches!(
            lock.revalidate_bound(&parent, OsStr::new("fixed.lock")),
            Err(ExistingParentLockError::Io { .. })
        ));
        drop(lock);
        assert!(matches!(
            acquire(temp.path(), OsStr::new("fixed.lock"), Duration::ZERO),
            Err(ExistingParentLockError::Io { .. })
        ));
        assert_eq!(CALLS.with(|calls| calls.get()), 6);
        assert_eq!(snapshot(&path), before);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn private_lock_repair_never_changes_a_replacement_entry() {
        for point in [AFTER_LOCK_FLOCK, AFTER_LOCK_MODE_REPAIR] {
            let temp = TempDir::new();
            let entry = temp.path().join("lock");
            let staged = temp.path().join("replacement");
            fs::write(&entry, b"old").unwrap();
            fs::write(&staged, b"replacement").unwrap();
            fs::set_permissions(&entry, fs::Permissions::from_mode(0o644)).unwrap();
            fs::set_permissions(&staged, fs::Permissions::from_mode(0o644)).unwrap();
            let expected = snapshot(&staged);
            ENTRY_REPLACEMENT.with(|state| state.replace(Some((entry, staged))));
            let _hook = RaceHook::install(point, replace_entry_hook);
            assert!(matches!(
                acquire(temp.path(), OsStr::new("lock"), Duration::ZERO),
                Err(ExistingParentLockError::NamespaceChanged { .. })
            ));
            assert_eq!(snapshot(&temp.path().join("lock")), expected);
        }
    }

    #[test]
    fn existing_parent_lock_detects_parent_and_entry_replacement() {
        let temporary = TempDir::new();
        let root = temporary.path().join("root");
        let parent = root.join("parent");
        let replacement = root.join("replacement");
        fs::create_dir_all(&parent).unwrap();
        fs::create_dir(&replacement).unwrap();
        fs::write(parent.join("original"), b"original").unwrap();
        fs::write(replacement.join("replacement"), b"replacement").unwrap();
        PARENT_SWAP.with(|state| state.replace(Some((parent.clone(), replacement))));
        let _hook = RaceHook::install(AFTER_PARENT_INSPECTION, swap_parent_hook);
        assert!(matches!(
            acquire(&parent, OsStr::new("lock"), Duration::ZERO),
            Err(ExistingParentLockError::ParentChanged { .. })
        ));
        assert_eq!(
            fs::read(root.join("old-parent/original")).unwrap(),
            b"original"
        );
        assert_eq!(
            fs::read(parent.join("replacement")).unwrap(),
            b"replacement"
        );
        drop(_hook);
        let entry = parent.join("lock");
        let staged = parent.join("staged");
        fs::write(&entry, b"old").unwrap();
        fs::write(&staged, b"new").unwrap();
        fs::set_permissions(&entry, fs::Permissions::from_mode(0o600)).unwrap();
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o600)).unwrap();
        let expected = snapshot(&staged);
        ENTRY_REPLACEMENT.with(|state| state.replace(Some((entry.clone(), staged))));
        let _hook = RaceHook::install(AFTER_LOCK_FLOCK, replace_entry_hook);
        assert!(matches!(
            acquire(&parent, OsStr::new("lock"), Duration::from_secs(1)),
            Err(ExistingParentLockError::NamespaceChanged { .. })
        ));
        assert_eq!(snapshot(&entry), expected);
    }

    #[test]
    fn existing_parent_lock_namespace_race_beats_coincident_timeout() {
        let temporary = TempDir::new();
        let parent = temporary.path().join("locks");
        fs::create_dir(&parent).unwrap();
        let entry = parent.join("lock");
        let staged = parent.join("staged");
        fs::write(&entry, b"old").unwrap();
        fs::write(&staged, b"new").unwrap();
        fs::set_permissions(&entry, fs::Permissions::from_mode(0o600)).unwrap();
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o600)).unwrap();
        ENTRY_REPLACEMENT.with(|state| state.replace(Some((entry, staged))));
        let _hook = RaceHook::install(AFTER_LOCK_FLOCK, replace_entry_hook);
        let error = acquire(&parent, OsStr::new("lock"), Duration::ZERO).unwrap_err();
        assert!(matches!(
            &error,
            ExistingParentLockError::NamespaceChanged { .. }
        ));
        assert!(!matches!(&error, ExistingParentLockError::Timeout(_)));
    }

    #[test]
    fn existing_parent_lock_matching_identity_succeeds_at_zero_timeout() {
        let temporary = TempDir::new();
        let parent = temporary.path().join("locks");
        fs::create_dir(&parent).unwrap();
        let entry = parent.join("lock");
        fs::write(&entry, b"lock").unwrap();
        fs::set_permissions(&entry, fs::Permissions::from_mode(0o600)).unwrap();
        let _lock = acquire(&parent, OsStr::new("lock"), Duration::ZERO).unwrap();
    }

    #[test]
    fn existing_parent_lock_contended_at_zero_timeout_does_not_poll() {
        let temporary = TempDir::new();
        let parent = temporary.path().join("locks");
        fs::create_dir(&parent).unwrap();
        let parent_fd = nix::fcntl::openat(
            nix::fcntl::AT_FDCWD,
            &parent,
            super::PARENT_OPEN_FLAGS,
            nix::sys::stat::Mode::empty(),
        )
        .unwrap();
        let _held = acquire_existing_parent_lock_bound(
            &parent_fd,
            OsStr::new("lock"),
            Duration::from_secs(1),
            Duration::from_secs(1),
        )
        .unwrap();

        let started = Instant::now();
        let error = acquire_existing_parent_lock_bound(
            &parent_fd,
            OsStr::new("lock"),
            Duration::ZERO,
            Duration::from_secs(1),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            ExistingParentLockError::Timeout(LockTimeout { timeout, .. })
                if timeout == Duration::ZERO
        ));
        assert!(started.elapsed() < Duration::from_millis(500));
    }

    #[cfg(target_os = "linux")]
    const FF: &[u8] = b"seg-\xff";
    #[cfg(target_os = "linux")]
    const FE: &[u8] = b"seg-\xfe";
    #[cfg(target_os = "linux")]
    const TWIN: &[u8] = b"seg-\xef\xbf\xbd";
    #[cfg(target_os = "linux")]
    const FF_LOCK: &[u8] = b"seg-\xff.lock";
    #[cfg(target_os = "linux")]
    const FE_LOCK: &[u8] = b"seg-\xfe.lock";
    #[cfg(target_os = "linux")]
    const TWIN_LOCK: &[u8] = b"seg-\xef\xbf\xbd.lock";

    #[cfg(target_os = "linux")]
    fn os_path(dir: &Path, bytes: &[u8]) -> PathBuf {
        dir.join(OsString::from_vec(bytes.to_vec()))
    }

    fn dir_entries(dir: &Path) -> BTreeSet<OsString> {
        fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect()
    }

    fn is_name_too_long(error: &io::Error) -> bool {
        error.raw_os_error() == Some(Errno::ENAMETOOLONG as i32)
    }

    fn try_create_len(dir: &Path, len: usize) -> io::Result<()> {
        let path = dir.join(OsString::from_vec(vec![b'x'; len]));
        fs::File::create(path).map(drop)
    }

    fn filesystem_name_max(dir: &Path) -> usize {
        fs::create_dir_all(dir).unwrap();
        let mut lo = 1usize;
        let mut hi = 2usize;
        loop {
            match try_create_len(dir, hi) {
                Ok(()) => {
                    lo = hi;
                    hi = hi.saturating_mul(2);
                    assert!(hi <= 8192, "NAME_MAX probe exceeded 8192");
                }
                Err(error) if is_name_too_long(&error) => break,
                Err(error) => panic!("unexpected NAME_MAX probe error at {hi}: {error}"),
            }
        }
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            match try_create_len(dir, mid) {
                Ok(()) => lo = mid,
                Err(error) if is_name_too_long(&error) => hi = mid,
                Err(error) => panic!("unexpected NAME_MAX probe error at {mid}: {error}"),
            }
        }
        lo
    }

    fn short_lock_options() -> LockOptions {
        LockOptions {
            timeout: Duration::from_millis(50),
            ..LockOptions::default()
        }
    }

    fn layout() -> (TempDir, PathBuf, PathBuf) {
        let temporary = TempDir::new();
        let probe = temporary.path().join("probe");
        let locks = temporary.path().join("locks");
        fs::create_dir(&locks).unwrap();
        (temporary, probe, locks)
    }

    #[test]
    fn utf8_name_takes_a_single_exclusive_sidecar() {
        let (_temporary, _probe, locks) = layout();
        let path = locks.join("health.sqlite");
        let first = hold_lock(&path, LockOptions::default()).unwrap();
        assert_eq!(
            dir_entries(&locks),
            BTreeSet::from([OsString::from("health.sqlite.lock")])
        );
        assert!(lock_is_held(&path).unwrap());
        match hold_lock(&path, short_lock_options()) {
            Err(LockError::Timeout(_)) => {}
            other => panic!("expected timeout, got {other:?}"),
        }
        drop(first);
        assert!(!lock_is_held(&path).unwrap());
        assert_eq!(
            dir_entries(&locks),
            BTreeSet::from([OsString::from("health.sqlite.lock")])
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn invalid_name_and_its_lossy_twin_lock_independently() {
        let (_temporary, _probe, locks) = layout();
        let ff = os_path(&locks, FF);
        let twin = os_path(&locks, TWIN);
        let ff_lock = hold_lock(&ff, LockOptions::default()).unwrap();
        let twin_lock = hold_lock(&twin, LockOptions::default()).unwrap();
        assert!(lock_is_held(&ff).unwrap());
        assert!(lock_is_held(&twin).unwrap());
        assert_eq!(
            dir_entries(&locks),
            BTreeSet::from([
                OsString::from_vec(FF_LOCK.to_vec()),
                OsString::from_vec(TWIN_LOCK.to_vec()),
            ])
        );
        drop(ff_lock);
        drop(twin_lock);
        assert!(!lock_is_held(&ff).unwrap());
        assert!(!lock_is_held(&twin).unwrap());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn invalid_utf8_collisions_are_independent_and_same_name_contends() {
        let (_temporary, _probe, locks) = layout();
        let ff = os_path(&locks, FF);
        let fe = os_path(&locks, FE);
        let ff_lock = hold_lock(&ff, LockOptions::default()).unwrap();
        let fe_lock = hold_lock(&fe, LockOptions::default()).unwrap();
        let entries = dir_entries(&locks);
        assert_eq!(
            entries,
            BTreeSet::from([
                OsString::from_vec(FF_LOCK.to_vec()),
                OsString::from_vec(FE_LOCK.to_vec()),
            ])
        );
        assert!(!entries.contains(&OsString::from_vec(TWIN_LOCK.to_vec())));
        assert!(lock_is_held(&ff).unwrap());
        assert!(lock_is_held(&fe).unwrap());
        match hold_lock(&ff, short_lock_options()) {
            Err(LockError::Timeout(_)) => {}
            other => panic!("expected same-name timeout, got {other:?}"),
        }
        drop(ff_lock);
        drop(fe_lock);
        assert!(!lock_is_held(&ff).unwrap());
        assert!(!lock_is_held(&fe).unwrap());
    }

    #[test]
    fn sidecar_at_name_max_holds_and_one_byte_over_is_io() {
        let (_temporary, probe, locks) = layout();
        let name_max = filesystem_name_max(&probe);
        let fit_name = "a".repeat(name_max.saturating_sub(5));
        let fit_path = locks.join(&fit_name);
        let fit_sidecar = derive_sidecar_path(parent_dir(&fit_path), fit_path.file_name().unwrap());
        assert_eq!(
            fit_sidecar.file_name().unwrap().as_encoded_bytes().len(),
            name_max
        );
        let held = hold_lock(&fit_path, LockOptions::default()).unwrap();
        assert!(lock_is_held(&fit_path).unwrap());
        drop(held);
        assert!(!lock_is_held(&fit_path).unwrap());
        let after_fit = dir_entries(&locks);

        let over_path = locks.join("b".repeat(name_max.saturating_sub(4)));
        match hold_lock(&over_path, LockOptions::default()) {
            Err(LockError::Io { path, source }) => {
                assert_eq!(path, over_path);
                assert_eq!(source.raw_os_error(), Some(Errno::ENAMETOOLONG as i32));
            }
            other => panic!("expected Io ENAMETOOLONG, got {other:?}"),
        }
        match lock_is_held(&over_path) {
            Err(LockError::Io { path, source }) => {
                assert_eq!(path, over_path);
                assert_eq!(source.raw_os_error(), Some(Errno::ENAMETOOLONG as i32));
            }
            other => panic!("expected Io ENAMETOOLONG, got {other:?}"),
        }
        assert_eq!(dir_entries(&locks), after_fit);
    }

    #[test]
    fn probe_does_not_create_sidecar_and_inode_survives_reacquire() {
        let (_temporary, _probe, locks) = layout();
        let path = locks.join("state.json");
        assert!(!lock_is_held(&path).unwrap());
        assert!(dir_entries(&locks).is_empty());
        let first = hold_lock(&path, LockOptions::default()).unwrap();
        let sidecar = locks.join("state.json.lock");
        let held = fs::File::open(&sidecar).unwrap();
        drop(first);
        let _second = hold_lock(&path, LockOptions::default()).unwrap();
        // The held fd pins the original inode, so a recycled number cannot match.
        let held_meta = held.metadata().unwrap();
        assert_eq!(
            LockEntryIdentity {
                device: std::os::unix::fs::MetadataExt::dev(&held_meta) as nix::libc::dev_t,
                inode: std::os::unix::fs::MetadataExt::ino(&held_meta) as nix::libc::ino_t,
            },
            snapshot(&sidecar).identity
        );
    }

    #[test]
    fn acquire_existing_parent_lock_bound_holds_without_a_path() {
        let temporary = TempDir::new();
        let parent = temporary.path().join("locks");
        fs::create_dir(&parent).unwrap();
        let parent_fd = nix::fcntl::openat(
            nix::fcntl::AT_FDCWD,
            &parent,
            super::PARENT_OPEN_FLAGS,
            nix::sys::stat::Mode::empty(),
        )
        .unwrap();
        let first = acquire_existing_parent_lock_bound(
            &parent_fd,
            OsStr::new("state.lock"),
            Duration::from_secs(1),
            Duration::from_millis(10),
        )
        .unwrap();
        let entry = parent.join("state.lock");
        assert!(entry.exists());
        assert_eq!(snapshot(&entry).mode, 0o600);
        let contended = acquire_existing_parent_lock_bound(
            &parent_fd,
            OsStr::new("state.lock"),
            Duration::from_millis(50),
            Duration::from_millis(10),
        );
        assert!(matches!(
            contended,
            Err(ExistingParentLockError::Timeout(_))
        ));
        drop(first);
        let _second = acquire_existing_parent_lock_bound(
            &parent_fd,
            OsStr::new("state.lock"),
            Duration::from_secs(1),
            Duration::from_millis(10),
        )
        .unwrap();
        assert_eq!(snapshot(&entry).mode, 0o600);
    }
}

#[cfg(unix)]
#[cfg(all(test, feature = "full-tests"))]
#[path = "locking_ordinary_bound_tests.rs"]
mod ordinary_bound_parent_lock_tests;

#[cfg(all(test, unix, feature = "full-tests"))]
mod shared_sidecar_tests {
    use super::*;

    #[test]
    fn shared_readers_coexist_and_exclude_an_exclusive_publisher() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("models");
        let options = LockOptions {
            timeout: Duration::ZERO,
            ..LockOptions::default()
        };
        let first = hold_shared_lock(&path, options).unwrap();
        let second = hold_shared_lock(&path, options).unwrap();
        assert!(lock_is_held(&path).unwrap());
        assert!(matches!(
            hold_lock(&path, options),
            Err(LockError::Timeout(_))
        ));
        drop(first);
        assert!(matches!(
            hold_lock(&path, options),
            Err(LockError::Timeout(_))
        ));
        drop(second);
        let publication = hold_lock(&path, options).unwrap();
        assert!(matches!(
            hold_shared_lock(&path, options),
            Err(LockError::Timeout(_))
        ));
        drop(publication);
        assert!(!lock_is_held(&path).unwrap());
        assert!(hold_shared_lock(&path, options).is_ok());
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod existing_read_lock_tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn existing_read_lock_creates_nothing_and_excludes_the_authority_writer() {
        let temporary = TempDir::new();
        let protected = temporary.path().join("absent").join("identity");
        assert!(
            hold_existing_lock(&protected, LockOptions::default())
                .unwrap()
                .is_none()
        );
        assert!(fs::read_dir(temporary.path()).unwrap().next().is_none());
        let immediate = LockOptions {
            timeout: Duration::ZERO,
            ..LockOptions::default()
        };
        let writer = hold_lock(&protected, LockOptions::default()).unwrap();
        assert!(matches!(
            hold_existing_lock(&protected, immediate),
            Err(LockError::Timeout(_))
        ));
        drop(writer);
        let reader = hold_existing_lock(&protected, immediate).unwrap().unwrap();
        assert!(matches!(
            hold_lock(&protected, immediate),
            Err(LockError::Timeout(_))
        ));
        drop(reader);
        assert!(hold_lock(&protected, immediate).is_ok());
    }
}

#[cfg(all(test, unix, feature = "full-tests"))]
mod checked_lock_tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn checked_lock_rechecks_authority_after_acquisition_and_releases_on_refusal() {
        let temporary = TempDir::new();
        let path = temporary.path().join("authority");
        let result = hold_lock_checked(&path, LockOptions::default(), &|| {
            if lock_is_held(&path).map_err(|error| error.to_string())? {
                Err("authority revoked after acquisition".to_owned())
            } else {
                Ok(())
            }
        });
        assert!(matches!(result, Err(LockError::Io { source, .. })
            if source.kind() == io::ErrorKind::Interrupted));
        assert!(!lock_is_held(&path).unwrap());
        let guard = hold_lock_checked(&path, LockOptions::default(), &|| Ok(())).unwrap();
        assert!(lock_is_held(&path).unwrap());
        drop(guard);
        assert!(!lock_is_held(&path).unwrap());
    }

    #[test]
    fn checked_bound_lock_root_replacement_receives_no_sidecar_and_guard_is_released() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let displaced = temporary.path().join("displaced");
        fs::create_dir(&journal).unwrap();
        let root = crate::JournalRoot::open(&journal).unwrap();
        let parent = File::open(&journal).unwrap();
        let protected = journal.join("brain.json");
        let replaced = std::cell::Cell::new(false);
        let result = acquire_existing_parent_lock_bound_checked(
            &parent,
            OsStr::new("brain.json.lock"),
            Duration::ZERO,
            Duration::ZERO,
            &|| {
                if !replaced.get() && lock_is_held(&protected).map_err(|error| error.to_string())? {
                    fs::rename(&journal, &displaced).unwrap();
                    fs::create_dir(&journal).unwrap();
                    replaced.set(true);
                }
                root.revalidate_canonical_binding()
                    .map_err(|error| error.to_string())
            },
        );
        assert!(replaced.get());
        assert!(
            matches!(result, Err(ExistingParentLockError::Io { source, .. })
            if source.kind() == io::ErrorKind::Interrupted)
        );
        assert!(fs::read_dir(&journal).unwrap().next().is_none());
        assert!(displaced.join("brain.json.lock").is_file());
        let guard = acquire_existing_parent_lock_bound(
            &parent,
            OsStr::new("brain.json.lock"),
            Duration::ZERO,
            Duration::ZERO,
        )
        .unwrap();
        guard
            .revalidate_bound(&parent, OsStr::new("brain.json.lock"))
            .unwrap();
    }
}

#[cfg(all(test, any(unix, windows)))]
mod any_holder_probe_tests {
    use super::*;
    use crate::test_support::TempDir;

    const NOW: LockOptions = LockOptions {
        timeout: Duration::ZERO,
        poll_interval: DEFAULT_LOCK_POLL_INTERVAL,
        mode: None,
    };

    #[test]
    fn any_holder_probe_sees_shared_and_exclusive_holders_and_creates_nothing() {
        let temporary = TempDir::new();
        let path = temporary.path().join("health").join("model");
        let sidecar = temporary.path().join("health").join("model.lock");
        assert!(!lock_is_held_by_any(&path).unwrap());
        assert!(!sidecar.exists());
        assert!(!temporary.path().join("health").exists());

        let shared = hold_shared_lock(&path, NOW).unwrap();
        assert!(lock_is_held_by_any(&path).unwrap());
        // A shared probe cannot see a shared holder on Windows; this is why
        // the any-holder probe exists beside `lock_is_held`.
        #[cfg(windows)]
        assert!(!lock_is_held(&path).unwrap());
        drop(shared);
        assert!(!lock_is_held_by_any(&path).unwrap());

        let exclusive = hold_lock(&path, NOW).unwrap();
        assert!(lock_is_held_by_any(&path).unwrap());
        drop(exclusive);
        assert!(!lock_is_held_by_any(&path).unwrap());
        // The probe leaves the lock free for the next holder.
        assert!(hold_lock(&path, NOW).is_ok());
    }
}
