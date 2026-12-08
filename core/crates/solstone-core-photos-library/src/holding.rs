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
use solstone_core_entity::faceprints;
use solstone_core_journal_io::locking::{FileLock, LockOptions, hold_lock};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace, create_directory_with_mode};
use solstone_core_segment::photo_observation::read_or_project_photo_observation;

use crate::apple_adapter::{
    SmartAlbumContractOptions, is_hidden_asset, normalize_client_platform,
    resolve_smart_album_mode, rows_contain_captured_by_me, rows_contain_recently_saved,
    select_library_rows_with_options,
};
use crate::geo::{GeoResolver, parse_utc_ts};
use crate::received::{PhotoReceipt, ReceivedLedgerSnapshot};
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
const SCAN_LEASE_SECONDS: i64 = 300;
pub const SCAN_BUSY: &str = "A full photo scan is in progress.";
pub const SCAN_RESTART: &str = "Start a new full photo scan.";
pub const HIGHER_FIDELITY_SCAN_ACTIVE: &str =
    "Another paired device already manages photo selection with richer smart-album metadata.";
pub const NON_OWNER_CATALOG_REQUIRED: &str =
    "Smart album catalog is required when submitting incremental changes from a non-owner device.";
pub const PHOTOS_NOT_SET_UP: &str = "photos library source is not set up yet";
pub const PHOTOS_SCAN_INCOMPLETE: &str = "a full photo scan is not complete";
pub const PHOTOS_NO_CHOSEN_RANGE: &str = "no photo range is chosen yet";
pub const PHOTOS_TURNED_OFF: &str = "photos library source is turned off";

/// Whether a holding mutation error reflects an unmet lifecycle precondition
/// (client/state refusal -> HTTP 400) rather than an I/O or corruption failure (HTTP 500).
#[must_use]
pub fn is_precondition_error(err: &str) -> bool {
    matches!(
        err,
        PHOTOS_NOT_SET_UP | PHOTOS_SCAN_INCOMPLETE | PHOTOS_NO_CHOSEN_RANGE | PHOTOS_TURNED_OFF
    )
}
const MAX_BATCH_ROWS: usize = 5_000;
const MAX_WANTED_LIMIT: usize = 100;
/// Others' photos one lease withdraws after the face setting turns off. The
/// rest wait for later leases, or for Sense, which withdraws any it reaches;
/// none is offered meanwhile. Bounds the lease's holding-lock span.
pub(crate) const FACE_WITHDRAWALS_PER_LEASE: usize = 16;
const PHOTOS_PAGE_SIZE: usize = 60;
const SQLITE_CACHE_SCHEMA_VERSION: &str = "2";
const DECISIONS_CACHE_CAP: usize = 8;
/// Presence window matching `solstone_core_sol_link::CLIENT_STALE_MS` (120 s).
pub const DEVICE_CONNECTED_WINDOW_SECS: i64 = 120;
const DEVICE_CONNECTED_WINDOW_MS: i64 = DEVICE_CONNECTED_WINDOW_SECS * 1_000;
const DEVICE_FUTURE_CLOCK_DRIFT_MS: i64 = 60_000;

type DecisionsCacheEntries = Vec<(PathBuf, Arc<CachedDecisions>)>;

static SELECTION_CACHE_GEN: AtomicU64 = AtomicU64::new(1);
static DECISIONS_CACHE: LazyLock<Mutex<DecisionsCacheEntries>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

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
    /// Normalized `"iphone"` or `"ipad"` (phase 1 is iPhone/iPad only).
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
        _ => None,
    }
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

/// Distinct capable device kinds (`"iphone"`, `"ipad"`) among currently paired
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
    for rec in file.devices.values() {
        if let Some(auth) = authorized.as_ref()
            && !auth.contains(&rec.cid)
        {
            continue;
        }
        match normalize_capable_device_kind(Some(&rec.kind)) {
            Some("iphone") => has_iphone = true,
            Some("ipad") => has_ipad = true,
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
    load_holding_state(journal)
        .ok()
        .is_some_and(|s| s.attention_reason.is_some())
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
            state: PhotosCatalogState::Available,
            attention_reason: None,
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
    if state.scan_active || state.scan_complete || state.scan_paused {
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

fn ensure_holding_dirs(journal: &Path) -> Result<PathBuf, String> {
    let config_dir = journal.join("config");
    create_directory_with_mode(&config_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let root = holding_root(journal);
    create_directory_with_mode(&root, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    for sub in ["scan", "selection", "wanted"] {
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

pub(crate) fn lock_holding(journal: &Path) -> Result<FileLock, String> {
    // The lock must survive removal of the holding area while copies are in flight.
    let config = journal.join("config");
    create_directory_with_mode(&config, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let lock_path = config.join(LOCK_NAME);
    #[cfg(test)]
    let timeout = HOLDING_LOCK_TIMEOUT.with(std::cell::Cell::get);
    #[cfg(not(test))]
    let timeout = Duration::from_secs(15);
    hold_lock(
        &lock_path,
        LockOptions {
            timeout,
            ..LockOptions::default()
        },
    )
    .map_err(|e| e.to_string())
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
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ScanOwner {
    cid: String,
    scan_id: Option<String>,
    last_batch_at: String,
}

impl ScanOwner {
    fn active(&self, now: Timestamp) -> bool {
        self.last_batch_at
            .parse::<Timestamp>()
            .is_ok_and(|at| now.duration_since(at).as_secs() < SCAN_LEASE_SECONDS)
    }
}

impl HoldingState {
    fn require_scan_owner(
        &mut self,
        cid: &str,
        scan_id: Option<&str>,
    ) -> Result<&mut ScanOwner, String> {
        self.scan_owner
            .as_mut()
            .filter(|o| self.scan_active && o.cid == cid && o.scan_id.as_deref() == scan_id)
            .ok_or_else(|| SCAN_RESTART.to_owned())
    }

    fn require_finished_scan_batches(&self) -> Result<(), String> {
        if !self.scan_active {
            return Ok(());
        }
        if self
            .scan_owner
            .as_ref()
            .is_some_and(|o| o.active(Timestamp::now()))
        {
            Err(SCAN_BUSY.to_owned())
        } else {
            Err(SCAN_RESTART.to_owned())
        }
    }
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
}

impl WantedStateFile {
    pub(crate) fn status(&self, asset: &str, cloud: Option<&str>) -> Option<&WantedAssetStatus> {
        cloud
            .and_then(|id| self.cloud_assets.get(id))
            .and_then(|id| self.assets.get(id))
            .or_else(|| self.assets.get(asset))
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

    pub(crate) fn set(&mut self, asset: String, status: WantedAssetStatus) {
        self.remove(&asset);
        if let Some(cloud) = status.cloud_id() {
            self.cloud_assets.insert(cloud.to_owned(), asset.clone());
        }
        if matches!(status, WantedAssetStatus::Received { .. }) {
            self.pending_assets.insert(asset.clone());
        }
        self.assets.insert(asset, status);
    }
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

/// Narrow single-asset metadata needed by `ingest_photo_copy_with`, fetched in
/// O(1) from `selection_cache.sqlite` (rebuilding once from plain JSON if the
/// cache is absent or older than `decisions.json`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) struct CopyAssetLookup {
    pub decision: Option<DecisionKind>,
    pub cloud_id: Option<String>,
    pub timezone: Option<String>,
    pub local_iso: Option<String>,
    pub captured_at: Option<String>,
    pub caption: Option<String>,
    pub original_filename: Option<String>,
    pub camera: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub horizontal_accuracy_m: Option<f64>,
}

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

/// Look up one asset's decision and scan metadata for Keep & Read ingest.
/// Caller holds [`lock_holding`].
pub(crate) fn lookup_asset_for_copy(
    journal: &Path,
    asset_id: &str,
) -> Result<Option<CopyAssetLookup>, String> {
    let dec_path = holding_root(journal).join("selection/decisions.json");
    let fp =
        file_fingerprint(&dec_path).map_err(|e| format!("stat {}: {e}", dec_path.display()))?;
    if let Some(fp) = fp {
        if let Some(conn) = open_verified_sqlite_cache(&sqlite_cache_path(journal), fp) {
            let found = conn
                .query_row(
                    "SELECT decision, cloud_id, timezone, local_iso, captured_at_utc, \
                     caption, original_filename, camera, latitude, longitude, horizontal_accuracy_m \
                     FROM assets WHERE id = ?1",
                    params![asset_id],
                    |row| {
                        let dec_str: String = row.get(0)?;
                        Ok(CopyAssetLookup {
                            decision: Some(parse_decision_kind(&dec_str)),
                            cloud_id: row.get(1)?,
                            timezone: row.get(2)?,
                            local_iso: row.get(3)?,
                            captured_at: row.get(4)?,
                            caption: row.get(5)?,
                            original_filename: row.get(6)?,
                            camera: row.get(7)?,
                            latitude: row.get(8)?,
                            longitude: row.get(9)?,
                            horizontal_accuracy_m: row.get(10)?,
                        })
                    },
                )
                .optional();
            if let Ok(row_opt) = found {
                return Ok(row_opt);
            }
        }
        // SQLite cache missing, stale, or pre-v2 (e.g. first photo after upgrading from 2.0.92/2.0.93):
        // load plain JSON once and rebuild the SQLite cache so subsequent photos stay O(1).
        let decisions = load_decisions(journal)?;
        let scan_rows = load_scan_rows(journal)?;
        if let Err(err) = rebuild_sqlite_index(&sqlite_cache_path(journal), &scan_rows, &decisions)
        {
            log::warn!("photos selection sqlite cache refresh skipped: {err}");
        }
        let decision = decisions.iter().find(|d| d.id == asset_id);
        let scan_row = scan_rows.iter().find(|r| r.id == asset_id);
        return Ok(copy_lookup_from_rows(decision, scan_row));
    }

    // No `decisions.json` yet: check plain scan batches directly if present.
    let scan_rows = load_scan_rows(journal)?;
    let scan_row = scan_rows.iter().find(|r| r.id == asset_id);
    Ok(copy_lookup_from_rows(None, scan_row))
}

/// Whether a receipt may take in this asset now, after a prior receipt was
/// ruled out. Caller holds [`lock_holding`]. The first matching step decides.
///
/// A settled no is `NotWanted`. A source that has not settled what it wants is
/// `SelectionPending`, and the asset lookup is not consulted until it has: an
/// asset the scan has not reached yet is not unknown. Pause, leases and their
/// holders do not matter here; the lease only coordinates which device sends.
pub(crate) fn receipt_allowed(
    journal: &Path,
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
    if state.scan_active || !state.scan_complete {
        return Err(SelectionPending("a full photo scan is not complete".into()));
    }
    if state.chosen_range.is_none() {
        return Err(SelectionPending("no photo range is chosen yet".into()));
    }
    if state.attention_reason.is_some() {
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

pub(crate) fn copy_allowed(journal: &Path, state: &HoldingState, lookup: &CopyAssetLookup) -> bool {
    !(state.paused
        || state.scan_active
        || state.attention_reason.is_some()
        || !state.scan_complete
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
        CREATE INDEX idx_assets_local_date ON assets(local_date);
        CREATE INDEX idx_assets_decision ON assets(decision, reason);
        CREATE INDEX idx_assets_moment ON assets(moment_id);
        CREATE INDEX idx_assets_wanted ON assets(decision, captured_ts DESC, id ASC);",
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

/// Load all persisted metadata scan rows from `config/photos-library/scan/batch-*.json`.
pub fn load_scan_rows(journal: &Path) -> Result<Vec<ScanAssetRow>, String> {
    let scan_dir = holding_root(journal).join("scan");
    if !scan_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut batch_files: Vec<PathBuf> = fs::read_dir(&scan_dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
        })
        .collect();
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

fn load_smart_catalog(journal: &Path) -> Result<Option<Vec<SmartAlbumCatalogEntry>>, String> {
    read_json_optional(&holding_root(journal).join("scan/smart_albums.json"))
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
    write_json_private(&holding_root(journal).join("state.json"), state)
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
        for row in &load_cached_decisions(journal)?.all {
            let Some(cloud) = row.cloud_id.as_deref() else {
                continue;
            };
            ledger
                .learn_cloud_alias(&row.id, cloud)
                .map_err(|e| e.to_string())?;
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
    write_json_compact_private(&holding_root(journal).join("wanted/state.json"), state)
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

fn write_selection_outputs(
    journal: &Path,
    rows: &[ScanAssetRow],
    out: &SelectionOutput,
) -> Result<(), String> {
    let sel_dir = holding_root(journal).join("selection");
    create_directory_with_mode(&sel_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    write_json_private(&sel_dir.join("summary.json"), &out.summary)?;
    let dec_path = sel_dir.join("decisions.json");
    write_json_compact_private(&dec_path, &out.decisions)?;
    write_json_compact_private(&sel_dir.join("left_out.json"), &out.left_out)?;
    write_json_compact_private(&sel_dir.join("moments.json"), &out.moments)?;
    write_json_compact_private(&sel_dir.join("routine_places.json"), &out.routine_places)?;
    rebuild_sqlite_index(&sqlite_cache_path(journal), rows, &out.decisions)?;
    let generation = SELECTION_CACHE_GEN.fetch_add(1, Ordering::AcqRel) + 1;
    let fp = file_fingerprint(&dec_path).ok().flatten();
    if let Some(fp) = fp {
        let entry = Arc::new(CachedDecisions::from_decisions(
            Some(fp),
            generation,
            &out.decisions,
        ));
        store_decisions_cache(decisions_cache_key(journal), entry);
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

fn resolve_disk_catalog_mode(
    journal: &Path,
    state: &HoldingState,
) -> Result<Option<AppleSmartAlbumMode>, String> {
    let opts = SmartAlbumContractOptions {
        os_major: state.scan_os_major,
        client_platform: state.scan_client_platform.clone(),
        require_captured_by_me: false,
        require_recently_saved: false,
    };
    Ok(load_smart_catalog(journal)?
        .as_deref()
        .and_then(|catalog| resolve_smart_album_mode(&[], Some(catalog), &opts).ok()))
}

fn other_device_valid_scan_mode(
    journal: &Path,
    cid: &str,
    state: &HoldingState,
    devices: &DevicesFile,
) -> Result<Option<AppleSmartAlbumMode>, String> {
    let Some(catalog_mode) = resolve_disk_catalog_mode(journal, state)? else {
        return Ok(None);
    };
    let authorized = read_authorized_client_cids(journal);
    let combined = state
        .last_valid_scan_mode
        .max(Some(catalog_mode))
        .unwrap_or(catalog_mode);

    // Check an active (even expired-lease) in-flight scan owned by another
    // authorized device BEFORE `last_valid_scan_cid`, so a lower-fidelity prior
    // scanner cannot clobber a peer's in-flight upgrade scan.
    if state.scan_active
        && state
            .scan_owner
            .as_ref()
            .is_some_and(|o| o.cid != cid && is_client_authorized(authorized.as_ref(), &o.cid))
    {
        return Ok(Some(combined));
    }
    if let Some(valid_cid) = state.last_valid_scan_cid.as_deref() {
        return Ok(
            (valid_cid != cid && is_client_authorized(authorized.as_ref(), valid_cid))
                .then_some(combined),
        );
    }
    if state
        .scan_owner
        .as_ref()
        .is_some_and(|o| o.cid != cid && is_client_authorized(authorized.as_ref(), &o.cid))
    {
        return Ok(Some(catalog_mode));
    }
    if (state.scan_complete || state.chosen_range.is_some())
        && devices.devices.iter().any(|(other, dev)| {
            other != cid
                && dev.last_scan_at.is_some()
                && is_client_authorized(authorized.as_ref(), other)
        })
    {
        return Ok(Some(catalog_mode));
    }
    Ok(None)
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
    let effective_os_major = incoming_os_major.or_else(|| dev.and_then(|d| d.os_major));
    let effective_platform = incoming_platform
        .and_then(normalize_client_platform)
        .or_else(|| dev.and_then(|d| d.client_platform.clone()));
    let mut floor_mode = dev.and_then(|d| d.max_smart_album_mode);
    if floor_mode.is_none() {
        let owns_current = state.last_valid_scan_cid.as_deref() == Some(cid)
            || (state.scan_active && state.scan_owner.as_ref().is_some_and(|o| o.cid == cid))
            || (state.last_valid_scan_cid.is_none()
                && dev.is_some_and(|d| d.last_scan_at.is_some())
                && !devices
                    .devices
                    .iter()
                    .any(|(other, d)| other != cid && d.last_scan_at.is_some()));
        if owns_current {
            floor_mode = resolve_disk_catalog_mode(journal, state)?;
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

/// Re-run deterministic selection from the persisted plain-JSON scan batches and
/// rebuild the SQLite cache. Proves zero reliance on SQLite as durable state.
pub fn rebuild_from_plain_json(journal: &Path) -> Result<SelectionOutput, String> {
    let _lock = lock_enabled_holding(journal)?;
    let state = load_holding_state(journal)?;
    state.require_finished_scan_batches()?;
    let opts = SmartAlbumContractOptions {
        os_major: state.scan_os_major,
        client_platform: state.scan_client_platform.clone(),
        require_captured_by_me: state.last_valid_scan_mode
            == Some(AppleSmartAlbumMode::CapturedByMe),
        require_recently_saved: state
            .last_valid_scan_mode
            .is_some_and(|m| m >= AppleSmartAlbumMode::RecentsMinusSaved),
    };
    rebuild_locked(journal, &SelectionConfig::v2(), None, &opts).map(|(out, _)| out)
}

fn rebuild_locked(
    journal: &Path,
    config: &SelectionConfig,
    valid_scan_cid: Option<&str>,
    opts: &SmartAlbumContractOptions,
) -> Result<(SelectionOutput, AppleSmartAlbumMode), String> {
    let rows = load_scan_rows(journal)?;
    rebuild_locked_with_rows(journal, &rows, config, valid_scan_cid, opts)
}

fn rebuild_locked_with_rows(
    journal: &Path,
    rows: &[ScanAssetRow],
    config: &SelectionConfig,
    valid_scan_cid: Option<&str>,
    opts: &SmartAlbumContractOptions,
) -> Result<(SelectionOutput, AppleSmartAlbumMode), String> {
    let smart_catalog = load_smart_catalog(journal)?;
    let corrections = load_corrections(journal)?;
    let mut state = load_holding_state(journal)?;

    match select_library_rows_with_options(
        rows,
        config,
        &corrections,
        smart_catalog.as_deref(),
        opts,
        GeoResolver::shared(),
    ) {
        Ok((out, resolved_mode)) => {
            write_selection_outputs(journal, rows, &out)?;
            let mut wanted = load_wanted_state(journal)?;
            reconcile_selection(journal, &mut wanted)?;
            if state.attention_reason.as_deref() == Some("smart_album_contract_failed") {
                state.attention_reason = None;
                state.attention_detail = None;
            }
            if let Some(cid) = valid_scan_cid
                && smart_catalog.is_some()
            {
                state.last_valid_scan_cid = Some(cid.to_owned());
                state.last_valid_scan_mode = Some(resolved_mode);
            }
            state.updated_at = Some(solstone_core_time::utc_rfc3339(Timestamp::now()));
            save_holding_state(journal, &state)?;
            Ok((out, resolved_mode))
        }
        Err(contract_err) => {
            state.attention_reason = Some("smart_album_contract_failed".to_owned());
            state.attention_detail = Some(contract_err.0.clone());
            state.updated_at = Some(solstone_core_time::utc_rfc3339(Timestamp::now()));
            save_holding_state(journal, &state)?;
            Err(contract_err.0)
        }
    }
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

    let incoming_mode = match resolve_smart_album_mode(&[], Some(&smart_albums), &device_opts) {
        Ok(mode) => mode,
        Err(contract_err) => {
            if other_mode.is_some() {
                if existing_devices
                    .devices
                    .get(cid)
                    .is_some_and(|dev| dev.last_scan_at.is_none())
                {
                    existing_devices.devices.remove(cid);
                    save_devices(journal, &existing_devices)?;
                }
                drop(lock);
                let _ = remove_capable_device(journal, cid);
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

    if other_mode.is_some_and(|m| m > incoming_mode) {
        // Keep the lower-fidelity peer eligible to fulfill wanted copies via cloud_id
        // without mutating the higher-fidelity peer's scan, catalog, or state.
        return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
    }

    if activate {
        match fs::remove_file(journal.join(TURNED_OFF_MARKER_REL)) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("enable photo library: {e}")),
        }
    }
    let root = ensure_holding_dirs(journal)?;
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

    // Revoke the previous attempt before changing any shared batch files. An
    // interrupted cleanup leaves an unowned scan that only a fresh start can use.
    state.scan_active = true;
    state.scan_owner = None;
    save_holding_state(journal, &state)?;
    let scan_dir = root.join("scan");
    for entry in fs::read_dir(&scan_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry
            .file_name()
            .to_str()
            .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
        {
            fs::remove_file(entry.path()).map_err(|e| e.to_string())?;
        }
    }
    write_json_private(&scan_dir.join("smart_albums.json"), &smart_albums)?;

    let _ = record_capable_device(journal, cid, Some(device_name), Some(device_kind));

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
    save_devices(journal, &devices)?;

    state.schema = 1;
    state.scan_owner = Some(ScanOwner {
        cid: cid.to_owned(),
        scan_id: scan_id.map(str::to_owned),
        last_batch_at: now.clone(),
    });
    state.scan_os_major = device_opts.os_major;
    state.scan_client_platform = device_opts.client_platform;
    state.scan_earliest_item_at = None;
    state.scan_paused = false;
    state.scan_items_checked = 0;
    state.scan_items_total = total_items;
    state.attention_reason = attention_for_access(access_state);
    state.attention_detail = None;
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
    state.require_scan_owner(cid, scan_id)?.last_batch_at = now.clone();
    let root = ensure_holding_dirs(journal)?;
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

    let batch_path = root.join(format!("scan/batch-{batch_index:06}.json"));
    write_json_compact_private(
        &batch_path,
        &ScanBatchFile {
            batch_index,
            rows: filtered,
        },
    )?;

    state.scan_paused = false;
    state.scan_items_checked = items_checked.unwrap_or(state.scan_items_checked + kept_len);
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
    let _lock = lock_enabled_holding(journal)?;
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut state = load_holding_state(journal)?;
    state.require_scan_owner(cid, scan_id)?;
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
    if let Some(acc) = access_state {
        state.attention_reason = attention_for_access(acc);
    }
    state.updated_at = Some(now.clone());
    save_holding_state(journal, &state)?;

    let mut devices = load_devices(journal)?;
    let finish_opts = device_contract_options(
        journal,
        &devices,
        &state,
        cid,
        state.scan_os_major,
        state.scan_client_platform.as_deref(),
    )?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now.clone());
        if let Some(acc) = access_state {
            dev.access_state = acc.to_owned();
        }
        if let Some(cnt) = icloud_waiting_count {
            dev.icloud_waiting_count = cnt;
        }
        save_devices(journal, &devices)?;
    }

    let (out, resolved_mode) =
        rebuild_locked(journal, &SelectionConfig::v2(), Some(cid), &finish_opts)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.last_scan_at = Some(now);
        dev.max_smart_album_mode = dev.max_smart_album_mode.max(Some(resolved_mode));
        save_devices(journal, &devices)?;
    }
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

/// Apply incremental PhotoKit metadata changes with optional client OS metadata.
///
/// Enforces strict mode stability (`SCAN_RESTART` on mode changes so rows from
/// different smart-album modes are never mixed), rejects omitted-catalog deltas
/// from non-owner devices before any inventory or wanted-state write, and runs
/// row-level validation in memory before touching `smart_albums.json`,
/// `batch-*.json`, or `wanted`.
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
    let mut state = load_holding_state(journal)?;
    state.require_finished_scan_batches()?;
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut devices = load_devices(journal)?;
    let disk_mode = resolve_disk_catalog_mode(journal, &state)?;
    let existing_mode = state.last_valid_scan_mode.or(disk_mode);
    let other_mode = other_device_valid_scan_mode(journal, cid, &state, &devices)?;
    let device_opts = device_contract_options(
        journal,
        &devices,
        &state,
        cid,
        client_os_major,
        client_platform,
    )?;
    let incoming_rows = filter_non_hidden(added_or_updated);

    let handle_contract_err = |detail: String,
                               mut devices: DevicesFile,
                               mut state: HoldingState,
                               lock: FileLock|
     -> Result<SelectionSummary, String> {
        if other_mode.is_some() {
            if devices
                .devices
                .get(cid)
                .is_some_and(|dev| dev.last_scan_at.is_none())
            {
                devices.devices.remove(cid);
                save_devices(journal, &devices)?;
            }
            drop(lock);
            let _ = remove_capable_device(journal, cid);
            return Err(detail);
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
        if other_mode.is_some_and(|m| m > incoming_mode) {
            return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
        }
        if existing_mode.is_some_and(|m| m != incoming_mode) {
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
        if let Some(om) = other_mode {
            if caller_mode.is_some_and(|cm| om > cm) {
                return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
            }
            // Matching album tier never proves device-local ID ownership across
            // distinct inventories: reject omitted-catalog deltas from non-owner
            // devices before mutating batches or pending wanted work.
            return Err(NON_OWNER_CATALOG_REQUIRED.to_owned());
        }
        if !state.scan_complete || existing_mode.is_none() {
            return Err(SCAN_RESTART.to_owned());
        }
        if existing_mode.is_some_and(|m| m < AppleSmartAlbumMode::CapturedByMe)
            && (incoming_has_cbm
                || device_opts.os_major.is_some_and(|v| v >= 27)
                || dev_ref.and_then(|d| d.max_smart_album_mode)
                    == Some(AppleSmartAlbumMode::CapturedByMe))
        {
            return Err(SCAN_RESTART.to_owned());
        }
        if existing_mode == Some(AppleSmartAlbumMode::RecentsOnly)
            && (incoming_has_saved
                || device_opts.os_major.is_some_and(|v| v >= 26)
                || dev_ref
                    .and_then(|d| d.max_smart_album_mode)
                    .is_some_and(|m| m >= AppleSmartAlbumMode::RecentsMinusSaved))
        {
            return Err(SCAN_RESTART.to_owned());
        }
        if existing_mode.is_some_and(|m| caller_mode.is_some_and(|c| c < m)) {
            return Err(SCAN_RESTART.to_owned());
        }
        existing_mode
    };

    let existing_catalog = load_smart_catalog(journal)?;
    let catalog_changed = smart_albums
        .as_ref()
        .is_some_and(|c| existing_catalog.as_ref() != Some(c));
    let had_contract_error =
        state.attention_reason.as_deref() == Some("smart_album_contract_failed");
    let has_existing_selection = holding_root(journal)
        .join("selection/decisions.json")
        .is_file()
        && load_summary(journal)?.is_some();

    let effective_catalog = smart_albums.as_deref().or(existing_catalog.as_deref());
    let (rows_changed, total_rows, all_rows, resolved_mode) = if incoming_rows.is_empty()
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
        (false, state.scan_items_total, None, mode)
    } else {
        let mut by_id: BTreeMap<String, ScanAssetRow> = load_scan_rows(journal)?
            .into_iter()
            .map(|r| (r.id.clone(), r))
            .collect();
        let mut changed = false;
        for rid in &removed_ids {
            if by_id.remove(rid).is_some() {
                changed = true;
            }
        }
        for row in incoming_rows {
            if by_id.get(&row.id) != Some(&row) {
                by_id.insert(row.id.clone(), row);
                changed = true;
            }
        }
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
        (changed, total, rows_opt, mode)
    };

    let root = ensure_holding_dirs(journal)?;
    if catalog_changed && let Some(catalog) = smart_albums.as_ref() {
        write_json_private(&root.join("scan/smart_albums.json"), catalog)?;
    }
    if rows_changed && let Some(rows) = all_rows.as_deref() {
        // Rewrite compact canonical batch files so plain JSON stays authoritative.
        let scan_dir = root.join("scan");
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
        for (idx, chunk) in rows.chunks(1_000).enumerate() {
            let batch_path = scan_dir.join(format!("batch-{idx:06}.json"));
            write_json_compact_private(
                &batch_path,
                &ScanBatchFile {
                    batch_index: idx as u32,
                    rows: chunk.to_vec(),
                },
            )?;
        }
    }

    // Mark removed IDs as Gone in wanted state if they had not landed yet.
    if !removed_ids.is_empty() {
        let mut wanted = load_wanted_state(journal)?;
        let mut wanted_dirty = false;
        for rid in &removed_ids {
            if let Some(WantedAssetStatus::Received { receipt, .. }) = wanted.assets.get(rid) {
                crate::raw::cancel_revision(journal, rid, receipt, "selection_changed")?;
            }
            if !matches!(
                wanted.assets.get(rid),
                Some(WantedAssetStatus::Landed { .. } | WantedAssetStatus::Gone { .. })
            ) {
                wanted.set(rid.clone(), WantedAssetStatus::Gone { at: now.clone() });
                wanted_dirty = true;
            }
        }
        if wanted_dirty {
            save_wanted_state(journal, &wanted)?;
        }
    }

    state.scan_active = false;
    state.scan_complete = true;
    state.scan_items_checked = total_rows;
    state.scan_items_total = total_rows;
    state.last_scan_at = Some(now.clone());
    state.scan_os_major = device_opts.os_major;
    state.scan_client_platform = device_opts.client_platform.clone();
    if effective_catalog.is_some() {
        state.last_valid_scan_cid = Some(cid.to_owned());
        state.last_valid_scan_mode = Some(resolved_mode);
    }
    if let Some(acc) = access_state {
        state.attention_reason = attention_for_access(acc);
    }
    state.updated_at = Some(now.clone());
    save_holding_state(journal, &state)?;

    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now.clone());
        dev.last_scan_at = Some(now);
        dev.os_major = device_opts.os_major;
        dev.client_platform = device_opts.client_platform.clone();
        if effective_catalog.is_some() {
            dev.max_smart_album_mode = dev.max_smart_album_mode.max(Some(resolved_mode));
        }
        if let Some(acc) = access_state {
            dev.access_state = acc.to_owned();
        }
        if let Some(cnt) = icloud_waiting_count {
            dev.icloud_waiting_count = cnt;
        }
        save_devices(journal, &devices)?;
    }

    if !rows_changed
        && !catalog_changed
        && !had_contract_error
        && holding_root(journal)
            .join("selection/decisions.json")
            .is_file()
        && let Some(existing_summary) = load_summary(journal)?
    {
        return Ok(existing_summary);
    }

    let (out, _) = match all_rows {
        Some(rows) => rebuild_locked_with_rows(
            journal,
            &rows,
            &SelectionConfig::v2(),
            Some(cid),
            &device_opts,
        )?,
        None => rebuild_locked(journal, &SelectionConfig::v2(), Some(cid), &device_opts)?,
    };
    Ok(out.summary)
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
    }
    if let Some(cnt) = icloud_waiting_count {
        dev.icloud_waiting_count = cnt;
    }
    save_devices(journal, &devices)?;

    let mut state = load_holding_state(journal)?;
    let other_mode = other_device_valid_scan_mode(journal, cid, &state, &devices)?;
    let defer_global = other_mode.is_some_and(|om| {
        devices.devices.get(cid).is_some_and(|dev| {
            dev.last_scan_at.is_none() || dev.max_smart_album_mode.is_some_and(|dm| om > dm)
        })
    });
    if !defer_global {
        if let Some(sp) = scan_paused {
            state.scan_paused = sp;
        }
        if let Some(acc) = access_state {
            // Keep smart-album contract failure sticky until a clean scan succeeds.
            if state.attention_reason.as_deref() != Some("smart_album_contract_failed") {
                state.attention_reason = attention_for_access(acc);
            }
        }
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

fn can_report_gone(devices: &DevicesFile, cid: &str) -> bool {
    let mut scanners = devices
        .devices
        .values()
        .filter(|d| d.last_scan_at.is_some());
    scanners.next().is_some_and(|device| device.cid == cid) && scanners.next().is_none()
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
///   `attention_reason` is active (such as a smart-album contract failure).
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
    // Check meeting face availability outside `.photos-library.lock` so we never
    // nest `.entity-trust.lock` inside `.photos-library.lock`, and never wait for it.
    let pre_state = load_holding_state(journal).ok();
    let others_enabled = if pre_state.as_ref().is_some_and(|s| {
        !s.paused && s.attention_reason.is_none() && s.scan_complete && s.chosen_range.is_some()
    }) {
        others_face_check_ready_now(journal)
    } else {
        false
    };

    let _lock = lock_holding(journal)?;
    let now = Timestamp::now();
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
        || state.scan_active
        || state.attention_reason.is_some()
        || !state.scan_complete
        || range.is_none()
    {
        return Ok(WantedResponse {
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
    let mut total_candidates = 0usize;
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
        // Fail-closed durable suppression check (survives trash erase & turn-off).
        if received
            .lookup(&d.id, d.cloud_id.as_deref())
            .map_err(|e| format!("failed reading photos received ledger: {e}"))?
            .is_some()
        {
            continue;
        }
        let last_attempt = match wanted_state.status(&d.id, d.cloud_id.as_deref()) {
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

    let can_report_gone = can_report_gone(&devices, cid);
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
        out_items.push(WantedItem {
            asset_id: d.id.clone(),
            can_report_gone,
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

    Ok(WantedResponse {
        // Phones that read this field keep it; the journal never backs off a receipt.
        backpressured: false,
        paused: false,
        range,
        remaining: total_candidates.saturating_sub(out_items.len()),
        wanted: out_items,
    })
}

/// Record that a wanted asset has left the device library (`"gone"`) or is
/// waiting on iCloud download (`"icloud_waiting"`).
pub fn mark_wanted_non_copy(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    status: &str,
) -> Result<&'static str, String> {
    if !matches!(status, "gone" | "icloud_waiting") {
        return Err(format!("unsupported non-copy status: {status}"));
    }
    if !holding_root(journal).is_dir() {
        return Ok("deferred");
    }
    let _lock = lock_holding(journal)?;
    let state = load_holding_state(journal)?;
    if state.paused
        || state.scan_active
        || state.chosen_range.is_none()
        || state.attention_reason.is_some()
    {
        return Ok("deferred");
    }
    let now = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut devices = load_devices(journal)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now.clone());
        save_devices(journal, &devices)?;
    }
    let mut wanted = load_wanted_state(journal)?;
    // A delayed status must never replace a receipt or a lease reassigned to another device.
    if !matches!(wanted.assets.get(asset_id), Some(WantedAssetStatus::Leased { cid: holder, .. }) if holder == cid)
    {
        return Ok("deferred");
    }
    let (ack, next) = if status == "gone" {
        // PhotoKit local identifiers are device-scoped. An older client may report
        // another device's missing local ID as gone. Leave the ask retryable until the
        // library that scanned it reports a removal in its metadata changes.
        if !can_report_gone(&devices, cid) {
            return Ok("deferred");
        }
        ("gone", WantedAssetStatus::Gone { at: now })
    } else {
        (
            "icloud_waiting",
            WantedAssetStatus::IcloudWaiting {
                cid: cid.to_owned(),
                at: now,
            },
        )
    };
    wanted.set(asset_id.to_owned(), next);
    save_wanted_state(journal, &wanted)?;
    Ok(ack)
}

/// Count all live landed library photos in `chronicle/*/photos/`.
fn count_live_photos_in_journal(journal: &Path) -> usize {
    let chronicle = journal.join("chronicle");
    let Ok(days) = fs::read_dir(&chronicle) else {
        return 0;
    };
    let mut count = 0usize;
    for day_entry in days.filter_map(Result::ok) {
        let photos_dir = day_entry.path().join("photos");
        let Ok(segs) = fs::read_dir(&photos_dir) else {
            continue;
        };
        for seg_entry in segs.filter_map(Result::ok) {
            if seg_entry.file_type().is_ok_and(|t| t.is_dir())
                && crate::raw::listed_photo_dir(&seg_entry.path())
            {
                count += 1;
            }
        }
    }
    count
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
    let root = holding_root(journal);
    let (thinking_ready, band4_paused) = read_thinking_and_band4(journal);
    let live_in_journal = count_live_photos_in_journal(journal);
    let capable_kinds = capable_device_kinds(journal);

    if !root.is_dir() {
        let apple_live_in_journal = crate::collections::count_apple_live_photos_in_journal(journal);
        let is_off = apple_live_in_journal > 0
            || crate::collections::has_apple_library_received_history(journal)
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
                in_journal: apple_live_in_journal,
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
    let cached = load_cached_decisions(journal)?;
    let wanted = load_wanted_state(journal)?;
    let mut received = ReceivedLedgerSnapshot::load(journal)
        .unwrap_or_else(|_| ReceivedLedgerSnapshot::empty(journal));

    let has_active_choice = state.chosen_range.is_some();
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
                received.lookup(&d.id, d.cloud_id.as_deref()).ok().flatten()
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
                (None, Some(WantedAssetStatus::Gone { .. } | WantedAssetStatus::Landed { .. })) => {
                }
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

    let (top_state, substate) = if let Some(reason) = state.attention_reason.as_deref() {
        let sub = match reason {
            "access_limited" => "access_limited",
            "access_off" => "access_off",
            "smart_album_contract_failed" => "album_contract_error",
            _ => "access_off",
        };
        ("needs_attention", sub)
    } else if state.scan_active {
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
    let chronicle = journal.join("chronicle");
    if !chronicle.is_dir() {
        return Ok(LandedPhotosPage::default());
    }
    let mut months_set: BTreeSet<String> = BTreeSet::new();
    let mut all_items: Vec<(String, LandedPhotoItem)> = Vec::new();

    let day_entries = fs::read_dir(&chronicle).map_err(|e| e.to_string())?;
    for day_entry in day_entries.filter_map(Result::ok) {
        let Some(day) = day_entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if day.len() != 8 || !day.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let photos_dir = day_entry.path().join("photos");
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
