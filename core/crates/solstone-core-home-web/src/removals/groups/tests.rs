// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_retention::Target;
use solstone_core_retention::archive_proof::{
    AcceptedProcessingObservation, ArchiveFileProof, OffloadOffer, OffloadProof,
};
use solstone_core_retention::marks::{
    Failure, Mark, MarkId, MarkState, Proposal, Register, RemovalClass,
};

use solstone_core_retention::review_context::{ReviewContext, ReviewRefusal, check_review_context};
use tower::ServiceExt;

use super::super::{ReviewPageQuery, originals_total, rendered_review};
use super::{agreed_batch, agreed_set, groups, review_batch};

struct Bed {
    dir: tempfile::TempDir,
    observation: String,
    marks: Vec<Mark>,
}

impl Bed {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("health")).unwrap();
        let observation = JournalRoot::open(dir.path())
            .unwrap()
            .identity()
            .observation_id();
        Self {
            dir,
            observation,
            marks: Vec::new(),
        }
    }

    fn mark(&mut self, class: RemovalClass, at: (&str, &str, &str), names: &[&str], bytes: u64) {
        let target = Target {
            day: at.0.into(),
            stream: at.1.into(),
            dir: at.2.into(),
        };
        let names = names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>();
        self.marks.push(Mark {
            id: MarkId::derive(class, &target, &names),
            class,
            target,
            marked_at: "2026-12-01T00:00:00Z".into(),
            proposal: Proposal {
                bytes,
                reason: "older than your setting".into(),
                names,
            },
            state: MarkState::Marked,
            offload: None,
        });
    }

    /// Marked by the owner's retention settings.
    fn policy(&mut self, at: (&str, &str, &str), names: &[&str], bytes: u64) {
        self.mark(RemovalClass::PolicyRawRelease, at, names, bytes);
    }

    /// Copied off by a backup: every file is `each` bytes.
    fn backup(&mut self, at: (&str, &str, &str), names: &[&str], each: u64, repository: char) {
        self.mark(
            RemovalClass::OffloadRawRelease,
            at,
            names,
            each * u64::try_from(names.len()).unwrap(),
        );
        let journal_id = self.observation.clone();
        let mark = self.marks.last_mut().unwrap();
        mark.offload = Some(
            OffloadOffer::new(OffloadProof {
                journal_id,
                manifest_id: "manifest".into(),
                target: mark.target.clone(),
                layout: SegmentLayout::Named,
                repository_id: repository.to_string().repeat(64),
                snapshot_id: "c".repeat(64),
                files: names
                    .iter()
                    .map(|name| ArchiveFileProof {
                        witness_id: (*name).to_owned(),
                        name: (*name).to_owned(),
                        bytes: each,
                        sha256: "a".repeat(64),
                        archive_path: format!("/stage/{name}"),
                        processing: AcceptedProcessingObservation {
                            record: None,
                            has_analysis_row: true,
                        },
                    })
                    .collect(),
            })
            .unwrap(),
        );
    }

    fn fail_last(&mut self) {
        self.marks.last_mut().unwrap().state = MarkState::Failed(Failure {
            at: "2026-12-02T00:00:00Z".into(),
            reason: "stopped".into(),
            staged: None,
        });
    }

    /// The last mark's offer was made for this journal in another place.
    fn move_last(&mut self) {
        let offer = self.marks.last_mut().unwrap().offload.as_mut().unwrap();
        let mut proof = offer.proof.clone();
        let digit = proof.journal_id.pop().unwrap();
        proof.journal_id.push(if digit == '0' { '1' } else { '0' });
        *offer = OffloadOffer::new(proof).unwrap();
    }

    fn save(&self) {
        let register = Register {
            version: 2,
            marks: self
                .marks
                .iter()
                .map(|mark| (mark.id.clone(), mark.clone()))
                .collect(),
        };
        fs::write(
            self.dir.path().join("health/retention-marks.json"),
            serde_json::to_vec(&register).unwrap(),
        )
        .unwrap();
    }

    fn set(&self, month: &str, device: &str) -> Value {
        agreed_set(self.dir.path(), month, device).unwrap()
    }

    fn list(&self, offset: usize, month: &str, device: &str) -> Value {
        let page = rendered_review(
            self.dir.path(),
            &ReviewPageQuery {
                offset,
                month: Some(month.into()),
                device: Some(device.into()),
            },
        )
        .unwrap_or_else(|state| panic!("{state}"));
        serde_json::to_value(page).unwrap()
    }
}

fn dirs(batch: &Value) -> Vec<&str> {
    batch
        .as_array()
        .unwrap()
        .iter()
        .map(|mark| mark["dir"].as_str().unwrap())
        .collect()
}

fn agreed(batch: &Value) -> Vec<(MarkId, String)> {
    let marks = batch
        .as_array()
        .unwrap()
        .iter()
        .map(|mark| json!({"id": mark["id"], "revision": mark["revision"]}))
        .collect::<Vec<_>>();
    agreed_batch(Ok(Bytes::from(json!({"marks": marks}).to_string()))).unwrap()
}

#[test]
fn a_filtered_list_is_only_that_month_and_device() {
    let mut bed = Bed::new();
    for index in 0..23 {
        bed.policy(
            ("20261203", "watch", &format!("{index:06}_60")),
            &["audio.flac"],
            1,
        );
    }
    bed.policy(("20261204", "watch", "100000_60"), &["audio.flac"], 1);
    bed.fail_last();
    bed.policy(("20261203", "phone", "100000_60"), &["audio.flac"], 1);
    bed.policy(("20261103", "watch", "100000_60"), &["audio.flac"], 1);
    bed.save();

    let mut seen = BTreeSet::new();
    let (mut offset, mut failed) = (0, 0);
    loop {
        let page = bed.list(offset, "202612", "watch");
        assert_eq!(page["total_rows"], 24);
        let context: Value =
            serde_json::from_str(page["review_context"].as_str().unwrap()).unwrap();
        let rows = page["removals"].as_array().unwrap();
        assert_eq!(context["marks"].as_array().unwrap().len(), rows.len());
        for row in rows {
            assert_eq!(row["stream"], "watch");
            assert!(row["day"].as_str().unwrap().starts_with("202612"));
            assert!(
                context["marks"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|mark| mark["id"] == row["id"])
            );
            assert!(seen.insert(row["id"].as_str().unwrap().to_owned()));
            failed += usize::from(row["state"] == "failed");
        }
        // Every group is still offered, whichever is listed.
        assert_eq!(page["groups"].as_array().unwrap().len(), 3);
        match page["next_offset"].as_u64() {
            Some(next) => offset = usize::try_from(next).unwrap(),
            None => break,
        }
    }
    assert_eq!((seen.len(), failed), (24, 1));
    // An answer for part of the group can take away the page it was given on.
    let past = bed.list(400, "202612", "watch");
    assert_eq!(
        (&past["offset"], &past["total_rows"]),
        (&json!(0), &json!(24))
    );
    let none = bed.list(0, "202601", "watch");
    assert_eq!(
        (&none["state"], &none["total_rows"]),
        (&json!("list.empty"), &json!(0))
    );
}

#[test]
fn groups_count_each_file_once_and_add_up_to_the_list() {
    let mut bed = Bed::new();
    bed.policy(("20261203", "watch", "100000_60"), &["a.flac", "b.flac"], 9);
    // The backup names one of the same files.
    bed.backup(("20261203", "watch", "100000_60"), &["a.flac"], 4, 'b');
    bed.policy(("20261204", "watch", "110000_60"), &["a.flac"], 7);
    bed.fail_last();
    bed.policy(("20261103", "watch", "100000_60"), &["a.flac"], 2);
    bed.policy(("20261203", "phone", "100000_60"), &["a.flac"], 3);
    let found = groups(&bed.marks.iter().collect::<Vec<_>>());
    assert_eq!(
        serde_json::to_value(&found).unwrap(),
        json!([
            {"month": "202612", "device": "phone", "originals": 1, "bytes": 3, "failed": 0},
            {"month": "202612", "device": "watch", "originals": 2, "bytes": 9, "failed": 1},
            {"month": "202611", "device": "watch", "originals": 1, "bytes": 2, "failed": 0},
        ])
    );
}

// What the owner is told goes for good must be exactly what an approval of the
// same set doesn't keep in the trash.
#[test]
fn a_file_the_backup_also_names_is_counted_once_and_as_gone_for_good() {
    let mut bed = Bed::new();
    let at = ("20261203", "watch", "100000_60");
    bed.policy(at, &["a.flac", "b.flac"], 9);
    bed.backup(at, &["a.flac"], 4, 'b');
    bed.policy(("20261203", "watch", "110000_60"), &["a.flac"], 7);
    bed.fail_last();
    bed.save();
    let set = bed.set("202612", "watch");
    assert_eq!(set["to_trash"], json!({"count": 1, "bytes": 5}));
    assert_eq!(set["permanent"], json!({"count": 1, "bytes": 4}));
    assert_eq!(set["failed"], 1);
    assert_eq!(
        (&set["policy"], &set["backup"]),
        (&json!(true), &json!(true))
    );
    let batches = set["batches"].as_array().unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(
        dirs(&batches[0]),
        ["100000_60", "100000_60"],
        "no failed row"
    );

    let review = review_batch(bed.dir.path(), &agreed(&batches[0])).unwrap();
    let path = |name: &str| format!("chronicle/20261203/watch/100000_60/{name}");
    assert_eq!(review["to_trash"], json!([path("b.flac")]));
    assert_eq!(review["permanent"], json!([path("a.flac")]));
}

#[test]
fn batches_keep_a_recording_whole_and_one_backup_to_a_batch() {
    let mut bed = Bed::new();
    // Eleven recordings of two marks each: the tenth fills the first batch.
    for index in 0..11 {
        let dir = format!("{:06}_60", 200_000 + index);
        let at = ("20261203", "watch", dir.as_str());
        bed.policy(at, &["a.flac"], 1);
        bed.policy(at, &["a.flac", "b.flac"], 2);
    }
    bed.backup(("20261202", "watch", "120000_60"), &["a.flac"], 1, 'b');
    bed.backup(("20261202", "watch", "110000_60"), &["a.flac"], 1, 'd');
    // Two backups for one recording, and more marks than one batch holds.
    bed.backup(("20261202", "watch", "100000_60"), &["a.flac"], 1, 'b');
    bed.backup(("20261202", "watch", "100000_60"), &["b.flac"], 1, 'd');
    for index in 0..21 {
        bed.policy(
            ("20261201", "watch", "100000_60"),
            &[&format!("{index:02}.flac")],
            1,
        );
    }
    bed.save();
    let set = bed.set("202612", "watch");
    let batches = set["batches"].as_array().unwrap();
    let sizes = batches
        .iter()
        .map(|batch| dirs(batch).len())
        .collect::<Vec<_>>();
    assert_eq!(sizes, [20, 3, 1]);
    assert_eq!(dirs(&batches[1]), ["200000_60", "200000_60", "120000_60"]);
    assert_eq!(dirs(&batches[2]), ["110000_60"]);
    let mut home = std::collections::BTreeMap::new();
    for (index, batch) in batches.iter().enumerate() {
        for mark in batch.as_array().unwrap() {
            let recording = (mark["day"].to_string(), mark["dir"].to_string());
            assert_eq!(*home.entry(recording).or_insert(index), index);
        }
        let review = review_batch(bed.dir.path(), &agreed(batch)).unwrap();
        assert_eq!(review["state"], "review.ready");
    }
    let left_out = set["left_out"].as_array().unwrap();
    assert_eq!(left_out.len(), 23);
    assert!(left_out.iter().all(|row| row["dir"] == "100000_60"));
    assert_eq!(set["to_trash"]["count"], 22, "nothing left out is counted");
    assert_eq!(set["permanent"]["count"], 2);
}

#[test]
fn a_batch_stays_inside_what_one_approval_can_carry() {
    let mut bed = Bed::new();
    for index in 0..30 {
        bed.policy(
            ("20261203", "watch", &format!("{index:06}_60")),
            &["a.flac"],
            1,
        );
        bed.marks.last_mut().unwrap().proposal.reason = "r".repeat(40_000);
    }
    bed.policy(("20261202", "watch", "100000_60"), &["a.flac"], 1);
    bed.marks.last_mut().unwrap().proposal.reason = "r".repeat(super::MAX_REVIEW_CONTEXT_BYTES);
    bed.save();
    let set = bed.set("202612", "watch");
    let batches = set["batches"].as_array().unwrap();
    let mut sent = 0;
    for batch in batches {
        let review = review_batch(bed.dir.path(), &agreed(batch)).unwrap();
        assert_eq!(review["state"], "review.ready");
        assert!(
            review["review_context"].as_str().unwrap().len() <= super::MAX_REVIEW_CONTEXT_BYTES
        );
        sent += batch.as_array().unwrap().len();
    }
    assert_eq!(sent, 30);
    assert_eq!(set["left_out"].as_array().unwrap().len(), 1);
}

// Keeping an original and having it offered again gives the same id back. The
// owner hasn't answered that one.
#[test]
fn a_mark_offered_again_is_not_the_one_agreed_to() {
    let mut bed = Bed::new();
    for dir in ["100000_60", "110000_60", "120000_60"] {
        bed.policy(("20261203", "watch", dir), &["a.flac"], 1);
    }
    bed.backup(("20261203", "watch", "130000_60"), &["a.flac"], 1, 'b');
    bed.save();
    let set = bed.set("202612", "watch");
    let batch = agreed(&set["batches"][0]);
    assert_eq!(
        review_batch(bed.dir.path(), &batch).unwrap()["state"],
        "review.ready"
    );

    // Marked again; offered again with a new consent; stopped part way; gone.
    let id = |mark: &Mark| mark.id.as_str().to_owned();
    let before = bed.marks.clone();
    let changes: [fn(&mut Bed); 4] = [
        |bed| bed.marks[0].marked_at = "2026-12-20T00:00:00Z".into(),
        |bed| {
            let proof = bed.marks[3].offload.as_ref().unwrap().proof.clone();
            bed.marks[3].offload = Some(OffloadOffer::new(proof).unwrap());
        },
        |bed| {
            bed.marks.truncate(3);
            bed.fail_last();
        },
        |bed| bed.marks.truncate(2),
    ];
    let expected = [
        vec![id(&before[0])],
        vec![id(&before[3])],
        vec![id(&before[2]), id(&before[3])],
        vec![id(&before[2]), id(&before[3])],
    ];
    for (change, expected) in changes.into_iter().zip(expected) {
        bed.marks.clone_from(&before);
        change(&mut bed);
        bed.save();
        let review = review_batch(bed.dir.path(), &batch).unwrap();
        assert_eq!(review["state"], "review.changed");
        assert!(review.get("review_context").is_none(), "nothing to approve");
        let changed = review["changed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap().to_owned())
            .collect::<BTreeSet<_>>();
        assert_eq!(changed, expected.into_iter().collect());
    }
}

#[test]
fn a_review_takes_one_batch_and_nothing_else() {
    let id = "a".repeat(64);
    let read = |body: Value| agreed_batch(Ok(Bytes::from(body.to_string())));
    let mark = json!({"id": id, "revision": "r"});
    assert_eq!(read(json!({"marks": [mark]})).unwrap().len(), 1);
    for bad in [
        json!({"marks": []}),
        json!({"marks": [{"id": id}]}),
        json!({"marks": [{"id": "short", "revision": "r"}]}),
        json!({"month": "202612", "device": "watch"}),
    ] {
        assert!(read(bad).is_err());
    }
    assert!(read(json!({"marks": vec![mark; 21]})).is_err());
}

// The size of a real queue: about 35 groups and 7,500 rows.
#[test]
fn every_mark_of_a_large_group_is_in_one_batch() {
    let mut bed = Bed::new();
    for month in 0..7 {
        for device in ["phone", "watch", "desk", "_default", "pendant"] {
            for index in 0..214 {
                let day = format!("2026{:02}{:02}", month + 1, index % 28 + 1);
                bed.policy(
                    (&day, device, &format!("{index:06}_60")),
                    &["a.flac"],
                    1_000,
                );
            }
        }
    }
    bed.save();
    let page = bed.list(0, "202601", "watch");
    let groups = page["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 35);
    assert!(groups.iter().all(|group| group["originals"] == 214));
    for (month, device) in [("202601", "_default"), ("202607", "watch")] {
        let set = bed.set(month, device);
        let ids = set["batches"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(agreed)
            .map(|(id, _)| id.as_str().to_owned())
            .collect::<Vec<_>>();
        let expected = bed
            .marks
            .iter()
            .filter(|mark| super::holds(month, device, mark))
            .map(|mark| mark.id.as_str().to_owned())
            .collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), expected.len(), "each once");
        assert_eq!(ids.into_iter().collect::<BTreeSet<_>>(), expected);
        assert_eq!(set["to_trash"], json!({"count": 214, "bytes": 214_000}));
        assert_eq!(set["permanent"]["count"], 0);
    }
}

/// Every row the page shows, following it from its first page to its last.
fn followed(bed: &Bed, total: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let mut offset = 0;
    loop {
        let page = bed.list(offset, "202612", "watch");
        assert_eq!(page["state"], "list.ready");
        assert_eq!(page["total_rows"], total);
        assert!(page["review_context"].is_string());
        for row in page["removals"].as_array().unwrap() {
            rows.push(row["dir"].as_str().unwrap().to_owned());
        }
        match page["next_offset"].as_u64() {
            Some(next) => offset = usize::try_from(next).unwrap(),
            None => return rows,
        }
    }
}

#[test]
fn an_offer_from_another_place_never_hides_a_row() {
    // The list is newest first, so a lower time is a later page. With 25 rows
    // the offer would be first, in the middle, or past the first page; with 20
    // it would be alone on the second.
    for (rows, at) in [
        (25, "235900_60"),
        (25, "110012_60"),
        (25, "000000_60"),
        (20, "000000_60"),
    ] {
        for failed in [false, true] {
            let mut bed = Bed::new();
            let mut own = (0..rows)
                .map(|index| format!("{}_60", 110_000 + index))
                .filter(|dir| dir != at)
                .collect::<Vec<_>>();
            for dir in &own {
                bed.policy(("20261201", "watch", dir), &["a.flac"], 1);
            }
            bed.backup(("20261201", "watch", at), &["a.flac"], 1, 'b');
            bed.move_last();
            if failed {
                bed.fail_last();
            }
            bed.save();
            let register = bed.dir.path().join("health/retention-marks.json");
            let before = fs::read(&register).unwrap();
            own.reverse();
            assert_eq!(
                followed(&bed, own.len()),
                own,
                "{rows} rows, {at}, {failed}"
            );
            assert_eq!(originals_total(bed.dir.path()), json!(own.len()));
            let set = bed.set("202612", "watch");
            assert_eq!(set["to_trash"]["count"], own.len());
            assert_eq!(set["left_out"], json!([]));
            assert_eq!(set["failed"], 0);
            assert_eq!(fs::read(&register).unwrap(), before);
        }
    }
}

#[test]
fn only_offers_from_another_place_leave_nothing_to_decide() {
    let mut bed = Bed::new();
    bed.backup(("20261201", "watch", "110000_60"), &["a.flac"], 1, 'b');
    bed.move_last();
    bed.save();
    let page = bed.list(0, "202612", "watch");
    assert_eq!(page["state"], "list.empty");
    assert_eq!(page["groups"], json!([]));
    assert_eq!(originals_total(bed.dir.path()), json!(0));
}

#[test]
fn an_offer_from_another_place_changes_nothing_the_owner_agrees_to() {
    let at = ("20261201", "watch", "110000_60");
    let mut bed = Bed::new();
    // Both name the same file: it is counted, and goes, as the policy row says.
    bed.policy(at, &["a.flac"], 5);
    bed.backup(at, &["a.flac"], 5, 'b');
    bed.move_last();
    // This journal's own offer for another recording is still answered.
    bed.backup(("20261201", "watch", "120000_60"), &["a.flac"], 7, 'b');
    bed.save();
    let set = bed.set("202612", "watch");
    assert_eq!(set["to_trash"], json!({"count": 1, "bytes": 5}));
    assert_eq!(set["permanent"]["count"], 1);
    assert_eq!(set["left_out"], json!([]));
    let batches = set["batches"].as_array().unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(dirs(&batches[0]), ["120000_60", "110000_60"]);
    let review = review_batch(bed.dir.path(), &agreed(&batches[0])).unwrap();
    assert_eq!(review["state"], "review.ready");
}

const SELECTION: &str = "/app/home/api/removals/selection";

async fn ask(router: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

async fn send(router: &Router, path: &str, body: &Value) -> (StatusCode, Value) {
    let request = Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    ask(router, request).await
}

impl Bed {
    /// The routes the page talks to, over what is saved.
    fn router(&self) -> Router {
        crate::routes_with_backup_deps(
            solstone_core_backup_web::BackupWebDeps::new(self.dir.path().to_path_buf()),
            crate::Clock::fixed("2026-12-24T12:00:00Z".parse().unwrap()),
            |_| false,
        )
    }

    /// What the page sends for some of its rows: the context of the whole list,
    /// as the list gave it, and the ids of those rows.
    fn ticked(&self, context: &Value, rows: &[usize]) -> Value {
        let ids = rows.iter().map(|row| &self.marks[*row].id);
        json!({"review_context": context, "mark_ids": ids.collect::<Vec<_>>()})
    }
}

async fn listed_context(router: &Router) -> Value {
    let request = Request::get("/app/home/api/removals?offset=0")
        .body(Body::empty())
        .unwrap();
    let (_, list) = ask(router, request).await;
    assert_eq!(list["state"], "list.ready");
    list["review_context"].clone()
}

#[tokio::test]
async fn ticked_rows_are_counted_by_where_deleting_just_those_puts_each_file() {
    let mut bed = Bed::new();
    let at = ("20261203", "watch", "100000_60");
    bed.policy(at, &["a.flac", "b.flac"], 9);
    bed.backup(at, &["a.flac"], 4, 'b');
    bed.policy(at, &["b.flac", "c.flac"], 9);
    // One file, on the list twice.
    let whole = ("20261203", "watch", "110000_60");
    bed.policy(whole, &["a.flac"], 5);
    bed.backup(whole, &["a.flac"], 5, 'b');
    // Another group: the same name, but not the same file.
    bed.policy(("20261104", "phone", "100000_60"), &["a.flac"], 3);
    bed.save();
    let router = bed.router();
    let context = listed_context(&router).await;
    for (rows, to_trash, permanent) in [
        // The backup row is on the list, and not ticked.
        (&[0][..], 2, 0),
        (&[1], 0, 1),
        (&[0, 1], 1, 1),
        (&[1, 0], 1, 1),
        (&[0, 2], 3, 0),
        (&[0, 1, 2], 2, 1),
        (&[3], 1, 0),
        (&[3, 4], 0, 1),
        (&[0, 1, 5], 2, 1),
        (&[1, 5], 1, 1),
        (&[0, 1, 2, 3, 4, 5], 3, 2),
    ] {
        assert_eq!(
            send(&router, SELECTION, &bed.ticked(&context, rows)).await,
            (
                StatusCode::OK,
                json!({"state": "selection.ready", "to_trash": to_trash, "permanent": permanent})
            ),
            "{rows:?}"
        );
    }
}

#[tokio::test]
async fn a_selection_that_could_not_be_approved_is_not_counted() {
    let mut bed = Bed::new();
    bed.policy(("20261203", "watch", "100000_60"), &["a.flac"], 1);
    bed.policy(("20261203", "watch", "110000_60"), &["a.flac"], 1);
    bed.fail_last();
    bed.save();
    let router = bed.router();
    let context = listed_context(&router).await;
    let good = bed.ticked(&context, &[0]);
    assert_eq!(send(&router, SELECTION, &good).await.0, StatusCode::OK);
    let mut missing = good.clone();
    missing.as_object_mut().unwrap().remove("review_context");
    let mut more = good.clone();
    more["extra"] = json!(true);
    let mut unknown = good.clone();
    unknown["mark_ids"] = json!(["a".repeat(64)]);
    for bad in [
        missing,
        more,
        unknown,
        bed.ticked(&context, &[]),
        bed.ticked(&context, &[0, 0]),
        // A deletion left this one unfinished.
        bed.ticked(&context, &[0, 1]),
    ] {
        assert_eq!(
            send(&router, SELECTION, &bad).await,
            (StatusCode::BAD_REQUEST, json!({"state": "request.invalid"}))
        );
    }
    assert_eq!(
        send(&router, SELECTION, &bed.ticked(&context, &[0; 33])).await,
        (
            StatusCode::PAYLOAD_TOO_LARGE,
            json!({"state": "request.too_large"})
        )
    );
}

// The count and the approval are about the marks the owner was shown. Only the
// approval says whether they are still the ones waiting.
#[tokio::test]
async fn marks_that_changed_are_still_counted_and_then_refused() {
    let mut bed = Bed::new();
    let at = ("20261203", "watch", "100000_60");
    bed.policy(at, &["a.flac", "b.flac"], 9);
    bed.backup(at, &["a.flac"], 4, 'b');
    bed.save();
    let router = bed.router();
    let body = bed.ticked(&listed_context(&router).await, &[0, 1]);
    let checked = || {
        let root = std::sync::Arc::new(JournalRoot::open(bed.dir.path()).unwrap());
        let context: ReviewContext =
            serde_json::from_str(body["review_context"].as_str().unwrap()).unwrap();
        check_review_context(root, &context).map(|_| ())
    };
    assert!(checked().is_ok());

    let mut changed = Bed::new();
    changed.policy(at, &["a.flac", "b.flac"], 9);
    changed.marks[0].marked_at = "2026-12-20T00:00:00Z".into();
    changed.marks.push(bed.marks[1].clone());
    changed.save();
    let register = bed.dir.path().join("health/retention-marks.json");
    let now = fs::read(changed.dir.path().join("health/retention-marks.json")).unwrap();
    fs::write(&register, &now).unwrap();
    assert!(matches!(checked(), Err(ReviewRefusal::Stale { .. })));

    assert_eq!(
        send(&router, SELECTION, &body).await.1,
        json!({"state": "selection.ready", "to_trash": 1, "permanent": 1})
    );
    let (_, approve) = send(&router, "/app/home/api/approve", &body).await;
    assert_eq!(approve["state"], "approve.refused_before_start");
    assert_eq!(fs::read(&register).unwrap(), now);
}
