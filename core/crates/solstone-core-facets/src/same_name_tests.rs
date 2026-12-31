// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal's own steps do with a name another entity already has.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::{
    FacetEntityEnsureOutcome, attach_or_reactivate_entity, create_facet,
    create_or_attach_facet_entity, prepare_review_promotion,
};

fn journal(saved: &[(&str, &str, &str)]) -> tempfile::TempDir {
    let journal = tempfile::tempdir().unwrap();
    for facet in ["work", "home"] {
        create_facet(journal.path(), facet, facet, "", "", "", None).unwrap();
    }
    for (id, name, kind) in saved {
        write(
            journal.path(),
            &format!("entities/{id}/entity.json"),
            &json!({"id": id, "name": name, "type": kind}),
        );
        write(
            journal.path(),
            &format!("facets/home/entities/{id}/entity.json"),
            &json!({"entity_id": id}),
        );
    }
    journal
}

fn write(root: &Path, relative: &str, value: &Value) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn identity(root: &Path, id: &str) -> Value {
    serde_json::from_slice(&fs::read(root.join(format!("entities/{id}/entity.json"))).unwrap())
        .unwrap()
}

#[test]
fn a_model_that_reads_a_removed_person_as_a_tool_does_not_make_them_one() {
    let journal = journal(&[("atlas", "Atlas", "Person")]);
    let root = journal.path();
    write(
        root,
        "facets/home/entities/atlas/entity.json",
        &json!({"entity_id": "atlas", "detached": true}),
    );
    let promotion = prepare_review_promotion(
        root,
        "home",
        "Tool",
        "Atlas",
        "draws maps",
        &[],
        false,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(promotion.attachment.entity_id, "atlas");
    let prepared = promotion
        .aliases
        .or(promotion.identity)
        .map(|change| change.after["type"].clone());
    let attached = attach_or_reactivate_entity(root, "home", "Tool", "Atlas", "").unwrap();
    assert!(attached.reactivated);
    assert_eq!(
        (
            prepared.unwrap_or(json!("Person")),
            identity(root, "atlas")["type"].clone()
        ),
        (json!("Person"), json!("Person")),
        "(prepared daily review, review run by hand)"
    );
}

/// The daily review and the one run by hand choose alike: the nearest type, then
/// the one with the plain id. With neither, nothing is chosen.
#[test]
fn a_name_several_have_goes_to_the_nearest_type_and_then_the_plain_id() {
    type Saved = &'static [(&'static str, &'static str, &'static str)];
    let cases: [(Saved, &str, Option<&str>); 8] = [
        (
            &[("atlas", "Atlas", "Tool"), ("atlas_2", "Atlas", "Project")],
            "Project",
            Some("atlas_2"),
        ),
        (
            &[("atlas", "Atlas", "Project"), ("atlas_2", "Atlas", "Tool")],
            "Project",
            Some("atlas"),
        ),
        (
            &[("atlas", "Atlas", "Person"), ("atlas_2", "Atlas", "Tool")],
            "Project",
            Some("atlas_2"),
        ),
        (
            &[("atlas", "Atlas", "Tool"), ("atlas_2", "Atlas", "Person")],
            "Person",
            Some("atlas_2"),
        ),
        (
            &[("atlas", "Atlas", "Tool"), ("atlas_2", "Atlas", "Tool")],
            "Tool",
            Some("atlas"),
        ),
        (
            &[("atlas_2", "Atlas", "Tool"), ("atlas_3", "Atlas", "Tool")],
            "Tool",
            None,
        ),
        // One has the name, and one renamed from it is still found by its id.
        (&[("atlas", "Atlas", "Person")], "Tool", Some("atlas")),
        (&[("atlas", "Compass", "Tool")], "Tool", Some("atlas")),
    ];
    let mut wrong = Vec::new();
    for (saved, read_as, expected) in cases {
        for facet in ["work", "home"] {
            let journal = journal(saved);
            let root = journal.path();
            for (id, _, _) in saved {
                write(
                    root,
                    &format!("facets/home/entities/{id}/entity.json"),
                    &json!({"entity_id": id, "detached": true}),
                );
            }
            let prepared = prepare_review_promotion(
                root,
                facet,
                read_as,
                "Atlas",
                "draws maps",
                &[],
                false,
                &Default::default(),
            )
            .ok()
            .map(|promotion| promotion.attachment.entity_id);
            let attached = attach_or_reactivate_entity(root, facet, read_as, "Atlas", "")
                .ok()
                .and_then(|attached| {
                    attached.relationship["entity_id"]
                        .as_str()
                        .map(str::to_owned)
                });
            if prepared.as_deref() != expected || attached.as_deref() != expected {
                wrong.push(format!(
                    "{read_as} in {facet}, {saved:?} saved: review {prepared:?}, by hand {attached:?}, not {expected:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_days_row_stands_for_the_same_named_one_on_its_side() {
    type Saved = &'static [(&'static str, &'static str, &'static str)];
    type Rows = &'static [(&'static str, &'static str)];
    // (saved, the row's name, its type and the entity it stands for)
    let cases: [(Saved, &str, Rows); 8] = [
        (
            &[("atlas", "Atlas", "Person"), ("atlas_2", "Atlas", "Tool")],
            "Atlas",
            &[
                ("Person", "atlas"),
                ("Tool", "atlas_2"),
                ("Project", "atlas_2"),
            ],
        ),
        (
            &[("atlas", "Atlas", "Tool"), ("atlas_2", "Atlas", "Person")],
            "Atlas",
            &[
                ("Person", "atlas_2"),
                ("Tool", "atlas"),
                ("Project", "atlas"),
            ],
        ),
        // The nearest type of two things, whichever has the plain id.
        (
            &[("atlas", "Atlas", "Tool"), ("atlas_2", "Atlas", "Project")],
            "Atlas",
            &[("Tool", "atlas"), ("Project", "atlas_2")],
        ),
        (
            &[
                ("ca_phe_ha", "Cà Phê Hạ", "Company"),
                ("ca_phe_ha_2", "Cà Phê Hà", "Company"),
            ],
            "Cà Phê Hà",
            &[("Company", "ca_phe_ha_2")],
        ),
        (
            &[
                ("ca_phe_ha", "Cà Phê Hạ", "Company"),
                ("ca_phe_ha_2", "Cà Phê Hà", "Company"),
            ],
            "Cà Phê Hạ",
            &[("Company", "ca_phe_ha")],
        ),
        // Renamed from Atlas, with the id kept.
        (
            &[("atlas", "Compass", "Tool"), ("atlas_2", "Atlas", "Person")],
            "Atlas",
            &[("Person", "atlas_2")],
        ),
        (
            &[("atlas", "Compass", "Person"), ("atlas_2", "Atlas", "Tool")],
            "Atlas",
            &[("Tool", "atlas_2")],
        ),
        // Only the other side has it, so it's still that one's.
        (
            &[("atlas", "Atlas", "Person")],
            "Atlas",
            &[("Person", "atlas"), ("Tool", "atlas")],
        ),
    ];
    let mut wrong = Vec::new();
    for (entities, name, rows) in cases {
        let journal = journal(entities);
        let saved = solstone_core_entity::load_all_journal_entities(journal.path()).unwrap();
        let live = solstone_core_entity::LiveTypes::of(&saved);
        let slug = solstone_core_entity_matching::entity_slug(name);
        for (kind, id) in rows {
            let found = live.row_entity_id(Some(&slug), name, Some(kind));
            if found.as_deref() != Some(*id) {
                wrong.push(format!(
                    "{kind} {name}, {entities:?} saved: {found:?}, not {id}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Neither is in the facet yet, so imported history that names one brings it in.
#[test]
fn history_brings_in_the_one_on_the_names_side() {
    for saved in [
        [("atlas", "Atlas", "Person"), ("atlas_2", "Atlas", "Tool")],
        [("atlas", "Atlas", "Tool"), ("atlas_2", "Atlas", "Person")],
    ] {
        for (id, _, kind) in saved {
            let journal = journal(&saved);
            let outcome =
                create_or_attach_facet_entity(journal.path(), "work", kind, "Atlas", "").unwrap();
            assert!(
                matches!(&outcome, FacetEntityEnsureOutcome::Attached { entity_id, .. } if entity_id == id),
                "{kind} with {saved:?}: {outcome:?}"
            );
        }
    }
}
