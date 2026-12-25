// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Putting back the Experiences a deleted recording was part of, when it is
//! recovered.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_format::content::experiences::{ActivityRef, ExperienceMoment, ExperienceRecord};

use super::{
    COMPOSE_ACTOR, EDIT_BEFORE, EDIT_SET, ExperienceStoreError, compute_activities_span,
    cut_recordings, locked_modify_experiences, touched_key,
};

/// What became of the recordings a kept Experience was made from, worked out by
/// the caller before it is put back. The default says nothing is known: every
/// word stays, and nothing vouches for them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExperienceLosses {
    /// `day/stream/key` of each recording that is gone, as moments name them.
    pub refs: BTreeSet<String>,
    /// Activities with every recording gone.
    pub activities_gone: BTreeSet<ActivityRef>,
    /// Activities with some of their recordings gone.
    pub activities_narrowed: BTreeSet<ActivityRef>,
    /// A recording that is gone had a part in the Experience when it was kept.
    pub had_a_part: bool,
    /// A recording that is gone had been taken out of it before it was kept.
    pub taken_out_before: bool,
    /// Every recording it was made from is known, and in the journal.
    pub all_here: bool,
}

/// Leave out of a kept Experience what recordings that are gone gave it.
/// `None` when nothing it was made from is left.
fn without_losses(
    root: &Path,
    kept: &ExperienceRecord,
    losses: &ExperienceLosses,
) -> Option<ExperienceRecord> {
    let mut back = kept.clone();
    if drops_words(kept, losses) {
        let narrowed = losses
            .activities_narrowed
            .iter()
            .map(|act| touched_key(&kept.primary_facet, act))
            .collect();
        if !cut_recordings(&mut back, &losses.refs, &narrowed, |act| {
            !losses.activities_gone.contains(act)
        }) {
            return None;
        }
        if !back.owner_holds.title {
            back.title.clear();
        }
        if !owner_wrote_last(&back.edits, "locations") {
            back.locations.clear();
        }
        back.entity_refs.clear();
        if back.activities != kept.activities || !losses.activities_narrowed.is_empty() {
            let (started_at, ended_at) =
                compute_activities_span(root, &back.primary_facet, &back.activities);
            back.started_at = started_at;
            back.ended_at = ended_at;
        }
    } else if losses.taken_out_before
        && !back.owner_holds.title
        && !owner_wrote_last(&back.edits, "title")
        && title_composed_at(&back.edits).is_none()
    {
        // Composed since, but the composer gave no title: this one is older.
        back.title.clear();
    }
    // Only words made from recordings that are all here are vouched for.
    if !losses.all_here || drops_words(kept, losses) {
        back.composed_at = None;
    }
    Some(back)
}

/// Whether words of a recording that is gone can be in the kept Experience.
/// Taking a recording out unsets `composed_at`, and only a compose of the row as
/// it then stood sets it again: a copy that has one, of a recording taken out
/// before, was written without it.
fn drops_words(kept: &ExperienceRecord, losses: &ExperienceLosses) -> bool {
    losses.had_a_part || (losses.taken_out_before && kept.composed_at.is_none())
}

/// Drop the earlier words each edit and addition recorded that a recording that
/// is gone can have given: all of them, or for one taken out before the copy was
/// composed again, all up to that compose if it replaced the title too. An
/// addition isn't placed among the edits, so its earlier words always go.
fn drop_old_values(
    back: &mut ExperienceRecord,
    kept: &ExperienceRecord,
    losses: &ExperienceLosses,
) {
    if !losses.had_a_part && !losses.taken_out_before {
        return;
    }
    let until = title_composed_at(&back.edits)
        .filter(|_| !drops_words(kept, losses))
        .unwrap_or(back.edits.len());
    let ExperienceRecord { edits, moments, .. } = back;
    for edit in edits.iter_mut().take(until) {
        let Some(edit) = edit.as_object_mut() else {
            continue;
        };
        edit.remove(EDIT_BEFORE);
        // Rewording one moment recorded them all.
        if let Some(set) = edit
            .get_mut(EDIT_SET)
            .and_then(|set| set.get_mut("moments"))
        {
            *set = json!(still_there(set, moments));
        }
    }
    for addition in &mut back.journal_additions {
        addition.prior = None;
    }
}

/// The moments an edit recorded that the Experience still has, in the same
/// words, as it has them now.
fn still_there<'a>(set: &Value, moments: &'a [ExperienceMoment]) -> Vec<&'a ExperienceMoment> {
    let set = set.as_array().map(Vec::as_slice).unwrap_or_default();
    let says = |had: &Value, field: &str, words: &str| {
        had.get(field).and_then(Value::as_str) == Some(words)
    };
    moments
        .iter()
        .filter(|moment| {
            set.iter()
                .any(|had| says(had, "id", &moment.id) && says(had, "summary", &moment.summary))
        })
        .collect()
}

fn names_field(edit: &Value, field: &str) -> bool {
    edit.get("fields")
        .and_then(Value::as_array)
        .is_some_and(|fields| fields.iter().any(|name| name.as_str() == Some(field)))
}

fn is_compose(edit: &Value) -> bool {
    edit.get("actor").and_then(Value::as_str) == Some(COMPOSE_ACTOR)
}

/// Where the last compose is in an Experience's history, if it wrote the title.
fn title_composed_at(edits: &[Value]) -> Option<usize> {
    let last = edits.iter().rposition(is_compose)?;
    names_field(edits.get(last)?, "title").then_some(last)
}

/// Whether the owner, not a compose, was the last to write `field`.
fn owner_wrote_last(edits: &[Value], field: &str) -> bool {
    edits
        .iter()
        .rev()
        .find(|edit| names_field(edit, field))
        .is_some_and(|edit| !is_compose(edit))
}

/// `(primary_facet, anchor_day, experience_id)` identifier tuple.
pub type ExperienceTriple = (String, String, String);

fn add_missing<T: Clone + PartialEq>(have: &mut Vec<T>, more: &[T]) {
    for item in more {
        if !have.contains(item) {
            have.push(item.clone());
        }
    }
}

/// A kept Experience as it comes back over the one `now` in its place: as it
/// was, with what the owner changed since.
pub(super) fn with_later_owner_edits(
    kept: &ExperienceRecord,
    now: &ExperienceRecord,
) -> ExperienceRecord {
    let mut back = kept.clone();
    let edited = &now.owner_edit_revisions;
    let since = |revision: u64| revision > kept.revision;
    if since(edited.title) {
        back.title.clone_from(&now.title);
        back.owner_holds.title = now.owner_holds.title;
        back.owner_edit_revisions.title = edited.title;
    }
    if since(edited.summary) {
        back.summary.clone_from(&now.summary);
        back.owner_holds.summary = now.owner_holds.summary;
        back.owner_edit_revisions.summary = edited.summary;
    }
    if since(edited.locations) {
        back.locations.clone_from(&now.locations);
        back.owner_edit_revisions.locations = edited.locations;
    }
    if since(edited.activities) {
        add_missing(&mut back.activities, &now.activities);
        if back.activities != kept.activities {
            back.activities.sort();
            back.started_at = kept.started_at.clone().min(now.started_at.clone());
            back.ended_at = kept.ended_at.clone().max(now.ended_at.clone());
            back.membership_source = now.membership_source;
            back.owner_holds.activities = now.owner_holds.activities;
            back.owner_edit_revisions.activities = edited.activities;
        }
    }
    for moment in &now.moments {
        let Some(&revision) = edited.moment_ids.get(&moment.id).filter(|at| since(**at)) else {
            continue;
        };
        match back.moments.iter_mut().find(|had| had.id == moment.id) {
            Some(had) => {
                // The delete took its links to the recording, which is back.
                let kept = std::mem::replace(had, moment.clone());
                add_missing(&mut had.activity_refs, &kept.activity_refs);
                add_missing(&mut had.segment_refs, &kept.segment_refs);
                add_missing(&mut had.media_refs, &kept.media_refs);
            }
            None => back.moments.push(moment.clone()),
        }
        back.owner_holds.moment_ids.insert(moment.id.clone());
        back.owner_edit_revisions
            .moment_ids
            .insert(moment.id.clone(), revision);
        back.owner_edit_revisions.moments = edited.moments;
    }
    back.hidden = now.hidden;
    if back != *kept {
        back.moments.sort_by(|a, b| a.started_at.cmp(&b.started_at));
        back.edits
            .extend(now.edits.iter().skip(kept.edits.len()).cloned());
        back.revision = now.revision.saturating_add(1);
        back.updated_at.clone_from(&now.updated_at);
    }
    back
}

/// Whether an Experience says anything else than the copy it came from, however
/// recently it was composed.
fn changed(copy: &ExperienceRecord, back: &ExperienceRecord) -> bool {
    let mut back = back.clone();
    back.composed_at.clone_from(&copy.composed_at);
    back != *copy
}

/// Restore snapshotted Experiences when a trashed recording is recovered. What
/// the owner changed in one meanwhile stays, and what recordings that are gone
/// gave it stays out.
pub fn restore_experiences_snapshot(
    root: &Path,
    snapshots: &[(ExperienceRecord, ExperienceLosses)],
) -> Result<(Vec<ExperienceTriple>, Vec<String>), ExperienceStoreError> {
    let mut by_day: BTreeMap<(String, String), Vec<&(ExperienceRecord, ExperienceLosses)>> =
        BTreeMap::new();
    for snapshot in snapshots {
        let (snap, _) = snapshot;
        by_day
            .entry((snap.primary_facet.clone(), snap.anchor_day.clone()))
            .or_default()
            .push(snapshot);
    }
    let mut recompose = Vec::new();
    let mut changed_files = Vec::new();
    for ((facet, anchor_day), group) in by_day {
        // Read before the day's hold is taken: it reads activity days.
        let returning: Vec<_> = group
            .into_iter()
            .filter_map(|(snap, losses)| Some((snap, losses, without_losses(root, snap, losses)?)))
            .collect();
        if returning.is_empty() {
            continue;
        }
        locked_modify_experiences(root, &facet, &anchor_day, true, true, |mut rows, _| {
            for (snap, losses, returned) in &returning {
                let existing = rows.iter_mut().find(|row| row.id == snap.id);
                let live_revision = existing.as_ref().map_or(0, |row| row.revision);
                let mut back = match &existing {
                    Some(existing) => with_later_owner_edits(returned, existing),
                    None => returned.clone(),
                };
                drop_old_values(&mut back, snap, losses);
                if changed(snap, returned) {
                    // Not the row a share or a reader saw under that number.
                    back.revision = back.revision.max(live_revision).saturating_add(1);
                }
                match existing {
                    Some(existing) => *existing = back,
                    None => rows.push(back),
                }
            }
            Ok((rows, true, ()))
        })?;
        for (snap, _, _) in &returning {
            recompose.push((facet.clone(), anchor_day.clone(), snap.id.clone()));
        }
        changed_files.push(format!("facets/{facet}/experiences/{anchor_day}.jsonl"));
    }
    Ok((recompose, changed_files))
}
