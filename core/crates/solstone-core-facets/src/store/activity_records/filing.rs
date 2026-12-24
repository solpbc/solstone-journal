// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;

use solstone_core_journal_io::{ContainedChildFile, inspect_contained_child_file};

use super::{
    ActivityRecord, ActivityRecordStoreError, BTreeMap, LockOptions, Path, Value, hold_lock,
    locked_modify_day_records, read_day_lines, write_rows,
};

#[derive(Debug)]
pub enum FilingError {
    InvalidSource,
    InvalidDestination,
    Unavailable,
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum FilingDay {
    Filed {
        moved: usize,
        conflicts: usize,
    },
    /// These rows are already subject to the chosen facet's sharing.
    CleanupPending {
        filed: usize,
        conflicts: usize,
    },
    /// Neither a count nor a claim that the destination is unchanged.
    Failed,
}

/// File only the activity rows in a placeholder folder. The caller has
/// confirmed the destination's ordinary sharing rules with the owner.
/// No facet retirement or segment reclassification takes place.
pub fn move_unfiled_activities(
    root: &Path,
    source: &str,
    destination: &str,
    destination_id: &str,
) -> Result<BTreeMap<String, FilingDay>, FilingError> {
    use crate::{DestinationObservation, facet_trash::facet_name};
    use FilingError::{InvalidDestination, InvalidSource, Unavailable};
    let placeholder = |s: &str| matches!(s, "__" | "__RUNTIME_FACETS__");
    if !placeholder(source) {
        return Err(InvalidSource);
    }
    if !facet_name(destination) || placeholder(destination) {
        return Err(InvalidDestination);
    }
    let _trust = crate::hold_facet_trust_lock(root).map_err(|_| Unavailable)?;
    let facets = root.join("facets");
    if !fs::symlink_metadata(&facets).is_ok_and(|m| m.is_dir()) {
        return Err(Unavailable);
    }
    let names = crate::list_facet_directories(root).map_err(|_| Unavailable)?;
    let retired = crate::read_retired_facets(root)
        .entries_for_write()
        .map_err(|_| Unavailable)?;
    if !names.iter().any(|n| n == source)
        || !matches!(
            inspect_contained_child_file(&facets, source, "facet.json"),
            ContainedChildFile::Absent
        )
        || retired.contains_key(source)
    {
        return Err(InvalidSource);
    }
    if !names.iter().any(|n| n == destination)
        || !matches!(
            inspect_contained_child_file(&facets, destination, "facet.json"),
            ContainedChildFile::Present(_)
        )
        || !matches!(crate::observe_facet_destination(root, destination), Ok(DestinationObservation::Ready { id, muted: false }) if id == destination_id)
        || retired.get(destination).is_some_and(|e| e.redirects())
    {
        return Err(InvalidDestination);
    }

    let dir = facets.join(source).join("activities");
    match fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Ok(meta) if meta.is_dir() => {}
        _ => return Err(InvalidSource),
    }
    let mut days = BTreeMap::new();
    for entry in fs::read_dir(dir).map_err(|_| Unavailable)? {
        let entry = entry.map_err(|_| Unavailable)?;
        let name = entry.file_name();
        let Some(day) = name.to_str().and_then(|n| n.strip_suffix(".jsonl")) else {
            continue;
        };
        if solstone_core_time::parse_day(day).is_none()
            || !entry.file_type().is_ok_and(|t| t.is_file())
        {
            return Err(InvalidSource);
        }
        days.insert(day.to_owned(), FilingDay::Failed);
    }
    for (day, status) in &mut days {
        match file_day(root, source, destination, destination_id, day, write_rows) {
            Ok(result) => *status = result,
            Err(error) => log::warn!("could not file activities for {day}: {error}"),
        }
    }
    Ok(days)
}

fn file_day(
    root: &Path,
    source: &str,
    destination: &str,
    destination_id: &str,
    day: &str,
    save_source: impl FnOnce(
        &Path,
        &[ActivityRecord],
        &[(usize, Vec<u8>)],
    ) -> Result<(), ActivityRecordStoreError>,
) -> Result<FilingDay, ActivityRecordStoreError> {
    let _entity = solstone_core_entity::hold_entity_trust_lock(root).map_err(|e| {
        ActivityRecordStoreError::PublicationRefused {
            detail: e.to_string(),
        }
    })?;
    let name = format!("{day}.jsonl");
    let facets = root.join("facets");
    let ContainedChildFile::Present(path) =
        inspect_contained_child_file(&facets.join(source), "activities", &name)
    else {
        return Ok(FilingDay::Failed);
    };
    let _source = hold_lock(&path, LockOptions::default())?;
    let super::DayLines { rows, kept } = read_day_lines(&path)?;
    if !kept.is_empty() {
        return Ok(FilingDay::Failed);
    }
    if rows.is_empty() {
        return Ok(FilingDay::Filed {
            moved: 0,
            conflicts: 0,
        });
    }
    let target = facets.join(destination);
    let target_dir = target.join("activities");
    if !matches!(fs::symlink_metadata(&target_dir), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        && matches!(
            inspect_contained_child_file(&target, "activities", &name),
            ContainedChildFile::Fallback
        )
    {
        return Ok(FilingDay::Failed);
    }

    // An undeclared source has no ordinary writers. Hold its lock until
    // the declared destination store has finished saving the complete day.
    let total = rows.len();
    let left = locked_modify_day_records(
        root,
        destination,
        day,
        true,
        destination_id,
        |mut current| {
            if !read_day_lines(&target_dir.join(&name))?.kept.is_empty() {
                return Err(ActivityRecordStoreError::PublicationRefused {
                    detail: name.clone(),
                });
            }
            let mut counts = BTreeMap::new();
            for row in &rows {
                *counts
                    .entry(super::id(row).trim().to_owned())
                    .or_insert(0usize) += 1;
            }
            let mut left = Vec::new();
            for row in rows {
                let id = super::id(&row).trim();
                if id.is_empty() || counts[id] != 1 || row.contains_key("filed_from") {
                    left.push(row);
                    continue;
                }
                let mut filed = row.clone();
                let mut origin = ActivityRecord::new();
                origin.insert("folder".into(), Value::from(source));
                for (key, value) in [("destination_id", destination_id), ("facet", destination)] {
                    if let Some(old) = filed.insert(key.into(), Value::from(value)) {
                        origin.insert(key.into(), old);
                    }
                }
                filed.insert("filed_from".into(), Value::Object(origin));
                let mut matches = current.iter().filter(|r| super::id(r).trim() == id);
                match matches.next() {
                    None => current.push(filed),
                    // Only finish an interrupted move with the exact same origin
                    // and contents. A changed or ambiguous match stays for review.
                    Some(saved) if saved == &filed && matches.next().is_none() => {}
                    Some(_) => left.push(row),
                }
            }
            Ok((current, left))
        },
    )?;
    let conflicts = left.len();
    let moved = total - conflicts;
    if moved > 0 {
        if let Err(error) = save_source(&path, &left, &[]) {
            log::warn!("activities filed but source cleanup failed for {day}: {error}");
            return Ok(FilingDay::CleanupPending {
                filed: moved,
                conflicts,
            });
        }
        super::super::publication::publish_saved(root, &path);
    }
    Ok(FilingDay::Filed { moved, conflicts })
}

#[cfg(test)]
mod unfiled_tests {
    use super::*;
    use serde_json::json;
    const DAY: &str = "20260308";
    const ID: &str = "123e4567-e89b-42d3-a456-426614174000";
    const SOURCE: &str = "facets/__/activities/20260308.jsonl";
    const DEST: &str = "facets/work/activities/20260308.jsonl";

    fn journal() -> tempfile::TempDir {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        for file in [SOURCE, DEST] {
            fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        }
        fs::write(
            root.join("facets/work/facet.json"),
            json!({"id":ID,"title":"Work"}).to_string(),
        )
        .unwrap();
        fs::write(root.join(SOURCE), "{\"id\":\"new\"}\n").unwrap();
        temp
    }

    #[test]
    fn preserves_conflicts_edits_hidden_rows_and_other_files() {
        let temp = journal();
        let root = temp.path();
        fs::write(root.join("facets/__/todos.jsonl"), b"untouched").unwrap();
        let row = json!({"id":"new","facet":"__","destination_id":"old","hidden":true,
            "edits":[{"title":"earlier"}],"extra":[1,2]});
        fs::write(
            root.join(SOURCE),
            format!("{row}\n{{\"id\":\" clash \",\"title\":\"source\"}}\n"),
        )
        .unwrap();
        fs::write(root.join(DEST), "{\"id\":\"clash\",\"title\":\"target\"}\n").unwrap();
        let other = root.join(SOURCE).with_file_name("20260309.jsonl");
        fs::write(&other, "{\"id\":\"other\"}\n").unwrap();
        let days = move_unfiled_activities(root, "__", "work", ID).unwrap();
        assert_eq!(
            days[DAY],
            FilingDay::Filed {
                moved: 1,
                conflicts: 1
            }
        );
        assert_eq!(
            days["20260309"],
            FilingDay::Filed {
                moved: 1,
                conflicts: 0
            }
        );
        assert!(fs::read(other).unwrap().is_empty());
        assert_eq!(
            fs::read(root.join("facets/__/todos.jsonl")).unwrap(),
            b"untouched"
        );
        let left = read_day_lines(&root.join(SOURCE)).unwrap().rows;
        assert_eq!(left.len(), 1);
        assert_eq!(left[0]["title"], "source");
        let saved = read_day_lines(&root.join(DEST)).unwrap().rows;
        assert_eq!(saved[0]["title"], "target");
        for key in ["id", "hidden", "extra", "edits"] {
            assert_eq!(saved[1][key], row[key]);
        }
        assert_eq!(saved[1]["destination_id"], ID);
        assert_eq!(
            saved[1]["filed_from"],
            json!({"folder":"__","facet":"__","destination_id":"old"})
        );
        assert!(
            super::super::set_activity_hidden(
                root,
                "work",
                DAY,
                "new",
                false,
                "owner",
                None,
                "2026-03-08T10:00:00Z"
            )
            .unwrap()
            .is_some()
        );
        assert!(
            crate::read_retired_facets(root)
                .entries_for_write()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn interrupted_cleanup_retries_only_exact_matches() {
        for edit in [false, true] {
            let temp = journal();
            let root = temp.path();
            let pending = file_day(root, "__", "work", ID, DAY, |_, _, _| {
                Err(ActivityRecordStoreError::PublicationRefused {
                    detail: "stop".into(),
                })
            })
            .unwrap();
            assert_eq!(
                pending,
                FilingDay::CleanupPending {
                    filed: 1,
                    conflicts: 0
                }
            );
            assert_eq!(read_day_lines(&root.join(SOURCE)).unwrap().rows.len(), 1);
            let path = root.join(DEST);
            if edit {
                let mut saved = read_day_lines(&path).unwrap().rows;
                saved[0].insert("title".into(), json!("edited"));
                write_rows(&path, &saved, &[]).unwrap();
            }
            let before = fs::read(&path).unwrap();
            let result = move_unfiled_activities(root, "__", "work", ID).unwrap();
            assert_eq!(
                result[DAY],
                FilingDay::Filed {
                    moved: usize::from(!edit),
                    conflicts: usize::from(edit)
                }
            );
            assert_eq!(
                read_day_lines(&root.join(SOURCE)).unwrap().rows.len(),
                usize::from(edit)
            );
            let repeat = move_unfiled_activities(root, "__", "work", ID).unwrap();
            assert_eq!(
                repeat[DAY],
                FilingDay::Filed {
                    moved: 0,
                    conflicts: usize::from(edit)
                }
            );
            assert_eq!(fs::read(path).unwrap(), before);
        }
    }

    #[test]
    fn damaged_day_on_either_side_stays_intact() {
        for file in [SOURCE, DEST] {
            let temp = journal();
            let root = temp.path();
            fs::write(root.join(file), b"{\"id\":\"other\"}\n{").unwrap();
            let bytes = || [SOURCE, DEST].map(|path| fs::read(root.join(path)).ok());
            let before = bytes();
            assert_eq!(
                move_unfiled_activities(root, "__", "work", ID).unwrap()[DAY],
                FilingDay::Failed
            );
            assert_eq!(bytes(), before);
        }
    }

    #[test]
    fn refuses_other_folders_and_changed_declarations() {
        let temp = journal();
        let root = temp.path();
        for (src, dest) in [
            ("__x", "work"),
            ("../__", "work"),
            ("__", "../work"),
            ("__", "__"),
        ] {
            assert!(move_unfiled_activities(root, src, dest, ID).is_err());
        }
        for data in [json!({"id":ID,"muted":true}).to_string(), "{".into()] {
            fs::write(root.join("facets/work/facet.json"), data).unwrap();
            assert!(matches!(
                move_unfiled_activities(root, "__", "work", ID),
                Err(FilingError::InvalidDestination)
            ));
        }
        fs::write(root.join("facets/__/facet.json"), "{}").unwrap();
        assert!(matches!(
            move_unfiled_activities(root, "__", "work", ID),
            Err(FilingError::InvalidSource)
        ));
        assert!(!root.join(DEST).exists());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_linked_day_files() {
        let temp = journal();
        let root = temp.path();
        std::os::unix::fs::symlink(root.join(SOURCE), root.join(DEST)).unwrap();
        assert_eq!(
            move_unfiled_activities(root, "__", "work", ID).unwrap()[DAY],
            FilingDay::Failed
        );
        assert_eq!(
            fs::read_to_string(root.join(SOURCE)).unwrap(),
            "{\"id\":\"new\"}\n"
        );
    }
}
