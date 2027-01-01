// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Inventory-scoped photo collections (watched folders and additional photo
//! libraries), folder event linkage, fail-closed photo receipt adapter, and
//! scoped pixel copy receipt.
//!
//! Canonical storage layout:
//! - The primary Apple PhotoKit library
//!   ([`PhotoCollectionRef::default_apple_library`], `collection_id = "photos_library"`,
//!   `provider = "apple_photokit"`) stays at `config/photos-library/` with zero
//!   migration.
//! - Every other library (`lib-<hash32>`) and every watched folder
//!   (`fld-<hash32>`) lives in an isolated directory under
//!   `config/photos-collections/<key>/` with a persistent sibling lock file
//!   `config/photos-collections/.<key>.lock` that is never unlinked.
//!
//! Strict acyclic lock hierarchy:
//! 1. `whole_journal_restore::begin_target_use` (HTTP boundary)
//! 2. `hold_source_mutation("folder")` (folder activity uploads only)
//! 3. Single collection lock (`config/photos-collections/.<key>.lock`, never two
//!    simultaneously)
//! 4. `SegmentMutation::acquire`
//! 5. `PhotoReceiptStore` leaf lock (`config/photos/received/.lock`)

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_entity::faceprints;
use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT};
use solstone_core_format::folder::is_folder_source_name;
use solstone_core_format::photo_collection::{
    CaptureTimeEvidence, CaptureTimeProvenance, CaptureTimeQualification, CloudAvailability,
    CollectionAttention, CollectionRangeEstimate, CollectionWantedItem, DeliveryMode,
    DigestEvidence, FolderInterpretation, FolderPhotoCandidate, FolderPhotoUpgradeState,
    ORIGINAL_MAX_BYTES, PHOTO_COLLECTION_CONTRACT_VERSION, PREVIEW_512_MAX_BYTES,
    PREVIEW_512_MAX_EDGE, PerDeviceAttention, PhotoCollectionCounts, PhotoCollectionRef,
    PhotoCollectionState, PhotoCollectionStatus, PhotoSegmentCoordinate, RecognizedExportHint,
    RenditionIdentity, WantedNonCopyReport, WantedNonCopyStatus,
};
use solstone_core_journal_io::locking::{FileLock, LockOptions, hold_lock};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace, create_directory_with_mode};
use solstone_core_segment::photo_observation::{PhotoTimeProvenance, library_photo_is_private};
use solstone_core_segment::photo_receipt::{
    FolderEventLink, JournalPhotoReceiptStore, OpaqueSourceRef, PhotoReceiptLookup,
    PhotoReceiptMatch, PhotoReceiptRecord, PhotoReceiptStore, PhotoSourceRef, ReceiptAliasKey,
    collection_ref_hash,
};
use solstone_core_segment::{OwnerDeletionState, PHOTOS_SOURCE, SegmentDir, owner_deletion_state};

use crate::apple_adapter::{
    SmartAlbumContractOptions, is_hidden_asset, normalize_client_platform,
    resolve_smart_album_mode, rows_contain_captured_by_me, rows_contain_recently_saved,
    select_library_rows_with_options,
};
use crate::folder_adapter::select_folder_candidates;
use crate::geo::{GeoResolver, parse_utc_ts};
use crate::holding::{
    HIGHER_FIDELITY_SCAN_ACTIVE, NON_OWNER_CATALOG_REQUIRED, SCAN_BUSY, SCAN_RESTART,
    attention_for_access, decision_in_window_ts, device_is_connected, is_client_authorized,
    others_face_check_ready_now, owner_zone_name, read_authorized_client_cids,
    read_link_device_last_seen, read_thinking_and_band4, resolve_range_bounds,
    unplaced_on_owners_day,
};
use crate::keep::CopyMetadataOverride;
use crate::raw::{
    CollectionCopyRequest as RawCollectionCopyRequest, CollectionPhotoMetadata,
    CollectionPhotoReceiptOutcome as RawCollectionPhotoReceiptOutcome, FolderReceiptLookupState,
    PhotoCopyError, ScopedSource, ScopedUpload, base_alias_for_collection,
    cancel_collection_revision as raw_cancel_collection_revision, lookup_folder_receipt_state,
    receive_scoped_upload, revision_alias_for_collection,
};
use crate::received::{PhotoReceipt, is_segment_live};
use crate::scan::{ScanOwner, require_finished_scan_batches, require_scan_owner};
use crate::selection::{
    PhotoDecision, PhotoSelectionOutput, aggregate_left_out_buckets, canonical_sha256,
    left_out_bucket,
};
use crate::types::{
    AppleSmartAlbumMode, AssetDecision, DecisionKind, DeviceState, OwnerCorrections, RangeSpec,
    ScanAssetRow, SelectionConfig, SelectionOutput, SelectionSummary, SmartAlbumCatalogEntry,
    WantedItem, WantedResponse,
};

pub const COLLECTIONS_DIR_REL: &str = "config/photos-collections";
const PRIVATE_DIR_MODE: u32 = 0o700;
const PRIVATE_FILE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };
const LOCK_TIMEOUT: Duration = Duration::from_secs(15);
const DEFAULT_LEASE_SECONDS: i64 = 300;
pub const MAX_FOLDER_BATCH_CANDIDATES: usize = 5_000;
const MAX_WANTED_LIMIT: usize = 100;

pub const COLLECTION_NOT_SET_UP: &str = "photo collection is not set up yet";
pub const COLLECTION_SCAN_INCOMPLETE: &str = "a full photo scan is not complete";
pub const COLLECTION_TURNED_OFF: &str = "photo collection is turned off";
pub const COLLECTION_NO_INTERPRETATION: &str = "photo folder interpretation is not chosen yet";
pub const COLLECTION_NO_CHOSEN_RANGE: &str = "no photo range is chosen yet";
pub const COLLECTION_CONFLICTING_RANGE: &str =
    "cannot specify more than one of range, widen_range, and initial_range";
pub const COLLECTION_UNSUPPORTED_INITIAL_RANGE: &str =
    "unsupported range for initial_range: only \"none\" is allowed";

/// Advertise folder photos by default. An explicit disable or an invalid
/// configuration leaves the folder-photo routes off.
#[must_use]
pub fn folder_photos_enabled(journal: &Path) -> bool {
    let Ok(read) = solstone_core_journal_config::read_journal_config(journal) else {
        return false;
    };
    let Some(section) = read
        .config
        .as_ref()
        .and_then(|cfg| cfg.get("folder_photos"))
    else {
        return true;
    };
    section.as_object().is_some_and(|object| {
        matches!(
            object.get("enabled"),
            None | Some(serde_json::Value::Bool(true))
        )
    })
}

/// Whether `collection` names the canonical primary Apple PhotoKit library
/// backed by `config/photos-library/`.
#[must_use]
pub fn is_default_apple_library(collection: &PhotoCollectionRef) -> bool {
    *collection == PhotoCollectionRef::default_apple_library()
}

/// Stable directory key for a non-primary collection under `config/photos-collections/`.
#[must_use]
pub fn collection_storage_key(collection: &PhotoCollectionRef) -> String {
    let hash = collection_ref_hash(collection);
    match collection {
        PhotoCollectionRef::Library { .. } => format!("lib-{}", &hash[..32]),
        PhotoCollectionRef::Folder { .. } => format!("fld-{}", &hash[..32]),
    }
}

/// Durable holding directory for `collection`.
///
/// Primary Apple PhotoKit library stays at `config/photos-library/`; every other
/// library or watched folder lives under `config/photos-collections/<key>/`.
#[must_use]
pub fn collection_root(journal: &Path, collection: &PhotoCollectionRef) -> PathBuf {
    if is_default_apple_library(collection) {
        crate::holding::holding_root(journal)
    } else {
        journal
            .join(COLLECTIONS_DIR_REL)
            .join(collection_storage_key(collection))
    }
}

fn collection_lock_path(journal: &Path, collection: &PhotoCollectionRef) -> PathBuf {
    journal
        .join(COLLECTIONS_DIR_REL)
        .join(format!(".{}.lock", collection_storage_key(collection)))
}

fn collection_turned_off_path(journal: &Path, collection: &PhotoCollectionRef) -> PathBuf {
    journal.join(COLLECTIONS_DIR_REL).join(format!(
        ".{}.turned_off.json",
        collection_storage_key(collection)
    ))
}

fn lock_collection(journal: &Path, collection: &PhotoCollectionRef) -> Result<FileLock, String> {
    let config_dir = journal.join("config");
    create_directory_with_mode(&config_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let collections_dir = journal.join(COLLECTIONS_DIR_REL);
    create_directory_with_mode(&collections_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let lock = hold_lock(
        collection_lock_path(journal, collection),
        LockOptions {
            timeout: LOCK_TIMEOUT,
            ..LockOptions::default()
        },
    )
    .map_err(|e| e.to_string())?;
    if let Some(delta) = read_json_optional::<FolderDelta>(&folder_delta_path(journal, collection))?
    {
        delta.finish(journal, collection)?;
    }
    Ok(lock)
}

fn ensure_collection_dirs(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<PathBuf, String> {
    let config_dir = journal.join("config");
    create_directory_with_mode(&config_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let base = journal.join(COLLECTIONS_DIR_REL);
    create_directory_with_mode(&base, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    let root = collection_root(journal, collection);
    create_directory_with_mode(&root, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    for sub in ["scan", "selection", "wanted"] {
        create_directory_with_mode(&root.join(sub), PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    }
    Ok(root)
}

fn write_json_private<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        create_private_ancestors(parent)?;
    }
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    atomic_replace(path, &bytes, PRIVATE_FILE).map_err(|e| e.to_string())
}

fn write_json_compact_private<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        create_private_ancestors(parent)?;
    }
    let mut bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    atomic_replace(path, &bytes, PRIVATE_FILE).map_err(|e| e.to_string())
}

fn create_private_ancestors(dir: &Path) -> Result<(), String> {
    let mut missing = Vec::new();
    let mut cursor = Some(dir);
    while let Some(current) = cursor {
        if current.exists() {
            break;
        }
        missing.push(current.to_path_buf());
        cursor = current.parent();
    }
    for path in missing.into_iter().rev() {
        create_directory_with_mode(&path, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn read_json_optional<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| format!("corrupt {}: {e}", path.display())),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("read {}: {err}", path.display())),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// ---------------------------------------------------------------------------
// Permanent Photos row classification (`5113fe48e5`)
// ---------------------------------------------------------------------------

pub(crate) struct AppleReceiptScan {
    pub(crate) has_apple_receipt: bool,
    pub(crate) degraded: bool,
    apple_by_coord: HashMap<PhotoSegmentCoordinate, bool>,
}

fn is_apple_opaque_ref(src: &OpaqueSourceRef, apple_hash: &str) -> bool {
    src.collection_hash.as_deref() == Some(apple_hash)
        || matches!(src.alias_namespace.as_str(), "asset" | "cloud")
}

fn record_has_apple_history(rec: &PhotoReceiptRecord, apple_hash: &str) -> bool {
    (rec.schema <= 1 && rec.source_refs.is_empty())
        || rec.collection_hash.as_deref() == Some(apple_hash)
        || rec
            .source_refs
            .iter()
            .any(|src| is_apple_opaque_ref(src, apple_hash))
}

pub(crate) fn scan_received_apple_classification(
    journal: &Path,
) -> (AppleReceiptScan, crate::ReceivedLedgerSnapshot) {
    let mut scan = AppleReceiptScan {
        has_apple_receipt: false,
        degraded: false,
        apple_by_coord: HashMap::new(),
    };
    let apple_hash = collection_ref_hash(&PhotoCollectionRef::default_apple_library());
    let loaded = JournalPhotoReceiptStore::new_read_only(journal).load_present_receipts();
    match loaded {
        Ok((entries, partial_error)) => {
            let mut hashes = HashSet::with_capacity(entries.len());
            let mut parsed = HashMap::with_capacity(entries.len());
            let mut by_segment: HashMap<PhotoSegmentCoordinate, HashSet<String>> = HashMap::new();
            let mut unreadable = false;
            for (hash, record) in entries {
                hashes.insert(hash.clone());
                match record {
                    Some(rec) => {
                        let apple = record_has_apple_history(&rec, &apple_hash);
                        scan.has_apple_receipt |= apple;
                        let coord = rec.coordinate();
                        *scan.apple_by_coord.entry(coord.clone()).or_default() |= apple;
                        by_segment
                            .entry(coord)
                            .or_default()
                            .extend(rec.source_refs.iter().map(|r| r.alias_namespace.clone()));
                        parsed.insert(hash, rec);
                    }
                    None => {
                        scan.has_apple_receipt = true;
                        unreadable = true;
                    }
                }
            }
            if partial_error.is_some() {
                scan.degraded = true;
                return (
                    scan,
                    crate::ReceivedLedgerSnapshot::from_hashes(journal, HashSet::new()),
                );
            }
            let namespaces = if unreadable {
                Err("photos received ledger holds an unreadable receipt".to_owned())
            } else {
                Ok(by_segment)
            };
            (
                scan,
                crate::ReceivedLedgerSnapshot::from_preloaded(journal, hashes, parsed, namespaces),
            )
        }
        Err(_) => {
            scan.degraded = true;
            (
                scan,
                crate::ReceivedLedgerSnapshot::from_hashes(journal, HashSet::new()),
            )
        }
    }
}

/// Whether `config/photos/received/` holds any legacy v1 or Apple PhotoKit
/// library receipt (ignoring folder-only, direct-import, and non-Apple receipts).
#[must_use]
pub(crate) fn has_apple_library_received_history(journal: &Path) -> bool {
    scan_received_apple_classification(journal)
        .0
        .has_apple_receipt
}

fn image_meta_is_non_apple_collection(seg_dir: &Path) -> bool {
    let Ok(bytes) = fs::read(seg_dir.join("image_meta.json")) else {
        return false;
    };
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return false;
    };
    if let Some(kind) = val.get("collection_kind").and_then(|v| v.as_str())
        && kind == "folder"
    {
        return true;
    }
    if let Some(col_val) = val.get("collection")
        && let Ok(col) = serde_json::from_value::<PhotoCollectionRef>(col_val.clone())
    {
        return !is_default_apple_library(&col);
    }
    false
}

/// Count live landed `chronicle/*/photos/` segments belonging to the primary
/// Apple Photos Library (excluding segments owned exclusively by watched folders
/// or non-primary collections), and return the set of all live `(day, segment)`
/// coordinates in `chronicle/*/photos/` so downstream lookups avoid re-stating.
#[must_use]
pub(crate) fn count_apple_live_photos_with_coords(
    journal: &Path,
    scan: &AppleReceiptScan,
) -> (usize, HashSet<(String, String)>) {
    let day_dirs: Vec<(String, PathBuf)> = solstone_core_journal_io::day_dirs(journal)
        .unwrap_or_default()
        .into_iter()
        .map(|(day, dir)| (day, dir.join("photos")))
        .collect();

    let scan_day = |(day, photos_dir): &(String, PathBuf)| -> (usize, Vec<(String, String)>) {
        let Ok(segs) = fs::read_dir(photos_dir) else {
            return (0, Vec::new());
        };
        let mut count = 0usize;
        let mut live = Vec::new();
        for seg_entry in segs.filter_map(Result::ok) {
            let seg_path = seg_entry.path();
            if !seg_entry.file_type().is_ok_and(|t| t.is_dir())
                || !crate::raw::listed_photo_dir(&seg_path)
            {
                continue;
            }
            let Some(seg_name) = seg_entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            live.push((day.clone(), seg_name.clone()));
            let coord = PhotoSegmentCoordinate {
                day: day.clone(),
                stream: PHOTOS_SOURCE.to_owned(),
                segment: seg_name,
            };
            if scan
                .apple_by_coord
                .get(&coord)
                .copied()
                .unwrap_or_else(|| !image_meta_is_non_apple_collection(&seg_path))
            {
                count += 1;
            }
        }
        (count, live)
    };

    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 8)
        .min(day_dirs.len().max(1));

    let mut total_count = 0usize;
    let mut live_coords = HashSet::new();
    if workers <= 1 || day_dirs.len() < 16 {
        for item in &day_dirs {
            let (c, coords) = scan_day(item);
            total_count += c;
            live_coords.extend(coords);
        }
    } else {
        let chunk_size = day_dirs.len().div_ceil(workers);
        let results: Vec<(usize, Vec<(String, String)>)> = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for chunk in day_dirs.chunks(chunk_size) {
                handles.push(scope.spawn(move || {
                    let mut c_sum = 0usize;
                    let mut coords = Vec::new();
                    for item in chunk {
                        let (c, local) = scan_day(item);
                        c_sum += c;
                        coords.extend(local);
                    }
                    (c_sum, coords)
                }));
            }
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        for (c, coords) in results {
            total_count += c;
            live_coords.extend(coords);
        }
    }
    (total_count, live_coords)
}

#[allow(dead_code)]
#[must_use]
pub(crate) fn count_apple_live_photos_in_journal(journal: &Path, scan: &AppleReceiptScan) -> usize {
    count_apple_live_photos_with_coords(journal, scan).0
}

// ---------------------------------------------------------------------------
// Sense pause & settlement hooks (called by raw::sense for collection photos)
// ---------------------------------------------------------------------------

fn find_collection_key_for_hash(journal: &Path, collection_hash: &str) -> Option<(String, bool)> {
    if collection_hash.len() < 32 {
        return None;
    }
    let prefix = &collection_hash[..32];
    let base = journal.join(COLLECTIONS_DIR_REL);
    for kind in ["fld", "lib"] {
        let key = format!("{kind}-{prefix}");
        if base.join(format!(".{key}.turned_off.json")).is_file() {
            return Some((key, true));
        }
        let state_path = base.join(&key).join("state.json");
        if let Ok(Some(state)) = read_json_optional::<CollectionState>(&state_path)
            && collection_ref_hash(&state.collection) == collection_hash
        {
            return Some((key, false));
        }
    }
    None
}

/// Strictly lock-free pause gate for collection-scoped photos in `raw::sense`.
/// Isolates watched-folder and scoped-library work from Apple Photos holding pause.
pub(crate) fn is_collection_paused_by_hash(
    journal: &Path,
    collection_hash: Option<&str>,
) -> Result<bool, String> {
    let Some(h) = collection_hash.map(str::trim).filter(|s| s.len() >= 32) else {
        return Ok(false);
    };
    let Some((key, turned_off)) = find_collection_key_for_hash(journal, h) else {
        return Ok(false);
    };
    if turned_off {
        return Ok(true);
    }
    let state_path = journal
        .join(COLLECTIONS_DIR_REL)
        .join(key)
        .join("state.json");
    match read_json_optional::<CollectionState>(&state_path)? {
        Some(state) => Ok(state.paused),
        None => Ok(false),
    }
}

/// Update `wanted/state.json` after `raw::sense` finishes a collection photo
/// revision (`Kept` -> `Landed`, `LeftOut` -> `OthersNoFaceMatch` / `NoiseDropped`).
///
/// Must be called strictly outside `SegmentMutation` so the global lock order
/// (`lock_collection` -> `SegmentMutation` -> `config/photos/received/.lock`)
/// remains acyclic.
pub(crate) fn record_collection_photo_settled(
    journal: &Path,
    collection_hash: &str,
    receipt_id: Option<&str>,
    kept: bool,
    left_out_reason: Option<&str>,
) -> Result<(), String> {
    let Some(rid) = receipt_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    let Some((key, turned_off)) = find_collection_key_for_hash(journal, collection_hash) else {
        return Ok(());
    };
    if turned_off {
        return Ok(());
    }
    let state_path = journal
        .join(COLLECTIONS_DIR_REL)
        .join(&key)
        .join("state.json");
    let Some(state) = read_json_optional::<CollectionState>(&state_path)? else {
        return Ok(());
    };
    let collection = state.collection;
    let _lock = lock_collection(journal, &collection)?;
    if !collection_root(journal, &collection)
        .join("state.json")
        .is_file()
    {
        return Ok(());
    }
    let mut wanted = load_collection_wanted(journal, &collection)?;
    let target_key = wanted
        .items
        .iter()
        .find_map(|(cand_id, entry)| match entry {
            CollectionWantedEntry::Received {
                receipt_id: existing,
                ..
            } if existing == rid => Some(cand_id.clone()),
            _ => None,
        });
    let Some(cand_id) = target_key else {
        return Ok(());
    };
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    if let Some(CollectionWantedEntry::Received {
        receipt_id: existing_rid,
        coordinate,
        cloud_id,
        candidate_revision,
        primary_alias,
        duplicate,
        ..
    }) = wanted.items.get(&cand_id).cloned()
    {
        if kept {
            if let Some(ref rev) = candidate_revision {
                wanted
                    .delivered_revisions
                    .insert(cand_id.clone(), rev.clone());
            }
            if let Some(ref alias) = primary_alias {
                wanted
                    .delivered_aliases
                    .insert(cand_id.clone(), alias.clone());
            }
            wanted.items.insert(
                cand_id,
                CollectionWantedEntry::Landed {
                    coordinate,
                    receipt_id: Some(existing_rid),
                    at: now_iso,
                    candidate_revision,
                    primary_alias,
                    duplicate,
                },
            );
        } else {
            let entry = if left_out_reason == Some("others_no_face_match") {
                CollectionWantedEntry::OthersNoFaceMatch {
                    candidate_revision,
                    at: now_iso,
                    reason: left_out_reason.map(str::to_owned),
                    receipt_id: Some(existing_rid),
                    cloud_id,
                }
            } else {
                CollectionWantedEntry::NoiseDropped {
                    at: now_iso,
                    receipt_id: Some(existing_rid),
                    cloud_id,
                }
            };
            wanted.items.insert(cand_id, entry);
        }
        save_collection_wanted(journal, &collection, &wanted)?;
    }
    Ok(())
}

/// Strictly read-only, lock-free pending/live custody check suitable for
/// passing into [`PhotoReceiptStore::lookup_photo_receipt`] and
/// [`PhotoReceiptStore::record_photo_receipt`].
#[must_use]
pub fn record_has_live_or_pending_custody(journal: &Path, rec: &PhotoReceiptRecord) -> bool {
    let dir = match SegmentDir::resolve(journal, &rec.day, &rec.segment, &rec.stream) {
        Ok(d) => d.path().to_owned(),
        Err(_) => return false,
    };
    if !matches!(owner_deletion_state(&dir), Ok(OwnerDeletionState::Live)) {
        // Owner trashed/erased segment suppresses re-delivery unless explicitly cleared.
        return false;
    }
    if rec.stream != PHOTOS_SOURCE {
        // Inline folder or direct-import segment that is still Live on disk.
        return dir.is_dir();
    }
    // Check library_photo_result.json when present; a LeftOut/CopyUnavailable
    // segment must never suppress a later delivery or re-enabled collection.
    if let Ok(Some(result)) =
        read_json_optional::<serde_json::Value>(&dir.join(LIBRARY_PHOTO_RESULT))
    {
        return match result["status"].as_str() {
            Some("kept") => true,
            Some("pending") => crate::raw::raw_committed(journal, &PhotoReceipt::from(rec)),
            Some("left_out" | "copy_unavailable") => false,
            _ => false,
        };
    }
    // Legacy or post-Sense kept segment without result file.
    dir.join("original.jpg").is_file()
        || dir.join("photo_observation.json").is_file()
        || (dir.join(LIBRARY_PHOTO_RAW).is_file() && dir.join(LIBRARY_PHOTO_INPUT).is_file())
}

// ---------------------------------------------------------------------------
// Per-collection durable JSON structures
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Deserialize, Serialize)]
struct CollectionState {
    schema: u32,
    collection: PhotoCollectionRef,
    display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interpretation: Option<FolderInterpretation>,
    #[serde(default)]
    keep_originals: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keep_originals_since: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chosen_range: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    range_start_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    range_end_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chosen_at: Option<String>,
    #[serde(default)]
    paused: bool,
    #[serde(default)]
    scan_active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scan_owner: Option<ScanOwner>,
    #[serde(default)]
    scan_complete: bool,
    #[serde(default)]
    scan_paused: bool,
    #[serde(default)]
    scan_items_checked: usize,
    #[serde(default)]
    scan_items_total: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scan_earliest_item_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_scan_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_valid_scan_cid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_valid_scan_mode: Option<AppleSmartAlbumMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scan_os_major: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scan_client_platform: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    selection_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attention_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attention_detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recognized_export: Option<RecognizedExportHint>,
    /// Candidates added or revised via `scan/changes` after opt-in. Eligible
    /// even under `range == "none"` or older capture dates; preserved across
    /// subsequent full rescans for surviving IDs.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    prospective_arrival_ids: BTreeSet<String>,
    /// Candidate IDs newly admitted or revised after `keep_originals` was turned
    /// on, ensuring prospective-only originals delivery.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    prospective_original_ids: BTreeSet<String>,
    /// True when this device's folder already had legacy folder activity or
    /// inline photos prior to its first photo scan.
    #[serde(default)]
    upgraded_from_existing_folder: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    updated_at: Option<String>,
}

impl CollectionState {
    fn new(collection: PhotoCollectionRef, display_name: String) -> Self {
        Self {
            schema: 1,
            collection,
            display_name,
            facet: None,
            interpretation: None,
            keep_originals: false,
            keep_originals_since: None,
            chosen_range: None,
            range_start_at: None,
            range_end_at: None,
            chosen_at: None,
            paused: false,
            scan_active: false,
            scan_owner: None,
            scan_complete: false,
            scan_paused: false,
            scan_items_checked: 0,
            scan_items_total: 0,
            scan_earliest_item_at: None,
            last_scan_at: None,
            last_valid_scan_cid: None,
            last_valid_scan_mode: None,
            scan_os_major: None,
            scan_client_platform: None,
            selection_revision: None,
            attention_code: None,
            attention_detail: None,
            recognized_export: None,
            prospective_arrival_ids: BTreeSet::new(),
            prospective_original_ids: BTreeSet::new(),
            upgraded_from_existing_folder: false,
            updated_at: None,
        }
    }

    fn is_configured(&self) -> bool {
        match &self.collection {
            PhotoCollectionRef::Folder { .. } => {
                self.interpretation.is_some() && self.chosen_range.is_some()
            }
            PhotoCollectionRef::Library { .. } => self.chosen_range.is_some(),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct CollectionDeviceRecord {
    cid: String,
    name: String,
    kind: String,
    connected: bool,
    access_state: String,
    #[serde(default)]
    waiting_count: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attention_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_seen_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_scan_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_upload_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    os_major: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_platform: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_smart_album_mode: Option<AppleSmartAlbumMode>,
}

impl CollectionDeviceRecord {
    fn to_device_state(&self) -> DeviceState {
        DeviceState {
            cid: self.cid.clone(),
            name: self.name.clone(),
            kind: self.kind.clone(),
            connected: self.connected,
            last_seen_at: self.last_seen_at.clone(),
            last_scan_at: self.last_scan_at.clone(),
            last_upload_at: self.last_upload_at.clone(),
            access_state: self.access_state.clone(),
            icloud_waiting_count: self.waiting_count,
            os_major: self.os_major,
            client_platform: self.client_platform.clone(),
            max_smart_album_mode: self.max_smart_album_mode,
            attention_reason: None,
            attention_detail: None,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct CollectionDevicesFile {
    schema: u32,
    devices: BTreeMap<String, CollectionDeviceRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct FolderScanBatchFile {
    batch_index: u32,
    candidates: Vec<FolderPhotoCandidate>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct LibraryScanBatchFile {
    batch_index: u32,
    rows: Vec<ScanAssetRow>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum CollectionWantedEntry {
    Leased {
        cid: String,
        wanted_revision: String,
        delivery_mode: DeliveryMode,
        leased_at: String,
        expires_at: String,
    },
    Received {
        receipt_id: String,
        wanted_revision: String,
        delivery_mode: DeliveryMode,
        coordinate: PhotoSegmentCoordinate,
        received_at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_sha256: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_bytes: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cloud_id: Option<String>,
        #[serde(default)]
        conditional: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        candidate_revision: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        primary_alias: Option<ReceiptAliasKey>,
        #[serde(default)]
        duplicate: bool,
    },
    Landed {
        coordinate: PhotoSegmentCoordinate,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt_id: Option<String>,
        at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        candidate_revision: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        primary_alias: Option<ReceiptAliasKey>,
        #[serde(default)]
        duplicate: bool,
    },
    NonCopy {
        status: WantedNonCopyStatus,
        cid: String,
        wanted_revision: String,
        at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        current_revision: Option<String>,
    },
    NoiseDropped {
        at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cloud_id: Option<String>,
    },
    OthersNoFaceMatch {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        candidate_revision: Option<String>,
        at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cloud_id: Option<String>,
    },
    Gone {
        at: String,
    },
}

impl CollectionWantedEntry {
    fn face_miss(&self, decision: &PhotoDecision, revision: Option<&str>) -> bool {
        decision.decision == DecisionKind::StageOthersFaceCheck
            && matches!(self, Self::OthersNoFaceMatch { candidate_revision, .. }
                if candidate_revision.as_deref().is_none_or(|rev| Some(rev) == revision))
    }

    fn is_gone(&self) -> bool {
        matches!(
            self,
            Self::Gone { .. }
                | Self::NonCopy {
                    status: WantedNonCopyStatus::Gone,
                    ..
                }
        )
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct CollectionWantedStateFile {
    schema: u32,
    items: BTreeMap<String, CollectionWantedEntry>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    delivered_revisions: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    delivered_aliases: BTreeMap<String, ReceiptAliasKey>,
}

impl CollectionWantedStateFile {
    fn clear_gone_for_ids<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) -> bool {
        let mut dirty = false;
        for id in ids {
            if self
                .items
                .get(id)
                .is_some_and(CollectionWantedEntry::is_gone)
            {
                self.items.remove(id);
                dirty = true;
            }
        }
        dirty
    }

    fn delivered_revision(&self, candidate_id: &str) -> Option<&str> {
        if let Some(rev) = self.delivered_revisions.get(candidate_id) {
            return Some(rev.as_str());
        }
        match self.items.get(candidate_id) {
            Some(
                CollectionWantedEntry::Received {
                    candidate_revision: Some(rev),
                    ..
                }
                | CollectionWantedEntry::Landed {
                    candidate_revision: Some(rev),
                    ..
                },
            ) => Some(rev.as_str()),
            _ => None,
        }
    }

    fn delivered_alias(&self, candidate_id: &str) -> Option<&ReceiptAliasKey> {
        if let Some(alias) = self.delivered_aliases.get(candidate_id) {
            return Some(alias);
        }
        match self.items.get(candidate_id) {
            Some(
                CollectionWantedEntry::Received {
                    primary_alias: Some(alias),
                    ..
                }
                | CollectionWantedEntry::Landed {
                    primary_alias: Some(alias),
                    ..
                },
            ) => Some(alias),
            _ => None,
        }
    }

    fn is_edited_new_revision(&self, candidate_id: &str, current_revision: Option<&str>) -> bool {
        matches!(
            (self.delivered_revision(candidate_id), current_revision),
            (Some(prev), Some(curr)) if prev != curr
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct StoredFolderEventLink {
    device_cid: String,
    folder_id: String,
    relative_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    item_id: Option<String>,
    event_day: String,
    event_segment: String,
    updated_at: String,
    #[serde(default)]
    removed: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FolderEventLinksFile {
    schema: u32,
    links: BTreeMap<String, StoredFolderEventLink>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct TurnedOffMarker {
    turned_off_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    collection: Option<PhotoCollectionRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    device_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    facet: Option<String>,
}

/// Disjoint per-candidate availability & non-copy breakdown for dashboard UI.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct FolderPhotoAvailabilityBreakdown {
    pub cloud_only: u64,
    pub offline_referenced: u64,
    pub unavailable: u64,
    pub cloud_waiting: u64,
    pub unsupported_original: u64,
}

/// Exact reviewable `DecisionKind::LeftOut` candidate counts matching
/// [`list_folder_review_candidates`].
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct FolderPhotoReviewableCounts {
    pub undated: u64,
    pub uncertain: u64,
    pub left_out: u64,
}

/// Dashboard-only details paired with [`PhotoCollectionStatus`] in a single
/// read-only pass (keeps OpenAPI `PhotoCollectionStatus` wire fields stable).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct FolderPhotoDashboardDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_range: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_start_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    pub scan_items_checked: usize,
    pub scan_items_total: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_scan_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_upload_at: Option<String>,
    pub duplicates_matched: u64,
    pub availability_breakdown: FolderPhotoAvailabilityBreakdown,
    pub extra_kept_by_range: BTreeMap<String, u64>,
    pub reviewable_counts: FolderPhotoReviewableCounts,
    pub upgraded_from_existing_folder: bool,
    pub thinking_ready: bool,
    pub band4_paused: bool,
}

// ---------------------------------------------------------------------------
// Public request & response types for HTTP routes and callers
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct FolderScanStartRequest {
    pub folder_id: String,
    pub scan_id: Option<String>,
    pub activate: bool,
    pub display_name: Option<String>,
    pub device_name: Option<String>,
    pub device_kind: Option<String>,
    pub access_state: String,
    pub total_items: usize,
    pub interpretation: Option<FolderInterpretation>,
    pub keep_originals: Option<bool>,
    pub facet: Option<String>,
    pub recognized_export: Option<RecognizedExportHint>,
}

#[derive(Clone, Debug, Default)]
pub struct FolderStatusUpdateRequest {
    pub folder_id: String,
    pub display_name: Option<String>,
    pub device_name: Option<String>,
    pub device_kind: Option<String>,
    pub access_state: Option<String>,
    pub attention_code: Option<String>,
    pub attention_detail: Option<String>,
    pub waiting_count: Option<u64>,
    pub scan_paused: Option<bool>,
    pub source_enabled: Option<bool>,
    pub recognized_export: Option<RecognizedExportHint>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct FolderConfigureRequest {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub interpretation: Option<FolderInterpretation>,
    #[serde(default)]
    pub keep_originals: Option<bool>,
    #[serde(default)]
    pub range: Option<RangeSpec>,
    #[serde(default)]
    pub widen_range: Option<RangeSpec>,
    #[serde(default)]
    pub initial_range: Option<RangeSpec>,
    #[serde(default)]
    pub paused: Option<bool>,
    #[serde(default)]
    pub turn_off: bool,
    #[serde(default)]
    pub keep_candidate_ids: Vec<String>,
    #[serde(default)]
    pub drop_candidate_ids: Vec<String>,
    /// Omit to preserve the folder's assignment, or send null to remove it.
    #[serde(default, deserialize_with = "deserialize_facet_change")]
    pub facet: Option<Option<String>>,
}

fn deserialize_facet_change<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CollectionWantedResponse {
    pub collection: PhotoCollectionRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection_revision: Option<String>,
    pub backpressured: bool,
    pub paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    pub remaining: usize,
    pub wanted: Vec<CollectionWantedItem>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FolderReviewCandidate {
    pub candidate_id: String,
    pub item_id: String,
    pub relative_path: String,
    pub bucket: String,
    pub reason: String,
    pub detail: String,
    pub owner_marked: bool,
    #[serde(default)]
    pub owner_marks: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_date: Option<String>,
    pub availability: CloudAvailability,
}

/// Scoped photo copy request handled by [`receive_collection_photo_copy`],
/// wrapping [`crate::raw::CollectionCopyRequest`] with collection coordination
/// metadata.
pub struct CollectionPhotoCopyRequest<'a> {
    pub collection: &'a PhotoCollectionRef,
    pub submitter_cid: &'a str,
    pub device_name: Option<&'a str>,
    pub candidate_id: &'a str,
    pub submitter_local_id: Option<&'a str>,
    pub cloud_id: Option<&'a str>,
    pub wanted_revision: Option<&'a str>,
    pub delivery_mode: DeliveryMode,
    pub rendition: RenditionIdentity,
    pub sender_original_sha256: Option<&'a str>,
    pub facet: Option<&'a str>,
    pub folder_event_link: Option<FolderEventLink>,
    pub conditional_face_check: bool,
    pub bytes: &'a [u8],
    pub submitted_filename: &'a str,
    pub overrides: Option<&'a CopyMetadataOverride>,
    /// Optional owner time zone supplied by callers that already resolved
    /// `solstone_core_journal_config::owner_zone`.
    pub owner_zone: Option<&'a TimeZone>,
    /// Optional clock override in Unix milliseconds (defaults to `Timestamp::now()`).
    pub now_ms: Option<i64>,
}

/// Outcome returned by [`receive_collection_photo_copy`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionPhotoCopyOutcome {
    pub receipt_id: String,
    pub coordinate: PhotoSegmentCoordinate,
    pub duplicate: bool,
    pub settled: bool,
    pub rendition: RenditionIdentity,
    pub digests: DigestEvidence,
    pub delivery_mode: DeliveryMode,
    pub written_filename: String,
    pub payload_sha256: String,
}

// ---------------------------------------------------------------------------
// Internal helpers: owner timezone, local_iso normalization, eligibility
// ---------------------------------------------------------------------------

fn resolve_owner_zone(journal: &Path, fallback: Option<&TimeZone>) -> TimeZone {
    if let Ok(bytes) = fs::read(journal.join("config/journal.json"))
        && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes)
        && let Some(tz_name) = val
            .get("identity")
            .and_then(|i| i.get("timezone"))
            .and_then(|t| t.as_str())
        && let Some(zone) = solstone_core_time::zone(tz_name.trim())
    {
        return zone;
    }
    if let Some(zone) = fallback {
        return zone.clone();
    }
    if let Ok(raw) = std::env::var("TZ")
        && let Some(zone) = solstone_core_time::zone(raw.trim().trim_start_matches(':'))
    {
        return zone;
    }
    TimeZone::UTC
}

/// Normalize `Day` (`YYYY-MM-DD`) and `Minute` (`YYYY-MM-DDTHH:MM[Z|±HH:MM]`)
/// local ISO strings to second precision so `solstone_core_import::parse_client_captured_at`
/// always places the photo on its exact capture day.
#[must_use]
pub(crate) fn normalize_local_iso_for_import(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() == 10 && trimmed.as_bytes()[4] == b'-' && trimmed.as_bytes()[7] == b'-' {
        return format!("{trimmed}T00:00:00");
    }
    if trimmed.len() == 16 && trimmed.as_bytes()[10] == b'T' && trimmed.as_bytes()[13] == b':' {
        return format!("{trimmed}:00");
    }
    if trimmed.len() > 16
        && trimmed.as_bytes()[10] == b'T'
        && trimmed.as_bytes()[13] == b':'
        && matches!(trimmed.as_bytes()[16], b'Z' | b'z' | b'+' | b'-')
    {
        return format!("{}:00{}", &trimmed[..16], &trimmed[16..]);
    }
    trimmed.to_owned()
}

/// Filter a folder photo attention code to genuine owner-actionable faults only.
///
/// Unplugged external drives (`volume_offline`) and unknown/uninitialized access states
/// (`not_determined`, `unavailable`, `unknown`) stay calm rather than alarming red.
fn normalize_folder_attention_code(code: Option<&str>) -> Option<String> {
    let trimmed = code.map(str::trim).filter(|s| !s.is_empty())?;
    if matches!(
        trimmed,
        "volume_offline" | "unavailable" | "not_determined" | "unknown"
    ) {
        return None;
    }
    Some(trimmed.to_owned())
}

fn attention_for_folder_access(access_state: &str, explicit_code: Option<&str>) -> Option<String> {
    if let Some(code) = explicit_code.map(str::trim).filter(|s| !s.is_empty()) {
        return normalize_folder_attention_code(Some(code));
    }
    match access_state {
        "authorized" | "" | "unavailable" => None,
        "limited" => Some("access_limited".to_owned()),
        "denied" | "restricted" | "revoked" => Some("grant_lost".to_owned()),
        "missing" | "folder_missing" => Some("folder_missing".to_owned()),
        _ => None,
    }
}

fn compute_selection_revision(
    decisions: &[PhotoDecision],
    interpretation: Option<FolderInterpretation>,
    corrections: &OwnerCorrections,
) -> String {
    let payload = serde_json::json!({
        "interpretation": interpretation,
        "corrections": corrections,
        "decisions": decisions.iter().map(|d| (&d.id, d.decision, &d.reason, d.captured_ts.to_bits())).collect::<Vec<_>>(),
    });
    format!("srev-{}", &canonical_sha256(&payload)[..16])
}

fn compute_library_selection_revision(
    decisions: &[AssetDecision],
    corrections: &OwnerCorrections,
) -> String {
    let payload = serde_json::json!({
        "corrections": corrections,
        "decisions": decisions.iter().map(|d| (&d.id, d.decision, &d.reason, d.captured_ts.to_bits())).collect::<Vec<_>>(),
    });
    format!("srev-{}", &canonical_sha256(&payload)[..16])
}

/// Deterministic opaque server token echoed back on upload and non-copy reports.
#[must_use]
pub fn compute_wanted_revision(
    selection_revision: &str,
    candidate_id: &str,
    delivery_mode: DeliveryMode,
    candidate_revision: Option<&str>,
) -> String {
    let mut h = Sha256::new();
    h.update(b"wrev:v1:");
    h.update(selection_revision.as_bytes());
    h.update(b"\0");
    h.update(candidate_id.as_bytes());
    h.update(b"\0");
    h.update(match delivery_mode {
        DeliveryMode::Preview512 => b"preview_512".as_slice(),
        DeliveryMode::Original => b"original".as_slice(),
    });
    h.update(b"\0");
    if let Some(rev) = candidate_revision {
        h.update(rev.as_bytes());
    }
    let hex = format!("{:x}", h.finalize());
    format!("wrev-{}", &hex[..16])
}

/// Single shared eligibility predicate used identically by leasing, copy
/// receipt validation, and status `history_estimates`.
fn candidate_is_eligible_for_choice(
    decision: &PhotoDecision,
    state: &CollectionState,
    corrections: &OwnerCorrections,
    face_active: bool,
    start_ts: Option<f64>,
    end_ts: Option<f64>,
) -> bool {
    let decision_ok = match decision.decision {
        DecisionKind::Keep => true,
        DecisionKind::StageOthersFaceCheck => face_active,
        DecisionKind::LeftOut => false,
    };
    if !decision_ok {
        return false;
    }
    if corrections.keep_assets.iter().any(|id| id == &decision.id) {
        return true;
    }
    if state.prospective_arrival_ids.contains(&decision.id) {
        return true;
    }
    if decision.time_qualification == CaptureTimeQualification::Missing {
        return false;
    }
    decision_in_window_ts(decision.captured_ts, start_ts, end_ts)
}

fn desired_delivery_mode(state: &CollectionState, candidate_id: &str) -> DeliveryMode {
    if !state.keep_originals {
        return DeliveryMode::Preview512;
    }
    if state.keep_originals_since.is_none() || state.prospective_original_ids.contains(candidate_id)
    {
        DeliveryMode::Original
    } else {
        DeliveryMode::Preview512
    }
}

fn load_collection_state(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<Option<CollectionState>, String> {
    read_json_optional(&collection_root(journal, collection).join("state.json"))
}

fn save_collection_state(
    journal: &Path,
    collection: &PhotoCollectionRef,
    state: &CollectionState,
) -> Result<(), String> {
    write_json_private(
        &collection_root(journal, collection).join("state.json"),
        state,
    )
}

fn load_collection_devices(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<CollectionDevicesFile, String> {
    Ok(
        read_json_optional(&collection_root(journal, collection).join("devices.json"))?.unwrap_or(
            CollectionDevicesFile {
                schema: 1,
                devices: BTreeMap::new(),
            },
        ),
    )
}

fn save_collection_devices(
    journal: &Path,
    collection: &PhotoCollectionRef,
    devices: &CollectionDevicesFile,
) -> Result<(), String> {
    write_json_private(
        &collection_root(journal, collection).join("devices.json"),
        devices,
    )
}

fn load_collection_corrections(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<OwnerCorrections, String> {
    Ok(read_json_optional(
        &collection_root(journal, collection).join("selection/corrections.json"),
    )?
    .unwrap_or_else(|| OwnerCorrections {
        version: 1,
        ..OwnerCorrections::default()
    }))
}

fn save_collection_corrections(
    journal: &Path,
    collection: &PhotoCollectionRef,
    corrections: &OwnerCorrections,
) -> Result<(), String> {
    write_json_private(
        &collection_root(journal, collection).join("selection/corrections.json"),
        corrections,
    )
}

fn load_collection_wanted(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<CollectionWantedStateFile, String> {
    Ok(
        read_json_optional(&collection_root(journal, collection).join("wanted/state.json"))?
            .unwrap_or(CollectionWantedStateFile {
                schema: 1,
                items: BTreeMap::new(),
                delivered_revisions: BTreeMap::new(),
                delivered_aliases: BTreeMap::new(),
            }),
    )
}

fn save_collection_wanted(
    journal: &Path,
    collection: &PhotoCollectionRef,
    wanted: &CollectionWantedStateFile,
) -> Result<(), String> {
    write_json_compact_private(
        &collection_root(journal, collection).join("wanted/state.json"),
        wanted,
    )
}

fn load_folder_candidates(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<Vec<FolderPhotoCandidate>, String> {
    check_folder_delta(journal, collection)?;
    read_folder_batches(journal, collection, true)
}

fn read_folder_batches(
    journal: &Path,
    collection: &PhotoCollectionRef,
    strict: bool,
) -> Result<Vec<FolderPhotoCandidate>, String> {
    let scan_dir = collection_root(journal, collection).join("scan");
    let exists = if strict {
        crate::cleanup_entry(&scan_dir, true)?
    } else {
        scan_dir.is_dir()
    };
    if !exists {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(&scan_dir).map_err(|e| e.to_string())? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) if strict => return Err(e.to_string()),
            Err(_) => continue,
        };
        if entry
            .file_name()
            .to_str()
            .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
        {
            if strict {
                crate::cleanup_entry(&entry.path(), false)?;
            }
            files.push(entry.path());
        }
    }
    files.sort();
    let mut by_id: BTreeMap<String, FolderPhotoCandidate> = BTreeMap::new();
    for path in files {
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let batch: FolderScanBatchFile = serde_json::from_slice(&bytes)
            .map_err(|e| format!("corrupt folder scan batch {}: {e}", path.display()))?;
        for cand in batch.candidates {
            if !cand.hidden {
                by_id.insert(cand.candidate_id.clone(), cand);
            }
        }
    }
    Ok(by_id.into_values().collect())
}

// The delta owns the complete postimage until every projection is durable.
// Readers cannot treat partially replaced chunks as a finished scan.
#[derive(Serialize, Deserialize)]
struct FolderDelta {
    devices: CollectionDevicesFile,
    candidates: Vec<FolderPhotoCandidate>,
    state: CollectionState,
    wanted: Option<CollectionWantedStateFile>,
    cancelled: Vec<(String, Option<String>, CollectionWantedEntry)>,
}

fn folder_delta_path(journal: &Path, collection: &PhotoCollectionRef) -> PathBuf {
    collection_root(journal, collection).join("folder-delta.json")
}

fn check_folder_delta(journal: &Path, collection: &PhotoCollectionRef) -> Result<(), String> {
    if folder_delta_path(journal, collection)
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Err(SCAN_BUSY.to_owned());
    }
    Ok(())
}

impl FolderDelta {
    fn finish(mut self, journal: &Path, collection: &PhotoCollectionRef) -> Result<String, String> {
        let PhotoCollectionRef::Folder { device_cid, .. } = collection else {
            return Err(SCAN_RESTART.into());
        };
        if &self.state.collection != collection
            || self.candidates.len() != self.state.scan_items_checked
        {
            return Err(SCAN_RESTART.into());
        }
        for (rid, local_id, entry) in &self.cancelled {
            if let CollectionWantedEntry::Received {
                receipt_id,
                coordinate,
                candidate_revision,
                primary_alias,
                ..
            } = entry
            {
                cancel_pending_entry(
                    journal,
                    collection,
                    device_cid,
                    rid,
                    local_id.as_deref(),
                    candidate_revision.as_deref(),
                    primary_alias.as_ref(),
                    coordinate,
                    receipt_id,
                    "selection_changed",
                )?;
            }
        }
        rewrite_folder_batches(journal, collection, &self.candidates)?;
        if let Some(wanted) = self.wanted {
            save_collection_wanted(journal, collection, &wanted)?;
        }
        rebuild_folder_selection_locked(journal, collection, &self.candidates, &mut self.state)?;
        #[cfg(test)]
        if crate::holding::FAIL_GENERATION_AFTER_BATCHES.with(std::cell::Cell::get)
            == Some(usize::MAX)
        {
            return Err("interrupted before state".into());
        }
        save_collection_devices(journal, collection, &self.devices)?;
        save_collection_state(journal, collection, &self.state)?;
        fs::remove_file(folder_delta_path(journal, collection)).map_err(|e| e.to_string())?;
        Ok(self.state.selection_revision.unwrap_or_default())
    }
}

fn rewrite_folder_batches(
    journal: &Path,
    collection: &PhotoCollectionRef,
    candidates: &[FolderPhotoCandidate],
) -> Result<(), String> {
    let scan_dir = collection_root(journal, collection).join("scan");
    create_directory_with_mode(&scan_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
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
    for (idx, chunk) in candidates.chunks(1_000).enumerate() {
        #[cfg(test)]
        if crate::holding::FAIL_GENERATION_AFTER_BATCHES.with(std::cell::Cell::get) == Some(idx) {
            return Err("interrupted folder batch".into());
        }
        write_json_compact_private(
            &scan_dir.join(format!("batch-{idx:06}.json")),
            &FolderScanBatchFile {
                batch_index: idx as u32,
                candidates: chunk.to_vec(),
            },
        )?;
    }
    Ok(())
}

fn load_folder_decisions(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<Vec<PhotoDecision>, String> {
    check_folder_delta(journal, collection)?;
    Ok(
        read_json_optional(&collection_root(journal, collection).join("selection/decisions.json"))?
            .unwrap_or_default(),
    )
}

fn write_folder_selection_outputs(
    journal: &Path,
    collection: &PhotoCollectionRef,
    out: &PhotoSelectionOutput,
) -> Result<(), String> {
    let sel_dir = collection_root(journal, collection).join("selection");
    create_directory_with_mode(&sel_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    write_json_private(&sel_dir.join("summary.json"), &out.summary)?;
    write_json_compact_private(&sel_dir.join("decisions.json"), &out.decisions)?;
    write_json_compact_private(&sel_dir.join("left_out.json"), &out.left_out)?;
    write_json_compact_private(&sel_dir.join("moments.json"), &out.moments)?;
    write_json_compact_private(&sel_dir.join("routine_places.json"), &out.routine_places)?;
    Ok(())
}

fn load_event_links(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<FolderEventLinksFile, String> {
    Ok(
        read_json_optional(&collection_root(journal, collection).join("event_links.json"))?
            .unwrap_or(FolderEventLinksFile {
                schema: 1,
                links: BTreeMap::new(),
            }),
    )
}

fn save_event_links(
    journal: &Path,
    collection: &PhotoCollectionRef,
    links: &FolderEventLinksFile,
) -> Result<(), String> {
    write_json_private(
        &collection_root(journal, collection).join("event_links.json"),
        links,
    )
}

// ---------------------------------------------------------------------------
// Cancellation of pending raw segments via raw::cancel_collection_revision
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn cancel_pending_entry(
    journal: &Path,
    collection: &PhotoCollectionRef,
    submitter_cid: &str,
    cand_id: &str,
    folder_item_id: Option<&str>,
    candidate_revision: Option<&str>,
    stored_primary_alias: Option<&ReceiptAliasKey>,
    coordinate: &PhotoSegmentCoordinate,
    receipt_id: &str,
    reason: &str,
) -> Result<(), String> {
    // A linked direct import owns its own segment. The collection has
    // no pending library input there and may only release its reference.
    if coordinate.stream == "import.image" {
        SegmentDir::resolve(
            journal,
            &coordinate.day,
            &coordinate.segment,
            &coordinate.stream,
        )
        .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if let Some(alias) = stored_primary_alias {
        raw_cancel_collection_revision(journal, coordinate, receipt_id, alias, reason)?;
    }
    let local_id = folder_item_id.unwrap_or(cand_id);
    let base_alias = base_alias_for_collection(collection, submitter_cid, local_id);
    if stored_primary_alias != Some(&base_alias) {
        raw_cancel_collection_revision(journal, coordinate, receipt_id, &base_alias, reason)?;
    }
    if let Some(rev) = candidate_revision {
        let rev_alias = revision_alias_for_collection(collection, submitter_cid, local_id, rev);
        if stored_primary_alias != Some(&rev_alias) {
            raw_cancel_collection_revision(journal, coordinate, receipt_id, &rev_alias, reason)?;
        }
    }
    Ok(())
}

fn withdrawn_copy(proof: &serde_json::Value) -> bool {
    proof["status"] == "left_out"
        && matches!(
            proof["reason"].as_str(),
            Some("selection_changed" | "source_off")
        )
}

// Only positive evidence against this particular receipt can reopen it.
// The receipt lookup has already excluded live copies and owner deletions.
fn folder_copy_unavailable(
    journal: &Path,
    coordinate: &PhotoSegmentCoordinate,
    receipt_id: &str,
    keep: bool,
) -> Result<bool, String> {
    if coordinate.stream != PHOTOS_SOURCE {
        return Ok(false);
    }
    let dir = SegmentDir::resolve(journal, &coordinate.day, &coordinate.segment, PHOTOS_SOURCE)
        .map_err(|e| e.to_string())?;
    let path = dir.path();
    if !matches!(owner_deletion_state(path), Ok(OwnerDeletionState::Live)) {
        return Ok(false);
    }
    let Some(proof) = read_json_optional::<serde_json::Value>(&path.join(LIBRARY_PHOTO_RESULT))?
    else {
        return Ok(false);
    };
    match proof["status"].as_str() {
        Some("copy_unavailable") => Ok(proof["receipt_id"].as_str() == Some(receipt_id)),
        Some("left_out")
            if withdrawn_copy(&proof) || (keep && proof["reason"] == "others_no_face_match") =>
        {
            Ok(proof["receipt_id"].as_str() == Some(receipt_id))
        }
        // The pending marker is a fixed tag. Its matching ID is in the input.
        Some("pending") => crate::raw::pending_pixels_missing(journal, path, receipt_id),
        _ => Ok(false),
    }
}

fn cancel_all_pending_collection_revisions(
    journal: &Path,
    collection: &PhotoCollectionRef,
    candidates_by_id: &BTreeMap<String, FolderPhotoCandidate>,
    wanted: &CollectionWantedStateFile,
    reason: &str,
) -> Result<(), String> {
    for (cand_id, entry) in &wanted.items {
        if let CollectionWantedEntry::Received {
            receipt_id,
            coordinate,
            candidate_revision,
            primary_alias,
            ..
        } = entry
        {
            cancel_pending_entry(
                journal,
                collection,
                "",
                cand_id,
                candidates_by_id.get(cand_id).map(|c| c.item_id.as_str()),
                candidate_revision.as_deref(),
                primary_alias.as_ref(),
                coordinate,
                receipt_id,
                reason,
            )?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Watched-folder collection lifecycle
// ---------------------------------------------------------------------------

fn rebuild_folder_selection_locked(
    journal: &Path,
    collection: &PhotoCollectionRef,
    candidates: &[FolderPhotoCandidate],
    state: &mut CollectionState,
) -> Result<PhotoSelectionOutput, String> {
    let interpretation = state.interpretation.unwrap_or(FolderInterpretation::Mixed);
    let corrections = load_collection_corrections(journal, collection)?;
    let out = select_folder_candidates(
        candidates,
        interpretation,
        &SelectionConfig::v2(),
        &corrections,
        &owner_zone_name(journal),
        GeoResolver::shared(),
    );
    write_folder_selection_outputs(journal, collection, &out)?;
    state.selection_revision = Some(compute_selection_revision(
        &out.decisions,
        state.interpretation,
        &corrections,
    ));
    Ok(out)
}

/// Begin a full metadata-only scan for a watched folder `(cid, folder_id)`.
pub fn folder_scan_start(
    journal: &Path,
    cid: &str,
    req: FolderScanStartRequest,
) -> Result<PhotoCollectionRef, String> {
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: req.folder_id.clone(),
    };
    collection.validate().map_err(|e| e.0)?;

    let _lock = lock_collection(journal, &collection)?;
    let turned_off_path = collection_turned_off_path(journal, &collection);
    if !req.activate && turned_off_path.is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }

    let now_ts = Timestamp::now();
    let now_iso = solstone_core_time::utc_rfc3339(now_ts);
    let existing = load_collection_state(journal, &collection)?;
    if let Some(ref st) = existing
        && st.scan_active
        && let Some(ref owner) = st.scan_owner
    {
        if owner.cid != cid && owner.active(now_ts) {
            return Err(SCAN_BUSY.to_owned());
        }
        if owner.cid == cid
            && req.scan_id.is_some()
            && owner.scan_id.as_deref() == req.scan_id.as_deref()
        {
            return Ok(collection);
        }
    }

    if req.activate {
        match fs::remove_file(&turned_off_path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("enable folder photo collection: {e}")),
        }
    }

    let root = ensure_collection_dirs(journal, &collection)?;
    let default_name = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&req.folder_id)
        .to_owned();
    let is_fresh_collection = existing.is_none();
    let mut state =
        existing.unwrap_or_else(|| CollectionState::new(collection.clone(), default_name.clone()));
    if is_fresh_collection {
        state.upgraded_from_existing_folder =
            detect_preexisting_folder_for_device(journal, cid, &req.folder_id);
    }
    if let Some(name) = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        state.display_name = name.to_owned();
    }
    if state.interpretation.is_none() && req.interpretation.is_some() {
        state.interpretation = req.interpretation;
    }
    if is_fresh_collection
        && let Some(keep_orig) = req.keep_originals
        && keep_orig != state.keep_originals
    {
        state.keep_originals = keep_orig;
        if keep_orig {
            state.keep_originals_since = Some(now_iso.clone());
        }
    }
    if req.facet.is_some() {
        state.facet = req.facet;
    }
    if req.recognized_export.is_some() {
        state.recognized_export = req.recognized_export;
    }

    // Revoke previous scan attempt before clearing batch files.
    state.scan_active = true;
    state.scan_owner = None;
    save_collection_state(journal, &collection, &state)?;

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

    let mut devices = load_collection_devices(journal, &collection)?;
    let dev = devices.devices.entry(cid.to_owned()).or_default();
    dev.cid = cid.to_owned();
    if let Some(name) = req
        .device_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        dev.name = name.to_owned();
    } else if dev.name.is_empty() {
        dev.name = cid.to_owned();
    }
    if let Some(kind) = req
        .device_kind
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        dev.kind = kind.to_owned();
    } else if dev.kind.is_empty() {
        dev.kind = "linux".to_owned();
    }
    dev.connected = true;
    dev.access_state = req.access_state.clone();
    dev.attention_code = attention_for_folder_access(&req.access_state, None);
    dev.last_seen_at = Some(now_iso.clone());
    save_collection_devices(journal, &collection, &devices)?;

    state.scan_owner = Some(ScanOwner::new(cid, req.scan_id, &now_iso));
    state.scan_earliest_item_at = None;
    state.scan_paused = false;
    state.scan_items_checked = 0;
    state.scan_items_total = req.total_items;
    state.attention_code = attention_for_folder_access(&req.access_state, None);
    state.attention_detail = None;
    state.updated_at = Some(now_iso);
    save_collection_state(journal, &collection, &state)?;
    Ok(collection)
}

/// Append one metadata-only batch of folder candidates (max 5,000; hidden dropped).
pub fn folder_scan_batch(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    scan_id: Option<&str>,
    batch_index: u32,
    candidates: Vec<FolderPhotoCandidate>,
    items_checked: Option<usize>,
) -> Result<usize, String> {
    if candidates.len() > MAX_FOLDER_BATCH_CANDIDATES {
        return Err(format!(
            "scan batch exceeds {MAX_FOLDER_BATCH_CANDIDATES} candidates ({})",
            candidates.len()
        ));
    }
    for cand in &candidates {
        cand.validate().map_err(|e| e.0)?;
    }
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    collection.validate().map_err(|e| e.0)?;

    let _lock = lock_collection(journal, &collection)?;
    if collection_turned_off_path(journal, &collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let mut state =
        load_collection_state(journal, &collection)?.ok_or_else(|| SCAN_RESTART.to_owned())?;
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let owner = require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?;

    let filtered: Vec<FolderPhotoCandidate> =
        candidates.into_iter().filter(|c| !c.hidden).collect();
    let accepted = filtered.len();
    let root = ensure_collection_dirs(journal, &collection)?;
    let batch_path = root.join(format!("scan/batch-{batch_index:06}.json"));
    if owner.seed_legacy_batch(batch_index, || {
        Ok(read_json_optional::<FolderScanBatchFile>(&batch_path)?
            .map(|batch| batch.candidates.iter().filter(|r| !r.hidden).count()))
    }) {
        save_collection_state(journal, &collection, &state)?;
    }
    write_json_compact_private(
        &batch_path,
        &FolderScanBatchFile {
            batch_index,
            candidates: filtered,
        },
    )?;

    state.scan_paused = false;
    let checked = require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?
        .record_batch(
            batch_index,
            accepted,
            state.scan_items_checked,
            items_checked,
            &now_iso,
        );
    state.scan_items_checked = checked;
    if state.scan_items_total < state.scan_items_checked {
        state.scan_items_total = state.scan_items_checked;
    }
    state.updated_at = Some(now_iso.clone());
    save_collection_state(journal, &collection, &state)?;

    let mut devices = load_collection_devices(journal, &collection)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso);
        save_collection_devices(journal, &collection, &devices)?;
    }
    Ok(accepted)
}

/// Complete a watched-folder scan (including 0-item / 0-batch scans), run
/// deterministic folder selection, and return `(selection_revision, status)`.
#[allow(clippy::too_many_arguments)]
pub fn folder_scan_finish(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    scan_id: Option<&str>,
    items_checked: Option<usize>,
    earliest_item_at: Option<String>,
    access_state: Option<&str>,
    waiting_count: Option<u64>,
    recognized_export: Option<RecognizedExportHint>,
    store: &dyn PhotoReceiptStore,
) -> Result<(String, PhotoCollectionStatus), String> {
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    collection.validate().map_err(|e| e.0)?;

    let lock = lock_collection(journal, &collection)?;
    if collection_turned_off_path(journal, &collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let mut state =
        load_collection_state(journal, &collection)?.ok_or_else(|| SCAN_RESTART.to_owned())?;
    require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?;

    let now_ts = Timestamp::now();
    let now_iso = solstone_core_time::utc_rfc3339(now_ts);
    let candidates = load_folder_candidates(journal, &collection)?;
    let surviving_ids: BTreeSet<String> =
        candidates.iter().map(|c| c.candidate_id.clone()).collect();
    // Preserve prospective arrivals across full rescans for surviving IDs.
    state
        .prospective_arrival_ids
        .retain(|id| surviving_ids.contains(id));
    state
        .prospective_original_ids
        .retain(|id| surviving_ids.contains(id));

    state.scan_owner = None;
    state.scan_active = false;
    state.scan_complete = true;
    state.scan_paused = false;
    if let Some(checked) = items_checked {
        state.scan_items_checked = checked;
        if state.scan_items_total < checked {
            state.scan_items_total = checked;
        }
    } else {
        state.scan_items_checked = candidates.len();
        state.scan_items_total = candidates.len();
    }
    if let Some(earliest) = earliest_item_at {
        state.scan_earliest_item_at = Some(earliest);
    }
    if let Some(acc) = access_state {
        state.attention_code = attention_for_folder_access(acc, None);
    }
    if recognized_export.is_some() {
        state.recognized_export = recognized_export;
    }
    state.last_scan_at = Some(now_iso.clone());
    state.updated_at = Some(now_iso.clone());

    let _out = rebuild_folder_selection_locked(journal, &collection, &candidates, &mut state)?;
    save_collection_state(journal, &collection, &state)?;
    let mut wanted = load_collection_wanted(journal, &collection)?;
    if wanted.clear_gone_for_ids(surviving_ids.iter().map(String::as_str)) {
        save_collection_wanted(journal, &collection, &wanted)?;
    }

    let mut devices = load_collection_devices(journal, &collection)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.clone());
        dev.last_scan_at = Some(now_iso);
        if let Some(acc) = access_state {
            dev.access_state = acc.to_owned();
            dev.attention_code = attention_for_folder_access(acc, None);
        }
        if let Some(cnt) = waiting_count {
            dev.waiting_count = cnt;
        }
        save_collection_devices(journal, &collection, &devices)?;
    }
    let srev = state.selection_revision.clone().unwrap_or_default();
    drop(lock);
    let status = folder_collection_status_at(journal, &collection, store, now_ts)?;
    Ok((srev, status))
}

/// Apply incremental watched-folder metadata changes (additions, renames, edits,
/// removals) and recompute selection.
#[allow(clippy::too_many_arguments)]
pub fn folder_scan_changes(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    added_or_updated: Vec<FolderPhotoCandidate>,
    removed_ids: Vec<String>,
    complete_listing: Option<bool>,
    access_state: Option<&str>,
    waiting_count: Option<u64>,
    recognized_export: Option<RecognizedExportHint>,
    store: &dyn PhotoReceiptStore,
) -> Result<(String, PhotoCollectionStatus), String> {
    if complete_listing == Some(false) && !removed_ids.is_empty() {
        return Err(
            "removed_ids requires a complete listing (complete_listing cannot be false)".to_owned(),
        );
    }
    for cand in &added_or_updated {
        cand.validate().map_err(|e| e.0)?;
    }
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    collection.validate().map_err(|e| e.0)?;

    let lock = lock_collection(journal, &collection)?;
    if collection_turned_off_path(journal, &collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let mut state =
        load_collection_state(journal, &collection)?.ok_or_else(|| SCAN_RESTART.to_owned())?;
    require_finished_scan_batches(state.scan_active, state.scan_owner.as_ref())?;
    if !state.scan_complete {
        return Err(SCAN_RESTART.to_owned());
    }

    let now_ts = Timestamp::now();
    let now_iso = solstone_core_time::utc_rfc3339(now_ts);
    let mut by_id: BTreeMap<String, FolderPhotoCandidate> =
        load_folder_candidates(journal, &collection)?
            .into_iter()
            .map(|c| (c.candidate_id.clone(), c))
            .collect();
    // Older interrupted rewrites can have a valid-looking prefix. Require
    // a fresh listing if the previous selection proves rows are missing.
    if load_folder_decisions(journal, &collection)?
        .iter()
        .any(|d| !by_id.contains_key(&d.id))
    {
        return Err(SCAN_RESTART.into());
    }
    let mut wanted = load_collection_wanted(journal, &collection)?;
    let mut wanted_dirty = false;
    let is_opted_in = state.is_configured();

    let mut cancelled = Vec::new();
    for rid in &removed_ids {
        let prev = by_id.remove(rid);
        state.prospective_arrival_ids.remove(rid);
        state.prospective_original_ids.remove(rid);
        if let Some(entry @ CollectionWantedEntry::Received { .. }) = wanted.items.get(rid) {
            cancelled.push((rid.clone(), prev.map(|c| c.item_id), entry.clone()));
        }
        if !matches!(
            wanted.items.get(rid),
            Some(
                CollectionWantedEntry::Landed { .. }
                    | CollectionWantedEntry::NoiseDropped { .. }
                    | CollectionWantedEntry::OthersNoFaceMatch { .. }
                    | CollectionWantedEntry::Gone { .. }
            )
        ) {
            wanted.items.insert(
                rid.clone(),
                CollectionWantedEntry::Gone {
                    at: now_iso.clone(),
                },
            );
            wanted_dirty = true;
        }
    }

    let pending_check = |rec: &PhotoReceiptRecord| record_has_live_or_pending_custody(journal, rec);
    for cand in added_or_updated.into_iter().filter(|c| !c.hidden) {
        let prev = by_id.get(&cand.candidate_id);
        let is_new = prev.is_none();
        let revision_changed = prev.is_some_and(|old| old.revision != cand.revision);
        if is_opted_in && (is_new || revision_changed) {
            state
                .prospective_arrival_ids
                .insert(cand.candidate_id.clone());
            if state.keep_originals {
                state
                    .prospective_original_ids
                    .insert(cand.candidate_id.clone());
            }
        }
        if revision_changed {
            if let Some(prev_rev) = wanted
                .delivered_revision(&cand.candidate_id)
                .map(str::to_owned)
            {
                if !wanted.delivered_revisions.contains_key(&cand.candidate_id) {
                    wanted
                        .delivered_revisions
                        .insert(cand.candidate_id.clone(), prev_rev);
                    wanted_dirty = true;
                }
            } else if let Some(old_rev) = prev.and_then(|old| old.revision.as_ref()) {
                // If an earlier inline folder upload recorded a Live receipt on
                // base `FolderItem` without touching `wanted/state.json`, capture
                // `old_rev` now so the edited revision is leased and retriable.
                let base_alias = ReceiptAliasKey::FolderItem {
                    device_cid: cid.to_owned(),
                    folder_id: folder_id.to_owned(),
                    item_id: cand.item_id.clone(),
                };
                let lookup = PhotoReceiptLookup {
                    aliases: vec![base_alias],
                    original_digest: None,
                    preview_sha256: None,
                };
                if matches!(
                    store
                        .lookup_photo_receipt(&lookup, &pending_check)
                        .map_err(|e| e.to_string())?,
                    PhotoReceiptMatch::Live { .. }
                ) {
                    wanted
                        .delivered_revisions
                        .insert(cand.candidate_id.clone(), old_rev.clone());
                    wanted_dirty = true;
                }
            }
        }
        let clear_entry = match wanted.items.get(&cand.candidate_id) {
            Some(entry) if entry.is_gone() => true,
            Some(CollectionWantedEntry::Leased { .. } | CollectionWantedEntry::NonCopy { .. }) => {
                revision_changed
            }
            _ => false,
        };
        if clear_entry {
            wanted.items.remove(&cand.candidate_id);
            wanted_dirty = true;
        }
        by_id.insert(cand.candidate_id.clone(), cand);
    }

    let merged: Vec<FolderPhotoCandidate> = by_id.into_values().collect();
    state.scan_items_checked = merged.len();
    state.scan_items_total = merged.len();
    state.last_scan_at = Some(now_iso.clone());
    if let Some(acc) = access_state {
        state.attention_code = attention_for_folder_access(acc, None);
    }
    if recognized_export.is_some() {
        state.recognized_export = recognized_export;
    }
    state.updated_at = Some(now_iso.clone());

    let mut devices = load_collection_devices(journal, &collection)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.clone());
        dev.last_scan_at = Some(now_iso);
        if let Some(acc) = access_state {
            dev.access_state = acc.to_owned();
            dev.attention_code = attention_for_folder_access(acc, None);
        }
        if let Some(cnt) = waiting_count {
            dev.waiting_count = cnt;
        }
    }
    let delta = FolderDelta {
        devices,
        candidates: merged,
        state,
        wanted: wanted_dirty.then_some(wanted),
        cancelled,
    };
    write_json_compact_private(&folder_delta_path(journal, &collection), &delta)?;
    let srev = delta.finish(journal, &collection)?;

    drop(lock);
    let status = folder_collection_status_at(journal, &collection, store, now_ts)?;
    Ok((srev, status))
}

/// Update device-reported folder status (mount offline, grant loss, recovery,
/// waiting count, or scan pause) scoped strictly to `(cid, folder_id)`.
pub fn folder_update_status(
    journal: &Path,
    cid: &str,
    req: FolderStatusUpdateRequest,
    store: &dyn PhotoReceiptStore,
) -> Result<PhotoCollectionStatus, String> {
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: req.folder_id.clone(),
    };
    collection.validate().map_err(|e| e.0)?;

    let now_ts = Timestamp::now();
    let now_iso = solstone_core_time::utc_rfc3339(now_ts);
    if req.source_enabled == Some(false)
        && !collection_root(journal, &collection)
            .join("state.json")
            .is_file()
    {
        return folder_collection_status_at(journal, &collection, store, now_ts);
    }

    let lock = lock_collection(journal, &collection)?;
    if collection_turned_off_path(journal, &collection).is_file() {
        drop(lock);
        return folder_collection_status_at(journal, &collection, store, now_ts);
    }

    let existing = load_collection_state(journal, &collection)?;
    if req.source_enabled == Some(false) && existing.is_none() {
        drop(lock);
        return folder_collection_status_at(journal, &collection, store, now_ts);
    }

    let _ = ensure_collection_dirs(journal, &collection)?;
    let default_name = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&req.folder_id)
        .to_owned();
    let mut state =
        existing.unwrap_or_else(|| CollectionState::new(collection.clone(), default_name));
    if let Some(name) = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        state.display_name = name.to_owned();
    }
    if let Some(sp) = req.scan_paused {
        state.scan_paused = sp;
    }
    if let Some(ref acc) = req.access_state {
        state.attention_code = attention_for_folder_access(acc, req.attention_code.as_deref());
        state.attention_detail = if state.attention_code.is_some() {
            req.attention_detail.clone()
        } else {
            None
        };
    } else if req.attention_code.is_some() {
        state.attention_code = normalize_folder_attention_code(req.attention_code.as_deref());
        state.attention_detail = if state.attention_code.is_some() {
            req.attention_detail.clone()
        } else {
            None
        };
    }
    if req.recognized_export.is_some() {
        state.recognized_export = req.recognized_export;
    }
    state.updated_at = Some(now_iso.clone());
    save_collection_state(journal, &collection, &state)?;

    let mut devices = load_collection_devices(journal, &collection)?;
    let dev = devices.devices.entry(cid.to_owned()).or_default();
    dev.cid = cid.to_owned();
    if let Some(name) = req
        .device_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        dev.name = name.to_owned();
    } else if dev.name.is_empty() {
        dev.name = cid.to_owned();
    }
    if let Some(kind) = req
        .device_kind
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        dev.kind = kind.to_owned();
    } else if dev.kind.is_empty() {
        dev.kind = "linux".to_owned();
    }
    dev.connected = true;
    dev.last_seen_at = Some(now_iso);
    if let Some(acc) = req.access_state {
        dev.attention_code = attention_for_folder_access(&acc, req.attention_code.as_deref());
        dev.access_state = acc;
    } else if req.attention_code.is_some() {
        dev.attention_code = normalize_folder_attention_code(req.attention_code.as_deref());
    }
    if let Some(cnt) = req.waiting_count {
        dev.waiting_count = cnt;
    }
    save_collection_devices(journal, &collection, &devices)?;
    drop(lock);
    folder_collection_status_at(journal, &collection, store, now_ts)
}

/// Configure a watched-folder photo collection (interpretation, prospective
/// originals, backfill range, conditional initial range, pause, undated keep/drop
/// overrides, or turn-off).
pub fn folder_configure(
    journal: &Path,
    collection: &PhotoCollectionRef,
    req: FolderConfigureRequest,
    store: &dyn PhotoReceiptStore,
) -> Result<PhotoCollectionStatus, String> {
    folder_configure_at(journal, collection, req, store, Timestamp::now())
}

/// Deterministic timestamp variant of [`folder_configure`].
pub fn folder_configure_at(
    journal: &Path,
    collection: &PhotoCollectionRef,
    req: FolderConfigureRequest,
    store: &dyn PhotoReceiptStore,
    now_ts: Timestamp,
) -> Result<PhotoCollectionStatus, String> {
    collection.validate().map_err(|e| e.0)?;
    let now_iso = solstone_core_time::utc_rfc3339(now_ts);

    // Pure shape validation for additive `initial_range` runs before the
    // `turn_off` early return so malformed or conflicting initializer requests
    // always return 400 with zero mutation or deletion, while keeping valid
    // legacy `turn_off` requests (where `initial_range` is `None`) unchanged.
    if let Some(ref spec) = req.initial_range {
        if req.range.is_some() || req.widen_range.is_some() {
            return Err(COLLECTION_CONFLICTING_RANGE.to_owned());
        }
        let is_none_preset =
            matches!(spec, RangeSpec::Preset(p) if p.trim().eq_ignore_ascii_case("none"));
        if !is_none_preset {
            return Err(COLLECTION_UNSUPPORTED_INITIAL_RANGE.to_owned());
        }
        if req.turn_off {
            return Err(COLLECTION_CONFLICTING_RANGE.to_owned());
        }
    }

    // Idempotent turn_off on a never-scanned or already-off folder: zero holding
    // directories created!
    if req.turn_off {
        let root = collection_root(journal, collection);
        if !root.is_dir() {
            return folder_collection_status_at(journal, collection, store, now_ts);
        }
        let lock = lock_collection(journal, collection)?;
        if root.is_dir() {
            let prev_state = load_collection_state(journal, collection).ok().flatten();
            let prev_device_name =
                load_collection_devices(journal, collection)
                    .ok()
                    .and_then(|d| {
                        let cid = match collection {
                            PhotoCollectionRef::Folder { device_cid, .. } => {
                                Some(device_cid.as_str())
                            }
                            PhotoCollectionRef::Library { .. } => None,
                        };
                        cid.and_then(|c| d.devices.get(c))
                            .or_else(|| d.devices.values().next())
                            .map(|dev| dev.name.trim().to_owned())
                            .filter(|n| !n.is_empty())
                    });
            let candidates: BTreeMap<String, FolderPhotoCandidate> =
                load_folder_candidates(journal, collection)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|c| (c.candidate_id.clone(), c))
                    .collect();
            if let Ok(wanted) = load_collection_wanted(journal, collection) {
                cancel_all_pending_collection_revisions(
                    journal,
                    collection,
                    &candidates,
                    &wanted,
                    "source_off",
                )?;
            }
            fs::remove_dir_all(&root).map_err(|e| format!("remove collection dir: {e}"))?;
            let marker = TurnedOffMarker {
                turned_off_at: now_iso,
                collection: Some(collection.clone()),
                display_name: prev_state
                    .as_ref()
                    .map(|s| s.display_name.trim().to_owned())
                    .filter(|s| !s.is_empty()),
                device_name: prev_device_name,
                facet: prev_state.and_then(|s| s.facet),
            };
            write_json_private(&collection_turned_off_path(journal, collection), &marker)?;
        }
        drop(lock);
        return folder_collection_status_at(journal, collection, store, now_ts);
    }

    let root = collection_root(journal, collection);
    let lock = lock_collection(journal, collection)?;
    if collection_turned_off_path(journal, collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let Some(mut state) = load_collection_state(journal, collection)? else {
        // Idempotent pause before scan completion is accepted when state exists;
        // on a completely uninitialized folder without turn_off, refuse cleanly.
        if req.paused == Some(true)
            && req.range.is_none()
            && req.widen_range.is_none()
            && req.initial_range.is_none()
            && req.interpretation.is_none()
            && req.keep_candidate_ids.is_empty()
            && req.drop_candidate_ids.is_empty()
        {
            drop(lock);
            return folder_collection_status_at(journal, collection, store, now_ts);
        }
        return Err(COLLECTION_NOT_SET_UP.to_owned());
    };
    let _ = root;

    // Validate the entire request upfront before mutating corrections.json or state.json.
    if req.range.is_some() && req.widen_range.is_some() {
        return Err(COLLECTION_CONFLICTING_RANGE.to_owned());
    }
    let range = req
        .range
        .as_ref()
        .or(req.widen_range.as_ref())
        .or(req.initial_range.as_ref());
    let resolved_range = if let Some(spec) = range {
        if state.scan_active || !state.scan_complete {
            return Err(COLLECTION_SCAN_INCOMPLETE.to_owned());
        }
        if req.widen_range.is_some() && state.chosen_range.is_none() {
            return Err(COLLECTION_NO_CHOSEN_RANGE.to_owned());
        }
        if req.interpretation.or(state.interpretation).is_none() {
            return Err(COLLECTION_NO_INTERPRETATION.to_owned());
        }
        Some(resolve_range_bounds(spec, now_ts)?)
    } else {
        None
    };

    // Snapshot pre-request eligibility before mutating state or rebuilding selection,
    // so prospective-original enrollment only marks newly eligible unsettled photos.
    let face_active = faceprints::photo_faces_active(journal).unwrap_or(false);
    let old_corrections = load_collection_corrections(journal, collection)?;
    let old_eligible_ids: BTreeSet<String> = if state.is_configured() && state.scan_complete {
        let old_start = state
            .range_start_at
            .as_deref()
            .map(|s| parse_utc_ts(Some(s)));
        let old_end = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));
        load_folder_decisions(journal, collection)?
            .iter()
            .filter(|d| {
                candidate_is_eligible_for_choice(
                    d,
                    &state,
                    &old_corrections,
                    face_active,
                    old_start,
                    old_end,
                )
            })
            .map(|d| d.id.clone())
            .collect()
    } else {
        BTreeSet::new()
    };

    let mut state_mutated = false;
    if let Some(name) = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && state.display_name != name
    {
        state.display_name = name.to_owned();
        state_mutated = true;
    }
    if let Some(facet) = req.facet
        && state.facet != facet
    {
        state.facet = facet;
        state_mutated = true;
    }

    let mut need_reselect = false;
    if let Some(interp) = req.interpretation
        && state.interpretation != Some(interp)
    {
        state.interpretation = Some(interp);
        need_reselect = true;
        state_mutated = true;
    }

    let mut corrections = old_corrections;
    let has_correction_edits =
        !req.keep_candidate_ids.is_empty() || !req.drop_candidate_ids.is_empty();
    if has_correction_edits {
        for id in &req.keep_candidate_ids {
            corrections.drop_assets.retain(|d| d != id);
            if !corrections.keep_assets.contains(id) {
                corrections.keep_assets.push(id.clone());
            }
        }
        for id in &req.drop_candidate_ids {
            corrections.keep_assets.retain(|k| k != id);
            state.prospective_original_ids.remove(id);
            if !corrections.drop_assets.contains(id) {
                corrections.drop_assets.push(id.clone());
            }
        }
        save_collection_corrections(journal, collection, &corrections)?;
        need_reselect = true;
        state_mutated = true;
    }

    if let Some(keep_orig) = req.keep_originals
        && keep_orig != state.keep_originals
    {
        state.keep_originals = keep_orig;
        if keep_orig {
            state.keep_originals_since = Some(now_iso.clone());
        } else {
            state.keep_originals_since = None;
            state.prospective_original_ids.clear();
        }
        state_mutated = true;
    }

    // Rebuild selection BEFORE applying range/widen prospective originals so a
    // combined interpretation + keep_originals + range request uses the rebuilt
    // decisions immediately.
    if need_reselect && state.scan_complete {
        let candidates = load_folder_candidates(journal, collection)?;
        let _ = rebuild_folder_selection_locked(journal, collection, &candidates, &mut state)?;
        state_mutated = true;
    }

    // Once a range is chosen, retrying initial_range preserves its cutoff and pause.
    let range_changed = if let Some((key, start, end)) = resolved_range
        && (req.initial_range.is_none() || state.chosen_range.is_none())
    {
        if req.widen_range.is_some() {
            let widens_start = match (&state.range_start_at, &start) {
                (None, _) => false,
                (Some(_), None) => true,
                (Some(cur), Some(cand)) => parse_utc_ts(Some(cand)) < parse_utc_ts(Some(cur)),
            };
            if widens_start {
                state.chosen_range = Some(key);
                state.range_start_at = start;
            }
            if end.is_some() {
                state.range_end_at = end;
            }
            if state.chosen_at.is_none() {
                state.chosen_at = Some(now_iso.clone());
            }
        } else {
            state.chosen_range = Some(key);
            state.range_start_at = start;
            state.range_end_at = end;
            state.chosen_at = Some(now_iso.clone());
        }
        if req.initial_range.is_none() && req.paused.is_none() {
            state.paused = false;
        }
        state_mutated = true;
        true
    } else {
        false
    };

    if state.keep_originals {
        // Explicit review keeps while keep_originals is on enroll prospectively
        // even before a range is chosen, so they survive into delivery.
        for id in &req.keep_candidate_ids {
            if !req.drop_candidate_ids.contains(id) {
                state.prospective_original_ids.insert(id.clone());
                state_mutated = true;
            }
        }
        // Any newly eligible unsettled photo admitted by range, widen_range,
        // applied initial_range, interpretation change, or review keep enrolls
        // prospectively without touching already-selected history or prior deliveries.
        if state.is_configured() && state.scan_complete && (range_changed || need_reselect) {
            let wanted_now = load_collection_wanted(journal, collection)?;
            let new_start = state
                .range_start_at
                .as_deref()
                .map(|s| parse_utc_ts(Some(s)));
            let new_end = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));
            let decisions = load_folder_decisions(journal, collection)?;
            for d in &decisions {
                if old_eligible_ids.contains(&d.id) {
                    continue;
                }
                let already_settled = matches!(
                    wanted_now.items.get(&d.id),
                    Some(
                        CollectionWantedEntry::Received { .. }
                            | CollectionWantedEntry::Landed { .. }
                    )
                );
                if !already_settled
                    && candidate_is_eligible_for_choice(
                        d,
                        &state,
                        &corrections,
                        face_active,
                        new_start,
                        new_end,
                    )
                    && state.prospective_original_ids.insert(d.id.clone())
                {
                    state_mutated = true;
                }
            }
        }
    }

    if let Some(paused) = req.paused
        && state.paused != paused
    {
        state.paused = paused;
        state_mutated = true;
    }

    if state_mutated {
        state.updated_at = Some(now_iso);
        save_collection_state(journal, collection, &state)?;
    }
    drop(lock);
    folder_collection_status_at(journal, collection, store, now_ts)
}

/// Lease wanted folder photos newest-first, enforcing opt-in, pause, attention,
/// and fail-closed `PhotoReceiptStore` suppression checks.
pub fn lease_folder_wanted(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    limit: usize,
    lease_seconds: Option<i64>,
    store: &dyn PhotoReceiptStore,
) -> Result<CollectionWantedResponse, String> {
    lease_folder_wanted_at(
        journal,
        cid,
        folder_id,
        limit,
        lease_seconds,
        Timestamp::now(),
        store,
    )
}

/// Deterministic-clock variant of [`lease_folder_wanted`] for lease expiry and
/// retry verification.
pub fn lease_folder_wanted_at(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    limit: usize,
    lease_seconds: Option<i64>,
    now: Timestamp,
    store: &dyn PhotoReceiptStore,
) -> Result<CollectionWantedResponse, String> {
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    collection.validate().map_err(|e| e.0)?;

    // Read-only fast exit: zero directories or `.lock` created when unconfigured
    // or turned off!
    let root = collection_root(journal, &collection);
    if !root.join("state.json").is_file()
        || collection_turned_off_path(journal, &collection).is_file()
    {
        return Ok(CollectionWantedResponse {
            collection,
            selection_revision: None,
            backpressured: false,
            paused: false,
            range: None,
            remaining: 0,
            wanted: Vec::new(),
        });
    }

    // Probe entity trust lock strictly outside collection lock.
    let pre_state = load_collection_state(journal, &collection)?;
    let others_enabled = pre_state.as_ref().is_some_and(|s| {
        !s.paused
            && normalize_folder_attention_code(s.attention_code.as_deref()).is_none()
            && s.scan_complete
            && s.is_configured()
    }) && others_face_check_ready_now(journal);

    let _lock = lock_collection(journal, &collection)?;
    let Some(state) = load_collection_state(journal, &collection)? else {
        return Ok(CollectionWantedResponse {
            collection,
            selection_revision: None,
            backpressured: false,
            paused: false,
            range: None,
            remaining: 0,
            wanted: Vec::new(),
        });
    };

    let now_iso = solstone_core_time::utc_rfc3339(now);
    let mut devices = load_collection_devices(journal, &collection)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.clone());
        save_collection_devices(journal, &collection, &devices)?;
    }

    if state.paused
        || state.scan_active
        || normalize_folder_attention_code(state.attention_code.as_deref()).is_some()
        || !state.scan_complete
        || !state.is_configured()
    {
        return Ok(CollectionWantedResponse {
            collection,
            selection_revision: state.selection_revision.clone(),
            backpressured: false,
            paused: state.paused,
            range: state.chosen_range.clone(),
            remaining: 0,
            wanted: Vec::new(),
        });
    }

    let srev = state
        .selection_revision
        .clone()
        .unwrap_or_else(|| "srev-empty".to_owned());
    let start_ts = state
        .range_start_at
        .as_deref()
        .map(|s| parse_utc_ts(Some(s)));
    let end_ts = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));
    let face_setting = faceprints::photo_faces_active(journal)?;
    let face_active = others_enabled && face_setting;
    let corrections = load_collection_corrections(journal, &collection)?;
    let candidates: BTreeMap<String, FolderPhotoCandidate> =
        load_folder_candidates(journal, &collection)?
            .into_iter()
            .map(|c| (c.candidate_id.clone(), c))
            .collect();
    let mut decisions = load_folder_decisions(journal, &collection)?;
    decisions.sort_by(|a, b| {
        b.captured_ts
            .total_cmp(&a.captured_ts)
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut wanted_state = load_collection_wanted(journal, &collection)?;
    let lease_secs = lease_seconds.unwrap_or(DEFAULT_LEASE_SECONDS).max(30);
    let expires_iso = solstone_core_time::utc_rfc3339(
        now.checked_add(SignedDuration::from_secs(lease_secs))
            .unwrap_or(now),
    );
    let take_n = limit.clamp(1, MAX_WANTED_LIMIT);

    let pending_check = |rec: &PhotoReceiptRecord| record_has_live_or_pending_custody(journal, rec);
    let mut total_candidates = 0usize;
    let mut fresh: Vec<(&PhotoDecision, &FolderPhotoCandidate, DeliveryMode, String)> = Vec::new();
    let mut retries: Vec<(Timestamp, usize)> = Vec::new();
    let mut all_retry_items: Vec<(&PhotoDecision, &FolderPhotoCandidate, DeliveryMode, String)> =
        Vec::new();

    for d in &decisions {
        if !candidate_is_eligible_for_choice(d, &state, &corrections, face_active, start_ts, end_ts)
        {
            continue;
        }
        let Some(cand) = candidates.get(&d.id) else {
            continue;
        };
        let mode = desired_delivery_mode(&state, &d.id);
        let wrev = compute_wanted_revision(&srev, &d.id, mode, cand.revision.as_deref());

        let delivered_rev = wanted_state.delivered_revision(&d.id);
        let delivered_alias = wanted_state.delivered_alias(&d.id);
        let is_edited_new_rev =
            wanted_state.is_edited_new_revision(&d.id, cand.revision.as_deref());
        match lookup_folder_receipt_state(
            store,
            cid,
            folder_id,
            &cand.item_id,
            delivered_rev,
            delivered_alias,
            cand.revision.as_deref(),
            is_edited_new_rev,
            &pending_check,
        )
        .map_err(|e| e.to_string())?
        {
            FolderReceiptLookupState::OwnerSuppressed | FolderReceiptLookupState::Live(_) => {
                continue;
            }
            FolderReceiptLookupState::None => {}
        }

        let retry_at = match wanted_state.items.get(&d.id) {
            Some(entry) if entry.is_gone() => continue,
            Some(CollectionWantedEntry::NoiseDropped { .. }) if !is_edited_new_rev => continue,
            Some(entry) if entry.face_miss(d, cand.revision.as_deref()) => continue,
            Some(CollectionWantedEntry::Received {
                candidate_revision,
                coordinate,
                receipt_id,
                ..
            }) if *candidate_revision == cand.revision
                && !folder_copy_unavailable(
                    journal,
                    coordinate,
                    receipt_id,
                    d.decision == DecisionKind::Keep,
                )? =>
            {
                continue;
            }
            Some(CollectionWantedEntry::Landed {
                candidate_revision, ..
            }) if *candidate_revision == cand.revision => continue,
            Some(CollectionWantedEntry::Leased {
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
            Some(CollectionWantedEntry::NonCopy {
                status,
                cid: waiting_cid,
                at,
                ..
            }) => {
                let attempted = at.parse::<Timestamp>().unwrap_or(Timestamp::MIN);
                if waiting_cid == cid
                    && !matches!(status, WantedNonCopyStatus::RevisionChanged)
                    && now.duration_since(attempted) < SignedDuration::from_secs(lease_secs)
                {
                    total_candidates += 1;
                    continue;
                }
                Some(attempted)
            }
            _ => None,
        };

        total_candidates += 1;
        if let Some(at) = retry_at {
            let idx = all_retry_items.len();
            all_retry_items.push((d, cand, mode, wrev));
            retries.push((at, idx));
        } else if fresh.len() < take_n {
            fresh.push((d, cand, mode, wrev));
        }
    }

    let retry_slots = take_n.saturating_sub(fresh.len());
    if retry_slots > 0 && !retries.is_empty() {
        retries.sort_unstable();
        for (_, idx) in retries.into_iter().take(retry_slots) {
            fresh.push(all_retry_items[idx].clone());
        }
    }

    let mut out_items = Vec::with_capacity(fresh.len());
    for (d, cand, mode, wrev) in fresh {
        if let Some(prev_rev) = wanted_state.delivered_revision(&d.id).map(str::to_owned) {
            wanted_state
                .delivered_revisions
                .entry(d.id.clone())
                .or_insert(prev_rev);
        }
        if let Some(prev_alias) = wanted_state.delivered_alias(&d.id).cloned() {
            wanted_state
                .delivered_aliases
                .entry(d.id.clone())
                .or_insert(prev_alias);
        }
        wanted_state.items.insert(
            d.id.clone(),
            CollectionWantedEntry::Leased {
                cid: cid.to_owned(),
                wanted_revision: wrev.clone(),
                delivery_mode: mode,
                leased_at: now_iso.clone(),
                expires_at: expires_iso.clone(),
            },
        );
        let (max_edge, max_bytes) = match mode {
            DeliveryMode::Preview512 => (Some(PREVIEW_512_MAX_EDGE), PREVIEW_512_MAX_BYTES),
            DeliveryMode::Original => (None, ORIGINAL_MAX_BYTES),
        };
        let item = CollectionWantedItem {
            candidate_id: d.id.clone(),
            submitter_local_id: Some(cand.item_id.clone()),
            cloud_id: None,
            relative_path: Some(cand.relative_path.clone()),
            wanted_revision: wrev,
            selection_revision: srev.clone(),
            delivery_mode: mode,
            max_edge,
            max_bytes,
            captured_at: d.captured_at.clone().or_else(|| d.local_iso.clone()),
            reason_kind: match d.decision {
                DecisionKind::StageOthersFaceCheck => "others_face_check".to_owned(),
                _ => "keep".to_owned(),
            },
            can_report_gone: true,
            lease_expires_at: Some(expires_iso.clone()),
        };
        out_items.push(item);
    }
    if !out_items.is_empty() {
        save_collection_wanted(journal, &collection, &wanted_state)?;
    }

    Ok(CollectionWantedResponse {
        collection,
        selection_revision: Some(srev),
        backpressured: false,
        paused: false,
        range: state.chosen_range.clone(),
        remaining: total_candidates.saturating_sub(out_items.len()),
        wanted: out_items,
    })
}

/// Record a non-copy report for a leased folder photo item (all 7 statuses).
/// Stale or mismatched `wanted_revision` returns `"deferred"` without clobbering
/// newer leases or `Received` entries.
pub fn mark_folder_non_copy(
    journal: &Path,
    cid: &str,
    report: &WantedNonCopyReport,
) -> Result<&'static str, String> {
    report.validate().map_err(|e| e.0)?;
    let PhotoCollectionRef::Folder { device_cid, .. } = &report.collection else {
        return Err("non-copy report must target a folder collection".to_owned());
    };
    if device_cid != cid {
        return Err("collection device_cid does not match authenticated device".to_owned());
    }
    if !collection_root(journal, &report.collection)
        .join("state.json")
        .is_file()
    {
        return Ok("deferred");
    }

    let _lock = lock_collection(journal, &report.collection)?;
    let Some(state) = load_collection_state(journal, &report.collection)? else {
        return Ok("deferred");
    };
    if state.paused
        || state.scan_active
        || !state.is_configured()
        || normalize_folder_attention_code(state.attention_code.as_deref()).is_some()
    {
        return Ok("deferred");
    }

    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut devices = load_collection_devices(journal, &report.collection)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.clone());
        save_collection_devices(journal, &report.collection, &devices)?;
    }

    let mut wanted = load_collection_wanted(journal, &report.collection)?;
    let lease_matches = matches!(
        wanted.items.get(&report.candidate_id),
        Some(CollectionWantedEntry::Leased {
            cid: holder,
            wanted_revision,
            ..
        }) if holder == cid && wanted_revision == &report.wanted_revision
    );
    if !lease_matches {
        return Ok("deferred");
    }

    let canonical = report.status.canonical();
    let (ack, entry) = match canonical {
        WantedNonCopyStatus::Gone => (
            "gone",
            CollectionWantedEntry::Gone {
                at: now_iso.clone(),
            },
        ),
        other => (
            match other {
                WantedNonCopyStatus::NotPresent => "not_present",
                WantedNonCopyStatus::CloudWaiting | WantedNonCopyStatus::IcloudWaiting => {
                    "cloud_waiting"
                }
                WantedNonCopyStatus::RevisionChanged => "revision_changed",
                WantedNonCopyStatus::Unavailable => "unavailable",
                WantedNonCopyStatus::UnsupportedOriginal => "unsupported_original",
                WantedNonCopyStatus::Gone => "gone",
            },
            CollectionWantedEntry::NonCopy {
                status: other,
                cid: cid.to_owned(),
                wanted_revision: report.wanted_revision.clone(),
                at: now_iso,
                detail: report.detail.clone(),
                current_revision: report.current_revision.clone(),
            },
        ),
    };
    wanted.items.insert(report.candidate_id.clone(), entry);
    save_collection_wanted(journal, &report.collection, &wanted)?;
    Ok(ack)
}

// ---------------------------------------------------------------------------
// Folder-event linkage, relative_path -> item_id resolution & pending count
// ---------------------------------------------------------------------------

/// Resolve a watched folder's tracked `item_id` for `relative_path` so folder
/// activity ingest and collection photo ingest hash identical `FolderItem` keys.
///
/// Returns `Ok(None)` when the folder has no photo collection or no candidate
/// tracks `relative_path`. Returns `Err(...)` (fail-closed) when collection
/// state or batch files exist and are corrupt/unreadable.
pub fn resolve_folder_item_id(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    relative_path: &str,
) -> Result<Option<String>, String> {
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    read_folder_generation(journal, &collection, || {
        let root = collection_root(journal, &collection);
        if !root.is_dir() {
            return Ok(None);
        }
        let candidates = load_folder_candidates(journal, &collection)?;
        if let Some(found) = candidates.iter().find(|c| c.relative_path == relative_path) {
            return Ok(Some(found.item_id.clone()));
        }
        let links = load_event_links(journal, &collection)?;
        Ok(links
            .links
            .get(relative_path)
            .and_then(|link| link.item_id.clone()))
    })
}

/// Event-link update produced by a watched-folder copy-day activity upload.
#[derive(Clone, Debug)]
pub struct FolderActivityLinkUpdate {
    pub relative_path: String,
    pub previous_path: Option<String>,
    pub removed: bool,
    pub event_day: String,
    pub event_segment: String,
}

/// Persist copy-day [`FolderEventLink`] updates inside
/// `config/photos-collections/<key>/event_links.json` (acquiring `.<key>.lock`)
/// and attach updated linkage onto any existing `PhotoReceiptStore` receipts
/// without touching `wanted/state.json`.
pub fn record_folder_event_links(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    updates: &[FolderActivityLinkUpdate],
    store: &dyn PhotoReceiptStore,
) -> Result<(), String> {
    if updates.is_empty() {
        return Ok(());
    }
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    collection.validate().map_err(|e| e.0)?;

    let _lock = lock_collection(journal, &collection)?;
    let root = collection_root(journal, &collection);
    create_private_ancestors(&root)?;
    let candidates = load_folder_candidates(journal, &collection)?;
    let mut links = load_event_links(journal, &collection)?;
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let facet = load_collection_state(journal, &collection)?.and_then(|s| s.facet);
    let pending_check = |rec: &PhotoReceiptRecord| record_has_live_or_pending_custody(journal, rec);

    for upd in updates {
        let prev_entry = upd
            .previous_path
            .as_deref()
            .and_then(|p| links.links.remove(p));
        let item_id = candidates
            .iter()
            .find(|c| c.relative_path == upd.relative_path)
            .map(|c| c.item_id.clone())
            .or_else(|| prev_entry.as_ref().and_then(|e| e.item_id.clone()))
            .or_else(|| {
                upd.previous_path.as_deref().and_then(|prev| {
                    candidates
                        .iter()
                        .find(|c| c.relative_path == prev)
                        .map(|c| c.item_id.clone())
                })
            })
            .or_else(|| {
                links
                    .links
                    .get(&upd.relative_path)
                    .and_then(|e| e.item_id.clone())
            });

        if upd.removed {
            // Preserve historical linkage on removal; only mark `removed = true`.
            if let Some(existing) = links.links.get_mut(&upd.relative_path) {
                existing.removed = true;
                existing.updated_at = now_iso.clone();
            } else {
                links.links.insert(
                    upd.relative_path.clone(),
                    StoredFolderEventLink {
                        device_cid: cid.to_owned(),
                        folder_id: folder_id.to_owned(),
                        relative_path: upd.relative_path.clone(),
                        item_id: item_id.clone(),
                        event_day: upd.event_day.clone(),
                        event_segment: upd.event_segment.clone(),
                        updated_at: now_iso.clone(),
                        removed: true,
                    },
                );
            }
            continue;
        }

        let stored = StoredFolderEventLink {
            device_cid: cid.to_owned(),
            folder_id: folder_id.to_owned(),
            relative_path: upd.relative_path.clone(),
            item_id: item_id.clone(),
            event_day: upd.event_day.clone(),
            event_segment: upd.event_segment.clone(),
            updated_at: now_iso.clone(),
            removed: false,
        };
        links.links.insert(upd.relative_path.clone(), stored);

        // If a capture-day photo receipt already exists (reverse order: photos
        // before folder, or later rename), attach the opaque FolderEventLink hash.
        let resolved_item_id = item_id.unwrap_or_else(|| upd.relative_path.clone());
        let active_cand = candidates
            .iter()
            .find(|c| c.relative_path == upd.relative_path);
        let active_rev = active_cand.and_then(|c| c.revision.as_deref());
        let wanted_links = load_collection_wanted(journal, &collection).ok();
        let mut candidate_aliases = Vec::with_capacity(3);
        if let Some(cand) = active_cand
            && let Some(alias) = wanted_links
                .as_ref()
                .and_then(|w| w.delivered_alias(&cand.candidate_id))
        {
            candidate_aliases.push(alias.clone());
        }
        if let Some(rev) = active_rev {
            let rev_alias = ReceiptAliasKey::FolderItemRevision {
                device_cid: cid.to_owned(),
                folder_id: folder_id.to_owned(),
                item_id: resolved_item_id.clone(),
                revision: rev.to_owned(),
            };
            if !candidate_aliases.contains(&rev_alias) {
                candidate_aliases.push(rev_alias);
            }
        }
        let base_alias = ReceiptAliasKey::FolderItem {
            device_cid: cid.to_owned(),
            folder_id: folder_id.to_owned(),
            item_id: resolved_item_id,
        };
        if !candidate_aliases.contains(&base_alias) {
            candidate_aliases.push(base_alias);
        }
        let mut matched_receipt = None;
        for alias in candidate_aliases {
            let lookup = PhotoReceiptLookup {
                aliases: vec![alias.clone()],
                original_digest: None,
                preview_sha256: None,
            };
            if let PhotoReceiptMatch::Live { record, .. } = store
                .lookup_photo_receipt(&lookup, &pending_check)
                .map_err(|e| e.to_string())?
            {
                matched_receipt = Some((alias, record));
                break;
            }
        }
        if let Some((alias, record)) = matched_receipt {
            let link = FolderEventLink {
                device_cid: cid.to_owned(),
                folder_id: folder_id.to_owned(),
                relative_path: upd.relative_path.clone(),
                event_day: upd.event_day.clone(),
                event_segment: upd.event_segment.clone(),
            };
            let source_ref = PhotoSourceRef {
                alias: alias.clone(),
                collection: Some(collection.clone()),
                coordinate: record.coordinate(),
                facet: facet.clone(),
                folder_event: Some(link),
            };
            let _ = store
                .attach_source_ref(&alias, &source_ref)
                .map_err(|e| e.to_string())?;
        }
    }

    save_event_links(journal, &collection, &links)?;
    Ok(())
}

/// Read-only count of pending (unreceived) wanted pixels remaining for a folder.
#[must_use]
pub fn folder_pending_pixels_remaining(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    store: &dyn PhotoReceiptStore,
) -> Option<u64> {
    let collection = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    read_folder_generation(journal, &collection, || {
        read_folder_collection_dashboard_snapshot_at(
            journal,
            &collection,
            store,
            Timestamp::now(),
            true,
        )
    })
    .map(|(s, _)| s.counts.waiting_on_device)
    .ok()
}

// ---------------------------------------------------------------------------
// Scoped photo copy receipt (delegating raw storage & receipts to crate::raw)
// ---------------------------------------------------------------------------

pub(crate) fn photo_time_provenance(
    decision: &PhotoDecision,
    evidence: &CaptureTimeEvidence,
) -> Option<PhotoTimeProvenance> {
    if decision.time_qualification == CaptureTimeQualification::Missing {
        return Some(PhotoTimeProvenance::UploadFallback);
    }
    match evidence {
        CaptureTimeEvidence::ExactInstant { provenance, .. }
        | CaptureTimeEvidence::LocalWallTime { provenance, .. } => match provenance {
            CaptureTimeProvenance::EmbeddedExif => Some(PhotoTimeProvenance::Exif),
            CaptureTimeProvenance::LibraryCatalog => Some(PhotoTimeProvenance::LibraryMetadata),
            CaptureTimeProvenance::EmbeddedXmp
            | CaptureTimeProvenance::Sidecar
            | CaptureTimeProvenance::ContainerMetadata => {
                Some(PhotoTimeProvenance::ClientCapturedAt)
            }
        },
        CaptureTimeEvidence::Missing => Some(PhotoTimeProvenance::UploadFallback),
    }
}

fn build_photo_metadata_for_folder(
    journal: &Path,
    decision: &PhotoDecision,
    cand: &FolderPhotoCandidate,
    fallback_owner_zone: Option<&TimeZone>,
    now_ms: Option<i64>,
) -> CollectionPhotoMetadata {
    let owner_tz = resolve_owner_zone(journal, fallback_owner_zone);
    let now = now_ms
        .and_then(|ms| Timestamp::from_millisecond(ms).ok())
        .unwrap_or_else(Timestamp::now);
    let (timezone, local_iso, captured_at) =
        if decision.time_qualification == CaptureTimeQualification::Missing {
            let local_dt = now.to_zoned_datetime(owner_tz.clone()).datetime();
            (
                owner_tz
                    .iana_name()
                    .map(str::to_owned)
                    .or_else(|| Some("UTC".to_owned())),
                Some(local_dt.strftime("%Y-%m-%dT%H:%M:%S").to_string()),
                None,
            )
        } else {
            let norm_iso = decision
                .local_iso
                .as_deref()
                .map(normalize_local_iso_for_import);
            let tz = decision.timezone.clone().or_else(|| {
                if decision.time_qualification == CaptureTimeQualification::LocalWithoutOffset {
                    owner_tz.iana_name().map(str::to_owned)
                } else {
                    None
                }
            });
            (tz, norm_iso, decision.captured_at.clone())
        };
    let original_filename = Path::new(&cand.relative_path)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned);
    let camera = match (cand.camera_make.as_deref(), cand.camera_model.as_deref()) {
        (Some(mk), Some(md)) if !mk.trim().is_empty() && !md.trim().is_empty() => {
            Some(format!("{} {}", mk.trim(), md.trim()))
        }
        (_, Some(md)) if !md.trim().is_empty() => Some(md.trim().to_owned()),
        (Some(mk), _) if !mk.trim().is_empty() => Some(mk.trim().to_owned()),
        _ => None,
    };
    CollectionPhotoMetadata {
        captured_at,
        local_iso,
        timezone,
        time_provenance: photo_time_provenance(decision, &cand.capture_time),
        caption: cand.caption.as_ref().map(|c| c.value.clone()),
        original_filename,
        camera,
        latitude: cand.location.as_ref().map(|l| l.latitude),
        longitude: cand.location.as_ref().map(|l| l.longitude),
        horizontal_accuracy_m: cand.location.as_ref().and_then(|l| l.horizontal_accuracy_m),
    }
}

/// Receive one pixel upload for a scoped watched-folder or non-primary library
/// collection (`DeliveryMode::Preview512` or `DeliveryMode::Original`),
/// enforcing collection lifecycle & wanted-revision state before delegating
/// pixel validation, staging, and receipt recording to
/// [`crate::raw::receive_collection_photo`].
pub fn receive_collection_photo_copy(
    journal: &Path,
    req: &CollectionPhotoCopyRequest<'_>,
    store: &dyn PhotoReceiptStore,
) -> Result<CollectionPhotoCopyOutcome, PhotoCopyError> {
    req.collection
        .validate()
        .map_err(|e| PhotoCopyError::Invalid(e.0))?;
    req.rendition
        .validate()
        .map_err(|e| PhotoCopyError::Invalid(e.0))?;
    let candidate_id = req.candidate_id.trim();
    if candidate_id.is_empty() {
        return Err(PhotoCopyError::NotWanted(
            "an empty candidate_id names no photo".to_owned(),
        ));
    }
    if req.delivery_mode == DeliveryMode::Original
        && matches!(req.collection, PhotoCollectionRef::Folder { .. })
        && !req.submitted_filename.starts_with("photo_original.")
    {
        return Err(PhotoCopyError::Invalid(
            "original delivery requires photo_original.<ext> with jpg|jpeg|png|webp|gif".to_owned(),
        ));
    }

    // 1. Check feature gate for folder collections.
    if matches!(req.collection, PhotoCollectionRef::Folder { .. })
        && !folder_photos_enabled(journal)
    {
        return Err(PhotoCopyError::SelectionPending(
            "watched-folder photo selection is not enabled".to_owned(),
        ));
    }

    // 2. Acquire collection lock and validate lifecycle, eligibility, and wanted_revision.
    let _col_lock = lock_collection(journal, req.collection)?;
    if collection_turned_off_path(journal, req.collection).is_file() {
        return Err(PhotoCopyError::NotWanted(
            "photo collection is turned off".to_owned(),
        ));
    }
    let Some(state) = load_collection_state(journal, req.collection)? else {
        return Err(PhotoCopyError::SelectionPending(
            "photo collection is not set up yet".to_owned(),
        ));
    };
    if state.scan_active || !state.scan_complete {
        return Err(PhotoCopyError::SelectionPending(
            "a full photo scan is not complete".to_owned(),
        ));
    }
    if !state.is_configured() {
        return Err(PhotoCopyError::SelectionPending(
            "photo collection setup is not complete".to_owned(),
        ));
    }
    let has_attention = match req.collection {
        PhotoCollectionRef::Folder { .. } => {
            normalize_folder_attention_code(state.attention_code.as_deref()).is_some()
        }
        _ => state.attention_code.is_some(),
    };
    if has_attention {
        return Err(PhotoCopyError::SelectionPending(
            "photo collection needs attention".to_owned(),
        ));
    }

    let srev = state
        .selection_revision
        .clone()
        .unwrap_or_else(|| "srev-empty".to_owned());
    let start_ts = state
        .range_start_at
        .as_deref()
        .map(|s| parse_utc_ts(Some(s)));
    let end_ts = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));
    let face_active = faceprints::photo_faces_active(journal)?;
    let corrections = load_collection_corrections(journal, req.collection)?;

    let (
        base_local_id,
        resolved_cloud_id,
        mut metadata,
        expected_wrev,
        candidate_revision,
        folder_event_link,
        conditional,
    ) = match req.collection {
        PhotoCollectionRef::Folder { .. } => {
            let candidates = load_folder_candidates(journal, req.collection)?;
            let Some(cand) = candidates.iter().find(|c| c.candidate_id == candidate_id) else {
                return Err(PhotoCopyError::NotWanted(
                    "photo is not in the scanned folder".to_owned(),
                ));
            };
            let decisions = load_folder_decisions(journal, req.collection)?;
            let Some(dec) = decisions.iter().find(|d| d.id == candidate_id) else {
                return Err(PhotoCopyError::SelectionPending(
                    "photo has no selection decision yet".to_owned(),
                ));
            };
            if !candidate_is_eligible_for_choice(
                dec,
                &state,
                &corrections,
                face_active,
                start_ts,
                end_ts,
            ) {
                return Err(PhotoCopyError::NotWanted(
                    "photo is not selected for this folder".to_owned(),
                ));
            }
            let expected_mode = desired_delivery_mode(&state, candidate_id);
            let expected_wrev = compute_wanted_revision(
                &srev,
                candidate_id,
                expected_mode,
                cand.revision.as_deref(),
            );
            let mut meta =
                build_photo_metadata_for_folder(journal, dec, cand, req.owner_zone, req.now_ms);
            if let Some(ov) = req.overrides {
                if meta.caption.is_none() {
                    meta.caption = ov.caption.clone();
                }
                if meta.captured_at.is_none() && meta.local_iso.is_none() {
                    meta.captured_at = ov.captured_at.clone();
                }
            }
            let event_link = req.folder_event_link.clone().or_else(|| {
                load_event_links(journal, req.collection)
                    .ok()
                    .and_then(|f| f.links.get(&cand.relative_path).cloned())
                    .map(|l| FolderEventLink {
                        device_cid: l.device_cid,
                        folder_id: l.folder_id,
                        relative_path: l.relative_path,
                        event_day: l.event_day,
                        event_segment: l.event_segment,
                    })
            });
            let conditional = dec.decision == DecisionKind::StageOthersFaceCheck;
            (
                cand.item_id.clone(),
                None,
                meta,
                expected_wrev,
                cand.revision.clone(),
                event_link,
                conditional,
            )
        }
        PhotoCollectionRef::Library { .. } => {
            let rows = load_library_scan_rows(journal, req.collection)?;
            let row = rows.iter().find(|r| r.id == candidate_id);
            let decisions = load_library_decisions(journal, req.collection)?;
            let Some(dec) = decisions.iter().find(|d| d.id == candidate_id) else {
                return Err(PhotoCopyError::NotWanted(
                    "photo is not in the scanned library".to_owned(),
                ));
            };
            let dec_ok = match dec.decision {
                DecisionKind::Keep => true,
                DecisionKind::StageOthersFaceCheck => face_active,
                DecisionKind::LeftOut => false,
            };
            if !dec_ok || !decision_in_window_ts(dec.captured_ts, start_ts, end_ts) {
                return Err(PhotoCopyError::NotWanted(
                    "photo is outside the chosen range".to_owned(),
                ));
            }
            let expected_mode = desired_delivery_mode(&state, candidate_id);
            let expected_wrev = compute_wanted_revision(&srev, candidate_id, expected_mode, None);
            let cloud = dec
                .cloud_id
                .clone()
                .or_else(|| row.and_then(|r| r.cloud_id.clone()))
                .or_else(|| req.cloud_id.map(str::to_owned));
            let ext = row.and_then(|r| r.extended.as_ref());
            let loc = row.and_then(|r| r.location.as_ref());
            let meta = CollectionPhotoMetadata {
                captured_at: dec
                    .captured_at
                    .clone()
                    .or_else(|| req.overrides.and_then(|ov| ov.captured_at.clone())),
                local_iso: dec.local_iso.as_deref().map(normalize_local_iso_for_import),
                timezone: dec.timezone.clone(),
                time_provenance: Some(PhotoTimeProvenance::LibraryMetadata),
                caption: ext
                    .and_then(|e| e.caption.clone())
                    .or_else(|| req.overrides.and_then(|ov| ov.caption.clone())),
                original_filename: ext.and_then(|e| e.original_filename.clone()),
                camera: ext.and_then(|e| e.camera.clone()),
                latitude: loc.map(|l| l.latitude),
                longitude: loc.map(|l| l.longitude),
                horizontal_accuracy_m: loc.and_then(|l| l.horizontal_accuracy_m),
            };
            let local_id = req.submitter_local_id.unwrap_or(candidate_id).to_owned();
            let conditional = dec.decision == DecisionKind::StageOthersFaceCheck;
            (
                local_id,
                cloud,
                meta,
                expected_wrev,
                None,
                None,
                conditional,
            )
        }
    };

    unplaced_on_owners_day(
        journal,
        &mut metadata.timezone,
        &mut metadata.local_iso,
        metadata.captured_at.as_deref(),
    );

    // Ensure fallback timezone is populated if capture metadata omitted it.
    if metadata.timezone.is_none() {
        let zone = resolve_owner_zone(journal, req.owner_zone);
        metadata.timezone = zone
            .iana_name()
            .map(str::to_owned)
            .or_else(|| Some("UTC".to_owned()));
    }

    // Enforce wanted_revision match if supplied (reject stale revisions with NotWanted).
    let mut wanted = load_collection_wanted(journal, req.collection)?;
    let lease_wrev = match wanted.items.get(candidate_id) {
        Some(CollectionWantedEntry::Leased {
            wanted_revision, ..
        }) => Some(wanted_revision.as_str()),
        Some(CollectionWantedEntry::Received {
            wanted_revision, ..
        }) => Some(wanted_revision.as_str()),
        _ => None,
    };
    if let Some(supplied_wrev) = req.wanted_revision {
        let matches_expected =
            supplied_wrev == expected_wrev || lease_wrev.is_some_and(|w| w == supplied_wrev);
        if !matches_expected {
            return Err(PhotoCopyError::NotWanted(
                "wanted_revision is stale for this photo".to_owned(),
            ));
        }
    }

    // 3. Resolve typed folder revision identity & honor owner suppression across edits.
    let pending_check = |rec: &PhotoReceiptRecord| record_has_live_or_pending_custody(journal, rec);
    let delivered_rev = wanted.delivered_revision(candidate_id).map(str::to_owned);
    let delivered_alias = wanted.delivered_alias(candidate_id).cloned();
    let is_edited_new_rev =
        wanted.is_edited_new_revision(candidate_id, candidate_revision.as_deref());
    let mut effective_rendition = req.rendition.clone();
    let mut source = ScopedSource::Collection;

    if let PhotoCollectionRef::Folder {
        device_cid,
        folder_id,
    } = req.collection
    {
        match lookup_folder_receipt_state(
            store,
            device_cid,
            folder_id,
            &base_local_id,
            delivered_rev.as_deref(),
            delivered_alias.as_ref(),
            candidate_revision.as_deref(),
            is_edited_new_rev,
            &pending_check,
        )
        .map_err(|e| PhotoCopyError::Retry(e.to_string()))?
        {
            FolderReceiptLookupState::OwnerSuppressed => {
                return Err(PhotoCopyError::NotWanted(
                    "photo was removed by the owner".to_owned(),
                ));
            }
            FolderReceiptLookupState::Live(_) if !is_edited_new_rev => {
                // If an edited revision receipt already exists under a typed
                // `FolderItemRevision` and the caller omitted `rendition.revision`,
                // attach the matching revision so `receive_collection_photo`
                // resolves the edited revision's coordinate instead of base A.
                if effective_rendition.revision.is_none() && effective_rendition.edit_id.is_none() {
                    if let Some(ReceiptAliasKey::FolderItemRevision { revision, .. }) =
                        delivered_alias.as_ref()
                    {
                        effective_rendition.revision = Some(revision.clone());
                    } else if let Some(ref rev) = candidate_revision {
                        let rev_alias = ReceiptAliasKey::FolderItemRevision {
                            device_cid: device_cid.clone(),
                            folder_id: folder_id.clone(),
                            item_id: base_local_id.clone(),
                            revision: rev.clone(),
                        };
                        let rev_lookup = PhotoReceiptLookup {
                            aliases: vec![rev_alias],
                            original_digest: None,
                            preview_sha256: None,
                        };
                        if matches!(
                            store
                                .lookup_photo_receipt(&rev_lookup, &pending_check)
                                .map_err(|e| PhotoCopyError::Retry(e.to_string()))?,
                            PhotoReceiptMatch::Live { .. }
                                | PhotoReceiptMatch::OwnerSuppressed { .. }
                        ) {
                            effective_rendition.revision = Some(rev.clone());
                        }
                    }
                }
            }
            FolderReceiptLookupState::Live(_) | FolderReceiptLookupState::None => {}
        }
        if delivered_alias.is_none()
            && effective_rendition.revision.is_none()
            && effective_rendition.edit_id.is_none()
        {
            source = ScopedSource::CheckDirectOriginal {
                alias: ReceiptAliasKey::FolderItem {
                    device_cid: device_cid.clone(),
                    folder_id: folder_id.clone(),
                    item_id: base_local_id.clone(),
                },
                candidate_revision: candidate_revision.clone(),
            };
        }
        if (is_edited_new_rev
            || matches!(
                delivered_alias,
                Some(ReceiptAliasKey::FolderItemRevision { .. })
            ))
            && effective_rendition.revision.is_none()
            && effective_rendition.edit_id.is_none()
            && let Some(ref rev) = candidate_revision
        {
            effective_rendition.revision = Some(rev.clone());
        }
    }

    let facet = req.facet.map(str::to_owned).or_else(|| state.facet.clone());
    let device_name = req.device_name.map(str::to_owned).or_else(|| {
        load_collection_devices(journal, req.collection)
            .ok()
            .and_then(|d| d.devices.get(req.submitter_cid).map(|dev| dev.name.clone()))
    });

    // 4. Delegate pixel validation, staging, publication, and durable receipt
    //    recording to `crate::raw::receive_scoped_upload`.
    let raw_req = RawCollectionCopyRequest {
        collection: req.collection,
        submitter_cid: req.submitter_cid,
        device_name: device_name.as_deref(),
        candidate_id,
        submitter_local_id: Some(&base_local_id),
        cloud_id: resolved_cloud_id.as_deref(),
        wanted_revision: req.wanted_revision,
        delivery_mode: req.delivery_mode,
        rendition: effective_rendition,
        sender_original_sha256: req.sender_original_sha256,
        facet: facet.as_deref(),
        folder_event_link,
        conditional_face_check: conditional || req.conditional_face_check,
        bytes: req.bytes,
        submitted_filename: req.submitted_filename,
    };
    let ScopedUpload {
        outcome: raw_outcome,
        primary_alias,
        payload_sha256,
    } = receive_scoped_upload(journal, raw_req, &metadata, store, source)?;
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());

    match raw_outcome {
        RawCollectionPhotoReceiptOutcome::Received {
            coordinate,
            receipt_id,
            digests,
            rendition,
            duplicate,
            written_filename,
            ..
        } => {
            if let Some(ref rev) = candidate_revision {
                wanted
                    .delivered_revisions
                    .insert(candidate_id.to_owned(), rev.clone());
            }
            wanted
                .delivered_aliases
                .insert(candidate_id.to_owned(), primary_alias.clone());
            wanted.items.insert(
                candidate_id.to_owned(),
                CollectionWantedEntry::Received {
                    receipt_id: receipt_id.clone(),
                    wanted_revision: req
                        .wanted_revision
                        .map(str::to_owned)
                        .unwrap_or_else(|| expected_wrev.clone()),
                    delivery_mode: req.delivery_mode,
                    coordinate: coordinate.clone(),
                    received_at: now_iso.clone(),
                    source_sha256: digests.preview.as_ref().map(|p| p.sha256.clone()),
                    source_bytes: digests.preview.as_ref().and_then(|p| p.bytes),
                    cloud_id: resolved_cloud_id.clone(),
                    conditional: conditional || req.conditional_face_check,
                    candidate_revision,
                    primary_alias: Some(primary_alias),
                    duplicate: false,
                },
            );
            save_collection_wanted(journal, req.collection, &wanted)?;
            if let Ok(mut devs) = load_collection_devices(journal, req.collection)
                && let Some(dev) = devs.devices.get_mut(req.submitter_cid)
            {
                dev.connected = true;
                dev.last_seen_at = Some(now_iso.clone());
                dev.last_upload_at = Some(now_iso);
                let _ = save_collection_devices(journal, req.collection, &devs);
            }
            Ok(CollectionPhotoCopyOutcome {
                receipt_id,
                coordinate,
                duplicate,
                settled: false,
                rendition,
                digests,
                delivery_mode: req.delivery_mode,
                written_filename,
                payload_sha256,
            })
        }
        RawCollectionPhotoReceiptOutcome::AlreadyReceived {
            coordinate,
            receipt_id,
            digests,
            rendition,
            linked_existing,
        } => {
            let resolved_receipt_id =
                receipt_id.unwrap_or_else(|| format!("rcpt-{}", &payload_sha256[..16]));
            let is_true_duplicate = if linked_existing {
                let lookup = PhotoReceiptLookup {
                    aliases: vec![primary_alias.clone()],
                    original_digest: None,
                    preview_sha256: None,
                };
                matches!(store.lookup_photo_receipt(&lookup, &pending_check),
                    Ok(PhotoReceiptMatch::Live { record, .. })
                    if record_is_duplicate_for_collection(&record, req.collection, Some(&primary_alias.alias_key_hash())))
            } else {
                false
            };
            let mut dirty = false;
            if let Some(ref rev) = candidate_revision
                && wanted.delivered_revisions.get(candidate_id) != Some(rev)
            {
                wanted
                    .delivered_revisions
                    .insert(candidate_id.to_owned(), rev.clone());
                dirty = true;
            }
            if wanted.delivered_aliases.get(candidate_id) != Some(&primary_alias) {
                wanted
                    .delivered_aliases
                    .insert(candidate_id.to_owned(), primary_alias.clone());
                dirty = true;
            }
            let needs_received_entry = !matches!(
                wanted.items.get(candidate_id),
                Some(CollectionWantedEntry::Received {
                    candidate_revision: existing_rev,
                    ..
                }) | Some(CollectionWantedEntry::Landed {
                    candidate_revision: existing_rev,
                    ..
                }) if *existing_rev == candidate_revision
            );
            if needs_received_entry {
                wanted.items.insert(
                    candidate_id.to_owned(),
                    CollectionWantedEntry::Received {
                        receipt_id: resolved_receipt_id.clone(),
                        wanted_revision: req
                            .wanted_revision
                            .map(str::to_owned)
                            .unwrap_or_else(|| expected_wrev.clone()),
                        delivery_mode: req.delivery_mode,
                        coordinate: coordinate.clone(),
                        received_at: now_iso,
                        source_sha256: digests.preview.as_ref().map(|p| p.sha256.clone()),
                        source_bytes: digests.preview.as_ref().and_then(|p| p.bytes),
                        cloud_id: resolved_cloud_id,
                        conditional: conditional || req.conditional_face_check,
                        candidate_revision,
                        primary_alias: Some(primary_alias),
                        duplicate: is_true_duplicate,
                    },
                );
                dirty = true;
            }
            if dirty {
                save_collection_wanted(journal, req.collection, &wanted)?;
            }
            let settled = SegmentDir::resolve(
                journal,
                &coordinate.day,
                &coordinate.segment,
                &coordinate.stream,
            )
            .ok()
            .is_some_and(|d| !library_photo_is_private(d.path()));
            Ok(CollectionPhotoCopyOutcome {
                receipt_id: resolved_receipt_id,
                coordinate,
                duplicate: true,
                settled,
                rendition,
                digests,
                delivery_mode: req.delivery_mode,
                written_filename: req.submitted_filename.to_owned(),
                payload_sha256,
            })
        }
        RawCollectionPhotoReceiptOutcome::SuppressedByOwner { .. } => Err(
            PhotoCopyError::NotWanted("photo was removed by the owner".to_owned()),
        ),
    }
}

// ---------------------------------------------------------------------------
// Dashboard / status snapshots & review candidate listing
// ---------------------------------------------------------------------------

#[derive(Default)]
struct FolderRangeAcc<'a> {
    photos: u64,
    days: HashSet<&'a str>,
    delta_photos: u64,
    delta_days: HashSet<&'a str>,
    earliest_date: Option<&'a str>,
    left_out_reasons: Vec<&'a str>,
}

impl<'a> FolderRangeAcc<'a> {
    fn observe(&mut self, d: &'a PhotoDecision, already_covered: bool, noise_dropped: bool) {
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
                if !already_covered {
                    self.delta_photos += 1;
                    if let Some(ld) = d.local_date.as_deref() {
                        self.delta_days.insert(ld);
                    }
                }
                if noise_dropped {
                    self.left_out_reasons.push("read_as_noise");
                }
            }
            DecisionKind::StageOthersFaceCheck | DecisionKind::LeftOut => {
                self.left_out_reasons.push(d.reason.as_str());
            }
        }
    }

    fn finish(self, covered: bool) -> CollectionRangeEstimate {
        let lo = aggregate_left_out_buckets(self.left_out_reasons);
        let delta_photos = if covered { 0 } else { self.delta_photos };
        let delta_days = if covered {
            0
        } else {
            self.delta_days.len() as u64
        };
        CollectionRangeEstimate {
            photos: self.photos,
            days: self.days.len() as u64,
            segments: self.photos,
            thoughts: self.photos,
            delta_photos,
            delta_days,
            delta_segments: delta_photos,
            delta_thoughts: delta_photos,
            covered,
            earliest_date: self.earliest_date.map(str::to_owned),
            left_out: lo.total as u64,
            left_out_reasons: lo.reasons.into_iter().map(|(k, v)| (k, v as u64)).collect(),
        }
    }
}

/// Check recorded per-device evidence that `(cid, folder_id)` previously synced
/// before the shared folder-photo path was active (recorded in `folder.json`
/// `pre_photo_path_devices` when this device synced with `folder_photos` off or
/// uploaded legacy inline photos). Never guesses from elapsed time or scans the
/// shared folder stream across devices — returns `false` (neutral copy) when
/// per-device history is unknown.
fn detect_preexisting_folder_for_device(journal: &Path, cid: &str, folder_id: &str) -> bool {
    let folder_hash = &sha256_hex(folder_id.as_bytes())[..32];
    let state_path = journal
        .join("config")
        .join("folders")
        .join(folder_hash)
        .join("folder.json");
    let Ok(Some(val)) = read_json_optional::<serde_json::Value>(&state_path) else {
        return false;
    };
    val.get("pre_photo_path_devices")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|arr| arr.iter().any(|item| item.as_str() == Some(cid)))
}

/// True when `record` already belongs to another source or alias beyond this
/// candidate's own alias (cross-source duplicate, same-folder byte duplicate,
/// or legacy v1 receipt), and false for a retry of the candidate's own alias.
fn record_is_duplicate_for_collection(
    record: &PhotoReceiptRecord,
    collection: &PhotoCollectionRef,
    own_alias_hash: Option<&str>,
) -> bool {
    let own_col_hash = collection_ref_hash(collection);
    if record.source_refs.is_empty() {
        return record.collection_hash.as_deref() != Some(own_col_hash.as_str());
    }
    record.source_refs.iter().any(|r| {
        own_alias_hash.is_some_and(|own| r.alias_hash != own)
            || r.collection_hash.as_deref() != Some(own_col_hash.as_str())
    })
}

/// Build the validated [`PhotoCollectionStatus`] snapshot for one watched folder.
///
/// Strictly read-only: creates zero directories or lock files. Treats an
/// `event_links.json`-only directory (no `state.json`) cleanly as
/// [`FolderPhotoUpgradeState::LegacyInlineOnly`].
pub fn folder_collection_status(
    journal: &Path,
    collection: &PhotoCollectionRef,
    store: &dyn PhotoReceiptStore,
) -> Result<PhotoCollectionStatus, String> {
    folder_collection_status_at(journal, collection, store, Timestamp::now())
}

pub fn folder_collection_status_at(
    journal: &Path,
    collection: &PhotoCollectionRef,
    store: &dyn PhotoReceiptStore,
    now: Timestamp,
) -> Result<PhotoCollectionStatus, String> {
    folder_collection_dashboard_snapshot_at(journal, collection, store, now).map(|(s, _)| s)
}

/// Build [`PhotoCollectionStatus`] plus dashboard-only UI details in a single
/// read-only pass (zero directories or lock files created when used with
/// [`crate::read_only_photo_receipt_store`]).
pub fn folder_collection_dashboard_snapshot(
    journal: &Path,
    collection: &PhotoCollectionRef,
    store: &dyn PhotoReceiptStore,
) -> Result<(PhotoCollectionStatus, FolderPhotoDashboardDetails), String> {
    folder_collection_dashboard_snapshot_at(journal, collection, store, Timestamp::now())
}

pub fn folder_collection_dashboard_snapshot_at(
    journal: &Path,
    collection: &PhotoCollectionRef,
    store: &dyn PhotoReceiptStore,
    now: Timestamp,
) -> Result<(PhotoCollectionStatus, FolderPhotoDashboardDetails), String> {
    read_folder_generation(journal, collection, || {
        read_folder_collection_dashboard_snapshot_at(journal, collection, store, now, false)
    })
}

fn read_folder_generation<T>(
    journal: &Path,
    collection: &PhotoCollectionRef,
    read: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let snapshot = || {
        let fp = crate::holding::file_fingerprint(
            &collection_root(journal, collection).join("state.json"),
        )
        .map_err(|e| e.to_string())?;
        if folder_delta_path(journal, collection)
            .try_exists()
            .map_err(|e| e.to_string())?
        {
            return Err(SCAN_BUSY.to_owned());
        }
        Ok(fp)
    };
    let before = snapshot()?;
    let out = read()?;
    check_folder_delta(journal, collection)?;
    if snapshot()? != before {
        return Err(SCAN_BUSY.to_owned());
    }
    Ok(out)
}

// A dashboard may still show the rest of the folder on a read error.
// An acknowledgement must not turn that partial view into an exact count.
fn count_evidence<T, E: std::fmt::Display>(
    value: Result<T, E>,
    strict: bool,
) -> Result<Option<T>, String> {
    match value {
        Ok(v) => Ok(Some(v)),
        Err(e) if strict => Err(e.to_string()),
        Err(_) => Ok(None),
    }
}

fn read_folder_collection_dashboard_snapshot_at(
    journal: &Path,
    collection: &PhotoCollectionRef,
    store: &dyn PhotoReceiptStore,
    now: Timestamp,
    strict_count: bool,
) -> Result<(PhotoCollectionStatus, FolderPhotoDashboardDetails), String> {
    collection.validate().map_err(|e| e.0)?;
    let fallback_name = match collection {
        PhotoCollectionRef::Folder { folder_id, .. } => folder_id.clone(),
        PhotoCollectionRef::Library { collection_id, .. } => collection_id.clone(),
    };
    let (thinking_ready, band4_paused) = read_thinking_and_band4(journal);
    let turned_off_path = collection_turned_off_path(journal, collection);
    let turned_off_marker: Option<TurnedOffMarker> = if turned_off_path.is_file() {
        read_json_optional(&turned_off_path).ok().flatten()
    } else {
        None
    };
    let turned_off = turned_off_path.is_file();
    let state_opt = load_collection_state(journal, collection)?;
    let Some(state) = state_opt else {
        let display_name = turned_off_marker
            .as_ref()
            .and_then(|m| m.display_name.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or(fallback_name);
        let device_attention = match (
            collection,
            turned_off_marker
                .as_ref()
                .and_then(|m| m.device_name.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty()),
        ) {
            (PhotoCollectionRef::Folder { device_cid, .. }, Some(dev_name)) => {
                vec![PerDeviceAttention {
                    cid: device_cid.clone(),
                    name: dev_name.to_owned(),
                    device_kind: String::new(),
                    connected: false,
                    access_state: String::new(),
                    waiting_on_device: 0,
                    attention_code: None,
                }]
            }
            _ => Vec::new(),
        };
        let upgraded = match collection {
            PhotoCollectionRef::Folder {
                device_cid,
                folder_id,
            } => detect_preexisting_folder_for_device(journal, device_cid, folder_id),
            PhotoCollectionRef::Library { .. } => false,
        };
        let status = PhotoCollectionStatus {
            contract_version: PHOTO_COLLECTION_CONTRACT_VERSION,
            collection: collection.clone(),
            display_name,
            state: if turned_off {
                PhotoCollectionState::Off
            } else {
                PhotoCollectionState::ReadyToSetUp
            },
            substate: if turned_off {
                "off".to_owned()
            } else {
                "never_set_up".to_owned()
            },
            interpretation: None,
            keep_originals: false,
            selection_revision: None,
            attention: None,
            device_attention,
            counts: PhotoCollectionCounts::default(),
            history_estimates: BTreeMap::new(),
            upgrade_state: if matches!(collection, PhotoCollectionRef::Folder { .. }) {
                FolderPhotoUpgradeState::LegacyInlineOnly
            } else {
                FolderPhotoUpgradeState::NotApplicable
            },
            recognized_export: None,
        };
        let details = FolderPhotoDashboardDetails {
            facet: turned_off_marker.and_then(|m| m.facet),
            upgraded_from_existing_folder: upgraded,
            thinking_ready,
            band4_paused,
            ..FolderPhotoDashboardDetails::default()
        };
        return Ok((status, details));
    };

    let candidates: BTreeMap<String, FolderPhotoCandidate> =
        load_folder_candidates(journal, collection)?
            .into_iter()
            .map(|c| (c.candidate_id.clone(), c))
            .collect();
    if strict_count
        && (state.scan_items_checked > 0 || !candidates.is_empty())
        && !collection_root(journal, collection)
            .join("selection/decisions.json")
            .try_exists()
            .map_err(|e| e.to_string())?
    {
        return Err("missing folder selection".into());
    }
    let decisions = load_folder_decisions(journal, collection)?;
    let corrections = load_collection_corrections(journal, collection)?;
    let keep_set: HashSet<&str> = corrections.keep_assets.iter().map(String::as_str).collect();
    let wanted = load_collection_wanted(journal, collection)?;
    let devices_file = load_collection_devices(journal, collection)?;
    let face_active = faceprints::photo_faces_active(journal).unwrap_or(false);

    let is_configured = state.is_configured();
    let current_range_is_all = state.chosen_range.as_deref() == Some("all");
    let current_start_ts = state
        .range_start_at
        .as_deref()
        .map(|s| parse_utc_ts(Some(s)));
    let current_end_ts = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));

    const PRESETS: [&str; 4] = ["30d", "6m", "1y", "all"];
    let mut preset_bounds = [None; 4];
    for (idx, preset) in PRESETS.iter().enumerate() {
        let (_, bound_iso, _) =
            resolve_range_bounds(&RangeSpec::Preset((*preset).to_owned()), now)?;
        preset_bounds[idx] = bound_iso.as_deref().map(|s| parse_utc_ts(Some(s)));
    }
    let mut preset_accs = [
        FolderRangeAcc::default(),
        FolderRangeAcc::default(),
        FolderRangeAcc::default(),
        FolderRangeAcc::default(),
    ];
    let mut extra_kept_counts = [0u64; 4];
    let mut extra_kept_none = 0u64;

    let pending_check = |rec: &PhotoReceiptRecord| record_has_live_or_pending_custody(journal, rec);
    let mut counts = PhotoCollectionCounts {
        scanned_total: decisions.len().max(state.scan_items_checked) as u64,
        ..PhotoCollectionCounts::default()
    };
    let mut active_left_out_reasons: Vec<&str> = Vec::new();
    let mut duplicates_matched = 0u64;
    let mut availability_breakdown = FolderPhotoAvailabilityBreakdown::default();
    let mut reviewable_counts = FolderPhotoReviewableCounts::default();
    let mut saw_legacy_inline_photo_receipt = false;

    for d in &decisions {
        let cand = candidates.get(&d.id);
        let w_entry = wanted.items.get(&d.id);
        if d.availability != CloudAvailability::LocalAvailable {
            counts.unavailable += 1;
        }
        if d.reason == "missing_capture_date" && d.decision == DecisionKind::LeftOut {
            counts.undated += 1;
        }
        if d.decision == DecisionKind::LeftOut
            && is_reviewable_left_out_reason(&d.reason)
            && let Some(bucket) = left_out_bucket(&d.reason)
        {
            reviewable_counts.left_out += 1;
            if bucket == "undated" {
                reviewable_counts.undated += 1;
            } else if bucket == "uncertain" {
                reviewable_counts.uncertain += 1;
            }
        }

        // Check durable receipt & post-Sense result file so counts update once Sense settles.
        let is_edited_new_rev =
            wanted.is_edited_new_revision(&d.id, cand.and_then(|c| c.revision.as_deref()));
        let mut receipt_live = false;
        let mut receipt_suppressed = false;
        let mut pending_analysis = false;
        let mut face_miss = w_entry
            .is_some_and(|entry| entry.face_miss(d, cand.and_then(|c| c.revision.as_deref())));
        let mut noise_dropped = !is_edited_new_rev
            && matches!(w_entry, Some(CollectionWantedEntry::NoiseDropped { .. }));
        let mut matched_duplicate = !is_edited_new_rev
            && matches!(
                w_entry,
                Some(
                    CollectionWantedEntry::Received {
                        duplicate: true,
                        ..
                    } | CollectionWantedEntry::Landed {
                        duplicate: true,
                        ..
                    }
                )
            );
        let mut live_receipt_record: Option<PhotoReceiptRecord> = None;

        if let Some(
            CollectionWantedEntry::Received {
                coordinate,
                candidate_revision,
                ..
            }
            | CollectionWantedEntry::Landed {
                coordinate,
                candidate_revision,
                ..
            },
        ) = w_entry
            && let Ok(seg_dir) = SegmentDir::resolve(
                journal,
                &coordinate.day,
                &coordinate.segment,
                &coordinate.stream,
            )
            && let Some(res) = count_evidence(
                read_json_optional::<serde_json::Value>(&seg_dir.path().join(LIBRARY_PHOTO_RESULT)),
                strict_count,
            )?
            .flatten()
        {
            let same_revision = !is_edited_new_rev
                && cand.is_none_or(|c| candidate_revision.as_deref() == c.revision.as_deref());
            match res["status"].as_str() {
                Some("kept") => {
                    let stub = PhotoReceipt {
                        schema: 2,
                        day: coordinate.day.clone(),
                        stream: coordinate.stream.clone(),
                        segment: coordinate.segment.clone(),
                        received_at: String::new(),
                        receipt_id: None,
                        source_sha256: None,
                        source_bytes: None,
                        owner_suppressed: false,
                    };
                    if !is_segment_live(journal, &stub) {
                        receipt_suppressed = true;
                    } else if same_revision {
                        receipt_live = true;
                    }
                }
                Some("pending")
                    if same_revision
                        && let Some(CollectionWantedEntry::Received { receipt_id, .. }) =
                            w_entry
                        && seg_dir.path().join(LIBRARY_PHOTO_RAW).is_file()
                        && count_evidence(
                            folder_copy_unavailable(journal, coordinate, receipt_id, false),
                            strict_count,
                        )? == Some(false) =>
                {
                    pending_analysis = true;
                }
                Some("left_out") if same_revision && res["reason"] == "others_no_face_match" => {
                    face_miss = d.decision == DecisionKind::StageOthersFaceCheck;
                }
                Some("left_out") if same_revision && !withdrawn_copy(&res) => {
                    noise_dropped = true;
                }

                _ => {}
            }
        }

        let need_receipt_lookup = (!receipt_live && !receipt_suppressed && !pending_analysis)
            || (receipt_live && !matched_duplicate);
        if need_receipt_lookup
            && let (
                PhotoCollectionRef::Folder {
                    device_cid,
                    folder_id,
                },
                Some(c),
            ) = (collection, cand)
            && let Some(check) = count_evidence(
                lookup_folder_receipt_state(
                    store,
                    device_cid,
                    folder_id,
                    &c.item_id,
                    wanted.delivered_revision(&d.id),
                    wanted.delivered_alias(&d.id),
                    c.revision.as_deref(),
                    is_edited_new_rev,
                    &pending_check,
                ),
                strict_count,
            )?
        {
            match check {
                FolderReceiptLookupState::OwnerSuppressed => {
                    if !receipt_live && !pending_analysis {
                        receipt_suppressed = true;
                    }
                }
                FolderReceiptLookupState::Live(record) => {
                    if is_folder_source_name(&record.stream) {
                        saw_legacy_inline_photo_receipt = true;
                    }
                    if !receipt_live && !receipt_suppressed && !pending_analysis {
                        let seg_dir = SegmentDir::resolve(
                            journal,
                            &record.day,
                            &record.segment,
                            &record.stream,
                        )
                        .ok();
                        if seg_dir
                            .as_ref()
                            .is_some_and(|sd| library_photo_is_private(sd.path()))
                        {
                            pending_analysis = true;
                        } else {
                            receipt_live = true;
                        }
                    }
                    live_receipt_record = Some(*record);
                }
                FolderReceiptLookupState::None => {}
            }
        }

        if receipt_live
            && !matched_duplicate
            && let (
                Some(rec),
                PhotoCollectionRef::Folder {
                    device_cid,
                    folder_id,
                },
                Some(c),
            ) = (live_receipt_record.as_ref(), collection, cand)
        {
            let own_alias = wanted.delivered_alias(&d.id).cloned().unwrap_or_else(|| {
                ReceiptAliasKey::FolderItem {
                    device_cid: device_cid.clone(),
                    folder_id: folder_id.clone(),
                    item_id: c.item_id.clone(),
                }
            });
            let own_hash = own_alias.alias_key_hash();
            if record_is_duplicate_for_collection(rec, collection, Some(&own_hash)) {
                matched_duplicate = true;
            }
        }

        let is_received = receipt_live || receipt_suppressed || pending_analysis;
        let is_gone = w_entry.is_some_and(CollectionWantedEntry::is_gone);
        if !is_received && !noise_dropped && !face_miss && !is_gone {
            match w_entry {
                Some(CollectionWantedEntry::NonCopy { status, .. }) => match status.canonical() {
                    WantedNonCopyStatus::UnsupportedOriginal => {
                        availability_breakdown.unsupported_original += 1;
                    }
                    WantedNonCopyStatus::CloudWaiting => {
                        availability_breakdown.cloud_waiting += 1;
                    }
                    WantedNonCopyStatus::Unavailable => {
                        availability_breakdown.unavailable += 1;
                    }
                    _ => match d.availability {
                        CloudAvailability::CloudOnly => availability_breakdown.cloud_only += 1,
                        CloudAvailability::OfflineReferenced => {
                            availability_breakdown.offline_referenced += 1;
                        }
                        CloudAvailability::Unavailable => availability_breakdown.unavailable += 1,
                        CloudAvailability::LocalAvailable => {}
                    },
                },
                _ => match d.availability {
                    CloudAvailability::CloudOnly => availability_breakdown.cloud_only += 1,
                    CloudAvailability::OfflineReferenced => {
                        availability_breakdown.offline_referenced += 1;
                    }
                    CloudAvailability::Unavailable => availability_breakdown.unavailable += 1,
                    CloudAvailability::LocalAvailable => {}
                },
            }
        }

        let eligible_now = is_configured
            && candidate_is_eligible_for_choice(
                d,
                &state,
                &corrections,
                face_active,
                current_start_ts,
                current_end_ts,
            );
        let already_covered = eligible_now || is_received;

        let is_owner_kept = keep_set.contains(d.id.as_str()) && d.decision == DecisionKind::Keep;
        if is_owner_kept {
            extra_kept_none += 1;
        }
        for (idx, acc) in preset_accs.iter_mut().enumerate() {
            let in_preset_window = d.time_qualification != CaptureTimeQualification::Missing
                && decision_in_window_ts(d.captured_ts, preset_bounds[idx], None);
            if in_preset_window {
                acc.observe(d, already_covered, noise_dropped);
            } else if is_owner_kept {
                extra_kept_counts[idx] += 1;
            }
        }

        if face_miss && !is_received {
            active_left_out_reasons.push("others_no_face_match");
        } else if eligible_now {
            counts.selected += 1;
            if desired_delivery_mode(&state, &d.id) == DeliveryMode::Original {
                counts.selected_originals += 1;
            }
            if is_received {
                counts.received += 1;
            }
            if pending_analysis {
                counts.pending_analysis += 1;
            } else if receipt_live {
                counts.in_journal += 1;
                if matched_duplicate {
                    duplicates_matched += 1;
                }
            } else if receipt_suppressed {
                counts.moved_to_trash_by_owner += 1;
            } else if noise_dropped {
                active_left_out_reasons.push("read_as_noise");
            } else if is_gone {
                // Permanently gone from device; no longer waiting.
            } else {
                counts.waiting_on_device += 1;
                if d.availability == CloudAvailability::LocalAvailable {
                    counts.available += 1;
                }
            }
        } else if d.decision == DecisionKind::LeftOut
            || d.decision == DecisionKind::StageOthersFaceCheck
        {
            active_left_out_reasons.push(d.reason.as_str());
        }
    }

    let lo_breakdown = aggregate_left_out_buckets(active_left_out_reasons);
    counts.left_out = lo_breakdown.total as u64;
    counts.left_out_reasons = lo_breakdown
        .reasons
        .into_iter()
        .map(|(k, v)| (k, v as u64))
        .collect();
    if matches!(collection, PhotoCollectionRef::Library { .. }) {
        counts.waiting_on_phone = Some(counts.waiting_on_device);
    }

    let mut history_estimates = BTreeMap::new();
    let mut extra_kept_by_range = BTreeMap::new();
    for (idx, (preset, acc)) in PRESETS.iter().zip(preset_accs).enumerate() {
        let covered = is_configured
            && (current_range_is_all
                || match (current_start_ts, preset_bounds[idx]) {
                    (Some(cur), Some(cand)) => cur <= cand,
                    _ => false,
                });
        history_estimates.insert((*preset).to_owned(), acc.finish(covered));
        extra_kept_by_range.insert((*preset).to_owned(), extra_kept_counts[idx]);
    }
    history_estimates.insert(
        "none".to_owned(),
        CollectionRangeEstimate {
            covered: state.chosen_range.as_deref() == Some("none"),
            ..CollectionRangeEstimate::default()
        },
    );
    extra_kept_by_range.insert("none".to_owned(), extra_kept_none);

    let effective_attention_code = normalize_folder_attention_code(state.attention_code.as_deref());
    let volume_offline = state.attention_code.as_deref() == Some("volume_offline")
        || devices_file
            .devices
            .values()
            .any(|dev| dev.access_state == "unavailable");

    let (top_state, substate) = if let Some(ref code) = effective_attention_code {
        (PhotoCollectionState::NeedsAttention, code.clone())
    } else if state.scan_active {
        (
            PhotoCollectionState::SettingUp,
            if state.scan_paused {
                "scan_paused".to_owned()
            } else {
                "scanning".to_owned()
            },
        )
    } else if !state.scan_complete {
        (
            PhotoCollectionState::ReadyToSetUp,
            "never_set_up".to_owned(),
        )
    } else if !is_configured {
        (PhotoCollectionState::SettingUp, "choose".to_owned())
    } else if state.paused {
        (PhotoCollectionState::Paused, "paused".to_owned())
    } else if volume_offline {
        (PhotoCollectionState::On, "volume_offline".to_owned())
    } else if counts.waiting_on_device > 0 || counts.pending_analysis > 0 {
        (PhotoCollectionState::On, "bringing_in".to_owned())
    } else {
        (PhotoCollectionState::On, "steady".to_owned())
    };

    let authorized = read_authorized_client_cids(journal);
    let link_last_seen = read_link_device_last_seen(journal);
    let mut last_upload_at: Option<String> = None;
    let mut last_scan_at: Option<String> = state.last_scan_at.clone();
    let mut device_attention: Vec<PerDeviceAttention> = devices_file
        .devices
        .values()
        .map(|dev| {
            if let Some(ref ts) = dev.last_upload_at
                && last_upload_at
                    .as_deref()
                    .is_none_or(|cur| ts.as_str() > cur)
            {
                last_upload_at = Some(ts.clone());
            }
            if let Some(ref ts) = dev.last_scan_at
                && last_scan_at.as_deref().is_none_or(|cur| ts.as_str() > cur)
            {
                last_scan_at = Some(ts.clone());
            }
            let ds = dev.to_device_state();
            let connected =
                device_is_connected(&ds, authorized.as_ref(), None, &link_last_seen, now);
            PerDeviceAttention {
                cid: dev.cid.clone(),
                name: dev.name.clone(),
                device_kind: dev.kind.clone(),
                connected,
                access_state: dev.access_state.clone(),
                waiting_on_device: dev.waiting_count.max(counts.waiting_on_device),
                attention_code: normalize_folder_attention_code(dev.attention_code.as_deref()),
            }
        })
        .collect();
    device_attention.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.cid.cmp(&b.cid)));

    let upgrade_state = match collection {
        PhotoCollectionRef::Folder { .. } => {
            if is_configured {
                FolderPhotoUpgradeState::SharedPhotoPathActive
            } else if state.scan_complete || state.scan_active {
                FolderPhotoUpgradeState::PendingChoice
            } else {
                FolderPhotoUpgradeState::LegacyInlineOnly
            }
        }
        PhotoCollectionRef::Library { .. } => FolderPhotoUpgradeState::NotApplicable,
    };

    let details = FolderPhotoDashboardDetails {
        chosen_range: state.chosen_range,
        range_start_at: state.range_start_at,
        facet: state.facet,
        scan_items_checked: state.scan_items_checked,
        scan_items_total: state.scan_items_total,
        last_scan_at,
        last_upload_at,
        duplicates_matched,
        availability_breakdown,
        extra_kept_by_range,
        reviewable_counts,
        upgraded_from_existing_folder: state.upgraded_from_existing_folder
            || saw_legacy_inline_photo_receipt,
        thinking_ready,
        band4_paused,
    };

    let status = PhotoCollectionStatus {
        contract_version: PHOTO_COLLECTION_CONTRACT_VERSION,
        collection: collection.clone(),
        display_name: if state.display_name.trim().is_empty() {
            fallback_name
        } else {
            state.display_name
        },
        state: top_state,
        substate,
        interpretation: state.interpretation,
        keep_originals: state.keep_originals,
        selection_revision: state.selection_revision,
        attention: effective_attention_code.map(|code| CollectionAttention {
            code,
            detail: state.attention_detail,
        }),
        device_attention,
        counts,
        history_estimates,
        upgrade_state,
        recognized_export: state.recognized_export,
    };
    status.validate().map_err(|e| e.0)?;
    Ok((status, details))
}

/// List all watched-folder photo collection statuses and dashboard details
/// present under `config/photos-collections/`, including turned-off markers
/// that carry a folder collection reference for an authorized device.
pub fn list_folder_collection_snapshots(
    journal: &Path,
    store: &dyn PhotoReceiptStore,
) -> Result<Vec<(PhotoCollectionStatus, FolderPhotoDashboardDetails)>, String> {
    let base = journal.join(COLLECTIONS_DIR_REL);
    if !base.is_dir() {
        return Ok(Vec::new());
    }
    let authorized = read_authorized_client_cids(journal);
    let mut seen: BTreeSet<PhotoCollectionRef> = BTreeSet::new();
    let mut out = Vec::new();
    for entry in fs::read_dir(&base).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let file_type = entry.file_type().map_err(|e| e.to_string())?;
        if file_type.is_dir() {
            let state_path = entry.path().join("state.json");
            let Some(state) = read_json_optional::<CollectionState>(&state_path)? else {
                continue;
            };
            let PhotoCollectionRef::Folder { ref device_cid, .. } = state.collection else {
                continue;
            };
            if !is_client_authorized(authorized.as_ref(), device_cid) {
                continue;
            }
            if seen.insert(state.collection.clone()) {
                out.push(folder_collection_dashboard_snapshot(
                    journal,
                    &state.collection,
                    store,
                )?);
            }
        }
    }
    for entry in fs::read_dir(&base).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if !(name_str.starts_with(".fld-") && name_str.ends_with(".turned_off.json")) {
            continue;
        }
        let Ok(Some(marker)) = read_json_optional::<TurnedOffMarker>(&entry.path()) else {
            continue;
        };
        let Some(col) = marker.collection else {
            continue;
        };
        let PhotoCollectionRef::Folder { ref device_cid, .. } = col else {
            continue;
        };
        if !is_client_authorized(authorized.as_ref(), device_cid) {
            continue;
        }
        if seen.insert(col.clone()) {
            out.push(folder_collection_dashboard_snapshot(journal, &col, store)?);
        }
    }
    out.sort_by(|a, b| a.0.collection.cmp(&b.0.collection));
    Ok(out)
}

/// List all watched-folder photo collection statuses present under
/// `config/photos-collections/`.
pub fn list_folder_collection_statuses(
    journal: &Path,
    store: &dyn PhotoReceiptStore,
) -> Result<Vec<PhotoCollectionStatus>, String> {
    list_folder_collection_snapshots(journal, store)
        .map(|rows| rows.into_iter().map(|(status, _)| status).collect())
}

/// O(1)-per-folder read-only count of watched-folder photo collections in
/// `needs_attention` for shell badge polling.
///
/// Strictly gated behind `folder_photos.enabled`, reads only `state.json`
/// (never `decisions.json`), acquires zero locks, ignores turned-off folders,
/// ignores non-folder library collections, and ignores unpaired devices when
/// `authorized_clients.json` is present.
/// Return the `(device_cid, folder_id)` keys of watched-folder photo collections
/// carrying an actionable `needs_attention` fault on an authorized device.
///
/// Strictly gated behind `folder_photos.enabled`, reads only `state.json`
/// (never `decisions.json`), acquires zero locks, ignores turned-off folders,
/// ignores non-folder library collections, and ignores unpaired devices when
/// `authorized_clients.json` is present.
#[must_use]
pub fn folder_photos_attention_keys(journal: &Path) -> BTreeSet<(String, String)> {
    let mut keys = BTreeSet::new();
    if !folder_photos_enabled(journal) {
        return keys;
    }
    let base = journal.join(COLLECTIONS_DIR_REL);
    let Ok(entries) = fs::read_dir(&base) else {
        return keys;
    };
    let authorized = read_authorized_client_cids(journal);
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if !ft.is_dir() {
            continue;
        }
        let Ok(Some(state)) =
            read_json_optional::<CollectionState>(&entry.path().join("state.json"))
        else {
            continue;
        };
        let PhotoCollectionRef::Folder {
            ref device_cid,
            ref folder_id,
        } = state.collection
        else {
            continue;
        };
        if collection_turned_off_path(journal, &state.collection).is_file() {
            continue;
        }
        if !is_client_authorized(authorized.as_ref(), device_cid) {
            continue;
        }
        if normalize_folder_attention_code(state.attention_code.as_deref()).is_some() {
            keys.insert((device_cid.clone(), folder_id.clone()));
        }
    }
    keys
}

/// Return the `(device_cid, folder_id)` keys of all watched-folder photo collections
/// present on an authorized device (active `state.json` or `.fld-*.turned_off.json`),
/// strictly O(1)-per-folder without reading `decisions.json`, `candidates.json`, `wanted.json`,
/// or opening SQLite.
#[must_use]
pub fn folder_photos_collection_keys(journal: &Path) -> BTreeSet<(String, String)> {
    let mut keys = BTreeSet::new();
    if !folder_photos_enabled(journal) {
        return keys;
    }
    let base = journal.join(COLLECTIONS_DIR_REL);
    let Ok(entries) = fs::read_dir(&base) else {
        return keys;
    };
    let authorized = read_authorized_client_cids(journal);
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            let Ok(Some(state)) =
                read_json_optional::<CollectionState>(&entry.path().join("state.json"))
            else {
                continue;
            };
            if let PhotoCollectionRef::Folder {
                device_cid,
                folder_id,
            } = state.collection
                && is_client_authorized(authorized.as_ref(), &device_cid)
            {
                keys.insert((device_cid, folder_id));
            }
            continue;
        }
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if !(name_str.starts_with(".fld-") && name_str.ends_with(".turned_off.json")) {
            continue;
        }
        let Ok(Some(marker)) = read_json_optional::<TurnedOffMarker>(&entry.path()) else {
            continue;
        };
        if let Some(PhotoCollectionRef::Folder {
            device_cid,
            folder_id,
        }) = marker.collection
            && is_client_authorized(authorized.as_ref(), &device_cid)
        {
            keys.insert((device_cid, folder_id));
        }
    }
    keys
}

/// Fast count of watched-folder photo collections in `needs_attention` for shell badge polling.
#[must_use]
pub fn folder_photos_needs_attention(journal: &Path) -> usize {
    folder_photos_attention_keys(journal).len()
}

/// Whether a left-out decision reason can actually be overridden by
/// `keep_candidate_ids` in `select_candidates` (excludes non-overridable
/// videos, non-photo files, screenshots, hidden items, and explicit drops).
fn is_reviewable_left_out_reason(reason: &str) -> bool {
    !matches!(
        reason,
        "video"
            | "non_photo"
            | "screenshot"
            | "hidden"
            | "owner_rule_drop"
            | "owner_rule_never_album"
    )
}

/// List reviewable undated/uncertain/left-out candidates for a watched folder.
pub fn list_folder_review_candidates(
    journal: &Path,
    collection: &PhotoCollectionRef,
    bucket_filter: Option<&str>,
) -> Result<Vec<FolderReviewCandidate>, String> {
    collection.validate().map_err(|e| e.0)?;
    read_folder_generation(journal, collection, || {
        let root = collection_root(journal, collection);
        if !root.join("state.json").is_file() {
            return Ok(Vec::new());
        }
        let candidates: BTreeMap<String, FolderPhotoCandidate> =
            load_folder_candidates(journal, collection)?
                .into_iter()
                .map(|c| (c.candidate_id.clone(), c))
                .collect();
        let decisions = load_folder_decisions(journal, collection)?;
        let mut out = Vec::new();
        for d in decisions {
            if d.decision != DecisionKind::LeftOut || !is_reviewable_left_out_reason(&d.reason) {
                continue;
            }
            let Some(bucket) = left_out_bucket(&d.reason) else {
                continue;
            };
            if let Some(filter) = bucket_filter.map(str::trim).filter(|s| !s.is_empty())
                && filter != "left_out"
                && bucket != filter
            {
                continue;
            }
            let Some(cand) = candidates.get(&d.id) else {
                continue;
            };
            out.push(FolderReviewCandidate {
                candidate_id: d.id,
                item_id: cand.item_id.clone(),
                relative_path: cand.relative_path.clone(),
                bucket: bucket.to_owned(),
                reason: d.reason,
                detail: d.detail,
                owner_marked: d.owner_marked,
                owner_marks: d.owner_marks,
                captured_at: d.captured_at.or(d.local_iso),
                local_date: d.local_date,
                availability: d.availability,
            });
        }
        out.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        Ok(out)
    })
}

// ---------------------------------------------------------------------------
// Non-primary PhotoCollectionRef::Library lifecycle (isolated holding store)
// ---------------------------------------------------------------------------

fn load_library_scan_rows(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<Vec<ScanAssetRow>, String> {
    let scan_dir = collection_root(journal, collection).join("scan");
    if !scan_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(&scan_dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("batch-") && n.ends_with(".json"))
        })
        .collect();
    files.sort();
    let mut by_id = BTreeMap::new();
    for path in files {
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let batch: LibraryScanBatchFile = serde_json::from_slice(&bytes)
            .map_err(|e| format!("corrupt library scan batch {}: {e}", path.display()))?;
        for row in batch.rows {
            if !is_hidden_asset(&row) {
                by_id.insert(row.id.clone(), row);
            }
        }
    }
    Ok(by_id.into_values().collect())
}

fn load_library_decisions(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<Vec<AssetDecision>, String> {
    Ok(
        read_json_optional(&collection_root(journal, collection).join("selection/decisions.json"))?
            .unwrap_or_default(),
    )
}

fn load_library_smart_catalog(
    journal: &Path,
    collection: &PhotoCollectionRef,
) -> Result<Option<Vec<SmartAlbumCatalogEntry>>, String> {
    read_json_optional(&collection_root(journal, collection).join("scan/smart_albums.json"))
}

fn write_library_selection_outputs(
    journal: &Path,
    collection: &PhotoCollectionRef,
    out: &SelectionOutput,
) -> Result<(), String> {
    let sel_dir = collection_root(journal, collection).join("selection");
    create_directory_with_mode(&sel_dir, PRIVATE_DIR_MODE).map_err(|e| e.to_string())?;
    write_json_private(&sel_dir.join("summary.json"), &out.summary)?;
    write_json_compact_private(&sel_dir.join("decisions.json"), &out.decisions)?;
    write_json_compact_private(&sel_dir.join("left_out.json"), &out.left_out)?;
    write_json_compact_private(&sel_dir.join("moments.json"), &out.moments)?;
    write_json_compact_private(&sel_dir.join("routine_places.json"), &out.routine_places)?;
    Ok(())
}

/// Start a full metadata-only scan on a non-primary [`PhotoCollectionRef::Library`].
#[allow(clippy::too_many_arguments)]
pub fn library_collection_scan_start(
    journal: &Path,
    collection: &PhotoCollectionRef,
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
    collection.validate().map_err(|e| e.0)?;
    let PhotoCollectionRef::Library { collection_id, .. } = collection else {
        return Err("expected a library collection".to_owned());
    };
    let _lock = lock_collection(journal, collection)?;
    let turned_off = collection_turned_off_path(journal, collection);
    if !activate && turned_off.is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let now_ts = Timestamp::now();
    let now_iso = solstone_core_time::utc_rfc3339(now_ts);
    let authorized = read_authorized_client_cids(journal);
    let existing = load_collection_state(journal, collection)?;
    if let Some(ref st) = existing
        && st.scan_active
        && let Some(ref owner) = st.scan_owner
        && owner.cid != cid
        && owner.active(now_ts)
        && is_client_authorized(authorized.as_ref(), &owner.cid)
    {
        return Err(SCAN_BUSY.to_owned());
    }

    let opts = SmartAlbumContractOptions {
        os_major: client_os_major,
        client_platform: client_platform.and_then(normalize_client_platform),
        require_captured_by_me: false,
        require_recently_saved: false,
    };
    let incoming_mode =
        resolve_smart_album_mode(&[], Some(&smart_albums), &opts).map_err(|e| e.0)?;
    if let Some(ref st) = existing
        && let Some(other_cid) = st.last_valid_scan_cid.as_deref()
        && other_cid != cid
        && is_client_authorized(authorized.as_ref(), other_cid)
        && st.last_valid_scan_mode.is_some_and(|m| m > incoming_mode)
    {
        return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
    }

    if activate {
        let _ = fs::remove_file(&turned_off);
    }
    let root = ensure_collection_dirs(journal, collection)?;
    let mut state =
        existing.unwrap_or_else(|| CollectionState::new(collection.clone(), collection_id.clone()));
    if state.scan_active
        && let Some(ref owner) = state.scan_owner
        && owner.cid == cid
        && scan_id.is_some()
        && owner.scan_id.as_deref() == scan_id
    {
        return Ok(());
    }
    state.scan_active = true;
    state.scan_owner = None;
    save_collection_state(journal, collection, &state)?;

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

    let mut devices = load_collection_devices(journal, collection)?;
    let dev = devices.devices.entry(cid.to_owned()).or_default();
    dev.cid = cid.to_owned();
    dev.name = device_name.to_owned();
    dev.kind = if device_kind.is_empty() {
        "iphone".to_owned()
    } else {
        device_kind.to_owned()
    };
    dev.connected = true;
    dev.last_seen_at = Some(now_iso.clone());
    dev.access_state = access_state.to_owned();
    dev.os_major = opts.os_major;
    dev.client_platform = opts.client_platform.clone();
    save_collection_devices(journal, collection, &devices)?;

    state.scan_owner = Some(ScanOwner::new(cid, scan_id.map(str::to_owned), &now_iso));
    state.scan_os_major = opts.os_major;
    state.scan_client_platform = opts.client_platform;
    state.scan_earliest_item_at = None;
    state.scan_paused = false;
    state.scan_items_checked = 0;
    state.scan_items_total = total_items;
    state.attention_code = attention_for_access(access_state);
    state.attention_detail = None;
    state.updated_at = Some(now_iso);
    save_collection_state(journal, collection, &state)?;
    Ok(())
}

/// Append one scan batch to a non-primary [`PhotoCollectionRef::Library`].
pub fn library_collection_scan_batch(
    journal: &Path,
    collection: &PhotoCollectionRef,
    cid: &str,
    batch_index: u32,
    rows: Vec<ScanAssetRow>,
    items_checked: Option<usize>,
    scan_id: Option<&str>,
) -> Result<usize, String> {
    if rows.len() > MAX_FOLDER_BATCH_CANDIDATES {
        return Err(format!(
            "scan batch exceeds {MAX_FOLDER_BATCH_CANDIDATES} rows ({})",
            rows.len()
        ));
    }
    collection.validate().map_err(|e| e.0)?;
    let _lock = lock_collection(journal, collection)?;
    if collection_turned_off_path(journal, collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let mut state =
        load_collection_state(journal, collection)?.ok_or_else(|| SCAN_RESTART.to_owned())?;
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let owner = require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?;
    let filtered: Vec<ScanAssetRow> = rows.into_iter().filter(|r| !is_hidden_asset(r)).collect();
    let accepted = filtered.len();
    let root = ensure_collection_dirs(journal, collection)?;
    let batch_path = root.join(format!("scan/batch-{batch_index:06}.json"));
    if owner.seed_legacy_batch(batch_index, || {
        Ok(read_json_optional::<LibraryScanBatchFile>(&batch_path)?
            .map(|batch| batch.rows.iter().filter(|r| !is_hidden_asset(r)).count()))
    }) {
        save_collection_state(journal, collection, &state)?;
    }
    write_json_compact_private(
        &batch_path,
        &LibraryScanBatchFile {
            batch_index,
            rows: filtered,
        },
    )?;
    let checked = require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?
        .record_batch(
            batch_index,
            accepted,
            state.scan_items_checked,
            items_checked,
            &now_iso,
        );
    state.scan_items_checked = checked;
    if state.scan_items_total < state.scan_items_checked {
        state.scan_items_total = state.scan_items_checked;
    }
    state.updated_at = Some(now_iso);
    save_collection_state(journal, collection, &state)?;
    Ok(accepted)
}

/// Finish a full metadata scan on a non-primary [`PhotoCollectionRef::Library`].
#[allow(clippy::too_many_arguments)]
pub fn library_collection_scan_finish(
    journal: &Path,
    collection: &PhotoCollectionRef,
    cid: &str,
    items_checked: Option<usize>,
    earliest_item_at: Option<String>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
    scan_id: Option<&str>,
) -> Result<SelectionSummary, String> {
    collection.validate().map_err(|e| e.0)?;
    let _lock = lock_collection(journal, collection)?;
    if collection_turned_off_path(journal, collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let mut state =
        load_collection_state(journal, collection)?.ok_or_else(|| SCAN_RESTART.to_owned())?;
    require_scan_owner(state.scan_active, &mut state.scan_owner, cid, scan_id)?;
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let rows = load_library_scan_rows(journal, collection)?;
    let catalog = load_library_smart_catalog(journal, collection)?;
    let corrections = load_collection_corrections(journal, collection)?;
    let opts = SmartAlbumContractOptions {
        os_major: state.scan_os_major,
        client_platform: state.scan_client_platform.clone(),
        require_captured_by_me: false,
        require_recently_saved: false,
    };
    let (out, resolved_mode) = select_library_rows_with_options(
        &rows,
        &SelectionConfig::v2(),
        &corrections,
        catalog.as_deref(),
        &opts,
        &owner_zone_name(journal),
        GeoResolver::shared(),
    )
    .map_err(|e| e.0)?;
    write_library_selection_outputs(journal, collection, &out)?;
    let mut wanted = load_collection_wanted(journal, collection)?;
    if wanted.clear_gone_for_ids(rows.iter().map(|r| r.id.as_str())) {
        save_collection_wanted(journal, collection, &wanted)?;
    }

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
    if earliest_item_at.is_some() {
        state.scan_earliest_item_at = earliest_item_at;
    }
    if let Some(acc) = access_state {
        state.attention_code = attention_for_access(acc);
    }
    state.last_scan_at = Some(now_iso.clone());
    state.last_valid_scan_cid = Some(cid.to_owned());
    state.last_valid_scan_mode = Some(resolved_mode);
    state.selection_revision = Some(compute_library_selection_revision(
        &out.decisions,
        &corrections,
    ));
    state.updated_at = Some(now_iso.clone());
    save_collection_state(journal, collection, &state)?;

    let mut devices = load_collection_devices(journal, collection)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.clone());
        dev.last_scan_at = Some(now_iso);
        dev.max_smart_album_mode = dev.max_smart_album_mode.max(Some(resolved_mode));
        if let Some(acc) = access_state {
            dev.access_state = acc.to_owned();
        }
        if let Some(cnt) = icloud_waiting_count {
            dev.waiting_count = cnt;
        }
        save_collection_devices(journal, collection, &devices)?;
    }
    Ok(out.summary)
}

/// Apply incremental changes to a non-primary [`PhotoCollectionRef::Library`],
/// carrying the same omitted-catalog non-owner isolation as `holding.rs`.
#[allow(clippy::too_many_arguments)]
pub fn library_collection_scan_changes(
    journal: &Path,
    collection: &PhotoCollectionRef,
    cid: &str,
    added_or_updated: Vec<ScanAssetRow>,
    removed_ids: Vec<String>,
    smart_albums: Option<Vec<SmartAlbumCatalogEntry>>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
    client_os_major: Option<u32>,
    client_platform: Option<&str>,
) -> Result<SelectionSummary, String> {
    collection.validate().map_err(|e| e.0)?;
    let _lock = lock_collection(journal, collection)?;
    if collection_turned_off_path(journal, collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let mut state =
        load_collection_state(journal, collection)?.ok_or_else(|| SCAN_RESTART.to_owned())?;
    require_finished_scan_batches(state.scan_active, state.scan_owner.as_ref())?;
    let authorized = read_authorized_client_cids(journal);
    let other_mode = state
        .last_valid_scan_cid
        .as_deref()
        .filter(|other| *other != cid && is_client_authorized(authorized.as_ref(), other))
        .and(state.last_valid_scan_mode);

    let incoming_rows: Vec<ScanAssetRow> = added_or_updated
        .into_iter()
        .filter(|r| !is_hidden_asset(r))
        .collect();
    let incoming_ids: Vec<String> = incoming_rows.iter().map(|r| r.id.clone()).collect();
    let opts = SmartAlbumContractOptions {
        os_major: client_os_major.or(state.scan_os_major),
        client_platform: client_platform
            .and_then(normalize_client_platform)
            .or_else(|| state.scan_client_platform.clone()),
        require_captured_by_me: state.last_valid_scan_mode
            == Some(AppleSmartAlbumMode::CapturedByMe),
        require_recently_saved: state
            .last_valid_scan_mode
            .is_some_and(|m| m >= AppleSmartAlbumMode::RecentsMinusSaved),
    };

    if let Some(catalog) = smart_albums.as_deref() {
        let mode = resolve_smart_album_mode(&[], Some(catalog), &opts).map_err(|e| e.0)?;
        if other_mode.is_some_and(|om| om > mode) {
            return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
        }
        if state.last_valid_scan_mode.is_some_and(|m| m != mode) {
            return Err(SCAN_RESTART.to_owned());
        }
    } else {
        if let Some(om) = other_mode {
            let caller_mode = if rows_contain_captured_by_me(&incoming_rows) {
                Some(AppleSmartAlbumMode::CapturedByMe)
            } else if rows_contain_recently_saved(&incoming_rows) {
                Some(AppleSmartAlbumMode::RecentsMinusSaved)
            } else {
                None
            };
            if caller_mode.is_some_and(|cm| om > cm) {
                return Err(HIGHER_FIDELITY_SCAN_ACTIVE.to_owned());
            }
            return Err(NON_OWNER_CATALOG_REQUIRED.to_owned());
        }
        if !state.scan_complete || state.last_valid_scan_mode.is_none() {
            return Err(SCAN_RESTART.to_owned());
        }
    }

    let existing_catalog = load_library_smart_catalog(journal, collection)?;
    let effective_catalog = smart_albums.as_deref().or(existing_catalog.as_deref());
    let mut by_id: BTreeMap<String, ScanAssetRow> = load_library_scan_rows(journal, collection)?
        .into_iter()
        .map(|r| (r.id.clone(), r))
        .collect();
    for rid in &removed_ids {
        by_id.remove(rid);
    }
    for row in incoming_rows {
        by_id.insert(row.id.clone(), row);
    }
    let merged: Vec<ScanAssetRow> = by_id.into_values().collect();
    let corrections = load_collection_corrections(journal, collection)?;
    let (out, resolved_mode) = select_library_rows_with_options(
        &merged,
        &SelectionConfig::v2(),
        &corrections,
        effective_catalog,
        &opts,
        &owner_zone_name(journal),
        GeoResolver::shared(),
    )
    .map_err(|e| e.0)?;

    let root = ensure_collection_dirs(journal, collection)?;
    if let Some(ref cat) = smart_albums {
        write_json_private(&root.join("scan/smart_albums.json"), cat)?;
    }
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
    for (idx, chunk) in merged.chunks(1_000).enumerate() {
        write_json_compact_private(
            &scan_dir.join(format!("batch-{idx:06}.json")),
            &LibraryScanBatchFile {
                batch_index: idx as u32,
                rows: chunk.to_vec(),
            },
        )?;
    }
    write_library_selection_outputs(journal, collection, &out)?;
    if !incoming_ids.is_empty() {
        let mut wanted = load_collection_wanted(journal, collection)?;
        if wanted.clear_gone_for_ids(incoming_ids.iter().map(String::as_str)) {
            save_collection_wanted(journal, collection, &wanted)?;
        }
    }

    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    state.scan_items_checked = merged.len();
    state.scan_items_total = merged.len();
    state.last_scan_at = Some(now_iso.clone());
    state.last_valid_scan_cid = Some(cid.to_owned());
    state.last_valid_scan_mode = Some(resolved_mode);
    state.selection_revision = Some(compute_library_selection_revision(
        &out.decisions,
        &corrections,
    ));
    if let Some(acc) = access_state {
        state.attention_code = attention_for_access(acc);
    }
    state.updated_at = Some(now_iso.clone());
    save_collection_state(journal, collection, &state)?;

    let mut devices = load_collection_devices(journal, collection)?;
    if let Some(dev) = devices.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.clone());
        dev.last_scan_at = Some(now_iso);
        if let Some(cnt) = icloud_waiting_count {
            dev.waiting_count = cnt;
        }
        save_collection_devices(journal, collection, &devices)?;
    }
    Ok(out.summary)
}

/// Choose range on a non-primary [`PhotoCollectionRef::Library`].
pub fn library_collection_choose_range(
    journal: &Path,
    collection: &PhotoCollectionRef,
    spec: &RangeSpec,
) -> Result<(), String> {
    collection.validate().map_err(|e| e.0)?;
    let _lock = lock_collection(journal, collection)?;
    if collection_turned_off_path(journal, collection).is_file() {
        return Err(COLLECTION_TURNED_OFF.to_owned());
    }
    let Some(mut state) = load_collection_state(journal, collection)? else {
        return Err(COLLECTION_NOT_SET_UP.to_owned());
    };
    if state.scan_active || !state.scan_complete {
        return Err(COLLECTION_SCAN_INCOMPLETE.to_owned());
    }
    let now = Timestamp::now();
    let (key, start_at, end_at) = resolve_range_bounds(spec, now)?;
    let now_iso = solstone_core_time::utc_rfc3339(now);
    state.chosen_range = Some(key);
    state.range_start_at = start_at;
    state.range_end_at = end_at;
    state.chosen_at = Some(now_iso.clone());
    state.paused = false;
    state.updated_at = Some(now_iso);
    save_collection_state(journal, collection, &state)
}

/// Update device status on a non-primary [`PhotoCollectionRef::Library`].
#[allow(clippy::too_many_arguments)]
pub fn library_collection_update_status(
    journal: &Path,
    collection: &PhotoCollectionRef,
    cid: &str,
    device_name: Option<&str>,
    device_kind: Option<&str>,
    access_state: Option<&str>,
    icloud_waiting_count: Option<u64>,
    scan_paused: Option<bool>,
) -> Result<(), String> {
    collection.validate().map_err(|e| e.0)?;
    let _lock = lock_collection(journal, collection)?;
    if collection_turned_off_path(journal, collection).is_file() {
        return Ok(());
    }
    let PhotoCollectionRef::Library { collection_id, .. } = collection else {
        return Err("expected a library collection".to_owned());
    };
    let _ = ensure_collection_dirs(journal, collection)?;
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut state = load_collection_state(journal, collection)?
        .unwrap_or_else(|| CollectionState::new(collection.clone(), collection_id.clone()));
    if let Some(sp) = scan_paused {
        state.scan_paused = sp;
    }
    if let Some(acc) = access_state {
        state.attention_code = attention_for_access(acc);
    }
    state.updated_at = Some(now_iso.clone());
    save_collection_state(journal, collection, &state)?;

    let mut devices = load_collection_devices(journal, collection)?;
    let dev = devices.devices.entry(cid.to_owned()).or_default();
    dev.cid = cid.to_owned();
    if let Some(n) = device_name.map(str::trim).filter(|s| !s.is_empty()) {
        dev.name = n.to_owned();
    }
    if let Some(k) = device_kind.map(str::trim).filter(|s| !s.is_empty()) {
        dev.kind = k.to_owned();
    }
    dev.connected = true;
    dev.last_seen_at = Some(now_iso);
    if let Some(acc) = access_state {
        dev.access_state = acc.to_owned();
    }
    if let Some(cnt) = icloud_waiting_count {
        dev.waiting_count = cnt;
    }
    save_collection_devices(journal, collection, &devices)?;
    Ok(())
}

/// Lease wanted items on a non-primary [`PhotoCollectionRef::Library`].
pub fn lease_library_collection_wanted(
    journal: &Path,
    collection: &PhotoCollectionRef,
    cid: &str,
    limit: usize,
    store: &dyn PhotoReceiptStore,
) -> Result<WantedResponse, String> {
    collection.validate().map_err(|e| e.0)?;
    let PhotoCollectionRef::Library { collection_id, .. } = collection else {
        return Err("expected a library collection".to_owned());
    };
    let root = collection_root(journal, collection);
    if !root.join("state.json").is_file()
        || collection_turned_off_path(journal, collection).is_file()
    {
        return Ok(WantedResponse {
            device_remaining: None,
            remaining_asset_ids: None,
            backpressured: false,
            paused: false,
            range: None,
            wanted: Vec::new(),
            remaining: 0,
        });
    }
    let _lock = lock_collection(journal, collection)?;
    let Some(state) = load_collection_state(journal, collection)? else {
        return Ok(WantedResponse {
            device_remaining: None,
            remaining_asset_ids: None,
            backpressured: false,
            paused: false,
            range: None,
            wanted: Vec::new(),
            remaining: 0,
        });
    };
    if state.paused
        || state.scan_active
        || state.attention_code.is_some()
        || !state.scan_complete
        || state.chosen_range.is_none()
    {
        return Ok(WantedResponse {
            device_remaining: None,
            remaining_asset_ids: None,
            backpressured: false,
            paused: state.paused,
            range: state.chosen_range,
            wanted: Vec::new(),
            remaining: 0,
        });
    }

    let now = Timestamp::now();
    let now_iso = solstone_core_time::utc_rfc3339(now);
    let expires_iso = solstone_core_time::utc_rfc3339(
        now.checked_add(SignedDuration::from_secs(DEFAULT_LEASE_SECONDS))
            .unwrap_or(now),
    );
    let start_ts = state
        .range_start_at
        .as_deref()
        .map(|s| parse_utc_ts(Some(s)));
    let end_ts = state.range_end_at.as_deref().map(|s| parse_utc_ts(Some(s)));
    let srev = state
        .selection_revision
        .clone()
        .unwrap_or_else(|| "srev-empty".to_owned());
    let mut decisions = load_library_decisions(journal, collection)?;
    decisions.sort_by(|a, b| {
        b.captured_ts
            .total_cmp(&a.captured_ts)
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut wanted = load_collection_wanted(journal, collection)?;
    let pending_check = |rec: &PhotoReceiptRecord| record_has_live_or_pending_custody(journal, rec);
    let take_n = limit.clamp(1, MAX_WANTED_LIMIT);
    let mut total = 0usize;
    let mut leased = Vec::new();

    for d in &decisions {
        if d.decision != DecisionKind::Keep
            || !decision_in_window_ts(d.captured_ts, start_ts, end_ts)
        {
            continue;
        }
        let mut aliases = vec![ReceiptAliasKey::LibraryInventoryAsset {
            collection_id: collection_id.clone(),
            submitter_cid: cid.to_owned(),
            local_id: d.id.clone(),
        }];
        if let Some(ref cloud) = d.cloud_id {
            aliases.push(ReceiptAliasKey::AppleCloud {
                cloud_id: cloud.clone(),
            });
        }
        let lookup = PhotoReceiptLookup {
            aliases,
            original_digest: None,
            preview_sha256: None,
        };
        if matches!(
            store
                .lookup_photo_receipt(&lookup, &pending_check)
                .map_err(|e| e.to_string())?,
            PhotoReceiptMatch::Live { .. } | PhotoReceiptMatch::OwnerSuppressed { .. }
        ) {
            continue;
        }
        match wanted.items.get(&d.id) {
            Some(entry) if entry.is_gone() => continue,
            Some(
                CollectionWantedEntry::Received { .. }
                | CollectionWantedEntry::Landed { .. }
                | CollectionWantedEntry::NoiseDropped { .. }
                | CollectionWantedEntry::OthersNoFaceMatch { .. },
            ) => continue,
            Some(CollectionWantedEntry::Leased { expires_at, .. })
                if expires_at.parse::<Timestamp>().is_ok_and(|e| e > now) =>
            {
                total += 1;
                continue;
            }
            _ => {}
        }
        total += 1;
        if leased.len() < take_n {
            let wrev = compute_wanted_revision(&srev, &d.id, DeliveryMode::Preview512, None);
            wanted.items.insert(
                d.id.clone(),
                CollectionWantedEntry::Leased {
                    cid: cid.to_owned(),
                    wanted_revision: wrev,
                    delivery_mode: DeliveryMode::Preview512,
                    leased_at: now_iso.clone(),
                    expires_at: expires_iso.clone(),
                },
            );
            leased.push(WantedItem {
                asset_id: d.id.clone(),
                can_report_gone: true,
                cloud_id: d.cloud_id.clone(),
                max_edge: PREVIEW_512_MAX_EDGE,
                captured_at: d.captured_at.clone(),
                reason_kind: "keep".to_owned(),
            });
        }
    }
    if !leased.is_empty() {
        save_collection_wanted(journal, collection, &wanted)?;
    }
    Ok(WantedResponse {
        device_remaining: None,
        remaining_asset_ids: None,
        backpressured: false,
        paused: false,
        range: state.chosen_range,
        remaining: total.saturating_sub(leased.len()),
        wanted: leased,
    })
}

/// Record a non-copy status (`"gone"` or `"icloud_waiting"`) on a non-primary
/// [`PhotoCollectionRef::Library`].
pub fn mark_library_collection_non_copy(
    journal: &Path,
    collection: &PhotoCollectionRef,
    cid: &str,
    asset_id: &str,
    status: &str,
) -> Result<&'static str, String> {
    if !matches!(status, "gone" | "icloud_waiting") {
        return Err(format!("unsupported non-copy status: {status}"));
    }
    collection.validate().map_err(|e| e.0)?;
    if !collection_root(journal, collection)
        .join("state.json")
        .is_file()
    {
        return Ok("deferred");
    }
    let _lock = lock_collection(journal, collection)?;
    let Some(state) = load_collection_state(journal, collection)? else {
        return Ok("deferred");
    };
    if state.paused
        || state.scan_active
        || state.chosen_range.is_none()
        || state.attention_code.is_some()
    {
        return Ok("deferred");
    }
    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut wanted = load_collection_wanted(journal, collection)?;
    let Some(CollectionWantedEntry::Leased {
        cid: holder,
        wanted_revision,
        ..
    }) = wanted.items.get(asset_id).cloned()
    else {
        return Ok("deferred");
    };
    if holder != cid {
        return Ok("deferred");
    }
    let (ack, next) = if status == "gone" {
        ("gone", CollectionWantedEntry::Gone { at: now_iso })
    } else {
        (
            "icloud_waiting",
            CollectionWantedEntry::NonCopy {
                status: WantedNonCopyStatus::CloudWaiting,
                cid: cid.to_owned(),
                wanted_revision,
                at: now_iso,
                detail: None,
                current_revision: None,
            },
        )
    };
    wanted.items.insert(asset_id.to_owned(), next);
    save_collection_wanted(journal, collection, &wanted)?;
    Ok(ack)
}

// ---------------------------------------------------------------------------
// Unpair cleanup (strictly one collection lock at a time, never unlinks .lock)
// ---------------------------------------------------------------------------

/// Remove an unpaired device `cid` from every collection under
/// `config/photos-collections/`, turning off watched-folder collections owned
/// exclusively by `cid` while leaving all other devices' folders and libraries
/// untouched. Never unlinks `.lock` files.
pub fn remove_unpaired_device_collections(journal: &Path, cid: &str) -> Result<usize, String> {
    remove_collections(journal, cid, false)
}

// Activity can arrive before the first scan establishes state.json.
// Only the exact directory written by record_folder_event_links identifies
// an owner. Recheck it under the collection lock before removing anything.
fn prescan_folder(journal: &Path, root: &Path) -> Result<PhotoCollectionRef, String> {
    for item in fs::read_dir(root).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        if item.file_name() != "event_links.json" {
            return Err("missing collection identity".into());
        }
        crate::cleanup_entry(&item.path(), false)?;
    }
    let links = read_json_optional::<FolderEventLinksFile>(&root.join("event_links.json"))?
        .ok_or("missing collection identity")?;
    let first = links.links.values().next().ok_or("empty folder links")?;
    let collection = PhotoCollectionRef::Folder {
        device_cid: first.device_cid.clone(),
        folder_id: first.folder_id.clone(),
    };
    collection.validate().map_err(|e| e.0)?;
    if links.schema != 1
        || collection_root(journal, &collection) != root
        || links.links.iter().any(|(key, link)| {
            solstone_core_format::folder::check_relative_path(key).is_err()
                || *key != link.relative_path
                || link.device_cid != first.device_cid
                || link.folder_id != first.folder_id
                || link.updated_at.parse::<Timestamp>().is_err()
                || solstone_core_format::calendar::segment_window(
                    &link.event_day,
                    &link.event_segment,
                )
                .is_none()
        })
    {
        return Err("inconsistent folder links".into());
    }
    Ok(collection)
}

pub(crate) fn remove_collections(journal: &Path, cid: &str, strict: bool) -> Result<usize, String> {
    let base = journal.join(COLLECTIONS_DIR_REL);
    let exists = if strict {
        crate::cleanup_entry(&base, true)?
    } else {
        base.is_dir()
    };
    if !exists {
        return Ok(0);
    }
    let mut collections = Vec::new();
    for entry in fs::read_dir(&base).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        #[cfg(windows)]
        if strict {
            crate::cleanup_entry(&entry.path(), kind.is_dir())?;
        }
        if strict && kind.is_symlink() {
            return Err("linked collection entry".into());
        }
        if !kind.is_dir() {
            continue;
        }
        let state_path = entry.path().join("state.json");
        if strict {
            crate::cleanup_entry(&state_path, false)?;
        }
        match read_json_optional::<CollectionState>(&state_path) {
            Ok(Some(state)) => {
                if strict {
                    state.collection.validate().map_err(|e| e.0)?;
                    if state.schema != 1
                        || collection_root(journal, &state.collection) != entry.path()
                    {
                        return Err("inconsistent collection identity".into());
                    }
                }
                collections.push(state.collection);
            }
            Ok(None)
                if strict
                    && fs::read_dir(entry.path())
                        .map_err(|e| e.to_string())?
                        .next()
                        .is_some() =>
            {
                collections.push(prescan_folder(journal, &entry.path())?);
            }
            #[cfg(windows)]
            Ok(None) if strict => {
                let name = entry.file_name();
                let name = name.to_str().ok_or("invalid collection directory")?;
                if let Some(key) = name.strip_prefix("fld-") {
                    if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
                        return Err("invalid collection directory".into());
                    }
                    let marker = base.join(format!(".{name}.turned_off.json"));
                    crate::cleanup_entry(&marker, false)?;
                    let saved = read_json_optional::<TurnedOffMarker>(&marker)?
                        .ok_or("missing folder marker")?;
                    if saved.turned_off_at.parse::<Timestamp>().is_err()
                        || saved
                            .collection
                            .as_ref()
                            .is_some_and(|col| collection_storage_key(col) != name)
                    {
                        return Err("invalid folder marker".into());
                    }
                }
            }
            Err(error) if strict => return Err(error),
            _ => {}
        }
    }

    let now_iso = solstone_core_time::utc_rfc3339(Timestamp::now());
    let mut touched = 0usize;
    for collection in collections {
        let _lock = lock_collection(journal, &collection)?;
        let root = collection_root(journal, &collection);
        if strict {
            if !crate::cleanup_entry(&root, true)? {
                continue;
            }
            for dir in ["scan", "wanted"] {
                crate::cleanup_entry(&root.join(dir), true)?;
            }
            for file in ["state.json", "devices.json", "wanted/state.json"] {
                crate::cleanup_entry(&root.join(file), false)?;
            }
            if let Some(mut state) = load_collection_state(journal, &collection)? {
                if state.collection != collection || state.schema != 1 {
                    return Err("changed collection identity".into());
                }
                if matches!(&collection, PhotoCollectionRef::Library { .. }) {
                    retire_library_writer(journal, &mut state, cid)?;
                }
            } else if prescan_folder(journal, &root)? != collection {
                return Err("changed collection identity".into());
            }
        } else if !root.is_dir() {
            continue;
        }
        match &collection {
            PhotoCollectionRef::Folder { device_cid, .. } if device_cid == cid => {
                let candidates: BTreeMap<String, FolderPhotoCandidate> =
                    match read_folder_batches(journal, &collection, strict) {
                        Err(error) if strict => return Err(error),
                        rows => rows.unwrap_or_default(),
                    }
                    .into_iter()
                    .map(|c| (c.candidate_id.clone(), c))
                    .collect();
                let wanted = load_collection_wanted(journal, &collection);
                if let Ok(wanted) = wanted {
                    let cancelled = cancel_all_pending_collection_revisions(
                        journal,
                        &collection,
                        &candidates,
                        &wanted,
                        "source_off",
                    );
                    if strict {
                        cancelled?;
                    }
                } else if strict {
                    wanted?;
                }
                let turn_off = || {
                    write_json_private(
                        &collection_turned_off_path(journal, &collection),
                        &serde_json::json!({ "turned_off_at": now_iso }),
                    )
                };
                // Keep state.json as the retry anchor until the independent
                // turned-off marker has reached stable storage.
                if strict {
                    turn_off()?;
                    solstone_core_journal_io::sync_dir(journal, COLLECTIONS_DIR_REL)
                        .map_err(|e| e.to_string())?;
                    // Leave the identifying record in place throughout
                    // recursive deletion. Only an empty shell may outlive it.
                    for item in fs::read_dir(&root).map_err(|e| e.to_string())? {
                        let item = item.map_err(|e| e.to_string())?;
                        if item.file_name() == "state.json" {
                            continue;
                        }
                        if item.file_type().map_err(|e| e.to_string())?.is_dir() {
                            fs::remove_dir_all(item.path()).map_err(|e| e.to_string())?;
                        } else {
                            fs::remove_file(item.path()).map_err(|e| e.to_string())?;
                        }
                    }
                    solstone_core_journal_io::sync_dir(
                        journal,
                        &format!(
                            "{COLLECTIONS_DIR_REL}/{}",
                            collection_storage_key(&collection)
                        ),
                    )
                    .map_err(|e| e.to_string())?;
                }
                fs::remove_dir_all(&root).map_err(|e| format!("remove unpaired folder: {e}"))?;
                if !strict {
                    turn_off()?;
                }
                touched += 1;
            }
            PhotoCollectionRef::Library { .. } => {
                let mut devs = load_collection_devices(journal, &collection)?;
                if devs.devices.remove(cid).is_some() {
                    save_collection_devices(journal, &collection, &devs)?;
                    touched += 1;
                }
                if strict {
                    let dir = format!(
                        "{COLLECTIONS_DIR_REL}/{}",
                        collection_storage_key(&collection)
                    );
                    crate::sync_cleanup_dir(journal, &format!("{dir}/wanted"))?;
                    crate::sync_cleanup_dir(journal, &dir)?;
                }
            }
            PhotoCollectionRef::Folder { .. } => {}
        }
    }
    Ok(touched)
}

// A library can have another scanner. Remove only the retired device's
// unfinished work and leave accepted receipts and delivered revisions intact.
fn retire_library_writer(
    journal: &Path,
    state: &mut CollectionState,
    cid: &str,
) -> Result<(), String> {
    let mut changed = false;
    if state
        .scan_owner
        .as_ref()
        .is_some_and(|owner| owner.cid == cid)
    {
        state.scan_owner = None;
        state.scan_active = false;
        state.scan_paused = false;
        // The unfinished full scan may already have replaced earlier batches.
        state.scan_complete = false;
        changed = true;
    }
    if state.last_valid_scan_cid.as_deref() == Some(cid) {
        state.last_valid_scan_cid = None;
        state.last_valid_scan_mode = None;
        changed = true;
    }
    if changed {
        save_collection_state(journal, &state.collection, state)?;
    }
    let mut wanted = load_collection_wanted(journal, &state.collection)?;
    let before = wanted.items.len();
    wanted.items.retain(|_, entry| {
        !matches!(
            entry,
            CollectionWantedEntry::Leased { cid: owner, .. } |
            CollectionWantedEntry::NonCopy { cid: owner, .. } if owner == cid
        )
    });
    if wanted.items.len() != before {
        save_collection_wanted(journal, &state.collection, &wanted)?;
    }
    Ok(())
}
