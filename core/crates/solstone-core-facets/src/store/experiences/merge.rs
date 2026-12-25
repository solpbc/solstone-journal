// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Joining a kept Experience with the one in its place.
//!
//! Two recordings of one Experience can be deleted and recovered in any order,
//! so neither row holds everything: each lacks what the other delete took, or
//! what the owner did while it waited. One of them is the base, and the other
//! adds what the base lacks. What the owner did to one of them alone wins over
//! what either had, and the later of two such acts wins.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;
use solstone_core_format::content::experiences::{
    ActivityRef, ExperienceMoment, ExperienceRecord, JournalAddition, MembershipSource,
};

use super::moments::{moment_taken_out, says_the_same};
use super::restore::{drop_before, is_compose, names_field, owner_wrote_last, title_composed_at};
use super::{
    EDIT_BEFORE, EDIT_SET, ExperienceLosses, compute_activities_span, owned_key, touched_key,
};

/// Activities over the recordings that are back, as `(day, facet, id)`.
pub type ReturningActivities = BTreeSet<(String, String, String)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Copy,
    Live,
}

/// An Experience, and the edits only it has.
struct Side<'a> {
    row: &'a ExperienceRecord,
    own: Vec<&'a Value>,
}

impl<'a> Side<'a> {
    fn new(row: &'a ExperienceRecord, other: &ExperienceRecord) -> Self {
        let own = row
            .edits
            .iter()
            .filter(|edit| !other.edits.iter().any(|had| same_edit(edit, had)))
            .collect();
        Self { row, own }
    }

    fn owner_edits(&self) -> impl Iterator<Item = &'a Value> {
        self.own.iter().copied().filter(|edit| !is_compose(edit))
    }

    /// When the owner last made an edit that `counts`, on this side alone. One
    /// whose time can't be read was made at `unread`.
    fn last(&self, counts: impl Fn(&Value) -> bool, unread: Timestamp) -> Option<Timestamp> {
        self.owner_edits()
            .filter(|edit| counts(edit))
            .map(|edit| made_at(edit).unwrap_or(unread))
            .max()
    }

    /// Whether `edit`, made on this side, took `moment` out.
    fn takes_out(&self, edit: &Value, moment: &ExperienceMoment) -> bool {
        moments_in(edit, EDIT_SET).is_some_and(|set| {
            !set.iter()
                .any(|kept| kept.id == moment.id || says_the_same(kept, moment))
        }) && moments_in(edit, EDIT_BEFORE).is_some_and(|before| {
            before
                .iter()
                .any(|had| says_the_same(had, moment) || same_number(self.row, had, moment))
        })
    }

    fn holds(&self, moment: &ExperienceMoment) -> bool {
        self.row.owner_holds.moment_ids.contains(&moment.id)
    }
}

struct Merge<'a> {
    copy: Side<'a>,
    live: Side<'a>,
    base: Which,
    losses: &'a ExperienceLosses,
    returning: &'a ReturningActivities,
}

/// `copy`, an Experience as it was kept but for what is gone, joined with the
/// one that is `live`. `kept` is the copy with nothing left out.
pub(super) fn merged(
    root: &Path,
    kept: &ExperienceRecord,
    copy: &ExperienceRecord,
    live: &ExperienceRecord,
    losses: &ExperienceLosses,
    returning: &ReturningActivities,
) -> ExperienceRecord {
    // A recording that had left before this copy was kept is back, so its own
    // copy already is: the live row has what this one lacks. An older copy
    // doesn't say, and then an activity it lacks tells.
    let live_has_more = losses.earlier_is_back.unwrap_or_else(|| {
        let had: BTreeSet<&ActivityRef> = kept.activities.iter().collect();
        live.activities.iter().any(|act| !had.contains(act))
    });
    let merge = Merge {
        copy: Side::new(copy, live),
        live: Side::new(live, copy),
        base: if live_has_more {
            Which::Live
        } else {
            Which::Copy
        },
        losses,
        returning,
    };
    merge.joined(root)
}

impl Merge<'_> {
    fn side(&self, from: Which) -> &Side<'_> {
        match from {
            Which::Copy => &self.copy,
            Which::Live => &self.live,
        }
    }

    fn base(&self) -> &Side<'_> {
        self.side(self.base)
    }

    fn other(&self) -> &Side<'_> {
        self.side(self.base.other())
    }

    /// The side with the owner's later edit, of those that count on each. The
    /// live one's, when the times are the same or can't be read.
    fn later(
        &self,
        on_copy: impl Fn(&Value) -> bool,
        on_live: impl Fn(&Value) -> bool,
    ) -> Option<Which> {
        let copy = self.copy.last(on_copy, Timestamp::MIN);
        let live = self.live.last(on_live, Timestamp::MAX);
        match (copy, live) {
            (None, None) => None,
            (Some(copy), Some(live)) if copy > live => Some(Which::Copy),
            (Some(_), None) => Some(Which::Copy),
            _ => Some(Which::Live),
        }
    }

    fn later_edit_of(&self, field: &str) -> Option<Which> {
        let hold = format!("release_hold:{field}");
        let counts = |edit: &Value| names_field(edit, field) || names_field(edit, &hold);
        self.later(counts, counts)
    }

    /// The row `field` comes from. A side where it is `blank` gives way to the
    /// other: the copy only if the live row's words are its own, `live_is_new`.
    fn row_for(
        &self,
        field: &str,
        blank: impl Fn(&ExperienceRecord) -> bool,
        live_is_new: bool,
    ) -> &ExperienceRecord {
        let from = self.later_edit_of(field).unwrap_or(self.base);
        let (row, other) = (self.side(from).row, self.side(from.other()).row);
        if blank(row) && !blank(other) && (from == Which::Live || live_is_new) {
            other
        } else {
            row
        }
    }

    fn joined(&self, root: &Path) -> ExperienceRecord {
        let nothing_out = self.losses.nothing_out;
        let (base, other) = (self.base().row, self.other().row);
        let live = self.live.row;
        let mut out = base.clone();
        let fill = |mine: &mut Option<String>, theirs: &Option<String>| {
            if mine.is_none() {
                mine.clone_from(theirs);
            }
        };
        fill(&mut out.destination_id, &other.destination_id);
        fill(&mut out.category, &other.category);
        fill(&mut out.created_at, &other.created_at);

        self.join_activities(root, &mut out);

        // The live row's words are from what is still here once it was composed
        // after the delete, which unset that. A name only if the composer gave one.
        let composed = live.composed_at.is_some();
        let title = self.row_for(
            "title",
            |row| row.title.is_empty() && !row.owner_holds.title,
            composed && title_composed_at(&live.edits).is_some(),
        );
        out.title.clone_from(&title.title);
        out.owner_holds.title = title.owner_holds.title;
        out.owner_edit_revisions.title = title.owner_edit_revisions.title;
        // A delete always takes the overview out, so whatever is there is newer.
        let summary = self.row_for(
            "summary",
            |row| row.summary.is_empty() && !row.owner_holds.summary,
            true,
        );
        out.summary.clone_from(&summary.summary);
        out.owner_holds.summary = summary.owner_holds.summary;
        out.owner_edit_revisions.summary = summary.owner_edit_revisions.summary;
        let places = self.row_for(
            "locations",
            |row| row.locations.is_empty() && !owner_wrote_last(&row.edits, "locations"),
            composed,
        );
        out.locations.clone_from(&places.locations);
        out.owner_edit_revisions.locations = places.owner_edit_revisions.locations;
        let people = self.row_for("entity_refs", |row| row.entity_refs.is_empty(), composed);
        out.entity_refs.clone_from(&people.entity_refs);

        out.hidden = self
            .side(self.later_edit_of("hidden").unwrap_or(Which::Live))
            .row
            .hidden;
        out.detect_recompose_pending |= other.detect_recompose_pending;
        self.join_additions(&mut out.journal_additions, nothing_out);
        self.join_moments(&mut out);
        self.join_edits(&mut out.edits, nothing_out);
        let taken_out = [base, other].into_iter().filter_map(moment_taken_out).min();
        if moment_taken_out(&out) != taken_out {
            out.owner_edit_revisions.moment_taken_out = taken_out.unwrap_or_default();
        }

        // What the other side was still waiting to have looked at is no words of its own.
        let additions = std::mem::take(&mut out.journal_additions);
        out.journal_additions.clone_from(&base.journal_additions);
        let changed = out != *base;
        out.journal_additions = additions;
        if self.base == Which::Live || changed {
            // Words of one side beside words of the other: nothing wrote them together.
            out.composed_at = None;
            out.updated_at = base.updated_at.clone().max(other.updated_at.clone());
        }
        out
    }

    fn join_activities(&self, root: &Path, out: &mut ExperienceRecord) {
        let (base, other) = (self.base().row, self.other().row);
        let excluded = self.excluded();
        let had: BTreeSet<&ActivityRef> = base.activities.iter().collect();
        let more: Vec<&ActivityRef> = other
            .activities
            .iter()
            .filter(|act| !had.contains(act))
            .collect();
        out.activities.extend(more.iter().copied().cloned());
        out.activities.retain(|act| !excluded.contains(act));
        if out.activities != base.activities {
            out.activities.sort();
            (out.started_at, out.ended_at) =
                compute_activities_span(root, &base.primary_facet, &out.activities);
        } else if self.base == Which::Live && more.is_empty() {
            // An activity can be over a recording from each side.
            out.started_at = base.started_at.clone().min(other.started_at.clone());
            out.ended_at = base.ended_at.clone().max(other.ended_at.clone());
        }
        let chosen = self.side(self.later_edit_of("activities").unwrap_or(self.base));
        out.owner_holds.activities = chosen.row.owner_holds.activities;
        out.owner_edit_revisions.activities = chosen.row.owner_edit_revisions.activities;
        if other.membership_source == MembershipSource::Owner {
            out.membership_source = MembershipSource::Owner;
        }
        out.owner_holds.excluded_activities = excluded;
    }

    /// What the owner took out on either side, but for what they later put back
    /// on the other.
    fn excluded(&self) -> Vec<ActivityRef> {
        let mut excluded = Vec::new();
        for from in [self.base, self.base.other()] {
            let side = self.side(from);
            for act in &side.row.owner_holds.excluded_activities {
                let listed = |edit: &Value, part: &str| lists_activity(edit, part, act);
                let whole = |edit: &Value| edit.get(EDIT_BEFORE).is_some();
                let took_out = |edit: &Value| listed(edit, EDIT_BEFORE) && !listed(edit, EDIT_SET);
                // Without what it replaced, an edit that lists it can have found it
                // there. It put it back if both sides had it out when they parted.
                let out_since = side.owner_edits().any(|edit| {
                    took_out(edit)
                        || (names_field(edit, "activities")
                            && !whole(edit)
                            && !listed(edit, EDIT_SET))
                });
                let put_back = |edit: &Value| {
                    listed(edit, EDIT_SET)
                        && !listed(edit, EDIT_BEFORE)
                        && (whole(edit) || !out_since)
                };
                let last = match from {
                    Which::Copy => self.later(took_out, put_back),
                    Which::Live => self.later(put_back, took_out),
                };
                let other = &self.side(from.other()).row.owner_holds.excluded_activities;
                let is_back = last == Some(from.other()) && !other.contains(act);
                if !is_back && !excluded.contains(act) {
                    excluded.push(act.clone());
                }
            }
        }
        excluded
    }

    fn join_additions(&self, out: &mut Vec<JournalAddition>, nothing_out: bool) {
        let had = out.len();
        for theirs in &self.other().row.journal_additions {
            let Some(mine) = out.iter_mut().find(|mine| same_addition(mine, theirs)) else {
                out.push(theirs.clone());
                continue;
            };
            // A delete narrows these, and a share must keep waiting for them all.
            add_missing(&mut mine.activities, &theirs.activities);
            add_missing(&mut mine.moment_ids, &theirs.moment_ids);
            add_missing(&mut mine.media_refs, &theirs.media_refs);
            mine.rewrote_words |= theirs.rewrote_words;
            mine.owner_started &= theirs.owner_started;
            mine.prior = on_both(mine.prior.take(), theirs.prior.as_ref(), nothing_out);
        }
        if out.len() > had {
            out.sort_by_key(|addition| addition.revision);
        }
    }

    fn join_edits(&self, out: &mut Vec<Value>, nothing_out: bool) {
        for mine in out.iter_mut() {
            let Some(theirs) = self
                .other()
                .row
                .edits
                .iter()
                .find(|theirs| same_edit(mine, theirs))
            else {
                continue;
            };
            // As [`on_both`]. What an edit set goes with what it replaced.
            match (mine.get(EDIT_BEFORE), theirs.get(EDIT_BEFORE)) {
                (None, Some(_)) if nothing_out => mine.clone_from(theirs),
                (Some(_), None) if !nothing_out => {
                    if let Some(mine) = mine.as_object_mut() {
                        drop_before(mine);
                    }
                }
                _ => {}
            }
        }
        for theirs in &self.other().own {
            // The words a live compose wrote aren't the ones that came back.
            if self.base == Which::Copy && is_compose(theirs) {
                continue;
            }
            let after = out
                .iter()
                .rposition(|mine| made_at(mine) <= made_at(theirs))
                .map_or(0, |at| at + 1);
            out.insert(after, (*theirs).clone());
        }
    }

    fn join_moments(&self, out: &mut ExperienceRecord) {
        let taken_out = &out.owner_holds.excluded_activities;
        let facet = out.primary_facet.as_str();
        // The copy's stand as they were, unless the owner has changed one since.
        if self.base == Which::Live
            || self
                .live
                .last(|edit| edits_moments(edit, None), Timestamp::MAX)
                .is_some()
        {
            let mut joined = Joined::default();
            for moment in &self.live.row.moments {
                self.live_moment(moment, &mut joined);
            }
            let from_live = joined.moments.len();
            for moment in &self.copy.row.moments {
                self.copy_moment(moment, &mut joined);
            }
            if joined.moments.len() > from_live {
                joined
                    .moments
                    .sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
            }
            // What waits for the owner's review waits under its new number too.
            for (side, renumbered) in [
                (&self.copy, &joined.from_copy),
                (&self.live, &joined.from_live),
            ] {
                for addition in &mut out.journal_additions {
                    let theirs = &side.row.journal_additions;
                    if theirs.iter().any(|had| same_addition(addition, had)) {
                        let new: Vec<String> = addition
                            .moment_ids
                            .iter()
                            .filter_map(|id| renumbered.get(id).cloned())
                            .collect();
                        add_missing(&mut addition.moment_ids, &new);
                    }
                }
            }
            out.moments = joined.moments;
            out.owner_holds.moment_ids = joined.held;
            out.owner_edit_revisions.moment_ids = joined.revisions;
        }
        let held = &out.owner_holds.moment_ids;
        out.moments.retain_mut(|moment| {
            let had = moment.activity_refs.len();
            moment.activity_refs.retain(|act| {
                !taken_out
                    .iter()
                    .any(|gone| owned_key(facet, gone) == owned_key(facet, act))
            });
            moment.activity_refs.len() == had
                || !moment.activity_refs.is_empty()
                || held.contains(&moment.id)
        });
        out.owner_edit_revisions.moments = out
            .owner_edit_revisions
            .moments
            .max(self.other().row.owner_edit_revisions.moments);
    }

    /// Whether `ours` on the copy is the live row's `moment`: it says the same, or
    /// one the owner holds has its number and shares an activity with it.
    fn same(&self, ours: &ExperienceMoment, moment: &ExperienceMoment) -> bool {
        says_the_same(ours, moment)
            || (same_number(self.live.row, ours, moment)
                && (self.copy.holds(ours) || self.live.holds(moment)))
    }

    /// Whether the owner took `moment` out of the side that lacks it, and hasn't
    /// changed it on the other since.
    fn stays_out(&self, of: Which, moment: &ExperienceMoment) -> bool {
        let side = self.side(of);
        let out = |edit: &Value| side.takes_out(edit, moment);
        let changed = |edit: &Value| edits_moments(edit, Some(&moment.id));
        let last = match of {
            Which::Copy => self.later(out, changed),
            Which::Live => self.later(changed, out),
        };
        last == Some(of)
            && !side
                .row
                .moments
                .iter()
                .any(|had| says_the_same(had, moment))
    }

    /// A moment the live row has stays, unless the owner took it out of the copy.
    fn live_moment(&self, moment: &ExperienceMoment, joined: &mut Joined) {
        if self.stays_out(Which::Copy, moment) {
            return;
        }
        let Some(ours) = self
            .copy
            .row
            .moments
            .iter()
            .filter(|ours| self.same(ours, moment))
            .max_by_key(|ours| says_the_same(ours, moment))
        else {
            joined.add(moment.clone(), &moment.id, self.live.row);
            return;
        };
        let from = self
            .later(
                |edit| edits_moments(edit, Some(&ours.id)),
                |edit| edits_moments(edit, Some(&moment.id)),
            )
            .unwrap_or_else(|| match (self.copy.holds(ours), self.live.holds(moment)) {
                (true, false) if says_the_same(ours, moment) => Which::Copy,
                (false, true) if says_the_same(ours, moment) => Which::Live,
                _ => self.base,
            });
        let words = match from {
            Which::Copy => ours,
            Which::Live => moment,
        };
        // A delete took the links to its recording from one of them.
        let mut one = words.clone();
        one.activity_refs.clone_from(&moment.activity_refs);
        one.segment_refs.clone_from(&moment.segment_refs);
        one.media_refs.clone_from(&moment.media_refs);
        self.link(&mut one, ours);
        let live = &self.live.row.moments;
        if one.id != moment.id
            && live
                .iter()
                .chain(&joined.moments)
                .any(|had| had.id == one.id)
        {
            one.id.clone_from(&moment.id);
        }
        if one.id != ours.id {
            joined.from_copy.insert(ours.id.clone(), one.id.clone());
        }
        if one.id != moment.id {
            joined.from_live.insert(moment.id.clone(), one.id.clone());
        }
        joined.met.insert(ours.id.clone());
        joined.add(one, &words.id, self.side(from).row);
    }

    /// Give a moment the links the copy has for it, but only to what is back. One
    /// to a recording that is out, or that can't be told from another, isn't added.
    fn link(&self, to: &mut ExperienceMoment, ours: &ExperienceMoment) {
        let facet = &self.copy.row.primary_facet;
        let back = |name: &&String| self.losses.back.contains(*name);
        let activities = ours
            .activity_refs
            .iter()
            .filter(|act| self.returning.contains(&touched_key(facet, act)));
        add_missing(&mut to.activity_refs, activities);
        add_missing(&mut to.segment_refs, ours.segment_refs.iter().filter(back));
        add_missing(&mut to.media_refs, ours.media_refs.iter().filter(back));
    }

    /// One only the copy has comes in when the owner holds it, or when it rests
    /// on an activity that is back.
    fn copy_moment(&self, moment: &ExperienceMoment, joined: &mut Joined) {
        let live = &self.live.row.moments;
        let facet = &self.copy.row.primary_facet;
        let rests_on_what_is_back = || {
            moment
                .activity_refs
                .iter()
                .any(|act| self.returning.contains(&touched_key(facet, act)))
        };
        if self.stays_out(Which::Live, moment)
            || joined.met.contains(&moment.id)
            || live.iter().any(|had| says_the_same(moment, had))
            || !(self.copy.holds(moment) || rests_on_what_is_back())
        {
            return;
        }
        let mut moment = moment.clone();
        let id = moment.id.clone();
        if live.iter().any(|had| had.id == id) {
            // An older journal's compose has given the number to another moment.
            let (copy, now) = (self.copy.row.revision, self.live.row.revision);
            moment.id = next_free_id(
                copy.max(now).saturating_add(1),
                live.iter()
                    .chain(&self.copy.row.moments)
                    .chain(&joined.moments),
            );
            joined.from_copy.insert(id.clone(), moment.id.clone());
        }
        joined.add(moment, &id, self.copy.row);
    }
}

/// The moments of both sides, and what the owner did to each.
#[derive(Default)]
struct Joined {
    moments: Vec<ExperienceMoment>,
    held: BTreeSet<String>,
    revisions: BTreeMap<String, u64>,
    /// The copy's moments that a live one already is.
    met: BTreeSet<String>,
    /// The new number of each moment that has one, by the one it had.
    from_copy: BTreeMap<String, String>,
    from_live: BTreeMap<String, String>,
}

impl Joined {
    /// Add a moment whose words are `from`'s, where it is called `id`.
    fn add(&mut self, moment: ExperienceMoment, id: &str, from: &ExperienceRecord) {
        if from.owner_holds.moment_ids.contains(id) {
            self.held.insert(moment.id.clone());
        }
        if let Some(revision) = from.owner_edit_revisions.moment_ids.get(id) {
            self.revisions.insert(moment.id.clone(), *revision);
        }
        self.moments.push(moment);
    }
}

impl Which {
    fn other(self) -> Self {
        match self {
            Self::Copy => Self::Live,
            Self::Live => Self::Copy,
        }
    }
}

/// A number no moment of either side has had: a share's leave-outs may still name
/// one that is gone.
fn next_free_id<'a>(
    revision: u64,
    taken: impl Iterator<Item = &'a ExperienceMoment> + Clone,
) -> String {
    (1u64..)
        .map(|n| format!("m{revision}_{n}"))
        .find(|id| taken.clone().all(|moment| moment.id != *id))
        .unwrap_or_default()
}

/// Whether two moments of one number can be one. Until 2.0.122 a compose numbered
/// its moments from the start again, so the number alone doesn't say.
fn same_number(row: &ExperienceRecord, a: &ExperienceMoment, b: &ExperienceMoment) -> bool {
    let facet = &row.primary_facet;
    let shares = || {
        a.activity_refs.iter().any(|one| {
            b.activity_refs
                .iter()
                .any(|two| owned_key(facet, one) == owned_key(facet, two))
        })
    };
    a.id == b.id && (a.activity_refs.is_empty() || b.activity_refs.is_empty() || shares())
}

pub(super) fn same_addition(a: &JournalAddition, b: &JournalAddition) -> bool {
    a.revision == b.revision && a.timestamp == b.timestamp
}

/// One edit, kept on two sides. What it replaced, and the moments it recorded
/// beside the one it changed, can have been taken out of one of them.
fn same_edit(a: &Value, b: &Value) -> bool {
    let set = |edit: &'_ Value| -> BTreeMap<String, Value> {
        edit.get(EDIT_SET)
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter(|(field, _)| *field != "moments")
            .map(|(field, value)| (field.clone(), value.clone()))
            .collect()
    };
    ["timestamp", "actor", "fields"]
        .iter()
        .all(|part| a.get(part) == b.get(part))
        && set(a) == set(b)
}

fn made_at(edit: &Value) -> Option<Timestamp> {
    edit.get("timestamp")?.as_str()?.parse().ok()
}

fn moments_in(edit: &Value, part: &str) -> Option<Vec<ExperienceMoment>> {
    serde_json::from_value(edit.get(part)?.get("moments")?.clone()).ok()
}

/// Whether the owner's edit changed this moment, or any. One that rewords a
/// moment records them all, so only a difference tells. Where what it replaced is
/// gone, so are those it didn't change ([`drop_before`]).
fn edits_moments(edit: &Value, id: Option<&str>) -> bool {
    let Some(id) = id else {
        return edit
            .get("fields")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|field| field == "moments" || field.starts_with("release_hold:moment"));
    };
    let one = |part| {
        moments_in(edit, part)
            .into_iter()
            .flatten()
            .find(|moment| moment.id == id)
    };
    names_field(edit, "release_hold:moments")
        || names_field(edit, &format!("release_hold:moment:{id}"))
        || (names_field(edit, "moments") && one(EDIT_BEFORE) != one(EDIT_SET))
}

fn lists_activity(edit: &Value, part: &str, act: &ActivityRef) -> bool {
    edit.get(part)
        .and_then(|part| part.get("activities"))
        .and_then(|listed| serde_json::from_value::<Vec<ActivityRef>>(listed.clone()).ok())
        .is_some_and(|listed| listed.contains(act))
}

/// An earlier value both sides still have, or that one has while every
/// recording is known and in the journal. Otherwise a delete can have dropped it.
fn on_both<T: Clone>(mine: Option<T>, theirs: Option<&T>, nothing_out: bool) -> Option<T> {
    match (mine, theirs) {
        (Some(mine), Some(_)) => Some(mine),
        (mine, theirs) if nothing_out => mine.or_else(|| theirs.cloned()),
        _ => None,
    }
}

fn add_missing<'a, T: Clone + PartialEq + 'a>(
    have: &mut Vec<T>,
    more: impl IntoIterator<Item = &'a T>,
) {
    for item in more {
        if !have.contains(item) {
            have.push(item.clone());
        }
    }
}
