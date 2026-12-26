// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A name that belonged to a facet merged or renamed away is recorded in
//! `facets/retired.json`, leads to the facet it went into, and is never given
//! to another facet. A deleted facet waits in the trash and records nothing;
//! the `deleted` entries earlier builds wrote don't count. This module holds
//! the journal-side operations on that record: merge admission, keeping stored
//! search classifications in step with it, and the owner-run repairs in
//! `journal facet doctor`.

use crate::facet_copy;
use solstone_core_cli_copy as cli_copy;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::{fs, io};

use serde_json::Value;
use solstone_core_facets::{
    RetiredFacet, RetiredFacetState, RetiredRecordError, RetiredRepairOutcome, append_action_log,
    hold_facet_trust_lock, is_well_formed_facet_id, observe_declared_facet_inventory,
    read_facet_declaration, read_retired_facets, record_retired_facet,
    repair_malformed_retired_facets,
};
use solstone_core_journal_io::{
    PathError, PathOrDay, cli_diagnostics::path_detail, day_dirs, is_not_there, iter_segments,
};

/// What a merge may proceed with, read under the facet trust lock.
pub(crate) struct MergeAdmission {
    pub(crate) source_id: Option<String>,
    pub(crate) destination_id: String,
    source_title: Option<String>,
}

impl MergeAdmission {
    pub(crate) fn retired_entry(&self) -> RetiredFacet {
        RetiredFacet::merged(
            self.source_id.clone(),
            self.destination_id.clone(),
            self.source_title.clone(),
        )
    }
}

/// A declared facet's id (when well formed) and title.
type Declared = (Option<String>, Option<String>);

fn declared_id(journal: &Path, name: &str) -> Result<Option<Declared>, String> {
    let Some(snapshot) =
        read_facet_declaration(journal, name).map_err(|e| facet_copy::store(&e))?
    else {
        return Ok(None);
    };
    let value = snapshot.value();
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| is_well_formed_facet_id(id))
        .map(str::to_owned);
    let title = value
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(Some((id, title)))
}

/// Check a merge before anything moves. The caller holds the facet trust lock.
///
/// The owner's merge joins two live facets; DEST needs a stable id, because
/// SOURCE's name will resolve to it. The doctor's merge folds an undeclared
/// directory into the facet adopted for its name-variant group.
pub(crate) fn admit_facet_merge(
    journal: &Path,
    source: &str,
    destination: &str,
    doctor_orphan: bool,
) -> Result<MergeAdmission, String> {
    let retired = read_retired_facets(journal)
        .entries_for_write()
        .map_err(|e| facet_copy::write(&e))?;
    let Some((destination_id, _)) = declared_id(journal, destination)? else {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.merge.destination.absent",
            [("destination", &(destination))],
        ));
    };
    let Some(destination_id) = destination_id else {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.merge.destination.id",
            [("destination", &(destination))],
        ));
    };
    if retired.get(destination).is_some_and(|entry| {
        entry.redirects() && entry.id.as_deref() != Some(destination_id.as_str())
    }) {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.merge.destination.retired",
            [("destination", &(destination))],
        ));
    }
    let source_declaration = declared_id(journal, source)?;
    if doctor_orphan {
        if source_declaration.is_some() {
            return Err(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.source.declared",
                [("source", &(source))],
            ));
        }
        if retired.get(source).is_some_and(RetiredFacet::redirects) {
            return Err(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.merge.source.retired",
                [("source", &(source))],
            ));
        }
        return Ok(MergeAdmission {
            source_id: None,
            destination_id,
            source_title: None,
        });
    }
    let Some((source_id, source_title)) = source_declaration else {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.merge.source.absent",
            [("source", &(source))],
        ));
    };
    let inventory = observe_declared_facet_inventory(journal).map_err(|e| facet_copy::store(&e))?;
    if inventory.enabled.len() == 1 && inventory.enabled[0] == source {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.merge.source.only",
            [("source", &(source)), ("destination", &(destination))],
        ));
    }
    Ok(MergeAdmission {
        source_id,
        destination_id,
        source_title,
    })
}

/// Queue classification repair after facet names change.
pub(crate) fn enqueue_facet_classifications(journal: &Path) -> Result<(), String> {
    solstone_core_indexer_store::todo::enqueue_token(
        journal,
        solstone_core_indexer_store::todo::Token::Reclassify,
    )
    .map_err(|error| error.to_string())
}

// ---- journal facet doctor ------------------------------------------------

/// A name the action logs show was renamed, merged or deleted, with what it
/// should be recorded as.
#[derive(Debug)]
pub(crate) struct HistoryProposal {
    pub(crate) name: String,
    pub(crate) entry: RetiredFacet,
    pub(crate) evidence: String,
}

#[derive(Debug, Default)]
pub(crate) struct HistoryScan {
    pub(crate) proposals: Vec<HistoryProposal>,
    /// Names the logs mention whose outcome can't be recovered.
    pub(crate) unrecoverable: Vec<String>,
    /// Names the logs show were retired but that are live again: history
    /// reused them before names were permanent. Reported, never recorded,
    /// because recording would hide the live facet's material from its own
    /// agents.
    pub(crate) reused: Vec<String>,
}

#[derive(Debug)]
enum LoggedEvent {
    Renamed {
        old: String,
        new: String,
    },
    Merged {
        source: String,
        dest: String,
        source_id: Option<String>,
    },
    Deleted {
        name: String,
        id: Option<String>,
    },
}

fn read_log_events(journal: &Path) -> Vec<(String, LoggedEvent)> {
    let mut files = Vec::new();
    let actions = journal.join("config/actions");
    if let Ok(entries) = fs::read_dir(&actions) {
        files.extend(entries.flatten().map(|entry| entry.path()));
    }
    if let Ok(facets) = fs::read_dir(journal.join("facets")) {
        for facet in facets.flatten() {
            if let Ok(entries) = fs::read_dir(facet.path().join("logs")) {
                files.extend(entries.flatten().map(|entry| entry.path()));
            }
        }
    }
    let text_field = |params: &Value, key: &str| {
        params
            .get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let mut events = Vec::new();
    for path in files {
        if path.extension().and_then(|ext| ext.to_str()) != Some("jsonl") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for line in text.lines() {
            let Ok(record) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let timestamp = record
                .get("timestamp")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let params = record.get("params").cloned().unwrap_or(Value::Null);
            let event = match record.get("action").and_then(Value::as_str) {
                // A title change logs old_title/new_title and never moves a name.
                Some("facet_rename") => match (
                    text_field(&params, "old_name"),
                    text_field(&params, "new_name"),
                ) {
                    (Some(old), Some(new)) if old != new => Some(LoggedEvent::Renamed { old, new }),
                    _ => None,
                },
                Some("facet_merge") => {
                    match (text_field(&params, "source"), text_field(&params, "dest")) {
                        (Some(source), Some(dest)) if source != dest => Some(LoggedEvent::Merged {
                            source,
                            dest,
                            source_id: text_field(&params, "source_id")
                                .filter(|id| is_well_formed_facet_id(id)),
                        }),
                        _ => None,
                    }
                }
                Some("facet_delete") => {
                    text_field(&params, "name").map(|name| LoggedEvent::Deleted {
                        id: text_field(&params, "id").filter(|id| is_well_formed_facet_id(id)),
                        name,
                    })
                }
                _ => None,
            };
            if let Some(event) = event {
                events.push((timestamp, event));
            }
        }
    }
    events.sort_by(|left, right| left.0.cmp(&right.0));
    events
}

/// Live facet directory names mapped to their ids.
fn live_facets(journal: &Path) -> Result<BTreeMap<String, Option<String>>, String> {
    let mut live = BTreeMap::new();
    for name in solstone_core_facets::list_declared_facet_names(journal)
        .map_err(|e| facet_copy::store(&e))?
    {
        let id = declared_id(journal, &name)?.and_then(|(id, _)| id);
        live.insert(name, id);
    }
    Ok(live)
}

/// Direct facet folder names currently held in the trash (any non-erasing item
/// at `facets/<name>`). Fails closed on trash listing errors so callers never
/// treat an unreadable trash as empty.
fn trashed_facet_names(journal: &Path) -> Result<BTreeSet<String>, String> {
    Ok(solstone_core_trash::held_paths(journal)
        .map_err(|e| facet_copy::trash(&e))?
        .into_iter()
        .filter_map(|path| {
            path.strip_prefix("facets/")
                .filter(|name| solstone_core_facets::facet_trash::facet_name(name))
                .map(str::to_owned)
        })
        .collect())
}

/// Propose retired entries from the action logs. Only names that are neither
/// live, waiting in the trash, nor already recorded are proposed. A delete
/// proposes nothing: a deleted facet waits in the trash, and its name is free.
pub(crate) fn scan_history(
    journal: &Path,
    retired: &BTreeMap<String, RetiredFacet>,
) -> Result<HistoryScan, String> {
    let live = live_facets(journal)?;
    let trashed = trashed_facet_names(journal)?;
    let events = read_log_events(journal);
    // Where each name went next, in log order; the last event for a name wins.
    let mut next: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut logged_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut mentioned = BTreeSet::new();
    for (_, event) in &events {
        match event {
            LoggedEvent::Renamed { old, new } => {
                next.insert(old.clone(), Some(new.clone()));
                mentioned.insert(old.clone());
            }
            LoggedEvent::Merged {
                source,
                dest,
                source_id,
            } => {
                next.insert(source.clone(), Some(dest.clone()));
                if let Some(id) = source_id {
                    logged_ids.insert(source.clone(), id.clone());
                }
                mentioned.insert(source.clone());
            }
            LoggedEvent::Deleted { name, id } => {
                next.insert(name.clone(), None);
                if let Some(id) = id {
                    logged_ids.insert(name.clone(), id.clone());
                }
                mentioned.insert(name.clone());
            }
        }
    }
    let mut scan = HistoryScan::default();
    for name in mentioned {
        if retired.contains_key(&name) || trashed.contains(&name) {
            continue;
        }
        if live.contains_key(&name) {
            // A logged delete or merge of a facet that is still here either
            // failed or was undone; a name retired and then reused is only
            // reported.
            if next.get(&name).is_some_and(Option::is_some) {
                scan.reused.push(name);
            }
            continue;
        }
        // Follow the name forward to where it lives now.
        let mut current = name.clone();
        let mut outcome: Option<Option<String>> = None;
        for _ in 0..64 {
            match next.get(&current) {
                Some(Some(to)) => {
                    if let Some(Some(id)) = live.get(to) {
                        outcome = Some(Some(id.clone()));
                        break;
                    }
                    current = to.clone();
                }
                Some(None) => {
                    outcome = Some(None);
                    break;
                }
                None => break,
            }
        }
        let id = logged_ids.get(&name).cloned();
        match outcome {
            Some(Some(successor)) => {
                let state = match next.get(&name) {
                    Some(Some(to)) if events.iter().any(|(_, event)| matches!(event, LoggedEvent::Renamed { old, new } if *old == name && new == to)) => {
                        RetiredFacetState::Renamed
                    }
                    _ => RetiredFacetState::Merged,
                };
                let entry = match state {
                    RetiredFacetState::Renamed => RetiredFacet::renamed(id, successor),
                    _ => RetiredFacet::merged(id, successor, None),
                };
                scan.proposals.push(HistoryProposal {
                    evidence: {
                        let destination = current_live_name(&live, entry.successor.as_deref());
                        if state == RetiredFacetState::Renamed {
                            cli_copy::display_for(
                                crate::terminal_language(),
                                "journal.cli.journal.facet.doctor.history.renamed",
                                [("name", &(name)), ("destination", &(destination))],
                            )
                        } else {
                            cli_copy::display_for(
                                crate::terminal_language(),
                                "journal.cli.journal.facet.doctor.history.merged",
                                [("name", &(name)), ("destination", &(destination))],
                            )
                        }
                    },
                    name,
                    entry,
                });
            }
            Some(None) => {}
            None => scan.unrecoverable.push(name),
        }
    }
    Ok(scan)
}

fn current_live_name(live: &BTreeMap<String, Option<String>>, id: Option<&str>) -> String {
    live.iter()
        .find(|(_, live_id)| live_id.as_deref() == id)
        .map(|(name, _)| name.clone())
        .unwrap_or_default()
}

/// Names stored in segment assignments or per-segment `talents/<name>/`
/// folders that match no live facet and no retired entry, with a count and
/// the first and last day they appear.
pub(crate) fn scan_unresolved_references(
    journal: &Path,
    retired: &BTreeMap<String, RetiredFacet>,
) -> Result<BTreeMap<String, (usize, String, String)>, String> {
    let live = live_facets(journal)?;
    // A facet waiting in the trash is still the owner's: its name isn't one
    // to retire into another facet.
    let trashed = trashed_facet_names(journal)?;
    let known = |name: &str| {
        live.contains_key(name) || retired.contains_key(name) || trashed.contains(name)
    };
    let mut found: BTreeMap<String, (usize, String, String)> = BTreeMap::new();
    let mut note = |name: &str, day: &str| {
        let entry = found
            .entry(name.to_owned())
            .or_insert_with(|| (0, day.to_owned(), day.to_owned()));
        entry.0 += 1;
        if day < entry.1.as_str() {
            entry.1 = day.to_owned();
        }
        if day > entry.2.as_str() {
            entry.2 = day.to_owned();
        }
    };
    let unread = |error| path_detail(crate::terminal_language(), &error);
    let shut = |path: &Path, source: io::Error| {
        let path = path.to_owned();
        unread(PathError::Io { path, source })
    };
    for day_name in day_dirs(journal).map_err(unread)?.into_keys() {
        for segment in iter_segments(journal, PathOrDay::Day(&day_name)).map_err(unread)? {
            let talents = segment.path().join("talents");
            let facets = talents.join("facets.json");
            let rows = match fs::read(&facets) {
                Ok(rows) => rows,
                Err(error) if is_not_there(&error) => Vec::new(),
                Err(error) => return Err(shut(&facets, error)),
            };
            if let Ok(Value::Array(rows)) = serde_json::from_slice::<Value>(&rows) {
                for row in rows {
                    if let Some(name) = row.get("facet").and_then(Value::as_str)
                        && !known(name)
                    {
                        note(name, &day_name);
                    }
                }
            }
            let children = match fs::read_dir(&talents) {
                Ok(children) => children,
                Err(error) if is_not_there(&error) => continue,
                Err(error) => return Err(shut(&talents, error)),
            };
            for child in children.flatten() {
                if child.file_type().is_ok_and(|kind| kind.is_dir()) {
                    let name = child.file_name().to_string_lossy().into_owned();
                    if !known(&name) {
                        note(&name, &day_name);
                    }
                }
            }
        }
    }
    Ok(found)
}

/// Dot-named folders under `facets/`: merge leftovers, and anything else that
/// declares a facet it can never be.
pub(crate) fn scan_dot_directories(journal: &Path) -> (Vec<String>, Vec<String>) {
    let mut leftovers = Vec::new();
    let mut hidden = Vec::new();
    if let Ok(entries) = fs::read_dir(journal.join("facets")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            if name.starts_with(".facet-merge-") {
                leftovers.push(name);
            } else if !matches!(
                solstone_core_facets::observe_facet_destination(journal, &name),
                Ok(solstone_core_facets::DestinationObservation::Absent)
            ) {
                hidden.push(name);
            }
        }
    }
    leftovers.sort();
    hidden.sort();
    (leftovers, hidden)
}

/// A facet merge's leftover folders: copies a live facet already holds, and
/// those that may hold the only copy of something, which are never to be
/// deleted by hand. The sort is the facet store's, shared with its self-heal.
pub(crate) fn sort_merge_leftovers(
    journal: &Path,
    leftovers: Vec<String>,
) -> Result<(Vec<String>, Vec<String>), String> {
    solstone_core_facets::facet_trash::sort_merge_leftovers(journal, leftovers)
        .map_err(|e| facet_copy::store(&e))
}

/// Result of checking and, if malformed, rebuilding `facets/retired.json`.
#[derive(Debug)]
pub(crate) enum RetiredRepair {
    NotMalformed,
    Unreadable(RetiredRecordError),
    Repaired(String),
}

#[cfg(test)]
thread_local! {
    static BEFORE_REPAIR_HOOK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        std::cell::RefCell::new(None);
}

#[cfg(test)]
pub(crate) fn with_before_repair<T>(hook: impl FnOnce() + 'static, op: impl FnOnce() -> T) -> T {
    BEFORE_REPAIR_HOOK.with(|slot| {
        assert!(slot.borrow().is_none(), "before-repair hook already set");
        *slot.borrow_mut() = Some(Box::new(hook));
    });
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            BEFORE_REPAIR_HOOK.with(|slot| {
                slot.borrow_mut().take();
            });
        }
    }
    let _reset = Reset;
    op()
}

/// Repair a `facets/retired.json` that exists but does not parse. The damaged
/// bytes are preserved exclusively beside it, and the rebuilt record is
/// published in one atomic write from its last good copy, then the action
/// logs, then every name the damaged file still shows, without modifying
/// `.prev`. A name neither traces is recorded as deleted, which leads nowhere.
/// An unreadable record is left alone; an unreadable or malformed `.prev`
/// backup stops safely without modifying any file.
pub(crate) fn repair_malformed_retired_file(journal: &Path) -> Result<RetiredRepair, String> {
    #[cfg(test)]
    if let Some(hook) = BEFORE_REPAIR_HOOK.with(|slot| slot.borrow_mut().take()) {
        hook();
    }

    enum RepairError {
        Write(solstone_core_facets::FacetWriteError),
        Message(String),
    }

    impl From<solstone_core_facets::FacetWriteError> for RepairError {
        fn from(error: solstone_core_facets::FacetWriteError) -> Self {
            Self::Write(error)
        }
    }

    let outcome = repair_malformed_retired_facets(journal, |damaged, mut recovered| {
        let history = scan_history(journal, &recovered).map_err(RepairError::Message)?;
        for proposal in history.proposals {
            recovered.entry(proposal.name).or_insert(proposal.entry);
        }
        let live = live_facets(journal).map_err(RepairError::Message)?;
        let mut reserved = Vec::new();
        for name in names_in_damaged_file(damaged) {
            if recovered.contains_key(&name) || live.contains_key(&name) {
                continue;
            }
            recovered.insert(name.clone(), RetiredFacet::deleted(None, None));
            reserved.push(name);
        }
        Ok((recovered, reserved))
    })
    .map_err(|error| match error {
        RepairError::Write(error) => facet_copy::write(&error),
        RepairError::Message(message) => message,
    })?;

    match outcome {
        RetiredRepairOutcome::NotMalformed => Ok(RetiredRepair::NotMalformed),
        RetiredRepairOutcome::Unreadable(detail) => Ok(RetiredRepair::Unreadable(detail)),
        RetiredRepairOutcome::Repaired {
            detail,
            evidence_path,
            report: reserved,
        } => {
            let mut message = cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.doctor.retired.rebuilt",
                [
                    ("path", &(evidence_path.display())),
                    ("detail", &facet_copy::retired(&detail)),
                ],
            );
            if !reserved.is_empty() {
                message.push_str(&format!(
                    " {}",
                    cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.doctor.retired.reserved",
                        [("names", &(reserved.join(", ")))]
                    )
                ));
            }
            Ok(RetiredRepair::Repaired(message))
        }
    }
}

/// Keys that sit directly under `"names"` in a damaged file, found by a
/// forgiving scan, kept only when they are valid facet names.
fn names_in_damaged_file(text: &str) -> Vec<String> {
    let Some(start) = text.find("\"names\"") else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let mut depth = 0usize;
    let mut chars = text[start + 7..].char_indices().peekable();
    while let Some((_, character)) = chars.next() {
        match character {
            '{' => depth += 1,
            '}' => {
                if depth <= 1 {
                    break;
                }
                depth -= 1;
            }
            '"' if depth == 1 => {
                let mut key = String::new();
                for (_, next) in chars.by_ref() {
                    if next == '"' {
                        break;
                    }
                    key.push(next);
                }
                let followed_by_colon = chars
                    .clone()
                    .find(|(_, next)| !next.is_whitespace())
                    .is_some_and(|(_, next)| next == ':');
                if followed_by_colon && valid_facet_name(&key) {
                    names.push(key);
                }
            }
            _ => {}
        }
    }
    names
}

fn valid_facet_name(name: &str) -> bool {
    let mut characters = name.chars();
    matches!(characters.next(), Some(character) if character.is_ascii_alphanumeric())
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

/// `journal facet doctor --retire NAME (--into FACET | --deleted)`: record a
/// historical name the logs can't explain. References to it then resolve to
/// FACET, or to no facet.
pub(crate) fn retire_name(
    journal: &Path,
    name: &str,
    into: Option<&str>,
) -> Result<String, String> {
    if !valid_facet_name(name) {
        return Err(cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.retire.name",
            [("name", &(name))],
        ));
    }
    let entry = {
        let _trust = hold_facet_trust_lock(journal).map_err(|e| facet_copy::trust(&e))?;
        if journal.join("facets").join(name).exists() {
            return Err(cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.retire.folder",
                [("name", &(name))],
            ));
        }
        let entry = match into {
            Some(target) => {
                if trashed_facet_names(journal)?.contains(name) {
                    return Err(cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.retire.trashed",
                        [("name", &(name))],
                    ));
                }
                let Some((Some(id), _)) = declared_id(journal, target)? else {
                    return Err(cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.facet.retire.target",
                        [("target", &(target))],
                    ));
                };
                RetiredFacet::merged(None, id, None)
            }
            None => RetiredFacet::deleted(None, None),
        };
        record_retired_facet(journal, name, entry.clone()).map_err(|e| facet_copy::write(&e))?;
        let _ = append_action_log(
            journal,
            None,
            "cli",
            "user",
            "facet_retire",
            serde_json::json!({
                "name": name,
                "state": if into.is_some() { "merged" } else { "deleted" },
                "successor": entry.successor,
                "into": into,
            }),
        );
        entry
    };
    enqueue_facet_classifications(journal)?;
    Ok(match (into, entry.successor.is_some()) {
        (Some(target), true) => {
            format!(
                "{}\n",
                cli_copy::display_for(
                    crate::terminal_language(),
                    "journal.cli.journal.facet.retire.merged",
                    [("name", &(name)), ("target", &(target))]
                )
            )
        }
        _ => format!(
            "{}\n",
            cli_copy::display_for(
                crate::terminal_language(),
                "journal.cli.journal.facet.retire.deleted",
                [("name", &(name))]
            )
        ),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use solstone_core_facets::{
        RetiredFacet, RetiredFacetState, create_facet, facet_name_is_free, read_retired_facets,
        record_retired_facet, retired_facet_entry,
    };

    use super::{
        RetiredRepair, admit_facet_merge, repair_malformed_retired_file, retire_name, scan_history,
    };

    const PERSONAL: &str = "44444444-4444-4444-8444-444444444444";
    const WORK: &str = "55555555-5555-4555-8555-555555555555";
    const X: &str = "77777777-7777-4777-8777-777777777777";

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Journal(PathBuf);
    impl Journal {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "solstone-core-journal-cli-facet-names-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("config/actions")).expect("journal");
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
        fn declare(&self, name: &str, id: &str, muted: bool) {
            let dir = self.0.join("facets").join(name);
            fs::create_dir_all(&dir).expect("facet");
            let muted = if muted { r#","muted":true"# } else { "" };
            fs::write(
                dir.join("facet.json"),
                format!(r#"{{"id":"{id}","title":"{name}"{muted}}}"#),
            )
            .expect("declaration");
        }
        fn log(&self, lines: &[&str]) {
            fs::write(
                self.0.join("config/actions/20260101.jsonl"),
                lines.join("\n") + "\n",
            )
            .expect("log");
        }
    }
    impl Drop for Journal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn history_recovers_renames_and_merges_of_names_that_no_longer_exist() {
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        journal.declare("work-life", WORK, false);
        fs::create_dir_all(journal.path().join("facets/work-life/logs")).expect("logs");
        fs::write(
            journal.path().join("facets/work-life/logs/20260101.jsonl"),
            r#"{"timestamp":"2026-01-01T00:00:01Z","action":"facet_rename","params":{"old_name":"work","new_name":"work-life"}}
"#,
        )
        .expect("rename log");
        journal.log(&[
            r#"{"timestamp":"2026-01-01T00:00:02Z","action":"facet_merge","params":{"source":"side","dest":"work"}}"#,
            r#"{"timestamp":"2026-01-01T00:00:03Z","action":"facet_delete","params":{"name":"old"}}"#,
            // A title change, a delete that never happened and a merge that
            // rolled back all leave the live facet alone.
            r#"{"timestamp":"2026-01-01T00:00:04Z","action":"facet_rename","params":{"old_title":"Personal","new_title":"Home"}}"#,
            r#"{"timestamp":"2026-01-01T00:00:05Z","action":"facet_delete","params":{"name":"personal"}}"#,
        ]);
        let scan = scan_history(journal.path(), &Default::default()).expect("scan");
        let found = scan
            .proposals
            .iter()
            .map(|proposal| {
                (
                    proposal.name.as_str(),
                    proposal.entry.state,
                    proposal.entry.successor.clone(),
                )
            })
            .collect::<Vec<_>>();
        assert!(found.contains(&("work", RetiredFacetState::Renamed, Some(WORK.to_owned()))));
        assert!(found.contains(&("side", RetiredFacetState::Merged, Some(WORK.to_owned()))));
        // A delete proposes nothing: the facet waits in the trash.
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(scan.reused.is_empty());
    }

    #[test]
    fn a_name_retired_and_later_reused_is_reported_never_recorded() {
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        journal.declare("x", X, false);
        journal.declare("work", WORK, false);
        fs::create_dir_all(journal.path().join("facets/x/logs")).expect("logs");
        fs::write(
            journal.path().join("facets/x/logs/20260101.jsonl"),
            r#"{"timestamp":"2026-01-01T00:00:01Z","action":"facet_rename","params":{"old_name":"work","new_name":"x"}}
"#,
        )
        .expect("rename log");
        let scan = scan_history(journal.path(), &Default::default()).expect("scan");
        assert!(scan.proposals.is_empty());
        assert_eq!(scan.reused, vec!["work".to_owned()]);
    }

    #[test]
    fn retire_records_a_historical_name_and_refuses_one_that_exists() {
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        journal.declare("work", WORK, false);
        retire_name(journal.path(), "job", Some("work")).expect("retire");
        let entry = retired_facet_entry(journal.path(), "job").unwrap().unwrap();
        assert_eq!(entry.successor.as_deref(), Some(WORK));
        assert!(retire_name(journal.path(), "work", None).is_err());
        retire_name(journal.path(), "gone", None).expect("retire deleted");
        let entry = retired_facet_entry(journal.path(), "gone")
            .unwrap()
            .unwrap();
        assert_eq!(entry.state, RetiredFacetState::Deleted);
    }

    #[test]
    fn a_malformed_record_is_rebuilt_without_freeing_any_name() {
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        journal.declare("work", WORK, false);
        retire_name(journal.path(), "job", Some("work")).expect("retire");
        retire_name(journal.path(), "later", None).expect("second write keeps a last good copy");
        let record = journal.path().join("facets/retired.json");
        // Damage the file: it still shows the names it reserved, including
        // one the last good copy and the logs don't know, and a live name.
        fs::write(
            &record,
            br#"{"names":{"job":{"state":"merged"},"later":{},"mystery":{"state":"merged"},"work":{},"#,
        )
        .expect("damage");
        let RetiredRepair::Repaired(message) =
            repair_malformed_retired_file(journal.path()).expect("repair")
        else {
            panic!("expected repaired");
        };
        assert!(message.contains("mystery"), "{message}");
        let entries = read_retired_facets(journal.path()).entries();
        assert_eq!(entries["job"].successor.as_deref(), Some(WORK));
        assert_eq!(entries["mystery"].state, RetiredFacetState::Deleted);
        assert!(entries.contains_key("later"));
        assert!(
            !entries.contains_key("work"),
            "a live name is never reserved"
        );
        assert!(
            fs::read_dir(journal.path().join("facets"))
                .unwrap()
                .flatten()
                .any(|entry| entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("retired.json.malformed-"))
        );
    }

    // Unix mode bits make the record unreadable; Windows has no equivalent here.
    #[cfg(unix)]
    #[test]
    fn an_unreadable_record_is_left_where_it_is() {
        use std::os::unix::fs::PermissionsExt;
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        let record = journal.path().join("facets/retired.json");
        fs::write(&record, b"{}").expect("record");
        fs::set_permissions(&record, fs::Permissions::from_mode(0o000)).expect("chmod");
        if fs::read(&record).is_ok() {
            // Running with privileges that ignore file modes; nothing to prove.
            return;
        }
        assert!(matches!(
            repair_malformed_retired_file(journal.path()).unwrap(),
            RetiredRepair::Unreadable(_)
        ));
        fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).expect("chmod back");
        assert_eq!(fs::read(&record).unwrap(), b"{}");
    }

    #[test]
    fn a_deleted_entry_never_holds_back_a_merge_and_a_merged_one_does() {
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        journal.declare("work", WORK, false);
        // An earlier build's deleted entry for another facet of the name, and
        // one for an orphan folder's.
        fs::write(
            journal.path().join("facets/retired.json"),
            format!(
                r#"{{"names":{{"work":{{"state":"deleted","id":"{X}"}},"loose":{{"state":"deleted","id":null}},"side":{{"state":"merged","id":null,"successor":"{WORK}"}}}}}}"#
            ),
        )
        .expect("record");
        admit_facet_merge(journal.path(), "personal", "work", false).expect("admitted");
        admit_facet_merge(journal.path(), "loose", "work", true).expect("orphan admitted");
        assert!(admit_facet_merge(journal.path(), "side", "work", true).is_err());
    }

    #[test]
    fn a_name_in_the_trash_is_never_offered_for_retiring() {
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        journal.declare("work", WORK, false);
        let segment = journal
            .path()
            .join("chronicle/20260801/default/090000_300/talents");
        fs::create_dir_all(&segment).expect("segment");
        fs::write(
            segment.join("facets.json"),
            br#"[{"facet":"work"},{"facet":"elsewhere"}]"#,
        )
        .expect("assignment");
        solstone_core_facets::delete_facet(
            &solstone_core_removals::Removal::begin(
                journal.path(),
                solstone_core_removals::Action::FacetDelete,
                solstone_core_removals::Surface::Cli,
            ),
            "work",
        )
        .expect("trashed");
        let found =
            super::scan_unresolved_references(journal.path(), &Default::default()).expect("scan");
        assert_eq!(
            found.keys().collect::<Vec<_>>(),
            vec!["elsewhere"],
            "{found:?}"
        );
    }

    /// Names are offered for retiring from this list, so it's whole or it fails.
    #[cfg(unix)]
    #[test]
    fn a_day_that_cant_be_read_is_never_a_day_without_names() {
        use std::os::unix::fs::PermissionsExt;
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        let stream = journal.path().join("chronicle/20260801/default");
        let talents = stream.join("090000_300/talents");
        fs::create_dir_all(&talents).expect("segment");
        fs::write(talents.join("facets.json"), br#"[{"facet":"elsewhere"}]"#).expect("facets");
        let scan = || super::scan_unresolved_references(journal.path(), &Default::default());
        for shut in talents
            .ancestors()
            .take(5)
            .chain([talents.join("facets.json").as_path()])
        {
            fs::set_permissions(shut, fs::Permissions::from_mode(0o000)).expect("shut");
            let found = scan();
            fs::set_permissions(shut, fs::Permissions::from_mode(0o755)).expect("open");
            assert!(found.is_err(), "{}: {found:?}", shut.display());
        }
        assert_eq!(scan().expect("scan").len(), 1);
    }

    #[test]
    fn a_merge_that_would_leave_no_enabled_facet_is_refused() {
        let journal = Journal::new();
        journal.declare("personal", PERSONAL, false);
        journal.declare("work", WORK, true);
        let refusal = admit_facet_merge(journal.path(), "personal", "work", false)
            .err()
            .expect("refused");
        assert!(refusal.contains("only facet that isn't muted"), "{refusal}");
        // DEST needs a stable id for SOURCE's name to resolve to.
        fs::write(
            journal.path().join("facets/work/facet.json"),
            br#"{"title":"work"}"#,
        )
        .expect("id-less");
        journal.declare("x", X, false);
        assert!(
            admit_facet_merge(journal.path(), "x", "work", false)
                .err()
                .expect("refused")
                .contains("no stable id")
        );
    }

    const ORCHID: &str = "88888888-8888-4888-8888-888888888888";
    const JUNIPER: &str = "99999999-9999-4999-8999-999999999999";
    const CEDAR: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";

    fn trash_facet(journal: &Path, name: &str) -> solstone_core_trash::Item {
        let index = solstone_core_indexer_store::RetentionIndex::with_locale(
            journal,
            crate::terminal_language(),
        );
        let facets = solstone_core_facets::facet_trash::Facets::new(&index);
        facets
            .trash(
                journal,
                name,
                solstone_core_removals::Action::FacetDelete,
                solstone_core_removals::Surface::Cli,
            )
            .expect("trash facet")
    }

    fn recover_facet(
        journal: &Path,
        item_id: &str,
    ) -> Result<solstone_core_trash::Item, solstone_core_trash::TrashError> {
        let index = solstone_core_indexer_store::RetentionIndex::with_locale(
            journal,
            crate::terminal_language(),
        );
        let facets = solstone_core_facets::facet_trash::Facets::new(&index);
        solstone_core_trash::attach(
            journal,
            &[&facets],
            item_id,
            solstone_core_removals::Action::Recover,
            solstone_core_removals::Surface::Cli,
        )
    }

    fn action_log_files(journal: &Path) -> Vec<PathBuf> {
        let dir = journal.join("config/actions");
        let Ok(entries) = fs::read_dir(&dir) else {
            return Vec::new();
        };
        entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("jsonl"))
            .collect()
    }

    #[test]
    fn retire_into_refuses_trashed_facet_without_side_effects_and_recovery_reopens_it() {
        let journal = Journal::new();
        journal.declare("juniper", JUNIPER, false);
        journal.declare("orchid", ORCHID, false);
        let segment = journal
            .path()
            .join("chronicle/20260801/default/090000_300/talents");
        fs::create_dir_all(&segment).expect("segment");
        fs::write(segment.join("facets.json"), br#"[{"facet":"orchid"}]"#).expect("facets");

        let trashed = trash_facet(journal.path(), "orchid");

        // Doctor unresolved-reference scan excludes the trashed facet.
        let unresolved =
            super::scan_unresolved_references(journal.path(), &Default::default()).expect("scan");
        assert!(unresolved.is_empty(), "{unresolved:?}");

        // Manual --retire --into refuses with the localized refusal and writes nothing.
        let refusal = retire_name(journal.path(), "orchid", Some("juniper"))
            .expect_err("trashed facet must not be redirected");
        let expected = solstone_core_cli_copy::display_for(
            crate::terminal_language(),
            "journal.cli.journal.facet.retire.trashed",
            [("name", &"orchid")],
        );
        assert_eq!(refusal, expected);
        assert!(!journal.path().join("facets/retired.json").exists());
        assert!(action_log_files(journal.path()).is_empty());
        let todo = solstone_core_indexer_todo::inspect(journal.path()).expect("inspect todo");
        assert!(
            !todo
                .keys
                .iter()
                .any(|key| key == solstone_core_indexer_todo::Token::Reclassify.key()),
            "refused retire must not enqueue Reclassify: {:?}",
            todo.keys
        );

        // Recovery succeeds and reopens the declared facet with its original identity.
        let recovered = recover_facet(journal.path(), &trashed.id).expect("recover trashed facet");
        assert_eq!(recovered.id, trashed.id);
        let reopened: serde_json::Value = serde_json::from_slice(
            &fs::read(journal.path().join("facets/orchid/facet.json")).expect("reopened facet"),
        )
        .expect("valid json");
        assert_eq!(reopened["id"], ORCHID);
        assert_eq!(reopened["title"], "orchid");

        // Keep Facets::hold's NAME_REDIRECTED refusal intact when a redirect does exist.
        let trashed_again = trash_facet(journal.path(), "orchid");
        record_retired_facet(
            journal.path(),
            "orchid",
            RetiredFacet::merged(None, JUNIPER.to_owned(), None),
        )
        .expect("foreign redirect");
        let blocked = recover_facet(journal.path(), &trashed_again.id)
            .expect_err("redirected name must still refuse recovery");
        assert_eq!(
            solstone_core_facets::facet_trash::failure_key(&blocked),
            "name_redirected"
        );
    }

    #[test]
    fn retire_into_refuses_when_trash_listing_fails_without_writing_anything() {
        let journal = Journal::new();
        journal.declare("juniper", JUNIPER, false);

        // Cross-platform trash listing failure: malformed item.json inside a valid-id trash folder.
        let bad_item = journal
            .path()
            .join(".trash/0190a3c5-6f9b-4c4e-9d5c-0123456789ab");
        fs::create_dir_all(&bad_item).expect("trash item dir");
        fs::write(bad_item.join("item.json"), b"{not valid json").expect("corrupt item");

        assert!(retire_name(journal.path(), "legacy", Some("juniper")).is_err());
        assert!(!journal.path().join("facets/retired.json").exists());
        assert!(action_log_files(journal.path()).is_empty());
        let todo = solstone_core_indexer_todo::inspect(journal.path()).expect("inspect todo");
        assert!(
            !todo
                .keys
                .iter()
                .any(|key| key == solstone_core_indexer_todo::Token::Reclassify.key()),
            "trash listing failure must not enqueue Reclassify: {:?}",
            todo.keys
        );

        // Clean up the corrupt trash item and confirm a real orphan still redirects.
        fs::remove_dir_all(&bad_item).expect("clean corrupt item");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let trash_dir = journal.path().join(".trash");
            fs::set_permissions(&trash_dir, fs::Permissions::from_mode(0o000)).expect("shut trash");
            if fs::read_dir(&trash_dir).is_err() {
                assert!(retire_name(journal.path(), "legacy", Some("juniper")).is_err());
                assert!(!journal.path().join("facets/retired.json").exists());
                assert!(action_log_files(journal.path()).is_empty());
                let todo =
                    solstone_core_indexer_todo::inspect(journal.path()).expect("inspect todo");
                assert!(
                    !todo
                        .keys
                        .iter()
                        .any(|key| key == solstone_core_indexer_todo::Token::Reclassify.key()),
                    "unreadable trash must not enqueue Reclassify: {:?}",
                    todo.keys
                );
            }
            fs::set_permissions(&trash_dir, fs::Permissions::from_mode(0o755)).expect("open trash");
        }

        retire_name(journal.path(), "legacy", Some("juniper")).expect("real orphan redirects");
        let entry = retired_facet_entry(journal.path(), "legacy")
            .expect("read")
            .expect("recorded");
        assert_eq!(entry.successor.as_deref(), Some(JUNIPER));
    }

    #[test]
    fn retire_deleted_unchanged_and_non_facet_trash_paths_do_not_block_retire_into() {
        let journal = Journal::new();
        journal.declare("juniper", JUNIPER, false);
        journal.declare("orchid", ORCHID, false);
        let trashed = trash_facet(journal.path(), "orchid");

        // --deleted stays unchanged and does not block recovery of a trashed facet.
        retire_name(journal.path(), "orchid", None).expect("--deleted succeeds");
        let entry = retired_facet_entry(journal.path(), "orchid")
            .expect("read")
            .expect("deleted entry");
        assert_eq!(entry.state, RetiredFacetState::Deleted);
        recover_facet(journal.path(), &trashed.id)
            .expect("recovery still succeeds after --deleted");

        // Dot-prefixed merge-drop folders and nested facet paths in Trash are not direct facet holds.
        let write_trash_item = |id: &str, original: &str| {
            let mut item = trashed.clone();
            item.id = id.to_owned();
            item.paths = vec![original.to_owned()];
            let dir = journal.path().join(".trash").join(id);
            fs::create_dir_all(&dir).expect("trash dir");
            fs::write(
                dir.join("item.json"),
                serde_json::to_string(&item).expect("serialize trash item"),
            )
            .expect("item.json");
        };
        write_trash_item(
            "0190a3c5-6f9b-4c4e-9d5c-111111111111",
            "facets/.facet-merge-tx1.dropped",
        );
        write_trash_item(
            "0190a3c5-6f9b-4c4e-9d5c-222222222222",
            "facets/legacy/notes.md",
        );

        let segment = journal
            .path()
            .join("chronicle/20260801/default/090000_300/talents");
        fs::create_dir_all(&segment).expect("segment");
        fs::write(segment.join("facets.json"), br#"[{"facet":"legacy"}]"#).expect("facets");
        let unresolved =
            super::scan_unresolved_references(journal.path(), &Default::default()).expect("scan");
        assert!(unresolved.contains_key("legacy"), "{unresolved:?}");

        retire_name(journal.path(), "legacy", Some("juniper"))
            .expect("nested/dot trash items do not block retiring direct orphan name");
        assert_eq!(
            retired_facet_entry(journal.path(), "legacy")
                .expect("read")
                .expect("entry")
                .successor
                .as_deref(),
            Some(JUNIPER)
        );
    }

    #[test]
    fn scan_history_skips_trashed_facet_while_proposing_other_history_and_fails_closed() {
        let journal = Journal::new();
        journal.declare("juniper", JUNIPER, false);
        journal.declare("orchid", ORCHID, false);
        journal.log(&[
            r#"{"timestamp":"2026-01-01T00:00:01Z","action":"facet_rename","params":{"old_name":"orchid","new_name":"juniper"}}"#,
            r#"{"timestamp":"2026-01-01T00:00:02Z","action":"facet_rename","params":{"old_name":"legacy","new_name":"juniper"}}"#,
        ]);

        // Trash orchid without writing a facet_delete action log.
        let trashed = trash_facet(journal.path(), "orchid");

        let scan = scan_history(journal.path(), &Default::default()).expect("scan");
        let proposed: Vec<&str> = scan.proposals.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(proposed, vec!["legacy"]);

        // Applying the proposed history leaves orchid recoverable from Trash.
        for proposal in scan.proposals {
            record_retired_facet(journal.path(), &proposal.name, proposal.entry).expect("record");
        }
        recover_facet(journal.path(), &trashed.id).expect("orchid recovers cleanly");

        // Corrupt Trash listing fails scan_history closed.
        let bad_item = journal
            .path()
            .join(".trash/0190a3c5-6f9b-4c4e-9d5c-333333333333");
        fs::create_dir_all(&bad_item).expect("bad dir");
        fs::write(bad_item.join("item.json"), b"{bad").expect("bad item");
        assert!(scan_history(journal.path(), &Default::default()).is_err());
    }

    #[test]
    fn repair_recovers_prev_redirects_history_and_deleted_with_real_lookup_and_creation() {
        let journal = Journal::new();
        journal.declare("juniper", JUNIPER, false);
        journal.declare("cedar", CEDAR, false);
        journal.log(&[
            r#"{"timestamp":"2026-01-01T00:00:01Z","action":"facet_merge","params":{"source":"birch","dest":"juniper"}}"#,
        ]);

        let prev_body = format!(
            "{{\n  \"names\": {{\n    \"alder\": {{\"state\": \"merged\", \"id\": null, \"successor\": \"{JUNIPER}\"}},\n    \"maple\": {{\"state\": \"renamed\", \"id\": \"{ORCHID}\", \"successor\": \"{CEDAR}\"}}\n  }}\n}}\n"
        );
        let prev = journal.path().join("facets/retired.json.prev");
        let primary = journal.path().join("facets/retired.json");
        fs::write(&prev, prev_body.as_bytes()).expect("prev");
        let damaged =
            br#"{"names":{"alder":{},"maple":{},"willow":{"state":"merged"},"juniper":{},"#;
        fs::write(&primary, damaged).expect("damaged");

        let RetiredRepair::Repaired(message) =
            repair_malformed_retired_file(journal.path()).expect("repair")
        else {
            panic!("expected repaired");
        };
        assert!(message.contains("willow"), "{message}");
        assert_eq!(
            fs::read(&prev).expect("prev untouched"),
            prev_body.as_bytes()
        );

        let entries = read_retired_facets(journal.path()).entries();
        assert_eq!(entries["alder"].successor.as_deref(), Some(JUNIPER));
        assert_eq!(entries["maple"].successor.as_deref(), Some(CEDAR));
        assert_eq!(entries["maple"].id.as_deref(), Some(ORCHID));
        assert_eq!(entries["birch"].successor.as_deref(), Some(JUNIPER));
        assert_eq!(entries["willow"].state, RetiredFacetState::Deleted);
        assert!(entries["willow"].successor.is_none());
        assert!(!entries.contains_key("juniper"));

        // Verify actual indexer lookup resolution after repair.
        let declarations =
            solstone_core_indexer_store::classification::FacetDeclarationSet::from_journal(
                journal.path(),
            )
            .expect("declarations");
        assert_eq!(
            declarations.live_name_for_reference("alder").as_deref(),
            Some("juniper")
        );
        assert_eq!(
            declarations.live_name_for_reference("maple").as_deref(),
            Some("cedar")
        );
        assert_eq!(
            declarations.live_name_for_reference("birch").as_deref(),
            Some("juniper")
        );
        assert_eq!(declarations.live_name_for_reference("willow"), None);

        // Verify actual creation enforcement: redirects refused, deleted-only reusable.
        assert!(!facet_name_is_free(journal.path(), "alder").expect("free"));
        assert!(!facet_name_is_free(journal.path(), "maple").expect("free"));
        assert!(create_facet(journal.path(), "alder", "Alder", "", "", "", None).is_err());
        assert!(create_facet(journal.path(), "maple", "Maple", "", "", "", None).is_err());
        assert!(facet_name_is_free(journal.path(), "willow").expect("reusable"));
        create_facet(journal.path(), "willow", "Willow", "", "", "", None)
            .expect("deleted-only name can be reused");
    }

    #[test]
    fn repair_stops_safely_on_unreadable_or_malformed_prev_then_retries() {
        let journal = Journal::new();
        journal.declare("juniper", JUNIPER, false);
        let primary = journal.path().join("facets/retired.json");
        let prev = journal.path().join("facets/retired.json.prev");
        let damaged = b"{\"names\":{\"willow\":";
        fs::write(&primary, damaged).expect("damaged");

        // Directory at .prev (cross-platform unreadable) stops before writing anything.
        fs::create_dir(&prev).expect("dir prev");
        assert!(repair_malformed_retired_file(journal.path()).is_err());
        assert_eq!(fs::read(&primary).expect("primary intact"), damaged);
        assert!(
            !fs::read_dir(journal.path().join("facets"))
                .unwrap()
                .flatten()
                .any(|e| e
                    .file_name()
                    .to_string_lossy()
                    .starts_with("retired.json.malformed-"))
        );
        fs::remove_dir(&prev).expect("rm dir prev");

        // Malformed .prev stops before writing anything.
        fs::write(&prev, b"{bad").expect("bad prev");
        assert!(repair_malformed_retired_file(journal.path()).is_err());
        assert_eq!(fs::read(&primary).expect("primary intact"), damaged);
        assert_eq!(fs::read(&prev).expect("prev intact"), b"{bad");

        // Fixing .prev lets retry complete cleanly.
        let good_prev = format!(
            r#"{{"names":{{"alder":{{"state":"merged","id":null,"successor":"{JUNIPER}"}}}}}}"#
        );
        fs::write(&prev, &good_prev).expect("good prev");
        assert!(matches!(
            repair_malformed_retired_file(journal.path()).expect("retry"),
            RetiredRepair::Repaired(_)
        ));
        assert_eq!(
            read_retired_facets(journal.path()).entries()["alder"]
                .successor
                .as_deref(),
            Some(JUNIPER)
        );
    }
}
