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

use serde_json::Value;

use crate::attachment_sync;
use crate::cache::HeaderCache;
use crate::error::Result;
use crate::imap::{ImapSource, MailboxInfo, TrackedMessage};
use crate::model::Location;
use crate::select::{Decision, ParentOutcome};
use crate::store::{self, LandedRecord, ParentLinkRecord};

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
}

/// Deterministic local mutations computed from authoritative remote deletions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MailboxDeletionPlan {
    pub whole_segments: Vec<WholeSegmentDeletion>,
    pub edited_segments: Vec<SharedSegmentEdit>,
    /// Relocated shared attachment files & updated surviving transcripts that
    /// must be indexed so surviving replies keep working seamlessly.
    pub reindex_paths: Vec<PathBuf>,
}

impl MailboxDeletionPlan {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.whole_segments.is_empty()
            && self.edited_segments.is_empty()
            && self.reindex_paths.is_empty()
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
    landed: &[LandedRecord],
    cache: &HeaderCache,
) -> Result<Vec<ParentLinkRecord>> {
    let mut links = store::read_parent_links(root)?;
    let existing_sent: HashSet<String> = links.iter().map(|l| l.sent_key.clone()).collect();
    let landed_by_key: HashMap<&str, &LandedRecord> =
        landed.iter().map(|r| (r.key.as_str(), r)).collect();
    let mut added = false;

    for d in decisions {
        let Some(parent_key) = d.parent.parent_key.as_deref() else {
            continue;
        };
        if existing_sent.contains(&d.key) {
            continue;
        }
        let Some(rec) = landed_by_key.get(d.key.as_str()) else {
            continue;
        };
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
    account: &str,
    folder_cap_active: bool,
    decisions: &mut Vec<Decision>,
    landed: &mut Vec<LandedRecord>,
    on_delete: DeletionReconcileHook<'_>,
) -> Result<ReconcileOutcome> {
    if folder_cap_active || landed.is_empty() || mailboxes.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    let live_map = store::live_landed_map(root, landed);
    // Restrict deletion reconciliation strictly to segments landed from the
    // currently connected email account: switching accounts keeps earlier
    // accounts' landed history in the journal, and another mailbox must never
    // be treated as authoritative over a different account's messages.
    let mut seg_owner_match: HashMap<&str, bool> = HashMap::new();
    let live_landed: Vec<&LandedRecord> = landed
        .iter()
        .filter(|r| {
            if !live_map.get(&r.key).copied().unwrap_or(false) {
                return false;
            }
            *seg_owner_match
                .entry(r.segment_rel.as_str())
                .or_insert_with(|| segment_belongs_to_account(root, &r.segment_rel, account))
        })
        .collect();
    if live_landed.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    let mut cache = HeaderCache::open(&store::header_cache_path(root))?;
    let mut parent_links = ensure_parent_links_backfilled(root, decisions, landed, &cache)?;
    let decision_by_key: HashMap<&str, &Decision> =
        decisions.iter().map(|d| (d.key.as_str(), d)).collect();
    let fallback_mailbox = mailboxes
        .first()
        .map(|m| m.name.clone())
        .unwrap_or_default();

    // Collect tracked messages for all live sent exchanges AND all live answered parents.
    let mut tracked_by_key: BTreeMap<String, TrackedMessage> = BTreeMap::new();
    let live_sent_set: HashSet<&str> = live_landed.iter().map(|r| r.key.as_str()).collect();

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
            None => vec![Location {
                mailbox: fallback_mailbox.clone(),
                uid_validity: 0,
                uid: 0,
            }],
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
        if !live_sent_set.contains(link.sent_key.as_str()) {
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

    let tracked: Vec<TrackedMessage> = tracked_by_key.into_values().collect();
    if tracked.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    let statuses = source.verify_live_messages(mailboxes, &tracked, folder_cap_active)?;
    let deleted_keys: HashSet<String> = statuses
        .into_iter()
        .filter(|(_, status)| status.is_deleted())
        .map(|(k, _)| k)
        .collect();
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
            live_sent_set.contains(l.sent_key.as_str())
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
    let relocation = attachment_sync::relocate_shared_items_before_removal(
        root,
        &losing_coords,
        &deleting_sent_keys,
        &deleting_parent_keys,
    )?;
    let reindex_paths = relocation.reindex_paths;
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
                if link.sent_key == rec.key && deleting_parent_keys.contains(&link.parent_key) {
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
        edited_segments: edits_by_seg.into_values().collect(),
        reindex_paths,
    };
    if plan.is_empty() {
        return Ok(ReconcileOutcome::default());
    }

    // Step 2: Execute immediate local deletion via caller hook.
    let applied = on_delete(root, &plan)?;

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
        landed.retain(|r| !applied_sent.contains(r.key.as_str()));
        store::write_landed(root, landed)?;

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
            !applied_sent.contains(l.sent_key.as_str())
                && !applied_parent_pairs.contains(&(l.parent_key.as_str(), l.sent_key.as_str()))
        });
        store::write_parent_links(root, &parent_links)?;

        let mut cache_delete: Vec<String> = applied.deleted_sent_keys.clone();
        // Drop a deleted parent from headers.sqlite only when no live reply still links to it.
        let still_linked_parents: HashSet<&str> =
            parent_links.iter().map(|l| l.parent_key.as_str()).collect();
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
        attachment_sync::forget_deleted_state(
            root,
            account,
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
    }

    Ok(ReconcileOutcome {
        deleted_sent_messages: applied.deleted_sent_keys.len(),
        stripped_parents: applied.stripped_parent_links.len(),
    })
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
    let Ok(raw) = fs::read_to_string(&transcript) else {
        return Ok((Vec::new(), Vec::new()));
    };
    let remove_set: HashSet<&str> = remove_sent.iter().map(String::as_str).collect();
    let strip_set: HashSet<&str> = strip_sent.iter().map(String::as_str).collect();

    let mut surviving_local_refs: HashSet<String> = HashSet::new();
    let mut candidate_local_refs: BTreeSet<String> = BTreeSet::new();
    let mut stripped_parent_refs: BTreeSet<String> = BTreeSet::new();

    for line in raw.lines().skip(1) {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(sent_key) = row.pointer("/email/key").and_then(Value::as_str) else {
            continue;
        };
        let own_atts = row
            .get("attachments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        let reply_atts = row
            .pointer("/reply_to/attachments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();

        if remove_set.contains(sent_key) {
            for att in own_atts.chain(reply_atts) {
                if let Some(id) = att.get("item_ref").and_then(Value::as_str) {
                    candidate_local_refs.insert(id.to_owned());
                }
            }
        } else if strip_set.contains(sent_key) {
            for att in own_atts {
                if let Some(id) = att.get("item_ref").and_then(Value::as_str) {
                    surviving_local_refs.insert(id.to_owned());
                }
            }
            for att in reply_atts {
                if let Some(id) = att.get("item_ref").and_then(Value::as_str) {
                    stripped_parent_refs.insert(id.to_owned());
                }
            }
        } else {
            for att in own_atts.chain(reply_atts) {
                if let Some(id) = att.get("item_ref").and_then(Value::as_str) {
                    surviving_local_refs.insert(id.to_owned());
                }
            }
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
/// line 0 names `account` at `/email/account` (case-insensitive). Missing or
/// unreadable headers fail closed (return false) so unknown provenance is
/// never deleted.
fn segment_belongs_to_account(root: &Path, seg_rel: &str, account: &str) -> bool {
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
    header
        .pointer("/email/account")
        .and_then(Value::as_str)
        .is_some_and(|seg_acct| seg_acct.eq_ignore_ascii_case(account))
}
