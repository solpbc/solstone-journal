// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reentrant, journal-wide entity trust-operation locking.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use solstone_core_journal_io::{FileLock, LockError, LockOptions, contained_path, hold_lock};

use solstone_core_journal_io::PathError;

const TRUST_LOCK_RELATIVE_PATH: &str = "health/locks/entity-trust";
const FACET_TRUST_LOCK_RELATIVE_PATH: &str = "health/locks/facet-trust";

/// Failure while acquiring the entity trust-operation lock.
#[derive(Debug)]
pub enum EntityTrustLockError {
    /// The journal-relative trust-lock path could not be contained safely.
    Path(PathError),
    /// The sidecar lock could not be acquired.
    Lock(LockError),
}

impl fmt::Display for EntityTrustLockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(error) => error.fmt(formatter),
            Self::Lock(error) => error.fmt(formatter),
        }
    }
}

impl Error for EntityTrustLockError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Path(error) => Some(error),
            Self::Lock(error) => Some(error),
        }
    }
}

impl From<PathError> for EntityTrustLockError {
    fn from(error: PathError) -> Self {
        Self::Path(error)
    }
}

impl From<LockError> for EntityTrustLockError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}

/// Why a bounded attempt to hold the entity trust-operation lock failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrustLockError {
    /// Another holder kept the lock past the caller's wait.
    Busy,
    /// The lock could not be acquired for another reason.
    Failed(String),
}

impl fmt::Display for TrustLockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => formatter.write_str("entity trust lock is busy"),
            Self::Failed(detail) => formatter.write_str(detail),
        }
    }
}

impl Error for TrustLockError {}

/// Failure while acquiring the facet trust-operation lock.
#[derive(Debug)]
pub enum FacetTrustLockError {
    Path(PathError),
    Lock(LockError),
}

impl fmt::Display for FacetTrustLockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(error) => error.fmt(formatter),
            Self::Lock(error) => error.fmt(formatter),
        }
    }
}

impl Error for FacetTrustLockError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Path(error) => Some(error),
            Self::Lock(error) => Some(error),
        }
    }
}

impl From<PathError> for FacetTrustLockError {
    fn from(error: PathError) -> Self {
        Self::Path(error)
    }
}

impl From<LockError> for FacetTrustLockError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}

/// A held entity trust-operation lock.
///
/// Dropping the guard releases one nesting level. The guard is deliberately not
/// sendable because the coordinator tracks ownership by thread.
#[derive(Debug)]
pub struct EntityTrustLock {
    lock_path: PathBuf,
    _not_send: PhantomData<*const ()>,
}

/// A held facet trust-operation lock.
#[derive(Debug)]
pub struct FacetTrustLock {
    lock_path: PathBuf,
    _entity: EntityTrustLock,
    _not_send: PhantomData<*const ()>,
}

struct TrustLockCoordinator {
    state: Mutex<HashMap<PathBuf, TrustLockState>>,
    available: Condvar,
}

enum TrustLockState {
    Acquiring {
        owner: ThreadId,
    },
    Held {
        owner: ThreadId,
        depth: usize,
        _lock: FileLock,
    },
}

static COORDINATOR: OnceLock<TrustLockCoordinator> = OnceLock::new();

/// Hold the journal-wide entity trust-operation lock.
///
/// This lock is reentrant for the owning thread, not for the process. Nested
/// calls reuse the same [`FileLock`] and increment a depth counter without
/// touching the sidecar again. A different thread, including one in this
/// process, waits until the outermost guard drops.
pub fn hold_entity_trust_lock(
    journal_root: &Path,
) -> Result<EntityTrustLock, EntityTrustLockError> {
    hold_entity_trust_lock_with_options(journal_root, LockOptions::default())
}

pub(crate) fn hold_entity_trust_lock_with_options(
    journal_root: &Path,
    options: LockOptions,
) -> Result<EntityTrustLock, EntityTrustLockError> {
    acquire_entity_trust_lock(journal_root, options, None)
}

/// Hold the entity trust-operation lock, giving up after `wait`.
///
/// Unlike [`hold_entity_trust_lock`], the wait bounds a holder on another
/// thread of this process as well as one in another process; the file lock
/// gets only what remains of it. A thread that already holds the lock
/// re-enters immediately.
pub fn try_hold_entity_trust_lock(
    journal_root: &Path,
    wait: Duration,
) -> Result<EntityTrustLock, TrustLockError> {
    acquire_entity_trust_lock(
        journal_root,
        LockOptions {
            timeout: wait,
            ..LockOptions::default()
        },
        Some(Instant::now() + wait),
    )
    .map_err(|error| match error {
        EntityTrustLockError::Lock(LockError::Timeout(_)) => TrustLockError::Busy,
        other => TrustLockError::Failed(other.to_string()),
    })
}

fn acquire_entity_trust_lock(
    journal_root: &Path,
    mut options: LockOptions,
    deadline: Option<Instant>,
) -> Result<EntityTrustLock, EntityTrustLockError> {
    let lock_path = contained_path(journal_root, TRUST_LOCK_RELATIVE_PATH)?;
    let owner = thread::current().id();
    let coordinator = coordinator();

    let mut state = lock_state(coordinator);
    loop {
        match state.get_mut(&lock_path) {
            Some(TrustLockState::Held {
                owner: held_owner,
                depth,
                ..
            }) if *held_owner == owner => {
                *depth += 1;
                return Ok(EntityTrustLock::new(lock_path));
            }
            Some(TrustLockState::Acquiring {
                owner: acquiring_owner,
            }) if *acquiring_owner == owner => {
                unreachable!("an entity trust lock cannot reenter while acquiring")
            }
            Some(_) if options.timeout.is_zero() => {
                return Err(timeout(lock_path, options.timeout));
            }
            Some(_) => match deadline {
                None => state = wait_for_state(coordinator, state),
                Some(deadline) => {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        return Err(timeout(lock_path, options.timeout));
                    }
                    state = wait_for_state_within(coordinator, state, remaining);
                }
            },
            None => {
                state.insert(lock_path.clone(), TrustLockState::Acquiring { owner });
                break;
            }
        }
    }
    drop(state);

    if let Some(deadline) = deadline {
        options.timeout = deadline.saturating_duration_since(Instant::now());
    }
    match hold_lock(&lock_path, options) {
        Ok(lock) => {
            let mut state = lock_state(coordinator);
            let previous = state.insert(
                lock_path.clone(),
                TrustLockState::Held {
                    owner,
                    depth: 1,
                    _lock: lock,
                },
            );
            debug_assert!(matches!(
                previous,
                Some(TrustLockState::Acquiring {
                    owner: acquiring_owner
                }) if acquiring_owner == owner
            ));
            coordinator.available.notify_all();
            Ok(EntityTrustLock::new(lock_path))
        }
        Err(error) => {
            let mut state = lock_state(coordinator);
            let previous = state.remove(&lock_path);
            debug_assert!(matches!(
                previous,
                Some(TrustLockState::Acquiring {
                    owner: acquiring_owner
                }) if acquiring_owner == owner
            ));
            coordinator.available.notify_all();
            Err(error.into())
        }
    }
}

/// Run `action` once this thread holds no entity trust for this journal: now
/// when it holds none, otherwise when its outermost guard drops (facet trust
/// holds entity trust, so that is also after any facet trust). Work that must
/// not wait on another journal lock while trust is held, such as taking the
/// index writer lease, goes through here. Actions queued under one guard run
/// once per `key`, in order. Actions due at a release that happens while the
/// thread unwinds a panic are dropped, whenever they were queued, and logged.
pub fn after_entity_trust_released(
    journal_root: &Path,
    key: &Path,
    action: impl FnOnce() + 'static,
) {
    let held = contained_path(journal_root, TRUST_LOCK_RELATIVE_PATH)
        .ok()
        .filter(|lock_path| {
            let owner = thread::current().id();
            matches!(
                lock_state(coordinator()).get(lock_path),
                Some(TrustLockState::Held { owner: held_owner, .. }) if *held_owner == owner
            )
        });
    let Some(lock_path) = held else {
        action();
        return;
    };
    AFTER_RELEASE.with(|queued| {
        let mut queued = queued.borrow_mut();
        if !queued
            .iter()
            .any(|(path, queued_key, _)| *path == lock_path && queued_key == key)
        {
            queued.push((lock_path, key.to_path_buf(), Box::new(action)));
        }
    });
}

type AfterRelease = (PathBuf, PathBuf, Box<dyn FnOnce()>);

thread_local! {
    static AFTER_RELEASE: std::cell::RefCell<Vec<AfterRelease>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn run_after_release(lock_path: &Path) {
    let due = AFTER_RELEASE.with(|queued| {
        let mut queued = queued.borrow_mut();
        let (due, kept) = std::mem::take(&mut *queued)
            .into_iter()
            .partition::<Vec<_>, _>(|(path, _, _)| path == lock_path);
        *queued = kept;
        due
    });
    if thread::panicking() {
        if !due.is_empty() {
            log::warn!(
                "{} actions due at trust release were dropped while unwinding a panic",
                due.len()
            );
        }
        return;
    }
    for (_, _, action) in due {
        action();
    }
}

/// Acquire the raw entity trust-lock file directly, bypassing the in-process
/// reentrant coordinator `hold_entity_trust_lock` uses. Exists so integration
/// tests in other crates can simulate the trust lock already held by another
/// process; production code must go through `hold_entity_trust_lock`.
pub fn hold_entity_trust_lock_raw_for_test(
    journal_root: &Path,
) -> Result<FileLock, EntityTrustLockError> {
    let lock_path = contained_path(journal_root, TRUST_LOCK_RELATIVE_PATH)?;
    Ok(hold_lock(&lock_path, LockOptions::default())?)
}

/// Hold the journal-wide facet trust-operation lock.
pub fn hold_facet_trust_lock(journal_root: &Path) -> Result<FacetTrustLock, FacetTrustLockError> {
    hold_facet_trust_lock_with_options(journal_root, LockOptions::default())
}

pub fn hold_facet_trust_lock_with_options(
    journal_root: &Path,
    options: LockOptions,
) -> Result<FacetTrustLock, FacetTrustLockError> {
    let entity = hold_entity_trust_lock(journal_root).map_err(|error| match error {
        EntityTrustLockError::Path(error) => FacetTrustLockError::Path(error),
        EntityTrustLockError::Lock(error) => FacetTrustLockError::Lock(error),
    })?;
    let lock_path = contained_path(journal_root, FACET_TRUST_LOCK_RELATIVE_PATH)?;
    let owner = thread::current().id();
    let coordinator = coordinator();
    let mut state = lock_state(coordinator);
    loop {
        match state.get_mut(&lock_path) {
            Some(TrustLockState::Held {
                owner: held_owner,
                depth,
                ..
            }) if *held_owner == owner => {
                *depth += 1;
                return Ok(FacetTrustLock::new(lock_path, entity));
            }
            Some(TrustLockState::Acquiring {
                owner: acquiring_owner,
            }) if *acquiring_owner == owner => {
                unreachable!("a facet trust lock cannot reenter while acquiring")
            }
            Some(_) => state = wait_for_state(coordinator, state),
            None => {
                state.insert(lock_path.clone(), TrustLockState::Acquiring { owner });
                break;
            }
        }
    }
    drop(state);

    match hold_lock(&lock_path, options) {
        Ok(lock) => {
            let mut state = lock_state(coordinator);
            let previous = state.insert(
                lock_path.clone(),
                TrustLockState::Held {
                    owner,
                    depth: 1,
                    _lock: lock,
                },
            );
            debug_assert!(matches!(
                previous,
                Some(TrustLockState::Acquiring {
                    owner: acquiring_owner
                }) if acquiring_owner == owner
            ));
            coordinator.available.notify_all();
            Ok(FacetTrustLock::new(lock_path, entity))
        }
        Err(error) => {
            let mut state = lock_state(coordinator);
            let previous = state.remove(&lock_path);
            debug_assert!(matches!(
                previous,
                Some(TrustLockState::Acquiring {
                    owner: acquiring_owner
                }) if acquiring_owner == owner
            ));
            coordinator.available.notify_all();
            Err(error.into())
        }
    }
}

/// Acquire the raw facet trust-lock file directly.
pub fn hold_facet_trust_lock_raw_for_test(
    journal_root: &Path,
) -> Result<FileLock, FacetTrustLockError> {
    let lock_path = contained_path(journal_root, FACET_TRUST_LOCK_RELATIVE_PATH)?;
    Ok(hold_lock(&lock_path, LockOptions::default())?)
}

impl EntityTrustLock {
    fn new(lock_path: PathBuf) -> Self {
        Self {
            lock_path,
            _not_send: PhantomData,
        }
    }
}

impl Drop for EntityTrustLock {
    fn drop(&mut self) {
        let coordinator = coordinator();
        let owner = thread::current().id();
        let mut state = lock_state(coordinator);
        let release = match state.get_mut(&self.lock_path) {
            Some(TrustLockState::Held {
                owner: held_owner,
                depth,
                ..
            }) if *held_owner == owner => {
                debug_assert!(*depth > 0);
                *depth -= 1;
                *depth == 0
            }
            _ => return,
        };
        if release {
            state.remove(&self.lock_path);
            coordinator.available.notify_all();
            drop(state);
            run_after_release(&self.lock_path);
        }
    }
}

impl FacetTrustLock {
    fn new(lock_path: PathBuf, entity: EntityTrustLock) -> Self {
        Self {
            lock_path,
            _entity: entity,
            _not_send: PhantomData,
        }
    }
}

impl Drop for FacetTrustLock {
    fn drop(&mut self) {
        let coordinator = coordinator();
        let owner = thread::current().id();
        let mut state = lock_state(coordinator);
        let release = match state.get_mut(&self.lock_path) {
            Some(TrustLockState::Held {
                owner: held_owner,
                depth,
                ..
            }) if *held_owner == owner => {
                debug_assert!(*depth > 0);
                *depth -= 1;
                *depth == 0
            }
            _ => return,
        };
        if release {
            state.remove(&self.lock_path);
            coordinator.available.notify_all();
        }
    }
}

fn coordinator() -> &'static TrustLockCoordinator {
    COORDINATOR.get_or_init(|| TrustLockCoordinator {
        state: Mutex::new(HashMap::new()),
        available: Condvar::new(),
    })
}

fn lock_state(
    coordinator: &TrustLockCoordinator,
) -> MutexGuard<'_, HashMap<PathBuf, TrustLockState>> {
    coordinator
        .state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn timeout(path: PathBuf, timeout: Duration) -> EntityTrustLockError {
    LockError::Timeout(solstone_core_journal_io::errors::LockTimeout { path, timeout }).into()
}

fn wait_for_state_within<'a>(
    coordinator: &'a TrustLockCoordinator,
    state: MutexGuard<'a, HashMap<PathBuf, TrustLockState>>,
    wait: Duration,
) -> MutexGuard<'a, HashMap<PathBuf, TrustLockState>> {
    coordinator
        .available
        .wait_timeout(state, wait)
        .map(|(state, _)| state)
        .unwrap_or_else(|poisoned| poisoned.into_inner().0)
}

fn wait_for_state<'a>(
    coordinator: &'a TrustLockCoordinator,
    state: MutexGuard<'a, HashMap<PathBuf, TrustLockState>>,
) -> MutexGuard<'a, HashMap<PathBuf, TrustLockState>> {
    coordinator
        .available
        .wait(state)
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
