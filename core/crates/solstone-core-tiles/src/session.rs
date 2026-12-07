// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! In-memory, structurally read-only tile session table.
//!
//! A [`TileSession`] holds only `(session_id, tile_id, manifest_cid, timestamps)` —
//! never dashboard session cookies, agent tokens, journal write handles, or raw URLs.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{TileError, TileReasonCode};
use crate::model::{is_valid_session_id, is_valid_tile_id, mint_session_id};
use crate::store::RegistryStore;
use crate::{MAX_SESSIONS, SESSION_IDLE_TTL_MS};

/// One live read-only tile session bound to an exact installed `(tile_id, manifest_cid)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSession {
    pub session_id: String,
    pub tile_id: String,
    pub manifest_cid: String,
    pub created_at_ms: i64,
    pub last_active_ms: i64,
}

/// Bounded in-memory table of active tile sessions (`MAX_SESSIONS = 16`, 30-min idle TTL).
#[derive(Debug, Default)]
pub struct TileSessionTable {
    sessions: BTreeMap<String, TileSession>,
}

impl TileSessionTable {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sessions: BTreeMap::new(),
        }
    }

    /// Prune any session idle longer than [`SESSION_IDLE_TTL_MS`].
    pub fn prune_idle(&mut self, now_ms: i64) {
        self.sessions
            .retain(|_, s| now_ms.saturating_sub(s.last_active_ms) <= SESSION_IDLE_TTL_MS);
    }

    /// Open a new session for an `Installed` tile (refuses `Suggested` with `409 invalid_state`).
    pub fn open(
        &mut self,
        journal_root: &Path,
        tile_id: &str,
        now_ms: i64,
    ) -> Result<TileSession, TileError> {
        self.prune_idle(now_ms);
        if !is_valid_tile_id(tile_id) {
            return Err(TileError::new(
                TileReasonCode::TileNotFound,
                "tile not found",
            ));
        }
        let store = RegistryStore::new(journal_root);
        let tile = store.get_tile(tile_id)?;
        if !tile.is_installed() {
            return Err(TileError::new(
                TileReasonCode::InvalidState,
                "suggested tiles cannot be opened until added",
            ));
        }
        if self.sessions.len() >= MAX_SESSIONS {
            return Err(TileError::new(
                TileReasonCode::SessionLimit,
                format!("at most {MAX_SESSIONS} tile sessions may be open"),
            ));
        }
        let session_id =
            mint_session_id().map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
        let session = TileSession {
            session_id: session_id.clone(),
            tile_id: tile.tile_id,
            manifest_cid: tile.active.manifest_cid,
            created_at_ms: now_ms,
            last_active_ms: now_ms,
        };
        self.sessions.insert(session_id, session.clone());
        Ok(session)
    }

    /// Close one open session explicitly. Returns `true` if a session existed.
    pub fn close(&mut self, session_id: &str) -> bool {
        if !is_valid_session_id(session_id) {
            return false;
        }
        self.sessions.remove(session_id).is_some()
    }

    /// Immediately invalidate all open sessions bound to `tile_id` (called on
    /// `remove` and `update/approve`).
    pub fn invalidate_tile(&mut self, tile_id: &str) -> usize {
        let before = self.sessions.len();
        self.sessions.retain(|_, s| s.tile_id != tile_id);
        before - self.sessions.len()
    }

    /// Look up `session_id`, enforce idle TTL, and re-verify against the live
    /// `tiles/registry.json`.
    ///
    /// Crucial polarity: if `tiles/registry.json` is corrupt/unreadable,
    /// returns `Err(RegistryCorrupt)` (`503`) **without** evicting the session.
    /// If the tile was removed, is no longer `Installed`, or updated to a new
    /// `manifest_cid`, evicts the session and returns `Err(SessionNotFound)` (`404`).
    pub fn verify_live(
        &mut self,
        journal_root: &Path,
        session_id: &str,
        now_ms: i64,
    ) -> Result<TileSession, TileError> {
        self.prune_idle(now_ms);
        if !is_valid_session_id(session_id) {
            return Err(TileError::new(
                TileReasonCode::SessionNotFound,
                "unknown tile session",
            ));
        }
        let snapshot = self.sessions.get(session_id).cloned().ok_or_else(|| {
            TileError::new(TileReasonCode::SessionNotFound, "tile session not found")
        })?;
        let reg = RegistryStore::new(journal_root).read_registry_strict()?;
        let still_matches = reg.tiles.iter().any(|t| {
            t.tile_id == snapshot.tile_id
                && t.is_installed()
                && t.active.manifest_cid == snapshot.manifest_cid
        });
        if !still_matches {
            self.sessions.remove(session_id);
            return Err(TileError::new(
                TileReasonCode::SessionNotFound,
                "tile was removed or updated",
            ));
        }
        if let Some(entry) = self.sessions.get_mut(session_id) {
            entry.last_active_ms = now_ms;
            return Ok(entry.clone());
        }
        Err(TileError::new(
            TileReasonCode::SessionNotFound,
            "tile session not found",
        ))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{InlineManifestInput, InlineResourceInput, build_inline_masl_package};
    use crate::model::TileOrigin;
    use std::collections::BTreeMap;

    #[test]
    fn corrupt_registry_returns_503_without_evicting_session() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let pkg = build_inline_masl_package(
            InlineManifestInput {
                name: "S".into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                headers: BTreeMap::new(),
                bytes: b"<h1>s</h1>".to_vec(),
            }],
            1024 * 1024,
        )
        .unwrap();
        let rec = store
            .import_owner_package(
                pkg,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap()
            .record;
        let mut table = TileSessionTable::new();
        let sess = table.open(tmp.path(), &rec.tile_id, 100).unwrap();

        let reg_path = tmp.path().join("tiles/registry.json");
        let saved = std::fs::read(&reg_path).unwrap();
        std::fs::write(&reg_path, b"corrupt").unwrap();
        assert_eq!(
            table
                .verify_live(tmp.path(), &sess.session_id, 200)
                .unwrap_err()
                .code,
            TileReasonCode::RegistryCorrupt
        );
        // Session was NOT evicted during corruption!
        assert_eq!(table.len(), 1);

        // Once restored, the session resumes cleanly.
        std::fs::write(&reg_path, saved).unwrap();
        assert!(table.verify_live(tmp.path(), &sess.session_id, 300).is_ok());

        // Removing the tile DOES evict the session.
        store.remove_tile(&rec.tile_id).unwrap();
        assert_eq!(
            table
                .verify_live(tmp.path(), &sess.session_id, 400)
                .unwrap_err()
                .code,
            TileReasonCode::SessionNotFound
        );
        assert!(table.is_empty());
    }
}
