// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-day input provenance cache for automatic activity media matching.
//!
//! Stored under the existing `ArtifactId::TalentProvenance` glob
//! (`chronicle/<day>/health/talent-provenance/activity-media/state.json`, Wipeable).
//! Wiping it triggers a clean re-run that strictly preserves `media_corrections`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use solstone_core_format::segment::is_date_key;
use solstone_core_journal_io::durability::{ArtifactId, DurableObservation, observe_json_durable};
use solstone_core_journal_io::{
    AtomicWriteOptions, LockOptions, atomic_replace, contained_path, hold_lock,
};
use solstone_core_segment::visual_still::{
    CURRENT_MEDIA_FAILURE_REVISION, VisualStillKey, segment_still_is_ready_for_matching,
};

const PRIVATE_FILE_MODE: u32 = 0o600;
/// Maximum consecutive failed executions for the same cluster fingerprint at the
/// current failure revision before marking the cluster terminal until its input
/// fingerprint changes, the failure revision advances, or `--refresh`.
pub const MAX_CLUSTER_ATTEMPTS: u32 = 8;

/// Failure diagnostic record for one cluster fingerprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailedClusterState {
    pub fingerprint: String,
    pub attempts: u32,
    #[serde(default)]
    pub failure_revision: u32,
    pub last_error: String,
    pub updated_at: String,
}

/// Durable per-day provenance state for `activity_media`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityMediaProvenance {
    pub policy_version: String,
    pub prompt_sha256: String,
    pub window_min: u32,
    /// True only when FTS5 `material_reviewed` lookup completed (or no index existed yet).
    /// When the SQLite index was busy/unreadable, stays `false` so stale auto links are not
    /// pruned and the day remains eligible for retry.
    #[serde(default)]
    pub fts_complete: bool,
    #[serde(default)]
    pub deterministic_fingerprint: String,
    /// Map from canonical cluster key (sorted still keys joined by `|`) to `packet_fingerprint`.
    #[serde(default)]
    pub clusters: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub failed_clusters: BTreeMap<String, FailedClusterState>,
    /// Visual stills that were still deferred (no caption and not yet ready) when the
    /// day last completed cleanly with `fts_complete == true`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deferred_stills: Vec<VisualStillKey>,
    #[serde(default)]
    pub settled: bool,
    #[serde(default)]
    pub updated_at: String,
}

impl ActivityMediaProvenance {
    /// Whether this provenance matches the current policy, prompt, and window.
    #[must_use]
    pub fn matches_version(
        &self,
        policy_version: &str,
        prompt_sha256: &str,
        window_min: u32,
    ) -> bool {
        self.policy_version == policy_version
            && self.prompt_sha256 == prompt_sha256
            && self.window_min == window_min
    }

    /// Whether `cluster_key` has already been committed at exact `fingerprint`.
    #[must_use]
    pub fn cluster_is_fresh(
        &self,
        policy_version: &str,
        prompt_sha256: &str,
        window_min: u32,
        cluster_key: &str,
        fingerprint: &str,
    ) -> bool {
        self.matches_version(policy_version, prompt_sha256, window_min)
            && self
                .clusters
                .get(cluster_key)
                .is_some_and(|fp| fp == fingerprint)
    }

    /// Whether `cluster_key` reached terminal failure at this exact `fingerprint`
    /// under the current [`CURRENT_MEDIA_FAILURE_REVISION`].
    #[must_use]
    pub fn cluster_is_terminal_failure(
        &self,
        policy_version: &str,
        prompt_sha256: &str,
        window_min: u32,
        cluster_key: &str,
        fingerprint: &str,
    ) -> bool {
        self.matches_version(policy_version, prompt_sha256, window_min)
            && self.failed_clusters.get(cluster_key).is_some_and(|f| {
                f.fingerprint == fingerprint
                    && f.attempts >= MAX_CLUSTER_ATTEMPTS
                    && f.failure_revision >= CURRENT_MEDIA_FAILURE_REVISION
            })
    }

    /// Reset stale map entries when policy, prompt, or window changed.
    pub fn reset_if_version_changed(
        &mut self,
        policy_version: &str,
        prompt_sha256: &str,
        window_min: u32,
    ) {
        if !self.matches_version(policy_version, prompt_sha256, window_min) {
            self.policy_version = policy_version.to_owned();
            self.prompt_sha256 = prompt_sha256.to_owned();
            self.window_min = window_min;
            self.fts_complete = false;
            self.deterministic_fingerprint.clear();
            self.clusters.clear();
            self.failed_clusters.clear();
            self.deferred_stills.clear();
            self.settled = false;
        }
    }

    pub fn record_cluster_success(
        &mut self,
        policy_version: &str,
        prompt_sha256: &str,
        window_min: u32,
        cluster_key: &str,
        fingerprint: &str,
        now_iso: &str,
    ) {
        self.reset_if_version_changed(policy_version, prompt_sha256, window_min);
        self.clusters
            .insert(cluster_key.to_owned(), fingerprint.to_owned());
        self.failed_clusters.remove(cluster_key);
        self.updated_at = now_iso.to_owned();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_cluster_failure(
        &mut self,
        policy_version: &str,
        prompt_sha256: &str,
        window_min: u32,
        cluster_key: &str,
        fingerprint: &str,
        error: &str,
        now_iso: &str,
    ) -> u32 {
        self.reset_if_version_changed(policy_version, prompt_sha256, window_min);
        let attempts = match self.failed_clusters.get(cluster_key) {
            Some(prev)
                if prev.fingerprint == fingerprint
                    && prev.failure_revision >= CURRENT_MEDIA_FAILURE_REVISION =>
            {
                prev.attempts.saturating_add(1)
            }
            _ => 1,
        };
        self.failed_clusters.insert(
            cluster_key.to_owned(),
            FailedClusterState {
                fingerprint: fingerprint.to_owned(),
                attempts,
                failure_revision: CURRENT_MEDIA_FAILURE_REVISION,
                last_error: error.chars().take(240).collect(),
                updated_at: now_iso.to_owned(),
            },
        );
        self.settled = false;
        self.updated_at = now_iso.to_owned();
        attempts
    }
}

/// Path to `activity-media` provenance JSON for `day`.
pub fn provenance_path(journal_root: &Path, day: &str) -> Option<PathBuf> {
    if !is_date_key(day) {
        return None;
    }
    let rel = format!("chronicle/{day}/health/talent-provenance/activity-media/state.json");
    contained_path(journal_root, &rel).ok()
}

/// Read the provenance record for `day`, returning `None` if absent or damaged.
#[must_use]
pub fn read_provenance(journal_root: &Path, day: &str) -> Option<ActivityMediaProvenance> {
    let path = provenance_path(journal_root, day)?;
    match observe_json_durable::<ActivityMediaProvenance>(ArtifactId::TalentProvenance, &path) {
        DurableObservation::Present(state) => Some(state),
        _ => None,
    }
}

/// Persist the provenance record atomically.
pub fn write_provenance(
    journal_root: &Path,
    day: &str,
    state: &ActivityMediaProvenance,
) -> Result<(), String> {
    let path = provenance_path(journal_root, day)
        .ok_or_else(|| format!("invalid day key for provenance: {day}"))?;
    let bytes = serde_json::to_vec_pretty(state).map_err(|err| err.to_string())?;
    let opts = AtomicWriteOptions {
        mode: Some(PRIVATE_FILE_MODE),
    };
    atomic_replace(&path, &bytes, opts).map_err(|err| err.to_string())
}

/// Change `day`'s provenance record under its lock. Clusters of one day finish at
/// the same time, in more than one process, and each keeps what the others wrote.
pub fn update_provenance(
    journal_root: &Path,
    day: &str,
    change: impl FnOnce(&mut ActivityMediaProvenance),
) -> Result<(), String> {
    let path = provenance_path(journal_root, day)
        .ok_or_else(|| format!("invalid day key for provenance: {day}"))?;
    let _lock = hold_lock(&path, LockOptions::default()).map_err(|error| error.to_string())?;
    let mut state = read_provenance(journal_root, day).unwrap_or_default();
    change(&mut state);
    write_provenance(journal_root, day, &state)
}

/// Fast planner check: whether `day` already carries a settled provenance matching
/// `policy_version`, `prompt_sha256`, and `window_min` (with completed FTS5 coverage).
#[must_use]
pub fn has_settled_provenance(
    journal_root: &Path,
    day: &str,
    policy_version: &str,
    prompt_sha256: &str,
    window_min: u32,
) -> bool {
    read_provenance(journal_root, day).is_some_and(|state| {
        state.settled
            && state.fts_complete
            && state.matches_version(policy_version, prompt_sha256, window_min)
    })
}

/// Fast planner check: whether `day`'s provenance already covers every currently ready
/// visual still without hashing image pixel files.
///
/// Returns `true` when provenance matches `(policy_version, prompt_sha256, window_min)`,
/// FTS5 completed cleanly, no failed clusters remain, AND either `settled` is `true` or
/// every recorded `deferred_stills` entry is still unready for matching.
#[must_use]
pub fn is_backfill_covered_by_provenance(
    journal_root: &Path,
    day: &str,
    policy_version: &str,
    prompt_sha256: &str,
    window_min: u32,
) -> bool {
    read_provenance(journal_root, day).is_some_and(|state| {
        if !state.matches_version(policy_version, prompt_sha256, window_min)
            || !state.fts_complete
            || !state.failed_clusters.is_empty()
        {
            return false;
        }
        if state.settled {
            return true;
        }
        !state.deferred_stills.is_empty()
            && state
                .deferred_stills
                .iter()
                .all(|key| !segment_still_is_ready_for_matching(journal_root, key))
    })
}
