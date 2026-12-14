// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use moments::{Entity, Signal};
use rusqlite::{Connection, TransactionBehavior};
use std::collections::BTreeMap;
use store::{Progress, Source};

pub(super) const DAY: i64 = 86_400_000_000;
const OVERLAP: i64 = 600_000_000;

pub fn sync(root: &Path, id: &str) -> Result<()> {
    if !configured(root)?.iter().any(|i| i == id) {
        return Err(Error::Cancelled);
    }
    let _lock = solstone_core_journal_io::hold_lock(
        root.join(store::DIR).join(id),
        solstone_core_journal_io::LockOptions {
            timeout: std::time::Duration::ZERO,
            ..Default::default()
        },
    )
    .map_err(|_| Error::Busy)?;
    let mut db = store::open(root)?;
    let mut s = store::sources(&db)?
        .into_iter()
        .find(|s| s.id == id && s.connected && !s.paused)
        .ok_or(Error::Cancelled)?;
    let result = run(root, &mut db, &mut s);
    if let Err(error) = result {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        store::fence(&tx, &s)?;
        let mut original = store::sources(&tx)?
            .into_iter()
            .find(|v| v.id == id)
            .ok_or(Error::Changed)?;
        original.issue = Some(error.code().into());
        store::save(&tx, &original)?;
        tx.commit()?;
    }
    result
}
fn run(root: &Path, db: &mut Connection, s: &mut Source) -> Result<()> {
    store::recover(root, db, s)?;
    let client = s.home.reconnect()?;
    store::fence(db, s)?;
    let mut token = login::access(root, db, s, &client, None)?;
    let selection = Some(s.person.as_ref());
    let inv = match client.inventory(&token, selection, || store::fence(db, s)) {
        Err(Error::Login) => {
            token = login::access(root, db, s, &client, Some(&token))?;
            client.inventory(&token, selection, || store::fence(db, s))?
        }
        result => result?,
    };
    if inv.user != s.user {
        return Err(Error::Changed);
    }
    let mut eligible = inv.entities;
    s.issue = None;
    if let Some(chosen) = &s.person {
        match inv
            .people
            .iter()
            .find(|p| p.key == chosen.key && p.binding == chosen.binding)
        {
            None => {
                eligible.retain(|e| e.signal != Signal::Person);
                s.issue = Some("selection".into());
            }
            Some(p) => {
                if !p.tracked {
                    s.issue = Some("tracker".into())
                }
                s.person = Some(p.clone());
            }
        }
    }
    let until = now();
    s.devices = eligible.len();
    let reconcile = until - s.reconcile >= DAY;
    let mut batches: BTreeMap<(i64, bool), Vec<&Entity>> = BTreeMap::new();
    for progress in s.progress.values_mut() {
        progress.active = false;
    }
    for e in &eligible {
        let since = if e.signal == Signal::Person {
            s.presence_since
        } else {
            s.since
        };
        let p = s.progress.entry(e.key.clone()).or_insert_with(|| Progress {
            through: since,
            entity: e.id.clone(),
            ..Default::default()
        });
        p.active = true;
        // A person rename retains the registry key. Check the stored person
        // binding on every history row, even the initial context.
        if p.entity != e.id {
            p.entity = e.id.clone();
            if e.signal != Signal::Person {
                p.through = since;
                p.missing.clear();
                p.observed = None;
            }
        }
        let start = (p.through - if reconcile { DAY } else { OVERLAP }).max(since);
        observe(p, &e.current, e.changed);
        batches
            .entry((start, matches!(e.signal, Signal::Ring | Signal::Person)))
            .or_default()
            .push(e);
    }
    // Interleave the oldest remaining windows across entity groups. Splitting
    // on both axes also handles a very busy device beside a quiet one.
    let mut pending = BTreeMap::<i64, Vec<(bool, Vec<&Entity>, i64)>>::new();
    for ((start, attributes), entities) in batches {
        for group in entities.chunks(32) {
            pending
                .entry(start)
                .or_default()
                .push((attributes, group.to_vec(), DAY));
        }
    }
    while let Some((from, groups)) = pending.pop_first() {
        for (attributes, group, span) in groups {
            if from >= until {
                continue;
            }
            store::fence(db, s)?;
            let end = (from + span).min(until);
            let ids = group.iter().map(|e| e.id.as_str()).collect::<Vec<_>>();
            let mut response = client.history(&token, &ids, from - 1, end, attributes);
            if matches!(response, Err(Error::Login)) {
                token = login::access(root, db, s, &client, Some(&token))?;
                store::fence(db, s)?;
                response = client.history(&token, &ids, from - 1, end, attributes);
            }
            let rows = match response {
                Err(Error::Large) if group.len() > 1 => {
                    for part in group.chunks(group.len().div_ceil(2)) {
                        pending
                            .entry(from)
                            .or_default()
                            .push((attributes, part.to_vec(), span));
                    }
                    continue;
                }
                Err(Error::Large) if span > 60_000_000 => {
                    pending
                        .entry(from)
                        .or_default()
                        .push((attributes, group, span / 2));
                    continue;
                }
                result => result?,
            };
            apply(root, db, s, &group, &rows, (from, end))?;
            if end < until {
                pending
                    .entry(end)
                    .or_default()
                    .push((attributes, group, span));
            }
        }
    }
    s.reconcile = if reconcile { until } else { s.reconcile };
    s.checked = Some(until);
    if s.issue.is_none()
        && eligible
            .iter()
            .any(|e| !s.progress[&e.key].missing.is_empty())
    {
        s.issue = Some("gap".into())
    }
    checkpoint(db, s)
}
fn checkpoint(db: &mut Connection, s: &Source) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    store::fence(&tx, s)?;
    store::save(&tx, s)?;
    tx.commit()?;
    Ok(())
}

// Home Assistant's compressed snapshot lc and history last_changed describe
// the same instant. A later return to the same state cannot fill this gap.
fn reconcile_row(p: &mut Progress, raw: &str, at: i64) {
    if let Some(i) = p
        .missing
        .iter()
        .position(|(expected, changed)| *changed == at && *expected == digest(raw))
    {
        p.missing.remove(i);
    }
}
fn observe(p: &mut Progress, current: &str, changed: i64) {
    let observed = digest(current);
    if p.missing.len() < 128 && p.observed.as_ref().is_some_and(|old| *old != observed) {
        p.missing.push((observed.clone(), changed));
    }
    p.observed = Some(observed);
}

fn apply(
    root: &Path,
    db: &mut Connection,
    s: &mut Source,
    group: &[&Entity],
    rows: &[Vec<Value>],
    range: (i64, i64),
) -> Result<()> {
    let (start, end) = range;
    let mut by_id = BTreeMap::new();
    for list in rows.iter().filter(|a| !a.is_empty()) {
        let id = field(&list[0], "entity_id");
        if !group.iter().any(|e| e.id == id) || by_id.insert(id, list.as_slice()).is_some() {
            return Err(Error::Response);
        }
    }
    for e in group {
        let list = by_id.get(e.id.as_str()).copied().unwrap_or_default();
        let changes = e.translate(list, start, end)?;
        for m in changes {
            store::land(root, db, s, &e.key, &m)?;
            let at = m.at;
            s.earliest = Some(s.earliest.unwrap_or(at).min(at));
        }
        let p = s.progress.get_mut(&e.key).ok_or(Error::Storage)?;
        for row in list {
            let at = micros(field(row, "last_changed"))?;
            if at >= start {
                reconcile_row(p, field(row, "state"), at);
            }
        }
        p.through = p.through.max(end);
    }
    checkpoint(db, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_removals::{Action, Surface, Unit};

    #[test]
    fn a_second_change_does_not_erase_an_unreconciled_change() {
        let mut p = Progress::default();
        observe(&mut p, "off", 0);
        observe(&mut p, "on", 10);
        observe(&mut p, "off", 20);
        observe(&mut p, "on", 30);
        for _ in 0..2 {
            reconcile_row(&mut p, "off", 20);
            reconcile_row(&mut p, "on", 30);
        }
        assert_eq!(p.missing, vec![(digest("on"), 10)]);
        reconcile_row(&mut p, "on", 10);
        assert!(p.missing.is_empty());
    }
    #[test]
    fn retry_after_interruption_and_trash() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let mut db = store::open(root).unwrap();
        let mut source:Source=serde_json::from_value(json!({"id":"test","grant":"test","home":{"origin":"http://localhost","addr":"127.0.0.1:80"},"user":"owner","since":0,"presence_since":0,"generation":1,"paused":false,"connected":true,"devices":1,"reconcile":0,"progress":{"front":{"through":0,"entity":"binary_sensor.front","gap":false}}})).unwrap();
        store::save(&db, &source).unwrap();
        let e = Entity {
            key: "front".into(),
            id: "binary_sensor.front".into(),
            signal: Signal::Door,
            label: "Front door".into(),
            current: "on".into(),
            changed: 0,
            binding: None,
        };
        let at = micros("2026-12-12T13:12:15.000001Z").unwrap();
        let rows = vec![vec![
            json!({"entity_id":e.id,"last_changed":stamp(at-2).unwrap(),"state":"off"}),
            json!({"entity_id":e.id,"last_changed":stamp(at).unwrap(),"state":"on"}),
        ]];
        db.execute_batch("CREATE TRIGGER fail_publish BEFORE UPDATE ON items BEGIN SELECT RAISE(ABORT,'interrupted'); END").unwrap();
        let retry = |db: &mut Connection, s: &mut Source| {
            apply(root, db, s, &[&e], &rows, (at - 1, at + 1))
        };
        assert_eq!(retry(&mut db, &mut source), Err(Error::Storage));
        assert_eq!(store::sources(&db).unwrap()[0].progress["front"].through, 0);
        db.execute_batch("DROP TRIGGER fail_publish").unwrap();
        drop(db);
        let mut db = store::open(root).unwrap();
        source = store::sources(&db).unwrap().remove(0);
        store::recover(root, &mut db, &source).unwrap();
        apply(root, &mut db, &mut source, &[&e], &[], (at - 1, at + 1)).unwrap();
        assert_eq!(
            status(root).unwrap()["accounts"][0]["recent"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(
            !db.query_row("SELECT pending IS NOT NULL FROM items", [], |r| r
                .get::<_, bool>(0))
                .unwrap()
        );
        observe(
            source.progress.get_mut("front").unwrap(),
            &e.current,
            at - 1,
        );
        let mut other = e.clone();
        other.current = "off".into();
        observe(
            source.progress.get_mut("front").unwrap(),
            &other.current,
            at + 1,
        );
        apply(root, &mut db, &mut source, &[&other], &[], (at - 1, at + 1)).unwrap();
        assert!(!source.progress["front"].missing.is_empty());
        apply(
            root,
            &mut db,
            &mut source,
            &[&other],
            &rows,
            (at - 1, at + 1),
        )
        .unwrap();
        assert!(!source.progress["front"].missing.is_empty());
        apply(
            root,
            &mut db,
            &mut source,
            &[&other],
            &[vec![
                json!({"entity_id":e.id,"last_changed":stamp(at+1).unwrap(),"state":"off"}),
            ]],
            (at - 1, at + 2),
        )
        .unwrap();
        assert!(source.progress["front"].missing.is_empty());
        retry(&mut db, &mut source).unwrap();
        retry(&mut db, &mut source).unwrap();
        let items = || {
            status(root).unwrap()["accounts"][0]["recent"]
                .as_array()
                .unwrap()
                .clone()
        };
        assert_eq!(items().len(), 1);
        let item = items().remove(0);
        let (day, key, stream) = (
            field(&item, "day"),
            field(&item, "segment"),
            field(&item, "stream"),
        );
        let dir = solstone_core_segment::SegmentDir::resolve(root, day, key, stream).unwrap();
        assert!(solstone_core_segment::is_deterministic_dir(dir.path()));
        let trash = || {
            crate::segment_trash::trash_segment(
                root,
                &solstone_core_indexer_store::RetentionIndex::new(root),
                &crate::made_from::MadeFromIt::new(),
                Unit::Segment {
                    day: day.into(),
                    stream: stream.into(),
                    segment: key.into(),
                },
                solstone_core_retention::layout::segment_rel(day, stream, key),
                Action::SegmentDelete,
                Surface::Cli,
            )
            .unwrap()
            .0
        };
        let held = trash();
        retry(&mut db, &mut source).unwrap();
        assert!(items().is_empty());
        crate::trash_kinds::with_kinds(root, |k| {
            solstone_core_trash::attach(root, k, &held.id, Action::Recover, Surface::Cli)
        })
        .unwrap();
        assert_eq!(items().len(), 1);
        let held = trash();
        let when = held.erase_at().unwrap() + jiff::SignedDuration::from_secs(1);
        assert!(crate::trash_kinds::sweep(root, when).failed.is_empty());
        retry(&mut db, &mut source).unwrap();
        assert!(items().is_empty());
        assert!(!dir.path().join(FILE).exists());
        source.issue = Some("login".into());
        store::save(&db, &source).unwrap();
        assert!(configured(root).unwrap().is_empty());
        source.issue = None;
        store::save(&db, &source).unwrap();
        assert_eq!(configured(root).unwrap(), ["test"]);
        pause(root, "test", true).unwrap();
        assert_eq!(retry(&mut db, &mut source), Err(Error::Cancelled));
        assert_eq!(sync(root, "test"), Err(Error::Cancelled));
    }
}
