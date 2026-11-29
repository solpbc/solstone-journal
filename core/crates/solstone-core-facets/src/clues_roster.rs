// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared facet clues roster read by both the `$facets` prompt builder and the
//! owner-facing clues views.
//!
//! Keeping the ranking, majority-share rule, principal exclusion, and per-facet
//! cap in one module guarantees the owner always sees the exact 20 names per
//! facet that help place moments in the right facet.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use solstone_core_entity::read_identity_map;

use crate::{
    FacetDeclarationSnapshot, FacetStoreError, ScopedFacetEntity,
    list_scoped_facet_entities_tolerant_with_resolved_ids, observation_summary,
    observe_declared_facet_inventory, observe_facet_declaration,
};

/// Maximum number of clue names listed per active facet in `$facets`.
pub const MAX_CLUES_PER_FACET: usize = 20;

/// One facet's share of an entity's saved notes across active facets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FacetNoteShare {
    pub facet: String,
    pub title: String,
    pub notes: usize,
}

/// A distinctive entity ranked for a facet's clues list (either in the top 20
/// `listed` slots or `waiting` behind #20).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClueRosterEntry {
    pub entity_id: String,
    pub name: String,
    pub entity_type: String,
    pub notes: usize,
    pub latest_observed_at: Option<i64>,
    pub total_notes: usize,
    pub other_facets: Vec<FacetNoteShare>,
}

/// An entity attached to multiple active facets that does not hold a strict
/// majority (>50%) of its notes in this facet, so it is held out of this
/// facet's clues list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SharedRosterEntry {
    pub entity_id: String,
    pub name: String,
    pub entity_type: String,
    pub notes: usize,
    pub latest_observed_at: Option<i64>,
    pub total_notes: usize,
    pub other_facets: Vec<FacetNoteShare>,
    pub winner_facet: Option<String>,
    pub winner_title: Option<String>,
    pub winner_notes: Option<usize>,
    pub winner_in_top_20: bool,
}

/// Clues roster state for a single declared facet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FacetCluesRoster {
    pub facet: String,
    pub title: String,
    pub description: String,
    pub color: String,
    pub emoji: String,
    pub icon: String,
    pub muted: bool,
    pub attached_count: usize,
    pub has_principal: bool,
    pub listed: Vec<ClueRosterEntry>,
    pub waiting: Vec<ClueRosterEntry>,
    pub shared: Vec<SharedRosterEntry>,
}

/// Whole-journal clues roster across all declared facets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JournalCluesRoster {
    pub cap: usize,
    pub active_facet_count: usize,
    /// Enabled (non-muted) facets with readable declarations, in inventory order.
    pub facets: Vec<FacetCluesRoster>,
    /// Muted facets with readable declarations, in inventory order. Muted facets
    /// receive no clues and never dilute active facets' note totals.
    pub muted_facets: Vec<FacetCluesRoster>,
    /// Map from `entity_id` to the active facet slug where it currently holds a
    /// top-20 clue slot.
    pub clue_facet_by_entity: BTreeMap<String, String>,
}

/// In the names-only roster used to tell facets apart, an entity attached to
/// more than one active facet belongs only under a facet that holds strictly
/// more than half of its saved notes across active facets. Single-facet
/// attachments always pass (even with zero notes); multi-facet ties or
/// zero-note shared attachments stay out.
pub fn is_facet_distinctive(facet: &str, by_facet: &BTreeMap<String, usize>) -> bool {
    if by_facet.len() <= 1 {
        return true;
    }
    let total = by_facet
        .values()
        .copied()
        .fold(0usize, usize::saturating_add);
    if total == 0 {
        return false;
    }
    let count = by_facet.get(facet).copied().unwrap_or(0);
    count.saturating_mul(2) > total
}

/// Compute the clues roster across every declared facet in `journal_root`.
///
/// Malformed sibling declarations or relationships are skipped; an unreadable
/// facet inventory returns `Err`.
pub fn compute_facet_clues_roster(
    journal_root: &Path,
) -> Result<JournalCluesRoster, FacetStoreError> {
    let inventory = observe_declared_facet_inventory(journal_root)?;

    let mut enabled_decls: Vec<(String, FacetDeclarationSnapshot)> = Vec::new();
    for facet in &inventory.enabled {
        if let Ok(Some(declaration)) = observe_facet_declaration(journal_root, facet) {
            enabled_decls.push((facet.clone(), declaration));
        }
    }

    let mut muted_facets: Vec<FacetCluesRoster> = Vec::new();
    for facet in &inventory.muted {
        if let Ok(Some(declaration)) = observe_facet_declaration(journal_root, facet) {
            muted_facets.push(FacetCluesRoster {
                facet: facet.clone(),
                title: declaration.title,
                description: declaration.description,
                color: declaration.color,
                emoji: declaration.emoji,
                icon: declaration.icon.unwrap_or_default(),
                muted: true,
                attached_count: 0,
                has_principal: false,
                listed: Vec::new(),
                waiting: Vec::new(),
                shared: Vec::new(),
            });
        }
    }

    if enabled_decls.is_empty() {
        return Ok(JournalCluesRoster {
            cap: MAX_CLUES_PER_FACET,
            active_facet_count: 0,
            facets: Vec::new(),
            muted_facets,
            clue_facet_by_entity: BTreeMap::new(),
        });
    }

    let resolved: HashMap<String, String> = read_identity_map(journal_root)
        .map(|map| map.resolved)
        .unwrap_or_default();

    let titles_by_facet: HashMap<String, String> = enabled_decls
        .iter()
        .map(|(slug, decl)| {
            let display = if decl.title.is_empty() {
                slug.clone()
            } else {
                decl.title.clone()
            };
            (slug.clone(), display)
        })
        .collect();

    struct RawFacetEntities {
        has_principal: bool,
        entries: Vec<(usize, Option<i64>, ScopedFacetEntity)>,
    }

    let mut per_facet: Vec<RawFacetEntities> = Vec::with_capacity(enabled_decls.len());
    let mut notes_by_entity: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();

    for (facet, _) in &enabled_decls {
        let live = list_scoped_facet_entities_tolerant_with_resolved_ids(
            journal_root,
            facet,
            false,
            false,
            &resolved,
        )
        .unwrap_or_default();
        let mut has_principal = false;
        let mut entries = Vec::new();
        for entity in live {
            if is_principal_identity(&entity.identity) {
                has_principal = true;
                continue;
            }
            let (count, observed_at) = observation_signal(journal_root, facet, &entity);
            let facet_counts = notes_by_entity.entry(entity.entity_id.clone()).or_default();
            let entry = facet_counts.entry(facet.clone()).or_insert(0);
            *entry = entry.saturating_add(count);
            entries.push((count, observed_at, entity));
        }
        per_facet.push(RawFacetEntities {
            has_principal,
            entries,
        });
    }

    let mut facets: Vec<FacetCluesRoster> = Vec::with_capacity(enabled_decls.len());
    let mut clue_facet_by_entity: BTreeMap<String, String> = BTreeMap::new();

    for ((facet, declaration), raw) in enabled_decls.into_iter().zip(per_facet) {
        let attached_count = raw.entries.len();
        let mut distinctive: Vec<ClueRosterEntry> = Vec::new();
        let mut shared: Vec<SharedRosterEntry> = Vec::new();

        for (notes, latest_observed_at, entity) in raw.entries {
            let name = identity_field(&entity.identity, "name");
            let entity_type = identity_field(&entity.identity, "type");
            let by_facet = notes_by_entity.get(&entity.entity_id);
            let total_notes = by_facet
                .map(|map| map.values().copied().fold(0usize, usize::saturating_add))
                .unwrap_or(notes);
            let other_facets = build_other_facets(&facet, by_facet, &titles_by_facet);

            let is_distinctive = by_facet.is_none_or(|map| is_facet_distinctive(&facet, map));
            if is_distinctive {
                distinctive.push(ClueRosterEntry {
                    entity_id: entity.entity_id,
                    name,
                    entity_type,
                    notes,
                    latest_observed_at,
                    total_notes,
                    other_facets,
                });
            } else {
                let winner = by_facet.and_then(majority_facet);
                let (winner_facet, winner_title, winner_notes) = match winner {
                    Some((winner_slug, winner_count)) => {
                        let title = titles_by_facet
                            .get(&winner_slug)
                            .cloned()
                            .unwrap_or_else(|| winner_slug.clone());
                        (Some(winner_slug), Some(title), Some(winner_count))
                    }
                    None => (None, None, None),
                };
                shared.push(SharedRosterEntry {
                    entity_id: entity.entity_id,
                    name,
                    entity_type,
                    notes,
                    latest_observed_at,
                    total_notes,
                    other_facets,
                    winner_facet,
                    winner_title,
                    winner_notes,
                    winner_in_top_20: false,
                });
            }
        }

        distinctive.sort_by(|left, right| {
            (
                Reverse(left.notes),
                Reverse(left.latest_observed_at.unwrap_or(0)),
                left.name.to_lowercase(),
            )
                .cmp(&(
                    Reverse(right.notes),
                    Reverse(right.latest_observed_at.unwrap_or(0)),
                    right.name.to_lowercase(),
                ))
        });

        shared.sort_by(|left, right| {
            (
                Reverse(left.notes),
                Reverse(left.latest_observed_at.unwrap_or(0)),
                left.name.to_lowercase(),
            )
                .cmp(&(
                    Reverse(right.notes),
                    Reverse(right.latest_observed_at.unwrap_or(0)),
                    right.name.to_lowercase(),
                ))
        });

        let waiting = if distinctive.len() > MAX_CLUES_PER_FACET {
            distinctive.split_off(MAX_CLUES_PER_FACET)
        } else {
            Vec::new()
        };
        let listed = distinctive;

        for entry in &listed {
            clue_facet_by_entity
                .entry(entry.entity_id.clone())
                .or_insert_with(|| facet.clone());
        }

        facets.push(FacetCluesRoster {
            facet,
            title: declaration.title,
            description: declaration.description,
            color: declaration.color,
            emoji: declaration.emoji,
            icon: declaration.icon.unwrap_or_default(),
            muted: false,
            attached_count,
            has_principal: raw.has_principal,
            listed,
            waiting,
            shared,
        });
    }

    // Back-fill whether each shared entry's majority winner actually occupies a
    // top-20 clue slot in that winning facet.
    for roster in &mut facets {
        for entry in &mut roster.shared {
            entry.winner_in_top_20 = entry
                .winner_facet
                .as_ref()
                .is_some_and(|winner| clue_facet_by_entity.get(&entry.entity_id) == Some(winner));
        }
    }

    let active_facet_count = facets.len();
    Ok(JournalCluesRoster {
        cap: MAX_CLUES_PER_FACET,
        active_facet_count,
        facets,
        muted_facets,
        clue_facet_by_entity,
    })
}

fn majority_facet(by_facet: &BTreeMap<String, usize>) -> Option<(String, usize)> {
    if by_facet.len() <= 1 {
        return by_facet
            .iter()
            .next()
            .map(|(facet, &count)| (facet.clone(), count));
    }
    let total = by_facet
        .values()
        .copied()
        .fold(0usize, usize::saturating_add);
    if total == 0 {
        return None;
    }
    by_facet
        .iter()
        .find(|&(_, &count)| count.saturating_mul(2) > total)
        .map(|(facet, &count)| (facet.clone(), count))
}

fn build_other_facets(
    current_facet: &str,
    by_facet: Option<&BTreeMap<String, usize>>,
    titles_by_facet: &HashMap<String, String>,
) -> Vec<FacetNoteShare> {
    let Some(by_facet) = by_facet else {
        return Vec::new();
    };
    let mut others: Vec<FacetNoteShare> = by_facet
        .iter()
        .filter(|(slug, _)| slug.as_str() != current_facet)
        .map(|(slug, &notes)| FacetNoteShare {
            facet: slug.clone(),
            title: titles_by_facet
                .get(slug)
                .cloned()
                .unwrap_or_else(|| slug.clone()),
            notes,
        })
        .collect();
    others.sort_by(|left, right| {
        (Reverse(left.notes), left.title.to_lowercase(), &left.facet).cmp(&(
            Reverse(right.notes),
            right.title.to_lowercase(),
            &right.facet,
        ))
    });
    others
}

fn observation_signal(
    journal_root: &Path,
    facet_dir: &str,
    entity: &ScopedFacetEntity,
) -> (usize, Option<i64>) {
    observation_summary(journal_root, facet_dir, &entity.relationship_dir)
        .map(|summary| (summary.count as usize, summary.latest_observed_at))
        .unwrap_or((0, None))
}

fn identity_field(identity: &Value, key: &str) -> String {
    identity
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn is_principal_identity(identity: &Value) -> bool {
    identity.get("is_principal").is_some_and(value_is_truthy)
}

fn value_is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_some_and(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    fn declaration(root: &Path, facet: &str, content: &str) {
        let dir = root.join("facets").join(facet);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("facet.json"), content).unwrap();
    }

    #[allow(clippy::too_many_arguments)]
    fn attach(
        root: &Path,
        facet: &str,
        entity_id: &str,
        name: &str,
        entity_type: &str,
        extra_identity: &str,
        notes: usize,
        observed_at: i64,
    ) {
        let entity_dir = root.join("entities").join(entity_id);
        fs::create_dir_all(&entity_dir).unwrap();
        let identity = if extra_identity.is_empty() {
            format!(r#"{{"id":"{entity_id}","name":"{name}","type":"{entity_type}"}}"#)
        } else {
            format!(
                r#"{{"id":"{entity_id}","name":"{name}","type":"{entity_type}",{extra_identity}}}"#
            )
        };
        fs::write(entity_dir.join("entity.json"), identity).unwrap();

        let link_dir = root
            .join("facets")
            .join(facet)
            .join("entities")
            .join(entity_id);
        fs::create_dir_all(&link_dir).unwrap();
        fs::write(
            link_dir.join("entity.json"),
            format!(r#"{{"entity_id":"{entity_id}"}}"#),
        )
        .unwrap();
        if notes > 0 {
            let lines: Vec<String> = (1..=notes)
                .map(|i| {
                    format!(
                        r#"{{"id":{i},"content":"note-{facet}-{entity_id}-{i}","observed_at":{observed_at}}}"#
                    )
                })
                .collect();
            fs::write(link_dir.join("observations.jsonl"), lines.join("\n") + "\n").unwrap();
        }
    }

    #[test]
    fn roster_splits_listed_waiting_shared_and_tracks_winner_top_20() {
        let root = tempfile::tempdir().unwrap();
        declaration(
            root.path(),
            "work",
            r#"{"title":"Work","description":"Job"}"#,
        );
        declaration(
            root.path(),
            "home",
            r#"{"title":"Home","description":"Life"}"#,
        );
        declaration(
            root.path(),
            "archive",
            r#"{"title":"Archive","muted":true}"#,
        );

        // Principal in work should be excluded from clues and flag has_principal.
        attach(
            root.path(),
            "work",
            "owner",
            "Jordan",
            "Person",
            r#""is_principal":true"#,
            50,
            2_000,
        );

        // 20 high-note work-only entities fill work's top 20.
        for i in 0..20 {
            let id = format!("w{i:02}");
            let name = format!("Worker {i:02}");
            attach(root.path(), "work", &id, &name, "Person", "", 20 + i, 1_000);
        }

        // Alice has 10 notes in work and 2 in home -> majority is work, BUT
        // work's top 20 all have 20..39 notes, so Alice is waiting behind #20
        // in work and shared (winner_in_top_20 = false) in home!
        attach(
            root.path(),
            "work",
            "alice",
            "Alice",
            "Person",
            "",
            10,
            1_500,
        );
        attach(
            root.path(),
            "home",
            "alice",
            "Alice",
            "Person",
            "",
            2,
            1_500,
        );

        // Bob has 60 notes in work and 3 in home -> wins top 20 in work AND
        // shows winner_in_top_20 = true in home's shared bucket!
        attach(root.path(), "work", "bob", "Bob", "Person", "", 60, 1_600);
        attach(root.path(), "home", "bob", "Bob", "Person", "", 3, 1_600);

        // Tied entity (2 vs 2) -> shared in both with winner_facet = None.
        attach(root.path(), "work", "mac", "MacBook", "Tool", "", 2, 1_200);
        attach(root.path(), "home", "mac", "MacBook", "Tool", "", 2, 1_200);

        // Home-only with 0 notes -> distinctive & listed in home.
        attach(root.path(), "home", "fido", "Fido", "Pet", "", 0, 0);

        // Muted archive notes must NOT dilute home.
        attach(root.path(), "home", "mom", "Mom", "Person", "", 1, 1_000);
        attach(
            root.path(),
            "archive",
            "mom",
            "Mom",
            "Person",
            "",
            20,
            1_000,
        );

        let roster = compute_facet_clues_roster(root.path()).unwrap();
        assert_eq!(roster.cap, 20);
        assert_eq!(roster.active_facet_count, 2);
        assert_eq!(roster.muted_facets.len(), 1);
        assert_eq!(roster.muted_facets[0].facet, "archive");
        assert!(roster.muted_facets[0].muted);

        let work = roster.facets.iter().find(|f| f.facet == "work").unwrap();
        let home = roster.facets.iter().find(|f| f.facet == "home").unwrap();

        assert!(work.has_principal);
        assert!(!home.has_principal);
        assert_eq!(work.listed.len(), 20);
        assert_eq!(work.listed[0].entity_id, "bob");
        assert_eq!(work.listed[0].total_notes, 63);
        assert_eq!(work.listed[0].other_facets.len(), 1);
        assert_eq!(work.listed[0].other_facets[0].facet, "home");

        // w00 (20 notes) and alice (10 notes) are waiting behind #20 in work.
        assert_eq!(work.waiting.len(), 2);
        assert_eq!(work.waiting[0].entity_id, "w00");
        assert_eq!(work.waiting[1].entity_id, "alice");

        // MacBook is shared in work with no winner.
        assert_eq!(work.shared.len(), 1);
        assert_eq!(work.shared[0].entity_id, "mac");
        assert_eq!(work.shared[0].winner_facet, None);
        assert!(!work.shared[0].winner_in_top_20);

        // Home lists Mom (1 note) and Fido (0 notes).
        let home_listed_ids: Vec<&str> = home.listed.iter().map(|e| e.entity_id.as_str()).collect();
        assert_eq!(home_listed_ids, vec!["mom", "fido"]);

        // Home shared has Bob (winner_in_top_20 = true), Alice (winner_in_top_20 = false), MacBook (None).
        let bob_shared = home.shared.iter().find(|e| e.entity_id == "bob").unwrap();
        assert_eq!(bob_shared.winner_facet.as_deref(), Some("work"));
        assert!(bob_shared.winner_in_top_20);
        let alice_shared = home.shared.iter().find(|e| e.entity_id == "alice").unwrap();
        assert_eq!(alice_shared.winner_facet.as_deref(), Some("work"));
        assert!(!alice_shared.winner_in_top_20);
        let mac_shared = home.shared.iter().find(|e| e.entity_id == "mac").unwrap();
        assert_eq!(mac_shared.winner_facet, None);
        assert!(!mac_shared.winner_in_top_20);

        // clue_facet_by_entity maps top-20 listed entities only.
        assert_eq!(
            roster.clue_facet_by_entity.get("bob").map(String::as_str),
            Some("work")
        );
        assert_eq!(
            roster.clue_facet_by_entity.get("mom").map(String::as_str),
            Some("home")
        );
        assert_eq!(
            roster.clue_facet_by_entity.get("fido").map(String::as_str),
            Some("home")
        );
        assert_eq!(roster.clue_facet_by_entity.get("alice"), None);
        assert_eq!(roster.clue_facet_by_entity.get("owner"), None);
    }
}
