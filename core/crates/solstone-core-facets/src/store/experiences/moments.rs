// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which moment is which, across the times an Experience is written again.
//!
//! The composer numbers its moments from the start each time, so its numbers say
//! nothing about the moments before them. An owner's leave-outs and holds are
//! saved by a moment's id, so the id has to stay with the moment it was given to.

use std::collections::BTreeSet;

use jiff::civil::DateTime;
use serde_json::Value;
use solstone_core_format::content::experiences::{
    ActivityRef, ExperienceMoment, ExperienceRecord, ExperienceWordsSnapshot, JournalAddition,
};

use super::{EDIT_BEFORE, EDIT_SET, owned_key};

/// The moments of `row` once `composed` is written over it at `revision`: the
/// ones the owner holds and `kept` still backs, those in `untold`, and what was
/// composed beside them.
///
/// The composer didn't read all that a moment in `untold` rests on. That one stays,
/// and nothing composed is taken for it. What was composed from the rest of it is left
/// out while the moment tells it already.
///
/// A composed moment has the id of the earlier one it plainly is. One that covers
/// two, or half of one, is a new moment: with either id, a moment the owner left
/// out of a share could go out under the id of one they didn't.
pub(super) fn settled(
    row: &ExperienceRecord,
    kept: Vec<ExperienceMoment>,
    untold: &BTreeSet<String>,
    composed: Vec<ExperienceMoment>,
    revision: u64,
) -> Vec<ExperienceMoment> {
    let facet = row.primary_facet.as_str();
    let before = &row.moments;
    let holds = &row.owner_holds.moment_ids;
    let is_kept = |at: usize| kept.iter().any(|moment| moment.id == before[at].id);
    let is_untold = |at: usize| untold.contains(&before[at].id);
    let touched: Vec<Vec<usize>> = composed
        .iter()
        .map(|new| {
            (0..before.len())
                .filter(|&at| touches(facet, new, &before[at]))
                .collect()
        })
        .collect();

    let mut taken = BTreeSet::new();
    let mut is: Vec<Option<usize>> = composed
        .iter()
        .map(|new| {
            (0..before.len())
                .find(|&at| !is_untold(at) && says_the_same(new, &before[at]) && taken.insert(at))
        })
        .collect();
    for (new, only) in touched.iter().enumerate() {
        if let (None, [at]) = (is[new], only.as_slice())
            && !is_untold(*at)
            && touched.iter().filter(|others| others.contains(at)).count() == 1
            && taken.insert(*at)
        {
            is[new] = Some(*at);
        }
    }

    let mut used: BTreeSet<String> = before
        .iter()
        .map(|moment| moment.id.clone())
        .chain(holds.iter().cloned())
        .collect();
    let mut last = 0u64;
    let mut new_id = || loop {
        last += 1;
        // The first words an Experience ever gets can have the plain numbers.
        let id = if revision <= 1 {
            format!("m{last}")
        } else {
            format!("m{revision}_{last}")
        };
        if used.insert(id.clone()) {
            return id;
        }
    };
    let mut out = kept.clone();
    out.extend(before.iter().filter(|m| untold.contains(&m.id)).cloned());
    for (new, mut moment) in composed.into_iter().enumerate() {
        if is[new].is_some_and(is_kept)
            || tells_only(facet, &moment, &touched[new], before, |at| {
                is_kept(at) || is_untold(at)
            })
        {
            continue;
        }
        moment.id = match is[new].map(|at| &before[at].id) {
            // The owner held one whose activities are gone; this isn't their words.
            Some(id) if !holds.contains(id) => id.clone(),
            _ => new_id(),
        };
        out.push(moment);
    }
    out.sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
    out
}

/// Whether a composed moment covers only what moments that stay already tell, in
/// their words.
fn tells_only(
    facet: &str,
    moment: &ExperienceMoment,
    touched: &[usize],
    before: &[ExperienceMoment],
    is_kept: impl Fn(usize) -> bool,
) -> bool {
    !touched.is_empty()
        && !moment.activity_refs.is_empty()
        && touched.iter().all(|&at| is_kept(at))
        && moment.activity_refs.iter().all(|act| {
            touched
                .iter()
                .any(|&at| cites(facet, &before[at].activity_refs, act))
        })
}

fn cites(facet: &str, refs: &[ActivityRef], act: &ActivityRef) -> bool {
    refs.iter()
        .any(|one| owned_key(facet, one) == owned_key(facet, act))
}

/// Whether two moments are about any of the same thing: a recording or picture
/// both cite, or the same time. With no time to go by, the same activity.
fn touches(facet: &str, a: &ExperienceMoment, b: &ExperienceMoment) -> bool {
    let both = |a: &[String], b: &[String]| a.iter().any(|one| b.contains(one));
    both(&a.segment_refs, &b.segment_refs)
        || both(&a.media_refs, &b.media_refs)
        || match (span(a), span(b)) {
            (Some((a_start, a_end)), Some((b_start, b_end))) => {
                if a_start == a_end || b_start == b_end {
                    a_start <= b_end && b_start <= a_end
                } else {
                    a_start < b_end && b_start < a_end
                }
            }
            _ => a
                .activity_refs
                .iter()
                .any(|act| cites(facet, &b.activity_refs, act)),
        }
}

fn span(moment: &ExperienceMoment) -> Option<(DateTime, DateTime)> {
    let start = super::civil_minute(&moment.started_at)?;
    let end = super::civil_minute(&moment.ended_at).unwrap_or(start);
    Some((start, end.max(start)))
}

/// The same words at the same time are one moment, whatever it is linked to: two
/// deletes can each have left it only the other's recording.
pub(super) fn says_the_same(a: &ExperienceMoment, b: &ExperienceMoment) -> bool {
    a.summary == b.summary && a.started_at == b.started_at && a.ended_at == b.ended_at
}

/// Leave out of what `row` said before it was written again what only a recording
/// deleted since can have given it: a share could go on sending it.
pub(super) fn drop_gone(prior: &mut ExperienceWordsSnapshot, row: &ExperienceRecord) {
    if !row.owner_holds.title {
        prior.title.clear();
    }
    prior
        .locations
        .retain(|place| row.locations.contains(place));
    prior.entity_refs.retain(|id| row.entity_refs.contains(id));
}

/// Since when a moment the owner took out of `row` can have been written again, or
/// `None` if they took none out. Before 2.0.122 only the edit itself said so.
pub fn moment_taken_out(row: &ExperienceRecord) -> Option<u64> {
    let ids = |edit: &Value, part: &str| -> Option<BTreeSet<String>> {
        let moments = edit.get(part)?.get("moments")?.as_array()?;
        let ids = moments.iter().filter_map(|m| m["id"].as_str());
        Some(ids.map(str::to_owned).collect())
    };
    let marked = row.owner_edit_revisions.moment_taken_out;
    if marked > 0 {
        return Some(marked);
    }
    row.edits
        .iter()
        .filter_map(|edit| Some((ids(edit, EDIT_BEFORE)?, ids(edit, EDIT_SET)?)))
        .any(|(before, set)| !before.is_subset(&set))
        .then_some(1)
}

/// Mark on `row` that the owner took a moment out, before what tells it goes.
pub(super) fn keep_taken_out(row: &mut ExperienceRecord) {
    row.owner_edit_revisions.moment_taken_out = moment_taken_out(row).unwrap_or_default();
}

/// `row` before anything was in it.
pub(super) fn nothing_said(row: &ExperienceRecord) -> ExperienceWordsSnapshot {
    let mut empty = ExperienceWordsSnapshot::from_record(row);
    empty.title.clear();
    empty.summary.clear();
    empty.locations.clear();
    empty.entity_refs.clear();
    empty.moments.clear();
    empty.activities.clear();
    empty
}

/// What the journal wrote into `row` since `prior`, for the shares that have to
/// wait for it. `None` when it says what it said.
pub(super) fn addition(
    prior: ExperienceWordsSnapshot,
    row: &ExperienceRecord,
    timestamp: &str,
    owner_started: bool,
) -> Option<JournalAddition> {
    let facet = row.primary_facet.as_str();
    let activities: Vec<ActivityRef> = row
        .activities
        .iter()
        .filter(|act| !cites(facet, &prior.activities, act))
        .cloned()
        .collect();
    let mut moment_ids: Vec<String> = Vec::new();
    let mut media_refs: Vec<String> = Vec::new();
    for moment in &row.moments {
        let had = prior.moments.iter().find(|had| had.id == moment.id);
        // A picture from another moment can be from one a share leaves out.
        let as_it_was = had.is_some_and(|had| {
            let mut media = moment.media_refs.iter();
            says_the_same(had, moment) && media.all(|media| had.media_refs.contains(media))
        });
        if !as_it_was {
            moment_ids.push(moment.id.clone());
        }
        for media in &moment.media_refs {
            let had = prior.moments.iter().any(|m| m.media_refs.contains(media));
            if !had && !media_refs.contains(media) {
                media_refs.push(media.clone());
            }
        }
    }
    let rewrote_words = row.title != prior.title
        || row.summary != prior.summary
        || row.locations != prior.locations
        || row.entity_refs != prior.entity_refs
        || row.moments != prior.moments
        || row.started_at != prior.started_at
        || row.ended_at != prior.ended_at;
    (rewrote_words || !activities.is_empty()).then(|| JournalAddition {
        revision: row.revision,
        timestamp: timestamp.to_owned(),
        activities,
        moment_ids,
        media_refs,
        rewrote_words,
        owner_started,
        prior: Some(prior),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn act(id: &str) -> serde_json::Value {
        json!({"day": "20261120", "stream": "watch", "id": id})
    }

    fn moment(id: &str, from: &str, to: &str, words: &str, acts: &[&str]) -> ExperienceMoment {
        serde_json::from_value(json!({
            "id": id,
            "started_at": format!("2026-11-20 {from}"),
            "ended_at": format!("2026-11-20 {to}"),
            "summary": words,
            "activity_refs": acts.iter().map(|id| act(id)).collect::<Vec<_>>(),
        }))
        .unwrap()
    }

    fn row(moments: &[ExperienceMoment], held: &[&str]) -> ExperienceRecord {
        serde_json::from_value(json!({
            "id": "exp_20261120_00000000",
            "primary_facet": "personal",
            "anchor_day": "20261120",
            "started_at": "2026-11-20 09:00",
            "ended_at": "2026-11-20 14:00",
            "title": "Errands",
            "summary": "",
            "activities": [act("a"), act("b"), act("c")],
            "moments": moments,
            "owner_holds": {"moment_ids": held},
        }))
        .unwrap()
    }

    /// The ids and words left once `composed` is written over `before`.
    fn after(
        before: &[ExperienceMoment],
        held: &[&str],
        composed: Vec<ExperienceMoment>,
    ) -> Vec<(String, String)> {
        let row = row(before, held);
        let kept = before.iter().filter(|m| held.contains(&m.id.as_str()));
        settled(&row, kept.cloned().collect(), &BTreeSet::new(), composed, 7)
            .into_iter()
            .map(|moment| (moment.id, moment.summary))
            .collect()
    }

    fn named(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        let each = pairs.iter();
        each.map(|(id, words)| ((*id).to_owned(), (*words).to_owned()))
            .collect()
    }

    #[test]
    fn a_moment_keeps_its_id_when_others_come_before_it() {
        let before = [
            moment("m1", "11:00", "11:30", "clinic", &["a"]),
            moment("m2", "13:00", "13:30", "pharmacy", &["b"]),
        ];
        let out = after(
            &before,
            &[],
            vec![
                moment("m1", "09:00", "09:30", "coffee", &["c"]),
                moment("m2", "11:00", "11:25", "the clinic, reworded", &["a"]),
                moment("m3", "13:00", "13:30", "pharmacy", &["b"]),
            ],
        );
        assert_eq!(
            out,
            named(&[
                ("m7_1", "coffee"),
                ("m1", "the clinic, reworded"),
                ("m2", "pharmacy")
            ])
        );
    }

    #[test]
    fn one_made_of_two_or_half_of_one_is_new() {
        let before = [
            moment("m1", "11:00", "11:30", "clinic", &["a"]),
            moment("m2", "13:00", "13:30", "pharmacy", &["b"]),
        ];
        let both = vec![moment("m1", "11:00", "13:30", "both", &["a", "b"])];
        assert_eq!(after(&before, &[], both), named(&[("m7_1", "both")]));
        let halves = vec![
            moment("m1", "11:00", "11:10", "arrived", &["a"]),
            moment("m2", "11:10", "11:30", "seen", &["a"]),
        ];
        assert_eq!(
            after(&before, &[], halves),
            named(&[("m7_1", "arrived"), ("m7_2", "seen")])
        );
    }

    #[test]
    fn a_held_moment_stands_for_what_it_covers_and_no_more() {
        let before = [moment("m2", "13:00", "13:30", "in my words", &["b"])];
        let out = after(
            &before,
            &["m2"],
            vec![
                moment("m1", "11:00", "11:30", "clinic", &["a"]),
                moment("m2", "13:00", "13:20", "pharmacy", &["b"]),
                moment("m3", "13:20", "14:00", "pharmacy, then home", &["b", "c"]),
            ],
        );
        assert_eq!(
            out,
            named(&[
                ("m7_1", "clinic"),
                ("m2", "in my words"),
                ("m7_2", "pharmacy, then home")
            ])
        );
    }

    /// As `after`, with the moments in `untold` resting on something it isn't told of.
    fn after_untold(
        before: &[ExperienceMoment],
        untold: &[&str],
        composed: Vec<ExperienceMoment>,
    ) -> Vec<(String, String)> {
        let untold = untold.iter().map(|id| (*id).to_owned()).collect();
        settled(&row(before, &[]), Vec::new(), &untold, composed, 7)
            .into_iter()
            .map(|moment| (moment.id, moment.summary))
            .collect()
    }

    #[test]
    fn one_the_composer_was_not_told_of_stays_beside_what_it_wrote() {
        let clinic = moment("m1", "11:00", "11:30", "clinic", &["a"]);
        // At the same time, but about something else.
        let call = || moment("m1", "11:10", "11:40", "a call", &["b"]);
        assert_eq!(
            after_untold(std::slice::from_ref(&clinic), &["m1"], vec![call()]),
            named(&[("m1", "clinic"), ("m7_1", "a call")])
        );
        // Two that read alike are two: the one it did write keeps its own number.
        let alike = [
            moment("m1", "11:00", "11:30", "waiting", &["a"]),
            moment("m2", "11:00", "11:30", "waiting", &["b"]),
        ];
        assert_eq!(
            after_untold(&alike, &["m1"], vec![alike[1].clone()]),
            named(&[("m1", "waiting"), ("m2", "waiting")])
        );
        // It comes back under its number once all can be read again.
        let again = vec![moment(
            "m1",
            "11:00",
            "11:25",
            "the clinic, reworded",
            &["a"],
        )];
        assert_eq!(
            after(&[clinic], &[], again),
            named(&[("m1", "the clinic, reworded")])
        );
    }

    #[test]
    fn one_it_was_told_half_of_stays_whole_and_lends_nothing_its_number() {
        let both = moment("m1", "11:00", "12:00", "clinic, then a call", &["a", "b"]);
        let part = moment("m1", "11:30", "12:00", "a call", &["b"]);
        assert_eq!(
            after_untold(std::slice::from_ref(&both), &["m1"], vec![part.clone()]),
            named(&[("m1", "clinic, then a call")])
        );
        // What the rest did at another time, or with something else, isn't in it.
        let later = moment("m2", "13:00", "13:30", "a second call", &["b"]);
        let wider = moment(
            "m3",
            "11:45",
            "12:30",
            "a call on the way home",
            &["b", "c"],
        );
        assert_eq!(
            after_untold(std::slice::from_ref(&both), &["m1"], vec![later, wider]),
            named(&[
                ("m1", "clinic, then a call"),
                ("m7_2", "a call on the way home"),
                ("m7_1", "a second call"),
            ])
        );
        // Nor is what an earlier one of its own already told beside it.
        let own = moment("m2", "11:30", "12:00", "the call", &["b"]);
        assert_eq!(
            after_untold(&[both, own], &["m1"], vec![part]),
            named(&[("m1", "clinic, then a call"), ("m7_1", "a call")])
        );
    }
}
