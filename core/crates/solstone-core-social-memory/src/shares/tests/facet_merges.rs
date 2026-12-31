// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner shared stays shared when its facet is merged into another, and no
//! more than that goes.

use super::*;
use solstone_core_facets::{SharesMove, create_owner_experience, save_moved_experiences};

use crate::store::{share_activity, sync_shares};

const DAY: &str = "20261120";
const OTHER: &str = "Coffee with somebody else";

pub(super) type Sent = (Vec<(String, Value)>, Vec<String>);

/// The facets `personal`, `family` and `club`, and somebody to share with.
pub(super) struct Journal {
    dir: tempfile::TempDir,
    server: MockSpaceServer,
    key: DpopKeyPair,
    link: Link,
    pub(super) coffee: ActivityRef,
    clinic: ActivityRef,
    pharmacy: ActivityRef,
}

impl Journal {
    pub(super) fn new() -> Self {
        let (dir, link, _, coffee, clinic, pharmacy) = setup_journal();
        for facet in ["family", "club"] {
            create_facet(dir.path(), facet, facet, facet, "#6366f1", "p", None).unwrap();
        }
        Self {
            dir,
            server: MockSpaceServer::new(),
            key: DpopKeyPair::generate().unwrap(),
            link,
            coffee,
            clinic,
            pharmacy,
        }
    }

    pub(super) fn root(&self) -> &Path {
        self.dir.path()
    }

    pub(super) fn session(&self) -> Session<'_> {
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

    pub(super) fn add(&self, facet: &str, id: &str, title: &str, segment: &str) -> ActivityRef {
        let row = json!({
            "id": id, "stream": "watch", "activity": "social", "title": title,
            "description": format!("Details of {title}"), "segments": [segment],
        });
        let _ = append_activity_record(self.root(), facet, DAY, row.as_object().unwrap().clone())
            .unwrap();
        let recorded = self.root().join("chronicle").join(DAY).join("watch");
        std::fs::create_dir_all(recorded.join(segment)).unwrap();
        ActivityRef {
            id: id.into(),
            ..self.coffee.clone()
        }
    }

    pub(super) fn create(&self, facet: &str, title: &str, activities: Vec<ActivityRef>) -> Address {
        let row = create_owner_experience(
            self.root(),
            facet,
            activities,
            Some(title.into()),
            None,
            "owner:create",
            "2026-11-20T21:00:00Z",
        )
        .unwrap();
        Address {
            facet: facet.into(),
            anchor_day: row.anchor_day,
            exp_id: row.id,
        }
    }

    /// The owner saves the sheet with everything ticked but `left_out`.
    pub(super) fn share(&self, address: &Address, left_out: &[ActivityRef]) {
        let mask = Mask {
            activities: left_out.iter().cloned().collect(),
            ..Mask::default()
        };
        let row = hydrate(self.root(), address).unwrap().unwrap();
        let shown = Selection {
            headings: headings_now(self.root(), address),
            ..full(mask, Some(row.experience.revision))
        };
        put_with(
            self.root(),
            address.clone(),
            &self.link.id,
            current(self.root(), address, &self.link.id, shown),
            deliver_for(&self.session()),
        )
        .unwrap();
    }

    pub(super) fn sent(&self) -> Sent {
        (self.server.take_writes(), self.server.take_deletes())
    }

    pub(super) fn sync(&self) -> Sent {
        sync_all_with(self.root(), &self.session());
        self.sent()
    }

    /// What the sheet says waits for the owner.
    pub(super) fn waiting(&self, address: &Address) -> String {
        let row = hydrate(self.root(), address).unwrap();
        let all = list(self.root()).unwrap();
        let share = all.iter().find(|share| share.address == *address).unwrap();
        share.view_with(self.root(), row.as_ref())["pending"].to_string()
    }

    /// `personal` is merged into `family`, by the steps the journal's own merge takes.
    pub(super) fn merge(&self) {
        let facets = self.root().join("facets");
        let (from, into) = (facets.join("personal"), facets.join("family"));
        let mut shares = SharesMove::prepare(self.root(), "personal", "family").unwrap();
        for folder in ["activities", "experiences"] {
            let day = Path::new(folder).join(format!("{DAY}.jsonl"));
            let read = |facet: &Path| std::fs::read_to_string(facet.join(&day)).unwrap_or_default();
            let id = |row: &str| serde_json::from_str::<Value>(row).unwrap()["id"].clone();
            let mut rows = read(&into);
            // One row for an id, and the one that was there is kept.
            let kept: Vec<Value> = rows.lines().map(id).collect();
            for row in read(&from).lines().filter(|row| !kept.contains(&id(row))) {
                rows.push_str(row);
                rows.push('\n');
            }
            std::fs::create_dir_all(into.join(folder)).unwrap();
            std::fs::write(into.join(&day), rows).unwrap();
        }
        let id = |facet: &Path| {
            let declaration = std::fs::read(facet.join("facet.json")).unwrap();
            serde_json::from_slice::<Value>(&declaration).unwrap()["id"].clone()
        };
        let retired = json!({"names": {"personal": {
            "state": "merged", "id": id(&from), "successor": id(&into),
        }}});
        std::fs::write(facets.join("retired.json"), retired.to_string()).unwrap();
        std::fs::remove_dir_all(&from).unwrap();
        shares.save().unwrap();
        save_moved_experiences(self.root(), "personal", "family").unwrap();
    }
}

fn of(facet: &str, act: &ActivityRef) -> ActivityRef {
    ActivityRef {
        facet: Some(facet.into()),
        ..act.clone()
    }
}

fn now_in(facet: &str, address: &Address) -> Address {
    Address {
        facet: facet.into(),
        ..address.clone()
    }
}

#[test]
fn a_facet_merge_sends_nobody_anything() {
    let journal = Journal::new();
    let supper = journal.add("family", "act_supper", "Family supper", "190000_1800");
    let chess = journal.add("club", "act_chess", "Chess night", "200000_1800");
    let soup = journal.add("family", "act_soup", "Soup at home", "180000_1800");
    let soup = of("family", &soup);
    let held = vec![journal.coffee.clone(), soup.clone()];
    let coffee = journal.create("personal", "A morning", held);
    let pharmacy = of("personal", &journal.pharmacy);
    let supper = journal.create("family", "An evening", vec![supper, pharmacy.clone()]);
    let clinic = of("personal", &journal.clinic);
    let chess = journal.create("club", "A club night", vec![chess, clinic.clone()]);
    journal.share(&coffee, &[soup]);
    journal.share(&supper, &[pharmacy]);
    journal.share(&chess, &[clinic]);
    assert_eq!(journal.sent().0.len(), 3);
    assert_eq!(journal.sync(), Sent::default());
    let digests = || {
        let all = list(journal.root()).unwrap();
        all.into_iter()
            .map(|share| share.digest)
            .collect::<Vec<_>>()
    };
    let before = digests();

    journal.merge();

    assert_eq!(journal.sync(), Sent::default());
    assert_eq!(digests(), before);
    // Each still follows what the owner changes, and what they left out stays out.
    for (address, has, hasnt) in [
        (now_in("family", &coffee), "Morning coffee", "Soup at home"),
        (supper, "Family supper", "Pharmacy stop"),
        (chess, "Chess night", "Doctor visit"),
    ] {
        update_experience_direct(
            journal.root(),
            &address.facet,
            DAY,
            &address.exp_id,
            ExperienceDirectPatch {
                title: Some("What a day".into()),
                ..Default::default()
            },
            "owner:web",
            "2026-11-20T22:00:00Z",
        )
        .unwrap();
        let (writes, deletes) = journal.sync();
        assert_eq!((writes.len(), deletes.len()), (1, 0), "{has}");
        let sent = writes[0].1.to_string();
        assert!(sent.contains("What a day") && sent.contains(has), "{sent}");
        assert!(!sent.contains(hasnt), "{sent}");
    }
}

/// One recording filed in two facets gives each an activity by the same name, and the
/// merge keeps the one that was there.
#[test]
fn an_activity_a_merge_puts_under_a_shared_name_waits_for_the_owner() {
    for gone in [false, true] {
        let journal = Journal::new();
        let chess = journal.add("club", "act_chess", "Chess night", "200000_1800");
        journal.add("family", "act_coffee", OTHER, "090000_1800");
        let coffee = journal.create("personal", "A morning", vec![journal.coffee.clone()]);
        let across = of("personal", &journal.coffee);
        let chess = journal.create("club", "A club night", vec![chess, across]);
        journal.share(&coffee, &[]);
        journal.share(&chess, &[]);
        assert_eq!(journal.sent().0.len(), 2);
        if gone {
            // It was already missing from both when the facets were merged.
            let day = journal
                .root()
                .join("facets")
                .join("personal")
                .join("activities");
            std::fs::write(day.join(format!("{DAY}.jsonl")), "").unwrap();
            journal.sync();
        }

        journal.merge();

        let coffee = now_in("family", &coffee);
        let (writes, _) = journal.sync();
        for (_, record) in writes {
            let sent = record.to_string();
            assert!(
                sent.contains("Chess night") && !sent.contains(OTHER),
                "{sent}"
            );
        }
        for address in [&coffee, &chess] {
            assert!(journal.waiting(address).contains(OTHER), "{gone}");
        }

        // Saved without it, it stays out. Ticked, it goes.
        journal.share(&chess, &[of("family", &journal.coffee)]);
        journal.share(&coffee, &[]);
        let (writes, _) = journal.sent();
        let sent: String = writes
            .iter()
            .map(|(_, record)| record.to_string())
            .collect();
        assert!(sent.contains(OTHER), "{sent}");
        let club = list(journal.root()).unwrap();
        let club = club.iter().find(|share| share.address == chess).unwrap();
        assert!(!club.mask.activities.is_empty());
        assert!(!writes.iter().any(|(_, record)| {
            let sent = record.to_string();
            sent.contains("Chess night") && sent.contains(OTHER)
        }));
        assert_eq!(journal.sync(), Sent::default());
    }
}

#[test]
fn an_activity_shared_by_itself_stays_shared_when_its_facet_is_merged() {
    let now: Timestamp = "2026-11-20T22:00:00Z".parse().unwrap();
    for replaced in [false, true] {
        let journal = Journal::new();
        if replaced {
            journal.add("family", "act_coffee", OTHER, "090000_1800");
        }
        let activity = crate::record::ActivityRef {
            facet: "personal".into(),
            day: DAY.into(),
            id: "act_coffee".into(),
        };
        let session = journal.session();
        share_activity(
            journal.root(),
            &session,
            &activity,
            &journal.link.space,
            now,
        )
        .unwrap();
        assert_eq!(journal.sent().0.len(), 1);

        journal.merge();

        let report = sync_shares(journal.root(), &session, now).unwrap();
        // The one it was made from is gone when the other facet's is kept.
        let expected = if replaced { (0, 1) } else { (1, 0) };
        assert_eq!((report.unchanged, report.removed), expected);
        assert_eq!(journal.sent().0, []);
    }
}

/// A copied facet folder gives both facets the same experience, and one person can
/// have been sent both.
#[test]
fn what_one_person_was_sent_from_both_facets_can_still_be_taken_back() {
    let journal = Journal::new();
    let coffee = journal.create("personal", "A morning", vec![journal.coffee.clone()]);
    let copy = now_in("family", &coffee);
    let facets = journal.root().join("facets");
    for folder in ["activities", "experiences"] {
        let day = Path::new(folder).join(format!("{DAY}.jsonl"));
        let rows = std::fs::read_to_string(facets.join("personal").join(&day)).unwrap();
        std::fs::create_dir_all(facets.join("family").join(folder)).unwrap();
        let rows = rows.replace("\"personal\"", "\"family\"");
        std::fs::write(facets.join("family").join(&day), rows).unwrap();
    }
    journal.share(&coffee, &[]);
    journal.share(&copy, &[]);
    assert_eq!(journal.sent().0.len(), 2);

    journal.merge();

    // Each copy is taken back by its own key.
    let out = || {
        let all = list(journal.root()).unwrap().into_iter();
        let out = all.filter(|share| share.digest.is_some());
        out.map(|share| (share.address, share.rkey))
            .collect::<Vec<_>>()
    };
    let both = out();
    assert_eq!(both.len(), 2);
    assert_ne!(both[0].1, both[1].1);

    // The merged facet's experience is gone, and what was sent of it.
    let (writes, deletes) = journal.sync();
    assert_eq!((writes.len(), deletes.len()), (0, 1));
    let left = out();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].0, copy);
    assert!(both.contains(&left[0]));

    // The owner stops sharing the one that is left.
    let mut all = list(journal.root()).unwrap();
    let kept = all.iter_mut().find(|share| share.address == copy).unwrap();
    kept.remove = true;
    save(journal.root(), &all).unwrap();
    let (writes, deletes) = journal.sync();
    assert_eq!((writes.len(), deletes.len()), (0, 1));
    assert_eq!(out(), []);
    assert_eq!(journal.sync(), Sent::default());
}
