// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The days each detected name appears on, across every facet.
//!
//! A hide in any facet keeps a name out everywhere here: this read crosses
//! facets, so a name the owner hid in one must not come back through another.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys, hidden_name_key};
use solstone_core_entity_matching::{EntityNameCandidate, ExclusionKeys};
use solstone_core_journal_io::{DirEntryKind, contained_path, list_dir_entries};

use super::declaration::observe_facet_declaration;
use super::detected_entities::read_detected_name_rows;
use super::detected_entity_activity::detected_days;
use super::error::{FacetEntityWriteError, FacetStoreError};
use super::map::{list_declared_facet_names, list_facet_directories};

/// One detected name and the days it was found on, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedNameDays {
    pub entity_type: String,
    /// The name as the first row read in the range spells it.
    pub name: String,
    pub days: Vec<String>,
}

/// Years (`YYYY`) on or before `to_day` that hold at least one detected-entity
/// day file in a non-muted declared facet. Reads filenames only so callers can
/// resolve available years before scanning a single year's detections.
pub fn detected_name_years(
    journal_root: &Path,
    to_day: &str,
) -> Result<BTreeSet<String>, FacetEntityWriteError> {
    let mut years = BTreeSet::new();
    for facet in list_declared_facet_names(journal_root)? {
        let muted = observe_facet_declaration(journal_root, &facet)?
            .is_some_and(|declaration| declaration.muted == Some(true));
        if muted {
            continue;
        }
        for day in detected_days(journal_root, &facet)? {
            if day.as_str() <= to_day
                && let Some(year) = day.get(..4)
            {
                years.insert(year.to_owned());
            }
        }
    }
    Ok(years)
}

/// Every detected name with a day in `from_day..=to_day`, across the facets
/// that aren't muted, in type then name order.
///
/// Left out: a name any facet hides (by the owner, or through a hidden
/// entity), anything that names a blocked entity or the journal's principal
/// (name, alias, email or id, as detections are matched elsewhere), and
/// `also_left_out`, for names a caller knows the owner hid somewhere else.
/// Rows that differ only in case or spacing are one name, whatever the case
/// of their type. When any facet's hides, any entity's identity or a facet's
/// day list can't be read, nothing is listed and the error says so.
pub fn detected_name_days(
    journal_root: &Path,
    from_day: &str,
    to_day: &str,
    also_left_out: &[String],
) -> Result<Vec<DetectedNameDays>, FacetEntityWriteError> {
    // Hides are read from every facet folder, muted or undeclared included.
    let mut hides: Vec<HiddenKeys> = Vec::new();
    for facet in list_facet_directories(journal_root)? {
        hides.push(facet_hidden_keys(journal_root, &facet)?);
    }
    // Single pass over `entities/`: verify every present identity is readable
    // (failing closed on malformed/unreadable records) and collect exclusion
    // and promoted keys without scanning `entities/` twice.
    let (mut left_out, promoted) = load_entity_exclusion_sets(journal_root)?;
    for name in also_left_out {
        left_out.add_candidate(&EntityNameCandidate {
            id: None,
            name: name.clone(),
            aka: Vec::new(),
            emails: Vec::new(),
        });
    }

    // Collect every `(facet, day)` file to read in deterministic order, then
    // read them concurrently across bounded worker threads while preserving
    // first-seen spelling order when folding results.
    let mut facet_day_pairs: Vec<(String, String)> = Vec::new();
    for facet in list_declared_facet_names(journal_root)? {
        let muted = observe_facet_declaration(journal_root, &facet)?
            .is_some_and(|declaration| declaration.muted == Some(true));
        if muted {
            continue;
        }
        for day in detected_days(journal_root, &facet)? {
            if day.as_str() < from_day || day.as_str() > to_day {
                continue;
            }
            facet_day_pairs.push((facet.clone(), day));
        }
    }

    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 8)
        .min(facet_day_pairs.len().max(1));

    type DayDetectedNames = (String, Vec<(String, String)>);

    let read_batches: Vec<Result<Vec<DayDetectedNames>, FacetEntityWriteError>> =
        if workers <= 1 || facet_day_pairs.len() < 16 {
            let mut batch = Vec::with_capacity(facet_day_pairs.len());
            for (facet, day) in &facet_day_pairs {
                batch.push((
                    day.clone(),
                    read_detected_name_rows(journal_root, facet, day)?,
                ));
            }
            vec![Ok(batch)]
        } else {
            let chunk_size = facet_day_pairs.len().div_ceil(workers);
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for chunk in facet_day_pairs.chunks(chunk_size) {
                    handles.push(scope.spawn(move || {
                        let mut local = Vec::with_capacity(chunk.len());
                        for (facet, day) in chunk {
                            local.push((
                                day.clone(),
                                read_detected_name_rows(journal_root, facet, day)?,
                            ));
                        }
                        Ok(local)
                    }));
                }
                handles
                    .into_iter()
                    .map(|h| h.join().expect("name_days reader thread"))
                    .collect()
            })
        };

    // Whether a name is left out, and its key when it isn't, rest on the name
    // alone: each distinct spelling is weighed once, however often it is found.
    let mut verdicts: HashMap<String, Option<String>> = HashMap::new();
    let mut found: BTreeMap<(String, String), (String, String, BTreeSet<String>)> = BTreeMap::new();
    for batch_res in read_batches {
        for (day, rows) in batch_res? {
            for (entity_type, name) in rows {
                let key = match verdicts.get(&name) {
                    Some(key) => key.clone(),
                    None => {
                        let key = (!left_out.contains(&name)
                            && !hides.iter().any(|keys| keys.is_hidden(&name)))
                        .then(|| hidden_name_key(&name));
                        verdicts.insert(name.clone(), key.clone());
                        key
                    }
                };
                let Some(key) = key else {
                    continue;
                };
                found
                    .entry((entity_type.to_lowercase(), key))
                    .or_insert_with(|| (entity_type, name, BTreeSet::new()))
                    .2
                    .insert(day.clone());
            }
        }
    }
    let mut backfill_only_cache: HashMap<String, bool> = HashMap::new();
    let mut is_backfill_day = |day: &str| -> bool {
        *backfill_only_cache
            .entry(day.to_owned())
            .or_insert_with(|| solstone_core_segment::day_is_backfill_only(journal_root, day))
    };

    Ok(found
        .into_iter()
        .filter_map(|(_, (entity_type, name, days))| {
            let min_backfill_days = if entity_type.eq_ignore_ascii_case("tool") {
                3
            } else {
                2
            };
            let keep = days.len() >= min_backfill_days
                || promoted.contains(&name)
                || days.iter().any(|d| !is_backfill_day(d));
            keep.then(|| DetectedNameDays {
                entity_type,
                name,
                days: days.into_iter().collect(),
            })
        })
        .collect())
}

/// Read every folder under `entities/` once, failing closed on any malformed or
/// unreadable identity file and building the `(left_out, promoted)` sets.
fn load_entity_exclusion_sets(
    journal_root: &Path,
) -> Result<(ExclusionKeys, ExclusionKeys), FacetEntityWriteError> {
    use solstone_core_entity::{IdentityObservation, JournalEntity};

    let mut left_out = ExclusionKeys::default();
    let mut promoted = ExclusionKeys::default();
    let directory = contained_path(journal_root, "entities")
        .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    if !directory.is_dir() {
        return Ok((left_out, promoted));
    }
    let folders: Vec<String> = list_dir_entries(&directory)
        .map_err(FacetStoreError::from)?
        .into_iter()
        .filter(|entry| entry.kind == DirEntryKind::Directory)
        .map(|entry| entry.name.to_string_lossy().into_owned())
        .collect();

    let observe_chunk = |chunk: &[String]| -> Result<Vec<JournalEntity>, FacetEntityWriteError> {
        let mut entities = Vec::with_capacity(chunk.len());
        for folder in chunk {
            match solstone_core_entity::observe_entity_identity(journal_root, folder)? {
                IdentityObservation::Present(snapshot) => {
                    entities.push(JournalEntity {
                        id: snapshot.entity_id().to_owned(),
                        value: snapshot.value().clone(),
                    });
                }
                IdentityObservation::Absent => {}
                IdentityObservation::Malformed(_) | IdentityObservation::Unreadable(_) => {
                    return Err(FacetEntityWriteError::IdentityMapLoser {
                        entity_id: folder.clone(),
                        entity_dir: folder.clone(),
                    });
                }
            }
        }
        Ok(entities)
    };

    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 8)
        .min(folders.len().max(1));

    let batches: Vec<Result<Vec<JournalEntity>, FacetEntityWriteError>> =
        if workers <= 1 || folders.len() < 32 {
            vec![observe_chunk(&folders)]
        } else {
            let chunk_size = folders.len().div_ceil(workers);
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for chunk in folders.chunks(chunk_size) {
                    handles.push(scope.spawn(move || observe_chunk(chunk)));
                }
                handles
                    .into_iter()
                    .map(|h| h.join().expect("name_days identity reader thread"))
                    .collect()
            })
        };

    for batch_res in batches {
        for entity in batch_res? {
            let names = entity.resolution_entity();
            let candidate = EntityNameCandidate {
                id: names.id,
                name: names.name,
                aka: names.aka,
                emails: names.emails,
            };
            if entity.is_blocked() || entity.is_principal() {
                left_out.add_candidate(&candidate);
            } else {
                promoted.add_candidate(&candidate);
            }
        }
    }
    Ok((left_out, promoted))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::detected_name_days;
    use crate::{create_facet, hide_detected_name, set_facet_muted};

    fn facet(root: &Path, name: &str) {
        create_facet(root, name, name, "", "", "", None).unwrap();
    }

    fn detect(root: &Path, facet: &str, day: &str, rows: &[(&str, &str)]) {
        let folder = root.join("facets").join(facet).join("entities");
        fs::create_dir_all(&folder).unwrap();
        let lines: String = rows
            .iter()
            .map(|(entity_type, name)| {
                format!(
                    "{}\n",
                    serde_json::json!({"type": entity_type, "name": name, "description": ""})
                )
            })
            .collect();
        fs::write(folder.join(format!("{day}.jsonl")), lines).unwrap();
    }

    fn entity(root: &Path, id: &str, identity: serde_json::Value) {
        let folder = root.join("entities").join(id);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("entity.json"), identity.to_string()).unwrap();
    }

    fn names(root: &Path) -> Vec<(String, Vec<String>)> {
        detected_name_days(root, "20250101", "20251231", &[])
            .unwrap()
            .into_iter()
            .map(|found| (found.name, found.days))
            .collect()
    }

    #[test]
    fn days_are_merged_across_facets_sorted_and_bounded() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(root.path(), "work", "20250310", &[("Person", "Ada Wong")]);
        detect(root.path(), "home", "20250102", &[("Person", "ada  wong")]);
        detect(root.path(), "home", "20250310", &[("Person", "Ada Wong")]);
        detect(root.path(), "home", "20241231", &[("Person", "Ada Wong")]);
        detect(root.path(), "home", "20260101", &[("Person", "Ada Wong")]);
        assert_eq!(
            names(root.path()),
            [(
                "ada  wong".to_owned(),
                vec!["20250102".to_owned(), "20250310".to_owned()]
            )]
        );
    }

    #[test]
    fn a_name_hidden_in_one_facet_is_left_out_of_every_facet() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(
            root.path(),
            "work",
            "20250310",
            &[("Person", "Ada Wong"), ("Person", "Ben Okri")],
        );
        detect(root.path(), "home", "20250311", &[("Person", "Ada Wong")]);
        hide_detected_name(root.path(), "work", "Ada Wong").unwrap();
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    #[test]
    fn a_blocked_entity_and_the_principal_are_left_out_by_name_and_alias() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        entity(
            root.path(),
            "cy",
            serde_json::json!({"id":"cy","name":"Cy Young","type":"Person","aka":["Cyclone"],"blocked":true}),
        );
        entity(
            root.path(),
            "me",
            serde_json::json!({"id":"me","name":"Dana Owner","type":"Person","aka":["Dee"],"is_principal":true}),
        );
        detect(
            root.path(),
            "work",
            "20250310",
            &[
                ("Person", "Cy Young"),
                ("Person", "Cyclone"),
                ("Person", "Dana Owner"),
                ("Person", "Dee"),
                ("Person", "Ben Okri"),
            ],
        );
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    #[test]
    fn a_muted_facet_adds_no_days_but_its_hides_still_hold() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(
            root.path(),
            "work",
            "20250310",
            &[("Person", "Ada Wong"), ("Person", "Ben Okri")],
        );
        detect(
            root.path(),
            "home",
            "20250311",
            &[("Person", "Ben Okri"), ("Person", "Eve Hart")],
        );
        hide_detected_name(root.path(), "home", "Ada Wong").unwrap();
        set_facet_muted(root.path(), "home", true).unwrap();
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    #[test]
    fn damaged_hides_list_nothing() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(root.path(), "work", "20250310", &[("Person", "Ben Okri")]);
        hide_detected_name(root.path(), "home", "Ada Wong").unwrap();
        let hidden = fs::read_dir(root.path().join("facets/home"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().contains("hidden"))
            })
            .expect("the hide wrote a file in the facet");
        fs::write(hidden, "{").unwrap();
        assert!(detected_name_days(root.path(), "20250101", "20251231", &[]).is_err());
    }

    #[test]
    fn a_blocked_entity_is_left_out_by_email_and_id_too() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        entity(
            root.path(),
            "cy_young",
            serde_json::json!({"id":"cy_young","name":"Cy Young","type":"Person","emails":["cy@example.org"],"blocked":true}),
        );
        detect(
            root.path(),
            "work",
            "20250310",
            &[
                ("Person", "cy@example.org"),
                ("Person", "cy_young"),
                ("Person", "Ben Okri"),
            ],
        );
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    #[test]
    fn an_identity_that_cannot_be_read_lists_nothing() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(root.path(), "work", "20250310", &[("Person", "Ben Okri")]);
        let folder = root.path().join("entities/me");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("entity.json"), "{\"name\":\"Dana Ow").unwrap();
        assert!(detected_name_days(root.path(), "20250101", "20251231", &[]).is_err());
    }

    #[test]
    fn a_name_the_caller_knows_is_hidden_elsewhere_is_left_out() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(
            root.path(),
            "work",
            "20250310",
            &[("Place", "Blue Door Clinic"), ("Place", "The Bakery")],
        );
        let found = detected_name_days(
            root.path(),
            "20250101",
            "20251231",
            &["blue door clinic".to_owned()],
        )
        .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "The Bakery");
    }

    #[test]
    fn one_name_under_two_spellings_of_its_type_is_one_row() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(root.path(), "work", "20250310", &[("Person", "Ben Okri")]);
        detect(root.path(), "work", "20250311", &[("person", "Ben Okri")]);
        assert_eq!(
            names(root.path()),
            [(
                "Ben Okri".to_owned(),
                vec!["20250310".to_owned(), "20250311".to_owned()]
            )]
        );
    }

    #[test]
    fn one_off_unpromoted_backfill_names_are_suppressed_while_promoted_recurring_and_live_survive()
    {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        for d in ["20250401", "20250402"] {
            let seg = root
                .path()
                .join("chronicle")
                .join(d)
                .join("import.email/100000_0");
            fs::create_dir_all(&seg).unwrap();
            fs::write(seg.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        }
        let live_seg = root.path().join("chronicle/20250403/default/100000_60");
        fs::create_dir_all(&live_seg).unwrap();
        fs::write(live_seg.join("audio.jsonl"), "{}\n").unwrap();

        entity(
            root.path(),
            "promoted_co",
            serde_json::json!({"id":"promoted_co","name":"Promoted Co","type":"Company"}),
        );

        detect(
            root.path(),
            "work",
            "20250401",
            &[
                ("Person", "One Off Newsletter Author"),
                ("Person", "Recurring Correspondent"),
                ("Company", "Promoted Co"),
            ],
        );
        detect(
            root.path(),
            "work",
            "20250402",
            &[("Person", "Recurring Correspondent")],
        );
        detect(
            root.path(),
            "work",
            "20250403",
            &[("Person", "Live Day Guest")],
        );

        let got = names(root.path());
        assert_eq!(
            got,
            vec![
                ("Promoted Co".to_owned(), vec!["20250401".to_owned()]),
                ("Live Day Guest".to_owned(), vec!["20250403".to_owned()]),
                (
                    "Recurring Correspondent".to_owned(),
                    vec!["20250401".to_owned(), "20250402".to_owned()]
                ),
            ]
        );
    }
}
