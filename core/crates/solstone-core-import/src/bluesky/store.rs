// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::repository::Kind;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_oauth::atproto_client::ResolvedIdentity;
use std::{collections::BTreeSet, path::Path, time::Duration};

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
    let dir = root.join(DIRECTORY);
    solstone_core_journal_io::create_directory_with_mode(&dir, 0o700)
        .map_err(|_| Error::Storage)?;
    let db = Connection::open(dir.join("state.sqlite3"))?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch("PRAGMA foreign_keys=ON;
      CREATE TABLE IF NOT EXISTS accounts(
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
      CREATE TABLE IF NOT EXISTS unreadable(did TEXT NOT NULL, kind TEXT NOT NULL, id TEXT NOT NULL,
        epoch INTEGER NOT NULL, PRIMARY KEY(did,kind,id));")?;
    Ok(db)
}

pub(crate) fn reader(root: &Path) -> Result<Option<Connection>> {
    let path = root.join(DIRECTORY).join("state.sqlite3");
    if !path.try_exists()? {
        return Ok(None);
    }
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(5))?;
    Ok(Some(db))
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
        db.execute(
            "INSERT OR IGNORE INTO pages(did,kind) VALUES (?,?)",
            params![did, kind.collection()],
        )?;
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
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let did: String = row.get(0)?;
        let selection: Selection =
            serde_json::from_str(&row.get::<_, String>(4)?).map_err(|_| Error::Storage)?;
        let unsupported: Vec<String> =
            serde_json::from_str(&row.get::<_, String>(7)?).map_err(|_| Error::Storage)?;
        let mut counts = serde_json::Map::new();
        for kind in Kind::ALL {
            let n: i64 = db.query_row(
                "SELECT COUNT(*) FROM items WHERE did=? AND kind=? AND held=0",
                params![did, kind.collection()],
                |r| r.get(0),
            )?;
            counts.insert(kind.word().into(), json!(n));
        }
        let unreadable: i64 =
            db.query_row("SELECT COUNT(*) FROM unreadable WHERE did=?", [&did], |r| {
                r.get(0)
            })?;
        let count: i64 = counts.values().filter_map(Value::as_i64).sum();
        counts.insert("unreadable".into(), json!(unreadable));
        for (field, condition) in [("media_pending", "pending"), ("media_missing", "missing")] {
            let n: i64 = db.query_row("SELECT COUNT(*) FROM media JOIN items ON items.id=media.item WHERE items.did=? AND items.held=0 AND media.state=?", params![did, condition], |r| r.get(0))?;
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

pub enum CatalogState {
    Available,
    Connected,
    Paused,
    Disconnected,
    Attention,
}
pub fn catalog(root: &Path) -> Result<CatalogState> {
    let Some(db) = reader(root)? else {
        return Ok(CatalogState::Available);
    };
    // Every query stops at its first indexed match, independently of history size.
    Ok(db.query_row(
        "SELECT CASE
      WHEN EXISTS(SELECT 1 FROM accounts WHERE connected=1 AND phase='needs_attention' AND COALESCE(error,'') NOT IN ('unreadable_records','host_migration_failed','pds_unreachable','rate_limited')) THEN 1
      WHEN EXISTS(SELECT 1 FROM accounts WHERE connected=1 AND paused=0) THEN 2
      WHEN EXISTS(SELECT 1 FROM accounts WHERE connected=1) THEN 3
      WHEN EXISTS(SELECT 1 FROM accounts) THEN 4 ELSE 0 END",
        [],
        |r| {
            Ok(match r.get::<_, i32>(0)? {
                1 => CatalogState::Attention,
                2 => CatalogState::Connected,
                3 => CatalogState::Paused,
                4 => CatalogState::Disconnected,
                _ => CatalogState::Available,
            })
        },
    )?)
}
