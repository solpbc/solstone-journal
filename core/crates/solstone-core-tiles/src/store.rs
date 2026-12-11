// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable, content-addressed storage for `<journal_root>/tiles/**`.
//!
//! Single lock: `tiles/registry.json.lock` serializes `registry.json`,
//! `manifests/`, `blobs/`, and `stores/` (no per-tile lock files). When
//! combined with `tiles/staging/staging.lock`, `staging.lock` is ALWAYS
//! acquired first.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use solstone_core_journal_io::atomic::{is_incidental_file_name, is_publication_candidate_name};
use solstone_core_journal_io::durability::{self, ArtifactId};
use solstone_core_journal_io::{
    AtomicWriteOptions, DEFAULT_LOCK_POLL_INTERVAL, DEFAULT_LOCK_TIMEOUT, FileLock,
    JsonWriteOptions, LockOptions, atomic_replace, hold_lock, write_json,
};

use crate::dasl::{CidCodec, drisl_cid, parse_cid_with_codec, raw_cid};
use crate::error::{TileError, TileReasonCode};
use crate::fs_util::{
    BoundedFileRead, ensure_real_dir_chain_0700, join_safe_segment, probe_real_dir_chain,
    read_regular_nofollow_bounded, refuse_existing_symlink, remove_entry_if_present,
};
use crate::model::{
    AgentOpKind, AgentOpReceipt, DailySaveCount, PendingVersion, TileOrigin, TilePackageMeta,
    TileRecord, TileState, TilesRegistry, is_valid_tile_id, mint_tile_id, validate_registry,
};
use crate::{
    MAX_ASSET_BYTES, MAX_DAILY_SAVE_ROWS, MAX_IDEMPOTENCY_RECEIPTS, MAX_LIBRARY_BYTES,
    MAX_LIBRARY_TILES, MAX_MANIFEST_BYTES, MAX_MCP_DAILY_SAVES_PER_AGENT,
    MAX_MCP_PENDING_PER_AGENT,
};

const MAX_REGISTRY_BYTES: usize = 8 * 1024 * 1024;

/// A verified tile package ready for durable publication into `<journal_root>/tiles/`.
#[derive(Debug, Clone)]
pub struct ValidatedPackage {
    pub meta: TilePackageMeta,
    pub manifest_bytes: Vec<u8>,
    /// Map from canonical 59-char `0x55` raw CID string to verified bytes.
    pub blobs: BTreeMap<String, Vec<u8>>,
}

/// Result of an owner `.tile` or ATProto import.
#[derive(Debug, Clone)]
pub struct ImportResult {
    pub record: TileRecord,
}

/// Result of an owner update check/upload.
#[derive(Debug, Clone)]
pub enum OwnerUpdateOutcome {
    Unchanged { record: TileRecord },
    Staged { record: TileRecord },
    ReplacedSuggested { record: TileRecord },
}

/// Caller identity for an MCP agent suggestion mutation.
#[derive(Debug, Clone)]
pub struct AgentCaller<'a> {
    pub authority_id: &'a str,
    pub source_key: &'a str,
    pub label: &'a str,
}

/// Outcome of `save_tile` or `submit_tile_version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSaveOutcome {
    pub tile_id: String,
    pub manifest_cid: String,
    pub state: String,
    pub has_wasm_asset: bool,
    pub replay: bool,
    pub unchanged: bool,
}

/// Typed agent-lane failure allowing `tile_tools` to map exact MCP error codes
/// and resolution guidance without losing `TileError` details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentSaveError {
    OperationConflict,
    PendingLimitReached { limit: usize },
    DailyLimitReached { limit: u32 },
    Tile(TileError),
}

impl From<TileError> for AgentSaveError {
    fn from(value: TileError) -> Self {
        Self::Tile(value)
    }
}

/// Write-owner handle bound to one journal root directory.
#[derive(Debug, Clone)]
pub struct RegistryStore {
    root: PathBuf,
}

impl RegistryStore {
    #[must_use]
    pub fn new(journal_root: impl AsRef<Path>) -> Self {
        Self {
            root: journal_root.as_ref().to_path_buf(),
        }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn lock_options() -> LockOptions {
        LockOptions {
            timeout: DEFAULT_LOCK_TIMEOUT,
            poll_interval: DEFAULT_LOCK_POLL_INTERVAL,
            mode: Some(0o600),
        }
    }

    pub(crate) fn json_options() -> JsonWriteOptions {
        JsonWriteOptions {
            mode: Some(0o600),
            indent: Some(2),
            sort_keys: false,
        }
    }

    pub(crate) fn binary_options() -> AtomicWriteOptions {
        AtomicWriteOptions { mode: Some(0o600) }
    }

    /// Acquire `tiles/registry.json.lock`, lazily creating `tiles/` (`0o700`)
    /// first while refusing symlinks or non-directory ancestors.
    pub(crate) fn acquire_lock(&self) -> Result<FileLock, TileError> {
        let tiles_dir = ensure_real_dir_chain_0700(&self.root, &["tiles"])
            .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        let target = join_safe_segment(&tiles_dir, "registry.json")
            .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        hold_lock(&target, Self::lock_options()).map_err(|e| {
            TileError::new(
                TileReasonCode::StoreUnavailable,
                format!("could not acquire tile registry lock: {e}"),
            )
        })
    }

    /// Strictly read and validate `tiles/registry.json` via a single bounded
    /// no-follow open. Never creates `tiles/` on absence.
    ///
    /// Empty (0-byte), whitespace-only, malformed, schema-mismatched, or
    /// symlinked files fail closed with `RegistryCorrupt` without modifying disk.
    pub fn read_registry_strict(&self) -> Result<TilesRegistry, TileError> {
        // Stay explicitly bound to the shared durability inventory (`MustBeValid`).
        let _decl = durability::artifact(ArtifactId::TilesRegistry);
        let dir_exists = probe_real_dir_chain(&self.root, &["tiles"])
            .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        if !dir_exists {
            return Ok(TilesRegistry::default());
        }
        let path = join_safe_segment(&self.root.join("tiles"), "registry.json")
            .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        match read_regular_nofollow_bounded(&path, MAX_REGISTRY_BYTES) {
            BoundedFileRead::Absent => Ok(TilesRegistry::default()),
            BoundedFileRead::Invalid(reason) => {
                Err(TileError::new(TileReasonCode::RegistryCorrupt, reason))
            }
            BoundedFileRead::Present(bytes) => {
                if bytes.trim_ascii().is_empty() {
                    return Err(TileError::new(
                        TileReasonCode::RegistryCorrupt,
                        "tiles/registry.json is empty",
                    ));
                }
                let registry: TilesRegistry = serde_json::from_slice(&bytes).map_err(|e| {
                    TileError::new(
                        TileReasonCode::RegistryCorrupt,
                        format!("tiles/registry.json parse error: {e}"),
                    )
                })?;
                validate_registry(&registry)
                    .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
                Ok(registry)
            }
        }
    }

    /// Look up one tile strictly without creating directories.
    pub fn get_tile(&self, tile_id: &str) -> Result<TileRecord, TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "unknown tile identifier",
            ));
        }
        let reg = self.read_registry_strict()?;
        reg.tiles
            .into_iter()
            .find(|t| t.tile_id == tile_id)
            .ok_or_else(|| TileError::new(TileReasonCode::TileNotFound, "tile not found"))
    }

    /// List only tiles suggested/authored by `authority_id`.
    pub fn list_agent_tiles(&self, authority_id: &str) -> Result<Vec<TileRecord>, TileError> {
        let reg = self.read_registry_strict()?;
        Ok(reg
            .tiles
            .into_iter()
            .filter(|t| t.agent_authority_id() == Some(authority_id))
            .collect())
    }

    /// Read canonical DRISL bytes for `manifest_cid` (`0x71`), verifying strict
    /// CID syntax, no-follow containment, size bound, and SHA-256 on read-back.
    pub fn read_manifest_bytes(&self, manifest_cid: &str) -> Result<Vec<u8>, TileError> {
        let parsed = parse_cid_with_codec(manifest_cid, CidCodec::Drisl)
            .map_err(|_| TileError::new(TileReasonCode::TileNotFound, "invalid manifest CID"))?;
        let exists = probe_real_dir_chain(&self.root, &["tiles", "manifests"])
            .map_err(|e| TileError::new(TileReasonCode::AssetCorrupt, e))?;
        if !exists {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "manifest not found",
            ));
        }
        let filename = format!("{}.cbor", parsed.to_canonical_string());
        let path = join_safe_segment(&self.root.join("tiles").join("manifests"), &filename)
            .map_err(|e| TileError::new(TileReasonCode::AssetCorrupt, e))?;
        match read_regular_nofollow_bounded(&path, MAX_MANIFEST_BYTES) {
            BoundedFileRead::Absent => Err(TileError::new(
                TileReasonCode::TileNotFound,
                "manifest not found",
            )),
            BoundedFileRead::Invalid(reason) => {
                Err(TileError::new(TileReasonCode::AssetCorrupt, reason))
            }
            BoundedFileRead::Present(bytes) => {
                if drisl_cid(&bytes) != parsed {
                    return Err(TileError::new(
                        TileReasonCode::AssetCorrupt,
                        "stored manifest checksum mismatch",
                    ));
                }
                Ok(bytes)
            }
        }
    }

    /// Read immutable raw asset bytes for `blob_cid` (`0x55`), verifying strict
    /// CID syntax, no-follow containment, size bound, and SHA-256 on read-back.
    pub fn read_blob_bytes(&self, blob_cid: &str) -> Result<Vec<u8>, TileError> {
        let parsed = parse_cid_with_codec(blob_cid, CidCodec::Raw)
            .map_err(|_| TileError::new(TileReasonCode::TileNotFound, "invalid blob CID"))?;
        let exists = probe_real_dir_chain(&self.root, &["tiles", "blobs"])
            .map_err(|e| TileError::new(TileReasonCode::AssetCorrupt, e))?;
        if !exists {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "blob not found",
            ));
        }
        let filename = parsed.to_canonical_string();
        let path = join_safe_segment(&self.root.join("tiles").join("blobs"), &filename)
            .map_err(|e| TileError::new(TileReasonCode::AssetCorrupt, e))?;
        match read_regular_nofollow_bounded(&path, MAX_ASSET_BYTES) {
            BoundedFileRead::Absent => Err(TileError::new(
                TileReasonCode::TileNotFound,
                "blob not found",
            )),
            BoundedFileRead::Invalid(reason) => {
                Err(TileError::new(TileReasonCode::AssetCorrupt, reason))
            }
            BoundedFileRead::Present(bytes) => {
                if raw_cid(&bytes) != parsed {
                    return Err(TileError::new(
                        TileReasonCode::AssetCorrupt,
                        "stored blob checksum mismatch",
                    ));
                }
                Ok(bytes)
            }
        }
    }

    /// Owner import from `.tile` file or public ATProto record. Network fetch
    /// must already have completed before calling this method.
    pub fn import_owner_package(
        &self,
        package: ValidatedPackage,
        origin: TileOrigin,
        stage_only: bool,
        pin: bool,
        now_ms: i64,
    ) -> Result<ImportResult, TileError> {
        let _lock = self.acquire_lock()?;
        let committed = self.read_registry_strict()?;

        self.import_locked(committed, package, origin, stage_only, pin, now_ms)
    }

    /// Seed the bundled archive once on the first writable visit to the library.
    /// The marker and installation commit together. Removal leaves the marker intact.
    pub fn ensure_diagnostic(&self, now_ms: i64) -> Result<(), TileError> {
        let _lock = self.acquire_lock()?;
        let mut reg = self.read_registry_strict()?;
        if reg.diagnostic_initialized {
            return Ok(());
        }
        let package = crate::manifest::validate_car_package(
            include_bytes!("../../../../contracts/tiles/journal-diagnostics.tile"),
            crate::MAX_TOTAL_BYTES,
        )?;
        reg.diagnostic_initialized = true;
        let cid = &package.meta.manifest_cid;
        if reg.tiles.iter().any(|t| {
            (&t.active.manifest_cid == cid && t.is_suggested())
                || t.pending
                    .as_ref()
                    .is_some_and(|p| &p.package.manifest_cid == cid)
        }) {
            return Ok(());
        }
        if reg.tiles.iter().any(|t| &t.active.manifest_cid == cid) {
            return self.commit_registry(&reg);
        }
        let origin = TileOrigin::Bundled {
            filename_hint: "journal-diagnostics.tile".into(),
        };
        match self.import_locked(reg, package, origin, false, false, now_ms) {
            Ok(_) => Ok(()),
            Err(e) if e.code == TileReasonCode::LibraryQuotaExceeded => Ok(()),
            Err(e) => Err(e),
        }
    }

    fn import_locked(
        &self,
        committed: TilesRegistry,
        package: ValidatedPackage,
        origin: TileOrigin,
        stage_only: bool,
        pin: bool,
        now_ms: i64,
    ) -> Result<ImportResult, TileError> {
        check_new_tile_uniqueness(&committed, &package.meta.manifest_cid, &origin)?;
        if committed.tiles.len() >= MAX_LIBRARY_TILES {
            return Err(TileError::new(
                TileReasonCode::LibraryQuotaExceeded,
                format!("tile count reached {MAX_LIBRARY_TILES}"),
            ));
        }

        let tile_id = mint_unique_tile_id(&committed)?;
        let state = if stage_only {
            TileState::Suggested
        } else {
            TileState::Installed {
                pinned: pin,
                pinned_at_ms: pin.then_some(now_ms),
                installed_at_ms: now_ms,
            }
        };
        let record = TileRecord {
            read_policy: (!stage_only).then_some(crate::model::ReadPolicy::PersonalV1),
            tile_id,
            state,
            origin,
            active: package.meta.clone(),
            pending: None,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
        };

        let mut next = committed.clone();
        next.tiles.push(record.clone());
        next.tiles.sort_by(|a, b| a.tile_id.cmp(&b.tile_id));
        check_library_byte_quota(&next)?;

        self.publish_package_and_commit(&committed, &next, &package)?;
        Ok(ImportResult { record })
    }

    /// Approve a `Suggested` tile (`Suggested -> Installed`), optionally pinning it.
    pub fn approve_suggested(
        &self,
        tile_id: &str,
        pin: bool,
        now_ms: i64,
    ) -> Result<TileRecord, TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let _lock = self.acquire_lock()?;
        let mut next = self.read_registry_strict()?;
        let Some(record) = next.tiles.iter_mut().find(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        };
        if !record.is_suggested() {
            return Err(TileError::new(
                TileReasonCode::InvalidState,
                "tile is already added",
            ));
        }
        record.read_policy = Some(crate::model::ReadPolicy::PersonalV1);
        record.state = TileState::Installed {
            pinned: pin,
            pinned_at_ms: pin.then_some(now_ms),
            installed_at_ms: now_ms,
        };
        record.updated_at_ms = now_ms;
        let result = record.clone();
        self.commit_registry(&next)?;
        Ok(result)
    }

    /// Dismiss a `Suggested` tile and GC unreferenced manifests/blobs.
    pub fn dismiss_suggested(&self, tile_id: &str) -> Result<(), TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let _lock = self.acquire_lock()?;
        let mut next = self.read_registry_strict()?;
        let Some(pos) = next.tiles.iter().position(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        };
        if !next.tiles[pos].is_suggested() {
            return Err(TileError::new(
                TileReasonCode::InvalidState,
                "only suggested tiles can be dismissed; use remove for added tiles",
            ));
        }
        next.tiles.remove(pos);
        self.commit_registry(&next)?;
        self.gc_unreferenced_locked(&next)?;
        Ok(())
    }

    /// Toggle `pinned` on an `Installed` tile.
    pub fn set_pinned(
        &self,
        tile_id: &str,
        pinned: bool,
        now_ms: i64,
    ) -> Result<TileRecord, TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let _lock = self.acquire_lock()?;
        let mut next = self.read_registry_strict()?;
        let Some(record) = next.tiles.iter_mut().find(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        };
        match &mut record.state {
            TileState::Suggested => {
                return Err(TileError::new(
                    TileReasonCode::InvalidState,
                    "suggested tiles cannot be pinned before adding",
                ));
            }
            TileState::Installed {
                pinned: cur,
                pinned_at_ms,
                ..
            } => {
                if *cur != pinned {
                    *cur = pinned;
                    *pinned_at_ms = pinned.then_some(now_ms);
                    record.updated_at_ms = now_ms;
                }
            }
        }
        let result = record.clone();
        self.commit_registry(&next)?;
        Ok(result)
    }

    /// Stage an owner-supplied update (from `.tile` upload or completed ATProto
    /// `update/check`). Re-checks tile presence and cross-tile uniqueness under
    /// `registry.json.lock` so a concurrently removed tile is never resurrected.
    pub fn stage_owner_update(
        &self,
        tile_id: &str,
        package: ValidatedPackage,
        record_cid: Option<String>,
        handle_hint: Option<String>,
        now_ms: i64,
    ) -> Result<OwnerUpdateOutcome, TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let _lock = self.acquire_lock()?;
        let committed = self.read_registry_strict()?;
        let Some(pos) = committed.tiles.iter().position(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        };
        let existing = &committed.tiles[pos];
        if existing.active.manifest_cid == package.meta.manifest_cid {
            // Update ATProto checked timestamp/handle hint without staging a duplicate pending version.
            let mut next = committed.clone();
            if let TileOrigin::AtprotoRecord {
                fetched_at_ms,
                handle_hint: cur_handle,
                ..
            } = &mut next.tiles[pos].origin
            {
                *fetched_at_ms = now_ms;
                if handle_hint.is_some() {
                    *cur_handle = handle_hint;
                }
                self.commit_registry(&next)?;
            }
            return Ok(OwnerUpdateOutcome::Unchanged {
                record: next.tiles[pos].clone(),
            });
        }
        check_other_tile_active_cid(&committed, tile_id, &package.meta.manifest_cid)?;

        let mut next = committed.clone();
        let target = &mut next.tiles[pos];
        let replaced_suggested = target.is_suggested();
        if let TileOrigin::AtprotoRecord {
            fetched_at_ms,
            handle_hint: cur_handle,
            ..
        } = &mut target.origin
        {
            *fetched_at_ms = now_ms;
            if handle_hint.is_some() {
                *cur_handle = handle_hint;
            }
        }
        if replaced_suggested {
            target.active = package.meta.clone();
            target.pending = None;
            if let (TileOrigin::AtprotoRecord { record_cid: rc, .. }, Some(new_rc)) =
                (&mut target.origin, record_cid)
            {
                *rc = new_rc;
            }
        } else {
            target.pending = Some(PendingVersion {
                package: package.meta.clone(),
                record_cid,
                submitted_at_ms: now_ms,
                submitted_by: "owner".to_owned(),
            });
        }
        target.updated_at_ms = now_ms;
        check_library_byte_quota(&next)?;

        let out_record = next.tiles[pos].clone();
        self.publish_package_and_commit(&committed, &next, &package)?;
        self.gc_unreferenced_locked(&next)?;

        if replaced_suggested {
            Ok(OwnerUpdateOutcome::ReplacedSuggested { record: out_record })
        } else {
            Ok(OwnerUpdateOutcome::Staged { record: out_record })
        }
    }

    /// One-tap approve a tile's `pending` version (`active = pending`), preserving
    /// its KV store, re-verifying cross-tile `active.manifest_cid` uniqueness,
    /// and GC'ing replaced unreferenced manifests/blobs.
    pub fn approve_update(&self, tile_id: &str, now_ms: i64) -> Result<TileRecord, TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let _lock = self.acquire_lock()?;
        let committed = self.read_registry_strict()?;
        let Some(pos) = committed.tiles.iter().position(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        };
        let Some(pending) = committed.tiles[pos].pending.clone() else {
            return Err(TileError::new(
                TileReasonCode::InvalidState,
                "tile has no pending update",
            ));
        };
        // Crucial uniqueness re-check: another tile may have imported this exact
        // manifest_cid while it waited in `pending`.
        check_other_tile_active_cid(&committed, tile_id, &pending.package.manifest_cid)?;

        let mut next = committed.clone();
        let target = &mut next.tiles[pos];
        target.active = pending.package;
        target.read_policy = Some(crate::model::ReadPolicy::PersonalV1);
        target.pending = None;
        if let (TileOrigin::AtprotoRecord { record_cid, .. }, Some(new_rc)) =
            (&mut target.origin, pending.record_cid)
        {
            *record_cid = new_rc;
        }
        target.updated_at_ms = now_ms;
        let out_record = target.clone();
        self.commit_registry(&next)?;
        self.gc_unreferenced_locked(&next)?;
        Ok(out_record)
    }

    /// Discard a tile's `pending` version and GC unreferenced manifests/blobs.
    pub fn dismiss_update(&self, tile_id: &str, now_ms: i64) -> Result<TileRecord, TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let _lock = self.acquire_lock()?;
        let mut next = self.read_registry_strict()?;
        let Some(record) = next.tiles.iter_mut().find(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        };
        if record.pending.is_none() {
            return Err(TileError::new(
                TileReasonCode::InvalidState,
                "tile has no pending update",
            ));
        }
        record.pending = None;
        record.updated_at_ms = now_ms;
        let out_record = record.clone();
        self.commit_registry(&next)?;
        self.gc_unreferenced_locked(&next)?;
        Ok(out_record)
    }

    /// Remove an `Installed` tile, unlink its isolated store, and GC all
    /// unreferenced manifests, blobs, and orphaned store files.
    pub fn remove_tile(&self, tile_id: &str) -> Result<(), TileError> {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let _lock = self.acquire_lock()?;
        let mut next = self.read_registry_strict()?;
        let Some(pos) = next.tiles.iter().position(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        };
        if !next.tiles[pos].is_installed() {
            return Err(TileError::new(
                TileReasonCode::InvalidState,
                "use dismiss for suggested tiles",
            ));
        }
        next.tiles.remove(pos);
        self.commit_registry(&next)?;
        if probe_real_dir_chain(&self.root, &["tiles", "stores"]).unwrap_or(false)
            && let Ok(store_path) = join_safe_segment(
                &self.root.join("tiles").join("stores"),
                &format!("{tile_id}.json"),
            )
        {
            let _ = remove_entry_if_present(&store_path);
        }
        self.gc_unreferenced_locked(&next)?;
        Ok(())
    }

    /// Check `(authority_id, operation_id)` idempotency under `registry.json.lock`
    /// without building a package first (so staged retries succeed even after
    /// `tiles/staging/<upload_id>/` was deleted and even at `50/50` or `20/20` caps).
    pub fn lookup_agent_idempotency_locked(
        &self,
        authority_id: &str,
        operation_id: &str,
        op_kind: AgentOpKind,
        target_tile_id: Option<&str>,
        request_digest: &str,
    ) -> Result<Option<AgentSaveOutcome>, AgentSaveError> {
        let _lock = self.acquire_lock()?;
        let reg = self.read_registry_strict()?;
        check_idempotency(
            &reg,
            authority_id,
            operation_id,
            op_kind,
            target_tile_id,
            request_digest,
        )
    }

    /// Save a new agent-suggested tile (`Suggested`). Always enforces
    /// `idempotency` BEFORE pending/daily caps, and hides `existing_tile_id`
    /// when a duplicate `manifest_cid` belongs to a different owner/agent.
    pub fn save_agent_tile_with<F>(
        &self,
        caller: &AgentCaller<'_>,
        operation_id: Option<&str>,
        request_digest: &str,
        now: Timestamp,
        build_package: F,
    ) -> Result<AgentSaveOutcome, AgentSaveError>
    where
        F: FnOnce() -> Result<ValidatedPackage, TileError>,
    {
        let _lock = self.acquire_lock()?;
        let committed = self.read_registry_strict()?;

        if let Some(op_id) = operation_id
            && let Some(replay) = check_idempotency(
                &committed,
                caller.authority_id,
                op_id,
                AgentOpKind::SaveTile,
                None,
                request_digest,
            )?
        {
            return Ok(replay);
        }

        let pending_count = committed
            .tiles
            .iter()
            .filter(|t| t.is_suggested() && t.agent_authority_id() == Some(caller.authority_id))
            .count();
        if pending_count >= MAX_MCP_PENDING_PER_AGENT {
            return Err(AgentSaveError::PendingLimitReached {
                limit: MAX_MCP_PENDING_PER_AGENT,
            });
        }

        let (today, yesterday) = owner_day_pair(&self.root, now);
        check_daily_cap(&committed, caller.authority_id, &today)?;

        if committed.tiles.len() >= MAX_LIBRARY_TILES {
            return Err(TileError::new(
                TileReasonCode::LibraryQuotaExceeded,
                format!("tile count reached {MAX_LIBRARY_TILES}"),
            )
            .into());
        }

        let package = build_package()?;
        let origin = TileOrigin::Agent {
            authority_id: caller.authority_id.to_owned(),
            source_key: caller.source_key.to_owned(),
            label: caller.label.to_owned(),
        };
        if let Err(err) = check_new_tile_uniqueness(&committed, &package.meta.manifest_cid, &origin)
        {
            let same_maker = err
                .existing_tile_id()
                .and_then(|eid| committed.tiles.iter().find(|t| t.tile_id == eid))
                .is_some_and(|t| t.agent_authority_id() == Some(caller.authority_id));
            return Err(if same_maker {
                err
            } else {
                err.without_existing_id()
            }
            .into());
        }

        let now_ms = now.as_millisecond();
        let tile_id = mint_unique_tile_id(&committed)?;
        let record = TileRecord {
            read_policy: None,
            tile_id: tile_id.clone(),
            state: TileState::Suggested,
            origin,
            active: package.meta.clone(),
            pending: None,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
        };

        let mut next = committed.clone();
        next.tiles.push(record);
        next.tiles.sort_by(|a, b| a.tile_id.cmp(&b.tile_id));
        check_library_byte_quota(&next)?;

        bump_daily_saves(&mut next, caller.authority_id, &today, &yesterday)?;
        if let Some(op_id) = operation_id {
            push_idempotency_receipt(
                &mut next,
                AgentOpReceipt {
                    authority_id: caller.authority_id.to_owned(),
                    operation_id: op_id.to_owned(),
                    op_kind: AgentOpKind::SaveTile,
                    target_tile_id: None,
                    request_digest: request_digest.to_owned(),
                    tile_id: tile_id.clone(),
                    manifest_cid: package.meta.manifest_cid.clone(),
                    state: "suggested".to_owned(),
                    has_wasm_asset: package.meta.has_wasm_asset,
                    unchanged: false,
                    recorded_at_ms: now_ms,
                },
            );
        }

        self.publish_package_and_commit(&committed, &next, &package)?;
        Ok(AgentSaveOutcome {
            tile_id,
            manifest_cid: package.meta.manifest_cid,
            state: "suggested".to_owned(),
            has_wasm_asset: package.meta.has_wasm_asset,
            replay: false,
            unchanged: false,
        })
    }

    /// Submit a new version for an existing tile authored by `caller.authority_id`.
    /// Replaces unapproved `Suggested` in place or stages `pending` on `Installed`.
    /// Neither `replay` nor `unchanged` increments `daily_saves`.
    pub fn submit_agent_version_with<F>(
        &self,
        caller: &AgentCaller<'_>,
        tile_id: &str,
        operation_id: Option<&str>,
        request_digest: &str,
        now: Timestamp,
        build_package: F,
    ) -> Result<AgentSaveOutcome, AgentSaveError>
    where
        F: FnOnce() -> Result<ValidatedPackage, TileError>,
    {
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(TileReasonCode::TileNotFound, "tile not found").into());
        }
        let _lock = self.acquire_lock()?;
        let committed = self.read_registry_strict()?;

        if let Some(op_id) = operation_id
            && let Some(replay) = check_idempotency(
                &committed,
                caller.authority_id,
                op_id,
                AgentOpKind::SubmitTileVersion,
                Some(tile_id),
                request_digest,
            )?
        {
            return Ok(replay);
        }

        let Some(pos) = committed.tiles.iter().position(|t| t.tile_id == tile_id) else {
            return Err(TileError::new(TileReasonCode::TileNotFound, "tile not found").into());
        };
        if committed.tiles[pos].agent_authority_id() != Some(caller.authority_id) {
            return Err(TileError::new(
                TileReasonCode::MakerMismatch,
                "only the agent that suggested this tile may suggest updates for it",
            )
            .into());
        }

        let (today, yesterday) = owner_day_pair(&self.root, now);
        let package = build_package()?;
        let now_ms = now.as_millisecond();

        if committed.tiles[pos].active.manifest_cid == package.meta.manifest_cid {
            let state = committed.tiles[pos].state_token().to_owned();
            let mut next = committed.clone();
            if let Some(op_id) = operation_id {
                push_idempotency_receipt(
                    &mut next,
                    AgentOpReceipt {
                        authority_id: caller.authority_id.to_owned(),
                        operation_id: op_id.to_owned(),
                        op_kind: AgentOpKind::SubmitTileVersion,
                        target_tile_id: Some(tile_id.to_owned()),
                        request_digest: request_digest.to_owned(),
                        tile_id: tile_id.to_owned(),
                        manifest_cid: package.meta.manifest_cid.clone(),
                        state: state.clone(),
                        has_wasm_asset: package.meta.has_wasm_asset,
                        unchanged: true,
                        recorded_at_ms: now_ms,
                    },
                );
                self.commit_registry(&next)?;
            }
            return Ok(AgentSaveOutcome {
                tile_id: tile_id.to_owned(),
                manifest_cid: package.meta.manifest_cid,
                state,
                has_wasm_asset: package.meta.has_wasm_asset,
                replay: false,
                unchanged: true,
            });
        }

        check_daily_cap(&committed, caller.authority_id, &today)?;

        if let Err(err) =
            check_other_tile_active_cid(&committed, tile_id, &package.meta.manifest_cid)
        {
            let same_maker = err
                .existing_tile_id()
                .and_then(|eid| committed.tiles.iter().find(|t| t.tile_id == eid))
                .is_some_and(|t| t.agent_authority_id() == Some(caller.authority_id));
            return Err(if same_maker {
                err
            } else {
                err.without_existing_id()
            }
            .into());
        }

        let mut next = committed.clone();
        let target = &mut next.tiles[pos];
        if target.is_suggested() {
            target.active = package.meta.clone();
            target.pending = None;
        } else {
            target.pending = Some(PendingVersion {
                package: package.meta.clone(),
                record_cid: None,
                submitted_at_ms: now_ms,
                submitted_by: caller.authority_id.to_owned(),
            });
        }
        target.updated_at_ms = now_ms;
        let state = target.state_token().to_owned();
        check_library_byte_quota(&next)?;

        bump_daily_saves(&mut next, caller.authority_id, &today, &yesterday)?;
        if let Some(op_id) = operation_id {
            push_idempotency_receipt(
                &mut next,
                AgentOpReceipt {
                    authority_id: caller.authority_id.to_owned(),
                    operation_id: op_id.to_owned(),
                    op_kind: AgentOpKind::SubmitTileVersion,
                    target_tile_id: Some(tile_id.to_owned()),
                    request_digest: request_digest.to_owned(),
                    tile_id: tile_id.to_owned(),
                    manifest_cid: package.meta.manifest_cid.clone(),
                    state: state.clone(),
                    has_wasm_asset: package.meta.has_wasm_asset,
                    unchanged: false,
                    recorded_at_ms: now_ms,
                },
            );
        }

        self.publish_package_and_commit(&committed, &next, &package)?;
        self.gc_unreferenced_locked(&next)?;
        Ok(AgentSaveOutcome {
            tile_id: tile_id.to_owned(),
            manifest_cid: package.meta.manifest_cid,
            state,
            has_wasm_asset: package.meta.has_wasm_asset,
            replay: false,
            unchanged: false,
        })
    }

    /// Run reference-counted GC explicitly under `registry.json.lock` (used in
    /// tests and maintenance).
    pub fn gc_unreferenced(&self) -> Result<(), TileError> {
        let _lock = self.acquire_lock()?;
        let committed = self.read_registry_strict()?;
        self.gc_unreferenced_locked(&committed)
    }

    fn publish_package_and_commit(
        &self,
        committed: &TilesRegistry,
        next: &TilesRegistry,
        package: &ValidatedPackage,
    ) -> Result<(), TileError> {
        validate_registry(next).map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        let write_res = (|| -> Result<(), TileError> {
            let manifests_dir = ensure_real_dir_chain_0700(&self.root, &["tiles", "manifests"])
                .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
            let blobs_dir = ensure_real_dir_chain_0700(&self.root, &["tiles", "blobs"])
                .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;

            for (cid_str, data) in &package.blobs {
                let parsed = parse_cid_with_codec(cid_str, CidCodec::Raw)?;
                let path = join_safe_segment(&blobs_dir, cid_str)
                    .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
                refuse_existing_symlink(&path)
                    .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
                let reuse = matches!(
                    read_regular_nofollow_bounded(&path, MAX_ASSET_BYTES),
                    BoundedFileRead::Present(existing) if raw_cid(&existing) == parsed
                );
                if !reuse {
                    atomic_replace(&path, data, Self::binary_options()).map_err(|e| {
                        TileError::new(
                            TileReasonCode::StoreUnavailable,
                            format!("failed writing tile blob {cid_str}: {e}"),
                        )
                    })?;
                }
            }

            let manifest_parsed =
                parse_cid_with_codec(&package.meta.manifest_cid, CidCodec::Drisl)?;
            let manifest_file = format!("{}.cbor", package.meta.manifest_cid);
            let manifest_path = join_safe_segment(&manifests_dir, &manifest_file)
                .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
            refuse_existing_symlink(&manifest_path)
                .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
            let reuse_manifest = matches!(
                read_regular_nofollow_bounded(&manifest_path, MAX_MANIFEST_BYTES),
                BoundedFileRead::Present(existing) if drisl_cid(&existing) == manifest_parsed
            );
            if !reuse_manifest {
                atomic_replace(
                    &manifest_path,
                    &package.manifest_bytes,
                    Self::binary_options(),
                )
                .map_err(|e| {
                    TileError::new(
                        TileReasonCode::StoreUnavailable,
                        format!("failed writing tile manifest: {e}"),
                    )
                })?;
            }

            self.commit_registry(next)
        })();

        if let Err(err) = write_res {
            // Roll back any blobs/manifests staged during the failed publish so
            // zero dead unreferenced bytes leak on disk.
            let _ = self.gc_unreferenced_locked(committed);
            return Err(err);
        }
        Ok(())
    }

    fn commit_registry(&self, next: &TilesRegistry) -> Result<(), TileError> {
        validate_registry(next).map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        let tiles_dir = ensure_real_dir_chain_0700(&self.root, &["tiles"])
            .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        let path = join_safe_segment(&tiles_dir, "registry.json")
            .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        refuse_existing_symlink(&path)
            .map_err(|e| TileError::new(TileReasonCode::RegistryCorrupt, e))?;
        write_json(&path, next, Self::json_options()).map_err(|e| {
            TileError::new(
                TileReasonCode::StoreUnavailable,
                format!("failed committing tiles/registry.json: {e}"),
            )
        })
    }

    /// Synchronous reference-counted GC executed strictly while holding
    /// `tiles/registry.json.lock`.
    ///
    /// Checks `is_publication_candidate_name` BEFORE `is_incidental_file_name`
    /// so orphaned `.tmp_*tmp` / `.stage_*tmp` files are removed while OS files
    /// (`.DS_Store`, `Thumbs.db`, etc.) and `.lock` sidecars remain untouched.
    pub(crate) fn gc_unreferenced_locked(
        &self,
        committed: &TilesRegistry,
    ) -> Result<(), TileError> {
        let mut live_manifests: BTreeSet<String> = BTreeSet::new();
        let mut live_blobs: BTreeSet<String> = BTreeSet::new();
        let mut live_stores: BTreeSet<String> = BTreeSet::new();

        for tile in &committed.tiles {
            live_stores.insert(format!("{}.json", tile.tile_id));
            live_manifests.insert(format!("{}.cbor", tile.active.manifest_cid));
            for res in &tile.active.resources {
                live_blobs.insert(res.cid.clone());
            }
            if let Some(pending) = &tile.pending {
                live_manifests.insert(format!("{}.cbor", pending.package.manifest_cid));
                for res in &pending.package.resources {
                    live_blobs.insert(res.cid.clone());
                }
            }
        }

        sweep_flat_dir(&self.root, &["tiles", "manifests"], &live_manifests)?;
        sweep_flat_dir(&self.root, &["tiles", "blobs"], &live_blobs)?;
        sweep_flat_dir(&self.root, &["tiles", "stores"], &live_stores)?;
        Ok(())
    }
}

fn sweep_flat_dir(
    root: &Path,
    components: &[&str],
    live_names: &BTreeSet<String>,
) -> Result<(), TileError> {
    let exists = probe_real_dir_chain(root, components)
        .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
    if !exists {
        return Ok(());
    }
    let mut target_dir = root.to_path_buf();
    for &part in components {
        target_dir = join_safe_segment(&target_dir, part)
            .map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
    }
    let entries = fs::read_dir(&target_dir).map_err(|e| {
        TileError::new(
            TileReasonCode::StoreUnavailable,
            format!("read dir failed: {e}"),
        )
    })?;
    for entry in entries {
        let entry = entry.map_err(|e| {
            TileError::new(
                TileReasonCode::StoreUnavailable,
                format!("dir entry failed: {e}"),
            )
        })?;
        let os_name = entry.file_name();
        let Some(name) = os_name.to_str() else {
            continue;
        };
        let ftype = entry.file_type().map_err(|e| {
            TileError::new(
                TileReasonCode::StoreUnavailable,
                format!("file_type failed: {e}"),
            )
        })?;
        // Never unlink directories or follow symlinks.
        if ftype.is_symlink() || ftype.is_dir() {
            continue;
        }
        // Check publication candidate BEFORE is_incidental_file_name because
        // is_incidental_file_name returns true for publication candidates too.
        if is_publication_candidate_name(&os_name) {
            let _ = remove_entry_if_present(&entry.path());
            continue;
        }
        if name.ends_with(".lock") || is_incidental_file_name(&os_name) {
            continue;
        }
        if !live_names.contains(name) {
            let _ = remove_entry_if_present(&entry.path());
        }
    }
    Ok(())
}

fn check_new_tile_uniqueness(
    reg: &TilesRegistry,
    manifest_cid: &str,
    origin: &TileOrigin,
) -> Result<(), TileError> {
    if let Some(existing) = reg
        .tiles
        .iter()
        .find(|t| t.active.manifest_cid == manifest_cid)
    {
        return Err(TileError::duplicate(&existing.tile_id));
    }
    if let TileOrigin::AtprotoRecord { did, rkey, .. } = origin
        && let Some(existing) = reg.tiles.iter().find(|t| {
            matches!(
                &t.origin,
                TileOrigin::AtprotoRecord { did: d, rkey: r, .. } if d == did && r == rkey
            )
        })
    {
        return Err(TileError::duplicate(&existing.tile_id));
    }
    Ok(())
}

fn check_other_tile_active_cid(
    reg: &TilesRegistry,
    tile_id: &str,
    manifest_cid: &str,
) -> Result<(), TileError> {
    if let Some(existing) = reg
        .tiles
        .iter()
        .find(|t| t.tile_id != tile_id && t.active.manifest_cid == manifest_cid)
    {
        return Err(TileError::duplicate(&existing.tile_id));
    }
    Ok(())
}

fn check_library_byte_quota(reg: &TilesRegistry) -> Result<(), TileError> {
    let mut manifests: BTreeMap<&str, u64> = BTreeMap::new();
    let mut blobs: BTreeMap<&str, u64> = BTreeMap::new();
    for tile in &reg.tiles {
        manifests.insert(
            tile.active.manifest_cid.as_str(),
            tile.active.manifest_bytes,
        );
        for res in &tile.active.resources {
            blobs.insert(res.cid.as_str(), res.size);
        }
        if let Some(pending) = &tile.pending {
            manifests.insert(
                pending.package.manifest_cid.as_str(),
                pending.package.manifest_bytes,
            );
            for res in &pending.package.resources {
                blobs.insert(res.cid.as_str(), res.size);
            }
        }
    }
    let total: u64 = manifests
        .values()
        .chain(blobs.values())
        .copied()
        .fold(0u64, u64::saturating_add);
    if total > MAX_LIBRARY_BYTES {
        return Err(TileError::new(
            TileReasonCode::LibraryQuotaExceeded,
            format!("total stored tile bytes {total} exceed {MAX_LIBRARY_BYTES}"),
        ));
    }
    Ok(())
}

fn mint_unique_tile_id(reg: &TilesRegistry) -> Result<String, TileError> {
    for _ in 0..16 {
        let candidate =
            mint_tile_id().map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
        if !reg.tiles.iter().any(|t| t.tile_id == candidate) {
            return Ok(candidate);
        }
    }
    Err(TileError::new(
        TileReasonCode::StoreUnavailable,
        "could not allocate unique tile identifier",
    ))
}

fn check_idempotency(
    reg: &TilesRegistry,
    authority_id: &str,
    operation_id: &str,
    op_kind: AgentOpKind,
    target_tile_id: Option<&str>,
    request_digest: &str,
) -> Result<Option<AgentSaveOutcome>, AgentSaveError> {
    let Some(receipt) = reg
        .idempotency
        .iter()
        .find(|r| r.authority_id == authority_id && r.operation_id == operation_id)
    else {
        return Ok(None);
    };
    if receipt.op_kind != op_kind
        || receipt.target_tile_id.as_deref() != target_tile_id
        || receipt.request_digest != request_digest
    {
        return Err(AgentSaveError::OperationConflict);
    }
    Ok(Some(AgentSaveOutcome {
        tile_id: receipt.tile_id.clone(),
        manifest_cid: receipt.manifest_cid.clone(),
        state: receipt.state.clone(),
        has_wasm_asset: receipt.has_wasm_asset,
        replay: true,
        unchanged: receipt.unchanged,
    }))
}

fn push_idempotency_receipt(reg: &mut TilesRegistry, receipt: AgentOpReceipt) {
    reg.idempotency.push(receipt);
    if reg.idempotency.len() > MAX_IDEMPOTENCY_RECEIPTS {
        let drop_n = reg.idempotency.len() - MAX_IDEMPOTENCY_RECEIPTS;
        reg.idempotency.drain(0..drop_n);
    }
}

fn owner_day_pair(root: &Path, now: Timestamp) -> (String, String) {
    let zone = solstone_core_journal_config::owner_zone(root);
    let local = now.to_zoned_datetime(zone);
    let today_date = local.date();
    let today = solstone_core_time::day_key(today_date);
    let yesterday = today_date
        .yesterday()
        .map(solstone_core_time::day_key)
        .unwrap_or_else(|_| today.clone());
    (today, yesterday)
}

fn check_daily_cap(
    reg: &TilesRegistry,
    authority_id: &str,
    today: &str,
) -> Result<(), AgentSaveError> {
    let count = reg
        .daily_saves
        .iter()
        .find(|r| r.authority_id == authority_id && r.day == today)
        .map_or(0, |r| r.count);
    if count >= MAX_MCP_DAILY_SAVES_PER_AGENT {
        return Err(AgentSaveError::DailyLimitReached {
            limit: MAX_MCP_DAILY_SAVES_PER_AGENT,
        });
    }
    Ok(())
}

fn bump_daily_saves(
    reg: &mut TilesRegistry,
    authority_id: &str,
    today: &str,
    yesterday: &str,
) -> Result<(), AgentSaveError> {
    // Keep strictly today and yesterday so forward clock jumps never strand rows.
    reg.daily_saves
        .retain(|r| r.day == today || r.day == yesterday);
    if let Some(row) = reg
        .daily_saves
        .iter_mut()
        .find(|r| r.authority_id == authority_id && r.day == today)
    {
        if row.count >= MAX_MCP_DAILY_SAVES_PER_AGENT {
            return Err(AgentSaveError::DailyLimitReached {
                limit: MAX_MCP_DAILY_SAVES_PER_AGENT,
            });
        }
        row.count += 1;
    } else {
        if reg.daily_saves.len() >= MAX_DAILY_SAVE_ROWS {
            return Err(AgentSaveError::DailyLimitReached {
                limit: MAX_MCP_DAILY_SAVES_PER_AGENT,
            });
        }
        reg.daily_saves.push(DailySaveCount {
            authority_id: authority_id.to_owned(),
            day: today.to_owned(),
            count: 1,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{InlineManifestInput, InlineResourceInput, build_inline_masl_package};

    #[test]
    fn bundled_archive_is_unpinned_once_and_survives_as_a_removal() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let existing = store
            .import_owner_package(
                make_pkg("existing", b"old", None),
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                true,
                1,
            )
            .unwrap()
            .record;
        let kv = crate::kv::TileKvStore::new(tmp.path());
        kv.put(&existing.tile_id, None, "theme", "dark").unwrap();
        let initial = crate::pins::snapshot_from_registry(&store.read_registry_strict().unwrap());
        store.ensure_diagnostic(2).unwrap();
        store.ensure_diagnostic(3).unwrap();
        let reg = store.read_registry_strict().unwrap();
        assert_eq!(reg.tiles.len(), 2);
        assert_eq!(crate::pins::snapshot_from_registry(&reg), initial);
        let row = reg
            .tiles
            .iter()
            .find(|r| matches!(r.origin, TileOrigin::Bundled { .. }))
            .unwrap();
        assert!(row.is_installed() && !row.is_pinned());
        assert_eq!(row.read_policy, Some(crate::model::ReadPolicy::PersonalV1));
        store.remove_tile(&row.tile_id).unwrap();
        let restarted = RegistryStore::new(tmp.path());
        restarted.ensure_diagnostic(4).unwrap();
        assert_eq!(
            restarted.read_registry_strict().unwrap().tiles,
            vec![existing.clone()]
        );
        assert_eq!(
            kv.get(&existing.tile_id, None, "theme").unwrap().as_deref(),
            Some("dark")
        );
    }

    #[test]
    fn bundled_resources_match_sources() {
        let pkg = crate::manifest::validate_car_package(
            include_bytes!("../../../../contracts/tiles/journal-diagnostics.tile"),
            crate::MAX_TOTAL_BYTES,
        )
        .unwrap();
        let sources: &[&[u8]] = &[
            include_bytes!("../../../../contracts/tiles/client/solstone-tile.js"),
            include_bytes!("../../../../contracts/tiles/diagnostic/index.html"),
            include_bytes!("../../../../contracts/tiles/diagnostic/icon.png"),
            include_bytes!("../../../../contracts/tiles/diagnostic/style.css"),
            include_bytes!("../../../../contracts/tiles/diagnostic/app.js"),
            include_bytes!("../../../../contracts/tiles/diagnostic/lib/diagnostics.js"),
        ];
        assert_eq!(pkg.blobs.len(), sources.len());
        for source in sources {
            assert!(
                pkg.blobs.values().any(|v| v.as_slice() == *source),
                "repack with contracts/tiles/pack-diagnostic.py"
            );
        }
    }

    fn make_pkg(name: &str, html: &[u8], shared: Option<&[u8]>) -> ValidatedPackage {
        let mut resources = vec![InlineResourceInput {
            path: "/".into(),
            content_type: "text/html; charset=utf-8".into(),
            headers: BTreeMap::new(),
            bytes: html.to_vec(),
        }];
        if let Some(bytes) = shared {
            resources.push(InlineResourceInput {
                path: "/shared.txt".into(),
                content_type: "text/plain".into(),
                headers: BTreeMap::new(),
                bytes: bytes.to_vec(),
            });
        }
        build_inline_masl_package(
            InlineManifestInput {
                name: name.into(),
                ..Default::default()
            },
            resources,
            1024 * 1024,
        )
        .unwrap()
    }

    #[test]
    fn absent_dir_creates_nothing_and_corrupt_or_empty_registry_fails_closed() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        assert!(store.read_registry_strict().unwrap().tiles.is_empty());
        assert!(!tmp.path().join("tiles").exists());

        // 0-byte, whitespace, and malformed JSON fail closed without touching file.
        fs::create_dir_all(tmp.path().join("tiles")).unwrap();
        let reg_path = tmp.path().join("tiles/registry.json");
        for bad in [&b""[..], &b"   \n\t "[..], &b"{not-json"[..]] {
            fs::write(&reg_path, bad).unwrap();
            assert_eq!(
                store.read_registry_strict().unwrap_err().code,
                TileReasonCode::RegistryCorrupt
            );
            assert_eq!(fs::read(&reg_path).unwrap(), bad);
        }

        // File sitting at `tiles` fails closed.
        let tmp2 = tempfile::tempdir().unwrap();
        fs::write(tmp2.path().join("tiles"), b"not a dir").unwrap();
        assert_eq!(
            RegistryStore::new(tmp2.path())
                .read_registry_strict()
                .unwrap_err()
                .code,
            TileReasonCode::RegistryCorrupt
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_at_registry_and_dirs_fail_closed() {
        use std::os::unix::fs::symlink;

        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("tiles")).unwrap();
        let reg = tmp.path().join("tiles/registry.json");
        // Dangling symlink
        symlink(tmp.path().join("missing.json"), &reg).unwrap();
        assert_eq!(
            RegistryStore::new(tmp.path())
                .read_registry_strict()
                .unwrap_err()
                .code,
            TileReasonCode::RegistryCorrupt
        );
        // Live symlink
        let outside = tmp.path().join("outside.json");
        fs::write(&outside, r#"{"schema":1,"tiles":[]}"#).unwrap();
        fs::remove_file(&reg).unwrap();
        symlink(&outside, &reg).unwrap();
        assert_eq!(
            RegistryStore::new(tmp.path())
                .read_registry_strict()
                .unwrap_err()
                .code,
            TileReasonCode::RegistryCorrupt
        );
        // In-root symlinked tiles/ directory also fails closed.
        let real_dir = tmp.path().join("other-tiles");
        fs::create_dir_all(&real_dir).unwrap();
        fs::write(real_dir.join("registry.json"), r#"{"schema":1,"tiles":[]}"#).unwrap();
        fs::remove_dir_all(tmp.path().join("tiles")).unwrap();
        symlink(&real_dir, tmp.path().join("tiles")).unwrap();
        assert_eq!(
            RegistryStore::new(tmp.path())
                .read_registry_strict()
                .unwrap_err()
                .code,
            TileReasonCode::RegistryCorrupt
        );
    }

    #[test]
    fn update_approve_duplicate_active_cid_refuses_without_corrupting_registry() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let shared = b"shared-payload";
        let pkg_a1 = make_pkg("Tile A", b"<h1>a1</h1>", Some(shared));
        let pkg_x = make_pkg("Tile X", b"<h1>x</h1>", Some(shared));
        let shared_cid = raw_cid(shared).to_canonical_string();
        let a1_html_cid = raw_cid(b"<h1>a1</h1>").to_canonical_string();

        let a = store
            .import_owner_package(
                pkg_a1,
                TileOrigin::OwnerFile {
                    filename_hint: Some("a.tile".into()),
                },
                false,
                true,
                1_000,
            )
            .unwrap()
            .record;
        // Stage X as pending on A.
        store
            .stage_owner_update(&a.tile_id, pkg_x.clone(), None, None, 2_000)
            .unwrap();
        // Import X as active on tile B.
        let b = store
            .import_owner_package(
                pkg_x,
                TileOrigin::OwnerFile {
                    filename_hint: Some("x.tile".into()),
                },
                false,
                false,
                3_000,
            )
            .unwrap()
            .record;

        // Approving A's pending X MUST return DuplicateTile naming B and keep registry valid.
        let err = store.approve_update(&a.tile_id, 4_000).unwrap_err();
        assert_eq!(err.code, TileReasonCode::DuplicateTile);
        assert_eq!(err.existing_tile_id(), Some(b.tile_id.as_str()));
        let reg = store
            .read_registry_strict()
            .expect("registry remains valid");
        assert_eq!(reg.tiles.len(), 2);

        // Removing B preserves shared blob because A still references it; A's unique blob intact.
        store.remove_tile(&b.tile_id).unwrap();
        assert!(store.read_blob_bytes(&shared_cid).is_ok());
        assert!(store.read_blob_bytes(&a1_html_cid).is_ok());

        // Now approving A's pending X succeeds and GCs a1's unique HTML blob.
        store.approve_update(&a.tile_id, 5_000).unwrap();
        assert!(store.read_blob_bytes(&a1_html_cid).is_err());
        assert!(store.read_blob_bytes(&shared_cid).is_ok());
    }

    #[test]
    fn gc_removes_orphaned_publication_candidates_but_keeps_ds_store_and_lock() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let pkg = make_pkg("One", b"<h1>one</h1>", None);
        let _ = store
            .import_owner_package(
                pkg,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap();
        let blobs = tmp.path().join("tiles/blobs");
        let tmp_cand = blobs.join(".tmp_999_1.tmp");
        let stage_cand = blobs.join(".stage_999_1.tmp");
        let ds_store = blobs.join(".DS_Store");
        let lock_file = blobs.join("keep.lock");
        let orphan_blob = blobs.join("orphan_dead_blob");
        for p in [&tmp_cand, &stage_cand, &ds_store, &lock_file, &orphan_blob] {
            fs::write(p, b"x").unwrap();
        }
        store.gc_unreferenced().unwrap();
        assert!(!tmp_cand.exists(), "orphan .tmp candidate must be removed");
        assert!(
            !stage_cand.exists(),
            "orphan .stage candidate must be removed"
        );
        assert!(!orphan_blob.exists(), "orphan blob must be removed");
        assert!(ds_store.exists(), ".DS_Store must be spared");
        assert!(lock_file.exists(), ".lock must be spared");
    }

    #[test]
    fn read_back_detects_single_bit_corruption() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let html = b"<h1>integrity</h1>";
        let pkg = make_pkg("Bit", html, None);
        let mcid = pkg.meta.manifest_cid.clone();
        let bcid = raw_cid(html).to_canonical_string();
        store
            .import_owner_package(
                pkg,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap();
        assert_eq!(store.read_blob_bytes(&bcid).unwrap(), html);

        let bpath = tmp.path().join("tiles/blobs").join(&bcid);
        let mut raw = fs::read(&bpath).unwrap();
        raw[0] ^= 0x01;
        fs::write(&bpath, raw).unwrap();
        assert_eq!(
            store.read_blob_bytes(&bcid).unwrap_err().code,
            TileReasonCode::AssetCorrupt
        );

        let mpath = tmp
            .path()
            .join("tiles/manifests")
            .join(format!("{mcid}.cbor"));
        let mut mraw = fs::read(&mpath).unwrap();
        mraw[0] ^= 0x01;
        fs::write(&mpath, mraw).unwrap();
        assert_eq!(
            store.read_manifest_bytes(&mcid).unwrap_err().code,
            TileReasonCode::AssetCorrupt
        );
    }

    #[test]
    fn agent_idempotency_replay_works_at_cap_and_hides_cross_agent_duplicate_id() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let alice = AgentCaller {
            authority_id: "oauth:alice",
            source_key: "sk_alice",
            label: "Alice",
        };
        let bob = AgentCaller {
            authority_id: "oauth:bob",
            source_key: "sk_bob",
            label: "Bob",
        };
        let digest = "a".repeat(64);
        let first = store
            .save_agent_tile_with(&alice, Some("op-1"), &digest, now, || {
                Ok(make_pkg("T0", b"<h1>0</h1>", None))
            })
            .unwrap();
        assert!(!first.replay);

        // Bob trying to save identical content gets DuplicateTile WITHOUT Alice's tile_id.
        let bob_dup = store
            .save_agent_tile_with(&bob, Some("op-1"), &digest, now, || {
                Ok(make_pkg("T0", b"<h1>0</h1>", None))
            })
            .unwrap_err();
        match bob_dup {
            AgentSaveError::Tile(err) => {
                assert_eq!(err.code, TileReasonCode::DuplicateTile);
                assert_eq!(err.existing_tile_id(), None);
            }
            other => panic!("expected redacted DuplicateTile, got {other:?}"),
        }

        // Fill Alice to 20 pending suggestions.
        for i in 1..MAX_MCP_PENDING_PER_AGENT {
            let html = format!("<h1>{i}</h1>");
            store
                .save_agent_tile_with(&alice, None, &"b".repeat(64), now, || {
                    Ok(make_pkg(&format!("T{i}"), html.as_bytes(), None))
                })
                .unwrap();
        }
        // New save fails with PendingLimitReached.
        assert!(matches!(
            store.save_agent_tile_with(&alice, Some("op-new"), &"c".repeat(64), now, || {
                Ok(make_pkg("Overflow", b"<h1>over</h1>", None))
            }),
            Err(AgentSaveError::PendingLimitReached { .. })
        ));
        // Replay of op-1 with matching digest STILL succeeds at 20/20!
        let replay = store
            .save_agent_tile_with(&alice, Some("op-1"), &digest, now, || {
                panic!("replay must not rebuild package")
            })
            .unwrap();
        assert!(replay.replay);
        assert_eq!(replay.tile_id, first.tile_id);

        // Mismatched digest returns OperationConflict.
        assert_eq!(
            store.save_agent_tile_with(&alice, Some("op-1"), &"d".repeat(64), now, || {
                panic!("conflict must not rebuild package")
            }),
            Err(AgentSaveError::OperationConflict)
        );
    }
}
