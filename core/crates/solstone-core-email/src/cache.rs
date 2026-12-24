// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Regenerable SQLite header scan cache under `cache/email/headers.sqlite`.
//!
//! Deleting this file loses no owner choices, skip decisions, or landed
//! exchanges — the next scan rebuilds it cleanly from the mailbox.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::attachment_sync::SQLITE_BUSY_TIMEOUT;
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

fn is_sqlite_busy(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(inner, _)
            if matches!(
                inner.code,
                rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
            )
    )
}

fn ensure_wal_mode(conn: &Connection) -> Result<()> {
    let deadline = Instant::now() + SQLITE_BUSY_TIMEOUT;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        conn.busy_timeout(remaining)?;
        let mode: String = match conn.query_row("PRAGMA journal_mode", [], |r| r.get(0)) {
            Ok(mode) => mode,
            Err(err) if is_sqlite_busy(&err) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(err.into());
                }
                std::thread::sleep(remaining.min(Duration::from_millis(10)));
                continue;
            }
            Err(err) => return Err(err.into()),
        };
        if mode.eq_ignore_ascii_case("wal") {
            return Ok(());
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        conn.busy_timeout(remaining)?;
        match conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get::<_, String>(0)) {
            Ok(_) => return Ok(()),
            Err(err) if is_sqlite_busy(&err) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(err.into());
                }
                std::thread::sleep(remaining.min(Duration::from_millis(10)));
            }
            Err(err) => return Err(err.into()),
        }
    }
}

impl HeaderCache {
    pub(crate) fn open_for_preview(path: &Path) -> Result<Option<Self>> {
        if !path
            .try_exists()
            .map_err(|e| EmailError::Storage(e.to_string()))?
        {
            return Ok(None);
        }
        let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conn.busy_timeout(SQLITE_BUSY_TIMEOUT)?;
        Ok(Some(Self { conn }))
    }

    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| EmailError::Storage(e.to_string()))?;
        }
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(SQLITE_BUSY_TIMEOUT)?;
        ensure_wal_mode(&conn)?;
        conn.busy_timeout(SQLITE_BUSY_TIMEOUT)?;
        conn.execute_batch("PRAGMA synchronous=NORMAL;")?;
        let ready: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE (type='table' AND name IN ('messages','scan_state','folder_locations','folder_missing_listings','pending_decisions','header_retries'))
                OR (type='index' AND name IN ('messages_by_id','folder_locations_by_mailbox'))",
            [],
            |r| r.get(0),
        )?;
        if ready < 8 {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS pending_decisions (id INTEGER PRIMARY KEY);
                 INSERT OR IGNORE INTO pending_decisions VALUES (1);
                 CREATE TABLE IF NOT EXISTS header_retries (
                     mailbox TEXT NOT NULL,
                     uid_validity INTEGER NOT NULL,
                     uid INTEGER NOT NULL,
                     failures INTEGER NOT NULL,
                     last_control INTEGER,
                     PRIMARY KEY(mailbox, uid_validity, uid)
                 );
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
                     ON folder_locations(mailbox);
                 CREATE TABLE IF NOT EXISTS folder_missing_listings (
                     mailbox TEXT PRIMARY KEY,
                     missing_count INTEGER NOT NULL DEFAULT 0
                 );",
            )?;
            tx.commit()?;
        }
        Ok(Self { conn })
    }

    pub(crate) fn header_retries(&self) -> Result<BTreeSet<(String, u32, u32)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT mailbox,uid_validity,uid FROM header_retries")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// A page can end immediately before a refused UID. Pick one earlier
    /// header from this folder and validity to distinguish a wider outage.
    /// Rotate through cached neighbors. A moved or expunged control must
    /// not keep the scanner waiting on the same missing row forever.
    pub(crate) fn earlier_header(
        &self,
        mb: &MailboxInfo,
        before: u32,
        gap: u32,
    ) -> Result<Option<u32>> {
        Ok(self.conn.query_row(
            "SELECT coalesce(max(l.uid) FILTER (WHERE l.uid < (
                SELECT last_control FROM header_retries
                WHERE mailbox=?1 AND uid_validity=?2 AND uid=?4)), max(l.uid))
             FROM folder_locations AS l
             WHERE l.mailbox=?1 AND l.uid_validity=?2 AND l.uid < ?3
             AND NOT EXISTS (SELECT 1 FROM header_retries AS r
                WHERE r.mailbox=l.mailbox AND r.uid_validity=l.uid_validity AND r.uid=l.uid)",
            params![mb.name, mb.uid_validity, before, gap],
            |row| row.get(0),
        )?)
    }

    /// Store the exception before the cursor can cross it. Only count a
    /// refusal when a neighbor was readable during the same scan.
    pub(crate) fn remember_unavailable(
        &mut self,
        mb: &MailboxInfo,
        gaps: &[u32],
        neighbors: bool,
        control: Option<u32>,
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        let mut blocked = false;
        for &uid in gaps {
            let tries: u32 = tx.query_row(
                "INSERT INTO header_retries (mailbox,uid_validity,uid,failures,last_control) VALUES (?1,?2,?3,?4,?5)
                 ON CONFLICT(mailbox,uid_validity,uid) DO UPDATE SET failures=min(3,failures+excluded.failures), last_control=excluded.last_control
                 RETURNING failures",
                params![mb.name, mb.uid_validity, uid, u32::from(neighbors), control],
                |r| r.get(0),
            )?;
            blocked |= tries < 3;
        }
        tx.commit()?;
        if blocked {
            return Err(EmailError::Unreachable(
                "message temporarily unavailable".into(),
            ));
        }
        Ok(())
    }

    /// Called only after the successful header page is durable. Re-fetching
    /// a committed page on interruption is safe, losing a retry is not.
    pub(crate) fn finish_header_retries(
        &mut self,
        mb: &MailboxInfo,
        resolved: &[u32],
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        for &uid in resolved {
            tx.execute(
                "DELETE FROM header_retries WHERE mailbox=?1 AND uid_validity=?2 AND uid=?3",
                params![mb.name, mb.uid_validity, uid],
            )?;
        }
        tx.commit()?;
        Ok(())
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

    // Publish the invalidation with the changed rows and cursor. A later
    // folder failure or restart cannot turn the next scan into a quiet tick.
    fn invalidate_decisions(tx: &rusqlite::Transaction<'_>) -> Result<()> {
        tx.execute("INSERT OR IGNORE INTO pending_decisions VALUES (1)", [])?;
        Ok(())
    }

    pub(crate) fn decisions_pending(&self) -> Result<bool> {
        Ok(self
            .conn
            .query_row("SELECT EXISTS(SELECT 1 FROM pending_decisions)", [], |r| {
                r.get(0)
            })?)
    }

    pub(crate) fn decisions_published(&self) -> Result<()> {
        self.conn.execute("DELETE FROM pending_decisions", [])?;
        Ok(())
    }

    /// Reset all cached rows and scan cursors (used when switching accounts).
    pub fn clear_all(&mut self) -> Result<()> {
        let tx = self.conn.transaction()?;
        Self::invalidate_decisions(&tx)?;
        tx.execute("DELETE FROM header_retries", [])?;
        tx.execute("DELETE FROM messages", [])?;
        tx.execute("DELETE FROM scan_state", [])?;
        tx.execute("DELETE FROM folder_locations", [])?;
        tx.execute("DELETE FROM folder_missing_listings", [])?;
        tx.commit()?;
        Ok(())
    }

    /// Reset only one mailbox's scan cursor and physical locations when its
    /// `UIDVALIDITY` changes or it is forgotten after consecutive missing
    /// listings, preserving cached messages that also live in other folders
    /// and keeping every other folder's scan progress intact.
    pub fn clear_mailbox(&mut self, mailbox: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        Self::invalidate_decisions(&tx)?;
        clear_mailbox_in_tx(&tx, mailbox)?;
        tx.execute(
            "DELETE FROM folder_missing_listings WHERE mailbox = ?1",
            params![mailbox],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Drop only one mailbox's scan cursor (`scan_state`) without touching
    /// cached headers or locations, so mail that reappears in a previously
    /// empty or unlisted folder is rediscovered from UID 1.
    pub fn reset_scan_cursor(&mut self, mailbox: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM scan_state WHERE mailbox = ?1",
            params![mailbox],
        )?;
        Ok(())
    }

    /// Update consecutive missing-listing counts for every cached folder and
    /// forget any folder absent from `threshold` consecutive complete listings.
    ///
    /// Messages that still have another location in a listed folder keep that
    /// location in `messages` and `folder_locations`, so a renamed folder's
    /// messages are judged where they now live instead of remaining attributed
    /// to the old folder name.
    pub fn record_listed_mailboxes(
        &mut self,
        listed: &HashSet<&str>,
        threshold: u32,
    ) -> Result<Vec<String>> {
        if listed.is_empty() || threshold == 0 {
            return Ok(Vec::new());
        }
        let tx = self.conn.transaction()?;

        let mut cached_folders: BTreeSet<String> = BTreeSet::new();
        {
            let mut stmt = tx.prepare(
                "SELECT mailbox FROM scan_state
                 UNION
                 SELECT DISTINCT mailbox FROM folder_locations",
            )?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for row in rows {
                cached_folders.insert(row?);
            }
        }

        let mut stale_or_listed: Vec<String> = Vec::new();
        let mut existing_counts: HashMap<String, u32> = HashMap::new();
        {
            let mut stmt =
                tx.prepare("SELECT mailbox, missing_count FROM folder_missing_listings")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?)))?;
            for row in rows {
                let (mb, count) = row?;
                if listed.contains(mb.as_str()) || !cached_folders.contains(&mb) {
                    stale_or_listed.push(mb);
                } else {
                    existing_counts.insert(mb, count);
                }
            }
        }
        for mb in stale_or_listed {
            tx.execute(
                "DELETE FROM folder_missing_listings WHERE mailbox = ?1",
                params![mb],
            )?;
        }

        let mut forgotten = Vec::new();
        for mb in cached_folders {
            if listed.contains(mb.as_str()) {
                continue;
            }
            let next_count = existing_counts
                .get(&mb)
                .copied()
                .unwrap_or(0)
                .saturating_add(1);
            if next_count >= threshold {
                Self::invalidate_decisions(&tx)?;
                clear_mailbox_in_tx(&tx, &mb)?;
                tx.execute(
                    "DELETE FROM folder_missing_listings WHERE mailbox = ?1",
                    params![mb],
                )?;
                forgotten.push(mb);
            } else {
                tx.execute(
                    "INSERT INTO folder_missing_listings(mailbox, missing_count)
                     VALUES (?1, ?2)
                     ON CONFLICT(mailbox) DO UPDATE SET missing_count = excluded.missing_count",
                    params![mb, next_count],
                )?;
            }
        }

        tx.commit()?;
        Ok(forgotten)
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

    /// Update the serialized JSON of a single cached message in place (used after
    /// lazily discovering inline attachment parts on a chosen message).
    pub fn update_header(&mut self, header: &Header) -> Result<()> {
        let encoded =
            serde_json::to_string(header).map_err(|e| EmailError::Storage(e.to_string()))?;
        self.conn.execute(
            "UPDATE messages SET json = ?1 WHERE key = ?2",
            params![encoded, header.key],
        )?;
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
        if !rows.is_empty() {
            Self::invalidate_decisions(&tx)?;
        }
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

fn clear_mailbox_in_tx(tx: &Transaction<'_>, mailbox: &str) -> Result<()> {
    tx.execute("DELETE FROM header_retries WHERE mailbox=?1", [mailbox])?;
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
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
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
                "SELECT mailbox, uid_validity, uid, role FROM folder_locations
                 WHERE key = ?1
                 ORDER BY CASE role WHEN 'sent' THEN 0 ELSE 1 END, mailbox ASC",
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
    Ok(())
}

#[cfg(test)]
mod missing_folder_tests {
    use tempfile::TempDir;

    use super::*;

    fn sample_header(key: &str, mailbox: &str, uid_validity: u32, uid: u32) -> Header {
        Header {
            key: key.to_owned(),
            location: Location {
                mailbox: mailbox.to_owned(),
                uid_validity,
                uid,
            },
            message_id: Some(format!("<{key}@example.test>")),
            ..Header::default()
        }
    }

    #[test]
    fn cached_folder_missing_three_consecutive_listings_is_forgotten_and_preserves_renamed_locations()
     {
        let dir = TempDir::new().unwrap();
        let mut cache = HeaderCache::open(&dir.path().join("headers.sqlite")).unwrap();

        let x_old = sample_header("x", "Clients", 7, 1);
        let y_old = sample_header("y", "Clients", 7, 2);
        let z_only_old = sample_header("z", "Clients", 7, 3);
        let keep_inbox = sample_header("p", "INBOX", 5, 1);
        cache
            .put_page("Clients", 7, 3, 3, true, &[x_old, y_old, z_only_old])
            .unwrap();
        cache
            .put_page("INBOX", 5, 1, 1, true, &[keep_inbox])
            .unwrap();

        // Clients is renamed to Customers; x and y are scanned there while z is absent.
        let x_new = sample_header("x", "Customers", 9, 10);
        let y_new = sample_header("y", "Customers", 9, 11);
        cache
            .put_page("Customers", 9, 11, 2, true, &[x_new, y_new])
            .unwrap();

        let listed_without_clients = HashSet::from(["INBOX", "Customers"]);
        assert!(
            cache
                .record_listed_mailboxes(&listed_without_clients, 3)
                .unwrap()
                .is_empty()
        );
        assert!(
            cache
                .record_listed_mailboxes(&listed_without_clients, 3)
                .unwrap()
                .is_empty()
        );
        // Transient reappearance resets the consecutive counter.
        let listed_with_clients = HashSet::from(["INBOX", "Clients", "Customers"]);
        assert!(
            cache
                .record_listed_mailboxes(&listed_with_clients, 3)
                .unwrap()
                .is_empty()
        );

        // Now absent from 3 consecutive listings: forgotten on the 3rd.
        assert!(
            cache
                .record_listed_mailboxes(&listed_without_clients, 3)
                .unwrap()
                .is_empty()
        );
        assert!(
            cache
                .record_listed_mailboxes(&listed_without_clients, 3)
                .unwrap()
                .is_empty()
        );
        let forgotten = cache
            .record_listed_mailboxes(&listed_without_clients, 3)
            .unwrap();
        assert_eq!(forgotten, vec!["Clients".to_owned()]);

        assert!(cache.cursor("Clients").unwrap().is_none());
        assert!(cache.cursor("Customers").unwrap().is_some());
        assert!(cache.cursor("INBOX").unwrap().is_some());

        // x and y are now attributed solely to Customers; z (only in Clients) was dropped from cache.
        let x = cache.get("x").unwrap().unwrap();
        assert_eq!(x.location.mailbox, "Customers");
        assert!(x.alternate_locations.is_empty());
        let y = cache.get("y").unwrap().unwrap();
        assert_eq!(y.location.mailbox, "Customers");
        assert!(y.alternate_locations.is_empty());
        assert!(cache.get("z").unwrap().is_none());
    }

    #[test]
    fn reset_scan_cursor_drops_only_scan_state() {
        let dir = TempDir::new().unwrap();
        let mut cache = HeaderCache::open(&dir.path().join("headers.sqlite")).unwrap();
        let h = sample_header("k", "Sent", 7, 4);
        cache.put_page("Sent", 7, 4, 1, true, &[h]).unwrap();
        assert!(cache.cursor("Sent").unwrap().is_some());

        cache.reset_scan_cursor("Sent").unwrap();
        assert!(cache.cursor("Sent").unwrap().is_none());
        assert!(cache.get("k").unwrap().is_some());
    }

    #[test]
    fn header_cache_open_sets_busy_timeout_wal_atomic_init_steady_state_and_corrupt_fail_closed() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("headers.sqlite");
        let cache = HeaderCache::open(&path).unwrap();
        let timeout: i64 = cache
            .conn
            .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
            .unwrap();
        assert!(timeout > 0, "expected non-zero busy_timeout, got {timeout}");
        let mode: String = cache
            .conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert!(mode.eq_ignore_ascii_case("wal"), "got journal_mode={mode}");
        let objects: i64 = cache
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master
                 WHERE (type='table' AND name IN ('messages','scan_state','folder_locations','folder_missing_listings'))
                    OR (type='index' AND name IN ('messages_by_id','folder_locations_by_mailbox'))",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(objects, 6);
        drop(cache);

        // Steady-state no-write-lock: opening while another connection holds BEGIN IMMEDIATE succeeds.
        let mut holder = Connection::open(&path).unwrap();
        let tx = holder
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        let _reopened = HeaderCache::open(&path).unwrap();
        drop(tx);
        drop(holder);

        // Rollback witness: conflicting index on final table leaves `messages` uncommitted.
        let conflict_path = dir.path().join("conflict.sqlite");
        {
            let db = Connection::open(&conflict_path).unwrap();
            db.execute_batch(
                "CREATE TABLE dummy(x INT); CREATE INDEX folder_missing_listings ON dummy(x);",
            )
            .unwrap();
        }
        assert!(matches!(
            HeaderCache::open(&conflict_path),
            Err(EmailError::Sqlite(_))
        ));
        {
            let db = Connection::open(&conflict_path).unwrap();
            let has_messages: bool = db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='messages')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(
                !has_messages,
                "partial schema leaked earlier table `messages`"
            );
        }

        // Corrupt bytes fail closed immediately.
        let corrupt_path = dir.path().join("corrupt.sqlite");
        std::fs::write(&corrupt_path, b"not a sqlite database").unwrap();
        assert!(matches!(
            HeaderCache::open(&corrupt_path),
            Err(EmailError::Sqlite(_))
        ));
    }
}
