// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! In-memory, structurally read-only tile session table.
//!
//! A [`TileSession`] holds only `(session_id, tile_id, manifest_cid, the dashboard
//! lock revision it opened under, timestamps)` — never dashboard session cookies,
//! agent tokens, journal write handles, or raw URLs.
//!
//! A session is bound to the dashboard-lock policy revision current when it
//! opened. Any later read under a different revision (lock turned on or off,
//! PIN or timeout changed, a host CLI reset) evicts it with `session_not_found`,
//! so a native app closes the tile the next time the tile reads. An unreadable
//! policy refuses the read with `store_unavailable` without evicting, the same
//! polarity as a corrupt registry: no read succeeds, and a transient failure
//! doesn't close every open tile.

use std::collections::BTreeMap;
use std::path::Path;

use solstone_core_journal_config::dashboard_lock;

use crate::error::{TileError, TileReasonCode};
use crate::model::{is_valid_session_id, is_valid_tile_id, mint_session_id};
use crate::store::RegistryStore;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Default)]
struct Activity {
    in_flight: usize,
    window: Option<Instant>,
    started: usize,
    counts: BTreeMap<&'static str, u64>,
    last_errors: std::collections::VecDeque<String>,
    bytes: u64,
}

#[derive(Debug)]
pub struct ReadPermit(Arc<Mutex<Activity>>);

impl ReadPermit {
    pub fn record(&self, op: &'static str, bytes: usize, error: Option<&str>) {
        if let Ok(mut usage) = self.0.lock() {
            *usage.counts.entry(op).or_default() += 1;
            usage.bytes = usage.bytes.saturating_add(bytes as u64);
            if let Some(code) = error {
                if usage.last_errors.len() == 8 {
                    usage.last_errors.pop_front();
                }
                usage.last_errors.push_back(code.to_owned());
            }
        }
    }
}

impl Drop for ReadPermit {
    fn drop(&mut self) {
        if let Ok(mut usage) = self.0.lock() {
            usage.in_flight -= 1;
        }
    }
}

impl TileSession {
    pub fn begin_read(&self) -> Option<ReadPermit> {
        let mut usage = self.activity.lock().ok()?;
        if usage
            .window
            .is_none_or(|start| start.elapsed() >= Duration::from_secs(1))
        {
            usage.window = Some(Instant::now());
            usage.started = 0;
        }
        if usage.in_flight >= 4 || usage.started >= 64 {
            return None;
        }
        usage.started += 1;
        usage.in_flight += 1;
        Some(ReadPermit(Arc::clone(&self.activity)))
    }
}
use crate::{MAX_SESSIONS, SESSION_IDLE_TTL_MS};

/// One live read-only tile session bound to an exact installed `(tile_id, manifest_cid)`.
#[derive(Debug, Clone)]
pub struct TileSession {
    activity: Arc<Mutex<Activity>>,
    pub session_id: String,
    pub tile_id: String,
    pub manifest_cid: String,
    /// Dashboard-lock policy revision at open (`"off"` when no lock is set).
    pub dashboard_lock_revision: String,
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
        if !tile.is_installed() || tile.read_policy != Some(crate::model::ReadPolicy::PersonalV1) {
            return Err(TileError::new(
                TileReasonCode::InvalidState,
                "this tile requires owner approval",
            ));
        }
        if self.sessions.len() >= MAX_SESSIONS {
            return Err(TileError::new(
                TileReasonCode::SessionLimit,
                format!("at most {MAX_SESSIONS} tile sessions may be open"),
            ));
        }
        let dashboard_lock_revision = current_dashboard_lock_revision(journal_root)?;
        let session_id =
            mint_session_id().map_err(|e| TileError::new(TileReasonCode::StoreUnavailable, e))?;
        let session = TileSession {
            activity: Arc::default(),
            session_id: session_id.clone(),
            tile_id: tile.tile_id,
            manifest_cid: tile.active.manifest_cid,
            dashboard_lock_revision,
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
    /// The same happens when the dashboard-lock revision differs from the one the
    /// session opened under. An unreadable lock policy returns
    /// `Err(StoreUnavailable)` (`503`) without evicting.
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
                && t.read_policy == Some(crate::model::ReadPolicy::PersonalV1)
                && t.active.manifest_cid == snapshot.manifest_cid
        });
        if !still_matches {
            self.sessions.remove(session_id);
            return Err(TileError::new(
                TileReasonCode::SessionNotFound,
                "tile was removed or updated",
            ));
        }
        // Fail closed without evicting: an unreadable policy refuses this read
        // (`503`), and the comparison below runs again once it reads.
        let current_lock = current_dashboard_lock_revision(journal_root)?;
        if current_lock != snapshot.dashboard_lock_revision {
            self.sessions.remove(session_id);
            return Err(TileError::new(
                TileReasonCode::SessionNotFound,
                "dashboard lock changed",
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

    /// Reserve before queueing a blocking job. This grants no read authority.
    pub fn reserve(&self, id: &str) -> Result<ReadPermit, TileError> {
        self.sessions
            .get(id)
            .ok_or_else(|| {
                TileError::new(TileReasonCode::SessionNotFound, "tile session not found")
            })?
            .begin_read()
            .ok_or_else(|| TileError::new(TileReasonCode::SessionLimit, "tile busy"))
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

/// The dashboard-lock policy revision now, or an error when it can't be read.
fn current_dashboard_lock_revision(journal_root: &Path) -> Result<String, TileError> {
    let policy = dashboard_lock::read(journal_root).map_err(|_| {
        TileError::new(
            TileReasonCode::StoreUnavailable,
            "dashboard lock policy unreadable",
        )
    })?;
    Ok(dashboard_lock::revision(policy.as_ref()).to_owned())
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

    fn install_test_tile(journal: &Path) -> String {
        let pkg = build_inline_masl_package(
            InlineManifestInput {
                name: "L".into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                headers: BTreeMap::new(),
                bytes: b"<h1>l</h1>".to_vec(),
            }],
            1024 * 1024,
        )
        .unwrap();
        RegistryStore::new(journal)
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
            .record
            .tile_id
    }

    fn write_lock_policy(journal: &Path, revision: &str) {
        let verifier = format!(
            "$argon2id$v=19$m=19456,t=2,p=1${}${}",
            "A".repeat(22),
            "A".repeat(43)
        );
        let config = serde_json::json!({
            "dashboard_lock": {
                "revision": revision,
                "timeout_seconds": 300,
                "verifier": verifier,
            }
        });
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(journal.join("config/journal.json"), config.to_string()).unwrap();
    }

    #[test]
    fn dashboard_lock_change_evicts_open_sessions() {
        let tmp = tempfile::tempdir().unwrap();
        let tile_id = install_test_tile(tmp.path());
        let mut table = TileSessionTable::new();

        // No lock: the session opens under "off" and reads succeed.
        let sess = table.open(tmp.path(), &tile_id, 100).unwrap();
        assert_eq!(sess.dashboard_lock_revision, dashboard_lock::OFF);
        assert!(table.verify_live(tmp.path(), &sess.session_id, 150).is_ok());

        // Saving an unrelated setting leaves the session alone.
        std::fs::create_dir_all(tmp.path().join("config")).unwrap();
        std::fs::write(
            tmp.path().join("config/journal.json"),
            serde_json::json!({ "identity": { "name": "Other" } }).to_string(),
        )
        .unwrap();
        assert!(table.verify_live(tmp.path(), &sess.session_id, 160).is_ok());

        // Turning the lock on evicts it.
        let on = "0123456789abcdef0123456789abcdef";
        write_lock_policy(tmp.path(), on);
        let err = table
            .verify_live(tmp.path(), &sess.session_id, 200)
            .unwrap_err();
        assert_eq!(err.code, TileReasonCode::SessionNotFound);
        assert!(table.is_empty());

        // A session opened under the lock reads fine until the policy changes again.
        let locked = table.open(tmp.path(), &tile_id, 300).unwrap();
        assert_eq!(locked.dashboard_lock_revision, on);
        assert!(
            table
                .verify_live(tmp.path(), &locked.session_id, 350)
                .is_ok()
        );
        write_lock_policy(tmp.path(), "fedcba9876543210fedcba9876543210");
        assert_eq!(
            table
                .verify_live(tmp.path(), &locked.session_id, 400)
                .unwrap_err()
                .code,
            TileReasonCode::SessionNotFound
        );
        assert!(table.is_empty());

        // Turning the lock off evicts too.
        let relocked = table.open(tmp.path(), &tile_id, 500).unwrap();
        std::fs::write(tmp.path().join("config/journal.json"), "{}").unwrap();
        assert_eq!(
            table
                .verify_live(tmp.path(), &relocked.session_id, 600)
                .unwrap_err()
                .code,
            TileReasonCode::SessionNotFound
        );
        assert!(table.is_empty());
    }

    #[test]
    fn unreadable_dashboard_lock_refuses_without_evicting() {
        let tmp = tempfile::tempdir().unwrap();
        let tile_id = install_test_tile(tmp.path());
        let mut table = TileSessionTable::new();
        let sess = table.open(tmp.path(), &tile_id, 100).unwrap();
        assert!(table.verify_live(tmp.path(), &sess.session_id, 150).is_ok());

        std::fs::create_dir_all(tmp.path().join("config")).unwrap();
        std::fs::write(
            tmp.path().join("config/journal.json"),
            br#"{"dashboard_lock":null}"#,
        )
        .unwrap();
        assert_eq!(
            table
                .verify_live(tmp.path(), &sess.session_id, 200)
                .unwrap_err()
                .code,
            TileReasonCode::StoreUnavailable
        );
        assert_eq!(table.len(), 1);
        assert_eq!(
            table.open(tmp.path(), &tile_id, 300).unwrap_err().code,
            TileReasonCode::StoreUnavailable
        );

        // Readable again and unchanged: the session resumes.
        std::fs::write(tmp.path().join("config/journal.json"), "{}").unwrap();
        assert!(table.verify_live(tmp.path(), &sess.session_id, 400).is_ok());

        // Readable again but changed while unreadable: evicted.
        std::fs::write(
            tmp.path().join("config/journal.json"),
            br#"{"dashboard_lock":null}"#,
        )
        .unwrap();
        assert!(
            table
                .verify_live(tmp.path(), &sess.session_id, 500)
                .is_err()
        );
        write_lock_policy(tmp.path(), "0123456789abcdef0123456789abcdef");
        assert_eq!(
            table
                .verify_live(tmp.path(), &sess.session_id, 600)
                .unwrap_err()
                .code,
            TileReasonCode::SessionNotFound
        );
        assert!(table.is_empty());
    }
}
