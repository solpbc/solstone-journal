// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared internal photo receipt contract for library, folder, and direct image
//! import paths.
//!
//! # Crate placement and ownership
//!
//! This module lives beside [`crate::photo_observation`] in
//! `solstone-core-segment` so `solstone-core-photos-library`,
//! `solstone-core-import-sources`, `solstone-core-ingest`, and
//! `solstone-core-convey-shell` share one internal receipt interface with no
//! dependency cycle (`solstone-core-photos-library` already depends on
//! `solstone-core-import-sources`).
//!
//! - **Durable ledger storage, original-digest indexing, library cutover,
//!   direct image import integration, and trash suppression:** owned by the
//!   receipt ledger implementation (`solstone-core-photos-library::received` /
//!   `raw` and `solstone-core-import-sources::image`).
//! - **Watched-folder photo delivery callers:** owned by
//!   `solstone-core-ingest::folder` and the folder holding coordinator.
//!
//! # Erase-surviving privacy invariant
//!
//! Records stored in `config/photos/received/` survive owner segment trash,
//! trash erase, backup/restore, and source turn-off. [`PhotoReceiptRecord`]
//! therefore stores only opaque SHA-256 alias/collection hashes ([`OpaqueSourceRef`])
//! and segment coordinates — never raw `relative_path`, `original_filename`,
//! photo bytes, or locations.
//!
//! # Fail-closed and atomicity invariants
//!
//! Implementations of [`PhotoReceiptStore`] **must**:
//! - Fail closed with [`PhotoReceiptError::LedgerUnavailable`] when an existing
//!   record cannot be read/parsed or the ledger path is not a directory — never
//!   returning `Ok(PhotoReceiptMatch::None)` on corruption.
//! - Perform check-and-record atomically inside [`PhotoReceiptStore::record_photo_receipt`]
//!   so concurrent submitters cannot admit two copies of one asset.
//! - Apply the caller-supplied `pending_suppresses` predicate consistently in
//!   both [`PhotoReceiptStore::lookup_photo_receipt`] and
//!   [`PhotoReceiptStore::record_photo_receipt`].

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub use solstone_core_format::photo_collection::{
    DigestEvidence, DigestTrust, IdentityResolutionState, OriginalDigest, OriginalDigestTrust,
    PhotoCollectionRef, PhotoSegmentCoordinate, RenditionIdentity, RenditionKind,
};
use solstone_core_format::photo_collection::{TypedDigest, is_sha256_hex};
use solstone_core_journal_io::locking::{FileLock, LockOptions, hold_lock};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace, create_directory_with_mode};

use crate::segment_dir::is_safe_stream_component;

/// Legacy single-library receipt schema version (`config/photos/received/`).
pub const PHOTO_RECEIPT_SCHEMA_V1: u32 = 1;

/// Extended collection-aware receipt schema version (additive over v1).
pub const PHOTO_RECEIPT_SCHEMA_V2: u32 = 2;

/// One `(hash_stem, parsed_record)` item loaded from a photo receipt shard.
pub type LoadedReceiptEntry = (String, Option<PhotoReceiptRecord>);

/// Result payload of scanning all present photo receipt shards plus any partial error.
pub type PresentReceiptsBatch = (Vec<LoadedReceiptEntry>, Option<PhotoReceiptError>);

const fn default_v1_schema() -> u32 {
    PHOTO_RECEIPT_SCHEMA_V1
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn update_framed(hasher: &mut Sha256, part: &str) {
    hasher.update(part.len().to_string().as_bytes());
    hasher.update(b":");
    hasher.update(part.as_bytes());
    hasher.update(b";");
}

/// Deterministic opaque hash of a [`PhotoCollectionRef`] for erase-surviving records.
#[must_use]
pub fn collection_ref_hash(collection: &PhotoCollectionRef) -> String {
    let mut h = Sha256::new();
    match collection {
        PhotoCollectionRef::Library {
            collection_id,
            provider,
        } => {
            h.update(b"collection:library:");
            update_framed(&mut h, collection_id);
            update_framed(&mut h, provider);
        }
        PhotoCollectionRef::Folder {
            device_cid,
            folder_id,
        } => {
            h.update(b"collection:folder:");
            update_framed(&mut h, device_cid);
            update_framed(&mut h, folder_id);
        }
    }
    format!("{:x}", h.finalize())
}

/// Deterministic shard key for a **journal-verified** original SHA-256 digest.
///
/// Sender-reported original digests, edited rendition digests, provider-transformed
/// payload checksums, and preview checksums are intentionally excluded from this
/// namespace.
pub fn verified_original_shard_hash(digest: &OriginalDigest) -> Result<String, PhotoReceiptError> {
    if digest.trust != OriginalDigestTrust::JournalVerifiedOriginal {
        return Err(PhotoReceiptError::UntrustedDigest(
            "only journal_verified_original digests may be indexed as suppression shards"
                .to_owned(),
        ));
    }
    if !is_sha256_hex(&digest.sha256) {
        return Err(PhotoReceiptError::InvalidInput(
            "original sha256 must be 64 lowercase hexadecimal characters".to_owned(),
        ));
    }
    let mut h = Sha256::new();
    h.update(b"orig_sha256:");
    h.update(digest.sha256.as_bytes());
    Ok(format!("{:x}", h.finalize()))
}

/// Source-alias key identifying a photo in its owning scope.
///
/// Multi-component variants use byte-length framing (`<len>:<utf8>;`) so
/// delimiter-bearing values (including storage-provider IDs containing `:`) can
/// never collide across component boundaries.
///
/// Edited rendition digests, provider-transformed payload checksums, preview
/// checksums, and sender-reported original hashes are deliberately NOT variants
/// of this enum.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReceiptAliasKey {
    /// Legacy v1 unscoped library asset key (`sha256("asset:" + local_id)`).
    /// Retained strictly for reading/matching pre-existing single-library v1
    /// ledger entries; new multi-library writes use [`Self::LibraryInventoryAsset`].
    LegacyLibraryAsset { local_id: String },
    /// Inventory-scoped library asset key (`(collection_id, submitter_cid, local_id)`).
    /// Prevents identical `local_id` values in independent libraries or on
    /// separate submitters from colliding.
    LibraryInventoryAsset {
        collection_id: String,
        submitter_cid: String,
        local_id: String,
    },
    /// Inventory-scoped library asset revision key
    /// (`(collection_id, submitter_cid, local_id, revision)`), isolating distinct
    /// edited renditions or revisions of the same library asset from the base
    /// asset and from each other without delimiter concatenation.
    LibraryInventoryAssetRevision {
        collection_id: String,
        submitter_cid: String,
        local_id: String,
        revision: String,
    },
    /// Shared opaque Apple cloud identifier (`sha256("cloud:" + cloud_id)`).
    /// Matches legacy v1 `id_hash("cloud", cloud_id)`.
    AppleCloud { cloud_id: String },
    /// Inventory-scoped watched-folder item key (`(device_cid, folder_id, item_id)`).
    FolderItem {
        device_cid: String,
        folder_id: String,
        item_id: String,
    },
    /// Inventory-scoped watched-folder item revision key
    /// (`(device_cid, folder_id, item_id, revision)`), isolating distinct edits
    /// or revisions of the same folder item from the base `FolderItem` and from
    /// each other without concatenating delimiters into `item_id`.
    FolderItemRevision {
        device_cid: String,
        folder_id: String,
        item_id: String,
        revision: String,
    },
    /// Direct archive/file import member key (`(import_id, member_path)`).
    ImportRecord {
        import_id: String,
        member_path: String,
    },
}

impl ReceiptAliasKey {
    /// Static namespace tag recorded inside [`OpaqueSourceRef`].
    #[must_use]
    pub const fn namespace(&self) -> &'static str {
        match self {
            Self::LegacyLibraryAsset { .. } => "asset",
            Self::LibraryInventoryAsset { .. } => "lib_asset",
            Self::LibraryInventoryAssetRevision { .. } => "lib_asset_rev",
            Self::AppleCloud { .. } => "cloud",
            Self::FolderItem { .. } => "folder_item",
            Self::FolderItemRevision { .. } => "folder_item_rev",
            Self::ImportRecord { .. } => "import",
        }
    }

    /// Compute the deterministic lowercase SHA-256 hex shard key for this alias.
    #[must_use]
    pub fn alias_key_hash(&self) -> String {
        let mut h = Sha256::new();
        match self {
            Self::LegacyLibraryAsset { local_id } => {
                h.update(b"asset:");
                h.update(local_id.as_bytes());
            }
            Self::LibraryInventoryAsset {
                collection_id,
                submitter_cid,
                local_id,
            } => {
                h.update(b"lib_asset:");
                update_framed(&mut h, collection_id);
                update_framed(&mut h, submitter_cid);
                update_framed(&mut h, local_id);
            }
            Self::LibraryInventoryAssetRevision {
                collection_id,
                submitter_cid,
                local_id,
                revision,
            } => {
                h.update(b"lib_asset_rev:");
                update_framed(&mut h, collection_id);
                update_framed(&mut h, submitter_cid);
                update_framed(&mut h, local_id);
                update_framed(&mut h, revision);
            }
            Self::AppleCloud { cloud_id } => {
                h.update(b"cloud:");
                h.update(cloud_id.as_bytes());
            }
            Self::FolderItem {
                device_cid,
                folder_id,
                item_id,
            } => {
                h.update(b"folder_item:");
                update_framed(&mut h, device_cid);
                update_framed(&mut h, folder_id);
                update_framed(&mut h, item_id);
            }
            Self::FolderItemRevision {
                device_cid,
                folder_id,
                item_id,
                revision,
            } => {
                h.update(b"folder_item_rev:");
                update_framed(&mut h, device_cid);
                update_framed(&mut h, folder_id);
                update_framed(&mut h, item_id);
                update_framed(&mut h, revision);
            }
            Self::ImportRecord {
                import_id,
                member_path,
            } => {
                h.update(b"import:");
                update_framed(&mut h, import_id);
                update_framed(&mut h, member_path);
            }
        }
        format!("{:x}", h.finalize())
    }
}

/// Transient folder event linkage supplied by a caller and hashed before
/// entering [`PhotoReceiptRecord`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderEventLink {
    pub device_cid: String,
    pub folder_id: String,
    pub relative_path: String,
    pub event_day: String,
    pub event_segment: String,
}

impl FolderEventLink {
    /// Hash into an opaque linkage digest containing zero raw path bytes.
    #[must_use]
    pub fn opaque_hash(&self) -> String {
        let mut h = Sha256::new();
        h.update(b"folder_event:");
        update_framed(&mut h, &self.device_cid);
        update_framed(&mut h, &self.folder_id);
        update_framed(&mut h, &self.relative_path);
        update_framed(&mut h, &self.event_day);
        update_framed(&mut h, &self.event_segment);
        format!("{:x}", h.finalize())
    }
}

/// Caller-side source reference before projection into an erase-surviving
/// [`OpaqueSourceRef`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotoSourceRef {
    pub alias: ReceiptAliasKey,
    pub collection: Option<PhotoCollectionRef>,
    pub coordinate: PhotoSegmentCoordinate,
    pub facet: Option<String>,
    pub folder_event: Option<FolderEventLink>,
}

impl PhotoSourceRef {
    /// Strip all cleartext paths/identifiers into an erase-safe [`OpaqueSourceRef`].
    #[must_use]
    pub fn to_opaque(&self) -> OpaqueSourceRef {
        OpaqueSourceRef {
            alias_namespace: self.alias.namespace().to_owned(),
            alias_hash: self.alias.alias_key_hash(),
            collection_hash: self.collection.as_ref().map(collection_ref_hash),
            coordinate: self.coordinate.clone(),
            facet: self.facet.clone(),
            linked_folder_event_hash: self.folder_event.as_ref().map(FolderEventLink::opaque_hash),
        }
    }
}

/// Erase-surviving source linkage persisted inside [`PhotoReceiptRecord`].
///
/// Contains only opaque hashes, segment coordinates, and optional facet slugs —
/// never raw `relative_path` or `original_filename`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct OpaqueSourceRef {
    pub alias_namespace: String,
    pub alias_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_hash: Option<String>,
    pub coordinate: PhotoSegmentCoordinate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_folder_event_hash: Option<String>,
}

/// Query key checked against a [`PhotoReceiptRecord`] for matching or suppression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptQueryKey {
    /// Proven source-scoped alias or opaque shared cloud identifier.
    ProvenAlias(ReceiptAliasKey),
    /// Original byte digest with explicit verification trust.
    OriginalDigest(OriginalDigest),
    /// Edited rendition or provider-transformed payload checksum.
    RenditionPayloadDigest {
        sha256: String,
        rendition_kind: RenditionKind,
    },
    /// Reduced preview checksum (e.g. `preview_512`).
    PreviewChecksum { sha256: String },
}

/// Why a lookup matched an existing receipt.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptMatchKind {
    /// Matched via a proven source-scoped alias or shared opaque cloud ID.
    ProvenSourceAlias,
    /// Matched because BOTH stored and queried original digests are
    /// `journal_verified_original`.
    JournalVerifiedOriginal,
    /// Same hex digest appeared, but at least one side is `sender_reported_original`.
    /// Advisory only; may NEVER extend owner trash suppression across sources.
    SenderReportedOriginalAdvisory,
    /// Equal original claims and independently checked live picture content.
    /// Does not establish verified original identity or suppression.
    CorroboratedPreview,
}

/// Result of checking whether a receipt may suppress a queried candidate across sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuppressionDecision {
    /// Suppression is permitted under the stated match proof.
    AllowSuppression(ReceiptMatchKind),
    /// Advisory digest overlap only; must NOT suppress across sources.
    AdvisoryOnly(ReceiptMatchKind),
    /// No cross-source suppression allowed.
    NoCrossSourceSuppression,
}

impl SuppressionDecision {
    /// Whether this decision permits suppressing the candidate.
    #[must_use]
    pub const fn allows_suppression(self) -> bool {
        matches!(self, Self::AllowSuppression(_))
    }
}

/// Durable photo receipt record compatible with legacy v1
/// `config/photos/received/<hh>/<hash>.json` files (including records that omit
/// `"schema"`, which default to `1`) and additive unknown fields.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PhotoReceiptRecord {
    #[serde(default = "default_v1_schema")]
    pub schema: u32,
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub received_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_id: Option<String>,
    /// Legacy v1 checksum of the delivered library preview copy (`preview_512`).
    /// Never treated as a verified original digest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_bytes: Option<u64>,
    #[serde(default)]
    pub owner_suppressed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionIdentity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digests: Option<DigestEvidence>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_refs: Vec<OpaqueSourceRef>,
}

impl PhotoReceiptRecord {
    /// Segment coordinate recorded on this receipt.
    #[must_use]
    pub fn coordinate(&self) -> PhotoSegmentCoordinate {
        PhotoSegmentCoordinate {
            day: self.day.clone(),
            stream: self.stream.clone(),
            segment: self.segment.clone(),
        }
    }

    /// Delivered preview checksum, falling back to legacy v1 `source_sha256`
    /// only when no non-preview rendition contradicts it.
    #[must_use]
    pub fn effective_preview_sha256(&self) -> Option<&str> {
        if let Some(prev) = self.digests.as_ref().and_then(|d| d.preview.as_ref()) {
            return Some(prev.sha256.as_str());
        }
        let is_legacy_or_preview = self.schema <= PHOTO_RECEIPT_SCHEMA_V1
            || self
                .rendition
                .as_ref()
                .is_none_or(|r| r.rendition_kind == RenditionKind::Preview);
        if is_legacy_or_preview {
            self.source_sha256.as_deref()
        } else {
            None
        }
    }

    /// Journal-verified original SHA-256, if and only if present with
    /// [`OriginalDigestTrust::JournalVerifiedOriginal`]. Never returns
    /// `sender_reported_original`, a transformed payload checksum, or legacy
    /// `source_sha256`.
    #[must_use]
    pub fn verified_original_sha256(&self) -> Option<&str> {
        self.digests
            .as_ref()
            .and_then(DigestEvidence::verified_original_sha256)
    }

    /// Evaluate whether this receipt may suppress a candidate matching `query`.
    ///
    /// - Proven source alias matches stored [`Self::source_refs`] → [`SuppressionDecision::AllowSuppression`].
    ///   (A record loaded directly from the shard `alias.alias_key_hash()` by a
    ///   [`PhotoReceiptStore`] is also a proven source-alias match.)
    /// - Original digest requires **both** the stored receipt's original digest
    ///   and the query's original digest to carry [`OriginalDigestTrust::JournalVerifiedOriginal`].
    ///   If either side is [`OriginalDigestTrust::SenderReportedOriginal`], this
    ///   returns [`SuppressionDecision::AdvisoryOnly`] and never suppresses.
    /// - Edited rendition checksums, provider-transformed payload checksums,
    ///   and delivered preview checksums always return
    ///   [`SuppressionDecision::NoCrossSourceSuppression`].
    #[must_use]
    pub fn evaluate_suppression(&self, query: &ReceiptQueryKey) -> SuppressionDecision {
        match query {
            ReceiptQueryKey::ProvenAlias(alias) => {
                let target = alias.alias_key_hash();
                if self.source_refs.iter().any(|r| r.alias_hash == target) {
                    SuppressionDecision::AllowSuppression(ReceiptMatchKind::ProvenSourceAlias)
                } else {
                    SuppressionDecision::NoCrossSourceSuppression
                }
            }
            ReceiptQueryKey::OriginalDigest(q) => {
                if !is_sha256_hex(&q.sha256) {
                    return SuppressionDecision::NoCrossSourceSuppression;
                }
                let Some(stored) = self.digests.as_ref().and_then(|d| d.original.as_ref()) else {
                    return SuppressionDecision::NoCrossSourceSuppression;
                };
                if !is_sha256_hex(&stored.sha256) || stored.sha256 != q.sha256 {
                    return SuppressionDecision::NoCrossSourceSuppression;
                }
                if stored.trust == OriginalDigestTrust::JournalVerifiedOriginal
                    && q.trust == OriginalDigestTrust::JournalVerifiedOriginal
                {
                    SuppressionDecision::AllowSuppression(ReceiptMatchKind::JournalVerifiedOriginal)
                } else {
                    SuppressionDecision::AdvisoryOnly(
                        ReceiptMatchKind::SenderReportedOriginalAdvisory,
                    )
                }
            }
            ReceiptQueryKey::RenditionPayloadDigest { .. }
            | ReceiptQueryKey::PreviewChecksum { .. } => {
                SuppressionDecision::NoCrossSourceSuppression
            }
        }
    }
}

/// Additional live-content evidence for an advisory original overlap.
/// Called under the ledger lock. Never lock a segment or repair files here.
pub type PreviewCheck<'a> = dyn Fn(&PhotoReceiptRecord) -> Result<bool, PhotoReceiptError> + 'a;

/// Inputs for querying the shared photo receipt store.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhotoReceiptLookup {
    pub aliases: Vec<ReceiptAliasKey>,
    pub original_digest: Option<OriginalDigest>,
    pub preview_sha256: Option<String>,
}

/// Result returned by [`PhotoReceiptStore::lookup_photo_receipt`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotoReceiptMatch {
    /// No matching alias or verified original receipt exists.
    None,
    /// An unverified preview-only or advisory-only record exists without exact
    /// original resolution; never blocks independent arrival or suppresses trash.
    UnresolvedPreviewOnly { record: PhotoReceiptRecord },
    /// Advisory sender-reported digest match; must not trigger suppression.
    AdvisoryOriginalOverlap { record: PhotoReceiptRecord },
    /// Existing live segment receipt matched by proven alias or verified original.
    Live {
        match_kind: ReceiptMatchKind,
        record: PhotoReceiptRecord,
    },
    /// Existing receipt was trashed/erased by the owner and suppresses re-delivery.
    OwnerSuppressed {
        match_kind: ReceiptMatchKind,
        record: PhotoReceiptRecord,
    },
}

/// Request to atomically check-and-record a photo receipt across all supplied
/// source aliases and optional verified original digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotoReceiptRequest {
    pub source_ref: PhotoSourceRef,
    pub additional_aliases: Vec<ReceiptAliasKey>,
    pub received_at: String,
    pub receipt_id: Option<String>,
    pub rendition: RenditionIdentity,
    pub digests: DigestEvidence,
}

/// Outcome of [`PhotoReceiptStore::record_photo_receipt`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotoReceiptOutcome {
    /// Newly recorded receipt across all supplied alias shards.
    Recorded(PhotoReceiptRecord),
    /// Existing live receipt found; new alias/source linkage attached cleanly.
    LinkedExisting {
        match_kind: ReceiptMatchKind,
        record: PhotoReceiptRecord,
    },
    /// Existing owner-suppressed receipt found; delivery must remain suppressed.
    SuppressedByOwner {
        match_kind: ReceiptMatchKind,
        record: PhotoReceiptRecord,
    },
    /// Existing settled left-out outcome covers this asset.
    AlreadySettledLeftOut(PhotoReceiptRecord),
}

/// Target for marking an existing receipt owner-suppressed after trash/erase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotoSuppressionTarget {
    Alias(ReceiptAliasKey),
    VerifiedOriginal(OriginalDigest),
    Segment(PhotoSegmentCoordinate),
}

/// Errors emitted by [`PhotoReceiptStore`]. Implementations fail closed on
/// unreadable/corrupt ledger state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotoReceiptError {
    /// Existing receipt file is corrupt/unreadable or ledger directory is invalid.
    LedgerUnavailable(String),
    /// Caller supplied a malformed identifier or digest.
    InvalidInput(String),
    /// Caller attempted to index or suppress using an unverified digest.
    UntrustedDigest(String),
    /// Underlying durable persistence write failed.
    WriteFailed(String),
}

impl fmt::Display for PhotoReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LedgerUnavailable(msg) => write!(f, "photo receipt ledger unavailable: {msg}"),
            Self::InvalidInput(msg) => write!(f, "invalid photo receipt input: {msg}"),
            Self::UntrustedDigest(msg) => write!(f, "untrusted photo digest: {msg}"),
            Self::WriteFailed(msg) => write!(f, "photo receipt write failed: {msg}"),
        }
    }
}

impl std::error::Error for PhotoReceiptError {}

/// Single internal receipt operation shared across library, watched-folder, and
/// direct image import paths.
///
/// The `pending_suppresses` predicate keeps source-specific pending-raw-copy
/// rules above `solstone-core-segment` while guaranteeing consistent behavior
/// across both lookup and atomic check-and-record.
pub trait PhotoReceiptStore {
    /// Fail-closed lookup of an existing receipt by alias or original digest.
    fn lookup_photo_receipt(
        &self,
        lookup: &PhotoReceiptLookup,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<PhotoReceiptMatch, PhotoReceiptError>;

    /// Atomically check for an existing receipt (applying `pending_suppresses`)
    /// and either record the new receipt or link/return the existing outcome.
    fn record_photo_receipt(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<PhotoReceiptOutcome, PhotoReceiptError>;

    /// As for record_photo_receipt, with an optional evidence check before
    /// creating a separate receipt. Stores without this capability keep copies separate.
    fn record_with_preview_check(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
        _check: &PreviewCheck<'_>,
    ) -> Result<PhotoReceiptOutcome, PhotoReceiptError> {
        self.record_photo_receipt(request, pending_suppresses)
    }

    /// Atomically link `request`'s aliases and source refs onto an existing live
    /// or owner-suppressed receipt without creating a fresh receipt when no live
    /// or suppressed match currently exists.
    ///
    /// Returns `Ok(None)` without mutating the ledger if the previously observed
    /// match is no longer live (for example, settled `LeftOut` concurrently), so
    /// the caller can proceed cleanly to fresh segment allocation.
    ///
    /// Default implementation returns `Ok(None)` so custom mock stores remain
    /// source-compatible.
    fn link_existing_live_receipt(
        &self,
        _request: &PhotoReceiptRequest,
        _pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<Option<PhotoReceiptOutcome>, PhotoReceiptError> {
        Ok(None)
    }

    /// Attach a newly learned proven alias (for example a later-discovered cloud
    /// identifier) to an existing receipt.
    fn attach_photo_alias(
        &self,
        existing: &ReceiptAliasKey,
        new_alias: &ReceiptAliasKey,
    ) -> Result<bool, PhotoReceiptError>;

    /// Attach or update a full [`PhotoSourceRef`] (including optional collection,
    /// facet, and opaque folder-event hash) on an existing receipt.
    ///
    /// Default implementation delegates to [`Self::attach_photo_alias`] so mock
    /// or minimal stores remain source-compatible.
    fn attach_source_ref(
        &self,
        existing: &ReceiptAliasKey,
        source_ref: &PhotoSourceRef,
    ) -> Result<bool, PhotoReceiptError> {
        self.attach_photo_alias(existing, &source_ref.alias)
    }

    /// Mark every receipt matching `target` as owner-suppressed so future scans
    /// across any source sharing a proven alias or verified original do not
    /// re-request it.
    fn mark_owner_suppressed(
        &self,
        target: &PhotoSuppressionTarget,
    ) -> Result<usize, PhotoReceiptError>;
}

const RECEIVED_DIR: &str = "config/photos/received";
const RECEIVED_LOCK_NAME: &str = ".lock";
const RECEIVED_INDEX_DIR: &str = "idx";
const INDEX_KIND_SEG: &str = "seg";
const INDEX_KIND_ADV: &str = "adv";
const INDEX_KIND_PREV: &str = "prev";
const PRIVATE_DIR_MODE: u32 = 0o700;
const PRIVATE_FILE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ShardHashIndex {
    #[serde(default = "default_index_schema")]
    schema: u32,
    #[serde(default)]
    shard_hashes: Vec<String>,
}

const fn default_index_schema() -> u32 {
    1
}

fn segment_coord_hash(coord: &PhotoSegmentCoordinate) -> String {
    let mut h = Sha256::new();
    h.update(b"segment_coord:");
    update_framed(&mut h, &coord.day);
    update_framed(&mut h, &coord.stream);
    update_framed(&mut h, &coord.segment);
    format!("{:x}", h.finalize())
}

fn advisory_original_index_hash(sha256: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"advisory_orig_sha256:");
    h.update(sha256.as_bytes());
    format!("{:x}", h.finalize())
}

fn preview_index_hash(sha256: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"preview_sha256:");
    h.update(sha256.as_bytes());
    format!("{:x}", h.finalize())
}

fn validate_non_empty(value: &str, field: &str) -> Result<(), PhotoReceiptError> {
    if value.trim().is_empty() {
        Err(PhotoReceiptError::InvalidInput(format!(
            "{field} must not be empty"
        )))
    } else {
        Ok(())
    }
}

fn validate_alias_key(alias: &ReceiptAliasKey) -> Result<(), PhotoReceiptError> {
    match alias {
        ReceiptAliasKey::LegacyLibraryAsset { local_id } => {
            validate_non_empty(local_id, "local_id")
        }
        ReceiptAliasKey::LibraryInventoryAsset {
            collection_id,
            submitter_cid,
            local_id,
        } => {
            validate_non_empty(collection_id, "collection_id")?;
            validate_non_empty(submitter_cid, "submitter_cid")?;
            validate_non_empty(local_id, "local_id")
        }
        ReceiptAliasKey::LibraryInventoryAssetRevision {
            collection_id,
            submitter_cid,
            local_id,
            revision,
        } => {
            validate_non_empty(collection_id, "collection_id")?;
            validate_non_empty(submitter_cid, "submitter_cid")?;
            validate_non_empty(local_id, "local_id")?;
            validate_non_empty(revision, "revision")
        }
        ReceiptAliasKey::AppleCloud { cloud_id } => validate_non_empty(cloud_id, "cloud_id"),
        ReceiptAliasKey::FolderItem {
            device_cid,
            folder_id,
            item_id,
        } => {
            validate_non_empty(device_cid, "device_cid")?;
            validate_non_empty(folder_id, "folder_id")?;
            validate_non_empty(item_id, "item_id")
        }
        ReceiptAliasKey::FolderItemRevision {
            device_cid,
            folder_id,
            item_id,
            revision,
        } => {
            validate_non_empty(device_cid, "device_cid")?;
            validate_non_empty(folder_id, "folder_id")?;
            validate_non_empty(item_id, "item_id")?;
            validate_non_empty(revision, "revision")
        }
        ReceiptAliasKey::ImportRecord {
            import_id,
            member_path,
        } => {
            validate_non_empty(import_id, "import_id")?;
            validate_non_empty(member_path, "member_path")
        }
    }
}

fn validate_coordinate(coord: &PhotoSegmentCoordinate) -> Result<(), PhotoReceiptError> {
    if coord.day.len() != 8 || !coord.day.bytes().all(|b| b.is_ascii_digit()) {
        return Err(PhotoReceiptError::InvalidInput(
            "coordinate day must be YYYYMMDD".to_owned(),
        ));
    }
    if !is_safe_stream_component(&coord.stream) {
        return Err(PhotoReceiptError::InvalidInput(format!(
            "invalid coordinate stream: {}",
            coord.stream
        )));
    }
    if coord.segment.is_empty()
        || coord.segment.starts_with('.')
        || coord.segment == "."
        || coord.segment == ".."
        || coord.segment.contains(['/', '\\'])
    {
        return Err(PhotoReceiptError::InvalidInput(format!(
            "invalid coordinate segment: {}",
            coord.segment
        )));
    }
    Ok(())
}

fn validate_facet(facet: Option<&str>) -> Result<(), PhotoReceiptError> {
    if let Some(f) = facet
        && (f.trim().is_empty() || f.contains(['/', '\\', '\0']))
    {
        return Err(PhotoReceiptError::InvalidInput(format!(
            "invalid facet slug: {f}"
        )));
    }
    Ok(())
}

fn validate_rendition_and_digests(
    rendition: &RenditionIdentity,
    digests: &DigestEvidence,
) -> Result<(), PhotoReceiptError> {
    rendition
        .validate()
        .map_err(|e| PhotoReceiptError::InvalidInput(e.to_string()))?;
    digests
        .validate()
        .map_err(|e| PhotoReceiptError::InvalidInput(e.to_string()))?;
    let has_verified_original = digests
        .original
        .as_ref()
        .is_some_and(|o| o.trust == OriginalDigestTrust::JournalVerifiedOriginal);
    if has_verified_original
        && matches!(
            rendition.rendition_kind,
            RenditionKind::Edited | RenditionKind::ProviderTransformed
        )
    {
        return Err(PhotoReceiptError::InvalidInput(
            "edited or provider_transformed rendition cannot carry journal_verified_original"
                .to_owned(),
        ));
    }
    Ok(())
}

fn may_index_verified_original(rendition: &RenditionIdentity, digests: &DigestEvidence) -> bool {
    !matches!(
        rendition.rendition_kind,
        RenditionKind::Edited | RenditionKind::ProviderTransformed
    ) && digests
        .original
        .as_ref()
        .is_some_and(|o| o.trust == OriginalDigestTrust::JournalVerifiedOriginal)
}

fn merge_opaque_source_ref(refs: &mut Vec<OpaqueSourceRef>, incoming: OpaqueSourceRef) {
    if refs.iter().any(|existing| existing == &incoming) {
        return;
    }
    if let Some(existing) = refs.iter_mut().find(|r| {
        r.alias_hash == incoming.alias_hash
            && r.alias_namespace == incoming.alias_namespace
            && r.coordinate == incoming.coordinate
    }) {
        if incoming.collection_hash.is_some() {
            existing.collection_hash = incoming.collection_hash;
        }
        if incoming.facet.is_some() {
            existing.facet = incoming.facet;
        }
        if incoming.linked_folder_event_hash.is_some() {
            existing.linked_folder_event_hash = incoming.linked_folder_event_hash;
        }
        return;
    }
    refs.push(incoming);
}

fn merge_digest_evidence(existing: &mut Option<DigestEvidence>, incoming: &DigestEvidence) {
    match existing {
        None => {
            *existing = Some(incoming.clone());
        }
        Some(cur) => {
            if let Some(inc_orig) = &incoming.original {
                let replace = match &cur.original {
                    None => true,
                    Some(cur_orig) => {
                        cur_orig.trust != OriginalDigestTrust::JournalVerifiedOriginal
                            && inc_orig.trust == OriginalDigestTrust::JournalVerifiedOriginal
                    }
                };
                if replace {
                    cur.original = Some(inc_orig.clone());
                } else if let Some(cur_orig) = &mut cur.original
                    && cur_orig.bytes.is_none()
                    && cur_orig.sha256 == inc_orig.sha256
                {
                    cur_orig.bytes = inc_orig.bytes;
                }
            }
            if cur.rendition.is_none() && incoming.rendition.is_some() {
                cur.rendition = incoming.rendition.clone();
            }
            if cur.preview.is_none() && incoming.preview.is_some() {
                cur.preview = incoming.preview.clone();
            }
            if cur
                .original
                .as_ref()
                .is_some_and(|o| o.trust == OriginalDigestTrust::JournalVerifiedOriginal)
            {
                cur.resolution_state = IdentityResolutionState::ResolvedByOriginal;
            }
        }
    }
}

fn primary_payload_digest_for_record(
    rendition: &RenditionIdentity,
    digests: &DigestEvidence,
) -> (Option<String>, Option<u64>) {
    match rendition.rendition_kind {
        RenditionKind::Original => {
            if let Some(orig) = digests
                .original
                .as_ref()
                .filter(|o| o.trust == OriginalDigestTrust::JournalVerifiedOriginal)
            {
                return (Some(orig.sha256.clone()), orig.bytes);
            }
        }
        RenditionKind::Edited | RenditionKind::ProviderTransformed => {
            if let Some(rend) = &digests.rendition {
                return (Some(rend.sha256.clone()), rend.bytes);
            }
        }
        RenditionKind::Preview => {}
    }
    if let Some(prev) = &digests.preview {
        return (Some(prev.sha256.clone()), prev.bytes);
    }
    if let Some(rend) = &digests.rendition {
        return (Some(rend.sha256.clone()), rend.bytes);
    }
    (None, None)
}

/// Durable, fail-closed, erase-surviving [`PhotoReceiptStore`] backed by
/// `config/photos/received/` with leaf lock `config/photos/received/.lock`.
///
/// Lock-ordering invariant: `config/photos/received/.lock` is a strict leaf
/// lock. While held, this store performs only file I/O under
/// `config/photos/received/` and invokes the caller's read-only, lock-free
/// `pending_suppresses` predicate.
#[derive(Clone, Debug)]
pub struct JournalPhotoReceiptStore {
    journal_root: PathBuf,
    read_only: bool,
}

impl JournalPhotoReceiptStore {
    /// Construct a store rooted at `journal_root`.
    #[must_use]
    pub fn new(journal_root: impl Into<PathBuf>) -> Self {
        Self {
            journal_root: journal_root.into(),
            read_only: false,
        }
    }

    /// Construct a strictly lock-free read-only store rooted at `journal_root`.
    ///
    /// Lookups perform the same fail-closed primary-shard JSON reads as
    /// [`Self::new`] without opening or creating `config/photos/received/.lock`,
    /// keeping read-only dashboard views safe on both writable and `chmod a-w`
    /// journal trees. Every mutating method fails closed.
    #[must_use]
    pub fn new_read_only(journal_root: impl Into<PathBuf>) -> Self {
        Self {
            journal_root: journal_root.into(),
            read_only: true,
        }
    }

    /// Path to the journal root directory.
    #[must_use]
    pub fn journal_root(&self) -> &Path {
        &self.journal_root
    }

    fn received_dir(&self) -> PathBuf {
        self.journal_root.join(RECEIVED_DIR)
    }

    fn primary_shard_path(&self, hash: &str) -> PathBuf {
        self.received_dir()
            .join(&hash[..2])
            .join(format!("{hash}.json"))
    }

    fn index_path(&self, kind: &str, key_hash: &str) -> PathBuf {
        self.received_dir()
            .join(RECEIVED_INDEX_DIR)
            .join(kind)
            .join(&key_hash[..2])
            .join(format!("{key_hash}.json"))
    }

    fn ensure_readable_dir(&self) -> Result<bool, PhotoReceiptError> {
        let dir = self.received_dir();
        match std::fs::symlink_metadata(&dir) {
            Ok(meta) if meta.is_dir() => Ok(true),
            Ok(_) => Err(PhotoReceiptError::LedgerUnavailable(
                "photos received ledger is not a directory".to_owned(),
            )),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(err) => Err(PhotoReceiptError::LedgerUnavailable(err.to_string())),
        }
    }

    fn lock_if_present(&self) -> Result<Option<FileLock>, PhotoReceiptError> {
        if !self.ensure_readable_dir()? {
            return Ok(None);
        }
        let lock_path = self.received_dir().join(RECEIVED_LOCK_NAME);
        let lock = hold_lock(lock_path, LockOptions::default())
            .map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))?;
        Ok(Some(lock))
    }

    /// Acquire the leaf lock on writable stores, or verify the directory is
    /// readable without touching `.lock` on `read_only` stores.
    /// Returns `Ok(None)` when the ledger directory does not exist yet.
    fn lock_for_read_if_present(&self) -> Result<Option<Option<FileLock>>, PhotoReceiptError> {
        if self.read_only {
            if !self.ensure_readable_dir()? {
                return Ok(None);
            }
            Ok(Some(None))
        } else {
            self.lock_if_present().map(|opt| opt.map(Some))
        }
    }

    fn require_writable(&self) -> Result<(), PhotoReceiptError> {
        if self.read_only {
            return Err(PhotoReceiptError::LedgerUnavailable(
                "photo receipt store is read-only".to_owned(),
            ));
        }
        Ok(())
    }

    fn lock_for_write(&self) -> Result<FileLock, PhotoReceiptError> {
        self.require_writable()?;
        let dir = self.received_dir();
        match std::fs::symlink_metadata(&dir) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => {
                return Err(PhotoReceiptError::LedgerUnavailable(
                    "photos received ledger is not a directory".to_owned(),
                ));
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let config_dir = self.journal_root.join("config");
                create_directory_with_mode(&config_dir, PRIVATE_DIR_MODE)
                    .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
                let photos_dir = config_dir.join("photos");
                create_directory_with_mode(&photos_dir, PRIVATE_DIR_MODE)
                    .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
                create_directory_with_mode(&dir, PRIVATE_DIR_MODE)
                    .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
            }
            Err(err) => return Err(PhotoReceiptError::LedgerUnavailable(err.to_string())),
        }
        let lock_path = dir.join(RECEIVED_LOCK_NAME);
        hold_lock(lock_path, LockOptions::default())
            .map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))
    }

    fn read_primary_shard_unlocked(
        &self,
        hash: &str,
    ) -> Result<Option<PhotoReceiptRecord>, PhotoReceiptError> {
        if !is_sha256_hex(hash) {
            return Err(PhotoReceiptError::InvalidInput(
                "shard hash must be 64 lowercase hex characters".to_owned(),
            ));
        }
        let path = self.primary_shard_path(hash);
        match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|e| PhotoReceiptError::LedgerUnavailable(format!("corrupt receipt: {e}"))),
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                if let Some(shard_dir) = path.parent() {
                    match std::fs::symlink_metadata(shard_dir) {
                        Ok(meta) if meta.is_dir() => Ok(None),
                        Ok(_) => Err(PhotoReceiptError::LedgerUnavailable(
                            "photos received shard is not a directory".to_owned(),
                        )),
                        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                        Err(e) => Err(PhotoReceiptError::LedgerUnavailable(e.to_string())),
                    }
                } else {
                    Ok(None)
                }
            }
            Err(err) => Err(PhotoReceiptError::LedgerUnavailable(err.to_string())),
        }
    }

    fn write_primary_shard_unlocked(
        &self,
        hash: &str,
        record: &PhotoReceiptRecord,
    ) -> Result<(), PhotoReceiptError> {
        let path = self.primary_shard_path(hash);
        if let Some(parent) = path.parent() {
            create_directory_with_mode(parent, PRIVATE_DIR_MODE)
                .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        }
        let mut bytes = serde_json::to_vec(record)
            .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        bytes.push(b'\n');
        atomic_replace(&path, &bytes, PRIVATE_FILE)
            .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        Ok(())
    }

    fn read_index_unlocked(
        &self,
        kind: &str,
        key_hash: &str,
    ) -> Result<Option<Vec<String>>, PhotoReceiptError> {
        let path = self.index_path(kind, key_hash);
        match std::fs::read(&path) {
            Ok(bytes) => {
                let idx: ShardHashIndex = serde_json::from_slice(&bytes).map_err(|e| {
                    PhotoReceiptError::LedgerUnavailable(format!("corrupt receipt index: {e}"))
                })?;
                if idx.shard_hashes.iter().any(|h| !is_sha256_hex(h)) {
                    return Err(PhotoReceiptError::LedgerUnavailable(
                        "receipt index contains invalid shard hash".to_owned(),
                    ));
                }
                Ok(Some(idx.shard_hashes))
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                if let Some(parent) = path.parent() {
                    match std::fs::symlink_metadata(parent) {
                        Ok(meta) if meta.is_dir() => Ok(None),
                        Ok(_) => Err(PhotoReceiptError::LedgerUnavailable(
                            "photos receipt index shard is not a directory".to_owned(),
                        )),
                        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                        Err(e) => Err(PhotoReceiptError::LedgerUnavailable(e.to_string())),
                    }
                } else {
                    Ok(None)
                }
            }
            Err(err) => Err(PhotoReceiptError::LedgerUnavailable(err.to_string())),
        }
    }

    fn write_index_unlocked(
        &self,
        kind: &str,
        key_hash: &str,
        hashes: &BTreeSet<String>,
    ) -> Result<(), PhotoReceiptError> {
        let idx_root = self.received_dir().join(RECEIVED_INDEX_DIR);
        create_directory_with_mode(&idx_root, PRIVATE_DIR_MODE)
            .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        let kind_dir = idx_root.join(kind);
        create_directory_with_mode(&kind_dir, PRIVATE_DIR_MODE)
            .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        let path = self.index_path(kind, key_hash);
        if let Some(parent) = path.parent() {
            create_directory_with_mode(parent, PRIVATE_DIR_MODE)
                .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        }
        let payload = ShardHashIndex {
            schema: 1,
            shard_hashes: hashes.iter().cloned().collect(),
        };
        let mut bytes = serde_json::to_vec(&payload)
            .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        bytes.push(b'\n');
        atomic_replace(&path, &bytes, PRIVATE_FILE)
            .map_err(|e| PhotoReceiptError::WriteFailed(e.to_string()))?;
        Ok(())
    }

    fn add_to_index_unlocked(
        &self,
        kind: &str,
        key_hash: &str,
        new_hashes: impl IntoIterator<Item = String>,
    ) -> Result<(), PhotoReceiptError> {
        let mut set: BTreeSet<String> = self
            .read_index_unlocked(kind, key_hash)?
            .unwrap_or_default()
            .into_iter()
            .collect();
        let before = set.len();
        set.extend(new_hashes);
        if set.len() != before || self.read_index_unlocked(kind, key_hash)?.is_none() {
            self.write_index_unlocked(kind, key_hash, &set)?;
        }
        Ok(())
    }

    fn remove_from_index_unlocked(
        &self,
        kind: &str,
        key_hash: &str,
        remove_hash: &str,
    ) -> Result<(), PhotoReceiptError> {
        let Some(existing) = self.read_index_unlocked(kind, key_hash)? else {
            return Ok(());
        };
        let mut set: BTreeSet<String> = existing.into_iter().collect();
        if set.remove(remove_hash) {
            self.write_index_unlocked(kind, key_hash, &set)?;
        }
        Ok(())
    }

    fn update_auxiliary_indexes_unlocked(
        &self,
        record: &PhotoReceiptRecord,
        primary_hashes: &BTreeSet<String>,
    ) -> Result<(), PhotoReceiptError> {
        if primary_hashes.is_empty() {
            return Ok(());
        }
        let seg_hash = segment_coord_hash(&record.coordinate());
        self.add_to_index_unlocked(INDEX_KIND_SEG, &seg_hash, primary_hashes.iter().cloned())?;

        if let Some(orig) = record.digests.as_ref().and_then(|d| d.original.as_ref())
            && orig.trust == OriginalDigestTrust::SenderReportedOriginal
            && is_sha256_hex(&orig.sha256)
        {
            let adv_key = advisory_original_index_hash(&orig.sha256);
            self.add_to_index_unlocked(INDEX_KIND_ADV, &adv_key, primary_hashes.iter().cloned())?;
        }
        if let Some(prev_sha) = record.effective_preview_sha256()
            && is_sha256_hex(prev_sha)
        {
            let prev_key = preview_index_hash(prev_sha);
            self.add_to_index_unlocked(INDEX_KIND_PREV, &prev_key, primary_hashes.iter().cloned())?;
        }
        Ok(())
    }

    fn scan_primary_shards_for_coord_unlocked(
        &self,
        coord: &PhotoSegmentCoordinate,
    ) -> Result<BTreeMap<String, PhotoReceiptRecord>, PhotoReceiptError> {
        let received_dir = self.received_dir();
        let mut found = BTreeMap::new();
        let entries = match std::fs::read_dir(&received_dir) {
            Ok(rd) => rd,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(found),
            Err(err) => return Err(PhotoReceiptError::LedgerUnavailable(err.to_string())),
        };
        for shard_entry in entries {
            let shard_entry =
                shard_entry.map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))?;
            let shard_name = shard_entry.file_name();
            let Some(shard_str) = shard_name.to_str() else {
                continue;
            };
            if shard_str.len() != 2 || !shard_str.bytes().all(|b| b.is_ascii_hexdigit()) {
                continue;
            }
            let shard_type = shard_entry
                .file_type()
                .map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))?;
            if !shard_type.is_dir() {
                return Err(PhotoReceiptError::LedgerUnavailable(
                    "photos received shard is not a directory".to_owned(),
                ));
            }
            for item_entry in std::fs::read_dir(shard_entry.path())
                .map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))?
            {
                let item_entry =
                    item_entry.map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))?;
                let item_name = item_entry.file_name();
                let Some(stem) = item_name.to_str().and_then(|s| s.strip_suffix(".json")) else {
                    continue;
                };
                if !is_sha256_hex(stem) {
                    continue;
                }
                if let Some(rec) = self.read_primary_shard_unlocked(stem)?
                    && rec.coordinate() == *coord
                {
                    found.insert(stem.to_owned(), rec);
                }
            }
        }
        Ok(found)
    }

    fn resolve_segment_shards_unlocked(
        &self,
        coord: &PhotoSegmentCoordinate,
        force_fallback_scan: bool,
    ) -> Result<(BTreeMap<String, PhotoReceiptRecord>, bool), PhotoReceiptError> {
        let seg_key = segment_coord_hash(coord);
        let indexed = self.read_index_unlocked(INDEX_KIND_SEG, &seg_key)?;
        let mut records = BTreeMap::new();
        let mut stale_present = false;
        let need_fallback = match &indexed {
            None => true,
            Some(hashes) if hashes.is_empty() => true,
            Some(_) => force_fallback_scan,
        };
        if let Some(hashes) = indexed {
            for hash in hashes {
                match self.read_primary_shard_unlocked(&hash)? {
                    Some(rec) if rec.coordinate() == *coord => {
                        records.insert(hash, rec);
                    }
                    _ => {
                        stale_present = true;
                    }
                }
            }
        }
        if need_fallback {
            for (hash, rec) in self.scan_primary_shards_for_coord_unlocked(coord)? {
                records.entry(hash).or_insert(rec);
            }
        }
        // Expand via source_refs & verified_original_sha256, keeping only shards pointing at `coord`.
        let extra_hashes: Vec<String> = records
            .values()
            .flat_map(|rec| {
                let mut h: Vec<String> = rec
                    .source_refs
                    .iter()
                    .map(|r| r.alias_hash.clone())
                    .collect();
                if let Some(orig) = rec.digests.as_ref().and_then(|d| d.original.as_ref())
                    && orig.trust == OriginalDigestTrust::JournalVerifiedOriginal
                    && let Ok(vh) = verified_original_shard_hash(orig)
                {
                    h.push(vh);
                }
                h
            })
            .collect();
        for hash in extra_hashes {
            if records.contains_key(&hash) || !is_sha256_hex(&hash) {
                continue;
            }
            if let Some(rec) = self.read_primary_shard_unlocked(&hash)?
                && rec.coordinate() == *coord
            {
                records.insert(hash, rec);
            }
        }
        Ok((records, stale_present))
    }

    fn pick_preferred_candidate(
        candidates: Vec<PhotoReceiptRecord>,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Option<PhotoReceiptRecord> {
        let mut fallback: Option<PhotoReceiptRecord> = None;
        for rec in candidates {
            if !rec.owner_suppressed && pending_suppresses(&rec) {
                return Some(rec);
            }
            if fallback.is_none() {
                fallback = Some(rec);
            }
        }
        fallback
    }

    fn advisory_candidates_unlocked(
        &self,
        query: &OriginalDigest,
    ) -> Result<Vec<(String, PhotoReceiptRecord)>, PhotoReceiptError> {
        let query_key = ReceiptQueryKey::OriginalDigest(query.clone());
        let mut candidates = Vec::new();
        let mut seen = HashSet::new();

        // When query is sender_reported_original, also check orig_sha256: read-only
        // (verified stored + sender_reported query => AdvisoryOriginalOverlap).
        if query.trust == OriginalDigestTrust::SenderReportedOriginal {
            let verified_probe = OriginalDigest {
                sha256: query.sha256.clone(),
                bytes: query.bytes,
                trust: OriginalDigestTrust::JournalVerifiedOriginal,
            };
            if let Ok(vh) = verified_original_shard_hash(&verified_probe)
                && seen.insert(vh.clone())
                && let Some(rec) = self.read_primary_shard_unlocked(&vh)?
                && matches!(
                    rec.evaluate_suppression(&query_key),
                    SuppressionDecision::AdvisoryOnly(_)
                )
            {
                candidates.push((vh, rec));
            }
        }

        let adv_key = advisory_original_index_hash(&query.sha256);
        if let Some(hashes) = self.read_index_unlocked(INDEX_KIND_ADV, &adv_key)? {
            for hash in hashes {
                if !seen.insert(hash.clone()) {
                    continue;
                }
                if let Some(rec) = self.read_primary_shard_unlocked(&hash)?
                    && matches!(
                        rec.evaluate_suppression(&query_key),
                        SuppressionDecision::AdvisoryOnly(_)
                    )
                {
                    candidates.push((hash, rec));
                }
            }
        }
        Ok(candidates)
    }

    fn corroborated_preview_unlocked(
        &self,
        query: &OriginalDigest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
        check: &PreviewCheck<'_>,
    ) -> Result<Option<(ReceiptMatchKind, PhotoReceiptRecord, String)>, PhotoReceiptError> {
        let mut candidate = None;
        let mut seen = BTreeSet::new();
        for (hash, rec) in self.advisory_candidates_unlocked(query)? {
            if rec.owner_suppressed
                || !pending_suppresses(&rec)
                || !seen.insert(segment_coord_hash(&rec.coordinate()))
                || !check(&rec)?
            {
                continue;
            }
            if candidate.is_some() {
                return Ok(None);
            }
            // A stale sibling must never convert an advisory overlap to a deletion.
            if self
                .resolve_segment_shards_unlocked(&rec.coordinate(), false)?
                .0
                .values()
                .any(|r| r.owner_suppressed)
            {
                continue;
            }
            candidate = Some((ReceiptMatchKind::CorroboratedPreview, rec, hash));
        }
        Ok(candidate)
    }

    /// Fail-closed read-only lookup of one exact proven alias shard without
    /// applying `pending_suppresses`.
    pub fn lookup_raw_alias(
        &self,
        alias: &ReceiptAliasKey,
    ) -> Result<Option<PhotoReceiptRecord>, PhotoReceiptError> {
        validate_alias_key(alias)?;
        let Some(_lock) = self.lock_for_read_if_present()? else {
            return Ok(None);
        };
        self.read_primary_shard_unlocked(&alias.alias_key_hash())
    }

    /// Fail-closed read-only lookup of all primary receipt shards currently
    /// pointing to `coord`.
    pub fn lookup_segment_receipts(
        &self,
        coord: &PhotoSegmentCoordinate,
    ) -> Result<Vec<PhotoReceiptRecord>, PhotoReceiptError> {
        validate_coordinate(coord)?;
        let Some(_lock) = self.lock_for_read_if_present()? else {
            return Ok(Vec::new());
        };
        let (records, _) = self.resolve_segment_shards_unlocked(coord, false)?;
        Ok(records.into_values().collect())
    }

    /// A positive hint for streams outside the photo writers. A missing
    /// index cannot rule out legacy receipts for a photo.
    /// It does rule out source references on a schema 1 receipt, since every
    /// writer that adds one also indexes its segment.
    pub fn has_segment_index(
        &self,
        coord: &PhotoSegmentCoordinate,
    ) -> Result<bool, PhotoReceiptError> {
        validate_coordinate(coord)?;
        let Some(_lock) = self.lock_for_read_if_present()? else {
            return Ok(false);
        };
        Ok(self
            .read_index_unlocked(INDEX_KIND_SEG, &segment_coord_hash(coord))?
            .is_some())
    }

    /// Fail-closed enumeration of all 2-hex-sharded primary receipt hashes on disk
    /// (for bulk wanted/dashboard snapshots).
    pub fn read_present_shard_hashes(&self) -> Result<HashSet<String>, PhotoReceiptError> {
        self.read_present_shard_hashes_with(|_| {})
    }

    /// Enumerate the same snapshot while inspecting receipt contents for a dashboard projection.
    /// An unrecognized record is reported as `None` so legacy history can be retained.
    pub fn inspect_present_receipts(
        &self,
        mut inspect: impl FnMut(Option<&PhotoReceiptRecord>),
    ) -> Result<HashSet<String>, PhotoReceiptError> {
        self.read_present_shard_hashes_with(|entry| {
            if let Ok(bytes) = std::fs::read(entry.path()) {
                let record = serde_json::from_slice::<PhotoReceiptRecord>(&bytes).ok();
                inspect(record.as_ref());
            }
        })
    }

    /// Enumerate and parse every present receipt shard in one pass, returning
    /// `(hash, Option<PhotoReceiptRecord>)` pairs plus any partial shard error
    /// so callers keep readable source evidence even when a sibling shard is
    /// damaged and never re-read the shard tree to populate lookup caches.
    pub fn load_present_receipts(&self) -> Result<PresentReceiptsBatch, PhotoReceiptError> {
        let Some(_lock) = self.lock_for_read_if_present()? else {
            return Ok((Vec::new(), None));
        };
        let received_dir = self.received_dir();
        let mut shard_dirs = Vec::new();
        let mut partial_error: Option<PhotoReceiptError> = None;
        let mut note_error = |err: &std::io::Error| {
            partial_error = Some(PhotoReceiptError::LedgerUnavailable(err.to_string()));
        };
        for shard_entry in std::fs::read_dir(&received_dir)
            .map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))?
        {
            let Ok(shard_entry) = shard_entry.inspect_err(&mut note_error) else {
                continue;
            };
            let shard_name = shard_entry.file_name();
            let Some(shard_str) = shard_name.to_str() else {
                continue;
            };
            if shard_str.len() != 2 || !shard_str.bytes().all(|b| b.is_ascii_hexdigit()) {
                continue;
            }
            let Ok(shard_type) = shard_entry.file_type().inspect_err(&mut note_error) else {
                continue;
            };
            if !shard_type.is_dir() {
                note_error(&std::io::Error::other(
                    "photos received shard is not a directory",
                ));
                continue;
            }
            shard_dirs.push(shard_entry.path());
        }

        let scan_shard = |dir: &Path| -> (Vec<LoadedReceiptEntry>, Option<String>) {
            let mut out = Vec::new();
            let mut err = None;
            let entries = match std::fs::read_dir(dir) {
                Ok(entries) => entries,
                Err(e) => return (out, Some(e.to_string())),
            };
            for item in entries {
                let Ok(item_entry) = item else {
                    if let Err(e) = item {
                        err = Some(e.to_string());
                    }
                    continue;
                };
                let item_name = item_entry.file_name();
                if let Some(stem) = item_name.to_str().and_then(|s| s.strip_suffix(".json")) {
                    let record = std::fs::read(item_entry.path()).ok().and_then(|bytes| {
                        serde_json::from_slice::<PhotoReceiptRecord>(&bytes).ok()
                    });
                    out.push((stem.to_owned(), record));
                }
            }
            (out, err)
        };

        let workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .clamp(1, 8)
            .min(shard_dirs.len().max(1));

        let mut all = Vec::new();
        if workers <= 1 || shard_dirs.len() < 4 {
            for dir in &shard_dirs {
                let (items, err) = scan_shard(dir);
                all.extend(items);
                if let Some(msg) = err {
                    partial_error = Some(PhotoReceiptError::LedgerUnavailable(msg));
                }
            }
        } else {
            let chunk_size = shard_dirs.len().div_ceil(workers);
            let results: Vec<(Vec<LoadedReceiptEntry>, Option<String>)> =
                std::thread::scope(|scope| {
                    let mut handles = Vec::new();
                    for chunk in shard_dirs.chunks(chunk_size) {
                        handles.push(scope.spawn(move || {
                            let mut local = Vec::new();
                            let mut local_err = None;
                            for dir in chunk {
                                let (items, err) = scan_shard(dir);
                                local.extend(items);
                                if err.is_some() {
                                    local_err = err;
                                }
                            }
                            (local, local_err)
                        }));
                    }
                    handles.into_iter().filter_map(|h| h.join().ok()).collect()
                });
            for (items, err) in results {
                all.extend(items);
                if let Some(msg) = err {
                    partial_error = Some(PhotoReceiptError::LedgerUnavailable(msg));
                }
            }
        }

        Ok((all, partial_error))
    }

    fn read_present_shard_hashes_with(
        &self,
        mut visit: impl FnMut(&std::fs::DirEntry),
    ) -> Result<HashSet<String>, PhotoReceiptError> {
        let Some(_lock) = self.lock_for_read_if_present()? else {
            return Ok(HashSet::new());
        };
        let received_dir = self.received_dir();
        let mut present = HashSet::new();
        // A lookup needs a complete set of hashes. Dashboard inspection can still
        // classify readable receipts in other shards when a shard is damaged.
        let mut outcome = Ok(());
        let mut note_error = |err: &std::io::Error| {
            outcome = Err(PhotoReceiptError::LedgerUnavailable(err.to_string()));
        };
        for shard_entry in std::fs::read_dir(&received_dir)
            .map_err(|e| PhotoReceiptError::LedgerUnavailable(e.to_string()))?
        {
            let Ok(shard_entry) = shard_entry.inspect_err(&mut note_error) else {
                continue;
            };
            let shard_name = shard_entry.file_name();
            let Some(shard_str) = shard_name.to_str() else {
                continue;
            };
            if shard_str.len() != 2 || !shard_str.bytes().all(|b| b.is_ascii_hexdigit()) {
                continue;
            }
            let Ok(shard_type) = shard_entry.file_type().inspect_err(&mut note_error) else {
                continue;
            };
            if !shard_type.is_dir() {
                note_error(&std::io::Error::other(
                    "photos received shard is not a directory",
                ));
                continue;
            }
            let Ok(items) = std::fs::read_dir(shard_entry.path()).inspect_err(&mut note_error)
            else {
                continue;
            };
            for item in items {
                let Ok(item_entry) = item.inspect_err(&mut note_error) else {
                    continue;
                };
                let item_name = item_entry.file_name();
                if let Some(stem) = item_name.to_str().and_then(|s| s.strip_suffix(".json")) {
                    visit(&item_entry);
                    present.insert(stem.to_owned());
                }
            }
        }
        outcome.map(|()| present)
    }

    /// Fail-closed read of a single primary shard by its 64-hex hash.
    pub fn read_shard_by_hash(
        &self,
        hash: &str,
    ) -> Result<Option<PhotoReceiptRecord>, PhotoReceiptError> {
        let Some(_lock) = self.lock_for_read_if_present()? else {
            return Ok(None);
        };
        self.read_primary_shard_unlocked(hash)
    }

    /// Locked atomic write for legacy single-library receipt compatibility helpers,
    /// maintaining `idx/seg/` and `idx/prev/` after writing primary shards.
    pub fn upsert_legacy_library_receipt(
        &self,
        asset_id: &str,
        cloud_id: Option<&str>,
        record: &PhotoReceiptRecord,
    ) -> Result<(), PhotoReceiptError> {
        validate_non_empty(asset_id, "asset_id")?;
        validate_coordinate(&record.coordinate())?;
        let _lock = self.lock_for_write()?;

        let mut primary_hashes = BTreeSet::new();
        let asset_hash = ReceiptAliasKey::LegacyLibraryAsset {
            local_id: asset_id.to_owned(),
        }
        .alias_key_hash();
        primary_hashes.insert(asset_hash);
        if let Some(cid) = cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
            let cloud_hash = ReceiptAliasKey::AppleCloud {
                cloud_id: cid.to_owned(),
            }
            .alias_key_hash();
            primary_hashes.insert(cloud_hash);
        }
        for h in &primary_hashes {
            self.write_primary_shard_unlocked(h, record)?;
        }
        self.update_auxiliary_indexes_unlocked(record, &primary_hashes)?;
        Ok(())
    }

    /// Upgrade an existing live segment's receipts with a journal-verified
    /// original digest and a newly attached direct-import [`PhotoSourceRef`].
    ///
    /// Preserves existing `source_sha256` and `source_bytes` (so a preview-only
    /// segment's `original.jpg` custody check remains valid) while promoting
    /// `digests.original` to `JournalVerifiedOriginal` and indexing `orig_sha256:`.
    pub fn upgrade_receipt_with_verified_original(
        &self,
        coord: &PhotoSegmentCoordinate,
        original_digest: &OriginalDigest,
        import_source_ref: &PhotoSourceRef,
        received_at: &str,
    ) -> Result<Option<PhotoReceiptRecord>, PhotoReceiptError> {
        validate_coordinate(coord)?;
        validate_alias_key(&import_source_ref.alias)?;
        validate_facet(import_source_ref.facet.as_deref())?;
        validate_non_empty(received_at, "received_at")?;
        let orig_shard_hash = verified_original_shard_hash(original_digest)?;

        let _lock = self.lock_for_write()?;
        let (existing_shards, _) = self.resolve_segment_shards_unlocked(coord, false)?;
        if existing_shards.is_empty() {
            return Ok(None);
        }

        let mut base = existing_shards.values().next().cloned().ok_or_else(|| {
            PhotoReceiptError::LedgerUnavailable("missing segment receipt".into())
        })?;
        base.schema = PHOTO_RECEIPT_SCHEMA_V2;
        if existing_shards.values().any(|r| r.owner_suppressed) {
            return Ok(None);
        }
        if existing_shards.values().any(|r| {
            matches!(
                r.rendition.as_ref().map(|rk| rk.rendition_kind),
                Some(RenditionKind::Edited | RenditionKind::ProviderTransformed)
            )
        }) {
            return Ok(None);
        }

        // Preserve any legacy preview sha256 into digests.preview before upgrading.
        let prev_sha = base.effective_preview_sha256().map(str::to_owned);
        let prev_bytes = base.source_bytes;
        let mut merged_digests = base.digests.clone().unwrap_or_else(|| DigestEvidence {
            original: None,
            rendition: None,
            preview: prev_sha.map(|sha256| TypedDigest {
                sha256,
                bytes: prev_bytes,
                trust: DigestTrust::JournalVerifiedPreview,
            }),
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        });
        merged_digests.original = Some(original_digest.clone());
        merged_digests.resolution_state = IdentityResolutionState::ResolvedByOriginal;
        base.digests = Some(merged_digests);

        // Merge existing source_refs across all shards plus the new import ref.
        for rec in existing_shards.values() {
            for r in &rec.source_refs {
                merge_opaque_source_ref(&mut base.source_refs, r.clone());
            }
        }
        let mut import_ref = import_source_ref.clone();
        import_ref.coordinate = coord.clone();
        merge_opaque_source_ref(&mut base.source_refs, import_ref.to_opaque());

        let mut all_hashes: BTreeSet<String> = existing_shards.keys().cloned().collect();
        all_hashes.insert(import_source_ref.alias.alias_key_hash());
        all_hashes.insert(orig_shard_hash.clone());

        let old_seg_key_to_prune = self
            .read_primary_shard_unlocked(&orig_shard_hash)?
            .filter(|prev_orig| prev_orig.coordinate() != *coord)
            .map(|prev_orig| segment_coord_hash(&prev_orig.coordinate()));

        // Strict crash-order: primary shards first, auxiliary index updates second.
        for h in &all_hashes {
            self.write_primary_shard_unlocked(h, &base)?;
        }
        self.update_auxiliary_indexes_unlocked(&base, &all_hashes)?;
        if let Some(old_seg_key) = old_seg_key_to_prune {
            self.remove_from_index_unlocked(INDEX_KIND_SEG, &old_seg_key, &orig_shard_hash)?;
        }
        Ok(Some(base))
    }

    /// Record an explicit owner direct re-import whose `JournalVerifiedOriginal`
    /// was previously suppressed on an older trashed/erased segment.
    ///
    /// Leaves the old erased library/folder alias shards `owner_suppressed = true`,
    /// prunes `orig_sha256:` from the old coordinate's `idx/seg/` (so delayed erase
    /// of the old trashed segment cannot suppress the new live import), and writes
    /// the new `ImportRecord` shard(s) + live `orig_sha256:` shard.
    pub fn explicit_reimport_record(
        &self,
        request: &PhotoReceiptRequest,
    ) -> Result<PhotoReceiptRecord, PhotoReceiptError> {
        validate_coordinate(&request.source_ref.coordinate)?;
        validate_alias_key(&request.source_ref.alias)?;
        validate_facet(request.source_ref.facet.as_deref())?;
        validate_non_empty(&request.received_at, "received_at")?;
        validate_rendition_and_digests(&request.rendition, &request.digests)?;
        for alias in &request.additional_aliases {
            validate_alias_key(alias)?;
        }
        let orig = request.digests.original.as_ref().ok_or_else(|| {
            PhotoReceiptError::InvalidInput(
                "explicit reimport requires a journal_verified_original digest".to_owned(),
            )
        })?;
        let orig_hash = verified_original_shard_hash(orig)?;

        let _lock = self.lock_for_write()?;

        let new_coord = request.source_ref.coordinate.clone();
        let old_seg_key_to_prune = self
            .read_primary_shard_unlocked(&orig_hash)?
            .filter(|prev_orig| prev_orig.coordinate() != new_coord)
            .map(|prev_orig| segment_coord_hash(&prev_orig.coordinate()));

        let mut source_refs = Vec::new();
        merge_opaque_source_ref(&mut source_refs, request.source_ref.to_opaque());
        let mut primary_hashes = BTreeSet::new();
        primary_hashes.insert(request.source_ref.alias.alias_key_hash());
        for alias in &request.additional_aliases {
            let h = alias.alias_key_hash();
            primary_hashes.insert(h.clone());
            merge_opaque_source_ref(
                &mut source_refs,
                OpaqueSourceRef {
                    alias_namespace: alias.namespace().to_owned(),
                    alias_hash: h,
                    collection_hash: request.source_ref.to_opaque().collection_hash,
                    coordinate: new_coord.clone(),
                    facet: request.source_ref.facet.clone(),
                    linked_folder_event_hash: request
                        .source_ref
                        .folder_event
                        .as_ref()
                        .map(FolderEventLink::opaque_hash),
                },
            );
        }
        primary_hashes.insert(orig_hash.clone());

        let (source_sha256, source_bytes) =
            primary_payload_digest_for_record(&request.rendition, &request.digests);
        let record = PhotoReceiptRecord {
            schema: PHOTO_RECEIPT_SCHEMA_V2,
            day: new_coord.day,
            stream: new_coord.stream,
            segment: new_coord.segment,
            received_at: request.received_at.clone(),
            receipt_id: request.receipt_id.clone(),
            source_sha256,
            source_bytes,
            owner_suppressed: false,
            collection_hash: request.source_ref.to_opaque().collection_hash,
            rendition: Some(request.rendition.clone()),
            digests: Some(request.digests.clone()),
            source_refs,
        };

        // Strict crash-order: primary shards first, auxiliary indexes second.
        for h in &primary_hashes {
            self.write_primary_shard_unlocked(h, &record)?;
        }
        self.update_auxiliary_indexes_unlocked(&record, &primary_hashes)?;
        if let Some(old_seg_key) = old_seg_key_to_prune {
            self.remove_from_index_unlocked(INDEX_KIND_SEG, &old_seg_key, &orig_hash)?;
        }
        Ok(record)
    }

    /// Clear `owner_suppressed = false` strictly on receipt shards whose exact
    /// coordinate matches a Trash-recovered live segment. Never touches shards
    /// pointing to other or previously permanently-erased segments.
    pub fn clear_owner_suppressed_for_recovered_segment(
        &self,
        coord: &PhotoSegmentCoordinate,
    ) -> Result<usize, PhotoReceiptError> {
        self.require_writable()?;
        validate_coordinate(coord)?;
        let Some(_lock) = self.lock_if_present()? else {
            return Ok(0);
        };
        let (mut shards, stale) = self.resolve_segment_shards_unlocked(coord, false)?;
        let mut updated = 0usize;
        for (hash, rec) in &mut shards {
            if rec.coordinate() != *coord {
                continue;
            }
            if rec.owner_suppressed {
                rec.owner_suppressed = false;
                self.write_primary_shard_unlocked(hash, rec)?;
                updated += 1;
            }
        }
        if stale || updated > 0 {
            let live_hashes: BTreeSet<String> = shards.keys().cloned().collect();
            let seg_key = segment_coord_hash(coord);
            self.write_index_unlocked(INDEX_KIND_SEG, &seg_key, &live_hashes)?;
        }
        Ok(updated)
    }

    /// Record and mark `owner_suppressed = true` for legacy pre-upgrade segments
    /// whose receipts were not yet written into `config/photos/received/`.
    ///
    /// Never overwrites a shard pointing to a different live segment coordinate.
    pub fn suppress_legacy_segment_identities(
        &self,
        coord: &PhotoSegmentCoordinate,
        aliases: &[ReceiptAliasKey],
        verified_original: Option<&OriginalDigest>,
        received_at: &str,
    ) -> Result<usize, PhotoReceiptError> {
        validate_coordinate(coord)?;
        validate_non_empty(received_at, "received_at")?;
        for alias in aliases {
            validate_alias_key(alias)?;
        }
        let orig_hash = match verified_original {
            Some(orig) => Some(verified_original_shard_hash(orig)?),
            None => None,
        };
        if aliases.is_empty() && orig_hash.is_none() {
            return Ok(0);
        }

        let _lock = self.lock_for_write()?;

        let mut source_refs = Vec::new();
        let mut candidate_hashes = BTreeSet::new();
        for alias in aliases {
            let h = alias.alias_key_hash();
            candidate_hashes.insert(h.clone());
            merge_opaque_source_ref(
                &mut source_refs,
                OpaqueSourceRef {
                    alias_namespace: alias.namespace().to_owned(),
                    alias_hash: h,
                    collection_hash: None,
                    coordinate: coord.clone(),
                    facet: None,
                    linked_folder_event_hash: None,
                },
            );
        }
        if let Some(oh) = &orig_hash {
            candidate_hashes.insert(oh.clone());
        }

        let digests = verified_original.map(|orig| DigestEvidence {
            original: Some(orig.clone()),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        });

        let mut written_hashes = BTreeSet::new();
        let mut updated = 0usize;
        for hash in &candidate_hashes {
            match self.read_primary_shard_unlocked(hash)? {
                Some(mut existing) => {
                    if existing.coordinate() != *coord && !existing.owner_suppressed {
                        // Do not clobber a newer live explicit re-import at a different coordinate.
                        continue;
                    }
                    if existing.coordinate() == *coord {
                        existing.owner_suppressed = true;
                        for r in &source_refs {
                            merge_opaque_source_ref(&mut existing.source_refs, r.clone());
                        }
                        if let Some(d) = &digests {
                            merge_digest_evidence(&mut existing.digests, d);
                        }
                        self.write_primary_shard_unlocked(hash, &existing)?;
                        written_hashes.insert(hash.clone());
                        updated += 1;
                    }
                }
                None => {
                    let record = PhotoReceiptRecord {
                        schema: PHOTO_RECEIPT_SCHEMA_V2,
                        day: coord.day.clone(),
                        stream: coord.stream.clone(),
                        segment: coord.segment.clone(),
                        received_at: received_at.to_owned(),
                        receipt_id: None,
                        source_sha256: verified_original.map(|o| o.sha256.clone()),
                        source_bytes: verified_original.and_then(|o| o.bytes),
                        owner_suppressed: true,
                        collection_hash: None,
                        rendition: verified_original.map(|_| RenditionIdentity {
                            rendition_kind: RenditionKind::Original,
                            revision: None,
                            edit_id: None,
                            parent_original_sha256: None,
                            transform_reason: None,
                        }),
                        digests: digests.clone(),
                        source_refs: source_refs.clone(),
                    };
                    self.write_primary_shard_unlocked(hash, &record)?;
                    written_hashes.insert(hash.clone());
                    updated += 1;
                }
            }
        }
        if !written_hashes.is_empty() {
            let seg_key = segment_coord_hash(coord);
            self.add_to_index_unlocked(INDEX_KIND_SEG, &seg_key, written_hashes)?;
        }
        Ok(updated)
    }

    fn record_or_link_photo_receipt(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
        create_if_absent: bool,
        check: Option<&PreviewCheck<'_>>,
    ) -> Result<Option<PhotoReceiptOutcome>, PhotoReceiptError> {
        validate_coordinate(&request.source_ref.coordinate)?;
        validate_alias_key(&request.source_ref.alias)?;
        validate_facet(request.source_ref.facet.as_deref())?;
        validate_non_empty(&request.received_at, "received_at")?;
        validate_rendition_and_digests(&request.rendition, &request.digests)?;
        for alias in &request.additional_aliases {
            validate_alias_key(alias)?;
        }

        self.require_writable()?;
        let _lock = if create_if_absent {
            self.lock_for_write()?
        } else {
            let Some(lock) = self.lock_if_present()? else {
                return Ok(None);
            };
            lock
        };

        let mut alias_entries: Vec<(ReceiptAliasKey, String)> = Vec::new();
        let mut seen_aliases = HashSet::new();
        for alias in
            std::iter::once(&request.source_ref.alias).chain(request.additional_aliases.iter())
        {
            let h = alias.alias_key_hash();
            if seen_aliases.insert(h.clone()) {
                alias_entries.push((alias.clone(), h));
            }
        }

        // 1. Check all proven aliases atomically under lock (OwnerSuppressed wins over Live).
        let mut first_live: Option<(ReceiptMatchKind, PhotoReceiptRecord, String)> = None;
        for (_, hash) in &alias_entries {
            if let Some(rec) = self.read_primary_shard_unlocked(hash)? {
                if rec.owner_suppressed {
                    return Ok(Some(PhotoReceiptOutcome::SuppressedByOwner {
                        match_kind: ReceiptMatchKind::ProvenSourceAlias,
                        record: rec,
                    }));
                }
                if first_live.is_none() && pending_suppresses(&rec) {
                    first_live = Some((ReceiptMatchKind::ProvenSourceAlias, rec, hash.clone()));
                }
            }
        }

        // 2. Check verified original shard only for non-Edited, non-ProviderTransformed renditions.
        let verified_orig_hash =
            if may_index_verified_original(&request.rendition, &request.digests) {
                request
                    .digests
                    .original
                    .as_ref()
                    .map(verified_original_shard_hash)
                    .transpose()?
            } else {
                None
            };
        if let Some(vh) = &verified_orig_hash
            && let Some(orig) = &request.digests.original
            && let Some(rec) = self.read_primary_shard_unlocked(vh)?
            && rec.evaluate_suppression(&ReceiptQueryKey::OriginalDigest(orig.clone()))
                == SuppressionDecision::AllowSuppression(ReceiptMatchKind::JournalVerifiedOriginal)
        {
            if rec.owner_suppressed {
                return Ok(Some(PhotoReceiptOutcome::SuppressedByOwner {
                    match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                    record: rec,
                }));
            }
            if first_live.is_none() && pending_suppresses(&rec) {
                first_live = Some((ReceiptMatchKind::JournalVerifiedOriginal, rec, vh.clone()));
            }
        }

        if first_live.is_none()
            && let Some(check) = check
            && let Some(orig) = &request.digests.original
            && orig.trust == OriginalDigestTrust::SenderReportedOriginal
            && (request.rendition.rendition_kind == RenditionKind::Preview
                || (request.rendition.rendition_kind == RenditionKind::Edited
                    && matches!(
                        request.source_ref.alias,
                        ReceiptAliasKey::ImportRecord { .. }
                    )
                    && request.source_ref.collection.is_some()))
        {
            first_live = self.corroborated_preview_unlocked(orig, pending_suppresses, check)?;
        }

        // Build opaque source refs for this request.
        let primary_opaque = request.source_ref.to_opaque();
        let build_request_refs = |coord: &PhotoSegmentCoordinate| -> Vec<OpaqueSourceRef> {
            let mut out = Vec::new();
            let mut first_ref = primary_opaque.clone();
            first_ref.coordinate = coord.clone();
            merge_opaque_source_ref(&mut out, first_ref);
            for (alias, h) in alias_entries.iter().skip(1) {
                merge_opaque_source_ref(
                    &mut out,
                    OpaqueSourceRef {
                        alias_namespace: alias.namespace().to_owned(),
                        alias_hash: h.clone(),
                        collection_hash: primary_opaque.collection_hash.clone(),
                        coordinate: coord.clone(),
                        facet: request.source_ref.facet.clone(),
                        linked_folder_event_hash: primary_opaque.linked_folder_event_hash.clone(),
                    },
                );
            }
            out
        };

        // 3. Existing live receipt -> link aliases, source refs, and digests cleanly.
        if let Some((match_kind, mut existing, matched_hash)) = first_live {
            let existing_coord = existing.coordinate();
            let (existing_shards, _) = self.resolve_segment_shards_unlocked(
                &existing_coord,
                existing.source_refs.is_empty(),
            )?;
            if let Some(suppressed) = existing_shards
                .values()
                .find(|r| r.owner_suppressed)
                .cloned()
            {
                return Ok(Some(PhotoReceiptOutcome::SuppressedByOwner {
                    match_kind,
                    record: suppressed,
                }));
            }

            let shard_claimable_by_existing = |hash: &str| -> Result<bool, PhotoReceiptError> {
                match self.read_primary_shard_unlocked(hash)? {
                    None => Ok(true),
                    Some(cur) if cur.coordinate() == existing_coord => Ok(true),
                    Some(cur) if cur.owner_suppressed => Ok(false),
                    Some(cur) => Ok(!pending_suppresses(&cur)),
                }
            };

            existing.schema = PHOTO_RECEIPT_SCHEMA_V2;
            if existing.collection_hash.is_none() {
                existing.collection_hash = primary_opaque.collection_hash.clone();
            }
            if existing.rendition.is_none() {
                existing.rendition = Some(request.rendition.clone());
            }
            // Merge any source_refs already present on sibling shards of the existing segment.
            for rec in existing_shards.values() {
                for r in &rec.source_refs {
                    merge_opaque_source_ref(&mut existing.source_refs, r.clone());
                }
            }
            for r in build_request_refs(&existing_coord) {
                merge_opaque_source_ref(&mut existing.source_refs, r);
            }

            let existing_allows_verified_orig = !matches!(
                existing.rendition.as_ref().map(|r| r.rendition_kind),
                Some(RenditionKind::Edited | RenditionKind::ProviderTransformed)
            );
            let incoming_orig_claimable = match &verified_orig_hash {
                Some(vh) => existing_allows_verified_orig && shard_claimable_by_existing(vh)?,
                None => existing_allows_verified_orig,
            };
            if incoming_orig_claimable {
                merge_digest_evidence(&mut existing.digests, &request.digests);
            } else {
                let mut sanitized = request.digests.clone();
                sanitized.original = None;
                merge_digest_evidence(&mut existing.digests, &sanitized);
            }

            let mut all_hashes: BTreeSet<String> = existing_shards.keys().cloned().collect();
            all_hashes.insert(matched_hash);
            for (_, h) in &alias_entries {
                if shard_claimable_by_existing(h)? {
                    all_hashes.insert(h.clone());
                }
            }
            if existing_allows_verified_orig
                && let Some(orig) = existing.digests.as_ref().and_then(|d| d.original.as_ref())
                && orig.trust == OriginalDigestTrust::JournalVerifiedOriginal
                && let Ok(vh) = verified_original_shard_hash(orig)
                && shard_claimable_by_existing(&vh)?
            {
                all_hashes.insert(vh);
            }

            // Strict write order: primary shards first, auxiliary indexes second.
            for h in &all_hashes {
                self.write_primary_shard_unlocked(h, &existing)?;
            }
            self.update_auxiliary_indexes_unlocked(&existing, &all_hashes)?;
            return Ok(Some(PhotoReceiptOutcome::LinkedExisting {
                match_kind,
                record: existing,
            }));
        }

        if !create_if_absent {
            return Ok(None);
        }

        // 4. Fresh receipt -> construct v2 record and write primary shards first.
        let coord = request.source_ref.coordinate.clone();
        let (source_sha256, source_bytes) =
            primary_payload_digest_for_record(&request.rendition, &request.digests);
        let record = PhotoReceiptRecord {
            schema: PHOTO_RECEIPT_SCHEMA_V2,
            day: coord.day.clone(),
            stream: coord.stream.clone(),
            segment: coord.segment.clone(),
            received_at: request.received_at.clone(),
            receipt_id: request.receipt_id.clone(),
            source_sha256,
            source_bytes,
            owner_suppressed: false,
            collection_hash: primary_opaque.collection_hash.clone(),
            rendition: Some(request.rendition.clone()),
            digests: Some(request.digests.clone()),
            source_refs: build_request_refs(&coord),
        };

        let mut all_hashes = BTreeSet::new();
        for (_, h) in &alias_entries {
            all_hashes.insert(h.clone());
        }
        if let Some(vh) = verified_orig_hash {
            all_hashes.insert(vh);
        }
        for h in &all_hashes {
            self.write_primary_shard_unlocked(h, &record)?;
        }
        self.update_auxiliary_indexes_unlocked(&record, &all_hashes)?;
        Ok(Some(PhotoReceiptOutcome::Recorded(record)))
    }
}

impl PhotoReceiptStore for JournalPhotoReceiptStore {
    fn lookup_photo_receipt(
        &self,
        lookup: &PhotoReceiptLookup,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<PhotoReceiptMatch, PhotoReceiptError> {
        for alias in &lookup.aliases {
            validate_alias_key(alias)?;
        }
        if let Some(orig) = &lookup.original_digest {
            orig.validate()
                .map_err(|e| PhotoReceiptError::InvalidInput(e.to_string()))?;
        }
        if let Some(prev) = lookup.preview_sha256.as_deref()
            && !is_sha256_hex(prev)
        {
            return Err(PhotoReceiptError::InvalidInput(
                "preview_sha256 must be 64 lowercase hexadecimal characters".to_owned(),
            ));
        }

        let Some(_lock) = self.lock_for_read_if_present()? else {
            return Ok(PhotoReceiptMatch::None);
        };

        // 1. Proven aliases: OwnerSuppressed takes precedence over Live across aliases and digests.
        let mut first_live_alias: Option<PhotoReceiptRecord> = None;
        for alias in &lookup.aliases {
            let hash = alias.alias_key_hash();
            if let Some(rec) = self.read_primary_shard_unlocked(&hash)? {
                if rec.owner_suppressed {
                    return Ok(PhotoReceiptMatch::OwnerSuppressed {
                        match_kind: ReceiptMatchKind::ProvenSourceAlias,
                        record: rec,
                    });
                }
                if first_live_alias.is_none() && pending_suppresses(&rec) {
                    first_live_alias = Some(rec);
                }
            }
        }
        if let Some(rec) = first_live_alias {
            return Ok(PhotoReceiptMatch::Live {
                match_kind: ReceiptMatchKind::ProvenSourceAlias,
                record: rec,
            });
        }

        // 2. Original digest (bidirectional trust enforcement).
        if let Some(orig) = &lookup.original_digest {
            let query_key = ReceiptQueryKey::OriginalDigest(orig.clone());
            if orig.trust == OriginalDigestTrust::JournalVerifiedOriginal {
                let vh = verified_original_shard_hash(orig)?;
                if let Some(rec) = self.read_primary_shard_unlocked(&vh)?
                    && rec.evaluate_suppression(&query_key)
                        == SuppressionDecision::AllowSuppression(
                            ReceiptMatchKind::JournalVerifiedOriginal,
                        )
                {
                    if rec.owner_suppressed {
                        return Ok(PhotoReceiptMatch::OwnerSuppressed {
                            match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                            record: rec,
                        });
                    }
                    if pending_suppresses(&rec) {
                        return Ok(PhotoReceiptMatch::Live {
                            match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
                            record: rec,
                        });
                    }
                }
            }
            if let Some(advisory) = Self::pick_preferred_candidate(
                self.advisory_candidates_unlocked(orig)?
                    .into_iter()
                    .map(|(_, r)| r)
                    .collect(),
                pending_suppresses,
            ) {
                return Ok(PhotoReceiptMatch::AdvisoryOriginalOverlap { record: advisory });
            }
        }

        // 3. Preview checksum (informational only; never suppresses).
        if let Some(prev) = lookup.preview_sha256.as_deref() {
            let prev_key = preview_index_hash(prev);
            if let Some(hashes) = self.read_index_unlocked(INDEX_KIND_PREV, &prev_key)? {
                let mut candidates = Vec::new();
                let mut seen = HashSet::new();
                for hash in hashes {
                    if !seen.insert(hash.clone()) {
                        continue;
                    }
                    if let Some(rec) = self.read_primary_shard_unlocked(&hash)?
                        && rec.effective_preview_sha256() == Some(prev)
                    {
                        candidates.push(rec);
                    }
                }
                if let Some(rec) = Self::pick_preferred_candidate(candidates, pending_suppresses) {
                    return Ok(PhotoReceiptMatch::UnresolvedPreviewOnly { record: rec });
                }
            }
        }

        Ok(PhotoReceiptMatch::None)
    }

    fn record_photo_receipt(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<PhotoReceiptOutcome, PhotoReceiptError> {
        self.record_or_link_photo_receipt(request, pending_suppresses, true, None)?
            .ok_or_else(|| {
                PhotoReceiptError::WriteFailed("fresh photo receipt creation returned none".into())
            })
    }

    fn link_existing_live_receipt(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
    ) -> Result<Option<PhotoReceiptOutcome>, PhotoReceiptError> {
        self.record_or_link_photo_receipt(request, pending_suppresses, false, None)
    }

    fn record_with_preview_check(
        &self,
        request: &PhotoReceiptRequest,
        pending_suppresses: &dyn Fn(&PhotoReceiptRecord) -> bool,
        check: &PreviewCheck<'_>,
    ) -> Result<PhotoReceiptOutcome, PhotoReceiptError> {
        self.record_or_link_photo_receipt(request, pending_suppresses, true, Some(check))?
            .ok_or_else(|| PhotoReceiptError::WriteFailed("missing recorded photo".into()))
    }

    fn attach_photo_alias(
        &self,
        existing: &ReceiptAliasKey,
        new_alias: &ReceiptAliasKey,
    ) -> Result<bool, PhotoReceiptError> {
        validate_alias_key(existing)?;
        validate_alias_key(new_alias)?;

        let _lock = self.lock_for_write()?;
        let existing_hash = existing.alias_key_hash();
        let Some(mut record) = self.read_primary_shard_unlocked(&existing_hash)? else {
            return Ok(false);
        };
        let coord = record.coordinate();
        let (existing_shards, _) =
            self.resolve_segment_shards_unlocked(&coord, record.source_refs.is_empty())?;
        record.schema = PHOTO_RECEIPT_SCHEMA_V2;
        for rec in existing_shards.values() {
            for r in &rec.source_refs {
                merge_opaque_source_ref(&mut record.source_refs, r.clone());
            }
        }
        merge_opaque_source_ref(
            &mut record.source_refs,
            OpaqueSourceRef {
                alias_namespace: existing.namespace().to_owned(),
                alias_hash: existing_hash.clone(),
                collection_hash: record.collection_hash.clone(),
                coordinate: coord.clone(),
                facet: None,
                linked_folder_event_hash: None,
            },
        );
        let new_hash = new_alias.alias_key_hash();
        merge_opaque_source_ref(
            &mut record.source_refs,
            OpaqueSourceRef {
                alias_namespace: new_alias.namespace().to_owned(),
                alias_hash: new_hash.clone(),
                collection_hash: record.collection_hash.clone(),
                coordinate: coord,
                facet: None,
                linked_folder_event_hash: None,
            },
        );

        let mut all_hashes: BTreeSet<String> = existing_shards.keys().cloned().collect();
        all_hashes.insert(existing_hash);
        all_hashes.insert(new_hash);
        for h in &all_hashes {
            self.write_primary_shard_unlocked(h, &record)?;
        }
        self.update_auxiliary_indexes_unlocked(&record, &all_hashes)?;
        Ok(true)
    }

    fn attach_source_ref(
        &self,
        existing: &ReceiptAliasKey,
        source_ref: &PhotoSourceRef,
    ) -> Result<bool, PhotoReceiptError> {
        validate_alias_key(existing)?;
        validate_alias_key(&source_ref.alias)?;
        validate_facet(source_ref.facet.as_deref())?;

        let _lock = self.lock_for_write()?;
        let existing_hash = existing.alias_key_hash();
        let Some(mut record) = self.read_primary_shard_unlocked(&existing_hash)? else {
            return Ok(false);
        };
        let coord = record.coordinate();
        let (existing_shards, _) =
            self.resolve_segment_shards_unlocked(&coord, record.source_refs.is_empty())?;
        record.schema = PHOTO_RECEIPT_SCHEMA_V2;
        for rec in existing_shards.values() {
            for r in &rec.source_refs {
                merge_opaque_source_ref(&mut record.source_refs, r.clone());
            }
        }
        let mut incoming_opaque = source_ref.to_opaque();
        incoming_opaque.coordinate = coord;
        if record.collection_hash.is_none() {
            record.collection_hash = incoming_opaque.collection_hash.clone();
        }
        let new_hash = incoming_opaque.alias_hash.clone();
        merge_opaque_source_ref(&mut record.source_refs, incoming_opaque);

        let mut all_hashes: BTreeSet<String> = existing_shards.keys().cloned().collect();
        all_hashes.insert(existing_hash);
        all_hashes.insert(new_hash);
        for h in &all_hashes {
            self.write_primary_shard_unlocked(h, &record)?;
        }
        self.update_auxiliary_indexes_unlocked(&record, &all_hashes)?;
        Ok(true)
    }

    fn mark_owner_suppressed(
        &self,
        target: &PhotoSuppressionTarget,
    ) -> Result<usize, PhotoReceiptError> {
        self.require_writable()?;
        let seed_hash = match target {
            PhotoSuppressionTarget::Alias(key) => {
                validate_alias_key(key)?;
                Some(key.alias_key_hash())
            }
            PhotoSuppressionTarget::VerifiedOriginal(orig) => {
                Some(verified_original_shard_hash(orig)?)
            }
            PhotoSuppressionTarget::Segment(coord) => {
                validate_coordinate(coord)?;
                None
            }
        };

        let Some(_lock) = self.lock_if_present()? else {
            return Ok(0);
        };

        let mut target_coords: BTreeSet<PhotoSegmentCoordinate> = BTreeSet::new();
        let mut seed_records: BTreeMap<String, PhotoReceiptRecord> = BTreeMap::new();
        let mut force_scan_coords: BTreeSet<PhotoSegmentCoordinate> = BTreeSet::new();

        match (target, seed_hash) {
            (PhotoSuppressionTarget::Segment(coord), None) => {
                target_coords.insert(coord.clone());
            }
            (_, Some(hash)) => {
                if let Some(rec) = self.read_primary_shard_unlocked(&hash)? {
                    let coord = rec.coordinate();
                    if rec.source_refs.is_empty() {
                        force_scan_coords.insert(coord.clone());
                    }
                    target_coords.insert(coord);
                    seed_records.insert(hash, rec);
                }
            }
            _ => {}
        }

        let mut updated = 0usize;
        for coord in target_coords {
            let force_scan = force_scan_coords.contains(&coord);
            let (mut shards, stale) = self.resolve_segment_shards_unlocked(&coord, force_scan)?;
            for (h, rec) in &seed_records {
                if rec.coordinate() == coord {
                    shards.entry(h.clone()).or_insert_with(|| rec.clone());
                }
            }
            let mut active_hashes = BTreeSet::new();
            for (hash, rec) in &mut shards {
                if rec.coordinate() != coord {
                    continue;
                }
                active_hashes.insert(hash.clone());
                rec.owner_suppressed = true;
                self.write_primary_shard_unlocked(hash, rec)?;
                updated += 1;
            }
            if !active_hashes.is_empty() || stale {
                let seg_key = segment_coord_hash(&coord);
                self.write_index_unlocked(INDEX_KIND_SEG, &seg_key, &active_hashes)?;
            }
        }
        Ok(updated)
    }
}

/// Helper re-exporting deterministic hex SHA-256 of raw UTF-8 text for callers
/// deriving opaque linkage values without copying hashing code.
#[must_use]
pub fn opaque_sha256_hex(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX_ORIG: &str = "1111111111111111111111111111111111111111111111111111111111111111";
    const HEX_REND: &str = "2222222222222222222222222222222222222222222222222222222222222222";
    const HEX_PREV: &str = "3333333333333333333333333333333333333333333333333333333333333333";

    fn sample_v2_record(
        alias: &ReceiptAliasKey,
        digests: DigestEvidence,
        rendition: RenditionIdentity,
    ) -> PhotoReceiptRecord {
        let src = PhotoSourceRef {
            alias: alias.clone(),
            collection: Some(PhotoCollectionRef::Folder {
                device_cid: "cid-linux-a".to_owned(),
                folder_id: "photos-1".to_owned(),
            }),
            coordinate: PhotoSegmentCoordinate {
                day: "20261207".to_owned(),
                stream: "photos".to_owned(),
                segment: "120000_01".to_owned(),
            },
            facet: Some("family".to_owned()),
            folder_event: Some(FolderEventLink {
                device_cid: "cid-linux-a".to_owned(),
                folder_id: "photos-1".to_owned(),
                relative_path: "2026/secret-trip/IMG_0001.JPG".to_owned(),
                event_day: "20261207".to_owned(),
                event_segment: "120000_00".to_owned(),
            }),
        };
        PhotoReceiptRecord {
            schema: PHOTO_RECEIPT_SCHEMA_V2,
            day: "20261207".to_owned(),
            stream: "photos".to_owned(),
            segment: "120000_01".to_owned(),
            received_at: "2026-12-07T12:00:00Z".to_owned(),
            receipt_id: Some("rcpt-01".to_owned()),
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: true,
            collection_hash: src.to_opaque().collection_hash,
            rendition: Some(rendition),
            digests: Some(digests),
            source_refs: vec![src.to_opaque()],
        }
    }

    #[test]
    fn alias_framing_prevents_delimiter_and_cross_inventory_collisions() {
        let a = ReceiptAliasKey::LibraryInventoryAsset {
            collection_id: "a:b".to_owned(),
            submitter_cid: "c".to_owned(),
            local_id: "d".to_owned(),
        };
        let b = ReceiptAliasKey::LibraryInventoryAsset {
            collection_id: "a".to_owned(),
            submitter_cid: "b:c".to_owned(),
            local_id: "d".to_owned(),
        };
        assert_ne!(a.alias_key_hash(), b.alias_key_hash());

        // Same local_id across two independent libraries stays strictly distinct.
        let lib1 = ReceiptAliasKey::LibraryInventoryAsset {
            collection_id: "apple-primary".to_owned(),
            submitter_cid: "cid-phone-a".to_owned(),
            local_id: "SHARED-LOCAL-42".to_owned(),
        };
        let lib2 = ReceiptAliasKey::LibraryInventoryAsset {
            collection_id: "android-cloud-b".to_owned(),
            submitter_cid: "cid-phone-a".to_owned(),
            local_id: "SHARED-LOCAL-42".to_owned(),
        };
        assert_ne!(lib1.alias_key_hash(), lib2.alias_key_hash());

        // Colon-bearing provider item IDs inside folders stay unambiguous.
        let f1 = ReceiptAliasKey::FolderItem {
            device_cid: "cid-a".to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "primary:DCIM/Camera/IMG_1.jpg".to_owned(),
        };
        let f2 = ReceiptAliasKey::FolderItem {
            device_cid: "cid-a:photos-1".to_owned(),
            folder_id: "primary".to_owned(),
            item_id: "DCIM/Camera/IMG_1.jpg".to_owned(),
        };
        assert_ne!(f1.alias_key_hash(), f2.alias_key_hash());

        // Revision-scoped folder/library keys stay distinct from base keys and
        // from concatenated delimiter strings in base item_id/local_id.
        let folder_base_at_rev = ReceiptAliasKey::FolderItem {
            device_cid: "cid-a".to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "same-file@rev:rev-crop".to_owned(),
        };
        let folder_rev_1 = ReceiptAliasKey::FolderItemRevision {
            device_cid: "cid-a".to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "same-file".to_owned(),
            revision: "rev-crop".to_owned(),
        };
        let folder_rev_2 = ReceiptAliasKey::FolderItemRevision {
            device_cid: "cid-a".to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "same-file".to_owned(),
            revision: "rev-bw".to_owned(),
        };
        assert_ne!(
            folder_base_at_rev.alias_key_hash(),
            folder_rev_1.alias_key_hash()
        );
        assert_ne!(folder_rev_1.alias_key_hash(), folder_rev_2.alias_key_hash());
        assert_eq!(folder_rev_1.namespace(), "folder_item_rev");

        let lib_rev_1 = ReceiptAliasKey::LibraryInventoryAssetRevision {
            collection_id: "apple-primary".to_owned(),
            submitter_cid: "cid-phone-a".to_owned(),
            local_id: "SHARED-LOCAL-42".to_owned(),
            revision: "rev-1".to_owned(),
        };
        assert_ne!(lib1.alias_key_hash(), lib_rev_1.alias_key_hash());
        assert_eq!(lib_rev_1.namespace(), "lib_asset_rev");

        // Legacy v1 compatibility keys match sha256("asset:" + id) and sha256("cloud:" + id).
        assert_eq!(
            ReceiptAliasKey::LegacyLibraryAsset {
                local_id: "abc-123".to_owned()
            }
            .alias_key_hash(),
            sha256_hex(b"asset:abc-123")
        );
        assert_eq!(
            ReceiptAliasKey::AppleCloud {
                cloud_id: "LOCALUUID:001:b3BhcXVl".to_owned()
            }
            .alias_key_hash(),
            sha256_hex(b"cloud:LOCALUUID:001:b3BhcXVl")
        );
    }

    #[test]
    fn legacy_v1_record_with_and_without_schema_and_unknown_fields_deserializes() {
        let without_schema = serde_json::json!({
            "day": "20261119",
            "stream": "photos",
            "segment": "120000_01",
            "received_at": "2026-11-19T12:00:00Z",
            "source_sha256": HEX_PREV,
            "source_bytes": 4200,
            "owner_suppressed": true,
            "future_additive_flag": "ignored"
        });
        let rec: PhotoReceiptRecord =
            serde_json::from_value(without_schema).expect("parse v1 without schema");
        assert_eq!(rec.schema, PHOTO_RECEIPT_SCHEMA_V1);
        assert_eq!(rec.effective_preview_sha256(), Some(HEX_PREV));
        assert_eq!(rec.verified_original_sha256(), None);
        assert!(rec.owner_suppressed);
    }

    #[test]
    fn suppression_requires_verified_original_in_both_directions() {
        let alias = ReceiptAliasKey::FolderItem {
            device_cid: "cid-linux-a".to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "item-1".to_owned(),
        };
        let verified_rec = sample_v2_record(
            &alias,
            DigestEvidence {
                original: Some(OriginalDigest {
                    sha256: HEX_ORIG.to_owned(),
                    bytes: Some(5000),
                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                }),
                rendition: Some(TypedDigest {
                    sha256: HEX_REND.to_owned(),
                    bytes: Some(4000),
                    trust: DigestTrust::JournalVerifiedRendition,
                }),
                preview: Some(TypedDigest {
                    sha256: HEX_PREV.to_owned(),
                    bytes: Some(500),
                    trust: DigestTrust::JournalVerifiedPreview,
                }),
                resolution_state: IdentityResolutionState::ResolvedByOriginal,
            },
            RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: Some("r1".to_owned()),
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
        );

        // Verified stored + verified query -> AllowSuppression.
        let verified_q = ReceiptQueryKey::OriginalDigest(OriginalDigest {
            sha256: HEX_ORIG.to_owned(),
            bytes: Some(5000),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        });
        assert_eq!(
            verified_rec.evaluate_suppression(&verified_q),
            SuppressionDecision::AllowSuppression(ReceiptMatchKind::JournalVerifiedOriginal)
        );
        assert!(
            verified_rec
                .evaluate_suppression(&verified_q)
                .allows_suppression()
        );

        // Verified stored + sender-reported query -> AdvisoryOnly (must NOT suppress).
        let sender_q = ReceiptQueryKey::OriginalDigest(OriginalDigest {
            sha256: HEX_ORIG.to_owned(),
            bytes: Some(5000),
            trust: OriginalDigestTrust::SenderReportedOriginal,
        });
        assert_eq!(
            verified_rec.evaluate_suppression(&sender_q),
            SuppressionDecision::AdvisoryOnly(ReceiptMatchKind::SenderReportedOriginalAdvisory)
        );
        assert!(
            !verified_rec
                .evaluate_suppression(&sender_q)
                .allows_suppression()
        );

        // Proven alias -> AllowSuppression; unrelated alias -> NoCrossSourceSuppression.
        assert_eq!(
            verified_rec.evaluate_suppression(&ReceiptQueryKey::ProvenAlias(alias.clone())),
            SuppressionDecision::AllowSuppression(ReceiptMatchKind::ProvenSourceAlias)
        );
        let other_alias = ReceiptAliasKey::FolderItem {
            device_cid: "cid-linux-b".to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "item-1".to_owned(),
        };
        assert_eq!(
            verified_rec.evaluate_suppression(&ReceiptQueryKey::ProvenAlias(other_alias)),
            SuppressionDecision::NoCrossSourceSuppression
        );

        // Rendition and preview checksums never suppress cross-source.
        assert_eq!(
            verified_rec.evaluate_suppression(&ReceiptQueryKey::RenditionPayloadDigest {
                sha256: HEX_REND.to_owned(),
                rendition_kind: RenditionKind::Edited,
            }),
            SuppressionDecision::NoCrossSourceSuppression
        );
        assert_eq!(
            verified_rec.evaluate_suppression(&ReceiptQueryKey::PreviewChecksum {
                sha256: HEX_PREV.to_owned(),
            }),
            SuppressionDecision::NoCrossSourceSuppression
        );

        // Sender-reported stored + verified query -> AdvisoryOnly (reverse direction!).
        let sender_rec = sample_v2_record(
            &alias,
            DigestEvidence {
                original: Some(OriginalDigest {
                    sha256: HEX_ORIG.to_owned(),
                    bytes: Some(5000),
                    trust: OriginalDigestTrust::SenderReportedOriginal,
                }),
                rendition: None,
                preview: Some(TypedDigest {
                    sha256: HEX_PREV.to_owned(),
                    bytes: Some(500),
                    trust: DigestTrust::JournalVerifiedPreview,
                }),
                resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
            },
            RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
        );
        assert_eq!(
            sender_rec.evaluate_suppression(&verified_q),
            SuppressionDecision::AdvisoryOnly(ReceiptMatchKind::SenderReportedOriginalAdvisory)
        );
        assert!(
            !sender_rec
                .evaluate_suppression(&verified_q)
                .allows_suppression()
        );

        // Provider-transformed payload with absent original never promotes or suppresses.
        let transformed_rec = sample_v2_record(
            &alias,
            DigestEvidence {
                original: None,
                rendition: Some(TypedDigest {
                    sha256: HEX_REND.to_owned(),
                    bytes: Some(3200),
                    trust: DigestTrust::JournalVerifiedTransformedPayload,
                }),
                preview: None,
                resolution_state: IdentityResolutionState::UnresolvedTransformedPayload,
            },
            RenditionIdentity {
                rendition_kind: RenditionKind::ProviderTransformed,
                revision: Some("p1".to_owned()),
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: Some("provider_transcoded_jpeg".to_owned()),
            },
        );
        assert_eq!(transformed_rec.verified_original_sha256(), None);
        assert_eq!(
            transformed_rec.evaluate_suppression(&ReceiptQueryKey::RenditionPayloadDigest {
                sha256: HEX_REND.to_owned(),
                rendition_kind: RenditionKind::ProviderTransformed,
            }),
            SuppressionDecision::NoCrossSourceSuppression
        );
        assert_eq!(
            transformed_rec.evaluate_suppression(&ReceiptQueryKey::OriginalDigest(
                OriginalDigest {
                    sha256: HEX_REND.to_owned(),
                    bytes: Some(3200),
                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                }
            )),
            SuppressionDecision::NoCrossSourceSuppression
        );

        // Verified shard hash helper rejects sender-reported digests.
        assert!(
            verified_original_shard_hash(&OriginalDigest {
                sha256: HEX_ORIG.to_owned(),
                bytes: None,
                trust: OriginalDigestTrust::SenderReportedOriginal,
            })
            .is_err()
        );
        assert!(
            verified_original_shard_hash(&OriginalDigest {
                sha256: HEX_ORIG.to_owned(),
                bytes: None,
                trust: OriginalDigestTrust::JournalVerifiedOriginal,
            })
            .is_ok()
        );
    }

    #[test]
    fn serialized_receipt_record_contains_no_cleartext_paths_or_filenames() {
        let alias = ReceiptAliasKey::FolderItem {
            device_cid: "cid-linux-a".to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "2026/secret-trip/IMG_0001.JPG".to_owned(),
        };
        let rec = sample_v2_record(
            &alias,
            DigestEvidence {
                original: None,
                rendition: None,
                preview: Some(TypedDigest {
                    sha256: HEX_PREV.to_owned(),
                    bytes: Some(500),
                    trust: DigestTrust::JournalVerifiedPreview,
                }),
                resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
            },
            RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
        );
        let json = serde_json::to_string(&rec).expect("serialize receipt");
        assert!(!json.contains("secret-trip"));
        assert!(!json.contains("IMG_0001"));
        assert!(!json.contains("relative_path"));
        assert!(!json.contains("original_filename"));
    }

    #[test]
    fn published_photo_collection_fixtures_round_trip_receipts_and_joins() {
        use std::collections::{BTreeMap, BTreeSet};

        use solstone_core_format::photo_collection::SourceAlias;

        let raw = include_str!(
            "../../../../docs/openapi/client-ingest-contract/fixtures/photo-collections.json"
        );
        let fixtures: serde_json::Value =
            serde_json::from_str(raw).expect("parse published photo-collections fixture");

        // Legacy v1 receipts (with and without explicit "schema").
        let with_schema: PhotoReceiptRecord =
            serde_json::from_value(fixtures["legacy_v1_receipts"]["with_schema"].clone())
                .expect("parse legacy with_schema");
        assert_eq!(with_schema.schema, PHOTO_RECEIPT_SCHEMA_V1);
        assert!(!with_schema.owner_suppressed);
        assert_eq!(with_schema.verified_original_sha256(), None);
        assert!(with_schema.effective_preview_sha256().is_some());

        let without_schema: PhotoReceiptRecord =
            serde_json::from_value(fixtures["legacy_v1_receipts"]["without_schema"].clone())
                .expect("parse legacy without_schema");
        assert_eq!(without_schema.schema, PHOTO_RECEIPT_SCHEMA_V1);
        assert!(without_schema.owner_suppressed);
        assert_eq!(without_schema.verified_original_sha256(), None);
        assert!(without_schema.effective_preview_sha256().is_some());

        // Map every published SourceAlias to a ReceiptAliasKey and assert zero hash collisions.
        let mut keys: BTreeMap<String, ReceiptAliasKey> = BTreeMap::new();
        let mut hashes: BTreeSet<String> = BTreeSet::new();
        for (name, val) in fixtures["source_aliases"]
            .as_object()
            .expect("source_aliases")
        {
            let sa: SourceAlias = serde_json::from_value(val.clone()).expect("SourceAlias");
            let rk = match sa {
                SourceAlias::LibraryAsset {
                    collection_id,
                    submitter_cid,
                    local_id,
                } => ReceiptAliasKey::LibraryInventoryAsset {
                    collection_id,
                    submitter_cid,
                    local_id,
                },
                SourceAlias::AppleCloud { cloud_id } => ReceiptAliasKey::AppleCloud { cloud_id },
                SourceAlias::FolderItem {
                    device_cid,
                    folder_id,
                    item_id,
                } => ReceiptAliasKey::FolderItem {
                    device_cid,
                    folder_id,
                    item_id,
                },
                SourceAlias::ImportRecord {
                    import_id,
                    member_path,
                } => ReceiptAliasKey::ImportRecord {
                    import_id,
                    member_path,
                },
            };
            assert!(
                hashes.insert(rk.alias_key_hash()),
                "alias hash collision on {name}"
            );
            keys.insert(name.clone(), rk);
        }

        // Verify all join expectations (two independent libraries, two folders,
        // same-name folder on second device, shared library asset via cloud_id,
        // opaque non-iCloud IDs, verified original, and provider-transformed payload).
        for row in fixtures["join_expectations"]
            .as_array()
            .expect("join_expectations")
        {
            let id = row["id"].as_str().expect("id");
            let left = &keys[row["left"].as_str().expect("left")];
            let right = &keys[row["right"].as_str().expect("right")];
            let want_join = row["expected_join"].as_bool().expect("expected_join");

            // Local/inventory alias keys themselves remain isolated.
            assert_ne!(
                left.alias_key_hash(),
                right.alias_key_hash(),
                "{id}: inventory keys must stay isolated"
            );

            let mut digests = DigestEvidence {
                original: None,
                rendition: None,
                preview: Some(TypedDigest {
                    sha256: HEX_PREV.to_owned(),
                    bytes: Some(500),
                    trust: DigestTrust::JournalVerifiedPreview,
                }),
                resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
            };
            if let Some(orig) = row["verified_original_sha256"].as_str() {
                digests.original = Some(OriginalDigest {
                    sha256: orig.to_owned(),
                    bytes: Some(4096),
                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                });
                digests.resolution_state = IdentityResolutionState::ResolvedByOriginal;
            }
            if let Some(xform) = row
                .get("transformed_payload_sha256")
                .and_then(serde_json::Value::as_str)
            {
                digests.preview = None;
                digests.rendition = Some(TypedDigest {
                    sha256: xform.to_owned(),
                    bytes: Some(1800),
                    trust: DigestTrust::JournalVerifiedTransformedPayload,
                });
                digests.resolution_state = IdentityResolutionState::UnresolvedTransformedPayload;
            }
            let mut rec = sample_v2_record(
                left,
                digests,
                RenditionIdentity {
                    rendition_kind: RenditionKind::Original,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
            );
            if let Some(cloud_name) = row["shared_cloud_alias"].as_str() {
                let cloud_key = &keys[cloud_name];
                rec.source_refs.push(OpaqueSourceRef {
                    alias_namespace: cloud_key.namespace().to_owned(),
                    alias_hash: cloud_key.alias_key_hash(),
                    collection_hash: None,
                    coordinate: rec.coordinate(),
                    facet: None,
                    linked_folder_event_hash: None,
                });
            }

            let joined_via_alias = rec
                .evaluate_suppression(&ReceiptQueryKey::ProvenAlias(right.clone()))
                .allows_suppression();
            let joined_via_cloud = row["shared_cloud_alias"].as_str().is_some_and(|name| {
                rec.evaluate_suppression(&ReceiptQueryKey::ProvenAlias(keys[name].clone()))
                    .allows_suppression()
            });
            let joined_via_orig = row["verified_original_sha256"].as_str().is_some_and(|hex| {
                rec.evaluate_suppression(&ReceiptQueryKey::OriginalDigest(OriginalDigest {
                    sha256: hex.to_owned(),
                    bytes: Some(4096),
                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                }))
                .allows_suppression()
            });
            let joined_via_xform = row
                .get("transformed_payload_sha256")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|hex| {
                    rec.evaluate_suppression(&ReceiptQueryKey::RenditionPayloadDigest {
                        sha256: hex.to_owned(),
                        rendition_kind: RenditionKind::ProviderTransformed,
                    })
                    .allows_suppression()
                        || rec
                            .evaluate_suppression(&ReceiptQueryKey::OriginalDigest(
                                OriginalDigest {
                                    sha256: hex.to_owned(),
                                    bytes: Some(1800),
                                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                                },
                            ))
                            .allows_suppression()
                });
            assert!(
                !joined_via_xform,
                "{id}: transformed payload must never join"
            );
            assert_eq!(
                joined_via_alias || joined_via_cloud || joined_via_orig,
                want_join,
                "{id}"
            );
        }

        // Verify full published bidirectional suppression matrix.
        let alias = keys["folder_a1_reused_local_id"].clone();
        for row in fixtures["suppression_matrix"]
            .as_array()
            .expect("suppression_matrix")
        {
            let id = row["id"].as_str().expect("id");
            let want_allow = row["expected_allows_suppression"].as_bool().expect("bool");
            let query_kind = row["query_kind"].as_str().expect("query_kind");
            let digests = match row["stored_trust"].as_str() {
                Some("journal_verified_original") => DigestEvidence {
                    original: Some(OriginalDigest {
                        sha256: HEX_ORIG.to_owned(),
                        bytes: Some(100),
                        trust: OriginalDigestTrust::JournalVerifiedOriginal,
                    }),
                    rendition: None,
                    preview: None,
                    resolution_state: IdentityResolutionState::ResolvedByOriginal,
                },
                Some("sender_reported_original") => DigestEvidence {
                    original: Some(OriginalDigest {
                        sha256: HEX_ORIG.to_owned(),
                        bytes: Some(100),
                        trust: OriginalDigestTrust::SenderReportedOriginal,
                    }),
                    rendition: None,
                    preview: Some(TypedDigest {
                        sha256: HEX_PREV.to_owned(),
                        bytes: Some(10),
                        trust: DigestTrust::JournalVerifiedPreview,
                    }),
                    resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                },
                Some("journal_verified_rendition") => DigestEvidence {
                    original: None,
                    rendition: Some(TypedDigest {
                        sha256: HEX_REND.to_owned(),
                        bytes: Some(90),
                        trust: DigestTrust::JournalVerifiedRendition,
                    }),
                    preview: None,
                    resolution_state: IdentityResolutionState::ResolvedBySourceAlias,
                },
                Some("journal_verified_transformed_payload") => DigestEvidence {
                    original: None,
                    rendition: Some(TypedDigest {
                        sha256: HEX_REND.to_owned(),
                        bytes: Some(80),
                        trust: DigestTrust::JournalVerifiedTransformedPayload,
                    }),
                    preview: None,
                    resolution_state: IdentityResolutionState::UnresolvedTransformedPayload,
                },
                _ => DigestEvidence {
                    original: None,
                    rendition: None,
                    preview: Some(TypedDigest {
                        sha256: HEX_PREV.to_owned(),
                        bytes: Some(10),
                        trust: DigestTrust::JournalVerifiedPreview,
                    }),
                    resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                },
            };
            let rec = sample_v2_record(
                &alias,
                digests,
                RenditionIdentity {
                    rendition_kind: RenditionKind::Original,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
            );
            let query = match query_kind {
                "original_digest" => {
                    let trust = match row["query_trust"].as_str().expect("query_trust") {
                        "journal_verified_original" => OriginalDigestTrust::JournalVerifiedOriginal,
                        _ => OriginalDigestTrust::SenderReportedOriginal,
                    };
                    ReceiptQueryKey::OriginalDigest(OriginalDigest {
                        sha256: HEX_ORIG.to_owned(),
                        bytes: Some(100),
                        trust,
                    })
                }
                "rendition_payload_digest" => ReceiptQueryKey::RenditionPayloadDigest {
                    sha256: HEX_REND.to_owned(),
                    rendition_kind: if row["query_trust"] == "journal_verified_transformed_payload"
                    {
                        RenditionKind::ProviderTransformed
                    } else {
                        RenditionKind::Edited
                    },
                },
                "preview_checksum" => ReceiptQueryKey::PreviewChecksum {
                    sha256: HEX_PREV.to_owned(),
                },
                "proven_alias" => ReceiptQueryKey::ProvenAlias(alias.clone()),
                other => panic!("unexpected query_kind {other}"),
            };
            let decision = rec.evaluate_suppression(&query);
            assert_eq!(decision.allows_suppression(), want_allow, "{id}");
        }
    }

    const PUBLISHED_FIXTURES: &str = include_str!(
        "../../../../docs/openapi/client-ingest-contract/fixtures/photo-collections.json"
    );
    const FILE_MODE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };

    struct TempJournal {
        root: PathBuf,
    }

    impl TempJournal {
        fn new(tag: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let id = SEQ.fetch_add(1, Ordering::Relaxed);
            let root = std::env::temp_dir().join(format!(
                "solstone-photo-receipt-{tag}-{}-{id}",
                std::process::id()
            ));
            create_directory_with_mode(&root, 0o700).expect("create temp journal");
            Self { root }
        }

        fn path(&self) -> &Path {
            &self.root
        }
    }

    impl Drop for TempJournal {
        #[allow(clippy::disallowed_methods)]
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn folder_alias(folder_id: &str, item_id: &str) -> ReceiptAliasKey {
        ReceiptAliasKey::FolderItem {
            device_cid: "cid-test".to_owned(),
            folder_id: folder_id.to_owned(),
            item_id: item_id.to_owned(),
        }
    }

    fn make_req(
        alias: ReceiptAliasKey,
        collection: Option<PhotoCollectionRef>,
        coord: PhotoSegmentCoordinate,
        digests: DigestEvidence,
        rendition: RenditionIdentity,
    ) -> PhotoReceiptRequest {
        PhotoReceiptRequest {
            source_ref: PhotoSourceRef {
                alias,
                collection,
                coordinate: coord,
                facet: None,
                folder_event: None,
            },
            additional_aliases: Vec::new(),
            received_at: "2026-12-07T18:00:00Z".to_owned(),
            receipt_id: Some("rcpt-test-1".to_owned()),
            rendition,
            digests,
        }
    }

    fn test_coord(day: &str, stream: &str, seg: &str) -> PhotoSegmentCoordinate {
        PhotoSegmentCoordinate {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: seg.to_owned(),
        }
    }

    #[test]
    fn journal_store_enforces_published_suppression_matrix_bidirectionally_on_disk() {
        let fixtures: serde_json::Value =
            serde_json::from_str(PUBLISHED_FIXTURES).expect("parse published fixtures");
        let rows = fixtures["suppression_matrix"]
            .as_array()
            .expect("suppression_matrix");

        for row in rows {
            let id = row["id"].as_str().expect("id");
            let want_allow = row["expected_allows_suppression"].as_bool().expect("bool");
            let query_kind = row["query_kind"].as_str().expect("query_kind");
            let stored_trust = row["stored_trust"].as_str().unwrap_or("");
            let tmp = TempJournal::new("matrix");
            let store = JournalPhotoReceiptStore::new(tmp.path());

            let stored_alias = folder_alias("folder-a", &format!("cand-{id}"));
            let other_alias = folder_alias("folder-b", &format!("other-{id}"));
            let (digests, rendition) = match stored_trust {
                "journal_verified_original" => (
                    DigestEvidence {
                        original: Some(OriginalDigest {
                            sha256: HEX_ORIG.to_owned(),
                            bytes: Some(4096),
                            trust: OriginalDigestTrust::JournalVerifiedOriginal,
                        }),
                        rendition: None,
                        preview: None,
                        resolution_state: IdentityResolutionState::ResolvedByOriginal,
                    },
                    RenditionIdentity {
                        rendition_kind: RenditionKind::Original,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                ),
                "sender_reported_original" => (
                    DigestEvidence {
                        original: Some(OriginalDigest {
                            sha256: HEX_ORIG.to_owned(),
                            bytes: Some(4096),
                            trust: OriginalDigestTrust::SenderReportedOriginal,
                        }),
                        rendition: None,
                        preview: Some(TypedDigest {
                            sha256: HEX_PREV.to_owned(),
                            bytes: Some(512),
                            trust: DigestTrust::JournalVerifiedPreview,
                        }),
                        resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                    },
                    RenditionIdentity {
                        rendition_kind: RenditionKind::Preview,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                ),
                "journal_verified_rendition" => (
                    DigestEvidence {
                        original: None,
                        rendition: Some(TypedDigest {
                            sha256: HEX_REND.to_owned(),
                            bytes: Some(2048),
                            trust: DigestTrust::JournalVerifiedRendition,
                        }),
                        preview: None,
                        resolution_state: IdentityResolutionState::ResolvedBySourceAlias,
                    },
                    RenditionIdentity {
                        rendition_kind: RenditionKind::Edited,
                        revision: Some("rev-1".to_owned()),
                        edit_id: Some("edit-1".to_owned()),
                        parent_original_sha256: Some(HEX_ORIG.to_owned()),
                        transform_reason: None,
                    },
                ),
                "journal_verified_transformed_payload" => (
                    DigestEvidence {
                        original: None,
                        rendition: Some(TypedDigest {
                            sha256: HEX_REND.to_owned(),
                            bytes: Some(1800),
                            trust: DigestTrust::JournalVerifiedTransformedPayload,
                        }),
                        preview: None,
                        resolution_state: IdentityResolutionState::UnresolvedTransformedPayload,
                    },
                    RenditionIdentity {
                        rendition_kind: RenditionKind::ProviderTransformed,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: Some("provider_export".to_owned()),
                    },
                ),
                _ => (
                    DigestEvidence {
                        original: None,
                        rendition: None,
                        preview: Some(TypedDigest {
                            sha256: HEX_PREV.to_owned(),
                            bytes: Some(512),
                            trust: DigestTrust::JournalVerifiedPreview,
                        }),
                        resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                    },
                    RenditionIdentity {
                        rendition_kind: RenditionKind::Preview,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                ),
            };
            let coord = test_coord("20261207", "photos", "120000_0");
            let req = make_req(
                stored_alias.clone(),
                None,
                coord.clone(),
                digests,
                rendition,
            );
            let outcome = store
                .record_photo_receipt(&req, &|_| true)
                .expect("record receipt");
            assert!(matches!(outcome, PhotoReceiptOutcome::Recorded(_)), "{id}");
            let suppressed = store
                .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord))
                .expect("mark suppressed");
            assert!(suppressed >= 1, "{id}");

            let lookup = match query_kind {
                "proven_alias" => PhotoReceiptLookup {
                    aliases: vec![stored_alias.clone()],
                    original_digest: None,
                    preview_sha256: None,
                },
                "original_digest" => {
                    let trust = match row["query_trust"].as_str().expect("query_trust") {
                        "journal_verified_original" => OriginalDigestTrust::JournalVerifiedOriginal,
                        _ => OriginalDigestTrust::SenderReportedOriginal,
                    };
                    PhotoReceiptLookup {
                        aliases: vec![other_alias.clone()],
                        original_digest: Some(OriginalDigest {
                            sha256: HEX_ORIG.to_owned(),
                            bytes: Some(4096),
                            trust,
                        }),
                        preview_sha256: None,
                    }
                }
                "preview_checksum" => PhotoReceiptLookup {
                    aliases: vec![other_alias.clone()],
                    original_digest: None,
                    preview_sha256: Some(HEX_PREV.to_owned()),
                },
                "rendition_payload_digest" => PhotoReceiptLookup {
                    aliases: vec![other_alias.clone()],
                    original_digest: Some(OriginalDigest {
                        sha256: HEX_REND.to_owned(),
                        bytes: Some(2048),
                        trust: OriginalDigestTrust::JournalVerifiedOriginal,
                    }),
                    preview_sha256: None,
                },
                other => panic!("unexpected query_kind {other}"),
            };

            let found = store
                .lookup_photo_receipt(&lookup, &|_| false)
                .expect("lookup");
            let is_suppressed = matches!(found, PhotoReceiptMatch::OwnerSuppressed { .. });
            assert_eq!(
                is_suppressed, want_allow,
                "on-disk matrix mismatch for {id}: found={found:?}"
            );
        }
    }

    #[test]
    fn journal_store_pending_suppresses_consistent_at_lookup_and_record() {
        let tmp = TempJournal::new("pending-pred");
        let store = JournalPhotoReceiptStore::new(tmp.path());
        let orig = OriginalDigest {
            sha256: HEX_ORIG.to_owned(),
            bytes: Some(4096),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        };
        let digests = DigestEvidence {
            original: Some(orig.clone()),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        let rendition = RenditionIdentity {
            rendition_kind: RenditionKind::Original,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        };
        let a1 = folder_alias("folder-a", "c1");
        let a2 = folder_alias("folder-b", "c2");
        let coord1 = test_coord("20261207", "photos", "100000_0");
        let coord2 = test_coord("20261207", "photos", "100100_0");

        let req1 = make_req(a1, None, coord1.clone(), digests.clone(), rendition.clone());
        assert!(matches!(
            store.record_photo_receipt(&req1, &|_| true).unwrap(),
            PhotoReceiptOutcome::Recorded(_)
        ));

        let lookup = PhotoReceiptLookup {
            aliases: vec![a2.clone()],
            original_digest: Some(orig),
            preview_sha256: None,
        };
        // Live predicate true => lookup returns Live AND record links existing.
        assert!(matches!(
            store.lookup_photo_receipt(&lookup, &|_| true).unwrap(),
            PhotoReceiptMatch::Live { record, .. } if record.coordinate() == coord1
        ));
        let req2 = make_req(
            a2.clone(),
            None,
            coord2.clone(),
            digests.clone(),
            rendition.clone(),
        );
        assert!(matches!(
            store.record_photo_receipt(&req2, &|_| true).unwrap(),
            PhotoReceiptOutcome::LinkedExisting { record, .. } if record.coordinate() == coord1
        ));

        // Live predicate false (e.g. segment settled LeftOut) => lookup returns None
        // AND record replaces the non-live shard with coord2 cleanly.
        assert!(matches!(
            store.lookup_photo_receipt(&lookup, &|_| false).unwrap(),
            PhotoReceiptMatch::None
        ));
        let a3 = folder_alias("folder-c", "c3");
        let req3 = make_req(a3, None, coord2.clone(), digests, rendition);
        assert!(matches!(
            store.record_photo_receipt(&req3, &|_| false).unwrap(),
            PhotoReceiptOutcome::Recorded(record) if record.coordinate() == coord2
        ));
    }

    #[test]
    fn journal_store_rejects_invalid_rendition_digests_and_untrusted_suppression() {
        let tmp = TempJournal::new("invalid-inputs");
        let store = JournalPhotoReceiptStore::new(tmp.path());
        let alias = folder_alias("folder-a", "c-bad");
        let bad_digests = DigestEvidence {
            original: Some(OriginalDigest {
                sha256: HEX_ORIG.to_owned(),
                bytes: Some(1234),
                trust: OriginalDigestTrust::JournalVerifiedOriginal,
            }),
            rendition: Some(TypedDigest {
                sha256: HEX_REND.to_owned(),
                bytes: Some(900),
                trust: DigestTrust::JournalVerifiedRendition,
            }),
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        for rendition in [
            RenditionIdentity {
                rendition_kind: RenditionKind::Edited,
                revision: Some("r1".to_owned()),
                edit_id: Some("e1".to_owned()),
                parent_original_sha256: Some(HEX_ORIG.to_owned()),
                transform_reason: None,
            },
            RenditionIdentity {
                rendition_kind: RenditionKind::ProviderTransformed,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: Some("export".to_owned()),
            },
        ] {
            let req = make_req(
                alias.clone(),
                None,
                test_coord("20261207", "photos", "110000_0"),
                bad_digests.clone(),
                rendition,
            );
            let err = store.record_photo_receipt(&req, &|_| true).unwrap_err();
            assert!(
                matches!(err, PhotoReceiptError::InvalidInput(_)),
                "expected InvalidInput, got {err:?}"
            );
        }

        let err = store
            .mark_owner_suppressed(&PhotoSuppressionTarget::VerifiedOriginal(OriginalDigest {
                sha256: HEX_ORIG.to_owned(),
                bytes: Some(1234),
                trust: OriginalDigestTrust::SenderReportedOriginal,
            }))
            .unwrap_err();
        assert!(
            matches!(err, PhotoReceiptError::UntrustedDigest(_)),
            "expected UntrustedDigest, got {err:?}"
        );
    }

    #[test]
    fn journal_store_legacy_v1_read_upgrade_and_transitive_suppression() {
        let tmp = TempJournal::new("legacy-v1");
        let store = JournalPhotoReceiptStore::new(tmp.path());
        let asset_key = ReceiptAliasKey::LegacyLibraryAsset {
            local_id: "ASSET-V1-1".to_owned(),
        };
        let cloud_key = ReceiptAliasKey::AppleCloud {
            cloud_id: "CLOUD-V1-1".to_owned(),
        };
        let asset_hash = asset_key.alias_key_hash();
        let cloud_hash = cloud_key.alias_key_hash();

        // Write pre-upgrade v1 shards with no "schema" on asset, schema=1 + unknown
        // field on cloud, and NO idx/seg/ directory at all.
        let recv_dir = tmp.path().join("config/photos/received");
        for (hash, body) in [
            (
                &asset_hash,
                serde_json::json!({
                    "day": "20261201",
                    "stream": "photos",
                    "segment": "090000_0",
                    "received_at": "2026-12-01T09:00:00Z",
                    "receipt_id": "rcpt-v1",
                    "source_sha256": HEX_PREV,
                    "source_bytes": 512,
                    "owner_suppressed": false
                }),
            ),
            (
                &cloud_hash,
                serde_json::json!({
                    "schema": 1,
                    "day": "20261201",
                    "stream": "photos",
                    "segment": "090000_0",
                    "received_at": "2026-12-01T09:00:00Z",
                    "receipt_id": "rcpt-v1",
                    "source_sha256": HEX_PREV,
                    "source_bytes": 512,
                    "owner_suppressed": false,
                    "future_unknown_field": {"keep": true}
                }),
            ),
        ] {
            let bucket = recv_dir.join(&hash[..2]);
            create_directory_with_mode(&bucket, 0o700).unwrap();
            atomic_replace(
                bucket.join(format!("{hash}.json")),
                &serde_json::to_vec(&body).unwrap(),
                FILE_MODE,
            )
            .unwrap();
        }

        // Both v1 aliases read cleanly.
        assert!(store.lookup_raw_alias(&asset_key).unwrap().is_some());
        assert!(store.lookup_raw_alias(&cloud_key).unwrap().is_some());

        // Suppressing via asset alias transitively suppresses the cloud shard too!
        let n = store
            .mark_owner_suppressed(&PhotoSuppressionTarget::Alias(asset_key.clone()))
            .unwrap();
        assert_eq!(
            n, 2,
            "must transitively suppress both asset and cloud shards"
        );
        assert!(
            store
                .lookup_raw_alias(&asset_key)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );
        assert!(
            store
                .lookup_raw_alias(&cloud_key)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );

        // Recovery clears both.
        let coord = test_coord("20261201", "photos", "090000_0");
        let cleared = store
            .clear_owner_suppressed_for_recovered_segment(&coord)
            .unwrap();
        assert_eq!(cleared, 2);
        assert!(
            !store
                .lookup_raw_alias(&asset_key)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );
        assert!(
            !store
                .lookup_raw_alias(&cloud_key)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );
    }

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn journal_store_missing_idx_seg_fallback_and_idx_adv_live_priority() {
        let tmp = TempJournal::new("idx-fallback");
        let store = JournalPhotoReceiptStore::new(tmp.path());

        let preview_digests = DigestEvidence {
            original: Some(OriginalDigest {
                sha256: HEX_ORIG.to_owned(),
                bytes: Some(4096),
                trust: OriginalDigestTrust::SenderReportedOriginal,
            }),
            rendition: None,
            preview: Some(TypedDigest {
                sha256: HEX_PREV.to_owned(),
                bytes: Some(512),
                trust: DigestTrust::JournalVerifiedPreview,
            }),
            resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
        };
        let preview_rend = RenditionIdentity {
            rendition_kind: RenditionKind::Preview,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        };

        let a1 = folder_alias("folder-1", "c1");
        let a2 = folder_alias("folder-2", "c2");
        let c1 = test_coord("20261207", "photos", "130000_0");
        let c2 = test_coord("20261207", "photos", "130100_0");

        store
            .record_photo_receipt(
                &make_req(
                    a1.clone(),
                    None,
                    c1.clone(),
                    preview_digests.clone(),
                    preview_rend.clone(),
                ),
                &|_| true,
            )
            .unwrap();
        store
            .record_photo_receipt(
                &make_req(a2.clone(), None, c2.clone(), preview_digests, preview_rend),
                &|_| true,
            )
            .unwrap();

        // Simulate crash between primary shard write and idx/seg/ write for c1.
        let seg_key = segment_coord_hash(&c1);
        let idx_seg_file = tmp
            .path()
            .join("config/photos/received/idx/seg")
            .join(&seg_key[..2])
            .join(format!("{seg_key}.json"));
        assert!(idx_seg_file.is_file());
        std::fs::remove_file(&idx_seg_file).unwrap();

        // Segment suppression still finds c1 via fallback scan and heals idx/seg/.
        assert_eq!(
            store
                .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(c1.clone()))
                .unwrap(),
            1
        );
        assert!(
            store
                .lookup_raw_alias(&a1)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );
        assert!(
            !store
                .lookup_raw_alias(&a2)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );

        // Now idx/adv/ holds suppressed c1 AND live c2: lookup with verified original
        // must skip suppressed c1 and return AdvisoryOriginalOverlap for live c2!
        let found = store
            .lookup_photo_receipt(
                &PhotoReceiptLookup {
                    aliases: vec![ReceiptAliasKey::ImportRecord {
                        import_id: "imp-1".to_owned(),
                        member_path: "photo.jpg".to_owned(),
                    }],
                    original_digest: Some(OriginalDigest {
                        sha256: HEX_ORIG.to_owned(),
                        bytes: Some(4096),
                        trust: OriginalDigestTrust::JournalVerifiedOriginal,
                    }),
                    preview_sha256: None,
                },
                &|_| true,
            )
            .unwrap();
        match found {
            PhotoReceiptMatch::AdvisoryOriginalOverlap { record } => {
                assert_eq!(record.coordinate(), c2);
                assert!(!record.owner_suppressed);
            }
            other => panic!("expected AdvisoryOriginalOverlap for live c2, got {other:?}"),
        }

        // Remove idx/seg/ for c1 again and verify recovery also falls back cleanly.
        let _ = std::fs::remove_file(&idx_seg_file);
        assert_eq!(
            store
                .clear_owner_suppressed_for_recovered_segment(&c1)
                .unwrap(),
            1
        );
        assert!(
            !store
                .lookup_raw_alias(&a1)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );
    }

    #[test]
    fn journal_store_attach_source_ref_and_privacy_scan() {
        let tmp = TempJournal::new("attach-privacy");
        let store = JournalPhotoReceiptStore::new(tmp.path());
        let collection = PhotoCollectionRef::Folder {
            device_cid: "cid-linux".to_owned(),
            folder_id: "folder-secret-trips".to_owned(),
        };
        let alias = ReceiptAliasKey::FolderItem {
            device_cid: "cid-linux".to_owned(),
            folder_id: "folder-secret-trips".to_owned(),
            item_id: "secret/beach/IMG_9999.JPG".to_owned(),
        };
        let coord = test_coord("20261207", "photos", "140000_0");
        let req = make_req(
            alias.clone(),
            Some(collection.clone()),
            coord.clone(),
            DigestEvidence {
                original: Some(OriginalDigest {
                    sha256: HEX_ORIG.to_owned(),
                    bytes: Some(4096),
                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                }),
                rendition: None,
                preview: None,
                resolution_state: IdentityResolutionState::ResolvedByOriginal,
            },
            RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
        );
        store.record_photo_receipt(&req, &|_| true).unwrap();

        let attached = store
            .attach_source_ref(
                &alias,
                &PhotoSourceRef {
                    alias: alias.clone(),
                    collection: Some(collection),
                    coordinate: coord,
                    facet: Some("personal".to_owned()),
                    folder_event: Some(FolderEventLink {
                        device_cid: "cid-linux".to_owned(),
                        folder_id: "folder-secret-trips".to_owned(),
                        relative_path: "Vacation/secret_beach.jpg".to_owned(),
                        event_day: "20261207".to_owned(),
                        event_segment: "140000_0".to_owned(),
                    }),
                },
            )
            .unwrap();
        assert!(attached);
        let updated = store.lookup_raw_alias(&alias).unwrap().expect("attached");
        let sr = updated
            .source_refs
            .iter()
            .find(|r| r.alias_hash == alias.alias_key_hash())
            .expect("source ref");
        assert_eq!(sr.facet.as_deref(), Some("personal"));
        assert!(sr.linked_folder_event_hash.is_some());

        // Recursive disk scan of every file under config/photos/received/.
        let mut stack = vec![tmp.path().join("config/photos/received")];
        let mut files_checked = 0usize;
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    files_checked += 1;
                    let bytes = std::fs::read(&path).unwrap();
                    assert!(
                        !bytes.starts_with(b"\xff\xd8\xff") && !bytes.starts_with(b"\x89PNG"),
                        "raw pixels leaked into {}",
                        path.display()
                    );
                    let text = String::from_utf8_lossy(&bytes);
                    for forbidden in [
                        "secret_beach",
                        "IMG_9999",
                        "Vacation",
                        "folder-secret-trips",
                        "mac-studio",
                        "relative_path",
                        "original_filename",
                        "latitude",
                        "longitude",
                    ] {
                        assert!(
                            !text.contains(forbidden),
                            "forbidden string {forbidden:?} found in {}",
                            path.display()
                        );
                    }
                }
            }
        }
        assert!(files_checked >= 3, "expected primary + index files on disk");
    }

    #[test]
    fn journal_store_fails_closed_on_corrupt_ledger() {
        let alias = folder_alias("f1", "c1");
        let coord = test_coord("20261207", "photos", "150000_0");
        let req = make_req(
            alias.clone(),
            None,
            coord.clone(),
            DigestEvidence {
                original: Some(OriginalDigest {
                    sha256: HEX_ORIG.to_owned(),
                    bytes: Some(100),
                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                }),
                rendition: None,
                preview: None,
                resolution_state: IdentityResolutionState::ResolvedByOriginal,
            },
            RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
        );
        let lookup = PhotoReceiptLookup {
            aliases: vec![alias.clone()],
            original_digest: Some(OriginalDigest {
                sha256: HEX_ORIG.to_owned(),
                bytes: Some(100),
                trust: OriginalDigestTrust::JournalVerifiedOriginal,
            }),
            preview_sha256: None,
        };

        // Case 1: regular file blocking config/photos/received.
        {
            let tmp = TempJournal::new("corrupt-root");
            create_directory_with_mode(&tmp.path().join("config/photos"), 0o700).unwrap();
            atomic_replace(
                tmp.path().join("config/photos/received"),
                b"not-a-dir",
                FILE_MODE,
            )
            .unwrap();
            let store = JournalPhotoReceiptStore::new(tmp.path());
            assert!(matches!(
                store.lookup_photo_receipt(&lookup, &|_| true),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
            assert!(matches!(
                store.record_photo_receipt(&req, &|_| true),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
            assert!(matches!(
                store.attach_source_ref(&alias, &req.source_ref),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
            assert!(matches!(
                store.mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord.clone())),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
        }

        // Case 2: malformed primary shard JSON.
        {
            let tmp = TempJournal::new("corrupt-shard");
            let hash = alias.alias_key_hash();
            let bucket = tmp.path().join("config/photos/received").join(&hash[..2]);
            create_directory_with_mode(&bucket, 0o700).unwrap();
            atomic_replace(bucket.join(format!("{hash}.json")), b"{broken", FILE_MODE).unwrap();
            let store = JournalPhotoReceiptStore::new(tmp.path());
            assert!(matches!(
                store.lookup_photo_receipt(&lookup, &|_| true),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
            assert!(matches!(
                store.record_photo_receipt(&req, &|_| true),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
            assert!(matches!(
                store.attach_source_ref(&alias, &req.source_ref),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
            assert!(matches!(
                store.mark_owner_suppressed(&PhotoSuppressionTarget::Alias(alias.clone())),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
        }

        // Case 3: malformed idx/seg/ JSON.
        {
            let tmp = TempJournal::new("corrupt-idx");
            let seg_key = segment_coord_hash(&coord);
            let bucket = tmp
                .path()
                .join("config/photos/received/idx/seg")
                .join(&seg_key[..2]);
            create_directory_with_mode(&bucket, 0o700).unwrap();
            atomic_replace(
                bucket.join(format!("{seg_key}.json")),
                b"{broken",
                FILE_MODE,
            )
            .unwrap();
            let store = JournalPhotoReceiptStore::new(tmp.path());
            assert!(matches!(
                store.mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord.clone())),
                Err(PhotoReceiptError::LedgerUnavailable(_))
            ));
        }
    }

    #[test]
    fn journal_store_concurrent_record_barrier_yields_single_winner_and_all_refs() {
        use std::sync::{Arc, Barrier};
        let tmp = TempJournal::new("barrier");
        let root = Arc::new(tmp.path().to_path_buf());
        let threads = 6usize;
        let barrier = Arc::new(Barrier::new(threads));

        let mut handles = Vec::new();
        for idx in 0..threads {
            let root = Arc::clone(&root);
            let barrier = Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                let store = JournalPhotoReceiptStore::new(root.as_path());
                let alias = match idx % 3 {
                    0 => folder_alias(&format!("folder-{idx}"), &format!("cand-{idx}")),
                    1 => ReceiptAliasKey::LibraryInventoryAsset {
                        collection_id: format!("lib-{idx}"),
                        submitter_cid: format!("cid-{idx}"),
                        local_id: format!("loc-{idx}"),
                    },
                    _ => ReceiptAliasKey::ImportRecord {
                        import_id: format!("imp-{idx}"),
                        member_path: format!("p{idx}.jpg"),
                    },
                };
                let req = make_req(
                    alias,
                    None,
                    test_coord("20261207", "photos", &format!("16000{idx}_0")),
                    DigestEvidence {
                        original: Some(OriginalDigest {
                            sha256: HEX_ORIG.to_owned(),
                            bytes: Some(8192),
                            trust: OriginalDigestTrust::JournalVerifiedOriginal,
                        }),
                        rendition: None,
                        preview: None,
                        resolution_state: IdentityResolutionState::ResolvedByOriginal,
                    },
                    RenditionIdentity {
                        rendition_kind: RenditionKind::Original,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                );
                barrier.wait();
                store.record_photo_receipt(&req, &|_| true).unwrap()
            }));
        }

        let mut recorded = 0usize;
        let mut linked = 0usize;
        let mut winner_coord = None;
        for h in handles {
            match h.join().unwrap() {
                PhotoReceiptOutcome::Recorded(rec) => {
                    recorded += 1;
                    winner_coord = Some(rec.coordinate());
                }
                PhotoReceiptOutcome::LinkedExisting { record, .. } => {
                    linked += 1;
                    if let Some(ref w) = winner_coord {
                        assert_eq!(record.coordinate(), *w);
                    }
                }
                other => panic!("unexpected outcome: {other:?}"),
            }
        }
        assert_eq!(recorded, 1);
        assert_eq!(linked, threads - 1);

        let store = JournalPhotoReceiptStore::new(tmp.path());
        let winner = winner_coord.expect("winner");
        let records = store.lookup_segment_receipts(&winner).unwrap();
        let orig_rec = records
            .iter()
            .find(|r| r.verified_original_sha256() == Some(HEX_ORIG))
            .expect("verified original shard");
        assert_eq!(
            orig_rec.source_refs.len(),
            threads,
            "all {threads} concurrent source refs must be preserved"
        );
    }

    #[test]
    fn journal_store_explicit_reimport_preserves_old_suppression_and_survives_delayed_old_erase() {
        let tmp = TempJournal::new("reimport-erase");
        let store = JournalPhotoReceiptStore::new(tmp.path());
        let orig = OriginalDigest {
            sha256: HEX_ORIG.to_owned(),
            bytes: Some(4096),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        };
        let digests = DigestEvidence {
            original: Some(orig.clone()),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        let rendition = RenditionIdentity {
            rendition_kind: RenditionKind::Original,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        };

        let folder_a = folder_alias("folder-a", "c-a");
        let folder_b = folder_alias("folder-b", "c-b");
        let imp_alias = ReceiptAliasKey::ImportRecord {
            import_id: "imp-reimport".to_owned(),
            member_path: "reimported.jpg".to_owned(),
        };
        let s1 = test_coord("20261207", "photos", "170000_0");
        let s2 = test_coord("20261207", "import.image", "170500_0");

        // 1. Folder A lands S1, then owner trashes S1.
        store
            .record_photo_receipt(
                &make_req(
                    folder_a.clone(),
                    None,
                    s1.clone(),
                    digests.clone(),
                    rendition.clone(),
                ),
                &|_| true,
            )
            .unwrap();
        store
            .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(s1.clone()))
            .unwrap();

        // 2. Owner explicitly re-imports into S2 while S1 is still in Trash.
        let rec_s2 = store
            .explicit_reimport_record(&make_req(
                imp_alias.clone(),
                None,
                s2.clone(),
                digests,
                rendition,
            ))
            .unwrap();
        assert_eq!(rec_s2.coordinate(), s2);
        assert!(!rec_s2.owner_suppressed);

        // 3. Folder A's old alias STILL takes precedence and stays OwnerSuppressed!
        assert!(matches!(
            store
                .lookup_photo_receipt(
                    &PhotoReceiptLookup {
                        aliases: vec![folder_a.clone()],
                        original_digest: Some(orig.clone()),
                        preview_sha256: None,
                    },
                    &|_| true,
                )
                .unwrap(),
            PhotoReceiptMatch::OwnerSuppressed { .. }
        ));

        // 4. Folder B (fresh source) matches S2 Live (no duplicate!).
        assert!(matches!(
            store
                .lookup_photo_receipt(
                    &PhotoReceiptLookup {
                        aliases: vec![folder_b.clone()],
                        original_digest: Some(orig.clone()),
                        preview_sha256: None,
                    },
                    &|_| true,
                )
                .unwrap(),
            PhotoReceiptMatch::Live { record, .. } if record.coordinate() == s2
        ));

        // 5. Delayed permanent erase of old S1 must NOT suppress S2 or orig_sha256!
        store
            .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(s1))
            .unwrap();
        assert!(
            store
                .lookup_raw_alias(&folder_a)
                .unwrap()
                .unwrap()
                .owner_suppressed
        );
        assert!(matches!(
            store
                .lookup_photo_receipt(
                    &PhotoReceiptLookup {
                        aliases: vec![folder_b],
                        original_digest: Some(orig),
                        preview_sha256: None,
                    },
                    &|_| true,
                )
                .unwrap(),
            PhotoReceiptMatch::Live { record, .. } if record.coordinate() == s2
        ));
    }

    #[test]
    fn link_existing_live_receipt_returns_none_without_writing_when_match_settled_left_out() {
        let tmp = TempJournal::new("link-existing-leftout");
        let store = JournalPhotoReceiptStore::new(tmp.path());
        let orig = OriginalDigest {
            sha256: HEX_ORIG.to_owned(),
            bytes: Some(4096),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        };
        let digests = DigestEvidence {
            original: Some(orig),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        let rendition = RenditionIdentity {
            rendition_kind: RenditionKind::Original,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        };
        let folder_a = folder_alias("folder-a", "c-a");
        let folder_b = folder_alias("folder-b", "c-b");
        let s1 = test_coord("20261207", "photos", "180000_0");

        store
            .record_photo_receipt(
                &make_req(
                    folder_a,
                    None,
                    s1.clone(),
                    digests.clone(),
                    rendition.clone(),
                ),
                &|_| true,
            )
            .unwrap();

        let link_req = make_req(folder_b.clone(), None, s1.clone(), digests, rendition);
        // Simulate concurrent LeftOut settlement (pending_suppresses returns false).
        let none_outcome = store
            .link_existing_live_receipt(&link_req, &|_| false)
            .unwrap();
        assert!(none_outcome.is_none());
        assert!(store.lookup_raw_alias(&folder_b).unwrap().is_none());

        // When still live, link_existing_live_receipt links cleanly onto s1.
        let linked = store
            .link_existing_live_receipt(&link_req, &|_| true)
            .unwrap();
        assert!(matches!(
            linked,
            Some(PhotoReceiptOutcome::LinkedExisting { record, .. }) if record.coordinate() == s1
        ));
        assert!(store.lookup_raw_alias(&folder_b).unwrap().is_some());
    }

    #[test]
    fn linked_existing_preserves_other_live_original_shard_and_blocks_edited_original_upgrade() {
        let tmp = TempJournal::new("link-guard-orig");
        let store = JournalPhotoReceiptStore::new(tmp.path());
        let h1 = OriginalDigest {
            sha256: HEX_ORIG.to_owned(),
            bytes: Some(1000),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        };
        let h2 = OriginalDigest {
            sha256: HEX_PREV.to_owned(),
            bytes: Some(2000),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        };
        let h3_hex = "c".repeat(64);
        let h3 = OriginalDigest {
            sha256: h3_hex,
            bytes: Some(3000),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        };
        let orig_rendition = RenditionIdentity {
            rendition_kind: RenditionKind::Original,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        };
        let edited_rendition = RenditionIdentity {
            rendition_kind: RenditionKind::Edited,
            revision: Some("edit-1".to_owned()),
            edit_id: Some("e1".to_owned()),
            parent_original_sha256: Some(HEX_ORIG.to_owned()),
            transform_reason: None,
        };

        let alias_a = folder_alias("folder-a", "item-a");
        let alias_b = folder_alias("folder-b", "item-b");
        let alias_e = folder_alias("folder-e", "item-e");
        let c1 = test_coord("20261207", "photos", "190000_0");
        let c2 = test_coord("20261207", "photos", "190100_0");
        let c3 = test_coord("20261207", "photos", "190200_0");

        let d1 = DigestEvidence {
            original: Some(h1.clone()),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        let d2 = DigestEvidence {
            original: Some(h2.clone()),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        let d3 = DigestEvidence {
            original: Some(h3.clone()),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        let d_edited = DigestEvidence {
            original: None,
            rendition: Some(TypedDigest {
                sha256: HEX_REND.to_owned(),
                bytes: Some(1500),
                trust: DigestTrust::JournalVerifiedRendition,
            }),
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedBySourceAlias,
        };

        store
            .record_photo_receipt(
                &make_req(
                    alias_a.clone(),
                    None,
                    c1.clone(),
                    d1,
                    orig_rendition.clone(),
                ),
                &|_| true,
            )
            .unwrap();
        store
            .record_photo_receipt(
                &make_req(
                    alias_b,
                    None,
                    c2.clone(),
                    d2.clone(),
                    orig_rendition.clone(),
                ),
                &|_| true,
            )
            .unwrap();
        store
            .record_photo_receipt(
                &make_req(
                    alias_e.clone(),
                    None,
                    c3.clone(),
                    d_edited,
                    edited_rendition,
                ),
                &|_| true,
            )
            .unwrap();

        // A: Arriving with alias_a (c1) + verified original h2 (owned by live c2)
        // must link onto c1 WITHOUT clobbering c2's orig_sha256:h2 shard.
        let out_a = store
            .record_photo_receipt(
                &make_req(alias_a, None, c1.clone(), d2, orig_rendition.clone()),
                &|_| true,
            )
            .unwrap();
        assert!(matches!(
            out_a,
            PhotoReceiptOutcome::LinkedExisting { record, .. }
                if record.coordinate() == c1 && record.verified_original_sha256() == Some(h1.sha256.as_str())
        ));
        assert!(matches!(
            store
                .lookup_photo_receipt(
                    &PhotoReceiptLookup {
                        aliases: Vec::new(),
                        original_digest: Some(h2),
                        preview_sha256: None,
                    },
                    &|_| true,
                )
                .unwrap(),
            PhotoReceiptMatch::Live { record, .. } if record.coordinate() == c2
        ));

        // B: Arriving with alias_e (Edited c3) + verified original h3 must NOT
        // attach JournalVerifiedOriginal onto c3 or create an orig_sha256:h3 shard.
        let out_e = store
            .record_photo_receipt(
                &make_req(alias_e, None, c3.clone(), d3, orig_rendition),
                &|_| true,
            )
            .unwrap();
        assert!(matches!(
            out_e,
            PhotoReceiptOutcome::LinkedExisting { record, .. }
                if record.coordinate() == c3 && record.verified_original_sha256().is_none()
        ));
        assert!(matches!(
            store
                .lookup_photo_receipt(
                    &PhotoReceiptLookup {
                        aliases: Vec::new(),
                        original_digest: Some(h3.clone()),
                        preview_sha256: None,
                    },
                    &|_| true,
                )
                .unwrap(),
            PhotoReceiptMatch::None
        ));
        let imp_ref = PhotoSourceRef {
            alias: ReceiptAliasKey::ImportRecord {
                import_id: "imp-edited".to_owned(),
                member_path: "edited.jpg".to_owned(),
            },
            collection: None,
            coordinate: c3.clone(),
            facet: None,
            folder_event: None,
        };
        assert!(
            store
                .upgrade_receipt_with_verified_original(&c3, &h3, &imp_ref, "2026-12-07T19:05:00Z")
                .unwrap()
                .is_none()
        );
    }
}
