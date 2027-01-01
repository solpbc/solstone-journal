// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::repository::Kind;
use crate::source_database;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_oauth::atproto_client::ResolvedIdentity;
use std::{collections::BTreeSet, path::Path};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    Storage,
    Invalid,
    Changed,
    Network,
    Account,
    Migration,
    Limited,
    Response,
    Busy,
}
impl Error {
    pub fn code(self) -> &'static str {
        match self {
            Self::Storage => "storage",
            Self::Invalid => "invalid",
            Self::Changed => "changed",
            Self::Account => "account_unavailable",
            Self::Migration => "host_migration_failed",
            Self::Network => "pds_unreachable",
            Self::Limited => "rate_limited",
            Self::Response => "unreadable_records",
            Self::Busy => "busy",
        }
    }
}
impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}
impl From<std::io::Error> for Error {
    fn from(_: std::io::Error) -> Self {
        Self::Storage
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Selection {
    pub kinds: BTreeSet<Kind>,
    pub since: Option<String>,
    pub future_only: bool,
}
impl Selection {
    fn checked(mut self, previous: Option<&Self>) -> Result<Self> {
        if self.future_only {
            self.since = previous
                .filter(|old| old.future_only)
                .and_then(|old| old.since.clone())
                .or_else(|| Some(jiff::Timestamp::now().to_string()));
        }
        if let Some(since) = &self.since {
            solstone_core_time::parse_rfc3339(since).map_err(|_| Error::Invalid)?;
        }
        Ok(self)
    }
}

pub fn identity_key(uri: &str) -> String {
    format!("{:x}", Sha256::digest(uri.as_bytes()))
}

const DIRECTORY: &str = "imports/bluesky-source";
pub(crate) fn open(root: &Path) -> Result<Connection> {
    let mut db = source_database::open(
        &root.join(DIRECTORY).join("state.sqlite3"),
        "SELECT COUNT(*) = 17 FROM sqlite_master
         WHERE (type='table' AND name IN ('accounts','publications','pages','items','media','suppressed','unreadable','pending_setup','like_jobs','like_moves','like_changes'))
            OR (type='index' AND name IN ('account_state','account_pause','items_thread','items_account','media_item','like_queue'))",
        "CREATE TABLE IF NOT EXISTS accounts(
                did TEXT PRIMARY KEY, handle TEXT, connected INTEGER NOT NULL DEFAULT 1,
                generation INTEGER NOT NULL DEFAULT 1, selection TEXT NOT NULL,
                phase TEXT NOT NULL DEFAULT 'partial', active_kind TEXT,last_success TEXT, error TEXT,
                pds TEXT, last_checked TEXT, paused INTEGER NOT NULL DEFAULT 0, erased INTEGER NOT NULL DEFAULT 0, unsupported TEXT NOT NULL DEFAULT '[]', retry_at INTEGER);
              CREATE INDEX IF NOT EXISTS account_state ON accounts(connected,phase);
              CREATE INDEX IF NOT EXISTS account_pause ON accounts(connected,paused);
              CREATE TABLE IF NOT EXISTS publications(uri TEXT PRIMARY KEY, url TEXT NOT NULL,name TEXT);
              CREATE TABLE IF NOT EXISTS pages(
                did TEXT NOT NULL REFERENCES accounts(did), kind TEXT NOT NULL, cursor TEXT,
                epoch INTEGER NOT NULL DEFAULT 1, head TEXT, finished INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(did,kind));
              CREATE TABLE IF NOT EXISTS items(
                id TEXT PRIMARY KEY, did TEXT NOT NULL, kind TEXT NOT NULL, cid TEXT NOT NULL,
                day TEXT NOT NULL, segment TEXT NOT NULL, epoch INTEGER NOT NULL, thread TEXT, held INTEGER NOT NULL DEFAULT 0, removed INTEGER NOT NULL DEFAULT 0);
              CREATE INDEX IF NOT EXISTS items_thread ON items(thread);
              CREATE INDEX IF NOT EXISTS items_account ON items(did,kind,epoch);
              CREATE TABLE IF NOT EXISTS media(id TEXT PRIMARY KEY,item TEXT NOT NULL,cid TEXT NOT NULL,mime TEXT NOT NULL,bytes INTEGER NOT NULL,state TEXT NOT NULL,last_try INTEGER NOT NULL DEFAULT 0);
              CREATE INDEX IF NOT EXISTS media_item ON media(item);
              CREATE TABLE IF NOT EXISTS suppressed(id TEXT PRIMARY KEY);
              CREATE TABLE IF NOT EXISTS like_changes(id TEXT PRIMARY KEY, revision INTEGER NOT NULL);
              CREATE TABLE IF NOT EXISTS like_jobs(
                did TEXT PRIMARY KEY, operation TEXT NOT NULL, recovery TEXT, total INTEGER NOT NULL);
              CREATE TABLE IF NOT EXISTS like_moves(
                trash_id TEXT PRIMARY KEY, did TEXT NOT NULL, id TEXT NOT NULL UNIQUE,
                cid TEXT NOT NULL, day TEXT NOT NULL, segment TEXT NOT NULL, revision INTEGER NOT NULL,
                state TEXT NOT NULL DEFAULT 'waiting');
              CREATE INDEX IF NOT EXISTS like_queue ON like_moves(did,state);
              CREATE TABLE IF NOT EXISTS unreadable(did TEXT NOT NULL, kind TEXT NOT NULL, id TEXT NOT NULL,
                epoch INTEGER NOT NULL, PRIMARY KEY(did,kind,id));
              CREATE TABLE IF NOT EXISTS pending_setup(
                singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
                id TEXT NOT NULL,
                did TEXT NOT NULL,
                handle TEXT,
                pds TEXT NOT NULL,
                counts TEXT NOT NULL,
                unsupported TEXT,
                estimate TEXT,
                preview_done INTEGER NOT NULL DEFAULT 0,
                verified_at TEXT NOT NULL
              );",
    )
    .map_err(|_| Error::Storage)?;
    if !counts_failures(&db)? {
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        if !counts_failures(&tx)? {
            tx.execute(
                "ALTER TABLE media ADD COLUMN failing_since INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        tx.commit()?;
    }
    // PRAGMA foreign_keys is ignored inside a transaction; keep it outside.
    db.execute_batch("PRAGMA foreign_keys=ON;")?;
    Ok(db)
}

/// Whether this database records when an attachment began to fail. One made
/// before that is read as it is, and gains the column when it is next written.
fn counts_failures(db: &Connection) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('media') WHERE name='failing_since')",
        [],
        |r| r.get(0),
    )?)
}

/// Attachments the host hasn't said are gone. One that came back wrong is asked
/// for again, like one that didn't come at all.
const WAITED_FOR: &str = "media.state IN ('pending','failed')";

/// An attachment that failed twice, a day or more apart, and never came in
/// between is no longer called on its way.
const FAILING: &str = "(media.state IN ('pending','failed') AND media.failing_since>0 AND media.last_try-media.failing_since>=86400)";

pub(super) fn attachment_is_failing(db: &Connection, id: &str) -> bool {
    counts_failures(db).unwrap_or(false)
        && db
            .query_row(
                &format!("SELECT {FAILING} FROM media WHERE id=?"),
                [id],
                |r| r.get(0),
            )
            .unwrap_or(false)
}

pub(super) fn has_table(db: &Connection, name: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?)",
        [name],
        |r| r.get(0),
    )?)
}

#[derive(Clone, Debug, PartialEq)]
pub struct PendingSetup {
    pub id: String,
    pub identity: ResolvedIdentity,
    pub counts: Value,
    pub unsupported: Value,
    pub estimate: Value,
    pub preview_done: bool,
}

pub fn save_pending(
    root: &Path,
    id: &str,
    identity: &ResolvedIdentity,
    counts: &Value,
    unsupported: &Value,
    estimate: &Value,
    preview_done: bool,
) -> Result<()> {
    let db = open(root)?;
    let counts_raw = serde_json::to_string(counts).map_err(|_| Error::Invalid)?;
    let unsupported_raw = if unsupported.is_null() {
        None
    } else {
        Some(serde_json::to_string(unsupported).map_err(|_| Error::Invalid)?)
    };
    let estimate_raw = if estimate.is_null() {
        None
    } else {
        Some(serde_json::to_string(estimate).map_err(|_| Error::Invalid)?)
    };
    let now = jiff::Timestamp::now().to_string();
    db.execute(
        "INSERT OR REPLACE INTO pending_setup(singleton,id,did,handle,pds,counts,unsupported,estimate,preview_done,verified_at)
         VALUES (1,?,?,?,?,?,?,?,?,?)",
        params![
            id,
            identity.did,
            identity.handle,
            identity.pds,
            counts_raw,
            unsupported_raw,
            estimate_raw,
            i64::from(preview_done),
            now,
        ],
    )?;
    Ok(())
}

pub fn update_pending_preview(
    root: &Path,
    id: &str,
    counts: &Value,
    unsupported: &Value,
    estimate: &Value,
    preview_done: bool,
) -> Result<bool> {
    if get_pending(root)?.is_none_or(|p| p.id != id) {
        return Ok(false);
    }
    let db = open(root)?;
    let counts_raw = serde_json::to_string(counts).map_err(|_| Error::Invalid)?;
    let unsupported_raw = if unsupported.is_null() {
        None
    } else {
        Some(serde_json::to_string(unsupported).map_err(|_| Error::Invalid)?)
    };
    let estimate_raw = if estimate.is_null() {
        None
    } else {
        Some(serde_json::to_string(estimate).map_err(|_| Error::Invalid)?)
    };
    let updated = db.execute(
        "UPDATE pending_setup SET counts=?, unsupported=?, estimate=?, preview_done=? WHERE singleton=1 AND id=?",
        params![
            counts_raw,
            unsupported_raw,
            estimate_raw,
            i64::from(preview_done),
            id,
        ],
    )?;
    Ok(updated > 0)
}

pub fn get_pending(root: &Path) -> Result<Option<PendingSetup>> {
    let Some(db) = reader(root)? else {
        return Ok(None);
    };
    if !has_table(&db, "pending_setup")? {
        return Ok(None);
    }
    struct PendingRow {
        id: String,
        did: String,
        handle: Option<String>,
        pds: String,
        counts_raw: String,
        unsupported_raw: Option<String>,
        estimate_raw: Option<String>,
        preview_done: i64,
    }
    let row = db
        .query_row(
            "SELECT id, did, handle, pds, counts, unsupported, estimate, preview_done
             FROM pending_setup WHERE singleton=1",
            [],
            |r| {
                Ok(PendingRow {
                    id: r.get(0)?,
                    did: r.get(1)?,
                    handle: r.get(2)?,
                    pds: r.get(3)?,
                    counts_raw: r.get(4)?,
                    unsupported_raw: r.get(5)?,
                    estimate_raw: r.get(6)?,
                    preview_done: r.get(7)?,
                })
            },
        )
        .optional()?;
    let Some(PendingRow {
        id,
        did,
        handle,
        pds,
        counts_raw,
        unsupported_raw,
        estimate_raw,
        preview_done,
    }) = row
    else {
        return Ok(None);
    };
    let counts = serde_json::from_str(&counts_raw).map_err(|_| Error::Storage)?;
    let unsupported = match unsupported_raw {
        Some(raw) => serde_json::from_str(&raw).map_err(|_| Error::Storage)?,
        None => Value::Null,
    };
    let estimate = match estimate_raw {
        Some(raw) => serde_json::from_str(&raw).map_err(|_| Error::Storage)?,
        None => Value::Null,
    };
    Ok(Some(PendingSetup {
        id,
        identity: ResolvedIdentity { did, handle, pds },
        counts,
        unsupported,
        estimate,
        preview_done: preview_done != 0,
    }))
}

pub fn clear_pending(root: &Path, id: &str) -> Result<bool> {
    if get_pending(root)?.is_none_or(|p| p.id != id) {
        return Ok(false);
    }
    let db = open(root)?;
    let deleted = db.execute("DELETE FROM pending_setup WHERE singleton=1 AND id=?", [id])?;
    Ok(deleted > 0)
}

pub fn confirm_pending(root: &Path, id: &str, selection: Selection) -> Result<Option<String>> {
    if get_pending(root)?.is_none_or(|p| p.id != id) {
        return Ok(None);
    }
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let row: Option<(String, Option<String>, String)> = tx
        .query_row(
            "SELECT did, handle, pds FROM pending_setup WHERE singleton=1 AND id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((did, handle, pds)) = row else {
        return Ok(None);
    };
    let previous: Option<String> = tx
        .query_row("SELECT selection FROM accounts WHERE did=?", [&did], |r| {
            r.get(0)
        })
        .optional()?;
    let previous = previous
        .map(|raw| serde_json::from_str::<Selection>(&raw))
        .transpose()
        .map_err(|_| Error::Storage)?;
    let selection = selection.checked(previous.as_ref())?;
    let raw = serde_json::to_string(&selection).map_err(|_| Error::Invalid)?;
    tx.execute(
        "INSERT INTO accounts(did,handle,selection,pds) VALUES (?,?,?,?)
         ON CONFLICT(did) DO UPDATE SET
           handle=excluded.handle,pds=excluded.pds,paused=0,selection=excluded.selection,
           connected=1,generation=generation+1,phase='partial',error=NULL,retry_at=NULL",
        params![did, handle, raw, pds],
    )?;
    tx.execute("DELETE FROM pending_setup WHERE singleton=1 AND id=?", [id])?;
    prepare_pages(&tx, &did, &selection)?;
    schedule(root, &tx)?;
    tx.commit()?;
    Ok(Some(did))
}

// Reading needs only these, so a database from before `pending_setup` still reads.
pub(crate) fn reader(root: &Path) -> Result<Option<Connection>> {
    source_database::open_read_only(
        &root.join(DIRECTORY).join("state.sqlite3"),
        "SELECT COUNT(*) = 4 FROM sqlite_master
         WHERE type='table' AND name IN ('accounts','items','media','unreadable')",
    )
    .map_err(|_| Error::Storage)
}

fn read_selection(db: &Connection, did: &str) -> Result<Selection> {
    let raw: String = db.query_row("SELECT selection FROM accounts WHERE did=?", [did], |r| {
        r.get(0)
    })?;
    serde_json::from_str(&raw).map_err(|_| Error::Storage)
}
pub(crate) fn current(db: &Connection, did: &str) -> Result<(i64, Selection)> {
    let generation = db
        .query_row(
            "SELECT generation FROM accounts WHERE did=? AND connected=1",
            [did],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(Error::Changed)?;
    Ok((generation, read_selection(db, did)?))
}
pub(crate) fn fence(db: &Connection, did: &str, generation: i64) -> Result<()> {
    let ok: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM accounts WHERE did=? AND generation=? AND connected=1)",
        params![did, generation],
        |r| r.get(0),
    )?;
    if ok { Ok(()) } else { Err(Error::Changed) }
}

fn prepare_pages(db: &Connection, did: &str, selection: &Selection) -> Result<()> {
    // A new selection starts a new traversal. Only errors observed in that
    // selection contribute to its coverage.
    db.execute("DELETE FROM unreadable WHERE did=?", [did])?;
    db.execute(
        "UPDATE pages SET cursor=NULL,finished=0,head=NULL,epoch=epoch+1 WHERE did=?",
        [did],
    )?;
    for kind in &selection.kinds {
        for &collection in kind.collections() {
            db.execute(
                "INSERT OR IGNORE INTO pages(did,kind) VALUES (?,?)",
                params![did, collection],
            )?;
        }
    }
    Ok(())
}
fn schedule(root: &Path, db: &Connection) -> Result<()> {
    let enabled: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM accounts WHERE connected=1)",
        [],
        |r| r.get(0),
    )?;
    solstone_core_system::schedule::mutate_schedule_entries(&root.join("config/schedules.json"), |entries| {
        let changed=if enabled {
            let entry=json!({"cmd":["solstone","journal","importer","--sync","bluesky","--save"],"every":"hourly"});
            entries.insert("sync:bluesky".into(),entry.clone()).as_ref()!=Some(&entry)
        } else { entries.remove("sync:bluesky").is_some() };
        solstone_core_system::schedule::ScheduleMutation{changed,value:()}
    }).map_err(|_|Error::Storage)?;
    Ok(())
}

pub fn confirm(root: &Path, identity: &ResolvedIdentity, selection: Selection) -> Result<()> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let previous: Option<String> = tx
        .query_row(
            "SELECT selection FROM accounts WHERE did=?",
            [&identity.did],
            |r| r.get(0),
        )
        .optional()?;
    let previous = previous
        .map(|raw| serde_json::from_str::<Selection>(&raw))
        .transpose()
        .map_err(|_| Error::Storage)?;
    let selection = selection.checked(previous.as_ref())?;
    let raw = serde_json::to_string(&selection).map_err(|_| Error::Invalid)?;
    tx.execute("INSERT INTO accounts(did,handle,selection,pds) VALUES (?,?,?,?) ON CONFLICT(did) DO UPDATE SET handle=excluded.handle,pds=excluded.pds,paused=0,selection=excluded.selection,connected=1,generation=generation+1,phase='partial',error=NULL,retry_at=NULL",params![identity.did,identity.handle,raw,identity.pds])?;
    prepare_pages(&tx, &identity.did, &selection)?;
    schedule(root, &tx)?;
    tx.commit()?;
    Ok(())
}
pub fn select(root: &Path, did: &str, selection: Selection) -> Result<()> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let (_, old) = current(&tx, did)?;
    let selection = selection.checked(Some(&old))?;
    if old != selection {
        let raw = serde_json::to_string(&selection).map_err(|_| Error::Invalid)?;
        tx.execute("UPDATE accounts SET selection=?,generation=generation+1,phase='partial',error=NULL WHERE did=?",params![raw,did])?;
        prepare_pages(&tx, did, &selection)?;
    }
    tx.commit()?;
    Ok(())
}
pub fn disconnect(root: &Path, did: &str) -> Result<()> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    tx.execute("UPDATE accounts SET connected=0,generation=generation+1,phase='disconnected',error=NULL WHERE did=?",[did])?;
    schedule(root, &tx)?;
    tx.commit()?;
    Ok(())
}
pub fn connected(root: &Path, did: &str) -> Result<bool> {
    let Some(db) = reader(root)? else {
        return Ok(false);
    };
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM accounts WHERE did=? AND connected=1)",
        [did],
        |r| r.get(0),
    )?)
}

pub fn can_check(root: &Path, did: &str) -> Result<Option<bool>> {
    let Some(db) = reader(root)? else {
        return Ok(None);
    };
    Ok(db
        .query_row(
            "SELECT paused=0 FROM accounts WHERE did=? AND connected=1",
            [did],
            |r| r.get(0),
        )
        .optional()?)
}

pub fn accounts(root: &Path) -> Result<Vec<String>> {
    let Some(db) = reader(root)? else {
        return Ok(vec![]);
    };
    Ok(db
        .prepare("SELECT did FROM accounts WHERE connected=1 ORDER BY did")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

pub fn status(root: &Path) -> Result<Value> {
    let Some(db) = reader(root)? else {
        return Ok(json!({"accounts":[]}));
    };
    let mut statement=db.prepare("SELECT did,handle,connected,phase,selection,last_success,error,unsupported,retry_at,pds,last_checked,paused,erased,active_kind FROM accounts ORDER BY did")?;
    let mut rows = statement.query([])?;
    let failing = if counts_failures(&db)? { FAILING } else { "0" };
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let did: String = row.get(0)?;
        let selection: Selection =
            serde_json::from_str(&row.get::<_, String>(4)?).map_err(|_| Error::Storage)?;
        let unsupported: Vec<String> =
            serde_json::from_str(&row.get::<_, String>(7)?).map_err(|_| Error::Storage)?;
        let mut counts = serde_json::Map::new();
        for kind in Kind::ALL {
            let mut n: i64 = 0;
            for &collection in kind.collections() {
                let count: i64 = db.query_row(
                    "SELECT COUNT(*) FROM items WHERE did=? AND kind=? AND held=0",
                    params![did, collection],
                    |r| r.get(0),
                )?;
                n += count;
            }
            counts.insert(kind.word().into(), json!(n));
        }
        let unreadable: i64 =
            db.query_row("SELECT COUNT(*) FROM unreadable WHERE did=?", [&did], |r| {
                r.get(0)
            })?;
        let count: i64 = counts.values().filter_map(Value::as_i64).sum();
        counts.insert("unreadable".into(), json!(unreadable));
        for (field, condition) in [
            ("media_pending", format!("{WAITED_FOR} AND NOT {failing}")),
            ("media_failing", failing.to_owned()),
            ("media_missing", "media.state='missing'".to_owned()),
        ] {
            let n: i64 = db.query_row(&format!("SELECT COUNT(*) FROM media JOIN items ON items.id=media.item WHERE items.did=? AND items.held=0 AND {condition}"), [&did], |r| r.get(0))?;
            counts.insert(field.into(), json!(n));
        }
        counts.insert("removed_by_owner".into(), json!(row.get::<_, i64>(12)?));
        let connected: bool = row.get(2)?;
        let raw_phase: String = row.get(3)?;
        let error: Option<String> = row.get(6)?;
        let paused: bool = row.get(11)?;
        let active = raw_phase == "syncing";
        // Heal legacy persisted transient host faults out of `needs_attention` on read.
        let healed_phase =
            if raw_phase == "needs_attention" && !is_actionable_error_code(error.as_deref()) {
                "retrying"
            } else {
                raw_phase.as_str()
            };
        let phase = if !connected {
            "disconnected"
        } else if paused {
            "paused"
        } else if healed_phase == "current" && count == 0 {
            "empty"
        } else {
            healed_phase
        };
        let state = match phase {
            "disconnected" => "off",
            "needs_attention" => "needs_attention",
            "paused" => "paused",
            _ => "on",
        };
        let retry: Option<i64> = row.get(8)?;
        let unsupported = unsupported
            .into_iter()
            .map(|collection| json!({"collection":collection,"count":null}))
            .collect::<Vec<_>>();
        let retry_after = retry
            .and_then(|t| jiff::Timestamp::from_second(t).ok())
            .map(|t| t.to_string());
        let code = error.or_else(|| (unreadable > 0).then(|| "unreadable_records".into()));
        let active_collection = if active {
            row.get::<_, Option<String>>(13)?
        } else {
            None
        };
        let target = matches!(phase, "empty" | "current").then_some(count);
        let mut selected = serde_json::to_value(&selection).map_err(|_| Error::Storage)?;
        selected["cutoff_at"] = json!(if selection.future_only {
            selection.since.as_deref()
        } else {
            None
        });
        result.push(json!({
            "did":did, "handle":row.get::<_,Option<String>>(1)?, "pds":row.get::<_,Option<String>>(9)?,
            "connected":connected, "paused":paused, "state":state, "phase":phase,
            "selection":selected, "counts":counts,
            "likes_job":super::likes::status(&db,&did)?,
            "progress":{"active":active, "fetched":count, "target":target, "collection":active_collection},
            "last_success":row.get::<_,Option<String>>(5)?, "last_checked":row.get::<_,Option<String>>(10)?,
            "error":code.map(|code|json!({"code":code})), "unsupported_collections":unsupported, "retry_after":retry_after
        }));
    }
    Ok(json!({"accounts":result}))
}

pub fn pause(root: &Path, did: &str, paused: bool) -> Result<()> {
    let db = open(root)?;
    if db.execute("UPDATE accounts SET paused=?,generation=generation+1,phase=CASE WHEN ? THEN 'paused' ELSE 'partial' END WHERE did=? AND connected=1",params![paused,paused,did])?==0 {return Err(Error::Changed);}
    Ok(())
}

fn is_actionable_error_code(code: Option<&str>) -> bool {
    !matches!(
        code,
        Some("unreadable_records" | "host_migration_failed" | "pds_unreachable" | "rate_limited")
    )
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum CatalogState {
    Available,
    SettingUp,
    Connected,
    Paused,
    Disconnected,
    Attention,
}
pub fn catalog(root: &Path) -> Result<CatalogState> {
    let Some(db) = reader(root)? else {
        return Ok(CatalogState::Available);
    };
    let has_pending = has_table(&db, "pending_setup")?
        && db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pending_setup WHERE singleton=1)",
            [],
            |r| r.get::<_, bool>(0),
        )?;
    // Every query stops at its first indexed match, independently of history size.
    let acct_rank: i32 = db.query_row(
        "SELECT CASE
      WHEN EXISTS(SELECT 1 FROM accounts WHERE connected=1 AND phase='needs_attention' AND COALESCE(error,'') NOT IN ('unreadable_records','host_migration_failed','pds_unreachable','rate_limited')) THEN 1
      WHEN EXISTS(SELECT 1 FROM accounts WHERE connected=1 AND paused=0) THEN 2
      WHEN EXISTS(SELECT 1 FROM accounts WHERE connected=1) THEN 3
      WHEN EXISTS(SELECT 1 FROM accounts) THEN 4 ELSE 0 END",
        [],
        |r| r.get(0),
    )?;
    Ok(match acct_rank {
        1 => CatalogState::Attention,
        _ if has_pending => CatalogState::SettingUp,
        2 => CatalogState::Connected,
        3 => CatalogState::Paused,
        4 => CatalogState::Disconnected,
        _ => CatalogState::Available,
    })
}

#[cfg(test)]
mod pending_tests {
    use super::*;

    fn test_identity(did: &str, handle: Option<&str>) -> ResolvedIdentity {
        ResolvedIdentity {
            did: did.to_owned(),
            handle: handle.map(ToOwned::to_owned),
            pds: "https://bsky.social".to_owned(),
        }
    }

    fn all_selection() -> Selection {
        Selection {
            kinds: Kind::ALL.into_iter().collect(),
            since: None,
            future_only: false,
        }
    }

    #[test]
    fn legacy_database_without_pending_setup_reads_cleanly_without_mutating() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(DIRECTORY);
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("state.sqlite3");
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch(
                "CREATE TABLE accounts(
                  did TEXT PRIMARY KEY, handle TEXT, connected INTEGER NOT NULL DEFAULT 1,
                  generation INTEGER NOT NULL DEFAULT 1, selection TEXT NOT NULL,
                  phase TEXT NOT NULL DEFAULT 'partial', active_kind TEXT, last_success TEXT, error TEXT,
                  pds TEXT, last_checked TEXT, paused INTEGER NOT NULL DEFAULT 0, erased INTEGER NOT NULL DEFAULT 0,
                  unsupported TEXT NOT NULL DEFAULT '[]', retry_at INTEGER);
                 CREATE TABLE items(
                  id TEXT PRIMARY KEY, did TEXT NOT NULL, kind TEXT NOT NULL, cid TEXT NOT NULL,
                  day TEXT NOT NULL, segment TEXT NOT NULL, epoch INTEGER NOT NULL, thread TEXT,
                  held INTEGER NOT NULL DEFAULT 0, removed INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE media(id TEXT PRIMARY KEY, item TEXT NOT NULL, cid TEXT NOT NULL,
                  mime TEXT NOT NULL, bytes INTEGER NOT NULL, state TEXT NOT NULL, last_try INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE unreadable(did TEXT NOT NULL, kind TEXT NOT NULL, id TEXT NOT NULL,
                  epoch INTEGER NOT NULL, PRIMARY KEY(did,kind,id));",
            )
            .unwrap();
        }
        assert_eq!(get_pending(root.path()).unwrap(), None);
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::Available);
        assert_eq!(status(root.path()).unwrap(), json!({"accounts": []}));
        assert!(!clear_pending(root.path(), "missing").unwrap());
        assert_eq!(
            confirm_pending(root.path(), "missing", all_selection()).unwrap(),
            None
        );
        let ro = Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
        assert!(!has_table(&ro, "pending_setup").unwrap());
    }

    #[test]
    fn pending_setup_lifecycle_preview_guard_and_catalog_precedence() {
        let root = tempfile::tempdir().unwrap();
        let id1 = "att-1";
        let alice = test_identity("did:plc:alice", Some("alice.bsky.social"));
        let counts0 = json!({"post": null, "article": null, "repost": null, "like": null});
        save_pending(
            root.path(),
            id1,
            &alice,
            &counts0,
            &Value::Null,
            &Value::Null,
            false,
        )
        .unwrap();

        assert_eq!(catalog(root.path()).unwrap(), CatalogState::SettingUp);
        let p = get_pending(root.path()).unwrap().expect("pending exists");
        assert_eq!(p.id, id1);
        assert_eq!(p.identity, alice);
        assert!(!p.preview_done);

        let counts1 = json!({"post": 12, "article": 1, "repost": 0, "like": 5});
        let unsup = json!([{"collection": "app.bsky.graph.follow", "count": null}]);
        let est = json!({"segments": 18, "days": 4, "thoughts": 18, "selection": "all_history"});
        assert!(update_pending_preview(root.path(), id1, &counts1, &unsup, &est, true).unwrap());
        // Stale id cannot overwrite the current pending setup.
        assert!(
            !update_pending_preview(
                root.path(),
                "stale-id",
                &counts0,
                &Value::Null,
                &Value::Null,
                false
            )
            .unwrap()
        );
        let p2 = get_pending(root.path()).unwrap().expect("pending updated");
        assert_eq!(p2.counts, counts1);
        assert_eq!(p2.unsupported, unsup);
        assert_eq!(p2.estimate, est);
        assert!(p2.preview_done);

        // Confirm atomically creates account and removes pending row.
        let confirmed_did = confirm_pending(root.path(), id1, all_selection())
            .unwrap()
            .expect("confirmed");
        assert_eq!(confirmed_did, "did:plc:alice");
        let handle = |did| crate::bluesky::reader::account_handle(root.path(), did);
        assert_eq!(
            handle("did:plc:alice").as_deref(),
            Some("alice.bsky.social")
        );
        assert_eq!(handle("did:plc:bob"), None);
        assert_eq!(get_pending(root.path()).unwrap(), None);
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::Connected);
        // Stale preview update cannot resurrect a confirmed setup.
        assert!(
            !update_pending_preview(root.path(), id1, &counts0, &Value::Null, &Value::Null, true)
                .unwrap()
        );
        assert_eq!(get_pending(root.path()).unwrap(), None);

        // Second pending setup takes SettingUp over Connected, and Attention beats SettingUp.
        let bob = test_identity("did:plc:bob", Some("bob.example"));
        save_pending(
            root.path(),
            "att-2",
            &bob,
            &counts0,
            &Value::Null,
            &Value::Null,
            false,
        )
        .unwrap();
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::SettingUp);
        {
            let db = open(root.path()).unwrap();
            db.execute(
                "UPDATE accounts SET phase='needs_attention', error='account_unavailable' WHERE did='did:plc:alice'",
                [],
            )
            .unwrap();
        }
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::Attention);

        // Disconnected account + pending setup -> SettingUp; clear_pending restores Disconnected.
        disconnect(root.path(), "did:plc:alice").unwrap();
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::SettingUp);
        assert!(clear_pending(root.path(), "att-2").unwrap());
        assert!(
            !update_pending_preview(root.path(), "att-2", &counts1, &unsup, &est, true).unwrap()
        );
        assert_eq!(get_pending(root.path()).unwrap(), None);
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::Disconnected);
    }

    #[test]
    fn a_database_from_before_pending_setup_gains_the_table_and_keeps_its_rows() {
        let root = tempfile::tempdir().unwrap();
        {
            let db = open(root.path()).unwrap();
            db.execute_batch(
                "DROP TABLE pending_setup;
                 INSERT INTO accounts(did,selection) VALUES ('did:plc:older','{}');",
            )
            .unwrap();
        }
        let next = test_identity("did:plc:next", None);
        save_pending(
            root.path(),
            "att-1",
            &next,
            &json!({}),
            &Value::Null,
            &Value::Null,
            false,
        )
        .unwrap();
        assert_eq!(get_pending(root.path()).unwrap().unwrap().identity, next);
        assert_eq!(accounts(root.path()).unwrap(), ["did:plc:older"]);
    }

    #[test]
    fn bluesky_store_handles_zero_byte_partial_legacy_rows_fk_atomic_init_and_corrupt() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(DIRECTORY);
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("state.sqlite3");

        // 1. Zero-byte DB reads cleanly as empty/available.
        std::fs::write(&db_path, b"").unwrap();
        assert_eq!(status(root.path()).unwrap(), json!({"accounts": []}));
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::Available);
        assert_eq!(get_pending(root.path()).unwrap(), None);

        // 2. Partial DB with a seeded accounts row (missing items/media/unreadable) reads cleanly as empty.
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch(
                "CREATE TABLE accounts(
                  did TEXT PRIMARY KEY, handle TEXT, connected INTEGER NOT NULL DEFAULT 1,
                  generation INTEGER NOT NULL DEFAULT 1, selection TEXT NOT NULL,
                  phase TEXT NOT NULL DEFAULT 'partial', active_kind TEXT, last_success TEXT, error TEXT,
                  pds TEXT, last_checked TEXT, paused INTEGER NOT NULL DEFAULT 0, erased INTEGER NOT NULL DEFAULT 0,
                  unsupported TEXT NOT NULL DEFAULT '[]', retry_at INTEGER);",
            )
            .unwrap();
            let sel = serde_json::to_string(&all_selection()).unwrap();
            db.execute(
                "INSERT INTO accounts(did,handle,connected,selection,pds) VALUES ('did:plc:partial','partial.bsky.social',1,?,'https://pds.example')",
                [sel],
            )
            .unwrap();
        }
        assert!(reader(root.path()).unwrap().is_none());
        assert_eq!(status(root.path()).unwrap(), json!({"accounts": []}));
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::Available);
        assert_eq!(get_pending(root.path()).unwrap(), None);

        // 3. Legacy schema with a seeded account row (no pending_setup) returns the row without mutating.
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch(
                "CREATE TABLE accounts(
                  did TEXT PRIMARY KEY, handle TEXT, connected INTEGER NOT NULL DEFAULT 1,
                  generation INTEGER NOT NULL DEFAULT 1, selection TEXT NOT NULL,
                  phase TEXT NOT NULL DEFAULT 'partial', active_kind TEXT, last_success TEXT, error TEXT,
                  pds TEXT, last_checked TEXT, paused INTEGER NOT NULL DEFAULT 0, erased INTEGER NOT NULL DEFAULT 0,
                  unsupported TEXT NOT NULL DEFAULT '[]', retry_at INTEGER);
                 CREATE TABLE items(
                  id TEXT PRIMARY KEY, did TEXT NOT NULL, kind TEXT NOT NULL, cid TEXT NOT NULL,
                  day TEXT NOT NULL, segment TEXT NOT NULL, epoch INTEGER NOT NULL, thread TEXT,
                  held INTEGER NOT NULL DEFAULT 0, removed INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE media(id TEXT PRIMARY KEY, item TEXT NOT NULL, cid TEXT NOT NULL,
                  mime TEXT NOT NULL, bytes INTEGER NOT NULL, state TEXT NOT NULL, last_try INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE unreadable(did TEXT NOT NULL, kind TEXT NOT NULL, id TEXT NOT NULL,
                  epoch INTEGER NOT NULL, PRIMARY KEY(did,kind,id));",
            )
            .unwrap();
            let sel = serde_json::to_string(&all_selection()).unwrap();
            db.execute(
                "INSERT INTO accounts(did,handle,connected,selection,pds) VALUES ('did:plc:legacy','legacy.bsky.social',1,?,'https://pds.example')",
                [sel],
            )
            .unwrap();
        }
        let legacy_status = status(root.path()).unwrap();
        assert_eq!(legacy_status["accounts"].as_array().unwrap().len(), 1);
        assert_eq!(legacy_status["accounts"][0]["did"], "did:plc:legacy");
        assert_eq!(catalog(root.path()).unwrap(), CatalogState::Connected);
        assert_eq!(get_pending(root.path()).unwrap(), None);
        {
            let ro =
                Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .unwrap();
            assert!(!has_table(&ro, "pending_setup").unwrap());
        }

        // 4. Corrupt bytes fail closed.
        std::fs::write(&db_path, b"not a sqlite database").unwrap();
        assert!(status(root.path()).is_err());
        assert!(catalog(root.path()).is_err());
        assert!(get_pending(root.path()).is_err());

        // 5. Rollback witness: conflicting index named `pending_setup` leaves `accounts` uncommitted.
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch("CREATE TABLE dummy(x INT); CREATE INDEX pending_setup ON dummy(x);")
                .unwrap();
        }
        assert!(open(root.path()).is_err());
        {
            let db = Connection::open(&db_path).unwrap();
            assert!(!has_table(&db, "accounts").unwrap());
        }

        // 6. Fresh + steady-state open enforce PRAGMA foreign_keys=ON and steady-state skips write lock.
        std::fs::remove_file(&db_path).unwrap();
        let fresh = open(root.path()).unwrap();
        let fk_fresh: i64 = fresh
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert_eq!(fk_fresh, 1);
        drop(fresh);

        let mut holder = Connection::open(&db_path).unwrap();
        let tx = holder
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        let steady = open(root.path()).unwrap();
        let fk_steady: i64 = steady
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert_eq!(fk_steady, 1);
        drop(steady);
        drop(tx);
    }
}
