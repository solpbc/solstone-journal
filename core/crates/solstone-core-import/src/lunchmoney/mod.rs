// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Budget-scoped, read-only Lunch Money source. Only the journal's credential
//! store holds the token. The sync ledger holds coordinates, not transactions.

mod api;
mod landing;

use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_journal_io::{LockOptions, create_directory_with_mode, hold_lock};
use solstone_core_sign_in_custody as custody;
use solstone_core_system::schedule::{ScheduleMutation, mutate_schedule_entries};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::Duration,
};

const DIR: &str = "imports/lunchmoney";
const DATABASE: &str = "imports/lunchmoney/source.sqlite3";
type Selection = BTreeSet<String>;
type Bucket = (String, String);
type Rows = BTreeMap<i64, Row>;
struct Row {
    bucket: Bucket,
    stamp: jiff::Timestamp,
    data: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Storage,
    Token,
    Selection,
    Changed,
    Busy,
    Response,
    Unavailable,
    Limited,
}
pub type Result<T> = std::result::Result<T, Error>;
impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}
impl Error {
    pub fn code(self) -> &'static str {
        match self {
            Self::Token => "token",
            Self::Selection => "selection",
            Self::Changed => "changed",
            Self::Busy => "busy",
            Self::Response => "response",
            Self::Unavailable => "unavailable",
            Self::Limited => "limited",
            Self::Storage => "storage",
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct Source {
    id: i64,
    name: String,
    accounts: BTreeMap<String, String>,
    connected: bool,
    paused: bool,
    generation: u64,
    checked: Option<i64>,
    error: Option<String>,
}

fn open(root: &Path) -> Result<Connection> {
    create_directory_with_mode(&root.join(DIR), 0o700).map_err(|_| Error::Storage)?;
    let db = Connection::open(root.join(DATABASE))?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS sources(id INTEGER PRIMARY KEY, data TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS places(budget INTEGER, id INTEGER, day TEXT, segment TEXT, stamp TEXT, PRIMARY KEY(budget,id));
        CREATE TABLE IF NOT EXISTS moves(budget INTEGER,id INTEGER,day TEXT,segment TEXT,stamp TEXT,PRIMARY KEY(budget,id));
        CREATE TABLE IF NOT EXISTS dirty(budget INTEGER,day TEXT,segment TEXT,PRIMARY KEY(budget,day,segment))")?;
    Ok(db)
}
fn save(db: &Connection, s: &Source) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO sources VALUES (?,?)",
        params![s.id, serde_json::to_string(s).map_err(|_| Error::Storage)?],
    )?;
    Ok(())
}

fn sources(db: &Connection) -> Result<Vec<Source>> {
    db.prepare("SELECT data FROM sources ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .map(|s| serde_json::from_str(&s?).map_err(|_| Error::Storage))
        .collect()
}
fn read_only(root: &Path) -> Result<Option<Connection>> {
    if !root
        .join(DATABASE)
        .try_exists()
        .map_err(|_| Error::Storage)?
    {
        return Ok(None);
    }
    let db = Connection::open_with_flags(
        root.join(DATABASE),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    db.busy_timeout(Duration::from_secs(5))?;
    Ok(Some(db))
}
fn configured(root: &Path) -> Result<Vec<Source>> {
    match read_only(root)? {
        Some(db) => sources(&db),
        None => Ok(vec![]),
    }
}

pub fn status(root: &Path) -> Result<Value> {
    let mut list = vec![];
    for s in configured(root)? {
        list.push(json!({"id":s.id,"name":s.name,"accounts":s.accounts,"connected":s.connected,"paused":s.paused,
            "checked":s.checked,"error":s.error}));
    }
    Ok(json!({"budgets":list}))
}

fn credential(id: i64) -> String {
    format!("config/lunchmoney-{id}-sign-in.json")
}
fn schedule(root: &Path, on: bool) -> Result<()> {
    mutate_schedule_entries(&root.join("config/schedules.json"), |entries| {
        let key = "sync:lunchmoney";
        let changed = if on {
            let entry = json!({
                "cmd": ["solstone","journal","importer","--sync","lunchmoney","--save","--scheduled"],
                "every": "hourly"
            });
            entries.insert(key.into(), entry.clone()).as_ref() != Some(&entry)
        } else {
            entries.remove(key).is_some()
        };
        ScheduleMutation { value: (), changed }
    })
    .map_err(|_| Error::Storage)?;
    Ok(())
}

pub fn preview(token: &str) -> Result<Value> {
    let mut reader = api::Reader::new(token)?;
    let (id, name) = reader.budget()?;
    Ok(json!({"id":id,"name":name,"accounts":reader.accounts()?}))
}

fn verify(
    reader: &mut api::Reader<'_>,
    id: i64,
    selected: &Selection,
) -> Result<(String, BTreeMap<String, String>)> {
    let (actual, name) = reader.budget()?;
    if actual != id {
        return Err(Error::Changed);
    }
    let mut accounts = reader.accounts()?;
    accounts.retain(|k, _| selected.contains(k));
    if accounts.is_empty() || accounts.len() != selected.len() {
        return Err(Error::Selection);
    }
    Ok((name, accounts))
}

pub fn estimate(root: &Path, token: &str, id: i64, selected: &Selection) -> Result<Value> {
    let mut reader = api::Reader::new(token)?;
    verify(&mut reader, id, selected)?;
    let rows = reader.fetch(selected, None, || Ok(()))?;
    review(root, id, rows)
}

fn review(root: &Path, id: i64, rows: Rows) -> Result<Value> {
    let segments = landing::estimate(root, id, rows)?;
    let work = crate::size::BulkReviewWork {
        changed_segments: segments,
        attachment_thoughts: 0,
    };
    let policy = crate::size::thinking_settings(root).map_err(|_| Error::Storage)?;
    Ok(
        json!({"segments":segments,"thoughts":work.estimated_thoughts(),"paused":policy.backfill_paused}),
    )
}

pub fn connect(root: &Path, token: &str, id: i64, selected: &Selection) -> Result<()> {
    let (name, accounts) = verify(&mut api::Reader::new(token)?, id, selected)?;
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let old = sources(&tx)?.into_iter().find(|s| s.id == id);
    let s = Source {
        id,
        name,
        accounts,
        connected: true,
        paused: false,
        generation: old.map_or(1, |s| s.generation + 1),
        checked: None,
        error: None,
    };
    save(&tx, &s)?;
    schedule(root, true)?;
    custody::store(root, &credential(id), token.as_bytes()).map_err(|_| Error::Storage)?;
    tx.commit()?;
    Ok(())
}

pub fn configure(root: &Path, id: i64, action: &str) -> Result<()> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut s = sources(&tx)?
        .into_iter()
        .find(|s| s.id == id && s.connected)
        .ok_or(Error::Selection)?;
    s.generation += 1;
    match action {
        "pause" => s.paused = true,
        "resume" => s.paused = false,
        "disconnect" => {
            s.connected = false;
            s.paused = false;
            s.error = None;
            s.accounts.clear();
        }
        _ => return Err(Error::Selection),
    }
    save(&tx, &s)?;
    schedule(root, sources(&tx)?.iter().any(|s| s.connected))?;
    if !s.connected {
        custody::remove(root, &credential(id)).map_err(|_| Error::Storage)?;
    }
    tx.commit()?;
    landing::repair_moves(root, &mut db, id)
}

fn fence(db: &Connection, source: &Source) -> Result<()> {
    if crate::work_continues()
        && sources(db)?.iter().any(|s| {
            s.id == source.id && s.connected && !s.paused && s.generation == source.generation
        })
    {
        Ok(())
    } else {
        Err(Error::Busy)
    }
}

fn fetch(root: &Path, db: &Connection, s: &Source) -> Result<Rows> {
    let custody::Loaded::Present(token) =
        custody::load(root, &credential(s.id)).map_err(|_| Error::Storage)?
    else {
        return Err(Error::Token);
    };
    let mut reader = api::Reader::new(std::str::from_utf8(&token).map_err(|_| Error::Token)?)?;
    if reader.budget()?.0 != s.id {
        return Err(Error::Changed);
    }
    // Watermark is the start of the *last successful* run. Overlap captures
    // same-second updates and does not depend on page ordering.
    let since = s
        .checked
        .map(|n| {
            jiff::Timestamp::from_second(n - 300)
                .map(|t| t.to_string())
                .map_err(|_| Error::Storage)
        })
        .transpose()?;
    reader.fetch(
        &s.accounts.keys().cloned().collect(),
        since.as_deref(),
        || fence(db, s),
    )
}

fn sync_one(
    root: &Path,
    snapshot: Source,
    fetch_rows: impl FnOnce(&Path, &Connection, &Source) -> Result<Rows>,
) -> Result<()> {
    let _run = hold_lock(
        root.join(DIR).join(snapshot.id.to_string()),
        LockOptions {
            timeout: Duration::ZERO,
            ..Default::default()
        },
    )
    .map_err(|_| Error::Busy)?;
    let mut db = open(root)?;
    // A manual check may have committed after the scheduler enumerated the
    // budgets. Use its cursor even if this run fails or the clock went back.
    fence(&db, &snapshot)?;
    let mut s = sources(&db)?
        .into_iter()
        .find(|s| s.id == snapshot.id && s.generation == snapshot.generation)
        .ok_or(Error::Busy)?;
    landing::repair_moves(root, &mut db, s.id)?;
    fence(&db, &s)?;
    let started = jiff::Timestamp::now().as_second();
    let result = fetch_rows(root, &db, &s).and_then(|rows| landing::apply(root, &mut db, &s, rows));
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    fence(&tx, &s)?;
    if result.is_ok() {
        s.checked = Some(started.max(s.checked.unwrap_or(0)))
    }
    s.error = result.as_ref().err().map(|e| e.code().into());
    save(&tx, &s)?;
    tx.commit()?;
    result
}

pub fn sync(root: &Path, id: Option<i64>) -> Result<()> {
    let mut result = Ok(());
    for s in configured(root)? {
        if !s.connected
            || s.paused
            || id.is_some_and(|n| s.id != n)
            || (id.is_none() && matches!(s.error.as_deref(), Some("token" | "changed")))
        {
            continue;
        }
        if let Err(e) = sync_one(root, s, fetch) {
            result = Err(e);
        }
    }
    result
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;
    #[test]
    fn budget_controls_fence_inflight_publication_and_remove_only_their_credential() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut db = open(root).unwrap();
        let s = Source {
            id: 23,
            name: "budget".into(),
            accounts: BTreeMap::from([("cash".into(), String::new())]),
            connected: true,
            paused: false,
            generation: 1,
            checked: Some(1500),
            error: None,
        };
        let other = Source {
            id: 24,
            ..s.clone()
        };
        for src in [&s, &other] {
            save(&db, src).unwrap();
        }
        schedule(root, true).unwrap();
        let config = root.join("config/schedules.json");
        let entries = || serde_json::from_slice::<Value>(&std::fs::read(&config).unwrap()).unwrap();
        assert_eq!(
            entries()["sync:lunchmoney"]["cmd"],
            json!([
                "solstone",
                "journal",
                "importer",
                "--sync",
                "lunchmoney",
                "--save",
                "--scheduled"
            ])
        );
        // Stand in for two saved sign-ins without accessing a host keychain.
        for src in [&s, &other] {
            std::fs::write(root.join(credential(src.id)), b"synthetic-secret").unwrap();
        }
        assert!(
            !status(root)
                .unwrap()
                .to_string()
                .contains("synthetic-secret")
        );
        // A failure on any page cannot consume the prior checkpoint.
        assert_eq!(
            sync_one(root, s.clone(), |_, _, _| Err(Error::Limited)),
            Err(Error::Limited)
        );
        assert_eq!(configured(root).unwrap()[0].checked, Some(1500));
        // A slower response finishes after the owner pauses the source.
        let delayed = sync_one(root, s.clone(), |_, _, _| {
            configure(root, 23, "pause")?;
            Ok(Rows::new())
        });
        assert_eq!(delayed, Err(Error::Busy));
        configure(root, 23, "resume").unwrap();
        assert_eq!(
            landing::apply(root, &mut db, &s, Rows::new()),
            Err(Error::Busy)
        );
        let current = configured(root).unwrap().remove(0);
        assert_eq!(current.checked, Some(1500));
        configure(root, 23, "disconnect").unwrap();
        assert_eq!(
            landing::apply(root, &mut db, &current, Rows::new()),
            Err(Error::Busy)
        );
        assert!(!root.join(credential(23)).exists());
        assert!(root.join(credential(24)).exists());
        assert!(entries()["sync:lunchmoney"].is_object());
        fence(&db, &other).unwrap();
        sync_one(root, other.clone(), |_, _, _| Ok(Rows::new())).unwrap();
        let checked = configured(root).unwrap()[1].checked.unwrap();
        assert!(checked > 1500);
        assert_eq!(
            sync_one(root, other, |_, _, fresh| {
                assert_eq!(fresh.checked, Some(checked));
                Err(Error::Limited)
            }),
            Err(Error::Limited)
        );
        assert_eq!(configured(root).unwrap()[1].checked, Some(checked));
        configure(root, 24, "disconnect").unwrap();
        assert!(entries().get("sync:lunchmoney").is_none());
    }
}
