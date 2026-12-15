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
use solstone_core_entity::{
    ResolvedEntityIdentities, every_journal_entity_with_resolved_identities,
};

use crate::{
    FacetDeclarationSnapshot, FacetStoreError, ScopedFacetEntity,
    list_scoped_facet_entities_tolerant_with_identities, observation_summary,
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

    let (_, resolved_identities) = every_journal_entity_with_resolved_identities(journal_root)
        .unwrap_or_else(|_| (Vec::new(), HashMap::new()));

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
        let live = list_scoped_facet_entities_tolerant_with_identities(
            journal_root,
            facet,
            false,
            false,
            &resolved_identities,
        )
        .unwrap_or_default();
        let mut has_principal = false;
        let mut entries = Vec::new();
        for entity in live {
            if is_principal_identity(&entity.identity) {
                has_principal = true;
                continue;
            }
            if is_placeholder_identity(&entity.entity_id, &entity.identity) {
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

/// Single-entity clue result matching [`compute_facet_clues_roster`] without
/// scanning observations across every facet when avoidable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityClueStatus {
    pub clue_facet: Option<String>,
    pub active_facet_count: usize,
}

/// Per-facet active link stats for one entity:
/// `facet_slug -> Vec<(relationship_dir, observation_count, latest_observed_at)>`.
pub type EntityFacetActiveLinks = BTreeMap<String, Vec<(String, usize, Option<i64>)>>;

/// Determine whether `entity_id` currently occupies a top-20 clue slot in one
/// active facet, reusing preloaded identities and the entity's own per-facet
/// link observation counts.
pub fn clue_facet_for_entity(
    journal_root: &Path,
    entity_id: &str,
    entity_identity: &Value,
    entity_active_links: &EntityFacetActiveLinks,
    resolved_identities: &ResolvedEntityIdentities,
) -> Result<EntityClueStatus, FacetStoreError> {
    let inventory = observe_declared_facet_inventory(journal_root)?;
    let mut enabled_facets: Vec<String> = Vec::new();
    for facet in &inventory.enabled {
        if let Ok(Some(_)) = observe_facet_declaration(journal_root, facet) {
            enabled_facets.push(facet.clone());
        }
    }
    let active_facet_count = enabled_facets.len();
    if active_facet_count < 2
        || entity_identity.get("blocked") == Some(&Value::Bool(true))
        || is_principal_identity(entity_identity)
        || is_placeholder_identity(entity_id, entity_identity)
    {
        return Ok(EntityClueStatus {
            clue_facet: None,
            active_facet_count,
        });
    }

    let mut by_facet: BTreeMap<String, usize> = BTreeMap::new();
    for facet in &enabled_facets {
        if let Some(links) = entity_active_links.get(facet)
            && !links.is_empty()
        {
            let total = links
                .iter()
                .map(|(_, count, _)| *count)
                .fold(0usize, usize::saturating_add);
            by_facet.insert(facet.clone(), total);
        }
    }
    if by_facet.is_empty() {
        return Ok(EntityClueStatus {
            clue_facet: None,
            active_facet_count,
        });
    }

    let Some((winner_facet, _)) = majority_facet(&by_facet) else {
        return Ok(EntityClueStatus {
            clue_facet: None,
            active_facet_count,
        });
    };

    let winner_links = list_scoped_facet_entities_tolerant_with_identities(
        journal_root,
        &winner_facet,
        false,
        false,
        resolved_identities,
    )
    .unwrap_or_default();
    let winner_live: Vec<ScopedFacetEntity> = winner_links
        .into_iter()
        .filter(|e| {
            !is_principal_identity(&e.identity)
                && !is_placeholder_identity(&e.entity_id, &e.identity)
        })
        .collect();

    if !winner_live.iter().any(|e| e.entity_id == entity_id) {
        return Ok(EntityClueStatus {
            clue_facet: None,
            active_facet_count,
        });
    }

    if winner_live.len() <= MAX_CLUES_PER_FACET {
        return Ok(EntityClueStatus {
            clue_facet: Some(winner_facet),
            active_facet_count,
        });
    }

    let my_name_lower = identity_field(entity_identity, "name").to_lowercase();
    let my_best = entity_active_links.get(&winner_facet).and_then(|links| {
        links
            .iter()
            .map(|(rel_dir, count, obs)| {
                (
                    Reverse(*count),
                    Reverse(obs.unwrap_or(0)),
                    my_name_lower.clone(),
                    rel_dir.clone(),
                )
            })
            .min()
    });
    let Some(my_best_key) = my_best else {
        return Ok(EntityClueStatus {
            clue_facet: None,
            active_facet_count,
        });
    };

    // Score every other link in winner_facet and keep only links that rank
    // ahead of our best link.
    let mut winner_totals_by_entity: HashMap<String, usize> = HashMap::new();
    let mut better_links: Vec<String> = Vec::new();
    for entry in &winner_live {
        if entry.entity_id == entity_id {
            continue;
        }
        let (notes, latest_observed_at) = observation_signal(journal_root, &winner_facet, entry);
        let total_entry = winner_totals_by_entity
            .entry(entry.entity_id.clone())
            .or_insert(0);
        *total_entry = total_entry.saturating_add(notes);
        let entry_key = (
            Reverse(notes),
            Reverse(latest_observed_at.unwrap_or(0)),
            identity_field(&entry.identity, "name").to_lowercase(),
            entry.relationship_dir.clone(),
        );
        if entry_key < my_best_key {
            better_links.push(entry.entity_id.clone());
        }
    }

    if better_links.len() < MAX_CLUES_PER_FACET {
        return Ok(EntityClueStatus {
            clue_facet: Some(winner_facet),
            active_facet_count,
        });
    }

    // Only competitors that beat our rank in winner_facet need cross-facet
    // distinctiveness checks. Load other enabled facets' links once.
    let candidate_ids: std::collections::HashSet<&str> =
        better_links.iter().map(String::as_str).collect();
    let mut other_links_by_entity: HashMap<String, Vec<(String, ScopedFacetEntity)>> =
        HashMap::new();
    for other_facet in &enabled_facets {
        if other_facet == &winner_facet {
            continue;
        }
        let other_live = list_scoped_facet_entities_tolerant_with_identities(
            journal_root,
            other_facet,
            false,
            false,
            resolved_identities,
        )
        .unwrap_or_default();
        for link in other_live {
            if candidate_ids.contains(link.entity_id.as_str()) {
                other_links_by_entity
                    .entry(link.entity_id.clone())
                    .or_default()
                    .push((other_facet.clone(), link));
            }
        }
    }

    let mut distinctive_cache: HashMap<String, bool> = HashMap::new();
    let mut distinctive_better = 0usize;
    for comp_id in &better_links {
        let is_distinct = if let Some(&cached) = distinctive_cache.get(comp_id) {
            cached
        } else {
            let distinct = match other_links_by_entity.get(comp_id) {
                None => true,
                Some(others) => {
                    let mut comp_by_facet: BTreeMap<String, usize> = BTreeMap::new();
                    comp_by_facet.insert(
                        winner_facet.clone(),
                        winner_totals_by_entity.get(comp_id).copied().unwrap_or(0),
                    );
                    for (other_facet, link) in others {
                        let (count, _) = observation_signal(journal_root, other_facet, link);
                        let slot = comp_by_facet.entry(other_facet.clone()).or_insert(0);
                        *slot = slot.saturating_add(count);
                    }
                    is_facet_distinctive(&winner_facet, &comp_by_facet)
                }
            };
            distinctive_cache.insert(comp_id.clone(), distinct);
            distinct
        };
        if is_distinct {
            distinctive_better += 1;
            if distinctive_better >= MAX_CLUES_PER_FACET {
                return Ok(EntityClueStatus {
                    clue_facet: None,
                    active_facet_count,
                });
            }
        }
    }

    Ok(EntityClueStatus {
        clue_facet: Some(winner_facet),
        active_facet_count,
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

fn is_placeholder_identity(entity_id: &str, identity: &Value) -> bool {
    solstone_core_entity::is_placeholder_name_or_slug(entity_id)
        || solstone_core_entity::is_placeholder_name_or_slug(&identity_field(identity, "name"))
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

        // Single-entity fast path must match compute_facet_clues_roster for every entity.
        let (_, resolved_identities) =
            every_journal_entity_with_resolved_identities(root.path()).unwrap();
        let enabled_facets = ["work", "home"];
        for (entity_id, (_, identity)) in &resolved_identities {
            let mut active_links: BTreeMap<String, Vec<(String, usize, Option<i64>)>> =
                BTreeMap::new();
            for facet in enabled_facets {
                let links = crate::list_scoped_facet_links_for_entity(
                    root.path(),
                    facet,
                    entity_id,
                    entity_id,
                    identity,
                    false,
                )
                .unwrap();
                for link in links {
                    let (count, obs) = observation_signal(root.path(), facet, &link);
                    active_links.entry(facet.to_owned()).or_default().push((
                        link.relationship_dir,
                        count,
                        obs,
                    ));
                }
            }
            let status = clue_facet_for_entity(
                root.path(),
                entity_id,
                identity,
                &active_links,
                &resolved_identities,
            )
            .unwrap();
            assert_eq!(status.active_facet_count, 2, "entity={entity_id}");
            assert_eq!(
                status.clue_facet.as_deref(),
                roster
                    .clue_facet_by_entity
                    .get(entity_id)
                    .map(String::as_str),
                "clue_facet_for_entity diverged for entity={entity_id}"
            );
        }
    }

    #[test]
    fn placeholder_entities_are_excluded_from_clues_roster_and_single_entity_parity() {
        let root = tempfile::tempdir().unwrap();
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        declaration(root.path(), "home", r#"{"title":"Home"}"#);

        // High-observation placeholder attached to both facets must never take
        // a top-20 clue slot or show up as listed, waiting, or shared.
        attach(
            root.path(),
            "work",
            "speaker_2",
            "Speaker 2",
            "Person",
            "",
            200,
            9_000,
        );
        attach(
            root.path(),
            "home",
            "speaker_2",
            "Speaker 2",
            "Person",
            "",
            50,
            9_000,
        );

        // 21 real entities on work so winner_live.len() == 21 > MAX_CLUES_PER_FACET,
        // exercising the over-cap ranking loop in clue_facet_for_entity.
        for idx in 1..=21usize {
            let id = format!("person_{idx:02}");
            let name = format!("Person {idx:02}");
            attach(
                root.path(),
                "work",
                &id,
                &name,
                "Person",
                "",
                50 - idx,
                1_000 + idx as i64,
            );
        }

        let roster = compute_facet_clues_roster(root.path()).unwrap();
        let work = roster.facets.iter().find(|f| f.facet == "work").unwrap();
        let home = roster.facets.iter().find(|f| f.facet == "home").unwrap();
        assert_eq!(work.attached_count, 21);
        assert_eq!(work.listed.len(), MAX_CLUES_PER_FACET);
        assert_eq!(work.waiting.len(), 1);
        assert_eq!(work.waiting[0].entity_id, "person_21");
        assert!(work.listed.iter().any(|e| e.entity_id == "person_20"));
        assert!(!work.listed.iter().any(|e| e.entity_id == "speaker_2"));
        assert!(!work.waiting.iter().any(|e| e.entity_id == "speaker_2"));
        assert!(!work.shared.iter().any(|e| e.entity_id == "speaker_2"));
        assert!(!home.shared.iter().any(|e| e.entity_id == "speaker_2"));
        assert_eq!(roster.clue_facet_by_entity.get("speaker_2"), None);
        assert_eq!(
            roster
                .clue_facet_by_entity
                .get("person_20")
                .map(String::as_str),
            Some("work")
        );
        assert_eq!(roster.clue_facet_by_entity.get("person_21"), None);

        // Single-entity fast path must match compute_facet_clues_roster for all 22 entities.
        let (_, resolved_identities) =
            every_journal_entity_with_resolved_identities(root.path()).unwrap();
        for (entity_id, (_, identity)) in &resolved_identities {
            let mut active_links: EntityFacetActiveLinks = BTreeMap::new();
            for facet in ["work", "home"] {
                let links = crate::list_scoped_facet_links_for_entity(
                    root.path(),
                    facet,
                    entity_id,
                    entity_id,
                    identity,
                    false,
                )
                .unwrap();
                for link in links {
                    let (count, obs) = observation_signal(root.path(), facet, &link);
                    active_links.entry(facet.to_owned()).or_default().push((
                        link.relationship_dir,
                        count,
                        obs,
                    ));
                }
            }
            let status = clue_facet_for_entity(
                root.path(),
                entity_id,
                identity,
                &active_links,
                &resolved_identities,
            )
            .unwrap();
            assert_eq!(
                status.clue_facet.as_deref(),
                roster
                    .clue_facet_by_entity
                    .get(entity_id)
                    .map(String::as_str),
                "clue_facet_for_entity diverged for entity={entity_id}"
            );
        }
    }
}
