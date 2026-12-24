// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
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
        detail: String,
    },
    /// Neither a count nor a claim that the destination is unchanged.
    Failed {
        detail: String,
    },
}

/// What a placeholder folder holds, and the facets a move from it would take.
#[derive(Debug, serde::Serialize)]
pub struct UnfiledActivities {
    pub activities: Vec<UnfiledActivity>,
    pub days_unreadable: usize,
    pub facets: Vec<FilingFacet>,
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct UnfiledActivity {
    pub day: String,
    pub id: String,
    pub title: String,
    pub hidden: bool,
}

/// The ids to move, by day.
pub type ChosenActivities = BTreeMap<String, BTreeSet<String>>;

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct FilingFacet {
    pub name: String,
    pub title: String,
    pub id: String,
}

fn placeholder(name: &str) -> bool {
    matches!(name, "__" | "__RUNTIME_FACETS__")
}

/// The facet folders there are, and what became of the ones that went.
fn filing_folders(
    root: &Path,
) -> Result<(Vec<String>, BTreeMap<String, crate::RetiredFacet>), FilingError> {
    if !fs::symlink_metadata(root.join("facets")).is_ok_and(|m| m.is_dir()) {
        return Err(FilingError::Unavailable);
    }
    let names = crate::list_facet_directories(root).map_err(|_| FilingError::Unavailable)?;
    let retired = crate::read_retired_facets(root)
        .entries_for_write()
        .map_err(|_| FilingError::Unavailable)?;
    Ok((names, retired))
}

/// A placeholder folder no declaration or retirement speaks for.
fn is_filing_source(
    facets: &Path,
    names: &[String],
    source: &str,
    retired: &BTreeMap<String, crate::RetiredFacet>,
) -> bool {
    placeholder(source)
        && names.iter().any(|n| n == source)
        && matches!(
            inspect_contained_child_file(facets, source, "facet.json"),
            ContainedChildFile::Absent
        )
        && !retired.contains_key(source)
}

/// The stable id of a facet that can take activities: declared, not muted, and
/// not sending its readers on to another one.
fn filing_destination(
    root: &Path,
    names: &[String],
    name: &str,
    retired: &BTreeMap<String, crate::RetiredFacet>,
) -> Option<String> {
    let facets = root.join("facets");
    if !names.iter().any(|n| n == name)
        || !crate::facet_trash::facet_name(name)
        || placeholder(name)
        || retired.get(name).is_some_and(|e| e.redirects())
        || !matches!(
            inspect_contained_child_file(&facets, name, "facet.json"),
            ContainedChildFile::Present(_)
        )
    {
        return None;
    }
    match crate::observe_facet_destination(root, name) {
        Ok(crate::DestinationObservation::Ready { id, muted: false }) => Some(id),
        _ => None,
    }
}

/// A facet's title, or its folder's name when it has none.
fn facet_title(root: &Path, name: &str) -> String {
    let declaration = root.join("facets").join(name).join("facet.json");
    fs::read(declaration)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|value| Some(value.get("title")?.as_str()?.trim().to_owned()))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| name.to_owned())
}

/// The path of a problem as the journal's owner would write it.
fn from_root(root: &Path, detail: impl std::fmt::Display) -> String {
    // Contained paths are given with their links resolved.
    let resolved = fs::canonicalize(root).unwrap_or_else(|_| root.to_owned());
    [resolved.as_path(), root]
        .iter()
        .fold(detail.to_string(), |detail, root| {
            detail.replace(
                &format!("{}{}", root.display(), std::path::MAIN_SEPARATOR),
                "",
            )
        })
}

/// File the chosen activities of a placeholder folder. Every other row stays. The caller has
/// confirmed the destination's ordinary sharing rules with the owner.
/// No facet retirement or segment reclassification takes place.
pub fn move_unfiled_activities(
    root: &Path,
    source: &str,
    destination: &str,
    destination_id: &str,
    chosen: &ChosenActivities,
) -> Result<BTreeMap<String, FilingDay>, FilingError> {
    use FilingError::{InvalidDestination, InvalidSource, Unavailable};
    if !placeholder(source) {
        return Err(InvalidSource);
    }
    if !crate::facet_trash::facet_name(destination) || placeholder(destination) {
        return Err(InvalidDestination);
    }
    let _trust = crate::hold_facet_trust_lock(root).map_err(|_| Unavailable)?;
    let facets = root.join("facets");
    let (names, retired) = filing_folders(root)?;
    if !is_filing_source(&facets, &names, source, &retired) {
        return Err(InvalidSource);
    }
    if filing_destination(root, &names, destination, &retired).as_deref() != Some(destination_id) {
        return Err(InvalidDestination);
    }

    Ok(filing_days(&facets, source)?
        .into_iter()
        .filter_map(|day| Some((chosen.get(&day)?, day)))
        .map(|(ids, day)| {
            let result = file_day(
                root,
                source,
                (destination, destination_id),
                &day,
                ids,
                write_rows,
            )
            .unwrap_or_else(|error| {
                log::warn!("could not file activities for {day}: {error}");
                FilingDay::Failed {
                    detail: from_root(root, error),
                }
            });
            (day, result)
        })
        .collect())
}

/// The days in a placeholder folder. Its other files, such as a facet's own
/// `activities.jsonl`, are none of the move's business.
fn filing_days(facets: &Path, source: &str) -> Result<Vec<String>, FilingError> {
    use FilingError::{InvalidSource, Unavailable};
    let dir = facets.join(source).join("activities");
    match fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Ok(meta) if meta.is_dir() => {}
        _ => return Err(InvalidSource),
    }
    let mut days = Vec::new();
    for entry in fs::read_dir(dir).map_err(|_| Unavailable)? {
        let entry = entry.map_err(|_| Unavailable)?;
        let name = entry.file_name();
        let Some(day) = name.to_str().and_then(|n| n.strip_suffix(".jsonl")) else {
            continue;
        };
        if solstone_core_time::parse_day(day).is_none() {
            continue;
        }
        if !entry.file_type().is_ok_and(|t| t.is_file()) {
            return Err(InvalidSource);
        }
        days.push(day.to_owned());
    }
    Ok(days)
}

/// What [`move_unfiled_activities`] would find in `source`, and where it could
/// put it. Reads only, and takes no lock: the move checks everything again.
pub fn unfiled_activities(root: &Path, source: &str) -> Result<UnfiledActivities, FilingError> {
    if !placeholder(source) {
        return Err(FilingError::InvalidSource);
    }
    let facets = root.join("facets");
    let (names, retired) = filing_folders(root)?;
    if !is_filing_source(&facets, &names, source, &retired) {
        return Err(FilingError::InvalidSource);
    }
    let mut days = filing_days(&facets, source)?;
    days.sort_unstable_by(|a, b| b.cmp(a));
    let mut activities = Vec::new();
    let mut days_unreadable = 0;
    for day in days {
        match super::load_activity_records_strict(root, source, &day, true) {
            Ok(rows) => activities.extend(rows.iter().map(|row| UnfiledActivity {
                day: day.clone(),
                id: super::id(row).trim().to_owned(),
                title: super::title(row).trim().to_owned(),
                hidden: super::hidden(row),
            })),
            Err(_) => days_unreadable += 1,
        }
    }
    let mut facets: Vec<_> = names
        .iter()
        .filter_map(|name| {
            Some(FilingFacet {
                id: filing_destination(root, &names, name, &retired)?,
                title: facet_title(root, name),
                name: name.clone(),
            })
        })
        .collect();
    facets.sort_by_cached_key(|facet| (facet.title.to_lowercase(), facet.name.clone()));
    Ok(UnfiledActivities {
        activities,
        days_unreadable,
        facets,
    })
}

fn file_day(
    root: &Path,
    source: &str,
    (destination, destination_id): (&str, &str),
    day: &str,
    chosen: &BTreeSet<String>,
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
    let failed = |facet: &str, what: &str| {
        Ok(FilingDay::Failed {
            detail: format!("facets/{facet}/activities/{name}: {what}"),
        })
    };
    let ContainedChildFile::Present(path) =
        inspect_contained_child_file(&facets.join(source), "activities", &name)
    else {
        return failed(source, "not an ordinary file");
    };
    let _source = hold_lock(&path, LockOptions::default())?;
    let super::DayLines { rows, kept } = read_day_lines(&path)?;
    if !kept.is_empty() {
        return failed(source, "has a line that can't be read");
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
        return failed(destination, "not an ordinary file");
    }

    // An undeclared source has no ordinary writers. Hold its lock until
    // the declared destination store has finished saving the complete day.
    let total = rows.len();
    let (left, conflicts) = locked_modify_day_records(
        root,
        destination,
        day,
        true,
        destination_id,
        |mut current| {
            if !read_day_lines(&target_dir.join(&name))?.kept.is_empty() {
                return Err(ActivityRecordStoreError::PublicationRefused {
                    detail: format!(
                        "facets/{destination}/activities/{name}: has a line that can't be read"
                    ),
                });
            }
            let mut counts = BTreeMap::new();
            for row in &rows {
                *counts
                    .entry(super::id(row).trim().to_owned())
                    .or_insert(0usize) += 1;
            }
            let mut left = Vec::new();
            let mut conflicts = 0;
            for row in rows {
                let id = super::id(&row).trim();
                if !chosen.contains(id) {
                    left.push(row);
                    continue;
                }
                if id.is_empty() || counts[id] != 1 || row.contains_key("filed_from") {
                    conflicts += 1;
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
                    Some(_) => {
                        conflicts += 1;
                        left.push(row);
                    }
                }
            }
            Ok((current, (left, conflicts)))
        },
    )?;
    let moved = total - left.len();
    if moved > 0 {
        if let Err(error) = save_source(&path, &left, &[]) {
            log::warn!("activities filed but source cleanup failed for {day}: {error}");
            return Ok(FilingDay::CleanupPending {
                filed: moved,
                conflicts,
                detail: from_root(root, error),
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

    /// Every id these tests put in a folder.
    fn every() -> ChosenActivities {
        let ids = ["", "new", "clash", "other", "b"].map(str::to_owned);
        [DAY, "20260309", "20260310"]
            .map(|day| (day.to_owned(), ids.clone().into()))
            .into()
    }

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
        let others =
            ["todos.jsonl", "activities/activities.jsonl"].map(|f| root.join("facets/__").join(f));
        for other in &others {
            fs::write(other, b"untouched").unwrap();
        }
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
        let days = move_unfiled_activities(root, "__", "work", ID, &every()).unwrap();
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
        for other in others {
            assert_eq!(fs::read(other).unwrap(), b"untouched");
        }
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
            let pending = file_day(root, "__", ("work", ID), DAY, &every()[DAY], |_, _, _| {
                Err(ActivityRecordStoreError::PublicationRefused {
                    detail: format!("{}: stop", root.join(SOURCE).display()),
                })
            })
            .unwrap();
            assert_eq!(
                pending,
                FilingDay::CleanupPending {
                    filed: 1,
                    conflicts: 0,
                    detail: format!("{SOURCE}: stop")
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
            let result = move_unfiled_activities(root, "__", "work", ID, &every()).unwrap();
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
            let repeat = move_unfiled_activities(root, "__", "work", ID, &every()).unwrap();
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
            fs::write(root.join(file), b"{\"id\":\"other\"}\n{private").unwrap();
            let bytes = || [SOURCE, DEST].map(|path| fs::read(root.join(path)).ok());
            let before = bytes();
            let days = move_unfiled_activities(root, "__", "work", ID, &every()).unwrap();
            let FilingDay::Failed { detail } = &days[DAY] else {
                panic!("{days:?}");
            };
            // The owner reads this, and may pass it on: the file, not its text.
            assert!(detail.contains(file), "{detail}");
            assert!(!detail.contains("private"), "{detail}");
            assert!(!detail.contains(root.to_str().unwrap()), "{detail}");
            assert_eq!(bytes(), before);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_problem_names_its_file_from_the_journal_and_not_from_the_disk() {
        let temp = tempfile::tempdir().unwrap();
        let resolved = fs::canonicalize(temp.path()).unwrap().join("journal");
        fs::create_dir(&resolved).unwrap();
        let link = temp.path().join("journal-link");
        std::os::unix::fs::symlink(&resolved, &link).unwrap();
        for root in [&link, &resolved] {
            let problem = format!("{}: stop", root.join(SOURCE).display());
            assert_eq!(from_root(&link, problem), format!("{SOURCE}: stop"));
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
            assert!(move_unfiled_activities(root, src, dest, ID, &every()).is_err());
        }
        for data in [json!({"id":ID,"muted":true}).to_string(), "{".into()] {
            fs::write(root.join("facets/work/facet.json"), data).unwrap();
            assert!(matches!(
                move_unfiled_activities(root, "__", "work", ID, &every()),
                Err(FilingError::InvalidDestination)
            ));
        }
        fs::write(root.join("facets/__/facet.json"), "{}").unwrap();
        assert!(matches!(
            move_unfiled_activities(root, "__", "work", ID, &every()),
            Err(FilingError::InvalidSource)
        ));
        assert!(!root.join(DEST).exists());
    }

    #[test]
    fn moves_only_the_activities_chosen() {
        let temp = journal();
        let root = temp.path();
        let row = |id: &str, extra: &str| format!("{{\"id\":\"{id}\"{extra}}}\n");
        let plan = row("plan", ",\"source\":\"anticipated\",\"hidden\":true");
        fs::write(root.join(SOURCE), row("a", "") + &row("b", "") + &plan).unwrap();
        let other = root.join(SOURCE).with_file_name("20260309.jsonl");
        fs::write(&other, row("a", "")).unwrap();
        let shown: Vec<_> = unfiled_activities(root, "__").unwrap().activities;
        let ids = |path: &Path| -> Vec<String> {
            let rows = read_day_lines(path).unwrap().rows;
            rows.iter()
                .map(|r| super::super::id(r).to_owned())
                .collect()
        };
        let choose = |id: &str| ChosenActivities::from([(DAY.into(), [id.to_owned()].into())]);
        let moved =
            |id: &str| move_unfiled_activities(root, "__", "work", ID, &choose(id)).unwrap();
        let one = FilingDay::Filed {
            moved: 1,
            conflicts: 0,
        };
        assert_eq!(moved("a"), [(DAY.to_owned(), one)].into());
        assert_eq!(ids(&root.join(DEST)), ["a"]);
        assert_eq!(ids(&root.join(SOURCE)), ["b", "plan"]);
        assert_eq!(ids(&other), ["a"], "the same id on another day stays");
        // A row the owner was never shown stays, whatever else goes.
        assert!(shown.iter().all(|a| a.id != "plan"));
        moved("b");
        assert_eq!(ids(&root.join(SOURCE)), ["plan"]);
        assert_eq!(ids(&root.join(DEST)), ["a", "b"]);
        // Asked again, it finds nothing to do.
        assert_eq!(
            moved("b")[DAY],
            FilingDay::Filed {
                moved: 0,
                conflicts: 0
            }
        );
    }

    #[test]
    fn lists_what_a_move_would_find_and_only_facets_it_would_take() {
        let temp = journal();
        let root = temp.path();
        let write = |file: &str, text: String| {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write(
            "facets/__/activities/20260310.jsonl",
            "{\"id\":\"b\",\"title\":\"Hidden\",\"hidden\":true}\n".into(),
        );
        write("facets/__/activities/20260311.jsonl", "{".into());
        let id = |n: usize| ID.replace("614174000", &format!("61417400{n}"));
        for (name, declaration) in [
            ("art", json!({"id":id(1),"title":"art"})),
            ("untitled", json!({"id":id(2)})),
            ("muted", json!({"id":id(3),"title":"Muted","muted":true})),
            ("no_id", json!({"title":"No id"})),
            ("bad_id", json!({"id":"x","title":"Bad id"})),
            ("__RUNTIME_FACETS__", json!({"id":id(4),"title":"Other"})),
        ] {
            write(
                &format!("facets/{name}/facet.json"),
                declaration.to_string(),
            );
        }
        let found = unfiled_activities(root, "__").unwrap();
        let listed: Vec<_> = found
            .activities
            .iter()
            .map(|a| (&*a.day, &*a.title, a.hidden))
            .collect();
        assert_eq!(listed, [("20260310", "Hidden", true), (DAY, "New", false)]);
        assert_eq!(found.days_unreadable, 1);
        let names: Vec<_> = found.facets.iter().map(|f| (&*f.name, &*f.title)).collect();
        assert_eq!(
            names,
            [("art", "art"), ("untitled", "untitled"), ("work", "Work")]
        );
        for facet in &found.facets {
            assert!(move_unfiled_activities(root, "__", &facet.name, &facet.id, &every()).is_ok());
        }
        for (name, id) in [("muted", id(3)), ("no_id", id(5)), ("bad_id", "x".into())] {
            assert!(move_unfiled_activities(root, "__", name, &id, &every()).is_err());
        }
        for other in ["work", "__RUNTIME_FACETS__", "../__", "gone"] {
            assert!(matches!(
                unfiled_activities(root, other),
                Err(FilingError::InvalidSource)
            ));
        }
    }

    #[cfg(unix)]
    #[test]
    fn refuses_linked_day_files() {
        let temp = journal();
        let root = temp.path();
        std::os::unix::fs::symlink(root.join(SOURCE), root.join(DEST)).unwrap();
        assert!(matches!(
            move_unfiled_activities(root, "__", "work", ID, &every()).unwrap()[DAY],
            FilingDay::Failed { .. }
        ));
        assert_eq!(
            fs::read_to_string(root.join(SOURCE)).unwrap(),
            "{\"id\":\"new\"}\n"
        );
    }
}
