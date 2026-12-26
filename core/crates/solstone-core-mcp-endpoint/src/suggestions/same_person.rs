// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_entity::{
    ConfirmedMerges, EncoderIdentity, EntityMergeOpenClass, EntityMergeOptions,
    EntityOperationContext, EntityOperationKind, commit_entity_merge_attributed,
    count_observations, entity_merge_open_class, entity_merge_recovery_pending,
    find_active_recorded_merge, load_merge_candidates_strict, read_entity_identity,
    read_identity_map, read_merge_log, try_load_entity_voiceprints_file,
};
use solstone_core_facets::facet_links::LinkDirs;
use solstone_core_journal_link::Place;
use solstone_core_speaker_resolve::pair_answers::{
    PairState, pair_state_with_merges, same_pair, suggestion_dismissed_with_merges,
};

use super::store::{SuggestionReceipt, SuggestionRecord};

pub(super) fn pair_key(first: &str, second: &str) -> String {
    let mut ids = [first, second];
    ids.sort_unstable();
    // Use a structured pair so separators in a durable ID cannot collide.
    format!("same_person:{}", json!(ids))
}

fn pair(record: &SuggestionRecord) -> Option<[&str; 2]> {
    Some([
        record.target["entity_id"]
            .as_str()
            .filter(|value| !value.is_empty())?,
        record.target["other_entity_id"]
            .as_str()
            .filter(|value| !value.is_empty())?,
    ])
}

pub(super) fn strict_pair(record: &SuggestionRecord) -> Result<[&str; 2], String> {
    pair(record).ok_or_else(|| "a dismissed suggestion without both people".to_owned())
}

pub(super) fn record_has_address(record: &SuggestionRecord, id: &str, facet: &str) -> bool {
    record.kind == "same_person"
        && pair(record).is_some_and(|[first, second]| {
            (id == first && record.target["facet"].as_str() == Some(facet))
                || (id == second && record.target["other_facet"].as_str() == Some(facet))
        })
}

/// Use only a standing merge's old facet membership, never a guess about
/// the original source based on the survivor's current memberships.
pub(super) fn retired_address_in_facet(
    root: &Path,
    source: &str,
    successor: &str,
    facet: &str,
) -> bool {
    let Ok(Some(merge_id)) = find_active_recorded_merge(root, source, successor) else {
        return false;
    };
    read_merge_log(root).is_ok_and(|(rows, _)| {
        rows.iter().any(|row| {
            row.merge_id.as_deref() == Some(&merge_id)
                && row.source_id == source
                && row.target_id == successor
                && row.source_facet_ids.iter().any(|id| id == facet)
        })
    })
}

pub(super) fn person_name(root: &Path, id: &str) -> Option<String> {
    let map = read_identity_map(root).ok()?;
    let identity = read_entity_identity(root, map.resolved.get(id)?).ok()??;
    let value = identity.value();
    if value["id"] != id || value["type"] != "Person" || value["blocked"] == true {
        return None;
    }
    value["name"].as_str().map(str::to_owned)
}

pub(super) fn people_baseline(root: &Path, ids: [&str; 2]) -> Option<[Value; 2]> {
    let person = |id: &str| {
        let name = person_name(root, id)?;
        let open_url = solstone_core_journal_link::seal(root, &Place::Person { id: id.to_owned() })
            .map(|sealed| format!("/app/open/{sealed}"));
        Some(json!({"id":id, "name":name, "facets":[], "attachments":[], "open_url":open_url}))
    };
    Some([person(ids[0])?, person(ids[1])?])
}

fn people(root: &Path, ids: [&str; 2]) -> Option<[Value; 2]> {
    let mut people = people_baseline(root, ids)?;
    let mut attachments = [Vec::<Value>::new(), Vec::new()];
    for facet in solstone_core_facets::list_facet_directories(root).ok()? {
        let (links, _) = LinkDirs::for_facet(root, &facet).scan().ok()?;
        for link in links {
            if let Some(index) = ids.iter().position(|id| *id == link.entity_id)
                && link.id_written
                && !link.detached()
            {
                let notes = count_observations(root, &facet, &link.dir).ok();
                attachments[index].push(json!({"facet":facet, "notes":notes}));
            }
        }
    }
    for ((person, id), attachments) in people.iter_mut().zip(ids).zip(attachments) {
        person["facets"] = json!(
            attachments
                .iter()
                .map(|item| &item["facet"])
                .collect::<Vec<_>>()
        );
        person["attachments"] = json!(attachments);
        if let Ok(Some(archive)) = try_load_entity_voiceprints_file(root, id)
            && archive.rows > 0
        {
            person["voice_samples"] = json!(archive.rows);
        }
    }
    Some(people)
}

pub(super) fn change_parts(root: &Path, record: &SuggestionRecord, status: &str) -> Value {
    let current = if status == "pending" {
        pair(record)
            .and_then(|ids| people(root, ids))
            .map(|people| json!(people))
    } else {
        None
    };
    json!({
        "people": current.as_ref().unwrap_or(&record.baseline["people"]),
        "keep_id":record.value["keep_id"],
    })
}

struct LoadedStaleness {
    merges: ConfirmedMerges,
    dismissed_pairs: BTreeSet<(String, String)>,
    dismissed_error: Option<String>,
}

/// Preloaded merge lineage and dismissed `same_person` pairs for a batch of
/// already-loaded records, avoiding a `records/*.json` directory scan per card.
pub(crate) struct StalenessContext {
    state: Option<Result<LoadedStaleness, String>>,
}

impl StalenessContext {
    pub(crate) fn from_records(root: &Path, records: &[SuggestionRecord]) -> Self {
        let has_pending_same_person = records
            .iter()
            .any(|record| record.kind == "same_person" && record.status == "pending");
        if !has_pending_same_person {
            return Self { state: None };
        }
        let loaded = ConfirmedMerges::load(root).map(|merges| {
            let mut dismissed_pairs = BTreeSet::new();
            let mut dismissed_error: Option<String> = None;
            for record in records {
                if record.kind != "same_person" || record.status != "dismissed" {
                    continue;
                }
                let [left, right] = match strict_pair(record) {
                    Ok(pair) => pair,
                    Err(error) => {
                        dismissed_error.get_or_insert(error);
                        continue;
                    }
                };
                match merges.canonical_pair(left, right) {
                    Ok(Some(pair)) => {
                        dismissed_pairs.insert(pair);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        dismissed_error.get_or_insert(error);
                    }
                }
            }
            LoadedStaleness {
                merges,
                dismissed_pairs,
                dismissed_error,
            }
        });
        Self {
            state: Some(loaded),
        }
    }
}

/// Why a waiting card can no longer be accepted, or `None` when still live.
///
/// `owner_answered` covers journal refusals and dismissed agent `same_person`
/// suggestions across confirmed merges (beating `journal_candidate` /
/// `journal_question`). `journal_candidate` is only an open entity pair; a
/// set-aside or speaker candidate is `journal_question`. `busy` is a merge
/// still being recovered or an unreadable/uncertain answer.
pub(super) fn staleness(
    root: &Path,
    record: &SuggestionRecord,
    context: Option<&StalenessContext>,
) -> Option<&'static str> {
    let Some([first, second]) = pair(record) else {
        return Some("changed");
    };
    if entity_merge_recovery_pending(root) {
        return Some("busy");
    }
    let names_match = [first, second].into_iter().enumerate().all(|(index, id)| {
        person_name(root, id).is_some_and(|name| record.baseline["people"][index]["name"] == name)
    });
    if !names_match {
        return Some("changed");
    }
    let (ps, agent_dismissed) = match context.and_then(|ctx| ctx.state.as_ref()) {
        Some(Ok(loaded)) => {
            let ps = pair_state_with_merges(root, first, second, &loaded.merges);
            let dismissed = match loaded.merges.canonical_pair(first, second) {
                Ok(Some(pair)) if loaded.dismissed_pairs.contains(&pair) => Ok(true),
                Ok(_) if loaded.dismissed_error.is_some() => Err(loaded
                    .dismissed_error
                    .clone()
                    .expect("dismissed error checked")),
                Ok(_) => Ok(false),
                Err(error) => Err(error),
            };
            (ps, dismissed)
        }
        Some(Err(_)) => return Some("busy"),
        None => {
            let Ok(merges) = ConfirmedMerges::load(root) else {
                return Some("busy");
            };
            let ps = pair_state_with_merges(root, first, second, &merges);
            let dismissed = suggestion_dismissed_with_merges(root, first, second, &merges);
            (ps, dismissed)
        }
    };
    if matches!(ps, Ok(PairState::OwnerAnswered)) || matches!(agent_dismissed, Ok(true)) {
        return Some("owner_answered");
    }
    if ps.is_err() || agent_dismissed.is_err() {
        return Some("busy");
    }
    match ps {
        Ok(PairState::JournalCandidate) if open_entity_pair(root, first, second) => {
            Some("journal_candidate")
        }
        Ok(PairState::JournalCandidate) => Some("journal_question"),
        Ok(PairState::Free) => None,
        Ok(PairState::OwnerAnswered) | Err(_) => unreachable!("handled above"),
    }
}

pub(super) fn is_stale_with(
    root: &Path,
    record: &SuggestionRecord,
    context: Option<&StalenessContext>,
) -> bool {
    staleness(root, record, context).is_some()
}

pub(super) fn stale_reason_with(
    root: &Path,
    record: &SuggestionRecord,
    context: Option<&StalenessContext>,
) -> &'static str {
    staleness(root, record, context).unwrap_or("changed")
}

fn open_entity_pair(root: &Path, first: &str, second: &str) -> bool {
    load_merge_candidates_strict(root).is_ok_and(|rows| {
        rows.iter().any(|row| {
            matches!(
                (row["source_slug"].as_str(), row["target_slug"].as_str()),
                (Some(source), Some(target)) if same_pair(first, second, source, target)
            ) && entity_merge_open_class(row) == EntityMergeOpenClass::Open
        })
    })
}

pub(super) fn accept_value(record: &SuggestionRecord, value: &Value) -> Option<Value> {
    let keep = value.get("keep_id")?.as_str()?;
    (value.as_object()?.len() == 1 && pair(record)?.contains(&keep))
        .then(|| json!({"keep_id":keep}))
}

pub(super) fn apply(
    root: &Path,
    record: &SuggestionRecord,
    value: &Value,
) -> Result<SuggestionReceipt, String> {
    let [first, second] = pair(record).ok_or("missing people")?;
    let keep = value["keep_id"].as_str().ok_or("missing person to keep")?;
    let drop = if keep == first { second } else { first };
    let encoder = EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0".repeat(64),
        width: 256,
    };
    let context = EntityOperationContext {
        kind: EntityOperationKind::Merge,
        caller: Value::Null,
        actor: json!({"kind":"owner"}),
        metadata: json!({
            "suggestion_id":record.id,
            "suggested_by":{"source":record.source, "label":record.label},
        }),
    };
    let report = commit_entity_merge_attributed(
        root,
        drop,
        keep,
        EntityMergeOptions {
            keep_source_as_aka: true,
        },
        &encoder,
        &context,
    )
    .map_err(|error| error.to_string())?;
    Ok(SuggestionReceipt {
        entity_id: Some(report.target_id),
        ..Default::default()
    })
}

pub(super) fn existing_effect(
    root: &Path,
    record: &SuggestionRecord,
) -> Option<(Value, SuggestionReceipt)> {
    if entity_merge_recovery_pending(root) {
        return None;
    }
    let [first, second] = pair(record)?;
    for (source, target) in [(first, second), (second, first)] {
        let Ok(Some(merge_id)) = find_active_recorded_merge(root, source, target) else {
            continue;
        };
        // The surviving person can be merged again before a lost receipt is
        // retried. Its own removed history cannot be the only proof.
        let (audit, _) = read_merge_log(root).ok()?;
        let matches = audit.iter().any(|row| {
            row.merge_id.as_deref() == Some(&merge_id)
                && row.suggestion_id.as_deref() == Some(&record.id)
                && row.source_id == source
                && row.target_id == target
        });
        if matches {
            return Some((
                json!({"keep_id":target}),
                SuggestionReceipt {
                    entity_id: Some(target.to_owned()),
                    ..Default::default()
                },
            ));
        }
    }
    None
}
