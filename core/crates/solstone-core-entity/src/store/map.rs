// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use serde_json::Value;

use solstone_core_journal_io::{
    ContainedChildFile, DirEntryKind, contained_path, inspect_contained_child_file,
    list_dir_entries, resolve_journal_path,
};

use super::error::EntityStoreError;
use super::identity::{
    IdentityObservation, IdentitySnapshot, observe_entity_identity, observe_entity_identity_at,
    read_entity_identity, read_entity_identity_at,
};

/// In-memory lookup from effective identity id to its entity directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityIdentityMap {
    pub resolved: HashMap<String, String>,
    pub losers: Vec<IdentityMapLoser>,
    /// The effective ids whose stored type is Place.
    pub places: BTreeSet<String>,
}

impl EntityIdentityMap {
    /// Whether one of two saved entities is a person and the other a place.
    /// Nothing suggests merging such a pair, so in a suggestion one of them has
    /// changed since.
    pub fn is_person_and_place(&self, journal_root: &Path, one: &str, other: &str) -> bool {
        let someone = match (self.places.contains(one), self.places.contains(other)) {
            (true, false) => other,
            (false, true) => one,
            _ => return false,
        };
        self.resolved.get(someone).is_some_and(|entity_dir| {
            matches!(
                read_entity_identity(journal_root, entity_dir),
                Ok(Some(identity)) if solstone_core_entity_matching::entity_type_is_person(
                    identity.value().get("type").and_then(Value::as_str),
                )
            )
        })
    }
}

/// In-memory grouping from effective identity id to every matching directory.
///
/// Each group is ordered deterministically: explicit written identities first,
/// then directory fallbacks, with lexical directory-name tie breaking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityIdentityGroupMap {
    pub groups: HashMap<String, Vec<String>>,
    pub losers: Vec<IdentityMapLoser>,
}

/// Effective-identity groups with non-empty display names keyed by folder and effective id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedIdentityGroups {
    pub groups: EntityIdentityGroupMap,
    pub names: BTreeMap<String, String>,
    /// Folders and effective ids whose stored type is Place.
    pub places: BTreeSet<String>,
    /// Folders and effective ids of the entities the owner has hidden.
    pub hidden: BTreeSet<String>,
}

/// An entity omitted from the identity map with its visible reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityMapLoser {
    pub entity_dir: String,
    pub reason: IdentityMapLoserReason,
}

/// Why one entity was not resolved into the identity map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityMapLoserReason {
    CollisionLost,
    Malformed { message: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum IdentitySource {
    Written,
    DirectoryFallback,
}

/// Build a deterministic, non-persisted durable identity lookup.
///
/// Each call lists `entities/` and reads every identity in it, so a caller
/// going through many entities reads the map once and passes it, or the folder
/// it gives, to what it calls: once per item is quadratic in the journal.
pub fn read_identity_map(journal_root: &Path) -> Result<EntityIdentityMap, EntityStoreError> {
    let (groups, mut losers) = identity_groups(journal_root)?;
    let mut resolved = HashMap::new();
    let mut places = BTreeSet::new();
    for (identity_id, candidates) in groups {
        let (winner, identity) = candidates
            .first()
            .expect("non-empty identity candidate group");
        if snapshot_is_place(identity) {
            places.insert(identity_id.clone());
        }
        resolved.insert(identity_id, winner.clone());
        losers.extend(
            candidates
                .into_iter()
                .skip(1)
                .map(|(entity_dir, _)| IdentityMapLoser {
                    entity_dir,
                    reason: IdentityMapLoserReason::CollisionLost,
                }),
        );
    }
    losers.sort_by(|left, right| left.entity_dir.cmp(&right.entity_dir));
    Ok(EntityIdentityMap {
        resolved,
        losers,
        places,
    })
}

/// Build deterministic effective-identity groups without discarding collisions.
pub fn read_identity_group_map(
    journal_root: &Path,
) -> Result<EntityIdentityGroupMap, EntityStoreError> {
    let (groups, losers) = identity_groups(journal_root)?;
    Ok(EntityIdentityGroupMap {
        groups: groups
            .into_iter()
            .map(|(id, members)| (id, members.into_iter().map(|(dir, _)| dir).collect()))
            .collect(),
        losers,
    })
}

/// Build effective-identity groups with non-empty display names keyed by folder and effective id.
pub fn read_named_identity_groups(
    journal_root: &Path,
) -> Result<NamedIdentityGroups, EntityStoreError> {
    let (groups, losers) = identity_groups(journal_root)?;
    let all_folders: BTreeSet<&str> = groups
        .values()
        .flat_map(|members| members.iter().map(|(dir, _)| dir.as_str()))
        .collect();
    let mut names = BTreeMap::new();
    let mut places = BTreeSet::new();
    let mut hidden = BTreeSet::new();
    let mut keep = |key: &str, snapshot: &IdentitySnapshot| {
        if let Some(name) = snapshot_name(snapshot) {
            names.insert(key.to_owned(), name);
        }
        if snapshot_is_place(snapshot) {
            places.insert(key.to_owned());
        }
        if super::entity_is_hidden(snapshot.value()) {
            hidden.insert(key.to_owned());
        }
    };
    for (effective_id, members) in &groups {
        for (folder, snapshot) in members {
            keep(folder, snapshot);
        }
        // An id that is also another folder's name stays that folder's.
        if let Some((winner_folder, winner)) = members.first()
            && (winner_folder == effective_id || !all_folders.contains(effective_id.as_str()))
        {
            keep(effective_id, winner);
        }
    }
    Ok(NamedIdentityGroups {
        groups: EntityIdentityGroupMap {
            groups: groups
                .into_iter()
                .map(|(id, members)| (id, members.into_iter().map(|(dir, _)| dir).collect()))
                .collect(),
            losers,
        },
        names,
        places,
        hidden,
    })
}

fn snapshot_is_place(identity: &IdentitySnapshot) -> bool {
    identity
        .value()
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("place"))
}

fn snapshot_name(identity: &IdentitySnapshot) -> Option<String> {
    identity
        .value()
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// Folders' identities grouped by effective id, each group with its folders.
pub(super) type IdentityGroups = BTreeMap<String, Vec<(String, IdentitySnapshot)>>;

/// Every readable identity, grouped by effective id, each group in the
/// identity map's order: a written id before a folder fallback, then folders
/// by name. The first of each group is the entity the id resolves to. Each
/// folder's identity is read once. A folder whose identity can't be placed is
/// a malformed loser; a missing or damaged one holds no entity.
pub(super) fn identity_groups(
    journal_root: &Path,
) -> Result<(IdentityGroups, Vec<IdentityMapLoser>), EntityStoreError> {
    identity_groups_in(journal_root, solstone_core_cli_copy::ENGLISH)
}

/// [`observe_entity_identity`] for a caller going through many entities:
/// `entities_dir` is the journal's `entities/`, resolved once with
/// [`contained_path`] rather than again for each.
pub fn observe_contained_entity_identity(
    journal_root: &Path,
    entities_dir: &Path,
    entity_dir: &str,
) -> Result<IdentityObservation, EntityStoreError> {
    let rel = format!("entities/{entity_dir}/entity.json");
    resolve_journal_path(journal_root, &rel)?;
    match inspect_contained_child_file(entities_dir, entity_dir, "entity.json") {
        ContainedChildFile::Present(candidate) => {
            observe_entity_identity_at(&candidate, entity_dir)
        }
        ContainedChildFile::Absent => {
            #[cfg(any(test, feature = "test-hooks"))]
            super::test_counters::test_instrumentation::increment_identity_read();
            Ok(IdentityObservation::Absent)
        }
        ContainedChildFile::Fallback => observe_entity_identity(journal_root, entity_dir),
    }
}

/// Single-pass entity scan that reports whether any folder held a malformed,
/// unreadable, or path-rejected `entity.json` without logging folder slugs.
pub(super) fn observe_identity_groups(
    journal_root: &Path,
) -> Result<(IdentityGroups, bool), EntityStoreError> {
    let entities_dir = contained_path(journal_root, "entities")?;
    #[cfg(any(test, feature = "test-hooks"))]
    super::test_counters::test_instrumentation::increment_entities_dir_listing();
    let mut groups = IdentityGroups::new();
    let mut has_malformed = false;
    for entry in list_dir_entries(&entities_dir)? {
        if entry.kind != DirEntryKind::Directory {
            continue;
        }
        let entity_dir = entry.name.to_string_lossy().into_owned();
        match observe_contained_entity_identity(journal_root, &entities_dir, &entity_dir) {
            Ok(IdentityObservation::Present(identity)) => groups
                .entry(identity.entity_id().to_owned())
                .or_default()
                .push((entity_dir, identity)),
            Ok(IdentityObservation::Absent) => {}
            Ok(IdentityObservation::Malformed(_) | IdentityObservation::Unreadable(_)) | Err(_) => {
                has_malformed = true;
            }
        }
    }
    for members in groups.values_mut() {
        members.sort_by(|(left_dir, left), (right_dir, right)| {
            id_claim(left.was_written(), left_dir).cmp(&id_claim(right.was_written(), right_dir))
        });
    }
    Ok((groups, has_malformed))
}

fn read_contained_entity_identity(
    journal_root: &Path,
    entities_dir: &Path,
    entity_dir: &str,
) -> Result<Option<IdentitySnapshot>, EntityStoreError> {
    let rel = format!("entities/{entity_dir}/entity.json");
    resolve_journal_path(journal_root, &rel)?;
    match inspect_contained_child_file(entities_dir, entity_dir, "entity.json") {
        ContainedChildFile::Present(candidate) => read_entity_identity_at(&candidate, entity_dir),
        ContainedChildFile::Absent => {
            #[cfg(any(test, feature = "test-hooks"))]
            super::test_counters::test_instrumentation::increment_identity_read();
            Ok(None)
        }
        ContainedChildFile::Fallback => read_entity_identity(journal_root, entity_dir),
    }
}

pub(super) fn identity_groups_in(
    journal_root: &Path,
    diagnostic_locale: &str,
) -> Result<(IdentityGroups, Vec<IdentityMapLoser>), EntityStoreError> {
    let entities_dir = contained_path(journal_root, "entities")?;
    #[cfg(any(test, feature = "test-hooks"))]
    super::test_counters::test_instrumentation::increment_entities_dir_listing();
    let mut groups = IdentityGroups::new();
    let mut losers = Vec::new();
    for entry in list_dir_entries(&entities_dir)? {
        if entry.kind != DirEntryKind::Directory {
            continue;
        }
        let entity_dir = entry.name.to_string_lossy().into_owned();
        match read_contained_entity_identity(journal_root, &entities_dir, &entity_dir) {
            Ok(Some(identity)) => groups
                .entry(identity.entity_id().to_owned())
                .or_default()
                .push((entity_dir, identity)),
            Ok(None) => {}
            Err(error) => losers.push(IdentityMapLoser {
                entity_dir,
                reason: IdentityMapLoserReason::Malformed {
                    message: error.identity_read_detail().render(diagnostic_locale),
                },
            }),
        }
    }
    for members in groups.values_mut() {
        members.sort_by(|(left_dir, left), (right_dir, right)| {
            id_claim(left.was_written(), left_dir).cmp(&id_claim(right.was_written(), right_dir))
        });
    }
    losers.sort_by(|left, right| left.entity_dir.cmp(&right.entity_dir));
    Ok((groups, losers))
}

/// How strong a folder's claim to its effective id is. When several folders
/// hold one id, it resolves to the lowest: a written id before a folder
/// fallback, then folders by name.
pub(super) fn id_claim(was_written: bool, entity_dir: &str) -> (IdentitySource, &str) {
    let source = if was_written {
        IdentitySource::Written
    } else {
        IdentitySource::DirectoryFallback
    };
    (source, entity_dir)
}

/// The entity each id resolves to. A folder that can't be read holds none.
pub(super) fn resolved_identities(
    journal_root: &Path,
) -> Result<HashMap<String, IdentitySnapshot>, EntityStoreError> {
    let (groups, _) = observe_identity_groups(journal_root)?;
    Ok(groups
        .into_iter()
        .filter_map(|(id, members)| Some((id, members.into_iter().next()?.1)))
        .collect())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::disallowed_methods)]

    use std::fs;

    use super::*;

    #[test]
    fn identity_groups_fast_path_counts_reads_and_rejects_symlink_escape() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("journal");
        fs::create_dir_all(root.join("entities/alice")).unwrap();
        fs::write(
            root.join("entities/alice/entity.json"),
            r#"{"id":"alice","name":"Alice","type":"Person"}"#,
        )
        .unwrap();
        // Folder without entity.json must still count as an identity read.
        fs::create_dir_all(root.join("entities/empty")).unwrap();

        #[cfg(unix)]
        {
            let outside = tmp.path().join("outside.json");
            fs::write(&outside, r#"{"id":"escaped","name":"Escaped"}"#).unwrap();
            fs::create_dir_all(root.join("entities/escaped")).unwrap();
            std::os::unix::fs::symlink(&outside, root.join("entities/escaped/entity.json"))
                .unwrap();
        }

        let before_reads = crate::store::test_counters::test_instrumentation::identity_read_count();
        let map = read_identity_map(&root).unwrap();
        let after_reads = crate::store::test_counters::test_instrumentation::identity_read_count();
        assert_eq!(map.resolved.get("alice").map(String::as_str), Some("alice"));
        assert!(!map.resolved.contains_key("escaped"));
        assert_eq!(after_reads - before_reads, 2);
        #[cfg(unix)]
        assert!(
            map.losers.iter().any(|loser| loser.entity_dir == "escaped"),
            "symlinked entity.json outside journal must be rejected as malformed loser"
        );
    }
}
