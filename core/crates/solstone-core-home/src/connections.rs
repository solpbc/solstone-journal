// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure connections-card projection.

use serde_json::{Value, json};
use std::borrow::Cow;

use solstone_core_entities::{
    ATTENDANCE_KINDS, ENTITIES_COPY, connections_horizon_note, entities_copy,
};
use solstone_core_facets::ConnectionsHorizon;
use solstone_core_window_catalog::ENGLISH;

const CONNECTION_KIND_KEYS: [&str; 13] = [
    "works-with",
    "works-at",
    "reports-to",
    "family-of",
    "knows",
    "uses",
    "created",
    "spoke-with",
    "mentioned",
    "messaged-with",
    "scheduled-with",
    "party-of",
    "other",
];

pub fn build_connections_card(
    principal: Result<Option<Value>, ()>,
    network: Result<Value, ()>,
    horizon: Option<ConnectionsHorizon>,
) -> Value {
    build_connections_card_in(principal, network, horizon, ENGLISH)
}

pub fn build_connections_card_in(
    principal: Result<Option<Value>, ()>,
    network: Result<Value, ()>,
    horizon: Option<ConnectionsHorizon>,
    locale: &str,
) -> Value {
    let Ok(principal) = principal else {
        return json!({"state":"unavailable"});
    };
    let Some(principal) = principal else {
        return json!({"state":"empty"});
    };
    if principal
        .get("id")
        .and_then(Value::as_str)
        .is_none_or(str::is_empty)
    {
        return json!({"state":"empty"});
    }
    let Ok(network) = network else {
        return json!({"state":"unavailable"});
    };
    let Some(neighbors) = network.get("neighbors").and_then(Value::as_array) else {
        return json!({"state":"empty"});
    };
    if neighbors.is_empty() {
        return json!({"state":"empty"});
    }
    // The shelf's job is to summarize who is in the owner's life. An unnamed
    // voice cluster is a speakers task, not a connection, so it is dropped here
    // the way the speakers surface drops it. X-02.
    let rows = neighbors.iter().filter_map(Value::as_object);
    let named = rows
        .clone()
        .filter(|row| !is_placeholder_speaker(row))
        .collect::<Vec<_>>();
    if named.is_empty() {
        // "name voices in speakers" is the way out of a shelf that held nothing
        // but unnamed voice clusters.
        return if rows.clone().any(is_placeholder_speaker) {
            json!({"state":"unnamed"})
        } else {
            json!({"state":"empty"})
        };
    }
    let mut attendance_kinds = ATTENDANCE_KINDS.to_vec();
    attendance_kinds.sort_unstable();
    let mut card = json!({"state":"ok","neighbors":named.iter().copied().map(trim_neighbor).collect::<Vec<_>>(),"total":network.get("total_neighbors").and_then(Value::as_i64).unwrap_or(0),"kind_words":kind_words(locale),"attendance_kinds":attendance_kinds});
    if let Some(horizon) = horizon {
        let object = card.as_object_mut().expect("ok card is an object");
        object.insert("horizon_day".to_owned(), Value::String(horizon.day));
        object.insert(
            "horizon_earlier_days".to_owned(),
            Value::from(horizon.earlier_days),
        );
        object.insert(
            "horizon_note".to_owned(),
            Value::String(connections_horizon_note(locale, horizon.earlier_days)),
        );
    }
    card
}

fn kind_words(locale: &str) -> Value {
    let copy = if locale == ENGLISH {
        Cow::Borrowed(&*ENTITIES_COPY)
    } else {
        Cow::Owned(entities_copy(locale))
    };
    let mut composed = copy
        .get("ENT_CONN_KIND_WORDS")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if let Some(chips) = copy
        .get("ENT_CONN_KIND_CHIP_WORDS")
        .and_then(Value::as_object)
    {
        composed.extend(chips.clone());
    }
    Value::Object(
        CONNECTION_KIND_KEYS
            .into_iter()
            .filter_map(|key| composed.remove(key).map(|value| (key.to_owned(), value)))
            .collect(),
    )
}
/// The speakers surface hides a voice it has no name for; the same cluster
/// arriving here as `Speaker 1` is the same non-answer. Mirrors the
/// `PLACEHOLDER_SPEAKER_NAME` rule in `convey-shell/assets/speakers/workspace.html`.
fn is_placeholder_speaker(row: &serde_json::Map<String, Value>) -> bool {
    let name = row.get("name").and_then(Value::as_str).unwrap_or("").trim();
    let id = row
        .get("entity_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    is_placeholder_speaker_token(name, ' ') || is_placeholder_speaker_token(id, '_')
}

fn is_placeholder_speaker_token(value: &str, separator: char) -> bool {
    let lower = value.to_lowercase();
    let Some(rest) = lower.strip_prefix("speaker") else {
        return false;
    };
    let rest = rest.trim_start_matches(separator);
    !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
}

fn trim_neighbor(row: &serde_json::Map<String, Value>) -> Value {
    let evidence = row
        .get("evidence")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first())
        .and_then(Value::as_object);
    let mut kinds = row
        .get("kinds")
        .and_then(Value::as_object)
        .map(|kinds| {
            kinds
                .iter()
                .filter_map(|(kind, value)| {
                    let value = value.as_object()?;
                    let count = value.get("count").and_then(Value::as_i64).unwrap_or(0);
                    let weighted = value.get("weighted").and_then(Value::as_f64).unwrap_or(0.0);
                    (count > 0 || weighted > 0.0)
                        .then(|| json!({"kind":kind,"count":count,"weighted":weighted}))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    kinds.sort_by(|left, right| {
        right["weighted"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(&left["weighted"].as_f64().unwrap_or(0.0))
            .then_with(|| left["kind"].as_str().cmp(&right["kind"].as_str()))
    });
    json!({"entity_id":row.get("entity_id"),"name":row.get("name"),"evidence_class":row.get("evidence_class"),"count":row.get("count").and_then(Value::as_i64).unwrap_or(0),"last_seen":row.get("last_seen"),"kinds":kinds,"latest_label":evidence.and_then(|row| row.get("label")),"latest_kind":evidence.and_then(|row| row.get("kind")),"latest_day":evidence.and_then(|row| row.get("day"))})
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn injected_read_failures_are_unavailable_and_absence_is_empty() {
        assert_eq!(
            build_connections_card(Err(()), Ok(json!({})), None),
            json!({"state":"unavailable"})
        );
        assert_eq!(
            build_connections_card(Ok(None), Ok(json!({})), None),
            json!({"state":"empty"})
        );
        assert_eq!(
            build_connections_card(Ok(Some(json!({"id":"owner"}))), Err(()), None),
            json!({"state":"unavailable"})
        );
        assert_eq!(
            build_connections_card(Ok(Some(json!({}))), Ok(json!({})), None),
            json!({"state":"empty"})
        );
        assert_eq!(
            build_connections_card(Ok(Some(json!({"id":"owner"}))), Ok(json!({})), None),
            json!({"state":"empty"})
        );
        assert_eq!(
            build_connections_card(
                Ok(Some(json!({"id":"owner"}))),
                Ok(json!({"neighbors":"not a list"})),
                None,
            ),
            json!({"state":"empty"})
        );
        assert_eq!(
            build_connections_card(
                Ok(Some(json!({"id":"owner"}))),
                Ok(json!({"neighbors":[]})),
                None,
            ),
            json!({"state":"empty"})
        );
    }

    #[test]
    fn populated_card_keeps_the_source_derived_shape() {
        let card = build_connections_card(
            Ok(Some(json!({"id":"owner"}))),
            Ok(
                json!({"total_neighbors":4,"neighbors":[{"entity_id":"person:one","name":"One","evidence_class":"direct","count":4,"last_seen":"20260602","evidence":[{"label":"meeting","kind":"note","day":"20260601"}],"kinds":{"mentioned":{"count":0,"weighted":0},"works-with":{"count":1,"weighted":2},"created":{"count":3,"weighted":2},"knows":{"count":1,"weighted":3}}}]}),
            ),
            None,
        );
        assert_eq!(card["state"], "ok");
        assert_eq!(
            card.as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>(),
            [
                "state",
                "neighbors",
                "total",
                "kind_words",
                "attendance_kinds"
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        );
        assert_eq!(card["total"], 4);
        assert_eq!(
            card["attendance_kinds"],
            json!(["attended-with", "co-present", "scheduled-with"])
        );
        assert!(card["kind_words"].get("attended-with").is_none());
        assert!(card["kind_words"].get("committed-to").is_none());
        assert_eq!(card["kind_words"]["mentioned"], "mentions");
        assert_eq!(
            card["neighbors"][0]["kinds"],
            json!([{ "kind":"knows", "count":1, "weighted":3.0 }, { "kind":"created", "count":3, "weighted":2.0 }, { "kind":"works-with", "count":1, "weighted":2.0 }])
        );
        assert_eq!(card["neighbors"][0]["latest_label"], "meeting");
    }

    #[test]
    fn connection_projection_preserves_edge_case_shapes() {
        let card = build_connections_card(
            Ok(Some(json!({"id":"owner"}))),
            Ok(json!({
                "total_neighbors": 9,
                "neighbors": [
                    "discarded",
                    {"entity_id":"one","kinds":{"z":{"count":0,"weighted":2.5},"a":{"count":1,"weighted":2.5},"drop":{"count":0,"weighted":0}},"evidence":"not a list"}
                ]
            })),
            None,
        );
        assert_eq!(card["total"], 9);
        assert_eq!(card["neighbors"].as_array().unwrap().len(), 1);
        assert_eq!(
            card["neighbors"][0]["kinds"],
            json!([{"kind":"a","count":1,"weighted":2.5},{"kind":"z","count":0,"weighted":2.5}])
        );
        assert_eq!(card["neighbors"][0]["latest_label"], Value::Null);
        assert_eq!(card["neighbors"][0]["latest_kind"], Value::Null);
        assert_eq!(card["neighbors"][0]["latest_day"], Value::Null);

        let kinds = build_connections_card(
            Ok(Some(json!({"id":"owner"}))),
            Ok(json!({"neighbors":[{"kinds":"invalid"}]})),
            None,
        );
        assert_eq!(kinds["neighbors"][0]["kinds"], json!([]));
        assert_eq!(kinds.as_object().unwrap().len(), 5);
        assert_eq!(kinds["kind_words"].as_object().unwrap().len(), 13);
    }

    fn ok_network() -> Value {
        json!({"total_neighbors":1,"neighbors":[{"entity_id":"person:one","name":"One","count":1}]})
    }

    #[test]
    fn populated_card_exposes_horizon_day_and_count() {
        let horizon = ConnectionsHorizon {
            day: "20260301".to_owned(),
            earlier_days: 3,
        };
        let card = build_connections_card(
            Ok(Some(json!({"id":"owner"}))),
            Ok(ok_network()),
            Some(horizon),
        );
        assert_eq!(card["state"], "ok");
        assert_eq!(card.as_object().unwrap().len(), 8);
        assert_eq!(card["horizon_earlier_days"], 3);
        assert_eq!(card["horizon_day"], "20260301");
        assert_eq!(
            card["horizon_note"],
            connections_horizon_note(solstone_core_window_catalog::ENGLISH, 3)
        );
        assert!(card["horizon_note"].as_str().unwrap().contains("{day}"));
        assert!(!card["horizon_note"].as_str().unwrap().contains("{n}"));
    }

    #[test]
    fn horizon_note_is_byte_identical_for_one_and_three() {
        for earlier_days in [1_usize, 3] {
            let card = build_connections_card(
                Ok(Some(json!({"id":"owner"}))),
                Ok(ok_network()),
                Some(ConnectionsHorizon {
                    day: "20260301".to_owned(),
                    earlier_days,
                }),
            );
            assert_eq!(
                card["horizon_note"].as_str().unwrap(),
                connections_horizon_note(solstone_core_window_catalog::ENGLISH, earlier_days)
            );
        }
    }
    #[test]
    fn unnamed_voice_clusters_never_reach_the_shelf() {
        let network = json!({"total_neighbors":3,"neighbors":[
            {"entity_id":"speaker_1","name":"Speaker 1","evidence_class":"semantic","count":2591,"last_seen":"20260905","kinds":{}},
            {"entity_id":"speaker_2","name":"SPEAKER 2","evidence_class":"mixed","count":1276,"last_seen":"20260905","kinds":{}},
            {"entity_id":"person:ada","name":"Ada","evidence_class":"direct","count":4,"last_seen":"20260602","kinds":{}}
        ]});
        let card = build_connections_card(Ok(Some(json!({"id":"owner"}))), Ok(network), None);
        let names = card["neighbors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["Ada".to_owned()]);

        // A shelf with nothing but unnamed clusters says so; it does not show
        // them and it does not read as a journal with nobody in it.
        let only_placeholders = json!({"total_neighbors":1,"neighbors":[
            {"entity_id":"speaker_1","name":"Speaker 1","evidence_class":"semantic","count":2591,"last_seen":"20260905","kinds":{}}
        ]});
        assert_eq!(
            build_connections_card(Ok(Some(json!({"id":"owner"}))), Ok(only_placeholders), None),
            json!({"state":"unnamed"})
        );

        // A real name that merely begins with the word is not a placeholder.
        assert!(!is_placeholder_speaker(
            json!({"entity_id":"person:speakerbox","name":"Speaker Deck"})
                .as_object()
                .unwrap()
        ));
    }

    #[test]
    fn non_placeholder_neighbors_pass_through_without_english_residue_filtering() {
        let network = json!({"total_neighbors":4,"neighbors":[
            {"entity_id":"speaker_1","name":"Speaker 1","evidence_class":"mixed","count":25,"last_seen":"20260905","kinds":{"spoke-with":{"count":25,"weighted":25.0}}},
            {"entity_id":"single_word","name":"Kai","evidence_class":"semantic","count":10,"last_seen":"20260905","kinds":{"mentioned":{"count":10,"weighted":10.0}}},
            {"entity_id":"multi_word","name":"Gallery At Reunion (The)","evidence_class":"semantic","count":40,"last_seen":"20260905","evidence":[{"label":"The","kind":"mentioned","day":"20260905"}],"kinds":{"mentioned":{"count":40,"weighted":40.0}}},
            {"entity_id":"don","name":"Don","evidence_class":"attendance","count":3,"last_seen":"20260905","kinds":{"attended-with":{"count":3,"weighted":3.0}}}
        ]});
        let card = build_connections_card(Ok(Some(json!({"id":"owner"}))), Ok(network), None);
        assert_eq!(card["state"], "ok");
        let ids = card["neighbors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["entity_id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                "single_word".to_owned(),
                "multi_word".to_owned(),
                "don".to_owned()
            ]
        );
    }
}
