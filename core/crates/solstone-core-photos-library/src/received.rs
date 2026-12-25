// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable, privacy-minimal record of photo assets the journal has received
//! (or had trashed by the owner), backed by
//! [`solstone_core_segment::photo_receipt::JournalPhotoReceiptStore`] under
//! `config/photos/received/`.
//!
//! Mirrors `config/screenshots/received/`:
//! - Lives outside `config/photos-library/` so `turn off photos` deletes the
//!   entire holding area (scanned times, places, left-out counts) while keeping
//!   this opaque-hash ledger intact.
//! - Holds no delete list, no photo bytes, no filenames, and no locations.
//! - Survives segment trash, trash erase, backups/restores, and turn-off +
//!   turn-back-on so a photo the owner trashed is never asked for again, and
//!   two devices on one library produce strictly one copy per asset.
//! - Fails closed if an existing record cannot be read or parsed rather than
//!   treating it as absent.

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_segment::photo_observation::read_photo_observation;
use solstone_core_segment::photo_receipt::{
    JournalPhotoReceiptStore, PHOTO_RECEIPT_SCHEMA_V1, PhotoReceiptError, PhotoReceiptLookup,
    PhotoReceiptMatch, PhotoReceiptRecord, PhotoReceiptStore, PhotoSegmentCoordinate,
    PhotoSuppressionTarget, ReceiptAliasKey,
};

/// Construct the shared durable [`PhotoReceiptStore`] rooted at `journal`.
#[must_use]
pub fn default_photo_receipt_store(journal: &Path) -> Arc<dyn PhotoReceiptStore + Send + Sync> {
    Arc::new(JournalPhotoReceiptStore::new(journal))
}

/// Construct a strictly lock-free read-only [`PhotoReceiptStore`] rooted at
/// `journal` for dashboard status reads.
#[must_use]
pub fn read_only_photo_receipt_store(journal: &Path) -> Arc<dyn PhotoReceiptStore + Send + Sync> {
    Arc::new(JournalPhotoReceiptStore::new_read_only(journal))
}

/// Where the photos source first kept a library asset.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PhotoReceipt {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub received_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_bytes: Option<u64>,
    #[serde(default)]
    pub owner_suppressed: bool,
}

const fn default_schema() -> u32 {
    PHOTO_RECEIPT_SCHEMA_V1
}

impl From<PhotoReceiptRecord> for PhotoReceipt {
    fn from(rec: PhotoReceiptRecord) -> Self {
        Self {
            schema: rec.schema,
            day: rec.day,
            stream: rec.stream,
            segment: rec.segment,
            received_at: rec.received_at,
            receipt_id: rec.receipt_id,
            source_sha256: rec.source_sha256,
            source_bytes: rec.source_bytes,
            owner_suppressed: rec.owner_suppressed,
        }
    }
}

impl From<&PhotoReceiptRecord> for PhotoReceipt {
    fn from(rec: &PhotoReceiptRecord) -> Self {
        Self {
            schema: rec.schema,
            day: rec.day.clone(),
            stream: rec.stream.clone(),
            segment: rec.segment.clone(),
            received_at: rec.received_at.clone(),
            receipt_id: rec.receipt_id.clone(),
            source_sha256: rec.source_sha256.clone(),
            source_bytes: rec.source_bytes,
            owner_suppressed: rec.owner_suppressed,
        }
    }
}

impl PhotoReceipt {
    /// Whether two receipts refer to the same asset reservation, ignoring
    /// storage schema upgrades (`schema: 1` vs `schema: 2`).
    #[must_use]
    pub fn same_receipt(&self, other: &Self) -> bool {
        self.day == other.day
            && self.stream == other.stream
            && self.segment == other.segment
            && self.received_at == other.received_at
            && self.receipt_id == other.receipt_id
            && self.source_sha256 == other.source_sha256
            && self.source_bytes == other.source_bytes
            && self.owner_suppressed == other.owner_suppressed
    }

    /// Convert this library receipt into a [`PhotoReceiptRecord`].
    #[must_use]
    pub fn to_record(&self) -> PhotoReceiptRecord {
        PhotoReceiptRecord {
            schema: self.schema,
            day: self.day.clone(),
            stream: self.stream.clone(),
            segment: self.segment.clone(),
            received_at: self.received_at.clone(),
            receipt_id: self.receipt_id.clone(),
            source_sha256: self.source_sha256.clone(),
            source_bytes: self.source_bytes,
            owner_suppressed: self.owner_suppressed,
            collection_hash: None,
            rendition: None,
            digests: None,
            source_refs: Vec::new(),
        }
    }
}

fn map_store_error(err: PhotoReceiptError) -> io::Error {
    match err {
        PhotoReceiptError::LedgerUnavailable(msg) => {
            io::Error::new(io::ErrorKind::InvalidData, msg)
        }
        PhotoReceiptError::InvalidInput(msg) | PhotoReceiptError::UntrustedDigest(msg) => {
            io::Error::new(io::ErrorKind::InvalidInput, msg)
        }
        PhotoReceiptError::WriteFailed(msg) => io::Error::other(msg),
    }
}

/// Deterministic opaque hex key for a local or cloud photo asset identifier.
#[must_use]
pub fn id_hash(namespace: &str, id: &str) -> String {
    let mut h = Sha256::new();
    h.update(namespace.as_bytes());
    h.update(b":");
    h.update(id.as_bytes());
    format!("{:x}", h.finalize())
}

/// Fail-closed raw lookup by `asset_id` and optional `cloud_id` without
/// filtering through `ledger_suppresses`. Returns `(asset_receipt, cloud_receipt)`
/// so callers can distinguish damaged post-rollout copies and two-device
/// `cloud_id` supersession from legacy `receipt_id: None` copies.
pub(crate) fn lookup_raw_receipts(
    journal: &Path,
    asset_id: &str,
    cloud_id: Option<&str>,
) -> io::Result<(Option<PhotoReceipt>, Option<PhotoReceipt>)> {
    let store = JournalPhotoReceiptStore::new(journal);
    let asset_rec = store
        .lookup_raw_alias(&ReceiptAliasKey::LegacyLibraryAsset {
            local_id: asset_id.to_owned(),
        })
        .map_err(map_store_error)?
        .map(PhotoReceipt::from);
    let cloud_rec = match cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
        Some(cid) => store
            .lookup_raw_alias(&ReceiptAliasKey::AppleCloud {
                cloud_id: cid.to_owned(),
            })
            .map_err(map_store_error)?
            .map(PhotoReceipt::from),
        None => None,
    };
    Ok((asset_rec, cloud_rec))
}

/// Fail-closed lookup strictly by device-scoped `(submitter_cid, local_id)` on
/// the default Apple library collection. Never matches a different device's bare
/// `LegacyLibraryAsset` shard.
pub(crate) fn lookup_scoped_local(
    journal: &Path,
    submitter_cid: &str,
    local_id: &str,
) -> io::Result<Option<PhotoReceipt>> {
    let store = JournalPhotoReceiptStore::new(journal);
    let lookup = PhotoReceiptLookup {
        aliases: vec![ReceiptAliasKey::LibraryInventoryAsset {
            collection_id:
                solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                    .to_owned(),
            submitter_cid: submitter_cid.to_owned(),
            local_id: local_id.to_owned(),
        }],
        original_digest: None,
        preview_sha256: None,
    };
    match store
        .lookup_photo_receipt(&lookup, &|rec| {
            crate::raw::ledger_suppresses_record(journal, rec)
        })
        .map_err(map_store_error)?
    {
        PhotoReceiptMatch::Live { record, .. }
        | PhotoReceiptMatch::OwnerSuppressed { record, .. } => Ok(Some(PhotoReceipt::from(record))),
        PhotoReceiptMatch::None
        | PhotoReceiptMatch::UnresolvedPreviewOnly { .. }
        | PhotoReceiptMatch::AdvisoryOriginalOverlap { .. } => Ok(None),
    }
}

/// Fail-closed lookup strictly by exact opaque `AppleCloud` identifier.
pub(crate) fn lookup_cloud_only(
    journal: &Path,
    cloud_id: &str,
) -> io::Result<Option<PhotoReceipt>> {
    let cl = cloud_id.trim();
    if cl.is_empty() {
        return Ok(None);
    }
    let store = JournalPhotoReceiptStore::new(journal);
    let lookup = PhotoReceiptLookup {
        aliases: vec![ReceiptAliasKey::AppleCloud {
            cloud_id: cl.to_owned(),
        }],
        original_digest: None,
        preview_sha256: None,
    };
    match store
        .lookup_photo_receipt(&lookup, &|rec| {
            crate::raw::ledger_suppresses_record(journal, rec)
        })
        .map_err(map_store_error)?
    {
        PhotoReceiptMatch::Live { record, .. }
        | PhotoReceiptMatch::OwnerSuppressed { record, .. } => Ok(Some(PhotoReceipt::from(record))),
        PhotoReceiptMatch::None
        | PhotoReceiptMatch::UnresolvedPreviewOnly { .. }
        | PhotoReceiptMatch::AdvisoryOriginalOverlap { .. } => Ok(None),
    }
}

/// Whether a bare `LegacyLibraryAsset { local_id }` record may be treated as
/// belonging to `device_cid` under the unified multi-device identity rule:
/// - Exact `LibraryInventoryAsset(default_apple, device_cid, local_id)` match -> `true`.
/// - Segment files on disk (`library_photo_input.json`, `library_photo_result.json`,
///   `events.jsonl`) proving `owner_cid` -> `owner_cid == device_cid`.
/// - C+ receipt carrying any `lib_asset` source ref (`schema > 1` or `collection_hash.is_some()`
///   or segment shards carrying `lib_asset`) without matching `device_cid` -> `false`
///   (proven to belong to a different device, even after segment erase).
/// - Pure pre-C v1 shard with zero on-disk device provenance -> `false` if a previous
///   scanner has unpaired (`had_unpaired_scanner`) so a replacement scanner can never
///   claim an unproven historical bare ID; `true` otherwise for un-unpaired legacy journals.
pub(crate) fn legacy_bare_record_belongs_to_device(
    journal: &Path,
    segment_carries_namespace: &mut dyn FnMut(&PhotoSegmentCoordinate, &str) -> io::Result<bool>,
    existing: &PhotoReceiptRecord,
    device_cid: &str,
    local_id: &str,
    has_scoped_for_device: bool,
    had_unpaired_scanner: bool,
) -> io::Result<bool> {
    if device_cid == "__legacy__" {
        return Ok(true);
    }
    if has_scoped_for_device {
        return Ok(true);
    }
    if let Some(owner) =
        crate::raw::receipt_owner_cid(journal, &PhotoReceipt::from(existing.clone()))
    {
        return Ok(owner == device_cid);
    }
    if existing.schema > PHOTO_RECEIPT_SCHEMA_V1 || existing.collection_hash.is_some() {
        return Ok(false);
    }
    let lib_ns = ReceiptAliasKey::LibraryInventoryAsset {
        collection_id: solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
            .to_owned(),
        submitter_cid: device_cid.to_owned(),
        local_id: local_id.to_owned(),
    }
    .namespace();
    let has_other_scoped = existing
        .source_refs
        .iter()
        .any(|r| r.alias_namespace == lib_ns)
        || segment_carries_namespace(&existing.coordinate(), lib_ns)?;
    if has_other_scoped {
        return Ok(false);
    }
    Ok(!had_unpaired_scanner)
}

/// Whether any receipt for `coord` carries a source ref in `namespace`, read
/// from the store for a single lookup.
fn store_segment_carries_namespace(
    store: &JournalPhotoReceiptStore,
    coord: &PhotoSegmentCoordinate,
    namespace: &str,
) -> io::Result<bool> {
    Ok(store
        .lookup_segment_receipts(coord)
        .map_err(map_store_error)?
        .iter()
        .any(|rec| {
            rec.source_refs
                .iter()
                .any(|r| r.alias_namespace == namespace)
        }))
}

/// Fail-closed device-scoped lookup matching the unified identity rule used across
/// leasing, dashboard counts, ingress, replay, and Sense:
/// 1. Exact opaque `AppleCloud { cloud_id }` (proven shared cloud identity).
/// 2. Exact `LibraryInventoryAsset(default_apple, device_cid, local_id)` (canonical & raw local).
/// 3. For `dev:<sha256(cid)>:...` canonical IDs, exact `LegacyLibraryAsset { canonical }`.
/// 4. For bare `LegacyLibraryAsset { local_id }`, ONLY when [`legacy_bare_record_belongs_to_device`]
///    confirms it does not belong to a different device.
pub(crate) fn lookup_received_for_device(
    journal: &Path,
    device_cid: &str,
    canonical_id: &str,
    local_id: Option<&str>,
    cloud_id: Option<&str>,
    had_unpaired_scanner: bool,
) -> io::Result<Option<PhotoReceipt>> {
    if let Some(cl) = cloud_id.map(str::trim).filter(|s| !s.is_empty())
        && let Some(rec) = lookup_cloud_only(journal, cl)?
    {
        return Ok(Some(rec));
    }
    if let Some(rec) = lookup_scoped_local(journal, device_cid, canonical_id)? {
        return Ok(Some(rec));
    }
    if let Some(loc) = local_id.filter(|s| !s.is_empty() && *s != canonical_id)
        && let Some(rec) = lookup_scoped_local(journal, device_cid, loc)?
    {
        return Ok(Some(rec));
    }
    let store = JournalPhotoReceiptStore::new(journal);
    let legacy_key = ReceiptAliasKey::LegacyLibraryAsset {
        local_id: canonical_id.to_owned(),
    };
    if let Some(rec) = store
        .lookup_raw_alias(&legacy_key)
        .map_err(map_store_error)?
        && crate::raw::ledger_suppresses_record(journal, &rec)
        && (canonical_id.starts_with("dev:")
            || legacy_bare_record_belongs_to_device(
                journal,
                &mut |coord, namespace| store_segment_carries_namespace(&store, coord, namespace),
                &rec,
                device_cid,
                canonical_id,
                false,
                had_unpaired_scanner,
            )?)
    {
        return Ok(Some(PhotoReceipt::from(rec)));
    }
    Ok(None)
}

/// Fail-closed lookup by `asset_id` and optional `cloud_id`.
///
/// Returns `Ok(Some(receipt))` if either identifier was previously received
/// (whether currently live in `chronicle/` or trashed/erased by the owner).
pub fn lookup_received(
    journal: &Path,
    asset_id: &str,
    cloud_id: Option<&str>,
) -> io::Result<Option<PhotoReceipt>> {
    let store = JournalPhotoReceiptStore::new(journal);
    let mut aliases = vec![ReceiptAliasKey::LegacyLibraryAsset {
        local_id: asset_id.to_owned(),
    }];
    if let Some(cid) = cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
        aliases.push(ReceiptAliasKey::AppleCloud {
            cloud_id: cid.to_owned(),
        });
    }
    let lookup = PhotoReceiptLookup {
        aliases,
        original_digest: None,
        preview_sha256: None,
    };
    match store
        .lookup_photo_receipt(&lookup, &|rec| {
            crate::raw::ledger_suppresses_record(journal, rec)
        })
        .map_err(map_store_error)?
    {
        PhotoReceiptMatch::Live { record, .. }
        | PhotoReceiptMatch::OwnerSuppressed { record, .. } => Ok(Some(PhotoReceipt::from(record))),
        PhotoReceiptMatch::None
        | PhotoReceiptMatch::UnresolvedPreviewOnly { .. }
        | PhotoReceiptMatch::AdvisoryOriginalOverlap { .. } => Ok(None),
    }
}

/// Record that `asset_id` (and optional `cloud_id`) has been received into the
/// journal at `(day, stream, segment)`.
pub fn record_received(
    journal: &Path,
    asset_id: &str,
    cloud_id: Option<&str>,
    receipt: &PhotoReceipt,
) -> io::Result<()> {
    let store = JournalPhotoReceiptStore::new(journal);
    store
        .upsert_legacy_library_receipt(asset_id, cloud_id, &receipt.to_record())
        .map_err(map_store_error)
}

/// Record suppression for a `photos` segment via the shared durable receipt store
/// (with legacy fallback for pre-upgrade segments without indexed receipts).
pub fn record_suppression_for_segment(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> io::Result<()> {
    let store = JournalPhotoReceiptStore::new(journal);
    let coord = PhotoSegmentCoordinate {
        day: day.to_owned(),
        stream: stream.to_owned(),
        segment: segment.to_owned(),
    };
    let updated = store
        .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord.clone()))
        .map_err(map_store_error)?;
    if updated > 0 {
        return Ok(());
    }

    let seg_dir = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join(segment);
    let mut asset_id: Option<String> = None;
    let mut cloud_id: Option<String> = None;
    let mut is_non_default_collection = false;

    if let Some(obs) = read_photo_observation(&seg_dir)
        && let Some(aid) = obs.source.asset_id.filter(|s| !s.trim().is_empty())
    {
        asset_id = Some(aid);
    }
    if let Ok(bytes) = std::fs::read(seg_dir.join("image_meta.json"))
        && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes)
    {
        if val
            .get("collection_hash")
            .and_then(serde_json::Value::as_str)
            .is_some()
        {
            is_non_default_collection = true;
        }
        if asset_id.is_none() && !is_non_default_collection {
            asset_id = val
                .get("asset_id")
                .or_else(|| val.get("source_asset_id"))
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
        }
        cloud_id = val
            .get("cloud_id")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
    }

    let mut aliases = Vec::new();
    if !is_non_default_collection && let Some(aid) = asset_id {
        aliases.push(ReceiptAliasKey::LegacyLibraryAsset { local_id: aid });
    }
    if let Some(cid) = cloud_id {
        aliases.push(ReceiptAliasKey::AppleCloud { cloud_id: cid });
    }
    if !aliases.is_empty() {
        let now = solstone_core_time::utc_rfc3339(jiff::Timestamp::now());
        store
            .suppress_legacy_segment_identities(&coord, &aliases, None, &now)
            .map_err(map_store_error)?;
    }
    Ok(())
}

/// Whether the segment named in `receipt` is still live (not trashed/erased).
#[must_use]
pub fn is_segment_live(journal: &Path, receipt: &PhotoReceipt) -> bool {
    let dir = journal
        .join("chronicle")
        .join(&receipt.day)
        .join(&receipt.stream)
        .join(&receipt.segment);
    dir.is_dir()
        && !dir.join("tombstone.json").is_file()
        && !solstone_core_segment::photo_observation::library_photo_is_private(&dir)
}

/// Point-in-time directory index of `config/photos/received/` for bulk lookups
/// (`dashboard_state`, `lease_wanted`).
///
/// Enumerates the two-hex-prefix shards once via [`JournalPhotoReceiptStore`]
/// so checking tens of thousands of scanned assets against `0..N` received
/// receipts avoids tens of thousands of `ENOENT` syscalls while preserving the
/// fail-closed semantics of [`lookup_received`].
pub struct ReceivedLedgerSnapshot {
    journal: PathBuf,
    present_hashes: HashSet<String>,
    parsed: HashMap<String, PhotoReceiptRecord>,
    live_cache: HashMap<(String, String, String), bool>,
    suppress_cache: HashMap<(PhotoSegmentCoordinate, Option<String>), bool>,
    segment_namespaces: Option<Result<HashMap<PhotoSegmentCoordinate, HashSet<String>>, String>>,
}

impl ReceivedLedgerSnapshot {
    /// Load the set of existing receipt hashes under `config/photos/received/`.
    pub fn load(journal: &Path) -> io::Result<Self> {
        let store = JournalPhotoReceiptStore::new(journal);
        let present_hashes = store.read_present_shard_hashes().map_err(map_store_error)?;
        Ok(Self::from_hashes(journal, present_hashes))
    }

    pub(crate) fn from_hashes(journal: &Path, present_hashes: HashSet<String>) -> Self {
        Self {
            journal: journal.to_path_buf(),
            present_hashes,
            parsed: HashMap::new(),
            live_cache: HashMap::new(),
            suppress_cache: HashMap::new(),
            segment_namespaces: None,
        }
    }

    /// Construct a snapshot pre-seeded from a single-pass receipt scan so
    /// dashboard lookups never re-read or re-parse shards already scanned.
    pub(crate) fn from_preloaded(
        journal: &Path,
        present_hashes: HashSet<String>,
        parsed: HashMap<String, PhotoReceiptRecord>,
        segment_namespaces: Result<HashMap<PhotoSegmentCoordinate, HashSet<String>>, String>,
    ) -> Self {
        Self {
            journal: journal.to_path_buf(),
            present_hashes,
            parsed,
            live_cache: HashMap::new(),
            suppress_cache: HashMap::new(),
            segment_namespaces: Some(segment_namespaces),
        }
    }

    /// Pre-seed `live_cache` for all live `photos` segments discovered during
    /// chronicle counting so dashboard `is_live` checks stay in memory.
    pub(crate) fn seed_live_photos(&mut self, live_coords: &HashSet<(String, String)>) {
        for rec in self.parsed.values() {
            if rec.stream == solstone_core_segment::PHOTOS_SOURCE {
                let is_live = live_coords.contains(&(rec.day.clone(), rec.segment.clone()));
                self.live_cache.insert(
                    (rec.day.clone(), rec.stream.clone(), rec.segment.clone()),
                    is_live,
                );
            }
        }
    }

    fn ledger_suppresses_cached(&mut self, rec: &PhotoReceiptRecord) -> bool {
        if rec.owner_suppressed {
            return true;
        }
        let key = (rec.coordinate(), rec.receipt_id.clone());
        if let Some(&suppressed) = self.suppress_cache.get(&key) {
            return suppressed;
        }
        let suppressed = crate::raw::ledger_suppresses_record(&self.journal, rec);
        self.suppress_cache.insert(key, suppressed);
        suppressed
    }

    #[must_use]
    pub fn empty(journal: &Path) -> Self {
        Self {
            journal: journal.to_path_buf(),
            present_hashes: HashSet::new(),
            parsed: HashMap::new(),
            live_cache: HashMap::new(),
            suppress_cache: HashMap::new(),
            segment_namespaces: None,
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.present_hashes.is_empty()
    }

    /// Whether any receipt for `coord` carries a source ref in `namespace`.
    /// A legacy receipt has no segment index entry, so the store would read the
    /// whole ledger to answer each one; the snapshot reads it once instead.
    fn segment_carries_namespace(
        &mut self,
        coord: &PhotoSegmentCoordinate,
        namespace: &str,
    ) -> io::Result<bool> {
        if self.segment_namespaces.is_none() {
            let mut by_segment: HashMap<PhotoSegmentCoordinate, HashSet<String>> = HashMap::new();
            let mut unreadable = false;
            let read =
                JournalPhotoReceiptStore::new(&self.journal).inspect_present_receipts(|record| {
                    match record {
                        Some(rec) => by_segment
                            .entry(rec.coordinate())
                            .or_default()
                            .extend(rec.source_refs.iter().map(|r| r.alias_namespace.clone())),
                        None => unreadable = true,
                    }
                });
            // A failed read is kept too, so a damaged ledger fails each check
            // without being read again for it.
            self.segment_namespaces = Some(match read {
                Err(err) => Err(map_store_error(err).to_string()),
                Ok(_) if unreadable => {
                    Err("photos received ledger holds an unreadable receipt".to_owned())
                }
                Ok(_) => Ok(by_segment),
            });
        }
        match self.segment_namespaces.as_ref() {
            Some(Ok(by_segment)) => Ok(by_segment
                .get(coord)
                .is_some_and(|namespaces| namespaces.contains(namespace))),
            Some(Err(detail)) => Err(io::Error::new(io::ErrorKind::InvalidData, detail.clone())),
            None => Ok(false),
        }
    }

    fn read_cached_hash(&mut self, hash: &str) -> io::Result<PhotoReceiptRecord> {
        if let Some(rec) = self.parsed.get(hash) {
            return Ok(rec.clone());
        }
        let store = JournalPhotoReceiptStore::new(&self.journal);
        let rec = store
            .read_shard_by_hash(hash)
            .map_err(map_store_error)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "receipt shard missing"))?;
        self.parsed.insert(hash.to_owned(), rec.clone());
        Ok(rec)
    }

    /// Bind an already kept (including owner-suppressed) local identity belonging
    /// to `device_cid` to a cloud ID learned on a later metadata scan.
    ///
    /// Checks the device-scoped `LibraryInventoryAsset` alias first. Only falls back
    /// to the bare `LegacyLibraryAsset` shard when segment files prove `device_cid`
    /// submitted it, OR when it is a pure pre-C v1 shard with zero `lib_asset`
    /// source refs and the caller confirmed `local_id` is uniquely owned (`allow_unproven_legacy_bare`).
    pub(crate) fn learn_cloud_alias_for_device(
        &mut self,
        device_cid: &str,
        local_id: &str,
        cloud: &str,
        allow_unproven_legacy_bare: bool,
    ) -> io::Result<()> {
        if self.is_empty() {
            return Ok(());
        }
        let cloud_hash = id_hash("cloud", cloud);
        if self.present_hashes.contains(&cloud_hash) {
            let prior = self.read_cached_hash(&cloud_hash)?;
            if crate::raw::ledger_suppresses_record(&self.journal, &prior) {
                return Ok(());
            }
        }
        let scoped = ReceiptAliasKey::LibraryInventoryAsset {
            collection_id:
                solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                    .to_owned(),
            submitter_cid: device_cid.to_owned(),
            local_id: local_id.to_owned(),
        };
        let scoped_hash = scoped.alias_key_hash();
        let store = JournalPhotoReceiptStore::new(&self.journal);
        if self.present_hashes.contains(&scoped_hash) {
            let existing = self.read_cached_hash(&scoped_hash)?;
            if crate::raw::ledger_suppresses_record(&self.journal, &existing) {
                let _ = store
                    .attach_photo_alias(
                        &scoped,
                        &ReceiptAliasKey::AppleCloud {
                            cloud_id: cloud.to_owned(),
                        },
                    )
                    .map_err(map_store_error)?;
                if let Some(updated) = store
                    .read_shard_by_hash(&cloud_hash)
                    .map_err(map_store_error)?
                {
                    self.parsed.insert(cloud_hash.clone(), updated);
                    self.present_hashes.insert(cloud_hash);
                }
                return Ok(());
            }
        }

        let asset_hash = id_hash("asset", local_id);
        if !self.present_hashes.contains(&asset_hash) {
            return Ok(());
        }
        let existing = self.read_cached_hash(&asset_hash)?;
        if !crate::raw::ledger_suppresses_record(&self.journal, &existing) {
            return Ok(());
        }
        let can_attach = match crate::raw::receipt_owner_cid(
            &self.journal,
            &PhotoReceipt::from(existing.clone()),
        ) {
            Some(owner) => owner == device_cid,
            None => {
                if !allow_unproven_legacy_bare
                    || existing.schema > PHOTO_RECEIPT_SCHEMA_V1
                    || existing.collection_hash.is_some()
                {
                    false
                } else {
                    let lib_ns = scoped.namespace();
                    let has_scoped_ref = existing
                        .source_refs
                        .iter()
                        .any(|r| r.alias_namespace == lib_ns)
                        || self.segment_carries_namespace(&existing.coordinate(), lib_ns)?;
                    !has_scoped_ref
                }
            }
        };
        if can_attach {
            let _ = store
                .attach_photo_alias(
                    &ReceiptAliasKey::LegacyLibraryAsset {
                        local_id: local_id.to_owned(),
                    },
                    &ReceiptAliasKey::AppleCloud {
                        cloud_id: cloud.to_owned(),
                    },
                )
                .map_err(map_store_error)?;
            if let Some(updated) = store
                .read_shard_by_hash(&cloud_hash)
                .map_err(map_store_error)?
            {
                self.parsed.insert(cloud_hash.clone(), updated);
                self.present_hashes.insert(cloud_hash);
            }
        }
        Ok(())
    }

    /// Bind an already kept (including owner-suppressed) local identity to a
    /// cloud ID first learned on a later metadata scan.
    pub(crate) fn learn_cloud_alias(&mut self, asset: &str, cloud: &str) -> io::Result<()> {
        if self.is_empty() {
            return Ok(());
        }
        let cloud_hash = id_hash("cloud", cloud);
        if self.present_hashes.contains(&cloud_hash) {
            let prior = self.read_cached_hash(&cloud_hash)?;
            if crate::raw::ledger_suppresses_record(&self.journal, &prior) {
                return Ok(());
            }
        }
        let asset_hash = id_hash("asset", asset);
        if self.present_hashes.contains(&asset_hash) {
            let existing = self.read_cached_hash(&asset_hash)?;
            if crate::raw::ledger_suppresses_record(&self.journal, &existing) {
                let store = JournalPhotoReceiptStore::new(&self.journal);
                let _ = store
                    .attach_photo_alias(
                        &ReceiptAliasKey::LegacyLibraryAsset {
                            local_id: asset.to_owned(),
                        },
                        &ReceiptAliasKey::AppleCloud {
                            cloud_id: cloud.to_owned(),
                        },
                    )
                    .map_err(map_store_error)?;
                if let Some(updated) = store
                    .read_shard_by_hash(&cloud_hash)
                    .map_err(map_store_error)?
                {
                    self.parsed.insert(cloud_hash.clone(), updated);
                    self.present_hashes.insert(cloud_hash);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn local_receipt(&mut self, asset_id: &str) -> io::Result<Option<PhotoReceipt>> {
        let hash = id_hash("asset", asset_id);
        if self.present_hashes.contains(&hash) {
            return self
                .read_cached_hash(&hash)
                .map(|r| Some(PhotoReceipt::from(r)));
        }
        Ok(None)
    }

    /// Whether a suppressing bare `LegacyLibraryAsset { local_id }` shard exists on disk
    /// that does NOT belong to `device_cid` (so `rebuild_locked_multi` must disambiguate
    /// `(device_cid, local_id)` to `dev:<sha256(device_cid)>:<local_id>` instead of colliding
    /// on another device's live or erased bare shard).
    pub(crate) fn bare_id_belongs_to_other_device(
        &mut self,
        device_cid: &str,
        local_id: &str,
        cloud_id: Option<&str>,
        had_unpaired_scanner: bool,
    ) -> io::Result<bool> {
        if self.present_hashes.is_empty() || local_id.starts_with("dev:") {
            return Ok(false);
        }
        let legacy_hash = id_hash("asset", local_id);
        if !self.present_hashes.contains(&legacy_hash) {
            return Ok(false);
        }
        let existing = self.read_cached_hash(&legacy_hash)?;
        if !crate::raw::ledger_suppresses_record(&self.journal, &existing) {
            return Ok(false);
        }
        if let Some(cl) = cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
            let cloud_hash = id_hash("cloud", cl);
            if self.present_hashes.contains(&cloud_hash) {
                let cloud_rec = self.read_cached_hash(&cloud_hash)?;
                if cloud_rec.coordinate() == existing.coordinate() {
                    return Ok(false);
                }
            }
        }
        let scoped_hash = ReceiptAliasKey::LibraryInventoryAsset {
            collection_id:
                solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                    .to_owned(),
            submitter_cid: device_cid.to_owned(),
            local_id: local_id.to_owned(),
        }
        .alias_key_hash();
        let has_scoped = if self.present_hashes.contains(&scoped_hash) {
            let scoped_rec = self.read_cached_hash(&scoped_hash)?;
            scoped_rec.coordinate() == existing.coordinate()
        } else {
            false
        };
        let journal = self.journal.clone();
        let belongs = legacy_bare_record_belongs_to_device(
            &journal,
            &mut |coord, namespace| self.segment_carries_namespace(coord, namespace),
            &existing,
            device_cid,
            local_id,
            has_scoped,
            had_unpaired_scanner,
        )?;
        Ok(!belongs)
    }

    /// Fail-closed device-scoped lookup matching [`lookup_received_for_device`].
    pub(crate) fn lookup_for_device(
        &mut self,
        device_cid: &str,
        canonical_id: &str,
        local_id: Option<&str>,
        cloud_id: Option<&str>,
        had_unpaired_scanner: bool,
    ) -> io::Result<Option<PhotoReceipt>> {
        if self.present_hashes.is_empty() {
            return Ok(None);
        }
        let mut live_match: Option<PhotoReceiptRecord> = None;
        let check_hash = |this: &mut Self,
                          hash: &str,
                          live: &mut Option<PhotoReceiptRecord>|
         -> io::Result<Option<PhotoReceipt>> {
            if this.present_hashes.contains(hash) {
                let rec = this.read_cached_hash(hash)?;
                if rec.owner_suppressed {
                    return Ok(Some(PhotoReceipt::from(rec)));
                }
                if live.is_none() && this.ledger_suppresses_cached(&rec) {
                    *live = Some(rec);
                }
            }
            Ok(None)
        };
        if let Some(cl) = cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
            let cloud_hash = id_hash("cloud", cl);
            if let Some(sup) = check_hash(self, &cloud_hash, &mut live_match)? {
                return Ok(Some(sup));
            }
        }
        let scoped_can_hash = ReceiptAliasKey::LibraryInventoryAsset {
            collection_id:
                solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                    .to_owned(),
            submitter_cid: device_cid.to_owned(),
            local_id: canonical_id.to_owned(),
        }
        .alias_key_hash();
        let has_scoped_can = self.present_hashes.contains(&scoped_can_hash);
        if let Some(sup) = check_hash(self, &scoped_can_hash, &mut live_match)? {
            return Ok(Some(sup));
        }
        if let Some(loc) = local_id.filter(|s| !s.is_empty() && *s != canonical_id) {
            let scoped_loc_hash = ReceiptAliasKey::LibraryInventoryAsset {
                collection_id:
                    solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                        .to_owned(),
                submitter_cid: device_cid.to_owned(),
                local_id: loc.to_owned(),
            }
            .alias_key_hash();
            if let Some(sup) = check_hash(self, &scoped_loc_hash, &mut live_match)? {
                return Ok(Some(sup));
            }
        }
        let asset_hash = id_hash("asset", canonical_id);
        if self.present_hashes.contains(&asset_hash) {
            let rec = self.read_cached_hash(&asset_hash)?;
            if self.ledger_suppresses_cached(&rec) {
                // Only an owner suppression can displace an earlier match.
                // Keep checking the sender if the namespace lookup could fail.
                if live_match.is_some()
                    && !rec.owner_suppressed
                    && matches!(self.segment_namespaces, Some(Ok(_)))
                {
                    return Ok(live_match.map(PhotoReceipt::from));
                }
                let belongs = if canonical_id.starts_with("dev:") {
                    true
                } else {
                    let journal = self.journal.clone();
                    legacy_bare_record_belongs_to_device(
                        &journal,
                        &mut |coord, namespace| self.segment_carries_namespace(coord, namespace),
                        &rec,
                        device_cid,
                        canonical_id,
                        has_scoped_can,
                        had_unpaired_scanner,
                    )?
                };
                if belongs {
                    if rec.owner_suppressed {
                        return Ok(Some(PhotoReceipt::from(rec)));
                    }
                    if live_match.is_none() {
                        live_match = Some(rec);
                    }
                }
            }
        }
        Ok(live_match.map(PhotoReceipt::from))
    }

    /// Fail-closed lookup matching [`lookup_received`].
    pub fn lookup(
        &mut self,
        asset_id: &str,
        cloud_id: Option<&str>,
    ) -> io::Result<Option<PhotoReceipt>> {
        if self.present_hashes.is_empty() {
            return Ok(None);
        }
        let asset_hash = id_hash("asset", asset_id);
        let mut live_match: Option<PhotoReceiptRecord> = None;
        if self.present_hashes.contains(&asset_hash) {
            let receipt = self.read_cached_hash(&asset_hash)?;
            if receipt.owner_suppressed {
                return Ok(Some(PhotoReceipt::from(receipt)));
            }
            if self.ledger_suppresses_cached(&receipt) {
                live_match = Some(receipt);
            }
        }
        if let Some(cid) = cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
            let cloud_hash = id_hash("cloud", cid);
            if self.present_hashes.contains(&cloud_hash) {
                let receipt = self.read_cached_hash(&cloud_hash)?;
                if receipt.owner_suppressed {
                    return Ok(Some(PhotoReceipt::from(receipt)));
                }
                if live_match.is_none() && self.ledger_suppresses_cached(&receipt) {
                    live_match = Some(receipt);
                }
            }
        }
        Ok(live_match.map(PhotoReceipt::from))
    }

    /// Cached check of [`is_segment_live`] for a receipt returned by this snapshot.
    pub fn is_live(&mut self, receipt: &PhotoReceipt) -> bool {
        let key = (
            receipt.day.clone(),
            receipt.stream.clone(),
            receipt.segment.clone(),
        );
        if let Some(&live) = self.live_cache.get(&key) {
            return live;
        }
        let live = is_segment_live(&self.journal, receipt);
        self.live_cache.insert(key, live);
        live
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_record(day: &str, segment: &str) -> PhotoReceiptRecord {
        PhotoReceipt {
            schema: PHOTO_RECEIPT_SCHEMA_V1,
            day: day.to_owned(),
            stream: "photos".to_owned(),
            segment: segment.to_owned(),
            received_at: "2026-01-01T00:00:00Z".to_owned(),
            receipt_id: None,
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: false,
        }
        .to_record()
    }

    #[test]
    fn only_the_senders_suppressed_local_receipt_overrides_a_cloud_match() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cloud = legacy_record("20260101", "120000_1");
        let mut local = legacy_record("20260102", "120000_1");
        let asset = id_hash("asset", "shared-local-id");
        let records = HashMap::from([
            (id_hash("cloud", "cloud-id"), cloud.clone()),
            (asset.clone(), local.clone()),
        ]);
        let mut snapshot = ReceivedLedgerSnapshot::from_preloaded(
            root,
            records.keys().cloned().collect(),
            records,
            Ok(HashMap::new()),
        );
        let lookup = |snapshot: &mut ReceivedLedgerSnapshot, cid| {
            snapshot.lookup_for_device(cid, "shared-local-id", None, Some("cloud-id"), false)
        };
        let first = Some(PhotoReceipt::from(cloud));
        assert_eq!(lookup(&mut snapshot, "phone").unwrap(), first);
        snapshot.segment_namespaces = Some(Err("damaged ledger".into()));
        assert_eq!(
            lookup(&mut snapshot, "phone").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );

        snapshot.segment_namespaces = Some(Ok(HashMap::new()));
        let segment = root
            .join("chronicle")
            .join(&local.day)
            .join(&local.stream)
            .join(&local.segment);
        std::fs::create_dir_all(&segment).unwrap();
        std::fs::write(
            segment.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            r#"{"status":"kept","ingest_cid":"phone"}"#,
        )
        .unwrap();
        local.owner_suppressed = true;
        snapshot.parsed.insert(asset, local.clone());
        assert_eq!(
            lookup(&mut snapshot, "phone").unwrap(),
            Some(PhotoReceipt::from(local))
        );
        assert_eq!(lookup(&mut snapshot, "tablet").unwrap(), first);
    }

    /// The dashboard checks every legacy receipt's segment; reading the whole
    /// ledger for each one made a single status request take minutes.
    #[test]
    fn a_snapshot_answers_every_legacy_segment_check_from_one_read_of_the_ledger() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let store = JournalPhotoReceiptStore::new(journal);
        let records = [
            legacy_record("20260101", "120000_1"),
            legacy_record("20260102", "120000_1"),
        ];
        for (index, record) in records.iter().enumerate() {
            store
                .upsert_legacy_library_receipt(&format!("asset-{index}"), None, record)
                .unwrap();
        }
        // A later scanner's receipt on the first segment names its device.
        let scoped_ref = serde_json::json!({
            "alias_namespace": "lib_asset:device-a",
            "alias_hash": "a".repeat(64),
            "coordinate": records[0].coordinate(),
        });
        for shard in std::fs::read_dir(journal.join("config/photos/received")).unwrap() {
            let shard = shard.unwrap().path();
            if !shard.is_dir() || shard.file_name().is_some_and(|n| n.len() != 2) {
                continue;
            }
            for file in std::fs::read_dir(shard).unwrap() {
                let file = file.unwrap().path();
                let mut value: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
                if value["day"] == "20260101" {
                    value["source_refs"] = serde_json::json!([scoped_ref.clone()]);
                    std::fs::write(&file, serde_json::to_vec(&value).unwrap()).unwrap();
                }
            }
        }
        let mut expected = Vec::new();
        for record in &records {
            let coord = record.coordinate();
            let namespaces: HashSet<String> = store
                .lookup_segment_receipts(&coord)
                .unwrap()
                .iter()
                .flat_map(|rec| rec.source_refs.iter().map(|r| r.alias_namespace.clone()))
                .collect();
            expected.push((coord, namespaces));
        }
        assert_eq!(
            expected
                .iter()
                .map(|(_, namespaces)| namespaces.len())
                .collect::<Vec<_>>(),
            vec![1, 0]
        );

        let mut snapshot = ReceivedLedgerSnapshot::load(journal).unwrap();
        let check = |snapshot: &mut ReceivedLedgerSnapshot| {
            for (coord, namespaces) in &expected {
                for namespace in namespaces {
                    assert!(
                        snapshot
                            .segment_carries_namespace(coord, namespace)
                            .unwrap()
                    );
                }
                assert!(
                    !snapshot
                        .segment_carries_namespace(coord, "another-device")
                        .unwrap()
                );
            }
        };
        check(&mut snapshot);
        // Every later check is answered without reading the ledger again.
        std::fs::remove_dir_all(journal.join("config/photos/received")).unwrap();
        check(&mut snapshot);
    }
}
