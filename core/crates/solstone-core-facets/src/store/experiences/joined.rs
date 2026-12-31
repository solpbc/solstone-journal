// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Later evidence can join activities into one, and the smaller ones go. An Experience
//! that holds one of those holds the joined one instead.

use std::path::Path;

use solstone_core_format::content::experiences::{ActivityRef, ExperienceRecord};

use super::{
    ExperienceStoreError, LONGEST_EXPERIENCE_DAYS, experience_day_path, locked_modify_experiences,
    moments, prev_day_key, read_facet_day, restore, shown_activities_span,
};

/// The activity `into` of `facet` on `day`, and the ids of those it took in.
pub struct JoinedActivity<'a> {
    pub facet: &'a str,
    pub day: &'a str,
    pub into: &'a str,
    pub absorbed: &'a [String],
}

impl JoinedActivity<'_> {
    /// Whether an Experience has yet to follow the join, or to be written again
    /// after it did.
    ///
    /// # Errors
    ///
    /// A day of Experiences that can't be read.
    pub fn any_experience_waits(&self, root: &Path) -> Result<bool, ExperienceStoreError> {
        for (facet, anchor_day) in self.days(root)? {
            if self.day_waits(root, &facet, &anchor_day)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Have every Experience follow the join, and give those to be written again.
    ///
    /// Call it with the facet trust lock held, while the smaller activities are still
    /// there beside the joined one: an Experience then names one that is there
    /// whenever it's read. One that an earlier call changed is given again until it is
    /// written, so a call that stopped can be made again.
    ///
    /// # Errors
    ///
    /// The first day that can't be read or saved. Those before it are saved.
    pub fn follow_in_experiences(
        &self,
        root: &Path,
        now_iso: &str,
    ) -> Result<Vec<ExperienceRecord>, ExperienceStoreError> {
        let mut to_write = Vec::new();
        for (facet, anchor_day) in self.days(root)? {
            if !self.day_waits(root, &facet, &anchor_day)? {
                continue;
            }
            let of_day = |mut rows: Vec<ExperienceRecord>, _: &str| {
                let mut changed = false;
                for row in &mut rows {
                    changed |= self.follow(root, row, now_iso);
                }
                let waiting = rows.iter().filter(|row| self.is_to_be_written(row));
                let waiting: Vec<_> = waiting.cloned().collect();
                Ok((rows, changed, waiting))
            };
            let waiting = locked_modify_experiences(root, &facet, &anchor_day, false, true, of_day);
            to_write.extend(waiting?);
        }
        Ok(to_write)
    }

    /// Each facet's days that an Experience holding the activity can be from.
    fn days(&self, root: &Path) -> Result<Vec<(String, String)>, ExperienceStoreError> {
        let anchors = std::iter::successors(Some(self.day.to_owned()), |day| prev_day_key(day));
        let anchors: Vec<_> = anchors.take(LONGEST_EXPERIENCE_DAYS + 1).collect();
        let facets = crate::list_declared_facet_names(root)?;
        let of_facet = |facet: String| {
            let anchors = anchors.iter().cloned();
            anchors.map(move |anchor| (facet.clone(), anchor))
        };
        Ok(facets.into_iter().flat_map(of_facet).collect())
    }

    fn day_waits(
        &self,
        root: &Path,
        facet: &str,
        anchor_day: &str,
    ) -> Result<bool, ExperienceStoreError> {
        let path = experience_day_path(root, facet, anchor_day)?;
        let rows = read_facet_day(root, facet, &path)?.0.rows;
        Ok(rows
            .into_iter()
            .any(|mut row| self.is_to_be_written(&row) || self.follow(root, &mut row, "")))
    }

    fn is_to_be_written(&self, row: &ExperienceRecord) -> bool {
        let mut held = row.activities.iter();
        !row.hidden
            && row.detect_recompose_pending
            && held.any(|act| self.is_joined(&row.primary_facet, act))
    }

    /// An activity's id is its own within its facet's day, so the stream says nothing.
    fn is_joined(&self, primary: &str, act: &ActivityRef) -> bool {
        self.is_of_its_day(primary, act) && act.id == self.into
    }

    fn is_absorbed(&self, primary: &str, act: &ActivityRef) -> bool {
        self.is_of_its_day(primary, act) && self.absorbed.contains(&act.id)
    }

    fn is_of_its_day(&self, primary: &str, act: &ActivityRef) -> bool {
        act.day == self.day && act.effective_facet(primary) == self.facet
    }

    /// Have `row` hold the joined activity where it holds one of the smaller ones, once.
    /// Says whether that changed anything.
    ///
    /// One the owner took a part of it out of isn't given the whole. What it holds stays,
    /// and is gone when the smaller ones are.
    fn follow(&self, root: &Path, row: &mut ExperienceRecord, now_iso: &str) -> bool {
        let primary = row.primary_facet.clone();
        let mut held = row.activities.iter();
        if !held.any(|act| self.is_joined(&primary, act)) {
            let out = &row.owner_holds.excluded_activities;
            if out.iter().any(|act| self.is_joined(&primary, act)) {
                return false;
            }
            if let Some(part) = out.iter().find(|act| self.is_absorbed(&primary, act)) {
                let whole = ActivityRef {
                    id: self.into.to_owned(),
                    ..part.clone()
                };
                row.owner_holds.add_excluded(&primary, whole);
                return true;
            }
        }
        let mut held = row.activities.iter();
        if !held.any(|act| self.is_absorbed(&primary, act)) {
            return false;
        }

        let prior = restore::words_before(row);
        let follow = |acts: &mut Vec<ActivityRef>| {
            let mut has_it = false;
            acts.retain_mut(|act| {
                if self.is_absorbed(&primary, act) {
                    self.into.clone_into(&mut act.id);
                }
                !self.is_joined(&primary, act) || !std::mem::replace(&mut has_it, true)
            });
        };
        follow(&mut row.activities);
        row.activities.sort();
        for moment in &mut row.moments {
            follow(&mut moment.activity_refs);
        }
        if let Some(span) = shown_activities_span(root, &primary, &row.activities) {
            (row.started_at, row.ended_at) = span;
        }
        row.revision = row.revision.saturating_add(1);
        row.updated_at = Some(now_iso.to_owned());
        let added = moments::addition(prior, row, now_iso, false);
        row.journal_additions.extend(added);
        row.detect_recompose_pending |= !row.hidden;
        true
    }
}
