// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use moments::{Moment, Person};
use network::Home;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use solstone_core_journal_io::{
    AtomicWriteOptions, LockOptions, create_directory_with_mode, write_text,
};
use solstone_core_segment::{ImportSource, Kind, SegmentDir, StreamHints, output_attempt};
use std::collections::BTreeMap;
use std::time::Duration;

pub(super) const DIR: &str = "imports/home-assistant";
const DATABASE: &str = "imports/home-assistant/source.sqlite3";
#[derive(Serialize, Deserialize, Clone, Default)]
pub(super) struct Progress {
    pub through: i64,
    pub entity: String,
    pub observed: Option<String>,
    #[serde(default)]
    pub missing: Vec<(String, i64)>,
    #[serde(default)]
    pub active: bool,
}
#[derive(Serialize, Deserialize)]
pub(super) struct Source {
    pub id: String,
    pub grant: String,
    pub home: Home,
    pub user: String,
    pub person: Option<Person>,
    pub since: i64,
    pub presence_since: i64,
    pub progress: BTreeMap<String, Progress>,
    pub generation: u64,
    pub paused: bool,
    pub connected: bool,
    pub checked: Option<i64>,
    pub earliest: Option<i64>,
    pub issue: Option<String>,
    pub devices: usize,
    pub reconcile: i64,
}
pub(super) fn open(root: &Path) -> Result<Connection> {
    create_directory_with_mode(&root.join(DIR), 0o700).map_err(|_| Error::Storage)?;
    let mut db = Connection::open(root.join(DATABASE))?;
    db.busy_timeout(Duration::from_secs(5))?;
    let ready: i64 = db.query_row(
        "SELECT COUNT(*) FROM sqlite_master
         WHERE (type='table' AND name IN ('sources','items','retired'))
            OR (type='index' AND name='recent')",
        [],
        |r| r.get(0),
    )?;
    if ready < 4 {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS sources(id TEXT PRIMARY KEY, data TEXT NOT NULL);
              CREATE TABLE IF NOT EXISTS items(id TEXT PRIMARY KEY, source TEXT, day TEXT, segment TEXT, at INTEGER, state TEXT NOT NULL, pending TEXT,presence INTEGER);
              CREATE TABLE IF NOT EXISTS retired(grant TEXT PRIMARY KEY,home TEXT NOT NULL);
              CREATE INDEX IF NOT EXISTS recent ON items(source,state,at)",
        )?;
        tx.commit()?;
    }
    Ok(db)
}
fn reader(root: &Path) -> Result<Option<Connection>> {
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
    let ready: i64 = db.query_row(
        "SELECT COUNT(*) FROM sqlite_master
         WHERE type='table' AND name IN ('sources','items')",
        [],
        |r| r.get(0),
    )?;
    if ready < 2 {
        return Ok(None);
    }
    Ok(Some(db))
}
pub(super) fn sources(db: &Connection) -> Result<Vec<Source>> {
    let mut q = db.prepare("SELECT data FROM sources ORDER BY id")?;
    q.query_map([], |r| r.get::<_, String>(0))?
        .map(|s| serde_json::from_str(&s?).map_err(|_| Error::Storage))
        .collect()
}
pub(super) fn save(db: &Connection, s: &Source) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO sources VALUES (?,?)",
        params![s.id, serde_json::to_string(s).map_err(|_| Error::Storage)?],
    )?;
    Ok(())
}
pub(super) fn fence(db: &Connection, s: &Source) -> Result<()> {
    if sources(db)?
        .iter()
        .any(|r| r.id == s.id && r.generation == s.generation && r.connected && !r.paused)
    {
        Ok(())
    } else {
        Err(Error::Cancelled)
    }
}
fn schedule(root: &Path, enabled: bool) -> Result<()> {
    use solstone_core_system::schedule::{ScheduleMutation, mutate_schedule_entries};
    mutate_schedule_entries(&root.join("config/schedules.json"), |entries| {
        let key="sync:home-assistant";
        let changed=if enabled {
            let entry=json!({
                "cmd":["solstone","journal","importer","--sync","home-assistant","--save","--scheduled"],
                "every":"5m"
            });
            entries.insert(key.into(),entry.clone()).as_ref()!=Some(&entry)
        } else {
            entries.remove(key).is_some()
        };
        ScheduleMutation { changed, value: () }
    }).map_err(|_|Error::Storage)?;
    Ok(())
}

// Retain the cleanup pointer across a crash or a temporarily busy credential file.
fn retire(db: &Connection, grant: &str, home: &Home) -> Result<()> {
    db.execute(
        "INSERT OR IGNORE INTO retired VALUES (?,?)",
        params![
            grant,
            serde_json::to_string(home).map_err(|_| Error::Storage)?
        ],
    )?;
    Ok(())
}

fn cleanup(root: &Path, db: &Connection) -> Result<bool> {
    let rows = db
        .prepare("SELECT grant,home FROM retired")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut revoked = true;
    for (id, data) in rows {
        let home = serde_json::from_str(&data).map_err(|_| Error::Storage)?;
        revoked &= login::forget(root, &id, &home)?;
        db.execute("DELETE FROM retired WHERE grant=?", [id])?;
    }
    Ok(revoked)
}

fn retire_presence(db: &Connection, id: &str) -> Result<()> {
    db.execute("UPDATE items SET pending=NULL,presence=NULL,state='retired' WHERE source=? AND state='pending' AND presence=1",[id])?;
    Ok(())
}
pub(super) fn confirm(
    root: &Path,
    p: &Preview,
    existing: Option<&str>,
    person: Option<Person>,
    since: Option<i64>,
) -> Result<String> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let user = &p.inventory.user;
    let all = sources(&tx)?;
    let same = |s: &Source| {
        s.user == *user
            && (s.home.origin == p.home.origin
                || (p.home.identity.is_some() && p.home.identity == s.home.identity))
    };
    // A Home Assistant user id is installation-local. For an unverified
    // alternate address require an explicit edit instead of a second stream.
    if existing.is_none()
        && all.iter().any(|s| {
            s.user == *user && !same(s) && (s.home.identity.is_none() || p.home.identity.is_none())
        })
    {
        return Err(Error::Changed);
    }
    if let Some(id) = existing
        && all.iter().any(|s| s.id != id && same(s))
    {
        return Err(Error::Changed);
    }
    let new_id = || {
        solstone_core_oauth::random_token(32)
            .map(|r| digest(&r)[..40].to_owned())
            .map_err(|_| Error::Storage)
    };
    let grant = new_id()?;
    let prev = all
        .into_iter()
        .find(|s| existing.map_or_else(|| same(s), |id| s.id == id));
    let time = now();
    if since.is_some_and(|t| t < 0 || t > time) {
        return Err(Error::Date);
    }
    let old = prev
        .as_ref()
        .filter(|s| s.connected)
        .map(|s| (s.grant.clone(), s.home.clone()));
    let source = if let Some(mut s) = prev {
        if s.user != *user || (s.home.identity.is_some() && s.home.identity != p.home.identity) {
            return Err(Error::Changed);
        }
        if s.person.as_ref().map(|p| (&p.key, &p.binding))
            != person.as_ref().map(|p| (&p.key, &p.binding))
        {
            retire_presence(&tx, &s.id)?;
            if let Some(old) = s.person {
                s.progress.remove(&old.key);
            }
            s.presence_since = time;
        }
        if let Some(earlier) = since.filter(|t| *t < s.since) {
            if s.since == s.presence_since {
                s.presence_since = earlier
            }
            s.since = earlier;
            s.progress.clear();
        }
        s.grant = grant;
        s.home = p.home.clone();
        s.person = person;
        s.generation += 1;
        s.paused = false;
        s.connected = true;
        s.issue = None;
        s
    } else {
        if existing.is_some() {
            return Err(Error::Changed);
        }
        let since = since.unwrap_or(time - 10 * sync::DAY);
        Source {
            id: new_id()?,
            grant,
            home: p.home.clone(),
            user: user.clone(),
            person,
            since,
            presence_since: since,
            progress: BTreeMap::new(),
            generation: 1,
            paused: false,
            connected: true,
            checked: None,
            earliest: None,
            issue: None,
            devices: 0,
            reconcile: 0,
        }
    };
    if let Some((id, home)) = old {
        retire(&tx, &id, &home)?;
    }
    save(&tx, &source)?;
    schedule(root, true)?;
    p.save(root, &source.grant)?;
    if let Err(e) = tx.commit() {
        let _ = login::remove(root, &source.grant);
        return Err(e.into());
    }
    if !cleanup(root, &db).unwrap_or(false) {
        log::warn!("Home Assistant could not revoke the previous sign-in");
    }
    Ok(source.id)
}
pub fn pause(root: &Path, id: &str, paused: bool) -> Result<()> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut s = sources(&tx)?
        .into_iter()
        .find(|s| s.id == id && s.connected)
        .ok_or(Error::Selection)?;
    s.generation += 1;
    s.paused = paused;
    save(&tx, &s)?;
    tx.commit()?;
    Ok(())
}
pub fn disconnect(root: &Path, id: &str) -> Result<bool> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut s = sources(&tx)?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or(Error::Selection)?;
    s.generation += 1;
    retire(&tx, &s.grant, &s.home)?;
    s.connected = false;
    s.paused = false;
    s.issue = None;
    save(&tx, &s)?;
    schedule(root, sources(&tx)?.iter().any(|s| s.connected))?;
    tx.commit()?;
    cleanup(root, &db)
}
pub fn configured(root: &Path) -> Result<Vec<String>> {
    let Some(db) = reader(root)? else {
        return Ok(vec![]);
    };
    let has_retired: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retired')",
        [],
        |r| r.get(0),
    )?;
    if has_retired
        && db.query_row("SELECT EXISTS (SELECT 1 FROM retired)", [], |r| {
            r.get::<_, bool>(0)
        })?
    {
        cleanup(root, &open(root)?)?;
    }
    Ok(sources(&db)?
        .into_iter()
        .filter(|s| {
            s.connected && !s.paused && !matches!(s.issue.as_deref(), Some("login" | "changed"))
        })
        .map(|s| s.id)
        .collect())
}
pub fn status(root: &Path) -> Result<Value> {
    let mut accounts = vec![];
    if let Some(db) = reader(root)? {
        for s in sources(&db)? {
            let mut q=db.prepare("SELECT id,day,segment,at FROM items WHERE source=? AND state='saved' ORDER BY at DESC LIMIT 8")?;
            let mut items = vec![];
            let rows = q.query_map([&s.id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })?;
            for row in rows {
                let (id, day, segment, at) = row?;
                let stream = format!("{PREFIX}{id}");
                let dir = SegmentDir::resolve(root, &day, &segment, &stream)
                    .map_err(|_| Error::Storage)?;
                match std::fs::read_to_string(dir.path().join(FILE)){
                    Ok(text)=>items.push(json!({"day":day,"at":stamp(at)?,"text":text.trim(),"segment":segment,"stream":stream})),
                    Err(e) if e.kind()==std::io::ErrorKind::NotFound=>(),
                    Err(_)=>return Err(Error::Storage)
                }
            }
            accounts.push(json!({"id":s.id,"address":s.home.origin,"person":s.person.map(|p|p.name),"connected":s.connected,"paused":s.paused,
                "checked":s.checked.map(stamp).transpose()?,"since":stamp(s.since)?,"earliest":s.earliest.map(stamp).transpose()?,
                "through":s.progress.values().filter(|p|p.active).map(|p|p.through).min().map(stamp).transpose()?,"error":s.issue,"devices":s.devices,"recent":items}));
        }
    }
    Ok(json!({"accounts":accounts}))
}

pub(crate) fn trash(root: &Path, stream: &str, held: Option<bool>) -> Result<()> {
    let Some(id) = stream
        .strip_prefix(PREFIX)
        .filter(|id| solstone_core_format::content::segment_items::valid_id(id))
    else {
        return Ok(());
    };
    let db = open(root)?;
    if let Some(held) = held {
        db.execute(
            "UPDATE items SET pending=NULL,presence=NULL,state=? WHERE id=? AND state!='erased'",
            params![if held { "held" } else { "saved" }, id],
        )?;
    } else {
        db.execute(
            "INSERT OR REPLACE INTO items(id,state) VALUES (?,'erased')",
            [id],
        )?;
    }
    Ok(())
}

// Reserve the original day and segment before touching the journal. A retry
// after an interrupted bind keeps those coordinates across timezone changes.
pub(super) fn land(
    root: &Path,
    db: &mut Connection,
    s: &Source,
    key: &str,
    m: &Moment,
) -> Result<()> {
    let id = digest(&format!("{}:{key}:{}:{}", s.id, m.at, m.state));
    let local = jiff::Timestamp::from_microsecond(m.at)
        .map_err(|_| Error::Response)?
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(root));
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    fence(&tx, s)?;
    tx.execute(
        "INSERT OR IGNORE INTO items VALUES (?,?,?,?,?,'pending',?,?)",
        params![
            id,
            s.id,
            solstone_core_time::day_key(local.date()),
            format!("{}_1", local.strftime("%H%M%S")),
            m.at,
            format!("{} · {}\n", local.strftime("%H:%M:%S"), m.text),
            s.person.as_ref().is_some_and(|p| p.key == key)
        ],
    )?;
    tx.commit()?;
    publish(root, db, s, &id)
}

pub(super) fn recover(root: &Path, db: &mut Connection, s: &Source) -> Result<()> {
    let ids = db
        .prepare("SELECT id FROM items WHERE source=? AND state='pending' ORDER BY at")?
        .query_map([&s.id], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for id in ids {
        publish(root, db, s, &id)?;
    }
    Ok(())
}

fn publish(root: &Path, db: &mut Connection, s: &Source, id: &str) -> Result<()> {
    let stream = format!("{PREFIX}{id}");
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    fence(&tx, s)?;
    let Some((day, segment, text)) = tx
        .query_row(
            "SELECT day,segment,pending FROM items WHERE id=? AND state='pending'",
            [&id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
    else {
        return Ok(());
    };
    let dir = SegmentDir::resolve(root, &day, &segment, &stream).map_err(|_| Error::Storage)?;
    let dest = dir.path();
    if solstone_core_segment::owner_deleted(dest).map_err(|_| Error::Storage)? {
        return Err(Error::Busy);
    }
    create_directory_with_mode(dest, 0o700).map_err(|_| Error::Storage)?;
    output_attempt::prepare_segment(dest).map_err(|_| Error::Storage)?;
    let file = dest.join(FILE);
    {
        let claims = output_attempt::OutputClaims::acquire([file.clone()], LockOptions::default())
            .map_err(|_| Error::Storage)?;
        let _commit = claims.commit(dest).map_err(|_| Error::Storage)?;
        write_text(&file, &text, AtomicWriteOptions { mode: Some(0o600) })
            .map_err(|_| Error::Storage)?;
    }
    let segments = [crate::CreatedSegment {
        day,
        segment,
        stream,
        hints: StreamHints {
            kind: Some(Kind::Imported(ImportSource::Named("home-assistant".into()))),
            host: None,
            platform: None,
        },
    }];
    let published = crate::publish::publish(crate::publish::PublicationInput {
        journal: root,
        import_dir: None,
        import_id: id,
        importer: "home-assistant",
        revision: None,
        segments: &segments,
        files_created: &[file],
        index_only: &[],
        may_write_record: None,
    })
    .map_err(|_| Error::Storage)?;
    if published.status != crate::publish::PublicationStatus::Success {
        return Err(Error::Storage);
    }
    tx.execute(
        "UPDATE items SET pending=NULL,presence=NULL,state='saved' WHERE id=?",
        [id],
    )?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_person_retires_only_unpublished_presence() {
        let root = tempfile::tempdir().unwrap();
        let db = open(root.path()).unwrap();
        for (id, source, presence) in [
            ("person", "first", true),
            ("door", "first", false),
            ("other", "second", true),
        ] {
            db.execute("INSERT INTO items(id,source,state,presence,pending) VALUES (?,?,'pending',?,'event')",params![id,source,presence]).unwrap();
        }
        retire_presence(&db, "first").unwrap();
        let pending = |id: &str| {
            db.query_row(
                "SELECT pending IS NOT NULL AND state='pending' FROM items WHERE id=?",
                [id],
                |r| r.get::<_, bool>(0),
            )
            .unwrap()
        };
        assert!(!pending("person"));
        assert!(pending("door"));
        assert!(pending("other"));
    }

    fn sample_source(id: &str) -> Source {
        serde_json::from_value(json!({
            "id": id,
            "grant": format!("grant-{id}"),
            "home": {
                "origin": "http://127.0.0.1:8123",
                "addr": "127.0.0.1:8123",
                "identity": null
            },
            "user": "owner",
            "person": null,
            "since": 1_700_000_000,
            "presence_since": 1_700_000_000,
            "progress": {},
            "generation": 1,
            "paused": false,
            "connected": true,
            "checked": null,
            "earliest": null,
            "issue": null,
            "devices": 1,
            "reconcile": 0
        }))
        .unwrap()
    }

    #[test]
    fn home_assistant_store_handles_zero_byte_partial_legacy_retired_atomic_init_and_corrupt() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(DIR)).unwrap();
        let db_path = root.path().join(DATABASE);

        // 1. Zero-byte DB reads cleanly as empty.
        std::fs::write(&db_path, b"").unwrap();
        assert_eq!(status(root.path()).unwrap(), json!({"accounts": []}));
        assert!(configured(root.path()).unwrap().is_empty());

        // 2. Partial DB with a seeded sources row (missing items) reads cleanly as empty.
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch("CREATE TABLE sources(id TEXT PRIMARY KEY, data TEXT NOT NULL);")
                .unwrap();
            save(&db, &sample_source("ha-partial")).unwrap();
        }
        assert!(reader(root.path()).unwrap().is_none());
        assert_eq!(status(root.path()).unwrap(), json!({"accounts": []}));
        assert!(configured(root.path()).unwrap().is_empty());

        // 3. Legacy schema with a seeded source row (no `retired` table) reads without mutating.
        std::fs::remove_file(&db_path).unwrap();
        let src = sample_source("ha-legacy");
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch(
                "CREATE TABLE sources(id TEXT PRIMARY KEY, data TEXT NOT NULL);
                 CREATE TABLE items(id TEXT PRIMARY KEY, source TEXT, day TEXT, segment TEXT, at INTEGER, state TEXT NOT NULL, pending TEXT, presence INTEGER);",
            )
            .unwrap();
            save(&db, &src).unwrap();
        }
        assert_eq!(configured(root.path()).unwrap(), vec!["ha-legacy"]);
        let st = status(root.path()).unwrap();
        assert_eq!(st["accounts"].as_array().unwrap().len(), 1);
        assert_eq!(st["accounts"][0]["id"], "ha-legacy");
        {
            let ro =
                Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .unwrap();
            let has_retired: bool = ro
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='retired')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(!has_retired, "legacy read must not mutate schema");
        }

        // 4. Positive twin: initialized DB with a `retired` grant row still runs cleanup in configured().
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = open(root.path()).unwrap();
            save(&db, &src).unwrap();
            retire(&db, "old-grant", &src.home).unwrap();
        }
        assert_eq!(configured(root.path()).unwrap(), vec!["ha-legacy"]);
        {
            let db = Connection::open(&db_path).unwrap();
            let remaining: i64 = db
                .query_row("SELECT COUNT(*) FROM retired", [], |r| r.get(0))
                .unwrap();
            assert_eq!(remaining, 0, "configured() must still drain retired rows");
        }

        // 5. Corrupt bytes fail closed.
        std::fs::write(&db_path, b"not a sqlite database").unwrap();
        assert!(status(root.path()).is_err());
        assert!(configured(root.path()).is_err());

        // 6. Rollback witness: conflicting table named `recent` breaks final CREATE INDEX `recent`
        //    and must leave `sources` uncommitted.
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch("CREATE TABLE recent(x INT);").unwrap();
        }
        assert!(open(root.path()).is_err());
        {
            let db = Connection::open(&db_path).unwrap();
            let has_sources: bool = db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='sources')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(
                !has_sources,
                "partial schema leaked earlier table `sources`"
            );
        }

        // 7. Steady-state no-write-lock: already-initialized DB opens under held BEGIN IMMEDIATE.
        std::fs::remove_file(&db_path).unwrap();
        drop(open(root.path()).unwrap());
        let mut holder = Connection::open(&db_path).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let _reopened = open(root.path()).unwrap();
        drop(tx);
    }
}
