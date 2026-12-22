// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who each page names a recording's lines as. The four places that show a
//! line, and the count of named lines, agree in every state the owner's saved
//! voice can be in.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use axum::http::StatusCode;
use serde_json::{Value, json};
use solstone_core_convey_shell::router;

use super::speakers_attribution_routes::{Journal, call, get, unit};

const DAY: &str = "20260808";

/// One recording for each kind of line, named by its key.
const OWNER_VOICE: &str = "120000_1";
const MERGED_INTO_OWNER: &str = "120100_1";
const OWNER_BY_HAND: &str = "120200_1";
const ADA_VOICE: &str = "120300_1";
const ADA_BY_HAND: &str = "120400_1";
const MAYBE_ADA: &str = "120500_1";
const MAYBE_OWNER: &str = "120600_1";
const BLOCKED_BY_HAND: &str = "120700_1";
const UNNAMED_PERSON: &str = "120800_1";
/// A suggestion as older recordings store it: in the speaker field.
const MAYBE_ADA_STORED: &str = "120900_1";

const LINES: [&str; 10] = [
    OWNER_VOICE,
    MERGED_INTO_OWNER,
    OWNER_BY_HAND,
    ADA_VOICE,
    ADA_BY_HAND,
    MAYBE_ADA,
    MAYBE_OWNER,
    BLOCKED_BY_HAND,
    UNNAMED_PERSON,
    MAYBE_ADA_STORED,
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Owner {
    VoiceSaved,
    VoiceMissing,
    VoiceUnreadable,
    /// Nobody is marked as the owner.
    None,
    /// Two people are, so neither is admitted.
    Two,
}

const STATES: [Owner; 5] = [
    Owner::VoiceSaved,
    Owner::VoiceMissing,
    Owner::VoiceUnreadable,
    Owner::None,
    Owner::Two,
];

fn journal(owner: Owner) -> Journal {
    let journal = Journal::new();
    journal.entity("owner", true);
    if owner != Owner::VoiceMissing {
        journal.owner_centroid();
    }
    match owner {
        Owner::VoiceUnreadable => fs::write(
            journal.0.join("entities/owner/owner_centroid.npz"),
            b"damaged",
        )
        .unwrap(),
        Owner::None => journal.entity("owner", false),
        Owner::Two => journal.entity("other-owner", true),
        _ => {}
    }
    journal.entity("ada", false);
    journal.entity_value("quinn", json!({"id":"quinn","type":"Person"}));
    journal.entity_value(
        "blocked",
        json!({"id":"blocked","name":"blocked","type":"Person","blocked":true}),
    );
    let matched = |speaker: &str, method: &str| json!({"sentence_id":1,"speaker":speaker,"method":method,"confidence":"high","attribution_policy":2});
    let by_hand = |speaker: &str| json!({"sentence_id":1,"speaker":speaker,"method":"user_assigned","confidence":"high"});
    let maybe = |candidate: &str, method: &str| json!({"sentence_id":1,"candidate":candidate,"method":method,"confidence":"medium","attribution_policy":2});
    for (key, row) in [
        (OWNER_VOICE, matched("owner", "owner_centroid")),
        (MERGED_INTO_OWNER, matched("owner", "acoustic")),
        (OWNER_BY_HAND, by_hand("owner")),
        (ADA_VOICE, matched("ada", "acoustic")),
        (ADA_BY_HAND, by_hand("ada")),
        (MAYBE_ADA, maybe("ada", "acoustic")),
        (MAYBE_OWNER, maybe("owner", "owner_centroid")),
        (BLOCKED_BY_HAND, by_hand("blocked")),
        (UNNAMED_PERSON, matched("quinn", "acoustic")),
        (
            MAYBE_ADA_STORED,
            json!({"sentence_id":1,"speaker":"ada","method":"acoustic","confidence":"medium"}),
        ),
    ] {
        journal.segment_at(
            key,
            json!({"source":"audio","labels":[row]}),
            unit(1.0, 0.0),
        );
    }
    journal
}

/// Who each line is named as.
fn expected(owner: Owner) -> BTreeMap<&'static str, &'static str> {
    let mut named = BTreeMap::from([
        (OWNER_BY_HAND, "owner"),
        (ADA_VOICE, "ada"),
        (ADA_BY_HAND, "ada"),
        (UNNAMED_PERSON, "quinn"),
    ]);
    match owner {
        Owner::VoiceSaved => {
            named.insert(OWNER_VOICE, "owner");
        }
        Owner::VoiceMissing | Owner::VoiceUnreadable => {}
        // With no owner, this person is one of the people a voice can match.
        Owner::None | Owner::Two => {
            named.insert(MERGED_INTO_OWNER, "owner");
        }
    }
    named
}

fn one_owner(owner: Owner) -> bool {
    !matches!(owner, Owner::None | Owner::Two)
}

async fn read(journal: &Journal, path: &str) -> Value {
    let (status, value) = get(router(journal.0.clone()), path).await;
    assert_eq!(status, StatusCode::OK, "{path}: {value}");
    value
}

#[tokio::test]
async fn the_transcript_page_names_a_line_by_the_shared_rule() {
    for owner in STATES {
        let journal = journal(owner);
        let expected = expected(owner);
        for key in LINES {
            let page = read(
                &journal,
                &format!("/app/transcripts/api/segment/{DAY}/main/{key}?stream_layout=named"),
            )
            .await;
            let line = page["chunks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|chunk| chunk["sentence_id"] == 1)
                .unwrap();
            let label = &line["speaker_label"];
            assert_eq!(
                label["entity_id"].as_str(),
                expected.get(key).copied(),
                "{owner:?} {key}"
            );
            if let Some(named) = expected.get(key) {
                assert_eq!(label["name"], *named, "{owner:?} {key}");
                assert_eq!(
                    label["is_owner"],
                    one_owner(owner) && *named == "owner",
                    "{owner:?} {key}"
                );
            }
            let (candidate, is_owner) = match key {
                MAYBE_ADA | MAYBE_ADA_STORED => (Some("ada"), Some(false)),
                MAYBE_OWNER => (Some("owner"), Some(one_owner(owner))),
                _ => (None, None),
            };
            let suggestion = &line["speaker_candidate"];
            assert_eq!(
                suggestion["entity_id"].as_str(),
                candidate,
                "{owner:?} {key}"
            );
            assert_eq!(
                suggestion["is_owner"].as_bool(),
                is_owner,
                "{owner:?} {key}"
            );
        }
    }
}

#[tokio::test]
async fn the_review_list_names_a_line_by_the_shared_rule() {
    for owner in STATES {
        let journal = journal(owner);
        let expected = expected(owner);
        for key in LINES {
            let review = read(
                &journal,
                &format!("/app/speakers/api/review/{DAY}/main/{key}/audio?stream_layout=named"),
            )
            .await;
            let line = &review["sentences"][0];
            let named = expected.get(key).copied();
            assert_eq!(line["speaker_entity_id"].as_str(), named, "{owner:?} {key}");
            assert_eq!(line["speaker_name"].as_str(), named, "{owner:?} {key}");
            assert_eq!(
                line["is_owner"],
                one_owner(owner) && named == Some("owner"),
                "{owner:?} {key}"
            );
            let (candidate, is_owner) = match key {
                MAYBE_ADA | MAYBE_ADA_STORED => (Some("ada"), Some(false)),
                MAYBE_OWNER => (Some("owner"), Some(one_owner(owner))),
                _ => (None, None),
            };
            let suggestion = &line["candidate"];
            assert_eq!(
                suggestion["entity_id"].as_str(),
                candidate,
                "{owner:?} {key}"
            );
            assert_eq!(
                suggestion["is_owner"].as_bool(),
                is_owner,
                "{owner:?} {key}"
            );
        }
    }
}

#[tokio::test]
async fn the_terminal_review_names_a_line_by_the_shared_rule() {
    for owner in STATES {
        let journal = journal(owner);
        let expected = expected(owner);
        for key in LINES {
            let review = read(
                &journal,
                &format!("/app/speakers/api/review-cli/{DAY}/main/{key}/audio?stream_layout=named"),
            )
            .await;
            let line = &review["sentences"][0];
            assert_eq!(
                line["speaker"].as_str(),
                expected.get(key).copied(),
                "{owner:?} {key}"
            );
            let candidate = match key {
                MAYBE_ADA | MAYBE_ADA_STORED => Some("ada"),
                MAYBE_OWNER => Some("owner"),
                _ => None,
            };
            assert_eq!(line["candidate"].as_str(), candidate, "{owner:?} {key}");
            // A line that lost its name to the rule isn't queued for review.
            assert_eq!(
                line["needs_review"],
                matches!(
                    key,
                    MAYBE_ADA | MAYBE_ADA_STORED | MAYBE_OWNER | BLOCKED_BY_HAND
                ),
                "{owner:?} {key}"
            );
        }
    }
}

#[tokio::test]
async fn the_calendar_filter_finds_a_persons_lines_by_the_shared_rule() {
    for owner in STATES {
        let journal = journal(owner);
        let expected = expected(owner);
        for person in ["owner", "ada", "quinn", "blocked"] {
            let found = read(
                &journal,
                &format!("/app/speakers/api/segments/{DAY}?speaker={person}"),
            )
            .await;
            let keys = found["segments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|segment| segment["key"].as_str().unwrap())
                .collect::<BTreeSet<_>>();
            let lines = expected
                .iter()
                .filter(|(_, named)| **named == person)
                .map(|(key, _)| *key)
                .collect::<BTreeSet<_>>();
            assert_eq!(keys, lines, "{owner:?} {person}");
        }
    }
}

#[tokio::test]
async fn the_count_of_named_lines_is_the_lines_the_review_list_names() {
    let mut counted = Vec::new();
    let mut listed = Vec::new();
    for owner in STATES {
        let journal = journal(owner);
        let day = read(
            &journal,
            &format!("/app/speakers/api/segments/{DAY}?limit=50"),
        )
        .await;
        let segments = day["segments"].as_array().unwrap();
        assert_eq!(segments.len(), LINES.len(), "{owner:?}");
        let mut named = BTreeSet::new();
        for segment in segments {
            let key = segment["key"].as_str().unwrap().to_owned();
            let count = |name: &str| segment[format!("attribution_{name}")].as_u64().unwrap();
            assert_eq!(count("total"), 1, "{owner:?} {key}");
            // The other counts don't depend on the owner's saved voice.
            let maybe = [MAYBE_ADA, MAYBE_ADA_STORED, MAYBE_OWNER].contains(&key.as_str());
            let null = key == BLOCKED_BY_HAND;
            assert_eq!(count("maybe"), u64::from(maybe), "{owner:?} {key}");
            assert_eq!(count("null"), u64::from(null), "{owner:?} {key}");
            assert_eq!(
                count("needs_review"),
                u64::from(maybe || null),
                "{owner:?} {key}"
            );
            if count("matched") == 1 {
                named.insert(key);
            }
        }
        counted.push((format!("{owner:?}"), named));
        listed.push((
            format!("{owner:?}"),
            expected(owner).into_keys().map(str::to_owned).collect(),
        ));
    }
    assert_eq!(counted, listed);
}

/// How many samples of this line a person's voice holds.
fn samples(journal: &Journal, person: &str, key: &str) -> usize {
    solstone_core_entity::load_entity_voiceprints_file(&journal.0, person).map_or(0, |archive| {
        archive
            .metadata
            .iter()
            .map(|row| serde_json::from_str::<Value>(row).unwrap())
            .filter(|row| row["segment_key"] == key && row["sentence_id"] == 1)
            .count()
    })
}

/// The page's "that's me" and the terminal's `tag-owner` take the same lines.
#[tokio::test]
async fn a_line_no_page_names_can_teach_the_owners_voice() {
    let line = |key: &str| json!({"day":DAY,"stream_layout":"named","stream":"main","segment_key":key,"source":"audio","sentence_id":1});
    teach_unnamed_lines("/app/speakers/api/assign-attribution", |key| {
        let mut body = line(key);
        body["speaker"] = json!("owner");
        body["teach_voice"] = json!(true);
        body
    })
    .await;
    teach_unnamed_lines("/app/speakers/api/owner/tag-cli", line).await;
}

async fn teach_unnamed_lines(route: &str, request: impl Fn(&str) -> Value) {
    // A line matched to someone who is gone entirely.
    const GONE: &str = "121000_1";
    // Each line, and who its label names when it can be taught.
    for (owner, key, stored) in [
        (Owner::VoiceMissing, OWNER_VOICE, Some("owner")),
        (Owner::VoiceUnreadable, OWNER_VOICE, Some("owner")),
        (Owner::VoiceMissing, MERGED_INTO_OWNER, Some("owner")),
        (Owner::VoiceSaved, MERGED_INTO_OWNER, Some("owner")),
        // Matched to someone who is no longer admitted.
        (Owner::VoiceMissing, BLOCKED_BY_HAND, Some("blocked")),
        (Owner::VoiceMissing, GONE, Some("gone")),
        // Named, or a suggestion.
        (Owner::VoiceSaved, OWNER_VOICE, None),
        (Owner::VoiceMissing, ADA_VOICE, None),
        (Owner::VoiceMissing, ADA_BY_HAND, None),
        (Owner::VoiceMissing, MAYBE_ADA_STORED, None),
    ] {
        let journal = journal(owner);
        journal.segment_at(
            GONE,
            json!({"source":"audio","labels":[{"sentence_id":1,"speaker":"gone","method":"acoustic","confidence":"high","attribution_policy":2}]}),
            unit(1.0, 0.0),
        );
        // The match left a sample of this line in that person's voice. After
        // a merge that is the owner's own.
        if let Some(stored) = stored.filter(|stored| *stored != "gone") {
            solstone_core_entity::save_voiceprints_batch(
                &journal.0,
                stored,
                &[solstone_core_entity::VoiceprintItem {
                    embedding: unit(1.0, 0.0),
                    metadata: json!({"day":DAY,"stream_layout":"named","stream":"main","segment_key":key,"source":"audio","sentence_id":1}),
                }],
                &solstone_core_entity::EncoderIdentity {
                    id: "unresolved".to_owned(),
                    sha256: "0".repeat(64),
                    width: 256,
                },
            )
            .unwrap();
            assert_eq!(samples(&journal, stored, key), 1, "{route} {owner:?} {key}");
        }
        let talents = journal
            .0
            .join("chronicle")
            .join(DAY)
            .join("main")
            .join(key)
            .join("talents");
        let labels = || {
            serde_json::from_slice::<Value>(&fs::read(talents.join("speaker_labels.json")).unwrap())
                .unwrap()["labels"]
                .clone()
        };
        let before = labels();
        let (status, body) = call(router(journal.0.clone()), route, request(key)).await;
        if let Some(stored) = stored {
            assert_eq!(status, StatusCode::OK, "{route} {owner:?} {key}: {body}");
            assert_eq!(body["status"], "assigned", "{route} {owner:?} {key}");
            let label = &labels()[0];
            assert_eq!(label["speaker"], "owner", "{route} {owner:?} {key}");
            assert_eq!(label["method"], "user_assigned", "{route} {owner:?} {key}");
            assert_eq!(
                samples(&journal, "owner", key),
                1,
                "{route} {owner:?} {key}"
            );
            if stored != "owner" {
                assert_eq!(samples(&journal, stored, key), 0, "{route} {owner:?} {key}");
            }
            // The page showed no name, so it isn't told of one now. The log
            // keeps who the label had.
            let corrections: Value = serde_json::from_slice(
                &fs::read(talents.join("speaker_corrections.json")).unwrap(),
            )
            .unwrap();
            let correction = &corrections["corrections"][0];
            assert_eq!(correction["original_speaker"], Value::Null, "{route}");
            assert_eq!(correction["original_method"], before[0]["method"]);
            assert_eq!(correction["corrected_speaker"], "owner");
            let logged = fs::read_dir(journal.0.join("config/actions"))
                .unwrap()
                .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
                .collect::<String>()
                .lines()
                .filter_map(|row| serde_json::from_str::<Value>(row).ok())
                .filter(|row| row["action"] == "attribution_assign")
                .map(|row| row["params"]["old_speaker"].clone())
                .collect::<Vec<_>>();
            assert_eq!(logged, [json!(stored)], "{route} {owner:?} {key}");
        } else {
            assert_eq!(labels(), before, "{route} {owner:?} {key}");
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "{route} {owner:?} {key}: {body}"
            );
            assert_eq!(
                body["reason_code"], "speaker_attribution_state_invalid",
                "{route} {owner:?} {key}"
            );
        }
    }
}
