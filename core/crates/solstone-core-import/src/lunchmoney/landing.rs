// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Group complete pages into windows before notifying Sense. The ledger
//! remembers the last placement even when its recording is in the trash.
//! During a move keep both coordinates until the new owner copy is durable.

use super::*;
use crate::publish::{
    CreatedSegment, DeferredDrainOperations, NativePublicationOperations, PublicationInput,
    PublicationOperations, PublicationStatus, publish_with_operations,
};
use rusqlite::OptionalExtension;
use solstone_core_journal_io::{AtomicWriteOptions, write_text};
use solstone_core_segment::{
    ImportSource, Kind, SegmentDir, StreamHints, output_attempt, owner_deleted,
};

const FILE: &str = "transaction_rows.jsonl";
const SUMMARY: &str = "transaction_summary.md";
const TIMING: &str = "transaction_timing.json";
const PRIVATE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };

fn resolve(root: &Path, stream: &str, (day, key): &Bucket) -> Result<SegmentDir> {
    SegmentDir::resolve(root, day, key, stream).map_err(|_| Error::Storage)
}

fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(Error::Storage),
    }
}

fn invalidate(dest: &Path) -> Result<()> {
    // Do not let a substituted talents directory redirect invalidation.
    match std::fs::symlink_metadata(dest.join("talents")) {
        Ok(meta) if meta.is_dir() => (),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        _ => return Err(Error::Storage),
    }
    for name in [
        SUMMARY,
        TIMING,
        "talents/sense.json",
        "talents/change.json",
        "talents/facets.json",
        "talents/activity.md",
        "talents/sense.md",
        "talents/density.json",
        "talents/detection_outcome.json",
        "talents/transaction_failed",
    ] {
        remove(&dest.join(name))?;
        remove(&dest.join(format!("{name}.display")))?;
    }
    Ok(())
}

fn read_rows(file: &Path) -> Result<BTreeMap<i64, Value>> {
    let size = match std::fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() => meta.len(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        _ => return Err(Error::Storage),
    };
    let bytes = solstone_core_journal_io::read_regular_file_capped(file, size)
        .map_err(|_| Error::Storage)?;
    let data = std::str::from_utf8(&bytes).map_err(|_| Error::Storage)?;
    let mut rows = BTreeMap::new();
    for line in data.lines() {
        let row: Value = serde_json::from_str(line).map_err(|_| Error::Storage)?;
        let n = row["id"].as_i64().ok_or(Error::Storage)?;
        if rows.insert(n, row).is_some() {
            return Err(Error::Storage);
        }
    }
    Ok(rows)
}

fn write_rows(dest: &Path, rows: &BTreeMap<i64, Value>) -> Result<()> {
    invalidate(dest)?;
    if rows.is_empty() {
        return remove(&dest.join(FILE));
    }
    let mut data = String::new();
    let mut timed = 0;
    for v in rows.values() {
        data.push_str(&v.to_string());
        data.push('\n');
        timed += usize::from(v["time"].is_string());
    }
    write_text(dest.join(FILE), &data, PRIVATE).map_err(|_| Error::Storage)?;
    if timed != 0 {
        let timing = if timed == rows.len() {
            "timed"
        } else {
            "mixed"
        };
        write_text(
            dest.join(TIMING),
            &json!({"timing":timing}).to_string(),
            PRIVATE,
        )
        .map_err(|_| Error::Storage)?;
    }
    Ok(())
}

fn notify(
    root: &Path,
    stream: &str,
    bucket: &Bucket,
    dest: &Path,
    empty: bool,
    ops: &dyn PublicationOperations,
) -> Result<()> {
    let file = dest.join(FILE);
    solstone_core_indexer_store::todo::enqueue_path(root, &dest.join(SUMMARY))
        .map_err(|_| Error::Storage)?;
    if empty {
        solstone_core_indexer_store::todo::enqueue_path(root, &file).map_err(|_| Error::Storage)?;
        solstone_core_segment::touch_stream_health_marker(root, &bucket.0)
            .map_err(|_| Error::Storage)?;
        return Ok(());
    }
    let segment = CreatedSegment {
        day: bucket.0.clone(),
        segment: bucket.1.clone(),
        stream: stream.to_owned(),
        hints: StreamHints {
            kind: Some(Kind::Imported(ImportSource::Named("lunchmoney".into()))),
            host: None,
            platform: None,
        },
    };
    let published = publish_with_operations(
        PublicationInput {
            journal: root,
            import_dir: None,
            import_id: stream,
            importer: "lunchmoney",
            revision: None,
            segments: &[segment],
            files_created: &[file],
            index_only: &[],
            may_write_record: None,
        },
        ops,
    )
    .map_err(|_| Error::Storage)?;
    if published.status != PublicationStatus::Success {
        return Err(Error::Storage);
    }
    Ok(())
}

// A deletion reserves its precise stream and clock permanently. Keep the
// original clock for other transactions by allocating another stream. Only
// the private ledger encodes this generation alongside the ordinary key.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Slot {
    bucket: Bucket,
    generation: u32,
}

impl Slot {
    fn saved(day: String, key: String) -> Result<Self> {
        let (segment, generation) = match key.split_once('.') {
            None => (key, 0),
            Some((segment, suffix)) => (
                segment.to_owned(),
                suffix
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n != 0)
                    .ok_or(Error::Storage)?,
            ),
        };
        Ok(Self {
            bucket: (day, segment),
            generation,
        })
    }

    fn qualify(&self, name: &str) -> String {
        if self.generation == 0 {
            name.to_owned()
        } else {
            format!("{name}.{}", self.generation)
        }
    }
}

type Patch = BTreeMap<i64, Option<Row>>;
type Changes = BTreeMap<Slot, Patch>;

struct Mirror<'a> {
    root: &'a Path,
    stream: String,
    budget: i64,
    db: &'a mut Connection,
    ops: &'a dyn PublicationOperations,
}

impl Mirror<'_> {
    fn deleted(&self, slot: &Slot) -> Result<bool> {
        let dir = resolve(self.root, &slot.qualify(&self.stream), &slot.bucket)?;
        owner_deleted(dir.path()).map_err(|_| Error::Storage)
    }

    fn available(&self, bucket: &Bucket) -> Result<Slot> {
        let mut slot = Slot {
            bucket: bucket.clone(),
            generation: 0,
        };
        while self.deleted(&slot)? {
            slot.generation = slot.generation.checked_add(1).ok_or(Error::Storage)?;
        }
        Ok(slot)
    }

    fn update(&mut self, slot: &Slot, patch: Patch, source: Option<&Source>) -> Result<()> {
        let stream = slot.qualify(&self.stream);
        let bucket = &slot.bucket;
        let key = slot.qualify(&bucket.1);
        let dir = resolve(self.root, &stream, bucket)?;
        let dest = dir.path();
        let file = dest.join(FILE);
        output_attempt::prepare_segment(dest).map_err(|_| Error::Storage)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(s) = source {
            fence(&tx, s)?;
        }
        let claims = output_attempt::OutputClaims::acquire([file.clone()], LockOptions::default())
            .map_err(|_| Error::Busy)?;
        let guard = claims.commit(dest).map_err(|_| Error::Busy)?;
        let mut rows = read_rows(&file)?;
        let existed = !rows.is_empty();
        let mut changed = false;
        for (id, row) in patch {
            match row {
                None => changed |= rows.remove(&id).is_some(),
                Some(row) => {
                    if rows.get(&id) != Some(&row.data) {
                        changed = true;
                        rows.insert(id, row.data);
                        // Keep the prior coordinate until the destination is on disk.
                        // No copy of the transaction goes into the ledger.
                        tx.execute(
                            "INSERT INTO moves SELECT * FROM places
                            WHERE budget=? AND id=? AND (day<>? OR segment<>?)",
                            params![self.budget, id, bucket.0, key],
                        )?;
                        tx.execute(
                            "INSERT OR REPLACE INTO places VALUES (?,?,?,?,?)",
                            params![self.budget, id, bucket.0, key, row.stamp.to_string()],
                        )?;
                    }
                }
            }
        }
        let args = params![self.budget, bucket.0, key];
        if changed {
            tx.execute("INSERT OR IGNORE INTO dirty VALUES (?,?,?)", args)?;
        } else if !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM dirty WHERE budget=? AND day=? AND segment=?)",
            args,
            |r| r.get::<_, bool>(0),
        )? {
            return Ok(());
        }
        // The placement is durable before its first write. A stop at any
        // later point leaves the bucket dirty until publication has succeeded.
        tx.commit()?;
        // A changed selection or disconnect between reserving the placement
        // and writing the segment must win. Serialize the write with config.
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(s) = source {
            fence(&tx, s)?;
        }
        if existed {
            // Entity detection adds origins to shared day files. Retract just
            // this origin under the same exclusion as detection publication,
            // before invalidating segment outputs and facet assignments.
            let day = &bucket.0;
            let gone = BTreeSet::from([format!("{day}/{stream}/{}", bucket.1)]);
            for facet in solstone_core_facets::list_facet_directories(self.root)
                .map_err(|_| Error::Storage)?
            {
                solstone_core_facets::narrow_detections(self.root, &facet, day, &gone)
                    .map_err(|_| Error::Storage)?;
            }
        }
        write_rows(dest, &rows)?;
        drop(guard);
        drop(claims);
        notify(self.root, &stream, bucket, dest, rows.is_empty(), self.ops)?;
        tx.execute(
            "DELETE FROM dirty WHERE budget=? AND day=? AND segment=?",
            args,
        )?;
        tx.commit()?;
        Ok(())
    }

    fn plan(&self, rows: Rows) -> Result<(Changes, Changes)> {
        let mut remove_from = Changes::new();
        let mut save_to = Changes::new();
        {
            let mut find = self
                .db
                .prepare("SELECT day,segment,stamp FROM places WHERE budget=? AND id=?")?;
            for (id, row) in rows {
                let previous = find
                    .query_row(params![self.budget, id], |r| {
                        Ok((
                            (r.get::<_, String>(0)?, r.get::<_, String>(1)?),
                            r.get::<_, String>(2)?,
                        ))
                    })
                    .optional()?;
                let target = if let Some(((day, key), stamp)) = previous {
                    let old = Slot::saved(day, key)?;
                    if stamp
                        .parse::<jiff::Timestamp>()
                        .map_err(|_| Error::Storage)?
                        > row.stamp
                        || self.deleted(&old)?
                    {
                        continue;
                    }
                    if old.bucket == row.bucket {
                        old
                    } else {
                        remove_from.entry(old).or_default().insert(id, None);
                        self.available(&row.bucket)?
                    }
                } else {
                    self.available(&row.bucket)?
                };
                save_to.entry(target).or_default().insert(id, Some(row));
            }
        }
        Ok((save_to, remove_from))
    }

    fn plan_estimate<'a>(
        &self,
        rows: &'a Rows,
    ) -> Result<BTreeMap<Slot, BTreeMap<i64, Option<&'a Value>>>> {
        let mut edits: BTreeMap<Slot, BTreeMap<i64, Option<&'a Value>>> = BTreeMap::new();
        let mut find = self
            .db
            .prepare("SELECT day,segment,stamp FROM places WHERE budget=? AND id=?")?;
        for (&id, row) in rows {
            let previous = find
                .query_row(params![self.budget, id], |r| {
                    Ok((
                        (r.get::<_, String>(0)?, r.get::<_, String>(1)?),
                        r.get::<_, String>(2)?,
                    ))
                })
                .optional()?;
            let target = if let Some(((day, key), stamp)) = previous {
                let old = Slot::saved(day, key)?;
                if stamp
                    .parse::<jiff::Timestamp>()
                    .map_err(|_| Error::Storage)?
                    > row.stamp
                    || self.deleted(&old)?
                {
                    continue;
                }
                if old.bucket == row.bucket {
                    old
                } else {
                    edits.entry(old).or_default().insert(id, None);
                    self.available(&row.bucket)?
                }
            } else {
                self.available(&row.bucket)?
            };
            edits.entry(target).or_default().insert(id, Some(&row.data));
        }
        Ok(edits)
    }

    fn read(&self, slot: &Slot) -> Result<BTreeMap<i64, Value>> {
        let dir = resolve(self.root, &slot.qualify(&self.stream), &slot.bucket)?;
        read_rows(&dir.path().join(FILE))
    }

    // Each pending move has a prior position in moves and a reserved one
    // in places. Resolve interrupted writes entirely from the two local
    // slots. Either deletion wins over an interrupted move.
    fn finish_moves(&mut self) -> Result<()> {
        let mut retire = Changes::new();
        let mut rollback = vec![];
        let mut destinations = BTreeMap::new();
        {
            let mut query = self.db.prepare(
                "SELECT m.id,m.day,m.segment,p.day,p.segment
                FROM moves m JOIN places p USING (budget,id) WHERE m.budget=?",
            )?;
            let mut moves = query.query([self.budget])?;
            while let Some(m) = moves.next()? {
                let id = m.get::<_, i64>(0)?;
                let old = Slot::saved(m.get(1)?, m.get(2)?)?;
                let new = Slot::saved(m.get(3)?, m.get(4)?)?;
                if self.deleted(&old)? {
                    rollback.push(id);
                    if !self.deleted(&new)? {
                        retire.entry(new).or_default().insert(id, None);
                    }
                    continue;
                }
                if !self.deleted(&new)? {
                    let keys = match destinations.entry(new) {
                        std::collections::btree_map::Entry::Vacant(e) => {
                            let ids = self.read(e.key())?.into_keys().collect::<BTreeSet<_>>();
                            e.insert(ids)
                        }
                        std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                    };
                    if !keys.contains(&id) {
                        // The destination write never happened. Retain the
                        // original until the provider reports the edit again.
                        rollback.push(id);
                        continue;
                    }
                }
                retire.entry(old).or_default().insert(id, None);
            }
        }
        if retire.is_empty() && rollback.is_empty() {
            return Ok(());
        }
        for (slot, patch) in retire.into_iter().rev() {
            self.update(&slot, patch, None)?;
        }
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for id in rollback {
            tx.execute(
                "INSERT OR REPLACE INTO places SELECT * FROM moves WHERE budget=? AND id=?",
                params![self.budget, id],
            )?;
        }
        tx.execute("DELETE FROM moves WHERE budget=?", [self.budget])?;
        tx.commit()?;
        Ok(())
    }
}

fn mirror<'a>(
    root: &'a Path,
    db: &'a mut Connection,
    budget: i64,
    ops: &'a dyn PublicationOperations,
) -> Mirror<'a> {
    Mirror {
        root,
        db,
        budget,
        stream: format!("lunchmoney.{budget}"),
        ops,
    }
}

pub(super) fn estimate(root: &Path, budget: i64, rows: &Rows) -> Result<(usize, usize)> {
    let Some(mut db) = read_only(root)? else {
        let mut segments = BTreeSet::new();
        let mut days = BTreeSet::new();
        for r in rows.values() {
            if segments.insert(&r.bucket) {
                days.insert(r.bucket.0.as_str());
            }
        }
        return Ok((segments.len(), days.len()));
    };
    let mirror = mirror(root, &mut db, budget, &NativePublicationOperations);
    let edits = mirror.plan_estimate(rows)?;
    let mut count = 0;
    let mut days = BTreeSet::new();
    for (slot, patch) in edits {
        let mut existing = mirror.read(&slot)?;
        let mut changed = false;
        for (id, row) in patch {
            if let Some(r) = row {
                changed |= existing.get(&id) != Some(r);
                existing.insert(id, r.clone());
            } else {
                changed |= existing.remove(&id).is_some();
            }
        }
        // A vacated window has nothing left for Sense to process.
        if changed && !existing.is_empty() {
            count += 1;
            days.insert(slot.bucket.0);
        }
    }
    Ok((count, days.len()))
}

pub(super) fn repair_moves(root: &Path, db: &mut Connection, budget: i64) -> Result<()> {
    let deferred = DeferredDrainOperations::new(NativePublicationOperations);
    let res = repair_moves_with_operations(root, db, budget, &deferred);
    deferred.flush();
    res
}

pub(super) fn repair_moves_with_operations(
    root: &Path,
    db: &mut Connection,
    budget: i64,
    ops: &dyn PublicationOperations,
) -> Result<()> {
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM moves WHERE budget=?)",
        [budget],
        |r| r.get::<_, bool>(0),
    )? {
        let _lock = solstone_core_segment::hold_source_mutation(root, "lunchmoney")
            .map_err(|_| Error::Busy)?;
        mirror(root, db, budget, ops).finish_moves()?;
    }
    Ok(())
}

#[cfg(all(test, feature = "full-tests"))]
pub(super) fn apply(root: &Path, db: &mut Connection, s: &Source, rows: Rows) -> Result<()> {
    let deferred = DeferredDrainOperations::new(NativePublicationOperations);
    let res = apply_with_operations(root, db, s, rows, &deferred);
    deferred.flush();
    res
}

pub(super) fn apply_with_operations(
    root: &Path,
    db: &mut Connection,
    s: &Source,
    rows: Rows,
    ops: &dyn PublicationOperations,
) -> Result<()> {
    let _lock =
        solstone_core_segment::hold_source_mutation(root, "lunchmoney").map_err(|_| Error::Busy)?;
    fence(db, s)?;
    let mut mirror = mirror(root, db, s.id, ops);
    mirror.finish_moves()?;
    let (save_to, _) = mirror.plan(rows)?;
    let result = save_to
        .into_iter()
        .rev()
        .try_for_each(|(slot, patch)| mirror.update(&slot, patch, Some(s)));
    // Settle even on pause, disconnect, cancellation or publication failure.
    mirror.finish_moves()?;
    result
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;
    fn row(id: i64, day: &str, payee: &str) -> Row {
        let stamp = format!("{day}T18:58:01Z")
            .parse::<jiff::Timestamp>()
            .unwrap();
        Row {
            bucket: (day.replace('-', ""), "120000_300".into()),
            stamp,
            data: json!({"id":id,"date":day,"time":null,"payee":payee,"amount":"4.7500","currency":"usd",
                "manual_account_id":null,"plaid_account_id":null,"is_pending":false,"updated_at":stamp.to_string()}),
        }
    }

    fn fixture(root: &Path) -> (Connection, Source) {
        let db = open(root).unwrap();
        let s = Source {
            id: 23,
            name: "budget".into(),
            accounts: BTreeMap::from([("cash".into(), String::new())]),
            connected: true,
            paused: false,
            generation: 1,
            checked: None,
            error: None,
            backfill_before: None,
            backfill_started: None,
            backfill_windows_done: false,
        };
        save(&db, &s).unwrap();
        (db, s)
    }

    #[test]
    fn review_counts_only_changes_and_no_attachments() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let initial = || {
            Rows::from([
                (1, row(1, "2026-12-15", "Cedar")),
                (2, row(2, "2026-12-15", "Pier")),
            ])
        };
        let first = review_exact(root, 23, &initial()).unwrap();
        assert_eq!(first["thoughts"], 1);
        assert_eq!(first["segments"], 1);
        assert_eq!(first["days"], 1);
        assert!(!root.join(DATABASE).exists());
        let (mut db, s) = fixture(root);
        apply(root, &mut db, &s, initial()).unwrap();
        let unchanged = review_exact(root, 23, &initial()).unwrap();
        assert_eq!(unchanged["segments"], 0);
        assert_eq!(unchanged["days"], 0);
        assert_eq!(unchanged["thoughts"], 0);
        let moved = || Rows::from([(1, row(1, "2026-12-16", "Maple"))]);
        assert_eq!(estimate(root, 23, &moved()).unwrap(), (2, 2));
        apply(root, &mut db, &s, moved()).unwrap();
        let earlier = root.join("chronicle/20261215/lunchmoney.23/120000_300");
        std::fs::remove_file(earlier.join(FILE)).unwrap();
        std::fs::write(earlier.join("tombstone.json"), "{}").unwrap();
        assert_eq!(estimate(root, 23, &initial()).unwrap(), (0, 0));
        // Moving the sole transaction off 2026-12-16 vacates 2026-12-16 and creates only 1 changed day.
        let onward = Rows::from([(1, row(1, "2026-12-17", "Maple"))]);
        assert_eq!(estimate(root, 23, &onward).unwrap(), (1, 1));
        // Two distinct 5-minute timed segments on one day count as 2 segments and 1 distinct day.
        let mut morning = row(10, "2026-12-18", "Bakery");
        morning.bucket.1 = "090500_300".into();
        morning.data["time"] = json!("09:05:00");
        let mut noon = row(11, "2026-12-18", "Bistro");
        noon.bucket.1 = "120500_300".into();
        noon.data["time"] = json!("12:05:00");
        assert_eq!(
            estimate(root, 23, &Rows::from([(10, morning), (11, noon)])).unwrap(),
            (2, 1)
        );
    }

    #[test]
    fn correction_retracts_only_this_origin_from_shared_entities() {
        use solstone_core_facets::{
            DetectedEntityInput, read_detected_entities, upsert_detection_segment,
        };
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (mut db, s) = fixture(root);
        let initial = || Rows::from([(1, row(1, "2026-12-15", "Cedar"))]);
        apply(root, &mut db, &s, initial()).unwrap();
        std::fs::create_dir_all(root.join("facets/work/entities")).unwrap();
        let name = |name: &str| DetectedEntityInput {
            entity_type: "Place".into(),
            name: name.into(),
            description: "shop".into(),
        };
        let origin = "20261215/lunchmoney.23/120000_300";
        let sibling = "20261215/laptop/123000_300";
        let detect = |key, rows: &[DetectedEntityInput]| {
            upsert_detection_segment(root, "work", "20261215", key, rows).unwrap();
        };
        let names = || read_detected_entities(root, "work", "20261215").unwrap();
        detect(sibling, &[name("Pier")]);
        detect(origin, &[name("Cedar"), name("Pier")]);
        apply(root, &mut db, &s, initial()).unwrap();
        assert_eq!(names().len(), 2);
        apply(
            root,
            &mut db,
            &s,
            Rows::from([(1, row(1, "2026-12-15", "Maple"))]),
        )
        .unwrap();
        let remaining = names();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0]["name"], "Pier");
        assert_eq!(remaining[0]["segments"], json!([sibling]));
        assert_eq!(remaining[0]["description"], "");
        detect(origin, &[name("Maple")]);
        assert_eq!(names().len(), 2);
        apply(
            root,
            &mut db,
            &s,
            Rows::from([(1, row(1, "2026-12-16", "Maple"))]),
        )
        .unwrap();
        assert_eq!(names(), remaining);
    }

    #[test]
    fn interrupted_move_retains_one_copy_on_retry_or_disconnect() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (mut db, s) = fixture(root);
        let first = root.join("chronicle/20261215/lunchmoney.23/120000_300");
        let second = root.join("chronicle/20261216/lunchmoney.23/120000_300");
        apply(
            root,
            &mut db,
            &s,
            Rows::from([(1, row(1, "2026-12-15", "Cedar"))]),
        )
        .unwrap();
        let moved = || Rows::from([(1, row(1, "2026-12-16", "Maple"))]);
        std::fs::create_dir_all(second.join(SUMMARY)).unwrap();
        assert_eq!(apply(root, &mut db, &s, moved()), Err(Error::Storage));
        assert_eq!(read_rows(&first.join(FILE)).unwrap()[&1]["payee"], "Cedar");
        assert!(!second.join(FILE).exists());
        std::fs::remove_dir(second.join(SUMMARY)).unwrap();
        // Stop after saving the destination and before retiring the origin.
        let mut writer = mirror(root, &mut db, 23, &NativePublicationOperations);
        let (slot, patch) = writer.plan(moved()).unwrap().0.pop_first().unwrap();
        writer.update(&slot, patch, Some(&s)).unwrap();
        assert!(first.join(FILE).exists() && second.join(FILE).exists());
        configure(root, 23, "disconnect").unwrap();
        assert!(!first.join(FILE).exists());
        assert_eq!(read_rows(&second.join(FILE)).unwrap()[&1]["payee"], "Maple");
        assert_eq!(
            db.query_row("SELECT count(*) FROM moves", [], |r| r.get::<_, u32>(0))
                .unwrap(),
            0
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_redirected_evidence_and_talent_paths() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let outside = root.join("other");
        let segment = root.join("segment");
        std::fs::create_dir(&outside).unwrap();
        std::fs::create_dir(&segment).unwrap();
        std::fs::write(outside.join("sense.json"), "kept").unwrap();
        std::fs::write(outside.join(FILE), r#"{"id":1}"#).unwrap();
        std::os::unix::fs::symlink(outside.join(FILE), segment.join(FILE)).unwrap();
        std::os::unix::fs::symlink(&outside, segment.join("talents")).unwrap();
        assert_eq!(read_rows(&segment.join(FILE)), Err(Error::Storage));
        assert_eq!(invalidate(&segment), Err(Error::Storage));
        assert!(outside.join("sense.json").exists());
    }

    #[test]
    fn retries_dirty_mixed_bucket_and_invalidates_before_a_timing_change() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (mut db, s) = fixture(root);
        let segment = root.join("chronicle/20261215/lunchmoney.23/120000_300");
        let rows = || {
            let mut timed = row(2, "2026-12-15", "Station");
            timed.data["time"] = json!("12:01:02");
            Rows::from([(1, row(1, "2026-12-15", "Cafe")), (2, timed)])
        };
        // A failed write must leave the placement replayable.
        std::fs::create_dir_all(segment.join(SUMMARY)).unwrap();
        assert_eq!(apply(root, &mut db, &s, rows()), Err(Error::Storage));
        std::fs::remove_dir(segment.join(SUMMARY)).unwrap();
        apply(root, &mut db, &s, rows()).unwrap();
        assert_eq!(
            std::fs::read_to_string(segment.join(TIMING)).unwrap(),
            r#"{"timing":"mixed"}"#
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM dirty", [], |r| r.get::<_, u32>(0))
                .unwrap(),
            0
        );
        std::fs::create_dir_all(segment.join("talents")).unwrap();
        std::fs::write(segment.join("talents/sense.json"), "old").unwrap();
        apply(
            root,
            &mut db,
            &s,
            Rows::from([(2, row(2, "2026-12-15", "Station"))]),
        )
        .unwrap();
        assert!(!segment.join("talents/sense.json").exists());
        assert!(!segment.join(TIMING).exists());
        assert_eq!(read_rows(&segment.join(FILE)).unwrap().len(), 2);
    }

    #[test]
    fn ordinary_sync_replays_and_moves_without_losing_siblings_or_reviving_deleted_ids() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (mut db, s) = fixture(root);
        let first = root.join("chronicle/20261215/lunchmoney.23/120000_300");
        let second = root.join("chronicle/20261216/lunchmoney.23/120000_300");
        let rows = || {
            Rows::from([
                (1, row(1, "2026-12-15", "Cafe")),
                (2, row(2, "2026-12-15", "Station")),
            ])
        };
        apply(root, &mut db, &s, rows()).unwrap();
        std::fs::write(first.join(SUMMARY), "old").unwrap();
        apply(root, &mut db, &s, rows()).unwrap();
        assert!(first.join(SUMMARY).exists());
        let moved = Rows::from([(1, row(1, "2026-12-16", "Bakery"))]);
        apply(root, &mut db, &s, moved).unwrap();
        assert!(!first.join(SUMMARY).exists());
        assert_eq!(read_rows(&first.join(FILE)).unwrap().len(), 1);
        assert_eq!(
            read_rows(&second.join(FILE)).unwrap()[&1]["payee"],
            "Bakery"
        );
        apply(root, &mut db, &s, rows()).unwrap();
        assert_eq!(read_rows(&first.join(FILE)).unwrap().len(), 1);
        std::fs::remove_file(second.join(FILE)).unwrap();
        std::fs::write(second.join("tombstone.json"), "{}").unwrap();
        apply(
            root,
            &mut db,
            &s,
            Rows::from([(1, row(1, "2026-12-17", "Cab"))]),
        )
        .unwrap();
        assert!(
            !root
                .join("chronicle/20261217/lunchmoney.23/120000_300")
                .exists()
        );
        // The new arrival gets the same clock in a separate stream. Moving
        // another live ID to that bucket must not revive the original ID.
        let adjacent = root.join("chronicle/20261216/lunchmoney.23.1/120000_300");
        let collision = || {
            Rows::from([
                (1, row(1, "2026-12-16", "Deleted")),
                (2, row(2, "2026-12-16", "Pier")),
                (3, row(3, "2026-12-16", "Station")),
            ])
        };
        sync_one_with_operations(
            root,
            s.clone(),
            Duration::ZERO,
            &NativePublicationOperations,
            |root, db, src, ops| {
                apply_with_operations(root, db, src, collision(), ops)?;
                src.checked = Some(jiff::Timestamp::now().as_second());
                commit_checkpoint(db, src)
            },
        )
        .unwrap();
        assert!(configured(root).unwrap()[0].checked.is_some());
        assert!(!second.join(FILE).exists());
        assert!(!first.join(FILE).exists());
        let saved = read_rows(&adjacent.join(FILE)).unwrap();
        assert_eq!(saved.keys().copied().collect::<Vec<_>>(), vec![2, 3]);
        apply(root, &mut db, &s, collision()).unwrap();
        assert_eq!(read_rows(&adjacent.join(FILE)).unwrap(), saved);
        // A second deletion suppresses those IDs across moves as well.
        std::fs::remove_file(adjacent.join(FILE)).unwrap();
        std::fs::write(adjacent.join("tombstone.json"), "{}").unwrap();
        apply(
            root,
            &mut db,
            &s,
            Rows::from([
                (2, row(2, "2026-12-17", "Pier")),
                (3, row(3, "2026-12-16", "Station")),
                (4, row(4, "2026-12-16", "Library")),
            ]),
        )
        .unwrap();
        assert!(!adjacent.join(FILE).exists());
        assert!(!second.join(FILE).exists());
        let latest = root.join("chronicle/20261216/lunchmoney.23.2/120000_300");
        assert_eq!(
            read_rows(&latest.join(FILE))
                .unwrap()
                .keys()
                .copied()
                .collect::<Vec<_>>(),
            vec![4]
        );
        configure(root, 23, "pause").unwrap();
        assert_eq!(
            apply(
                root,
                &mut db,
                &s,
                Rows::from([(3, row(3, "2026-12-17", "Shop"))])
            ),
            Err(Error::Busy)
        );
        assert!(
            !root
                .join("chronicle/20261217/lunchmoney.23/120000_300")
                .exists()
        );
    }
}
