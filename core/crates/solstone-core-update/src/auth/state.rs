// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable, fail-closed monotone state for `solpbc-update-auth/1`.
//!
//! Layout under `<data_dir>/update-auth/` (`0700` dirs, `0600` files):
//! - `update-auth.lock`: persistent advisory lock file (never unlinked).
//! - `state.json`: versioned state written via temp + `sync_all` + rename +
//!   parent-directory `sync_all`.
//! - `offline-offer-floor.json`: sibling authenticated offline offer floor
//!   preserved across `state.json` rewrites by older clients.
//! - `offline-offers/<offer_sha256>.cose`: raw signed offline offer bytes
//!   re-verified on cached advisory reads (never alters `cache/`).
//! - `cache/trust.cbor`: last authenticated trust bundle (always re-verified on load).
//! - `cache/<product>-<lane>-offer.cose`: last authenticated offer (always re-verified).
//! - `cache/<product>-<lane>-advisory.json`: last authenticated bound security advisory
//!   JSON when the offer binds one (always re-verified).
//! - `cache/<product>-<lane>-advisory.json.minisig`: matching detached minisign signature
//!   (always re-verified).
//! - `staged/<file_name>.offer.cose`: per-staged-package authenticated offer.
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
    AdvisoryRef, CLOCK_SKEW, MAX_BUNDLE_BYTES, MAX_OFFER_BYTES, Offer, PRODUCT_LINUX_TREE,
    PRODUCT_WINDOWS_JOURNAL_AARCH64, PRODUCT_WINDOWS_JOURNAL_X86_64, PUBLIC_KEY_LEN, Policy, R,
    Refusal, Release, Root, authenticate_bundle_with_policy_bytes, check_advisory_ref_canonical,
    check_target_bytes_for_arch, check_target_file_for_arch, hex, kid_of,
    metadata_is_symlink_or_reparse, read_bounded_regular_file, refuse, sha256,
    stream_regular_file_sha256, unhex, verify_bundle_with_policy_bytes,
};

pub const AUTH_DIR_NAME: &str = "update-auth";
pub const STATE_FILENAME: &str = "state.json";
pub const OFFLINE_FLOOR_FILENAME: &str = "offline-offer-floor.json";
pub const OFFLINE_OFFERS_DIR_NAME: &str = "offline-offers";
pub const LOCK_FILENAME: &str = "update-auth.lock";
pub const INSTALL_LOCK_FILENAME: &str = "install.lock";
pub const CACHE_DIR_NAME: &str = "cache";
pub const STAGED_DIR_NAME: &str = "staged";
pub const STAGING_DIR_NAME: &str = "staging";
pub const STATE_SCHEMA_VERSION: u64 = 1;
const MAX_STATE_BYTES: u64 = 512 * 1024;
const MAX_OFFLINE_FLOOR_BYTES: usize = 256 * 1024;
pub const MAX_ADVISORY_BYTES: usize = 64 * 1024;
pub const MAX_ADVISORY_SIG_BYTES: usize = 16 * 1024;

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfflineAdvisoryRef {
    pub path: String,
    pub sequence: u64,
    pub length: u64,
    pub sha256: String,
}

impl OfflineAdvisoryRef {
    fn from_advisory_ref(a: &AdvisoryRef) -> Self {
        Self {
            path: a.path.clone(),
            sequence: a.sequence,
            length: a.length,
            sha256: hex(&a.sha256),
        }
    }

    #[must_use]
    pub fn matches_advisory_ref(&self, a: &AdvisoryRef) -> bool {
        self.path == a.path
            && self.sequence == a.sequence
            && self.length == a.length
            && self.sha256 == hex(&a.sha256)
    }

    fn validate(&self) -> R<()> {
        if self.sequence == 0 {
            return refuse(
                "pq-state-corrupt",
                "offline advisory floor sequence must be at least 1",
            );
        }
        if self.length > MAX_ADVISORY_BYTES as u64 {
            return refuse(
                "pq-state-corrupt",
                "offline advisory floor length exceeds maximum size",
            );
        }
        if !is_hex64(&self.sha256) {
            return refuse(
                "pq-state-corrupt",
                "offline advisory floor digest is malformed",
            );
        }
        let raw = unhex(&self.sha256).ok_or_else(|| Refusal {
            code: "pq-state-corrupt",
            detail: "offline advisory floor digest is malformed".to_owned(),
        })?;
        let sha: [u8; 32] = raw.try_into().map_err(|_| Refusal {
            code: "pq-state-corrupt",
            detail: "offline advisory floor digest has invalid length".to_owned(),
        })?;
        check_advisory_ref_canonical(&AdvisoryRef {
            path: self.path.clone(),
            length: self.length,
            sha256: sha,
            sequence: self.sequence,
        })
        .map_err(|_| Refusal {
            code: "pq-state-corrupt",
            detail: "offline advisory floor reference is not canonical".to_owned(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfflineOfferFloorEntry {
    pub sequence: u64,
    pub offer_sha256: String,
    pub coordinate: String,
    pub version: [u64; 3],
    pub revision: u64,
    pub target_path: String,
    pub target_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prior_target_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advisory: Option<OfflineAdvisoryRef>,
}

impl OfflineOfferFloorEntry {
    #[must_use]
    pub fn key(&self) -> ([u64; 3], u64) {
        (self.version, self.revision)
    }

    #[must_use]
    pub fn as_release_floor(&self) -> ReleaseFloor {
        ReleaseFloor {
            coordinate: self.coordinate.clone(),
            version: self.version,
            revision: self.revision,
            journal_version: self.version,
            desktop_version: None,
            offer_sha256: self.offer_sha256.clone(),
            offer_sequence: self.sequence,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfflineOfferFloor {
    pub v: u64,
    #[serde(default)]
    pub lanes: BTreeMap<String, OfflineOfferFloorEntry>,
}

impl OfflineOfferFloor {
    #[must_use]
    pub fn lane_entry(&self, product: &str, lane: &str) -> Option<&OfflineOfferFloorEntry> {
        self.lanes.get(&lane_key(product, lane))
    }

    fn validate(&self) -> R<()> {
        if self.v != STATE_SCHEMA_VERSION {
            return refuse(
                "pq-state-corrupt",
                "unsupported offline offer floor schema version",
            );
        }
        for (key, entry) in &self.lanes {
            let Some((product, lane)) = key.split_once('/') else {
                return refuse("pq-state-corrupt", "offline offer floor lane key malformed");
            };
            if !matches!(
                product,
                PRODUCT_LINUX_TREE
                    | PRODUCT_WINDOWS_JOURNAL_X86_64
                    | PRODUCT_WINDOWS_JOURNAL_AARCH64
            ) || !matches!(lane, "release" | "staging" | "dev")
            {
                return refuse("pq-state-corrupt", "offline offer floor lane key invalid");
            }
            if entry.sequence == 0 {
                return refuse(
                    "pq-state-corrupt",
                    "offline offer floor sequence must be greater than zero",
                );
            }
            if !is_hex64(&entry.offer_sha256) {
                return refuse(
                    "pq-state-corrupt",
                    "offline offer floor digest is malformed",
                );
            }
            if entry.revision == 0 {
                return refuse(
                    "pq-state-corrupt",
                    "offline offer floor revision must be at least 1",
                );
            }
            let expected_coord = Release::new(entry.version, entry.revision).coordinate;
            if entry.coordinate != expected_coord {
                return refuse(
                    "pq-state-corrupt",
                    "offline offer floor coordinate disagrees with version and revision",
                );
            }
            if product == PRODUCT_LINUX_TREE {
                if entry.target_path
                    != canonical_linux_journal_archive_path(lane, entry.version, "x86_64")
                    && entry.target_path
                        != canonical_linux_journal_archive_path(lane, entry.version, "aarch64")
                {
                    return refuse(
                        "pq-state-corrupt",
                        "offline offer floor target path is not a canonical journal archive",
                    );
                }
            } else if !is_safe_target_rel_path(&entry.target_path) {
                return refuse(
                    "pq-state-corrupt",
                    "offline offer floor target path is not canonical",
                );
            }
            if !is_hex64(&entry.target_sha256) {
                return refuse(
                    "pq-state-corrupt",
                    "offline offer floor target digest is malformed",
                );
            }
            if let Some(ref prior) = entry.prior_target_sha256
                && !is_hex64(prior)
            {
                return refuse(
                    "pq-state-corrupt",
                    "offline offer floor prior target digest is malformed",
                );
            }
            if product == PRODUCT_LINUX_TREE && lane == "release" && entry.advisory.is_none() {
                return refuse(
                    "pq-state-corrupt",
                    "release offline offer floor must record a bound advisory",
                );
            }
            if let Some(ref adv) = entry.advisory {
                adv.validate()?;
            }
        }
        Ok(())
    }
}

/// Canonical standalone Linux Journal archive target path in a `solstone-linux-tree` offer.
#[must_use]
pub fn canonical_linux_journal_archive_path(lane: &str, version: [u64; 3], arch: &str) -> String {
    let [v0, v1, v2] = version;
    format!(
        "solstone-journal/{lane}/{v0}.{v1}.{v2}/solstone-journal-{v0}.{v1}.{v2}-linux-{arch}.tar.gz"
    )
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
pub fn offline_floor_path(data_dir: &Path) -> PathBuf {
    auth_dir(data_dir).join(OFFLINE_FLOOR_FILENAME)
}

#[must_use]
pub fn offline_offers_dir(data_dir: &Path) -> PathBuf {
    auth_dir(data_dir).join(OFFLINE_OFFERS_DIR_NAME)
}

pub fn offline_offer_cose_path(data_dir: &Path, offer_sha256: &str) -> R<PathBuf> {
    if !is_hex64(offer_sha256) {
        return refuse("pq-state-corrupt", "offline offer digest is malformed");
    }
    Ok(offline_offers_dir(data_dir).join(format!("{offer_sha256}.cose")))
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
pub fn cached_advisory_path(data_dir: &Path, product: &str, lane: &str) -> PathBuf {
    auth_dir(data_dir)
        .join(CACHE_DIR_NAME)
        .join(format!("{product}-{lane}-advisory.json"))
}

#[must_use]
pub fn cached_advisory_sig_path(data_dir: &Path, product: &str, lane: &str) -> PathBuf {
    auth_dir(data_dir)
        .join(CACHE_DIR_NAME)
        .join(format!("{product}-{lane}-advisory.json.minisig"))
}

#[must_use]
pub fn staging_dir(data_dir: &Path) -> PathBuf {
    auth_dir(data_dir).join(STAGING_DIR_NAME)
}

#[must_use]
pub fn staged_dir(data_dir: &Path) -> PathBuf {
    auth_dir(data_dir).join(STAGED_DIR_NAME)
}

fn is_plain_staged_filename(file_name: &str) -> bool {
    !file_name.is_empty()
        && !file_name.starts_with('.')
        && !file_name.contains(['/', '\\', ':', '?', '#', '%', '\0'])
}

/// Path to the per-staged-package bound offer under `<data_dir>/update-auth/staged/`.
/// Rejects non-plain package filenames.
pub fn staged_offer_path(data_dir: &Path, file_name: &str) -> R<PathBuf> {
    if !is_plain_staged_filename(file_name) {
        return refuse(
            "pq-state-invalid",
            format!("staged package filename is not plain: {file_name:?}"),
        );
    }
    Ok(staged_dir(data_dir).join(format!("{file_name}.offer.cose")))
}

/// Already-verified security advisory bytes bound by an offer, persisted
/// verbatim beside the lane's cached offer during Stage-2 commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifiedAdvisoryCommit<'a> {
    pub sequence: u64,
    pub document: &'a [u8],
    pub signature: &'a [u8],
}

/// Persisted trust state, authenticated `cache/trust.cbor`, and optional lane
/// cache files read together under a single shared `update-auth.lock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedLaneSnapshot {
    pub state: PersistedState,
    pub root: Root,
    pub policy: Policy,
    pub policy_bytes: Vec<u8>,
    pub offer_bytes: Option<Vec<u8>>,
    pub advisory_document: Option<Vec<u8>>,
    pub advisory_signature: Option<Vec<u8>>,
    pub offline_offer_floor: Option<OfflineOfferFloorEntry>,
    pub offline_offer_cose: Option<Vec<u8>>,
}

/// Persisted trust state paired with the authenticated `cache/trust.cbor`
/// bundle that matched it under a single shared `update-auth.lock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedCachedTrust {
    pub state: PersistedState,
    pub root: Root,
    pub policy: Policy,
    pub policy_bytes: Vec<u8>,
    pub trust_bytes: Vec<u8>,
}

pub(crate) fn is_hex64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_safe_target_rel_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.ends_with('/')
        && !path.contains(['\\', '\0', '?', '#'])
        && !path.bytes().any(|b| b < 0x20 || b == 0x7f)
        && path
            .split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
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
            if metadata_is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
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
            if metadata_is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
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

fn check_opened_lock_regular(file: &File, what: &str) -> R<()> {
    let meta = file.metadata().map_err(|_| Refusal {
        code: "pq-state-corrupt",
        detail: format!("cannot stat opened {what}"),
    })?;
    if metadata_is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return refuse(
            "pq-state-corrupt",
            format!("{what} is a symlink, reparse point, or non-regular file"),
        );
    }
    Ok(())
}

fn open_lock_file_for_read(dir: &Path) -> R<Option<File>> {
    let lock_path = dir.join(LOCK_FILENAME);
    if !check_regular_if_exists(&lock_path)? {
        return Ok(None);
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Keep default read/write/delete share mode so writers can open the lock
        // file handle and block on LockFileEx instead of failing with sharing violation.
        opts.custom_flags(super::profile::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = opts.open(&lock_path).map_err(|_| Refusal {
        code: "pq-state-corrupt",
        detail: "cannot open update-auth lock file".to_owned(),
    })?;
    check_opened_lock_regular(&file, "update-auth lock file")?;
    file.lock_shared().map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot acquire shared update-auth lock".to_owned(),
    })?;
    Ok(Some(file))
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
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(super::profile::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = opts.open(&lock_path).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot open update-auth lock file".to_owned(),
    })?;
    check_opened_lock_regular(&file, "update-auth lock file")?;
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
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(super::profile::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = opts.open(&lock_path).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot open update-auth install lock file".to_owned(),
    })?;
    check_opened_lock_regular(&file, "update-auth install lock file")?;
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
    let bytes = read_bounded_regular_file(&path, MAX_STATE_BYTES as usize, "state.json").map_err(
        |err| Refusal {
            code: "pq-state-corrupt",
            detail: err.detail,
        },
    )?;
    let state: PersistedState = serde_json::from_slice(&bytes).map_err(|_| Refusal {
        code: "pq-state-corrupt",
        detail: "state.json is malformed".to_owned(),
    })?;
    state.validate(pin)?;
    Ok(Some(state))
}

fn read_offline_floor_unlocked(data_dir: &Path) -> R<Option<OfflineOfferFloor>> {
    let path = offline_floor_path(data_dir);
    if !check_regular_if_exists(&path)? {
        return Ok(None);
    }
    let bytes = read_bounded_regular_file(&path, MAX_OFFLINE_FLOOR_BYTES, OFFLINE_FLOOR_FILENAME)
        .map_err(|err| Refusal {
        code: "pq-state-corrupt",
        detail: err.detail,
    })?;
    let floor: OfflineOfferFloor = serde_json::from_slice(&bytes).map_err(|_| Refusal {
        code: "pq-state-corrupt",
        detail: "offline-offer-floor.json is malformed".to_owned(),
    })?;
    floor.validate()?;
    Ok(Some(floor))
}

fn read_offline_offer_cose_unlocked(data_dir: &Path, entry: &OfflineOfferFloorEntry) -> R<Vec<u8>> {
    let dir = offline_offers_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return refuse(
            "pq-state-corrupt",
            "offline offer archive directory is missing",
        );
    }
    let path = offline_offer_cose_path(data_dir, &entry.offer_sha256)?;
    if !check_regular_if_exists(&path)? {
        return refuse(
            "pq-state-corrupt",
            "persisted offline offer file is missing",
        );
    }
    let bytes = read_bounded_regular_file(&path, MAX_OFFER_BYTES, "persisted offline offer")
        .map_err(|err| Refusal {
            code: "pq-state-corrupt",
            detail: err.detail,
        })?;
    if hex(&sha256(&bytes)) != entry.offer_sha256 {
        return refuse(
            "pq-state-corrupt",
            "persisted offline offer digest disagrees with offline-offer-floor.json",
        );
    }
    Ok(bytes)
}

fn prune_unreferenced_offline_offers_unlocked(data_dir: &Path, floor: &OfflineOfferFloor) {
    let dir = offline_offers_dir(data_dir);
    let Ok(rd) = fs::read_dir(&dir) else {
        return;
    };
    let keep: std::collections::BTreeSet<String> = floor
        .lanes
        .values()
        .map(|e| format!("{}.cose", e.offer_sha256))
        .collect();
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata_is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name.ends_with(".cose") && !keep.contains(&name) {
            let _ = fs::remove_file(&path);
        }
    }
}

pub(crate) fn check_advisory_against_offline_entry(
    offline: &OfflineOfferFloorEntry,
    cand: Option<&AdvisoryRef>,
) -> R<()> {
    match (offline.advisory.as_ref(), cand) {
        (Some(_), None) => refuse(
            "advisory-missing",
            "offer omitted security advisory after one was persisted in offline floor",
        ),
        (Some(prev), Some(c)) => match c.sequence.cmp(&prev.sequence) {
            Ordering::Less => refuse(
                "advisory-rollback",
                "advisory sequence is lower than persisted offline floor",
            ),
            Ordering::Equal
                if c.path != prev.path
                    || c.length != prev.length
                    || hex(&c.sha256) != prev.sha256 =>
            {
                refuse(
                    "advisory-conflict",
                    "advisory reference conflicts with persisted offline floor at the same sequence",
                )
            }
            _ => Ok(()),
        },
        (None, _) => Ok(()),
    }
}

fn check_offer_against_offline_entry(
    offline: &OfflineOfferFloorEntry,
    offer: &Offer,
    offer_digest: &str,
    check_release_floor: bool,
) -> R<()> {
    if offer.sequence < offline.sequence {
        return refuse(
            "offer-rollback",
            "offer sequence is lower than persisted offline floor",
        );
    }
    if offer.sequence == offline.sequence && offer_digest != offline.offer_sha256 {
        return refuse(
            "offer-conflict",
            "offer bytes conflict with persisted offline floor at the same sequence",
        );
    }
    check_advisory_against_offline_entry(offline, offer.advisories.first())?;
    if check_release_floor
        && (offer.release.key() < offline.key() || offer.release.version < offline.version)
    {
        return refuse(
            "downgrade-refused",
            "offer coordinate is older than persisted offline floor",
        );
    }
    Ok(())
}

#[cfg(windows)]
fn is_transient_windows_sharing_error(err: &std::io::Error) -> bool {
    err.kind() == std::io::ErrorKind::PermissionDenied
        || matches!(err.raw_os_error(), Some(32 | 33))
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
    rename_over_regular(&tmp, dest)?;
    sync_dir_path(parent)?;
    Ok(())
}

#[cfg(windows)]
fn rename_over_regular(tmp: &Path, dest: &Path) -> R<()> {
    let mut attempt: u32 = 0;
    loop {
        if let Err(err) = check_regular_if_exists(dest) {
            let _ = fs::remove_file(tmp);
            return Err(err);
        }
        match fs::rename(tmp, dest) {
            Ok(()) => return Ok(()),
            Err(err) if attempt < 3 && is_transient_windows_sharing_error(&err) => {
                attempt += 1;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(_) => {
                let _ = fs::remove_file(tmp);
                return refuse(
                    "pq-state-io",
                    format!("cannot atomically replace {}", dest.display()),
                );
            }
        }
    }
}

#[cfg(not(windows))]
fn rename_over_regular(tmp: &Path, dest: &Path) -> R<()> {
    if let Err(err) = check_regular_if_exists(dest) {
        let _ = fs::remove_file(tmp);
        return Err(err);
    }
    if fs::rename(tmp, dest).is_err() {
        let _ = fs::remove_file(tmp);
        return refuse(
            "pq-state-io",
            format!("cannot atomically replace {}", dest.display()),
        );
    }
    Ok(())
}

/// Read persisted state and sibling offline offer floor together under one
/// shared lock without creating directories when `update-auth/` does not exist.
/// Fails closed on corrupt or symlinked files.
pub fn read_state_and_offline_floor(
    data_dir: &Path,
    pin: &Root,
) -> R<(Option<PersistedState>, Option<OfflineOfferFloor>)> {
    if !check_existing_dir_not_symlink(data_dir)? {
        return Ok((None, None));
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return Ok((None, None));
    }
    let _guard = open_lock_file_for_read(&dir)?;
    let state = read_state_unlocked(data_dir, pin)?;
    let offline = read_offline_floor_unlocked(data_dir)?;
    Ok((state, offline))
}

/// Read persisted sibling offline offer floor under a short shared lock without
/// creating directories when `update-auth/` does not exist yet.
pub fn read_offline_floor(data_dir: &Path) -> R<Option<OfflineOfferFloor>> {
    if !check_existing_dir_not_symlink(data_dir)? {
        return Ok(None);
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return Ok(None);
    }
    let _guard = open_lock_file_for_read(&dir)?;
    read_offline_floor_unlocked(data_dir)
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
    let _guard = open_lock_file_for_read(&dir)?;
    read_state_unlocked(data_dir, pin)
}

/// Under a single shared `update-auth.lock`, read both `state.json` and
/// `cache/trust.cbor`, authenticate the bundle without evaluating expiry, and
/// assert exact equality against `state.json` (`root_generation`, `root_kid`,
/// `policy_generation`, and `policy_sha256`).
pub fn load_authenticated_cached_trust(data_dir: &Path, pin: &Root) -> R<AuthenticatedCachedTrust> {
    if !check_existing_dir_not_symlink(data_dir)? {
        return refuse("pq-missing", "update-auth data directory is missing");
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return refuse("pq-missing", "update-auth directory is missing");
    }
    let _guard = open_lock_file_for_read(&dir)?;
    let Some(state) = read_state_unlocked(data_dir, pin)? else {
        return refuse("pq-missing", "update-auth state.json is missing");
    };
    if state.policy_generation == 0 || state.policy_sha256.is_empty() {
        return refuse(
            "pq-missing",
            "update-auth state has no committed policy yet",
        );
    }
    let cache_dir = dir.join(CACHE_DIR_NAME);
    if !check_existing_dir_not_symlink(&cache_dir)? {
        return refuse("pq-missing", "cached trust bundle directory is missing");
    }
    let trust_path = cached_trust_path(data_dir);
    if !check_regular_if_exists(&trust_path)? {
        return refuse("pq-missing", "cached trust bundle is missing");
    }
    let trust_bytes = read_bounded_regular_file(&trust_path, MAX_BUNDLE_BYTES, "cached trust")?;
    let (root, policy, policy_bytes) = authenticate_bundle_with_policy_bytes(&trust_bytes, pin)?;
    if root.generation != state.root_generation || hex(&root.kid) != state.root_kid {
        return refuse(
            "policy-root",
            "cached trust bundle root disagrees with persisted state",
        );
    }
    if policy.generation < state.policy_generation {
        return refuse(
            "policy-rollback",
            "cached trust bundle policy generation is lower than persisted state",
        );
    }
    if policy.generation > state.policy_generation {
        return refuse(
            "policy-conflict",
            "cached trust bundle policy generation exceeds persisted state",
        );
    }
    if hex(&sha256(&policy_bytes)) != state.policy_sha256 {
        return refuse(
            "policy-conflict",
            "cached trust bundle policy digest disagrees with persisted state",
        );
    }
    Ok(AuthenticatedCachedTrust {
        state,
        root,
        policy,
        policy_bytes,
        trust_bytes,
    })
}

/// Authenticate cached trust against `state.json` under a single shared lock
/// (checking exact root/policy equality before expiry), then check policy
/// freshness against `now`.
pub fn load_verified_cached_trust(
    data_dir: &Path,
    pin: &Root,
    now: u64,
) -> R<AuthenticatedCachedTrust> {
    let cached = load_authenticated_cached_trust(data_dir, pin)?;
    if cached.policy.issued > now.saturating_add(CLOCK_SKEW) {
        return refuse("policy-future", "cached policy issued in the future");
    }
    if now >= cached.policy.expires {
        return refuse("policy-expired", "cached policy has expired");
    }
    Ok(cached)
}

fn read_optional_cache_file(path: &Path, max_bytes: usize, what: &str) -> R<Option<Vec<u8>>> {
    if !check_regular_if_exists(path)? {
        return Ok(None);
    }
    read_bounded_regular_file(path, max_bytes, what).map(Some)
}

/// Under a single shared `update-auth.lock`, read `state.json`, authenticate
/// `cache/trust.cbor` against `state.trusted_root(pin)`, verify exact root and
/// policy equality against `state.json` before evaluating policy expiry, and
/// inspect every optional lane cache file (`offer.cose`, `advisory.json`,
/// `advisory.json.minisig`) so a symlinked, non-regular, or oversized sibling
/// fails closed rather than being masked by an absent file.
pub fn load_cached_lane_snapshot(
    data_dir: &Path,
    pin: &Root,
    product: &str,
    lane: &str,
    now: u64,
) -> R<CachedLaneSnapshot> {
    if !check_existing_dir_not_symlink(data_dir)? {
        return refuse(
            "pq-missing",
            "no authenticated trust state persisted under update-auth/",
        );
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return refuse(
            "pq-missing",
            "no authenticated trust state persisted under update-auth/",
        );
    }
    let _guard = open_lock_file_for_read(&dir)?;
    let Some(state) = read_state_unlocked(data_dir, pin)? else {
        return refuse(
            "pq-missing",
            "no authenticated trust state persisted under update-auth/",
        );
    };
    if state.policy_generation == 0 || state.policy_sha256.is_empty() {
        return refuse(
            "pq-missing",
            "persisted trust state has no authenticated policy",
        );
    }
    let cache_dir = dir.join(CACHE_DIR_NAME);
    if !check_existing_dir_not_symlink(&cache_dir)? {
        return refuse("pq-missing", "cached trust bundle directory is missing");
    }
    let trust_path = cached_trust_path(data_dir);
    if !check_regular_if_exists(&trust_path)? {
        return refuse("pq-missing", "cached trust bundle is missing");
    }
    let trust_bytes =
        read_bounded_regular_file(&trust_path, MAX_BUNDLE_BYTES, "cached trust bundle")?;
    let trusted_root = state.trusted_root(pin)?;
    let (root, policy, policy_bytes) =
        authenticate_bundle_with_policy_bytes(&trust_bytes, &trusted_root)?;
    if root.generation != state.root_generation || hex(&root.kid) != state.root_kid {
        return refuse(
            "policy-root",
            "cached trust bundle root disagrees with persisted state",
        );
    }
    if policy.generation < state.policy_generation {
        return refuse(
            "policy-rollback",
            "cached trust bundle policy is older than persisted state",
        );
    }
    if policy.generation > state.policy_generation {
        return refuse(
            "policy-conflict",
            "cached trust bundle policy generation exceeds persisted state",
        );
    }
    if hex(&sha256(&policy_bytes)) != state.policy_sha256 {
        return refuse(
            "policy-conflict",
            "cached trust bundle policy digest conflicts with persisted state",
        );
    }
    if policy.issued > now.saturating_add(CLOCK_SKEW) {
        return refuse("policy-future", "cached policy issued in the future");
    }
    if now >= policy.expires {
        return refuse("policy-expired", "cached policy has expired");
    }
    let offer_bytes = read_optional_cache_file(
        &cached_offer_path(data_dir, product, lane),
        MAX_OFFER_BYTES,
        "cached lane offer",
    )?;
    let advisory_document = read_optional_cache_file(
        &cached_advisory_path(data_dir, product, lane),
        MAX_ADVISORY_BYTES,
        "cached lane advisory",
    )?;
    let advisory_signature = read_optional_cache_file(
        &cached_advisory_sig_path(data_dir, product, lane),
        MAX_ADVISORY_SIG_BYTES,
        "cached lane advisory signature",
    )?;
    let offline_offer_floor = read_offline_floor_unlocked(data_dir)?
        .and_then(|mut floor| floor.lanes.remove(&lane_key(product, lane)));
    let offline_offer_cose = match offline_offer_floor.as_ref() {
        Some(entry) => Some(read_offline_offer_cose_unlocked(data_dir, entry)?),
        None => None,
    };
    Ok(CachedLaneSnapshot {
        state,
        root,
        policy,
        policy_bytes,
        offer_bytes,
        advisory_document,
        advisory_signature,
        offline_offer_floor,
        offline_offer_cose,
    })
}

/// Advance `installed_release` monotonically for `(product, lane)` without
/// clobbering higher watermarks. Fails closed if `state.json` is corrupt or symlinked.
pub fn record_installed_floor_for_product(
    data_dir: &Path,
    pin: &Root,
    product: &str,
    lane: &str,
    version: [u64; 3],
    revision: u64,
) -> R<()> {
    let _lock = open_lock_file_for_write(data_dir)?;
    let existing = read_state_unlocked(data_dir, pin)?;
    let candidate = Release::new(version, revision);
    let key = lane_key(product, lane);
    if let Some(ref state) = existing
        && let Some(entry) = state.lanes.get(&key)
        && let Some(ref prev) = entry.installed_release
        && prev.key() >= candidate.key()
        && prev.journal_version >= version
    {
        return Ok(());
    }
    let mut state = existing.unwrap_or_else(|| PersistedState::from_root(pin));
    let entry = state.lanes.entry(key).or_default();
    let next_key = entry
        .installed_release
        .as_ref()
        .map_or(candidate.key(), |prev| prev.key().max(candidate.key()));
    let next_rel = Release::new(next_key.0, next_key.1);
    let next_journal = entry
        .installed_release
        .as_ref()
        .map_or(version, |prev| prev.journal_version.max(version));
    let desktop_version = entry
        .installed_release
        .as_ref()
        .and_then(|prev| prev.desktop_version);
    let (offer_sha256, offer_sequence) = entry
        .accepted_release
        .as_ref()
        .filter(|acc| acc.key() == next_key)
        .map(|acc| (acc.offer_sha256.clone(), acc.offer_sequence))
        .unwrap_or_else(|| (String::new(), 0));
    entry.installed_release = Some(ReleaseFloor {
        coordinate: next_rel.coordinate,
        version: next_rel.version,
        revision: next_rel.revision,
        journal_version: next_journal,
        desktop_version,
        offer_sha256,
        offer_sequence,
    });
    state.validate(pin)?;
    let encoded = serde_json::to_vec_pretty(&state).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot serialize update-auth state".to_owned(),
    })?;
    write_private_atomic(&state_path(data_dir), &encoded)
}

/// Read `cache/<product>-<lane>-offer.cose` under shared `update-auth.lock`.
pub fn read_cached_offer(data_dir: &Path, product: &str, lane: &str) -> R<Option<Vec<u8>>> {
    if !check_existing_dir_not_symlink(data_dir)? {
        return Ok(None);
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return Ok(None);
    }
    let _guard = open_lock_file_for_read(&dir)?;
    let cache_dir = dir.join(CACHE_DIR_NAME);
    if !check_existing_dir_not_symlink(&cache_dir)? {
        return Ok(None);
    }
    let path = cached_offer_path(data_dir, product, lane);
    if !check_regular_if_exists(&path)? {
        return Ok(None);
    }
    read_bounded_regular_file(&path, MAX_OFFER_BYTES, "cached offer").map(Some)
}

/// Atomically persist `<data_dir>/update-auth/staged/<file_name>.offer.cose`
/// under exclusive `update-auth.lock`.
pub fn write_staged_offer(data_dir: &Path, file_name: &str, offer_bytes: &[u8]) -> R<PathBuf> {
    let path = staged_offer_path(data_dir, file_name)?;
    if offer_bytes.len() > MAX_OFFER_BYTES {
        return refuse(
            "too-large",
            format!("staged offer exceeds limit of {MAX_OFFER_BYTES} bytes"),
        );
    }
    let _lock = open_lock_file_for_write(data_dir)?;
    ensure_private_dir(&staged_dir(data_dir))?;
    write_private_atomic(&path, offer_bytes)?;
    Ok(path)
}

/// Read `<data_dir>/update-auth/staged/<file_name>.offer.cose` under shared
/// `update-auth.lock`.
pub fn read_staged_offer(data_dir: &Path, file_name: &str) -> R<Option<Vec<u8>>> {
    let path = staged_offer_path(data_dir, file_name)?;
    if !check_existing_dir_not_symlink(data_dir)? {
        return Ok(None);
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return Ok(None);
    }
    let _guard = open_lock_file_for_read(&dir)?;
    let sdir = staged_dir(data_dir);
    if !check_existing_dir_not_symlink(&sdir)? {
        return Ok(None);
    }
    if !check_regular_if_exists(&path)? {
        return Ok(None);
    }
    read_bounded_regular_file(&path, MAX_OFFER_BYTES, "staged offer").map(Some)
}

/// Remove `<data_dir>/update-auth/staged/<file_name>.offer.cose` if present,
/// rejecting symlinks/reparse points and non-plain filenames.
pub fn remove_staged_offer(data_dir: &Path, file_name: &str) -> R<()> {
    let path = staged_offer_path(data_dir, file_name)?;
    if !check_existing_dir_not_symlink(data_dir)? {
        return Ok(());
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return Ok(());
    }
    let _lock = open_lock_file_for_write(data_dir)?;
    let sdir = staged_dir(data_dir);
    if !check_existing_dir_not_symlink(&sdir)? {
        return Ok(());
    }
    if !check_regular_if_exists(&path)? {
        return Ok(());
    }
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => refuse(
            "pq-state-io",
            format!("cannot remove staged offer {}", path.display()),
        ),
    }
}

/// Delete all `*.offer.cose` files under `<data_dir>/update-auth/staged/` whose
/// package filename is not in `keep`.
pub fn prune_staged_offers_except(data_dir: &Path, keep: &[&str]) -> R<()> {
    for name in keep {
        if !is_plain_staged_filename(name) {
            return refuse(
                "pq-state-invalid",
                format!("keep staged filename is not plain: {name:?}"),
            );
        }
    }
    if !check_existing_dir_not_symlink(data_dir)? {
        return Ok(());
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return Ok(());
    }
    let _lock = open_lock_file_for_write(data_dir)?;
    let sdir = staged_dir(data_dir);
    if !check_existing_dir_not_symlink(&sdir)? {
        return Ok(());
    }
    let entries = fs::read_dir(&sdir).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: format!("cannot read {}", sdir.display()),
    })?;
    for entry in entries {
        let entry = entry.map_err(|_| Refusal {
            code: "pq-state-io",
            detail: format!("cannot inspect entry in {}", sdir.display()),
        })?;
        let raw_name = entry.file_name();
        let Some(name) = raw_name.to_str() else {
            continue;
        };
        let Some(pkg_name) = name.strip_suffix(".offer.cose") else {
            continue;
        };
        if keep.contains(&pkg_name) {
            continue;
        }
        let entry_path = entry.path();
        if !check_regular_if_exists(&entry_path)? {
            continue;
        }
        match fs::remove_file(&entry_path) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => {
                return refuse(
                    "pq-state-io",
                    format!("cannot remove staged offer {}", entry_path.display()),
                );
            }
        }
    }
    Ok(())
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

fn validate_advisory_commit(
    offer: &Offer,
    advisory: Option<VerifiedAdvisoryCommit<'_>>,
) -> R<Option<(u64, String)>> {
    match (offer.advisories.first(), advisory) {
        (None, None) => Ok(None),
        (Some(_), None) => refuse(
            "advisory-missing",
            "offer binds a security advisory that was not provided for commit",
        ),
        (None, Some(_)) => refuse(
            "advisory-mismatch",
            "advisory provided for an offer that does not bind one",
        ),
        (Some(adv_ref), Some(adv)) => {
            if adv.document.len() > MAX_ADVISORY_BYTES {
                return refuse(
                    "advisory-too-large",
                    "bound security advisory exceeds maximum size",
                );
            }
            if adv.signature.is_empty() || adv.signature.len() > MAX_ADVISORY_SIG_BYTES {
                return refuse(
                    "advisory-signature-invalid",
                    "bound security advisory signature is empty or exceeds maximum size",
                );
            }
            if adv.sequence == 0 || adv.sequence != adv_ref.sequence {
                return refuse(
                    "advisory-sequence-mismatch",
                    "advisory sequence does not match bound offer reference",
                );
            }
            let doc_sha = sha256(adv.document);
            if adv.document.len() as u64 != adv_ref.length || doc_sha != adv_ref.sha256 {
                return refuse(
                    "advisory-mismatch",
                    "advisory bytes do not match bound offer reference",
                );
            }
            Ok(Some((adv.sequence, hex(&doc_sha))))
        }
    }
}

fn write_lane_cache_files(
    data_dir: &Path,
    product: &str,
    lane: &str,
    offer_bytes: &[u8],
    advisory: Option<VerifiedAdvisoryCommit<'_>>,
) -> R<PathBuf> {
    let cache_dir = auth_dir(data_dir).join(CACHE_DIR_NAME);
    let offer_path = cached_offer_path(data_dir, product, lane);
    let adv_path = cached_advisory_path(data_dir, product, lane);
    let adv_sig_path = cached_advisory_sig_path(data_dir, product, lane);
    ensure_private_dir(&cache_dir)?;
    // Pre-check every destination before renaming any file so a symlinked or
    // non-regular advisory or state path fails closed without clobbering offer.cose.
    let _ = check_regular_if_exists(&offer_path)?;
    if advisory.is_some() {
        let _ = check_regular_if_exists(&adv_path)?;
        let _ = check_regular_if_exists(&adv_sig_path)?;
    }
    let _ = check_regular_if_exists(&state_path(data_dir))?;
    write_private_atomic(&offer_path, offer_bytes)?;
    if let Some(adv) = advisory {
        write_private_atomic(&adv_path, adv.document)?;
        write_private_atomic(&adv_sig_path, adv.signature)?;
    }
    Ok(offer_path)
}

/// Stage 2 watermark commit: called only AFTER `offer.cose`, `latest`,
/// `platform.json{,.minisig}`, mandatory advisory, and forward-only checks all succeed.
/// Verifies under exclusive lock that the persisted policy still matches the
/// policy that authenticated `offer` (returning `policy-stale` if a concurrent
/// refresh advanced policy/revocations so callers can retry cleanly), caches
/// `offer.cose` and (when bound) the verified advisory document and detached
/// minisign signature verbatim, and advances `accepted_release` without
/// modifying `installed_release`.
///
/// The cache files and `state.json` are written as sequential atomic renames
/// under exclusive `update-auth.lock` (not multi-file crash-atomic across power
/// loss); any mid-rename tear fails closed on digest checks and self-heals on
/// the next online refresh because same-sequence commits rewrite all cache files.
#[allow(clippy::too_many_arguments)]
pub fn commit_verified_offer(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    verified_policy: &Policy,
    verified_policy_bytes: &[u8],
    offer_bytes: &[u8],
    offer: &Offer,
    advisory: Option<VerifiedAdvisoryCommit<'_>>,
    desktop_version: Option<[u64; 3]>,
) -> R<PathBuf> {
    let adv_pair = validate_advisory_commit(offer, advisory)?;
    let policy_digest = hex(&sha256(verified_policy_bytes));
    let offer_digest = hex(&sha256(offer_bytes));
    let cache_path = cached_offer_path(data_dir, &offer.product, lane);
    mutate_state(data_dir, pin, |state| {
        check_persisted_policy_matches(state, verified_policy.generation, &policy_digest)?;
        if let Some(ref floor) = read_offline_floor_unlocked(data_dir)?
            && let Some(offline) = floor.lane_entry(&offer.product, lane)
        {
            check_offer_against_offline_entry(offline, offer, &offer_digest, true)?;
        }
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
        // Rewrite offer and bound advisory cache files unconditionally (outside
        // the cand_seq > prev watermark guard) so same-sequence re-commits and
        // unchanged-advisory offer renewals backfill missing or torn files.
        write_lane_cache_files(data_dir, &offer.product, lane, offer_bytes, advisory)?;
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
/// `accepted_release` or `installed_release`, and durably caches `offer.cose`
/// alongside the verified advisory document and detached minisign signature.
#[allow(clippy::too_many_arguments)]
pub fn commit_verified_advisory(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    verified_policy: &Policy,
    verified_policy_bytes: &[u8],
    offer_bytes: &[u8],
    offer: &Offer,
    advisory: VerifiedAdvisoryCommit<'_>,
) -> R<PathBuf> {
    let Some((advisory_sequence, adv_digest)) = validate_advisory_commit(offer, Some(advisory))?
    else {
        return refuse(
            "advisory-missing",
            "offer does not bind a security advisory",
        );
    };
    let policy_digest = hex(&sha256(verified_policy_bytes));
    let offer_digest = hex(&sha256(offer_bytes));
    let cache_path = cached_offer_path(data_dir, &offer.product, lane);
    mutate_state(data_dir, pin, |state| {
        check_persisted_policy_matches(state, verified_policy.generation, &policy_digest)?;
        if let Some(ref floor) = read_offline_floor_unlocked(data_dir)?
            && let Some(offline) = floor.lane_entry(&offer.product, lane)
        {
            check_offer_against_offline_entry(offline, offer, &offer_digest, false)?;
        }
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
        write_lane_cache_files(data_dir, &offer.product, lane, offer_bytes, Some(advisory))?;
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

/// Pre-activation offline offer floor persistence (`solstone update --commit-offer`).
///
/// Re-authenticates `trust_bytes`, `offer_bytes`, host-arch grant, and candidate archive
/// file bytes under exclusive `update-auth.lock`, reconciles against both `state.json`
/// and `offline-offer-floor.json`, anchors `--same-version-replace` strictly to the active
/// build's `.archive-sha256`, and atomically writes `offline-offers/<offer_sha256>.cose`
/// followed by `offline-offer-floor.json` without mutating `state.json` or `cache/`.
#[allow(clippy::too_many_arguments)]
pub fn commit_offline_offer(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    arch: &str,
    target_path: &str,
    file_path: &Path,
    trust_bytes: &[u8],
    offer_bytes: &[u8],
    now: u64,
    same_version_active_sha256: Option<&str>,
) -> R<()> {
    if !matches!(lane, "release" | "staging" | "dev") {
        return refuse("lane-invalid", format!("invalid lane {lane:?}"));
    }
    if !matches!(arch, "x86_64" | "aarch64") {
        return refuse("target-arch", format!("unsupported arch {arch:?}"));
    }
    let Some(host_arch) = super::compiled_linux_arch() else {
        return refuse("host-arch", "unsupported host architecture");
    };
    if arch != host_arch {
        return refuse(
            "target-arch",
            format!("requested arch {arch} does not match host {host_arch}"),
        );
    }
    if !is_safe_target_rel_path(target_path) {
        return refuse("target-unknown", "target path is not canonical");
    }
    if let Some(active_sha) = same_version_active_sha256
        && !is_hex64(active_sha)
    {
        return refuse(
            "offer-order-unknown",
            "active archive SHA-256 must be 64 lowercase hex characters",
        );
    }
    // Fail closed with zero directory or lock creation on an uninitialized state dir.
    if !check_existing_dir_not_symlink(data_dir)? {
        return refuse(
            "pq-missing",
            "no authenticated trust state persisted under update-auth/",
        );
    }
    let dir = auth_dir(data_dir);
    if !check_existing_dir_not_symlink(&dir)? {
        return refuse(
            "pq-missing",
            "no authenticated trust state persisted under update-auth/",
        );
    }
    if !check_regular_if_exists(&state_path(data_dir))? {
        return refuse(
            "pq-missing",
            "no authenticated trust state persisted under update-auth/",
        );
    }

    let _lock = open_lock_file_for_write(data_dir)?;
    let Some(state) = read_state_unlocked(data_dir, pin)? else {
        return refuse(
            "pq-missing",
            "no authenticated trust state persisted under update-auth/",
        );
    };
    if state.policy_generation == 0 || state.policy_sha256.is_empty() {
        return refuse(
            "pq-missing",
            "persisted trust state has no committed policy; verify trust first",
        );
    }
    let trusted_root = state.trusted_root(pin)?;
    let (_new_root, policy, policy_bytes) =
        verify_bundle_with_policy_bytes(trust_bytes, &trusted_root, now)?;
    let policy_digest = hex(&sha256(&policy_bytes));
    check_persisted_policy_matches(&state, policy.generation, &policy_digest)?;

    let offer = super::verify_linux_tree_offer(offer_bytes, &policy, lane, now)?;
    if offer.release.revision == 0 {
        return refuse("payload-range", "offer revision must be at least 1");
    }
    if lane == "release" {
        if offer.advisories.len() != 1 {
            return refuse(
                "advisory-missing",
                "release offer must bind exactly one security advisory",
            );
        }
    } else if offer.advisories.len() > 1 {
        return refuse(
            "advisory-mismatch",
            "offer binds more than one security advisory",
        );
    }
    if let Some(adv) = offer.advisories.first() {
        check_advisory_ref_canonical(adv)?;
        if adv.length > MAX_ADVISORY_BYTES as u64 {
            return refuse("advisory-too-large", "bound advisory exceeds maximum size");
        }
    }
    let expected_path =
        canonical_linux_journal_archive_path(&offer.lane, offer.release.version, host_arch);
    if target_path != expected_path {
        return refuse(
            "target-unknown",
            format!("{target_path} is not the canonical journal archive {expected_path}"),
        );
    }
    let Some(target_entry) = offer.targets.iter().find(|t| t.path == expected_path) else {
        return refuse(
            "target-unknown",
            format!("{expected_path} is not an archive target in this offer"),
        );
    };
    if target_entry.kind != "archive" {
        return refuse(
            "target-unknown",
            format!(
                "{expected_path} has target kind {:?}, want \"archive\"",
                target_entry.kind
            ),
        );
    }
    if target_entry.arch != host_arch {
        return refuse(
            "target-arch",
            format!(
                "{expected_path} is authorized for {}, not {host_arch}",
                target_entry.arch
            ),
        );
    }
    check_target_file_for_arch(&offer, &expected_path, host_arch, file_path)?;
    let candidate_sha256 = hex(&target_entry.sha256);
    let offer_digest = hex(&sha256(offer_bytes));

    let mut floor = read_offline_floor_unlocked(data_dir)?.unwrap_or_else(|| OfflineOfferFloor {
        v: STATE_SCHEMA_VERSION,
        lanes: BTreeMap::new(),
    });
    let key = lane_key(&offer.product, lane);
    let online = state.lane_state(&offer.product, lane);
    let offline = floor.lanes.get(&key);

    let matches_pending = online
        .and_then(|e| e.pending_install.as_ref())
        .is_some_and(|p| p.offer_sha256 == offer_digest && p.offer_sequence == offer.sequence);

    // Offline floor is NEVER exempted by pending_install.
    if let Some(off) = offline {
        check_offer_against_offline_entry(off, &offer, &offer_digest, true)?;
    }
    if let Some(on) = online {
        if !matches_pending && offer.sequence < on.highest_offer_sequence {
            return refuse(
                "offer-rollback",
                "offer sequence is lower than the persisted sequence",
            );
        }
        if offer.sequence == on.highest_offer_sequence
            && on.highest_offer_sequence > 0
            && on.highest_offer_sha256 != offer_digest
        {
            return refuse(
                "offer-conflict",
                "offer bytes conflict with the persisted sequence",
            );
        }
        if !matches_pending {
            match (
                on.highest_advisory_sequence,
                on.highest_advisory_sha256.as_deref(),
                offer.advisories.first(),
            ) {
                (Some(_), _, None) => {
                    return refuse(
                        "advisory-missing",
                        "offer omitted security advisory after one was already accepted",
                    );
                }
                (Some(prev_seq), Some(prev_sha), Some(cand)) => {
                    match cand.sequence.cmp(&prev_seq) {
                        Ordering::Less => {
                            return refuse(
                                "advisory-rollback",
                                "advisory sequence is lower than the persisted sequence",
                            );
                        }
                        Ordering::Equal if hex(&cand.sha256) != prev_sha => {
                            return refuse(
                                "advisory-conflict",
                                "advisory digest conflicts with the persisted sequence",
                            );
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            if let Some(ref accepted) = on.accepted_release {
                // offer.cose does not carry desktop_version; enforce coordinate and journal floor.
                check_floor_forward(
                    accepted,
                    offer.release.key(),
                    offer.release.version,
                    accepted.desktop_version,
                )?;
            }
        }
        if let Some(ref installed) = on.installed_release {
            check_floor_forward(
                installed,
                offer.release.key(),
                offer.release.version,
                installed.desktop_version,
            )?;
        }
    }

    let new_prior = if let Some(active_sha) = same_version_active_sha256 {
        let online_seq = online.map_or(0, |e| e.highest_offer_sequence);
        let [v0, v1, v2] = offer.release.version;
        let active_dir_name = format!("{v0}.{v1}.{v2}-{}", &active_sha[..12]);
        let online_installed_has_active_dir = online.is_some_and(|on| {
            on.installed_release.as_ref().map(|r| r.version) == Some(offer.release.version)
                && on.installed_payload_digests.contains_key(&active_dir_name)
        });
        let online_anchors_active = || -> R<bool> {
            let Some(on) = online else {
                return Ok(false);
            };
            if on.highest_offer_sequence == 0 {
                return Ok(false);
            }
            if on.installed_release.as_ref().map(|r| r.version) != Some(offer.release.version) {
                return Ok(false);
            }
            let cp = cached_offer_path(data_dir, &offer.product, lane);
            let Some(cbytes) = read_optional_cache_file(&cp, MAX_OFFER_BYTES, "cached lane offer")?
            else {
                return Ok(false);
            };
            if hex(&sha256(&cbytes)) != on.highest_offer_sha256 {
                return Ok(false);
            }
            let Ok(prev_offer) = super::verify_linux_tree_offer(&cbytes, &policy, lane, now) else {
                return Ok(false);
            };
            if prev_offer.sequence != on.highest_offer_sequence
                || prev_offer.release.version != offer.release.version
            {
                return Ok(false);
            }
            Ok(prev_offer.targets.iter().any(|t| {
                t.path == expected_path
                    && t.kind == "archive"
                    && t.arch == host_arch
                    && hex(&t.sha256) == active_sha
            }))
        };

        match offline {
            Some(off) if offer.sequence == off.sequence => {
                if offer_digest != off.offer_sha256
                    || off.target_path != target_path
                    || off.target_sha256 != candidate_sha256
                    || off.prior_target_sha256.as_deref() != Some(active_sha)
                {
                    return refuse(
                        "offer-order-unknown",
                        "cannot confirm same-version replacement retry against active build",
                    );
                }
                Some(active_sha.to_owned())
            }
            Some(off) => {
                // Strictly higher than offline.sequence (lower already refused above).
                let anchored_offline = off.target_path == target_path
                    && (off.target_sha256 == active_sha
                        || off.prior_target_sha256.as_deref() == Some(active_sha));
                let anchored_online = online_seq >= off.sequence
                    && ((offer.sequence > online_seq && online_anchors_active()?)
                        || (matches_pending && online_installed_has_active_dir));
                if !anchored_offline && !anchored_online {
                    return refuse(
                        "offer-order-unknown",
                        "active build digest is not anchored to a persisted offer floor",
                    );
                }
                Some(active_sha.to_owned())
            }
            None => {
                if online_seq == 0 {
                    return refuse(
                        "offer-order-unknown",
                        "no prior authenticated offer floor exists for same-version replacement",
                    );
                }
                if offer.sequence == online_seq {
                    if !(matches_pending && online_installed_has_active_dir) {
                        return refuse(
                            "offer-order-unknown",
                            "same-version replacement cannot prove ordering from unanchored online sequence",
                        );
                    }
                } else if !online_anchors_active()? {
                    return refuse(
                        "offer-order-unknown",
                        "active build digest is not anchored to the persisted online offer",
                    );
                }
                Some(active_sha.to_owned())
            }
        }
    } else {
        None
    };

    let new_entry = OfflineOfferFloorEntry {
        sequence: offer.sequence,
        offer_sha256: offer_digest.clone(),
        coordinate: offer.release.coordinate.clone(),
        version: offer.release.version,
        revision: offer.release.revision,
        target_path: target_path.to_owned(),
        target_sha256: candidate_sha256,
        prior_target_sha256: new_prior,
        advisory: offer
            .advisories
            .first()
            .map(OfflineAdvisoryRef::from_advisory_ref),
    };

    let offers_dir = offline_offers_dir(data_dir);
    let offers_dir_exists = check_existing_dir_not_symlink(&offers_dir)?;
    let cose_path = offline_offer_cose_path(data_dir, &offer_digest)?;
    let cose_already_valid = if offers_dir_exists && check_regular_if_exists(&cose_path)? {
        let existing =
            read_bounded_regular_file(&cose_path, MAX_OFFER_BYTES, "persisted offline offer")
                .map_err(|err| Refusal {
                    code: "pq-state-corrupt",
                    detail: err.detail,
                })?;
        hex(&sha256(&existing)) == offer_digest
    } else {
        false
    };

    if offline == Some(&new_entry) && cose_already_valid {
        return Ok(());
    }

    ensure_private_dir(&offers_dir)?;
    if !cose_already_valid {
        write_private_atomic(&cose_path, offer_bytes)?;
    }
    floor.lanes.insert(key, new_entry);
    floor.validate()?;
    let encoded = serde_json::to_vec_pretty(&floor).map_err(|_| Refusal {
        code: "pq-state-io",
        detail: "cannot serialize offline offer floor".to_owned(),
    })?;
    write_private_atomic(&offline_floor_path(data_dir), &encoded)?;
    prune_unreferenced_offline_offers_unlocked(data_dir, &floor);
    Ok(())
}

/// Check policy and offer watermarks for `--verify-target --state-dir <dir>`
/// under a short shared lock. If an in-flight `pending_install` matches the
/// exact offer bytes and the offer still verifies under the current policy
/// (so revoked leaves are still rejected), a benign concurrent sequence bump
/// from a background refresh does not abort the running install.
///
/// The sibling `offline-offer-floor.json` is evaluated outside `state.json`'s
/// lane map (and even when `state.json` is absent) and is never exempted by
/// `pending_install`.
pub fn check_watermarks_for_target(
    data_dir: &Path,
    pin: &Root,
    lane: &str,
    policy: &Policy,
    policy_bytes: &[u8],
    offer: &Offer,
    offer_bytes: &[u8],
) -> R<()> {
    let (state_opt, offline_opt) = read_state_and_offline_floor(data_dir, pin)?;
    let offer_digest = hex(&sha256(offer_bytes));
    if let Some(ref state) = state_opt {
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
            let matches_pending = entry.pending_install.as_ref().is_some_and(|p| {
                p.offer_sha256 == offer_digest && p.offer_sequence == offer.sequence
            });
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
    }
    if let Some(ref floor) = offline_opt
        && let Some(offline) = floor.lane_entry(&offer.product, lane)
    {
        check_offer_against_offline_entry(offline, offer, &offer_digest, true)?;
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

    fn adv_commit(sequence: u64, document: &[u8]) -> VerifiedAdvisoryCommit<'_> {
        VerifiedAdvisoryCommit {
            sequence,
            document,
            signature: b"test-minisig",
        }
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
            Some(adv_commit(1, b"adv1")),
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
            Some(adv_commit(1, b"adv1")),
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
                Some(adv_commit(1, b"adv1")),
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
                Some(adv_commit(1, b"adv1-tampered")),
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
                Some(adv_commit(2, b"adv2")),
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
            Some(adv_commit(2, b"adv2")),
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
                Some(adv_commit(1, b"adv1")),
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
                adv_commit(1, b"adv1"),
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
                Some(adv_commit(1, b"adv1")),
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
                adv_commit(1, b"adv1"),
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
                Some(adv_commit(1, b"adv1")),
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
                adv_commit(1, b"adv1"),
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

    #[test]
    fn cached_trust_checks_state_equality_before_expiry_and_staged_offers_roundtrip() {
        use crate::auth::profile::{
            KIND_FULL_PACKAGE, LANE_RELEASE, PRODUCT_WINDOWS_JOURNAL_X86_64, authenticate_offer,
        };

        let dir = tempfile::tempdir().unwrap();
        let root = SigningKey::from_label("ct-root");
        let leaf1 = SigningKey::from_label("ct-leaf1");
        let leaf2 = SigningKey::from_label("ct-leaf2");
        let pin = Root::new(1, root.public_key.clone()).unwrap();

        let scope = vec![Scope {
            product: PRODUCT_WINDOWS_JOURNAL_X86_64.to_owned(),
            lanes: vec![LANE_RELEASE.to_owned()],
            arches: vec!["x86_64".to_owned()],
        }];
        let pol1 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 1,
            issued: 1000,
            expires: 1000 + 2 * DAY,
            signers: vec![PolicySigner {
                kid: leaf1.kid,
                public_key: leaf1.public_key.clone(),
                role: "release".to_owned(),
                scopes: scope.clone(),
            }],
            revoked: vec![],
        };
        let b1 = Bundle {
            policy: sign1(&root, TYP_POLICY, &pol1.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let pol2 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 2,
            issued: 1100,
            expires: 1100 + 2 * DAY,
            signers: vec![PolicySigner {
                kid: leaf2.kid,
                public_key: leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: scope,
            }],
            revoked: vec![leaf1.kid],
        };
        let b2 = Bundle {
            policy: sign1(&root, TYP_POLICY, &pol2.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let (r2, p2, p2_bytes) = verify_bundle_with_policy_bytes(&b2, &pin, 1200).unwrap();
        commit_verified_trust(dir.path(), &pin, &b2, &r2, &p2, &p2_bytes).unwrap();

        // Valid unexpired cached trust succeeds.
        let loaded = load_verified_cached_trust(dir.path(), &pin, 1200).unwrap();
        assert_eq!(loaded.policy.generation, 2);

        // Expired gen-2 policy returns policy-expired from load_verified_cached_trust,
        // while load_authenticated_cached_trust still yields gen-2 so revoked leaf1
        // classifies as signer-revoked rather than expired.
        let expired_now = 1100 + 3 * DAY;
        assert_eq!(
            load_verified_cached_trust(dir.path(), &pin, expired_now)
                .unwrap_err()
                .code,
            "policy-expired"
        );
        let auth_only = load_authenticated_cached_trust(dir.path(), &pin).unwrap();
        let offer_leaf1 = sign_offer(
            &leaf1,
            &Offer {
                product: PRODUCT_WINDOWS_JOURNAL_X86_64.to_owned(),
                lane: LANE_RELEASE.to_owned(),
                policy_generation: 1,
                sequence: 1,
                issued: 1000,
                expires: 1000 + DAY,
                release: Release::new([2, 0, 101], 0),
                targets: vec![Target {
                    path: "solstone-journal/release/windows/SolstoneJournal-2.0.101-full.nupkg"
                        .to_owned(),
                    kind: KIND_FULL_PACKAGE.to_owned(),
                    arch: "x86_64".to_owned(),
                    length: 3,
                    sha256: sha256(b"pkg"),
                }],
                advisories: vec![],
            },
        )
        .unwrap();
        assert_eq!(
            authenticate_offer(
                &offer_leaf1,
                &auth_only.policy,
                PRODUCT_WINDOWS_JOURNAL_X86_64,
                LANE_RELEASE
            )
            .unwrap_err()
            .code,
            "signer-revoked"
        );

        // Swapping cache/trust.cbor to an EXPIRED gen-1 bundle under gen-2 state.json
        // MUST return policy-rollback (NOT policy-expired).
        fs::write(cached_trust_path(dir.path()), &b1).unwrap();
        assert_eq!(
            load_verified_cached_trust(dir.path(), &pin, expired_now)
                .unwrap_err()
                .code,
            "policy-rollback"
        );
        assert_eq!(
            load_authenticated_cached_trust(dir.path(), &pin)
                .unwrap_err()
                .code,
            "policy-rollback"
        );

        // Monotonic installed floor seeding does not regress a higher watermark.
        record_installed_floor_for_product(
            dir.path(),
            &pin,
            PRODUCT_WINDOWS_JOURNAL_X86_64,
            LANE_RELEASE,
            [2, 0, 102],
            0,
        )
        .unwrap();
        record_installed_floor_for_product(
            dir.path(),
            &pin,
            PRODUCT_WINDOWS_JOURNAL_X86_64,
            LANE_RELEASE,
            [2, 0, 100],
            0,
        )
        .unwrap();
        let st = read_state(dir.path(), &pin).unwrap().unwrap();
        let installed = st
            .lane_state(PRODUCT_WINDOWS_JOURNAL_X86_64, LANE_RELEASE)
            .unwrap()
            .installed_release
            .as_ref()
            .unwrap();
        assert_eq!(installed.version, [2, 0, 102]);
        assert_eq!(installed.revision, 0);

        // Staged offer CRUD + non-plain filename refusal.
        for bad in ["", ".hidden", "../evil.nupkg", "a/b.nupkg", "a\\b.nupkg"] {
            assert_eq!(
                staged_offer_path(dir.path(), bad).unwrap_err().code,
                "pq-state-invalid"
            );
        }
        write_staged_offer(dir.path(), "SolstoneJournal-2.0.101-full.nupkg", b"offer-a").unwrap();
        write_staged_offer(dir.path(), "SolstoneJournal-2.0.102-full.nupkg", b"offer-b").unwrap();
        assert_eq!(
            read_staged_offer(dir.path(), "SolstoneJournal-2.0.101-full.nupkg")
                .unwrap()
                .as_deref(),
            Some(b"offer-a".as_slice())
        );
        prune_staged_offers_except(dir.path(), &["SolstoneJournal-2.0.102-full.nupkg"]).unwrap();
        assert!(
            read_staged_offer(dir.path(), "SolstoneJournal-2.0.101-full.nupkg")
                .unwrap()
                .is_none()
        );
        assert_eq!(
            read_staged_offer(dir.path(), "SolstoneJournal-2.0.102-full.nupkg")
                .unwrap()
                .as_deref(),
            Some(b"offer-b".as_slice())
        );
        remove_staged_offer(dir.path(), "SolstoneJournal-2.0.102-full.nupkg").unwrap();
        assert!(
            read_staged_offer(dir.path(), "SolstoneJournal-2.0.102-full.nupkg")
                .unwrap()
                .is_none()
        );

        // Corrupt state.json fails closed on record_installed_floor_for_product.
        fs::write(state_path(dir.path()), b"{broken").unwrap();
        assert_eq!(
            record_installed_floor_for_product(
                dir.path(),
                &pin,
                PRODUCT_WINDOWS_JOURNAL_X86_64,
                LANE_RELEASE,
                [2, 0, 103],
                0,
            )
            .unwrap_err()
            .code,
            "pq-state-corrupt"
        );
    }

    #[test]
    fn advisory_cache_commit_backfills_empty_offer_and_refusal_guards() {
        let root = SigningKey::from_label("advc-root");
        let leaf = SigningKey::from_label("advc-leaf");
        let pin = Root::new(1, root.public_key.clone()).unwrap();

        let (b1, o1) = mk_bundle_and_offer(&root, &leaf, 1, 10, [2, 0, 102], 1, 30, b"adv-30");
        let (vr1, vp1, vp1_bytes) = verify_bundle_with_policy_bytes(&b1, &pin, 1100).unwrap();
        let vo1 = verify_offer(&o1, &vp1, PRODUCT_LINUX_TREE, "release", 1100).unwrap();

        let empty_offer_struct = Offer {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lane: "staging".to_owned(),
            policy_generation: 1,
            sequence: 1,
            issued: 1000,
            expires: 1000 + 10 * DAY,
            release: Release::new([2, 0, 102], 1),
            targets: vec![Target {
                path: "solstone/staging/2.0.102-r1/install.sh".to_owned(),
                kind: "installer".to_owned(),
                arch: "any".to_owned(),
                length: 4,
                sha256: sha256(b"echo"),
            }],
            advisories: vec![],
        };
        let empty_pol = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 1,
            issued: 1000,
            expires: 1000 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf.kid,
                public_key: leaf.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned(), "staging".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: vec![],
        };
        let empty_bundle = Bundle {
            policy: sign1(&root, TYP_POLICY, &empty_pol.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let (evr, evp, evp_bytes) =
            verify_bundle_with_policy_bytes(&empty_bundle, &pin, 1100).unwrap();
        let empty_offer_bytes = sign_offer(&leaf, &empty_offer_struct).unwrap();
        let empty_offer = verify_offer(
            &empty_offer_bytes,
            &evp,
            PRODUCT_LINUX_TREE,
            "staging",
            1100,
        )
        .unwrap();

        // Pure input validation fails BEFORE touching the filesystem on a fresh directory.
        let fresh = tempfile::tempdir().unwrap();
        let big_doc = vec![b'x'; MAX_ADVISORY_BYTES + 1];
        let big_sig = vec![b's'; MAX_ADVISORY_SIG_BYTES + 1];
        assert_eq!(
            commit_verified_offer(
                fresh.path(),
                &pin,
                "release",
                &vp1,
                &vp1_bytes,
                &o1,
                &vo1,
                None,
                None,
            )
            .unwrap_err()
            .code,
            "advisory-missing"
        );
        assert_eq!(
            commit_verified_offer(
                fresh.path(),
                &pin,
                "staging",
                &evp,
                &evp_bytes,
                &empty_offer_bytes,
                &empty_offer,
                Some(adv_commit(1, b"adv")),
                None,
            )
            .unwrap_err()
            .code,
            "advisory-mismatch"
        );
        assert_eq!(
            commit_verified_advisory(
                fresh.path(),
                &pin,
                "staging",
                &evp,
                &evp_bytes,
                &empty_offer_bytes,
                &empty_offer,
                adv_commit(1, b"adv"),
            )
            .unwrap_err()
            .code,
            "advisory-mismatch"
        );
        for (bad, expected) in [
            (
                VerifiedAdvisoryCommit {
                    sequence: 30,
                    document: b"wrong!",
                    signature: b"sig-30",
                },
                "advisory-mismatch",
            ),
            (
                VerifiedAdvisoryCommit {
                    sequence: 31,
                    document: b"adv-30",
                    signature: b"sig-30",
                },
                "advisory-sequence-mismatch",
            ),
            (
                VerifiedAdvisoryCommit {
                    sequence: 0,
                    document: b"adv-30",
                    signature: b"sig-30",
                },
                "advisory-sequence-mismatch",
            ),
            (
                VerifiedAdvisoryCommit {
                    sequence: 30,
                    document: b"adv-30",
                    signature: b"",
                },
                "advisory-signature-invalid",
            ),
            (
                VerifiedAdvisoryCommit {
                    sequence: 30,
                    document: b"adv-30",
                    signature: &big_sig,
                },
                "advisory-signature-invalid",
            ),
            (
                VerifiedAdvisoryCommit {
                    sequence: 30,
                    document: &big_doc,
                    signature: b"sig-30",
                },
                "advisory-too-large",
            ),
        ] {
            assert_eq!(
                commit_verified_offer(
                    fresh.path(),
                    &pin,
                    "release",
                    &vp1,
                    &vp1_bytes,
                    &o1,
                    &vo1,
                    Some(bad),
                    None,
                )
                .unwrap_err()
                .code,
                expected
            );
            assert_eq!(
                commit_verified_advisory(
                    fresh.path(),
                    &pin,
                    "release",
                    &vp1,
                    &vp1_bytes,
                    &o1,
                    &vo1,
                    bad,
                )
                .unwrap_err()
                .code,
                expected
            );
        }
        assert!(!auth_dir(fresh.path()).exists());

        // Offer with empty advisories + None writes neither advisory cache file.
        let staging_dir = tempfile::tempdir().unwrap();
        commit_verified_trust(
            staging_dir.path(),
            &pin,
            &empty_bundle,
            &evr,
            &evp,
            &evp_bytes,
        )
        .unwrap();
        commit_verified_offer(
            staging_dir.path(),
            &pin,
            "staging",
            &evp,
            &evp_bytes,
            &empty_offer_bytes,
            &empty_offer,
            None,
            None,
        )
        .unwrap();
        assert!(cached_offer_path(staging_dir.path(), PRODUCT_LINUX_TREE, "staging").is_file());
        assert!(!cached_advisory_path(staging_dir.path(), PRODUCT_LINUX_TREE, "staging").exists());
        assert!(
            !cached_advisory_sig_path(staging_dir.path(), PRODUCT_LINUX_TREE, "staging").exists()
        );

        // Initial commit writes exact bytes and private mode 0600 on Unix.
        let dir = tempfile::tempdir().unwrap();
        commit_verified_trust(dir.path(), &pin, &b1, &vr1, &vp1, &vp1_bytes).unwrap();
        let adv30 = VerifiedAdvisoryCommit {
            sequence: 30,
            document: b"adv-30",
            signature: b"sig-30",
        };
        commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_bytes,
            &o1,
            &vo1,
            Some(adv30),
            None,
        )
        .unwrap();
        let offer_p = cached_offer_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        let adv_p = cached_advisory_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        let sig_p = cached_advisory_sig_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        let assert_cached = |want_offer: &[u8], want_doc: &[u8], want_sig: &[u8]| {
            assert_eq!(fs::read(&offer_p).unwrap(), want_offer);
            assert_eq!(fs::read(&adv_p).unwrap(), want_doc);
            assert_eq!(fs::read(&sig_p).unwrap(), want_sig);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                for p in [&offer_p, &adv_p, &sig_p] {
                    assert_eq!(fs::metadata(p).unwrap().permissions().mode() & 0o777, 0o600);
                }
            }
        };
        assert_cached(&o1, b"adv-30", b"sig-30");

        // Deleting cache files and re-committing the SAME (offer_seq, adv_seq) backfills them.
        fs::remove_file(&adv_p).unwrap();
        fs::remove_file(&sig_p).unwrap();
        commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_bytes,
            &o1,
            &vo1,
            Some(adv30),
            None,
        )
        .unwrap();
        assert_cached(&o1, b"adv-30", b"sig-30");

        // Mutating cache files and re-committing the SAME (offer_seq, adv_seq) via advisory commit overwrites stale bytes.
        fs::write(&adv_p, b"stale-doc").unwrap();
        fs::write(&sig_p, b"stale-sig").unwrap();
        commit_verified_advisory(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_bytes,
            &o1,
            &vo1,
            adv30,
        )
        .unwrap();
        assert_cached(&o1, b"adv-30", b"sig-30");

        // Offer bump (10 -> 11 -> 12) keeping the SAME adv_seq with missing cache files backfills on both commit paths.
        let (_, o2) = mk_bundle_and_offer(&root, &leaf, 1, 11, [2, 0, 102], 1, 30, b"adv-30");
        let vo2 = verify_offer(&o2, &vp1, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        fs::remove_file(&adv_p).unwrap();
        fs::remove_file(&sig_p).unwrap();
        commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_bytes,
            &o2,
            &vo2,
            Some(adv30),
            None,
        )
        .unwrap();
        assert_cached(&o2, b"adv-30", b"sig-30");

        let (_, o3) = mk_bundle_and_offer(&root, &leaf, 1, 12, [2, 0, 102], 1, 30, b"adv-30");
        let vo3 = verify_offer(&o3, &vp1, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        fs::remove_file(&adv_p).unwrap();
        fs::remove_file(&sig_p).unwrap();
        commit_verified_advisory(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_bytes,
            &o3,
            &vo3,
            adv30,
        )
        .unwrap();
        assert_cached(&o3, b"adv-30", b"sig-30");

        // Refused commits leave existing offer.cose, advisory files, and state.json byte-identical.
        let state_before = fs::read(state_path(dir.path())).unwrap();
        let (_, o4) = mk_bundle_and_offer(&root, &leaf, 1, 13, [2, 0, 102], 1, 31, b"adv-31");
        let vo4 = verify_offer(&o4, &vp1, PRODUCT_LINUX_TREE, "release", 1100).unwrap();
        let adv31 = VerifiedAdvisoryCommit {
            sequence: 31,
            document: b"adv-31",
            signature: b"sig-31",
        };
        assert_eq!(
            commit_verified_offer(
                dir.path(),
                &pin,
                "release",
                &vp1,
                b"bad-policy",
                &o4,
                &vo4,
                Some(adv31),
                None,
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
                b"bad-policy",
                &o4,
                &vo4,
                adv31,
            )
            .unwrap_err()
            .code,
            "policy-conflict"
        );
        assert_cached(&o3, b"adv-30", b"sig-30");
        assert_eq!(fs::read(state_path(dir.path())).unwrap(), state_before);

        // Symlinked advisory.json or .minisig refuses BEFORE overwriting offer.cose or state.json.
        #[cfg(unix)]
        {
            let decoy = dir.path().join("decoy");
            fs::write(&decoy, b"keep").unwrap();
            for target_path in [&adv_p, &sig_p] {
                let saved = fs::read(target_path).unwrap();
                fs::remove_file(target_path).unwrap();
                std::os::unix::fs::symlink(&decoy, target_path).unwrap();
                assert_eq!(
                    commit_verified_offer(
                        dir.path(),
                        &pin,
                        "release",
                        &vp1,
                        &vp1_bytes,
                        &o4,
                        &vo4,
                        Some(adv31),
                        None,
                    )
                    .unwrap_err()
                    .code,
                    "pq-state-corrupt"
                );
                assert_eq!(
                    commit_verified_advisory(
                        dir.path(),
                        &pin,
                        "release",
                        &vp1,
                        &vp1_bytes,
                        &o4,
                        &vo4,
                        adv31,
                    )
                    .unwrap_err()
                    .code,
                    "pq-state-corrupt"
                );
                assert_eq!(fs::read(&offer_p).unwrap(), o3);
                assert_eq!(fs::read(state_path(dir.path())).unwrap(), state_before);
                fs::remove_file(target_path).unwrap();
                fs::write(target_path, saved).unwrap();
                set_mode(target_path, 0o600).unwrap();
            }
        }
    }

    #[test]
    fn offline_offer_floor_lifecycle_anchoring_reconciliation_and_isolation() {
        let now = 2_000u64;
        let host_arch = crate::auth::profile::compiled_linux_arch().unwrap_or("x86_64");
        let other_arch = if host_arch == "x86_64" {
            "aarch64"
        } else {
            "x86_64"
        };
        let root = SigningKey::from_label("off-root");
        let leaf = SigningKey::from_label("off-leaf");
        let pin = Root::new(1, root.public_key.clone()).unwrap();

        let mk_pol = |generation: u64| {
            let pol = Policy {
                root_generation: 1,
                root_kid: root.kid,
                generation,
                issued: now - 100,
                expires: now + 30 * DAY,
                signers: vec![PolicySigner {
                    kid: leaf.kid,
                    public_key: leaf.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: vec![
                        Scope {
                            product: PRODUCT_WINDOWS_JOURNAL_X86_64.to_owned(),
                            lanes: vec!["release".to_owned()],
                            arches: vec!["x86_64".to_owned()],
                        },
                        Scope {
                            product: PRODUCT_LINUX_TREE.to_owned(),
                            lanes: vec!["release".to_owned()],
                            arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                        },
                    ],
                }],
                revoked: vec![],
            };
            Bundle {
                policy: sign1(&root, TYP_POLICY, &pol.to_payload()).unwrap(),
                transitions: vec![],
            }
            .encode()
        };
        let mk_offer = |product: &str,
                        pol_gen: u64,
                        seq: u64,
                        ver: [u64; 3],
                        rev: u64,
                        t_path: &str,
                        t_arch: &str,
                        t_bytes: &[u8],
                        adv_seq: u64,
                        adv_body: &[u8]| {
            let adv_sha = sha256(adv_body);
            let offer = Offer {
                product: product.to_owned(),
                lane: "release".to_owned(),
                policy_generation: pol_gen,
                sequence: seq,
                issued: now - 50,
                expires: now + 10 * DAY,
                release: Release::new(ver, rev),
                targets: vec![Target {
                    path: t_path.to_owned(),
                    kind: "archive".to_owned(),
                    arch: t_arch.to_owned(),
                    length: t_bytes.len() as u64,
                    sha256: sha256(t_bytes),
                }],
                advisories: vec![AdvisoryRef {
                    path: format!("security/advisories/{}.json", hex(&adv_sha)),
                    length: adv_body.len() as u64,
                    sha256: adv_sha,
                    sequence: adv_seq,
                }],
            };
            let bytes = sign_offer(&leaf, &offer).unwrap();
            (bytes, offer)
        };

        let tmp = tempfile::tempdir().unwrap();
        let files_dir = tmp.path().join("files");
        fs::create_dir_all(&files_dir).unwrap();
        let p_103 = format!(
            "solstone-journal/release/2.0.103/solstone-journal-2.0.103-linux-{host_arch}.tar.gz"
        );
        let p_102 = format!(
            "solstone-journal/release/2.0.102/solstone-journal-2.0.102-linux-{host_arch}.tar.gz"
        );
        let p_101 = format!(
            "solstone-journal/release/2.0.101/solstone-journal-2.0.101-linux-{host_arch}.tar.gz"
        );
        let fa = files_dir.join("a.tar.gz");
        let fb = files_dir.join("b.tar.gz");
        let fc = files_dir.join("c.tar.gz");
        let ba = b"archive-build-a";
        let bb = b"archive-build-b";
        let bc = b"archive-build-c";
        fs::write(&fa, ba).unwrap();
        fs::write(&fb, bb).unwrap();
        fs::write(&fc, bc).unwrap();
        let sha_a = hex(&sha256(ba));
        let _sha_b = hex(&sha256(bb));
        let sha_c = hex(&sha256(bc));

        let b1 = mk_pol(1);
        let b2 = mk_pol(2);
        let (r1, pol1, pol1_b) = verify_bundle_with_policy_bytes(&b1, &pin, now).unwrap();
        let (r2, pol2, pol2_b) = verify_bundle_with_policy_bytes(&b2, &pin, now).unwrap();
        let (o9, vo9) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            9,
            [2, 0, 102],
            1,
            &p_102,
            host_arch,
            ba,
            1,
            b"adv1",
        );
        let (o10, vo10) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            10,
            [2, 0, 103],
            1,
            &p_103,
            host_arch,
            ba,
            2,
            b"adv2",
        );
        let (o10_alt, vo10_alt) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            10,
            [2, 0, 103],
            1,
            &p_103,
            host_arch,
            bb,
            2,
            b"adv2",
        );
        let (o11, vo11) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            11,
            [2, 0, 103],
            2,
            &p_103,
            host_arch,
            bb,
            2,
            b"adv2",
        );
        let (o11_bad_adv, vo11_bad_adv) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            11,
            [2, 0, 103],
            2,
            &p_103,
            host_arch,
            bb,
            1,
            b"adv1",
        );
        let (o11_conflict_adv, vo11_conflict_adv) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            11,
            [2, 0, 103],
            2,
            &p_103,
            host_arch,
            bb,
            2,
            b"adv2-longer",
        );
        let (o11_downgrade, _) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            11,
            [2, 0, 102],
            1,
            &p_102,
            host_arch,
            bb,
            2,
            b"adv2",
        );
        let (o11_wrong_arch, _) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            11,
            [2, 0, 103],
            2,
            &p_103,
            other_arch,
            bb,
            2,
            b"adv2",
        );
        let (o12, _vo12) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            12,
            [2, 0, 103],
            3,
            &p_103,
            host_arch,
            bc,
            2,
            b"adv2",
        );

        // (b) Zero-mutation pq-missing on uninitialized state_dir.
        let uninit = tmp.path().join("uninit");
        assert_eq!(
            commit_offline_offer(
                &uninit, &pin, "release", host_arch, &p_103, &fa, &b1, &o10, now, None
            )
            .unwrap_err()
            .code,
            "pq-missing"
        );
        assert!(!uninit.exists());
        fs::create_dir_all(auth_dir(&uninit)).unwrap();
        assert_eq!(
            commit_offline_offer(
                &uninit, &pin, "release", host_arch, &p_103, &fa, &b1, &o10, now, None
            )
            .unwrap_err()
            .code,
            "pq-missing"
        );
        assert!(!auth_dir(&uninit).join(LOCK_FILENAME).exists());

        // (a) Commit offer_10 on purely-offline host (state.json has lanes: {}).
        let data = tmp.path().join("owner");
        commit_verified_trust(&data, &pin, &b1, &r1, &pol1, &pol1_b).unwrap();
        let state_before = fs::read(state_path(&data)).unwrap();
        commit_offline_offer(
            &data, &pin, "release", host_arch, &p_103, &fa, &b1, &o10, now, None,
        )
        .unwrap();
        assert_eq!(fs::read(state_path(&data)).unwrap(), state_before);
        assert!(read_state(&data, &pin).unwrap().unwrap().lanes.is_empty());
        assert!(!cached_offer_path(&data, PRODUCT_LINUX_TREE, "release").exists());
        let o10_sha = hex(&sha256(&o10));
        let o10_cose = offline_offer_cose_path(&data, &o10_sha).unwrap();
        assert!(o10_cose.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(offline_floor_path(&data))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
            assert_eq!(
                fs::metadata(&o10_cose).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }

        // (g) check_watermarks_for_target enforces offline floor when state.lanes is empty!
        assert_eq!(
            check_watermarks_for_target(&data, &pin, "release", &pol1, &pol1_b, &vo9, &o9)
                .unwrap_err()
                .code,
            "offer-rollback"
        );
        assert_eq!(
            check_watermarks_for_target(
                &data, &pin, "release", &pol1, &pol1_b, &vo10_alt, &o10_alt
            )
            .unwrap_err()
            .code,
            "offer-conflict"
        );
        assert_eq!(
            check_watermarks_for_target(
                &data,
                &pin,
                "release",
                &pol1,
                &pol1_b,
                &vo11_bad_adv,
                &o11_bad_adv
            )
            .unwrap_err()
            .code,
            "advisory-rollback"
        );
        assert_eq!(
            check_watermarks_for_target(
                &data,
                &pin,
                "release",
                &pol1,
                &pol1_b,
                &vo11_conflict_adv,
                &o11_conflict_adv
            )
            .unwrap_err()
            .code,
            "advisory-conflict"
        );
        check_watermarks_for_target(&data, &pin, "release", &pol1, &pol1_b, &vo10, &o10).unwrap();

        // Also enforces orphaned offline-offer-floor.json when state.json is absent!
        let orphan = tmp.path().join("orphan");
        fs::create_dir_all(auth_dir(&orphan)).unwrap();
        fs::copy(offline_floor_path(&data), offline_floor_path(&orphan)).unwrap();
        assert_eq!(
            check_watermarks_for_target(&orphan, &pin, "release", &pol1, &pol1_b, &vo9, &o9)
                .unwrap_err()
                .code,
            "offer-rollback"
        );

        // (d) Negative checks in commit_offline_offer.
        assert_eq!(
            commit_offline_offer(
                &data, &pin, "release", host_arch, &p_103, &fb, &b1, &o10, now, None
            )
            .unwrap_err()
            .code,
            "target-mismatch"
        );
        assert_eq!(
            commit_offline_offer(
                &data,
                &pin,
                "release",
                host_arch,
                &p_103,
                &fb,
                &b1,
                &o11_wrong_arch,
                now,
                None
            )
            .unwrap_err()
            .code,
            "target-arch"
        );
        assert_eq!(
            commit_offline_offer(
                &data, &pin, "release", host_arch, &p_102, &fa, &b1, &o9, now, None
            )
            .unwrap_err()
            .code,
            "offer-rollback"
        );
        assert_eq!(
            commit_offline_offer(
                &data, &pin, "release", host_arch, &p_103, &fb, &b1, &o10_alt, now, None
            )
            .unwrap_err()
            .code,
            "offer-conflict"
        );
        assert_eq!(
            commit_offline_offer(
                &data,
                &pin,
                "release",
                host_arch,
                &p_103,
                &fb,
                &b1,
                &o11_bad_adv,
                now,
                None
            )
            .unwrap_err()
            .code,
            "advisory-rollback"
        );
        assert_eq!(
            commit_offline_offer(
                &data,
                &pin,
                "release",
                host_arch,
                &p_103,
                &fb,
                &b1,
                &o11_conflict_adv,
                now,
                None
            )
            .unwrap_err()
            .code,
            "advisory-conflict"
        );
        assert_eq!(
            commit_offline_offer(
                &data,
                &pin,
                "release",
                host_arch,
                &p_102,
                &fb,
                &b1,
                &o11_downgrade,
                now,
                None
            )
            .unwrap_err()
            .code,
            "downgrade-refused"
        );

        // (f) Same-version respin 10 (a) -> 11 (b), pruning o10.cose, idempotent retry, and
        // transitive supersession 10 -> (interrupted 11) -> 12 (c) while a is still active!
        assert_eq!(
            commit_offline_offer(
                &data,
                &pin,
                "release",
                host_arch,
                &p_103,
                &fb,
                &b1,
                &o11,
                now,
                Some(&sha_c)
            )
            .unwrap_err()
            .code,
            "offer-order-unknown"
        );
        commit_offline_offer(
            &data,
            &pin,
            "release",
            host_arch,
            &p_103,
            &fb,
            &b1,
            &o11,
            now,
            Some(&sha_a),
        )
        .unwrap();
        assert!(
            !o10_cose.exists(),
            "stale offline offer cose must be pruned"
        );
        // Idempotent retry of interrupted 11 with sha_a still active succeeds; wrong active fails.
        commit_offline_offer(
            &data,
            &pin,
            "release",
            host_arch,
            &p_103,
            &fb,
            &b1,
            &o11,
            now,
            Some(&sha_a),
        )
        .unwrap();
        assert_eq!(
            commit_offline_offer(
                &data,
                &pin,
                "release",
                host_arch,
                &p_103,
                &fb,
                &b1,
                &o11,
                now,
                Some(&sha_c)
            )
            .unwrap_err()
            .code,
            "offer-order-unknown"
        );
        // Transitive supersession with 12 while sha_a is still active succeeds.
        commit_offline_offer(
            &data,
            &pin,
            "release",
            host_arch,
            &p_103,
            &fc,
            &b1,
            &o12,
            now,
            Some(&sha_a),
        )
        .unwrap();
        let entry12 = read_offline_floor(&data)
            .unwrap()
            .unwrap()
            .lane_entry(PRODUCT_LINUX_TREE, "release")
            .unwrap()
            .clone();
        assert_eq!(entry12.sequence, 12);
        assert_eq!(entry12.target_sha256, sha_c);
        assert_eq!(entry12.prior_target_sha256.as_deref(), Some(sha_a.as_str()));

        // (c) Simulated old 2.0.102 writer rewriting state.json preserves offline-offer-floor.json.
        let floor_bytes_before = fs::read(offline_floor_path(&data)).unwrap();
        mutate_state(&data, &pin, |st| {
            let e = st
                .lanes
                .entry(lane_key(PRODUCT_LINUX_TREE, "release"))
                .or_default();
            e.pending_install = Some(PendingInstall {
                coordinate: "2.0.103-r1".to_owned(),
                journal_version: "2.0.103".to_owned(),
                offer_sha256: o10_sha.clone(),
                offer_sequence: 10,
                started_unix: now,
                components: vec!["journal".to_owned()],
            });
            Ok(())
        })
        .unwrap();
        assert_eq!(
            fs::read(offline_floor_path(&data)).unwrap(),
            floor_bytes_before
        );

        // (g2) Older pending_install (seq 10) cannot cross offline floor (seq 12)!
        assert_eq!(
            check_watermarks_for_target(&data, &pin, "release", &pol1, &pol1_b, &vo10, &o10)
                .unwrap_err()
                .code,
            "offer-rollback"
        );

        // (h) commit_verified_offer rejects lower Linux offer, while Windows product stays isolated!
        let adv2_commit = VerifiedAdvisoryCommit {
            sequence: 2,
            document: b"adv2",
            signature: b"sig2",
        };
        assert_eq!(
            commit_verified_offer(
                &data,
                &pin,
                "release",
                &pol1,
                &pol1_b,
                &o11,
                &vo11,
                Some(adv2_commit),
                None
            )
            .unwrap_err()
            .code,
            "offer-rollback"
        );
        let (owin, vowin) = mk_offer(
            PRODUCT_WINDOWS_JOURNAL_X86_64,
            1,
            1,
            [2, 0, 100],
            1,
            "solstone-journal/release/2.0.100/win.msi",
            "x86_64",
            ba,
            1,
            b"wadv1",
        );
        commit_verified_offer(
            &data,
            &pin,
            "release",
            &pol1,
            &pol1_b,
            &owin,
            &vowin,
            Some(VerifiedAdvisoryCommit {
                sequence: 1,
                document: b"wadv1",
                signature: b"wsig1",
            }),
            None,
        )
        .unwrap();

        // Stale policy refused under lock after gen-2 commit.
        commit_verified_trust(&data, &pin, &b2, &r2, &pol2, &pol2_b).unwrap();
        assert_eq!(
            commit_offline_offer(
                &data, &pin, "release", host_arch, &p_103, &fc, &b1, &o12, now, None
            )
            .unwrap_err()
            .code,
            "policy-stale"
        );

        // (d2) All stale-online --same-version-replace downgrade traps refused (offer-order-unknown).
        let (o101_10, vo101_10) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            10,
            [2, 0, 101],
            1,
            &p_101,
            host_arch,
            ba,
            1,
            b"a1",
        );
        let (o102a_10, vo102a_10) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            10,
            [2, 0, 102],
            1,
            &p_102,
            host_arch,
            ba,
            1,
            b"a1",
        );
        let (o102b_11, _) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            11,
            [2, 0, 102],
            2,
            &p_102,
            host_arch,
            bb,
            1,
            b"a1",
        );
        // Case 0: no floor at all.
        let s0 = tmp.path().join("s0");
        commit_verified_trust(&s0, &pin, &b1, &r1, &pol1, &pol1_b).unwrap();
        assert_eq!(
            commit_offline_offer(
                &s0,
                &pin,
                "release",
                host_arch,
                &p_102,
                &fb,
                &b1,
                &o102b_11,
                now,
                Some(&sha_a)
            )
            .unwrap_err()
            .code,
            "offer-order-unknown"
        );
        // Case 1: earlier-version 2.0.101 online floor seq=10 while unrecorded 2.0.102-B is active.
        let s1 = tmp.path().join("s1");
        commit_verified_trust(&s1, &pin, &b1, &r1, &pol1, &pol1_b).unwrap();
        commit_verified_offer(
            &s1,
            &pin,
            "release",
            &pol1,
            &pol1_b,
            &o101_10,
            &vo101_10,
            Some(VerifiedAdvisoryCommit {
                sequence: 1,
                document: b"a1",
                signature: b"s1",
            }),
            None,
        )
        .unwrap();
        assert_eq!(
            commit_offline_offer(
                &s1,
                &pin,
                "release",
                host_arch,
                &p_102,
                &fb,
                &b1,
                &o102b_11,
                now,
                Some(&sha_c)
            )
            .unwrap_err()
            .code,
            "offer-order-unknown"
        );
        // Case 2 & 3: lagging --check (no installed_release) and online 2.0.102-A over unrecorded 2.0.102-C.
        let s2 = tmp.path().join("s2");
        commit_verified_trust(&s2, &pin, &b1, &r1, &pol1, &pol1_b).unwrap();
        commit_verified_offer(
            &s2,
            &pin,
            "release",
            &pol1,
            &pol1_b,
            &o102a_10,
            &vo102a_10,
            Some(VerifiedAdvisoryCommit {
                sequence: 1,
                document: b"a1",
                signature: b"s1",
            }),
            None,
        )
        .unwrap();
        assert_eq!(
            commit_offline_offer(
                &s2,
                &pin,
                "release",
                host_arch,
                &p_102,
                &fa,
                &b1,
                &o102a_10,
                now,
                Some(&sha_c)
            )
            .unwrap_err()
            .code,
            "offer-order-unknown"
        );
        // Even with installed_release = 2.0.102-A, unrecorded active sha_c refuses both == and >.
        record_installed_floor_for_product(
            &s2,
            &pin,
            PRODUCT_LINUX_TREE,
            "release",
            [2, 0, 102],
            1,
        )
        .unwrap();
        assert_eq!(
            commit_offline_offer(
                &s2,
                &pin,
                "release",
                host_arch,
                &p_102,
                &fa,
                &b1,
                &o102a_10,
                now,
                Some(&sha_c)
            )
            .unwrap_err()
            .code,
            "offer-order-unknown"
        );
        assert_eq!(
            commit_offline_offer(
                &s2,
                &pin,
                "release",
                host_arch,
                &p_102,
                &fb,
                &b1,
                &o102b_11,
                now,
                Some(&sha_c)
            )
            .unwrap_err()
            .code,
            "offer-order-unknown"
        );
        // Genuine online 2.0.102-A (active == sha_a matching verified cached offer_10) -> 2.0.102-B (11) succeeds!
        commit_offline_offer(
            &s2,
            &pin,
            "release",
            host_arch,
            &p_102,
            &fb,
            &b1,
            &o102b_11,
            now,
            Some(&sha_a),
        )
        .unwrap();

        // (j) Corrupt / unknown-field / bad-coordinate / symlinked floor fails closed.
        let bad_cases = [
            r#"{"v":2,"lanes":{}}"#.to_owned(),
            r#"{"v":1,"lanes":{},"extra":1}"#.to_owned(),
            fs::read_to_string(offline_floor_path(&data))
                .unwrap()
                .replace("2.0.103-r3", "2.0.999-r1"),
            fs::read_to_string(offline_floor_path(&data))
                .unwrap()
                .replace(".tar.gz", ".release"),
            fs::read_to_string(offline_floor_path(&data))
                .unwrap()
                .replace(
                    "solstone-journal/release/2.0.103/",
                    "solstone/release/2.0.103-r3/",
                ),
        ];
        for raw in bad_cases {
            let bd = tmp
                .path()
                .join(format!("bad-{}", sha256(raw.as_bytes())[0]));
            fs::create_dir_all(auth_dir(&bd)).unwrap();
            fs::write(offline_floor_path(&bd), raw).unwrap();
            assert_eq!(
                read_offline_floor(&bd).unwrap_err().code,
                "pq-state-corrupt"
            );
        }
        #[cfg(unix)]
        {
            let sd = tmp.path().join("sym-floor");
            fs::create_dir_all(auth_dir(&sd)).unwrap();
            let decoy = tmp.path().join("decoy.json");
            fs::write(&decoy, b"{}").unwrap();
            std::os::unix::fs::symlink(&decoy, offline_floor_path(&sd)).unwrap();
            assert_eq!(
                check_watermarks_for_target(&sd, &pin, "release", &pol1, &pol1_b, &vo10, &o10)
                    .unwrap_err()
                    .code,
                "pq-state-corrupt"
            );
        }

        // Online accepted_release and installed_release carrying desktop_version must not break
        // journal-only offer.cose commit_offline_offer (which has no parsed desktop_version),
        // while lower coordinate/journal floors are still refused.
        let desk = tmp.path().join("with-desktop-floor");
        commit_verified_trust(&desk, &pin, &b1, &r1, &pol1, &pol1_b).unwrap();
        commit_verified_offer(
            &desk,
            &pin,
            "release",
            &pol1,
            &pol1_b,
            &o10,
            &vo10,
            Some(VerifiedAdvisoryCommit {
                sequence: 2,
                document: b"adv2",
                signature: b"sig2",
            }),
            Some([2, 0, 103]),
        )
        .unwrap();
        let mut st_d: serde_json::Value =
            serde_json::from_slice(&fs::read(state_path(&desk)).unwrap()).unwrap();
        st_d["lanes"]["solstone-linux-tree/release"]["installed_release"] =
            st_d["lanes"]["solstone-linux-tree/release"]["accepted_release"].clone();
        fs::write(state_path(&desk), serde_json::to_vec(&st_d).unwrap()).unwrap();
        // Higher-seq respin succeeds with desktop_version present on both accepted & installed.
        commit_offline_offer(
            &desk,
            &pin,
            "release",
            host_arch,
            &p_103,
            &fb,
            &b1,
            &o11,
            now,
            Some(&sha_a),
        )
        .unwrap();
        // Lower journal coordinate still refuses downgrade-refused.
        let (o_102_low, _) = mk_offer(
            PRODUCT_LINUX_TREE,
            1,
            15,
            [2, 0, 102],
            9,
            &p_102,
            host_arch,
            ba,
            2,
            b"adv2",
        );
        assert_eq!(
            commit_offline_offer(
                &desk, &pin, "release", host_arch, &p_102, &fa, &b1, &o_102_low, now, None,
            )
            .unwrap_err()
            .code,
            "downgrade-refused"
        );
    }

    #[test]
    fn commit_offline_offer_binds_canonical_journal_archive_and_rejects_signed_siblings() {
        let now: u64 = 1_800_000_000;
        let host_arch = crate::auth::profile::compiled_linux_arch().expect("linux test host arch");
        let other_arch = if host_arch == "x86_64" {
            "aarch64"
        } else {
            "x86_64"
        };
        let r1_sk = SigningKey::from_label("sib-root");
        let leaf_sk = SigningKey::from_label("sib-leaf");
        let pin = Root::new(1, r1_sk.public_key.clone()).unwrap();
        let pol = Policy {
            root_generation: 1,
            root_kid: r1_sk.kid,
            generation: 1,
            issued: now - 60,
            expires: now + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf_sk.kid,
                public_key: leaf_sk.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned(), "staging".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: vec![],
        };
        let bundle = Bundle {
            policy: sign1(&r1_sk, TYP_POLICY, &pol.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let (r1, pol1, pol1_b) = verify_bundle_with_policy_bytes(&bundle, &pin, now).unwrap();

        let tmp = tempfile::tempdir().unwrap();
        let write_f = |name: &str, bytes: &[u8]| {
            let p = tmp.path().join(name);
            fs::write(&p, bytes).unwrap();
            p
        };
        let canon_103_bytes = b"journal-103-canonical";
        let canon_104_bytes = b"journal-104-canonical";
        let rel_bytes = b"product=solstone-journal\nversion=2.0.104\n";
        let sha_bytes = b"deadbeef  solstone-journal-2.0.104.tar.gz\n";
        let boot_bytes = b"#!/bin/sh\nBOOTSTRAP_REVISION=6\n";
        let plat_bytes = b"{\"version\":\"2.0.104\"}";
        let pkg_bytes = b"deb-payload";
        let old_ver_bytes = b"journal-103-carried-in-104";
        let wrong_lane_bytes = b"journal-staging-in-release";
        let other_arch_bytes = b"journal-other-arch";
        let adv_bytes = b"{\"sequence\":1}";
        let adv_path = format!(
            "{}{}.json",
            crate::auth::ADVISORY_IMMUTABLE_PREFIX,
            hex(&sha256(adv_bytes))
        );

        let f_103 = write_f("103.tar.gz", canon_103_bytes);
        let f_104 = write_f("104.tar.gz", canon_104_bytes);
        let f_rel = write_f("104.release", rel_bytes);
        let f_sha = write_f("104.sha256", sha_bytes);
        let f_boot = write_f("104-install.sh", boot_bytes);
        let f_plat = write_f("platform.json", plat_bytes);
        let f_pkg = write_f("104.deb", pkg_bytes);
        let f_old = write_f("old.tar.gz", old_ver_bytes);
        let f_wlane = write_f("wlane.tar.gz", wrong_lane_bytes);
        let f_oarch = write_f("oarch.tar.gz", other_arch_bytes);
        let f_adv = write_f("adv.json", adv_bytes);
        let f_trust = write_f("trust.cbor", &bundle);

        let canon_103_path =
            canonical_linux_journal_archive_path("release", [2, 0, 103], host_arch);
        let canon_104_path =
            canonical_linux_journal_archive_path("release", [2, 0, 104], host_arch);
        let p_rel = format!(
            "solstone-journal/release/2.0.104/solstone-journal-2.0.104-linux-{host_arch}.release"
        );
        let p_sha = format!(
            "solstone-journal/release/2.0.104/solstone-journal-2.0.104-linux-{host_arch}.sha256"
        );
        let p_boot =
            "solstone-journal/release/2.0.104/solstone-journal-2.0.104-install.sh".to_owned();
        let p_plat_copy = format!(
            "solstone/release/2.0.104-r1/solstone-journal-2.0.104-linux-{host_arch}.tar.gz"
        );
        let p_plat_json = "solstone/release/2.0.104-r1/platform.json".to_owned();
        let p_pkg =
            format!("solstone/release/2.0.104-r1/solstone-journal-2.0.104-linux-{host_arch}.deb");
        let p_old_ver = canonical_linux_journal_archive_path("release", [2, 0, 103], host_arch);
        let p_wrong_lane = canonical_linux_journal_archive_path("staging", [2, 0, 104], host_arch);
        let p_other_arch = canonical_linux_journal_archive_path("release", [2, 0, 104], other_arch);

        let mk_t = |path: &str, kind: &str, arch: &str, bytes: &[u8]| Target {
            path: path.to_owned(),
            kind: kind.to_owned(),
            arch: arch.to_owned(),
            length: bytes.len() as u64,
            sha256: sha256(bytes),
        };
        let adv_ref = AdvisoryRef {
            path: adv_path.clone(),
            length: adv_bytes.len() as u64,
            sha256: sha256(adv_bytes),
            sequence: 1,
        };

        let mut targets_104 = vec![
            mk_t(&canon_104_path, "archive", host_arch, canon_104_bytes),
            mk_t(&p_rel, "release", host_arch, rel_bytes),
            mk_t(&p_sha, "checksum", host_arch, sha_bytes),
            mk_t(&p_boot, "bootstrap", "any", boot_bytes),
            mk_t(&p_plat_copy, "archive", host_arch, canon_104_bytes),
            mk_t(&p_plat_json, "catalogue", "any", plat_bytes),
            mk_t(&p_pkg, "package", host_arch, pkg_bytes),
            mk_t(&p_old_ver, "archive", host_arch, old_ver_bytes),
            mk_t(&p_wrong_lane, "archive", host_arch, wrong_lane_bytes),
            mk_t(&p_other_arch, "archive", other_arch, other_arch_bytes),
        ];
        targets_104.sort_by(|a, b| a.path.cmp(&b.path));
        let o_104 = sign_offer(
            &leaf_sk,
            &Offer {
                product: PRODUCT_LINUX_TREE.to_owned(),
                lane: "release".to_owned(),
                policy_generation: 1,
                sequence: 11,
                issued: now - 30,
                expires: now + 7 * DAY,
                release: Release::new([2, 0, 104], 1),
                targets: targets_104,
                advisories: vec![adv_ref.clone()],
            },
        )
        .unwrap();
        let f_o104 = write_f("o104.cose", &o_104);

        let o_bad_kind = sign_offer(
            &leaf_sk,
            &Offer {
                product: PRODUCT_LINUX_TREE.to_owned(),
                lane: "release".to_owned(),
                policy_generation: 1,
                sequence: 12,
                issued: now - 30,
                expires: now + 7 * DAY,
                release: Release::new([2, 0, 104], 2),
                targets: vec![mk_t(&canon_104_path, "release", host_arch, canon_104_bytes)],
                advisories: vec![adv_ref.clone()],
            },
        )
        .unwrap();
        let o_arch_any = sign_offer(
            &leaf_sk,
            &Offer {
                product: PRODUCT_LINUX_TREE.to_owned(),
                lane: "release".to_owned(),
                policy_generation: 1,
                sequence: 13,
                issued: now - 30,
                expires: now + 7 * DAY,
                release: Release::new([2, 0, 104], 3),
                targets: vec![mk_t(&canon_104_path, "archive", "any", canon_104_bytes)],
                advisories: vec![adv_ref.clone()],
            },
        )
        .unwrap();
        let o_103 = sign_offer(
            &leaf_sk,
            &Offer {
                product: PRODUCT_LINUX_TREE.to_owned(),
                lane: "release".to_owned(),
                policy_generation: 1,
                sequence: 10,
                issued: now - 30,
                expires: now + 7 * DAY,
                release: Release::new([2, 0, 103], 1),
                targets: vec![mk_t(&canon_103_path, "archive", host_arch, canon_103_bytes)],
                advisories: vec![adv_ref],
            },
        )
        .unwrap();

        let siblings: Vec<(&str, &str, &Path, &[u8], &str)> = vec![
            (host_arch, &p_rel, &f_rel, &o_104, "target-unknown"),
            (host_arch, &p_sha, &f_sha, &o_104, "target-unknown"),
            (host_arch, &p_boot, &f_boot, &o_104, "target-unknown"),
            (host_arch, &p_plat_copy, &f_104, &o_104, "target-unknown"),
            (host_arch, &p_plat_json, &f_plat, &o_104, "target-unknown"),
            (host_arch, &p_pkg, &f_pkg, &o_104, "target-unknown"),
            (host_arch, &p_old_ver, &f_old, &o_104, "target-unknown"),
            (host_arch, &p_wrong_lane, &f_wlane, &o_104, "target-unknown"),
            (host_arch, &p_other_arch, &f_oarch, &o_104, "target-unknown"),
            (other_arch, &p_other_arch, &f_oarch, &o_104, "target-arch"),
            (host_arch, &adv_path, &f_adv, &o_104, "target-unknown"),
            (
                host_arch,
                &canon_104_path,
                &f_104,
                &o_bad_kind,
                "target-unknown",
            ),
            (
                host_arch,
                &canon_104_path,
                &f_104,
                &o_arch_any,
                "target-arch",
            ),
        ];

        // Case 1: uninitialized offline floor must stay absent on every signed sibling target.
        let empty_dir = tmp.path().join("empty-floor");
        commit_verified_trust(&empty_dir, &pin, &bundle, &r1, &pol1, &pol1_b).unwrap();
        let st_before = fs::read(state_path(&empty_dir)).unwrap();
        for (req_arch, path, file, offer_bytes, want_code) in &siblings {
            let err = commit_offline_offer(
                &empty_dir,
                &pin,
                "release",
                req_arch,
                path,
                file,
                &bundle,
                offer_bytes,
                now,
                None,
            )
            .unwrap_err();
            assert_eq!(
                err.code, *want_code,
                "empty floor path={path} arch={req_arch}"
            );
            assert!(!offline_floor_path(&empty_dir).exists());
            assert!(!offline_offers_dir(&empty_dir).exists());
            assert_eq!(fs::read(state_path(&empty_dir)).unwrap(), st_before);
        }

        // Also via commit_offline_offer_with_pin CLI helper path.
        let cli_err = crate::auth::commit_offline_offer_with_pin(
            &crate::auth::CommitOfferRequest {
                trust: f_trust,
                offer: f_o104,
                lane: "release".to_owned(),
                arch: host_arch.to_owned(),
                path: p_plat_copy.clone(),
                file: f_104.clone(),
                state_dir: empty_dir.clone(),
                same_version_replace: false,
                active_archive_sha256: None,
            },
            &pin,
            now,
        )
        .unwrap_err();
        assert_eq!(cli_err.code, "target-unknown");
        assert!(!offline_floor_path(&empty_dir).exists());

        // Case 2: populated offline floor (seq 10) must stay byte-for-byte unchanged on higher-seq siblings.
        let pop_dir = tmp.path().join("pop-floor");
        commit_verified_trust(&pop_dir, &pin, &bundle, &r1, &pol1, &pol1_b).unwrap();
        commit_offline_offer(
            &pop_dir,
            &pin,
            "release",
            host_arch,
            &canon_103_path,
            &f_103,
            &bundle,
            &o_103,
            now,
            None,
        )
        .unwrap();
        let floor_before = fs::read(offline_floor_path(&pop_dir)).unwrap();
        let list_offers = |d: &Path| {
            let mut names: Vec<_> = fs::read_dir(offline_offers_dir(d))
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        };
        let offers_before = list_offers(&pop_dir);
        for (req_arch, path, file, offer_bytes, want_code) in &siblings {
            let err = commit_offline_offer(
                &pop_dir,
                &pin,
                "release",
                req_arch,
                path,
                file,
                &bundle,
                offer_bytes,
                now,
                None,
            )
            .unwrap_err();
            assert_eq!(
                err.code, *want_code,
                "populated floor path={path} arch={req_arch}"
            );
            assert_eq!(
                fs::read(offline_floor_path(&pop_dir)).unwrap(),
                floor_before
            );
            assert_eq!(list_offers(&pop_dir), offers_before);
        }

        // Canonical archive in the exact same offer advances the floor cleanly.
        commit_offline_offer(
            &pop_dir,
            &pin,
            "release",
            host_arch,
            &canon_104_path,
            &f_104,
            &bundle,
            &o_104,
            now,
            None,
        )
        .unwrap();
        let advanced = read_offline_floor(&pop_dir)
            .unwrap()
            .unwrap()
            .lane_entry(PRODUCT_LINUX_TREE, "release")
            .unwrap()
            .clone();
        assert_eq!(advanced.sequence, 11);
        assert_eq!(advanced.target_path, canon_104_path);
        assert_eq!(advanced.target_sha256, hex(&sha256(canon_104_bytes)));

        // Case 3: staging lane requires staging canonical path and refuses release sibling.
        let mut stg_targets = vec![
            mk_t(&p_wrong_lane, "archive", host_arch, wrong_lane_bytes),
            mk_t(&canon_104_path, "archive", host_arch, canon_104_bytes),
        ];
        stg_targets.sort_by(|a, b| a.path.cmp(&b.path));
        let o_stg = sign_offer(
            &leaf_sk,
            &Offer {
                product: PRODUCT_LINUX_TREE.to_owned(),
                lane: "staging".to_owned(),
                policy_generation: 1,
                sequence: 20,
                issued: now - 30,
                expires: now + 7 * DAY,
                release: Release::new([2, 0, 104], 1),
                targets: stg_targets,
                advisories: Vec::new(),
            },
        )
        .unwrap();
        assert_eq!(
            commit_offline_offer(
                &pop_dir,
                &pin,
                "staging",
                host_arch,
                &canon_104_path,
                &f_104,
                &bundle,
                &o_stg,
                now,
                None,
            )
            .unwrap_err()
            .code,
            "target-unknown"
        );
        assert!(
            read_offline_floor(&pop_dir)
                .unwrap()
                .unwrap()
                .lane_entry(PRODUCT_LINUX_TREE, "staging")
                .is_none()
        );
        commit_offline_offer(
            &pop_dir,
            &pin,
            "staging",
            host_arch,
            &p_wrong_lane,
            &f_wlane,
            &bundle,
            &o_stg,
            now,
            None,
        )
        .unwrap();
        assert_eq!(
            read_offline_floor(&pop_dir)
                .unwrap()
                .unwrap()
                .lane_entry(PRODUCT_LINUX_TREE, "staging")
                .unwrap()
                .target_path,
            p_wrong_lane
        );
    }
}
