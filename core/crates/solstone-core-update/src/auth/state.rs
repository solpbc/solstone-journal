// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable, fail-closed monotone state for `solpbc-update-auth/1`.
//!
//! Layout under `<data_dir>/update-auth/` (`0700` dirs, `0600` files):
//! - `update-auth.lock`: persistent advisory lock file (never unlinked).
//! - `state.json`: versioned state written via temp + `sync_all` + rename +
//!   parent-directory `sync_all`.
//! - `cache/trust.cbor`: last authenticated trust bundle (always re-verified on load).
//! - `cache/<product>-<lane>-offer.cose`: last authenticated offer (always re-verified).
//! - `staging/`: private directory for hash-verified installer scripts.
//!
//! Locking rule: `update-auth.lock` is held strictly for short read or
//! load-merge-write cycles, never across network I/O or installer subprocesses.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::profile::{
    Offer, PRODUCT_LINUX_TREE, PUBLIC_KEY_LEN, Policy, R, Refusal, Root,
    check_target_bytes_for_arch, hex, kid_of, refuse, sha256, stream_regular_file_sha256, unhex,
};

pub const AUTH_DIR_NAME: &str = "update-auth";
pub const STATE_FILENAME: &str = "state.json";
pub const LOCK_FILENAME: &str = "update-auth.lock";
pub const INSTALL_LOCK_FILENAME: &str = "install.lock";
pub const CACHE_DIR_NAME: &str = "cache";
pub const STAGING_DIR_NAME: &str = "staging";
pub const STATE_SCHEMA_VERSION: u64 = 1;
const MAX_STATE_BYTES: u64 = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseFloor {
    pub coordinate: String,
    pub version: [u64; 3],
    pub revision: u64,
    pub journal_version: [u64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop_version: Option<[u64; 3]>,
    pub offer_sha256: String,
    pub offer_sequence: u64,
}

impl ReleaseFloor {
    #[must_use]
    pub fn key(&self) -> ([u64; 3], u64) {
        (self.version, self.revision)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingInstall {
    pub coordinate: String,
    pub journal_version: String,
    pub offer_sha256: String,
    pub offer_sequence: u64,
    pub started_unix: u64,
    pub components: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaneState {
    pub highest_offer_sequence: u64,
    pub highest_offer_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highest_advisory_sequence: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highest_advisory_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_release: Option<ReleaseFloor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_release: Option<ReleaseFloor>,
    /// Authenticated SHA-256 of `share/solstone-journal/installed-payload.json`,
    /// keyed by versioned tree directory name (`<version>-<digest12>`).
    #[serde(default)]
    pub installed_payload_digests: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_install: Option<PendingInstall>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedState {
    pub v: u64,
    pub root_generation: u64,
    pub root_kid: String,
    pub root_public_key_hex: String,
    pub policy_generation: u64,
    pub policy_sha256: String,
    #[serde(default)]
    pub lanes: BTreeMap<String, LaneState>,
}

impl PersistedState {
    fn from_root(root: &Root) -> Self {
        Self {
            v: STATE_SCHEMA_VERSION,
            root_generation: root.generation,
            root_kid: hex(&root.kid),
            root_public_key_hex: hex(&root.public_key),
            policy_generation: 0,
            policy_sha256: String::new(),
            lanes: BTreeMap::new(),
        }
    }

    pub fn trusted_root(&self, pin: &Root) -> R<Root> {
        let pub_bytes = unhex(&self.root_public_key_hex).ok_or_else(|| Refusal {
            code: "pq-state-corrupt",
            detail: "persisted root public key is malformed".to_owned(),
        })?;
        let root = Root::new(self.root_generation, pub_bytes).map_err(|_| Refusal {
            code: "pq-state-corrupt",
            detail: "persisted root public key has invalid length or generation".to_owned(),
        })?;
        if hex(&root.kid) != self.root_kid {
            return refuse(
                "pq-state-corrupt",
                "persisted root kid does not match root public key",
            );
        }
        if root.generation == pin.generation && root.kid != pin.kid {
            return refuse(
                "pq-state-corrupt",
                "persisted generation-1 root does not match compiled root pin",
            );
        }
        if root.generation < pin.generation {
            return refuse(
                "pq-state-corrupt",
                "persisted root generation is below compiled root pin",
            );
        }
        Ok(root)
    }

    fn validate(&self, pin: &Root) -> R<()> {
        if self.v != STATE_SCHEMA_VERSION {
            return refuse("pq-state-corrupt", "unsupported update-auth state version");
        }
        let _ = self.trusted_root(pin)?;
        if self.policy_generation > 0 && !is_hex64(&self.policy_sha256) {
            return refuse("pq-state-corrupt", "persisted policy digest is malformed");
        }
        if self.policy_generation == 0 && !self.policy_sha256.is_empty() {
            return refuse(
                "pq-state-corrupt",
                "unexpected policy digest at generation 0",
            );
        }
        for lane in self.lanes.values() {
            if lane.highest_offer_sequence > 0 && !is_hex64(&lane.highest_offer_sha256) {
                return refuse("pq-state-corrupt", "persisted offer digest is malformed");
            }
            if lane.highest_offer_sequence == 0 && !lane.highest_offer_sha256.is_empty() {
                return refuse("pq-state-corrupt", "unexpected offer digest at sequence 0");
            }
            match (
                lane.highest_advisory_sequence,
                lane.highest_advisory_sha256.as_deref(),
            ) {
                (None, None) => {}
                (Some(seq), Some(digest)) if seq >= 1 && is_hex64(digest) => {}
                _ => {
                    return refuse(
                        "pq-state-corrupt",
                        "persisted advisory watermark is malformed",
                    );
                }
            }
            for digest in lane.installed_payload_digests.values() {
                if !is_hex64(digest) {
                    return refuse(
                        "pq-state-corrupt",
                        "persisted installed-payload digest is malformed",
                    );
                }
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn lane_state(&self, product: &str, lane: &str) -> Option<&LaneState> {
        self.lanes.get(&lane_key(product, lane))
    }
}

#[must_use]
pub fn lane_key(product: &str, lane: &str) -> String {
    format!("{product}/{lane}")
}

#[must_use]
pub fn auth_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(AUTH_DIR_NAME)
}

#[must_use]
pub fn state_path(data_dir: &Path) -> PathBuf {
    auth_dir(data_dir).join(STATE_FILENAME)
}

#[must_use]
pub fn cached_trust_path(data_dir: &Path) -> PathBuf {
    auth_dir(data_dir).join(CACHE_DIR_NAME).join("trust.cbor")
}

#[must_use]
pub fn cached_offer_path(data_dir: &Path, product: &str, lane: &str) -> PathBuf {
    auth_dir(data_dir)
        .join(CACHE_DIR_NAME)
        .join(format!("{product}-{lane}-offer.cose"))
}

#[must_use]
pub fn staging_dir(data_dir: &Path) -> PathBuf {
    auth_dir(data_dir).join(STAGING_DIR_NAME)
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) -> std::io::Result<()> {
    Ok(())
}

fn check_existing_dir_not_symlink(path: &Path) -> R<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                return refuse(
                    "pq-state-corrupt",
                    format!("{} is a symlink or not a directory", path.display()),
                );
            }
            Ok(true)
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => refuse(
            "pq-state-corrupt",
            format!("cannot inspect {}", path.display()),
        ),
    }
}

fn sync_dir_path(dir: &Path) -> R<()> {
    #[cfg(unix)]
    {
        File::open(dir)
            .and_then(|d| d.sync_all())
            .map_err(|_| Refusal {
                code: "pq-state-io",
                detail: format!("cannot sync directory {}", dir.display()),
            })?;
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
    }
    Ok(())
}

fn ensure_private_dir(path: &Path) -> R<()> {
    if !check_existing_dir_not_symlink(path)? {
        fs::create_dir_all(path).map_err(|_| Refusal {
            code: "pq-state-io",
            detail: format!("cannot create {}", path.display()),
        })?;
        check_existing_dir_not_symlink(path)?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            sync_dir_path(parent)?;
        }
    }
    set_mode(path, 0o700).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: format!("cannot set permissions on {}", path.display()),
    })?;
    Ok(())
}

fn check_regular_if_exists(path: &Path) -> R<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return refuse(
                    "pq-state-corrupt",
                    format!("{} is a symlink or not a regular file", path.display()),
                );
            }
            Ok(true)
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => refuse(
            "pq-state-corrupt",
            format!("cannot inspect {}", path.display()),
        ),
    }
}

fn open_lock_file_for_write(data_dir: &Path) -> R<File> {
    if !check_existing_dir_not_symlink(data_dir)? {
        fs::create_dir_all(data_dir).map_err(|_| Refusal {
            code: "pq-state-io",
            detail: format!("cannot create {}", data_dir.display()),
        })?;
        check_existing_dir_not_symlink(data_dir)?;
    }
    let dir = auth_dir(data_dir);
    ensure_private_dir(&dir)?;
    let lock_path = dir.join(LOCK_FILENAME);
    let _ = check_regular_if_exists(&lock_path)?;
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let file = opts.open(&lock_path).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot open update-auth lock file".to_owned(),
    })?;
    let _ = set_mode(&lock_path, 0o600);
    // Persistent advisory lock file: intentionally never unlinked on release.
    file.lock().map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot lock update-auth state".to_owned(),
    })?;
    Ok(file)
}

/// Try to acquire the per-install mutation lock (`install.lock`) without
/// blocking. Kept strictly separate from `update-auth.lock` so authority
/// refreshes (`--check`, `--verify-trust`, `--verify-target`, advisories) stay
/// independent of in-flight installer executions. Returns `Ok(None)` when
/// another manual or unattended update already holds the lock.
pub fn try_acquire_install_lock(data_dir: &Path) -> R<Option<File>> {
    if !check_existing_dir_not_symlink(data_dir)? {
        fs::create_dir_all(data_dir).map_err(|_| Refusal {
            code: "pq-state-io",
            detail: format!("cannot create {}", data_dir.display()),
        })?;
        check_existing_dir_not_symlink(data_dir)?;
    }
    let dir = auth_dir(data_dir);
    ensure_private_dir(&dir)?;
    let lock_path = dir.join(INSTALL_LOCK_FILENAME);
    let _ = check_regular_if_exists(&lock_path)?;
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let file = opts.open(&lock_path).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot open update-auth install lock file".to_owned(),
    })?;
    let _ = set_mode(&lock_path, 0o600);
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(_)) => {
            refuse("pq-state-io", "cannot acquire update-auth install lock")
        }
    }
}

fn read_state_unlocked(data_dir: &Path, pin: &Root) -> R<Option<PersistedState>> {
    let path = state_path(data_dir);
    if !check_regular_if_exists(&path)? {
        return Ok(None);
    }
    let meta = fs::symlink_metadata(&path).map_err(|_| Refusal {
        code: "pq-state-corrupt",
        detail: "cannot inspect state.json".to_owned(),
    })?;
    if meta.len() > MAX_STATE_BYTES {
        return refuse("pq-state-corrupt", "state.json exceeds maximum size");
    }
    let bytes = fs::read(&path).map_err(|_| Refusal {
        code: "pq-state-corrupt",
        detail: "cannot read state.json".to_owned(),
    })?;
    let state: PersistedState = serde_json::from_slice(&bytes).map_err(|_| Refusal {
        code: "pq-state-corrupt",
        detail: "state.json is malformed".to_owned(),
    })?;
    state.validate(pin)?;
    Ok(Some(state))
}

fn write_private_atomic(dest: &Path, bytes: &[u8]) -> R<()> {
    let parent = dest.parent().ok_or_else(|| Refusal {
        code: "pq-state-io",
        detail: "destination has no parent directory".to_owned(),
    })?;
    ensure_private_dir(parent)?;
    let _ = check_regular_if_exists(dest)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = dest.file_name().and_then(|n| n.to_str()).unwrap_or("state");
    let pid = std::process::id();
    let mut attempt: u32 = 0;
    let (mut file, tmp) = loop {
        let candidate = parent.join(format!(".{base}.tmp.{pid}.{nanos}.{attempt}"));
        let mut opts = OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        match opts.open(&candidate) {
            Ok(f) => break (f, candidate),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists && attempt < 32 => {
                attempt += 1;
            }
            Err(_) => {
                return refuse(
                    "pq-state-io",
                    format!("cannot create temporary file beside {}", dest.display()),
                );
            }
        }
    };
    let write_res = (|| -> std::io::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    drop(file);
    if write_res.is_err() {
        let _ = fs::remove_file(&tmp);
        return refuse(
            "pq-state-io",
            format!("cannot write temporary file for {}", dest.display()),
        );
    }
    let _ = set_mode(&tmp, 0o600);
    if fs::rename(&tmp, dest).is_err() {
        let _ = fs::remove_file(&tmp);
        return refuse(
            "pq-state-io",
            format!("cannot atomically replace {}", dest.display()),
        );
    }
    sync_dir_path(parent)?;
    Ok(())
}

/// Read persisted state under a short shared lock without creating directories
/// when `update-auth/` does not exist yet. Fails closed on corrupt/symlinked state.
pub fn read_state(data_dir: &Path, pin: &Root) -> R<Option<PersistedState>> {
    if !check_existing_dir_not_symlink(data_dir)? {
        return Ok(None);
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return Ok(None);
    }
    let lock_path = dir.join(LOCK_FILENAME);
    let _guard = if check_regular_if_exists(&lock_path)? {
        let file = File::open(&lock_path).map_err(|_| Refusal {
            code: "pq-state-corrupt",
            detail: "cannot open update-auth lock file".to_owned(),
        })?;
        file.lock_shared().map_err(|_| Refusal {
            code: "pq-state-io",
            detail: "cannot acquire shared update-auth lock".to_owned(),
        })?;
        Some(file)
    } else {
        None
    };
    read_state_unlocked(data_dir, pin)
}

/// Return the active trusted root (persisted rotated root if present, else `pin`).
pub fn load_trusted_root(data_dir: &Path, pin: &Root) -> R<Root> {
    match read_state(data_dir, pin)? {
        Some(state) => state.trusted_root(pin),
        None => Ok(pin.clone()),
    }
}

fn mutate_state<T>(
    data_dir: &Path,
    pin: &Root,
    f: impl FnOnce(&mut PersistedState) -> R<T>,
) -> R<T> {
    let _lock = open_lock_file_for_write(data_dir)?;
    let mut state = match read_state_unlocked(data_dir, pin)? {
        Some(existing) => existing,
        None => PersistedState::from_root(pin),
    };
    let out = f(&mut state)?;
    state.validate(pin)?;
    let encoded = serde_json::to_vec_pretty(&state).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot serialize update-auth state".to_owned(),
    })?;
    write_private_atomic(&state_path(data_dir), &encoded)?;
    Ok(out)
}

/// Stage 1 watermark commit: once `trust.cbor` verifies cryptographically,
/// persist any root transition or policy generation advance immediately so
/// revocations cannot be rolled back by aborting a later fetch/check.
pub fn commit_verified_trust(
    data_dir: &Path,
    pin: &Root,
    trust_bytes: &[u8],
    verified_root: &Root,
    verified_policy: &Policy,
    policy_bytes: &[u8],
) -> R<PathBuf> {
    let policy_digest = hex(&sha256(policy_bytes));
    let cache_path = cached_trust_path(data_dir);
    mutate_state(data_dir, pin, |state| {
        if verified_root.generation < state.root_generation {
            return refuse("policy-root", "trust bundle regresses root generation");
        }
        if verified_root.generation == state.root_generation
            && hex(&verified_root.kid) != state.root_kid
        {
            return refuse(
                "policy-root",
                "trust bundle root key disagrees with persisted root at same generation",
            );
        }
        if verified_policy.generation < state.policy_generation {
            return refuse(
                "policy-rollback",
                "policy generation is lower than the persisted generation",
            );
        }
        if verified_policy.generation == state.policy_generation
            && state.policy_generation > 0
            && state.policy_sha256 != policy_digest
        {
            return refuse(
                "policy-conflict",
                "policy bytes differ from the previously accepted policy at the same generation",
            );
        }
        let cache_dir = auth_dir(data_dir).join(CACHE_DIR_NAME);
        ensure_private_dir(&cache_dir)?;
        write_private_atomic(&cache_path, trust_bytes)?;
        if verified_root.generation > state.root_generation {
            if verified_root.public_key.len() != PUBLIC_KEY_LEN
                || kid_of(&verified_root.public_key) != verified_root.kid
            {
                return refuse("policy-root", "verified root key is invalid");
            }
            state.root_generation = verified_root.generation;
            state.root_kid = hex(&verified_root.kid);
            state.root_public_key_hex = hex(&verified_root.public_key);
        }
        if verified_policy.generation > state.policy_generation {
            state.policy_generation = verified_policy.generation;
            state.policy_sha256 = policy_digest;
        }
        Ok(())
    })?;
    Ok(cache_path)
}

/// Check that a candidate release does not regress against a recorded floor.
pub fn check_floor_forward(
    existing: &ReleaseFloor,
    candidate_key: ([u64; 3], u64),
    candidate_journal: [u64; 3],
    candidate_desktop: Option<[u64; 3]>,
) -> R<()> {
    if candidate_key < existing.key() {
        return refuse(
            "downgrade-refused",
            "candidate platform coordinate is older than the accepted floor",
        );
    }
    if candidate_journal < existing.journal_version {
        return refuse(
            "downgrade-refused",
            "candidate journal version is older than the accepted floor",
        );
    }
    if let Some(prev_desktop) = existing.desktop_version {
        match candidate_desktop {
            Some(cand_desktop) if cand_desktop < prev_desktop => {
                return refuse(
                    "downgrade-refused",
                    "candidate desktop version is older than the accepted floor",
                );
            }
            None => {
                return refuse(
                    "downgrade-refused",
                    "candidate omits desktop component below the accepted floor",
                );
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_persisted_policy_matches(
    state: &PersistedState,
    verified_policy_generation: u64,
    verified_policy_digest: &str,
) -> R<()> {
    if state.policy_generation == 0 || state.policy_sha256.is_empty() {
        return refuse(
            "policy-stale",
            "persisted trust state has no committed policy matching this verification",
        );
    }
    if state.policy_generation != verified_policy_generation {
        return refuse(
            "policy-stale",
            format!(
                "persisted policy generation {} changed from verifying generation {} before commit",
                state.policy_generation, verified_policy_generation
            ),
        );
    }
    if state.policy_sha256 != verified_policy_digest {
        return refuse(
            "policy-conflict",
            "persisted policy digest conflicts with verifying policy at the same generation",
        );
    }
    Ok(())
}

/// Stage 2 watermark commit: called only AFTER `offer.cose`, `latest`,
/// `platform.json{,.minisig}`, mandatory advisory, and forward-only checks all succeed.
/// Verifies under exclusive lock that the persisted policy still matches the
/// policy that authenticated `offer` (returning `policy-stale` if a concurrent
/// refresh advanced policy/revocations so callers can retry cleanly).
/// Advances `accepted_release` without modifying `installed_release`.
#[allow(clippy::too_many_arguments)]
pub fn commit_verified_offer(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    verified_policy: &Policy,
    verified_policy_bytes: &[u8],
    offer_bytes: &[u8],
    offer: &Offer,
    advisory: Option<(u64, &[u8])>,
    desktop_version: Option<[u64; 3]>,
) -> R<PathBuf> {
    let policy_digest = hex(&sha256(verified_policy_bytes));
    let offer_digest = hex(&sha256(offer_bytes));
    let adv_pair = advisory.map(|(seq, bytes)| (seq, hex(&sha256(bytes))));
    let cache_path = cached_offer_path(data_dir, &offer.product, lane);
    mutate_state(data_dir, pin, |state| {
        check_persisted_policy_matches(state, verified_policy.generation, &policy_digest)?;
        let entry = state
            .lanes
            .entry(lane_key(&offer.product, lane))
            .or_default();
        if offer.sequence < entry.highest_offer_sequence {
            return refuse(
                "offer-rollback",
                "offer sequence is lower than the persisted sequence",
            );
        }
        if offer.sequence == entry.highest_offer_sequence
            && entry.highest_offer_sequence > 0
            && entry.highest_offer_sha256 != offer_digest
        {
            return refuse(
                "offer-conflict",
                "offer bytes differ from the previously accepted offer at the same sequence",
            );
        }
        match (
            entry.highest_advisory_sequence,
            entry.highest_advisory_sha256.as_deref(),
            adv_pair.as_ref(),
        ) {
            (Some(_), _, None) => {
                return refuse(
                    "advisory-missing",
                    "offer omitted security advisory after one was already accepted",
                );
            }
            (Some(prev_seq), Some(prev_sha), Some((cand_seq, cand_sha))) => {
                match cand_seq.cmp(&prev_seq) {
                    Ordering::Less => {
                        return refuse(
                            "advisory-rollback",
                            "advisory sequence is lower than the persisted sequence",
                        );
                    }
                    Ordering::Equal if cand_sha != prev_sha => {
                        return refuse(
                            "advisory-conflict",
                            "advisory bytes differ from the previously accepted advisory at the same sequence",
                        );
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        if let Some(ref accepted) = entry.accepted_release {
            check_floor_forward(
                accepted,
                offer.release.key(),
                offer.release.version,
                desktop_version,
            )?;
        }
        if let Some(ref installed) = entry.installed_release {
            check_floor_forward(
                installed,
                offer.release.key(),
                offer.release.version,
                desktop_version,
            )?;
        }
        let cache_dir = auth_dir(data_dir).join(CACHE_DIR_NAME);
        ensure_private_dir(&cache_dir)?;
        write_private_atomic(&cache_path, offer_bytes)?;
        if offer.sequence > entry.highest_offer_sequence {
            entry.highest_offer_sequence = offer.sequence;
            entry.highest_offer_sha256 = offer_digest.clone();
        }
        if let Some((cand_seq, cand_sha)) = adv_pair
            && entry
                .highest_advisory_sequence
                .is_none_or(|prev| cand_seq > prev)
        {
            entry.highest_advisory_sequence = Some(cand_seq);
            entry.highest_advisory_sha256 = Some(cand_sha);
        }
        let new_floor = ReleaseFloor {
            coordinate: offer.release.coordinate.clone(),
            version: offer.release.version,
            revision: offer.release.revision,
            journal_version: offer.release.version,
            desktop_version: max_opt_version(
                entry
                    .accepted_release
                    .as_ref()
                    .and_then(|f| f.desktop_version),
                desktop_version,
            ),
            offer_sha256: offer_digest,
            offer_sequence: offer.sequence,
        };
        let replace_accepted = entry.accepted_release.as_ref().is_none_or(|prev| {
            new_floor.key() > prev.key()
                || new_floor.offer_sequence >= prev.offer_sequence
                || new_floor.desktop_version > prev.desktop_version
        });
        if replace_accepted {
            entry.accepted_release = Some(new_floor);
        }
        Ok(())
    })?;
    Ok(cache_path)
}

/// Stage 2 advisory watermark commit: verifies under exclusive lock that the
/// persisted policy still matches the policy that authenticated `offer`
/// (returning `policy-stale` on concurrent policy advance so callers retry),
/// enforces monotone offer and advisory watermarks without advancing
/// `accepted_release` or `installed_release`, and durably caches `offer.cose`.
#[allow(clippy::too_many_arguments)]
pub fn commit_verified_advisory(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    verified_policy: &Policy,
    verified_policy_bytes: &[u8],
    offer_bytes: &[u8],
    offer: &Offer,
    advisory_sequence: u64,
    advisory_bytes: &[u8],
) -> R<PathBuf> {
    let policy_digest = hex(&sha256(verified_policy_bytes));
    let offer_digest = hex(&sha256(offer_bytes));
    let adv_digest = hex(&sha256(advisory_bytes));
    let cache_path = cached_offer_path(data_dir, &offer.product, lane);
    mutate_state(data_dir, pin, |state| {
        check_persisted_policy_matches(state, verified_policy.generation, &policy_digest)?;
        let entry = state
            .lanes
            .entry(lane_key(&offer.product, lane))
            .or_default();
        if offer.sequence < entry.highest_offer_sequence {
            return refuse(
                "offer-rollback",
                "offer sequence is lower than the persisted sequence",
            );
        }
        if offer.sequence == entry.highest_offer_sequence
            && entry.highest_offer_sequence > 0
            && entry.highest_offer_sha256 != offer_digest
        {
            return refuse(
                "offer-conflict",
                "offer bytes differ from the previously accepted offer at the same sequence",
            );
        }
        if let (Some(prev_seq), Some(prev_sha)) = (
            entry.highest_advisory_sequence,
            entry.highest_advisory_sha256.as_deref(),
        ) {
            match advisory_sequence.cmp(&prev_seq) {
                Ordering::Less => {
                    return refuse(
                        "advisory-rollback",
                        "advisory sequence is lower than the persisted sequence",
                    );
                }
                Ordering::Equal if adv_digest != prev_sha => {
                    return refuse(
                        "advisory-conflict",
                        "advisory bytes differ from the previously accepted advisory at the same sequence",
                    );
                }
                _ => {}
            }
        }
        let cache_dir = auth_dir(data_dir).join(CACHE_DIR_NAME);
        ensure_private_dir(&cache_dir)?;
        write_private_atomic(&cache_path, offer_bytes)?;
        if offer.sequence > entry.highest_offer_sequence {
            entry.highest_offer_sequence = offer.sequence;
            entry.highest_offer_sha256 = offer_digest;
        }
        if entry
            .highest_advisory_sequence
            .is_none_or(|prev| advisory_sequence > prev)
        {
            entry.highest_advisory_sequence = Some(advisory_sequence);
            entry.highest_advisory_sha256 = Some(adv_digest);
        }
        Ok(())
    })?;
    Ok(cache_path)
}

fn max_opt_version(a: Option<[u64; 3]>, b: Option<[u64; 3]>) -> Option<[u64; 3]> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.max(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

/// Record an in-flight install before spawning the installer subprocess.
/// Preserves any concurrent higher watermarks via reload-under-lock.
/// Record `pending_install` for the lane and return any pre-existing pending
/// marker so a zero-mutation pre-activation refusal can restore it rather than
/// discarding an earlier interrupted install.
pub fn record_pending_install(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    pending: PendingInstall,
) -> R<Option<PendingInstall>> {
    mutate_state(data_dir, pin, |state| {
        let entry = state
            .lanes
            .entry(lane_key(PRODUCT_LINUX_TREE, lane))
            .or_default();
        Ok(entry.pending_install.replace(pending))
    })
}

/// Restore `prior` as `pending_install` when the current install-lock holder
/// exits cleanly before activating any component, preserving any earlier
/// interrupted install marker instead of clearing it to `None`.
pub fn restore_pending_install(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    expected_offer_sha256: &str,
    prior: Option<PendingInstall>,
) -> R<()> {
    mutate_state(data_dir, pin, |state| {
        if let Some(entry) = state.lanes.get_mut(&lane_key(PRODUCT_LINUX_TREE, lane))
            && entry
                .pending_install
                .as_ref()
                .is_some_and(|p| p.offer_sha256 == expected_offer_sha256)
        {
            entry.pending_install = prior;
        }
        Ok(())
    })
}

/// Record successful completion of an update after every component group exits 0.
/// Advances `installed_release` monotonically, retains `installed-payload.json`'s
/// authenticated SHA-256 keyed by versioned tree directory name, and clears
/// `pending_install` while preserving any concurrent higher daemon watermarks.
pub fn record_install_completed(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    floor: ReleaseFloor,
    tree_payload: Option<(String, String)>,
) -> R<()> {
    mutate_state(data_dir, pin, |state| {
        let entry = state
            .lanes
            .entry(lane_key(PRODUCT_LINUX_TREE, lane))
            .or_default();
        let should_update = entry.installed_release.as_ref().is_none_or(|prev| {
            floor.key() >= prev.key()
                && floor.journal_version >= prev.journal_version
                && prev
                    .desktop_version
                    .is_none_or(|pd| floor.desktop_version.is_some_and(|cd| cd >= pd))
        });
        if should_update {
            let merged = ReleaseFloor {
                desktop_version: max_opt_version(
                    entry
                        .installed_release
                        .as_ref()
                        .and_then(|f| f.desktop_version),
                    floor.desktop_version,
                ),
                ..floor
            };
            entry.installed_release = Some(merged);
        }
        if let Some((tree_dir_name, payload_sha256)) = tree_payload
            && is_hex64(&payload_sha256)
        {
            entry
                .installed_payload_digests
                .insert(tree_dir_name, payload_sha256);
        }
        entry.pending_install = None;
        Ok(())
    })
}

/// Verify that `tree_dir/share/solstone-journal/installed-payload.json` still
/// matches its retained authenticated digest when recorded for that exact
/// versioned directory name.
pub fn check_installed_payload_digest(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    tree_dir: &Path,
) -> R<()> {
    let Some(state) = read_state(data_dir, pin)? else {
        return Ok(());
    };
    let Some(entry) = state.lane_state(PRODUCT_LINUX_TREE, lane) else {
        return Ok(());
    };
    let Some(dir_name) = tree_dir.file_name().and_then(|n| n.to_str()) else {
        return Ok(());
    };
    let Some(expected) = entry.installed_payload_digests.get(dir_name) else {
        return Ok(());
    };
    let manifest_path = tree_dir.join(solstone_core_installed_payload::INSTALLED_PAYLOAD_MANIFEST);
    let (_, actual) =
        stream_regular_file_sha256(&manifest_path, Some(16 * 1024 * 1024)).map_err(|_| {
            Refusal {
                code: "installed-payload-mismatch",
                detail: "installed payload inventory is missing or unreadable".to_owned(),
            }
        })?;
    if &hex(&actual) != expected {
        return refuse(
            "installed-payload-mismatch",
            "installed payload inventory does not match its authenticated digest",
        );
    }
    Ok(())
}

/// Compute `(tree_dir_name, sha256_hex)` for `prefix/current`'s
/// `share/solstone-journal/installed-payload.json` if present.
#[must_use]
pub fn measure_installed_payload(prefix: &Path) -> Option<(String, String)> {
    let (_, dest) = crate::ownership::positive_tree_release(prefix)?;
    let dir_name = dest.file_name()?.to_str()?.to_owned();
    let manifest_path = dest.join(solstone_core_installed_payload::INSTALLED_PAYLOAD_MANIFEST);
    let (_, digest) = stream_regular_file_sha256(&manifest_path, Some(16 * 1024 * 1024)).ok()?;
    Some((dir_name, hex(&digest)))
}

/// Check policy and offer watermarks for `--verify-target --state-dir <dir>`
/// under a short shared lock. If an in-flight `pending_install` matches the
/// exact offer bytes and the offer still verifies under the current policy
/// (so revoked leaves are still rejected), a benign concurrent sequence bump
/// from a background refresh does not abort the running install.
pub fn check_watermarks_for_target(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    policy: &Policy,
    policy_bytes: &[u8],
    offer: &Offer,
    offer_bytes: &[u8],
) -> R<()> {
    let Some(state) = read_state(data_dir, pin)? else {
        return Ok(());
    };
    let policy_digest = hex(&sha256(policy_bytes));
    if policy.generation < state.policy_generation {
        return refuse(
            "policy-rollback",
            "policy generation is below persisted generation",
        );
    }
    if policy.generation == state.policy_generation
        && state.policy_generation > 0
        && state.policy_sha256 != policy_digest
    {
        return refuse(
            "policy-conflict",
            "policy bytes conflict with persisted generation",
        );
    }
    if let Some(entry) = state.lane_state(&offer.product, lane) {
        let offer_digest = hex(&sha256(offer_bytes));
        let matches_pending = entry
            .pending_install
            .as_ref()
            .is_some_and(|p| p.offer_sha256 == offer_digest && p.offer_sequence == offer.sequence);
        if !matches_pending {
            if offer.sequence < entry.highest_offer_sequence {
                return refuse(
                    "offer-rollback",
                    "offer sequence is below persisted sequence",
                );
            }
            if offer.sequence == entry.highest_offer_sequence
                && entry.highest_offer_sequence > 0
                && entry.highest_offer_sha256 != offer_digest
            {
                return refuse(
                    "offer-conflict",
                    "offer bytes conflict with persisted sequence",
                );
            }
        }
        if let Some(ref installed) = entry.installed_release
            && offer.release.key() < installed.key()
        {
            return refuse(
                "downgrade-refused",
                "offer coordinate is older than installed floor",
            );
        }
    }
    Ok(())
}

/// Write already-authenticated installer bytes into `<data_dir>/update-auth/staging/`
/// (`0700` dir, `0600` file, symlink-safe).
pub fn write_staged_bytes(data_dir: &Path, prefix: &str, bytes: &[u8]) -> R<PathBuf> {
    let dir = staging_dir(data_dir);
    ensure_private_dir(&auth_dir(data_dir))?;
    ensure_private_dir(&dir)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let mut attempt: u32 = 0;
    loop {
        let path = dir.join(format!("{prefix}-{pid}-{nanos}-{attempt}.sh"));
        let mut opts = OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        match opts.open(&path) {
            Ok(mut file) => {
                let res = file.write_all(bytes).and_then(|()| file.sync_all());
                drop(file);
                if res.is_err() {
                    let _ = fs::remove_file(&path);
                    return refuse("pq-state-io", "failed writing staged installer script");
                }
                let _ = set_mode(&path, 0o600);
                sync_dir_path(&dir)?;
                return Ok(path);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists && attempt < 32 => {
                attempt += 1;
            }
            Err(_) => {
                return refuse("pq-state-io", "failed creating staged installer script");
            }
        }
    }
}

/// Write verified installer bytes into `<data_dir>/update-auth/staging/`
/// (`0700` dir, `0600` file) after verifying `(origin_path, host_arch, len, sha256)`.
pub fn stage_verified_script(
    data_dir: &Path,
    prefix: &str,
    bytes: &[u8],
    offer: &Offer,
    origin_path: &str,
    host_arch: &str,
) -> R<PathBuf> {
    check_target_bytes_for_arch(offer, origin_path, host_arch, bytes)?;
    write_staged_bytes(data_dir, prefix, bytes)
}

/// Ensure authenticated `trust.cbor` and `offer.cose` exist as private regular
/// non-symlink files under `<data_dir>/update-auth/cache/` and return their paths.
pub fn resolve_cached_auth_files(
    data_dir: &Path,
    lane: &str,
    cached_trust: Option<&Path>,
    cached_offer: Option<&Path>,
    trust_bytes: &[u8],
    offer_bytes: &[u8],
) -> R<(PathBuf, PathBuf)> {
    let trust_path = match cached_trust {
        Some(p) if check_regular_if_exists(p)? => p.to_path_buf(),
        _ => {
            if trust_bytes.is_empty() {
                return refuse("pq-missing", "authenticated trust bundle is missing");
            }
            let dest = cached_trust_path(data_dir);
            ensure_private_dir(&auth_dir(data_dir))?;
            write_private_atomic(&dest, trust_bytes)?;
            dest
        }
    };
    let offer_path = match cached_offer {
        Some(p) if check_regular_if_exists(p)? => p.to_path_buf(),
        _ => {
            if offer_bytes.is_empty() {
                return refuse("pq-missing", "authenticated update offer is missing");
            }
            let dest = cached_offer_path(data_dir, PRODUCT_LINUX_TREE, lane);
            ensure_private_dir(&auth_dir(data_dir))?;
            write_private_atomic(&dest, offer_bytes)?;
            dest
        }
    };
    Ok((trust_path, offer_path))
}

/// Parse canonical `X.Y.Z` (no leading zeros) into `[u64; 3]`.
#[must_use]
pub fn parse_semver_tuple(s: &str) -> Option<[u64; 3]> {
    let mut parts = s.split('.');
    let parse_one = |p: &str| -> Option<u64> {
        if p.is_empty() || p.len() > 20 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if p != "0" && p.starts_with('0') {
            return None;
        }
        p.parse::<u64>().ok()
    };
    let a = parse_one(parts.next()?)?;
    let b = parse_one(parts.next()?)?;
    let c = parse_one(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some([a, b, c])
}

/// Parse canonical coordinate `X.Y.Z` (revision 0) or `X.Y.Z-rN` (`N >= 1`, no leading zeros).
#[must_use]
pub fn parse_coordinate_tuple(s: &str) -> Option<([u64; 3], u64)> {
    if let Some((base, rev)) = s.rsplit_once("-r") {
        let ver = parse_semver_tuple(base)?;
        if rev.is_empty()
            || rev.len() > 20
            || rev.starts_with('0')
            || !rev.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let r = rev.parse::<u64>().ok()?;
        (r >= 1).then_some((ver, r))
    } else {
        Some((parse_semver_tuple(s)?, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::profile::{
        AdvisoryRef, Bundle, DAY, PolicySigner, Release, Scope, SigningKey, TYP_POLICY, Target,
        sign_offer, sign1, verify_bundle_with_policy_bytes, verify_offer,
    };

    #[allow(clippy::too_many_arguments)]
    fn mk_bundle_and_offer(
        root: &SigningKey,
        leaf: &SigningKey,
        pol_gen: u64,
        seq: u64,
        coord_ver: [u64; 3],
        rev: u64,
        adv_seq: u64,
        adv_body: &[u8],
    ) -> (Vec<u8>, Vec<u8>) {
        let pol = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: pol_gen,
            issued: 1000,
            expires: 1000 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf.kid,
                public_key: leaf.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: vec![],
        };
        let pol_bytes = sign1(root, TYP_POLICY, &pol.to_payload()).unwrap();
        let bundle = Bundle {
            policy: pol_bytes,
            transitions: vec![],
        }
        .encode();
        let adv_sha = sha256(adv_body);
        let rel = Release::new(coord_ver, rev);
        let offer = Offer {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lane: "release".to_owned(),
            policy_generation: pol_gen,
            sequence: seq,
            issued: 1000,
            expires: 1000 + 10 * DAY,
            release: rel.clone(),
            targets: vec![Target {
                path: format!("solstone/release/{}/install.sh", rel.coordinate),
                kind: "installer".to_owned(),
                arch: "any".to_owned(),
                length: 4,
                sha256: sha256(b"echo"),
            }],
            advisories: vec![AdvisoryRef {
                path: format!("security/advisories/{}.json", hex(&adv_sha)),
                length: adv_body.len() as u64,
                sha256: adv_sha,
                sequence: adv_seq,
            }],
        };
        let offer_bytes = sign_offer(leaf, &offer).unwrap();
        (bundle, offer_bytes)
    }

    #[test]
    fn monotone_watermarks_conflict_refusal_and_distinct_floors() {
        let dir = tempfile::tempdir().unwrap();
        let root = SigningKey::from_label("st-root");
        let leaf1 = SigningKey::from_label("st-leaf1");
        let leaf2 = SigningKey::from_label("st-leaf2");
        let pin = Root::new(1, root.public_key.clone()).unwrap();

        let (b1, o1) = mk_bundle_and_offer(&root, &leaf1, 1, 10, [2, 0, 101], 1, 1, b"adv1");
        let (vr, vp, vp_bytes) = verify_bundle_with_policy_bytes(&b1, &pin, 1100).unwrap();
        let vo = verify_offer(&o1, &vp, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        commit_verified_trust(dir.path(), &pin, &b1, &vr, &vp, &vp_bytes).unwrap();
        commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp,
            &vp_bytes,
            &o1,
            &vo,
            Some((1, b"adv1")),
            Some([2, 0, 64]),
        )
        .unwrap();

        // Persistent lock file stays on disk (never unlinked).
        assert!(auth_dir(dir.path()).join(LOCK_FILENAME).is_file());

        // Permissions are private on Unix.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(auth_dir(dir.path()))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o700
            );
            assert_eq!(
                fs::metadata(state_path(dir.path()))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }

        // Accepted floor advanced; installed floor still None.
        let s = read_state(dir.path(), &pin).unwrap().unwrap();
        let ls = s.lane_state(PRODUCT_LINUX_TREE, "release").unwrap();
        assert_eq!(
            ls.accepted_release.as_ref().unwrap().coordinate,
            "2.0.101-r1"
        );
        assert!(ls.installed_release.is_none());

        // Identical policy and identical offer at same sequence succeed.
        commit_verified_trust(dir.path(), &pin, &b1, &vr, &vp, &vp_bytes).unwrap();
        commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp,
            &vp_bytes,
            &o1,
            &vo,
            Some((1, b"adv1")),
            Some([2, 0, 64]),
        )
        .unwrap();

        // Different offer bytes at SAME sequence refused (offer-conflict).
        let (_, o1_diff) = mk_bundle_and_offer(&root, &leaf1, 1, 10, [2, 0, 101], 2, 1, b"adv1");
        let vo_diff = verify_offer(&o1_diff, &vp, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        assert_eq!(
            commit_verified_offer(
                dir.path(),
                &pin,
                "release",
                &vp,
                &vp_bytes,
                &o1_diff,
                &vo_diff,
                Some((1, b"adv1")),
                Some([2, 0, 64]),
            )
            .unwrap_err()
            .code,
            "offer-conflict"
        );

        // Same advisory sequence with different bytes refused (advisory-conflict).
        let (_, o_adv_diff) =
            mk_bundle_and_offer(&root, &leaf1, 1, 11, [2, 0, 101], 1, 1, b"adv1-tampered");
        let vo_adv_diff =
            verify_offer(&o_adv_diff, &vp, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        assert_eq!(
            commit_verified_offer(
                dir.path(),
                &pin,
                "release",
                &vp,
                &vp_bytes,
                &o_adv_diff,
                &vo_adv_diff,
                Some((1, b"adv1-tampered")),
                Some([2, 0, 64]),
            )
            .unwrap_err()
            .code,
            "advisory-conflict"
        );

        // Lower sequence refused.
        let (_, o_low) = mk_bundle_and_offer(&root, &leaf1, 1, 9, [2, 0, 102], 1, 2, b"adv2");
        let vo_low = verify_offer(&o_low, &vp, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        assert_eq!(
            commit_verified_offer(
                dir.path(),
                &pin,
                "release",
                &vp,
                &vp_bytes,
                &o_low,
                &vo_low,
                Some((2, b"adv2")),
                Some([2, 0, 64]),
            )
            .unwrap_err()
            .code,
            "offer-rollback"
        );

        // Pending install survives until completion; concurrent policy bump preserved on complete.
        record_pending_install(
            dir.path(),
            &pin,
            "release",
            PendingInstall {
                coordinate: "2.0.101-r1".to_owned(),
                journal_version: "2.0.101".to_owned(),
                offer_sha256: hex(&sha256(&o1)),
                offer_sequence: 10,
                started_unix: 1100,
                components: vec!["journal".to_owned(), "desktop".to_owned()],
            },
        )
        .unwrap();

        // Leaf rotation (policy gen 2 revokes leaf1, authorizes leaf2).
        let pol2 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 2,
            issued: 1050,
            expires: 1050 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf2.kid,
                public_key: leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: vec![leaf1.kid],
        };
        let pol2_bytes = sign1(&root, TYP_POLICY, &pol2.to_payload()).unwrap();
        let b2 = Bundle {
            policy: pol2_bytes,
            transitions: vec![],
        }
        .encode();
        let (vr2, vp2, vp2_bytes) = verify_bundle_with_policy_bytes(&b2, &pin, 1100).unwrap();
        commit_verified_trust(dir.path(), &pin, &b2, &vr2, &vp2, &vp2_bytes).unwrap();
        // Cached leaf1 offer is immediately rejected under policy gen 2!
        assert_eq!(
            verify_offer(&o1, &vp2, PRODUCT_LINUX_TREE, "release", 1100)
                .unwrap_err()
                .code,
            "signer-revoked"
        );
        // Completing install preserves policy_generation == 2!
        let floor = ReleaseFloor {
            coordinate: "2.0.101-r1".to_owned(),
            version: [2, 0, 101],
            revision: 1,
            journal_version: [2, 0, 101],
            desktop_version: Some([2, 0, 64]),
            offer_sha256: hex(&sha256(&o1)),
            offer_sequence: 10,
        };
        record_install_completed(
            dir.path(),
            &pin,
            "release",
            floor,
            Some((
                "2.0.101-aaaaaaaaaaaa".to_owned(),
                hex(&sha256(b"payload-1")),
            )),
        )
        .unwrap();
        let s2 = read_state(dir.path(), &pin).unwrap().unwrap();
        assert_eq!(s2.policy_generation, 2);
        let ls2 = s2.lane_state(PRODUCT_LINUX_TREE, "release").unwrap();
        assert!(ls2.pending_install.is_none());
        assert_eq!(
            ls2.installed_release.as_ref().unwrap().coordinate,
            "2.0.101-r1"
        );

        // Multi-group retry: a NEW tree dir (2.0.102-bbbbbbbbbbbb) is not tripped by 2.0.101's digest,
        // while tampering 2.0.101's installed-payload.json IS caught.
        let t101 = dir.path().join("versions/2.0.101-aaaaaaaaaaaa");
        let p101 = t101.join(solstone_core_installed_payload::INSTALLED_PAYLOAD_MANIFEST);
        fs::create_dir_all(p101.parent().unwrap()).unwrap();
        fs::write(&p101, b"payload-1").unwrap();
        check_installed_payload_digest(dir.path(), &pin, "release", &t101).unwrap();
        fs::write(&p101, b"payload-TAMPERED").unwrap();
        assert_eq!(
            check_installed_payload_digest(dir.path(), &pin, "release", &t101)
                .unwrap_err()
                .code,
            "installed-payload-mismatch"
        );
        let t102 = dir.path().join("versions/2.0.102-bbbbbbbbbbbb");
        fs::create_dir_all(&t102).unwrap();
        check_installed_payload_digest(dir.path(), &pin, "release", &t102).unwrap();

        // New offer from replacement leaf2 succeeds without re-verifying leaf1's old offer.
        let (_, o2) = mk_bundle_and_offer(&root, &leaf2, 2, 12, [2, 0, 102], 1, 2, b"adv2");
        let vo2 = verify_offer(&o2, &vp2, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp2,
            &vp2_bytes,
            &o2,
            &vo2,
            Some((2, b"adv2")),
            Some([2, 0, 65]),
        )
        .unwrap();

        // Corrupt state.json fails closed (never resets).
        fs::write(state_path(dir.path()), b"{not valid json").unwrap();
        assert_eq!(
            read_state(dir.path(), &pin).unwrap_err().code,
            "pq-state-corrupt"
        );
    }

    #[test]
    fn commit_offer_and_advisory_reject_stale_missing_or_conflicting_policy() {
        let dir = tempfile::tempdir().unwrap();
        let root = SigningKey::from_label("race-root");
        let leaf1 = SigningKey::from_label("race-leaf1");
        let leaf2 = SigningKey::from_label("race-leaf2");
        let pin = Root::new(1, root.public_key.clone()).unwrap();

        let (b1, o1) = mk_bundle_and_offer(&root, &leaf1, 1, 10, [2, 0, 101], 1, 1, b"adv1");
        let (vr1, vp1, vp1_bytes) = verify_bundle_with_policy_bytes(&b1, &pin, 1100).unwrap();
        let vo1 = verify_offer(&o1, &vp1, PRODUCT_LINUX_TREE, "release", 1100).unwrap();

        // Empty state (no committed policy) refuses with policy-stale.
        assert_eq!(
            commit_verified_offer(
                dir.path(),
                &pin,
                "release",
                &vp1,
                &vp1_bytes,
                &o1,
                &vo1,
                Some((1, b"adv1")),
                Some([2, 0, 64]),
            )
            .unwrap_err()
            .code,
            "policy-stale"
        );
        assert_eq!(
            commit_verified_advisory(
                dir.path(),
                &pin,
                "release",
                &vp1,
                &vp1_bytes,
                &o1,
                &vo1,
                1,
                b"adv1",
            )
            .unwrap_err()
            .code,
            "policy-stale"
        );
        assert!(!cached_offer_path(dir.path(), PRODUCT_LINUX_TREE, "release").exists());

        // Commit gen-1 policy; conflicting same-gen policy digest refuses with policy-conflict.
        commit_verified_trust(dir.path(), &pin, &b1, &vr1, &vp1, &vp1_bytes).unwrap();
        assert_eq!(
            commit_verified_offer(
                dir.path(),
                &pin,
                "release",
                &vp1,
                b"different-policy-bytes",
                &o1,
                &vo1,
                Some((1, b"adv1")),
                Some([2, 0, 64]),
            )
            .unwrap_err()
            .code,
            "policy-conflict"
        );
        assert_eq!(
            commit_verified_advisory(
                dir.path(),
                &pin,
                "release",
                &vp1,
                b"different-policy-bytes",
                &o1,
                &vo1,
                1,
                b"adv1",
            )
            .unwrap_err()
            .code,
            "policy-conflict"
        );

        // Concurrent refresh commits gen-2 policy revoking leaf1 before Stage-2 commit.
        let pol2 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 2,
            issued: 1050,
            expires: 1050 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf2.kid,
                public_key: leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: vec![leaf1.kid],
        };
        let b2 = Bundle {
            policy: sign1(&root, TYP_POLICY, &pol2.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let (vr2, vp2, vp2_bytes) = verify_bundle_with_policy_bytes(&b2, &pin, 1100).unwrap();
        commit_verified_trust(dir.path(), &pin, &b2, &vr2, &vp2, &vp2_bytes).unwrap();

        // Both Stage-2 commits citing gen-1 policy fail closed without writing offer or watermarks.
        assert_eq!(
            commit_verified_offer(
                dir.path(),
                &pin,
                "release",
                &vp1,
                &vp1_bytes,
                &o1,
                &vo1,
                Some((1, b"adv1")),
                Some([2, 0, 64]),
            )
            .unwrap_err()
            .code,
            "policy-stale"
        );
        assert_eq!(
            commit_verified_advisory(
                dir.path(),
                &pin,
                "release",
                &vp1,
                &vp1_bytes,
                &o1,
                &vo1,
                1,
                b"adv1",
            )
            .unwrap_err()
            .code,
            "policy-stale"
        );
        let st = read_state(dir.path(), &pin).unwrap().unwrap();
        assert_eq!(st.policy_generation, 2);
        assert!(st.lane_state(PRODUCT_LINUX_TREE, "release").is_none());
        assert!(!cached_offer_path(dir.path(), PRODUCT_LINUX_TREE, "release").exists());
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_state_dir_and_file_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let root = SigningKey::from_label("sym-root");
        let pin = Root::new(1, root.public_key.clone()).unwrap();
        std::os::unix::fs::symlink(target.path(), auth_dir(dir.path())).unwrap();
        assert_eq!(
            read_state(dir.path(), &pin).unwrap_err().code,
            "pq-state-corrupt"
        );
    }
}
