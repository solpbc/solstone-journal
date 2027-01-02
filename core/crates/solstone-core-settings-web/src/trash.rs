// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The trash page: what waits in the trash, and recover, erase now and empty.

use solstone_core_convey_http::window_catalog::{strings, text};

use std::path::{Path, PathBuf};

use axum::body::Bytes;
use axum::response::Response;
use serde_json::{Value, json};
use solstone_core_import::trash_kinds::erased;
use solstone_core_removals::{Action, OperationId, Page, Surface, Unit};
use solstone_core_retention::tombstone::TOMBSTONE_NAME;
use solstone_core_trash::{Item, Kind, State, TrashError};

use crate::http::{invalid_config_value, json_response};

/// Everything in the trash, newest first, with the days the setting holds
/// for what is trashed from now on.
pub async fn list(locale: &'static str, journal_root: PathBuf) -> Response {
    match tokio::task::spawn_blocking(move || {
        let items = solstone_core_trash::list(&journal_root).map_err(|error| error.to_string())?;
        let unfinished =
            solstone_core_trash::unfinished(&journal_root).map_err(|error| error.to_string())?;
        let stopped =
            solstone_core_trash::stopped(&journal_root).map_err(|error| error.to_string())?;
        // The names in the journal now, read once for every entity row.
        let live_names = solstone_core_facets::entity_trash::LiveNames::default();
        let mut rows = Vec::new();
        let mut stretches: Vec<(String, Vec<&Item>)> = Vec::new();
        for item in &items {
            match &item.stretch {
                Some(stretch) => match stretches.iter_mut().find(|(id, _)| *id == stretch.id) {
                    Some((_, members)) => members.push(item),
                    None => {
                        // The stretch's row sits where its first item would.
                        rows.push(Row::Stretch(stretch.id.clone()));
                        stretches.push((stretch.id.clone(), vec![item]));
                    }
                },
                None => rows.push(Row::Item(item)),
            }
        }
        // A stretch part way through a step (moving in, back or out) is still
        // being finished, whatever of it already waits.
        let mut finishing: Vec<String> = solstone_core_trash::stretches_unfinished(&journal_root)
            .into_iter()
            .filter(|(_, owed)| *owed > 0)
            .map(|(stretch, _)| stretch.id)
            .collect();
        finishing.extend(
            stopped
                .iter()
                .filter_map(|item| item.stretch.as_ref().map(|stretch| stretch.id.clone())),
        );
        let shown: Vec<Value> = rows
            .into_iter()
            .filter_map(|row| match row {
                Row::Item(item) => Some(view(&journal_root, item, &items, &live_names)),
                Row::Stretch(id) => stretches
                    .iter()
                    .find(|(stretch, _)| *stretch == id)
                    .map(|(_, members)| stretch_view(&journal_root, members, &items, &finishing)),
            })
            .collect();
        // A stretch stopped part way through a step that no row above shows
        // (all of it recovering, or erasing) is one stopped row of its own.
        let shown_stretches: Vec<String> = stretches.iter().map(|(id, _)| id.clone()).collect();
        let mut stopped_stretches: Vec<(String, Vec<&Item>)> = Vec::new();
        let mut stopped_rows = Vec::new();
        for item in &stopped {
            match &item.stretch {
                None => stopped_rows.push(stopped_view(&journal_root, item, &items, &live_names)),
                Some(stretch) if shown_stretches.contains(&stretch.id) => {}
                Some(stretch) => match stopped_stretches
                    .iter_mut()
                    .find(|(id, _)| *id == stretch.id)
                {
                    Some((_, members)) => members.push(item),
                    None => stopped_stretches.push((stretch.id.clone(), vec![item])),
                },
            }
        }
        for (_, members) in &stopped_stretches {
            let mut row = stretch_view(&journal_root, members, &items, &finishing);
            if let (Value::Object(fields), Some(first)) = (&mut row, members.first()) {
                fields.insert("state".to_owned(), json!(stopped_state(first.state)));
                fields.remove("replaces");
            }
            stopped_rows.push(row);
        }
        Ok::<_, String>(json!({
            "erase_after_days": solstone_core_trash::erase_after_days(&journal_root),
            "backups": backups_view(&journal_root).ok(),
            "unfinished": unfinished,
            // What an erase can leave behind: a copy a restore set aside, which
            // it couldn't match, and what the trash can't read.
            "set_aside": set_aside_here(&journal_root),
            "unread": solstone_core_trash::unread_items(&journal_root).unwrap_or(0),
            "items": shown,
            "stopped": stopped_rows,
        }))
    })
    .await
    {
        Ok(Ok(payload)) => json_response(payload),
        Ok(Err(detail)) => unreadable(locale, detail),
        Err(error) => unreadable(locale, error.to_string()),
    }
}

fn set_aside_here(journal_root: &Path) -> usize {
    solstone_core_retention::restore_intent::set_aside_here(journal_root)
        .inspect_err(|error| log::warn!("what a restore set aside: {error}"))
        .map_or(0, |files| files.len())
}

/// A row of the trash page: one item, or a stretch of time, which is one thing
/// to the owner however many items it moved.
enum Row<'a> {
    Item(&'a Item),
    Stretch(String),
}

/// A stretch of time as the page shows it: its bounds and the kinds of
/// recording it holds, from what of it waits now, never what they held; the
/// items it is, which the page sends back to recover or erase it whole; the
/// imports it took whole; whether recovering it would replace something that
/// arrived since; `blocked`, an import outside it, waiting in the trash, that
/// it needs back first; and `finishing`, a stop left it part way and the
/// journal is still finishing it.
fn stretch_view(
    journal_root: &Path,
    members: &[&Item],
    listed: &[Item],
    finishing: &[String],
) -> Value {
    let Some(first) = members.first() else {
        return Value::Null;
    };
    let parts: Vec<&solstone_core_trash::Stretch> = members
        .iter()
        .filter_map(|item| item.stretch.as_ref())
        .collect();
    let id = parts.first().map(|stretch| stretch.id.clone());
    let from = parts
        .iter()
        .map(|part| part.from.as_str())
        .filter(|at| !at.is_empty())
        .min();
    let to = parts.iter().map(|part| part.to.as_str()).max();
    let kinds: std::collections::BTreeSet<&str> = parts
        .iter()
        .flat_map(|part| part.kinds.iter().map(String::as_str))
        .collect();
    let erase_at = members
        .iter()
        .map(|item| item.erase_at.as_str())
        .max()
        .unwrap_or(first.erase_at.as_str());
    let imports: Vec<Value> = members
        .iter()
        .filter_map(|item| match &item.unit {
            Unit::Import { source, id } => Some(json!({
                "id": id,
                "source": source,
                "label": item.label,
                "kept": kept_files(journal_root, item, id),
            })),
            _ => None,
        })
        .collect();
    json!({
        "id": id,
        "kind": "stretch",
        "from": from,
        "to": to,
        "kinds": kinds,
        "ids": members.iter().map(|item| item.id.clone()).collect::<Vec<_>>(),
        "trashed_at": first.trashed_at,
        "erase_at": erase_at,
        "bytes": members.iter().map(|item| item.bytes).sum::<u64>(),
        "surface": first.surface,
        "imports": imports,
        "replaces": members.iter().any(|item| replaces(journal_root, item)),
        "blocked": stretch_blocked(members, listed),
        "finishing": id.as_ref().is_some_and(|id| finishing.contains(id)),
    })
}

/// How many files an import in the trash kept from what the owner gave it:
/// its record's files, not the record itself.
fn kept_files(journal_root: &Path, item: &Item, id: &str) -> usize {
    let Ok(dir) = solstone_core_trash::held_file(journal_root, &item.id, &format!("imports/{id}"))
    else {
        return 0;
    };
    std::fs::read_dir(dir).map_or(0, |entries| {
        entries
            .flatten()
            .filter(|entry| entry.path().is_file())
            .filter(|entry| {
                entry.file_name().to_str().is_some_and(|name| {
                    !name.starts_with('.') && !name.ends_with(".json") && !name.ends_with(".jsonl")
                })
            })
            .count()
    })
}

/// An import outside the stretch, waiting in the trash, that one of its
/// segments needs back first: recovering the stretch waits for it, so no part
/// of it comes back alone.
fn stretch_blocked(members: &[&Item], listed: &[Item]) -> Option<Value> {
    let inside: std::collections::BTreeSet<&str> =
        members.iter().map(|item| item.id.as_str()).collect();
    members.iter().find_map(|item| {
        item.needs.iter().find_map(|need| {
            let holder = listed.iter().find(|other| {
                !inside.contains(other.id.as_str()) && other.paths.iter().any(|path| path == need)
            })?;
            let id = need.strip_prefix("imports/")?;
            Some(json!({"id": id, "label": holder.label, "item": holder.id}))
        })
    })
}

fn unreadable(locale: &str, detail: String) -> Response {
    crate::storage::read_failed(
        "trash_unreadable",
        text(
            locale,
            "journal.window.settings.removal.response.unreadable",
        ),
        detail,
    )
}

/// One item as the page shows it: what it is, never what it holds. `listed` is
/// everything in the trash, read once for the page.
fn view(
    journal_root: &Path,
    item: &Item,
    listed: &[Item],
    live_names: &solstone_core_facets::entity_trash::LiveNames,
) -> Value {
    let place = item
        .paths
        .first()
        .and_then(|path| solstone_core_retention::layout::parse_segment_rel(path));
    let (kind, day, stream, segment) = match (&item.unit, &place) {
        (Unit::Memory { day, segment }, place) => (
            "memory",
            day.clone(),
            place.as_ref().map(|(_, stream, _)| stream.clone()),
            segment.clone(),
        ),
        (
            Unit::Segment {
                day,
                stream,
                segment,
            },
            _,
        ) => (
            "segment",
            day.clone(),
            Some(stream.clone()),
            segment.clone(),
        ),
        (Unit::Import { source, id }, _)
            if source == solstone_core_import::merged_zip_trash::MERGED_ZIP =>
        {
            return merged_zip_view(journal_root, item, id);
        }
        (Unit::Import { source, id }, _) => {
            return import_view(journal_root, item, source, id, listed);
        }
        (Unit::Workout { source, day, .. }, _) => {
            return workout_view(journal_root, item, source, day.as_deref());
        }
        (Unit::Entity, _) => return entity_view(journal_root, item, live_names),
        (Unit::Facet, _) => return facet_view(journal_root, item),
        (Unit::FacetFile, _) => return facet_file_view(journal_root, item),
        (Unit::Speakers, _) => return speakers_view(item),
        (
            Unit::Originals {
                day,
                stream,
                segment,
                ..
            },
            _,
        ) => return originals_view(journal_root, item, day, stream, segment),
        (
            Unit::QuarantinedIngest {
                day, segment, file, ..
            },
            _,
        ) => return quarantined_ingest_view(journal_root, item, day, segment, file),
        (Unit::Bundle { .. }, _) => {
            let mut fields = common(item, "bundle");
            fields.insert("label".to_owned(), json!(item.label));
            return Value::Object(fields);
        }
        _ => ("other", String::new(), None, String::new()),
    };
    let mut shown = json!({
        "id": item.id,
        "kind": kind,
        "day": day,
        "stream": stream,
        "segment": segment,
        "trashed_at": item.trashed_at,
        "erase_at": item.erase_at,
        "bytes": item.bytes,
        "surface": item.surface,
        "replaces": replaces(journal_root, item),
    });
    if let Some(import) = needed_import(journal_root, item, listed) {
        shown["import"] = import;
    }
    shown
}

fn quarantined_ingest_view(
    journal_root: &Path,
    item: &Item,
    day: &str,
    segment: &str,
    file: &str,
) -> Value {
    json!({
        "id": item.id,
        "kind": "quarantined_ingest",
        "day": day,
        "stream": Value::Null,
        "segment": segment,
        "file": file,
        "trashed_at": item.trashed_at,
        "erase_at": item.erase_at,
        "bytes": item.bytes,
        "surface": item.surface,
        "replaces": replaces(journal_root, item),
    })
}

/// The ZIP uploaded for a journal merge: its name and the day it came in. The
/// import it was merged by is still in the journal.
fn merged_zip_view(journal_root: &Path, item: &Item, id: &str) -> Value {
    let mut fields = common(item, "merged_zip");
    fields.insert("label".to_owned(), json!(item.label));
    fields.insert("imported_day".to_owned(), json!(id.get(..8)));
    fields.insert("replaces".to_owned(), json!(replaces(journal_root, item)));
    Value::Object(fields)
}

/// The import a segment needs to come back, and where it stands: `live` in
/// the journal, `trashed` waiting in the trash (recover it first), or `gone`.
fn needed_import(journal_root: &Path, item: &Item, listed: &[Item]) -> Option<Value> {
    let record = item
        .needs
        .iter()
        .find(|need| need.starts_with("imports/"))?;
    let id = record.strip_prefix("imports/")?;
    let holder = listed
        .iter()
        .find(|other| other.id != item.id && other.paths.iter().any(|path| path == record))
        .cloned();
    let (state, label) = match holder {
        Some(holder) => ("trashed", holder.label),
        None if journal_root.join(record).is_dir() => (
            "live",
            solstone_core_import::import_trash::import_label(journal_root, id),
        ),
        None => ("gone", None),
    };
    Some(json!({"id": id, "label": label, "state": state}))
}

/// An item stopped part way: what it is, and which way it was going.
fn stopped_view(
    journal_root: &Path,
    item: &Item,
    listed: &[Item],
    live_names: &solstone_core_facets::entity_trash::LiveNames,
) -> Value {
    let mut shown = view(journal_root, item, listed, live_names);
    if let Value::Object(fields) = &mut shown {
        fields.insert("state".to_owned(), json!(stopped_state(item.state)));
        fields.remove("replaces");
    }
    shown
}

fn stopped_state(state: solstone_core_trash::State) -> &'static str {
    match state {
        solstone_core_trash::State::Detaching => "detaching",
        solstone_core_trash::State::Attaching => "attaching",
        solstone_core_trash::State::Erasing => "erasing",
        solstone_core_trash::State::Trashed => "trashed",
    }
}

/// The fields every row carries.
fn common(item: &Item, kind: &str) -> serde_json::Map<String, Value> {
    let mut fields = serde_json::Map::new();
    fields.insert("id".to_owned(), json!(item.id));
    fields.insert("kind".to_owned(), json!(kind));
    fields.insert("trashed_at".to_owned(), json!(item.trashed_at));
    fields.insert("erase_at".to_owned(), json!(item.erase_at));
    fields.insert("bytes".to_owned(), json!(item.bytes));
    fields.insert("surface".to_owned(), json!(item.surface));
    fields
}

/// Originals released from a segment that stays, as the page shows them: the
/// segment, what was released (`audio`, `screen`, `document`), and where the
/// segment stands, since a recover needs it back as itself.
fn originals_view(
    journal_root: &Path,
    item: &Item,
    day: &str,
    stream: &str,
    segment: &str,
) -> Value {
    use solstone_core_retention::original_trash;
    let mut fields = common(item, "originals");
    fields.insert("day".to_owned(), json!(day));
    fields.insert("stream".to_owned(), json!(stream));
    fields.insert("segment".to_owned(), json!(segment));
    fields.insert(
        "modalities".to_owned(),
        json!(original_trash::modalities(&item.paths)),
    );
    fields.insert(
        "segment_state".to_owned(),
        json!(original_trash::segment_state(journal_root, item).tag()),
    );
    Value::Object(fields)
}

/// A person or topic as the page shows it: its name, its type, how many
/// facets it was in, whether another of its name is in the journal now,
/// which recovering puts it back beside, and whether it was hidden.
fn entity_view(
    journal_root: &Path,
    item: &Item,
    live_names: &solstone_core_facets::entity_trash::LiveNames,
) -> Value {
    let facts = solstone_core_facets::entity_trash::trash_view(journal_root, item, live_names);
    let mut fields = common(item, "entity");
    fields.insert("label".to_owned(), json!(item.label));
    fields.insert("entity_type".to_owned(), json!(facts.entity_type));
    fields.insert("facets".to_owned(), json!(facts.facets));
    fields.insert("same_name".to_owned(), json!(facts.same_name));
    fields.insert("hidden".to_owned(), json!(facts.hidden));
    Value::Object(fields)
}

/// A facet as the page shows it: its title, its folder name, and whether a
/// facet of that name is in the journal now, which recovering replaces.
fn facet_view(journal_root: &Path, item: &Item) -> Value {
    let name = item
        .paths
        .first()
        .and_then(|path| path.strip_prefix("facets/"))
        .unwrap_or_default();
    let mut fields = common(item, "facet");
    fields.insert("label".to_owned(), json!(item.label));
    fields.insert("name".to_owned(), json!(name));
    fields.insert(
        "replaces".to_owned(),
        json!(
            !name.is_empty()
                && solstone_core_facets::facet_declaration_file(
                    &journal_root.join("facets").join(name)
                )
                .is_file()
        ),
    );
    Value::Object(fields)
}

/// What a facet merge dropped: the facet it was merged into, from the item's
/// own manifest (a leftover the doctor kept has none), and how many files it
/// holds.
fn facet_file_view(journal_root: &Path, item: &Item) -> Value {
    let folder = item.paths.first().map(String::as_str).unwrap_or_default();
    let held = |rel: &str| {
        solstone_core_trash::held_file(journal_root, &item.id, &format!("{folder}/{rel}")).ok()
    };
    let manifest = held("manifest.json")
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let (state, title) = match manifest
        .as_ref()
        .and_then(|manifest| manifest.get("dest_id"))
        .and_then(Value::as_str)
    {
        None => ("none", None),
        Some(id) => dest_of(journal_root, id),
    };
    let files = held("files").map_or(0, |dir| count_files(&dir));
    let mut fields = common(item, "facet_file");
    fields.insert(
        "dest".to_owned(),
        manifest
            .as_ref()
            .and_then(|manifest| manifest.get("dest_name"))
            .cloned()
            .unwrap_or(Value::Null),
    );
    fields.insert("dest_state".to_owned(), json!(state));
    fields.insert("dest_title".to_owned(), json!(title));
    fields.insert("files".to_owned(), json!(files));
    Value::Object(fields)
}

/// Where the facet a merge's files belong to is now, by its id: in the
/// journal (with its title), waiting in the trash (with the item's label), or
/// gone.
fn dest_of(journal_root: &Path, id: &str) -> (&'static str, Option<String>) {
    let read = |path: &Path| {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
    };
    let is_it = |facet: &Value| facet.get("id").and_then(Value::as_str) == Some(id);
    if let Ok(entries) = std::fs::read_dir(journal_root.join("facets")) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if let Some(facet) = read(&solstone_core_facets::facet_declaration_file(&entry.path()))
                && is_it(&facet)
            {
                let title = facet
                    .get("title")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| Some(entry.file_name().to_string_lossy().into_owned()));
                return ("live", title);
            }
        }
    }
    for waiting in solstone_core_trash::list(journal_root).unwrap_or_default() {
        if waiting.unit != Unit::Facet {
            continue;
        }
        let Some(folder) = waiting.paths.first() else {
            continue;
        };
        let held = solstone_core_trash::held_file(journal_root, &waiting.id, folder);
        if held
            .ok()
            .and_then(|path| read(&solstone_core_facets::facet_declaration_file(&path)))
            .is_some_and(|facet| is_it(&facet))
        {
            return ("trashed", waiting.label.clone());
        }
    }
    ("gone", None)
}

fn count_files(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |entries| {
        entries
            .flatten()
            .map(|entry| match entry.file_type() {
                Ok(kind) if kind.is_dir() => count_files(&entry.path()),
                Ok(_) => 1,
                Err(_) => 0,
            })
            .sum()
    })
}

/// The speakers wipe: how many files it took.
fn speakers_view(item: &Item) -> Value {
    let mut fields = common(item, "speakers");
    fields.insert("files".to_owned(), json!(item.paths.len()));
    Value::Object(fields)
}

/// A workout as the page shows it: its day and the time it began, from where
/// its tiles were, never what they hold.
fn workout_view(journal_root: &Path, item: &Item, source: &str, day: Option<&str>) -> Value {
    let start = solstone_core_import::body_trash::workout_start(&item.paths);
    let clock = start.as_ref().map(|(_, clock)| clock.as_str());
    json!({
        "id": item.id,
        "kind": "workout",
        "source": source,
        "day": day.or(start.as_ref().map(|(day, _)| day.as_str())),
        "start": clock.and_then(|clock| Some(format!("{}:{}", clock.get(..2)?, clock.get(2..4)?))),
        "trashed_at": item.trashed_at,
        "erase_at": item.erase_at,
        "bytes": item.bytes,
        "surface": item.surface,
        "replaces": replaces(journal_root, item),
    })
}

/// An import as the page shows it: its source, its import, and how much of
/// the journal it took with it.
fn import_view(journal_root: &Path, item: &Item, source: &str, id: &str, listed: &[Item]) -> Value {
    let record = format!("imports/{id}");
    let segments: Vec<(String, String, String)> = item
        .paths
        .iter()
        .filter_map(|path| solstone_core_retention::layout::parse_segment_rel(path))
        .collect();
    // A body import's rows split out of a window it shared count toward its days.
    let split_days: Vec<String> = item
        .paths
        .iter()
        .filter_map(|path| solstone_core_import::body_trash::split_of(path))
        .filter_map(|(window, _)| window.split('/').nth(1).map(str::to_owned))
        .collect();
    let days: std::collections::BTreeSet<&str> = segments
        .iter()
        .map(|(day, _, _)| day.as_str())
        .chain(split_days.iter().map(String::as_str))
        .collect();
    json!({
        "id": item.id,
        "kind": "import",
        "source": source,
        "import_id": id,
        "label": item.label,
        "imported_day": id.get(..8),
        "segments": segments.len(),
        "days": [days.first(), days.last()],
        "trashed_at": item.trashed_at,
        "erase_at": item.erase_at,
        "bytes": item.bytes,
        "surface": item.surface,
        "replaces": replaces(journal_root, item),
        // Its segments deleted earlier, still in the trash: erasing it erases them.
        "takes": listed
            .iter()
            .filter(|other| other.id != item.id && other.needs.contains(&record))
            .count(),
    })
}

/// Whether something other than the item's own tombstone now sits where the
/// item was, so recovering it would replace that.
fn replaces(journal_root: &Path, item: &Item) -> bool {
    item.paths.iter().any(|path| {
        // Rows a body import split out of a window it shared: back if the
        // window holds any of them again.
        if solstone_core_import::body_trash::split_of(path).is_some() {
            return solstone_core_import::body_trash::split_returned(journal_root, &item.id, path);
        }
        let place = journal_root.join(path);
        match std::fs::read_dir(&place) {
            Ok(entries) => entries
                .flatten()
                .any(|entry| entry.file_name() != TOMBSTONE_NAME),
            Err(_) => std::fs::symlink_metadata(&place).is_ok_and(|meta| !meta.is_dir()),
        }
    })
}

/// Whether this journal can also remove what the trash erases from its
/// backups, and where that stands: backup set up (on, paused or unreachable),
/// the owner's setting, and the backup half's state.
/// `Err` when the journal's settings can't be read: the confirm then says it
/// couldn't check, rather than reading that as "not set up".
pub fn backups_view(journal_root: &Path) -> Result<Value, String> {
    let set_up = solstone_core_trash::backup_erase::backups_on_checked(journal_root)
        .map_err(|error| error.to_string())?;
    let setting = solstone_core_trash::erase_from_backups_checked(journal_root)
        .map_err(|error| error.to_string())?;
    let status = solstone_core_offload::backup_erase::status(journal_root);
    Ok(json!({
        "set_up": set_up,
        // Where the backup half can't run here, the choice isn't offered.
        "available": set_up && solstone_core_backup_runtime::erase_paths::helper_installed(),
        "paused": set_up && solstone_core_backup_runtime::backup_paused(journal_root),
        "setting": setting,
        "state": status.state,
        "reason": status.reason,
        "error_code": status.error_code,
        "error_text": status.error_text,
        "pending": status.pending,
        "staying": status.staying,
        "partly": status.partly,
        "keeps": status.keeps,
        "next_try": status.next_try,
        "operated": solstone_core_backup::get_backup_config(journal_root)
            .ok()
            .and_then(|config| config.get("mode").and_then(Value::as_str).map(|mode| mode == "operated"))
            .unwrap_or(false),
    }))
}

/// Backup's state for the choice in an erase-now confirm, on every page, and how
/// many days the trash keeps what a delete confirm moves there.
pub async fn backups(locale: &'static str, journal_root: PathBuf) -> Response {
    match tokio::task::spawn_blocking(move || {
        let mut view = backups_view(&journal_root)?;
        view["erase_after_days"] = json!(solstone_core_trash::erase_after_days(&journal_root));
        Ok::<_, String>(view)
    })
    .await
    {
        Ok(Ok(view)) => json_response(view),
        Ok(Err(error)) => unreadable(locale, error),
        Err(error) => unreadable(locale, error.to_string()),
    }
}

// A large review can name over 2 MiB of item ids in one confirmation.
pub(crate) const SELECTION_LIMIT: usize = 8 * 1024 * 1024;

/// What a trash act was asked to do.
#[derive(serde::Deserialize)]
struct Selection {
    /// Missing isn't empty: only an empty trash asks which ([`empty`]), and to
    /// it a list that names nothing means nothing.
    #[serde(default, deserialize_with = "named")]
    ids: Option<Vec<String>>,
    /// Also remove what this erases from the backups. Only an owner's tick
    /// sets it; missing means no.
    #[serde(default)]
    backups: bool,
    /// The page a recover came from, when not the trash page: the receipt on
    /// the transcripts, agents, import, body or entities page.
    #[serde(default)]
    page: Option<String>,
}

/// A list that is there: `null` isn't one, and stays unreadable.
fn named<'de, D: serde::Deserializer<'de>>(ids: D) -> Result<Option<Vec<String>>, D::Error> {
    serde::Deserialize::deserialize(ids).map(Some)
}

fn parse(body: &Bytes) -> Option<Selection> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Some(Selection {
            ids: None,
            page: None,
            backups: false,
        });
    }
    serde_json::from_slice(body).ok()
}

fn unreadable_selection(locale: &str) -> Response {
    invalid_config_value(
        locale,
        text(
            locale,
            "journal.window.settings.removal.detail.the.selection.couldn.t.be.read",
        ),
    )
}

fn page_surface(page: Option<&str>) -> Surface {
    let page = match page {
        Some("transcripts") => Page::Transcripts,
        Some("agents") => Page::Agents,
        Some("import") => Page::Import,
        Some("body") => Page::Body,
        Some("entities") => Page::Entities,
        Some("health") => Page::Health,
        _ => Page::Settings,
    };
    Surface::Web { page }
}

/// Put each selected item back where it was, all under one operation. One that
/// would take the place of what another of them just put back stays in the
/// trash, still the owner's to recover on its own.
pub async fn recover(locale: &'static str, journal_root: PathBuf, body: Bytes) -> Response {
    solstone_core_import_sources::daylio::ensure_daylio_recomposer_registered();
    let Some(selection) = parse(&body) else {
        return unreadable_selection(locale);
    };
    let surface = page_surface(selection.page.as_deref());
    let ids = selection.ids.unwrap_or_default();
    // The places this request has put things back in, and the ones something
    // stopped on its way back will take on the next sweep, by item.
    let mut filled = std::collections::BTreeSet::new();
    let mut coming: Option<Vec<Returning>> = None;
    run(locale, journal_root, move |root, operation| {
        act_on_ids(locale, recover_order(root, ids), |id, _| {
            solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
                // Worked out before anything moves: a merge's record goes with it.
                let going: Vec<_> = items_of(root, id)?
                    .into_iter()
                    .map(|item| {
                        let places = lands_on(root, &item);
                        (item, places)
                    })
                    .collect();
                // Read again for the next one after a stop here, or when it couldn't
                // be read: what may be coming back isn't taken for nothing.
                let mut returning = match coming.take() {
                    Some(returning) => returning,
                    None => coming_back(root, kinds)?,
                };
                let refused = |code: &str| TrashError::Held(json!({"code": code}).to_string());
                if returning.iter().any(|stopped| stopped.holds_up(&going)) {
                    coming = Some(returning);
                    return Err(refused("busy"));
                }
                if going
                    .iter()
                    .any(|(item, places)| takes_a_place(root, kinds, item, places, &filled))
                {
                    coming = Some(returning);
                    return Err(refused(SAME_PLACE));
                }
                let recovered = match stretch_of(root, id) {
                    // A stretch comes back whole, as one act, or not at all.
                    Some(stretch) => solstone_core_trash::recover_stretch(
                        root,
                        kinds,
                        &stretch,
                        Action::Recover,
                        surface,
                        operation,
                    )
                    .map(|items| items.into_iter().map(|item| item.id).collect()),
                    None => solstone_core_trash::attach_in(
                        root,
                        kinds,
                        id,
                        Action::Recover,
                        surface,
                        operation,
                    )
                    .map(|_| vec![id.to_owned()]),
                };
                for (item, places) in going {
                    if matches!(solstone_core_trash::item(root, &item.id), Ok(None)) {
                        filled.extend(places);
                    }
                }
                if let Ok(back) = &recovered {
                    returning.retain(|stopped| !back.contains(&stopped.item.id));
                    coming = Some(returning);
                }
                recovered
            })
        })
    })
    .await
}

/// Why one of several recovered together stays: it would take the place of one
/// of the others, which is back. A code the page has no words of its own for,
/// because the row then says what recovering it replaces.
const SAME_PLACE: &str = "same_place";

/// Where recovering `item` puts it: where it was, but for what a facet merge
/// left out, which goes into the facet itself.
fn lands_on(journal_root: &Path, item: &Item) -> Vec<String> {
    if item.unit == Unit::FacetFile {
        let files = solstone_core_facets::facet_trash::FacetDrops::lands_on(journal_root, item);
        if !files.is_empty() {
            return files;
        }
    }
    item.paths.clone()
}

/// Something a stopped recover will still bring back, on the next sweep.
struct Returning {
    item: Item,
    /// Where recovering it puts it, and which of those it has still to land on.
    places: Vec<String>,
    owed: Vec<String>,
}

/// What stopped on its way back. A place it got to that is empty again, like a
/// person's who was deleted again, isn't owed: it won't land there a second
/// time. Rows split out of a shared window aren't back until they are merged.
fn coming_back(journal_root: &Path, kinds: &[&dyn Kind]) -> Result<Vec<Returning>, TrashError> {
    let left_again = |item: &Item, place: &String| {
        let landed = || {
            let held = solstone_core_trash::held_file(journal_root, &item.id, place);
            let held = held.map(std::fs::symlink_metadata);
            matches!(held, Ok(Err(error)) if error.kind() == std::io::ErrorKind::NotFound)
        };
        item.paths.contains(place)
            && solstone_core_import::body_trash::split_of(place).is_none()
            && landed()
            && kinds
                .iter()
                .find(|kind| kind.handles(&item.unit))
                .is_some_and(|kind| !kind.present(journal_root, place))
    };
    Ok(solstone_core_trash::coming_back(journal_root)?
        .into_iter()
        .map(|item| {
            let places = lands_on(journal_root, &item);
            let mut owed = places.clone();
            owed.retain(|place| !left_again(&item, place));
            Returning { item, places, owed }
        })
        .collect())
}

impl Returning {
    /// Whether this would take what recovering `going` brings back. The next
    /// sweep lands it over whatever is there by then, so this holds with nothing
    /// there now, and for an original too, which would be inside what goes.
    ///
    /// Not when `going` brings back anything this waits for, which it could then
    /// never do: a home of one of its places, like the facet a person's link
    /// goes into, what its record names as shared, or the person it already put
    /// back, whom the rest of a person's recovery reads. An item already on its
    /// way back is finished whatever is asked.
    fn holds_up(&self, going: &[(Item, Vec<String>)]) -> bool {
        fn window(path: &str) -> Option<&str> {
            solstone_core_import::body_trash::split_of(path).map(|(window, _)| window)
        }
        let asked = || {
            going
                .iter()
                .filter(|(item, _)| item.state == State::Trashed)
                .flat_map(|(_, places)| places)
        };
        let person = self.item.unit == Unit::Entity;
        let waited_for = asked().any(|path| {
            self.item.refs.iter().any(|other| within(other, path))
                || self.places.iter().any(|there| {
                    within(there, path) && (path != there || person && !self.owed.contains(there))
                })
        });
        !waited_for
            && asked().any(|path| {
                self.owed.iter().any(|there| {
                    within(path, there)
                        // Two imports' rows land in the one window they share.
                        || window(path).is_some() && window(path) == window(there)
                })
            })
    }
}

/// Whether recovering `item` would put it over something in `filled`, by where
/// it would really land: a path with no home to come back to, or with nothing
/// there, takes no place.
fn takes_a_place(
    journal_root: &Path,
    kinds: &[&dyn Kind],
    item: &Item,
    places: &[String],
    filled: &std::collections::BTreeSet<String>,
) -> bool {
    use solstone_core_import::body_trash;
    // One already on its way back is finished whatever is asked. An original
    // never replaces another file at its name, and says so in its own words.
    if filled.is_empty()
        || item.state != State::Trashed
        || matches!(item.unit, Unit::Originals { .. })
    {
        return false;
    }
    let Some(kind) = kinds.iter().find(|kind| kind.handles(&item.unit)) else {
        return false;
    };
    places.iter().any(|path| {
        // Rows split out of a shared window land on that window's rows.
        if let Some((window, _)) = body_trash::split_of(path) {
            return body_trash::split_overwrites(journal_root, &item.id, path, |run| {
                filled.contains(window)
                    || run.is_some_and(|run| filled.contains(&body_trash::split_file(window, run)))
            });
        }
        filled
            .iter()
            .any(|there| within(path, there) || within(there, path))
            && if item.paths.contains(path) {
                kind.returns(journal_root, item, path) && kind.present(journal_root, path)
            } else {
                std::fs::symlink_metadata(journal_root.join(path)).is_ok()
            }
    })
}

/// Whether `path` is `folder`, or inside it.
fn within(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The items an id stands for: every item of its stretch, or the one it names.
fn items_of(journal_root: &Path, id: &str) -> Result<Vec<Item>, TrashError> {
    match stretch_of(journal_root, id) {
        Some(stretch) => solstone_core_trash::stretch_members(journal_root, &stretch),
        None => solstone_core_trash::item(journal_root, id).map(|item| item.into_iter().collect()),
    }
}

/// The stretch an id stands for: the stretch of the item it names, or the
/// stretch's own id, as its row gives it.
fn stretch_of(journal_root: &Path, id: &str) -> Option<String> {
    match solstone_core_trash::item(journal_root, id) {
        Ok(Some(item)) => item.stretch.map(|stretch| stretch.id),
        Ok(None) => solstone_core_trash::stretch_members(journal_root, id)
            .ok()
            .filter(|members| !members.is_empty())
            .map(|_| id.to_owned()),
        Err(_) => None,
    }
}

/// A set recovered together puts homes back before what waits on them: a
/// facet before the people linked in it and a merge's files, and recordings,
/// imports and people before the voice data a wipe took from them. Otherwise
/// in the order given.
fn recover_order(journal_root: &Path, ids: Vec<String>) -> Vec<String> {
    let rank = |id: &String| match solstone_core_trash::item(journal_root, id) {
        Ok(Some(item)) => match item.unit {
            Unit::Facet => 0,
            Unit::Entity => 2,
            Unit::FacetFile => 3,
            Unit::Speakers => 4,
            // After the recording they were released from, which can wait
            // on its import.
            Unit::Originals { .. } => 3,
            // After the import whose upload it needs.
            Unit::Segment { .. } if !item.needs.is_empty() => 2,
            // After its import, whose folder it goes back into.
            Unit::Import { source, .. }
                if source == solstone_core_import::merged_zip_trash::MERGED_ZIP =>
            {
                2
            }
            _ => 1,
        },
        _ => 1,
    };
    let mut ranked: Vec<(usize, String)> = ids.into_iter().map(|id| (rank(&id), id)).collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, id)| id).collect()
}

/// Erase each selected item now, all under one operation.
pub async fn erase(locale: &'static str, journal_root: PathBuf, body: Bytes) -> Response {
    solstone_core_import_sources::daylio::ensure_daylio_recomposer_registered();
    let Some(selection) = parse(&body) else {
        return unreadable_selection(locale);
    };
    erase_selected(
        locale,
        journal_root,
        selection.ids.unwrap_or_default(),
        Action::Erase,
        selection.backups,
    )
    .await
}

/// What erasing the selected items now does with originals of theirs that wait
/// in the trash on their own, for its confirmation. One that has left the trash
/// since isn't erased, and says nothing. Reads only.
pub async fn originals(locale: &'static str, journal_root: PathBuf, body: Bytes) -> Response {
    let Some(ids) = parse(&body).and_then(|selection| selection.ids) else {
        return unreadable_selection(locale);
    };
    match tokio::task::spawn_blocking(move || {
        let mut erasing = Vec::new();
        for id in &ids {
            let items = items_of(&journal_root, id)?;
            erasing.extend(items.into_iter().map(|item| item.id));
        }
        solstone_core_trash::originals_within(&journal_root, &erasing, || Ok(Vec::new()))
    })
    .await
    {
        Ok(Ok(originals)) => json_response(json!(originals)),
        Ok(Err(error)) => unreadable(locale, error.cause()),
        Err(error) => unreadable(locale, error.to_string()),
    }
}

/// Erase one row: a stretch whole, as one act, or one item.
fn erase_one(
    root: &Path,
    id: &str,
    action: Action,
    operation: &OperationId,
    backups: bool,
    batch: &solstone_core_trash::EraseBatch<'_>,
    erased_ids: &mut Vec<String>,
) -> Result<Vec<String>, TrashError> {
    solstone_core_import_sources::daylio::ensure_daylio_recomposer_registered();
    solstone_core_import::trash_kinds::with_kinds(root, |kinds| match stretch_of(root, id) {
        Some(stretch) => {
            match solstone_core_trash::erase_stretch_with(
                root,
                kinds,
                &stretch,
                action,
                page_surface(None),
                operation,
                backups,
            ) {
                Ok(items) => Ok(items.into_iter().map(|item| item.id).collect()),
                // Erased already with the rest of it, under this act.
                Err(TrashError::NotInTrash) => Ok(vec![id.to_owned()]),
                Err(error) => Err(error),
            }
        }
        None => {
            let result = batch.erase(kinds, id);
            // A missing item or a deferred erase can count as done, but neither
            // proves this act erased it. The history view only covers recent rows.
            if result.is_ok() {
                erased_ids.push(id.to_owned());
            }
            erased(root, id, result).map(|()| vec![id.to_owned()])
        }
    })
}

/// Erased together, what needs another item goes first: erasing an import
/// erases its segments waiting in the trash, so each still answers as itself.
fn erase_order(journal_root: &Path, ids: Vec<String>) -> Vec<String> {
    let needs = |id: &String| {
        solstone_core_trash::item(journal_root, id)
            .ok()
            .flatten()
            .is_some_and(|item| !item.needs.is_empty())
    };
    let (first, rest): (Vec<String>, Vec<String>) = ids.into_iter().partition(needs);
    first.into_iter().chain(rest).collect()
}

/// Empty the trash: erase the items the owner confirmed, by id. A body with no
/// `ids` at all is how a page from before the confirmation named them asks, and
/// takes everything there is; nothing can tie that request to what its owner
/// saw, so something trashed since goes too. An empty list is never that: it
/// erases nothing.
pub async fn empty(locale: &'static str, journal_root: PathBuf, body: Bytes) -> Response {
    let Some(selection) = parse(&body) else {
        return unreadable_selection(locale);
    };
    let backups = selection.backups;
    let confirmed = match selection.ids {
        Some(ids) => ids,
        None => match tokio::task::spawn_blocking({
            let root = journal_root.clone();
            move || solstone_core_trash::list(&root)
        })
        .await
        {
            Ok(Ok(items)) => items.into_iter().map(|item| item.id).collect(),
            Ok(Err(error)) => return unreadable(locale, error.to_string()),
            Err(error) => return unreadable(locale, error.to_string()),
        },
    };
    erase_selected(locale, journal_root, confirmed, Action::EmptyTrash, backups).await
}

async fn erase_selected(
    locale: &'static str,
    journal_root: PathBuf,
    ids: Vec<String>,
    action: Action,
    backups: bool,
) -> Response {
    run(locale, journal_root, move |root, operation| {
        let ids = erase_order(root, ids);
        let batch = solstone_core_trash::EraseBatch::new(
            root,
            ids.len(),
            action,
            page_surface(None),
            operation,
            backups,
        );
        let mut erased_ids = Vec::new();
        let mut pending = std::collections::BTreeMap::new();
        let mut ids = ids;
        let mut unique = std::collections::BTreeSet::new();
        ids.retain(|id| unique.insert(id.clone()));
        let mut answer = act_on_ids(locale, ids, |id, rest| {
            if pending.is_empty() && id.starts_with("likes-") {
                let group = &rest[..rest.len().min(32)];
                if let Some(results) =
                    solstone_core_import::trash_kinds::erase_likes(root, &batch, group)
                {
                    pending.extend(group.iter().cloned().zip(results));
                }
            }
            if let Some(result) = pending.remove(id) {
                if result.is_ok() {
                    erased_ids.push(id.to_owned());
                }
                return erased(root, id, result).map(|()| vec![id.to_owned()]);
            }

            erase_one(
                root,
                id,
                action,
                operation,
                backups,
                &batch,
                &mut erased_ids,
            )
        });
        answer["erased"] = json!(erased_ids);
        answer
    })
    .await
}

/// Run one act per id, each on its own: one that fails never stops the rest.
fn act_on_ids(
    locale: &'static str,
    ids: Vec<String>,
    mut act: impl FnMut(&str, &[String]) -> Result<Vec<String>, TrashError>,
) -> Value {
    let mut reported = std::collections::BTreeSet::new();
    let mut done = Vec::new();
    let mut failed = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (at, id) in ids.iter().enumerate() {
        if !seen.insert(id.clone()) {
            continue;
        }
        match act(id, &ids[at..]) {
            Ok(ids) => {
                // A stretch answers for every item it is, once.
                for done_id in ids {
                    if reported.insert(done_id.clone()) {
                        seen.insert(done_id.clone());
                        done.push(done_id);
                    }
                }
                if reported.insert(id.clone()) {
                    done.push(id.clone());
                }
            }
            Err(error) => {
                log::warn!("trash item {id}: {error}");
                let mut row = json!({"id": id, "reason": owner_reason(locale, &error)});
                if let Some(detail) = refusal(&error) {
                    row["reason"] = detail.get("code").cloned().unwrap_or(Value::Null);
                    row["detail"] = detail;
                }
                failed.push(row);
            }
        }
    }
    json!({"done": done, "failed": failed})
}

async fn run(
    locale: &'static str,
    journal_root: PathBuf,
    act: impl FnOnce(&Path, &OperationId) -> Value + Send + 'static,
) -> Response {
    let outcome = tokio::task::spawn_blocking(move || {
        act(&journal_root, &OperationId::fresh(jiff::Timestamp::now()))
    })
    .await;
    match outcome {
        Ok(payload) => json_response(payload),
        Err(error) => crate::storage::read_failed(
            "trash_act_failed",
            text(
                locale,
                "journal.window.settings.removal.response.action.failure",
            ),
            error.to_string(),
        ),
    }
}

/// A kind's refusal, when it gave one as a code the page maps to its own
/// words: a JSON object with `code` and what the words need.
fn refusal(error: &TrashError) -> Option<Value> {
    let TrashError::Held(text) = error else {
        return None;
    };
    serde_json::from_str::<Value>(text)
        .ok()
        .filter(|value| value.get("code").is_some_and(Value::is_string))
}

/// The reason a page can show: the trash's own words, never a path.
fn owner_reason(locale: &str, error: &TrashError) -> String {
    match error {
        TrashError::Io(_) | TrashError::UnknownKind => text(
            locale,
            "journal.window.settings.removal.response.unavailable",
        ),
        TrashError::Missing(kind) => strings(
            locale,
            "journal.window.settings.removal.response.missing",
            [("kind", kind)],
        ),
        TrashError::NotInTrash => text(locale, "journal.window.settings.removal.response.gone"),
        TrashError::InFlight => text(locale, "journal.window.settings.removal.response.busy"),
        TrashError::Unfinished(_) => {
            text(locale, "journal.window.settings.removal.response.finishing")
        }
        TrashError::Held(detail) => detail.clone(),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode};
    use solstone_core_indexer_store::RetentionIndex;
    use solstone_core_retention::Target;
    use solstone_core_retention::recording_trash::Recordings;
    use std::fs;
    use tower::ServiceExt;

    const SEGMENT: &str = "chronicle/20260731/field/090000_300";

    fn journal() -> tempfile::TempDir {
        let root = tempfile::TempDir::new().unwrap();
        fs::create_dir_all(root.path().join(SEGMENT)).unwrap();
        fs::write(root.path().join(SEGMENT).join("audio.flac"), b"raw").unwrap();
        root
    }

    fn trash_one(root: &Path) -> String {
        trash_segment(root, "090000_300")
    }

    fn trash_segment(root: &Path, key: &str) -> String {
        let index = RetentionIndex::new(root);
        Recordings::new(&index, &solstone_core_retention::made_from::NothingMade)
            .trash(
                root,
                &Target {
                    day: "20260731".into(),
                    stream: "field".into(),
                    dir: key.into(),
                },
                Unit::Segment {
                    day: "20260731".into(),
                    stream: "field".into(),
                    segment: key.into(),
                },
                Action::SegmentDelete,
                Surface::Web {
                    page: Page::Transcripts,
                },
            )
            .unwrap()
            .id
    }

    /// One original of the 9:00 segment, moved on its own.
    fn trash_original(root: &Path, file: &str) -> String {
        solstone_core_trash::detach(
            root,
            &solstone_core_retention::original_trash::Originals,
            Unit::Originals {
                day: "20260731".into(),
                stream: "field".into(),
                segment: "090000_300".into(),
                files: vec![file.into()],
            },
            Action::RetentionTool,
            page_surface(None),
            vec![format!("{SEGMENT}/{file}")],
        )
        .unwrap()
        .id
    }

    async fn call(root: &Path, method: Method, path: &str, body: &str) -> (StatusCode, Value) {
        let response = crate::routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(path)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_owned()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// The afternoon of 2026-07-31 as one stretch: the field recorder's
    /// 9:00 and 9:05 segments.
    fn trash_stretch(root: &Path) -> String {
        fs::create_dir_all(root.join("chronicle/20260731/field/090500_300")).unwrap();
        fs::write(
            root.join("chronicle/20260731/field/090500_300/audio.flac"),
            b"raw",
        )
        .unwrap();
        let at = |value| solstone_core_import::stretch_trash::parse_wall(value).unwrap();
        solstone_core_import::stretch_trash::trash(
            root,
            at("2026-07-31T09:00"),
            at("2026-07-31T09:10"),
            Surface::Web {
                page: Page::Transcripts,
            },
            false,
        )
        .unwrap()
        .unwrap()
        .stretch
        .id
    }

    /// A stretch is one row, and recovering it by any one of its items, or by
    /// its own id, brings all of it back in one act; erasing it erases all of it.
    #[tokio::test]
    async fn a_stretch_is_one_row_recovered_and_erased_whole() {
        let dir = journal();
        let root = dir.path();
        let earlier = trash_segment(root, "090000_300");
        // The earlier one is in the trash already: the stretch takes only the
        // 9:05, and the earlier stays its own row.
        let stretch = trash_stretch(root);
        let (_, listed) = call(root, Method::GET, "/app/settings/api/trash", "").await;
        let rows = listed["items"].as_array().unwrap();
        assert_eq!(rows.len(), 2, "{listed}");
        let row = rows.iter().find(|row| row["kind"] == "stretch").unwrap();
        assert_eq!(row["id"], json!(stretch));
        assert_eq!(row["from"], "2026-07-31T09:05:00");
        assert_eq!(row["to"], "2026-07-31T09:10:00");
        assert_eq!(row["kinds"], json!(["audio"]));
        assert_eq!(row["finishing"], false);
        let member = row["ids"][0].as_str().unwrap().to_owned();
        let (_, answer) = call(
            root,
            Method::POST,
            "/app/settings/api/trash/recover",
            &json!({"ids": [member]}).to_string(),
        )
        .await;
        assert_eq!(answer["failed"], json!([]), "{answer}");
        assert!(
            root.join("chronicle/20260731/field/090500_300/audio.flac")
                .is_file()
        );
        assert!(solstone_core_trash::item(root, &earlier).unwrap().is_some());
        let again = trash_stretch(root);
        let (_, answer) = call(
            root,
            Method::POST,
            "/app/settings/api/trash/erase",
            &json!({"ids": [again]}).to_string(),
        )
        .await;
        assert_eq!(answer["failed"], json!([]), "{answer}");
        assert!(
            solstone_core_trash::stretch_members(root, &again)
                .unwrap()
                .is_empty()
        );
        assert!(solstone_core_trash::item(root, &earlier).unwrap().is_some());
    }

    /// An audio import whose two segments were deleted one at a time: the
    /// first waits as a segment needing the import, the second took it whole.
    fn import_deleted_by_segments(root: &Path) -> (String, String) {
        let id = "20260731_090000";
        let segments = ["090000_300", "090500_300"];
        let listed: Vec<Value> = segments
            .iter()
            .map(|key| json!({"day": "20260731", "stream": "import.audio", "segment": key}))
            .collect();
        let write = |rel: &str, bytes: &[u8]| {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        };
        write(
            &format!("imports/{id}/imported.json"),
            json!({"source_type": "audio", "segments": listed})
                .to_string()
                .as_bytes(),
        );
        write(
            &format!("imports/{id}/import.json"),
            json!({"original_filename": "talk.m4a", "file_path": format!("imports/{id}/talk.m4a")})
                .to_string()
                .as_bytes(),
        );
        write(&format!("imports/{id}/talk.m4a"), b"upload");
        let mut ids = Vec::new();
        for key in segments {
            write(
                &format!("chronicle/20260731/import.audio/{key}/audio.flac"),
                b"raw",
            );
        }
        let index = RetentionIndex::new(root);
        for key in segments {
            let (item, _) = solstone_core_import::segment_trash::trash_segment(
                root,
                &index,
                &solstone_core_retention::made_from::NothingMade,
                Unit::Segment {
                    day: "20260731".into(),
                    stream: "import.audio".into(),
                    segment: key.into(),
                },
                format!("chronicle/20260731/import.audio/{key}"),
                Action::SegmentDelete,
                Surface::Web {
                    page: Page::Transcripts,
                },
            )
            .unwrap();
            ids.push(item.id);
        }
        (ids[0].clone(), ids[1].clone())
    }

    #[tokio::test]
    async fn an_import_row_says_what_its_erase_takes_and_its_segment_waits_for_it() {
        let root = journal();
        let (segment, import) = import_deleted_by_segments(root.path());
        let (_, listed) = call(root.path(), Method::GET, "/app/settings/api/trash", "").await;
        let row = |id: &str| {
            listed["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == id)
                .cloned()
                .unwrap()
        };
        assert_eq!(row(&import)["kind"], "import");
        assert_eq!(row(&import)["takes"], 1);
        assert_eq!(row(&segment)["import"]["state"], "trashed");
        assert_eq!(row(&segment)["import"]["label"], "talk.m4a");
        let body = json!({"ids": [segment.clone()]}).to_string();
        let (_, refused) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/recover",
            &body,
        )
        .await;
        assert_eq!(refused["failed"][0]["reason"], "import_in_trash");
        // Together, the import comes back before the segment that needs it.
        let body = json!({"ids": [segment.clone(), import.clone()]}).to_string();
        let (_, both) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/recover",
            &body,
        )
        .await;
        assert_eq!(both["failed"], json!([]), "{both}");
        assert!(
            root.path()
                .join("imports/20260731_090000/talk.m4a")
                .is_file()
        );
    }

    #[tokio::test]
    async fn emptying_the_trash_answers_for_a_segment_its_import_took() {
        let root = journal();
        let (segment, import) = import_deleted_by_segments(root.path());
        let (_, emptied) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/empty",
            "",
        )
        .await;
        assert_eq!(emptied["failed"], json!([]), "{emptied}");
        let done = emptied["done"].as_array().unwrap();
        assert!(done.contains(&json!(segment)) && done.contains(&json!(import)));
        assert!(!root.path().join("imports/20260731_090000").exists());
    }

    #[tokio::test]
    async fn the_trash_lists_what_waits_and_whether_it_would_replace_something() {
        let root = journal();
        let id = trash_one(root.path());
        let (status, body) = call(root.path(), Method::GET, "/app/settings/api/trash", "").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["erase_after_days"], 7);
        let item = &body["items"][0];
        assert_eq!(item["id"], id);
        assert_eq!(item["kind"], "segment");
        assert_eq!(item["stream"], "field");
        assert_eq!(item["bytes"], 3);
        assert_eq!(
            item["replaces"], false,
            "its own tombstone is not something"
        );
        fs::write(root.path().join(SEGMENT).join("audio.flac"), b"again").unwrap();
        let (_, body) = call(root.path(), Method::GET, "/app/settings/api/trash", "").await;
        assert_eq!(body["items"][0]["replaces"], true);
    }

    #[tokio::test]
    async fn the_trash_says_what_an_erase_cant_reach() {
        let root = journal();
        let list = || call(root.path(), Method::GET, "/app/settings/api/trash", "");
        let (_, body) = list().await;
        assert_eq!(
            (&body["set_aside"], &body["unread"]),
            (&json!(0), &json!(0))
        );
        let id = trash_one(root.path());
        let record = root
            .path()
            .join(solstone_core_trash::TRASH_DIR)
            .join(&id)
            .join("item.json");
        fs::write(&record, b"{").unwrap();
        let aside = format!(
            "health/offload/tmp-offload-{}.wedged-1770000000-1",
            "0123456789abcdef".repeat(2)
        );
        fs::create_dir_all(root.path().join(&aside)).unwrap();
        fs::write(root.path().join(&aside).join("audio.flac"), b"raw").unwrap();
        let (status, body) = list().await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            (&body["set_aside"], &body["unread"]),
            (&json!(1), &json!(1))
        );
        assert_eq!(body["items"], json!([]));
    }

    #[tokio::test]
    async fn recover_answers_per_id_and_records_the_page_it_came_from() {
        let root = journal();
        let id = trash_one(root.path());
        let (status, body) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/recover",
            &json!({"ids": [id, "20000101T000000000Z-00000000"], "page": "transcripts"})
                .to_string(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["done"], json!([id]));
        assert_eq!(
            body["failed"][0]["reason"],
            "that is no longer in the trash"
        );
        assert_eq!(
            fs::read(root.path().join(SEGMENT).join("audio.flac")).unwrap(),
            b"raw"
        );
        let history = solstone_core_removals::history(root.path(), 10).unwrap();
        let recovered = history
            .entries
            .iter()
            .find(|entry| entry.event == solstone_core_removals::Event::Recovered)
            .unwrap();
        assert_eq!(
            recovered.surface,
            Surface::Web {
                page: Page::Transcripts
            }
        );
    }

    #[tokio::test]
    async fn the_history_says_what_sort_of_original_moved() {
        let root = journal();
        let root = root.path();
        fs::write(root.join(SEGMENT).join("original.pdf"), "").unwrap();
        for file in ["audio.flac", "original.pdf"] {
            trash_original(root, file);
        }
        let saved = serde_json::to_value(solstone_core_removals::history(root, 10).unwrap());
        assert!(!saved.unwrap().to_string().contains("modalities"));

        let (status, history) =
            call(root, Method::GET, "/app/settings/api/storage/removals", "").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(history["total"], 2);
        let sorts: Vec<_> = history["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| (&entry["unit"]["files"][0], &entry["unit"]["modalities"]))
            .collect();
        assert_eq!(
            sorts,
            [
                (&json!("original.pdf"), &json!(["document"])),
                (&json!("audio.flac"), &json!(["audio"])),
            ]
        );
    }

    #[tokio::test]
    async fn a_selection_recovered_together_is_one_operation_in_the_history() {
        let root = journal();
        let other = "chronicle/20260731/field/091000_300";
        fs::create_dir_all(root.path().join(other)).unwrap();
        fs::write(root.path().join(other).join("audio.flac"), b"raw").unwrap();
        let ids = [
            trash_one(root.path()),
            trash_segment(root.path(), "091000_300"),
        ];
        let (_, body) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/recover",
            &json!({"ids": ids}).to_string(),
        )
        .await;
        assert_eq!(body["done"].as_array().unwrap().len(), 2);
        let history = solstone_core_removals::history(root.path(), 10).unwrap();
        let recovered: std::collections::BTreeSet<&str> = history
            .entries
            .iter()
            .filter(|entry| entry.event == solstone_core_removals::Event::Recovered)
            .map(|entry| entry.operation.as_str())
            .collect();
        assert_eq!(recovered.len(), 1);
        // Each was trashed on its own, so the two moves are two operations.
        let trashed: std::collections::BTreeSet<&str> = history
            .entries
            .iter()
            .filter(|entry| entry.event == solstone_core_removals::Event::Trashed)
            .map(|entry| entry.operation.as_str())
            .collect();
        assert_eq!(trashed.len(), 2);
    }

    #[test]
    fn a_recover_from_the_entities_page_is_recorded_there() {
        assert_eq!(
            page_surface(Some("entities")),
            Surface::Web {
                page: Page::Entities
            }
        );
        assert_eq!(
            page_surface(Some("nowhere")),
            Surface::Web {
                page: Page::Settings
            }
        );
    }

    #[tokio::test]
    async fn large_selection_reaches_confirmation_and_both_erase_routes() {
        let root = journal();
        // Whitespace takes the request past the default body limit without
        // requiring thousands of real files in a routing test.
        let body = format!("{}{}", " ".repeat(2_542_000), r#"{"ids":[]}"#);
        for action in ["originals", "erase", "empty"] {
            let path = format!("/app/settings/api/trash/{action}");
            let (status, _) = call(root.path(), Method::POST, &path, &body).await;
            assert_eq!(status, StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn erase_and_empty_unlink_and_say_what_they_did() {
        let root = journal();
        let first = trash_one(root.path());
        let (_, body) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/erase",
            &json!({"ids": vec![&first; 64]}).to_string(),
        )
        .await;
        assert_eq!(body["done"], json!([first]));
        assert_eq!(body["erased"], json!([first]));
        let (_, gone) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/erase",
            &json!({"ids": [first]}).to_string(),
        )
        .await;
        assert_eq!(gone["erased"], json!([]));
        fs::remove_dir_all(root.path().join(SEGMENT)).unwrap();
        fs::create_dir_all(root.path().join(SEGMENT)).unwrap();
        fs::write(root.path().join(SEGMENT).join("audio.flac"), b"raw").unwrap();
        let second = trash_one(root.path());
        let (_, body) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/empty",
            "",
        )
        .await;
        assert_eq!(body["done"], json!([second]));
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
    }

    /// What waits on its own of a row's recordings, told for the rows an erase
    /// would take: one, a whole stretch by its id, or one that has gone.
    #[tokio::test]
    async fn the_confirm_is_told_what_happens_to_a_rows_originals() {
        let root = journal();
        let root = root.path();
        let ask = async |ids: &[&str]| {
            let body = json!({ "ids": ids }).to_string();
            call(
                root,
                Method::POST,
                "/app/settings/api/trash/originals",
                &body,
            )
            .await
        };
        let told =
            |goes: bool, stays: bool| (StatusCode::OK, json!({"goes": goes, "stays": stays}));
        let original = trash_original(root, "audio.flac");
        let stretch = trash_stretch(root);
        assert_eq!(ask(&[&stretch]).await, told(false, true));
        assert_eq!(ask(&[&stretch, &original]).await, told(false, false));
        assert_eq!(ask(&["20260731-gone"]).await, told(false, false));

        fs::write(root.join(format!(".trash/{original}/item.json")), b"{").unwrap();
        let (status, said) = ask(&[&stretch]).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{said}");
        assert!(
            said["detail"].as_str().unwrap().contains(&original),
            "{said}"
        );
        // Nor for one that can't be read itself.
        assert_eq!(ask(&[&original]).await.0, StatusCode::INTERNAL_SERVER_ERROR);
        let (status, _) = call(root, Method::POST, "/app/settings/api/trash/originals", "").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    /// A file retention released from the 9:00 segment, settled in the trash.
    fn release_original(root: &Path) -> String {
        let path = format!("{SEGMENT}/released.flac");
        fs::write(root.join(&path), b"raw").unwrap();
        let kind = solstone_core_retention::original_trash::Originals;
        let linked = solstone_core_trash::detach_linked(
            root,
            &kind,
            Unit::Originals {
                day: "20260731".into(),
                stream: "field".into(),
                segment: "090000_300".into(),
                files: vec!["released.flac".into()],
            },
            Action::OriginalsRelease,
            page_surface(None),
            vec![path.clone()],
            &[],
            None,
        )
        .unwrap();
        fs::remove_file(root.join(path)).unwrap();
        let settled = solstone_core_trash::finish_linked(root, &kind, linked).unwrap();
        settled.unwrap().id
    }

    /// What the erase then does with each original is what its confirm was
    /// told, for a segment and for a whole stretch, and only what goes leaves
    /// the backups.
    #[tokio::test]
    async fn an_erase_does_what_its_confirm_was_told() {
        for (released, damaged) in [(false, false), (true, false), (false, true), (true, true)] {
            for (whole, backups) in [(false, false), (false, true), (true, false), (true, true)] {
                let dir = journal();
                let root = dir.path();
                fs::create_dir_all(root.join("config")).unwrap();
                fs::write(
                    root.join("config/journal.json"),
                    json!({"backup": {"enabled": true}}).to_string(),
                )
                .unwrap();
                fs::write(root.join(SEGMENT).join("audio.jsonl"), b"{}\n").unwrap();
                let goes = released.then(|| release_original(root));
                let stays = damaged.then(|| trash_original(root, "audio.flac"));
                let id = if whole {
                    trash_stretch(root)
                } else {
                    trash_one(root)
                };
                let told = post(root, "originals", json!({"ids": [id]})).await;
                assert_eq!(told, json!({"goes": released, "stays": damaged}));
                let answer = post(root, "erase", json!({"ids": [id], "backups": backups})).await;
                assert_eq!(answer["failed"], json!([]), "{answer}");
                let left = solstone_core_trash::list(root).unwrap();
                assert_eq!(left.len(), usize::from(damaged), "{answer}");
                assert_eq!(solstone_core_trash::unfinished(root).unwrap(), 0);
                let waits = |id: &String| solstone_core_trash::item(root, id).unwrap().is_some();
                let leaves_backups = |id: &String| {
                    let (entries, _) = solstone_core_trash::backup_erase::pending(root);
                    entries.iter().any(|entry| entry.id == *id)
                };
                assert!(goes.is_none_or(|id| !waits(&id) && leaves_backups(&id) == backups));
                assert!(stays.is_none_or(|id| waits(&id) && !leaves_backups(&id)));
            }
        }
    }

    /// Something else has the recording, such as an offload. The erase was
    /// accepted and finishes by itself, so nothing says that it failed.
    #[tokio::test]
    async fn an_erase_that_waits_for_its_recording_is_not_a_failed_one() {
        use solstone_core_journal_io::{JournalRoot, activity::ActivityLease};
        for act in ["erase", "empty"] {
            let temp = journal();
            let root = temp.path();
            let item = trash_original(root, "audio.flac");
            // Only an original that may have been uploaded waits.
            let line = json!({
                "event_kind": "offload_archive_v2", "schema_version": 2, "time": 1,
                "day": "20260731", "stream": "field", "segment": "090000_300",
                "segment_dir": "090000_300", "layout": "named",
                "journal_id": "native-root-v1:unix:0000000000000001:0000000000000002",
                "manifest_id": "noted-upload", "repository_id": "f".repeat(64),
                "snapshot_id": "a".repeat(64),
                "files": [{"witness_id": "witness", "name": "audio.flac", "bytes": 3,
                           "sha256": "b".repeat(64), "archive_path": "/stage/audio.flac",
                           "processing": {"record": null, "has_analysis_row": true}}],
            });
            fs::create_dir_all(root.join("health/offload")).unwrap();
            fs::write(
                root.join("health/offload/20260731.jsonl"),
                format!("{line}\n"),
            )
            .unwrap();
            let journal = std::sync::Arc::new(JournalRoot::open(root).unwrap());
            let busy = ActivityLease::try_acquire(journal).unwrap();
            let answer = post(root, act, json!({"ids": [item]})).await;
            assert_eq!(answer["failed"], json!([]), "{act}: {answer}");
            assert_eq!(answer["done"], json!([item]), "{act}: {answer}");
            let state = || solstone_core_trash::item(root, &item).unwrap();
            assert_eq!(state().unwrap().state, State::Erasing, "{act}");
            // Whatever else stops an erase part way is still a failure.
            let stopped = Err(TrashError::Io("no space left".to_owned()));
            assert!(erased(root, &item, stopped).is_err(), "{act}");

            drop(busy);
            let swept = solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
                solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
            });
            assert_eq!(swept.failed, Vec::<String>::new(), "{act}");
            assert!(state().is_none(), "{act}");
        }
    }

    #[tokio::test]
    async fn the_setting_takes_one_to_thirty_days_and_refuses_the_rest() {
        let root = journal();
        for (days, ok) in [(1, true), (30, true), (0, false), (31, false)] {
            let (status, _) = call(
                root.path(),
                Method::PUT,
                "/app/settings/api/config",
                &json!({"section": "trash", "data": {"erase_after_days": days}}).to_string(),
            )
            .await;
            assert_eq!(status.is_success(), ok, "{days}");
            if ok {
                let backups = "/app/settings/api/trash/backups";
                let (_, body) = call(root.path(), Method::GET, backups, "").await;
                assert_eq!(body["erase_after_days"], days);
            }
        }
        assert_eq!(solstone_core_trash::erase_after_days(root.path()), 30);
    }

    /// A facet named `work` holding one news file, moved to the trash.
    fn trash_work(root: &Path, news: &str) -> String {
        // A journal keeps its last facet.
        if !root.join("facets/home").exists() {
            solstone_core_facets::create_facet(root, "home", "Home", "", "", "", None).unwrap();
        }
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let folder = root.join("facets/work/news");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("20260731.md"), news).unwrap();
        let index = RetentionIndex::new(root);
        solstone_core_facets::facet_trash::Facets::new(&index)
            .trash(root, "work", Action::FacetDelete, page_surface(None))
            .unwrap()
            .id
    }

    async fn post(root: &Path, act: &str, body: Value) -> Value {
        let path = format!("/app/settings/api/trash/{act}");
        call(root, Method::POST, &path, &body.to_string()).await.1
    }

    async fn waiting(root: &Path) -> Vec<Value> {
        let (_, listed) = call(root, Method::GET, "/app/settings/api/trash", "").await;
        listed["items"].as_array().unwrap().clone()
    }

    /// Two things trashed from one place and recovered together: the first
    /// asked for comes back, and the other is still in the trash, whichever way
    /// round they were asked for. Recovering that one alone then replaces.
    #[tokio::test]
    async fn two_from_one_place_recovered_together_lose_neither() {
        for newest_first in [true, false] {
            let dir = journal();
            let root = dir.path();
            let news = || fs::read_to_string(root.join("facets/work/news/20260731.md")).unwrap();
            let mut order = [
                (trash_work(root, "older"), "older"),
                (trash_work(root, "newer"), "newer"),
            ];
            if newest_first {
                order.reverse();
            }
            let [(first, its_news), (second, other_news)] = order;
            let answer = post(root, "recover", json!({"ids": [first, second]})).await;
            assert_eq!(answer["done"], json!([first]), "{answer}");
            assert_eq!(answer["failed"][0]["id"], json!(second), "{answer}");
            assert_eq!(answer["failed"][0]["reason"], "same_place");
            assert_eq!(news(), its_news);
            let left = waiting(root).await;
            assert_eq!(left.len(), 1);
            assert_eq!(left[0]["id"], json!(second));
            assert_eq!(left[0]["replaces"], true);
            // Asked for by itself, it overwrites.
            let answer = post(root, "recover", json!({"ids": [second]})).await;
            assert_eq!(answer["done"], json!([second]), "{answer}");
            assert_eq!(news(), other_news);
            assert!(waiting(root).await.is_empty());
        }
    }

    /// A health import trashed from a window it shared, where it put one
    /// reading the owner's other import didn't have.
    fn trash_rows(root: &Path, id: &str, value: &str) -> String {
        trash_health(root, id, value, &[])
    }

    /// The same, for one that also filled the windows `alone` by itself.
    fn trash_health(root: &Path, id: &str, value: &str, alone: &[&str]) -> String {
        let row = |row: &str, run: &str, value: &str| {
            json!({"id": row, "kind": "reading", "at": "2026-07-31T06:10:00+00:00",
                "by": "Watch", "type": "heart_rate", "value": value, "unit": "count/min",
                "label": "heart rate", "v": 1, "source": "apple_health", "run": run})
            .to_string()
        };
        let write = |rel: &str, text: String| {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write(
            "chronicle/20260731/import.apple_health/060000_3600/body.jsonl",
            [
                row("kept", "20260701_090000", "50"),
                row("shared", id, value),
            ]
            .join("\n"),
        );
        for window in alone {
            write(
                &format!("chronicle/20260731/import.apple_health/{window}/body.jsonl"),
                row(window, id, value),
            );
        }
        let import = |name: &str| format!("imports/{id}/{name}");
        write(
            &import("manifest.json"),
            json!({"source_type": "apple_health"}).to_string(),
        );
        write(
            &import("import.json"),
            json!({"import_id": id, "original_filename": "export.zip"}).to_string(),
        );
        write(&import("body-touched.jsonl"), {
            let windows = alone.iter().chain([&"060000_3600"]);
            let windows: Vec<Value> = windows.map(|window| json!([window, 1, 0, 0])).collect();
            json!({"day": "20260731", "windows": windows}).to_string() + "\n"
        });
        let index = RetentionIndex::new(root);
        solstone_core_import::import_trash::Imports::new(
            &index,
            &solstone_core_retention::made_from::NothingMade,
        )
        .trash(root, id, Action::ImportDelete, page_surface(None))
        .unwrap()
        .id
    }

    /// Two imports of the same readings hold different files, and still land on
    /// the same rows.
    #[tokio::test]
    async fn two_imports_of_the_same_rows_recovered_together_lose_neither() {
        let dir = journal();
        let root = dir.path();
        let older = trash_rows(root, "20260801_090000", "60");
        let newer = trash_rows(root, "20260802_090000", "61");
        let answer = post(root, "recover", json!({"ids": [newer, older]})).await;
        assert_eq!(answer["done"], json!([newer]), "{answer}");
        assert_eq!(answer["failed"][0]["reason"], "same_place", "{answer}");
        assert_eq!(waiting(root).await[0]["id"], json!(older));
        let rows = fs::read_to_string(
            root.join("chronicle/20260731/import.apple_health/060000_3600/body.jsonl"),
        )
        .unwrap();
        assert!(rows.contains("\"61\"") && rows.contains("\"50\""), "{rows}");
        // Asked for again, beside something from elsewhere, it replaces a row
        // this request didn't bring back.
        let facet = trash_work(root, "news");
        let answer = post(root, "recover", json!({"ids": [facet, older]})).await;
        assert_eq!(answer["done"], json!([facet, older]), "{answer}");
    }

    /// An original never replaces another at its name, asked for together or
    /// not, and the second one says that in its own words.
    #[tokio::test]
    async fn two_originals_of_one_name_recovered_together_lose_neither() {
        let dir = journal();
        let root = dir.path();
        let audio = root.join(SEGMENT).join("audio.flac");
        fs::write(root.join(SEGMENT).join("audio.jsonl"), b"{}\n").unwrap();
        let first = trash_original(root, "audio.flac");
        fs::write(&audio, b"again").unwrap();
        let second = trash_original(root, "audio.flac");
        let answer = post(root, "recover", json!({"ids": [first, second]})).await;
        assert_eq!(answer["done"], json!([first]), "{answer}");
        assert_eq!(answer["failed"][0]["id"], json!(second), "{answer}");
        assert_eq!(answer["failed"][0]["reason"], "name_taken", "{answer}");
        assert_eq!(fs::read(&audio).unwrap(), b"raw");
        assert_eq!(waiting(root).await[0]["id"], json!(second));
    }

    /// A stretch one of whose segments was brought in and deleted again since,
    /// recovered together with that one: all of the stretch stays.
    #[tokio::test]
    async fn a_stretch_whose_segment_came_back_with_it_stays_whole() {
        let dir = journal();
        let root = dir.path();
        let stretch = trash_stretch(root);
        // Brought in again, over the marker the delete left.
        fs::remove_dir_all(root.join(SEGMENT)).unwrap();
        fs::create_dir_all(root.join(SEGMENT)).unwrap();
        fs::write(root.join(SEGMENT).join("audio.flac"), b"again").unwrap();
        let segment = trash_one(root);
        let answer = post(root, "recover", json!({"ids": [segment, stretch]})).await;
        assert_eq!(answer["done"], json!([segment]), "{answer}");
        assert_eq!(answer["failed"][0]["reason"], "same_place", "{answer}");
        let kept = fs::read(root.join(SEGMENT).join("audio.flac")).unwrap();
        assert_eq!(kept, b"again");
        let members = solstone_core_trash::stretch_members(root, &stretch).unwrap();
        assert_eq!(members.len(), 2);
        assert!(members.iter().all(|item| item.state == State::Trashed));
        assert_eq!(waiting(root).await[0]["replaces"], true);
        // Asked for by itself, all of it comes back.
        let answer = post(root, "recover", json!({"ids": [stretch]})).await;
        assert_eq!(answer["failed"], json!([]), "{answer}");
        let kept = fs::read(root.join(SEGMENT).join("audio.flac")).unwrap();
        assert_eq!(kept, b"raw");
    }

    /// A later export holds the readings of the one before it. A reading the two
    /// agree on isn't lost by either, so both imports come back.
    #[tokio::test]
    async fn two_imports_that_agree_on_a_reading_both_come_back() {
        let dir = journal();
        let root = dir.path();
        let older = trash_rows(root, "20260801_090000", "60");
        let newer = trash_rows(root, "20260802_090000", "60");
        let answer = post(root, "recover", json!({"ids": [newer, older]})).await;
        assert_eq!(answer["done"], json!([newer, older]), "{answer}");
        assert!(waiting(root).await.is_empty());
    }

    /// What a merge of another facet into `work` left out, trashed: the other's
    /// copy of each of `files`.
    fn trash_leftovers(root: &Path, merge: &str, files: &[(&str, &str)]) -> String {
        let read = |path: PathBuf| fs::read(path).unwrap();
        let work: Value = serde_json::from_slice(&read(
            solstone_core_facets::facet_declaration_file(&root.join("facets/work")),
        ))
        .unwrap();
        let folder = format!(".facet-merge-{merge}.dropped");
        for (rel, text) in files {
            let path = root.join("facets").join(&folder).join("files").join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let names: Vec<&str> = files.iter().map(|(rel, _)| *rel).collect();
        fs::write(
            root.join("facets").join(&folder).join("manifest.json"),
            json!({"dest_id": work["id"], "dest_name": "work", "files": names}).to_string(),
        )
        .unwrap();
        let index = RetentionIndex::new(root);
        solstone_core_facets::facet_trash::FacetDrops::new(&index)
            .trash(root, &folder, Action::FacetMerge, page_surface(None))
            .unwrap()
            .id
    }

    /// Two merges' leftovers wait in folders of their own and go back into one
    /// facet: a file they both hold is only ever one of theirs, so the second
    /// stays with its copy. Different files both go back.
    #[tokio::test]
    async fn leftovers_of_two_merges_that_hold_one_file_lose_neither() {
        for (name, both) in [("news/20260731.md", false), ("news/20260801.md", true)] {
            let dir = journal();
            let root = dir.path();
            solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
            let one = trash_leftovers(root, "one", &[("news/20260731.md", "one")]);
            let two = trash_leftovers(root, "two", &[(name, "two")]);
            let answer = post(root, "recover", json!({"ids": [one, two]})).await;
            let kept = fs::read_to_string(root.join("facets/work/news/20260731.md")).unwrap();
            assert_eq!(kept, "one", "{answer}");
            if both {
                assert_eq!(answer["done"], json!([one, two]), "{answer}");
                continue;
            }
            assert_eq!(answer["done"], json!([one]), "{answer}");
            assert_eq!(answer["failed"][0]["reason"], "same_place", "{answer}");
            assert_eq!(waiting(root).await[0]["id"], json!(two));
            let answer = post(root, "recover", json!({"ids": [two]})).await;
            assert_eq!(answer["done"], json!([two]), "{answer}");
            let now = fs::read_to_string(root.join("facets/work/news/20260731.md")).unwrap();
            assert_eq!(now, "two", "its copy was whole in the trash");
        }
    }

    /// A facet and what a merge into it left out: the facet comes back, and what
    /// would replace a file in it stays. With no such file both come back.
    #[tokio::test]
    async fn a_facet_keeps_its_file_from_leftovers_recovered_with_it() {
        for (name, both) in [("news/20260731.md", false), ("news/20260801.md", true)] {
            let dir = journal();
            let root = dir.path();
            solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
            let id = fs::read(solstone_core_facets::facet_declaration_file(
                &root.join("facets/work"),
            ))
            .unwrap();
            let leftovers = trash_leftovers(root, "one", &[(name, "left out")]);
            fs::remove_dir_all(root.join("facets/work")).unwrap();
            let facet = trash_work(root, "its own");
            // The same facet the merge went into.
            let held = solstone_core_trash::held_file(root, &facet, "facets/work").unwrap();
            fs::write(solstone_core_facets::facet_declaration_file(&held), id).unwrap();
            let answer = post(root, "recover", json!({"ids": [leftovers, facet]})).await;
            let done = if both {
                json!([facet, leftovers])
            } else {
                json!([facet])
            };
            assert_eq!(answer["done"], done, "{answer}");
            let kept = fs::read_to_string(root.join("facets/work/news/20260731.md")).unwrap();
            assert_eq!(kept, "its own");
            assert_eq!(waiting(root).await.len(), usize::from(!both));
        }
    }

    /// Things from different places, one of them inside another, all come back.
    #[tokio::test]
    async fn a_selection_from_different_places_comes_back_whole() {
        let dir = journal();
        let root = dir.path();
        let released = format!("{SEGMENT}/audio.flac");
        fs::write(root.join(SEGMENT).join("audio.jsonl"), b"{}\n").unwrap();
        let originals = trash_original(root, "audio.flac");
        let segment = trash_one(root);
        let facet = trash_work(root, "news");
        let answer = post(root, "recover", json!({"ids": [originals, facet, segment]})).await;
        assert_eq!(answer["failed"], json!([]), "{answer}");
        assert_eq!(fs::read(root.join(released)).unwrap(), b"raw");
        assert!(root.join("facets/work/news/20260731.md").is_file());
    }

    /// A facet comes back without the link of someone deleted from it before,
    /// so that link's place is free and both come back.
    #[tokio::test]
    async fn a_facet_and_someone_who_was_in_it_both_come_back() {
        let dir = journal();
        let root = dir.path();
        solstone_core_facets::create_facet(root, "home", "Home", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            root, "work", "Person", "Bob", "",
        )
        .unwrap();
        let index = RetentionIndex::new(root);
        let person = solstone_core_facets::entity_trash::Entities::new(&index)
            .trash(root, "bob", Action::EntityDelete, page_surface(None))
            .unwrap()
            .id;
        let facet = solstone_core_facets::facet_trash::Facets::new(&index)
            .trash(root, "work", Action::FacetDelete, page_surface(None))
            .unwrap()
            .id;
        let answer = post(root, "recover", json!({"ids": [person, facet]})).await;
        assert_eq!(answer["done"], json!([facet, person]), "{answer}");
        assert!(root.join("facets/work/entities/bob").is_dir());
    }

    /// Two segments of a watched folder can each hold what was last read of one
    /// note. Only one goes back, with the first of them; the other segment comes
    /// back without it.
    #[tokio::test]
    async fn two_segments_that_hold_one_note_both_come_back() {
        let dir = journal();
        let root = dir.path();
        let note = solstone_core_import::folder_erasure::note_relative_path("desk", "note.md");
        let write = |rel: &str, value: Value| {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, value.to_string()).unwrap();
        };
        let ids = ["090000_300", "090500_300"].map(|segment| {
            let path = format!("chronicle/20260731/folder.desk/{segment}");
            write(
                &format!("{path}/talents/folder_activity.json"),
                json!({"v": 1, "folder_id": "desk", "folder_name": "desk", "events": [{
                    "key": segment, "event": "changed", "path": "note.md",
                    "at": "2026-07-31T09:00:00Z", "at_ms": 0, "offset_ms": 0,
                    "content_hash": "one", "kind": "notes",
                }]}),
            );
            write(&note, json!({"content_hash": "one", "text": segment}));
            let index = RetentionIndex::new(root);
            let item = solstone_core_import::segment_trash::trash_segment(
                root,
                &index,
                &solstone_core_retention::made_from::NothingMade,
                Unit::Segment {
                    day: "20260731".into(),
                    stream: "folder.desk".into(),
                    segment: segment.into(),
                },
                path,
                Action::SegmentDelete,
                page_surface(None),
            )
            .unwrap()
            .0;
            assert!(item.paths.contains(&note), "{:?}", item.paths);
            item.id
        });
        let answer = post(root, "recover", json!({"ids": ids})).await;
        assert_eq!(answer["done"], json!(ids), "{answer}");
        assert!(
            fs::read_to_string(root.join(&note))
                .unwrap()
                .contains("090000_300")
        );
    }

    /// A recover that stopped part way comes back on the next sweep, so what
    /// would take its place stays now.
    #[tokio::test]
    async fn one_that_stopped_part_way_keeps_its_place() {
        let dir = journal();
        let root = dir.path();
        let first = trash_work(root, "older");
        let second = trash_work(root, "newer");
        // One made since, which the first can't set aside just now.
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let blocked = root.join(".trash").join(&first).join("displaced");
        fs::write(&blocked, b"").unwrap();
        let answer = post(root, "recover", json!({"ids": [first, second]})).await;
        assert_eq!(answer["done"], json!([]), "{answer}");
        assert_eq!(answer["failed"][1]["id"], json!(second), "{answer}");
        assert_eq!(answer["failed"][1]["reason"], "busy", "{answer}");
        fs::remove_file(blocked).unwrap();
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
        });
        let news = fs::read_to_string(root.join("facets/work/news/20260731.md")).unwrap();
        assert_eq!(news, "older");
        assert_eq!(waiting(root).await[0]["id"], json!(second));
    }

    /// One that stopped before any of it moved left nothing at its place, and
    /// the next sweep still brings it back there. So what would land there stays,
    /// in the same request and in a later one.
    #[cfg(unix)]
    #[tokio::test]
    async fn one_that_stopped_before_it_moved_keeps_its_place() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let first = trash_work(root, "older");
        let second = trash_work(root, "newer");
        let held = root.join(".trash").join(&first).join("files/facets");
        fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
        for ids in [vec![&first, &second], vec![&second]] {
            let answer = post(root, "recover", json!({"ids": ids})).await;
            assert!(!root.join("facets/work").exists(), "{answer}");
            assert_eq!(answer["done"], json!([]), "{answer}");
            let last = answer["failed"].as_array().unwrap().last().unwrap();
            assert_eq!(last["id"], json!(second), "{answer}");
            assert_eq!(last["reason"], "busy", "{answer}");
        }
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        // Finished by asking again, it is back, and the other can replace it.
        let answer = post(root, "recover", json!({"ids": [first, second]})).await;
        assert_eq!(answer["done"], json!([first]), "{answer}");
        assert_eq!(answer["failed"][0]["reason"], "same_place", "{answer}");
        let news = || fs::read_to_string(root.join("facets/work/news/20260731.md")).unwrap();
        assert_eq!(news(), "older");
        let answer = post(root, "recover", json!({"ids": [second]})).await;
        assert_eq!(answer["done"], json!([second]), "{answer}");
        assert_eq!(news(), "newer");
    }

    /// What may be on its way back can't be told from a trash that can't be
    /// listed, so nothing is brought back until it can.
    #[cfg(unix)]
    #[tokio::test]
    async fn nothing_comes_back_while_the_trash_cannot_be_listed() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let facet = trash_work(root, "news");
        let trash = root.join(".trash");
        fs::set_permissions(&trash, fs::Permissions::from_mode(0o300)).unwrap();
        let answer = post(root, "recover", json!({"ids": [facet]})).await;
        fs::set_permissions(&trash, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(answer["done"], json!([]), "{answer}");
        assert!(!root.join("facets/work").exists());
        let answer = post(root, "recover", json!({"ids": [facet]})).await;
        assert_eq!(answer["done"], json!([facet]), "{answer}");
    }

    /// The next sweep brings a stopped recording back over the one that arrived
    /// since, with all that is in it. So an original of that one waits.
    #[cfg(unix)]
    #[tokio::test]
    async fn an_original_waits_for_a_recording_on_its_way_back_to_its_place() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let older = trash_one(root);
        fs::remove_dir_all(root.join(SEGMENT)).unwrap();
        fs::create_dir_all(root.join(SEGMENT)).unwrap();
        fs::write(root.join(SEGMENT).join("audio.flac"), b"again").unwrap();
        fs::write(root.join(SEGMENT).join("audio.jsonl"), b"{}\n").unwrap();
        let original = trash_original(root, "audio.flac");
        // The one there now can't be set aside for it.
        let aside = root.join(".trash").join(&older).join("displaced");
        fs::create_dir(&aside).unwrap();
        fs::set_permissions(&aside, fs::Permissions::from_mode(0o500)).unwrap();
        for ids in [vec![&older, &original], vec![&original]] {
            let answer = post(root, "recover", json!({"ids": ids})).await;
            assert_eq!(answer["done"], json!([]), "{answer}");
            let last = answer["failed"].as_array().unwrap().last().unwrap();
            assert_eq!(last["id"], json!(original), "{answer}");
            assert_eq!(last["reason"], "busy", "{answer}");
        }
        fs::set_permissions(&aside, fs::Permissions::from_mode(0o700)).unwrap();
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
        });
        assert_eq!(
            fs::read(root.join(SEGMENT).join("audio.flac")).unwrap(),
            b"raw"
        );
        let kept =
            solstone_core_trash::held_file(root, &original, &format!("{SEGMENT}/audio.flac"));
        assert_eq!(fs::read(kept.unwrap()).unwrap(), b"again");
    }

    /// What waits for a home doesn't keep that home in the trash: a facet comes
    /// back ahead of someone stopped on their way into it, and a recording ahead
    /// of its original. The next sweep then brings both back whole.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_home_comes_back_ahead_of_what_waits_for_it() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let index = RetentionIndex::new(root);
        solstone_core_facets::create_facet(root, "home", "Home", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            root, "work", "Person", "Bob", "",
        )
        .unwrap();
        let person = solstone_core_facets::entity_trash::Entities::new(&index)
            .trash(root, "bob", Action::EntityDelete, page_surface(None))
            .unwrap()
            .id;
        fs::write(root.join(SEGMENT).join("audio.jsonl"), b"{}\n").unwrap();
        let original = trash_original(root, "audio.flac");
        let stopped = [
            (&person, "entities".to_owned()),
            (&original, SEGMENT.to_owned()),
        ]
        .map(|(id, dir)| {
            let held = root.join(".trash").join(id).join("files").join(dir);
            fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
            held
        });
        let answer = post(root, "recover", json!({"ids": [person, original]})).await;
        assert_eq!(answer["done"], json!([]), "{answer}");
        for id in [&person, &original] {
            let item = solstone_core_trash::item(root, id).unwrap().unwrap();
            assert_eq!(item.state, State::Attaching);
        }
        let facet = solstone_core_facets::facet_trash::Facets::new(&index)
            .trash(root, "work", Action::FacetDelete, page_surface(None))
            .unwrap()
            .id;
        let segment = trash_one(root);
        let answer = post(root, "recover", json!({"ids": [facet, segment]})).await;
        assert_eq!(answer["done"], json!([facet, segment]), "{answer}");
        for held in stopped {
            fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        }
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
        });
        assert!(root.join("entities/bob").is_dir());
        assert!(root.join("facets/work/entities/bob").is_dir());
        assert_eq!(
            fs::read(root.join(SEGMENT).join("audio.flac")).unwrap(),
            b"raw"
        );
        assert!(solstone_core_trash::ids(root).unwrap().is_empty());
    }

    /// The next sweep finishes one that stopped on its way back, whatever is
    /// asked. So asking for it again finishes it too, and never says it stays.
    #[cfg(unix)]
    #[tokio::test]
    async fn one_that_stopped_is_finished_when_asked_for_again() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let index = RetentionIndex::new(root);
        solstone_core_facets::create_facet(root, "home", "Home", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            root, "work", "Person", "Bob", "",
        )
        .unwrap();
        let person = solstone_core_facets::entity_trash::Entities::new(&index)
            .trash(root, "bob", Action::EntityDelete, page_surface(None))
            .unwrap()
            .id;
        let held = root.join(".trash").join(&person).join("files/entities");
        fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
        let answer = post(root, "recover", json!({"ids": [person]})).await;
        assert_eq!(answer["done"], json!([]), "{answer}");
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        // The facet comes back with something where that one's link goes.
        let link = root.join("facets/work/entities/bob");
        fs::create_dir_all(&link).unwrap();
        fs::write(link.join("notes.md"), b"since").unwrap();
        let facet = solstone_core_facets::facet_trash::Facets::new(&index)
            .trash(root, "work", Action::FacetDelete, page_surface(None))
            .unwrap()
            .id;
        let answer = post(root, "recover", json!({"ids": [facet, person]})).await;
        assert_eq!(answer["done"], json!([facet, person]), "{answer}");
        assert!(solstone_core_trash::ids(root).unwrap().is_empty());
    }

    /// What is still on its way back holds up what it would take, and nothing it
    /// waits for.
    #[test]
    fn what_is_on_its_way_back_gives_way_to_what_it_waits_for() {
        let dir = journal();
        let any = solstone_core_trash::item(dir.path(), &trash_one(dir.path()));
        let any = any.unwrap().unwrap();
        let strings = |paths: &[&str]| paths.iter().map(ToString::to_string).collect::<Vec<_>>();
        let check = |stopped: &Returning, asked: &[&str], held: bool| {
            let going: Vec<_> = asked
                .iter()
                .map(|path| (any.clone(), strings(&[*path])))
                .collect();
            assert_eq!(stopped.holds_up(&going), held, "{asked:?}");
        };
        // An import with a segment of its own, one it only lists, and rows in a
        // window it shares.
        let places = strings(&["imports/a", "day/chat/1", "day/health/3/body.a.jsonl"]);
        let mut import = Returning {
            item: any.clone(),
            owed: places.clone(),
            places,
        };
        import.item.state = State::Attaching;
        import.item.refs = strings(&["day/chat/2"]);
        for (asked, held) in [
            (&["day/chat/1"][..], true),
            (&["day/chat/1/audio.flac"], true),
            (&["day/health/3/body.c.jsonl"], true),
            (&["day/chat/9", "day/chat/1"], true),
            (&["day/chat/9"], false),
            (&["day/chat/10"], false),
            // A home of its rows, and one it only lists: alone, and together
            // with a place of its own.
            (&["day/health/3"], false),
            (&["day/chat/2"], false),
            (&["day/chat/1", "day/health/3"], false),
            (&["day/chat/1", "day/chat/2"], false),
        ] {
            check(&import, asked, held);
        }
        // A segment it put back that is gone again isn't taken a second time.
        import.owed.retain(|place| place != "day/chat/1");
        check(&import, &["day/chat/1"], false);
        check(&import, &["day/chat/1", "imports/a"], true);
        // A person put back keeps their place while they are there. Deleted
        // again, they are what it waits for.
        let places = strings(&["entities/bob", "facets/work/entities/bob"]);
        let mut person = Returning {
            item: import.item,
            owed: places.clone(),
            places,
        };
        person.item.unit = Unit::Entity;
        check(&person, &["entities/bob"], true);
        person.owed.remove(0);
        check(&person, &["facets/work/entities/bob"], true);
        check(&person, &["entities/bob"], false);
        check(
            &person,
            &["entities/bob", "facets/work/entities/bob"],
            false,
        );
    }

    /// The rest of a person's recovery reads the person. Deleted again before it
    /// is done, they come back from there, and then the first recovery finishes.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_person_deleted_again_comes_back_ahead_of_the_recovery_that_stopped() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let index = RetentionIndex::new(root);
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let make = || {
            solstone_core_facets::attach_or_reactivate_entity_for_owner(
                root, "work", "Person", "Bob", "",
            )
            .unwrap();
        };
        let trash = || {
            solstone_core_facets::entity_trash::Entities::new(&index)
                .trash(root, "bob", Action::EntityDelete, page_surface(None))
                .unwrap()
                .id
        };
        let sweep = || {
            solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
                solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
            });
        };
        let returning = || {
            let back = solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
                coming_back(root, kinds)
            });
            back.unwrap().pop().unwrap()
        };
        let link = "facets/work/entities/bob".to_owned();
        make();
        let first = trash();
        let held = root.join(".trash").join(&first).join("files");
        let held = held.join(&link).parent().unwrap().to_owned();
        fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
        let answer = post(root, "recover", json!({"ids": [first]})).await;
        assert!(root.join("entities/bob").is_dir(), "{answer}");
        assert_eq!(answer["done"], json!([]), "{answer}");
        // The person is back, so their place is still taken.
        assert_eq!(returning().owed, returning().places);
        // Linked to the facet again, and deleted with that link.
        make();
        assert!(root.join(&link).is_dir());
        let again = trash();
        assert_eq!(returning().owed, std::slice::from_ref(&link));
        sweep();
        let stopped = solstone_core_trash::item(root, &first).unwrap().unwrap();
        assert_eq!(stopped.state, State::Attaching);
        let answer = post(root, "recover", json!({"ids": [again]})).await;
        assert_eq!(answer["done"], json!([again]), "{answer}");
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        sweep();
        assert!(root.join("entities/bob").is_dir());
        assert!(root.join(&link).is_dir());
        assert!(solstone_core_trash::ids(root).unwrap().is_empty());
    }

    /// A stretch comes back whole, so one of its segments can be what a stopped
    /// import waits for while another sits where that import already put one.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_stretch_comes_back_ahead_of_an_import_that_waits_for_part_of_it() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let import = trash_health(root, "20260801_090000", "60", &["050000_3600"]);
        let stream = "chronicle/20260731/import.apple_health";
        let [own, shared] = ["050000_3600", "060000_3600"].map(|key| format!("{stream}/{key}"));
        let held = root.join(".trash").join(&import).join("files");
        let held = held.join(&shared);
        fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
        let answer = post(root, "recover", json!({"ids": [import]})).await;
        assert_eq!(answer["done"], json!([]), "{answer}");
        // Its own window is back; its rows in the shared one are not.
        let rows = |window: &str| {
            fs::read_to_string(root.join(window).join("body.jsonl")).unwrap_or_default()
        };
        assert!(rows(&own).contains("\"60\""));
        assert!(!rows(&shared).contains("\"60\""));
        let at = |value| solstone_core_import::stretch_trash::parse_wall(value).unwrap();
        let (from, to) = (at("2026-07-31T05:00"), at("2026-07-31T07:00"));
        let surface = page_surface(None);
        let stretch = solstone_core_import::stretch_trash::trash(root, from, to, surface, false)
            .unwrap()
            .unwrap()
            .stretch
            .id;
        assert!(!root.join(&own).join("body.jsonl").exists());
        assert!(!root.join(&shared).join("body.jsonl").exists());
        let answer = post(root, "recover", json!({"ids": [stretch]})).await;
        assert_eq!(answer["failed"], json!([]), "{answer}");
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
        });
        assert!(rows(&own).contains("\"60\""));
        assert!(rows(&shared).contains("\"60\"") && rows(&shared).contains("\"50\""));
        assert!(solstone_core_trash::ids(root).unwrap().is_empty());
    }

    /// An import that stopped before its rows moved still puts them in the
    /// window it shares, so another's rows for that window wait.
    #[cfg(unix)]
    #[tokio::test]
    async fn rows_on_their_way_back_keep_their_window() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let older = trash_rows(root, "20260801_090000", "60");
        let newer = trash_rows(root, "20260802_090000", "61");
        let window = "chronicle/20260731/import.apple_health/060000_3600";
        let held = root.join(".trash").join(&older).join("files").join(window);
        fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
        let answer = post(root, "recover", json!({"ids": [older, newer]})).await;
        assert_eq!(answer["done"], json!([]), "{answer}");
        assert_eq!(answer["failed"][1]["id"], json!(newer), "{answer}");
        assert_eq!(answer["failed"][1]["reason"], "busy", "{answer}");
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
        });
        let rows = fs::read_to_string(root.join(window).join("body.jsonl")).unwrap();
        assert!(rows.contains("\"60\"") && rows.contains("\"50\""), "{rows}");
        assert_eq!(waiting(root).await[0]["id"], json!(newer));
    }

    /// A stretch that stopped while it was being marked comes back whole on the
    /// next sweep, the one not marked yet too: nothing else lands on that one's
    /// place meanwhile.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_stretch_that_stopped_while_marking_keeps_all_its_places() {
        use std::os::unix::fs::PermissionsExt;
        let dir = journal();
        let root = dir.path();
        let stretch = trash_stretch(root);
        let members = solstone_core_trash::stretch_members(root, &stretch).unwrap();
        let unmarked = &members[1];
        let place = root.join(&unmarked.paths[0]);
        fs::remove_dir_all(&place).unwrap();
        fs::create_dir_all(&place).unwrap();
        fs::write(place.join("audio.flac"), b"again").unwrap();
        let key = place.file_name().unwrap().to_str().unwrap().to_owned();
        let other = trash_segment(root, &key);
        let record = root.join(".trash").join(&unmarked.id);
        fs::set_permissions(&record, fs::Permissions::from_mode(0o500)).unwrap();
        let answer = post(root, "recover", json!({"ids": [stretch, other]})).await;
        assert_eq!(answer["done"], json!([]), "{answer}");
        assert_eq!(answer["failed"][1]["id"], json!(other), "{answer}");
        assert_eq!(answer["failed"][1]["reason"], "busy", "{answer}");
        fs::set_permissions(&record, fs::Permissions::from_mode(0o700)).unwrap();
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::sweep(root, kinds, jiff::Timestamp::now())
        });
        assert_eq!(fs::read(place.join("audio.flac")).unwrap(), b"raw");
        assert_eq!(waiting(root).await[0]["id"], json!(other));
    }

    /// The ZIP of a journal merge goes back into its import's folder, so the
    /// import comes back first, whichever was asked for first.
    #[tokio::test]
    async fn a_merged_zip_comes_back_after_its_import() {
        let dir = journal();
        let root = dir.path();
        let id = "20261103_120000";
        let folder = root.join("imports").join(id);
        fs::create_dir_all(&folder).unwrap();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            json!({"setup": {"completed_at": 1_700_000_000_000_i64}}).to_string(),
        )
        .unwrap();
        fs::write(folder.join("export.zip"), b"zip").unwrap();
        fs::write(
            folder.join("import.json"),
            json!({
                "source_type": "journal_archive", "source_hint": "journal_archive",
                "original_filename": "export.zip",
                "file_path": format!("imports/{id}/export.zip"),
                "merge_summary": {"imports_skipped": 0, "entity_links_skipped": 0},
                "attempt": {
                    "schema": "solstone.import.attempt.v1", "attempt_id": format!("{id}-1"),
                    "generation": 1, "started_at_ms": 1_000, "finished_at_ms": 2_000,
                    "state": "completed",
                },
            })
            .to_string(),
        )
        .unwrap();
        solstone_core_import::merged_zip_trash::trash_finished(root).unwrap();
        let zip = solstone_core_trash::list(root).unwrap()[0].id.clone();
        let index = RetentionIndex::new(root);
        let import = solstone_core_import::import_trash::Imports::new(
            &index,
            &solstone_core_retention::made_from::NothingMade,
        )
        .trash(root, id, Action::ImportDelete, page_surface(None))
        .unwrap()
        .id;
        let answer = post(root, "recover", json!({"ids": [zip, import]})).await;
        assert_eq!(answer["done"], json!([import, zip]), "{answer}");
        assert_eq!(fs::read(folder.join("export.zip")).unwrap(), b"zip");
    }

    /// Emptying erases what the owner confirmed. A body that names nothing is
    /// the older page's, which means everything; one that names an empty
    /// selection means nothing.
    #[tokio::test]
    async fn emptying_erases_the_confirmed_selection_only() {
        let other = "chronicle/20260731/field/091000_300";
        for (body, erases) in [
            ("", "all"),
            (r#"{"backups":false}"#, "all"),
            (r#"{"ids":[],"backups":false}"#, "none"),
            ("confirmed", "confirmed"),
        ] {
            let dir = journal();
            let root = dir.path();
            let confirmed = trash_one(root);
            // Trashed after the page asked, and before its answer came.
            fs::create_dir_all(root.join(other)).unwrap();
            fs::write(root.join(other).join("audio.flac"), b"raw").unwrap();
            let arrived = trash_segment(root, "091000_300");
            let body = match body {
                "confirmed" => json!({"ids": [confirmed], "backups": false}).to_string(),
                body => body.to_owned(),
            };
            let path = "/app/settings/api/trash/empty";
            let (status, answer) = call(root, Method::POST, path, &body).await;
            assert_eq!(status, StatusCode::OK);
            // Two moved in one millisecond are listed in either order.
            let left: std::collections::BTreeSet<String> = waiting(root)
                .await
                .iter()
                .map(|row| row["id"].as_str().unwrap().to_owned())
                .collect();
            let kept = match erases {
                "all" => vec![],
                "none" => vec![arrived, confirmed],
                _ => vec![arrived],
            }
            .into_iter()
            .collect();
            assert_eq!(left, kept, "{body}: {answer}");
            let erased = solstone_core_removals::history(root, 10).unwrap().entries;
            assert!(
                erased
                    .iter()
                    .filter(|entry| entry.event == solstone_core_removals::Event::Erased)
                    .all(|entry| entry.action == Action::EmptyTrash)
            );
        }
        // A selection that can't be read is refused, never taken as everything.
        let dir = journal();
        let kept = trash_one(dir.path());
        let path = "/app/settings/api/trash/empty";
        let (status, _) = call(dir.path(), Method::POST, path, r#"{"ids":null}"#).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(waiting(dir.path()).await[0]["id"], json!(kept));
    }

    #[tokio::test]
    async fn a_merged_zip_lists_as_itself_and_comes_back_beside_its_import() {
        let root = journal();
        let id = "20261103_120000";
        let folder = root.path().join("imports").join(id);
        fs::create_dir_all(folder.join("preview-a1b2c3")).unwrap();
        fs::write(folder.join("made-up.zip"), b"the upload").unwrap();
        fs::write(folder.join("preview-a1b2c3/made-up.zip"), b"the copy").unwrap();
        let record = json!({
            "source_type": "journal_archive",
            "original_filename": "made-up.zip",
            "file_path": folder.join("made-up.zip"),
            "merge_summary": {"imports_skipped": 0, "entity_links_skipped": 0},
            "attempt": {
                "attempt_id": "made-up", "generation": 1, "started_at_ms": 1_000,
                "finished_at_ms": 2_000, "state": "completed",
            },
        })
        .to_string();
        fs::write(folder.join("import.json"), &record).unwrap();
        solstone_core_import::merged_zip_trash::trash_finished(root.path()).unwrap();

        let (status, listed) = call(root.path(), Method::GET, "/app/settings/api/trash", "").await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let rows = listed["items"].as_array().unwrap();
        assert_eq!(rows.len(), 1, "{rows:?}");
        let row = &rows[0];
        assert_eq!(row["kind"], "merged_zip");
        assert_eq!(row["label"], "made-up.zip");
        assert_eq!(row["imported_day"], "20261103");
        assert_eq!(row["bytes"], 18);
        assert_eq!(row["replaces"], false);

        let (status, recovered) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/recover",
            &json!({"ids": [row["id"]]}).to_string(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(recovered["done"], json!([row["id"]]));
        assert_eq!(fs::read(folder.join("made-up.zip")).unwrap(), b"the upload");
        assert_eq!(
            fs::read(folder.join("preview-a1b2c3/made-up.zip")).unwrap(),
            b"the copy"
        );
        assert_eq!(
            fs::read_to_string(folder.join("import.json")).unwrap(),
            record
        );
    }

    #[tokio::test]
    async fn quarantined_ingest_lists_with_dedicated_kind_and_filename_and_recovers() {
        let root = journal();
        let failed_rel = "chronicle/20261110/observer/failed/093000_120/1700000000/audio.flac";
        let failed_full = root.path().join(failed_rel);
        fs::create_dir_all(failed_full.parent().unwrap()).unwrap();
        fs::write(&failed_full, b"quarantined-audio").unwrap();

        let item = solstone_core_retention::quarantined_ingest_trash::QuarantinedIngest::trash(
            root.path(),
            failed_rel,
            Action::QuarantinedIngestDiscard,
            Surface::Web { page: Page::Health },
        )
        .unwrap();

        let (status, listed) = call(root.path(), Method::GET, "/app/settings/api/trash", "").await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let row = listed["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == item.id)
            .expect("quarantined_ingest row listed");
        assert_eq!(row["kind"], "quarantined_ingest");
        assert_eq!(row["day"], "20261110");
        assert_eq!(row["segment"], "093000_120");
        assert_eq!(row["file"], "audio.flac");

        let (status, recovered) = call(
            root.path(),
            Method::POST,
            "/app/settings/api/trash/recover",
            &json!({"ids": [item.id]}).to_string(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(recovered["done"], json!([item.id]));
        assert!(failed_full.is_file());
    }
}
