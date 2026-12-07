// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Closed refusal reason codes and error type for the journal tile platform.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Closed wire reason codes returned across HTTP routes and generated contracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TileReasonCode {
    CidMismatch,
    AssetCorrupt,
    ManifestCidMismatch,
    BlobSizeMismatch,
    MissingResource,
    UnreferencedBlock,
    MissingRoot,
    InvalidRootMime,
    ReservedPath,
    InvalidPath,
    InvalidDrisl,
    InvalidCar,
    TooManyResources,
    AssetTooLarge,
    PackageTooLarge,
    LibraryQuotaExceeded,
    InvalidAtUri,
    DidResolutionFailed,
    PdsFetchFailed,
    SsrfBlocked,
    UnsupportedHeader,
    DuplicateTile,
    MakerMismatch,
    TileNotFound,
    InvalidState,
    RegistryCorrupt,
    StoreUnavailable,
    SessionNotFound,
    SessionLimit,
    PayloadTooLarge,
    WasmHint,
}

impl TileReasonCode {
    /// All closed reason codes in canonical contract order (excluding the
    /// informational `WasmHint` key when listing refusal responses, included in
    /// the catalog mapping).
    pub const ALL_REFUSALS: &'static [Self] = &[
        Self::CidMismatch,
        Self::AssetCorrupt,
        Self::ManifestCidMismatch,
        Self::BlobSizeMismatch,
        Self::MissingResource,
        Self::UnreferencedBlock,
        Self::MissingRoot,
        Self::InvalidRootMime,
        Self::ReservedPath,
        Self::InvalidPath,
        Self::InvalidDrisl,
        Self::InvalidCar,
        Self::TooManyResources,
        Self::AssetTooLarge,
        Self::PackageTooLarge,
        Self::LibraryQuotaExceeded,
        Self::InvalidAtUri,
        Self::DidResolutionFailed,
        Self::PdsFetchFailed,
        Self::SsrfBlocked,
        Self::UnsupportedHeader,
        Self::DuplicateTile,
        Self::MakerMismatch,
        Self::TileNotFound,
        Self::InvalidState,
        Self::RegistryCorrupt,
        Self::StoreUnavailable,
        Self::SessionNotFound,
        Self::SessionLimit,
        Self::PayloadTooLarge,
    ];

    /// Wire snake_case token.
    #[must_use]
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::CidMismatch => "cid_mismatch",
            Self::AssetCorrupt => "asset_corrupt",
            Self::ManifestCidMismatch => "manifest_cid_mismatch",
            Self::BlobSizeMismatch => "blob_size_mismatch",
            Self::MissingResource => "missing_resource",
            Self::UnreferencedBlock => "unreferenced_block",
            Self::MissingRoot => "missing_root",
            Self::InvalidRootMime => "invalid_root_mime",
            Self::ReservedPath => "reserved_path",
            Self::InvalidPath => "invalid_path",
            Self::InvalidDrisl => "invalid_drisl",
            Self::InvalidCar => "invalid_car",
            Self::TooManyResources => "too_many_resources",
            Self::AssetTooLarge => "asset_too_large",
            Self::PackageTooLarge => "package_too_large",
            Self::LibraryQuotaExceeded => "library_quota_exceeded",
            Self::InvalidAtUri => "invalid_at_uri",
            Self::DidResolutionFailed => "did_resolution_failed",
            Self::PdsFetchFailed => "pds_fetch_failed",
            Self::SsrfBlocked => "ssrf_blocked",
            Self::UnsupportedHeader => "unsupported_header",
            Self::DuplicateTile => "duplicate_tile",
            Self::MakerMismatch => "maker_mismatch",
            Self::TileNotFound => "tile_not_found",
            Self::InvalidState => "invalid_state",
            Self::RegistryCorrupt => "registry_corrupt",
            Self::StoreUnavailable => "store_unavailable",
            Self::SessionNotFound => "session_not_found",
            Self::SessionLimit => "session_limit",
            Self::PayloadTooLarge => "payload_too_large",
            Self::WasmHint => "wasm_hint",
        }
    }

    /// Corresponding `i18n/catalog/source/en-US.ftl` message key.
    #[must_use]
    pub const fn i18n_key(self) -> &'static str {
        match self {
            Self::CidMismatch => "journal.window.tiles.err.cidmismatch",
            Self::AssetCorrupt => "journal.window.tiles.err.assetcorrupt",
            Self::ManifestCidMismatch => "journal.window.tiles.err.manifestcidmismatch",
            Self::BlobSizeMismatch => "journal.window.tiles.err.blobsizemismatch",
            Self::MissingResource => "journal.window.tiles.err.missingresource",
            Self::UnreferencedBlock => "journal.window.tiles.err.unreferencedblock",
            Self::MissingRoot => "journal.window.tiles.err.missingroot",
            Self::InvalidRootMime => "journal.window.tiles.err.invalidrootmime",
            Self::ReservedPath => "journal.window.tiles.err.reservedpath",
            Self::InvalidPath => "journal.window.tiles.err.invalidpath",
            Self::InvalidDrisl => "journal.window.tiles.err.invaliddrisl",
            Self::InvalidCar => "journal.window.tiles.err.invalidcar",
            Self::TooManyResources => "journal.window.tiles.err.toomanyresources",
            Self::AssetTooLarge => "journal.window.tiles.err.assettoolarge",
            Self::PackageTooLarge => "journal.window.tiles.err.packagetoolarge",
            Self::LibraryQuotaExceeded => "journal.window.tiles.err.libraryquotaexceeded",
            Self::InvalidAtUri => "journal.window.tiles.err.invalidaturi",
            Self::DidResolutionFailed => "journal.window.tiles.err.didresolutionfailed",
            Self::PdsFetchFailed => "journal.window.tiles.err.pdsfetchfailed",
            Self::SsrfBlocked => "journal.window.tiles.err.ssrfblocked",
            Self::UnsupportedHeader => "journal.window.tiles.err.unsupportedheader",
            Self::DuplicateTile => "journal.window.tiles.err.duplicatetile",
            Self::MakerMismatch => "journal.window.tiles.err.makermismatch",
            Self::TileNotFound => "journal.window.tiles.err.tilenotfound",
            Self::InvalidState => "journal.window.tiles.err.invalidstate",
            Self::RegistryCorrupt => "journal.window.tiles.err.registrycorrupt",
            Self::StoreUnavailable => "journal.window.tiles.err.storeunavailable",
            Self::SessionNotFound => "journal.window.tiles.err.sessionnotfound",
            Self::SessionLimit => "journal.window.tiles.err.sessionlimit",
            Self::PayloadTooLarge => "journal.window.tiles.err.payloadtoolarge",
            Self::WasmHint => "journal.window.tiles.err.wasmhint",
        }
    }

    /// HTTP status code paired with this reason code.
    #[must_use]
    pub const fn http_status_code(self) -> u16 {
        match self {
            Self::CidMismatch
            | Self::ManifestCidMismatch
            | Self::BlobSizeMismatch
            | Self::MissingResource
            | Self::UnreferencedBlock
            | Self::MissingRoot
            | Self::InvalidRootMime
            | Self::ReservedPath
            | Self::InvalidPath
            | Self::InvalidDrisl
            | Self::InvalidCar
            | Self::TooManyResources
            | Self::InvalidAtUri
            | Self::UnsupportedHeader => 400,
            Self::SsrfBlocked | Self::MakerMismatch => 403,
            Self::TileNotFound | Self::SessionNotFound => 404,
            Self::DuplicateTile | Self::InvalidState => 409,
            Self::AssetTooLarge | Self::PackageTooLarge | Self::PayloadTooLarge => 413,
            Self::SessionLimit => 429,
            Self::DidResolutionFailed | Self::PdsFetchFailed => 502,
            Self::AssetCorrupt | Self::RegistryCorrupt | Self::StoreUnavailable => 503,
            Self::LibraryQuotaExceeded => 507,
            Self::WasmHint => 200,
        }
    }
}

/// Typed tile domain error carrying a closed reason code, concise diagnostic
/// detail string, and optional structured metadata (for example
/// `existing_tile_id` on `DuplicateTile`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileError {
    pub code: TileReasonCode,
    pub detail: String,
    pub meta: Option<Value>,
}

impl TileError {
    #[must_use]
    pub fn new(code: TileReasonCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
            meta: None,
        }
    }

    #[must_use]
    pub fn with_meta(mut self, meta: Value) -> Self {
        self.meta = Some(meta);
        self
    }

    #[must_use]
    pub fn duplicate(existing_tile_id: &str) -> Self {
        Self {
            code: TileReasonCode::DuplicateTile,
            detail: format!("tile already present as {existing_tile_id}"),
            meta: Some(serde_json::json!({ "existing_tile_id": existing_tile_id })),
        }
    }

    #[must_use]
    pub fn existing_tile_id(&self) -> Option<&str> {
        self.meta
            .as_ref()
            .and_then(|v| v.get("existing_tile_id"))
            .and_then(Value::as_str)
    }

    /// Return a redacted copy of `DuplicateTile` that hides `existing_tile_id`
    /// from an unrelated caller (such as a different MCP connection).
    #[must_use]
    pub fn without_existing_id(mut self) -> Self {
        if self.code == TileReasonCode::DuplicateTile {
            self.detail = "an identical tile is already in this journal".to_owned();
            self.meta = None;
        }
        self
    }
}

impl fmt::Display for TileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.detail.is_empty() {
            f.write_str(self.code.as_wire())
        } else {
            write!(f, "{}: {}", self.code.as_wire(), self.detail)
        }
    }
}

impl std::error::Error for TileError {}

#[cfg(test)]
mod tests {
    use super::TileReasonCode;
    use std::collections::BTreeSet;

    #[test]
    fn reason_codes_have_unique_tokens_and_valid_i18n_keys() {
        let mut wires = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for &code in TileReasonCode::ALL_REFUSALS
            .iter()
            .chain(std::iter::once(&TileReasonCode::WasmHint))
        {
            assert!(
                wires.insert(code.as_wire()),
                "duplicate wire {}",
                code.as_wire()
            );
            let key = code.i18n_key();
            assert!(keys.insert(key), "duplicate i18n key {key}");
            assert!(key.starts_with("journal.window.tiles.err."));
            for seg in key.split('.') {
                assert!(!seg.is_empty());
                assert!(seg.as_bytes()[0].is_ascii_lowercase());
                assert!(
                    seg.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                );
            }
        }
    }
}
