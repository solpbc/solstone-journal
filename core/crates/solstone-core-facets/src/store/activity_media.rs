// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable, trust-locked writers for activity media links and per-image owner overrides.
//!
//! All mutations run under `hold_facet_trust_lock` + single-file activity locks and
//! never mutate `record["edits"]`, leaving held fields (`story`, `participation`) untouched.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use serde_json::Value;
use solstone_core_segment::visual_still::{
    VisualStillKey, VisualStillKind, VisualStillRef, VisualStillResolution, resolve_visual_still,
};

use crate::activity_media::{
    ActivityMediaCorrection, ActivityMediaCorrectionAction, ActivityMediaLink, ActivityMediaOrigin,
    ActivityMediaRelation, ActivityMediaTarget, MAX_AUTO_MEDIA_LINKS_PER_ACTIVITY,
    read_activity_media_corrections, read_activity_media_links, sort_activity_media_links,
    write_activity_media_fields,
};

use super::activity_records::{
    ActivityRecord, ActivityRecordStoreError, admit_activity_destination, list_activity_day_stems,
    locked_modify_day_records,
};
use super::paths::{FacetContentKind, content_file_path};

/// Identifier pointing to one activity row across facets and days.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActivityCoord {
    pub facet: String,
    pub day: String,
    pub id: String,
}

/// Errors returned by owner-facing activity media mutations.
#[derive(Debug)]
pub enum ActivityMediaStoreError {
    NotFound(String),
    Hidden(String),
    StillNotLive(&'static str),
    Store(ActivityRecordStoreError),
    Lock(String),
}

impl fmt::Display for ActivityMediaStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(msg) => write!(f, "activity not found: {msg}"),
            Self::Hidden(msg) => write!(f, "activity is hidden: {msg}"),
            Self::StillNotLive(reason) => write!(f, "picture is not live: {reason}"),
            Self::Store(err) => write!(f, "{err}"),
            Self::Lock(msg) => write!(f, "facet trust lock failed: {msg}"),
        }
    }
}

impl std::error::Error for ActivityMediaStoreError {}

impl From<ActivityRecordStoreError> for ActivityMediaStoreError {
    fn from(value: ActivityRecordStoreError) -> Self {
        Self::Store(value)
    }
}

/// Summary of a cluster or day-level automatic media commit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplyActivityMediaReport {
    pub facets_written: Vec<String>,
    pub links_added: usize,
    pub links_removed: usize,
    pub rows_changed: usize,
}

fn row_id(row: &ActivityRecord) -> &str {
    row.get("id").and_then(Value::as_str).unwrap_or("")
}

fn row_title(row: &ActivityRecord) -> Option<String> {
    row.get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn row_hidden(row: &ActivityRecord) -> bool {
    row.get("hidden").and_then(Value::as_bool).unwrap_or(false)
}

fn resolve_key_live(
    journal_root: &Path,
    key: &VisualStillKey,
    hint_kind: Option<VisualStillKind>,
    hint_sha: Option<&str>,
) -> Result<VisualStillRef, ActivityMediaStoreError> {
    let kinds = match hint_kind {
        Some(k) => vec![k],
        None => vec![VisualStillKind::Photo, VisualStillKind::Screenshot],
    };
    let mut last_reason = "not_found";
    for kind in kinds {
        let probe = VisualStillRef {
            day: key.day.clone(),
            stream: key.stream.clone(),
            segment: key.segment.clone(),
            kind,
            artifact_selector: key.artifact_selector.clone(),
            source_sha256: hint_sha.map(str::to_owned),
            observation_revision: 0,
        };
        match resolve_visual_still(journal_root, &probe) {
            VisualStillResolution::Live(obs) => return Ok(obs.r#ref),
            VisualStillResolution::NotLive(reason) => last_reason = reason,
        }
    }
    Err(ActivityMediaStoreError::StillNotLive(last_reason))
}

fn dedupe_and_cap_links(links: &mut Vec<ActivityMediaLink>) {
    sort_activity_media_links(links);
    let mut seen_keys = BTreeSet::new();
    let mut seen_shas = BTreeSet::new();
    let mut auto_count = 0usize;
    links.retain(|link| {
        if !seen_keys.insert(link.r#ref.key()) {
            return false;
        }
        if let Some(sha) = link.r#ref.source_sha256.as_ref()
            && !seen_shas.insert(sha.clone())
        {
            return false;
        }
        if link.origin.is_owner() {
            true
        } else {
            auto_count += 1;
            auto_count <= MAX_AUTO_MEDIA_LINKS_PER_ACTIVITY
        }
    });
}

/// Atomically apply proposed automatic media links for one evaluated cluster (or full day).
///
/// Under `hold_facet_trust_lock` and each facet's day lock:
/// - Re-reads latest `media_corrections`; never attaches a `Removed` still.
/// - Always preserves `Owner`-pinned links and auto links for `deferred_still_keys`.
/// - Replaces auto links whose `ref.key()` is in `evaluated_still_keys`.
/// - When `prune_unseen_auto` is `true`, also drops stale auto links outside
///   `evaluated_still_keys ∪ deferred_still_keys` (e.g. after activity narrowing).
/// - Re-verifies every proposed still live via `resolve_visual_still` (`source_sha256`).
/// - Skips writing facets where no row changed; never touches `record["edits"]`.
#[allow(clippy::too_many_arguments)]
pub fn apply_activity_media_cluster_checked(
    journal_root: &Path,
    day: &str,
    target_facets: &BTreeSet<String>,
    evaluated_still_keys: &BTreeSet<VisualStillKey>,
    deferred_still_keys: &BTreeSet<VisualStillKey>,
    prune_unseen_auto: bool,
    proposed_by_activity: &BTreeMap<(String, String), Vec<ActivityMediaLink>>,
) -> Result<ApplyActivityMediaReport, ActivityMediaStoreError> {
    // Re-verify proposed stills live before taking the mutation lock so slow I/O stays bounded,
    // and keep verified sha256s in a map.
    let mut verified_refs = BTreeMap::<VisualStillKey, VisualStillRef>::new();
    for links in proposed_by_activity.values() {
        for link in links {
            let key = link.r#ref.key();
            if verified_refs.contains_key(&key) {
                continue;
            }
            if let VisualStillResolution::Live(obs) =
                resolve_visual_still(journal_root, &link.r#ref)
            {
                verified_refs.insert(key, obs.r#ref);
            }
        }
    }

    let _guard = crate::hold_facet_trust_lock(journal_root)
        .map_err(|err| ActivityMediaStoreError::Lock(err.to_string()))?;

    let mut facets: BTreeSet<String> = target_facets.clone();
    for (facet, _) in proposed_by_activity.keys() {
        facets.insert(facet.clone());
    }

    let mut report = ApplyActivityMediaReport::default();

    for facet in facets {
        let facet_id = admit_activity_destination(journal_root, &facet)?;
        let res =
            locked_modify_day_records(journal_root, &facet, day, false, &facet_id, |mut rows| {
                let mut facet_changed = false;
                let mut added = 0usize;
                let mut removed = 0usize;
                let mut rows_changed = 0usize;

                for row in &mut rows {
                    if row_hidden(row) {
                        continue;
                    }
                    let id = row_id(row).to_owned();
                    if id.is_empty() {
                        continue;
                    }
                    let before_links = read_activity_media_links(row);
                    let corrections = read_activity_media_corrections(row);
                    let removed_keys: BTreeSet<VisualStillKey> = corrections
                        .iter()
                        .filter(|c| c.action == ActivityMediaCorrectionAction::Removed)
                        .map(|c| c.key.clone())
                        .collect();

                    let before_keys: BTreeSet<VisualStillKey> =
                        before_links.iter().map(|l| l.r#ref.key()).collect();

                    let mut next_links = Vec::new();
                    for existing in &before_links {
                        let key = existing.r#ref.key();
                        if removed_keys.contains(&key) {
                            continue;
                        }
                        if existing.origin.is_owner() {
                            next_links.push(existing.clone());
                            continue;
                        }
                        if deferred_still_keys.contains(&key) {
                            next_links.push(existing.clone());
                            continue;
                        }
                        if evaluated_still_keys.contains(&key) {
                            // Will be re-added only if still proposed below.
                            continue;
                        }
                        if prune_unseen_auto {
                            continue;
                        }
                        next_links.push(existing.clone());
                    }

                    if let Some(proposed) = proposed_by_activity.get(&(facet.clone(), id.clone())) {
                        for link in proposed {
                            let key = link.r#ref.key();
                            if removed_keys.contains(&key) {
                                continue;
                            }
                            if next_links.iter().any(|existing| {
                                existing.r#ref.key() == key && existing.origin.is_owner()
                            }) {
                                continue;
                            }
                            let Some(live_ref) = verified_refs.get(&key) else {
                                continue;
                            };
                            let mut fresh = link.clone();
                            fresh.r#ref = live_ref.clone();
                            next_links.push(fresh);
                        }
                    }

                    dedupe_and_cap_links(&mut next_links);

                    if next_links != before_links {
                        let after_keys: BTreeSet<VisualStillKey> =
                            next_links.iter().map(|l| l.r#ref.key()).collect();
                        added += after_keys.difference(&before_keys).count();
                        removed += before_keys.difference(&after_keys).count();
                        rows_changed += 1;
                        facet_changed = true;
                        write_activity_media_fields(row, &next_links, &corrections);
                    }
                }

                Ok((rows, (facet_changed, added, removed, rows_changed)))
            });

        match res {
            Ok((true, added, removed, rows_changed)) => {
                report.facets_written.push(facet);
                report.links_added += added;
                report.links_removed += removed;
                report.rows_changed += rows_changed;
            }
            Ok((false, _, _, _)) => {}
            Err(ActivityRecordStoreError::MissingDayFile { .. }) => {}
            Err(err) => return Err(ActivityMediaStoreError::Store(err)),
        }
    }

    Ok(report)
}

/// Detach a picture link from one activity and record a durable `Removed` override.
/// Never touches the underlying picture file or `record["edits"]`.
pub fn remove_activity_media_link(
    journal_root: &Path,
    coord: &ActivityCoord,
    key: &VisualStillKey,
    now_iso: &str,
) -> Result<ActivityRecord, ActivityMediaStoreError> {
    let _guard = crate::hold_facet_trust_lock(journal_root)
        .map_err(|err| ActivityMediaStoreError::Lock(err.to_string()))?;
    let facet_id = admit_activity_destination(journal_root, &coord.facet)?;
    let result = locked_modify_day_records(
        journal_root,
        &coord.facet,
        &coord.day,
        false,
        &facet_id,
        |mut rows| {
            let Some(row) = rows.iter_mut().find(|r| row_id(r) == coord.id) else {
                return Ok((rows, Err("missing_record")));
            };
            if row_hidden(row) {
                return Ok((rows, Err("hidden")));
            }
            let mut links = read_activity_media_links(row);
            let mut kind = None;
            let mut source_sha256 = None;
            links.retain(|l| {
                if &l.r#ref.key() == key {
                    kind = Some(l.r#ref.kind);
                    source_sha256 = l.r#ref.source_sha256.clone();
                    false
                } else {
                    true
                }
            });
            let mut corrections = read_activity_media_corrections(row);
            let prev_corr = corrections.iter().find(|c| &c.key == key).cloned();
            corrections.retain(|c| &c.key != key);
            corrections.push(ActivityMediaCorrection {
                key: key.clone(),
                action: ActivityMediaCorrectionAction::Removed,
                kind: kind.or_else(|| prev_corr.as_ref().and_then(|c| c.kind)),
                source_sha256: source_sha256
                    .or_else(|| prev_corr.as_ref().and_then(|c| c.source_sha256.clone())),
                moved_to: None,
                moved_from: None,
                timestamp: now_iso.to_owned(),
            });
            corrections.sort_by(|a, b| a.key.cmp(&b.key));
            write_activity_media_fields(row, &links, &corrections);
            let updated = row.clone();
            Ok((rows, Ok(updated)))
        },
    )?;

    match result {
        Ok(record) => Ok(record),
        Err("hidden") => Err(ActivityMediaStoreError::Hidden(coord.id.clone())),
        Err(_) => Err(ActivityMediaStoreError::NotFound(coord.id.clone())),
    }
}

/// Undo a removal by clearing the `Removed` override and re-attaching the live picture
/// as an owner-pinned link.
pub fn restore_activity_media_link(
    journal_root: &Path,
    coord: &ActivityCoord,
    key: &VisualStillKey,
    now_iso: &str,
) -> Result<ActivityRecord, ActivityMediaStoreError> {
    let live_ref = resolve_key_live(journal_root, key, None, None)?;
    let _guard = crate::hold_facet_trust_lock(journal_root)
        .map_err(|err| ActivityMediaStoreError::Lock(err.to_string()))?;
    let facet_id = admit_activity_destination(journal_root, &coord.facet)?;
    let result = locked_modify_day_records(
        journal_root,
        &coord.facet,
        &coord.day,
        false,
        &facet_id,
        |mut rows| {
            let Some(row) = rows.iter_mut().find(|r| row_id(r) == coord.id) else {
                return Ok((rows, Err("missing_record")));
            };
            if row_hidden(row) {
                return Ok((rows, Err("hidden")));
            }
            let mut corrections = read_activity_media_corrections(row);
            corrections.retain(|c| &c.key != key);
            corrections.push(ActivityMediaCorrection {
                key: key.clone(),
                action: ActivityMediaCorrectionAction::Pinned,
                kind: Some(live_ref.kind),
                source_sha256: live_ref.source_sha256.clone(),
                moved_to: None,
                moved_from: None,
                timestamp: now_iso.to_owned(),
            });
            corrections.sort_by(|a, b| a.key.cmp(&b.key));

            let mut links = read_activity_media_links(row);
            links.retain(|l| &l.r#ref.key() != key);
            links.push(ActivityMediaLink {
                r#ref: live_ref.clone(),
                relation: ActivityMediaRelation::ArtifactShown,
                origin: ActivityMediaOrigin::Owner,
                evidence: vec!["owner.restore".to_owned()],
                rank: 0,
                policy_version: "owner".to_owned(),
                packet_fingerprint: String::new(),
                partial_input: false,
                linked_at: now_iso.to_owned(),
            });
            dedupe_and_cap_links(&mut links);
            write_activity_media_fields(row, &links, &corrections);
            let updated = row.clone();
            Ok((rows, Ok(updated)))
        },
    )?;

    match result {
        Ok(record) => Ok(record),
        Err("hidden") => Err(ActivityMediaStoreError::Hidden(coord.id.clone())),
        Err(_) => Err(ActivityMediaStoreError::NotFound(coord.id.clone())),
    }
}

/// Move a live picture link from `src` to `dst`, pinning it on `dst` and recording a
/// `Removed` override (with `moved_to`) on `src`.
///
/// - Self-move (`src == dst`) is a deterministic no-op returning the current row.
/// - Refuses hidden `src` or `dst` and refuses `NotLive` stills.
/// - Cross-file moves run under journal-wide `hold_facet_trust_lock`, snapshot `dst`'s
///   prior correction and link, pin `dst` first, then remove from `src`, rolling back
///   `dst` to its exact previous state (including any prior `Removed` entry) on failure.
pub fn move_activity_media_link(
    journal_root: &Path,
    src: &ActivityCoord,
    dst: &ActivityCoord,
    key: &VisualStillKey,
    now_iso: &str,
) -> Result<(ActivityRecord, Option<String>), ActivityMediaStoreError> {
    let live_ref = resolve_key_live(journal_root, key, None, None)?;
    let _guard = crate::hold_facet_trust_lock(journal_root)
        .map_err(|err| ActivityMediaStoreError::Lock(err.to_string()))?;

    if src == dst {
        let rows = super::activity_records::read_activity_records_strict(
            journal_root,
            &src.facet,
            &src.day,
        )?;
        let Some(row) = rows.into_iter().find(|r| row_id(r) == src.id) else {
            return Err(ActivityMediaStoreError::NotFound(src.id.clone()));
        };
        if row_hidden(&row) {
            return Err(ActivityMediaStoreError::Hidden(src.id.clone()));
        }
        let title = row_title(&row);
        return Ok((row, title));
    }

    let make_owner_link = |relation: ActivityMediaRelation| ActivityMediaLink {
        r#ref: live_ref.clone(),
        relation,
        origin: ActivityMediaOrigin::Owner,
        evidence: vec!["owner.move".to_owned()],
        rank: 0,
        policy_version: "owner".to_owned(),
        packet_fingerprint: String::new(),
        partial_input: false,
        linked_at: now_iso.to_owned(),
    };

    // Same file: single atomic write.
    if src.facet == dst.facet && src.day == dst.day {
        let facet_id = admit_activity_destination(journal_root, &src.facet)?;
        let res = locked_modify_day_records(
            journal_root,
            &src.facet,
            &src.day,
            false,
            &facet_id,
            |mut rows| {
                let Some(src_idx) = rows.iter().position(|r| row_id(r) == src.id) else {
                    return Ok((rows, Err(("not_found", src.id.clone()))));
                };
                let Some(dst_idx) = rows.iter().position(|r| row_id(r) == dst.id) else {
                    return Ok((rows, Err(("not_found", dst.id.clone()))));
                };
                if row_hidden(&rows[src_idx]) {
                    return Ok((rows, Err(("hidden", src.id.clone()))));
                }
                if row_hidden(&rows[dst_idx]) {
                    return Ok((rows, Err(("hidden", dst.id.clone()))));
                }
                let src_title = row_title(&rows[src_idx]);
                let dst_title = row_title(&rows[dst_idx]);
                let relation = read_activity_media_links(&rows[src_idx])
                    .into_iter()
                    .find(|l| &l.r#ref.key() == key)
                    .map_or(ActivityMediaRelation::ArtifactShown, |l| l.relation);

                // Remove from src
                let mut src_links = read_activity_media_links(&rows[src_idx]);
                src_links.retain(|l| &l.r#ref.key() != key);
                let mut src_corrs = read_activity_media_corrections(&rows[src_idx]);
                src_corrs.retain(|c| &c.key != key);
                src_corrs.push(ActivityMediaCorrection {
                    key: key.clone(),
                    action: ActivityMediaCorrectionAction::Removed,
                    kind: Some(live_ref.kind),
                    source_sha256: live_ref.source_sha256.clone(),
                    moved_to: Some(ActivityMediaTarget {
                        facet: dst.facet.clone(),
                        day: dst.day.clone(),
                        id: dst.id.clone(),
                        title: dst_title.clone(),
                    }),
                    moved_from: None,
                    timestamp: now_iso.to_owned(),
                });
                src_corrs.sort_by(|a, b| a.key.cmp(&b.key));
                write_activity_media_fields(&mut rows[src_idx], &src_links, &src_corrs);

                // Pin on dst
                let mut dst_links = read_activity_media_links(&rows[dst_idx]);
                dst_links.retain(|l| &l.r#ref.key() != key);
                dst_links.push(make_owner_link(relation));
                dedupe_and_cap_links(&mut dst_links);
                let mut dst_corrs = read_activity_media_corrections(&rows[dst_idx]);
                dst_corrs.retain(|c| &c.key != key);
                dst_corrs.push(ActivityMediaCorrection {
                    key: key.clone(),
                    action: ActivityMediaCorrectionAction::Pinned,
                    kind: Some(live_ref.kind),
                    source_sha256: live_ref.source_sha256.clone(),
                    moved_to: None,
                    moved_from: Some(ActivityMediaTarget {
                        facet: src.facet.clone(),
                        day: src.day.clone(),
                        id: src.id.clone(),
                        title: src_title,
                    }),
                    timestamp: now_iso.to_owned(),
                });
                dst_corrs.sort_by(|a, b| a.key.cmp(&b.key));
                write_activity_media_fields(&mut rows[dst_idx], &dst_links, &dst_corrs);

                let updated_src = rows[src_idx].clone();
                Ok((rows, Ok((updated_src, dst_title))))
            },
        )?;
        return match res {
            Ok(pair) => Ok(pair),
            Err(("hidden", id)) => Err(ActivityMediaStoreError::Hidden(id)),
            Err((_, id)) => Err(ActivityMediaStoreError::NotFound(id)),
        };
    }

    // Cross-file move: pre-read src metadata, pin dst first while snapshotting prior dst state,
    // then mark Removed on src, rolling back dst on any src failure.
    let src_rows =
        super::activity_records::read_activity_records_strict(journal_root, &src.facet, &src.day)?;
    let Some(src_snapshot) = src_rows.iter().find(|r| row_id(r) == src.id) else {
        return Err(ActivityMediaStoreError::NotFound(src.id.clone()));
    };
    if row_hidden(src_snapshot) {
        return Err(ActivityMediaStoreError::Hidden(src.id.clone()));
    }
    let src_title = row_title(src_snapshot);
    let relation = read_activity_media_links(src_snapshot)
        .into_iter()
        .find(|l| &l.r#ref.key() == key)
        .map_or(ActivityMediaRelation::ArtifactShown, |l| l.relation);

    let dst_facet_id = admit_activity_destination(journal_root, &dst.facet)?;
    let dst_res = locked_modify_day_records(
        journal_root,
        &dst.facet,
        &dst.day,
        false,
        &dst_facet_id,
        |mut rows| {
            let Some(row) = rows.iter_mut().find(|r| row_id(r) == dst.id) else {
                return Ok((rows, Err("not_found")));
            };
            if row_hidden(row) {
                return Ok((rows, Err("hidden")));
            }
            let dst_title = row_title(row);
            let mut dst_links = read_activity_media_links(row);
            let prior_link = dst_links.iter().find(|l| &l.r#ref.key() == key).cloned();
            dst_links.retain(|l| &l.r#ref.key() != key);
            dst_links.push(make_owner_link(relation));
            dedupe_and_cap_links(&mut dst_links);

            let mut dst_corrs = read_activity_media_corrections(row);
            let prior_corr = dst_corrs.iter().find(|c| &c.key == key).cloned();
            dst_corrs.retain(|c| &c.key != key);
            dst_corrs.push(ActivityMediaCorrection {
                key: key.clone(),
                action: ActivityMediaCorrectionAction::Pinned,
                kind: Some(live_ref.kind),
                source_sha256: live_ref.source_sha256.clone(),
                moved_to: None,
                moved_from: Some(ActivityMediaTarget {
                    facet: src.facet.clone(),
                    day: src.day.clone(),
                    id: src.id.clone(),
                    title: src_title.clone(),
                }),
                timestamp: now_iso.to_owned(),
            });
            dst_corrs.sort_by(|a, b| a.key.cmp(&b.key));
            write_activity_media_fields(row, &dst_links, &dst_corrs);
            Ok((rows, Ok((dst_title, prior_link, prior_corr))))
        },
    )?;

    let (dst_title, prior_dst_link, prior_dst_corr) = match dst_res {
        Ok(tuple) => tuple,
        Err("hidden") => return Err(ActivityMediaStoreError::Hidden(dst.id.clone())),
        Err(_) => return Err(ActivityMediaStoreError::NotFound(dst.id.clone())),
    };

    let src_facet_id = admit_activity_destination(journal_root, &src.facet);
    let src_update = match src_facet_id {
        Ok(fid) => locked_modify_day_records(
            journal_root,
            &src.facet,
            &src.day,
            false,
            &fid,
            |mut rows| {
                let Some(row) = rows.iter_mut().find(|r| row_id(r) == src.id) else {
                    return Ok((rows, Err("not_found")));
                };
                if row_hidden(row) {
                    return Ok((rows, Err("hidden")));
                }
                let mut src_links = read_activity_media_links(row);
                src_links.retain(|l| &l.r#ref.key() != key);
                let mut src_corrs = read_activity_media_corrections(row);
                src_corrs.retain(|c| &c.key != key);
                src_corrs.push(ActivityMediaCorrection {
                    key: key.clone(),
                    action: ActivityMediaCorrectionAction::Removed,
                    kind: Some(live_ref.kind),
                    source_sha256: live_ref.source_sha256.clone(),
                    moved_to: Some(ActivityMediaTarget {
                        facet: dst.facet.clone(),
                        day: dst.day.clone(),
                        id: dst.id.clone(),
                        title: dst_title.clone(),
                    }),
                    moved_from: None,
                    timestamp: now_iso.to_owned(),
                });
                src_corrs.sort_by(|a, b| a.key.cmp(&b.key));
                write_activity_media_fields(row, &src_links, &src_corrs);
                let updated = row.clone();
                Ok((rows, Ok(updated)))
            },
        )
        .map_err(ActivityMediaStoreError::Store)
        .and_then(|inner| match inner {
            Ok(rec) => Ok(rec),
            Err("hidden") => Err(ActivityMediaStoreError::Hidden(src.id.clone())),
            Err(_) => Err(ActivityMediaStoreError::NotFound(src.id.clone())),
        }),
        Err(err) => Err(ActivityMediaStoreError::Store(err)),
    };

    match src_update {
        Ok(updated_src) => Ok((updated_src, dst_title)),
        Err(src_err) => {
            // Roll back dst to its exact prior state (including any prior Removed correction).
            let _ = restore_dst_after_move_failure(
                journal_root,
                dst,
                &dst_facet_id,
                key,
                prior_dst_link,
                prior_dst_corr,
            );
            Err(src_err)
        }
    }
}

fn restore_dst_after_move_failure(
    journal_root: &Path,
    dst: &ActivityCoord,
    dst_facet_id: &str,
    key: &VisualStillKey,
    prior_link: Option<ActivityMediaLink>,
    prior_corr: Option<ActivityMediaCorrection>,
) -> Result<(), ActivityRecordStoreError> {
    locked_modify_day_records(
        journal_root,
        &dst.facet,
        &dst.day,
        false,
        dst_facet_id,
        |mut rows| {
            if let Some(row) = rows.iter_mut().find(|r| row_id(r) == dst.id) {
                let mut links = read_activity_media_links(row);
                links.retain(|l| &l.r#ref.key() != key);
                if let Some(prev) = prior_link {
                    links.push(prev);
                }
                dedupe_and_cap_links(&mut links);

                let mut corrs = read_activity_media_corrections(row);
                corrs.retain(|c| &c.key != key);
                if let Some(prev) = prior_corr {
                    corrs.push(prev);
                }
                corrs.sort_by(|a, b| a.key.cmp(&b.key));
                write_activity_media_fields(row, &links, &corrs);
            }
            Ok((rows, ()))
        },
    )
}

/// Permanently scrub erased `(day, stream, segment)` still coordinates from `media`
/// and `media_corrections` across every facet and every activity day file (covering
/// distant `material_reviewed` / `upload_fallback` links and chained cross-day moves).
///
/// Uses a fast raw-byte substring pre-filter before acquiring locks or parsing JSON.
/// Returns journal-relative paths of files modified.
pub fn scrub_erased_media_coords(
    journal_root: &Path,
    erased_segments: &[(String, String, String)],
) -> Result<Vec<String>, String> {
    if erased_segments.is_empty() {
        return Ok(Vec::new());
    }
    let erased_set: BTreeSet<(&str, &str, &str)> = erased_segments
        .iter()
        .map(|(d, s, seg)| (d.as_str(), s.as_str(), seg.as_str()))
        .collect();
    let needles: Vec<&str> = erased_segments
        .iter()
        .map(|(_, _, seg)| seg.as_str())
        .filter(|s| !s.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if needles.is_empty() {
        return Ok(Vec::new());
    }

    let inventory = super::declaration::observe_declared_facet_inventory(journal_root)
        .map_err(|e| e.to_string())?;
    let mut admissible = Vec::with_capacity(inventory.enabled.len() + inventory.muted.len());
    admissible.extend(inventory.enabled);
    admissible.extend(inventory.muted);
    admissible.sort();

    let mut touched = Vec::new();
    let mut errors = Vec::new();

    for facet in admissible {
        let days = match list_activity_day_stems(journal_root, &facet) {
            Ok(days) => days,
            Err(err) => {
                errors.push(format!("{facet}: {err}"));
                continue;
            }
        };
        for day in days {
            let path = match content_file_path(
                journal_root,
                &facet,
                FacetContentKind::Activities,
                &format!("{day}.jsonl"),
            ) {
                Ok(path) => path,
                Err(err) => {
                    errors.push(format!("{facet}/{day}: {err}"));
                    continue;
                }
            };
            let raw = match solstone_core_journal_io::read_text(&path, String::new()) {
                Ok(raw) => raw,
                Err(err) => {
                    errors.push(format!("{facet}/{day}: {err}"));
                    continue;
                }
            };
            if !raw.contains("\"media\"") && !raw.contains("\"media_corrections\"") {
                continue;
            }
            if !needles.iter().any(|needle| raw.contains(needle)) {
                continue;
            }
            match super::activity_records::remake_activity_day(journal_root, &facet, &day, |rows| {
                let mut next = rows.to_vec();
                let mut any_changed = false;
                for row in &mut next {
                    let before_links = read_activity_media_links(row);
                    let before_corrs = read_activity_media_corrections(row);
                    let after_links: Vec<ActivityMediaLink> = before_links
                        .iter()
                        .filter(|l| {
                            !erased_set.contains(&(
                                l.r#ref.day.as_str(),
                                l.r#ref.stream.as_str(),
                                l.r#ref.segment.as_str(),
                            ))
                        })
                        .cloned()
                        .collect();
                    let after_corrs: Vec<ActivityMediaCorrection> = before_corrs
                        .iter()
                        .filter(|c| {
                            !erased_set.contains(&(
                                c.key.day.as_str(),
                                c.key.stream.as_str(),
                                c.key.segment.as_str(),
                            ))
                        })
                        .cloned()
                        .collect();
                    if after_links.len() != before_links.len()
                        || after_corrs.len() != before_corrs.len()
                    {
                        write_activity_media_fields(row, &after_links, &after_corrs);
                        any_changed = true;
                    }
                }
                (any_changed.then_some(next), any_changed)
            }) {
                Ok(Some(true)) => {
                    touched.push(format!("facets/{facet}/activities/{day}.jsonl"));
                }
                Ok(_) => {}
                Err(err) => {
                    errors.push(format!("{facet}/{day}: {err}"));
                }
            }
        }
    }

    // Read-only audit of damaged and undeclared facet directories after every admissible
    // declared facet has been scrubbed: never mutate their declarations or activity files,
    // and never report clean erasure if unreadable files or residual erased coordinates remain.
    let non_admissible = inventory
        .malformed
        .iter()
        .map(|f| (f.as_str(), "damaged facet declaration"))
        .chain(
            inventory
                .unreadable
                .iter()
                .map(|f| (f.as_str(), "unreadable facet declaration")),
        )
        .chain(
            inventory
                .absent
                .iter()
                .map(|f| (f.as_str(), "undeclared facet directory")),
        );
    for (facet, label) in non_admissible {
        let days = match list_activity_day_stems(journal_root, facet) {
            Ok(days) => days,
            Err(err) => {
                errors.push(format!(
                    "{facet}: {label} with unreadable activities: {err}"
                ));
                continue;
            }
        };
        for day in days {
            let path = match content_file_path(
                journal_root,
                facet,
                FacetContentKind::Activities,
                &format!("{day}.jsonl"),
            ) {
                Ok(path) => path,
                Err(err) => {
                    errors.push(format!("{facet}/{day}: {label}: {err}"));
                    continue;
                }
            };
            let raw = match solstone_core_journal_io::read_text(&path, String::new()) {
                Ok(raw) => raw,
                Err(err) => {
                    errors.push(format!(
                        "{facet}/{day}: {label} with unreadable activity file: {err}"
                    ));
                    continue;
                }
            };
            if (raw.contains("\"media\"") || raw.contains("\"media_corrections\""))
                && needles.iter().any(|needle| raw.contains(needle))
            {
                errors.push(format!(
                    "{facet}/{day}: {label} prevents scrubbing erased media coordinates"
                ));
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors.join("; "));
    }

    Ok(touched)
}
