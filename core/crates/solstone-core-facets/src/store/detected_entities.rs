// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Day-scoped detected-entity records.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_entity::is_valid_entity_type;
use solstone_core_entity_matching::{
    entity_slug, normalize_resolution_query, type_distance, types_apart,
};
use solstone_core_journal_io::{
    AtomicWriteOptions, contained_path, path_lexists, read_text, write_text,
};

use crate::hold_facet_trust_lock;

use super::error::FacetEntityWriteError;

/// One kept detection supplied by segment processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedEntityInput {
    pub entity_type: String,
    pub name: String,
    pub description: String,
}

/// Durable rows changed by one segment reconciliation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetectionUpsertReport {
    pub wrote: usize,
}

/// Lightweight typed reader returning only `(type, name)` pairs from one
/// facet/day detected-entity file, matching tolerant `read_detected_entities`
/// filtering without allocating full `serde_json::Value` DOM trees.
pub(crate) fn read_detected_name_rows(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
) -> Result<Vec<(String, String)>, FacetEntityWriteError> {
    #[derive(serde::Deserialize)]
    struct SlimDetectedRow {
        #[serde(rename = "type")]
        entity_type: Option<String>,
        name: Option<String>,
    }

    let path = detected_path(journal_root, facet_dir, day)?;
    if !path_lexists(&path).map_err(|error| FacetEntityWriteError::FacetStore(error.into()))? {
        return Ok(Vec::new());
    }
    if path.is_dir() {
        return Ok(Vec::new());
    }
    let contents = read_text(&path, String::new())
        .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    let mut rows = Vec::new();
    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(parsed) = serde_json::from_str::<SlimDetectedRow>(line) else {
            continue;
        };
        let entity_type = parsed.entity_type.unwrap_or_default();
        if !is_valid_entity_type(&entity_type) {
            continue;
        }
        let Some(name) = parsed.name else {
            continue;
        };
        let trimmed = name.trim();
        if trimmed.is_empty() {
            continue;
        }
        rows.push((entity_type, trimmed.to_owned()));
    }
    Ok(rows)
}

/// Read detected records for one facet and day.
///
/// Missing files and directories at the day-file path are empty. Rows with an invalid type are
/// ignored, and missing or non-string IDs are filled from the row name.
pub fn read_detected_entities(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
) -> Result<Vec<Value>, FacetEntityWriteError> {
    read_detected_entities_with_mode(
        journal_root,
        facet_dir,
        day,
        DetectedEntityReadMode::Tolerant,
    )
}

pub fn read_detected_entities_strict(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
) -> Result<Vec<Value>, FacetEntityWriteError> {
    read_detected_entities_with_mode(journal_root, facet_dir, day, DetectedEntityReadMode::Strict)
}

#[derive(Clone, Copy)]
enum DetectedEntityReadMode {
    Tolerant,
    Strict,
}

fn read_detected_entities_with_mode(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    mode: DetectedEntityReadMode,
) -> Result<Vec<Value>, FacetEntityWriteError> {
    let path = detected_path(journal_root, facet_dir, day)?;
    if !path_lexists(&path).map_err(|error| FacetEntityWriteError::FacetStore(error.into()))? {
        return Ok(Vec::new());
    }
    if path.is_dir() {
        if matches!(mode, DetectedEntityReadMode::Strict) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("detected entity path is a directory: {}", path.display()),
            )
            .into());
        }
        return Ok(Vec::new());
    }
    let contents = read_text(&path, String::new())
        .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    parse_detected_entity_rows(&contents, mode)
}

fn parse_detected_entity_rows(
    contents: &str,
    mode: DetectedEntityReadMode,
) -> Result<Vec<Value>, FacetEntityWriteError> {
    let mut rows = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut row = match serde_json::from_str::<Value>(line) {
            Ok(parsed) => parsed,
            Err(_) if matches!(mode, DetectedEntityReadMode::Tolerant) => continue,
            Err(error) => return Err(strict_row_error(index + 1, "invalid JSON", error)),
        };
        let Some(object) = row.as_object_mut() else {
            if matches!(mode, DetectedEntityReadMode::Tolerant) {
                continue;
            }
            return Err(strict_row_error(
                index + 1,
                "record is not an object",
                std::io::Error::new(std::io::ErrorKind::InvalidData, "not an object"),
            ));
        };
        let entity_type = object
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !is_valid_entity_type(entity_type) {
            if matches!(mode, DetectedEntityReadMode::Tolerant) {
                continue;
            }
            return Err(strict_row_error(
                index + 1,
                "record has an invalid entity type",
                std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid entity type"),
            ));
        }
        let name = object.get("name").and_then(Value::as_str);
        if matches!(mode, DetectedEntityReadMode::Strict)
            && !name.is_some_and(|value| !value.trim().is_empty())
        {
            return Err(strict_row_error(
                index + 1,
                "record has a missing or blank name",
                std::io::Error::new(std::io::ErrorKind::InvalidData, "missing or blank name"),
            ));
        }
        if !object.get("id").is_some_and(Value::is_string) {
            object.insert(
                "id".to_owned(),
                Value::String(entity_slug(name.unwrap_or_default())),
            );
        }
        rows.push(row);
    }
    Ok(rows)
}

/// The name a detection row was written with, as rows are told apart: two names
/// can share an id. `None` for a row the store doesn't read as a detection.
pub fn detected_written_name(row: &Value) -> Option<String> {
    let text = |key| row.get(key).and_then(Value::as_str);
    if !is_valid_entity_type(text("type")?) {
        return None;
    }
    Some(normalize_resolution_query(text("name")?)).filter(|name| !name.is_empty())
}

fn row_type(row: &Value) -> Option<&str> {
    row.get("type").and_then(Value::as_str)
}

fn row_name_key(row: &Value) -> String {
    normalize_resolution_query(row.get("name").and_then(Value::as_str).unwrap_or_default())
}

/// The position of the row that a name of `entity_type` belongs to, among rows
/// that `matches` it. A person's row and a place's row of one name are two
/// rows, and neither ever stands for the other. Where several are left, the
/// same type comes first, then a row that isn't a person's.
pub fn detected_row_for<'a>(
    rows: impl IntoIterator<Item = (usize, &'a Value)>,
    entity_type: Option<&str>,
    matches: impl Fn(&Value) -> bool,
) -> Option<usize> {
    rows.into_iter()
        .filter(|(_, row)| matches(row))
        .filter_map(|(index, row)| Some((type_distance(entity_type, row_type(row))?, index)))
        .min()
        .map(|(_, index)| index)
}

/// One row for each of `wanted` names at most, from `(distance, row, name)`
/// pairs: the nearest first, and no row given twice.
fn nearest_first<D: Ord>(mut pairs: Vec<(D, usize, usize)>, wanted: usize) -> Vec<Option<usize>> {
    pairs.sort_unstable();
    let mut row_of = vec![None; wanted];
    let mut taken = BTreeSet::new();
    for (_, row, name) in pairs {
        if row_of[name].is_none() && taken.insert(row) {
            row_of[name] = Some(row);
        }
    }
    row_of
}

/// Which of a day's `rows` each of another file's `arriving` rows of that day
/// is the same as: one with its id and its name as written. The whole day is
/// weighed at once, so a company's row goes to the place that arrives with its
/// name and not to the person, in whichever order the two come.
pub fn same_detected_rows(rows: &[&Value], arriving: &[&Value]) -> Vec<Option<usize>> {
    let mut pairs = Vec::new();
    for (index, new) in arriving.iter().enumerate() {
        for (row_index, row) in rows.iter().enumerate() {
            if row.get("id") == new.get("id")
                && detected_written_name(row) == detected_written_name(new)
                && let Some(distance) = type_distance(row_type(new), row_type(row))
            {
                pairs.push((distance, row_index, index));
            }
        }
    }
    nearest_first(pairs, arriving.len())
}

fn strict_row_error(
    line_number: usize,
    reason: &str,
    source: impl std::error::Error + Send + Sync + 'static,
) -> FacetEntityWriteError {
    std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("detected entity row {line_number} {reason}: {source}"),
    )
    .into()
}

/// Reconcile one segment's kept detections into the facet/day detected store.
///
/// A row is one written name, up to case, compatibility forms and whitespace:
/// the same test `save_detected_entity` refuses a duplicate on. Two names that
/// only share a slug keep their own rows, so neither one's description replaces
/// the other's, and so do a person and a place of one name. The shared slug
/// stays their `id`, which is how entity review still weighs names together. A
/// row whose stored id is not its name's slug also matches a detection of that
/// id, as a renamed row always has. No row takes two detections. What the owner
/// wrote of a row stays.
pub fn upsert_detection_segment(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    segment: &str,
    detections: &[DetectedEntityInput],
) -> Result<DetectionUpsertReport, FacetEntityWriteError> {
    let mut kept: Vec<(String, &DetectedEntityInput)> = Vec::new();
    for detection in detections {
        let key = normalize_resolution_query(&detection.name);
        if key.is_empty() {
            continue;
        }
        let same = kept
            .iter()
            .enumerate()
            .filter(|(_, (existing, _))| *existing == key)
            .filter_map(|(index, (_, other))| {
                let distance =
                    type_distance(Some(&detection.entity_type), Some(&other.entity_type))?;
                Some((distance, index))
            })
            .min();
        if let Some((_, index)) = same {
            kept[index] = (key, detection);
        } else {
            kept.push((key, detection));
        }
    }
    let mut wrote = 0;

    modify_detected_entities(journal_root, facet_dir, day, |rows| {
        // A recording that went to the trash while its detection ran writes
        // nothing: what it found left with it. Checked under the day's lock,
        // which the trash's narrowing takes after the recording has moved.
        if segment_removed(journal_root, segment) {
            return Ok(());
        }
        // A renamed row stands for the name it had only while no row that could
        // be the same thing has that name.
        let named = |row: &Value, detection: &DetectedEntityInput, key: &str| {
            row_name_key(row) == key && !types_apart(row_type(row), Some(&detection.entity_type))
        };
        // The nearest pairs first: with one row of a name and two detections of
        // it, the row goes to the one it's more likely about.
        let mut pairs = Vec::new();
        for (index, (key, detection)) in kept.iter().enumerate() {
            let has_row = rows.iter().any(|row| named(row, detection, key));
            let slug = entity_slug(&detection.name);
            for (row_index, row) in rows.iter().enumerate() {
                let name = row.get("name").and_then(Value::as_str).unwrap_or_default();
                let matches = if has_row {
                    named(row, detection, key)
                } else {
                    row.get("id").and_then(Value::as_str) == Some(slug.as_str())
                        && entity_slug(name) != slug
                };
                if let Some(distance) =
                    type_distance(Some(&detection.entity_type), row_type(row)).filter(|_| matches)
                {
                    pairs.push(((!has_row, distance), row_index, index));
                }
            }
        }
        let row_of = nearest_first(pairs, kept.len());
        let mut new = Vec::new();
        for ((_, detection), row_index) in kept.drain(..).zip(row_of) {
            let Some(row_index) = row_index else {
                new.push(detection);
                continue;
            };
            let by_owner = described_by_owner(&rows[row_index]);
            let object = rows[row_index]
                .as_object_mut()
                .expect("detected reader returns objects");
            object.insert(
                "type".to_owned(),
                Value::String(detection.entity_type.clone()),
            );
            object.insert("name".to_owned(), Value::String(detection.name.clone()));
            let described_by = if by_owner {
                DESCRIBED_BY_OWNER
            } else {
                object.insert(
                    "description".to_owned(),
                    Value::String(detection.description.clone()),
                );
                segment
            };
            object.insert(
                DESCRIBED_BY.to_owned(),
                Value::String(described_by.to_owned()),
            );
            object.insert(
                "segments".to_owned(),
                Value::Array(
                    normalized_detection_segments(object.get("segments"), segment)
                        .into_iter()
                        .map(Value::String)
                        .collect(),
                ),
            );
            object.insert(
                "updated_at".to_owned(),
                Value::Number(jiff::Timestamp::now().as_millisecond().into()),
            );
            wrote += 1;
        }

        for detection in new {
            rows.push(json!({
                "id": entity_slug(&detection.name),
                "type": detection.entity_type,
                "name": detection.name,
                "description": detection.description,
                DESCRIBED_BY: segment,
                "segments": [segment],
                "updated_at": jiff::Timestamp::now().as_millisecond(),
            }));
            wrote += 1;
        }
        Ok(())
    })?;

    Ok(DetectionUpsertReport { wrote })
}

/// The recording whose detection wrote a row's `description`, or
/// [`DESCRIBED_BY_OWNER`].
pub const DESCRIBED_BY: &str = "described_by";
/// A description the owner wrote, which no recording's delete takes.
pub const DESCRIBED_BY_OWNER: &str = "owner";

/// Whether the recording at chronicle-relative `origin` was removed by the
/// owner: its place is there and isn't a live recording. A place that isn't
/// there isn't a removal.
fn segment_removed(journal_root: &Path, origin: &str) -> bool {
    let Ok(dir) =
        solstone_core_journal_io::contained_path(journal_root, &format!("chronicle/{origin}"))
    else {
        return false;
    };
    dir.is_dir()
        && matches!(
            solstone_core_segment::owner_deletion_state(&dir),
            Ok(state) if state != solstone_core_segment::OwnerDeletionState::Live
        )
}

fn row_origins(row: &Value) -> Vec<String> {
    row.get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| {
            item.as_str().or_else(|| {
                item.as_object()
                    .and_then(|object| object.get("segment"))
                    .and_then(Value::as_str)
            })
        })
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether a row's description is the owner's: they wrote it, or added the row,
/// which then has no recordings.
fn described_by_owner(row: &Value) -> bool {
    row.get(DESCRIBED_BY).and_then(Value::as_str) == Some(DESCRIBED_BY_OWNER)
        || row_origins(row).is_empty()
}

/// Leave a row only the recordings `left`. Its description goes too, unless one
/// of them or the owner wrote it, since it may quote what went.
fn keep_origins(row: &mut Value, left: Vec<String>) {
    let object = row
        .as_object_mut()
        .expect("detected reader returns objects");
    let described_by_left = object
        .get(DESCRIBED_BY)
        .and_then(Value::as_str)
        .is_some_and(|by| by == DESCRIBED_BY_OWNER || left.iter().any(|origin| origin == by));
    if !described_by_left {
        object.insert("description".to_owned(), Value::String(String::new()));
        object.remove(DESCRIBED_BY);
    }
    object.insert(
        "segments".to_owned(),
        Value::Array(left.into_iter().map(Value::String).collect()),
    );
}

/// Take the recordings `gone` (chronicle-relative origins) out of one facet
/// and day's detections, for the trash: each row loses them, and a row left
/// with none goes. A row that keeps other recordings loses its description
/// too, unless a remaining one wrote it, since it may quote what left. Rows
/// the owner added (no recordings) are never touched. Returns each changed
/// row as it was, for a recover.
pub fn narrow_detections(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    gone: &std::collections::BTreeSet<String>,
) -> Result<Vec<Value>, FacetEntityWriteError> {
    let path = detected_path(journal_root, facet_dir, day)?;
    if !path.is_file()
        || !read_detected_entities(journal_root, facet_dir, day)?
            .iter()
            .any(|row| row_origins(row).iter().any(|origin| gone.contains(origin)))
    {
        return Ok(Vec::new());
    }
    let mut before = Vec::new();
    let mut changed = false;
    let mode = DetectedEntityReadMode::Tolerant;
    let path = write_detected_entities(journal_root, facet_dir, day, mode, |rows| {
        let mut next = Vec::with_capacity(rows.len());
        for row in rows.drain(..) {
            let origins = row_origins(&row);
            if !origins.iter().any(|origin| gone.contains(origin)) {
                next.push(row);
                continue;
            }
            before.push(row.clone());
            changed = true;
            let left: Vec<String> = origins
                .into_iter()
                .filter(|origin| !gone.contains(origin))
                .collect();
            if left.is_empty() {
                continue;
            }
            let mut row = row;
            keep_origins(&mut row, left);
            next.push(row);
        }
        *rows = next;
        Ok(())
    })?;
    if changed {
        super::publication::publish_saved(journal_root, &path);
    }
    Ok(before)
}

/// Take the recording `origin` out of the rows its latest look doesn't list, in
/// every facet's detections of `day`. `listed` has the type and name of each
/// person and thing that look found. A row left with no recording goes, unless
/// its description is the owner's: then it is as one they added.
///
/// `looked_before` says whether an earlier look at it was saved. Detections
/// from that look may still be on their way, so this waits for them. Without
/// one there can be none, and a busy lock holds nothing up.
///
/// A file that can't be read whole is left as it is, since a write would drop
/// the lines that can't be read. Its error comes back after the other facets.
pub fn forget_segment_detections(
    journal_root: &Path,
    day: &str,
    origin: &str,
    listed: &[(&str, &str)],
    looked_before: bool,
) -> Result<(), FacetEntityWriteError> {
    // A detection may respell a listed name, and its row has that spelling.
    let listed: Vec<_> = listed
        .iter()
        .map(|(kind, name)| (*kind, normalize_resolution_query(name), entity_slug(name)))
        .collect();
    let ended = |row: &Value| {
        let (name, id) = (row_name_key(row), row.get("id").and_then(Value::as_str));
        row_origins(row).iter().any(|from| from == origin)
            && !listed.iter().any(|(kind, listed_name, slug)| {
                (*listed_name == name || id == Some(slug.as_str()))
                    && !types_apart(Some(kind), row_type(row))
            })
    };
    // A detection reads its look and files its rows under this lock. Once it is
    // held, the rows of an earlier look are all here or never will be.
    let _filed = looked_before
        .then(|| hold_facet_trust_lock(journal_root))
        .transpose()?;
    let mut result = Ok(());
    let mut holding = Vec::new();
    for facet_dir in super::list_facet_directories(journal_root)? {
        match read_detected_entities(journal_root, &facet_dir, day) {
            Ok(rows) if rows.iter().any(ended) => holding.push(facet_dir),
            Ok(_) => {}
            Err(error) => result = Err(error),
        }
    }
    if holding.is_empty() {
        return result;
    }
    let _trust = hold_facet_trust_lock(journal_root)?;
    for facet_dir in holding {
        let mode = DetectedEntityReadMode::Strict;
        let written = write_detected_entities(journal_root, &facet_dir, day, mode, |rows| {
            rows.retain_mut(|row| {
                if !ended(row) {
                    return true;
                }
                let mut left = row_origins(row);
                left.retain(|from| from != origin);
                if !left.is_empty() {
                    keep_origins(row, left);
                    return true;
                }
                let stays = described_by_owner(row);
                if let Some(row) = row.as_object_mut().filter(|_| stays) {
                    row.remove("segments");
                }
                stays
            });
            Ok(())
        });
        match written {
            Ok(path) => super::publication::publish_saved(journal_root, &path),
            Err(error) => result = Err(error),
        }
    }
    result
}

/// Take the recordings the owner removed out of every day of `facet_dir`'s
/// detections, as [`narrow_detections`] does: for a facet coming back from
/// the trash, which a recording's delete couldn't reach while it waited.
pub fn prune_removed_detections(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<usize, FacetEntityWriteError> {
    let dir = solstone_core_journal_io::contained_path(
        journal_root,
        &format!("facets/{facet_dir}/entities"),
    )
    .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(0);
    };
    let mut pruned = 0;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(day) = name
            .to_str()
            .and_then(|name| name.strip_suffix(".jsonl"))
            .filter(|day| day.len() == 8 && day.bytes().all(|byte| byte.is_ascii_digit()))
        else {
            continue;
        };
        let gone: std::collections::BTreeSet<String> =
            read_detected_entities(journal_root, facet_dir, day)?
                .iter()
                .flat_map(row_origins)
                .filter(|origin| segment_removed(journal_root, origin))
                .collect();
        if !gone.is_empty() {
            pruned += narrow_detections(journal_root, facet_dir, day, &gone)?.len();
        }
    }
    Ok(pruned)
}

/// One facet and day's detection rows naming any of `gone`, as they are.
pub fn detections_naming(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    gone: &std::collections::BTreeSet<String>,
) -> Result<Vec<Value>, FacetEntityWriteError> {
    Ok(read_detected_entities(journal_root, facet_dir, day)?
        .into_iter()
        .filter(|row| row_origins(row).iter().any(|origin| gone.contains(origin)))
        .collect())
}

/// Put back what [`narrow_detections`] took, for a recover: each kept row's
/// recordings join the row of the same name on the day, or the row comes
/// back whole when there is none that could be the same thing. What's on the day stands otherwise; an
/// empty description takes the kept one.
pub fn restore_detections(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    kept: &[Value],
) -> Result<(), FacetEntityWriteError> {
    if kept.is_empty() {
        return Ok(());
    }
    // Only the recordings in the journal now: a recover never brings back
    // what another delete took.
    let here = |origin: &String| !segment_removed(journal_root, origin);
    modify_detected_entities(journal_root, facet_dir, day, |rows| {
        for back in kept {
            let back_origins: Vec<String> = row_origins(back).into_iter().filter(here).collect();
            if back_origins.is_empty() {
                continue;
            }
            let key = row_name_key(back);
            let found = detected_row_for(rows.iter().enumerate(), row_type(back), |row| {
                row_name_key(row) == key
            })
            .and_then(|index| rows.get_mut(index));
            // A description comes back with the recording that wrote it; one
            // with no writer recorded, only when all its recordings do.
            let described_here = match back.get(DESCRIBED_BY).and_then(Value::as_str) {
                Some(by) => {
                    by == DESCRIBED_BY_OWNER || back_origins.iter().any(|origin| origin == by)
                }
                None => back_origins.len() == row_origins(back).len(),
            };
            let Some(row) = found else {
                let mut row = back.clone();
                let object = row.as_object_mut().expect("kept rows are objects");
                object.insert(
                    "segments".to_owned(),
                    Value::Array(back_origins.iter().cloned().map(Value::String).collect()),
                );
                if !described_here {
                    object.insert("description".to_owned(), Value::String(String::new()));
                    object.remove(DESCRIBED_BY);
                }
                rows.push(row);
                continue;
            };
            let mut origins: std::collections::BTreeSet<String> =
                row_origins(row).into_iter().collect();
            origins.extend(back_origins.iter().cloned());
            let object = row
                .as_object_mut()
                .expect("detected reader returns objects");
            object.insert(
                "segments".to_owned(),
                Value::Array(origins.into_iter().map(Value::String).collect()),
            );
            let blank = object
                .get("description")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty);
            if blank
                && described_here
                && let Some(description) = back.get("description")
            {
                object.insert("description".to_owned(), description.clone());
                match back.get(DESCRIBED_BY) {
                    Some(by) => object.insert(DESCRIBED_BY.to_owned(), by.clone()),
                    None => object.remove(DESCRIBED_BY),
                };
            }
        }
        Ok(())
    })
}

/// Save one detection, refusing a unified-normalized name duplicate. A place
/// isn't a duplicate of a person with its name, nor a person of a place.
pub fn save_detected_entity(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    entity_type: &str,
    name: &str,
    description: &str,
) -> Result<Value, FacetEntityWriteError> {
    let query = normalize_resolution_query(name);
    let entity = json!({"id": entity_slug(name), "type": entity_type, "name": name, "description": description});
    modify_detected_entities(journal_root, facet_dir, day, |rows| {
        if detected_row_for(rows.iter().enumerate(), Some(entity_type), |row| {
            row_name_key(row) == query
        })
        .is_some()
        {
            return Err(FacetEntityWriteError::EntityExists {
                name: name.to_owned(),
            });
        }
        rows.push(entity.clone());
        Ok(())
    })?;
    Ok(entity)
}

/// Update exactly one detection selected by raw display-name equality and, when
/// it's given, the type the name was detected with. A day that has the name as
/// both a person's and a place's refuses an update that doesn't say which.
pub fn update_detected_entity(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    entity_type: Option<&str>,
    name: &str,
    description: &str,
) -> Result<Value, FacetEntityWriteError> {
    let mut updated = None;
    modify_detected_entities(journal_root, facet_dir, day, |rows| {
        let named = |row: &Value| row.get("name").and_then(Value::as_str) == Some(name);
        let index = match entity_type {
            Some(_) => detected_row_for(rows.iter().enumerate(), entity_type, named),
            None => {
                let first = rows.iter().position(named);
                if first.is_some_and(|first| {
                    rows.iter()
                        .any(|row| named(row) && types_apart(row_type(row), row_type(&rows[first])))
                }) {
                    return Err(FacetEntityWriteError::DetectedTypeNeeded {
                        name: name.to_owned(),
                    });
                }
                first
            }
        };
        let row = index.and_then(|index| rows.get_mut(index)).ok_or_else(|| {
            FacetEntityWriteError::EntityNotFound {
                entity_id: name.to_owned(),
            }
        })?;
        let object = row.as_object_mut().expect("object rows");
        object.insert(
            "description".to_owned(),
            Value::String(description.to_owned()),
        );
        // The owner's words now: no recording's delete takes them.
        object.insert(
            DESCRIBED_BY.to_owned(),
            Value::String(DESCRIBED_BY_OWNER.to_owned()),
        );
        updated = Some(row.clone());
        Ok(())
    })?;
    Ok(updated.expect("update set result"))
}

fn modify_detected_entities<F>(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    modify: F,
) -> Result<(), FacetEntityWriteError>
where
    F: FnOnce(&mut Vec<Value>) -> Result<(), FacetEntityWriteError>,
{
    let mode = DetectedEntityReadMode::Tolerant;
    let path = write_detected_entities(journal_root, facet_dir, day, mode, modify)?;
    super::publication::publish_saved(journal_root, &path);
    Ok(())
}

fn write_detected_entities<F>(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    mode: DetectedEntityReadMode,
    modify: F,
) -> Result<std::path::PathBuf, FacetEntityWriteError>
where
    F: FnOnce(&mut Vec<Value>) -> Result<(), FacetEntityWriteError>,
{
    let _trust = hold_facet_trust_lock(journal_root)?;
    let mut rows = read_detected_entities_with_mode(journal_root, facet_dir, day, mode)?;
    modify(&mut rows)?;
    for row in &mut rows {
        let object = row
            .as_object_mut()
            .expect("detected reader returns objects");
        let name = object
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        object.insert("id".to_owned(), Value::String(entity_slug(name)));
    }
    rows.sort_by(|left, right| {
        left.get("type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .cmp(
                right
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            )
            .then_with(|| {
                left.get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .cmp(
                        right
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or_default(),
                    )
            })
    });
    let contents = rows
        .iter()
        .map(|row| serde_json::to_string(row).expect("value serializes") + "\n")
        .collect::<String>();
    let path = detected_path(journal_root, facet_dir, day)?;
    write_text(&path, &contents, AtomicWriteOptions { mode: Some(0o600) }).map_err(|error| {
        FacetEntityWriteError::FacetWrite(super::error::FacetWriteError::ContentWrite(error))
    })?;
    Ok(path)
}

pub(super) fn detected_path(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
) -> Result<std::path::PathBuf, FacetEntityWriteError> {
    contained_path(
        journal_root,
        &format!("facets/{facet_dir}/entities/{day}.jsonl"),
    )
    .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))
}

fn normalized_detection_segments(existing: Option<&Value>, segment: &str) -> Vec<String> {
    let mut segments = std::collections::BTreeSet::from([segment.to_owned()]);
    if let Some(items) = existing.and_then(Value::as_array) {
        for item in items {
            let value = item.as_str().or_else(|| {
                item.as_object()
                    .and_then(|object| object.get("segment"))
                    .and_then(Value::as_str)
            });
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                segments.insert(value.to_owned());
            }
        }
    }
    segments.into_iter().collect()
}
