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

use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_format::photo_collection::is_sha256_hex;
pub use solstone_core_format::photo_collection::{
    DigestEvidence, DigestTrust, IdentityResolutionState, OriginalDigest, OriginalDigestTrust,
    PhotoCollectionRef, PhotoSegmentCoordinate, RenditionIdentity, RenditionKind,
};

/// Legacy single-library receipt schema version (`config/photos/received/`).
pub const PHOTO_RECEIPT_SCHEMA_V1: u32 = 1;

/// Extended collection-aware receipt schema version (additive over v1).
pub const PHOTO_RECEIPT_SCHEMA_V2: u32 = 2;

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
    /// Shared opaque Apple cloud identifier (`sha256("cloud:" + cloud_id)`).
    /// Matches legacy v1 `id_hash("cloud", cloud_id)`.
    AppleCloud { cloud_id: String },
    /// Inventory-scoped watched-folder item key (`(device_cid, folder_id, item_id)`).
    FolderItem {
        device_cid: String,
        folder_id: String,
        item_id: String,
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
            Self::AppleCloud { .. } => "cloud",
            Self::FolderItem { .. } => "folder_item",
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

    /// Attach a newly learned proven alias (for example a later-discovered cloud
    /// identifier) to an existing receipt.
    fn attach_photo_alias(
        &self,
        existing: &ReceiptAliasKey,
        new_alias: &ReceiptAliasKey,
    ) -> Result<bool, PhotoReceiptError>;

    /// Mark every receipt matching `target` as owner-suppressed so future scans
    /// across any source sharing a proven alias or verified original do not
    /// re-request it.
    fn mark_owner_suppressed(
        &self,
        target: &PhotoSuppressionTarget,
    ) -> Result<usize, PhotoReceiptError>;
}

/// Helper re-exporting deterministic hex SHA-256 of raw UTF-8 text for callers
/// deriving opaque linkage values without copying hashing code.
#[must_use]
pub fn opaque_sha256_hex(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}

#[cfg(test)]
mod tests {
    use solstone_core_format::photo_collection::TypedDigest;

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
}
