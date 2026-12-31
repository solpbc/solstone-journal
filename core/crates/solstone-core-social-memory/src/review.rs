// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal wrote into a shared experience, and which of it waits for
//! the owner to look before it goes.
//!
//! What a share leaves out is saved by name, so it can't tell when a rewrite says
//! the same thing in other words: in the summary, or in a moment beside it. So for
//! a share that leaves something out, everything the journal writes waits, and the
//! same goes once the owner took a moment out of the experience itself. A share of
//! the whole experience waits only for what the journal added by itself, for what
//! it wrote while one of the activities was hidden, for what it was still writing
//! when the share was made, and for new pictures. Whatever the owner writes goes at
//! once, and so does anything that is taken away. One exception: an activity's
//! heading, on a share an older journal saved with something left out, waits whoever
//! wrote it, since that journal could move a title between activities.
//!
//! After a recording is deleted, the experience keeps its title, places and people until
//! the journal writes it again. They can tell what was deleted, so they come out of every
//! share until then, or until the owner looks, except what the owner wrote.
//!
//! An activity that was hidden or not found when the owner last looked wasn't on the
//! share sheet. Once it can be read, it waits on every share, and so does what the
//! journal writes from then on.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_facets::{
    ActivityRef, ExperienceMoment, ExperienceRecord, ExperienceWordsSnapshot, HydratedActivity,
    HydratedExperience, JournalAddition, ShareDetailPolicy, drop_unwritten_words,
    hydrate_experience, load_activity_records, moment_taken_out,
};

use crate::experience::{ApprovedWords, Mask, has_activity};

/// What a share was last saved with, as far as waiting goes.
#[derive(Clone, Copy)]
pub(crate) struct Reviewed<'a> {
    pub tier: &'a str,
    pub mask: &'a Mask,
    /// The experience's revision when the owner last looked it over for this share.
    pub revision: u64,
    /// The journal was still writing the experience when it was shared.
    pub unfinished: bool,
    /// One of the activities was hidden at a sync since the owner last looked.
    pub hid_one: bool,
    /// As [`Self::sent_unseen`] found, once it was worked out.
    pub unseen: Option<bool>,
    /// The activities the share sheet had no row for when the owner last looked.
    pub unlisted: &'a BTreeSet<ActivityRef>,
    /// As [`Self::came_back_after`] found at a sync since.
    pub came_back: Option<u64>,
    /// The experience's revision at the last sync, or at the look if that was later.
    pub synced: Option<u64>,
    pub approved: &'a ApprovedWords,
}

type ActivityKey = (String, String, String, String);

fn key(primary: &str, act: &ActivityRef) -> ActivityKey {
    let (day, facet, stream, id) = act.key(primary);
    (day.into(), facet.into(), stream.into(), id.into())
}

fn live(h: &HydratedExperience) -> impl Iterator<Item = &HydratedActivity> {
    let activities = h.hydrated.activities.iter();
    activities.filter(|a| !a.missing && !a.hidden)
}

/// Whether the owner has hidden one of the activities. The journal still reads it
/// when it writes, so any of what it writes can tell what it was.
pub(crate) fn hides_one(h: &HydratedExperience) -> bool {
    h.hydrated.activities.iter().any(|a| a.hidden)
}

/// The activities the share sheet has no row for: hidden, or not found. One can be
/// found again while the sheet is open, so what the sheet `listed` counts too.
pub(crate) fn unlisted(
    h: &HydratedExperience,
    listed: &BTreeSet<ActivityRef>,
) -> BTreeSet<ActivityRef> {
    let primary = &h.experience.primary_facet;
    let was_listed = |a: &HydratedActivity| has_activity(listed, &a.ref_item, primary);
    let activities = h.hydrated.activities.iter();
    let unlisted = activities.filter(|a| a.missing || a.hidden || !was_listed(a));
    unlisted.map(|a| a.ref_item.clone()).collect()
}

/// As [`unlisted`], for a share an older journal saved without saying: the ones
/// hidden or not found now, and those of a day that journal couldn't read. Not one it
/// kept a heading of, which the owner was shown. When all of them are in one day, it
/// could be read then, as a share is only made with an activity to show. So while it
/// can't be, there's no telling yet: `None`.
pub(crate) fn unlisted_before(
    root: &Path,
    h: &HydratedExperience,
    approved: &ApprovedWords,
) -> Option<BTreeSet<ActivityRef>> {
    let primary = &h.experience.primary_facet;
    let all = &h.hydrated.activities;
    let day = |a: &HydratedActivity| {
        let facet = a.ref_item.effective_facet(primary);
        (facet.to_owned(), a.ref_item.day.clone())
    };
    let days: BTreeSet<_> = all.iter().map(day).collect();
    let mut unread = days.clone();
    unread.retain(|(facet, day)| load_activity_records(root, facet, day, true).is_err());
    if days.len() == 1 {
        if !unread.is_empty() && all.iter().all(|a| a.missing) {
            return None;
        }
        unread.clear();
    }
    let unlisted = all
        .iter()
        .filter(|a| a.missing || a.hidden || unread.contains(&day(a)))
        .filter(|a| !approved.has_heading_of(&a.ref_item, primary));
    Some(unlisted.map(|a| a.ref_item.clone()).collect())
}

fn as_listed(a: &HydratedActivity) -> Value {
    json!({
        "ref": a.ref_item,
        "title": a.title,
        "started_at": a.started_at,
        "ended_at": a.ended_at,
    })
}

fn reads_alike(a: &ExperienceMoment, b: &ExperienceMoment) -> bool {
    a.id == b.id
        && a.summary == b.summary
        && a.started_at == b.started_at
        && a.ended_at == b.ended_at
}

impl Reviewed<'_> {
    /// Whether what the journal writes next will wait, whatever set it off.
    pub fn holds_the_next(self, h: &HydratedExperience) -> bool {
        self.unfinished
            || self.is_partial(&h.experience)
            || hides_one(h)
            || self.came_back_after(h).is_some()
            || !self.waiting(h).is_empty()
    }

    /// The experience's revision before an activity the sheet had no row for could be
    /// read, once one could. The journal reads a hidden one too, so what it writes
    /// after can tell of it, even once the activity is gone again. What it wrote until
    /// then can't, and is not to be taken back.
    pub fn came_back_after(self, h: &HydratedExperience) -> Option<u64> {
        self.came_back.or_else(|| {
            self.has_unlisted(h, |a| !a.missing)
                .then(|| self.synced.unwrap_or(h.experience.revision))
        })
    }

    fn has_unlisted(self, h: &HydratedExperience, is: impl Fn(&HydratedActivity) -> bool) -> bool {
        let primary = &h.experience.primary_facet;
        let mut activities = h.hydrated.activities.iter();
        activities.any(|a| is(a) && has_activity(self.unlisted, &a.ref_item, primary))
    }

    /// Whether there is something the owner doesn't want this share to tell.
    fn is_partial(self, exp: &ExperienceRecord) -> bool {
        self.mask.left_out() > 0 || moment_taken_out(exp).is_some()
    }

    /// What this share waits for: the first addition it has to, and every one
    /// after, since those were written over it.
    fn waiting(self, h: &HydratedExperience) -> &[JournalAddition] {
        let exp = &h.experience;
        let all = &exp.journal_additions;
        let any = self.unfinished || self.mask.left_out() > 0;
        // The composer isn't told which moment they took out, so it can write it
        // again. What it wrote before that is not to be taken back.
        let taken_out = moment_taken_out(exp).unwrap_or(u64::MAX);
        let came_back = self.came_back_after(h).unwrap_or(u64::MAX);
        all.iter()
            .position(|add| {
                add.revision > self.revision
                    && (any || !add.owner_started || add.revision > taken_out.min(came_back))
            })
            .map_or(&[], |first| &all[first..])
    }

    /// Whether an older journal wrote the experience again since the owner chose
    /// what to leave out, and sent that as it was. Until 2.0.122 it recorded a
    /// compose only after detection, and each one numbered the moments again, so
    /// that a number the owner left out can name another moment now.
    ///
    /// Not every change leaves an edit to count, so this is worked out once, when
    /// this journal first sees the share, and kept until the owner looks again.
    pub fn sent_unseen(self, exp: &ExperienceRecord) -> bool {
        if let Some(known) = self.unseen {
            return known;
        }
        if self.mask.left_out() == 0 {
            return false;
        }
        // Lower than it was: it was deleted, and made again.
        let Some(since) = exp.revision.checked_sub(self.revision) else {
            return true;
        };
        let of = |edit: &Value, add: &JournalAddition| edit["timestamp"] == add.timestamp.as_str();
        let additions = &exp.journal_additions;
        // Detection leaves an addition and no edit.
        let detected: BTreeSet<_> = additions
            .iter()
            .filter(|add| add.revision > self.revision)
            .filter(|add| !exp.edits.iter().any(|edit| of(edit, add)))
            .map(|add| add.revision)
            .collect();
        let since = usize::try_from(since).unwrap_or(usize::MAX);
        let since = since.saturating_sub(detected.len());
        exp.edits.iter().rev().take(since).any(|edit| {
            edit["actor"] == solstone_core_facets::COMPOSE_ACTOR
                && edit.get("revision").is_none()
                && !additions.iter().any(|add| of(edit, add))
        })
    }

    /// Pictures the journal put in since the owner last looked.
    fn new_media(self, exp: &ExperienceRecord) -> BTreeSet<String> {
        if ShareDetailPolicy::parse_tier(self.tier) == Some(ShareDetailPolicy::OverviewOnly) {
            return BTreeSet::new();
        }
        let since: Vec<_> = exp
            .journal_additions
            .iter()
            .filter(|add| add.revision > self.revision)
            .collect();
        let seen = since.first().and_then(|add| add.prior.as_ref());
        let seen = seen.map_or_else(BTreeSet::new, |prior| self.pictures(&prior.moments));
        since
            .iter()
            .flat_map(|add| &add.media_refs)
            .filter(|media| !seen.contains(media.as_str()))
            .cloned()
            .collect()
    }

    /// Whether a heading waits unless the owner was shown it as one that goes. It
    /// is the activity's own, so no revision of the experience tells, and it can
    /// name what this share leaves out.
    fn holds_headings(self, h: &HydratedExperience) -> bool {
        self.unfinished
            || self.mask.left_out() > 0
            // What went before they took a moment out, or hid an activity, or one came
            // back, is not to be taken back, and an older journal didn't keep which
            // headings those were.
            || ((self.hid_one
                || hides_one(h)
                || self.came_back_after(h).is_some()
                || moment_taken_out(&h.experience).is_some())
                && !self.approved.headings_unknown())
    }

    /// Whether every heading goes as it is now.
    pub fn sends_all_headings(self, h: &HydratedExperience) -> bool {
        self.sends_headings() && !self.holds_headings(h)
    }

    fn sends_headings(self) -> bool {
        ShareDetailPolicy::parse_tier(self.tier) == Some(ShareDetailPolicy::FullHydratedDetail)
    }

    fn new_headings(self, h: &HydratedExperience) -> BTreeSet<ActivityKey> {
        if !self.sends_headings() || !self.holds_headings(h) {
            return BTreeSet::new();
        }
        let primary = &h.experience.primary_facet;
        live(h)
            .filter(|a| self.approved.new_heading(a, primary))
            .map(|a| key(primary, &a.ref_item))
            .collect()
    }

    /// The experience as this share may send it now, and what waits, if anything.
    ///
    /// When all a rewrite did was take things away, there is nothing to look at,
    /// and it goes.
    pub fn split(
        self,
        root: &Path,
        h: &HydratedExperience,
    ) -> (Box<HydratedExperience>, Option<Value>) {
        // The identity and the activity can change independently of the
        // experience revision. Check even the fast path and older snapshots.
        let (mut ready, mut pending) = self.split_content(root, h);
        let mut waiting = Vec::new();
        let sources = &ready.hydrated.name_sources;
        for (now, send) in [
            (&h.hydrated.people, &mut ready.hydrated.people),
            (&h.hydrated.about, &mut ready.hydrated.about),
        ] {
            send.retain(|p| {
                self.approved.showed(p, h)
                    && sources.contains_key(&p.entity_id)
                        == h.hydrated.name_sources.contains_key(&p.entity_id)
                    && now.iter().any(|n| {
                        n.entity_id == p.entity_id
                            && n.name == p.name
                            && n.entity_type == p.entity_type
                    })
                    && crate::experience::supported(h, self.mask, &p.entity_id)
            });
            waiting.extend(
                now.iter()
                    .filter(|p| {
                        p.name != p.entity_id
                            && crate::experience::supported(h, self.mask, &p.entity_id)
                            && !send.iter().any(|n| n.entity_id == p.entity_id)
                    })
                    .map(|p| json!({"entity_id":p.entity_id,"name":p.name,"type":p.entity_type})),
            );
        }
        if !waiting.is_empty() {
            let details = pending.get_or_insert_with(
                || json!({"since_revision":self.revision,"may_have_gone":false}),
            );
            details["people"] = json!(waiting);
        }
        (ready, pending)
    }

    fn split_content(
        self,
        root: &Path,
        h: &HydratedExperience,
    ) -> (Box<HydratedExperience>, Option<Value>) {
        let exp = &h.experience;
        let waiting = self.waiting(h);
        let unseen = self.sent_unseen(exp);
        let new_media = self.new_media(exp);
        let new_activity = self.has_unlisted(h, |a| !a.missing && !a.hidden);
        let mut new_headings = self.new_headings(h);
        // What a delete left for the next rewrite to put right can tell what was deleted.
        // Unless they looked at it since, it comes out of the copy now: the rewrite may
        // take long, or never come.
        let cut = exp.cut_revision.is_some_and(|at| at > self.revision);
        let stale = cut && drop_unwritten_words(&mut exp.clone(), exp);
        let whole = || Box::new(h.clone());
        if waiting.is_empty()
            && !unseen
            && !stale
            && new_media.is_empty()
            && !new_activity
            && new_headings.is_empty()
        {
            return (whole(), None);
        }
        let mut rec = match waiting {
            [] => exp.clone(),
            [first, ..] => match &first.prior {
                Some(prior) => self.as_reviewed(exp, waiting, prior),
                None => self.without(exp, waiting),
            },
        };
        if unseen {
            // Only a moment that was the owner's by then has kept its number.
            let edited = &exp.owner_edit_revisions.moment_ids;
            rec.moments.retain(|moment| {
                exp.owner_holds.moment_ids.contains(&moment.id)
                    && edited
                        .get(&moment.id)
                        .is_some_and(|at| *at <= self.revision)
            });
            drop_words(&mut rec);
        }
        if cut {
            drop_unwritten_words(&mut rec, exp);
        }
        for moment in &mut rec.moments {
            moment.media_refs.retain(|media| !new_media.contains(media));
        }
        // Also one that can't be read yet: it can be by the time it's read below.
        let primary = &exp.primary_facet;
        rec.activities
            .retain(|act| !has_activity(self.unlisted, act, primary));
        let mut ready = hydrate_experience(root, rec, None);
        // The activities were read again here, and one can have been written since.
        new_headings.extend(self.new_headings(&ready));
        for activity in &mut ready.hydrated.activities {
            if new_headings.contains(&key(primary, &activity.ref_item)) {
                activity.title.clear();
            }
        }
        match self.pending(h, &ready, unseen, &new_headings) {
            Some(mut pending) => {
                // The journal didn't add its title, places and people: they were there, and
                // wait since something it was made from was deleted.
                if stale {
                    pending["after_delete"] = json!(true);
                }
                (Box::new(ready), Some(pending))
            }
            None => (whole(), None),
        }
    }

    /// The experience before the first thing that waits, with what the owner did
    /// to it since.
    fn as_reviewed(
        self,
        exp: &ExperienceRecord,
        waiting: &[JournalAddition],
        prior: &ExperienceWordsSnapshot,
    ) -> ExperienceRecord {
        let primary = &exp.primary_facet;
        let since = waiting[0].revision;
        let owner = &exp.owner_edit_revisions;
        let holds = &exp.owner_holds;
        let mut rec = exp.clone();
        rec.title.clone_from(&prior.title);
        rec.summary.clone_from(&prior.summary);
        rec.locations.clone_from(&prior.locations);
        rec.entity_refs.clone_from(&prior.entity_refs);
        rec.moments.clone_from(&prior.moments);
        rec.activities.clone_from(&prior.activities);

        let now: BTreeSet<_> = exp.activities.iter().map(|act| key(primary, act)).collect();
        rec.activities
            .retain(|act| now.contains(&key(primary, act)));
        if owner.activities >= since {
            let added: BTreeSet<_> = waiting
                .iter()
                .flat_map(|add| &add.activities)
                .map(|act| key(primary, act))
                .collect();
            for act in &exp.activities {
                let act_key = key(primary, act);
                if !added.contains(&act_key)
                    && !rec
                        .activities
                        .iter()
                        .any(|had| key(primary, had) == act_key)
                {
                    rec.activities.push(act.clone());
                }
            }
            rec.activities.sort();
        }

        // How the owner left the places and the list of moments, before the
        // journal wrote over them again.
        let partial = self.is_partial(exp);
        let left_at = |revision: u64| {
            waiting
                .iter()
                .find(|add| add.revision > revision)
                .and_then(|add| add.prior.as_ref())
        };
        if owner.locations >= since {
            let left = left_at(owner.locations).map_or(&exp.locations, |at| &at.locations);
            rec.locations = left
                .iter()
                .filter(|place| !partial || prior.locations.contains(*place))
                .cloned()
                .collect();
        }
        // A rewrite can also be how a deleted recording's places and people go.
        rec.locations.retain(|place| exp.locations.contains(place));
        rec.entity_refs.retain(|id| exp.entity_refs.contains(id));
        if owner.moments >= since {
            let left = left_at(owner.moments).map_or(&exp.moments, |at| &at.moments);
            rec.moments
                .retain(|moment| left.iter().any(|had| had.id == moment.id));
        }
        let kept: BTreeSet<_> = rec.activities.iter().map(|act| key(primary, act)).collect();
        rec.moments.retain_mut(|moment| {
            let had_refs = !moment.activity_refs.is_empty();
            moment
                .activity_refs
                .retain(|act| kept.contains(&key(primary, act)));
            !had_refs || !moment.activity_refs.is_empty() || holds.moment_ids.contains(&moment.id)
        });

        if holds.title && owner.title >= since {
            rec.title.clone_from(&exp.title);
        }
        if holds.summary && owner.summary >= since {
            rec.summary.clone_from(&exp.summary);
        }
        for moment in &exp.moments {
            if !self.owner_has_since(exp, waiting, moment) {
                continue;
            }
            match rec.moments.iter_mut().find(|had| had.id == moment.id) {
                Some(had) => had.clone_from(moment),
                None => rec.moments.push(moment.clone()),
            }
        }
        rec.moments
            .sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));
        rec
    }

    /// Whether the owner wrote this moment, or over it, since. When the share
    /// leaves something out, that isn't enough for one the journal wrote over
    /// first: it can tell what they left out, and they may only have fixed its time.
    fn owner_has_since(
        self,
        exp: &ExperienceRecord,
        waiting: &[JournalAddition],
        moment: &ExperienceMoment,
    ) -> bool {
        let edited = exp.owner_edit_revisions.moment_ids.get(&moment.id);
        let journal_wrote = || {
            waiting
                .iter()
                .any(|add| add.moment_ids.contains(&moment.id))
        };
        exp.owner_holds.moment_ids.contains(&moment.id)
            && edited.is_some_and(|at| *at >= waiting[0].revision)
            && !(self.is_partial(exp) && journal_wrote())
    }

    /// As [`Self::as_reviewed`], when what was there before was erased with a
    /// recording: only what is known not to have changed since.
    fn without(self, exp: &ExperienceRecord, waiting: &[JournalAddition]) -> ExperienceRecord {
        let primary = &exp.primary_facet;
        let mut rec = exp.clone();
        let added: BTreeSet<_> = waiting
            .iter()
            .flat_map(|add| &add.activities)
            .map(|act| key(primary, act))
            .collect();
        rec.activities
            .retain(|act| !added.contains(&key(primary, act)));
        rec.moments.retain(|moment| {
            !waiting
                .iter()
                .any(|add| add.moment_ids.contains(&moment.id))
                || self.owner_has_since(exp, waiting, moment)
        });
        let last = waiting.iter().rfind(|add| add.rewrote_words);
        if let Some(last) = last {
            drop_words(&mut rec);
            if !self.is_partial(exp) && exp.owner_edit_revisions.locations > last.revision {
                rec.locations.clone_from(&exp.locations);
            }
        }
        rec
    }

    /// The pictures of the moments that go. One in a moment that stays out was
    /// never shown to the owner as something to share.
    fn pictures(self, moments: &[ExperienceMoment]) -> BTreeSet<&str> {
        moments
            .iter()
            .filter(|moment| !self.mask.moments.contains(&moment.id))
            .flat_map(|moment| moment.media_refs.iter().map(String::as_str))
            .collect()
    }

    /// What the owner's experience has that `ready` doesn't, apart from what this
    /// share already leaves out. Once it was sent unseen, a moment's number can be
    /// another's, so none counts as left out.
    fn pending(
        self,
        h: &HydratedExperience,
        ready: &HydratedExperience,
        unseen: bool,
        new_headings: &BTreeSet<ActivityKey>,
    ) -> Option<Value> {
        let (exp, mask) = (&h.experience, self.mask);
        let primary = &exp.primary_facet;
        let going: BTreeSet<_> = ready
            .experience
            .activities
            .iter()
            .map(|act| key(primary, act))
            .collect();
        let activities: Vec<_> = live(h)
            .filter(|a| !going.contains(&key(primary, &a.ref_item)))
            .filter(|a| !has_activity(&mask.activities, &a.ref_item, primary))
            .map(as_listed)
            .collect();
        // Their activities go already, with their times.
        let headings: Vec<_> = live(h)
            .filter(|a| {
                let key = key(primary, &a.ref_item);
                going.contains(&key) && new_headings.contains(&key)
            })
            .filter(|a| !has_activity(&mask.activities, &a.ref_item, primary))
            .map(as_listed)
            .collect();
        let moments: Vec<_> = exp
            .moments
            .iter()
            .filter(|moment| {
                let sent = &ready.experience.moments;
                (unseen || !mask.moments.contains(&moment.id))
                    && !sent.iter().any(|had| reads_alike(had, moment))
            })
            .map(|m| json!({"id": m.id, "started_at": m.started_at, "summary": m.summary}))
            .collect();
        let sent = self.pictures(&ready.experience.moments);
        let left_out = |media: &str| !unseen && !self.pictures(&exp.moments).contains(media);
        let media: Vec<_> = h
            .hydrated
            .media
            .iter()
            .filter(|m| {
                m.live
                    && m.image_url.is_some()
                    && !sent.contains(m.media_ref.as_str())
                    && !left_out(&m.media_ref)
                    && !mask.media.contains(&m.media_ref)
            })
            .map(|m| json!({"media_ref": m.media_ref, "alt": m.caption}))
            .collect();
        let people: Vec<_> = h
            .hydrated
            .people
            .iter()
            .filter(|p| {
                let sent = &ready.hydrated.people;
                // Nothing left in the share names them, so nothing would send
                // their name.
                crate::experience::supported(h, mask, &p.entity_id)
                    && p.name != p.entity_id
                    && !sent.iter().any(|had| had.entity_id == p.entity_id)
            })
            .map(|p| json!({"entity_id": p.entity_id, "name": p.name}))
            .collect();
        let places: Vec<_> = exp
            .locations
            .iter()
            .filter(|name| {
                !mask.places.contains(*name) && !ready.experience.locations.contains(name)
            })
            .collect();
        let words = |now: &str, sent: &str| {
            let now = now.trim();
            (!now.is_empty() && now != sent.trim()).then(|| now.to_owned())
        };
        let title = words(&exp.title, &ready.experience.title);
        let summary = words(&exp.summary, &ready.experience.summary);
        if activities.is_empty()
            && headings.is_empty()
            && moments.is_empty()
            && media.is_empty()
            && people.is_empty()
            && places.is_empty()
            && title.is_none()
            && summary.is_none()
        {
            return None;
        }
        Some(json!({
            "since_revision": self.revision,
            "may_have_gone": unseen || (self.approved.headings_unknown() && !headings.is_empty()),
            "activities": activities,
            "headings": headings,
            "moments": moments,
            "media": media,
            "people": people,
            "places": places,
            "title": title,
            "summary": summary,
        }))
    }
}

/// Take out the words about the whole experience that aren't the owner's own.
fn drop_words(rec: &mut ExperienceRecord) {
    if !rec.owner_holds.title {
        rec.title.clear();
    }
    if !rec.owner_holds.summary {
        rec.summary.clear();
    }
    rec.locations.clear();
    rec.entity_refs.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn someone_only_a_left_out_activity_names_never_waits_for_a_look() {
        let root = tempfile::tempdir().unwrap();
        let walk = json!({"day": "20261120", "stream": "watch", "id": "walk_1"});
        let words = json!({
            "started_at": "2026-11-20 10:00", "ended_at": "2026-11-20 11:00",
            "title": "Errands", "activities": [&walk],
        });
        let mut row = json!({
            "id": "exp_1", "primary_facet": "home", "anchor_day": "20261120",
            "entity_refs": ["sam"], "revision": 2,
            // The journal has added someone since the owner last looked.
            "journal_additions": [{"revision": 2, "rewrote_words": true, "prior": &words}],
            "hydrated": {
                "people": [{"entity_id": "sam", "name": "Sam", "type": "Person"}],
                "name_sources": {"sam": [&walk]},
                "activities": [{
                    "ref": &walk, "facet": "home", "activity": "walk", "title": "",
                    "description": "", "started_at": "", "ended_at": "", "duration_min": 60,
                    "seg_count": 1, "has_story": false, "hidden": false, "missing": false,
                }],
                "media": [],
            },
        });
        for (field, value) in words.as_object().unwrap() {
            row[field] = value.clone();
        }
        let h: HydratedExperience = serde_json::from_value(row).unwrap();
        let waits = |mask: &Mask| {
            let reviewed = Reviewed {
                tier: "overview",
                mask,
                revision: 1,
                unfinished: false,
                hid_one: false,
                unseen: Some(false),
                unlisted: &BTreeSet::new(),
                came_back: None,
                synced: None,
                approved: &ApprovedWords::default(),
            };
            reviewed.split(root.path(), &h).1
        };
        let pending = waits(&Mask::default()).expect("Sam is new to this share");
        assert_eq!(pending["people"][0]["entity_id"], "sam", "{pending}");
        let mut mask = Mask::default();
        mask.activities
            .insert(serde_json::from_value(walk).unwrap());
        assert_eq!(waits(&mask), None);
    }
}
