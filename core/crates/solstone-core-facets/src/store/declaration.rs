// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;

use serde_json::Value;
use solstone_core_journal_io::DirEntryKind;
use solstone_core_journal_io::durability::{
    ArtifactId, DurableObservation, DurableRead, observe_json_durable, read_json_durable,
    set_aside_unless_read_only,
};

use super::error::{FacetStoreError, FacetWriteError};
use super::paths::declaration_path;

/// Complete read-compatible facet declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct FacetDeclarationSnapshot {
    pub title: String,
    pub description: String,
    pub color: String,
    pub emoji: String,
    pub icon: Option<String>,
    pub muted: Option<bool>,
    value: Value,
}

impl FacetDeclarationSnapshot {
    /// The original durable declaration, including unknown fields.
    pub fn value(&self) -> &Value {
        &self.value
    }

    pub(super) fn into_value(self) -> Value {
        self.value
    }
}

/// Read one facet declaration without persisting a fallback identity.
pub fn read_facet_declaration(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Option<FacetDeclarationSnapshot>, FacetStoreError> {
    let path = declaration_path(journal_root, facet_dir)?;
    let value: Value =
        match read_json_durable(ArtifactId::FacetDeclaration, &path).map_err(|e| {
            FacetStoreError::from(solstone_core_journal_io::ReadError::Io {
                path: path.clone(),
                source: e,
            })
        })? {
            DurableRead::Present(val) => val,
            DurableRead::Absent | DurableRead::SetAside(_) | DurableRead::Unreadable { .. } => {
                return Ok(None);
            }
        };
    if value.is_null() {
        return Ok(None);
    }
    let Some(object) = value.as_object() else {
        let _ = set_aside_unless_read_only(&path);
        return Ok(None);
    };
    Ok(Some(FacetDeclarationSnapshot {
        title: string_field(object.get("title")),
        description: object
            .get("description")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map_or_else(
                || string_field(object.get("description_suggestion")),
                str::to_owned,
            ),
        color: string_field(object.get("color")),
        emoji: string_field(object.get("emoji")),
        icon: non_empty_string(object.get("icon")).map(str::to_owned),
        muted: object.get("muted").and_then(Value::as_bool),
        value,
    }))
}

/// Inventory of declared facet directories and their non-mutating durable status.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeclaredFacetInventory {
    pub enabled: Vec<String>,
    pub muted: Vec<String>,
    pub malformed: Vec<String>,
    pub unreadable: Vec<String>,
    pub absent: Vec<String>,
}

impl DeclaredFacetInventory {
    /// A journal always keeps at least one enabled facet to route activity to. True when
    /// it has none and nothing damaged that might be one — an unreadable or malformed
    /// declaration is the owner's to repair, never a cue to add a facet beside it.
    pub fn needs_default_facet(&self) -> bool {
        self.enabled.is_empty() && self.malformed.is_empty() && self.unreadable.is_empty()
    }
}

/// Non-mutating observation of all facet declarations under `facets/`.
///
/// Scans directory entries without setting aside malformed files, minting IDs,
/// or taking write locks.
pub fn observe_declared_facet_inventory(
    journal_root: &Path,
) -> Result<DeclaredFacetInventory, FacetStoreError> {
    let mut inventory = DeclaredFacetInventory::default();
    let directories = super::map::list_facet_directories(journal_root)?;
    for dir in directories {
        let path = match declaration_path(journal_root, &dir) {
            Ok(p) => p,
            Err(_) => {
                inventory.malformed.push(dir);
                continue;
            }
        };
        match observe_json_durable::<Value>(ArtifactId::FacetDeclaration, &path) {
            DurableObservation::Absent => {
                inventory.absent.push(dir);
            }
            DurableObservation::Malformed { .. } => {
                inventory.malformed.push(dir);
            }
            DurableObservation::Unreadable { .. } => {
                inventory.unreadable.push(dir);
            }
            DurableObservation::Present(val) => {
                let Some(object) = val.as_object() else {
                    inventory.malformed.push(dir);
                    continue;
                };
                if object.contains_key("id")
                    && !object
                        .get("id")
                        .and_then(Value::as_str)
                        .is_some_and(super::facet_id::is_well_formed_facet_id)
                {
                    inventory.malformed.push(dir);
                    continue;
                }
                let is_muted = object
                    .get("muted")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if is_muted {
                    inventory.muted.push(dir);
                } else {
                    inventory.enabled.push(dir);
                }
            }
        }
    }
    inventory.enabled.sort();
    inventory.muted.sort();
    inventory.malformed.sort();
    inventory.unreadable.sort();
    inventory.absent.sort();
    Ok(inventory)
}

/// Return the sorted union of declared facets (`enabled ∪ muted`) admitted by
/// [`super::activity_records::admit_activity_destination`], excluding undeclared
/// (`absent`), malformed, and unreadable facet directories.
pub fn list_admissible_activity_facets(
    journal_root: &Path,
) -> Result<Vec<String>, FacetStoreError> {
    let inventory = observe_declared_facet_inventory(journal_root)?;
    let mut facets = Vec::with_capacity(inventory.enabled.len() + inventory.muted.len());
    facets.extend(inventory.enabled);
    facets.extend(inventory.muted);
    facets.sort();
    Ok(facets)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestinationObservation {
    Ready { id: String, muted: bool },
    LegacyWithoutId { muted: bool },
    InvalidId { muted: bool },
    Absent,
    Malformed(String),
    Unreadable(String),
}

pub fn observe_facet_destination(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<DestinationObservation, FacetStoreError> {
    let path = declaration_path(journal_root, facet_dir)?;
    match observe_json_durable::<Value>(ArtifactId::FacetDeclaration, &path) {
        DurableObservation::Absent => Ok(DestinationObservation::Absent),
        DurableObservation::Malformed { path, source } => Ok(DestinationObservation::Malformed(
            format!("{}: {source}", path.display()),
        )),
        DurableObservation::Unreadable { path, source } => Ok(DestinationObservation::Unreadable(
            format!("{}: {source}", path.display()),
        )),
        DurableObservation::Present(value) => {
            let Some(object) = value.as_object() else {
                return Ok(DestinationObservation::Malformed(format!(
                    "{}: facet declaration is not an object",
                    path.display()
                )));
            };
            let muted = object
                .get("muted")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if let Some(id) = object
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| super::facet_id::is_well_formed_facet_id(id))
            {
                Ok(DestinationObservation::Ready {
                    id: id.to_owned(),
                    muted,
                })
            } else if !object.contains_key("id") {
                Ok(DestinationObservation::LegacyWithoutId { muted })
            } else {
                Ok(DestinationObservation::InvalidId { muted })
            }
        }
    }
}

/// Where a facet folder at `folder` keeps its declaration: for a reader that
/// holds a facet folder somewhere other than the journal's `facets/` (a copy
/// in the trash, a merge's leftover).
pub fn facet_declaration_file(folder: &Path) -> std::path::PathBuf {
    folder.join("facet.json")
}

/// What occupies a facet's declaration name, without following a link at
/// that name: `None` when nothing does. The facet folder itself is resolved,
/// so a caller that must not follow a linked folder checks the folder first.
pub fn facet_declaration_entry(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Option<DirEntryKind>, FacetStoreError> {
    // The folder is resolved, the name in it never is: a link there is reported
    // as one.
    let path =
        solstone_core_journal_io::contained_path(journal_root, &format!("facets/{facet_dir}"))?
            .join("facet.json");
    match std::fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_file() => Ok(Some(DirEntryKind::File)),
        Ok(metadata) if metadata.is_dir() => Ok(Some(DirEntryKind::Directory)),
        Ok(_) => Ok(Some(DirEntryKind::Other)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(solstone_core_journal_io::ReadError::Io { path, source }.into()),
    }
}

/// Writer admission for facet-owned content: the destination must be a declared
/// facet. Observation only, so a damaged declaration is left exactly as found;
/// an id-less legacy declaration is admitted. Callers writing content hold the
/// facet trust lock; a caller checking early may call it without.
pub fn require_declared_facet(journal_root: &Path, facet_dir: &str) -> Result<(), FacetWriteError> {
    match observe_facet_destination(journal_root, facet_dir)? {
        DestinationObservation::Ready { .. } | DestinationObservation::LegacyWithoutId { .. } => {
            Ok(())
        }
        DestinationObservation::Absent => Err(FacetWriteError::DeclarationMissing {
            path: declaration_path(journal_root, facet_dir)?,
        }),
        DestinationObservation::InvalidId { .. } => Err(FacetWriteError::DeclarationDamaged {
            detail: "the id is not well formed".to_owned(),
        }),
        DestinationObservation::Malformed(detail) => {
            Err(FacetWriteError::DeclarationDamaged { detail })
        }
        DestinationObservation::Unreadable(detail) => {
            Err(FacetWriteError::DeclarationUnreadable { detail })
        }
    }
}

/// Non-mutating single facet declaration observation.
pub fn observe_facet_declaration(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Option<FacetDeclarationSnapshot>, FacetStoreError> {
    let path = declaration_path(journal_root, facet_dir)?;
    let val = match observe_json_durable::<Value>(ArtifactId::FacetDeclaration, &path) {
        DurableObservation::Present(v) => v,
        DurableObservation::Absent => return Ok(None),
        DurableObservation::Malformed { path, source } => {
            return Err(solstone_core_journal_io::ReadError::Malformed(
                solstone_core_journal_io::MalformedDataError {
                    path,
                    line: None,
                    source,
                },
            )
            .into());
        }
        DurableObservation::Unreadable { path, source } => {
            return Err(solstone_core_journal_io::ReadError::Io { path, source }.into());
        }
    };
    let Some(object) = val.as_object() else {
        return Err(FacetStoreError::DeclarationNotObject { path });
    };
    Ok(Some(FacetDeclarationSnapshot {
        title: string_field(object.get("title")),
        description: object
            .get("description")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map_or_else(
                || string_field(object.get("description_suggestion")),
                str::to_owned,
            ),
        color: string_field(object.get("color")),
        emoji: string_field(object.get("emoji")),
        icon: non_empty_string(object.get("icon")).map(str::to_owned),
        muted: object.get("muted").and_then(Value::as_bool),
        value: val,
    }))
}

/// Closed deterministic facet-identity outcomes vs untyped read failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FacetIdentityError {
    Absent,
    Invalid,
    Replaced,
    Failed(String),
}

impl FacetIdentityError {
    pub fn into_review_owner_error(self) -> solstone_core_entity::ReviewOwnerError {
        use solstone_core_entity::{ReviewOwnerConflictKind, ReviewOwnerError};
        match self {
            Self::Absent => ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::OwningFacetChanged,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.owning.facet.changed.absent",
                    [],
                ),
            ),
            Self::Invalid => ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::OwningFacetChanged,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.owning.facet.changed.invalid",
                    [],
                ),
            ),
            Self::Replaced => ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::OwningFacetChanged,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.owning.facet.changed.replaced",
                    [],
                ),
            ),
            Self::Failed(detail) => ReviewOwnerError::failed(detail),
        }
    }
}

impl std::fmt::Display for FacetIdentityError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Absent => formatter.write_str("conflict: owning facet no longer exists"),
            Self::Invalid => {
                formatter.write_str("conflict: owning facet has no valid stable identity")
            }
            Self::Replaced => {
                formatter.write_str("conflict: owning facet was replaced after preparation")
            }
            Self::Failed(detail) => formatter.write_str(detail),
        }
    }
}

impl From<FacetIdentityError> for String {
    fn from(error: FacetIdentityError) -> Self {
        error.to_string()
    }
}

impl From<FacetIdentityError> for solstone_core_entity::ReviewOwnerError {
    fn from(error: FacetIdentityError) -> Self {
        error.into_review_owner_error()
    }
}

/// Stable lifecycle identity for a prepared facet-owned mutation. This read
/// never allocates an identity for a missing or unadopted declaration.
pub fn facet_write_identity(root: &Path, facet: &str) -> Result<String, FacetIdentityError> {
    let declaration = read_facet_declaration(root, facet)
        .map_err(|e| FacetIdentityError::Failed(e.to_string()))?
        .ok_or(FacetIdentityError::Absent)?;
    let id = declaration
        .value()
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| super::facet_id::is_well_formed_facet_id(id))
        .ok_or(FacetIdentityError::Invalid)?;
    Ok(id.to_owned())
}

/// The caller holds facet trust through this check, mutation and receipt.
pub fn require_facet_write_identity(
    root: &Path,
    facet: &str,
    expected: &str,
) -> Result<(), FacetIdentityError> {
    if facet_write_identity(root, facet)? != expected {
        return Err(FacetIdentityError::Replaced);
    }
    Ok(())
}

/// Non-mutating facet identity observation for the review owner lifecycle.
/// Missing is Absent; a present object with a missing/invalid id is Invalid;
/// malformed, non-object, unreadable, or I/O is Failed. Never sets aside.
pub fn observe_facet_write_identity(
    root: &Path,
    facet: &str,
) -> Result<String, FacetIdentityError> {
    let path =
        declaration_path(root, facet).map_err(|e| FacetIdentityError::Failed(e.to_string()))?;
    match observe_json_durable::<Value>(ArtifactId::FacetDeclaration, &path) {
        DurableObservation::Absent => Err(FacetIdentityError::Absent),
        DurableObservation::Malformed { path, source } => Err(FacetIdentityError::Failed(format!(
            "{}: {source}",
            path.display()
        ))),
        DurableObservation::Unreadable { path, source } => Err(FacetIdentityError::Failed(
            format!("{}: {source}", path.display()),
        )),
        DurableObservation::Present(value) => {
            let Some(object) = value.as_object() else {
                return Err(FacetIdentityError::Failed(format!(
                    "{}: facet declaration is not an object",
                    path.display()
                )));
            };
            let id = object
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| super::facet_id::is_well_formed_facet_id(id))
                .ok_or(FacetIdentityError::Invalid)?;
            Ok(id.to_owned())
        }
    }
}

/// Non-mutating expected-id check for the review owner lifecycle.
pub fn require_observed_facet_write_identity(
    root: &Path,
    facet: &str,
    expected: &str,
) -> Result<(), FacetIdentityError> {
    if observe_facet_write_identity(root, facet)? != expected {
        return Err(FacetIdentityError::Replaced);
    }
    Ok(())
}

fn string_field(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn non_empty_string(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::FacetIdentityError;
    use solstone_core_entity::{ReviewOwnerConflictKind, ReviewOwnerError};

    #[test]
    fn absent_replaced_invalid_are_owning_facet_conflicts() {
        for error in [
            FacetIdentityError::Absent,
            FacetIdentityError::Invalid,
            FacetIdentityError::Replaced,
        ] {
            let mapped = error.into_review_owner_error();
            assert_eq!(
                mapped.kind(),
                Some(ReviewOwnerConflictKind::OwningFacetChanged)
            );
        }
    }

    #[test]
    fn read_io_malformed_facet_identity_stays_failed() {
        let mapped = FacetIdentityError::Failed("read failed".into()).into_review_owner_error();
        assert!(matches!(mapped, ReviewOwnerError::Failed { .. }));
        assert_eq!(mapped.kind(), None);
    }

    #[test]
    fn observe_facet_identity_leaves_malformed_and_unreadable_bytes_in_place() {
        use super::observe_facet_write_identity;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("facets/work/facet.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{").unwrap();
        let error = observe_facet_write_identity(root.path(), "work").unwrap_err();
        assert!(matches!(error, FacetIdentityError::Failed(_)), "{error}");
        assert_eq!(std::fs::read(&path).unwrap(), b"{");
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap())
                .unwrap()
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().contains("wedged"))
                .count(),
            0
        );

        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let error = observe_facet_write_identity(root.path(), "work").unwrap_err();
        assert!(matches!(error, FacetIdentityError::Failed(_)), "{error}");
        assert!(path.is_dir());
    }

    #[test]
    fn observe_declared_facet_inventory_classifies_correctly_and_leaves_bytes_in_place() {
        use super::observe_declared_facet_inventory;
        let root = tempfile::tempdir().unwrap();

        // 1. Genuine empty (no facets dir yet)
        let empty_inv = observe_declared_facet_inventory(root.path()).unwrap();
        assert!(empty_inv.needs_default_facet());

        // Create facets/
        let facets_dir = root.path().join("facets");
        std::fs::create_dir_all(&facets_dir).unwrap();

        // Still genuine empty
        let empty_inv = observe_declared_facet_inventory(root.path()).unwrap();
        assert!(empty_inv.needs_default_facet());

        // 2. All muted
        let work_dir = facets_dir.join("work");
        std::fs::create_dir_all(&work_dir).unwrap();
        std::fs::write(
            work_dir.join("facet.json"),
            br#"{"title":"Work","muted":true}"#,
        )
        .unwrap();

        let muted_inv = observe_declared_facet_inventory(root.path()).unwrap();
        assert!(muted_inv.needs_default_facet());
        assert_eq!(muted_inv.muted, vec!["work"]);
        assert!(muted_inv.enabled.is_empty());

        // 3. Enabled facet added
        let personal_dir = facets_dir.join("personal");
        std::fs::create_dir_all(&personal_dir).unwrap();
        std::fs::write(
            personal_dir.join("facet.json"),
            br#"{"title":"Personal","muted":false}"#,
        )
        .unwrap();

        let mixed_inv = observe_declared_facet_inventory(root.path()).unwrap();
        assert!(!mixed_inv.needs_default_facet());
        assert_eq!(mixed_inv.enabled, vec!["personal"]);
        assert_eq!(mixed_inv.muted, vec!["work"]);

        // 4. Malformed declaration added (must NOT set aside or mutate bytes)
        let broken_dir = facets_dir.join("broken");
        std::fs::create_dir_all(&broken_dir).unwrap();
        let broken_path = broken_dir.join("facet.json");
        std::fs::write(&broken_path, b"{broken json").unwrap();

        // 5. Absent declaration directory
        let absent_dir = facets_dir.join("absent_decl");
        std::fs::create_dir_all(&absent_dir).unwrap();

        let full_inv = observe_declared_facet_inventory(root.path()).unwrap();
        assert_eq!(full_inv.enabled, vec!["personal"]);
        assert_eq!(full_inv.muted, vec!["work"]);
        assert_eq!(full_inv.malformed, vec!["broken"]);
        assert_eq!(full_inv.absent, vec!["absent_decl"]);

        // Verify broken bytes were NOT modified or set aside
        assert_eq!(std::fs::read(&broken_path).unwrap(), b"{broken json");
        assert_eq!(
            std::fs::read_dir(&broken_dir)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().contains("wedged"))
                .count(),
            0
        );
    }
}
