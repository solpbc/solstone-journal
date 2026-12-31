// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_indexer_store::todo::{Token, enqueue_token};
use solstone_core_journal_io::{JsonWriteOptions, write_json};
use solstone_core_removals::Removal;

use crate::hold_facet_trust_lock;

use super::declaration::{
    DestinationObservation, observe_declared_facet_inventory, observe_facet_destination,
    read_facet_declaration,
};
use super::error::FacetWriteError;
use super::facet_id::allocate_facet_id_locked;
use super::identity::read_facet_entity_link;
use super::paths::{declaration_path, facet_entity_link_path};
use super::retired::{first_free_facet_name, retired_facet_entry};

/// Create a facet declaration in its requested directory.
pub fn create_facet(
    journal_root: &Path,
    facet_dir: &str,
    title: &str,
    description: &str,
    color: &str,
    emoji: &str,
    icon: Option<&str>,
) -> Result<(), FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    // Observed, never read with repair: a damaged declaration is the owner's
    // to fix, and a create that can't go ahead leaves the folder as it was.
    match observe_facet_destination(journal_root, facet_dir)? {
        DestinationObservation::Absent => {}
        DestinationObservation::Ready { .. }
        | DestinationObservation::LegacyWithoutId { .. }
        | DestinationObservation::InvalidId { .. } => {
            return Err(FacetWriteError::AlreadyExists {
                path: declaration_path(journal_root, facet_dir)?,
            });
        }
        DestinationObservation::Malformed(detail) => {
            return Err(FacetWriteError::DeclarationDamaged { detail });
        }
        DestinationObservation::Unreadable(detail) => {
            return Err(FacetWriteError::DeclarationUnreadable { detail });
        }
    }
    if retired_facet_entry(journal_root, facet_dir)?.is_some_and(|entry| entry.redirects()) {
        return Err(FacetWriteError::NameRetired {
            name: facet_dir.to_owned(),
        });
    }
    let id = allocate_facet_id_locked(journal_root)?;
    let mut declaration = Map::new();
    declaration.insert("id".to_owned(), Value::String(id));
    declaration.insert("title".to_owned(), Value::String(title.to_owned()));
    declaration.insert(
        "description".to_owned(),
        Value::String(description.to_owned()),
    );
    declaration.insert("color".to_owned(), Value::String(color.to_owned()));
    declaration.insert("emoji".to_owned(), Value::String(emoji.to_owned()));
    if let Some(icon) = icon.filter(|icon| !icon.is_empty()) {
        declaration.insert("icon".to_owned(), Value::String(icon.to_owned()));
    }
    save_facet_declaration(journal_root, facet_dir, &Value::Object(declaration))?;
    // Segments name facets by name, so a new facet given an earlier facet's
    // name holds that name's segments once their stored classifications are
    // put right.
    queue_for_search(journal_root, Token::Reclassify);
    Ok(())
}

/// Declare an existing undeclared facet folder (`facets/<slug>/` without `facet.json`).
///
/// Refuses missing folders, symlinks, non-directories, already-declared facets,
/// malformed declarations, and retired-redirected names. Queues a search rescan so
/// existing files in the folder become searchable.
pub fn declare_undeclared_facet(
    journal_root: &Path,
    facet_dir: &str,
    title: Option<&str>,
) -> Result<(), FacetWriteError> {
    if facet_dir.is_empty()
        || facet_dir.starts_with('.')
        || facet_dir.contains(['/', '\\'])
        || !facet_dir.chars().all(|c| !c.is_control())
    {
        return Err(FacetWriteError::DeclarationMissing {
            path: declaration_path(journal_root, facet_dir)?,
        });
    }
    let folder = super::paths::facets_dir(journal_root)
        .map_err(FacetWriteError::Read)?
        .join(facet_dir);
    if !std::fs::symlink_metadata(&folder).is_ok_and(|meta| meta.file_type().is_dir()) {
        return Err(FacetWriteError::DeclarationMissing {
            path: declaration_path(journal_root, facet_dir)?,
        });
    }
    let resolved_title = title
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| crate::humanize_facet_title(facet_dir));
    create_facet(journal_root, facet_dir, &resolved_title, "", "", "", None)?;
    queue_for_search(journal_root, Token::ScanFull);
    Ok(())
}

/// The facet a journal with nothing to route to is given.
pub const DEFAULT_FACET: &str = "personal";
const DEFAULT_FACET_TITLE: &str = "Personal";

/// Give a journal with no enabled facet its default one; a no-op otherwise.
///
/// Every segment is routed to at least one enabled facet, and the owner's activity
/// lists are built from those routes, so a journal with none shows nothing. A
/// declared-but-muted `personal` is unmuted rather than duplicated. Returns whether
/// anything was written.
pub fn ensure_default_facet(journal_root: &Path) -> Result<bool, FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let inventory = observe_declared_facet_inventory(journal_root)?;
    if !inventory.needs_default_facet() {
        return Ok(false);
    }
    if inventory.muted.iter().any(|facet| facet == DEFAULT_FACET) {
        set_facet_muted(journal_root, DEFAULT_FACET, false)?;
    } else {
        // A `personal` merged or renamed away is never recreated; the default
        // takes the next free name and keeps the same title.
        let name = if !retired_facet_entry(journal_root, DEFAULT_FACET)?
            .is_some_and(|entry| entry.redirects())
        {
            DEFAULT_FACET.to_owned()
        } else {
            first_free_facet_name(journal_root, DEFAULT_FACET)?
        };
        create_facet(journal_root, &name, DEFAULT_FACET_TITLE, "", "", "", None)?;
    }
    Ok(true)
}

/// Refuse muting or deleting the journal's last enabled facet.
fn refuse_last_enabled(journal_root: &Path, facet_dir: &str) -> Result<(), FacetWriteError> {
    let inventory = observe_declared_facet_inventory(journal_root)?;
    if inventory.enabled.len() == 1 && inventory.enabled[0] == facet_dir {
        return Err(FacetWriteError::LastEnabledFacet {
            facet: facet_dir.to_owned(),
        });
    }
    Ok(())
}

/// Move a facet to the trash when its declaration exists, as the owner's
/// removal operation's act; the trash records it. Returns whether it moved.
/// Nothing is written to `facets/retired.json`: a name with no folder
/// resolves to no facet, and a new facet may take it.
pub fn delete_facet(removal: &Removal, facet_dir: &str) -> Result<bool, FacetWriteError> {
    let journal_root = removal.journal_root();
    let _trust = hold_facet_trust_lock(journal_root)?;
    if read_facet_declaration(journal_root, facet_dir)?.is_none() {
        return Ok(false);
    }
    refuse_last_enabled(journal_root, facet_dir)?;
    let index = solstone_core_indexer_store::RetentionIndex::new(journal_root);
    match crate::facet_trash::Facets::new(&index).trash(
        journal_root,
        facet_dir,
        removal.action(),
        removal.surface(),
    ) {
        // In the trash, finishing on the next sweep.
        Ok(_) | Err(solstone_core_trash::TrashError::Unfinished(_)) => Ok(true),
        Err(solstone_core_trash::TrashError::Held(reason))
            if reason == crate::facet_trash::LAST_FACET =>
        {
            Err(FacetWriteError::LastEnabledFacet {
                facet: facet_dir.to_owned(),
            })
        }
        Err(error) => Err(FacetWriteError::Trash(error)),
    }
}

/// Update facet metadata while preserving identity and unknown declaration fields.
pub fn update_facet(
    journal_root: &Path,
    facet_dir: &str,
    title: &str,
    description: Option<&str>,
    color: &str,
    emoji: &str,
    icon: Option<&str>,
) -> Result<(), FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let path = declaration_path(journal_root, facet_dir)?;
    let snapshot = read_facet_declaration(journal_root, facet_dir)?
        .ok_or(FacetWriteError::DeclarationMissing { path })?;
    let mut declaration = snapshot.into_value();
    let object = declaration
        .as_object_mut()
        .expect("facet declaration reader returns an object");
    object.insert("title".to_owned(), Value::String(title.to_owned()));
    if let Some(description) = description {
        object.insert(
            "description".to_owned(),
            Value::String(description.to_owned()),
        );
    }
    object.insert("color".to_owned(), Value::String(color.to_owned()));
    object.insert("emoji".to_owned(), Value::String(emoji.to_owned()));
    match icon.filter(|icon| !icon.is_empty()) {
        Some(icon) => {
            object.insert("icon".to_owned(), Value::String(icon.to_owned()));
        }
        None => {
            object.remove("icon");
        }
    }
    save_facet_declaration(journal_root, facet_dir, &declaration)
}

/// Persist muted state using the compact true-or-absent representation.
pub fn set_facet_muted(
    journal_root: &Path,
    facet_dir: &str,
    muted: bool,
) -> Result<(), FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let path = declaration_path(journal_root, facet_dir)?;
    let snapshot = read_facet_declaration(journal_root, facet_dir)?
        .ok_or(FacetWriteError::DeclarationMissing { path })?;
    if muted {
        refuse_last_enabled(journal_root, facet_dir)?;
    }
    let mut declaration = snapshot.into_value();
    let object = declaration
        .as_object_mut()
        .expect("facet declaration reader returns an object");
    if muted {
        object.insert("muted".to_owned(), Value::Bool(true));
    } else {
        object.remove("muted");
    }
    save_facet_declaration(journal_root, facet_dir, &declaration)
}

/// Persist a facet relationship's resolved journal entity link.
pub fn save_facet_entity_link(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    journal_entity_id: &str,
    other_relationship_fields: &Map<String, Value>,
) -> Result<(), FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let mut relationship = other_relationship_fields.clone();
    relationship.insert(
        "entity_id".to_owned(),
        Value::String(journal_entity_id.to_owned()),
    );
    let path = facet_entity_link_path(journal_root, facet_dir, entity_dir)?;
    write_json(&path, &Value::Object(relationship), json_options())
        .map_err(FacetWriteError::EntityLinkWrite)?;
    queue_for_search(journal_root, Token::EntitySearch);
    Ok(())
}

/// Tell search about a change that is already saved. The change stands without
/// it, and making it again would find nothing to do, so a failure is logged.
pub(super) fn queue_for_search(journal_root: &Path, token: Token) {
    if let Err(error) = enqueue_token(journal_root, token) {
        log::warn!(
            "a facet change was saved but {} was not queued: {error}",
            token.key()
        );
    }
}

/// Remove only `detached_by` without altering any other field.
pub(crate) fn mutate_strip_detached_by(object: &mut serde_json::Map<String, Value>) -> bool {
    object.remove("detached_by").is_some()
}

/// Set detached: true and optional marker, or no-op if already detached.
pub(crate) fn mutate_detach_link(
    object: &mut serde_json::Map<String, Value>,
    detached_by: Option<&str>,
) -> bool {
    if object.get("detached") == Some(&Value::Bool(true)) {
        false
    } else {
        object.insert("detached".to_owned(), Value::Bool(true));
        if let Some(marker) = detached_by {
            object.insert("detached_by".to_owned(), Value::String(marker.to_owned()));
        } else {
            object.remove("detached_by");
        }
        true
    }
}

/// Reattach relationship by removing detached and detached_by markers.
pub(crate) fn mutate_reattach_link(object: &mut serde_json::Map<String, Value>) -> bool {
    let detached_removed = object.remove("detached").is_some();
    let marker_removed = object.remove("detached_by").is_some();
    detached_removed || marker_removed
}

/// Write a facet relationship JSON value directly without re-reading.
pub(crate) fn write_facet_entity_link_raw(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    relationship: &Value,
) -> Result<(), FacetWriteError> {
    let path = facet_entity_link_path(journal_root, facet_dir, entity_dir)?;
    write_json(&path, relationship, json_options()).map_err(FacetWriteError::EntityLinkWrite)
}

/// Set or clear a relationship's detached marker while retaining every other field.
pub fn set_facet_entity_link_detached(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    detached: bool,
    detached_by: Option<&str>,
) -> Result<bool, FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let Some(snapshot) = read_facet_entity_link(journal_root, facet_dir, entity_dir)? else {
        return Ok(false);
    };
    let mut relationship = snapshot.value().clone();
    let object = relationship
        .as_object_mut()
        .expect("facet entity link reader returns an object");
    let changed = if detached {
        mutate_detach_link(object, detached_by)
    } else {
        mutate_reattach_link(object)
    };
    if !changed {
        return Ok(false);
    }
    let path = facet_entity_link_path(journal_root, facet_dir, entity_dir)?;
    write_json(&path, &relationship, json_options()).map_err(FacetWriteError::EntityLinkWrite)?;
    queue_for_search(journal_root, Token::EntitySearch);
    Ok(true)
}

/// Strip only `detached_by` without touching `detached`, writing only when changed.
pub(crate) fn strip_facet_entity_link_detached_by(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
) -> Result<bool, FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let Some(snapshot) = read_facet_entity_link(journal_root, facet_dir, entity_dir)? else {
        return Ok(false);
    };
    let mut relationship = snapshot.value().clone();
    let object = relationship
        .as_object_mut()
        .expect("facet entity link reader returns an object");
    if !mutate_strip_detached_by(object) {
        return Ok(false);
    }
    let path = facet_entity_link_path(journal_root, facet_dir, entity_dir)?;
    write_json(&path, &relationship, json_options()).map_err(FacetWriteError::EntityLinkWrite)?;
    Ok(true)
}

/// Remove one complete facet relationship directory when its link exists.
pub fn delete_facet_entity_link(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
) -> Result<bool, FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    if read_facet_entity_link(journal_root, facet_dir, entity_dir)?.is_none() {
        return Ok(false);
    }
    solstone_core_entity::facet_links::LinkDirs::for_facet(journal_root, facet_dir)
        .remove_folder(entity_dir)
        .map_err(FacetWriteError::EntityLinkRemoval)?;
    Ok(true)
}

/// Change a facet's title. Its name, directory and id never change, so every
/// reference, grant and index row stays as it is.
pub fn retitle_facet(
    journal_root: &Path,
    facet_dir: &str,
    title: &str,
) -> Result<(), FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let path = declaration_path(journal_root, facet_dir)?;
    let snapshot = read_facet_declaration(journal_root, facet_dir)?
        .ok_or(FacetWriteError::DeclarationMissing { path })?;
    let mut declaration = snapshot.into_value();
    declaration
        .as_object_mut()
        .expect("facet declaration reader returns an object")
        .insert("title".to_owned(), Value::String(title.to_owned()));
    save_facet_declaration(journal_root, facet_dir, &declaration)
}

pub(super) fn save_facet_declaration(
    journal_root: &Path,
    facet_dir: &str,
    declaration: &Value,
) -> Result<(), FacetWriteError> {
    let path = declaration_path(journal_root, facet_dir)?;
    write_json(&path, declaration, json_options()).map_err(FacetWriteError::DeclarationWrite)
}

fn json_options() -> JsonWriteOptions {
    JsonWriteOptions {
        mode: Some(0o600),
        indent: Some(2),
        sort_keys: false,
    }
}

#[cfg(test)]
mod default_facet_tests {
    use super::{DEFAULT_FACET, create_facet, delete_facet, ensure_default_facet, set_facet_muted};
    use crate::store::declaration::{observe_declared_facet_inventory, read_facet_declaration};
    use crate::store::error::FacetWriteError;

    fn enabled(root: &std::path::Path) -> Vec<String> {
        observe_declared_facet_inventory(root).unwrap().enabled
    }

    #[test]
    fn a_create_over_a_damaged_declaration_is_refused_and_changes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("facets/work");
        std::fs::create_dir_all(&folder).unwrap();
        // `null` too: the store's non-mutating view reads it as damaged.
        for damaged in ["{", "[]", "null"] {
            std::fs::write(folder.join("facet.json"), damaged).unwrap();
            let error = create_facet(root.path(), "work", "Work", "", "", "", None).unwrap_err();
            assert!(
                matches!(error, FacetWriteError::DeclarationDamaged { .. }),
                "{damaged}: {error}"
            );
            let mut names = std::fs::read_dir(&folder)
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect::<Vec<_>>();
            names.sort();
            assert_eq!(names, ["facet.json"]);
            assert_eq!(
                std::fs::read_to_string(folder.join("facet.json")).unwrap(),
                damaged
            );
        }
    }

    #[test]
    fn a_create_over_an_unreadable_declaration_is_refused_and_changes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let declaration = root.path().join("facets/work/facet.json");
        std::fs::create_dir_all(&declaration).unwrap();
        let error = create_facet(root.path(), "work", "Work", "", "", "", None).unwrap_err();
        assert!(
            matches!(error, FacetWriteError::DeclarationUnreadable { .. }),
            "{error}"
        );
        assert!(declaration.is_dir());
        assert_eq!(
            std::fs::read_dir(root.path().join("facets/work"))
                .unwrap()
                .count(),
            1
        );
    }

    #[test]
    fn a_journal_with_no_facets_gets_personal_and_a_second_boot_is_a_no_op() {
        let root = tempfile::tempdir().unwrap();
        assert!(ensure_default_facet(root.path()).unwrap());
        assert_eq!(enabled(root.path()), vec![DEFAULT_FACET]);
        let declaration = read_facet_declaration(root.path(), DEFAULT_FACET)
            .unwrap()
            .unwrap();
        assert_eq!(declaration.title, "Personal");
        assert!(!ensure_default_facet(root.path()).unwrap());
        assert_eq!(enabled(root.path()), vec![DEFAULT_FACET]);
    }

    #[test]
    fn any_enabled_facet_makes_it_a_no_op() {
        let root = tempfile::tempdir().unwrap();
        create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        assert!(!ensure_default_facet(root.path()).unwrap());
        assert_eq!(enabled(root.path()), vec!["work"]);
    }

    #[test]
    fn an_all_muted_journal_gets_personal_and_a_muted_personal_is_unmuted_not_duplicated() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("facets/work")).unwrap();
        std::fs::write(
            root.path().join("facets/work/facet.json"),
            br#"{"title":"Work","muted":true}"#,
        )
        .unwrap();
        assert!(ensure_default_facet(root.path()).unwrap());
        assert_eq!(enabled(root.path()), vec![DEFAULT_FACET]);

        let muted = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(muted.path().join("facets/personal")).unwrap();
        std::fs::write(
            muted.path().join("facets/personal/facet.json"),
            br#"{"title":"Home","muted":true}"#,
        )
        .unwrap();
        assert!(ensure_default_facet(muted.path()).unwrap());
        let declaration = read_facet_declaration(muted.path(), DEFAULT_FACET)
            .unwrap()
            .unwrap();
        assert_eq!(declaration.title, "Home");
        assert_eq!(enabled(muted.path()), vec![DEFAULT_FACET]);
    }

    /// A damaged declaration is the owner's to repair; adding a facet beside it would
    /// hide the damage behind a working-looking journal.
    #[test]
    fn a_malformed_declaration_is_left_alone() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("facets/work")).unwrap();
        std::fs::write(root.path().join("facets/work/facet.json"), b"{broken").unwrap();
        assert!(!ensure_default_facet(root.path()).unwrap());
        assert!(!root.path().join("facets/personal").exists());
        assert_eq!(
            std::fs::read(root.path().join("facets/work/facet.json")).unwrap(),
            b"{broken"
        );
    }

    #[test]
    fn the_last_enabled_facet_cannot_be_muted_or_deleted() {
        let root = tempfile::tempdir().unwrap();
        create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        assert!(matches!(
            set_facet_muted(root.path(), "work", true),
            Err(FacetWriteError::LastEnabledFacet { facet }) if facet == "work"
        ));
        assert!(matches!(
            delete_facet(&solstone_core_removals::Removal::begin(root.path(), solstone_core_removals::Action::FacetDelete, solstone_core_removals::Surface::Cli), "work"),
            Err(FacetWriteError::LastEnabledFacet { facet }) if facet == "work"
        ));
        assert_eq!(enabled(root.path()), vec!["work"]);
        // The refused delete left nothing in the deletion record.
        assert_eq!(
            solstone_core_removals::history(root.path(), 10)
                .unwrap()
                .total,
            0
        );

        // With a sibling enabled, both are ordinary again.
        create_facet(root.path(), "personal", "Personal", "", "", "", None).unwrap();
        set_facet_muted(root.path(), "work", true).unwrap();
        assert_eq!(enabled(root.path()), vec!["personal"]);
        assert!(
            delete_facet(
                &solstone_core_removals::Removal::begin(
                    root.path(),
                    solstone_core_removals::Action::FacetDelete,
                    solstone_core_removals::Surface::Cli
                ),
                "work"
            )
            .unwrap()
        );
        let history = solstone_core_removals::history(root.path(), 10).unwrap();
        assert_eq!(history.total, 1);
        assert_eq!(history.entries[0].unit, solstone_core_removals::Unit::Facet);
        // A muted facet never counts as the last enabled one.
        create_facet(root.path(), "archive", "Archive", "", "", "", None).unwrap();
        set_facet_muted(root.path(), "archive", true).unwrap();
        assert!(
            delete_facet(
                &solstone_core_removals::Removal::begin(
                    root.path(),
                    solstone_core_removals::Action::FacetDelete,
                    solstone_core_removals::Surface::Cli
                ),
                "archive"
            )
            .unwrap()
        );
    }
}

#[cfg(test)]
mod search_queue_tests {
    use std::path::Path;

    use solstone_core_indexer_store::todo::{Token, inspect};

    use super::{create_facet, set_facet_entity_link_detached};
    use crate::{
        TitledFacet, attach_or_reactivate_entity, create_titled_facet,
        update_facet_entity_description,
    };

    /// Whether `change` leaves `token` for search to act on.
    fn queues(root: &Path, token: Token, change: impl FnOnce()) -> bool {
        let queue = root.join("indexer").join("todo");
        if queue.exists() {
            std::fs::remove_dir_all(&queue).unwrap();
        }
        change();
        let queued = inspect(root).unwrap().keys;
        queued.iter().any(|key| key == token.key())
    }

    #[test]
    fn search_is_told_when_someones_place_in_a_facet_changes() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        for facet in ["garden", "kitchen"] {
            create_facet(root, facet, facet, "", "", "", None).unwrap();
        }
        let attach = |facet: &str| {
            attach_or_reactivate_entity(root, facet, "Person", "Ada Wong", "").unwrap();
        };
        let detach = |detached: bool| {
            let link = ("garden", "ada_wong");
            assert!(set_facet_entity_link_detached(root, link.0, link.1, detached, None).unwrap());
        };
        attach("garden");
        let changes: [(&str, &dyn Fn()); 4] = [
            ("attached to another facet", &|| attach("kitchen")),
            ("described", &|| {
                update_facet_entity_description(root, "garden", "ada_wong", "grows tomatoes")
                    .unwrap();
            }),
            ("detached", &|| detach(true)),
            ("put back", &|| detach(false)),
        ];
        let missed: Vec<_> = changes
            .into_iter()
            .filter(|(_, change)| !queues(root, Token::EntitySearch, change))
            .map(|(what, _)| what)
            .collect();
        assert!(missed.is_empty(), "search wasn't told: {missed:?}");
    }

    #[test]
    fn a_new_facet_has_its_segments_classified_again() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        assert!(queues(root, Token::Reclassify, || {
            let made = create_titled_facet(root, "Garden", "", "", "", None).unwrap();
            assert_eq!(made, TitledFacet::Created("garden".to_owned()));
        }));
    }
}
