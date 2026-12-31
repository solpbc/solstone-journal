// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Putting back the Experiences a deleted recording was part of, when it is
//! recovered.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_format::content::experiences::{
    ActivityRef, ExperienceCut, ExperienceMoment, ExperienceRecord, ExperienceWordsSnapshot,
};

use super::merge::{ReturningActivities, merged, same_addition};
use super::moments;
use super::{
    COMPOSE_ACTOR, EDIT_BEFORE, EDIT_SET, ExperienceStoreError, compute_activities_span,
    cut_recordings, locked_modify_experiences, shares_of_day, touched_key,
};

/// What became of the recordings a kept Experience was made from, worked out by
/// the caller before it is put back. The default says nothing is known: every
/// word stays, and nothing vouches for them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExperienceLosses {
    /// `day/stream/key` of each recording that is gone, as moments name them.
    pub refs: BTreeSet<String>,
    /// What it cites that is surely in the journal, as it cites it.
    pub back: BTreeSet<String>,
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
    /// Whether a recording taken out of it before it was kept is back in the
    /// journal. `None` when the copy doesn't say which were.
    pub earlier_is_back: Option<bool>,
    /// As `all_here`, and so is every recording taken out of it before.
    pub nothing_out: bool,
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
        if !owner_set_places(&back) {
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
/// composed again, all up to that compose if it replaced the title too.
fn drop_old_values(
    back: &mut ExperienceRecord,
    kept: &ExperienceRecord,
    losses: &ExperienceLosses,
) {
    if !losses.had_a_part && !losses.taken_out_before {
        return;
    }
    moments::keep_taken_out(back);
    let until = title_composed_at(&back.edits)
        .filter(|_| !drops_words(kept, losses))
        .unwrap_or(back.edits.len());
    let ExperienceRecord { edits, moments, .. } = back;
    for edit in edits.iter_mut().take(until) {
        let Some(edit) = edit.as_object_mut() else {
            continue;
        };
        drop_before(edit);
        if let Some(set) = edit
            .get_mut(EDIT_SET)
            .and_then(|set| set.get_mut("moments"))
        {
            *set = json!(still_there(set, moments));
        }
    }
    // What a compose replaced is kept without what had been taken out by then.
    let since: Vec<u64> = edits
        .iter()
        .skip(until)
        .filter_map(|edit| edit.get("revision")?.as_u64())
        .collect();
    for addition in &mut back.journal_additions {
        if !since.contains(&addition.revision) {
            addition.prior = None;
        }
    }
}

/// Drop what an edit replaced, and say whether there was anything. Rewording one
/// moment recorded them all, and nothing else tells which it was, so only those
/// it changed stay in what it set.
pub(super) fn drop_before(edit: &mut Map<String, Value>) -> bool {
    let Some(before) = edit.remove(EDIT_BEFORE) else {
        return false;
    };
    let had = before.get("moments").and_then(Value::as_array);
    let set = edit
        .get_mut(EDIT_SET)
        .and_then(|set| set.get_mut("moments"))
        .and_then(Value::as_array_mut);
    if let (Some(had), Some(set)) = (had, set) {
        set.retain(|moment| !had.contains(moment));
    }
    true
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

pub(super) fn names_field(edit: &Value, field: &str) -> bool {
    edit.get("fields")
        .and_then(Value::as_array)
        .is_some_and(|fields| fields.iter().any(|name| name.as_str() == Some(field)))
}

pub(super) fn is_compose(edit: &Value) -> bool {
    edit.get("actor").and_then(Value::as_str) == Some(COMPOSE_ACTOR)
}

/// Where the last compose is in an Experience's history, if it wrote the title.
pub(super) fn title_composed_at(edits: &[Value]) -> Option<usize> {
    let last = edits.iter().rposition(is_compose)?;
    names_field(edits.get(last)?, "title").then_some(last)
}

/// Whether a delete took recordings out of an Experience that had been composed,
/// and nothing has written it again since. Before 2.0.99 a compose left no edit,
/// but what it wrote is there.
pub(super) fn cut_since_composed(row: &ExperienceRecord) -> bool {
    row.composed_at.is_none()
        && (row.edits.iter().any(is_compose)
            || !row.locations.is_empty()
            || !row.entity_refs.is_empty()
            || !row.moments.is_empty())
}

/// Take out of `row` what a delete left in it for the next compose to put right, and
/// which can tell what was deleted: the title, the places and the people, unless they
/// are the owner's. `stored` is the row it is made from, which says so. Whether there was any.
pub fn drop_unwritten_words(row: &mut ExperienceRecord, stored: &ExperienceRecord) -> bool {
    if stored.cut_revision.is_none() {
        return false;
    }
    let mut had = !row.entity_refs.is_empty();
    row.entity_refs.clear();
    if !stored.owner_holds.title {
        had |= !row.title.is_empty();
        row.title.clear();
    }
    if !owner_set_places(stored) {
        had |= !row.locations.is_empty();
        row.locations.clear();
    }
    had
}

/// What `row` says before the journal adds to it, for a share that waits on what's
/// added. A title a delete left is not among it, as it can tell what was deleted. Of the
/// places and people, such a share has only those the row still has.
pub(super) fn words_before(row: &ExperienceRecord) -> ExperienceWordsSnapshot {
    let mut words = ExperienceWordsSnapshot::from_record(row);
    if row.cut_revision.is_some() && !row.owner_holds.title {
        words.title.clear();
    }
    words
}

/// Whether the owner, not a compose, was the last to write `field`.
pub(super) fn owner_wrote_last(edits: &[Value], field: &str) -> bool {
    edits
        .iter()
        .rev()
        .find(|edit| names_field(edit, field))
        .is_some_and(|edit| !is_compose(edit))
}

/// Whether the places are the owner's: their last edit of them set exactly what
/// is there now, a deliberate clear included. A compose logged after it doesn't
/// change that, because the places it wrote would be there instead.
pub(super) fn owner_set_places(row: &ExperienceRecord) -> bool {
    row.edits
        .iter()
        .rev()
        .find(|edit| names_field(edit, "locations") && !is_compose(edit))
        .and_then(|edit| edit.get(EDIT_SET)?.get("locations"))
        .is_some_and(|set| *set == json!(row.locations))
}

/// `(primary_facet, anchor_day, experience_id)` identifier tuple.
pub type ExperienceTriple = (String, String, String);

/// Give `back` its number. It goes up when the Experience says anything else than
/// the row in its place, or than the copy where there is none: a share or a
/// reader has seen that one under the number it has.
fn renumber(back: &mut ExperienceRecord, kept: &ExperienceRecord, shown: &ExperienceRecord) {
    let mut same = back.clone();
    same.composed_at.clone_from(&shown.composed_at);
    same.cut_revision = shown.cut_revision;
    same.cuts_out.clone_from(&shown.cuts_out);
    same.updated_at.clone_from(&shown.updated_at);
    same.revision = shown.revision;
    if same == *shown {
        back.updated_at.clone_from(&shown.updated_at);
        back.revision = shown.revision;
    } else {
        back.revision = kept.revision.max(shown.revision).saturating_add(1);
    }
}

/// Whether `cut` was made after `kept` was kept.
fn deleted_since(kept: &ExperienceRecord, cut: &ExperienceCut) -> bool {
    !kept.cuts_out.iter().any(|had| had.by == cut.by)
}

/// Note in `back` the deletes that aren't undone, now that `item`'s is, and the last of
/// them that its title, places and people can tell of. Those are the live row's, or were
/// written before `kept` was.
fn note_cuts(
    back: &mut ExperienceRecord,
    kept: &ExperienceRecord,
    live: Option<&ExperienceRecord>,
    item: &str,
) {
    let mut out = live.unwrap_or(kept).cuts_out.clone();
    out.retain(|cut| cut.by != item);
    let written_since = live.is_some_and(|live| {
        live.cut_revision.is_none()
            && back.title == live.title
            && back.locations == live.locations
            && back.entity_refs == live.entity_refs
    });
    // A copy whose words were whole can tell only of what was deleted after it.
    let can_tell = |cut: &&ExperienceCut| kept.cut_revision.is_some() || deleted_since(kept, cut);
    back.cut_revision = out
        .iter()
        .filter(|cut| !written_since && can_tell(cut))
        .map(|cut| cut.revision)
        .max();
    back.cuts_out = out;
}

/// Put back the Experiences the recovered `item` kept. What the owner changed in one
/// meanwhile stays, what another recovered recording gave it stays, and what
/// recordings that are gone gave it stays out. `returning` names the activities
/// over the recordings that are back. What that puts into an Experience that is
/// shared is recorded at `now_iso`, so the share can wait for the owner to see it.
pub fn restore_experiences_snapshot(
    root: &Path,
    snapshots: &[(ExperienceRecord, ExperienceLosses)],
    returning: &ReturningActivities,
    item: &str,
    now_iso: &str,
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
        let copies: Vec<_> = group
            .into_iter()
            .filter_map(|(snap, losses)| Some((snap, losses, without_losses(root, snap, losses)?)))
            .collect();
        if copies.is_empty() {
            continue;
        }
        let shared = shares_of_day(root, &facet, &anchor_day);
        let says = ExperienceWordsSnapshot::from_record;
        locked_modify_experiences(root, &facet, &anchor_day, true, true, |mut rows, _| {
            for (snap, losses, copy) in &copies {
                let live = rows.iter_mut().find(|row| row.id == snap.id);
                let mut back = match &live {
                    Some(live) => merged(root, snap, copy, live, losses, returning),
                    None => copy.clone(),
                };
                note_cuts(&mut back, snap, live.as_deref(), item);
                drop_old_values(&mut back, snap, losses);
                renumber(&mut back, snap, live.as_deref().unwrap_or(snap));
                let reviewed = match &shared {
                    Some(shared) => shared.get(&snap.id).copied(),
                    // Nothing can say what is shared. Any of it may be, and looked over
                    // since: what comes back must wait, not go out as if nobody had it.
                    None => Some(snap.revision.saturating_add(1)),
                };
                // Nothing may say that what was deleted since is gone, and then the copy
                // still has its words.
                let since = back.cuts_out.iter().any(|cut| deleted_since(snap, cut));
                let as_kept = !since
                    && says(&back) == says(snap)
                    && reviewed.is_none_or(|reviewed| reviewed <= snap.revision);
                if as_kept {
                    // All of it is as it was, so nothing written since is in it.
                    back.journal_additions.retain(|addition| {
                        let had = &snap.journal_additions;
                        had.iter().any(|had| same_addition(had, addition))
                    });
                } else if let Some(reviewed) = reviewed {
                    let prior = match &live {
                        Some(live) => Some(words_before(live)),
                        // Kept before the owner last looked, and every row since is
                        // gone, so nothing tells what they saw.
                        None if snap.revision < reviewed => {
                            back.revision = back.revision.max(reviewed.saturating_add(1));
                            Some(moments::nothing_said(&back))
                        }
                        None => None,
                    };
                    // No share was made with all of this in view.
                    let came_back =
                        prior.and_then(|prior| moments::addition(prior, &back, now_iso, false));
                    back.journal_additions.extend(came_back);
                }
                match live {
                    Some(live) => *live = back,
                    None => rows.push(back),
                }
            }
            Ok((rows, true, ()))
        })?;
        for (snap, _, _) in &copies {
            recompose.push((facet.clone(), anchor_day.clone(), snap.id.clone()));
        }
        changed_files.push(format!("facets/{facet}/experiences/{anchor_day}.jsonl"));
    }
    Ok((recompose, changed_files))
}
