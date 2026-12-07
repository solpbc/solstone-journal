// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Callable wire-contract types for shared photo collections (libraries and
//! watched folders).
//!
//! These structures back the machine-readable definitions and shared synthetic
//! fixtures in `client_ingest_authority.json` and the generated bundle under
//! `docs/openapi/client-ingest-contract/`.
//!
//! Key invariants enforced here:
//! - Inventory ownership (`(collection, submitter_cid)`) is separate from
//!   cross-device asset identity (`cloud_id` or journal-verified original digest).
//! - Provider cloud identifiers (such as `PHCloudIdentifier`) are opaque strings
//!   and are never split or parsed.
//! - Original byte digests, edited rendition digests, provider-transformed
//!   payload checksums, and delivered preview checksums carry explicit trust
//!   levels. Only [`DigestTrust::JournalVerifiedOriginal`] may extend trash
//!   suppression across sources.
//! - A metadata activity acknowledgment ([`MetadataAck`]) never releases pending
//!   pixel work (`releases_pending_pixels` is strictly `false` at deserialize
//!   time).

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

pub use crate::folder::{FOLDER_CAPABILITY, is_sha256_hex, is_valid_folder_id};

/// Version of the shared photo-collection contract schema family.
pub const PHOTO_COLLECTION_CONTRACT_VERSION: u32 = 1;

/// Default collection identifier for the existing primary Apple photo library.
pub const DEFAULT_APPLE_LIBRARY_COLLECTION_ID: &str = "photos_library";

/// Provider identifier for Apple PhotoKit libraries.
pub const APPLE_PHOTOKIT_PROVIDER: &str = "apple_photokit";

/// Active capability advertised when the linked-device photo library ingest
/// endpoint is served.
pub const PHOTOS_LIBRARY_INGEST_CAPABILITY: &str = "photos_library_ingest";

/// Reserved capability identifier for watched-folder photo selection & copy
/// delivery. Not advertised in `/api/system/status` until the folder photo
/// delivery endpoints exist.
pub const FOLDER_PHOTOS_CAPABILITY: &str = "folder_photos";

/// Reserved capability identifier for macOS PhotoKit library submission. Not
/// advertised in `/api/system/status` until macOS library admission is active.
pub const PHOTOS_LIBRARY_MAC_CAPABILITY: &str = "photos_library_mac";

/// Default maximum long edge (in pixels) for `preview_512` copy delivery.
pub const PREVIEW_512_MAX_EDGE: u32 = 512;

/// Maximum byte size (2 MiB) for a `preview_512` delivery upload.
pub const PREVIEW_512_MAX_BYTES: u64 = 2 * 1024 * 1024;

/// Maximum byte size (64 MiB) for an `original` delivery upload, matching the
/// per-part linked-device ingest limit.
pub const ORIGINAL_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// Maximum length in bytes of a `collection_id` or `provider` slug.
pub const MAX_COLLECTION_SLUG_BYTES: usize = 64;

/// Contract validation error returned by `.validate()` helpers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotoContractError(pub String);

impl fmt::Display for PhotoContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PhotoContractError {}

/// Whether `slug` is a valid non-empty lowercase identifier (`[a-z0-9][a-z0-9_-]*`).
#[must_use]
pub fn is_valid_collection_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_COLLECTION_SLUG_BYTES
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_')
}

fn require_non_empty(value: &str, field: &str) -> Result<(), PhotoContractError> {
    if value.trim().is_empty() {
        Err(PhotoContractError(format!("{field} must not be empty")))
    } else {
        Ok(())
    }
}

fn require_sha256(value: &str, field: &str) -> Result<(), PhotoContractError> {
    if is_sha256_hex(value) {
        Ok(())
    } else {
        Err(PhotoContractError(format!(
            "{field} must be 64 lowercase hexadecimal characters"
        )))
    }
}

/// Top-level kind of photo collection.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhotoCollectionKind {
    Library,
    Folder,
}

/// Stable identifier of one photo collection in the journal.
///
/// Independent libraries carry distinct `collection_id` (and `provider`) values,
/// while each watched folder is scoped to its `(device_cid, folder_id)` pair.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PhotoCollectionRef {
    Library {
        collection_id: String,
        provider: String,
    },
    Folder {
        device_cid: String,
        folder_id: String,
    },
}

impl PhotoCollectionRef {
    /// Return the default primary Apple PhotoKit library reference.
    #[must_use]
    pub fn default_apple_library() -> Self {
        Self::Library {
            collection_id: DEFAULT_APPLE_LIBRARY_COLLECTION_ID.to_owned(),
            provider: APPLE_PHOTOKIT_PROVIDER.to_owned(),
        }
    }

    /// Collection kind tag.
    #[must_use]
    pub const fn kind(&self) -> PhotoCollectionKind {
        match self {
            Self::Library { .. } => PhotoCollectionKind::Library,
            Self::Folder { .. } => PhotoCollectionKind::Folder,
        }
    }

    /// Validate identifier fields.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        match self {
            Self::Library {
                collection_id,
                provider,
            } => {
                if !is_valid_collection_slug(collection_id) {
                    return Err(PhotoContractError(format!(
                        "invalid library collection_id: {collection_id}"
                    )));
                }
                if !is_valid_collection_slug(provider) {
                    return Err(PhotoContractError(format!(
                        "invalid library provider: {provider}"
                    )));
                }
                Ok(())
            }
            Self::Folder {
                device_cid,
                folder_id,
            } => {
                require_non_empty(device_cid, "device_cid")?;
                if !is_valid_folder_id(folder_id) {
                    return Err(PhotoContractError(format!(
                        "invalid folder_id: {folder_id}"
                    )));
                }
                Ok(())
            }
        }
    }
}

/// How scan inventories are isolated between submitters of a collection.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryIsolation {
    /// Each submitter maintains its own device-local inventory inside a shared
    /// library collection; deletion by one submitter never removes another
    /// submitter's local scan rows.
    PerDeviceScanSharedCollection,
    /// A watched folder's scan inventory belongs solely to `(device_cid, folder_id)`.
    DeviceFolderScoped,
}

/// Binding of a scan inventory to its collection and mTLS-authenticated
/// submitter device. At HTTP boundaries `submitter_cid` (and `device_cid` for
/// folders) is bound from the caller's client certificate, never trusted from
/// an unverified body field.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct InventoryOwner {
    pub collection: PhotoCollectionRef,
    pub submitter_cid: String,
    pub isolation: InventoryIsolation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl InventoryOwner {
    /// Validate that collection identity, submitter binding, and isolation mode match.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        self.collection.validate()?;
        require_non_empty(&self.submitter_cid, "submitter_cid")?;
        match &self.collection {
            PhotoCollectionRef::Library { .. } => {
                if self.isolation != InventoryIsolation::PerDeviceScanSharedCollection {
                    return Err(PhotoContractError(
                        "library inventory must use per_device_scan_shared_collection isolation"
                            .to_owned(),
                    ));
                }
            }
            PhotoCollectionRef::Folder { device_cid, .. } => {
                if self.isolation != InventoryIsolation::DeviceFolderScoped {
                    return Err(PhotoContractError(
                        "folder inventory must use device_folder_scoped isolation".to_owned(),
                    ));
                }
                if self.submitter_cid != *device_cid {
                    return Err(PhotoContractError(
                        "folder inventory submitter_cid must equal collection device_cid"
                            .to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Source-side alias identifying an asset within its owning scope.
///
/// Reusing the same `local_id` across distinct `collection_id` or `submitter_cid`
/// values yields distinct [`SourceAlias::LibraryAsset`] keys. Provider cloud
/// identifiers are opaque strings and are never split or parsed.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceAlias {
    LibraryAsset {
        collection_id: String,
        submitter_cid: String,
        local_id: String,
    },
    AppleCloud {
        /// Opaque provider cloud identifier (never split on `:` or parsed).
        cloud_id: String,
    },
    FolderItem {
        device_cid: String,
        folder_id: String,
        item_id: String,
    },
    ImportRecord {
        import_id: String,
        member_path: String,
    },
}

impl SourceAlias {
    /// Validate non-empty scoped alias fields.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        match self {
            Self::LibraryAsset {
                collection_id,
                submitter_cid,
                local_id,
            } => {
                if !is_valid_collection_slug(collection_id) {
                    return Err(PhotoContractError(format!(
                        "invalid library collection_id: {collection_id}"
                    )));
                }
                require_non_empty(submitter_cid, "submitter_cid")?;
                require_non_empty(local_id, "local_id")
            }
            Self::AppleCloud { cloud_id } => require_non_empty(cloud_id, "cloud_id"),
            Self::FolderItem {
                device_cid,
                folder_id,
                item_id,
            } => {
                require_non_empty(device_cid, "device_cid")?;
                if !is_valid_folder_id(folder_id) {
                    return Err(PhotoContractError(format!(
                        "invalid folder_id: {folder_id}"
                    )));
                }
                require_non_empty(item_id, "item_id")
            }
            Self::ImportRecord {
                import_id,
                member_path,
            } => {
                require_non_empty(import_id, "import_id")?;
                require_non_empty(member_path, "member_path")
            }
        }
    }
}

/// Kind of image bytes carried or described by a photo rendition.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RenditionKind {
    /// Unmodified camera/source original bytes.
    Original,
    /// Owner-edited rendition distinct from its parent original.
    Edited,
    /// Bytes transcoded, resized, or metadata-stripped by a platform/cloud
    /// provider where the untouched original digest is absent.
    ProviderTransformed,
    /// Reduced preview copy delivered for selection/reading (e.g. `preview_512`).
    Preview,
}

/// Identity of a delivered or described photo rendition.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
pub struct RenditionIdentity {
    pub rendition_kind: RenditionKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_original_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform_reason: Option<String>,
}

impl RenditionIdentity {
    /// Validate optional digest and reason fields.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        if let Some(parent) = self.parent_original_sha256.as_deref() {
            require_sha256(parent, "parent_original_sha256")?;
        }
        if let Some(reason) = self.transform_reason.as_deref() {
            require_non_empty(reason, "transform_reason")?;
        }
        Ok(())
    }
}

/// Provenance and verification strength of a SHA-256 digest.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DigestTrust {
    /// Computed by the journal over received original bytes.
    JournalVerifiedOriginal,
    /// Reported by the sender during scan/upload without journal verification
    /// of the original bytes. Advisory only; never extends cross-source trash
    /// suppression.
    SenderReportedOriginal,
    /// Computed by the journal over received edited rendition bytes.
    JournalVerifiedRendition,
    /// Computed by the journal over received provider-transformed payload bytes.
    /// Never promotes to exact original identity or cross-source suppression.
    JournalVerifiedTransformedPayload,
    /// Computed by the journal over a delivered reduced preview copy.
    JournalVerifiedPreview,
}

impl DigestTrust {
    /// Whether a match on a digest with this trust level may extend owner trash
    /// suppression across distinct sources or collections.
    #[must_use]
    pub const fn may_extend_cross_source_suppression(self) -> bool {
        matches!(self, Self::JournalVerifiedOriginal)
    }
}

/// Restricted trust levels valid for [`OriginalDigest`].
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginalDigestTrust {
    JournalVerifiedOriginal,
    SenderReportedOriginal,
}

impl OriginalDigestTrust {
    /// Convert to the general [`DigestTrust`] enum.
    #[must_use]
    pub const fn to_digest_trust(self) -> DigestTrust {
        match self {
            Self::JournalVerifiedOriginal => DigestTrust::JournalVerifiedOriginal,
            Self::SenderReportedOriginal => DigestTrust::SenderReportedOriginal,
        }
    }

    /// Whether this original digest may extend cross-source trash suppression.
    #[must_use]
    pub const fn may_extend_cross_source_suppression(self) -> bool {
        matches!(self, Self::JournalVerifiedOriginal)
    }
}

/// Digest of a source original file with explicit verification trust.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
pub struct OriginalDigest {
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    pub trust: OriginalDigestTrust,
}

impl OriginalDigest {
    /// Validate SHA-256 encoding.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        require_sha256(&self.sha256, "original.sha256")
    }
}

/// Digest of a delivered rendition, transformed payload, or preview copy.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
pub struct TypedDigest {
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    pub trust: DigestTrust,
}

impl TypedDigest {
    /// Validate SHA-256 encoding.
    pub fn validate(&self, field: &str) -> Result<(), PhotoContractError> {
        require_sha256(&self.sha256, field)
    }
}

/// Resolution state of cross-source asset identity for a received photo copy.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityResolutionState {
    /// Exact original bytes were verified by the journal.
    ResolvedByOriginal,
    /// Matched via a proven source-scoped alias or shared opaque cloud ID.
    ResolvedBySourceAlias,
    /// Only a reduced preview checksum is known; remains unresolved for exact
    /// cross-source original matching.
    UnresolvedPreviewOnly,
    /// Only a provider-transformed payload checksum is known (`original` is
    /// absent or unverified); must never be promoted to exact original identity.
    UnresolvedTransformedPayload,
}

/// Combined digest evidence attached to a photo receipt or acknowledgment.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
pub struct DigestEvidence {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<OriginalDigest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rendition: Option<TypedDigest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<TypedDigest>,
    pub resolution_state: IdentityResolutionState,
}

impl DigestEvidence {
    /// Validate SHA-256 syntax, per-slot trust restrictions, and resolution-state
    /// truthfulness.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        if let Some(orig) = &self.original {
            orig.validate()?;
        }
        if let Some(rend) = &self.rendition {
            rend.validate("rendition.sha256")?;
            if !matches!(
                rend.trust,
                DigestTrust::JournalVerifiedRendition
                    | DigestTrust::JournalVerifiedTransformedPayload
            ) {
                return Err(PhotoContractError(
                    "rendition digest trust must be journal_verified_rendition or journal_verified_transformed_payload"
                        .to_owned(),
                ));
            }
        }
        if let Some(prev) = &self.preview {
            prev.validate("preview.sha256")?;
            if prev.trust != DigestTrust::JournalVerifiedPreview {
                return Err(PhotoContractError(
                    "preview digest trust must be journal_verified_preview".to_owned(),
                ));
            }
        }
        let has_verified_original = self
            .original
            .as_ref()
            .is_some_and(|o| o.trust == OriginalDigestTrust::JournalVerifiedOriginal);
        match self.resolution_state {
            IdentityResolutionState::ResolvedByOriginal => {
                if !has_verified_original {
                    return Err(PhotoContractError(
                        "resolved_by_original requires a journal_verified_original digest"
                            .to_owned(),
                    ));
                }
            }
            IdentityResolutionState::ResolvedBySourceAlias => {}
            IdentityResolutionState::UnresolvedPreviewOnly => {
                if self.preview.is_none() {
                    return Err(PhotoContractError(
                        "unresolved_preview_only requires a preview digest".to_owned(),
                    ));
                }
                if has_verified_original {
                    return Err(PhotoContractError(
                        "unresolved_preview_only cannot carry a journal_verified_original digest"
                            .to_owned(),
                    ));
                }
            }
            IdentityResolutionState::UnresolvedTransformedPayload => {
                let has_transformed = self
                    .rendition
                    .as_ref()
                    .is_some_and(|r| r.trust == DigestTrust::JournalVerifiedTransformedPayload);
                if !has_transformed {
                    return Err(PhotoContractError(
                        "unresolved_transformed_payload requires a journal_verified_transformed_payload rendition digest"
                            .to_owned(),
                    ));
                }
                if has_verified_original {
                    return Err(PhotoContractError(
                        "unresolved_transformed_payload cannot carry a journal_verified_original digest"
                            .to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Return the original SHA-256 only when journal-verified.
    #[must_use]
    pub fn verified_original_sha256(&self) -> Option<&str> {
        self.original
            .as_ref()
            .filter(|o| {
                o.trust == OriginalDigestTrust::JournalVerifiedOriginal && is_sha256_hex(&o.sha256)
            })
            .map(|o| o.sha256.as_str())
    }
}

/// Owner-chosen interpretation of a watched folder's photos.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderInterpretation {
    /// Owner confirmed the folder is a personal photo collection (eligible
    /// without attributing every shutter press strictly to the owner).
    PersonalPhotoCollection,
    /// Mixed folder (e.g. shared drives, downloads, exports) where unmarked
    /// stills stay left out as `uncertain_authorship`.
    Mixed,
}

/// Optional trusted folder-origin signal independent of camera EXIF strings.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderOriginSignal {
    #[default]
    None,
    /// Explicit device camera-roll folder (e.g. a verified device DCIM camera root).
    TrustedCameraFolder,
}

/// Source-neutral authorship classification fed into the shared photo selector.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateAuthorship {
    /// Confirmed captured by the owner (e.g. Apple `Captured by Me` or trusted
    /// camera folder). Anchors own moments when eligible.
    ConfirmedOwn,
    /// Member of an owner-confirmed personal photo collection. Auto-eligible,
    /// kept as `collection_photo_single` when solo, and does not falsely claim
    /// owner shutter capture.
    PersonalCollection,
    /// Saved from elsewhere (e.g. Apple `Recently Saved`).
    Saved,
    /// Member of a shared album (e.g. iCloud Shared Album).
    Shared,
    /// Library item outside the owner-captured set with no saved/shared tag.
    NotOwnerCaptured,
    /// Unverified origin in a mixed folder.
    Uncertain,
}

/// Precision of a recorded capture timestamp.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureTimePrecision {
    #[default]
    Second,
    Minute,
    Day,
}

/// Where a candidate's capture timestamp came from.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureTimeProvenance {
    EmbeddedExif,
    EmbeddedXmp,
    Sidecar,
    ContainerMetadata,
    LibraryCatalog,
}

/// Output qualification of a candidate's capture time after selection.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureTimeQualification {
    /// Recorded with UTC or an explicit numeric offset.
    ExactInstant,
    /// Recorded as local wall time without offset and resolved through GPS coordinates.
    ResolvedFromLocation,
    /// Recorded as local wall time with neither offset nor GPS; never fabricated as UTC.
    LocalWithoutOffset,
    /// Absent or malformed capture time; filesystem `mtime` is never substituted.
    Missing,
}

/// Capture-time evidence submitted for a folder photo candidate.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CaptureTimeEvidence {
    ExactInstant {
        instant: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recorded_offset_seconds: Option<i32>,
        #[serde(default)]
        precision: CaptureTimePrecision,
        provenance: CaptureTimeProvenance,
    },
    LocalWallTime {
        /// Bare civil timestamp without offset (`YYYY-MM-DDTHH:MM:SS`,
        /// `YYYY-MM-DDTHH:MM`, or `YYYY-MM-DD`).
        local: String,
        #[serde(default)]
        precision: CaptureTimePrecision,
        provenance: CaptureTimeProvenance,
    },
    #[default]
    Missing,
}

/// Provenance of an individual metadata field (rating, caption, keyword, label).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MetadataProvenance {
    EmbeddedExif,
    EmbeddedXmp,
    SidecarXmp,
    FilesystemMetadata,
    LibraryCatalog,
}

/// Text metadata item carrying explicit provenance.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct TextFieldWithProvenance {
    pub value: String,
    pub provenance: MetadataProvenance,
}

/// Numeric XMP/library rating carrying explicit provenance so ambiguous sidecar
/// pairings drop sidecar ratings while keeping embedded ratings intact.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RatedValue {
    pub value: f64,
    pub provenance: MetadataProvenance,
}

/// Semantic interpretation of an XMP rating value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XmpRatingClass {
    /// Strictly positive finite rating (`> 0.0`): acts as an owner `"rating"` mark.
    Positive,
    /// Absent or zero (`0.0`): neutral / unrated.
    Unrated,
    /// Strictly negative finite rating (`< 0.0`, e.g. `-1.0`): explicit rejection.
    Rejected,
    /// Non-finite (`NaN` / `±inf`): rejected as invalid input.
    Invalid,
}

/// Classify an optional XMP rating strictly without treating `NaN`/`±inf` as valid.
#[must_use]
pub fn classify_xmp_rating(value: Option<f64>) -> XmpRatingClass {
    match value {
        None => XmpRatingClass::Unrated,
        Some(v) if !v.is_finite() => XmpRatingClass::Invalid,
        Some(v) if v > 0.0 => XmpRatingClass::Positive,
        Some(v) if v < 0.0 => XmpRatingClass::Rejected,
        Some(_) => XmpRatingClass::Unrated,
    }
}

/// Whether sidecar XMP pairing for a folder photo was unambiguous.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SidecarPairingState {
    #[default]
    None,
    Unique,
    /// Multiple candidate files matched one sidecar (e.g. RAW + JPEG without
    /// disambiguation). All `SidecarXmp` / `CaptureTimeProvenance::Sidecar`
    /// fields are dropped fail-closed while embedded metadata is preserved.
    Ambiguous,
}

/// Local pixel availability of a folder or library candidate at scan time.
///
/// Metadata selection always evaluates the candidate without opening or
/// hydrating cloud-only placeholders; availability only defers copy fulfillment.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudAvailability {
    #[default]
    LocalAvailable,
    CloudOnly,
    OfflineReferenced,
    Unavailable,
}

/// Optional GPS coordinates carried on a photo candidate.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CandidateLocation {
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy_m: Option<f64>,
}

fn default_media_type_photo() -> String {
    "photo".to_owned()
}

/// Metadata-only photo candidate scanned from a watched folder (zero pixel bytes).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct FolderPhotoCandidate {
    pub candidate_id: String,
    pub item_id: String,
    pub relative_path: String,
    #[serde(default = "default_media_type_photo")]
    pub media_type: String,
    #[serde(default)]
    pub origin_signal: FolderOriginSignal,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub screenshot: bool,
    #[serde(default)]
    pub edited: bool,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burst_identifier: Option<String>,
    #[serde(default)]
    pub represents_burst: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burst_selection: Option<u64>,
    #[serde(default)]
    pub capture_time: CaptureTimeEvidence,
    /// Filesystem modification time for diagnostics/rescan detection only.
    /// Never substituted for a missing capture date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_modified_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<CandidateLocation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<RatedValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<TextFieldWithProvenance>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<TextFieldWithProvenance>,
    /// Color/text label recorded for display only; never treated as an owner mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<TextFieldWithProvenance>,
    /// Camera EXIF make; never treated as owner authorship evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera_make: Option<String>,
    /// Camera EXIF model; never treated as owner authorship evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera_model: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub album_ids: Vec<String>,
    #[serde(default)]
    pub sidecar: SidecarPairingState,
    #[serde(default)]
    pub availability: CloudAvailability,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Optional sender-reported original SHA-256 (advisory only; never trusted
    /// for cross-source suppression until verified by the journal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_original_sha256: Option<String>,
}

impl FolderPhotoCandidate {
    /// Validate identifier fields, optional digest syntax, and finite numbers.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        require_non_empty(&self.candidate_id, "candidate_id")?;
        require_non_empty(&self.item_id, "item_id")?;
        require_non_empty(&self.relative_path, "relative_path")?;
        require_non_empty(&self.media_type, "media_type")?;
        if let Some(r) = &self.rating
            && !r.value.is_finite()
        {
            return Err(PhotoContractError("rating.value must be finite".to_owned()));
        }
        if let Some(loc) = &self.location
            && (!loc.latitude.is_finite()
                || !loc.longitude.is_finite()
                || !(-90.0..=90.0).contains(&loc.latitude)
                || !(-180.0..=180.0).contains(&loc.longitude))
        {
            return Err(PhotoContractError(
                "location coordinates must be finite and within WGS84 bounds".to_owned(),
            ));
        }
        if let Some(sha) = self.sender_original_sha256.as_deref() {
            require_sha256(sha, "sender_original_sha256")?;
        }
        Ok(())
    }
}

/// Requested pixel delivery mode on a leased wanted item.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryMode {
    #[serde(rename = "preview_512")]
    Preview512,
    Original,
}

/// Wanted photo item leased to a specific submitter device.
///
/// `candidate_id` is the collection's canonical identifier echoed back by the
/// uploader; `submitter_local_id` carries the requester's own device-local
/// identifier when a shared library maps different local IDs onto one shared
/// asset.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct CollectionWantedItem {
    pub candidate_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submitter_local_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relative_path: Option<String>,
    pub wanted_revision: String,
    pub selection_revision: String,
    pub delivery_mode: DeliveryMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_edge: Option<u32>,
    pub max_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at: Option<String>,
    /// `"keep"` or `"others_face_check"`.
    pub reason_kind: String,
    #[serde(default)]
    pub can_report_gone: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_expires_at: Option<String>,
}

impl CollectionWantedItem {
    /// Validate revision tokens, reason kind, and delivery limits.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        require_non_empty(&self.candidate_id, "candidate_id")?;
        require_non_empty(&self.wanted_revision, "wanted_revision")?;
        require_non_empty(&self.selection_revision, "selection_revision")?;
        if !matches!(self.reason_kind.as_str(), "keep" | "others_face_check") {
            return Err(PhotoContractError(format!(
                "invalid reason_kind: {}",
                self.reason_kind
            )));
        }
        match self.delivery_mode {
            DeliveryMode::Preview512 => {
                if self.max_bytes == 0 || self.max_bytes > PREVIEW_512_MAX_BYTES {
                    return Err(PhotoContractError(
                        "preview_512 max_bytes exceeds 2 MiB limit".to_owned(),
                    ));
                }
            }
            DeliveryMode::Original => {
                if self.max_bytes == 0 || self.max_bytes > ORIGINAL_MAX_BYTES {
                    return Err(PhotoContractError(
                        "original max_bytes exceeds 64 MiB limit".to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Non-copy outcome reported by a device that could not upload pixels for a
/// leased wanted item.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WantedNonCopyStatus {
    /// Confirmed permanently deleted when the requester holds `can_report_gone`.
    Gone,
    /// Absent from the requester's local view without proving deletion across
    /// other submitters.
    NotPresent,
    /// Deferred while pixels remain in a cloud library/placeholder.
    CloudWaiting,
    /// Legacy Apple PhotoKit wire alias of [`Self::CloudWaiting`]. Preserved
    /// for existing iOS/iPadOS clients; new collections emit `cloud_waiting`.
    IcloudWaiting,
    /// Local file/rendition revision changed since the lease was issued.
    RevisionChanged,
    /// Temporarily unreadable (offline volume, permission prompt, lock).
    Unavailable,
    /// Requested original format cannot be delivered under size or codec limits.
    UnsupportedOriginal,
}

impl WantedNonCopyStatus {
    /// Canonical status normalizing legacy `icloud_waiting` to `cloud_waiting`.
    #[must_use]
    pub const fn canonical(self) -> Self {
        match self {
            Self::IcloudWaiting => Self::CloudWaiting,
            other => other,
        }
    }
}

/// Request payload when a device reports a non-copy status for a leased item.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct WantedNonCopyReport {
    pub collection: PhotoCollectionRef,
    pub candidate_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submitter_local_id: Option<String>,
    pub wanted_revision: String,
    pub status: WantedNonCopyStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl WantedNonCopyReport {
    /// Validate identifiers and revision tokens.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        self.collection.validate()?;
        require_non_empty(&self.candidate_id, "candidate_id")?;
        require_non_empty(&self.wanted_revision, "wanted_revision")
    }
}

/// Chronicle coordinate identifying one segment on disk.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct PhotoSegmentCoordinate {
    pub day: String,
    pub stream: String,
    pub segment: String,
}

impl PhotoSegmentCoordinate {
    /// Validate coordinate components (`day` must be `YYYYMMDD`).
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        if self.day.len() != 8 || !self.day.bytes().all(|b| b.is_ascii_digit()) {
            return Err(PhotoContractError("day must be YYYYMMDD".to_owned()));
        }
        require_non_empty(&self.stream, "stream")?;
        require_non_empty(&self.segment, "segment")
    }
}

/// Expected literal value of [`MetadataAck::ack_kind`].
pub const METADATA_ACK_KIND: &str = "metadata_activity";

/// Expected literal value of [`PixelReceiptAck::ack_kind`].
pub const PIXEL_RECEIPT_ACK_KIND: &str = "pixel_receipt";

/// Acknowledgment for a metadata-only activity upload (such as folder event
/// JSONL). Strictly enforces `ack_kind == "metadata_activity"` and
/// `releases_pending_pixels == false` during deserialization so a metadata ACK
/// can never retire outstanding wanted pixel uploads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetadataAck {
    pub ack_kind: String,
    pub releases_pending_pixels: bool,
    pub collection: PhotoCollectionRef,
    pub segment: PhotoSegmentCoordinate,
    pub events_accepted: u64,
    pub pending_pixels_remaining: u64,
}

impl MetadataAck {
    /// Construct a valid metadata acknowledgment (`releases_pending_pixels = false`).
    #[must_use]
    pub fn new(
        collection: PhotoCollectionRef,
        segment: PhotoSegmentCoordinate,
        events_accepted: u64,
        pending_pixels_remaining: u64,
    ) -> Self {
        Self {
            ack_kind: METADATA_ACK_KIND.to_owned(),
            releases_pending_pixels: false,
            collection,
            segment,
            events_accepted,
            pending_pixels_remaining,
        }
    }

    /// Validate all fields including the invariant `releases_pending_pixels == false`.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        if self.ack_kind != METADATA_ACK_KIND {
            return Err(PhotoContractError(format!(
                "metadata ack_kind must be {METADATA_ACK_KIND}, got {}",
                self.ack_kind
            )));
        }
        if self.releases_pending_pixels {
            return Err(PhotoContractError(
                "metadata acknowledgment must never set releases_pending_pixels = true".to_owned(),
            ));
        }
        self.collection.validate()?;
        self.segment.validate()
    }
}

impl<'de> Deserialize<'de> for MetadataAck {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawMetadataAck {
            ack_kind: String,
            releases_pending_pixels: bool,
            collection: PhotoCollectionRef,
            segment: PhotoSegmentCoordinate,
            events_accepted: u64,
            pending_pixels_remaining: u64,
        }
        let raw = RawMetadataAck::deserialize(deserializer)?;
        if raw.ack_kind != METADATA_ACK_KIND {
            return Err(de::Error::custom(format!(
                "metadata ack_kind must be '{METADATA_ACK_KIND}', got '{}'",
                raw.ack_kind
            )));
        }
        if raw.releases_pending_pixels {
            return Err(de::Error::custom(
                "metadata acknowledgment cannot set releases_pending_pixels = true",
            ));
        }
        Ok(Self {
            ack_kind: raw.ack_kind,
            releases_pending_pixels: false,
            collection: raw.collection,
            segment: raw.segment,
            events_accepted: raw.events_accepted,
            pending_pixels_remaining: raw.pending_pixels_remaining,
        })
    }
}

/// Client disposition class matching `x-sources.photos.client_classes`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PixelReceiptClientClass {
    /// Journal durably holds the pixels (new or duplicate); release local queue item.
    Delivered,
    /// Item is no longer wanted; release local queue item without retrying.
    NotWanted,
    /// Transient hold (selection pending, retryable write, restore pending); keep item queued.
    Hold,
    /// Envelope/payload error requiring device/owner attention; keep item held.
    Attention,
}

/// Acknowledgment for a pixel copy upload, distinct from [`MetadataAck`].
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PixelReceiptAck {
    pub ack_kind: String,
    pub collection: PhotoCollectionRef,
    pub candidate_id: String,
    pub wanted_revision: String,
    pub rendition: RenditionIdentity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinate: Option<PhotoSegmentCoordinate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digests: Option<DigestEvidence>,
    pub client_class: PixelReceiptClientClass,
}

impl PixelReceiptAck {
    /// Whether the sender may remove the pending pixel copy from its local queue.
    #[must_use]
    pub const fn releases_pending_pixels(&self) -> bool {
        matches!(
            self.client_class,
            PixelReceiptClientClass::Delivered | PixelReceiptClientClass::NotWanted
        )
    }

    /// Validate fields and embedded digest/rendition metadata.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        if self.ack_kind != PIXEL_RECEIPT_ACK_KIND {
            return Err(PhotoContractError(format!(
                "pixel receipt ack_kind must be {PIXEL_RECEIPT_ACK_KIND}, got {}",
                self.ack_kind
            )));
        }
        self.collection.validate()?;
        require_non_empty(&self.candidate_id, "candidate_id")?;
        require_non_empty(&self.wanted_revision, "wanted_revision")?;
        self.rendition.validate()?;
        if let Some(coord) = &self.coordinate {
            coord.validate()?;
        }
        if let Some(digests) = &self.digests {
            digests.validate()?;
        }
        Ok(())
    }
}

/// Locked seven-word top-level UI state vocabulary shared across sources.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhotoCollectionState {
    On,
    SettingUp,
    NeedsAttention,
    Off,
    Paused,
    Unavailable,
    ReadyToSetUp,
}

/// Progress and breakdown counts for one photo collection snapshot.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct PhotoCollectionCounts {
    pub scanned_total: u64,
    pub selected: u64,
    pub received: u64,
    pub pending_analysis: u64,
    pub in_journal: u64,
    pub waiting_on_device: u64,
    /// Legacy compatibility mirror emitted for library collections (`waiting_on_phone`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_on_phone: Option<u64>,
    pub available: u64,
    pub left_out: u64,
    #[serde(default)]
    pub left_out_reasons: BTreeMap<String, u64>,
    pub undated: u64,
    pub unavailable: u64,
    pub selected_originals: u64,
    pub moved_to_trash_by_owner: u64,
}

/// Per-range history estimate expressed strictly in counts (zero money fields).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct CollectionRangeEstimate {
    pub photos: u64,
    pub days: u64,
    pub segments: u64,
    pub thoughts: u64,
    pub delta_photos: u64,
    pub delta_days: u64,
    pub delta_segments: u64,
    pub delta_thoughts: u64,
    pub covered: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earliest_date: Option<String>,
    pub left_out: u64,
    #[serde(default)]
    pub left_out_reasons: BTreeMap<String, u64>,
}

/// Top-level collection attention indicator.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct CollectionAttention {
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Per-submitter connection, permission, and attention summary inside a collection.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PerDeviceAttention {
    pub cid: String,
    pub name: String,
    pub device_kind: String,
    pub connected: bool,
    pub access_state: String,
    pub waiting_on_device: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention_code: Option<String>,
}

/// Upgrade transition state for existing watched folders adopting shared photo selection.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderPhotoUpgradeState {
    #[default]
    NotApplicable,
    LegacyInlineOnly,
    PendingChoice,
    SharedPhotoPathActive,
}

/// Non-authoritative hint when a watched folder resembles a known photo archive export.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct RecognizedExportHint {
    pub kind: String,
    pub marker: String,
    pub note: String,
}

/// Status snapshot rendered by dashboard surfaces and compact client status views.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PhotoCollectionStatus {
    pub contract_version: u32,
    pub collection: PhotoCollectionRef,
    pub display_name: String,
    pub state: PhotoCollectionState,
    pub substate: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interpretation: Option<FolderInterpretation>,
    pub keep_originals: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention: Option<CollectionAttention>,
    #[serde(default)]
    pub device_attention: Vec<PerDeviceAttention>,
    pub counts: PhotoCollectionCounts,
    #[serde(default)]
    pub history_estimates: BTreeMap<String, CollectionRangeEstimate>,
    #[serde(default)]
    pub upgrade_state: FolderPhotoUpgradeState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recognized_export: Option<RecognizedExportHint>,
}

impl PhotoCollectionStatus {
    /// Validate contract version, collection ref, and non-empty display fields.
    pub fn validate(&self) -> Result<(), PhotoContractError> {
        if self.contract_version != PHOTO_COLLECTION_CONTRACT_VERSION {
            return Err(PhotoContractError(format!(
                "unsupported contract_version: {}",
                self.contract_version
            )));
        }
        self.collection.validate()?;
        require_non_empty(&self.display_name, "display_name")?;
        require_non_empty(&self.substate, "substate")
    }
}

/// One row of the cross-version client/journal compatibility matrix.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct CompatibilityMatrixRow {
    pub id: String,
    pub client_version: String,
    pub journal_version: String,
    pub collection_kind: PhotoCollectionKind,
    #[serde(default)]
    pub advertised_capabilities: Vec<String>,
    pub expected_behavior: String,
    pub degrades_safely: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HEX_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn digest_trust_suppression_is_strictly_journal_verified_original() {
        assert!(DigestTrust::JournalVerifiedOriginal.may_extend_cross_source_suppression());
        assert!(!DigestTrust::SenderReportedOriginal.may_extend_cross_source_suppression());
        assert!(!DigestTrust::JournalVerifiedRendition.may_extend_cross_source_suppression());
        assert!(
            !DigestTrust::JournalVerifiedTransformedPayload.may_extend_cross_source_suppression()
        );
        assert!(!DigestTrust::JournalVerifiedPreview.may_extend_cross_source_suppression());
    }

    #[test]
    fn digest_evidence_rejects_unverified_or_absent_resolved_by_original() {
        let sender_only = DigestEvidence {
            original: Some(OriginalDigest {
                sha256: HEX_A.to_owned(),
                bytes: Some(1024),
                trust: OriginalDigestTrust::SenderReportedOriginal,
            }),
            rendition: None,
            preview: Some(TypedDigest {
                sha256: HEX_B.to_owned(),
                bytes: Some(256),
                trust: DigestTrust::JournalVerifiedPreview,
            }),
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        assert!(sender_only.validate().is_err());

        let transformed_claiming_original = DigestEvidence {
            original: None,
            rendition: Some(TypedDigest {
                sha256: HEX_A.to_owned(),
                bytes: Some(900),
                trust: DigestTrust::JournalVerifiedTransformedPayload,
            }),
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        assert!(transformed_claiming_original.validate().is_err());

        let valid_transformed = DigestEvidence {
            original: None,
            rendition: Some(TypedDigest {
                sha256: HEX_A.to_owned(),
                bytes: Some(900),
                trust: DigestTrust::JournalVerifiedTransformedPayload,
            }),
            preview: None,
            resolution_state: IdentityResolutionState::UnresolvedTransformedPayload,
        };
        assert!(valid_transformed.validate().is_ok());
        assert_eq!(valid_transformed.verified_original_sha256(), None);

        let valid_verified = DigestEvidence {
            original: Some(OriginalDigest {
                sha256: HEX_A.to_owned(),
                bytes: Some(1024),
                trust: OriginalDigestTrust::JournalVerifiedOriginal,
            }),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        assert!(valid_verified.validate().is_ok());
        assert_eq!(valid_verified.verified_original_sha256(), Some(HEX_A));

        let uppercase = DigestEvidence {
            original: Some(OriginalDigest {
                sha256: HEX_A.to_ascii_uppercase(),
                bytes: Some(1024),
                trust: OriginalDigestTrust::JournalVerifiedOriginal,
            }),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        };
        assert!(uppercase.validate().is_err());
    }

    #[test]
    fn metadata_ack_deserialization_rejects_releasing_pending_pixels() {
        let bad = serde_json::json!({
            "ack_kind": "metadata_activity",
            "releases_pending_pixels": true,
            "collection": {"kind": "folder", "device_cid": "cid-a", "folder_id": "photos-1"},
            "segment": {"day": "20261207", "stream": "folder_photos", "segment": "120000_01"},
            "events_accepted": 3,
            "pending_pixels_remaining": 2
        });
        assert!(serde_json::from_value::<MetadataAck>(bad).is_err());

        let wrong_kind = serde_json::json!({
            "ack_kind": "pixel_receipt",
            "releases_pending_pixels": false,
            "collection": {"kind": "folder", "device_cid": "cid-a", "folder_id": "photos-1"},
            "segment": {"day": "20261207", "stream": "folder_photos", "segment": "120000_01"},
            "events_accepted": 3,
            "pending_pixels_remaining": 2
        });
        assert!(serde_json::from_value::<MetadataAck>(wrong_kind).is_err());

        let good = MetadataAck::new(
            PhotoCollectionRef::Folder {
                device_cid: "cid-a".to_owned(),
                folder_id: "photos-1".to_owned(),
            },
            PhotoSegmentCoordinate {
                day: "20261207".to_owned(),
                stream: "folder_photos".to_owned(),
                segment: "120000_01".to_owned(),
            },
            3,
            2,
        );
        let round: MetadataAck =
            serde_json::from_value(serde_json::to_value(&good).expect("serialize"))
                .expect("deserialize valid metadata ack");
        assert!(!round.releases_pending_pixels);
        assert!(round.validate().is_ok());
    }

    #[test]
    fn pixel_receipt_ack_release_matrix_has_distinct_outcomes() {
        let mk = |client_class| PixelReceiptAck {
            ack_kind: PIXEL_RECEIPT_ACK_KIND.to_owned(),
            collection: PhotoCollectionRef::default_apple_library(),
            candidate_id: "asset-1".to_owned(),
            wanted_revision: "wrev-1".to_owned(),
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            receipt_id: Some("rcpt-1".to_owned()),
            coordinate: None,
            digests: None,
            client_class,
        };
        assert!(mk(PixelReceiptClientClass::Delivered).releases_pending_pixels());
        assert!(mk(PixelReceiptClientClass::NotWanted).releases_pending_pixels());
        assert!(!mk(PixelReceiptClientClass::Hold).releases_pending_pixels());
        assert!(!mk(PixelReceiptClientClass::Attention).releases_pending_pixels());
    }

    #[test]
    fn xmp_rating_classification_rejects_non_finite() {
        assert_eq!(classify_xmp_rating(None), XmpRatingClass::Unrated);
        assert_eq!(classify_xmp_rating(Some(0.0)), XmpRatingClass::Unrated);
        assert_eq!(classify_xmp_rating(Some(-0.0)), XmpRatingClass::Unrated);
        assert_eq!(classify_xmp_rating(Some(4.0)), XmpRatingClass::Positive);
        assert_eq!(classify_xmp_rating(Some(-1.0)), XmpRatingClass::Rejected);
        assert_eq!(classify_xmp_rating(Some(f64::NAN)), XmpRatingClass::Invalid);
        assert_eq!(
            classify_xmp_rating(Some(f64::INFINITY)),
            XmpRatingClass::Invalid
        );
        assert_eq!(
            classify_xmp_rating(Some(f64::NEG_INFINITY)),
            XmpRatingClass::Invalid
        );
    }

    #[test]
    fn icloud_waiting_normalizes_to_cloud_waiting() {
        assert_eq!(
            WantedNonCopyStatus::IcloudWaiting.canonical(),
            WantedNonCopyStatus::CloudWaiting
        );
        assert_eq!(
            WantedNonCopyStatus::NotPresent.canonical(),
            WantedNonCopyStatus::NotPresent
        );
    }
}
