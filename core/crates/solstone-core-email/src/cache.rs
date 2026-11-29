// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Regenerable SQLite header scan cache under `cache/email/headers.sqlite`.
//!
//! Deleting this file loses no owner choices, skip decisions, or landed
//! exchanges — the next scan rebuilds it cleanly from the mailbox.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::{EmailError, Result};
use crate::folders::FolderRole;
use crate::imap::{ImapSource, MailboxInfo};
use crate::model::{Header, Location};
use crate::select::Decision;

/// Persisted scan cursor for one IMAP mailbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanCursor {
    pub mailbox: String,
    pub uid_validity: u32,
    pub last_uid: u32,
    pub exists_count: u32,
    pub complete: bool,
}

pub struct HeaderCache {
    conn: Connection,
}

impl HeaderCache {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| EmailError::Storage(e.to_string()))?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             CREATE TABLE IF NOT EXISTS messages (
                 key TEXT PRIMARY KEY,
                 message_id TEXT,
                 uid INTEGER NOT NULL DEFAULT 0,
                 json TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS messages_by_id ON messages(message_id);
             CREATE TABLE IF NOT EXISTS scan_state (
                 mailbox TEXT PRIMARY KEY,
                 uid_validity INTEGER NOT NULL,
                 last_uid INTEGER NOT NULL,
                 exists_count INTEGER NOT NULL DEFAULT 0,
                 complete INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS folder_locations (
                 key TEXT NOT NULL,
                 mailbox TEXT NOT NULL,
                 uid_validity INTEGER NOT NULL,
                 uid INTEGER NOT NULL,
                 role TEXT NOT NULL DEFAULT 'other',
                 PRIMARY KEY (key, mailbox)
             );
             CREATE INDEX IF NOT EXISTS folder_locations_by_mailbox
                 ON folder_locations(mailbox);",
        )?;
        Ok(Self { conn })
    }

    pub fn cursor(&self, mailbox: &str) -> Result<Option<ScanCursor>> {
        let row = self
            .conn
            .query_row(
                "SELECT mailbox, uid_validity, last_uid, exists_count, complete FROM scan_state WHERE mailbox = ?1",
                params![mailbox],
                |r| {
                    Ok(ScanCursor {
                        mailbox: r.get(0)?,
                        uid_validity: r.get(1)?,
                        last_uid: r.get(2)?,
                        exists_count: r.get(3)?,
                        complete: r.get::<_, i64>(4)? != 0,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    /// Reset all cached rows and scan cursors (used when switching accounts).
    pub fn clear_all(&mut self) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM messages", [])?;
        tx.execute("DELETE FROM scan_state", [])?;
        tx.execute("DELETE FROM folder_locations", [])?;
        tx.commit()?;
        Ok(())
    }

    /// Reset only one mailbox's scan cursor and physical locations when its
    /// `UIDVALIDITY` changes, preserving cached messages that also live in
    /// other folders and keeping every other folder's scan progress intact.
    pub fn clear_mailbox(&mut self, mailbox: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        let affected_keys: Vec<String> = {
            let mut stmt =
                tx.prepare("SELECT DISTINCT key FROM folder_locations WHERE mailbox = ?1")?;
            let rows = stmt.query_map(params![mailbox], |r| r.get::<_, String>(0))?;
            let mut keys = Vec::new();
            for row in rows {
                keys.push(row?);
            }
            keys
        };
        tx.execute(
            "DELETE FROM folder_locations WHERE mailbox = ?1",
            params![mailbox],
        )?;
        tx.execute(
            "DELETE FROM scan_state WHERE mailbox = ?1",
            params![mailbox],
        )?;

        // Also handle legacy caches that predate `folder_locations` by scanning
        // `messages` if `affected_keys` was empty.
        let keys_to_check = if affected_keys.is_empty() {
            let mut stmt = tx.prepare("SELECT key, json FROM messages")?;
            let rows =
                stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            let mut legacy = Vec::new();
            for row in rows {
                let (k, raw) = row?;
                if let Ok(h) = serde_json::from_str::<Header>(&raw)
                    && h.location.mailbox == mailbox
                {
                    legacy.push(k);
                }
            }
            legacy
        } else {
            affected_keys
        };

        for key in keys_to_check {
            let remaining: Vec<(String, u32, u32, String)> = {
                let mut stmt = tx.prepare(
                    "SELECT mailbox, uid_validity, uid, role FROM folder_locations WHERE key = ?1",
                )?;
                let rows = stmt.query_map(params![key], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                })?;
                let mut locs = Vec::new();
                for row in rows {
                    locs.push(row?);
                }
                locs
            };
            if remaining.is_empty() {
                tx.execute("DELETE FROM messages WHERE key = ?1", params![key])?;
            } else if let Some(raw) = tx
                .query_row(
                    "SELECT json FROM messages WHERE key = ?1",
                    params![key],
                    |r| r.get::<_, String>(0),
                )
                .optional()?
            {
                let mut h: Header =
                    serde_json::from_str(&raw).map_err(|e| EmailError::Storage(e.to_string()))?;
                h.alternate_locations.retain(|l| l.mailbox != mailbox);
                if h.location.mailbox == mailbox {
                    let (new_mb, new_uv, new_uid, new_role) = &remaining[0];
                    h.location = Location {
                        mailbox: new_mb.clone(),
                        uid_validity: *new_uv,
                        uid: *new_uid,
                    };
                    h.mailbox_role = FolderRole::parse(new_role);
                    h.alternate_locations.retain(|l| l != &h.location);
                }
                let encoded =
                    serde_json::to_string(&h).map_err(|e| EmailError::Storage(e.to_string()))?;
                tx.execute(
                    "UPDATE messages SET uid = ?1, json = ?2 WHERE key = ?3",
                    params![h.location.uid, encoded, key],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Remove specific deleted message keys from both `messages` and `folder_locations`.
    pub fn delete_keys(&mut self, keys: &[String]) -> Result<()> {
        if keys.is_empty() {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        for key in keys {
            tx.execute("DELETE FROM folder_locations WHERE key = ?1", params![key])?;
            tx.execute("DELETE FROM messages WHERE key = ?1", params![key])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Store one scanned UID batch and advance the folder's scan cursor atomically.
    pub fn put_page(
        &mut self,
        mailbox: &str,
        uid_validity: u32,
        last_uid: u32,
        exists_count: u32,
        complete: bool,
        rows: &[Header],
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        for h in rows {
            let existing: Option<String> = tx
                .query_row(
                    "SELECT json FROM messages WHERE key = ?1",
                    params![h.key],
                    |r| r.get(0),
                )
                .optional()?;
            let merged = match existing {
                Some(raw) => {
                    let existing_hdr: Header = serde_json::from_str(&raw)
                        .map_err(|e| EmailError::Storage(e.to_string()))?;
                    merge_header_copies(existing_hdr, h)
                }
                None => h.clone(),
            };
            let encoded =
                serde_json::to_string(&merged).map_err(|e| EmailError::Storage(e.to_string()))?;
            tx.execute(
                "INSERT INTO messages(key, message_id, uid, json) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(key) DO UPDATE SET
                    message_id = excluded.message_id,
                    uid = excluded.uid,
                    json = excluded.json",
                params![merged.key, merged.message_id, merged.location.uid, encoded],
            )?;
            tx.execute(
                "INSERT INTO folder_locations(key, mailbox, uid_validity, uid, role)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(key, mailbox) DO UPDATE SET
                    uid_validity = excluded.uid_validity,
                    uid = excluded.uid,
                    role = excluded.role",
                params![
                    h.key,
                    mailbox,
                    uid_validity,
                    h.location.uid,
                    h.mailbox_role.as_str(),
                ],
            )?;
        }
        tx.execute(
            "INSERT INTO scan_state(mailbox, uid_validity, last_uid, exists_count, complete)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(mailbox) DO UPDATE SET
                uid_validity = excluded.uid_validity,
                last_uid = excluded.last_uid,
                exists_count = excluded.exists_count,
                complete = excluded.complete",
            params![
                mailbox,
                uid_validity,
                last_uid,
                exists_count,
                i64::from(complete),
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Upgrade projections that could have lost an extended filename.
    /// Works across both Gmail and multi-folder general IMAP mailboxes.
    pub(crate) fn refresh_attachment_names(
        &mut self,
        source: &mut dyn ImapSource,
        mailboxes: &[MailboxInfo],
        headers: &mut [Header],
        decisions: &[Decision],
        cancelled: impl Fn() -> bool,
    ) -> Result<()> {
        let mb_map: HashMap<(&str, u32), &MailboxInfo> = mailboxes
            .iter()
            .map(|m| ((m.name.as_str(), m.uid_validity), m))
            .collect();
        let selected: HashSet<&str> = decisions
            .iter()
            .filter(|d| d.outcome == "selected")
            .flat_map(|d| std::iter::once(d.key.as_str()).chain(d.parent.parent_key.as_deref()))
            .collect();

        let mut by_mailbox: BTreeMap<(String, u32), Vec<usize>> = BTreeMap::new();
        for (i, h) in headers.iter().enumerate() {
            if h.attachment_names_checked || !selected.contains(h.key.as_str()) {
                continue;
            }
            if !mb_map.contains_key(&(h.location.mailbox.as_str(), h.location.uid_validity)) {
                continue;
            }
            let mut parts = Vec::new();
            h.tree.walk(&mut parts);
            let needs_refresh = parts.iter().any(|p| {
                p.filename.is_none()
                    && !p.is_multipart()
                    && (p.is_attachment()
                        || !matches!(p.mime.as_str(), "text/html" | "text/plain")
                        || (p.path.len() > 1 && p.content_id.is_none() && p.disposition.is_some()))
            });
            if needs_refresh {
                by_mailbox
                    .entry((h.location.mailbox.clone(), h.location.uid_validity))
                    .or_default()
                    .push(i);
            }
        }

        for ((mb_name, uv), pending) in by_mailbox {
            let Some(&mailbox) = mb_map.get(&(mb_name.as_str(), uv)) else {
                continue;
            };
            for batch in pending.chunks(50) {
                if cancelled() {
                    return Err(EmailError::Cancelled);
                }
                let uids: Vec<_> = batch.iter().map(|i| headers[*i].location.uid).collect();
                let mut reads: HashMap<_, _> = source
                    .scan_uids(mailbox, &uids)?
                    .into_iter()
                    .map(|h| (h.location.uid, h))
                    .collect();
                let tx = self.conn.transaction()?;
                for &i in batch {
                    let h = &mut headers[i];
                    if let Some(row) = reads.remove(&h.location.uid) {
                        // An anomalous response can never overwrite a different logical message.
                        if row.key != h.key
                            || row.location != h.location
                            || !row.attachment_names_checked
                        {
                            continue;
                        }
                        h.tree = row.tree;
                    }
                    h.attachment_names_checked = true;
                    let json =
                        serde_json::to_string(h).map_err(|e| EmailError::Storage(e.to_string()))?;
                    tx.execute(
                        "UPDATE messages SET json=?1 WHERE key=?2",
                        params![json, h.key],
                    )?;
                }
                tx.commit()?;
            }
        }
        Ok(())
    }

    pub fn all(&self) -> Result<Vec<Header>> {
        let mut stmt = self
            .conn
            .prepare("SELECT json FROM messages ORDER BY uid ASC, key ASC")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            let raw = row?;
            let header: Header =
                serde_json::from_str(&raw).map_err(|e| EmailError::Storage(e.to_string()))?;
            out.push(header);
        }
        Ok(out)
    }

    pub fn get(&self, key: &str) -> Result<Option<Header>> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT json FROM messages WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        raw.map(|s| serde_json::from_str(&s).map_err(|e| EmailError::Storage(e.to_string())))
            .transpose()
    }

    pub fn count(&self) -> Result<u64> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM messages", [], |r| r.get(0))?;
        Ok(u64::try_from(n).unwrap_or(0))
    }
}

/// Merge two scanned observations of the same logical message across folders.
/// Prefers the `\Sent` copy as the primary header/location (preserving `Bcc:`
/// and authoritative Sent role) while keeping all alternate folder locations.
fn merge_header_copies(mut first: Header, incoming: &Header) -> Header {
    let promote_incoming =
        incoming.mailbox_role == FolderRole::Sent && first.mailbox_role != FolderRole::Sent;

    if promote_incoming {
        let prev_loc = first.location.clone();
        let mut merged = incoming.clone();
        for label in &first.labels {
            if !merged.labels.contains(label) {
                merged.labels.push(label.clone());
            }
        }
        for alt_id in &first.alternate_message_ids {
            if !merged.alternate_message_ids.contains(alt_id)
                && merged.message_id.as_deref() != Some(alt_id.as_str())
            {
                merged.alternate_message_ids.push(alt_id.clone());
            }
        }
        if !merged.attachment_names_checked && first.attachment_names_checked {
            merged.tree = first.tree;
            merged.attachment_names_checked = true;
        }
        for loc in std::iter::once(prev_loc).chain(first.alternate_locations) {
            if loc != merged.location && !merged.alternate_locations.contains(&loc) {
                merged.alternate_locations.push(loc);
            }
        }
        return merged;
    }

    for alt_id in &incoming.alternate_message_ids {
        if !first.alternate_message_ids.contains(alt_id)
            && first.message_id.as_deref() != Some(alt_id.as_str())
        {
            first.alternate_message_ids.push(alt_id.clone());
        }
    }
    if first.email_id.is_none() {
        first.email_id = incoming.email_id.clone();
    }
    if first.thread_id.is_none() {
        first.thread_id = incoming.thread_id.clone();
    }
    if incoming.attachment_names_checked && !first.attachment_names_checked {
        first.tree = incoming.tree.clone();
        first.attachment_names_checked = true;
    }
    if first.location.mailbox == incoming.location.mailbox {
        first.location = incoming.location.clone();
        // Refresh labels and flags with the fresh server view so removed labels
        // and newly added \Trash / \Deleted flags are never masked.
        first.labels = incoming.labels.clone();
        first.flags = incoming.flags.clone();
    } else if incoming.location != first.location {
        for label in &incoming.labels {
            if !first.labels.contains(label) {
                first.labels.push(label.clone());
            }
        }
        first
            .alternate_locations
            .retain(|l| l.mailbox != incoming.location.mailbox);
        first.alternate_locations.push(incoming.location.clone());
    }
    first
}
