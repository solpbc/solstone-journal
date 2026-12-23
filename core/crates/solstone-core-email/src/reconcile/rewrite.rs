// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A transcript and the import ledgers cannot be replaced in one rename.
//! Under the sync lock, keep proof of the intended postimage until the
//! ledger writes finish. A missing exchange alone proves nothing.
use super::{
    AccountIdentity, Decision, DeletionReconcileHook, HeaderCache, LandedRecord,
    MailboxDeletionPlan, ParentOutcome, ReconcileOutcome, attachment_sync,
    segment_belongs_to_account, store,
};
use crate::error::{EmailError, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Serialize, Deserialize)]
struct Rewrite {
    connection: String,
    digest: String,
    #[serde(default)]
    whole_items: Option<Vec<String>>,
    run: String,
    removed: Vec<String>,
    stripped: Vec<(String, String)>,
}
type Proofs = BTreeMap<String, Rewrite>;

use super::REWRITE_PATH;

fn connection(account: &store::AccountMeta) -> Result<String> {
    let bytes = serde_json::to_vec(&(
        &account.connected_at,
        &account.provider,
        &account.account,
        &account.account_subject,
        &account.host,
        account.port,
        &account.username,
        &account.tls_mode,
    ))
    .map_err(|e| EmailError::Storage(e.to_string()))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn transcript_run(bytes: &[u8]) -> Option<String> {
    let header: serde_json::Value =
        serde_json::from_slice(bytes.split(|b| *b == b'\n').next()?).ok()?;
    Some(header["run_id"].as_str()?.to_owned())
}

fn matches_run(
    rows: &[LandedRecord],
    rel: &str,
    run: &str,
    removed: &[String],
    stripped: &[(String, String)],
) -> bool {
    !run.is_empty()
        && removed
            .iter()
            .chain(stripped.iter().map(|(_, sent)| sent))
            .all(|key| {
                let mut found = rows
                    .iter()
                    .filter(|r| r.segment_rel == rel && r.key == *key);
                found.next().is_some_and(|r| r.run_id == run) && found.next().is_none()
            })
}

pub fn prepare_rewrite(
    root: &Path,
    rel: &str,
    removed: &[String],
    stripped: &[(String, String)],
    bytes: &[u8],
) -> std::result::Result<(), String> {
    let account = store::read_account(root)
        .map_err(|e| e.to_string())?
        .ok_or("missing email account")?;
    let identity = AccountIdentity::from_meta(&account);
    let connection = connection(&account).map_err(|e| e.to_string())?;
    let mut proofs: Proofs = store::read_json_optional(root, REWRITE_PATH)
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let run = transcript_run(bytes).ok_or("missing email run")?;
    let rows = store::read_landed(root).map_err(|e| e.to_string())?;
    if !matches_run(&rows, rel, &run, removed, stripped)
        || !segment_belongs_to_account(root, rel, &identity)
    {
        return Err("email exchange changed before rewrite".into());
    }
    proofs.insert(
        rel.into(),
        Rewrite {
            connection,
            whole_items: None,
            digest: format!("{:x}", Sha256::digest(bytes)),
            run,
            removed: removed.to_vec(),
            stripped: stripped.to_vec(),
        },
    );
    store::write_private_json(root, REWRITE_PATH, &proofs).map_err(|e| e.to_string())
}

/// Called under the segment hold only after the local removal commits.
/// Absence by itself (for example owner Trash) never supplies this proof.
pub fn confirm_whole(
    root: &Path,
    rel: &str,
    removed: &[String],
    items: &[String],
) -> std::result::Result<(), String> {
    let account = store::read_account(root)
        .map_err(|e| e.to_string())?
        .ok_or("missing email account")?;
    let rows = store::read_landed(root).map_err(|e| e.to_string())?;
    let run = rows
        .iter()
        .find(|r| r.segment_rel == rel)
        .ok_or("missing email segment")?
        .run_id
        .clone();
    if removed.is_empty() || !matches_run(&rows, rel, &run, removed, &[]) {
        return Err("email segment changed during removal".into());
    }
    let mut proofs: Proofs = store::read_json_optional(root, REWRITE_PATH)
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    proofs.insert(
        rel.into(),
        Rewrite {
            connection: connection(&account).map_err(|e| e.to_string())?,
            digest: String::new(),
            whole_items: Some(items.to_vec()),
            run,
            removed: removed.to_vec(),
            stripped: Vec::new(),
        },
    );
    store::write_private_json(root, REWRITE_PATH, &proofs).map_err(|e| e.to_string())
}

pub(super) fn clear(root: &Path) -> Result<()> {
    if root
        .join(REWRITE_PATH)
        .try_exists()
        .map_err(|e| EmailError::Storage(e.to_string()))?
    {
        store::write_private_json(root, REWRITE_PATH, &Proofs::new())?;
    }
    Ok(())
}

pub(super) fn resume(
    root: &Path,
    identity: &AccountIdentity,
    landed: &mut Vec<LandedRecord>,
    decisions: &mut Vec<Decision>,
    on_delete: DeletionReconcileHook<'_>,
) -> Result<Option<ReconcileOutcome>> {
    let mut proofs: Proofs = store::read_json_optional(root, REWRITE_PATH)?.unwrap_or_default();
    if proofs.is_empty() {
        return Ok(None);
    }
    let account = store::read_account(root)?.ok_or(EmailError::NotConnected)?;
    let current = connection(&account)?;
    proofs.retain(|_, p| p.connection == current);
    let mut refresh = MailboxDeletionPlan::default();
    let mut whole = std::collections::BTreeSet::new();
    let id = identity.storage_key();
    let in_mailbox = |r: &&LandedRecord| match &r.mailbox_id {
        Some(owner) => owner == &id,
        None => identity.imap_id.is_none(),
    };
    for (rel, proof) in &proofs {
        if landed
            .iter()
            .filter(|r| r.segment_rel == *rel)
            .any(|r| !in_mailbox(&r))
        {
            continue;
        }
        let Some(anchor) = landed.iter().find(|r| &r.segment_rel == rel) else {
            continue;
        };
        if !solstone_core_format::segment::is_date_key(&anchor.day)
            || solstone_core_format::segment::segment_key(&anchor.segment).as_deref()
                != Some(&anchor.segment)
            || *rel != format!("{}/{}/{}", anchor.day, store::EMAIL_STREAM, anchor.segment)
        {
            continue;
        }
        let dir = root.join("chronicle").join(rel);
        if proof.whole_items.is_some() {
            if !dir
                .try_exists()
                .map_err(|e| EmailError::Storage(e.to_string()))?
                && matches_run(landed, rel, &proof.run, &proof.removed, &[])
            {
                whole.insert(rel.clone());
                refresh
                    .removed_before_restart
                    .push((anchor.day.clone(), anchor.segment.clone()));
            }
            continue;
        }
        let transcript = dir.join("conversation_transcript.jsonl");
        if dir
            .join("tombstone.json")
            .try_exists()
            .map_err(|e| EmailError::Storage(e.to_string()))?
            || !transcript
                .try_exists()
                .map_err(|e| EmailError::Storage(e.to_string()))?
        {
            continue;
        }
        let bytes = fs::read(&transcript).map_err(|e| EmailError::Storage(e.to_string()))?;
        if proof.digest != format!("{:x}", Sha256::digest(&bytes))
            || !segment_belongs_to_account(root, rel, identity)
        {
            continue;
        }
        if transcript_run(&bytes).as_ref() != Some(&proof.run)
            || !matches_run(landed, rel, &proof.run, &proof.removed, &proof.stripped)
        {
            continue;
        }
        refresh.edited_segments.push(super::SharedSegmentEdit {
            day: anchor.day.clone(),
            segment: anchor.segment.clone(),
            segment_rel: rel.clone(),
            refresh_digest: Some(proof.digest.clone()),
            ..Default::default()
        });
        refresh.reindex_paths.push(transcript);
    }
    proofs.retain(|rel, _| {
        whole.contains(rel)
            || refresh
                .edited_segments
                .iter()
                .any(|e| e.segment_rel == *rel)
    });
    if proofs.is_empty() {
        clear(root)?;
        return Ok(None);
    }
    on_delete(root, &refresh)?;
    let removed = |rel: &str, key: &str| {
        proofs
            .get(rel)
            .is_some_and(|p| p.removed.iter().any(|k| k == key))
    };
    let stripped = |rel: &str, parent: &str, key: &str| {
        proofs
            .get(rel)
            .is_some_and(|p| p.stripped.iter().any(|(a, b)| a == parent && b == key))
    };
    let mut links = store::read_parent_links(root)?;
    let mut parents: Vec<_> = proofs
        .values()
        .flat_map(|p| p.stripped.iter().map(|(key, _)| key.clone()))
        .collect();
    links.retain(|l| {
        if stripped(&l.segment_rel, &l.parent_key, &l.sent_key) {
            return false;
        }
        !removed(&l.segment_rel, &l.sent_key)
    });
    let mut keys = Vec::new();
    landed.retain(|r| {
        if removed(&r.segment_rel, &r.key) && proofs[&r.segment_rel].run == r.run_id {
            keys.push(r.key.clone());
            false
        } else {
            true
        }
    });
    let deleted_sent_messages = keys.len();
    keys.retain(|key| !landed.iter().filter(in_mailbox).any(|r| r.key == *key));
    parents.retain(|key| {
        !links.iter().any(|l| {
            l.parent_key == *key
                && landed
                    .iter()
                    .filter(in_mailbox)
                    .any(|r| r.key == l.sent_key && r.segment_rel == l.segment_rel)
        })
    });
    decisions.retain(|d| !keys.contains(&d.key));
    for d in decisions.iter_mut() {
        if d.parent.parent_key.as_ref().is_some_and(|p| {
            landed
                .iter()
                .any(|r| r.key == d.key && stripped(&r.segment_rel, p, &d.key))
        }) {
            d.parent = ParentOutcome::default();
        }
    }
    let mut runs = store::read_runs(root)?;
    for run in &mut runs {
        if proofs
            .values()
            .any(|p| !p.removed.is_empty() && p.run == run.id)
        {
            run.messages = landed.iter().filter(|r| r.run_id == run.id).count();
            run.segments.retain(|s| !whole.contains(s));
        }
    }
    runs.retain(|r| {
        !proofs.values().any(|p| p.run == r.id) || (r.messages > 0 && !r.segments.is_empty())
    });
    let items: Vec<_> = proofs
        .values()
        .filter_map(|p| p.whole_items.as_ref())
        .flatten()
        .cloned()
        .collect();
    attachment_sync::forget_deleted_state(root, &identity.storage_key(), &keys, &parents, &items)?;
    keys.extend(parents);
    HeaderCache::open(&store::header_cache_path(root))?.delete_keys(&keys)?;
    let mut guard = store::read_deletion_guard(root)?;
    let before = guard.pending_deletions.len();
    for key in &keys {
        guard.pending_deletions.remove(key);
    }
    if before != guard.pending_deletions.len() {
        store::write_deletion_guard(root, &guard)?;
    }
    store::write_runs(root, &runs)?;
    store::write_decisions(root, decisions)?;
    store::write_parent_links(root, &links)?;
    store::write_landed(root, landed)?;
    clear(root)?;
    Ok(Some(ReconcileOutcome {
        deleted_sent_messages,
        stripped_parents: proofs.values().map(|p| p.stripped.len()).sum(),
    }))
}
