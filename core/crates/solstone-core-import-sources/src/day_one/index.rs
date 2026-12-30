// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::Timestamp;
use rusqlite::{Connection, params};
use serde_json::Value;

use super::archive::{self, Archive};
use super::hash;

pub(super) type Result<T> = std::result::Result<T, String>;
pub(super) fn uuid(value: &Value) -> Option<String> {
    let raw = value.as_str()?;
    if !(raw.len() == 32
        || (raw.len() == 36 && [8, 13, 18, 23].iter().all(|&i| raw.as_bytes()[i] == b'-')))
    {
        return None;
    }
    let key = raw.replace('-', "").to_ascii_lowercase();
    (key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit())).then_some(key)
}
pub(super) fn instant(entry: &Value, field: &str) -> Option<Timestamp> {
    let raw = entry[field].as_str()?;
    if raw.len() <= 10 {
        return None;
    }
    if let Ok(stamp) = raw.parse() {
        return Some(stamp);
    }
    let local = raw.parse::<jiff::civil::DateTime>().ok()?;
    let zone = crate::import_zone(entry["timeZone"].as_str()?).ok()?;
    zone.to_ambiguous_zoned_datetime(local)
        .unambiguous()
        .ok()
        .map(|z| z.timestamp())
}

pub(super) struct Index {
    pub conn: Connection,
    pub unidentified: usize,
    pub conflicts: usize,
    pub referenced: std::collections::BTreeSet<String>,
}
impl Index {
    pub fn build(zip: &mut Archive, names: &[String]) -> Result<Self> {
        // SQLite owns and unlinks this private temporary database when it closes.
        let mut conn = Connection::open("").map_err(|e| e.to_string())?;
        conn.execute_batch("CREATE TABLE entry (uuid TEXT PRIMARY KEY, revision INTEGER, digest TEXT NOT NULL, manifest TEXT NOT NULL, raw TEXT NOT NULL, conflict INTEGER NOT NULL DEFAULT 0)").map_err(|e|e.to_string())?;
        let mut unidentified = 0;
        let mut referenced = std::collections::BTreeSet::new();
        let mut rows = 0;
        let mut journals = 0;
        for name in names.iter().filter(|n| archive::manifest_name(n)) {
            let tx = conn.transaction().map_err(|e| e.to_string())?;
            let mut witness = false;
            let mut missing = 0;
            let mut seen = 0;
            let mut references = std::collections::BTreeSet::new();
            let parsed = archive::manifest(zip, name, |entry| {
                seen += 1;
                rows += 1;
                if rows > 100_000 {
                    return Err(super::message("journal.window.import.day.one.size"));
                }
                witness |= archive::evidence(&entry);
                for field in super::media::FIELDS {
                    for asset in entry[*field].as_array().into_iter().flatten() {
                        if let Some(md5) = asset["md5"].as_str() {
                            references.insert(md5.to_ascii_lowercase());
                        }
                    }
                }
                let Some(key) = uuid(&entry["uuid"]) else {
                    missing += 1;
                    return Ok(());
                };
                let raw = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
                if raw.len() > archive::ENTRY_LIMIT {
                    return Err(super::message("journal.window.import.day.one.size"));
                }
                let revision = instant(&entry, "modifiedDate").map(|v| v.as_microsecond());
                let digest = hash(raw.as_bytes());
                tx.execute("INSERT INTO entry(uuid,revision,digest,manifest,raw) VALUES(?1,?2,?3,?4,?5)
                    ON CONFLICT(uuid) DO UPDATE SET
                    conflict=CASE
                        WHEN entry.conflict=2 THEN 2
                        WHEN excluded.digest != entry.digest AND (entry.revision IS NULL OR excluded.revision IS NULL) THEN 2
                        WHEN excluded.revision > entry.revision THEN 0
                        WHEN excluded.digest != entry.digest THEN 1 ELSE entry.conflict END,
                    revision=excluded.revision, digest=excluded.digest, manifest=excluded.manifest, raw=excluded.raw
                    WHERE excluded.revision >= entry.revision OR excluded.revision IS NULL OR entry.revision IS NULL",
                    params![key,revision,digest,name,raw]).map_err(|e|e.to_string())?;
                Ok(())
            })?;
            if !parsed.1 || (seen > 0 && !witness) {
                continue;
            }
            if parsed.0.as_deref() != Some("1.0") {
                return Err(super::message("journal.window.import.day.one.version"));
            }
            tx.commit().map_err(|e| e.to_string())?;
            referenced.extend(references);
            journals += 1;
            unidentified += missing;
        }
        if journals == 0 {
            return Err("choose the ZIP from a Day One JSON export".into());
        }
        let conflicts = conn
            .query_row("SELECT COUNT(*) FROM entry WHERE conflict<>0", [], |row| {
                row.get::<_, u32>(0)
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            conn,
            referenced,
            unidentified,
            conflicts: conflicts as usize,
        })
    }
}

#[test]
fn import_choices_local_zone() {
    let date = |zone| {
        instant(
            &serde_json::json!({"timeZone":zone,"date":"2026-01-02T00:30:00"}),
            "date",
        )
    };
    assert_eq!(
        date("Asia/Kolkata"),
        Some("2026-01-01T19:00:00Z".parse().unwrap())
    );
    assert_eq!(date("Asia/Calcutta"), date("Asia/Kolkata"));
    assert_eq!(date("Not/AZone"), None);
}
