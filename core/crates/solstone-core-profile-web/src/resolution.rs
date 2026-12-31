// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Journal-entity target resolution for profile reads.

use std::path::Path;

use solstone_core_entity::{
    EntityResolutionEntity, JournalEntity, entity_type_is_person, entity_type_is_place,
    journal_identity_names, load_all_journal_entities, polite_guards_from_entities,
};
use solstone_core_entity_matching::{
    EntityNameCandidate, EntityNameMatchOutcome, NameMatcher, PoliteCandidateMeta,
};

use crate::error::{ProfileError, ProfileResult};

const RESOLUTION_FUZZY_THRESHOLD: f64 = 90.0;

#[derive(Debug, Clone)]
pub(crate) struct ResolvedEntity {
    pub(crate) entity: JournalEntity,
    pub(crate) entity_id: String,
    pub(crate) name: String,
    pub(crate) r#type: String,
    pub(crate) aka: Vec<String>,
    pub(crate) is_self: bool,
    /// Whether the owner has blocked this entity.
    ///
    /// Reported, never filtered on. A blocked entity still resolves and still
    /// returns a profile; deciding what to do about the status belongs to the
    /// caller or the web interface, not to this crate. Settled 2026-09-03.
    pub(crate) blocked: bool,
}

pub(crate) fn resolve_target(
    journal_root: &Path,
    name: &str,
) -> ProfileResult<Option<ResolvedEntity>> {
    let entities = load_all_journal_entities(journal_root).map_err(ProfileError::internal)?;
    let candidates = entities.iter().map(entity_candidate).collect::<Vec<_>>();
    let polite_meta = entities
        .iter()
        .map(|entity| PoliteCandidateMeta::typed(entity.entity_type(), entity.is_principal()))
        .collect::<Vec<_>>();
    let owner_names = journal_identity_names(journal_root);
    let polite_guards =
        polite_guards_from_entities(&entities, owner_names.iter().map(String::as_str));
    let candidate_index =
        match NameMatcher::with_explicit_polite_guards(&candidates, &polite_meta, polite_guards)
            .find_detailed(name, RESOLUTION_FUZZY_THRESHOLD)
        {
            EntityNameMatchOutcome::Matched {
                candidate_index, ..
            } => candidate_index,
            EntityNameMatchOutcome::Ambiguous {
                candidate_indices,
                tier,
            } => 'found: {
                // An id is one entity's, whoever else goes by it as a name.
                if let Some(index) = candidate_indices
                    .iter()
                    .find(|index| entities[**index].id == name)
                {
                    break 'found *index;
                }
                let matched = candidate_indices.iter().map(|index| &entities[*index]);
                // A guess that a tool or a company is meant stays a guess.
                let (people, things): (Vec<_>, Vec<_>) = matched
                    .filter(|entity| {
                        tier.is_high_confidence()
                            || entity_type_is_place(entity.entity_type())
                            || entity_type_is_person(entity.entity_type())
                    })
                    .partition(|entity| entity_type_is_person(entity.entity_type()));
                if let ([person], []) = (&people[..], &things[..]) {
                    let called = non_empty_or(&person.resolution_entity().name, &person.id);
                    return Err(ProfileError::name_may_be(name, &called, &person.id));
                }
                if things.is_empty() || people.is_empty() {
                    return Ok(None);
                }
                let ids = people
                    .iter()
                    .chain(&things)
                    .map(|entity| entity.id.as_str());
                return Err(ProfileError::name_unclear(name, &ids.collect::<Vec<_>>()));
            }
            EntityNameMatchOutcome::NoMatch => return Ok(None),
        };
    let entity = entities
        .get(candidate_index)
        .expect("matcher candidate index originated from journal entities")
        .clone();
    let resolution = entity.resolution_entity();
    let name = non_empty_or(&resolution.name, &entity.id);
    Ok(Some(ResolvedEntity {
        entity_id: entity.id.clone(),
        r#type: entity.entity_type().unwrap_or_default().to_owned(),
        aka: resolution.aka,
        is_self: entity.is_principal(),
        blocked: resolution.blocked,
        name,
        entity,
    }))
}

fn entity_candidate(entity: &JournalEntity) -> EntityNameCandidate {
    let EntityResolutionEntity {
        id,
        name,
        aka,
        emails,
        // The matcher's candidate shape carries no blocked flag, and it must not:
        // admission is the caller's decision, not the matcher's. The entity's own
        // blocked status is reported on `ResolvedEntity` instead.
        blocked: _,
    } = entity.resolution_entity();
    EntityNameCandidate {
        id,
        name,
        aka,
        emails,
    }
}

fn non_empty_or(value: &str, fallback: &str) -> String {
    if value.is_empty() {
        fallback.to_owned()
    } else {
        value.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::resolve_target;
    use crate::test_support::{journal, write_json};

    /// Settled 2026-09-03: a blocked entity is always returned by the
    /// API, with its status. Filtering belongs to the web interface or the
    /// caller, never to the backend.
    #[test]
    fn a_blocked_entity_still_resolves_and_reports_its_status() {
        let temporary = journal();
        write_json(
            temporary.path(),
            "entities/blocked_pat/entity.json",
            json!({"id":"blocked_pat","name":"Pat Blocked","type":"Person","blocked":true}),
        );
        write_json(
            temporary.path(),
            "entities/plain_sam/entity.json",
            json!({"id":"plain_sam","name":"Sam Plain","type":"Person"}),
        );

        let blocked = resolve_target(temporary.path(), "Pat Blocked")
            .expect("resolution")
            .expect("a blocked entity must still resolve, not vanish");
        assert_eq!(blocked.entity_id, "blocked_pat");
        assert!(blocked.blocked, "the status has to reach the caller");

        let plain = resolve_target(temporary.path(), "Sam Plain")
            .expect("resolution")
            .expect("match");
        assert!(
            !plain.blocked,
            "an unblocked entity must not be reported as blocked"
        );
    }

    #[test]
    fn resolves_exact_id_name_aka_and_fuzzy_queries() {
        let temporary = journal();
        write_json(
            temporary.path(),
            "entities/robert_johnson/entity.json",
            json!({"id":"robert_johnson","name":"Robert Johnson","aka":["Bob"],"type":"Person","is_principal":true}),
        );

        for query in ["robert_johnson", "Robert Johnson", "Bob", "Robert Jonson"] {
            let resolved = resolve_target(temporary.path(), query)
                .expect("resolution")
                .expect("match");
            assert_eq!(resolved.entity_id, "robert_johnson", "{query}");
            assert_eq!(resolved.name, "Robert Johnson");
            assert_eq!(resolved.r#type, "Person");
            assert!(resolved.is_self);
        }
    }

    #[test]
    fn a_name_a_person_and_a_tool_share_asks_for_an_id() {
        for (person, tool) in [("atlas", "atlas_2"), ("atlas_2", "atlas")] {
            let temporary = journal();
            for (id, kind) in [(person, "Person"), (tool, "Tool")] {
                write_json(
                    temporary.path(),
                    &format!("entities/{id}/entity.json"),
                    json!({"id":id,"name":"Atlas","type":kind}),
                );
            }
            for id in [person, tool] {
                let found = resolve_target(temporary.path(), id).unwrap().unwrap();
                assert_eq!(found.entity_id, id);
            }
            let error = resolve_target(temporary.path(), "Atlas").unwrap_err();
            assert!(error.name_unclear);
            let said = error.to_string();
            assert!(
                said.contains(&format!("{person} or {tool}")),
                "both are offered: {said}"
            );
        }
    }

    #[test]
    fn a_name_that_may_be_one_person_asks_for_their_id() {
        let temporary = journal();
        for (id, name, kind) in [
            ("jose_garcia", "José García", "Person"),
            ("zoe_tools", "Zoë Tools", "Company"),
        ] {
            write_json(
                temporary.path(),
                &format!("entities/{id}/entity.json"),
                json!({"id":id,"name":name,"type":kind}),
            );
        }
        let error = resolve_target(temporary.path(), "Jose Garcia").unwrap_err();
        assert!(error.name_unclear);
        let said = error.to_string();
        assert!(said.contains("jose_garcia"), "{said}");
        assert!(!said.contains("several"), "{said}");
        let exact = resolve_target(temporary.path(), "José García").unwrap();
        assert_eq!(exact.unwrap().entity_id, "jose_garcia");
        assert!(resolve_target(temporary.path(), "Quinn").unwrap().is_none());
    }

    #[test]
    fn a_name_a_person_and_a_place_share_asks_for_an_id() {
        let temporary = journal();
        for (id, kind) in [("austin", "Person"), ("austin__place", "Place")] {
            write_json(
                temporary.path(),
                &format!("entities/{id}/entity.json"),
                json!({"id":id,"name":"Austin","type":kind}),
            );
        }
        for id in ["austin", "austin__place"] {
            let found = resolve_target(temporary.path(), id).unwrap().unwrap();
            assert_eq!(found.entity_id, id);
        }
        let error = resolve_target(temporary.path(), "Austin").unwrap_err();
        assert!(error.name_unclear);
        let said = error.to_string();
        assert!(
            said.contains("austin or austin__place"),
            "both are offered: {said}"
        );
        // Two people of one name are left as they were.
        write_json(
            temporary.path(),
            "entities/pat_a/entity.json",
            json!({"id":"pat_a","name":"Pat","type":"Person"}),
        );
        write_json(
            temporary.path(),
            "entities/pat_b/entity.json",
            json!({"id":"pat_b","name":"Pat","type":"Person"}),
        );
        assert!(resolve_target(temporary.path(), "Pat").unwrap().is_none());
    }

    #[test]
    fn polite_resolution_matches_persons_only_and_guards_non_persons() {
        let temporary = journal();
        write_json(
            temporary.path(),
            "entities/tanaka_co/entity.json",
            json!({"id":"tanaka_co","name":"田中","type":"Company"}),
        );
        write_json(
            temporary.path(),
            "entities/sato/entity.json",
            json!({"id":"sato","name":"佐藤","type":"Person"}),
        );

        let person = resolve_target(temporary.path(), "佐藤さん")
            .expect("resolution")
            .expect("person polite match");
        assert_eq!(person.entity_id, "sato");
        assert!(
            resolve_target(temporary.path(), "田中さん")
                .expect("resolution")
                .is_none(),
            "Company must not resolve from Person polite honorific"
        );

        // Blocked colleague sharing the principal's base must NOT poison live
        // principal polite resolution, while a blocked conflicting title must
        // still guard polite resolution when a live entity carries another title.
        write_json(
            temporary.path(),
            "entities/owner_kim/entity.json",
            json!({"id":"owner_kim","name":"김민수","type":"Person","is_principal":true}),
        );
        write_json(
            temporary.path(),
            "entities/blocked_kim_mgr/entity.json",
            json!({"id":"blocked_kim_mgr","name":"김민수 과장","type":"Person","blocked":true}),
        );
        let owner = resolve_target(temporary.path(), "김민수 씨")
            .expect("resolution")
            .expect("blocked colleague must not poison live principal polite match");
        assert_eq!(owner.entity_id, "owner_kim");

        write_json(
            temporary.path(),
            "entities/yamada_bucho/entity.json",
            json!({"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person","blocked":true}),
        );
        write_json(
            temporary.path(),
            "entities/yamada_kacho/entity.json",
            json!({"id":"yamada_kacho","name":"山田課長","type":"Person"}),
        );
        assert!(
            resolve_target(temporary.path(), "山田さん")
                .expect("resolution")
                .is_none(),
            "blocked conflicting title + live conflicting title must block polite match"
        );
    }
}
