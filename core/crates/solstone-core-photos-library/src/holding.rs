// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private Photos Library holding area (`config/photos-library/`), rebuildable
//! SQLite query cache, lease-based wanted list, range estimates, and dashboard
//! state snapshot builder.
//!
//! Durability & privacy contract:
//! - Plain JSON files under `config/photos-library/` are the sole durable
//!   authority for scanned metadata, selection decisions, left-out counts,
//!   moments, learned routine places, and wanted-list progress.
//! - `config/photos-library/selection/selection_cache.sqlite` is a pure cache:
//!   deleting and rebuilding it produces identical decisions and SHA-256 digest.
//! - Never indexed, searched, shown, or offered to agents.
//! - `turn_off()` removes `config/photos-library/` completely while keeping all
//!   landed `chronicle/` photos and `config/photos/received/` suppression intact.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use jiff::{SignedDuration, Timestamp};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_entity::faceprints;
use solstone_core_journal_io::locking::{FileLock, LockOptions, hold_lock};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace, create_directory_with_mode};
use solstone_core_segment::photo_observation::read_or_project_photo_observation;

use crate::apple_adapter::{
    DeviceScanSlice, MergedAssetAlias, SmartAlbumContractOptions, is_hidden_asset,
    normalize_client_platform, resolve_smart_album_mode, rows_contain_captured_by_me,
    rows_contain_recently_saved, select_multi_device_library_rows,
};
use crate::geo::{GeoResolver, parse_utc_ts};
use crate::received::{PhotoReceipt, ReceivedLedgerSnapshot};
use crate::scan::{ScanOwner, require_finished_scan_batches, require_scan_owner};
use crate::selection::aggregate_left_out_buckets;
use crate::types::{
    AppleSmartAlbumMode, AssetDecision, ChoiceView, DecisionKind, DeviceState, LandedPhotoItem,
    LandedPhotosPage, LeftOutBreakdown, OwnerCorrections, PhotosDashboardState, ProgressView,
    RangeEstimate, RangeSpec, ScanAssetRow, ScanProgressView, SelectionConfig, SelectionOutput,
    SelectionSummary, SmartAlbumCatalogEntry, WantedItem, WantedResponse,
};

pub const HOLDING_DIR_REL: &str = "config/photos-library";
const TURNED_OFF_MARKER_REL: &str = "config/photos/turned_off.json";
const CAPABLE_DEVICES_REL: &str = "config/photos/capable_devices.json";
const CAPABLE_DEVICES_LOCK_REL: &str = "config/photos/.capable-devices.lock";
const LOCK_NAME: &str = ".photos-library.lock";
const PRIVATE_DIR_MODE: u32 = 0o700;
const PRIVATE_FILE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };
const DEFAULT_LEASE_SECONDS: i64 = 300;
/// Bounded multi-device exponential backoff once all eligible holding devices report
/// `icloud_waiting` for an asset: 5 m → 15 m → 1 h → 6 h.
const ICLOUD_BACKOFF_SECS: [i64; 4] = [300, 900, 3_600, 21_600];
pub const SCAN_BUSY: &str = "A full photo scan is in progress.";
pub const SCAN_RESTART: &str = "Start a new full photo scan.";
pub const HIGHER_FIDELITY_SCAN_ACTIVE: &str =
    "Another paired device already manages photo selection with richer smart-album metadata.";
pub const NON_OWNER_CATALOG_REQUIRED: &str =
    "Smart album catalog is required when submitting incremental changes from a non-owner device.";
pub const PHOTOS_NOT_SET_UP: &str = "photos library source is not set up yet";
pub const PHOTOS_SCAN_INCOMPLETE: &str = "a full photo scan is not complete";
pub const PHOTOS_NO_CHOSEN_RANGE: &str = "no photo range is chosen yet";
pub const CHOICE_ALREADY_SAVED: &str = "choice_already_saved";
pub const PHOTOS_TURNED_OFF: &str = "photos library source is turned off";

/// Whether a holding mutation error reflects an unmet lifecycle precondition
/// (client/state refusal -> HTTP 400) rather than an I/O or corruption failure (HTTP 500).
#[must_use]
pub fn is_precondition_error(err: &str) -> bool {
    matches!(
        err,
        PHOTOS_NOT_SET_UP
            | PHOTOS_SCAN_INCOMPLETE
            | PHOTOS_NO_CHOSEN_RANGE
            | PHOTOS_TURNED_OFF
            | CHOICE_ALREADY_SAVED
    )
}
const MAX_BATCH_ROWS: usize = 5_000;
const MAX_WANTED_LIMIT: usize = 100;
/// Others' photos one lease withdraws after the face setting turns off. The
/// rest wait for later leases, or for Sense, which withdraws any it reaches;
/// none is offered meanwhile. Bounds the lease's holding-lock span.
pub(crate) const FACE_WITHDRAWALS_PER_LEASE: usize = 16;
const PHOTOS_PAGE_SIZE: usize = 60;
const SQLITE_CACHE_SCHEMA_VERSION: &str = "3";
const LEGACY_FLAT_OWNER_CID: &str = "__legacy__";
const DECISIONS_CACHE_CAP: usize = 8;
const DASHBOARD_CACHE_CAP: usize = 256;
const DASHBOARD_CACHE_MIN_ITEMS: usize = 128;
/// Presence window matching `solstone_core_sol_link::CLIENT_STALE_MS` (120 s).
pub const DEVICE_CONNECTED_WINDOW_SECS: i64 = 120;
const DEVICE_CONNECTED_WINDOW_MS: i64 = DEVICE_CONNECTED_WINDOW_SECS * 1_000;
const DEVICE_FUTURE_CLOCK_DRIFT_MS: i64 = 60_000;

type DecisionsCacheEntries = Vec<(PathBuf, Arc<CachedDecisions>)>;

#[derive(Clone)]
struct CachedDashboardCounts {
    fingerprint: [u8; 32],
    generation: u64,
    live_in_journal: usize,
    has_apple_receipt: bool,
    chosen_total: usize,
    arrived: usize,
    transferred: usize,
    pending_analysis: usize,
    in_journal_in_range: usize,
    moved_to_trash: usize,
    waiting_on_phone: usize,
    ranges: BTreeMap<String, RangeEstimate>,
    left_out: LeftOutBreakdown,
}

struct DashboardCacheSlot {
    generation: u64,
    entry: Option<Arc<CachedDashboardCounts>>,
}

type DashboardCacheEntries = Vec<(PathBuf, DashboardCacheSlot)>;

static SELECTION_CACHE_GEN: AtomicU64 = AtomicU64::new(1);
static DECISIONS_CACHE: LazyLock<Mutex<DecisionsCacheEntries>> =
    LazyLock::new(|| Mutex::new(Vec::new()));
static DASHBOARD_COUNTS_CACHE: LazyLock<Mutex<DashboardCacheEntries>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

pub(crate) fn invalidate_photos_dashboard_cache(journal: &Path) {
    let key = dashboard_cache_key(journal);
    if let Ok(mut cache) = DASHBOARD_COUNTS_CACHE.lock() {
        if let Some((_, slot)) = cache.iter_mut().find(|(k, _)| k == &key) {
            slot.generation = slot.generation.saturating_add(1);
            slot.entry = None;
        } else {
            if cache.len() >= DASHBOARD_CACHE_CAP {
                cache.remove(0);
            }
            cache.push((
                key,
                DashboardCacheSlot {
                    generation: 1,
                    entry: None,
                },
            ));
        }
    }
}

fn dashboard_cache_generation(key: &Path) -> u64 {
    DASHBOARD_COUNTS_CACHE
        .lock()
        .ok()
        .and_then(|cache| {
            cache
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, s)| s.generation)
        })
        .unwrap_or(0)
}

fn feed_path_stat(hasher: &mut Sha256, tag: &str, path: &Path) {
    hasher.update(tag.as_bytes());
    hasher.update([0]);
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            hasher.update([1]);
            hasher.update(meta.len().to_le_bytes());
            if let Ok(mtime) = meta.modified()
                && let Ok(dur) = mtime.duration_since(UNIX_EPOCH)
            {
                hasher.update(dur.as_secs().to_le_bytes());
                hasher.update(dur.subsec_nanos().to_le_bytes());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                hasher.update(meta.ctime().to_le_bytes());
                hasher.update(meta.ctime_nsec().to_le_bytes());
                hasher.update(meta.ino().to_le_bytes());
            }
        }
        Err(_) => hasher.update([0]),
    }
    hasher.update([0xff]);
}

fn dashboard_counts_fingerprint(
    journal: &Path,
    now_minute: i64,
    profile_pics_enabled: bool,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"photos-dash-v1:");
    hasher.update(now_minute.to_le_bytes());
    hasher.update([u8::from(profile_pics_enabled)]);

    let root = holding_root(journal);
    for (tag, path) in [
        ("root", root.clone()),
        ("state", root.join("state.json")),
        ("decisions", root.join("selection/decisions.json")),
        ("aliases", root.join("selection/aliases.json")),
        ("wanted", root.join("wanted/state.json")),
        ("turned_off", journal.join(TURNED_OFF_MARKER_REL)),
        ("removals", journal.join("config/removals")),
    ] {
        feed_path_stat(&mut hasher, tag, &path);
    }

    let received_dir = journal.join("config/photos/received");
    feed_path_stat(&mut hasher, "recv", &received_dir);
    if let Ok(entries) = fs::read_dir(&received_dir) {
        let mut shards: Vec<(String, PathBuf)> = entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = e.file_name().to_str()?.to_owned();
                (name.len() == 2 && name.bytes().all(|b| b.is_ascii_hexdigit()))
                    .then(|| (name, e.path()))
            })
            .collect();
        shards.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, path) in shards {
            feed_path_stat(&mut hasher, &name, &path);
        }
    }

    let chronicle = journal.join("chronicle");
    feed_path_stat(&mut hasher, "chronicle", &chronicle);
    let days = solstone_core_journal_io::day_dirs(journal).unwrap_or_default();
    for (day, dir) in std::collections::BTreeMap::from_iter(days) {
        let photos_dir = dir.join("photos");
        if photos_dir.is_dir() {
            feed_path_stat(&mut hasher, &day, &photos_dir);
        }
    }

    hasher.finalize().into()
}

fn dashboard_cache_key(journal: &Path) -> PathBuf {
    fs::canonicalize(journal).unwrap_or_else(|_| journal.to_path_buf())
}

fn lookup_dashboard_counts(
    key: &Path,
    fingerprint: [u8; 32],
    generation: u64,
) -> Option<Arc<CachedDashboardCounts>> {
    let cache = DASHBOARD_COUNTS_CACHE.lock().ok()?;
    cache.iter().find_map(|(k, slot)| {
        (k == key && slot.generation == generation)
            .then(|| {
                slot.entry
                    .as_ref()
                    .filter(|e| e.fingerprint == fingerprint && e.generation == generation)
                    .map(Arc::clone)
            })
            .flatten()
    })
}

fn store_dashboard_counts(key: PathBuf, entry: Arc<CachedDashboardCounts>) {
    if let Ok(mut cache) = DASHBOARD_COUNTS_CACHE.lock() {
        if let Some((_, slot)) = cache.iter_mut().find(|(k, _)| k == &key) {
            if slot.generation > entry.generation {
                return;
            }
            slot.generation = entry.generation;
            slot.entry = Some(entry);
            return;
        }
        if cache.len() >= DASHBOARD_CACHE_CAP {
            cache.remove(0);
        }
        let generation = entry.generation;
        cache.push((
            key,
            DashboardCacheSlot {
                generation,
                entry: Some(entry),
            },
        ));
    }
}

/// Feature flag in `config/journal.json` (`photos_library.enabled`).
/// ON by default: absent config or absent key reads as on, `false` or any
/// non-boolean value reads as off.
#[must_use]
pub fn photos_library_enabled(journal: &Path) -> bool {
    let bytes = match fs::read(journal.join("config/journal.json")) {
        Ok(b) => b,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return true,
        Err(_) => return false,
    };
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return false;
    };
    match val.get("photos_library").and_then(|s| s.get("enabled")) {
        None => true,
        Some(v) => v == &serde_json::Value::Bool(true),
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct CapableDeviceRecord {
    cid: String,
    name: String,
    /// Normalized `"iphone"`, `"ipad"`, or `"mac"`.
    kind: String,
    last_seen_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct CapableDevicesFile {
    schema: u32,
    devices: BTreeMap<String, CapableDeviceRecord>,
}

fn normalize_capable_device_kind(kind: Option<&str>) -> Option<&'static str> {
    match kind.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("iphone") => Some("iphone"),
        Some("ipad") => Some("ipad"),
        Some("mac") => Some("mac"),
        _ => None,
    }
}

fn is_mac_client(
    device_kind: Option<&str>,
    client_platform: Option<&str>,
    dev: Option<&DeviceState>,
) -> bool {
    device_kind.is_some_and(|k| k.trim().eq_ignore_ascii_case("mac"))
        || client_platform.is_some_and(|p| p.trim().eq_ignore_ascii_case("macos"))
        || dev.is_some_and(|d| {
            d.kind.trim().eq_ignore_ascii_case("mac")
                || d.client_platform
                    .as_deref()
                    .is_some_and(|p| p.trim().eq_ignore_ascii_case("macos"))
        })
}

fn lock_capable_devices(journal: &Path) -> Result<FileLock, String> {
    let photos_dir = journal.join("config/photos");
    create_directory_with_mode(&photos_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    hold_lock(
        journal.join(CAPABLE_DEVICES_LOCK_REL),
        LockOptions {
            timeout: Duration::from_secs(15),
            ..LockOptions::default()
        },
    )
    .map_err(|e| e.to_string())
}

/// Record that a paired iPhone or iPad running a photos-capable app reported in.
/// Stored outside `config/photos-library/` so reporting capability never creates
/// a holding area before the owner turns Photos on, and survives `turn_off()`.
pub fn record_capable_device(
    journal: &Path,
    cid: &str,
    device_name: Option<&str>,
    device_kind: Option<&str>,
) -> Result<bool, String> {
    let Some(kind) = normalize_capable_device_kind(device_kind) else {
        return Ok(false);
    };
    let _lock = lock_capable_devices(journal)?;
    let path = journal.join(CAPABLE_DEVICES_REL);
    let mut file: CapableDevicesFile =
        read_json_optional(&path)?.unwrap_or_else(|| CapableDevicesFile {
            schema: 1,
            devices: BTreeMap::new(),
        });
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());
    let entry = file.devices.entry(cid.to_owned()).or_default();
    entry.cid = cid.to_owned();
    if let Some(n) = device_name
        && !n.trim().is_empty()
    {
        entry.name = n.trim().to_owned();
    }
    entry.kind = kind.to_owned();
    entry.last_seen_at = now;
    write_json_private(&path, &file)?;
    Ok(true)
}

/// Remove a device from the capable-device registry (e.g. on unpair).
pub fn remove_capable_device(journal: &Path, cid: &str) -> Result<bool, String> {
    let path = journal.join(CAPABLE_DEVICES_REL);
    if !path.is_file() {
        return Ok(false);
    }
    let _lock = lock_capable_devices(journal)?;
    let mut file: CapableDevicesFile = match read_json_optional(&path)? {
        Some(f) => f,
        None => return Ok(false),
    };
    let removed = file.devices.remove(cid).is_some();
    if removed {
        write_json_private(&path, &file)?;
    }
    Ok(removed)
}

fn read_authorized_client_cids_inner(journal: &Path) -> Option<BTreeSet<String>> {
    let path = journal.join("link/authorized_clients.json");
    let bytes = fs::read(path).ok()?;
    let arr = serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()?
        .as_array()?
        .clone();
    let mut cids = BTreeSet::new();
    for item in arr {
        let Some(obj) = item.as_object() else {
            continue;
        };
        if obj.get("kind").is_some_and(|k| k != "cert") {
            continue;
        }
        if let Some(fp) = obj.get("fingerprint").and_then(serde_json::Value::as_str) {
            cids.insert(fp.to_owned());
        }
    }
    Some(cids)
}

pub(crate) fn read_authorized_client_cids(journal: &Path) -> Option<BTreeSet<String>> {
    read_authorized_client_cids_inner(journal)
}

pub(crate) fn read_link_device_last_seen(journal: &Path) -> BTreeMap<String, String> {
    let path = journal.join("link/devices.json");
    let Ok(bytes) = fs::read(path) else {
        return BTreeMap::new();
    };
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return BTreeMap::new();
    };
    let Some(obj) = val.as_object() else {
        return BTreeMap::new();
    };
    let mut out = BTreeMap::new();
    for (cid, entry) in obj {
        if let Some(ts) = entry
            .get("last_seen_at")
            .and_then(serde_json::Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            out.insert(cid.clone(), ts.to_owned());
        }
    }
    out
}

/// Distinct capable device kinds (`"iphone"`, `"ipad"`, `"mac"`) among currently paired
/// devices that have reported in.
#[must_use]
pub fn capable_device_kinds(journal: &Path) -> Vec<String> {
    let path = journal.join(CAPABLE_DEVICES_REL);
    let Ok(Some(file)) = read_json_optional::<CapableDevicesFile>(&path) else {
        return Vec::new();
    };
    let authorized = read_authorized_client_cids(journal);
    let mut has_iphone = false;
    let mut has_ipad = false;
    let mut has_mac = false;
    for rec in file.devices.values() {
        if let Some(auth) = authorized.as_ref()
            && !auth.contains(&rec.cid)
        {
            continue;
        }
        match normalize_capable_device_kind(Some(&rec.kind)) {
            Some("iphone") => has_iphone = true,
            Some("ipad") => has_ipad = true,
            Some("mac") => has_mac = true,
            _ => {}
        }
    }
    let mut kinds = Vec::new();
    if has_iphone {
        kinds.push("iphone".to_owned());
    }
    if has_ipad {
        kinds.push("ipad".to_owned());
    }
    if has_mac {
        kinds.push("mac".to_owned());
    }
    kinds
}

/// Fast O(1) attention check for shell badge polling (`GET /api/shell/badges`).
///
/// Equivalent to `photos_library_enabled(journal) && dashboard_state(journal).state == "needs_attention"`,
/// without reading `decisions.json`, scanning `chronicle/*/photos/`, or loading the face index.
#[must_use]
pub fn photos_needs_attention(journal: &Path) -> bool {
    if !photos_library_enabled(journal) || !holding_root(journal).is_dir() {
        return false;
    }
    match load_holding_state(journal) {
        Ok(s) => s.attention_reason.is_some(),
        Err(_) => true,
    }
}

/// Lightweight read-only catalog state for `GET /app/sources/api/catalog`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotosCatalogState {
    Connected,
    SettingUp,
    Paused,
    Attention,
    Disconnected,
    Available,
    Off,
}

/// Read-only O(1) Photos catalog summary matching [`photos_needs_attention`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotosCatalogStatus {
    pub state: PhotosCatalogState,
    pub attention_reason: Option<String>,
}

/// Compute the Photos Library catalog state without reading `decisions.json`,
/// scanning `chronicle/`, or taking any file lock. Always returns a status so
/// the Photos entry stays discoverable across every journal configuration.
#[must_use]
pub fn photos_catalog_status(journal: &Path) -> PhotosCatalogStatus {
    if !photos_library_enabled(journal) {
        return PhotosCatalogStatus {
            state: PhotosCatalogState::Off,
            attention_reason: None,
        };
    }
    if !holding_root(journal).is_dir() {
        let is_off = journal.join(TURNED_OFF_MARKER_REL).is_file()
            || crate::collections::has_apple_library_received_history(journal);
        return PhotosCatalogStatus {
            state: if is_off {
                PhotosCatalogState::Disconnected
            } else {
                PhotosCatalogState::Available
            },
            attention_reason: None,
        };
    }
    let Ok(state) = load_holding_state(journal) else {
        return PhotosCatalogStatus {
            state: PhotosCatalogState::Attention,
            attention_reason: Some("storage".to_owned()),
        };
    };
    if let Some(reason) = state.attention_reason {
        return PhotosCatalogStatus {
            state: PhotosCatalogState::Attention,
            attention_reason: Some(reason),
        };
    }
    if state.paused {
        return PhotosCatalogStatus {
            state: PhotosCatalogState::Paused,
            attention_reason: None,
        };
    }
    if state.chosen_range.is_some() {
        return PhotosCatalogStatus {
            state: PhotosCatalogState::Connected,
            attention_reason: None,
        };
    }
    if state.scan_active || state.scan_complete {
        return PhotosCatalogStatus {
            state: PhotosCatalogState::SettingUp,
            attention_reason: None,
        };
    }
    PhotosCatalogStatus {
        state: PhotosCatalogState::Available,
        attention_reason: None,
    }
}

#[must_use]
pub fn holding_root(journal: &Path) -> PathBuf {
    journal.join(HOLDING_DIR_REL)
}

#[must_use]
pub fn sqlite_cache_path(journal: &Path) -> PathBuf {
    holding_root(journal).join("selection/selection_cache.sqlite")
}

/// Deterministic filesystem-safe directory key for a device certificate fingerprint (`cid`).
/// Uses full lowercase SHA-256 hex so colon-bearing identifiers (`sha256:...`) cannot traverse
/// paths, collide, or violate Windows filename rules.
#[must_use]
pub fn device_scan_key(cid: &str) -> String {
    format!("{:x}", Sha256::digest(cid.as_bytes()))
}

/// Committed per-device scan directory: `config/photos-library/scan/devices/<sha256(cid)>/`.
#[must_use]
pub fn device_scan_dir(journal: &Path, cid: &str) -> PathBuf {
    holding_root(journal)
        .join("scan/devices")
        .join(device_scan_key(cid))
}

fn device_staging_dir(journal: &Path, cid: &str) -> PathBuf {
    holding_root(journal)
        .join("scan/devices")
        .join(format!("{}.staging", device_scan_key(cid)))
}

fn device_old_dir(journal: &Path, cid: &str) -> PathBuf {
    holding_root(journal)
        .join("scan/devices")
        .join(format!("{}.old", device_scan_key(cid)))
}

/// A device's next committed generation while a delta writes it. Only that writer and
/// unpair remove it; every reader skips it by name, so an unfinished generation is never
/// read, promoted or merged.
fn device_next_dir(journal: &Path, cid: &str) -> PathBuf {
    holding_root(journal)
        .join("scan/devices")
        .join(format!("{}.next", device_scan_key(cid)))
}

fn ensure_holding_dirs(journal: &Path) -> Result<PathBuf, String> {
    let config_dir = journal.join("config");
    create_directory_with_mode(&config_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let root = holding_root(journal);
    create_directory_with_mode(&root, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    for sub in ["scan", "scan/devices", "selection", "wanted"] {
        create_directory_with_mode(&root.join(sub), PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    }
    Ok(root)
}

#[cfg(test)]
thread_local! {
    /// How long this thread waits for the holding lock.
    pub(crate) static HOLDING_LOCK_TIMEOUT: std::cell::Cell<Duration> =
        const { std::cell::Cell::new(Duration::from_secs(15)) };
}

#[cfg(test)]
thread_local! {
    /// Fails a delta's generation write after this many batch files, as a crash would.
    pub(crate) static FAIL_GENERATION_AFTER_BATCHES: std::cell::Cell<Option<usize>> =
        const { std::cell::Cell::new(None) };
}

pub(crate) fn lock_holding(journal: &Path) -> Result<FileLock, String> {
    // The lock must survive removal of the holding area while copies are in flight.
    let config = journal.join("config");
    create_directory_with_mode(&config, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let lock_path = config.join(LOCK_NAME);
    #[cfg(test)]
    let timeout = HOLDING_LOCK_TIMEOUT.with(std::cell::Cell::get);
    #[cfg(not(test))]
    let timeout = Duration::from_secs(15);
    let lock = hold_lock(
        &lock_path,
        LockOptions {
            timeout,
            ..LockOptions::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let pending = holding_root(journal).join(APPLE_DELTA);
    if let Some(delta) = read_json_optional::<AppleDelta>(&pending)? {
        recover_interrupted_swap_dirs(journal);
        let cid = &delta.cid;
        let next = device_next_dir(journal, cid);
        let committed = device_scan_dir(journal, cid);
        let promote = next.try_exists().map_err(|e| e.to_string())?;
        let dir = if promote { &next } else { &committed };
        let meta =
            read_json_optional::<DeviceScanMeta>(&dir.join("meta.json"))?.ok_or(SCAN_RESTART)?;
        if meta.cid != *cid
            || meta.last_scan_at.as_ref() != Some(&delta.now)
            || meta.items_checked != delta.row_count
            || load_scan_rows_from_dir(dir)?.len() != delta.row_count
        {
            return Err(SCAN_RESTART.into());
        }
        if promote {
            promote_dir_to_committed(journal, cid, &next)?;
        }
        save_devices(journal, &delta.devices)?;
        save_holding_state(journal, &delta.state)?;
        let opts = device_contract_options(
            journal,
            &delta.devices,
            &delta.state,
            cid,
            delta.os_major,
            delta.platform.as_deref(),
        )?;
        rebuild_locked_multi(
            journal,
            &SelectionConfig::v2(),
            Some(cid),
            Some(&opts),
            FreshObserved::Delta {
                cid,
                local_ids: &delta.observed,
            },
        )?;
        finish_removals(journal, cid, delta.removed, delta.now)?;
        fs::remove_file(pending).map_err(|e| e.to_string())?;
    }
    Ok(lock)
}

const APPLE_DELTA: &str = "selection-delta.json";

#[derive(Serialize, Deserialize)]
struct AppleDelta {
    state: HoldingState,
    devices: DevicesFile,
    row_count: usize,
    cid: String,
    os_major: Option<u32>,
    platform: Option<String>,
    observed: BTreeSet<String>,
    removed: Vec<(String, String, Option<String>)>,
    now: String,
}

fn lock_enabled_holding(journal: &Path) -> Result<FileLock, String> {
    let lock = lock_holding(journal)?;
    if journal.join(TURNED_OFF_MARKER_REL).is_file() {
        return Err(PHOTOS_TURNED_OFF.to_owned());
    }
    Ok(lock)
}

fn write_json_private<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        create_directory_with_mode(parent, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    }
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    atomic_replace(path, &bytes, PRIVATE_FILE).map_err(|e| e.to_string())
}

fn write_json_compact_private<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        create_directory_with_mode(parent, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    }
    let mut bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    atomic_replace(path, &bytes, PRIVATE_FILE).map_err(|e| e.to_string())
}

fn read_json_optional<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| format!("corrupt {}: {e}", path.display())),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("read {}: {err}", path.display())),
    }
}

/// Durable holding-area lifecycle state (`config/photos-library/state.json`).
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct HoldingState {
    pub schema: u32,
    pub scan_active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scan_owner: Option<ScanOwner>,
    pub scan_complete: bool,
    pub scan_paused: bool,
    pub scan_items_checked: usize,
    pub scan_items_total: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_earliest_item_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_scan_at: Option<String>,
    /// Client certificate fingerprint of the device that last passed smart-album selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_valid_scan_cid: Option<String>,
    /// Selection fidelity mode of the last scan that passed smart-album validation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_valid_scan_mode: Option<AppleSmartAlbumMode>,
    /// Client OS major version captured when the current scan catalog was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_os_major: Option<u32>,
    /// Client platform captured when the current scan catalog was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_client_platform: Option<String>,
    /// Selected lookback range (`"30d"`, `"6m"`, `"1y"`, `"all"`, `"none"`, or `"custom:..."`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_range: Option<String>,
    /// Inclusive UTC RFC 3339 lower bound for the chosen range (`None` for `"all"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_start_at: Option<String>,
    /// Optional inclusive UTC RFC 3339 upper bound for custom ranges.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_end_at: Option<String>,
    /// UTC timestamp when the owner confirmed their choice (used as forward-only floor for `"none"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_at: Option<String>,
    pub paused: bool,
    /// `"access_limited"`, `"access_off"`, `"smart_album_contract_failed"`, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention_detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Set once any scanned device has been unpaired so a replacement single
    /// scanner never claims ownership of an unproven historical bare local ID.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) had_unpaired_scanner: bool,
    /// Client certificate fingerprints removed via [`remove_unpaired_holding_device`]
    /// (cleared for `cid` if that device re-pairs and starts a fresh scan). Used to
    /// preserve already-acknowledged durable `Received` copies across unpair.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) unpaired_cids: BTreeSet<String>,
}

/// Durable per-asset wanted/arrival tracking (`config/photos-library/wanted/state.json`).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WantedAssetStatus {
    Received {
        receipt: PhotoReceipt,
        cloud_id: Option<String>,
        bytes: u64,
        #[serde(default)]
        conditional: bool,
    },
    Leased {
        cid: String,
        leased_at: String,
        expires_at: String,
    },
    Landed {
        day: String,
        stream: String,
        segment: String,
        at: String,
    },
    NoiseDropped {
        at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt: Option<PhotoReceipt>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cloud_id: Option<String>,
    },
    OthersNoFaceMatch {
        at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt: Option<PhotoReceipt>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cloud_id: Option<String>,
    },
    Gone {
        at: String,
    },
    IcloudWaiting {
        cid: String,
        at: String,
    },
}

impl WantedAssetStatus {
    pub(crate) fn cloud_id(&self) -> Option<&str> {
        match self {
            Self::Received { cloud_id, .. }
            | Self::NoiseDropped { cloud_id, .. }
            | Self::OthersNoFaceMatch { cloud_id, .. } => cloud_id.as_deref(),
            _ => None,
        }
    }
}

/// Per-device iCloud download wait window & attempt count for exponential backoff.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct DeviceIcloudWait {
    pub(crate) at: String,
    pub(crate) wait_until: String,
    pub(crate) attempts: u32,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct WantedStateFile {
    pub schema: u32,
    pub assets: BTreeMap<String, WantedAssetStatus>,
    // These indexes are committed with their rows. Pre-receipt versions of
    // the file contain neither pending transfers nor cloud-qualified negatives.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) pending_assets: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    cloud_assets: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    selection_version: Option<FileFingerprint>,
    /// Per-canonical-asset set of device `cid`s that reported `"gone"` while another
    /// device still holds the asset. Cleared for `cid` if `cid` re-scans the asset.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) not_present_on: BTreeMap<String, BTreeSet<String>>,
    /// Per-canonical-asset, per-device iCloud wait state backing bounded exponential
    /// backoff (`300s -> 900s -> 3600s -> 21600s`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) icloud_waits: BTreeMap<String, BTreeMap<String, DeviceIcloudWait>>,
}

impl WantedStateFile {
    pub(crate) fn stored_asset<'a>(&'a self, asset: &'a str, cloud: Option<&str>) -> &'a str {
        cloud
            .and_then(|id| self.cloud_assets.get(id))
            .filter(|id| self.assets.contains_key(*id))
            .map_or(asset, String::as_str)
    }
    pub(crate) fn status(&self, asset: &str, cloud: Option<&str>) -> Option<&WantedAssetStatus> {
        self.assets.get(self.stored_asset(asset, cloud))
    }

    pub(crate) fn remove(&mut self, asset: &str) {
        self.pending_assets.remove(asset);
        if let Some(old) = self.assets.remove(asset)
            && let Some(cloud) = old.cloud_id()
            && self.cloud_assets.get(cloud).is_some_and(|id| id == asset)
        {
            self.cloud_assets.remove(cloud);
        }
    }

    pub(crate) fn clear_tracking(&mut self, asset: &str) {
        self.not_present_on.remove(asset);
        self.icloud_waits.remove(asset);
    }

    pub(crate) fn clear_not_present_for_device(&mut self, asset: &str, cid: &str) -> bool {
        let mut changed = false;
        if let Some(set) = self.not_present_on.get_mut(asset) {
            changed = set.remove(cid);
            if set.is_empty() {
                self.not_present_on.remove(asset);
            }
        }
        changed
    }

    pub(crate) fn clear_gone(&mut self, asset: &str) -> bool {
        if matches!(self.assets.get(asset), Some(WantedAssetStatus::Gone { .. })) {
            self.remove(asset);
            true
        } else {
            false
        }
    }

    fn has_gone_or_not_present_for(&self, cid: &str) -> bool {
        self.not_present_on.values().any(|set| set.contains(cid))
            || self
                .assets
                .values()
                .any(|st| matches!(st, WantedAssetStatus::Gone { .. }))
    }

    pub(crate) fn set(&mut self, asset: String, status: WantedAssetStatus) {
        self.remove(&asset);
        if matches!(
            status,
            WantedAssetStatus::Received { .. }
                | WantedAssetStatus::Landed { .. }
                | WantedAssetStatus::NoiseDropped { .. }
                | WantedAssetStatus::OthersNoFaceMatch { .. }
                | WantedAssetStatus::Gone { .. }
        ) {
            self.clear_tracking(&asset);
        }
        if let Some(cloud) = status.cloud_id() {
            self.cloud_assets.insert(cloud.to_owned(), asset.clone());
        }
        if matches!(status, WantedAssetStatus::Received { .. }) {
            self.pending_assets.insert(asset.clone());
        }
        self.assets.insert(asset, status);
    }

    fn prune_device(&mut self, cid: &str) -> bool {
        let mut dirty = false;
        let release_ids: Vec<String> = self
            .assets
            .iter()
            .filter_map(|(id, st)| match st {
                WantedAssetStatus::Leased { cid: holder, .. }
                | WantedAssetStatus::IcloudWaiting { cid: holder, .. }
                    if holder == cid =>
                {
                    Some(id.clone())
                }
                _ => None,
            })
            .collect();
        for id in release_ids {
            self.remove(&id);
            dirty = true;
        }
        self.not_present_on.retain(|_, set| {
            if set.remove(cid) {
                dirty = true;
            }
            !set.is_empty()
        });
        self.icloud_waits.retain(|_, map| {
            if map.remove(cid).is_some() {
                dirty = true;
            }
            !map.is_empty()
        });
        dirty
    }

    /// Drop stale un-uploaded request states (`Leased`, `IcloudWaiting`, `Gone`,
    /// `not_present_on`, `icloud_waits`) once zero scanned devices remain, while
    /// preserving durable `Received`, `Landed`, `NoiseDropped`, and `OthersNoFaceMatch`
    /// records so queued uploads and negative verdicts are never lost.
    fn prune_stale_requests_on_empty_inventory(&mut self) -> bool {
        let mut dirty = false;
        let stale_ids: Vec<String> = self
            .assets
            .iter()
            .filter_map(|(id, st)| match st {
                WantedAssetStatus::Leased { .. }
                | WantedAssetStatus::IcloudWaiting { .. }
                | WantedAssetStatus::Gone { .. } => Some(id.clone()),
                _ => None,
            })
            .collect();
        for id in stale_ids {
            self.remove(&id);
            dirty = true;
        }
        if !self.not_present_on.is_empty() {
            self.not_present_on.clear();
            dirty = true;
        }
        if !self.icloud_waits.is_empty() {
            self.icloud_waits.clear();
            dirty = true;
        }
        dirty
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct DeviceScanMeta {
    schema: u32,
    cid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    os_major: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_platform: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mode: Option<AppleSmartAlbumMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    earliest_item_at: Option<String>,
    #[serde(default)]
    items_checked: usize,
    #[serde(default)]
    items_total: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_scan_at: Option<String>,
}

/// Persisted canonical-to-device local-ID alias record (`selection/aliases.json`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct AssetAliasEntry {
    pub(crate) canonical_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) cloud_id: Option<String>,
    #[serde(default)]
    pub(crate) device_local_ids: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(crate) struct AssetAliasesFile {
    pub(crate) schema: u32,
    #[serde(default)]
    pub(crate) assets: BTreeMap<String, AssetAliasEntry>,
}

impl AssetAliasesFile {
    fn from_merged(merged: &BTreeMap<String, MergedAssetAlias>) -> Self {
        Self {
            schema: 1,
            assets: merged
                .iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        AssetAliasEntry {
                            canonical_id: v.canonical_id.clone(),
                            cloud_id: v.cloud_id.clone(),
                            device_local_ids: v.device_local_ids.clone(),
                        },
                    )
                })
                .collect(),
        }
    }

    fn canonical_for_device_local(&self, cid: &str, local_id: &str) -> Option<&str> {
        // Fast path: uncollided single-device or primary-device asset where canonical == local_id.
        if let Some(entry) = self.assets.get(local_id)
            && entry
                .device_local_ids
                .get(cid)
                .is_some_and(|lid| lid == local_id)
        {
            return Some(entry.canonical_id.as_str());
        }
        self.assets.values().find_map(|entry| {
            entry
                .device_local_ids
                .get(cid)
                .filter(|lid| lid.as_str() == local_id)
                .map(|_| entry.canonical_id.as_str())
        })
    }

    fn canonical_by_cloud(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for entry in self.assets.values() {
            if let Some(cloud) = entry.cloud_id.as_deref().filter(|s| !s.is_empty()) {
                out.entry(cloud.to_owned())
                    .or_insert_with(|| entry.canonical_id.clone());
            }
        }
        out
    }

    fn canonical_by_device_local(&self) -> BTreeMap<(String, String), String> {
        let mut out = BTreeMap::new();
        for entry in self.assets.values() {
            for (cid, local_id) in &entry.device_local_ids {
                out.insert((cid.clone(), local_id.clone()), entry.canonical_id.clone());
            }
        }
        out
    }

    fn all_device_locals_present(&self, cid: &str, local_ids: &BTreeSet<String>) -> bool {
        let mut unresolved: HashSet<&str> = HashSet::new();
        for id in local_ids {
            let fast_hit = self
                .assets
                .get(id.as_str())
                .is_some_and(|entry| entry.device_local_ids.get(cid).is_some_and(|lid| lid == id));
            if !fast_hit {
                unresolved.insert(id.as_str());
            }
        }
        if unresolved.is_empty() {
            return true;
        }
        for entry in self.assets.values() {
            if let Some(lid) = entry.device_local_ids.get(cid) {
                unresolved.remove(lid.as_str());
                if unresolved.is_empty() {
                    return true;
                }
            }
        }
        false
    }
}

/// Which assets a device just freshly confirmed visible in this operation.
/// Untouched rows merely carried over in a device's committed inventory are not
/// freshly observed, so a device-reported `Gone` or `not_present_on` stays set
/// across unrelated deltas until the asset itself is re-observed or full-scanned.
enum FreshObserved<'a> {
    None,
    FullScan(&'a str),
    Delta {
        cid: &'a str,
        local_ids: &'a BTreeSet<String>,
    },
}

fn clear_gone_for_observed_assets(
    wanted: &mut WantedStateFile,
    aliases: &AssetAliasesFile,
    observed: FreshObserved<'_>,
) -> bool {
    let (cid, fresh_local_ids) = match observed {
        FreshObserved::None => return false,
        FreshObserved::FullScan(cid) => (cid, None),
        FreshObserved::Delta { cid, local_ids } => {
            if local_ids.is_empty() {
                return false;
            }
            (cid, Some(local_ids))
        }
    };
    if !wanted.has_gone_or_not_present_for(cid) {
        return false;
    }
    let mut dirty = false;
    for (canonical_id, entry) in &aliases.assets {
        let Some(local_id) = entry.device_local_ids.get(cid) else {
            continue;
        };
        if fresh_local_ids.is_some_and(|ids| !ids.contains(local_id.as_str())) {
            continue;
        }
        if wanted.clear_not_present_for_device(canonical_id, cid) {
            dirty = true;
        }
        if wanted.clear_gone(canonical_id) {
            dirty = true;
        }
        if local_id != canonical_id
            && !canonical_id.starts_with("dev:")
            && !aliases.assets.contains_key(local_id.as_str())
        {
            if wanted.clear_not_present_for_device(local_id, cid) {
                dirty = true;
            }
            if wanted.clear_gone(local_id) {
                dirty = true;
            }
        }
    }
    dirty
}

fn load_aliases(journal: &Path) -> Result<Option<AssetAliasesFile>, String> {
    read_json_optional(&holding_root(journal).join("selection/aliases.json"))
}

fn save_aliases(journal: &Path, aliases: &AssetAliasesFile) -> Result<(), String> {
    let res = write_json_compact_private(
        &holding_root(journal).join("selection/aliases.json"),
        aliases,
    );
    invalidate_photos_dashboard_cache(journal);
    res
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct DevicesFile {
    schema: u32,
    devices: BTreeMap<String, DeviceState>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ScanBatchFile {
    batch_index: u32,
    rows: Vec<ScanAssetRow>,
}

fn filter_non_hidden(rows: Vec<ScanAssetRow>) -> Vec<ScanAssetRow> {
    rows.into_iter().filter(|r| !is_hidden_asset(r)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) struct FileFingerprint {
    pub(crate) len: u64,
    mtime_ns: i128,
    ino: u64,
}

pub(crate) fn file_fingerprint(path: &Path) -> io::Result<Option<FileFingerprint>> {
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let mtime_ns = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos() as i128);
    #[cfg(unix)]
    let ino = {
        use std::os::unix::fs::MetadataExt;
        meta.ino()
    };
    #[cfg(not(unix))]
    let ino = 0u64;
    Ok(Some(FileFingerprint {
        len: meta.len(),
        mtime_ns,
        ino,
    }))
}

#[derive(Clone, Debug)]
struct CompactDecision {
    id: String,
    cloud_id: Option<String>,
    captured_at: Option<String>,
    captured_ts: f64,
    local_date: Option<String>,
    decision: DecisionKind,
    reason: String,
}

struct CachedDecisions {
    fingerprint: Option<FileFingerprint>,
    generation: u64,
    all: Vec<CompactDecision>,
    /// Indices into `all` of `Keep` and `StageOthersFaceCheck`, sorted newest-first
    /// (`captured_ts DESC`, `id ASC`) so `lease_wanted` never rescans or re-sorts.
    wanted_order: Vec<usize>,
}

impl CachedDecisions {
    fn from_compact(
        fingerprint: Option<FileFingerprint>,
        generation: u64,
        all: Vec<CompactDecision>,
    ) -> Self {
        let mut wanted_order = Vec::new();
        for (idx, d) in all.iter().enumerate() {
            match d.decision {
                DecisionKind::Keep | DecisionKind::StageOthersFaceCheck => {
                    wanted_order.push(idx);
                }
                DecisionKind::LeftOut => {}
            }
        }
        wanted_order.sort_by(|&a, &b| {
            let da = &all[a];
            let db = &all[b];
            db.captured_ts
                .total_cmp(&da.captured_ts)
                .then_with(|| da.id.cmp(&db.id))
        });
        Self {
            fingerprint,
            generation,
            all,
            wanted_order,
        }
    }

    fn from_decisions(
        fingerprint: Option<FileFingerprint>,
        generation: u64,
        decisions: &[AssetDecision],
    ) -> Self {
        let all = decisions
            .iter()
            .map(|d| CompactDecision {
                id: d.id.clone(),
                cloud_id: d.cloud_id.clone(),
                captured_at: d.captured_at.clone(),
                captured_ts: d.captured_ts,
                local_date: d.local_date.clone(),
                decision: d.decision,
                reason: d.reason.clone(),
            })
            .collect();
        Self::from_compact(fingerprint, generation, all)
    }

    fn empty(generation: u64) -> Self {
        Self {
            fingerprint: None,
            generation,
            all: Vec::new(),
            wanted_order: Vec::new(),
        }
    }
}

fn decisions_cache_key(journal: &Path) -> PathBuf {
    let p = holding_root(journal).join("selection/decisions.json");
    fs::canonicalize(&p).unwrap_or(p)
}

fn invalidate_decisions_cache(journal: &Path) {
    SELECTION_CACHE_GEN.fetch_add(1, Ordering::AcqRel);
    invalidate_photos_dashboard_cache(journal);
    let raw = holding_root(journal).join("selection/decisions.json");
    let canon = fs::canonicalize(&raw).ok();
    if let Ok(mut cache) = DECISIONS_CACHE.lock() {
        cache.retain(|(k, _)| k != &raw && canon.as_ref().is_none_or(|c| k != c));
    }
}

fn store_decisions_cache(key: PathBuf, entry: Arc<CachedDecisions>) {
    if let Ok(mut cache) = DECISIONS_CACHE.lock() {
        if cache
            .iter()
            .any(|(k, existing)| k == &key && existing.generation > entry.generation)
        {
            return;
        }
        cache.retain(|(k, _)| k != &key);
        if cache.len() >= DECISIONS_CACHE_CAP {
            cache.remove(0);
        }
        cache.push((key, entry));
    }
}

fn parse_decision_kind(raw: &str) -> DecisionKind {
    match raw {
        "keep" => DecisionKind::Keep,
        "stage_others_face_check" => DecisionKind::StageOthersFaceCheck,
        _ => DecisionKind::LeftOut,
    }
}

fn open_verified_sqlite_cache(db_path: &Path, expected: FileFingerprint) -> Option<Connection> {
    let conn = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()?;
    let read_meta = |key: &str| -> Option<String> {
        conn.query_row(
            "SELECT value FROM cache_meta WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .ok()
        .flatten()
    };
    if read_meta("schema_version").as_deref() != Some(SQLITE_CACHE_SCHEMA_VERSION) {
        return None;
    }
    if read_meta("decisions_len")?.parse::<u64>().ok()? != expected.len {
        return None;
    }
    if read_meta("decisions_mtime_ns")?.parse::<i128>().ok()? != expected.mtime_ns {
        return None;
    }
    if read_meta("decisions_ino")?.parse::<u64>().ok()? != expected.ino {
        return None;
    }
    Some(conn)
}

fn load_compact_decisions_from_sqlite(
    journal: &Path,
    expected: FileFingerprint,
) -> Option<Vec<CompactDecision>> {
    let conn = open_verified_sqlite_cache(&sqlite_cache_path(journal), expected)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, cloud_id, captured_at_utc, captured_ts, local_date, decision, reason FROM assets",
        )
        .ok()?;
    let rows = stmt
        .query_map([], |row| {
            let dec_str: String = row.get(5)?;
            Ok(CompactDecision {
                id: row.get(0)?,
                cloud_id: row.get(1)?,
                captured_at: row.get(2)?,
                captured_ts: row.get(3)?,
                local_date: row.get(4)?,
                decision: parse_decision_kind(&dec_str),
                reason: row.get(6)?,
            })
        })
        .ok()?;
    let mut out = Vec::new();
    for item in rows {
        out.push(item.ok()?);
    }
    Some(out)
}

fn load_cached_decisions(journal: &Path) -> Result<Arc<CachedDecisions>, String> {
    let dec_path = holding_root(journal).join("selection/decisions.json");
    let fp =
        file_fingerprint(&dec_path).map_err(|e| format!("stat {}: {e}", dec_path.display()))?;
    let generation = SELECTION_CACHE_GEN.load(Ordering::Acquire);
    let Some(fp) = fp else {
        invalidate_decisions_cache(journal);
        return Ok(Arc::new(CachedDecisions::empty(generation)));
    };
    let key = decisions_cache_key(journal);
    if let Ok(cache) = DECISIONS_CACHE.lock()
        && let Some((_, existing)) = cache.iter().find(|(k, _)| k == &key)
        && existing.fingerprint == Some(fp)
        && existing.generation == generation
    {
        return Ok(Arc::clone(existing));
    }

    let built = if let Some(compact) = load_compact_decisions_from_sqlite(journal, fp) {
        Arc::new(CachedDecisions::from_compact(Some(fp), generation, compact))
    } else {
        let decisions = load_decisions(journal)?;
        Arc::new(CachedDecisions::from_decisions(
            Some(fp),
            generation,
            &decisions,
        ))
    };
    store_decisions_cache(key, Arc::clone(&built));
    Ok(built)
}

pub(crate) use solstone_core_import_sources::image::pending::CopyAssetLookup;

fn copy_lookup_from_rows(
    decision: Option<&AssetDecision>,
    scan_row: Option<&ScanAssetRow>,
) -> Option<CopyAssetLookup> {
    if decision.is_none() && scan_row.is_none() {
        return None;
    }
    let ext = scan_row.and_then(|r| r.extended.as_ref());
    let loc = scan_row.and_then(|r| r.location.as_ref());
    Some(CopyAssetLookup {
        decision: decision.map(|d| d.decision),
        cloud_id: decision
            .and_then(|d| d.cloud_id.clone())
            .or_else(|| scan_row.and_then(|r| r.cloud_id.clone())),
        timezone: decision.and_then(|d| d.timezone.clone()),
        local_iso: decision.and_then(|d| d.local_iso.clone()),
        captured_at: decision
            .and_then(|d| d.captured_at.clone())
            .or_else(|| scan_row.and_then(|r| r.captured_at.clone())),
        caption: ext.and_then(|e| e.caption.clone()),
        original_filename: ext.and_then(|e| e.original_filename.clone()),
        camera: ext.and_then(|e| e.camera.clone()),
        latitude: loc.map(|l| l.latitude),
        longitude: loc.map(|l| l.longitude),
        horizontal_accuracy_m: loc.and_then(|l| l.horizontal_accuracy_m),
    })
}

fn query_copy_lookup_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<(String, CopyAssetLookup)> {
    let canonical_id: String = row.get(0)?;
    let dec_str: String = row.get(1)?;
    Ok((
        canonical_id,
        CopyAssetLookup {
            decision: Some(parse_decision_kind(&dec_str)),
            cloud_id: row.get(2)?,
            timezone: row.get(3)?,
            local_iso: row.get(4)?,
            captured_at: row.get(5)?,
            caption: row.get(6)?,
            original_filename: row.get(7)?,
            camera: row.get(8)?,
            latitude: row.get(9)?,
            longitude: row.get(10)?,
            horizontal_accuracy_m: row.get(11)?,
        },
    ))
}

/// Opaque wire handle emitted on `GET /app/devices/photos-library/wanted` when an
/// unscanned non-owner peer leases a cloud-backed asset for cross-device failover.
/// Prevents already-released Apple clients (whose `resolveWantedAsset` queries
/// `localIdentifier` before `cloudID`) from ever colliding on a foreign device's
/// local identifier.
pub(crate) fn cloud_peer_wire_id(cloud_id: &str) -> String {
    format!("cloud:{}", crate::received::id_hash("cloud", cloud_id))
}

fn synthetic_owner_allows_direct(
    journal: &Path,
    owners: &[&str],
    opaque_cloud: Option<&str>,
    stored_cloud: Option<&str>,
) -> bool {
    if let (Some(req), Some(stored)) = (
        opaque_cloud,
        stored_cloud.map(str::trim).filter(|s| !s.is_empty()),
    ) && req != stored
    {
        return false;
    }
    match read_authorized_client_cids(journal) {
        None => false,
        Some(auth_set) => !owners.iter().any(|o| auth_set.contains(*o)),
    }
}

/// Whether `cid` is a local owner of `canonical_id` (via its own committed alias, the
/// legacy unattributed flat owner, or `last_valid_scan_cid` on an un-rebuilt flat store).
/// Returns `false` when `cid` only matches as an unscanned peer over a shared `cloud_id`.
pub(crate) fn caller_owns_canonical_local(journal: &Path, cid: &str, canonical_id: &str) -> bool {
    if let Ok(Some(aliases)) = load_aliases(journal)
        && let Some(entry) = aliases.assets.get(canonical_id)
        && !entry.device_local_ids.is_empty()
    {
        if entry.device_local_ids.contains_key(cid)
            || entry.device_local_ids.contains_key(LEGACY_FLAT_OWNER_CID)
        {
            return true;
        }
        let owners: Vec<&str> = entry.device_local_ids.keys().map(String::as_str).collect();
        return synthetic_owner_allows_direct(journal, &owners, None, None);
    }
    if let Ok(state) = load_holding_state(journal)
        && let Some(legacy_owner) = state.last_valid_scan_cid.as_deref()
        && legacy_owner != cid
    {
        return synthetic_owner_allows_direct(journal, &[legacy_owner], None, None);
    }
    true
}

/// The name of the owner's zone.
pub(crate) fn owner_zone_name(journal: &Path) -> String {
    solstone_core_journal_config::owner_zone(journal)
        .iana_name()
        .unwrap_or("UTC")
        .to_owned()
}

/// A photo with nothing to place its time is on the owner's day. No place names
/// its zone UTC, so a choice that says so was saved while the journal used UTC
/// for such a photo, or its owner had set no zone: work its time out again.
pub(crate) fn unplaced_on_owners_day(
    journal: &Path,
    timezone: &mut Option<String>,
    local_iso: &mut Option<String>,
    captured_at: Option<&str>,
) {
    if !matches!(timezone.as_deref(), Some("UTC" | "Etc/UTC")) {
        return;
    }
    let zone = owner_zone_name(journal);
    if let Some(local) = captured_at.and_then(|at| crate::geo::to_local_time(at, &zone)) {
        *local_iso = Some(local.local_iso);
    }
    *timezone = Some(zone);
}

/// Look up one asset's canonical ID, decision, and scan metadata by `(cid, local_id)` alias,
/// direct canonical `id` (for the owning device only), or exact opaque `cloud_id` (required for
/// any non-owner peer). Caller holds [`lock_holding`].
pub(crate) fn lookup_asset_for_copy_with_alias(
    journal: &Path,
    cid: Option<&str>,
    asset_id: &str,
    cloud_id: Option<&str>,
) -> Result<Option<(String, CopyAssetLookup)>, String> {
    let mut found = saved_asset_for_copy(journal, cid, asset_id, cloud_id)?;
    if let Some((_, asset)) = &mut found {
        unplaced_on_owners_day(
            journal,
            &mut asset.timezone,
            &mut asset.local_iso,
            asset.captured_at.as_deref(),
        );
    }
    Ok(found)
}

fn saved_asset_for_copy(
    journal: &Path,
    cid: Option<&str>,
    asset_id: &str,
    cloud_id: Option<&str>,
) -> Result<Option<(String, CopyAssetLookup)>, String> {
    let opaque_cloud = cloud_id.map(str::trim).filter(|s| !s.is_empty());
    let is_cloud_peer_handle = asset_id.starts_with("cloud:");
    if is_cloud_peer_handle {
        let Some(cl) = opaque_cloud else {
            return Ok(None);
        };
        if cloud_peer_wire_id(cl) != asset_id {
            return Ok(None);
        }
    }
    let legacy_owner_cid = load_holding_state(journal)
        .ok()
        .and_then(|s| s.last_valid_scan_cid);
    let dec_path = holding_root(journal).join("selection/decisions.json");
    let fp =
        file_fingerprint(&dec_path).map_err(|e| format!("stat {}: {e}", dec_path.display()))?;
    if let Some(fp) = fp {
        if let Some(conn) = open_verified_sqlite_cache(&sqlite_cache_path(journal), fp) {
            if !is_cloud_peer_handle && let Some(device_cid) = cid {
                let by_alias = conn
                    .query_row(
                        "SELECT a.id, a.decision, a.cloud_id, a.timezone, a.local_iso, \
                         a.captured_at_utc, a.caption, a.original_filename, a.camera, \
                         a.latitude, a.longitude, a.horizontal_accuracy_m \
                         FROM asset_aliases al \
                         JOIN assets a ON a.id = al.canonical_id \
                         WHERE al.cid = ?1 AND al.local_id = ?2",
                        params![device_cid, asset_id],
                        query_copy_lookup_row,
                    )
                    .optional();
                if let Ok(Some(hit)) = by_alias {
                    return Ok(Some(hit));
                }
            }
            let allow_direct_id = if is_cloud_peer_handle {
                false
            } else {
                match cid {
                    None => true,
                    Some(device_cid) => {
                        let caller_is_scanned = device_scan_dir(journal, device_cid)
                            .join("meta.json")
                            .is_file()
                            || conn
                                .query_row(
                                    "SELECT 1 FROM asset_aliases WHERE cid = ?1 LIMIT 1",
                                    params![device_cid],
                                    |_| Ok(()),
                                )
                                .optional()
                                .ok()
                                .flatten()
                                .is_some();
                        let owners: Vec<String> = conn
                            .prepare("SELECT cid FROM asset_aliases WHERE canonical_id = ?1")
                            .ok()
                            .and_then(|mut s| {
                                s.query_map(params![asset_id], |r| r.get::<_, String>(0))
                                    .ok()
                                    .map(|rows| rows.filter_map(Result::ok).collect())
                            })
                            .unwrap_or_default();
                        let stored_cloud = conn
                            .query_row(
                                "SELECT cloud_id FROM assets WHERE id = ?1",
                                params![asset_id],
                                |r| r.get::<_, Option<String>>(0),
                            )
                            .optional()
                            .ok()
                            .flatten()
                            .flatten();
                        if !owners.is_empty() {
                            if owners
                                .iter()
                                .any(|o| o == device_cid || o == LEGACY_FLAT_OWNER_CID)
                            {
                                true
                            } else if caller_is_scanned {
                                false
                            } else {
                                // Unscanned non-owner peer: NEVER attach by foreign bare local ID
                                // without an exact `opaque_cloud` match (resolved via `by_cloud`
                                // below). Only synthetic fixtures whose scan owner is absent from
                                // `authorized_clients.json` may omit `cloud_id`.
                                let refs: Vec<&str> = owners.iter().map(String::as_str).collect();
                                synthetic_owner_allows_direct(
                                    journal,
                                    &refs,
                                    opaque_cloud,
                                    stored_cloud.as_deref(),
                                )
                            }
                        } else if let Some(ref legacy_owner) = legacy_owner_cid
                            && legacy_owner != device_cid
                        {
                            if caller_is_scanned {
                                false
                            } else {
                                synthetic_owner_allows_direct(
                                    journal,
                                    &[legacy_owner.as_str()],
                                    opaque_cloud,
                                    stored_cloud.as_deref(),
                                )
                            }
                        } else {
                            true
                        }
                    }
                }
            };
            let by_id = if allow_direct_id {
                conn.query_row(
                    "SELECT id, decision, cloud_id, timezone, local_iso, captured_at_utc, \
                     caption, original_filename, camera, latitude, longitude, horizontal_accuracy_m \
                     FROM assets WHERE id = ?1",
                    params![asset_id],
                    query_copy_lookup_row,
                )
                .optional()
            } else {
                Ok(None)
            };
            if let Ok(Some(hit)) = by_id {
                return Ok(Some(hit));
            }
            if let Some(cloud) = opaque_cloud {
                let by_cloud = conn
                    .query_row(
                        "SELECT id, decision, cloud_id, timezone, local_iso, captured_at_utc, \
                         caption, original_filename, camera, latitude, longitude, horizontal_accuracy_m \
                         FROM assets WHERE cloud_id = ?1 ORDER BY id ASC LIMIT 1",
                        params![cloud],
                        query_copy_lookup_row,
                    )
                    .optional();
                if let Ok(Some(hit)) = by_cloud {
                    return Ok(Some(hit));
                }
            }
            if by_id.is_ok() {
                return Ok(None);
            }
        }
        // SQLite cache missing, stale, or pre-v3: load plain JSON once and rebuild.
        let decisions = load_decisions(journal)?;
        let aliases = load_aliases(journal)?;
        let scan_rows = load_canonical_scan_rows(journal, aliases.as_ref())?;
        if let Err(err) = rebuild_sqlite_index_with_aliases(
            &sqlite_cache_path(journal),
            &scan_rows,
            &decisions,
            aliases.as_ref(),
        ) {
            log::warn!("photos selection sqlite cache refresh skipped: {err}");
        }
        let allow_direct_id = if is_cloud_peer_handle {
            false
        } else {
            match cid {
                None => true,
                Some(device_cid) => {
                    let caller_is_scanned = device_scan_dir(journal, device_cid)
                        .join("meta.json")
                        .is_file()
                        || aliases.as_ref().is_some_and(|af| {
                            af.assets
                                .values()
                                .any(|e| e.device_local_ids.contains_key(device_cid))
                        });
                    let stored_cloud = decisions
                        .iter()
                        .find(|d| d.id == asset_id)
                        .and_then(|d| d.cloud_id.as_deref());
                    if let Some(entry) = aliases.as_ref().and_then(|af| af.assets.get(asset_id))
                        && !entry.device_local_ids.is_empty()
                    {
                        if entry.device_local_ids.contains_key(device_cid)
                            || entry.device_local_ids.contains_key(LEGACY_FLAT_OWNER_CID)
                        {
                            true
                        } else if caller_is_scanned {
                            false
                        } else {
                            let refs: Vec<&str> =
                                entry.device_local_ids.keys().map(String::as_str).collect();
                            synthetic_owner_allows_direct(
                                journal,
                                &refs,
                                opaque_cloud,
                                stored_cloud,
                            )
                        }
                    } else if let Some(ref legacy_owner) = legacy_owner_cid
                        && legacy_owner != device_cid
                    {
                        if caller_is_scanned {
                            false
                        } else {
                            synthetic_owner_allows_direct(
                                journal,
                                &[legacy_owner.as_str()],
                                opaque_cloud,
                                stored_cloud,
                            )
                        }
                    } else {
                        true
                    }
                }
            }
        };
        let resolved_id: Option<&str> = (!is_cloud_peer_handle)
            .then(|| {
                cid.and_then(|c| {
                    aliases
                        .as_ref()
                        .and_then(|a| a.canonical_for_device_local(c, asset_id))
                })
            })
            .flatten()
            .or_else(|| {
                allow_direct_id
                    .then(|| {
                        decisions
                            .iter()
                            .find(|d| d.id == asset_id)
                            .map(|d| d.id.as_str())
                    })
                    .flatten()
            })
            .or_else(|| {
                opaque_cloud.and_then(|cl| {
                    decisions
                        .iter()
                        .filter(|d| d.cloud_id.as_deref() == Some(cl))
                        .map(|d| d.id.as_str())
                        .min()
                })
            });
        let Some(target_id) = resolved_id else {
            return Ok(None);
        };
        let decision = decisions.iter().find(|d| d.id == target_id);
        let scan_row = scan_rows.iter().find(|r| r.id == target_id);
        return Ok(
            copy_lookup_from_rows(decision, scan_row).map(|lookup| (target_id.to_owned(), lookup))
        );
    }

    // No `decisions.json` yet: check plain scan batches directly if present.
    let scan_rows = load_scan_rows(journal)?;
    let allow_raw_direct = !is_cloud_peer_handle
        && match (cid, legacy_owner_cid.as_deref()) {
            (Some(device_cid), Some(legacy_owner)) if legacy_owner != device_cid => {
                let stored_cloud = scan_rows
                    .iter()
                    .find(|r| r.id == asset_id)
                    .and_then(|r| r.cloud_id.as_deref());
                synthetic_owner_allows_direct(journal, &[legacy_owner], opaque_cloud, stored_cloud)
            }
            _ => true,
        };
    let scan_row = allow_raw_direct
        .then(|| scan_rows.iter().find(|r| r.id == asset_id))
        .flatten()
        .or_else(|| {
            opaque_cloud.and_then(|cl| scan_rows.iter().find(|r| r.cloud_id.as_deref() == Some(cl)))
        });
    Ok(scan_row.and_then(|r| copy_lookup_from_rows(None, Some(r)).map(|l| (r.id.clone(), l))))
}

/// Look up one asset's decision and scan metadata for Keep & Read ingest.
/// Caller holds [`lock_holding`].
#[allow(dead_code)]
pub(crate) fn lookup_asset_for_copy(
    journal: &Path,
    asset_id: &str,
) -> Result<Option<CopyAssetLookup>, String> {
    Ok(lookup_asset_for_copy_with_alias(journal, None, asset_id, None)?.map(|(_, l)| l))
}

pub(crate) fn scan_blocks_device(state: &HoldingState, cid: Option<&str>) -> bool {
    if !state.scan_complete {
        return true;
    }
    if !state.scan_active {
        return false;
    }
    // A second device staging into its own `scan/devices/<key>.staging/` never blocks
    // a peer's already-committed selection; a missing owner (legacy/manual flag) or the
    // scanning device itself still blocks.
    match (state.scan_owner.as_ref(), cid) {
        (Some(owner), Some(c)) => owner.cid == c,
        _ => true,
    }
}

fn any_device_has_attention(devices: &DevicesFile) -> bool {
    devices
        .devices
        .values()
        .any(|d| d.attention_reason.is_some())
}

/// Whether `state.attention_reason` blocks `cid` from leasing, reporting non-copy status,
/// or delivering photo copies. A healthy scanned peer (`dev.attention_reason.is_none()`) is
/// NOT halted merely because a sibling device has `access_off`, `access_limited`, or a
/// smart-album contract error.
fn device_attention_blocks(state: &HoldingState, devices: &DevicesFile, cid: Option<&str>) -> bool {
    if state.attention_reason.is_none() {
        return cid
            .and_then(|c| devices.devices.get(c))
            .is_some_and(|d| d.attention_reason.is_some());
    }
    let Some(c) = cid else {
        return true;
    };
    // Preserve global legacy/manual `state.json` attention overrides when no per-device
    // attention reason has been recorded on any device.
    if !any_device_has_attention(devices) {
        return true;
    }
    match devices.devices.get(c) {
        Some(dev) => {
            if dev.attention_reason.is_some() || attention_for_access(&dev.access_state).is_some() {
                return true;
            }
            // Healthy device with its own completed scan keeps working while a sibling needs attention.
            dev.last_scan_at.is_none()
        }
        None => true,
    }
}

/// Used by `raw::reconcile_revision`: cancel a pending `Received` revision on access loss
/// only when either a global legacy access override is active OR the submitting device lost
/// access AND no other healthy authorized device still holds the canonical asset.
pub(crate) fn device_access_attention_blocks(
    journal: &Path,
    state: &HoldingState,
    submitter_cid: &str,
    canonical_id: &str,
) -> bool {
    let is_access = |reason: Option<&str>| matches!(reason, Some("access_limited" | "access_off"));
    let Ok(devices) = load_devices(journal) else {
        return is_access(state.attention_reason.as_deref());
    };
    if !any_device_has_attention(&devices) {
        return is_access(state.attention_reason.as_deref());
    }
    let submitter_blocked = devices
        .devices
        .get(submitter_cid)
        .is_some_and(|d| is_access(d.attention_reason.as_deref()));
    if !submitter_blocked {
        return false;
    }
    // If another healthy authorized device holds the same canonical asset, keep the copy.
    let authorized = read_authorized_client_cids(journal);
    if let Ok(Some(aliases)) = load_aliases(journal)
        && let Some(entry) = aliases.assets.get(canonical_id)
        && entry.device_local_ids.keys().any(|other_cid| {
            other_cid != submitter_cid
                && is_client_authorized(authorized.as_ref(), other_cid)
                && devices.devices.get(other_cid).is_some_and(|d| {
                    d.attention_reason.is_none() && attention_for_access(&d.access_state).is_none()
                })
        })
    {
        return false;
    }
    true
}

/// A copy already in the journal can be processed through another
/// authorized scanner of the same cloud asset. Keep its original sender.
pub(crate) fn authorized_cloud_peer(
    journal: &Path,
    state: &HoldingState,
    cid: &str,
    asset: &str,
    cloud: Option<&str>,
) -> Option<String> {
    let cloud = cloud.filter(|s| !s.trim().is_empty())?;
    let devices = load_devices(journal).ok()?;
    if !is_unpaired_receipt_submitter(journal, state, cid)
        && !matches!(
            devices.devices.get(cid)?.attention_reason.as_deref(),
            Some("access_off" | "access_limited")
        )
    {
        return None;
    }
    let authorized = read_authorized_client_cids(journal)?;
    let aliases = load_aliases(journal).ok()??;
    let entry = aliases.assets.get(asset)?;
    if entry.cloud_id.as_deref() != Some(cloud) {
        return None;
    }
    entry
        .device_local_ids
        .keys()
        .find(|peer| {
            peer.as_str() != cid
                && is_client_authorized(Some(&authorized), peer)
                && !scan_blocks_device(state, Some(peer))
                && !device_attention_blocks(state, &devices, Some(peer))
                && devices
                    .devices
                    .get(*peer)
                    .is_some_and(|d| d.last_scan_at.is_some() && d.access_state == "authorized")
        })
        .cloned()
}

fn attention_priority(reason: &str) -> u8 {
    match reason {
        "smart_album_contract_failed" => 3,
        "access_off" => 2,
        "access_limited" => 1,
        _ => 1,
    }
}

/// Derive top-level `state.attention_reason` / `attention_detail` deterministically from
/// active authorized devices' per-device attention fields while preserving pre-27 peer
/// isolation (an unscanned peer or a superseded lower-fidelity iOS/iPadOS peer never trips
/// top-level attention while a healthy scanner is active).
fn recompute_top_attention(journal: &Path, state: &mut HoldingState, devices: &DevicesFile) {
    let authorized = read_authorized_client_cids(journal);
    let any_scanned_authorized = devices
        .devices
        .iter()
        .any(|(c, d)| is_client_authorized(authorized.as_ref(), c) && d.last_scan_at.is_some());
    let highest_mode = devices
        .devices
        .iter()
        .filter(|(c, d)| is_client_authorized(authorized.as_ref(), c) && d.last_scan_at.is_some())
        .filter_map(|(_, d)| d.max_smart_album_mode)
        .max()
        .or(state.last_valid_scan_mode);

    let mut chosen: Option<(u8, &str, String, Option<String>)> = None;
    for (c, dev) in &devices.devices {
        if !is_client_authorized(authorized.as_ref(), c) {
            continue;
        }
        let Some(reason) = dev.attention_reason.as_deref() else {
            continue;
        };
        let other_scanned = any_scanned_authorized && dev.last_scan_at.is_none();
        if other_scanned {
            continue;
        }
        let superseded_non_mac = !is_mac_client(None, None, Some(dev))
            && dev.last_scan_at.is_some()
            && highest_mode.is_some_and(|hm| dev.max_smart_album_mode.is_some_and(|dm| hm > dm));
        if superseded_non_mac {
            continue;
        }
        let prio = attention_priority(reason);
        let replace = match chosen {
            None => true,
            Some((best_prio, best_cid, _, _)) => {
                prio > best_prio || (prio == best_prio && c.as_str() < best_cid)
            }
        };
        if replace {
            chosen = Some((
                prio,
                c.as_str(),
                reason.to_owned(),
                dev.attention_detail.clone(),
            ));
        }
    }
    match chosen {
        Some((_, _, reason, detail)) => {
            state.attention_reason = Some(reason);
            state.attention_detail = detail;
        }
        None => {
            state.attention_reason = None;
            state.attention_detail = None;
        }
    }
}

/// Whether a receipt may take in this asset now, after a prior receipt was
/// ruled out. Caller holds [`lock_holding`]. The first matching step decides.
#[allow(dead_code)]
pub(crate) fn receipt_allowed(
    journal: &Path,
    lookup: Option<&CopyAssetLookup>,
) -> Result<(), crate::raw::PhotoCopyError> {
    receipt_allowed_for_device(journal, None, lookup)
}

/// Device-aware variant of [`receipt_allowed`]: keeps a healthy scanned peer delivering
/// copies when only a sibling device is staging a scan or reporting access attention.
pub(crate) fn receipt_allowed_for_device(
    journal: &Path,
    cid: Option<&str>,
    lookup: Option<&CopyAssetLookup>,
) -> Result<(), crate::raw::PhotoCopyError> {
    use crate::raw::PhotoCopyError::{NotWanted, SelectionPending};
    if journal.join(TURNED_OFF_MARKER_REL).is_file() {
        return Err(NotWanted("photos library source is turned off".into()));
    }
    // A reversible flag or a configuration that cannot be read right now.
    if !photos_library_enabled(journal) {
        return Err(SelectionPending(
            "photos library source is not enabled".into(),
        ));
    }
    if !holding_root(journal).is_dir() {
        return Err(SelectionPending(
            "photos library source is not set up yet".into(),
        ));
    }
    let state = load_holding_state(journal)?;
    if scan_blocks_device(&state, cid) {
        return Err(SelectionPending("a full photo scan is not complete".into()));
    }
    if state.chosen_range.is_none() {
        return Err(SelectionPending("no photo range is chosen yet".into()));
    }
    let devices = load_devices(journal)?;
    if device_attention_blocks(&state, &devices, cid) {
        return Err(SelectionPending(
            "the photos library source needs attention".into(),
        ));
    }
    let Some(lookup) = lookup else {
        return Err(NotWanted("photo is not in the scanned library".into()));
    };
    let conditional = match lookup.decision {
        None => {
            return Err(SelectionPending(
                "photo has no selection decision yet".into(),
            ));
        }
        Some(DecisionKind::LeftOut) => return Err(NotWanted("photo is not selected".into())),
        Some(DecisionKind::Keep) => false,
        Some(DecisionKind::StageOthersFaceCheck) => true,
    };
    if !decision_in_window_ts(
        parse_utc_ts(lookup.captured_at.as_deref()),
        state
            .range_start_at
            .as_deref()
            .map(|at| parse_utc_ts(Some(at))),
        state
            .range_end_at
            .as_deref()
            .map(|at| parse_utc_ts(Some(at))),
    ) {
        return Err(NotWanted("photo is outside the chosen range".into()));
    }
    if conditional && !faceprints::photo_faces_active(journal)? {
        return Err(NotWanted("photo face matching is off".into()));
    }
    Ok(())
}

#[allow(dead_code)]
pub(crate) fn copy_allowed(journal: &Path, state: &HoldingState, lookup: &CopyAssetLookup) -> bool {
    copy_allowed_for_device(journal, state, None, lookup)
}

pub(crate) fn device_attention_blocks_for_journal(
    journal: &Path,
    state: &HoldingState,
    cid: Option<&str>,
) -> bool {
    match load_devices(journal) {
        Ok(devices) => device_attention_blocks(state, &devices, cid),
        Err(_) => state.attention_reason.is_some(),
    }
}

/// Whether `cid` was unpaired and no longer holds a paired record or scan directory,
/// so an already-acknowledged durable `Received` raw upload from `cid` should finish
/// ordinary Sense rather than be deleted when another device's unrelated library scans.
pub(crate) fn is_unpaired_receipt_submitter(
    journal: &Path,
    state: &HoldingState,
    cid: &str,
) -> bool {
    let devices = load_devices(journal).unwrap_or_default();
    if devices.devices.contains_key(cid) {
        return false;
    }
    if device_scan_dir(journal, cid).join("meta.json").is_file() {
        return false;
    }
    if state.scan_active && state.scan_owner.as_ref().is_some_and(|o| o.cid == cid) {
        return false;
    }
    if state.unpaired_cids.contains(cid) {
        return true;
    }
    read_authorized_client_cids(journal).is_some_and(|set| !set.contains(cid))
}

/// Whether `lookup` falls inside the owner's active range and selection decisions
/// (used for already-acknowledged durable uploads from an unpaired device so they
/// are not stalled by `!scan_complete` or another device's attention state).
pub(crate) fn copy_in_active_range(state: &HoldingState, lookup: &CopyAssetLookup) -> bool {
    state.chosen_range.is_some()
        && matches!(
            lookup.decision,
            Some(DecisionKind::Keep | DecisionKind::StageOthersFaceCheck)
        )
        && decision_in_window_ts(
            parse_utc_ts(lookup.captured_at.as_deref()),
            state
                .range_start_at
                .as_deref()
                .map(|at| parse_utc_ts(Some(at))),
            state
                .range_end_at
                .as_deref()
                .map(|at| parse_utc_ts(Some(at))),
        )
}

pub(crate) fn copy_allowed_for_device(
    journal: &Path,
    state: &HoldingState,
    cid: Option<&str>,
    lookup: &CopyAssetLookup,
) -> bool {
    let attention_blocked = match load_devices(journal) {
        Ok(devices) => device_attention_blocks(state, &devices, cid),
        Err(_) => state.attention_reason.is_some(),
    };
    !(state.paused
        || scan_blocks_device(state, cid)
        || attention_blocked
        || state.chosen_range.is_none()
        || !photos_library_enabled(journal)
        || !matches!(
            lookup.decision,
            Some(DecisionKind::Keep | DecisionKind::StageOthersFaceCheck)
        )
        || !decision_in_window_ts(
            parse_utc_ts(lookup.captured_at.as_deref()),
            state
                .range_start_at
                .as_deref()
                .map(|at| parse_utc_ts(Some(at))),
            state
                .range_end_at
                .as_deref()
                .map(|at| parse_utc_ts(Some(at))),
        ))
}

/// Rebuild the fast SQLite query cache from plain JSON scan & decision files.
/// Safe to delete and call at any time; never owns authoritative state.
pub fn rebuild_sqlite_index(
    db_path: &Path,
    rows: &[ScanAssetRow],
    decisions: &[AssetDecision],
) -> Result<(), String> {
    let aliases = db_path.parent().and_then(|parent| {
        read_json_optional::<AssetAliasesFile>(&parent.join("aliases.json"))
            .ok()
            .flatten()
    });
    rebuild_sqlite_index_with_aliases(db_path, rows, decisions, aliases.as_ref())
}

fn rebuild_sqlite_index_with_aliases(
    db_path: &Path,
    rows: &[ScanAssetRow],
    decisions: &[AssetDecision],
    aliases: Option<&AssetAliasesFile>,
) -> Result<(), String> {
    if let Some(parent) = db_path.parent() {
        create_directory_with_mode(parent, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    }
    let decisions_fp = db_path.parent().and_then(|parent| {
        file_fingerprint(&parent.join("decisions.json"))
            .ok()
            .flatten()
    });
    let tmp_path = db_path.with_extension("sqlite.tmp");
    let _ = fs::remove_file(&tmp_path);

    let mut conn = Connection::open(&tmp_path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "PRAGMA synchronous = OFF;
        PRAGMA journal_mode = OFF;
        CREATE TABLE cache_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE assets (
            id TEXT PRIMARY KEY,
            cloud_id TEXT,
            captured_at_utc TEXT,
            captured_ts REAL,
            local_date TEXT,
            local_iso TEXT,
            timezone TEXT,
            coarse_place TEXT,
            away_from_routine INTEGER,
            media_type TEXT,
            in_cbm INTEGER,
            in_saved INTEGER,
            screenshot INTEGER,
            owner_marked INTEGER,
            marks_json TEXT,
            decision TEXT,
            reason TEXT,
            moment_id TEXT,
            collapsed_into TEXT,
            near_moment_id TEXT,
            caption TEXT,
            original_filename TEXT,
            camera TEXT,
            latitude REAL,
            longitude REAL,
            horizontal_accuracy_m REAL
        );
        CREATE TABLE asset_aliases (
            cid TEXT NOT NULL,
            local_id TEXT NOT NULL,
            canonical_id TEXT NOT NULL,
            PRIMARY KEY (cid, local_id)
        );
        CREATE INDEX idx_assets_cloud_id ON assets(cloud_id);
        CREATE INDEX idx_assets_local_date ON assets(local_date);
        CREATE INDEX idx_assets_decision ON assets(decision, reason);
        CREATE INDEX idx_assets_moment ON assets(moment_id);
        CREATE INDEX idx_assets_wanted ON assets(decision, captured_ts DESC, id ASC);
        CREATE INDEX idx_asset_aliases_canonical ON asset_aliases(canonical_id);",
    )
    .map_err(|e| e.to_string())?;

    let by_id: BTreeMap<&str, &ScanAssetRow> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        tx.execute(
            "INSERT INTO cache_meta (key, value) VALUES (?1, ?2)",
            params!["schema_version", SQLITE_CACHE_SCHEMA_VERSION],
        )
        .map_err(|e| e.to_string())?;
        if let Some(fp) = decisions_fp {
            tx.execute(
                "INSERT INTO cache_meta (key, value) VALUES (?1, ?2)",
                params!["decisions_len", fp.len.to_string()],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT INTO cache_meta (key, value) VALUES (?1, ?2)",
                params!["decisions_mtime_ns", fp.mtime_ns.to_string()],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT INTO cache_meta (key, value) VALUES (?1, ?2)",
                params!["decisions_ino", fp.ino.to_string()],
            )
            .map_err(|e| e.to_string())?;
        }
        let mut stmt = tx
            .prepare(
                "INSERT INTO assets VALUES (\
                 ?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,\
                 ?21,?22,?23,?24,?25,?26)",
            )
            .map_err(|e| e.to_string())?;
        for d in decisions {
            let scan_row = by_id.get(d.id.as_str()).copied();
            let cap_utc = d
                .captured_at
                .as_deref()
                .or_else(|| scan_row.and_then(|r| r.captured_at.as_deref()));
            let away_i: Option<i64> = d.away_from_routine.map(i64::from);
            let marks_json =
                serde_json::to_string(&d.owner_marks).unwrap_or_else(|_| "[]".to_owned());
            let dec_str = match d.decision {
                DecisionKind::Keep => "keep",
                DecisionKind::StageOthersFaceCheck => "stage_others_face_check",
                DecisionKind::LeftOut => "left_out",
            };
            let ext = scan_row.and_then(|r| r.extended.as_ref());
            let loc = scan_row.and_then(|r| r.location.as_ref());
            stmt.execute(params![
                d.id,
                d.cloud_id,
                cap_utc,
                d.captured_ts,
                d.local_date,
                d.local_iso,
                d.timezone,
                d.coarse_place,
                away_i,
                d.media_type,
                i64::from(d.in_cbm),
                i64::from(d.in_saved),
                i64::from(d.screenshot),
                i64::from(d.owner_marked),
                marks_json,
                dec_str,
                d.reason,
                d.moment_id,
                d.collapsed_into,
                d.near_moment_id,
                ext.and_then(|e| e.caption.as_deref()),
                ext.and_then(|e| e.original_filename.as_deref()),
                ext.and_then(|e| e.camera.as_deref()),
                loc.map(|l| l.latitude),
                loc.map(|l| l.longitude),
                loc.and_then(|l| l.horizontal_accuracy_m),
            ])
            .map_err(|e| e.to_string())?;
        }
        if let Some(alias_file) = aliases {
            let mut astmt = tx
                .prepare(
                    "INSERT OR REPLACE INTO asset_aliases (cid, local_id, canonical_id) \
                     VALUES (?1, ?2, ?3)",
                )
                .map_err(|e| e.to_string())?;
            for entry in alias_file.assets.values() {
                for (cid, local_id) in &entry.device_local_ids {
                    astmt
                        .execute(params![cid, local_id, entry.canonical_id])
                        .map_err(|e| e.to_string())?;
                }
            }
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    drop(conn);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp_path, db_path).map_err(|e| e.to_string())?;
    Ok(())
}

fn load_scan_rows_from_dir(dir: &Path) -> Result<Vec<ScanAssetRow>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let batch_files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .collect::<io::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
        })
        .collect();
    parse_scan_batches(batch_files)
}

fn parse_scan_batches(mut batch_files: Vec<PathBuf>) -> Result<Vec<ScanAssetRow>, String> {
    batch_files.sort();

    let mut by_id: BTreeMap<String, ScanAssetRow> = BTreeMap::new();
    for path in batch_files {
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let batch: ScanBatchFile = serde_json::from_slice(&bytes)
            .map_err(|e| format!("corrupt scan batch {}: {e}", path.display()))?;
        for row in filter_non_hidden(batch.rows) {
            by_id.insert(row.id.clone(), row);
        }
    }
    Ok(by_id.into_values().collect())
}

fn dir_has_batch_files(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|e| {
        e.file_name()
            .to_str()
            .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
    })
}

fn has_legacy_flat_scan(journal: &Path) -> bool {
    let scan_dir = holding_root(journal).join("scan");
    if !scan_dir.is_dir() {
        return false;
    }
    scan_dir.join("smart_albums.json").is_file() || dir_has_batch_files(&scan_dir)
}

fn remove_legacy_flat_scan_files(journal: &Path) {
    let scan_dir = holding_root(journal).join("scan");
    let _ = fs::remove_file(scan_dir.join("smart_albums.json"));
    if let Ok(entries) = fs::read_dir(&scan_dir) {
        for entry in entries.filter_map(Result::ok) {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

fn has_completed_legacy_flat_scan(journal: &Path, state: &HoldingState) -> bool {
    has_legacy_flat_scan(journal) && !state.scan_active && state.scan_complete
}

fn has_partial_legacy_flat_scan(journal: &Path, state: &HoldingState) -> bool {
    has_legacy_flat_scan(journal) && (state.scan_active || !state.scan_complete)
}

fn legacy_flat_completed_owner_cid(state: &HoldingState, devices: &DevicesFile) -> String {
    if let Some(cid) = state.last_valid_scan_cid.as_deref() {
        return cid.to_owned();
    }
    let mut scanners = devices
        .devices
        .values()
        .filter(|d| d.last_scan_at.is_some());
    if let Some(first) = scanners.next()
        && scanners.next().is_none()
    {
        return first.cid.clone();
    }
    if devices.devices.len() == 1
        && let Some(sole) = devices.devices.keys().next()
    {
        return sole.clone();
    }
    LEGACY_FLAT_OWNER_CID.to_owned()
}

/// Commits a device's whole new inventory generation, crash-safely: the batches, the
/// meta and every other file are written into `<key>.next/`, which then replaces the
/// committed dir through the same backup-and-rename swap a full scan's promote uses.
/// A crash or error before the swap leaves the committed inventory untouched; one during
/// the swap is undone by `recover_interrupted_swap_dirs`.
fn commit_device_generation(
    journal: &Path,
    cid: &str,
    rows: &[ScanAssetRow],
    meta: &DeviceScanMeta,
    new_catalog: Option<&[SmartAlbumCatalogEntry]>,
    delta: &AppleDelta,
) -> Result<(), String> {
    let committed = device_scan_dir(journal, cid);
    let next = device_next_dir(journal, cid);
    if next.exists() {
        fs::remove_dir_all(&next).map_err(|e| e.to_string())?;
    }
    create_directory_with_mode(&next, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    // Carry every non-batch file, so nothing the committed dir holds is dropped by the swap.
    if let Ok(entries) = fs::read_dir(&committed) {
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name();
            let is_batch = name
                .to_str()
                .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"));
            if is_batch || !entry.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let bytes = fs::read(entry.path()).map_err(|e| e.to_string())?;
            atomic_replace(next.join(&name), &bytes, PRIVATE_FILE).map_err(|e| e.to_string())?;
        }
    }
    if let Some(catalog) = new_catalog {
        write_json_private(&next.join("smart_albums.json"), &catalog)?;
    }
    write_json_private(&next.join("meta.json"), meta)?;
    write_batches_into(&next, rows)?;
    write_json_compact_private(&holding_root(journal).join(APPLE_DELTA), delta)?;
    promote_dir_to_committed(journal, cid, &next)
}

fn write_batches_into(dir: &Path, rows: &[ScanAssetRow]) -> Result<(), String> {
    for (idx, chunk) in rows.chunks(1_000).enumerate() {
        #[cfg(test)]
        if FAIL_GENERATION_AFTER_BATCHES.with(std::cell::Cell::get) == Some(idx) {
            return Err("injected failure while writing a device generation".to_owned());
        }
        write_json_compact_private(
            &dir.join(format!("batch-{idx:06}.json")),
            &ScanBatchFile {
                batch_index: idx as u32,
                rows: chunk.to_vec(),
            },
        )?;
    }
    Ok(())
}

/// Migrate a pre-M1 flat `config/photos-library/scan/{batch-*.json,smart_albums.json}`
/// layout into per-device storage:
/// - Completed scans (`!scan_active && scan_complete`) move into committed
///   `scan/devices/<sha256(owner_cid)>/` without dropping or rescanning rows.
/// - Active partial scans (`scan_active` with `scan_owner`) move into **staging**
///   `scan/devices/<sha256(scan_owner.cid)>.staging/` so they are NEVER attributed
///   to `last_valid_scan_cid` (the previous scanner whose flat files pre-M1 `scan_start`
///   had already overwritten) and never treated as committed until `scan_finish`.
/// - Unowned / abandoned partial scans are removed rather than promoted as committed.
fn migrate_legacy_flat_scan_if_needed(
    journal: &Path,
    state: &HoldingState,
    devices: &DevicesFile,
) -> Result<(), String> {
    if has_legacy_flat_scan(journal) {
        migrate_flat(journal, state, devices)?;
        remove_legacy_flat_scan_files(journal);
    }
    Ok(())
}

fn migrate_flat(journal: &Path, state: &HoldingState, devices: &DevicesFile) -> Result<(), String> {
    let scan_dir = holding_root(journal).join("scan");
    if has_partial_legacy_flat_scan(journal, state) {
        let Some(owner) = state
            .scan_active
            .then_some(state.scan_owner.as_ref())
            .flatten()
        else {
            return Ok(());
        };
        let target_staging = device_staging_dir(journal, &owner.cid);
        if target_staging.is_dir() && target_staging.join("meta.json").is_file() {
            return Ok(());
        }
        let tmp = device_staging_dir(journal, &format!("migrate-partial-{}", owner.cid));
        if tmp.exists() {
            let _ = fs::remove_dir_all(&tmp);
        }
        create_directory_with_mode(&tmp, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
        let mut rows_count = 0usize;
        for entry in fs::read_dir(&scan_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if name_str == "smart_albums.json"
                || (name_str.starts_with("batch-") && name_str.ends_with(".json"))
            {
                let bytes = fs::read(entry.path()).map_err(|e| e.to_string())?;
                if name_str.starts_with("batch-")
                    && let Ok(batch) = serde_json::from_slice::<ScanBatchFile>(&bytes)
                {
                    rows_count += batch.rows.len();
                }
                atomic_replace(tmp.join(name_str), &bytes, PRIVATE_FILE)
                    .map_err(|e| e.to_string())?;
            }
        }
        let dev = devices.devices.get(&owner.cid);
        let meta = DeviceScanMeta {
            schema: 1,
            cid: owner.cid.clone(),
            os_major: state.scan_os_major.or_else(|| dev.and_then(|d| d.os_major)),
            client_platform: state
                .scan_client_platform
                .clone()
                .or_else(|| dev.and_then(|d| d.client_platform.clone())),
            mode: None,
            earliest_item_at: state.scan_earliest_item_at.clone(),
            items_checked: state.scan_items_checked.max(rows_count),
            items_total: state.scan_items_total.max(rows_count),
            last_scan_at: None,
        };
        write_json_private(&tmp.join("meta.json"), &meta)?;
        if let Some(parent) = target_staging.parent() {
            create_directory_with_mode(parent, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
        }
        if target_staging.exists() {
            let _ = fs::remove_dir_all(&target_staging);
        }
        fs::rename(&tmp, &target_staging).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let owner_cid = legacy_flat_completed_owner_cid(state, devices);
    let target_dir = device_scan_dir(journal, &owner_cid);
    if target_dir.is_dir() && target_dir.join("meta.json").is_file() {
        // Already migrated; drop stale flat copies if a prior crash left them behind.
        return Ok(());
    }
    let staging = device_staging_dir(journal, &format!("migrate-{owner_cid}"));
    if staging.exists() {
        let _ = fs::remove_dir_all(&staging);
    }
    create_directory_with_mode(&staging, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;

    let mut rows_count = 0usize;
    for entry in fs::read_dir(&scan_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str == "smart_albums.json"
            || (name_str.starts_with("batch-") && name_str.ends_with(".json"))
        {
            let bytes = fs::read(entry.path()).map_err(|e| e.to_string())?;
            if name_str.starts_with("batch-")
                && let Ok(batch) = serde_json::from_slice::<ScanBatchFile>(&bytes)
            {
                rows_count += batch.rows.len();
            }
            atomic_replace(staging.join(name_str), &bytes, PRIVATE_FILE)
                .map_err(|e| e.to_string())?;
        }
    }
    let dev = devices.devices.get(&owner_cid);
    let meta = DeviceScanMeta {
        schema: 1,
        cid: owner_cid.clone(),
        os_major: state.scan_os_major.or_else(|| dev.and_then(|d| d.os_major)),
        client_platform: state
            .scan_client_platform
            .clone()
            .or_else(|| dev.and_then(|d| d.client_platform.clone())),
        mode: state
            .last_valid_scan_mode
            .or_else(|| dev.and_then(|d| d.max_smart_album_mode)),
        earliest_item_at: state.scan_earliest_item_at.clone(),
        items_checked: state.scan_items_checked.max(rows_count),
        items_total: state.scan_items_total.max(rows_count),
        last_scan_at: dev
            .and_then(|d| d.last_scan_at.clone())
            .or_else(|| state.last_scan_at.clone()),
    };
    write_json_private(&staging.join("meta.json"), &meta)?;
    if let Some(parent) = target_dir.parent() {
        create_directory_with_mode(parent, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    }
    if target_dir.exists() {
        let _ = fs::remove_dir_all(&target_dir);
    }
    fs::rename(&staging, &target_dir).map_err(|e| e.to_string())?;
    Ok(())
}

fn recover_interrupted_swap_dirs(journal: &Path) {
    let devices_dir = holding_root(journal).join("scan/devices");
    let Ok(entries) = fs::read_dir(&devices_dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if let Some(base) = name_str.strip_suffix(".old") {
            let committed = devices_dir.join(base);
            if !committed.exists() {
                let _ = fs::rename(entry.path(), committed);
            } else {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }
}

/// Clear staging left by other devices' abandoned scans. Best effort: `cid`'s own
/// is [`prepare_fresh_staging`]'s to replace.
fn cleanup_orphaned_staging_dirs(journal: &Path, cid: &str) {
    let devices_dir = holding_root(journal).join("scan/devices");
    let Ok(entries) = fs::read_dir(&devices_dir) else {
        return;
    };
    let own = device_staging_dir(journal, cid);
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.ends_with(".staging") && entry.path() != own {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Replace a device's staging directory with an empty list for a new scan attempt.
///
/// Finish promotes every batch in this directory, so nothing from an earlier
/// attempt may remain. The caller retires that attempt first and names the new
/// one in state only after this succeeds.
fn prepare_fresh_staging(
    journal: &Path,
    meta: &DeviceScanMeta,
    smart_albums: &[SmartAlbumCatalogEntry],
) -> Result<(), String> {
    let staging = device_staging_dir(journal, &meta.cid);
    match fs::remove_dir_all(&staging) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            return Err(format!("remove the earlier list: {e}"));
        }
        _ => {}
    }
    create_directory_with_mode(&staging, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    write_json_private(&staging.join("smart_albums.json"), &smart_albums)?;
    write_json_private(&staging.join("meta.json"), meta)?;
    solstone_core_journal_io::sync_dir(&holding_root(journal).join("scan"), "devices")
        .map_err(|e| e.to_string())
}

fn promote_staging_to_committed(journal: &Path, cid: &str) -> Result<(), String> {
    promote_dir_to_committed(journal, cid, &device_staging_dir(journal, cid))
}

fn promote_dir_to_committed(journal: &Path, cid: &str, source: &Path) -> Result<(), String> {
    let committed = device_scan_dir(journal, cid);
    let backup = device_old_dir(journal, cid);
    if backup.exists() {
        fs::remove_dir_all(&backup).map_err(|e| e.to_string())?;
    }
    let had_committed = committed.exists();
    if had_committed {
        fs::rename(&committed, &backup).map_err(|e| e.to_string())?;
    }
    if let Err(err) = fs::rename(source, &committed) {
        if had_committed && !committed.exists() && backup.exists() {
            let _ = fs::rename(&backup, &committed);
        }
        return Err(err.to_string());
    }
    if backup.exists() {
        let _ = fs::remove_dir_all(&backup);
    }
    Ok(())
}

fn is_committed_device_dir_name(name: &str) -> bool {
    !name.ends_with(".staging")
        && !name.ends_with(".old")
        && !name.ends_with(".next")
        && !name.starts_with('.')
        && !name.is_empty()
}

fn list_committed_device_dirs(journal: &Path) -> Vec<PathBuf> {
    let devices_dir = holding_root(journal).join("scan/devices");
    let Ok(entries) = fs::read_dir(&devices_dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_type().is_ok_and(|t| t.is_dir())
                && e.file_name()
                    .to_str()
                    .is_some_and(is_committed_device_dir_name)
        })
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

fn load_device_smart_catalog(
    journal: &Path,
    cid: &str,
    state: &HoldingState,
    devices: &DevicesFile,
    include_staging: bool,
) -> Result<Option<Vec<SmartAlbumCatalogEntry>>, String> {
    if include_staging
        && state.scan_active
        && state.scan_owner.as_ref().is_some_and(|o| o.cid == cid)
    {
        let staged = device_staging_dir(journal, cid).join("smart_albums.json");
        if let Some(cat) = read_json_optional(&staged)? {
            return Ok(Some(cat));
        }
    }
    let committed = device_scan_dir(journal, cid).join("smart_albums.json");
    if let Some(cat) = read_json_optional(&committed)? {
        return Ok(Some(cat));
    }
    if include_staging
        && has_partial_legacy_flat_scan(journal, state)
        && state.scan_active
        && state.scan_owner.as_ref().is_some_and(|o| o.cid == cid)
    {
        return read_json_optional(&holding_root(journal).join("scan/smart_albums.json"));
    }
    if has_completed_legacy_flat_scan(journal, state)
        && legacy_flat_completed_owner_cid(state, devices) == cid
    {
        return read_json_optional(&holding_root(journal).join("scan/smart_albums.json"));
    }
    Ok(None)
}

fn has_committed_device_scan(
    journal: &Path,
    cid: &str,
    state: &HoldingState,
    devices: &DevicesFile,
) -> bool {
    let dir = device_scan_dir(journal, cid);
    if dir.is_dir()
        && (dir.join("meta.json").is_file()
            || dir.join("smart_albums.json").is_file()
            || dir_has_batch_files(&dir))
    {
        return true;
    }
    has_completed_legacy_flat_scan(journal, state)
        && legacy_flat_completed_owner_cid(state, devices) == cid
}

fn committed_device_cids(
    journal: &Path,
    state: &HoldingState,
    devices: &DevicesFile,
) -> BTreeSet<String> {
    let authorized = read_authorized_client_cids(journal);
    let mut out = BTreeSet::new();
    for dir in list_committed_device_dirs(journal) {
        if let Ok(Some(meta)) = read_json_optional::<DeviceScanMeta>(&dir.join("meta.json"))
            && (meta.cid == LEGACY_FLAT_OWNER_CID
                || is_client_authorized(authorized.as_ref(), &meta.cid))
        {
            out.insert(meta.cid);
        }
    }
    if has_completed_legacy_flat_scan(journal, state) {
        let owner = legacy_flat_completed_owner_cid(state, devices);
        if !device_scan_dir(journal, &owner).join("meta.json").is_file()
            && (owner == LEGACY_FLAT_OWNER_CID || is_client_authorized(authorized.as_ref(), &owner))
        {
            out.insert(owner);
        }
    }
    out
}

struct LoadedDeviceScan {
    cid: String,
    rows: Vec<ScanAssetRow>,
    smart_catalog: Option<Vec<SmartAlbumCatalogEntry>>,
    meta: DeviceScanMeta,
    opts: SmartAlbumContractOptions,
}

fn build_slice_opts(
    meta: &DeviceScanMeta,
    dev: Option<&DeviceState>,
    override_opts: Option<&SmartAlbumContractOptions>,
) -> SmartAlbumContractOptions {
    if let Some(explicit) = override_opts {
        return explicit.clone();
    }
    let floor = dev.and_then(|d| d.max_smart_album_mode).or(meta.mode);
    SmartAlbumContractOptions {
        os_major: meta.os_major.or_else(|| dev.and_then(|d| d.os_major)),
        client_platform: meta
            .client_platform
            .clone()
            .or_else(|| dev.and_then(|d| d.client_platform.clone())),
        require_captured_by_me: floor == Some(AppleSmartAlbumMode::CapturedByMe),
        require_recently_saved: floor.is_some_and(|m| m >= AppleSmartAlbumMode::RecentsMinusSaved),
    }
}

fn load_committed_device_scans(
    journal: &Path,
    state: &HoldingState,
    devices: &DevicesFile,
    override_cid: Option<&str>,
    override_opts: Option<&SmartAlbumContractOptions>,
) -> Result<Vec<LoadedDeviceScan>, String> {
    recover_interrupted_swap_dirs(journal);
    let authorized = read_authorized_client_cids(journal);
    let mut scans: BTreeMap<String, LoadedDeviceScan> = BTreeMap::new();

    let mut all_dirs_scans: BTreeMap<String, LoadedDeviceScan> = BTreeMap::new();
    for dir in list_committed_device_dirs(journal) {
        let Some(meta) = read_json_optional::<DeviceScanMeta>(&dir.join("meta.json"))? else {
            continue;
        };
        let rows = load_scan_rows_from_dir(&dir)?;
        let smart_catalog = read_json_optional(&dir.join("smart_albums.json"))?;
        let dev = devices.devices.get(&meta.cid);
        let opts = build_slice_opts(
            &meta,
            dev,
            override_cid.filter(|c| *c == meta.cid).and(override_opts),
        );
        let cid = meta.cid.clone();
        all_dirs_scans.insert(
            cid.clone(),
            LoadedDeviceScan {
                cid,
                rows,
                smart_catalog,
                meta,
                opts,
            },
        );
    }

    let is_active_slice = |cid: &str| {
        cid == LEGACY_FLAT_OWNER_CID
            || override_cid == Some(cid)
            || is_client_authorized(authorized.as_ref(), cid)
    };
    let has_any_active = all_dirs_scans.keys().any(|c| is_active_slice(c));
    for (cid, scan) in all_dirs_scans {
        if !has_any_active || is_active_slice(&cid) {
            scans.insert(cid, scan);
        }
    }

    // Legacy pre-M1 flat `scan/batch-*.json` + `scan/smart_albums.json` upgrade compatibility
    // (completed scans only — never treat an in-progress partial flat scan as committed).
    if has_completed_legacy_flat_scan(journal, state) {
        let owner_cid = legacy_flat_completed_owner_cid(state, devices);
        if !scans.contains_key(&owner_cid)
            && (owner_cid == LEGACY_FLAT_OWNER_CID
                || is_client_authorized(authorized.as_ref(), &owner_cid))
        {
            let flat_dir = holding_root(journal).join("scan");
            let rows = load_scan_rows_from_dir(&flat_dir)?;
            let smart_catalog = read_json_optional(&flat_dir.join("smart_albums.json"))?;
            let dev = devices.devices.get(&owner_cid);
            let meta = DeviceScanMeta {
                schema: 1,
                cid: owner_cid.clone(),
                os_major: state.scan_os_major.or_else(|| dev.and_then(|d| d.os_major)),
                client_platform: state
                    .scan_client_platform
                    .clone()
                    .or_else(|| dev.and_then(|d| d.client_platform.clone())),
                mode: state
                    .last_valid_scan_mode
                    .or_else(|| dev.and_then(|d| d.max_smart_album_mode)),
                earliest_item_at: state.scan_earliest_item_at.clone(),
                items_checked: state.scan_items_checked.max(rows.len()),
                items_total: state.scan_items_total.max(rows.len()),
                last_scan_at: dev
                    .and_then(|d| d.last_scan_at.clone())
                    .or_else(|| state.last_scan_at.clone()),
            };
            let opts = build_slice_opts(
                &meta,
                dev,
                override_cid.filter(|c| *c == owner_cid).and(override_opts),
            );
            scans.insert(
                owner_cid.clone(),
                LoadedDeviceScan {
                    cid: owner_cid,
                    rows,
                    smart_catalog,
                    meta,
                    opts,
                },
            );
        }
    }

    Ok(scans.into_values().collect())
}

/// Load all persisted metadata scan rows across active per-device scan directories
/// (plus the active scanner's in-flight staging directory during a full scan, and any
/// unmigrated pre-M1 flat `scan/batch-*.json` files).
pub fn load_scan_rows(journal: &Path) -> Result<Vec<ScanAssetRow>, String> {
    let scan_dir = holding_root(journal).join("scan");
    if !scan_dir.is_dir() {
        return Ok(Vec::new());
    }
    let state = load_holding_state(journal)?;
    let devices = load_devices(journal)?;
    let active_staging_cid = if state.scan_active {
        state
            .scan_owner
            .as_ref()
            .map(|o| o.cid.clone())
            .filter(|c| device_staging_dir(journal, c).is_dir())
    } else {
        None
    };

    let mut by_id: BTreeMap<String, ScanAssetRow> = BTreeMap::new();
    for scan in load_committed_device_scans(journal, &state, &devices, None, None)? {
        if active_staging_cid.as_deref() == Some(scan.cid.as_str()) {
            continue;
        }
        for row in scan.rows {
            by_id.insert(row.id.clone(), row);
        }
    }
    if let Some(cid) = active_staging_cid {
        for row in load_scan_rows_from_dir(&device_staging_dir(journal, &cid))? {
            by_id.insert(row.id.clone(), row);
        }
    }
    Ok(by_id.into_values().collect())
}

/// Load scan rows keyed by canonical asset ID (so disambiguated multi-device local IDs
/// and cloud-merged entries match `decisions.json` when refreshing `selection_cache.sqlite`).
fn load_canonical_scan_rows(
    journal: &Path,
    aliases: Option<&AssetAliasesFile>,
) -> Result<Vec<ScanAssetRow>, String> {
    let Some(alias_file) = aliases else {
        return load_scan_rows(journal);
    };
    let state = load_holding_state(journal)?;
    let devices = load_devices(journal)?;
    let mut by_dev_local: BTreeMap<(String, String), ScanAssetRow> = BTreeMap::new();
    for scan in load_committed_device_scans(journal, &state, &devices, None, None)? {
        for row in scan.rows {
            by_dev_local.insert((scan.cid.clone(), row.id.clone()), row);
        }
    }
    if by_dev_local.is_empty() {
        return load_scan_rows(journal);
    }
    let mut out = Vec::with_capacity(alias_file.assets.len());
    for (canonical_id, entry) in &alias_file.assets {
        // Prefer the device whose local_id matches canonical_id (the winner), else first present.
        let chosen = entry
            .device_local_ids
            .iter()
            .find(|(_, lid)| lid.as_str() == canonical_id.as_str())
            .and_then(|(cid, lid)| by_dev_local.get(&(cid.clone(), lid.clone())))
            .or_else(|| {
                entry
                    .device_local_ids
                    .iter()
                    .find_map(|(cid, lid)| by_dev_local.get(&(cid.clone(), lid.clone())))
            });
        if let Some(row) = chosen {
            let mut copy = row.clone();
            copy.id = canonical_id.clone();
            out.push(copy);
        }
    }
    Ok(out)
}

fn load_corrections(journal: &Path) -> Result<OwnerCorrections, String> {
    Ok(
        read_json_optional(&holding_root(journal).join("selection/corrections.json"))?
            .unwrap_or_else(|| OwnerCorrections {
                version: 1,
                ..OwnerCorrections::default()
            }),
    )
}

pub(crate) fn load_holding_state(journal: &Path) -> Result<HoldingState, String> {
    Ok(
        read_json_optional(&holding_root(journal).join("state.json"))?.unwrap_or(HoldingState {
            schema: 1,
            ..HoldingState::default()
        }),
    )
}

fn save_holding_state(journal: &Path, state: &HoldingState) -> Result<(), String> {
    let res = write_json_private(&holding_root(journal).join("state.json"), state);
    invalidate_photos_dashboard_cache(journal);
    res
}

fn load_devices(journal: &Path) -> Result<DevicesFile, String> {
    Ok(
        read_json_optional(&holding_root(journal).join("devices.json"))?.unwrap_or(DevicesFile {
            schema: 1,
            devices: BTreeMap::new(),
        }),
    )
}

fn save_devices(journal: &Path, devices: &DevicesFile) -> Result<(), String> {
    write_json_private(&holding_root(journal).join("devices.json"), devices)
}

pub(crate) fn load_wanted_state(journal: &Path) -> Result<WantedStateFile, String> {
    Ok(
        read_json_optional(&holding_root(journal).join("wanted/state.json"))?.unwrap_or(
            WantedStateFile {
                schema: 1,
                ..Default::default()
            },
        ),
    )
}

pub(crate) fn reconcile_selection(
    journal: &Path,
    wanted: &mut WantedStateFile,
) -> Result<(), String> {
    let now = file_fingerprint(&holding_root(journal).join("selection/decisions.json"))
        .map_err(|e| e.to_string())?;
    if now == wanted.selection_version {
        return Ok(());
    }
    let state = load_holding_state(journal)?;
    // Preserve the accepted owner of a later-discovered cloud ID. Two
    // preexisting device-local copies resolve by first durable receipt.
    let mut pending: Vec<_> = wanted
        .pending_assets
        .iter()
        .filter_map(|asset| {
            if let Some(WantedAssetStatus::Received { receipt, .. }) = wanted.assets.get(asset) {
                Some((receipt.received_at.clone(), asset.clone()))
            } else {
                None
            }
        })
        .collect();
    let mut ledger = ReceivedLedgerSnapshot::load(journal).map_err(|e| e.to_string())?;
    if !ledger.is_empty() || !wanted.assets.is_empty() {
        let aliases = load_aliases(journal)?;
        let cached = load_cached_decisions(journal)?;
        let mut bare_id_canonical_count: std::collections::HashMap<&str, usize> =
            std::collections::HashMap::new();
        if let Some(ref alias_file) = aliases {
            for (canonical_id, entry) in &alias_file.assets {
                let mut seen_local: std::collections::HashSet<&str> =
                    std::collections::HashSet::new();
                seen_local.insert(canonical_id.as_str());
                for local_id in entry.device_local_ids.values() {
                    seen_local.insert(local_id.as_str());
                }
                for id in seen_local {
                    *bare_id_canonical_count.entry(id).or_insert(0) += 1;
                }
            }
        }
        for row in &cached.all {
            if row.decision == DecisionKind::Keep {
                crate::raw::reopen_face_check(journal, wanted, &row.id, row.cloud_id.as_deref())?;
            }
            let Some(cloud) = row.cloud_id.as_deref() else {
                continue;
            };
            if let Some(entry) = aliases.as_ref().and_then(|a| a.assets.get(&row.id)) {
                if row.id.starts_with("dev:") {
                    ledger
                        .learn_cloud_alias(&row.id, cloud)
                        .map_err(|e| e.to_string())?;
                }
                for (device_cid, local_id) in &entry.device_local_ids {
                    let allow_unproven_legacy_bare = local_id == &row.id
                        && bare_id_canonical_count
                            .get(local_id.as_str())
                            .copied()
                            .unwrap_or(0)
                            == 1;
                    ledger
                        .learn_cloud_alias_for_device(
                            device_cid,
                            local_id,
                            cloud,
                            allow_unproven_legacy_bare,
                        )
                        .map_err(|e| e.to_string())?;
                }
            } else if aliases.is_none() {
                ledger
                    .learn_cloud_alias(&row.id, cloud)
                    .map_err(|e| e.to_string())?;
            }
            if let Some(mut status) = wanted.assets.get(&row.id).cloned() {
                match &mut status {
                    WantedAssetStatus::NoiseDropped { cloud_id, .. }
                    | WantedAssetStatus::OthersNoFaceMatch { cloud_id, .. }
                        if cloud_id.as_deref() != Some(cloud) =>
                    {
                        *cloud_id = Some(cloud.to_owned());
                        wanted.set(row.id.clone(), status);
                    }
                    _ => {}
                }
            }
        }
    }
    pending.sort_unstable();
    for (_, asset) in pending {
        crate::raw::reconcile_revision(journal, wanted, &asset, &state)?;
    }
    wanted.selection_version = now;
    save_wanted_state(journal, wanted)
}

pub(crate) fn save_wanted_state(journal: &Path, state: &WantedStateFile) -> Result<(), String> {
    let res = write_json_compact_private(&holding_root(journal).join("wanted/state.json"), state);
    invalidate_photos_dashboard_cache(journal);
    res
}

pub fn load_decisions(journal: &Path) -> Result<Vec<AssetDecision>, String> {
    Ok(
        read_json_optional(&holding_root(journal).join("selection/decisions.json"))?
            .unwrap_or_default(),
    )
}

pub fn load_summary(journal: &Path) -> Result<Option<SelectionSummary>, String> {
    read_json_optional(&holding_root(journal).join("selection/summary.json"))
}

fn write_selection_outputs_with_aliases(
    journal: &Path,
    rows: &[ScanAssetRow],
    out: &SelectionOutput,
    aliases: Option<&AssetAliasesFile>,
) -> Result<(), String> {
    let sel_dir = holding_root(journal).join("selection");
    create_directory_with_mode(&sel_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    write_json_private(&sel_dir.join("summary.json"), &out.summary)?;
    let dec_path = sel_dir.join("decisions.json");
    write_json_compact_private(&dec_path, &out.decisions)?;
    write_json_compact_private(&sel_dir.join("left_out.json"), &out.left_out)?;
    write_json_compact_private(&sel_dir.join("moments.json"), &out.moments)?;
    write_json_compact_private(&sel_dir.join("routine_places.json"), &out.routine_places)?;
    if let Some(alias_file) = aliases {
        save_aliases(journal, alias_file)?;
    }
    rebuild_sqlite_index_with_aliases(&sqlite_cache_path(journal), rows, &out.decisions, aliases)?;
    let generation = SELECTION_CACHE_GEN.fetch_add(1, Ordering::AcqRel) + 1;
    let fp = file_fingerprint(&dec_path).ok().flatten();
    if let Some(fp) = fp {
        let entry = Arc::new(CachedDecisions::from_decisions(
            Some(fp),
            generation,
            &out.decisions,
        ));
        store_decisions_cache(decisions_cache_key(journal), entry);
        invalidate_photos_dashboard_cache(journal);
    } else {
        invalidate_decisions_cache(journal);
    }
    Ok(())
}

/// Returns `true` when `detail` is a smart-album contract verification error emitted
/// by [`validate_smart_album_contract`].
#[must_use]
pub fn is_smart_album_contract_error(detail: &str) -> bool {
    detail.starts_with("Expected smart album subtype ")
        || detail.starts_with("Smart album '")
        || detail.starts_with("Smart album subtype ")
}

pub(crate) fn is_client_authorized(authorized: Option<&BTreeSet<String>>, cid: &str) -> bool {
    authorized.is_none_or(|set| set.contains(cid))
}

fn resolve_device_catalog_mode(
    journal: &Path,
    cid: &str,
    state: &HoldingState,
    devices: &DevicesFile,
    include_staging: bool,
) -> Result<Option<AppleSmartAlbumMode>, String> {
    let dev = devices.devices.get(cid);
    let meta = if include_staging
        && state.scan_active
        && state.scan_owner.as_ref().is_some_and(|o| o.cid == cid)
    {
        read_json_optional::<DeviceScanMeta>(&device_staging_dir(journal, cid).join("meta.json"))?
            .or_else(|| {
                read_json_optional::<DeviceScanMeta>(
                    &device_scan_dir(journal, cid).join("meta.json"),
                )
                .ok()
                .flatten()
            })
    } else {
        read_json_optional::<DeviceScanMeta>(&device_scan_dir(journal, cid).join("meta.json"))?
    };
    let opts = SmartAlbumContractOptions {
        os_major: meta
            .as_ref()
            .and_then(|m| m.os_major)
            .or_else(|| dev.and_then(|d| d.os_major))
            .or(state.scan_os_major),
        client_platform: meta
            .as_ref()
            .and_then(|m| m.client_platform.clone())
            .or_else(|| dev.and_then(|d| d.client_platform.clone()))
            .or_else(|| state.scan_client_platform.clone()),
        require_captured_by_me: false,
        require_recently_saved: false,
    };
    Ok(
        load_device_smart_catalog(journal, cid, state, devices, include_staging)?
            .as_deref()
            .and_then(|catalog| resolve_smart_album_mode(&[], Some(catalog), &opts).ok()),
    )
}

fn other_device_valid_scan_mode(
    journal: &Path,
    cid: &str,
    state: &HoldingState,
    devices: &DevicesFile,
) -> Result<Option<AppleSmartAlbumMode>, String> {
    let authorized = read_authorized_client_cids(journal);
    let mut best: Option<AppleSmartAlbumMode> = None;

    // 1. Check an active (even expired-lease) in-flight scan owned by another authorized device
    //    so a lower-fidelity peer cannot clobber a peer's in-flight upgrade scan.
    if state.scan_active
        && let Some(owner) = state.scan_owner.as_ref()
        && owner.cid != cid
        && is_client_authorized(authorized.as_ref(), &owner.cid)
        && let Some(m) = resolve_device_catalog_mode(journal, &owner.cid, state, devices, true)?
    {
        best = best.max(Some(m));
    }

    // 2. Check every committed authorized per-device scan directory (other than `cid`).
    for dir in list_committed_device_dirs(journal) {
        let Some(meta) = read_json_optional::<DeviceScanMeta>(&dir.join("meta.json"))? else {
            continue;
        };
        if meta.cid == cid || !is_client_authorized(authorized.as_ref(), &meta.cid) {
            continue;
        }
        let dev = devices.devices.get(&meta.cid);
        let cat_mode = resolve_device_catalog_mode(journal, &meta.cid, state, devices, false)?;
        let candidate = cat_mode
            .max(meta.mode)
            .max(dev.and_then(|d| d.max_smart_album_mode));
        if cat_mode.is_some() || meta.mode.is_some() {
            best = best.max(candidate);
        }
    }

    // 3. Legacy flat scan fallback (pre-M1 `scan/smart_albums.json`).
    let legacy_owner_opt = if has_completed_legacy_flat_scan(journal, state) {
        Some(legacy_flat_completed_owner_cid(state, devices))
    } else if has_partial_legacy_flat_scan(journal, state) && state.scan_active {
        state.scan_owner.as_ref().map(|o| o.cid.clone())
    } else {
        None
    };
    if let Some(owner) = legacy_owner_opt
        && owner != cid
        && (owner == LEGACY_FLAT_OWNER_CID || is_client_authorized(authorized.as_ref(), &owner))
    {
        let opts = SmartAlbumContractOptions {
            os_major: state.scan_os_major,
            client_platform: state.scan_client_platform.clone(),
            require_captured_by_me: false,
            require_recently_saved: false,
        };
        if let Some(catalog) = read_json_optional::<Vec<SmartAlbumCatalogEntry>>(
            &holding_root(journal).join("scan/smart_albums.json"),
        )? && let Ok(cat_mode) = resolve_smart_album_mode(&[], Some(&catalog), &opts)
        {
            let legacy_active = state
                .last_valid_scan_cid
                .as_deref()
                .is_some_and(|v| v != cid && is_client_authorized(authorized.as_ref(), v))
                || state.scan_owner.as_ref().is_some_and(|o| {
                    o.cid != cid && is_client_authorized(authorized.as_ref(), &o.cid)
                })
                || ((state.scan_complete || state.chosen_range.is_some())
                    && devices.devices.iter().any(|(other, dev)| {
                        other != cid
                            && dev.last_scan_at.is_some()
                            && is_client_authorized(authorized.as_ref(), other)
                    }));
            if legacy_active {
                best = best.max(state.last_valid_scan_mode.max(Some(cat_mode)));
            }
        }
    }

    Ok(best)
}

fn device_contract_options(
    journal: &Path,
    devices: &DevicesFile,
    state: &HoldingState,
    cid: &str,
    incoming_os_major: Option<u32>,
    incoming_platform: Option<&str>,
) -> Result<SmartAlbumContractOptions, String> {
    let dev = devices.devices.get(cid);
    let committed_meta =
        read_json_optional::<DeviceScanMeta>(&device_scan_dir(journal, cid).join("meta.json"))?;
    let effective_os_major = incoming_os_major
        .or_else(|| dev.and_then(|d| d.os_major))
        .or_else(|| committed_meta.as_ref().and_then(|m| m.os_major));
    let effective_platform = incoming_platform
        .and_then(normalize_client_platform)
        .or_else(|| dev.and_then(|d| d.client_platform.clone()))
        .or_else(|| {
            committed_meta
                .as_ref()
                .and_then(|m| m.client_platform.clone())
        });
    let mut floor_mode = dev.and_then(|d| d.max_smart_album_mode);
    if floor_mode.is_none() {
        let owns_disk = committed_meta.is_some()
            || (state.scan_active && state.scan_owner.as_ref().is_some_and(|o| o.cid == cid))
            || state.last_valid_scan_cid.as_deref() == Some(cid)
            || (state.last_valid_scan_cid.is_none()
                && dev.is_some_and(|d| d.last_scan_at.is_some())
                && !devices
                    .devices
                    .iter()
                    .any(|(other, d)| other != cid && d.last_scan_at.is_some()));
        if owns_disk {
            floor_mode = resolve_device_catalog_mode(journal, cid, state, devices, true)?;
        }
    }
    Ok(SmartAlbumContractOptions {
        os_major: effective_os_major,
        client_platform: effective_platform,
        require_captured_by_me: floor_mode == Some(AppleSmartAlbumMode::CapturedByMe),
        require_recently_saved: floor_mode
            .is_some_and(|m| m >= AppleSmartAlbumMode::RecentsMinusSaved),
    })
}

/// Re-run deterministic selection from the persisted plain-JSON per-device (or legacy flat)
/// scan batches and rebuild `selection/aliases.json` and the SQLite cache.
/// Proves zero reliance on SQLite as durable state.
pub fn rebuild_from_plain_json(journal: &Path) -> Result<SelectionOutput, String> {
    let _lock = lock_enabled_holding(journal)?;
    let state = load_holding_state(journal)?;
    require_finished_scan_batches(state.scan_active, state.scan_owner.as_ref())?;
    rebuild_locked_multi(
        journal,
        &SelectionConfig::v2(),
        None,
        None,
        FreshObserved::None,
    )
    .map(|(out, _)| out)
}

fn select_preferred_valid_scanner(
    scans: &[LoadedDeviceScan],
    device_modes: &BTreeMap<String, AppleSmartAlbumMode>,
    trigger_cid: Option<&str>,
    prev_cid: Option<&str>,
) -> Option<(String, AppleSmartAlbumMode)> {
    let highest = device_modes.values().copied().max()?;
    let has_catalog = |cid: &str| {
        scans
            .iter()
            .find(|s| s.cid == cid)
            .is_some_and(|s| s.smart_catalog.is_some())
    };
    if let Some(tc) = trigger_cid
        && device_modes.get(tc).copied() == Some(highest)
        && has_catalog(tc)
    {
        return Some((tc.to_owned(), highest));
    }
    if let Some(pc) = prev_cid
        && device_modes.get(pc).copied() == Some(highest)
        && has_catalog(pc)
    {
        return Some((pc.to_owned(), highest));
    }
    device_modes
        .iter()
        .filter(|(c, m)| **m == highest && has_catalog(c.as_str()))
        .map(|(c, m)| (c.clone(), *m))
        .next()
}

fn rebuild_locked_multi(
    journal: &Path,
    config: &SelectionConfig,
    trigger_cid: Option<&str>,
    trigger_opts: Option<&SmartAlbumContractOptions>,
    fresh_observed: FreshObserved<'_>,
) -> Result<(SelectionOutput, AppleSmartAlbumMode), String> {
    rebuild_with_inventory(
        journal,
        config,
        trigger_cid,
        trigger_opts,
        fresh_observed,
        None,
    )
}

fn rebuild_with_inventory(
    journal: &Path,
    config: &SelectionConfig,
    trigger_cid: Option<&str>,
    trigger_opts: Option<&SmartAlbumContractOptions>,
    fresh_observed: FreshObserved<'_>,
    survivors: Option<Vec<LoadedDeviceScan>>,
) -> Result<(SelectionOutput, AppleSmartAlbumMode), String> {
    let mut state = load_holding_state(journal)?;
    let mut devices = load_devices(journal)?;
    let corrections = load_corrections(journal)?;
    let strict = survivors.is_some();
    let scans = match survivors {
        Some(inventory) => inventory,
        None => load_committed_device_scans(journal, &state, &devices, trigger_cid, trigger_opts)?,
    };
    let prev_aliases = load_aliases(journal)?.unwrap_or_default();
    let existing_by_cloud = prev_aliases.canonical_by_cloud();
    let mut existing_by_device_local = prev_aliases.canonical_by_device_local();

    // Disambiguate any `(cid, local_id)` whose bare ID already holds a durable receipt
    // or pending/negative wanted entry belonging to a *different* (including unpaired)
    // device, so a disjoint replacement scanner never gets suppressed by or collides with
    // a previous device's historical bare local ID.
    let (mut ledger_for_ids, wanted_for_ids) = if strict {
        (
            ReceivedLedgerSnapshot::load(journal).map_err(|e| e.to_string())?,
            load_wanted_state(journal)?,
        )
    } else {
        (
            ReceivedLedgerSnapshot::load(journal)
                .unwrap_or_else(|_| ReceivedLedgerSnapshot::empty(journal)),
            load_wanted_state(journal).unwrap_or_default(),
        )
    };
    if !ledger_for_ids.is_empty() || !wanted_for_ids.assets.is_empty() {
        for scan in &scans {
            if scan.cid == LEGACY_FLAT_OWNER_CID {
                continue;
            }
            for row in &scan.rows {
                let key = (scan.cid.clone(), row.id.clone());
                if existing_by_device_local
                    .get(&key)
                    .is_some_and(|id| id.starts_with("dev:"))
                {
                    continue;
                }
                let row_cloud = row
                    .cloud_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let ownership = ledger_for_ids.bare_id_belongs_to_other_device(
                    &scan.cid,
                    &row.id,
                    row_cloud,
                    state.had_unpaired_scanner,
                );
                let ledger_conflict = if strict {
                    ownership.map_err(|e| e.to_string())?
                } else {
                    ownership.unwrap_or(false)
                };
                let same_cloud = |status_cloud: Option<&str>| {
                    row_cloud.is_some()
                        && status_cloud.map(str::trim).filter(|s| !s.is_empty()) == row_cloud
                };
                let wanted_conflict = match wanted_for_ids.assets.get(&row.id) {
                    Some(
                        WantedAssetStatus::Received {
                            receipt, cloud_id, ..
                        }
                        | WantedAssetStatus::NoiseDropped {
                            receipt: Some(receipt),
                            cloud_id,
                            ..
                        }
                        | WantedAssetStatus::OthersNoFaceMatch {
                            receipt: Some(receipt),
                            cloud_id,
                            ..
                        },
                    ) => {
                        if same_cloud(cloud_id.as_deref()) {
                            false
                        } else {
                            match crate::raw::receipt_owner_cid(journal, receipt) {
                                Some(owner) => owner != scan.cid,
                                None => state.had_unpaired_scanner,
                            }
                        }
                    }
                    Some(
                        WantedAssetStatus::NoiseDropped {
                            receipt: None,
                            cloud_id,
                            ..
                        }
                        | WantedAssetStatus::OthersNoFaceMatch {
                            receipt: None,
                            cloud_id,
                            ..
                        },
                    ) => !same_cloud(cloud_id.as_deref()) && state.had_unpaired_scanner,
                    _ => false,
                };
                if ledger_conflict || wanted_conflict {
                    existing_by_device_local.insert(
                        key,
                        format!("dev:{}:{}", device_scan_key(&scan.cid), row.id),
                    );
                }
            }
        }
    }

    let slices: Vec<DeviceScanSlice<'_>> = scans
        .iter()
        .map(|s| DeviceScanSlice {
            cid: s.cid.as_str(),
            rows: s.rows.as_slice(),
            smart_catalog: s.smart_catalog.as_deref(),
            opts: &s.opts,
        })
        .collect();

    match select_multi_device_library_rows(
        &slices,
        config,
        &corrections,
        &existing_by_cloud,
        &existing_by_device_local,
        device_scan_key,
        &owner_zone_name(journal),
        GeoResolver::shared(),
    ) {
        Ok(merged) => {
            let alias_file = AssetAliasesFile::from_merged(&merged.aliases);
            write_selection_outputs_with_aliases(
                journal,
                &merged.merged_rows,
                &merged.output,
                Some(&alias_file),
            )?;
            let mut wanted = load_wanted_state(journal)?;
            // Clear `Gone` and `not_present_on` for assets freshly confirmed visible.
            if clear_gone_for_observed_assets(&mut wanted, &alias_file, fresh_observed) {
                save_wanted_state(journal, &wanted)?;
            }
            reconcile_selection(journal, &mut wanted)?;

            let mut devices_dirty = false;
            for (cid, mode) in &merged.device_modes {
                if let Some(dev) = devices.devices.get_mut(cid) {
                    if dev.attention_reason.as_deref() == Some("smart_album_contract_failed") {
                        dev.attention_reason = attention_for_access(&dev.access_state);
                        dev.attention_detail = None;
                        devices_dirty = true;
                    }
                    if scans
                        .iter()
                        .find(|s| s.cid == *cid)
                        .is_some_and(|s| s.smart_catalog.is_some())
                        && dev.max_smart_album_mode < Some(*mode)
                    {
                        dev.max_smart_album_mode = Some(*mode);
                        devices_dirty = true;
                    }
                }
            }
            if devices_dirty {
                save_devices(journal, &devices)?;
            }

            if any_device_has_attention(&devices)
                || state.attention_reason.as_deref() == Some("smart_album_contract_failed")
            {
                recompute_top_attention(journal, &mut state, &devices);
            }
            if let Some((best_cid, best_mode)) = select_preferred_valid_scanner(
                &scans,
                &merged.device_modes,
                trigger_cid,
                state.last_valid_scan_cid.as_deref(),
            ) {
                if best_cid != LEGACY_FLAT_OWNER_CID {
                    state.last_valid_scan_cid = Some(best_cid.clone());
                }
                state.last_valid_scan_mode = Some(best_mode);
                if !(strict && state.scan_active)
                    && let Some(best_scan) = scans.iter().find(|s| s.cid == best_cid)
                {
                    state.scan_os_major = best_scan.opts.os_major;
                    state.scan_client_platform = best_scan.opts.client_platform.clone();
                }
            }
            if scans.len() >= 2 && !(strict && state.scan_active) {
                let merged_len = merged.merged_rows.len();
                state.scan_items_checked = merged_len;
                state.scan_items_total = merged_len;
                state.scan_earliest_item_at = scans
                    .iter()
                    .filter_map(|s| s.meta.earliest_item_at.as_deref())
                    .filter(|s| !s.trim().is_empty())
                    .min()
                    .map(str::to_owned);
            }
            state.updated_at = Some(solstone_core_time::utc_rfc3339(Timestamp::now()));
            save_holding_state(journal, &state)?;
            let reported_mode = trigger_cid
                .and_then(|c| merged.device_modes.get(c).copied())
                .unwrap_or(merged.highest_mode);
            Ok((merged.output, reported_mode))
        }
        Err((failed_cid, contract_err)) => {
            if let Some(dev) = devices.devices.get_mut(&failed_cid) {
                dev.attention_reason = Some("smart_album_contract_failed".to_owned());
                dev.attention_detail = Some(contract_err.0.clone());
                save_devices(journal, &devices)?;
                recompute_top_attention(journal, &mut state, &devices);
            } else {
                state.attention_reason = Some("smart_album_contract_failed".to_owned());
                state.attention_detail = Some(contract_err.0.clone());
            }
            state.updated_at = Some(solstone_core_time::utc_rfc3339(Timestamp::now()));
            save_holding_state(journal, &state)?;
            Err(contract_err.0)
        }
    }
}

/// Prune an unpaired device `cid` from `config/photos-library/` (`devices.json`,
/// `scan/devices/<key>/`, `.staging/`, active leases, `not_present_on`, and `icloud_waits`),
/// rebuilding merged selection over any remaining authorized devices so `can_report_gone`
/// and top-level `attention_reason` stay accurate. Never unlinks `.lock` files or deletes
/// landed `chronicle/` photos / durable `config/photos/received/` suppression.
pub fn remove_unpaired_holding_device(journal: &Path, cid: &str) -> Result<bool, String> {
    remove_holding_device(journal, cid, false)
}

pub(crate) fn remove_holding_device(
    journal: &Path,
    cid: &str,
    strict: bool,
) -> Result<bool, String> {
    let present = |path: &Path| {
        if strict {
            crate::cleanup_entry(path, true)
        } else {
            Ok(path.is_dir())
        }
    };
    if !present(&holding_root(journal))? {
        return Ok(false);
    }
    let _lock = lock_holding(journal)?;
    if !present(&holding_root(journal))? {
        return Ok(false);
    }
    if strict {
        let root = holding_root(journal);
        for dir in ["scan", "scan/devices", "selection", "wanted"] {
            crate::cleanup_entry(&root.join(dir), true)?;
        }
        for file in ["state.json", "devices.json", "wanted/state.json"] {
            crate::cleanup_entry(&root.join(file), false)?;
        }
    }
    let mut state = load_holding_state(journal)?;
    let mut devices = load_devices(journal)?;
    if strict {
        reconcile_flat_scan(journal, &state, &devices)?;
    } else {
        migrate_legacy_flat_scan_if_needed(journal, &state, &devices)?;
    }

    let removed_dev = devices.devices.remove(cid);
    let mut touched = removed_dev.is_some();
    let scan_dir = device_scan_dir(journal, cid);
    let had_scan_dir = if strict {
        present(&scan_dir)?
    } else {
        scan_dir.exists()
    };
    let had_scan_for_cid = had_scan_dir
        || removed_dev
            .as_ref()
            .is_some_and(|d| d.last_scan_at.is_some())
        || state.last_valid_scan_cid.as_deref() == Some(cid);
    let staging = device_staging_dir(journal, cid);
    let old = device_old_dir(journal, cid);
    let next = device_next_dir(journal, cid);
    let mut pending = Vec::new();
    if strict {
        for path in [&scan_dir, &staging, &old, &next] {
            if present(path)? {
                pending.push(path);
            }
        }
        touched |= !pending.is_empty()
            || state.unpaired_cids.contains(cid)
            || state.scan_owner.as_ref().is_some_and(|o| o.cid == cid)
            || state.last_valid_scan_cid.as_deref() == Some(cid);
    } else {
        if had_scan_dir {
            fs::remove_dir_all(&scan_dir).map_err(|e| format!("remove unpaired scan dir: {e}"))?;
            touched = true;
        }
        for path in [&staging, &old, &next] {
            if path.exists() {
                let _ = fs::remove_dir_all(path);
                touched |= path == staging.as_path();
            }
        }
    }
    let mut wanted = load_wanted_state(journal)?;
    let pruned = wanted.prune_device(cid);
    touched |= pruned;
    if !strict && pruned {
        save_wanted_state(journal, &wanted)?;
    }
    if !touched {
        if strict {
            sync_removal(journal)?;
        }
        return Ok(false);
    }
    let survivors = if strict {
        Some(checked_survivors(journal, cid, &devices)?)
    } else {
        save_devices(journal, &devices)?;
        None
    };
    state.unpaired_cids.insert(cid.to_owned());
    if had_scan_for_cid {
        state.had_unpaired_scanner = true;
    }

    if state.scan_owner.as_ref().is_some_and(|o| o.cid == cid) {
        state.scan_owner = None;
        state.scan_active = false;
        state.scan_paused = false;
    }
    if state.last_valid_scan_cid.as_deref() == Some(cid) {
        state.last_valid_scan_cid = None;
        state.last_valid_scan_mode = None;
    }
    recompute_top_attention(journal, &mut state, &devices);
    state.updated_at = Some(solstone_core_time::utc_rfc3339(Timestamp::now()));
    save_holding_state(journal, &state)?;
    if strict {
        // Keep the retry marker even when a single orphaned scan or
        // lease is the only evidence that selection needs rebuilding.
        crate::sync_cleanup_dir(journal, HOLDING_DIR_REL)?;
        for path in pending {
            fs::remove_dir_all(path).map_err(|e| e.to_string())?;
        }
        if pruned {
            save_wanted_state(journal, &wanted)?;
        }
        save_devices(journal, &devices)?;
    }

    if devices.devices.is_empty() {
        let legacy_dir = device_scan_dir(journal, LEGACY_FLAT_OWNER_CID);
        let exists = if strict {
            present(&legacy_dir)?
        } else {
            legacy_dir.exists()
        };
        if exists {
            let removed = fs::remove_dir_all(&legacy_dir);
            if strict {
                removed.map_err(|e| e.to_string())?;
            }
        }
    }

    let empty = match &survivors {
        Some(inventory) => inventory.is_empty(),
        None => load_committed_device_scans(journal, &state, &devices, None, None)?.is_empty(),
    };
    if !empty {
        if strict || !state.scan_active {
            rebuild_with_inventory(
                journal,
                &SelectionConfig::v2(),
                None,
                None,
                FreshObserved::None,
                survivors,
            )?;
        }
    } else {
        // Last committed scanner unpaired: clear stale selection rows and un-uploaded
        // request states while preserving `chosen_range`, landed `chronicle/` photos,
        // `config/photos/received/` suppression, and any already-accepted durable
        // `Received` raw uploads awaiting Sense.
        let empty = select_multi_device_library_rows(
            &[],
            &SelectionConfig::v2(),
            &OwnerCorrections::default(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            device_scan_key,
            &owner_zone_name(journal),
            GeoResolver::shared(),
        )
        .map_err(|(_, err)| err.0)?;
        let empty_aliases = AssetAliasesFile::default();
        write_selection_outputs_with_aliases(
            journal,
            &empty.merged_rows,
            &empty.output,
            Some(&empty_aliases),
        )?;
        let new_fp = file_fingerprint(&holding_root(journal).join("selection/decisions.json"))
            .map_err(|e| e.to_string())?;
        let mut wanted = load_wanted_state(journal)?;
        let _ = wanted.prune_stale_requests_on_empty_inventory();
        wanted.selection_version = new_fp;
        save_wanted_state(journal, &wanted)?;

        state.scan_complete = false;
        state.last_valid_scan_cid = None;
        state.last_valid_scan_mode = None;
        if !state.scan_active {
            state.scan_items_checked = 0;
            state.scan_items_total = 0;
            state.scan_earliest_item_at = None;
            state.scan_os_major = None;
            state.scan_client_platform = None;
        }
        state.updated_at = Some(solstone_core_time::utc_rfc3339(Timestamp::now()));
        save_holding_state(journal, &state)?;
    }
    if strict {
        sync_removal(journal)?;
    }
    Ok(true)
}

// Never let an incomplete per-device destination be overwritten by a
// stale flat scan. The holding lock excludes scan writers until cleanup.
fn reconcile_flat_scan(
    journal: &Path,
    state: &HoldingState,
    devices: &DevicesFile,
) -> Result<(), String> {
    let flat = holding_root(journal).join("scan");
    let (batches, catalog) = checked_scan_files(&flat)?;
    if batches.is_empty() && !catalog {
        return Ok(());
    }
    let destination = if state.scan_active || !state.scan_complete {
        state
            .scan_owner
            .as_ref()
            .filter(|_| state.scan_active)
            .map(|o| (o.cid.clone(), device_staging_dir(journal, &o.cid)))
    } else {
        let owner = legacy_flat_completed_owner_cid(state, devices);
        let dir = device_scan_dir(journal, &owner);
        // A crash between the two swap renames leaves the committed
        // inventory in .old. Give it precedence over stale flat files.
        recover_scan_destination(&dir, &device_old_dir(journal, &owner))?;
        Some((owner, dir))
    };
    let existing = match &destination {
        Some((_, dir)) => crate::cleanup_entry(dir, true)?,
        None => false,
    };
    if !existing {
        migrate_flat(journal, state, devices)?;
    }
    if let Some((cid, dir)) = destination
        && (existing || cfg!(windows))
    {
        let meta = checked_scan_meta(&dir)?;
        if meta.cid != cid {
            return Err("inconsistent flat scan destination".into());
        }
        let (paths, _catalog_present) = checked_scan_files(&dir)?;
        #[cfg(windows)]
        {
            if catalog && !_catalog_present {
                return Err("missing migrated catalog".into());
            }
            for batch in batches {
                if !crate::cleanup_entry(
                    &dir.join(batch.file_name().ok_or("invalid scan batch")?),
                    false,
                )? {
                    return Err("missing migrated scan batch".into());
                }
            }
        }
        parse_scan_batches(paths)?;
        read_json_optional::<Vec<SmartAlbumCatalogEntry>>(&dir.join("smart_albums.json"))?;
    }
    remove_legacy_flat_scan_files(journal);
    // Migration can leave flat copies on an unlink error. Keep attribution
    // intact until every such copy is gone.
    let (batches, catalog) = checked_scan_files(&flat)?;
    if !batches.is_empty() || catalog {
        return Err("legacy scan migration incomplete".into());
    }
    Ok(())
}

fn recover_scan_destination(dir: &Path, old: &Path) -> Result<(), String> {
    if !crate::cleanup_entry(dir, true)? && crate::cleanup_entry(old, true)? {
        fs::rename(old, dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn checked_scan_meta(dir: &Path) -> Result<DeviceScanMeta, String> {
    let file = dir.join("meta.json");
    if !crate::cleanup_entry(dir, true)? || !crate::cleanup_entry(&file, false)? {
        return Err("missing committed scan metadata".into());
    }
    let meta =
        read_json_optional::<DeviceScanMeta>(&file)?.ok_or("missing committed scan metadata")?;
    if meta.schema != 1 {
        return Err("unexpected scan schema".into());
    }
    Ok(meta)
}

fn checked_scan_files(dir: &Path) -> Result<(Vec<PathBuf>, bool), String> {
    let mut batches = Vec::new();
    if !crate::cleanup_entry(dir, true)? {
        return Ok((batches, false));
    }
    let catalog = crate::cleanup_entry(&dir.join("smart_albums.json"), false)?;
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry
            .file_name()
            .to_str()
            .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
        {
            if !crate::cleanup_entry(&entry.path(), false)? {
                return Err("missing scan batch".into());
            }
            batches.push(entry.path());
        }
    }
    Ok((batches, catalog))
}

// Read the complete inventory once under the holding lock. Never translate
// an unreadable survivor into an empty selection or reload it best-effort.
fn checked_survivors(
    journal: &Path,
    retired: &str,
    devices: &DevicesFile,
) -> Result<Vec<LoadedDeviceScan>, String> {
    let root = holding_root(journal).join("scan/devices");
    if !crate::cleanup_entry(&root, true)? {
        return Ok(Vec::new());
    }
    let mut dirs = BTreeSet::new();
    let removed = device_scan_key(retired);
    for entry in fs::read_dir(&root).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let name = name.to_str().ok_or("invalid scan directory")?;
        let base = name.strip_suffix(".old").unwrap_or(name);
        if !is_committed_device_dir_name(base) || base == removed {
            continue;
        }
        let dir = root.join(base);
        if name != base {
            recover_scan_destination(&dir, &entry.path())?;
        }
        dirs.insert(dir);
    }
    let mut scans = BTreeMap::new();
    let authorized = read_authorized_client_cids(journal);
    for dir in dirs {
        let meta = checked_scan_meta(&dir)?;
        if device_scan_dir(journal, &meta.cid) != dir {
            return Err("inconsistent committed scan identity".into());
        }
        if meta.cid == LEGACY_FLAT_OWNER_CID {
            if devices.devices.is_empty() {
                continue;
            }
        } else if !authorized
            .as_ref()
            .ok_or("missing scanner authorization")?
            .contains(&meta.cid)
        {
            continue;
        }
        let (batches, _) = checked_scan_files(&dir)?;
        let rows = parse_scan_batches(batches)?;
        let smart_catalog = read_json_optional(&dir.join("smart_albums.json"))?;
        let opts = build_slice_opts(&meta, devices.devices.get(&meta.cid), None);
        let cid = meta.cid.clone();
        scans.insert(
            cid.clone(),
            LoadedDeviceScan {
                cid,
                rows,
                smart_catalog,
                meta,
                opts,
            },
        );
    }
    Ok(scans.into_values().collect())
}

fn sync_removal(journal: &Path) -> Result<(), String> {
    for sub in ["scan/devices", "scan", "selection", "wanted"] {
        crate::sync_cleanup_dir(journal, &format!("{HOLDING_DIR_REL}/{sub}"))?;
    }
    crate::sync_cleanup_dir(journal, HOLDING_DIR_REL)
}

/// Begin a fresh full metadata-only scan from a paired device.
pub fn scan_start(
    journal: &Path,
    cid: &str,
    device_name: &str,
    device_kind: &str,
    access_state: &str,
    total_items: usize,
    smart_albums: Vec<SmartAlbumCatalogEntry>,
) -> Result<(), String> {
    scan_start_with_client(
        journal,
        cid,
        device_name,
        device_kind,
        access_state,
        total_items,
        smart_albums,
        true,
        None,
        None,
        None,
    )
}

/// An automatic retry honors a turn-off even if it races with the device's last dashboard read.
#[allow(clippy::too_many_arguments)]
pub fn scan_start_with_activation(
    journal: &Path,
    cid: &str,
    device_name: &str,
    device_kind: &str,
    access_state: &str,
    total_items: usize,
    smart_albums: Vec<SmartAlbumCatalogEntry>,
    activate: bool,
    scan_id: Option<&str>,
) -> Result<(), String> {
    scan_start_with_client(
        journal,
        cid,
        device_name,
        device_kind,
        access_state,
        total_items,
        smart_albums,
        activate,
        scan_id,
        None,
        None,
    )
}

/// Begin a fresh full metadata-only scan, carrying optional client OS metadata
/// (`client_os_major`, `client_platform`) so OS 27+ drift guards stay strict
/// while pre-OS-27 devices use deterministic smart-album fallback modes.
#[allow(clippy::too_many_arguments)]
pub fn scan_start_with_client(
    journal: &Path,
    cid: &str,
    device_name: &str,
    device_kind: &str,
    access_state: &str,
    total_items: usize,
    smart_albums: Vec<SmartAlbumCatalogEntry>,
    activate: bool,
    scan_id: Option<&str>,
    client_os_major: Option<u32>,
    client_platform: Option<&str>,
) -> Result<(), String> {
    let lock = if activate {
        lock_holding(journal)?
    } else {
        lock_enabled_holding(journal)?
    };
    let timestamp = Timestamp::now();
    let now = solstone_core_time::utc_rfc3339(timestamp);
    let authorized = read_authorized_client_cids(journal);
    let has_holding = holding_root(journal).is_dir();
    let existing_state = if has_holding {
        load_holding_state(journal)?
    } else {
        HoldingState::default()
    };
    if has_holding
        && existing_state.scan_active
        && let Some(owner) = &existing_state.scan_owner
        && owner.cid != cid
        && owner.active(timestamp)
        && is_client_authorized(authorized.as_ref(), &owner.cid)
    {
        return Err(SCAN_BUSY.to_owned());
    }

    let mut existing_devices = if has_holding {
        load_devices(journal)?
    } else {
        DevicesFile::default()
    };
    let device_opts = device_contract_options(
        journal,
        &existing_devices,
        &existing_state,
        cid,
        client_os_major,
        client_platform,
    )?;
    let other_mode = if has_holding {
        other_device_valid_scan_mode(journal, cid, &existing_state, &existing_devices)?
    } else {
        None
    };

    let caller_is_mac = is_mac_client(
        Some(device_kind),
        client_platform,
        existing_devices.devices.get(cid),
    );
    let incoming_mode = match resolve_smart_album_mode(&[], Some(&smart_albums), &device_opts) {
        Ok(mode) => mode,
        Err(contract_err) => {
            if other_mode.is_some() {
                if let Some(dev) = existing_devices.devices.get_mut(cid) {
                    if dev.last_scan_at.is_none() {
                        existing_devices.devices.remove(cid);
                        save_devices(journal, &existing_devices)?;
                        drop(lock);
                        let _ = remove_capable_device(journal, cid);
                    } else {
                        dev.connected = true;
                        dev.last_seen_at = Some(now.clone());
                        dev.attention_reason = Some("smart_album_contract_failed".to_owned());
                        dev.attention_detail = Some(contract_err.0.clone());
                        save_devices(journal, &existing_devices)?;
                        let mut state = load_holding_state(journal)?;
                        recompute_top_attention(journal, &mut state, &existing_devices);
                        state.updated_at = Some(now);
                        save_holding_state(journal, &state)?;
                        drop(lock);
                    }
                } else {
                    drop(lock);
                    let _ = remove_capable_device(journal, cid);
                }
                return Err(contract_err.0);
            }
            if activate {
                match fs::remove_file(journal.join(TURNED_OFF_MARKER_REL)) {
                    Ok(()) => {}
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Err(format!("enable photo library: {e}")),
                }
            }
            let _ = ensure_holding_dirs(journal)?;
            let mut devices = load_devices(journal)?;
            let dev = devices.devices.entry(cid.to_owned()).or_default();
            dev.cid = cid.to_owned();
            dev.name = device_name.to_owned();
            dev.kind = if device_kind.is_empty() {
                "iphone".to_owned()
            } else {
                device_kind.to_owned()
            };
            dev.connected = true;
            dev.last_seen_at = Some(now.clone());
            dev.access_state = access_state.to_owned();
            dev.os_major = device_opts.os_major;
            dev.client_platform = device_opts.client_platform.clone();
            dev.attention_reason = Some("smart_album_contract_failed".to_owned());
            dev.attention_detail = Some(contract_err.0.clone());
            save_devices(journal, &devices)?;

            let mut state = load_holding_state(journal)?;
            state.schema = 1;
            state.scan_active = false;
            state.scan_owner = None;
            state.scan_paused = false;
            state.attention_reason = Some("smart_album_contract_failed".to_owned());
            state.attention_detail = Some(contract_err.0.clone());
            state.updated_at = Some(now);
            save_holding_state(journal, &state)?;
            drop(lock);
            let _ = remove_capable_device(journal, cid);
            return Err(contract_err.0);
        }
    };

    if other_mode.is_some_and(|m| m > incoming_mode) && !caller_is_mac {
        // Keep the lower-fidelity iOS/iPadOS peer eligible to fulfill wanted copies via
        // cloud_id without mutating the higher-fidelity peer's scan, catalog, or state.
        // Mac clients (macOS 15-26) may host separate local-only libraries and scan into
        // isolated `scan/devices/<key>/` directories; overlapping cloud_ids still defer
        // authorship to the higher-fidelity device during merge.
        return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
    }

    if activate {
        match fs::remove_file(journal.join(TURNED_OFF_MARKER_REL)) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("enable photo library: {e}")),
        }
    }
    let _root = ensure_holding_dirs(journal)?;
    let mut state = load_holding_state(journal)?;
    if state.scan_active
        && let Some(owner) = &state.scan_owner
    {
        if owner.cid != cid
            && owner.active(timestamp)
            && is_client_authorized(authorized.as_ref(), &owner.cid)
        {
            return Err(SCAN_BUSY.to_owned());
        }
        if owner.cid == cid && scan_id.is_some() && owner.scan_id.as_deref() == scan_id {
            return Ok(());
        }
    }

    let mut devices = load_devices(journal)?;
    migrate_legacy_flat_scan_if_needed(journal, &state, &devices)?;

    // Retire the previous attempt before removing any of its list, so it can
    // neither resume nor finish what is left. A finished list stays in use
    // meanwhile; a library without one is still being set up.
    state.scan_active = !state.scan_complete;
    state.scan_owner = None;
    state.scan_paused = false;
    save_holding_state(journal, &state)?;

    cleanup_orphaned_staging_dirs(journal, cid);
    let staging_meta = DeviceScanMeta {
        schema: 1,
        cid: cid.to_owned(),
        os_major: device_opts.os_major,
        client_platform: device_opts.client_platform.clone(),
        mode: Some(incoming_mode),
        earliest_item_at: None,
        items_checked: 0,
        items_total: total_items,
        last_scan_at: None,
    };
    if let Err(error) = prepare_fresh_staging(journal, &staging_meta, &smart_albums) {
        log::warn!("a new photo scan could not start from an empty list: {error}");
        return Err(SCAN_RESTART.to_owned());
    }

    let _ = record_capable_device(journal, cid, Some(device_name), Some(device_kind));

    let dev = devices.devices.entry(cid.to_owned()).or_default();
    dev.cid = cid.to_owned();
    dev.name = device_name.to_owned();
    dev.kind = if device_kind.is_empty() {
        "iphone".to_owned()
    } else {
        device_kind.to_owned()
    };
    dev.connected = true;
    dev.last_seen_at = Some(now.clone());
    dev.access_state = access_state.to_owned();
    dev.os_major = device_opts.os_major;
    dev.client_platform = device_opts.client_platform.clone();
    dev.attention_reason = attention_for_access(access_state);
    dev.attention_detail = None;
    save_devices(journal, &devices)?;

    state.schema = 1;
    state.unpaired_cids.remove(cid);
    state.scan_active = true;
    let other_committed = committed_device_cids(journal, &state, &devices)
        .iter()
        .any(|c| c != cid);
    state.scan_owner = Some(ScanOwner::new(cid, scan_id.map(str::to_owned), &now));
    if !other_committed
        || state
            .last_valid_scan_mode
            .is_none_or(|m| incoming_mode >= m)
    {
        state.scan_os_major = device_opts.os_major;
        state.scan_client_platform = device_opts.client_platform;
    }
    if !other_committed {
        state.scan_earliest_item_at = None;
    }
    state.scan_items_checked = 0;
    state.scan_items_total = total_items;
    recompute_top_attention(journal, &mut state, &devices);
    state.updated_at = Some(now);
    save_holding_state(journal, &state)?;
    Ok(())
}

/// Append one metadata-only scan batch (zero pixel bytes; hidden assets filtered out).
pub fn scan_batch(
    journal: &Path,
    cid: &str,
    batch_index: u32,
    rows: Vec<ScanAssetRow>,
    items_checked: Option<usize>,
) -> Result<usize, String> {
    scan_batch_for_attempt(journal, cid, batch_index, rows, items_checked, None)
}

pub fn scan_batch_for_attempt(
    journal: &Path,
    cid: &str,
    batch_index: u32,
    rows: Vec<ScanAssetRow>,
    items_checked: Option<usize>,
    scan_id: Option<&str>,
) -> Result<usize, String> {
    if rows.len() > MAX_BATCH_ROWS {
        return Err(format!(
            "scan batch exceeds {MAX_BATCH_ROWS} rows ({})",
            rows.len()
        ));
    }
    let _lock = lock_enabled_holding(journal)?;
    let mut state = load_holding_state(journal)?;
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());
    require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?;
    let _root = ensure_holding_dirs(journal)?;
    let devices_for_migrate = load_devices(journal)?;
    migrate_legacy_flat_scan_if_needed(journal, &state, &devices_for_migrate)?;
    let staging = device_staging_dir(journal, cid);
    if !staging.is_dir() {
        return Err(SCAN_RESTART.to_owned());
    }
    let filtered = filter_non_hidden(rows);
    let kept_len = filtered.len();

    let mut earliest: Option<String> = None;
    for r in &filtered {
        if let Some(cap) = r.captured_at.as_deref()
            && !cap.trim().is_empty()
            && earliest.as_deref().is_none_or(|e| cap < e)
        {
            earliest = Some(cap.to_owned());
        }
    }

    let batch_path = staging.join(format!("batch-{batch_index:06}.json"));
    let owner = require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?;
    if owner.seed_legacy_batch(batch_index, || {
        Ok(read_json_optional::<ScanBatchFile>(&batch_path)?
            .map(|batch| batch.rows.iter().filter(|r| !is_hidden_asset(r)).count()))
    }) {
        save_holding_state(journal, &state)?;
    }
    write_json_compact_private(
        &batch_path,
        &ScanBatchFile {
            batch_index,
            rows: filtered,
        },
    )?;

    let meta_path = staging.join("meta.json");
    let mut meta: DeviceScanMeta = read_json_optional(&meta_path)?.unwrap_or(DeviceScanMeta {
        schema: 1,
        cid: cid.to_owned(),
        ..Default::default()
    });
    let checked = require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?
        .record_batch(
            batch_index,
            kept_len,
            state.scan_items_checked,
            items_checked,
            &now,
        );
    meta.items_checked = checked;
    if meta.items_total < meta.items_checked {
        meta.items_total = meta.items_checked;
    }
    if let Some(ref e) = earliest
        && meta
            .earliest_item_at
            .as_deref()
            .is_none_or(|cur| e.as_str() < cur)
    {
        meta.earliest_item_at = Some(e.clone());
    }
    write_json_private(&meta_path, &meta)?;

    state.scan_paused = false;
    state.scan_items_checked = checked;
    if state.scan_items_total < state.scan_items_checked {
        state.scan_items_total = state.scan_items_checked;
    }
    if let Some(e) = earliest
        && state
            .scan_earliest_item_at
            .as_deref()
            .is_none_or(|cur| e.as_str() < cur)
    {
        state.scan_earliest_item_at = Some(e);
    }
    state.updated_at = Some(now.clone());
    save_holding_state(journal, &state)?;

    let mut devices = load_devices(journal)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now);
        save_devices(journal, &devices)?;
    }

    Ok(kept_len)
}

/// Complete a metadata scan, run Rules v2 + smart-album contract check, and
/// write durable JSON outputs + SQLite query cache.
pub fn scan_finish(
    journal: &Path,
    cid: &str,
    items_checked: Option<usize>,
    earliest_item_at: Option<String>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
) -> Result<SelectionSummary, String> {
    scan_finish_for_attempt(
        journal,
        cid,
        items_checked,
        earliest_item_at,
        access_state,
        icloud_waiting_count,
        None,
    )
}

pub fn scan_finish_for_attempt(
    journal: &Path,
    cid: &str,
    items_checked: Option<usize>,
    earliest_item_at: Option<String>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
    scan_id: Option<&str>,
) -> Result<SelectionSummary, String> {
    let lock = lock_enabled_holding(journal)?;
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut state = load_holding_state(journal)?;
    require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?;
    let mut devices = load_devices(journal)?;
    migrate_legacy_flat_scan_if_needed(journal, &state, &devices)?;
    let staging = device_staging_dir(journal, cid);
    if !staging.is_dir() {
        return Err(SCAN_RESTART.to_owned());
    }

    let mut meta: DeviceScanMeta =
        read_json_optional(&staging.join("meta.json"))?.unwrap_or(DeviceScanMeta {
            schema: 1,
            cid: cid.to_owned(),
            os_major: state.scan_os_major,
            client_platform: state.scan_client_platform.clone(),
            ..Default::default()
        });
    let staged_rows = load_scan_rows_from_dir(&staging)?;
    let staged_catalog: Option<Vec<SmartAlbumCatalogEntry>> =
        read_json_optional(&staging.join("smart_albums.json"))?;
    let finish_opts = device_contract_options(
        journal,
        &devices,
        &state,
        cid,
        meta.os_major,
        meta.client_platform.as_deref(),
    )?;

    // Validate row-level smart-album contract BEFORE promoting staging -> committed so
    // a drifted scan never overwrites this device's or a peer's valid committed scan.
    let resolved_mode =
        match resolve_smart_album_mode(&staged_rows, staged_catalog.as_deref(), &finish_opts) {
            Ok(mode) => mode,
            Err(contract_err) => {
                let _ = fs::remove_dir_all(&staging);
                state.scan_owner = None;
                state.scan_active = false;
                state.scan_paused = false;
                let other_committed = committed_device_cids(journal, &state, &devices)
                    .iter()
                    .any(|c| c != cid);
                if other_committed
                    && devices
                        .devices
                        .get(cid)
                        .is_some_and(|d| d.last_scan_at.is_none())
                {
                    devices.devices.remove(cid);
                    save_devices(journal, &devices)?;
                    recompute_top_attention(journal, &mut state, &devices);
                    state.updated_at = Some(now);
                    save_holding_state(journal, &state)?;
                    drop(lock);
                    let _ = remove_capable_device(journal, cid);
                    return Err(contract_err.0);
                }
                if let Some(dev) = devices.devices.get_mut(cid) {
                    dev.connected = true;
                    dev.last_seen_at = Some(now.clone());
                    dev.attention_reason = Some("smart_album_contract_failed".to_owned());
                    dev.attention_detail = Some(contract_err.0.clone());
                    save_devices(journal, &devices)?;
                    recompute_top_attention(journal, &mut state, &devices);
                } else {
                    state.attention_reason = Some("smart_album_contract_failed".to_owned());
                    state.attention_detail = Some(contract_err.0.clone());
                }
                state.updated_at = Some(now);
                save_holding_state(journal, &state)?;
                return Err(contract_err.0);
            }
        };

    if let Some(checked) = items_checked {
        meta.items_checked = checked;
        if meta.items_total < checked {
            meta.items_total = checked;
        }
    }
    if let Some(ref earliest) = earliest_item_at
        && meta
            .earliest_item_at
            .as_deref()
            .is_none_or(|cur| earliest.as_str() < cur)
    {
        meta.earliest_item_at = Some(earliest.clone());
    }
    meta.os_major = finish_opts.os_major;
    meta.client_platform = finish_opts.client_platform.clone();
    meta.mode = Some(resolved_mode);
    meta.last_scan_at = Some(now.clone());
    write_json_private(&staging.join("meta.json"), &meta)?;

    promote_staging_to_committed(journal, cid)?;

    state.scan_owner = None;
    state.scan_active = false;
    state.scan_complete = true;
    state.scan_paused = false;
    if let Some(checked) = items_checked {
        state.scan_items_checked = checked;
        if state.scan_items_total < checked {
            state.scan_items_total = checked;
        }
    }
    if let Some(earliest) = earliest_item_at
        && state
            .scan_earliest_item_at
            .as_deref()
            .is_none_or(|cur| earliest.as_str() < cur)
    {
        state.scan_earliest_item_at = Some(earliest);
    }
    state.last_scan_at = Some(now.clone());
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now.clone());
        dev.last_scan_at = Some(now.clone());
        dev.os_major = finish_opts.os_major;
        dev.client_platform = finish_opts.client_platform.clone();
        if staged_catalog.is_some() {
            dev.max_smart_album_mode = dev.max_smart_album_mode.max(Some(resolved_mode));
        }
        if let Some(acc) = access_state {
            dev.access_state = acc.to_owned();
            dev.attention_reason = attention_for_access(acc);
            dev.attention_detail = None;
        } else if dev.attention_reason.as_deref() == Some("smart_album_contract_failed") {
            dev.attention_reason = attention_for_access(&dev.access_state);
            dev.attention_detail = None;
        }
        if let Some(cnt) = icloud_waiting_count {
            dev.icloud_waiting_count = cnt;
        }
        save_devices(journal, &devices)?;
    }
    recompute_top_attention(journal, &mut state, &devices);
    state.updated_at = Some(now);
    save_holding_state(journal, &state)?;

    let (out, _) = rebuild_locked_multi(
        journal,
        &SelectionConfig::v2(),
        Some(cid),
        Some(&finish_opts),
        FreshObserved::FullScan(cid),
    )?;
    Ok(out.summary)
}

/// Apply incremental PhotoKit metadata changes (added/updated/removed assets)
/// and recompute selection deterministically.
pub fn scan_changes(
    journal: &Path,
    cid: &str,
    added_or_updated: Vec<ScanAssetRow>,
    removed_ids: Vec<String>,
    smart_albums: Option<Vec<SmartAlbumCatalogEntry>>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
) -> Result<SelectionSummary, String> {
    scan_changes_with_client(
        journal,
        cid,
        added_or_updated,
        removed_ids,
        smart_albums,
        access_state,
        icloud_waiting_count,
        None,
        None,
    )
}

/// Apply incremental PhotoKit metadata changes to `cid`'s own isolated scan inventory
/// (`scan/devices/<key>/`) with optional client OS metadata.
///
/// Enforces strict per-device mode stability (`SCAN_RESTART` on mode changes so rows
/// from different smart-album modes are never mixed within a device), rejects
/// omitted-catalog deltas from unscanned non-owner devices before any inventory or
/// wanted-state write, and only marks a removed asset globally `Gone` (or cancels its
/// pending revision) once no remaining authorized device still holds that canonical
/// asset or exact opaque `cloud_id`.
#[allow(clippy::too_many_arguments)]
pub fn scan_changes_with_client(
    journal: &Path,
    cid: &str,
    added_or_updated: Vec<ScanAssetRow>,
    removed_ids: Vec<String>,
    smart_albums: Option<Vec<SmartAlbumCatalogEntry>>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
    client_os_major: Option<u32>,
    client_platform: Option<&str>,
) -> Result<SelectionSummary, String> {
    let lock = lock_enabled_holding(journal)?;
    // A delta interrupted mid-swap left only `<key>.old`; restore it before deciding
    // whether this device has a committed scan.
    recover_interrupted_swap_dirs(journal);
    let mut state = load_holding_state(journal)?;
    require_finished_scan_batches(state.scan_active, state.scan_owner.as_ref())?;
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut devices = load_devices(journal)?;
    let cid_has_scan = has_committed_device_scan(journal, cid, &state, &devices);
    let cid_disk_mode = if cid_has_scan {
        resolve_device_catalog_mode(journal, cid, &state, &devices, false)?
    } else {
        None
    };
    let cid_meta =
        read_json_optional::<DeviceScanMeta>(&device_scan_dir(journal, cid).join("meta.json"))?;
    let cid_existing_mode = if cid_has_scan {
        cid_meta
            .as_ref()
            .and_then(|m| m.mode)
            .or_else(|| {
                (state.last_valid_scan_cid.as_deref() == Some(cid))
                    .then_some(state.last_valid_scan_mode)
                    .flatten()
            })
            .or(cid_disk_mode)
    } else {
        None
    };
    let other_mode = other_device_valid_scan_mode(journal, cid, &state, &devices)?;
    let caller_is_mac = is_mac_client(None, client_platform, devices.devices.get(cid));
    let device_opts = device_contract_options(
        journal,
        &devices,
        &state,
        cid,
        client_os_major,
        client_platform,
    )?;
    let incoming_rows = filter_non_hidden(added_or_updated);
    let incoming_local_ids: BTreeSet<String> = incoming_rows.iter().map(|r| r.id.clone()).collect();

    let handle_contract_err = |detail: String,
                               mut devices: DevicesFile,
                               mut state: HoldingState,
                               lock: FileLock|
     -> Result<SelectionSummary, String> {
        if other_mode.is_some() {
            if let Some(dev) = devices.devices.get_mut(cid) {
                if dev.last_scan_at.is_none() {
                    devices.devices.remove(cid);
                    save_devices(journal, &devices)?;
                    drop(lock);
                    let _ = remove_capable_device(journal, cid);
                } else {
                    dev.connected = true;
                    dev.last_seen_at = Some(now.clone());
                    dev.attention_reason = Some("smart_album_contract_failed".to_owned());
                    dev.attention_detail = Some(detail.clone());
                    save_devices(journal, &devices)?;
                    recompute_top_attention(journal, &mut state, &devices);
                    state.updated_at = Some(now.clone());
                    save_holding_state(journal, &state)?;
                    drop(lock);
                }
            } else {
                drop(lock);
                let _ = remove_capable_device(journal, cid);
            }
            return Err(detail);
        }
        if let Some(dev) = devices.devices.get_mut(cid) {
            dev.attention_reason = Some("smart_album_contract_failed".to_owned());
            dev.attention_detail = Some(detail.clone());
            save_devices(journal, &devices)?;
        }
        state.attention_reason = Some("smart_album_contract_failed".to_owned());
        state.attention_detail = Some(detail.clone());
        state.updated_at = Some(now.clone());
        save_holding_state(journal, &state)?;
        drop(lock);
        let _ = remove_capable_device(journal, cid);
        Err(detail)
    };

    let prechecked_mode: Option<AppleSmartAlbumMode> = if let Some(catalog) =
        smart_albums.as_deref()
    {
        let incoming_mode = match resolve_smart_album_mode(&[], Some(catalog), &device_opts) {
            Ok(mode) => mode,
            Err(contract_err) => return handle_contract_err(contract_err.0, devices, state, lock),
        };
        if other_mode.is_some_and(|m| m > incoming_mode) && !caller_is_mac {
            return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
        }
        if !cid_has_scan {
            return Err(SCAN_RESTART.to_owned());
        }
        if cid_existing_mode.is_some_and(|m| m != incoming_mode) {
            return Err(SCAN_RESTART.to_owned());
        }
        Some(incoming_mode)
    } else {
        let incoming_has_cbm = rows_contain_captured_by_me(&incoming_rows);
        let incoming_has_saved = rows_contain_recently_saved(&incoming_rows);
        let dev_ref = devices.devices.get(cid);
        let caller_mode = dev_ref.and_then(|d| d.max_smart_album_mode).or_else(|| {
            if incoming_has_cbm || device_opts.os_major.is_some_and(|v| v >= 27) {
                Some(AppleSmartAlbumMode::CapturedByMe)
            } else if incoming_has_saved || device_opts.os_major == Some(26) {
                Some(AppleSmartAlbumMode::RecentsMinusSaved)
            } else {
                None
            }
        });
        if !cid_has_scan {
            if let Some(om) = other_mode {
                if caller_mode.is_some_and(|cm| om > cm) && !caller_is_mac {
                    return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
                }
                // Matching album tier never proves device-local ID ownership across
                // distinct inventories: reject omitted-catalog deltas from non-owner
                // devices before mutating batches or pending wanted work.
                return Err(NON_OWNER_CATALOG_REQUIRED.to_owned());
            }
            return Err(SCAN_RESTART.to_owned());
        }
        if !state.scan_complete || cid_existing_mode.is_none() {
            return Err(SCAN_RESTART.to_owned());
        }
        if cid_existing_mode.is_some_and(|m| m < AppleSmartAlbumMode::CapturedByMe)
            && (incoming_has_cbm
                || device_opts.os_major.is_some_and(|v| v >= 27)
                || dev_ref.and_then(|d| d.max_smart_album_mode)
                    == Some(AppleSmartAlbumMode::CapturedByMe))
        {
            return Err(SCAN_RESTART.to_owned());
        }
        if cid_existing_mode == Some(AppleSmartAlbumMode::RecentsOnly)
            && (incoming_has_saved
                || device_opts.os_major.is_some_and(|v| v >= 26)
                || dev_ref
                    .and_then(|d| d.max_smart_album_mode)
                    .is_some_and(|m| m >= AppleSmartAlbumMode::RecentsMinusSaved))
        {
            return Err(SCAN_RESTART.to_owned());
        }
        if cid_existing_mode.is_some_and(|m| caller_mode.is_some_and(|c| c < m)) {
            return Err(SCAN_RESTART.to_owned());
        }
        cid_existing_mode
    };

    let existing_catalog = load_device_smart_catalog(journal, cid, &state, &devices, false)?;
    let catalog_changed = smart_albums
        .as_ref()
        .is_some_and(|c| existing_catalog.as_ref() != Some(c));
    let had_contract_error = state.attention_reason.as_deref()
        == Some("smart_album_contract_failed")
        || devices
            .devices
            .get(cid)
            .and_then(|d| d.attention_reason.as_deref())
            == Some("smart_album_contract_failed");
    let has_existing_selection = holding_root(journal)
        .join("selection/decisions.json")
        .is_file()
        && load_summary(journal)?.is_some();

    let device_dir = device_scan_dir(journal, cid);
    let read_own_rows = || -> Result<Vec<ScanAssetRow>, String> {
        if device_dir.is_dir()
            && (device_dir.join("meta.json").is_file() || dir_has_batch_files(&device_dir))
        {
            load_scan_rows_from_dir(&device_dir)
        } else if has_completed_legacy_flat_scan(journal, &state)
            && legacy_flat_completed_owner_cid(&state, &devices) == cid
        {
            load_scan_rows_from_dir(&holding_root(journal).join("scan"))
        } else {
            Ok(Vec::new())
        }
    };

    let effective_catalog = smart_albums.as_deref().or(existing_catalog.as_deref());
    let (
        rows_changed,
        own_total_rows,
        own_rows_opt,
        resolved_mode,
        removals_held,
        removals_present,
    ) = if incoming_rows.is_empty()
        && removed_ids.is_empty()
        && !catalog_changed
        && !had_contract_error
        && has_existing_selection
    {
        let mode = match prechecked_mode {
            Some(m) => m,
            None => match resolve_smart_album_mode(&[], effective_catalog, &device_opts) {
                Ok(m) => m,
                Err(contract_err) => {
                    return handle_contract_err(contract_err.0, devices, state, lock);
                }
            },
        };
        let count = cid_meta
            .as_ref()
            .map(|m| m.items_total)
            .unwrap_or(state.scan_items_total);
        (false, count, None, mode, BTreeSet::new(), BTreeSet::new())
    } else {
        let mut by_id: BTreeMap<String, ScanAssetRow> = read_own_rows()?
            .into_iter()
            .map(|r| (r.id.clone(), r))
            .collect();
        let mut changed = false;
        let mut removals_held: BTreeSet<String> = BTreeSet::new();
        for rid in &removed_ids {
            if by_id.remove(rid).is_some() {
                changed = true;
                removals_held.insert(rid.clone());
            }
        }
        for row in incoming_rows {
            if by_id.get(&row.id) != Some(&row) {
                by_id.insert(row.id.clone(), row);
                changed = true;
            }
        }
        let removals_present: BTreeSet<String> = removed_ids
            .iter()
            .filter(|rid| by_id.contains_key(rid.as_str()))
            .cloned()
            .collect();
        let merged: Vec<ScanAssetRow> = by_id.into_values().collect();
        let mode = match resolve_smart_album_mode(&merged, effective_catalog, &device_opts) {
            Ok(m) => m,
            Err(contract_err) => return handle_contract_err(contract_err.0, devices, state, lock),
        };
        let total = merged.len();
        let rows_opt =
            if changed || catalog_changed || had_contract_error || !has_existing_selection {
                Some(merged)
            } else {
                None
            };
        (
            changed,
            total,
            rows_opt,
            mode,
            removals_held,
            removals_present,
        )
    };

    // Snapshot canonical IDs & cloud_ids of removed local IDs before mutating this device's scan.
    let prev_aliases_opt = load_aliases(journal)?;
    // Only an id this device actually stopped holding is a removal: one in its inventory
    // before this request (or still in its aliases, when a crash cut the last request off
    // before the selection rebuild) and absent after it. A replayed request, an id this
    // device never held, or an id removed and re-added in one request marks nothing gone.
    let prev_removed: Vec<(String, String, Option<String>)> = removed_ids
        .iter()
        .filter(|rid| {
            !removals_present.contains(rid.as_str())
                && (removals_held.contains(rid.as_str())
                    || prev_aliases_opt
                        .as_ref()
                        .and_then(|a| a.canonical_for_device_local(cid, rid))
                        .is_some())
        })
        .map(|rid| {
            let canonical = prev_aliases_opt
                .as_ref()
                .and_then(|a| a.canonical_for_device_local(cid, rid))
                .map(str::to_owned)
                .unwrap_or_else(|| rid.clone());
            let cloud = prev_aliases_opt
                .as_ref()
                .and_then(|a| a.assets.get(&canonical))
                .and_then(|e| e.cloud_id.clone());
            (rid.clone(), canonical, cloud)
        })
        .collect();

    let _root = ensure_holding_dirs(journal)?;
    migrate_legacy_flat_scan_if_needed(journal, &state, &devices)?;
    create_directory_with_mode(&device_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let mut updated_meta = cid_meta.unwrap_or(DeviceScanMeta {
        schema: 1,
        cid: cid.to_owned(),
        ..Default::default()
    });
    updated_meta.os_major = device_opts.os_major;
    updated_meta.client_platform = device_opts.client_platform.clone();
    if effective_catalog.is_some() {
        updated_meta.mode = Some(resolved_mode);
    }
    if rows_changed {
        updated_meta.items_checked = own_total_rows;
        updated_meta.items_total = own_total_rows;
        if let Some(rows) = own_rows_opt.as_deref() {
            updated_meta.earliest_item_at = rows
                .iter()
                .filter_map(|r| r.captured_at.as_deref())
                .filter(|s| !s.trim().is_empty())
                .min()
                .map(str::to_owned);
        }
    }
    updated_meta.last_scan_at = Some(now.clone());
    let multi_device = committed_device_cids(journal, &state, &devices).len() >= 2;
    state.scan_active = false;
    state.scan_complete = true;
    if !multi_device {
        state.scan_items_checked = own_total_rows;
        state.scan_items_total = own_total_rows;
    }
    state.last_scan_at = Some(now.clone());
    if effective_catalog.is_some()
        && state
            .last_valid_scan_mode
            .is_none_or(|existing| resolved_mode >= existing)
    {
        state.last_valid_scan_cid = Some(cid.to_owned());
        state.last_valid_scan_mode = Some(resolved_mode);
        state.scan_os_major = device_opts.os_major;
        state.scan_client_platform = device_opts.client_platform.clone();
    }
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now.clone());
        dev.last_scan_at = Some(now.clone());
        dev.os_major = device_opts.os_major;
        dev.client_platform = device_opts.client_platform.clone();
        if effective_catalog.is_some() {
            dev.max_smart_album_mode = dev.max_smart_album_mode.max(Some(resolved_mode));
        }
        if let Some(acc) = access_state {
            dev.access_state = acc.to_owned();
            if dev.attention_reason.as_deref() != Some("smart_album_contract_failed") {
                dev.attention_reason = attention_for_access(acc);
                dev.attention_detail = None;
            }
        }
        if let Some(cnt) = icloud_waiting_count {
            dev.icloud_waiting_count = cnt;
        }
    }
    if !had_contract_error {
        recompute_top_attention(journal, &mut state, &devices);
    }
    state.updated_at = Some(now.clone());
    if rows_changed && let Some(rows) = own_rows_opt.as_deref() {
        let new_catalog = smart_albums.as_deref().filter(|_| catalog_changed);
        commit_device_generation(
            journal,
            cid,
            rows,
            &updated_meta,
            new_catalog,
            &AppleDelta {
                cid: cid.into(),
                state: state.clone(),
                devices: devices.clone(),
                row_count: own_total_rows,
                os_major: device_opts.os_major,
                platform: device_opts.client_platform.clone(),
                observed: incoming_local_ids.clone(),
                removed: prev_removed.clone(),
                now: now.clone(),
            },
        )?;
        #[cfg(test)]
        if FAIL_GENERATION_AFTER_BATCHES.with(std::cell::Cell::get) == Some(usize::MAX) {
            return Err("interrupted after promotion".into());
        }
    } else {
        if catalog_changed && let Some(catalog) = smart_albums.as_ref() {
            write_json_private(&device_dir.join("smart_albums.json"), catalog)?;
        }
        if catalog_changed || had_contract_error || !device_dir.join("meta.json").is_file() {
            write_json_private(&device_dir.join("meta.json"), &updated_meta)?;
        }
    }

    if devices.devices.contains_key(cid) {
        save_devices(journal, &devices)?;
    }
    save_holding_state(journal, &state)?;

    let incoming_missing_from_aliases = !incoming_local_ids.is_empty()
        && prev_aliases_opt
            .as_ref()
            .is_none_or(|aliases| !aliases.all_device_locals_present(cid, &incoming_local_ids));
    let summary = if !rows_changed
        && !catalog_changed
        && !had_contract_error
        && !incoming_missing_from_aliases
        && holding_root(journal)
            .join("selection/decisions.json")
            .is_file()
        && let Some(existing_summary) = load_summary(journal)?
    {
        if !incoming_local_ids.is_empty()
            && let Some(aliases) = prev_aliases_opt.as_ref()
        {
            let mut wanted = load_wanted_state(journal)?;
            if clear_gone_for_observed_assets(
                &mut wanted,
                aliases,
                FreshObserved::Delta {
                    cid,
                    local_ids: &incoming_local_ids,
                },
            ) {
                save_wanted_state(journal, &wanted)?;
            }
        }
        existing_summary
    } else {
        let (out, _) = rebuild_locked_multi(
            journal,
            &SelectionConfig::v2(),
            Some(cid),
            Some(&device_opts),
            FreshObserved::Delta {
                cid,
                local_ids: &incoming_local_ids,
            },
        )?;
        out.summary
    };

    finish_removals(journal, cid, prev_removed, now)?;
    if rows_changed {
        fs::remove_file(holding_root(journal).join(APPLE_DELTA)).map_err(|e| e.to_string())?;
    }
    Ok(summary)
}

fn finish_removals(
    journal: &Path,
    cid: &str,
    prev_removed: Vec<(String, String, Option<String>)>,
    now: String,
) -> Result<(), String> {
    // D6: Only mark a removed ID globally `Gone` (or cancel pending `Received` revision)
    // once NO remaining authorized device still holds that canonical asset or exact cloud_id.
    if !prev_removed.is_empty() {
        let post_aliases = load_aliases(journal)?.unwrap_or_default();
        let mut wanted = load_wanted_state(journal)?;
        let mut wanted_dirty = false;
        for (rid, canonical, cloud) in prev_removed {
            let still_held_by_other = post_aliases
                .assets
                .get(&canonical)
                .is_some_and(|e| e.device_local_ids.keys().any(|other| other != cid))
                || cloud
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .is_some_and(|cl| {
                        post_aliases.assets.values().any(|e| {
                            e.cloud_id.as_deref() == Some(cl)
                                && e.device_local_ids.keys().any(|other| other != cid)
                        })
                    });
            if still_held_by_other {
                // Release any active lease/wait held by the removing device only.
                if matches!(
                    wanted.assets.get(&canonical),
                    Some(
                        WantedAssetStatus::Leased { cid: holder, .. }
                            | WantedAssetStatus::IcloudWaiting { cid: holder, .. }
                    ) if holder == cid
                ) {
                    wanted.remove(&canonical);
                    wanted_dirty = true;
                }
                if wanted.clear_not_present_for_device(&canonical, cid) {
                    wanted_dirty = true;
                }
                if let Some(waits) = wanted.icloud_waits.get_mut(&canonical) {
                    if waits.remove(cid).is_some() {
                        wanted_dirty = true;
                    }
                    if waits.is_empty() {
                        wanted.icloud_waits.remove(&canonical);
                    }
                }
                continue;
            }
            let target = if wanted.assets.contains_key(&canonical) {
                canonical
            } else if !canonical.starts_with("dev:")
                && !post_aliases.assets.contains_key(&rid)
                && wanted.assets.contains_key(&rid)
            {
                rid
            } else {
                canonical
            };
            if let Some(WantedAssetStatus::Received { receipt, .. }) = wanted.assets.get(&target) {
                crate::raw::cancel_revision(journal, &target, receipt, "selection_changed")?;
            }
            if !matches!(
                wanted.assets.get(&target),
                Some(
                    WantedAssetStatus::Landed { .. }
                        | WantedAssetStatus::NoiseDropped { .. }
                        | WantedAssetStatus::OthersNoFaceMatch { .. }
                        | WantedAssetStatus::Gone { .. }
                )
            ) {
                wanted.set(target, WantedAssetStatus::Gone { at: now.clone() });
                wanted_dirty = true;
            }
        }
        if wanted_dirty {
            save_wanted_state(journal, &wanted)?;
        }
    }

    Ok(())
}

/// Update paired device status (capability check-in, access state, iCloud waiting count, scan pause).
///
/// When `source_enabled == Some(false)`, this records the paired iPhone/iPad as
/// photos-capable without creating the `config/photos-library/` holding area or
/// raising access attention before the owner turns Photos on.
#[allow(clippy::too_many_arguments)]
pub fn update_device_status(
    journal: &Path,
    cid: &str,
    device_name: Option<&str>,
    device_kind: Option<&str>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
    scan_paused: Option<bool>,
    source_enabled: Option<bool>,
) -> Result<(), String> {
    let _ = record_capable_device(journal, cid, device_name, device_kind)?;
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());

    if source_enabled == Some(false) {
        if !holding_root(journal).is_dir() {
            return Ok(());
        }
        let _lock = lock_holding(journal)?;
        let mut devices = load_devices(journal)?;
        if let Some(dev) = devices.devices.get_mut(cid) {
            if let Some(n) = device_name
                && !n.trim().is_empty()
            {
                dev.name = n.to_owned();
            }
            if let Some(k) = device_kind
                && !k.trim().is_empty()
            {
                dev.kind = k.to_owned();
            }
            dev.connected = true;
            dev.last_seen_at = Some(now);
            if let Some(acc) = access_state {
                dev.access_state = acc.to_owned();
            }
            if let Some(cnt) = icloud_waiting_count {
                dev.icloud_waiting_count = cnt;
            }
            save_devices(journal, &devices)?;
        }
        return Ok(());
    }

    let _lock = lock_holding(journal)?;
    if journal.join(TURNED_OFF_MARKER_REL).is_file() {
        return Ok(());
    }
    let _ = ensure_holding_dirs(journal)?;
    let mut devices = load_devices(journal)?;
    let dev = devices.devices.entry(cid.to_owned()).or_default();
    dev.cid = cid.to_owned();
    if let Some(n) = device_name
        && !n.trim().is_empty()
    {
        dev.name = n.to_owned();
    }
    if let Some(k) = device_kind
        && !k.trim().is_empty()
    {
        dev.kind = k.to_owned();
    } else if dev.kind.is_empty() {
        dev.kind = "iphone".to_owned();
    }
    dev.connected = true;
    dev.last_seen_at = Some(now.clone());
    if let Some(acc) = access_state {
        dev.access_state = acc.to_owned();
        // Keep smart-album contract failure sticky on this device until a clean scan succeeds.
        if dev.attention_reason.as_deref() != Some("smart_album_contract_failed") {
            dev.attention_reason = attention_for_access(acc);
            dev.attention_detail = None;
        }
    }
    if let Some(cnt) = icloud_waiting_count {
        dev.icloud_waiting_count = cnt;
    }
    save_devices(journal, &devices)?;

    let mut state = load_holding_state(journal)?;
    let other_mode = other_device_valid_scan_mode(journal, cid, &state, &devices)?;
    let defer_scan_paused = other_mode.is_some_and(|om| {
        devices.devices.get(cid).is_some_and(|dev| {
            dev.last_scan_at.is_none()
                || (!is_mac_client(None, None, Some(dev))
                    && dev.max_smart_album_mode.is_some_and(|dm| om > dm))
        })
    });
    if !defer_scan_paused && let Some(sp) = scan_paused {
        state.scan_paused = sp;
    }
    // Recompute top-level attention when an access state arrives without wiping a sibling's
    // warning when another device checks in as `authorized`, preserving any legacy global
    // `smart_album_contract_failed` if no device record carries it yet.
    if access_state.is_some()
        && (state.attention_reason.as_deref() != Some("smart_album_contract_failed")
            || any_device_has_attention(&devices))
    {
        recompute_top_attention(journal, &mut state, &devices);
    }
    state.updated_at = Some(now);
    save_holding_state(journal, &state)?;
    Ok(())
}

pub(crate) fn attention_for_access(access_state: &str) -> Option<String> {
    match access_state {
        "limited" => Some("access_limited".to_owned()),
        "denied" | "restricted" => Some("access_off".to_owned()),
        _ => None,
    }
}

/// Resolve a `RangeSpec` into `(canonical_key, range_start_at_utc, range_end_at_utc)`.
pub(crate) fn resolve_range_bounds(
    spec: &RangeSpec,
    now: Timestamp,
) -> Result<(String, Option<String>, Option<String>), String> {
    match spec {
        RangeSpec::Preset(raw) => {
            let key = raw.trim().to_ascii_lowercase();
            let start = match key.as_str() {
                "30d" => Some(
                    now.checked_sub(SignedDuration::from_hours(30 * 24))
                        .unwrap_or(Timestamp::UNIX_EPOCH),
                ),
                "6m" => Some(
                    now.checked_sub(SignedDuration::from_hours(183 * 24))
                        .unwrap_or(Timestamp::UNIX_EPOCH),
                ),
                "1y" => Some(
                    now.checked_sub(SignedDuration::from_hours(365 * 24))
                        .unwrap_or(Timestamp::UNIX_EPOCH),
                ),
                "all" => None,
                "none" => Some(now),
                _ => return Err(format!("unsupported range preset: {raw}")),
            };
            Ok((key, start.map(solstone_core_time::utc_rfc3339), None))
        }
        RangeSpec::Custom { since, until } => {
            let start_ts = parse_date_or_rfc3339(since, false)
                .ok_or_else(|| format!("invalid range start: {since}"))?;
            let end_ts = match until.as_deref() {
                Some(u) => Some(
                    parse_date_or_rfc3339(u, true)
                        .ok_or_else(|| format!("invalid range end: {u}"))?,
                ),
                None => None,
            };
            Ok((
                spec.canonical_key(),
                Some(solstone_core_time::utc_rfc3339(start_ts)),
                end_ts.map(solstone_core_time::utc_rfc3339),
            ))
        }
    }
}

fn parse_date_or_rfc3339(raw: &str, end_of_day: bool) -> Option<Timestamp> {
    let trimmed = raw.trim();
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Some(ts);
    }
    if let Ok(z) = solstone_core_time::parse_rfc3339(trimmed) {
        return Some(z.timestamp());
    }
    if let Ok(date) = trimmed.parse::<jiff::civil::Date>() {
        let dt = if end_of_day {
            date.at(23, 59, 59, 0)
        } else {
            date.at(0, 0, 0, 0)
        };
        return jiff::tz::Offset::UTC.to_timestamp(dt).ok();
    }
    None
}

/// Save the owner's initial range choice and publish the wanted list.
pub fn choose_range(journal: &Path, spec: &RangeSpec) -> Result<PhotosDashboardState, String> {
    choose_range_with_live_seen(journal, spec, None)
}

/// Save the owner's initial range choice and return the dashboard snapshot once,
/// using optional live in-process link presence.
pub fn choose_range_with_live_seen(
    journal: &Path,
    spec: &RangeSpec,
    live_seen: Option<&BTreeMap<String, String>>,
) -> Result<PhotosDashboardState, String> {
    if !holding_root(journal).is_dir() {
        return Err(if journal.join(TURNED_OFF_MARKER_REL).is_file() {
            PHOTOS_TURNED_OFF.to_owned()
        } else {
            PHOTOS_NOT_SET_UP.to_owned()
        });
    }
    let _lock = lock_enabled_holding(journal)?;
    if !holding_root(journal).is_dir() {
        return Err(PHOTOS_NOT_SET_UP.to_owned());
    }
    let now = Timestamp::now();
    let (key, start_at, end_at) = resolve_range_bounds(spec, now)?;
    let mut state = load_holding_state(journal)?;
    if state.scan_active || !state.scan_complete {
        return Err(PHOTOS_SCAN_INCOMPLETE.to_owned());
    }
    if let Some(saved) = state.chosen_range.as_deref() {
        if saved != key {
            return Err(CHOICE_ALREADY_SAVED.to_owned());
        }
        drop(_lock);
        return dashboard_state_at(journal, live_seen, now);
    }
    state.chosen_range = Some(key);
    state.range_start_at = start_at;
    state.range_end_at = end_at;
    state.chosen_at = Some(solstone_core_time::utc_rfc3339(now));
    state.paused = false;
    state.updated_at = Some(solstone_core_time::utc_rfc3339(now));
    save_holding_state(journal, &state)?;
    drop(_lock);
    dashboard_state_at(journal, live_seen, now)
}

/// Widen the owner's lookback range without re-requesting already-received photos.
pub fn widen_range(journal: &Path, spec: &RangeSpec) -> Result<PhotosDashboardState, String> {
    widen_range_with_live_seen(journal, spec, None)
}

/// Widen the owner's lookback range and return the dashboard snapshot once.
pub fn widen_range_with_live_seen(
    journal: &Path,
    spec: &RangeSpec,
    live_seen: Option<&BTreeMap<String, String>>,
) -> Result<PhotosDashboardState, String> {
    if !holding_root(journal).is_dir() {
        return Err(if journal.join(TURNED_OFF_MARKER_REL).is_file() {
            PHOTOS_TURNED_OFF.to_owned()
        } else {
            PHOTOS_NOT_SET_UP.to_owned()
        });
    }
    let _lock = lock_enabled_holding(journal)?;
    if !holding_root(journal).is_dir() {
        return Err(PHOTOS_NOT_SET_UP.to_owned());
    }
    let now = Timestamp::now();
    let (key, new_start_at, new_end_at) = resolve_range_bounds(spec, now)?;
    let mut state = load_holding_state(journal)?;
    if state.scan_active || !state.scan_complete {
        return Err(PHOTOS_SCAN_INCOMPLETE.to_owned());
    }
    if state.chosen_range.is_none() {
        return Err(PHOTOS_NO_CHOSEN_RANGE.to_owned());
    }
    // Only move range_start_at earlier (or to None for "all").
    let effective_start = match (&state.range_start_at, &new_start_at) {
        (_, None) => None,
        (None, Some(_)) => None,
        (Some(cur), Some(cand)) => {
            if parse_utc_ts(Some(cand)) < parse_utc_ts(Some(cur)) {
                Some(cand.clone())
            } else {
                Some(cur.clone())
            }
        }
    };
    state.chosen_range = Some(key);
    state.range_start_at = effective_start;
    if new_end_at.is_some() {
        state.range_end_at = new_end_at;
    }
    if state.chosen_at.is_none() {
        state.chosen_at = Some(solstone_core_time::utc_rfc3339(now));
    }
    state.paused = false;
    state.updated_at = Some(solstone_core_time::utc_rfc3339(now));
    save_holding_state(journal, &state)?;
    drop(_lock);
    dashboard_state_at(journal, live_seen, now)
}

/// Pause source arrival (stops asking paired devices for 512 px copies and new photos).
pub fn set_paused(journal: &Path, paused: bool) -> Result<PhotosDashboardState, String> {
    set_paused_with_live_seen(journal, paused, None)
}

/// Pause or resume source arrival and return the dashboard snapshot once.
pub fn set_paused_with_live_seen(
    journal: &Path,
    paused: bool,
    live_seen: Option<&BTreeMap<String, String>>,
) -> Result<PhotosDashboardState, String> {
    if !holding_root(journal).is_dir() {
        return Err(if journal.join(TURNED_OFF_MARKER_REL).is_file() {
            PHOTOS_TURNED_OFF.to_owned()
        } else {
            PHOTOS_NOT_SET_UP.to_owned()
        });
    }
    let _lock = lock_enabled_holding(journal)?;
    if !holding_root(journal).is_dir() {
        return Err(PHOTOS_NOT_SET_UP.to_owned());
    }
    let now = Timestamp::now();
    let mut state = load_holding_state(journal)?;
    if state.chosen_range.is_none() {
        return Err(PHOTOS_NO_CHOSEN_RANGE.to_owned());
    }
    state.paused = paused;
    state.updated_at = Some(solstone_core_time::utc_rfc3339(now));
    save_holding_state(journal, &state)?;
    drop(_lock);
    dashboard_state_at(journal, live_seen, now)
}

/// Turn off the Photos Library source and delete the private holding area
/// (`config/photos-library/`). Landed `chronicle/` photos and durable
/// `config/photos/received/` suppression stay untouched.
pub fn turn_off(journal: &Path) -> Result<PhotosDashboardState, String> {
    turn_off_with_live_seen(journal, None)
}

/// Turn off the Photos Library source and return the dashboard snapshot once.
pub fn turn_off_with_live_seen(
    journal: &Path,
    live_seen: Option<&BTreeMap<String, String>>,
) -> Result<PhotosDashboardState, String> {
    let root = holding_root(journal);
    if !root.is_dir() {
        return Err(if journal.join(TURNED_OFF_MARKER_REL).is_file() {
            PHOTOS_TURNED_OFF.to_owned()
        } else {
            PHOTOS_NOT_SET_UP.to_owned()
        });
    }
    let lock = lock_holding(journal)?;
    if !root.is_dir() {
        return Err(if journal.join(TURNED_OFF_MARKER_REL).is_file() {
            PHOTOS_TURNED_OFF.to_owned()
        } else {
            PHOTOS_NOT_SET_UP.to_owned()
        });
    }
    crate::raw::cancel_pending(journal)?;
    if root.exists() {
        fs::remove_dir_all(&root).map_err(|e| format!("remove holding area: {e}"))?;
    }
    invalidate_decisions_cache(journal);
    let marker = journal.join(TURNED_OFF_MARKER_REL);
    let now = Timestamp::now();
    let now_iso = solstone_core_time::utc_rfc3339(now);
    write_json_private(&marker, &serde_json::json!({ "turned_off_at": now_iso }))?;
    drop(lock);
    dashboard_state_at(journal, live_seen, now)
}

/// Whether a capture timestamp falls within `[start_ts, end_ts]` bounds.
pub(crate) fn decision_in_window_ts(
    captured_ts: f64,
    start_ts: Option<f64>,
    end_ts: Option<f64>,
) -> bool {
    if let Some(s) = start_ts
        && captured_ts < s
    {
        return false;
    }
    if let Some(e) = end_ts
        && captured_ts > e
    {
        return false;
    }
    true
}

/// Whether the journal can currently run face matching for the others'-photos rung.
pub fn can_run_others_face_check(journal: &Path) -> bool {
    if !faceprints::photo_faces_active(journal).unwrap_or(false) {
        return false;
    }
    faceprints::photo_match::load_meeting_face_index(journal)
        .map(|idx| !idx.is_empty())
        .unwrap_or(false)
}

/// [`can_run_others_face_check`] without waiting for the entity trust lock.
/// A busy roster offers no conditional photos on this page; the next one asks again.
pub(crate) fn others_face_check_ready_now(journal: &Path) -> bool {
    use faceprints::photo_match::{IndexLoadError, try_load_meeting_face_index};
    if !faceprints::photo_faces_active(journal).unwrap_or(false) {
        return false;
    }
    match try_load_meeting_face_index(journal, Duration::ZERO) {
        Ok(index) => !index.is_empty(),
        Err(IndexLoadError::Busy) => {
            log::warn!(
                "photos_lease_trust_busy: entity trust is busy; this page offers no others' photos"
            );
            false
        }
        Err(IndexLoadError::Failed(_)) => false,
    }
}

fn active_holders_for_asset(
    aliases: Option<&AssetAliasesFile>,
    devices: &DevicesFile,
    authorized: Option<&BTreeSet<String>>,
    canonical_id: &str,
) -> BTreeSet<String> {
    if let Some(entry) = aliases.and_then(|a| a.assets.get(canonical_id)) {
        let holders: BTreeSet<String> = entry
            .device_local_ids
            .keys()
            .filter(|c| {
                c.as_str() != LEGACY_FLAT_OWNER_CID && is_client_authorized(authorized, c.as_str())
            })
            .cloned()
            .collect();
        if !holders.is_empty() {
            return holders;
        }
    }
    devices
        .devices
        .values()
        .filter(|d| d.last_scan_at.is_some() && is_client_authorized(authorized, &d.cid))
        .map(|d| d.cid.clone())
        .collect()
}

fn asset_can_report_gone(
    aliases: Option<&AssetAliasesFile>,
    devices: &DevicesFile,
    authorized: Option<&BTreeSet<String>>,
    canonical_id: &str,
    cid: &str,
) -> bool {
    let holders = active_holders_for_asset(aliases, devices, authorized, canonical_id);
    holders.len() == 1 && holders.contains(cid)
}

fn icloud_backoff_delay_secs(attempts: u32, all_holders_waiting: bool) -> i64 {
    if !all_holders_waiting || attempts <= 1 {
        return DEFAULT_LEASE_SECONDS;
    }
    let idx = (attempts.saturating_sub(1) as usize).min(ICLOUD_BACKOFF_SECS.len() - 1);
    ICLOUD_BACKOFF_SECS[idx]
}

// Rank breaks equal attempt times in cached capture order.
fn retain_oldest_retries(retries: &mut Vec<(Timestamp, usize)>, slots: usize) {
    if retries.len() > slots {
        retries.select_nth_unstable(slots);
        retries.truncate(slots);
    }
}

/// Lease untried photos newest-first, then retry earlier requests oldest-attempt-first.
///
/// Guarantees:
/// - Nothing is leased before the owner chooses a range, while paused, or while
///   `cid` itself needs attention (a sibling device's attention does not halt a
///   healthy scanned peer).
/// - Scanned devices receive only canonical assets they hold an alias for (emitting
///   that device's own `local_id` in `WantedItem.asset_id`), while unscanned peers
///   may still assist via `cloud_id` unless recorded in `not_present_on`.
/// - Assets already in `config/photos/received/` (live OR owner-trashed) are
///   never asked for again.
/// - One device answers each ask via a 5-minute lease that automatically expires
///   if the device goes offline.
pub fn lease_wanted(
    journal: &Path,
    cid: &str,
    limit: usize,
    lease_seconds: Option<i64>,
) -> Result<WantedResponse, String> {
    lease_wanted_at(journal, cid, limit, lease_seconds, Timestamp::now())
}

pub(crate) fn lease_wanted_at(
    journal: &Path,
    cid: &str,
    limit: usize,
    lease_seconds: Option<i64>,
    now: Timestamp,
) -> Result<WantedResponse, String> {
    // Check meeting face availability outside `.photos-library.lock` so we never
    // nest `.entity-trust.lock` inside `.photos-library.lock`, and never wait for it.
    let pre_state = load_holding_state(journal).ok();
    let pre_devices = load_devices(journal).ok();
    let others_enabled = if pre_state.as_ref().is_some_and(|s| {
        !s.paused
            && !scan_blocks_device(s, Some(cid))
            && s.chosen_range.is_some()
            && pre_devices
                .as_ref()
                .map_or(s.attention_reason.is_none(), |d| {
                    !device_attention_blocks(s, d, Some(cid))
                })
    }) {
        others_face_check_ready_now(journal)
    } else {
        false
    };

    let _lock = lock_holding(journal)?;
    let now_iso = solstone_core_time::utc_rfc3339(now);
    let mut devices = load_devices(journal)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.clone());
        save_devices(journal, &devices)?;
    }

    let state = load_holding_state(journal)?;
    let range = state.chosen_range.clone();

    if state.paused
        || scan_blocks_device(&state, Some(cid))
        || device_attention_blocks(&state, &devices, Some(cid))
        || range.is_none()
    {
        return Ok(WantedResponse {
            device_remaining: None,
            remaining_asset_ids: None,
            // Phones that read this field keep it; the journal never backs off a receipt.
            backpressured: false,
            paused: state.paused,
            range,
            wanted: Vec::new(),
            remaining: 0,
        });
    }

    let start_ts = state
        .range_start_at
        .as_deref()
        .map(|s| parse_utc_ts(Some(s)));
    let end_ts = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));
    let cached = load_cached_decisions(journal)?;
    let aliases = load_aliases(journal)?;
    let authorized = read_authorized_client_cids(journal);
    let cid_has_scan = has_committed_device_scan(journal, cid, &state, &devices);
    let mut wanted_state = load_wanted_state(journal)?;
    reconcile_selection(journal, &mut wanted_state)?;
    let face_setting = faceprints::photo_faces_active(journal)?;
    let mut received = ReceivedLedgerSnapshot::load(journal)
        .map_err(|e| format!("failed reading photos received ledger: {e}"))?;

    let lease_secs = lease_seconds.unwrap_or(DEFAULT_LEASE_SECONDS).max(30);
    let expires_iso = solstone_core_time::utc_rfc3339(
        now.checked_add(SignedDuration::from_secs(lease_secs))
            .unwrap_or(now),
    );
    // A backup can retain the reservation without the process-only pixels.
    // Reconcile the outstanding set once per lease, outside the upload hot path.
    let mut reclaimed = false;
    let mut withdrawn = 0usize;
    for asset in wanted_state.pending_assets.clone() {
        if !face_setting
            && let Some(WantedAssetStatus::Received {
                receipt,
                conditional: true,
                ..
            }) = wanted_state.assets.get(&asset)
        {
            if withdrawn < FACE_WITHDRAWALS_PER_LEASE {
                crate::raw::cancel_revision(journal, &asset, receipt, "face_check_off")?;
                crate::raw::record_face_withdrawal(&mut wanted_state, &asset);
                withdrawn += 1;
                reclaimed = true;
            }
            continue;
        }
        if let Some(WantedAssetStatus::Received { receipt, .. }) = wanted_state.assets.get(&asset)
            && !crate::raw::raw_committed(journal, receipt)
            && !crate::raw::removed_by_owner(journal, receipt)
        {
            crate::raw::cancel_revision(journal, &asset, receipt, "copy_missing")?;
            wanted_state.remove(&asset);
            reclaimed = true;
        }
    }
    let take_n = limit.clamp(1, MAX_WANTED_LIMIT);

    // `cached.wanted_order` is already filtered to Keep/StageOthersFaceCheck and
    // sorted newest-first (deterministic tie-break by id).
    let wire_identity = |d: &CompactDecision| {
        let alias_entry = aliases.as_ref().and_then(|a| a.assets.get(&d.id));
        let is_foreign_cloud_peer = if let Some(entry) = alias_entry
            && !entry.device_local_ids.is_empty()
        {
            let caller_owns = entry.device_local_ids.contains_key(cid)
                || entry.device_local_ids.contains_key(LEGACY_FLAT_OWNER_CID);
            let owner_is_synthetic = authorized
                .as_ref()
                .is_some_and(|auth| !entry.device_local_ids.keys().any(|o| auth.contains(o)));
            !caller_owns && !owner_is_synthetic
        } else if let Some(legacy_owner) = state.last_valid_scan_cid.as_deref()
            && legacy_owner != cid
        {
            let owner_is_synthetic = authorized
                .as_ref()
                .is_some_and(|auth| !auth.contains(legacy_owner));
            !owner_is_synthetic
        } else {
            false
        };
        let wire_asset_id = if is_foreign_cloud_peer
            && let Some(cl) = d
                .cloud_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        {
            // Never hand a foreign device's raw `localIdentifier` to an unscanned peer;
            // an opaque `cloud:<sha256>` handle forces even released Apple clients
            // straight through to `PHPhotoLibrary` cloud-ID mapping.
            cloud_peer_wire_id(cl)
        } else {
            alias_entry
                .and_then(|e| e.device_local_ids.get(cid))
                .cloned()
                .unwrap_or_else(|| d.id.clone())
        };
        (wire_asset_id, is_foreign_cloud_peer)
    };
    let mut total_candidates = 0usize;
    let mut device_total = 0usize;
    let mut device_items = Vec::new();
    let mut leased = Vec::with_capacity(take_n);
    let mut retries = Vec::new();
    for (rank, &idx) in cached.wanted_order.iter().enumerate() {
        let d = &cached.all[idx];
        if !decision_in_window_ts(d.captured_ts, start_ts, end_ts) {
            continue;
        }
        if d.decision == DecisionKind::StageOthersFaceCheck && !(others_enabled && face_setting) {
            continue;
        }
        // D4/D5: Never re-ask a device that already reported this asset missing, and
        // for a device with its own committed scan only lease assets present in its alias map.
        if wanted_state
            .not_present_on
            .get(&d.id)
            .is_some_and(|set| set.contains(cid))
        {
            continue;
        }
        let alias_entry = aliases.as_ref().and_then(|a| a.assets.get(&d.id));
        let foreign_owner = if let Some(entry) = alias_entry
            && !entry.device_local_ids.is_empty()
        {
            let caller_owns = entry.device_local_ids.contains_key(cid)
                || entry.device_local_ids.contains_key(LEGACY_FLAT_OWNER_CID);
            let owner_is_synthetic = authorized
                .as_ref()
                .is_some_and(|auth| !entry.device_local_ids.keys().any(|o| auth.contains(o)));
            !caller_owns && !owner_is_synthetic
        } else if let Some(legacy_owner) = state.last_valid_scan_cid.as_deref()
            && legacy_owner != cid
        {
            // Upgraded pre-M1 flat holding area before any rebuild (no `aliases.json` yet):
            // attribute flat decisions to `last_valid_scan_cid` so an unscanned peer never
            // leases the legacy owner's local-only (`cloud_id: None`) identifiers.
            let owner_is_synthetic = authorized
                .as_ref()
                .is_some_and(|auth| !auth.contains(legacy_owner));
            !owner_is_synthetic
        } else {
            false
        };
        if foreign_owner {
            let has_shared_cloud = d.cloud_id.as_deref().is_some_and(|s| !s.trim().is_empty());
            if cid_has_scan || !has_shared_cloud {
                continue;
            }
        }
        // Fail-closed durable suppression check (survives trash erase & turn-off),
        // applying the unified device-scoped identity rule for scanned devices.
        let caller_local =
            alias_entry.and_then(|e| e.device_local_ids.get(cid).map(String::as_str));
        let suppressed_receipt = if cid_has_scan {
            received.lookup_for_device(
                cid,
                &d.id,
                caller_local,
                d.cloud_id.as_deref(),
                state.had_unpaired_scanner,
            )
        } else {
            received.lookup(&d.id, d.cloud_id.as_deref())
        };
        if suppressed_receipt
            .map_err(|e| format!("failed reading photos received ledger: {e}"))?
            .is_some()
        {
            continue;
        }
        let status_opt = wanted_state.status(&d.id, d.cloud_id.as_deref());
        let leased_elsewhere = matches!(status_opt, Some(WantedAssetStatus::Leased {
            cid: holder, expires_at, ..
        }) if holder != cid && expires_at.parse::<Timestamp>().is_ok_and(|end| end > now));
        if !leased_elsewhere
            && !matches!(
                status_opt,
                Some(
                    WantedAssetStatus::NoiseDropped { .. }
                        | WantedAssetStatus::OthersNoFaceMatch { .. }
                        | WantedAssetStatus::Gone { .. }
                        | WantedAssetStatus::Received { .. }
                )
            )
        {
            device_total += 1;
            if device_items.len() < 128 {
                device_items.push(d);
            }
        }
        let mut last_attempt = match status_opt {
            Some(
                WantedAssetStatus::NoiseDropped { .. }
                | WantedAssetStatus::OthersNoFaceMatch { .. }
                | WantedAssetStatus::Gone { .. },
            ) => continue,
            Some(WantedAssetStatus::Landed { .. }) => {
                if let Some(receipt) = received.local_receipt(&d.id).map_err(|e| e.to_string())? {
                    crate::raw::retire_unavailable_keep(journal, &d.id, &receipt)?;
                }
                None
            }
            Some(WantedAssetStatus::Received { .. }) => continue,
            Some(WantedAssetStatus::Leased {
                leased_at,
                expires_at,
                ..
            }) => {
                if expires_at.parse::<Timestamp>().is_ok_and(|end| end > now) {
                    total_candidates += 1;
                    continue;
                }
                Some(leased_at.parse::<Timestamp>().unwrap_or(Timestamp::MIN))
            }
            Some(WantedAssetStatus::IcloudWaiting {
                cid: waiting_cid,
                at,
            }) => {
                let attempted = at.parse::<Timestamp>().unwrap_or(Timestamp::MIN);
                if waiting_cid == cid
                    && now.duration_since(attempted) < SignedDuration::from_secs(lease_secs)
                {
                    total_candidates += 1;
                    continue;
                }
                Some(attempted)
            }
            None => None,
        };
        // Enforce per-device multi-device exponential backoff (`icloud_waits`) unless the
        // legacy `IcloudWaiting` timestamp on this same device was explicitly backdated.
        if let Some(wait) = wanted_state
            .icloud_waits
            .get(&d.id)
            .and_then(|map| map.get(cid))
            && let Ok(wait_at) = wait.at.parse::<Timestamp>()
        {
            let manually_backdated = matches!(
                status_opt,
                Some(WantedAssetStatus::IcloudWaiting { cid: wcid, at })
                    if wcid == cid
                        && at.parse::<Timestamp>().is_ok_and(|ts| ts < wait_at)
            );
            if !manually_backdated {
                let waiting = if wait.attempts <= 1 {
                    now.duration_since(wait_at) < SignedDuration::from_secs(lease_secs)
                } else {
                    wait.wait_until
                        .parse::<Timestamp>()
                        .is_ok_and(|until| until > now)
                };
                if waiting {
                    total_candidates += 1;
                    continue;
                }
                last_attempt = Some(last_attempt.map_or(wait_at, |prev| prev.max(wait_at)));
            }
        }
        total_candidates += 1;
        if leased.len() == take_n {
            continue;
        }
        if let Some(at) = last_attempt {
            retries.push((at, rank));
        } else {
            leased.push(d);
        }
    }

    let retry_slots = take_n - leased.len();
    if retry_slots > 0 {
        retain_oldest_retries(&mut retries, retry_slots);
        retries.sort_unstable();
        leased.extend(
            retries
                .into_iter()
                .map(|(_, rank)| &cached.all[cached.wanted_order[rank]]),
        );
    }

    let mut out_items = Vec::with_capacity(leased.len());
    for d in leased {
        wanted_state.set(
            d.id.clone(),
            WantedAssetStatus::Leased {
                cid: cid.to_owned(),
                leased_at: now_iso.clone(),
                expires_at: expires_iso.clone(),
            },
        );
        let (wire_asset_id, is_foreign_cloud_peer) = wire_identity(d);
        let can_report = !is_foreign_cloud_peer
            && asset_can_report_gone(aliases.as_ref(), &devices, authorized.as_ref(), &d.id, cid);
        out_items.push(WantedItem {
            asset_id: wire_asset_id,
            can_report_gone: can_report,
            cloud_id: d.cloud_id.clone(),
            max_edge: 512,
            captured_at: d.captured_at.clone(),
            reason_kind: match d.decision {
                DecisionKind::StageOthersFaceCheck => "others_face_check".to_owned(),
                _ => "keep".to_owned(),
            },
        });
    }
    if reclaimed || !out_items.is_empty() {
        save_wanted_state(journal, &wanted_state)?;
    }

    let remaining_asset_ids = (device_items.len() == device_total).then(|| {
        let page: BTreeSet<_> = out_items.iter().map(|item| &item.asset_id).collect();
        device_items
            .into_iter()
            .map(|d| wire_identity(d).0)
            .filter(|id| !page.contains(id))
            .collect()
    });
    let mut reply = WantedResponse {
        device_remaining: Some(device_total.saturating_sub(out_items.len())),
        remaining_asset_ids,
        // Phones that read this field keep it; the journal never backs off a receipt.
        backpressured: false,
        paused: false,
        range,
        remaining: total_candidates.saturating_sub(out_items.len()),
        wanted: out_items,
    };
    // Older clients read at most 64 KiB, even when they ignore the extra fields.
    if (reply.remaining_asset_ids.is_some() || !reply.wanted.is_empty())
        && serde_json::to_vec(&reply).map_err(|e| e.to_string())?.len() > 65_536
    {
        reply.remaining_asset_ids = None;
        reply.device_remaining = None;
    }
    Ok(reply)
}

/// Record that a wanted asset has left the device library (`"gone"`) or is
/// waiting on iCloud download (`"icloud_waiting"`).
pub fn mark_wanted_non_copy(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    status: &str,
) -> Result<&'static str, String> {
    mark_wanted_non_copy_with_cloud_at(journal, cid, asset_id, None, status, Timestamp::now())
}

/// Record a non-copy status (`"gone"` or `"icloud_waiting"`) binding non-owner peer
/// reports strictly to the matching opaque `cloud_id`.
pub fn mark_wanted_non_copy_with_cloud(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    cloud_id: Option<&str>,
    status: &str,
) -> Result<&'static str, String> {
    mark_wanted_non_copy_with_cloud_at(journal, cid, asset_id, cloud_id, status, Timestamp::now())
}

#[allow(dead_code)]
pub(crate) fn mark_wanted_non_copy_at(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    status: &str,
    now_ts: Timestamp,
) -> Result<&'static str, String> {
    mark_wanted_non_copy_with_cloud_at(journal, cid, asset_id, None, status, now_ts)
}

pub(crate) fn mark_wanted_non_copy_with_cloud_at(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    cloud_id: Option<&str>,
    status: &str,
    now_ts: Timestamp,
) -> Result<&'static str, String> {
    if !matches!(status, "gone" | "icloud_waiting") {
        return Err(format!("unsupported non-copy status: {status}"));
    }
    if !holding_root(journal).is_dir() {
        return Ok("deferred");
    }
    let _lock = lock_holding(journal)?;
    let state = load_holding_state(journal)?;
    let mut devices = load_devices(journal)?;
    if state.paused
        || scan_blocks_device(&state, Some(cid))
        || state.chosen_range.is_none()
        || device_attention_blocks(&state, &devices, Some(cid))
    {
        return Ok("deferred");
    }
    let now = solstone_core_time::utc_rfc3339(now_ts);
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now.clone());
        save_devices(journal, &devices)?;
    }
    let aliases = load_aliases(journal)?;
    let authorized = read_authorized_client_cids(journal);
    let mut wanted = load_wanted_state(journal)?;
    let opaque_cloud = cloud_id.map(str::trim).filter(|s| !s.is_empty());
    let is_cloud_handle = asset_id.starts_with("cloud:");
    if is_cloud_handle {
        let Some(cl) = opaque_cloud else {
            return Ok("deferred");
        };
        if cloud_peer_wire_id(cl) != asset_id {
            return Ok("deferred");
        }
    }
    let candidate_canonical = if !is_cloud_handle
        && let Some(can) = aliases
            .as_ref()
            .and_then(|a| a.canonical_for_device_local(cid, asset_id))
    {
        Some(can.to_owned())
    } else if !is_cloud_handle && caller_owns_canonical_local(journal, cid, asset_id) {
        Some(asset_id.to_owned())
    } else if let Some(cl) = opaque_cloud {
        lookup_asset_for_copy_with_alias(journal, Some(cid), asset_id, Some(cl))?
            .map(|(can, _)| can)
    } else {
        None
    };
    let Some(resolved_canonical) = candidate_canonical else {
        return Ok("deferred");
    };
    let lease_key = if matches!(
        wanted.assets.get(&resolved_canonical),
        Some(WantedAssetStatus::Leased { cid: holder, .. }) if holder == cid
    ) {
        resolved_canonical
    } else {
        // A delayed or unbound status must never replace a receipt or a lease held by another device.
        return Ok("deferred");
    };

    let holders =
        active_holders_for_asset(aliases.as_ref(), &devices, authorized.as_ref(), &lease_key);
    let ack = if status == "gone" {
        let is_sole_holder = holders.len() == 1 && holders.contains(cid);
        if is_sole_holder {
            wanted.set(lease_key, WantedAssetStatus::Gone { at: now });
            "gone"
        } else {
            // D5: Release the active lease immediately (no 300 s zombie lease) and mark
            // this device in `not_present_on` so another holder can answer immediately.
            // Promote to global `Gone` once every holding device has reported gone.
            wanted.remove(&lease_key);
            if let Some(waits) = wanted.icloud_waits.get_mut(&lease_key) {
                waits.remove(cid);
                if waits.is_empty() {
                    wanted.icloud_waits.remove(&lease_key);
                }
            }
            let missing_set = wanted.not_present_on.entry(lease_key.clone()).or_default();
            missing_set.insert(cid.to_owned());
            let all_holders_gone =
                !holders.is_empty() && holders.iter().all(|h| missing_set.contains(h));
            if all_holders_gone {
                wanted.set(lease_key, WantedAssetStatus::Gone { at: now });
                "gone"
            } else {
                "deferred"
            }
        }
    } else {
        let missing_set = wanted.not_present_on.get(&lease_key);
        let eligible_holders: Vec<&String> = holders
            .iter()
            .filter(|h| missing_set.is_none_or(|m| !m.contains(*h)))
            .collect();
        let device_waits = wanted.icloud_waits.entry(lease_key.clone()).or_default();
        let next_attempts = device_waits
            .get(cid)
            .map_or(1, |prev| prev.attempts.saturating_add(1));
        let all_holders_waiting = eligible_holders.len() >= 2
            && eligible_holders.iter().all(|h| {
                h.as_str() == cid
                    || device_waits
                        .get(h.as_str())
                        .is_some_and(|w| w.attempts >= 1)
            });
        let delay_secs = icloud_backoff_delay_secs(next_attempts, all_holders_waiting);
        let wait_until = solstone_core_time::utc_rfc3339(
            now_ts
                .checked_add(SignedDuration::from_secs(delay_secs))
                .unwrap_or(now_ts),
        );
        device_waits.insert(
            cid.to_owned(),
            DeviceIcloudWait {
                at: now.clone(),
                wait_until,
                attempts: next_attempts,
            },
        );
        wanted.set(
            lease_key,
            WantedAssetStatus::IcloudWaiting {
                cid: cid.to_owned(),
                at: now,
            },
        );
        "icloud_waiting"
    };
    save_wanted_state(journal, &wanted)?;
    Ok(ack)
}

#[derive(Default)]
struct PresetAccumulator<'a> {
    photos: usize,
    days: HashSet<&'a str>,
    delta_photos: usize,
    delta_days: HashSet<&'a str>,
    earliest_date: Option<&'a str>,
    left_out_reasons: Vec<&'a str>,
}

impl<'a> PresetAccumulator<'a> {
    fn observe(
        &mut self,
        d: &'a CompactDecision,
        wanted_status: Option<&WantedAssetStatus>,
        is_received: bool,
        has_active_choice: bool,
        current_range_is_all: bool,
        current_start_ts: Option<f64>,
    ) {
        if let Some(ld) = d.local_date.as_deref()
            && self.earliest_date.is_none_or(|e| ld < e)
        {
            self.earliest_date = Some(ld);
        }
        match d.decision {
            DecisionKind::Keep => {
                self.photos += 1;
                if let Some(ld) = d.local_date.as_deref() {
                    self.days.insert(ld);
                }
                let already_covered = current_range_is_all
                    || (has_active_choice
                        && current_start_ts.is_some_and(|cs| d.captured_ts >= cs))
                    || is_received;
                if !already_covered {
                    self.delta_photos += 1;
                    if let Some(ld) = d.local_date.as_deref() {
                        self.delta_days.insert(ld);
                    }
                }
                if matches!(wanted_status, Some(WantedAssetStatus::NoiseDropped { .. })) {
                    self.left_out_reasons.push("read_as_noise");
                }
            }
            DecisionKind::StageOthersFaceCheck => {
                if matches!(
                    wanted_status,
                    Some(WantedAssetStatus::OthersNoFaceMatch { reason: None, .. })
                ) {
                    self.left_out_reasons.push("others_no_face_match");
                } else {
                    self.left_out_reasons.push(d.reason.as_str());
                }
            }
            DecisionKind::LeftOut => {
                self.left_out_reasons.push(d.reason.as_str());
            }
        }
    }

    fn finish(self, covered: bool) -> RangeEstimate {
        RangeEstimate {
            photos: self.photos,
            days: self.days.len(),
            thoughts: self.photos,
            delta_photos: if covered { 0 } else { self.delta_photos },
            delta_days: if covered { 0 } else { self.delta_days.len() },
            delta_thoughts: if covered { 0 } else { self.delta_photos },
            covered,
            earliest_date: self.earliest_date.map(str::to_owned),
            left_out: aggregate_left_out_buckets(self.left_out_reasons),
        }
    }
}

pub(crate) fn read_thinking_and_band4(journal: &Path) -> (bool, bool) {
    let policy = solstone_core_system::work_policy::WorkPolicy::read(journal).ok();
    let band4_paused = policy.as_ref().is_some_and(|p| p.backfill_paused);
    let thinking_ready = policy.as_ref().is_some_and(|p| {
        !matches!(
            p.lane,
            solstone_core_system::work_policy::ThinkingLane::Unavailable
        )
    });
    (thinking_ready, band4_paused)
}

pub(crate) fn parse_rfc3339_ts(raw: &str) -> Option<Timestamp> {
    let trimmed = raw.trim();
    trimmed.parse::<Timestamp>().ok().or_else(|| {
        solstone_core_time::parse_rfc3339(trimmed)
            .ok()
            .map(|z| z.timestamp())
    })
}

pub(crate) fn device_is_connected(
    dev: &DeviceState,
    authorized_cids: Option<&BTreeSet<String>>,
    live_seen: Option<&BTreeMap<String, String>>,
    link_last_seen: &BTreeMap<String, String>,
    now: Timestamp,
) -> bool {
    if let Some(auth) = authorized_cids
        && !auth.contains(&dev.cid)
    {
        return false;
    }
    let freshest = [
        live_seen.and_then(|m| m.get(&dev.cid).map(String::as_str)),
        link_last_seen.get(&dev.cid).map(String::as_str),
        dev.last_seen_at.as_deref(),
        dev.last_upload_at.as_deref(),
        dev.last_scan_at.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter_map(parse_rfc3339_ts)
    .max();
    let Some(ts) = freshest else {
        return false;
    };
    let age_ms = now.as_millisecond() - ts.as_millisecond();
    (-DEVICE_FUTURE_CLOCK_DRIFT_MS..DEVICE_CONNECTED_WINDOW_MS).contains(&age_ms)
}

/// Build the complete dashboard state snapshot for `GET /app/sources/photos/api/state`.
pub fn dashboard_state(journal: &Path) -> Result<PhotosDashboardState, String> {
    dashboard_state_at(journal, None, Timestamp::now())
}

/// Build the complete dashboard state snapshot using live in-process link presence.
pub fn dashboard_state_with_live_seen(
    journal: &Path,
    live_seen: &BTreeMap<String, String>,
) -> Result<PhotosDashboardState, String> {
    dashboard_state_at(journal, Some(live_seen), Timestamp::now())
}

/// Build the dashboard state snapshot at an explicit timestamp `now` (deterministic for tests).
pub fn dashboard_state_at(
    journal: &Path,
    live_seen: Option<&BTreeMap<String, String>>,
    now: Timestamp,
) -> Result<PhotosDashboardState, String> {
    dashboard_state_at_with_cache_min(journal, live_seen, now, DASHBOARD_CACHE_MIN_ITEMS)
}

fn dashboard_state_at_with_cache_min(
    journal: &Path,
    live_seen: Option<&BTreeMap<String, String>>,
    now: Timestamp,
    cache_min_items: usize,
) -> Result<PhotosDashboardState, String> {
    let snapshot = || {
        let fp = crate::holding::file_fingerprint(&holding_root(journal).join("state.json"))
            .map_err(|e| e.to_string())?;
        if holding_root(journal)
            .join(APPLE_DELTA)
            .try_exists()
            .map_err(|e| e.to_string())?
        {
            return Err(SCAN_BUSY.to_owned());
        }
        Ok(fp)
    };
    let before = snapshot()?;
    let out = read_dashboard_state_at_with_cache_min(journal, live_seen, now, cache_min_items)?;
    if holding_root(journal)
        .join(APPLE_DELTA)
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Err(SCAN_BUSY.into());
    }
    if snapshot()? != before {
        return Err(SCAN_BUSY.to_owned());
    }
    Ok(out)
}

fn read_dashboard_state_at_with_cache_min(
    journal: &Path,
    live_seen: Option<&BTreeMap<String, String>>,
    now: Timestamp,
    cache_min_items: usize,
) -> Result<PhotosDashboardState, String> {
    let root = holding_root(journal);
    let (thinking_ready, band4_paused) = read_thinking_and_band4(journal);
    let capable_kinds = capable_device_kinds(journal);
    let now_minute = now.as_second().div_euclid(60);
    let cache_key = dashboard_cache_key(journal);

    if !root.is_dir() {
        let generation = dashboard_cache_generation(&cache_key);
        let fp = dashboard_counts_fingerprint(journal, now_minute, false);
        let (live_in_journal, has_apple_receipt) = if let Some(hit) =
            lookup_dashboard_counts(&cache_key, fp, generation)
        {
            (hit.live_in_journal, hit.has_apple_receipt)
        } else {
            let (apple_receipts, _received) =
                crate::collections::scan_received_apple_classification(journal);
            let (live_in_journal, _live_photo_coords) =
                crate::collections::count_apple_live_photos_with_coords(journal, &apple_receipts);
            if !apple_receipts.degraded && live_in_journal >= cache_min_items {
                store_dashboard_counts(
                    cache_key,
                    Arc::new(CachedDashboardCounts {
                        fingerprint: fp,
                        generation,
                        live_in_journal,
                        has_apple_receipt: apple_receipts.has_apple_receipt,
                        chosen_total: 0,
                        arrived: 0,
                        transferred: 0,
                        pending_analysis: 0,
                        in_journal_in_range: 0,
                        moved_to_trash: 0,
                        waiting_on_phone: 0,
                        ranges: BTreeMap::new(),
                        left_out: LeftOutBreakdown::default(),
                    }),
                );
            }
            (live_in_journal, apple_receipts.has_apple_receipt)
        };
        let is_off = live_in_journal > 0
            || has_apple_receipt
            || journal.join(TURNED_OFF_MARKER_REL).is_file();
        return Ok(PhotosDashboardState {
            source: "photos".to_owned(),
            state: if is_off {
                "off".to_owned()
            } else {
                "ready_to_set_up".to_owned()
            },
            substate: if is_off {
                "off".to_owned()
            } else {
                "never_set_up".to_owned()
            },
            attention_reason: None,
            devices: Vec::new(),
            scan: ScanProgressView::default(),
            choice: ChoiceView::default(),
            ranges: BTreeMap::new(),
            left_out: LeftOutBreakdown::default(),
            progress: ProgressView {
                in_journal: live_in_journal,
                ..ProgressView::default()
            },
            band4_paused,
            thinking_ready,
            profile_pics_enabled: false,
            capable_device_kinds: capable_kinds,
        });
    }

    // Only inspect the entity faceprints index once a holding area exists, so
    // visits on unconfigured journals stay strictly read-only with zero locks.
    let profile_pics_enabled = can_run_others_face_check(journal);
    let state = load_holding_state(journal)?;
    let devices_file = load_devices(journal)?;
    let has_active_choice = state.chosen_range.is_some();

    let generation = dashboard_cache_generation(&cache_key);
    let fp = dashboard_counts_fingerprint(journal, now_minute, profile_pics_enabled);

    let counts = if let Some(hit) = lookup_dashboard_counts(&cache_key, fp, generation) {
        hit
    } else {
        // Run independent disk reads concurrently on cold miss.
        let ((apple_receipts, mut received), cached_res, dash_aliases, wanted_res) =
            std::thread::scope(|scope| {
                let h_recv =
                    scope.spawn(|| crate::collections::scan_received_apple_classification(journal));
                let h_dec = scope.spawn(|| load_cached_decisions(journal));
                let h_aliases = scope.spawn(|| load_aliases(journal).ok().flatten());
                let h_wanted = scope.spawn(|| load_wanted_state(journal));
                (
                    h_recv.join().expect("received classification thread"),
                    h_dec.join().expect("decisions load thread"),
                    h_aliases.join().expect("aliases load thread"),
                    h_wanted.join().expect("wanted state thread"),
                )
            });
        let cached = cached_res?;
        let wanted = wanted_res?;
        let (live_in_journal, live_photo_coords) =
            crate::collections::count_apple_live_photos_with_coords(journal, &apple_receipts);
        received.seed_live_photos(&live_photo_coords);

        let current_range_is_all = state.chosen_range.as_deref() == Some("all");
        let current_start_ts = state
            .range_start_at
            .as_deref()
            .map(|s| parse_utc_ts(Some(s)));
        let current_end_ts = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));

        // Single pass across cached decisions for all 4 standard presets + active range.
        const PRESETS: [&str; 4] = ["30d", "6m", "1y", "all"];
        let mut preset_bounds = [None; 4];
        for (idx, preset) in PRESETS.iter().enumerate() {
            let (_, bound_iso, _) =
                resolve_range_bounds(&RangeSpec::Preset((*preset).to_owned()), now)?;
            preset_bounds[idx] = bound_iso.as_deref().map(|s| parse_utc_ts(Some(s)));
        }
        let mut preset_accs = [
            PresetAccumulator::default(),
            PresetAccumulator::default(),
            PresetAccumulator::default(),
            PresetAccumulator::default(),
        ];

        let mut chosen_total = 0usize;
        let mut arrived = 0usize;
        let mut transferred = 0usize;
        let mut pending_analysis = 0usize;
        let mut in_journal_in_range = 0usize;
        let mut moved_to_trash = 0usize;
        let mut waiting_on_phone = 0usize;
        let mut active_left_out_reasons: Vec<&str> = Vec::new();

        let mut seen_cloud = HashSet::new();
        for d in &cached.all {
            if d.decision != DecisionKind::LeftOut
                && d.cloud_id
                    .as_ref()
                    .is_some_and(|cloud| !seen_cloud.insert(cloud))
            {
                continue;
            }
            let wanted_status = wanted.status(&d.id, d.cloud_id.as_deref());
            let receipt: Option<PhotoReceipt> =
                if !received.is_empty() && d.decision != DecisionKind::LeftOut {
                    if let Some(entry) = dash_aliases.as_ref().and_then(|a| a.assets.get(&d.id))
                        && !entry.device_local_ids.is_empty()
                    {
                        let mut found = None;
                        for (dev_cid, loc_id) in &entry.device_local_ids {
                            if let Some(r) = received
                                .lookup_for_device(
                                    dev_cid,
                                    &d.id,
                                    Some(loc_id.as_str()),
                                    d.cloud_id.as_deref(),
                                    state.had_unpaired_scanner,
                                )
                                .ok()
                                .flatten()
                            {
                                found = Some(r);
                                break;
                            }
                        }
                        found
                    } else {
                        received.lookup(&d.id, d.cloud_id.as_deref()).ok().flatten()
                    }
                } else {
                    None
                };
            let is_received = receipt.is_some();

            for (idx, acc) in preset_accs.iter_mut().enumerate() {
                if decision_in_window_ts(d.captured_ts, preset_bounds[idx], None) {
                    acc.observe(
                        d,
                        wanted_status,
                        is_received,
                        has_active_choice,
                        current_range_is_all,
                        current_start_ts,
                    );
                }
            }

            if has_active_choice
                && !decision_in_window_ts(d.captured_ts, current_start_ts, current_end_ts)
            {
                continue;
            }
            if has_active_choice {
                if let Some(WantedAssetStatus::Received { receipt: raw, .. }) = wanted_status
                    && receipt.is_none()
                    && crate::raw::raw_committed(journal, raw)
                {
                    chosen_total += 1;
                    transferred += 1;
                    pending_analysis += 1;
                    continue;
                }
                if receipt.is_some()
                    || matches!(
                        wanted_status,
                        Some(
                            WantedAssetStatus::NoiseDropped { .. }
                                | WantedAssetStatus::OthersNoFaceMatch { .. }
                        )
                    )
                {
                    transferred += 1;
                }
            }
            match d.decision {
                DecisionKind::Keep => {
                    if has_active_choice {
                        chosen_total += 1;
                        match (receipt.as_ref(), wanted_status) {
                            (Some(rec), _) => {
                                arrived += 1;
                                if received.is_live(rec) {
                                    in_journal_in_range += 1;
                                } else {
                                    moved_to_trash += 1;
                                }
                            }
                            (None, Some(WantedAssetStatus::NoiseDropped { .. })) => {
                                arrived += 1;
                                active_left_out_reasons.push("read_as_noise");
                            }
                            (None, Some(WantedAssetStatus::Gone { .. })) => {
                                arrived += 1;
                            }
                            (None, _) => {
                                waiting_on_phone += 1;
                            }
                        }
                    }
                }
                DecisionKind::StageOthersFaceCheck => match (receipt.as_ref(), wanted_status) {
                    (Some(rec), _) => {
                        if has_active_choice {
                            chosen_total += 1;
                            arrived += 1;
                            if received.is_live(rec) {
                                in_journal_in_range += 1;
                            } else {
                                moved_to_trash += 1;
                            }
                        }
                    }
                    (None, Some(WantedAssetStatus::NoiseDropped { .. })) => {
                        active_left_out_reasons.push("read_as_noise");
                    }
                    (None, Some(WantedAssetStatus::OthersNoFaceMatch { reason, .. })) => {
                        active_left_out_reasons.push(if reason.is_some() {
                            d.reason.as_str()
                        } else {
                            "others_no_face_match"
                        });
                    }
                    (
                        None,
                        Some(WantedAssetStatus::Gone { .. } | WantedAssetStatus::Landed { .. }),
                    ) => {}
                    (
                        None,
                        None
                        | Some(
                            WantedAssetStatus::Leased { .. }
                            | WantedAssetStatus::IcloudWaiting { .. }
                            | WantedAssetStatus::Received { .. },
                        ),
                    ) => {
                        if has_active_choice && profile_pics_enabled {
                            chosen_total += 1;
                            waiting_on_phone += 1;
                        } else {
                            active_left_out_reasons.push(d.reason.as_str());
                        }
                    }
                },
                DecisionKind::LeftOut => {
                    active_left_out_reasons.push(d.reason.as_str());
                }
            }
        }

        let mut ranges = BTreeMap::new();
        for (idx, (preset, acc)) in PRESETS.iter().zip(preset_accs).enumerate() {
            let covered = has_active_choice
                && (current_range_is_all
                    || match (current_start_ts, preset_bounds[idx]) {
                        (Some(cur), Some(cand)) => cur <= cand,
                        _ => false,
                    });
            ranges.insert((*preset).to_owned(), acc.finish(covered));
        }
        ranges.insert(
            "none".to_owned(),
            RangeEstimate {
                covered: state.chosen_range.as_deref() == Some("none"),
                ..RangeEstimate::default()
            },
        );

        let left_out = aggregate_left_out_buckets(active_left_out_reasons);

        let built = Arc::new(CachedDashboardCounts {
            fingerprint: fp,
            generation,
            live_in_journal,
            has_apple_receipt: apple_receipts.has_apple_receipt,
            chosen_total,
            arrived,
            transferred,
            pending_analysis,
            in_journal_in_range,
            moved_to_trash,
            waiting_on_phone,
            ranges,
            left_out,
        });
        if !apple_receipts.degraded
            && pending_analysis == 0
            && (cached.all.len() >= cache_min_items || live_in_journal >= cache_min_items)
        {
            store_dashboard_counts(cache_key, Arc::clone(&built));
        }
        built
    };

    let chosen_total = counts.chosen_total;
    let arrived = counts.arrived;
    let transferred = counts.transferred;
    let pending_analysis = counts.pending_analysis;
    let in_journal_in_range = counts.in_journal_in_range;
    let moved_to_trash = counts.moved_to_trash;
    let waiting_on_phone = counts.waiting_on_phone;
    let live_in_journal = counts.live_in_journal;
    let ranges = counts.ranges.clone();
    let left_out = counts.left_out.clone();

    let other_device_committed_while_scanning = state.scan_active
        && state.scan_complete
        && has_active_choice
        && state.scan_owner.as_ref().is_some_and(|owner| {
            committed_device_cids(journal, &state, &devices_file)
                .iter()
                .any(|c| c != &owner.cid)
        });
    let (top_state, substate) = if let Some(reason) = state.attention_reason.as_deref() {
        let sub = match reason {
            "access_limited" => "access_limited",
            "access_off" => "access_off",
            "smart_album_contract_failed" => "album_contract_error",
            _ => "access_off",
        };
        ("needs_attention", sub)
    } else if state.scan_active && !other_device_committed_while_scanning {
        (
            "setting_up",
            if state.scan_paused {
                "scan_paused"
            } else {
                "scanning"
            },
        )
    } else if !state.scan_complete {
        ("ready_to_set_up", "never_set_up")
    } else if !has_active_choice {
        ("setting_up", "choose")
    } else if state.paused {
        ("paused", "paused")
    } else if waiting_on_phone > 0 || pending_analysis > 0 {
        ("on", "bringing_in")
    } else {
        ("on", "steady")
    };

    let authorized_cids = read_authorized_client_cids(journal);
    let link_last_seen = read_link_device_last_seen(journal);
    let mut devices: Vec<DeviceState> = devices_file
        .devices
        .into_values()
        .map(|mut dev| {
            dev.connected = device_is_connected(
                &dev,
                authorized_cids.as_ref(),
                live_seen,
                &link_last_seen,
                now,
            );
            dev
        })
        .collect();
    devices.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.cid.cmp(&b.cid)));

    let in_journal_display = if has_active_choice {
        in_journal_in_range.max(live_in_journal)
    } else {
        live_in_journal
    };

    Ok(PhotosDashboardState {
        source: "photos".to_owned(),
        state: top_state.to_owned(),
        substate: substate.to_owned(),
        attention_reason: state.attention_reason,
        devices,
        scan: ScanProgressView {
            items_checked: state.scan_items_checked,
            items_total: state.scan_items_total,
            earliest_item_at: state.scan_earliest_item_at,
            photos_brought_in_so_far: if has_active_choice { arrived } else { 0 },
            paused: state.scan_paused,
        },
        choice: ChoiceView {
            range: state.chosen_range.clone(),
            range_start_at: state.range_start_at.clone(),
            can_widen: state.chosen_range.as_deref() != Some("all"),
        },
        ranges,
        left_out,
        progress: ProgressView {
            transferred,
            pending_analysis,
            chosen_total,
            arrived,
            in_journal: in_journal_display,
            waiting_on_phone,
            moved_to_trash_by_owner: moved_to_trash,
        },
        band4_paused,
        thinking_ready,
        profile_pics_enabled,
        capable_device_kinds: capable_kinds,
    })
}

/// Paginated list of landed `photos` segments for `GET /app/sources/photos/api/photos`.
pub fn list_landed_photos(
    journal: &Path,
    month_filter: Option<&str>,
    cursor: Option<&str>,
    limit: Option<usize>,
) -> Result<LandedPhotosPage, String> {
    let days = solstone_core_journal_io::day_dirs(journal).map_err(|e| e.to_string())?;
    let mut months_set: BTreeSet<String> = BTreeSet::new();
    let mut all_items: Vec<(String, LandedPhotoItem)> = Vec::new();

    for (day, day_dir) in days {
        let photos_dir = day_dir.join("photos");
        if !photos_dir.is_dir() {
            continue;
        }
        let month_key = format!("{}-{}", &day[0..4], &day[4..6]);
        let seg_entries = match fs::read_dir(&photos_dir) {
            Ok(rd) => rd,
            Err(_) => continue,
        };
        for seg_entry in seg_entries.filter_map(Result::ok) {
            let seg_path = seg_entry.path();
            if !seg_path.is_dir() || !crate::raw::listed_photo_dir(&seg_path) {
                continue;
            }
            let Some(segment) = seg_entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            months_set.insert(month_key.clone());
            if let Some(mf) = month_filter
                && !mf.trim().is_empty()
                && mf.trim() != month_key
            {
                continue;
            }

            let obs = read_or_project_photo_observation(journal, &day, "photos", &segment);
            let meta_json: Option<serde_json::Value> = fs::read(seg_path.join("image_meta.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok());
            let device_name = meta_json
                .as_ref()
                .and_then(|v| v.get("device_name").and_then(serde_json::Value::as_str))
                .map(str::to_owned);
            let original_file = obs
                .as_ref()
                .map(|o| o.source.artifact_selector.as_str())
                .filter(|selector| {
                    solstone_core_segment::photo_observation::is_safe_photo_selector(selector)
                })
                .unwrap_or("original.jpg")
                .to_owned();
            let captured_at = obs.as_ref().and_then(|o| o.time.captured_at.clone());
            let caption = obs.as_ref().and_then(|o| {
                o.owner_caption
                    .as_ref()
                    .map(|c| c.text.clone())
                    .or_else(|| o.description.as_ref().map(|d| d.text.clone()))
            });
            let has_location = seg_path.join("location.jsonl").is_file();
            let day_dashed = format!("{}-{}-{}", &day[0..4], &day[4..6], &day[6..8]);
            let sort_key = format!(
                "{}|{}|{}",
                captured_at.as_deref().unwrap_or(&day_dashed),
                day,
                segment
            );
            all_items.push((
                sort_key,
                LandedPhotoItem {
                    day: day.clone(),
                    stream: "photos".to_owned(),
                    segment: segment.clone(),
                    captured_at,
                    thumb_url: format!(
                        "/app/transcripts/api/serve_file/{day}/photos/{segment}/{original_file}"
                    ),
                    caption,
                    has_location,
                    device_name,
                },
            ));
        }
    }

    // Newest first.
    all_items.sort_by(|a, b| b.0.cmp(&a.0));

    let page_size = limit.unwrap_or(PHOTOS_PAGE_SIZE).clamp(1, 200);
    let offset: usize = cursor.and_then(|c| c.parse::<usize>().ok()).unwrap_or(0);
    let total = all_items.len();
    let items: Vec<LandedPhotoItem> = all_items
        .into_iter()
        .skip(offset)
        .take(page_size)
        .map(|(_, item)| item)
        .collect();
    let next_cursor = (offset + items.len() < total).then(|| (offset + items.len()).to_string());
    let months: Vec<String> = months_set.into_iter().rev().collect();

    Ok(LandedPhotosPage {
        months,
        items,
        next_cursor,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
mod dashboard_cache_tests {
    use super::*;
    use crate::types::AssetAlbumRef;

    #[test]
    fn dashboard_counts_cache_hits_and_invalidates_on_mutations() {
        let tmp = tempfile::TempDir::new().unwrap();
        let journal = tmp.path();
        let now = Timestamp::from_second(1_772_650_000).unwrap();

        let catalog = vec![
            SmartAlbumCatalogEntry {
                id: "sa-cbm".to_owned(),
                subtype: crate::types::SMART_CAPTURED_BY_ME,
                title: Some("Captured by Me".to_owned()),
                count: 1,
            },
            SmartAlbumCatalogEntry {
                id: "sa-saved".to_owned(),
                subtype: crate::types::SMART_RECENTLY_SAVED,
                title: Some("Recently Saved".to_owned()),
                count: 0,
            },
            SmartAlbumCatalogEntry {
                id: "sa-recents".to_owned(),
                subtype: crate::types::SMART_RECENTS,
                title: Some("Recents".to_owned()),
                count: 1,
            },
        ];
        let rows = vec![ScanAssetRow {
            id: "asset-cache-1".to_owned(),
            cloud_id: Some("cloud-cache-1".to_owned()),
            captured_at: Some("2026-03-04T10:00:00Z".to_owned()),
            media_type: "photo".to_owned(),
            favorite: true,
            width: Some(1600),
            height: Some(1200),
            albums: vec![AssetAlbumRef {
                id: "sa-cbm".to_owned(),
                kind: "smart".to_owned(),
                subtype: crate::types::SMART_CAPTURED_BY_ME,
                title: None,
            }],
            ..ScanAssetRow::default()
        }];
        scan_start(
            journal,
            "dev-1",
            "Phone",
            "iphone",
            "authorized",
            1,
            catalog,
        )
        .unwrap();
        scan_batch(journal, "dev-1", 0, rows, Some(1)).unwrap();
        scan_finish(journal, "dev-1", Some(1), None, None, None).unwrap();
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        let key = dashboard_cache_key(journal);
        let gen0 = dashboard_cache_generation(&key);
        let fp0 = dashboard_counts_fingerprint(journal, now.as_second().div_euclid(60), false);
        assert!(lookup_dashboard_counts(&key, fp0, gen0).is_none());

        let first = dashboard_state_at_with_cache_min(journal, None, now, 1).unwrap();
        assert_eq!(first.progress.chosen_total, 1);
        assert_eq!(first.progress.waiting_on_phone, 1);
        assert!(lookup_dashboard_counts(&key, fp0, gen0).is_some());

        // Repeat call hits cache with identical totals.
        let second = dashboard_state_at_with_cache_min(journal, None, now, 1).unwrap();
        assert_eq!(second.progress.chosen_total, 1);
        assert_eq!(second.progress.waiting_on_phone, 1);

        // Next minute changes the fingerprint.
        let fp_next_min =
            dashboard_counts_fingerprint(journal, (now.as_second() + 60).div_euclid(60), false);
        assert_ne!(fp_next_min, fp0);

        // Writing a removal marker changes the fingerprint immediately.
        fs::create_dir_all(journal.join("config/removals")).unwrap();
        fs::write(journal.join("config/removals/r1.json"), b"{}").unwrap();
        let fp_removal =
            dashboard_counts_fingerprint(journal, now.as_second().div_euclid(60), false);
        assert_ne!(fp_removal, fp0);

        // Explicit cache invalidation bumps generation so prior entries miss.
        invalidate_photos_dashboard_cache(journal);
        let gen1 = dashboard_cache_generation(&key);
        assert!(gen1 > gen0);
        assert!(lookup_dashboard_counts(&key, fp0, gen1).is_none());
    }

    #[test]
    fn photos_catalog_status_ignores_stale_scan_paused_without_active_or_complete_scan() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        fs::create_dir_all(holding_root(journal)).unwrap();
        let st = HoldingState {
            scan_paused: true,
            scan_active: false,
            scan_complete: false,
            ..Default::default()
        };
        save_holding_state(journal, &st).unwrap();

        let status = photos_catalog_status(journal);
        assert_eq!(status.state, PhotosCatalogState::Available);
        assert!(status.attention_reason.is_none());
    }
}
