// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authoritative mailbox-deletion reconciliation.
//!
//! When a connected, uncapped read-only check establishes that a previously
//! processed message (either an owner-sent exchange or an answered parent
//! embedded via `reply_to`) has been moved to provider Trash or permanently
//! deleted, sync deletes the corresponding local evidence immediately through
//! the caller's [`DeletionReconcileHook`] and clears local email bookkeeping so
//! un-trashing in the mailbox re-syncs normally.
//!
//! Any error, disconnect, folder cap, hidden folder, partial scan, or ordinary
//! folder move leaves all local evidence untouched.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::Value;

mod rewrite;
pub(crate) const REWRITE_PATH: &str = "config/email/rewrites.json";
pub use rewrite::{confirm_whole, prepare_rewrite};

use crate::attachment_sync;
use crate::cache::HeaderCache;
use crate::error::Result;
use crate::imap::{ImapSource, MailboxInfo, RemoteMessageStatus, TrackedMessage};
use crate::model::Location;
use crate::select::{Decision, ParentOutcome};
use crate::store::{
    self, AccountIdentity, DeletionGuardState, LandedRecord, ParentLinkRecord, VanishedFolderState,
};

/// Minimum elapsed time between two `PermanentlyDeleted` sightings before a
/// non-Trash disappearance is confirmed and removed.
///
/// Scheduled email sync runs hourly at the top of the hour (`every: "hourly"`).
/// 55 minutes rejects back-to-back manual syncs or retries during the same
/// transient fault while allowing consecutive hourly ticks (whose dispatch time
/// can jitter by a few seconds or minutes around the hour mark) to confirm on
/// the next sync.
pub const PERMANENT_DELETE_CONFIRM_MIN_AGE_MS: i64 = 55 * 60 * 1000;

/// Minimum confirming syncs a folder must stay empty or unlisted with
/// unchanged `UIDVALIDITY` before treating its missing messages as deleted.
pub const VANISHED_FOLDER_CONFIRM_MIN_SYNCS: u32 = 3;

/// Minimum elapsed span across those confirming syncs (24 hours).
pub const VANISHED_FOLDER_CONFIRM_MIN_SPAN_MS: i64 = 24 * 60 * 60 * 1000;

/// Consecutive complete listings a cached folder must be absent from before
/// the header cache forgets it so renamed folders' messages are judged where
/// they now live.
pub const MISSING_FOLDER_FORGET_LISTINGS: u32 = 3;

/// One whole `import.email` segment whose every live exchange was deleted in the mailbox.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WholeSegmentDeletion {
    pub day: String,
    pub segment: String,
    pub segment_rel: String,
    pub sent_keys: Vec<String>,
    pub item_ids: Vec<String>,
}

/// One surviving owner-sent turn whose embedded `reply_to` parent was deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripReplyTo {
    pub sent_key: String,
    pub parent_key: String,
}

/// One surviving `import.email` segment that must drop specific deleted turn rows,
/// strip deleted `reply_to` parents, and/or remove deleted attachment items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedSegmentEdit {
    pub day: String,
    pub segment: String,
    pub segment_rel: String,
    /// Owner-sent exchange keys to remove from `conversation_transcript.jsonl`.
    pub remove_sent_keys: Vec<String>,
    /// Surviving owner-sent exchanges whose `reply_to` parent must be stripped.
    pub strip_reply_to: Vec<StripReplyTo>,
    /// Hosted `items/<id>/` directories in this segment to remove immediately.
    pub remove_item_ids: Vec<String>,
    /// Old host copies of `items/<id>/` already relocated to a surviving
    /// segment: removing them takes nothing out of the journal.
    pub vacated_item_ids: Vec<String>,
    /// Replay invalidation only if the committed transcript still matches.
    pub refresh_digest: Option<String>,
}

/// Deterministic local mutations computed from authoritative remote deletions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MailboxDeletionPlan {
    pub whole_segments: Vec<WholeSegmentDeletion>,
    /// Already removed before interruption. Refresh derived data only.
    pub removed_before_restart: Vec<(String, String)>,
    pub edited_segments: Vec<SharedSegmentEdit>,
    /// Relocated shared attachment files & updated surviving transcripts that
    /// must be indexed so surviving replies keep working seamlessly.
    pub reindex_paths: Vec<PathBuf>,
    /// Relocated unread raw attachment inputs `(day, segment, path)` that need
    /// `observe.observing` re-announcement so Sense reads them at their new host.
    pub pending_raw_files: Vec<(String, String, PathBuf)>,
}

impl MailboxDeletionPlan {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.whole_segments.is_empty()
            && self.removed_before_restart.is_empty()
            && self.edited_segments.is_empty()
            && self.reindex_paths.is_empty()
            && self.pending_raw_files.is_empty()
    }
}

/// Confirmed local mutations actually executed on disk by [`DeletionReconcileHook`].
/// Bookkeeping (`landed.jsonl`, `decisions.jsonl`, `parent_links.jsonl`, etc.)
/// drops ONLY what is confirmed here so interrupted or locked segments retry safely.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppliedMailboxDeletions {
    pub deleted_sent_keys: Vec<String>,
    pub deleted_segments: Vec<String>,
    /// `(parent_key, sent_key)` pairs whose `reply_to` was stripped.
    pub stripped_parent_links: Vec<(String, String)>,
    pub deleted_item_ids: Vec<String>,
}

/// Callback invoked during sync to apply authoritative mailbox deletions to the
/// journal (removing segment directories/items via `solstone-core-removals`,
/// invalidating stale `sense.json`, updating search, and rebuilding derived outputs).
pub type DeletionReconcileHook<'a> =
    &'a dyn Fn(&Path, &MailboxDeletionPlan) -> Result<AppliedMailboxDeletions>;

/// Summary of one reconciliation pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReconcileOutcome {
    pub deleted_sent_messages: usize,
    pub stripped_parents: usize,
}

/// Ensure `config/email/parent_links.jsonl` covers any legacy landed replies
/// recorded in `decisions.jsonl` prior to parent-link persistence.
pub(crate) fn ensure_parent_links_backfilled(
    root: &Path,
    decisions: &[Decision],
    landed: &[&LandedRecord],
    cache: &HeaderCache,
) -> Result<Vec<ParentLinkRecord>> {
    let mut links = store::read_parent_links(root)?;
    let existing_sent: HashSet<_> = links
        .iter()
        .map(|l| (l.segment_rel.clone(), l.sent_key.clone()))
        .collect();
    let landed_by_key: HashMap<&str, &LandedRecord> =
        landed.iter().map(|&r| (r.key.as_str(), r)).collect();
    let mut added = false;

    for d in decisions {
        let Some(parent_key) = d.parent.parent_key.as_deref() else {
            continue;
        };
        let Some(rec) = landed_by_key.get(d.key.as_str()) else {
            continue;
        };
        if existing_sent.contains(&(rec.segment_rel.clone(), d.key.clone())) {
            continue;
        }
        let parent_hdr = cache.get(parent_key).ok().flatten();
        let parent_gm_msgid = parent_hdr
            .as_ref()
            .and_then(|h| h.gm_msgid.clone())
            .or_else(|| parent_key.strip_prefix("gm:").map(str::to_owned));
        let parent_email_id = parent_hdr
            .as_ref()
            .and_then(|h| h.email_id.clone())
            .or_else(|| parent_key.strip_prefix("oid:").map(str::to_owned));
        links.push(ParentLinkRecord {
            parent_key: parent_key.to_owned(),
            parent_gm_msgid,
            parent_email_id,
            parent_message_id: parent_hdr.as_ref().and_then(|h| h.message_id.clone()),
            parent_mailbox: parent_hdr.as_ref().map(|h| h.location.mailbox.clone()),
            parent_uid_validity: parent_hdr.as_ref().map_or(0, |h| h.location.uid_validity),
            parent_uid: parent_hdr.as_ref().map_or(0, |h| h.location.uid),
            sent_key: rec.key.clone(),
            day: rec.day.clone(),
            segment: rec.segment.clone(),
            segment_rel: rec.segment_rel.clone(),
        });
        added = true;
    }

    if added {
        store::write_parent_links(root, &links)?;
    }
    Ok(links)
}

/// Run authoritative mailbox-deletion reconciliation on a healthy, uncapped,
/// completely scanned mailbox set.
#[allow(clippy::too_many_arguments)]
pub(crate) fn reconcile_mailbox_deletions(
    root: &Path,
    source: &mut dyn ImapSource,
    mailboxes: &[MailboxInfo],
    uid_validity_changed: &BTreeSet<String>,
    identity: &AccountIdentity,
    folder_cap_active: bool,
    now: Timestamp,
    decisions: &mut Vec<Decision>,
    landed: &mut Vec<LandedRecord>,
    on_delete: DeletionReconcileHook<'_>,
) -> Result<ReconcileOutcome> {
    if let Some(outcome) = rewrite::resume(root, identity, landed, decisions, on_delete)? {
        return Ok(outcome);
    }
    if folder_cap_active || landed.is_empty() || mailboxes.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    // Keys are unique within a mailbox. A retained record and the
    // transcript it names must agree before the server can speak for it.
    let mailbox_id = identity.storage_key();
    // A whole segment can be removed at once. Exclude it entirely when
    // its ledger entries disagree about who can authorize that removal.
    let mut seg_owner_match: HashMap<&str, bool> = landed
        .iter()
        .filter(|r| match &r.mailbox_id {
            Some(id) => id != &mailbox_id,
            None => identity.imap_id.is_some(),
        })
        .map(|r| (r.segment_rel.as_str(), false))
        .collect();
    let live_landed: Vec<&LandedRecord> = landed
        .iter()
        .zip(store::landed_liveness(root, landed))
        .filter(|(r, live)| {
            *live
                && *seg_owner_match
                    .entry(r.segment_rel.as_str())
                    .or_insert_with(|| segment_belongs_to_account(root, &r.segment_rel, identity))
        })
        .map(|(r, _)| r)
        .collect();
    if live_landed.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    let mut cache = HeaderCache::open(&store::header_cache_path(root))?;
    let mut parent_links = ensure_parent_links_backfilled(root, decisions, &live_landed, &cache)?;
    let decision_by_key: HashMap<&str, &Decision> =
        decisions.iter().map(|d| (d.key.as_str(), d)).collect();
    let fallback_mailbox = mailboxes
        .first()
        .map(|m| m.name.clone())
        .unwrap_or_default();

    // Collect tracked messages for all live sent exchanges AND all live answered parents.
    let mut tracked_by_key: BTreeMap<String, TrackedMessage> = BTreeMap::new();
    let live_sent: HashMap<String, String> = live_landed
        .iter()
        .map(|r| (r.key.clone(), r.segment_rel.clone()))
        .collect();
    let current_link = |l: &ParentLinkRecord| live_sent.get(&l.sent_key) == Some(&l.segment_rel);

    for rec in &live_landed {
        let cached = cache.get(&rec.key).ok().flatten();
        let dec = decision_by_key.get(rec.key.as_str()).copied();
        let gm_msgid = cached
            .as_ref()
            .and_then(|h| h.gm_msgid.clone())
            .or_else(|| dec.and_then(|d| d.reference.gm_msgid.clone()))
            .or_else(|| rec.key.strip_prefix("gm:").map(str::to_owned));
        let email_id = cached
            .as_ref()
            .and_then(|h| h.email_id.clone())
            .or_else(|| rec.key.strip_prefix("oid:").map(str::to_owned));
        let message_id = cached
            .as_ref()
            .and_then(|h| h.message_id.clone())
            .or_else(|| dec.and_then(|d| d.reference.message_id.clone()));
        let locations: Vec<Location> = match &cached {
            Some(h) => h.all_locations().cloned().collect(),
            None => match dec.filter(|d| !d.reference.mailbox.is_empty()) {
                Some(d) => vec![Location {
                    mailbox: d.reference.mailbox.clone(),
                    uid_validity: d.reference.uid_validity,
                    uid: d.reference.uid,
                }],
                None => vec![Location {
                    mailbox: fallback_mailbox.clone(),
                    uid_validity: 0,
                    uid: 0,
                }],
            },
        };
        tracked_by_key.insert(
            rec.key.clone(),
            TrackedMessage {
                key: rec.key.clone(),
                locations,
                gm_msgid,
                email_id,
                message_id,
            },
        );
    }

    for link in &parent_links {
        if !current_link(link) {
            continue;
        }
        if tracked_by_key.contains_key(&link.parent_key) {
            continue;
        }
        let cached = cache.get(&link.parent_key).ok().flatten();
        let gm_msgid = cached
            .as_ref()
            .and_then(|h| h.gm_msgid.clone())
            .or_else(|| link.parent_gm_msgid.clone())
            .or_else(|| link.parent_key.strip_prefix("gm:").map(str::to_owned));
        let email_id = cached
            .as_ref()
            .and_then(|h| h.email_id.clone())
            .or_else(|| link.parent_email_id.clone())
            .or_else(|| link.parent_key.strip_prefix("oid:").map(str::to_owned));
        let message_id = cached
            .as_ref()
            .and_then(|h| h.message_id.clone())
            .or_else(|| link.parent_message_id.clone());
        let locations: Vec<Location> = match &cached {
            Some(h) => h.all_locations().cloned().collect(),
            None => vec![Location {
                mailbox: link
                    .parent_mailbox
                    .clone()
                    .unwrap_or_else(|| fallback_mailbox.clone()),
                uid_validity: link.parent_uid_validity,
                uid: link.parent_uid,
            }],
        };
        tracked_by_key.insert(
            link.parent_key.clone(),
            TrackedMessage {
                key: link.parent_key.clone(),
                locations,
                gm_msgid,
                email_id,
                message_id,
            },
        );
    }

    // Missing headers are unknown. A remembered refusal must never
    // authorize a mailbox query or deletion for that location.
    let gaps = cache.header_retries()?;
    let tracked: Vec<TrackedMessage> = tracked_by_key
        .into_values()
        .filter(|item| {
            gaps.is_empty()
                || !item
                    .locations
                    .iter()
                    .any(|loc| gaps.contains(&(loc.mailbox.clone(), loc.uid_validity, loc.uid)))
        })
        .collect();
    if tracked.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    let statuses =
        source.verify_with_header_retries(mailboxes, &tracked, folder_cap_active, &gaps)?;
    let mut persisted_guard = store::read_deletion_guard(root)?;
    let mut guard = if !persisted_guard.belongs_to(identity) {
        DeletionGuardState::for_identity(identity)
    } else {
        let mut g = persisted_guard.clone();
        g.account = identity.account.clone();
        g.account_subject = identity.account_subject.clone();
        g
    };

    let guard_decision = evaluate_deletion_guards(
        &tracked,
        mailboxes,
        &statuses,
        uid_validity_changed,
        now.as_millisecond(),
        &mut guard,
    );
    if guard_decision.held_vanished_messages > 0 {
        log::warn!(
            "email sync: keeping {} message(s) from {} folder(s) that answer empty, are no longer \
             listed, or lost every held message at once; removing none of them this sync",
            guard_decision.held_vanished_messages,
            guard_decision.held_vanished_folders
        );
    }
    if guard_decision.held_pending_messages > 0 {
        log::info!(
            "email sync: waiting to confirm {} permanently deleted message(s) on a later sync",
            guard_decision.held_pending_messages
        );
    }
    if guard_decision.released_vanished_folders > 0 {
        log::info!(
            "email sync: {} folder(s) stayed empty or unlisted across {} syncs over 24 hours; \
             reconciling their missing messages",
            guard_decision.released_vanished_folders,
            VANISHED_FOLDER_CONFIRM_MIN_SYNCS
        );
    }
    save_guard_if_changed(root, &guard, &mut persisted_guard)?;

    let deleted_keys = guard_decision.confirmed_deleted;
    if deleted_keys.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    let deleting_sent_keys: HashSet<String> = live_landed
        .iter()
        .filter(|r| deleted_keys.contains(&r.key))
        .map(|r| r.key.clone())
        .collect();

    let deleting_parent_keys: HashSet<String> = parent_links
        .iter()
        .filter(|l| {
            current_link(l)
                && !deleting_sent_keys.contains(&l.sent_key)
                && deleted_keys.contains(&l.parent_key)
        })
        .map(|l| l.parent_key.clone())
        .collect();

    if deleting_sent_keys.is_empty() && deleting_parent_keys.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    // Group live landed records by segment to separate whole-segment deletions
    // from shared 5-minute segment row removals.
    let mut by_segment: BTreeMap<String, Vec<&LandedRecord>> = BTreeMap::new();
    for rec in &live_landed {
        by_segment
            .entry(rec.segment_rel.clone())
            .or_default()
            .push(*rec);
    }

    let mut losing_coords: Vec<(String, String)> = Vec::new();
    let mut whole_segment_rels: HashSet<String> = HashSet::new();
    for (seg_rel, recs) in &by_segment {
        if recs.iter().all(|r| deleting_sent_keys.contains(&r.key)) {
            whole_segment_rels.insert(seg_rel.clone());
            if let Some(first) = recs.first() {
                losing_coords.push((first.day.clone(), first.segment.clone()));
            }
        } else if recs.iter().any(|r| deleting_sent_keys.contains(&r.key))
            && let Some(first) = recs.first()
        {
            losing_coords.push((first.day.clone(), first.segment.clone()));
        }
    }

    // Step 1: Before any whole segment is deleted (or any shared segment drops
    // turns), relocate any shared parent attachments hosted inside it that are
    // still referenced by surviving replies in another segment (whose parent is
    // NOT deleted).
    let stripping_replies = parent_links
        .iter()
        .filter(|l| current_link(l) && deleting_parent_keys.contains(&l.parent_key))
        .map(|l| (l.segment_rel.clone(), l.sent_key.clone()))
        .collect();
    let relocation = attachment_sync::relocate_shared_items_before_removal(
        root,
        &losing_coords,
        &deleting_sent_keys,
        &stripping_replies,
    )?;
    let reindex_paths = relocation.reindex_paths;
    let pending_raw_files = relocation.pending_raw_files;
    let relocated_item_ids: HashSet<String> = relocation
        .vacated_host_items
        .iter()
        .map(|(_, _, id)| id.clone())
        .collect();

    // Build whole-segment deletions (after relocation, remaining hosted items go with it).
    let mut whole_segments = Vec::new();
    for (seg_rel, recs) in &by_segment {
        if !whole_segment_rels.contains(seg_rel) {
            continue;
        }
        let Some(first) = recs.first() else {
            continue;
        };
        let item_ids =
            attachment_sync::hosted_item_ids_in_segment(root, &first.day, &first.segment)?;
        whole_segments.push(WholeSegmentDeletion {
            day: first.day.clone(),
            segment: first.segment.clone(),
            segment_rel: seg_rel.clone(),
            sent_keys: recs.iter().map(|r| r.key.clone()).collect(),
            item_ids,
        });
    }

    // Build shared-segment edits (for deleted sent turns inside surviving shared
    // segments AND/OR stripped reply_to parents inside surviving segments).
    let mut edits_by_seg: BTreeMap<String, SharedSegmentEdit> = BTreeMap::new();
    let mut host_lookup: Option<HashMap<String, (String, String)>> = None;
    let mut parent_items_to_remove: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();

    for (seg_rel, recs) in &by_segment {
        if whole_segment_rels.contains(seg_rel) {
            continue;
        }
        let Some(first) = recs.first() else {
            continue;
        };
        let remove_sent: Vec<String> = recs
            .iter()
            .filter(|r| deleting_sent_keys.contains(&r.key))
            .map(|r| r.key.clone())
            .collect();

        let mut strip_reply_to = Vec::new();
        let mut strip_sent_keys = Vec::new();
        for rec in recs {
            if deleting_sent_keys.contains(&rec.key) {
                continue;
            }
            for link in &parent_links {
                if link.segment_rel == rec.segment_rel
                    && link.sent_key == rec.key
                    && deleting_parent_keys.contains(&link.parent_key)
                {
                    let entry = StripReplyTo {
                        sent_key: rec.key.clone(),
                        parent_key: link.parent_key.clone(),
                    };
                    if !strip_reply_to.contains(&entry) {
                        strip_reply_to.push(entry);
                    }
                    if !strip_sent_keys.contains(&rec.key) {
                        strip_sent_keys.push(rec.key.clone());
                    }
                }
            }
        }

        if remove_sent.is_empty() && strip_reply_to.is_empty() {
            continue;
        }

        // Inspect conversation_transcript.jsonl to discover sole-owned items of
        // removed sent rows and all items of stripped reply_to parents.
        let (local_remove_items, external_parent_items) = collect_removed_item_ids(
            root,
            seg_rel,
            &first.day,
            &first.segment,
            &remove_sent,
            &strip_sent_keys,
            &mut host_lookup,
        )?;
        for ((host_day, host_seg), id) in external_parent_items {
            parent_items_to_remove
                .entry((host_day, host_seg))
                .or_default()
                .insert(id);
        }

        edits_by_seg.insert(
            seg_rel.clone(),
            SharedSegmentEdit {
                day: first.day.clone(),
                segment: first.segment.clone(),
                segment_rel: seg_rel.clone(),
                remove_sent_keys: remove_sent,
                strip_reply_to,
                remove_item_ids: local_remove_items,
                vacated_item_ids: Vec::new(),
                refresh_digest: None,
            },
        );
    }

    // Attach any cross-segment parent items hosted in another surviving segment,
    // plus any vacated old host copies inside surviving partially-edited segments.
    for (host_day, host_seg, id) in relocation.vacated_host_items {
        let host_rel = format!("{host_day}/{}/{host_seg}", store::EMAIL_STREAM);
        if whole_segment_rels.contains(&host_rel) {
            continue;
        }
        let edit = edits_by_seg
            .entry(host_rel.clone())
            .or_insert_with(|| SharedSegmentEdit {
                day: host_day,
                segment: host_seg,
                segment_rel: host_rel,
                ..SharedSegmentEdit::default()
            });
        if !edit.vacated_item_ids.contains(&id) {
            edit.vacated_item_ids.push(id);
        }
    }
    for ((host_day, host_seg), ids) in parent_items_to_remove {
        let host_rel = format!("{host_day}/{}/{host_seg}", store::EMAIL_STREAM);
        if whole_segment_rels.contains(&host_rel) {
            continue;
        }
        let edit = edits_by_seg
            .entry(host_rel.clone())
            .or_insert_with(|| SharedSegmentEdit {
                day: host_day,
                segment: host_seg,
                segment_rel: host_rel,
                ..SharedSegmentEdit::default()
            });
        for id in ids {
            if !edit.remove_item_ids.contains(&id) {
                edit.remove_item_ids.push(id);
            }
        }
    }

    let plan = MailboxDeletionPlan {
        whole_segments,
        removed_before_restart: Vec::new(),
        edited_segments: edits_by_seg.into_values().collect(),
        reindex_paths,
        pending_raw_files,
    };
    if plan.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    // Step 2: Execute immediate local deletion via caller hook.
    let applied = on_delete(root, &plan)?;
    if !relocated_item_ids.is_empty() {
        attachment_sync::acknowledge_relocation(
            root,
            &applied.deleted_item_ids,
            &applied.deleted_segments,
        )?;
    }
    let removed = |key: &str, rel: &str| {
        plan.whole_segments
            .iter()
            .any(|w| w.segment_rel == rel && w.sent_keys.iter().any(|k| k == key))
            || plan
                .edited_segments
                .iter()
                .any(|e| e.segment_rel == rel && e.remove_sent_keys.iter().any(|k| k == key))
    };

    // Step 3: Update durable email bookkeeping ONLY for confirmed applied deletions
    // so any skipped/locked segment retries safely on the next sync.
    let applied_sent: HashSet<&str> = applied
        .deleted_sent_keys
        .iter()
        .map(String::as_str)
        .collect();
    let applied_segs: HashSet<&str> = applied
        .deleted_segments
        .iter()
        .map(String::as_str)
        .collect();
    let applied_parent_pairs: HashSet<(&str, &str)> = applied
        .stripped_parent_links
        .iter()
        .map(|(p, s)| (p.as_str(), s.as_str()))
        .collect();
    let applied_parents: HashSet<&str> = applied
        .stripped_parent_links
        .iter()
        .map(|(p, _)| p.as_str())
        .collect();

    if !applied_sent.is_empty() {
        landed.retain(|r| {
            live_sent.get(&r.key) != Some(&r.segment_rel)
                || !applied_sent.contains(r.key.as_str())
                || !removed(&r.key, &r.segment_rel)
        });

        decisions.retain(|d| !applied_sent.contains(d.key.as_str()));
        let mut runs = store::read_runs(root)?;
        for run in &mut runs {
            run.segments.retain(|s| !applied_segs.contains(s.as_str()));
            run.messages = landed.iter().filter(|r| r.run_id == run.id).count();
        }
        runs.retain(|r| r.messages > 0 && !r.segments.is_empty());
        store::write_runs(root, &runs)?;
    }

    if !applied_parent_pairs.is_empty() {
        for d in decisions.iter_mut() {
            if let Some(pk) = d.parent.parent_key.as_deref()
                && applied_parent_pairs.contains(&(pk, d.key.as_str()))
            {
                d.parent = ParentOutcome::default();
            }
        }
    }

    if !applied_sent.is_empty() || !applied_parent_pairs.is_empty() {
        store::write_decisions(root, decisions)?;

        parent_links.retain(|l| {
            !current_link(l)
                || !(applied_sent.contains(l.sent_key.as_str())
                    && removed(&l.sent_key, &l.segment_rel)
                    || applied_parent_pairs.contains(&(l.parent_key.as_str(), l.sent_key.as_str()))
                        && plan.edited_segments.iter().any(|e| {
                            e.segment_rel == l.segment_rel
                                && e.strip_reply_to.iter().any(|p| {
                                    p.sent_key == l.sent_key && p.parent_key == l.parent_key
                                })
                        }))
        });
        store::write_parent_links(root, &parent_links)?;

        let mut cache_delete: Vec<String> = applied.deleted_sent_keys.clone();
        // Drop a deleted parent from headers.sqlite only when no live reply still links to it.
        let still_linked_parents: HashSet<&str> = parent_links
            .iter()
            .filter(|l| current_link(l))
            .map(|l| l.parent_key.as_str())
            .collect();
        let mut deleted_parent_list: Vec<String> = Vec::new();
        for pk in applied_parents {
            if !still_linked_parents.contains(pk) {
                cache_delete.push(pk.to_owned());
                deleted_parent_list.push(pk.to_owned());
            }
        }
        cache.delete_keys(&cache_delete)?;

        let deleted_items_to_forget: Vec<String> = applied
            .deleted_item_ids
            .iter()
            .filter(|id| !relocated_item_ids.contains(id.as_str()))
            .cloned()
            .collect();
        let storage_key = identity.storage_key();
        attachment_sync::forget_deleted_state(
            root,
            &storage_key,
            &applied.deleted_sent_keys,
            &deleted_parent_list,
            &deleted_items_to_forget,
        )?;

        let mut state = store::read_state(root)?;
        let eligible_sent = decisions.iter().filter(|d| d.outcome == "selected").count();
        let left_out = decisions.iter().filter(|d| d.outcome == "left_out").count();
        state.scan_sent_found = eligible_sent + left_out;
        state.scan_eligible_sent = eligible_sent;
        state.scan_checked = cache.count().unwrap_or(state.scan_checked);
        store::write_state(root, &state)?;

        let mut removed_keys: HashSet<&str> = applied_sent.clone();
        for pk in &deleted_parent_list {
            removed_keys.insert(pk.as_str());
        }
        for key in &removed_keys {
            guard.pending_deletions.remove(*key);
        }
        let mut remaining_folders: HashSet<&str> = HashSet::new();
        for item in &tracked {
            if removed_keys.contains(item.key.as_str()) {
                continue;
            }
            for loc in &item.locations {
                remaining_folders.insert(loc.mailbox.as_str());
            }
        }
        guard
            .vanished_folders
            .retain(|folder, _| remaining_folders.contains(folder.as_str()));

        // Reset the scan cursor of any empty or unlisted folder whose vanish hold
        // released deletions, so mail that later returns to that folder — even
        // under its original UIDs and UIDVALIDITY — is rediscovered and synced.
        for folder in &guard_decision.released_empty_folders {
            let had_applied_removal = tracked.iter().any(|item| {
                removed_keys.contains(item.key.as_str())
                    && item.locations.iter().any(|loc| loc.mailbox == *folder)
            });
            if had_applied_removal {
                cache.reset_scan_cursor(folder)?;
            }
        }

        save_guard_if_changed(root, &guard, &mut persisted_guard)?;
    }

    if !applied_sent.is_empty() {
        store::write_landed(root, landed)?;
    }
    if !plan.edited_segments.is_empty() || !applied.deleted_segments.is_empty() {
        rewrite::clear(root)?;
    }
    Ok(ReconcileOutcome {
        deleted_sent_messages: applied.deleted_sent_keys.len(),
        stripped_parents: applied.stripped_parent_links.len(),
    })
}

fn save_guard_if_changed(
    root: &Path,
    guard: &DeletionGuardState,
    persisted: &mut DeletionGuardState,
) -> Result<()> {
    if guard.is_empty() {
        if !persisted.is_empty()
            || !persisted.account.is_empty()
            || persisted.account_subject.is_some()
        {
            store::clear_deletion_guard(root);
            *persisted = DeletionGuardState::default();
        }
        return Ok(());
    }
    if guard != persisted {
        store::write_deletion_guard(root, guard)?;
        *persisted = guard.clone();
    }
    Ok(())
}

/// Decision produced by [`evaluate_deletion_guards`] for one sync pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct GuardDecision {
    confirmed_deleted: HashSet<String>,
    held_vanished_folders: usize,
    held_vanished_messages: usize,
    held_pending_messages: usize,
    released_vanished_folders: usize,
    released_empty_folders: BTreeSet<String>,
}

/// Apply both deletion confirmation guards to one clean, uncapped reconciliation pass:
///
/// 1. **Per-message two-sync confirmation:** a message seen in provider Trash
///    (or flagged `\Deleted` with no live copy) confirms immediately. A message
///    reading `PermanentlyDeleted` without a Trash sighting is removed only
///    after two syncs at least [`PERMANENT_DELETE_CONFIRM_MIN_AGE_MS`] apart
///    agree it is gone. Reading `Live` clears any pending record.
/// 2. **Folder mass-vanish guard with timed release:** when a folder answers
///    empty (`EXISTS 0`), is no longer listed, or loses every held message at
///    once (`>= 2` held), its `PermanentlyDeleted` messages are held until the
///    folder stays vanished with unchanged `UIDVALIDITY` across at least
///    [`VANISHED_FOLDER_CONFIRM_MIN_SYNCS`] syncs spanning at least
///    [`VANISHED_FOLDER_CONFIRM_MIN_SPAN_MS`]. A `UIDVALIDITY` change resets
///    the window and is never treated as deletion. A message seen in Trash
///    still confirms on its own without unlocking the folder's other messages.
fn evaluate_deletion_guards(
    tracked: &[TrackedMessage],
    mailboxes: &[MailboxInfo],
    statuses: &HashMap<String, RemoteMessageStatus>,
    uid_validity_changed: &BTreeSet<String>,
    now_ms: i64,
    guard: &mut DeletionGuardState,
) -> GuardDecision {
    let tracked_keys: HashSet<&str> = tracked.iter().map(|t| t.key.as_str()).collect();
    guard
        .pending_deletions
        .retain(|k, _| tracked_keys.contains(k.as_str()));

    let status_of = |k: &str| {
        statuses
            .get(k)
            .copied()
            .unwrap_or(RemoteMessageStatus::Unknown)
    };

    // Step 1: per-folder vanish guard + 3-sync / 24-hour unchanged-UIDVALIDITY release.
    // Evaluated before per-message confirmation so a suspect empty/unlisted folder
    // never seeds `pending_deletions`, and a folder that already cleared the stricter
    // 3-sync / 24-hour bar releases its messages without an extra sync wait.
    let mut held: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut folder_loc_uvs: HashMap<(&str, &str), BTreeSet<u32>> = HashMap::new();
    for item in tracked {
        for loc in &item.locations {
            held.entry(loc.mailbox.as_str())
                .or_default()
                .insert(item.key.as_str());
            if loc.uid_validity != 0 {
                folder_loc_uvs
                    .entry((loc.mailbox.as_str(), item.key.as_str()))
                    .or_default()
                    .insert(loc.uid_validity);
            }
        }
    }

    guard
        .vanished_folders
        .retain(|folder, _| held.contains_key(folder.as_str()));

    let mut vanish_keep: HashSet<&str> = HashSet::new();
    let mut vanish_released_folders: HashSet<&str> = HashSet::new();
    let mut held_vanished_folders = 0usize;
    let mut released_vanished_folders = 0usize;
    let mut released_empty_folders: BTreeSet<String> = BTreeSet::new();

    for (folder, keys) in &held {
        let missing: Vec<&str> = keys
            .iter()
            .copied()
            .filter(|k| status_of(k) == RemoteMessageStatus::PermanentlyDeleted)
            .collect();
        let mb_opt = mailboxes.iter().find(|m| m.name == *folder);
        let answers_empty = mb_opt.is_none_or(|m| m.exists == 0);
        let any_unknown = keys
            .iter()
            .any(|k| status_of(k) == RemoteMessageStatus::Unknown);

        if missing.is_empty() {
            if !(answers_empty && any_unknown) {
                guard.vanished_folders.remove(*folder);
            }
            continue;
        }

        let vanished = answers_empty || (keys.len() >= 2 && missing.len() == keys.len());
        if !vanished {
            guard.vanished_folders.remove(*folder);
            continue;
        }

        let current_uv = mb_opt.and_then(|m| (m.uid_validity != 0).then_some(m.uid_validity));
        let mut expected_uvs: BTreeSet<u32> = BTreeSet::new();
        for &k in &missing {
            if let Some(uvs) = folder_loc_uvs.get(&(*folder, k)) {
                expected_uvs.extend(uvs.iter().copied());
            }
        }
        let prev_uv = guard
            .vanished_folders
            .get(*folder)
            .and_then(|v| v.uid_validity);

        let uv_changed = uid_validity_changed.contains(*folder)
            || current_uv.is_some_and(|u| expected_uvs.iter().any(|&exp| exp != u))
            || current_uv.is_some_and(|u| prev_uv.is_some_and(|p| p != u));

        if uv_changed {
            guard.vanished_folders.remove(*folder);
            for &k in &missing {
                guard.pending_deletions.remove(k);
            }
            held_vanished_folders += 1;
            vanish_keep.extend(missing);
            continue;
        }

        let pinned_uv = current_uv
            .or_else(|| (expected_uvs.len() == 1).then(|| *expected_uvs.iter().next().unwrap()))
            .or(prev_uv);

        let entry = guard
            .vanished_folders
            .entry((*folder).to_owned())
            .and_modify(|v| {
                if now_ms < v.first_seen_ms || now_ms < v.last_seen_ms {
                    v.first_seen_ms = now_ms;
                    v.last_seen_ms = now_ms;
                    v.sync_count = 1;
                    v.uid_validity = pinned_uv;
                } else {
                    v.last_seen_ms = now_ms;
                    v.sync_count = v.sync_count.saturating_add(1);
                    if v.uid_validity.is_none() {
                        v.uid_validity = pinned_uv;
                    }
                }
            })
            .or_insert_with(|| VanishedFolderState {
                first_seen_ms: now_ms,
                last_seen_ms: now_ms,
                sync_count: 1,
                uid_validity: pinned_uv,
            });

        let confirmed_vanish = entry.sync_count >= VANISHED_FOLDER_CONFIRM_MIN_SYNCS
            && now_ms.saturating_sub(entry.first_seen_ms) >= VANISHED_FOLDER_CONFIRM_MIN_SPAN_MS;

        if confirmed_vanish {
            released_vanished_folders += 1;
            vanish_released_folders.insert(*folder);
            if answers_empty {
                released_empty_folders.insert((*folder).to_owned());
            }
        } else {
            held_vanished_folders += 1;
            vanish_keep.extend(missing);
        }
    }

    // Step 2: per-message confirmation for messages not held by Step 1.
    let mut confirmed_deleted: HashSet<String> = HashSet::new();
    let mut pending_held: HashSet<&str> = HashSet::new();

    for item in tracked {
        match status_of(&item.key) {
            RemoteMessageStatus::Live => {
                guard.pending_deletions.remove(&item.key);
            }
            RemoteMessageStatus::InProviderTrash => {
                guard.pending_deletions.remove(&item.key);
                confirmed_deleted.insert(item.key.clone());
            }
            RemoteMessageStatus::Unknown => {}
            RemoteMessageStatus::PermanentlyDeleted => {
                if vanish_keep.contains(item.key.as_str()) {
                    // Held by a vanished-folder guard: do not seed a new
                    // per-message pending anchor from a suspect empty listing.
                    continue;
                }
                if !item.locations.is_empty()
                    && item
                        .locations
                        .iter()
                        .all(|loc| vanish_released_folders.contains(loc.mailbox.as_str()))
                {
                    confirmed_deleted.insert(item.key.clone());
                    continue;
                }
                match guard.pending_deletions.get_mut(&item.key) {
                    Some(first_seen_ms) => {
                        if now_ms < *first_seen_ms {
                            // Clock moved backward: restart fail-closed.
                            *first_seen_ms = now_ms;
                            pending_held.insert(item.key.as_str());
                        } else if now_ms.saturating_sub(*first_seen_ms)
                            >= PERMANENT_DELETE_CONFIRM_MIN_AGE_MS
                        {
                            confirmed_deleted.insert(item.key.clone());
                        } else {
                            pending_held.insert(item.key.as_str());
                        }
                    }
                    None => {
                        guard.pending_deletions.insert(item.key.clone(), now_ms);
                        pending_held.insert(item.key.as_str());
                    }
                }
            }
        }
    }

    let held_vanished_messages = vanish_keep.len();
    let held_pending_messages = pending_held.len();

    GuardDecision {
        confirmed_deleted,
        held_vanished_folders,
        held_vanished_messages,
        held_pending_messages,
        released_vanished_folders,
        released_empty_folders,
    }
}

/// Determine which attachment `items/<id>/` directories in `seg_rel` (or hosted
/// externally for a deleted parent) should be deleted when removing `remove_sent`
/// rows and stripping `reply_to` from `strip_sent` rows.
#[allow(clippy::type_complexity)]
fn collect_removed_item_ids(
    root: &Path,
    seg_rel: &str,
    day: &str,
    segment: &str,
    remove_sent: &[String],
    strip_sent: &[String],
    host_lookup: &mut Option<HashMap<String, (String, String)>>,
) -> Result<(Vec<String>, Vec<((String, String), String)>)> {
    let transcript = root
        .join("chronicle")
        .join(seg_rel)
        .join("conversation_transcript.jsonl");
    let raw = fs::read_to_string(&transcript)
        .map_err(|e| crate::error::EmailError::Storage(e.to_string()))?;
    let remove_set: HashSet<&str> = remove_sent.iter().map(String::as_str).collect();
    let strip_set: HashSet<&str> = strip_sent.iter().map(String::as_str).collect();

    let mut surviving_local_refs: HashSet<String> = HashSet::new();
    let mut candidate_local_refs: BTreeSet<String> = BTreeSet::new();
    let mut stripped_parent_refs: BTreeSet<String> = BTreeSet::new();

    let seg_dir = root.join("chronicle").join(seg_rel);
    let phase1_index = solstone_core_format::content::segment_items::read_phase1_index(&seg_dir);

    for line in raw.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let row = serde_json::from_str::<Value>(line)
            .map_err(|e| crate::error::EmailError::Storage(e.to_string()))?;
        let sent_key = row
            .pointer("/email/key")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::error::EmailError::Storage("missing email key".into()))?;
        let resolve_ids = |is_reply_to: bool, arr: Option<&Value>| -> Vec<String> {
            arr.and_then(Value::as_array)
                .into_iter()
                .flat_map(|items| items.iter().enumerate())
                .filter_map(|(raw_idx, att)| {
                    let fallback = phase1_index
                        .get(
                            &solstone_core_format::content::segment_items::phase1_index_key(
                                sent_key,
                                is_reply_to,
                                raw_idx,
                            ),
                        )
                        .map(String::as_str);
                    solstone_core_format::content::segment_items::attachment_id_from_row(
                        att, fallback,
                    )
                    .map(str::to_owned)
                })
                .collect()
        };
        let own_ids = resolve_ids(false, row.get("attachments"));
        let reply_ids = resolve_ids(true, row.pointer("/reply_to/attachments"));

        if remove_set.contains(sent_key) {
            candidate_local_refs.extend(own_ids.into_iter().chain(reply_ids));
        } else if strip_set.contains(sent_key) {
            surviving_local_refs.extend(own_ids);
            stripped_parent_refs.extend(reply_ids);
        } else {
            surviving_local_refs.extend(own_ids.into_iter().chain(reply_ids));
        }
    }

    if candidate_local_refs.is_empty() && stripped_parent_refs.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }

    if host_lookup.is_none() {
        *host_lookup = Some(attachment_sync::hosted_item_locations(root)?);
    }
    let hosts = host_lookup.as_ref();

    let mut local_remove = Vec::new();
    let mut external_remove = Vec::new();

    for id in candidate_local_refs {
        if surviving_local_refs.contains(&id) {
            continue;
        }
        let hosted_here = hosts
            .and_then(|m| m.get(&id))
            .is_some_and(|(d, s)| d == day && s == segment);
        if hosted_here && !local_remove.contains(&id) {
            local_remove.push(id);
        }
    }

    for id in stripped_parent_refs {
        if let Some((h_day, h_seg)) = hosts.and_then(|m| m.get(&id)) {
            if h_day == day && h_seg == segment {
                if !local_remove.contains(&id) {
                    local_remove.push(id);
                }
            } else {
                external_remove.push(((h_day.clone(), h_seg.clone()), id));
            }
        }
    }

    Ok((local_remove, external_remove))
}

/// Return true iff `chronicle/<seg_rel>/conversation_transcript.jsonl` header
/// line 0 belongs to `identity` (matching immutable `/email/account_subject` when
/// present, otherwise case-insensitive `/email/account`). Missing or unreadable
/// headers fail closed (return false) so unknown provenance is never deleted.
fn segment_belongs_to_account(root: &Path, seg_rel: &str, identity: &AccountIdentity) -> bool {
    let transcript = root
        .join("chronicle")
        .join(seg_rel)
        .join("conversation_transcript.jsonl");
    let Ok(file) = fs::File::open(&transcript) else {
        return false;
    };
    let mut reader = BufReader::new(file);
    let mut first_line = String::new();
    if reader.read_line(&mut first_line).ok().unwrap_or(0) == 0 {
        return false;
    }
    let Ok(header) = serde_json::from_str::<Value>(&first_line) else {
        return false;
    };
    identity.owns_transcript_header(&header)
}

#[cfg(test)]
mod vanish_guard_tests {
    use super::*;

    const HOUR_MS: i64 = 60 * 60 * 1000;
    const BASE_MS: i64 = 1_764_400_000_000;

    fn folder(name: &str, exists: u32) -> MailboxInfo {
        folder_uv(name, exists, 7)
    }

    fn folder_uv(name: &str, exists: u32, uid_validity: u32) -> MailboxInfo {
        MailboxInfo {
            name: name.to_owned(),
            uid_validity,
            uid_next: 100,
            exists,
            ..MailboxInfo::default()
        }
    }

    fn held(key: &str, mailbox: &str, uid: u32) -> TrackedMessage {
        held_uv(key, mailbox, 7, uid)
    }

    fn held_uv(key: &str, mailbox: &str, uid_validity: u32, uid: u32) -> TrackedMessage {
        TrackedMessage {
            key: key.to_owned(),
            locations: vec![Location {
                mailbox: mailbox.to_owned(),
                uid_validity,
                uid,
            }],
            gm_msgid: None,
            email_id: None,
            message_id: Some(format!("<{key}@example.test>")),
        }
    }

    fn run_at(
        tracked: &[TrackedMessage],
        mailboxes: &[MailboxInfo],
        statuses: &[(&str, RemoteMessageStatus)],
        uid_validity_changed: &BTreeSet<String>,
        now_ms: i64,
        guard: &mut DeletionGuardState,
    ) -> (BTreeSet<String>, GuardDecision) {
        let statuses: HashMap<String, RemoteMessageStatus> = statuses
            .iter()
            .map(|(k, s)| ((*k).to_owned(), *s))
            .collect();
        let decision = evaluate_deletion_guards(
            tracked,
            mailboxes,
            &statuses,
            uid_validity_changed,
            now_ms,
            guard,
        );
        let deleted = decision.confirmed_deleted.iter().cloned().collect();
        (deleted, decision)
    }

    #[test]
    fn folder_answering_empty_removes_none_of_its_messages() {
        let mailboxes = [folder("INBOX", 3), folder("Sent", 0)];
        let tracked = [
            held("k", "Sent", 4),
            held("r", "Sent", 5),
            held("p", "INBOX", 1),
        ];
        let mut guard = DeletionGuardState::for_account("maya@example.test");
        let no_uv_change = BTreeSet::new();
        let (deleted, decision) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::PermanentlyDeleted),
                ("r", RemoteMessageStatus::PermanentlyDeleted),
                ("p", RemoteMessageStatus::Live),
            ],
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert!(deleted.is_empty(), "{deleted:?}");
        assert_eq!(decision.held_vanished_folders, 1);
        assert_eq!(decision.held_vanished_messages, 2);

        // A lone held message in a folder answering 0 is held back too.
        let mut guard_lone = DeletionGuardState::for_account("maya@example.test");
        let (deleted, decision) = run_at(
            &tracked[..1],
            &mailboxes,
            &[("k", RemoteMessageStatus::PermanentlyDeleted)],
            &no_uv_change,
            BASE_MS,
            &mut guard_lone,
        );
        assert!(deleted.is_empty(), "{deleted:?}");
        assert_eq!(decision.held_vanished_messages, 1);
    }

    #[test]
    fn folder_answering_empty_after_earlier_moves_removes_none_of_its_messages() {
        let mailboxes = [
            folder("INBOX", 3),
            folder("Sent", 0),
            folder("Archive", 1),
            folder("Junk", 1),
        ];
        let tracked = [
            held("k", "Sent", 1),
            held("r", "Sent", 6),
            held("a", "Sent", 4),
            held("u", "Sent", 5),
            held("p", "INBOX", 1),
        ];
        let statuses = [
            ("k", RemoteMessageStatus::PermanentlyDeleted),
            ("r", RemoteMessageStatus::PermanentlyDeleted),
            ("a", RemoteMessageStatus::Live),
            ("u", RemoteMessageStatus::Live),
            ("p", RemoteMessageStatus::Live),
        ];
        let mut guard = DeletionGuardState::for_account("maya@example.test");
        let no_uv_change = BTreeSet::new();
        let (deleted, decision) = run_at(
            &tracked,
            &mailboxes,
            &statuses,
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert!(deleted.is_empty(), "{deleted:?}");
        assert_eq!(decision.held_vanished_folders, 1);
        assert_eq!(decision.held_vanished_messages, 2);

        // The same moves with Sent still listing messages: one missing message
        // is held on the first sync and reconciles on the second confirming sync.
        let listed = [folder("INBOX", 3), folder("Sent", 2)];
        let single_statuses = [
            ("k", RemoteMessageStatus::PermanentlyDeleted),
            ("r", RemoteMessageStatus::Live),
            ("a", RemoteMessageStatus::Live),
            ("u", RemoteMessageStatus::Live),
            ("p", RemoteMessageStatus::Live),
        ];
        let mut guard_listed = DeletionGuardState::for_account("maya@example.test");
        let (deleted_1, decision_1) = run_at(
            &tracked,
            &listed,
            &single_statuses,
            &no_uv_change,
            BASE_MS,
            &mut guard_listed,
        );
        assert!(deleted_1.is_empty(), "{deleted_1:?}");
        assert_eq!(decision_1.held_pending_messages, 1);
        assert_eq!(decision_1.held_vanished_folders, 0);

        let (deleted_2, decision_2) = run_at(
            &tracked,
            &listed,
            &single_statuses,
            &no_uv_change,
            BASE_MS + HOUR_MS,
            &mut guard_listed,
        );
        assert_eq!(deleted_2, BTreeSet::from(["k".to_owned()]));
        assert_eq!(decision_2.held_vanished_folders, 0);
        assert_eq!(decision_2.held_pending_messages, 0);
    }

    #[test]
    fn every_held_message_missing_from_a_listed_folder_removes_none() {
        let mailboxes = [folder("[Gmail]/All Mail", 40)];
        let tracked = [
            held("a", "[Gmail]/All Mail", 1),
            held("b", "[Gmail]/All Mail", 2),
            held("c", "[Gmail]/All Mail", 3),
        ];
        let mut guard = DeletionGuardState::for_account("maya@example.test");
        let no_uv_change = BTreeSet::new();
        let (deleted, decision) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("a", RemoteMessageStatus::PermanentlyDeleted),
                ("b", RemoteMessageStatus::PermanentlyDeleted),
                ("c", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert!(deleted.is_empty(), "{deleted:?}");
        assert_eq!(decision.held_vanished_messages, 3);

        // A folder no longer listed at all is held back the same way.
        let mut guard_unlisted = DeletionGuardState::for_account("maya@example.test");
        let (deleted, _) = run_at(
            &tracked[..1],
            &[folder("INBOX", 5)],
            &[("a", RemoteMessageStatus::PermanentlyDeleted)],
            &no_uv_change,
            BASE_MS,
            &mut guard_unlisted,
        );
        assert!(deleted.is_empty(), "{deleted:?}");
    }

    #[test]
    fn permanent_deletion_requires_two_syncs_at_least_one_interval_apart_and_partial_vanish_recovers()
     {
        let mailboxes = [folder("INBOX", 3), folder("Sent", 3)];
        let tracked = [
            held("k", "Sent", 4),
            held("r", "Sent", 5),
            held("t", "Sent", 6),
            held("p", "INBOX", 1),
        ];
        let no_uv_change = BTreeSet::new();
        let mut guard = DeletionGuardState::for_account("maya@example.test");

        // Sync 1: partial vanish drops t (and r), while k stays Live -> neither removed.
        let (d1, dec1) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::Live),
                ("r", RemoteMessageStatus::PermanentlyDeleted),
                ("t", RemoteMessageStatus::PermanentlyDeleted),
                ("p", RemoteMessageStatus::Live),
            ],
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert!(d1.is_empty(), "{d1:?}");
        assert_eq!(dec1.held_pending_messages, 2);

        // Too soon (30 minutes later): still held, does not confirm early.
        let (d_early, dec_early) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::Live),
                ("r", RemoteMessageStatus::PermanentlyDeleted),
                ("t", RemoteMessageStatus::PermanentlyDeleted),
                ("p", RemoteMessageStatus::Live),
            ],
            &no_uv_change,
            BASE_MS + 30 * 60 * 1000,
            &mut guard,
        );
        assert!(d_early.is_empty(), "{d_early:?}");
        assert_eq!(dec_early.held_pending_messages, 2);

        // Sync 2 (1 hour later): r recovered (Live), t is still permanently deleted.
        // r is NOT removed and its pending record clears; t IS removed.
        let (d2, dec2) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::Live),
                ("r", RemoteMessageStatus::Live),
                ("t", RemoteMessageStatus::PermanentlyDeleted),
                ("p", RemoteMessageStatus::Live),
            ],
            &no_uv_change,
            BASE_MS + HOUR_MS,
            &mut guard,
        );
        assert_eq!(d2, BTreeSet::from(["t".to_owned()]));
        assert_eq!(dec2.held_pending_messages, 0);
        assert!(!guard.pending_deletions.contains_key("r"));

        // If r later vanishes once again, it must start a fresh two-sync hold.
        let (d3, dec3) = run_at(
            &tracked[..2],
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::Live),
                ("r", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS + 2 * HOUR_MS,
            &mut guard,
        );
        assert!(d3.is_empty(), "{d3:?}");
        assert_eq!(dec3.held_pending_messages, 1);

        // The sole held message of a non-empty folder also takes two syncs.
        let mut guard_single = DeletionGuardState::for_account("maya@example.test");
        let (ds1, _) = run_at(
            &tracked[3..],
            &mailboxes,
            &[("p", RemoteMessageStatus::PermanentlyDeleted)],
            &no_uv_change,
            BASE_MS,
            &mut guard_single,
        );
        assert!(ds1.is_empty());
        let (ds2, _) = run_at(
            &tracked[3..],
            &mailboxes,
            &[("p", RemoteMessageStatus::PermanentlyDeleted)],
            &no_uv_change,
            BASE_MS + HOUR_MS,
            &mut guard_single,
        );
        assert_eq!(ds2, BTreeSet::from(["p".to_owned()]));
    }

    #[test]
    fn messages_seen_in_provider_trash_still_reconcile_on_first_sync() {
        let mailboxes = [folder("Sent", 0)];
        let tracked = [held("k", "Sent", 4), held("r", "Sent", 5)];
        let mut guard = DeletionGuardState::for_account("maya@example.test");
        let no_uv_change = BTreeSet::new();
        let (deleted, decision) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::InProviderTrash),
                ("r", RemoteMessageStatus::InProviderTrash),
            ],
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert_eq!(deleted, BTreeSet::from(["k".to_owned(), "r".to_owned()]));
        assert_eq!(decision.held_vanished_folders, 0);
        assert_eq!(decision.held_pending_messages, 0);
    }

    #[test]
    fn one_trashed_message_does_not_unlock_a_folder_answering_empty() {
        let mailboxes = [folder("[Gmail]/All Mail", 0)];
        let tracked = [
            held("t", "[Gmail]/All Mail", 1),
            held("a", "[Gmail]/All Mail", 2),
            held("b", "[Gmail]/All Mail", 3),
        ];
        let mut guard = DeletionGuardState::for_account("maya@example.test");
        let no_uv_change = BTreeSet::new();
        let (deleted, decision) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("t", RemoteMessageStatus::InProviderTrash),
                ("a", RemoteMessageStatus::PermanentlyDeleted),
                ("b", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert_eq!(deleted, BTreeSet::from(["t".to_owned()]));
        assert_eq!(decision.held_vanished_folders, 1);
        assert_eq!(decision.held_vanished_messages, 2);
    }

    #[test]
    fn empty_or_unlisted_folder_requires_three_syncs_spanning_24h_with_same_uidvalidity() {
        let tracked = [held_uv("k", "Work", 7, 1), held_uv("r", "Work", 7, 2)];
        let empty = [folder_uv("Work", 0, 7)];
        let statuses = [
            ("k", RemoteMessageStatus::PermanentlyDeleted),
            ("r", RemoteMessageStatus::PermanentlyDeleted),
        ];
        let no_uv_change = BTreeSet::new();

        // Case 1: 3 syncs under 24 hours (0h, 12h, 23h 59m) -> removes nothing.
        let mut g_short = DeletionGuardState::for_account("maya@example.test");
        for offset in [0, 12 * HOUR_MS, 24 * HOUR_MS - 60_000] {
            let (d, _) = run_at(
                &tracked,
                &empty,
                &statuses,
                &no_uv_change,
                BASE_MS + offset,
                &mut g_short,
            );
            assert!(d.is_empty(), "removed under 24h at offset {offset}: {d:?}");
        }
        // Reaching 24 hours on the next sync confirms removal.
        let (d_24h, dec_24h) = run_at(
            &tracked,
            &empty,
            &statuses,
            &no_uv_change,
            BASE_MS + 24 * HOUR_MS,
            &mut g_short,
        );
        assert_eq!(d_24h, BTreeSet::from(["k".to_owned(), "r".to_owned()]));
        assert!(dec_24h.released_empty_folders.contains("Work"));

        // Case 2: fewer than 3 syncs over 24 hours (0h, 25h) -> removes nothing; 3rd sync confirms.
        let mut g_two = DeletionGuardState::for_account("maya@example.test");
        let (d1, _) = run_at(
            &tracked,
            &empty,
            &statuses,
            &no_uv_change,
            BASE_MS,
            &mut g_two,
        );
        assert!(d1.is_empty());
        let (d2, _) = run_at(
            &tracked,
            &empty,
            &statuses,
            &no_uv_change,
            BASE_MS + 25 * HOUR_MS,
            &mut g_two,
        );
        assert!(d2.is_empty(), "2 syncs over 24h must not remove");
        let (d3, _) = run_at(
            &tracked,
            &empty,
            &statuses,
            &no_uv_change,
            BASE_MS + 26 * HOUR_MS,
            &mut g_two,
        );
        assert_eq!(d3, BTreeSet::from(["k".to_owned(), "r".to_owned()]));

        // Case 3: unlisted folder for 3 syncs over 24 hours -> confirms on 3rd sync.
        let unlisted = [folder_uv("INBOX", 5, 3)];
        let mut g_unlisted = DeletionGuardState::for_account("maya@example.test");
        for offset in [0, 12 * HOUR_MS] {
            let (d, _) = run_at(
                &tracked,
                &unlisted,
                &statuses,
                &no_uv_change,
                BASE_MS + offset,
                &mut g_unlisted,
            );
            assert!(d.is_empty());
        }
        let (d3, dec3) = run_at(
            &tracked,
            &unlisted,
            &statuses,
            &no_uv_change,
            BASE_MS + 24 * HOUR_MS,
            &mut g_unlisted,
        );
        assert_eq!(d3, BTreeSet::from(["k".to_owned(), "r".to_owned()]));
        assert!(dec3.released_empty_folders.contains("Work"));

        // Case 4: UIDVALIDITY change in the window resets and never deletes.
        let mut g_uv = DeletionGuardState::for_account("maya@example.test");
        let (d1, _) = run_at(
            &tracked,
            &empty,
            &statuses,
            &no_uv_change,
            BASE_MS,
            &mut g_uv,
        );
        assert!(d1.is_empty());
        let (d2, _) = run_at(
            &tracked,
            &empty,
            &statuses,
            &no_uv_change,
            BASE_MS + 12 * HOUR_MS,
            &mut g_uv,
        );
        assert!(d2.is_empty());
        let changed_empty = [folder_uv("Work", 0, 8)];
        let changed_set = BTreeSet::from(["Work".to_owned()]);
        let (d3, _) = run_at(
            &tracked,
            &changed_empty,
            &statuses,
            &changed_set,
            BASE_MS + 25 * HOUR_MS,
            &mut g_uv,
        );
        assert!(d3.is_empty(), "UIDVALIDITY change must not delete: {d3:?}");
        assert!(!g_uv.vanished_folders.contains_key("Work"));
        assert!(g_uv.pending_deletions.is_empty());
        // Even later syncs with the changed UIDVALIDITY still do not match loc.uid_validity=7.
        let (d4, _) = run_at(
            &tracked,
            &changed_empty,
            &statuses,
            &no_uv_change,
            BASE_MS + 50 * HOUR_MS,
            &mut g_uv,
        );
        assert!(
            d4.is_empty(),
            "mismatched UIDVALIDITY must keep holding: {d4:?}"
        );
    }

    #[test]
    fn backward_clock_step_fails_closed_for_both_guards() {
        let mailboxes = [folder("INBOX", 3), folder("Sent", 3)];
        let tracked = [held("k", "Sent", 4), held("r", "Sent", 5)];
        let no_uv_change = BTreeSet::new();
        let mut guard = DeletionGuardState::for_account("maya@example.test");

        let (d1, _) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::Live),
                ("r", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS + 10 * HOUR_MS,
            &mut guard,
        );
        assert!(d1.is_empty());

        // Clock moves backward: resets anchor instead of confirming.
        let (d2, _) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::Live),
                ("r", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert!(d2.is_empty());
        assert_eq!(guard.pending_deletions.get("r"), Some(&BASE_MS));

        // One interval after the corrected clock confirms cleanly.
        let (d3, _) = run_at(
            &tracked,
            &mailboxes,
            &[
                ("k", RemoteMessageStatus::Live),
                ("r", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS + HOUR_MS,
            &mut guard,
        );
        assert_eq!(d3, BTreeSet::from(["r".to_owned()]));

        // Backward clock step also resets a vanished-folder hold fail-closed.
        let empty = [folder_uv("Sent", 0, 7)];
        let tracked_uv = [held_uv("k", "Sent", 7, 4), held_uv("r", "Sent", 7, 5)];
        let all_missing = [
            ("k", RemoteMessageStatus::PermanentlyDeleted),
            ("r", RemoteMessageStatus::PermanentlyDeleted),
        ];
        let mut vguard = DeletionGuardState::for_account("maya@example.test");
        let (v1, _) = run_at(
            &tracked_uv,
            &empty,
            &all_missing,
            &no_uv_change,
            BASE_MS + 10 * HOUR_MS,
            &mut vguard,
        );
        assert!(v1.is_empty());
        assert!(vguard.pending_deletions.is_empty());
        let (v2, _) = run_at(
            &tracked_uv,
            &empty,
            &all_missing,
            &no_uv_change,
            BASE_MS + 22 * HOUR_MS,
            &mut vguard,
        );
        assert!(v2.is_empty());
        // Clock jumps backward to +12h (< last_seen +22h): restarts count at 1.
        let (v3, _) = run_at(
            &tracked_uv,
            &empty,
            &all_missing,
            &no_uv_change,
            BASE_MS + 12 * HOUR_MS,
            &mut vguard,
        );
        assert!(v3.is_empty());
        assert_eq!(vguard.vanished_folders["Sent"].sync_count, 1);
    }

    #[test]
    fn empty_folder_glitch_does_not_seed_per_message_pending_deletions() {
        let tracked = [
            held("a", "Sent", 1),
            held("b", "Sent", 2),
            held("c", "Sent", 3),
        ];
        let no_uv_change = BTreeSet::new();
        let mut guard = DeletionGuardState::for_account("maya@example.test");

        // Sync 1: folder glitches empty -> held by vanish guard, must NOT seed pending_deletions.
        let (d1, _) = run_at(
            &tracked,
            &[folder("Sent", 0)],
            &[
                ("a", RemoteMessageStatus::PermanentlyDeleted),
                ("b", RemoteMessageStatus::PermanentlyDeleted),
                ("c", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS,
            &mut guard,
        );
        assert!(d1.is_empty());
        assert!(guard.pending_deletions.is_empty());

        // Sync 2 (1h later): folder recovers, only c is missing -> must hold (1st clean sighting).
        let (d2, dec2) = run_at(
            &tracked,
            &[folder("Sent", 2)],
            &[
                ("a", RemoteMessageStatus::Live),
                ("b", RemoteMessageStatus::Live),
                ("c", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS + HOUR_MS,
            &mut guard,
        );
        assert!(d2.is_empty(), "glitch must not confirm on first clean sync");
        assert_eq!(dec2.held_pending_messages, 1);

        // Sync 3 (2h later): second clean sighting confirms c.
        let (d3, _) = run_at(
            &tracked,
            &[folder("Sent", 2)],
            &[
                ("a", RemoteMessageStatus::Live),
                ("b", RemoteMessageStatus::Live),
                ("c", RemoteMessageStatus::PermanentlyDeleted),
            ],
            &no_uv_change,
            BASE_MS + 2 * HOUR_MS,
            &mut guard,
        );
        assert_eq!(d3, BTreeSet::from(["c".to_owned()]));
    }
}
