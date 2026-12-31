// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an owner leaves out of a shared experience stays out, whatever makes the
//! journal write it again.

use super::*;
use solstone_core_facets::{
    CutBy, ExperienceDays, ExperienceLosses, ExperienceRecord,
    cascade_experiences_for_removed_segments, restore_experiences_snapshot,
    scrub_experience_edit_befores,
};

use solstone_core_import::trash_kinds::with_kinds;
use solstone_core_journal_io::durability::{ArtifactId, artifact};
use solstone_core_removals::{Action, Page, Surface, Unit};

const PRIVATE: &str = "PRIVATE clinic";
const PHOTO: &str = "20261120/photos/111500_0";

struct Shared {
    dir: tempfile::TempDir,
    server: MockSpaceServer,
    key: DpopKeyPair,
    link: Link,
    addr: Address,
    coffee: ActivityRef,
    clinic: ActivityRef,
    pharmacy: ActivityRef,
}

fn moment(from: &str, to: &str, words: &str, act: &ActivityRef) -> ExperienceMoment {
    ExperienceMoment {
        id: "m1".into(),
        started_at: format!("2026-11-20 {from}"),
        ended_at: format!("2026-11-20 {to}"),
        summary: words.into(),
        activity_refs: vec![act.clone()],
        segment_refs: vec![],
        media_refs: vec![],
    }
}

fn overview(title: &str, summary: &str, places: &[&str]) -> ComposedExperienceUpdate {
    ComposedExperienceUpdate {
        title: title.into(),
        summary: summary.into(),
        locations: places.iter().map(|place| (*place).to_owned()).collect(),
        entity_refs: vec![],
        moments: vec![],
        started_at: None,
        ended_at: None,
    }
}

impl Shared {
    /// An experience over the clinic and the pharmacy, not written yet.
    fn unwritten() -> Self {
        let (dir, link, _, coffee, clinic, pharmacy) = setup_journal();
        let row = upsert_detected_experience(
            dir.path(),
            "personal",
            "20261120",
            None,
            "Errands",
            None,
            vec![clinic.clone(), pharmacy.clone()],
            "2026-11-20T11:00:00",
            "2026-11-20T13:30:00",
            "2026-11-20T14:00:00Z",
        )
        .unwrap()
        .unwrap();
        Self {
            addr: Address {
                facet: "personal".into(),
                anchor_day: "20261120".into(),
                exp_id: row.id,
            },
            server: MockSpaceServer::new(),
            key: DpopKeyPair::generate().unwrap(),
            dir,
            link,
            coffee,
            clinic,
            pharmacy,
        }
    }

    /// As [`Self::unwritten`], once the journal wrote its two moments.
    fn written() -> Self {
        let shared = Self::unwritten();
        shared.compose(
            overview("Errands", "A day of errands.", &["Pharmacy"]),
            vec![
                moment("11:00", "11:30", PRIVATE, &shared.clinic),
                moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
            ],
            "2026-11-20T14:01:00Z",
        );
        shared
    }

    /// As [`Self::written`], and shared without the clinic.
    fn without_the_clinic() -> Self {
        let shared = Self::written();
        let mut mask = Mask::default();
        mask.moments.insert(shared.id_of(PRIVATE));
        shared.save(mask, Some(shared.row().revision));
        let sent = shared.sent().expect("the first share goes out");
        assert_eq!(sent["moments"].as_array().unwrap().len(), 1);
        assert!(!sent.to_string().contains(PRIVATE));
        shared
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn session(&self) -> Session<'_> {
        Session {
            http: &self.server,
            did: "did:plc:owner",
            pds: "https://owner.test",
            access_token: "tok",
            dpop_key: &self.key,
            now_unix: 100,
            nonce: Default::default(),
        }
    }

    fn row(&self) -> ExperienceRecord {
        get_experience(self.root(), "personal", "20261120", &self.addr.exp_id)
            .unwrap()
            .unwrap()
    }

    fn id_of(&self, words: &str) -> String {
        let row = self.row();
        let mut found = row.moments.iter().filter(|m| m.summary == words);
        found.next().expect("the moment is there").id.clone()
    }

    /// Write over the row, numbering the moments from the start as the composer does.
    fn compose(
        &self,
        mut words: ComposedExperienceUpdate,
        moments: Vec<ExperienceMoment>,
        now: &str,
    ) -> ExperienceRecord {
        words.moments = moments;
        for (at, moment) in words.moments.iter_mut().enumerate() {
            moment.id = format!("m{}", at + 1);
        }
        apply_composed_experience(self.root(), &self.row(), words, now)
            .unwrap()
            .unwrap()
    }

    /// Save what the owner chose, having read every heading as it is now.
    fn save(&self, mask: Mask, revision: Option<u64>) -> Value {
        let shown = headings_now(self.root(), &self.addr);
        self.save_shown(mask, revision, shown).unwrap()
    }

    fn save_shown(
        &self,
        mask: Mask,
        revision: Option<u64>,
        headings: Vec<ShownHeading>,
    ) -> Result<Value, Error> {
        let session = self.session();
        let choice = Selection {
            headings,
            ..full(mask, revision)
        };
        let (root, addr) = (self.root(), self.addr.clone());
        let choice = current(root, &addr, &self.link.id, choice);
        put_with(root, addr, &self.link.id, choice, deliver_for(&session))
    }

    /// What the last send put on the host, if anything was sent.
    fn sent(&self) -> Option<Value> {
        self.server.take_writes().pop().map(|(_, record)| record)
    }

    fn sync(&self) -> Option<Value> {
        sync_all_with(self.root(), &self.session());
        self.sent()
    }

    /// As [`Self::sync`], when the last send didn't get through.
    fn sync_again(&self) -> Option<Value> {
        let mut all = list(self.root()).unwrap();
        all[0].put_pending = true;
        save(self.root(), &all).unwrap();
        self.sync()
    }

    fn pending(&self) -> Value {
        let h = hydrate(self.root(), &self.addr).unwrap();
        let share = list(self.root()).unwrap().remove(0);
        share.view_with(self.root(), h.as_ref())["pending"].take()
    }

    fn change_activities(&self, add: &[&ActivityRef], remove: &[&ActivityRef], now: &str) {
        let each = |acts: &[&ActivityRef]| acts.iter().map(|act| (*act).clone()).collect();
        let change = ExperienceActivitiesMutation {
            add: each(add),
            remove: each(remove),
            note: None,
        };
        mutate_experience_activities(
            self.root(),
            "personal",
            "20261120",
            &self.addr.exp_id,
            change,
            "owner",
            now,
        )
        .unwrap();
    }

    fn edit(&self, patch: ExperienceDirectPatch, now: &str) {
        update_experience_direct(
            self.root(),
            "personal",
            "20261120",
            &self.addr.exp_id,
            patch,
            "owner",
            now,
        )
        .unwrap();
    }

    /// Delete the recording under `act`, which is all it is over. Gives the copy the
    /// trash keeps.
    fn delete(&self, act: &ActivityRef, segment: &str, now: &str) -> ExperienceRecord {
        let of = (
            act.day.clone(),
            act.effective_facet("personal").to_owned(),
            act.stream.clone(),
            act.id.clone(),
        );
        let segments = [("20261120".into(), "watch".into(), segment.into())];
        let mut out = cascade_experiences_for_removed_segments(
            self.root(),
            &segments,
            &[of],
            &[],
            CutBy::Trash(&act.id),
            &mut ExperienceDays::default(),
            now,
        )
        .unwrap();
        out.snapshots.remove(0)
    }

    fn recover(
        &self,
        kept: ExperienceRecord,
        losses: ExperienceLosses,
        act: &ActivityRef,
        now: &str,
    ) {
        let returning = [("20261120".into(), "personal".into(), act.id.clone())];
        restore_experiences_snapshot(
            self.root(),
            &[(kept, losses)],
            &returning.into(),
            &act.id,
            now,
        )
        .unwrap();
    }

    /// Detection finds the coffee was part of it too.
    fn detects_the_coffee(&self, now: &str) {
        upsert_detected_experience(
            self.root(),
            "personal",
            "20261120",
            None,
            "Errands",
            None,
            vec![
                self.coffee.clone(),
                self.clinic.clone(),
                self.pharmacy.clone(),
            ],
            "2026-11-20T09:00:00",
            "2026-11-20T13:30:00",
            now,
        )
        .unwrap()
        .unwrap();
    }

    fn take_out(&self, words: &str, now: &str) {
        let mut moments = self.row().moments;
        moments.retain(|moment| moment.summary != words);
        let patch = ExperienceDirectPatch {
            moments: Some(moments),
            ..Default::default()
        };
        self.edit(patch, now);
    }

    /// Write over the clinic's own title, description or both, as `actor`.
    fn writes_the_clinic(&self, patch: Value, actor: &str) {
        solstone_core_facets::update_activity_record(
            self.root(),
            "personal",
            "20261120",
            &self.clinic.id,
            patch.as_object().unwrap(),
            actor,
            "",
            "2026-11-20T15:00:00Z",
        )
        .unwrap()
        .unwrap();
    }

    fn asks_to_be_written(&self, cause: &str) {
        let asked = owner_ask::AskedExperience {
            facet: self.addr.facet.clone(),
            anchor_day: self.addr.anchor_day.clone(),
            experience_id: self.addr.exp_id.clone(),
        };
        owner_ask::record_experiences(self.root(), "20261120", &[asked], Some(cause), 1).unwrap();
    }

    fn is_written(&self) {
        let asks = owner_ask::read(self.root()).unwrap();
        assert!(!asks.is_empty());
        let asks = artifact(ArtifactId::OwnerAsks).path;
        std::fs::remove_file(self.root().join(asks)).unwrap();
        assert!(owner_ask::read(self.root()).unwrap().is_empty());
    }

    /// The clinic never went out, by its words or anyone else's.
    fn kept_out(sent: Option<&Value>) {
        if let Some(record) = sent {
            let text = record.to_string().to_lowercase();
            assert!(!text.contains("clinic"), "it went out: {text}");
        }
    }
}

fn summaries(record: &Value) -> Vec<&str> {
    let moments = record["moments"].as_array().into_iter().flatten();
    moments.filter_map(|m| m["summary"].as_str()).collect()
}

fn waiting<'a>(pending: &'a Value, part: &str, field: &str) -> Vec<&'a str> {
    let items = pending[part].as_array().into_iter().flatten();
    items.filter_map(|item| item[field].as_str()).collect()
}

#[test]
fn an_activity_the_owner_adds_brings_nothing_back_and_its_words_wait() {
    let shared = Shared::without_the_clinic();
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    let mut coffee = moment("09:00", "09:30", "Morning coffee", &shared.coffee);
    coffee.media_refs = vec![PHOTO.into()];
    let row = shared.compose(
        overview(
            "Coffee, clinic, pharmacy",
            "Coffee, then the clinic.",
            &["Cafe", "Pharmacy"],
        ),
        vec![
            coffee,
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );

    // The activity is the owner's own, so it goes. What was written about it doesn't.
    let sent = shared.sync().expect("the activity goes");
    Shared::kept_out(Some(&sent).filter(|r| r["title"] == "Errands"));
    assert_eq!(sent["title"], "Errands");
    assert_eq!(sent["summary"], "A day of errands.");
    assert_eq!(sent["activities"].as_array().unwrap().len(), 3);
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    assert!(!sent["locations"].to_string().contains("Cafe"));
    assert!(!sent.to_string().contains("media"));

    let pending = shared.pending();
    assert_eq!(pending["title"], "Coffee, clinic, pharmacy");
    assert_eq!(pending["summary"], "Coffee, then the clinic.");
    assert_eq!(pending["places"], json!(["Cafe"]));
    assert_eq!(waiting(&pending, "moments", "summary"), ["Morning coffee"]);
    assert_eq!(waiting(&pending, "media", "media_ref"), [PHOTO]);

    // The owner looks, and takes all of it. The clinic is still out, and they
    // didn't have to say so again.
    let mask = list(shared.root()).unwrap()[0].mask.clone();
    let saved = shared.save(mask, Some(row.revision));
    assert!(saved["pending"].is_null());
    let sent = shared.sent().expect("what was reviewed goes");
    assert_eq!(sent["title"], "Coffee, clinic, pharmacy");
    assert_eq!(summaries(&sent), ["Morning coffee", "Pharmacy stop"]);
    assert!(sent["locations"].to_string().contains("Cafe"));
    assert!(!sent.to_string().contains(PRIVATE));
}

#[test]
fn removing_an_activity_brings_nothing_back() {
    let shared = Shared::written();
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T14:02:00Z");
    shared.compose(
        overview("Errands", "A day of errands.", &[]),
        vec![
            moment("09:00", "09:30", "Morning coffee", &shared.coffee),
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T14:03:00Z",
    );
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    shared.save(mask, Some(shared.row().revision));
    Shared::kept_out(shared.sent().as_ref().map(|r| &r["moments"]));

    shared.change_activities(&[], &[&shared.coffee], "2026-11-20T15:00:00Z");
    shared.compose(
        overview("Clinic and pharmacy", "The clinic, then the pharmacy.", &[]),
        vec![
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    let sent = shared.sync().expect("the removal goes");
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    assert_eq!(sent["title"], "Errands");
    assert_eq!(shared.pending()["title"], "Clinic and pharmacy");
}

#[test]
fn deleting_a_recording_goes_at_once_and_recovering_it_waits() {
    let shared = Shared::written();
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T14:02:00Z");
    let mut coffee = moment("09:00", "09:30", "Morning coffee", &shared.coffee);
    coffee.segment_refs = vec!["20261120/watch/090000_1800".into()];
    shared.compose(
        overview(
            "Coffee and errands",
            "A day of errands.",
            &["Cafe", "Pharmacy"],
        ),
        vec![
            coffee,
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T14:03:00Z",
    );
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    shared.save(mask, Some(shared.row().revision));
    let sent = shared.sent().unwrap();
    assert_eq!(summaries(&sent), ["Morning coffee", "Pharmacy stop"]);

    // The recording under the coffee is deleted, and the journal still has to
    // write the experience again. The other person's copy doesn't wait for that.
    let coffee = &shared.coffee;
    let out = cascade_experiences_for_removed_segments(
        shared.root(),
        &[("20261120".into(), "watch".into(), "090000_1800".into())],
        &[(
            coffee.day.clone(),
            "personal".into(),
            coffee.stream.clone(),
            coffee.id.clone(),
        )],
        &[],
        CutBy::Trash("deleted"),
        &mut ExperienceDays::default(),
        "2026-11-20T15:00:00Z",
    )
    .unwrap();
    assert_eq!(out.snapshots.len(), 1);
    shared.asks_to_be_written("trash:one");
    assert!(
        !list(shared.root()).unwrap()[0]
            .takes_the_next(hydrate(shared.root(), &shared.addr).unwrap().as_ref())
    );
    let sent = shared.sync().expect("the delete goes");
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    assert!(sent.get("summary").is_none());

    let row = shared.compose(
        overview(
            "Pharmacy and a visit",
            "A visit, then the pharmacy.",
            &["Pharmacy"],
        ),
        vec![
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    // The words the recording gave are gone from their copy, and from what the
    // journal keeps to send meanwhile, so an erase has nothing left to find.
    let sent = shared.sync().expect("so do the words about it");
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    assert!(sent["locations"].to_string().contains("Pharmacy"));
    let kept = serde_json::to_string(&row.journal_additions.last().unwrap().prior).unwrap();
    for text in [sent.to_string(), kept] {
        assert!(!text.to_lowercase().contains("coffee"), "{text}");
        assert!(!text.contains("Cafe"), "{text}");
    }
    assert_eq!(shared.pending()["title"], "Pharmacy and a visit");

    // The owner takes that, so the coffee is news to them when it is recovered.
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    shared.save(mask, Some(shared.row().revision));
    shared.sent();
    let returning = [("20261120".into(), "personal".into(), coffee.id.clone())];
    let kept: Vec<_> = out
        .snapshots
        .into_iter()
        .map(|row| {
            let back = ["20261120/watch/090000_1800".to_owned()].into();
            let losses = ExperienceLosses {
                back,
                all_here: true,
                nothing_out: true,
                ..Default::default()
            };
            (row, losses)
        })
        .collect();
    restore_experiences_snapshot(
        shared.root(),
        &kept,
        &returning.into(),
        "deleted",
        "2026-11-20T16:00:00Z",
    )
    .unwrap();
    assert!(shared.row().moments.len() > 2);
    Shared::kept_out(shared.sync().as_ref());
    assert!(waiting(&shared.pending(), "moments", "summary").contains(&"Morning coffee"));

    shared.compose(
        overview("Coffee, clinic, pharmacy", "All three.", &[]),
        vec![
            moment("09:00", "09:30", "Morning coffee", &shared.coffee),
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T16:01:00Z",
    );
    Shared::kept_out(shared.sync().as_ref());
}

#[test]
fn letting_the_journal_write_it_again_brings_nothing_back() {
    let shared = Shared::without_the_clinic();
    let release = ExperienceDirectPatch {
        summary: Some("Just errands.".into()),
        ..Default::default()
    };
    shared.edit(release, "2026-11-20T14:30:00Z");
    assert_eq!(shared.sync().unwrap()["summary"], "Just errands.");
    let release = ExperienceDirectPatch {
        release_holds: vec!["summary".into()],
        ..Default::default()
    };
    shared.edit(release, "2026-11-20T15:00:00Z");
    // This time it splits the pharmacy in two, so every number after it moves.
    shared.compose(
        overview("Errands", "The clinic, then the pharmacy.", &[]),
        vec![
            moment("11:00", "11:10", "Arrived at the clinic", &shared.clinic),
            moment("11:10", "11:30", "Saw the clinic doctor", &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    Shared::kept_out(shared.sync().as_ref());
    assert_eq!(
        shared.pending()["summary"],
        "The clinic, then the pharmacy."
    );
    assert_eq!(
        waiting(&shared.pending(), "moments", "summary"),
        ["Arrived at the clinic", "Saw the clinic doctor"]
    );
}

#[test]
fn what_the_journal_is_still_writing_waits_on_a_new_share() {
    for cause in [owner_ask::DETECT_CAUSE, "owner"] {
        let shared = Shared::unwritten();
        shared.asks_to_be_written(cause);
        shared.save(Mask::default(), Some(shared.row().revision));
        let sent = shared.sent().expect("what the owner saw goes");
        assert!(sent.get("moments").is_none());

        shared.compose(
            overview("Clinic and pharmacy", "The clinic, then the pharmacy.", &[]),
            vec![
                moment("11:00", "11:30", PRIVATE, &shared.clinic),
                moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
            ],
            "2026-11-20T14:01:00Z",
        );
        shared.is_written();
        assert!(shared.sync().is_none());
        let pending = shared.pending();
        assert_eq!(pending["moments"].as_array().unwrap().len(), 2);
        assert_eq!(pending["title"], "Clinic and pharmacy");

        // Once they have looked, a rewrite they set off goes straight away again.
        let saved = shared.save(Mask::default(), Some(shared.row().revision));
        assert!(saved["pending"].is_null());
        assert_eq!(shared.sent().unwrap()["title"], "Clinic and pharmacy");
        shared.compose(
            overview("Two errands", "Both of them.", &[]),
            vec![],
            "2026-11-20T14:05:00Z",
        );
        assert_eq!(shared.sync().unwrap()["title"], "Two errands");
    }
}

#[test]
fn a_share_made_from_an_older_screen_waits_for_what_it_did_not_show() {
    let shared = Shared::unwritten();
    let shown = shared.row().revision;
    shared.compose(
        overview("Clinic and pharmacy", "The clinic, then the pharmacy.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)],
        "2026-11-20T14:01:00Z",
    );
    let saved = shared.save(Mask::default(), Some(shown));
    assert_eq!(saved["pending"]["title"], "Clinic and pharmacy");
    let sent = shared.sent().unwrap();
    assert!(sent.get("moments").is_none());
    assert_eq!(sent["title"], "Errands");
}

#[test]
fn sharing_again_during_a_rewrite_waits_too() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    shared.asks_to_be_written("owner");
    save(shared.root(), &[]).unwrap();
    let shown = shared.row().revision;
    shared.save(Mask::default(), Some(shown));
    shared.sent();
    shared.compose(
        overview("Rewritten", "Rewritten.", &[]),
        vec![moment("09:00", "09:30", "Morning coffee", &shared.coffee)],
        "2026-11-20T15:01:00Z",
    );
    shared.is_written();
    let sent = shared.sync().expect("a place it no longer names goes");
    assert_eq!(sent["title"], "Errands");
    assert_eq!(summaries(&sent), [PRIVATE, "Pharmacy stop"]);
    assert_eq!(shared.pending()["title"], "Rewritten");

    // A sheet that was open all along didn't show it either.
    shared.save(Mask::default(), Some(shown));
    assert!(shared.sent().is_none_or(|sent| sent["title"] == "Errands"));
    assert!(shared.sync().is_none());
    assert_eq!(shared.pending()["title"], "Rewritten");
    // One that did lets it go, and so the next one the owner asks for.
    shared.save(Mask::default(), Some(shared.row().revision));
    assert_eq!(shared.sent().unwrap()["title"], "Rewritten");
    shared.compose(
        overview("Again", "Again.", &[]),
        vec![],
        "2026-11-20T15:05:00Z",
    );
    assert_eq!(shared.sync().unwrap()["title"], "Again");
}

#[test]
fn a_new_picture_waits_even_when_nothing_is_left_out() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    let mut coffee = moment("09:00", "09:30", "Morning coffee", &shared.coffee);
    coffee.media_refs = vec![PHOTO.into()];
    shared.compose(
        overview("Rewritten", "Rewritten.", &[]),
        vec![coffee],
        "2026-11-20T15:01:00Z",
    );
    let sent = shared.sync().unwrap();
    assert_eq!(sent["title"], "Rewritten");
    assert_eq!(summaries(&sent), ["Morning coffee"]);
    assert!(sent["moments"][0].get("media").is_none());
    let pending = shared.pending();
    assert_eq!(waiting(&pending, "media", "media_ref"), [PHOTO]);
    assert!(pending["title"].is_null() && pending["moments"] == json!([]));
}

#[test]
fn a_moment_made_from_the_left_out_one_waits_even_after_the_owner_fixes_a_word() {
    let shared = Shared::without_the_clinic();
    shared.compose(
        overview("Errands", "A day of errands.", &["Pharmacy"]),
        vec![moment(
            "11:00",
            "13:30",
            "PRIVATE clinc, then pharmacy",
            &shared.pharmacy,
        )],
        "2026-11-20T15:01:00Z",
    );
    let mut fixed = shared.row().moments;
    fixed[0].summary = "PRIVATE clinic, then pharmacy".into();
    let own = moment("14:00", "14:10", "Walked home", &shared.pharmacy);
    fixed.push(ExperienceMoment {
        id: "mhand_0".into(),
        ..own
    });
    let patch = ExperienceDirectPatch {
        moments: Some(fixed),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T15:05:00Z");
    let sent = shared.sync().expect("the moment they wrote goes");
    Shared::kept_out(Some(&sent));
    assert!(summaries(&sent).contains(&"Walked home"));
    assert_eq!(
        waiting(&shared.pending(), "moments", "summary"),
        ["PRIVATE clinic, then pharmacy"]
    );
}

#[test]
fn what_the_owner_took_out_while_it_waited_does_not_come_back() {
    let shared = Shared::without_the_clinic();
    let again = |title: &str, places: &[&str], now: &str| {
        shared.compose(
            overview(title, "A day of errands.", places),
            vec![
                moment("11:00", "11:30", PRIVATE, &shared.clinic),
                moment("13:00", "13:30", "Pharmacy stop, by car", &shared.pharmacy),
            ],
            now,
        );
    };
    again("Second", &["Pharmacy"], "2026-11-20T15:00:00Z");
    let mut moments = shared.row().moments;
    moments.retain(|moment| moment.summary == PRIVATE);
    let patch = ExperienceDirectPatch {
        locations: Some(vec![]),
        moments: Some(moments),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T15:01:00Z");
    let sent = shared.sync().expect("what they took out goes");
    assert!(sent.get("moments").is_none() && sent.get("locations").is_none());
    again("Third", &["Pharmacy"], "2026-11-20T15:02:00Z");
    assert!(shared.sync().is_none());
}

#[test]
fn a_rewrite_that_only_takes_away_goes() {
    let shared = Shared::without_the_clinic();
    shared.compose(
        overview("Errands", "A day of errands.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)],
        "2026-11-20T15:01:00Z",
    );
    assert!(shared.pending().is_null());
    let sent = shared.sync().expect("less goes out");
    assert!(sent.get("moments").is_none() && sent.get("locations").is_none());
}

#[test]
fn an_older_choice_from_another_window_holds_what_came_since() {
    let shared = Shared::without_the_clinic();
    let shown = shared.row().revision;
    let mask = list(shared.root()).unwrap()[0].mask.clone();
    let row = shared.compose(
        overview("Second", "The clinic too.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)],
        "2026-11-20T15:01:00Z",
    );
    shared.save(mask.clone(), Some(row.revision));
    assert_eq!(shared.sent().unwrap()["title"], "Second");
    let saved = shared.save(mask, Some(shown));
    assert_eq!(saved["pending"]["title"], "Second");
    assert_eq!(shared.sent().unwrap()["title"], "Errands");
}

/// What 2.0.121 wrote: an experience `shared` without the clinic, its `m1`, and
/// `written_again` after the owner added the coffee, which made the clinic `m2`.
/// `mask` is what the owner left out instead, if not the clinic.
fn left_by_2_0_121(at: &str, mask: Option<Mask>) -> Shared {
    let shared = Shared::unwritten();
    let mut kept: Value = serde_json::from_str(include_str!("by_2_0_121.json")).unwrap();
    if let Some(mask) = mask {
        kept["shares"][0]["mask"] = serde_json::to_value(mask).unwrap();
    }
    assert_eq!(kept[at]["id"], shared.addr.exp_id.as_str());
    assert_eq!(kept["shares"][0]["link_id"], shared.link.id.as_str());
    let row = shared
        .root()
        .join("facets/personal/experiences/20261120.jsonl");
    std::fs::write(row, format!("{}\n", kept[at])).unwrap();
    let sent = shared.root().join("social/sent");
    std::fs::create_dir_all(&sent).unwrap();
    std::fs::write(
        sent.join("experience-shares.json"),
        kept["shares"].to_string(),
    )
    .unwrap();
    shared
}

#[test]
fn a_leave_out_saved_by_an_older_journal_still_holds() {
    // The next rewrite is this journal's: the number stays with the clinic.
    let shared = left_by_2_0_121("shared", None);
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    shared.compose(
        overview("Coffee, clinic, pharmacy", "The clinic too.", &["Clinic"]),
        vec![
            moment("09:00", "09:30", "Morning coffee", &shared.coffee),
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    assert_eq!(shared.id_of(PRIVATE), "m1");
    Shared::kept_out(shared.sync().as_ref());
    assert_eq!(
        waiting(&shared.pending(), "moments", "summary"),
        ["Morning coffee"]
    );

    // It was 2.0.121's: `m1` is the coffee now, and the clinic is `m2`.
    let shared = left_by_2_0_121("written_again", None);
    assert_eq!(shared.id_of(PRIVATE), "m2");
    let sent = shared.sync().expect("the copy is put right");
    Shared::kept_out(Some(&sent));
    assert!(sent.get("moments").is_none() && sent.get("locations").is_none());
    let pending = shared.pending();
    assert_eq!(pending["moments"].as_array().unwrap().len(), 3);
    assert_eq!(pending["title"], "Errands");
    assert_eq!(pending["may_have_gone"], true);

    // They look again, and that is that.
    let mut mask = Mask::default();
    mask.moments.insert("m2".into());
    let saved = shared.save(mask, Some(shared.row().revision));
    assert!(saved["pending"].is_null());
    assert_eq!(
        summaries(&shared.sent().unwrap()),
        ["Morning coffee", "Pharmacy stop"]
    );
}

#[test]
fn what_was_there_before_can_be_erased_and_nothing_unseen_goes() {
    let shared = Shared::without_the_clinic();
    let before = shared.row();
    shared.compose(
        overview(
            "Clinic and pharmacy",
            "The clinic, then the pharmacy.",
            &["Clinic"],
        ),
        vec![
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
            moment("13:40", "13:50", "Back past the clinic", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    assert!(
        scrub_experience_edit_befores(shared.root(), &[before], "2026-11-20T16:00:00Z")
            .1
            .is_empty()
    );
    let last = shared.row().journal_additions.pop().unwrap();
    assert!(last.prior.is_none());
    let sent = shared.sync().expect("only what is known goes");
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    assert!(sent.get("title").is_none() && sent.get("summary").is_none());
    assert!(sent.get("locations").is_none());
    assert_eq!(shared.pending()["title"], "Clinic and pharmacy");
}

#[test]
fn a_change_to_a_photo_or_time_does_not_send_the_words_beside_it() {
    let shared = Shared::without_the_clinic();
    shared.compose(
        overview("Errands", "A day of errands.", &["Pharmacy"]),
        vec![
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment(
                "13:00",
                "13:30",
                "Pharmacy stop after the clinic",
                &shared.pharmacy,
            ),
        ],
        "2026-11-20T15:01:00Z",
    );
    let mut moments = shared.row().moments;
    moments[1].ended_at = "2026-11-20 13:25".into();
    let patch = ExperienceDirectPatch {
        moments: Some(moments),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T15:05:00Z");
    Shared::kept_out(shared.sync().as_ref());
    assert_eq!(
        waiting(&shared.pending(), "moments", "summary"),
        ["Pharmacy stop after the clinic"]
    );
}

#[test]
fn a_moment_the_owner_deleted_is_not_sent_when_the_journal_writes_it_again() {
    let shared = Shared::written();
    let mut moments = shared.row().moments;
    moments.retain(|moment| moment.summary != PRIVATE);
    let patch = ExperienceDirectPatch {
        moments: Some(moments),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T14:10:00Z");
    shared.save(Mask::default(), Some(shared.row().revision));
    assert_eq!(summaries(&shared.sent().unwrap()), ["Pharmacy stop"]);
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    shared.compose(
        overview("Errands", "A day of errands.", &["Pharmacy"]),
        vec![
            moment("09:00", "09:30", "Morning coffee", &shared.coffee),
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
        ],
        "2026-11-20T15:01:00Z",
    );
    assert_eq!(summaries(&shared.sync().unwrap()), ["Pharmacy stop"]);
    assert_eq!(
        waiting(&shared.pending(), "moments", "summary"),
        ["Morning coffee", PRIVATE]
    );
}

#[test]
fn a_picture_of_a_left_out_moment_is_new_wherever_it_turns_up() {
    let shared = Shared::unwritten();
    let mut clinic = moment("11:00", "11:30", PRIVATE, &shared.clinic);
    clinic.media_refs = vec![PHOTO.into()];
    shared.compose(
        overview("Errands", "A day of errands.", &[]),
        vec![
            clinic,
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T14:01:00Z",
    );
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    shared.save(mask, Some(shared.row().revision));
    assert!(!shared.sent().unwrap().to_string().contains("media"));

    let mut pharmacy = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
    pharmacy.media_refs = vec![PHOTO.into()];
    shared.compose(
        overview("Errands", "A day of errands.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic), pharmacy],
        "2026-11-20T15:01:00Z",
    );
    assert!(shared.sync().is_none());
    assert_eq!(waiting(&shared.pending(), "media", "media_ref"), [PHOTO]);

    // A fixed time doesn't take it along, and neither does an erase of what was
    // there before.
    let mut moments = shared.row().moments;
    let at = moments.iter().position(|m| m.summary == "Pharmacy stop");
    moments[at.unwrap()].ended_at = "2026-11-20 13:25".into();
    let patch = ExperienceDirectPatch {
        moments: Some(moments),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T15:05:00Z");
    shared.sync();
    assert_eq!(waiting(&shared.pending(), "media", "media_ref"), [PHOTO]);
    assert!(
        scrub_experience_edit_befores(shared.root(), &[shared.row()], "2026-11-20T15:10:00Z")
            .1
            .is_empty()
    );
    shared.sync();
    assert_eq!(waiting(&shared.pending(), "media", "media_ref"), [PHOTO]);
}

#[test]
fn one_recovered_from_before_the_last_look_waits_whole() {
    let shared = Shared::written();
    let older = shared.row();
    shared.compose(
        overview("Second", "A day of errands.", &["Pharmacy"]),
        vec![
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T14:30:00Z",
    );
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    let reviewed = shared.row().revision;
    shared.save(mask, Some(reviewed));
    shared.sent();

    // Everything it was made from is deleted, and one of them is recovered.
    let day = "facets/personal/experiences/20261120.jsonl";
    std::fs::write(shared.root().join(day), "").unwrap();
    assert!(shared.sync().is_none());
    restore_experiences_snapshot(
        shared.root(),
        &[(older, ExperienceLosses::default())],
        &BTreeSet::new(),
        "deleted",
        "2026-11-20T16:00:00Z",
    )
    .unwrap();
    assert!(shared.row().revision > reviewed);
    assert!(shared.sync().is_none());
    assert_eq!(shared.pending()["moments"].as_array().unwrap().len(), 1);
    shared.compose(
        overview("Third", "The clinic, then the pharmacy.", &[]),
        vec![moment(
            "11:00",
            "13:30",
            "PRIVATE clinic, then pharmacy",
            &shared.clinic,
        )],
        "2026-11-20T16:01:00Z",
    );
    assert!(shared.sync().is_none());
    assert_eq!(shared.pending()["title"], "Third");
}

/// Nothing says what is shared, so any of it may be: what a recovery brings back waits,
/// and the owner's words come back all the same.
#[test]
fn one_recovered_while_its_share_cant_be_read_waits() {
    for live in [false, true] {
        let shared = Shared::written();
        let older = shared.row();
        let mut mask = Mask::default();
        mask.moments.insert(shared.id_of(PRIVATE));
        shared.save(mask, Some(older.revision));
        shared.sent();
        if live {
            shared.delete(&shared.clinic, "110000_1800", "2026-11-20T15:00:00Z");
        } else {
            let day = shared
                .root()
                .join("facets")
                .join("personal")
                .join("experiences");
            std::fs::write(day.join("20261120.jsonl"), "").unwrap();
        }
        shared.sync();
        let shares = shared
            .root()
            .join("social")
            .join("sent")
            .join("experience-shares.json");
        let readable = std::fs::read(&shares).unwrap();
        std::fs::write(&shares, [0xff, 0xfe, 0x00, 0xff]).unwrap();

        let losses = ExperienceLosses::default();
        shared.recover(
            older.clone(),
            losses,
            &shared.clinic,
            "2026-11-20T16:00:00Z",
        );

        assert_eq!(shared.row().moments, older.moments, "{live}");
        std::fs::write(&shares, readable).unwrap();
        let sent = shared.sync();
        Shared::kept_out(sent.as_ref());
        assert!(!shared.pending().is_null(), "{live}");
    }
}

#[test]
fn one_made_again_after_its_share_starts_after_what_was_reviewed() {
    let shared = Shared::without_the_clinic();
    let reviewed = shared.row().revision;
    let day = "facets/personal/experiences/20261120.jsonl";
    std::fs::write(shared.root().join(day), "").unwrap();
    let again = upsert_detected_experience(
        shared.root(),
        "personal",
        "20261120",
        None,
        "Clinic visit",
        None,
        vec![shared.clinic.clone(), shared.pharmacy.clone()],
        "2026-11-20T11:00:00",
        "2026-11-20T13:30:00",
        "2026-11-20T16:00:00Z",
    )
    .unwrap()
    .unwrap();
    assert_eq!(again.id, shared.addr.exp_id);
    assert!(again.revision > reviewed);
    Shared::kept_out(shared.sync().as_ref());
    assert_eq!(shared.pending()["title"], "Clinic visit");
    shared.compose(
        overview("Clinic and pharmacy", "The clinic, then the pharmacy.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)],
        "2026-11-20T16:01:00Z",
    );
    Shared::kept_out(shared.sync().as_ref());
}

#[test]
fn names_wait_for_each_recipient_even_without_an_experience_edit() {
    let shared = Shared::unwritten();
    let root = shared.root();
    let entity = |id: &str, name: &str, kind: &str, alias: &str| {
        let dir = root.join("entities").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let row = json!({"id":id,"name":name,"type":kind,"aka":[alias],
            "label":{"text":"quilting friend","set_by":"owner","at":1}});
        std::fs::write(dir.join("entity.json"), row.to_string()).unwrap();
    };
    entity("sam", "Sam", "Person", "");
    entity("project", "Atlas Project", "Project", "Atlas");
    entity("screen", "Mail", "Tool", "");
    entity("legacy", "Guide", "Book", "");
    entity("place", "Lisbon", "Place", "");
    entity("shop", "Cedar", "Company", "");
    entity("duplicate", "Other", "Tool", "Ｃedar");
    entity("part", "Atl", "Tool", "");
    entity("split", "visit Sam", "Project", "");
    let patch = json!({"description":"Sam read the Guide to Lisbon on Atlas at Cedar.", "active_entities":["Lisbon","Sam","Mail","Guide","ATLAS","Cedar","Atl","visit Sam"],
        "participation":[{"entity_id":"sam","name":"Sam","role":"attendee","source":"audio"}]});
    let update = |id: &str, value: &Value| {
        solstone_core_facets::update_activity_record(
            root,
            "personal",
            "20261120",
            id,
            value.as_object().unwrap(),
            "owner",
            "",
            "2026-11-20T14:00:00Z",
        )
        .unwrap()
        .unwrap();
    };
    update(&shared.clinic.id, &patch);
    solstone_core_facets::hide_detected_name(root, "personal", "Atlas").unwrap();
    assert!(
        !hydrate(root, &shared.addr)
            .unwrap()
            .unwrap()
            .hydrated
            .about
            .iter()
            .any(|p| p.entity_id == "project")
    );
    solstone_core_facets::unhide_detected_name(root, "personal", "Atlas").unwrap();
    let mut words = overview("Errands", "Out.", &[]);
    words.entity_refs = vec!["sam".into()];
    shared.compose(words, vec![], "2026-11-20T14:01:00Z");
    let rev = Some(shared.row().revision);
    let hydrated = || hydrate(root, &shared.addr).unwrap().unwrap();
    let h = hydrated();
    let mut mask = Mask::default();
    mask.activities.insert(shared.clinic.clone());
    assert!(!crate::experience::supported(&h, &mask, "sam"));
    assert!(!crate::experience::supported(&h, &mask, "project"));
    let mut choice = full(Mask::default(), rev);
    choice.headings = headings_now(root, &shared.addr);
    for p in h.hydrated.people.iter().chain(&h.hydrated.about) {
        choice.names.insert(
            p.entity_id.clone(),
            (p.entity_type.clone(), p.name.clone(), true),
        );
    }
    let mut choice = current(root, &shared.addr, &shared.link.id, choice);
    let preview = record(
        root,
        shared.addr.clone(),
        Some(&shared.link.id),
        choice.clone(),
    )
    .unwrap();
    put_with(
        root,
        shared.addr.clone(),
        &shared.link.id,
        choice.clone(),
        deliver_for(&shared.session()),
    )
    .unwrap();
    let sent = shared.sent().unwrap();
    assert_eq!(sent["people"], json!([{"name":"Sam"}]));
    assert!(
        !sent.to_string().contains("quilting"),
        "a label stays in the journal"
    );
    assert_eq!(
        sent["about"],
        json!([{"name":"Guide"},{"name":"Lisbon"},{"name":"Atlas Project"}])
    );
    assert_eq!(preview["about"], sent["about"]);
    assert!(sent.get("locations").is_none());
    assert!(h.experience.locations.is_empty());
    assert!(crate::received::is_valid_experience_record(&sent));
    let mut over = sent.clone();
    over["about"][0]["name"] = json!("a".repeat(120));
    assert!(crate::received::is_valid_experience_record(&over));
    over["about"][0]["name"] = json!("a".repeat(121));
    assert!(!crate::received::is_valid_experience_record(&over));
    // A different recipient, with no name evidence from an older sheet.
    let older = current(root, &shared.addr, "", full(Mask::default(), rev));
    let other = record(root, shared.addr.clone(), None, older).unwrap();
    assert!(other.get("people").is_none() && other.get("about").is_none());
    entity("project", "Renamed", "Project", "Atlas");
    assert_eq!(Some(shared.row().revision), rev);
    let changed = shared.sync_again().unwrap();
    assert_eq!(
        changed["about"],
        json!([{"name":"Guide"},{"name":"Lisbon"}])
    );
    assert_eq!(changed["people"], sent["people"]);
    assert_eq!(shared.pending()["people"][0]["name"], "Renamed");
    let stale = current(root, &shared.addr, &shared.link.id, choice.clone());
    assert_eq!(
        record(root, shared.addr.clone(), Some(&shared.link.id), stale)
            .unwrap_err()
            .0,
        409
    );
    choice.names.get_mut("project").unwrap().1 = "Renamed".into();
    choice.names.remove("place");
    choice.mask.people.insert("place".into());
    choice.names.remove("legacy");
    choice.mask.people.insert("legacy".into());
    let fresh = current(root, &shared.addr, &shared.link.id, choice);
    put_with(
        root,
        shared.addr.clone(),
        &shared.link.id,
        fresh,
        deliver_for(&shared.session()),
    )
    .unwrap();
    assert_eq!(shared.sent().unwrap()["about"], json!([{"name":"Renamed"}]));
    let mut screen = patch.clone();
    screen["participation"][0]["source"] = json!("screen");
    screen["participation"][0]["name"] = json!("Someone Else");
    screen["description"] = json!("Reading.");
    update(&shared.pharmacy.id, &screen);
    assert!(!crate::experience::supported(&hydrated(), &mask, "sam"));
    update(&shared.pharmacy.id, &patch);
    assert!(crate::experience::supported(&hydrated(), &mask, "project"));
    shared.hides(&shared.clinic, true, "2026-11-20T14:03:00Z");
    assert_eq!(
        hydrated().hydrated.name_sources["project"],
        std::slice::from_ref(&shared.pharmacy)
    );
    shared.change_activities(
        &[&shared.coffee],
        &[&shared.pharmacy],
        "2026-11-20T14:04:00Z",
    );
    assert!(hydrated().hydrated.about.is_empty());
    let removed = shared.sync_again().unwrap();
    assert!(removed.get("about").is_none() && removed.get("people").is_none());
}

#[test]
fn a_person_cannot_lose_their_evidence_while_the_sheet_is_open_or_an_addition_waits() {
    let shared = Shared::unwritten();
    let root = shared.root();
    let dir = root.join("entities/sam");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("entity.json"),
        json!({"id":"sam","type":"Person","name":"Sam"}).to_string(),
    )
    .unwrap();
    let support = |a: &ActivityRef| {
        let patch = json!({"participation":[{"entity_id":"sam","name":"Sam","role":"attendee","source":"audio"}]});
        solstone_core_facets::update_activity_record(
            root,
            "personal",
            "20261120",
            &a.id,
            patch.as_object().unwrap(),
            "owner",
            "",
            "2026-11-20T14:00:00Z",
        )
        .unwrap()
        .unwrap();
    };
    support(&shared.clinic);
    let mut words = overview("Errands", "Out.", &[]);
    words.entity_refs = vec!["sam".into()];
    shared.compose(words, vec![], "2026-11-20T14:01:00Z");
    let mut choice = full(Mask::default(), Some(shared.row().revision));
    choice.headings = headings_now(root, &shared.addr);
    choice
        .names
        .insert("sam".into(), ("Person".into(), "Sam".into(), true));
    let save = |choice| {
        put_with(
            root,
            shared.addr.clone(),
            &shared.link.id,
            choice,
            deliver_for(&shared.session()),
        )
    };
    save(current(root, &shared.addr, &shared.link.id, choice.clone())).unwrap();
    assert_eq!(shared.sent().unwrap()["people"][0]["name"], "Sam");
    let stale = current(root, &shared.addr, &shared.link.id, choice);
    shared.change_activities(&[], &[&shared.clinic], "2026-11-20T14:02:00Z");
    assert_eq!(
        record(
            root,
            shared.addr.clone(),
            Some(&shared.link.id),
            stale.clone()
        )
        .unwrap_err()
        .0,
        409
    );
    assert_eq!(save(stale).unwrap_err().0, 409);
    assert!(shared.sync_again().unwrap().get("people").is_none());
    shared.edit(
        ExperienceDirectPatch {
            release_holds: vec!["activities".into()],
            ..Default::default()
        },
        "2026-11-20T14:02:30Z",
    );
    support(&shared.coffee);
    shared.detects_the_coffee("2026-11-20T14:03:00Z");
    assert!(shared.pending().is_object());
    assert!(shared.sync_again().unwrap().get("people").is_none());
}

#[test]
fn one_recipients_review_never_authorizes_another() {
    let shared = Shared::unwritten();
    let root = shared.root();
    let dir = root.join("entities/sam");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str| {
        std::fs::write(
            dir.join("entity.json"),
            json!({"id":"sam","type":"Person","name":name}).to_string(),
        )
        .unwrap()
    };
    write("Sam");
    let mut words = overview("Errands", "Out.", &[]);
    words.entity_refs = vec!["sam".into()];
    shared.compose(words, vec![], "2026-11-20T14:01:00Z");
    let send = |id: &str, name: Option<&str>| {
        let mut choice = full(Mask::default(), Some(shared.row().revision));
        choice.headings = headings_now(root, &shared.addr);
        if let Some(name) = name {
            choice
                .names
                .insert("sam".into(), ("Person".into(), name.into(), false));
        }
        let choice = current(root, &shared.addr, id, choice);
        put_with(
            root,
            shared.addr.clone(),
            id,
            choice,
            deliver_for(&shared.session()),
        )
        .unwrap();
        shared.sent().unwrap()
    };
    assert_eq!(send("link-a", Some("Sam"))["people"][0]["name"], "Sam");
    assert!(send("link-b", None).get("people").is_none());
    write("Sam Green");
    assert_eq!(
        send("link-b", Some("Sam Green"))["people"][0]["name"],
        "Sam Green"
    );
    let mut all = list(root).unwrap();
    for s in &mut all {
        s.put_pending = true;
    }
    save(root, &all).unwrap();
    sync_all_with(root, &shared.session());
    let writes = shared.server.take_writes();
    assert_eq!(writes.len(), 2);
    let h = hydrate(root, &shared.addr).unwrap().unwrap();
    for s in list(root).unwrap() {
        let pending = &s.view_with(root, Some(&h))["pending"];
        let record = &writes
            .iter()
            .find(|(key, _)| (key == &shared.link.space) == (s.link_id == shared.link.id))
            .unwrap()
            .1;
        if s.link_id == "link-a" {
            assert!(record.get("people").is_none());
            assert_eq!(pending["people"][0]["name"], "Sam Green");
        } else {
            assert_eq!(record["people"][0]["name"], "Sam Green");
            assert!(pending.is_null());
        }
    }
}

#[test]
fn a_left_out_person_stays_out_under_the_name_they_are_merged_into() {
    let shared = Shared::unwritten();
    let person = |id: &str, name: &str| {
        let dir = shared.root().join("entities").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let entity = json!({"id": id, "name": name, "type": "Person"});
        std::fs::write(dir.join("entity.json"), entity.to_string()).unwrap();
    };
    person("sam", "Sam");
    let mut words = overview("Errands", "A day of errands.", &[]);
    words.entity_refs = vec!["sam".into()];
    shared.compose(words, vec![], "2026-11-20T14:01:00Z");
    let mut mask = Mask::default();
    mask.people.insert("sam".into());
    shared.save(mask, Some(shared.row().revision));
    assert!(shared.sent().unwrap().get("people").is_none());

    person("samuel", "Samuel Ortiz");
    std::fs::remove_dir_all(shared.root().join("entities/sam")).unwrap();
    std::fs::write(
        shared.root().join("entities/retired.json"),
        json!({"ids": {"sam": {"state": "merged", "dir": "sam", "successor": "samuel"}}})
            .to_string(),
    )
    .unwrap();
    let h = hydrate(shared.root(), &shared.addr).unwrap().unwrap();
    assert_eq!(h.hydrated.people[0].name, "Samuel Ortiz");
    assert!(shared.sync().is_none());
    assert_eq!(list(shared.root()).unwrap()[0].mask.left_out(), 1);
}

#[test]
fn a_recording_deleted_and_recovered_untouched_needs_no_second_look() {
    let shared = Shared::without_the_clinic();
    let pharmacy = &shared.pharmacy;
    let out = cascade_experiences_for_removed_segments(
        shared.root(),
        &[("20261120".into(), "watch".into(), "130000_1800".into())],
        &[(
            pharmacy.day.clone(),
            "personal".into(),
            pharmacy.stream.clone(),
            pharmacy.id.clone(),
        )],
        &[],
        CutBy::Trash("deleted"),
        &mut ExperienceDays::default(),
        "2026-11-20T15:00:00Z",
    )
    .unwrap();
    let sent = shared.sync().expect("the delete goes");
    assert!(sent.get("moments").is_none());
    let losses = ExperienceLosses {
        all_here: true,
        nothing_out: true,
        ..Default::default()
    };
    let kept = out.snapshots.into_iter().map(|row| (row, losses.clone()));
    let returning = [("20261120".into(), "personal".into(), pharmacy.id.clone())];
    restore_experiences_snapshot(
        shared.root(),
        &kept.collect::<Vec<_>>(),
        &returning.into(),
        "deleted",
        "2026-11-20T16:00:00Z",
    )
    .unwrap();
    assert_eq!(summaries(&shared.sync().unwrap()), ["Pharmacy stop"]);
    assert!(shared.pending().is_null());
}

#[test]
fn words_an_older_journal_sent_unseen_are_taken_back_whatever_was_left_out() {
    let mut place = Mask::default();
    place.places.insert("Clinic".into());
    let mut person = Mask::default();
    person.people.insert("sam".into());
    for mask in [place, person] {
        let shared = left_by_2_0_121("written_again", Some(mask));
        let sent = shared.sync().expect("the copy is put right");
        assert!(sent.get("moments").is_none() && sent.get("summary").is_none());
        assert_eq!(shared.pending()["may_have_gone"], true);
    }

    // With nothing left out there is nothing to take back.
    let shared = left_by_2_0_121("written_again", Some(Mask::default()));
    assert_eq!(summaries(&shared.sync().unwrap()).len(), 3);
    assert!(shared.pending().is_null());
}

#[test]
fn a_moment_the_owner_deleted_stays_out_once_that_edit_is_erased() {
    let shared = Shared::written();
    shared.take_out(PRIVATE, "2026-11-20T14:10:00Z");
    // As an older journal left it: only the edit says so.
    let mut row = serde_json::to_value(shared.row()).unwrap();
    let marks = row["owner_edit_revisions"].as_object_mut().unwrap();
    assert!(marks.remove("moment_taken_out").is_some());
    let day = shared
        .root()
        .join("facets/personal/experiences/20261120.jsonl");
    std::fs::write(day, format!("{row}\n")).unwrap();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    assert!(
        scrub_experience_edit_befores(shared.root(), &[shared.row()], "2026-11-20T14:30:00Z")
            .1
            .is_empty()
    );
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    shared.compose(
        overview("Clinic and pharmacy", "The clinic, then the pharmacy.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)],
        "2026-11-20T15:01:00Z",
    );
    Shared::kept_out(shared.sync().as_ref());
    assert!(
        scrub_experience_edit_befores(shared.root(), &[shared.row()], "2026-11-20T15:30:00Z")
            .1
            .is_empty()
    );
    let edits = serde_json::to_string(&shared.row().edits).unwrap();
    assert!(!edits.contains("before"), "the edit no longer says so");
    Shared::kept_out(shared.sync().as_ref());
    assert_eq!(waiting(&shared.pending(), "moments", "summary"), [PRIVATE]);
}

#[test]
fn taking_a_moment_out_takes_nothing_else_back() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    shared.compose(
        overview("Coffee and errands", "Coffee, then errands.", &[]),
        vec![
            moment("09:00", "09:30", "Morning coffee", &shared.coffee),
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    assert_eq!(shared.sync().unwrap()["title"], "Coffee and errands");
    shared.take_out(PRIVATE, "2026-11-20T15:10:00Z");
    let sent = shared.sync().expect("the moment is taken out of the copy");
    assert_eq!(sent["title"], "Coffee and errands");
    assert_eq!(summaries(&sent), ["Morning coffee", "Pharmacy stop"]);
    assert!(shared.pending().is_null());
}

#[test]
fn fixing_a_word_in_a_moment_an_older_journal_numbered_again_does_not_send_it() {
    let shared = left_by_2_0_121("written_again", None);
    shared.sync();
    let mut moments = shared.row().moments;
    let at = moments.iter().position(|m| m.summary == PRIVATE).unwrap();
    moments[at].summary = "PRIVATE clinic, fixed".into();
    let patch = ExperienceDirectPatch {
        moments: Some(moments),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T16:00:00Z");
    Shared::kept_out(shared.sync().as_ref());
    assert!(waiting(&shared.pending(), "moments", "summary").contains(&"PRIVATE clinic, fixed"));
}

#[test]
fn an_older_share_is_only_taken_back_for_what_an_older_journal_sent() {
    let shared = left_by_2_0_121("shared", None);
    shared.sync();
    // Neither of these leaves an edit to tell it by.
    shared.detects_the_coffee("2026-11-20T15:00:00Z");
    let sent = shared.sync();
    assert!(sent.is_none_or(|sent| summaries(&sent) == ["Pharmacy stop"]));
    shared.delete(&shared.coffee, "090000_1800", "2026-11-20T15:10:00Z");
    let sent = shared.sync();
    assert!(sent.is_none_or(|sent| summaries(&sent) == ["Pharmacy stop"]));
    // The title goes with a delete, as it can tell what was deleted.
    let pending = shared.pending();
    assert_eq!(pending["may_have_gone"], false);
    assert!(pending["moments"].as_array().unwrap().is_empty());
}

#[test]
fn a_recording_deleted_before_the_share_was_made_waits_when_it_comes_back_alone() {
    let shared = Shared::written();
    let kept = shared.delete(&shared.clinic, "110000_1800", "2026-11-20T14:10:00Z");
    let mut mask = Mask::default();
    mask.places.insert("Pharmacy".into());
    shared.save(mask, Some(shared.row().revision));
    let sent = shared.sent().unwrap();
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    let day = shared
        .root()
        .join("facets/personal/experiences/20261120.jsonl");
    shared.delete(&shared.pharmacy, "130000_1800", "2026-11-20T14:20:00Z");
    assert!(std::fs::read_to_string(day).unwrap().trim().is_empty());
    shared.sync();

    let losses = ExperienceLosses {
        activities_gone: [shared.pharmacy.clone()].into(),
        had_a_part: true,
        ..Default::default()
    };
    shared.recover(kept, losses, &shared.clinic, "2026-11-20T16:00:00Z");
    assert!(!shared.id_of(PRIVATE).is_empty());
    Shared::kept_out(shared.sync().as_ref());
    assert_eq!(waiting(&shared.pending(), "moments", "summary"), [PRIVATE]);
}

#[test]
fn what_the_journal_added_by_itself_still_waits_when_it_is_recovered() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.detects_the_coffee("2026-11-20T15:00:00Z");
    let both = || {
        vec![
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ]
    };
    let mut all = both();
    all.push(moment("09:00", "09:30", "Morning coffee", &shared.coffee));
    shared.compose(
        overview("Coffee and errands", "Coffee, then errands.", &[]),
        all,
        "2026-11-20T15:01:00Z",
    );
    let kept = shared.delete(&shared.coffee, "090000_1800", "2026-11-20T15:10:00Z");
    shared.compose(
        overview("Errands", "A day of errands.", &[]),
        both(),
        "2026-11-20T15:11:00Z",
    );
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    let losses = ExperienceLosses {
        all_here: true,
        nothing_out: true,
        ..Default::default()
    };
    shared.recover(kept, losses, &shared.coffee, "2026-11-20T16:00:00Z");
    let sent = shared.sync();
    assert!(sent.is_none_or(|sent| !sent.to_string().to_lowercase().contains("coffee")));
    assert_eq!(
        waiting(&shared.pending(), "moments", "summary"),
        ["Morning coffee"]
    );
}

#[test]
fn the_first_words_wait_on_a_share_made_before_them() {
    // Nothing says the journal is writing it: the last try had failed.
    let shared = Shared::unwritten();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.compose(
        overview("Clinic and pharmacy", "The clinic, then the pharmacy.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)],
        "2026-11-20T14:01:00Z",
    );
    assert!(shared.sync().is_none());
    assert_eq!(waiting(&shared.pending(), "moments", "summary"), [PRIVATE]);
}

#[test]
fn sharing_again_after_an_unshare_gets_through_is_a_new_share() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    let mut all = list(shared.root()).unwrap();
    all[0].remove = true;
    save(shared.root(), &all).unwrap();
    assert!(shared.sync().is_none());
    assert!(list(shared.root()).unwrap().is_empty());
    shared.asks_to_be_written("owner_release_hold");
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.compose(
        overview("Clinic and pharmacy", "The clinic, then the pharmacy.", &[]),
        vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)],
        "2026-11-20T15:01:00Z",
    );
    shared.is_written();
    shared.sync();
    assert_eq!(shared.pending()["title"], "Clinic and pharmacy");
}

#[test]
fn a_photo_in_a_moment_that_stays_out_holds_nothing_up() {
    let shared = Shared::unwritten();
    let clinic = || {
        let mut clinic = moment("11:00", "11:30", PRIVATE, &shared.clinic);
        clinic.media_refs = vec![PHOTO.into()];
        clinic
    };
    let pharmacy = || moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
    shared.compose(
        overview("Errands", "A day of errands.", &["Pharmacy", "Park"]),
        vec![clinic(), pharmacy()],
        "2026-11-20T14:01:00Z",
    );
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    shared.save(mask, Some(shared.row().revision));
    shared.sent();
    shared.compose(
        overview("Errands", "A day of errands.", &["Pharmacy"]),
        vec![clinic(), pharmacy()],
        "2026-11-20T15:01:00Z",
    );
    let sent = shared.sync().expect("a place it no longer names goes");
    assert!(!sent["locations"].to_string().contains("Park"));
    assert!(shared.pending().is_null());
}

#[test]
fn a_recording_recovered_into_what_an_older_journal_wrote_waits() {
    let shared = left_by_2_0_121("shared", Some(Mask::default()));
    let kept = shared.delete(&shared.clinic, "110000_1800", "2026-11-20T14:10:00Z");
    shared.compose(
        overview("Pharmacy", "A stop at the pharmacy.", &[]),
        vec![moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy)],
        "2026-11-20T14:11:00Z",
    );
    shared.save(Mask::default(), Some(shared.row().revision));
    Shared::kept_out(shared.sent().as_ref());
    let losses = ExperienceLosses {
        all_here: true,
        nothing_out: true,
        ..Default::default()
    };
    shared.recover(kept, losses, &shared.clinic, "2026-11-20T16:00:00Z");
    assert!(!shared.id_of(PRIVATE).is_empty());
    Shared::kept_out(shared.sync().as_ref());
    assert_eq!(waiting(&shared.pending(), "moments", "summary"), [PRIVATE]);
}

#[test]
fn a_shared_photo_that_moved_is_not_taken_back_once_an_erase_forgets_where_it_was() {
    let shared = Shared::unwritten();
    let with_photo = |mut moment: ExperienceMoment| {
        moment.media_refs = vec![PHOTO.into()];
        moment
    };
    let pharmacy = || moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
    let words = || overview("Errands", "A day of errands.", &[]);
    let clinic = moment("11:00", "11:30", "At the clinic", &shared.clinic);
    shared.compose(
        words(),
        vec![with_photo(clinic.clone()), pharmacy()],
        "2026-11-20T14:01:00Z",
    );
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.compose(
        words(),
        vec![clinic, with_photo(pharmacy())],
        "2026-11-20T15:01:00Z",
    );
    shared.sync();
    assert!(shared.pending().is_null());
    assert!(
        scrub_experience_edit_befores(shared.root(), &[shared.row()], "2026-11-20T15:30:00Z")
            .1
            .is_empty()
    );
    shared.sync();
    assert!(shared.pending().is_null());
}

#[test]
fn an_older_share_is_not_taken_back_for_what_detection_found() {
    let shared = left_by_2_0_121("shared", None);
    // Two changes, and only the second leaves an edit. The one before that is from
    // when the owner chose.
    shared.detects_the_coffee("2026-11-20T15:00:00Z");
    shared.compose(
        overview("Coffee and errands", "Coffee, then errands.", &[]),
        vec![
            moment("09:00", "09:30", "Morning coffee", &shared.coffee),
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    let sent = shared.sync();
    assert!(sent.is_none_or(|sent| summaries(&sent) == ["Pharmacy stop"]));
    let pending = shared.pending();
    assert_eq!(pending["may_have_gone"], false);
    assert_eq!(waiting(&pending, "moments", "summary"), ["Morning coffee"]);
}

#[test]
fn a_new_share_does_not_say_an_older_journal_sent_some_of_it() {
    let shared = left_by_2_0_121("written_again", None);
    save(shared.root(), &[]).unwrap();
    let behind = shared.row().revision - 1;
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    shared.save(mask, Some(behind));
    shared.sync();
    assert_ne!(shared.pending()["may_have_gone"], true);
}

/// The headings that went, with nothing for an activity that went without one.
fn headings(record: &Value) -> Vec<&str> {
    let activities = record["activities"].as_array().unwrap().iter();
    activities
        .map(|a| a["title"].as_str().unwrap_or_default())
        .collect()
}

/// A share that leaves out a place, and so has something to give away.
fn without_a_place() -> Mask {
    let mut mask = Mask::default();
    mask.places.insert("Pharmacy".into());
    mask
}

const HEADING: &str = "Met Tybalt at the clinic";

#[test]
fn a_heading_the_journal_writes_again_waits_and_the_owners_goes() {
    let shared = Shared::written();
    shared.save(without_a_place(), Some(shared.row().revision));
    let sent = shared.sent().unwrap();
    assert!(headings(&sent).iter().all(|heading| !heading.is_empty()));

    let again = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(again, "story");
    let sent = shared.sync().expect("the old heading comes out");
    assert!(!sent.to_string().contains("Tybalt"));
    assert_eq!(headings(&sent)[0], "");
    let pending = shared.pending();
    assert_eq!(waiting(&pending, "headings", "title"), [HEADING]);
    assert!(waiting(&pending, "activities", "title").is_empty());
    assert_eq!(pending["may_have_gone"], false);

    // A page that doesn't say it was shown doesn't let it go.
    shared
        .save_shown(without_a_place(), Some(shared.row().revision), Vec::new())
        .unwrap();
    assert!(waiting(&shared.pending(), "headings", "title").contains(&HEADING));
    shared.save(without_a_place(), Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap())[0], HEADING);
    assert!(shared.pending().is_null());

    shared.writes_the_clinic(json!({"title": "Checkup"}), "owner:update");
    assert_eq!(headings(&shared.sync().unwrap())[0], "Checkup");
    assert!(shared.pending().is_null());
}

/// Nothing of the day can be read, and then all of it but a line in between.
fn reads_again_but_for_a_line(shared: &Shared) -> Value {
    let day = shared
        .root()
        .join("facets/personal/activities/20261120.jsonl");
    let whole = std::fs::read(&day).unwrap();
    std::fs::remove_file(&day).unwrap();
    std::fs::create_dir(&day).unwrap();
    shared.sync();
    assert!(
        headings_now(shared.root(), &shared.addr)
            .iter()
            .all(|heading| heading.title.is_empty())
    );

    let mut lines: Vec<&[u8]> = whole.split_inclusive(|byte| *byte == b'\n').collect();
    assert_eq!(lines.len(), 3);
    lines.insert(1, b"\xff\xfe not text\n");
    std::fs::remove_dir(&day).unwrap();
    std::fs::write(&day, lines.concat()).unwrap();
    shared.sync().expect("it goes out again")
}

#[test]
fn a_left_out_activity_stays_out_once_its_day_reads_again() {
    let shared = Shared::written();
    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    mask.activities.insert(shared.clinic.clone());
    shared.save(mask, Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap()), ["Pharmacy stop"]);

    let sent = reads_again_but_for_a_line(&shared);
    assert_eq!(headings(&sent), ["Pharmacy stop"]);
    assert!(!sent.to_string().contains("Doctor visit"));
    Shared::kept_out(Some(&sent));
}

#[test]
fn a_heading_nobody_looked_at_waits_once_its_day_reads_again() {
    let shared = Shared::written();
    shared.save(without_a_place(), Some(shared.row().revision));
    shared.sent();
    let again = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(again, "story");

    let sent = reads_again_but_for_a_line(&shared);
    assert_eq!(headings(&sent), ["", "Pharmacy stop"]);
    assert!(!sent.to_string().contains("Tybalt"));
    assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);
}

#[test]
fn a_heading_that_was_not_going_waits_once_only_its_description_changes() {
    // The same line in both isn't sent, as it's the private description.
    for actor in ["owner:update", "activity"] {
        let shared = Shared::written();
        let both = json!({"title": HEADING, "description": HEADING});
        shared.writes_the_clinic(both.clone(), "story");
        shared.save(without_a_place(), Some(shared.row().revision));
        assert_eq!(headings(&shared.sent().unwrap())[0], "");
        shared.writes_the_clinic(both, "story");
        shared.sync();
        assert!(shared.pending().is_null(), "nothing new would go");

        shared.writes_the_clinic(json!({"description": "A checkup"}), actor);
        let sent = shared.sync();
        assert!(sent.is_none_or(|sent| !sent.to_string().contains("Tybalt")));
        assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);
    }
}

#[test]
fn a_new_heading_goes_at_once_when_nothing_is_left_out() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    let again = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(again, "story");
    assert_eq!(headings(&shared.sync().unwrap())[0], HEADING);
    assert!(shared.pending().is_null());
}

#[test]
fn the_headings_an_older_journal_sent_come_out_until_the_owner_looks() {
    let shared = left_by_2_0_121("shared", Some(without_a_place()));
    let mut all = list(shared.root()).unwrap();
    all[0].tier = "full".into();
    save(shared.root(), &all).unwrap();
    shared.writes_the_clinic(json!({"title": "Checkup"}), "owner:update");
    let sent = shared.sync().unwrap();
    // The owner's too: it could be one they wrote for an activity they left out.
    assert_eq!(headings(&sent), ["", ""]);
    let pending = shared.pending();
    assert_eq!(waiting(&pending, "headings", "title").len(), 2);
    assert_eq!(pending["may_have_gone"], true);
    shared.save(without_a_place(), Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap())[0], "Checkup");
    assert!(shared.pending().is_null());
}

#[test]
fn a_heading_written_while_the_sheet_was_open_is_not_taken_for_one_it_showed() {
    let shared = Shared::written();
    let again = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(again, "story");
    let shown = |title: &str| {
        let (activity, title) = (shared.clinic.clone(), title.into());
        let headings = vec![ShownHeading { activity, title }];
        shared.save_shown(without_a_place(), Some(shared.row().revision), headings)
    };
    assert_eq!(shown("Doctor visit").unwrap_err().0, 409);
    assert!(shared.sent().is_none());
    shown(HEADING).unwrap();
    assert_eq!(headings(&shared.sent().unwrap())[0], HEADING);
}

#[test]
fn the_title_of_an_activity_this_one_took_in_waits() {
    let shared = Shared::written();
    shared.save(without_a_place(), Some(shared.row().revision));
    shared.sent();
    // The owner wrote it for the other one, which they may have left out.
    let title = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(title, "owner:update");
    let day = shared
        .root()
        .join("facets/personal/activities/20261120.jsonl");
    let rows = std::fs::read_to_string(&day).unwrap();
    let carried = rows.lines().map(|line| {
        let mut row: Value = serde_json::from_str(line).unwrap();
        if row["id"] == shared.clinic.id.as_str() {
            let edits = row["edits"].as_array_mut().unwrap();
            edits.last_mut().unwrap()["carried_from"] = "met_tybalt".into();
        }
        format!("{row}\n")
    });
    std::fs::write(&day, carried.collect::<String>()).unwrap();
    assert_eq!(headings(&shared.sync().unwrap())[0], "");
    assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);
    shared.save(without_a_place(), Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap())[0], HEADING);
}

#[test]
fn a_title_the_owner_puts_back_by_undoing_theirs_waits() {
    let shared = Shared::written();
    let journals = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(journals, "story");
    shared.writes_the_clinic(json!({"title": "Checkup"}), "owner:update");
    shared.save(without_a_place(), Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap())[0], "Checkup");
    let (root, id) = (shared.root(), &shared.clinic.id);
    let row = solstone_core_facets::get_activity_record(root, "personal", "20261120", id)
        .unwrap()
        .unwrap();
    let last = row["edits"].as_array().unwrap().len() - 1;
    let (made, undone) = ("2026-11-20T15:00:00Z", "2026-11-20T16:00:00Z");
    let by = "owner:update";
    solstone_core_facets::remove_activity_edit(
        root, "personal", "20261120", id, last, made, by, undone,
    )
    .unwrap()
    .unwrap();
    assert_eq!(headings(&shared.sync().unwrap())[0], "");
    assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);
}

#[test]
fn a_new_heading_waits_on_a_share_made_while_the_journal_was_writing() {
    let shared = Shared::written();
    shared.asks_to_be_written("owner");
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent().expect("what was there goes out");
    let again = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(again, "story");
    assert_eq!(headings(&shared.sync().unwrap())[0], "");
    assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);
}

#[test]
fn a_new_heading_waits_once_the_owner_took_a_moment_out() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    let before = shared.sent().unwrap();
    shared.take_out(PRIVATE, "2026-11-20T15:10:00Z");
    let sent = shared.sync().expect("the moment is taken out of the copy");
    assert_eq!(headings(&sent), headings(&before), "those went already");
    let again = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(again, "story");
    let sent = shared.sync().unwrap();
    assert_eq!(headings(&sent), ["", headings(&before)[1]]);
    assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);
}

#[test]
fn a_heading_written_while_a_share_was_being_sent_does_not_go() {
    // The activities are read before a send, and again to work out what waits.
    let as_one = json!({"title": HEADING, "description": HEADING});
    let apart = json!({"title": HEADING, "description": "A checkup"});
    for (first, then) in [(&as_one, &apart), (&apart, &as_one)] {
        let shared = Shared::written();
        shared.save(without_a_place(), Some(shared.row().revision));
        if first == &as_one {
            // They are only read again when something else waits.
            let words = overview("Clinic and pharmacy", "Both.", &["Pharmacy"]);
            shared.compose(words, vec![], "2026-11-20T14:30:00Z");
        }
        shared.writes_the_clinic(first.clone(), "story");
        let h = hydrate(shared.root(), &shared.addr).unwrap().unwrap();
        shared.writes_the_clinic(then.clone(), "story");
        let share = list(shared.root()).unwrap().remove(0);
        let (effective, _) = share.reviewed().split(shared.root(), &h);
        let mut activities = effective.hydrated.activities.iter();
        let clinic = activities.find(|a| a.ref_item.id == shared.clinic.id);
        let clinic = clinic.unwrap();
        assert!(clinic.title.is_empty() || clinic.title == clinic.description);
    }
}

fn place_names(record: &Value) -> Vec<&str> {
    let places = record["locations"].as_array().into_iter().flatten();
    places.filter_map(|place| place["name"].as_str()).collect()
}

#[test]
fn a_share_sends_the_owners_places_after_a_rewrite() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    let garden = ExperienceDirectPatch {
        locations: Some(vec!["Garden".into()]),
        ..Default::default()
    };
    shared.edit(garden, "2026-11-20T15:00:00Z");
    assert_eq!(place_names(&shared.sync().unwrap()), ["Garden"]);
    let words = overview("Errands again", "More errands.", &["Pharmacy"]);
    shared.compose(words, vec![], "2026-11-20T15:01:00Z");
    let sent = shared.sync().expect("the rewrite goes");
    assert_eq!(sent["title"], "Errands again");
    assert_eq!(place_names(&sent), ["Garden"]);
}

/// The start of the clinic visit, and of the pharmacy stop after it.
const CLINIC_AT: &str = "2026-11-20T11:00:00Z";
const PHARMACY_AT: &str = "2026-11-20T13:00:00Z";

impl Shared {
    fn hides(&self, act: &ActivityRef, hidden: bool, now: &str) {
        let (root, id) = (self.root(), &act.id);
        solstone_core_facets::set_activity_hidden(
            root, "personal", "20261120", id, hidden, "owner", None, now,
        )
        .unwrap()
        .unwrap();
    }

    fn takes_the_next(&self) -> bool {
        let h = hydrate(self.root(), &self.addr).unwrap();
        list(self.root()).unwrap()[0].takes_the_next(h.as_ref())
    }

    /// The clinic, the pharmacy, and a coffee, shared with the clinic hidden or not.
    fn with_a_coffee(clinic_hidden: bool, mask: Mask) -> Self {
        let shared = Self::written();
        shared.change_activities(&[&shared.coffee], &[], "2026-11-20T14:02:00Z");
        shared.compose(
            overview("Errands", "A day of errands.", &["Pharmacy"]),
            vec![
                moment("09:00", "09:30", "Morning coffee", &shared.coffee),
                moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
            ],
            "2026-11-20T14:03:00Z",
        );
        shared.hides(&shared.clinic, clinic_hidden, "2026-11-20T14:04:00Z");
        shared.save(mask, Some(shared.row().revision));
        let sent = shared.sent().expect("what was there goes out");
        assert_eq!(summaries(&sent), ["Morning coffee", "Pharmacy stop"]);
        shared
    }

    /// The journal writes it from the clinic and the pharmacy.
    fn writes_of_the_clinic(&self, now: &str) {
        let words = overview(
            "Clinic and pharmacy",
            "The clinic, then more.",
            &["Pharmacy"],
        );
        let moments = vec![
            moment("11:00", "11:30", PRIVATE, &self.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &self.pharmacy),
        ];
        self.compose(words, moments, now);
    }

    /// As [`Self::with_a_coffee`], and the coffee's recording is deleted, which has
    /// the journal write the experience again.
    fn rewritten_after_a_delete(clinic_hidden: bool, mask: Mask) -> Self {
        let shared = Self::with_a_coffee(clinic_hidden, mask);
        shared.delete(&shared.coffee, "090000_1800", "2026-11-20T15:00:00Z");
        shared.asks_to_be_written("trash:one");
        let left = [shared.clinic.clone(), shared.pharmacy.clone()];
        assert_eq!(shared.row().activities, left, "hidden is not deleted");
        let sent = shared.sync().expect("the delete goes at once");
        assert_eq!(summaries(&sent), ["Pharmacy stop"]);
        let starts = if clinic_hidden {
            PHARMACY_AT
        } else {
            CLINIC_AT
        };
        assert_eq!(sent["startedAt"], starts);
        // The name they had can tell what was deleted, so it goes too.
        assert_eq!(sent.get("title"), None);

        shared.writes_of_the_clinic("2026-11-20T15:01:00Z");
        shared.is_written();
        shared
    }
}

#[test]
fn words_written_over_a_hidden_activity_wait_whatever_the_share_leaves_out() {
    for mask in [Mask::default(), without_a_place()] {
        for then in ["it stays hidden", "it is shown again", "it is deleted"] {
            let shared = Shared::rewritten_after_a_delete(true, mask.clone());
            assert!(!shared.takes_the_next(), "{then}");
            // Of the places they had, the one it still has is back. The title isn't.
            let sent = shared.sync_again().unwrap();
            assert_eq!(sent.get("title"), None);
            let places = sent["locations"].as_array().map_or(0, Vec::len);
            assert_eq!(places, usize::from(mask == Mask::default()));
            assert_eq!(summaries(&sent), ["Pharmacy stop"]);
            assert_eq!(sent["startedAt"], PHARMACY_AT);
            Shared::kept_out(Some(&sent));
            assert_eq!(waiting(&shared.pending(), "moments", "summary"), [PRIVATE]);

            let of_the_clinic = match then {
                "it is shown again" => {
                    shared.hides(&shared.clinic, false, "2026-11-20T15:02:00Z");
                    &[PRIVATE][..]
                }
                "it is deleted" => {
                    shared.delete(&shared.clinic, "110000_1800", "2026-11-20T15:02:00Z");
                    &[]
                }
                _ => &[PRIVATE],
            };
            let sent = shared.sync();
            let text = sent.map(|record| record.to_string()).unwrap_or_default();
            for words in [PRIVATE, "Clinic and pharmacy", "The clinic"] {
                assert!(!text.contains(words), "{then}: {text}");
            }
            assert!(!shared.takes_the_next(), "{then}");
            let listed = shared.pending();
            assert_eq!(
                waiting(&listed, "moments", "summary"),
                of_the_clinic,
                "{then}"
            );

            // Their own words go at once, and the rest once they looked it over.
            let title = ExperienceDirectPatch {
                title: Some("Out and about".into()),
                ..Default::default()
            };
            shared.edit(title, "2026-11-20T15:03:00Z");
            let sent = shared.sync().expect("the owner's title goes");
            assert_eq!(sent["title"], "Out and about", "{then}");
            assert!(!sent.to_string().contains(PRIVATE), "{then}");
            shared.save(mask.clone(), Some(shared.row().revision));
            shared.sent();
            assert!(shared.pending().is_null(), "{then}");
        }
    }
}

#[test]
fn words_written_over_shown_activities_go_at_once_on_a_whole_share() {
    let shared = Shared::rewritten_after_a_delete(false, Mask::default());
    assert!(shared.takes_the_next());
    let sent = shared.sync().expect("the rewrite goes");
    assert_eq!(sent["title"], "Clinic and pharmacy");
    assert_eq!(summaries(&sent), [PRIVATE, "Pharmacy stop"]);
    assert_eq!(shared.pending(), Value::Null);
}

#[test]
fn a_share_waits_only_for_a_rewrite_it_can_send() {
    for hidden in [false, true] {
        let shared = Shared::written();
        shared.hides(&shared.clinic, hidden, "2026-11-20T14:04:00Z");
        shared.save(Mask::default(), Some(shared.row().revision));
        shared.sent();
        shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
        shared.asks_to_be_written("owner");
        assert_eq!(shared.takes_the_next(), !hidden);
    }
}

#[test]
fn what_the_owner_writes_goes_at_once_while_an_activity_is_hidden() {
    let shared = Shared::rewritten_after_a_delete(true, Mask::default());
    shared.sync();
    let mut moments = shared.row().moments;
    let at = moments.iter().position(|m| m.summary == PRIVATE).unwrap();
    moments[at].summary = "A quiet hour".into();
    let patch = ExperienceDirectPatch {
        locations: Some(vec!["Garden".into(), "Pharmacy".into()]),
        moments: Some(moments),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T15:03:00Z");
    let sent = shared.sync().expect("the owner's words go");
    assert_eq!(place_names(&sent), ["Garden", "Pharmacy"]);
    assert_eq!(summaries(&sent), ["A quiet hour", "Pharmacy stop"]);
    assert!(!sent.to_string().contains("The clinic"), "{sent}");
}

#[test]
fn a_delete_while_words_wait_takes_its_time_out_too() {
    for (clinic_hidden, mask, starts) in [
        (true, Mask::default(), PHARMACY_AT),
        (false, without_a_place(), CLINIC_AT),
    ] {
        let shared = Shared::with_a_coffee(clinic_hidden, mask);
        shared.writes_of_the_clinic("2026-11-20T14:30:00Z");
        Shared::kept_out(shared.sync().as_ref());
        shared.delete(&shared.coffee, "090000_1800", "2026-11-20T15:00:00Z");
        let sent = shared.sync().expect("the delete goes at once");
        assert_eq!(sent["startedAt"], starts);
        assert!(!shared.pending().is_null());
    }
}

#[test]
fn hiding_an_activity_takes_nothing_else_back() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T15:00:00Z");
    shared.compose(
        overview("Coffee and errands", "Coffee, then errands.", &[]),
        vec![
            moment("09:00", "09:30", "Morning coffee", &shared.coffee),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ],
        "2026-11-20T15:01:00Z",
    );
    let before = shared.sync().unwrap();
    assert_eq!(before["title"], "Coffee and errands");
    shared.hides(&shared.clinic, true, "2026-11-20T15:10:00Z");
    let sent = shared
        .sync()
        .expect("the activity is taken out of the copy");
    assert_eq!(sent["title"], before["title"]);
    assert_eq!(sent["summary"], before["summary"]);
    assert_eq!(summaries(&sent), summaries(&before));
    let mut had = headings(&before);
    let clinic = had.iter().position(|heading| *heading == "Doctor visit");
    had.remove(clinic.expect("the clinic's went before"));
    assert_eq!(headings(&sent), had);
    assert!(shared.pending().is_null());
}

#[test]
fn a_heading_written_while_an_activity_is_hidden_waits_until_the_owner_looks() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    let before = shared.sent().unwrap();
    shared.hides(&shared.pharmacy, true, "2026-11-20T15:10:00Z");
    let again = json!({"title": HEADING, "description": "A checkup"});
    shared.writes_the_clinic(again, "story");
    assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);
    assert_eq!(headings(&shared.sync().unwrap()), [""]);

    shared.hides(&shared.pharmacy, false, "2026-11-20T15:20:00Z");
    let sent = shared.sync().expect("the activity goes back");
    assert_eq!(headings(&sent), ["", headings(&before)[1]]);
    assert_eq!(waiting(&shared.pending(), "headings", "title"), [HEADING]);

    shared.save(Mask::default(), Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap())[0], HEADING);
    let later = json!({"title": "A later heading", "description": "A checkup"});
    shared.writes_the_clinic(later, "story");
    assert_eq!(headings(&shared.sync().unwrap())[0], "A later heading");
}

/// Why the sheet had no row for the clinic.
#[derive(Clone, Copy, Debug)]
enum Gone {
    Hidden,
    /// Its whole day can't be read.
    Unread,
    /// Its own line is cut short.
    Damaged,
}

impl Shared {
    /// An experience over the clinic, which is in a facet of its own, and the
    /// pharmacy. The journal wrote it while both could be read.
    fn with_the_clinic_in_health() -> Self {
        let mut shared = Self::unwritten();
        let root = shared.root();
        create_facet(root, "health", "Health", "Health", "#6366f1", "h", None).unwrap();
        let day = solstone_core_facets::load_activity_records(root, "personal", "20261120", true);
        let mut clinic = day.unwrap();
        clinic.retain(|row| row["id"] == shared.clinic.id.as_str());
        let _ = append_activity_record(root, "health", "20261120", clinic.remove(0)).unwrap();
        let in_personal = shared.clinic.clone();
        shared.clinic.facet = Some("health".into());
        shared.change_activities(&[&shared.clinic], &[&in_personal], "2026-11-20T14:00:30Z");
        shared.compose(
            overview("Errands", "A day of errands.", &["Pharmacy"]),
            vec![
                moment("11:00", "11:30", "Out early", &shared.clinic),
                moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
            ],
            "2026-11-20T14:01:00Z",
        );
        shared
    }

    /// As [`Self::with_the_clinic_in_health`], shared when the sheet had no row for
    /// the clinic.
    fn without_a_row_for_the_clinic(gone: Gone, mask: Mask) -> Self {
        let shared = Self::with_the_clinic_in_health();
        shared.loses_the_clinic(gone);
        let saved = shared.save(mask, Some(shared.row().revision));
        assert!(saved["pending"].is_null());
        let sent = shared.sent().expect("the pharmacy goes");
        assert_eq!(headings(&sent), ["Pharmacy stop"]);
        assert_eq!(summaries(&sent), ["Out early", "Pharmacy stop"]);
        assert!(shared.sync().is_none());
        assert!(shared.pending().is_null());
        shared
    }

    fn loses_the_clinic(&self, gone: Gone) {
        let (day, kept) = self.clinic_day();
        match gone {
            Gone::Hidden => self.shows_the_clinic(false),
            Gone::Unread => {
                std::fs::rename(&day, kept).unwrap();
                std::fs::create_dir(&day).unwrap();
            }
            Gone::Damaged => {
                let line = std::fs::read(&day).unwrap();
                std::fs::rename(&day, kept).unwrap();
                std::fs::write(&day, &line[..line.len() / 2]).unwrap();
            }
        }
    }

    fn finds_the_clinic(&self, gone: Gone) {
        let (day, kept) = self.clinic_day();
        match gone {
            Gone::Hidden => self.shows_the_clinic(true),
            Gone::Unread => {
                std::fs::remove_dir(&day).unwrap();
                std::fs::rename(kept, day).unwrap();
            }
            Gone::Damaged => std::fs::rename(kept, day).unwrap(),
        }
    }

    fn clinic_day(&self) -> (std::path::PathBuf, std::path::PathBuf) {
        let day = "facets/health/activities/20261120.jsonl";
        (self.root().join(day), self.root().join("kept.jsonl"))
    }

    fn shows_the_clinic(&self, shown: bool) {
        solstone_core_facets::set_activity_hidden(
            self.root(),
            "health",
            "20261120",
            &self.clinic.id,
            !shown,
            "owner",
            None,
            "2026-11-20T14:30:00Z",
        )
        .unwrap()
        .unwrap();
    }

    /// The owner adds an activity from later that day.
    fn adds_a_walk(&self) -> ActivityRef {
        let mut row = serde_json::Map::new();
        for (field, value) in [
            ("id", json!("act_walk")),
            ("stream", json!("watch")),
            ("activity", json!("social")),
            ("title", json!("A walk")),
            ("description", json!("Details of a walk")),
            ("segments", json!(["150000_1800"])),
        ] {
            row.insert(field.into(), value);
        }
        let _ = append_activity_record(self.root(), "personal", "20261120", row).unwrap();
        let walk = ActivityRef {
            id: "act_walk".into(),
            ..self.pharmacy.clone()
        };
        self.change_activities(&[&walk], &[], "2026-11-20T15:35:00Z");
        walk
    }

    /// Whether the days of these facets can be read.
    fn reads(&self, facets: &[&str], can: bool) {
        for facet in facets {
            let day = self
                .root()
                .join(format!("facets/{facet}/activities/20261120.jsonl"));
            let kept = self.root().join(format!("kept-{facet}.jsonl"));
            if can {
                std::fs::remove_dir(&day).unwrap();
                std::fs::rename(kept, day).unwrap();
            } else {
                std::fs::rename(&day, kept).unwrap();
                std::fs::create_dir(day).unwrap();
            }
        }
    }

    /// Only the clinic waits.
    fn asks_about_the_clinic(&self) {
        let mut pending = self.pending();
        assert_eq!(waiting(&pending, "activities", "title"), ["Doctor visit"]);
        for part in ["since_revision", "may_have_gone", "activities"] {
            pending.as_object_mut().unwrap().remove(part);
        }
        let rest = pending.as_object().unwrap().values();
        for part in rest {
            assert!(part.is_null() || *part == json!([]), "{pending}");
        }
    }

    /// The share as an older journal kept it, which didn't say what had no row.
    fn kept_by_an_older_journal(&self, with_headings: bool) {
        let path = self.root().join("social/sent/experience-shares.json");
        let mut kept: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let share = kept[0].as_object_mut().unwrap();
        assert!(share.remove("unlisted").is_some());
        assert!(share.remove("synced_revision").is_some());
        share.remove("came_back");
        if !with_headings {
            let approved = share["approved"].as_object_mut().unwrap();
            assert!(approved.remove("headings").is_some());
        }
        std::fs::write(path, kept.to_string()).unwrap();
    }
}

#[test]
fn an_activity_the_sheet_had_no_row_for_waits_once_it_can_be_read() {
    for gone in [Gone::Unread, Gone::Damaged, Gone::Hidden] {
        for mask in [Mask::default(), without_a_place()] {
            for goes in [true, false] {
                let shared = Shared::without_a_row_for_the_clinic(gone, mask.clone());
                shared.finds_the_clinic(gone);
                // Not its heading, its times, its recordings, nor a link to it.
                let sent = shared.sync();
                assert!(sent.is_none(), "{gone:?}: {sent:?}");
                shared.asks_about_the_clinic();

                let mut mask = mask.clone();
                if !goes {
                    mask.activities.insert(shared.clinic.clone());
                }
                let saved = shared.save(mask, Some(shared.row().revision));
                assert!(saved["pending"].is_null());
                let sent = shared.sent().or_else(|| shared.sync());
                let sent = sent.map(|sent| headings(&sent).join(", "));
                let both = goes.then(|| "Doctor visit, Pharmacy stop".to_owned());
                assert_eq!(sent, both, "{gone:?}");
                assert!(shared.pending().is_null());
            }
        }
    }
}

#[test]
fn what_the_owner_adds_goes_and_does_not_tell_when_the_one_that_waits_was() {
    for mask in [Mask::default(), without_a_place()] {
        let shared = Shared::with_the_clinic_in_health();
        shared.compose(
            overview("Errands", "A day of errands.", &["Pharmacy"]),
            vec![moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy)],
            "2026-11-20T14:02:00Z",
        );
        shared.loses_the_clinic(Gone::Unread);
        shared.save(mask, Some(shared.row().revision));
        shared.sent().expect("the pharmacy goes");
        shared.finds_the_clinic(Gone::Unread);

        shared.adds_a_walk();
        assert_eq!(shared.row().started_at, "2026-11-20T11:00:00");

        // Its heading is the journal's, and those wait while something does.
        let sent = shared.sync().expect("the walk goes");
        assert_eq!(headings(&sent), ["Pharmacy stop", ""]);
        assert_eq!(sent["activities"][1]["startedAt"], "2026-11-20T15:00:00Z");
        assert_eq!(sent["startedAt"], PHARMACY_AT);
        assert_eq!(sent["endedAt"], "2026-11-20T15:30:00Z");
        let pending = shared.pending();
        assert_eq!(waiting(&pending, "activities", "title"), ["Doctor visit"]);
        assert_eq!(waiting(&pending, "headings", "title"), ["A walk"]);

        // Nor once it's gone again.
        for gone in [Gone::Hidden, Gone::Unread] {
            shared.loses_the_clinic(gone);
            assert!(shared.sync().is_none(), "{gone:?}");
            shared.finds_the_clinic(gone);
            assert!(shared.sync().is_none(), "{gone:?}");
        }
    }
}

#[test]
fn an_activity_that_comes_back_does_not_tell_when_it_was_while_something_else_waits() {
    for mask in [Mask::default(), without_a_place()] {
        let shared = Shared::with_the_clinic_in_health();
        shared.compose(
            overview("Errands", "A day of errands.", &["Pharmacy"]),
            vec![moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy)],
            "2026-11-20T14:02:00Z",
        );
        shared.loses_the_clinic(Gone::Unread);
        shared.save(mask, Some(shared.row().revision));
        shared.sent().expect("the pharmacy goes");
        shared.compose(
            overview("A day out", "Errands, then home.", &["Pharmacy"]),
            vec![moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy)],
            "2026-11-20T15:00:00Z",
        );
        shared.adds_a_walk();
        let sent = shared.sync().expect("the walk goes");
        assert_eq!(sent["startedAt"], PHARMACY_AT);
        assert_eq!(shared.pending()["title"], "A day out");

        shared.finds_the_clinic(Gone::Unread);
        let sent = shared.sync();
        assert!(sent.is_none(), "{sent:?}");
        let pending = shared.pending();
        assert_eq!(waiting(&pending, "activities", "title"), ["Doctor visit"]);
        assert_eq!(pending["title"], "A day out");
    }
}

#[test]
fn a_moment_that_does_not_go_does_not_tell_when_the_activity_that_waits_was() {
    // The moment is left out, or the share sends no moments.
    for tier in ["full", "overview"] {
        let shared = Shared::with_the_clinic_in_health();
        shared.loses_the_clinic(Gone::Unread);
        let walk = shared.adds_a_walk();
        let mut mask = Mask::default();
        if tier == "full" {
            mask.moments.insert(shared.id_of("Out early"));
        }
        let choice = Selection {
            tier: tier.into(),
            headings: headings_now(shared.root(), &shared.addr),
            ..full(mask, Some(shared.row().revision))
        };
        let (root, session) = (shared.root(), shared.session());
        let deliver = deliver_for(&session);
        let choice = current(root, &shared.addr, &shared.link.id, choice);
        put_with(root, shared.addr.clone(), &shared.link.id, choice, deliver).unwrap();
        assert_eq!(shared.sent().unwrap()["startedAt"], PHARMACY_AT, "{tier}");

        shared.finds_the_clinic(Gone::Unread);
        shared.sync();
        shared.change_activities(&[], &[&walk], "2026-11-20T15:40:00Z");
        assert_eq!(shared.row().started_at, "2026-11-20T11:00:00");
        let sent = shared.sync().expect("the walk is taken out");
        assert_eq!(sent["startedAt"], PHARMACY_AT, "{tier}");
        assert_eq!(sent["endedAt"], "2026-11-20T13:30:00Z", "{tier}");
    }
}

#[test]
fn an_activity_left_out_before_it_was_gone_does_not_tell_when_it_was() {
    let shared = Shared::with_the_clinic_in_health();
    shared.compose(
        overview("Errands", "A day of errands.", &["Pharmacy"]),
        vec![moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy)],
        "2026-11-20T14:02:00Z",
    );
    let mut mask = Mask::default();
    mask.activities.insert(shared.clinic.clone());
    shared.save(mask.clone(), Some(shared.row().revision));
    shared.sent().expect("the pharmacy goes");
    shared.loses_the_clinic(Gone::Unread);
    shared.adds_a_walk();
    shared.save(mask, Some(shared.row().revision));
    assert_eq!(shared.sent().unwrap()["startedAt"], PHARMACY_AT);

    shared.finds_the_clinic(Gone::Unread);
    shared.sync();
    let patch = ExperienceDirectPatch {
        title: Some("Out and about".into()),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T15:40:00Z");
    let sent = shared.sync().expect("the owner's title goes");
    assert_eq!(sent["title"], "Out and about");
    assert_eq!(sent["startedAt"], PHARMACY_AT);
    assert!(shared.pending().is_null());
}

#[test]
fn a_share_goes_again_when_its_times_were_worked_out_while_a_day_could_not_be_read() {
    // The experience's times are then the hidden activity's alone, or none at all.
    for unread in [&["personal"][..], &["personal", "health"]] {
        let shared = Shared::with_the_clinic_in_health();
        let walk = shared.adds_a_walk();
        shared.compose(
            overview("Errands", "A day of errands.", &["Pharmacy"]),
            vec![moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy)],
            "2026-11-20T15:36:00Z",
        );
        shared.loses_the_clinic(Gone::Hidden);
        shared.save(Mask::default(), Some(shared.row().revision));
        shared.sent().expect("the pharmacy and the walk go");
        assert!(shared.sync().is_none());

        shared.reads(unread, false);
        shared.change_activities(&[], &[&walk], "2026-11-20T15:40:00Z");
        shared.sync();
        shared.reads(unread, true);
        let sent = shared.sync().expect("it goes again");
        assert_eq!(headings(&sent), ["Pharmacy stop"], "{unread:?}");
        assert_eq!(sent["startedAt"], PHARMACY_AT, "{unread:?}");
        assert_eq!(sent["endedAt"], "2026-11-20T13:30:00Z", "{unread:?}");
        assert!(shared.pending().is_null(), "{unread:?}");
    }
}

#[test]
fn words_from_a_row_the_sheet_cannot_show_wait_even_if_it_disappears() {
    for prefix in [b"\xff\n".as_slice(), b""] {
        for (stream, hidden, clip) in [
            ("other", false, false),
            ("other", false, true),
            ("watch", true, true),
            ("watch", false, false),
        ] {
            let visible = stream == "watch" && !hidden;
            let shared = Shared::with_the_clinic_in_health();
            let path = shared
                .root()
                .join("facets/health/activities/20261120.jsonl");
            let mut row: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            row["stream"] = json!(stream);
            row["hidden"] = json!(hidden);
            std::fs::write(&path, [prefix, format!("{row}\n").as_bytes()].concat()).unwrap();
            let loaded = shared.row();
            let inputs =
                solstone_core_facets::experience_composition_inputs(shared.root(), &loaded)
                    .unwrap();
            assert_eq!(
                inputs.rows[&("20261120".into(), "health".into())][0]["stream"],
                stream
            );
            shared.save(Mask::default(), Some(loaded.revision));
            let before = shared.sent().unwrap();
            assert_eq!(headings(&before).contains(&"Doctor visit"), visible);

            if clip {
                std::fs::write(&path, b"{").unwrap();
            }
            let mut words = overview(
                "Clinic and pharmacy",
                "The clinic, then more.",
                &["Pharmacy"],
            );
            words.moments = vec![moment("11:00", "11:30", PRIVATE, &shared.clinic)];
            solstone_core_facets::apply_partly_composed_experience(
                shared.root(),
                &loaded,
                &inputs.rewrite,
                words,
                "2026-11-20T15:01:00Z",
            )
            .unwrap()
            .unwrap();
            let first = shared.sync();
            let again = shared.sync_again().unwrap();
            if visible {
                assert_eq!(first.unwrap()["title"], "Clinic and pharmacy");
                assert_eq!(again["title"], "Clinic and pharmacy");
            } else {
                for sent in first.iter().chain([&again]) {
                    for words in [PRIVATE, "Clinic and pharmacy", "The clinic, then more."] {
                        assert!(!sent.to_string().contains(words), "{sent}");
                    }
                }
                assert_eq!(shared.pending()["title"], "Clinic and pharmacy");
            }
        }
    }
}

#[test]
fn what_the_journal_writes_once_it_can_read_it_waits_too() {
    for then in [
        "it stays",
        "it is hidden",
        "it can't be read",
        "it is taken out",
        "it is deleted",
    ] {
        let shared = Shared::without_a_row_for_the_clinic(Gone::Unread, Mask::default());
        assert!(shared.takes_the_next());
        shared.finds_the_clinic(Gone::Unread);
        assert!(!shared.takes_the_next());
        shared.writes_of_the_clinic("2026-11-20T15:01:00Z");
        solstone_core_facets::update_activity_record(
            shared.root(),
            "personal",
            "20261120",
            &shared.pharmacy.id,
            json!({"title": HEADING}).as_object().unwrap(),
            "story",
            "",
            "2026-11-20T15:01:00Z",
        )
        .unwrap()
        .unwrap();
        let sent = shared.sync().expect("the old heading comes out");
        assert_eq!(headings(&sent), [""], "{then}");
        assert_eq!(summaries(&sent), ["Out early", "Pharmacy stop"], "{then}");
        match then {
            "it is hidden" => shared.loses_the_clinic(Gone::Hidden),
            "it can't be read" => shared.loses_the_clinic(Gone::Unread),
            "it is taken out" => {
                shared.change_activities(&[], &[&shared.clinic], "2026-11-20T15:02:00Z");
            }
            "it is deleted" => {
                shared.delete(&shared.clinic, "110000_1800", "2026-11-20T15:02:00Z");
            }
            _ => {}
        }
        let sent = shared.sync().unwrap_or(sent);
        Shared::kept_out(Some(&sent));
        // The name they had can tell what was deleted.
        let title = (then != "it is deleted").then_some("Errands");
        assert_eq!(sent["title"].as_str(), title, "{then}");
        let pending = shared.pending();
        assert_eq!(pending["title"], "Clinic and pharmacy", "{then}");
        assert_eq!(waiting(&pending, "headings", "title"), [HEADING], "{then}");
        let after_delete = pending["after_delete"] == true;
        assert_eq!(after_delete, then == "it is deleted", "{then}");
        assert!(!shared.takes_the_next(), "{then}");

        shared.save(Mask::default(), Some(shared.row().revision));
        let sent = shared.sent().expect("what they looked over goes");
        assert_eq!(sent["title"], "Clinic and pharmacy", "{then}");
        assert!(shared.pending().is_null(), "{then}");
        assert_eq!(shared.takes_the_next(), then != "it is hidden", "{then}");
    }
}

#[test]
fn what_the_journal_wrote_waits_when_the_activity_is_hidden_before_the_next_send() {
    for gone in [Gone::Unread, Gone::Hidden] {
        let shared = Shared::without_a_row_for_the_clinic(gone, Mask::default());
        shared.finds_the_clinic(gone);
        shared.writes_of_the_clinic("2026-11-20T15:01:00Z");
        shared.shows_the_clinic(false);
        let sent = shared.sync();
        assert!(sent.is_none(), "{gone:?}: {sent:?}");
        assert_eq!(shared.pending()["title"], "Clinic and pharmacy", "{gone:?}");
    }
}

#[test]
fn what_the_journal_writes_before_the_first_sync_waits_too() {
    let shared = Shared::with_the_clinic_in_health();
    shared.loses_the_clinic(Gone::Unread);
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.finds_the_clinic(Gone::Unread);
    shared.writes_of_the_clinic("2026-11-20T15:01:00Z");
    assert!(shared.sync().is_none(), "what they were shown stays");
    assert_eq!(shared.pending()["title"], "Clinic and pharmacy");
}

#[test]
fn an_activity_the_owner_was_shown_goes_back_by_itself() {
    for gone in [Gone::Unread, Gone::Damaged, Gone::Hidden] {
        let shared = Shared::with_the_clinic_in_health();
        shared.save(Mask::default(), Some(shared.row().revision));
        let before = shared.sent().unwrap();
        assert_eq!(headings(&before), ["Doctor visit", "Pharmacy stop"]);
        shared.loses_the_clinic(gone);
        assert_eq!(headings(&shared.sync().unwrap()), ["Pharmacy stop"]);
        shared.finds_the_clinic(gone);
        assert_eq!(headings(&shared.sync().unwrap()), headings(&before));
        assert!(shared.pending().is_null());
    }
}

#[test]
fn a_look_that_is_not_at_all_of_it_lets_nothing_new_go() {
    let shared = Shared::without_a_row_for_the_clinic(Gone::Unread, Mask::default());
    shared.finds_the_clinic(Gone::Unread);
    let seen = shared.row().revision;
    shared.save(Mask::default(), None);
    assert!(shared.sent().is_none());
    shared.asks_about_the_clinic();

    let title = ExperienceDirectPatch {
        title: Some("Out and about".into()),
        ..Default::default()
    };
    shared.edit(title, "2026-11-20T15:03:00Z");
    shared.save(Mask::default(), Some(seen));
    assert_eq!(headings(&shared.sent().unwrap()), ["Pharmacy stop"]);
    shared.asks_about_the_clinic();
}

#[test]
fn what_the_journal_wrote_while_it_could_not_read_it_is_not_taken_back() {
    let shared = Shared::without_a_row_for_the_clinic(Gone::Damaged, Mask::default());
    shared.compose(
        overview("Errands again", "A day of errands.", &["Pharmacy"]),
        vec![moment(
            "13:00",
            "13:30",
            "To the pharmacy",
            &shared.pharmacy,
        )],
        "2026-11-20T15:01:00Z",
    );
    let sent = shared.sync().expect("the rewrite goes");
    assert_eq!(sent["title"], "Errands again");
    shared.finds_the_clinic(Gone::Damaged);
    assert!(shared.sync().is_none());
    shared.asks_about_the_clinic();
}

#[test]
fn what_the_owner_writes_goes_at_once_while_an_activity_waits() {
    let shared = Shared::without_a_row_for_the_clinic(Gone::Unread, Mask::default());
    shared.finds_the_clinic(Gone::Unread);
    shared.writes_of_the_clinic("2026-11-20T15:01:00Z");
    assert!(shared.sync().is_none(), "what they were shown stays");
    let mut moments = shared.row().moments;
    let at = moments.iter().position(|m| m.summary == PRIVATE).unwrap();
    moments[at].summary = "A quiet hour".into();
    let patch = ExperienceDirectPatch {
        title: Some("Out and about".into()),
        locations: Some(vec!["Garden".into(), "Pharmacy".into()]),
        moments: Some(moments),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T15:03:00Z");
    let sent = shared.sync().expect("the owner's words go");
    assert_eq!(sent["title"], "Out and about");
    assert_eq!(place_names(&sent), ["Garden", "Pharmacy"]);
    assert_eq!(summaries(&sent), ["A quiet hour", "Pharmacy stop"]);
    assert_eq!(headings(&sent), ["Pharmacy stop"]);
    Shared::kept_out(Some(&sent));
}

#[test]
fn a_hidden_activity_that_was_deleted_still_waits_once_it_is_recovered_and_shown() {
    let shared = Shared::written();
    shared.hides(&shared.clinic, true, "2026-11-20T14:04:00Z");
    shared.save(Mask::default(), Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap()), ["Pharmacy stop"]);
    let kept = shared.delete(&shared.clinic, "110000_1800", "2026-11-20T15:00:00Z");
    shared.sync();
    let losses = ExperienceLosses {
        all_here: true,
        nothing_out: true,
        ..Default::default()
    };
    shared.recover(kept, losses, &shared.clinic, "2026-11-20T16:00:00Z");
    shared.hides(&shared.clinic, false, "2026-11-20T16:01:00Z");
    let sent = shared.sync().expect("the moment they were shown goes back");
    assert_eq!(headings(&sent), ["Pharmacy stop"]);
    let pending = shared.pending();
    assert_eq!(waiting(&pending, "activities", "title"), ["Doctor visit"]);
}

#[test]
fn one_that_can_be_read_halfway_through_a_send_does_not_go() {
    let shared = Shared::without_a_row_for_the_clinic(Gone::Unread, without_a_place());
    shared.writes_of_the_clinic("2026-11-20T15:01:00Z");
    let before = hydrate(shared.root(), &shared.addr).unwrap().unwrap();
    shared.finds_the_clinic(Gone::Unread);
    let share = list(shared.root()).unwrap().remove(0);
    let (goes, _) = share.reviewed().split(shared.root(), &before);
    let goes: Vec<_> = goes.hydrated.activities.iter().map(|a| &a.title).collect();
    assert_eq!(goes, ["Pharmacy stop"]);
}

#[test]
fn an_older_share_waits_for_what_its_sheet_had_no_row_for() {
    // Only 2.0.122 kept what headings the owner was shown, and it forgot the one of an
    // activity it couldn't find at its next send. What can't be told waits.
    for gone in [Gone::Unread, Gone::Damaged, Gone::Hidden] {
        for (shown, with_headings, waits) in [
            (false, true, true),
            (true, true, !matches!(gone, Gone::Hidden)),
            (true, false, true),
        ] {
            let shared = if shown {
                let shared = Shared::with_the_clinic_in_health();
                shared.save(Mask::default(), Some(shared.row().revision));
                shared.sent();
                shared.loses_the_clinic(gone);
                shared.sync();
                shared
            } else {
                Shared::without_a_row_for_the_clinic(gone, Mask::default())
            };
            shared.kept_by_an_older_journal(with_headings);
            shared.sync();
            shared.finds_the_clinic(gone);
            let sent = shared.sync();
            if waits {
                assert!(sent.is_none(), "{gone:?}: {sent:?}");
                shared.asks_about_the_clinic();
            } else {
                assert_eq!(headings(&sent.unwrap()), ["Doctor visit", "Pharmacy stop"]);
                assert!(shared.pending().is_null());
            }
        }
    }
}

/// It was made with an activity to show, so its only day could be read then.
#[test]
fn an_older_share_waits_for_one_hidden_in_its_only_day() {
    for with_headings in [true, false] {
        let shared = Shared::written();
        shared.hides(&shared.clinic, true, "2026-11-20T14:04:00Z");
        shared.save(Mask::default(), Some(shared.row().revision));
        assert_eq!(headings(&shared.sent().unwrap()), ["Pharmacy stop"]);
        shared.kept_by_an_older_journal(with_headings);
        // The day can't be read as this journal first sends, and then it can.
        let day = shared
            .root()
            .join("facets/personal/activities/20261120.jsonl");
        let kept = shared.root().join("kept.jsonl");
        std::fs::rename(&day, &kept).unwrap();
        std::fs::create_dir(&day).unwrap();
        shared.sync();
        std::fs::remove_dir(&day).unwrap();
        std::fs::rename(kept, &day).unwrap();
        shared.sync();
        shared.hides(&shared.clinic, false, "2026-11-20T15:00:00Z");
        let sent = shared.sync();
        assert!(sent.is_none(), "{with_headings}: {sent:?}");
        shared.asks_about_the_clinic();
    }
}

#[test]
fn an_older_share_goes_back_whole_once_its_only_day_can_be_read() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    let before = shared.sent().unwrap();
    shared.kept_by_an_older_journal(false);
    let day = shared
        .root()
        .join("facets/personal/activities/20261120.jsonl");
    let kept = shared.root().join("kept.jsonl");
    std::fs::rename(&day, &kept).unwrap();
    std::fs::create_dir(&day).unwrap();
    assert!(shared.sync().is_none(), "nothing is left to show");
    std::fs::remove_dir(&day).unwrap();
    std::fs::rename(kept, &day).unwrap();
    let sent = shared.sync().expect("it goes back");
    assert_eq!(sent["activities"], before["activities"]);
    assert!(shared.pending().is_null());
}

const COFFEE: &str = "090000_1800";
const CLINIC: &str = "110000_1800";
const PHARMACY: &str = "130000_1800";

fn transcripts() -> Surface {
    Surface::Web {
        page: Page::Transcripts,
    }
}

impl Shared {
    /// The recordings are on disk, and say what they are of.
    fn has_recordings(&self, all: &[(&str, &str)]) {
        for (segment, said) in all {
            let dir = self.root().join("chronicle/20261120/watch").join(segment);
            std::fs::create_dir_all(dir.join("talents")).unwrap();
            let sense = json!({"density": "active", "content_type": "social",
                "activity_summary": said, "entities": [],
                "facets": [{"facet": "personal", "level": "high", "activity": said}]});
            std::fs::write(dir.join("talents/sense.json"), sense.to_string()).unwrap();
        }
    }

    /// Delete a recording as the owner does, in an act of its own. Gives the item's id.
    fn trashes(&self, segment: &str) -> String {
        let unit = Unit::Segment {
            day: "20261120".into(),
            stream: "watch".into(),
            segment: segment.into(),
        };
        let path = format!("chronicle/20261120/watch/{segment}");
        let (item, _) = solstone_core_import::segment_trash::trash_segment(
            self.root(),
            &solstone_core_retention::NoIndex,
            &solstone_core_import::made_from::MadeFromIt::new(),
            unit,
            path,
            Action::SegmentDelete,
            transcripts(),
        )
        .unwrap();
        item.id
    }

    fn brings_back(&self, item: &str) {
        with_kinds(self.root(), |kinds| {
            solstone_core_trash::attach(self.root(), kinds, item, Action::Recover, transcripts())
        })
        .unwrap();
    }

    fn erases(&self, item: &str) {
        with_kinds(self.root(), |kinds| {
            solstone_core_trash::erase(self.root(), kinds, item, Action::Erase, transcripts())
        })
        .unwrap();
    }
}

/// Whose clinic recording is deleted for real, and what is sent after it.
#[test]
fn a_deleted_recording_goes_from_the_copy_whatever_else_the_day_has() {
    let day = "facets/personal/activities/20261120.jsonl";
    let mut wrong = Vec::new();
    for damage in ["none", "its own line", "another line", "not text"] {
        for state in ["sent whole", "waits", "looked at"] {
            let shared = Shared::unwritten();
            let root = shared.root();
            shared.has_recordings(&[(CLINIC, "Doctor visit"), (PHARMACY, "Pharmacy stop")]);
            // No moment names a recording, as they needn't.
            let tells = |now: &str| {
                let words = overview(
                    "Clinic trip",
                    "The clinic, then more.",
                    &["Clinic", "Pharmacy"],
                );
                let moments = vec![
                    moment("11:00", "11:30", PRIVATE, &shared.clinic),
                    moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
                ];
                shared.compose(words, moments, now);
            };
            tells("2026-11-20T14:01:00Z");
            let mut mask = Mask::default();
            if state != "sent whole" {
                mask.places.insert("Pharmacy".into());
            }
            shared.save(mask.clone(), Some(shared.row().revision));
            assert!(shared.sent().unwrap().to_string().contains(PRIVATE));
            if state != "sent whole" {
                tells("2026-11-20T14:02:00Z");
                shared.sync();
            }
            if state == "looked at" {
                shared.save(mask, Some(shared.row().revision));
                shared.sent();
            }

            let whole = std::fs::read_to_string(root.join(day)).unwrap();
            let line = |id: &str| whole.lines().find(|line| line.contains(id)).unwrap();
            match damage {
                "its own line" => {
                    let short = whole.replace(line("act_clinic"), "{\"id\": \"act_cl");
                    std::fs::write(root.join(day), short).unwrap();
                }
                "another line" => {
                    let short = whole.replace(line("act_coffee"), "{\"id\": \"act_co");
                    std::fs::write(root.join(day), short).unwrap();
                }
                "not text" => std::fs::write(root.join(day), b"\xff\xfe\n").unwrap(),
                _ => {}
            }
            shared.trashes(CLINIC);

            let mut found = Vec::new();
            let mut look = |step: &str, sent: Option<Value>| {
                let text = sent.map(|sent| sent.to_string().to_lowercase());
                let told = |text: &String| ["clinic", "doctor"].iter().any(|w| text.contains(w));
                if text.as_ref().is_some_and(told) {
                    found.push(format!("{damage}, {state}, {step}: {}", text.unwrap()));
                }
            };
            let sent = shared.sync();
            // With no line left to read, the whole share is taken back instead.
            if damage != "not text" {
                let sent = sent.as_ref().expect("the delete goes");
                assert_eq!(summaries(sent), ["Pharmacy stop"], "{damage}, {state}");
            }
            look("the next sync", sent);
            look("sent again, never rewritten", shared.sync_again());
            if damage != "none" {
                std::fs::write(root.join(day), &whole).unwrap();
                look("mended", shared.sync_again());
            }
            // The composer says what it is given.
            let given = solstone_core_facets::experience_composition_inputs(root, &shared.row());
            let given = format!("{:?}", given.unwrap());
            assert!(!given.contains("Doctor visit"), "{damage}, {state}");
            let words = overview("Errands", "One errand.", &[]);
            let pharmacy = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
            shared.compose(words, vec![pharmacy], "2026-11-20T15:01:00Z");
            look("rewritten", shared.sync_again());
            wrong.extend(found);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const LETTER_AT: &str = "100000_300";
const LETTER_IN: &str = "chronicle/20261120/import.email/100000_300";

impl Shared {
    /// The experience has a letter from the clinic among its activities, by email, and is
    /// shared. Another email is in the same segment.
    fn with_a_letter() -> Self {
        let shared = Self::unwritten();
        let segment = shared.root().join(LETTER_IN);
        std::fs::create_dir_all(&segment).unwrap();
        let turns = [
            "{}",
            r#"{"email": {"key": "one"}}"#,
            r#"{"email": {"key": "two"}}"#,
        ];
        let transcript = segment.join("conversation_transcript.jsonl");
        std::fs::write(transcript, turns.join("\n")).unwrap();
        let mail = json!({"id": "act_mail", "stream": "import.email", "activity": "email",
            "title": "Clinic letter", "description": "The clinic wrote.",
            "segments": [LETTER_AT]});
        let mail = mail.as_object().unwrap().clone();
        let _ = append_activity_record(shared.root(), "personal", "20261120", mail).unwrap();
        let letter = ActivityRef {
            day: "20261120".into(),
            stream: "import.email".into(),
            id: "act_mail".into(),
            facet: None,
        };
        shared.change_activities(&[&letter], &[&shared.clinic], "2026-11-20T14:01:00Z");
        let words = overview("Clinic trip", "The clinic, then more.", &["Clinic"]);
        let said = vec![
            moment("10:00", "10:05", PRIVATE, &letter),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ];
        shared.compose(words, said, "2026-11-20T14:02:00Z");
        shared.save(Mask::default(), Some(shared.row().revision));
        assert!(shared.sent().unwrap().to_string().contains(PRIVATE));
        shared
    }

    /// The letter is deleted in the mailbox: with the other email, or it alone, which
    /// leaves the segment there.
    fn deletes_the_letter(&self, alone: bool) {
        use solstone_core_import::email_delete::{
            EditedSegmentUpdate, EmailDeletionBatch, WholeSegmentDelete, apply_email_deletions,
        };
        let mut batch = EmailDeletionBatch::default();
        if alone {
            batch.edited_segments.push(EditedSegmentUpdate {
                day: "20261120".into(),
                segment: LETTER_AT.into(),
                segment_rel: LETTER_IN.into(),
                remove_sent_keys: vec!["one".into()],
                ..Default::default()
            });
        } else {
            batch.whole_segments.push(WholeSegmentDelete {
                day: "20261120".into(),
                segment: LETTER_AT.into(),
                segment_rel: LETTER_IN.into(),
                sent_keys: vec!["one".into(), "two".into()],
                item_ids: vec![],
            });
        }
        let done = apply_email_deletions(
            self.root(),
            &batch,
            |_, _, _, _| Ok(()),
            |_, _, _, _| Ok(()),
            |_, _, _, _, _| Ok(()),
        );
        assert!(done.unwrap().deleted_sent_keys.contains(&"one".to_owned()));
        assert_eq!(self.root().join(LETTER_IN).exists(), alone);
    }

    /// Put `by` in place of the line of the day that has `words`, and return that line.
    fn damages_the_line(&self, words: &str, by: &[u8]) -> Vec<u8> {
        let day = self
            .root()
            .join("facets/personal/activities/20261120.jsonl");
        let text = std::fs::read_to_string(day).unwrap();
        let line = text.lines().find(|line| line.contains(words)).unwrap();
        self.puts_a_line(line.as_bytes(), by);
        line.as_bytes().to_vec()
    }

    /// Put `new` in place of the line `old`, and leave the rest of the day as it is.
    fn puts_a_line(&self, old: &[u8], new: &[u8]) {
        let day = self
            .root()
            .join("facets/personal/activities/20261120.jsonl");
        let bytes = std::fs::read(&day).unwrap();
        let mut lines: Vec<&[u8]> = bytes.split(|byte| *byte == b'\n').collect();
        let at = lines.iter().position(|line| *line == old).unwrap();
        lines[at] = new;
        std::fs::write(&day, lines.join(&b'\n')).unwrap();
    }

    fn composer_is_given(&self) -> String {
        let given = solstone_core_facets::experience_composition_inputs(self.root(), &self.row());
        format!("{:?}", given.unwrap()).to_lowercase()
    }
}

/// A line cut short, and one that isn't text, which some readers of a day give up on.
const DAMAGE: [&[u8]; 2] = [b"{\"id\": \"act_", b"\xff\xfe"];

/// An email deleted in the mailbox is deleted at once and leaves no marker, and its
/// activity's line can be read again only after.
#[test]
fn a_deleted_email_does_not_go_once_its_activity_can_be_read_again() {
    for by in DAMAGE {
        let shared = Shared::with_a_letter();
        let line = shared.damages_the_line("act_mail", by);
        shared.deletes_the_letter(false);
        Shared::kept_out(shared.sync().as_ref());
        shared.puts_a_line(by, &line);
        let sent = shared.sync_again();
        assert!(sent.is_some());
        Shared::kept_out(sent.as_ref());
        assert!(!shared.composer_is_given().contains("clinic"));
        // The experience's times are worked out again, without when the letter came.
        shared.change_activities(&[&shared.coffee], &[], "2026-11-20T14:59:00Z");
        shared.change_activities(&[], &[&shared.coffee], "2026-11-20T15:00:00Z");
        let sent = shared.sync_again().unwrap();
        assert_eq!(sent["startedAt"], PHARMACY_AT);
        let pharmacy = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
        let words = overview("Errands", "One errand.", &[]);
        shared.compose(words, vec![pharmacy], "2026-11-20T15:01:00Z");
        Shared::kept_out(shared.sync_again().as_ref());
    }
}

/// Nobody mends anything here: whichever line is damaged, and however a day's reader
/// takes that, nothing is left of the email to go.
#[test]
fn a_deleted_email_does_not_go_from_a_day_that_stays_damaged() {
    for (alone, line) in [
        (false, "act_mail"),
        (false, "act_coffee"),
        (true, "act_mail"),
        (true, "act_coffee"),
    ] {
        for by in DAMAGE {
            let shared = Shared::with_a_letter();
            shared.damages_the_line(line, by);
            shared.deletes_the_letter(alone);
            Shared::kept_out(shared.sync().as_ref());
            Shared::kept_out(shared.sync_again().as_ref());
            assert!(!shared.composer_is_given().contains("clinic"), "{line}");
            let day = "facets/personal/activities/20261120.jsonl";
            let left = std::fs::read(shared.root().join(day)).unwrap();
            let left = String::from_utf8_lossy(&left);
            assert!(!left.contains("Clinic letter"), "{alone} {line}: {left}");
        }
    }
}

/// After a delete the experience keeps its title, places and people until it is written
/// again. They can be the deleted recording's, so they come out of the copy meanwhile.
#[test]
fn what_only_a_rewrite_would_put_right_comes_out_until_then() {
    for then in [
        "it is written again",
        "it is written with no title",
        "they look at it",
        "the owner wrote it",
    ] {
        let shared = Shared::written();
        let theirs = then == "the owner wrote it";
        if theirs {
            let patch = ExperienceDirectPatch {
                title: Some("Clinic trip".into()),
                locations: Some(vec!["Clinic".into()]),
                ..Default::default()
            };
            shared.edit(patch, "2026-11-20T14:02:00Z");
        } else {
            let words = overview("Clinic trip", "The clinic, then more.", &["Clinic"]);
            let moments = vec![
                moment("11:00", "11:30", PRIVATE, &shared.clinic),
                moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
            ];
            shared.compose(words, moments, "2026-11-20T14:02:00Z");
        }
        shared.save(Mask::default(), Some(shared.row().revision));
        shared.sent().unwrap();
        shared.delete(&shared.clinic, "110000_1800", "2026-11-20T14:03:00Z");
        let sent = shared.sync().unwrap();
        assert_eq!(summaries(&sent), ["Pharmacy stop"], "{then}");
        assert_eq!(shared.row().title, "Clinic trip", "{then}");
        if theirs {
            assert_eq!(sent["title"], "Clinic trip");
            assert_eq!(sent["locations"][0]["name"], "Clinic");
            assert!(shared.pending().is_null());
            continue;
        }
        Shared::kept_out(Some(&sent));
        assert_eq!(shared.pending()["title"], "Clinic trip", "{then}");
        assert_eq!(shared.pending()["places"], json!(["Clinic"]), "{then}");
        assert_eq!(shared.pending()["after_delete"], true, "{then}");
        let title = if then == "they look at it" {
            shared.save(Mask::default(), Some(shared.row().revision));
            "Clinic trip"
        } else {
            let title = if then == "it is written again" {
                "Errands"
            } else {
                ""
            };
            let words = overview(title, "One errand.", &["Pharmacy"]);
            let pharmacy = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
            shared.compose(words, vec![pharmacy], "2026-11-20T14:04:00Z");
            title
        };
        let sent = shared.sync().or_else(|| shared.sync_again()).unwrap();
        assert_eq!(sent["title"].as_str().unwrap_or(""), title, "{then}");
        assert!(shared.pending().is_null(), "{then}");
    }
}

/// A rewrite the owner had set off before can take long, or never come.
#[test]
fn what_was_deleted_does_not_wait_for_a_rewrite_that_was_asked_for_before() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    assert!(shared.sent().unwrap().to_string().contains(PRIVATE));
    shared.asks_to_be_written("owner");
    let now = || {
        let h = hydrate(shared.root(), &shared.addr).unwrap();
        (list(shared.root()).unwrap().remove(0), h)
    };
    let (share, h) = now();
    assert!(share.waits_to_go(shared.root(), h.as_ref()).unwrap());

    shared.delete(&shared.clinic, "110000_1800", "2026-11-20T15:01:00Z");
    let sent = shared.sync().expect("what is left goes");
    Shared::kept_out(Some(&sent));
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);

    // The journal is still to write it. If that hadn't gone, the owner is told.
    let (mut share, h) = now();
    assert!(share.says_updating(h.as_ref()));
    for state in ["waiting", "signin"] {
        share.state = state.into();
        assert!(!share.says_updating(h.as_ref()), "{state}");
    }
}

#[test]
fn a_copy_that_cannot_be_reached_is_not_said_to_be_rid_of_what_was_deleted() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent().unwrap();
    let mut links = links::list(shared.root()).unwrap();
    links.iter_mut().for_each(|link| link.access_lost = true);
    links::save(shared.root(), &links).unwrap();
    let state = || {
        sync(shared.root()).unwrap();
        list(shared.root()).unwrap().remove(0).state
    };
    assert_eq!(state(), "up_to_date");
    shared.delete(&shared.clinic, "110000_1800", "2026-11-20T15:01:00Z");
    assert_eq!(state(), "waiting");
}

/// What the journal adds waits on a share that leaves something out, and that share keeps
/// the words from before it. A title a delete left isn't among those.
#[test]
fn a_title_a_delete_left_does_not_come_back_with_what_waits() {
    for found_first in [false, true] {
        let shared = Shared::written();
        let words = overview(
            "Clinic trip",
            "The clinic, then more.",
            &["Clinic", "Pharmacy"],
        );
        let moments = vec![
            moment("11:00", "11:30", PRIVATE, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ];
        shared.compose(words, moments, "2026-11-20T14:02:00Z");
        shared.save(without_a_place(), Some(shared.row().revision));
        assert_eq!(shared.sent().unwrap()["title"], "Clinic trip");
        shared.delete(&shared.clinic, "110000_1800", "2026-11-20T14:03:00Z");
        Shared::kept_out(shared.sync().as_ref());
        if found_first {
            let both = vec![shared.coffee.clone(), shared.pharmacy.clone()];
            let (from, to) = ("2026-11-20T09:00:00", "2026-11-20T13:30:00");
            let now = "2026-11-20T14:04:00Z";
            let day = "20261120";
            upsert_detected_experience(
                shared.root(),
                "personal",
                day,
                None,
                "Errands",
                None,
                both,
                from,
                to,
                now,
            )
            .unwrap()
            .unwrap();
            assert!(shared.row().activities.contains(&shared.coffee));
            Shared::kept_out(shared.sync_again().as_ref());
        }
        let words = overview("Errands", "One errand.", &[]);
        let pharmacy = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
        shared.compose(words, vec![pharmacy], "2026-11-20T14:05:00Z");
        let sent = shared.sync_again();
        assert!(sent.is_some());
        Shared::kept_out(sent.as_ref());
        assert_eq!(shared.pending()["title"], "Errands", "{found_first}");
    }
}

/// Told by a recording of the clinic or a letter from it, with a coffee and the pharmacy,
/// and shared.
fn told_by(letter: bool, mask: Mask) -> Shared {
    let shared = if letter {
        Shared::with_a_letter()
    } else {
        Shared::written()
    };
    shared.has_recordings(&[
        (COFFEE, "Morning coffee"),
        (CLINIC, "Doctor visit"),
        (PHARMACY, "Pharmacy stop"),
    ]);
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T14:03:00Z");
    let row = shared.row();
    let mut told = row.moments.clone();
    told.push(moment("09:00", "09:30", "Morning coffee", &shared.coffee));
    let words = overview("Clinic trip", "The clinic.", &["Clinic", "Pharmacy"]);
    shared.compose(words, told, "2026-11-20T14:04:00Z");
    shared.save(mask, Some(shared.row().revision));
    let sent = shared.sent().or_else(|| shared.sync_again()).unwrap();
    assert_eq!(sent["title"], "Clinic trip");
    assert!(sent.to_string().contains(PRIVATE));
    shared
}

/// The coffee is deleted and comes back while another deletion stands: made before it or
/// after, of a recording or an email, and with or without a rewrite in between.
#[test]
fn what_comes_back_brings_nothing_of_what_stays_deleted() {
    for other in ["in the trash", "erased", "an email", "one email of two"] {
        for (before, rewritten, whole) in [
            (true, false, true),
            (true, false, false),
            (true, true, true),
            (false, false, true),
            (false, false, false),
            (false, true, true),
        ] {
            let case = format!("{other}, {before}, {rewritten}, {whole}");
            let mask = if whole {
                Mask::default()
            } else {
                without_a_place()
            };
            let shared = told_by(other.contains("email"), mask);
            let delete_other = || match other {
                "in the trash" => drop(shared.trashes(CLINIC)),
                "erased" => shared.erases(&shared.trashes(CLINIC)),
                _ => shared.deletes_the_letter(other == "one email of two"),
            };
            if before {
                delete_other();
                Shared::kept_out(shared.sync().as_ref());
            }
            let coffee = shared.trashes(COFFEE);
            if !before {
                delete_other();
            }
            Shared::kept_out(shared.sync().as_ref());
            if rewritten {
                let pharmacy = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
                let words = overview("Errands", "One errand.", &["Pharmacy"]);
                shared.compose(words, vec![pharmacy], "2026-11-20T15:00:00Z");
                Shared::kept_out(shared.sync().as_ref());
            }
            shared.brings_back(&coffee);
            assert!(shared.row().activities.contains(&shared.coffee), "{case}");
            for sent in [shared.sync(), shared.sync_again()] {
                let Some(sent) = sent else { continue };
                assert!(summaries(&sent).contains(&"Pharmacy stop"), "{case}");
                if rewritten && other == "in the trash" {
                    assert_eq!(sent["title"], "Errands", "{case}");
                }
                let text = sent.to_string().to_lowercase();
                assert!(!text.contains("clinic"), "{case}: {text}");
            }
            let moments = vec![
                moment("09:00", "09:30", "Morning coffee", &shared.coffee),
                moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
            ];
            let words = overview("Errands", "Two errands.", &["Pharmacy"]);
            shared.compose(words, moments, "2026-11-20T15:03:00Z");
            Shared::kept_out(shared.sync_again().as_ref());
        }
    }
}

/// An older version kept the coffee without saying what else it was made from, so nothing
/// tells that the clinic is gone. What comes back of it waits for them.
#[test]
fn what_nothing_says_is_gone_waits_when_it_comes_back() {
    let shared = told_by(false, Mask::default());
    let coffee_kept = shared.delete(&shared.coffee, COFFEE, "2026-11-20T14:05:00Z");
    shared.delete(&shared.clinic, CLINIC, "2026-11-20T14:06:00Z");
    let day = shared
        .root()
        .join("facets/personal/activities/20261120.jsonl");
    let mut left = String::new();
    for line in std::fs::read_to_string(&day).unwrap().lines() {
        if !line.contains(&shared.clinic.id) {
            left += &format!("{line}\n");
        }
    }
    std::fs::write(&day, left).unwrap();
    Shared::kept_out(shared.sync().as_ref());
    let nothing_known = ExperienceLosses::default();
    let at = "2026-11-20T14:07:00Z";
    shared.recover(coffee_kept, nothing_known, &shared.coffee, at);
    assert_eq!(shared.row().summary, "The clinic.");
    Shared::kept_out(shared.sync().as_ref());
    Shared::kept_out(shared.sync_again().as_ref());
    assert!(!shared.pending().is_null());
}

/// The email goes while the coffee is in the trash, and nothing else is left of it, so the
/// experience goes too. The coffee's copy still has all of it.
#[test]
fn an_experience_that_comes_back_whole_brings_no_deleted_email() {
    for alone in [false, true] {
        let shared = told_by(true, Mask::default());
        shared.change_activities(&[], &[&shared.pharmacy], "2026-11-20T14:05:00Z");
        let coffee = shared.trashes(COFFEE);
        shared.deletes_the_letter(alone);
        let id = &shared.addr.exp_id;
        let gone = get_experience(shared.root(), "personal", "20261120", id).unwrap();
        assert!(gone.is_none(), "{alone}");
        Shared::kept_out(shared.sync().as_ref());
        shared.brings_back(&coffee);
        let coffee_only = std::slice::from_ref(&shared.coffee);
        assert_eq!(shared.row().activities, coffee_only, "{alone}");
        Shared::kept_out(shared.sync().as_ref());
        Shared::kept_out(shared.sync_again().as_ref());
    }
}

/// The email goes last of all, while the other two are in the trash, so no row is left to
/// say it did.
#[test]
fn a_deleted_email_stays_out_when_all_the_rest_comes_back() {
    for alone in [false, true] {
        for coffee_first in [false, true] {
            let shared = told_by(true, Mask::default());
            let (coffee, pharmacy) = (shared.trashes(COFFEE), shared.trashes(PHARMACY));
            shared.deletes_the_letter(alone);
            Shared::kept_out(shared.sync().as_ref());
            let order = if coffee_first {
                [&coffee, &pharmacy]
            } else {
                [&pharmacy, &coffee]
            };
            for item in order {
                shared.brings_back(item);
                Shared::kept_out(shared.sync().as_ref());
                Shared::kept_out(shared.sync_again().as_ref());
            }
            let row = shared.row();
            assert_eq!(row.activities.len(), 2, "{alone}, {coffee_first}");
            // The setup took the clinic's own activity out, and its id stays.
            let row = format!("{row:?}").replace("act_clinic", "");
            let row = row.to_lowercase();
            assert!(!row.contains("clinic"), "{alone}, {coffee_first}: {row}");
        }
    }
}

/// An experience that goes and comes back starts its numbers again below those of copies
/// still in the trash, so a number doesn't tell one delete from another.
#[test]
fn a_recover_undoes_its_own_delete_and_no_other() {
    let shared = told_by(false, Mask::default());
    let walk = shared.adds_a_walk();
    const WALK: &str = "150000_1800";
    shared.has_recordings(&[(WALK, "A walk")]);
    let clinic = shared.trashes(CLINIC);
    let coffee = shared.trashes(COFFEE);
    shared.trashes(PHARMACY);
    let walk_item = shared.trashes(WALK);
    shared.brings_back(&clinic);
    shared.brings_back(&coffee);
    let words = overview("Clinic trip", "The clinic.", &["Clinic"]);
    let told = vec![
        moment("09:00", "09:30", "Morning coffee", &shared.coffee),
        moment("11:00", "11:30", PRIVATE, &shared.clinic),
    ];
    shared.compose(words, told, "2026-11-20T15:50:00Z");
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sync();
    shared.trashes(CLINIC);
    Shared::kept_out(shared.sync().as_ref());
    shared.brings_back(&walk_item);
    let row = shared.row();
    assert!(row.activities.contains(&walk));
    assert!(row.cut_revision.is_some());
    Shared::kept_out(shared.sync().as_ref());
    Shared::kept_out(shared.sync_again().as_ref());
}

/// Both come back, each by itself and before any rewrite. When the last one back was
/// deleted first, its copy is what they looked at, and it all goes. Otherwise it waits.
#[test]
fn a_share_is_whole_again_once_all_that_was_deleted_is_back() {
    for clinic_first in [true, false] {
        let shared = told_by(false, Mask::default());
        let was = shared.row();
        let clinic = shared.trashes(CLINIC);
        let coffee = shared.trashes(COFFEE);
        Shared::kept_out(shared.sync().as_ref());
        let (first, last) = if clinic_first {
            (&clinic, &coffee)
        } else {
            (&coffee, &clinic)
        };
        shared.brings_back(first);
        shared.sync();
        shared.brings_back(last);
        let row = shared.row();
        assert!(row.cut_revision.is_none() && row.cuts_out.is_empty());
        assert_eq!((&row.title, &row.locations), (&was.title, &was.locations));
        let mut sent = shared.sync_again().unwrap();
        if clinic_first {
            assert_eq!(sent.get("title"), None);
            assert_eq!(summaries(&sent), ["Pharmacy stop"]);
            shared.save(Mask::default(), Some(row.revision));
            sent = shared.sync_again().unwrap();
        }
        assert_eq!(sent["title"], "Clinic trip", "{clinic_first}");
        assert_eq!(place_names(&sent), ["Clinic", "Pharmacy"], "{clinic_first}");
    }
}

/// The clinic was only in it between two recovers, and what the journal wrote of it is all
/// the live row has. The walk was kept before the clinic was deleted, with or without a
/// rewrite just before, so its words can tell of the clinic until another compose.
#[test]
fn what_comes_back_last_does_not_bring_the_places_of_one_deleted_between() {
    for rewritten in [false, true] {
        let shared = Shared::unwritten();
        let (clinic, pharmacy) = (&shared.clinic, &shared.pharmacy);
        let walk = shared.adds_a_walk();
        shared.change_activities(&[&shared.coffee], &[clinic], "2026-11-20T15:36:00Z");
        let stop = || moment("13:00", "13:30", "Pharmacy stop", pharmacy);
        let words = overview("Errands", "Errands.", &["Pharmacy"]);
        shared.compose(words, vec![stop()], "2026-11-20T15:37:00Z");
        shared.save(Mask::default(), Some(shared.row().revision));
        shared.sent().unwrap();

        let coffee_kept = shared.delete(&shared.coffee, COFFEE, "2026-11-20T15:40:00Z");
        if rewritten {
            let words = overview("Errands", "Errands.", &["Pharmacy"]);
            shared.compose(words, vec![stop()], "2026-11-20T15:40:30Z");
        }
        let walk_kept = shared.delete(&walk, "150000_1800", "2026-11-20T15:41:00Z");
        let all_back = |one_is_back| ExperienceLosses {
            all_here: true,
            nothing_out: one_is_back,
            taken_out_before: !one_is_back,
            earlier_is_back: Some(one_is_back),
            ..Default::default()
        };
        shared.recover(
            coffee_kept,
            all_back(false),
            &shared.coffee,
            "2026-11-20T15:42:00Z",
        );
        shared.change_activities(&[clinic], &[], "2026-11-20T15:43:00Z");
        let words = overview("Clinic trip", "The clinic.", &["Clinic"]);
        let visit = moment("11:00", "11:30", PRIVATE, clinic);
        shared.compose(words, vec![visit, stop()], "2026-11-20T15:44:00Z");
        shared.save(Mask::default(), Some(shared.row().revision));
        shared.sent();
        shared.delete(clinic, CLINIC, "2026-11-20T15:45:00Z");
        Shared::kept_out(shared.sync().as_ref());
        shared.recover(walk_kept, all_back(true), &walk, "2026-11-20T15:46:00Z");
        assert!(shared.row().activities.contains(&walk), "{rewritten}");
        Shared::kept_out(shared.sync().as_ref());
        Shared::kept_out(shared.sync_again().as_ref());
        assert_eq!(shared.pending()["after_delete"], true, "{rewritten}");
        let words = overview("", "Errands.", &["Pharmacy"]);
        shared.compose(words, vec![stop()], "2026-11-20T15:47:00Z");
        assert_eq!(shared.row().title, "", "{rewritten}");
        Shared::kept_out(shared.sync_again().as_ref());
    }
}

/// The places the owner set are theirs, on a share without one of them too.
#[test]
fn the_owners_places_stay_in_a_copy_that_leaves_one_out() {
    let shared = Shared::written();
    let patch = ExperienceDirectPatch {
        locations: Some(vec!["Pharmacy".into(), "Market".into()]),
        ..Default::default()
    };
    shared.edit(patch, "2026-11-20T14:02:00Z");
    shared.save(without_a_place(), Some(shared.row().revision));
    assert_eq!(place_names(&shared.sent().unwrap()), ["Market"]);
    shared.delete(&shared.clinic, CLINIC, "2026-11-20T14:03:00Z");
    assert_eq!(place_names(&shared.sync().unwrap()), ["Market"]);

    // A copy that waits on what the journal wrote has fewer places than they set since.
    let shared = Shared::written();
    let places = |all: &[&str]| ExperienceDirectPatch {
        locations: Some(all.iter().map(|&place| place.into()).collect()),
        ..Default::default()
    };
    shared.edit(places(&["Pharmacy", "Market"]), "2026-11-20T14:02:00Z");
    shared.save(without_a_place(), Some(shared.row().revision));
    shared.sent().unwrap();
    let pharmacy = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
    let words = overview("Errands", "One more errand.", &["Pharmacy"]);
    shared.compose(words, vec![pharmacy], "2026-11-20T14:03:00Z");
    let all = ["Pharmacy", "Market", "Library"];
    shared.edit(places(&all), "2026-11-20T14:04:00Z");
    shared.delete(&shared.clinic, CLINIC, "2026-11-20T14:05:00Z");
    assert_eq!(place_names(&shared.sync().unwrap()), ["Market"]);
    assert_eq!(shared.row().locations, all);
}

/// Only a delete takes the title out, and only until they look at what it left.
#[test]
fn a_title_stays_in_the_copy_when_no_delete_came_after_they_looked() {
    let place = || ExperienceDirectPatch {
        locations: Some(vec!["Pharmacy".into(), "Market".into()]),
        ..Default::default()
    };
    // The journal never got to write this one.
    let shared = Shared::unwritten();
    shared.save(Mask::default(), Some(shared.row().revision));
    assert_eq!(shared.sent().unwrap()["title"], "Errands");
    shared.edit(place(), "2026-11-20T14:01:00Z");
    assert_eq!(shared.sync_again().unwrap()["title"], "Errands");

    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    shared.sent();
    shared.delete(&shared.clinic, "110000_1800", "2026-11-20T14:02:00Z");
    assert_eq!(shared.sync().unwrap().get("title"), None);
    shared.save(Mask::default(), Some(shared.row().revision));
    assert_eq!(shared.sync_again().unwrap()["title"], "Errands");
    shared.edit(place(), "2026-11-20T14:03:00Z");
    assert_eq!(shared.sync_again().unwrap()["title"], "Errands");
    // Another delete is another matter.
    shared.change_activities(&[&shared.coffee], &[], "2026-11-20T14:04:00Z");
    shared.delete(&shared.coffee, "090000_1800", "2026-11-20T14:05:00Z");
    assert_eq!(shared.sync_again().unwrap().get("title"), None);
}

#[test]
fn a_previous_review_cannot_send_a_moment_the_owner_left_out() {
    let s = Shared::written();
    let root = s.root();
    let rev = Some(s.row().revision);
    let read = || current(root, &s.addr, &s.link.id, full(Mask::default(), rev));
    let put = |choice| {
        put_with(
            root,
            s.addr.clone(),
            &s.link.id,
            choice,
            deliver_for(&s.session()),
        )
    };
    let preview = |choice| record(root, s.addr.clone(), Some(&s.link.id), choice);
    let create = read();
    put(create.clone()).unwrap();
    assert!(s.sent().unwrap().to_string().contains(PRIVATE));
    assert_eq!(put(create).unwrap_err().0, 412);

    let old = read();
    assert!(s.sync().is_none());
    let mut newer = old.clone();
    newer.mask.moments.insert(s.id_of(PRIVATE));
    put(newer).unwrap();
    let sent = s.sent().unwrap();
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    let file = root.join("social/sent/experience-shares.json");
    let kept = std::fs::read(&file).unwrap();
    let mut stale = old;
    stale.mask.places.insert("Pharmacy".into());
    assert_eq!(preview(stale.clone()).unwrap_err().0, 412);
    assert_eq!(put(stale).unwrap_err().0, 412);
    assert_eq!(std::fs::read(&file).unwrap(), kept);
    assert!(s.sent().is_none());
    assert!(s.sync().is_none());
    let fresh = read();
    assert!(
        preview(fresh.clone())
            .unwrap()
            .to_string()
            .contains(PRIVATE)
    );
    put(fresh.clone()).unwrap();
    assert!(s.sent().unwrap().to_string().contains(PRIVATE));
    let same = read();
    put(same.clone()).unwrap();
    assert_eq!(put(same).unwrap_err().0, 412);
}

#[test]
fn a_review_ends_with_the_share_even_if_shared_again() {
    let s = Shared::without_the_clinic();
    let root = s.root();
    let id = &s.link.id;
    let choice = full(Mask::default(), Some(s.row().revision));
    let stale = current(root, &s.addr, id, choice.clone());
    let put = |choice| put_with(root, s.addr.clone(), id, choice, deliver_for(&s.session()));
    let mut rows = list(root).unwrap();
    rows[0].remove = true;
    save(root, &rows).unwrap();
    s.server
        .lose_delete_reply
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let lost = deliver_for(&s.session())(root, &s.link, &mut rows[0]);
    assert_eq!(lost.unwrap_err().0, 502);
    assert!(s.sent().is_none());
    assert_eq!(put(stale.clone()).unwrap_err().0, 412);
    assert!(list(root).unwrap()[0].remove);
    let pending = views(root, &s.addr).unwrap();
    assert_eq!(pending[0]["removing"], true);
    let mut resume = choice.clone();
    resume.share_version = Some(pending[0]["share_version"].as_str().unwrap().to_owned());
    assert_eq!(
        record(root, s.addr.clone(), Some(id), resume.clone())
            .unwrap_err()
            .0,
        412
    );
    assert_eq!(put(resume).unwrap_err().0, 412);
    assert!(s.sync().is_none());
    assert_eq!(s.server.take_deletes().len(), 2);
    assert!(list(root).unwrap().is_empty());
    assert_eq!(put(stale.clone()).unwrap_err().0, 412);
    assert!(s.sent().is_none());
    let mut fresh = current(root, &s.addr, id, choice);
    fresh.mask.moments.insert(s.id_of(PRIVATE));
    put(fresh).unwrap();
    let sent = s.sent().unwrap();
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    assert!(!sent.to_string().contains(PRIVATE));
    assert_eq!(put(stale).unwrap_err().0, 412);
    assert!(s.sent().is_none());
}

/// Write over the row while the clinic's line can't be read, from the rest.
fn compose_without_the_clinic(shared: &Shared, moments: Vec<ExperienceMoment>, now: &str) {
    let day = "facets/personal/activities/20261120.jsonl";
    let day = shared.root().join(day);
    let whole = std::fs::read_to_string(&day).unwrap();
    let lines = whole.lines().map(|line| match line.contains("act_clinic") {
        true => &line[..12],
        false => line,
    });
    std::fs::write(&day, lines.collect::<Vec<_>>().join("\n")).unwrap();
    let row = shared.row();
    let inputs = solstone_core_facets::experience_composition_inputs(shared.root(), &row).unwrap();
    std::fs::write(&day, whole).unwrap();
    assert_eq!(inputs.rewrite.untold_moments.len(), 1);
    let mut words = overview("Errands", "A day of errands.", &["Pharmacy"]);
    words.moments = moments;
    solstone_core_facets::apply_partly_composed_experience(
        shared.root(),
        &row,
        &inputs.rewrite,
        words,
        now,
    )
    .unwrap()
    .unwrap();
}

#[test]
fn a_shared_moment_stays_shared_when_its_activity_could_not_be_read() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    let sent = shared.sent().unwrap();
    assert_eq!(summaries(&sent), [PRIVATE, "Pharmacy stop"]);
    let again = moment("13:00", "13:30", "Pharmacy, then home", &shared.pharmacy);
    compose_without_the_clinic(&shared, vec![again], "2026-11-20T15:01:00Z");
    let sent = shared.sync().unwrap();
    assert_eq!(summaries(&sent), [PRIVATE, "Pharmacy, then home"]);
}

#[test]
fn a_share_that_waits_stops_sending_a_moment_after_a_possible_delete_in_its_stream() {
    // The owner looked at what the first rewrite kept, or that waits as well.
    for (reviewed, deleted) in [(true, false), (true, true), (false, false), (false, true)] {
        let shared = Shared::unwritten();
        let visit = |start, end| moment(start, end, PRIVATE, &shared.clinic);
        let stop = || moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
        shared.compose(
            overview(PRIVATE, PRIVATE, &["Pharmacy"]),
            vec![visit("11:00", "11:15"), stop()],
            "2026-11-20T14:01:00Z",
        );
        let first = shared.id_of(PRIVATE);
        let mut mask = Mask::default();
        mask.places.insert("Pharmacy".into());
        shared.save(mask.clone(), Some(shared.row().revision));
        // What the host has, which a sync that sends nothing leaves as it is.
        let mut host = shared.sent().unwrap();
        assert_eq!(summaries(&host), [PRIVATE, "Pharmacy stop"]);
        let again = |words: &str, now: &str| {
            let stop = moment("13:00", "13:30", words, &shared.pharmacy);
            compose_without_the_clinic(&shared, vec![stop], now);
        };
        // The earlier waiting copy can tell the same fact under another ID.
        shared.compose(
            overview(PRIVATE, PRIVATE, &["Pharmacy"]),
            vec![visit("11:16", "11:30"), stop()],
            "2026-11-20T15:01:00Z",
        );
        assert_ne!(shared.id_of(PRIVATE), first);
        if reviewed {
            shared.save(mask, Some(shared.row().revision));
            host = shared.sent().unwrap_or(host);
        }
        host = shared.sync().unwrap_or(host);
        assert_eq!(summaries(&host)[0], PRIVATE);
        assert_eq!(host["title"], PRIVATE);
        assert_eq!(host["summary"], PRIVATE);
        // An older delete could leave only a tombstone behind.
        if deleted {
            let gone = shared.root().join("chronicle/20261120/watch/110000_900");
            std::fs::create_dir_all(&gone).unwrap();
            std::fs::write(gone.join("tombstone.json"), "{}").unwrap();
        }
        again("Pharmacy, then a walk home", "2026-11-20T16:01:00Z");
        let row = shared.row();
        assert_eq!(row.moments.len(), if deleted { 1 } else { 2 });
        host = shared.sync().unwrap_or(host);
        assert!(summaries(&host).contains(&"Pharmacy stop"));
        let sent = shared.sync_again().expect("resend carries the safe moment");
        assert!(summaries(&sent).contains(&"Pharmacy stop"));
        assert_eq!(sent.to_string().contains(PRIVATE), !deleted);
        let told = host.to_string().contains(PRIVATE);
        assert_eq!(told, !deleted, "reviewed: {reviewed}");
    }
}

#[test]
fn a_waiting_copy_loses_a_known_deletion_even_without_a_moment_to_keep() {
    let shared = Shared::unwritten();
    // The unread clinic is on the watch. Only the input read ties this
    // mixed moment to the phone recording, which it never cites directly.
    let call = ActivityRef {
        stream: "phone".into(),
        id: "act_call".into(),
        ..shared.coffee.clone()
    };
    let segment = shared.root().join("chronicle/20261120/phone/090000_1800");
    std::fs::create_dir_all(&segment).unwrap();
    let row = json!({"id": call.id, "stream": call.stream, "activity": "social",
        "title": "Morning call", "segments": ["090000_1800"]});
    let _ = append_activity_record(
        shared.root(),
        "personal",
        "20261120",
        row.as_object().unwrap().clone(),
    )
    .unwrap();
    shared.change_activities(&[&call], &[], "2026-11-20T14:00:30Z");
    let mut visit = moment("09:00", "11:30", PRIVATE, &shared.clinic);
    visit.activity_refs.push(call);
    let stop = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
    shared.compose(
        overview(PRIVATE, PRIVATE, &["Pharmacy"]),
        vec![visit, stop.clone()],
        "2026-11-20T14:01:00Z",
    );
    shared.save(without_a_place(), Some(shared.row().revision));
    assert_eq!(
        summaries(&shared.sent().unwrap()),
        [PRIVATE, "Pharmacy stop"]
    );
    let row = shared.row();
    let line = shared.damages_the_line("act_clinic", b"{");
    std::fs::write(segment.join("tombstone.json"), "{}").unwrap();
    let inputs = solstone_core_facets::experience_composition_inputs(shared.root(), &row).unwrap();
    assert_eq!(inputs.rows.values().flatten().count(), 1);
    assert!(inputs.rewrite.untold_moments.is_empty());
    shared.puts_a_line(b"{", &line);
    let mut words = overview("", "", &[]);
    words.moments = vec![stop];
    solstone_core_facets::apply_partly_composed_experience(
        shared.root(),
        &row,
        &inputs.rewrite,
        words,
        "2026-11-20T15:01:00Z",
    )
    .unwrap()
    .unwrap();
    assert!(!shared.row().title.contains(PRIVATE));
    assert!(!shared.row().summary.contains(PRIVATE));
    for sent in [shared.sync().unwrap(), shared.sync_again().unwrap()] {
        assert_eq!(summaries(&sent), ["Pharmacy stop"]);
        assert!(!sent.to_string().contains(PRIVATE));
    }
}

#[test]
fn a_waiting_copy_can_cite_a_deleted_recording_under_another_activity() {
    for source in ["photos", "audio"] {
        let shared = Shared::unwritten();
        let stop = || moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
        let mut old = moment("10:00", "10:30", PRIVATE, &shared.pharmacy);
        let mut new = moment("11:00", "11:30", "A visit", &shared.clinic);
        // One version cites the recording, the other the picture. Two
        // identical media links would deliberately keep the same ID.
        new.segment_refs.push("20261120/photos/111500_0".into());
        if source == "photos" {
            old.media_refs.clone_from(&new.segment_refs);
        } else {
            old.segment_refs.push("20261120/audio/111500_0".into());
        }
        let overview = || overview("Errands", "A day of errands.", &["Pharmacy"]);
        shared.compose(overview(), vec![old, stop()], "2026-11-20T14:01:00Z");
        let first = shared.id_of(PRIVATE);
        shared.save(without_a_place(), Some(shared.row().revision));
        assert_eq!(
            summaries(&shared.sent().unwrap()),
            [PRIVATE, "Pharmacy stop"]
        );
        shared.compose(overview(), vec![new, stop()], "2026-11-20T15:01:00Z");
        assert_ne!(shared.id_of("A visit"), first);
        assert_eq!(
            summaries(&shared.sync_again().unwrap()),
            [PRIVATE, "Pharmacy stop"]
        );
        let gone = shared
            .root()
            .join("chronicle/20261120/photos/111500_0/tombstone.json");
        std::fs::write(gone, "{}").unwrap();
        compose_without_the_clinic(&shared, vec![stop()], "2026-11-20T16:01:00Z");
        for sent in [shared.sync().unwrap(), shared.sync_again().unwrap()] {
            assert_eq!(summaries(&sent), ["Pharmacy stop"]);
            assert!(!sent.to_string().contains(PRIVATE));
        }
    }
}

#[test]
fn a_left_out_moment_stays_out_when_only_half_of_it_could_be_read() {
    let shared = Shared::unwritten();
    let mut both = moment("11:00", "13:30", PRIVATE, &shared.clinic);
    both.activity_refs.push(shared.pharmacy.clone());
    shared.compose(
        overview("Errands", "A day of errands.", &["Pharmacy"]),
        vec![both],
        "2026-11-20T14:01:00Z",
    );
    let left_out = shared.id_of(PRIVATE);
    let mut mask = Mask::default();
    mask.moments.insert(left_out.clone());
    shared.save(mask, Some(shared.row().revision));
    assert!(summaries(&shared.sent().unwrap()).is_empty());

    // The half it could read isn't told again under a number that would go.
    let half = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
    compose_without_the_clinic(&shared, vec![half], "2026-11-20T15:01:00Z");
    assert_eq!(shared.row().moments.len(), 1);
    assert_eq!(shared.id_of(PRIVATE), left_out);
    let sent = shared.sync();
    assert!(sent.is_none_or(|sent| summaries(&sent).is_empty()));
}

/// The list of people and the names in the words are two things. A rewrite that isn't
/// told of someone takes them off the list, while a moment that stays still names them.
#[test]
fn a_left_out_person_stays_out_while_the_journal_is_not_told_of_them() {
    let shared = Shared::unwritten();
    let sam = shared.root().join("entities/sam");
    std::fs::create_dir_all(&sam).unwrap();
    let entity = json!({"id": "sam", "name": "Sam", "type": "Person"});
    std::fs::write(sam.join("entity.json"), entity.to_string()).unwrap();
    let with_sam = |summary: &str, now: &str| {
        let mut words = overview("Errands", "A day of errands.", &[]);
        words.entity_refs = vec!["sam".into()];
        let moments = vec![
            moment("11:00", "11:30", summary, &shared.clinic),
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy),
        ];
        shared.compose(words, moments, now);
    };
    let review = || {
        let mask = list(shared.root()).unwrap()[0].mask.clone();
        shared.save(mask, Some(shared.row().revision));
        shared.sent().unwrap()
    };
    let listed = || {
        let h = hydrate(shared.root(), &shared.addr).unwrap().unwrap();
        h.hydrated.people.len()
    };
    with_sam("Waited with Sam", "2026-11-20T14:01:00Z");
    let mut mask = Mask::default();
    mask.people.insert("sam".into());
    shared.save(mask, Some(shared.row().revision));
    let sent = shared.sent().unwrap();
    assert!(sent.get("people").is_none());
    assert_eq!(summaries(&sent), ["Waited with Sam", "Pharmacy stop"]);

    // Not on the list to review, but still left out of it, and in the words as before.
    let again = moment("13:00", "13:30", "Pharmacy, then home", &shared.pharmacy);
    compose_without_the_clinic(&shared, vec![again], "2026-11-20T15:01:00Z");
    assert_eq!(listed(), 0);
    let waits = shared.sync();
    assert!(waits.is_none_or(|sent| sent.get("people").is_none()));
    assert!(waiting(&shared.pending(), "people", "name").is_empty());
    let sent = review();
    assert!(sent.get("people").is_none());
    assert_eq!(summaries(&sent), ["Waited with Sam", "Pharmacy, then home"]);

    // Back on the list, and still left out. What says so in new words waits.
    with_sam("Sam came along", "2026-11-20T16:01:00Z");
    assert_eq!(listed(), 1);
    let sent = shared.sync();
    assert!(sent.is_none_or(|sent| !sent.to_string().contains("Sam came along")));
    let pending = shared.pending();
    assert!(waiting(&pending, "people", "name").is_empty());
    assert!(waiting(&pending, "moments", "summary").contains(&"Sam came along"));
    let sent = review();
    assert!(sent.get("people").is_none());
    assert_eq!(summaries(&sent), ["Sam came along", "Pharmacy stop"]);
}

#[test]
fn recovery_restores_the_unread_moment_but_a_late_partial_write_cannot() {
    let shared = Shared::written();
    shared.has_recordings(&[(CLINIC, "Doctor visit"), (PHARMACY, "Pharmacy stop")]);
    shared.save(without_a_place(), Some(shared.row().revision));
    assert!(shared.sent().unwrap().to_string().contains(PRIVATE));
    let old = shared.damages_the_line("act_clinic", b"{");
    let loaded = shared.row();
    let input =
        solstone_core_facets::experience_composition_inputs(shared.root(), &loaded).unwrap();
    assert_eq!(input.rewrite.untold_moments.len(), 1);
    let gone = shared.trashes(CLINIC);
    let words = overview("Errands", "A day of errands.", &[]);
    let late = solstone_core_facets::apply_partly_composed_experience(
        shared.root(),
        &loaded,
        &input.rewrite,
        words,
        "2026-11-20T15:01:00Z",
    )
    .unwrap();
    assert!(late.is_none());
    let sent = shared.sync_again().unwrap();
    assert_eq!(summaries(&sent), ["Pharmacy stop"]);
    assert!(!sent.to_string().contains(PRIVATE));
    shared.brings_back(&gone);
    shared.puts_a_line(b"{", &old);
    let stop = moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy);
    compose_without_the_clinic(&shared, vec![stop], "2026-11-20T16:01:00Z");
    assert_eq!(shared.id_of(PRIVATE), loaded.moments[0].id);
    let sent = shared.sync_again().unwrap();
    assert!(sent.to_string().contains(PRIVATE));
}

impl Shared {
    /// Save from a sheet that listed only the pharmacy.
    fn save_without_a_row_for_the_clinic(&self, tier: &str, mask: Mask) -> Value {
        self.save_from(tier, mask, [self.pharmacy.clone()].into())
    }

    fn save_from(&self, tier: &str, mask: Mask, listed: BTreeSet<ActivityRef>) -> Value {
        let session = self.session();
        let mut headings = headings_now(self.root(), &self.addr);
        headings.retain(|shown| tier == "full" && listed.contains(&shown.activity));
        let choice = Selection {
            tier: tier.into(),
            headings,
            listed: Some(listed),
            ..full(mask, Some(self.row().revision))
        };
        let (root, addr) = (self.root(), self.addr.clone());
        let choice = current(root, &addr, &self.link.id, choice);
        put_with(root, addr, &self.link.id, choice, deliver_for(&session)).unwrap()
    }
}

#[test]
fn the_only_row_on_the_sheet_disappeared_as_another_came_back() {
    let s = Shared::with_the_clinic_in_health();
    s.loses_the_clinic(Gone::Hidden);
    let rev = Some(s.row().revision);
    s.save(Mask::default(), rev);
    assert_eq!(headings(&s.sent().unwrap()), ["Pharmacy stop"]);
    let (root, id) = (s.root(), &s.link.id);
    let choice = current(root, &s.addr, id, full(Mask::default(), rev));
    let file = root.join("social/sent/experience-shares.json");
    let kept = std::fs::read(&file).unwrap();
    s.finds_the_clinic(Gone::Hidden);
    s.hides(&s.pharmacy, true, "2026-11-20T21:00:00Z");
    for link in [None, Some(id.as_str())] {
        assert_eq!(
            record(root, s.addr.clone(), link, choice.clone())
                .unwrap_err()
                .0,
            412
        );
    }
    let result = put_with(root, s.addr.clone(), id, choice, deliver_for(&s.session()));
    assert_eq!(result.unwrap_err().0, 412);
    assert_eq!(std::fs::read(&file).unwrap(), kept);
    assert!(s.server.take_deletes().is_empty());
    assert!(s.sent().is_none());
}

#[test]
fn an_activity_that_can_be_read_again_while_the_sheet_is_open_waits() {
    for gone in [Gone::Unread, Gone::Damaged, Gone::Hidden] {
        for mask in [Mask::default(), without_a_place()] {
            for shared_before in [false, true] {
                let at = format!("{gone:?} {shared_before} {}", mask.left_out());
                let shared = if shared_before {
                    Shared::without_a_row_for_the_clinic(gone, mask.clone())
                } else {
                    let shared = Shared::with_the_clinic_in_health();
                    shared.loses_the_clinic(gone);
                    shared
                };
                let opened_at = shared.row().revision;
                shared.finds_the_clinic(gone);
                assert_eq!(shared.row().revision, opened_at, "{at}");

                let choice = Selection {
                    listed: Some([shared.pharmacy.clone()].into()),
                    headings: headings_now(shared.root(), &shared.addr)
                        .into_iter()
                        .filter(|a| a.activity == shared.pharmacy)
                        .collect(),
                    ..full(mask.clone(), Some(opened_at))
                };
                let id = &shared.link.id;
                let choice = current(shared.root(), &shared.addr, id, choice);
                let preview = record(shared.root(), shared.addr.clone(), Some(id), choice).unwrap();
                assert_eq!(headings(&preview), ["Pharmacy stop"], "{at}");
                shared.save_without_a_row_for_the_clinic("full", mask.clone());
                let sent = shared.sent();
                assert_eq!(sent.is_none(), shared_before, "{at}: {sent:?}");
                if let Some(sent) = sent {
                    assert_eq!(headings(&sent), ["Pharmacy stop"], "{at}");
                }
                shared.asks_about_the_clinic();
                assert!(shared.sync().is_none(), "{at}");
                shared.asks_about_the_clinic();

                assert_eq!(
                    headings(&shared.sync_again().unwrap()),
                    ["Pharmacy stop"],
                    "{at}"
                );
                shared.asks_about_the_clinic();

                // Opened again it has a row, and goes.
                shared.save(mask.clone(), Some(opened_at));
                let sent = shared.sent().expect("the clinic goes");
                assert_eq!(headings(&sent), ["Doctor visit", "Pharmacy stop"], "{at}");
                assert!(shared.pending().is_null(), "{at}");
            }
        }
    }
}

#[test]
fn an_activity_left_out_before_stays_out_when_it_can_be_read_again_while_the_sheet_is_open() {
    let shared = Shared::with_the_clinic_in_health();
    let mut mask = Mask::default();
    mask.activities.insert(shared.clinic.clone());
    shared.save(mask.clone(), Some(shared.row().revision));
    assert_eq!(headings(&shared.sent().unwrap()), ["Pharmacy stop"]);
    shared.loses_the_clinic(Gone::Unread);
    shared.sync();
    shared.finds_the_clinic(Gone::Unread);
    // They leave out a place too, on a sheet with no row for the clinic.
    mask.places = without_a_place().places;
    shared.save_without_a_row_for_the_clinic("full", mask.clone());
    let sent = shared.sent().or_else(|| shared.sync()).unwrap();
    assert_eq!(headings(&sent), ["Pharmacy stop"]);
    assert!(shared.sync().is_none());
    // Nor does it go once they leave out nothing, on another such sheet.
    shared.save_without_a_row_for_the_clinic("full", Mask::default());
    let sent = shared.sent().or_else(|| shared.sync());
    assert!(sent.is_none_or(|sent| headings(&sent) == ["Pharmacy stop"]));
    shared.asks_about_the_clinic();
}

#[test]
fn sharing_more_later_goes_by_what_that_sheet_was_made_from() {
    // Where activities don't go, a sheet has no rows for them.
    for tier in ["overview", "moments"] {
        for (gone, knew_of_it) in [
            (Gone::Hidden, true),
            (Gone::Hidden, false),
            (Gone::Unread, true),
            (Gone::Unread, false),
        ] {
            let at = format!("{tier} {gone:?} {knew_of_it}");
            let shared = Shared::with_the_clinic_in_health();
            if knew_of_it {
                let all = [&shared.clinic, &shared.pharmacy].map(Clone::clone);
                shared.save_from(tier, Mask::default(), all.into());
            }
            shared.loses_the_clinic(gone);
            if !knew_of_it {
                shared.save_without_a_row_for_the_clinic(tier, Mask::default());
            }
            let sent = shared.sent().unwrap();
            assert!(
                sent.get("activities").is_none_or(|all| *all == json!([])),
                "{at}"
            );
            shared.finds_the_clinic(gone);

            // The sheet that shares it all was opened before that.
            shared.save_without_a_row_for_the_clinic("full", Mask::default());
            let sent = shared.sent().unwrap();
            assert_eq!(headings(&sent), ["Pharmacy stop"], "{at}");
            shared.asks_about_the_clinic();
            // Opened again it has a row for it.
            shared.save(Mask::default(), Some(shared.row().revision));
            let sent = shared.sent().unwrap();
            assert_eq!(headings(&sent), ["Doctor visit", "Pharmacy stop"], "{at}");
            assert!(shared.pending().is_null(), "{at}");
        }
    }
}

/// A line that isn't text, at the end of a day that otherwise reads.
fn adds_a_line_that_is_not_text(day: &std::path::Path) {
    let mut lines = std::fs::read(day).unwrap();
    lines.extend_from_slice(b"\xff\xfe not text\n");
    std::fs::write(day, lines).unwrap();
}

#[test]
fn an_older_share_waits_for_what_only_this_journal_can_read() {
    // Nothing is repaired: this journal reads a day the one that saved it couldn't.
    for (shown, with_headings) in [(false, true), (false, false), (true, false)] {
        let shared = if shown {
            let shared = Shared::with_the_clinic_in_health();
            shared.save(Mask::default(), Some(shared.row().revision));
            shared.sent();
            shared.loses_the_clinic(Gone::Unread);
            shared.sync();
            shared
        } else {
            Shared::without_a_row_for_the_clinic(Gone::Unread, Mask::default())
        };
        shared.kept_by_an_older_journal(with_headings);
        shared.finds_the_clinic(Gone::Unread);
        adds_a_line_that_is_not_text(&shared.clinic_day().0);
        shared.asks_about_the_clinic();
        let sent = shared.sync();
        assert!(sent.is_none(), "{shown} {with_headings}: {sent:?}");
        shared.asks_about_the_clinic();
        assert!(shared.sync().is_none());
    }
}

#[test]
fn an_older_share_goes_back_whole_when_only_this_journal_can_read_its_day() {
    let shared = Shared::written();
    shared.save(Mask::default(), Some(shared.row().revision));
    let before = shared.sent().unwrap();
    let day = shared
        .root()
        .join("facets/personal/activities/20261120.jsonl");
    let kept = shared.root().join("kept.jsonl");
    std::fs::rename(&day, &kept).unwrap();
    std::fs::create_dir(&day).unwrap();
    shared.sync();
    shared.kept_by_an_older_journal(false);
    std::fs::remove_dir(&day).unwrap();
    std::fs::rename(kept, &day).unwrap();
    adds_a_line_that_is_not_text(&day);
    let sent = shared.sync().expect("it goes back");
    assert_eq!(sent["activities"], before["activities"]);
    assert!(shared.pending().is_null());
}

#[test]
fn an_older_share_waits_for_one_hidden_in_a_day_only_this_journal_can_read() {
    for with_headings in [true, false] {
        let shared = Shared::written();
        shared.hides(&shared.clinic, true, "2026-11-20T14:04:00Z");
        shared.save(Mask::default(), Some(shared.row().revision));
        assert_eq!(headings(&shared.sent().unwrap()), ["Pharmacy stop"]);
        shared.kept_by_an_older_journal(with_headings);
        let day = "facets/personal/activities/20261120.jsonl";
        adds_a_line_that_is_not_text(&shared.root().join(day));
        shared.sync();
        // As the owner shows it again, by hand: a change to a day with such a line
        // isn't what this is about.
        let rows = std::fs::read(shared.root().join(day)).unwrap();
        let shown: Vec<u8> = rows
            .split_inclusive(|byte| *byte == b'\n')
            .flat_map(|line| match serde_json::from_slice::<Value>(line) {
                Ok(mut row) => {
                    row.as_object_mut().unwrap().remove("hidden");
                    format!("{row}\n").into_bytes()
                }
                Err(_) => line.to_vec(),
            })
            .collect();
        std::fs::write(shared.root().join(day), shown).unwrap();
        let sent = shared.sync();
        assert!(sent.is_none(), "{with_headings}: {sent:?}");
        shared.asks_about_the_clinic();
    }
}

/// The end of the clinic visit, and of the pharmacy stop after it.
const CLINIC_ENDS: &str = "2026-11-20T11:30:00Z";
const PHARMACY_ENDS: &str = "2026-11-20T13:30:00Z";
const TIERS: [&str; 3] = ["overview", "moments", "full"];

impl Shared {
    /// The clinic and the pharmacy, with a moment of only one of them.
    fn telling_only_of(act: &str) -> Self {
        let shared = Self::unwritten();
        let of = if act == "clinic" {
            moment("11:00", "11:30", "A checkup", &shared.clinic)
        } else {
            moment("13:00", "13:30", "Pharmacy stop", &shared.pharmacy)
        };
        shared.compose(
            overview("Errands", "A day of errands.", &[]),
            vec![of],
            "2026-11-20T14:01:00Z",
        );
        shared
    }

    fn shares(&self, tier: &str, mask: Mask) -> Result<Value, Error> {
        let session = self.session();
        let choice = Selection {
            tier: tier.into(),
            headings: headings_now(self.root(), &self.addr),
            ..full(mask, Some(self.row().revision))
        };
        let choice = current(self.root(), &self.addr, &self.link.id, choice);
        let deliver = deliver_for(&session);
        put_with(
            self.root(),
            self.addr.clone(),
            &self.link.id,
            choice,
            deliver,
        )
    }

    fn but(act: &ActivityRef) -> Mask {
        let mut mask = Mask::default();
        mask.activities.insert(act.clone());
        mask
    }
}

fn spans(sent: &Value) -> [&str; 2] {
    ["startedAt", "endedAt"].map(|at| sent[at].as_str().unwrap_or_default())
}

#[test]
fn a_share_does_not_tell_when_an_activity_hidden_before_it_was() {
    for tier in TIERS {
        let shared = Shared::telling_only_of("pharmacy");
        shared.hides(&shared.clinic, true, "2026-11-20T14:02:00Z");
        shared.shares(tier, Mask::default()).unwrap();
        let sent = shared.sent().expect("the pharmacy goes");
        assert_eq!(spans(&sent), [PHARMACY_AT, PHARMACY_ENDS], "{tier}");
    }
}

#[test]
fn a_share_does_not_tell_when_a_later_activity_hidden_before_it_ended() {
    for tier in TIERS {
        let shared = Shared::telling_only_of("clinic");
        shared.hides(&shared.pharmacy, true, "2026-11-20T14:02:00Z");
        shared.shares(tier, Mask::default()).unwrap();
        let sent = shared.sent().expect("the clinic goes");
        assert_eq!(spans(&sent), [CLINIC_AT, CLINIC_ENDS], "{tier}");
    }
}

#[test]
fn hiding_an_activity_takes_its_times_out_of_a_share_until_it_is_shown_again() {
    let shared = Shared::telling_only_of("pharmacy");
    shared.shares("full", Mask::default()).unwrap();
    let sent = shared.sent().expect("both go");
    assert_eq!(spans(&sent), [CLINIC_AT, PHARMACY_ENDS]);
    let stored = shared.row();

    shared.hides(&shared.clinic, true, "2026-11-20T15:00:00Z");
    let sent = shared.sync().expect("the clinic is taken out of the copy");
    assert_eq!(spans(&sent), [PHARMACY_AT, PHARMACY_ENDS]);
    assert!(shared.sync().is_none(), "nothing changed since");

    shared.hides(&shared.clinic, false, "2026-11-20T15:10:00Z");
    let sent = shared.sync().expect("the clinic goes back");
    assert_eq!(spans(&sent), [CLINIC_AT, PHARMACY_ENDS]);
    assert_eq!(shared.row(), stored, "the owner's own times stay");
}

#[test]
fn a_share_does_not_tell_when_an_activity_the_owner_left_out_was() {
    let shared = Shared::telling_only_of("pharmacy");
    shared.shares("full", Shared::but(&shared.clinic)).unwrap();
    let sent = shared.sent().expect("the pharmacy goes");
    assert_eq!(headings(&sent), ["Pharmacy stop"]);
    assert_eq!(spans(&sent), [PHARMACY_AT, PHARMACY_ENDS]);
}

/// Every tier counts the activities, though only the fullest sends them. A moment counts
/// where it goes.
#[test]
fn a_share_is_timed_by_its_activities_and_only_the_moments_that_go() {
    let set_out = "2026-11-20T10:00:00Z";
    for (tier, left_out, starts) in [
        ("overview", false, CLINIC_AT),
        ("moments", false, set_out),
        ("full", false, set_out),
        ("moments", true, CLINIC_AT),
        ("full", true, CLINIC_AT),
    ] {
        let shared = Shared::unwritten();
        let moments = vec![moment("10:00", "10:15", "Set out", &shared.clinic)];
        let words = overview("Errands", "A day of errands.", &[]);
        shared.compose(words, moments, "2026-11-20T14:01:00Z");
        let mut mask = Mask::default();
        if left_out {
            mask.moments.insert(shared.id_of("Set out"));
        }
        shared.shares(tier, mask).unwrap();
        let sent = shared.sent().expect("it goes");
        assert_eq!(spans(&sent), [starts, PHARMACY_ENDS], "{tier} {left_out}");
    }
}

#[test]
fn a_share_with_every_activity_hidden_is_taken_back_and_returns_when_one_is_shown() {
    let shared = Shared::telling_only_of("pharmacy");
    shared.shares("full", Mask::default()).unwrap();
    shared.sent().expect("both go");
    for act in [&shared.clinic, &shared.pharmacy] {
        shared.hides(act, true, "2026-11-20T15:00:00Z");
    }
    assert!(shared.sync().is_none());
    assert_eq!(shared.server.take_deletes().len(), 1);
    shared.hides(&shared.pharmacy, false, "2026-11-20T15:10:00Z");
    let sent = shared.sync().expect("the pharmacy goes back");
    assert_eq!(spans(&sent), [PHARMACY_AT, PHARMACY_ENDS]);
}

/// Hiding an activity doesn't take back a moment about it, so while that goes its time does.
#[test]
fn a_moment_that_goes_counts_after_its_activity_is_hidden() {
    let shared = Shared::written();
    shared.shares("full", Mask::default()).unwrap();
    shared.sent().expect("both go");
    shared.hides(&shared.clinic, true, "2026-11-20T15:00:00Z");
    let sent = shared.sync().expect("the clinic is taken out of the copy");
    assert_eq!(headings(&sent), ["Pharmacy stop"]);
    assert_eq!(summaries(&sent), [PRIVATE, "Pharmacy stop"]);
    assert_eq!(spans(&sent), [CLINIC_AT, PHARMACY_ENDS]);

    let mut mask = Mask::default();
    mask.moments.insert(shared.id_of(PRIVATE));
    shared.shares("full", mask).unwrap();
    let sent = shared.sent().expect("the moment is taken out of the copy");
    assert_eq!(spans(&sent), [PHARMACY_AT, PHARMACY_ENDS]);
}

/// With no activity and no moment to go, no time the owner left out is told instead.
#[test]
fn a_share_with_every_activity_left_out_tells_only_its_day() {
    for tier in TIERS {
        let shared = Shared::telling_only_of("pharmacy");
        let mut mask = Shared::but(&shared.clinic);
        mask.activities.insert(shared.pharmacy.clone());
        mask.moments.insert(shared.id_of("Pharmacy stop"));
        shared.shares(tier, mask).unwrap();
        let sent = shared.sent().expect("the title and the summary go");
        assert_eq!(spans(&sent), ["2026-11-20T12:00:00Z", ""], "{tier}");
        assert!(crate::received::is_valid_experience_record(&sent), "{tier}");
    }
}
