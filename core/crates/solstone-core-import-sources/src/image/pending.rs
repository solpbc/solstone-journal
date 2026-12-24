// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared on-disk contract for staged photos. Import checks the same
//! evidence that the photo reader will need after staging is released.
use serde::{Deserialize, Serialize};
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_format::photo_collection::{
    DeliveryMode, DigestEvidence, PhotoCollectionRef, RenditionIdentity,
};
use solstone_core_segment::photo_observation::{
    PhotoTimeProvenance, is_library_photo_original_filename, is_safe_photo_selector,
};
use solstone_core_segment::photo_receipt::ReceiptAliasKey;
use std::path::{Path, PathBuf};

/// Deterministic decision assigned to each scanned asset.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionKind {
    /// Selected to be asked for and kept (unless the describe call classifies it as noise).
    Keep,
    /// Unmarked photo others took within ±2 h of an own moment: staged for local
    /// side-effect-free face matching against meeting faceprints before keeping.
    StageOthersFaceCheck,
    /// Left out by deterministic rules (never asked for).
    LeftOut,
}

/// Narrow single-asset metadata needed by `ingest_photo_copy_with`, fetched in
/// O(1) from `selection_cache.sqlite` (rebuilding once from plain JSON if the
/// cache is absent or older than `decisions.json`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CopyAssetLookup {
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

/// Optional metadata override supplied alongside a copy upload (used when an
/// asset arrived between scans or in test fixtures).
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct CopyMetadataOverride {
    #[serde(default)]
    pub captured_at: Option<String>,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub horizontal_accuracy_m: Option<f64>,
    #[serde(default)]
    pub original_filename: Option<String>,
    #[serde(default)]
    pub camera: Option<String>,
}
/// Source metadata persisted on `library_photo_input.json` for collection-scoped
/// deliveries (watched folders and scoped libraries).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct CollectionInputSource {
    pub collection: PhotoCollectionRef,
    pub collection_hash: String,
    pub primary_alias: ReceiptAliasKey,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional_aliases: Vec<ReceiptAliasKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wanted_revision: Option<String>,
    pub delivery_mode: DeliveryMode,
    pub rendition: RenditionIdentity,
    pub digests: DigestEvidence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_folder_event_hash: Option<String>,
    #[serde(default)]
    pub is_default_apple_library: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_provenance: Option<PhotoTimeProvenance>,
}

#[derive(Serialize, Deserialize)]
pub struct Input<R> {
    pub asset_id: String,
    pub cloud_id: Option<String>,
    pub cid: String,
    pub device: Option<String>,
    pub sha256: String,
    pub bytes: u64,
    pub receipt: R,
    pub metadata: CopyAssetLookup,
    pub overrides: Option<CopyMetadataOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_original_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submitter_local_id: Option<String>,
    /// True when an unscanned non-owner peer supplied this copy via a shared `cloud_id`
    /// rather than its own scanned local inventory identifier. Never mints a
    /// `LibraryInventoryAsset` alias on the peer's local namespace or grants the peer
    /// bare local-ID ownership across subsequent replays or scans.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cloud_peer_supply: bool,
    /// The retained original failed verification. Keep the fixed pending
    /// result tag intact while the folder supplies a replacement.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_original: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retained_source_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retained_source_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retained_source_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_source: Option<CollectionInputSource>,
}

impl<R> Input<R> {
    pub fn expected_kept_sha256(&self) -> &str {
        self.retained_source_sha256
            .as_deref()
            .unwrap_or(self.sha256.as_str())
    }

    pub fn expected_kept_bytes(&self) -> u64 {
        self.retained_source_bytes.unwrap_or(self.bytes)
    }

    pub fn pixel_source_path(&self, dir: &Path) -> PathBuf {
        self.retained_source_file
            .as_deref()
            .filter(|f| is_safe_photo_selector(f) && is_library_photo_original_filename(f))
            .map(|f| dir.join(f))
            .unwrap_or_else(|| dir.join(LIBRARY_PHOTO_RAW))
    }

    pub fn is_default_apple_library(&self) -> bool {
        self.collection_source
            .as_ref()
            .is_none_or(|c| c.is_default_apple_library)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Disposition {
    Pending,
    CopyUnavailable,
    Kept {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry_after: Option<i64>,
        #[serde(default)]
        retry_faces: bool,
    },
    LeftOut {
        reason: String,
    },
}
