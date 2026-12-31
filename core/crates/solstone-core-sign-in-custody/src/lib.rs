// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Where the journal keeps a provider sign-in.
//!
//! In order: under a key bound to this computer's hardware; otherwise in the
//! operating system's own protected store. On a host with neither, a **Google mail**
//! sign-in lives only in the memory of the process that holds sign-ins (the
//! running journal's web process), and every other sign-in stays a `0600` file
//! as before.
//!
//! One 32-byte data key per journal is kept only wrapped by the host
//! mechanism, in `config/custody-sign-in.json`. Every sign-in file is sealed
//! under it (AES-256-GCM, its own journal-relative path as associated data) at
//! the path it always had. The key and the sealed files share the journal's
//! `*-sign-in.json*` backup exclusion: a restored or copied journal asks for a
//! fresh sign-in and loses nothing already synced. There is no recovery key.

#![deny(unsafe_code)]

mod guard;
mod memory;
mod platform;
mod seal;

#[cfg(all(test, feature = "full-tests", target_os = "linux"))]
mod linux_reopen_tests;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};
use solstone_core_journal_io::{LockOptions, hold_lock};

pub use guard::{GuardError, KeyGuard, Tier};

/// Journal-relative path of the wrapped data key.
pub const KEY_FILE: &str = "config/custody-sign-in.json";

const LOCK_TIMEOUT: Duration = Duration::from_secs(45);

/// What this host gives, and what this journal's saved key uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// The tier sign-ins are kept at on this host now.
    pub tier: Tier,
    /// Mechanism serving that tier (`memory` on the memory-only tier).
    pub mechanism: &'static str,
    /// A saved key exists that this host cannot open (moved, restored,
    /// another computer, a cleared key store).
    pub saved_key_unopenable: bool,
    /// Locked keyring confirmed by the OS, not inferred from the tier.
    pub keyring_locked: bool,
    pub saved_key_unavailable: bool,
}

/// Result of reading one sign-in file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loaded {
    Absent,
    Present(Vec<u8>),
    /// A sealed sign-in exists and its key will not open on this host.
    Unopenable,
    /// The key store is temporarily unreachable; try again later.
    Unavailable,
}

/// How a sign-in is held on a memory-only host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryTierPolicy {
    /// Held in the running journal's memory; nothing written.
    Memory,
    /// Kept as a `0600` file, as before this store existed.
    PlainFile,
}

/// Only Google mail requires protected storage on desktop journals.
#[must_use]
pub fn memory_tier_policy(rel: &str) -> MemoryTierPolicy {
    // Phone development journals keep their sign-ins as they always have.
    if cfg!(any(target_os = "android", target_os = "ios")) {
        return MemoryTierPolicy::PlainFile;
    }
    let name = rel.rsplit('/').next().unwrap_or(rel);
    if name.starts_with("gmail-sign-in.json") {
        MemoryTierPolicy::Memory
    } else {
        MemoryTierPolicy::PlainFile
    }
}

static HOLDER: AtomicBool = AtomicBool::new(false);

/// Mark this process as the one that holds memory-only sign-ins (the
/// long-running journal web process). Other processes never see them.
pub fn become_memory_holder() {
    HOLDER.store(true, Ordering::SeqCst);
}

#[must_use]
pub fn is_memory_holder() -> bool {
    HOLDER.load(Ordering::SeqCst)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct KeyFile {
    version: u32,
    key_id: String,
    mechanism: String,
    tier: String,
    wrapped: String,
}

enum KeyState {
    Open {
        key_id: String,
        key: [u8; 32],
        tier: Tier,
        mechanism: &'static str,
    },
    Missing,
    Unopenable,
    Unavailable,
    Locked,
}

struct Host {
    locked: bool,
    guards: Vec<Box<dyn KeyGuard>>,
    probed_at: std::time::Instant,
}

impl Host {
    fn best(&self) -> Option<&dyn KeyGuard> {
        self.guards.first().map(AsRef::as_ref)
    }
    fn by_mechanism(&self, name: &str) -> Option<&dyn KeyGuard> {
        self.guards
            .iter()
            .map(AsRef::as_ref)
            .find(|g| g.mechanism() == name)
    }
}

type HostSource = fn() -> Vec<Box<dyn KeyGuard>>;
type OpenKey = ([u8; 32], String, Tier, &'static str);
type OpenKeys = Mutex<HashMap<PathBuf, OpenKey>>;

static HOST: OnceLock<Mutex<Option<std::sync::Arc<Host>>>> = OnceLock::new();
static HOST_SOURCE: Mutex<Option<HostSource>> = Mutex::new(None);
static OPEN_KEYS: OnceLock<OpenKeys> = OnceLock::new();

/// A host that found no key store tries again after this long, so a store
/// that was briefly down at start does not leave the process on the
/// memory-only tier for its whole life.
const EMPTY_PROBE_RETRY: Duration = Duration::from_secs(60);

fn host() -> std::sync::Arc<Host> {
    let cell = HOST.get_or_init(|| Mutex::new(None));
    let mut slot = cell.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(host) = slot.as_ref()
        && (!host.guards.is_empty() || host.probed_at.elapsed() < EMPTY_PROBE_RETRY)
    {
        return host.clone();
    }
    let source = *HOST_SOURCE.lock().unwrap_or_else(|e| e.into_inner());
    let (guards, locked) = match source {
        Some(source) => (source(), false),
        None => default_guards(),
    };
    let host = std::sync::Arc::new(Host {
        locked,
        guards,
        probed_at: std::time::Instant::now(),
    });
    *slot = Some(host.clone());
    host
}

#[cfg(not(feature = "test-software-guard"))]
fn default_guards() -> (Vec<Box<dyn KeyGuard>>, bool) {
    guard::probe_host_with_lock()
}

#[cfg(feature = "test-software-guard")]
fn default_guards() -> (Vec<Box<dyn KeyGuard>>, bool) {
    (vec![Box::new(guard::SoftwareTestGuard)], false)
}

/// Probe this host's real mechanisms, whatever the build (host checks).
#[doc(hidden)]
#[must_use]
pub fn probe_host_mechanisms() -> Vec<(Tier, &'static str)> {
    guard::probe_host()
        .iter()
        .map(|g| (g.tier(), g.mechanism()))
        .collect()
}

/// Replace host probing (tests and harnesses). Clears cached keys.
#[doc(hidden)]
pub fn set_host_source_for_tests(source: Option<HostSource>) {
    *HOST_SOURCE.lock().unwrap_or_else(|e| e.into_inner()) = source;
    if let Some(cell) = HOST.get() {
        *cell.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    open_keys()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clear();
    memory::clear_all();
}

fn open_keys() -> &'static OpenKeys {
    OPEN_KEYS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn journal_key(journal: &Path) -> PathBuf {
    journal
        .canonicalize()
        .unwrap_or_else(|_| journal.to_path_buf())
}

fn key_lock(journal: &Path) -> io::Result<solstone_core_journal_io::FileLock> {
    hold_lock(
        journal.join(KEY_FILE),
        LockOptions {
            timeout: LOCK_TIMEOUT,
            poll_interval: Duration::from_millis(50),
            mode: Some(0o600),
        },
    )
    .map_err(|err| io::Error::other(err.to_string()))
}

fn label_for(key_id: &str) -> String {
    format!("solstone-sign-in-{key_id}")
}

fn read_key_state(journal: &Path) -> KeyState {
    read_key(journal, true)
}

fn read_key(journal: &Path, cached_ok: bool) -> KeyState {
    // Per-fixture lock for concurrent mail/scheduler tests. No process-wide
    // guard changes, and no such switch in a shipped binary.
    #[cfg(feature = "test-software-guard")]
    if journal.join(".test-locked-keyring").exists() {
        return KeyState::Locked;
    }
    let jk = journal_key(journal);
    // Copy the cached entry out first: the guard must not outlive this
    // statement, or the stale-key removal below would wait on it forever.
    let cached = open_keys()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&jk)
        .cloned();
    if cached_ok && let Some((key, key_id, tier, mechanism)) = cached {
        // Still the key on disk? Another process may have replaced it.
        if let Ok(Some(file)) = read_key_file(journal)
            && file.key_id == key_id
        {
            return KeyState::Open {
                key_id,
                key,
                tier,
                mechanism,
            };
        }
        open_keys()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&jk);
    }
    let file = match read_key_file(journal) {
        Ok(Some(file)) => file,
        Ok(None) => return KeyState::Missing,
        Err(err) if err.kind() == io::ErrorKind::InvalidData => return KeyState::Unopenable,
        Err(_) => return KeyState::Unavailable,
    };
    // Open the saved key with the mechanism that made it, without probing the
    // host: a mechanism that is down for now must never discard the key.
    let host_guard;
    let direct;
    let guard: &dyn KeyGuard = match platform::by_name(&file.mechanism) {
        Some(guard) => {
            direct = guard;
            direct.as_ref()
        }
        None => {
            host_guard = host();
            match host_guard.by_mechanism(&file.mechanism) {
                Some(guard) => guard,
                None => return KeyState::Unopenable,
            }
        }
    };
    let Some(blob) = seal::hex_decode(&file.wrapped) else {
        return KeyState::Unopenable;
    };
    match guard.unwrap(&label_for(&file.key_id), &blob) {
        Ok(key) => {
            let tier = guard.sealed_tier(&blob);
            let mechanism = guard.mechanism();
            open_keys()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(jk, (key, file.key_id.clone(), tier, mechanism));
            KeyState::Open {
                key_id: file.key_id,
                key,
                tier,
                mechanism,
            }
        }
        Err(GuardError::Locked) => KeyState::Locked,
        Err(GuardError::Unavailable(detail)) => {
            log::warn!("sign-in key store {} unavailable: {detail}", file.mechanism);
            KeyState::Unavailable
        }
        Err(GuardError::Refused(detail)) => {
            log::warn!("saved sign-in key does not open on this computer: {detail}");
            KeyState::Unopenable
        }
    }
}

fn read_key_file(journal: &Path) -> io::Result<Option<KeyFile>> {
    match fs::read(journal.join(KEY_FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

enum WriteKey {
    Ready([u8; 32], String),
    Unavailable,
    Unsupported,
}

/// Carry the result of this key read all the way through the write. A second
/// probe can disagree with it while a desktop is signing in or unlocking.
fn ensure_key(journal: &Path) -> io::Result<WriteKey> {
    match read_key_state(journal) {
        KeyState::Open { key, key_id, .. } => return Ok(WriteKey::Ready(key, key_id)),
        KeyState::Unavailable | KeyState::Locked => return Ok(WriteKey::Unavailable),
        KeyState::Missing | KeyState::Unopenable => {}
    }
    let host = host();
    let Some(guard) = host.best() else {
        return Ok(WriteKey::Unsupported);
    };
    let _lock = key_lock(journal)?;
    // Re-check under the lock: another process may have just made one.
    match read_key_state(journal) {
        KeyState::Open { key, key_id, .. } => return Ok(WriteKey::Ready(key, key_id)),
        KeyState::Unavailable | KeyState::Locked => return Ok(WriteKey::Unavailable),
        KeyState::Missing | KeyState::Unopenable => {}
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).map_err(|err| io::Error::other(err.to_string()))?;
    let mut id = [0u8; 12];
    getrandom::fill(&mut id).map_err(|err| io::Error::other(err.to_string()))?;
    let key_id = seal::hex_encode(&id);
    let wrapped = guard
        .wrap(&label_for(&key_id), &key)
        .map_err(|err| io::Error::other(err.to_string()))?;
    let previous = read_key_file(journal).ok().flatten();
    let file = KeyFile {
        version: 1,
        key_id: key_id.clone(),
        mechanism: guard.mechanism().to_owned(),
        tier: guard.tier().as_str().to_owned(),
        wrapped: seal::hex_encode(&wrapped),
    };
    let bytes = serde_json::to_vec_pretty(&file).map_err(io::Error::other)?;
    ensure_config_dir(journal)?;
    atomic_replace(
        journal.join(KEY_FILE),
        &bytes,
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|err| io::Error::other(err.to_string()))?;
    if let Some(previous) = previous
        && let Some(old) = platform::by_name(&previous.mechanism)
    {
        old.forget(&label_for(&previous.key_id));
    }
    open_keys()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(
            journal_key(journal),
            (key, key_id.clone(), guard.tier(), guard.mechanism()),
        );
    Ok(WriteKey::Ready(key, key_id))
}

fn ensure_config_dir(journal: &Path) -> io::Result<()> {
    let dir = journal.join("config");
    if !dir.is_dir() {
        fs::create_dir_all(&dir)?;
    }
    Ok(())
}

/// Check the saved key before spending a one-use code or rotating a token.
/// A host without a saved key still follows its normal storage policy.
pub fn require_key_store(journal: &Path) -> Result<(), StoreOutage> {
    match read_key_state(journal) {
        KeyState::Locked => Err(StoreOutage::Locked),
        KeyState::Unavailable => Err(StoreOutage::Unavailable),
        _ => Ok(()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreOutage {
    Locked,
    Unavailable,
}

/// What this host gives and whether this journal's saved key opens.
#[must_use]
pub fn status(journal: &Path) -> Status {
    match read_key_state(journal) {
        KeyState::Open {
            tier, mechanism, ..
        } => Status {
            tier,
            mechanism,
            saved_key_unopenable: false,
            keyring_locked: false,
            saved_key_unavailable: false,
        },
        state => {
            let host = host();
            let (tier, mechanism) = host
                .best()
                .map_or((Tier::MemoryOnly, "memory"), |g| (g.tier(), g.mechanism()));
            Status {
                tier,
                mechanism,
                saved_key_unopenable: matches!(state, KeyState::Unopenable),
                keyring_locked: matches!(state, KeyState::Locked)
                    || (matches!(state, KeyState::Missing) && host.locked),
                saved_key_unavailable: matches!(state, KeyState::Locked | KeyState::Unavailable),
            }
        }
    }
}

/// The tier this host gives, without reading any journal.
#[must_use]
pub fn host_tier() -> (Tier, &'static str) {
    host()
        .best()
        .map_or((Tier::MemoryOnly, "memory"), |g| (g.tier(), g.mechanism()))
}

fn host_has_mechanism(journal: &Path) -> bool {
    journal.join(KEY_FILE).exists() || host().best().is_some()
}

/// Has the running journal retained a live, unsaved sign-in?
#[must_use]
pub fn in_memory(journal: &Path, rel: &str) -> bool {
    is_memory_holder() && memory::get(journal, rel).is_some()
}

/// A file actually depends on the locked key, including a pending renewal.
#[must_use]
pub fn needs_unlock(journal: &Path, rel: &str) -> bool {
    if in_memory(journal, rel) || !matches!(read_key_state(journal), KeyState::Locked) {
        return false;
    }
    let Ok(Some(key)) = read_key_file(journal) else {
        return false;
    };
    let Ok(primary) = fs::read(journal.join(rel)) else {
        return false;
    };
    let matches_key = |bytes: &[u8]| {
        seal::Envelope::parse(bytes).is_some_and(|e| e.key_id == key.key_id && e.well_formed())
    };
    if seal::is_sealed(&primary) {
        matches_key(&primary)
    } else {
        // A renewal only participates when the primary is present.
        serde_json::from_slice::<serde_json::Value>(&primary).is_ok_and(|v| v.is_object())
            && fs::read(journal.join(format!("{rel}.renewal")))
                .is_ok_and(|bytes| matches_key(&bytes))
    }
}

/// Serialize promotion with provider writes and removals, including refresh
/// before the reader takes the mailbox lock. Never acquire a provider lock here.
fn mutation_lock(
    journal: &Path,
    rel: &str,
) -> io::Result<Option<solstone_core_journal_io::FileLock>> {
    if ![
        "config/gmail-sign-in.json",
        "config/email-sign-in.json",
        "config/microsoft-sign-in.json",
    ]
    .iter()
    .any(|name| rel.starts_with(name))
    {
        return Ok(None);
    }
    ensure_config_dir(journal)?;
    hold_lock(
        journal.join("config/custody-write"),
        LockOptions {
            timeout: LOCK_TIMEOUT,
            poll_interval: Duration::from_millis(50),
            mode: Some(0o600),
        },
    )
    .map(Some)
    .map_err(|e| io::Error::other(e.to_string()))
}

/// Read the sign-in at `rel` (journal-relative, `/`-separated).
///
/// A plain file found on a host with a key store is sealed in place and its
/// plaintext returned (carry-over from before this store).
pub fn load(journal: &Path, rel: &str) -> io::Result<Loaded> {
    if is_memory_holder()
        && let Some(bytes) = memory::get(journal, rel)
    {
        return Ok(Loaded::Present(bytes));
    }
    let path = journal.join(rel);
    if !host_has_mechanism(journal) && memory_tier_policy(rel) == MemoryTierPolicy::Memory {
        return load_memory_tier(journal, rel, &path);
    }
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Loaded::Absent),
        Err(err) => return Err(err),
    };
    if !seal::is_sealed(&bytes) {
        if host_has_mechanism(journal) {
            // Carry-over: seal it now; on failure keep serving the plain copy.
            if let Err(err) = seal_plain_in_place(journal, rel, &bytes) {
                log::warn!("could not seal existing sign-in {rel}: {err}");
            }
        }
        return Ok(Loaded::Present(bytes));
    }
    let Some(envelope) = seal::Envelope::parse(&bytes) else {
        return Ok(Loaded::Unopenable);
    };
    match read_key_state(journal) {
        KeyState::Open { key, key_id, .. } => {
            if envelope.key_id != key_id {
                return Ok(Loaded::Unopenable);
            }
            match envelope.open(&key, rel) {
                Some(plain) => Ok(Loaded::Present(plain)),
                None => Ok(Loaded::Unopenable),
            }
        }
        KeyState::Unavailable | KeyState::Locked => Ok(Loaded::Unavailable),
        KeyState::Missing | KeyState::Unopenable => Ok(Loaded::Unopenable),
    }
}

fn load_memory_tier(journal: &Path, rel: &str, path: &Path) -> io::Result<Loaded> {
    if !is_memory_holder() {
        return Ok(Loaded::Absent);
    }
    if let Some(bytes) = memory::get(journal, rel) {
        return Ok(Loaded::Present(bytes));
    }
    // Do not revive a sign-in concurrently forgotten or replaced.
    if !path.try_exists()? {
        return Ok(Loaded::Absent);
    }
    let _write = mutation_lock(journal, rel)?;
    if let Some(bytes) = memory::get(journal, rel) {
        return Ok(Loaded::Present(bytes));
    }
    match fs::read(path) {
        Ok(bytes) if !seal::is_sealed(&bytes) => {
            memory::put(journal, rel, bytes.clone());
            remove_file_if_present(path)?;
            Ok(Loaded::Present(bytes))
        }
        Ok(_) => Ok(Loaded::Unopenable),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Loaded::Absent),
        Err(err) => Err(err),
    }
}

/// Seal a plain sign-in where it lies, but only while the file still holds
/// exactly `plain`: a store writing a newer sign-in meanwhile (a refresh that
/// rotated its token) must never be overwritten by the older plain copy.
fn seal_plain_in_place(journal: &Path, rel: &str, plain: &[u8]) -> io::Result<bool> {
    let _write = mutation_lock(journal, rel)?;
    let WriteKey::Ready(key, key_id) = ensure_key(journal)? else {
        return Ok(false);
    };
    let sealed = seal::Envelope::seal(&key, &key_id, rel, plain)?;
    match fs::read(journal.join(rel)) {
        Ok(current) if current == plain => atomic_replace(
            journal.join(rel),
            &sealed,
            AtomicWriteOptions { mode: Some(0o600) },
        )
        .map(|()| true)
        .map_err(|err| io::Error::other(err.to_string())),
        _ => Ok(false),
    }
}

/// Keep `bytes` as the sign-in at `rel`.
pub fn store(journal: &Path, rel: &str, bytes: &[u8]) -> io::Result<()> {
    let path = journal.join(rel);
    let _write = mutation_lock(journal, rel)?;
    store_locked(journal, rel, &path, bytes)
}

fn store_locked(journal: &Path, rel: &str, path: &Path, bytes: &[u8]) -> io::Result<()> {
    match ensure_key(journal)? {
        WriteKey::Ready(key, key_id) => {
            let sealed = seal::Envelope::seal(&key, &key_id, rel, bytes)?;
            // Check a replacement before publication. An unsuccessful change
            // of account must never publish the rejected account on restart.
            let from_memory = in_memory(journal, rel);
            if from_memory {
                verify_candidate(journal, rel, bytes, &sealed)?;
            }
            ensure_config_dir(journal)?;
            atomic_replace(path, &sealed, AtomicWriteOptions { mode: Some(0o600) })
                .map_err(|err| io::Error::other(err.to_string()))?;
            if from_memory {
                // A refresh can change the bytes at precisely this handoff.
                // Require a byte-for-byte match to the independently opened
                // candidate, including when replacing a different account.
                if !fs::read(path).is_ok_and(|saved| saved == sealed) {
                    remove_file_if_present(path)?;
                    return Err(io::Error::other("could not verify saved sign-in"));
                }
                memory::remove(journal, rel);
            }
            Ok(())
        }
        WriteKey::Unavailable => Err(io::Error::other(
            "the sign-in key store is unavailable right now",
        )),
        // A different machine may still open the shared key. A fallback for
        // one account must never remove it for the others.
        WriteKey::Unsupported => store_without_key(journal, rel, path, bytes),
    }
}

fn store_without_key(journal: &Path, rel: &str, path: &Path, bytes: &[u8]) -> io::Result<()> {
    {
        match memory_tier_policy(rel) {
            MemoryTierPolicy::Memory => {
                if !is_memory_holder() {
                    return Err(io::Error::other(
                        "this journal keeps mail sign-ins in the running journal's memory only",
                    ));
                }
                memory::put(journal, rel, bytes.to_vec());
                remove_file_if_present(path)
            }
            MemoryTierPolicy::PlainFile => {
                ensure_config_dir(journal)?;
                atomic_replace(path, bytes, AtomicWriteOptions { mode: Some(0o600) })
                    .map_err(|err| io::Error::other(err.to_string()))
            }
        }
    }
}

// Bypass both the token and open key caches. A failed verification must
// leave the working sign-in available for the next recovery turn.
fn verify_candidate(journal: &Path, rel: &str, bytes: &[u8], sealed: &[u8]) -> io::Result<()> {
    if let KeyState::Open { key, key_id, .. } = read_key(journal, false)
        && let Some(envelope) = seal::Envelope::parse(sealed)
        && envelope.key_id == key_id
        && envelope.open(&key, rel).as_deref() == Some(bytes)
    {
        return Ok(());
    }
    Err(io::Error::other("could not reopen saved sign-in"))
}

/// Secure a live memory copy or an existing plain file without overwriting
/// a concurrent rotation. The caller coordinates mailbox ownership.
pub fn promote(journal: &Path, rel: &str) -> io::Result<()> {
    if !host_has_mechanism(journal) {
        return Ok(());
    }
    if in_memory(journal, rel) {
        let _write = mutation_lock(journal, rel)?;
        if let Some(bytes) = memory::get(journal, rel) {
            store_locked(journal, rel, &journal.join(rel), &bytes)?;
        }
    } else if let Some(bytes) = plain_file(journal, rel) {
        seal_plain_in_place(journal, rel, &bytes)?;
    }
    Ok(())
}

fn plain_file(journal: &Path, rel: &str) -> Option<Vec<u8>> {
    fs::read(journal.join(rel))
        .ok()
        .filter(|b| !seal::is_sealed(b))
}

#[must_use]
pub fn is_plain(journal: &Path, rel: &str) -> bool {
    plain_file(journal, rel).is_some()
}

/// Forget the sign-in at `rel`, wherever it is held.
pub fn remove(journal: &Path, rel: &str) -> io::Result<()> {
    let _write = mutation_lock(journal, rel)?;
    memory::remove(journal, rel);
    remove_file_if_present(&journal.join(rel))
}

/// Whether a sign-in is held at `rel` (in memory or on disk, openable or not).
#[must_use]
pub fn exists(journal: &Path, rel: &str) -> bool {
    if in_memory(journal, rel) {
        return true;
    }
    if !host_has_mechanism(journal) && memory_tier_policy(rel) == MemoryTierPolicy::Memory {
        return is_memory_holder()
            && (memory::get(journal, rel).is_some() || journal.join(rel).exists());
    }
    journal.join(rel).exists()
}

fn remove_file_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

/// One sign-in file seen by [`seal_existing`].
#[derive(Debug, Clone, Serialize)]
pub struct SweepEntry {
    pub file: String,
    pub outcome: &'static str,
}

/// Carry-over sweep: seal every plain `config/*-sign-in.json` (and its
/// `.renewal`) on a host with a key store, adopt plain mail sign-ins into
/// memory on a memory-only host (memory holder only), and remove the plain
/// `.unreadable-*` copies a store rotated aside.
pub fn seal_existing(journal: &Path) -> io::Result<Vec<SweepEntry>> {
    let config = journal.join("config");
    let mut out = Vec::new();
    let entries = match fs::read_dir(&config) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(out),
        Err(err) => return Err(err),
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.contains("-sign-in.json") && n != "custody-sign-in.json")
        .filter(|n| !n.ends_with(".lock"))
        .collect();
    names.sort();
    let mechanism = host_has_mechanism(journal);
    for name in names {
        let rel = format!("config/{name}");
        let path = config.join(&name);
        let Ok(bytes) = fs::read(&path) else { continue };
        if seal::is_sealed(&bytes) {
            out.push(SweepEntry {
                file: rel,
                outcome: "sealed",
            });
            continue;
        }
        if name.contains(".unreadable-") {
            if mechanism || memory_tier_policy(&rel) == MemoryTierPolicy::Memory {
                remove_file_if_present(&path)?;
                out.push(SweepEntry {
                    file: rel,
                    outcome: "removed plain copy",
                });
            } else {
                out.push(SweepEntry {
                    file: rel,
                    outcome: "plain (kept on this host)",
                });
            }
            continue;
        }
        if mechanism {
            let sealed = seal_plain_in_place(journal, &rel, &bytes)?;
            out.push(SweepEntry {
                file: rel,
                outcome: if sealed {
                    "sealed now"
                } else {
                    "sealing deferred or file changed"
                },
            });
        } else if memory_tier_policy(&rel) == MemoryTierPolicy::Memory {
            if is_memory_holder() {
                let _write = mutation_lock(journal, &rel)?;
                if fs::read(&path).ok().as_ref() != Some(&bytes) {
                    continue;
                }
                memory::put(journal, &rel, bytes);
                remove_file_if_present(&path)?;
                out.push(SweepEntry {
                    file: rel,
                    outcome: "moved to memory",
                });
            } else {
                out.push(SweepEntry {
                    file: rel,
                    outcome: "plain (waiting for the running journal)",
                });
            }
        } else {
            out.push(SweepEntry {
                file: rel,
                outcome: "plain (kept on this host)",
            });
        }
    }
    Ok(out)
}
